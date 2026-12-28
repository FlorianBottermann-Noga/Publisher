//! Auslieferung der Oberfläche aus ihrem Ordner (`konfig.oberflaeche`, ohne Website der der
//! Werkstatt):
//!
//! - `/admin/gemeinsam/…`   Gestaltungssystem, Schriften, Symbole, Kernskripte (`gemeinsam/`)
//! - `/admin/…`             die Oberfläche (`backend/`); jeder Seitenweg liefert `index.html`
//!
//! Die Oberfläche wechselt ihre Seiten über die History-API (`/admin/einstellungen/protokoll`).
//! Jeder solche Seitenweg (kein Abschnitt `gemeinsam` oder `app` vorn, keine bekannte Dateiendung
//! am Ende) liefert `backend/index.html`.
//!
//! Pfade werden streng geprüft (keine `..`, keine versteckten Dateien, nur bekannte Dateiarten)
//! und nach dem Auflösen von Verknüpfungen noch einmal gegen den Ordner.

use crate::web::Status;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use std::path::PathBuf;
use std::sync::Arc;

/// Wer die Oberfläche ausliefert, kennt ihren Ordner: die geöffnete Website ([`Status`]) oder die
/// Werkstatt ohne Website ([`Ort`]).
pub trait MitOberflaeche: Clone + Send + Sync + 'static {
    fn oberflaeche(&self) -> &std::path::Path;
}

impl MitOberflaeche for Status {
    fn oberflaeche(&self) -> &std::path::Path { &self.konfig.oberflaeche }
}

/// Nur der Ordner der Oberfläche (für die Werkstatt ohne geöffnete Website).
#[derive(Clone, Debug)]
pub struct Ort(Arc<PathBuf>);

impl Ort {
    pub fn neu(ordner: PathBuf) -> Ort { Ort(Arc::new(ordner)) }
}

impl MitOberflaeche for Ort {
    fn oberflaeche(&self) -> &std::path::Path { &self.0 }
}

/// Die Oberfläche liegt unter `/admin/`; `/` leitet dorthin (`website::routen`). Die Website selbst
/// zeigt nur die Vorschau in eigener Herkunft (`website::vorschau_app`). Ohne geöffnete Website
/// liefert die Werkstatt dieselben Wege (`werkstatt::app`); die Oberfläche zeigt dann Einrichtung
/// oder Liste.
pub fn routen<S: MitOberflaeche>() -> Router<S> {
    Router::new()
        .route("/admin", get(|| async { umleiten("/admin/") }))
        .route("/admin/", get(backend_start::<S>))
        .route("/admin/gemeinsam/{*pfad}", get(gemeinsam_datei::<S>))
        .route("/admin/{*pfad}", get(backend_datei::<S>))
}

fn umleiten(ziel: &'static str) -> Response {
    (StatusCode::FOUND, [(header::LOCATION, HeaderValue::from_static(ziel)), (header::CACHE_CONTROL, HeaderValue::from_static("no-store"))]).into_response()
}

fn nicht_gefunden() -> Response {
    (StatusCode::NOT_FOUND, [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))], "Nicht gefunden.").into_response()
}

/// Feste Dateiarten; alles andere wird nicht ausgeliefert.
pub(crate) fn dateiart(pfad: &str) -> Option<&'static str> {
    let endung = pfad.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match endung.as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "txt" => "text/plain; charset=utf-8",
        _ => return None,
    })
}

/// Prüft einen Pfad aus der Adresse und liefert ihn als relativen Pfad, oder `None`.
/// Erlaubt sind Abschnitte aus Buchstaben, Ziffern, `-`, `_`, `.`, die nicht mit `.` beginnen.
pub(crate) fn sicherer_pfad(roh: &str) -> Option<PathBuf> {
    let roh = roh.trim_start_matches('/');
    let roh = if roh.is_empty() || roh.ends_with('/') { format!("{roh}index.html") } else { roh.to_string() };
    if roh.len() > 300 {
        return None;
    }
    let mut p = PathBuf::new();
    for teil in roh.split('/') {
        let gueltig = !teil.is_empty()
            && !teil.starts_with('.')
            && teil.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
        if !gueltig {
            return None;
        }
        p.push(teil);
    }
    Some(p)
}

/// Hängt an jedes Skript und Stylesheet, das eine Seite der Oberfläche einbindet
/// (`src="/….js"`, `href="/….css"`), die Fassung an (`?v=1.0.0`). Nach einem Update lädt die
/// Web-Engine damit jede Datei neu, statt eine alte aus ihrem Zwischenspeicher neben neue zu
/// stellen.
fn mit_fassung(text: &str) -> String {
    let mut aus = String::with_capacity(text.len() + 1024);
    let mut rest = text;
    while let Some(i) = rest.find("=\"/") {
        let anfang = i + 2;
        aus.push_str(&rest[..anfang]);
        rest = &rest[anfang..];
        let ende = rest.find('"').unwrap_or(rest.len());
        let adresse = &rest[..ende];
        aus.push_str(adresse);
        if !adresse.contains('?') && (adresse.ends_with(".js") || adresse.ends_with(".css")) {
            aus.push_str("?v=");
            aus.push_str(crate::konfig::FASSUNG);
        }
        rest = &rest[ende..];
    }
    aus.push_str(rest);
    aus
}

/// Liefert eine Datei aus `oberflaeche/<bereich>/` mit ETag und `Cache-Control: no-cache`.
pub async fn datei<S: MitOberflaeche>(s: &S, bereich: &str, roh: &str, h: &HeaderMap) -> Response {
    datei_aus(&s.oberflaeche().join(bereich), roh, h).await
}

/// Wie [`datei`], aus einem beliebigen Ordner.
pub(crate) async fn datei_aus(ordner: &std::path::Path, roh: &str, h: &HeaderMap) -> Response {
    let Some(rel) = sicherer_pfad(roh) else { return nicht_gefunden() };
    let Some(art) = rel.to_str().and_then(dateiart) else { return nicht_gefunden() };
    let Ok(wurzel) = tokio::fs::canonicalize(ordner).await else { return nicht_gefunden() };
    let Ok(echt) = tokio::fs::canonicalize(wurzel.join(&rel)).await else { return nicht_gefunden() };
    // Auch über Verknüpfungen nichts außerhalb des Bereichs.
    if !echt.starts_with(&wurzel) {
        return nicht_gefunden();
    }
    let Ok(mut inhalt) = tokio::fs::read(&echt).await else { return nicht_gefunden() };
    if art.starts_with("text/html") {
        if let Ok(text) = std::str::from_utf8(&inhalt) {
            inhalt = mit_fassung(text).into_bytes();
        }
    }
    let etag = {
        use sha2::{Digest, Sha256};
        format!("\"{}\"", &hex::encode(Sha256::digest(&inhalt))[..32])
    };
    let cache = HeaderValue::from_static("no-cache");
    let etag_kopf = HeaderValue::from_str(&etag).unwrap_or_else(|_| HeaderValue::from_static("\"\""));
    let passt = h
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|e| e.trim() == etag || e.trim() == "*"));
    if passt {
        return (StatusCode::NOT_MODIFIED, [(header::ETAG, etag_kopf), (header::CACHE_CONTROL, cache)]).into_response();
    }
    (StatusCode::OK, [(header::CONTENT_TYPE, HeaderValue::from_static(art)), (header::ETAG, etag_kopf), (header::CACHE_CONTROL, cache)], inhalt)
        .into_response()
}

/// Ist das ein Seitenweg der Oberfläche (`einstellungen/protokoll`, `text/<id>/`) und keine Datei?
/// Geprüft wird der Pfad, wie er in der Adresse stand (noch kodiert): Die Oberfläche kodiert
/// Punkte in Wegen (`%2E`), damit etwa ein Ordner „Bericht.txt“ keine Datei vortäuscht.
/// `gemeinsam` und `app` bleiben den Dateien vorbehalten.
fn ist_seitenweg(roh: &str) -> bool {
    let roh = roh.trim_start_matches('/');
    let erster = roh.split('/').next().unwrap_or("");
    if matches!(erster, "gemeinsam" | "app") {
        return false;
    }
    dateiart(roh.rsplit('/').next().unwrap_or("")).is_none()
}

async fn gemeinsam_datei<S: MitOberflaeche>(State(s): State<S>, Path(pfad): Path<String>, h: HeaderMap) -> Response {
    datei(&s, "gemeinsam", &pfad, &h).await
}

async fn backend_start<S: MitOberflaeche>(State(s): State<S>, h: HeaderMap) -> Response { datei(&s, "backend", "index.html", &h).await }

/// `pfad` ist dekodiert (für Dateien), der Seitenweg wird am Pfad geprüft, wie er in der Adresse stand.
async fn backend_datei<S: MitOberflaeche>(State(s): State<S>, Path(pfad): Path<String>, uri: Uri, h: HeaderMap) -> Response {
    let roh = uri.path().strip_prefix("/admin/").unwrap_or("");
    let datei_pfad = if ist_seitenweg(roh) { "index.html" } else { pfad.as_str() };
    datei(&s, "backend", datei_pfad, &h).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfade_und_seitenwege() {
        assert_eq!(sicherer_pfad("app/x.js"), Some(PathBuf::from("app").join("x.js")));
        assert_eq!(sicherer_pfad(""), Some(PathBuf::from("index.html")));
        for falsch in ["../x.js", "app/../x.js", ".versteckt", "a//b.js", "a/b c.js", "a\\b.js", "%2e%2e/x.js"] {
            assert_eq!(sicherer_pfad(falsch), None, "{falsch}");
        }
        assert!(ist_seitenweg("einstellungen/protokoll"));
        assert!(ist_seitenweg("bibliothek/ordner/Bericht%2Etxt"));
        assert!(!ist_seitenweg("app/rahmen.js"));
        assert!(!ist_seitenweg("gemeinsam/stil/publisher.css"));
        assert!(!ist_seitenweg("index.html"));
    }

    #[test]
    fn fassung_an_skripten_und_stilen() {
        let v = crate::konfig::FASSUNG;
        let html = "<link rel=\"stylesheet\" href=\"/admin/gemeinsam/stil/publisher.css\">\n<link rel=\"icon\" href=\"/admin/gemeinsam/bilder/symbol.svg\">\n<script src=\"/admin/gemeinsam/kern.js\"></script>\n<script src=\"/admin/app/x.js?v=fest\"></script>";
        let aus = mit_fassung(html);
        assert!(aus.contains(&format!("href=\"/admin/gemeinsam/stil/publisher.css?v={v}\"")), "{aus}");
        assert!(aus.contains(&format!("src=\"/admin/gemeinsam/kern.js?v={v}\"")), "{aus}");
        assert!(aus.contains("href=\"/admin/gemeinsam/bilder/symbol.svg\""), "Bilder bleiben, wie sie sind: {aus}");
        assert!(aus.contains("src=\"/admin/app/x.js?v=fest\""), "eine vorhandene Angabe bleibt: {aus}");
    }
}
