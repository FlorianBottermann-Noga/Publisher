//! Bilder für die Website: die Datei des Betreibers, nur ohne Metadaten (ab 1.0.0).
//!
//! Publisher erzeugt keine Bilder. Wer ein Bild zeigen will, bringt es so mit, wie es auf der
//! Website stehen soll; Publisher kodiert nichts neu, verkleinert nichts und rechnet keine
//! weiteren Größen. Auf die Website geht die hochgeladene Datei, aus der nur Metadaten entfernt
//! sind: kein EXIF (Aufnahmeort, Kamera, Seriennummer, Vorschaubild), kein XMP, kein IPTC, keine
//! Kommentare, keine Textchunks, nichts hinter dem Bildende. Entfernt werden ganze Segmente bzw.
//! Chunks; die Bilddaten bleiben Byte für Byte, es geht also keine Qualität verloren.
//!
//! Erhalten bleibt, was die Darstellung braucht: das Farbprofil (ICC) und die Ausrichtung. Die
//! Ausrichtung steht bei JPEG, PNG und WebP im EXIF; davon bleibt ein minimales EXIF mit genau
//! diesem einen Eintrag (Orientation), wenn sie nicht die normale ist.
//!
//! - JPEG: APP0 nur als JFIF ohne Vorschaubild, APP2 nur ICC_PROFILE, APP14 (Adobe, für die
//!   Farbumrechnung), alle übrigen APPn und COM fallen weg; was nach dem Bildende (EOI) folgt
//!   (eingebettete weitere Bilder), ebenso.
//! - PNG: nur Chunks, die die Darstellung braucht (Liste `PNG_BEHALTEN`, Animation
//!   eingeschlossen); `tEXt`, `zTXt`, `iTXt`, `eXIf`, `tIME` und unbekannte Chunks fallen weg.
//! - WebP: `EXIF` und `XMP ` fallen weg, die Kennzeichen in `VP8X` werden angepasst; eine
//!   Animation bleibt eine.
//! - GIF: Kommentare und Anwendungserweiterungen außer Animation (NETSCAPE2.0, ANIMEXTS1.0) und
//!   Farbprofil (ICCRGBG1012) fallen weg.
//!
//! Was sich nicht sicher zerlegen lässt, wird abgelehnt (dann wird das Bild nicht
//! veröffentlicht), statt es ungeprüft weiterzugeben.
//!
//! [`fuer_die_website`] prüft außerdem, bevor ein Bild öffentlich wird:
//!
//! - **Größe:** höchstens `bilder::MAX_BYTES` (15 MB), `bilder::MAX_SEITE` Pixel je Seite und
//!   `bilder::MAX_PIXEL` Pixel insgesamt, bei Animationen (GIF, APNG, WebP) für jedes Einzelbild.
//!   Die Abmessungen lesen eigene Leser aus dem Kopf; dekodiert wird nichts, und Publisher enthält
//!   keinen Bildkodierer. So erreicht keine Dekompressionsbombe die Browser der Besucher (und
//!   nicht die Werkstatt, die dasselbe Bild zeigt).
//! - **PHP:** Ein Bild, das `<?php` (in jeder Schreibweise) trägt, wird abgelehnt, ebenso eines
//!   mit `<?` in dem, was außer den gepackten Bilddaten bleibt (Farbprofil, Tabellen, Palette,
//!   Kennzeichen), denn mit `short_open_tag` beginnt PHP schon dort; erlaubt ist dort nur eine
//!   XML-Deklaration (`<?xml version`). In den gepackten Bilddaten stehen `<?=` und `<?` zufällig
//!   (die drei Bytes `<?=` in einem Foto von 5 MB mit etwa 25 % Wahrscheinlichkeit, die zwei Bytes
//!   `<?` fast immer); dort lehnte die Prüfung gute Bilder ab. Gegen eine so gebaute Datei hilft
//!   die `.htaccess`: Eine Bilddatei endet nie auf `.php`, und in `medien/` wird nichts
//!   ausgeführt (docs/SICHERHEIT.md 6.2 und 13).

use crate::bilder;
use crate::fehler::{Ergebnis, Fehler};

/// Fassung des Verfahrens (`medien_oeffentlich.verfahren`). Steigt sie, entstehen die öffentlichen
/// Dateien beim nächsten Veröffentlichen neu. 1: Metadaten entfernt (bis 0.29), 2: neu kodiert
/// (Entwicklungsstand vor 1.0.0), 3: Metadaten entfernt, Grenzen und PHP geprüft.
pub const VERFAHREN: i32 = 3;

/// Warum ein Bild nicht bereinigt werden konnte (für das Protokoll).
pub type Grund = &'static str;

/// Der Grund, wenn die Bytes PHP-Code tragen.
const PHP: Grund = "PHP-Code";
/// Der Grund, wenn ein Einzelbild über den Grenzen liegt.
const ZU_GROSS: Grund = "zu groß";

/// Ein Bild, wie es auf die Website geht: die Datei des Betreibers ohne Metadaten.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bereinigt {
    /// Medientyp, derselbe wie der des Originals (`image/jpeg`, `image/png`, `image/gif`,
    /// `image/webp`).
    pub typ: &'static str,
    /// Abmessungen wie angezeigt (die Ausrichtung aus dem EXIF eingerechnet).
    pub breite: u32,
    pub hoehe: u32,
    /// Die Ausrichtung aus dem EXIF (1 bis 8; 1 ist die normale), für Dokumente, die das Bild
    /// selbst drehen müssen (Word).
    pub ausrichtung: u16,
    pub daten: Vec<u8>,
}

fn unlesbar() -> Fehler { Fehler::ungueltig("Das Bild lässt sich nicht lesen. Ist die Datei beschädigt?") }

fn zu_gross_pixel() -> Fehler {
    Fehler::zu_gross(format!(
        "Das Bild ist zu groß für die Website (höchstens {} Megapixel und {} Pixel je Seite). Verkleinere es und lade es neu hoch.",
        bilder::MAX_PIXEL / 1_000_000,
        bilder::MAX_SEITE
    ))
}

fn fehler_aus(grund: Grund) -> Fehler {
    match grund {
        PHP => Fehler::ungueltig("Das Bild enthält PHP-Code und erscheint deshalb nicht auf der Website. Speichere es mit einem Bildprogramm neu und lade es neu hoch."),
        ZU_GROSS => zu_gross_pixel(),
        g => Fehler::ungueltig(format!("Das Bild lässt sich nicht sicher von Metadaten befreien ({g}). Speichere es mit einem Bildprogramm neu und lade es neu hoch.")),
    }
}

/// Die Datei eines Bildes vom Typ `typ` (wie die Bibliothek ihn am Inhalt erkannt hat), wie sie
/// auf die Website geht: ohne Metadaten, geprüft auf Größe und PHP (Modulbeschreibung). Rein
/// rechnend und ohne zu dekodieren; ein Fehler heißt, das Bild wird nicht veröffentlicht, und
/// sein Text sagt dem Betreiber, was zu tun ist.
pub fn fuer_die_website(typ: &str, daten: &[u8]) -> Ergebnis<Bereinigt> {
    let Some(typ) = ["image/jpeg", "image/png", "image/webp", "image/gif"].into_iter().find(|t| *t == typ) else {
        return Err(Fehler::ungueltig("Auf der Website erscheinen nur Bilder (PNG, JPEG, GIF, WebP)."));
    };
    if daten.is_empty() { return Err(Fehler::ungueltig("Die Datei ist leer.")); }
    if daten.len() > bilder::MAX_BYTES {
        return Err(Fehler::zu_gross(format!("Das Bild ist zu groß für die Website (höchstens {} MB). Verkleinere es und lade es neu hoch.", bilder::MAX_BYTES / (1024 * 1024))));
    }
    let (sauber, ausrichtung) = bereinigen(typ, daten).map_err(fehler_aus)?;
    let (b, h) = abmessungen(typ, &sauber).ok_or_else(unlesbar)?;
    if b == 0 || h == 0 { return Err(Fehler::ungueltig("Das Bild ist leer.")); }
    if b > bilder::MAX_SEITE || h > bilder::MAX_SEITE || u64::from(b) * u64::from(h) > bilder::MAX_PIXEL {
        return Err(zu_gross_pixel());
    }
    if php_anfang(&sauber, false) { return Err(fehler_aus(PHP)); }
    // 5 bis 8 drehen um 90 Grad: Breite und Höhe tauschen.
    let (breite, hoehe) = if ausrichtung.is_some_and(|v| v >= 5) { (h, b) } else { (b, h) };
    Ok(Bereinigt { typ, breite, hoehe, ausrichtung: ausrichtung.unwrap_or(1), daten: sauber })
}

/// Die bereinigte Fassung eines Bildes vom Typ `typ` und die Ausrichtung, die sie noch trägt.
fn bereinigen(typ: &str, daten: &[u8]) -> Result<(Vec<u8>, Option<u16>), Grund> {
    match typ {
        "image/jpeg" => jpeg(daten),
        "image/png" => png(daten),
        "image/webp" => webp(daten),
        "image/gif" => gif(daten),
        _ => Err("kein unterstütztes Bildformat"),
    }
}

// ------------------------------------------------------------ Abmessungen aus dem Kopf

/// Ein Einzelbild einer Animation in den Grenzen (`bilder::MAX_SEITE`, `bilder::MAX_PIXEL`).
fn einzelbild_pruefen(b: u32, h: u32) -> Result<(), Grund> {
    if b > bilder::MAX_SEITE || h > bilder::MAX_SEITE || u64::from(b) * u64::from(h) > bilder::MAX_PIXEL { Err(ZU_GROSS) } else { Ok(()) }
}

fn u24(k: &[u8]) -> u32 { u32::from(k[0]) | u32::from(k[1]) << 8 | u32::from(k[2]) << 16 }

/// Breite und Höhe, wie sie im Kopf einer bereinigten Datei stehen (vor der Ausrichtung); `None`,
/// wenn der Kopf sie nicht lesbar nennt. Die Zerlegung hat den Aufbau schon geprüft.
fn abmessungen(typ: &str, d: &[u8]) -> Option<(u32, u32)> {
    match typ {
        "image/png" => {
            // Signatur, dann IHDR mit 13 Bytes: Breite und Höhe zuerst.
            if d.get(8..16)? != b"\0\0\0\x0dIHDR" { return None; }
            let k = d.get(16..24)?;
            Some((u32::from_be_bytes([k[0], k[1], k[2], k[3]]), u32::from_be_bytes([k[4], k[5], k[6], k[7]])))
        }
        "image/gif" => {
            // Die logische Fläche; die Einzelbilder prüft die Zerlegung.
            let k = d.get(6..10)?;
            Some((u16::from_le_bytes([k[0], k[1]]).into(), u16::from_le_bytes([k[2], k[3]]).into()))
        }
        "image/jpeg" => jpeg_abmessungen(d),
        "image/webp" => webp_abmessungen(d),
        _ => None,
    }
}

/// Aus dem ersten Bildkopf (SOF0 bis SOF2: Baseline, erweitert, progressiv; was Browser zeigen).
fn jpeg_abmessungen(d: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2;
    loop {
        let (marker, naechstes) = jpeg_marker(d, i).ok()?;
        match marker {
            0x01 | 0xD0..=0xD7 => {
                i = naechstes;
                continue;
            }
            0xD8..=0xDA => return None,
            _ => {}
        }
        let (inhalt, naechstes) = jpeg_inhalt(d, naechstes).ok()?;
        match marker {
            // Genauigkeit, Höhe, Breite.
            0xC0..=0xC2 => {
                let k = inhalt.get(1..5)?;
                return Some((u16::from_be_bytes([k[2], k[3]]).into(), u16::from_be_bytes([k[0], k[1]]).into()));
            }
            0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => return None,
            _ => i = naechstes,
        }
    }
}

/// Aus dem ersten Chunk: `VP8X` (Fläche), `VP8L` (verlustfrei) oder `VP8 ` (verlustbehaftet).
fn webp_abmessungen(d: &[u8]) -> Option<(u32, u32)> {
    let art = d.get(12..16)?;
    let inhalt = d.get(20..)?;
    match art {
        b"VP8X" => {
            let k = inhalt.get(4..10)?;
            Some((u24(&k[..3]) + 1, u24(&k[3..]) + 1))
        }
        b"VP8L" => {
            let k = inhalt.get(..5)?;
            if k[0] != 0x2F { return None; }
            let bits = u32::from_le_bytes([k[1], k[2], k[3], k[4]]);
            Some(((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1))
        }
        b"VP8 " => {
            // Rahmenkennung (3 Bytes, Schlüsselbild), Startcode, dann je 14 Bit Breite und Höhe.
            let k = inhalt.get(..10)?;
            if k[0] & 1 != 0 || k[3..6] != [0x9D, 0x01, 0x2A] { return None; }
            Some(((u16::from_le_bytes([k[6], k[7]]) & 0x3FFF).into(), (u16::from_le_bytes([k[8], k[9]]) & 0x3FFF).into()))
        }
        _ => None,
    }
}

// ------------------------------------------------------------ PHP

/// Ob `d` eine Zeichenfolge trägt, mit der PHP-Code beginnt: `<?php` in jeder Schreibweise und,
/// mit `streng`, jedes `<?` außer der XML-Deklaration `<?xml version`. Mit `short_open_tag`
/// beginnt PHP schon bei `<?`, gleich was folgt (`<?=`, `<? `, `<?echo`). Selbst `<?xml:` wäre
/// dann gültiger Code (eine Sprungmarke `xml:`); erst `<?xml version` ist es nie (zwei Namen
/// hintereinander), und PHP führt eine Datei mit einem Syntaxfehler gar nicht aus.
fn php_anfang(d: &[u8], streng: bool) -> bool {
    d.windows(2).enumerate().any(|(i, w)| {
        w == b"<?"
            && if streng {
                !xml_deklaration(&d[i + 2..])
            } else {
                d.get(i + 2..i + 5).is_some_and(|p| p.eq_ignore_ascii_case(b"php"))
            }
    })
}

/// Ob `rest` (was auf `<?` folgt) mit `xml`, Leerraum und `version` beginnt.
fn xml_deklaration(rest: &[u8]) -> bool {
    let Some(nach_xml) = rest.get(..3).filter(|x| x.eq_ignore_ascii_case(b"xml")).map(|_| &rest[3..]) else { return false };
    let leer = nach_xml.iter().take_while(|b| b.is_ascii_whitespace()).count();
    leer > 0 && nach_xml[leer..].starts_with(b"version")
}

/// Für alles, was außer den gepackten Bilddaten bleibt (Farbprofil, Tabellen, Palette,
/// Kennzeichen): kein `<?` außer einer XML-Deklaration ([`php_anfang`]).
fn ohne_php(d: &[u8]) -> Result<(), Grund> {
    if php_anfang(d, true) { Err(PHP) } else { Ok(()) }
}

// ------------------------------------------------------------ EXIF: nur die Ausrichtung

/// Die Ausrichtung (1 bis 8) aus einem TIFF-Kopf mit IFD0, wie EXIF ihn trägt.
fn ausrichtung(tiff: &[u8]) -> Option<u16> {
    if tiff.len() < 8 { return None; }
    let gross = match &tiff[..4] {
        b"MM\0*" => true,
        b"II*\0" => false,
        _ => return None,
    };
    let u16_an = |i: usize| -> Option<u16> {
        let b = tiff.get(i..i + 2)?;
        Some(if gross { u16::from_be_bytes([b[0], b[1]]) } else { u16::from_le_bytes([b[0], b[1]]) })
    };
    let u32_an = |i: usize| -> Option<u32> {
        let b = tiff.get(i..i + 4)?;
        Some(if gross { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) } else { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) })
    };
    let ifd = u32_an(4)? as usize;
    let anzahl = u16_an(ifd)? as usize;
    for n in 0..anzahl.min(1000) {
        let e = ifd + 2 + n * 12;
        if u16_an(e)? == 0x0112 && u16_an(e + 2)? == 3 && u32_an(e + 4)? == 1 {
            let v = u16_an(e + 8)?;
            return (1..=8).contains(&v).then_some(v);
        }
    }
    None
}

/// Ein TIFF-Kopf mit IFD0 und genau einem Eintrag: der Ausrichtung.
fn tiff_nur_ausrichtung(v: u16) -> Vec<u8> {
    let mut t = Vec::with_capacity(26);
    t.extend_from_slice(b"MM\0*");
    t.extend_from_slice(&8u32.to_be_bytes());
    t.extend_from_slice(&1u16.to_be_bytes());
    t.extend_from_slice(&0x0112u16.to_be_bytes());
    t.extend_from_slice(&3u16.to_be_bytes());
    t.extend_from_slice(&1u32.to_be_bytes());
    t.extend_from_slice(&v.to_be_bytes());
    t.extend_from_slice(&[0, 0]);
    t.extend_from_slice(&0u32.to_be_bytes());
    t
}

/// Nur eine Ausrichtung, die etwas ändert, ist es wert, erhalten zu bleiben.
fn zu_erhalten(v: Option<u16>) -> Option<u16> { v.filter(|v| *v != 1) }

// ------------------------------------------------------------ JPEG

fn jpeg_segment(aus: &mut Vec<u8>, marker: u8, inhalt: &[u8]) -> Result<(), Grund> {
    let laenge = u16::try_from(inhalt.len() + 2).map_err(|_| "Segment zu lang")?;
    aus.extend_from_slice(&[0xFF, marker]);
    aus.extend_from_slice(&laenge.to_be_bytes());
    aus.extend_from_slice(inhalt);
    Ok(())
}

/// Ob ein Segment (Marker, Inhalt) bleibt; JFIF ohne Vorschaubild wird neu geschrieben.
fn jpeg_behalten(marker: u8, inhalt: &[u8]) -> Option<Vec<u8>> {
    match marker {
        // JFIF: Dichte bleibt, das Vorschaubild (Xthumb, Ythumb, Pixel) nicht.
        0xE0 if inhalt.len() >= 14 && inhalt.starts_with(b"JFIF\0") => {
            let mut j = inhalt[..14].to_vec();
            j[12] = 0;
            j[13] = 0;
            Some(j)
        }
        0xE2 if inhalt.starts_with(b"ICC_PROFILE\0") => Some(inhalt.to_vec()),
        0xEE if inhalt.starts_with(b"Adobe") => Some(inhalt.to_vec()),
        0xE0..=0xEF | 0xFE => None,
        _ => Some(inhalt.to_vec()),
    }
}

fn jpeg(d: &[u8]) -> Result<(Vec<u8>, Option<u16>), Grund> {
    if !d.starts_with(&[0xFF, 0xD8]) { return Err("kein JPEG"); }
    let mut aus = Vec::with_capacity(d.len());
    aus.extend_from_slice(&[0xFF, 0xD8]);
    let mut i = 2;
    // Kopf bis zum ersten Scan: erst sammeln, damit das minimale EXIF vorn stehen kann.
    let mut kopf: Vec<(u8, Vec<u8>)> = Vec::new();
    let mut orientierung = None;
    let behalten;
    loop {
        let (marker, naechstes) = jpeg_marker(d, i)?;
        i = naechstes;
        match marker {
            0xD8 => return Err("doppelter Bildanfang"),
            0xD9 => return Err("Bildende vor den Bilddaten"),
            0x01 | 0xD0..=0xD7 => continue,
            _ => {}
        }
        let (inhalt, naechstes) = jpeg_inhalt(d, i)?;
        i = naechstes;
        if marker == 0xE1 && inhalt.starts_with(b"Exif\0\0") && orientierung.is_none() {
            orientierung = ausrichtung(&inhalt[6..]);
        }
        if marker == 0xDA {
            // JFIF zuerst, dann das minimale EXIF, dann der Rest des Kopfs.
            let (jfif, rest): (Vec<_>, Vec<_>) = kopf.into_iter().partition(|(m, _)| *m == 0xE0);
            for (m, x) in jfif { jpeg_segment(&mut aus, m, &x)?; }
            behalten = zu_erhalten(orientierung);
            if let Some(v) = behalten {
                let mut exif = b"Exif\0\0".to_vec();
                exif.extend_from_slice(&tiff_nur_ausrichtung(v));
                jpeg_segment(&mut aus, 0xE1, &exif)?;
            }
            for (m, x) in rest { jpeg_segment(&mut aus, m, &x)?; }
            ohne_php(inhalt)?;
            jpeg_segment(&mut aus, 0xDA, inhalt)?;
            break;
        }
        if let Some(x) = jpeg_behalten(marker, inhalt) {
            ohne_php(&x)?;
            kopf.push((marker, x));
        }
    }
    // Bilddaten und (progressiv) weitere Tabellen und Scans bis zum Bildende.
    loop {
        i = jpeg_scan(d, i, &mut aus)?;
        let (marker, naechstes) = jpeg_marker(d, i)?;
        i = naechstes;
        match marker {
            0xD9 => {
                aus.extend_from_slice(&[0xFF, 0xD9]);
                return Ok((aus, behalten));
            }
            0xD8 => return Err("doppelter Bildanfang"),
            0x01 | 0xD0..=0xD7 => {
                aus.extend_from_slice(&[0xFF, marker]);
                continue;
            }
            _ => {}
        }
        let (inhalt, naechstes) = jpeg_inhalt(d, i)?;
        i = naechstes;
        if let Some(x) = jpeg_behalten(marker, inhalt) {
            ohne_php(&x)?;
            jpeg_segment(&mut aus, marker, &x)?;
        }
    }
}

/// Der nächste Marker ab `i` (Füllbytes übersprungen): (Marker, Position danach).
fn jpeg_marker(d: &[u8], mut i: usize) -> Result<(u8, usize), Grund> {
    if d.get(i) != Some(&0xFF) { return Err("Marker erwartet"); }
    while d.get(i) == Some(&0xFF) { i += 1; }
    let m = *d.get(i).ok_or("abgeschnitten")?;
    if m == 0 { return Err("Marker erwartet"); }
    Ok((m, i + 1))
}

/// Der Inhalt eines Segments ab `i` (nach dem Marker): (Inhalt, Position danach).
fn jpeg_inhalt(d: &[u8], i: usize) -> Result<(&[u8], usize), Grund> {
    let l = d.get(i..i + 2).ok_or("abgeschnitten")?;
    let laenge = u16::from_be_bytes([l[0], l[1]]) as usize;
    if laenge < 2 { return Err("ungültige Segmentlänge"); }
    let inhalt = d.get(i + 2..i + laenge).ok_or("abgeschnitten")?;
    Ok((inhalt, i + laenge))
}

/// Kopiert entropiekodierte Daten ab `i` bis zum nächsten Marker (außer RSTn und gestopften
/// Bytes) und liefert dessen Position.
fn jpeg_scan(d: &[u8], mut i: usize, aus: &mut Vec<u8>) -> Result<usize, Grund> {
    loop {
        let rest = d.get(i..).ok_or("abgeschnitten")?;
        let Some(ff) = rest.iter().position(|b| *b == 0xFF) else { return Err("Bildende fehlt") };
        aus.extend_from_slice(&rest[..ff]);
        i += ff;
        match d.get(i + 1) {
            None => return Err("Bildende fehlt"),
            Some(0x00) | Some(0xD0..=0xD7) => {
                aus.extend_from_slice(&d[i..i + 2]);
                i += 2;
            }
            // Füllbyte vor einem Marker.
            Some(0xFF) => i += 1,
            Some(_) => return Ok(i),
        }
    }
}

// ------------------------------------------------------------ PNG

const PNG_SIGNATUR: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Chunks, die zur Darstellung gehören (Pixel, Transparenz, Farbe, Dichte, Animation).
const PNG_BEHALTEN: [&[u8; 4]; 19] = [
    b"IHDR", b"PLTE", b"IDAT", b"IEND", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"iCCP", b"sBIT", b"bKGD", b"pHYs", b"cICP", b"mDCV", b"cLLI", b"acTL", b"fcTL", b"fdAT", b"hIST",
];

fn png_chunk(aus: &mut Vec<u8>, art: &[u8], inhalt: &[u8]) -> Result<(), Grund> {
    let laenge = u32::try_from(inhalt.len()).map_err(|_| "Chunk zu lang")?;
    aus.extend_from_slice(&laenge.to_be_bytes());
    aus.extend_from_slice(art);
    aus.extend_from_slice(inhalt);
    let mut crc = flate2::Crc::new();
    crc.update(art);
    crc.update(inhalt);
    aus.extend_from_slice(&crc.sum().to_be_bytes());
    Ok(())
}

fn png(d: &[u8]) -> Result<(Vec<u8>, Option<u16>), Grund> {
    if !d.starts_with(PNG_SIGNATUR) { return Err("kein PNG"); }
    let mut aus = Vec::with_capacity(d.len());
    aus.extend_from_slice(PNG_SIGNATUR);
    let mut i = PNG_SIGNATUR.len();
    let mut orientierung = None;
    // Die Ausrichtung, die vor die Bilddaten geschrieben wurde (`Some(None)`: keine).
    let mut geschrieben: Option<Option<u16>> = None;
    let mut erster = true;
    loop {
        let kopf = d.get(i..i + 8).ok_or("abgeschnitten")?;
        let laenge = u32::from_be_bytes([kopf[0], kopf[1], kopf[2], kopf[3]]) as usize;
        let art: [u8; 4] = [kopf[4], kopf[5], kopf[6], kopf[7]];
        let ganz = d.get(i..i.checked_add(12 + laenge).ok_or("abgeschnitten")?).ok_or("abgeschnitten")?;
        let inhalt = &ganz[8..8 + laenge];
        if erster && &art != b"IHDR" { return Err("IHDR fehlt"); }
        erster = false;
        if &art == b"eXIf" && orientierung.is_none() {
            orientierung = ausrichtung(inhalt);
        }
        // Die Ausrichtung gehört vor die Bilddaten.
        if (&art == b"IDAT" || &art == b"IEND") && geschrieben.is_none() {
            let v = zu_erhalten(orientierung);
            if let Some(v) = v { png_chunk(&mut aus, b"eXIf", &tiff_nur_ausrichtung(v))?; }
            geschrieben = Some(v);
        }
        if &art == b"fcTL" {
            // Ein Einzelbild der Animation: Folgenummer, Breite, Höhe.
            let k = inhalt.get(4..12).ok_or("fcTL zu kurz")?;
            einzelbild_pruefen(u32::from_be_bytes([k[0], k[1], k[2], k[3]]), u32::from_be_bytes([k[4], k[5], k[6], k[7]]))?;
        }
        if PNG_BEHALTEN.iter().any(|b| **b == art) {
            if &art != b"IDAT" && &art != b"fdAT" { ohne_php(inhalt)?; }
            aus.extend_from_slice(ganz);
        } else if art[0].is_ascii_uppercase() {
            // Unbekannter kritischer Chunk: ohne ihn wäre das Bild ein anderes.
            return Err("unbekannter kritischer Chunk");
        }
        i += ganz.len();
        if &art == b"IEND" { return Ok((aus, geschrieben.flatten())); }
    }
}

// ------------------------------------------------------------ WebP

fn webp(d: &[u8]) -> Result<(Vec<u8>, Option<u16>), Grund> {
    if d.len() < 12 || &d[..4] != b"RIFF" || &d[8..12] != b"WEBP" { return Err("kein WebP"); }
    let groesse = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    let ende = groesse.checked_add(8).ok_or("abgeschnitten")?;
    if ende > d.len() || ende < 12 { return Err("abgeschnitten"); }
    let mut chunks: Vec<([u8; 4], Vec<u8>)> = Vec::new();
    let mut orientierung = None;
    let mut i = 12;
    while i < ende {
        let kopf = d.get(i..i + 8).ok_or("abgeschnitten")?;
        let art: [u8; 4] = [kopf[0], kopf[1], kopf[2], kopf[3]];
        let laenge = u32::from_le_bytes([kopf[4], kopf[5], kopf[6], kopf[7]]) as usize;
        let inhalt = d.get(i + 8..(i + 8).checked_add(laenge).ok_or("abgeschnitten")?).ok_or("abgeschnitten")?;
        i += 8 + laenge + (laenge & 1);
        match &art {
            b"EXIF" => {
                let tiff = inhalt.strip_prefix(b"Exif\0\0").unwrap_or(inhalt);
                if orientierung.is_none() { orientierung = ausrichtung(tiff); }
            }
            b"VP8X" | b"ANIM" | b"ICCP" => {
                ohne_php(inhalt)?;
                chunks.push((art, inhalt.to_vec()));
            }
            b"ANMF" => {
                // Ein Einzelbild der Animation: x, y, Breite - 1, Höhe - 1 (je 24 Bit).
                let k = inhalt.get(6..12).ok_or("ANMF zu kurz")?;
                einzelbild_pruefen(u24(&k[..3]) + 1, u24(&k[3..]) + 1)?;
                chunks.push((art, inhalt.to_vec()));
            }
            b"VP8 " | b"VP8L" | b"ALPH" => chunks.push((art, inhalt.to_vec())),
            _ => {}
        }
    }
    let erweitert = chunks.first().is_some_and(|(a, _)| a == b"VP8X");
    if !erweitert && chunks.iter().any(|(a, _)| a == b"VP8X") { return Err("VP8X an falscher Stelle"); }
    let orientierung = zu_erhalten(orientierung).filter(|_| erweitert);
    if erweitert {
        let flags = chunks[0].1.first_mut().ok_or("VP8X zu kurz")?;
        // Bits nach der Spezifikation: 0x08 EXIF, 0x04 XMP.
        *flags &= !0x0C;
        if orientierung.is_some() { *flags |= 0x08; }
    }
    if let Some(v) = orientierung { chunks.push((*b"EXIF", tiff_nur_ausrichtung(v))); }
    let mut koerper = Vec::with_capacity(d.len());
    koerper.extend_from_slice(b"WEBP");
    for (art, inhalt) in &chunks {
        koerper.extend_from_slice(art);
        koerper.extend_from_slice(&u32::try_from(inhalt.len()).map_err(|_| "Chunk zu lang")?.to_le_bytes());
        koerper.extend_from_slice(inhalt);
        if inhalt.len() & 1 == 1 { koerper.push(0); }
    }
    let mut aus = Vec::with_capacity(koerper.len() + 8);
    aus.extend_from_slice(b"RIFF");
    aus.extend_from_slice(&u32::try_from(koerper.len()).map_err(|_| "zu groß")?.to_le_bytes());
    aus.extend_from_slice(&koerper);
    Ok((aus, orientierung))
}

// ------------------------------------------------------------ GIF

/// Das Ende einer Folge von Unterblöcken ab `i` (nach dem Null-Block).
fn gif_unterbloecke(d: &[u8], mut i: usize) -> Result<usize, Grund> {
    loop {
        let n = *d.get(i).ok_or("abgeschnitten")? as usize;
        i += 1;
        if n == 0 { return Ok(i); }
        i += n;
        if i > d.len() { return Err("abgeschnitten"); }
    }
}

fn gif(d: &[u8]) -> Result<(Vec<u8>, Option<u16>), Grund> {
    if d.len() < 13 || !(d.starts_with(b"GIF87a") || d.starts_with(b"GIF89a")) { return Err("kein GIF"); }
    let mut i = 13;
    if d[10] & 0x80 != 0 { i += 3 << ((d[10] & 7) + 1); }
    if i > d.len() { return Err("abgeschnitten"); }
    // Kopf und Palette.
    ohne_php(&d[..i])?;
    let mut aus = Vec::with_capacity(d.len());
    aus.extend_from_slice(&d[..i]);
    loop {
        match *d.get(i).ok_or("abgeschnitten")? {
            0x21 => {
                let art = *d.get(i + 1).ok_or("abgeschnitten")?;
                let ende = gif_unterbloecke(d, i + 2)?;
                let behalten = match art {
                    // Grafiksteuerung (Verzögerung, Transparenz) und Klartext gehören zum Bild.
                    0xF9 | 0x01 => true,
                    0xFF => {
                        let kennung = d.get(i + 3..i + 14).unwrap_or(&[]);
                        d.get(i + 2) == Some(&11) && [b"NETSCAPE2.0", b"ANIMEXTS1.0", b"ICCRGBG1012"].iter().any(|k| kennung == *k)
                    }
                    _ => false,
                };
                if behalten {
                    ohne_php(&d[i..ende])?;
                    aus.extend_from_slice(&d[i..ende]);
                }
                i = ende;
            }
            0x2C => {
                let kopf = d.get(i..i + 10).ok_or("abgeschnitten")?;
                // Jedes Einzelbild in den Grenzen, nicht nur die Fläche im Kopf der Datei.
                einzelbild_pruefen(u16::from_le_bytes([kopf[5], kopf[6]]).into(), u16::from_le_bytes([kopf[7], kopf[8]]).into())?;
                let mut j = i + 10;
                if kopf[9] & 0x80 != 0 { j += 3 << ((kopf[9] & 7) + 1); }
                // Bildbeschreibung und lokale Palette, dann die Mindestcodelänge des LZW und die Daten.
                ohne_php(d.get(i..j).ok_or("abgeschnitten")?)?;
                let ende = gif_unterbloecke(d, j + 1)?;
                aus.extend_from_slice(d.get(i..ende).ok_or("abgeschnitten")?);
                i = ende;
            }
            0x3B => {
                aus.push(0x3B);
                return Ok((aus, None));
            }
            _ => return Err("unbekannter Block"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
    use std::io::Cursor;

    fn enthaelt(h: &[u8], nadel: &[u8]) -> bool { h.windows(nadel.len()).any(|w| w == nadel) }

    fn exif_mit(orientierung: u16, mit_gps: bool) -> Vec<u8> {
        // Little Endian, IFD0 mit Hersteller, Ausrichtung und (wahlweise) Verweis auf GPS.
        let mut t = b"II*\0".to_vec();
        t.extend_from_slice(&8u32.to_le_bytes());
        let eintraege: u16 = if mit_gps { 3 } else { 2 };
        t.extend_from_slice(&eintraege.to_le_bytes());
        let daten_ab = 8 + 2 + 12 * eintraege as u32 + 4;
        // Make (ASCII, 16 Bytes, ausgelagert)
        t.extend_from_slice(&0x010Fu16.to_le_bytes());
        t.extend_from_slice(&2u16.to_le_bytes());
        t.extend_from_slice(&16u32.to_le_bytes());
        t.extend_from_slice(&daten_ab.to_le_bytes());
        t.extend_from_slice(&0x0112u16.to_le_bytes());
        t.extend_from_slice(&3u16.to_le_bytes());
        t.extend_from_slice(&1u32.to_le_bytes());
        t.extend_from_slice(&orientierung.to_le_bytes());
        t.extend_from_slice(&[0, 0]);
        if mit_gps {
            t.extend_from_slice(&0x8825u16.to_le_bytes());
            t.extend_from_slice(&4u16.to_le_bytes());
            t.extend_from_slice(&1u32.to_le_bytes());
            t.extend_from_slice(&(daten_ab + 16).to_le_bytes());
        }
        t.extend_from_slice(&0u32.to_le_bytes());
        t.extend_from_slice(b"Beispielkamera\0\0");
        t.extend_from_slice(b"GPS-48.1374N-11.5755E");
        t
    }

    fn rgb(b: u32, h: u32) -> RgbImage { RgbImage::from_fn(b, h, |x, y| Rgb([(x * 7 % 256) as u8, (y * 5 % 256) as u8, 120])) }

    fn jpeg_roh(bild: &RgbImage) -> Vec<u8> {
        let mut aus = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut aus, 90).encode_image(bild).unwrap();
        aus
    }

    fn png_roh(bild: &RgbaImage) -> Vec<u8> {
        let mut roh = Vec::new();
        bild.write_to(&mut Cursor::new(&mut roh), ImageFormat::Png).unwrap();
        roh
    }

    fn segment(marker: u8, inhalt: &[u8]) -> Vec<u8> {
        let mut s = Vec::new();
        jpeg_segment(&mut s, marker, inhalt).unwrap();
        s
    }

    /// Fügt Segmente gleich nach dem Bildanfang ein.
    fn jpeg_mit(roh: &[u8], segmente: &[Vec<u8>]) -> Vec<u8> {
        let mut d = roh[..2].to_vec();
        for s in segmente { d.extend_from_slice(s); }
        d.extend_from_slice(&roh[2..]);
        d
    }

    #[test]
    fn ausrichtung_wird_gelesen() {
        assert_eq!(ausrichtung(&exif_mit(6, true)), Some(6));
        assert_eq!(ausrichtung(&tiff_nur_ausrichtung(8)), Some(8));
        assert_eq!(ausrichtung(b"kaputt"), None);
        assert_eq!(ausrichtung(&exif_mit(42, false)), None);
    }

    #[test]
    fn php_wird_erkannt() {
        assert!(php_anfang(b"xx<?php", false) && php_anfang(b"<?PhP ", false) && php_anfang(b"<?=", true));
        assert!(!php_anfang(b"<?=", false) && !php_anfang(b"< ?php", true) && !php_anfang(b"<?", false) && !php_anfang(b"<? echo 1;", false));
        // Streng (außerhalb der gepackten Bilddaten): auch die Kurzform, in jeder Gestalt.
        for kurz in [&b"<? system($_GET[1]);"[..], b"<?echo 1;", b"<?ph", b"<?", b"x<?\n", b"<?xml: system(1);", b"<?xmlversion", b"<?xml"] {
            assert!(php_anfang(kurz, true), "{}", String::from_utf8_lossy(kurz));
        }
        // Eine echte XML-Deklaration ist in PHP immer ein Syntaxfehler und bleibt erlaubt.
        assert!(!php_anfang(b"<?xml version=\"1.0\"?><a/>", true) && !php_anfang(b"<?XML\t version='1.0'?>", true) && !php_anfang(b"< ? >", true));
    }

    #[test]
    fn jpeg_ohne_metadaten_mit_ausrichtung() {
        let bild = rgb(40, 20);
        let roh = jpeg_roh(&bild);
        // Ohne Metadaten bleibt die Datei Byte für Byte.
        let b = fuer_die_website("image/jpeg", &roh).unwrap();
        assert_eq!((b.typ, b.breite, b.hoehe), ("image/jpeg", 40, 20));
        assert_eq!(b.daten, roh);
        let mut exif = b"Exif\0\0".to_vec();
        exif.extend_from_slice(&exif_mit(6, true));
        let mut mit = jpeg_mit(&roh, &[segment(0xE1, &exif), segment(0xFE, b"<?php phpinfo(); ?>"), segment(0xED, b"Photoshop 3.0\0<?= `id` ?>"), segment(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta>Alex Beispiel</x:xmpmeta>")]);
        mit.extend_from_slice(b"<?php echo 1; ?>");
        let b = fuer_die_website("image/jpeg", &mit).unwrap();
        // Gedreht um 90 Grad: wie angezeigt 20 × 40.
        assert_eq!((b.breite, b.hoehe), (20, 40));
        for weg in [&b"Beispielkamera"[..], b"GPS-48", b"<?php", b"<?= `id`", b"Alex Beispiel", b"Photoshop"] { assert!(!enthaelt(&b.daten, weg), "{}", String::from_utf8_lossy(weg)); }
        assert_eq!(ausrichtung(&b.daten[b.daten.windows(6).position(|w| w == b"Exif\0\0").unwrap() + 6..]), Some(6));
        // Dieselben Pixel: Die Bilddaten sind unverändert.
        assert_eq!(image::load_from_memory(&b.daten).unwrap().to_rgb8(), image::load_from_memory(&roh).unwrap().to_rgb8());
    }

    #[test]
    fn png_ohne_text_und_exif() {
        let bild = RgbaImage::from_pixel(3, 2, Rgba([10, 20, 30, 255]));
        let roh = png_roh(&bild);
        // tEXt und eXIf vor IDAT einfügen, iCCP behalten.
        let idat = roh.windows(4).position(|w| w == b"IDAT").unwrap() - 4;
        let mut mit = roh[..idat].to_vec();
        png_chunk(&mut mit, b"iCCP", b"profil\0\0xyz").unwrap();
        png_chunk(&mut mit, b"tEXt", b"Author\0Alex Beispiel <?php ?>").unwrap();
        png_chunk(&mut mit, b"eXIf", &exif_mit(6, true)).unwrap();
        png_chunk(&mut mit, b"prVt", b"privat").unwrap();
        mit.extend_from_slice(&roh[idat..]);
        mit.extend_from_slice(b"ANGEHAENGT <?php ?>");
        let b = fuer_die_website("image/png", &mit).unwrap();
        let s = String::from_utf8_lossy(&b.daten);
        assert!(!s.contains("Alex Beispiel") && !s.contains("Beispielkamera") && !s.contains("GPS") && !s.contains("prVt") && !s.contains("ANGEHAENGT") && !s.contains("<?php"));
        assert!(s.contains("iCCP") && s.contains("eXIf"));
        assert_eq!((b.breite, b.hoehe), (2, 3));
        assert_eq!(image::load_from_memory(&b.daten).unwrap().to_rgba8(), bild);
        // Ohne Metadaten bleibt die Datei Byte für Byte.
        assert_eq!(fuer_die_website("image/png", &roh).unwrap().daten, roh);
    }

    #[test]
    fn webp_und_gif_bleiben_wie_sie_sind() {
        let bild = RgbaImage::from_fn(6, 4, |x, y| Rgba([(x * 40) as u8, (y * 60) as u8, 9, 255]));
        let mut webp = Vec::new();
        image::codecs::webp::WebPEncoder::new_lossless(&mut webp).encode(&bild, 6, 4, image::ExtendedColorType::Rgba8).unwrap();
        let b = fuer_die_website("image/webp", &webp).unwrap();
        assert_eq!((b.typ, b.breite, b.hoehe, &b.daten), ("image/webp", 6, 4, &webp));
        // Ein GIF mit zwei Einzelbildern und einem Kommentar mit PHP.
        let mut gif = Vec::new();
        {
            let mut e = image::codecs::gif::GifEncoder::new(&mut gif);
            e.set_repeat(image::codecs::gif::Repeat::Infinite).unwrap();
            for farbe in [[200, 0, 0, 255], [0, 0, 200, 255]] {
                e.encode_frame(image::Frame::from_parts(RgbaImage::from_pixel(5, 3, Rgba(farbe)), 0, 0, image::Delay::from_numer_denom_ms(100, 1))).unwrap();
            }
        }
        let b = fuer_die_website("image/gif", &gif).unwrap();
        assert_eq!((b.typ, b.breite, b.hoehe, &b.daten), ("image/gif", 5, 3, &gif));
        let kommentar = [&[0x21u8, 0xFE, 19][..], b"<?php phpinfo(); ?>", &[0]].concat();
        let mit = [&gif[..gif.len() - 1], &kommentar, &[0x3B]].concat();
        assert_eq!(fuer_die_website("image/gif", &mit).unwrap().daten, gif);
    }

    #[test]
    fn php_das_bliebe_wird_abgelehnt() {
        let roh = jpeg_roh(&rgb(16, 16));
        let php = |f: Fehler| assert!(f.code == "ungueltig" && f.text.contains("PHP"), "{}", f.text);
        // Im Farbprofil (bleibt erhalten): `<?=`, `<?php` und die Kurzform `<? `, die PHP mit
        // `short_open_tag` ausführt; ebenso im Adobe-Segment und in einer Quantisierungstabelle.
        for nutzlast in [&b"<?= `id` ?>"[..], b"<?PHP system($_GET[1]);", b"<? system($_GET[1]); __halt_compiler();", b"<?xml: system(1);"] {
            let icc = [&b"ICC_PROFILE\0\x01\x01"[..], nutzlast].concat();
            php(fuer_die_website("image/jpeg", &jpeg_mit(&roh, &[segment(0xE2, &icc)])).unwrap_err());
        }
        php(fuer_die_website("image/jpeg", &jpeg_mit(&roh, &[segment(0xEE, b"Adobe\0<?echo 1;")])).unwrap_err());
        let dqt = [&[0u8][..], b"<?system($_GET[1]);__halt_compiler();", &[1u8; 27]].concat();
        php(fuer_die_website("image/jpeg", &jpeg_mit(&roh, &[segment(0xDB, &dqt)])).unwrap_err());
        // Eine XML-Deklaration im Farbprofil ist kein PHP.
        let icc = [&b"ICC_PROFILE\0\x01\x01"[..], b"<?xml version=\"1.0\"?><meta/>"].concat();
        assert!(fuer_die_website("image/jpeg", &jpeg_mit(&roh, &[segment(0xE2, &icc)])).is_ok());
        // In den gepackten Bilddaten: `<?php` (zufällig dort fast nie), `<?=` und `<? ` dagegen
        // nicht, denn zwei oder drei Bytes stehen dort zufällig; dort schützt die `.htaccess`.
        let sos = roh.windows(2).rposition(|w| w == [0xFF, 0xDA]).unwrap();
        let daten_ab = sos + 2 + usize::from(u16::from_be_bytes([roh[sos + 2], roh[sos + 3]]));
        let mut im_bild = roh.clone();
        im_bild.splice(daten_ab..daten_ab, b"<?php ".iter().copied());
        php(fuer_die_website("image/jpeg", &im_bild).unwrap_err());
        for zufall in [&b"<?="[..], b"<? "] {
            let mut kurz = roh.clone();
            kurz.splice(daten_ab..daten_ab, zufall.iter().copied());
            assert!(fuer_die_website("image/jpeg", &kurz).is_ok());
        }
        // In Hilfschunks eines PNG (iCCP, tRNS) und in der Palette und den Erweiterungen eines GIF.
        let png = png_roh(&RgbaImage::from_pixel(2, 2, Rgba([1, 2, 3, 255])));
        let idat = png.windows(4).position(|w| w == b"IDAT").unwrap() - 4;
        for (art, inhalt) in [(b"iCCP", &b"<?php\0\0x"[..]), (b"iCCP", &b"p\0\0<? x"[..]), (b"tRNS", &b"<?"[..])] {
            let mut mit = png[..idat].to_vec();
            png_chunk(&mut mit, art, inhalt).unwrap();
            mit.extend_from_slice(&png[idat..]);
            php(fuer_die_website("image/png", &mit).unwrap_err());
        }
        let bild = b"\x2C\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00\x3B";
        for palette in [&b"<?="[..], b"<? "] {
            let gif = [&b"GIF89a\x01\x00\x01\x00\x80\x00\x00"[..], palette, b"\x00\x00\x00", bild].concat();
            php(fuer_die_website("image/gif", &gif).unwrap_err());
        }
        let animation = b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\x00\x00\x04<? 1\x00";
        let gif = [&b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xFF\xFF\xFF"[..], animation, bild].concat();
        php(fuer_die_website("image/gif", &gif).unwrap_err());
    }

    #[test]
    fn abmessungen_wie_ein_dekodierer() {
        let jpeg = jpeg_roh(&rgb(37, 23));
        let png = png_roh(&RgbaImage::from_pixel(41, 7, Rgba([0, 0, 0, 255])));
        let mut gif = Vec::new();
        image::codecs::gif::GifEncoder::new(&mut gif).encode(RgbaImage::from_pixel(9, 13, Rgba([1, 2, 3, 255])).as_raw(), 9, 13, image::ExtendedColorType::Rgba8).unwrap();
        let mut webp = Vec::new();
        image::codecs::webp::WebPEncoder::new_lossless(&mut webp).encode(RgbaImage::from_pixel(300, 5000, Rgba([1, 2, 3, 128])).as_raw(), 300, 5000, image::ExtendedColorType::Rgba8).unwrap();
        for (typ, format, d) in [("image/jpeg", ImageFormat::Jpeg, &jpeg), ("image/png", ImageFormat::Png, &png), ("image/gif", ImageFormat::Gif, &gif), ("image/webp", ImageFormat::WebP, &webp)] {
            let erwartet = image::ImageReader::with_format(Cursor::new(d), format).into_dimensions().unwrap();
            assert_eq!(abmessungen(typ, d), Some(erwartet), "{typ}");
            assert_eq!(fuer_die_website(typ, d).map(|b| (b.breite, b.hoehe)).unwrap(), erwartet, "{typ}");
        }
        // Verlustbehaftetes WebP (nur der Kopf) und eine erweiterte Fläche, je 800 × 600.
        let vp8 = [&b"RIFF\x16\0\0\0WEBPVP8 \x0a\0\0\0"[..], &[0x10, 0x02, 0x00, 0x9D, 0x01, 0x2A, 0x20, 0x03, 0x58, 0x02]].concat();
        assert_eq!(abmessungen("image/webp", &vp8), Some((800, 600)));
        let vp8x = [&b"RIFF\x16\0\0\0WEBPVP8X\x0a\0\0\0"[..], &[0x10, 0, 0, 0, 0x1F, 0x03, 0x00, 0x57, 0x02, 0x00]].concat();
        assert_eq!(abmessungen("image/webp", &vp8x), Some((800, 600)));
        // JPEG mit arithmetischer Kodierung zeigt kein Browser.
        let mut arith = jpeg.clone();
        let sof = arith.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        arith[sof + 1] = 0xC9;
        assert_eq!(abmessungen("image/jpeg", &arith), None);
        assert_eq!(fuer_die_website("image/jpeg", &arith).unwrap_err().code, "ungueltig");
    }

    #[test]
    fn einzelbilder_von_animationen_in_den_grenzen() {
        // APNG: 1 × 1, aber ein Einzelbild mit 13 000 × 1.
        let png = png_roh(&RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 255])));
        let idat = png.windows(4).position(|w| w == b"IDAT").unwrap() - 4;
        let mut apng = png[..idat].to_vec();
        png_chunk(&mut apng, b"acTL", &[0, 0, 0, 1, 0, 0, 0, 0]).unwrap();
        let mut fctl = vec![0u8; 4];
        fctl.extend_from_slice(&13_000u32.to_be_bytes());
        fctl.extend_from_slice(&1u32.to_be_bytes());
        fctl.extend_from_slice(&[0; 14]);
        png_chunk(&mut apng, b"fcTL", &fctl).unwrap();
        apng.extend_from_slice(&png[idat..]);
        assert_eq!(fuer_die_website("image/png", &apng).unwrap_err().code, "zu_gross");
        // Animiertes WebP: Fläche 1 × 1, ein Einzelbild mit 13 000 × 1.
        let mut koerper = b"WEBP".to_vec();
        for (art, inhalt) in [(b"VP8X", vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0]), (b"ANIM", vec![0; 6]), (b"ANMF", vec![0, 0, 0, 0, 0, 0, 0xC7, 0x32, 0, 0, 0, 0, 0, 0, 0, 0])] {
            koerper.extend_from_slice(art);
            koerper.extend_from_slice(&(inhalt.len() as u32).to_le_bytes());
            koerper.extend_from_slice(&inhalt);
        }
        let webp = [&b"RIFF"[..], &(koerper.len() as u32).to_le_bytes(), &koerper].concat();
        assert_eq!(fuer_die_website("image/webp", &webp).unwrap_err().code, "zu_gross");
    }

    #[test]
    fn grenzen_aus_dem_kopf() {
        // Eine PNG, deren Kopf 13 000 × 1 nennt, und eine mit 30 Megapixel: abgelehnt, ohne zu dekodieren.
        for (b, h) in [(13_000u32, 1u32), (6_000, 5_000)] {
            let mut ihdr = Vec::new();
            ihdr.extend_from_slice(&b.to_be_bytes());
            ihdr.extend_from_slice(&h.to_be_bytes());
            ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
            let mut d = PNG_SIGNATUR.to_vec();
            png_chunk(&mut d, b"IHDR", &ihdr).unwrap();
            png_chunk(&mut d, b"IDAT", &[0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01]).unwrap();
            png_chunk(&mut d, b"IEND", &[]).unwrap();
            assert_eq!(fuer_die_website("image/png", &d).unwrap_err().code, "zu_gross", "{b} × {h}");
        }
        // Ein GIF, dessen Einzelbild größer ist als die Fläche im Kopf.
        let gif = b"GIF89a\x01\x00\x01\x00\x00\x00\x00\x2C\x00\x00\x00\x00\xFF\xFF\xFF\xFF\x00\x02\x02\x44\x01\x00\x3B";
        assert_eq!(fuer_die_website("image/gif", gif).unwrap_err().code, "zu_gross");
        let mut zu_viel = png_roh(&RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 255])));
        zu_viel.resize(bilder::MAX_BYTES + 1, 0);
        assert_eq!(fuer_die_website("image/png", &zu_viel).unwrap_err().code, "zu_gross");
        assert_eq!(fuer_die_website("image/png", b"").unwrap_err().code, "ungueltig");
        assert_eq!(fuer_die_website("image/svg+xml", b"<svg/>").unwrap_err().code, "ungueltig");
        assert_eq!(fuer_die_website("image/gif", b"GIF89a kaputt").unwrap_err().code, "ungueltig");
        assert_eq!(fuer_die_website("image/png", &jpeg_roh(&rgb(4, 4))).unwrap_err().code, "ungueltig");
    }
}
