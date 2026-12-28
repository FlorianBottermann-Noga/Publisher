//! Eingaben bereinigen: Namen und Texte, bevor sie gespeichert werden.
//!
//! Namen (Dateien, Ordner, Kategorien) erscheinen in Listen, Köpfen,
//! Adressen und auf der Website. Unsichtbare und richtungsändernde Zeichen könnten dort etwas
//! anderes zeigen, als gespeichert ist („rechnung<U+202E>fdp.exe“ liest sich als „rechnungexe.pdf“),
//! und dieselbe Schreibweise in zwei Unicode-Formen (NFC „Café“, NFD „Café“) wäre zweimal da.
//! Deshalb:
//!
//! - [`name_bereinigen`]: NFC, ohne Steuer-, Format- und Bidi-Zeichen (Kategorie Cf, dazu
//!   Füllzeichen, die wie Leerraum aussehen), Leerraum zu einem Leerzeichen zusammengezogen.
//!   Verbinder (ZWJ, ZWNJ) bleiben nur zwischen zwei sichtbaren Zeichen (Emoji, Schriften, die
//!   sie brauchen).
//! - [`vergleichsschluessel`]: die Form, in der zwei Namen als gleich gelten (NFKC, klein,
//!   „ß“ wie „ss“). Eindeutigkeit von Ordnern und Kategorien prüft man
//!   damit, nicht mit dem gespeicherten Namen.
//! - [`text_bereinigen`]: für längere Texte (Titel, Beschreibungen, Absätze) nur, was XML 1.0
//!   nicht erlaubt und was nicht in Text gehört: Steuerzeichen außer Zeilenumbruch und
//!   Tabulator, U+FFFE und U+FFFF. Inhalt und Schreibweise bleiben sonst, wie sie sind.

use unicode_normalization::UnicodeNormalization;

/// Zeichen der Unicode-Kategorie Cf (Format) und solche, die wie Leerraum aussehen, ohne
/// welcher zu sein. Stand Unicode 15.
fn unsichtbar(c: char) -> bool {
    matches!(c as u32,
        0x00AD | 0x034F | 0x061C | 0x115F | 0x1160 | 0x17B4 | 0x17B5 | 0x180B..=0x180F | 0x3164 | 0xFFA0
        | 0x0600..=0x0605 | 0x06DD | 0x070F | 0x0890..=0x0891 | 0x08E2
        | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F
        | 0xFE00..=0xFE0F | 0xFEFF | 0xFFF9..=0xFFFB
        | 0x110BD | 0x110CD | 0x13430..=0x1343F | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A
        | 0xE0001 | 0xE0020..=0xE007F | 0xE0100..=0xE01EF)
}

/// Keine Zeichen in XML 1.0 und keine, die je ein Zeichen sein sollen.
fn nichtzeichen(c: char) -> bool {
    let n = c as u32;
    matches!(n, 0xFDD0..=0xFDEF) || n & 0xFFFE == 0xFFFE
}

/// Ein Name in seiner gespeicherten Form (siehe Moduldoku).
pub fn name_bereinigen(roh: &str) -> String {
    let zeichen: Vec<char> = roh.nfc().filter(|c| !c.is_control() && !nichtzeichen(*c)).collect();
    let mut aus = String::with_capacity(roh.len());
    let sichtbar = |x: Option<&char>| x.is_some_and(|x| !x.is_whitespace() && !unsichtbar(*x));
    for (i, c) in zeichen.iter().enumerate() {
        if unsichtbar(*c) {
            let vorher = if i > 0 { zeichen.get(i - 1) } else { None };
            // Verbinder bleiben zwischen zwei sichtbaren Zeichen, Varianten (Emoji-Darstellung)
            // hinter einem sichtbaren.
            let bleibt = match *c as u32 {
                0x200C | 0x200D => sichtbar(vorher) && sichtbar(zeichen.get(i + 1)),
                0xFE00..=0xFE0F | 0xE0100..=0xE01EF => sichtbar(vorher),
                _ => false,
            };
            if !bleibt { continue; }
        }
        aus.push(*c);
    }
    aus.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Die Vergleichsform eines Namens: Zwei Namen mit derselben Form gelten als gleich.
/// Kyrillische und griechische Buchstaben, die wie lateinische aussehen, als ihr lateinisches
/// Gegenstück (nach Groß- und Kleinschreibung getrennt, vor dem Kleinschreiben). So gilt
/// „Аlex“ mit kyrillischem А als derselbe Name wie „Alex“ (Täuschung, Unicode TR 39 im Kleinen).
fn wie_latein(c: char) -> char {
    match c {
        // Kyrillisch, groß
        'А' => 'A', 'В' => 'B', 'Е' | 'Ё' => 'E', 'К' => 'K', 'М' => 'M', 'Н' => 'H', 'О' => 'O', 'Р' => 'P',
        'С' => 'C', 'Т' => 'T', 'У' => 'Y', 'Х' => 'X', 'І' | 'Ї' => 'I', 'Ј' => 'J', 'Ѕ' => 'S', 'Ԛ' => 'Q', 'Ԝ' => 'W',
        // Kyrillisch, klein
        'а' => 'a', 'е' | 'ё' => 'e', 'о' => 'o', 'р' => 'p', 'с' => 'c', 'у' => 'y', 'х' => 'x', 'і' | 'ї' => 'i',
        'ј' => 'j', 'ѕ' => 's', 'һ' => 'h', 'ԁ' => 'd', 'ӏ' => 'l', 'ԛ' => 'q', 'ԝ' => 'w',
        // Griechisch, groß
        'Α' => 'A', 'Β' => 'B', 'Ε' => 'E', 'Ζ' => 'Z', 'Η' => 'H', 'Ι' => 'I', 'Κ' => 'K', 'Μ' => 'M', 'Ν' => 'N',
        'Ο' => 'O', 'Ρ' => 'P', 'Τ' => 'T', 'Υ' => 'Y', 'Χ' => 'X',
        // Griechisch, klein
        'α' => 'a', 'ε' => 'e', 'ι' => 'i', 'κ' => 'k', 'ν' => 'v', 'ο' => 'o', 'ρ' => 'p', 'τ' => 't', 'υ' => 'u', 'χ' => 'x',
        // Lateinische Sonderformen
        'ı' => 'i', 'ȷ' => 'j',
        c => c,
    }
}

pub fn vergleichsschluessel(name: &str) -> String {
    let n: String = name_bereinigen(name).nfkc().map(wie_latein).collect();
    let klein: String = n.to_lowercase().chars().map(|c| match c { 'ς' => 'σ', c => c }).collect::<String>().replace('ß', "ss");
    klein.nfkc().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Ein Text ohne die Zeichen, die XML 1.0 verbietet, und ohne Steuerzeichen außer
/// Zeilenumbruch und Tabulator.
pub fn text_bereinigen(roh: &str) -> String {
    roh.chars().filter(|c| !(nichtzeichen(*c) || (c.is_control() && !matches!(*c, '\n' | '\r' | '\t')))).collect()
}

/// Bereinigt alle Zeichenketten in Blockdaten (rekursiv).
pub fn json_bereinigen(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::String(s) => {
            if s.chars().any(|c| nichtzeichen(c) || (c.is_control() && !matches!(c, '\n' | '\r' | '\t'))) { *s = text_bereinigen(s); }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(json_bereinigen),
        serde_json::Value::Object(o) => o.values_mut().for_each(json_bereinigen),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn verwechselbare_schriftzeichen_gelten_als_gleich() {
        let alex = vergleichsschluessel("Alex Beispiel");
        assert_eq!(vergleichsschluessel("\u{0410}lex Beispiel"), alex, "kyrillisches А");
        assert_eq!(vergleichsschluessel("Al\u{0435}x B\u{0435}isp\u{0456}\u{0435}l"), alex, "kyrillische е und і");
        assert_eq!(vergleichsschluessel("\u{0391}lex Beispiel"), alex, "griechisches Α");
        assert_eq!(vergleichsschluessel("\u{041A}im"), vergleichsschluessel("Kim"));
        assert_ne!(vergleichsschluessel("Алексей"), vergleichsschluessel("Alex"));
    }

    #[test]
    fn bidi_und_unsichtbares_fallen_weg() {
        assert_eq!(name_bereinigen("rechnung\u{202E}fdp.exe"), "rechnungfdp.exe");
        assert_eq!(name_bereinigen("\u{200B}"), "");
        assert_eq!(name_bereinigen("  Alex\u{2066}\u{00A0}\u{3000}Beispiel\u{2069} "), "Alex Beispiel");
        assert_eq!(name_bereinigen("A\u{0007}B\u{FEFF}C\u{FFFF}"), "ABC");
        // Verbinder zwischen sichtbaren Zeichen bleiben (Familien-Emoji, Persisch).
        assert_eq!(name_bereinigen("👩\u{200D}👧"), "👩\u{200D}👧");
        assert_eq!(name_bereinigen("\u{200D}Alex"), "Alex");
    }

    #[test]
    fn nfc_und_vergleichsform() {
        let nfd = "Cafe\u{0301}";
        assert_eq!(name_bereinigen(nfd), "Café");
        assert_eq!(vergleichsschluessel(nfd), vergleichsschluessel("CAFÉ"));
        assert_eq!(vergleichsschluessel("Straße"), vergleichsschluessel("STRASSE"));
        assert_eq!(vergleichsschluessel("Ａｌｅｘ  Beispiel"), vergleichsschluessel("alex beispiel"));
        assert_eq!(vergleichsschluessel("Alex\u{200B} Beispiel"), vergleichsschluessel("Alex Beispiel"));
        assert_ne!(vergleichsschluessel("Alex"), vergleichsschluessel("Alexa"));
    }

    #[test]
    fn texte_ohne_xml_ungueltige_zeichen() {
        assert_eq!(text_bereinigen("Hitze\u{FFFE} und \u{FFFF}Nacht\u{0001}\nzweite\tZeile"), "Hitze und Nacht\nzweite\tZeile");
        let mut v = json!({ "a": ["x\u{FFFF}"], "b": { "c": "\u{0008}y" }, "d": 3 });
        json_bereinigen(&mut v);
        assert_eq!(v, json!({ "a": ["x"], "b": { "c": "y" }, "d": 3 }));
    }
}
