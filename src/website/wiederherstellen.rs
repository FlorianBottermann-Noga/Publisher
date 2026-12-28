//! Eine frühere Veröffentlichung wiederherstellen (ab Etappe 1 von docs/VEREINFACHUNG.md):
//! `website_stand_wiederherstellen {nummer, warten?}`.
//!
//! Der Kern hält die aktuelle und die vorige Veröffentlichung immer, ältere bis zu
//! [`super::aufraeumen::AUFBEWAHRUNG_TAGE`] Tage. Wiederherstellen veröffentlicht einen dieser
//! Stände erneut als neue Veröffentlichung: gebaut und, mit Webspace, hochgeladen und abgeglichen
//! wie jede andere. Der Entwurf bleibt, wie er ist; was er anders hat, wartet danach wieder auf
//! „Veröffentlichen“.
//!
//! - **Texte und Seiten:** Ihre Website-Fassung (Ort, Revision, Titelbild, Datum) folgt dem Stand
//!   (`inhalte::website_fassung_angleichen`). Sonst nähme das nächste „Veröffentlichen“ ungefragt
//!   die spätere wieder mit. Der Wunsch (Ort, „Erscheint am“) bleibt.
//! - **Gelöscht bleibt gelöscht:** Enthält der Stand eine Seite oder einen Text, die es
//!   nicht mehr gibt oder die im Papierkorb liegen, lässt er sich nicht
//!   wiederherstellen (409, `grund: geloescht`). Bilder entstehen in der öffentlichen Ablage neu
//!   (`medien::fuer_veroeffentlichung`); eines, das es nicht mehr gibt oder das im Papierkorb
//!   liegt, fehlt (Warnung).
//! - **Schutz geht vor (AGENTS.md Regel 10):** Was heute geschützt ist (im Entwurf oder in der
//!   aktuellen Veröffentlichung), im Stand aber nicht, sperrt das Wiederherstellen (409,
//!   `grund: schutz`). Geschützte Inhalte des Stands brauchen ihren Schlüssel
//!   (`statik::schutz_pruefen`); sie gehen mit dem heutigen hinaus.
//! - Nur Stände ab Format 5 (Schutz an Texten, [`AB_FORMAT`]). Ein Stand vor Format 6 hat weder
//!   Favicon noch Kontaktformular; er geht mit denen von heute hinaus.

/// Das älteste Format, das sich wiederherstellen lässt.
const AB_FORMAT: u32 = 5;
use crate::befehle::{arg, arg_opt, Kontext};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use crate::zeit::Zeitpunkt;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use uuid::Uuid;

/// Die früheren Veröffentlichungen, die sich wiederherstellen lassen, neueste zuerst:
/// `[{nummer, erstellt}]` (für `website_veroeffentlichung` › `frueher`).
pub(super) async fn frueher(z: &Status) -> Ergebnis<Vec<Value>> {
    let zeilen: Vec<(i32, Zeitpunkt)> = sqlx::query_as(
        "SELECT nummer, erstellt FROM veroeffentlichungen WHERE nummer < (SELECT MAX(nummer) FROM veroeffentlichungen) \
         AND json_extract(inhalt, '$.format') >= $1 ORDER BY nummer DESC",
    )
    .bind(AB_FORMAT)
    .fetch_all(&z.db)
    .await?;
    Ok(zeilen.into_iter().map(|(nummer, erstellt)| json!({ "nummer": nummer, "erstellt": erstellt })).collect())
}

fn namen(liste: Vec<String>) -> String { liste.iter().map(|n| format!("„{n}“")).collect::<Vec<_>>().join(", ") }

pub(super) async fn wiederherstellen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let nummer: i32 = arg(a, "nummer")?;
    let warten: bool = arg_opt(a, "warten")?.unwrap_or(false);
    let z = &k.z;
    // Dieselbe Sperre wie jede Veröffentlichung: fortlaufende Nummern, Ablage unangetastet.
    let sperre = super::aufraeumen::ablage_sperren(z).await;
    let erstellt: Option<Zeitpunkt> = sqlx::query_scalar("SELECT erstellt FROM veroeffentlichungen WHERE nummer = $1").bind(nummer).fetch_optional(&z.db).await?;
    let erstellt = erstellt.ok_or_else(|| Fehler::nicht_gefunden("Diese Veröffentlichung gibt es nicht mehr."))?;
    let (aktuell, aktuell_erstellt) = super::letzter_kopf(&z.db).await?.ok_or_else(|| Fehler::nicht_gefunden("Diese Veröffentlichung gibt es nicht mehr."))?;
    if nummer == aktuell { return Err(Fehler::konflikt("Diese Veröffentlichung ist die aktuelle.")); }
    let mut stand = (*super::stand_laden(z, nummer, erstellt).await?).clone();
    if stand.format < AB_FORMAT {
        return Err(Fehler::konflikt("Diese Veröffentlichung stammt aus einer früheren Fassung von Publisher und lässt sich nicht wiederherstellen."));
    }

    // Gelöscht bleibt gelöscht.
    let ids = |v: Vec<Uuid>| crate::db::kennungen(&v);
    let da: BTreeSet<Uuid> = sqlx::query_scalar("SELECT id FROM texte WHERE geloescht_am IS NULL AND id IN (SELECT unhex(value) FROM json_each($1))")
        .bind(ids(stand.texte.iter().map(|t| t.id).chain(stand.seiten.iter().map(|s| s.id)).collect())).fetch_all(&z.db).await?.into_iter().collect();
    let geloescht: Vec<String> = stand.seiten.iter().filter(|s| !da.contains(&s.id)).map(|s| s.titel.clone())
        .chain(stand.texte.iter().filter(|t| !da.contains(&t.id)).map(|t| t.titel.clone()))
        .collect();
    if !geloescht.is_empty() {
        return Err(Fehler::konflikt(format!(
            "Diese Veröffentlichung enthält, was du inzwischen gelöscht hast: {}. Gelöscht bleibt gelöscht: Wähle eine neuere Veröffentlichung oder stelle es zuerst wieder her.",
            namen(geloescht)
        ))
        .mit_details(json!({ "grund": "geloescht" })));
    }

    // Schutz geht vor: nichts, was heute geschützt ist, kommt ungeschützt zurück.
    let mut heute: BTreeSet<Uuid> = sqlx::query_scalar("SELECT id FROM texte WHERE website_schutz IS NOT NULL")
        .fetch_all(&z.db).await?.into_iter().collect();
    heute.extend(crate::statik::geschuetzte_inhalte(&*super::stand_laden(z, aktuell, aktuell_erstellt).await?));
    let ungeschuetzt: Vec<String> = stand.seiten.iter().filter(|s| !s.schutz.aktiv && heute.contains(&s.id)).map(|s| s.titel.clone())
        .chain(stand.texte.iter().filter(|t| !t.geschuetzt() && heute.contains(&t.id)).map(|t| t.titel.clone()))
        .collect();
    if !ungeschuetzt.is_empty() {
        return Err(Fehler::konflikt(format!(
            "In dieser Veröffentlichung war noch ohne Passwort, was heute geschützt ist: {}. Wiederherstellen hebt keinen Schutz auf; wähle eine neuere Veröffentlichung.",
            namen(ungeschuetzt)
        ))
        .mit_details(json!({ "grund": "schutz" })));
    }
    crate::statik::schutz_pruefen(z, &stand.seiten, &stand.texte).await?;

    // Die Bilder entstehen in der öffentlichen Ablage neu.
    let mut warnungen = Vec::new();
    for id in stand.medien.keys().copied().collect::<Vec<_>>() {
        match crate::medien::fuer_veroeffentlichung(z, id).await {
            Ok(kopie) => {
                if let Some(m) = stand.medien.get_mut(&id) {
                    (m.sha256, m.typ, m.name, m.breite, m.hoehe) = (kopie.sha256, kopie.typ, kopie.name, Some(kopie.breite), Some(kopie.hoehe));
                }
            }
            Err(f) => {
                if let Some(m) = stand.medien.remove(&id) { warnungen.push(format!("Das Bild „{}“ fehlt in der wiederhergestellten Website. {}", m.name, f.text)); }
            }
        }
    }
    for t in stand.texte.iter_mut() {
        t.medien.retain(|m| stand.medien.contains_key(m));
        t.vorschaubild = t.vorschaubild.filter(|m| stand.medien.contains_key(m));
    }
    stand.warnungen.extend(warnungen.iter().cloned());

    let inhalt = serde_json::to_value(&stand)?;
    let mut tx = crate::db::schreiben(&z.db).await?;
    let vorher = super::stand_laden(z, aktuell, aktuell_erstellt).await?;
    sqlx::query("INSERT INTO veroeffentlichungen (nummer, inhalt) VALUES ($1, $2)").bind(aktuell + 1).bind(&inhalt).execute(&mut *tx).await?;
    crate::inhalte::website_fassung_angleichen(&mut tx, &stand).await?;
    crate::inhalte::nach_veroeffentlichung(&mut tx, Some(&vorher), &stand, aktuell + 1).await?;
    tx.commit().await?;
    drop(sperre);
    crate::statik::schluessel_aufraeumen(z).await;
    if let Err(f) = super::aufraeumen::ablage_aufraeumen(z).await { tracing::warn!("Öffentliche Ablage: {}", f.text); }
    crate::statik::nachziehen(z).await;
    let hochladen = crate::schaufenster::nach_veroeffentlichen(z, warten).await?;
    let mut v = super::veroeffentlichung_stand(k).await?;
    v["wiederhergestellt"] = json!(nummer);
    v["warnungen"] = json!(warnungen);
    v["hochladen"] = json!(hochladen);
    Ok(v)
}
