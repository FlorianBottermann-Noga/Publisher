//! ZIP für Word-Dokumente: schreiben (gepackt mit Deflate) und lesen (ungepackt oder Deflate).
//!
//! Gelesen wird nur das zentrale Verzeichnis und daraus jede genannte Datei, mit festen Grenzen
//! gegen Archive, die beim Auspacken explodieren.

use crate::fehler::{Ergebnis, Fehler};
use flate2::write::DeflateEncoder;
use std::collections::BTreeMap;
use std::io::{Read, Write};

/// Höchstens so viele Bytes hat eine ausgepackte Datei eines Dokuments.
pub const MAX_EINTRAG: u64 = 64 * 1024 * 1024;
/// Höchstens so viele Bytes haben alle ausgepackten Dateien zusammen.
pub const MAX_GESAMT: u64 = 256 * 1024 * 1024;
/// Höchstens so viele Einträge.
const MAX_EINTRAEGE: usize = 10_000;

fn kaputt() -> Fehler { Fehler::ungueltig("Das ist kein lesbares Word-Dokument (.docx).") }

fn zu_gross() -> Fehler { Fehler::zu_gross("Das Word-Dokument ist ausgepackt zu groß.") }

fn u16_bei(b: &[u8], i: usize) -> Ergebnis<u16> { b.get(i..i + 2).map(|x| u16::from_le_bytes([x[0], x[1]])).ok_or_else(kaputt) }

fn u32_bei(b: &[u8], i: usize) -> Ergebnis<u32> { b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]])).ok_or_else(kaputt) }

/// Ein gelesenes Archiv: Name → ausgepackter Inhalt.
pub struct Archiv {
    pub dateien: BTreeMap<String, Vec<u8>>,
}

impl Archiv {
    pub fn lesen(b: &[u8]) -> Ergebnis<Archiv> {
        // Ende des zentralen Verzeichnisses: höchstens 22 Bytes plus Kommentar vor dem Ende.
        let min = b.len().saturating_sub(22 + 65_535);
        let ende = (min..=b.len().saturating_sub(22)).rev().find(|&i| b[i..].starts_with(b"PK\x05\x06")).ok_or_else(kaputt)?;
        let anzahl = u16_bei(b, ende + 10)? as usize;
        let mut pos = u32_bei(b, ende + 16)? as usize;
        if anzahl > MAX_EINTRAEGE { return Err(kaputt()); }
        let mut dateien = BTreeMap::new();
        let mut gesamt = 0u64;
        for _ in 0..anzahl {
            if u32_bei(b, pos)? != 0x0201_4b50 { return Err(kaputt()); }
            let verfahren = u16_bei(b, pos + 10)?;
            let gepackt = u32_bei(b, pos + 20)? as usize;
            let groesse = u64::from(u32_bei(b, pos + 24)?);
            let namenslaenge = u16_bei(b, pos + 28)? as usize;
            let zusatz = u16_bei(b, pos + 30)? as usize;
            let kommentar = u16_bei(b, pos + 32)? as usize;
            let start = u32_bei(b, pos + 42)? as usize;
            let name = String::from_utf8_lossy(b.get(pos + 46..pos + 46 + namenslaenge).ok_or_else(kaputt)?).into_owned();
            pos += 46 + namenslaenge + zusatz + kommentar;
            if name.ends_with('/') { continue; }
            if groesse > MAX_EINTRAG || gesamt + groesse > MAX_GESAMT { return Err(zu_gross()); }
            // Gezählt wird, was wirklich ausgepackt ist: Die Größe im Verzeichnis kann lügen, und
            // mehrere Einträge können auf dieselben gepackten Daten zeigen.
            let grenze = MAX_EINTRAG.min(MAX_GESAMT - gesamt);
            // Der lokale Kopf: Name und Zusatz können anders lang sein als im Verzeichnis.
            if u32_bei(b, start)? != 0x0403_4b50 { return Err(kaputt()); }
            let daten_start = start + 30 + u16_bei(b, start + 26)? as usize + u16_bei(b, start + 28)? as usize;
            let roh = b.get(daten_start..daten_start.checked_add(gepackt).ok_or_else(kaputt)?).ok_or_else(kaputt)?;
            let inhalt = match verfahren {
                0 => roh.to_vec(),
                8 => {
                    let mut aus = Vec::with_capacity(groesse.min(grenze) as usize);
                    flate2::read::DeflateDecoder::new(roh).take(grenze + 1).read_to_end(&mut aus).map_err(|_| kaputt())?;
                    aus
                }
                _ => return Err(Fehler::ungueltig("Dieses Word-Dokument ist auf eine Weise gepackt, die Publisher nicht liest.")),
            };
            if inhalt.len() as u64 > grenze { return Err(zu_gross()); }
            gesamt += inhalt.len() as u64;
            dateien.insert(name, inhalt);
        }
        Ok(Archiv { dateien })
    }

    pub fn text(&self, name: &str) -> Option<String> { self.dateien.get(name).map(|b| String::from_utf8_lossy(b).into_owned()) }
}

/// Schreibt ein ZIP, jede Datei mit Deflate gepackt, Namen in UTF-8.
pub struct Schreiber {
    aus: Vec<u8>,
    verzeichnis: Vec<u8>,
    anzahl: u16,
}

impl Schreiber {
    pub fn neu() -> Schreiber { Schreiber { aus: Vec::new(), verzeichnis: Vec::new(), anzahl: 0 } }

    pub fn datei(&mut self, name: &str, b: &[u8]) -> Ergebnis<()> {
        let mut e = DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        e.write_all(b)?;
        let gepackt = e.finish()?;
        let mut crc = flate2::Crc::new();
        crc.update(b);
        let gross = || Fehler::zu_gross("Das Dokument ist zu groß (höchstens 4 GiB).");
        let groesse = u32::try_from(b.len()).map_err(|_| gross())?;
        let laenge = u32::try_from(gepackt.len()).map_err(|_| gross())?;
        let start = u32::try_from(self.aus.len()).map_err(|_| gross())?;
        self.anzahl = self.anzahl.checked_add(1).ok_or_else(gross)?;
        let name = name.as_bytes();
        // Version 2.0, Namen in UTF-8, Deflate, Zeit 0:00, Tag 1.1.1980.
        let mut kern = Vec::with_capacity(26);
        for v in [20u16, 0x0800, 8, 0, 33] { kern.extend_from_slice(&v.to_le_bytes()); }
        for v in [crc.sum(), laenge, groesse] { kern.extend_from_slice(&v.to_le_bytes()); }
        for v in [name.len() as u16, 0] { kern.extend_from_slice(&v.to_le_bytes()); }
        self.aus.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.aus.extend_from_slice(&kern);
        self.aus.extend_from_slice(name);
        self.aus.extend_from_slice(&gepackt);
        self.verzeichnis.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        self.verzeichnis.extend_from_slice(&20u16.to_le_bytes());
        self.verzeichnis.extend_from_slice(&kern);
        self.verzeichnis.extend_from_slice(&[0; 10]);
        self.verzeichnis.extend_from_slice(&start.to_le_bytes());
        self.verzeichnis.extend_from_slice(name);
        Ok(())
    }

    pub fn ende(mut self) -> Ergebnis<Vec<u8>> {
        let gross = || Fehler::zu_gross("Das Dokument ist zu groß (höchstens 4 GiB).");
        let start = u32::try_from(self.aus.len()).map_err(|_| gross())?;
        let laenge = u32::try_from(self.verzeichnis.len()).map_err(|_| gross())?;
        self.aus.extend_from_slice(&self.verzeichnis);
        self.aus.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        for v in [0, 0, self.anzahl, self.anzahl] { self.aus.extend_from_slice(&u16::to_le_bytes(v)); }
        self.aus.extend_from_slice(&laenge.to_le_bytes());
        self.aus.extend_from_slice(&start.to_le_bytes());
        self.aus.extend_from_slice(&[0, 0]);
        Ok(self.aus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hin_und_zurueck() {
        let mut z = Schreiber::neu();
        z.datei("word/document.xml", "<w:document>Grüße</w:document>".repeat(50).as_bytes()).unwrap();
        z.datei("leer.txt", b"").unwrap();
        let b = z.ende().unwrap();
        let a = Archiv::lesen(&b).unwrap();
        assert_eq!(a.text("word/document.xml").unwrap(), "<w:document>Grüße</w:document>".repeat(50));
        assert_eq!(a.dateien["leer.txt"], b"");
    }

    #[test]
    fn kein_zip() {
        assert!(Archiv::lesen(b"kein zip").is_err());
        assert!(Archiv::lesen(b"").is_err());
    }

    #[test]
    fn bombe_mit_falscher_groesse() {
        // Eine Datei, die ausgepackt größer ist, als das Verzeichnis sagt.
        let mut z = Schreiber::neu();
        z.datei("a", &vec![0u8; (MAX_EINTRAG + 10) as usize]).unwrap();
        let mut b = z.ende().unwrap();
        let ende = b.len() - 22;
        let start = u32::from_le_bytes(b[ende + 16..ende + 20].try_into().unwrap()) as usize;
        b[start + 24..start + 28].copy_from_slice(&5u32.to_le_bytes());
        assert!(Archiv::lesen(&b).is_err());
    }

    #[test]
    fn viele_eintraege_auf_dieselben_daten() {
        // Zehn Einträge im Verzeichnis, jeder mit Größe 0, alle zeigen auf dieselben 40 MiB: Gezählt
        // wird, was ausgepackt ist, nicht was das Verzeichnis sagt.
        let mut z = Schreiber::neu();
        z.datei("a", &vec![0u8; 40 * 1024 * 1024]).unwrap();
        let b = z.ende().unwrap();
        let ende = b.len() - 22;
        let start = u32::from_le_bytes(b[ende + 16..ende + 20].try_into().unwrap()) as usize;
        let mut eintrag = b[start..ende].to_vec();
        eintrag[24..28].copy_from_slice(&0u32.to_le_bytes());
        let mut neu = b[..start].to_vec();
        for i in 0..10u8 { eintrag[46] = b'a' + i; neu.extend_from_slice(&eintrag); }
        let laenge = (neu.len() - start) as u32;
        neu.extend_from_slice(&b[ende..ende + 8]);
        neu.extend_from_slice(&10u16.to_le_bytes());
        neu.extend_from_slice(&10u16.to_le_bytes());
        neu.extend_from_slice(&laenge.to_le_bytes());
        neu.extend_from_slice(&(start as u32).to_le_bytes());
        neu.extend_from_slice(&[0, 0]);
        assert_eq!(Archiv::lesen(&neu).err().map(|f| f.code), Some("zu_gross"));
    }
}
