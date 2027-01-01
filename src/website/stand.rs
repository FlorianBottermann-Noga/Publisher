//! Der Stand der Website in einer Form für Entwurf und Veröffentlichung.
//!
//! Eine Veröffentlichung speichert genau diese Struktur als JSON (`veroeffentlichungen.inhalt`).
//! Die öffentliche Darstellung liest nur sie; deshalb steht hier alles, was Besucher sehen
//! dürfen, und nichts darüber hinaus (keine Revisionsgeschichte, keine Entwürfe).
//!
//! Von Format 2 (Fassung 0.1.4) bis 1.0.0 trug der Stand Sprachfassungen. Die Website hat eine
//! Sprache (docs/VEREINFACHUNG.md, V6); ältere Stände bleiben lesbar, ihre Fassungen übergeht
//! das Lesen.
//!
//! Ab Format 8 (docs/VEREINFACHUNG.md › Etappe 4b) trägt er das Kopfmenü als Liste (`kopfmenue`)
//! und Kopf und Fuß (`rahmen`: Logo, Impressum, Datenschutzerklärung, Social-Media-Links,
//! Kontaktangaben), und zwar nur mit Seiten, die er selbst enthält (positive Projektion,
//! `website::aufbau`). Ältere Stände hebt [`lesen`] an.

use crate::inhalte::bloecke::MEDIENSCHLUESSEL;
use crate::inhalte::VeroeffentlichterText;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// Formatnummer des gespeicherten Stands; ältere Veröffentlichungen bleiben lesbar.
///
/// Stände vor Format 5 gibt es in der Werkstatt nicht: 1.0.0 übernimmt nichts aus 0.x
/// (docs/UMBAU.md, E7). Kleinere Größen (`varianten`, bis 1.0.0) gibt es nicht mehr: Publisher
/// erzeugt keine Bilder. Ein älterer Stand, der sie noch nennt, wird ohne sie gelesen.
///
/// Format 5 (Fassung 0.4.0): Texte tragen ihren Passwortschutz (`texte[].schutz` mit Hash und
/// `kurzZeigen`, `inhalte::BeitragsSchutz`), und `medien[].nur_geschuetzt` nennt neben
/// geschützten Seiten auch geschützte Beiträge. Ältere Stände haben keinen Schutz an Texten.
///
/// Format 6 (Fassung 1.0.0, docs/VEREINFACHUNG.md › Etappe 1): Der Stand führt das Favicon
/// (`favicon`); es wartet damit wie alles andere auf „Veröffentlichen“. Ein älterer Stand hat es
/// nicht; sein Bau nimmt es wie bisher aus den Einstellungen ([`Stand::mit_einstellungen`]). Bis
/// Etappe 4a führte der Stand auch die Einstellungen des Kontaktformulars (`kontaktformular`); sie
/// entfallen, das Formular zeigt immer die Standardtexte.
///
/// Format 7 (docs/VEREINFACHUNG.md › Etappe 2c): Seiten sind Texte. Ihre Blöcke stehen im Format
/// der Texte (`{id, art, text, daten}`); ältere Stände hebt [`lesen`] über
/// `bausteine::aus_seite` an.
///
/// Format 8 (Etappe 4b): Das Kopfmenü ist eine Liste von Seiten und der Suche (`kopfmenue`); ein
/// Fußmenü, Untermenüs, freie Adressen und eigene Beschriftungen gibt es nicht mehr. Der Fuß hat
/// kein eigenes Copyright und keinen Kontaktblock mehr, dafür auf Wunsch die Kontaktangaben
/// (`rahmen.kontaktdaten`); das zweite Logo-Element, die Bildkacheln der Startseite und die
/// Spaltenzahl der Übersichten entfallen. Der Blog zeigt seine Beiträge als Liste oder als Karten
/// (`raster`). [`lesen`] hebt ältere Stände an: Das Kopfmenü behält die Seiten und die Suche
/// seiner obersten Ebene, „Magazin“ wird zu Karten, „Index“ zur Liste.
pub const FORMAT: u32 = 8;

pub const THEMES: [&str; 6] = ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"];
/// Wie der Blog seine Beiträge zeigt: als Liste oder als Karten (ab Format 8 nur noch diese beiden).
pub const LAYOUTS: [&str; 2] = ["liste", "raster"];

/// Ein Layout bis Format 7 in der Form ab Format 8 („Magazin“ wird zu Karten, „Index“ zur Liste).
pub fn layout_heute(l: &str) -> &'static str { if matches!(l, "raster" | "magazin") { "raster" } else { "liste" } }
pub const SPRACHEN: [&str; 4] = ["de", "en", "fr", "es"];
pub const ARTEN: [&str; 19] = [
    "aufmacher", "text", "bild_text", "text_bild", "tabelle", "schritte", "infokasten", "spalten", "zitat", "abbildung", "umbruch", "kartenraster", "textliste",
    "aufruf", "kontakt", "kontaktformular",
    // ab 0.1.7 (`inhalte::bloecke`)
    "galerie", "einbettung", "links",
];

/// Farbschemata wie in der Oberfläche: (Name, Hintergrund, Text, Akzent).
pub const SCHEMATA: [(&str, &str, &str, &str); 7] = [
    ("papier", "#f3f2f2", "#201e1d", "#0088b0"),
    ("kreide", "#ffffff", "#111111", "#111111"),
    ("sand", "#f7f2e9", "#2b2520", "#b7791f"),
    ("druck", "#ececea", "#1a1a1a", "#d6006c"),
    ("fjord", "#eef2f4", "#1f2a30", "#1b7f8c"),
    ("nacht", "#141414", "#f1efea", "#e9c46a"),
    // ab 0.14.0: Weiß, Schiefer, Petrol (die Farben von SentimentalFramework; Vorgabe neuer Installationen)
    ("klar", "#ffffff", "#24343a", "#006b73"),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EigeneFarben {
    pub hintergrund: String,
    pub text: String,
    pub akzent: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Farben {
    pub schema: String,
    pub eigene: EigeneFarben,
}

impl Farben {
    /// Die wirksamen Farben (Hintergrund, Text, Akzent): aus dem Schema oder die eigenen.
    pub fn wirksam(&self) -> (&str, &str, &str) {
        if self.schema == "eigen" {
            return (&self.eigene.hintergrund, &self.eigene.text, &self.eigene.akzent);
        }
        let s = SCHEMATA.iter().find(|s| s.0 == self.schema).unwrap_or(&SCHEMATA[0]);
        (s.1, s.2, s.3)
    }
}

/// `#rrggbb` (sonst könnte eine Farbe CSS einschleusen).
pub fn ist_farbe(f: &str) -> bool {
    f.len() == 7 && f.starts_with('#') && f[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Eine Farbe aus einer Eingabe (Ordner, Begriffe): `#rrggbb`, ohne Leerraum, klein geschrieben;
/// `None`, wenn es keine ist. Die eine Prüfung für beide (ab 0.8.3).
pub fn farbe_normalisieren(f: &str) -> Option<String> {
    let f = f.trim().to_ascii_lowercase();
    ist_farbe(&f).then_some(f)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Blog {
    pub seite_id: Option<Uuid>,
    pub layout: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grunddaten {
    pub name: String,
    /// Die Sprache der Website.
    pub sprache: String,
    pub adresse: String,
    pub beschreibung: String,
    pub theme: String,
    pub farben: Farben,
    pub blog: Blog,
    /// Eigenes Design über dem Theme (`website::design`). Fehlt in älteren Ständen und, solange
    /// alles vorgegeben ist, auch in neuen (gleiche Stände, gleiche Website).
    #[serde(default, skip_serializing_if = "super::design::Design::ist_standard")]
    pub design: super::design::Design,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Baustein {
    pub id: String,
    pub art: String,
    #[serde(default)]
    pub daten: Value,
}

/// Der Schutz eines Inhalts ist gesetzt: Sein Schlüssel liegt im Schlüsselbund
/// (`statik::verschluesselung`, ab 1.0.0).
pub const SCHUTZ_SCHLUESSEL: &str = "schluessel";
/// Der Schutz stammt aus einer früheren Fassung (Argon2) und muss neu gesetzt werden.
pub const SCHUTZ_NEU_SETZEN: &str = "neu_setzen";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schutz {
    pub aktiv: bool,
    /// Bis 0.29 der Argon2-Hash des Passworts; ab 1.0.0 nur, wie es um den Schutz steht
    /// ([`SCHUTZ_SCHLUESSEL`], [`SCHUTZ_NEU_SETZEN`]). Ältere Veröffentlichungen tragen noch den
    /// Hash; er geht nie an die Oberfläche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
}

impl Schutz {
    /// Hat der Inhalt einen Schlüssel (und nicht nur einen Schutz aus einer früheren Fassung)?
    pub fn mit_schluessel(&self) -> bool { self.hash.as_deref() == Some(SCHUTZ_SCHLUESSEL) }
}

/// Eine Seite der Website: ein Text mit Ort `seite` (ab Format 7). `slug` ist `/` für die
/// Startseite, sonst `/<slug>`. Bis Format 7 trug sie ihre Navigation (`navigation`); [`lesen`]
/// liest sie nur noch für das Kopfmenü sehr alter Stände.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seite {
    pub id: Uuid,
    pub titel: String,
    pub slug: String,
    pub beschreibung: String,
    pub revision: i64,
    pub schutz: Schutz,
    /// Blöcke im Format der Texte, wie `VeroeffentlichterText::bloecke`.
    pub bloecke: Value,
    /// Gliederung auf der Website wie `VeroeffentlichterText::gliederung`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gliederung: Option<String>,
}

impl Seite {
    pub fn ist_start(&self) -> bool { self.slug == "/" }

    /// Gleicher sichtbarer Inhalt des Grundinhalts (Revision zählt nicht: zurückgenommene
    /// Änderungen sind keine). Das Menü steht als eigene Änderung (`menue`) in der Liste.
    pub fn grund_gleich(&self, o: &Seite) -> bool {
        self.titel == o.titel && self.slug == o.slug && self.beschreibung == o.beschreibung && self.schutz == o.schutz && self.bloecke == o.bloecke && self.gliederung == o.gliederung
    }

    /// Die Form für die Oberfläche (ohne Passwort-Hash).
    pub fn fuer_oberflaeche(&self) -> Value {
        json!({
            "id": self.id, "titel": self.titel, "slug": self.slug, "beschreibung": self.beschreibung,
            "schutz": { "aktiv": self.schutz.aktiv, "gesetzt": self.schutz.mit_schluessel(), "neuSetzen": self.schutz.hash.is_some() && !self.schutz.mit_schluessel() },
            "revision": self.revision, "startseite": self.ist_start(),
        })
    }

    /// Die Blöcke der Seite (eine leere Liste, wenn sie keine hat).
    pub fn bloecke(&self) -> &[Value] { self.bloecke.as_array().map(Vec::as_slice).unwrap_or(&[]) }
}

/// Ein gespeicherter Stand. Bis Format 6 haben Seiten eigene Bausteine ([`Baustein`]); sie kommen
/// hier in das Format der Texte (`bausteine::aus_seite`), so wie die Darstellung sie seit
/// Etappe 2a zeichnet. Woran: Ein Baustein hat nie `text`, ein Block der Texte immer. Das zählt,
/// weil ein wiederhergestellter Stand sein altes Format behält (`wiederherstellen`), seine
/// Seiten aber schon übersetzt sind.
pub fn lesen(mut v: Value) -> serde_json::Result<Stand> {
    if v.get("format").and_then(Value::as_u64).is_some_and(|f| f < 7) {
        let email = super::darstellung::woerter(v.pointer("/website/sprache").and_then(Value::as_str).unwrap_or("de")).email;
        for s in v.get_mut("seiten").and_then(Value::as_array_mut).into_iter().flatten() {
            let roh = s.get("bloecke").cloned().unwrap_or_else(|| json!([]));
            if roh.as_array().is_some_and(|l| l.iter().any(|b| b.get("text").is_some())) { continue; }
            let alt: Vec<Baustein> = serde_json::from_value(roh)?;
            s["bloecke"] = super::bausteine::aus_seite(&alt, email);
        }
    }
    if v.get("format").and_then(Value::as_u64).is_some_and(|f| f < 8) { auf_format_8(&mut v); }
    // Ältere Blockarten in der Form ab Etappe 3 (`bloecke::neue_form`).
    for liste in ["texte", "seiten"] {
        for x in v.get_mut(liste).and_then(Value::as_array_mut).into_iter().flatten() {
            for b in x.get_mut("bloecke").and_then(Value::as_array_mut).into_iter().flatten() {
                let art = b.get("art").and_then(Value::as_str).unwrap_or("");
                if let Some((neu, d)) = crate::inhalte::bloecke::neue_form(art, b.get("daten")) {
                    b["art"] = json!(neu);
                    b["daten"] = d;
                }
            }
        }
    }
    serde_json::from_value(v)
}

/// Hebt einen Stand bis Format 7 an (siehe [`FORMAT`]): Kopfmenü als Liste, Blog-Layout. Ein
/// wiederhergestellter Stand behält sein Format (`wiederherstellen`), ist aber schon angehoben:
/// Hat er `kopfmenue`, bleibt es.
fn auf_format_8(v: &mut Value) {
    if let Some(l) = v.pointer_mut("/website/blog/layout") {
        let neu = layout_heute(l.as_str().unwrap_or(""));
        *l = json!(neu);
    }
    if v.get("kopfmenue").is_some() { return; }
    let blog = v.pointer("/website/blog/seiteId").and_then(Value::as_str).map(String::from);
    let mut kopf: Vec<String> = Vec::new();
    for p in v.pointer("/menues/kopf").and_then(Value::as_array).into_iter().flatten() {
        let id = match p.get("art").and_then(Value::as_str) {
            Some("seite") => p.get("ziel").and_then(Value::as_str).map(String::from),
            Some("blog") => blog.clone(),
            Some("suche") => Some(crate::website::menue::SUCHE.to_string()),
            _ => None,
        };
        if let Some(id) = id.filter(|id| !kopf.contains(id)) { kopf.push(id); }
    }
    v["kopfmenue"] = json!(kopf);
}

/// Ein Medium in der öffentlichen Ablage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Medium {
    pub sha256: String,
    pub typ: String,
    pub name: String,
    /// Alternativtext aus der Bibliothek (gilt, wenn der Baustein keinen eigenen setzt).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alt: String,
    /// Wenn nicht leer: nur diese (geschützten) Seiten verwenden das Medium; wer es abruft,
    /// braucht Zugang zu einer davon. Leer: öffentlich.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nur_geschuetzt: Vec<Uuid>,
    /// Abmessungen der öffentlichen Datei, wie sie angezeigt wird (ab 0.1.7; fehlen in älteren
    /// Veröffentlichungen).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breite: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hoehe: Option<u32>,
    /// Bildausschnitt für zugeschnittene Kacheln; `None`: die Mitte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fokus: Option<Fokus>,
}

/// Der Bildausschnitt in Prozent (0 bis 100) von links und von oben.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fokus {
    pub x: u8,
    pub y: u8,
}

impl Medium {
    /// Das Seitenverhältnis (Breite durch Höhe) in Hundertsteln, wenn die Maße bekannt sind.
    pub fn seitenverhaeltnis(&self) -> Option<u32> {
        match (self.breite, self.hoehe) {
            (Some(b), Some(h)) if b > 0 && h > 0 => Some(((u64::from(b) * 100 + u64::from(h) / 2) / u64::from(h)).clamp(1, 10_000) as u32),
            _ => None,
        }
    }
}


// ------------------------------------------------------------ Kopf und Fuß (ab 0.1.7)

/// Ein Logo der Website (`website_logos`): ab 1.0.0 die Datei des Betreibers ohne Metadaten, in
/// ihrer Bildart; davor neu kodiert als PNG (Stände ohne `typ`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Logo {
    pub sha256: String,
    /// Medientyp der Datei (`image/png`, `image/jpeg`, `image/webp`, `image/gif`).
    #[serde(default = "Logo::png")]
    pub typ: String,
    pub breite: u32,
    pub hoehe: u32,
}

impl Logo {
    fn png() -> String { "image/png".into() }
}

/// Die Kontaktangaben im Fuß (ab Format 8): E-Mail und, wenn angegeben, Telefon aus Website ›
/// Angaben, wie sie bei der Veröffentlichung lauteten.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kontaktdaten {
    pub email: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub telefon: String,
}

/// Impressum oder Datenschutzerklärung: eine Seite der Website oder eine Adresse.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rechtslink {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seite: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Ein Link zu einem Profil in sozialen Medien (Plattform aus `website::sozial::PLATTFORMEN`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SozialLink {
    pub plattform: String,
    pub url: String,
}

/// Kopf und Fuß der Website. Alles leer heißt: wie vor 0.1.7. Felder bis Format 7 (zweites
/// Logo-Element, Copyright, Kontaktblock) überliest das Lesen.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rahmen {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<Logo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impressum: Option<Rechtslink>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datenschutz: Option<Rechtslink>,
    /// Ab 1.3.0, freiwillig: Nutzungsbedingungen. Ältere Stände kennen sie nicht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nutzungsbedingungen: Option<Rechtslink>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sozial: Vec<SozialLink>,
    /// Nur im Entwurf: E-Mail und Telefon aus Website › Angaben im Fuß zeigen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kontakt_zeigen: bool,
    /// Nur im Stand: die Kontaktangaben, wenn der Entwurf sie zeigen ließ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kontaktdaten: Option<Kontaktdaten>,
}

impl Rahmen {
    pub fn ist_leer(&self) -> bool { *self == Rahmen::default() }
}

/// Das Favicon eines Stands (ab Format 6): die PNG-Datei unter ihrer Prüfsumme in `website_logos`
/// (`website::favicon::ablegen`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Favicon {
    pub sha256: String,
    /// Kantenlänge in Pixeln.
    pub seite: u32,
}

/// Kopfmenü und Kopf und Fuß, wie eine Veröffentlichung sie enthielte (`aufbau::projizieren`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Aufbau {
    pub kopfmenue: Vec<String>,
    pub rahmen: Rahmen,
}

/// Änderungen an Kopfmenü und Kopf und Fuß zwischen der letzten Veröffentlichung und dem, was die
/// nächste enthielte: `{art: "menue"}`, `{art: "rahmen", felder}` (`logo`, `recht`, `sozial`,
/// `kontakt`).
pub fn aenderungen_aufbau(alt: Option<&Stand>, neu: &Aufbau) -> Vec<Value> {
    let leer = Rahmen::default();
    let (kopf, r): (&[String], &Rahmen) = alt.map(|a| (a.kopfmenue.as_slice(), &a.rahmen)).unwrap_or((&[], &leer));
    let n = &neu.rahmen;
    let mut aus = Vec::new();
    if kopf != neu.kopfmenue.as_slice() { aus.push(json!({ "art": "menue" })); }
    let mut felder = Vec::new();
    if r.logo != n.logo { felder.push("logo"); }
    if r.impressum != n.impressum || r.datenschutz != n.datenschutz || r.nutzungsbedingungen != n.nutzungsbedingungen { felder.push("recht"); }
    if r.sozial != n.sozial { felder.push("sozial"); }
    if r.kontaktdaten != n.kontaktdaten { felder.push("kontakt"); }
    if !felder.is_empty() { aus.push(json!({ "art": "rahmen", "felder": felder })); }
    aus
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stand {
    pub format: u32,
    pub website: Grunddaten,
    pub seiten: Vec<Seite>,
    #[serde(default)]
    pub texte: Vec<VeroeffentlichterText>,
    #[serde(default)]
    pub medien: BTreeMap<Uuid, Medium>,
    #[serde(default)]
    pub warnungen: Vec<String>,
    /// Das Kopfmenü (ab Format 8): Kennungen von Seiten und `suche`, in dieser Reihenfolge.
    #[serde(default)]
    pub kopfmenue: Vec<String>,
    /// Logo, Impressum, Datenschutzerklärung, Social-Media-Links, Kontaktangaben.
    #[serde(default, skip_serializing_if = "Rahmen::ist_leer")]
    pub rahmen: Rahmen,
    /// Das Favicon (ab Format 6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub favicon: Option<Favicon>,
}

impl Stand {
    /// Führt der Stand das Favicon (ab Format 6)? Sonst nimmt der Bau es aus den Einstellungen von
    /// heute.
    pub fn mit_einstellungen(&self) -> bool { self.format >= 6 }

    pub fn seite_mit_slug(&self, slug: &str) -> Option<&Seite> { self.seiten.iter().find(|s| s.slug == slug) }
    pub fn seite(&self, id: Uuid) -> Option<&Seite> { self.seiten.iter().find(|s| s.id == id) }
    pub fn blogseite(&self) -> Option<&Seite> { self.website.blog.seite_id.and_then(|id| self.seite(id)) }
    pub fn medium_mit_hash(&self, sha: &str) -> Option<&Medium> { self.medien.values().find(|m| m.sha256 == sha) }

    /// Die Texte, neueste zuerst.
    pub fn texte_neueste_zuerst(&self) -> Vec<&VeroeffentlichterText> {
        let mut v: Vec<&VeroeffentlichterText> = self.texte.iter().collect();
        v.sort_by_key(|t| std::cmp::Reverse(t.veroeffentlicht_am));
        v
    }

    pub fn text(&self, id: Uuid) -> Option<&VeroeffentlichterText> { self.texte.iter().find(|t| t.id == id) }

    /// Das Bild eines Texts in Listen: das erste aus [`medien_des_textes`], das der Stand kennt
    /// (das Vorschaubild, sonst das erste im Text).
    pub fn textbild(&self, t: &VeroeffentlichterText) -> Option<Uuid> { medien_des_textes(t).into_iter().find(|id| self.medien.contains_key(id)) }

    /// Derselbe Stand ohne die Inhalte geschützter Beiträge (ab 0.4.0), oder `None`, wenn es
    /// keine gibt. Aus ihm zeichnet die Website alles, was nicht der eine Beitrag mit Zugang ist:
    /// Listen, Startseite, Kategorien, Feed, Sitemap, Kopfzeilen. Was hier
    /// fehlt, kann keine Darstellung zeigen, auch keine künftige (positive Projektion wie
    /// `aufbau::projizieren`). Die Medien bleiben im Verzeichnis, damit ungeschützte Inhalte ihre
    /// Bilder finden; ein Bild nur geschützter Beiträge steht in `nur_geschuetzt`.
    pub fn ohne_geschuetzte_inhalte(&self) -> Option<Stand> {
        if !self.texte.iter().any(VeroeffentlichterText::geschuetzt) { return None; }
        let mut neu = self.clone();
        for t in neu.texte.iter_mut() { beitrag_verschliessen(t); }
        Some(neu)
    }
}

/// Was von einem geschützten Beitrag ohne Zugang bleibt: Titel, Adresse, Datum, Autorzeile,
/// Kategorien. Keine Blöcke, keine Bilder, keine
/// Angaben; die Kurzbeschreibung nur mit `kurzZeigen`. Der Hash bleibt nicht stehen
/// (geprüft wird gegen den vollständigen Stand). Ungeschützte Beiträge bleiben, wie sie sind.
pub fn beitrag_verschliessen(t: &mut VeroeffentlichterText) {
    let Some(schutz) = t.schutz.as_mut() else { return };
    schutz.hash.clear();
    let kurz = schutz.kurz_zeigen;
    t.bloecke = json!([]);
    t.medien.clear();
    t.vorschaubild = None;
    t.angaben.clear();
    if !kurz { t.beschreibung.clear(); }
}

/// Die Medienkennung eines Bausteins oder Textblocks. Verabredet ist `daten.medien` (wie bei den
/// Texten); die Oberfläche setzt bisher den Dateinamen in `bild`, deshalb zählen auch `bildId`
/// und eine Kennung in `bild`. Ein bloßer Name verknüpft nichts.
pub fn medium_von(daten: &Value) -> Option<Uuid> {
    MEDIENSCHLUESSEL.iter().find_map(|k| daten.get(*k).and_then(Value::as_str).and_then(|s| Uuid::parse_str(s.trim()).ok()))
}

/// Ein gesetzter, aber nicht verknüpfter Bildname (für Warnungen im Bericht).
pub fn unverknuepftes_bild(daten: &Value) -> Option<&str> {
    if medium_von(daten).is_some() { return None; }
    daten.get("bild").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
}

/// Alle Medienkennungen, die Blockdaten nennen (jeder der Schlüssel, die `medium_von` liest,
/// und die Bilder einer Galerie oder von Karten). Für die Prüfung beim Speichern: Keiner davon darf auf etwas
/// anderes als ein Bild zeigen.
pub fn medien_kennungen(daten: &Value) -> Vec<Uuid> {
    let mut v = Vec::new();
    for k in MEDIENSCHLUESSEL {
        if let Some(id) = daten.get(k).and_then(Value::as_str).and_then(|s| Uuid::parse_str(s.trim()).ok()) {
            if !v.contains(&id) { v.push(id); }
        }
    }
    for id in crate::inhalte::bloecke::sammlung_medien(daten) {
        if !v.contains(&id) { v.push(id); }
    }
    v
}

/// Die Medien eines Blocks, die öffentlich erscheinen: das eine Bild (`medium_von`) und bei
/// einer Galerie, von Karten, Stimmen oder Personen ihre Bilder.
pub fn medien_des_blocks(art: &str, daten: &Value) -> Vec<Uuid> {
    let mut v: Vec<Uuid> = medium_von(daten).into_iter().collect();
    if matches!(art, "galerie" | "karten" | "stimmen" | "personen") {
        for id in crate::inhalte::bloecke::sammlung_medien(daten) {
            if !v.contains(&id) { v.push(id); }
        }
    }
    v
}

/// Medien aus Textblöcken (Liste des Bereichs Inhalte und Blöcke selbst).
pub fn medien_der_textbloecke(medien: &[Uuid], bloecke: &Value) -> Vec<Uuid> {
    let mut v = medien.to_vec();
    if let Some(bl) = bloecke.as_array() {
        for b in bl {
            let art = b.get("art").and_then(Value::as_str).unwrap_or("");
            let Some(d) = b.get("daten") else { continue };
            for id in medien_des_blocks(art, d) {
                if !v.contains(&id) { v.push(id); }
            }
        }
    }
    v
}

/// Medien, die ein Text verwendet: das Vorschaubild zuerst, dann Medienliste und Blöcke.
pub fn medien_des_textes(t: &VeroeffentlichterText) -> Vec<Uuid> {
    let mut v: Vec<Uuid> = t.vorschaubild.into_iter().collect();
    for id in medien_der_textbloecke(&t.medien, &t.bloecke) {
        if !v.contains(&id) { v.push(id); }
    }
    v
}

/// Medien, die ein Stand zeigt (die statische Website, docs/UMBAU.md E3): Bausteine der Seiten;
/// je Text Medienliste und Blöcke, dazu sein Bild in Listen ([`Stand::textbild`]). Geschützte
/// Inhalte zählen mit (sie gehen verschlüsselt hinaus).
pub fn gezeigte_medien(stand: &Stand) -> BTreeSet<Uuid> {
    let mut v: BTreeSet<Uuid> = stand.seiten.iter().flat_map(|s| medien_der_textbloecke(&[], &s.bloecke)).collect();
    for t in &stand.texte {
        v.extend(medien_der_textbloecke(&t.medien, &t.bloecke));
        v.extend(stand.textbild(t));
    }
    v
}

/// Was die Website öffentlich zeigt: [`gezeigte_medien`] eines Stands ohne geschützte
/// Inhalte (`ausgabe::oeffentlicher_stand`), ohne Bilder, die nur geschützte Inhalte zeigen. Nur
/// diese Bilder gehen unverschlüsselt hinaus, und nur ihr Bildausschnitt und Seitenverhältnis
/// stehen in `website.css`; eine eigene Regel für ein geschütztes Bild verriete sein Format.
pub fn oeffentlich_gezeigt(sicht: &Stand) -> BTreeSet<Uuid> {
    gezeigte_medien(sicht).into_iter().filter(|id| sicht.medien.get(id).is_some_and(|m| m.nur_geschuetzt.is_empty())).collect()
}

/// Die Änderungen zwischen der letzten Veröffentlichung und dem Entwurf, in der Form der
/// Oberfläche: `[{art, seiteId?, titel?}]`, `art` ∈ seite|seite_neu|seite_geloescht|texte|blog|
/// theme|farben|design|einstellungen (`theme` nennt in `titel` die Kennung). Texte stehen als ein Eintrag mit Einzelheiten in `texte`
/// (`aenderung` ∈ neu|revision|vorschaubild|zurueckgenommen;
/// ab 0.4.0 der Passwortschutz als schutz_neu|schutz_geaendert|schutz_entfernt|schutz_kurz).
pub fn aenderungen(alt: Option<&Stand>, grund: &Grunddaten, seiten: &[Seite], texte: &[VeroeffentlichterText]) -> Vec<Value> {
    let mut aus = Vec::new();
    let leer: Vec<Seite> = Vec::new();
    let alte_seiten = alt.map(|a| &a.seiten).unwrap_or(&leer);
    for s in seiten {
        match alte_seiten.iter().find(|x| x.id == s.id) {
            None => aus.push(json!({ "art": "seite_neu", "seiteId": s.id, "titel": s.titel })),
            Some(x) if !x.grund_gleich(s) => aus.push(json!({ "art": "seite", "seiteId": s.id, "titel": s.titel })),
            Some(_) => {}
        }
    }
    for x in alte_seiten {
        if !seiten.iter().any(|s| s.id == x.id) {
            aus.push(json!({ "art": "seite_geloescht", "seiteId": x.id, "titel": x.titel }));
        }
    }
    // Texte: neu veröffentlicht, zurückgenommen oder neue Revision.
    let alte_texte: Vec<&VeroeffentlichterText> = alt.map(|a| a.texte.iter().collect()).unwrap_or_default();
    let mut einzeln = Vec::new();
    for t in texte {
        let Some(x) = alte_texte.iter().find(|x| x.id == t.id) else {
            einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "neu" }));
            if t.geschuetzt() { einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "schutz_neu" })); }
            continue;
        };
        if x.revision != t.revision {
            einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "revision", "revision": t.revision, "vorher": x.revision }));
        }
        if x.vorschaubild != t.vorschaubild {
            einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "vorschaubild" }));
        }
        if x.gliederung != t.gliederung {
            einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "gliederung" }));
        }
        // Passwortschutz (ab 0.4.0): neu, anderes Passwort (anderer Hash), entfernt oder nur die
        // Option „Kurzbeschreibung trotzdem zeigen“. Nie der Hash selbst.
        match (&x.schutz, &t.schutz) {
            (None, Some(_)) => einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "schutz_neu" })),
            (Some(_), None) => einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "schutz_entfernt" })),
            (Some(a), Some(b)) if a.hash != b.hash => einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "schutz_geaendert" })),
            (Some(a), Some(b)) if a.kurz_zeigen != b.kurz_zeigen => einzeln.push(json!({ "textId": t.id, "titel": t.titel, "aenderung": "schutz_kurz", "kurzZeigen": b.kurz_zeigen })),
            _ => {}
        }
    }
    for x in &alte_texte {
        if !texte.iter().any(|t| t.id == x.id) {
            einzeln.push(json!({ "textId": x.id, "titel": x.titel, "aenderung": "zurueckgenommen" }));
        }
    }
    if !einzeln.is_empty() {
        aus.push(json!({ "art": "texte", "texte": einzeln }));
    }
    let Some(a) = alt else {
        // Noch nie veröffentlicht: alles ist neu; Gestaltung als eigene Zeilen, damit klar ist,
        // dass sie mit freigegeben wird.
        aus.push(json!({ "art": "theme", "titel": grund.theme }));
        aus.push(json!({ "art": "farben", "titel": grund.farben.schema }));
        if !grund.design.ist_standard() { aus.push(json!({ "art": "design" })); }
        return aus;
    };
    let w = &a.website;
    if w.blog != grund.blog { aus.push(json!({ "art": "blog" })); }
    if w.theme != grund.theme { aus.push(json!({ "art": "theme", "titel": grund.theme })); }
    if w.farben != grund.farben { aus.push(json!({ "art": "farben", "titel": grund.farben.schema })); }
    if w.design != grund.design { aus.push(json!({ "art": "design" })); }
    let mut felder = Vec::new();
    if w.name != grund.name { felder.push("name"); }
    if w.sprache != grund.sprache { felder.push("sprache"); }
    if w.adresse != grund.adresse { felder.push("adresse"); }
    if w.beschreibung != grund.beschreibung { felder.push("beschreibung"); }
    if !felder.is_empty() { aus.push(json!({ "art": "einstellungen", "felder": felder })); }
    aus
}

/// Kategorien oder Tags aller Texte: (Slug, Name), nach Name sortiert, ohne Doppelte.
pub fn begriffe<'a>(texte: impl Iterator<Item = &'a Vec<String>>) -> Vec<(String, String)> {
    let mut gesehen = BTreeSet::new();
    let mut aus = Vec::new();
    for liste in texte {
        for n in liste {
            let s = slug_aus(n);
            if !s.is_empty() && gesehen.insert(s.clone()) { aus.push((s, n.clone())); }
        }
    }
    aus.sort_by_key(|(_, n)| n.to_lowercase());
    aus
}

/// Ein URL-Teil aus einem Namen: klein, Umlaute umschrieben, sonst nur a-z, 0-9 und Bindestriche.
pub fn slug_aus(s: &str) -> String {
    let mut aus = String::new();
    let mut strich = false;
    for c in s.trim().to_lowercase().chars() {
        let ersatz: Option<&str> = match c {
            'ä' => Some("ae"), 'ö' => Some("oe"), 'ü' => Some("ue"), 'ß' => Some("ss"),
            'à' | 'á' | 'â' | 'ã' | 'å' => Some("a"), 'æ' => Some("ae"), 'ç' => Some("c"), 'è' | 'é' | 'ê' | 'ë' => Some("e"),
            'ì' | 'í' | 'î' | 'ï' => Some("i"), 'ñ' => Some("n"), 'ò' | 'ó' | 'ô' | 'õ' | 'ø' => Some("o"), 'œ' => Some("oe"),
            'ù' | 'ú' | 'û' => Some("u"), 'ý' | 'ÿ' => Some("y"),
            _ => None,
        };
        if let Some(e) = ersatz {
            aus.push_str(e);
            strich = false;
        } else if c.is_ascii_alphanumeric() {
            aus.push(c);
            strich = false;
        } else if !strich && !aus.is_empty() {
            aus.push('-');
            strich = true;
        }
    }
    while aus.ends_with('-') { aus.pop(); }
    aus.chars().take(80).collect::<String>().trim_end_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Jeder Medienschlüssel zählt an jeder Stelle: eine Liste (`bloecke::MEDIENSCHLUESSEL`).
    #[test]
    fn medienschluessel_ueberall_dieselben() {
        let id = Uuid::new_v4();
        for k in MEDIENSCHLUESSEL {
            let d = json!({ k: format!(" {id} ") });
            assert_eq!(medium_von(&d), Some(id), "{k}");
            assert_eq!(medien_kennungen(&d), vec![id], "{k}");
            let b = crate::inhalte::texte::Block { id: "b1".into(), art: "absatz".into(), text: String::new(), daten: Some(d) };
            assert_eq!(crate::inhalte::bloecke::medien_der_bloecke(&[b]), vec![("b1".to_string(), id)], "{k}");
        }
    }

    #[test]
    fn slugs_sind_lesbar_und_sicher() {
        assert_eq!(slug_aus("Über mich"), "ueber-mich");
        assert_eq!(slug_aus("  Stadtklima & Hitze!  "), "stadtklima-hitze");
        assert_eq!(slug_aus("../../etc/passwd"), "etc-passwd");
        assert_eq!(slug_aus("<script>"), "script");
        assert_eq!(slug_aus("Café crème"), "cafe-creme");
        assert_eq!(slug_aus("---"), "");
    }

    #[test]
    fn farben_werden_geprueft_und_aufgeloest() {
        assert!(ist_farbe("#0088b0"));
        assert!(!ist_farbe("#0088b0;}body{"));
        assert!(!ist_farbe("red"));
        let f = Farben { schema: "nacht".into(), eigene: EigeneFarben { hintergrund: "#000000".into(), text: "#ffffff".into(), akzent: "#ff0000".into() } };
        assert_eq!(f.wirksam(), ("#141414", "#f1efea", "#e9c46a"));
        let e = Farben { schema: "eigen".into(), ..f };
        assert_eq!(e.wirksam(), ("#000000", "#ffffff", "#ff0000"));
    }

    #[test]
    fn aeltere_staende_bekommen_das_kopfmenue_als_liste() {
        let (a, b, c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let seite = |id: Uuid, slug: &str, nav: &str| json!({ "id": id, "titel": slug, "slug": slug, "beschreibung": "", "navigation": nav, "revision": 1, "schutz": { "aktiv": false }, "bloecke": [] });
        let grund = |layout: &str| json!({ "name": "W", "sprache": "de", "adresse": "", "beschreibung": "", "theme": "linie",
            "farben": { "schema": "papier", "eigene": { "hintergrund": "#ffffff", "text": "#000000", "akzent": "#0000ff" } }, "blog": { "seiteId": b, "layout": layout } });
        // Format 6 mit Menüs: oberste Ebene (Seite, Blog, Suche) bleibt, Unterpunkte, freie
        // Adressen und das Fußmenü fallen weg; das Copyright und der Kontaktblock auch.
        let st = lesen(json!({ "format": 6, "website": grund("magazin"), "seiten": [seite(a, "/", "keine"), seite(b, "/blog", "kopf"), seite(c, "/x", "fuss")],
            "menues": { "kopf": [{ "id": "1", "art": "blog", "kinder": [{ "id": "2", "art": "seite", "ziel": c }] }, { "id": "3", "art": "url", "url": "https://x.example", "beschriftung": { "de": "X" } }, { "id": "4", "art": "suche" }],
                        "fuss": [{ "id": "5", "art": "seite", "ziel": c }] },
            "rahmen": { "copyright": { "de": "© Ich" }, "kontakt": { "text": { "de": "Hallo" } }, "logoZweit": { "sha256": "x", "breite": 1, "hoehe": 1 } } })).unwrap();
        assert_eq!(st.kopfmenue, vec![b.to_string(), "suche".to_string()]);
        assert_eq!(st.website.blog.layout, "raster");
        assert!(st.rahmen.ist_leer());
        // Wiederhergestellt (altes Format, schon angehoben): Das Kopfmenü bleibt.
        let mut wieder = serde_json::to_value(&st).unwrap();
        wieder["format"] = json!(6);
        wieder["website"]["blog"]["layout"] = json!("index");
        let wieder = lesen(wieder).unwrap();
        assert_eq!((wieder.kopfmenue, wieder.website.blog.layout.as_str()), (vec![b.to_string(), "suche".to_string()], "liste"));
    }

    #[test]
    fn medien_nur_ueber_kennungen() {
        let id = Uuid::new_v4();
        assert_eq!(medium_von(&json!({ "bild": id.to_string() })), Some(id));
        assert_eq!(medium_von(&json!({ "bild": "Karte.png", "bildId": id.to_string() })), Some(id));
        assert_eq!(medium_von(&json!({ "bild": "Karte.png", "medien": id.to_string() })), Some(id));
        assert_eq!(medium_von(&json!({ "bild": "Karte.png" })), None);
        assert_eq!(unverknuepftes_bild(&json!({ "bild": "Karte.png" })), Some("Karte.png"));
    }
}
