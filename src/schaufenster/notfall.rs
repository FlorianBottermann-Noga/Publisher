//! Notfallsicherung auf dem Webspace (docs/UMBAU.md › 12.4, Schritt 4; docs/SICHERUNG.md ›
//! „Notfallsicherung“; docs/SICHERHEIT.md › 6.1 und 11).
//!
//! Nach einem gelungenen Hochladen (nach Selbstprüfung und Abgleich, höchstens einmal in 24 Stunden
//! seit der letzten gelungenen) und auf Knopfdruck baut die Werkstatt auf diesem Rechner eine
//! Sicherung im Format 4 (Art `notfall`, [`sicherung::notfall_anlegen`]): ohne `ausgabe/` (sie
//! entsteht aus der letzten Veröffentlichung neu) und, wenn die Einstellung `notfall.originale` aus
//! ist, ohne die Originale der Bibliothek. Verschlüsselt ist sie wie jede Sicherung für den
//! Wiederherstellungsschlüssel. Sie geht nach `publisher/sicherung/notfall-<JJJJMMTT-hhmmss>-<id8>.age`
//! (Zeit in UTC; vorläufiger Name, dann umbenannt; Ordner 0700, Datei 0600). Danach bleiben dort drei
//! Dateien dieses Namensmusters ([`BEHALTEN`]): die eben hochgeladene und die zwei neuesten anderen.
//! Ältere verschwinden, ebenso Reste abgebrochener Läufe (`.publisher-<16 hex>.tmp`). Alles andere in
//! dem Ordner bleibt unberührt.
//! Die Arbeitsdatei auf dem Rechner (`<website>/.notfall/`) verschwindet nach jedem Lauf.
//!
//! **Voraussetzungen** ([`hindernis`]): Die Sicherung ist eingerichtet (es gibt einen Empfänger),
//! der Webspace ist eingerichtet, und liegt `publisher/` im Web-Ordner (innen), hat die letzte
//! Selbstprüfung bestätigt, dass die Sperre wirkt (`publisherGesperrt`). Fehlt etwas, steht der
//! Lauf als `uebersprungen` mit dem Grund in der Tabelle `notfallsicherungen`, und Website ›
//! Webspace sagt gelb, warum.
//!
//! **Protokoll.** Ein Lauf nach dem Hochladen und ein Lauf auf Knopfdruck im Hintergrund stehen
//! als `automatisch` (`notfallsicherung`, die Datei als Objekt) im Protokoll; wartet der Befehl auf
//! das Ende, steht er selbst dort. Übersprungene Läufe nur in der Tabelle.

use super::hochladen;
use super::verbindung::{self, Art, Sftp, RECHTE_DATEI_PRIVAT, RECHTE_PRIVAT};
use super::webspace;
use crate::befehle::{arg, arg_opt, Kontext};
use crate::betrieb::{self, sicherung};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use crate::zeit::Zeitpunkt;
use axum::http::StatusCode;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Einstellung: Kommen die Originale der Bibliothek mit? (Vorgabe ja)
pub const EINSTELLUNG_ORIGINALE: &str = "notfall.originale";
/// Ordner der Notfallsicherungen in `publisher/`.
pub const ORDNER: &str = "sicherung";
/// So viele Notfallsicherungen bleiben auf dem Webspace.
pub const BEHALTEN: usize = 3;
/// Größte Notfallsicherung, die die Werkstatt hochlädt und beim Wiederherstellen lädt (16 GiB).
pub const GRENZE: u64 = 16 * 1024 * 1024 * 1024;
/// Arbeitsordner auf dem Rechner, im Ordner der Website (mit Punkt: nie in einer Sicherung).
const ARBEIT: &str = ".notfall";

/// Der Name auf dem Webspace: `notfall-<JJJJMMTT-hhmmss>-<id8>.age` (UTC, die ersten acht Zeichen
/// der Kennung der Sicherung).
pub fn dateiname(zeit: Zeitpunkt, id: &str) -> String {
    let kurz: String = id.chars().filter(char::is_ascii_hexdigit).take(8).collect::<String>().to_ascii_lowercase();
    format!("notfall-{}-{kurz}.age", zeit.formatieren("%Y%m%d-%H%M%S"))
}

/// Ist das der Name einer Notfallsicherung ([`dateiname`])? Nur solche Dateien löscht die
/// Werkstatt in `publisher/sicherung/`, und nur solche lädt sie beim Wiederherstellen.
pub fn ist_name(n: &str) -> bool {
    let Some(r) = n.strip_prefix("notfall-").and_then(|r| r.strip_suffix(".age")) else { return false };
    let b = r.as_bytes();
    b.len() == 24
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'-'
        && b[9..15].iter().all(u8::is_ascii_digit)
        && b[15] == b'-'
        && b[16..].iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c))
}

/// Ist `n` der Name, den eine Notfallsicherung mit diesem Zeitpunkt (`erstellt` aus ihrem
/// signierten Manifest) und dieser Kennung bekam ([`dateiname`])?
pub fn name_passt(n: &str, erstellt: &str, id: &str) -> bool { Zeitpunkt::rfc3339_lesen(erstellt).is_some_and(|t| dateiname(t, id) == n) }

/// Die Zeit im Namen als RFC 3339 (`2026-12-07T10:11:12Z`).
pub fn zeit_im_namen(n: &str) -> Option<String> {
    if !ist_name(n) {
        return None;
    }
    let z = &n["notfall-".len()..];
    Some(format!("{}-{}-{}T{}:{}:{}Z", &z[0..4], &z[4..6], &z[6..8], &z[9..11], &z[11..13], &z[13..15]))
}

// ------------------------------------------------------------ Stand

/// Ein Lauf (eine Zeile von `notfallsicherungen`).
#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Lauf {
    pub nummer: i64,
    pub zeit: String,
    /// `automatisch` oder `befehl`.
    pub anlass: String,
    /// `fertig`, `fehlgeschlagen` oder `uebersprungen`.
    pub stand: String,
    pub datei: Option<String>,
    pub groesse: Option<i64>,
    pub sha256: Option<String>,
    pub meldung: Option<String>,
}

const SPALTEN: &str = "nummer, zeit, anlass, stand, datei, groesse, sha256, meldung";

/// Was Website › Webspace zeigt (`notfall` in `webspace_lesen`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stand {
    /// Kann eine Notfallsicherung laufen?
    pub moeglich: bool,
    /// Wenn nicht: Code und Satz ([`hindernis`]).
    pub code: Option<&'static str>,
    pub grund: Option<String>,
    /// Kommen die Originale der Bibliothek mit?
    pub originale: bool,
    /// Läuft gerade eine (oder wartet sie auf den laufenden Lauf)?
    pub laeuft: bool,
    /// Die letzte gelungene.
    pub letzte: Option<Lauf>,
    /// Der letzte Lauf überhaupt (auch gescheitert oder übersprungen).
    pub letzter_lauf: Option<Lauf>,
}

pub async fn originale_an(z: &Status) -> Ergebnis<bool> {
    Ok(crate::db::einstellung(&z.db, EINSTELLUNG_ORIGINALE).await?.and_then(|v| v.as_bool()).unwrap_or(true))
}

/// Die letzte gelungene Notfallsicherung.
pub async fn letzte(z: &Status) -> Ergebnis<Option<Lauf>> {
    Ok(sqlx::query_as::<_, Lauf>(crate::db::sql!("SELECT {SPALTEN} FROM notfallsicherungen WHERE stand = 'fertig' ORDER BY nummer DESC LIMIT 1")).fetch_optional(&z.db).await?)
}

async fn letzter_lauf(z: &Status) -> Ergebnis<Option<Lauf>> {
    Ok(sqlx::query_as::<_, Lauf>(crate::db::sql!("SELECT {SPALTEN} FROM notfallsicherungen ORDER BY nummer DESC LIMIT 1")).fetch_optional(&z.db).await?)
}

/// Der Stand für `webspace_lesen`.
pub async fn stand(z: &Status) -> Ergebnis<Stand> {
    let h = hindernis(z).await?;
    Ok(Stand {
        moeglich: h.is_none(),
        code: h.as_ref().map(|f| f.code),
        grund: h.map(|f| f.text),
        originale: originale_an(z).await?,
        laeuft: Laeuft::besteht(z),
        letzte: letzte(z).await?,
        letzter_lauf: letzter_lauf(z).await?,
    })
}

/// Warum gerade keine Notfallsicherung laufen kann; `None`, wenn sie kann. Codes:
/// `nicht_eingerichtet` (kein Empfänger), `webspace_fehlt`, `sperre_unbestaetigt`.
pub async fn hindernis(z: &Status) -> Ergebnis<Option<Fehler>> {
    let nein = |code: &'static str, text: &str| Ok(Some(Fehler::neu(StatusCode::CONFLICT, code, text)));
    if betrieb::sicherung_empfaenger(z).await?.is_none() {
        return nein(
            "nicht_eingerichtet",
            "Die Sicherung ist noch nicht eingerichtet: Ohne Wiederherstellungsschlüssel gibt es keine Notfallsicherung (Einstellungen › Sicherung und Schlüssel).",
        );
    }
    let Some(w) = webspace::zeile(z).await?.filter(|w| w.eingerichtet()) else {
        return nein("webspace_fehlt", "Der Webspace ist noch nicht eingerichtet.");
    };
    if w.publisher_lage.as_deref() == Some("innen") {
        let p = super::pruefung::letzte(z).await?;
        let bestaetigt = p.as_ref().and_then(|p| p.get("publisherGesperrt")).and_then(Value::as_bool) == Some(true);
        if !bestaetigt {
            let text = if w.adresse_geprueft.is_none() || p.is_none() {
                "Der Ordner publisher/ liegt im Web-Ordner, und noch hat keine Selbstprüfung bestätigt, dass er von außen gesperrt ist. Prüfe die Adresse der Website; erst danach kommt eine Notfallsicherung dorthin."
            } else {
                "Der Ordner publisher/ liegt im Web-Ordner, und die Selbstprüfung hat nicht bestätigt, dass er von außen gesperrt ist (etwa weil der Webspace .htaccess nicht beachtet). Deshalb kommt keine Notfallsicherung dorthin. Frage beim Hoster nach „AllowOverride All“ oder wähle einen Web-Ordner, neben dem publisher/ Platz hat."
            };
            return nein("sperre_unbestaetigt", text);
        }
    }
    Ok(None)
}

/// Seit der letzten gelungenen 24 Stunden vorbei, und seit einem Fehlschlag eine Stunde?
async fn faellig(z: &Status) -> Ergebnis<bool> {
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM notfallsicherungen WHERE (stand = 'fertig' AND zeit > strftime('%Y-%m-%dT%H:%M:%f000Z', 'now', '-24 hours')) \
         OR (stand = 'fehlgeschlagen' AND anlass = 'automatisch' AND zeit > strftime('%Y-%m-%dT%H:%M:%f000Z', 'now', '-1 hours'))",
    )
    .fetch_one(&z.db)
    .await?;
    Ok(n == 0)
}

// ------------------------------------------------------------ Läufe

/// Je Website höchstens ein Lauf auf Knopfdruck, der läuft oder wartet.
struct Laeuft(PathBuf);

fn laufende() -> &'static Mutex<HashSet<PathBuf>> {
    static L: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    L.get_or_init(Default::default)
}

impl Laeuft {
    fn versuchen(z: &Status) -> Option<Laeuft> {
        let k = z.konfig.datenbank();
        laufende().lock().unwrap_or_else(|e| e.into_inner()).insert(k.clone()).then_some(Laeuft(k))
    }

    fn besteht(z: &Status) -> bool {
        laufende().lock().unwrap_or_else(|e| e.into_inner()).contains(&z.konfig.datenbank()) || hochladen::fortschritt(z).is_some_and(|f| f.schritt == "notfall")
    }
}

impl Drop for Laeuft {
    fn drop(&mut self) { laufende().lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0); }
}

/// Nach einem gelungenen Hochladen (Schritt in `hochladen::danach`, innerhalb des Laufs): eine
/// Notfallsicherung, wenn sie fällig ist. Ein Fehler ändert am Hochladen nichts.
pub(super) async fn nach_hochladen(z: &Status) {
    match faellig(z).await {
        Ok(true) => {}
        Ok(false) => return,
        Err(f) => {
            tracing::warn!("Notfallsicherung: {}", f.text);
            return;
        }
    }
    hochladen::melden(z, |p| p.schritt = "notfall");
    match lauf(z, "automatisch", true).await {
        Ok(l) => tracing::info!("Notfallsicherung: {} hochgeladen", l.datei.as_deref().unwrap_or("")),
        Err(f) if f.code == "nicht_eingerichtet" || f.code == "webspace_fehlt" || f.code == "sperre_unbestaetigt" => tracing::debug!("Notfallsicherung übersprungen: {}", f.text),
        Err(f) => tracing::warn!("Notfallsicherung gescheitert: {}", f.text),
    }
}

/// Ein Lauf: prüft die Voraussetzungen, baut, lädt hoch, räumt auf und schreibt die Zeile.
async fn lauf(z: &Status, anlass: &'static str, protokollieren: bool) -> Ergebnis<Lauf> {
    if let Some(f) = hindernis(z).await? {
        uebersprungen(z, anlass, &f.text).await?;
        return Err(f);
    }
    match durchfuehren(z).await {
        Ok(h) => {
            let nummer: i64 = sqlx::query_scalar("INSERT INTO notfallsicherungen (anlass, stand, datei, groesse, sha256, meldung) VALUES ($1, 'fertig', $2, $3, $4, $5) RETURNING nummer")
                .bind(anlass)
                .bind(&h.datei)
                .bind(h.groesse as i64)
                .bind(&h.sha256)
                .bind(&h.hinweis)
                .fetch_one(&z.db)
                .await?;
            if protokollieren {
                crate::protokoll::automatisch(&z.db, "notfallsicherung", Some(h.datei.clone()), None).await;
            }
            tracing::info!(geloescht = h.geloescht, "Notfallsicherung {} ({} Bytes)", h.datei, h.groesse);
            lauf_lesen(z, nummer).await
        }
        Err(f) => {
            sqlx::query("INSERT INTO notfallsicherungen (anlass, stand, meldung) VALUES ($1, 'fehlgeschlagen', $2)").bind(anlass).bind(&f.text).execute(&z.db).await?;
            if protokollieren {
                crate::protokoll::automatisch(&z.db, "notfallsicherung", None, Some(&f)).await;
            }
            Err(f)
        }
    }
}

async fn lauf_lesen(z: &Status, nummer: i64) -> Ergebnis<Lauf> {
    Ok(sqlx::query_as::<_, Lauf>(crate::db::sql!("SELECT {SPALTEN} FROM notfallsicherungen WHERE nummer = $1")).bind(nummer).fetch_one(&z.db).await?)
}

/// Ein Übersprung mit demselben Grund wie der letzte Lauf schreibt keine neue Zeile, sondern
/// rückt dessen Zeit vor.
async fn uebersprungen(z: &Status, anlass: &str, grund: &str) -> Ergebnis<()> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let letzter: Option<(i64, String, String, Option<String>)> =
        sqlx::query_as("SELECT nummer, anlass, stand, meldung FROM notfallsicherungen ORDER BY nummer DESC LIMIT 1").fetch_optional(&mut *tx).await?;
    match letzter {
        Some((nummer, a, s, Some(m))) if a == anlass && s == "uebersprungen" && m == grund => {
            sqlx::query(crate::db::sql!("UPDATE notfallsicherungen SET zeit = {JETZT} WHERE nummer = $1", JETZT = crate::db::JETZT)).bind(nummer).execute(&mut *tx).await?;
        }
        _ => {
            sqlx::query("INSERT INTO notfallsicherungen (anlass, stand, meldung) VALUES ($1, 'uebersprungen', $2)").bind(anlass).bind(grund).execute(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

struct Hochgeladen {
    datei: String,
    groesse: u64,
    sha256: String,
    hinweis: Option<String>,
    geloescht: usize,
}

/// Baut die Sicherung im Arbeitsordner, lädt sie hoch und räumt den Arbeitsordner wieder weg.
async fn durchfuehren(z: &Status) -> Ergebnis<Hochgeladen> {
    let empfaenger = betrieb::sicherung_empfaenger(z).await?.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_eingerichtet", "Die Sicherung ist noch nicht eingerichtet."))?;
    let originale = originale_an(z).await?;
    let arbeit = z.konfig.daten.join(ARBEIT);
    arbeit_entfernen(&arbeit);
    let q = betrieb::quelle(z).await?;
    let beginn = Zeitpunkt::jetzt();
    let r = async {
        let (id, fertig, hinweis) = sicherung::notfall_anlegen(&q, &empfaenger, &arbeit, originale, beginn).await?;
        if fertig.groesse > GRENZE {
            return Err(Fehler::neu(
                StatusCode::CONFLICT,
                "zu_gross",
                format!("Die Notfallsicherung wäre größer als {} GiB. Schalte „Originale der Bilder und Dateien mitnehmen“ aus.", GRENZE / (1024 * 1024 * 1024)),
            ));
        }
        let datei = dateiname(beginn, &id);
        let geloescht = hochladen_datei(z, &arbeit.join(format!("{id}.age")), &datei, fertig.groesse, &fertig.sha256).await?;
        Ok(Hochgeladen { datei, groesse: fertig.groesse, sha256: fertig.sha256, hinweis, geloescht })
    }
    .await;
    arbeit_entfernen(&arbeit);
    r
}

fn arbeit_entfernen(arbeit: &Path) {
    match std::fs::remove_dir_all(arbeit) {
        Err(f) if f.kind() != std::io::ErrorKind::NotFound => tracing::warn!("Notfallsicherung: Arbeitsordner {} nicht entfernt: {f}", arbeit.display()),
        _ => {}
    }
}

/// Lädt die fertige Datei nach `publisher/sicherung/<name>` (unter der Sperre des Webspace) und
/// lässt danach nur die neuesten [`BEHALTEN`] liegen. Liefert die Zahl der gelöschten.
async fn hochladen_datei(z: &Status, lokal: &Path, name: &str, groesse: u64, sha256: &str) -> Ergebnis<usize> {
    let _sperre = super::sperren(z).await;
    let (w, s) = webspace::verbinden_eingerichtet(z).await?;
    let r = async {
        let (_, publisher) = w.wurzeln().ok_or_else(|| Fehler::konflikt("Der Webspace ist noch nicht eingerichtet."))?;
        s.ordner_sicherstellen(publisher, ORDNER, RECHTE_PRIVAT).await?;
        let mut datei = tokio::fs::File::open(lokal).await?;
        s.schreiben_mit_rechten(publisher, &format!("{ORDNER}/{name}"), &mut datei, groesse, sha256, RECHTE_PRIVAT, RECHTE_DATEI_PRIVAT).await?;
        aufbewahren(&s, publisher, name).await
    }
    .await;
    s.schliessen().await;
    r
}

/// Lässt in `publisher/sicherung/` die eben hochgeladene (`neu`) und die neuesten anderen liegen,
/// zusammen [`BEHALTEN`] (nach dem Namen, also nach der Zeit), und entfernt Reste abgebrochener
/// Läufe. Andere Einträge bleiben unberührt.
async fn aufbewahren(s: &Sftp, publisher: &str, neu: &str) -> Ergebnis<usize> {
    let liste = s.auflisten(publisher, ORDNER).await?;
    let mut andere: Vec<&str> = liste.iter().filter(|e| e.art == Art::Datei && ist_name(&e.name) && e.name != neu).map(|e| e.name.as_str()).collect();
    andere.sort_unstable();
    let mut geloescht = 0;
    for n in &andere[..andere.len().saturating_sub(BEHALTEN - 1)] {
        if s.loeschen(publisher, &format!("{ORDNER}/{n}")).await? {
            geloescht += 1;
        }
    }
    for e in liste.iter().filter(|e| e.art == Art::Datei && verbindung::ist_vorlaeufig(&e.name)) {
        s.loeschen(publisher, &format!("{ORDNER}/{}", e.name)).await?;
    }
    Ok(geloescht)
}

// ------------------------------------------------------------ Befehle

/// `notfall_hochladen {warten?}`: eine Notfallsicherung jetzt, auch wenn die letzte keine 24
/// Stunden alt ist. Ohne `warten` im Hintergrund (`{gestartet}`, `false`, wenn schon eine läuft
/// oder wartet); mit `warten` der Lauf (wie `letzte` in `webspace_lesen` › `notfall`).
pub async fn hochladen_befehl(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let warten: bool = arg_opt(a, "warten")?.unwrap_or(false);
    let z = k.z.clone();
    if let Some(f) = hindernis(&z).await? {
        uebersprungen(&z, "befehl", &f.text).await?;
        return Err(f);
    }
    let Some(l) = Laeuft::versuchen(&z) else {
        if warten {
            return Err(Fehler::konflikt("Es läuft schon eine Notfallsicherung. Warte, bis sie fertig ist."));
        }
        return Ok(json!({ "gestartet": false }));
    };
    if warten {
        // Der Befehl selbst steht im Protokoll.
        let r = hochladen::als_lauf(&z, "notfall", lauf(&z, "befehl", false)).await;
        drop(l);
        return crate::befehle::wert(r?);
    }
    tokio::spawn(async move {
        if let Err(f) = hochladen::als_lauf(&z, "notfall", lauf(&z, "befehl", true)).await {
            tracing::warn!("Notfallsicherung: {}", f.text);
        }
        drop(l);
    });
    Ok(json!({ "gestartet": true }))
}

/// `notfall_einstellungen_setzen {originale}`.
pub async fn einstellungen_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let originale: bool = arg(a, "originale")?;
    crate::db::einstellung_setzen(&k.z.db, EINSTELLUNG_ORIGINALE, &json!(originale)).await?;
    Ok(json!({ "originale": originale }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen() {
        let t = Zeitpunkt::aus_utc(2026, 12, 7, 9, 5, 3).unwrap();
        let n = dateiname(t, "3f2a9c1e-7b4d-4e8f-9a0b-1c2d3e4f5a6b");
        assert_eq!(n, "notfall-20261207-090503-3f2a9c1e.age");
        assert_eq!(n.len(), 36, "wie in der Migration");
        assert!(ist_name(&n));
        assert_eq!(zeit_im_namen(&n).as_deref(), Some("2026-12-07T09:05:03Z"));
        for n in ["notfall-20261207-090503-3f2a9c1e.age.tmp", "notfall-20261207-090503-3F2A9C1E.age", "notfall-2026120-090503-3f2a9c1e.age", "notfall-20261207-090503-3f2a9c1.age", "x-notfall-20261207-090503-3f2a9c1e.age", ".publisher-0123456789abcdef.tmp"] {
            assert!(!ist_name(n), "{n}");
            assert!(zeit_im_namen(n).is_none());
        }
    }
}
