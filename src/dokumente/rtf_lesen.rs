//! Ein RTF-Dokument (.rtf, von Word, WordPad, TextEdit und LibreOffice) als Blöcke eines Texts
//! lesen. Übernommen wird dasselbe wie aus Word (`docx_lesen`).
//!
//! RTF ist Text mit Steuerwörtern in Gruppen. Gelesen wird Zeichen für Zeichen mit einem eigenen
//! Stapel, ohne Rekursion: Ein Dokument mit vielen offenen Klammern bringt den Leser nicht zu Fall.

use super::aufbau::{kaputt, symbol, Absatz, Aufbau, Gelesen, Marken, Richtung, Stilart, Tabelle, MAX_SPALTEN, MAX_ZEILEN};
use crate::fehler::{Ergebnis, Fehler};
use encoding_rs::Encoding;
use std::collections::HashMap;

/// So tief dürfen Gruppen ineinander stehen.
const MAX_TIEFE: usize = 2000;
/// Größtes Bild, das aus einem Dokument kommt (wie eine Datei in `zip`).
const MAX_BILD: usize = 64 * 1024 * 1024;

/// Wohin der Text einer Gruppe geht.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ziel {
    Text,
    /// Kopf- und Fußzeilen: nur ob eigener Text darin steht.
    Kopf,
    Note,
    Feld,
    Titel,
    Schriften,
    Vorlagen,
    Listen,
    Listenwahl,
    Bild,
    /// Eigenschaften einer Form: Name und Wert; hier steht der Alternativtext eines Bilds.
    Name,
    Wert,
    /// Nichts davon, aber eine Gruppe darin kann wieder etwas sein (Formen, Angaben zum Dokument).
    Huelle,
    Weg,
}

/// Was eine Gruppe von der äußeren erbt und an ihrem Ende vergisst.
#[derive(Clone)]
struct Gruppe {
    ziel: Ziel,
    marken: Marken,
    versteckt: bool,
    schrift: i32,
    /// So viele Zeichen Ersatz folgen auf ein `\u`.
    ersatz: usize,
    vorlage: Option<i32>,
    richtung: Option<Richtung>,
    liste: Option<i32>,
    ebene: Option<u8>,
    in_tabelle: bool,
    umbruch_davor: bool,
    /// Was diese Gruppe selbst eröffnet hat (an ihrem Ende abzuschließen).
    eroeffnet: Option<Ziel>,
    /// Die Gruppe eines Felds und die seines Ergebnisses.
    feld: bool,
    ergebnis: bool,
}

/// Ein offenes Feld: seine Anweisung und wo sein Ergebnis im Absatz beginnt.
#[derive(Default)]
struct Feld {
    anweisung: String,
    von: Option<usize>,
}

/// Eine Formatvorlage aus der Tabelle der Vorlagen.
#[derive(Default, Clone)]
struct Vorlage {
    name: String,
    basis: Option<i32>,
    ebene: Option<u8>,
    liste: Option<i32>,
    marken: Marken,
}

struct Leser<'a> {
    b: &'a [u8],
    i: usize,
    stapel: Vec<Gruppe>,
    g: Gruppe,
    aus: Aufbau,
    a: Absatz,
    /// Absätze, die warten, während ein Textfeld gelesen wird.
    wartend: Vec<Absatz>,
    /// Gelesene Bytes, noch nicht in Zeichen übersetzt (manche Schriften brauchen zwei je Zeichen).
    bytes: Vec<u8>,
    /// Der erste Teil eines Zeichens aus zwei UTF-16-Einheiten.
    hoch: Option<u16>,
    ueberspringen: usize,
    stern: bool,
    grund: &'static Encoding,
    schriften: HashMap<i32, &'static Encoding>,
    /// Schriften aus Zeichen statt Buchstaben (Symbol, Wingdings) und ihr Name: Ihre Bytes ergäben
    /// falsche Buchstaben.
    symbole: HashMap<i32, String>,
    /// Die Schrift des Dokuments (`\deff`).
    schrift: i32,
    vorlagen: HashMap<i32, Vorlage>,
    vorlage: (Option<i32>, Vorlage),
    /// Kennung der Liste → nummeriert; `\ls` → Kennung der Liste.
    listen: HashMap<i32, bool>,
    listenwahl: HashMap<i32, i32>,
    liste_art: Option<bool>,
    liste_id: i32,
    /// Die Aufzählung nach alter Art (`\pn`, WordPad), bis zum nächsten `\pard`.
    alte_liste: Option<bool>,
    note: String,
    titel: String,
    felder: Vec<Feld>,
    bild: Vec<u8>,
    halb: Option<u8>,
    name: String,
    wert: String,
    alt: String,
    /// Ab hier gehören die Bilder des Absatzes zur offenen Form.
    form_ab: usize,
    zeilen: Vec<(Vec<Absatz>, Vec<i32>)>,
    zellen: Vec<Absatz>,
    zelle: Absatz,
    kanten: Vec<i32>,
    tabellen_bilder: Vec<(usize, String)>,
}

/// Die Zeichentabelle einer Codeseite; was es nicht gibt, gilt als westeuropäisch.
pub(super) fn codeseite(n: i32) -> &'static Encoding {
    let name = match n {
        874 => "windows-874",
        932 => "shift_jis",
        936 => "gbk",
        949 => "euc-kr",
        950 => "big5",
        1250 => "windows-1250",
        1251 => "windows-1251",
        1253 => "windows-1253",
        1254 => "windows-1254",
        1255 => "windows-1255",
        1256 => "windows-1256",
        1257 => "windows-1257",
        1258 => "windows-1258",
        10000 => "macintosh",
        65001 => "utf-8",
        _ => "windows-1252",
    };
    Encoding::for_label(name.as_bytes()).unwrap_or(encoding_rs::WINDOWS_1252)
}

/// Die Codeseite zu `\fcharset`; `None`: die des Dokuments.
fn zeichensatz(n: i32) -> Option<i32> {
    Some(match n { 0 => 1252, 77 => 10000, 128 => 932, 129 => 949, 134 => 936, 136 => 950, 161 => 1253, 162 => 1254, 163 => 1258, 177 => 1255, 178 => 1256, 186 => 1257, 204 => 1251, 222 => 874, 238 => 1250, _ => return None })
}

impl Leser<'_> {
    // -------------------------------------------------------- Text

    /// Übersetzt, was an Bytes gewartet hat.
    fn spuelen(&mut self) {
        if self.bytes.is_empty() { return; }
        let b = std::mem::take(&mut self.bytes);
        if matches!(self.g.ziel, Ziel::Text | Ziel::Note) {
            if let Some(s) = self.symbole.get(&self.g.schrift) {
                let t: String = b.iter().filter_map(|b| symbol(s, u32::from(*b))).collect();
                return self.text(&t);
            }
        }
        let satz = self.schriften.get(&self.g.schrift).copied().unwrap_or(self.grund);
        let (t, _) = satz.decode_without_bom_handling(&b);
        self.text(&t);
    }

    fn text(&mut self, s: &str) {
        if self.g.versteckt && matches!(self.g.ziel, Ziel::Text | Ziel::Note | Ziel::Kopf) { return; }
        match self.g.ziel {
            Ziel::Text => {
                // RTF wiederholt am Text, was die Vorlage festlegt. Fett ist eine Überschrift aber durch
                // die Website, nicht durch ihren Text.
                let mut m = self.g.marken;
                if let Some(v) = self.vorlagen.get(&self.g.vorlage.unwrap_or(0)) { for (m, v) in m.iter_mut().zip(v.marken) { *m &= !v; } }
                self.a.anhaengen(&s.replace('\t', " "), m);
            }
            Ziel::Kopf => if !s.trim().is_empty() { self.aus.kopf_fuss = true; },
            Ziel::Note => self.note.push_str(s),
            Ziel::Feld => if let Some(f) = self.felder.last_mut() { f.anweisung.push_str(s) },
            Ziel::Titel => self.titel.push_str(s),
            Ziel::Vorlagen => self.vorlage.1.name.push_str(s),
            Ziel::Name => self.name.push_str(s),
            Ziel::Wert => self.wert.push_str(s),
            // Der Name steht nach den Angaben zur Schrift und endet mit einem Semikolon.
            Ziel::Schriften => if let Some(n) = self.symbole.get_mut(&self.g.schrift) { n.push_str(s.trim_end_matches(';')); },
            Ziel::Listen | Ziel::Listenwahl | Ziel::Bild | Ziel::Huelle | Ziel::Weg => {}
        }
    }

    fn byte(&mut self, b: u8) {
        if self.ueberspringen > 0 { self.ueberspringen -= 1; return; }
        if self.g.ziel == Ziel::Bild { return self.hex(b); }
        self.hoch = None;
        self.bytes.push(b);
    }

    fn zeichen(&mut self, s: &str) {
        if self.ueberspringen > 0 { self.ueberspringen -= 1; return; }
        self.spuelen();
        self.text(s);
    }

    /// Eine UTF-16-Einheit aus `\u`.
    fn einheit(&mut self, n: i32) {
        self.spuelen();
        let u = n as u16;
        match (self.hoch.take(), u) {
            (_, 0xD800..=0xDBFF) => self.hoch = Some(u),
            (Some(h), 0xDC00..=0xDFFF) => { let t = String::from_utf16_lossy(&[h, u]); self.text(&t); }
            (_, 0xE000..=0xF8FF) => if let Some(z) = self.symbole.get(&self.g.schrift).and_then(|s| symbol(s, u32::from(u))) { self.text(z.encode_utf8(&mut [0; 4])); },
            _ => { let t = String::from_utf16_lossy(&[u]); self.text(&t); }
        }
        self.ueberspringen = self.g.ersatz;
    }

    fn hex(&mut self, b: u8) {
        let Some(n) = (b as char).to_digit(16).map(|n| n as u8) else { return };
        match self.halb.take() {
            Some(h) if self.bild.len() < MAX_BILD => self.bild.push(h << 4 | n),
            Some(_) => {}
            None => self.halb = Some(n),
        }
    }

    // -------------------------------------------------------- Absätze und Tabellen

    fn absatz_fertig(&mut self) -> Absatz {
        if let Some(Feld { von: Some(von), anweisung }) = self.felder.last() {
            if let Some(z) = linkziel(anweisung) { self.a.link_aus_feld(*von, &z); }
        }
        if let Some(f) = self.felder.last_mut() { f.von = f.von.map(|_| 0); }
        let mut a = std::mem::take(&mut self.a);
        a.ende();
        let mut ebene = self.g.ebene;
        let mut liste = self.g.liste;
        let mut naechste = Some(self.g.vorlage.unwrap_or(0));
        for _ in 0..12 {
            let Some(v) = naechste.and_then(|n| self.vorlagen.get(&n)) else { break };
            if a.art == Stilart::Absatz { a.art = Stilart::nach_name(&v.name).unwrap_or_default(); }
            ebene = ebene.or(v.ebene);
            liste = liste.or(v.liste);
            naechste = v.basis;
        }
        if a.art == Stilart::Absatz { if let Some(e) = ebene.filter(|e| *e < 9) { a.art = Stilart::ueberschrift(e + 1); } }
        a.liste = self.alte_liste.or_else(|| liste.filter(|l| *l != 0).map(|l| self.listenwahl.get(&l).and_then(|id| self.listen.get(id)).copied().unwrap_or(false)));
        a.richtung = self.g.richtung;
        a.umbruch_davor = std::mem::take(&mut self.g.umbruch_davor);
        a
    }

    /// Das Ende eines Absatzes (`\par`).
    fn absatz(&mut self) -> Ergebnis<()> {
        let mut a = self.absatz_fertig();
        if self.g.in_tabelle {
            self.tabellen_bilder.append(&mut a.bilder);
            self.zelle.in_zelle(a);
        } else {
            self.tabelle_beenden();
            self.aus.absatz(a);
        }
        self.aus.grenze()
    }

    fn zelle_beenden(&mut self) {
        let mut a = self.absatz_fertig();
        self.tabellen_bilder.append(&mut a.bilder);
        self.zelle.in_zelle(a);
        let z = std::mem::take(&mut self.zelle);
        if self.zellen.len() < MAX_SPALTEN { self.zellen.push(z); }
    }

    fn zeile_beenden(&mut self) -> Ergebnis<()> {
        if self.zeilen.len() >= MAX_ZEILEN { return Err(Fehler::zu_gross("Eine Tabelle des Dokuments ist zu groß.")); }
        let zellen = std::mem::take(&mut self.zellen);
        if !zellen.is_empty() { self.zeilen.push((zellen, self.kanten.clone())); }
        Ok(())
    }

    fn tabelle_beenden(&mut self) {
        if !self.zellen.is_empty() { let z = std::mem::take(&mut self.zellen); self.zeilen.push((z, self.kanten.clone())); }
        let bilder = std::mem::take(&mut self.tabellen_bilder);
        if self.zeilen.is_empty() {
            self.aus.bilder(bilder);
            return;
        }
        self.aus.tabelle(Tabelle::aus_kanten(std::mem::take(&mut self.zeilen)), bilder);
    }

    // -------------------------------------------------------- Gruppen

    fn oeffnen(&mut self) -> Ergebnis<()> {
        self.spuelen();
        self.ueberspringen = 0;
        if self.stapel.len() >= MAX_TIEFE { return Err(kaputt()); }
        let mut innen = self.g.clone();
        (innen.eroeffnet, innen.feld, innen.ergebnis) = (None, false, false);
        self.stapel.push(std::mem::replace(&mut self.g, innen));
        self.stern = false;
        Ok(())
    }

    fn schliessen(&mut self) -> bool {
        self.spuelen();
        self.ueberspringen = 0;
        let g = self.g.clone();
        match g.eroeffnet {
            Some(Ziel::Note) => {
                let t = std::mem::take(&mut self.note);
                if let Some(aussen) = self.stapel.last().filter(|a| a.ziel == Ziel::Text) { self.a.marken(aussen.marken); self.a.fussnote(&t); }
            }
            Some(Ziel::Bild) => {
                let b = std::mem::take(&mut self.bild);
                self.halb = None;
                let alt = std::mem::take(&mut self.alt);
                if let Some(n) = self.aus.bild_aus_bytes(b) { self.a.bilder.push((n, alt)); }
            }
            // Der Alternativtext steht in einer Form meist nach ihrem Bild, in einem Bild davor.
            Some(Ziel::Wert) if self.name.trim() == "wzDescription" => match self.a.bilder.get_mut(self.form_ab..).and_then(<[_]>::last_mut) {
                Some(b) if !self.stapel.iter().any(|g| g.ziel == Ziel::Bild) => b.1 = std::mem::take(&mut self.wert),
                _ => self.alt = std::mem::take(&mut self.wert),
            },
            // Ein Textfeld: Sein letzter Absatz endet, der äußere geht weiter.
            Some(Ziel::Text) => {
                let a = self.absatz_fertig();
                if g.in_tabelle { self.zelle.in_zelle(a); } else { self.aus.rest(a); }
                self.a = self.wartend.pop().unwrap_or_default();
            }
            _ => {}
        }
        if g.ergebnis {
            if let Some(Feld { anweisung, von: Some(von) }) = self.felder.last() {
                if let (Some(z), Ziel::Text) = (linkziel(anweisung), g.ziel) { self.a.link_aus_feld(*von, &z); }
            }
            if let Some(f) = self.felder.last_mut() { f.von = None; }
        }
        if g.feld { self.felder.pop(); }
        // Eine Vorlage steht in einer Gruppe in der Tabelle der Vorlagen.
        if g.ziel == Ziel::Vorlagen && g.eroeffnet.is_none() && self.stapel.last().is_some_and(|a| a.eroeffnet == Some(Ziel::Vorlagen)) {
            let (n, mut v) = std::mem::take(&mut self.vorlage);
            v.marken = g.marken;
            v.name = v.name.split([';', ',']).next().unwrap_or("").trim().to_string();
            if let Some(n) = n.or((!v.name.is_empty()).then_some(0)) { self.vorlagen.entry(n).or_insert(v); }
        }
        match self.stapel.pop() {
            Some(aussen) => { self.g = aussen; true }
            None => false,
        }
    }

    /// Diese Gruppe hat ein eigenes Ziel.
    fn ziel(&mut self, z: Ziel) {
        // In dem, was wegfällt, beginnt nichts Neues.
        if self.g.ziel == Ziel::Weg { return; }
        self.g.ziel = z;
        self.g.eroeffnet = Some(z);
        match z {
            Ziel::Note => self.note.clear(),
            Ziel::Bild => { self.bild.clear(); self.halb = None; }
            Ziel::Name => self.name.clear(),
            Ziel::Wert => self.wert.clear(),
            Ziel::Text => {
                let a = std::mem::take(&mut self.a);
                self.wartend.push(a);
                self.g.marken = [false; 4];
            }
            _ => {}
        }
    }

    // -------------------------------------------------------- Steuerwörter

    fn wort(&mut self, w: &str, n: Option<i32>) -> Ergebnis<()> {
        if self.ueberspringen > 0 { self.ueberspringen -= 1; return Ok(()); }
        self.spuelen();
        let stern = std::mem::take(&mut self.stern);
        let an = n != Some(0);
        match w {
            // Zeichen
            "u" => { self.einheit(n.unwrap_or(0)); return Ok(()); }
            "uc" => self.g.ersatz = n.unwrap_or(1).clamp(0, 16) as usize,
            "emdash" => self.text("—"),
            "endash" => self.text("–"),
            "lquote" => self.text("‘"),
            "rquote" => self.text("’"),
            "ldblquote" => self.text("“"),
            "rdblquote" => self.text("”"),
            "bullet" => self.text("•"),
            "emspace" | "enspace" | "qmspace" => self.text(" "),
            "tab" => self.text(" "),
            "line" | "lbr" => match self.g.ziel {
                Ziel::Text => { self.a.marken(self.g.marken); self.a.zeile(); }
                _ => self.text(" "),
            },
            // Zeichenformate
            "b" => self.g.marken[0] = an,
            "i" => self.g.marken[1] = an,
            "ul" | "uld" | "uldb" | "ulw" | "ulwave" | "ulth" | "uldash" | "uldashd" | "uldashdd" | "ulhwave" | "ululdbwave" | "ulthd" | "ulthdash" | "ulldash" => self.g.marken[2] = an,
            "ulnone" => self.g.marken[2] = false,
            "strike" | "striked" => self.g.marken[3] = an,
            "v" | "deleted" => self.g.versteckt = an,
            "plain" => (self.g.marken, self.g.versteckt, self.g.schrift) = ([false; 4], false, self.schrift),
            "f" => self.g.schrift = n.unwrap_or(0),
            "deff" => self.schrift = n.unwrap_or(0),
            "fcharset" if self.g.ziel == Ziel::Schriften => match n.unwrap_or(0) {
                2 => { self.symbole.insert(self.g.schrift, String::new()); }
                n => if let Some(c) = zeichensatz(n) { self.schriften.insert(self.g.schrift, codeseite(c)); },
            },
            "cpg" if self.g.ziel == Ziel::Schriften => { self.schriften.insert(self.g.schrift, codeseite(n.unwrap_or(1252))); }
            "ansicpg" => self.grund = codeseite(n.unwrap_or(1252)),
            "mac" => self.grund = codeseite(10000),
            // Absätze
            "pard" if self.g.ziel != Ziel::Vorlagen => {
                let g = &mut self.g;
                (g.vorlage, g.richtung, g.liste, g.ebene, g.in_tabelle, g.umbruch_davor) = (None, None, None, None, false, false);
                if g.ziel == Ziel::Text { self.alte_liste = None; }
            }
            "s" if self.g.ziel == Ziel::Vorlagen => self.vorlage.0 = n,
            // Vorlagen für Zeichen, Abschnitte und Tabellen zählen getrennt.
            "cs" | "ds" | "ts" if self.g.ziel == Ziel::Vorlagen && !stern => self.vorlage.0 = Some(-1),
            "sbasedon" if self.g.ziel == Ziel::Vorlagen => self.vorlage.1.basis = n.filter(|n| *n != 222),
            "outlinelevel" if self.g.ziel == Ziel::Vorlagen => self.vorlage.1.ebene = n.and_then(|n| n.try_into().ok()),
            "ls" if self.g.ziel == Ziel::Vorlagen => self.vorlage.1.liste = n,
            "s" => self.g.vorlage = n,
            "outlinelevel" => self.g.ebene = n.and_then(|n| n.try_into().ok()),
            "ql" => self.g.richtung = None,
            "qc" => self.g.richtung = Some(Richtung::Zentriert),
            "qr" => self.g.richtung = Some(Richtung::Rechts),
            "qj" | "qd" => self.g.richtung = Some(Richtung::Blocksatz),
            "pagebb" => self.g.umbruch_davor = an,
            "intbl" => self.g.in_tabelle = an,
            "itap" if n == Some(0) => self.g.in_tabelle = false,
            "par" | "sect" => match self.g.ziel {
                Ziel::Text => return self.absatz(),
                _ => self.text(" "),
            },
            "page" if self.g.ziel == Ziel::Text && !self.g.in_tabelle => {
                let a = self.absatz_fertig();
                self.tabelle_beenden();
                self.aus.rest(a);
                self.aus.umbruch();
                // Der Absatz geht auf der neuen Seite weiter.
                self.a.teil = true;
                return self.aus.grenze();
            }
            // Tabellen
            "trowd" if self.g.ziel == Ziel::Text => self.kanten.clear(),
            "cellx" if self.g.ziel == Ziel::Text => if self.kanten.len() < MAX_SPALTEN { self.kanten.push(n.unwrap_or(0)); },
            "cell" if self.g.ziel == Ziel::Text => self.zelle_beenden(),
            "nestcell" if self.g.ziel == Ziel::Text => { let a = self.absatz_fertig(); self.zelle.in_zelle(a); }
            "row" if self.g.ziel == Ziel::Text => return self.zeile_beenden(),
            // Listen
            "ls" if self.g.ziel == Ziel::Listenwahl => { self.listenwahl.insert(n.unwrap_or(0), self.liste_id); }
            "ls" => self.g.liste = n,
            "list" if self.g.ziel == Ziel::Listen => self.liste_art = None,
            "levelnfc" | "levelnfcn" if self.g.ziel == Ziel::Listen => if self.liste_art.is_none() { self.liste_art = Some(!matches!(n, Some(23 | 255))); },
            "listid" if self.g.ziel == Ziel::Listen => { self.listen.insert(n.unwrap_or(0), self.liste_art.unwrap_or(false)); }
            "listid" if self.g.ziel == Ziel::Listenwahl => self.liste_id = n.unwrap_or(0),
            "pnlvlblt" => self.alte_liste = Some(false),
            "pnlvlbody" => self.alte_liste = Some(true),
            // Ziele
            "fonttbl" => self.ziel(Ziel::Schriften),
            "stylesheet" => self.ziel(Ziel::Vorlagen),
            "listtable" => self.ziel(Ziel::Listen),
            "listoverridetable" => self.ziel(Ziel::Listenwahl),
            "shp" if self.g.ziel == Ziel::Text => { self.form_ab = self.a.bilder.len(); self.alt.clear(); self.ziel(Ziel::Huelle); }
            "info" | "shp" | "shpinst" | "sp" | "shppict" | "picprop" | "object" | "result" => if !matches!(self.g.ziel, Ziel::Kopf | Ziel::Note) {
                // `\shppict` und `\result` enthalten das Bild selbst: Der Text darin gehört nicht dazu.
                self.ziel(Ziel::Huelle);
            },
            "title" if self.g.ziel == Ziel::Huelle => self.ziel(Ziel::Titel),
            "sn" => self.ziel(Ziel::Name),
            "sv" => self.ziel(Ziel::Wert),
            "shptxt" if self.g.ziel == Ziel::Huelle => self.ziel(Ziel::Text),
            "header" | "headerl" | "headerr" | "headerf" | "footer" | "footerl" | "footerr" | "footerf" => self.ziel(Ziel::Kopf),
            "footnote" => if self.g.ziel == Ziel::Text { self.ziel(Ziel::Note) } else { self.ziel(Ziel::Weg) },
            "pict" => match self.g.ziel {
                Ziel::Kopf => { self.aus.kopf_fuss = true; self.ziel(Ziel::Weg); }
                Ziel::Note => self.ziel(Ziel::Weg),
                // In einer Form: nur ihr Bild (`pib`), nicht das Muster, das sie füllt.
                Ziel::Wert if self.name.trim() != "pib" => self.ziel(Ziel::Weg),
                _ => self.ziel(Ziel::Bild),
            },
            "field" => if self.g.ziel == Ziel::Text && !self.g.feld { self.felder.push(Feld::default()); self.g.feld = true; },
            "fldinst" => if self.g.ziel == Ziel::Text && !self.felder.is_empty() { self.ziel(Ziel::Feld) } else { self.ziel(Ziel::Weg) },
            "fldrslt" => match self.g.ziel {
                // Das Ergebnis eines Felds in einer Kopfzeile ist eine Seitenzahl oder ein Datum.
                Ziel::Kopf => self.ziel(Ziel::Weg),
                Ziel::Text => if let Some(f) = self.felder.last_mut() { f.von = Some(self.a.laenge); self.g.ergebnis = true; },
                _ => {}
            },
            "nonshppict" | "shprslt" | "listtext" | "pntext" | "pntxtb" | "pntxta" | "colortbl" | "filetbl" | "nonesttables" | "upr" | "xe" | "tc" | "txe" | "rxe" | "fontemb" | "template"
            | "ftnsep" | "ftnsepc" | "ftncn" | "aftnsep" | "aftnsepc" | "aftncn" | "comment" | "author" | "operator" | "subject" | "keywords" | "doccomm" | "hlinkbase" | "manager" | "company" | "category"
            | "creatim" | "revtim" | "printim" | "buptim" => self.ziel(Ziel::Weg),
            // Ein Ziel, das der Leser nicht kennt und das man überspringen darf (`\*`).
            _ if stern && w != "pn" => self.ziel(Ziel::Weg),
            _ => {}
        }
        Ok(())
    }

    fn lesen(&mut self) -> Ergebnis<()> {
        while let Some(&c) = self.b.get(self.i) {
            self.i += 1;
            match c {
                b'{' => self.oeffnen()?,
                // Nach der letzten Klammer kommt nichts mehr.
                b'}' => if !self.schliessen() { break; },
                b'\\' => self.steuerung()?,
                b'\r' | b'\n' => {}
                c => self.byte(c),
            }
        }
        self.spuelen();
        Ok(())
    }

    fn steuerung(&mut self) -> Ergebnis<()> {
        let Some(&c) = self.b.get(self.i) else { return Ok(()) };
        if !c.is_ascii_alphabetic() {
            self.i += 1;
            match c {
                b'\'' => {
                    let h = self.b.get(self.i..self.i + 2).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
                    self.i = (self.i + 2).min(self.b.len());
                    if let Some(b) = h { self.byte(b); }
                }
                b'*' => self.stern = true,
                b'~' => self.zeichen("\u{A0}"),
                b'_' => self.zeichen("-"),
                // Der weiche Trennstrich gehört zum Satz, nicht zum Text.
                b'-' | b':' | b'|' => {}
                b'\\' | b'{' | b'}' => self.byte(c),
                b'\r' | b'\n' => return self.wort("par", None),
                _ => {}
            }
            return Ok(());
        }
        let von = self.i;
        while self.b.get(self.i).is_some_and(u8::is_ascii_alphabetic) && self.i - von < 32 { self.i += 1; }
        let wort = std::str::from_utf8(&self.b[von..self.i]).unwrap_or("");
        let zahl_von = self.i;
        if self.b.get(self.i) == Some(&b'-') { self.i += 1; }
        while self.b.get(self.i).is_some_and(u8::is_ascii_digit) && self.i - zahl_von < 12 { self.i += 1; }
        let zahl = std::str::from_utf8(&self.b[zahl_von..self.i]).unwrap_or("").parse::<i64>().ok().map(|n| n.clamp(i32::MIN.into(), i32::MAX.into()) as i32);
        if zahl.is_none() { self.i = zahl_von; }
        if self.b.get(self.i) == Some(&b' ') { self.i += 1; }
        if wort == "bin" {
            // So viele Bytes folgen roh, auch geschweifte Klammern.
            let n = (zahl.unwrap_or(0).max(0) as usize).min(self.b.len() - self.i);
            if self.g.ziel == Ziel::Bild && n <= MAX_BILD { self.bild = self.b[self.i..self.i + n].to_vec(); }
            self.i += n;
            return Ok(());
        }
        self.wort(wort, zahl)
    }
}

/// Die Adresse aus der Anweisung eines Felds: `HYPERLINK "https://…"`.
pub(super) fn linkziel(anweisung: &str) -> Option<String> {
    let rest = anweisung.trim_start();
    let rest = rest.get(..9).filter(|w| w.eq_ignore_ascii_case("HYPERLINK")).map(|_| rest[9..].trim_start())?;
    // `\l` nennt eine Stelle im Dokument selbst; die gibt es im Text nicht.
    if rest.starts_with('\\') { return None; }
    let ziel = match rest.strip_prefix('"') { Some(r) => r.split('"').next(), None => rest.split_whitespace().next() }?;
    (!ziel.is_empty()).then(|| ziel.to_string())
}

/// Liest ein RTF-Dokument.
pub fn lesen(roh: &[u8]) -> Ergebnis<Gelesen> {
    if !roh.starts_with(b"{\\rtf") { return Err(kaputt()); }
    let g = Gruppe { ziel: Ziel::Text, marken: [false; 4], versteckt: false, schrift: -1, ersatz: 1, vorlage: None, richtung: None, liste: None, ebene: None, in_tabelle: false, umbruch_davor: false, eroeffnet: None, feld: false, ergebnis: false };
    let mut l = Leser {
        b: &roh[1..], i: 0, stapel: Vec::new(), g, aus: Aufbau::default(), a: Absatz::default(), wartend: Vec::new(), bytes: Vec::new(), hoch: None, ueberspringen: 0, stern: false,
        grund: encoding_rs::WINDOWS_1252, schriften: HashMap::new(), symbole: HashMap::new(), schrift: 0, vorlagen: HashMap::new(), vorlage: (None, Vorlage::default()), listen: HashMap::new(), listenwahl: HashMap::new(), liste_art: None, liste_id: 0,
        alte_liste: None, note: String::new(), titel: String::new(), felder: Vec::new(), bild: Vec::new(), halb: None, name: String::new(), wert: String::new(), alt: String::new(), form_ab: 0,
        zeilen: Vec::new(), zellen: Vec::new(), zelle: Absatz::default(), kanten: Vec::new(), tabellen_bilder: Vec::new(),
    };
    l.lesen()?;
    // Der letzte Absatz braucht kein `\par`.
    let rest = l.absatz_fertig();
    l.tabelle_beenden();
    l.aus.rest(rest);
    let titel = std::mem::take(&mut l.titel);
    l.aus.titel_vorschlagen(&titel);
    l.aus.fertig()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn bloecke(rtf: &str) -> Vec<Value> { lesen(format!("{{\\rtf1\\ansi\\ansicpg1252 {rtf}}}").as_bytes()).unwrap().bloecke.iter().map(|b| json!([b.art, b.text, b.daten])).collect() }
    fn texte(rtf: &str) -> Vec<String> { bloecke(rtf).iter().map(|b| b[1].as_str().unwrap().to_string()).collect() }

    #[test]
    fn zeichen_und_codeseiten() {
        // Ein Zeichen über U+FFFF sind zwei `\\u`; der Ersatz danach fällt weg, auch mit `\\uc2` und `\\uc0`.
        assert_eq!(texte(r"Gr\'f6\'dfe \u8364?5 \u55357?\u56832? {\uc2\u176\'a1\'e3}C {\uc0\u228}h\~1\_2 \{x\} 3\-4"), ["Größe €5 😀 °C äh\u{a0}1-2 {x} 34"]);
        let schriften = r"{\fonttbl{\f0\fnil Arial;}{\f1\fnil\fcharset204 Arial Cyr;}{\f2\fnil\fcharset2 Symbol;}{\f3\fnil\fcharset2 Wingdings;}{\f4\fnil\fcharset128 MS Mincho;}}";
        assert_eq!(texte(&format!(r"{schriften}{{\f1\'cf\'f0\'e8}} 20 {{\f2\'b0}}C {{\f3\u-3872?}} {{\f4\'93\'8c\'8b\'9e}}")), ["При 20 °C → 東京"]);
    }

    #[test]
    fn felder_noten_und_was_wegfaellt() {
        let b = bloecke(r#"{\*\unbekannt weg}{\info{\title Mein Titel}{\author Kim Beispiel}}Zur {\field{\*\fldinst{HYPERLINK "https://x.example.org/"}}{\fldrslt{\ul Seite}}}{\footnote\pard\plain {\super\chftn} Eine Note.}, Seite {\field{\*\fldinst PAGE}{\fldrslt 3}}{\v versteckt}{\deleted gelöscht}.\par"#);
        assert_eq!(b, [json!(["absatz", "Zur Seite, Seite 3.", { "formate": { "t": [
            { "art": "link", "von": 4, "bis": 9, "wert": "https://x.example.org/" },
            { "art": "fussnote", "von": 9, "bis": 9, "wert": "Eine Note." },
        ] } }])]);
        let g = lesen(br"{\rtf1{\info{\title Mein Titel}}{\header Kopf\par}{\footer{\field{\*\fldinst PAGE}{\fldrslt 1}}\par}x}").unwrap();
        assert_eq!((g.titel.as_deref(), g.hinweise.len()), (Some("Mein Titel"), 1));
        assert!(lesen(br"{\rtf1{\footer{\field{\*\fldinst PAGE}{\fldrslt 1}}\par}x}").unwrap().hinweise.is_empty(), "eine Seitenzahl ist kein Text");
    }

    #[test]
    fn listen_tabellen_und_textfelder() {
        // WordPad: Listen nach alter Art, ohne Tabelle der Listen.
        let b = bloecke(r"\pard{\pntext\f1\'B7\tab}{\*\pn\pnlvlblt\pnf1{\pntxtb\'B7}}eins\par{\pntext\f1\'B7\tab}zwei\par\pard{\*\pn\pnlvlbody\pndec}drei\par\pard vier");
        assert_eq!(b, [json!(["liste", "eins", null]), json!(["liste", "zwei", null]), json!(["liste", "drei", { "nummeriert": true }]), json!(["absatz", "vier", null])]);
        let b = bloecke(r"\trowd\cellx2000\cellx4000\pard\intbl A\cell {\b B}\cell\row\trowd\cellx4000\pard\intbl breit\cell\row\pard danach\par");
        assert_eq!(b, [json!(["tabelle", "A\tB\nbreit\t", { "formate": { "c0_1": [{ "art": "fett", "von": 0, "bis": 1 }] } }]), json!(["absatz", "danach", null])]);
        // Die letzte Zeile ohne Ende geht nicht verloren.
        assert_eq!(texte(r"\trowd\cellx2000\pard\intbl A\cell"), ["A"]);
        assert_eq!(texte(r"vor{\shp{\*\shpinst{\sp{\sn x}{\sv 1}}{\shptxt\pard im Feld\par}}{\shprslt Ersatz}}her\par"), ["im Feld", "vorher"]);
    }

    #[test]
    fn tief_verschachtelt() {
        assert!(lesen(format!("{{\\rtf1 {}", "{".repeat(1_000_000)).as_bytes()).is_err());
        assert_eq!(texte(&format!("{}x{}", "{".repeat(1500), "}".repeat(1500))), ["x"]);
        // Fehlt die letzte Klammer, bleibt der Text.
        assert_eq!(lesen(br"{\rtf1 {\b offen").unwrap().bloecke[0].text, "offen");
    }
}
