//! Dateiart am Inhalt erkennen, Dateinamen bereinigen.
//!
//! Der Medientyp kommt aus den ersten Bytes, nie aus der Endung oder dem Typ, den der Browser
//! mitschickt: Sonst würde eine ausführbare Datei namens `bild.png` als Bild ausgeliefert. Nur
//! innerhalb eines erkannten ZIP- oder OLE-Behälters unterscheidet die Endung zwischen Word,
//! Excel und Co.; diese Typen werden nie eingebettet angezeigt. Was nichts Bekanntes ist, bleibt
//! `application/octet-stream` und wird nur als Download ausgeliefert. HTML und SVG sind hier
//! einfacher Text: Sie werden nie als `text/html` oder `image/svg+xml` ausgeliefert.

/// So viele Bytes vom Anfang einer Datei reichen zum Erkennen.
pub const KOPF_BYTES: usize = 8192;
/// Unbekannter Inhalt: nur als Download.
pub const UNBEKANNT: &str = "application/octet-stream";
/// Bilder, die der Browser sicher selbst darstellt (eingebettet ausliefern, Website-tauglich).
pub const BILDTYPEN: &[&str] = &["image/png", "image/jpeg", "image/gif", "image/webp"];
/// Höchstlänge eines Dateinamens (Zeichen).
pub const MAX_NAME: usize = 200;

fn endung(name: &str) -> String {
    name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default()
}

/// Gültiges UTF-8 ohne NUL-Bytes; eine am Ende abgeschnittene Zeichenfolge zählt mit (der Kopf
/// endet mitten in der Datei).
fn ist_text(k: &[u8]) -> bool {
    if k.is_empty() || k.contains(&0) {
        return false;
    }
    match std::str::from_utf8(k) {
        Ok(_) => true,
        Err(e) => e.error_len().is_none() && e.valid_up_to() + 4 > k.len(),
    }
}

/// Der Medientyp nach den ersten Bytes (`kopf`, mindestens `KOPF_BYTES` oder die ganze Datei).
pub fn typ_erkennen(k: &[u8], name: &str) -> &'static str {
    let ab = |i: usize, muster: &[u8]| k.len() >= i + muster.len() && &k[i..i + muster.len()] == muster;
    if ab(0, b"\x89PNG\r\n\x1a\n") {
        return "image/png";
    }
    if ab(0, &[0xFF, 0xD8, 0xFF]) {
        return "image/jpeg";
    }
    if ab(0, b"GIF87a") || ab(0, b"GIF89a") {
        return "image/gif";
    }
    if ab(0, b"RIFF") && ab(8, b"WEBP") {
        return "image/webp";
    }
    if ab(0, b"RIFF") && ab(8, b"WAVE") {
        return "audio/wav";
    }
    if ab(0, b"%PDF-") {
        return "application/pdf";
    }
    if ab(0, b"OggS") {
        return "audio/ogg";
    }
    if ab(0, b"fLaC") {
        return "audio/flac";
    }
    if ab(0, b"ID3") || (k.len() >= 2 && k[0] == 0xFF && matches!(k[1], 0xFB | 0xF3 | 0xF2 | 0xFA | 0xE3)) {
        return "audio/mpeg";
    }
    if ab(4, b"ftyp") {
        return if ab(8, b"M4A ") || ab(8, b"M4B ") {
            "audio/mp4"
        } else if ab(8, b"qt  ") {
            "video/quicktime"
        } else if ab(8, b"heic") || ab(8, b"heix") || ab(8, b"mif1") {
            "image/heic"
        } else {
            "video/mp4"
        };
    }
    if ab(0, &[0x1A, 0x45, 0xDF, 0xA3]) {
        return "video/webm";
    }
    if ab(0, b"PK\x03\x04") {
        return match endung(name).as_str() {
            "docx" | "docm" | "dotx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            "odt" | "ott" => "application/vnd.oasis.opendocument.text",
            "ods" => "application/vnd.oasis.opendocument.spreadsheet",
            "odp" => "application/vnd.oasis.opendocument.presentation",
            "epub" => "application/epub+zip",
            _ => "application/zip",
        };
    }
    if ab(0, &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        return match endung(name).as_str() {
            "doc" => "application/msword",
            "xls" => "application/vnd.ms-excel",
            "ppt" => "application/vnd.ms-powerpoint",
            _ => UNBEKANNT,
        };
    }
    if ab(0, b"{\\rtf") {
        return "application/rtf";
    }
    if ist_text(k) {
        return match endung(name).as_str() {
            "md" | "markdown" => "text/markdown",
            "csv" => "text/csv",
            _ => "text/plain",
        };
    }
    UNBEKANNT
}

pub fn ist_bild(typ: &str) -> bool {
    BILDTYPEN.contains(&typ)
}

/// Eingebettet anzeigen (nur Bilder); alles andere nur als Download. PDF auch: Der Betrachter
/// des Browsers liefe sonst im Ursprung des Backends, und ein PDF kann Skript und Formulare
/// enthalten.
pub fn eingebettet(typ: &str) -> bool {
    ist_bild(typ)
}

/// Der `Content-Type` beim Ausliefern. Textdateien immer als `text/plain`, damit kein Browser
/// darin HTML ausführt.
pub fn auslieferungstyp(typ: &str) -> &str {
    if typ.starts_with("text/") { "text/plain; charset=utf-8" } else { typ }
}

/// Die Dateiart der Bibliothek (Symbol und Filter der Oberfläche).
pub fn art(typ: &str) -> &'static str {
    match typ {
        "application/pdf" => "pdf",
        "text/csv" | "application/vnd.ms-excel" | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" | "application/vnd.oasis.opendocument.spreadsheet" => "xls",
        t if t.starts_with("image/") => "bild",
        t if t.starts_with("audio/") => "audio",
        t if t.starts_with("video/") => "video",
        t if t.starts_with("text/") || t.starts_with("application/vnd.") || t == "application/msword" || t == "application/rtf" || t == "application/epub+zip" => "doc",
        _ => "datei",
    }
}

/// Die Gruppen des Medientypfilters der Bibliothek (ab 0.1.7), in der Reihenfolge der Auswahl.
/// Jede Datei gehört zu genau einer; „alle“ heißt ohne Filter.
pub const TYPGRUPPEN: &[&str] = &["bild", "pdf", "audio", "video", "dokument", "sonstige"];

/// Die Gruppe des Medientypfilters nach dem erkannten Typ: Bilder, PDF, Audio, Video, weitere
/// Dokumente (Text, Markdown, CSV, Office und OpenDocument, EPUB) und Sonstiges (ZIP und nicht
/// Erkanntes). Muss zur Spalte `medien.typgruppe` der Datenbank passen (Migration 0001).
pub fn typgruppe(typ: &str) -> &'static str {
    match art(typ) {
        "bild" => "bild",
        "pdf" => "pdf",
        "audio" => "audio",
        "video" => "video",
        "doc" | "xls" => "dokument",
        _ => "sonstige",
    }
}

/// Ein Dateiname zum Anzeigen: ohne Pfad, in NFC, ohne Steuer-, Format- und Bidi-Zeichen
/// (sonst zeigte „rechnung<U+202E>fdp.exe“ eine andere Endung, als die Datei hat), gekürzt. Er
/// berührt nie das Dateisystem (gespeichert wird unter dem Hash), muss aber in Köpfen und
/// Listen harmlos sein.
pub fn dateiname(roh: &str) -> String {
    let letzter = roh.rsplit(['/', '\\']).next().unwrap_or("");
    let s = crate::inhalte::eingabe::name_bereinigen(letzter);
    let mut aus: String = s.chars().take(MAX_NAME).collect();
    aus = aus.trim().to_string();
    if aus.is_empty() { "Datei".into() } else { aus }
}

/// `Content-Disposition` mit ASCII-Ersatz und UTF-8-Namen (RFC 6266/5987).
pub fn content_disposition(eingebettet: bool, name: &str) -> String {
    let ascii: String = name.chars().map(|c| if c.is_ascii() && !c.is_ascii_control() && c != '"' && c != '\\' { c } else { '_' }).collect();
    let mut kodiert = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            kodiert.push(b as char);
        } else {
            kodiert.push_str(&format!("%{b:02X}"));
        }
    }
    let art = if eingebettet { "inline" } else { "attachment" };
    format!("{art}; filename=\"{ascii}\"; filename*=UTF-8''{kodiert}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erkennt_am_inhalt_nicht_an_der_endung() {
        assert_eq!(typ_erkennen(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR", "foto.jpg"), "image/png");
        assert_eq!(typ_erkennen(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10], "x"), "image/jpeg");
        assert_eq!(typ_erkennen(b"GIF89a\x01\0", "a.gif"), "image/gif");
        assert_eq!(typ_erkennen(b"RIFF\x24\0\0\0WEBPVP8 ", "a"), "image/webp");
        assert_eq!(typ_erkennen(b"%PDF-1.7\n", "bericht.docx"), "application/pdf");
        assert_eq!((typ_erkennen(b"{\\rtf1 Text}", "brief.doc"), art("application/rtf")), ("application/rtf", "doc"));
        assert_eq!(typ_erkennen(b"\0\0\0\x20ftypM4A \0\0", "i.m4a"), "audio/mp4");
        assert_eq!(typ_erkennen(b"\0\0\0\x20ftypisom\0\0", "v.mp4"), "video/mp4");
        assert_eq!(typ_erkennen(b"ID3\x04\0", "a.mp3"), "audio/mpeg");
        // Ausführbare Dateien bleiben unbekannt, egal wie sie heißen.
        assert_eq!(typ_erkennen(b"MZ\x90\0\x03\0\0\0\x04\0\0\0\xff\xff", "bild.png"), UNBEKANNT);
        assert_eq!(typ_erkennen(b"\x7fELF\x02\x01\x01\0", "bild.jpg"), UNBEKANNT);
        // HTML und SVG sind Text, nie HTML oder SVG.
        assert_eq!(typ_erkennen(b"<!doctype html><script>alert(1)</script>", "bild.png"), "text/plain");
        assert_eq!(typ_erkennen(b"<svg xmlns='http://www.w3.org/2000/svg'><script/></svg>", "logo.svg"), "text/plain");
        assert_eq!(typ_erkennen("# Überschrift\n\nText".as_bytes(), "notiz.md"), "text/markdown");
        assert_eq!(typ_erkennen(b"a;b\n1;2\n", "werte.csv"), "text/csv");
        assert_eq!(typ_erkennen(b"PK\x03\x04\x14\0", "bericht.docx"), "application/vnd.openxmlformats-officedocument.wordprocessingml.document");
        assert_eq!(typ_erkennen(b"PK\x03\x04\x14\0", "archiv.zip"), "application/zip");
        // Am Ende abgeschnittenes UTF-8 ist noch Text.
        let mut ue = "Grüße ".repeat(10).into_bytes();
        ue.push(0xC3);
        assert_eq!(typ_erkennen(&ue, "a.txt"), "text/plain");
        assert_eq!(typ_erkennen(&[0xC3, 0x28, b'a', b'b', b'c', b'd', b'e'], "a.txt"), UNBEKANNT);
    }

    #[test]
    fn arten_und_auslieferung() {
        assert_eq!(art("image/png"), "bild");
        assert_eq!(art("text/csv"), "xls");
        assert_eq!(art("text/markdown"), "doc");
        assert_eq!(art(UNBEKANNT), "datei");
        assert!(eingebettet("image/webp") && !eingebettet("application/pdf"), "PDF nur als Download");
        assert!(!eingebettet("text/plain") && !eingebettet(UNBEKANNT) && !eingebettet("image/heic"));
        assert_eq!(auslieferungstyp("text/markdown"), "text/plain; charset=utf-8");
    }

    #[test]
    fn typgruppen_des_filters() {
        assert_eq!(typgruppe("image/heic"), "bild", "auch Bilder, die der Browser nicht zeigt");
        assert_eq!(typgruppe("application/pdf"), "pdf");
        assert_eq!(typgruppe("audio/mp4"), "audio");
        assert_eq!(typgruppe("video/quicktime"), "video");
        for t in ["text/plain", "text/csv", "application/msword", "application/vnd.ms-excel", "application/epub+zip", "application/vnd.oasis.opendocument.text"] {
            assert_eq!(typgruppe(t), "dokument", "{t}");
        }
        assert_eq!(typgruppe("application/zip"), "sonstige");
        assert_eq!(typgruppe(UNBEKANNT), "sonstige");
        // Jede Gruppe steht in der Auswahl.
        for t in ["image/png", "application/pdf", "audio/ogg", "video/webm", "text/markdown", UNBEKANNT] {
            assert!(TYPGRUPPEN.contains(&typgruppe(t)));
        }
    }

    #[test]
    fn dateinamen_und_koepfe() {
        assert_eq!(dateiname("C:\\Daten\\Bericht.pdf"), "Bericht.pdf");
        assert_eq!(dateiname("../../etc/passwd"), "passwd");
        assert_eq!(dateiname("  \n "), "Datei");
        assert_eq!(dateiname(&"ä".repeat(300)).chars().count(), MAX_NAME);
        assert_eq!(dateiname("rechnung\u{202E}fdp.exe"), "rechnungfdp.exe");
        assert_eq!(dateiname("Cafe\u{301}.txt"), "Café.txt");
        assert_eq!(dateiname("\u{200B}"), "Datei");
        assert!(!eingebettet("application/pdf") && eingebettet("image/png"));
        assert_eq!(content_disposition(false, "Grüße \"x\".txt"), "attachment; filename=\"Gr__e _x_.txt\"; filename*=UTF-8''Gr%C3%BC%C3%9Fe%20%22x%22.txt");
        assert!(content_disposition(true, "a.png").starts_with("inline;"));
    }
}
