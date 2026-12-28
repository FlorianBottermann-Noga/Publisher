//! Der fachliche Verlauf eines Texts (`text_ereignisse`, docs/TEXTE.md).
//!
//! Nur anfügend (ein Trigger verbietet Ändern und Löschen). Jede Stelle, die fachlich etwas am
//! Text ändert, legt ihren Eintrag in derselben Transaktion ab: Anlegen, Bearbeiten (je Text und
//! Tag einmal), Vormerken, Veröffentlichen und Zurückziehen der Website, Passwortschutz, Blogbild.
//! `daten` trägt Kennungen, Revisionen und Stufen, nie Passwörter oder Texte.

use crate::db::JETZT;
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::SqliteConnection;
use uuid::Uuid;
use crate::zeit::{Datum, Zeitpunkt};

/// Die Arten des Verlaufs (wie der CHECK der Tabelle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    Angelegt,
    Bearbeitet,
    WebsiteVorgemerkt,
    WebsiteVeroeffentlicht,
    WebsiteZurueckgezogen,
    /// Passwortschutz auf der Website gesetzt, geändert, entfernt oder die Option geändert;
    /// `daten.aktion`, nie Passwort oder Hash.
    WebsiteSchutz,
    /// Blogbild des Arbeitsstands gesetzt oder entfernt; `daten.medium`, `daten.vorher`. Die
    /// Website übernimmt es erst mit der nächsten Vormerkung.
    Blogbild,
}

impl Art {
    pub fn name(self) -> &'static str {
        match self {
            Art::Angelegt => "angelegt",
            Art::Bearbeitet => "bearbeitet",
            Art::WebsiteVorgemerkt => "website_vorgemerkt",
            Art::WebsiteVeroeffentlicht => "website_veroeffentlicht",
            Art::WebsiteZurueckgezogen => "website_zurueckgezogen",
            Art::WebsiteSchutz => "website_schutz",
            Art::Blogbild => "blogbild",
        }
    }
}

/// Ein neuer Eintrag.
#[derive(Clone, Debug)]
pub struct Eintrag {
    pub text: Uuid,
    pub revision: Option<i64>,
    pub art: Art,
    pub daten: Value,
}

impl Eintrag {
    pub fn neu(text: Uuid, art: Art, revision: Option<i64>) -> Eintrag {
        Eintrag { text, revision, art, daten: json!({}) }
    }
    pub fn daten(mut self, d: Value) -> Eintrag {
        self.daten = d;
        self
    }
}

/// Legt einen Eintrag in der offenen Verbindung bzw. Transaktion ab.
pub async fn eintragen(c: &mut SqliteConnection, e: &Eintrag) -> Ergebnis<()> {
    sqlx::query("INSERT INTO text_ereignisse (text_id, revision, art, daten) VALUES ($1, $2, $3, $4)")
        .bind(e.text)
        .bind(e.revision)
        .bind(e.art.name())
        .bind(Json(&e.daten))
        .execute(&mut *c)
        .await?;
    Ok(())
}

/// `bearbeitet`: höchstens ein Eintrag je Text und Tag (UTC); die erste Revision des Tages steht
/// darin, die übrigen zählt die Ansicht aus den Revisionen.
pub async fn bearbeitet(c: &mut SqliteConnection, text: Uuid, revision: i64) -> Ergebnis<()> {
    sqlx::query(crate::db::sql!(
        "INSERT INTO text_ereignisse (text_id, revision, art, daten, tag) VALUES ($1, $2, 'bearbeitet', $3, substr({JETZT}, 1, 10)) \
         ON CONFLICT (text_id, tag) WHERE art = 'bearbeitet' DO NOTHING"
    ))
    .bind(text)
    .bind(revision)
    .bind(Json(json!({})))
    .execute(&mut *c)
    .await?;
    Ok(())
}

// ------------------------------------------------------------ Lesen

#[derive(sqlx::FromRow)]
struct Zeile {
    id: i64,
    revision: Option<i64>,
    art: String,
    zeit: Zeitpunkt,
    daten: Json<Value>,
    tag: Option<Datum>,
}

/// `text_verlauf {id, letzte?}` → `{eintraege: [{id, zeit, art, revision?, revisionen?: {von,
/// bis, anzahl}, daten}], weitere}`, ältester zuerst; mit `letzte` nur die letzten so
/// vielen Einträge (für die kompakte Übersicht der Liste, `weitere` sagt, ob es davor noch welche
/// gibt).
pub async fn text_verlauf(z: &Status, text: Uuid, letzte: Option<i64>) -> Ergebnis<Value> {
    let mut c = z.db.acquire().await?;
    let da: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1 AND geloescht_am IS NULL)").bind(text).fetch_one(&mut *c).await?;
    if !da { return Err(fehlt()); }
    let mut zeilen: Vec<Zeile> = sqlx::query_as(
        "SELECT id, revision, art, zeit, daten, tag FROM text_ereignisse \
         WHERE text_id = $1 ORDER BY zeit, id LIMIT 10000",
    )
    .bind(text)
    .fetch_all(&mut *c)
    .await?;
    let mut weitere = false;
    if let Some(n) = letzte {
        let n = n.clamp(1, 100) as usize;
        if zeilen.len() > n {
            weitere = true;
            zeilen.drain(..zeilen.len() - n);
        }
    }
    let mut aus = Vec::new();
    for e in zeilen {
        let mut v = json!({
            "id": e.id,
            "zeit": e.zeit,
            "art": e.art,
            "revision": e.revision,
            "daten": e.daten.0,
        });
        if e.art == "bearbeitet" {
            if let Some(tag) = e.tag {
                v["revisionen"] = revisionen_des_tages(&mut c, text, tag, e.revision.unwrap_or(0)).await?;
            }
        }
        aus.push(v);
    }
    Ok(json!({ "eintraege": aus, "weitere": weitere }))
}

/// Die Revisionen eines Tages ab der ersten Revision des Eintrags. Die Revision beim Anlegen zählt
/// nie mit.
async fn revisionen_des_tages(c: &mut SqliteConnection, text: Uuid, tag: Datum, ab: i64) -> Ergebnis<Value> {
    let (von, bis, anzahl): (Option<i64>, Option<i64>, i64) = sqlx::query_as(
        "SELECT min(revision), max(revision), count(*) FROM text_revisionen r \
         WHERE text_id = $1 AND substr(gespeichert, 1, 10) = $2 AND revision >= $3 \
         AND NOT EXISTS (SELECT 1 FROM text_ereignisse a WHERE a.text_id = r.text_id AND a.art = 'angelegt' AND a.revision = r.revision)",
    )
    .bind(text)
    .bind(tag)
    .bind(ab)
    .fetch_one(&mut *c)
    .await?;
    Ok(json!({ "von": von, "bis": bis, "anzahl": anzahl }))
}

pub fn fehlt() -> Fehler { super::texte::nicht_gefunden() }
