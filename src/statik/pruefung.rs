//! Prüft den Web-Ordner, bevor er geschrieben wird (docs/UMBAU.md 12.2, docs/SICHERHEIT.md 6.3
//! und 14). Gelesen wird mit dem Tokenizer von html5ever, also so, wie ein Browser liest.
//!
//! **Fehler** (der Bau bricht ab): eine Endung, die nicht in den Web-Ordner gehört; ein
//! `<style>`-Element, ein `<script>` ohne `src`, ein Skript, das keine Theme-Datei mit Prüfsumme
//! ist, ein Attribut `style` oder `on…`, eine Adresse mit `javascript:`; ein `srcset` (Publisher
//! erzeugt keine Bilder, jedes Bild ist genau die eine Datei des Betreibers); eine Seite ohne
//! genau eine `<meta>`-Richtlinie, die der aus SICHERHEIT 6.3 entspricht.
//!
//! Der Inhalt verschlüsselter Beiträge und Seiten (E12) wird vor dem Verschlüsseln gelesen
//! ([`seite`]) und mitgeprüft: Er darf weder Skripte noch Stile, Ereignisattribute,
//! `javascript:` oder eine eigene Richtlinie enthalten, und seine Verweise und Anker zählen wie die
//! der Seite, in die er sich öffnet.
//!
//! **Warnungen** (stehen im Bericht): Verweise auf dieser Website, die ins Leere führen, und
//! Anker, die es auf der Zielseite nicht gibt. Sie können aus Inhalten stammen, die jemand von Hand
//! eingegeben hat, und sollen das Veröffentlichen nicht verhindern. Die Abnahme verlangt null.

use crate::website::richtlinie::{self, Fuer};
use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{BufferQueue, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Endungen, die im Web-Ordner vorkommen dürfen (dazu genau `.htaccess`). Kein `ico`: Das Favicon
/// ist eine PNG-Datei (ab 1.0.0, `website::favicon`).
pub const ENDUNGEN: [&str; 12] = ["html", "xml", "txt", "json", "css", "js", "woff2", "jpg", "png", "gif", "webp", "bin"];

/// Was eine Seite verweist und enthält.
#[derive(Debug, Default)]
pub struct Befund {
    /// Ziele aus `href`, `src`, `action`, `poster` und `data-index` (der Index der Suche).
    pub verweise: Vec<String>,
    /// Werte von `id` (Ziele von Ankern).
    pub ids: BTreeSet<String>,
    /// Inhalt jeder `<meta http-equiv="Content-Security-Policy">`.
    pub richtlinien: Vec<String>,
    /// `src` jedes Skripts.
    pub skripte: Vec<String>,
    /// Verstöße gegen „kein Inline-Code“.
    pub verstoesse: Vec<String>,
}

struct Sammler(RefCell<Befund>);

fn ohne_leerraum_klein(v: &str) -> String { v.chars().filter(|c| !c.is_whitespace() && !c.is_control()).collect::<String>().to_ascii_lowercase() }

impl TokenSink for Sammler {
    type Handle = ();
    fn process_token(&self, token: Token, _zeile: u64) -> TokenSinkResult<()> {
        let Token::TagToken(tag) = token else { return TokenSinkResult::Continue };
        if tag.kind != TagKind::StartTag { return TokenSinkResult::Continue; }
        let name: &str = &tag.name;
        let mut b = self.0.borrow_mut();
        let attr = |n: &str| tag.attrs.iter().find(|a| &*a.name.local == n).map(|a| a.value.to_string());
        for a in &tag.attrs {
            let an: &str = &a.name.local;
            let wert = a.value.to_string();
            if an.starts_with("on") { b.verstoesse.push(format!("<{name}> mit Ereignisattribut {an}")); }
            if an == "style" { b.verstoesse.push(format!("<{name}> mit Attribut style")); }
            if ohne_leerraum_klein(&wert).starts_with("javascript:") { b.verstoesse.push(format!("<{name} {an}> mit javascript:")); }
            match an {
                "href" | "src" | "action" | "poster" | "data-index" => b.verweise.push(wert),
                // Kleinere Größen rechnet Publisher nicht: Ein `srcset` nennte Dateien, die kein
                // Bau erzeugt.
                "srcset" | "imagesrcset" => b.verstoesse.push(format!("<{name}> mit {an}")),
                "id" => { b.ids.insert(wert); }
                _ => {}
            }
        }
        match name {
            "script" => {
                match attr("src") {
                    Some(s) => b.skripte.push(s),
                    None => b.verstoesse.push("<script> ohne src".into()),
                }
                TokenSinkResult::RawData(RawKind::ScriptData)
            }
            "style" => {
                b.verstoesse.push("<style>-Element".into());
                TokenSinkResult::RawData(RawKind::Rawtext)
            }
            "title" | "textarea" => TokenSinkResult::RawData(RawKind::Rcdata),
            "meta" => {
                if attr("http-equiv").is_some_and(|v| v.eq_ignore_ascii_case("content-security-policy")) {
                    b.richtlinien.push(attr("content").unwrap_or_default());
                }
                TokenSinkResult::Continue
            }
            _ => TokenSinkResult::Continue,
        }
    }
}

/// Liest eine Seite.
pub fn seite(html: &str) -> Befund {
    let t = Tokenizer::new(Sammler(RefCell::new(Befund::default())), TokenizerOpts::default());
    let q = BufferQueue::default();
    q.push_back(StrTendril::from_slice(html));
    let _ = t.feed(&q);
    t.end();
    t.sink.0.take()
}

/// Ergebnis der Prüfung.
#[derive(Debug, Default)]
pub struct Bericht {
    pub fehler: Vec<String>,
    pub warnungen: Vec<String>,
}

/// Ist `pfad` ein Name, der in den Web-Ordner darf?
pub fn endung_erlaubt(pfad: &str) -> bool {
    // Das einzige Skript: der Briefkasten, nur in der Wurzel (`.htaccess` erlaubt genau ihn).
    if pfad == ".htaccess" || pfad == "briefkasten.php" { return true; }
    let name = pfad.rsplit('/').next().unwrap_or(pfad);
    if name.starts_with('.') || pfad.split('/').any(|t| t.is_empty() || t == "." || t == ".." || (t.starts_with('.') && t != ".well-known")) { return false; }
    name.rsplit_once('.').is_some_and(|(_, e)| ENDUNGEN.contains(&e))
}

/// Die Datei im Web-Ordner zu einem Verweis auf dieser Website (ohne Anker), `None` für fremde
/// Ziele. `Err`: ein Verweis, den es statisch nicht geben darf (Abfrage, relativer Pfad).
fn lokales_ziel(v: &str) -> Result<Option<(String, Option<String>)>, String> {
    let v = v.trim();
    if v.is_empty() { return Err("leerer Verweis".into()); }
    let klein = v.to_ascii_lowercase();
    if ["https://", "http://", "mailto:", "tel:", "data:image/"].iter().any(|p| klein.starts_with(p)) { return Ok(None); }
    let (pfad, anker) = match v.split_once('#') {
        Some((p, a)) => (p, Some(a.to_string())),
        None => (v, None),
    };
    if pfad.is_empty() { return Ok(Some((String::new(), anker))); }
    if !pfad.starts_with('/') || pfad.starts_with("//") { return Err(format!("Verweis, der nicht mit / beginnt: {v}")); }
    if pfad.contains('?') { return Err(format!("Verweis mit Abfrage: {v}")); }
    Ok(Some((crate::website::ausgabe::datei_zu(pfad), anker)))
}

/// Prüft den Web-Ordner. `inhalt` liefert den Text einer Datei (nur für HTML gefragt); `https`
/// wie beim Bau. `geheim`: je Seite der Befund ihres verschlüsselten Inhalts, gelesen vor dem
/// Verschlüsseln.
pub fn pruefen(pfade: &BTreeSet<String>, inhalt: &dyn Fn(&str) -> Option<String>, https: bool, geheim: &BTreeMap<String, Befund>) -> Bericht {
    let mut r = Bericht::default();
    for p in pfade.iter().filter(|p| !endung_erlaubt(p)) { r.fehler.push(format!("{p}: gehört nicht in den Web-Ordner")); }
    // Eine Seite mit geladenem Rahmen nur unter einem Pfad, den die Regel der `.htaccess` erfasst;
    // sonst lüde ein Link von außen den Rahmen des Anbieters ohne Klick (SICHERHEIT 6.2).
    for p in pfade.iter().filter(|p| p.ends_with("/index.html") && p.rsplit('/').nth(2) == Some("einbettung")) {
        if !super::htaccess::einbettung_erfasst(p) { r.fehler.push(format!("{p}: Seite mit geladener Einbettung, die die Regel der .htaccess nicht erfasst")); }
    }
    let grund = richtlinie::csp(&[], https, Fuer::Meta);
    let mut befunde: BTreeMap<&str, Befund> = BTreeMap::new();
    for p in pfade.iter().filter(|p| p.ends_with(".html")) {
        let Some(html) = inhalt(p) else { continue };
        let b = seite(&html);
        for v in &b.verstoesse { r.fehler.push(format!("{p}: {v}")); }
        match b.richtlinien.as_slice() {
            [c] => {
                // Ohne `frame-src` muss sie der Richtlinie aus 6.3 gleichen; `frame-src` nur mit https-Ursprüngen.
                let (ohne, rahmen) = match c.split_once("; frame-src ") {
                    Some((a, r)) => (a.to_string() + if https { "; upgrade-insecure-requests" } else { "" }, r.trim_end_matches("; upgrade-insecure-requests").split(' ').map(str::to_string).collect::<Vec<_>>()),
                    None => (c.clone(), Vec::new()),
                };
                if ohne != grund { r.fehler.push(format!("{p}: Richtlinie weicht ab: {c}")); }
                for x in rahmen {
                    if !x.starts_with("https://") || x.len() < 9 || x[8..].contains(['/', '*', ' ', '\'']) { r.fehler.push(format!("{p}: frame-src mit {x}")); }
                }
            }
            _ => r.fehler.push(format!("{p}: {} <meta>-Richtlinien statt einer", b.richtlinien.len())),
        }
        for s in &b.skripte {
            let ok = s.strip_prefix("/theme/").and_then(|n| n.strip_suffix(".js")).and_then(|n| n.rsplit_once('-')).is_some_and(|(name, sha)| {
                !name.is_empty() && name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') && sha.len() == 64 && sha.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            });
            if !ok || !pfade.contains(s.trim_start_matches('/')) { r.fehler.push(format!("{p}: Skript {s}")); }
        }
        let mut b = b;
        if let Some(g) = geheim.get(p) {
            for v in &g.verstoesse { r.fehler.push(format!("{p} (verschlüsselt): {v}")); }
            for s in &g.skripte { r.fehler.push(format!("{p} (verschlüsselt): Skript {s}")); }
            if !g.richtlinien.is_empty() { r.fehler.push(format!("{p} (verschlüsselt): eigene Richtlinie")); }
            b.verweise.extend(g.verweise.iter().cloned());
            b.ids.extend(g.ids.iter().cloned());
        }
        befunde.insert(p.as_str(), b);
    }
    for p in geheim.keys().filter(|p| !befunde.contains_key(p.as_str())) { r.fehler.push(format!("{p}: verschlüsselter Inhalt ohne Seite")); }
    for (p, b) in &befunde {
        for v in &b.verweise {
            match lokales_ziel(v) {
                Err(e) => r.warnungen.push(format!("{p}: {e}")),
                Ok(None) => {}
                Ok(Some((datei, anker))) => {
                    let ziel = if datei.is_empty() { p.to_string() } else { datei };
                    if !pfade.contains(&ziel) {
                        r.warnungen.push(format!("{p}: Verweis ins Leere: {v}"));
                    } else if let Some(a) = anker.filter(|a| !a.is_empty()) {
                        if let Some(zb) = befunde.get(ziel.as_str()) {
                            if !zb.ids.contains(&a) { r.warnungen.push(format!("{p}: Anker fehlt: {v}")); }
                        }
                    }
                }
            }
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta() -> String { format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">", richtlinie::csp(&[], false, Fuer::Meta)) }

    #[test]
    fn inline_code_wird_gefunden() {
        let html = format!("<!doctype html><head>{}<title>a <b> c</title><style>x{{}}</style><script>alert(1)</script></head><body><p style=\"x\" onclick=\"y\"><a href=\" JavaScript:alert(1)\">x</a><script src=\"/theme/basis-{}.js\" defer></script>", meta(), "a".repeat(64));
        let b = seite(&html);
        assert_eq!(b.verstoesse.len(), 5, "{:?}", b.verstoesse);
        assert_eq!(b.skripte, vec![format!("/theme/basis-{}.js", "a".repeat(64))]);
        assert_eq!(b.richtlinien.len(), 1);
    }

    #[test]
    fn script_inhalt_ist_kein_markup() {
        // Was in einem Skript steht, sind keine Tags (der Tokenizer wechselt in den Rohtext).
        let b = seite("<script src=\"/x.js\">var a = '<img src=x onerror=y>';</script><p id=\"ziel\">");
        assert!(b.verstoesse.is_empty(), "{:?}", b.verstoesse);
        assert!(b.ids.contains("ziel"));
    }

    #[test]
    fn verweise_dateien_und_anker() {
        let seite_a = format!("<!doctype html><head>{}</head><body><a href=\"/b/#da\">B</a><a href=\"/c/\">C</a><a href=\"#hier\">H</a><img src=\"/medien/x.png\" width=\"480\" height=\"320\"><img src=\"/medien/y.png\"><a href=\"/b/?seite=2\">Q</a><a href=\"https://example.org/\">E</a><p id=\"hier\">", meta());
        let seite_b = format!("<!doctype html><head>{}</head><body><p id=\"da\">", meta());
        let pfade: BTreeSet<String> = ["index.html", "b/index.html", "medien/x.png", "medien/y.png", ".htaccess", "shell.php"].iter().map(|s| s.to_string()).collect();
        let r = pruefen(&pfade, &|p| match p { "index.html" => Some(seite_a.clone()), "b/index.html" => Some(seite_b.clone()), _ => None }, false, &BTreeMap::new());
        assert_eq!(r.fehler, vec!["shell.php: gehört nicht in den Web-Ordner".to_string()]);
        assert_eq!(r.warnungen.len(), 2, "{:?}", r.warnungen);
        assert!(r.warnungen.iter().any(|w| w.contains("/c/")) && r.warnungen.iter().any(|w| w.contains("Abfrage")));
        // Kleinere Größen gibt es nicht: ein `srcset` ist ein Fehler, auch im verschlüsselten Inhalt.
        assert_eq!(seite("<img src=\"/medien/x.png\" srcset=\"/medien/x.png 480w\"><link rel=\"preload\" imagesrcset=\"/medien/y.png 1x\">").verstoesse, ["<img> mit srcset", "<link> mit imagesrcset"]);

        // Der verschlüsselte Inhalt von b: Seine Anker zählen, seine Verweise werden geprüft, und
        // was in einer Seite verboten ist, ist es dort auch.
        let mut geheim = BTreeMap::new();
        geheim.insert("b/index.html".to_string(), seite("<h1 id=\"drin\">B</h1><a href=\"/fehlt/\">x</a><a href=\"/#hier\">y</a>"));
        let a2 = seite_a.replace("/b/#da", "/b/#drin");
        let r = pruefen(&pfade, &|p| match p { "index.html" => Some(a2.clone()), "b/index.html" => Some(seite_b.clone()), _ => None }, false, &geheim);
        assert_eq!(r.fehler.len(), 1, "{:?}", r.fehler);
        assert!(!r.warnungen.iter().any(|w| w.contains("#drin")), "{:?}", r.warnungen);
        assert!(r.warnungen.iter().any(|w| w.starts_with("b/index.html: Verweis ins Leere: /fehlt/")), "{:?}", r.warnungen);
        geheim.insert("b/index.html".to_string(), seite("<p onclick=\"x\">a</p><script src=\"/theme/basis-x.js\"></script>"));
        geheim.insert("c/index.html".to_string(), seite("<p>c</p>"));
        let r = pruefen(&pfade, &|p| match p { "index.html" => Some(seite_a.clone()), "b/index.html" => Some(seite_b.clone()), _ => None }, false, &geheim);
        assert_eq!(r.fehler.len(), 4, "{:?}", r.fehler);
    }

    #[test]
    fn nur_erlaubte_namen() {
        for gut in ["index.html", "medien/a-480.webp", "theme/basis-a.css", ".htaccess", ".well-known/security.txt", "suche.json", "favicon.png"] { assert!(endung_erlaubt(gut), "{gut}"); }
        for schlecht in ["a.php", "medien/x.PHP", "medien/.htaccess", ".git/config", "a//b.html", "../a.html", "x.svg", "x", "favicon.ico"] { assert!(!endung_erlaubt(schlecht), "{schlecht}"); }
    }

    /// Eine Seite mit geladenem Rahmen unter einem Pfad, den die Regel der `.htaccess` nicht
    /// erfasst, hält den Bau an: Ein Link von außen lüde dort den Rahmen ohne Klick.
    #[test]
    fn einbettung_nur_unter_pfaden_der_regel() {
        let pfade: BTreeSet<String> = ["einbettung/vid/index.html", "ueber-mich/einbettung/vid/index.html", "Ueber-Mich/einbettung/vid/index.html", "einbettung/index.html", "kategorie/einbettung/index.html"].iter().map(|s| s.to_string()).collect();
        let r = pruefen(&pfade, &|_| None, false, &BTreeMap::new());
        assert_eq!(r.fehler, vec!["Ueber-Mich/einbettung/vid/index.html: Seite mit geladener Einbettung, die die Regel der .htaccess nicht erfasst".to_string()]);
    }
}
