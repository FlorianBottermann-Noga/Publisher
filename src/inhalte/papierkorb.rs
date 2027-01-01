//! Papierkorb der Texte (docs/OBERFLAECHE.md › Papierkorb der Texte).
//!
//! `text_loeschen` legt einen Text hierher, statt ihn zu löschen. Er bleibt mit Revisionen und
//! Fassungen erhalten, gilt aber für alle übrigen Befehle als nicht vorhanden: keine Liste, kein
//! Editor, keine Website (ab der nächsten Veröffentlichung).
//!
//! Endgültig gelöscht wird ein Text von Hand (`text_endgueltig_loeschen`, `papierkorb_leeren`)
//! oder von [`aufraeumen`] im Hintergrund nach [`TAGE`] Tagen. Die Frist ist fest
//! (docs/VEREINFACHUNG.md 4.8) und gilt wie für Dateien im Papierkorb der Bibliothek. Ein Eintrag
//! `papierkorb.tage` aus älteren Fassungen bleibt in `einstellungen` liegen und gilt nicht mehr.

use super::texte::{self, TextKopf};
use crate::db::{Tx, JETZT};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use crate::zeit::{Dauer, Zeitpunkt};
use serde_json::{json, Value};
use uuid::Uuid;

/// So viele Tage bleibt, was im Papierkorb liegt (Texte und Dateien).
pub const TAGE: i64 = 30;
/// Höchstens so viele Texte löscht ein `papierkorb_leeren` auf einmal.
pub const MAX_LEEREN: usize = 5000;

/// Was vor diesem Zeitpunkt in den Papierkorb kam, hat seine Frist hinter sich.
pub fn grenze() -> Zeitpunkt { Zeitpunkt::jetzt() - Dauer::tage(TAGE) }

/// Legt den Text in den Papierkorb (aus `texte::loeschen`) und liefert, wann er endgültig
/// gelöscht wird.
pub(super) async fn hineinlegen(tx: &mut Tx<'_>, id: Uuid) -> Ergebnis<Zeitpunkt> {
    let geloescht: Zeitpunkt = sqlx::query_scalar(crate::db::sql!("UPDATE texte SET geloescht_am = {JETZT} WHERE id = $1 RETURNING geloescht_am"))
        .bind(id)
        .fetch_one(&mut **tx)
        .await?;
    Ok(geloescht + Dauer::tage(TAGE))
}

#[derive(sqlx::FromRow)]
struct Zeile {
    id: Uuid,
    titel: String,
    beschreibung: String,
    sprache: String,
    woerter: i64,
    geaendert: Zeitpunkt,
    geloescht_am: Zeitpunkt,
    vorgemerkt: bool,
    online: bool,
}

/// `texte_papierkorb`: die Texte im Papierkorb, zuletzt gelöschte zuerst, mit der Frist. Texte,
/// deren Frist abgelaufen ist, fehlen schon, auch bevor das Aufräumen sie löscht.
pub async fn liste(z: &Status) -> Ergebnis<Value> {
    let zeilen: Vec<Zeile> = sqlx::query_as(
        "SELECT t.id, t.titel, t.beschreibung, (SELECT w.sprache FROM website w WHERE w.id = 1) AS sprache, t.woerter, t.geaendert, t.geloescht_am, t.veroeffentlicht AS vorgemerkt, \
         (t.website_online_revision IS NOT NULL) AS online \
         FROM texte t WHERE t.geloescht_am IS NOT NULL AND t.geloescht_am > $1 ORDER BY t.geloescht_am DESC, t.id",
    )
    .bind(grenze())
    .fetch_all(&z.db)
    .await?;
    let texte: Vec<Value> = zeilen
        .into_iter()
        .map(|t| {
            json!({
                "id": t.id, "titel": t.titel, "beschreibung": t.beschreibung, "sprache": t.sprache,
                "woerter": t.woerter, "geaendert": t.geaendert,
                "geloeschtAm": t.geloescht_am, "endgueltigAm": t.geloescht_am + Dauer::tage(TAGE),
                // Vorgemerkt bleibt ein Text auch im Papierkorb; wiederhergestellt geht er mit der
                // nächsten Veröffentlichung wieder online. `online`: noch auf der Website, bis
                // zur nächsten Veröffentlichung.
                "vorgemerkt": t.vorgemerkt, "online": t.online,
            })
        })
        .collect();
    Ok(json!({ "texte": texte, "tage": TAGE }))
}

/// `text_wiederherstellen {id}`: holt einen Text aus dem Papierkorb zurück, unverändert (Inhalt,
/// Revision, Vormerkung, Adresse). Schon wiederhergestellt ist kein Fehler; ein Text, den es nicht
/// (mehr) gibt oder dessen Frist abgelaufen ist, ist 404.
pub async fn wiederherstellen(z: &Status, id: Uuid) -> Ergebnis<Value> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let zurueck: Option<i64> = sqlx::query_scalar(
        "UPDATE texte SET geloescht_am = NULL WHERE id = $1 AND geloescht_am IS NOT NULL AND geloescht_am > $2 RETURNING revision",
    )
    .bind(id)
    .bind(grenze())
    .fetch_optional(&mut *tx)
    .await?;
    let aktiv: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1 AND geloescht_am IS NULL)").bind(id).fetch_one(&mut *tx).await?;
    if !aktiv {
        return Err(texte::nicht_gefunden());
    }
    texte::startseite_zurueck(&mut tx, id).await?;
    let kopf: TextKopf = texte::kopf_nach_aenderung(&mut tx, id).await?;
    tx.commit().await?;
    Ok(json!({ "ok": true, "wiederhergestellt": zurueck.is_some(), "text": kopf }))
}

fn nicht_im_papierkorb() -> Fehler {
    Fehler::neu(axum::http::StatusCode::CONFLICT, "nicht_im_papierkorb", "Endgültig löschen lassen sich nur Texte im Papierkorb. Lösche den Text zuerst.")
}

/// Löscht Texte aus dem Papierkorb endgültig, mit Revisionen, Zuordnungen und Verlauf.
/// Texte, die gerade nicht im Papierkorb liegen, bleiben unberührt.
async fn endgueltig(tx: &mut Tx<'_>, ids: &[Uuid]) -> Ergebnis<Vec<Uuid>> {
    Ok(sqlx::query_scalar("DELETE FROM texte WHERE id IN (SELECT unhex(value) FROM json_each($1)) AND geloescht_am IS NOT NULL RETURNING id")
        .bind(crate::db::kennungen(ids))
        .fetch_all(&mut **tx)
        .await?)
}

/// `text_endgueltig_loeschen {id}`: nur für einen Text im Papierkorb (sonst 409
/// `nicht_im_papierkorb`, damit kein Aufruf am Papierkorb vorbei löscht). Ein schon endgültig
/// gelöschter Text ist kein Fehler.
pub async fn endgueltig_loeschen(z: &Status, id: Uuid) -> Ergebnis<bool> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let weg = endgueltig(&mut tx, &[id]).await?;
    if weg.is_empty() {
        let aktiv: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1)").bind(id).fetch_one(&mut *tx).await?;
        if aktiv {
            return Err(nicht_im_papierkorb());
        }
    }
    tx.commit().await?;
    Ok(!weg.is_empty())
}

/// `papierkorb_leeren {ids}`: löscht die genannten Texte endgültig, soweit sie im Papierkorb
/// liegen. Die Oberfläche schickt die Texte, die sie zeigt: Was gerade erst gelöscht wurde,
/// verschwindet so nicht ungesehen.
pub async fn leeren(z: &Status, ids: &[Uuid]) -> Ergebnis<u64> {
    if ids.len() > MAX_LEEREN {
        return Err(Fehler::ungueltig(format!("Höchstens {MAX_LEEREN} Texte auf einmal.")));
    }
    let mut tx = crate::db::schreiben(&z.db).await?;
    let weg = endgueltig(&mut tx, ids).await?;
    tx.commit().await?;
    Ok(weg.len() as u64)
}

/// Löscht alle Texte, deren Frist abgelaufen ist (Hintergrund, `betrieb`). Jeder steht danach im
/// Protokoll (`automatisch`, `papierkorb_frist_abgelaufen`, mit seiner Kennung).
pub async fn aufraeumen(z: &Status) -> Ergebnis<u64> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let faellig: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM texte WHERE geloescht_am IS NOT NULL AND geloescht_am <= $1 ORDER BY geloescht_am LIMIT 1000")
            .bind(grenze())
            .fetch_all(&mut *tx)
            .await?;
    if faellig.is_empty() {
        return Ok(0);
    }
    let weg = endgueltig(&mut tx, &faellig).await?;
    tx.commit().await?;
    for id in &weg {
        crate::protokoll::automatisch(&z.db, "papierkorb_frist_abgelaufen", Some(id.to_string()), None).await;
    }
    Ok(weg.len() as u64)
}
