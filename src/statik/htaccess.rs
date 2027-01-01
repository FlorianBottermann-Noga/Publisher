//! `.htaccess` des Web-Ordners (docs/SICHERHEIT.md 6.2 und 6.3) für Apache und LiteSpeed. Ohne
//! `<If>` (LiteSpeed kennt es nur teilweise): Die Richtlinie im Kopf nennt die Anbieter der ganzen
//! Website, jede Seite ihre eigenen im `<meta>`; der Browser wendet beide an.
//!
//! Die Datei verweigert jedes Skript außer `briefkasten.php` in der Wurzel, wenn der Bau ihn
//! mitbringt. HTTPS ist immer erzwungen (Weiterleitung und HSTS); hochgeladen wird die Website
//! ohnehin erst, wenn die Werkstatt HTTPS für ihre Adresse geprüft hat (`webspace::ohne_https`).
//!
//! Mit Passwort für die ganze Website (E13) verlangt die Datei eine Anmeldung (`AuthType Basic`)
//! gegen `.htpasswd` außerhalb des Web-Ordners. Wo diese Datei auf dem Webspace liegt, weiß erst
//! das Hochladen (Phase 3); bis dahin verweigert `.htaccess` jeden Zugriff, damit nichts
//! ungeschützt hinausgeht.

use crate::website::richtlinie::{self, Fuer};
use std::fmt::Write;

/// Was vom Webspace in `.htaccess` eingeht.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Webspace {
    /// Der absolute Pfad von `.htpasswd` auf dem Webspace (Phase 3), wenn bekannt.
    pub htpasswd: Option<String>,
    /// `briefkasten.php` liegt im Web-Ordner (ein Kontaktformular, der Webspace eingerichtet).
    pub briefkasten: bool,
}

/// Der Briefkasten darf laufen, auch mit Passwort für die ganze Website: Er gibt nichts aus, was
/// auf dem Webspace liegt. `<Files>` gilt in jedem Unterordner; dort verweigert ihn die
/// Umschreiberegel.
pub const BRIEFKASTEN: &str = concat!(
    "# Der Briefkasten: genau diese Datei darf laufen, auch mit Passwort für die ganze Website,\n",
    "# denn sie gibt nichts aus. In Unterordnern nie.\n",
    "<Files \"briefkasten.php\">\n  Require all granted\n</Files>\n",
    "<IfModule mod_rewrite.c>\n  RewriteEngine On\n  RewriteRule ^.+/briefkasten\\.php$ - [F,NC]\n</IfModule>\n\n",
);

/// Endungen, die nie ausgeführt werden (SICHERHEIT 6.2), ohne Rücksicht auf Groß- und
/// Kleinschreibung.
const SKRIPTE: &str = "php[0-9]?|phtml|phar|pht|phps|pl|pm|py|pyc|rb|cgi|fcgi|sh|bash|asp|aspx|jsp|jspx|shtml|shtm|stm|exe|dll|so";

/// Probedateien der Werkstatt im Web-Ordner (`schaufenster::pruefung`).
pub const PROBE: &str = "^publisher-probe-[0-9a-f]{16}\\.txt$";

/// Namen mit Prüfsumme (Theme-Dateien, Schriften, Bilder), die sich nie ändern.
pub const MIT_PRUEFSUMME: &str = "^([a-z0-9-]+-)?[0-9a-f]{64}(-[0-9]+)?\\.(css|js|woff2|jpg|png|gif|webp|bin)$";

/// Einbettungen laden erst nach einem Klick auf dieser Website (SICHERHEIT 6.3, Befund S2 aus
/// 0.17): Wer von außen auf `…/einbettung/<block>/` kommt, landet auf derselben Seite ohne Rahmen.
/// Wie in der Vorschau muss `Sec-Fetch-Site` `same-origin` sein; ohne den Kopf zählt ein `Referer`
/// mit demselben Host. Das Ziel besteht nur aus Teilen, die mit Buchstabe, Ziffer, `_` oder `-`
/// beginnen, also nie `//…` (keine offene Weiterleitung). Die Regel erfasst auch die Datei selbst
/// (`…/einbettung/<block>/index.html`), denn Apache liefert sie unter diesem Namen ebenso aus.
/// Jede Seite mit geladenem Rahmen muss unter einem Pfad liegen, den die Regel erfasst; das prüft
/// der Bau ([`einbettung_erfasst`], `pruefung::pruefen`). Ohne `mod_rewrite` zeigt die Adresse den
/// Rahmen, wie die Vorschau ihn nach dem Klick zeigt.
pub const EINBETTUNG: &str = concat!(
    "# Einbettungen erst nach einem Klick auf dieser Website: Ein Link von außen auf\n",
    "# …/einbettung/<block>/ führt zur Seite ohne Rahmen.\n",
    "<IfModule mod_rewrite.c>\n",
    "  RewriteEngine On\n",
    "  RewriteCond %{HTTP:Sec-Fetch-Site} .\n",
    "  RewriteCond %{HTTP:Sec-Fetch-Site} !^same-origin$ [NC]\n",
    "  RewriteRule ^((?:[a-z0-9_-][a-z0-9._-]*/)*)einbettung/[A-Za-z0-9_-]{1,64}(?:/(?:index\\.html)?)?$ /$1 [R=303,L]\n",
    "  RewriteCond %{HTTP:Sec-Fetch-Site} ^$\n",
    "  RewriteCond %{HTTP_HOST}@@%{HTTP_REFERER} !^([^@/]+)@@https?://\\1/ [NC]\n",
    "  RewriteRule ^((?:[a-z0-9_-][a-z0-9._-]*/)*)einbettung/[A-Za-z0-9_-]{1,64}(?:/(?:index\\.html)?)?$ /$1 [R=303,L]\n",
    "</IfModule>\n\n",
);

/// Ob die Regel [`EINBETTUNG`] die Seite mit geladenem Rahmen unter `pfad` im Web-Ordner
/// (`<teile>/einbettung/<block>/index.html`) erfasst: dieselben Zeichen wie ihr Muster. Seiten,
/// Texte und Sammlungen bekommen ihre Adressen aus `stand::slug_aus` (nur `a` bis `z`, Ziffern,
/// `-`); was dennoch anders aussieht (etwa aus einer Sicherung), lädt ohne Klick und hält den Bau an.
pub fn einbettung_erfasst(pfad: &str) -> bool {
    let teil_gut = |t: &str| {
        let erlaubt = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-';
        t.bytes().next().is_some_and(erlaubt) && t.bytes().all(|b| erlaubt(b) || b == b'.')
    };
    let Some((vorne, block)) = pfad.strip_suffix("/index.html").and_then(|o| o.rsplit_once('/')) else { return false };
    let Some(teile) = vorne.strip_suffix("einbettung") else { return false };
    let block_gut = (1..=64).contains(&block.len()) && block.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    block_gut && (teile.is_empty() || teile.strip_suffix('/').is_some_and(|t| t.split('/').all(teil_gut)))
}

/// Ein Pfad, den `AuthUserFile` in Anführungszeichen sicher nimmt.
fn htpasswd_pfad(p: &str) -> bool {
    p.starts_with('/') && p.len() <= 1024 && !p.split('/').any(|t| t == "..") && p.chars().all(|c| !c.is_control() && c != '"' && c != '\\')
}

/// Der Inhalt von `_headers` im Paket (`paket::KOEPFE`) für Cloudflare Pages und Netlify: dieselben
/// Köpfe wie in `.htaccess` mit erzwungenem HTTPS, lange Zwischenspeicherung unter `theme/` und
/// `medien/` (nur Namen mit Prüfsumme). Cloudflare nimmt höchstens 2000 Zeichen je Zeile.
pub fn koepfe(rahmen: &[&str]) -> String {
    let mut h = String::from("# SlowAutomatics Publisher: Köpfe für Cloudflare Pages und Netlify (docs/SICHERHEIT.md 6.5).\n/*\n");
    let _ = writeln!(h, "  Content-Security-Policy: {}", richtlinie::csp(rahmen, true, Fuer::Webspace));
    for (name, wert) in richtlinie::weitere_koepfe(true, Fuer::Webspace) { let _ = writeln!(h, "  {name}: {wert}"); }
    for ort in ["/theme/*", "/medien/*"] { let _ = writeln!(h, "{ort}\n  Cache-Control: public, max-age=31536000, immutable"); }
    h
}

/// Die erste Zeile der Regeln für den Wartungsmodus; an ihr erkennt die Selbstprüfung ihn.
pub const WARTUNG: &str = "# Wartungsmodus: 503 für alles außer den Rechtsseiten und ihren Dateien.";

/// Die Regeln des Wartungsmodus (`website::wartung`): 503 mit dem Hinweis aus `index.html`. So
/// behalten Suchmaschinen die Seiten, die gerade fehlen.
/// Ausgenommen sind die Rechtsseiten (`offen`, ohne Schrägstrich am Anfang), Theme, Bilder, Favicon,
/// `robots.txt`, der Briefkasten, die Probedateien der Werkstatt und alles Versteckte, das seine
/// eigene Regel hat. `REDIRECT_STATUS`: Die Seite zu einem Fehler liefert Apache über eine innere
/// Weiterleitung aus. Sie darf weder den Hinweis (503) noch einmal abweisen noch aus dem 404 einer
/// verborgenen Datei einen 503 machen. Ohne `mod_rewrite` antworten die
/// Startseite mit 200 und alles andere mit 404, beide mit dem Hinweis.
fn wartung(offen: &[String]) -> String {
    let sicher = |s: &&String| s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    let mut frei: Vec<String> = offen.iter().filter(sicher).map(|s| format!("{s}(/|$)")).collect();
    frei.extend(["theme/", "medien/", "favicon\\.png$", "robots\\.txt$", "briefkasten\\.php$", "publisher-probe-[0-9a-f]{16}\\.txt$"].map(str::to_string));
    format!(
        "{WARTUNG}\nErrorDocument 503 /index.html\n<IfModule mod_rewrite.c>\n  RewriteEngine On\n  RewriteCond %{{ENV:REDIRECT_STATUS}} !^[45]\n  RewriteCond %{{REQUEST_URI}} !/\\.\n  RewriteCond %{{REQUEST_URI}} !^/({})\n  RewriteRule ^ - [R=503,L]\n</IfModule>\n\n",
        frei.join("|")
    )
}

/// Der Inhalt von `.htaccess`. `rahmen`: Ursprünge aller eingebetteten Anbieter der Website;
/// `offen`: ohne Passwort für die ganze Website; `in_wartung`: im Wartungsmodus die Adressen, die
/// erreichbar bleiben.
pub fn text(rahmen: &[&str], w: &Webspace, offen: bool, in_wartung: Option<&[String]>) -> String {
    let mut h = String::new();
    h.push_str("# SlowAutomatics Publisher: Regeln für Apache und LiteSpeed (docs/SICHERHEIT.md 6.2, 6.3).\n");
    h.push_str("# Entsteht mit jedem Bau neu; was hier von Hand geändert wird, geht verloren.\n\n");
    h.push_str("Options -Indexes -ExecCGI -Includes\nDirectoryIndex index.html\nErrorDocument 404 /404.html\n");
    h.push_str("AddDefaultCharset utf-8\nAddCharset utf-8 .css .js .xml .txt\nAddType font/woff2 .woff2\n\n");
    h.push_str("# Keine Skripte, auch keine, die jemand ablegt.\n");
    let _ = writeln!(h, "<FilesMatch \"(?i)\\.({SKRIPTE})$\">\n  Require all denied\n</FilesMatch>");
    h.push_str("# Versteckte Dateien und Ordner, außer .well-known.\n");
    h.push_str("RedirectMatch 404 \"(^|/)\\.(?!well-known(/|$))\"\n\n");
    if !offen {
        match w.htpasswd.as_deref().filter(|p| htpasswd_pfad(p)) {
            Some(p) => {
                h.push_str("# Passwort für die ganze Website.\n");
                let _ = writeln!(h, "AuthType Basic\nAuthName \"Geschützte Website\"\nAuthUserFile \"{p}\"\nRequire valid-user\n");
                h.push_str("# Probedateien von Publisher (Prüfung der Adresse) auch ohne Anmeldung; sie enthalten nur Zufall.\n");
                let _ = writeln!(h, "<FilesMatch \"{PROBE}\">\n  Require all granted\n</FilesMatch>\n");
            }
            None => h.push_str("# Passwort für die ganze Website: Bis der Ort von .htpasswd feststeht, bleibt alles zu.\nRequire all denied\n\n"),
        }
    }
    // Nach den Regeln für Skripte und Passwort: Ein späterer Abschnitt ersetzt ihre Anforderung.
    if w.briefkasten { h.push_str(BRIEFKASTEN); }
    // HTTPS immer. Hinter einem Zwischenserver, der TLS beendet, ist %{HTTPS} aus; dann sagt
    // X-Forwarded-Proto, wie der Besucher kam (sonst leitete die Regel endlos um).
    h.push_str("<IfModule mod_rewrite.c>\n  RewriteEngine On\n  RewriteCond %{HTTPS} !=on\n  RewriteCond %{HTTP:X-Forwarded-Proto} !=https [NC]\n  RewriteRule ^ https://%{HTTP_HOST}%{REQUEST_URI} [L,R=301]\n</IfModule>\n\n");
    if let Some(adressen) = in_wartung { h.push_str(&wartung(adressen)); }
    if !rahmen.is_empty() { h.push_str(EINBETTUNG); }
    h.push_str("<IfModule mod_headers.c>\n");
    let _ = writeln!(h, "  Header always set Content-Security-Policy \"{}\"", richtlinie::csp(rahmen, true, Fuer::Webspace));
    for (name, wert) in richtlinie::weitere_koepfe(true, Fuer::Webspace) {
        let _ = writeln!(h, "  Header always set {name} \"{wert}\"");
    }
    let _ = writeln!(h, "  <FilesMatch \"{MIT_PRUEFSUMME}\">\n    Header set Cache-Control \"public, max-age=31536000, immutable\"\n  </FilesMatch>");
    h.push_str("  <FilesMatch \"\\.(html|xml|txt)$\">\n    Header set Cache-Control \"no-cache\"\n  </FilesMatch>\n");
    h.push_str("</IfModule>\n");
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regeln_aus_sicherheit_6_2() {
        let h = text(&["https://www.youtube-nocookie.com"], &Webspace::default(), true, None);
        assert!(h.contains("Options -Indexes -ExecCGI"));
        assert!(h.contains("ErrorDocument 404 /404.html"));
        assert!(h.contains("(?i)\\.(php[0-9]?|phtml|phar"), "{h}");
        assert!(!h.contains("briefkasten"), "ohne Briefkasten ist jedes Skript verweigert");
        let b = text(&[], &Webspace { briefkasten: true, ..Webspace::default() }, true, None);
        assert!(b.contains("<Files \"briefkasten.php\">\n  Require all granted\n</Files>\n") && b.contains("RewriteRule ^.+/briefkasten\\.php$ - [F,NC]"), "{b}");
        assert!(b.find("<Files \"briefkasten.php\">").unwrap() > b.find("Require all denied\n</FilesMatch>").unwrap(), "nach der Sperre aller Skripte");
        assert!(h.contains("RedirectMatch 404"));
        assert!(h.contains("frame-src https://www.youtube-nocookie.com; upgrade-insecure-requests\""), "{h}");
        assert!(h.contains("frame-ancestors 'none'") && h.contains("X-Frame-Options \"DENY\""));
        // HTTPS immer erzwungen, auch mit Passwort für die ganze Website.
        for mit in [h.clone(), text(&[], &Webspace::default(), false, None)] {
            assert!(mit.contains("Strict-Transport-Security \"max-age=31536000\"") && mit.contains("upgrade-insecure-requests") && mit.contains("R=301"));
            assert!(mit.contains("RewriteCond %{HTTP:X-Forwarded-Proto} !=https [NC]\n  RewriteRule ^ https://"), "{mit}");
        }
        assert!(!h.contains("<If "), "LiteSpeed kennt <If> nur teilweise");
        assert!(h.contains("einbettung/[A-Za-z0-9_-]{1,64}(?:/(?:index\\.html)?)?$ /$1 [R=303,L]") && h.contains("!^([^@/]+)@@https?://\\1/ [NC]"), "{h}");
        assert!(!text(&[], &Webspace::default(), true, None).contains("einbettung"), "ohne Einbettungen keine Regel");
        assert!(!h.contains("\nRequire all denied\n") && !h.contains("AuthType"), "offen: ohne Anmeldung");
    }

    #[test]
    fn koepfe_fuer_cloudflare_mit_https() {
        let k = koepfe(&["https://www.youtube-nocookie.com"]);
        assert!(k.contains("/*\n  Content-Security-Policy: default-src 'none';") && k.contains("frame-src https://www.youtube-nocookie.com") && k.contains("upgrade-insecure-requests\n"), "{k}");
        assert!(k.contains("\n  Strict-Transport-Security: max-age=31536000\n") && k.contains("\n  X-Frame-Options: DENY\n"), "{k}");
        assert!(k.contains("/theme/*\n  Cache-Control: public, max-age=31536000, immutable\n/medien/*\n"), "{k}");
        assert!(k.lines().all(|z| z.len() < 2000), "Cloudflare: höchstens 2000 Zeichen je Zeile");
    }

    /// Jede Seite mit geladenem Rahmen, die der Bau schreibt, erfasst die Regel; was sie nicht
    /// erfasst (Großbuchstaben, Umlaute, Leerzeichen, leere Teile), erkennt der Bau.
    #[test]
    fn welche_pfade_die_regel_erfasst() {
        for ja in ["einbettung/vid/index.html", "ueber-mich/einbettung/vid/index.html", "beitraege/ein-text-2/einbettung/b-1x_2/index.html", "a/b.c/einbettung/X/index.html", "_x/einbettung/e/index.html"] {
            assert!(einbettung_erfasst(ja), "{ja}");
        }
        let lang = format!("x/einbettung/{}/index.html", "a".repeat(65));
        for nein in ["Ueber/einbettung/vid/index.html", "über/einbettung/vid/index.html", "a b/einbettung/vid/index.html", "a//einbettung/vid/index.html", ".a/einbettung/vid/index.html", "xeinbettung/vid/index.html", "x/einbettung/v.d/index.html", "x/einbettung/vid/seite.html", &lang] {
            assert!(!einbettung_erfasst(nein), "{nein}");
        }
    }

    #[test]
    fn passwort_fuer_die_ganze_website() {
        let zu = text(&[], &Webspace::default(), false, None);
        assert!(zu.contains("\nRequire all denied\n") && !zu.contains("AuthType"), "ohne bekannten Ort von .htpasswd bleibt alles zu: {zu}");
        let w = Webspace { htpasswd: Some("/home/kunde/publisher/.htpasswd".into()), ..Webspace::default() };
        let mit = text(&[], &w, false, None);
        assert!(mit.contains("AuthType Basic\nAuthName \"Geschützte Website\"\nAuthUserFile \"/home/kunde/publisher/.htpasswd\"\nRequire valid-user\n"), "{mit}");
        assert!(!mit.contains("\nRequire all denied\n"));
        assert!(mit.contains("<FilesMatch \"^publisher-probe-[0-9a-f]{16}\\.txt$\">\n  Require all granted\n</FilesMatch>"), "{mit}");
        assert!(!text(&[], &w, true, None).contains("publisher-probe"), "offen braucht es keine Ausnahme");
        let b = text(&[], &Webspace { briefkasten: true, ..w.clone() }, false, None);
        assert!(b.find("<Files \"briefkasten.php\">").unwrap() > b.find("Require valid-user").unwrap(), "der Briefkasten auch ohne Anmeldung: {b}");
        for schlecht in ["relativ/.htpasswd", "/a\"b", "/a/../b", "/a\nRequire all granted", "/a\\b"] {
            let w = Webspace { htpasswd: Some(schlecht.into()), ..Webspace::default() };
            let t = text(&[], &w, false, None);
            assert!(t.contains("\nRequire all denied\n") && !t.contains("AuthUserFile"), "{schlecht:?}");
        }
    }

    #[test]
    fn wartungsmodus_laesst_nur_die_rechtsseiten() {
        let h = text(&[], &Webspace { briefkasten: true, ..Webspace::default() }, true, Some(&["impressum".into(), "datenschutz".into(), "a b\"".into()]));
        assert!(h.contains(WARTUNG) && h.contains("ErrorDocument 503 /index.html"), "{h}");
        let regel = h.lines().find(|z| z.contains("REQUEST_URI} !^/(")).unwrap();
        for frei in ["impressum(/|$)", "datenschutz(/|$)", "theme/", "medien/", "robots\\.txt$", "briefkasten\\.php$", "publisher-probe-"] { assert!(regel.contains(frei), "{frei}: {regel}"); }
        assert!(!regel.contains('"'), "nur Adressen aus erlaubten Zeichen: {regel}");
        let https = h.find("R=301").unwrap();
        assert!(https < h.find("R=503").unwrap(), "erst HTTPS, dann der Hinweis");
        assert!(!text(&[], &Webspace::default(), true, None).contains("503"), "sonst keine Regel");
    }
}
