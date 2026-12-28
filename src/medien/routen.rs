//! Upload und Download der Bibliothek.
//!
//! Ändernde Anfragen (`POST`) schützt der Kopf `X-Publisher-Api` (`web.rs`); geprüft wird, bevor
//! ein Byte des Körpers gelesen wird.
//!
//! - `POST /api/medien`: mehrteilig, ein oder mehrere Felder `datei`, wahlweise `ordner` (Name
//!   eines Ordners, sonst neu angelegt). Antwort: `[Datei + {vorhanden}]` (vorhanden für einen
//!   Eintrag gleicher Bytes).
//! - `GET /api/medien/{id}`: das Original (404, wenn es die Datei nicht gibt). Bilder
//!   eingebettet, alles andere (auch PDF) als Download; Textdateien immer als `text/plain`. Jede
//!   Antwort trägt eine CSP mit `sandbox`: Was ein Browser doch öffnet, läuft nicht im Ursprung
//!   der Oberfläche.
//! - `GET /api/medien/{id}/vorschau`: für Bilder (`BILDTYPEN`) das Bild selbst, wie es auf die
//!   Website ginge (`medien::ohne_metadaten`): ohne Metadaten (Ort, Gerät, Namen), in voller
//!   Größe; die Oberfläche verkleinert es nur in der Anzeige. Publisher rechnet keine
//!   Vorschaubilder. Ein Bild über den Grenzen (Dekompressionsbombe) oder mit PHP-Code erreicht
//!   das Fenster der Werkstatt so nie: 404, und die Oberfläche zeigt ihr Symbol. Andere
//!   Dateitypen haben keine Vorschau (404); sie lassen sich nur herunterladen.
//! - `GET /api/bibliothek/ordner/{id}/bild`: das Ordnerbild, wie es hochgeladen wurde, ohne
//!   Metadaten (`ordner::aendern`).

use super::{ablage, eintragen, erkennen, fehlt};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use axum::body::Body;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{DefaultBodyLimit, Multipart, Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use uuid::Uuid;

/// Ein Körper darf eine Datei der Höchstgröße für das Fenster und die Verpackung tragen; die Größe
/// jeder Datei prüft `ablage::annehmen` genau. Dieselbe Grenze prüft die Hülle vor dem Router.
/// Größere Dateien (bis `ablage::MAX_DATEI`) kommen über den Dialog des Systems
/// (`werkstatt_bibliothek_hinzufuegen`) und gehen über ihn hinaus (`werkstatt_bibliothek_speichern`).
const MAX_KOERPER: usize = crate::web::KOERPER_GRENZE;
const _: () = assert!(ablage::MAX_UEBER_FENSTER as usize + 1024 * 1024 <= MAX_KOERPER, "eine Datei der Höchstgröße samt Verpackung");
/// Höchstens so viele Dateien je Anfrage.
const MAX_DATEIEN: usize = 100;

/// Fremde Dateien sollen im Browser nichts ausführen: keine Skripte, keine Einbettung von außen,
/// und mit `sandbox` ein eigener, leerer Ursprung (auch für PDF).
const CSP_DATEI: &str = "default-src 'none'; img-src 'self'; style-src 'unsafe-inline'; frame-ancestors 'self'; sandbox";

pub fn routen() -> Router<Status> {
    Router::new()
        .route("/api/bibliothek/ordner/{id}/bild", get(ordnerbild))
        .route("/api/medien", post(hochladen).layer(DefaultBodyLimit::max(MAX_KOERPER)))
        .route("/api/medien/{id}", get(original))
        .route("/api/medien/{id}/vorschau", get(vorschau))
}

async fn ordnerbild(State(z): State<Status>, Path(id): Path<String>) -> Response {
    let r = match Uuid::parse_str(&id) {
        Ok(id) => super::ordner::bild(&z, id).await,
        Err(_) => Err(super::ordner_fehlt()),
    };
    ohne_cache(r.unwrap_or_else(IntoResponse::into_response))
}

fn ohne_cache(mut r: Response) -> Response {
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
    r
}

async fn hochladen(State(z): State<Status>, mp: Result<Multipart, MultipartRejection>) -> Response {
    ohne_cache(match hochladen_pruefen(&z, mp).await {
        Ok(v) => Json(v).into_response(),
        Err(f) => f.into_response(),
    })
}

/// Liest ein kurzes Textfeld, ohne einen übergroßen Wert ganz in den Speicher zu holen.
async fn kurzes_feld(feld: &mut axum::extract::multipart::Field<'_>) -> Ergebnis<String> {
    let mut roh = Vec::new();
    while let Some(s) = feld.chunk().await.map_err(ablage::uebertragung)? {
        roh.extend_from_slice(&s);
        if roh.len() > 4096 {
            return Err(Fehler::zu_gross("Der Ordnername ist zu lang."));
        }
    }
    String::from_utf8(roh).map_err(|_| Fehler::ungueltig("Der Ordnername ist kein gültiger Text."))
}

async fn hochladen_pruefen(z: &Status, mp: Result<Multipart, MultipartRejection>) -> Ergebnis<Vec<super::Hochgeladen>> {
    let mut mp = mp.map_err(|_| Fehler::ungueltig("Erwartet werden Dateien als multipart/form-data im Feld „datei“."))?;
    let mut ordner: Option<String> = None;
    let mut dateien = Vec::new();
    while let Some(mut feld) = mp.next_field().await.map_err(ablage::uebertragung)? {
        match feld.name().map(str::to_owned).as_deref() {
            Some("ordner") => ordner = Some(kurzes_feld(&mut feld).await?),
            Some("datei") => {
                if dateien.len() >= MAX_DATEIEN {
                    return Err(Fehler::ungueltig(format!("Höchstens {MAX_DATEIEN} Dateien auf einmal.")));
                }
                let name = erkennen::dateiname(feld.file_name().unwrap_or(""));
                let angenommen = ablage::annehmen(z, &mut feld, &name).await?;
                dateien.push((name, angenommen));
            }
            // Unbekannte Felder überspringt `next_field` von selbst.
            _ => {}
        }
    }
    if dateien.is_empty() {
        return Err(Fehler::ungueltig("Es wurde keine Datei übertragen (Feld „datei“)."));
    }
    eintragen(z, ordner.as_deref(), dateien).await
}

async fn original(State(z): State<Status>, Path(id): Path<String>, h: HeaderMap) -> Response {
    ausliefern(&z, &h, &id, false).await.unwrap_or_else(IntoResponse::into_response)
}

async fn vorschau(State(z): State<Status>, Path(id): Path<String>, h: HeaderMap) -> Response {
    ausliefern(&z, &h, &id, true).await.unwrap_or_else(IntoResponse::into_response)
}

async fn ausliefern(z: &Status, h: &HeaderMap, id: &str, nur_vorschau: bool) -> Ergebnis<Response> {
    let id = Uuid::parse_str(id).map_err(|_| fehlt())?;
    let zeile: Option<(String, String, String, i64)> = sqlx::query_as("SELECT name, typ, sha256, groesse FROM medien WHERE id = $1").bind(id).fetch_optional(&z.db).await?;
    let (name, typ, sha256, groesse) = zeile.ok_or_else(fehlt)?;
    if nur_vorschau {
        if !erkennen::ist_bild(&typ) {
            return Err(Fehler::nicht_gefunden("Für diesen Dateityp gibt es keine Vorschau."));
        }
        return vorschau_ausliefern(z, h, &sha256, &typ, id).await;
    }
    let etag = format!("\"{sha256}\"");
    let unveraendert = h.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    let mut r = if unveraendert {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        let datei = tokio::fs::File::open(ablage::pfad(z, &sha256)).await.map_err(|e| {
            tracing::error!("Datei {sha256} von Medium {id} fehlt: {e}");
            Fehler::nicht_gefunden("Die Datei fehlt in der Ablage.")
        })?;
        let laenge = datei.metadata().await.map(|m| m.len()).unwrap_or(u64::try_from(groesse).unwrap_or(0));
        let mut r = Response::new(Body::from_stream(tokio_util::io::ReaderStream::new(datei)));
        let k = r.headers_mut();
        k.insert(header::CONTENT_LENGTH, HeaderValue::from(laenge));
        let eingebettet = erkennen::eingebettet(&typ);
        k.insert(header::CONTENT_TYPE, HeaderValue::from_str(erkennen::auslieferungstyp(&typ)).unwrap_or(HeaderValue::from_static(erkennen::UNBEKANNT)));
        if let Ok(v) = HeaderValue::from_str(&erkennen::content_disposition(eingebettet, &name)) {
            k.insert(header::CONTENT_DISPOSITION, v);
        }
        r
    };
    let k = r.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&etag) {
        k.insert(header::ETAG, v);
    }
    // Daten der Website: in keinem Zwischenspeicher der Web-Engine.
    k.insert(header::CACHE_CONTROL, HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
    k.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP_DATEI));
    Ok(r)
}

// ------------------------------------------------------------ Vorschau: das Bild selbst

/// Das Bild ohne Metadaten in voller Größe (`medien::ohne_metadaten`), nie das Original und nie
/// ein abgeleitetes Bild. Was die Grenzen überschreitet oder PHP-Code trägt, liefert 404 (die
/// Oberfläche zeigt dann ihr Symbol); der Text sagt, warum.
pub(super) async fn vorschau_ausliefern(z: &Status, h: &HeaderMap, sha256: &str, typ: &str, id: Uuid) -> Ergebnis<Response> {
    // Die Kennung nennt das Medium (sein Inhalt ändert sich nie) und das Verfahren, nie die
    // Prüfsumme des Originals.
    let etag = format!("\"m{}-{}\"", super::metadaten::VERFAHREN, id.simple());
    let unveraendert = h.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    let mut r = if unveraendert {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        let bild = super::ohne_metadaten(z, sha256, typ).await.map_err(|f| {
            if f.code == "nicht_gefunden" { tracing::error!("Datei {sha256} fehlt für die Vorschau"); }
            Fehler::nicht_gefunden(format!("Publisher zeigt dieses Bild nicht. {}", f.text))
        })?;
        let mut r = Response::new(Body::from(bild.daten));
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(bild.typ));
        r.headers_mut().insert(header::CONTENT_DISPOSITION, HeaderValue::from_static("inline"));
        r
    };
    let k = r.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&etag) {
        k.insert(header::ETAG, v);
    }
    k.insert(header::CACHE_CONTROL, HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
    k.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP_DATEI));
    k.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(r)
}
