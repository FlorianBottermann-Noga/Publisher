//! Ein OpenDocument-Textdokument (.odt, wie LibreOffice es schreibt) als Blöcke eines Texts lesen.
//!
//! Übernommen wird dasselbe wie aus Word (`docx_lesen`). In OpenDocument steckt die Gestaltung in
//! Formatvorlagen: Was Word als „fett“ an den Text schreibt, ist hier eine automatische Vorlage.
//! Deshalb gelten für Absätze nur die Zeichenformate automatischer Vorlagen; eine fette
//! Überschriftenvorlage macht nicht jeden Buchstaben der Überschrift fett.

use super::aufbau::{kaputt, mit_passwort, Absatz, Aufbau, Gelesen, Marken, Richtung, Stilart, Tabelle, MAX_SPALTEN, MAX_ZEILEN};
use super::docx_lesen::{attr, element_text, ereignisse, lokal, pfad, referenz};
use super::zip::Archiv;
use crate::fehler::{Ergebnis, Fehler};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::collections::HashMap;

/// Der Anfang der Datei `mimetype` in jedem OpenDocument-Text (auch in Vorlagen, `-template`).
pub const MIMETYPE: &str = "application/vnd.oasis.opendocument.text";

/// Höchstens so tief geht es von einer Vorlage zu ihrer Basis.
const MAX_KETTE: usize = 12;

/// Was eine Vorlage festlegt; `None` heißt „wie die Basis“.
#[derive(Default, Clone)]
struct Vorlage {
    name: String,
    basis: Option<String>,
    ebene: Option<u8>,
    liste: Option<String>,
    marken: [Option<bool>; 4],
    richtung: Option<Option<Richtung>>,
    davor: Option<bool>,
    danach: bool,
    /// Aus dem Inhalt selbst (`automatic-styles`), nicht aus den benannten Vorlagen.
    automatisch: bool,
}

/// Alle Vorlagen nach Familie und Name; die Listenvorlagen mit „nummeriert“ auf der ersten Ebene.
#[derive(Default)]
struct Vorlagen {
    alle: HashMap<(String, String), Vorlage>,
    listen: HashMap<String, bool>,
}

impl Vorlagen {
    fn lesen(&mut self, xml: &str) -> Ergebnis<()> {
        let mut aktuell: Option<(String, String)> = None;
        let mut liste: Option<String> = None;
        let mut automatisch = false;
        ereignisse(xml, |e| match e {
            Event::Start(s) | Event::Empty(s) => {
                let wert = |n: &str| attr(&s, n).filter(|v| !v.is_empty());
                match lokal(s.name().as_ref()) {
                    b"automatic-styles" => automatisch = true,
                    b"style" => {
                        let (Some(name), Some(familie)) = (wert("name"), wert("family")) else { return };
                        let v = Vorlage {
                            // LibreOffice schreibt Leerzeichen im Namen als `_20_`.
                            name: wert("display-name").unwrap_or_else(|| name.replace("_20_", " ")),
                            basis: wert("parent-style-name"),
                            ebene: wert("default-outline-level").and_then(|v| v.parse().ok()),
                            liste: wert("list-style-name"),
                            // Eine andere Seitenvorlage beginnt eine neue Seite.
                            davor: wert("master-page-name").map(|_| true),
                            automatisch,
                            ..Default::default()
                        };
                        let k = (familie, name);
                        self.alle.insert(k.clone(), v);
                        aktuell = Some(k);
                    }
                    b"text-properties" => if let Some(v) = aktuell.as_ref().and_then(|k| self.alle.get_mut(k)) {
                        // Mit Präfix: `style:font-weight-asian` und Ähnliches meint andere Schriften.
                        let fett = attr(&s, "font-weight").map(|w| w == "bold" || w.parse::<u16>().is_ok_and(|n| n >= 600));
                        let kursiv = attr(&s, "font-style").map(|w| w == "italic" || w == "oblique");
                        let strich = |n: &str| attr(&s, n).map(|w| w != "none");
                        v.marken = [fett, kursiv, strich("text-underline-style"), strich("text-line-through-style").or_else(|| strich("text-line-through-type"))];
                    },
                    b"paragraph-properties" | b"table-properties" => if let Some(v) = aktuell.as_ref().and_then(|k| self.alle.get_mut(k)) {
                        if let Some(a) = wert("text-align") {
                            v.richtung = Some(match a.as_str() { "center" => Some(Richtung::Zentriert), "end" | "right" => Some(Richtung::Rechts), "justify" => Some(Richtung::Blocksatz), _ => None });
                        }
                        if let Some(b) = wert("break-before") { v.davor = Some(b == "page"); }
                        v.danach = wert("break-after").is_some_and(|b| b == "page");
                    },
                    b"list-style" => liste = wert("name"),
                    n @ (b"list-level-style-number" | b"list-level-style-bullet" | b"list-level-style-image") if wert("level").as_deref() == Some("1") => {
                        // Eine Ebene ohne Zahlenformat zeigt keine Zahl.
                        if let Some(l) = &liste { self.listen.insert(l.clone(), n == b"list-level-style-number" && wert("num-format").is_some()); }
                    }
                    _ => {}
                }
            }
            Event::End(s) => match lokal(s.name().as_ref()) {
                b"automatic-styles" => automatisch = false,
                b"style" => aktuell = None,
                b"list-style" => liste = None,
                _ => {}
            },
            _ => {}
        })
    }

    /// Eine Vorlage und ihre Basen.
    fn kette<'a>(&'a self, familie: &'a str, name: &str) -> impl Iterator<Item = &'a Vorlage> + 'a {
        let erste = self.alle.get(&(familie.to_string(), name.to_string()));
        std::iter::successors(erste, move |v| v.basis.as_ref().and_then(|b| self.alle.get(&(familie.to_string(), b.clone())))).take(MAX_KETTE)
    }

    fn marken(&self, familie: &str, name: &str, vorher: Marken) -> Marken {
        // Ein Link ist kein unterstrichener Text, auch wenn seine Vorlage ihn so zeigt.
        if self.kette(familie, name).any(|v| v.name.to_lowercase().ends_with("internet link")) { return vorher; }
        let mut aus = vorher;
        for (k, m) in aus.iter_mut().enumerate() {
            // Für Absätze zählen nur automatische Vorlagen (siehe oben).
            if let Some(w) = self.kette(familie, name).take_while(|v| familie == "text" || v.automatisch).find_map(|v| v.marken[k]) { *m = w; }
        }
        aus
    }
}

/// Ein offenes Element und was an seinem Ende zu tun ist.
enum Offen {
    Sonst,
    /// Nichts darin gehört zum Text (Kommentare, gelöschter Text, die Nummer einer Fußnote).
    Weg,
    /// Mit Seitenumbruch danach? Und die Zeichenformate davor (Absätze stehen auch in Textfeldern).
    Absatz(bool, Marken),
    Lauf(Marken),
    Link(usize, String),
    Note,
    Liste,
    Punkt,
    Tabelle,
    Zelle(usize),
    Rahmen(Rahmen),
    /// Die Beschreibung eines Bilds (`svg:title`, `svg:desc`).
    Alt,
    Bild,
}

/// Ein Rahmen mit Bild: Oft stehen mehrere Fassungen darin, das erste brauchbare gilt.
#[derive(Default)]
struct Rahmen {
    bild: Option<usize>,
    grafik: bool,
    alt: String,
}

struct Leser<'a> {
    archiv: &'a Archiv,
    vorlagen: Vorlagen,
    aus: Aufbau,
    /// Offene Absätze: Ein Textfeld steht in einem Absatz und enthält selbst welche.
    absaetze: Vec<Absatz>,
    marken: Marken,
    note: Option<String>,
    /// Die offenen Listen; die äußerste sagt, ob sie nummeriert ist.
    listen: Vec<Option<bool>>,
    /// Der nächste Absatz ist der erste eines Punkts und trägt sein Zeichen.
    punkt: bool,
    tabelle: Option<Tabelle>,
    tabellen_bilder: Vec<(usize, String)>,
}

impl Leser<'_> {
    /// Text im Fluss: Leerraum aus dem XML zählt als ein Leerzeichen, am Anfang eines Absatzes keines.
    fn text(&mut self, s: &str) {
        if let Some(n) = self.note.as_mut() {
            n.push_str(s);
            return;
        }
        let Some(a) = self.absaetze.last_mut() else { return };
        let mut aus = String::with_capacity(s.len());
        for c in s.chars() {
            if !matches!(c, ' ' | '\t' | '\n' | '\r') {
                aus.push(c);
            } else if !(if aus.is_empty() { a.text.is_empty() || a.text.ends_with([' ', '\n']) } else { aus.ends_with(' ') }) {
                aus.push(' ');
            }
        }
        a.anhaengen(&aus, self.marken);
    }

    /// Genau diese Zeichen (`text:s`, `text:tab`).
    fn zeichen(&mut self, s: &str) {
        match (self.note.as_mut(), self.absaetze.last_mut()) {
            (Some(n), _) => n.push_str(s),
            (None, Some(a)) => a.anhaengen(s, self.marken),
            _ => {}
        }
    }

    fn absatz_beginnen(&mut self, s: &BytesStart, ueberschrift: bool) {
        let name = attr(s, "style-name").unwrap_or_default();
        let mut a = Absatz::default();
        let v = &self.vorlagen;
        let ebene = attr(s, "outline-level").and_then(|e| e.parse().ok());
        a.art = v.kette("paragraph", &name).find_map(|v| Stilart::nach_name(&v.name).or_else(|| v.ebene.filter(|e| (1..=10).contains(e)).map(Stilart::ueberschrift))).unwrap_or_default();
        if ueberschrift && !matches!(a.art, Stilart::Titel) { a.art = Stilart::ueberschrift(ebene.unwrap_or(1)); }
        a.richtung = v.kette("paragraph", &name).find_map(|v| v.richtung).flatten();
        // Die erste Seite beginnt von selbst.
        a.umbruch_davor = v.kette("paragraph", &name).find_map(|v| v.davor).unwrap_or(false) && !self.aus.aus.bloecke.is_empty();
        a.liste = if std::mem::take(&mut self.punkt) {
            // Eine Liste ohne eigene Vorlage sieht aus, wie die Absatzvorlage es sagt.
            self.listen.iter().flatten().next().copied().or_else(|| v.kette("paragraph", &name).find_map(|v| v.liste.as_ref()).and_then(|l| v.listen.get(l).copied())).or(Some(false))
        } else {
            None
        };
        self.marken = v.marken("paragraph", &name, [false; 4]);
        if let (Some(t), true) = (self.tabelle.as_mut(), a.umbruch_davor) {
            if t.zeilen.len() == 1 && t.zeilen[0].len() == 1 && t.zeilen[0][0].leer() { t.umbruch_davor = true; }
            a.umbruch_davor = false;
        }
        self.absaetze.push(a);
    }

    fn absatz_beenden(&mut self, danach: bool) {
        let Some(mut a) = self.absaetze.pop() else { return };
        a.ende();
        match self.tabelle.as_mut() {
            Some(t) => {
                self.tabellen_bilder.append(&mut a.bilder);
                if let Some(z) = t.zeilen.last_mut().and_then(|z| z.last_mut()) { z.in_zelle(a); }
            }
            None => {
                // LibreOffice legt ein Bild in den Absatz seiner Beschriftung: erst das Bild, dann der Text.
                if a.art == Stilart::Beschriftung { self.aus.bilder(std::mem::take(&mut a.bilder)); }
                self.aus.absatz(a);
                if danach { self.aus.umbruch(); }
            }
        }
    }

    fn bild(&mut self, ziel: &str, r: &mut Rahmen) {
        if r.bild.is_some() { return; }
        let datei = pfad("", ziel);
        let name = datei.rsplit('/').next().unwrap_or("").to_string();
        let gelesen = self.archiv.dateien.get(&datei).filter(|b| super::aufbau::bildendung(b).is_some());
        match gelesen {
            Some(b) => r.bild = self.aus.bild(&datei, &name, || Some(b.clone())),
            None => r.grafik = true,
        }
    }

    fn beginnen(&mut self, s: &BytesStart, stapel: &mut [Offen]) -> Ergebnis<Offen> {
        Ok(match lokal(s.name().as_ref()) {
            b"annotation" | b"ruby-text" | b"tracked-changes" | b"note-citation" | b"binary-data" | b"forms" | b"object" => {
                if let (b"object", Some(Offen::Rahmen(r))) = (lokal(s.name().as_ref()), stapel.last_mut()) { r.grafik = true; }
                Offen::Weg
            }
            b"note-body" => { self.note = Some(String::new()); Offen::Note }
            b"p" | b"h" if self.note.is_some() => { self.zeichen(" "); Offen::Sonst }
            n @ (b"p" | b"h") => {
                let vorher = self.marken;
                self.absatz_beginnen(s, n == b"h");
                let name = attr(s, "style-name").unwrap_or_default();
                let danach = self.vorlagen.kette("paragraph", &name).any(|v| v.danach);
                Offen::Absatz(danach, vorher)
            }
            b"span" => {
                let vorher = self.marken;
                self.marken = self.vorlagen.marken("text", &attr(s, "style-name").unwrap_or_default(), vorher);
                Offen::Lauf(vorher)
            }
            b"a" if self.note.is_none() => Offen::Link(self.absaetze.last().map_or(0, |a| a.laenge), attr(s, "href").unwrap_or_default()),
            b"list" => {
                let art = attr(s, "style-name").and_then(|n| self.vorlagen.listen.get(&n).copied());
                self.listen.push(art);
                Offen::Liste
            }
            b"list-item" => { self.punkt = true; Offen::Punkt }
            b"table" => {
                match self.tabelle.as_mut() {
                    Some(t) => t.tiefe += 1,
                    None => {
                        let name = attr(s, "style-name").unwrap_or_default();
                        let davor = self.vorlagen.kette("table", &name).find_map(|v| v.davor).unwrap_or(false) && !self.aus.aus.bloecke.is_empty();
                        self.tabelle = Some(Tabelle { tiefe: 1, umbruch_davor: davor, ..Default::default() });
                    }
                }
                Offen::Tabelle
            }
            b"table-row" => {
                if let Some(t) = self.tabelle.as_mut().filter(|t| t.tiefe == 1) {
                    if t.zeilen.len() >= MAX_ZEILEN { return Err(Fehler::zu_gross("Eine Tabelle des Dokuments ist zu groß.")); }
                    t.zeilen.push(Vec::new());
                }
                Offen::Sonst
            }
            b"table-cell" | b"covered-table-cell" => {
                let wieder = attr(s, "number-columns-repeated").and_then(|n| n.parse::<usize>().ok()).unwrap_or(1).clamp(1, MAX_SPALTEN);
                if let Some(z) = self.tabelle.as_mut().filter(|t| t.tiefe == 1).and_then(|t| t.zeilen.last_mut()).filter(|z| z.len() < MAX_SPALTEN) { z.push(Absatz::default()); }
                Offen::Zelle(wieder)
            }
            b"frame" => Offen::Rahmen(Rahmen::default()),
            b"image" => {
                let ziel = attr(s, "href").unwrap_or_default();
                if let Some(Offen::Rahmen(r)) = stapel.last_mut() {
                    let mut neu = std::mem::take(r);
                    self.bild(&ziel, &mut neu);
                    *r = neu;
                }
                Offen::Bild
            }
            b"title" | b"desc" if matches!(stapel.last(), Some(Offen::Rahmen(_))) => Offen::Alt,
            b"s" => { let n = attr(s, "c").and_then(|n| n.parse::<usize>().ok()).unwrap_or(1).min(200); self.zeichen(&" ".repeat(n)); Offen::Sonst }
            b"tab" => { self.zeichen(" "); Offen::Sonst }
            b"line-break" => {
                match (self.note.as_mut(), self.absaetze.last_mut()) {
                    (Some(n), _) => n.push(' '),
                    (None, Some(a)) => { a.marken(self.marken); a.zeile(); }
                    _ => {}
                }
                Offen::Sonst
            }
            _ => Offen::Sonst,
        })
    }

    fn beenden(&mut self, o: Offen) {
        match o {
            Offen::Absatz(danach, vorher) => {
                self.absatz_beenden(danach);
                self.marken = vorher;
            }
            Offen::Lauf(vorher) => self.marken = vorher,
            Offen::Link(von, ziel) => if let Some(a) = self.absaetze.last_mut() { a.link(von, &ziel) },
            Offen::Note => {
                let t = self.note.take().unwrap_or_default();
                if let Some(a) = self.absaetze.last_mut() { a.marken(self.marken); a.fussnote(&t); }
            }
            Offen::Liste => { self.listen.pop(); }
            Offen::Punkt => self.punkt = false,
            Offen::Zelle(wieder) => if let Some(z) = self.tabelle.as_mut().filter(|t| t.tiefe == 1).and_then(|t| t.zeilen.last_mut()) {
                for _ in 1..wieder { if z.len() < MAX_SPALTEN { z.push(z.last().cloned().unwrap_or_default()); } }
            },
            Offen::Tabelle => {
                if let Some(t) = self.tabelle.as_mut() { t.tiefe -= 1; }
                if self.tabelle.as_ref().is_some_and(|t| t.tiefe == 0) {
                    let t = self.tabelle.take().unwrap_or_default();
                    let b = std::mem::take(&mut self.tabellen_bilder);
                    self.aus.tabelle(t, b);
                }
            }
            Offen::Rahmen(r) => match (r.bild, self.absaetze.last_mut()) {
                (Some(n), Some(a)) => a.bilder.push((n, r.alt)),
                // Ein Bild, das an der Seite hängt, steht in keinem Absatz.
                (Some(n), None) => self.aus.bilder(vec![(n, r.alt)]),
                (None, _) => if r.grafik { self.aus.nicht_uebernommen += 1; },
            },
            Offen::Sonst | Offen::Weg | Offen::Alt | Offen::Bild => {}
        }
    }

    fn inhalt(&mut self, xml: &str) -> Ergebnis<()> {
        let mut stapel: Vec<Offen> = Vec::new();
        let mut im_text = false;
        let mut weg = 0usize;
        let mut r = Reader::from_str(xml);
        loop {
            self.aus.grenze()?;
            let e = r.read_event().map_err(|_| kaputt())?;
            // Erst ab `office:text`: Davor stehen Vorlagen und Schriften.
            if !im_text {
                match e {
                    Event::Eof => return Err(kaputt()),
                    Event::Start(s) if s.name().as_ref() == "office:text" => im_text = true,
                    Event::Empty(s) if s.name().as_ref() == "office:text" => return Ok(()),
                    _ => {}
                }
                continue;
            }
            match e {
                Event::Eof => return Err(kaputt()),
                Event::Start(_) if weg > 0 => weg += 1,
                Event::End(_) if weg > 0 => {
                    weg -= 1;
                    if weg == 0 { stapel.pop(); }
                }
                _ if weg > 0 => {}
                Event::Start(s) => {
                    let o = self.beginnen(&s, &mut stapel)?;
                    if matches!(o, Offen::Weg) { weg = 1; }
                    stapel.push(o);
                }
                Event::Empty(s) => {
                    let o = self.beginnen(&s, &mut stapel)?;
                    self.beenden(o);
                }
                Event::End(_) => match stapel.pop() {
                    Some(o) => self.beenden(o),
                    // Das Ende von `office:text`.
                    None => return Ok(()),
                },
                Event::Text(t) => self.text_oder_alt(&t.xml10_content(), &mut stapel),
                Event::GeneralRef(g) => if let Some(c) = referenz(&g) { self.text_oder_alt(c.encode_utf8(&mut [0; 4]), &mut stapel) },
                _ => {}
            }
        }
    }

    fn text_oder_alt(&mut self, s: &str, stapel: &mut [Offen]) {
        match stapel {
            [.., Offen::Rahmen(r), Offen::Alt] => { if !r.alt.is_empty() && !r.alt.ends_with(' ') { r.alt.push(' '); } r.alt.push_str(s); }
            // Zwischen den Absätzen steht nur Leerraum aus dem XML.
            _ => self.text(s),
        }
    }
}

/// Ob Kopf- oder Fußzeilen der Seitenvorlagen eigenen Text haben: alles außer Feldern wie der
/// Seitenzahl.
fn hat_kopf_mit_text(xml: &str) -> bool {
    let (mut im_kopf, mut feld, mut text) = (false, 0usize, false);
    let ist_kopf = |n: &[u8]| matches!(n, b"header" | b"footer" | b"header-left" | b"footer-left" | b"header-first" | b"footer-first");
    let ist_feld = |n: &[u8]| matches!(n, b"page-number" | b"page-count" | b"date" | b"time" | b"title" | b"file-name" | b"chapter" | b"author-name");
    let gelesen = ereignisse(xml, |e| match e {
        Event::Start(s) => {
            let name = s.name();
            let n = lokal(name.as_ref());
            if ist_kopf(n) && attr(&s, "display").as_deref() != Some("false") { im_kopf = true; }
            if im_kopf && ist_feld(n) { feld += 1; }
            if im_kopf && n == b"frame" { text = true; }
        }
        Event::End(s) => {
            let name = s.name();
            let n = lokal(name.as_ref());
            if ist_kopf(n) { im_kopf = false; }
            if im_kopf && ist_feld(n) { feld = feld.saturating_sub(1); }
        }
        Event::Text(t) if im_kopf && feld == 0 => text |= !t.xml10_content().trim().is_empty(),
        _ => {}
    });
    gelesen.is_err() || text
}

/// Liest ein OpenDocument-Textdokument.
pub fn lesen(archiv: &Archiv) -> Ergebnis<Gelesen> {
    if archiv.text("META-INF/manifest.xml").is_some_and(|m| m.contains("encryption-data")) { return Err(mit_passwort()); }
    let xml = archiv.text("content.xml").ok_or_else(kaputt)?;
    let mut vorlagen = Vorlagen::default();
    let stile = archiv.text("styles.xml");
    if let Some(s) = &stile { vorlagen.lesen(s)?; }
    // Automatische Vorlagen aus `styles.xml` gelten nur für Kopf- und Fußzeilen; gleiche Namen im
    // Inhalt gehen vor, weil er danach kommt.
    vorlagen.lesen(&xml)?;
    let aus = Aufbau::neu(stile.is_some_and(|s| hat_kopf_mit_text(&s)));
    let mut l = Leser { archiv, vorlagen, aus, absaetze: Vec::new(), marken: [false; 4], note: None, listen: Vec::new(), punkt: false, tabelle: None, tabellen_bilder: Vec::new() };
    l.inhalt(&xml)?;
    if let Some(m) = archiv.text("meta.xml") { l.aus.titel_vorschlagen(&element_text(&m, b"title")?); }
    l.aus.fertig()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texte(rumpf: &str) -> Vec<String> {
        let xml = format!(r#"<office:document-content xmlns:office="o" xmlns:text="t"><office:body><office:text>{rumpf}</office:text></office:body></office:document-content>"#);
        let mut s = super::super::zip::Schreiber::neu();
        for (name, inhalt) in [("mimetype", MIMETYPE), ("content.xml", &xml)] { s.datei(name, inhalt.as_bytes()).unwrap(); }
        super::super::lesen(&s.ende().unwrap()).unwrap().bloecke.into_iter().map(|b| b.text).collect()
    }

    /// Gelöschtes, Kommentare und die Lesehilfe über Schriftzeichen gehören nicht zum Text.
    #[test]
    fn was_nicht_zum_text_gehoert() {
        assert_eq!(texte("<text:tracked-changes><text:p>gelöscht</text:p></text:tracked-changes><text:p>Ein<office:annotation><text:p>Kommentar</text:p></office:annotation> Satz</text:p>"), ["Ein Satz"]);
        assert_eq!(texte("<text:p><text:ruby><text:ruby-base>東京</text:ruby-base><text:ruby-text>とうきょう</text:ruby-text></text:ruby></text:p>"), ["東京"]);
        assert_eq!(texte(r#"<text:p>drei<text:s text:c="3"/>Leerzeichen,<text:tab/>ein<text:line-break/>Umbruch</text:p>"#).len(), 1);
    }
}
