//! Der Zustand einer geöffneten Website.
//!
//! Ein `Zustand` gehört zu genau einer Website (ihrem Ordner und ihrer Datenbank). Die Werkstatt
//! hält je Website im Betrieb einen eigenen Zustand mit Router und Hintergrundaufgaben (alle
//! Websites laufen zugleich, `crate::werkstatt`); der Kern kennt keine zweite Website im selben
//! Zustand.

use crate::betrieb::sicherung;
use crate::db::{self, Pool};
use crate::fehler::{Ergebnis, Fehler};
use crate::konfig::Konfig;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct Zustand {
    pub db: Pool,
    pub konfig: Konfig,
    /// Start dieses Prozesses.
    pub gestartet: crate::zeit::Zeitpunkt,
    /// Die Website-Funktion ist ausgeschaltet (Einstellungen › Du und Publisher,
    /// `werkstatt_website_funktion_setzen`): Publisher dient nur als Schreibwerkstatt. Dann ruht
    /// alles, was ins Netz geht (Veröffentlichen, Webspace, Briefkasten, Abgleich,
    /// Notfallsicherung), im Hintergrund wie auf Befehl ([`Zustand::website_noetig`]). Die Daten
    /// bleiben; Einschalten bringt alles zurück.
    website_aus: AtomicBool,
}

impl Zustand {
    pub fn neu(db: Pool, konfig: Konfig) -> Arc<Zustand> {
        Arc::new(Zustand { db, konfig, gestartet: crate::zeit::Zeitpunkt::jetzt(), website_aus: AtomicBool::new(false) })
    }

    /// Ist die Website-Funktion an?
    pub fn website_an(&self) -> bool { !self.website_aus.load(Ordering::SeqCst) }

    /// Schaltet die Website-Funktion für diese Website (die Werkstatt hält alle gleich).
    pub fn website_setzen(&self, an: bool) { self.website_aus.store(!an, Ordering::SeqCst); }

    /// `Ok`, wenn die Website-Funktion an ist; sonst 409 `website_aus`.
    pub fn website_noetig(&self) -> Ergebnis<()> {
        if self.website_an() {
            Ok(())
        } else {
            Err(website_aus())
        }
    }

    /// Öffnet die Website in `konfig.daten`: legt Ordner und Datenbank an, wenn es sie noch nicht
    /// gibt, und spielt die Migrationen ein. Stehen bei einer bestehenden Datenbank Migrationen
    /// aus, sichert sie vorher ([`vor_der_migration`]); scheitert das, bleibt die Website zu.
    pub async fn oeffnen(konfig: Konfig) -> Ergebnis<Arc<Zustand>> {
        crate::rechte::ordner(&konfig.daten)?;
        let pool = db::oeffnen(&konfig.datenbank()).await?;
        if let Err(f) = vor_der_migration(&konfig, &pool).await {
            pool.close().await;
            return Err(f);
        }
        if let Err(e) = db::migrieren(&pool).await {
            tracing::error!("Migration: {e}");
            pool.close().await;
            return Err(Fehler::intern("Die Datenbank der Website konnte nicht auf den Stand dieses Programms gebracht werden."));
        }
        // Was SQL nicht prüfen kann: ein Favicon aus einer früheren Fassung (Migration 0007).
        // Scheitert das, bleibt es ungeprüft liegen und geht nicht auf die Website; das nächste
        // Öffnen versucht es wieder.
        if let Err(f) = crate::website::nach_der_migration(&pool).await {
            tracing::error!("Website {}: Favicon aus einer früheren Fassung nicht geprüft: {}", konfig.kennung(), f.text);
        }
        Ok(Zustand::neu(pool, konfig))
    }
}

/// Die Antwort, solange die Website-Funktion ausgeschaltet ist.
pub fn website_aus() -> Fehler {
    Fehler::neu(
        axum::http::StatusCode::CONFLICT,
        "website_aus",
        "Die Website ist ausgeschaltet. Du schaltest sie unter Einstellungen › Du und Publisher wieder ein.",
    )
}

/// Bevor eine neuere Fassung die Datenbank umstellt: eine Sicherung `vor_schritt` für den
/// Empfänger der Website (docs/UMBAU.md › 12.4, Schritt 3). Ohne Empfänger gibt es keine, nur eine
/// Zeile im Programmprotokoll. Eine neue Datenbank und eine auf dem eingebauten Stand brauchen
/// keine.
async fn vor_der_migration(konfig: &Konfig, pool: &Pool) -> Ergebnis<()> {
    let eingebaut = crate::betrieb::schema_eingebaut();
    let Some(stand) = db::schema_falls_vorhanden(pool).await? else { return Ok(()) };
    if stand >= eingebaut {
        return Ok(());
    }
    let Some(empfaenger) = crate::betrieb::empfaenger_in(pool).await? else {
        tracing::warn!("Website {}: Datenbank von Stand {stand} auf {eingebaut} ohne Sicherung davor (die Sicherung ist nicht eingerichtet).", konfig.kennung());
        return Ok(());
    };
    let q = sicherung::Quelle::von(konfig, pool).await?;
    match sicherung::anlegen(&q, &empfaenger, "vor_schritt").await {
        Ok((e, _)) => {
            tracing::info!("Website {}: Sicherung {} vor der Umstellung der Datenbank von Stand {stand} auf {eingebaut}.", konfig.kennung(), e.id);
            Ok(())
        }
        // Wie ohne Empfänger: Fehlt der Schlüssel zum Signieren, ließe sich die Website sonst nie
        // wieder öffnen (erst ein neuer Wiederherstellungsschlüssel legt ihn ab, und den übernimmt
        // sie erst geöffnet). Die Diagnose zeigt das Fehlen.
        Err(f) if f.code == "signatur_fehlt" => {
            tracing::error!("Website {}: Datenbank von Stand {stand} auf {eingebaut} ohne Sicherung davor: {}", konfig.kennung(), f.text);
            Ok(())
        }
        Err(f) => {
            tracing::error!("Website {}: Sicherung vor der Umstellung der Datenbank gescheitert: {}", konfig.kennung(), f.text);
            Err(Fehler::intern(format!(
                "Diese Fassung von Publisher muss die Datenbank der Website umstellen und sichert sie vorher. Diese Sicherung ist gescheitert ({}). Die Website bleibt geschlossen, bis sie gelingt.",
                f.text.trim_end_matches('.')
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Eine Website, deren Datenbank einen Migrationsstand hinter dieser Fassung steht.
    async fn aelter(wurzel: &std::path::Path, empfaenger: Option<&str>) -> (Konfig, i64) {
        let konfig = Konfig::fuer_test(wurzel);
        std::fs::create_dir_all(&konfig.daten).unwrap();
        let pool = db::oeffnen(&konfig.datenbank()).await.unwrap();
        // Der Stand vor der letzten Migration (die Nummern dürfen Lücken haben).
        let migrationen = sqlx::migrate!("./migrationen");
        let alt = migrationen.iter().map(|m| m.version).filter(|v| *v < crate::betrieb::schema_eingebaut()).max().unwrap();
        migrationen.run_to(alt, &pool).await.unwrap();
        db::einstellung_setzen(&pool, crate::werkstatt::EINSTELLUNG_WEBSITE, &json!({ "id": uuid::Uuid::new_v4().to_string() })).await.unwrap();
        db::einstellung_setzen(&pool, "probe", &json!("vorher")).await.unwrap();
        if let Some(e) = empfaenger {
            db::einstellung_setzen(&pool, "betrieb.sicherung", &json!({ "rhythmus": "aus", "aufbewahren": 10, "empfaenger": e })).await.unwrap();
        }
        pool.close().await;
        (konfig, alt)
    }

    /// Vor der Migration einer bestehenden Datenbank: eine Sicherung `vor_schritt` mit dem alten
    /// Stand (ohne Empfänger keine); scheitert sie, bleibt die Website zu und die Datenbank alt.
    #[tokio::test]
    async fn sicherung_vor_der_migration() {
        let (geheim, empf) = sicherung::schluessel_erzeugen();

        let d = tempfile::tempdir().unwrap();
        let (konfig, alt) = aelter(d.path(), Some(&empf)).await;
        sicherung::signatur_ablegen(&konfig.schluesselbund, &geheim).await.unwrap();
        let z = Zustand::oeffnen(konfig.clone()).await.unwrap();
        assert_eq!(db::schema_stand(&z.db).await.unwrap(), crate::betrieb::schema_eingebaut(), "danach umgestellt");
        let orte = sicherung::Orte::von(&konfig, crate::werkstatt::website_id(&z.db).await.unwrap());
        let liste = sicherung::liste(&orte);
        assert_eq!(liste.len(), 1, "{liste:?}");
        assert_eq!((liste[0].art.as_str(), liste[0].status.as_str()), ("vor_schritt", "fertig"));
        let ziel = d.path().join("ausgepackt");
        let x = sicherung::entschluesseln_und_entpacken(&sicherung::datei(&orte, &liste[0].id).unwrap(), &geheim, &ziel).unwrap();
        assert_eq!(x.manifest.schema, alt, "die Sicherung hat den alten Stand");
        z.db.close().await;
        // Ein zweites Öffnen braucht keine.
        let z = Zustand::oeffnen(konfig.clone()).await.unwrap();
        assert_eq!(sicherung::liste(&orte).len(), 1);
        z.db.close().await;

        // Ohne Empfänger: keine Sicherung, die Website öffnet.
        let d = tempfile::tempdir().unwrap();
        let (konfig, _) = aelter(d.path(), None).await;
        let z = Zustand::oeffnen(konfig.clone()).await.unwrap();
        assert_eq!(db::schema_stand(&z.db).await.unwrap(), crate::betrieb::schema_eingebaut());
        assert!(!sicherung::ordner(&konfig.daten).exists() || std::fs::read_dir(sicherung::ordner(&konfig.daten)).unwrap().next().is_none());
        z.db.close().await;

        // Ohne den Schlüssel zum Signieren: keine Sicherung, die Website öffnet trotzdem (sonst
        // bliebe sie für immer zu).
        let d = tempfile::tempdir().unwrap();
        let (konfig, _) = aelter(d.path(), Some(&empf)).await;
        let z = Zustand::oeffnen(konfig.clone()).await.unwrap();
        assert_eq!(db::schema_stand(&z.db).await.unwrap(), crate::betrieb::schema_eingebaut());
        assert!(sicherung::liste(&sicherung::Orte::von(&konfig, crate::werkstatt::website_id(&z.db).await.unwrap())).is_empty());
        z.db.close().await;

        // Die Sicherung scheitert (der Ordner `sicherungen` ist eine Datei): Die Website bleibt zu.
        let d = tempfile::tempdir().unwrap();
        let (konfig, alt) = aelter(d.path(), Some(&empf)).await;
        sicherung::signatur_ablegen(&konfig.schluesselbund, &geheim).await.unwrap();
        std::fs::write(sicherung::ordner(&konfig.daten), b"kein Ordner").unwrap();
        let f = Zustand::oeffnen(konfig.clone()).await.err().expect("die Website bleibt zu");
        assert!(f.text.contains("bleibt geschlossen"), "{}", f.text);
        let pool = db::oeffnen(&konfig.datenbank()).await.unwrap();
        assert_eq!(db::schema_stand(&pool).await.unwrap(), alt, "die Datenbank ist nicht umgestellt");
        pool.close().await;

        // Eine neue Datenbank braucht keine Sicherung.
        let d = tempfile::tempdir().unwrap();
        let z = Zustand::oeffnen(Konfig::fuer_test(d.path())).await.unwrap();
        assert!(!sicherung::ordner(&z.konfig.daten).exists());
        z.db.close().await;
    }
}
