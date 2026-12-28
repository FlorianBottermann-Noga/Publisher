//! Die beiden Herkünfte des Programmfensters (docs/SICHERHEIT.md 10, docs/UMBAU.md 12.2).
//!
//! Die Oberfläche läuft in der Herkunft der **Werkstatt**: Nur sie erreicht `/api`. Was eine
//! Website zeigt (die Vorschau des Entwurfs und die erzeugte Website), läuft in einer zweiten
//! Herkunft, der **Vorschau**. Ein Skript einer Seite, auch ein eingebetteter Anbieter, kommt so
//! nie an die Schnittstelle der Werkstatt: Der Browser trennt beide Herkünfte, und der Router der
//! Vorschau kennt nur `GET` und `HEAD` (`website::vorschau_app`).
//!
//! | | Werkstatt | Vorschau |
//! |---|---|---|
//! | Windows (WebView2), Android | `http://werkstatt.localhost` | `http://vorschau.localhost` |
//! | macOS, Linux | `werkstatt://localhost` | `vorschau://localhost` |
//! | Prüfserver | `http://127.0.0.1:<port>` | `http://127.0.0.1:<port + 1>` |

/// Name des Protokolls der Werkstatt im Programmfenster.
pub const PROTOKOLL_WERKSTATT: &str = "werkstatt";
/// Name des Protokolls der Vorschau im Programmfenster.
pub const PROTOKOLL_VORSCHAU: &str = "vorschau";

/// Die Herkünfte (Schema, Host, Port; ohne Pfad und ohne `/` am Ende).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Herkunft {
    pub werkstatt: String,
    pub vorschau: String,
}

impl Herkunft {
    /// Die Herkünfte im Programmfenster dieses Systems.
    pub fn fenster() -> Herkunft { Herkunft { werkstatt: protokoll(PROTOKOLL_WERKSTATT), vorschau: protokoll(PROTOKOLL_VORSCHAU) } }

    /// Die Herkünfte des Prüfservers: zwei Ports auf 127.0.0.1.
    pub fn pruefserver(werkstatt: u16, vorschau: u16) -> Herkunft {
        Herkunft { werkstatt: format!("http://127.0.0.1:{werkstatt}"), vorschau: format!("http://127.0.0.1:{vorschau}") }
    }

    /// Die Richtlinie der Oberfläche: wie [`crate::web::CSP_OBERFLAECHE`], nur darf ein Rahmen die
    /// Vorschau zeigen (und nichts sonst).
    pub fn csp_oberflaeche(&self) -> String {
        crate::web::CSP_OBERFLAECHE.replacen("frame-src 'none'", &format!("frame-src {}", self.vorschau), 1)
    }
}

impl Default for Herkunft {
    fn default() -> Self { Herkunft::fenster() }
}

/// Die Herkunft eines Protokolls des Programmfensters: WebView2 (Windows) und Android kennen
/// eigene Schemata nur als `http://<name>.localhost`.
pub fn protokoll(name: &str) -> String {
    if cfg!(any(windows, target_os = "android")) { format!("http://{name}.localhost") } else { format!("{name}://localhost") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zwei_getrennte_herkuenfte() {
        let h = Herkunft::fenster();
        assert_ne!(h.werkstatt, h.vorschau);
        if cfg!(windows) {
            assert_eq!(h.vorschau, "http://vorschau.localhost");
        } else {
            assert_eq!(h.vorschau, "vorschau://localhost");
        }
        let p = Herkunft::pruefserver(8090, 8091);
        assert_eq!((p.werkstatt.as_str(), p.vorschau.as_str()), ("http://127.0.0.1:8090", "http://127.0.0.1:8091"));
        let c = p.csp_oberflaeche();
        assert!(c.contains("; frame-src http://127.0.0.1:8091;"), "{c}");
        assert!(c.contains("frame-ancestors 'self'") && c.contains("connect-src 'self';"), "{c}");
    }
}
