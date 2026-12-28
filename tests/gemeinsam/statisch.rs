//! Testhilfe: die statische Website, wie `statik` sie zuletzt gebaut hat (docs/UMBAU.md 12.2).
//!
//! [`Ausgabe::lesen`] nimmt den gültigen Ordner (`ausgabe/aktuell`). Seiten liest man unter ihrer
//! Adresse ([`Ausgabe::seite`]), jede Datei unter ihrem Pfad im Web-Ordner. Verschlüsselte
//! Beiträge und Seiten öffnet [`Ausgabe::oeffnen`] so, wie es `entschluesseln.js` im Browser tut:
//! Schlüssel aus Passwort und Salz der Seite, AES-GCM mit der Adresse als Zusatzdaten.

#![allow(dead_code)]

use super::Testserver;
use base64::Engine;
use publisher::statik::{self, verschluesselung};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// Ein gebauter Stand der statischen Website.
pub struct Ausgabe {
    /// `<daten>/ausgabe/<nummer>-<sha8>`.
    pub ordner: PathBuf,
    /// Jede Datei des Web-Ordners nach Pfad (`index.html`, `medien/<sha>.bin`, `.htaccess`).
    pub web: BTreeMap<String, Vec<u8>>,
    /// Jede Datei von `publisher/` nach Name (`stand.json`, `.htpasswd`).
    pub publisher: BTreeMap<String, Vec<u8>>,
}

/// Jede Datei unter `o` mit Inhalt, nach Pfad mit `/`.
pub fn dateien(o: &Path) -> BTreeMap<String, Vec<u8>> {
    fn sammeln(wurzel: &Path, o: &Path, aus: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(eintraege) = std::fs::read_dir(o) else { return };
        for e in eintraege.flatten() {
            let p = e.path();
            if p.is_dir() {
                sammeln(wurzel, &p, aus);
            } else {
                let rel = p.strip_prefix(wurzel).unwrap().components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/");
                aus.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut aus = BTreeMap::new();
    sammeln(o, o, &mut aus);
    aus
}

pub fn enthaelt(h: &[u8], nadel: &[u8]) -> bool { !nadel.is_empty() && h.windows(nadel.len()).any(|w| w == nadel) }

fn b64(s: &str) -> Vec<u8> { base64::engine::general_purpose::STANDARD.decode(s).expect("Base64") }

/// Der Wert eines Attributs im ersten Element, das `marke` enthält (einfach gelesen; die Werte
/// sind Base64 und Zahlen).
fn attribut<'a>(html: &'a str, marke: &str, name: &str) -> Option<&'a str> {
    let start = html.find(marke)?;
    let ende = start + html[start..].find('>')?;
    let tag = &html[start..ende];
    let i = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let rest = &tag[i..];
    Some(&rest[..rest.find('"')?])
}

/// Der geöffnete Inhalt einer verschlüsselten Seite: das HTML im `<main>` und die Angaben zu den
/// verschlüsselten Bildern.
#[derive(Debug)]
pub struct Geoeffnet {
    pub html: String,
    pub bilder: serde_json::Map<String, Value>,
}

impl Ausgabe {
    /// Der gültige Ordner nach dem letzten Bau (der Bau muss gelungen sein).
    pub async fn lesen(s: &Testserver) -> Ausgabe {
        let lage = statik::lage(&s.z).await.expect("Lage");
        assert!(lage.fehler.is_none(), "Bau gescheitert: {lage:?}");
        let name = lage.ordner.expect("ein gebauter Ordner");
        let ordner = s.z.konfig.daten.join(statik::AUSGABE).join(name);
        Ausgabe { web: dateien(&ordner.join("web")), publisher: dateien(&ordner.join("publisher")), ordner }
    }

    /// Die Datei unter `pfad` im Web-Ordner als Text.
    pub fn text(&self, pfad: &str) -> Option<String> { self.web.get(pfad).map(|b| String::from_utf8(b.clone()).expect("UTF-8")) }

    /// Die Seite unter `adresse` (`/`, `/blog/`, `/beitraege/x/`, auch ohne `/` am Ende).
    pub fn seite(&self, adresse: &str) -> Option<String> {
        let a = adresse.trim_start_matches('/').trim_end_matches('/');
        self.text(&if a.is_empty() { "index.html".to_string() } else if a.contains('.') { a.to_string() } else { format!("{a}/index.html") })
    }

    /// Wie [`Ausgabe::seite`], aber die Seite muss es geben.
    pub fn muss(&self, adresse: &str) -> String { self.seite(adresse).unwrap_or_else(|| panic!("keine Seite {adresse}; da sind {:?}", self.web.keys().collect::<Vec<_>>())) }

    /// Ist `nadel` in irgendeiner Datei des Web-Ordners? Liefert die erste, die sie enthält.
    pub fn wo(&self, nadel: &[u8]) -> Option<&str> { self.web.iter().find(|(_, b)| enthaelt(b, nadel)).map(|(p, _)| p.as_str()) }

    /// Wie [`Ausgabe::wo`], aber auch in `publisher/`.
    pub fn wo_ueberall(&self, nadel: &[u8]) -> Option<String> {
        self.wo(nadel).map(str::to_string).or_else(|| self.publisher.iter().find(|(_, b)| enthaelt(b, nadel)).map(|(p, _)| format!("publisher/{p}")))
    }

    /// Öffnet die verschlüsselte Seite unter `adresse` mit `passwort`. `None`: Das Passwort passt
    /// nicht. Die Seite muss verschlüsselt sein.
    pub fn oeffnen(&self, adresse: &str, passwort: &str) -> Option<Geoeffnet> {
        let html = self.muss(adresse);
        oeffnen(&html, &kanonisch(adresse), passwort)
    }

    /// Öffnet ein verschlüsseltes Bild aus den Angaben eines geöffneten Inhalts.
    pub fn bild(&self, angabe: &Value) -> Option<Vec<u8>> {
        let datei = angabe["datei"].as_str()?.trim_start_matches('/');
        let daten = self.web.get(datei)?;
        let schluessel: [u8; 32] = b64(angabe["schluessel"].as_str()?).try_into().ok()?;
        let iv: [u8; 12] = b64(angabe["iv"].as_str()?).try_into().ok()?;
        verschluesselung::bild_oeffnen(&schluessel, &iv, daten)
    }
}

/// Die Adresse, wie der Bau sie bindet: mit `/` am Anfang und am Ende.
pub fn kanonisch(adresse: &str) -> String {
    let a = adresse.trim_matches('/');
    if a.is_empty() { "/".into() } else { format!("/{a}/") }
}

/// Die Adresse, unter der ein Browser eine Adresse des Stands abruft: Seiten mit `/` am Ende
/// ([`kanonisch`]), Dateien (ein Punkt im letzten Teil: `feed.xml`, `theme/x-<sha>.css`) wie sie
/// heißen.
pub fn adresse(a: &str) -> String {
    if a.rsplit('/').next().is_some_and(|letzter| letzter.contains('.')) { a.to_string() } else { kanonisch(a) }
}

/// Der erste Wert eines Attributs (`href="…"`, `src="…"`) in `html`, der mit `anfang` beginnt,
/// etwa der Name der Theme-Datei mit Prüfsumme: `verweis(h, "/theme/website-")`.
pub fn verweis<'a>(html: &'a str, anfang: &str) -> Option<&'a str> {
    let i = html.find(&format!("\"{anfang}"))? + 1;
    let rest = &html[i..];
    Some(&rest[..rest.find('"')?])
}

/// Wie [`verweis`], aber der erste, der auch auf `ende` endet (`verweis_mit(h, "/theme/basis-", ".js")`).
pub fn verweis_mit<'a>(html: &'a str, anfang: &str, ende: &str) -> Option<&'a str> {
    html.match_indices(&format!("\"{anfang}")).find_map(|(i, _)| {
        let rest = &html[i + 1..];
        let wert = &rest[..rest.find('"')?];
        wert.ends_with(ende).then_some(wert)
    })
}

/// Die Richtlinie einer erzeugten Seite (`<meta http-equiv="Content-Security-Policy">`), entmaskiert.
pub fn meta_csp(html: &str) -> Option<String> {
    let marke = "<meta http-equiv=\"Content-Security-Policy\" content=\"";
    let i = html.find(marke)? + marke.len();
    let rest = &html[i..];
    Some(rest[..rest.find('"')?].replace("&#39;", "'").replace("&amp;", "&"))
}

/// Die strenge Richtlinie einer erzeugten Seite (docs/SICHERHEIT.md 6.3): genau eine im `<meta>`,
/// nur eigene Quellen und kein `unsafe`; im HTML kein Inline-Stil, kein Inline-Skript, keine
/// Handler, nichts von fremden Servern, Skripte nur aus `theme/`.
pub fn csp_pruefen(html: &str, wo: &str) {
    assert_eq!(html.matches("<meta http-equiv=\"Content-Security-Policy\"").count(), 1, "{wo}");
    let csp = meta_csp(html).unwrap();
    assert!(csp.starts_with("default-src 'none'; script-src 'self'; style-src 'self';") && !csp.contains("unsafe"), "{wo}: {csp}");
    for nie in ["<style", " style=\"", "<script>", "=\"javascript:", "='javascript:", "src=\"http", "src=\"//", "href=\"//", "?v="] {
        assert!(!html.contains(nie), "{wo}: {nie}");
    }
    if let Some(h) = handler(html) { panic!("{wo}: Handler {h}"); }
    for (i, _) in html.match_indices("<script") {
        let tag = &html[i..i + html[i..].find('>').unwrap()];
        assert!(tag.contains(" src=\"/theme/"), "{wo}: {tag}");
    }
}

/// Das erste Attribut eines Elements, das ein Ereignis-Handler ist (`<x … onclick=…>`, auch ohne
/// Anführungszeichen, in jeder Schreibweise). Text zwischen Elementen und Werte von Attributen
/// zählen nicht: Eine maskierte Nutzlast wie `alt="&quot; onfocus=&quot;…"` ist kein Handler.
pub fn handler(html: &str) -> Option<&str> {
    let b = html.as_bytes();
    let mut i = 0;
    while let Some(k) = html[i..].find('<') {
        let start = i + k;
        let mut j = start + 1;
        if !b.get(j).is_some_and(u8::is_ascii_alphabetic) {
            i = j;
            continue;
        }
        while j < b.len() && !b[j].is_ascii_whitespace() && b[j] != b'>' { j += 1; }
        loop {
            while j < b.len() && (b[j].is_ascii_whitespace() || b[j] == b'/') { j += 1; }
            if j >= b.len() || b[j] == b'>' { break; }
            let name = j;
            while j < b.len() && !b[j].is_ascii_whitespace() && !b"=>/".contains(&b[j]) { j += 1; }
            let n = &html[name..j];
            if n.len() > 2 && n[..2].eq_ignore_ascii_case("on") { return Some(&html[start..j]); }
            while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
            if b.get(j) != Some(&b'=') { continue; }
            j += 1;
            while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
            match b.get(j) {
                Some(&q) if q == b'"' || q == b'\'' => j += 1 + html[j + 1..].find(q as char).map_or(b.len() - j - 1, |x| x + 1),
                _ => while j < b.len() && !b[j].is_ascii_whitespace() && b[j] != b'>' { j += 1; },
            }
        }
        i = j.min(b.len());
    }
    None
}

/// Ist die Seite verschlüsselt (trägt sie einen Tresor)?
pub fn verschluesselt(html: &str) -> bool { html.contains("<section class=\"block verschluesselt\"") }

/// `K` aus Passwort, Salz und Runden, einmal je Test-Programm: Die Ableitung ist bewusst teuer, und
/// Tests öffnen dieselbe Seite oft mehrfach.
fn ableiten(passwort: &str, salz: [u8; 16], runden: u32) -> Arc<verschluesselung::Schluessel> {
    type Ablage = Mutex<HashMap<(String, [u8; 16], u32), Arc<verschluesselung::Schluessel>>>;
    static SCHLUESSEL: OnceLock<Ablage> = OnceLock::new();
    let ablage = SCHLUESSEL.get_or_init(Default::default);
    let wofuer = (passwort.to_string(), salz, runden);
    if let Some(k) = ablage.lock().unwrap().get(&wofuer) { return k.clone(); }
    let k = Arc::new(verschluesselung::Schluessel::ableiten(passwort, salz, runden));
    ablage.lock().unwrap().insert(wofuer, k.clone());
    k
}

/// Öffnet den Tresor in `html` (der Seite unter `adresse`) mit `passwort`, wie `entschluesseln.js`.
pub fn oeffnen(html: &str, adresse: &str, passwort: &str) -> Option<Geoeffnet> {
    let marke = "<section class=\"block verschluesselt\"";
    assert!(html.contains(marke), "{adresse} ist nicht verschlüsselt:\n{html}");
    let salz: [u8; 16] = b64(attribut(html, marke, "data-salz").unwrap()).try_into().expect("Salz");
    let runden: u32 = attribut(html, marke, "data-runden").unwrap().parse().unwrap();
    assert_eq!(runden, verschluesselung::RUNDEN, "Runden der Seite");
    let iv: [u8; 12] = b64(attribut(html, marke, "data-iv").unwrap()).try_into().expect("IV");
    let daten = b64(attribut(html, marke, "data-inhalt").unwrap());
    let k = ableiten(passwort, salz, runden);
    let klar = verschluesselung::inhalt_oeffnen(&k, adresse, &verschluesselung::Verschluesselt { iv, daten })?;
    let v: Value = serde_json::from_slice(&klar).expect("JSON im Tresor");
    Some(Geoeffnet { html: v["html"].as_str().expect("html").to_string(), bilder: v["bilder"].as_object().cloned().unwrap_or_default() })
}

/// Ein Element einer Seite mit seinen Attributen ([`elemente`]).
#[derive(Debug)]
pub struct Element {
    /// Der Name, klein geschrieben.
    pub name: String,
    /// Name (klein) und Wert (ohne Anführungszeichen, `&amp;` aufgelöst) jedes Attributs.
    pub attribute: Vec<(String, String)>,
}

impl Element {
    pub fn wert(&self, name: &str) -> Option<&str> { self.attribute.iter().find(|(n, _)| n == name).map(|(_, w)| w.as_str()) }
}

/// Die Elemente in `html` in ihrer Reihenfolge, auch die in `<template>`, ohne Kommentare. Genügt
/// für das HTML, das Publisher selbst schreibt (Werte in Anführungszeichen, kein Skript und kein
/// Stil im Dokument).
pub fn elemente(html: &str) -> Vec<Element> {
    let b = html.as_bytes();
    let mut aus = Vec::new();
    let mut i = 0;
    while let Some(k) = html[i..].find('<') {
        let start = i + k;
        if html[start..].starts_with("<!--") {
            i = start + 4 + html[start + 4..].find("-->").map_or(html.len() - start - 4, |x| x + 3);
            continue;
        }
        let mut j = start + 1;
        if !b.get(j).is_some_and(u8::is_ascii_alphabetic) {
            i = j;
            continue;
        }
        while j < b.len() && !b[j].is_ascii_whitespace() && b[j] != b'>' && b[j] != b'/' { j += 1; }
        let name = html[start + 1..j].to_ascii_lowercase();
        let mut attribute = Vec::new();
        loop {
            while j < b.len() && (b[j].is_ascii_whitespace() || b[j] == b'/') { j += 1; }
            if j >= b.len() || b[j] == b'>' { break; }
            let n0 = j;
            while j < b.len() && !b[j].is_ascii_whitespace() && !b"=>/".contains(&b[j]) { j += 1; }
            let n = html[n0..j].to_ascii_lowercase();
            while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
            if b.get(j) != Some(&b'=') {
                attribute.push((n, String::new()));
                continue;
            }
            j += 1;
            while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
            let w = match b.get(j) {
                Some(&q) if q == b'"' || q == b'\'' => {
                    let e = j + 1 + html[j + 1..].find(q as char).unwrap_or(b.len() - j - 1);
                    let w = &html[j + 1..e];
                    j = (e + 1).min(b.len());
                    w
                }
                _ => {
                    let w0 = j;
                    while j < b.len() && !b[j].is_ascii_whitespace() && b[j] != b'>' { j += 1; }
                    &html[w0..j]
                }
            };
            attribute.push((n, w.replace("&amp;", "&")));
        }
        aus.push(Element { name, attribute });
        i = j.min(b.len());
    }
    aus
}

/// Öffnet jeden Tresor des Web-Ordners mit einem der `passwoerter`; je Seite (Pfad der Datei) der
/// geöffnete Inhalt. Jeder muss sich öffnen lassen.
pub fn alle_oeffnen(aus: &Ausgabe, passwoerter: &[&str]) -> BTreeMap<String, Geoeffnet> {
    let mut offen = BTreeMap::new();
    for (p, b) in &aus.web {
        if !p.ends_with("index.html") { continue; }
        let h = String::from_utf8_lossy(b);
        if !verschluesselt(&h) { continue; }
        let adresse = format!("/{}", p.trim_end_matches("index.html"));
        let g = passwoerter.iter().find_map(|pw| oeffnen(&h, &adresse, pw)).unwrap_or_else(|| panic!("{p}: kein Passwort öffnet den Tresor"));
        offen.insert(p.clone(), g);
    }
    offen
}

fn ist_hex64(s: &str) -> bool { s.len() == 64 && s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) }

/// `/theme/<name>-<sha256>.<endung>` (auch in Unterordnern von `theme/`)?
fn theme_datei(adresse: &str, endung: &str) -> bool {
    adresse.strip_prefix("/theme/").and_then(|r| r.strip_suffix(endung)).and_then(|r| r.rsplit_once('-')).is_some_and(|(name, sha)| !name.is_empty() && ist_hex64(sha))
}

/// Verweisprüfung der statischen Website (docs/UMBAU.md 12.2). Liefert jeden Fehler als Zeile.
///
/// - Jede Adresse dieser Website (`/…` oder `<basis>/…`) in `href`, `src`, `action`, `poster`,
///   `data-*` und in `og:image` nennt eine Datei des Web-Ordners: eine Seite mit `/` am Ende
///   (Ordner mit `index.html`), sonst die Datei selbst. Ohne `?`, denn der Host kennt keine
///   Parameter; keine relativen Adressen, kein `javascript:`.
/// - Kein `srcset`: Publisher rechnet ab 1.0.0 keine kleineren Größen, jedes Bild ist eine Datei.
/// - Jeder Anker (`#x`, `/seite/#x`) nennt eine `id` der Zielseite.
/// - Skripte und Stile kommen nur aus `theme/<name>-<sha256>.js|css`.
/// - Jedes `url()` der Stile in `theme/` nennt eine Datei; Sitemap und Feed nennen nur Seiten,
///   die es gibt.
/// - Jede Datei in `medien/` und `theme/` ist von irgendwo verwiesen: Nichts liegt im Web-Ordner,
///   was keine Seite zeigt.
///
/// `geoeffnet` nennt je Seite den geöffneten Tresor ([`alle_oeffnen`]): Seine Verweise und Anker
/// zählen mit; ein Bild darin, dessen Prüfsumme in `bilder` steht, muss als verschlüsselte Datei
/// (`bilder[sha].datei`) da sein.
pub fn verweise_pruefen(web: &BTreeMap<String, Vec<u8>>, basis: &str, geoeffnet: &BTreeMap<String, Geoeffnet>) -> Vec<String> {
    let mut fehler = Vec::new();
    let mut verwiesen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut seiten: BTreeMap<&str, Vec<Element>> = BTreeMap::new();
    for (p, b) in web.iter().filter(|(p, _)| p.ends_with(".html")) {
        let mut h = String::from_utf8_lossy(b).into_owned();
        if let Some(g) = geoeffnet.get(p) { h.push_str(&g.html); }
        seiten.insert(p, elemente(&h));
    }
    let ids: BTreeMap<&str, std::collections::BTreeSet<&str>> = seiten.iter().map(|(p, e)| (*p, e.iter().filter_map(|x| x.wert("id")).collect())).collect();

    // Prüft eine Adresse aus `wo` (Datei) und vermerkt ihr Ziel.
    let mut adresse = |roh: &str, wo: &str, bilder: Option<&serde_json::Map<String, Value>>, fehler: &mut Vec<String>| {
        let roh = roh.trim();
        if roh.is_empty() { return fehler.push(format!("{wo}: leere Adresse")); }
        if roh.to_ascii_lowercase().starts_with("javascript:") { return fehler.push(format!("{wo}: {roh}")); }
        let (pfad, anker) = match roh.strip_prefix(basis).unwrap_or(roh).split_once('#') {
            Some((p, a)) => (p, Some(a)),
            None => (roh.strip_prefix(basis).unwrap_or(roh), None),
        };
        let ziel = if pfad.is_empty() {
            // Nur ein Anker: auf dieser Seite.
            wo.to_string()
        } else if pfad.starts_with("//") {
            return;
        } else if !pfad.starts_with('/') {
            if pfad.contains(':') { return; } // fremd, mailto:, tel:, data:
            return fehler.push(format!("{wo}: relative Adresse {roh}"));
        } else if pfad.contains('?') {
            return fehler.push(format!("{wo}: Parameter in {roh}"));
        } else if let Some((sha, b)) = bilder.and_then(|b| pfad.strip_prefix("/medien/").and_then(|r| r.get(..64)).and_then(|s| b.get(s).map(|x| (s, x)))) {
            // Bild nur eines geschützten Inhalts: die verschlüsselte Datei.
            let datei = b["datei"].as_str().unwrap_or("").trim_start_matches('/').to_string();
            if !web.contains_key(&datei) { fehler.push(format!("{wo}: verschlüsseltes Bild {sha} fehlt ({datei})")); }
            verwiesen.insert(datei);
            return;
        } else if let Some(ordner) = pfad.strip_suffix('/') {
            format!("{}index.html", if ordner.is_empty() { String::new() } else { format!("{}/", &ordner[1..]) })
        } else if web.contains_key(&pfad[1..]) {
            pfad[1..].to_string()
        } else if web.contains_key(&format!("{}/index.html", &pfad[1..])) {
            return fehler.push(format!("{wo}: {roh} ohne / am Ende"));
        } else {
            return fehler.push(format!("{wo}: {roh} gibt es nicht"));
        };
        if !web.contains_key(&ziel) { return fehler.push(format!("{wo}: {roh} gibt es nicht ({ziel})")); }
        if let Some(a) = anker {
            match ids.get(ziel.as_str()) {
                _ if a.is_empty() => fehler.push(format!("{wo}: leerer Anker in {roh}")),
                Some(i) if i.contains(a) => {}
                _ => fehler.push(format!("{wo}: Anker {roh} fehlt in {ziel}")),
            }
        }
        verwiesen.insert(ziel);
    };

    for (p, e) in &seiten {
        let bilder = geoeffnet.get(*p).map(|g| &g.bilder);
        for x in e {
            for (n, w) in &x.attribute {
                match n.as_str() {
                    "href" | "src" | "action" | "poster" => adresse(w, p, bilder, &mut fehler),
                    "srcset" | "imagesrcset" => fehler.push(format!("{p}: <{}> mit {n}", x.name)),
                    "content" if matches!(x.wert("property").or(x.wert("name")), Some("og:image" | "twitter:image")) => adresse(w, p, bilder, &mut fehler),
                    // Die Werte eines Tresors sind base64 und beginnen manchmal mit „/“.
                    "data-salz" | "data-iv" | "data-inhalt" => {}
                    d if d.starts_with("data-") && w.starts_with('/') => adresse(w, p, bilder, &mut fehler),
                    _ => {}
                }
            }
            if x.name == "script" {
                let src = x.wert("src").unwrap_or("");
                if !theme_datei(src, ".js") { fehler.push(format!("{p}: Skript {src:?} nicht aus theme/<name>-<sha256>.js")); }
            }
            if x.name == "link" && x.wert("rel") == Some("stylesheet") {
                let href = x.wert("href").unwrap_or("");
                if !theme_datei(href, ".css") { fehler.push(format!("{p}: Stil {href:?} nicht aus theme/<name>-<sha256>.css")); }
            }
        }
    }
    for xml in ["sitemap.xml", "feed.xml"] {
        let Some(b) = web.get(xml) else { continue };
        let t = String::from_utf8_lossy(b);
        for teil in t.split("<loc>").skip(1) { adresse(&teil[..teil.find("</loc>").unwrap()], xml, None, &mut fehler); }
        for x in elemente(&t).iter().filter(|x| x.name == "link") { adresse(x.wert("href").unwrap_or(""), xml, None, &mut fehler); }
    }
    for (p, b) in web.iter().filter(|(p, _)| p.starts_with("theme/") && p.ends_with(".css")) {
        let css = String::from_utf8_lossy(b);
        let ordner = &p[..p.rfind('/').unwrap() + 1];
        for teil in css.split("url(").skip(1) {
            let w = teil[..teil.find(')').unwrap_or(teil.len())].trim().trim_matches(|c| c == '"' || c == '\'');
            if w.starts_with("data:") || w.starts_with('#') { continue; }
            let datei = match w.strip_prefix('/') { Some(a) => a.to_string(), None => format!("{ordner}{w}") };
            if !web.contains_key(&datei) { fehler.push(format!("{p}: url({w}) gibt es nicht")); }
            verwiesen.insert(datei);
        }
    }
    for p in web.keys().filter(|p| p.starts_with("medien/") || p.starts_with("theme/")) {
        if !verwiesen.contains(p) { fehler.push(format!("{p}: von keiner Seite verwiesen")); }
    }
    fehler
}

/// [`csp_pruefen`] für die Seite einer Einbettung nach dem Klick: Ihr Rahmen lädt vom Anbieter,
/// und genau dessen Ursprung steht in `frame-src`.
pub fn csp_pruefen_einbettung(html: &str, wo: &str) {
    let csp = meta_csp(html).unwrap_or_else(|| panic!("{wo}: keine Richtlinie"));
    let rahmen = csp.split(';').map(str::trim).find_map(|d| d.strip_prefix("frame-src ")).unwrap_or_else(|| panic!("{wo}: frame-src fehlt: {csp}"));
    let erlaubt: Vec<&str> = rahmen.split_whitespace().collect();
    let mut h = html.to_string();
    let mut anzahl = 0;
    for e in elemente(html).iter().filter(|e| e.name == "iframe") {
        let src = e.wert("src").unwrap_or_else(|| panic!("{wo}: Rahmen ohne src"));
        assert!(erlaubt.iter().any(|q| src.starts_with(&format!("{q}/"))), "{wo}: {src} steht nicht in frame-src {rahmen}");
        h = h.replace(&format!("src=\"{}\"", src.replace('&', "&amp;")), "src=\"\"");
        anzahl += 1;
    }
    assert!(anzahl >= 1, "{wo}: kein Rahmen");
    csp_pruefen(&h, wo);
}
