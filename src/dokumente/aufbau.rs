//! Aus einem gelesenen Dokument die Blöcke eines Texts aufbauen, gleich für jedes Format.
//!
//! Die Leser (`docx_lesen`, `odt_lesen`, `rtf_lesen`, `doc_lesen`) kennen nur ihr Format: Sie geben
//! fertige Absätze, Tabellen, Seitenumbrüche und Bilder an den [`Aufbau`]. Was daraus in der
//! Schreibwerkstatt wird (Überschrift, Liste, Zitat mit Quelle, Kasten, Bild mit Unterschrift), und
//! die Grenzen eines Texts stehen nur hier.

use crate::fehler::{Ergebnis, Fehler};
use crate::inhalte::eingabe::text_bereinigen;
use crate::inhalte::texte::{Block, MAX_BLOCKTEXT, MAX_BLOECKE, MAX_BLOECKE_BYTES};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// Schlüssel in den Daten eines Bildblocks: die Nummer des Bilds in [`Gelesen::bilder`], bis es in
/// der Bibliothek liegt (`dokumente::text_aus_dokument`).
pub const BILD: &str = "_bild";

/// Höchstens so viele Formate hat ein Block (wie `inline::pruefen`).
pub const MAX_FORMATE: usize = 1000;
/// Höchstens so viele Zeilen und Spalten hat eine Tabelle, die gelesen wird.
pub const MAX_ZEILEN: usize = 2000;
pub const MAX_SPALTEN: usize = 64;
/// Ab so vielen Zeichen beginnt ein Zitat einen neuen Block.
const SAMMEL_GRENZE: usize = MAX_BLOCKTEXT * 4 / 5;
/// Höchstens so viele Zeichen hat eine Fußnote.
const MAX_NOTE: usize = 2000;
/// Liegen zwei Zellgrenzen näher beieinander (in Twips, 1/1440 Zoll), sind sie dieselbe.
const RASTER: i32 = 40;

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

/// Ein Dokument, das sich nicht lesen lässt.
pub fn kaputt() -> Fehler { Fehler::ungueltig("Dieses Dokument lässt sich nicht lesen. Es ist beschädigt oder in einem Format, das Publisher nicht kennt. Publisher öffnet .docx, .doc, .odt und .rtf.") }

/// Ein Dokument, das nur mit einem Passwort aufgeht.
pub fn mit_passwort() -> Fehler { Fehler::ungueltig("Dieses Dokument ist mit einem Passwort geschützt. Speichere es in Word oder LibreOffice ohne Passwort und öffne es dann noch einmal.") }

/// Die Zeichenformate, in der Reihenfolge von [`Marken`].
const MARKEN: [&str; 4] = ["fett", "kursiv", "unterstrichen", "durchgestrichen"];

/// Fett, kursiv, unterstrichen, durchgestrichen.
pub type Marken = [bool; 4];

/// Die Ausrichtung eines Absatzes, wenn sie nicht die gewöhnliche (linksbündig) ist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Richtung {
    Zentriert,
    Rechts,
    Blocksatz,
}

/// Was eine Formatvorlage aus einem Absatz macht.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stilart {
    Titel,
    Ueberschrift(u8),
    Zitat,
    /// Die Quelle unter einem Zitat, der Kasten und die Trennlinie: Vorlagen, die Publisher selbst
    /// schreibt (`docx::satz`).
    Zitatquelle,
    Infokasten,
    Trennlinie,
    Beschriftung,
    #[default]
    Absatz,
}

impl Stilart {
    /// Die Art nach dem Namen einer Formatvorlage. Word, LibreOffice und Publisher schreiben die
    /// Namen ihrer eingebauten Vorlagen in jeder Sprache gleich. `None`: kein Name mit Bedeutung.
    pub fn nach_name(name: &str) -> Option<Stilart> {
        let name = name.trim().to_lowercase();
        if let Some(n) = name.strip_prefix("heading ").and_then(|n| n.trim().parse::<u8>().ok()) { return Some(Stilart::ueberschrift(n)); }
        Some(match name.as_str() {
            "title" => Stilart::Titel,
            "quote" | "intense quote" | "block text" | "quotations" | "block quotation" => Stilart::Zitat,
            "caption" => Stilart::Beschriftung,
            "zitatquelle" => Stilart::Zitatquelle,
            "infokasten" => Stilart::Infokasten,
            "trennlinie" | "horizontal line" => Stilart::Trennlinie,
            _ => return None,
        })
    }

    /// Eine Überschrift der Ebene `n`; die Schreibwerkstatt kennt 1 bis 4.
    pub fn ueberschrift(n: u8) -> Stilart { Stilart::Ueberschrift(n.clamp(1, 4)) }
}

/// Das Zeichen `code` einer Symbolschrift als gewöhnliches Zeichen. Word speichert „°“, „→“ oder „✓“
/// oft so; ohne die Schrift stünde dort ein falscher Buchstabe. `None`: unbekannt.
pub fn symbol(schrift: &str, code: u32) -> Option<char> {
    // Die Belegung der Schrift „Symbol“ ab 0x20 und ab 0xA0; `_` hat kein Gegenstück.
    const SYMBOL: &str = " !∀#∃%&∋()∗+,−./0123456789:;<=>?≅ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟΠΘΡΣΤΥςΩΞΨΖ[∴]⊥__αβχδεφγηιϕκλμνοπθρστυϖωξψζ{|}∼";
    const SYMBOL_OBEN: &str = "€ϒ′≤⁄∞ƒ♣♦♥♠↔←↑→↓°±″≥×∝∂•÷≠≡≈…__↵ℵℑℜ℘⊗⊕∅∩∪⊃⊇⊄⊂⊆∈∉∠∇®©™∏√⋅¬∧∨⇔⇐⇑⇒⇓◊〈®©™∑___________〉∫";
    const WINGDINGS: &[(u32, char)] = &[
        (0x4A, '☺'), (0x4B, '😐'), (0x4C, '☹'), (0x6C, '●'), (0x6E, '■'), (0x6F, '☐'), (0x71, '❑'), (0x76, '❖'), (0x9F, '•'), (0xA7, '▪'), (0xA8, '☐'), (0xD8, '➢'), (0xDF, '←'), (0xE0, '→'),
        (0xE1, '↑'), (0xE2, '↓'), (0xE8, '➔'), (0xEF, '⇦'), (0xF0, '⇨'), (0xF3, '⇔'), (0xFB, '✗'), (0xFC, '✓'), (0xFD, '☒'), (0xFE, '☑'),
    ];
    // In Unicode liegen diese Schriften in einem eigenen Bereich (U+F000 bis U+F0FF).
    let code = if (0xF000..=0xF0FF).contains(&code) { code - 0xF000 } else { code };
    match schrift.trim().to_lowercase().as_str() {
        "symbol" => match code { 0x20..=0x7E => SYMBOL.chars().nth(code as usize - 0x20), 0xA0..=0xFF => SYMBOL_OBEN.chars().nth(code as usize - 0xA0), _ => None }.filter(|c| *c != '_' || code == 0x5F),
        "wingdings" => WINGDINGS.iter().find(|(n, _)| *n == code).map(|(_, c)| *c),
        _ => None,
    }
}

/// Ein Absatz, während er gelesen wird: Text, Formate in UTF-16-Stellen, Eigenschaften.
#[derive(Default, Clone, Debug)]
pub struct Absatz {
    pub text: String,
    pub laenge: usize,
    pub formate: Vec<Value>,
    offen: [Option<usize>; 4],
    pub art: Stilart,
    /// Ein Punkt einer Liste: nummeriert oder nicht.
    pub liste: Option<bool>,
    pub richtung: Option<Richtung>,
    pub umbruch_davor: bool,
    /// Bilder im Absatz: Nummer in [`Gelesen::bilder`] und Alternativtext.
    pub bilder: Vec<(usize, String)>,
    /// Ein Teil eines Absatzes, den ein Seitenumbruch zerlegt: Ist er leer, war er keine leere Zeile.
    pub teil: bool,
}

impl Absatz {
    /// Ein leerer Absatz mit denselben Eigenschaften (nach einem Seitenumbruch mitten darin).
    pub fn mit_eigenschaften(&self) -> Absatz {
        Absatz { art: self.art, liste: self.liste, richtung: self.richtung, teil: true, ..Default::default() }
    }

    pub fn marken(&mut self, m: Marken) {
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

    pub fn anhaengen(&mut self, s: &str, m: Marken) {
        let s = text_bereinigen(s).replace('\r', "");
        if s.is_empty() { return; }
        self.marken(m);
        self.laenge += s.encode_utf16().count();
        self.text.push_str(&s);
    }

    pub fn zeile(&mut self) {
        self.text.push('\n');
        self.laenge += 1;
    }

    pub fn ende(&mut self) { self.marken([false; 4]); }

    /// Ein Link vom Zeichen `von` bis hierher, wenn `ziel` eine erlaubte Adresse ist.
    pub fn link(&mut self, von: usize, ziel: &str) {
        let Some(ziel) = crate::inhalte::bloecke::link_pruefen(ziel).filter(|z| !z.is_empty()) else { return };
        self.ende();
        if von < self.laenge { self.formate.push(json!({ "art": "link", "von": von, "bis": self.laenge, "wert": ziel })); }
    }

    /// Ein Link aus einem Feld (`HYPERLINK`): Dort steht der Strich unter dem Link als Format am
    /// Text. Die Website zeigt Links auf ihre Weise; unterstrichen ist er deshalb nicht.
    pub fn link_aus_feld(&mut self, von: usize, ziel: &str) {
        self.link(von, ziel);
        let bis = self.laenge as u64;
        self.formate.retain(|f| f["art"] != "unterstrichen" || f["von"].as_u64() < Some(von as u64) || f["bis"].as_u64() > Some(bis));
    }

    /// Eine Fußnote an dieser Stelle.
    pub fn fussnote(&mut self, text: &str) {
        let t = note(text);
        if !t.is_empty() && self.formate.len() < MAX_FORMATE { self.formate.push(json!({ "art": "fussnote", "von": self.laenge, "bis": self.laenge, "wert": t })); }
    }

    pub fn leer(&self) -> bool { self.text.trim().is_empty() && !self.formate.iter().any(|f| f["art"] == "fussnote") }

    /// Hängt `b` an, getrennt durch `trenner` (wenn schon Text da ist).
    pub fn anfuegen(&mut self, b: Absatz, trenner: &str) {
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

    /// Ein fertiger Absatz kommt in die Zelle `self`: Mehrere trennt ein Leerzeichen, die
    /// Ausrichtung ist die des ersten.
    pub fn in_zelle(&mut self, a: Absatz) {
        if a.leer() { return; }
        if self.text.is_empty() { self.richtung = a.richtung; }
        self.anfuegen(a, " ");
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

/// Der Text einer Fuß- oder Endnote: eine Zeile, begrenzt.
pub fn note(text: &str) -> String {
    let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
    text_bereinigen(&t).chars().take(MAX_NOTE).collect()
}

/// Was eine Tabellenvorlage aus einer Tabelle macht: die beiden, die Publisher selbst schreibt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tabellenart {
    Spalten,
    BildText,
}

/// Eine Tabelle, während sie gelesen wird.
#[derive(Default)]
pub struct Tabelle {
    pub zeilen: Vec<Vec<Absatz>>,
    pub tiefe: usize,
    pub spanne: usize,
    /// Der erste Absatz der ersten Zelle beginnt eine neue Seite: Die Tabelle steht nach einem
    /// Seitenumbruch (so schreibt ihn Publisher, eine Tabelle selbst kann ihn nicht tragen).
    pub umbruch_davor: bool,
    /// Ihre Tabellenvorlage, wenn es eine von Publisher ist.
    pub art: Option<Tabellenart>,
    /// Die Spalte der ersten Zeile, in der das erste Bild steht.
    pub bild_spalte: Option<usize>,
}

impl Tabelle {
    /// Eine Tabelle aus Zeilen mit den rechten Kanten ihrer Zellen (RTF und Word 97 bis 2003 kennen
    /// keine Spalten, nur Kanten). Haben die Zeilen verschieden viele Zellen, rückt jede Zelle in
    /// die Spalte ihrer linken Kante; verbundene Spalten bleiben leer wie in den anderen Formaten.
    pub fn aus_kanten(zeilen: Vec<(Vec<Absatz>, Vec<i32>)>) -> Tabelle {
        let gleich = zeilen.windows(2).all(|z| z[0].0.len() == z[1].0.len());
        let mut kanten: Vec<i32> = zeilen.iter().flat_map(|(z, k)| k.iter().take(z.len()).copied()).collect();
        kanten.sort_unstable();
        kanten.dedup_by(|a, b| (*a - *b).abs() <= RASTER);
        let raster = !gleich && kanten.len() <= MAX_SPALTEN && zeilen.iter().all(|(z, k)| k.len() >= z.len());
        let zeilen = zeilen.into_iter().map(|(zellen, k)| {
            if !raster { return zellen; }
            let mut aus: Vec<Absatz> = Vec::with_capacity(kanten.len());
            for (zelle, rechts) in zellen.into_iter().zip(k) {
                let spalte = kanten.iter().position(|x| (x - rechts).abs() <= RASTER).unwrap_or(aus.len());
                aus.push(zelle);
                while aus.len() <= spalte { aus.push(Absatz::default()); }
            }
            aus
        }).collect();
        Tabelle { zeilen, ..Default::default() }
    }
}

/// Ein Zitat aus mehreren Absätzen, die zu einem Block werden.
struct Sammel {
    a: Absatz,
    /// Die Ausrichtung des ersten Absatzes.
    richtung: Option<Richtung>,
    /// Die Quelle des Zitats (ein Absatz danach: in der Vorlage „Zitatquelle“ oder, aus älteren
    /// Fassungen von Publisher, rechtsbündig mit „– “ davor).
    von: Option<String>,
}

/// Trägt die Ausrichtung eines Absatzes in die Daten eines Blocks ein.
fn ausrichtung(d: &mut Map<String, Value>, r: Option<Richtung>) {
    let Some(r) = r else { return };
    d.insert("ausrichtung".into(), json!(match r { Richtung::Zentriert => "zentriert", Richtung::Rechts => "rechts", Richtung::Blocksatz => "blocksatz" }));
}

/// Der Alternativtext eines Bilds: eine Zeile, begrenzt.
fn alternativtext(d: &mut Map<String, Value>, alt: &str) {
    let alt: String = text_bereinigen(alt).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect();
    if !alt.is_empty() { d.insert("alt".into(), json!(alt)); }
}

/// So viele leere Zeilen kommen nacheinander und insgesamt mit. Mehr gestaltet keine Seite, und ein
/// Dokument, das fast nur aus ihnen besteht, soll keinen Text füllen.
const LEERE_AM_STUECK: usize = 200;
const LEERE_INSGESAMT: usize = 1000;

/// Der Text, während er entsteht.
#[derive(Default)]
pub struct Aufbau {
    pub aus: Gelesen,
    sammel: Option<Sammel>,
    bild_nr: HashMap<String, usize>,
    /// Grafiken, die keine Bilder für das Web sind (EMF, WMF, Diagramme).
    pub nicht_uebernommen: usize,
    /// Kopf- oder Fußzeilen mit eigenem Text.
    pub kopf_fuss: bool,
    /// Wie viele Bytes Text die Blöcke bisher haben (Abbruch über [`MAX_BLOECKE_BYTES`]).
    text_bytes: usize,
    zaehler: usize,
    /// Leere Zeilen, die noch keinen Block haben: Erst was nach ihnen kommt, entscheidet, ob sie zählen.
    leerzeilen: usize,
    /// Wie viele Blöcke leere Zeilen sind; auf die Grenze eines Texts rechnen sie nicht an.
    leere: usize,
    /// Nach wie vielen Blöcken zuletzt die Zeile unter einer Tabelle wegfiel.
    unter_tabelle: usize,
}

impl Aufbau {
    pub fn neu(kopf_fuss: bool) -> Aufbau { Aufbau { kopf_fuss, ..Default::default() } }

    /// Bricht ab, sobald das Dokument mehr enthält, als ein Text fassen kann.
    pub fn grenze(&self) -> Ergebnis<()> {
        if self.aus.bloecke.len() - self.leere > MAX_BLOECKE || self.text_bytes > MAX_BLOECKE_BYTES {
            return Err(Fehler::zu_gross(format!("Das Dokument ist zu lang für einen Text (höchstens {MAX_BLOECKE} Absätze).")));
        }
        Ok(())
    }

    /// Schließt ab, was noch offen ist, und nennt, was nicht mitkam.
    pub fn fertig(mut self) -> Ergebnis<Gelesen> {
        self.abschliessen();
        self.grenze()?;
        // Lieber ein langes Dokument ohne seine leeren Zeilen als gar keines.
        if self.aus.bloecke.len() > MAX_BLOECKE { self.aus.bloecke.retain(|b| b.art != "absatz" || !b.text.is_empty()); }
        if self.nicht_uebernommen > 0 { self.aus.hinweise.push(json!({ "code": "grafiken", "anzahl": self.nicht_uebernommen })); }
        if self.kopf_fuss { self.aus.hinweise.push(json!({ "code": "kopf_fuss" })); }
        Ok(self.aus)
    }

    /// Der Titel aus den Eigenschaften des Dokuments, wenn es keine Zeile im Stil „Titel“ hat.
    pub fn titel_vorschlagen(&mut self, titel: &str) {
        let t = titel.split_whitespace().collect::<Vec<_>>().join(" ");
        if self.aus.titel.is_none() && !t.is_empty() { self.aus.titel = Some(t); }
    }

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

    fn ohne_text(&mut self, art: &str) {
        self.leerzeilen_setzen();
        self.abschliessen();
        let id = self.id();
        self.aus.bloecke.push(Block { id, art: art.into(), text: String::new(), daten: None });
    }

    fn abschliessen(&mut self) {
        if let Some(s) = self.sammel.take() {
            let mut d = Map::new();
            if let Some(v) = s.von { d.insert("von".into(), json!(v)); }
            ausrichtung(&mut d, s.richtung);
            self.block("zitat", s.a, d);
        }
    }

    /// Eine neue Seite. Leere Zeilen davor sieht niemand; sie könnten nur eine leere Seite öffnen.
    pub fn umbruch(&mut self) {
        self.leerzeilen = 0;
        self.ohne_text("umbruch");
    }

    /// Die leeren Zeilen vor dem, was jetzt kommt. Sie bleiben stehen wie in Word: Mit ihnen schiebt
    /// man dort eine Überschrift auf die nächste Seite oder lässt Platz für eine Antwort.
    fn leerzeilen_setzen(&mut self) {
        let n = std::mem::take(&mut self.leerzeilen).min(LEERE_AM_STUECK).min(LEERE_INSGESAMT - self.leere);
        if n == 0 { return; }
        self.abschliessen();
        for _ in 0..n {
            let id = self.id();
            self.aus.bloecke.push(Block { id, art: "absatz".into(), text: String::new(), daten: None });
        }
        self.leere += n;
    }

    /// Eine leere Zeile. Unter einer Tabelle verlangt Word immer einen Absatz: Der erste dort zählt nicht.
    fn leerzeile(&mut self) {
        let bisher = self.aus.bloecke.len();
        let tabelle = self.sammel.is_none() && self.aus.bloecke.last().is_some_and(|b| matches!(b.art.as_str(), "tabelle" | "spalten" | "bild_text"));
        if tabelle && self.unter_tabelle != bisher { self.unter_tabelle = bisher; } else { self.leerzeilen += 1; }
    }

    /// Was am Ende eines Abschnitts übrig ist. Anders als in [`Aufbau::absatz`] ist ein leerer Rest keine leere Zeile.
    pub fn rest(&mut self, p: Absatz) { self.absatz(Absatz { teil: true, ..p }); }

    /// Die Nummer eines Bilds in [`Gelesen::bilder`]. `schluessel` nennt es im Dokument: Zeigen
    /// viele Stellen darauf, liegt es nur einmal im Speicher.
    pub fn bild(&mut self, schluessel: &str, name: &str, inhalt: impl FnOnce() -> Option<Vec<u8>>) -> Option<usize> {
        if let Some(n) = self.bild_nr.get(schluessel) { return Some(*n); }
        self.aus.bilder.push((name.to_string(), inhalt()?));
        let n = self.aus.bilder.len() - 1;
        self.bild_nr.insert(schluessel.to_string(), n);
        Some(n)
    }

    /// Ein Bild, das im Dokument nur aus seinen Bytes besteht (RTF, Word 97 bis 2003).
    pub fn bild_aus_bytes(&mut self, bytes: Vec<u8>) -> Option<usize> {
        let Some(endung) = bildendung(&bytes) else {
            self.nicht_uebernommen += 1;
            return None;
        };
        use sha2::{Digest, Sha256};
        let schluessel = hex::encode(Sha256::digest(&bytes));
        let name = format!("Bild {}.{endung}", self.aus.bilder.len() + 1);
        self.bild(&schluessel, &name, || Some(bytes))
    }

    pub fn bilder(&mut self, bilder: Vec<(usize, String)>) {
        for (n, alt) in bilder {
            self.leerzeilen_setzen();
            self.abschliessen();
            let mut d = Map::new();
            d.insert(BILD.into(), json!(n));
            alternativtext(&mut d, &alt);
            let id = self.id();
            self.aus.bloecke.push(Block { id, art: "abbildung".into(), text: String::new(), daten: Some(Value::Object(d)) });
        }
    }

    /// Ein fertiger Absatz außerhalb einer Tabelle.
    pub fn absatz(&mut self, mut p: Absatz) {
        if p.umbruch_davor { self.umbruch(); }
        let bilder = std::mem::take(&mut p.bilder);
        let art = p.art;
        // Eine nummerierte Überschrift bleibt eine Überschrift.
        let liste = p.liste.filter(|_| !matches!(art, Stilart::Titel | Stilart::Ueberschrift(_)));
        // Eine Bildunterschrift unter einem Bild ohne Text wird dessen Text.
        let unterschrift = art == Stilart::Beschriftung && self.sammel.is_none() && bilder.is_empty()
            && self.aus.bloecke.last().is_some_and(|b| b.art == "abbildung" && b.text.is_empty());
        let offenes_zitat = self.sammel.as_ref().is_some_and(|s| s.von.is_none());
        if art == Stilart::Trennlinie && p.leer() {
            self.ohne_text("trennlinie");
        } else if p.leer() {
            if bilder.is_empty() && !p.teil { self.leerzeile(); }
        } else if unterschrift {
            self.leerzeilen = 0;
            let (text, formate) = p.begrenzt();
            if let Some(Some(Value::Object(d))) = self.aus.bloecke.last_mut().map(|b| { b.text = text; b.daten.as_mut() }) {
                if !formate.is_empty() { d.insert("formate".into(), json!({ "t": formate })); }
            }
        } else if let Some(nummeriert) = liste {
            // Jeder Punkt ein Block: So führt die Schreibwerkstatt Listen. Aufeinanderfolgende
            // nummerierte Blöcke zählen dort von selbst weiter; eine leere Zeile dazwischen finge neu an.
            let weiter = |b: &Block| b.art == "liste" && b.daten.as_ref().is_some_and(|d| d["nummeriert"] == true);
            if nummeriert && self.aus.bloecke.last().is_some_and(weiter) { self.leerzeilen = 0; }
            self.leerzeilen_setzen();
            self.abschliessen();
            let mut d = Map::new();
            if nummeriert { d.insert("nummeriert".into(), json!(true)); }
            ausrichtung(&mut d, p.richtung);
            self.block("liste", p, d);
        } else if offenes_zitat && (art == Stilart::Zitatquelle || (art == Stilart::Zitat && p.richtung == Some(Richtung::Rechts) && p.text.starts_with("– "))) {
            let text = p.text.strip_prefix("– ").filter(|_| art == Stilart::Zitat).unwrap_or(&p.text);
            let von: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect();
            if let Some(s) = self.sammel.as_mut() { s.von = Some(von); }
            self.leerzeilen = 0;
        } else if art == Stilart::Zitat {
            self.sammeln(p);
        } else {
            // Der Titel steht über dem Text, was vor ihm leer war, nicht.
            if art == Stilart::Titel && self.aus.titel.is_none() && self.aus.bloecke.is_empty() && self.sammel.is_none() { self.leerzeilen = 0; }
            self.leerzeilen_setzen();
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
                    ausrichtung(&mut d, p.richtung);
                    self.block("ueberschrift", p, d);
                }
                _ => {
                    ausrichtung(&mut d, p.richtung);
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
        // Leere Zeilen zwischen den Absätzen eines Zitats trennen nur sie.
        if passt { self.leerzeilen = 0; } else {
            self.leerzeilen_setzen();
            self.abschliessen();
            self.sammel = Some(Sammel { a: Absatz::default(), richtung: p.richtung, von: None });
        }
        if let Some(s) = self.sammel.as_mut() { s.a.anfuegen(p, "\n"); }
    }

    /// Eine fertige Tabelle und die Bilder darin.
    pub fn tabelle(&mut self, t: Tabelle, bilder: Vec<(usize, String)>) {
        // Trägt ein leerer Absatz den Umbruch vor der Tabelle (sie selbst kann in Word keinen tragen), ist er keine Zeile.
        if self.leerzeilen == 1 && self.aus.bloecke.last().is_some_and(|b| b.art == "umbruch") { self.leerzeilen = 0; }
        if t.umbruch_davor { self.umbruch(); }
        let spalten = t.zeilen.iter().map(Vec::len).max().unwrap_or(0);
        if spalten == 0 || t.zeilen.iter().flatten().all(Absatz::leer) {
            self.bilder(bilder);
            return;
        }
        self.leerzeilen_setzen();
        self.abschliessen();
        // Spalten und „Bild und Text“, wie Publisher sie schreibt: eine Zeile in ihrer Vorlage.
        if t.zeilen.len() == 1 {
            match (t.art, spalten, t.bild_spalte) {
                (Some(Tabellenart::Spalten), 2 | 3, _) => {
                    let mut zellen = t.zeilen.into_iter().flatten();
                    let links = zellen.next().unwrap_or_default();
                    let richtung = links.richtung;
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
                    ausrichtung(&mut d, richtung);
                    let id = self.id();
                    self.text_bytes += text.len();
                    self.aus.bloecke.push(Block { id, art: "spalten".into(), text, daten: Some(Value::Object(d)) });
                    self.bilder(bilder);
                    return;
                }
                (Some(Tabellenart::BildText), 2, Some(spalte)) if bilder.len() == 1 => {
                    let text = t.zeilen.into_iter().flatten().nth(1 - spalte.min(1)).unwrap_or_default();
                    let mut d = Map::new();
                    d.insert(BILD.into(), json!(bilder[0].0));
                    alternativtext(&mut d, &bilder[0].1);
                    if spalte == 1 { d.insert("bildseite".into(), json!("rechts")); }
                    ausrichtung(&mut d, text.richtung);
                    self.block("bild_text", text, d);
                    return;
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
}

/// Die Endung eines Bilds, das die Website zeigen kann, nach seinen ersten Bytes.
pub fn bildendung(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") { return Some("png"); }
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) { return Some("jpg"); }
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") { return Some("gif"); }
    (b.len() > 12 && b.starts_with(b"RIFF") && &b[8..12] == b"WEBP").then_some("webp")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zelle(t: &str) -> Absatz {
        let mut a = Absatz::default();
        a.anhaengen(t, [false; 4]);
        a
    }

    fn texte(t: &Tabelle) -> Vec<Vec<&str>> { t.zeilen.iter().map(|z| z.iter().map(|a| a.text.as_str()).collect()).collect() }

    #[test]
    fn zellen_nach_ihren_kanten() {
        // Die erste Zeile hat zwei verbundene Spalten: Die Zelle danach steht trotzdem in der dritten.
        let t = Tabelle::aus_kanten(vec![
            (vec![zelle("Breit"), zelle("Rand")], vec![4000, 6000]),
            (vec![zelle("1"), zelle("2"), zelle("3")], vec![2000, 4010, 6000]),
        ]);
        assert_eq!(texte(&t), [vec!["Breit", "", "Rand"], vec!["1", "2", "3"]]);
        // Gleich viele Zellen: eine von Hand verschobene Kante macht keine Spalte mehr.
        let t = Tabelle::aus_kanten(vec![(vec![zelle("a"), zelle("b")], vec![2000, 4000]), (vec![zelle("c"), zelle("d")], vec![2600, 4000])]);
        assert_eq!(texte(&t), [["a", "b"], ["c", "d"]]);
        // Ohne Kanten bleiben die Zellen, wie sie kommen.
        let t = Tabelle::aus_kanten(vec![(vec![zelle("a")], vec![]), (vec![zelle("b"), zelle("c")], vec![])]);
        assert_eq!(texte(&t), [vec!["a"], vec!["b", "c"]]);
    }

    #[test]
    fn zeichen_aus_symbolschriften() {
        for (schrift, code, zeichen) in [("Symbol", 0xF0B0, '°'), ("Symbol", 0xB0, '°'), ("Symbol", 0x61, 'α'), ("Symbol", 0x57, 'Ω'), ("Symbol", 0x7E, '∼'), ("Symbol", 0xB3, '≥'), ("Symbol", 0xD6, '√'), ("Symbol", 0xE5, '∑'), ("Symbol", 0xF2, '∫'), ("Wingdings", 0xF0E0, '→'), ("Wingdings", 0xFC, '✓')] {
            assert_eq!(symbol(schrift, code), Some(zeichen), "{schrift} {code:x}");
        }
        for (schrift, code) in [("Symbol", 0x60), ("Symbol", 0xFF), ("Symbol", 0x10), ("Wingdings", 0x41), ("Arial", 0x41)] { assert_eq!(symbol(schrift, code), None, "{schrift} {code:x}"); }
    }

    #[test]
    fn namen_der_vorlagen() {
        for (name, art) in [("Title", Stilart::Titel), ("heading 2", Stilart::Ueberschrift(2)), ("Heading 9", Stilart::Ueberschrift(4)), ("Quotations", Stilart::Zitat), ("Trennlinie", Stilart::Trennlinie)] {
            assert_eq!(Stilart::nach_name(name), Some(art), "{name}");
        }
        for name in ["Normal", "heading", "heading eins", ""] { assert_eq!(Stilart::nach_name(name), None, "{name}"); }
    }

    #[test]
    fn nummerierte_ueberschrift_bleibt_ueberschrift() {
        let mut a = Aufbau::default();
        a.absatz(Absatz { art: Stilart::Ueberschrift(1), liste: Some(true), ..zelle("Kapitel") });
        a.absatz(Absatz { liste: Some(true), ..zelle("Punkt") });
        let arten: Vec<String> = a.fertig().unwrap().bloecke.into_iter().map(|b| b.art).collect();
        assert_eq!(arten, ["ueberschrift", "liste"]);
    }

    /// Leere Zeilen kommen mit, wie Word sie zeigt (ab 1.7.0). Bis 1.6.0 fielen sie weg, und eine mit
    /// Enter auf Seite 2 geschobene Überschrift stand nach dem Öffnen wieder auf Seite 1.
    #[test]
    fn leere_zeilen() {
        let leer = || Absatz::default();
        let kurz = |a: Aufbau| a.fertig().unwrap().bloecke.into_iter().map(|b| if b.text.is_empty() { format!("[{}]", b.art) } else { b.text }).collect::<Vec<_>>().join(" ");
        let h = |t: &str| Absatz { art: Stilart::Ueberschrift(2), ..zelle(t) };
        // Vor der Überschrift, auch im Stil einer Überschrift; am Ende des Texts zählen sie nicht.
        let mut a = Aufbau::default();
        for p in [zelle("Hinweise"), leer(), Absatz { art: Stilart::Ueberschrift(2), ..leer() }, h("Aufgabe 1"), leer(), zelle("Text"), leer(), leer()] { a.absatz(p); }
        assert_eq!(kurz(a), "Hinweise [absatz] [absatz] Aufgabe 1 [absatz] Text");
        // Über dem Titel nicht, darunter schon; ohne Titel bleiben sie.
        let mut a = Aufbau::default();
        for p in [leer(), Absatz { art: Stilart::Titel, ..zelle("Klausur") }, leer(), zelle("Text")] { a.absatz(p); }
        assert_eq!(a.aus.titel.as_deref(), Some("Klausur"));
        assert_eq!(kurz(a), "[absatz] Text");
        // Vor einer neuen Seite nicht, oben auf ihr schon. Ein Absatz, den der Umbruch zerlegt, hinterlässt keine.
        let mut a = Aufbau::default();
        for p in [zelle("Eins"), leer(), leer()] { a.absatz(p); }
        a.rest(leer());
        a.umbruch();
        a.absatz(leer().mit_eigenschaften());
        for p in [leer(), zelle("Zwei")] { a.absatz(p); }
        assert_eq!(kurz(a), "Eins [umbruch] [absatz] Zwei");
        // Die Zeile unter einer Tabelle verlangt Word selbst; erst die zweite ist eine leere Zeile.
        let tabelle = || Tabelle { zeilen: vec![vec![zelle("a"), zelle("b")]], ..Default::default() };
        let mut a = Aufbau::default();
        a.tabelle(tabelle(), vec![]);
        a.absatz(leer());
        a.tabelle(tabelle(), vec![]);
        for p in [leer(), leer(), zelle("Danach"), Absatz { umbruch_davor: true, ..leer() }] { a.absatz(p); }
        a.tabelle(tabelle(), vec![]);
        assert_eq!(kurz(a), "a\tb a\tb [absatz] Danach [umbruch] a\tb");
        // Eine nummerierte Liste zählt über sie hinweg weiter, ein Zitat bleibt eines.
        let punkt = |t: &str, n| Absatz { liste: Some(n), ..zelle(t) };
        let zitat = |t: &str| Absatz { art: Stilart::Zitat, ..zelle(t) };
        let mut a = Aufbau::default();
        for p in [punkt("1", true), leer(), punkt("2", true), leer(), punkt("A", false), leer(), punkt("B", false), leer(), zitat("x"), leer(), zitat("y"), leer(), zelle("z")] { a.absatz(p); }
        assert_eq!(kurz(a), "1 2 [absatz] A [absatz] B [absatz] x\ny [absatz] z");
        // Sehr viele füllen den Text nicht, und auf seine Grenze rechnen sie nicht an.
        let mut a = Aufbau::default();
        for _ in 0..300 { a.absatz(leer()); }
        for n in 0..MAX_BLOECKE { a.absatz(zelle("x")); if n < 2000 { a.absatz(leer()); } }
        let g = a.fertig().unwrap();
        assert_eq!((g.bloecke.len(), g.bloecke.iter().filter(|b| b.text.is_empty()).count()), (MAX_BLOECKE, 0));
        let mut a = Aufbau::default();
        for _ in 0..300 { a.absatz(leer()); }
        a.absatz(zelle("x"));
        assert_eq!(a.fertig().unwrap().bloecke.len(), LEERE_AM_STUECK + 1);
    }

    #[test]
    fn bilder_nach_ihren_bytes() {
        let mut a = Aufbau::default();
        let png = b"\x89PNG\r\n\x1a\nrest".to_vec();
        assert_eq!((a.bild_aus_bytes(png.clone()), a.bild_aus_bytes(png), a.bild_aus_bytes(b"\xd7\xcd\xc6\x9a".to_vec())), (Some(0), Some(0), None));
        let g = a.fertig().unwrap();
        assert_eq!(g.bilder.iter().map(|b| b.0.as_str()).collect::<Vec<_>>(), ["Bild 1.png"]);
        assert_eq!(g.hinweise, vec![json!({ "code": "grafiken", "anzahl": 1 })]);
    }
}
