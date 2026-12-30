//! Eigenes Design der Website und Gestaltung der Abschnitte einer Seite (Website-Baukasten).
//!
//! **Eigenes Design** (`website.design`, gehört zum Entwurf und zur Veröffentlichung): sieben
//! geschlossene Angaben, die über jedem Theme liegen. Die erste Angabe jeder Liste ist die
//! Vorgabe; mit allen Vorgaben sieht die Website genau so aus wie ohne Design (gleiches HTML,
//! gleicher Seitenstil). Jede andere Angabe wird eine Klasse am `<body>` (`d-<schlüssel>-<wert>`),
//! deren Regeln fest in `themes/basis.css` stehen, die der beiden Schriften im Katalog
//! ([`schriften`]): Der Seitenstil (`website-<sha>.css`) behält so seine enge Grammatik aus
//! geprüften Farben und Bildregeln, und kein Wert aus der Datenbank gelangt als CSS in die Website.
//!
//! Bis 1.0.2 gab es statt der zwei Schriften eine Angabe `schrift` mit drei festen Paaren. Sie steht
//! noch in gespeicherten Entwürfen und Ständen; [`Design::aus_json`] liest sie als die
//! entsprechenden zwei Schriften ([`FRUEHERE_SCHRIFT`]).
//!
//! **Gestaltung eines Abschnitts** (`daten.gestaltung` der Bausteine in [`GESTALTBAR`]):
//! Hintergrund, Breite, Abstand und Ausrichtung, ebenfalls geschlossen. Auf Seiten werden andere
//! als die Vorgaben Klassen am `<section>` (`g-hg-…`, `g-br-…`, `g-ab-…`, `g-au-…`); in Beiträgen
//! und im Feed gilt sie nicht, denn dort stehen die Bausteine in der Lesespalte des Texts.

use super::schriften;
use crate::fehler::{Ergebnis, Fehler};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Map, Value};

/// Die Angaben des Designs mit festen Werten, die Vorgabe jeweils zuerst. Die beiden Schriften
/// kommen dazu; ihre Werte nennt der Katalog ([`schriften`]).
pub const DESIGN: [(&str, &[&str]); 5] = [
    ("ecken", &["theme", "eckig", "sanft", "rund"]),
    ("knoepfe", &["theme", "gefuellt", "umrandet", "pille"]),
    ("abstand", &["normal", "kompakt", "grosszuegig"]),
    ("breite", &["normal", "schmal", "breit"]),
    ("kopf", &["standard", "mitte", "gestapelt"]),
];

/// Alle Schlüssel des Designs, die Schriften zuerst, dann wie [`DESIGN`]. Jedes Theme unterstützt
/// alle (`themes::ThemeDefinition::design`).
pub const SCHLUESSEL: [&str; 7] = ["kopfschrift", "textschrift", "ecken", "knoepfe", "abstand", "breite", "kopf"];

/// Die Angabe `schrift` bis 1.0.2: ihr Wert, die Schrift der Überschriften und die des Texts.
const FRUEHERE_SCHRIFT: [(&str, &str, &str); 3] =
    [("klassisch", schriften::GRUNDLAGE, schriften::SYSTEM), ("modern", schriften::SYSTEM, schriften::SYSTEM), ("buch", schriften::GRUNDLAGE, schriften::GRUNDLAGE)];

/// Das eigene Design. Immer vollständig; [`Design::aus_json`] liest nachsichtig (unbekannte Werte
/// als Vorgabe), [`Design::aendern`] prüft streng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Design {
    /// Schrift der Überschriften: `theme`, `system` oder eine Kennung aus dem Katalog.
    pub kopfschrift: String,
    /// Schrift des Texts, ebenso; ohne die Schriften nur für Überschriften.
    pub textschrift: String,
    pub ecken: String,
    pub knoepfe: String,
    pub abstand: String,
    pub breite: String,
    pub kopf: String,
}

impl Default for Design {
    fn default() -> Self {
        let v = |k: &str| vorgabe(k).to_string();
        Design { kopfschrift: v("kopfschrift"), textschrift: v("textschrift"), ecken: v("ecken"), knoepfe: v("knoepfe"), abstand: v("abstand"), breite: v("breite"), kopf: v("kopf") }
    }
}

fn werte(schluessel: &str) -> &'static [&'static str] { DESIGN.iter().find(|(k, _)| *k == schluessel).map_or(&[], |(_, w)| *w) }

/// Der Wert, mit dem eine Angabe beim Theme bleibt.
fn vorgabe(schluessel: &str) -> &'static str { werte(schluessel).first().copied().unwrap_or(schriften::THEME) }

/// Gehört der Wert zur geschlossenen Liste dieser Angabe?
fn erlaubt(schluessel: &str, wert: &str) -> bool {
    match schluessel {
        "kopfschrift" => schriften::fuer_kopf(wert),
        "textschrift" => schriften::fuer_text(wert),
        _ => werte(schluessel).contains(&wert),
    }
}

impl Design {
    fn feld_mut(&mut self, k: &str) -> Option<&mut String> {
        Some(match k {
            "kopfschrift" => &mut self.kopfschrift,
            "textschrift" => &mut self.textschrift,
            "ecken" => &mut self.ecken,
            "knoepfe" => &mut self.knoepfe,
            "abstand" => &mut self.abstand,
            "breite" => &mut self.breite,
            "kopf" => &mut self.kopf,
            _ => return None,
        })
    }

    /// Der Wert zu einem Schlüssel aus [`SCHLUESSEL`].
    pub fn wert(&self, k: &str) -> &str {
        match k {
            "kopfschrift" => &self.kopfschrift,
            "textschrift" => &self.textschrift,
            "ecken" => &self.ecken,
            "knoepfe" => &self.knoepfe,
            "abstand" => &self.abstand,
            "breite" => &self.breite,
            "kopf" => &self.kopf,
            _ => "",
        }
    }

    /// Alles wie vorgegeben (dann fehlt das Design im gespeicherten Stand).
    pub fn ist_standard(&self) -> bool { *self == Design::default() }

    /// Aus gespeichertem JSON (Spalte `website.design`, Stand): bekannte Werte, sonst die Vorgabe.
    pub fn aus_json(v: &Value) -> Design {
        let mut d = Design::default();
        if let Some((_, kopf, text)) = v.get("schrift").and_then(Value::as_str).and_then(|s| FRUEHERE_SCHRIFT.iter().find(|x| x.0 == s)) {
            (d.kopfschrift, d.textschrift) = (kopf.to_string(), text.to_string());
        }
        for k in SCHLUESSEL {
            if let Some(s) = v.get(k).and_then(Value::as_str).filter(|s| erlaubt(k, s)) {
                if let Some(f) = d.feld_mut(k) { *f = s.to_string(); }
            }
        }
        d
    }

    /// Übernimmt die Angaben aus `eingabe` (ein Objekt mit einem Teil der Schlüssel; `null` setzt
    /// die Vorgabe). Ein unbekannter Schlüssel oder Wert ist 422 `ungueltig` mit `details.feld`.
    pub fn aendern(&self, eingabe: &Value) -> Ergebnis<Design> {
        let Some(o) = eingabe.as_object() else {
            return Err(Fehler::ungueltig("Das Design hat nicht die erwartete Form.").mit_details(json!({ "feld": "design" })));
        };
        let mut neu = self.clone();
        for (k, v) in o {
            if !SCHLUESSEL.contains(&k.as_str()) {
                return Err(Fehler::ungueltig(format!("Das Design kennt die Angabe „{}“ nicht.", kurz(k))).mit_details(json!({ "feld": k })));
            }
            let wert = match v {
                Value::Null => vorgabe(k),
                Value::String(s) if erlaubt(k, s) => s.as_str(),
                _ => return Err(Fehler::ungueltig(format!("Diese Angabe ist für „{k}“ nicht möglich.")).mit_details(json!({ "feld": k }))),
            };
            if let Some(f) = neu.feld_mut(k) { *f = wert.to_string(); }
        }
        Ok(neu)
    }

    /// Die Klassen am `<body>` für alle Angaben außer den Vorgaben, etwa `d-ecken-rund`.
    pub fn klassen(&self) -> String {
        let mut aus = String::new();
        for k in SCHLUESSEL {
            let v = self.wert(k);
            // Nur Werte der geschlossenen Liste; der Stand kommt aus der Datenbank.
            if v != vorgabe(k) && erlaubt(k, v) {
                aus.push_str(" d-");
                aus.push_str(k);
                aus.push('-');
                aus.push_str(v);
            }
        }
        aus
    }
}

impl<'de> Deserialize<'de> for Design {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> { Ok(Design::aus_json(&Value::deserialize(d)?)) }
}

fn kurz(s: &str) -> String { s.chars().take(40).collect() }

// ------------------------------------------------------------ Gestaltung der Abschnitte

/// Bausteine mit eigenem Abschnitt, die eine Gestaltung tragen können.
pub const GESTALTBAR: [&str; 17] = [
    "aufmacher", "aufruf", "textliste", "kontaktformular", "karten", "galerie", "bild_text", "abbildung", "spalten", "zitat", "kennzahlen", "zeitleiste",
    "fragen", "abschnitt", "stimmen", "personen", "angebote",
];

/// Die Angaben der Gestaltung mit Kürzel der Klasse und Werten, die Vorgabe jeweils zuerst.
pub const GESTALTUNG: [(&str, &str, &[&str]); 4] = [
    ("hintergrund", "hg", &["keiner", "sanft", "akzent", "dunkel"]),
    ("breite", "br", &["normal", "schmal", "breit", "voll"]),
    ("abstand", "ab", &["normal", "klein", "gross"]),
    ("ausrichtung", "au", &["links", "mitte"]),
];

/// Prüft `daten.gestaltung` eines Bausteins: fehlt oder `null` ist erlaubt; sonst ein Objekt mit
/// bekannten Schlüsseln und Werten. Liefert die Gestaltung ohne Vorgaben (`None`: nichts davon
/// weicht ab) oder den Fehlertext.
pub fn gestaltung_pruefen(v: &Value) -> Result<Option<Value>, String> {
    let o = match v {
        Value::Null => return Ok(None),
        Value::Object(o) => o,
        _ => return Err("Die Gestaltung des Abschnitts hat nicht die erwartete Form.".into()),
    };
    let mut aus = Map::new();
    for (k, wert) in o {
        let Some((_, _, erlaubt)) = GESTALTUNG.iter().find(|(n, _, _)| n == k) else {
            return Err(format!("Die Gestaltung kennt die Angabe „{}“ nicht.", kurz(k)));
        };
        match wert {
            Value::Null => {}
            Value::String(s) if erlaubt.contains(&s.as_str()) => {
                if s != erlaubt[0] { aus.insert(k.clone(), json!(s)); }
            }
            _ => return Err(format!("Diese Angabe ist für „{k}“ nicht möglich.")),
        }
    }
    Ok((!aus.is_empty()).then_some(Value::Object(aus)))
}

/// Die Klassen der Gestaltung (`daten.gestaltung`) für das `<section>` eines Abschnitts, jede mit
/// einem Leerzeichen davor; nur bekannte Werte, die von der Vorgabe abweichen.
pub fn gestaltung_klassen(art: &str, daten: &Value) -> String {
    let mut aus = String::new();
    if !GESTALTBAR.contains(&art) { return aus; }
    let Some(g) = daten.get("gestaltung").filter(|g| g.is_object()) else { return aus };
    for (k, kuerzel, erlaubt) in GESTALTUNG {
        if let Some(v) = g.get(k).and_then(Value::as_str).filter(|v| *v != erlaubt[0] && erlaubt.contains(v)) {
            aus.push_str(" g-");
            aus.push_str(kuerzel);
            aus.push('-');
            aus.push_str(v);
        }
    }
    aus
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vorgaben_und_klassen() {
        let d = Design::default();
        assert!(d.ist_standard() && d.klassen().is_empty());
        assert_eq!(serde_json::to_value(&d).unwrap(), json!({ "kopfschrift": "theme", "textschrift": "theme", "ecken": "theme", "knoepfe": "theme", "abstand": "normal", "breite": "normal", "kopf": "standard" }));
        let n = d.aendern(&json!({ "kopfschrift": "fraunces", "textschrift": "inter", "kopf": "mitte" })).unwrap();
        assert_eq!(n.klassen(), " d-kopfschrift-fraunces d-textschrift-inter d-kopf-mitte");
        assert_eq!(n.aendern(&json!({ "kopfschrift": null })).unwrap().kopfschrift, "theme");
        for (k, w) in DESIGN { assert_eq!(Design::default().wert(k), w[0]); }
        assert_eq!(SCHLUESSEL[2..].to_vec(), DESIGN.iter().map(|(k, _)| *k).collect::<Vec<_>>());
    }

    /// Entwürfe und Stände bis 1.0.2 behalten ihr Aussehen.
    #[test]
    fn fruehere_schrift_wird_uebersetzt() {
        let d = |v: Value| { let d = Design::aus_json(&v); (d.kopfschrift, d.textschrift, d.ecken) };
        let s = |k: &str, t: &str, e: &str| (k.to_string(), t.to_string(), e.to_string());
        assert_eq!(d(json!({ "schrift": "klassisch", "ecken": "rund" })), s("source-serif-4", "system", "rund"));
        assert_eq!(d(json!({ "schrift": "modern" })), s("system", "system", "theme"));
        assert_eq!(d(json!({ "schrift": "buch" })), s("source-serif-4", "source-serif-4", "theme"));
        assert_eq!(d(json!({ "schrift": "theme" })), s("theme", "theme", "theme"));
        assert!(Design::default().aendern(&json!({ "schrift": "modern" })).is_err(), "neu gespeichert wird sie nicht mehr");
    }

    #[test]
    fn streng_beim_aendern_nachsichtig_beim_lesen() {
        let d = Design::default();
        for falsch in [json!({ "farbe": "rot" }), json!({ "kopfschrift": "comic" }), json!({ "textschrift": "playfair" }), json!({ "ecken": 3 }), json!([]), json!("modern")] {
            let f = d.aendern(&falsch).unwrap_err();
            assert_eq!(f.code, "ungueltig", "{falsch}");
            assert!(f.details.as_ref().and_then(|x| x.get("feld")).is_some(), "{falsch}");
        }
        assert_eq!(d.aendern(&json!({ "farbe": "rot" })).unwrap_err().details, Some(json!({ "feld": "farbe" })));
        let gelesen: Design = serde_json::from_value(json!({ "kopfschrift": "}body{x", "schrift": "x", "ecken": "rund", "fremd": 1 })).unwrap();
        assert_eq!(gelesen.klassen(), " d-ecken-rund");
        let leer: Design = serde_json::from_value(json!(null)).unwrap();
        assert!(leer.ist_standard());
    }

    #[test]
    fn gestaltung_geschlossen() {
        assert_eq!(gestaltung_pruefen(&json!({ "hintergrund": "keiner", "breite": "normal" })).unwrap(), None);
        assert_eq!(gestaltung_pruefen(&json!({ "hintergrund": "dunkel", "ausrichtung": "mitte", "abstand": null })).unwrap(), Some(json!({ "hintergrund": "dunkel", "ausrichtung": "mitte" })));
        for falsch in [json!({ "farbe": "rot" }), json!({ "breite": "riesig" }), json!({ "abstand": 2 }), json!("sanft")] {
            assert!(gestaltung_pruefen(&falsch).is_err(), "{falsch}");
        }
        let d = json!({ "gestaltung": { "hintergrund": "sanft", "breite": "voll", "abstand": "gross", "ausrichtung": "mitte" } });
        assert_eq!(gestaltung_klassen("karten", &d), " g-hg-sanft g-br-voll g-ab-gross g-au-mitte");
        assert_eq!(gestaltung_klassen("absatz", &d), "");
        assert_eq!(gestaltung_klassen("karten", &json!({ "gestaltung": { "hintergrund": "\"><script>", "breite": "normal" } })), "");
    }
}
