//! Die Seiten ziehen in die Texte um (Etappe 2c von docs/VEREINFACHUNG.md, Migration 0010).
//!
//! Die Migration legt jede frühere Seite als Text mit Ort `seite` an (dieselbe Kennung, Adresse
//! und derselbe Schutz) und merkt sich ihre Bausteine, bei der Startseite dazu die Kacheln, in
//! `umzug_seiten`. Übersetzen kann SQL die Bausteine nicht; das tut hier `bausteine::aus_seite`,
//! einmal beim ersten Öffnen danach. Jede Seite bekommt ihre Blöcke als Revision 1, und ihre Zeile
//! verlässt `umzug_seiten`, alles in einer Transaktion. Kacheln gibt es nicht mehr: An ihrer
//! Stelle zeigt die Startseite die neuesten Beiträge (`textliste`), wenn sie noch keine Liste hat.

use super::stand::Baustein;
use crate::db;
use crate::fehler::Ergebnis;
use crate::inhalte::texte::{woerter_zaehlen, Block};
use serde_json::{json, Value};
use uuid::Uuid;

pub async fn seiten_umziehen(pool: &db::Pool) -> Ergebnis<()> {
    let mut tx = db::schreiben(pool).await?;
    let zeilen: Vec<(Uuid, Value, Value)> = sqlx::query_as("SELECT id, bausteine, kacheln FROM umzug_seiten").fetch_all(&mut *tx).await?;
    if zeilen.is_empty() { return Ok(()); }
    let sprache: String = sqlx::query_scalar("SELECT sprache FROM website WHERE id = 1").fetch_one(&mut *tx).await?;
    let email = super::darstellung::woerter(&sprache).email;
    for (id, bausteine, kacheln) in zeilen {
        let alt: Vec<Baustein> = serde_json::from_value(bausteine).unwrap_or_else(|e| {
            tracing::error!("Die Bausteine der Seite {id} sind nicht lesbar und entfallen beim Umzug: {e}");
            Vec::new()
        });
        let mut bloecke: Vec<Block> = serde_json::from_value(super::bausteine::aus_seite(&alt, email))?;
        if kacheln.as_array().is_some_and(|k| !k.is_empty()) && !alt.iter().any(|b| b.art == "textliste") {
            bloecke.push(serde_json::from_value(json!({ "id": "neueste", "art": "textliste", "text": "" }))?);
        }
        let woerter = woerter_zaehlen(&bloecke);
        let bloecke = sqlx::types::Json(&bloecke);
        sqlx::query("UPDATE texte SET bloecke = $2, woerter = $3 WHERE id = $1").bind(id).bind(bloecke).bind(woerter).execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO text_revisionen (text_id, revision, titel, beschreibung, bloecke, woerter, gespeichert) \
             SELECT id, revision, titel, beschreibung, $2, $3, geaendert FROM texte WHERE id = $1",
        )
        .bind(id)
        .bind(bloecke)
        .bind(woerter)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM umzug_seiten WHERE id = $1").bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}
