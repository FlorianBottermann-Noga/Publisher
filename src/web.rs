//! Der Router einer geöffneten Website.
//!
//! Die Anfragen kommen nicht über das Netz, sondern über das eigene Protokoll des Programmfensters
//! (`werkstatt/`, unter Windows `http://werkstatt.localhost/`). Davor steht der Router der
//! Werkstatt (`werkstatt::app`): Er nimmt `/api/werkstatt` und reicht alles andere hierher. Nur
//! der Prüfserver der Browsertests bedient denselben Router über 127.0.0.1
//! (`src/bin/pruefserver.rs`, nur in Testbauten).
//!
//! - `/api/befehl`   alle Fachbefehle (JSON)
//! - `/api/…`        Uploads und Downloads (Bibliothek, Logo, Favicon, Sicherungen)
//! - `/gesund`       Lebenszeichen mit Fassung und Schemastand
//! - `/admin/…`  die Oberfläche (`oberflaeche.rs`)
//!
//! Jede Anfrage an `/api/…` und `/admin/…`, die etwas ändern kann (alles außer GET und HEAD), muss
//! von der eigenen Oberfläche kommen ([`von_der_oberflaeche`]): mit dem Kopf `X-Publisher-Api: 1`
//! und, wo die Web-Engine sie schickt, mit `Origin` und `Sec-Fetch-Site` der eigenen Herkunft. Ein
//! fremdes Formular oder eine eingebettete Seite kann den Kopf nicht setzen, ohne dass die
//! Web-Engine vorher fragt. Die Vorschau der Website hat einen eigenen Router in eigener Herkunft
//! (`website::vorschau_app`), der nur GET und HEAD kennt.
//! Ändernde Anfragen an `/api/…` außer `/api/befehl` (Hochladen) kommen hier ins Protokoll;
//! Befehle trägt `befehle::ausfuehren` ein.

use crate::befehle::{self, Befehl, Kontext};
use crate::fehler::Fehler;
use crate::zustand::Zustand;
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;
use std::sync::Arc;

pub type Status = Arc<Zustand>;

pub fn app(z: Status) -> Router {
    Router::new()
        .route("/api/befehl", post(befehl))
        .route("/gesund", get(gesund))
        .merge(crate::medien::routen())
        .merge(crate::website::routen())
        .merge(crate::betrieb::routen())
        .merge(crate::oberflaeche::routen())
        .layer(axum::middleware::from_fn_with_state(z.clone(), nur_eigene_oberflaeche))
        .layer(axum::middleware::map_response(sicherheitskoepfe))
        .with_state(z)
}

/// Ist das ein Pfad der Schnittstelle oder der Oberfläche (und nicht der Vorschau der Website)?
fn schnittstelle(pfad: &str) -> bool {
    pfad.starts_with("/api/") || pfad == "/api" || pfad.starts_with("/admin/") || pfad == "/admin"
}

/// Ändernde Anfragen an Schnittstelle und Oberfläche nur von der eigenen Oberfläche
/// ([`von_der_oberflaeche`]); geprüft, bevor ein Byte des Körpers gelesen wird. Danach ins
/// Protokoll, was außerhalb von `/api/befehl` änderte.
async fn nur_eigene_oberflaeche(State(z): State<Status>, anfrage: Request, weiter: Next) -> Response {
    let lesend = matches!(*anfrage.method(), Method::GET | Method::HEAD);
    let pfad = anfrage.uri().path().to_string();
    if lesend || !schnittstelle(&pfad) {
        return weiter.run(anfrage).await;
    }
    if !von_der_oberflaeche(anfrage.headers(), anfrage.uri()) {
        return nur_fuer_die_oberflaeche().into_response();
    }
    let kennung = befehle::anfrage_kennung(anfrage.headers().get("x-publisher-anfrage").and_then(|v| v.to_str().ok()));
    let r = weiter.run(anfrage).await;
    if pfad.starts_with("/api/") && pfad != "/api/befehl" {
        crate::protokoll::anfrage(&z.db, &pfad, r.status(), &kennung).await;
    }
    r
}

/// Kommt eine ändernde Anfrage von der eigenen Oberfläche (docs/SICHERHEIT.md 10)?
///
/// `X-Publisher-Api` muss genau `1` sein: Eine fremde Herkunft kann diesen Kopf nur nach einer
/// Vorabanfrage setzen, die die Werkstatt nie beantwortet. Dazu Abwehr in der Tiefe, falls eine
/// Web-Engine eigene Protokolle nicht so streng trennt wie das Netz: Schickt sie `Sec-Fetch-Site`,
/// muss es `same-origin` sein; schickt sie `Origin`, muss es die Herkunft der Anfrage selbst sein.
/// Fehlen beide (Tests, ältere Engines), entscheidet der Kopf allein.
pub fn von_der_oberflaeche(h: &HeaderMap, uri: &Uri) -> bool {
    if h.get(KOPF_API).map(HeaderValue::as_bytes) != Some(b"1") {
        return false;
    }
    if h.get("sec-fetch-site").is_some_and(|v| v.as_bytes() != b"same-origin") {
        return false;
    }
    match h.get(header::ORIGIN) {
        None => true,
        Some(o) => herkunft_der_anfrage(h, uri).is_some_and(|e| o.as_bytes() == e.as_bytes()),
    }
}

/// Der Kopf, den nur die eigene Oberfläche setzt (`gemeinsam/verbindung.js`).
pub const KOPF_API: &str = "x-publisher-api";

/// Die Antwort auf eine ändernde Anfrage, die nicht von der eigenen Oberfläche kommt.
pub fn nur_fuer_die_oberflaeche() -> Fehler { Fehler::verboten("Diese Schnittstelle ist nur für die Publisher-Oberfläche.") }

/// Schema, Host und Port, an die eine Anfrage ging: aus der vollen Adresse (die eigenen Protokolle
/// des Programmfensters) oder aus `Host` (der Prüfserver bekommt nur den Pfad, über HTTP).
fn herkunft_der_anfrage(h: &HeaderMap, uri: &Uri) -> Option<String> {
    match (uri.scheme_str(), uri.authority()) {
        (Some(s), Some(a)) => Some(format!("{s}://{a}")),
        _ => h.get(header::HOST).and_then(|v| v.to_str().ok()).map(|host| format!("http://{host}")),
    }
}

/// Körper von `/api/befehl` (Texte mit vielen Blöcken).
pub const BEFEHL_GRENZE: usize = 8 * 1024 * 1024;

/// Der größte Körper einer Anfrage: eine Datei für die Bibliothek durch das Fenster (100 MiB,
/// `medien::MAX_UEBER_FENSTER`) samt Verpackung. Nur das Hochladen in die Bibliothek nimmt so viel
/// an (`medien::routen`), alle anderen Wege weniger. Größere Dateien wählt der Betreiber im Dialog
/// des Systems; der Kern liest sie selbst von der Platte.
/// Die Hülle lehnt Größeres ab, bevor sie es an den Router gibt.
pub const KOERPER_GRENZE: usize = 101 * 1024 * 1024;
const _: () = assert!(BEFEHL_GRENZE <= KOERPER_GRENZE);

/// Die größte Antwort, die die Hülle durch die Web-Engine reicht: Sie hält jede Antwort dafür
/// ganz im Speicher. Größer können eine Sicherung und ein Original der Bibliothek (bis 2 GB) sein;
/// die speichert die Hülle selbst über den Dialog des Systems (`werkstatt_sicherung_speichern`,
/// `werkstatt_bibliothek_speichern`).
pub const ANTWORT_GRENZE: usize = 256 * 1024 * 1024;

async fn befehl(State(z): State<Status>, anfrage: Request) -> Response {
    let (teile, koerper) = anfrage.into_parts();
    let h = teile.headers;
    let zu_gross = || Fehler::zu_gross("Die Anfrage ist zu groß.").into_response();
    let angekuendigt = h.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
    if angekuendigt.is_some_and(|n| n > BEFEHL_GRENZE as u64) {
        return zu_gross();
    }
    let Some(bytes) = befehle::koerper_lesen(koerper, BEFEHL_GRENZE).await else { return zu_gross() };
    let b: Befehl = match serde_json::from_slice(&bytes) {
        Ok(b) => b,
        Err(_) => {
            return Fehler::neu(StatusCode::BAD_REQUEST, "ungueltig", "Die Anfrage ist kein gültiger Befehl ({name, argumente} als JSON).")
                .into_response()
        }
    };
    let k = Kontext::neu(z, h.get("x-publisher-anfrage").and_then(|v| v.to_str().ok()));
    let mut r = match befehle::ausfuehren(&k, &b).await {
        Ok(v) => Json(v).into_response(),
        Err(f) => f.into_response(),
    };
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(NICHT_SPEICHERN));
    r
}

/// Lebenszeichen mit Fassung und Schemastand (für die Werkstatt und den Prüfserver).
async fn gesund(State(z): State<Status>) -> Response {
    let schema = crate::db::schema_stand(&z.db).await;
    let status = if schema.is_ok() { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE };
    (status, Json(json!({ "fassung": crate::konfig::FASSUNG, "datenbank": schema.is_ok(), "schema": schema.unwrap_or(0) }))).into_response()
}

/// `Cache-Control` für alles mit Daten der Website (Befehle, Bibliothek, Sicherungen): Die
/// Web-Engine hebt es nicht auf.
pub const NICHT_SPEICHERN: &str = "private, no-store";

/// Feste Sicherheitsköpfe für jede Antwort. Wer zwischengespeichert werden darf, sagt es selbst;
/// alles andere bleibt ungespeichert. Auch der Router der Werkstatt setzt sie (`werkstatt::app`).
pub(crate) async fn sicherheitskoepfe(mut r: Response) -> Response {
    let h = r.headers_mut();
    h.entry("x-content-type-options").or_insert(HeaderValue::from_static("nosniff"));
    h.entry("referrer-policy").or_insert(HeaderValue::from_static("same-origin"));
    h.entry("x-frame-options").or_insert(HeaderValue::from_static("SAMEORIGIN"));
    h.entry("content-security-policy").or_insert(HeaderValue::from_static(CSP_OBERFLAECHE));
    h.entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    r
}

/// CSP der Oberfläche: nur eigene Skripte, keine fremden Quellen. Dies ist die wirksame Richtlinie
/// des Programmfensters (die Werkstatt ergänzt die Vorschau als Rahmen, `Herkunft::csp_oberflaeche`);
/// `werkstatt/tauri.conf.json` setzt keine, denn Tauri wendet sie nur auf eigene Dateien an.
/// Rahmen nur für die Vorschau (`frame-src 'none'` hier; ab Etappe 7 zeigt die Bibliothek kein PDF
/// mehr im Rahmen).
/// Trusted Types: Die Oberfläche setzt nie HTML aus Text (`innerHTML` und Verwandte prüft
/// `werkzeuge/oberflaeche-pruefen.mjs`); die Web-Engine lehnt es dann auch ab. Eine Engine, die
/// Trusted Types nicht kennt, übergeht die beiden Angaben.
pub const CSP_OBERFLAECHE: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; frame-src 'none'; frame-ancestors 'self'; base-uri 'none'; form-action 'self'; object-src 'none'; require-trusted-types-for 'script'; trusted-types 'none'";

#[cfg(test)]
mod tests {
    use super::*;

    fn koepfe(paare: &[(&'static str, &'static str)]) -> HeaderMap {
        paare.iter().map(|(k, v)| (header::HeaderName::from_static(k), HeaderValue::from_static(v))).collect()
    }

    #[test]
    fn nur_die_eigene_oberflaeche() {
        let fenster: Uri = "http://werkstatt.localhost/api/befehl".parse().unwrap();
        let mac: Uri = "werkstatt://localhost/api/befehl".parse().unwrap();
        let pfad: Uri = "/api/befehl".parse().unwrap();
        // Der Kopf mit genau diesem Wert; ohne Origin und Sec-Fetch-Site entscheidet er allein.
        assert!(von_der_oberflaeche(&koepfe(&[("x-publisher-api", "1")]), &pfad));
        for wert in ["0", "", "true", "1 "] {
            let h: HeaderMap = [(header::HeaderName::from_static("x-publisher-api"), HeaderValue::from_str(wert).unwrap())].into_iter().collect();
            assert!(!von_der_oberflaeche(&h, &pfad), "{wert:?}");
        }
        assert!(!von_der_oberflaeche(&HeaderMap::new(), &pfad));
        // Origin der eigenen Herkunft: im Fenster aus der vollen Adresse, im Prüfserver aus Host.
        assert!(von_der_oberflaeche(&koepfe(&[("x-publisher-api", "1"), ("origin", "http://werkstatt.localhost"), ("sec-fetch-site", "same-origin")]), &fenster));
        assert!(von_der_oberflaeche(&koepfe(&[("x-publisher-api", "1"), ("origin", "werkstatt://localhost")]), &mac));
        assert!(von_der_oberflaeche(&koepfe(&[("x-publisher-api", "1"), ("origin", "http://127.0.0.1:8090"), ("host", "127.0.0.1:8090")]), &pfad));
        // Eine andere Herkunft, auch die Vorschau, und alles außer same-origin werden abgelehnt.
        for (origin, seite) in [("http://vorschau.localhost", "same-origin"), ("null", "same-origin"), ("https://werkstatt.localhost", "same-origin"), ("http://werkstatt.localhost", "same-site"), ("http://werkstatt.localhost", "cross-site"), ("http://werkstatt.localhost", "none")] {
            let h: HeaderMap = [("x-publisher-api", "1"), ("origin", origin), ("sec-fetch-site", seite)].into_iter().map(|(k, v)| (header::HeaderName::from_static(k), HeaderValue::from_static(v))).collect();
            assert!(!von_der_oberflaeche(&h, &fenster), "{origin} {seite}");
        }
        assert!(!von_der_oberflaeche(&koepfe(&[("x-publisher-api", "1"), ("origin", "http://127.0.0.1:8091"), ("host", "127.0.0.1:8090")]), &pfad));
        assert!(!von_der_oberflaeche(&koepfe(&[("x-publisher-api", "1"), ("origin", "http://127.0.0.1:8090")]), &pfad), "Origin ohne Host");
        assert!(!von_der_oberflaeche(&koepfe(&[("x-publisher-api", "1"), ("sec-fetch-site", "cross-site")]), &pfad));
    }

    #[test]
    fn richtlinie_ohne_html_aus_text() {
        assert!(CSP_OBERFLAECHE.ends_with("; require-trusted-types-for 'script'; trusted-types 'none'"));
        assert!(CSP_OBERFLAECHE.contains("; frame-src 'none';") && CSP_OBERFLAECHE.contains("script-src 'self';"));
    }
}
