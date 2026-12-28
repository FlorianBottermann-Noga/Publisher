//! Die Sicherheitsköpfe der Website (docs/SICHERHEIT.md 6.3) aus einer Quelle: für `.htaccess`,
//! für die `<meta>`-Richtlinie jeder Seite und für die Vorschau der Werkstatt.
//!
//! Jede Seite trägt die Richtlinie als `<meta>` mit `frame-src` genau für die Anbieter ihrer
//! Einbettungen. Der Kopf aus `.htaccess` nennt die Anbieter der ganzen Website. Weil der Browser
//! beide Richtlinien anwendet, gilt je Seite die engere (docs/UMBAU.md 12.2).

/// Für wen die Richtlinie gilt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fuer<'a> {
    /// `<meta http-equiv>` in einer Seite: ohne `frame-ancestors`, das dort nicht wirkt und das
    /// der Browser in der Konsole meldet.
    Meta,
    /// Der Kopf auf dem Webspace: `frame-ancestors 'none'`.
    Webspace,
    /// Der Kopf in der Vorschau: Nur die Werkstatt (`herkunft`) darf die Seite einbetten.
    Vorschau(&'a str),
}

/// Die Richtlinie aus SICHERHEIT 6.3, erweitert um `frame-src` für `rahmen` (Ursprünge der
/// eingebetteten Anbieter, sortiert). `upgrade-insecure-requests` mit `https`: auf dem Webspace und
/// im Paket immer (ohne geprüftes HTTPS lädt die Werkstatt nicht hoch), nie in der Vorschau über HTTP.
pub fn csp(rahmen: &[&str], https: bool, fuer: Fuer) -> String {
    let mut c = String::from("default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; form-action 'self'; base-uri 'none'");
    match fuer {
        Fuer::Meta => {}
        Fuer::Webspace => c.push_str("; frame-ancestors 'none'"),
        Fuer::Vorschau(herkunft) => {
            c.push_str("; frame-ancestors ");
            c.push_str(herkunft);
        }
    }
    c.push_str("; object-src 'none'");
    let mut r: Vec<&str> = rahmen.to_vec();
    r.sort_unstable();
    r.dedup();
    if !r.is_empty() {
        c.push_str("; frame-src");
        for x in r {
            c.push(' ');
            c.push_str(x);
        }
    }
    if https { c.push_str("; upgrade-insecure-requests"); }
    c
}

/// Die übrigen Köpfe aus SICHERHEIT 6.3 (ohne die Richtlinie), in fester Reihenfolge. HSTS erst
/// mit `https` wie oben. `X-Frame-Options` nur auf dem Webspace; die Vorschau bettet die Werkstatt
/// ein.
pub fn weitere_koepfe(https: bool, fuer: Fuer) -> Vec<(&'static str, &'static str)> {
    let mut k = Vec::with_capacity(6);
    if https { k.push(("Strict-Transport-Security", "max-age=31536000")); }
    k.push(("X-Content-Type-Options", "nosniff"));
    k.push(("Referrer-Policy", "strict-origin-when-cross-origin"));
    k.push(("Permissions-Policy", "camera=(), microphone=(), geolocation=(), payment=(), usb=()"));
    k.push(("Cross-Origin-Opener-Policy", "same-origin"));
    if fuer == Fuer::Webspace { k.push(("X-Frame-Options", "DENY")); }
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn richtlinie_wie_in_sicherheit_6_3() {
        assert_eq!(
            csp(&[], true, Fuer::Webspace),
            "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'; object-src 'none'; upgrade-insecure-requests"
        );
        let m = csp(&["https://www.youtube-nocookie.com", "https://player.vimeo.com", "https://www.youtube-nocookie.com"], false, Fuer::Meta);
        assert!(!m.contains("frame-ancestors") && !m.contains("upgrade-insecure-requests"), "{m}");
        assert!(m.ends_with("; object-src 'none'; frame-src https://player.vimeo.com https://www.youtube-nocookie.com"), "{m}");
        assert!(csp(&[], false, Fuer::Vorschau("http://127.0.0.1:4000")).contains("; frame-ancestors http://127.0.0.1:4000;"));
    }

    #[test]
    fn hsts_nur_mit_https_und_einbetten_nur_in_der_vorschau() {
        assert!(!weitere_koepfe(false, Fuer::Webspace).iter().any(|(n, _)| *n == "Strict-Transport-Security"));
        assert!(weitere_koepfe(true, Fuer::Webspace).contains(&("Strict-Transport-Security", "max-age=31536000")));
        assert!(weitere_koepfe(false, Fuer::Webspace).contains(&("X-Frame-Options", "DENY")));
        assert!(!weitere_koepfe(false, Fuer::Vorschau("x")).iter().any(|(n, _)| *n == "X-Frame-Options"));
    }
}
