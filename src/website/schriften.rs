//! Die Schriften, die ein Betreiber für seine Website wählen kann (Website › Aussehen › Farben und
//! Schrift, `design::Design::kopfschrift` und `textschrift`).
//!
//! **Nichts kommt von fremden Servern.** Die Dateien liegen bei Publisher
//! (`oberflaeche/gemeinsam/schriften/`, geholt von `werkzeuge/schriften-holen.py`) und gehen von
//! dort mit der Website auf den Webspace, nur die gewählten. Weder Publisher noch der Browser eines
//! Besuchers fragt je Google Fonts oder einen anderen Dienst (AGENTS.md, Sicherheitsregeln 3).
//!
//! **Der Katalog ist geschlossen** (`katalog.json`, im Programm eingebaut). Gespeichert wird nur die
//! Kennung; Namen, Dateien und Regeln kommen ausschließlich aus ihm. So gelangt kein Wert aus der
//! Datenbank als CSS in die Website.
//!
//! Weicht das Design von den Schriften des Themes ab, bekommt jede Seite ein weiteres Stylesheet
//! (`theme/schriften-<sha256>.css`, [`stil`]): die `@font-face`-Regeln der gewählten Schriften und die
//! Regeln, die sie einsetzen, davor als Kommentar die Urhebervermerke und der Lizenztext. Den verlangt
//! die SIL Open Font License bei jeder Weitergabe, und der Webspace ist eine. Ohne Wahl gibt es die
//! Datei nicht.

use super::design::Design;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::sync::OnceLock;

/// Die Vorgabe: die Schrift, die das Theme mitbringt.
pub const THEME: &str = "theme";
/// Die Schrift des Geräts, ganz ohne Datei.
pub const SYSTEM: &str = "system";
/// Liegt der Grundlage aller Themes bei (`basis.css`) und braucht keine eigenen Regeln.
pub const GRUNDLAGE: &str = "source-serif-4";

const ERSATZ_SANS: &str = "system-ui, -apple-system, \"Segoe UI\", Roboto, \"Helvetica Neue\", Arial, sans-serif";
const ERSATZ_SERIF: &str = "Georgia, \"Times New Roman\", serif";
/// Ein Lizenztext des Katalogs; ab [`LIZENZ_AB`] ist er bei allen Schriften derselbe.
const LIZENZ: &str = include_str!("../../oberflaeche/gemeinsam/schriften/LIZENZ-inter.txt");
const LIZENZ_AB: &str = "SIL OPEN FONT LICENSE Version 1.1";
/// Was in jedem Theme in der Schrift der Überschriften steht. Sentimental bindet manche davon an die
/// Schrift des Texts, andere Themes an gar keine; hier gilt die Wahl für alle gleich.
const UEBERSCHRIFTEN: &str = ":is(h1, h2, h3, h4, .marke, .sf-wortmarke, .karte-titel, .teaser-titel):not(.begriffe-titel)";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Art {
    Sans,
    Serif,
    /// Mit eigenem Charakter: nur für Überschriften, im Text schlecht lesbar oder ohne echte Kursive.
    Titel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ersatz {
    Sans,
    Serif,
}

#[derive(Debug, Deserialize)]
struct Bereiche {
    #[serde(rename = "latin-ext")]
    latin_ext: String,
    latin: String,
}

/// Eine Schrift aus `katalog.json`.
#[derive(Debug, Deserialize)]
pub struct Schrift {
    pub id: String,
    pub name: String,
    pub art: Art,
    pub ersatz: Ersatz,
    /// Der Teil des Dateinamens: `wght` oder `opsz` (mit optischen Größen).
    achse: String,
    /// `size-adjust` in Prozent: gleicht Schriften mit kleinen Kleinbuchstaben aus.
    groesse: u16,
    gewicht: [u16; 2],
    kursiv: bool,
    /// Der Urhebervermerk aus dem Lizenztext.
    lizenz: String,
    bereiche: Bereiche,
}

/// Alle Schriften des Katalogs (ohne die des Themes, die des Geräts und [`GRUNDLAGE`]).
pub fn katalog() -> &'static [Schrift] {
    static K: OnceLock<Vec<Schrift>> = OnceLock::new();
    K.get_or_init(|| serde_json::from_str(include_str!("../../oberflaeche/gemeinsam/schriften/katalog.json")).unwrap_or_default())
}

fn finden(id: &str) -> Option<&'static Schrift> { katalog().iter().find(|s| s.id == id) }

/// Darf diese Kennung für die Überschriften stehen?
pub fn fuer_kopf(id: &str) -> bool { matches!(id, THEME | SYSTEM | GRUNDLAGE) || finden(id).is_some() }

/// Darf diese Kennung für den Text stehen?
pub fn fuer_text(id: &str) -> bool { matches!(id, THEME | SYSTEM | GRUNDLAGE) || finden(id).is_some_and(|s| s.art != Art::Titel) }

/// Die wählbaren Schriften für die Oberfläche (`website_lesen.schriften`): `[{id, name, art, ersatz}]`.
/// „Wie im Theme“ und die Schrift des Geräts nennt die Oberfläche selbst.
pub fn fuer_oberflaeche() -> Value {
    let art = |a: Art| match a { Art::Sans => "sans", Art::Serif => "serif", Art::Titel => "titel" };
    let grundlage = json!({ "id": GRUNDLAGE, "name": "Source Serif 4", "art": "serif", "ersatz": "serif" });
    Value::Array(std::iter::once(grundlage).chain(katalog().iter().map(|s| json!({ "id": s.id, "name": s.name, "art": art(s.art), "ersatz": if s.ersatz == Ersatz::Serif { "serif" } else { "sans" } }))).collect())
}

/// Der Wert für `font-family` und ob es eine Schrift ohne Serifen für jede Größe ist.
fn familie(id: &str) -> Option<(String, bool)> {
    match id {
        SYSTEM => Some((ERSATZ_SANS.to_string(), true)),
        GRUNDLAGE => Some((format!("\"Source Serif 4\", {ERSATZ_SERIF}"), false)),
        _ => finden(id).map(|s| (format!("\"{}\", {}", s.name, if s.ersatz == Ersatz::Serif { ERSATZ_SERIF } else { ERSATZ_SANS }), s.art == Art::Sans)),
    }
}

impl Schrift {
    /// Die `@font-face`-Regeln mit den Dateien unter `ordner`. Der Browser lädt nur, was die Seite
    /// braucht: je Lage und Zeichenbereich eine Datei.
    fn regeln(&self, ordner: &str) -> String {
        let mut aus = String::new();
        let groesse = if self.groesse == 100 { String::new() } else { format!(" size-adjust: {}%;", self.groesse) };
        for lage in ["normal", "italic"] {
            if lage == "italic" && !self.kursiv { continue; }
            for (teil, bereich) in [("latin-ext", &self.bereiche.latin_ext), ("latin", &self.bereiche.latin)] {
                let _ = writeln!(
                    aus,
                    "@font-face {{ font-family: \"{}\"; font-style: {lage}; font-display: swap; font-weight: {} {};{groesse} src: url(\"{ordner}{}-{teil}-{}-{lage}.woff2\") format(\"woff2\"); unicode-range: {bereich}; }}",
                    self.name, self.gewicht[0], self.gewicht[1], self.id, self.achse
                );
            }
        }
        aus
    }
}

/// Das Stylesheet der gewählten Schriften, `None`, wenn alles beim Theme bleibt. Es lädt nach dem
/// Theme; die Klassen am `<body>` (`Design::klassen`) machen seine Regeln stärker als dessen.
pub fn stil(d: &Design) -> Option<String> {
    let (kopf, text) = (familie(&d.kopfschrift), familie(&d.textschrift));
    if kopf.is_none() && text.is_none() { return None; }
    let mut dateien: Vec<&Schrift> = [&d.kopfschrift, &d.textschrift].into_iter().filter_map(|id| finden(id)).collect();
    dateien.dedup_by(|a, b| a.id == b.id);
    let mut aus = String::from("/* Schriften dieser Website. Sie liegen auf diesem Webspace; nichts lädt von fremden Servern.\n");
    for s in &dateien { let _ = writeln!(aus, " * {}: {}", s.name, s.lizenz); }
    if !dateien.is_empty() { let _ = write!(aus, "\n{}", &LIZENZ[LIZENZ.find(LIZENZ_AB).unwrap_or(0)..]); }
    aus.push_str(" */\n");
    for s in &dateien { aus.push_str(&s.regeln("/theme/schriften/")); }
    if let Some((f, _)) = &kopf {
        let k = format!("body.d-kopfschrift-{}", d.kopfschrift);
        let _ = writeln!(aus, "{k} {{ --t-kopf-schrift: {f}; }}\n{k} {UEBERSCHRIFTEN} {{ font-family: var(--t-kopf-schrift); }}");
    }
    if let Some((f, _)) = &text {
        // Nicht über --t-schrift: Daran hängen in manchen Themes auch die Überschriften, und die bleiben
        // ohne eigene Wahl beim Theme.
        let _ = writeln!(aus, "body.d-textschrift-{} {{ font-family: {f}; }}", d.textschrift);
    }
    // Kleine Beschriftungen, Knöpfe und Angaben setzt Sentimental ohne Serifen (--sf-ui). Bringt die
    // Wahl eine solche Schrift mit, nimmt es sie; sonst bliebe dort eine dritte Schrift stehen.
    if let Some((f, _)) = [&text, &kopf].into_iter().flatten().find(|(_, sans)| *sans) {
        let _ = writeln!(aus, "body.theme-sentimental {{ --sf-ui: {f}; }}");
    }
    Some(aus)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::Path;

    fn design(kopf: &str, text: &str) -> Design { Design { kopfschrift: kopf.into(), textschrift: text.into(), ..Design::default() } }

    #[test]
    fn katalog_ist_vollstaendig_und_sicher() {
        let ordner = Path::new(env!("CARGO_MANIFEST_DIR")).join("oberflaeche/gemeinsam/schriften");
        assert!(katalog().len() >= 20, "Katalog gelesen: {}", katalog().len());
        let namen: BTreeSet<&str> = katalog().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(namen.len(), katalog().len());
        for s in katalog() {
            assert!(s.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'), "{}", s.id);
            assert!(s.name.chars().all(|c| c.is_ascii_alphanumeric() || c == ' '), "{}", s.name);
            assert!(![THEME, SYSTEM, GRUNDLAGE].contains(&s.id.as_str()));
            for b in [&s.bereiche.latin, &s.bereiche.latin_ext] { assert!(b.chars().all(|c| c.is_ascii_hexdigit() || "U+-, ".contains(c)), "{}: {b}", s.id); }
            assert!(!s.lizenz.contains("*/") && s.lizenz.starts_with("Copyright"), "{}", s.lizenz);
            // Im Text braucht es eine echte Kursive.
            assert!(s.kursiv || s.art == Art::Titel, "{}", s.id);
            // Nur OFL ohne „Reserved Font Name“ (werkzeuge/schriften-holen.py).
            let lizenz = std::fs::read_to_string(ordner.join(format!("LIZENZ-{}.txt", s.id))).unwrap();
            let text = |l: &str| l[l.find(LIZENZ_AB).unwrap()..].split_whitespace().filter(|w| !w.starts_with("---")).map(String::from).collect::<Vec<_>>();
            assert_eq!(text(&lizenz), text(LIZENZ), "{}", s.id);
            assert!(lizenz.starts_with(&s.lizenz) && !lizenz.contains("*/"), "{}", s.id);
            assert!(!s.lizenz.to_lowercase().contains("reserved font name"), "{}", s.id);
            for datei in s.regeln("").split("url(\"").skip(1).filter_map(|r| r.split('"').next()) {
                let b = std::fs::read(ordner.join(datei)).unwrap_or_else(|e| panic!("{datei}: {e}"));
                assert_eq!(&b[..4], b"wOF2", "{datei}");
            }
        }
    }

    /// Die Oberfläche zeigt dieselben Schriften wie die Website (`stil/schriften.css`, erzeugt).
    #[test]
    fn oberflaeche_und_website_haben_dieselben_regeln() {
        let css = include_str!("../../oberflaeche/gemeinsam/stil/schriften.css").replace("\r\n", "\n");
        let regeln: String = katalog().iter().map(|s| s.regeln("/admin/gemeinsam/schriften/")).collect();
        let ab = css.find("@font-face").unwrap();
        assert!(css[ab..] == regeln, "schriften.css ist veraltet: python3 -I werkzeuge/schriften-holen.py");
    }

    #[test]
    fn nur_gewaehlte_schriften_und_nichts_fremdes() {
        assert_eq!(stil(&Design::default()), None);
        let css = stil(&design("fraunces", "dm-sans")).unwrap();
        assert!(css.contains("font-family: \"Fraunces\"") && css.contains("font-family: \"DM Sans\"") && !css.contains("\"Inter\""));
        assert!(css.contains("The Fraunces Project Authors") && css.contains("PERMISSION & CONDITIONS") && css.contains("OTHER DEALINGS IN THE FONT SOFTWARE."));
        assert!(css.contains("body.d-kopfschrift-fraunces { --t-kopf-schrift: \"Fraunces\", Georgia, \"Times New Roman\", serif; }"));
        assert!(css.contains("body.d-textschrift-dm-sans { font-family: \"DM Sans\", system-ui,"));
        assert!(css.contains("--sf-ui: \"DM Sans\""));
        // Jede Datei liegt auf dem Webspace.
        for ziel in css.split("url(").skip(1) { assert!(ziel.starts_with("\"/theme/schriften/"), "{ziel}"); }
        assert!(!css.contains("googleapis") && !css.contains("gstatic"));
        // Dieselbe Schrift zweimal gewählt: ihre Regeln nur einmal.
        assert_eq!(stil(&design("inter", "inter")).unwrap().matches("@font-face").count(), 4);
    }

    #[test]
    fn schrift_des_geraets_und_grundlage_brauchen_keine_datei() {
        for (kopf, text) in [("system", "system"), ("source-serif-4", "theme"), ("theme", "source-serif-4")] {
            let css = stil(&design(kopf, text)).unwrap();
            assert!(!css.contains("@font-face") && !css.contains("url(") && !css.contains("OPEN FONT LICENSE"), "{css}");
        }
        // Eine Serife im Text lässt kleine Beschriftungen beim Theme.
        assert!(!stil(&design("theme", "literata")).unwrap().contains("--sf-ui"));
    }

    #[test]
    fn schriften_fuer_ueberschriften_nicht_im_text() {
        assert!(fuer_kopf("playfair") && !fuer_text("playfair"));
        for id in ["theme", "system", "source-serif-4", "inter", "literata"] { assert!(fuer_kopf(id) && fuer_text(id), "{id}"); }
        for falsch in ["", "Inter", "comic-sans", "}body{x", "../inter"] { assert!(!fuer_kopf(falsch) && !fuer_text(falsch), "{falsch}"); }
        let v = fuer_oberflaeche();
        assert_eq!(v[0], json!({ "id": "source-serif-4", "name": "Source Serif 4", "art": "serif", "ersatz": "serif" }));
        assert_eq!(v.as_array().unwrap().len(), katalog().len() + 1);
    }
}
