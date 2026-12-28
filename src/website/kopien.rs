//! Die Bilder der neuesten Veröffentlichung für die Oberfläche (ab 1.0.0):
//! `GET /api/website/kopie/<sha256>`.
//!
//! Die Oberfläche zeigt damit, was veröffentlicht ist: die öffentliche Fassung eines Texts
//! (`text_oeffentliche_fassung_lesen`) und die Kacheln der veröffentlichten Fassung. Die Website
//! selbst gibt es nur noch als erzeugten Ordner, und den zeigt die Vorschau in eigener Herkunft
//! (docs/UMBAU.md 12.2); in der Herkunft der Werkstatt antwortet unter `/medien/…` nichts mehr.
//!
//! Ausgeliefert wird nur, was die neueste Veröffentlichung als Bild nennt (die Datei ohne
//! Metadaten, die auch auf dem Webspace liegt), aus der öffentlichen Ablage und nur als Bild, das
//! jeder Browser sicher darstellt (`medien::ist_bild`, kein SVG). Bilder geschützter Inhalte
//! auch: Die Werkstatt gehört dem Betreiber. Logos kommen über `GET /api/website/logo/<sha256>`
//! (`rahmen`).

use crate::fehler::Fehler;
use crate::web::Status;
use axum::extract::{Path, State};
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;

/// Die Adresse einer Kopie für die Oberfläche.
pub fn adresse(sha: &str) -> String { format!("/api/website/kopie/{sha}") }

pub fn routen() -> Router<Status> { Router::new().route("/api/website/kopie/{sha}", get(ausliefern)) }

async fn ausliefern(State(z): State<Status>, Path(sha): Path<String>) -> Response {
    let nicht = || Fehler::nicht_gefunden("Dieses Bild gehört nicht zur Veröffentlichung.").into_response();
    if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) { return nicht(); }
    let stand = match super::letzter_stand(&z).await {
        Ok(Some((_, _, s))) => s,
        Ok(None) => return nicht(),
        Err(f) => return f.into_response(),
    };
    let Some(typ) = stand.medium_mit_hash(&sha).map(|m| m.typ.split(';').next().unwrap_or("").trim().to_ascii_lowercase()).filter(|t| crate::medien::ist_bild(t)) else { return nicht() };
    let inhalt = match tokio::fs::read(z.konfig.daten.join("oeffentlich").join(&sha)).await {
        Ok(b) => b,
        Err(_) => {
            tracing::warn!("Öffentliche Kopie {sha} fehlt in der Ablage");
            return nicht();
        }
    };
    let mut r = inhalt.into_response();
    let k = r.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&typ) { k.insert(header::CONTENT_TYPE, v); }
    k.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=3600"));
    k.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; sandbox"));
    r
}
