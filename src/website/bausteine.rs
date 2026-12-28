//! Ein Bausteinformat für alles (docs/VEREINFACHUNG.md › Etappe 2a): das der Texte, `{id, art,
//! text, daten}` mit Formaten und Fußnoten (`inhalte::texte::Block`). Seiten bis Etappe 2c hatten
//! eigene Bausteine (`stand::Baustein`, `{id, art, daten}`); [`aus_seite`] übersetzt sie für
//! ältere Stände (`stand::lesen`) und für den Umzug der Seiten in die Texte (`umzug`):
//!
//! | Seite | Format der Texte |
//! |---|---|
//! | Titel eines Bausteins | eine Überschrift davor (`<id>-titel`, Ebene 2) |
//! | `text` | Überschrift und Absatz |
//! | `bild_text`, `abbildung` | dieselbe Art, der Text im Block; `text_bild` ist `bild_text` mit `bildseite: "rechts"` |
//! | `tabelle`, `schritte` | Text mit Tabulatoren und Zeilen |
//! | `zitat`, `infokasten`, `spalten`, `umbruch`, `galerie`, `einbettung` | dieselbe Art |
//! | `kartenraster` | `karten` |
//! | `links` | je Link ein Listenpunkt mit dem Link (eine Mail-Adresse als Text), der Text als Absatz |
//! | `kontakt` | Absätze mit `daten.kontakt`; die Adresse steht als Text da (der Baustein entfällt, VEREINFACHUNG.md 4.3) |
//! | `aufmacher`, `aufruf`, `textliste`, `kontaktformular` | dieselbe Art; Titel, Knopf und Bild bleiben in `daten` |

use super::stand::Baustein;
use crate::inhalte::bloecke as bl;
use serde_json::{json, Map, Value};

/// Arten, die einen Abschnitt der Seite für sich haben: Gestaltung und alles, was breiter ist als
/// die Lesespalte. Alles andere (Absätze, Überschriften, Listen, Tabellen, Schritte, Hinweise)
/// fließt in einer Lesespalte zusammen.
pub const EIGENER_ABSCHNITT: [&str; 20] = [
    "aufmacher", "aufruf", "textliste", "kontaktformular", "karten", "galerie", "bild_text", "abbildung", "spalten", "zitat", "einbettung",
    "umbruch", "trennlinie", "kennzahlen", "zeitleiste", "fragen", "abschnitt",
    // Website-Baukasten
    "stimmen", "personen", "angebote",
];

fn block(id: &str, art: &str, text: &str, daten: Value) -> Value {
    let mut b = json!({ "id": id, "art": art, "text": text });
    if daten.as_object().is_some_and(|d| !d.is_empty()) { b["daten"] = daten; }
    b
}

fn feld<'a>(d: &'a Value, k: &str) -> &'a str { d.get(k).and_then(Value::as_str).map(str::trim).unwrap_or("") }

/// `daten` ohne die genannten Schlüssel.
fn ohne(d: &Value, weg: &[&str]) -> Value {
    let mut m: Map<String, Value> = d.as_object().cloned().unwrap_or_default();
    for k in weg { m.remove(*k); }
    Value::Object(m)
}

/// Eine Zelle oder ein Schritt: Tabulator und Zeilenende trennen im Format der Texte Zellen und Zeilen.
fn einzeilig(s: &str) -> String { s.replace(['\t', '\r', '\n'], " ").trim().to_string() }

/// Ein eigener Pfad führt wie bisher zur Adresse mit `/` am Ende (`/blog` zu `/blog/`), außer zu
/// Dateien (ein Punkt im letzten Teil, etwa `/feed.xml`).
fn mit_schraegstrich(adresse: String) -> String {
    if adresse.starts_with('/') { super::darstellung::mit_schraegstrich(adresse) } else { adresse }
}

/// Seitenbausteine im Format der Texte. `email`: das Wort „E-Mail“ in der Sprache der Website
/// (für den Baustein „Kontakt“).
pub fn aus_seite(bloecke: &[Baustein], email: &str) -> Value {
    let mut aus: Vec<Value> = Vec::new();
    for b in bloecke {
        let (d, id) = (&b.daten, b.id.as_str());
        let titel = |aus: &mut Vec<Value>| {
            let t = feld(d, "titel");
            if !t.is_empty() { aus.push(block(&format!("{id}-titel"), "ueberschrift", t, json!({ "ebene": 2 }))); }
        };
        let text = feld(d, "text");
        match b.art.as_str() {
            "aufmacher" | "aufruf" => {
                // Ein Ziel, das Texte nicht annehmen, zeigte schon die Seite nie; es entfällt.
                let mut daten = ohne(d, &["text"]);
                if daten.get("link").and_then(Value::as_str).is_some_and(|l| bl::knopfziel(l).is_none()) { daten["link"] = json!(""); }
                aus.push(block(id, &b.art, text, daten));
            }
            "kontaktformular" => aus.push(block(id, &b.art, text, ohne(d, &["text"]))),
            "textliste" => aus.push(block(id, "textliste", "", d.clone())),
            "text" => {
                titel(&mut aus);
                if !text.is_empty() { aus.push(block(id, "absatz", text, json!({}))); }
            }
            "bild_text" | "text_bild" => {
                titel(&mut aus);
                let mut daten = ohne(d, &["text", "titel"]);
                if b.art == "text_bild" { daten["bildseite"] = json!("rechts"); }
                aus.push(block(id, "bild_text", text, daten));
            }
            "abbildung" => aus.push(block(id, "abbildung", text, ohne(d, &["text"]))),
            "tabelle" => {
                titel(&mut aus);
                let zeilen: Vec<String> = d.get("zeilen").and_then(Value::as_array).into_iter().flatten()
                    .map(|z| z.as_array().into_iter().flatten().map(|c| einzeilig(c.as_str().unwrap_or(""))).collect::<Vec<_>>().join("\t"))
                    .collect();
                aus.push(block(id, "tabelle", &zeilen.join("\n"), json!({})));
            }
            "schritte" => {
                titel(&mut aus);
                let s: Vec<String> = d.get("schritte").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(einzeilig).filter(|x| !x.is_empty()).collect();
                aus.push(block(id, "schritte", &s.join("\n"), json!({})));
            }
            "infokasten" => aus.push(block(id, "infokasten", text, json!({}))),
            "spalten" => aus.push(block(id, "spalten", feld(d, "links"), json!({ "rechts": feld(d, "rechts") }))),
            "zitat" => aus.push(block(id, "zitat", text, json!({ "von": feld(d, "von") }))),
            "umbruch" => aus.push(block(id, "umbruch", "", json!({}))),
            "kartenraster" => {
                titel(&mut aus);
                let eintraege: Vec<Value> = d.get("karten").and_then(Value::as_array).into_iter().flatten()
                    .map(|k| (feld(k, "titel"), feld(k, "text")))
                    .filter(|(t, x)| !t.is_empty() || !x.is_empty())
                    .map(|(t, x)| json!({ "titel": t, "text": x }))
                    .collect();
                aus.push(block(id, "karten", "", json!({ "eintraege": eintraege })));
            }
            "galerie" => {
                titel(&mut aus);
                aus.push(block(id, "galerie", "", ohne(d, &["titel"])));
            }
            "einbettung" => aus.push(block(id, "einbettung", "", d.clone())),
            "links" => {
                titel(&mut aus);
                for (i, l) in d.get("links").and_then(Value::as_array).into_iter().flatten().enumerate() {
                    let (beschriftung, roh) = (feld(l, "beschriftung"), feld(l, "adresse"));
                    if beschriftung.is_empty() { continue; }
                    // Links im Text kennen kein `mailto:`; die Adresse steht dann lesbar dabei.
                    if let Some(mail) = roh.strip_prefix("mailto:").filter(|m| m.contains('@') && !m.chars().any(char::is_whitespace)) {
                        aus.push(block(&format!("{id}-{i}"), "liste", &format!("{beschriftung}: {mail}"), json!({})));
                        continue;
                    }
                    let Some(adresse) = bl::link_pruefen(roh).filter(|a| !a.is_empty()).map(mit_schraegstrich) else { continue };
                    let bis = beschriftung.encode_utf16().count();
                    aus.push(block(&format!("{id}-{i}"), "liste", beschriftung, json!({ "formate": { "t": [{ "von": 0, "bis": bis, "art": "link", "wert": adresse }] } })));
                }
                if !text.is_empty() { aus.push(block(&format!("{id}-text"), "absatz", text, json!({}))); }
            }
            // `kontakt` merkt sich, woher der Absatz kommt: Ein Aufruf ohne Link führt zur ersten
            // Seite mit Kontakt (`darstellung::knopf_ziel`).
            "kontakt" => {
                titel(&mut aus);
                if !text.is_empty() { aus.push(block(id, "absatz", text, json!({ "kontakt": true }))); }
                let mail = feld(d, "email");
                if !mail.is_empty() { aus.push(block(&format!("{id}-email"), "absatz", &format!("{email} {mail}"), json!({ "kontakt": true }))); }
            }
            _ => {}
        }
    }
    Value::Array(aus)
}
