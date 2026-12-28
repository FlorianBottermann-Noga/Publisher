//! Zeichenformate bleiben strukturierte Bereiche in UTF-16-Koordinaten, niemals fremdes HTML.
use crate::fehler::{Ergebnis, Fehler};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub fn feldtext(text: &str, daten: &Map<String, Value>, feld: &str) -> Option<String> {
    match feld {
        "t" => Some(text.to_string()),
        "r" => Some(daten.get("rechts").and_then(Value::as_str).unwrap_or("").to_string()),
        "m" => Some(daten.get("mitte").and_then(Value::as_str).unwrap_or("").to_string()),
        "q" => Some(daten.get("von").and_then(Value::as_str).unwrap_or("").to_string()),
        _ if feld.starts_with('p') => {
            let (i, k) = feld[1..].split_once('_')?;
            let p = daten.get("bilder")?.as_array()?.get(i.parse::<usize>().ok()?)?;
            if k == "u" { Some(p.get("unterschrift").and_then(Value::as_str).unwrap_or("").to_string()) }
            else { let i = k.strip_prefix('b')?.parse::<usize>().ok()?; Some(p.get("blasen")?.as_array()?.get(i)?.get("text")?.as_str()?.to_string()) }
        }
        _ if feld.starts_with('e') => {
            let (i, k) = feld[1..].split_once('_')?;
            Some(daten.get("eintraege")?.as_array()?.get(i.parse::<usize>().ok()?)?.get(k)?.as_str()?.to_string())
        }
        _ if feld.starts_with('s') => text.split('\n').nth(feld[1..].parse::<usize>().ok()?).map(str::to_string),
        _ if feld.starts_with('c') => {
            let (r, c) = feld[1..].split_once('_')?;
            text.split('\n').nth(r.parse::<usize>().ok()?)?.split('\t').nth(c.parse::<usize>().ok()?).map(str::to_string)
        }
        _ => None,
    }
}

/// Liegt `n` auf einer Zeichengrenze von `z`? In UTF-16 nur nicht zwischen den Hälften eines
/// Surrogatpaars. Einmal kodiert, prüft das jede Stelle in O(1) statt den Text je Format neu zu
/// durchlaufen.
fn grenze(z: &[u16], n: u64) -> bool {
    usize::try_from(n).is_ok_and(|n| n == z.len() || z.get(n).is_some_and(|u| !(0xDC00..=0xDFFF).contains(u)))
}

pub fn pruefen(art: &str, text: &str, daten: &mut Map<String, Value>) -> Ergebnis<()> {
    let Some(roh) = daten.remove("formate") else { return Ok(()) };
    let fehler = || Fehler::ungueltig("Die Zeichenformate haben keine gültigen Textbereiche.");
    let quelle = roh.as_object().ok_or_else(fehler)?;
    let mut aus = Map::new();
    let mut anzahl = 0;
    for (feld, werte) in quelle {
        let erlaubt = feld == "t" || match feld.chars().next() {
            Some('q') => art == "zitat", Some('r' | 'm') => art == "spalten",
            Some('s') => matches!(art,"schritte"|"checkliste"), Some('c') => art == "tabelle",
            Some('p') => art == "galerie", Some('e') => matches!(art,"karten"|"kennzahlen"|"fragen"|"zeitleiste"), _ => false,
        };
        if !erlaubt { return Err(fehler()); }
        let z: Vec<u16> = feldtext(text, daten, feld).ok_or_else(fehler)?.encode_utf16().collect();
        let l = werte.as_array().ok_or_else(fehler)?;
        anzahl += l.len();
        if anzahl > 1000 { return Err(fehler()); }
        let mut neu = Vec::new();
        for x in l {
            let art = x.get("art").and_then(Value::as_str).ok_or_else(fehler)?;
            if !["fett", "kursiv", "unterstrichen", "durchgestrichen", "link", "fussnote"].contains(&art) { return Err(fehler()); }
            let von = x.get("von").and_then(Value::as_u64).ok_or_else(fehler)?;
            let bis = x.get("bis").and_then(Value::as_u64).ok_or_else(fehler)?;
            if (von > bis || (von == bis && art != "fussnote")) || !grenze(&z, von) || !grenze(&z, bis) { return Err(fehler()); }
            let mut e = json!({"art":art,"von":von,"bis":bis});
            if art == "link" {
                let adresse = super::bloecke::link_pruefen(x.get("wert").and_then(Value::as_str).unwrap_or("")).filter(|a| !a.is_empty()).ok_or_else(fehler)?;
                e["wert"] = json!(adresse);
            } else if art == "fussnote" {
                let wert = x.get("wert").and_then(Value::as_str).unwrap_or("").trim();
                if wert.is_empty() || wert.chars().count() > 2000 { return Err(fehler()); }
                e["wert"] = json!(wert);
            }
            if !neu.contains(&e) { neu.push(e); }
        }
        neu.sort_by_key(|e| (e["von"].as_u64().unwrap_or(0), e["bis"].as_u64().unwrap_or(0), e["art"].as_str().unwrap_or("").to_string()));
        if !neu.is_empty() { aus.insert(feld.clone(), Value::Array(neu)); }
    }
    if !aus.is_empty() { daten.insert("formate".into(), Value::Object(aus)); }
    Ok(())
}
/// Dieselbe Maskierung wie überall auf der Website (auch ohne Steuerzeichen, die XML verbietet).
use crate::website::esc;

// ------------------------------------------------------------ Zeilenenden

/// Entfernt jedes CR, auf das (nach weiteren CR) ein LF folgt. Liefert den neuen Text und die
/// UTF-16-Stellen der entfernten Zeichen im alten Text, oder `None`, wenn nichts zu tun ist.
fn ohne_cr(s: &str) -> Option<(String, Vec<usize>)> {
    if !s.contains("\r\n") { return None; }
    let (mut aus, mut weg, mut offen) = (String::with_capacity(s.len()), Vec::new(), Vec::new());
    let mut pos = 0;
    for c in s.chars() {
        match c {
            '\r' => offen.push(pos),
            '\n' => { weg.append(&mut offen); aus.push('\n'); }
            _ => { for _ in offen.drain(..) { aus.push('\r'); } aus.push(c); }
        }
        pos += c.len_utf16();
    }
    for _ in offen { aus.push('\r'); }
    Some((aus, weg))
}

/// Eine Stelle nach dem Entfernen der Zeichen `weg` (aufsteigend).
fn verschoben(p: u64, weg: &[usize]) -> u64 { p - weg.partition_point(|&r| (r as u64) < p) as u64 }

fn stellen_anpassen(formate: Option<&mut Value>, feld: &str, f: impl Fn(u64) -> u64) {
    let Some(l) = formate.and_then(|f| f.get_mut(feld)).and_then(Value::as_array_mut) else { return };
    for x in l {
        for k in ["von", "bis"] { if let Some(n) = x[k].as_u64() { x[k] = json!(f(n)); } }
    }
}

/// Zeilenenden einheitlich als LF (beim Speichern und beim Darstellen). Die Formatbereiche
/// wandern mit: Sie zählen UTF-16-Einheiten des Texts, so wie er gespeichert wurde, und ohne
/// Umrechnung verschöbe jedes CRLF davor Fett, Link oder Fußnote um eine Stelle.
pub fn zeilenenden(text: &mut String, daten: Option<&mut Map<String, Value>>) {
    let mut leer = Map::new();
    let daten = daten.unwrap_or(&mut leer);
    if let Some((neu, weg)) = ohne_cr(text) {
        let mut formate = daten.get_mut("formate");
        stellen_anpassen(formate.as_deref_mut(), "t", |p| verschoben(p, &weg));
        // Schritte und Zellen verlieren höchstens CR an ihrem Ende: Stellen dahinter rücken an das Ende.
        if let Some(Value::Object(f)) = formate {
            for (feld, l) in f.iter_mut().filter(|(k, _)| k.starts_with('s') || k.starts_with('c')) {
                let Some(laenge) = feldtext(&neu, &Map::new(), feld).map(|s| s.encode_utf16().count() as u64) else { continue };
                for x in l.as_array_mut().into_iter().flatten() {
                    for k in ["von", "bis"] { if let Some(n) = x[k].as_u64() { x[k] = json!(n.min(laenge)); } }
                }
            }
        }
        *text = neu;
    }
    let mut felder: Vec<String> = vec!["q".into(), "m".into(), "r".into()];
    for (i, b) in daten.get("bilder").and_then(Value::as_array).into_iter().flatten().enumerate() {
        felder.push(format!("p{i}_u"));
        for n in 0..b.get("blasen").and_then(Value::as_array).map_or(0, Vec::len) { felder.push(format!("p{i}_b{n}")); }
    }
    for (i, e) in daten.get("eintraege").and_then(Value::as_array).into_iter().flatten().enumerate() {
        for k in e.as_object().into_iter().flat_map(|o| o.keys()) { felder.push(format!("e{i}_{k}")); }
    }
    for feld in felder {
        let Some(alt) = feldtext("", daten, &feld) else { continue };
        let Some((neu, weg)) = ohne_cr(&alt) else { continue };
        if let Some(ziel) = feldwert(daten, &feld) { *ziel = Value::String(neu); }
        stellen_anpassen(daten.get_mut("formate"), &feld, |p| verschoben(p, &weg));
    }
}

/// Der Wert hinter einem Feld in `daten` (Zitatquelle, rechte Spalte, Bild- und Sammlungstexte).
fn feldwert<'a>(daten: &'a mut Map<String, Value>, feld: &str) -> Option<&'a mut Value> {
    match feld {
        "q" => daten.get_mut("von"),
        "r" => daten.get_mut("rechts"),
        "m" => daten.get_mut("mitte"),
        _ if feld.starts_with('p') => {
            let (i, k) = feld[1..].split_once('_')?;
            let bild = daten.get_mut("bilder")?.get_mut(i.parse::<usize>().ok()?)?;
            if k == "u" { bild.get_mut("unterschrift") } else { bild.get_mut("blasen")?.get_mut(k.strip_prefix('b')?.parse::<usize>().ok()?)?.get_mut("text") }
        }
        _ if feld.starts_with('e') => {
            let (i, k) = feld[1..].split_once('_')?;
            daten.get_mut("eintraege")?.get_mut(i.parse::<usize>().ok()?)?.get_mut(k)
        }
        _ => None,
    }
}

// ------------------------------------------------------------ Lesereihenfolge und Fußnoten

/// Die Felder eines Blocks in Lesereihenfolge, wie die Website sie zeigt. Diese eine Ordnung
/// nummeriert die Fußnoten überall gleich; die Schlüsselordnung von `formate` täte es nicht
/// (`q` vor `t`, `r` vor `t`, `c10_0` vor `c2_0`, `p0_b0` vor `p0_u`, `e0_text` vor `e0_titel`).
/// Leere Schritt- und Checklistenzeilen zeigt keine Darstellung, Einbettungen tragen keine Formate,
/// Galerien und Sammlungen haben keinen eigenen Blocktext, und Bildtexte zeigt nur die Folge.
pub fn lesefelder(art: &str, text: &str, daten: &Value) -> Vec<String> {
    let eintraege = || daten.get("eintraege").and_then(Value::as_array).map_or(0, Vec::len);
    match art {
        "zitat" => vec!["t".into(), "q".into()],
        "spalten" if daten.get("spalten").and_then(Value::as_u64) == Some(3) => vec!["t".into(), "m".into(), "r".into()],
        "spalten" => vec!["t".into(), "r".into()],
        "schritte" | "checkliste" => text.split('\n').enumerate().filter(|(_, z)| !z.trim().is_empty()).map(|(i, _)| format!("s{i}")).collect(),
        "tabelle" => text.split('\n').enumerate().flat_map(|(r, z)| (0..z.split('\t').count()).map(move |c| format!("c{r}_{c}"))).collect(),
        "galerie" => {
            let folge = daten.get("anordnung").and_then(Value::as_str) == Some("folge");
            daten.get("bilder").and_then(Value::as_array).into_iter().flatten().enumerate()
                .flat_map(|(i, b)| std::iter::once(format!("p{i}_u")).chain((0..if folge { b.get("blasen").and_then(Value::as_array).map_or(0, Vec::len) } else { 0 }).map(move |n| format!("p{i}_b{n}"))))
                .collect()
        }
        "karten" | "kennzahlen" | "fragen" | "zeitleiste" => {
            // Schritte zeigen die Zeit nicht.
            let schritte = daten.get("form").and_then(Value::as_str) == Some("schritte");
            let felder: &[&str] = match art { "karten" => &["titel", "text"], "kennzahlen" => &["wert", "text"], "fragen" => &["frage", "antwort"], _ if schritte => &["titel", "text"], _ => &["zeit", "titel", "text"] };
            (0..eintraege()).flat_map(|i| felder.iter().map(move |f| format!("e{i}_{f}"))).collect()
        }
        "einbettung" | "trennlinie" | "umbruch" => Vec::new(),
        _ => vec!["t".into()],
    }
}

/// Vorbereitung eines Texts für die Website: Zeilenenden als LF (mit umgerechneten Formaten) und
/// alle Fußnoten durchgehend in Lesereihenfolge nummeriert (`nr` an jeder Fußnote, die eine
/// Darstellung zeigt).
pub fn vorbereiten(bloecke: &mut Value) {
    let mut nr = 0u64;
    for b in bloecke.as_array_mut().into_iter().flatten() {
        let Some(o) = b.as_object_mut() else { continue };
        let mut text = o.get("text").and_then(Value::as_str).unwrap_or("").to_string();
        let daten = match o.get_mut("daten") { Some(Value::Object(d)) => Some(d), _ => None };
        if text.contains("\r\n") || daten.is_some() {
            let hatte = text.contains("\r\n");
            zeilenenden(&mut text, daten);
            if hatte { o.insert("text".into(), Value::String(text.clone())); }
        }
        let art = o.get("art").and_then(Value::as_str).unwrap_or("absatz").to_string();
        let Some(daten) = o.get_mut("daten") else { continue };
        let felder = lesefelder(&art, &text, daten);
        let Some(formate) = daten.get_mut("formate").and_then(Value::as_object_mut) else { continue };
        for l in formate.values_mut().filter_map(Value::as_array_mut) {
            for x in l.iter_mut().filter_map(Value::as_object_mut) { x.remove("nr"); }
        }
        for feld in felder {
            let Some(l) = formate.get_mut(&feld).and_then(Value::as_array_mut) else { continue };
            // Innerhalb eines Felds wie beim Zeichnen: nach der Endstelle, Bereichsnoten vor
            // Punktnoten an derselben Stelle, sonst in gespeicherter Reihenfolge.
            let mut folge: Vec<(u64, bool, usize)> = l.iter().enumerate().filter(|(_, x)| x["art"] == "fussnote")
                .map(|(i, x)| (x["bis"].as_u64().unwrap_or(0), x["von"].as_u64() == x["bis"].as_u64(), i)).collect();
            folge.sort_unstable();
            for (_, _, i) in folge { nr += 1; l[i]["nr"] = json!(nr); }
        }
    }
}

fn notiz_id(block: &str, feld: &str, i: usize) -> String { format!("anmerkung-{block}-{feld}-{i}") }

/// Hat das Feld eine nummerierte Fußnote (also etwas, das gezeigt werden muss, auch ohne Text)?
pub fn hat_fussnote(daten: &Value, feld: &str) -> bool {
    daten.get("formate").and_then(|f| f.get(feld)).and_then(Value::as_array).is_some_and(|l| l.iter().any(|x| x["art"] == "fussnote" && x["nr"].is_u64()))
}

/// Die Anmerkungen eines ganzen (vorbereiteten) Texts als eine Liste in Nummernfolge, am Textende.
pub fn anmerkungen(bloecke: &Value) -> String {
    let mut l: Vec<(u64, String, &str)> = Vec::new();
    for b in bloecke.as_array().into_iter().flatten() {
        let block = b.get("id").and_then(Value::as_str).unwrap_or("text");
        for (feld, liste) in b.get("daten").and_then(|d| d.get("formate")).and_then(Value::as_object).into_iter().flatten() {
            for (i, x) in liste.as_array().into_iter().flatten().enumerate() {
                if let (Some("fussnote"), Some(nr)) = (x["art"].as_str(), x["nr"].as_u64()) {
                    l.push((nr, notiz_id(block, feld, i), x["wert"].as_str().unwrap_or("")));
                }
            }
        }
    }
    if l.is_empty() { return String::new(); }
    l.sort_by_key(|x| x.0);
    let mut aus = String::from("<ol class=\"fussnoten\">");
    for (_, id, wert) in l { aus.push_str(&format!("<li id=\"{}\">{}</li>", esc(&id), esc(wert))); }
    aus.push_str("</ol>\n");
    aus
}

// ------------------------------------------------------------ Darstellung

/// Ein gültiges Format eines Felds, wie die Darstellung es braucht.
#[derive(Clone)]
struct Marke<'a> { art: &'a str, von: usize, bis: usize, wert: &'a str, nr: Option<u64>, i: usize }

/// Die gültigen Formate eines Felds. Auch die Darstellung behandelt gespeicherte Werte als
/// unzuverlässig: Ungültige Bereiche fallen weg.
fn marken<'a>(z: &[u16], l: &'a [Value]) -> Vec<Marke<'a>> {
    l.iter().enumerate().filter_map(|(i, x)| {
        let art = x["art"].as_str().filter(|a| ["fett", "kursiv", "unterstrichen", "durchgestrichen", "link", "fussnote"].contains(a))?;
        let (von, bis) = (x["von"].as_u64().filter(|n| grenze(z, *n))?, x["bis"].as_u64().filter(|n| grenze(z, *n))?);
        if von > bis || (von == bis && art != "fussnote") { return None; }
        Some(Marke { art, von: von as usize, bis: bis as usize, wert: x["wert"].as_str().unwrap_or(""), nr: x["nr"].as_u64(), i })
    }).collect()
}

fn leerraum(u: u16) -> bool { char::from_u32(u32::from(u)).is_some_and(char::is_whitespace) }

/// `[s, e)` ohne Leerraum an den Rändern (alle Leerzeichen liegen in der BMP).
fn getrimmt(z: &[u16], mut s: usize, mut e: usize) -> (usize, usize) {
    while s < e && leerraum(z[s]) { s += 1; }
    while e > s && leerraum(z[e - 1]) { e -= 1; }
    (s, e)
}

/// Absätze wie `str::split("\n\n")`, getrimmt, leere fallen weg.
fn absatzbereiche(z: &[u16]) -> Vec<(usize, usize)> {
    let (mut aus, mut start, mut i) = (Vec::new(), 0, 0);
    while i + 1 < z.len() {
        if z[i] == 10 && z[i + 1] == 10 { aus.push((start, i)); i += 2; start = i; } else { i += 1; }
    }
    aus.push((start, z.len()));
    aus.into_iter().map(|(s, e)| getrimmt(z, s, e)).filter(|(s, e)| s < e).collect()
}

/// Verteilt die Marken auf die gezeigten Bereiche. Fußnoten im weggelassenen Leerraum rasten am
/// Ende des vorigen Bereichs ein (vor dem ersten an seinem Anfang), damit keine verloren geht.
fn verteilen<'a>(bereiche: &[(usize, usize)], marken: Vec<Marke<'a>>) -> Vec<Vec<Marke<'a>>> {
    let mut je = vec![Vec::new(); bereiche.len()];
    for mut m in marken {
        let k = bereiche.partition_point(|&(s, _)| s <= m.bis);
        if m.art == "fussnote" {
            let (k, p) = if k == 0 { (0, bereiche[0].0) } else { (k - 1, m.bis.min(bereiche[k - 1].1)) };
            m.von = p; m.bis = p;
            je[k].push(m);
        } else {
            let erster = bereiche.partition_point(|&(_, e)| e <= m.von);
            for b in je.iter_mut().take(k).skip(erster) { b.push(m.clone()); }
        }
    }
    je
}

/// Zeichnet `z[s..e]` in einem Durchlauf über die sortierten Grenzen: Formate kommen an ihrem
/// Anfang in die aktive Menge und gehen an ihrem Ende, Fußnoten stehen an ihrer Endstelle in
/// Nummernfolge. Linear in Text und Formaten (statt je Stück alle Formate zu prüfen).
fn bereich_html(aus: &mut String, z: &[u16], (s, e): (usize, usize), marken: &[Marke], block: &str, feld: &str) {
    const TAGS: [(&str, &str); 4] = [("fett", "strong"), ("kursiv", "em"), ("unterstrichen", "u"), ("durchgestrichen", "s")];
    let mut beginn: Vec<(usize, usize)> = Vec::new();
    let mut ende: Vec<(usize, usize)> = Vec::new();
    let mut noten: Vec<(usize, u64, usize)> = Vec::new();
    let mut grenzen = vec![s, e];
    for (k, m) in marken.iter().enumerate() {
        let (v, b) = (m.von.clamp(s, e), m.bis.clamp(s, e));
        if m.art == "fussnote" {
            if let Some(nr) = m.nr { noten.push((b, nr, k)); grenzen.push(b); }
        } else if v < b {
            beginn.push((v, k)); ende.push((b, k)); grenzen.push(v); grenzen.push(b);
        }
    }
    beginn.sort_unstable(); ende.sort_unstable(); noten.sort_unstable(); grenzen.sort_unstable(); grenzen.dedup();
    let (mut ib, mut ie, mut inote) = (0, 0, 0);
    let mut zaehler = [0usize; 4];
    let mut links: BTreeMap<usize, &str> = BTreeMap::new();
    let mut noten_an = |aus: &mut String, p: usize| {
        while inote < noten.len() && noten[inote].0 <= p {
            if noten[inote].0 == p {
                let m = &marken[noten[inote].2];
                aus.push_str(&format!("<sup class=\"fussnotenhinweis\"><a href=\"#{}\" title=\"{}\">{}</a></sup>", esc(&notiz_id(block, feld, m.i)), esc(m.wert), noten[inote].1));
            }
            inote += 1;
        }
    };
    noten_an(aus, s);
    for p in grenzen.windows(2) {
        let (a, b) = (p[0], p[1]);
        while ie < ende.len() && ende[ie].0 <= a {
            let m = &marken[ende[ie].1];
            if m.art == "link" { links.remove(&m.i); } else if let Some(t) = TAGS.iter().position(|t| t.0 == m.art) { zaehler[t] -= 1; }
            ie += 1;
        }
        while ib < beginn.len() && beginn[ib].0 <= a {
            let m = &marken[beginn[ib].1];
            if m.art == "link" { links.insert(m.i, m.wert); } else if let Some(t) = TAGS.iter().position(|t| t.0 == m.art) { zaehler[t] += 1; }
            ib += 1;
        }
        let mut teil = esc(&String::from_utf16_lossy(&z[a..b])).replace('\n', "<br>\n");
        for (t, (_, tag)) in TAGS.iter().enumerate() {
            if zaehler[t] > 0 { teil = format!("<{tag}>{teil}</{tag}>"); }
        }
        // Wie bisher gilt der erste Link des Felds, falls sich mehrere überdecken.
        if let Some(adresse) = links.values().next().and_then(|w| super::bloecke::link_pruefen(w)).filter(|a| !a.is_empty()) {
            teil = format!("<a href=\"{}\" rel=\"noopener noreferrer\">{teil}</a>", esc(&adresse));
        }
        aus.push_str(&teil);
        noten_an(aus, b);
    }
}

fn feld_marken<'a>(daten: &'a Value, feld: &str, z: &[u16]) -> Vec<Marke<'a>> {
    daten.get("formate").and_then(|f| f.get(feld)).and_then(Value::as_array).map(|l| marken(z, l)).unwrap_or_default()
}
fn block_von(daten: &Value) -> &str { daten.get("__block").and_then(Value::as_str).unwrap_or("text") }

/// Ein Feld als HTML in einer Zeile (Zeilenumbrüche als `<br>`), ohne Leerraum am Rand. Fußnoten
/// zeigen die Nummer aus [`vorbereiten`]; ohne Nummer erscheinen sie nicht.
pub fn html(text: &str, daten: &Value, feld: &str) -> String {
    let z: Vec<u16> = text.encode_utf16().collect();
    let bereich = [getrimmt(&z, 0, z.len())];
    let je = verteilen(&bereich, feld_marken(daten, feld, &z));
    let mut aus = String::new();
    bereich_html(&mut aus, &z, bereich[0], &je[0], block_von(daten), feld);
    aus
}

/// Ein Feld als Absätze: Leerzeilen trennen Absätze (`<p{attr}>`), einfache Zeilenumbrüche bleiben
/// `<br>`, mit oder ohne Formate gleich. Formate über eine Leerzeile hinweg gelten in beiden
/// Absätzen weiter.
pub fn absaetze(text: &str, daten: &Value, feld: &str, attr: &str) -> String {
    let z: Vec<u16> = text.encode_utf16().collect();
    let marken = feld_marken(daten, feld, &z);
    let mut bereiche = absatzbereiche(&z);
    if bereiche.is_empty() {
        if !marken.iter().any(|m| m.art == "fussnote" && m.nr.is_some()) { return String::new(); }
        bereiche.push((0, 0));
    }
    let je = verteilen(&bereiche, marken);
    let mut aus = String::new();
    for (b, m) in bereiche.iter().zip(&je) {
        aus.push_str(&format!("<p{attr}>"));
        bereich_html(&mut aus, &z, *b, m, block_von(daten), feld);
        aus.push_str("</p>\n");
    }
    aus
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formate_pruefen_unicode_und_sichere_links() {
        let mut d = json!({"formate":{"t":[{"von":2,"bis":6,"art":"fett"},{"von":2,"bis":6,"art":"link","wert":"https://example.org/?a=1&b=2"}]}}).as_object().unwrap().clone();
        pruefen("absatz", "😀Test", &mut d).unwrap();
        let h = html("😀Test", &Value::Object(d.clone()), "t");
        assert!(h.contains("<strong>Test</strong>")); assert!(h.contains("a=1&amp;b=2"));
        d["formate"]["t"][0]["von"] = json!(1); assert!(pruefen("absatz", "😀Test", &mut d).is_err());
        let mut d = json!({"formate":{"t":[{"von":0,"bis":1,"art":"link","wert":"javascript:alert(1)"}]}}).as_object().unwrap().clone();
        assert!(pruefen("absatz", "A", &mut d).is_err());
        assert_eq!(html("<script>", &Value::Null, "t"), "&lt;script&gt;");
    }

    #[test]
    fn absaetze_mit_und_ohne_formate_gleich() {
        assert_eq!(absaetze("Eins\n\nZwei", &Value::Null, "t", ""), "<p>Eins</p>\n<p>Zwei</p>\n");
        let d = json!({"formate":{"t":[{"art":"fett","von":0,"bis":4}]}});
        assert_eq!(absaetze("Eins\n\nZwei", &d, "t", ""), "<p><strong>Eins</strong></p>\n<p>Zwei</p>\n");
        // Ein Format über die Leerzeile hinweg gilt in beiden Absätzen.
        let d = json!({"formate":{"t":[{"art":"kursiv","von":2,"bis":8}]}});
        assert_eq!(absaetze("Eins\n\nZwei", &d, "t", " class=\"x\""), "<p class=\"x\">Ei<em>ns</em></p>\n<p class=\"x\"><em>Zw</em>ei</p>\n");
        assert_eq!(absaetze(" \n\n ", &Value::Null, "t", ""), "");
    }

    #[test]
    fn fussnoten_im_leerraum_gehen_nicht_verloren() {
        let mut b = json!([{"id":"b","art":"absatz","text":"Eins \n\n\n\nZwei","daten":{"formate":{"t":[{"art":"fussnote","von":6,"bis":6,"wert":"Mitte"},{"art":"fussnote","von":5,"bis":5,"wert":"Rand"}]}}}]);
        vorbereiten(&mut b);
        let mut d = b[0]["daten"].clone(); d["__block"] = json!("b");
        let h = absaetze(b[0]["text"].as_str().unwrap(), &d, "t", "");
        assert!(h.starts_with("<p>Eins<sup"), "{h}");
        assert!(h.find(">1</a>").unwrap() < h.find(">2</a>").unwrap() && h.find(">2</a>").unwrap() < h.find("Zwei").unwrap(), "{h}");
    }

    #[test]
    fn crlf_wird_mit_formaten_umgerechnet() {
        let mut text = "a\r\nb\r\r\nc".to_string();
        let mut d = json!({"formate":{"t":[{"art":"fett","von":3,"bis":4},{"art":"fussnote","von":8,"bis":8,"wert":"x"}]},"von":"x\r\ny","rechts":"r"}).as_object().unwrap().clone();
        d["formate"]["q"] = json!([{"art":"kursiv","von":3,"bis":4}]);
        zeilenenden(&mut text, Some(&mut d));
        assert_eq!(text, "a\nb\nc");
        assert_eq!(d["formate"]["t"][0], json!({"art":"fett","von":2,"bis":3}));
        assert_eq!(d["formate"]["t"][1]["von"], json!(5));
        assert_eq!(d["von"], json!("x\ny"));
        assert_eq!(d["formate"]["q"][0], json!({"art":"kursiv","von":2,"bis":3}));
        let mut schritte = "eins\r\nzwei".to_string();
        let mut d = json!({"formate":{"s0":[{"art":"fett","von":0,"bis":5}]}}).as_object().unwrap().clone();
        zeilenenden(&mut schritte, Some(&mut d));
        assert_eq!(d["formate"]["s0"][0]["bis"], json!(4));
    }

    /// Die mittlere von drei Spalten (`daten.mitte`, Feld `m`) wie die rechte und die Zitatquelle.
    #[test]
    fn crlf_in_der_mittleren_spalte() {
        let mut text = "links".to_string();
        let mut d = json!({"spalten":3,"mitte":"x\r\ny\r\n\r\nz","rechts":"a\r\nb","formate":{"m":[{"art":"kursiv","von":3,"bis":4},{"art":"fett","von":8,"bis":9}],"r":[{"art":"fett","von":3,"bis":4}]}}).as_object().unwrap().clone();
        zeilenenden(&mut text, Some(&mut d));
        assert_eq!(d["rechts"], json!("a\nb"));
        assert_eq!(d["formate"]["r"][0], json!({"art":"fett","von":2,"bis":3}));
        assert_eq!(d["mitte"], json!("x\ny\n\nz"));
        assert_eq!(d["formate"]["m"], json!([{"art":"kursiv","von":2,"bis":3},{"art":"fett","von":5,"bis":6}]));
        let h = absaetze(d["mitte"].as_str().unwrap(), &Value::Object(d.clone()), "m", "");
        assert_eq!(h.matches("<p").count(), 2, "die Leerzeile trennt Absätze: {h}");
        assert!(h.contains("<em>y</em>") && h.contains("<strong>z</strong>") && !h.contains('\r'), "{h}");
    }

    /// Text der Blöcke geht durch dieselbe Maskierung wie der Rest der Website: Steuerzeichen,
    /// die XML verbietet (der Feed trägt die Texte auch), kommen nicht hinaus.
    #[test]
    fn steuerzeichen_kommen_nicht_ins_html() {
        let d = json!({"formate":{"t":[{"art":"link","von":0,"bis":1,"wert":"/a\u{1}b"},{"art":"fussnote","von":4,"bis":4,"wert":"Notiz\u{b}hier"}]},"__block":"b"});
        let h = absaetze("a\u{1}b <c>\u{ffff}", &d, "t", "");
        assert!(!h.chars().any(|c| matches!(c, '\u{1}' | '\u{b}' | '\u{ffff}')), "{h:?}");
        assert!(h.contains("&lt;c&gt;"), "{h}");
    }
}
