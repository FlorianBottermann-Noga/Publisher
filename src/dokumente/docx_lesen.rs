//! Ein Word-Dokument (.docx) als Blöcke eines Texts lesen.
//!
//! Übernommen wird, was die Schreibwerkstatt kennt: Titel, Überschriften (Ebene 1–4), Absätze
//! mit Ausrichtung, fett, kursiv, unterstrichen, durchgestrichen, Links, Fußnoten und Endnoten,
//! Listen (nummeriert oder nicht; jeder Punkt wird ein Block, wie die Schreibwerkstatt Listen
//! führt), Zitate, Tabellen, Seitenumbrüche und Bilder (PNG, JPEG, GIF, WebP). Was Publisher
//! selbst schreibt (`docx`), kommt als das zurück, was es war: Kasten, Trennlinie, Spalten und
//! „Bild und Text“ erkennt der Leser an ihren Formatvorlagen. Was es so nicht gibt (Kopf- und
//! Fußzeilen, Kommentare, Formen, Diagramme, Farben, Schriftarten), fällt weg; der Text darin
//! bleibt, wo er im Fluss steht.

use super::zip::Archiv;
use crate::fehler::{Ergebnis, Fehler};
use crate::inhalte::eingabe::text_bereinigen;
use crate::inhalte::texte::{Block, MAX_BLOCKTEXT, MAX_BLOECKE, MAX_BLOECKE_BYTES};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// Schlüssel in den Daten eines Bildblocks: die Nummer des Bilds in [`Gelesen::bilder`], bis es in
/// der Bibliothek liegt (`dokumente::text_aus_dokument`).
pub const BILD: &str = "_bild";

/// Höchstens so viele Formate hat ein Block (wie `inline::pruefen`).
const MAX_FORMATE: usize = 1000;
/// Höchstens so viele Zeilen und Spalten hat eine Tabelle, die gelesen wird.
const MAX_ZEILEN: usize = 2000;
const MAX_SPALTEN: usize = 64;
/// Ab so vielen Zeichen beginnt ein Zitat einen neuen Block.
const SAMMEL_GRENZE: usize = MAX_BLOCKTEXT * 4 / 5;

/// Ein gelesenes Dokument.
#[derive(Debug, Default)]
pub struct Gelesen {
    /// Der Text der ersten Zeile im Stil „Titel“ oder der Titel aus den Eigenschaften.
    pub titel: Option<String>,
    pub bloecke: Vec<Block>,
    /// Die Bilder (Name, Inhalt), auf die Blöcke mit [`BILD`] zeigen.
    pub bilder: Vec<(String, Vec<u8>)>,
    /// Was nicht mitkam, als `{code, …}` für die Oberfläche (sie sagt es in ihrer Sprache):
    /// `tabelle_zu_gross`, `grafiken {anzahl}`, `kopf_fuss` (Kopf- oder Fußzeilen mit eigenem Text;
    /// eine bloße Seitenzahl ist keiner); dazu beim Anlegen `kein_bild {name}` und
    /// `bild_fehler {name, text}` (dokumente.rs).
    pub hinweise: Vec<Value>,
}

const MARKEN: [&str; 4] = ["fett", "kursiv", "unterstrichen", "durchgestrichen"];

fn lokal(name: &str) -> &[u8] {
    let name = name.as_bytes();
    match name.iter().rposition(|&c| c == b':') { Some(i) => &name[i + 1..], None => name }
}

/// Der Wert eines Attributs nach seinem Namen ohne Präfix (`val`, `id`, `embed`).
fn attr(e: &BytesStart, name: &str) -> Option<String> {
    e.attributes().with_checks(false).flatten().find(|a| lokal(a.key.as_ref()) == name.as_bytes()).and_then(|a| a.normalized_value(XmlVersion::Implicit1_0).ok().map(|v| v.into_owned()))
}

/// Ein Schalter wie `<w:b/>` oder `<w:b w:val="0"/>`.
fn an(e: &BytesStart) -> bool {
    !matches!(attr(e, "val").as_deref(), Some("0" | "false" | "off" | "none"))
}

fn kaputt() -> Fehler { Fehler::ungueltig("Das ist kein lesbares Word-Dokument (.docx).") }

/// Liest die Ereignisse eines XML-Teils; `f` bekommt jedes Ereignis, bis zum Ende.
fn ereignisse(xml: &str, mut f: impl FnMut(Event)) -> Ergebnis<()> {
    let mut r = Reader::from_str(xml);
    loop {
        match r.read_event().map_err(|_| kaputt())? {
            Event::Eof => return Ok(()),
            e => f(e),
        }
    }
}

/// Text einer Referenz wie `&amp;` oder `&#x2013;`.
fn referenz(r: &quick_xml::events::BytesRef) -> Option<char> {
    if let Ok(Some(c)) = r.resolve_char_ref() { return Some(c); }
    match &**r { "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''), _ => None }
}

/// Ein Absatz, während er gelesen wird: Text, Formate in UTF-16-Stellen, Eigenschaften.
#[derive(Default, Clone, Debug)]
struct Absatz {
    text: String,
    laenge: usize,
    formate: Vec<Value>,
    offen: [Option<usize>; 4],
    stil: Option<String>,
    num: Option<String>,
    jc: Option<String>,
    umbruch_davor: bool,
    bilder: Vec<(String, String)>,
}

impl Absatz {
    fn mit_eigenschaften(&self) -> Absatz {
        Absatz { stil: self.stil.clone(), num: self.num.clone(), jc: self.jc.clone(), ..Default::default() }
    }

    fn marken(&mut self, m: [bool; 4]) {
        for (k, &an) in m.iter().enumerate() {
            match (an, self.offen[k]) {
                (true, None) => self.offen[k] = Some(self.laenge),
                (false, Some(v)) => {
                    if v < self.laenge { self.formate.push(json!({ "art": MARKEN[k], "von": v, "bis": self.laenge })); }
                    self.offen[k] = None;
                }
                _ => {}
            }
        }
    }

    fn anhaengen(&mut self, s: &str, m: [bool; 4]) {
        let s = text_bereinigen(s).replace('\r', "");
        if s.is_empty() { return; }
        self.marken(m);
        self.laenge += s.encode_utf16().count();
        self.text.push_str(&s);
    }

    fn zeile(&mut self) {
        self.text.push('\n');
        self.laenge += 1;
    }

    fn ende(&mut self) { self.marken([false; 4]); }

    fn leer(&self) -> bool { self.text.trim().is_empty() && !self.formate.iter().any(|f| f["art"] == "fussnote") }

    /// Hängt `b` an, getrennt durch `trenner` (wenn schon Text da ist).
    fn anfuegen(&mut self, b: Absatz, trenner: &str) {
        if !self.text.is_empty() {
            self.text.push_str(trenner);
            self.laenge += trenner.encode_utf16().count();
        }
        let versatz = self.laenge;
        self.text.push_str(&b.text);
        self.laenge += b.laenge;
        for mut f in b.formate {
            for k in ["von", "bis"] { f[k] = json!(f[k].as_u64().unwrap_or(0) as usize + versatz); }
            self.formate.push(f);
        }
    }

    /// Text und Formate, höchstens [`MAX_BLOCKTEXT`] Zeichen und [`MAX_FORMATE`] Formate.
    fn begrenzt(mut self) -> (String, Vec<Value>) {
        if self.text.chars().count() > MAX_BLOCKTEXT {
            self.text = self.text.chars().take(MAX_BLOCKTEXT).collect();
            let n = self.text.encode_utf16().count() as u64;
            self.formate.retain_mut(|f| {
                let von = f["von"].as_u64().unwrap_or(0);
                if von > n || (von == n && f["art"] != "fussnote") { return false; }
                if f["bis"].as_u64().unwrap_or(0) > n { f["bis"] = json!(n); }
                true
            });
        }
        self.formate.truncate(MAX_FORMATE);
        (self.text, self.formate)
    }
}

/// Was eine Formatvorlage aus einem Absatz macht.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stilart {
    Titel,
    Ueberschrift(u8),
    Zitat,
    /// Die Quelle unter einem Zitat, der Kasten und die Trennlinie: Vorlagen, die Publisher selbst
    /// schreibt (`docx::satz`).
    Zitatquelle,
    Infokasten,
    Trennlinie,
    Beschriftung,
    Absatz,
}

/// Was eine Tabellenvorlage aus einer Tabelle macht: die beiden, die Publisher selbst schreibt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tabellenart {
    Spalten,
    BildText,
}

/// Die Absatzvorlagen (Kennung → Art) und die Tabellenvorlagen von Publisher.
fn stile(xml: &str) -> Ergebnis<(HashMap<String, Stilart>, HashMap<String, Tabellenart>)> {
    // Kennung → (Name, Basis, Gliederungsebene).
    let mut roh: HashMap<String, (String, Option<String>, Option<u8>)> = HashMap::new();
    let mut tabellen: HashMap<String, Tabellenart> = HashMap::new();
    let mut aktuell: Option<String> = None;
    let mut tabelle: Option<String> = None;
    ereignisse(xml, |e| match e {
        Event::Start(s) | Event::Empty(s) => match lokal(s.name().as_ref()) {
            b"style" => {
                let typ = attr(&s, "type");
                aktuell = (typ.as_deref() == Some("paragraph")).then(|| attr(&s, "styleId")).flatten();
                tabelle = (typ.as_deref() == Some("table")).then(|| attr(&s, "styleId")).flatten();
                if let Some(id) = &aktuell { roh.entry(id.clone()).or_default(); }
            }
            b"name" if tabelle.is_some() => {
                let art = match attr(&s, "val").unwrap_or_default().to_lowercase().as_str() { "spalten" => Some(Tabellenart::Spalten), "bild und text" => Some(Tabellenart::BildText), _ => None };
                if let (Some(id), Some(art)) = (tabelle.clone(), art) { tabellen.insert(id, art); }
            }
            b"name" | b"basedOn" | b"outlineLvl" => {
                let Some(eintrag) = aktuell.as_ref().and_then(|id| roh.get_mut(id)) else { return };
                let v = attr(&s, "val").unwrap_or_default();
                match lokal(s.name().as_ref()) {
                    b"name" => eintrag.0 = v.to_lowercase(),
                    b"basedOn" => eintrag.1 = Some(v),
                    _ => eintrag.2 = v.parse().ok(),
                }
            }
            _ => {}
        },
        Event::End(s) if lokal(s.name().as_ref()) == b"style" => { aktuell = None; tabelle = None; }
        _ => {}
    })?;
    let art = |id: &str| -> Stilart {
        let mut id = id.to_string();
        for _ in 0..12 {
            let Some((name, basis, ebene)) = roh.get(&id) else { break };
            let name = name.as_str();
            if name == "title" { return Stilart::Titel; }
            if let Some(n) = name.strip_prefix("heading ").and_then(|n| n.trim().parse::<u8>().ok()) { return Stilart::Ueberschrift(n.clamp(1, 4)); }
            if matches!(name, "quote" | "intense quote" | "block text") { return Stilart::Zitat; }
            if name == "caption" { return Stilart::Beschriftung; }
            match name { "zitatquelle" => return Stilart::Zitatquelle, "infokasten" => return Stilart::Infokasten, "trennlinie" => return Stilart::Trennlinie, _ => {} }
            if let Some(e) = ebene.filter(|e| *e < 9) { return Stilart::Ueberschrift((e + 1).min(4)); }
            match basis { Some(b) => id = b.clone(), None => break }
        }
        Stilart::Absatz
    };
    Ok((roh.keys().map(|id| (id.clone(), art(id))).collect(), tabellen))
}

/// Die Nummerierungen (`numId`): nummeriert (sonst Aufzählung), nach der ersten Ebene.
fn nummern(xml: &str) -> Ergebnis<HashMap<String, bool>> {
    let mut abstrakt: HashMap<String, bool> = HashMap::new();
    let mut zuordnung: HashMap<String, String> = HashMap::new();
    let (mut a, mut ebene, mut num): (Option<String>, Option<String>, Option<String>) = (None, None, None);
    ereignisse(xml, |e| match e {
        Event::Start(s) | Event::Empty(s) => match lokal(s.name().as_ref()) {
            b"abstractNum" => a = attr(&s, "abstractNumId"),
            b"lvl" => ebene = attr(&s, "ilvl"),
            b"numFmt" if ebene.as_deref() == Some("0") => {
                if let Some(a) = &a { abstrakt.insert(a.clone(), !matches!(attr(&s, "val").as_deref(), Some("bullet" | "none") | None)); }
            }
            b"num" => num = attr(&s, "numId"),
            b"abstractNumId" => {
                if let (Some(n), Some(v)) = (&num, attr(&s, "val")) { zuordnung.insert(n.clone(), v); }
            }
            _ => {}
        },
        Event::End(s) => match lokal(s.name().as_ref()) {
            b"abstractNum" => a = None,
            b"lvl" => ebene = None,
            b"num" => num = None,
            _ => {}
        },
        _ => {}
    })?;
    Ok(zuordnung.into_iter().map(|(n, a)| { let nummeriert = abstrakt.get(&a).copied().unwrap_or(false); (n, nummeriert) }).collect())
}

/// Fuß- oder Endnoten: Kennung → Text.
fn noten(xml: &str) -> Ergebnis<HashMap<String, String>> {
    let mut aus = HashMap::new();
    let (mut id, mut text, mut im_t) = (None::<String>, String::new(), false);
    ereignisse(xml, |e| match e {
        Event::Start(s) => match lokal(s.name().as_ref()) {
            b"footnote" | b"endnote" => { id = attr(&s, "id"); text.clear(); }
            b"t" => im_t = true,
            _ => {}
        },
        Event::Empty(s) if matches!(lokal(s.name().as_ref()), b"tab" | b"br") => text.push(' '),
        Event::Text(t) if im_t => text.push_str(&t.xml10_content()),
        Event::GeneralRef(r) if im_t => { if let Some(c) = referenz(&r) { text.push(c); } }
        Event::End(s) => match lokal(s.name().as_ref()) {
            b"t" => im_t = false,
            b"p" => text.push(' '),
            b"footnote" | b"endnote" => {
                if let Some(id) = id.take() {
                    let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    let t: String = text_bereinigen(&t).chars().take(2000).collect();
                    if !t.is_empty() { aus.insert(id, t); }
                }
            }
            _ => {}
        },
        _ => {}
    })?;
    Ok(aus)
}

/// Beziehungen: Kennung → (Typ, Ziel, extern).
fn beziehungen(xml: &str) -> Ergebnis<HashMap<String, (String, String, bool)>> {
    let mut aus = HashMap::new();
    ereignisse(xml, |e| {
        if let Event::Start(s) | Event::Empty(s) = e {
            if lokal(s.name().as_ref()) == b"Relationship" {
                if let (Some(id), Some(typ), Some(ziel)) = (attr(&s, "Id"), attr(&s, "Type"), attr(&s, "Target")) {
                    let typ = typ.rsplit('/').next().unwrap_or("").to_string();
                    aus.insert(id, (typ, ziel, attr(&s, "TargetMode").as_deref() == Some("External")));
                }
            }
        }
    })?;
    Ok(aus)
}

/// Ein Pfad im Archiv, relativ zum Ordner `basis` (mit `/` am Ende).
fn pfad(basis: &str, ziel: &str) -> String {
    let voll = if let Some(z) = ziel.strip_prefix('/') { z.to_string() } else { format!("{basis}{ziel}") };
    let mut teile: Vec<&str> = Vec::new();
    for t in voll.split('/') {
        match t { ".." => { teile.pop(); } "." | "" => {} t => teile.push(t) }
    }
    teile.join("/")
}

/// Eine Tabelle, während sie gelesen wird.
#[derive(Default)]
struct Tabelle {
    zeilen: Vec<Vec<Absatz>>,
    tiefe: usize,
    spanne: usize,
    /// Der erste Absatz der ersten Zelle beginnt eine neue Seite: Die Tabelle steht nach einem
    /// Seitenumbruch (so schreibt ihn Publisher, eine Tabelle selbst kann ihn nicht tragen).
    umbruch_davor: bool,
    /// Ihre Tabellenvorlage, wenn es eine von Publisher ist.
    art: Option<Tabellenart>,
    /// Die Spalte der ersten Zeile, in der das erste Bild steht.
    bild_spalte: Option<usize>,
}

/// Ein Zitat aus mehreren Absätzen, die zu einem Block werden.
struct Sammel {
    a: Absatz,
    /// Die Ausrichtung des ersten Absatzes.
    jc: Option<String>,
    /// Die Quelle des Zitats (ein Absatz danach: in der Vorlage „Zitatquelle“ oder, aus älteren
    /// Fassungen von Publisher, rechtsbündig mit „– “ davor).
    von: Option<String>,
}

/// Trägt die Ausrichtung eines Absatzes (`w:jc`) in die Daten eines Blocks ein, wenn sie nicht die
/// gewöhnliche ist.
fn ausrichtung(d: &mut Map<String, Value>, jc: Option<&str>) {
    match jc {
        Some("center") => { d.insert("ausrichtung".into(), json!("zentriert")); }
        Some("both" | "distribute") => { d.insert("ausrichtung".into(), json!("blocksatz")); }
        Some("right" | "end") => { d.insert("ausrichtung".into(), json!("rechts")); }
        _ => {}
    }
}

struct Leser<'a> {
    archiv: &'a Archiv,
    basis: String,
    stile: HashMap<String, Stilart>,
    tabellenstile: HashMap<String, Tabellenart>,
    nummern: HashMap<String, bool>,
    rels: HashMap<String, (String, String, bool)>,
    fussnoten: HashMap<String, String>,
    endnoten: HashMap<String, String>,
    aus: Gelesen,
    sammel: Option<Sammel>,
    bild_nr: HashMap<String, usize>,
    nicht_uebernommen: usize,
    /// Wie viele Bytes Text die Blöcke bisher haben (Abbruch über [`MAX_BLOECKE_BYTES`]).
    text_bytes: usize,
    zaehler: usize,
}

impl Leser<'_> {
    fn id(&mut self) -> String {
        self.zaehler += 1;
        format!("w{}", self.zaehler)
    }

    fn block(&mut self, art: &str, a: Absatz, mut daten: Map<String, Value>) {
        let (text, formate) = a.begrenzt();
        if !formate.is_empty() { daten.insert("formate".into(), json!({ "t": formate })); }
        let id = self.id();
        self.text_bytes += text.len();
        self.aus.bloecke.push(Block { id, art: art.into(), text, daten: (!daten.is_empty()).then_some(Value::Object(daten)) });
    }

    fn abschliessen(&mut self) {
        if let Some(s) = self.sammel.take() {
            let mut d = Map::new();
            if let Some(v) = s.von { d.insert("von".into(), json!(v)); }
            ausrichtung(&mut d, s.jc.as_deref());
            self.block("zitat", s.a, d);
        }
    }

    fn umbruch(&mut self) {
        self.abschliessen();
        let id = self.id();
        self.aus.bloecke.push(Block { id, art: "umbruch".into(), text: String::new(), daten: None });
    }

    /// Die Nummer des Bilds `rid` in [`Gelesen::bilder`] (einmal je Bild).
    fn bild(&mut self, rid: &str) -> Option<usize> {
        let (typ, ziel, extern_) = self.rels.get(rid)?.clone();
        if typ != "image" || extern_ { return None; }
        // Gemerkt nach der Datei, nicht nach der Beziehung: Viele Beziehungen auf dasselbe Bild
        // kopieren es nur einmal.
        let datei = pfad(&self.basis, &ziel);
        if let Some(n) = self.bild_nr.get(&datei) { return Some(*n); }
        let name = ziel.rsplit('/').next().unwrap_or("").to_string();
        let endung = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        if !matches!(endung.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp") {
            self.nicht_uebernommen += 1;
            return None;
        }
        let bytes = self.archiv.dateien.get(&datei)?.clone();
        self.aus.bilder.push((name, bytes));
        let n = self.aus.bilder.len() - 1;
        self.bild_nr.insert(datei, n);
        Some(n)
    }

    fn bilder(&mut self, bilder: Vec<(String, String)>) {
        for (rid, alt) in bilder {
            let Some(n) = self.bild(&rid) else { continue };
            self.abschliessen();
            let mut d = Map::new();
            d.insert(BILD.into(), json!(n));
            let alt: String = alt.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect();
            if !alt.is_empty() { d.insert("alt".into(), json!(alt)); }
            let id = self.id();
            self.aus.bloecke.push(Block { id, art: "abbildung".into(), text: String::new(), daten: Some(Value::Object(d)) });
        }
    }

    /// Ein fertiger Absatz außerhalb einer Tabelle.
    fn absatz(&mut self, mut p: Absatz) {
        if p.umbruch_davor { self.umbruch(); }
        let bilder = std::mem::take(&mut p.bilder);
        let art = p.stil.as_ref().and_then(|s| self.stile.get(s)).copied().unwrap_or(Stilart::Absatz);
        let liste = p.num.as_ref().filter(|n| n.as_str() != "0").map(|n| self.nummern.get(n).copied().unwrap_or(false));
        // Eine Bildunterschrift unter einem Bild ohne Text wird dessen Text.
        let unterschrift = art == Stilart::Beschriftung && self.sammel.is_none() && bilder.is_empty()
            && self.aus.bloecke.last().is_some_and(|b| b.art == "abbildung" && b.text.is_empty());
        let offenes_zitat = self.sammel.as_ref().is_some_and(|s| s.von.is_none());
        if art == Stilart::Trennlinie && p.leer() {
            self.abschliessen();
            let id = self.id();
            self.aus.bloecke.push(Block { id, art: "trennlinie".into(), text: String::new(), daten: None });
        } else if p.leer() {
        } else if unterschrift {
            let (text, formate) = p.begrenzt();
            if let Some(Some(Value::Object(d))) = self.aus.bloecke.last_mut().map(|b| { b.text = text; b.daten.as_mut() }) {
                if !formate.is_empty() { d.insert("formate".into(), json!({ "t": formate })); }
            }
        } else if let Some(nummeriert) = liste {
            // Jeder Punkt ein Block: So führt die Schreibwerkstatt Listen. Aufeinanderfolgende
            // nummerierte Blöcke zählen dort von selbst weiter.
            self.abschliessen();
            let mut d = Map::new();
            if nummeriert { d.insert("nummeriert".into(), json!(true)); }
            ausrichtung(&mut d, p.jc.as_deref());
            self.block("liste", p, d);
        } else if offenes_zitat && (art == Stilart::Zitatquelle || (art == Stilart::Zitat && p.jc.as_deref() == Some("right") && p.text.starts_with("– "))) {
            let text = p.text.strip_prefix("– ").filter(|_| art == Stilart::Zitat).unwrap_or(&p.text);
            let von: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect();
            if let Some(s) = self.sammel.as_mut() { s.von = Some(von); }
        } else if art == Stilart::Zitat {
            self.sammeln(p);
        } else {
            self.abschliessen();
            let mut d = Map::new();
            match art {
                Stilart::Titel if self.aus.titel.is_none() && self.aus.bloecke.is_empty() => {
                    let t = p.text.split_whitespace().collect::<Vec<_>>().join(" ");
                    self.aus.titel = Some(t);
                    self.bilder(bilder);
                    return;
                }
                Stilart::Titel | Stilart::Ueberschrift(_) => {
                    d.insert("ebene".into(), json!(if let Stilart::Ueberschrift(n) = art { n } else { 1 }));
                    ausrichtung(&mut d, p.jc.as_deref());
                    self.block("ueberschrift", p, d);
                }
                _ => {
                    ausrichtung(&mut d, p.jc.as_deref());
                    self.block(if art == Stilart::Infokasten { "infokasten" } else { "absatz" }, p, d);
                }
            }
        }
        self.bilder(bilder);
    }

    /// Ein Absatz eines Zitats: Er gehört zum offenen Zitat, solange es keine Quelle hat und nicht
    /// zu lang wird.
    fn sammeln(&mut self, p: Absatz) {
        let passt = self.sammel.as_ref().is_some_and(|s| s.von.is_none() && s.a.text.chars().count() + p.text.chars().count() < SAMMEL_GRENZE);
        if !passt {
            self.abschliessen();
            self.sammel = Some(Sammel { a: Absatz::default(), jc: p.jc.clone(), von: None });
        }
        if let Some(s) = self.sammel.as_mut() { s.a.anfuegen(p, "\n"); }
    }

    fn tabelle(&mut self, t: Tabelle, bilder: Vec<(String, String)>) {
        if t.umbruch_davor { self.umbruch(); }
        let spalten = t.zeilen.iter().map(Vec::len).max().unwrap_or(0);
        if spalten == 0 || t.zeilen.iter().flatten().all(Absatz::leer) {
            self.bilder(bilder);
            return;
        }
        self.abschliessen();
        // Spalten und „Bild und Text“, wie Publisher sie schreibt: eine Zeile in ihrer Vorlage.
        if t.zeilen.len() == 1 {
            match (t.art, spalten, t.bild_spalte) {
                (Some(Tabellenart::Spalten), 2 | 3, _) => {
                    let mut zellen = t.zeilen.into_iter().flatten();
                    let links = zellen.next().unwrap_or_default();
                    let jc = links.jc.clone();
                    let mut d = Map::new();
                    let mut formate = Map::new();
                    if spalten == 3 { d.insert("spalten".into(), json!(3)); }
                    let namen: &[(&str, &str)] = if spalten == 3 { &[("mitte", "m"), ("rechts", "r")] } else { &[("rechts", "r")] };
                    for ((name, feld), zelle) in namen.iter().zip(zellen) {
                        let (text, f) = zelle.begrenzt();
                        self.text_bytes += text.len();
                        d.insert((*name).into(), json!(text));
                        if !f.is_empty() { formate.insert((*feld).into(), Value::Array(f)); }
                    }
                    let (text, f) = links.begrenzt();
                    if !f.is_empty() { formate.insert("t".into(), Value::Array(f)); }
                    if !formate.is_empty() { d.insert("formate".into(), Value::Object(formate)); }
                    ausrichtung(&mut d, jc.as_deref());
                    let id = self.id();
                    self.text_bytes += text.len();
                    self.aus.bloecke.push(Block { id, art: "spalten".into(), text, daten: Some(Value::Object(d)) });
                    self.bilder(bilder);
                    return;
                }
                (Some(Tabellenart::BildText), 2, Some(spalte)) if bilder.len() == 1 => {
                    if let Some(n) = bilder.first().and_then(|(rid, _)| self.bild(rid)) {
                        let text = t.zeilen.into_iter().flatten().nth(1 - spalte.min(1)).unwrap_or_default();
                        let mut d = Map::new();
                        d.insert(BILD.into(), json!(n));
                        let alt: String = bilder[0].1.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect();
                        if !alt.is_empty() { d.insert("alt".into(), json!(alt)); }
                        if spalte == 1 { d.insert("bildseite".into(), json!("rechts")); }
                        ausrichtung(&mut d, text.jc.as_deref());
                        self.block("bild_text", text, d);
                        return;
                    }
                }
                _ => {}
            }
        }
        // Eine Tabelle mit nur einer Zelle ist meist ein Kasten.
        if spalten == 1 && t.zeilen.len() == 1 {
            let a = t.zeilen.into_iter().flatten().next().unwrap_or_default();
            self.block("infokasten", a, Map::new());
            self.bilder(bilder);
            return;
        }
        let mut text = String::new();
        let mut formate = Map::new();
        let mut gesamt = 0;
        for (r, zeile) in t.zeilen.into_iter().enumerate() {
            // Zu lang wird sie ohnehin nicht übernommen; nicht erst alles zusammensetzen.
            if text.len() > MAX_BLOCKTEXT * 4 { break; }
            if r > 0 { text.push('\n'); }
            for c in 0..spalten {
                if c > 0 { text.push('\t'); }
                let Some(mut zelle) = zeile.get(c).cloned() else { continue };
                // Tabulator und Umbruch trennen Zellen und Zeilen; im Zelltext gleich lang ein Leerzeichen.
                zelle.text = zelle.text.replace(['\t', '\n'], " ");
                text.push_str(&zelle.text);
                let mut l = zelle.formate;
                l.truncate(MAX_FORMATE.saturating_sub(gesamt));
                gesamt += l.len();
                if !l.is_empty() { formate.insert(format!("c{r}_{c}"), Value::Array(l)); }
            }
        }
        if text.chars().count() > MAX_BLOCKTEXT {
            self.aus.hinweise.push(json!({ "code": "tabelle_zu_gross" }));
            self.bilder(bilder);
            return;
        }
        let mut d = Map::new();
        if !formate.is_empty() { d.insert("formate".into(), Value::Object(formate)); }
        let id = self.id();
        self.text_bytes += text.len();
        self.aus.bloecke.push(Block { id, art: "tabelle".into(), text, daten: (!d.is_empty()).then_some(Value::Object(d)) });
        self.bilder(bilder);
    }

    fn dokument(&mut self, xml: &str) -> Ergebnis<()> {
        let mut absatz: Option<Absatz> = None;
        let mut p_tiefe = 0usize;
        let mut tabelle: Option<Tabelle> = None;
        let mut tabellen_bilder: Vec<(String, String)> = Vec::new();
        let mut im_ppr = false;
        let mut im_lauf = false;
        let mut im_rpr = false;
        let mut im_t = false;
        let mut im_tcpr = false;
        let mut marken = [false; 4];
        let mut ueberspringen = 0usize;
        let mut link: Option<(usize, String)> = None;
        let mut alt = String::new();

        let mut r = Reader::from_str(xml);
        loop {
            if self.aus.bloecke.len() > MAX_BLOECKE || self.text_bytes > MAX_BLOECKE_BYTES {
                return Err(Fehler::zu_gross(format!("Das Dokument ist zu lang für einen Text (höchstens {MAX_BLOECKE} Absätze).")));
            }
            let e = r.read_event().map_err(|_| kaputt())?;
            if ueberspringen > 0 {
                match e {
                    Event::Start(_) => ueberspringen += 1,
                    Event::End(_) => ueberspringen -= 1,
                    Event::Eof => break,
                    _ => {}
                }
                continue;
            }
            match e {
                Event::Eof => break,
                Event::Start(s) => {
                    let name = lokal(s.name().as_ref()).to_vec();
                    match name.as_slice() {
                        b"del" | b"instrText" | b"delText" | b"Fallback" | b"commentRangeStart" | b"moveFrom" => ueberspringen = 1,
                        b"tbl" => match tabelle.as_mut() { Some(t) => t.tiefe += 1, None => tabelle = Some(Tabelle { tiefe: 1, ..Default::default() }) },
                        b"tr" => if let Some(t) = tabelle.as_mut().filter(|t| t.tiefe == 1) {
                            if t.zeilen.len() >= MAX_ZEILEN { return Err(Fehler::zu_gross("Eine Tabelle des Dokuments ist zu groß.")); }
                            t.zeilen.push(Vec::new())
                        },
                        b"tc" => if let Some(t) = tabelle.as_mut().filter(|t| t.tiefe == 1) {
                            t.spanne = 1;
                            if let Some(z) = t.zeilen.last_mut().filter(|z| z.len() < MAX_SPALTEN) { z.push(Absatz::default()) }
                        },
                        b"tcPr" => im_tcpr = true,
                        b"p" => {
                            p_tiefe += 1;
                            match absatz.as_mut() {
                                Some(a) if !a.text.is_empty() => a.zeile(),
                                Some(_) => {}
                                None => absatz = Some(Absatz::default()),
                            }
                        }
                        b"pPr" => im_ppr = true,
                        b"r" => { im_lauf = true; marken = [false; 4]; }
                        b"rPr" if im_lauf => im_rpr = true,
                        b"t" if im_lauf => im_t = true,
                        b"hyperlink" => {
                            let ziel = attr(&s, "id").and_then(|id| self.rels.get(&id).cloned()).filter(|(_, _, e)| *e).map(|(_, z, _)| z);
                            let ziel = ziel.and_then(|z| crate::inhalte::bloecke::link_pruefen(&z)).filter(|z| !z.is_empty());
                            link = ziel.map(|z| (absatz.as_ref().map_or(0, |a| a.laenge), z));
                        }
                        b"docPr" => alt = attr(&s, "descr").unwrap_or_default(),
                        _ => {}
                    }
                }
                Event::Empty(s) => {
                    let name = lokal(s.name().as_ref()).to_vec();
                    let a = absatz.as_mut();
                    match (name.as_slice(), a) {
                        (b"pStyle", Some(a)) if im_ppr => a.stil = attr(&s, "val"),
                        (b"numId", Some(a)) if im_ppr => a.num = attr(&s, "val"),
                        (b"jc", Some(a)) if im_ppr => a.jc = attr(&s, "val"),
                        (b"pageBreakBefore", Some(a)) if im_ppr && tabelle.is_none() => a.umbruch_davor = an(&s),
                        // In der ersten Zelle, vor jedem Text: Die Tabelle beginnt die neue Seite.
                        (b"pageBreakBefore", Some(_)) if im_ppr && an(&s) => {
                            if let Some(t) = tabelle.as_mut().filter(|t| t.tiefe == 1 && t.zeilen.len() == 1 && t.zeilen[0].len() == 1 && t.zeilen[0][0].leer()) { t.umbruch_davor = true; }
                        }
                        (b"b", _) if im_rpr => marken[0] = an(&s),
                        (b"i", _) if im_rpr => marken[1] = an(&s),
                        (b"u", _) if im_rpr => marken[2] = an(&s),
                        (b"strike" | b"dstrike", _) if im_rpr => marken[3] = an(&s),
                        (b"tblStyle", _) => {
                            if let Some(t) = tabelle.as_mut().filter(|t| t.tiefe == 1 && t.zeilen.is_empty()) { t.art = attr(&s, "val").and_then(|v| self.tabellenstile.get(&v).copied()); }
                        }
                        (b"gridSpan", _) if im_tcpr => {
                            if let Some(t) = tabelle.as_mut().filter(|t| t.tiefe == 1) { t.spanne = attr(&s, "val").and_then(|v| v.parse().ok()).unwrap_or(1).clamp(1, 60); }
                        }
                        (b"tab", Some(a)) if im_lauf && !im_rpr => a.anhaengen(" ", marken),
                        (b"noBreakHyphen", Some(a)) if im_lauf => a.anhaengen("-", marken),
                        // Ein Umbruch in einem Lauf ohne Format beendet, was davor fett oder kursiv war.
                        (b"cr", Some(a)) if im_lauf => { a.marken(marken); a.zeile(); }
                        (b"br", Some(a)) if im_lauf => {
                            if attr(&s, "type").as_deref() == Some("page") && tabelle.is_none() && p_tiefe == 1 {
                                // Der Absatz endet hier; nach dem Umbruch geht er mit denselben Eigenschaften weiter.
                                if let Some((von, ziel)) = link.as_ref() { if *von < a.laenge { a.formate.push(json!({ "art": "link", "von": von, "bis": a.laenge, "wert": ziel })); } }
                                a.ende();
                                let rest = a.mit_eigenschaften();
                                let fertig = std::mem::replace(a, rest);
                                self.absatz(fertig);
                                self.umbruch();
                                if let Some(l) = link.as_mut() { l.0 = 0; }
                            } else {
                                a.marken(marken);
                                a.zeile();
                            }
                        }
                        (b"footnoteReference" | b"endnoteReference", Some(a)) => {
                            let quelle = if name.as_slice() == b"footnoteReference" { &self.fussnoten } else { &self.endnoten };
                            if let Some(t) = attr(&s, "id").and_then(|id| quelle.get(&id)).filter(|_| a.formate.len() < MAX_FORMATE) {
                                a.marken(marken);
                                a.formate.push(json!({ "art": "fussnote", "von": a.laenge, "bis": a.laenge, "wert": t }));
                            }
                        }
                        (b"blip" | b"imagedata", Some(a)) => {
                            if let Some(rid) = attr(&s, "embed").or_else(|| attr(&s, "id")) {
                                let alt = std::mem::take(&mut alt);
                                match tabelle.as_mut() {
                                    Some(t) => {
                                        if t.tiefe == 1 && t.zeilen.len() == 1 && t.bild_spalte.is_none() { t.bild_spalte = t.zeilen[0].len().checked_sub(1); }
                                        tabellen_bilder.push((rid, alt));
                                    }
                                    None => a.bilder.push((rid, alt)),
                                }
                            }
                        }
                        (b"docPr", _) => alt = attr(&s, "descr").unwrap_or_default(),
                        _ => {}
                    }
                }
                Event::Text(t) if im_t => {
                    if let Some(a) = absatz.as_mut() { a.anhaengen(&t.xml10_content(), marken) }
                }
                Event::GeneralRef(g) if im_t => {
                    if let (Some(a), Some(c)) = (absatz.as_mut(), referenz(&g)) { a.anhaengen(c.encode_utf8(&mut [0; 4]), marken) }
                }
                Event::End(s) => match lokal(s.name().as_ref()) {
                    b"t" => im_t = false,
                    b"rPr" => im_rpr = false,
                    b"r" => im_lauf = false,
                    b"pPr" => im_ppr = false,
                    b"tcPr" => im_tcpr = false,
                    b"hyperlink" => {
                        if let (Some((von, ziel)), Some(a)) = (link.take(), absatz.as_mut()) {
                            a.marken([false; 4]);
                            if von < a.laenge { a.formate.push(json!({ "art": "link", "von": von, "bis": a.laenge, "wert": ziel })); }
                        }
                    }
                    b"p" => {
                        p_tiefe = p_tiefe.saturating_sub(1);
                        if p_tiefe == 0 {
                            if let Some(mut a) = absatz.take() {
                                a.ende();
                                match tabelle.as_mut() {
                                    Some(t) => {
                                        if let Some(z) = t.zeilen.last_mut().and_then(|z| z.last_mut()) {
                                            if !a.leer() {
                                                if z.text.is_empty() { z.jc = a.jc.clone(); }
                                                z.anfuegen(a, " ");
                                            }
                                        }
                                    }
                                    None => self.absatz(a),
                                }
                            }
                        }
                    }
                    b"tc" => if let Some(t) = tabelle.as_mut().filter(|t| t.tiefe == 1) {
                        let n = t.spanne;
                        if let Some(z) = t.zeilen.last_mut() { for _ in 1..n { if z.len() < MAX_SPALTEN { z.push(Absatz::default()) } } }
                    },
                    b"tbl" => {
                        if let Some(t) = tabelle.as_mut() { t.tiefe -= 1; }
                        if tabelle.as_ref().is_some_and(|t| t.tiefe == 0) {
                            let t = tabelle.take().unwrap_or_default();
                            let b = std::mem::take(&mut tabellen_bilder);
                            self.tabelle(t, b);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        self.abschliessen();
        Ok(())
    }
}

/// Ob eine Kopf- oder Fußzeile Text trägt, den der Leser nicht übernimmt: alles außer dem Ergebnis
/// eines Felds (Seitenzahl, Datum). Was sich nicht lesen lässt, zählt als Text.
fn hat_eigenen_text(xml: &str) -> bool {
    let (mut feld, mut im_t, mut text) = (0usize, false, false);
    let gelesen = ereignisse(xml, |e| match e {
        Event::Start(s) | Event::Empty(s) => match lokal(s.name().as_ref()) {
            b"fldChar" => match attr(&s, "fldCharType").as_deref() { Some("begin") => feld += 1, Some("end") => feld = feld.saturating_sub(1), _ => {} },
            b"fldSimple" => feld += 1,
            b"t" => im_t = true,
            b"drawing" | b"pict" | b"object" => text = true,
            _ => {}
        },
        Event::Text(t) if im_t && feld == 0 => text |= !t.xml10_content().trim().is_empty(),
        Event::End(s) => match lokal(s.name().as_ref()) {
            b"t" => im_t = false,
            b"fldSimple" => feld = feld.saturating_sub(1),
            _ => {}
        },
        _ => {}
    });
    gelesen.is_err() || text
}

/// Liest ein Word-Dokument.
pub fn lesen(roh: &[u8]) -> Ergebnis<Gelesen> {
    let archiv = Archiv::lesen(roh)?;
    let haupt = archiv.text("_rels/.rels").and_then(|x| beziehungen(&x).ok()).and_then(|r| r.into_values().find(|(t, _, _)| t == "officeDocument").map(|(_, z, _)| pfad("", &z))).unwrap_or_else(|| "word/document.xml".into());
    let xml = archiv.text(&haupt).ok_or_else(kaputt)?;
    let (ordner, datei) = haupt.rsplit_once('/').map_or((String::new(), haupt.as_str()), |(o, d)| (format!("{o}/"), d));
    let rels = archiv.text(&format!("{ordner}_rels/{datei}.rels")).map(|x| beziehungen(&x)).transpose()?.unwrap_or_default();
    let teil = |typ: &str| rels.values().find(|(t, _, e)| t == typ && !e).and_then(|(_, z, _)| archiv.text(&pfad(&ordner, z)));
    let (stile, tabellenstile) = teil("styles").map(|x| stile(&x)).transpose()?.unwrap_or_default();
    let nummern = teil("numbering").map(|x| nummern(&x)).transpose()?.unwrap_or_default();
    let fussnoten = teil("footnotes").map(|x| noten(&x)).transpose()?.unwrap_or_default();
    let endnoten = teil("endnotes").map(|x| noten(&x)).transpose()?.unwrap_or_default();
    // Kopf- und Fußzeilen mit eigenem Text; eine bloße Seitenzahl (ein Feld) ist keiner.
    let kopf = rels.values().any(|(t, z, e)| (t == "header" || t == "footer") && !e && archiv.text(&pfad(&ordner, z)).is_none_or(|x| hat_eigenen_text(&x)));
    let mut l = Leser { archiv: &archiv, basis: ordner, stile, tabellenstile, nummern, rels, fussnoten, endnoten, aus: Gelesen::default(), sammel: None, bild_nr: HashMap::new(), nicht_uebernommen: 0, text_bytes: 0, zaehler: 0 };
    l.dokument(&xml)?;
    if l.aus.titel.is_none() {
        if let Some(c) = archiv.text("docProps/core.xml") {
            let mut im = false;
            let mut t = String::new();
            ereignisse(&c, |e| match e {
                Event::Start(s) => im = lokal(s.name().as_ref()) == b"title",
                Event::Text(x) if im => t.push_str(&x.xml10_content()),
                Event::End(_) => im = false,
                _ => {}
            })?;
            let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
            if !t.is_empty() { l.aus.titel = Some(t); }
        }
    }
    if l.nicht_uebernommen > 0 {
        l.aus.hinweise.push(json!({ "code": "grafiken", "anzahl": l.nicht_uebernommen }));
    }
    if kopf {
        l.aus.hinweise.push(json!({ "code": "kopf_fuss" }));
    }
    Ok(l.aus)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dokumente::{docx, Bild, Bilder, Seite};

    fn b(art: &str, text: &str, daten: Value) -> Block {
        Block { id: String::new(), art: art.into(), text: text.into(), daten: if daten.is_null() { None } else { Some(daten) } }
    }

    fn ohne_ids(l: &[Block]) -> Vec<(String, String, Option<Value>)> {
        l.iter().map(|b| (b.art.clone(), b.text.clone(), b.daten.clone())).collect()
    }

    #[test]
    fn hin_und_zurueck() {
        let n = || json!({ "nummeriert": true });
        let bloecke = vec![
            b("ueberschrift", "Einleitung", json!({ "ebene": 2 })),
            b("absatz", "Fett & kursiv, mit Link und Grüßen 😀", json!({ "ausrichtung": "blocksatz", "formate": { "t": [
                { "art": "fett", "von": 0, "bis": 4 },
                { "art": "kursiv", "von": 7, "bis": 13 },
                { "art": "link", "von": 19, "bis": 23, "wert": "https://beispiel.example.org/a?b=1&c=2" },
                { "art": "fussnote", "von": 23, "bis": 23, "wert": "Eine Anmerkung" },
                { "art": "unterstrichen", "von": 28, "bis": 34 },
            ] } })),
            // Jeder Punkt ist ein Block; ein Zeilenumbruch im Punkt bleibt einer.
            b("liste", "Eins\nZwei", n()),
            b("liste", "Drei", n()),
            b("liste", "Punkt", Value::Null),
            b("liste", "Mittig", json!({ "ausrichtung": "zentriert" })),
            b("tabelle", "Kopf\tSpalte\nA\tB", json!({ "formate": { "c1_1": [{ "art": "durchgestrichen", "von": 0, "bis": 1 }] } })),
            b("zitat", "Gesagt\nund getan", json!({ "von": "Kim Beispiel" })),
            b("zitat", "Ohne Quelle", json!({ "ausrichtung": "zentriert" })),
            b("umbruch", "", Value::Null),
            b("abbildung", "Unterschrift", json!({ "medien": "x", "alt": "Hof im März" })),
            b("abbildung", "", json!({ "medien": "x" })),
            b("absatz", "Zentriert", json!({ "ausrichtung": "zentriert" })),
            b("absatz", "Rechts", json!({ "ausrichtung": "rechts" })),
            b("ueberschrift", "Ganz oben", json!({ "ebene": 1, "ausrichtung": "zentriert" })),
            b("ueberschrift", "Tief", json!({ "ebene": 4 })),
            b("infokasten", "Hinweis\nmit zwei Zeilen", json!({ "formate": { "t": [{ "art": "fett", "von": 0, "bis": 7 }] } })),
            b("trennlinie", "", Value::Null),
            b("spalten", "Links\nunten", json!({ "rechts": "Rechts", "formate": { "r": [{ "art": "kursiv", "von": 0, "bis": 6 }] } })),
            b("spalten", "Eins", json!({ "spalten": 3, "mitte": "Zwei", "rechts": "", "ausrichtung": "zentriert" })),
            b("umbruch", "", Value::Null),
            b("tabelle", "Allein\tzu zweit", Value::Null),
            b("bild_text", "Text neben dem Bild", json!({ "medien": "x", "alt": "Hof" })),
            b("bild_text", "Text vor dem Bild", json!({ "medien": "y", "bildseite": "rechts", "ausrichtung": "blocksatz", "formate": { "t": [{ "art": "fett", "von": 0, "bis": 4 }] } })),
        ];
        let mut bilder = Bilder::new();
        bilder.insert("x".into(), Bild { typ: "image/png", breite: 10, hoehe: 10, ausrichtung: 1, daten: vec![0x89, b'P', b'N', b'G'] });
        bilder.insert("y".into(), Bild { typ: "image/jpeg", breite: 30, hoehe: 20, ausrichtung: 6, daten: vec![0xFF, 0xD8, 0xFF] });
        let roh = docx::schreiben("Ein Brief", &bloecke, &bilder, Seite::default()).unwrap();
        let g = lesen(&roh).unwrap();
        assert_eq!(g.titel.as_deref(), Some("Ein Brief"));
        assert_eq!(g.bilder, vec![("bild1.png".to_string(), vec![0x89, b'P', b'N', b'G']), ("bild2.jpeg".to_string(), vec![0xFF, 0xD8, 0xFF])]);
        assert!(g.hinweise.is_empty(), "{:?}", g.hinweise);
        // Ein Bild zeigt auf seine Nummer, bis es in der Bibliothek liegt.
        let erwartet: Vec<Block> = bloecke.iter().cloned().map(|mut b| {
            if let Some(d) = b.daten.as_mut().and_then(Value::as_object_mut) {
                if let Some(id) = d.remove("medien") { d.insert(BILD.into(), json!(if id == "x" { 0 } else { 1 })); }
            }
            b
        }).collect();
        for (i, (g, e)) in ohne_ids(&g.bloecke).iter().zip(ohne_ids(&erwartet).iter()).enumerate() { assert_eq!(g, e, "Block {i}"); }
        assert_eq!(g.bloecke.len(), erwartet.len());
        let ids: std::collections::HashSet<_> = g.bloecke.iter().map(|b| b.id.clone()).collect();
        assert_eq!(ids.len(), g.bloecke.len(), "eindeutige Kennungen");
        // Noch einmal geschrieben und gelesen: dasselbe (die Bilder liegen dann unter ihrer Nummer).
        let mut wieder = Bilder::new();
        wieder.insert("0".into(), Bild { typ: "image/png", breite: 10, hoehe: 10, ausrichtung: 1, daten: g.bilder[0].1.clone() });
        wieder.insert("1".into(), Bild { typ: "image/jpeg", breite: 30, hoehe: 20, ausrichtung: 6, daten: g.bilder[1].1.clone() });
        let zweite: Vec<Block> = g.bloecke.iter().cloned().map(|mut b| {
            if let Some(d) = b.daten.as_mut().and_then(Value::as_object_mut) {
                if let Some(nr) = d.remove(BILD) { d.insert("medien".into(), json!(nr.to_string())); }
            }
            b
        }).collect();
        let g2 = lesen(&docx::schreiben("Ein Brief", &zweite, &wieder, Seite::default()).unwrap()).unwrap();
        assert_eq!(ohne_ids(&g2.bloecke), ohne_ids(&g.bloecke));
        // Die eine Stelle, an der sich etwas ändert: Zitate ohne Quelle direkt nacheinander kommen als
        // eines zurück (ein Zitat aus mehreren Absätzen ist in Word ein Zitat); mit Quelle bleiben sie zwei.
        let zitate = |erste: Value| ohne_ids(&lesen(&docx::schreiben("", &[b("zitat", "Eins", erste), b("zitat", "Zwei", Value::Null)], &Bilder::new(), Seite::default()).unwrap()).unwrap().bloecke);
        assert_eq!(zitate(Value::Null), ohne_ids(&[b("zitat", "Eins\nZwei", Value::Null)]));
        assert_eq!(zitate(json!({ "von": "Sam Beispiel" })), ohne_ids(&[b("zitat", "Eins", json!({ "von": "Sam Beispiel" })), b("zitat", "Zwei", Value::Null)]));
    }

    /// Kopf- und Fußzeilen kommen nicht mit; gemeldet wird das nur, wenn dort eigener Text steht.
    #[test]
    fn fusszeile_mit_und_ohne_text() {
        let rel = r#"<Relationship Id="rId7" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/>"#;
        let w = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;
        let hinweise = |fuss: &str| lesen(&nur_dokument("<w:p><w:r><w:t>Text</w:t></w:r></w:p>", rel, &[("word/footer1.xml", format!("<w:ftr {w}>{fuss}</w:ftr>").as_bytes())])).unwrap().hinweise;
        // Eine Seitenzahl als Feld, in beiden Schreibweisen von Word, auch mit Leerraum darum.
        let feld = r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>12</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r><w:r><w:t xml:space="preserve"> </w:t></w:r></w:p>"#;
        assert!(hinweise(feld).is_empty());
        assert!(hinweise(r#"<w:p><w:fldSimple w:instr=" PAGE "><w:r><w:t>3</w:t></w:r></w:fldSimple></w:p>"#).is_empty());
        assert!(hinweise("<w:p/>").is_empty());
        // Eigener Text, auch neben der Zahl, oder ein Bild: Das geht verloren und wird gesagt.
        assert_eq!(hinweise(r#"<w:p><w:r><w:t>Alex Beispiel</w:t></w:r></w:p>"#), vec![json!({ "code": "kopf_fuss" })]);
        assert_eq!(hinweise(&format!(r#"<w:p><w:r><w:t>Seite</w:t></w:r></w:p>{feld}"#)), vec![json!({ "code": "kopf_fuss" })]);
        assert_eq!(hinweise(r#"<w:p><w:r><w:drawing/></w:r></w:p>"#), vec![json!({ "code": "kopf_fuss" })]);
        // Kaputt oder nicht da: lieber einmal zu oft gesagt.
        assert_eq!(hinweise("<w:p>"), vec![json!({ "code": "kopf_fuss" })]);
        assert_eq!(lesen(&nur_dokument("<w:p><w:r><w:t>Text</w:t></w:r></w:p>", rel, &[])).unwrap().hinweise, vec![json!({ "code": "kopf_fuss" })]);
    }

    /// Tabellen fremder Dokumente bleiben Tabellen: Spalten und „Bild und Text“ entstehen nur aus den
    /// Vorlagen, die Publisher schreibt; ein Umbruch vor dem ersten Absatz einer Tabelle steht davor.
    #[test]
    fn tabellen_fremder_dokumente() {
        let tabelle = |eigenschaften: &str, erste: &str| format!(r#"<w:tbl><w:tblPr>{eigenschaften}</w:tblPr><w:tr><w:tc><w:p>{erste}<w:r><w:t>Links</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Rechts</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#);
        let stile = r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="table" w:styleId="Tabellenraster"><w:name w:val="Table Grid"/></w:style><w:style w:type="table" w:styleId="Sp"><w:name w:val="Spalten"/></w:style><w:style w:type="paragraph" w:styleId="Spalten"><w:name w:val="Spalten"/></w:style></w:styles>"#;
        let rel = r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#;
        let arten = |body: &str| lesen(&nur_dokument(body, rel, &[("word/styles.xml", stile.as_bytes())])).unwrap().bloecke.into_iter().map(|b| (b.art, b.text)).collect::<Vec<_>>();
        let paar = |a: &str, t: &str| (a.to_string(), t.to_string());
        assert_eq!(arten(&tabelle(r#"<w:tblStyle w:val="Tabellenraster"/>"#, "")), [paar("tabelle", "Links\tRechts")]);
        assert_eq!(arten(&tabelle("", "")), [paar("tabelle", "Links\tRechts")]);
        assert_eq!(arten(&tabelle(r#"<w:tblStyle w:val="Sp"/>"#, "")), [paar("spalten", "Links")]);
        // Eine Absatzvorlage gleichen Namens macht keine Spalten.
        assert_eq!(arten(&tabelle(r#"<w:tblStyle w:val="Spalten"/>"#, "")), [paar("tabelle", "Links\tRechts")]);
        assert_eq!(arten(&tabelle("", "<w:pPr><w:pageBreakBefore/></w:pPr>")), [paar("umbruch", ""), paar("tabelle", "Links\tRechts")]);
        // Ein Umbruch weiter hinten in der Tabelle gehört nicht davor.
        let spaeter = r#"<w:tbl><w:tr><w:tc><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc><w:tc><w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t>B</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#;
        assert_eq!(arten(spaeter), [paar("tabelle", "A\tB")]);
    }

    /// Ein Dokument, wie Word es schreibt: deutsche Formatvorlagen, Läufe mit Formaten, die über
    /// Laufgrenzen gehen, ein Seitenumbruch mitten im Absatz, ein Feld, eine Löschung, verbundene
    /// Zellen, eine Grafik, die kein Bild ist.
    #[test]
    fn wie_word_es_schreibt() {
        let dokument = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:body>
<w:p><w:pPr><w:pStyle w:val="berschrift1"/><w:rPr><w:b/></w:rPr></w:pPr><w:r><w:t>Kapitel</w:t></w:r></w:p>
<w:p><w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">Ganz </w:t></w:r><w:r><w:rPr><w:b/><w:i/></w:rPr><w:t>fett</w:t></w:r><w:r><w:t xml:space="preserve"> &amp; </w:t></w:r><w:del><w:r><w:delText>weg</w:delText></w:r></w:del><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText>PAGE</w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>3</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r><w:r><w:br w:type="page"/><w:t>Danach</w:t></w:r></w:p>
<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="7"/></w:numPr></w:pPr><w:r><w:t>A</w:t></w:r></w:p>
<w:p><w:pPr><w:numPr><w:ilvl w:val="1"/><w:numId w:val="7"/></w:numPr></w:pPr><w:r><w:t>B</w:t></w:r></w:p>
<w:tbl><w:tr><w:tc><w:tcPr><w:gridSpan w:val="2"/></w:tcPr><w:p><w:r><w:t>Breit</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:p><w:r><w:t>1</w:t></w:r></w:p><w:p><w:r><w:t>und</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>2</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
<w:p><w:r><w:drawing><wp:inline xmlns:wp="x"><wp:docPr id="1" name="x" descr="Formel"/><a:graphic xmlns:a="y"><a:blip r:embed="rId9"/></a:graphic></wp:inline></w:drawing></w:r></w:p>
<w:p/>
<w:sectPr/></w:body></w:document>"#;
        let stile = r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="paragraph" w:styleId="berschrift1"><w:name w:val="heading 1"/></w:style></w:styles>"#;
        let nummern = r#"<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:abstractNum w:abstractNumId="3"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl><w:lvl w:ilvl="1"><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum><w:num w:numId="7"><w:abstractNumId w:val="3"/></w:num></w:numbering>"#;
        let rels = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="/word/numbering.xml"/><Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.emf"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="header1.xml"/></Relationships>"#;
        let mut z = crate::dokumente::zip::Schreiber::neu();
        z.datei("word/document.xml", dokument.as_bytes()).unwrap();
        z.datei("word/styles.xml", stile.as_bytes()).unwrap();
        z.datei("word/numbering.xml", nummern.as_bytes()).unwrap();
        z.datei("word/_rels/document.xml.rels", rels.as_bytes()).unwrap();
        z.datei("word/media/image1.emf", b"emf").unwrap();
        let g = lesen(&z.ende().unwrap()).unwrap();
        assert_eq!(g.titel, None);
        assert_eq!(ohne_ids(&g.bloecke), ohne_ids(&[
            b("ueberschrift", "Kapitel", json!({ "ebene": 1 })),
            b("absatz", "Ganz fett & 3", json!({ "formate": { "t": [{ "art": "fett", "von": 0, "bis": 9 }, { "art": "kursiv", "von": 5, "bis": 9 }] } })),
            b("umbruch", "", Value::Null),
            b("absatz", "Danach", Value::Null),
            // Jeder Punkt ein Block, auch auf einer tieferen Ebene; nummeriert ist die Liste nach ihrer ersten.
            b("liste", "A", Value::Null),
            b("liste", "B", Value::Null),
            b("tabelle", "Breit\t\n1 und\t2", Value::Null),
        ]));
        assert!(g.bilder.is_empty());
        assert_eq!(g.hinweise.len(), 2, "{:?}", g.hinweise);
    }

    #[test]
    fn kaputte_dokumente() {
        assert!(lesen(b"PK kein zip").is_err());
        let mut z = crate::dokumente::zip::Schreiber::neu();
        z.datei("word/document.xml", b"<w:document><w:body><w:p></w:body>").unwrap();
        assert!(lesen(&z.ende().unwrap()).is_err());
        let mut z = crate::dokumente::zip::Schreiber::neu();
        z.datei("anderes.txt", b"x").unwrap();
        assert!(lesen(&z.ende().unwrap()).is_err());
    }

    fn nur_dokument(body: &str, rels: &str, dazu: &[(&str, &[u8])]) -> Vec<u8> {
        let w = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;
        let mut z = crate::dokumente::zip::Schreiber::neu();
        z.datei("word/document.xml", format!("<w:document {w}><w:body>{body}</w:body></w:document>").as_bytes()).unwrap();
        z.datei("word/_rels/document.xml.rels", format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#).as_bytes()).unwrap();
        for (n, b) in dazu { z.datei(n, b).unwrap(); }
        z.ende().unwrap()
    }

    #[test]
    fn grenzen_gegen_aufgeblaehte_dokumente() {
        // Viele Beziehungen auf dieselbe Bilddatei: ein Bild, nicht hundert Kopien.
        let rels: String = (0..100).map(|i| format!(r#"<Relationship Id="rId{i}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/a.png"/>"#)).collect();
        let body: String = (0..100).map(|i| format!(r#"<w:p><w:r><w:drawing><a:blip xmlns:a="y" r:embed="rId{i}"/></w:drawing></w:r></w:p>"#)).collect();
        let g = lesen(&nur_dokument(&body, &rels, &[("word/media/a.png", b"png")])).unwrap();
        assert_eq!(g.bilder.len(), 1);
        // Zu viele Zeilen: Abbruch beim Lesen, nicht erst danach.
        let body = format!("<w:tbl>{}</w:tbl>", "<w:tr><w:tc><w:p/></w:tc></w:tr>".repeat(MAX_ZEILEN + 1));
        assert_eq!(lesen(&nur_dokument(&body, "", &[])).err().map(|f| f.code), Some("zu_gross"));
        // Eine Zeile mit riesigen Spannen bleibt bei MAX_SPALTEN Spalten.
        let body = format!("<w:tbl><w:tr>{}</w:tr><w:tr><w:tc><w:p><w:r><w:t>x</w:t></w:r></w:p></w:tc></w:tr></w:tbl>", r#"<w:tc><w:tcPr><w:gridSpan w:val="60"/></w:tcPr><w:p/></w:tc>"#.repeat(1000));
        let g = lesen(&nur_dokument(&body, "", &[])).unwrap();
        let t = g.bloecke.iter().find(|b| b.art == "tabelle").unwrap();
        assert_eq!(t.text.lines().next().unwrap().matches('\t').count(), MAX_SPALTEN - 1);
        // Zu viele Absätze: Abbruch, sobald es mehr als ein Text fassen kann.
        let body = "<w:p><w:r><w:t>a</w:t></w:r></w:p>".repeat(MAX_BLOECKE + 2);
        assert_eq!(lesen(&nur_dokument(&body, "", &[])).err().map(|f| f.code), Some("zu_gross"));
    }
}

