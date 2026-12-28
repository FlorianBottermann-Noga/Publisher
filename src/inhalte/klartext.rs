//! Klartext eines Texts: je Block der lesbare Text in Lesereihenfolge, ohne Auszeichnung.
//!
//! Die Reihenfolge der Felder ist die der Website ([`inline::lesefelder`]):
//! Zitat vor Quelle, linke vor rechter Spalte, Zeilen und Zellen einer Tabelle, Bildunterschrift
//! vor Bildtexten (Galerie als Folge), Einträge von Karten, Kennzahlen, Fragen und Zeitleiste der
//! Reihe nach. Dazu kommen die Texte, die diese Blöcke ohne Zeichenformate zeigen: der Titel einer
//! Einbettung, bei den Blöcken der Seiten (ab Etappe 2c) der Titel vor dem Text und die
//! Beschriftung des Knopfs danach, bei Stimmen, Personen und Angeboten die Einträge
//! ([`baukasten_zeilen`]). Alternativtexte, Adressen und Einstellungen gehören
//! nicht dazu. Der Text einer Fußnote ist ein eigener Eintrag (`art: "fussnote"`) hinter seinem
//! Block, mit dessen Kennung. Blöcke ohne Text entfallen.

use super::inline;
use super::texte::Block;
use serde::Serialize;
use serde_json::{Map, Value};

/// Art eines Eintrags mit dem Text einer Fußnote.
pub const FUSSNOTE: &str = "fussnote";

/// Ein Eintrag des Klartexts: der Text eines Blocks oder einer seiner Fußnoten.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Klartext {
    /// Kennung des Blocks (bei einer Fußnote die des Blocks, in dem sie steht).
    pub id: String,
    /// Blockart, bei einer Fußnote [`FUSSNOTE`].
    pub art: String,
    pub text: String,
}

/// Ein Feldtext, wie er im Klartext steht: Zeilenenden als LF, ohne Leerraum am Rand.
fn sauber(t: &str) -> String {
    t.replace("\r\n", "\n").trim().to_string()
}

/// Der Titel eines Bausteins mit Titel (Aufmacher, Aufruf, Abschnitt, Textliste, Kontaktformular,
/// Stimmen, Personen, Angebote): vor dem Text.
fn titel(art: &str, daten: &Map<String, Value>) -> Option<String> {
    if !matches!(art, "aufmacher" | "aufruf" | "abschnitt" | "textliste" | "kontaktformular" | "stimmen" | "personen" | "angebote") { return None; }
    daten.get("titel").and_then(Value::as_str).map(sauber)
}

/// Die Texte eines Blocks, die keine Formate tragen und deshalb nicht in `lesefelder` stehen.
fn weitere_texte(art: &str, daten: &Map<String, Value>) -> Vec<String> {
    match art {
        "aufmacher" | "aufruf" => daten.get("cta").and_then(Value::as_str).map(sauber).into_iter().collect(),
        "einbettung" => daten.get("titel").and_then(Value::as_str).map(sauber).into_iter().collect(),
        "stimmen" | "personen" | "angebote" => baukasten_zeilen(art, &Value::Object(daten.clone())).into_iter().map(|z| z.text).collect(),
        _ => Vec::new(),
    }
}

/// Was eine Zeile aus den Einträgen von Stimmen, Personen und Angeboten ist (für Klartext, Wörter
/// und die Ausgabe als Word-Dokument).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zeilenart {
    /// Name einer Person, Titel eines Angebots: hervorgehoben vor dem Rest.
    Titel,
    Text,
    /// Was eine Stimme sagt.
    Zitat,
    /// Wer es sagt (Name, Rolle).
    Quelle,
    /// Ein Punkt eines Angebots (Aufzählung).
    Punkt,
    /// Der Knopf eines Angebots mit seinem Ziel.
    Knopf,
}

/// Eine Zeile der Einträge, ohne Auszeichnung.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zeile {
    pub art: Zeilenart,
    pub text: String,
    /// Das Ziel eines Knopfs.
    pub link: Option<String>,
}

/// Die Einträge von Stimmen, Personen und Angeboten als Zeilen in Lesereihenfolge (wie die
/// Website sie zeigt; ohne Bilder, Alternativtexte und Ziele außer dem des Knopfs). Leere Felder
/// entfallen; unerwartete Daten ergeben keine Zeilen.
pub fn baukasten_zeilen(art: &str, daten: &Value) -> Vec<Zeile> {
    let mut aus = Vec::new();
    let feld = |e: &Value, k: &str| e.get(k).and_then(Value::as_str).map(sauber).unwrap_or_default();
    let mut zeile = |art: Zeilenart, text: String, link: Option<String>| if !text.is_empty() { aus.push(Zeile { art, text, link }) };
    for e in daten.get("eintraege").and_then(Value::as_array).into_iter().flatten().filter(|e| e.is_object()) {
        match art {
            "stimmen" => {
                let zitat = feld(e, "zitat");
                if zitat.is_empty() { continue; }
                zeile(Zeilenart::Zitat, zitat, None);
                let wer: Vec<String> = [feld(e, "name"), feld(e, "rolle")].into_iter().filter(|x| !x.is_empty()).collect();
                zeile(Zeilenart::Quelle, wer.join(", "), None);
            }
            "personen" => {
                zeile(Zeilenart::Titel, feld(e, "name"), None);
                zeile(Zeilenart::Text, feld(e, "rolle"), None);
                zeile(Zeilenart::Text, feld(e, "text"), None);
            }
            "angebote" => {
                let titel = feld(e, "titel");
                if titel.is_empty() { continue; }
                zeile(Zeilenart::Titel, titel, None);
                zeile(Zeilenart::Text, feld(e, "preis"), None);
                zeile(Zeilenart::Text, feld(e, "text"), None);
                for p in e.get("punkte").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                    zeile(Zeilenart::Punkt, sauber(p), None);
                }
                if let Some(k) = e.get("knopf").filter(|k| k.is_object()) {
                    let link = Some(feld(k, "link")).filter(|l| !l.is_empty());
                    zeile(Zeilenart::Knopf, feld(k, "beschriftung"), link);
                }
            }
            _ => {}
        }
    }
    aus
}

/// Die Fußnotentexte eines Felds in der Reihenfolge, in der die Darstellung sie nummeriert
/// (`inline::vorbereiten`): nach der Endstelle, Bereichsnoten vor Punktnoten an derselben Stelle,
/// sonst in gespeicherter Reihenfolge.
fn fussnoten(daten: &Map<String, Value>, feld: &str) -> Vec<String> {
    let Some(l) = daten.get("formate").and_then(|f| f.get(feld)).and_then(Value::as_array) else { return Vec::new() };
    let mut folge: Vec<(u64, bool, usize)> =
        l.iter().enumerate().filter(|(_, x)| x["art"] == FUSSNOTE).map(|(i, x)| (x["bis"].as_u64().unwrap_or(0), x["von"].as_u64() == x["bis"].as_u64(), i)).collect();
    folge.sort_unstable();
    folge.into_iter().filter_map(|(_, _, i)| l[i]["wert"].as_str()).map(sauber).filter(|t| !t.is_empty()).collect()
}

/// Der Klartext eines Blocks: sein Text (Felder durch Zeilenumbruch getrennt, die Zellen einer
/// Tabellenzeile durch Tabulator) und danach seine Fußnoten, jeweils nur, wenn nicht leer.
fn block(b: &Block) -> Vec<Klartext> {
    let leer = Map::new();
    let daten_wert = b.daten.as_ref().unwrap_or(&Value::Null);
    let daten = daten_wert.as_object().unwrap_or(&leer);
    let felder = inline::lesefelder(&b.art, &b.text, daten_wert);
    let mut zeilen: Vec<String> = titel(&b.art, daten).into_iter().collect();
    let mut noten: Vec<String> = Vec::new();
    // Die Zellen einer Tabellenzeile bleiben in einer Zeile (wie im Blocktext: Tabulator dazwischen).
    let mut tabellenzeile: Option<(String, Vec<String>)> = None;
    for feld in &felder {
        let text = inline::feldtext(&b.text, daten, feld).map(|t| sauber(&t)).unwrap_or_default();
        noten.extend(fussnoten(daten, feld));
        match feld.strip_prefix('c').and_then(|r| r.split_once('_')).filter(|_| b.art == "tabelle") {
            Some((zeile, _)) => match &mut tabellenzeile {
                Some((z, zellen)) if z.as_str() == zeile => zellen.push(text),
                offen => {
                    if let Some((_, zellen)) = offen.take() {
                        zeilen.push(zellen.join("\t"));
                    }
                    *offen = Some((zeile.to_string(), vec![text]));
                }
            },
            None => zeilen.push(text),
        }
    }
    if let Some((_, zellen)) = tabellenzeile {
        zeilen.push(zellen.join("\t"));
    }
    zeilen.extend(weitere_texte(&b.art, daten));
    let text = zeilen.iter().map(|z| z.trim_end()).filter(|z| !z.trim().is_empty()).collect::<Vec<_>>().join("\n");
    let mut aus = Vec::new();
    if !text.is_empty() {
        aus.push(Klartext { id: b.id.clone(), art: b.art.clone(), text });
    }
    aus.extend(noten.into_iter().map(|text| Klartext { id: b.id.clone(), art: FUSSNOTE.to_string(), text }));
    aus
}

/// `inhalte::klartext(bloecke) → [{id, art, text}]`: je Block der lesbare Text in Lesereihenfolge,
/// Fußnotentext als eigener Eintrag hinter dem Block; leere Blöcke entfallen.
pub fn klartext(bloecke: &[Block]) -> Vec<Klartext> {
    bloecke.iter().flat_map(block).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn b(id: &str, art: &str, text: &str, daten: Value) -> Block {
        Block { id: id.into(), art: art.into(), text: text.into(), daten: if daten.is_null() { None } else { Some(daten) } }
    }

    fn texte(bloecke: &[Block]) -> Vec<(String, String, String)> {
        klartext(bloecke).into_iter().map(|k| (k.id, k.art, k.text)).collect()
    }

    fn e(id: &str, art: &str, text: &str) -> (String, String, String) {
        (id.into(), art.into(), text.into())
    }

    /// Jede Blockart mit Text liefert ihren Text in Lesereihenfolge; Blöcke ohne Text entfallen.
    #[test]
    fn alle_blockarten_mit_text() {
        let bloecke = vec![
            b("a1", "absatz", "  Der Hof\r\nam Abend.  ", Value::Null),
            b("u1", "ueberschrift", "Frühjahr", json!({ "ebene": 2 })),
            b("z1", "zitat", "Kaum erträglich.", json!({ "von": "Kim Beispiel" })),
            b("l1", "liste", "Eins\nZwei", Value::Null),
            b("bt", "bild_text", "Text neben dem Bild", json!({ "medien": "00000000-0000-0000-0000-000000000001", "alt": "Nicht im Klartext" })),
            b("tb", "bild_text", "Text vor dem Bild", json!({ "bildseite": "rechts" })),
            b("t1", "tabelle", "Ort\tJahr\nHof\t2031", Value::Null),
            b("s1", "schritte", "Erstens\n\nZweitens", Value::Null),
            b("i1", "infokasten", "Ein Hinweis im Kasten", Value::Null),
            b("sp", "spalten", "Links", json!({ "rechts": "Rechts" })),
            b("s3", "spalten", "Links", json!({ "spalten": 3, "mitte": "Mitte", "rechts": "Rechts" })),
            b("ab", "abbildung", "Der Hof im März", json!({ "medien": "00000000-0000-0000-0000-000000000002", "alt": "Hof" })),
            b("um", "umbruch", "", Value::Null),
            b("ga", "galerie", "", json!({ "spalten": 2, "bilder": [{ "medien": "00000000-0000-0000-0000-000000000003", "alt": "A", "unterschrift": "Erstes Bild" }, { "medien": "00000000-0000-0000-0000-000000000004" }] })),
            b("eb", "einbettung", "", json!({ "adresse": "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ", "titel": "Ein Lied" })),
            b("bf", "galerie", "", json!({ "anordnung": "folge", "bilder": [{ "medien": "00000000-0000-0000-0000-000000000005", "unterschrift": "Bild eins", "blasen": [{ "text": "Hallo" }, { "text": "Du" }] }] })),
            b("ka", "karten", "", json!({ "eintraege": [{ "titel": "Karte", "text": "Inhalt" }] })),
            b("kz", "kennzahlen", "", json!({ "eintraege": [{ "wert": "42", "text": "Antworten" }] })),
            b("fr", "fragen", "", json!({ "eintraege": [{ "frage": "Warum?", "antwort": "Darum." }] })),
            b("zl", "zeitleiste", "", json!({ "eintraege": [{ "zeit": "März 2031", "titel": "Beginn", "text": "Es fängt an." }] })),
            b("zs", "zeitleiste", "", json!({ "form": "schritte", "eintraege": [{ "zeit": "Nicht gezeigt", "titel": "Messen", "text": "Genau." }] })),
            b("an", "abschnitt", "Auf farbigem Grund.", json!({ "titel": "Werkstatt", "hintergrund": "kraeftig" })),
            b("cl", "checkliste", "Erledigt\nOffen", Value::Null),
            b("tr", "trennlinie", "", Value::Null),
            b("am", "aufmacher", "Willkommen.", json!({ "titel": "Hallo", "cta": "Weiter", "link": "/blog" })),
            b("ar", "aufruf", "", json!({ "titel": "Schreib mir", "cta": "Kontakt" })),
            b("tl", "textliste", "", json!({ "titel": "Neue Texte" })),
            b("kf", "kontaktformular", "", json!({})),
            b("st", "stimmen", "Was andere sagen.", json!({ "titel": "Stimmen", "eintraege": [{ "zitat": "Sehr gut.", "name": "Kim Beispiel", "rolle": "Gärtnerin", "medien": "00000000-0000-0000-0000-000000000006", "alt": "Nicht im Klartext" }, { "name": "Ohne Zitat" }] })),
            b("pe", "personen", "", json!({ "eintraege": [{ "name": "Alex Beispiel", "rolle": "Leitung", "text": "Seit 2031 dabei.", "link": "/ueber-mich" }] })),
            b("ag", "angebote", "", json!({ "titel": "Angebote", "eintraege": [{ "titel": "Klein", "preis": "10 €", "text": "Für den Anfang.", "punkte": ["Eins", " ", "Zwei"], "knopf": { "beschriftung": "Anfragen", "link": "/kontakt" }, "hervorgehoben": true }, { "preis": "Ohne Titel" }] })),
            b("le", "absatz", "   ", Value::Null),
        ];
        assert_eq!(
            texte(&bloecke),
            vec![
                e("a1", "absatz", "Der Hof\nam Abend."),
                e("u1", "ueberschrift", "Frühjahr"),
                e("z1", "zitat", "Kaum erträglich.\nKim Beispiel"),
                e("l1", "liste", "Eins\nZwei"),
                e("bt", "bild_text", "Text neben dem Bild"),
                e("tb", "bild_text", "Text vor dem Bild"),
                e("t1", "tabelle", "Ort\tJahr\nHof\t2031"),
                e("s1", "schritte", "Erstens\nZweitens"),
                e("i1", "infokasten", "Ein Hinweis im Kasten"),
                e("sp", "spalten", "Links\nRechts"),
                e("s3", "spalten", "Links\nMitte\nRechts"),
                e("ab", "abbildung", "Der Hof im März"),
                e("ga", "galerie", "Erstes Bild"),
                e("eb", "einbettung", "Ein Lied"),
                e("bf", "galerie", "Bild eins\nHallo\nDu"),
                e("ka", "karten", "Karte\nInhalt"),
                e("kz", "kennzahlen", "42\nAntworten"),
                e("fr", "fragen", "Warum?\nDarum."),
                e("zl", "zeitleiste", "März 2031\nBeginn\nEs fängt an."),
                e("zs", "zeitleiste", "Messen\nGenau."),
                e("an", "abschnitt", "Werkstatt\nAuf farbigem Grund."),
                e("cl", "checkliste", "Erledigt\nOffen"),
                e("am", "aufmacher", "Hallo\nWillkommen.\nWeiter"),
                e("ar", "aufruf", "Schreib mir\nKontakt"),
                e("tl", "textliste", "Neue Texte"),
                e("st", "stimmen", "Stimmen\nWas andere sagen.\nSehr gut.\nKim Beispiel, Gärtnerin"),
                e("pe", "personen", "Alex Beispiel\nLeitung\nSeit 2031 dabei."),
                e("ag", "angebote", "Angebote\nKlein\n10 €\nFür den Anfang.\nEins\nZwei\nAnfragen"),
            ]
        );
        // Jede Blockart des Editors ist bedacht: Keine liefert Auszeichnung oder Daten statt Text.
        for art in crate::inhalte::BLOCKARTEN {
            assert!(bloecke.iter().any(|x| x.art == *art), "Blockart {art} fehlt im Test");
        }
    }

    /// Formate fallen weg, Fußnoten stehen als eigene Einträge hinter ihrem Block, in der
    /// Reihenfolge ihrer Nummern.
    #[test]
    fn ohne_auszeichnung_mit_fussnoten() {
        let daten = json!({ "von": "Alex Beispiel", "formate": {
            "t": [{ "art": "fett", "von": 0, "bis": 4 }, { "art": "link", "von": 5, "bis": 9, "wert": "https://beispiel.example.org/" },
                  { "art": "fussnote", "von": 9, "bis": 9, "wert": "Zweite Anmerkung" }, { "art": "fussnote", "von": 0, "bis": 4, "wert": " Erste Anmerkung " }],
            "q": [{ "art": "fussnote", "von": 4, "bis": 4, "wert": "Zur Quelle" }, { "art": "kursiv", "von": 0, "bis": 4 }]
        } });
        let bloecke = vec![b("z1", "zitat", "Kaum mehr.", daten), b("a2", "absatz", "", json!({ "formate": { "t": [{ "art": "fussnote", "von": 0, "bis": 0, "wert": "Nur eine Anmerkung" }] } }))];
        assert_eq!(
            texte(&bloecke),
            vec![
                e("z1", "zitat", "Kaum mehr.\nAlex Beispiel"),
                e("z1", "fussnote", "Erste Anmerkung"),
                e("z1", "fussnote", "Zweite Anmerkung"),
                e("z1", "fussnote", "Zur Quelle"),
                e("a2", "fussnote", "Nur eine Anmerkung"),
            ]
        );
        let alles: String = klartext(&bloecke).into_iter().map(|k| k.text).collect();
        assert!(!alles.contains("https://") && !alles.contains("fett") && !alles.contains('<'), "{alles}");
    }

    /// Unerwartete Daten (ältere Stände, von Hand geänderte Zeilen) ergeben nie einen Fehler.
    #[test]
    fn unerwartete_daten_bleiben_folgenlos() {
        let bloecke = vec![
            b("x1", "karten", "", json!({ "eintraege": "kaputt" })),
            b("x2", "galerie", "", json!({ "anordnung": "folge", "bilder": [42, { "blasen": "nein" }] })),
            b("x3", "absatz", "Bleibt", json!({ "formate": { "t": "kaputt" } })),
            b("x4", "tabelle", "\t\n\t", json!([1, 2])),
            b("x5", "unbekannt", "Auch das ist Text", Value::Null),
        ];
        assert_eq!(texte(&bloecke), vec![e("x3", "absatz", "Bleibt"), e("x5", "unbekannt", "Auch das ist Text")]);
    }
}
