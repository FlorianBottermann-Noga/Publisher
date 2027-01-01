//! Dokumente lesen: dasselbe Dokument in allen vier Formaten, und beschädigte Dateien.
//!
//! Die Testdokumente (`tests/dokumente/Lernheft.*`) hat LibreOffice aus `Lernheft.fodt` erzeugt:
//! `soffice --headless --convert-to doc Lernheft.fodt`, ebenso `docx`, `odt` und `rtf`. Aus der
//! `.odt` sind nur das Vorschaubild und leere Ordner entfernt.

use publisher::dokumente::{lesen, Gelesen};
use serde_json::{json, Value};

const FORMATE: [(&str, &[u8]); 4] = [
    ("docx", include_bytes!("dokumente/Lernheft.docx")),
    ("doc", include_bytes!("dokumente/Lernheft.doc")),
    ("odt", include_bytes!("dokumente/Lernheft.odt")),
    ("rtf", include_bytes!("dokumente/Lernheft.rtf")),
];

/// Art, Text und Daten jedes Blocks.
fn bloecke(g: &Gelesen) -> Vec<Value> { g.bloecke.iter().map(|b| json!([b.art, b.text, b.daten])).collect() }

/// Überschriften, Zeichenformate, Link, Noten, Listen, Tabelle mit verbundenen Zellen, Zitat, Bilder
/// mit Unterschrift und Seitenumbruch kommen aus jedem Format gleich an.
#[test]
fn alle_formate_lesen_dasselbe() {
    let soll = json!([
        ["ueberschrift", "Erste Übungen", { "ebene": 1 }],
        ["absatz", "Atmen ist wichtig, ruhig, tief und hastig nie: „Größe“ – 25 m für 3 € 🏊.", { "formate": { "t": [
            { "art": "fett", "von": 10, "bis": 17 }, { "art": "kursiv", "von": 19, "bis": 24 }, { "art": "unterstrichen", "von": 26, "bis": 30 }, { "art": "durchgestrichen", "von": 35, "bis": 41 },
        ] } }],
        ["absatz", "Mehr im Kursplan lesen. Und hier.", { "formate": { "t": [
            { "art": "link", "von": 8, "bis": 16, "wert": "https://kurs.example.org/tipps?a=1&b=2" },
            { "art": "fussnote", "von": 23, "bis": 23, "wert": "Stand: Frühjahr." },
            { "art": "fussnote", "von": 33, "bis": 33, "wert": "Am Ende erklärt." },
        ] } }],
        ["absatz", "In der Mitte", { "ausrichtung": "zentriert" }],
        ["absatz", "Ganz fett", { "formate": { "t": [{ "art": "fett", "von": 0, "bis": 9 }] } }],
        ["absatz", "Zeile eins\nZeile zwei", null],
        ["liste", "Brille", null],
        ["liste", "Badekappe", null],
        ["liste", "aus Silikon", null],
        ["absatz", "Dann:", null],
        ["liste", "Eintauchen", { "nummeriert": true }],
        ["liste", "Gleiten", { "nummeriert": true }],
        ["ueberschrift", "Der Plan", { "ebene": 2 }],
        ["tabelle", "Tag und Bahn\t\tMeter\nMontag\tBahn 3\t200\nFreitag\t\t400", { "formate": { "c1_1": [{ "art": "fett", "von": 5, "bis": 6 }] } }],
        ["zitat", "Wasser trägt, wenn man es lässt.", null],
        ["abbildung", "Das Becken", { "_bild": 0, "alt": "Das Becken am Morgen" }],
        ["umbruch", "", null],
        ["absatz", "Neue Seite beginnt.", null],
        ["absatz", "Der Ball schwimmt.", null],
        ["abbildung", "", { "_bild": 1, "alt": "Ein roter Ball" }],
        ["absatz", "Ende.", null],
    ]);
    for (format, roh) in FORMATE {
        let g = lesen(roh).unwrap_or_else(|f| panic!("{format}: {f}"));
        assert_eq!(g.titel.as_deref(), Some("Lernheft Schwimmen"), "{format}");
        let mut soll = soll.clone();
        // Die Beschreibung der Bilder schreibt LibreOffice nicht in eine .doc.
        if format == "doc" { for b in soll.as_array_mut().unwrap() { if let Some(d) = b[2].as_object_mut() { d.remove("alt"); } } }
        for (ist, soll) in bloecke(&g).iter().zip(soll.as_array().unwrap()) { assert_eq!(ist, soll, "{format}"); }
        assert_eq!(g.bloecke.len(), soll.as_array().unwrap().len(), "{format}");
        let bilder: Vec<_> = g.bilder.iter().map(|(_, b)| (b.starts_with(b"\x89PNG"), b.len())).collect();
        assert_eq!(bilder, [(true, 736), (true, 693)], "{format}: die Bilder unverändert");
        // Die Kopfzeile trägt eigenen Text und kommt nicht mit.
        assert_eq!(g.hinweise, [json!({ "code": "kopf_fuss" })], "{format}");
    }
}

/// Beschädigte Dateien: Jede liefert ein Ergebnis oder einen Fehler, keine hält Publisher auf.
/// Ein fester Startwert macht jeden Lauf gleich.
#[test]
fn beschaedigte_dateien() {
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    let mut zufall = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as usize };
    for (format, roh) in FORMATE {
        for lauf in 0..400 {
            let mut b = roh.to_vec();
            for _ in 0..1 + zufall() % 10 {
                let i = zufall() % b.len();
                let bis = (i + 1 + zufall() % 4).min(b.len());
                match zufall() % 3 { 0 => b[i..bis].fill(0xFF), 1 => b[i..bis].fill(0), _ => b[i] = zufall() as u8 }
            }
            let beginn = std::time::Instant::now();
            let _ = lesen(&b);
            assert!(beginn.elapsed().as_secs() < 5, "{format}, Lauf {lauf}: {:?}", beginn.elapsed());
        }
    }
}
