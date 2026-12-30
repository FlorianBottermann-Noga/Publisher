//! Die Dateien des Themes im Web-Ordner (docs/UMBAU.md 12.2): `theme/<name>-<sha256>.css|js`,
//! Schriften als `theme/schriften/<name>-<sha256>.woff2`. Die Namen ändern sich mit dem Inhalt,
//! deshalb dürfen Browser sie für immer zwischenspeichern (`.htaccess`, `immutable`).
//!
//! `basis.css` und das Stylesheet der gewählten Schriften (`website::schriften::stil`) nennen
//! Schriften mit `url("/theme/schriften/<name>.woff2")`. Hinaus geht eine Kopie mit den neuen Namen;
//! die Quelle bleibt unverändert. Jeder andere Verweis in einem Stylesheet bricht den Bau ab: Was dort
//! steht, muss es im Web-Ordner geben.

use crate::fehler::{Ergebnis, Fehler};
use crate::website::design::Design;
use crate::website::{schriften, themes};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// Eine Datei des Themes im Web-Ordner.
#[derive(Clone, Debug)]
pub struct ThemeDatei {
    /// Pfad im Web-Ordner (`theme/basis-<sha>.css`).
    pub pfad: String,
    pub bytes: Vec<u8>,
}

/// Die Dateien des Themes und die Adresse jeder Datei nach ihrem Namen (`basis.css`,
/// `suche.js`, `website.css`), wie `darstellung::Statisch` sie braucht.
#[derive(Debug, Default)]
pub struct Themedateien {
    pub dateien: Vec<ThemeDatei>,
    pub adressen: BTreeMap<String, String>,
}

pub fn sha256(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }

/// Der Inhalt einer Datei aus `themes/` (im Entwicklungsbetrieb und in der Werkstatt aus dem
/// Ordner der Ressourcen), sonst der eingebaute (wie die Vorschau, `website::oeffentlich`).
fn lesen(themes_ordner: &Path, d: &themes::Datei) -> Vec<u8> { std::fs::read(themes_ordner.join(d.pfad)).unwrap_or_else(|_| d.eingebaut.as_bytes().to_vec()) }

impl Themedateien {
    /// Nimmt eine Datei auf: `name` ohne Endung, `endung` `css`, `js` oder `woff2`.
    fn aufnehmen(&mut self, unterordner: &str, name: &str, endung: &str, bytes: Vec<u8>) -> String {
        let pfad = format!("theme/{unterordner}{name}-{}.{endung}", sha256(&bytes));
        let adresse = format!("/{pfad}");
        if !self.dateien.iter().any(|d| d.pfad == pfad) { self.dateien.push(ThemeDatei { pfad, bytes }); }
        adresse
    }
}

/// Ersetzt in einem Stylesheet jedes `url(…)` auf eine Schrift durch ihre Adresse mit Prüfsumme
/// und nimmt die Schrift auf. `data:` bleibt; jeder andere Verweis ist ein Fehler.
fn schriften_einsetzen(css: &str, datei: &str, ordner: &Path, t: &mut Themedateien) -> Ergebnis<String> {
    let mut aus = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("url(") {
        aus.push_str(&rest[..i + 4]);
        rest = &rest[i + 4..];
        let ende = rest.find(')').ok_or_else(|| Fehler::intern(format!("{datei}: url( ohne Ende")))?;
        let roh = rest[..ende].trim();
        let ziel = roh.trim_matches(|c| c == '"' || c == '\'');
        if ziel.starts_with("data:") {
            aus.push_str(&rest[..ende]);
        } else if let Some(name) = ziel.strip_prefix("/theme/schriften/").and_then(|n| n.strip_suffix(".woff2")) {
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
                return Err(Fehler::intern(format!("{datei}: Schrift mit ungültigem Namen: {ziel}")));
            }
            let bytes = std::fs::read(ordner.join(format!("{name}.woff2"))).map_err(|e| Fehler::intern(format!("{datei}: Schrift {name}.woff2 fehlt: {e}")))?;
            let adresse = t.aufnehmen("schriften/", name, "woff2", bytes);
            aus.push('"');
            aus.push_str(&adresse);
            aus.push('"');
        } else {
            return Err(Fehler::intern(format!("{datei}: Verweis, den es im Web-Ordner nicht gibt: {ziel}")));
        }
        aus.push(')');
        rest = &rest[ende + 1..];
    }
    aus.push_str(rest);
    Ok(aus)
}

/// Die Dateien für Theme `kennung`: `basis.css`, `textbausteine.css`, das Stylesheet des Themes,
/// `basis.js` und `suche.js`, dazu `website.css` mit `website_stil`
/// (eigene Farben und Bildregeln) und die Schriften, die die Stylesheets nennen. Wählt das `design`
/// eigene Schriften, kommt `schriften.css` mit genau ihren Dateien dazu. Mit
/// `verschluesselt` (die Website hat geschützte Inhalte) auch `entschluesseln.js`. `suche.js` immer:
/// Die Suchseite gibt es auf jeder Website. Mit `briefkasten` (ein Kontaktformular nimmt an) auch
/// `briefkasten.js` aus `briefkasten/`.
pub fn dateien(themes_ordner: &Path, schriftenordner: &Path, kennung: &str, design: &Design, website_stil: &str, verschluesselt: bool, briefkasten: bool) -> Ergebnis<Themedateien> {
    let g = themes::wirksam(kennung);
    let mut t = Themedateien::default();
    let stile = [themes::stil("basis"), themes::stil("textbausteine"), Some(&g.stil)];
    for d in stile.into_iter().flatten() {
        let roh = lesen(themes_ordner, d);
        let css = String::from_utf8(roh).map_err(|_| Fehler::intern(format!("{}: kein UTF-8", d.pfad)))?;
        let css = schriften_einsetzen(&css, d.pfad, schriftenordner, &mut t)?;
        let adresse = t.aufnehmen("", d.name, "css", css.into_bytes());
        t.adressen.insert(format!("{}.css", d.name), adresse);
    }
    if let Some(css) = schriften::stil(design) {
        let css = schriften_einsetzen(&css, "schriften.css", schriftenordner, &mut t)?;
        let adresse = t.aufnehmen("", "schriften", "css", css.into_bytes());
        t.adressen.insert("schriften.css".into(), adresse);
    }
    let skripte = [themes::skript("basis"), themes::skript("entschluesseln").filter(|_| verschluesselt), themes::skript("suche")];
    for d in skripte.into_iter().flatten() {
        let adresse = t.aufnehmen("", d.name, "js", lesen(themes_ordner, d));
        t.adressen.insert(format!("{}.js", d.name), adresse);
    }
    if briefkasten {
        let adresse = t.aufnehmen("", "briefkasten", "js", crate::schaufenster::briefkasten::SKRIPT.to_vec());
        t.adressen.insert("briefkasten.js".into(), adresse);
    }
    let adresse = t.aufnehmen("", "website", "css", website_stil.as_bytes().to_vec());
    t.adressen.insert("website.css".into(), adresse);
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schriften_bekommen_ihre_pruefsumme_und_fremdes_bricht_ab() {
        let ordner = tempfile::tempdir().unwrap();
        std::fs::write(ordner.path().join("serif-a.woff2"), b"woff2").unwrap();
        let mut t = Themedateien::default();
        let css = "@font-face{src:url(\"/theme/schriften/serif-a.woff2\") format(\"woff2\")}.x{background:url(data:image/png;base64,AA==)}";
        let aus = schriften_einsetzen(css, "basis.css", ordner.path(), &mut t).unwrap();
        let sha = sha256(b"woff2");
        assert_eq!(aus, format!("@font-face{{src:url(\"/theme/schriften/serif-a-{sha}.woff2\") format(\"woff2\")}}.x{{background:url(data:image/png;base64,AA==)}}"));
        assert_eq!(t.dateien.len(), 1);
        assert_eq!(t.dateien[0].pfad, format!("theme/schriften/serif-a-{sha}.woff2"));
        for falsch in ["url(/medien/x.png)", "url(https://fonts.example/x.woff2)", "url(\"/theme/schriften/../x.woff2\")", "url(/theme/schriften/fehlt.woff2)"] {
            assert!(schriften_einsetzen(falsch, "x.css", ordner.path(), &mut Themedateien::default()).is_err(), "{falsch}");
        }
    }
}
