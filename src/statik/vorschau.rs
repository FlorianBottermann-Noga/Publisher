//! Die erzeugte Website in der Vorschau (docs/UMBAU.md 12.2, docs/SICHERHEIT.md 10): Der Router
//! der Vorschau liefert `ausgabe/<aktuell>/web` so aus, wie ein Webspace es mit der `.htaccess`
//! dieses Stands täte.
//!
//! - `/` und `/<pfad>/` zeigen `index.html` darin; `/<pfad>` ohne Schrägstrich leitet dorthin
//!   weiter, wenn es ein Ordner ist (wie `mod_dir`).
//! - Was fehlt, beantwortet `404.html` mit 404 (`ErrorDocument`).
//! - Eine Seite mit geladener Einbettung (`…/einbettung/<block>/`) zeigt die Vorschau nur nach
//!   einem Klick auf ihr selbst; ein Link von außen führt zur Seite ohne Rahmen (wie die Regel in
//!   `.htaccess`, `htaccess::EINBETTUNG`).
//! - Versteckte Dateien (`.htaccess`) gibt es nicht; `publisher/` (`stand.json`, `.htpasswd`)
//!   liegt außerhalb des Web-Ordners und ist nie erreichbar.
//! - Köpfe aus derselben Quelle wie `.htaccess` (`richtlinie`), mit den Anbietern, die die
//!   `.htaccess` dieses Stands nennt. Nur `frame-ancestors` nennt die Werkstatt statt `'none'`;
//!   HSTS und `upgrade-insecure-requests` fehlen (die Vorschau ist kein HTTPS-Webspace), und
//!   nichts wird zwischengespeichert.
//!
//! - **Hell oder dunkel** ([`farbmodus`]): Ein Theme mit dunkler Fassung folgt auf der Website der
//!   Einstellung des Geräts (`prefers-color-scheme`). Die Vorschau zeigt stattdessen die Fassung,
//!   die die Oberfläche wählt: `?farbmodus=hell|dunkel` an einer Seite merkt sie sich je Website,
//!   und jede Seite beider Vorschauen (Entwurf und erzeugte Website) trägt sie dann als
//!   `data-farbmodus` an `<html>`; die Themes setzen damit genau die Regeln der jeweiligen Fassung.
//!   So bleibt die Wahl auch nach Links, Suche und Formularen in der Vorschau.
//!
//! Erlaubt sind nur Pfade aus Kleinbuchstaben, Ziffern, `.`, `_` und `-` (so heißt jede Datei
//! des Web-Ordners), kein Teil beginnt mit einem Punkt, keiner ist ein Gerätename von Windows.

use super::{zeiger, AKTUELL, AUSGABE};
use crate::web::Status;
use crate::website::richtlinie::{self, Fuer};
use axum::body::Body;
use axum::http::{header, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Die Fassung, die die Vorschau zeigt, je Website (Datenbank): nur `hell` oder `dunkel`.
fn farbmodi() -> &'static Mutex<HashMap<PathBuf, &'static str>> {
    static FARBMODI: OnceLock<Mutex<HashMap<PathBuf, &'static str>>> = OnceLock::new();
    FARBMODI.get_or_init(Mutex::default)
}

/// Hell oder dunkel in der Vorschau (siehe oben): `?farbmodus=hell|dunkel` merkt die Wahl für
/// diese Website, ein anderer Wert hebt sie auf (dann gilt wieder das Gerät). Ohne den Wert gilt
/// die zuletzt gemerkte Wahl.
pub fn farbmodus(z: &Status, uri: &Uri) -> Option<&'static str> {
    let website = z.konfig.datenbank();
    let mut m = farbmodi().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(wert) = uri.query().unwrap_or("").split('&').find_map(|t| t.strip_prefix("farbmodus=")) {
        match wert {
            "hell" => { m.insert(website.clone(), "hell"); }
            "dunkel" => { m.insert(website.clone(), "dunkel"); }
            _ => { m.remove(&website); }
        }
    }
    m.get(&website).copied()
}

/// Setzt die Fassung als `data-farbmodus` an das erste `<html` einer Seite (siehe [`farbmodus`]).
pub fn mit_farbmodus(html: &str, modus: Option<&str>) -> String {
    match (modus, html.find("<html")) {
        (Some(m), Some(i)) => format!("{}<html data-farbmodus=\"{m}\"{}", &html[..i], &html[i + "<html".len()..]),
        _ => html.to_string(),
    }
}

/// Der Web-Ordner des aktuellen Stands, wenn es einen gibt.
pub fn web_ordner(z: &Status) -> Option<PathBuf> {
    let ausgabe = z.konfig.daten.join(AUSGABE);
    let name = zeiger(&ausgabe, AKTUELL)?;
    let web = ausgabe.join(name).join("web");
    web.is_dir().then_some(web)
}

/// Gerätenamen von Windows, die als Teil eines Pfads nie eine Datei meinen.
const GERAETE: [&str; 22] = ["con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9"];

/// Die Teile eines Pfads der Anfrage, wenn er im Web-Ordner liegen kann; `None` sonst. Ein
/// leerer letzter Teil steht für den Schrägstrich am Ende.
fn teile(pfad: &str) -> Option<Vec<&str>> {
    let rest = pfad.strip_prefix('/')?;
    if rest.is_empty() { return Some(Vec::new()); }
    let v: Vec<&str> = rest.split('/').collect();
    let letzter = v.len() - 1;
    for (i, t) in v.iter().enumerate() {
        if t.is_empty() {
            if i == letzter { continue; }
            return None;
        }
        let gut = t.len() <= 200 && !t.starts_with('.') && t.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b));
        let stamm = t.split('.').next().unwrap_or("");
        if !gut || GERAETE.contains(&stamm) { return None; }
    }
    Some(v)
}

/// Eine Datei des Web-Ordners (keine Verknüpfung, kein Ordner).
fn datei(web: &Path, teile: &[&str]) -> Option<PathBuf> {
    let p = teile.iter().fold(web.to_path_buf(), |p, t| p.join(t));
    std::fs::symlink_metadata(&p).ok().filter(|m| m.is_file()).map(|_| p)
}

/// Die Seite zu einer Adresse mit geladener Einbettung (`/x/einbettung/<block>/` → `/x/`,
/// `/einbettung/<block>/` → `/`), mit oder ohne Schrägstrich am Ende. Der Pfad muss schon durch
/// [`teile`] gegangen sein.
pub fn ohne_einbettung(pfad: &str) -> Option<&str> { crate::website::ausgabe::einbettung_aus(pfad).map(|(seite, _)| seite) }

fn ist_ordner(web: &Path, teile: &[&str]) -> bool {
    let p = teile.iter().fold(web.to_path_buf(), |p, t| p.join(t));
    std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir())
}

/// Der Medientyp nach der Endung, wie ihn ein Webspace mit der `.htaccess` aus `statik` sendet.
pub fn medientyp(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, e)| e).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "xml" => "application/xml; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "woff2" => "font/woff2",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

/// Die Anbieter, die die Richtlinie in `.htaccess` in `frame-src` nennt.
pub fn rahmen_aus(htaccess: &str) -> Vec<String> {
    htaccess
        .lines()
        .filter_map(|l| l.trim().strip_prefix("Header always set Content-Security-Policy \"")?.strip_suffix('"'))
        .flat_map(|csp| csp.split("; ").filter_map(|d| d.strip_prefix("frame-src ")).flat_map(|d| d.split(' ')).map(str::to_string).collect::<Vec<_>>())
        .collect()
}

/// Die Köpfe der Vorschau für den Web-Ordner `web`.
fn koepfe(r: &mut Response, web: &Path, werkstatt: &str, typ: &'static str) {
    let htaccess = std::fs::read_to_string(web.join(".htaccess")).unwrap_or_default();
    let rahmen = rahmen_aus(&htaccess);
    let rahmen: Vec<&str> = rahmen.iter().map(String::as_str).collect();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(typ));
    if let Ok(v) = HeaderValue::from_str(&richtlinie::csp(&rahmen, false, Fuer::Vorschau(werkstatt))) { h.insert(header::CONTENT_SECURITY_POLICY, v); }
    for (name, wert) in richtlinie::weitere_koepfe(false, Fuer::Vorschau(werkstatt)) {
        h.insert(name, HeaderValue::from_static(wert));
    }
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert("x-robots-tag", HeaderValue::from_static("noindex"));
}

/// Beantwortet eine lesende Anfrage an die erzeugte Website. `von_hier`: Die Anfrage kommt von
/// einer Seite der Vorschau (nur dann lädt eine Einbettung). `ohne_stand`: die Antwort, wenn es
/// noch keine erzeugte Website gibt.
pub async fn ausliefern(z: &Status, uri: &Uri, von_hier: bool, ohne_stand: impl FnOnce() -> Response) -> Response {
    let Some(web) = web_ordner(z) else { return ohne_stand() };
    let werkstatt = z.konfig.herkunft.werkstatt.clone();
    let modus = farbmodus(z, uri);
    let antwort = |status: StatusCode, inhalt: Vec<u8>, typ: &'static str| {
        let inhalt = match (modus, typ.starts_with("text/html")) {
            (Some(_), true) => mit_farbmodus(&String::from_utf8_lossy(&inhalt), modus).into_bytes(),
            _ => inhalt,
        };
        let mut r = (status, Body::from(inhalt)).into_response();
        koepfe(&mut r, &web, &werkstatt, typ);
        r
    };
    let nicht_gefunden = || match std::fs::read(web.join("404.html")) {
        Ok(b) => antwort(StatusCode::NOT_FOUND, b, "text/html; charset=utf-8"),
        Err(_) => antwort(StatusCode::NOT_FOUND, b"Nicht gefunden.".to_vec(), "text/plain; charset=utf-8"),
    };
    let Some(mut t) = teile(uri.path()) else { return nicht_gefunden() };
    if !von_hier {
        if let Some(seite) = ohne_einbettung(uri.path()) {
            let mut r = antwort(StatusCode::SEE_OTHER, Vec::new(), "text/plain; charset=utf-8");
            if let Ok(v) = HeaderValue::from_str(seite) { r.headers_mut().insert(header::LOCATION, v); }
            return r;
        }
    }
    let mit_schraegstrich = t.last().is_none_or(|x| x.is_empty());
    if mit_schraegstrich {
        t.pop();
        t.push("index.html");
    } else if datei(&web, &t).is_none() && ist_ordner(&web, &t) {
        // Wie `mod_dir`: ein Ordner nur mit Schrägstrich am Ende.
        let ziel = match uri.query() {
            Some(q) => format!("{}/?{q}", uri.path()),
            None => format!("{}/", uri.path()),
        };
        let mut r = antwort(StatusCode::MOVED_PERMANENTLY, Vec::new(), "text/plain; charset=utf-8");
        if let Ok(v) = HeaderValue::from_str(&ziel) { r.headers_mut().insert(header::LOCATION, v); }
        return r;
    }
    let Some(pfad) = datei(&web, &t) else { return nicht_gefunden() };
    match tokio::fs::read(&pfad).await {
        Ok(b) => antwort(StatusCode::OK, b, medientyp(t.last().copied().unwrap_or(""))),
        Err(_) => nicht_gefunden(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_pfade_des_web_ordners() {
        assert_eq!(teile("/"), Some(vec![]));
        assert_eq!(teile("/blog/"), Some(vec!["blog", ""]));
        assert_eq!(teile("/theme/basis-ab.css"), Some(vec!["theme", "basis-ab.css"]));
        assert_eq!(teile("/blog/seite/2/"), Some(vec!["blog", "seite", "2", ""]));
        for schlecht in ["", "x", "//", "/a//b", "/.htaccess", "/a/../b", "/..", "/a/./b", "/A.html", "/a%2fb", "/a\\b", "/a:b", "/con", "/nul.txt", "/blog/aux/", "/ä"] {
            assert_eq!(teile(schlecht), None, "{schlecht}");
        }
    }

    #[test]
    fn seite_ohne_einbettung() {
        assert_eq!(ohne_einbettung("/ueber-mich/einbettung/vid/"), Some("/ueber-mich/"));
        assert_eq!(ohne_einbettung("/einbettung/b-1x_2/"), Some("/"));
        assert_eq!(ohne_einbettung("/a/b/einbettung/vid"), Some("/a/b/"));
        for nicht in ["/", "/einbettung/", "/ueber-mich/", "/xeinbettung/vid/", "/einbettung/vid/x/", "/einbettung/a.b/"] {
            assert_eq!(ohne_einbettung(nicht), None, "{nicht}");
        }
    }

    #[test]
    fn anbieter_aus_der_htaccess() {
        let h = super::super::htaccess::text(&["https://player.vimeo.com", "https://www.youtube-nocookie.com"], &Default::default(), true, None);
        assert_eq!(rahmen_aus(&h), vec!["https://player.vimeo.com", "https://www.youtube-nocookie.com"]);
        assert!(rahmen_aus(&super::super::htaccess::text(&[], &Default::default(), true, None)).is_empty());
    }

    #[test]
    fn medientypen() {
        assert_eq!(medientyp("index.html"), "text/html; charset=utf-8");
        assert_eq!(medientyp("suche.json"), "application/json");
        assert_eq!(medientyp("a.bin"), "application/octet-stream");
        assert_eq!(medientyp("favicon.ico"), "image/x-icon");
        assert_eq!(medientyp("ohne"), "application/octet-stream");
    }
}
