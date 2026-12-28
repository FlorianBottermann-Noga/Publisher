//! Neue Blöcke ab 0.1.7, gemeinsam für Texte (`texte::bloecke_pruefen`) und Seiten
//! (`website::bloecke_pruefen`): Galerie, Zitat mit Quelle, Einbettung (nur mit Zwei-Klick-Lösung),
//! Link-Liste; dazu die Angaben je Text („Auftraggeber“, „Ort“).
//!
//! Formen der Blockdaten (`daten`):
//! - `galerie`: `{anordnung?: streifen|folge (ohne: Raster), spalten: 1|2|3, bilder: [{medien,
//!   alt?, unterschrift?, blasen?: [{art: sprache|gedanke|erzaehlung, text}]}]}`; die Unterschrift
//!   trägt Formate (`p<N>_u`), die Bildtexte (`p<N>_b<M>`) zeigt nur die Folge
//! - `bild_text`: `{medien, alt?, bildseite?: "rechts"}` (ohne: das Bild links)
//! - `spalten`: Text links im Block, `{rechts, spalten?: 3, mitte?}` (ohne `spalten`: zwei)
//! - `karten`: `{eintraege: [{titel, text, medien?, alt?, link?}]}`; `link` wie beim Knopf
//!   ([`knopfziel`]), das Bild aus der Bibliothek
//! - `zeitleiste`: `{form?: "schritte", eintraege: [{zeit, titel, text}]}`; als Schritte nummeriert,
//!   ohne die Zeit
//! - `abschnitt`: Text im Block, `{titel?, hintergrund?: "kraeftig"}` (ohne: sanft)
//! - `zitat`: Text im Block (Texte) bzw. `daten.text` (Seiten), Quelle in `daten.von`
//! - `einbettung`: `{adresse, titel?}`; `adresse` ist immer eine normalisierte Adresse aus der
//!   Positivliste (`einbettung`), alles andere lehnt das Speichern ab
//! - `links`: `{titel?, text?, links: [{beschriftung, adresse}]}`; `adresse` beginnt mit
//!   `https://`, `http://` oder `/` (eine Seite dieser Website), leer heißt „noch nicht gesetzt“
//!
//! Website-Baukasten (Einleitung im Text des Blocks wie beim Aufmacher, Einträge reiner Text):
//! - `stimmen`: `{titel?, eintraege: [{zitat, name, rolle?, medien?, alt?}]}`, höchstens
//!   [`MAX_STIMMEN`]
//! - `personen`: `{titel?, eintraege: [{name, rolle?, text?, medien?, alt?, link?}]}`, höchstens
//!   [`MAX_PERSONEN`]; `link` wie beim Knopf ([`knopfziel`])
//! - `angebote`: `{titel?, eintraege: [{titel, preis?, text?, punkte?: [Text], knopf?: {beschriftung,
//!   link}, hervorgehoben?: true}]}`, höchstens [`MAX_ANGEBOTE`]
//! - `gestaltung` (alle Bausteine in `website::design::GESTALTBAR`): `{hintergrund?, breite?,
//!   abstand?, ausrichtung?}` mit den Werten aus `website::design::GESTALTUNG`; Vorgaben fallen
//!   weg, bei anderen Bausteinen die ganze Angabe
//!
//! Die öffentliche Darstellung prüft alles noch einmal (`website::darstellung`), weil der Stand
//! aus der Datenbank kommt.

use crate::fehler::{Ergebnis, Fehler};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use uuid::Uuid;

/// Höchstens so viele Bilder je Galerie.
pub const MAX_GALERIE: usize = 60;
/// Die Anordnungen einer Galerie (docs/VEREINFACHUNG.md 4.3); die Folge ist die frühere Bildfolge.
pub const ANORDNUNGEN: [&str; 3] = ["raster", "streifen", "folge"];
/// Höchstens so viele Einträge je Link-Liste.
pub const MAX_LINKS: usize = 50;
/// Höchstens so viele Angaben je Text und Fassung.
pub const MAX_ANGABEN: usize = 30;
const MAX_ALT: usize = 300;
const MAX_UNTERSCHRIFT: usize = 500;
const MAX_QUELLE: usize = 300;
const MAX_BESCHRIFTUNG: usize = 200;
const MAX_ADRESSE: usize = 2000;
const MAX_BEZEICHNUNG: usize = 80;
const MAX_WERT: usize = 500;
/// Höchstens so viele Einträge haben Stimmen, Personen und Angebote (Website-Baukasten).
pub const MAX_STIMMEN: usize = 12;
pub const MAX_PERSONEN: usize = 24;
pub const MAX_ANGEBOTE: usize = 6;
/// Höchstens so viele Punkte hat ein Angebot.
pub const MAX_PUNKTE: usize = 12;
const MAX_NAME: usize = 120;
const MAX_EINTRAGSTEXT: usize = 1000;

fn falsch(block: &str, art: &str, text: impl Into<String>) -> Fehler {
    Fehler::ungueltig(text).mit_details(json!({ "feld": "bloecke", "block": block, "art": art }))
}

fn text_feld(d: &Map<String, Value>, k: &str) -> Option<String> {
    d.get(k).and_then(Value::as_str).map(|s| super::eingabe::text_bereinigen(s).trim().to_string())
}

fn text_ungekuerzt(d: &Map<String, Value>, k: &str) -> Option<String> {
    d.get(k).and_then(Value::as_str).map(super::eingabe::text_bereinigen)
}

fn begrenzt(block: &str, art: &str, s: Option<String>, max: usize, was: &str) -> Ergebnis<Option<String>> {
    match s {
        Some(s) if s.chars().count() > max => Err(falsch(block, art, format!("{was} ist zu lang (höchstens {max} Zeichen)."))),
        s => Ok(s),
    }
}

/// Prüft und bereinigt die Daten eines Blocks der neuen Arten (andere bleiben, wie sie sind).
/// `block` ist die Kennung (für die Fehlermeldung). Liefert 422 `ungueltig` mit
/// `details {feld: "bloecke", block, art}`.
pub fn daten_pruefen(block: &str, art: &str, d: &mut Map<String, Value>) -> Ergebnis<()> {
    // Die Gestaltung eines Abschnitts gilt nur für Bausteine mit eigenem Abschnitt; bei anderen
    // bedeutet sie nichts und fällt weg.
    if let Some(g) = d.get("gestaltung") {
        let g = if crate::website::design::GESTALTBAR.contains(&art) { crate::website::design::gestaltung_pruefen(g).map_err(|t| falsch(block, art, t))? } else { None };
        match g {
            Some(g) => { d.insert("gestaltung".into(), g); }
            None => { d.remove("gestaltung"); }
        }
    }
    match art {
        "ueberschrift" => {
            if let Some(v) = d.get("ebene") {
                if !matches!(v.as_u64(), Some(1..=4)) {
                    return Err(falsch(block, art, "Eine Überschrift hat die Ebene H1 bis H4."));
                }
            }
        }
        "aufmacher" | "aufruf" => {
            // Das Ziel des Knopfs: wie ein Link im Text, dazu `mailto:`. Alles andere (etwa
            // `javascript:`) nimmt der Server gar nicht erst an.
            match d.get("link") {
                None | Some(Value::Null) => {}
                Some(Value::String(s)) => {
                    let ziel = knopfziel(s).ok_or_else(|| falsch(block, art, "Dieses Ziel ist für den Knopf nicht möglich. Erlaubt sind https://…, http://…, mailto:… und Pfade auf dieser Website, die mit / beginnen."))?;
                    d.insert("link".into(), json!(ziel));
                }
                Some(_) => return Err(falsch(block, art, "Das Ziel des Knopfs hat nicht die erwartete Form.")),
            }
        }
        // Die Seite des Bildes (ab Etappe 3): links ohne Angabe, sonst `bildseite: "rechts"`. Ein eigener
        // Schlüssel, denn `bild` ist ein Medienschlüssel (`MEDIENSCHLUESSEL`, `stand::medium_von`).
        "bild_text" => match d.get("bildseite") {
            None => {}
            Some(v) if *v == "rechts" => {}
            Some(v) if v.is_null() || *v == "links" => { d.remove("bildseite"); }
            Some(_) => return Err(falsch(block, art, "Das Bild steht links oder rechts vom Text.")),
        },
        // Abschnitt mit Hintergrund (ab Etappe 3): sanft ohne Angabe, sonst kräftig.
        "abschnitt" => match d.get("hintergrund") {
            None => {}
            Some(v) if *v == "kraeftig" => {}
            Some(v) if v.is_null() || *v == "sanft" => { d.remove("hintergrund"); }
            Some(_) => return Err(falsch(block, art, "Ein Abschnitt hat einen sanften oder kräftigen Hintergrund.")),
        },
        // Spalten (ab Etappe 3): zwei ohne Angabe oder drei; die mittlere steht in `mitte` (`m`).
        "spalten" => match d.get("spalten") {
            None => {}
            Some(v) if *v == 3 => {}
            Some(v) if v.is_null() || *v == 2 => { d.remove("spalten"); }
            Some(_) => return Err(falsch(block, art, "Spalten gibt es zu zweit oder zu dritt.")),
        },
        "galerie" => {
            let anordnung = match d.get("anordnung") {
                None | Some(Value::Null) => "raster",
                Some(v) => match ANORDNUNGEN.iter().find(|a| v.as_str() == Some(**a)) {
                    Some(a) => *a,
                    None => return Err(falsch(block, art, "Eine Galerie steht als Raster, Streifen oder Folge.")),
                },
            };
            let spalten = match d.get("spalten") {
                None | Some(Value::Null) => 2,
                Some(v) => match v.as_u64() {
                    Some(n @ 1..=3) => n,
                    _ => return Err(falsch(block, art, "Eine Galerie hat eine, zwei oder drei Spalten.")),
                },
            };
            let roh = match d.get("bilder") {
                None | Some(Value::Null) => Vec::new(),
                Some(Value::Array(a)) => a.clone(),
                Some(_) => return Err(falsch(block, art, "Die Bilder einer Galerie haben nicht die erwartete Form.")),
            };
            if roh.len() > MAX_GALERIE { return Err(falsch(block, art, format!("Eine Galerie hat höchstens {MAX_GALERIE} Bilder."))); }
            let mut bilder = Vec::with_capacity(roh.len());
            for b in roh {
                let Some(o) = b.as_object() else { return Err(falsch(block, art, "Ein Bild der Galerie hat nicht die erwartete Form.")) };
                // Ein Feld ohne Bild ist ein Platz, den man noch füllt; die Website zeigt ihn nicht.
                let id = medium_im_eintrag(block, art, o)?;
                let mut e = Map::new();
                e.insert("medien".into(), json!(id.map(|id| id.to_string())));
                let blasen = match o.get("blasen") { None | Some(Value::Null) => Vec::new(), Some(Value::Array(a)) if a.len() <= 12 => a.clone(), _ => return Err(falsch(block, art, "Höchstens zwölf Bildtexte sind je Bild möglich.")) };
                let mut neu = Vec::new();
                for blase in blasen {
                    let b = blase.as_object().ok_or_else(|| falsch(block, art, "Ein Bildtext hat nicht die erwartete Form."))?;
                    let typ = b.get("art").and_then(Value::as_str).unwrap_or("sprache");
                    if !["sprache", "gedanke", "erzaehlung"].contains(&typ) { return Err(falsch(block, art, "Diese Art von Bildtext gibt es nicht.")); }
                    let text = begrenzt(block, art, text_ungekuerzt(b, "text"), 2000, "Ein Bildtext")?.unwrap_or_default();
                    neu.push(json!({"art":typ,"text":text}));
                }
                if !neu.is_empty() { e.insert("blasen".into(), json!(neu)); }
                if let Some(a) = begrenzt(block, art, text_feld(o, "alt").map(|s| einzeilig(&s)), MAX_ALT, "Ein Alternativtext")?.filter(|s| !s.is_empty()) { e.insert("alt".into(), json!(a)); }
                // Ungekürzt: Die Unterschrift trägt Formate (`p<N>_u`), deren Stellen Leerraum mitzählen.
                if let Some(u) = begrenzt(block, art, text_ungekuerzt(o, "unterschrift"), MAX_UNTERSCHRIFT, "Eine Bildunterschrift")?.filter(|s| !s.trim().is_empty()) { e.insert("unterschrift".into(), json!(u)); }
                bilder.push(Value::Object(e));
            }
            d.insert("spalten".into(), json!(spalten));
            d.insert("bilder".into(), Value::Array(bilder));
            if anordnung == "raster" { d.remove("anordnung"); } else { d.insert("anordnung".into(), json!(anordnung)); }
        }
        "karten" | "kennzahlen" | "fragen" | "zeitleiste" => {
            let felder: &[&str] = match art { "karten" => &["titel", "text"], "kennzahlen" => &["wert", "text"], "fragen" => &["frage", "antwort"], _ => &["zeit", "titel", "text"] };
            let roh = match d.get("eintraege") { None | Some(Value::Null) => Vec::new(), Some(Value::Array(a)) if a.len() <= 30 => a.clone(), _ => return Err(falsch(block, art, "Höchstens dreißig Einträge sind möglich.")) };
            // Die Zeitleiste als Schritte (ab Etappe 3, „Zeitleiste oder Schritte“ in 4.3).
            if art == "zeitleiste" {
                match d.get("form") {
                    None => {}
                    Some(v) if *v == "schritte" => {}
                    Some(v) if v.is_null() || *v == "zeitleiste" => { d.remove("form"); }
                    Some(_) => return Err(falsch(block, art, "Eine Zeitleiste steht als Zeitleiste oder als Schritte.")),
                }
            }
            let mut neu = Vec::new();
            for eintrag in roh {
                let e = eintrag.as_object().ok_or_else(|| falsch(block, art, "Ein Eintrag hat nicht die erwartete Form."))?;
                let mut werte = Map::new();
                for feld in felder { werte.insert((*feld).into(), json!(begrenzt(block, art, text_ungekuerzt(e, feld), 2000, "Ein Textfeld")?.unwrap_or_default())); }
                // Karten mit Bild und Link (ab Etappe 3): ein Bild der Bibliothek mit Alternativtext
                // und ein Ziel wie beim Knopf; alles andere fällt weg.
                if art == "karten" {
                    if let Some(id) = medium_im_eintrag(block, art, e)? { werte.insert("medien".into(), json!(id.to_string())); }
                    if let Some(a) = begrenzt(block, art, text_feld(e, "alt").map(|s| einzeilig(&s)), MAX_ALT, "Ein Alternativtext")?.filter(|s| !s.is_empty()) { werte.insert("alt".into(), json!(a)); }
                    match e.get("link") {
                        None | Some(Value::Null) => {}
                        Some(Value::String(s)) => {
                            let ziel = knopfziel(s).ok_or_else(|| falsch(block, art, "Dieses Ziel ist für eine Karte nicht möglich. Erlaubt sind https://…, http://…, mailto:… und Pfade auf dieser Website, die mit / beginnen."))?;
                            if !ziel.is_empty() { werte.insert("link".into(), json!(ziel)); }
                        }
                        Some(_) => return Err(falsch(block, art, "Das Ziel einer Karte hat nicht die erwartete Form.")),
                    }
                }
                neu.push(Value::Object(werte));
            }
            d.insert("eintraege".into(), json!(neu));
        }
        "stimmen" | "personen" | "angebote" => baukasten_pruefen(block, art, d)?,
        "checkliste" => {
            if let Some(l) = d.get("erledigt") {
                if l.as_array().is_none_or(|l| l.len() > 5000 || l.iter().any(|v| !v.is_boolean())) { return Err(falsch(block, art, "Die Checkliste hat ungültige Markierungen.")); }
            }
        }
        "zitat" => {
            let quelle = if d.get("formate").and_then(|f|f.get("q")).is_some() { text_ungekuerzt(d,"von") } else { text_feld(d,"von").map(|s|einzeilig(&s)) };
            if let Some(v) = begrenzt(block, art, quelle, MAX_QUELLE, "Die Quelle")? {
                if v.is_empty() { d.remove("von"); } else { d.insert("von".into(), json!(v)); }
            }
        }
        "einbettung" => {
            let roh = d.get("adresse").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let titel = begrenzt(block, art, text_feld(d, "titel").map(|s| einzeilig(&s)), MAX_BESCHRIFTUNG, "Der Titel")?.unwrap_or_default();
            // Gespeichert wird nur, was die Positivliste kennt, und nur in ihrer festen Form.
            let adresse = if roh.is_empty() {
                String::new()
            } else {
                einbettung::normalisieren(&roh).map(|e| e.adresse).ok_or_else(|| falsch(block, art, einbettung::ABGELEHNT))?
            };
            d.clear();
            d.insert("adresse".into(), json!(adresse));
            if !titel.is_empty() { d.insert("titel".into(), json!(titel)); }
        }
        "links" => {
            let roh = match d.get("links") {
                None | Some(Value::Null) => Vec::new(),
                Some(Value::Array(a)) => a.clone(),
                Some(_) => return Err(falsch(block, art, "Die Links haben nicht die erwartete Form.")),
            };
            if roh.len() > MAX_LINKS {
                return Err(falsch(block, art, format!("Eine Link-Liste hat höchstens {MAX_LINKS} Einträge.")));
            }
            let mut links = Vec::with_capacity(roh.len());
            for l in roh {
                let Some(o) = l.as_object() else { return Err(falsch(block, art, "Ein Link hat nicht die erwartete Form.")) };
                let beschriftung = begrenzt(block, art, text_feld(o, "beschriftung").map(|s| einzeilig(&s)), MAX_BESCHRIFTUNG, "Eine Beschriftung")?.unwrap_or_default();
                let roh_adresse = o.get("adresse").and_then(Value::as_str).unwrap_or("");
                let adresse = link_pruefen(roh_adresse).ok_or_else(|| {
                    falsch(block, art, "Diese Adresse ist nicht möglich. Erlaubt sind Adressen mit https:// oder http:// und Seiten dieser Website (beginnend mit /).")
                })?;
                links.push(json!({ "beschriftung": beschriftung, "adresse": adresse }));
            }
            d.insert("links".into(), Value::Array(links));
        }
        _ => {}
    }
    Ok(())
}

/// Stimmen, Personen und Angebote: Titel und Einträge mit ihren Feldern, sonst nichts (bis auf die
/// Gestaltung). Pflichtfelder bleiben auch leer stehen (ein Eintrag, den man noch füllt), leere
/// freiwillige fallen weg.
fn baukasten_pruefen(block: &str, art: &str, d: &mut Map<String, Value>) -> Ergebnis<()> {
    let (max, wie_viele) = match art { "stimmen" => (MAX_STIMMEN, "zwölf Stimmen"), "personen" => (MAX_PERSONEN, "24 Personen"), _ => (MAX_ANGEBOTE, "sechs Angebote") };
    match begrenzt(block, art, text_feld(d, "titel").map(|s| einzeilig(&s)), MAX_BESCHRIFTUNG, "Der Titel")? {
        Some(t) if !t.is_empty() => { d.insert("titel".into(), json!(t)); }
        _ => { d.remove("titel"); }
    }
    let roh = match d.get("eintraege") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(a)) if a.len() <= max => a.clone(),
        Some(Value::Array(_)) => return Err(falsch(block, art, format!("Höchstens {wie_viele} sind möglich."))),
        Some(_) => return Err(falsch(block, art, "Die Einträge haben nicht die erwartete Form.")),
    };
    // Ein einzeiliges Feld (Name, Rolle, Preis …) oder ein Text mit Zeilen (Zitat, Beschreibung).
    let zeile = |o: &Map<String, Value>, k: &str, max: usize, was: &str| begrenzt(block, art, text_feld(o, k).map(|s| einzeilig(&s)), max, was).map(Option::unwrap_or_default);
    let text = |o: &Map<String, Value>, k: &str, was: &str| begrenzt(block, art, text_feld(o, k), MAX_EINTRAGSTEXT, was).map(Option::unwrap_or_default);
    let frei = |w: &mut Map<String, Value>, k: &str, v: String| if !v.is_empty() { w.insert(k.into(), json!(v)); };
    let mut neu = Vec::with_capacity(roh.len());
    for eintrag in roh {
        let e = eintrag.as_object().ok_or_else(|| falsch(block, art, "Ein Eintrag hat nicht die erwartete Form."))?;
        let mut w = Map::new();
        match art {
            "stimmen" => {
                w.insert("zitat".into(), json!(text(e, "zitat", "Ein Zitat")?));
                w.insert("name".into(), json!(zeile(e, "name", MAX_NAME, "Ein Name")?));
                frei(&mut w, "rolle", zeile(e, "rolle", MAX_NAME, "Eine Rolle")?);
            }
            "personen" => {
                w.insert("name".into(), json!(zeile(e, "name", MAX_NAME, "Ein Name")?));
                frei(&mut w, "rolle", zeile(e, "rolle", MAX_NAME, "Eine Rolle")?);
                frei(&mut w, "text", text(e, "text", "Ein Text")?);
                match e.get("link") {
                    None | Some(Value::Null) => {}
                    Some(Value::String(s)) => {
                        let ziel = knopfziel(s).ok_or_else(|| falsch(block, art, "Dieses Ziel ist für eine Person nicht möglich. Erlaubt sind https://…, http://…, mailto:… und Pfade auf dieser Website, die mit / beginnen."))?;
                        frei(&mut w, "link", ziel);
                    }
                    Some(_) => return Err(falsch(block, art, "Das Ziel einer Person hat nicht die erwartete Form.")),
                }
            }
            _ => {
                w.insert("titel".into(), json!(zeile(e, "titel", MAX_NAME, "Ein Titel")?));
                frei(&mut w, "preis", zeile(e, "preis", MAX_NAME, "Ein Preis")?);
                frei(&mut w, "text", text(e, "text", "Ein Text")?);
                let punkte = match e.get("punkte") {
                    None | Some(Value::Null) => Vec::new(),
                    Some(Value::Array(a)) if a.len() <= MAX_PUNKTE => a.clone(),
                    Some(Value::Array(_)) => return Err(falsch(block, art, format!("Ein Angebot hat höchstens {MAX_PUNKTE} Punkte."))),
                    Some(_) => return Err(falsch(block, art, "Die Punkte eines Angebots haben nicht die erwartete Form.")),
                };
                let mut liste = Vec::new();
                for p in punkte {
                    let Some(p) = p.as_str() else { return Err(falsch(block, art, "Ein Punkt eines Angebots ist ein Text.")) };
                    let p = einzeilig(&super::eingabe::text_bereinigen(p));
                    if p.chars().count() > MAX_BESCHRIFTUNG { return Err(falsch(block, art, format!("Ein Punkt ist zu lang (höchstens {MAX_BESCHRIFTUNG} Zeichen)."))); }
                    if !p.is_empty() { liste.push(json!(p)); }
                }
                if !liste.is_empty() { w.insert("punkte".into(), Value::Array(liste)); }
                match e.get("knopf") {
                    None | Some(Value::Null) => {}
                    Some(Value::Object(k)) => {
                        let beschriftung = zeile(k, "beschriftung", MAX_NAME, "Die Beschriftung des Knopfs")?;
                        let ziel = knopfziel(k.get("link").and_then(Value::as_str).unwrap_or("")).ok_or_else(|| falsch(block, art, "Dieses Ziel ist für den Knopf nicht möglich. Erlaubt sind https://…, http://…, mailto:… und Pfade auf dieser Website, die mit / beginnen."))?;
                        if !beschriftung.is_empty() || !ziel.is_empty() { w.insert("knopf".into(), json!({ "beschriftung": beschriftung, "link": ziel })); }
                    }
                    Some(_) => return Err(falsch(block, art, "Der Knopf eines Angebots hat nicht die erwartete Form.")),
                }
                match e.get("hervorgehoben") {
                    None | Some(Value::Null) | Some(Value::Bool(false)) => {}
                    Some(Value::Bool(true)) => { w.insert("hervorgehoben".into(), json!(true)); }
                    Some(_) => return Err(falsch(block, art, "Ein Angebot ist hervorgehoben oder nicht.")),
                }
            }
        }
        if art != "angebote" {
            if let Some(id) = medium_im_eintrag(block, art, e)? { w.insert("medien".into(), json!(id.to_string())); }
            frei(&mut w, "alt", begrenzt(block, art, text_feld(e, "alt").map(|s| einzeilig(&s)), MAX_ALT, "Ein Alternativtext")?.unwrap_or_default());
        }
        neu.push(Value::Object(w));
    }
    d.insert("eintraege".into(), Value::Array(neu));
    Ok(())
}

/// Ältere Blockarten in der Form ab Etappe 3 (docs/VEREINFACHUNG.md 4.3): „Text + Bild“ ist „Bild
/// und Text“ mit dem Bild rechts, die Bildfolge eine Galerie in der Anordnung „Folge“. Gilt beim
/// Lesen jedes Blocks (`texte::Block`) und eines älteren Stands (`stand::lesen`).
pub fn neue_form(art: &str, daten: Option<&Value>) -> Option<(&'static str, Value)> {
    let (neu, schluessel, wert) = match art {
        "text_bild" => ("bild_text", "bildseite", "rechts"),
        "bildfolge" => ("galerie", "anordnung", "folge"),
        _ => return None,
    };
    let mut d = daten.and_then(Value::as_object).cloned().unwrap_or_default();
    d.insert(schluessel.into(), json!(wert));
    Some((neu, Value::Object(d)))
}

/// Zeilenumbrüche und Tabulatoren als Leerzeichen (für einzeilige Felder).
fn einzeilig(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }

/// Das Bild eines Eintrags (Galerie, Karte): eine Kennung der Bibliothek oder keins (fehlt, `null`,
/// leer). Alles andere lehnt das Speichern ab.
fn medium_im_eintrag(block: &str, art: &str, o: &Map<String, Value>) -> Ergebnis<Option<Uuid>> {
    let id = o.get("medien").and_then(Value::as_str).and_then(|s| Uuid::parse_str(s.trim()).ok());
    if id.is_none() && o.get("medien").is_some_and(|v| !v.is_null() && v.as_str() != Some("")) {
        return Err(falsch(block, art, "Ein Bild verweist auf keine hochgeladene Datei."));
    }
    Ok(id)
}

/// Die Medien einer Galerie oder von Karten (Blockdaten: `bilder[].medien`, `eintraege[].medien`),
/// in ihrer Reihenfolge, ohne Doppelte.
pub fn sammlung_medien(daten: &Value) -> Vec<Uuid> {
    let mut v = Vec::new();
    for b in ["bilder", "eintraege"].iter().filter_map(|k| daten.get(*k)).filter_map(Value::as_array).flatten() {
        if let Some(id) = b.get("medien").and_then(Value::as_str).and_then(|s| Uuid::parse_str(s.trim()).ok()) {
            if !v.contains(&id) { v.push(id); }
        }
    }
    v
}

/// Die Schlüssel, unter denen Blockdaten (und die Einträge einer Sammlung) auf ein Medium zeigen.
/// Verabredet ist `medien`; `bild` und `bildId` kommen von den früheren Seitenbausteinen.
///
/// Diese eine Liste gilt überall: für die Medien einer Veröffentlichung ([`medien_der_bloecke`],
/// `website::stand::medium_von`), für die Prüfung beim Speichern
/// (`website::stand::medien_kennungen`) und für die öffentliche Fassung (`inhalte::oeffentlich`),
/// die jeden dieser Schlüssel durch die öffentliche Kopie ersetzt oder streicht. Kennte eine
/// Stelle einen Schlüssel nicht, ginge dort eine private Kennung ungeprüft hinaus.
pub const MEDIENSCHLUESSEL: [&str; 4] = ["medien", "bildId", "medienId", "bild"];

/// `(Block-Kennung, Medium)` für jeden Block mit `daten.medien` und jedes Bild einer Galerie
/// (`daten.bilder[].medien`) oder einer Karte (`daten.eintraege[].medien`).
pub fn medien_der_bloecke(bloecke: &[super::texte::Block]) -> Vec<(String, Uuid)> {
    let mut v = Vec::new();
    for b in bloecke {
        let Some(d) = b.daten.as_ref() else { continue };
        // Ab Etappe 2c auch die Schlüssel der früheren Seitenbausteine (`bild` im Aufmacher und
        // anderen), wie `website::stand::medium_von` sie liest.
        for k in MEDIENSCHLUESSEL {
            if let Some(m) = d.get(k).and_then(|m| m.as_str()).and_then(|m| Uuid::parse_str(m.trim()).ok()) {
                if !v.contains(&(b.id.clone(), m)) { v.push((b.id.clone(), m)); }
            }
        }
        if matches!(b.art.as_str(), "galerie" | "karten" | "stimmen" | "personen") {
            v.extend(sammlung_medien(d).into_iter().map(|m| (b.id.clone(), m)));
        }
    }
    v
}

/// Eine Adresse für einen Link: leer, `https://` bzw. `http://` mit einem Rechnernamen aus
/// ASCII-Zeichen (ohne Zugangsdaten mit `@`, die einen anderen Host vortäuschen), oder ein Pfad
/// dieser Website (`/…`, nie `//` oder `\`). Kein Leerraum, keine Steuerzeichen. `None`: nicht
/// erlaubt.
pub fn link_pruefen(roh: &str) -> Option<String> {
    let s = roh.trim();
    if s.is_empty() { return Some(String::new()); }
    if s.len() > MAX_ADRESSE || s.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\') { return None; }
    if s.starts_with('/') {
        let pfad = s.split(['?', '#']).next().unwrap_or("");
        return (!pfad.starts_with("//") && !pfad.contains("//")).then(|| s.to_string());
    }
    let klein = s.to_ascii_lowercase();
    let rest = klein.strip_prefix("https://").or_else(|| klein.strip_prefix("http://"))?;
    let schema = &s[..s.len() - rest.len()];
    let ende = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, port) = match rest[..ende].split_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (&rest[..ende], None),
    };
    let host_ok = !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|t| !t.is_empty() && t.len() <= 63 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') && !t.starts_with('-') && !t.ends_with('-'));
    let port_ok = port.is_none_or(|p| !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()));
    if !host_ok || !port_ok { return None; }
    // Schema und Host klein, der Rest wie eingegeben (Pfade können Großbuchstaben brauchen).
    Some(format!("{}{}{}", schema.to_ascii_lowercase(), &rest[..ende], &s[schema.len() + ende..]))
}

/// Das Ziel des Knopfs in Aufmacher und Aufruf: eine Adresse wie bei [`link_pruefen`] oder
/// `mailto:` mit einer Adresse (ohne Leerraum, Anführungszeichen und spitze Klammern). `None`:
/// nicht erlaubt.
pub fn knopfziel(roh: &str) -> Option<String> {
    let s = roh.trim();
    if s.get(..7).is_some_and(|p| p.eq_ignore_ascii_case("mailto:")) {
        let ok = s.len() <= MAX_ADRESSE && s[7..].contains('@') && !s.chars().any(|c| c.is_whitespace() || c.is_control() || "\\\"'<>`".contains(c));
        return ok.then(|| format!("mailto:{}", &s[7..]));
    }
    link_pruefen(s)
}

/// Ist die Adresse eines Links fremd (ein anderer Server)?
pub fn link_extern(adresse: &str) -> bool { !adresse.starts_with('/') }

// ------------------------------------------------------------ Angaben je Text

/// Eine Angabe zu einem Text: Bezeichnung und Wert.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct Angabe {
    #[serde(default)]
    pub bezeichnung: String,
    #[serde(default)]
    pub wert: String,
}

/// Bereinigt die Angaben: höchstens `MAX_ANGABEN`, Bezeichnung einzeilig bis 80 Zeichen, Wert bis
/// 500 Zeichen; ganz leere Zeilen fallen weg.
pub fn angaben_pruefen(roh: &[Angabe]) -> Ergebnis<Vec<Angabe>> {
    let liste: Vec<Angabe> = roh
        .iter()
        .map(|a| Angabe { bezeichnung: einzeilig(&super::eingabe::text_bereinigen(&a.bezeichnung)), wert: super::eingabe::text_bereinigen(&a.wert).trim().replace("\r\n", "\n") })
        .filter(|a| !a.bezeichnung.is_empty() || !a.wert.is_empty())
        .collect();
    if liste.len() > MAX_ANGABEN {
        return Err(Fehler::ungueltig(format!("Ein Text hat höchstens {MAX_ANGABEN} Angaben.")).mit_details(json!({ "feld": "angaben" })));
    }
    for a in &liste {
        if a.bezeichnung.chars().count() > MAX_BEZEICHNUNG {
            return Err(Fehler::ungueltig(format!("Eine Bezeichnung ist zu lang (höchstens {MAX_BEZEICHNUNG} Zeichen).")).mit_details(json!({ "feld": "angaben" })));
        }
        if a.wert.chars().count() > MAX_WERT {
            return Err(Fehler::ungueltig(format!("Ein Wert ist zu lang (höchstens {MAX_WERT} Zeichen).")).mit_details(json!({ "feld": "angaben" })));
        }
    }
    Ok(liste)
}

// ------------------------------------------------------------ Einbettungen

pub mod einbettung {
    //! Einbettungen nur aus einer Positivliste: Bandcamp, YouTube (über youtube-nocookie.com),
    //! Vimeo (mit `dnt=1`) und Spotify. Angenommen werden die üblichen Adressen zum Teilen,
    //! Einbettungsadressen und der Einbettungscode (`<iframe src="…">`); gespeichert wird nur die
    //! daraus gebaute Einbettungsadresse in fester Form. Alles andere wird abgelehnt: andere
    //! Schemata (`javascript:`, `data:`), andere Hosts, Zugangsdaten (`@`), Ports,
    //! Prozentkodierung im Host, Zeichen außerhalb von ASCII (verwechselbare Buchstaben),
    //! Leerraum, Steuerzeichen und Rückstriche.

    /// Die Meldung, wenn eine Adresse nicht eingebettet werden kann.
    pub const ABGELEHNT: &str = "Diese Adresse lässt sich nicht einbetten. Möglich sind Videos von YouTube und Vimeo, Titel, Alben und Playlists von Spotify sowie der Einbettungscode von Bandcamp.";

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub enum Anbieter {
        Bandcamp,
        Spotify,
        Vimeo,
        YouTube,
    }

    impl Anbieter {
        /// Der Name für Menschen.
        pub fn name(self) -> &'static str {
            match self {
                Anbieter::Bandcamp => "Bandcamp",
                Anbieter::Spotify => "Spotify",
                Anbieter::Vimeo => "Vimeo",
                Anbieter::YouTube => "YouTube",
            }
        }
        /// Kurzname für Klassen und Attribute (`einbettung-youtube`).
        pub fn schluessel(self) -> &'static str {
            match self {
                Anbieter::Bandcamp => "bandcamp",
                Anbieter::Spotify => "spotify",
                Anbieter::Vimeo => "vimeo",
                Anbieter::YouTube => "youtube",
            }
        }
        /// Wer den Dienst betreibt (für den Hinweis vor dem Laden).
        pub fn betreiber(self) -> &'static str {
            match self {
                Anbieter::Bandcamp => "Bandcamp",
                Anbieter::Spotify => "Spotify",
                Anbieter::Vimeo => "Vimeo",
                Anbieter::YouTube => "Google",
            }
        }
        /// Der einzige Ursprung, den die CSP für Rahmen dieses Anbieters erlaubt (`frame-src`).
        pub fn ursprung(self) -> &'static str {
            match self {
                Anbieter::Bandcamp => "https://bandcamp.com",
                Anbieter::Spotify => "https://open.spotify.com",
                Anbieter::Vimeo => "https://player.vimeo.com",
                Anbieter::YouTube => "https://www.youtube-nocookie.com",
            }
        }
        /// Video (Seitenverhältnis 16:9) oder Audio (feste Höhe).
        pub fn video(self) -> bool { matches!(self, Anbieter::Vimeo | Anbieter::YouTube) }
        /// `sandbox` des Rahmens: Die Player brauchen Skripte und ihren eigenen Ursprung (sonst
        /// spielen sie nicht); Links zum Anbieter öffnen in einem neuen Fenster ohne Sandbox. Keine
        /// Formulare, kein Zugriff auf das Fenster der Website, keine Navigation der Website. Ohne
        /// `allow-presentation`: WebKit kennt es nicht und meldet jeden Rahmen als Fehler.
        pub fn sandbox(self) -> &'static str {
            match self {
                Anbieter::Vimeo | Anbieter::YouTube => "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox",
                Anbieter::Bandcamp | Anbieter::Spotify => "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox",
            }
        }
        /// `allow` (Berechtigungen) des Rahmens, so knapp wie möglich.
        pub fn allow(self) -> &'static str {
            match self {
                Anbieter::YouTube => "encrypted-media; picture-in-picture; fullscreen",
                Anbieter::Vimeo => "picture-in-picture; fullscreen",
                Anbieter::Spotify => "encrypted-media",
                Anbieter::Bandcamp => "",
            }
        }
        /// `referrerpolicy`: YouTube und Vimeo prüfen, auf welcher Website ihr Player steht, und
        /// spielen ohne Angabe nicht; sie bekommen nur den Ursprung (keinen Pfad). Spotify und
        /// Bandcamp brauchen nichts.
        pub fn referrer(self) -> &'static str {
            match self {
                Anbieter::Vimeo | Anbieter::YouTube => "strict-origin-when-cross-origin",
                Anbieter::Bandcamp | Anbieter::Spotify => "no-referrer",
            }
        }
    }

    /// Eine geprüfte Einbettung: Anbieter, Adresse in fester Form und (für Audio) die Höhe des
    /// Rahmens in Pixeln.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Einbettung {
        pub anbieter: Anbieter,
        pub adresse: String,
        pub hoehe: u32,
    }

    fn id_zeichen(s: &str, laenge: std::ops::RangeInclusive<usize>, erlaubt: impl Fn(u8) -> bool) -> bool {
        laenge.contains(&s.len()) && s.bytes().all(erlaubt)
    }
    fn youtube_id(s: &str) -> bool { id_zeichen(s, 11..=11, |b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') }
    fn ziffern(s: &str, max: usize) -> bool { id_zeichen(s, 1..=max, |b| b.is_ascii_digit()) }

    /// Eine Startzeit in Sekunden aus `90`, `90s` oder `1h2m3s`.
    fn sekunden(s: &str) -> Option<u32> {
        if ziffern(s, 6) { return s.parse().ok(); }
        let mut gesamt: u32 = 0;
        let mut zahl = String::new();
        for c in s.chars() {
            if c.is_ascii_digit() {
                zahl.push(c);
                if zahl.len() > 6 { return None; }
            } else {
                let n: u32 = zahl.parse().ok()?;
                zahl.clear();
                gesamt = gesamt.checked_add(match c {
                    'h' => n.checked_mul(3600)?,
                    'm' => n.checked_mul(60)?,
                    's' => n,
                    _ => return None,
                })?;
            }
        }
        zahl.is_empty().then_some(gesamt)
    }

    /// Der Wert von `src` aus einem Einbettungscode `<iframe … src="…">`.
    fn src_aus_code(code: &str) -> Option<String> {
        let klein = code.to_ascii_lowercase();
        if !klein.starts_with("<iframe") { return None; }
        let i = klein.find(" src=")? + 5;
        let rest = &code[i..];
        let (anf, rest) = match rest.chars().next()? {
            q @ ('"' | '\'') => (q, &rest[1..]),
            _ => return None,
        };
        let ende = rest.find(anf)?;
        Some(rest[..ende].replace("&amp;", "&"))
    }

    /// Prüft eine Eingabe (Adresse oder Einbettungscode) gegen die Positivliste und liefert die
    /// Einbettung in fester Form. `None`: nicht erlaubt.
    pub fn normalisieren(roh: &str) -> Option<Einbettung> {
        let roh = roh.trim();
        let adresse = match src_aus_code(roh) {
            Some(s) => s,
            None => roh.to_string(),
        };
        let a = adresse.trim();
        if a.is_empty() || a.len() > 2000 { return None; }
        // Nur sichtbare ASCII-Zeichen: kein Leerraum, keine Steuerzeichen, keine Buchstaben aus
        // anderen Schriften, die wie lateinische aussehen.
        if !a.bytes().all(|b| b.is_ascii_graphic()) || a.contains('\\') { return None; }
        let klein = a.to_ascii_lowercase();
        let rest_klein = klein.strip_prefix("https://").or_else(|| klein.strip_prefix("http://"))?;
        let rest = &a[a.len() - rest_klein.len()..];
        let ende = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let host = rest_klein[..ende].to_string();
        if host.is_empty() || host.contains(['@', ':', '%']) || host.ends_with('.') { return None; }
        let ohne_fragment = rest[ende..].split('#').next().unwrap_or("");
        let (pfad, abfrage) = match ohne_fragment.split_once('?') {
            Some((p, q)) => (p, q),
            None => (ohne_fragment, ""),
        };
        if pfad.contains('%') || pfad.contains("..") { return None; }
        let teile: Vec<&str> = pfad.split('/').filter(|t| !t.is_empty()).collect();
        let parameter = |name: &str| abfrage.split('&').find_map(|p| p.split_once('=').filter(|(k, _)| *k == name).map(|(_, v)| v.to_string()));
        match host.as_str() {
            "youtube.com" | "www.youtube.com" | "m.youtube.com" | "youtube-nocookie.com" | "www.youtube-nocookie.com" | "youtu.be" => {
                let id = if host == "youtu.be" {
                    (teile.len() == 1).then(|| teile[0].to_string())?
                } else {
                    match teile.as_slice() {
                        ["watch"] => parameter("v")?,
                        ["embed" | "shorts" | "live" | "v", id] => id.to_string(),
                        _ => return None,
                    }
                };
                if !youtube_id(&id) { return None; }
                let start = parameter("start").or_else(|| parameter("t")).and_then(|t| sekunden(&t)).filter(|s| *s > 0);
                let mut adresse = format!("https://www.youtube-nocookie.com/embed/{id}");
                if let Some(s) = start { adresse.push_str(&format!("?start={s}")); }
                Some(Einbettung { anbieter: Anbieter::YouTube, adresse, hoehe: 0 })
            }
            "vimeo.com" | "www.vimeo.com" | "player.vimeo.com" => {
                let (id, hash) = match (host.as_str(), teile.as_slice()) {
                    ("player.vimeo.com", ["video", id]) => (id.to_string(), parameter("h")),
                    ("vimeo.com" | "www.vimeo.com", [id]) => (id.to_string(), parameter("h")),
                    ("vimeo.com" | "www.vimeo.com", [id, h]) if ziffern(id, 12) => (id.to_string(), Some(h.to_string())),
                    _ => return None,
                };
                if !ziffern(&id, 12) { return None; }
                let hash = match hash {
                    Some(h) if id_zeichen(&h, 6..=20, |b| b.is_ascii_hexdigit()) => Some(h.to_ascii_lowercase()),
                    Some(_) => return None,
                    None => None,
                };
                let adresse = match hash {
                    Some(h) => format!("https://player.vimeo.com/video/{id}?h={h}&dnt=1"),
                    None => format!("https://player.vimeo.com/video/{id}?dnt=1"),
                };
                Some(Einbettung { anbieter: Anbieter::Vimeo, adresse, hoehe: 0 })
            }
            "open.spotify.com" => {
                let mut t: &[&str] = teile.as_slice();
                if let Some(erstes) = t.first() {
                    if erstes.len() == 7 && erstes.starts_with("intl-") && erstes[5..].bytes().all(|b| b.is_ascii_lowercase()) { t = &t[1..]; }
                }
                if t.first() == Some(&"embed") { t = &t[1..]; }
                let [art, id] = t else { return None };
                if !["track", "album", "playlist", "episode", "show", "artist"].contains(art) { return None; }
                if !id_zeichen(id, 22..=22, |b| b.is_ascii_alphanumeric()) { return None; }
                let hoehe = if ["track", "episode"].contains(art) { 152 } else { 352 };
                Some(Einbettung { anbieter: Anbieter::Spotify, adresse: format!("https://open.spotify.com/embed/{art}/{id}"), hoehe })
            }
            "bandcamp.com" | "www.bandcamp.com" => {
                if teile.first().map(|x| x.to_ascii_lowercase()) != Some("embeddedplayer".into()) || !abfrage.is_empty() { return None; }
                let mut album = None;
                let mut track = None;
                let mut gross = true;
                let mut tracklist = None;
                let mut artwork = None;
                let mut bgcol = None;
                let mut linkcol = None;
                let mut transparent = false;
                let mut minimal = false;
                for t in &teile[1..] {
                    let (k, v) = t.split_once('=')?;
                    match k {
                        "album" if ziffern(v, 12) => album = Some(v.to_string()),
                        "track" if ziffern(v, 12) => track = Some(v.to_string()),
                        "size" if v == "large" || v == "small" => gross = v == "large",
                        "tracklist" if v == "true" || v == "false" => tracklist = Some(v == "true"),
                        "artwork" if ["small", "none", "big"].contains(&v) => artwork = Some(v.to_string()),
                        "bgcol" if id_zeichen(v, 6..=6, |b| b.is_ascii_hexdigit()) => bgcol = Some(v.to_ascii_lowercase()),
                        "linkcol" if id_zeichen(v, 6..=6, |b| b.is_ascii_hexdigit()) => linkcol = Some(v.to_ascii_lowercase()),
                        "transparent" if v == "true" => transparent = true,
                        "minimal" if v == "true" => minimal = true,
                        // Die Fassung des Players (`v=2`) braucht der Rahmen nicht.
                        "v" if ziffern(v, 2) => {}
                        _ => return None,
                    }
                }
                if album.is_none() && track.is_none() { return None; }
                let mut adresse = String::from("https://bandcamp.com/EmbeddedPlayer/");
                if let Some(a) = &album { adresse.push_str(&format!("album={a}/")); }
                if let Some(t) = &track { adresse.push_str(&format!("track={t}/")); }
                adresse.push_str(if gross { "size=large/" } else { "size=small/" });
                if let Some(b) = &bgcol { adresse.push_str(&format!("bgcol={b}/")); }
                if let Some(l) = &linkcol { adresse.push_str(&format!("linkcol={l}/")); }
                if let Some(t) = tracklist { adresse.push_str(&format!("tracklist={t}/")); }
                if let Some(a) = &artwork { adresse.push_str(&format!("artwork={a}/")); }
                if minimal { adresse.push_str("minimal=true/"); }
                if transparent { adresse.push_str("transparent=true/"); }
                let hoehe = if !gross {
                    42
                } else if minimal || artwork.as_deref() != Some("small") && artwork.as_deref() != Some("none") {
                    if tracklist == Some(true) && album.is_some() { 586 } else { 470 }
                } else if tracklist == Some(true) && album.is_some() {
                    336
                } else {
                    120
                };
                Some(Einbettung { anbieter: Anbieter::Bandcamp, adresse, hoehe })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::einbettung::{normalisieren, Anbieter};
    use super::*;

    #[test]
    fn einbettungen_aus_der_positivliste() {
        let yt = "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ";
        for gut in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtube.com/watch?feature=share&v=dQw4w9WgXcQ",
            "http://youtu.be/dQw4w9WgXcQ",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
            "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ",
            "https://m.youtube.com/shorts/dQw4w9WgXcQ",
            "<iframe width=\"560\" height=\"315\" src=\"https://www.youtube.com/embed/dQw4w9WgXcQ?si=abc\" title=\"YouTube video player\" allowfullscreen></iframe>",
        ] {
            let e = normalisieren(gut).unwrap_or_else(|| panic!("{gut}"));
            assert_eq!((e.anbieter, e.adresse.as_str()), (Anbieter::YouTube, yt), "{gut}");
        }
        assert_eq!(normalisieren("https://youtu.be/dQw4w9WgXcQ?t=1m30s").unwrap().adresse, format!("{yt}?start=90"));
        assert_eq!(normalisieren("https://vimeo.com/76979871").unwrap().adresse, "https://player.vimeo.com/video/76979871?dnt=1");
        assert_eq!(normalisieren("https://vimeo.com/76979871/AbCdEf1234").unwrap().adresse, "https://player.vimeo.com/video/76979871?h=abcdef1234&dnt=1");
        assert_eq!(normalisieren("https://player.vimeo.com/video/76979871?h=abcdef12&badge=0").unwrap().adresse, "https://player.vimeo.com/video/76979871?h=abcdef12&dnt=1");
        let sp = normalisieren("https://open.spotify.com/intl-de/album/4aawyAB9vmqN3uQ7FjRGTy?si=x").unwrap();
        assert_eq!((sp.anbieter, sp.adresse.as_str(), sp.hoehe), (Anbieter::Spotify, "https://open.spotify.com/embed/album/4aawyAB9vmqN3uQ7FjRGTy", 352));
        let bc = normalisieren("<iframe style=\"border: 0; width: 100%; height: 120px;\" src=\"https://bandcamp.com/EmbeddedPlayer/album=1234567890/size=large/bgcol=ffffff/linkcol=0687f5/tracklist=false/artwork=small/transparent=true/\" seamless><a href=\"https://x.bandcamp.com/album/y\">Y</a></iframe>").unwrap();
        assert_eq!(bc.adresse, "https://bandcamp.com/EmbeddedPlayer/album=1234567890/size=large/bgcol=ffffff/linkcol=0687f5/tracklist=false/artwork=small/transparent=true/");
        assert_eq!((bc.anbieter, bc.hoehe), (Anbieter::Bandcamp, 120));
        // Die feste Form bleibt fest.
        for e in [yt, "https://player.vimeo.com/video/76979871?dnt=1", &sp.adresse, &bc.adresse] {
            assert_eq!(normalisieren(e).unwrap().adresse, e);
        }
    }

    #[test]
    fn fremde_einbettungen_werden_abgelehnt() {
        for boese in [
            "javascript:alert(1)",
            "JaVaScRiPt:alert(document.cookie)",
            "data:text/html,<script>alert(1)</script>",
            "https://evil.example/embed/dQw4w9WgXcQ",
            "https://youtube.com.evil.example/watch?v=dQw4w9WgXcQ",
            "https://evil.example/?x=https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com@evil.example/watch?v=dQw4w9WgXcQ",
            "https://evil.example@www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com:8443/watch?v=dQw4w9WgXcQ",
            "https://www.y\u{043e}utube.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com./watch?v=dQw4w9WgXcQ",
            "https://www.you%74ube.com/watch?v=dQw4w9WgXcQ",
            "https://xn--yutube-wqf.com/watch?v=dQw4w9WgXcQ",
            "//www.youtube.com/embed/dQw4w9WgXcQ",
            "https:\\\\www.youtube.com/embed/dQw4w9WgXcQ",
            "https://www.youtube.com/embed/dQw4w9WgXcQ\"><script>",
            "https://www.youtube.com/embed/dQw4w9WgXc",
            "https://www.youtube.com/embed/../../evil",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ\n&x=1",
            "https://www.youtube.com/embed/dQw4w9 gXcQ",
            "https://player.vimeo.com/video/abc",
            "https://open.spotify.com/user/xyz",
            "https://bandcamp.com/EmbeddedPlayer/album=123/onload=alert(1)/",
            "https://artist.bandcamp.com/album/name",
            "<iframe src=\"https://evil.example/\"></iframe>",
            "<script src=\"https://www.youtube.com/embed/dQw4w9WgXcQ\"></script>",
            "ftp://www.youtube.com/embed/dQw4w9WgXcQ",
            "",
        ] {
            assert_eq!(normalisieren(boese), None, "{boese:?}");
        }
    }

    #[test]
    fn links_sind_begrenzt() {
        assert_eq!(link_pruefen(" https://beispiel.example.org/a?b=1#c ").as_deref(), Some("https://beispiel.example.org/a?b=1#c"));
        assert_eq!(link_pruefen("HTTP://Beispiel.example.org/Pfad").as_deref(), Some("http://beispiel.example.org/Pfad"));
        assert_eq!(link_pruefen("/kontakt").as_deref(), Some("/kontakt"));
        assert_eq!(link_pruefen("").as_deref(), Some(""));
        for boese in ["javascript:alert(1)", "data:text/html,x", "//evil.example", "/\\evil.example", "/a//b", "https://a@evil.example", "https://evil.example:x", "https://", "https://exa mple.org", "mailto:a@b.c", "ftp://x.example", "https://b\u{0430}d.example", "https://evil.example\\@a"] {
            assert_eq!(link_pruefen(boese), None, "{boese}");
        }
    }

    #[test]
    fn galerie_und_links_werden_geprueft() {
        let id = Uuid::new_v4();
        let mut d = json!({ "spalten": 3, "bilder": [{ "medien": id.to_string(), "alt": " Hof\nam Abend ", "unterschrift": "", "fremd": 1 }] }).as_object().unwrap().clone();
        daten_pruefen("b1", "galerie", &mut d).unwrap();
        assert_eq!(Value::Object(d.clone()), json!({ "spalten": 3, "bilder": [{ "medien": id.to_string(), "alt": "Hof am Abend" }] }));
        assert_eq!(sammlung_medien(&Value::Object(d)), vec![id]);
        for falsch in [json!({ "spalten": 4 }), json!({ "bilder": [{ "medien": "x" }] }), json!({ "bilder": "x" })] {
            let mut d = falsch.as_object().unwrap().clone();
            assert_eq!(daten_pruefen("b1", "galerie", &mut d).unwrap_err().code, "ungueltig");
        }
        let mut d = json!({ "adresse": "https://youtu.be/dQw4w9WgXcQ", "titel": "Ein Lied", "html": "<b>" }).as_object().unwrap().clone();
        daten_pruefen("b2", "einbettung", &mut d).unwrap();
        assert_eq!(Value::Object(d), json!({ "adresse": "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ", "titel": "Ein Lied" }));
        let mut d = json!({ "adresse": "https://evil.example/" }).as_object().unwrap().clone();
        let f = daten_pruefen("b2", "einbettung", &mut d).unwrap_err();
        assert_eq!((f.code, f.details.unwrap()["block"].as_str()), ("ungueltig", Some("b2")));
        let mut d = json!({ "links": [{ "beschriftung": "Bandcamp", "adresse": "https://beispiel.example.org" }, { "beschriftung": "", "adresse": "" }] }).as_object().unwrap().clone();
        daten_pruefen("b3", "links", &mut d).unwrap();
        let mut d = json!({ "links": [{ "beschriftung": "X", "adresse": "javascript:alert(1)" }] }).as_object().unwrap().clone();
        assert!(daten_pruefen("b3", "links", &mut d).is_err());
        // Das Ziel des Knopfs: eigene Pfade, http(s) und mailto, sonst 422.
        for (roh, gut) in [("/kontakt", Some("/kontakt")), (" HTTPS://Beispiel.example.org/A ", Some("https://beispiel.example.org/A")), ("MAILTO:alex@example.org", Some("mailto:alex@example.org")), ("", Some(""))] {
            let mut d = json!({ "cta": "Los", "link": roh }).as_object().unwrap().clone();
            daten_pruefen("b4", "aufruf", &mut d).unwrap();
            assert_eq!(d["link"].as_str(), gut, "{roh}");
        }
        for roh in ["javascript:alert(1)", "data:text/html,x", "//fremd.example", "mailto:ohne-at", "mailto:a@b.example\"><script>", "vbscript:x"] {
            let mut d = json!({ "link": roh }).as_object().unwrap().clone();
            assert!(daten_pruefen("b4", "aufmacher", &mut d).is_err(), "{roh}");
        }
        assert!(daten_pruefen("b4", "aufruf", &mut json!({ "link": 3 }).as_object().unwrap().clone()).is_err());
    }

    #[test]
    fn angaben_werden_bereinigt() {
        let a = angaben_pruefen(&[Angabe { bezeichnung: " Auftrag\ngeber ".into(), wert: " Stadt\u{0}werke ".into() }, Angabe::default()]).unwrap();
        assert_eq!(a, vec![Angabe { bezeichnung: "Auftrag geber".into(), wert: "Stadtwerke".into() }]);
        assert!(angaben_pruefen(&vec![Angabe { bezeichnung: "a".into(), wert: "b".into() }; MAX_ANGABEN + 1]).is_err());
        assert!(angaben_pruefen(&[Angabe { bezeichnung: "a".repeat(81), wert: String::new() }]).is_err());
    }
}
