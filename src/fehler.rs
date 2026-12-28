//! Ein Fehlertyp für alles Fachliche. Die Oberfläche bekommt `{code, text, details}`;
//! `text` ist für Menschen (deutsch), `code` für die Oberfläche, `details` nie mit Inhalten
//! oder Geheimnissen.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{json, Value};

pub type Ergebnis<T> = Result<T, Fehler>;

/// Der Status für den Fehler eines fremden Dienstes (der Webspace über SFTP, der Briefkasten):
/// 424 Failed Dependency. Publisher sendet nie selbst 502 oder 504: Die Oberfläche deutet beide
/// als „Programm nicht erreichbar“, und der Körper mit `code` und `text` ginge verloren.
/// Vorübergehend nicht verfügbar (ein Zeitlimit) ist 503. Die Prüfung `kein_502_und_504` hält das
/// fest.
pub const FREMDER_DIENST: StatusCode = StatusCode::FAILED_DEPENDENCY;

/// Der Status, mit dem ein [`Fehler`] hinausgeht: 502 wird 424, 504 wird 503. Ein Netz für den
/// Fall, dass ein Status doch einmal aus einer Zahl entsteht; im Quelltext verbietet die Prüfung
/// `kein_502_und_504` beide Konstanten.
pub fn ausgehender_status(s: StatusCode) -> StatusCode {
    match s.as_u16() {
        502 => FREMDER_DIENST,
        504 => StatusCode::SERVICE_UNAVAILABLE,
        _ => s,
    }
}

#[derive(Debug, Clone)]
pub struct Fehler {
    pub status: StatusCode,
    pub code: &'static str,
    pub text: String,
    pub details: Option<Value>,
}

impl Fehler {
    pub fn neu(status: StatusCode, code: &'static str, text: impl Into<String>) -> Fehler {
        Fehler { status, code, text: text.into(), details: None }
    }
    pub fn mit_details(mut self, d: Value) -> Fehler {
        self.details = Some(d);
        self
    }
    pub fn ungueltig(text: impl Into<String>) -> Fehler { Fehler::neu(StatusCode::UNPROCESSABLE_ENTITY, "ungueltig", text) }
    pub fn nicht_gefunden(text: impl Into<String>) -> Fehler { Fehler::neu(StatusCode::NOT_FOUND, "nicht_gefunden", text) }
    pub fn verboten(text: impl Into<String>) -> Fehler { Fehler::neu(StatusCode::FORBIDDEN, "verboten", text) }
    pub fn konflikt(text: impl Into<String>) -> Fehler { Fehler::neu(StatusCode::CONFLICT, "konflikt", text) }
    pub fn zu_gross(text: impl Into<String>) -> Fehler { Fehler::neu(StatusCode::PAYLOAD_TOO_LARGE, "zu_gross", text) }
    pub fn intern(text: impl Into<String>) -> Fehler { Fehler::neu(StatusCode::INTERNAL_SERVER_ERROR, "intern", text) }
    pub fn unbekannt(name: &str) -> Fehler { Fehler::neu(StatusCode::NOT_FOUND, "unbekannt", format!("Unbekannter Befehl: {name}")) }
}

impl std::fmt::Display for Fehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}: {}", self.code, self.text) }
}
impl std::error::Error for Fehler {}

impl IntoResponse for Fehler {
    fn into_response(self) -> Response {
        let mut v = json!({ "code": self.code, "text": self.text });
        if let Some(d) = self.details { v["details"] = d; }
        (ausgehender_status(self.status), axum::Json(v)).into_response()
    }
}

impl From<sqlx::Error> for Fehler {
    fn from(e: sqlx::Error) -> Fehler {
        match &e {
            sqlx::Error::RowNotFound => Fehler::nicht_gefunden("Nicht gefunden."),
            sqlx::Error::Database(d) if d.is_unique_violation() => Fehler::ungueltig("Diesen Eintrag gibt es schon."),
            sqlx::Error::Database(d) if d.is_foreign_key_violation() => Fehler::ungueltig("Ein verknüpfter Eintrag fehlt."),
            sqlx::Error::Database(d) if d.is_check_violation() => {
                tracing::warn!("Datenbank: {e}");
                Fehler::ungueltig("Die Angaben verletzen eine Regel der Datenbank.")
            }
            _ => {
                tracing::error!("Datenbank: {e}");
                Fehler::intern("Die Datenbank hat einen Fehler gemeldet.")
            }
        }
    }
}

impl From<std::io::Error> for Fehler {
    fn from(e: std::io::Error) -> Fehler {
        tracing::error!("Dateisystem: {e}");
        Fehler::intern("Die Dateiablage hat einen Fehler gemeldet.")
    }
}

impl From<serde_json::Error> for Fehler {
    fn from(e: serde_json::Error) -> Fehler { Fehler::ungueltig("Die Daten haben nicht die erwartete Form.").mit_details(json!({ "grund": e.to_string() })) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ab 0.24.1: Kein Handler und kein Fehler in `src/` erzeugt 502 oder 504 (siehe
    /// [`FREMDER_DIENST`]). Einen eingehenden Status vergleicht der Code über `as_u16()`.
    #[test]
    fn kein_502_und_504() {
        let verboten = [concat!("BAD_", "GATEWAY"), concat!("GATEWAY_", "TIMEOUT"), concat!("from_u16(", "502"), concat!("from_u16(", "504"), concat!("from_bytes(b\"", "502"), concat!("from_bytes(b\"", "504")];
        let mut offen = vec![std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
        let (mut dateien, mut funde) = (0, Vec::new());
        while let Some(o) = offen.pop() {
            for e in std::fs::read_dir(&o).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    offen.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    dateien += 1;
                    for (n, z) in std::fs::read_to_string(&p).unwrap().lines().enumerate() {
                        if verboten.iter().any(|v| z.contains(v)) {
                            funde.push(format!("{}:{}", p.display(), n + 1));
                        }
                    }
                }
            }
        }
        assert!(dateien > 40, "{dateien} Dateien");
        assert!(funde.is_empty(), "502 oder 504 im Quelltext; für fremde Dienste FREMDER_DIENST (424), sonst 503: {funde:#?}");
    }

    #[test]
    fn fehler_gehen_nie_mit_502_oder_504_hinaus() {
        let status = |s: u16| Fehler::neu(StatusCode::from_u16(s).unwrap(), "x", "y").into_response().status().as_u16();
        assert_eq!(status(500 + 2), 424);
        assert_eq!(status(500 + 4), 503);
        for s in [400, 403, 404, 409, 422, 424, 429, 500, 503] {
            assert_eq!(status(s), s);
        }
    }
}
