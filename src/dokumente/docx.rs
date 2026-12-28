//! Ein Text als Word-Dokument (Office Open XML, .docx), so nah am Satz der Seitenansicht, wie
//! Word es zulässt.
//!
//! Word setzt mit eigenen Regeln; bildpunktgleich wird das Dokument dort nie. Gleich ist, was das
//! Dokument selbst festlegt: die Schrift (Source Serif 4, eingebettet), Schriftgrade, feste
//! Zeilenhöhen, Abstände, Papier, Ränder, Ausrichtung und Umbrüche. Alle Maße stehen an einer
//! Stelle, in [`satz`].
//!
//! Die Formatvorlagen heißen wie in Word (Standard, Titel, Überschrift 1–4, Zitat,
//! Listenabsatz, Beschriftung, Fußnotentext, Fußzeile), damit Word sie erkennt und das Dokument
//! sich dort bearbeiten lässt wie jedes andere; sie tragen aber Schrift, Maße und Farben der
//! Seitenansicht, keine Themenschrift und keine Farbe einer Vorlage von Word. Blöcke, die es nur
//! auf der Website gibt (Karten, Kennzahlen, Einbettung …), werden zu Absätzen mit ihrem Text.

use super::{externer_link, stuecke, xml, Bild, Bilder, Seite, Stueck};
use crate::fehler::Ergebnis;
use crate::inhalte::inline;
use crate::inhalte::texte::Block;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::fmt::Write as _;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
/// Erweiterungen ab Word 2010 (Ligaturen); ältere Programme übergehen sie (`mc:Ignorable`).
const W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";
const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
const KOPF: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

/// EMU (English Metric Units) je Twip: 914 400 je Zoll, 1440 Twips je Zoll.
const EMU_JE_TWIP: u64 = 635;

// ------------------------------------------------------------------ Satzspiegel

/// Der Schnitt einer Schrift nach seinem Gewicht: 400, 600 oder 700, wie die Seitenansicht sie
/// nennt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gewicht {
    Normal,
    Halbfett,
    Fett,
}

/// Die Ausrichtung eines Absatzes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lage {
    Links,
    Mitte,
    Rechts,
    Block,
}

/// Die Satzmaße einer Blockart; alle Längen in Punkt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mass {
    /// Kennung der Formatvorlage in Word.
    pub stil: &'static str,
    /// Schriftgrad.
    pub grad: f64,
    /// Feste Zeilenhöhe; 0 heißt: so hoch wie der Inhalt (Absätze, die ein Bild tragen, denn eine
    /// feste Höhe schnitte das Bild ab).
    pub zeile: f64,
    /// Abstand vor und nach dem Absatz (`w:before`, `w:after`). Wie in der Seitenansicht
    /// addieren sich beide mit denen der Nachbarn; dafür steht in den Einstellungen des
    /// Dokuments `doNotUseHTMLParagraphAutoSpacing` (sonst gälte zwischen zwei Absätzen nur der
    /// größere der beiden). Der Abstand davor gehört zum Block und bleibt auch oben auf der
    /// Seite; der Abstand danach fällt am Seitenende weg.
    pub davor: f64,
    pub danach: f64,
    pub gewicht: Gewicht,
    pub kursiv: bool,
    pub lage: Lage,
    /// Einzug links und rechts.
    pub links: f64,
    pub rechts: f64,
    /// Schriftfarbe (RGB, hexadezimal).
    pub farbe: &'static str,
}

/// Der Satzspiegel: **alle Maße des Word-Dokuments an einer Stelle**, in Punkt (1 pt = 20 Twips
/// = 4/3 px der Seitenansicht). Sie folgen dem Drucklayout der Schreibwerkstatt
/// (`oberflaeche/backend/app/stil/seiten-schreiben.css`, „Drucklayout“, und `docs/EDITOR.md`,
/// „Satzspiegel“). Wer dort ein Maß ändert, ändert hier dieselbe Zeile; die Formatvorlagen, die
/// Nummerierung, die Tabellen und die Fußzeile entstehen aus diesen Werten. Papierformat und
/// Ränder kommen aus [`Seite`].
pub mod satz {
    use super::Gewicht::{self, Halbfett, Normal};
    use super::Lage::{self, Links, Mitte};
    use super::Mass;

    /// Die Familien, wie sie in den Schriftdateien stehen (Namenstabelle, Eintrag 1). Für Word
    /// ist die Halbfette eine eigene Familie: Ihr „Standard“ ist der Schnitt 600.
    pub const SCHRIFT: &str = "Source Serif 4";
    pub const SCHRIFT_HALBFETT: &str = "Source Serif 4 Semibold";

    /// Farben der Seitenansicht (das Blatt ist immer weiß mit dunkler Schrift).
    pub const TEXT: &str = "1B2629";
    pub const TEXT_ZITAT: &str = "2F3D41";
    pub const TEXT_QUELLE: &str = "4A585C";
    pub const AKZENT: &str = "006B73";
    pub const KASTEN_GRUND: &str = "E6F2F2";
    pub const KASTEN_TEXT: &str = "0B3A41";
    pub const LINIE: &str = "E2E6E7";
    pub const LINIE_KOPF: &str = "5F6D71";

    #[allow(clippy::too_many_arguments)]
    const fn m(stil: &'static str, grad: f64, zeile: f64, davor: f64, danach: f64, gewicht: Gewicht, kursiv: bool, lage: Lage, links: f64, rechts: f64, farbe: &'static str) -> Mass {
        Mass { stil, grad, zeile, davor, danach, gewicht, kursiv, lage, links, rechts, farbe }
    }

    //                                      Formatvorlage     Grad  Zeile   davor danach Schnitt   kursiv Lage   links rechts Farbe
    pub const TITEL: Mass            = m("Titel",          24.0, 28.5,    0.0, 12.0, Halbfett, false, Links,  0.0, 0.0, TEXT);
    pub const UEBERSCHRIFT: [Mass; 4] = [
                                       m("berschrift1",    20.0, 26.25,  18.0,  6.0, Halbfett, false, Links,  0.0, 0.0, TEXT),
                                       m("berschrift2",    16.0, 21.0,   15.0,  4.5, Halbfett, false, Links,  0.0, 0.0, TEXT),
                                       m("berschrift3",    13.0, 18.0,   12.0,  3.0, Halbfett, false, Links,  0.0, 0.0, TEXT),
                                       m("berschrift4",    11.0, 16.5,    9.0,  3.0, Halbfett, false, Links,  0.0, 0.0, TEXT),
    ];
    pub const ABSATZ: Mass           = m("Standard",       11.0, 16.5,    0.0,  6.0, Normal,   false, Links,  0.0, 0.0, TEXT);
    /// Listen: das Zeichen am Rand, der Text um `links` eingezogen (hängender Einzug).
    pub const LISTE: Mass            = m("Listenabsatz",   11.0, 16.5,    0.0,  6.0, Normal,   false, Links, 18.0, 0.0, TEXT);
    /// Schritte und Checklisten: Nummer oder Kästchen am Rand, der Text weiter eingezogen. Ein
    /// Punkt mit einer Zeile ist so hoch wie in der Seitenansicht (27 pt, dort gibt der Kreis der
    /// Nummer die Höhe vor); mit mehr Zeilen ist er 2,25 pt höher als dort. Der Text steht
    /// 0,75 pt höher im Punkt als dort (das eine Pixel über der Zeile zählt hier zum Abstand danach).
    pub const SCHRITT: Mass          = m("Schritt",        11.0, 16.5,    0.0, 10.5, Normal,   false, Links, 28.5, 0.0, TEXT);
    pub const ZITAT: Mass            = m("Zitat",          12.0, 18.0,    9.0,  9.0, Normal,   true,  Links, 18.0, 0.0, TEXT_ZITAT);
    /// Die Quelle unter einem Zitat; das Zitat davor verliert dann seinen Abstand danach.
    pub const ZITATQUELLE: Mass      = m("Zitatquelle",     9.0, 13.5,    3.0,  9.0, Normal,   false, Links, 18.0, 0.0, TEXT_QUELLE);
    /// Der Kasten reicht über den ganzen Satzspiegel; sein Polster steht in [`KASTEN_POLSTER`].
    pub const INFOKASTEN: Mass       = m("Infokasten",     10.0, 15.0,    9.0,  9.0, Normal,   false, Links,  0.0, 0.0, KASTEN_TEXT);
    pub const TABELLE: Mass          = m("Tabelleninhalt", 10.0, 15.0,    0.0,  0.0, Normal,   false, Links,  0.0, 0.0, TEXT);
    pub const TABELLENKOPF: Mass     = m("Tabellenkopf",   10.0, 15.0,    0.0,  0.0, Halbfett, false, Links,  0.0, 0.0, TEXT);
    /// Ein Absatz, der ein Bild trägt (Zeilenhöhe nach dem Bild); folgt eine Unterschrift, verliert
    /// er seinen Abstand danach.
    pub const ABBILDUNG: Mass        = m("Abbildung",       1.0,  0.0,    9.0,  9.0, Normal,   false, Links,  0.0, 0.0, TEXT);
    pub const BILDUNTERSCHRIFT: Mass = m("Beschriftung",    9.0, 13.5,    4.5,  9.0, Normal,   true,  Links,  0.0, 0.0, TEXT_ZITAT);
    pub const FUSSNOTE: Mass         = m("Funotentext",     9.0, 13.5,    0.0,  0.0, Normal,   false, Links,  0.0, 0.0, TEXT);
    /// Die Seitenzahl in der Fußzeile; ihre Zeile steht in der Mitte des unteren Rands.
    pub const SEITENZAHL: Mass       = m("Fuzeile",         9.0, 13.5,    0.0,  0.0, Normal,   false, Mitte,  0.0, 0.0, TEXT);

    /// Polster des Infokastens: oben und unten, links und rechts.
    pub const KASTEN_POLSTER: (f64, f64) = (9.0, 12.0);
    /// Tabelle: Linie oben und unten, Linie zwischen den Zeilen, Polster der Zellen (oben und
    /// unten, links und rechts), Abstand vor und nach der Tabelle.
    pub const TABELLE_LINIE_AUSSEN: f64 = 1.5;
    pub const TABELLE_LINIE_INNEN: f64 = 0.75;
    pub const TABELLE_POLSTER: (f64, f64) = (4.5, 6.0);
    pub const TABELLE_ABSTAND: (f64, f64) = (9.0, 9.0);
    /// Spalten nebeneinander (gleich breit): Abstand zwischen den Spalten.
    pub const SPALTEN_ABSTAND: f64 = 18.0;
    /// Bild und Text nebeneinander: Anteile von Bild und Text an der Breite, Abstand dazwischen.
    pub const BILD_TEXT_ANTEILE: (f64, f64) = (0.9, 1.1);
    pub const BILD_TEXT_ABSTAND: f64 = 15.0;
    /// Trennlinie: Stärke und Abstand davor und danach.
    pub const TRENNLINIE: (f64, f64) = (0.75, 9.0);
    /// Schritte und Checklisten als Block: Abstand vor dem ersten und nach dem letzten Punkt
    /// (zusätzlich zu den Abständen der Punkte).
    pub const LISTENBLOCK_ABSTAND: f64 = 9.0;
    /// Die Zeichen der Checkliste (beide gibt es in Source Serif 4) und der Aufzählung.
    pub const KAESTCHEN_LEER: &str = "\u{2610}";
    pub const KAESTCHEN_AN: &str = "\u{2611}";
    pub const AUFZAEHLUNG: &str = "\u{2022}";
    /// Bilder stehen in ihrer natürlichen Größe (96 Pixel je Zoll), höchstens so breit wie der Satz
    /// oder ihre Spalte und so hoch wie hier (`BILD_HOEHE` in der Oberfläche, 345 Pixel).
    pub const BILDHOEHE: f64 = 258.75;
    /// Schusterjungen und Hurenkinder vermeiden (in der Seitenansicht `orphans: 2; widows: 2`).
    pub const ZWEI_ZEILEN_ZUSAMMEN: bool = true;
}

/// Punkt in Twips (Zwanzigstel).
fn tw(pt: f64) -> i64 { (pt * 20.0).round() as i64 }

/// Punkt in halben Punkt (`w:sz`).
fn halbe(pt: f64) -> i64 { (pt * 2.0).round() as i64 }

/// Punkt in Achtelpunkt (Linienstärke `w:sz` eines Rahmens).
fn achtel(pt: f64) -> i64 { (pt * 8.0).round() as i64 }

impl Lage {
    fn jc(self) -> &'static str {
        match self { Lage::Links => "left", Lage::Mitte => "center", Lage::Rechts => "right", Lage::Block => "both" }
    }
}

impl Mass {
    fn familie(&self) -> &'static str { if self.gewicht == Gewicht::Halbfett { satz::SCHRIFT_HALBFETT } else { satz::SCHRIFT } }

    /// Abstände und Zeilenhöhe als `w:spacing`.
    fn abstand(&self) -> String {
        let zeile = if self.zeile > 0.0 { format!("w:line=\"{}\" w:lineRule=\"exact\"", tw(self.zeile)) } else { "w:line=\"240\" w:lineRule=\"auto\"".to_string() };
        format!("<w:spacing w:before=\"{}\" w:after=\"{}\" {zeile}/>", tw(self.davor), tw(self.danach))
    }

    /// Die Absatzmaße einer Formatvorlage; `vor` und `nach` sind weitere Eigenschaften an ihrer
    /// Stelle im Schema (vor den Abständen, nach der Ausrichtung).
    fn ppr(&self, vor: &str, einzug: &str, nach: &str) -> String {
        let einzug = if einzug.is_empty() { format!("<w:ind w:left=\"{}\" w:right=\"{}\"/>", tw(self.links), tw(self.rechts)) } else { einzug.to_string() };
        format!("<w:pPr>{vor}{}{einzug}<w:jc w:val=\"{}\"/>{nach}</w:pPr>", self.abstand(), self.lage.jc())
    }

    /// Die Zeichenmaße einer Formatvorlage: Schrift, Schnitt, Farbe, Grad.
    fn rpr(&self) -> String {
        let an = |x: bool| if x { "" } else { " w:val=\"0\"" };
        let (fett, kursiv) = (an(self.gewicht == Gewicht::Fett), an(self.kursiv));
        format!("<w:rPr>{}<w:b{fett}/><w:bCs{fett}/><w:i{kursiv}/><w:iCs{kursiv}/><w:color w:val=\"{}\"/><w:sz w:val=\"{g}\"/><w:szCs w:val=\"{g}\"/></w:rPr>", schrift(self.familie()), self.farbe, g = halbe(self.grad))
    }
}

/// `w:rFonts` für alle vier Schriftbereiche: Keine Themenschrift, kein Ersatz für andere Schriften.
fn schrift(familie: &str) -> String {
    format!("<w:rFonts w:ascii=\"{familie}\" w:hAnsi=\"{familie}\" w:eastAsia=\"{familie}\" w:cs=\"{familie}\"/>")
}

// ------------------------------------------------------------------ Schrift

/// Ein Schnitt von Source Serif 4, wie Adobe ihn ausliefert (unverändert, OFL-1.1;
/// `oberflaeche/gemeinsam/schriften/dokument/`), mit dem Schlüssel, unter dem er im Dokument liegt.
struct Schnitt {
    datei: &'static [u8],
    /// Der Schlüssel der Verschleierung (`w:fontKey`). Fest je Datei: Dasselbe Dokument ergibt
    /// dieselben Bytes.
    schluessel: &'static str,
    familie: &'static str,
    /// Wie Word den Schnitt in seiner Familie nennt: `embedRegular`, `embedBold`, `embedItalic`,
    /// `embedBoldItalic`.
    einbettung: &'static str,
}

/// Die Schnitte in fester Reihenfolge: 400, 400 kursiv, 700, 700 kursiv, 600, 600 kursiv.
const SCHNITTE: [Schnitt; 6] = [
    Schnitt { datei: include_bytes!("../../oberflaeche/gemeinsam/schriften/dokument/SourceSerif4-Regular.ttf"), schluessel: "{8D05F6E6-FBF2-419E-9292-E2EB5186AF00}", familie: satz::SCHRIFT, einbettung: "embedRegular" },
    Schnitt { datei: include_bytes!("../../oberflaeche/gemeinsam/schriften/dokument/SourceSerif4-It.ttf"), schluessel: "{52FBAB03-71B3-468F-8A86-7BCB42E84FDF}", familie: satz::SCHRIFT, einbettung: "embedItalic" },
    Schnitt { datei: include_bytes!("../../oberflaeche/gemeinsam/schriften/dokument/SourceSerif4-Bold.ttf"), schluessel: "{893F8278-1CA4-4051-B284-50501EFE3F9C}", familie: satz::SCHRIFT, einbettung: "embedBold" },
    Schnitt { datei: include_bytes!("../../oberflaeche/gemeinsam/schriften/dokument/SourceSerif4-BoldIt.ttf"), schluessel: "{1100AE34-85EA-425D-A4F8-31A030D43A27}", familie: satz::SCHRIFT, einbettung: "embedBoldItalic" },
    Schnitt { datei: include_bytes!("../../oberflaeche/gemeinsam/schriften/dokument/SourceSerif4-Semibold.ttf"), schluessel: "{64E3D4B3-D580-417E-BCBC-07949A93AAA2}", familie: satz::SCHRIFT_HALBFETT, einbettung: "embedRegular" },
    Schnitt { datei: include_bytes!("../../oberflaeche/gemeinsam/schriften/dokument/SourceSerif4-SemiboldIt.ttf"), schluessel: "{AB74417F-C0EA-42DE-AC02-3A0D73ED6A45}", familie: satz::SCHRIFT_HALBFETT, einbettung: "embedItalic" },
];

/// Die Nummer des Schnitts in [`SCHNITTE`].
fn schnitt_nr(gewicht: Gewicht, kursiv: bool) -> usize {
    let gerade = match gewicht { Gewicht::Normal => 0, Gewicht::Fett => 2, Gewicht::Halbfett => 4 };
    gerade + usize::from(kursiv)
}

/// Eine Schriftdatei, wie Word sie einbettet (ECMA-376 Teil 4, 17.8.1): Die ersten 32 Bytes sind
/// mit dem Schlüssel verknüpft (XOR), dessen 16 Bytes in umgekehrter Reihenfolge seiner
/// Schreibweise, zweimal hintereinander. Das ist keine Verschlüsselung, nur die Form, in der Word
/// eingebettete Schriften erwartet; dieselbe Rechnung macht sie wieder lesbar.
fn verschleiert(datei: &[u8], schluessel: &str) -> Vec<u8> {
    let ziffern: Vec<u8> = schluessel.bytes().filter_map(|b| (b as char).to_digit(16).map(|z| z as u8)).collect();
    let bytes: Vec<u8> = ziffern.as_chunks::<2>().0.iter().map(|z| (z[0] << 4) | z[1]).rev().collect();
    let mut aus = datei.to_vec();
    if bytes.len() == 16 {
        for (i, b) in aus.iter_mut().take(32).enumerate() { *b ^= bytes[i % 16]; }
    }
    aus
}

// ------------------------------------------------------------------ Aufbau

/// Die Arten von Listen (abstrakte Nummerierungen in `numbering.xml`, in dieser Reihenfolge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Liste {
    Aufzaehlung,
    Nummern,
    Schritte,
    KaestchenLeer,
    KaestchenAn,
}

impl Liste {
    const ALLE: [Liste; 5] = [Liste::Aufzaehlung, Liste::Nummern, Liste::Schritte, Liste::KaestchenLeer, Liste::KaestchenAn];

    /// Die Maße ihrer Punkte.
    fn mass(self) -> Mass {
        match self { Liste::Aufzaehlung | Liste::Nummern => satz::LISTE, _ => satz::SCHRITT }
    }
}

/// Ein Absatz, bevor er XML wird.
struct Absatz {
    m: Mass,
    /// Eine andere Ausrichtung als die der Blockart.
    lage: Option<Lage>,
    /// Punkt der Liste mit dieser Nummer (`numId`).
    num: Option<usize>,
    /// Bleibt mit dem folgenden Absatz auf einer Seite.
    halten: bool,
    /// Beginnt eine neue Seite.
    umbruch: bool,
    davor: f64,
    danach: f64,
    /// Die Läufe.
    inhalt: String,
}

impl Absatz {
    fn neu(m: Mass, inhalt: String) -> Absatz {
        Absatz { m, lage: None, num: None, halten: false, umbruch: false, davor: m.davor, danach: m.danach, inhalt }
    }

    fn lage(mut self, l: Option<Lage>) -> Absatz { self.lage = l; self }

    fn num(mut self, n: usize) -> Absatz { self.num = Some(n); self }

    fn halten(mut self, an: bool) -> Absatz { self.halten = an; self }

    fn abstand(mut self, davor: f64, danach: f64) -> Absatz { self.davor = davor; self.danach = danach; self }

    /// Der Absatz als XML. Geschrieben wird nur, was von seiner Formatvorlage abweicht, in der
    /// Reihenfolge des Schemas (Word nimmt es damit genau).
    fn xml(&self) -> String {
        let mut p = String::new();
        if self.m.stil != satz::ABSATZ.stil { let _ = write!(p, "<w:pStyle w:val=\"{}\"/>", self.m.stil); }
        if self.halten { p.push_str("<w:keepNext/>"); }
        if self.umbruch { p.push_str("<w:pageBreakBefore/>"); }
        if let Some(n) = self.num { let _ = write!(p, "<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"{n}\"/></w:numPr>"); }
        let (davor, danach) = (tw(self.davor), tw(self.danach));
        match (davor != tw(self.m.davor), danach != tw(self.m.danach)) {
            (true, true) => { let _ = write!(p, "<w:spacing w:before=\"{davor}\" w:after=\"{danach}\"/>"); }
            (true, false) => { let _ = write!(p, "<w:spacing w:before=\"{davor}\"/>"); }
            (false, true) => { let _ = write!(p, "<w:spacing w:after=\"{danach}\"/>"); }
            (false, false) => {}
        }
        if let Some(l) = self.lage.filter(|l| *l != self.m.lage) { let _ = write!(p, "<w:jc w:val=\"{}\"/>", l.jc()); }
        if p.is_empty() { format!("<w:p>{}</w:p>", self.inhalt) } else { format!("<w:p><w:pPr>{p}</w:pPr>{}</w:p>", self.inhalt) }
    }
}

/// Ein Teil des Textkörpers.
enum Teil {
    Absatz(Absatz),
    /// Eine Tabelle (fertiges XML) mit dem Abstand davor und danach in Punkt.
    Tabelle(String, f64, f64),
    /// Ein Absatz von einem Punkt Höhe ohne Inhalt, wo Word einen Absatz verlangt: zwischen zwei
    /// Tabellen (sonst macht Word eine daraus), nach einer Tabelle am Ende und vor einer Tabelle,
    /// die eine neue Seite beginnt (eine Tabelle kann in Word keinen Umbruch tragen). Er trägt
    /// die Abstände der Tabellen um ihn.
    Trenner { davor: f64, danach: f64, umbruch: bool },
}

/// Höhe eines [`Teil::Trenner`] in Punkt: die kleinste Zeile, die Word setzt.
const TRENNER_HOEHE: f64 = 1.0;

/// Die Teile als XML, mit den Abständen zwischen ihnen. Eine Tabelle kennt in Word keinen Abstand
/// davor und danach: Den tragen die Absätze um sie herum. Steht dort keiner, übernimmt ihn ein
/// Trenner; seine eigene Höhe geht von dem Abstand ab, den er trägt.
fn zusammen(teile: Vec<Teil>) -> String {
    let mut alle: Vec<Teil> = Vec::with_capacity(teile.len() + 1);
    for t in teile {
        if matches!((alle.last(), &t), (Some(Teil::Tabelle(..)), Teil::Tabelle(..))) { alle.push(Teil::Trenner { davor: 0.0, danach: 0.0, umbruch: false }); }
        alle.push(t);
    }
    if matches!(alle.last(), Some(Teil::Tabelle(..))) { alle.push(Teil::Trenner { davor: 0.0, danach: 0.0, umbruch: false }); }
    let letzter = alle.len().saturating_sub(1);
    for i in 0..alle.len() {
        let Teil::Tabelle(_, davor, danach) = &alle[i] else { continue };
        let (davor, danach) = (*davor, *danach);
        match i.checked_sub(1).and_then(|v| alle.get_mut(v)) {
            Some(Teil::Absatz(a)) => a.danach += davor,
            Some(Teil::Trenner { danach: n, .. }) => *n += davor,
            _ => {}
        }
        match alle.get_mut(i + 1) {
            // Was eine neue Seite beginnt, steht dort oben: Der Abstand bliebe auf der alten.
            Some(Teil::Absatz(a)) if !a.umbruch => a.davor += danach,
            // Am Ende des Texts folgt nichts mehr, von dem die Tabelle Abstand hielte.
            Some(Teil::Trenner { davor: v, umbruch: false, .. }) if i + 1 < letzter => *v += danach,
            _ => {}
        }
    }
    let mut aus = String::new();
    for t in &alle {
        match t {
            Teil::Absatz(a) => aus.push_str(&a.xml()),
            Teil::Tabelle(x, _, _) => aus.push_str(x),
            Teil::Trenner { davor, danach, umbruch } => {
                let (davor, danach) = if *danach >= TRENNER_HOEHE { (*davor, danach - TRENNER_HOEHE) } else { ((davor - TRENNER_HOEHE).max(0.0), *danach) };
                let umbruch = if *umbruch { "<w:pageBreakBefore/>" } else { "" };
                let _ = write!(aus, "<w:p><w:pPr>{umbruch}<w:spacing w:before=\"{}\" w:after=\"{}\" w:line=\"{}\" w:lineRule=\"exact\"/><w:rPr><w:sz w:val=\"2\"/><w:szCs w:val=\"2\"/></w:rPr></w:pPr></w:p>", tw(davor), tw(danach), tw(TRENNER_HOEHE));
            }
        }
    }
    aus
}

struct Doc<'a> {
    teile: Vec<Teil>,
    /// Beziehungen von `document.xml`: (Kennung, Typ, Ziel, extern).
    rels: Vec<(String, &'static str, String, bool)>,
    noten: Vec<String>,
    /// Je Liste eine Nummerierung (`numId` ab 1).
    listen: Vec<Liste>,
    /// Die Liste des vorigen Blocks: Aufeinanderfolgende Listenblöcke derselben Art bilden wie in
    /// der Seitenansicht eine Liste, eine nummerierte zählt über sie hinweg weiter.
    offene_liste: Option<(bool, usize)>,
    /// Bilder in `word/media`: Name, Inhalt.
    medien: Vec<(String, &'a [u8])>,
    bild_rel: HashMap<String, String>,
    bilder: &'a Bilder,
    zeichnungen: u32,
    satzbreite: u32,
    satzhoehe: u32,
    /// Ein Seitenumbruch steht aus: Der nächste Absatz beginnt die neue Seite.
    umbruch: bool,
    /// Welche Schnitte das Dokument benutzt (wie [`SCHNITTE`]); nur sie werden eingebettet.
    benutzt: [bool; 6],
}

impl<'a> Doc<'a> {
    fn rel(&mut self, typ: &'static str, ziel: String, extern_: bool) -> String {
        let id = format!("rId{}", self.rels.len() + 10);
        self.rels.push((id.clone(), typ, ziel, extern_));
        id
    }

    /// Die Läufe eines Absatzes der Blockart `m`; Zeilenumbrüche als `<w:br/>`. `fett` setzt
    /// alles fett (Titel eines Bausteins).
    ///
    /// „Fett“ ist immer der Schnitt 700 der Grundfamilie, auch in einer halbfetten Überschrift
    /// (dort wechselt der Lauf die Familie: Die halbfette hat in Word keinen fetten Schnitt, Word
    /// würde ihn künstlich verdicken). Kursiv in einem kursiven Absatz bleibt kursiv.
    fn laeufe(&mut self, st: &[Stueck], m: &Mass, fett: bool) -> String {
        let mut aus = String::new();
        for s in st {
            match s {
                Stueck::Zeile => aus.push_str("<w:r><w:br/></w:r>"),
                Stueck::Note(t) => {
                    self.noten.push(t.clone());
                    self.benutzt[schnitt_nr(m.gewicht, m.kursiv)] = true;
                    let _ = write!(aus, "<w:r><w:rPr><w:rStyle w:val=\"Funotenzeichen\"/></w:rPr><w:footnoteReference w:id=\"{}\"/></w:r>", self.noten.len());
                }
                Stueck::Text { text, marken, link } => {
                    let mut rpr = String::new();
                    let ziel = link.as_deref().and_then(externer_link).map(str::to_string);
                    if ziel.is_some() { rpr.push_str("<w:rStyle w:val=\"Hyperlink\"/>"); }
                    let fett = (marken.fett || fett) && m.gewicht != Gewicht::Fett;
                    if fett {
                        if m.gewicht == Gewicht::Halbfett { rpr.push_str(&schrift(satz::SCHRIFT)); }
                        rpr.push_str("<w:b/><w:bCs/>");
                    }
                    if marken.kursiv && !m.kursiv { rpr.push_str("<w:i/><w:iCs/>"); }
                    if marken.durchgestrichen { rpr.push_str("<w:strike/>"); }
                    if marken.unterstrichen { rpr.push_str("<w:u w:val=\"single\"/>"); }
                    self.benutzt[schnitt_nr(if fett { Gewicht::Fett } else { m.gewicht }, marken.kursiv || m.kursiv)] = true;
                    let rpr = if rpr.is_empty() { String::new() } else { format!("<w:rPr>{rpr}</w:rPr>") };
                    let mut lauf = String::new();
                    for (i, teil) in text.split('\t').enumerate() {
                        if i > 0 { let _ = write!(lauf, "<w:r>{rpr}<w:tab/></w:r>"); }
                        if !teil.is_empty() { let _ = write!(lauf, "<w:r>{rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r>", xml(teil)); }
                    }
                    match ziel {
                        Some(z) => {
                            let id = self.rel("hyperlink", z, true);
                            let _ = write!(aus, "<w:hyperlink r:id=\"{id}\" w:history=\"1\">{lauf}</w:hyperlink>");
                        }
                        None => aus.push_str(&lauf),
                    }
                }
            }
        }
        aus
    }

    /// Ein Absatz der Blockart `m` aus den Stücken eines Felds, noch nicht im Dokument.
    fn aus(&mut self, m: Mass, st: &[Stueck]) -> Absatz {
        let inhalt = self.laeufe(st, &m, false);
        Absatz::neu(m, inhalt)
    }

    /// Hängt einen Absatz an. Steht ein Seitenumbruch aus, beginnt er die neue Seite.
    fn absatz(&mut self, mut a: Absatz) {
        a.umbruch = std::mem::take(&mut self.umbruch);
        self.teile.push(Teil::Absatz(a));
    }

    /// Ein Absatz der Blockart `m` aus den Stücken eines Felds.
    fn text(&mut self, m: Mass, st: &[Stueck]) {
        let a = self.aus(m, st);
        self.absatz(a);
    }

    /// Ein fetter Absatz, der bei dem bleibt, was folgt (Titel eines Bausteins oder Eintrags).
    fn fett(&mut self, st: &[Stueck]) {
        let l = self.laeufe(st, &satz::ABSATZ, true);
        self.absatz(Absatz::neu(satz::ABSATZ, l).halten(true));
    }

    /// Ein Bild als eigener Absatz in seiner natürlichen Größe, höchstens `breite` Twips breit und
    /// `satz::BILDHOEHE` hoch, links oder in der Ausrichtung `lage`. `davor` und `danach` sind die
    /// Abstände um das Bild; mit `halten` bleibt der Absatz bei dem, was folgt (seine Unterschrift).
    ///
    /// Die Datei liegt ungedreht im Dokument (Publisher dekodiert keine Bilder). Trägt sie eine
    /// Ausrichtung aus dem EXIF, dreht und spiegelt der Rahmen sie (`a:xfrm`): Word beachtet das
    /// EXIF beim Anzeigen nicht. Größe und Platz im Text rechnet Word wie bei jedem gedrehten
    /// Bild: `extent` ist der Rahmen vor dem Drehen, `effectExtent` der Überstand danach. Ist der
    /// Rahmen vor dem Drehen höher als das gezeigte Bild (hochkant abgelegt, quer gezeigt), hält
    /// die Zeile seine Höhe frei; die Abstände um das Bild werden kleiner, so weit sie reichen.
    #[allow(clippy::too_many_arguments)]
    fn bild(&mut self, id: &str, alt: &str, breite: i64, davor: f64, danach: f64, lage: Option<Lage>, halten: bool) -> bool {
        let Some(b) = self.bilder.get(id) else { return false };
        let rel = match self.bild_rel.get(id) {
            Some(r) => r.clone(),
            None => {
                let endung = endung(b);
                let name = format!("bild{}.{endung}", self.medien.len() + 1);
                self.medien.push((name.clone(), &b.daten));
                let r = self.rel("image", format!("media/{name}"), false);
                self.bild_rel.insert(id.to_string(), r.clone());
                r
            }
        };
        // Höchstens so hoch wie `BILDHOEHE` und wie der Satzspiegel (Querformat, kleines Papier).
        let max_b = (breite.max(1) as u64) * EMU_JE_TWIP;
        let max_h = (tw(satz::BILDHOEHE).min(i64::from(self.satzhoehe)).max(1) as u64) * EMU_JE_TWIP;
        // 96 Pixel je Zoll: 9525 EMU je Pixel. Breite und Höhe sind die des gezeigten Bilds.
        let mut cx = u64::from(b.breite.max(1)) * 9525;
        let mut cy = u64::from(b.hoehe.max(1)) * 9525;
        if cx > max_b {
            cy = (cy * max_b / cx).max(1);
            cx = max_b;
        }
        if cy > max_h {
            cx = (cx * max_h / cy).max(1);
            cy = max_h;
        }
        let (drehung, gespiegelt) = aus_exif(b.ausrichtung);
        // Der Rahmen vor dem Drehen: bei einer Vierteldrehung Breite und Höhe getauscht.
        let quer = drehung == 90 || drehung == 270;
        let (rx, ry) = if quer { (cy, cx) } else { (cx, cy) };
        let mut drehen = String::new();
        if drehung != 0 { let _ = write!(drehen, " rot=\"{}\"", drehung * 60_000); }
        if gespiegelt { drehen.push_str(" flipH=\"1\""); }
        // Der Überstand des gedrehten Bilds über seinen Rahmen: oben und unten oder links und rechts.
        let ueber = rx.abs_diff(ry) / 2;
        let (seitlich, hoch) = if !quer { (0, 0) } else if ry > rx { (ueber, 0) } else { (0, ueber) };
        self.zeichnungen += 1;
        let n = self.zeichnungen;
        let alt = xml(alt);
        let inhalt = format!(
            "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{rx}\" cy=\"{ry}\"/><wp:effectExtent l=\"{seitlich}\" t=\"{hoch}\" r=\"{seitlich}\" b=\"{hoch}\"/><wp:docPr id=\"{n}\" name=\"Bild {n}\" descr=\"{alt}\"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect=\"1\"/></wp:cNvGraphicFramePr><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{n}\" name=\"Bild {n}\" descr=\"{alt}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"{rel}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm{drehen}><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{rx}\" cy=\"{ry}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
        );
        // Was die Zeile höher ist als das gezeigte (gedrehte) Bild, geht von den Abständen wieder ab.
        let pt = |emu: u64| emu as f64 / (EMU_JE_TWIP as f64 * 20.0);
        let mehr = pt(ry.saturating_sub(cy)) / 2.0;
        self.absatz(Absatz::neu(satz::ABBILDUNG, inhalt).abstand((davor - mehr).max(0.0), (danach - mehr).max(0.0)).lage(lage).halten(halten));
        true
    }

    /// Eine Abbildung mit ihrer Unterschrift in der Ausrichtung `lage`: Bild und Unterschrift
    /// bleiben zusammen. Fehlt das Bild, bleibt die Unterschrift als Absatz.
    fn abbildung(&mut self, id: &str, alt: &str, unterschrift: &[Stueck], lage: Option<Lage>) {
        let (bild, u) = (satz::ABBILDUNG, satz::BILDUNTERSCHRIFT);
        let leer = unterschrift.is_empty();
        // Ein Bild steht links oder mittig; der Blocksatz gilt nur seiner Unterschrift.
        let mittig = lage.filter(|l| *l == Lage::Mitte);
        let gezeigt = self.bild(id, alt, i64::from(self.satzbreite), bild.davor, if leer { bild.danach } else { 0.0 }, mittig, !leer);
        if !leer {
            let a = self.aus(if gezeigt { u } else { satz::ABSATZ }, unterschrift).lage(lage);
            self.absatz(a);
        }
    }

    /// Eine neue Liste; ihre Nummer (`numId`).
    fn liste(&mut self, art: Liste) -> usize {
        self.listen.push(art);
        self.listen.len()
    }

    /// Die Liste für einen Listenblock: die des vorigen Blocks, wenn er dieselbe Art hatte.
    fn liste_fortsetzen(&mut self, nummeriert: bool) -> usize {
        match self.offene_liste {
            Some((n, num)) if n == nummeriert => num,
            _ => {
                let num = self.liste(if nummeriert { Liste::Nummern } else { Liste::Aufzaehlung });
                self.offene_liste = Some((nummeriert, num));
                num
            }
        }
    }

    /// Die Punkte eines Blocks, der als Ganzes eine Liste ist (Schritte, Checkliste, Punkte eines
    /// Angebots): jeder mit seiner Liste (`numId`), dazu der Abstand des Blocks vor dem ersten und
    /// nach dem letzten.
    fn listenblock(&mut self, punkte: Vec<(usize, Vec<Stueck>)>) {
        let letzter = punkte.len().saturating_sub(1);
        for (i, (num, st)) in punkte.into_iter().enumerate() {
            let m = self.listen.get(num.wrapping_sub(1)).map_or(satz::LISTE, |l| l.mass());
            let block = satz::LISTENBLOCK_ABSTAND;
            let a = self.aus(m, &st).num(num).abstand(m.davor + if i == 0 { block } else { 0.0 }, m.danach + if i == letzter { block } else { 0.0 });
            self.absatz(a);
        }
    }

    /// Eine Tabelle mit Linien (Block „Tabelle“): starke Linie oben und unten, feine zwischen den
    /// Zeilen, keine senkrechten; die erste Zeile ist der Kopf. Die Zellen sind fertiges XML.
    fn tabelle(&mut self, zeilen: &[Vec<String>]) {
        let spalten = zeilen.iter().map(Vec::len).max().unwrap_or(1).max(1) as u32;
        let breite = self.satzbreite / spalten;
        let (aussen, innen) = (achtel(satz::TABELLE_LINIE_AUSSEN), achtel(satz::TABELLE_LINIE_INNEN));
        let (hoch, seitlich) = (tw(satz::TABELLE_POLSTER.0), tw(satz::TABELLE_POLSTER.1));
        let mut t = format!(
            "<w:tbl><w:tblPr><w:tblW w:w=\"{}\" w:type=\"dxa\"/><w:tblBorders><w:top w:val=\"single\" w:sz=\"{aussen}\" w:space=\"0\" w:color=\"{text}\"/><w:bottom w:val=\"single\" w:sz=\"{aussen}\" w:space=\"0\" w:color=\"{text}\"/><w:insideH w:val=\"single\" w:sz=\"{innen}\" w:space=\"0\" w:color=\"{linie}\"/></w:tblBorders><w:tblLayout w:type=\"fixed\"/><w:tblCellMar><w:top w:w=\"{hoch}\" w:type=\"dxa\"/><w:left w:w=\"{seitlich}\" w:type=\"dxa\"/><w:bottom w:w=\"{hoch}\" w:type=\"dxa\"/><w:right w:w=\"{seitlich}\" w:type=\"dxa\"/></w:tblCellMar><w:tblLook w:val=\"0020\" w:firstRow=\"1\" w:lastRow=\"0\" w:firstColumn=\"0\" w:lastColumn=\"0\" w:noHBand=\"1\" w:noVBand=\"1\"/></w:tblPr><w:tblGrid>",
            breite * spalten,
            text = satz::TEXT,
            linie = satz::LINIE
        );
        for _ in 0..spalten { let _ = write!(t, "<w:gridCol w:w=\"{breite}\"/>"); }
        t.push_str("</w:tblGrid>");
        for (r, z) in zeilen.iter().enumerate() {
            // Eine Zeile bleibt auf einer Seite; der Kopf bleibt bei der ersten Zeile (seine
            // Vorlage hält ihn beim Folgenden), wiederholt sich aber nicht: wie in der Seitenansicht.
            let kopf = r == 0;
            t.push_str("<w:tr><w:trPr><w:cantSplit/></w:trPr>");
            let linie = if kopf && zeilen.len() > 1 { format!("<w:tcBorders><w:bottom w:val=\"single\" w:sz=\"{innen}\" w:space=\"0\" w:color=\"{}\"/></w:tcBorders>", satz::LINIE_KOPF) } else { String::new() };
            for c in 0..spalten as usize {
                let inhalt = z.get(c).filter(|x| !x.is_empty()).cloned().unwrap_or_else(|| "<w:p/>".into());
                let _ = write!(t, "<w:tc><w:tcPr><w:tcW w:w=\"{breite}\" w:type=\"dxa\"/>{linie}</w:tcPr>{inhalt}</w:tc>");
            }
            t.push_str("</w:tr>");
        }
        t.push_str("</w:tbl>");
        self.teile.push(Teil::Tabelle(t, satz::TABELLE_ABSTAND.0, satz::TABELLE_ABSTAND.1));
    }

    /// Die Breiten von Spalten nebeneinander in Twips: der Satzspiegel ohne die Abstände, nach
    /// `anteile` geteilt.
    fn spaltenbreiten(&self, anteile: &[f64], abstand: f64) -> Vec<i64> {
        let frei = (i64::from(self.satzbreite) - tw(abstand) * (anteile.len() as i64 - 1)).max(1) as f64;
        let summe: f64 = anteile.iter().sum();
        anteile.iter().map(|a| ((frei * a / summe) as i64).max(1)).collect()
    }

    /// Spalten nebeneinander: eine Tabelle ohne Linien in der Tabellenvorlage `stil` („Spalten“,
    /// „Bild und Text“; daran erkennt Publisher sie beim Öffnen wieder). Je Spalte ihr Inhalt
    /// (fertiges XML) und ihre Breite ([`Self::spaltenbreiten`]), dazwischen `abstand` Punkt.
    fn spalten(&mut self, stil: &str, zellen: &[(String, i64)], abstand: f64) {
        let n = zellen.len();
        let luecke = tw(abstand);
        // Jede Zelle trägt den halben Abstand zur Nachbarin als Polster; die äußeren Kanten keins.
        let masse: Vec<(i64, i64, i64)> = zellen.iter().enumerate().map(|(c, (_, text))| { let (l, r) = (if c == 0 { 0 } else { luecke / 2 }, if c + 1 == n { 0 } else { luecke - luecke / 2 }); (text + l + r, l, r) }).collect();
        let mut t = format!("<w:tbl><w:tblPr><w:tblStyle w:val=\"{stil}\"/><w:tblW w:w=\"{}\" w:type=\"dxa\"/><w:tblLayout w:type=\"fixed\"/><w:tblCellMar><w:top w:w=\"0\" w:type=\"dxa\"/><w:left w:w=\"0\" w:type=\"dxa\"/><w:bottom w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"0\" w:type=\"dxa\"/></w:tblCellMar><w:tblLook w:val=\"0000\" w:firstRow=\"0\" w:lastRow=\"0\" w:firstColumn=\"0\" w:lastColumn=\"0\" w:noHBand=\"1\" w:noVBand=\"1\"/></w:tblPr><w:tblGrid>", masse.iter().map(|m| m.0).sum::<i64>());
        for (b, _, _) in &masse { let _ = write!(t, "<w:gridCol w:w=\"{b}\"/>"); }
        t.push_str("</w:tblGrid><w:tr><w:trPr><w:cantSplit/></w:trPr>");
        for ((inhalt, _), (b, l, r)) in zellen.iter().zip(&masse) {
            let inhalt = if inhalt.is_empty() { "<w:p/>" } else { inhalt };
            let _ = write!(t, "<w:tc><w:tcPr><w:tcW w:w=\"{b}\" w:type=\"dxa\"/><w:tcMar><w:left w:w=\"{l}\" w:type=\"dxa\"/><w:right w:w=\"{r}\" w:type=\"dxa\"/></w:tcMar></w:tcPr>{inhalt}</w:tc>");
        }
        t.push_str("</w:tr></w:tbl>");
        self.teile.push(Teil::Tabelle(t, satz::TABELLE_ABSTAND.0, satz::TABELLE_ABSTAND.1));
    }

    /// Vor einer Tabelle: Folgt sie auf eine Tabelle oder beginnt sie eine neue Seite, steht ein
    /// Trenner davor. Mit seiner Höhe und seinem Abstand danach beginnt die Tabelle auf der neuen
    /// Seite dort, wo die Seitenansicht sie zeigt (unter ihrem Abstand davor).
    fn vor_tabelle(&mut self) {
        let umbruch = std::mem::take(&mut self.umbruch);
        if umbruch || matches!(self.teile.last(), Some(Teil::Tabelle(..))) {
            self.teile.push(Teil::Trenner { davor: 0.0, danach: 0.0, umbruch });
        }
    }

    /// Ein Stück Textkörper getrennt schreiben (für Tabellenzellen) und als XML zurückgeben.
    fn abseits(&mut self, f: impl FnOnce(&mut Self)) -> String {
        let vorher = std::mem::take(&mut self.teile);
        f(self);
        zusammen(std::mem::replace(&mut self.teile, vorher))
    }
}

fn endung(b: &Bild) -> &'static str {
    match b.typ { "image/png" => "png", "image/gif" => "gif", "image/webp" => "webp", _ => "jpeg" }
}

/// Was die Ausrichtung aus dem EXIF (1 bis 8) für die Anzeige verlangt: Drehung im Uhrzeigersinn
/// in Grad und, davor, eine Spiegelung an der senkrechten Achse (so liest auch DrawingML
/// `flipH` und `rot`: erst spiegeln, dann drehen).
fn aus_exif(ausrichtung: u16) -> (u32, bool) {
    match ausrichtung {
        2 => (0, true),
        3 => (180, false),
        4 => (180, true),
        5 => (270, true),
        6 => (90, false),
        7 => (90, true),
        8 => (270, false),
        _ => (0, false),
    }
}

/// Die Stücke eines Felds, an den Zeilenumbrüchen geteilt.
fn zeilen(st: Vec<Stueck>) -> Vec<Vec<Stueck>> {
    let mut aus = vec![Vec::new()];
    for s in st {
        if s == Stueck::Zeile { aus.push(Vec::new()); } else if let Some(l) = aus.last_mut() { l.push(s); }
    }
    aus
}

/// Die Ausrichtung, die ein Block wählt; ohne Angabe gilt die seiner Blockart.
fn lage(d: &Map<String, Value>) -> Option<Lage> {
    match d.get("ausrichtung").and_then(Value::as_str) {
        Some("links") => Some(Lage::Links),
        Some("zentriert") => Some(Lage::Mitte),
        Some("blocksatz") => Some(Lage::Block),
        Some("rechts") => Some(Lage::Rechts),
        _ => None,
    }
}

fn feld(text: &str, d: &Map<String, Value>, f: &str) -> Vec<Stueck> {
    stuecke(&inline::feldtext(text, d, f).unwrap_or_default(), d, f)
}

fn block(doc: &mut Doc, b: &Block) {
    let leer = Map::new();
    let d = b.daten.as_ref().and_then(Value::as_object).unwrap_or(&leer);
    let t = || feld(&b.text, d, "t");
    // Nur ein Listenblock gleich danach setzt eine Liste fort; jeder andere Block beendet sie.
    if b.art != "liste" { doc.offene_liste = None; }
    match b.art.as_str() {
        "absatz" => {
            let a = doc.aus(satz::ABSATZ, &t()).lage(lage(d));
            doc.absatz(a);
        }
        "ueberschrift" => {
            let ebene = d.get("ebene").and_then(Value::as_u64).unwrap_or(2).clamp(1, 4) as usize;
            let a = doc.aus(satz::UEBERSCHRIFT[ebene - 1], &t()).lage(lage(d));
            doc.absatz(a);
        }
        "zitat" => {
            let von = feld(&b.text, d, "q");
            let (m, q) = (satz::ZITAT, satz::ZITATQUELLE);
            // Die Quelle gehört zum Zitat: ohne dessen Abstand dazwischen, auf derselben Seite.
            let a = doc.aus(m, &t()).lage(lage(d)).abstand(m.davor, if von.is_empty() { q.danach } else { 0.0 }).halten(!von.is_empty());
            doc.absatz(a);
            if !von.is_empty() { doc.text(q, &von); }
        }
        "liste" => {
            // Ein Block ist ein Punkt; Zeilenumbrüche darin bleiben Umbrüche im Punkt.
            let nummeriert = d.get("nummeriert").and_then(Value::as_bool).unwrap_or(false);
            let num = doc.liste_fortsetzen(nummeriert);
            let a = doc.aus(satz::LISTE, &t()).num(num).lage(lage(d));
            doc.absatz(a);
        }
        "schritte" | "checkliste" => {
            let erledigt = d.get("erledigt").and_then(Value::as_array).cloned().unwrap_or_default();
            let schritte = (b.art == "schritte").then(|| doc.liste(Liste::Schritte));
            // Die Kästchen sind das Listenzeichen selbst: je eine Liste für offen und erledigt.
            let (mut offen, mut getan) = (None, None);
            let mut punkte = Vec::new();
            for (i, _) in b.text.split('\n').enumerate() {
                let st = feld(&b.text, d, &format!("s{i}"));
                if st.iter().all(|s| matches!(s, Stueck::Text { text, .. } if text.trim().is_empty())) { continue; }
                let num = match schritte {
                    Some(n) => n,
                    None if erledigt.get(i).and_then(Value::as_bool).unwrap_or(false) => *getan.get_or_insert_with(|| doc.liste(Liste::KaestchenAn)),
                    None => *offen.get_or_insert_with(|| doc.liste(Liste::KaestchenLeer)),
                };
                punkte.push((num, st));
            }
            doc.listenblock(punkte);
        }
        "infokasten" => {
            let a = doc.aus(satz::INFOKASTEN, &t()).lage(lage(d));
            doc.absatz(a);
        }
        "trennlinie" => doc.absatz(Absatz::neu(TRENNLINIE, String::new())),
        // Der Umbruch ist kein Absatz: Der nächste Absatz beginnt die neue Seite. Folgt nichts
        // mehr, entsteht auch keine leere Seite. Zwei Umbrüche nacheinander lassen wie in der
        // Seitenansicht eine Seite leer; dafür braucht Word einen Absatz.
        "umbruch" => {
            if doc.umbruch { doc.absatz(Absatz::neu(satz::ABSATZ, String::new())); }
            doc.umbruch = true;
        }
        "tabelle" => {
            if b.text.trim().is_empty() { return; }
            doc.vor_tabelle();
            let zeilen: Vec<Vec<String>> = b.text.split('\n').enumerate().map(|(r, z)| {
                (0..z.split('\t').count()).map(|c| { let st = feld(&b.text, d, &format!("c{r}_{c}")); doc.abseits(|doc| doc.text(if r == 0 { satz::TABELLENKOPF } else { satz::TABELLE }, &st)) }).collect()
            }).collect();
            doc.tabelle(&zeilen);
        }
        "spalten" => {
            let felder: &[&str] = if d.get("spalten").and_then(Value::as_u64) == Some(3) { &["t", "m", "r"] } else { &["t", "r"] };
            // Je Spalte ein Absatz ohne Abstand danach: In der Seitenansicht ist sie ein Feld.
            doc.vor_tabelle();
            let breiten = doc.spaltenbreiten(&vec![1.0; felder.len()], satz::SPALTEN_ABSTAND);
            let zellen: Vec<(String, i64)> = felder.iter().zip(breiten).map(|(f, breite)| {
                let st = feld(&b.text, d, f);
                (doc.abseits(|doc| { let a = doc.aus(satz::ABSATZ, &st).lage(lage(d)).abstand(0.0, 0.0); doc.absatz(a) }), breite)
            }).collect();
            doc.spalten("Spalten", &zellen, satz::SPALTEN_ABSTAND);
        }
        "abbildung" => {
            let id = d.get("medien").and_then(Value::as_str).unwrap_or("");
            doc.abbildung(id, d.get("alt").and_then(Value::as_str).unwrap_or(""), &t(), lage(d));
        }
        "bild_text" => {
            // Bild und Text nebeneinander, das Bild links oder (`bildseite`) rechts. Ohne Bild
            // bleibt der Text ein Absatz mit dem Abstand des Blocks.
            let id = d.get("medien").and_then(Value::as_str).unwrap_or("");
            let alt = d.get("alt").and_then(Value::as_str).unwrap_or("");
            let st = t();
            let (anteile, abstand) = (satz::BILD_TEXT_ANTEILE, satz::BILD_TEXT_ABSTAND);
            let breiten = doc.spaltenbreiten(&[anteile.0, anteile.1], abstand);
            if !doc.bilder.contains_key(id) {
                if !st.is_empty() {
                    let a = doc.aus(satz::ABSATZ, &st).lage(lage(d)).abstand(satz::TABELLE_ABSTAND.0, satz::TABELLE_ABSTAND.1);
                    doc.absatz(a);
                }
                return;
            }
            doc.vor_tabelle();
            let rechts = d.get("bildseite").and_then(Value::as_str) == Some("rechts");
            let text = |doc: &mut Doc| doc.abseits(|doc| { let a = doc.aus(satz::ABSATZ, &st).lage(lage(d)).abstand(0.0, 0.0); doc.absatz(a) });
            let bild = |doc: &mut Doc| doc.abseits(|doc| { doc.bild(id, alt, breiten[0], 0.0, 0.0, rechts.then_some(Lage::Rechts), false); });
            // In der Reihenfolge der Zellen: Ein ausstehender Seitenumbruch gehört in die erste.
            let zellen = if rechts { let t = text(doc); vec![(t, breiten[1]), (bild(doc), breiten[0])] } else { let b = bild(doc); vec![(b, breiten[0]), (text(doc), breiten[1])] };
            doc.spalten("BildundText", &zellen, abstand);
        }
        "galerie" => {
            for (i, x) in d.get("bilder").and_then(Value::as_array).into_iter().flatten().enumerate() {
                let id = x.get("medien").and_then(Value::as_str).unwrap_or("");
                let alt = x.get("alt").and_then(Value::as_str).unwrap_or("");
                doc.abbildung(id, alt, &feld(&b.text, d, &format!("p{i}_u")), None);
            }
        }
        _ => {
            // Bausteine der Website: Titel fett, dann jedes Feld als Absatz.
            if let Some(titel) = d.get("titel").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
                if b.art != "einbettung" { doc.fett(&klar(titel.trim(), None).concat()); }
            }
            for f in inline::lesefelder(&b.art, &b.text, &Value::Object(d.clone())) {
                let st = feld(&b.text, d, &f);
                if st.is_empty() { continue; }
                let fett = ["_titel", "_frage", "_wert", "_zeit"].iter().any(|e| f.ends_with(e));
                for z in zeilen(st) {
                    if fett { doc.fett(&z) } else { doc.text(satz::ABSATZ, &z) }
                }
            }
            if let Some(s) = d.get("cta").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
                doc.text(satz::ABSATZ, &[Stueck::Text { text: s.trim().into(), marken: Default::default(), link: d.get("link").and_then(Value::as_str).map(str::to_string) }]);
            }
            baukasten(doc, b, d);
            if b.art == "einbettung" {
                if let Some(a) = d.get("adresse").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                    let titel = d.get("titel").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(a);
                    doc.text(satz::ABSATZ, &[Stueck::Text { text: titel.into(), marken: Default::default(), link: Some(a.into()) }]);
                }
            }
        }
    }
}

/// Die Trennlinie: ein Absatz von einem Punkt Höhe mit einer Linie darüber. Seine Abstände
/// ergeben mit Linie und Höhe den Platz der Seitenansicht ([`satz::TRENNLINIE`]).
const TRENNLINIE: Mass = Mass { stil: "Trennlinie", grad: 1.0, zeile: TRENNER_HOEHE, davor: satz::TRENNLINIE.1, danach: satz::TRENNLINIE.1 - TRENNER_HOEHE, ..satz::ABSATZ };

/// Ein reiner Text (ohne Zeichenformate) als Zeilen, wahlweise als Link.
fn klar(text: &str, link: Option<&str>) -> Vec<Vec<Stueck>> {
    text.split('\n').map(|z| vec![Stueck::Text { text: z.to_string(), marken: Default::default(), link: link.map(str::to_string) }]).collect()
}

/// Die Einträge von Stimmen, Personen und Angeboten (`klartext::baukasten_zeilen`): Namen und Titel
/// fett, Zitate im Stil „Zitat“, Punkte als Aufzählung, der Knopf als Link.
fn baukasten(doc: &mut Doc, b: &Block, d: &Map<String, Value>) {
    use crate::inhalte::klartext::{baukasten_zeilen, Zeilenart};
    let alle = baukasten_zeilen(&b.art, &Value::Object(d.clone()));
    let mut i = 0;
    while i < alle.len() {
        let z = &alle[i];
        match z.art {
            Zeilenart::Punkt => {
                let n = alle[i..].iter().take_while(|x| x.art == Zeilenart::Punkt).count();
                let num = doc.liste(Liste::Aufzaehlung);
                doc.listenblock(alle[i..i + n].iter().map(|x| (num, klar(&x.text, None).concat())).collect());
                i += n;
                continue;
            }
            Zeilenart::Titel => doc.fett(&klar(&z.text, None).concat()),
            Zeilenart::Zitat => {
                // Folgt die Quelle, gehört sie zum Zitat (wie beim Block „Zitat“).
                let quelle = alle.get(i + 1).is_some_and(|x| x.art == Zeilenart::Quelle);
                let zeilen = klar(&z.text, None);
                let letzte = zeilen.len().saturating_sub(1);
                for (k, zeile) in zeilen.iter().enumerate() {
                    let m = satz::ZITAT;
                    let a = doc.aus(m, zeile).abstand(m.davor, if quelle && k == letzte { 0.0 } else { m.danach }).halten(quelle && k == letzte);
                    doc.absatz(a);
                }
            }
            Zeilenart::Quelle => doc.text(satz::ZITATQUELLE, &klar(&z.text, None).concat()),
            Zeilenart::Text | Zeilenart::Knopf => for zeile in klar(&z.text, z.link.as_deref()) { doc.text(satz::ABSATZ, &zeile) },
        }
        i += 1;
    }
}

/// Der Text `titel` mit `bloecke` als Word-Dokument.
pub fn schreiben(titel: &str, bloecke: &[Block], bilder: &Bilder, seite: Seite) -> Ergebnis<Vec<u8>> {
    let mut doc = Doc {
        teile: Vec::new(),
        rels: Vec::new(),
        noten: Vec::new(),
        listen: Vec::new(),
        offene_liste: None,
        medien: Vec::new(),
        bild_rel: HashMap::new(),
        bilder,
        zeichnungen: 0,
        satzbreite: seite.satzbreite(),
        satzhoehe: seite.satzhoehe(),
        umbruch: false,
        // Der Grundschnitt immer: Listenzeichen, Fußnotentext und Seitenzahl stehen darin.
        benutzt: [true, false, false, false, false, false],
    };
    if !titel.trim().is_empty() {
        doc.text(satz::TITEL, &klar(titel.trim(), None).concat());
    }
    for b in bloecke { block(&mut doc, b); }
    let koerper = zusammen(std::mem::take(&mut doc.teile));
    let (breite, hoehe) = seite.masse();
    let [oben, rechts, unten, links] = seite.raender();
    let quer = if breite > hoehe { " w:orient=\"landscape\"" } else { "" };
    // Die Zeile der Seitenzahl steht in der Mitte des unteren Rands: `w:footer` ist der Abstand
    // ihrer Unterkante von der Blattkante.
    let fusszeile = if seite.seitenzahlen { "<w:footerReference w:type=\"default\" r:id=\"rId6\"/>" } else { "" };
    let fuss = if seite.seitenzahlen { ((i64::from(unten) - tw(satz::SEITENZAHL.zeile)) / 2).max(0) } else { i64::from(unten.min(708)) };
    let dokument = format!(
        "{KOPF}<w:document xmlns:w=\"{W}\" xmlns:r=\"{R}\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><w:body>{koerper}<w:sectPr>{fusszeile}<w:footnotePr><w:numFmt w:val=\"decimal\"/></w:footnotePr><w:pgSz w:w=\"{breite}\" w:h=\"{hoehe}\"{quer}/><w:pgMar w:top=\"{oben}\" w:right=\"{rechts}\" w:bottom=\"{unten}\" w:left=\"{links}\" w:header=\"{kopf}\" w:footer=\"{fuss}\" w:gutter=\"0\"/><w:cols w:space=\"708\"/></w:sectPr></w:body></w:document>",
        kopf = oben.min(708)
    );

    let mut z = super::zip::Schreiber::neu();
    let mut typen = format!("{KOPF}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Default Extension=\"jpeg\" ContentType=\"image/jpeg\"/><Default Extension=\"gif\" ContentType=\"image/gif\"/><Default Extension=\"webp\" ContentType=\"image/webp\"/><Default Extension=\"odttf\" ContentType=\"application/vnd.openxmlformats-officedocument.obfuscatedFont\"/>");
    let mut teile = vec![
        ("/word/document.xml", "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"),
        ("/word/styles.xml", "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"),
        ("/word/numbering.xml", "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"),
        ("/word/footnotes.xml", "application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml"),
        ("/word/settings.xml", "application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"),
        ("/word/fontTable.xml", "application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml"),
        ("/docProps/core.xml", "application/vnd.openxmlformats-package.core-properties+xml"),
    ];
    if seite.seitenzahlen { teile.push(("/word/footer1.xml", "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml")); }
    for (teil, typ) in teile {
        let _ = write!(typen, "<Override PartName=\"{teil}\" ContentType=\"{typ}\"/>");
    }
    typen.push_str("</Types>");
    z.datei("[Content_Types].xml", typen.as_bytes())?;
    z.datei("_rels/.rels", format!("{KOPF}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{REL}/officeDocument\" Target=\"word/document.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/></Relationships>").as_bytes())?;
    z.datei("docProps/core.xml", format!("{KOPF}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title></cp:coreProperties>", xml(titel.trim())).as_bytes())?;
    let mut rels = format!("{KOPF}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{REL}/styles\" Target=\"styles.xml\"/><Relationship Id=\"rId2\" Type=\"{REL}/numbering\" Target=\"numbering.xml\"/><Relationship Id=\"rId3\" Type=\"{REL}/footnotes\" Target=\"footnotes.xml\"/><Relationship Id=\"rId4\" Type=\"{REL}/settings\" Target=\"settings.xml\"/><Relationship Id=\"rId5\" Type=\"{REL}/fontTable\" Target=\"fontTable.xml\"/>");
    if seite.seitenzahlen { let _ = write!(rels, "<Relationship Id=\"rId6\" Type=\"{REL}/footer\" Target=\"footer1.xml\"/>"); }
    for (id, typ, ziel, extern_) in &doc.rels {
        let modus = if *extern_ { " TargetMode=\"External\"" } else { "" };
        let _ = write!(rels, "<Relationship Id=\"{id}\" Type=\"{REL}/{typ}\" Target=\"{}\"{modus}/>", xml(ziel));
    }
    rels.push_str("</Relationships>");
    z.datei("word/_rels/document.xml.rels", rels.as_bytes())?;
    z.datei("word/document.xml", dokument.as_bytes())?;
    z.datei("word/styles.xml", stile().as_bytes())?;
    // Schriften bleiben beim Speichern in Word eingebettet (`embedTrueTypeFonts`, ganz, nicht nur
    // die benutzten Zeichen); keine automatische Silbentrennung, wie in der Seitenansicht.
    // `doNotUseHTMLParagraphAutoSpacing`: Der Abstand nach einem Absatz und der vor dem nächsten
    // addieren sich, wie in der Seitenansicht. Ohne die Angabe gälte nur der größere der beiden
    // (nachgemessen mit LibreOffice 24.2: 32,98 statt 38,98 pt zwischen Absatz und Überschrift).
    z.datei("word/settings.xml", format!("{KOPF}<w:settings xmlns:w=\"{W}\"><w:embedTrueTypeFonts/><w:defaultTabStop w:val=\"708\"/><w:autoHyphenation w:val=\"0\"/><w:characterSpacingControl w:val=\"doNotCompress\"/><w:compat><w:doNotUseHTMLParagraphAutoSpacing/><w:compatSetting w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"15\"/><w:compatSetting w:name=\"overrideTableStyleFontSizeAndJustification\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"1\"/><w:compatSetting w:name=\"enableOpenTypeFeatures\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"1\"/><w:compatSetting w:name=\"doNotFlipMirrorIndents\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"1\"/></w:compat></w:settings>").as_bytes())?;
    z.datei("word/numbering.xml", nummerierung(&doc.listen).as_bytes())?;
    let trenner = "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>";
    let mut noten = format!("{KOPF}<w:footnotes xmlns:w=\"{W}\" xmlns:r=\"{R}\"><w:footnote w:type=\"separator\" w:id=\"-1\">{trenner}<w:r><w:separator/></w:r></w:p></w:footnote><w:footnote w:type=\"continuationSeparator\" w:id=\"0\">{trenner}<w:r><w:continuationSeparator/></w:r></w:p></w:footnote>");
    for (i, t) in doc.noten.iter().enumerate() {
        let _ = write!(noten, "<w:footnote w:id=\"{}\"><w:p><w:pPr><w:pStyle w:val=\"{}\"/></w:pPr><w:r><w:rPr><w:rStyle w:val=\"Funotenzeichen\"/></w:rPr><w:footnoteRef/></w:r><w:r><w:t xml:space=\"preserve\"> {}</w:t></w:r></w:p></w:footnote>", i + 1, satz::FUSSNOTE.stil, xml(t));
    }
    noten.push_str("</w:footnotes>");
    z.datei("word/footnotes.xml", noten.as_bytes())?;
    if seite.seitenzahlen {
        // Das Feld PAGE: Word setzt die Zahl jeder Seite ein; die „1“ steht, bis es das getan hat.
        z.datei("word/footer1.xml", format!("{KOPF}<w:ftr xmlns:w=\"{W}\" xmlns:r=\"{R}\"><w:p><w:pPr><w:pStyle w:val=\"{}\"/></w:pPr><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>1</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p></w:ftr>", satz::SEITENZAHL.stil).as_bytes())?;
    }
    // Die Schrift: nur die Schnitte, die das Dokument benutzt, je Familie in einem Eintrag.
    let mut tabelle = format!("{KOPF}<w:fonts xmlns:w=\"{W}\" xmlns:r=\"{R}\">");
    let mut schrift_rels = format!("{KOPF}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">");
    for familie in [satz::SCHRIFT, satz::SCHRIFT_HALBFETT] {
        let mut eintraege = String::new();
        // In der Reihenfolge des Schemas: Regular, Bold, Italic, BoldItalic.
        for einbettung in ["embedRegular", "embedBold", "embedItalic", "embedBoldItalic"] {
            let Some((nr, s)) = SCHNITTE.iter().enumerate().find(|(nr, s)| doc.benutzt[*nr] && s.familie == familie && s.einbettung == einbettung) else { continue };
            let datei = format!("fonts/font{}.odttf", nr + 1);
            z.datei(&format!("word/{datei}"), &verschleiert(s.datei, s.schluessel))?;
            let _ = write!(schrift_rels, "<Relationship Id=\"rId{}\" Type=\"{REL}/font\" Target=\"{datei}\"/>", nr + 1);
            let _ = write!(eintraege, "<w:{einbettung} r:id=\"rId{}\" w:fontKey=\"{}\"/>", nr + 1, s.schluessel);
        }
        if !eintraege.is_empty() {
            let _ = write!(tabelle, "<w:font w:name=\"{familie}\"><w:charset w:val=\"00\"/><w:family w:val=\"roman\"/><w:pitch w:val=\"variable\"/>{eintraege}</w:font>");
        }
    }
    tabelle.push_str("</w:fonts>");
    schrift_rels.push_str("</Relationships>");
    z.datei("word/fontTable.xml", tabelle.as_bytes())?;
    z.datei("word/_rels/fontTable.xml.rels", schrift_rels.as_bytes())?;
    for (name, b) in &doc.medien { z.datei(&format!("word/media/{name}"), b)?; }
    z.ende()
}

fn nummerierung(listen: &[Liste]) -> String {
    let mut aus = format!("{KOPF}<w:numbering xmlns:w=\"{W}\">");
    // Je Art eine abstrakte Nummerierung mit neun Ebenen wie in Word. Das Zeichen steht am Rand,
    // der Text hängend eingezogen; es ist immer der Grundschnitt in der Farbe des Akzents, auch
    // wenn der Punkt fett oder kursiv beginnt.
    for (abstrakt, art) in Liste::ALLE.into_iter().enumerate() {
        let einzug = tw(art.mass().links);
        let _ = write!(aus, "<w:abstractNum w:abstractNumId=\"{abstrakt}\"><w:multiLevelType w:val=\"hybridMultilevel\"/>");
        for ebene in 0..9i64 {
            let (fmt, text) = match art {
                Liste::Nummern | Liste::Schritte => ("decimal", format!("%{}.", ebene + 1)),
                Liste::Aufzaehlung => ("bullet", if ebene % 2 == 0 { satz::AUFZAEHLUNG.to_string() } else { "\u{2013}".to_string() }),
                Liste::KaestchenLeer => ("bullet", satz::KAESTCHEN_LEER.to_string()),
                Liste::KaestchenAn => ("bullet", satz::KAESTCHEN_AN.to_string()),
            };
            let _ = write!(aus, "<w:lvl w:ilvl=\"{ebene}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{fmt}\"/><w:lvlText w:val=\"{}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"{einzug}\"/></w:pPr><w:rPr>{}<w:b w:val=\"0\"/><w:bCs w:val=\"0\"/><w:i w:val=\"0\"/><w:iCs w:val=\"0\"/><w:color w:val=\"{}\"/></w:rPr></w:lvl>", xml(&text), einzug * (ebene + 1), schrift(satz::SCHRIFT), satz::AKZENT);
        }
        aus.push_str("</w:abstractNum>");
    }
    // Jede Liste zählt neu ab 1; ihre Punkte zählen fortlaufend.
    for (i, art) in listen.iter().enumerate() {
        let abstrakt = Liste::ALLE.iter().position(|a| a == art).unwrap_or(0);
        let _ = write!(aus, "<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{abstrakt}\"/><w:lvlOverride w:ilvl=\"0\"><w:startOverride w:val=\"1\"/></w:lvlOverride></w:num>", i + 1);
    }
    aus.push_str("</w:numbering>");
    aus
}

/// Die Formatvorlagen, aus [`satz`]. Die Kennungen sind die einer deutschen Word-Vorlage, die
/// Namen die eingebauten (Word zeigt sie in der Sprache des Programms).
fn stile() -> String {
    let a = satz::ABSATZ;
    // Vorgaben des Dokuments: die Maße des Absatzes. Unterschneidung und Ligaturen an, wie die
    // Web-Engine der Seitenansicht sie setzt (sonst liefen die Zeilen in Word weiter).
    let mut aus = format!(
        "{KOPF}<w:styles xmlns:w=\"{W}\" xmlns:mc=\"{MC}\" xmlns:w14=\"{W14}\" mc:Ignorable=\"w14\"><w:docDefaults><w:rPrDefault><w:rPr>{}<w:color w:val=\"{}\"/><w:kern w:val=\"2\"/><w:sz w:val=\"{g}\"/><w:szCs w:val=\"{g}\"/><w:lang w:val=\"de-DE\" w:eastAsia=\"en-US\" w:bidi=\"ar-SA\"/><w14:ligatures w14:val=\"standardContextual\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:widowControl w:val=\"{}\"/>{}</w:pPr></w:pPrDefault></w:docDefaults>\n",
        schrift(satz::SCHRIFT),
        a.farbe,
        u8::from(satz::ZWEI_ZEILEN_ZUSAMMEN),
        a.abstand(),
        g = halbe(a.grad)
    );
    // Eine Absatzvorlage. Eingebaute Namen (`name` klein geschrieben wie in Word) erkennt Word
    // als seine eigenen; alle anderen sind eigene Vorlagen dieses Dokuments.
    let mut vorlage = |m: &Mass, name: &str, kopf: &str, vor: &str, einzug: &str, nach: &str| {
        let eigen = if name.starts_with(char::is_lowercase) || m.stil == a.stil { "" } else { " w:customStyle=\"1\"" };
        let standard = if m.stil == a.stil { " w:default=\"1\"" } else { "" };
        let _ = writeln!(aus, "<w:style w:type=\"paragraph\"{standard}{eigen} w:styleId=\"{}\"><w:name w:val=\"{name}\"/>{kopf}{}{}</w:style>", m.stil, m.ppr(vor, einzug, nach), m.rpr());
    };
    let folgt = "<w:basedOn w:val=\"Standard\"/><w:next w:val=\"Standard\"/>";
    let beisammen = "<w:keepNext/><w:keepLines/>";
    vorlage(&a, "Normal", "<w:qFormat/>", "", "", "");
    vorlage(&satz::TITEL, "Title", &format!("{folgt}<w:uiPriority w:val=\"10\"/><w:qFormat/>"), beisammen, "", "");
    for (i, m) in satz::UEBERSCHRIFT.iter().enumerate() {
        vorlage(m, &format!("heading {}", i + 1), &format!("{folgt}<w:uiPriority w:val=\"9\"/><w:qFormat/>"), beisammen, "", &format!("<w:outlineLvl w:val=\"{i}\"/>"));
    }
    vorlage(&satz::ZITAT, "Quote", &format!("{folgt}<w:uiPriority w:val=\"29\"/><w:qFormat/>"), "", "", "");
    vorlage(&satz::ZITATQUELLE, "Zitatquelle", &format!("{folgt}<w:qFormat/>"), "", "", "");
    for (l, name, kopf) in [(satz::LISTE, "List Paragraph", "<w:basedOn w:val=\"Standard\"/><w:uiPriority w:val=\"34\"/><w:qFormat/>"), (satz::SCHRITT, "Schritt", "<w:basedOn w:val=\"Listenabsatz\"/><w:qFormat/>")] {
        vorlage(&l, name, kopf, "", &format!("<w:ind w:left=\"{e}\" w:right=\"{}\" w:hanging=\"{e}\"/>", tw(l.rechts), e = tw(l.links)), "");
    }
    // Der Kasten: eine Fläche über den ganzen Satzspiegel. Sein Polster ist der Abstand des
    // Rahmens vom Text (Rahmen in der Farbe der Fläche, 1 pt); der Einzug holt den Text um
    // dasselbe Maß herein, so liegt die Außenkante auf dem Rand des Satzspiegels.
    let k = satz::INFOKASTEN;
    let (hoch, seitlich) = satz::KASTEN_POLSTER;
    let rahmen = |seite: &str, polster: f64| format!("<w:{seite} w:val=\"single\" w:sz=\"8\" w:space=\"{}\" w:color=\"{}\"/>", (polster - 1.0).round().clamp(0.0, 31.0) as i64, satz::KASTEN_GRUND);
    vorlage(
        &k,
        "Infokasten",
        &format!("{folgt}<w:qFormat/>"),
        &format!("<w:keepLines/><w:pBdr>{}{}{}{}</w:pBdr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", rahmen("top", hoch), rahmen("left", seitlich), rahmen("bottom", hoch), rahmen("right", seitlich), satz::KASTEN_GRUND),
        &format!("<w:ind w:left=\"{}\" w:right=\"{}\"/>", tw(k.links + seitlich), tw(k.rechts + seitlich)),
        "",
    );
    vorlage(&satz::ABBILDUNG, "Abbildung", "<w:basedOn w:val=\"Standard\"/><w:next w:val=\"Beschriftung\"/>", "<w:keepLines/>", "", "");
    vorlage(&satz::BILDUNTERSCHRIFT, "caption", &format!("{folgt}<w:uiPriority w:val=\"35\"/><w:qFormat/>"), "<w:keepLines/>", "", "");
    vorlage(&satz::TABELLE, "Tabelleninhalt", "<w:basedOn w:val=\"Standard\"/>", "", "", "");
    vorlage(&satz::TABELLENKOPF, "Tabellenkopf", "<w:basedOn w:val=\"Tabelleninhalt\"/>", "<w:keepNext/>", "", "");
    vorlage(&TRENNLINIE, "Trennlinie", folgt, &format!("<w:pBdr><w:top w:val=\"single\" w:sz=\"{}\" w:space=\"0\" w:color=\"{}\"/></w:pBdr>", achtel(satz::TRENNLINIE.0), satz::LINIE), "", "");
    vorlage(&satz::FUSSNOTE, "footnote text", "<w:basedOn w:val=\"Standard\"/><w:uiPriority w:val=\"99\"/>", "", "", "");
    vorlage(&satz::SEITENZAHL, "footer", "<w:basedOn w:val=\"Standard\"/><w:uiPriority w:val=\"99\"/>", "", "", "");
    let _ = write!(
        aus,
        "<w:style w:type=\"character\" w:default=\"1\" w:styleId=\"Absatz-Standardschriftart\"><w:name w:val=\"Default Paragraph Font\"/><w:uiPriority w:val=\"1\"/><w:semiHidden/><w:unhideWhenUsed/></w:style>\n\
         <w:style w:type=\"table\" w:default=\"1\" w:styleId=\"NormaleTabelle\"><w:name w:val=\"Normal Table\"/><w:uiPriority w:val=\"99\"/><w:semiHidden/><w:unhideWhenUsed/><w:tblPr><w:tblInd w:w=\"0\" w:type=\"dxa\"/><w:tblCellMar><w:top w:w=\"0\" w:type=\"dxa\"/><w:left w:w=\"108\" w:type=\"dxa\"/><w:bottom w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"108\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr></w:style>\n\
         <w:style w:type=\"table\" w:customStyle=\"1\" w:styleId=\"Spalten\"><w:name w:val=\"Spalten\"/><w:basedOn w:val=\"NormaleTabelle\"/>{ohne_polster}</w:style>\n\
         <w:style w:type=\"table\" w:customStyle=\"1\" w:styleId=\"BildundText\"><w:name w:val=\"Bild und Text\"/><w:basedOn w:val=\"NormaleTabelle\"/>{ohne_polster}</w:style>\n\
         <w:style w:type=\"character\" w:styleId=\"Funotenzeichen\"><w:name w:val=\"footnote reference\"/><w:basedOn w:val=\"Absatz-Standardschriftart\"/><w:uiPriority w:val=\"99\"/><w:rPr><w:color w:val=\"{akzent}\"/><w:vertAlign w:val=\"superscript\"/></w:rPr></w:style>\n\
         <w:style w:type=\"character\" w:styleId=\"Hyperlink\"><w:name w:val=\"Hyperlink\"/><w:basedOn w:val=\"Absatz-Standardschriftart\"/><w:uiPriority w:val=\"99\"/><w:rPr><w:color w:val=\"{akzent}\"/><w:u w:val=\"single\"/></w:rPr></w:style>\n</w:styles>",
        ohne_polster = "<w:tblPr><w:tblCellMar><w:top w:w=\"0\" w:type=\"dxa\"/><w:left w:w=\"0\" w:type=\"dxa\"/><w:bottom w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"0\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr>",
        akzent = satz::AKZENT
    );
    aus
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dokumente::zip::Archiv;
    use crate::dokumente::{docx_lesen, Ausrichtung, Format, Raender};
    use quick_xml::events::Event;
    use serde_json::json;
    use sha2::{Digest, Sha256};

    fn b(art: &str, text: &str, daten: Value) -> Block {
        Block { id: String::new(), art: art.into(), text: text.into(), daten: if daten.is_null() { None } else { Some(daten) } }
    }

    /// Ein Format über dem ersten Vorkommen von `teil` in `text` (Stellen in UTF-16); eine
    /// Fußnote steht hinter `teil`.
    fn f(text: &str, teil: &str, art: &str, wert: &str) -> Value {
        let von = text.find(teil).map(|i| text[..i].encode_utf16().count()).expect("Teil im Text");
        let bis = von + teil.encode_utf16().count();
        let von = if art == "fussnote" { bis } else { von };
        if wert.is_empty() { json!({ "art": art, "von": von, "bis": bis }) } else { json!({ "art": art, "von": von, "bis": bis, "wert": wert }) }
    }

    fn entpackt(titel: &str, bloecke: &[Block], bilder: &Bilder, seite: Seite) -> Archiv {
        Archiv::lesen(&schreiben(titel, bloecke, bilder, seite).unwrap()).unwrap()
    }

    fn teil(a: &Archiv, name: &str) -> String { a.text(name).unwrap_or_else(|| panic!("{name} fehlt")) }

    /// `word/document.xml` eines Texts ohne Titel und ohne Bilder.
    fn dokument(bloecke: &[Block]) -> String { teil(&entpackt("", bloecke, &Bilder::new(), Seite::default()), "word/document.xml") }

    /// Die Absätze eines Textkörpers, jeder von `<w:p>` bis `</w:p>`.
    fn absaetze(xml: &str) -> Vec<&str> {
        xml.split("<w:p>").skip(1).map(|p| p.split("</w:p>").next().unwrap()).collect()
    }

    /// Eine Formatvorlage aus `styles.xml`.
    fn vorlage<'a>(stile: &'a str, id: &str) -> &'a str {
        let von = stile.find(&format!("w:styleId=\"{id}\"")).unwrap_or_else(|| panic!("Formatvorlage {id} fehlt"));
        &stile[von..von + stile[von..].find("</w:style>").unwrap()]
    }

    fn png(breite: u32, hoehe: u32) -> Vec<u8> {
        let bild = image::RgbImage::from_fn(breite, hoehe, |x, y| image::Rgb([(x * 255 / breite) as u8, (y * 255 / hoehe) as u8, 140]));
        let mut aus = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(bild).write_to(&mut aus, image::ImageFormat::Png).unwrap();
        aus.into_inner()
    }

    /// Ein JPEG, das mit der Ausrichtung `exif` (1 bis 8) gezeigt immer dasselbe Bild ergibt, 60 × 40
    /// Bildpunkte: oben links rot, oben rechts grün, unten links blau, unten rechts gelb. Die Datei
    /// trägt die Bildpunkte so gedreht und gespiegelt, wie eine Kamera sie mit dieser Ausrichtung
    /// ablegt, und die Ausrichtung im EXIF.
    fn jpeg_gedreht(exif: u16) -> Vec<u8> {
        use image::imageops::{flip_horizontal as spiegeln, flip_vertical, rotate180, rotate270, rotate90};
        let gezeigt = image::RgbImage::from_fn(60, 40, |x, y| image::Rgb(match (x < 30, y < 20) { (true, true) => [220, 30, 30], (false, true) => [30, 170, 60], (true, false) => [40, 60, 210], (false, false) => [240, 210, 40] }));
        // Die Umkehrung dessen, was die Anzeige mit der Datei tut.
        let abgelegt = match exif {
            2 => spiegeln(&gezeigt),
            3 => rotate180(&gezeigt),
            4 => flip_vertical(&gezeigt),
            5 => rotate270(&spiegeln(&gezeigt)),
            6 => rotate270(&gezeigt),
            7 => rotate90(&spiegeln(&gezeigt)),
            8 => rotate90(&gezeigt),
            _ => gezeigt,
        };
        let mut aus = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(abgelegt).write_to(&mut aus, image::ImageFormat::Jpeg).unwrap();
        let jpeg = aus.into_inner();
        // APP1 mit einem EXIF aus einem Eintrag: Ausrichtung (0x0112).
        let mut datei = jpeg[..2].to_vec();
        datei.extend_from_slice(&[0xFF, 0xE1, 0, 34]);
        datei.extend_from_slice(b"Exif\0\0MM\0\x2A\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01");
        datei.extend_from_slice(&[0, exif as u8, 0, 0, 0, 0, 0, 0]);
        datei.extend_from_slice(&jpeg[2..]);
        datei
    }

    fn bild(typ: &'static str, breite: u32, hoehe: u32, ausrichtung: u16, daten: Vec<u8>) -> Bild {
        Bild { typ, breite, hoehe, ausrichtung, daten }
    }

    // ---------------------------------------------------------- Schrift

    /// Was Word mit einer eingebetteten Schrift tut, um sie zu lesen (ECMA-376 Teil 4, 17.8.1),
    /// hier so geschrieben wie in LibreOffice: Die Stellen der Hexziffern im Schlüssel samt
    /// Klammern, vom letzten Byte zum ersten, verknüpft mit den ersten 32 Bytes.
    fn entschleiert(datei: &[u8], schluessel: &str) -> Vec<u8> {
        const STELLEN: [usize; 16] = [35, 33, 31, 29, 27, 25, 22, 20, 17, 15, 12, 10, 7, 5, 3, 1];
        assert_eq!(schluessel.len(), 38, "Schlüssel wie {{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}}");
        let mut aus = datei.to_vec();
        for i in 0..32 {
            let s = STELLEN[i % 16];
            aus[i] ^= u8::from_str_radix(&schluessel[s..s + 2], 16).unwrap();
        }
        aus
    }

    fn be16(b: &[u8]) -> usize { usize::from(u16::from_be_bytes([b[0], b[1]])) }

    /// Eine Tabelle einer TrueType-Datei.
    fn ttf_tabelle<'a>(ttf: &'a [u8], name: &[u8; 4]) -> &'a [u8] {
        let eintrag = (0..be16(&ttf[4..])).map(|i| &ttf[12 + 16 * i..28 + 16 * i]).find(|e| &e[..4] == name).expect("Tabelle der Schrift");
        let (von, laenge) = (u32::from_be_bytes([eintrag[8], eintrag[9], eintrag[10], eintrag[11]]) as usize, u32::from_be_bytes([eintrag[12], eintrag[13], eintrag[14], eintrag[15]]) as usize);
        &ttf[von..von + laenge]
    }

    /// Ein Eintrag der Namenstabelle (Windows, UTF-16): 1 ist die Familie, 2 der Schnitt.
    fn ttf_name(ttf: &[u8], nr: usize) -> String {
        let t = ttf_tabelle(ttf, b"name");
        let lager = be16(&t[4..]);
        let e = (0..be16(&t[2..])).map(|i| &t[6 + 12 * i..18 + 12 * i]).find(|e| be16(e) == 3 && be16(&e[6..]) == nr).expect("Name der Schrift");
        let roh = &t[lager + be16(&e[10..])..lager + be16(&e[10..]) + be16(&e[8..])];
        String::from_utf16(&roh.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()).unwrap()
    }

    /// Die eingebetteten Schriften eines Dokuments: Datei, Familie laut `fontTable.xml`, Art der
    /// Einbettung, lesbar gemachter Inhalt.
    fn schriften(a: &Archiv) -> Vec<(String, String, String, Vec<u8>)> {
        let (tabelle, rels) = (teil(a, "word/fontTable.xml"), teil(a, "word/_rels/fontTable.xml.rels"));
        let mut aus = Vec::new();
        for familie in tabelle.split("<w:font w:name=\"").skip(1) {
            let name = familie.split('"').next().unwrap().to_string();
            for e in familie.split("</w:font>").next().unwrap().split("<w:embed").skip(1) {
                let art = format!("embed{}", e.split(' ').next().unwrap());
                let rid = e.split("r:id=\"").nth(1).unwrap().split('"').next().unwrap();
                let schluessel = e.split("w:fontKey=\"").nth(1).unwrap().split('"').next().unwrap();
                let ziel = rels.split(&format!("Id=\"{rid}\"")).nth(1).unwrap_or_else(|| panic!("Beziehung {rid} fehlt")).split("Target=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
                assert!(rels.contains(&format!("<Relationship Id=\"{rid}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/font\" Target=\"{ziel}\"/>")), "{rels}");
                let datei = format!("word/{ziel}");
                aus.push((datei.clone(), name.clone(), art, entschleiert(a.dateien.get(&datei).unwrap_or_else(|| panic!("{datei} fehlt")), schluessel)));
            }
        }
        // Jede Schriftdatei im Dokument ist auch eingetragen.
        let dateien: Vec<&String> = a.dateien.keys().filter(|n| n.starts_with("word/fonts/")).collect();
        assert_eq!(dateien.len(), aus.len(), "{dateien:?}");
        assert_eq!(rels.matches("<Relationship ").count(), aus.len());
        aus.sort();
        aus
    }

    /// SHA-256 der Dateien, wie Adobe sie ausliefert (Source Serif 4, Release 4.005): Was im
    /// Dokument liegt, ist nach dem Entschleiern Byte für Byte diese Datei.
    const HERKUNFT: [(&str, &str, &str, &str); 6] = [
        ("word/fonts/font1.odttf", "Source Serif 4", "embedRegular", "e5a4ee6a3d87bb9024796be390c6771e2a0eb1883dae25effaf57ca01668e24b"),
        ("word/fonts/font2.odttf", "Source Serif 4", "embedItalic", "9d2950a8f1da66e21502c35d646a1d2148e79f9ea43fd2158cf02f5232e7f430"),
        ("word/fonts/font3.odttf", "Source Serif 4", "embedBold", "7cf4f4e1ad74f45058d5bc61716b82560442fbdcd9d3654d2dea96bf6c683d86"),
        ("word/fonts/font4.odttf", "Source Serif 4", "embedBoldItalic", "7b215b37f8873f5579f3f8d2ded3ca7c588e2f435cd996605ebfc5befe2cd5eb"),
        ("word/fonts/font5.odttf", "Source Serif 4 Semibold", "embedRegular", "36db62940cb5728b12b1802476dc7fcf4c6c519a7bdd476ba23a4e555fc4655f"),
        ("word/fonts/font6.odttf", "Source Serif 4 Semibold", "embedItalic", "d6a0a4317102a255a55850640332ba3acc7c872606a555516b4ecdb66f3c9899"),
    ];

    /// Welche Schnitte ein Dokument einbettet, als Nummern der Dateien (`fontN.odttf`).
    fn eingebettet(titel: &str, bloecke: &[Block]) -> Vec<usize> {
        let a = entpackt(titel, bloecke, &Bilder::new(), Seite::default());
        schriften(&a).iter().map(|(datei, familie, art, inhalt)| {
            let nr = HERKUNFT.iter().position(|h| h.0 == datei).unwrap_or_else(|| panic!("unerwartete Schrift {datei}"));
            assert_eq!((familie.as_str(), art.as_str()), (HERKUNFT[nr].1, HERKUNFT[nr].2));
            assert_eq!(hex::encode(Sha256::digest(inhalt)), HERKUNFT[nr].3, "{datei} ist nicht die Datei der Herkunft");
            nr + 1
        }).collect()
    }

    #[test]
    fn schrift_unveraendert_eingebettet() {
        let fett = |t: &str, arten: &[&str]| json!({ "formate": { "t": arten.iter().map(|a| f(t, t, a, "")).collect::<Vec<_>>() } });
        let alles = [
            b("absatz", "fett", fett("fett", &["fett"])),
            b("absatz", "kursiv", fett("kursiv", &["kursiv"])),
            b("absatz", "beides", fett("beides", &["fett", "kursiv"])),
            b("ueberschrift", "schräg", fett("schräg", &["kursiv"])),
        ];
        let a = entpackt("Titel", &alles, &Bilder::new(), Seite::default());
        let alle = schriften(&a);
        assert_eq!(alle.len(), 6);
        for ((datei, familie, art, inhalt), herkunft) in alle.iter().zip(HERKUNFT) {
            assert_eq!((datei.as_str(), familie.as_str(), art.as_str()), (herkunft.0, herkunft.1, herkunft.2));
            assert_eq!(hex::encode(Sha256::digest(inhalt)), herkunft.3, "{datei}");
            // Eine TrueType-Datei, die das Einbetten ohne Einschränkung erlaubt (OS/2 fsType 0), mit
            // der Familie, unter der sie im Dokument steht: Nur so findet Word sie.
            assert_eq!(&inhalt[..4], [0, 1, 0, 0]);
            assert_eq!(be16(&ttf_tabelle(inhalt, b"OS/2")[8..]), 0, "{datei}: fsType");
            assert_eq!(&ttf_name(inhalt, 1), familie, "{datei}");
            assert_eq!(ttf_name(inhalt, 2), if art.ends_with("Italic") { if art.contains("Bold") { "Bold Italic" } else { "Italic" } } else if art.contains("Bold") { "Bold" } else { "Regular" }, "{datei}");
            // Im Dokument liegt sie verschleiert: Die ersten 32 Bytes sind andere, der Rest gleich.
            let roh = &a.dateien[datei];
            assert_ne!(&roh[..32], &inhalt[..32]);
            assert_eq!(&roh[32..], &inhalt[32..]);
        }
        // Dieselben Bytes wie die Dateien im Repository (nichts wird beim Bauen verändert).
        for (s, (_, _, _, inhalt)) in SCHNITTE.iter().zip(&alle) { assert!(s.datei == inhalt.as_slice()); }
        let schluessel: std::collections::HashSet<&str> = SCHNITTE.iter().map(|s| s.schluessel).collect();
        assert_eq!(schluessel.len(), 6, "je Datei ein eigener Schlüssel");
        let typen = teil(&a, "[Content_Types].xml");
        assert!(typen.contains("<Default Extension=\"odttf\" ContentType=\"application/vnd.openxmlformats-officedocument.obfuscatedFont\"/>"));
        assert!(typen.contains("<Override PartName=\"/word/fontTable.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml\"/>"));
        assert!(teil(&a, "word/_rels/document.xml.rels").contains("relationships/fontTable\" Target=\"fontTable.xml\""));
        // Word behält die Schriften beim Speichern, und zwar ganz.
        let einstellungen = teil(&a, "word/settings.xml");
        assert!(einstellungen.contains("<w:settings xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:embedTrueTypeFonts/>"), "{einstellungen}");
        assert!(!einstellungen.contains("saveSubsetFonts"));
        // Zweimal dasselbe Dokument: dieselben Bytes.
        assert!(schreiben("Titel", &alles, &Bilder::new(), Seite::default()).unwrap() == schreiben("Titel", &alles, &Bilder::new(), Seite::default()).unwrap());
    }

    #[test]
    fn schrift_nur_benutzte_schnitte() {
        let mit = |t: &str, arten: &[&str]| json!({ "formate": { "t": arten.iter().map(|a| f(t, t, a, "")).collect::<Vec<_>>() } });
        // Der Grundschnitt immer, auch im leeren Dokument.
        assert_eq!(eingebettet("", &[]), [1]);
        assert_eq!(eingebettet("", &[b("absatz", "Nur Text", Value::Null), b("liste", "Punkt", json!({ "nummeriert": true })), b("infokasten", "Kasten", Value::Null), b("checkliste", "Offen", Value::Null)]), [1]);
        assert_eq!(eingebettet("", &[b("absatz", "fett", mit("fett", &["fett"]))]), [1, 3]);
        assert_eq!(eingebettet("", &[b("absatz", "kursiv", mit("kursiv", &["kursiv"]))]), [1, 2]);
        assert_eq!(eingebettet("", &[b("absatz", "beides", mit("beides", &["fett", "kursiv"]))]), [1, 4]);
        // Titel und Überschriften sind halbfett: eine eigene Familie.
        assert_eq!(eingebettet("Titel", &[]), [1, 5]);
        assert_eq!(eingebettet("", &[b("ueberschrift", "Kapitel", Value::Null)]), [1, 5]);
        assert_eq!(eingebettet("", &[b("ueberschrift", "schräg", mit("schräg", &["kursiv"]))]), [1, 6]);
        // Fett in einer Überschrift ist der fette Schnitt der Grundfamilie, kein verdickter halbfetter.
        assert_eq!(eingebettet("", &[b("ueberschrift", "stark", mit("stark", &["fett"]))]), [1, 3]);
        assert_eq!(eingebettet("", &[b("ueberschrift", "Erst stark", json!({ "formate": { "t": [f("Erst stark", "stark", "fett", "")] } }))]), [1, 3, 5]);
        let xml = dokument(&[b("ueberschrift", "Erst stark", json!({ "formate": { "t": [f("Erst stark", "stark", "fett", "")] } }))]);
        assert!(xml.contains("<w:r><w:t xml:space=\"preserve\">Erst </w:t></w:r><w:r><w:rPr><w:rFonts w:ascii=\"Source Serif 4\" w:hAnsi=\"Source Serif 4\" w:eastAsia=\"Source Serif 4\" w:cs=\"Source Serif 4\"/><w:b/><w:bCs/></w:rPr><w:t xml:space=\"preserve\">stark</w:t></w:r>"), "{xml}");
        // Zitat und Bildunterschrift sind kursiv; fett darin ist fett und kursiv.
        assert_eq!(eingebettet("", &[b("zitat", "Gesagt", Value::Null)]), [1, 2]);
        assert_eq!(eingebettet("", &[b("zitat", "laut", mit("laut", &["fett"]))]), [1, 4]);
        // Die erste Zeile einer Tabelle ist ihr Kopf: halbfett.
        assert_eq!(eingebettet("", &[b("tabelle", "Kopf\nZeile", Value::Null)]), [1, 5]);
        // Im leeren Dokument steht genau eine Familie mit einem Schnitt.
        let a = entpackt("", &[], &Bilder::new(), Seite::default());
        assert_eq!(teil(&a, "word/fontTable.xml"), format!("{KOPF}<w:fonts xmlns:w=\"{W}\" xmlns:r=\"{R}\"><w:font w:name=\"Source Serif 4\"><w:charset w:val=\"00\"/><w:family w:val=\"roman\"/><w:pitch w:val=\"variable\"/><w:embedRegular r:id=\"rId1\" w:fontKey=\"{{8D05F6E6-FBF2-419E-9292-E2EB5186AF00}}\"/></w:font></w:fonts>"));
    }

    // ---------------------------------------------------------- Maße

    /// Die Maße stehen als feste Zahlen in den Formatvorlagen: Schriftgrad in halben Punkt,
    /// Zeilenhöhe und Abstände in Twips. Die Zahlen hier sind die des Satzspiegels der
    /// Seitenansicht (docs/EDITOR.md); wer `satz` ändert, ändert sie mit Absicht.
    #[test]
    fn masse_in_den_formatvorlagen() {
        let a = entpackt("Titel", &[b("absatz", "Text", Value::Null)], &Bilder::new(), Seite::default());
        let stile = teil(&a, "word/styles.xml");
        let vorgaben = &stile[stile.find("<w:docDefaults>").unwrap()..stile.find("</w:docDefaults>").unwrap()];
        assert!(vorgaben.contains("<w:rPr><w:rFonts w:ascii=\"Source Serif 4\" w:hAnsi=\"Source Serif 4\" w:eastAsia=\"Source Serif 4\" w:cs=\"Source Serif 4\"/><w:color w:val=\"1B2629\"/><w:kern w:val=\"2\"/><w:sz w:val=\"22\"/><w:szCs w:val=\"22\"/>"), "{vorgaben}");
        assert!(vorgaben.contains("<w:pPr><w:widowControl w:val=\"1\"/><w:spacing w:before=\"0\" w:after=\"120\" w:line=\"330\" w:lineRule=\"exact\"/></w:pPr>"), "{vorgaben}");
        // (Kennung, Name, halbe Punkt, Zeile, davor, danach, Ausrichtung, Einzug, Familie, kursiv, Farbe)
        let erwartet = [
            ("Standard", "Normal", 22, 330, 0, 120, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4", false, "1B2629"),
            ("Titel", "Title", 48, 570, 0, 240, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4 Semibold", false, "1B2629"),
            ("berschrift1", "heading 1", 40, 525, 360, 120, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4 Semibold", false, "1B2629"),
            ("berschrift2", "heading 2", 32, 420, 300, 90, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4 Semibold", false, "1B2629"),
            ("berschrift3", "heading 3", 26, 360, 240, 60, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4 Semibold", false, "1B2629"),
            ("berschrift4", "heading 4", 22, 330, 180, 60, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4 Semibold", false, "1B2629"),
            ("Listenabsatz", "List Paragraph", 22, 330, 0, 120, "left", "<w:ind w:left=\"360\" w:right=\"0\" w:hanging=\"360\"/>", "Source Serif 4", false, "1B2629"),
            ("Schritt", "Schritt", 22, 330, 0, 210, "left", "<w:ind w:left=\"570\" w:right=\"0\" w:hanging=\"570\"/>", "Source Serif 4", false, "1B2629"),
            ("Zitat", "Quote", 24, 360, 180, 180, "left", "<w:ind w:left=\"360\" w:right=\"0\"/>", "Source Serif 4", true, "2F3D41"),
            ("Zitatquelle", "Zitatquelle", 18, 270, 60, 180, "left", "<w:ind w:left=\"360\" w:right=\"0\"/>", "Source Serif 4", false, "4A585C"),
            ("Infokasten", "Infokasten", 20, 300, 180, 180, "left", "<w:ind w:left=\"240\" w:right=\"240\"/>", "Source Serif 4", false, "0B3A41"),
            ("Tabelleninhalt", "Tabelleninhalt", 20, 300, 0, 0, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4", false, "1B2629"),
            ("Tabellenkopf", "Tabellenkopf", 20, 300, 0, 0, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4 Semibold", false, "1B2629"),
            ("Beschriftung", "caption", 18, 270, 90, 180, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4", true, "2F3D41"),
            ("Funotentext", "footnote text", 18, 270, 0, 0, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4", false, "1B2629"),
            ("Fuzeile", "footer", 18, 270, 0, 0, "center", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4", false, "1B2629"),
            ("Trennlinie", "Trennlinie", 2, 20, 180, 160, "left", "<w:ind w:left=\"0\" w:right=\"0\"/>", "Source Serif 4", false, "1B2629"),
        ];
        for (id, name, grad, zeile, davor, danach, lage, einzug, familie, kursiv, farbe) in erwartet {
            let v = vorlage(&stile, id);
            assert!(v.contains(&format!("<w:name w:val=\"{name}\"/>")), "{id}: {v}");
            assert!(v.contains(&format!("<w:spacing w:before=\"{davor}\" w:after=\"{danach}\" w:line=\"{zeile}\" w:lineRule=\"exact\"/>{einzug}<w:jc w:val=\"{lage}\"/>")), "{id}: {v}");
            let schraeg = if kursiv { "<w:i/><w:iCs/>" } else { "<w:i w:val=\"0\"/><w:iCs w:val=\"0\"/>" };
            // Keine Vorlage ist künstlich fett: Halbfett ist eine eigene Familie.
            assert!(v.contains(&format!("<w:rPr><w:rFonts w:ascii=\"{familie}\" w:hAnsi=\"{familie}\" w:eastAsia=\"{familie}\" w:cs=\"{familie}\"/><w:b w:val=\"0\"/><w:bCs w:val=\"0\"/>{schraeg}<w:color w:val=\"{farbe}\"/><w:sz w:val=\"{grad}\"/><w:szCs w:val=\"{grad}\"/></w:rPr>")), "{id}: {v}");
        }
        assert_eq!(stile.matches("<w:style w:type=\"paragraph\"").count(), erwartet.len() + 1, "jede Absatzvorlage ist geprüft (dazu die Abbildung)");
        // Der Absatz mit einem Bild ist so hoch wie das Bild.
        let v = vorlage(&stile, "Abbildung");
        assert!(v.contains("<w:spacing w:before=\"180\" w:after=\"180\" w:line=\"240\" w:lineRule=\"auto\"/><w:ind w:left=\"0\" w:right=\"0\"/><w:jc w:val=\"left\"/>"), "{v}");
        // Titel und Überschriften bleiben ganz und bei dem, was folgt; Kasten und Unterschrift bleiben ganz.
        for id in ["Titel", "berschrift1", "berschrift2", "berschrift3", "berschrift4"] { assert!(vorlage(&stile, id).contains("<w:pPr><w:keepNext/><w:keepLines/><w:spacing"), "{id}"); }
        for (i, id) in ["berschrift1", "berschrift2", "berschrift3", "berschrift4"].iter().enumerate() { assert!(vorlage(&stile, id).contains(&format!("<w:outlineLvl w:val=\"{i}\"/></w:pPr>")), "{id}"); }
        // Der Kasten: Fläche über die ganze Breite, 9 pt Polster oben und unten, 12 pt links und rechts
        // (Rahmen von 1 pt in der Farbe der Fläche, 8 und 11 pt vom Text).
        let v = vorlage(&stile, "Infokasten");
        assert!(v.contains("<w:pPr><w:keepLines/><w:pBdr><w:top w:val=\"single\" w:sz=\"8\" w:space=\"8\" w:color=\"E6F2F2\"/><w:left w:val=\"single\" w:sz=\"8\" w:space=\"11\" w:color=\"E6F2F2\"/><w:bottom w:val=\"single\" w:sz=\"8\" w:space=\"8\" w:color=\"E6F2F2\"/><w:right w:val=\"single\" w:sz=\"8\" w:space=\"11\" w:color=\"E6F2F2\"/></w:pBdr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"E6F2F2\"/><w:spacing"), "{v}");
        assert!(vorlage(&stile, "Trennlinie").contains("<w:pBdr><w:top w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"E2E6E7\"/></w:pBdr>"));
        // Keine Schrift außer der eingebetteten, keine Themenschrift, keine Themenfarbe.
        for name in ["word/styles.xml", "word/document.xml", "word/numbering.xml", "word/footnotes.xml", "word/fontTable.xml", "word/settings.xml"] {
            let x = teil(&a, name);
            for fremd in ["Theme", "theme", "Aptos", "Calibri", "Cambria", "Arial", "Times", "Symbol", "Wingdings", "Courier", "Helvetica"] { assert!(!x.contains(fremd), "{name} nennt {fremd}"); }
            for stelle in x.split("w:ascii=\"").skip(1) { assert!(stelle.starts_with("Source Serif 4\"") || stelle.starts_with("Source Serif 4 Semibold\""), "{name}: {}", &stelle[..40]); }
        }
        assert!(!a.dateien.keys().any(|n| n.contains("theme")));
        // Keine automatische Silbentrennung; Abstände zwischen Absätzen addieren sich.
        assert!(teil(&a, "word/settings.xml").contains("<w:autoHyphenation w:val=\"0\"/>"));
        assert!(teil(&a, "word/settings.xml").contains("<w:compat><w:doNotUseHTMLParagraphAutoSpacing/>"));
        // Der Text selbst trägt keine Maße: Sie kommen aus den Vorlagen.
        let xml = teil(&a, "word/document.xml");
        assert!(xml.contains("<w:body><w:p><w:pPr><w:pStyle w:val=\"Titel\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Titel</w:t></w:r></w:p><w:p><w:r><w:t xml:space=\"preserve\">Text</w:t></w:r></w:p><w:sectPr>"), "{xml}");
    }

    #[test]
    fn papier_und_raender() {
        let seite = |format, ausrichtung, raender| Seite { format, ausrichtung, raender, seitenzahlen: false };
        let abschnitt = |s: Seite| { let x = teil(&entpackt("", &[], &Bilder::new(), s), "word/document.xml"); x[x.find("<w:sectPr>").unwrap()..x.find("</w:sectPr>").unwrap()].to_string() };
        assert_eq!(abschnitt(Seite::default()), "<w:sectPr><w:footnotePr><w:numFmt w:val=\"decimal\"/></w:footnotePr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1417\" w:right=\"1417\" w:bottom=\"1134\" w:left=\"1417\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/><w:cols w:space=\"708\"/>");
        assert!(abschnitt(seite(Format::A5, Ausrichtung::Quer, Raender::Schmal)).contains("<w:pgSz w:w=\"11906\" w:h=\"8391\" w:orient=\"landscape\"/><w:pgMar w:top=\"720\" w:right=\"720\" w:bottom=\"720\" w:left=\"720\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/>"));
        assert!(abschnitt(seite(Format::Letter, Ausrichtung::Hoch, Raender::Breit)).contains("<w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"2880\" w:bottom=\"1440\" w:left=\"2880\""));
    }

    // ---------------------------------------------------------- Listen

    /// Die Nummern der Listen (`numId`) der Absätze, 0 für Absätze ohne Liste.
    fn listen(xml: &str) -> Vec<u32> {
        absaetze(xml).iter().map(|p| p.split("<w:numId w:val=\"").nth(1).map_or(0, |n| n.split('"').next().unwrap().parse().unwrap())).collect()
    }

    /// Die abstrakte Nummerierung einer Liste aus `numbering.xml`.
    fn abstrakt(nummern: &str, num: u32) -> u32 {
        let n = nummern.split(&format!("<w:num w:numId=\"{num}\">")).nth(1).unwrap_or_else(|| panic!("Liste {num} fehlt"));
        assert!(n.starts_with("<w:abstractNumId w:val=\""), "{n}");
        let n = n.split("</w:num>").next().unwrap();
        assert!(n.ends_with("<w:lvlOverride w:ilvl=\"0\"><w:startOverride w:val=\"1\"/></w:lvlOverride>"), "jede Liste beginnt bei 1: {n}");
        n.split('"').nth(1).unwrap().parse().unwrap()
    }

    #[test]
    fn listen_zaehlen_weiter() {
        let n = || json!({ "nummeriert": true });
        let bloecke = [
            b("liste", "Eins", n()),
            b("liste", "Zwei\nmit einer zweiten Zeile", n()),
            b("liste", "Drei", n()),
            b("absatz", "Dazwischen", Value::Null),
            b("liste", "Wieder eins", n()),
            b("liste", "Punkt", Value::Null),
            b("liste", "Noch ein Punkt", Value::Null),
            b("liste", "Neu gezählt", n()),
            b("ueberschrift", "Kapitel", Value::Null),
            b("liste", "Unter der Überschrift", n()),
        ];
        let a = entpackt("", &bloecke, &Bilder::new(), Seite::default());
        let (xml, nummern) = (teil(&a, "word/document.xml"), teil(&a, "word/numbering.xml"));
        // Aufeinanderfolgende Blöcke derselben Art sind eine Liste: Word zählt 1., 2., 3. Jeder
        // andere Block und der Wechsel der Art beginnen eine neue.
        assert_eq!(listen(&xml), [1, 1, 1, 0, 2, 3, 3, 4, 0, 5]);
        assert_eq!([1, 2, 3, 4, 5].map(|i| abstrakt(&nummern, i)), [1, 1, 0, 1, 1]);
        assert_eq!(nummern.matches("<w:num w:numId=").count(), 5);
        // Ein Block ist ein Punkt: Der Zeilenumbruch darin beginnt keinen neuen.
        assert_eq!(absaetze(&xml).len(), bloecke.len());
        assert!(xml.contains("<w:p><w:pPr><w:pStyle w:val=\"Listenabsatz\"/><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"1\"/></w:numPr></w:pPr><w:r><w:t xml:space=\"preserve\">Zwei</w:t></w:r><w:r><w:br/></w:r><w:r><w:t xml:space=\"preserve\">mit einer zweiten Zeile</w:t></w:r></w:p>"), "{xml}");
        // Die Zeichen: Zahl mit Punkt und Aufzählungspunkt, beide in der eingebetteten Schrift
        // (nicht Symbol oder Wingdings), am Rand; der Text 18 pt eingezogen.
        let ebene = |abstrakt: u32| { let x = nummern.split(&format!("<w:abstractNum w:abstractNumId=\"{abstrakt}\">")).nth(1).unwrap(); x[x.find("<w:lvl w:ilvl=\"0\">").unwrap()..x.find("</w:lvl>").unwrap()].to_string() };
        let zeichen = "<w:rPr><w:rFonts w:ascii=\"Source Serif 4\" w:hAnsi=\"Source Serif 4\" w:eastAsia=\"Source Serif 4\" w:cs=\"Source Serif 4\"/><w:b w:val=\"0\"/><w:bCs w:val=\"0\"/><w:i w:val=\"0\"/><w:iCs w:val=\"0\"/><w:color w:val=\"006B73\"/></w:rPr>";
        assert_eq!(ebene(0), format!("<w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"bullet\"/><w:lvlText w:val=\"\u{2022}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"360\" w:hanging=\"360\"/></w:pPr>{zeichen}"));
        assert_eq!(ebene(1), format!("<w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"%1.\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"360\" w:hanging=\"360\"/></w:pPr>{zeichen}"));
    }

    #[test]
    fn schritte_und_checkliste() {
        let bloecke = [
            b("schritte", "Mehl sieben\n\nTeig kneten", Value::Null),
            b("checkliste", "Erledigt\nOffen\nAuch erledigt", json!({ "erledigt": [true, false, true] })),
            b("schritte", "Neu", Value::Null),
        ];
        let a = entpackt("", &bloecke, &Bilder::new(), Seite::default());
        let (xml, nummern) = (teil(&a, "word/document.xml"), teil(&a, "word/numbering.xml"));
        // Leere Zeilen fallen weg; die Kästchen sind das Zeichen der Liste (offen und erledigt je eine).
        assert_eq!(listen(&xml), [1, 1, 2, 3, 2, 4]);
        assert_eq!([1, 2, 3, 4].map(|i| abstrakt(&nummern, i)), [2, 4, 3, 2]);
        let zeichen = |abstrakt: u32| { let x = nummern.split(&format!("<w:abstractNum w:abstractNumId=\"{abstrakt}\">")).nth(1).unwrap(); x.split("<w:lvlText w:val=\"").nth(1).unwrap().split('"').next().unwrap().to_string() };
        assert_eq!([zeichen(2), zeichen(3), zeichen(4)], ["%1.", "\u{2610}", "\u{2611}"]);
        assert!(nummern.split("<w:abstractNum w:abstractNumId=\"2\">").nth(1).unwrap().contains("<w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"%1.\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"570\" w:hanging=\"570\"/></w:pPr>"));
        // Die Kästchen gibt es in der eingebetteten Schrift (cmap, Format 4): kein Ersatz aus einer anderen.
        let cmap = ttf_tabelle(SCHNITTE[0].datei, b"cmap");
        let t = (0..be16(&cmap[2..])).map(|i| &cmap[4 + 8 * i..12 + 8 * i]).find(|e| be16(e) == 3 && be16(&e[2..]) == 1).map(|e| &cmap[u32::from_be_bytes([e[4], e[5], e[6], e[7]]) as usize..]).expect("cmap für Windows");
        assert_eq!(be16(t), 4);
        let n = be16(&t[6..]) / 2;
        let hat = |z: usize| (0..n).any(|i| { let (ende, anfang) = (be16(&t[14 + 2 * i..]), be16(&t[16 + 2 * n + 2 * i..])); anfang <= z && z <= ende });
        for z in [0x2610, 0x2611, 0x2022, 0x2013] { assert!(hat(z), "U+{z:04X} fehlt in der Schrift"); }
        assert!(!hat(0x2612), "die Probe unterscheidet vorhandene von fehlenden Zeichen");
        // Vor dem ersten und nach dem letzten Punkt der Abstand des Blocks (9 pt davor, 10,5 + 9 pt
        // danach); die Punkte dazwischen haben die 10,5 pt danach aus der Vorlage.
        let p: Vec<&str> = absaetze(&xml).into_iter().map(|p| &p[..p.find("</w:pPr>").unwrap()]).collect();
        let punkt = |num: u32, abstand: &str| format!("<w:pPr><w:pStyle w:val=\"Schritt\"/><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"{num}\"/></w:numPr>{abstand}");
        assert_eq!(p, [
            punkt(1, "<w:spacing w:before=\"180\"/>"),
            punkt(1, "<w:spacing w:after=\"390\"/>"),
            punkt(2, "<w:spacing w:before=\"180\"/>"),
            punkt(3, ""),
            punkt(2, "<w:spacing w:after=\"390\"/>"),
            punkt(4, "<w:spacing w:before=\"180\" w:after=\"390\"/>"),
        ]);
    }

    // ---------------------------------------------------------- Ausrichtung und Umbruch

    #[test]
    fn ausrichtung_der_absaetze() {
        let aus = |art: &str, lage: &str| b(art, "Text", if lage.is_empty() { Value::Null } else { json!({ "ausrichtung": lage }) });
        // Die Abstände davor und danach kommen aus der Vorlage: Am Absatz steht nur die Ausrichtung.
        for (art, stil) in [("absatz", ""), ("ueberschrift", "<w:pStyle w:val=\"berschrift2\"/>"), ("infokasten", "<w:pStyle w:val=\"Infokasten\"/>")] {
            let xml = dokument(&[aus(art, ""), aus(art, "links"), aus(art, "zentriert"), aus(art, "blocksatz"), aus(art, "rechts")]);
            let lauf = "<w:r><w:t xml:space=\"preserve\">Text</w:t></w:r>";
            // Links ist die Vorgabe der Vorlagen und steht nicht am Absatz.
            let p = |jc: &str| if stil.is_empty() && jc.is_empty() { lauf.to_string() } else { format!("<w:pPr>{stil}{jc}</w:pPr>{lauf}") };
            assert_eq!(absaetze(&xml), [p(""), p(""), p("<w:jc w:val=\"center\"/>"), p("<w:jc w:val=\"both\"/>"), p("<w:jc w:val=\"right\"/>")], "{art}");
        }
        // Liste, Zitat (nicht seine Quelle), Spalten und die Unterschrift einer Abbildung richten sich ebenso aus.
        let mut bilder = Bilder::new();
        bilder.insert("x".into(), bild("image/png", 40, 30, 1, png(40, 30)));
        let a = entpackt("", &[
            b("liste", "Punkt", json!({ "ausrichtung": "blocksatz" })),
            b("zitat", "Gesagt", json!({ "ausrichtung": "zentriert", "von": "Kim Beispiel" })),
            b("spalten", "Links", json!({ "ausrichtung": "zentriert", "rechts": "Rechts" })),
            b("abbildung", "Unterschrift", json!({ "ausrichtung": "zentriert", "medien": "x" })),
            b("bild_text", "Daneben", json!({ "ausrichtung": "blocksatz", "medien": "x" })),
        ], &bilder, Seite::default());
        let xml = teil(&a, "word/document.xml");
        let p = absaetze(&xml);
        assert!(p[0].starts_with("<w:pPr><w:pStyle w:val=\"Listenabsatz\"/><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"1\"/></w:numPr><w:jc w:val=\"both\"/></w:pPr>"), "{}", p[0]);
        // Folgt die Quelle, hat das Zitat keinen Abstand danach (die Quelle bringt ihre 3 pt mit).
        assert!(p[1].starts_with("<w:pPr><w:pStyle w:val=\"Zitat\"/><w:keepNext/><w:spacing w:after=\"0\"/><w:jc w:val=\"center\"/></w:pPr>"), "{}", p[1]);
        // Die Abstände der Tabellen (9 pt davor und danach) tragen die Absätze um sie herum: 9 + 9 pt.
        assert!(p[2].starts_with("<w:pPr><w:pStyle w:val=\"Zitatquelle\"/><w:spacing w:after=\"360\"/></w:pPr>"), "{}", p[2]);
        assert!(p[3].starts_with("<w:pPr><w:spacing w:after=\"0\"/><w:jc w:val=\"center\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Links"), "{}", p[3]);
        assert!(p[4].starts_with("<w:pPr><w:spacing w:after=\"0\"/><w:jc w:val=\"center\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Rechts"), "{}", p[4]);
        // Das Bild steht wie seine Unterschrift in der Mitte; davor die 9 pt des Blocks und die 9 pt nach den Spalten.
        assert!(p[5].starts_with("<w:pPr><w:pStyle w:val=\"Abbildung\"/><w:keepNext/><w:spacing w:before=\"360\" w:after=\"0\"/><w:jc w:val=\"center\"/></w:pPr>"), "{}", p[5]);
        assert!(p[6].starts_with("<w:pPr><w:pStyle w:val=\"Beschriftung\"/><w:spacing w:after=\"360\"/><w:jc w:val=\"center\"/></w:pPr>"), "{}", p[6]);
        assert!(p[8].starts_with("<w:pPr><w:spacing w:after=\"0\"/><w:jc w:val=\"both\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Daneben"), "{}", p[8]);
    }

    #[test]
    fn umbruch_ohne_leeren_absatz() {
        // Der Umbruch steht am nächsten Absatz; am Ende des Texts entsteht nichts (keine leere Seite).
        let xml = dokument(&[b("absatz", "Davor", Value::Null), b("umbruch", "", Value::Null), b("absatz", "Danach", Value::Null), b("umbruch", "", Value::Null)]);
        assert!(xml.contains("<w:body><w:p><w:r><w:t xml:space=\"preserve\">Davor</w:t></w:r></w:p><w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t xml:space=\"preserve\">Danach</w:t></w:r></w:p><w:sectPr>"), "{xml}");
        // Vor jeder Art von Block, immer an dessen erstem Absatz und nur dort.
        let mut bilder = Bilder::new();
        bilder.insert("x".into(), bild("image/png", 40, 30, 1, png(40, 30)));
        let u = || b("umbruch", "", Value::Null);
        let bloecke = [
            b("absatz", "Anfang", Value::Null), u(),
            b("ueberschrift", "Kapitel", Value::Null), u(),
            b("liste", "Punkt", Value::Null), u(),
            b("zitat", "Gesagt", json!({ "von": "Sam Beispiel" })), u(),
            b("infokasten", "Kasten", Value::Null), u(),
            b("tabelle", "A\tB\nC\tD", Value::Null), u(),
            b("spalten", "Links", json!({ "rechts": "Rechts" })), u(),
            b("abbildung", "Unterschrift", json!({ "medien": "x" })), u(),
            b("bild_text", "Daneben", json!({ "medien": "x" })), u(),
            b("bild_text", "Davor", json!({ "medien": "x", "bildseite": "rechts" })), u(),
            b("trennlinie", "", Value::Null), u(),
            b("schritte", "Eins\nZwei", Value::Null),
        ];
        let a = entpackt("", &bloecke, &bilder, Seite::default());
        let xml = teil(&a, "word/document.xml");
        let p = absaetze(&xml);
        let mit: Vec<usize> = p.iter().enumerate().filter(|(_, x)| x.contains("<w:pageBreakBefore/>")).map(|(i, _)| i).collect();
        // Absätze: Anfang 0, Kapitel 1, Punkt 2, Zitat 3 und Quelle 4, Kasten 5, Trenner 6, Tabelle 7
        // bis 10, Trenner 11, Spalten 12 und 13, Bild 14 und Unterschrift 15, Trenner 16, Bild 17 und Text
        // 18, Trenner 19, Text 20 und Bild 21, Linie 22, Schritte 23 und 24.
        assert_eq!(p.len(), 25, "{xml}");
        assert_eq!(mit, [1, 2, 3, 5, 6, 11, 14, 16, 19, 22, 23]);
        // Eine Tabelle kann in Word keinen Umbruch tragen: Vor ihr trägt ihn ein Absatz ohne Inhalt von
        // 1 pt Höhe. Mit seinem Abstand danach (8 pt) steht die Tabelle auf der neuen Seite 9 pt unter
        // dem Rand, wie in der Seitenansicht.
        for i in [6, 11, 16, 19] { assert_eq!(p[i], "<w:pPr><w:pageBreakBefore/><w:spacing w:before=\"0\" w:after=\"160\" w:line=\"20\" w:lineRule=\"exact\"/><w:rPr><w:sz w:val=\"2\"/><w:szCs w:val=\"2\"/></w:rPr></w:pPr>"); }
        for tabelle in xml.split("<w:tbl>").skip(1) { assert!(!tabelle.split("</w:tbl>").next().unwrap().contains("pageBreakBefore")); }
        assert!(!xml.contains("<w:br w:type"), "kein Umbruch als Zeichen");
        assert!(!xml.contains("<w:p/>") && !xml.contains("<w:p></w:p>"), "kein leerer Absatz");
        assert!(!xml.contains("</w:tbl><w:tbl>") && !xml.contains("</w:tbl><w:sectPr>"));
        // Der Absatz nach einer Tabelle hält ihren Abstand (9 pt), aber nicht über den Umbruch hinweg.
        assert!(p[14].starts_with("<w:pPr><w:pStyle w:val=\"Abbildung\"/><w:keepNext/><w:pageBreakBefore/>"), "{}", p[14]);
        assert!(p[22].starts_with("<w:pPr><w:pStyle w:val=\"Trennlinie\"/><w:pageBreakBefore/></w:pPr>"), "{}", p[22]);
        // Hin und zurück: dieselben Umbrüche an denselben Stellen.
        let g = docx_lesen::lesen(&schreiben("", &bloecke, &bilder, Seite::default()).unwrap()).unwrap();
        let arten: Vec<&str> = g.bloecke.iter().map(|b| b.art.as_str()).collect();
        assert_eq!(arten, ["absatz", "umbruch", "ueberschrift", "umbruch", "liste", "umbruch", "zitat", "umbruch", "infokasten", "umbruch", "tabelle", "umbruch", "spalten", "umbruch", "abbildung", "umbruch", "bild_text", "umbruch", "bild_text", "umbruch", "trennlinie", "umbruch", "liste", "liste"]);
        // Zwei Umbrüche nacheinander lassen wie in der Seitenansicht eine Seite leer.
        let xml = dokument(&[b("absatz", "Davor", Value::Null), u(), u(), b("absatz", "Danach", Value::Null)]);
        assert_eq!(absaetze(&xml), ["<w:r><w:t xml:space=\"preserve\">Davor</w:t></w:r>", "<w:pPr><w:pageBreakBefore/></w:pPr>", "<w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t xml:space=\"preserve\">Danach</w:t></w:r>"]);
    }

    // ---------------------------------------------------------- Fußzeile

    #[test]
    fn fusszeile_nur_mit_seitenzahlen() {
        let text = [b("absatz", "Text", Value::Null)];
        let ohne = entpackt("Titel", &text, &Bilder::new(), Seite::default());
        assert!(!ohne.dateien.keys().any(|n| n.contains("footer") || n.contains("header")), "{:?}", ohne.dateien.keys());
        for name in ["word/document.xml", "[Content_Types].xml", "word/_rels/document.xml.rels"] {
            let x = teil(&ohne, name);
            assert!(!x.contains("footer1") && !x.contains("footerReference") && !x.contains("rId6"), "{name}: {x}");
        }
        let mit = entpackt("Titel", &text, &Bilder::new(), Seite { seitenzahlen: true, ..Seite::default() });
        // Das Feld PAGE, mittig, 9 pt in der eingebetteten Schrift (Vorlage „Fußzeile“, siehe `masse_in_den_formatvorlagen`).
        assert_eq!(teil(&mit, "word/footer1.xml"), format!("{KOPF}<w:ftr xmlns:w=\"{W}\" xmlns:r=\"{R}\"><w:p><w:pPr><w:pStyle w:val=\"Fuzeile\"/></w:pPr><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>1</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p></w:ftr>"));
        assert!(teil(&mit, "[Content_Types].xml").contains("<Override PartName=\"/word/footer1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml\"/>"));
        assert!(teil(&mit, "word/_rels/document.xml.rels").contains("<Relationship Id=\"rId6\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer\" Target=\"footer1.xml\"/>"));
        // Die Zeile der Zahl (13,5 pt) steht in der Mitte des unteren Rands: (1134 − 270) / 2 Twips über der Blattkante.
        let xml = teil(&mit, "word/document.xml");
        assert!(xml.contains("<w:sectPr><w:footerReference w:type=\"default\" r:id=\"rId6\"/><w:footnotePr>"), "{xml}");
        assert!(xml.contains("w:bottom=\"1134\" w:left=\"1417\" w:header=\"708\" w:footer=\"432\""), "{xml}");
        let schmal = teil(&entpackt("", &text, &Bilder::new(), Seite { raender: Raender::Schmal, seitenzahlen: true, ..Seite::default() }), "word/document.xml");
        assert!(schmal.contains("w:bottom=\"720\" w:left=\"720\" w:header=\"708\" w:footer=\"225\""), "{schmal}");
        // Der Text ist mit und ohne Fußzeile derselbe.
        let koerper = |x: &str| x[x.find("<w:body>").unwrap()..x.find("<w:sectPr>").unwrap()].to_string();
        assert_eq!(koerper(&xml), koerper(&teil(&ohne, "word/document.xml")));
        // Beim Öffnen ist eine bloße Seitenzahl keine Kopf- oder Fußzeile, die verloren ginge.
        let g = docx_lesen::lesen(&schreiben("Titel", &text, &Bilder::new(), Seite { seitenzahlen: true, ..Seite::default() }).unwrap()).unwrap();
        assert!(g.hinweise.is_empty(), "{:?}", g.hinweise);
        assert_eq!((g.titel.as_deref(), g.bloecke.len()), (Some("Titel"), 1));
    }

    // ---------------------------------------------------------- Bilder

    /// Der Absatz eines Bilds: seine Eigenschaften, `extent` und `effectExtent`, `a:xfrm`.
    fn bildabsatz(p: &str) -> (String, String, String) {
        let zwischen = |von: &str, bis: &str| { let a = p.find(von).unwrap_or_else(|| panic!("{von} fehlt in {p}")); p[a..a + p[a..].find(bis).unwrap() + bis.len()].to_string() };
        (zwischen("<w:pPr>", "</w:pPr>"), zwischen("<wp:extent", "<wp:docPr"), zwischen("<a:xfrm", "</a:xfrm>"))
    }

    #[test]
    fn bilder_eingepasst() {
        let mut bilder = Bilder::new();
        bilder.insert("gross".into(), bild("image/png", 800, 600, 1, png(8, 6)));
        bilder.insert("klein".into(), bild("image/png", 100, 50, 1, png(10, 5)));
        bilder.insert("breit".into(), bild("image/jpeg", 2000, 200, 1, jpeg_gedreht(1)));
        let a = entpackt("", &[
            b("abbildung", "Unterschrift", json!({ "medien": "gross", "alt": "Hof & Garten" })),
            b("abbildung", "", json!({ "medien": "klein" })),
            b("abbildung", "Breit", json!({ "medien": "breit" })),
            b("abbildung", "Noch einmal", json!({ "medien": "gross" })),
            b("abbildung", "Ohne Bild", json!({ "medien": "fehlt" })),
            b("bild_text", "Daneben", json!({ "medien": "gross" })),
        ], &bilder, Seite::default());
        let xml = teil(&a, "word/document.xml");
        let p = absaetze(&xml);
        // Höchstens 258,75 pt hoch: 345 × 258,75 pt, in EMU (12 700 je pt).
        // Bild und Unterschrift bleiben zusammen, ohne Abstand dazwischen (die Unterschrift bringt 4,5 pt mit).
        assert_eq!(bildabsatz(p[0]), ("<w:pPr><w:pStyle w:val=\"Abbildung\"/><w:keepNext/><w:spacing w:after=\"0\"/></w:pPr>".into(), "<wp:extent cx=\"4381500\" cy=\"3286125\"/><wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/><wp:docPr".into(), "<a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"4381500\" cy=\"3286125\"/></a:xfrm>".into()));
        assert!(p[0].contains("descr=\"Hof &amp; Garten\""));
        // Ein kleines Bild bleibt, wie es ist (100 × 50 Bildpunkte bei 96 je Zoll: 75 × 37,5 pt), mit den
        // Abständen der Vorlage. Die Unterschrift davor bleibt, wie die Vorlage sie setzt.
        assert_eq!(p[1], "<w:pPr><w:pStyle w:val=\"Beschriftung\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Unterschrift</w:t></w:r>");
        assert_eq!(bildabsatz(p[2]), ("<w:pPr><w:pStyle w:val=\"Abbildung\"/></w:pPr>".into(), "<wp:extent cx=\"952500\" cy=\"476250\"/><wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/><wp:docPr".into(), "<a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"952500\" cy=\"476250\"/></a:xfrm>".into()));
        // Ein sehr breites Bild füllt die Breite des Satzspiegels (9072 Twips): 45,36 pt hoch.
        assert_eq!(bildabsatz(p[3]).0, "<w:pPr><w:pStyle w:val=\"Abbildung\"/><w:keepNext/><w:spacing w:after=\"0\"/></w:pPr>");
        assert!(p[4].starts_with("<w:pPr><w:pStyle w:val=\"Beschriftung\"/></w:pPr>"), "{}", p[4]);
        assert!(p[3].contains("<wp:extent cx=\"5760720\" cy=\"576072\"/>"));
        // Dasselbe Bild zweimal: eine Datei, eine Beziehung.
        let medien: Vec<&String> = a.dateien.keys().filter(|n| n.starts_with("word/media/")).collect();
        assert_eq!(medien, ["word/media/bild1.png", "word/media/bild2.png", "word/media/bild3.jpeg"]);
        assert_eq!(a.dateien["word/media/bild1.png"], png(8, 6), "die Datei unverändert");
        let rels = teil(&a, "word/_rels/document.xml.rels");
        assert_eq!(rels.matches("relationships/image\"").count(), 3);
        let rel = |p: &str| p.split("r:embed=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
        assert_eq!(rel(p[0]), rel(p[5]));
        assert!(rels.contains(&format!("<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"media/bild1.png\"/>", rel(p[0]))));
        // Jede Zeichnung hat ihre eigene Nummer.
        let nummern: std::collections::HashSet<&str> = xml.split("<wp:docPr id=\"").skip(1).map(|x| x.split('"').next().unwrap()).collect();
        assert_eq!(nummern.len(), 5);
        // Fehlt das Bild, bleibt die Unterschrift als Absatz.
        assert_eq!(p[7], "<w:pPr><w:spacing w:after=\"300\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Ohne Bild</w:t></w:r>");
        // Bild und Text nebeneinander: Spalten 0,9 : 1,1 mit 15 pt dazwischen, das Bild so breit
        // wie seine Spalte (197,35 pt), ohne eigene Abstände.
        assert_eq!(bildabsatz(p[8]), ("<w:pPr><w:pStyle w:val=\"Abbildung\"/><w:spacing w:before=\"0\" w:after=\"0\"/></w:pPr>".into(), "<wp:extent cx=\"2506345\" cy=\"1879758\"/><wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/><wp:docPr".into(), "<a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"2506345\" cy=\"1879758\"/></a:xfrm>".into()));
        assert!(xml.contains("<w:tbl><w:tblPr><w:tblStyle w:val=\"BildundText\"/><w:tblW w:w=\"9071\" w:type=\"dxa\"/>"), "{xml}");
        assert!(xml.contains("<w:tblGrid><w:gridCol w:w=\"4097\"/><w:gridCol w:w=\"4974\"/></w:tblGrid><w:tr><w:trPr><w:cantSplit/></w:trPr><w:tc><w:tcPr><w:tcW w:w=\"4097\" w:type=\"dxa\"/><w:tcMar><w:left w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"150\" w:type=\"dxa\"/></w:tcMar></w:tcPr><w:p><w:pPr><w:pStyle w:val=\"Abbildung\"/>"), "{xml}");
        assert_eq!(p[9], "<w:pPr><w:spacing w:after=\"0\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Daneben</w:t></w:r>");
        // Das Bild rechts: der Text in der ersten Spalte.
        let rechts = teil(&entpackt("", &[b("bild_text", "Davor", json!({ "medien": "gross", "bildseite": "rechts" }))], &bilder, Seite::default()), "word/document.xml");
        assert!(rechts.contains("<w:tblGrid><w:gridCol w:w=\"4974\"/><w:gridCol w:w=\"4097\"/></w:tblGrid>"), "{rechts}");
        let p = absaetze(&rechts);
        assert!(p[0].ends_with("Davor</w:t></w:r>") && p[1].contains("<w:drawing>"), "{rechts}");
    }

    /// Die Ausrichtung aus dem EXIF: Die Datei bleibt, wie sie ist; der Rahmen dreht und spiegelt.
    #[test]
    fn bilder_nach_exif_gedreht() {
        let mut bilder = Bilder::new();
        // Gezeigt immer 60 × 40 Bildpunkte (45 × 30 pt); ab 5 liegt die Datei hochkant (40 × 60).
        for k in 1..=8u16 { bilder.insert(format!("b{k}"), bild("image/jpeg", 60, 40, k, jpeg_gedreht(k))); }
        let bloecke: Vec<Block> = (1..=8).map(|k| b("abbildung", &format!("Ausrichtung {k}"), json!({ "medien": format!("b{k}") }))).collect();
        let a = entpackt("", &bloecke, &bilder, Seite::default());
        let xml = teil(&a, "word/document.xml");
        let p = absaetze(&xml);
        // Erst spiegeln (flipH), dann im Uhrzeigersinn drehen (rot in 60 000stel Grad).
        let erwartet = ["", " flipH=\"1\"", " rot=\"10800000\"", " rot=\"10800000\" flipH=\"1\"", " rot=\"16200000\" flipH=\"1\"", " rot=\"5400000\"", " rot=\"5400000\" flipH=\"1\"", " rot=\"16200000\""];
        for (k, lage) in erwartet.iter().enumerate() {
            let (eigenschaften, platz, rahmen) = bildabsatz(p[2 * k]);
            if k < 4 {
                // Rahmen und Platz: das Bild, wie es gezeigt wird.
                assert_eq!(rahmen, format!("<a:xfrm{lage}><a:off x=\"0\" y=\"0\"/><a:ext cx=\"571500\" cy=\"381000\"/></a:xfrm>"), "Ausrichtung {}", k + 1);
                assert_eq!(platz, "<wp:extent cx=\"571500\" cy=\"381000\"/><wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/><wp:docPr");
                // Über dem Bild die 9 pt des Blocks; die Unterschrift bringt ihre 4,5 pt mit.
                assert_eq!(eigenschaften, "<w:pPr><w:pStyle w:val=\"Abbildung\"/><w:keepNext/><w:spacing w:after=\"0\"/></w:pPr>");
            } else {
                // Eine Vierteldrehung: Der Rahmen ist der der Datei (hochkant); gedreht steht er links und
                // rechts um je (45 − 30) / 2 pt über. Die Zeile hält seine Höhe von 45 pt frei: 7,5 pt mehr
                // über und unter dem Bild; darüber gehen sie von den 9 pt des Blocks ab.
                assert_eq!(rahmen, format!("<a:xfrm{lage}><a:off x=\"0\" y=\"0\"/><a:ext cx=\"381000\" cy=\"571500\"/></a:xfrm>"), "Ausrichtung {}", k + 1);
                assert_eq!(platz, "<wp:extent cx=\"381000\" cy=\"571500\"/><wp:effectExtent l=\"95250\" t=\"0\" r=\"95250\" b=\"0\"/><wp:docPr");
                assert_eq!(eigenschaften, "<w:pPr><w:pStyle w:val=\"Abbildung\"/><w:keepNext/><w:spacing w:before=\"30\" w:after=\"0\"/></w:pPr>");
            }
            assert!(p[2 * k + 1].starts_with(&format!("<w:pPr><w:pStyle w:val=\"Beschriftung\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Ausrichtung {}</w:t>", k + 1)), "{}", p[2 * k + 1]);
            assert_eq!(a.dateien[&format!("word/media/bild{}.jpeg", k + 1)], jpeg_gedreht(k as u16 + 1), "die Datei unverändert");
        }
        // Hochkant gezeigt, quer abgelegt (das Übliche bei Fotos): Der Überstand ist oben und unten,
        // Platz und Rahmen zusammen sind so hoch wie das gezeigte Bild (300 × 400 Bildpunkte: 194,06 × 258,75 pt).
        bilder.insert("hoch".into(), bild("image/jpeg", 300, 400, 6, jpeg_gedreht(6)));
        let xml = teil(&entpackt("", &[b("abbildung", "", json!({ "medien": "hoch" }))], &bilder, Seite::default()), "word/document.xml");
        assert_eq!(bildabsatz(absaetze(&xml)[0]), ("<w:pPr><w:pStyle w:val=\"Abbildung\"/></w:pPr>".into(), "<wp:extent cx=\"3286125\" cy=\"2464593\"/><wp:effectExtent l=\"0\" t=\"410766\" r=\"0\" b=\"410766\"/><wp:docPr".into(), "<a:xfrm rot=\"5400000\"><a:off x=\"0\" y=\"0\"/><a:ext cx=\"3286125\" cy=\"2464593\"/></a:xfrm>".into()));
        if let Ok(pfad) = std::env::var("PUBLISHER_DOCX_PROBE") {
            // Zum Ansehen: die acht Ausrichtungen und danach das Hochkantbild.
            let mut alle = bloecke.clone();
            alle.push(b("abbildung", "Hochkant gezeigt, quer abgelegt", json!({ "medien": "hoch" })));
            std::fs::write(pfad.replace(".docx", "-exif.docx"), schreiben("Bilder nach EXIF", &alle, &bilder, Seite::default()).unwrap()).unwrap();
        }
    }

    // ---------------------------------------------------------- Tabelle, Spalten, Kasten

    #[test]
    fn tabelle_spalten_und_kasten() {
        let xml = dokument(&[
            b("absatz", "Davor", Value::Null),
            b("tabelle", "Kopf\tZwei\nA\t", json!({ "formate": { "c1_0": [{ "art": "fett", "von": 0, "bis": 1 }] } })),
            b("spalten", "Links\nzweite Zeile", json!({ "rechts": "Rechts" })),
            b("spalten", "Eins", json!({ "spalten": 3, "mitte": "Zwei", "rechts": "Drei" })),
            b("infokasten", "Hinweis\nmit zwei Zeilen", Value::Null),
            b("tabelle", "Allein", Value::Null),
        ]);
        // Die Tabelle: über den Satzspiegel (9072 Twips), Linie oben und unten 1,5 pt (12 Achtel), zwischen
        // den Zeilen 0,75 pt, keine senkrechten; Zellen mit 4,5 pt oben und unten, 6 pt links und rechts.
        assert!(xml.contains("<w:tbl><w:tblPr><w:tblW w:w=\"9072\" w:type=\"dxa\"/><w:tblBorders><w:top w:val=\"single\" w:sz=\"12\" w:space=\"0\" w:color=\"1B2629\"/><w:bottom w:val=\"single\" w:sz=\"12\" w:space=\"0\" w:color=\"1B2629\"/><w:insideH w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"E2E6E7\"/></w:tblBorders><w:tblLayout w:type=\"fixed\"/><w:tblCellMar><w:top w:w=\"90\" w:type=\"dxa\"/><w:left w:w=\"120\" w:type=\"dxa\"/><w:bottom w:w=\"90\" w:type=\"dxa\"/><w:right w:w=\"120\" w:type=\"dxa\"/></w:tblCellMar>"), "{xml}");
        assert!(xml.contains("<w:tblGrid><w:gridCol w:w=\"4536\"/><w:gridCol w:w=\"4536\"/></w:tblGrid>"));
        // Die erste Zeile ist der Kopf: halbfett, dunklere Linie darunter; jede Zeile bleibt auf einer Seite.
        let kopf = "<w:tc><w:tcPr><w:tcW w:w=\"4536\" w:type=\"dxa\"/><w:tcBorders><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"5F6D71\"/></w:tcBorders></w:tcPr><w:p><w:pPr><w:pStyle w:val=\"Tabellenkopf\"/></w:pPr>";
        assert!(xml.contains(&format!("<w:tr><w:trPr><w:cantSplit/></w:trPr>{kopf}<w:r><w:t xml:space=\"preserve\">Kopf</w:t></w:r></w:p></w:tc>{kopf}<w:r><w:t xml:space=\"preserve\">Zwei</w:t></w:r></w:p></w:tc></w:tr>")), "{xml}");
        assert!(xml.contains("<w:tr><w:trPr><w:cantSplit/></w:trPr><w:tc><w:tcPr><w:tcW w:w=\"4536\" w:type=\"dxa\"/></w:tcPr><w:p><w:pPr><w:pStyle w:val=\"Tabelleninhalt\"/></w:pPr><w:r><w:rPr><w:b/><w:bCs/></w:rPr><w:t xml:space=\"preserve\">A</w:t></w:r></w:p></w:tc><w:tc><w:tcPr><w:tcW w:w=\"4536\" w:type=\"dxa\"/></w:tcPr><w:p><w:pPr><w:pStyle w:val=\"Tabelleninhalt\"/></w:pPr></w:p></w:tc></w:tr></w:tbl>"), "{xml}");
        assert!(!xml.contains("tblHeader"), "der Kopf wiederholt sich nicht, wie in der Seitenansicht");
        assert_eq!(xml.matches("<w:cantSplit/>").count(), 5);
        // Der Abstand der Tabelle (9 pt) steht am Absatz davor: 6 + 9 pt.
        assert!(xml.contains("<w:body><w:p><w:pPr><w:spacing w:after=\"300\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Davor</w:t></w:r></w:p><w:tbl>"), "{xml}");
        // Zwischen zwei Tabellen ein Absatz von 1 pt, der beider Abstände trägt (9 + 1 + 8 pt).
        let trenner = "<w:p><w:pPr><w:spacing w:before=\"180\" w:after=\"160\" w:line=\"20\" w:lineRule=\"exact\"/><w:rPr><w:sz w:val=\"2\"/><w:szCs w:val=\"2\"/></w:rPr></w:pPr></w:p>";
        assert_eq!(xml.matches(trenner).count(), 2, "{xml}");
        // Zwei Spalten: gleich breit mit 18 pt dazwischen, ohne Linien; Zeilenumbrüche bleiben im Absatz.
        assert!(xml.contains(&format!("</w:tbl>{trenner}<w:tbl><w:tblPr><w:tblStyle w:val=\"Spalten\"/><w:tblW w:w=\"9072\" w:type=\"dxa\"/><w:tblLayout w:type=\"fixed\"/>")), "{xml}");
        assert!(xml.contains("<w:tblGrid><w:gridCol w:w=\"4536\"/><w:gridCol w:w=\"4536\"/></w:tblGrid><w:tr><w:trPr><w:cantSplit/></w:trPr><w:tc><w:tcPr><w:tcW w:w=\"4536\" w:type=\"dxa\"/><w:tcMar><w:left w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"180\" w:type=\"dxa\"/></w:tcMar></w:tcPr><w:p><w:pPr><w:spacing w:after=\"0\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Links</w:t></w:r><w:r><w:br/></w:r><w:r><w:t xml:space=\"preserve\">zweite Zeile</w:t></w:r></w:p></w:tc><w:tc><w:tcPr><w:tcW w:w=\"4536\" w:type=\"dxa\"/><w:tcMar><w:left w:w=\"180\" w:type=\"dxa\"/><w:right w:w=\"0\" w:type=\"dxa\"/></w:tcMar></w:tcPr>"), "{xml}");
        // Drei Spalten: 3 × 2784 Twips Text und 2 × 360 Twips Abstand.
        assert!(xml.contains("<w:tblGrid><w:gridCol w:w=\"2964\"/><w:gridCol w:w=\"3144\"/><w:gridCol w:w=\"2964\"/></w:tblGrid>"), "{xml}");
        assert!(xml.contains("<w:tcW w:w=\"3144\" w:type=\"dxa\"/><w:tcMar><w:left w:w=\"180\" w:type=\"dxa\"/><w:right w:w=\"180\" w:type=\"dxa\"/></w:tcMar>"));
        // Der Kasten ist ein Absatz (Fläche und Polster stehen in seiner Vorlage), nach der Tabelle mit
        // deren Abstand: 9 + 9 pt.
        assert!(xml.contains("</w:tbl><w:p><w:pPr><w:pStyle w:val=\"Infokasten\"/><w:spacing w:before=\"360\" w:after=\"360\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Hinweis</w:t></w:r><w:r><w:br/></w:r><w:r><w:t xml:space=\"preserve\">mit zwei Zeilen</w:t></w:r></w:p><w:tbl>"), "{xml}");
        // Nach einer Tabelle am Ende steht der Absatz, den Word dort verlangt: 1 pt, ohne Abstände.
        assert!(xml.ends_with("</w:tbl><w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"20\" w:lineRule=\"exact\"/><w:rPr><w:sz w:val=\"2\"/><w:szCs w:val=\"2\"/></w:rPr></w:pPr></w:p><w:sectPr><w:footnotePr><w:numFmt w:val=\"decimal\"/></w:footnotePr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1417\" w:right=\"1417\" w:bottom=\"1134\" w:left=\"1417\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/><w:cols w:space=\"708\"/></w:sectPr></w:body></w:document>"), "{xml}");
        // Eine Tabelle aus einer Zeile hat keinen dunkleren Strich unter dem Kopf (dort ist ihr Ende).
        assert!(xml.contains("<w:tc><w:tcPr><w:tcW w:w=\"9072\" w:type=\"dxa\"/></w:tcPr><w:p><w:pPr><w:pStyle w:val=\"Tabellenkopf\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Allein</w:t></w:r></w:p></w:tc>"), "{xml}");
    }

    #[test]
    fn zitat_und_fussnote() {
        let text = "Gesagt, getan";
        let a = entpackt("", &[
            b("zitat", text, json!({ "von": "Kim Beispiel, Werkstatt", "formate": { "t": [f(text, "getan", "kursiv", ""), f(text, "Gesagt", "fussnote", "Eine <Anmerkung> & mehr")] } })),
            b("zitat", "Ohne Quelle", Value::Null),
            b("absatz", "Link", json!({ "formate": { "t": [f("Link", "Link", "link", "https://beispiel.example.org/a?b=1&c=2")] } })),
        ], &Bilder::new(), Seite::default());
        let xml = teil(&a, "word/document.xml");
        let p = absaetze(&xml);
        // Das Zitat mit Quelle: zusammen auf einer Seite, die Quelle in ihrer eigenen Vorlage, ohne Strich davor.
        assert_eq!(p[0], "<w:pPr><w:pStyle w:val=\"Zitat\"/><w:keepNext/><w:spacing w:after=\"0\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Gesagt</w:t></w:r><w:r><w:rPr><w:rStyle w:val=\"Funotenzeichen\"/></w:rPr><w:footnoteReference w:id=\"1\"/></w:r><w:r><w:t xml:space=\"preserve\">, </w:t></w:r><w:r><w:t xml:space=\"preserve\">getan</w:t></w:r>");
        assert_eq!(p[1], "<w:pPr><w:pStyle w:val=\"Zitatquelle\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Kim Beispiel, Werkstatt</w:t></w:r>");
        // Ohne Quelle bleibt kein Platz für sie, wie in der Seitenansicht: der Abstand der Vorlage.
        assert_eq!(p[2], "<w:pPr><w:pStyle w:val=\"Zitat\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Ohne Quelle</w:t></w:r>");
        assert!(p[3].starts_with("<w:hyperlink r:id=\"rId10\" w:history=\"1\"><w:r><w:rPr><w:rStyle w:val=\"Hyperlink\"/></w:rPr><w:t xml:space=\"preserve\">Link</w:t></w:r></w:hyperlink>"), "{}", p[3]);
        assert!(teil(&a, "word/_rels/document.xml.rels").contains("<Relationship Id=\"rId10\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"https://beispiel.example.org/a?b=1&amp;c=2\" TargetMode=\"External\"/>"));
        // Die Fußnote: 9 pt (Vorlage „Fußnotentext“), ihr Zeichen hochgestellt in der Farbe des Akzents.
        let noten = teil(&a, "word/footnotes.xml");
        assert!(noten.contains("<w:footnote w:id=\"1\"><w:p><w:pPr><w:pStyle w:val=\"Funotentext\"/></w:pPr><w:r><w:rPr><w:rStyle w:val=\"Funotenzeichen\"/></w:rPr><w:footnoteRef/></w:r><w:r><w:t xml:space=\"preserve\"> Eine &lt;Anmerkung&gt; &amp; mehr</w:t></w:r></w:p></w:footnote>"), "{noten}");
        assert!(vorlage(&teil(&a, "word/styles.xml"), "Funotenzeichen").contains("<w:rPr><w:color w:val=\"006B73\"/><w:vertAlign w:val=\"superscript\"/></w:rPr>"));
        assert!(vorlage(&teil(&a, "word/styles.xml"), "Hyperlink").contains("<w:rPr><w:color w:val=\"006B73\"/><w:u w:val=\"single\"/></w:rPr>"));
    }

    // ---------------------------------------------------------- Ein langes Dokument

    const ABSAETZE: [&str; 8] = [
        "Die Werkstatt am Hafen öffnet seit dem Frühjahr wieder an vier Tagen in der Woche. Wer vorbeikommt, findet dort Werkbänke, eine kleine Druckpresse und zwei Regale voller Papier in allen Stärken. Alex Beispiel hat den Raum vor drei Jahren übernommen und seither Schritt für Schritt eingerichtet: zuerst die Schneidemaschine, dann die Setzkästen, zuletzt die Trockengestelle unter dem Fenster. Geblieben ist der Geruch nach Farbe und Leinöl, der schon im Treppenhaus zu merken ist.",
        "Gedruckt wird in kleinen Auflagen, selten mehr als zweihundert Bogen. Das hat mit der Presse zu tun, aber auch mit der Geduld, die das Verfahren verlangt. Jeder Bogen wird von Hand angelegt, jeder Farbauftrag geprüft, und zwischen zwei Durchgängen liegt meist eine Nacht. „Schnell geht hier gar nichts“, sagt Kim Beispiel, die an zwei Nachmittagen aushilft, „und genau deshalb kommen die Leute.“ Auf der Seite der Werkstatt steht, welche Kurse noch freie Plätze haben.",
        "Für die Arbeit an der Presse braucht es keine Vorkenntnisse, wohl aber Aufmerksamkeit. Die Walzen laufen langsam, doch sie verzeihen keine Unachtsamkeit; Ärmel werden hochgekrempelt, lange Haare zusammengebunden, Schmuck bleibt in der Tasche. Danach beginnt das eigentliche Einrichten: Druckstock ausrichten, Anlagemarken setzen, Farbe anreiben, einen ersten Abzug machen und ihn gegen das Licht halten. Meist stimmt noch nichts. Erst nach dem dritten oder vierten Versuch sitzt das Bild dort, wo es sitzen soll, und die Farbe deckt so gleichmäßig, dass sich das Weiterdrucken lohnt.",
        "Das Papier kommt aus einer Mühle im Süden, die ihre Bogen noch in Handarbeit schöpft. Es ist schwerer als gewöhnliches Druckpapier, hat einen unregelmäßigen Rand und nimmt die Farbe langsam an. Wer es zum ersten Mal in der Hand hält, wundert sich über das Gewicht: 300 Gramm je Quadratmeter sind keine Seltenheit, für Umschläge werden auch 450 Gramm verarbeitet. Die Lieferung im März umfasste 1 200 Bogen in drei Farbtönen, dazu 40 Bogen Seidenpapier für die Zwischenlagen.",
        "Im Sommer zieht ein Teil der Werkstatt nach draußen. Unter dem Vordach stehen dann zwei lange Tische, an denen geschnitten, gefalzt und geheftet wird. Die Nachbarschaft schaut zu, Kinder fragen nach Resten, und nicht selten bleibt jemand stehen, der früher selbst in einer Setzerei gearbeitet hat. Aus solchen Begegnungen ist die Reihe „Offene Werkbank“ entstanden: An jedem ersten Samstag im Monat darf mitdrucken, wer Lust hat, ohne Anmeldung und ohne Gebühr.",
        "Die Buchbinderei im hinteren Raum ist kleiner, aber nicht weniger wichtig. Hier entstehen aus den losen Bogen Hefte, Mappen und gelegentlich ein Buch mit festem Einband. Sam Beispiel, der die Buchbinderei betreut, arbeitet mit Fadenheftung und Kleister aus Weizenstärke; Heißleim kommt ihm nicht ins Haus. Ein Heft mit sechzehn Seiten braucht etwa zwanzig Minuten, ein gebundenes Buch mit Leinenrücken einen ganzen Tag, das Trocknen unter der Presse nicht mitgerechnet.",
        "Finanziert wird das alles aus Kursgebühren, dem Verkauf der Drucke und einer Förderung der Stadt, die jedes Jahr neu beantragt werden muss. Die Abrechnung für das vergangene Jahr zeigt Einnahmen von 48 300 Euro und Ausgaben von 46 950 Euro; den größten Posten machen Miete und Nebenkosten aus, gefolgt von Papier und Farbe. Rücklagen gibt es kaum. Fällt die Presse aus, was bei einer Maschine dieses Alters jederzeit geschehen kann, steht der Betrieb still, bis ein Ersatzteil gefunden oder nachgebaut ist.",
        "Trotzdem denkt niemand ans Aufhören. Für das kommende Jahr sind eine Ausstellung in der Stadtbibliothek, ein Kalender mit zwölf Linolschnitten und eine Zusammenarbeit mit der Berufsschule geplant. Die Schülerinnen und Schüler sollen an sechs Vormittagen lernen, wie aus einer Zeichnung ein Druckstock wird, und am Ende ein gemeinsames Plakat herstellen. „Wenn zwei davon wiederkommen“, sagt Alex Beispiel, „hat es sich gelohnt.“",
    ];

    /// Ein langer Text mit allen Blockarten über mehrere Seiten, mit seinen Bildern. Vorn steht, was
    /// die Schreibwerkstatt selbst setzt; die Bausteine der Website stehen am Ende.
    fn beispiel() -> (Vec<Block>, Bilder) {
        let mut bilder = Bilder::new();
        bilder.insert("hof".into(), bild("image/png", 800, 600, 1, png(160, 120)));
        bilder.insert("presse".into(), bild("image/jpeg", 60, 40, 6, jpeg_gedreht(6)));
        bilder.insert("papier".into(), bild("image/png", 1200, 300, 1, png(120, 30)));
        let a = ABSAETZE;
        let mit = |formate: Vec<Value>| json!({ "formate": { "t": formate } });
        let n = || json!({ "nummeriert": true });
        let mut l = vec![
            b("absatz", a[0], mit(vec![f(a[0], "Alex Beispiel", "fett", ""), f(a[0], "Schritt für Schritt", "kursiv", "")])),
            b("ueberschrift", "Drucken in kleinen Auflagen", json!({ "ebene": 1 })),
            b("absatz", a[1], mit(vec![f(a[1], "zweihundert Bogen", "fussnote", "Gezählt werden nur Bogen, die in den Verkauf gehen; Probedrucke und Makulatur kommen noch dazu."), f(a[1], "Seite der Werkstatt", "link", "https://beispiel.example.org/kurse?jahr=2026&ort=hafen")])),
            b("absatz", a[2], json!({ "ausrichtung": "blocksatz" })),
            b("ueberschrift", "Was vor dem ersten Abzug zu tun ist", json!({ "ebene": 2, "formate": { "t": [f("Was vor dem ersten Abzug zu tun ist", "ersten Abzug", "kursiv", "")] } })),
            b("liste", "Druckstock ausrichten und mit den Keilen festsetzen, bis er sich nicht mehr bewegt", n()),
            b("liste", "Anlagemarken setzen\nund mit einem Bogen Makulatur prüfen", n()),
            b("liste", "Farbe anreiben, bis sie auf dem Stein leise schmatzt", n()),
            b("absatz", a[3], Value::Null),
            b("liste", "Büttenpapier, 300 Gramm, naturweiß", Value::Null),
            b("liste", "Büttenpapier, 450 Gramm, für Umschläge und Mappen, in den Farbtönen Sand, Schiefer und Ziegel", Value::Null),
            b("liste", "Seidenpapier für die Zwischenlagen", Value::Null),
            b("zitat", "Schnell geht hier gar nichts,\nund genau deshalb kommen die Leute.", json!({ "von": "Kim Beispiel, Werkstatt am Hafen" })),
            b("absatz", a[4], mit(vec![f(a[4], "Offene Werkbank", "unterstrichen", ""), f(a[4], "ohne Gebühr", "durchgestrichen", "")])),
            b("infokasten", "Offene Werkbank: jeden ersten Samstag im Monat von 10 bis 16 Uhr, ohne Anmeldung.\nBitte Kleidung tragen, die Farbe abbekommen darf.", Value::Null),
            b("ueberschrift", "Die Buchbinderei", json!({ "ebene": 2 })),
            b("abbildung", "Der Hof der Werkstatt an einem Samstag im Juni", json!({ "medien": "hof", "alt": "Zwei lange Tische unter einem Vordach" })),
            b("absatz", a[5], mit(vec![f(a[5], "Sam Beispiel", "fett", ""), f(a[5], "Sam Beispiel", "kursiv", "")])),
            b("ueberschrift", "Zeiten und Preise", json!({ "ebene": 3 })),
            b("tabelle", "Arbeit\tDauer\tPreis\nHeft, 16 Seiten, Fadenheftung\t20 Minuten\t12 Euro\nMappe mit Leinenrücken\t2 Stunden\t38 Euro\nBuch mit festem Einband\t1 Tag\t95 Euro\nKalender, zwölf Blatt\t3 Stunden\t", Value::Null),
            b("absatz", a[6], json!({ "ausrichtung": "zentriert" })),
            b("trennlinie", "", Value::Null),
            b("spalten", "Einnahmen: Kursgebühren, Verkauf der Drucke und die Förderung der Stadt. Zusammen 48 300 Euro im vergangenen Jahr.", json!({ "rechts": "Ausgaben: Miete und Nebenkosten, Papier, Farbe und die Wartung der Presse. Zusammen 46 950 Euro." })),
            b("spalten", "Montag und Dienstag geschlossen", json!({ "spalten": 3, "mitte": "Mittwoch bis Freitag\n14 bis 19 Uhr", "rechts": "Samstag\n10 bis 16 Uhr" })),
            b("ueberschrift", "Das kommende Jahr", json!({ "ebene": 2 })),
            b("bild_text", "Die Presse stammt aus dem Jahr 1957 und wiegt etwas über eine Tonne. Ersatzteile gibt es nicht mehr zu kaufen; was bricht, wird nachgebaut.", json!({ "medien": "presse", "alt": "Die Druckpresse" })),
            b("bild_text", "Das Papier lagert liegend und trocken, nach Stärke sortiert, in zwei Regalen neben dem Fenster.", json!({ "medien": "papier", "alt": "Papierbogen im Regal", "bildseite": "rechts" })),
            b("absatz", a[7], Value::Null),
            b("ueberschrift", "Anmeldung", json!({ "ebene": 4 })),
            b("absatz", "Wer einen Kurs belegen möchte, schreibt an werkstatt@example.org oder kommt während der Öffnungszeiten vorbei.", json!({ "ausrichtung": "rechts" })),
            b("umbruch", "", Value::Null),
            b("ueberschrift", "Anhang: der erste Druck", json!({ "ebene": 1, "ausrichtung": "zentriert" })),
            b("schritte", "Papier am Vorabend feuchten und zwischen Pappen legen\nFarbe dünn auswalzen\nBogen an die Marken legen und die Presse schließen\nAbzug abheben und auf das Gestell legen", Value::Null),
            b("checkliste", "Schürze und Handschuhe\nLappen und Reiniger\nMakulatur für die ersten Abzüge", json!({ "erledigt": [true, false, true] })),
            b("abbildung", "", json!({ "medien": "papier" })),
            b("galerie", "", json!({ "bilder": [{ "medien": "hof", "alt": "Der Hof", "unterschrift": "Der Hof im Juni" }, { "medien": "presse" }] })),
        ];
        // Mehr Text, damit das Dokument über mehrere Seiten läuft: dieselben Absätze in anderer Folge.
        for (i, k) in [5usize, 2, 7, 0, 4, 6, 1, 3].into_iter().enumerate() {
            if i % 3 == 0 { l.push(b("ueberschrift", ["Aus dem Alltag der Werkstatt", "Material und Maschinen", "Menschen und Pläne"][i / 3], json!({ "ebene": 2 }))); }
            l.push(b("absatz", a[k], if i % 2 == 1 { json!({ "ausrichtung": "blocksatz" }) } else { Value::Null }));
        }
        // Bausteine der Website: Sie werden zu Absätzen mit ihrem Text.
        l.push(b("karten", "", json!({ "titel": "Kurse", "eintraege": [{ "titel": "Linolschnitt", "text": "Ein Wochenende, sechs Plätze." }, { "titel": "Buchbinden", "text": "Drei Abende, vier Plätze." }] })));
        l.push(b("stimmen", "", json!({ "eintraege": [{ "zitat": "Ich komme seit zwei Jahren und lerne jedes Mal etwas.", "name": "Sam Beispiel", "rolle": "Kursteilnehmer" }] })));
        l.push(b("angebote", "", json!({ "eintraege": [{ "titel": "Jahreskarte", "preis": "120 Euro", "text": "Für alle offenen Werkbänke.", "punkte": ["Papier inklusive", "Ein Druckstock zum Mitnehmen"], "knopf": { "beschriftung": "Anfragen", "link": "https://beispiel.example.org/anfrage" } }] })));
        (l, bilder)
    }

    /// Die Reihenfolge der Kindelemente, wie das Schema von WordprocessingML sie verlangt (Word ist
    /// damit streng und meldet sonst ein beschädigtes Dokument). Geprüft wird jedes Element mit
    /// einem dieser Namen; ein Kind, das hier fehlt, ist ein Fehler. Namen mit `|` dazwischen
    /// dürfen sich abwechseln.
    const REIHENFOLGE: &[(&str, &[&str])] = &[
        ("w:pPr", &["w:pStyle", "w:keepNext", "w:keepLines", "w:pageBreakBefore", "w:widowControl", "w:numPr", "w:pBdr", "w:shd", "w:spacing", "w:ind", "w:jc", "w:outlineLvl", "w:rPr"]),
        ("w:rPr", &["w:rStyle", "w:rFonts", "w:b", "w:bCs", "w:i", "w:iCs", "w:strike", "w:color", "w:kern", "w:sz", "w:szCs", "w:u", "w:vertAlign", "w:lang", "w14:ligatures"]),
        ("w:sectPr", &["w:footerReference", "w:footnotePr", "w:pgSz", "w:pgMar", "w:cols"]),
        ("w:tblPr", &["w:tblStyle", "w:tblW", "w:tblInd", "w:tblBorders", "w:tblLayout", "w:tblCellMar", "w:tblLook"]),
        ("w:tblBorders", &["w:top", "w:left", "w:bottom", "w:right", "w:insideH", "w:insideV"]),
        ("w:tblCellMar", &["w:top", "w:left", "w:bottom", "w:right"]),
        ("w:tcPr", &["w:tcW", "w:tcBorders", "w:tcMar"]),
        ("w:tcBorders", &["w:top", "w:left", "w:bottom", "w:right"]),
        ("w:tcMar", &["w:top", "w:left", "w:bottom", "w:right"]),
        ("w:trPr", &["w:cantSplit"]),
        ("w:tbl", &["w:tblPr", "w:tblGrid", "w:tr"]),
        ("w:tr", &["w:trPr", "w:tc"]),
        ("w:tc", &["w:tcPr", "w:p"]),
        ("w:pBdr", &["w:top", "w:left", "w:bottom", "w:right"]),
        ("w:numPr", &["w:ilvl", "w:numId"]),
        ("w:style", &["w:name", "w:basedOn", "w:next", "w:uiPriority", "w:semiHidden", "w:unhideWhenUsed", "w:qFormat", "w:pPr", "w:rPr", "w:tblPr"]),
        ("w:styles", &["w:docDefaults", "w:style"]),
        ("w:docDefaults", &["w:rPrDefault", "w:pPrDefault"]),
        ("w:settings", &["w:embedTrueTypeFonts", "w:defaultTabStop", "w:autoHyphenation", "w:characterSpacingControl", "w:compat"]),
        ("w:compat", &["w:doNotUseHTMLParagraphAutoSpacing", "w:compatSetting"]),
        ("w:lvl", &["w:start", "w:numFmt", "w:lvlText", "w:lvlJc", "w:pPr", "w:rPr"]),
        ("w:abstractNum", &["w:multiLevelType", "w:lvl"]),
        ("w:num", &["w:abstractNumId", "w:lvlOverride"]),
        ("w:numbering", &["w:abstractNum", "w:num"]),
        ("w:font", &["w:charset", "w:family", "w:pitch", "w:embedRegular", "w:embedBold", "w:embedItalic", "w:embedBoldItalic"]),
        ("w:body", &["w:p|w:tbl", "w:sectPr"]),
        ("wp:inline", &["wp:extent", "wp:effectExtent", "wp:docPr", "wp:cNvGraphicFramePr", "a:graphic"]),
        ("pic:pic", &["pic:nvPicPr", "pic:blipFill", "pic:spPr"]),
        ("pic:spPr", &["a:xfrm", "a:prstGeom"]),
    ];

    /// Liest `xml` ganz (wohlgeformt?) und prüft die Reihenfolge der Kinder nach [`REIHENFOLGE`].
    fn geordnet(name: &str, xml: &str) {
        let mut leser = quick_xml::Reader::from_str(xml);
        // Je offenem Element: sein Name und die Stelle seines letzten Kinds in der Reihenfolge.
        let mut offen: Vec<(String, usize)> = Vec::new();
        loop {
            let ereignis = leser.read_event().unwrap_or_else(|f| panic!("{name} ist nicht wohlgeformt: {f}"));
            let (start, leer) = match &ereignis { Event::Start(s) => (Some(s), false), Event::Empty(s) => (Some(s), true), _ => (None, false) };
            if let Some(s) = start {
                let kind = s.name().as_ref().to_string();
                if let Some((eltern, letzte)) = offen.last_mut() {
                    if let Some((_, folge)) = REIHENFOLGE.iter().find(|(e, _)| e == eltern) {
                        let stelle = folge.iter().position(|k| k.split('|').any(|k| k == kind)).unwrap_or_else(|| panic!("{name}: <{kind}> in <{eltern}> ist nicht vorgesehen"));
                        assert!(stelle >= *letzte, "{name}: <{kind}> steht in <{eltern}> nach <{}>", folge[*letzte]);
                        *letzte = stelle;
                    }
                }
                if !leer { offen.push((kind, 0)); }
            }
            match ereignis {
                Event::End(_) => { offen.pop(); }
                Event::Eof => break,
                _ => {}
            }
        }
        assert!(offen.is_empty(), "{name}: nicht geschlossen: {offen:?}");
    }

    /// Ein Block ohne Kennung, die Formate nach ihrer Stelle geordnet (der Leser liefert sie in der
    /// Folge, in der sie enden).
    fn vergleichbar(b: &Block) -> (String, String, Value) {
        let mut d = b.daten.clone().unwrap_or(Value::Null);
        if let Some(formate) = d.get_mut("formate").and_then(Value::as_object_mut) {
            for l in formate.values_mut().filter_map(Value::as_array_mut) { l.sort_by_key(|f| (f["von"].as_u64(), f["art"].as_str().map(str::to_string))); }
        }
        (b.art.clone(), b.text.clone(), d)
    }

    /// Der Satzspiegel für den Vergleich mit dem Satz im Browser: dieselben Zahlen, aus denen das
    /// Dokument entsteht (Längen in Punkt).
    fn satz_als_json() -> Value {
        let m = |m: Mass| json!({
            "stil": m.stil, "grad": m.grad, "zeile": m.zeile, "davor": m.davor, "danach": m.danach,
            "gewicht": match m.gewicht { Gewicht::Normal => 400, Gewicht::Halbfett => 600, Gewicht::Fett => 700 },
            "kursiv": m.kursiv, "lage": match m.lage { Lage::Links => "left", Lage::Mitte => "center", Lage::Rechts => "right", Lage::Block => "justify" },
            "links": m.links, "rechts": m.rechts, "farbe": m.farbe,
        });
        json!({
            "titel": m(satz::TITEL), "ueberschrift": satz::UEBERSCHRIFT.map(m), "absatz": m(satz::ABSATZ), "liste": m(satz::LISTE), "schritt": m(satz::SCHRITT),
            "zitat": m(satz::ZITAT), "zitatquelle": m(satz::ZITATQUELLE), "infokasten": m(satz::INFOKASTEN), "tabelle": m(satz::TABELLE), "tabellenkopf": m(satz::TABELLENKOPF),
            "abbildung": m(satz::ABBILDUNG), "bildunterschrift": m(satz::BILDUNTERSCHRIFT), "fussnote": m(satz::FUSSNOTE), "seitenzahl": m(satz::SEITENZAHL),
            "akzent": satz::AKZENT, "kasten_grund": satz::KASTEN_GRUND, "linie": satz::LINIE, "linie_kopf": satz::LINIE_KOPF,
            "kasten_polster": satz::KASTEN_POLSTER, "tabelle_linie_aussen": satz::TABELLE_LINIE_AUSSEN, "tabelle_linie_innen": satz::TABELLE_LINIE_INNEN,
            "tabelle_polster": satz::TABELLE_POLSTER, "tabelle_abstand": satz::TABELLE_ABSTAND, "spalten_abstand": satz::SPALTEN_ABSTAND,
            "bild_text_anteile": satz::BILD_TEXT_ANTEILE, "bild_text_abstand": satz::BILD_TEXT_ABSTAND, "trennlinie": satz::TRENNLINIE,
            "listenblock_abstand": satz::LISTENBLOCK_ABSTAND, "bildhoehe": satz::BILDHOEHE,
        })
    }

    /// Ein langes Dokument mit allem, auf A4 mit Seitenzahlen. Mit `PUBLISHER_DOCX_PROBE=<Datei.docx>`
    /// schreibt der Test es dorthin (und seine Blöcke samt Satzspiegel als JSON daneben), zum Ansehen
    /// in Word oder LibreOffice und zum Vergleich mit dem Satz der Seitenansicht.
    #[test]
    fn ein_langes_dokument() {
        let (bloecke, bilder) = beispiel();
        let seite = Seite { seitenzahlen: true, ..Seite::default() };
        let roh = schreiben("Die Werkstatt am Hafen", &bloecke, &bilder, seite).unwrap();
        if let Ok(pfad) = std::env::var("PUBLISHER_DOCX_PROBE") {
            std::fs::write(&pfad, &roh).unwrap();
            std::fs::write(pfad.replace(".docx", ".json"), serde_json::to_vec_pretty(&json!({ "titel": "Die Werkstatt am Hafen", "bloecke": bloecke, "bilder": bilder.iter().map(|(k, b)| (k.clone(), json!([b.breite, b.hoehe]))).collect::<Map<String, Value>>(), "seite": { "masse": seite.masse(), "raender": seite.raender() }, "satz": satz_als_json() })).unwrap()).unwrap();
        }
        let a = Archiv::lesen(&roh).unwrap();
        // Jeder Teil ist wohlgeformt und hält die Reihenfolge des Schemas.
        let xml: Vec<&String> = a.dateien.keys().filter(|n| n.ends_with(".xml") || n.ends_with(".rels")).collect();
        assert_eq!(xml, ["[Content_Types].xml", "_rels/.rels", "docProps/core.xml", "word/_rels/document.xml.rels", "word/_rels/fontTable.xml.rels", "word/document.xml", "word/fontTable.xml", "word/footer1.xml", "word/footnotes.xml", "word/numbering.xml", "word/settings.xml", "word/styles.xml"]);
        for name in xml { geordnet(name, &teil(&a, name)); }
        // Jeder Teil hat seinen Inhaltstyp, jede Beziehung ihr Ziel, jede Kennung ist eindeutig und benutzt.
        let typen = teil(&a, "[Content_Types].xml");
        for name in a.dateien.keys().filter(|n| *n != "[Content_Types].xml") {
            let endung = name.rsplit('.').next().unwrap();
            assert!(typen.contains(&format!("PartName=\"/{name}\"")) || typen.contains(&format!("<Default Extension=\"{endung}\"")), "{name} ohne Inhaltstyp");
        }
        let (dokument, rels) = (teil(&a, "word/document.xml"), teil(&a, "word/_rels/document.xml.rels"));
        let mut kennungen = std::collections::HashSet::new();
        for r in rels.split("<Relationship ").skip(1) {
            let wert = |k: &str| r.split(&format!("{k}=\"")).nth(1).unwrap().split('"').next().unwrap().to_string();
            assert!(kennungen.insert(wert("Id")), "Kennung {} doppelt", wert("Id"));
            if !r.contains("TargetMode=\"External\"") { assert!(a.dateien.contains_key(&format!("word/{}", wert("Target"))), "Ziel {} fehlt", wert("Target")); }
        }
        for stelle in dokument.split("r:embed=\"").skip(1).chain(dokument.split("r:id=\"").skip(1)) {
            let id = stelle.split('"').next().unwrap();
            assert!(kennungen.contains(id), "Beziehung {id} fehlt");
        }
        // Alle sechs Schnitte, drei Bilder (jedes einmal), eine Fußnote, die Fußzeile.
        assert_eq!(a.dateien.keys().filter(|n| n.starts_with("word/fonts/")).count(), 6);
        assert_eq!(a.dateien.keys().filter(|n| n.starts_with("word/media/")).collect::<Vec<_>>(), ["word/media/bild1.png", "word/media/bild2.jpeg", "word/media/bild3.png"]);
        assert_eq!(teil(&a, "word/footnotes.xml").matches("<w:footnote w:id=").count(), 1);
        // Jede Formatvorlage, die der Text nennt, gibt es.
        let stile = teil(&a, "word/styles.xml");
        for stelle in dokument.split("<w:pStyle w:val=\"").skip(1).chain(dokument.split("<w:rStyle w:val=\"").skip(1)).chain(dokument.split("<w:tblStyle w:val=\"").skip(1)) {
            let id = stelle.split('"').next().unwrap();
            assert!(stile.contains(&format!("w:styleId=\"{id}\"")), "Formatvorlage {id} fehlt");
        }
        // Jede Liste, die der Text nennt, gibt es; nummerierte zählen über ihre Blöcke.
        let nummern = teil(&a, "word/numbering.xml");
        let l = listen(&dokument);
        for n in l.iter().filter(|n| **n > 0) { abstrakt(&nummern, *n); }
        assert_eq!(l.iter().filter(|n| **n == 1).count(), 3, "die drei nummerierten Blöcke sind eine Liste");
        assert_eq!(l.iter().filter(|n| **n == 2).count(), 3, "die drei Aufzählungspunkte ebenso");
        // Hin und zurück: Was die Schreibwerkstatt selbst setzt, kommt gleich wieder; Schritte und
        // Checkliste als Listen, die Bilder der Galerie als Abbildungen, Bausteine als Absätze.
        let g = docx_lesen::lesen(&roh).unwrap();
        assert_eq!(g.titel.as_deref(), Some("Die Werkstatt am Hafen"));
        assert!(g.hinweise.is_empty(), "{:?}", g.hinweise);
        assert_eq!(g.bilder.iter().map(|(n, b)| (n.as_str(), b.len())).collect::<Vec<_>>(), [("bild1.png", bilder["hof"].daten.len()), ("bild2.jpeg", bilder["presse"].daten.len()), ("bild3.png", bilder["papier"].daten.len())]);
        let nr = |id: &str| ["hof", "presse", "papier"].iter().position(|x| *x == id).unwrap();
        let mut erwartet: Vec<Block> = Vec::new();
        for block in bloecke.iter().take_while(|b| b.art != "karten") {
            let d = block.daten.clone().unwrap_or(Value::Null);
            match block.art.as_str() {
                "schritte" | "checkliste" => for zeile in block.text.split('\n') { erwartet.push(b("liste", zeile, if block.art == "schritte" { json!({ "nummeriert": true }) } else { Value::Null })) },
                "galerie" => for x in d["bilder"].as_array().unwrap() {
                    let mut neu = json!({ docx_lesen::BILD: nr(x["medien"].as_str().unwrap()) });
                    if let Some(alt) = x.get("alt") { neu["alt"] = alt.clone(); }
                    erwartet.push(b("abbildung", x.get("unterschrift").and_then(Value::as_str).unwrap_or(""), neu));
                },
                _ => {
                    let mut d = d;
                    if let Some(id) = d.get("medien").and_then(Value::as_str).map(str::to_string) {
                        d.as_object_mut().unwrap().remove("medien");
                        d[docx_lesen::BILD] = json!(nr(&id));
                    }
                    erwartet.push(b(&block.art, &block.text, d));
                }
            }
        }
        let gelesen: Vec<_> = g.bloecke.iter().take(erwartet.len()).map(vergleichbar).collect();
        let erwartet: Vec<_> = erwartet.iter().map(vergleichbar).collect();
        for (i, (g, e)) in gelesen.iter().zip(&erwartet).enumerate() { assert_eq!(g, e, "Block {i}"); }
        assert_eq!(gelesen.len(), erwartet.len());
        // Die Bausteine: ihr Text als Absätze, Zitate und Listenpunkte.
        let rest: Vec<(&str, &str)> = g.bloecke[erwartet.len()..].iter().map(|b| (b.art.as_str(), b.text.as_str())).collect();
        assert_eq!(rest, [
            ("absatz", "Kurse"), ("absatz", "Linolschnitt"), ("absatz", "Ein Wochenende, sechs Plätze."), ("absatz", "Buchbinden"), ("absatz", "Drei Abende, vier Plätze."),
            ("zitat", "Ich komme seit zwei Jahren und lerne jedes Mal etwas."),
            ("absatz", "Jahreskarte"), ("absatz", "120 Euro"), ("absatz", "Für alle offenen Werkbänke."), ("liste", "Papier inklusive"), ("liste", "Ein Druckstock zum Mitnehmen"), ("absatz", "Anfragen"),
        ]);
    }
}
