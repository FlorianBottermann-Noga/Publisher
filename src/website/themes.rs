//! Die Themes der Website als feste Beschreibung: je Theme die technische Kennung, der sichtbare
//! Name, der Schlüssel seiner Beschreibung in der Oberfläche, sein Renderer und sein Stylesheet.
//!
//! **Sechs kuratierte Themes** (docs/VEREINFACHUNG.md, Etappe 3, V3/E30): Sentimental, Linie, Satz
//! und Fluss, je mit einem Aussehen, und ab 1.0.0 Atelier und Portfolio für Bilder und Kunst. Blatt,
//! Raster, Folio, Panorama und das frühere Atelier entfielen nach der Bildmatrix samt ihren
//! Renderern und Skripten; nach E7 gibt es keine veröffentlichten Websites, deren Aussehen ein
//! Update schützen müsste. Das neue Atelier ist nur ein Stylesheet auf dem gemeinsamen Aufbau. Gespeichert (Entwurf `website.theme`, jede
//! Veröffentlichung) wird nur die Kennung. Unbekannte Kennungen, auch die der entfallenen Themes,
//! zeichnet die Website im Standard-Theme (`wirksam`); Migration 0011 stellt den Entwurf um.
//! Die Spalten `website.gestaltung` und `theme_optionen` bleiben ungelesen. Gemeinsam sind allen
//! Themes `basis.css` und `basis.js`; kein Theme bringt ein eigenes Skript mit.
//!
//! Benutzerwerte erreichen hier nichts: Die Kennung wird nur gegen diese Liste verglichen; Pfade,
//! Dateinamen und Klassen kommen ausschließlich aus ihr.

use serde_json::{json, Value};

/// Wie ein Theme zeichnet (`darstellung`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
    /// Der gemeinsame Aufbau (Linie, Satz, Fluss, Atelier, Portfolio).
    Standard,
    /// „Sentimental“: eigener Rahmen (`darstellung::sentimental`), Inhalte wie Standard.
    Sentimental,
}

/// Eine Datei unter `/theme/`: der Name in der Adresse (`/theme/<name>.css` bzw. `.js`), der Pfad
/// unter `themes/` (im Entwicklungsbetrieb aus `PUBLISHER_THEMES` gelesen) und der eingebaute
/// Inhalt, der gilt, wenn es dort keine Datei gibt.
pub struct Datei {
    pub name: &'static str,
    pub pfad: &'static str,
    pub eingebaut: &'static str,
}

pub struct ThemeDefinition {
    pub kennung: &'static str,
    /// Der sichtbare Name (ein Eigenname, in allen Sprachen gleich).
    pub name: &'static str,
    /// Schlüssel der Beschreibung in der Oberfläche (`web.<schluessel>` in `website.js`).
    pub beschreibung: &'static str,
    pub renderer: Renderer,
    pub stil: Datei,
    /// Sentimental bekommt in `website.css` `--f-tief`/`--f-hell` (`darstellung::tiefe_farben`).
    pub tiefe_farben: bool,
    /// Das Theme hat eine dunkle Fassung: auf der Website nach dem Gerät (`prefers-color-scheme`),
    /// in der Vorschau nach Wahl (`[data-farbmodus]`, `statik::vorschau::farbmodus`).
    pub dunkel: bool,
    /// Die Angaben des eigenen Designs (`design::SCHLUESSEL`), die das Theme umsetzt; die übrigen
    /// bleiben dort ohne Wirkung. Die Regeln stehen in `basis.css`.
    pub design: &'static [&'static str],
}

/// Die Grundlage aller Themes.
pub const BASIS_STIL: Datei = Datei { name: "basis", pfad: "basis.css", eingebaut: include_str!("../../themes/basis.css") };
pub const BASIS_SKRIPT: Datei = Datei { name: "basis", pfad: "basis.js", eingebaut: include_str!("../../themes/basis.js") };
/// Öffnet verschlüsselte Beiträge und Seiten der statischen Website im Browser (E12, ab 1.0.0;
/// `statik::verschluesselung`). Nur auf Seiten mit verschlüsseltem Inhalt.
pub const ENTSCHLUESSELN_SKRIPT: Datei = Datei { name: "entschluesseln", pfad: "entschluesseln.js", eingebaut: include_str!("../../themes/entschluesseln.js") };
/// Die Suche der statischen Website (E19, ab 1.0.0; `darstellung::suche`). Nur auf der Suchseite.
pub const SUCHE_SKRIPT: Datei = Datei { name: "suche", pfad: "suche.js", eingebaut: include_str!("../../themes/suche.js") };
/// Die Inhaltsbausteine für alle Themes.
pub const TEXTBAUSTEINE_STIL: Datei = Datei { name: "textbausteine", pfad: "textbausteine.css", eingebaut: include_str!("../../themes/textbausteine.css") };

/// Ein Theme mit dem gemeinsamen Aufbau (nur Stylesheet).
macro_rules! einfach {
    ($k:literal, $name:literal) => {
        ThemeDefinition {
            kennung: $k,
            name: $name,
            beschreibung: concat!("th_", $k),
            renderer: Renderer::Standard,
            stil: Datei { name: $k, pfad: concat!($k, "/theme.css"), eingebaut: include_str!(concat!("../../themes/", $k, "/theme.css")) },
            tiefe_farben: false,
            dunkel: false,
            design: &super::design::SCHLUESSEL,
        }
    };
}

/// Alle Themes in der Reihenfolge der Themebibliothek, das Standard-Theme zuerst. Die Kennungen
/// sind dieselben wie in `stand::THEMES` (ein Test hält beides gleich).
pub static DEFINITIONEN: [ThemeDefinition; 6] = [
    // Das Standard-Theme neuer Installationen: das Design von SentimentalFramework als gemeinsame
    // Grundlage (docs/THEME-SENTIMENTAL.md). Navigation und hell/dunkel kommen ganz aus CSS.
    ThemeDefinition {
        kennung: "sentimental",
        name: "Sentimental",
        beschreibung: "th_sentimental",
        renderer: Renderer::Sentimental,
        stil: Datei { name: "sentimental", pfad: "sentimental/theme.css", eingebaut: include_str!("../../themes/sentimental/theme.css") },
        tiefe_farben: true,
        dunkel: true,
        // Auch der eigene Kopf (`.sf-kopf-innen`) folgt den Angaben für den Kopf.
        design: &super::design::SCHLUESSEL,
    },
    einfach!("linie", "Linie"),
    einfach!("satz", "Satz"),
    einfach!("fluss", "Fluss"),
    // Ab 1.0.0: zwei Themes, in denen Bilder und Kunst vorn stehen (docs/THEMES.md).
    einfach!("atelier", "Atelier"),
    einfach!("portfolio", "Portfolio"),
];

/// Das Theme neuer Installationen (Einrichtung) mit seinem Farbschema (ab 0.14.0).
pub const STANDARD_THEME: &str = "sentimental";
pub const STANDARD_SCHEMA: &str = "klar";

/// Das Theme mit dieser Kennung.
pub fn definition(kennung: &str) -> Option<&'static ThemeDefinition> { DEFINITIONEN.iter().find(|d| d.kennung == kennung) }

/// Das Theme, mit dem ein Stand gezeichnet wird: unbekannte Kennungen im Standard-Theme.
pub fn wirksam(kennung: &str) -> &'static ThemeDefinition { definition(kennung).unwrap_or(&DEFINITIONEN[0]) }

/// Ein Stylesheet unter `/theme/<name>.css` (Grundlage und alle Themes).
pub fn stil(name: &str) -> Option<&'static Datei> {
    if name == BASIS_STIL.name { return Some(&BASIS_STIL); }
    if name == TEXTBAUSTEINE_STIL.name { return Some(&TEXTBAUSTEINE_STIL); }
    DEFINITIONEN.iter().map(|d| &d.stil).find(|s| s.name == name)
}

/// Ein Skript unter `/theme/<name>.js`: Grundlage, Entschlüsseln und Suche.
pub fn skript(name: &str) -> Option<&'static Datei> {
    [&BASIS_SKRIPT, &ENTSCHLUESSELN_SKRIPT, &SUCHE_SKRIPT].into_iter().find(|s| s.name == name)
}

/// Die Themes für die Oberfläche (`website_lesen`): `[{kennung, name, beschreibung, design, dunkel}]`,
/// `design` mit den Angaben des eigenen Designs, die das Theme umsetzt, `dunkel`, ob es eine dunkle
/// Fassung hat (dann bietet die Vorschau „Hell“ und „Dunkel“).
pub fn fuer_oberflaeche() -> Value {
    Value::Array(DEFINITIONEN.iter().map(|d| json!({ "kennung": d.kennung, "name": d.name, "beschreibung": d.beschreibung, "design": d.design, "dunkel": d.dunkel })).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::website::stand;

    #[test]
    fn kennungen_wie_im_stand_und_eindeutig() {
        let k: Vec<&str> = DEFINITIONEN.iter().map(|d| d.kennung).collect();
        assert_eq!(k, stand::THEMES.to_vec());
        assert_eq!(k, ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"], "die sechs kuratierten Themes (V3, ab 1.0.0)");
        let mut namen: Vec<&str> = DEFINITIONEN.iter().map(|d| d.name).collect();
        namen.sort();
        namen.dedup();
        assert_eq!(namen.len(), DEFINITIONEN.len());
        // Jede Datei hat einen eigenen Namen; nur Buchstaben, Ziffern und Bindestrich (Adressen).
        let mut css: Vec<&str> = DEFINITIONEN.iter().map(|d| d.stil.name).collect();
        for n in &css { assert!(n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'), "{n}"); }
        css.sort();
        css.dedup();
        assert_eq!(css.len(), DEFINITIONEN.len());
        assert!(!css.contains(&"basis") && !css.contains(&"textbausteine"));
    }

    /// Ein Theme mit dunkler Fassung setzt sie nach dem Gerät und nach der Wahl der Vorschau, mit
    /// denselben Regeln; ohne dunkle Fassung keins von beiden.
    #[test]
    fn dunkle_fassung_nach_geraet_und_vorschau() {
        for d in &DEFINITIONEN {
            let css = d.stil.eingebaut;
            let geraet = css.contains("@media (prefers-color-scheme: dark)");
            let wahl = css.contains("[data-farbmodus=\"dunkel\"]");
            assert_eq!((geraet, wahl), (d.dunkel, d.dunkel), "{}", d.kennung);
            if !d.dunkel { continue; }
            let block = |anfang: &str| -> String {
                let i = css.find(anfang).unwrap_or_else(|| panic!("{}: {anfang}", d.kennung)) + anfang.len();
                let ende = css[i..].find('}').map(|e| i + e).unwrap();
                css[i..ende].split_whitespace().collect::<Vec<_>>().join(" ")
            };
            assert_eq!(block(":root:not(:where([data-farbmodus=\"hell\"])) {"), block(":root:where([data-farbmodus=\"dunkel\"]) {"), "{}", d.kennung);
        }
    }

    #[test]
    fn rueckfall_auf_das_standard_theme() {
        assert_eq!(DEFINITIONEN[0].kennung, STANDARD_THEME);
        assert_eq!(wirksam(STANDARD_THEME).renderer, Renderer::Sentimental);
        for weg in ["blatt", "raster", "folio", "baldruin", "noga", "panorama", "gibt-es-nicht", ""] {
            assert!(definition(weg).is_none(), "{weg}");
            assert_eq!(wirksam(weg).kennung, STANDARD_THEME, "{weg}");
        }
        assert_eq!(wirksam("linie").renderer, Renderer::Standard);
        assert!(stand::SCHEMATA.iter().any(|s| s.0 == STANDARD_SCHEMA));
    }

    #[test]
    fn dateien_finden() {
        assert!(stil("basis").is_some() && skript("basis").is_some());
        assert_eq!(stil("fluss").unwrap().pfad, "fluss/theme.css");
        assert!(skript("suche").is_some() && skript("entschluesseln").is_some());
        for x in ["", "../basis", "linie/theme", "linie-2", "LINIE", "noga"] { assert!(stil(x).is_none(), "{x}"); }
        for x in ["", "basis.js", "linie", "noga", "baldruin"] { assert!(skript(x).is_none(), "{x}"); }
        let v = fuer_oberflaeche();
        assert_eq!(v.as_array().unwrap().len(), 6);
        assert_eq!(v[3], json!({ "kennung": "fluss", "name": "Fluss", "beschreibung": "th_fluss", "design": ["kopfschrift", "textschrift", "ecken", "knoepfe", "abstand", "breite", "kopf"], "dunkel": false }));
        for d in &DEFINITIONEN { assert!(d.design.iter().all(|k| super::super::design::SCHLUESSEL.contains(k)), "{}", d.kennung); }
    }

    /// Migration 0011: Ein Entwurf mit einem entfallenen Theme bekommt das Standard-Theme, eines
    /// der vier bleibt.
    #[tokio::test]
    async fn migration_stellt_entfallene_themes_um() {
        for (vorher, nachher) in [("noga", STANDARD_THEME), ("blatt", STANDARD_THEME), ("baldruin", STANDARD_THEME), ("satz", "satz")] {
            let d = tempfile::tempdir().unwrap();
            let pool = crate::db::oeffnen(&d.path().join("publisher.db")).await.unwrap();
            let m = sqlx::migrate!("./migrationen");
            m.run_to(10, &pool).await.unwrap();
            sqlx::query("UPDATE website SET theme = $1 WHERE id = 1").bind(vorher).execute(&pool).await.unwrap();
            m.run(&pool).await.unwrap();
            let theme: String = sqlx::query_scalar("SELECT theme FROM website WHERE id = 1").fetch_one(&pool).await.unwrap();
            assert_eq!(theme, nachher, "{vorher}");
            pool.close().await;
        }
    }
}
