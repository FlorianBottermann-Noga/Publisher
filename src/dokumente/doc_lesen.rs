//! Ein Dokument von Word 97 bis 2003 (.doc) als Blöcke eines Texts lesen. Übernommen wird dasselbe
//! wie aus dem neuen Format (`docx_lesen`).
//!
//! Die Datei ist ein kleines Dateisystem (Compound File) mit Strömen: `WordDocument` enthält den
//! Text in Stücken, `0Table` oder `1Table` sagt, wo sie liegen und wie sie aussehen, `Data` enthält
//! Bilder. Der Aufbau steht in der offenen Beschreibung \[MS-DOC\] von Microsoft; die Namen der
//! Felder (`fcClx`, `sprmCFBold`) sind von dort. Jede Zahl aus der Datei kann falsch sein: Gelesen
//! wird nur über [`u16_bei`], [`u32_bei`] und [`stueck`], die außerhalb der Datei `None` geben.

use super::aufbau::{bildendung, kaputt, mit_passwort, note, symbol, Absatz, Aufbau, Gelesen, Marken, Richtung, Stilart, Tabelle, MAX_SPALTEN, MAX_ZEILEN};
use super::rtf_lesen::linkziel;
use crate::fehler::{Ergebnis, Fehler};
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};

/// So beginnt ein Compound File.
pub const KENNUNG: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
/// Höchstens so groß wird ein Strom gelesen (die Datei selbst hat höchstens 100 MB).
const MAX_STROM: u64 = 128 * 1024 * 1024;
/// So viele Zeichen Text hat ein Dokument höchstens; mehr fasst ein Text ohnehin nicht.
const MAX_ZEICHEN: usize = 8 * 1024 * 1024;

fn u16_bei(b: &[u8], i: usize) -> Option<u16> { b.get(i..i.checked_add(2)?).map(|x| u16::from_le_bytes([x[0], x[1]])) }
fn u32_bei(b: &[u8], i: usize) -> Option<u32> { b.get(i..i.checked_add(4)?).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]])) }
fn stueck(b: &[u8], von: usize, laenge: usize) -> Option<&[u8]> { b.get(von..von.checked_add(laenge)?) }

// ------------------------------------------------------------------ Eigenschaften (Sprm)

/// Geht die Eigenschaften einer Folge durch: Kennung und Wert. Hört auf, wo sie nicht mehr aufgeht.
fn eigenschaften(b: &[u8], mut f: impl FnMut(u16, &[u8])) {
    let mut i = 0;
    while let Some(sprm) = u16_bei(b, i) {
        i += 2;
        let laenge = match sprm >> 13 {
            0 | 1 => 1,
            2 | 4 | 5 => 2,
            3 => 4,
            7 => 3,
            _ => match sprm {
                // sprmTDefTable zählt in zwei Bytes und eines zu viel.
                0xD608 => { let Some(n) = u16_bei(b, i) else { return }; i += 2; (n as usize).saturating_sub(1) }
                _ => { let Some(&n) = b.get(i) else { return }; i += 1; n as usize }
            },
        };
        let Some(wert) = stueck(b, i, laenge) else { return };
        f(sprm, wert);
        i += laenge;
    }
}

fn zahl16(w: &[u8]) -> u16 { u16_bei(w, 0).unwrap_or(0) }

/// Die Zeichenformate eines Laufs.
#[derive(Clone, Copy, Default)]
struct Zeichen {
    marken: Marken,
    versteckt: bool,
    geloescht: bool,
    /// Ein Steuerzeichen (Bild, Fußnote) statt eines Buchstabens.
    besonders: bool,
    /// Wo das Bild in `Data` liegt.
    bild: Option<u32>,
    /// Die Schrift (Nummer in der Tabelle der Schriften) und, für ein eingefügtes Symbol, dessen Code.
    schrift: Option<u16>,
    symbol: Option<u16>,
}

impl Zeichen {
    /// `grund`: was die Zeichenvorlage sagt, `absatz`: was die Absatzvorlage sagt.
    fn anwenden(&mut self, b: &[u8], grund: &Zeichen, absatz: &Zeichen) {
        // 0 und 1 setzen; 0x80 heißt „wie die Vorlage“, 0x81 „umgekehrt“. Fett aus der Absatzvorlage
        // gehört zur Gestaltung (wie bei .docx) und wird kein Format des Texts.
        let marke = |w: &[u8], k: usize| match w.first() { Some(0) | None => false, Some(0x80) => grund.marken[k], Some(0x81) => !(grund.marken[k] || absatz.marken[k]), _ => true };
        let verborgen = grund.versteckt || absatz.versteckt;
        eigenschaften(b, |sprm, w| match sprm {
            0x0835 => self.marken[0] = marke(w, 0),
            0x0836 => self.marken[1] = marke(w, 1),
            0x2A3E => self.marken[2] = w.first().is_some_and(|k| *k != 0),
            0x0837 | 0x2A53 => self.marken[3] = marke(w, 3),
            0x083C => self.versteckt = match w.first() { Some(0) | None => false, Some(0x80) => verborgen, Some(0x81) => !verborgen, _ => true },
            // Beim Nachverfolgen von Änderungen gelöscht.
            0x0800 => self.geloescht = w.first().is_some_and(|k| *k != 0),
            0x0855 => self.besonders = w.first().is_some_and(|k| *k != 0),
            0x6A03 => { self.bild = u32_bei(w, 0); self.besonders = true; }
            0x4A4F => self.schrift = u16_bei(w, 0),
            0x6A09 => (self.schrift, self.symbol) = (u16_bei(w, 0), u16_bei(w, 2)),
            _ => {}
        });
    }
}

/// Die Eigenschaften eines Absatzes.
#[derive(Clone, Default)]
struct Satz {
    vorlage: u16,
    richtung: Option<Richtung>,
    liste: Option<u16>,
    ebene: Option<u8>,
    umbruch_davor: bool,
    in_tabelle: bool,
    zeilenende: bool,
    /// Eine Zelle oder Zeile einer Tabelle in der Tabelle.
    innen: bool,
    kanten: Vec<i32>,
}

impl Satz {
    fn anwenden(&mut self, b: &[u8]) {
        eigenschaften(b, |sprm, w| {
            let an = w.first().is_some_and(|x| *x != 0);
            match sprm {
                0x4600 => self.vorlage = zahl16(w),
                0x2403 | 0x2461 => self.richtung = match w.first() { Some(1) => Some(Richtung::Zentriert), Some(2) => Some(Richtung::Rechts), Some(3..=5) => Some(Richtung::Blocksatz), _ => None },
                0x2407 => self.umbruch_davor = an,
                0x460B => self.liste = Some(zahl16(w)),
                0x2640 => self.ebene = w.first().copied(),
                0x2416 => self.in_tabelle = an,
                0x2417 => self.zeilenende = an,
                0x244B | 0x244C => self.innen |= an,
                0xD608 => {
                    let n = w.first().copied().unwrap_or(0) as usize;
                    // Die erste Kante ist die linke der Zeile.
                    self.kanten = (1..=n.min(MAX_SPALTEN)).map_while(|i| u16_bei(w, 1 + 2 * i)).map(|k| i32::from(k as i16)).collect();
                }
                _ => {}
            }
        });
    }
}

// ------------------------------------------------------------------ Formatvorlagen und Listen

/// Eine Formatvorlage, fertig mit dem, was sie von ihrer Basis hat.
#[derive(Clone, Default)]
struct Vorlage {
    art: Stilart,
    liste: Option<u16>,
    zeichen: Zeichen,
}

/// Eine Vorlage, wie sie in der Datei steht.
struct Rohe<'a> {
    absatz: bool,
    basis: u16,
    name: String,
    papx: &'a [u8],
    chpx: &'a [u8],
}

fn vorlagen(b: &[u8]) -> Vec<Vorlage> {
    let Some(kopf) = u16_bei(b, 0).map(usize::from) else { return Vec::new() };
    let (anzahl, basisgroesse) = (u16_bei(b, 2).unwrap_or(0) as usize, u16_bei(b, 4).unwrap_or(10) as usize);
    let mut i = 2 + kopf;
    let mut roh: Vec<Option<Rohe>> = Vec::new();
    for _ in 0..anzahl.min(4096) {
        let Some(laenge) = u16_bei(b, i).map(usize::from) else { break };
        let eintrag = stueck(b, i + 2, laenge);
        i += 2 + laenge;
        roh.push(eintrag.and_then(|s| eine_vorlage(s, basisgroesse)));
    }
    let kette = |n: usize| std::iter::successors(roh.get(n).and_then(Option::as_ref), |v| roh.get(v.basis as usize).and_then(Option::as_ref)).take(12).collect::<Vec<_>>();
    (0..roh.len()).map(|n| {
        let k = kette(n);
        let mut v = Vorlage::default();
        let (mut satz, mut zeichen) = (Satz::default(), Zeichen::default());
        for r in k.iter().rev() {
            satz.anwenden(r.papx);
            let grund = zeichen;
            zeichen.anwenden(r.chpx, &grund, &Zeichen::default());
        }
        v.zeichen = zeichen;
        v.liste = satz.liste;
        v.art = k.iter().filter(|r| r.absatz).find_map(|r| Stilart::nach_name(&r.name)).or_else(|| satz.ebene.filter(|e| *e < 9).map(|e| Stilart::ueberschrift(e + 1))).unwrap_or_default();
        v
    }).collect()
}

fn eine_vorlage(s: &[u8], basisgroesse: usize) -> Option<Rohe<'_>> {
    let eingebaut = u16_bei(s, 0)? & 0x0FFF;
    let art_basis = u16_bei(s, 2)?;
    let teile = u16_bei(s, 4)? & 0x000F;
    let absatz = art_basis & 0x000F == 1;
    let n = u16_bei(s, basisgroesse)? as usize;
    let mut name: String = char::decode_utf16((0..n).map_while(|k| u16_bei(s, basisgroesse + 2 + 2 * k))).map(|c| c.unwrap_or(' ')).collect();
    // Eingebaute Vorlagen nach ihrer Nummer: Im Namen kann ein eigener Zusatz stehen.
    match eingebaut {
        1..=9 => name = format!("heading {eingebaut}"),
        34 => name = "caption".into(),
        62 => name = "title".into(),
        84 => name = "block text".into(),
        180 | 181 => name = "quote".into(),
        _ => {}
    }
    let mut i = basisgroesse + 2 + 2 * n + 2;
    let mut upx = || -> Option<&[u8]> {
        let l = u16_bei(s, i)? as usize;
        let d = stueck(s, i + 2, l)?;
        // Jeder Teil beginnt an einer geraden Stelle.
        i += 2 + l + l % 2;
        Some(d)
    };
    let (papx, chpx): (&[u8], &[u8]) = match (absatz, teile) {
        (true, _) => { let p = upx().and_then(|p| p.get(2..)).unwrap_or(&[]); (p, upx().unwrap_or(&[])) }
        (false, 1..) if art_basis & 0x000F == 2 => (&[], upx().unwrap_or(&[])),
        _ => (&[], &[]),
    };
    Some(Rohe { absatz, basis: art_basis >> 4, name, papx, chpx })
}

/// Die Listen nach ihrer Nummer im Absatz (ab 1): nummeriert oder nicht, nach der ersten Ebene.
fn listen(tabelle: &[u8], lst: (usize, usize), lfo: (usize, usize)) -> Vec<bool> {
    let mut arten: HashMap<u32, bool> = HashMap::new();
    let anzahl = u16_bei(tabelle, lst.0).unwrap_or(0) as usize;
    // Nach den Listen folgen ihre Ebenen, außerhalb der genannten Länge.
    let mut i = lst.0 + lst.1;
    if lst.1 > 0 {
        'listen: for n in 0..anzahl.min(4096) {
            let Some(kopf) = stueck(tabelle, lst.0 + 2 + 28 * n, 28) else { break };
            let einfach = kopf[26] & 1 != 0;
            for ebene in 0..if einfach { 1 } else { 9 } {
                let Some(l) = stueck(tabelle, i, 28) else { break 'listen };
                if ebene == 0 { arten.insert(u32_bei(kopf, 0).unwrap_or(0), !matches!(l[4], 23 | 255)); }
                i += 28 + l[24] as usize + l[25] as usize;
                let Some(text) = u16_bei(tabelle, i) else { break 'listen };
                i += 2 + 2 * text as usize;
            }
        }
    }
    let anzahl = if lfo.1 > 0 { u32_bei(tabelle, lfo.0).unwrap_or(0) as usize } else { 0 };
    (0..anzahl.min(4096)).map_while(|n| u32_bei(tabelle, lfo.0 + 4 + 16 * n)).map(|id| arten.get(&id).copied().unwrap_or(false)).collect()
}

/// Die Namen der Schriften in der Reihenfolge ihrer Nummern.
fn schriften(tabelle: &[u8], ffn: (usize, usize)) -> Vec<String> {
    let b = stueck(tabelle, ffn.0, ffn.1).unwrap_or(&[]);
    let mut i = 4;
    (0..u16_bei(b, 0).unwrap_or(0).min(4096)).map_while(|_| {
        let n = *b.get(i)? as usize;
        let eine = stueck(b, i + 1, n)?;
        i += 1 + n;
        // Vor dem Namen stehen 39 Bytes Angaben zur Schrift.
        Some(String::from_utf16_lossy(&(0..).map_while(|k| u16_bei(eine, 39 + 2 * k)).take_while(|z| *z != 0).collect::<Vec<_>>()))
    }).collect()
}

// ------------------------------------------------------------------ Der Text und seine Stücke

/// Ein Stück Text: von Zeichen `cp` an, in der Datei ab `fc`, ein oder zwei Bytes je Zeichen.
struct Textstueck {
    cp: usize,
    ende: usize,
    fc: usize,
    schmal: bool,
}

/// Ein Bereich der Datei mit denselben Eigenschaften.
type Lauf<'a> = (usize, usize, &'a [u8]);

/// Die Läufe aus den Formatseiten (je 512 Bytes). `breite`: Bytes je Verweis auf die Eigenschaften.
fn laeufe<'a>(haupt: &'a [u8], tabelle: &[u8], plc: (usize, usize), breite: usize) -> Vec<Lauf<'a>> {
    let n = plc.1.saturating_sub(4) / 8;
    let mut aus = Vec::new();
    // Mehr Formatseiten, als die Datei Seiten hat, gibt es nicht.
    for k in 0..n.min(haupt.len() / 512) {
        let Some(seite) = u32_bei(tabelle, plc.0 + 4 * (n + 1) + 4 * k).and_then(|p| stueck(haupt, (p as usize & 0x003F_FFFF) * 512, 512)) else { continue };
        let anzahl = seite[511] as usize;
        for r in 0..anzahl {
            let (Some(von), Some(bis)) = (u32_bei(seite, 4 * r), u32_bei(seite, 4 * r + 4)) else { break };
            let verweis = seite.get(4 * (anzahl + 1) + breite * r).copied().unwrap_or(0) as usize * 2;
            let daten: &[u8] = if verweis == 0 {
                &[]
            } else if breite == 1 {
                seite.get(verweis).and_then(|l| stueck(seite, verweis + 1, *l as usize)).unwrap_or(&[])
            } else {
                match seite.get(verweis).copied() {
                    Some(0) => seite.get(verweis + 1).and_then(|l| stueck(seite, verweis + 2, *l as usize * 2)).unwrap_or(&[]),
                    Some(l) => stueck(seite, verweis + 1, l as usize * 2 - 1).unwrap_or(&[]),
                    None => &[],
                }
            };
            aus.push((von as usize, bis as usize, daten));
        }
    }
    aus.sort_by_key(|l| l.0);
    aus
}

fn lauf_bei<'a>(l: &[Lauf<'a>], fc: usize) -> Option<(usize, &'a [u8])> {
    let i = l.partition_point(|x| x.0 <= fc).checked_sub(1)?;
    (fc < l[i].1).then(|| (i, l[i].2))
}

/// Eine Folge von Stellen im Text (`PLC`) mit `breite` Bytes Daten je Eintrag, so weit sie aufsteigt:
/// Was dahinter kommt, überlappte sich.
fn stellen(tabelle: &[u8], plc: (usize, usize), breite: usize) -> Vec<usize> {
    let n = plc.1.saturating_sub(4) / (4 + breite);
    let mut letzte = 0;
    (0..=n.min(100_000)).map_while(|i| u32_bei(tabelle, plc.0 + 4 * i)).map(|c| c as usize).take_while(|c| *c >= std::mem::replace(&mut letzte, *c)).collect()
}

/// Was an einer Stelle des Texts hängt, statt in ihm zu stehen.
enum Form {
    /// Ein Bild und sein Alternativtext.
    Bild(Vec<u8>, String),
    /// Ein Bild in einem Format, das die Website nicht zeigt (WMF, EMF).
    Grafik,
    /// Ein Textfeld: von Zeichen, bis Zeichen.
    Text(usize, usize),
}

struct Leser<'a> {
    haupt: &'a [u8],
    daten: &'a [u8],
    stuecke: Vec<Textstueck>,
    zeichenlaeufe: Vec<Lauf<'a>>,
    absatzlaeufe: Vec<Lauf<'a>>,
    vorlagen: Vec<Vorlage>,
    listen: Vec<bool>,
    /// Die Namen der Schriften.
    schriften: Vec<String>,
    /// Fuß- und Endnoten: Stelle im Text → Text.
    noten: HashMap<usize, String>,
    /// Schwebende Bilder und Textfelder: Stelle im Text → was dort hängt.
    formen: HashMap<usize, Vec<Form>>,
    /// Stellen, an denen ein Abschnitt endet (kein Seitenumbruch von Hand).
    abschnitte: HashSet<usize>,
    aus: Aufbau,
}

impl<'a> Leser<'a> {
    /// Das Zeichen an der Stelle `cp` und wo es in der Datei steht.
    fn zeichen(&self, s: &Textstueck, cp: usize) -> Option<(u16, usize)> {
        let k = cp - s.cp;
        if !s.schmal {
            let fc = s.fc + 2 * k;
            return u16_bei(self.haupt, fc).map(|c| (c, fc));
        }
        let b = *self.haupt.get(s.fc + k)?;
        // Schmale Stücke stehen in Windows-1252; Steuerzeichen bleiben, was sie sind.
        let c = if (0x80..0xA0).contains(&b) { encoding_rs::WINDOWS_1252.decode_without_bom_handling(&[b]).0.chars().next().map_or(u16::from(b), |c| c as u16) } else { u16::from(b) };
        Some((c, s.fc + k))
    }

    /// Ruft `f` für jedes Zeichen von `von` bis `bis`: Stelle, Zeichen, Ort in der Datei.
    fn jedes(&self, von: usize, bis: usize, mut f: impl FnMut(usize, u16, usize)) {
        let ab = self.stuecke.partition_point(|s| s.ende <= von);
        for s in self.stuecke[ab..].iter().take_while(|s| s.cp < bis) {
            for cp in s.cp.max(von)..s.ende.min(bis) {
                let Some((c, fc)) = self.zeichen(s, cp) else { break };
                f(cp, c, fc);
            }
        }
    }

    /// Text ohne Steuerzeichen und ohne die Anweisungen der Felder (für Fußnoten und Kopfzeilen).
    /// `ohne_felder`: auch ohne ihre Ergebnisse.
    fn nur_text(&self, von: usize, bis: usize, ohne_felder: bool) -> String {
        let mut aus: Vec<u16> = Vec::new();
        let mut felder: Vec<bool> = Vec::new();
        self.jedes(von, bis, |_, c, _| match c {
            0x13 => felder.push(true),
            0x14 => if let Some(f) = felder.last_mut() { *f = ohne_felder },
            0x15 => { felder.pop(); }
            _ if felder.contains(&true) => {}
            0x07 | 0x09 | 0x0B | 0x0C | 0x0D => aus.push(u16::from(b' ')),
            0x1E => aus.push(u16::from(b'-')),
            0..=0x1F => {}
            c => aus.push(c),
        });
        String::from_utf16_lossy(&aus)
    }

    fn satz(&self, fc: usize) -> Satz {
        let mut s = Satz::default();
        let Some((_, b)) = lauf_bei(&self.absatzlaeufe, fc) else { return s };
        s.vorlage = zahl16(b);
        if let Some(e) = b.get(2..) {
            s.anwenden(e);
            // Viele Eigenschaften (breite Tabellen) stehen ausgelagert in `Data`.
            eigenschaften(e, |sprm, w| if matches!(sprm, 0x6645 | 0x6646) {
                let ort = u32_bei(w, 0).unwrap_or(0) as usize;
                if let Some(d) = u16_bei(self.daten, ort).and_then(|n| stueck(self.daten, ort + 2, n as usize)) { s.anwenden(d); }
            });
        }
        s
    }

    /// Das Format eines Laufs mit den Eigenschaften `b`, der bei `fc` in der Datei steht.
    fn zeichenformat(&self, b: &[u8], fc: usize) -> Zeichen {
        let absatz = self.vorlagen.get(self.satz(fc).vorlage as usize).map(|v| v.zeichen).unwrap_or_default();
        // Zuerst die Zeichenvorlage, dann was direkt am Text steht.
        let mut z = Zeichen::default();
        eigenschaften(b, |sprm, w| if sprm == 0x4A30 { if let Some(v) = self.vorlagen.get(zahl16(w) as usize) { z = v.zeichen; } });
        let grund = z;
        z.versteckt |= absatz.versteckt;
        z.anwenden(b, &grund, &absatz);
        z
    }

    /// Liest die Zeichen von `von` bis `bis` als Blöcke: den Haupttext, ein Textfeld.
    fn text(&mut self, von: usize, bis: usize) -> Ergebnis<()> {
        // Der Text als Folge: Stelle, Zeichen, Ort. Kopiert, damit der Aufbau frei schreiben kann.
        let mut folge: Vec<(usize, u16, usize)> = Vec::new();
        self.jedes(von, bis, |cp, c, fc| folge.push((cp, c, fc)));
        let mut a = Absatz::default();
        let mut tabelle: Vec<(Vec<Absatz>, Vec<i32>)> = Vec::new();
        let mut tabellen_bilder: Vec<(usize, String)> = Vec::new();
        let (mut zellen, mut zelle): (Vec<Absatz>, Absatz) = Default::default();
        // Textfelder, die am Absatz hängen.
        let mut kaesten: Vec<(usize, usize)> = Vec::new();
        // Offene Felder: ihre Anweisung und wo ihr Ergebnis beginnt.
        let mut felder: Vec<(Vec<u16>, Option<usize>)> = Vec::new();
        let mut format = (usize::MAX, Zeichen::default());
        let mut puffer: Vec<u16> = Vec::new();
        for (nr, &(cp, c, fc)) in folge.iter().enumerate() {
            let lauf = lauf_bei(&self.zeichenlaeufe, fc);
            let n = lauf.map_or(usize::MAX - 1, |l| l.0);
            let steuert = c < 0x20;
            if n != format.0 || steuert {
                if !puffer.is_empty() { a.anhaengen(&String::from_utf16_lossy(&std::mem::take(&mut puffer)), format.1.marken); }
                if n != format.0 { format = (n, self.zeichenformat(lauf.map_or(&[], |l| l.1), fc)); }
            }
            let z = format.1;
            // In der Anweisung eines Felds (`HYPERLINK …`, `PAGE`) steht kein Text.
            if let Some((anweisung, None)) = felder.last_mut() {
                match c {
                    0x13 => felder.push((Vec::new(), None)),
                    0x14 => { let von = a.laenge; if let Some(f) = felder.last_mut() { f.1 = Some(von); } }
                    0x15 => { felder.pop(); }
                    _ => if anweisung.len() < 8192 { anweisung.push(c) },
                }
                continue;
            }
            match c {
                0x13 => felder.push((Vec::new(), None)),
                0x14 => {}
                0x15 => if let Some((anweisung, Some(von))) = felder.pop() {
                    if let Some(l) = linkziel(&String::from_utf16_lossy(&anweisung)) { a.link_aus_feld(von, &l); }
                },
                // Ein Absatz, eine Zelle, eine Zeile oder ein Seitenumbruch endet.
                0x07 | 0x0C | 0x0D => {
                    if let Some((anweisung, Some(von))) = felder.last_mut() {
                        if let Some(l) = linkziel(&String::from_utf16_lossy(anweisung)) { a.link_aus_feld(*von, &l); }
                        *von = 0;
                    }
                    // Im nächsten Absatz gilt derselbe Lauf vielleicht mit einer anderen Vorlage.
                    format.0 = usize::MAX;
                    let s = self.satz(fc);
                    let mut fertig = std::mem::take(&mut a);
                    fertig.ende();
                    self.einrichten(&mut fertig, &s);
                    if s.in_tabelle {
                        for (von, bis) in std::mem::take(&mut kaesten) {
                            let mut k = Absatz::default();
                            k.anhaengen(note(&self.nur_text(von, bis, false)).as_str(), [false; 4]);
                            fertig.anfuegen(k, " ");
                        }
                        if s.zeilenende && !s.innen {
                            if tabelle.len() >= MAX_ZEILEN { return Err(Fehler::zu_gross("Eine Tabelle des Dokuments ist zu groß.")); }
                            tabelle.push((std::mem::take(&mut zellen), s.kanten));
                        } else {
                            tabellen_bilder.append(&mut fertig.bilder);
                            zelle.in_zelle(fertig);
                            if c == 0x07 && !s.innen {
                                let z = std::mem::take(&mut zelle);
                                if zellen.len() < MAX_SPALTEN { zellen.push(z); }
                            }
                        }
                        continue;
                    }
                    self.tabelle(&mut tabelle, &mut zellen, &mut zelle, &mut tabellen_bilder);
                    // Ein Seitenumbruch steht in einem Absatz, der danach weitergeht.
                    if c == 0x0C { self.aus.rest(fertig); } else { self.aus.absatz(fertig); }
                    for (von, bis) in std::mem::take(&mut kaesten) { self.text(von, bis)?; }
                    if c == 0x0C && !self.abschnitte.contains(&(cp + 1)) && nr + 1 < folge.len() { self.aus.umbruch(); a.teil = true; }
                    self.aus.grenze()?;
                }
                _ if z.versteckt || z.geloescht => {}
                0x0B => { a.marken(z.marken); a.zeile(); }
                0x09 | 0x0E => a.anhaengen(" ", z.marken),
                0x1E => a.anhaengen("-", z.marken),
                0x01 if z.besonders => if let Some(ort) = z.bild {
                    match bild_in_daten(self.daten, ort as usize) {
                        Some((b, alt)) => if let Some(n) = self.aus.bild_aus_bytes(b.to_vec()) { a.bilder.push((n, alt)); },
                        // In einem Feld `SHAPE` steht das Bild selbst als Form daneben.
                        None if felder.last().is_some_and(|f| String::from_utf16_lossy(&f.0).trim_start().starts_with("SHAPE")) => {}
                        None => self.aus.nicht_uebernommen += 1,
                    }
                },
                0x08 if z.besonders => for f in self.formen.remove(&cp).unwrap_or_default() {
                    match f {
                        Form::Bild(b, alt) => if let Some(n) = self.aus.bild_aus_bytes(b) { a.bilder.push((n, alt)); },
                        Form::Grafik => self.aus.nicht_uebernommen += 1,
                        Form::Text(von, bis) => kaesten.push((von, bis)),
                    }
                },
                0x02 if z.besonders => if let Some(t) = self.noten.get(&cp) { a.marken(z.marken); a.fussnote(t); },
                // Eine Note mit eigenem Zeichen steht vor ihrem Zeichen.
                0..=0x1F => {}
                _ if z.symbol.is_some() || (0xE000..=0xF8FF).contains(&c) => {
                    let schrift = z.schrift.and_then(|s| self.schriften.get(s as usize)).map_or("", String::as_str);
                    if let Some(s) = symbol(schrift, u32::from(z.symbol.unwrap_or(c))) { puffer.extend_from_slice(s.encode_utf16(&mut [0; 2])); }
                }
                c => puffer.push(c),
            }
        }
        if !puffer.is_empty() { a.anhaengen(&String::from_utf16_lossy(&puffer), format.1.marken); }
        a.ende();
        self.tabelle(&mut tabelle, &mut zellen, &mut zelle, &mut tabellen_bilder);
        self.aus.rest(a);
        for (von, bis) in kaesten { self.text(von, bis)?; }
        Ok(())
    }

    /// Schließt eine Tabelle ab. Fehlt der letzten Zeile ihr Ende oder der letzten Zelle ihr Zeichen,
    /// geht ihr Text trotzdem nicht verloren.
    fn tabelle(&mut self, zeilen: &mut Vec<(Vec<Absatz>, Vec<i32>)>, zellen: &mut Vec<Absatz>, zelle: &mut Absatz, bilder: &mut Vec<(usize, String)>) {
        if !zellen.is_empty() { zeilen.push((std::mem::take(zellen), Vec::new())); }
        let mut rest = std::mem::take(zelle);
        if zeilen.is_empty() { rest.bilder.append(bilder); } else { self.aus.tabelle(Tabelle::aus_kanten(std::mem::take(zeilen)), std::mem::take(bilder)); }
        self.aus.rest(rest);
    }

    fn einrichten(&self, a: &mut Absatz, s: &Satz) {
        let v = self.vorlagen.get(s.vorlage as usize);
        a.art = v.map(|v| v.art).unwrap_or_default();
        if a.art == Stilart::Absatz { if let Some(e) = s.ebene.filter(|e| *e < 9) { a.art = Stilart::ueberschrift(e + 1); } }
        let liste = s.liste.or_else(|| v.and_then(|v| v.liste)).filter(|l| *l != 0 && *l < 2047);
        a.liste = liste.map(|l| self.listen.get(l as usize - 1).copied().unwrap_or(false));
        a.richtung = s.richtung;
        a.umbruch_davor = s.umbruch_davor;
    }
}

// ------------------------------------------------------------------ Bilder

/// Sucht in einer Folge von Zeichnungssätzen (`OfficeArt`) das erste Bild, das die Website zeigen
/// kann. Container öffnet es, begrenzt tief.
fn bild_in(b: &[u8], tiefe: usize) -> Option<&[u8]> {
    let mut i = 0;
    while let (Some(kopf), Some(typ), Some(laenge)) = (u16_bei(b, i), u16_bei(b, i + 2), u32_bei(b, i + 4)) {
        let inhalt = b.get(i + 8..)?;
        let inhalt = &inhalt[..inhalt.len().min(laenge as usize)];
        let gefunden = match typ {
            0xF007 => inhalt.get(33).and_then(|n| inhalt.get(36 + *n as usize..)).and_then(|r| bild_in(r, tiefe + 1)),
            // Vor dem Bild steht ein Kopf, je nach Art verschieden lang: Gesucht wird sein Anfang.
            0xF018..=0xF117 => (16..=64).find_map(|k| inhalt.get(k..).filter(|r| bildendung(r).is_some())),
            _ if kopf & 0x000F == 0x000F && tiefe < 8 => bild_in(inhalt, tiefe + 1),
            _ => None,
        };
        if gefunden.is_some() { return gefunden; }
        i = i.checked_add(8 + laenge as usize)?;
    }
    None
}

/// Ein Bild im Fluss des Texts: ein Kopf (`PICF`), dann Zeichnungssätze.
fn bild_in_daten(daten: &[u8], ort: usize) -> Option<(&[u8], String)> {
    let laenge = u32_bei(daten, ort)? as usize;
    let kopf = u16_bei(daten, ort + 4)? as usize;
    let b = stueck(daten, ort, laenge)?.get(kopf..)?;
    // Ein Bild aus einer Datei (`MM_SHAPEFILE`) nennt zuerst deren Namen.
    let name = if u16_bei(daten, ort + 6)? == 0x66 { 1 + *b.first()? as usize } else { 0 };
    let b = b.get(name..)?;
    let mut alt = String::new();
    saetze(b, 0, &mut |kopf, typ, inhalt| if typ == 0xF00B { if let Some(t) = beschreibung(kopf, inhalt) { alt = t; } });
    Some((bild_in(b, 0)?, alt))
}

/// Geht Zeichnungssätze durch, auch in Containern: Kopf, Art und Inhalt.
fn saetze(b: &[u8], tiefe: usize, f: &mut impl FnMut(u16, u16, &[u8])) {
    let mut i = 0;
    while let (Some(kopf), Some(typ), Some(laenge)) = (u16_bei(b, i), u16_bei(b, i + 2), u32_bei(b, i + 4)) {
        let Some(rest) = b.get(i + 8..) else { return };
        let inhalt = &rest[..rest.len().min(laenge as usize)];
        f(kopf, typ, inhalt);
        if kopf & 0x000F == 0x000F && tiefe < 16 { saetze(inhalt, tiefe + 1, f); }
        let Some(n) = i.checked_add(8 + laenge as usize) else { return };
        i = n;
    }
}

/// Die Beschreibung einer Form (`wzDescription`): Lange Werte stehen hinter der Liste der
/// Eigenschaften, in ihrer Reihenfolge.
fn beschreibung(kopf: u16, inhalt: &[u8]) -> Option<String> {
    let anzahl = usize::from(kopf >> 4);
    let mut ort = 6 * anzahl;
    for k in 0..anzahl {
        let (art, wert) = (u16_bei(inhalt, 6 * k)?, u32_bei(inhalt, 6 * k + 2)? as usize);
        if art & 0x8000 == 0 { continue; }
        if art & 0x3FFF == 0x0381 {
            let t = stueck(inhalt, ort, wert)?;
            return Some(String::from_utf16_lossy(&t.as_chunks().0.iter().map(|z| u16::from_le_bytes(*z)).take_while(|z| *z != 0).collect::<Vec<_>>()));
        }
        ort = ort.checked_add(wert)?;
    }
    None
}

/// Die schwebenden Bilder und Textfelder. Die Stellen nennen eine Form oder Gruppe, die Form eine
/// Nummer im Vorrat der Bilder, der Vorrat einen Ort in `WordDocument`. `kaesten`: Form → ihr Text.
fn schwebende(haupt: &[u8], tabelle: &[u8], spa: (usize, usize), dgg: (usize, usize), kaesten: &HashMap<u32, (usize, usize)>) -> HashMap<usize, Vec<Form>> {
    let Some(b) = stueck(tabelle, dgg.0, dgg.1) else { return HashMap::new() };
    let mut vorrat: Vec<Option<Vec<u8>>> = Vec::new();
    // Nummer der Form → Nummer ihres Bilds und Alternativtext.
    let mut formen: HashMap<u32, (usize, String)> = HashMap::new();
    // Alle Formen der Reihe nach, mit der Gruppe, in der sie stehen (sonst sie selbst).
    let mut reihe: Vec<(u32, u32)> = Vec::new();
    let (mut form, mut blatt, mut gruppe): (u32, bool, (u32, HashSet<u32>)) = Default::default();
    let mut lesen = |kopf: u16, typ: u16, inhalt: &[u8]| match typ {
        0xF007 => {
            let ort = u32_bei(inhalt, 28).unwrap_or(u32::MAX) as usize;
            let bild = bild_in(inhalt.get(36..).unwrap_or(&[]), 0).or_else(|| bild_in(haupt.get(ort..).and_then(|r| u32_bei(r, 4).and_then(|l| stueck(r, 0, 8 + l as usize))).unwrap_or(&[]), 0));
            vorrat.push(bild.map(<[u8]>::to_vec));
        }
        // Die erste Gruppe einer Zeichnung ist das Blatt mit allen Formen.
        0xF002 => blatt = true,
        0xF003 if blatt => blatt = false,
        0xF003 => {
            let mut ids = Vec::new();
            saetze(inhalt, 0, &mut |_, t, i| if t == 0xF00A { ids.extend(u32_bei(i, 0)); });
            // Eine Gruppe in der Gruppe gehört zur äußeren.
            if let Some(erste) = ids.first().filter(|i| !gruppe.1.contains(i)) { gruppe = (*erste, ids.iter().copied().collect()); }
        }
        0xF00A => {
            form = u32_bei(inhalt, 0).unwrap_or(0);
            if reihe.len() < 20_000 { reihe.push((form, if gruppe.1.contains(&form) { gruppe.0 } else { form })); }
        }
        0xF00B => for k in 0..inhalt.len() / 6 {
            // Eigenschaft `pib`: die Nummer des Bilds, ab 1.
            if u16_bei(inhalt, 6 * k).is_some_and(|n| n & 0x3FFF == 0x0104) {
                if let Some(n) = u32_bei(inhalt, 6 * k + 2).filter(|n| *n > 0) { formen.insert(form, (n as usize - 1, beschreibung(kopf, inhalt).unwrap_or_default())); }
            }
        },
        _ => {}
    };
    // Zuerst der Vorrat, dann je Zeichnung ein Byte (Haupttext oder Kopfzeilen) und ihre Formen.
    let erste = u32_bei(b, 4).map_or(0, |l| 8usize.saturating_add(l as usize));
    saetze(stueck(b, 0, erste).unwrap_or(&[]), 0, &mut lesen);
    let mut i = erste;
    while let Some(l) = u32_bei(b, i.saturating_add(5)) {
        let ganz = 8usize.saturating_add(l as usize);
        saetze(stueck(b, i + 1, ganz).unwrap_or(&[]), 0, &mut lesen);
        i = i.saturating_add(1).saturating_add(ganz);
    }
    let n = spa.1.saturating_sub(4) / 30;
    let mut haengt: HashMap<u32, Vec<u32>> = HashMap::new();
    for (form, gruppe) in reihe { haengt.entry(gruppe).or_default().push(form); }
    (0..n.min(10_000)).filter_map(|k| {
        let cp = u32_bei(tabelle, spa.0 + 4 * k)? as usize;
        let id = u32_bei(tabelle, spa.0 + 4 * (n + 1) + 26 * k)?;
        let inhalt = haengt.remove(&id)?.into_iter().flat_map(|f| {
            let bild = formen.get(&f).map(|(nr, alt)| match vorrat.get(*nr) { Some(Some(b)) => Form::Bild(b.clone(), alt.clone()), _ => Form::Grafik });
            [bild, kaesten.get(&f).map(|(von, bis)| Form::Text(*von, *bis))]
        });
        Some((cp, inhalt.flatten().collect()))
    }).collect()
}

// ------------------------------------------------------------------ Die Datei

/// Liest ein Dokument von Word 97 bis 2003.
pub fn lesen(roh: &[u8]) -> Ergebnis<Gelesen> {
    let mut datei = cfb::CompoundFile::open(Cursor::new(roh)).map_err(|_| kaputt())?;
    let mut strom = |name: &str| -> Option<Vec<u8>> {
        let mut b = Vec::new();
        datei.open_stream(name).ok()?.take(MAX_STROM).read_to_end(&mut b).ok()?;
        Some(b)
    };
    // Ein .docx mit Passwort steckt in derselben Hülle.
    if strom("EncryptedPackage").is_some() { return Err(mit_passwort()); }
    let haupt = strom("WordDocument").ok_or_else(kaputt)?;
    let (kennung, fassung, merker) = (u16_bei(&haupt, 0), u16_bei(&haupt, 2).unwrap_or(0), u16_bei(&haupt, 10).unwrap_or(0));
    if kennung != Some(0xA5EC) || fassung < 0x00C1 {
        return Err(Fehler::ungueltig("Dieses Dokument stammt aus einer sehr alten Fassung von Word (vor 1997). Öffne es in LibreOffice und speichere es dort als .docx."));
    }
    if merker & 0x0100 != 0 { return Err(mit_passwort()); }
    let tabelle = strom(if merker & 0x0200 != 0 { "1Table" } else { "0Table" }).ok_or_else(kaputt)?;
    let daten = strom("Data").unwrap_or_default();
    let eigenschaften = strom("\u{5}SummaryInformation").unwrap_or_default();

    // Der Kopf nennt für jeden Teil Ort und Länge in der Tabelle, ab Byte 154.
    let teil = |n: usize| -> (usize, usize) { (u32_bei(&haupt, 154 + 8 * n).unwrap_or(0) as usize, u32_bei(&haupt, 158 + 8 * n).unwrap_or(0) as usize) };
    // So viele Zeichen haben Haupttext, Fußnoten, Kopfzeilen, Makros, Kommentare und Endnoten; sie
    // stehen in dieser Reihenfolge hintereinander.
    let laenge = |ort: usize| u32_bei(&haupt, ort).unwrap_or(0) as usize;
    let (text, fuss, kopf, makro, kommentar, endnoten) = (laenge(0x4C), laenge(0x50), laenge(0x54), laenge(0x58), laenge(0x5C), laenge(0x60));
    let kasten = laenge(0x64);
    if text > MAX_ZEICHEN { return Err(Fehler::zu_gross("Das Dokument ist zu lang für einen Text.")); }

    // Die Textfelder stehen nach den Endnoten; zu jedem gehört die Nummer seiner Form.
    let ab = [text, fuss, kopf, makro, kommentar, endnoten].into_iter().fold(0usize, usize::saturating_add);
    let grenzen = stellen(&tabelle, teil(56), 22);
    let kaesten = grenzen.windows(2).enumerate().filter(|(_, g)| g[0] < g[1] && g[1] <= kasten).filter_map(|(k, g)| {
        let form = u32_bei(&tabelle, teil(56).0 + 4 * grenzen.len() + 22 * k + 14)?;
        // Jedes Feld endet mit einem Absatz, der nicht zum Text gehört.
        Some((form, (ab.saturating_add(g[0]), ab.saturating_add(g[1]) - 1)))
    }).collect();

    let mut l = Leser {
        haupt: &haupt,
        daten: &daten,
        stuecke: textstuecke(&tabelle, teil(33)).ok_or_else(kaputt)?,
        zeichenlaeufe: laeufe(&haupt, &tabelle, teil(12), 1),
        absatzlaeufe: laeufe(&haupt, &tabelle, teil(13), 13),
        vorlagen: { let (ort, n) = teil(1); vorlagen(stueck(&tabelle, ort, n).unwrap_or(&[])) },
        listen: listen(&tabelle, teil(73), teil(74)),
        schriften: schriften(&tabelle, teil(15)),
        noten: HashMap::new(),
        formen: schwebende(&haupt, &tabelle, teil(40), teil(50), &kaesten),
        abschnitte: stellen(&tabelle, teil(6), 12).into_iter().collect(),
        aus: Aufbau::default(),
    };
    for (verweise, texte, ab) in [(teil(2), teil(3), text), (teil(46), teil(47), text.saturating_add(fuss).saturating_add(kopf).saturating_add(makro).saturating_add(kommentar))] {
        let grenzen = stellen(&tabelle, texte, 0);
        let gesamt = if ab == text { fuss } else { endnoten };
        for (cp, g) in stellen(&tabelle, verweise, 2).into_iter().zip(grenzen.windows(2)) {
            if cp >= text || g[1] > gesamt || g[1] < g[0] || g[1] - g[0] > 100_000 { continue; }
            let t = note(&l.nur_text(ab + g[0], ab + g[1], false));
            if !t.is_empty() { l.noten.insert(cp, t); }
        }
    }
    // Die ersten sechs Teile der Kopfzeilen sind Trennlinien der Noten.
    let ab = text.saturating_add(fuss);
    let grenzen = stellen(&tabelle, teil(11), 0);
    l.aus.kopf_fuss = grenzen.get(6..).unwrap_or(&[]).windows(2).any(|g| g[1] > g[0] && g[1] <= kopf && !l.nur_text(ab + g[0], ab + g[1], true).trim().is_empty());
    l.text(0, text)?;
    if let Some(t) = titel(&eigenschaften) { l.aus.titel_vorschlagen(&t); }
    l.aus.fertig()
}

/// Die Stücke des Texts aus `fcClx`.
fn textstuecke(tabelle: &[u8], clx: (usize, usize)) -> Option<Vec<Textstueck>> {
    let b = stueck(tabelle, clx.0, clx.1)?;
    let mut i = 0;
    // Davor können Eigenschaften einzelner Stücke stehen; die braucht der Leser nicht.
    while b.get(i) == Some(&1) { i += 3 + u16_bei(b, i + 1)? as usize; }
    if b.get(i) != Some(&2) { return None; }
    let laenge = u32_bei(b, i + 1)? as usize;
    let p = stueck(b, i + 5, laenge)?;
    let n = laenge.checked_sub(4)? / 12;
    (0..n).map(|k| {
        let (cp, ende) = (u32_bei(p, 4 * k)? as usize, u32_bei(p, 4 * k + 4)? as usize);
        let fc = u32_bei(p, 4 * (n + 1) + 8 * k + 2)?;
        let schmal = fc & 0x4000_0000 != 0;
        let ort = (fc & 0x3FFF_FFFF) as usize;
        (ende >= cp).then_some(Textstueck { cp, ende, fc: if schmal { ort / 2 } else { ort }, schmal })
    }).collect()
}

/// Der Titel aus den Eigenschaften der Datei (`SummaryInformation`, Eigenschaft 2).
fn titel(b: &[u8]) -> Option<String> {
    let satz = b.get(u32_bei(b, 44)? as usize..)?;
    let wert = |id: u32| (0..u32_bei(satz, 4)?.min(64) as usize).find(|k| u32_bei(satz, 8 + 8 * k) == Some(id)).and_then(|k| u32_bei(satz, 12 + 8 * k)).and_then(|o| satz.get(o as usize..));
    // Die Codeseite steht als Eigenschaft 1 daneben.
    let seite = wert(1).and_then(|w| u16_bei(w, 4)).unwrap_or(1252);
    let w = wert(2)?;
    let n = u32_bei(w, 4)? as usize;
    let text = match u32_bei(w, 0)? {
        0x1E => {
            let roh = stueck(w, 8, n)?;
            super::rtf_lesen::codeseite(i32::from(seite)).decode_without_bom_handling(roh).0.into_owned()
        }
        0x1F => String::from_utf16_lossy(&(0..n.min(1000)).map_while(|k| u16_bei(w, 8 + 2 * k)).collect::<Vec<_>>()),
        _ => return None,
    };
    Some(text.split('\0').next().unwrap_or("").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formate_gegen_die_vorlage() {
        // Die Absatzvorlage ist versteckt und fett.
        let absatz = Zeichen { marken: [true, false, false, false], versteckt: true, ..Default::default() };
        let lesen = |b: &[u8]| { let mut z = Zeichen { versteckt: true, ..Default::default() }; z.anwenden(b, &Zeichen::default(), &absatz); (z.marken[0], z.versteckt) };
        assert_eq!(lesen(&[]), (false, true), "fett aus der Vorlage ist kein Format des Texts");
        assert_eq!(lesen(&[0x35, 0x08, 0x81, 0x3C, 0x08, 0x81]), (false, false), "umgekehrt zur Vorlage");
        assert_eq!(lesen(&[0x35, 0x08, 1, 0x3C, 0x08, 0]), (true, false));
        // Hört die Folge mitten in einer Eigenschaft auf, gilt, was davor kam.
        assert_eq!(lesen(&[0x35, 0x08, 1, 0x3C, 0x08]), (true, true));
    }

    #[test]
    fn beschreibung_einer_form() {
        let text: Vec<u8> = "Ein Ball\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
        // Davor eine andere Eigenschaft mit langem Wert: Die Werte stehen in derselben Reihenfolge.
        let mut b = Vec::new();
        for (art, wert) in [(0xC380u16, 4u32), (0x0104, 1), (0xC381, text.len() as u32)] { b.extend(art.to_le_bytes()); b.extend(wert.to_le_bytes()); }
        b.extend(*b"A\0\0\0");
        b.extend(&text);
        assert_eq!(beschreibung(3 << 4 | 3, &b).as_deref(), Some("Ein Ball"));
        assert_eq!(beschreibung(3 << 4 | 3, &b[..b.len() - 1]), None, "abgeschnitten");
    }

    #[test]
    fn alte_fassungen() {
        let mut c = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        // Word 95: dieselbe Hülle, ein anderer Aufbau.
        std::io::Write::write_all(&mut c.create_stream("WordDocument").unwrap(), &[0xDC, 0xA5, 0x68, 0, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        let f = lesen(&c.into_inner().into_inner()).err().unwrap();
        assert!(f.text.contains("vor 1997"), "{}", f.text);
    }
}
