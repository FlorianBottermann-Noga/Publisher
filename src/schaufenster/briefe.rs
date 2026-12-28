//! Die abgeholten Briefe in der Werkstatt (docs/UMBAU.md › 12.3 „Abholen“, docs/DATENSCHUTZ.md):
//! auflisten, lesen, als gelesen markieren, löschen.
//!
//! Jeder Inhalt ist Text von außen: Die Oberfläche zeigt ihn mit `textContent`, Adressen nicht als
//! Link. Gelöscht ist gelöscht: Die Datenbank überschreibt freie Seiten (`secure_delete`) und leert
//! danach das WAL (`crate::db::wal_leeren`); eine Sicherung von vorher enthält den Brief aber noch.

use crate::befehle::{arg, arg_opt, Kontext};
use crate::fehler::{Ergebnis, Fehler};
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

/// So viele Zeichen der Nachricht zeigt die Liste.
const AUSZUG: usize = 140;

#[derive(sqlx::FromRow)]
struct Zeile {
    id: Vec<u8>,
    datei: String,
    empfangen: String,
    abgeholt: String,
    seite: String,
    sprache: String,
    baustein: String,
    name: String,
    email: String,
    betreff: String,
    nachricht: String,
    einwilligung: Option<bool>,
    gelesen: Option<String>,
}

const SPALTEN: &str = "id, datei, empfangen, abgeholt, seite, sprache, baustein, name, email, betreff, nachricht, einwilligung, gelesen";

/// Ein Brief für die Oberfläche; in der Liste statt der Nachricht ihr Anfang.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Brief {
    id: String,
    /// Der Name im Eingang; sortiert wie `empfangen` und dient als Marke zum Weiterblättern.
    datei: String,
    empfangen: String,
    abgeholt: String,
    seite: String,
    sprache: String,
    baustein: String,
    name: String,
    email: String,
    betreff: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    auszug: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    nachricht: Option<String>,
    einwilligung: Option<bool>,
    gelesen: Option<String>,
}

fn brief(z: Zeile, ganz: bool) -> Brief {
    let id = Uuid::from_slice(&z.id).map(|u| u.to_string()).unwrap_or_default();
    let (auszug, nachricht) = if ganz {
        (None, Some(z.nachricht))
    } else {
        let flach: String = z.nachricht.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut a: String = flach.chars().take(AUSZUG).collect();
        if flach.chars().count() > AUSZUG { a.push('…'); }
        (Some(a), None)
    };
    Brief {
        id,
        datei: z.datei,
        empfangen: z.empfangen,
        abgeholt: z.abgeholt,
        seite: z.seite,
        sprache: z.sprache,
        baustein: z.baustein,
        name: z.name,
        email: z.email,
        betreff: z.betreff,
        auszug,
        nachricht,
        einwilligung: z.einwilligung,
        gelesen: z.gelesen,
    }
}

fn kennung(a: &Value) -> Ergebnis<Uuid> {
    let roh: String = arg(a, "id")?;
    Uuid::parse_str(&roh).map_err(|_| Fehler::nicht_gefunden("Diesen Brief gibt es nicht (mehr)."))
}

fn fehlt() -> Fehler { Fehler::nicht_gefunden("Diesen Brief gibt es nicht (mehr).") }

/// Wie viele Briefe noch ungelesen sind (für die Zahl in der Navigation).
pub async fn ungelesen(db: &crate::db::Pool) -> Ergebnis<i64> { Ok(sqlx::query_scalar("SELECT count(*) FROM briefe WHERE gelesen IS NULL").fetch_one(db).await?) }

/// `briefe_lesen {nurUngelesen?, vor?, anzahl?}`: die neuesten zuerst, ohne die ganze Nachricht.
/// `vor` ist die `datei` des letzten Briefs der vorigen Seite.
pub async fn auflisten(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let nur_ungelesen = arg_opt::<bool>(a, "nurUngelesen")?.unwrap_or(false);
    let vor: Option<String> = arg_opt(a, "vor")?;
    let anzahl = arg_opt::<i64>(a, "anzahl")?.unwrap_or(100).clamp(1, 500);
    let zeilen: Vec<Zeile> = sqlx::query_as(crate::db::sql!(
        "SELECT {SPALTEN} FROM briefe WHERE ($1 = 0 OR gelesen IS NULL) AND ($2 IS NULL OR datei < $2) ORDER BY datei DESC LIMIT $3"
    ))
    .bind(nur_ungelesen)
    .bind(vor)
    .bind(anzahl)
    .fetch_all(&k.z.db)
    .await?;
    let weitere = zeilen.len() as i64 == anzahl;
    let (gesamt, offen): (i64, i64) = sqlx::query_as("SELECT count(*), count(*) FILTER (WHERE gelesen IS NULL) FROM briefe").fetch_one(&k.z.db).await?;
    let briefe: Vec<Brief> = zeilen.into_iter().map(|z| brief(z, false)).collect();
    Ok(json!({ "briefe": briefe, "weitere": weitere, "anzahl": gesamt, "ungelesen": offen }))
}

/// `brief_lesen {id}`: ein Brief ganz. Markiert ihn nicht; das tut `brief_gelesen_setzen`.
pub async fn lesen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let id = kennung(a)?;
    let z: Zeile = sqlx::query_as(crate::db::sql!("SELECT {SPALTEN} FROM briefe WHERE id = $1")).bind(id.as_bytes().as_slice()).fetch_optional(&k.z.db).await?.ok_or_else(fehlt)?;
    crate::befehle::wert(brief(z, true))
}

/// `brief_gelesen_setzen {id, gelesen}`.
pub async fn gelesen_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let id = kennung(a)?;
    let gelesen: bool = arg(a, "gelesen")?;
    let r = if gelesen {
        sqlx::query(crate::db::sql!("UPDATE briefe SET gelesen = coalesce(gelesen, {}) WHERE id = $1", crate::db::JETZT))
    } else {
        sqlx::query("UPDATE briefe SET gelesen = NULL WHERE id = $1")
    }
    .bind(id.as_bytes().as_slice())
    .execute(&k.z.db)
    .await?;
    if r.rows_affected() == 0 { return Err(fehlt()); }
    Ok(json!({ "id": id.to_string(), "gelesen": gelesen, "ungelesen": ungelesen(&k.z.db).await? }))
}

/// `brief_loeschen {id}`: endgültig (die Oberfläche fragt vorher).
pub async fn loeschen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let id = kennung(a)?;
    let r = sqlx::query("DELETE FROM briefe WHERE id = $1").bind(id.as_bytes().as_slice()).execute(&k.z.db).await?;
    if r.rows_affected() == 0 { return Err(fehlt()); }
    // `secure_delete` allein lässt die alte Fassung im WAL stehen (crate::db::wal_leeren).
    crate::db::wal_leeren(&k.z.db).await?;
    Ok(json!({ "id": id.to_string(), "geloescht": true, "ungelesen": ungelesen(&k.z.db).await? }))
}
