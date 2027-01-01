//! Die öffentliche Website als HTML, Atom-Feed und Sitemap, ausschließlich aus einem
//! veröffentlichten Stand. Alles, was aus Daten kommt, läuft durch `esc`; Adressen entstehen
//! nur aus geprüften Slugs, Hashes und geprüften Links.
//!
//! Die Website ist statisch (docs/UMBAU.md 12.2): Jede Seite ist ein Ordner mit `index.html`, jede
//! Adresse endet mit `/`. Sie hat eine Sprache (E3, `Umgebung::sprache`): Wörter der Website,
//! Navigation und Listen in dieser Sprache; Inhalte in der angezeigten Fassung mit deren `lang`
//! (siehe `sprachen`).

pub mod aufbau;
pub mod kontrast;
pub mod sentimental;
pub mod suche;

use super::stand::{self, Seite, Stand};
use super::themes::{self, Renderer, ThemeDefinition};
use crate::inhalte::bloecke::einbettung::{self, Anbieter};
use crate::inhalte::{inline, VeroeffentlichterText};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use uuid::Uuid;
use crate::zeit::Zeitpunkt;

/// Maskiert Text für HTML und XML (Inhalt und Attribute in doppelten Anführungszeichen).
pub fn esc(s: &str) -> String {
    let mut aus = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => aus.push_str("&amp;"),
            '<' => aus.push_str("&lt;"),
            '>' => aus.push_str("&gt;"),
            '"' => aus.push_str("&quot;"),
            '\'' => aus.push_str("&#39;"),
            // Steuerzeichen sind in XML 1.0 verboten und haben im HTML nichts verloren; ebenso
            // die Nichtzeichen U+FFFE und U+FFFF (und ihre Gegenstücke in allen Ebenen).
            c if (c as u32) < 0x20 && c != '\n' && c != '\t' && c != '\r' => {}
            c if (c as u32) & 0xFFFE == 0xFFFE => {}
            c => aus.push(c),
        }
    }
    aus
}

// ------------------------------------------------------------ Wörter der Oberfläche

pub struct Woerter {
    pub locale: &'static str,
    pub zum_inhalt: &'static str,
    pub hauptnavigation: &'static str,
    pub nicht_gefunden: &'static str,
    pub nicht_gefunden_text: &'static str,
    pub zur_startseite: &'static str,
    pub geschuetzt: &'static str,
    pub geschuetzt_text: &'static str,
    pub passwort: &'static str,
    pub oeffnen: &'static str,
    pub falsch: &'static str,
    /// Verschlüsselte Inhalte (E12): solange das Skript den Schlüssel rechnet.
    pub oeffnet: &'static str,
    /// Verschlüsselte Inhalte ohne Skript.
    pub ohne_skript: &'static str,
    pub keine_texte: &'static str,
    pub von: &'static str,
    pub kategorie: &'static str,
    pub kategorien: &'static str,
    pub alle_texte: &'static str,
    /// Überschrift der Gliederung eines Texts.
    pub gliederung: &'static str,
    pub email: &'static str,
    pub feed: &'static str,
    pub monate: [&'static str; 12],
    /// Ab 0.1.7: Attributtabelle, Galerie, Einbettung.
    pub datum: &'static str,
    pub grossansicht: &'static str,
    pub datenschutz: &'static str,
    /// Ab 0.4.0: geschützte Beiträge (Passwortfenster, Zeichen in Listen: sichtbar kurz,
    /// vorgelesen lang).
    pub geschuetzt_beitrag: &'static str,
    pub marke_geschuetzt: &'static str,
    pub marke_geschuetzt_lang: &'static str,
    /// Website-Baukasten: das hervorgehobene Angebot (Zeichen in Worten, nicht nur in Farbe).
    pub empfohlen: &'static str,
}

const DE: Woerter = Woerter {
    locale: "de_DE",
    zum_inhalt: "Zum Inhalt springen",
    hauptnavigation: "Hauptnavigation",
    nicht_gefunden: "Seite nicht gefunden",
    nicht_gefunden_text: "Diese Adresse gibt es auf dieser Website nicht (mehr).",
    zur_startseite: "Zur Startseite",
    geschuetzt: "Diese Seite ist passwortgeschützt.",
    geschuetzt_text: "Bitte gib das Passwort ein, das du bekommen hast.",
    passwort: "Passwort",
    oeffnen: "Öffnen",
    falsch: "Das Passwort stimmt nicht.",
    oeffnet: "Wird geöffnet …",
    ohne_skript: "Diesen Inhalt öffnet ein Skript im Browser. Bitte erlaube JavaScript für diese Seite.",
    keine_texte: "Noch keine Texte veröffentlicht.",
    von: "Von",
    kategorie: "Kategorie",
    kategorien: "Kategorien",
    alle_texte: "Alle Texte",
    gliederung: "Inhalt",
    email: "E-Mail",
    feed: "Neue Texte (Atom-Feed)",
    datum: "Datum",
    grossansicht: "Bild in voller Größe",
    datenschutz: "Mehr dazu in der Datenschutzerklärung",
    geschuetzt_beitrag: "Dieser Beitrag ist passwortgeschützt.",
    marke_geschuetzt: "Geschützt",
    marke_geschuetzt_lang: "Passwortgeschützt",
    empfohlen: "Empfohlen",
    monate: ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"],
};

const EN: Woerter = Woerter {
    locale: "en_US",
    zum_inhalt: "Skip to content",
    hauptnavigation: "Main navigation",
    nicht_gefunden: "Page not found",
    nicht_gefunden_text: "This address does not exist on this website (any more).",
    zur_startseite: "Go to the home page",
    geschuetzt: "This page is password protected.",
    geschuetzt_text: "Please enter the password you were given.",
    passwort: "Password",
    oeffnen: "Open",
    falsch: "The password is not correct.",
    oeffnet: "Opening …",
    ohne_skript: "A script in your browser opens this content. Please allow JavaScript for this page.",
    keine_texte: "No texts published yet.",
    von: "By",
    kategorie: "Category",
    kategorien: "Categories",
    alle_texte: "All texts",
    gliederung: "Contents",
    email: "Email",
    feed: "New texts (Atom feed)",
    datum: "Date",
    grossansicht: "Full-size image",
    datenschutz: "More in the privacy policy",
    geschuetzt_beitrag: "This post is password protected.",
    marke_geschuetzt: "Protected",
    marke_geschuetzt_lang: "Password protected",
    empfohlen: "Recommended",
    monate: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
};

const FR: Woerter = Woerter {
    locale: "fr_FR",
    zum_inhalt: "Aller au contenu",
    hauptnavigation: "Navigation principale",
    nicht_gefunden: "Page introuvable",
    nicht_gefunden_text: "Cette adresse n’existe pas (ou plus) sur ce site.",
    zur_startseite: "Aller à l’accueil",
    geschuetzt: "Cette page est protégée par un mot de passe.",
    geschuetzt_text: "Saisis le mot de passe que tu as reçu.",
    passwort: "Mot de passe",
    oeffnen: "Ouvrir",
    falsch: "Le mot de passe est incorrect.",
    oeffnet: "Ouverture …",
    ohne_skript: "Un script dans le navigateur ouvre ce contenu. Merci d’autoriser JavaScript pour cette page.",
    keine_texte: "Aucun texte publié pour l’instant.",
    von: "Par",
    kategorie: "Catégorie",
    kategorien: "Catégories",
    alle_texte: "Tous les textes",
    gliederung: "Sommaire",
    email: "E-mail",
    feed: "Nouveaux textes (flux Atom)",
    datum: "Date",
    grossansicht: "Image en taille réelle",
    datenschutz: "Plus d’informations dans la politique de confidentialité",
    geschuetzt_beitrag: "Cet article est protégé par un mot de passe.",
    marke_geschuetzt: "Protégé",
    marke_geschuetzt_lang: "Protégé par mot de passe",
    empfohlen: "Recommandé",
    monate: ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"],
};

const ES: Woerter = Woerter {
    locale: "es_ES",
    zum_inhalt: "Saltar al contenido",
    hauptnavigation: "Navegación principal",
    nicht_gefunden: "Página no encontrada",
    nicht_gefunden_text: "Esta dirección no existe (o ya no existe) en este sitio.",
    zur_startseite: "Ir a la página de inicio",
    geschuetzt: "Esta página está protegida con contraseña.",
    geschuetzt_text: "Introduce la contraseña que has recibido.",
    passwort: "Contraseña",
    oeffnen: "Abrir",
    falsch: "La contraseña no es correcta.",
    oeffnet: "Abriendo …",
    ohne_skript: "Un script del navegador abre este contenido. Permite JavaScript para esta página.",
    keine_texte: "Aún no hay textos publicados.",
    von: "Por",
    kategorie: "Categoría",
    kategorien: "Categorías",
    alle_texte: "Todos los textos",
    gliederung: "Índice",
    email: "Correo",
    feed: "Textos nuevos (feed Atom)",
    datum: "Fecha",
    grossansicht: "Imagen a tamaño completo",
    datenschutz: "Más información en la política de privacidad",
    geschuetzt_beitrag: "Esta entrada está protegida con contraseña.",
    marke_geschuetzt: "Protegido",
    marke_geschuetzt_lang: "Protegido con contraseña",
    empfohlen: "Recomendado",
    monate: ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
};

pub fn woerter(sprache: &str) -> &'static Woerter {
    match sprache {
        "en" => &EN,
        "fr" => &FR,
        "es" => &ES,
        _ => &DE,
    }
}

/// Ein Datum in der Sprache der Website („3. November 2026“), in der Ortszeit mit dem Versatz
/// `versatz_minuten` zur UTC (östlich positiv; `VeroeffentlichterText::versatz_minuten`): Ein
/// Beitrag für den 1. März, 0 Uhr in Mitteleuropa (28. Februar, 23 Uhr UTC), trägt den 1. März.
/// Der Bau rechnet nur mit dieser Zahl, nie mit der Zeitzone des Rechners; `<time datetime>`
/// bleibt der Zeitpunkt in UTC.
pub fn datum(d: Zeitpunkt, versatz_minuten: i32, sprache: &str) -> String {
    let d = d + crate::zeit::Dauer::minuten(i64::from(versatz_minuten));
    let m = woerter(sprache).monate[d.monat() as usize - 1];
    match sprache {
        "en" => format!("{m} {}, {}", d.tag(), d.jahr()),
        "fr" => format!("{} {m} {}", d.tag(), d.jahr()),
        "es" => format!("{} de {m} de {}", d.tag(), d.jahr()),
        _ => format!("{}. {m} {}", d.tag(), d.jahr()),
    }
}

fn zeit(d: Zeitpunkt) -> String { d.rfc3339_sekunden() }

// ------------------------------------------------------------ Umgebung und Rahmen

/// Alles, was eine Darstellung braucht: der veröffentlichte Stand und die öffentliche Adresse.
pub struct Umgebung<'a> {
    pub stand: &'a Stand,
    pub erstellt: Zeitpunkt,
    /// Absolute Grundadresse ohne Schrägstrich am Ende (für Feed, Sitemap, Open Graph).
    pub basis: String,
    /// Was sofort wirkt, nicht erst mit der nächsten Veröffentlichung.
    pub optionen: Optionen,
    /// Die Sprache der Website (`website.sprache` des Stands).
    pub sprache: String,
    /// Welche Datei entsteht (Adresse, Einbettung, Seite einer Liste).
    pub anfrage: Anfrage,
    /// Was die Darstellung beim Zeichnen sammelt (Anbieter, Einbettungen, erstes Bild, Formular).
    pub sammler: Sammler,
    /// Die Adressen der Dateien der statischen Ausgabe.
    pub statisch: &'a Statisch,
}

/// Welche Datei der statischen Ausgabe die Darstellung zeichnet.
#[derive(Clone, Debug, Default)]
pub struct Anfrage {
    /// Die Adresse der Seite (`/blog/`, `/404.html`), für Links auf dieselbe Seite.
    pub pfad: String,
    /// Diese Einbettung erscheint geladen (`…/einbettung/<Block>/`, Zwei-Klick ohne Skript).
    pub einbettung: Option<String>,
    /// Der Inhalt wird verschlüsselt (E12). Einbettungen bekommen keine eigene Seite, ihr Rahmen
    /// liegt in einer Vorlage (`<template class="einbettung-vorlage">`).
    pub verschluesselt: bool,
}

/// Was eine Darstellung beim Zeichnen sammelt: die eingebetteten Anbieter (für `frame-src` und
/// das Skript), die Einbettungen, ob das erste große Bild schon steht und ob ein Kontaktformular
/// annimmt.
#[derive(Default)]
pub struct Sammler {
    anbieter: Mutex<BTreeSet<Anbieter>>,
    erstes_bild: AtomicBool,
    /// Kennungen der Einbettungen, deren Vorschau die Seite zeigt (statisch je ein eigener Ordner
    /// mit geladenem Rahmen).
    einbettungen: Mutex<Vec<String>>,
    /// Die Seite zeigt ein Kontaktformular, das annimmt: dazu `briefkasten.js`.
    briefkasten: AtomicBool,
}

impl Sammler {
    fn anbieter_merken(&self, a: Anbieter) { if let Ok(mut m) = self.anbieter.lock() { m.insert(a); } }
    fn einbettung_merken(&self, block: &str) { if let Ok(mut m) = self.einbettungen.lock() { if !m.iter().any(|b| b == block) { m.push(block.to_string()); } } }
    /// Die Einbettungen der Seite, in der Reihenfolge ihres Erscheinens.
    pub fn einbettungen(&self) -> Vec<String> { self.einbettungen.lock().map(|m| m.clone()).unwrap_or_default() }
    /// Ist das das erste große Bild? (Danach nie wieder.)
    fn erstes_bild(&self) -> bool { !self.erstes_bild.swap(true, Ordering::Relaxed) }
    /// Ein Kontaktformular, das annimmt, steht auf der Seite.
    pub(in crate::website) fn briefkasten_merken(&self) { self.briefkasten.store(true, Ordering::Relaxed); }
    fn briefkasten(&self) -> bool { self.briefkasten.load(Ordering::Relaxed) }
    /// Die Ursprünge der eingebetteten Anbieter (für `frame-src`).
    fn urspruenge(&self) -> Vec<&'static str> { self.anbieter.lock().map(|m| m.iter().map(|a| a.ursprung()).collect()).unwrap_or_default() }
}

/// Die statische Ausgabe (docs/UMBAU.md 12.2): Theme-Dateien und Bilder tragen ihre Prüfsumme im
/// Namen. Farben und Bildregeln stehen in `website-<sha>.css` ([`website_stil`]). Die Richtlinie
/// steht zusätzlich als `<meta>` in jeder Seite.
#[derive(Clone, Debug, Default)]
pub struct Statisch {
    /// Die Adresse jeder Datei nach ihrem Namen: Theme-Dateien wie in `themes` (`basis.css`,
    /// `linie.css`), dazu `textbausteine.css`, `website.css` und mit eigenen Schriften `schriften.css`.
    pub dateien: BTreeMap<String, String>,
    /// `upgrade-insecure-requests` im `<meta>`: im Bau immer (HTTPS ist erzwungen), in der
    /// Vorschau des Entwurfs über HTTP nie.
    pub https: bool,
}

/// Die Endung eines Bilds nach seinem Medientyp (`medien::BILDTYPEN`).
pub fn bild_endung(typ: &str) -> &'static str {
    match typ.split(';').next().unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/gif" => "gif",
        "image/webp" => "webp",
        _ => "bin",
    }
}

/// Der Name eines Bilds im Web-Ordner: `medien/<sha256>-<breite>.<endung>` (SICHERHEIT 6.1),
/// ohne bekannte Breite (Stände vor 0.1.7) `medien/<sha256>.<endung>`.
pub fn medien_datei(sha: &str, breite: Option<u32>, typ: &str) -> String {
    match breite {
        Some(b) => format!("medien/{sha}-{b}.{}", bild_endung(typ)),
        None => format!("medien/{sha}.{}", bild_endung(typ)),
    }
}

/// Eine Adresse der statischen Ausgabe: Seiten enden mit `/`. Dateien (letzter Teil mit Punkt),
/// Abfrage und Anker bleiben, wie sie sind.
pub(crate) fn mit_schraegstrich(a: String) -> String {
    let ende = a.find(['?', '#']).unwrap_or(a.len());
    let pfad = &a[..ende];
    if pfad.is_empty() || pfad.ends_with('/') || pfad.rsplit('/').next().is_some_and(|t| t.contains('.')) { return a; }
    format!("{pfad}/{}", &a[ende..])
}

/// Die Adresse einer Datei des Themes (`basis.css`, `suche.js`) mit der Prüfsumme im Namen.
fn theme_adresse(u: &Umgebung, name: &str) -> String {
    u.statisch.dateien.get(name).cloned().unwrap_or_else(|| format!("/theme/{name}"))
}

/// Der Bildausschnitt eines Mediums, wenn er nicht die Mitte ist.
fn fokus_von(m: &stand::Medium) -> Option<stand::Fokus> { m.fokus.filter(|f| f.x <= 100 && f.y <= 100 && (f.x, f.y) != (50, 50)) }

/// Der Inhalt von `website-<sha>.css` aus dem öffentlichen Stand (`ausgabe::oeffentlicher_stand`):
/// die Farben, dazu für alle Bilder, die die Website öffentlich zeigt
/// (`stand::oeffentlich_gezeigt`), auf einmal Bildausschnitt und Seitenverhältnis als Klassen
/// (sortiert; die CSP erlaubt keine Stilattribute). So nennt jede Seite dieselbe Datei, und ihr
/// Name steht fest, bevor die erste Seite entsteht. Bilder nur verschlüsselter Inhalte und nur
/// anderer Sprachen fehlen: Die Datei liegt offen, und eine Regel wie `.sv-167` verriete das Format
/// eines Bildes, das niemand ohne Passwort sehen soll; im geöffneten Inhalt gelten dann die
/// Vorgaben des Themes (Mitte, sein Seitenverhältnis). Nur Zahlen, die das Programm selbst bildet.
pub fn website_stil(s: &Stand) -> String {
    let gezeigt = stand::oeffentlich_gezeigt(s);
    let medien = || s.medien.iter().filter(|(id, _)| gezeigt.contains(id)).map(|(_, m)| m);
    let fokus: BTreeSet<(u8, u8)> = medien().filter_map(fokus_von).map(|f| (f.x, f.y)).collect();
    let verhaeltnisse: BTreeSet<u32> = medien().filter_map(|m| m.seitenverhaeltnis()).collect();
    let mut stil = farbstil(s);
    for (x, y) in fokus {
        let _ = write!(stil, ".fokus-{x}-{y}{{object-position:{x}% {y}%;--fokus-x:{x}%;--fokus-y:{y}%}}");
    }
    for v in verhaeltnisse {
        let _ = write!(stil, ".sv-{v}{{--sv:{}.{:02}}}", v / 100, v % 100);
    }
    if theme_von(s).tiefe_farben { stil.push_str(&tiefe_farben(s)); }
    stil.push('\n');
    stil
}

impl<'a> Umgebung<'a> {
    pub fn neu(stand: &'a Stand, erstellt: Zeitpunkt, basis: String, optionen: Optionen, statisch: &'a Statisch) -> Umgebung<'a> {
        Umgebung { stand, erstellt, basis, optionen, sprache: stand.website.sprache.clone(), anfrage: Anfrage::default(), sammler: Sammler::default(), statisch }
    }
}

impl Umgebung<'_> {
    fn w(&self) -> &'static Woerter { woerter(&self.sprache) }
    /// Die Adresse von `pfad`, wie der Stand ihn nennt (`/`, `/blog`, `/beitraege/x`): Seiten
    /// enden mit `/` ([`mit_schraegstrich`]).
    pub fn adresse(&self, pfad: &str) -> String { mit_schraegstrich(pfad.to_string()) }
    /// Die Adresse eines Bilds: der Dateiname mit Breite und Endung ([`medien_datei`]).
    pub fn bild_adresse(&self, sha: &str, breite: Option<u32>, typ: &str) -> String { format!("/{}", medien_datei(sha, breite, typ)) }
    /// Die Adresse der Kopie eines Mediums (das Bild in voller Größe).
    pub fn kopie_adresse(&self, m: &stand::Medium) -> String { self.bild_adresse(&m.sha256, m.breite, &m.typ) }
    /// Die Adresse eines Logos (die Endung nach seiner Bildart).
    pub fn logo_adresse(&self, l: &stand::Logo) -> String { self.bild_adresse(&l.sha256, Some(l.breite), &l.typ) }
    fn medium_url(&self, id: Uuid) -> Option<String> { self.stand.medien.get(&id).map(|m| self.kopie_adresse(m)) }
    /// Alternativtext: der eigene des Bausteins, sonst die Beschreibung aus der Bibliothek.
    fn alt(&self, d: &Value) -> String {
        let eigen = feld(d, "alt");
        if !eigen.is_empty() { return eigen.to_string(); }
        stand::medium_von(d).and_then(|id| self.stand.medien.get(&id)).map(|m| m.alt.clone()).unwrap_or_default()
    }
}

/// Ein fertiges HTML-Dokument und die Rahmen der eingebetteten Anbieter, die die Richtlinie
/// erlauben muss (nur nach dem Klick geladen, aber die Erlaubnis gilt für die ganze Antwort).
pub struct Dokument {
    pub html: String,
    pub rahmen: Vec<&'static str>,
}

pub(in crate::website) struct Kopf<'a> {
    titel: String,
    beschreibung: &'a str,
    /// Der Pfad, wie der Stand ihn nennt (für `canonical` und das Menü).
    ort: String,
    /// Eine andere Adresse für `canonical` als die von `ort` (weitere Seiten einer Liste).
    kanonisch: Option<String>,
    og_typ: &'static str,
    bild: Option<String>,
    zusatz: String,
    aktuell: Option<Uuid>,
    noindex: bool,
    /// Den Menüpunkt dieser Seite markieren (`aria-current`); nicht auf der Fehlerseite.
    markieren: bool,
    /// Die Seite trägt einen verschlüsselten Inhalt (E12): dazu `entschluesseln.js`.
    entschluesseln: bool,
    /// Die Suchseite (E19): dazu `suche.js`, das den Index lädt.
    suche: bool,
}

impl<'a> Kopf<'a> {
    fn neu(titel: String, beschreibung: &'a str, ort: String) -> Kopf<'a> {
        Kopf { titel, beschreibung, ort, kanonisch: None, og_typ: "website", bild: None, zusatz: String::new(), aktuell: None, noindex: false, markieren: true, entschluesseln: false, suche: false }
    }
}

/// Helligkeit einer `#rrggbb`-Farbe (0 dunkel bis 1 hell), für `color-scheme`.
fn helligkeit(f: &str) -> f32 {
    if !stand::ist_farbe(f) { return 1.0; }
    let k = |i: usize| u8::from_str_radix(&f[i..i + 2], 16).unwrap_or(255) as f32 / 255.0;
    0.2126 * k(1) + 0.7152 * k(3) + 0.0722 * k(5)
}

/// Die Hintergrundfarbe für `<meta name="theme-color">`, geprüft wie in `farbstil`.
fn themefarbe(s: &Stand) -> &str {
    let bg = s.website.farben.wirksam().0;
    if stand::ist_farbe(bg) { bg } else { "#f3f2f2" }
}

/// Der Anfang von `website.css`: die drei geprüften Farben als Variablen.
fn farbstil(s: &Stand) -> String {
    let (bg, fg, acc) = s.website.farben.wirksam();
    // Geprüft beim Speichern; hier noch einmal, weil der Stand aus der Datenbank kommt.
    let sicher = |f: &str, ersatz: &str| if stand::ist_farbe(f) { f.to_string() } else { ersatz.to_string() };
    let bg = sicher(bg, "#f3f2f2");
    let fg = sicher(fg, "#201e1d");
    let acc = sicher(acc, "#0088b0");
    let schema = if helligkeit(&bg) < 0.4 { "dark" } else { "light" };
    // Wo der Knopf (Hintergrund wie --f-a700 in basis.css) zu wenig Kontrast zur Schrift hätte
    // (etwa im Schema „sand“), eine dunklere Mischung derselben Farben; sonst nichts.
    let knopf = kontrast::knopf_stil(&bg, &fg, &acc);
    format!(":root{{--farbe-hintergrund:{bg};--farbe-text:{fg};--farbe-akzent:{acc};{knopf}color-scheme:{schema}}}")
}

fn absolut(basis: &str, pfad: &str) -> String { format!("{basis}{pfad}") }

/// Das aktive Theme eines Stands (`themes::wirksam`): nur bekannte Kennungen, sonst das
/// Standard-Theme.
pub(in crate::website) fn theme_von(s: &Stand) -> &'static ThemeDefinition { themes::wirksam(&s.website.theme) }

/// `--f-tief` und `--f-hell`: die dunklere und die hellere von Hintergrund und Text, für Rollen,
/// die in jedem Farbschema dunkel sein sollen (der Schatten eines Panels). CSS kann zwei Farben nicht
/// nach Helligkeit wählen; `basis.css` setzt deshalb die Vorgabe der hellen Schemata
/// (`--f-fg` und `--f-bg`), und `website.css` ersetzt sie aus den geprüften Farben.
fn tiefe_farben(s: &Stand) -> String {
    let (bg, fg, _) = s.website.farben.wirksam();
    if !stand::ist_farbe(bg) || !stand::ist_farbe(fg) { return String::new(); }
    let (tief, hell) = if helligkeit(bg) < helligkeit(fg) { (bg, fg) } else { (fg, bg) };
    format!(":root{{--f-tief:{tief};--f-hell:{hell}}}")
}

/// Der Anfang jedes HTML-Dokuments bis einschließlich Sprunglink und Hinweisleiste, für alle
/// Seitenrahmen gleich (`rahmen` und der eigene Rahmen von Sentimental, `sentimental::rahmen`).
pub(in crate::website) struct HtmlKopf {
    pub html: String,
    pub rahmen: Vec<&'static str>,
    /// Wer den Rest des Dokuments zeichnet.
    pub renderer: Renderer,
}

/// Kopf mit Meta-Angaben, Richtlinie, Stylesheets und Skripten, dazu `<body>`, Sprunglink und
/// Hinweisleiste. `platz`: geschätzte Länge des übrigen Dokuments.
pub(in crate::website) fn html_kopf(u: &Umgebung, k: &Kopf, platz: usize) -> HtmlKopf {
    let w = u.w();
    let name = u.stand.website.name.as_str();
    let definition = theme_von(u.stand);
    let basis = u.basis.as_str();
    let rahmen_von = u.sammler.urspruenge();
    // Skripte nur, wo sie etwas verbessern: bei Einbettungen und auf der Suchseite.
    let skripte = !rahmen_von.is_empty() || k.suche;
    let mut h = String::with_capacity(platz + 4096);
    let _ = write!(h, "<!doctype html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n", esc(&u.sprache));
    // Die Richtlinie gilt auch ohne `.htaccess` (SICHERHEIT 6.3), gleich nach dem Zeichensatz.
    let _ = writeln!(h, "<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">", esc(&super::richtlinie::csp(&rahmen_von, u.statisch.https, super::richtlinie::Fuer::Meta)));
    h.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    let _ = writeln!(h, "<title>{}</title>", esc(&k.titel));
    if !k.beschreibung.trim().is_empty() {
        let _ = writeln!(h, "<meta name=\"description\" content=\"{}\">", esc(k.beschreibung.trim()));
    }
    if k.noindex {
        h.push_str("<meta name=\"robots\" content=\"noindex\">\n");
    } else if !basis.is_empty() {
        let url = absolut(basis, &k.kanonisch.clone().unwrap_or_else(|| u.adresse(&k.ort)));
        let _ = writeln!(h, "<link rel=\"canonical\" href=\"{}\">", esc(&url));
        let _ = writeln!(h, "<meta property=\"og:url\" content=\"{}\">", esc(&url));
    }
    let _ = writeln!(h, "<meta property=\"og:type\" content=\"{}\">", k.og_typ);
    let _ = writeln!(h, "<meta property=\"og:title\" content=\"{}\">", esc(&k.titel));
    if !name.is_empty() { let _ = writeln!(h, "<meta property=\"og:site_name\" content=\"{}\">", esc(name)); }
    if !k.beschreibung.trim().is_empty() { let _ = writeln!(h, "<meta property=\"og:description\" content=\"{}\">", esc(k.beschreibung.trim())); }
    let _ = writeln!(h, "<meta property=\"og:locale\" content=\"{}\">", w.locale);
    if let Some(b) = &k.bild {
        let _ = writeln!(h, "<meta property=\"og:image\" content=\"{}\">", esc(&absolut(basis, b)));
    }
    h.push_str(&k.zusatz);
    if !k.noindex && !u.optionen.wartung {
        let _ = writeln!(h, "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"{}\" href=\"{}\">", esc(w.feed), esc(&u.adresse("/feed.xml")));
    }
    let datei = |name: &str| esc(&theme_adresse(u, name));
    let _ = writeln!(h, "<link rel=\"stylesheet\" href=\"{}\">\n<link rel=\"stylesheet\" href=\"{}\">", datei("basis.css"), datei(&format!("{}.css", definition.stil.name)));
    let _ = writeln!(h, "<link rel=\"stylesheet\" href=\"{}\">", datei("textbausteine.css"));
    if skripte {
        let _ = writeln!(h, "<script src=\"{}\" defer></script>", datei("basis.js"));
    }
    // Nach den anderen: Es meldet entschlüsselte Inhalte (`publisher:inhalt`), wenn sie bereitstehen.
    if k.entschluesseln { let _ = writeln!(h, "<script src=\"{}\" defer></script>", datei("entschluesseln.js")); }
    if k.suche { let _ = writeln!(h, "<script src=\"{}\" defer></script>", datei("suche.js")); }
    // Nur, wenn der Bau das Skript mitbringt: Sonst bleibt das Formular verborgen.
    if u.sammler.briefkasten() && u.statisch.dateien.contains_key("briefkasten.js") {
        let _ = writeln!(h, "<script src=\"{}\" defer></script>", datei("briefkasten.js"));
    }
    h.push_str(favicon_links(u));
    let _ = writeln!(h, "<meta name=\"theme-color\" content=\"{}\">", esc(themefarbe(u.stand)));
    // Farben und Bildregeln stehen in einer eigenen Datei (keine Inline-Stile, SICHERHEIT 6.3).
    // Das eigene Design als Klassen (`design::Design::klassen`); mit allen Vorgaben keine. Die Dateien
    // und Regeln eigener Schriften stehen in `schriften.css`, die es nur mit einer Wahl gibt.
    if u.statisch.dateien.contains_key("schriften.css") { let _ = writeln!(h, "<link rel=\"stylesheet\" href=\"{}\">", datei("schriften.css")); }
    let _ = write!(h, "<link rel=\"stylesheet\" href=\"{}\">\n</head>\n<body class=\"theme-{}{}\">\n", datei("website.css"), definition.kennung, u.stand.website.design.klassen());
    let _ = writeln!(h, "<a class=\"sprung\" href=\"#inhalt\">{}</a>", esc(w.zum_inhalt));
    h.push_str(&leiste(u));
    HtmlKopf { html: h, rahmen: rahmen_von, renderer: definition.renderer }
}

/// Der Rahmen jeder HTML-Seite: Kopf mit Meta-Angaben, Navigation, Inhalt, Fuß. Sentimental hat
/// einen eigenen Rahmen.
fn rahmen(u: &Umgebung, k: Kopf, main: &str) -> Dokument {
    let kopf = html_kopf(u, &k, main.len());
    if kopf.renderer == Renderer::Sentimental { return sentimental::rahmen(u, &k, main, kopf); }
    let name = u.stand.website.name.as_str();
    let HtmlKopf { html: mut h, rahmen: rahmen_von, .. } = kopf;

    // Kopf mit Marke (Name oder Logo) und Kopfmenü
    h.push_str("<header class=\"kopf\">\n<div class=\"kopf-innen\">\n");
    h.push_str(&aufbau::marke(u, name, &u.adresse("/")));
    h.push_str(&aufbau::menue_html(u, &k));
    h.push_str("</div>\n</header>\n");
    let _ = write!(h, "<main id=\"inhalt\" class=\"inhalt\">\n{main}\n</main>\n");

    // Fuß: „© Jahr Name“, auf Wunsch E-Mail und Telefon, Impressum und Datenschutzerklärung (auf
    // jeder Seite), Social-Media-Links, der Hinweis auf Publisher. Keine Anmeldung: Die Website hat
    // keine Verwaltung (docs/UMBAU.md, E4).
    h.push_str("<footer class=\"fuss\">\n<div class=\"fuss-innen\">\n");
    let _ = writeln!(h, "<p class=\"fuss-name\">{}</p>", esc(&aufbau::copyright(u, name)));
    h.push_str(&aufbau::kontakt_html(u));
    h.push_str(&aufbau::recht_html(u));
    h.push_str(&aufbau::sozial_html(u));
    h.push_str(&publisher_hinweis(u));
    h.push_str("</div>\n</footer>\n</body>\n</html>\n");
    Dokument { html: h, rahmen: rahmen_von }
}

// ------------------------------------------------------------ Hilfen für Bausteine

pub(super) fn feld<'a>(d: &'a Value, k: &str) -> &'a str { d.get(k).and_then(Value::as_str).map(str::trim).unwrap_or("") }

/// Absätze aus Text: Leerzeilen trennen Absätze, einfache Zeilenumbrüche bleiben erhalten.
pub(super) fn absaetze(text: &str, klasse: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let mut aus = String::new();
    let attr = if klasse.is_empty() { String::new() } else { format!(" class=\"{klasse}\"") };
    for a in text.split("\n\n").map(str::trim).filter(|a| !a.is_empty()) {
        let _ = writeln!(aus, "<p{attr}>{}</p>", esc(a).replace('\n', "<br>\n"));
    }
    aus
}

/// Ein Ziel auf dieser Website: genau ein `/` am Anfang, kein `//` und kein `\\` irgendwo, keine
/// Steuerzeichen und kein Leerraum. Nur solche Ziele stehen in Links, die aus der Anfrage oder
/// einer Leiste kommen, und in `action`; alles andere könnte ein Browser als fremden Host lesen (`//evil.example`,
/// `/\\evil.example`).
pub(crate) fn lokales_ziel(z: &str) -> Option<&str> {
    // Nur der Pfad entscheidet über den Host; eine Abfrage wie `?q=//x` bleibt erlaubt.
    let pfad = z.split(['?', '#']).next().unwrap_or("");
    let ok = pfad.starts_with('/') && !pfad.contains("//") && !pfad.contains('\\') && !z.chars().any(|c| c.is_control() || c.is_whitespace());
    ok.then_some(z)
}

/// Wie `lokales_ziel`, sonst die Startseite.
pub(crate) fn lokal_oder_start(z: &str) -> &str { lokales_ziel(z).unwrap_or("/") }

/// Ein Link aus Bausteindaten: nur eigene Pfade, http(s) und mailto, sonst keiner.
fn sicherer_link(l: &str) -> Option<&str> {
    let l = l.trim();
    if l.is_empty() || l.chars().any(|c| c.is_whitespace() || c.is_control()) { return None; }
    let ok = (l.starts_with('/') && !l.starts_with("//") && !l.starts_with("/\\"))
        || l.starts_with("https://")
        || l.starts_with("http://")
        || (l.starts_with("mailto:") && l.contains('@'));
    ok.then_some(l)
}

/// Ein eigener Link aus Bausteindaten: Startseite, Seiten, Texte und Listen dieser Website
/// bekommen den `/` am Ende ihrer Adresse (`/blog` führt zu `/blog/`). Fremde Adressen und
/// Dateien bleiben.
fn eigener_link(u: &Umgebung, l: &str) -> String {
    if !l.starts_with('/') { return l.to_string(); }
    let pfad = l.split(['?', '#']).next().unwrap_or(l);
    let eigen = pfad == "/" || pfad == "/feed.xml" || ["/beitraege/", "/kategorie/"].iter().any(|p| pfad.starts_with(p)) || u.stand.seite_mit_slug(pfad).is_some();
    if eigen { format!("{}{}", u.adresse(pfad), &l[pfad.len()..]) } else { l.to_string() }
}

fn ist_email(e: &str) -> bool {
    let e = e.trim();
    match e.split_once('@') {
        Some((a, b)) => !a.is_empty() && b.contains('.') && !e.chars().any(|c| c.is_whitespace() || "<>\"'(),;:\\[]".contains(c)),
        None => false,
    }
}

/// Ein Bild oder (wenn keins verknüpft ist) eine ruhige Fläche, wie es der Editor ankündigt.
fn bild(u: &Umgebung, d: &Value, klasse: &str, vorne: bool) -> String {
    let alt = u.alt(d);
    let k = if klasse.is_empty() { "bild".to_string() } else { format!("bild {klasse}") };
    match stand::medium_von(d).and_then(|id| bild_html(u, id, &alt, &k, vorne)) {
        Some(img) => img,
        None => format!("<div class=\"bild-platz {klasse}\" aria-hidden=\"true\"></div>"),
    }
}

/// Ein öffentliches Bild als `<img>`: Adresse der einen Datei des Betreibers (ohne Metadaten;
/// Publisher rechnet keine kleineren Größen, also kein `srcset`), Breite und Höhe (das
/// Seitenverhältnis steht damit vor dem Laden fest), dazu Klassen für Bildausschnitt
/// (`fokus-<x>-<y>`) und Seitenverhältnis (`sv-<Hundertstel>`), deren Regeln in `website.css` stehen.
/// Verzögert geladen außer dem ersten großen Bild weit oben (`vorne`). `None`: Das Medium steht
/// nicht in der Veröffentlichung.
fn bild_html(u: &Umgebung, id: Uuid, alt: &str, klasse: &str, vorne: bool) -> Option<String> {
    let m = u.stand.medien.get(&id)?;
    let mut klassen = klasse.to_string();
    if let Some(f) = fokus_von(m) { let _ = write!(klassen, " fokus-{}-{}", f.x, f.y); }
    if let Some(v) = m.seitenverhaeltnis() { let _ = write!(klassen, " sv-{v}"); }
    let mut h = format!("<img class=\"{}\" src=\"{}\"", esc(klassen.trim()), esc(&u.kopie_adresse(m)));
    if let (Some(b), Some(hh)) = (m.breite, m.hoehe) {
        let _ = write!(h, " width=\"{b}\" height=\"{hh}\"");
    }
    let _ = write!(h, " alt=\"{}\"", esc(alt));
    if vorne && u.sammler.erstes_bild() {
        h.push_str(" fetchpriority=\"high\">");
    } else {
        h.push_str(" loading=\"lazy\" decoding=\"async\">");
    }
    Some(h)
}

/// Das Bild eines Bausteins (`daten.medien`) in halber Breite mit seinem Alternativtext, wenn
/// die Veröffentlichung es enthält; für Bausteine, die ihr HTML selbst bauen (Kontaktformular).
pub(in crate::website) fn baustein_bild(u: &Umgebung, d: &Value, klasse: &str) -> Option<String> {
    bild_html(u, stand::medium_von(d)?, &u.alt(d), klasse, false)
}

/// Eine Galerie (Seiten und Texte): ein Raster aus Bildern mit Links auf das Bild in voller Größe (die
/// öffentliche Kopie), Bildunterschrift und Alternativtext. Im Feed (`feed` mit der
/// Grundadresse) nur die Bilder untereinander.
fn galerie_html(u: &Umgebung, d: &Value, block: &str, vorne: bool, feed: Option<&str>) -> String {
    let spalten = d.get("spalten").and_then(Value::as_u64).filter(|n| (1..=3).contains(n)).unwrap_or(2);
    let w = u.w();
    let mut eintraege = String::new();
    let mut n = 0;
    for (i, b) in d.get("bilder").and_then(Value::as_array).into_iter().flatten().enumerate() {
        let Some(id) = b.get("medien").and_then(Value::as_str).and_then(|s| Uuid::parse_str(s.trim()).ok()) else { continue };
        let Some(m) = u.stand.medien.get(&id) else { continue };
        let eigen = feld(b, "alt");
        let alt = if eigen.is_empty() { m.alt.as_str() } else { eigen };
        let unterschrift = feld(b, "unterschrift");
        let figcaption = if unterschrift.is_empty() { String::new() } else { format!("<figcaption class=\"galerie-unterschrift\">{}</figcaption>", inline::html(unterschrift, d, &format!("p{i}_u"))) };
        if let Some(basis) = feed {
            let _ = writeln!(eintraege, "<figure><img src=\"{}\" alt=\"{}\">{figcaption}</figure>", esc(&format!("{basis}{}", u.kopie_adresse(m))), esc(alt));
            continue;
        }
        let Some(img) = bild_html(u, id, alt, "galerie-bild", vorne && n == 0) else { continue };
        n += 1;
        let sv = m.seitenverhaeltnis().map(|v| format!(" sv-{v}")).unwrap_or_default();
        // Ohne Alternativtext braucht der Link selbst einen Namen.
        let name = if alt.trim().is_empty() { format!(" aria-label=\"{} {n}\"", esc(w.grossansicht)) } else { String::new() };
        let _ = writeln!(
            eintraege,
            "<li class=\"galerie-eintrag{sv}\"><figure class=\"galerie-figur\"><a class=\"galerie-link\" href=\"{}\"{name}>{img}</a>{figcaption}</figure></li>",
            esc(&u.kopie_adresse(m))
        );
    }
    if eintraege.is_empty() { return String::new(); }
    if feed.is_some() { return eintraege; }
    // Der Streifen: eine Reihe gleich hoher Bilder, die seitlich weiterläuft (ab Etappe 3).
    let anordnung = if feld(d, "anordnung") == "streifen" { "galerie-streifen".to_string() } else { format!("galerie-spalten-{spalten}") };
    format!("<div class=\"galerie {anordnung}\" id=\"galerie-{}\">\n<ul class=\"galerie-raster\">\n{eintraege}</ul>\n</div>\n", esc(block))
}

/// Wörter rund um Einbettungen in der Sprache der Website.
struct EinbettungsWoerter {
    hinweis: String,
    knopf: String,
    laedt: String,
    geladen: String,
    rahmen: String,
}

fn einbettungs_woerter(l: &str, a: Anbieter) -> EinbettungsWoerter {
    let n = a.name();
    let wer = if a.betreiber() == n { n.to_string() } else { format!("{n} ({})", a.betreiber()) };
    match l {
        "en" => EinbettungsWoerter {
            hinweis: format!("This content from {n} only loads if you choose to. Your browser then fetches data from {wer}, and the provider learns your IP address, for example."),
            knopf: format!("Load content from {n}"),
            laedt: format!("Loading content from {n} …"),
            geladen: format!("Content from {n} has loaded."),
            rahmen: format!("Embedded content from {n}"),
        },
        "fr" => EinbettungsWoerter {
            hinweis: format!("Ce contenu de {n} ne se charge que si tu le souhaites. Ton navigateur récupère alors des données chez {wer}, et le fournisseur apprend par exemple ton adresse IP."),
            knopf: format!("Charger le contenu de {n}"),
            laedt: format!("Chargement du contenu de {n} …"),
            geladen: format!("Le contenu de {n} est chargé."),
            rahmen: format!("Contenu intégré de {n}"),
        },
        "es" => EinbettungsWoerter {
            hinweis: format!("Este contenido de {n} solo se carga si tú lo decides. Entonces tu navegador obtiene datos de {wer} y el proveedor conoce, por ejemplo, tu dirección IP."),
            knopf: format!("Cargar el contenido de {n}"),
            laedt: format!("Cargando el contenido de {n} …"),
            geladen: format!("El contenido de {n} se ha cargado."),
            rahmen: format!("Contenido incrustado de {n}"),
        },
        _ => EinbettungsWoerter {
            hinweis: format!("Dieser Inhalt von {n} wird erst geladen, wenn du es möchtest. Dann ruft dein Browser Daten von {wer} ab, und der Anbieter erfährt dabei zum Beispiel deine IP-Adresse."),
            knopf: format!("Inhalt von {n} laden"),
            laedt: format!("Inhalt von {n} wird geladen …"),
            geladen: format!("Inhalt von {n} ist geladen."),
            rahmen: format!("Eingebetteter Inhalt von {n}"),
        },
    }
}

/// Die Seite mit der Datenschutzerklärung (für den Hinweis vor einer Einbettung): eine
/// ungeschützte Seite unter einer üblichen Adresse, sonst eine mit „Datenschutz“, „Privacy“,
/// „Confidentialité“ oder „Privacidad“ im Titel.
pub(crate) fn datenschutz_seite(seiten: &[Seite]) -> Option<&Seite> {
    const ADRESSEN: [&str; 9] = ["/datenschutz", "/datenschutzerklaerung", "/datenschutzhinweise", "/privacy", "/privacy-policy", "/confidentialite", "/politique-de-confidentialite", "/privacidad", "/politica-de-privacidad"];
    let offen = || seiten.iter().filter(|s| !s.schutz.aktiv);
    offen().find(|s| ADRESSEN.contains(&s.slug.as_str())).or_else(|| {
        offen().find(|s| {
            let t = s.titel.to_lowercase();
            ["datenschutz", "privacy", "confidentialité", "privacidad"].iter().any(|w| t.contains(w))
        })
    })
}

/// Die Datenschutzerklärung für Hinweise (Einbettung, Kontaktformular): zuerst die unter
/// Website › Angaben festgelegte (Seite oder Adresse), sonst eine öffentliche Seite unter
/// einer üblichen Adresse oder mit passendem Titel (`datenschutz_seite`). (Adresse, extern).
pub(crate) fn datenschutz_ziel(u: &Umgebung) -> Option<(String, bool)> {
    aufbau::datenschutz_link(u).or_else(|| datenschutz_seite(&u.stand.seiten).map(|s| (u.adresse(&s.slug), false)))
}

/// Eine Einbettung mit Zwei-Klick-Lösung. Zuerst nur eine Vorschaufläche ohne Rahmen und ohne
/// Adresse des Anbieters: Hinweis, Link zur Datenschutzerklärung und ein Link auf dieselbe Seite
/// mit geladenem Rahmen (`…/einbettung/<Block>/`, ein eigener Ordner; ohne Skript). Das Skript der
/// Website (`basis.js`) holt mit dem Klick diese Seite und tauscht die Vorschau gegen den Rahmen.
/// Die Adresse wird hier noch einmal gegen die Positivliste geprüft. Im Feed nur ein Link auf den
/// Text (`feed`: Adresse des Texts).
fn einbettung_html(u: &Umgebung, d: &Value, block: &str, feed: Option<&str>) -> String {
    let Some(e) = einbettung::normalisieren(feld(d, "adresse")) else { return String::new() };
    let titel = feld(d, "titel");
    let ew = einbettungs_woerter(&u.sprache, e.anbieter);
    let name = if titel.is_empty() { ew.rahmen.clone() } else { titel.to_string() };
    if let Some(ziel) = feed {
        return format!("<p><a href=\"{}\">{}</a></p>\n", esc(&format!("{ziel}#einbettung-{block}")), esc(&name));
    }
    u.sammler.anbieter_merken(e.anbieter);
    let a = e.anbieter;
    let art = if a.video() { "einbettung-video" } else { "einbettung-audio" };
    let unterschrift = if titel.is_empty() { String::new() } else { format!("<figcaption class=\"einbettung-titel\">{}</figcaption>\n", esc(titel)) };
    let kopf = format!("<figure class=\"einbettung einbettung-{0}\" id=\"einbettung-{1}\" data-einbettung=\"{0}\"", a.schluessel(), esc(block));
    let rahmen = || {
        let mut rahmen = format!("<iframe src=\"{}\" title=\"{}\" sandbox=\"{}\" referrerpolicy=\"{}\"", esc(&e.adresse), esc(&name), a.sandbox(), a.referrer());
        if !a.allow().is_empty() { let _ = write!(rahmen, " allow=\"{}\"", a.allow()); }
        if a.video() { rahmen.push_str(" allowfullscreen"); } else { let _ = write!(rahmen, " height=\"{}\"", e.hoehe); }
        rahmen.push_str("></iframe>");
        format!("<div class=\"einbettung-rahmen {art}\">{rahmen}</div>")
    };
    if u.anfrage.einbettung.as_deref() == Some(block) {
        return format!("{kopf} data-geladen=\"1\">\n{}\n{unterschrift}</figure>\n", rahmen());
    }
    // Die Kennung wird Teil eines Pfads; eine andere als die beim Speichern geprüfte erscheint nicht.
    if !kennung_sicher(block) { return String::new(); }
    // In verschlüsselten Inhalten (E12) gibt es keine Seite mit geladenem Rahmen: Er liegt in einer
    // Vorlage, die nichts lädt, bis `basis.js` sie nach dem Klick einsetzt.
    let mut vorlage = String::new();
    let link = if u.anfrage.verschluesselt {
        vorlage = format!("<template class=\"einbettung-vorlage\">{}</template>\n", rahmen());
        format!("#einbettung-{block}")
    } else {
        // Dieselbe Seite mit geladenem Rahmen als eigener Ordner (UMBAU 12.2).
        u.sammler.einbettung_merken(block);
        format!("{}einbettung/{block}/#einbettung-{block}", mit_schraegstrich(lokal_oder_start(&u.anfrage.pfad).to_string()))
    };
    let datenschutz = match datenschutz_ziel(u) {
        Some((a, extern_)) => format!(" <a class=\"einbettung-datenschutz\" href=\"{}\"{}>{}</a>.", esc(&a), if extern_ { " rel=\"noopener noreferrer\"" } else { "" }, esc(u.w().datenschutz)),
        None => String::new(),
    };
    format!(
        "{kopf} data-laedt=\"{}\" data-fertig=\"{}\">\n<div class=\"einbettung-vorschau {art}\">\n<p class=\"einbettung-anbieter\">{}</p>\n<p class=\"einbettung-hinweis\">{}{datenschutz}</p>\n<p class=\"einbettung-aktion\"><a class=\"knopf einbettung-laden\" href=\"{}\" rel=\"nofollow\">{}</a></p>\n</div>\n{vorlage}<p class=\"einbettung-status unsichtbar\" role=\"status\" aria-live=\"polite\"></p>\n{unterschrift}</figure>\n",
        esc(&ew.laedt),
        esc(&ew.geladen),
        esc(a.name()),
        esc(&ew.hinweis),
        esc(&link),
        esc(&ew.knopf)
    )
}

pub(super) fn ueberschrift(ebene: u8, text: &str, klasse: &str) -> String {
    if text.is_empty() { return String::new(); }
    let attr = if klasse.is_empty() { String::new() } else { format!(" class=\"{klasse}\"") };
    format!("<h{ebene}{attr}>{}</h{ebene}>\n", esc(text))
}

/// Wohin ein Knopf ohne eigenen Link führt: Aufruf zur ersten Seite mit Kontaktbaustein,
/// Aufmacher zur Blogseite, nie auf die Seite, auf der er steht. Ohne Ziel kein Knopf (keine
/// Knöpfe, die nichts tun).
fn knopf_ziel(u: &Umgebung, art: &str, d: &Value, seite: Option<&Seite>) -> Option<String> {
    if let Some(l) = sicherer_link(feld(d, "link")) { return Some(eigener_link(u, l)); }
    let ziel = match art {
        "aufruf" => u.stand.seiten.iter().find(|s| s.bloecke().iter().any(|x| x["art"] == super::kontaktformular::ART || x.pointer("/daten/kontakt") == Some(&Value::Bool(true)))),
        "aufmacher" => u.stand.blogseite(),
        _ => None,
    }?;
    seite.is_none_or(|s| ziel.id != s.id).then(|| u.adresse(&ziel.slug))
}

fn knopf(u: &Umgebung, art: &str, d: &Value, seite: Option<&Seite>) -> String {
    let cta = feld(d, "cta");
    if cta.is_empty() { return String::new(); }
    match knopf_ziel(u, art, d, seite) {
        Some(ziel) => format!("<p class=\"knopf-zeile\"><a class=\"knopf\" href=\"{}\">{}</a></p>\n", esc(&ziel), esc(cta)),
        None => String::new(),
    }
}

// ------------------------------------------------------------ Textlisten

fn teaser_bild(u: &Umgebung, t: &VeroeffentlichterText) -> Option<String> {
    u.stand.textbild(t).and_then(|id| u.medium_url(id))
}

/// Kategorie und Datum, dazu als eigene Gruppe (die nur als Ganzes umbricht) das Zeichen
/// „geschützt“.
fn metadaten(u: &Umgebung, t: &VeroeffentlichterText, mit_datum: bool) -> String {
    let mut teile = Vec::new();
    if let Some(k) = t.kategorien.first() { teile.push(esc(k)); }
    if mit_datum { teile.push(format!("<time datetime=\"{}\">{}</time>", zeit(t.veroeffentlicht_am), esc(&datum(t.veroeffentlicht_am, t.versatz_minuten, &u.sprache)))); }
    let marken = schutz_marke(u, t);
    let mut h = teile.join(" · ");
    // Ein gewöhnliches Leerzeichen davor: Es trennt in der Zeile und verschwindet beim Umbruch.
    if !marken.is_empty() { let _ = write!(h, "{}<span class=\"kicker-marken\">{marken}</span>", if h.is_empty() { "" } else { " " }); }
    h
}

/// Das Schloss eines geschützten Beitrags (ab 0.4.0), gefüllt in der Textfarbe.
const SCHLOSS: &str = "<svg class=\"schutz-symbol\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" focusable=\"false\"><path d=\"M7.5 10.5V7.5a4.5 4.5 0 0 1 9 0v3\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\"/><rect x=\"4.5\" y=\"10.5\" width=\"15\" height=\"11\" rx=\"2\" fill=\"currentColor\"/></svg>";

/// Das Zeichen „geschützt“ eines Beitrags in Listen, Kacheln und am Passwortfenster (ab 0.4.0),
/// sonst nichts: Schloss und kurzer Text in der Sprache der Website, vorgelesen der lange Text.
/// Gestalt aus `basis.css` (`.schutz-marke`, umrandet, in jedem Theme lesbar).
pub(super) fn schutz_marke(u: &Umgebung, t: &VeroeffentlichterText) -> String {
    if !t.geschuetzt() { return String::new(); }
    let w = u.w();
    format!(
        "<span class=\"schutz-marke\" lang=\"{}\">{SCHLOSS}<span aria-hidden=\"true\">{}</span><span class=\"unsichtbar\">{}</span></span>",
        esc(&u.sprache),
        esc(w.marke_geschuetzt),
        esc(w.marke_geschuetzt_lang)
    )
}

fn kicker(u: &Umgebung, t: &VeroeffentlichterText) -> String {
    format!("<p class=\"kicker\">{}</p>\n", metadaten(u, t, true))
}

fn teaser_titel(u: &Umgebung, t: &VeroeffentlichterText, ebene: u8, klasse: &str) -> String {
    format!("<h{ebene} class=\"{klasse}\"><a href=\"{}\">{}</a></h{ebene}>\n", esc(&u.adresse(&format!("/beitraege/{}", t.slug))), esc(&t.titel))
}

fn teaser_bildteil(u: &Umgebung, t: &VeroeffentlichterText) -> String {
    match u.stand.textbild(t).and_then(|id| bild_html(u, id, "", "teaser-bild", false)) {
        Some(img) => format!("{img}\n"),
        None => String::new(),
    }
}

/// Eine Liste veröffentlichter Texte als Liste (`liste`) oder als Karten (`raster`, jedes andere Layout).
pub fn teaser_liste(u: &Umgebung, layout: &str, texte: &[&VeroeffentlichterText], ebene: u8) -> String {
    let w = u.w();
    if texte.is_empty() {
        return format!("<p class=\"leer\">{}</p>\n", esc(w.keine_texte));
    }
    let mut h = String::new();
    let anriss = |t: &VeroeffentlichterText| absaetze(&t.beschreibung, "anriss");
    match layout {
        "liste" => {
            h.push_str("<div class=\"teaser-liste\">\n");
            for &t in texte {
                let b = teaser_bildteil(u, t);
                let mit = if b.is_empty() { "" } else { " mit-bild" };
                let _ = write!(h, "<article class=\"teaser teaser-zeile{mit}\">\n{b}<div class=\"teaser-text\">\n{}{}{}</div>\n</article>\n", kicker(u, t), teaser_titel(u, t, ebene, "teaser-titel"), anriss(t));
            }
            h.push_str("</div>\n");
        }
        _ => {
            h.push_str("<div class=\"teaser-raster\">\n");
            for &t in texte {
                let _ = write!(h, "<article class=\"teaser\">\n{}{}{}{}</article>\n", teaser_bildteil(u, t), kicker(u, t), teaser_titel(u, t, ebene, "teaser-titel"), anriss(t));
            }
            h.push_str("</div>\n");
        }
    }
    h
}

// ------------------------------------------------------------ Bausteine der Seiten

/// Welcher Baustein die Hauptüberschrift trägt: der Aufmacher, sonst der erste mit Titel.
/// Die Blöcke einer Seite (im Format der Texte), vorbereitet wie ein Text. Die Überschrift der Seite ist markiert (`__h1` in `daten`): der erste Aufmacher mit
/// Titel, sonst die erste Überschrift oder der erste Baustein mit eigenem Titel. Liefert auch, ob
/// es eine gibt.
/// Die Gliederung eines Texts auf der Website (docs/TEXTE.md): die Überschriften der Ebenen 1 bis 3
/// als Sprungliste zu ihren Marken (`g-<Block>`), ohne die Hauptüberschrift einer Seite. Erst ab zwei
/// Überschriften, sonst keine. Dazu die Kennung der ersten Überschrift: Dort beginnt die Gliederung
/// auf einer Seite.
fn gliederung_html(u: &Umgebung, bloecke: &Value, ort: &str) -> Option<(String, String)> {
    let eintraege: Vec<(u64, &str, &str)> = bloecke.as_array()?.iter().filter_map(|b| {
        let (id, text, d) = (b.get("id").and_then(Value::as_str)?, b.get("text").and_then(Value::as_str)?.trim(), b.get("daten"));
        let ebene = d.and_then(|d| d.get("ebene")).and_then(Value::as_u64).unwrap_or(2);
        let h1 = d.and_then(|d| d.get("__h1")).and_then(Value::as_bool).unwrap_or(false);
        (b.get("art").and_then(Value::as_str) == Some("ueberschrift") && !h1 && (1..=3).contains(&ebene) && !text.is_empty() && kennung_sicher(id)).then_some((ebene, id, text))
    }).collect();
    if eintraege.len() < 2 { return None; }
    let oben = eintraege.iter().map(|e| e.0).min().unwrap_or(2);
    let ort = if ort == "links" { "links" } else { "oben" };
    let mut h = format!("<nav class=\"gliederung\" data-ort=\"{ort}\" aria-labelledby=\"gliederung-titel\">\n<p class=\"gliederung-titel\" id=\"gliederung-titel\">{}</p>\n<ol>\n", esc(u.w().gliederung));
    for (ebene, id, text) in &eintraege {
        let tiefe = if *ebene > oben { format!(" class=\"tiefe-{}\"", ebene - oben) } else { String::new() };
        let _ = writeln!(h, "<li{tiefe}><a href=\"#g-{id}\">{}</a></li>", esc(&text.replace('\n', " ")));
    }
    h.push_str("</ol>\n</nav>\n");
    Some((h, eintraege[0].1.to_string()))
}

fn seitenbausteine(s: &Seite) -> (Value, bool) {
    let mut v = text_vorbereiten(&s.bloecke);
    let Some(liste) = v.as_array_mut() else { return (v, false) };
    let art = |b: &Value| b.get("art").and_then(Value::as_str).unwrap_or("").to_string();
    let titel = |b: &Value| !b.get("daten").map(|d| feld(d, "titel")).unwrap_or("").is_empty();
    let h1 = liste.iter().position(|b| art(b) == "aufmacher" && titel(b)).or_else(|| {
        liste.iter().position(|b| match art(b).as_str() {
            "ueberschrift" => !b.get("text").and_then(Value::as_str).unwrap_or("").trim().is_empty(),
            "aufruf" | "abschnitt" | "kontaktformular" | "textliste" | "stimmen" | "personen" | "angebote" => titel(b),
            _ => false,
        })
    });
    if let Some(i) = h1 {
        let b = &mut liste[i];
        if !b.get("daten").is_some_and(Value::is_object) { b["daten"] = json!({}); }
        b["daten"]["__h1"] = Value::Bool(true);
    }
    (v, h1.is_some())
}

/// Ein Abschnitt einer Seite (`<section class="block block-…">`): ein Baustein mit eigenem
/// Abschnitt (`bausteine::EIGENER_ABSCHNITT`), wahlweise mit seiner Überschrift davor, oder
/// fließende Bausteine in einer Lesespalte (`art` „text“).
pub(super) struct Abschnitt {
    pub art: String,
    pub html: String,
    /// Die Klassen der Gestaltung (`design::gestaltung_klassen`), je mit Leerzeichen davor.
    pub klassen: String,
}

/// Bausteine mit eigenem Titel in `daten.titel`: Eine Überschrift davor bleibt in der Lesespalte.
const MIT_TITEL: [&str; 8] = ["aufmacher", "aufruf", "abschnitt", "textliste", "kontaktformular", "stimmen", "personen", "angebote"];

/// Die Abschnitte einer Seite und ob eine Hauptüberschrift darin steht. Eine neue Lesespalte
/// beginnt mit jeder Überschrift der Ebene 1 oder 2. Eine Überschrift direkt vor einem Baustein
/// mit eigenem Abschnitt steht in dessen Abschnitt, außer vor Bausteinen mit eigenem Titel
/// ([`MIT_TITEL`]). Die Gestaltung des Bausteins (`daten.gestaltung`) wird Klassen des
/// Abschnitts. Fußnoten stehen am Ende in einer Lesespalte.
pub(super) fn abschnitte(u: &Umgebung, s: &Seite) -> (Vec<Abschnitt>, bool) {
    let (v, mit_h1) = seitenbausteine(s);
    let leer = Vec::new();
    let liste = v.as_array().unwrap_or(&leer);
    let art = |b: &Value| b.get("art").and_then(Value::as_str).unwrap_or("absatz").to_string();
    let eigen = |b: &Value| super::bausteine::EIGENER_ABSCHNITT.contains(&art(b).as_str());
    let mit_titel = |b: &Value| MIT_TITEL.contains(&art(b).as_str());
    let ebene = |b: &Value| b.get("daten").and_then(|d| d.get("ebene")).and_then(Value::as_u64).unwrap_or(2);
    let lesespalte = |html: String| Abschnitt { art: "text".into(), html: format!("<div class=\"lesespalte\">\n{html}</div>\n"), klassen: String::new() };
    let mut aus: Vec<Abschnitt> = Vec::new();
    let (mut lauf, mut ab): (Vec<Value>, usize) = (Vec::new(), 0);
    let mut i = 0;
    while i < liste.len() {
        let b = &liste[i];
        let ueberschrift = art(b) == "ueberschrift";
        let n = if ueberschrift && liste.get(i + 1).is_some_and(|x| eigen(x) && !mit_titel(x)) { 2 } else if eigen(b) { 1 } else { 0 };
        if (n > 0 || (ueberschrift && ebene(b) <= 2)) && !lauf.is_empty() {
            let html = bloecke_html_ab(u, &Value::Array(std::mem::take(&mut lauf)), Ausgabe::Seite(s), ab);
            if !html.trim().is_empty() { aus.push(lesespalte(html)); }
        }
        if n == 0 {
            if lauf.is_empty() { ab = i; }
            lauf.push(b.clone());
            i += 1;
            continue;
        }
        let html = bloecke_html_ab(u, &Value::Array(liste[i..i + n].to_vec()), Ausgabe::Seite(s), i);
        let haupt = &liste[i + n - 1];
        // Die Textliste bleibt auch leer ein eigener Abschnitt.
        if !html.trim().is_empty() || art(haupt) == "textliste" {
            let klassen = haupt.get("daten").map(|d| super::design::gestaltung_klassen(&art(haupt), d)).unwrap_or_default();
            aus.push(Abschnitt { art: art(haupt), html, klassen });
        }
        i += n;
    }
    if !lauf.is_empty() {
        let html = bloecke_html_ab(u, &Value::Array(lauf), Ausgabe::Seite(s), ab);
        if !html.trim().is_empty() { aus.push(lesespalte(html)); }
    }
    let notizen = inline::anmerkungen(&v);
    if !notizen.is_empty() { aus.push(lesespalte(notizen)); }
    (aus, mit_h1)
}

/// Ein Abschnitt als `<section>`. Die Themes kennen bis Etappe 3 die Klassen der Seitenbausteine:
/// Karten heißen dort `kartenraster`, die Trennlinie `umbruch`.
pub(super) fn abschnitt_html(u: &Umgebung, a: &Abschnitt) -> String {
    if a.html.trim().is_empty() { return String::new(); }
    let klasse = match a.art.as_str() { "karten" => "kartenraster", "trennlinie" => "umbruch", x => x };
    format!("<section class=\"block block-{}{}\" lang=\"{}\">\n{}</section>\n", esc(klasse), esc(&a.klassen), esc(&u.sprache), a.html)
}

/// Aufmacher, Aufruf und Abschnitt (ab Etappe 3 auch in Texten), Textliste und Kontaktformular (nur
/// auf Seiten): Titel, Knopf und Bild stehen in `daten`, die Einleitung im Text des Bausteins. In
/// Texten tragen die Überschriften keine Klasse der Themes; im Feed steht das Bild mit voller Adresse.
/// Die Kennung des Blocks steht in `d.__block` ([`blockdaten`]).
fn gestaltung(u: &Umgebung, seite: Option<&Seite>, feed: Option<&str>, art: &str, text: &str, d: &Value, vorne: bool) -> String {
    let ebene = if d.get("__h1").and_then(Value::as_bool).unwrap_or(false) { 1 } else { 2 };
    let titel = feld(d, "titel");
    let tk = |k: &'static str| if seite.is_some() { k } else { "" };
    match art {
        "aufmacher" => {
            // Ab dem Baukasten: Ein mittig ausgerichteter Aufmacher auf einer Seite steht ohne Bild nur
            // mit seinem Text, über die ganze Breite; die leere Bildfläche bleibt dem links
            // ausgerichteten, dem sie das Gewicht gibt.
            let ohne_bild = seite.is_some()
                && d.pointer("/gestaltung/ausrichtung").and_then(Value::as_str) == Some("mitte")
                && stand::medium_von(d).is_none_or(|id| !u.stand.medien.contains_key(&id));
            let bild = match (feed, stand::medium_von(d)) {
                (Some(basis), Some(id)) => u.medium_url(id).map(|url| format!("<img src=\"{}\" alt=\"{}\">", esc(&format!("{basis}{url}")), esc(&u.alt(d)))).unwrap_or_default(),
                (Some(_), None) => String::new(),
                (None, _) if ohne_bild => String::new(),
                (None, _) => bild(u, d, "aufmacher-bild", vorne),
            };
            format!(
                "<div class=\"aufmacher-raster{}\">\n<div class=\"aufmacher-text\">\n{}{}{}</div>\n{bild}\n</div>\n",
                if ohne_bild { " ohne-bild" } else { "" },
                ueberschrift(ebene, titel, tk(if ebene == 1 { "titel-gross" } else { "titel" })),
                inline::absaetze(text, d, "t", " class=\"lead\""),
                knopf(u, art, d, seite)
            )
        }
        "aufruf" => format!("<div class=\"aufruf\">\n{}{}{}</div>\n", ueberschrift(ebene, titel, tk("titel")), inline::absaetze(text, d, "t", ""), knopf(u, art, d, seite)),
        // Ein Abschnitt auf sanftem oder kräftigem Grund der Themefarben; leer entfällt er.
        "abschnitt" => {
            if titel.is_empty() && text.trim().is_empty() && !inline::hat_fussnote(d, "t") { return String::new(); }
            let k = if feld(d, "hintergrund") == "kraeftig" { " abschnitt-kraeftig" } else { "" };
            format!("<div class=\"abschnitt{k}\">\n{}{}</div>\n", ueberschrift(ebene, titel, tk("titel")), inline::absaetze(text, d, "t", ""))
        }
        "kontaktformular" => {
            let Some(s) = seite else { return String::new() };
            let block = d.get("__block").and_then(Value::as_str).unwrap_or("").to_string();
            let mut d = d.clone();
            d["text"] = Value::String(text.to_string());
            super::kontaktformular::html(u, s, &block, &d, ebene, &u.sprache)
        }
        _ => seite.map(|s| textliste(u, s, d, ebene)).unwrap_or_default(),
    }
}

/// Höchstens so viele Einträge zeigen Stimmen, Personen und Angebote: die Grenzen beim Speichern.
fn baukasten_hoechstens(art: &str) -> usize {
    use crate::inhalte::bloecke::{MAX_ANGEBOTE, MAX_PERSONEN, MAX_STIMMEN};
    match art { "stimmen" => MAX_STIMMEN, "personen" => MAX_PERSONEN, _ => MAX_ANGEBOTE }
}

/// Stimmen, Personen und Angebote (Website-Baukasten): Titel und Einleitung wie beim Aufmacher,
/// darunter die Einträge als Liste von Karten in einem Raster (`.bausteinraster`). Die Einträge
/// sind reiner Text ohne Zeichenformate; nur die Einleitung trägt Formate (`t`). Bilder kommen aus
/// der Veröffentlichung (im Feed mit voller Adresse), Ziele wie bei Karten.
fn baukasten_html(u: &Umgebung, seite: Option<&Seite>, feed: Option<&str>, art: &str, text: &str, d: &Value) -> String {
    let ebene = if d.get("__h1").and_then(Value::as_bool).unwrap_or(false) { 1 } else { 2 };
    let titel = ueberschrift(ebene, feld(d, "titel"), match (seite.is_some(), ebene) { (false, _) => "", (true, 1) => "titel-gross", (true, _) => "titel" });
    let einleitung = inline::absaetze(text, d, "t", " class=\"lead\"");
    let bild = |e: &Value, klasse: &str| -> String {
        let Some(id) = stand::medium_von(e).filter(|id| u.stand.medien.contains_key(id)) else { return String::new() };
        match feed {
            Some(basis) => u.medium_url(id).map(|url| format!("<img src=\"{}\" alt=\"{}\">", esc(&format!("{basis}{url}")), esc(&u.alt(e)))),
            None => bild_html(u, id, &u.alt(e), klasse, false),
        }
        .unwrap_or_default()
    };
    let rel = |z: &str| if crate::inhalte::bloecke::link_extern(z) && !z.starts_with("mailto:") { " rel=\"noopener noreferrer\"" } else { "" };
    let mut liste = String::new();
    let eintraege = d.get("eintraege").and_then(Value::as_array).into_iter().flatten().filter(|e| e.is_object()).take(baukasten_hoechstens(art));
    for e in eintraege {
        match art {
            "stimmen" => {
                let zitat = feld(e, "zitat");
                if zitat.is_empty() { continue; }
                let (name, rolle) = (feld(e, "name"), feld(e, "rolle"));
                let mut wer = String::new();
                if !name.is_empty() { let _ = write!(wer, "<span class=\"stimme-name\">{}</span>", esc(name)); }
                if !rolle.is_empty() { let _ = write!(wer, "<span class=\"stimme-rolle\">{}</span>", esc(rolle)); }
                let foto = bild(e, "stimme-bild");
                let quelle = if wer.is_empty() && foto.is_empty() { String::new() } else { format!("<figcaption class=\"stimme-quelle\">{foto}<span class=\"stimme-wer\">{wer}</span></figcaption>\n") };
                let _ = write!(liste, "<li class=\"stimme\">\n<figure class=\"stimme-figur\">\n<blockquote class=\"stimme-zitat\">\n{}</blockquote>\n{quelle}</figure>\n</li>\n", absaetze(zitat, ""));
            }
            "personen" => {
                let name = feld(e, "name");
                let foto = bild(e, "person-bild");
                if name.is_empty() && foto.is_empty() { continue; }
                let ziel = sicherer_link(feld(e, "link")).filter(|_| !name.is_empty()).map(|l| eigener_link(u, l));
                let kopf = match &ziel {
                    Some(z) => format!("<h3 class=\"person-name\"><a class=\"person-link\" href=\"{}\"{}>{}</a></h3>\n", esc(z), rel(z), esc(name)),
                    None if name.is_empty() => String::new(),
                    None => format!("<h3 class=\"person-name\">{}</h3>\n", esc(name)),
                };
                let rolle = feld(e, "rolle");
                let rolle = if rolle.is_empty() { String::new() } else { format!("<p class=\"person-rolle\">{}</p>\n", esc(rolle)) };
                let _ = write!(liste, "<li class=\"person{}\">\n{}{kopf}{rolle}{}</li>\n", if ziel.is_some() { " mit-link" } else { "" }, if foto.is_empty() { String::new() } else { foto + "\n" }, absaetze(feld(e, "text"), "person-text"));
            }
            _ => {
                let name = feld(e, "titel");
                if name.is_empty() { continue; }
                let hervor = e.get("hervorgehoben").and_then(Value::as_bool).unwrap_or(false);
                let marke = if hervor { format!("<p class=\"angebot-marke\">{}</p>\n", esc(u.w().empfohlen)) } else { String::new() };
                let preis = feld(e, "preis");
                let preis = if preis.is_empty() { String::new() } else { format!("<p class=\"angebot-preis\">{}</p>\n", esc(preis)) };
                let mut punkte = String::new();
                for p in e.get("punkte").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::trim).filter(|p| !p.is_empty()).take(crate::inhalte::bloecke::MAX_PUNKTE) {
                    let _ = writeln!(punkte, "<li>{}</li>", esc(p));
                }
                if !punkte.is_empty() { punkte = format!("<ul class=\"angebot-punkte\" role=\"list\">\n{punkte}</ul>\n"); }
                let k = e.get("knopf").cloned().unwrap_or(Value::Null);
                // Ohne eigenes Ziel führt der Knopf wie beim Aufruf zur Seite mit dem Kontaktformular.
                let knopf = match (feld(&k, "beschriftung"), knopf_ziel(u, "aufruf", &k, seite)) {
                    (b, Some(z)) if !b.is_empty() => format!("<p class=\"knopf-zeile\"><a class=\"knopf\" href=\"{}\"{}>{}</a></p>\n", esc(&z), rel(&z), esc(b)),
                    _ => String::new(),
                };
                let _ = write!(liste, "<li class=\"angebot{}\">\n{marke}<h3 class=\"angebot-titel\">{}</h3>\n{preis}{}{punkte}{knopf}</li>\n", if hervor { " hervorgehoben" } else { "" }, esc(name), absaetze(feld(e, "text"), "angebot-text"));
            }
        }
    }
    if liste.is_empty() && titel.is_empty() && einleitung.is_empty() { return String::new(); }
    let liste = if liste.is_empty() { String::new() } else { format!("<ul class=\"bausteinraster {art}-liste\" role=\"list\">\n{liste}</ul>\n") };
    let kopf = if titel.is_empty() && einleitung.is_empty() { String::new() } else { format!("<div class=\"baustein-kopf\">\n{titel}{einleitung}</div>\n") };
    format!("<div class=\"baustein {art}\">\n{kopf}{liste}</div>\n")
}

/// Die Textliste: auf der Blogseite alle Texte im Layout des Blogs, sonst die drei neuesten mit
/// einem Link zu allen.
fn textliste(u: &Umgebung, s: &Seite, d: &Value, ebene: u8) -> String {
    let ist_blog = u.stand.website.blog.seite_id == Some(s.id);
    let alle = u.stand.texte_neueste_zuerst();
    let (layout, liste): (&str, Vec<&VeroeffentlichterText>) = if ist_blog { (u.stand.website.blog.layout.as_str(), alle) } else { ("raster", alle.into_iter().take(3).collect()) };
    let mut t = ueberschrift(ebene, feld(d, "titel"), "titel");
    t.push_str(&teaser_liste(u, layout, &liste, ebene + 1));
    if !ist_blog && u.stand.texte.len() > 3 {
        if let Some(bp) = u.stand.blogseite() {
            let _ = writeln!(t, "<p class=\"mehr\"><a href=\"{}\">{}</a></p>", esc(&u.adresse(&bp.slug)), esc(u.w().alle_texte));
        }
    }
    t
}

/// Eine Seite der Website: ihre Bausteine in Abschnitten (`abschnitte`).
pub fn seite(u: &Umgebung, s: &Seite) -> Dokument {
    let name = &u.stand.website.name;
    let (abschnitte, mit_h1) = abschnitte(u, s);
    let mut main = String::new();
    if !mit_h1 {
        let _ = writeln!(main, "<h1 class=\"unsichtbar\">{}</h1>", esc(&s.titel));
    }
    let g = s.gliederung.as_deref().and_then(|o| gliederung_html(u, &seitenbausteine(s).0, o));
    let ab = g.as_ref().and_then(|(_, id)| abschnitte.iter().position(|a| a.html.contains(&format!(" id=\"g-{id}\"")))).unwrap_or(0);
    let links = g.is_some() && s.gliederung.as_deref() == Some("links");
    for (i, a) in abschnitte.iter().enumerate() {
        if let (true, Some((html, _))) = (i == ab, &g) {
            if links { let _ = write!(main, "<div class=\"gliederung-raster seite-gliederung\">\n{html}<div class=\"gliederung-rumpf\">\n"); }
            else { let _ = write!(main, "<section class=\"block block-gliederung\" lang=\"{}\">\n{html}</section>\n", esc(&u.sprache)); }
        }
        main.push_str(&abschnitt_html(u, a));
    }
    if links { main.push_str("</div>\n</div>\n"); }
    let titel = if s.ist_start() || s.titel.trim().is_empty() { name.clone() } else { format!("{} · {name}", s.titel) };
    let beschreibung = if s.beschreibung.trim().is_empty() { u.stand.website.beschreibung.as_str() } else { s.beschreibung.as_str() };
    let mut k = Kopf::neu(titel, beschreibung, s.slug.clone());
    k.aktuell = Some(s.id);
    k.bild = s.bloecke().iter().find_map(|b| b.get("daten").and_then(stand::medium_von).and_then(|id| u.medium_url(id)));
    k.noindex = s.schutz.aktiv;
    rahmen(u, k, &main)
}

// ------------------------------------------------------------ Texte (Beiträge)

/// Wie ein Text dargestellt wird: auf der Website oder im Feed (mit Grundadresse für absolute
/// Bildadressen und der Adresse des Texts für Links auf Einbettungen).
#[derive(Clone, Copy)]
pub enum Ausgabe<'a> {
    Website,
    Feed { basis: &'a str, text: &'a str },
    /// Auf einer Seite: Überschriften tragen die Klasse der Themes (`titel`), dazu Aufmacher,
    /// Aufruf, Textliste und Kontaktformular.
    Seite(&'a Seite),
}

/// Eine Blockkennung, die in Adressen und `id` stehen darf (wie beim Speichern geprüft).
fn kennung_sicher(id: &str) -> bool { !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') }

/// Die Blöcke eines Textes als HTML, mit der Anmerkungsliste am Ende.
pub fn textbloecke(u: &Umgebung, bloecke: &Value, ausgabe: Ausgabe) -> String {
    let v = text_vorbereiten(bloecke);
    let mut h = bloecke_html(u, &v, ausgabe);
    h.push_str(&inline::anmerkungen(&v));
    h
}

/// Ein Text, wie ihn die Darstellung zeichnet: Zeilenenden als LF und Fußnoten durchgehend in
/// Lesereihenfolge nummeriert, mit derselben Funktion wie die Dateiausgabe
/// ([`inline::vorbereiten`]). Themes, die einen Text in Stücken zeichnen, bereiten ihn einmal vor
/// und setzen die Anmerkungen ([`inline::anmerkungen`]) selbst ans Ende.
pub(super) fn text_vorbereiten(bloecke: &Value) -> Value {
    let mut v = bloecke.clone();
    inline::vorbereiten(&mut v);
    v
}

/// Die Daten eines vorbereiteten Blocks für die Darstellung, mit seiner Kennung für die Anker der
/// Fußnoten.
pub(super) fn blockdaten(b: &Value) -> Value {
    let mut d = b.get("daten").filter(|d| d.is_object()).cloned().unwrap_or_else(|| serde_json::json!({}));
    d["__block"] = Value::String(b.get("id").and_then(Value::as_str).unwrap_or("").to_string());
    d
}

/// Die Blöcke eines vorbereiteten Textes ([`text_vorbereiten`]) als HTML, ohne Anmerkungsliste.
pub(super) fn bloecke_html(u: &Umgebung, bloecke: &Value, ausgabe: Ausgabe) -> String { bloecke_html_ab(u, bloecke, ausgabe, 0) }

/// Wie [`bloecke_html`] für Blöcke ab der Stelle `ab` (das erste große Bild lädt sofort, wenn es
/// unter den ersten drei Blöcken steht).
fn bloecke_html_ab(u: &Umgebung, bloecke: &Value, ausgabe: Ausgabe, ab: usize) -> String {
    let (feed_basis, feed_text, seite) = match ausgabe {
        Ausgabe::Website => (None, None, None),
        Ausgabe::Feed { basis, text } => (Some(basis), Some(text), None),
        Ausgabe::Seite(s) => (None, None, Some(s)),
    };
    let mut h = String::new();
    let mut offene_liste: Option<&'static str> = None;
    let leer = Vec::new();
    for (nr, b) in bloecke.as_array().unwrap_or(&leer).iter().enumerate() {
        // Das erste große Bild lädt sofort, wenn es unter den ersten Blöcken steht.
        let vorne = ab + nr < 3;
        let block = b.get("id").and_then(Value::as_str).unwrap_or("");
        let art = b.get("art").and_then(Value::as_str).unwrap_or("absatz");
        let text = b.get("text").and_then(Value::as_str).unwrap_or("");
        let d = blockdaten(b);
        let klasse = match feld(&d, "ausrichtung") {
            "zentriert" => " class=\"mitte\"",
            "blocksatz" => " class=\"blocksatz\"",
            _ => "",
        };
        // Leer heißt: kein Text und keine Fußnote, die gezeigt werden muss.
        let leer_t = text.trim().is_empty() && !inline::hat_fussnote(&d, "t");
        // Aufeinanderfolgende Listenpunkte bilden eine Liste.
        let listenart = (art == "liste").then(|| if d.get("nummeriert").and_then(Value::as_bool).unwrap_or(false) { "ol" } else { "ul" });
        if offene_liste.is_some() && offene_liste != listenart {
            let _ = writeln!(h, "</{}>", offene_liste.unwrap_or("ul"));
            offene_liste = None;
        }
        if let Some(l) = listenart {
            if offene_liste.is_none() {
                let _ = writeln!(h, "<{l}>");
                offene_liste = Some(l);
            }
            if !leer_t { let _ = writeln!(h, "<li>{}</li>", inline::html(text, &d, "t")); }
            continue;
        }
        let zeilen = || inline::html(text, &d, "t");
        match art {
            // Die Folge (bis Etappe 3 die Bildfolge): Bilder mit Unterschrift und Bildtexten.
            "galerie" if feld(&d, "anordnung") == "folge" => {
                let spalten = d.get("spalten").and_then(Value::as_u64).filter(|n| (1..=3).contains(n)).unwrap_or(2);
                let _ = write!(h, "<div class=\"bildfolge bildfolge-spalten-{spalten}\">");
                if let Some(bilder) = d.get("bilder").and_then(Value::as_array) {
                    for (i, bild) in bilder.iter().enumerate() {
                        h.push_str("<figure class=\"bildfolge-feld\">");
                        let mut motiv = bild.clone(); if let Some(d) = motiv.as_object_mut() { d.remove("unterschrift"); }
                        h.push_str(&galerie_html(u, &serde_json::json!({"spalten":1,"bilder":[motiv]}), &format!("{block}-{i}"), vorne, feed_basis));
                        let _ = write!(h, "<figcaption>{}</figcaption>", inline::html(feld(bild, "unterschrift"), &d, &format!("p{i}_u")));
                        if let Some(blasen) = bild.get("blasen").and_then(Value::as_array) {
                            for (ni, blase) in blasen.iter().enumerate() {
                                let art = blase.get("art").and_then(Value::as_str).filter(|a| ["sprache", "gedanke", "erzaehlung"].contains(a)).unwrap_or("sprache");
                                let _ = write!(h, "<p class=\"bildblase bildblase-{art}\">{}</p>", inline::html(feld(blase, "text"), &d, &format!("p{i}_b{ni}")));
                            }
                        }
                        h.push_str("</figure>");
                    }
                }
                h.push_str("</div>");
            }
            // Karten wie die Kacheln der Themes (`.karten`, `.karte`), Titel als Überschrift; ab Etappe 3
            // mit Bild und Ziel. Mit Ziel ist der Titel der Link (ohne Zeichenformate, denn Links
            // stehen nicht in Links); er deckt die ganze Karte ab (`.karte-link`).
            "karten" => {
                h.push_str("<div class=\"karten\">\n");
                for (ei, e) in d.get("eintraege").and_then(Value::as_array).into_iter().flatten().enumerate() {
                    let (kt, kx) = (feld(e, "titel"), feld(e, "text"));
                    let (ft, fx) = (format!("e{ei}_titel"), format!("e{ei}_text"));
                    let id = stand::medium_von(e).filter(|id| u.stand.medien.contains_key(id));
                    let bild = match (id, feed_basis) {
                        (Some(id), Some(basis)) => u.medium_url(id).map(|url| format!("<img src=\"{}\" alt=\"{}\">\n", esc(&format!("{basis}{url}")), esc(&u.alt(e)))),
                        (Some(id), None) => bild_html(u, id, &u.alt(e), "karte-bild", false).map(|b| b + "\n"),
                        _ => None,
                    };
                    if bild.is_none() && kt.is_empty() && kx.is_empty() && !inline::hat_fussnote(&d, &ft) && !inline::hat_fussnote(&d, &fx) { continue; }
                    let ziel = sicherer_link(feld(e, "link")).filter(|_| !kt.is_empty()).map(|l| eigener_link(u, l));
                    let titel = match &ziel {
                        Some(z) => format!("<h3 class=\"karte-titel\"><a class=\"karte-link\" href=\"{}\"{}>{}</a></h3>\n", esc(z), if crate::inhalte::bloecke::link_extern(z) && !z.starts_with("mailto:") { " rel=\"noopener noreferrer\"" } else { "" }, esc(kt)),
                        None if kt.is_empty() && !inline::hat_fussnote(&d, &ft) => String::new(),
                        None => format!("<h3 class=\"karte-titel\">{}</h3>\n", inline::html(kt, &d, &ft)),
                    };
                    let _ = write!(h, "<div class=\"karte{}\">\n{}{titel}{}</div>\n", if ziel.is_some() { " mit-link" } else { "" }, bild.unwrap_or_default(), inline::absaetze(kx, &d, &fx, ""));
                }
                h.push_str("</div>\n");
            }
            "aufmacher" | "aufruf" | "abschnitt" | "textliste" | "kontaktformular" => h.push_str(&gestaltung(u, seite, feed_basis, art, text, &d, vorne)),
            "stimmen" | "personen" | "angebote" => h.push_str(&baukasten_html(u, seite, feed_basis, art, text, &d)),
            // Die Zeitleiste als Schritte (ab Etappe 3): nummeriert wie die Schritte, ohne die Zeit.
            "zeitleiste" if feld(&d, "form") == "schritte" => {
                let mut l = String::new();
                for (ei, e) in d.get("eintraege").and_then(Value::as_array).into_iter().flatten().enumerate() {
                    let (ft, fx) = (format!("e{ei}_titel"), format!("e{ei}_text"));
                    let (titel, text) = (feld(e, "titel"), feld(e, "text"));
                    if titel.is_empty() && text.is_empty() && !inline::hat_fussnote(&d, &ft) && !inline::hat_fussnote(&d, &fx) { continue; }
                    let titel = if titel.is_empty() && !inline::hat_fussnote(&d, &ft) { String::new() } else { format!("<strong>{}</strong>", inline::html(titel, &d, &ft)) };
                    let _ = writeln!(l, "<li><div>{titel}{}</div></li>", inline::absaetze(text, &d, &fx, ""));
                }
                if !l.is_empty() { let _ = write!(h, "<ol class=\"schritte schritte-eintraege\">\n{l}</ol>\n"); }
            }
            // Fragen klappen auf (ab Etappe 3): die Frage als `<summary>`, die Antwort darunter.
            "fragen" => {
                h.push_str("<div class=\"textsammlung textsammlung-fragen\">");
                for (ei, e) in d.get("eintraege").and_then(Value::as_array).into_iter().flatten().enumerate() {
                    let (ff, fa) = (format!("e{ei}_frage"), format!("e{ei}_antwort"));
                    let (frage, antwort) = (feld(e, "frage"), feld(e, "antwort"));
                    if frage.trim().is_empty() && antwort.trim().is_empty() && !inline::hat_fussnote(&d, &ff) && !inline::hat_fussnote(&d, &fa) { continue; }
                    let _ = write!(h, "<details class=\"frage\"><summary>{}</summary>\n{}</details>\n", inline::html(frage, &d, &ff), inline::absaetze(antwort, &d, &fa, ""));
                }
                h.push_str("</div>");
            }
            "kennzahlen" | "zeitleiste" => {
                let _ = write!(h, "<div class=\"textsammlung textsammlung-{}\">", esc(art));
                if let Some(eintraege) = d.get("eintraege").and_then(Value::as_array) {
                    for (ei, eintrag) in eintraege.iter().enumerate() {
                        let felder: &[&str] = if art == "kennzahlen" { &["wert", "text"] } else { &["zeit", "titel", "text"] };
                        h.push_str("<section>");
                        for f in felder { let tag = if matches!(*f, "titel" | "wert") { "strong" } else { "p" }; let _ = write!(h, "<{tag}>{}</{tag}>", inline::html(feld(eintrag, f), &d, &format!("e{ei}_{f}"))); }
                        h.push_str("</section>");
                    }
                }
                h.push_str("</div>");
            }
            "ueberschrift" => {
                if leer_t { continue; }
                let e = if d.get("__h1").and_then(Value::as_bool).unwrap_or(false) { 1 } else { d.get("ebene").and_then(Value::as_u64).filter(|n| (1..=4).contains(n)).unwrap_or(2) };
                // Auf Seiten mit der Klasse der Themes für Überschriften.
                let k = match (seite.is_some(), klasse) { (false, k) => k.to_string(), (true, "") => " class=\"titel\"".to_string(), (true, k) => k.replacen("class=\"", "class=\"titel ", 1) };
                // Die Sprungmarke für die Gliederung (nicht im Feed).
                let anker = if feed_text.is_none() && !d.get("__h1").and_then(Value::as_bool).unwrap_or(false) && kennung_sicher(block) { format!(" id=\"g-{block}\"") } else { String::new() };
                let _ = writeln!(h, "<h{e}{anker}{k}>{}</h{e}>", zeilen());
            }
            "zitat" if !leer_t || inline::hat_fussnote(&d, "q") => {
                let von = feld(&d, "von");
                let quelle = if von.is_empty() && !inline::hat_fussnote(&d, "q") { String::new() } else { format!("\n<figcaption class=\"zitat-quelle\">{}</figcaption>", inline::html(von, &d, "q")) };
                let _ = writeln!(h, "<figure class=\"zitat\">\n<blockquote{klasse}><p>{}</p></blockquote>{quelle}\n</figure>", zeilen());
            }
            "infokasten" if !leer_t => { let _ = writeln!(h, "<aside class=\"infokasten\"><p>{}</p></aside>", zeilen()); }
            "trennlinie" | "umbruch" => h.push_str("<hr class=\"umbruch\">\n"),
            "schritte" | "checkliste" => {
                // Leere Zeilen zeigt keine Darstellung; ihre Kennung (`s<N>`, `erledigt[N]`) bleibt die Zeilennummer.
                let zeilen: Vec<(usize, &str)> = text.split('\n').enumerate().filter(|(_, x)| !x.trim().is_empty()).collect();
                if zeilen.is_empty() { continue; }
                let liste = if art == "checkliste" { "ul" } else { "ol" };
                let _ = write!(h, "<{liste} class=\"{}\">", if art == "checkliste" { "checkliste" } else { "schritte" });
                for (i, x) in zeilen {
                    let inhalt = inline::html(x, &d, &format!("s{i}"));
                    if art != "checkliste" { let _ = writeln!(h, "<li>{inhalt}</li>"); continue; }
                    let erledigt = d.get("erledigt").and_then(Value::as_array).and_then(|l| l.get(i)).and_then(Value::as_bool).unwrap_or(false);
                    let zeichen = if erledigt { "☑ " } else { "☐ " };
                    // Auf der Website zeichnet das Theme das Kästchen (`li.erledigt`); das Zeichen bleibt für
                    // Vorleseprogramme und Darstellungen ohne Stil im Text. Der Feed kennt keine Stile.
                    if feed_basis.is_some() { let _ = writeln!(h, "<li>{zeichen}{inhalt}</li>"); }
                    else { let _ = writeln!(h, "<li{}><span class=\"unsichtbar\">{zeichen}</span>{inhalt}</li>", if erledigt { " class=\"erledigt\"" } else { "" }); }
                }
                let _ = write!(h, "</{liste}>");
            }
            "tabelle" => {
                // Eine leere Tabelle entfällt (wie vor 0.7.0).
                if text.trim().is_empty() && d.get("formate").is_none() { continue; }
                let zeilen: Vec<Vec<&str>> = text.split('\n').map(|z| z.split('\t').collect()).collect();
                h.push_str("<div class=\"tabelle-rahmen\">\n<table class=\"tabelle\">\n");
                for (i, z) in zeilen.iter().enumerate() {
                    if i == 0 {
                        h.push_str("<thead><tr>");
                        for (ci, c) in z.iter().enumerate() { let _ = write!(h, "<th scope=\"col\">{}</th>", inline::html(c, &d, &format!("c{i}_{ci}"))); }
                        h.push_str("</tr></thead>\n<tbody>\n");
                    } else {
                        h.push_str("<tr>");
                        for (ci, c) in z.iter().enumerate() { let _ = write!(h, "<td>{}</td>", inline::html(c, &d, &format!("c{i}_{ci}"))); }
                        h.push_str("</tr>\n");
                    }
                }
                h.push_str("</tbody>\n</table>\n</div>\n");
            }
            // Zwei oder (ab Etappe 3) drei Spalten; die mittlere steht in `mitte`.
            "spalten" => {
                let drei = d.get("spalten").and_then(Value::as_u64) == Some(3);
                let mitte = if drei { format!("<div>\n{}</div>\n", inline::absaetze(feld(&d, "mitte"), &d, "m", "")) } else { String::new() };
                let _ = writeln!(h, "<div class=\"zwei-spalten{} oben\">\n<div>\n{}</div>\n{mitte}<div>\n{}</div>\n</div>", if drei { " spalten-3" } else { "" }, inline::absaetze(text, &d, "t", ""), inline::absaetze(feld(&d, "rechts"), &d, "r", ""));
            }
            // Bild und Text stehen nebeneinander wie im Editor und wie der Baustein der Seiten
            // (docs/VEREINFACHUNG.md › Etappe 0); im Feed bleibt es ein Bild mit Unterschrift.
            "bild_text" if feed_basis.is_none() => {
                let id = stand::medium_von(&d).filter(|id| u.stand.medien.contains_key(id));
                match id.and_then(|id| bild_html(u, id, &u.alt(&d), "abbildung-bild", vorne)) {
                    Some(img) => {
                        let reihenfolge = if feld(&d, "bildseite") == "rechts" { " bild-rechts" } else { "" };
                        let _ = write!(h, "<div class=\"zwei-spalten bild-und-text{reihenfolge}\">
<div class=\"spalte-bild\">{img}</div>
<div class=\"spalte-text\">
{}</div>
</div>
", inline::absaetze(text, &d, "t", ""));
                    }
                    None => h.push_str(&inline::absaetze(text, &d, "t", "")),
                }
            }
            "abbildung" | "bild_text" => {
                let id = stand::medium_von(&d).filter(|id| u.stand.medien.contains_key(id));
                let img = match (id, feed_basis) {
                    (Some(id), Some(basis)) => u.medium_url(id).map(|url| format!("<img src=\"{}\" alt=\"{}\">", esc(&format!("{basis}{url}")), esc(&u.alt(&d)))),
                    (Some(id), None) => bild_html(u, id, &u.alt(&d), "abbildung-bild", vorne),
                    _ => None,
                };
                match img {
                    Some(img) => {
                        let unterschrift = if leer_t { String::new() } else { format!("<figcaption>{}</figcaption>\n", zeilen()) };
                        let _ = write!(h, "<figure class=\"abbildung\">\n{img}\n{unterschrift}</figure>\n");
                    }
                    None => h.push_str(&inline::absaetze(text, &d, "t", "")),
                }
            }
            "galerie" => h.push_str(&galerie_html(u, &d, block, vorne, feed_basis)),
            "einbettung" if kennung_sicher(block) => h.push_str(&einbettung_html(u, &d, block, feed_text)),
            "einbettung" => {}
            _ => h.push_str(&inline::absaetze(text, &d, "t", klasse)),
        }
    }
    if let Some(l) = offene_liste { let _ = writeln!(h, "</{l}>"); }
    h
}

/// Kategorien (`art` = `kategorie`) oder Tags mit Namen und Adressen in der Sprache der Website.
fn begriffsliste(u: &Umgebung, begriffe: &[String]) -> String {
    let mut h = String::from("<ul class=\"stichworte\">");
    for b in begriffe {
        let s = stand::slug_aus(b);
        if s.is_empty() { continue; }
        let _ = write!(h, "<li><a href=\"{}\">{}</a></li>", esc(&u.adresse(&format!("/kategorie/{s}"))), esc(b));
    }
    h.push_str("</ul>");
    h
}

/// Die Attributtabelle eines Texts: die eigenen Angaben (ohne leere Felder), dazu Kategorie und
/// Datum in der Sprache der Website. Die Themes zeigen Kategorie und Datum auch an anderer Stelle; `basis.css` blendet deshalb die
/// Zeilen `angabe-grund` aus, und ohne eigene Angaben (`angaben-ohne-eigene`) die ganze Tabelle.
fn angaben_html(u: &Umgebung, t: &VeroeffentlichterText) -> String {
    let w = u.w();
    let mut zeilen = String::new();
    let mut eigene = 0;
    for x in &t.angaben {
        let (b, v) = (x.bezeichnung.trim(), x.wert.trim());
        if b.is_empty() || v.is_empty() { continue; }
        eigene += 1;
        let _ = writeln!(zeilen, "<div class=\"angabe angabe-eigen\"><dt>{}</dt><dd>{}</dd></div>", esc(b), esc(v).replace('\n', "<br>"));
    }
    let kategorien = t
        .kategorien
        .iter()
        .filter(|n| !stand::slug_aus(n).is_empty())
        .map(|n| format!("<a href=\"{}\">{}</a>", esc(&u.adresse(&format!("/kategorie/{}", stand::slug_aus(n)))), esc(n)))
        .collect::<Vec<_>>()
        .join(", ");
    if !kategorien.is_empty() {
        let name = if t.kategorien.len() > 1 { w.kategorien } else { w.kategorie };
        let _ = writeln!(zeilen, "<div class=\"angabe angabe-grund angabe-kategorie\"><dt>{}</dt><dd>{kategorien}</dd></div>", esc(name));
    }
    let _ = writeln!(
        zeilen,
        "<div class=\"angabe angabe-grund angabe-datum\"><dt>{}</dt><dd><time datetime=\"{}\">{}</time></dd></div>",
        esc(w.datum),
        zeit(t.veroeffentlicht_am),
        esc(&datum(t.veroeffentlicht_am, t.versatz_minuten, &u.sprache))
    );
    let ohne = if eigene == 0 { " angaben-ohne-eigene" } else { "" };
    format!("<dl class=\"angaben{ohne}\">\n{zeilen}</dl>\n")
}

/// Der Inhalt eines Beitrags: Kopf, Blöcke und Kategorien.
fn beitrag_inhalt(u: &Umgebung, t: &VeroeffentlichterText) -> String {
    let w = u.w();
    let g = t.gliederung.as_deref().and_then(|o| gliederung_html(u, &t.bloecke, o)).map(|x| x.0);
    let links = g.is_some() && t.gliederung.as_deref() == Some("links");
    let mut main = format!("<article class=\"beitrag{}\" lang=\"{}\">\n", if links { " mit-gliederung" } else { "" }, esc(&u.sprache));
    main.push_str("<header class=\"beitrag-kopf\">\n");
    if let Some(k) = t.kategorien.first() {
        let s = stand::slug_aus(k);
        let _ = writeln!(main, "<p class=\"kicker\"><a href=\"{}\">{}</a></p>", esc(&u.adresse(&format!("/kategorie/{s}"))), esc(k));
    }
    let _ = writeln!(main, "<h1 class=\"titel-gross\">{}</h1>", esc(&t.titel));
    main.push_str(&absaetze(&t.beschreibung, "lead"));
    main.push_str(&angaben_html(u, t));
    let _ = writeln!(
        main,
        "<p class=\"beitrag-meta\">{}<time datetime=\"{}\">{}</time></p>",
        if t.autor.trim().is_empty() { String::new() } else { format!("<span class=\"autor\">{} {}</span> · ", esc(w.von), esc(t.autor.trim())) },
        zeit(t.veroeffentlicht_am),
        esc(&datum(t.veroeffentlicht_am, t.versatz_minuten, &u.sprache))
    );
    main.push_str("</header>\n");
    if links { main.push_str("<div class=\"gliederung-raster\">\n"); }
    main.push_str(g.as_deref().unwrap_or(""));
    main.push_str("<div class=\"beitrag-text\">\n");
    main.push_str(&textbloecke(u, &t.bloecke, Ausgabe::Website));
    main.push_str(if links { "</div>\n</div>\n" } else { "</div>\n" });
    if !t.kategorien.is_empty() {
        let _ = writeln!(main, "<footer class=\"beitrag-fuss\">");
        let _ = writeln!(main, "<div class=\"begriffe\"><h2 class=\"begriffe-titel\">{}</h2>{}</div>", esc(w.kategorien), begriffsliste(u, &t.kategorien));
        main.push_str("</footer>\n");
    }
    if let Some(bp) = u.stand.blogseite() {
        let _ = writeln!(main, "<p class=\"mehr\"><a href=\"{}\">{}</a></p>", esc(&u.adresse(&bp.slug)), esc(w.alle_texte));
    }
    main.push_str("</article>\n");
    main
}

/// Ein veröffentlichter Text unter `/beitraege/<slug>/`.
pub fn beitrag(u: &Umgebung, t: &VeroeffentlichterText) -> Dokument {
    let main = beitrag_inhalt(u, t);
    let titel = format!("{} · {}", t.titel, u.stand.website.name);
    let pfad = format!("/beitraege/{}", t.slug);
    // Ein geschützter Beitrag (ab 0.4.0, nur mit Zugang hier) nennt im Kopf weder Beschreibung
    // noch Bild und wird nicht indexiert; die Antwort ist ohnehin privat.
    let geschuetzt = t.geschuetzt();
    let mut k = Kopf::neu(titel, if geschuetzt { "" } else { &t.beschreibung }, pfad);
    k.og_typ = "article";
    k.bild = if geschuetzt { None } else { teaser_bild(u, t) };
    k.aktuell = u.stand.blogseite().map(|b| b.id);
    k.noindex = geschuetzt;
    let _ = writeln!(k.zusatz, "<meta property=\"article:published_time\" content=\"{}\">", zeit(t.veroeffentlicht_am));
    if !t.autor.trim().is_empty() { let _ = writeln!(k.zusatz, "<meta name=\"author\" content=\"{}\">", esc(t.autor.trim())); }
    rahmen(u, k, &main)
}

/// Alle Texte einer Kategorie.
pub fn kategorie(u: &Umgebung, slug: &str) -> Option<Dokument> {
    let w = u.w();
    let texte: Vec<&VeroeffentlichterText> = u.stand.texte_neueste_zuerst().into_iter().filter(|t| t.kategorien.iter().any(|n| stand::slug_aus(n) == slug)).collect();
    let erster = texte.first()?;
    let name = erster.kategorien.iter().find(|n| stand::slug_aus(n) == slug).map_or("", String::as_str);
    let art = w.kategorie;
    let main = format!(
        "<section class=\"block block-sammlung\">\n<p class=\"kicker\">{}</p>\n<h1 class=\"titel\">{}</h1>\n{}</section>\n",
        esc(art),
        esc(name),
        teaser_liste(u, "liste", &texte, 2)
    );
    let titel = format!("{art}: {name} · {}", u.stand.website.name);
    let k = Kopf::neu(titel, u.stand.website.beschreibung.as_str(), format!("/kategorie/{slug}"));
    Some(rahmen(u, k, &main))
}

// ------------------------------------------------------------ Schutz, Hinweise, Fehler

/// Ein verschlüsselter Inhalt für die statische Website (E12, `statik::verschluesselung`): was
/// `theme/entschluesseln.js` braucht. Salz, IV und Daten in base64.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tresor {
    pub salz: String,
    pub runden: u32,
    pub iv: String,
    pub daten: String,
}

/// Das Passwortfenster eines verschlüsselten Inhalts: `<section class="verschluesselt">` mit den
/// Angaben des Tresors und einem Formular, dessen Feld keinen Namen hat (das Passwort gerät so nie
/// in eine Adresse). `kern`: Titel und Zeilen darunter. Das Skript ersetzt die Section durch den
/// entschlüsselten Inhalt; ohne Skript sagt `<noscript>`, warum sich nichts öffnet.
fn tresor_fenster(u: &Umgebung, klasse: &str, kern: &str, hinweis: &str, tresor: &Tresor) -> String {
    let w = u.w();
    let mut h = format!(
        "<section class=\"block verschluesselt\" data-salz=\"{}\" data-runden=\"{}\" data-iv=\"{}\" data-inhalt=\"{}\" data-falsch=\"{}\" data-oeffnet=\"{}\">\n<div class=\"{klasse}\">\n",
        esc(&tresor.salz),
        tresor.runden,
        esc(&tresor.iv),
        esc(&tresor.daten),
        esc(w.falsch),
        esc(w.oeffnet)
    );
    h.push_str(kern);
    let _ = writeln!(h, "<p><strong>{}</strong> {}</p>", esc(hinweis), esc(w.geschuetzt_text));
    let _ = writeln!(h, "<noscript><p class=\"fehler\">{}</p></noscript>", esc(w.ohne_skript));
    let _ = write!(
        h,
        "<form class=\"schutz-form entschluesseln\">\n<label for=\"passwort\">{}</label>\n<input id=\"passwort\" type=\"password\" autocomplete=\"current-password\" required>\n<button class=\"knopf\" type=\"submit\">{}</button>\n</form>\n<p class=\"entschluesseln-status unsichtbar\" role=\"status\" aria-live=\"polite\"></p>\n",
        esc(w.passwort),
        esc(w.oeffnen)
    );
    h.push_str("</div>\n</section>\n");
    h
}

/// Ein verschlüsselter Beitrag in der statischen Website (E12): sein Kopf (Titel, Autorzeile, Datum, das Zeichen) und das
/// Passwortfenster im Stil des Themes, dazu die Angaben des Tresors. `t` kommt aus der öffentlichen Sicht und
/// trägt nichts vom Inhalt; der steht verschlüsselt in `tresor`.
pub fn beitrag_verschluesselt(u: &Umgebung, t: &VeroeffentlichterText, tresor: &Tresor) -> Dokument {
    let w = u.w();
    let mut kern = String::new();
    let _ = writeln!(kern, "<h1 class=\"titel\">{}</h1>", esc(&t.titel));
    let _ = writeln!(
        kern,
        "<p class=\"beitrag-meta\">{}<time datetime=\"{}\">{}</time> <span class=\"kicker-marken\">{}</span></p>",
        if t.autor.trim().is_empty() { String::new() } else { format!("<span class=\"autor\">{} {}</span> · ", esc(w.von), esc(t.autor.trim())) },
        zeit(t.veroeffentlicht_am),
        esc(&datum(t.veroeffentlicht_am, t.versatz_minuten, &u.sprache)),
        schutz_marke(u, t)
    );
    let main = tresor_fenster(u, "schutz schutz-beitrag", &kern, w.geschuetzt_beitrag, tresor);
    let pfad = format!("/beitraege/{}", t.slug);
    let mut k = Kopf::neu(format!("{} · {}", t.titel, u.stand.website.name), "", pfad);
    k.og_typ = "article";
    k.noindex = true;
    k.aktuell = u.stand.blogseite().map(|b| b.id);
    k.entschluesseln = true;
    rahmen(u, k, &main)
}

/// Eine verschlüsselte Seite in der statischen Website (E12): ihr Titel und das Passwortfenster.
/// `seite` kommt aus der öffentlichen Sicht (ohne Bausteine).
pub fn seite_verschluesselt(u: &Umgebung, seite: &Seite, tresor: &Tresor) -> Dokument {
    let w = u.w();
    let kern = format!("<h1 class=\"titel\">{}</h1>\n", esc(&seite.titel));
    let main = tresor_fenster(u, "schutz", &kern, w.geschuetzt, tresor);
    let name = &u.stand.website.name;
    let titel = if seite.ist_start() || seite.titel.trim().is_empty() { name.clone() } else { format!("{} · {name}", seite.titel) };
    let mut k = Kopf::neu(titel, "", seite.slug.clone());
    k.aktuell = Some(seite.id);
    k.noindex = true;
    k.entschluesseln = true;
    rahmen(u, k, &main)
}

/// Was `entschluesseln.js` nach dem richtigen Passwort tut: das Passwortfenster eines
/// verschlüsselten Inhalts ([`tresor_fenster`]) durch den Inhalt ersetzen. Für die Vorschau des
/// Entwurfs, die den Inhalt ohne Passwort zeigt. `None`: Die Seite hat kein Passwortfenster.
pub fn tresor_oeffnen(html: &str, inhalt: &str) -> Option<String> {
    let start = html.find("<section class=\"block verschluesselt\"")?;
    let ende = start + html[start..].find("</section>")? + "</section>".len();
    Some(format!("{}{inhalt}{}", &html[..start], &html[ende..]))
}

/// Der Inhalt von `<main id="inhalt" …>` eines Dokuments (für verschlüsselte Inhalte: Was das
/// Skript nach dem Entschlüsseln an die Stelle des Passwortfensters setzt).
pub fn main_inhalt(html: &str) -> Option<&str> {
    let start = html.find("<main id=\"inhalt\"")?;
    let innen = start + html[start..].find('>')? + 1;
    let ende = html.rfind("</main>")?;
    (ende >= innen).then(|| html[innen..ende].trim_matches('\n'))
}

/// Die Seite für Adressen, die es nicht gibt (`404.html`).
pub fn nicht_gefunden(u: &Umgebung) -> Dokument {
    let w = u.w();
    let mut main = format!("<section class=\"block hinweis\">\n<div class=\"lesespalte\">\n<h1 class=\"titel-gross\">{}</h1>\n<p class=\"lead\">{}</p>\n", esc(w.nicht_gefunden), esc(w.nicht_gefunden_text));
    let _ = writeln!(main, "<p class=\"knopf-zeile\"><a class=\"knopf\" href=\"{}\">{}</a></p>", esc(&u.adresse("/")), esc(w.zur_startseite));
    main.push_str("</div>\n</section>\n");
    let name = u.stand.website.name.as_str();
    let voll = if name.is_empty() { w.nicht_gefunden.to_string() } else { format!("{} · {name}", w.nicht_gefunden) };
    let mut k = Kopf::neu(voll, "", "/".into());
    k.noindex = true;
    k.markieren = false;
    rahmen(u, k, &main)
}

/// Der Hinweis im Wartungsmodus (`website::wartung`), für die Startseite und (`fehlerseite`) für jede
/// Adresse, die gerade fehlt. `text` ist der eigene Satz, leer gilt der vorgegebene. Die Startseite ist
/// nicht von Suchmaschinen ausgenommen: Ein Zwischenstand soll sie nicht aus dem Index werfen.
pub fn wartung(u: &Umgebung, text: &str, fehlerseite: bool) -> Dokument {
    let (titel, satz) = match u.sprache.as_str() {
        "en" => ("Maintenance", "This website is being worked on and will be back soon."),
        "fr" => ("Maintenance", "Ce site est en cours de maintenance et sera bientôt de retour."),
        "es" => ("Mantenimiento", "Este sitio web está en mantenimiento y volverá pronto."),
        _ => ("Wartungsarbeiten", "Diese Website wird gerade überarbeitet und ist bald wieder da."),
    };
    let satz = if text.trim().is_empty() { satz } else { text };
    let main = format!("<section class=\"block hinweis\">\n<div class=\"lesespalte\">\n<h1 class=\"titel-gross\">{}</h1>\n{}</div>\n</section>\n", esc(titel), absaetze(satz, "lead"));
    let name = u.stand.website.name.as_str();
    let voll = if name.is_empty() { titel.to_string() } else { format!("{titel} · {name}") };
    let mut k = Kopf::neu(voll, "", "/".into());
    k.noindex = fehlerseite;
    k.markieren = false;
    rahmen(u, k, &main)
}

// ------------------------------------------------------------ Favicon, Hinweise

/// Was die Darstellung neben dem Stand braucht (aus `ausgabe::Werte`, dazu die Leiste der
/// Vorschau).
#[derive(Clone, Debug, Default)]
pub struct Optionen {
    /// Es gibt ein Favicon.
    pub favicon: bool,
    /// „Publisher by SlowAutomatics“ im Fuß.
    pub publisher_hinweis: bool,
    /// Die Website ist in Wartung (`website::wartung`): Den Feed gibt es gerade nicht.
    pub wartung: bool,
    /// Das Kontaktformular nimmt an: Nur in der statischen Website, wenn der Briefkasten auf dem
    /// Webspace eine Probe bestanden hat; sonst steht an seiner Stelle ein Hinweis.
    pub kontakt: bool,
    /// Ein Hinweis oben auf der Seite (geschützter Beitrag in der Vorschau).
    pub hinweis_leiste: Option<Leiste>,
}

/// Ein Hinweis oben auf der Seite: Text und wahlweise ein Link (lokal, `lokales_ziel`).
#[derive(Clone, Debug)]
pub struct Leiste {
    pub text: &'static str,
    pub link: Option<(String, &'static str)>,
}

impl Leiste {
    /// Vorschau des Entwurfs: das Passwortfenster, wie Besucher es sehen, und der Link zum Inhalt.
    /// `seite`: eine geschützte Seite, sonst ein geschützter Beitrag.
    pub fn vorschau_geschuetzt(sprache: &str, inhalt: String, seite: bool) -> Leiste {
        let (text, link) = match (sprache, seite) {
            ("en", false) => ("Preview: this post is password protected. Visitors see this password window.", "View content"),
            ("en", true) => ("Preview: this page is password protected. Visitors see this password window.", "View content"),
            ("fr", false) => ("Aperçu : cet article est protégé par un mot de passe. Les visiteurs voient cette fenêtre.", "Voir le contenu"),
            ("fr", true) => ("Aperçu : cette page est protégée par un mot de passe. Les visiteurs voient cette fenêtre.", "Voir le contenu"),
            ("es", false) => ("Vista previa: esta entrada está protegida con contraseña. Los visitantes ven esta ventana.", "Ver contenido"),
            ("es", true) => ("Vista previa: esta página está protegida con contraseña. Los visitantes ven esta ventana.", "Ver contenido"),
            (_, false) => ("Vorschau: Dieser Beitrag ist passwortgeschützt. Besucher sehen dieses Passwortfenster.", "Inhalt ansehen"),
            (_, true) => ("Vorschau: Diese Seite ist passwortgeschützt. Besucher sehen dieses Passwortfenster.", "Inhalt ansehen"),
        };
        Leiste { text, link: Some((inhalt, link)) }
    }

    /// Vorschau des Entwurfs mit einem Kontaktformular, das annimmt: Senden geht erst auf der
    /// veröffentlichten Website (die Vorschau nimmt nichts an).
    pub fn vorschau_formular(sprache: &str) -> Leiste {
        let text = match sprache {
            "en" => "Preview: the form only sends on the published website.",
            "fr" => "Aperçu : le formulaire n’envoie rien avant la publication du site.",
            "es" => "Vista previa: el formulario solo envía en el sitio web publicado.",
            _ => "Vorschau: Das Formular sendet erst auf der veröffentlichten Website.",
        };
        Leiste { text, link: None }
    }

    /// Vorschau mit Inhalt: der Weg zurück zum Passwortfenster.
    pub fn vorschau_inhalt(sprache: &str, fenster: String) -> Leiste {
        let (text, link) = match sprache {
            "en" => ("Preview with content: visitors only see the password window until they enter the password.", "View password window"),
            "fr" => ("Aperçu avec contenu : les visiteurs ne voient que la fenêtre du mot de passe tant qu’ils ne l’ont pas saisi.", "Voir la fenêtre du mot de passe"),
            "es" => ("Vista previa con contenido: los visitantes solo ven la ventana de contraseña hasta que la introducen.", "Ver la ventana de contraseña"),
            _ => ("Vorschau mit Inhalt: Besucher sehen nur das Passwortfenster, bis sie das Passwort eingeben.", "Passwortfenster ansehen"),
        };
        Leiste { text, link: Some((fenster, link)) }
    }
}

/// „öffnet in neuem Tab“ in der Sprache der Seite.
fn neuer_tab(sprache: &str) -> &'static str {
    match sprache {
        "en" => "opens in a new tab",
        "fr" => "s’ouvre dans un nouvel onglet",
        "es" => "se abre en una pestaña nueva",
        _ => "öffnet in neuem Tab",
    }
}

/// `<link>`-Elemente für das Favicon: eine quadratische PNG-Datei unter festem Namen in der Wurzel
/// (`statik::FAVICON`), für den Browser-Tab und als Symbol auf dem Startbildschirm. Weitere Größen
/// gibt es nicht; Browser und Systeme verkleinern das Bild selbst.
fn favicon_links(u: &Umgebung) -> &'static str {
    if !u.optionen.favicon { return ""; }
    "<link rel=\"icon\" type=\"image/png\" href=\"/favicon.png\">\n<link rel=\"apple-touch-icon\" href=\"/favicon.png\">\n"
}

/// Schmale Leiste oben mit dem Hinweis aus `Optionen::hinweis_leiste`, wenn es einen gibt.
fn leiste(u: &Umgebung) -> String {
    let mut h = String::new();
    if let Some(l) = &u.optionen.hinweis_leiste {
        let link = match &l.link {
            Some((ziel, text)) => format!(" <a href=\"{}\">{}</a>", esc(lokal_oder_start(ziel)), esc(text)),
            None => String::new(),
        };
        let _ = writeln!(h, "<div class=\"wartung-leiste hinweis-leiste\" role=\"note\"><p>{}{link}</p></div>", esc(l.text));
    }
    h
}

/// Das Zeichen von Publisher (Bogen mit Punkt) in der Textfarbe, ohne die helle Fläche.
const PUBLISHER_SYMBOL: &str = "<svg class=\"publisher-symbol\" viewBox=\"10 12 78 78\" width=\"14\" height=\"14\" aria-hidden=\"true\" focusable=\"false\"><path d=\"M78.32 46.55A31 31 0 1 1 53.38 22.47\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"9\" stroke-linecap=\"round\"/><circle cx=\"78\" cy=\"21\" r=\"7.5\" fill=\"currentColor\"/></svg>";

/// „Publisher by SlowAutomatics“ im Fuß, dezent; abschaltbar in den Einstellungen der Website.
fn publisher_hinweis(u: &Umgebung) -> String {
    if !u.optionen.publisher_hinweis { return String::new(); }
    format!(
        "<a class=\"publisher-hinweis\" href=\"https://slowautomatics.com\" target=\"_blank\" rel=\"noopener noreferrer\" aria-label=\"Publisher by SlowAutomatics ({})\">{PUBLISHER_SYMBOL}<span>Publisher by SlowAutomatics</span></a>\n",
        esc(neuer_tab(&u.sprache))
    )
}

// ------------------------------------------------------------ Feed, Sitemap, robots.txt

/// Atom-Feed `/feed.xml` der neuesten Texte (höchstens 20) mit vollem Inhalt (geschützte nur mit
/// Titel und Link): jeder Text in der Fassung in der Sprache der Website, sonst das Original mit
/// Sprachkürzel im Titel und eigenem `xml:lang`.
pub fn feed(u: &Umgebung) -> String {
    let w = &u.stand.website;
    let basis = &u.basis;
    let l = u.sprache.as_str();
    let texte = u.stand.texte_neueste_zuerst();
    let aktualisiert = texte.first().map(|t| t.veroeffentlicht_am.max(u.erstellt)).unwrap_or(u.erstellt);
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    let _ = writeln!(x, "<feed xmlns=\"http://www.w3.org/2005/Atom\" xml:lang=\"{}\">", esc(l));
    let _ = writeln!(x, "<title>{}</title>", esc(&w.name));
    let beschreibung = w.beschreibung.trim();
    if !beschreibung.is_empty() { let _ = writeln!(x, "<subtitle>{}</subtitle>", esc(beschreibung)); }
    let _ = writeln!(x, "<link rel=\"self\" type=\"application/atom+xml\" href=\"{}\"/>", esc(&format!("{basis}{}", u.adresse("/feed.xml"))));
    let _ = writeln!(x, "<link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>", esc(&format!("{basis}{}", u.adresse("/"))));
    let _ = writeln!(x, "<id>{}</id>", esc(&format!("{basis}{}", u.adresse("/"))));
    let _ = writeln!(x, "<updated>{}</updated>", zeit(aktualisiert));
    x.push_str("<generator>SlowAutomatics Publisher</generator>\n");
    for t in texte.into_iter().take(20) {
        let adresse = format!("{basis}{}", u.adresse(&format!("/beitraege/{}", t.slug)));
        x.push_str("<entry>\n");
        let _ = writeln!(x, "<title>{}</title>", esc(&t.titel));
        let _ = writeln!(x, "<link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>", esc(&adresse));
        let _ = writeln!(x, "<id>urn:uuid:{}</id>", t.id);
        let _ = writeln!(x, "<published>{}</published>\n<updated>{}</updated>", zeit(t.veroeffentlicht_am), zeit(t.veroeffentlicht_am));
        if !t.autor.trim().is_empty() { let _ = writeln!(x, "<author><name>{}</name></author>", esc(t.autor.trim())); }
        // Ein geschützter Beitrag (ab 0.4.0) steht nur mit Titel und Link im Feed: keine
        // Begriffe, keine Kurzbeschreibung (auch nicht mit `kurzZeigen`), kein Inhalt.
        if t.geschuetzt() {
            x.push_str("</entry>\n");
            continue;
        }
        for k in &t.kategorien { let _ = writeln!(x, "<category term=\"{}\"/>", esc(k)); }
        if !t.beschreibung.trim().is_empty() { let _ = writeln!(x, "<summary>{}</summary>", esc(t.beschreibung.trim())); }
        let inhalt = textbloecke(u, &t.bloecke, Ausgabe::Feed { basis, text: &adresse });
        let _ = writeln!(x, "<content type=\"html\">{}</content>", esc(&inhalt));
        x.push_str("</entry>\n");
    }
    x.push_str("</feed>\n");
    x
}

/// Sitemap: alle ungeschützten Seiten und Texte unter ihrer Adresse (`canonical`). Ohne
/// eingestellte Adresse bleibt sie leer: Eine Sitemap braucht absolute Adressen.
pub fn sitemap(u: &Umgebung) -> String {
    let basis = &u.basis;
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    if basis.is_empty() {
        x.push_str("</urlset>\n");
        return x;
    }
    for s in u.stand.seiten.iter().filter(|s| !s.schutz.aktiv) {
        let _ = writeln!(x, "<url><loc>{}</loc><lastmod>{}</lastmod></url>", esc(&format!("{basis}{}", u.adresse(&s.slug))), zeit(u.erstellt));
    }
    // Geschützte Beiträge (ab 0.4.0) stehen nicht darin, wie geschützte Seiten.
    for t in u.stand.texte_neueste_zuerst().into_iter().filter(|t| !t.geschuetzt()) {
        let _ = writeln!(x, "<url><loc>{}</loc><lastmod>{}</lastmod></url>", esc(&format!("{basis}{}", u.adresse(&format!("/beitraege/{}", t.slug)))), zeit(t.veroeffentlicht_am));
    }
    x.push_str("</urlset>\n");
    x
}

/// robots.txt: offen mit Sitemap, sonst (Passwort, nicht eingerichtet) alles gesperrt. Die Website
/// hat keine Verwaltung und keine Schnittstelle; robots.txt nennt darum auch keine.
pub fn robots(basis: &str, offen: bool) -> String {
    if !offen {
        return "User-agent: *\nDisallow: /\n".to_string();
    }
    let mut r = String::from("User-agent: *\nAllow: /\n");
    if !basis.is_empty() { let _ = writeln!(r, "\nSitemap: {basis}/sitemap.xml"); }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zeit::Dauer;
    use crate::website::stand::*;
    use serde_json::json;


    fn text(titel: &str, slug: &str, tage: i64) -> VeroeffentlichterText {
        VeroeffentlichterText {
            id: Uuid::new_v4(),
            titel: titel.into(),
            slug: slug.into(),
            beschreibung: "Ein <b>Anriss</b> & mehr".into(),
            autor: "Kim Beispiel".into(),
            kategorien: vec!["Stadtklima".into()],
            revision: 3,
            veroeffentlicht_am: Zeitpunkt::jetzt() - Dauer::tage(tage),
            versatz_minuten: 0,
            bloecke: json!([
                { "id": "b1", "art": "ueberschrift", "text": "Messnetz <script>alert(1)</script>", "daten": { "ebene": 2 } },
                { "id": "b2", "art": "absatz", "text": "Erste Zeile\nzweite Zeile", "daten": {} },
                { "id": "b3", "art": "liste", "text": "Punkt eins", "daten": {} },
                { "id": "b4", "art": "liste", "text": "Punkt zwei", "daten": {} },
                { "id": "b5", "art": "liste", "text": "Nummer eins", "daten": { "nummeriert": true } },
                { "id": "b6", "art": "tabelle", "text": "Ort\tWert\nInnenstadt\t21 °C", "daten": {} },
                { "id": "b7", "art": "zitat", "text": "Ein \"Zitat\"", "daten": {} },
                { "id": "b8", "art": "schritte", "text": "Messen\n\nAuswerten", "daten": {} }
            ]),
            medien: vec![],
            vorschaubild: None,
            angaben: vec![],
            schutz: None,
            gliederung: None,
            seite: None,
        }
    }

    fn stand_mit(texte: Vec<VeroeffentlichterText>) -> Stand {
        let start = Seite {
            id: Uuid::new_v4(),
            titel: "Startseite".into(),
            slug: "/".into(),
            beschreibung: "".into(),
            revision: 1,
            schutz: Schutz { aktiv: false, hash: None },
            bloecke: crate::website::bausteine::aus_seite(&[
                Baustein { id: "a".into(), art: "aufmacher".into(), daten: json!({ "titel": "Hallo <Welt>", "text": "Lead", "cta": "Mehr" }) },
                Baustein { id: "b".into(), art: "textliste".into(), daten: json!({ "titel": "Neue Texte" }) },
                Baustein { id: "c".into(), art: "kontakt".into(), daten: json!({ "titel": "Kontakt", "text": "Schreib mir.", "email": "kontakt@example.org" }) },
            ], "E-Mail"),
            gliederung: None,
        };
        let blog = Seite { id: Uuid::new_v4(), titel: "Blog".into(), slug: "/blog".into(), bloecke: json!([{ "id": "t", "art": "textliste", "text": "", "daten": { "titel": "Alle" } }]), ..start.clone() };
        Stand {
            format: FORMAT,
            website: Grunddaten {
                name: "Alex Beispiel".into(),
                sprache: "de".into(),
                adresse: "beispiel.example.org".into(),
                beschreibung: "Texte über Stadtklima".into(),
                theme: "linie".into(),
                farben: Farben { schema: "papier".into(), eigene: EigeneFarben { hintergrund: "#ffffff".into(), text: "#000000".into(), akzent: "#ff0000".into() } },
                blog: Blog { seite_id: Some(blog.id), layout: "liste".into() },
                design: Default::default(),
            },
            kopfmenue: vec![blog.id.to_string(), "suche".into()],
            seiten: vec![start, blog],
            texte,
            medien: Default::default(),
            warnungen: vec![],
            rahmen: Default::default(),
            favicon: None,
        }
    }

    /// Die Dateien der Ausgabe in Tests: Theme-Dateien unter `/theme/<name>` (ohne Prüfsumme).
    fn statisch() -> &'static Statisch {
        static S: std::sync::OnceLock<Statisch> = std::sync::OnceLock::new();
        S.get_or_init(|| Statisch { dateien: BTreeMap::new(), https: true })
    }

    fn umgebung(s: &Stand) -> Umgebung<'_> { Umgebung::neu(s, Zeitpunkt::jetzt(), "https://beispiel.example.org".into(), Optionen::default(), statisch()) }

    /// Die Suche (E19): Seite mit Formular, Index-Adresse und Skript; der Index nennt geschützte
    /// Texte nur mit Titel (Anriss nur mit `kurzZeigen`), ohne Kategorien.
    #[test]
    fn suche_seite_und_index() {
        let offen = text("Hitze in der Stadt", "hitze", 1);
        let mut zu = text("Geheime Messung", "geheim", 2);
        zu.schutz = Some(crate::inhalte::BeitragsSchutz { hash: "x".into(), kurz_zeigen: false });
        zu.beschreibung = "Nur für Mitglieder".into();
        zu.kategorien = vec!["Verborgen".into()];
        let mut kurz = text("Kurz gezeigt", "kurz", 3);
        kurz.schutz = Some(crate::inhalte::BeitragsSchutz { hash: "x".into(), kurz_zeigen: true });
        kurz.beschreibung = "Darf man lesen".into();
        let voll = stand_mit(vec![offen, zu, kurz]);
        let s = voll.ohne_geschuetzte_inhalte().unwrap();
        let u = umgebung(&s);
        let d = suche::seite(&u);
        for teil in ["<section class=\"block suche\" data-index=\"/suche.json\"", "action=\"/suche/\" method=\"get\"", "<input id=\"suche-q\" name=\"q\" type=\"search\"", "<script src=\"/theme/suche.js", "<meta name=\"robots\" content=\"noindex\">", "<template class=\"suche-vorlage\"><span class=\"schutz-marke\"", "<noscript>"] {
            assert!(d.html.contains(teil), "{teil}");
        }
        let i: Value = serde_json::from_str(&suche::index(&u)).unwrap();
        assert_eq!((i["format"].as_i64(), i["sprache"].as_str()), (Some(1), Some("de")));
        let t = i["texte"].as_array().unwrap();
        assert_eq!(t.iter().map(|x| x["titel"].as_str().unwrap()).collect::<Vec<_>>(), ["Hitze in der Stadt", "Geheime Messung", "Kurz gezeigt"], "neueste zuerst");
        assert_eq!(t[0]["adresse"], "/beitraege/hitze/");
        assert_eq!(t[0]["anriss"], "Ein <b>Anriss</b> & mehr", "Text, kein HTML: das Skript setzt textContent");
        assert_eq!(t[0]["kategorien"], json!(["Stadtklima"]));
        assert!(t[0].get("tags").is_none(), "ab Etappe 7 keine Schlagworte");
        assert!(t[0].get("geschuetzt").is_none() && t[0]["datum"].as_str().is_some() && t[0]["datumText"].as_str().is_some());
        assert_eq!(t[1]["geschuetzt"], true);
        for fehlt in ["anriss", "kategorien"] { assert!(t[1].get(fehlt).is_none(), "{fehlt}"); }
        assert!(!i.to_string().contains("Verborgen") && !i.to_string().contains("Nur für Mitglieder"));
        assert_eq!((t[2]["geschuetzt"].clone(), t[2]["anriss"].clone()), (json!(true), json!("Darf man lesen")));
        assert!(t[2].get("kategorien").is_none());
        // Auch aus dem vollständigen Stand bleibt die Kurzbeschreibung ohne `kurzZeigen` draußen.
        let roh: Value = serde_json::from_str(&suche::index(&umgebung(&voll))).unwrap();
        assert!(roh["texte"][1].get("anriss").is_none());
    }

    /// Die Gliederung (docs/TEXTE.md): erst ab zwei Überschriften, über dem Text oder links daneben,
    /// mit Sprungmarken an den Überschriften; auf einer Seite ohne die Hauptüberschrift und erst vor
    /// dem Abschnitt mit der ersten Überschrift; nie im Feed.
    #[test]
    fn gliederung_auf_der_website() {
        let mut t = text("Hitze in der Stadt", "hitze", 1);
        let s = stand_mit(vec![]);
        let u = umgebung(&s);
        assert!(!beitrag(&u, &t).html.contains("class=\"gliederung\""), "Vorgabe: keine Gliederung");
        t.gliederung = Some("oben".into());
        assert!(!beitrag(&u, &t).html.contains("class=\"gliederung\""), "eine Überschrift ist keine Gliederung");
        let mut b = t.bloecke.as_array().unwrap().clone();
        b.push(json!({ "id": "b9", "art": "ueberschrift", "text": "Auswertung", "daten": { "ebene": 3 } }));
        t.bloecke = Value::Array(b);
        let h = beitrag(&u, &t).html;
        let nav = "<nav class=\"gliederung\" data-ort=\"oben\" aria-labelledby=\"gliederung-titel\">\n<p class=\"gliederung-titel\" id=\"gliederung-titel\">Inhalt</p>\n<ol>\n\
            <li><a href=\"#g-b1\">Messnetz &lt;script&gt;alert(1)&lt;/script&gt;</a></li>\n<li class=\"tiefe-1\"><a href=\"#g-b9\">Auswertung</a></li>\n</ol>\n</nav>\n";
        assert!(h.contains(&format!("</header>\n{nav}<div class=\"beitrag-text\">")), "{h}");
        assert!(h.contains("<h2 id=\"g-b1\">") && h.contains("<h3 id=\"g-b9\">") && h.contains("<article class=\"beitrag\""));
        t.gliederung = Some("links".into());
        let h = beitrag(&u, &t).html;
        assert!(h.contains("<article class=\"beitrag mit-gliederung\"") && h.contains("</header>\n<div class=\"gliederung-raster\">\n<nav class=\"gliederung\" data-ort=\"links\""), "{h}");
        let mut s = stand_mit(vec![t]);
        assert!(!feed(&umgebung(&s)).contains("g-b1"), "der Feed kennt keine Sprungmarken");
        s.seiten[0].bloecke = json!([
            { "id": "h", "art": "ueberschrift", "text": "Willkommen", "daten": { "ebene": 2 } },
            { "id": "p", "art": "absatz", "text": "Vorweg", "daten": {} },
            { "id": "x", "art": "ueberschrift", "text": "Erstens", "daten": { "ebene": 2 } },
            { "id": "y", "art": "ueberschrift", "text": "Zweitens", "daten": { "ebene": 2 } }
        ]);
        s.seiten[0].gliederung = Some("oben".into());
        let h = seite(&umgebung(&s), &s.seiten[0]).html;
        assert!(!h.contains("#g-h") && h.contains("<h1 class=\"titel\">Willkommen</h1>"), "die Hauptüberschrift gehört nicht zur Gliederung: {h}");
        let (vor, nach) = (h.find("Vorweg").unwrap(), h.find("<section class=\"block block-gliederung\"").unwrap());
        assert!(vor < nach && nach < h.find("id=\"g-x\"").unwrap(), "{h}");
        s.seiten[0].gliederung = Some("links".into());
        let h = seite(&umgebung(&s), &s.seiten[0]).html;
        assert!(h.contains("<div class=\"gliederung-raster seite-gliederung\">\n<nav class=\"gliederung\" data-ort=\"links\""), "{h}");
    }

    /// Das Kopfmenü: Seiten und Suche in der Reihenfolge des Stands, die aktuelle markiert, eine
    /// Seite mit Passwort nie; die Suche mit dem Wort der Sprache der Website.
    #[test]
    fn kopfmenue_aus_dem_stand() {
        let mut s = stand_mit(vec![]);
        let u = umgebung(&s);
        let blog = seite(&u, &s.seiten[1]).html;
        assert!(blog.contains("<nav class=\"hauptnavigation\" aria-label=\"Hauptnavigation\">\n<ul>\n<li><a href=\"/blog/\" aria-current=\"page\">Blog</a></li>\n<li><a href=\"/suche/\">Suche</a></li>\n</ul>\n</nav>\n"), "{blog}");
        let start = seite(&u, &s.seiten[0]).html;
        assert!(start.contains("hauptnavigation") && !start.contains("aria-current"), "die Startseite steht nicht im Menü");
        s.website.sprache = "en".into();
        s.seiten[1].schutz.aktiv = true;
        let h = seite(&umgebung(&s), &s.seiten[0]).html;
        assert!(h.contains("<li><a href=\"/suche/\">Search</a></li>") && !h.contains(">Blog</a></li>"), "{h}");
        s.kopfmenue.clear();
        assert!(!seite(&umgebung(&s), &s.seiten[0]).html.contains("hauptnavigation"));
    }

    /// Der Fuß: „© Jahr Name“, die Kontaktangaben nur, wenn der Stand sie führt.
    #[test]
    fn fuss_mit_copyright_und_kontakt() {
        let mut s = stand_mit(vec![]);
        let h = seite(&umgebung(&s), &s.seiten[0]).html;
        assert!(h.contains("<p class=\"fuss-name\">© ") && h.contains(" Alex Beispiel</p>") && !h.contains("fuss-kontakt"), "{h}");
        s.rahmen.kontaktdaten = Some(Kontaktdaten { email: "alex@example.org".into(), telefon: "+49 (30) 123 45".into() });
        let h = seite(&umgebung(&s), &s.seiten[0]).html;
        assert!(h.contains("<p class=\"fuss-kontakt\"><a href=\"mailto:alex@example.org\">alex@example.org</a><span class=\"fuss-trenner\" aria-hidden=\"true\"> · </span><a href=\"tel:+493012345\">+49 (30) 123 45</a></p>"), "{h}");
        s.rahmen.kontaktdaten = Some(Kontaktdaten { email: "kein\"><b>".into(), telefon: String::new() });
        assert!(!seite(&umgebung(&s), &s.seiten[0]).html.contains("fuss-kontakt"), "nur eine gültige Adresse");
    }

    #[test]
    fn maskiert_alles_aus_daten() {
        assert_eq!(esc("<a href=\"x\">'&'</a>"), "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;");
        let s = stand_mit(vec![text("Titel <script>alert(1)</script>", "titel", 1)]);
        let u = umgebung(&s);
        let d = beitrag(&u, &s.texte[0]);
        assert!(!d.html.contains("<script>"), "{}", d.html);
        assert!(d.html.contains("Titel &lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(d.html.contains("Ein &lt;b&gt;Anriss&lt;/b&gt; &amp; mehr"));
        let start = seite(&u, &s.seiten[0]);
        assert!(start.html.contains("Hallo &lt;Welt&gt;"));
        assert!(!start.html.contains("<Welt>"));
    }

    #[test]
    fn textbloecke_werden_semantisch() {
        let s = stand_mit(vec![text("T", "t", 1)]);
        let u = umgebung(&s);
        let h = textbloecke(&u, &s.texte[0].bloecke, Ausgabe::Website);
        assert!(h.contains("<h2 id=\"g-b1\">Messnetz &lt;script&gt;"), "mit Sprungmarke für die Gliederung");
        assert!(h.contains("<p>Erste Zeile<br>\nzweite Zeile</p>"));
        assert!(h.contains("<ul>\n<li>Punkt eins</li>\n<li>Punkt zwei</li>\n</ul>\n<ol>\n<li>Nummer eins</li>\n</ol>"), "{h}");
        assert!(h.contains("<th scope=\"col\">Ort</th>") && h.contains("<td>21 °C</td>"));
        assert!(h.contains("<blockquote><p>Ein &quot;Zitat&quot;</p></blockquote>"));
        assert!(h.contains("<li>Messen</li>\n<li>Auswerten</li>"));
    }

    #[test]
    fn beitrag_zeigt_autor_datum_und_kategorien() {
        let s = stand_mit(vec![text("Hitze", "hitze", 0)]);
        let u = umgebung(&s);
        let d = beitrag(&u, &s.texte[0]);
        assert!(d.html.contains("Von Kim Beispiel"));
        assert!(d.html.contains(&datum(s.texte[0].veroeffentlicht_am, 0, "de")));
        assert!(d.html.contains("href=\"/kategorie/stadtklima/\""));
        assert!(!d.html.contains("/tag/") && !d.html.contains("article:tag"), "ab Etappe 7 keine Schlagworte");
        assert!(d.html.contains("<meta property=\"og:type\" content=\"article\">"));
        assert!(d.html.contains("<html lang=\"de\">"));
    }

    #[test]
    fn textliste_zeigt_drei_neueste_und_blog_alle() {
        let s = stand_mit((0..5).map(|i| text(&format!("Text {i}"), &format!("text-{i}"), i)).collect());
        let u = umgebung(&s);
        let start = seite(&u, &s.seiten[0]).html;
        assert!(start.contains("Text 0") && start.contains("Text 2") && !start.contains("Text 3"));
        assert!(start.contains("href=\"/blog/\">Alle Texte</a>"));
        let blog = seite(&u, &s.seiten[1]).html;
        assert!((0..5).all(|i| blog.contains(&format!("/beitraege/text-{i}"))));
        assert!(blog.contains("teaser-liste"));
    }

    #[test]
    fn seite_hat_eine_hauptueberschrift_navigation_und_keine_anmeldung() {
        let s = stand_mit(vec![]);
        let u = umgebung(&s);
        let h = seite(&u, &s.seiten[0]).html;
        assert_eq!(h.matches("<h1").count(), 1);
        assert!(h.contains("class=\"hauptnavigation\""));
        assert!(!h.contains("/admin") && !h.contains("anmelden"), "die Website kennt keine Verwaltung: {h}");
        assert!(h.contains("Noch keine Texte veröffentlicht."));
        // Aufmacher ohne eigenen Link führt zur Blogseite.
        assert!(h.contains("<a class=\"knopf\" href=\"/blog/\">Mehr</a>"));
        // Kein Formular; die Adresse steht als Text da (der Baustein „Kontakt“ entfällt, VEREINFACHUNG.md 4.3).
        assert!(!h.contains("<form") && h.contains("<p>E-Mail kontakt@example.org</p>"), "{h}");
        let blog = seite(&u, &s.seiten[1]).html;
        assert_eq!(blog.matches("<h1").count(), 1);
    }

    #[test]
    fn nur_lokale_ziele() {
        for gut in ["/", "/blog", "/blog/seite/2/", "/beitraege/x/?inhalt=1", "/kategorie/a-b/", "/blog?ziel=//x"] {
            assert_eq!(lokales_ziel(gut), Some(gut), "{gut}");
        }
        for boese in ["//evil.example/pfad", "/\\evil.example", "/a//b", "https://evil.example", "evil", "", "/a\tb", "/a\nb", "/a b", "\\\\evil", "?//evil", "//evil?x", "/\\evil#x"] {
            assert_eq!(lokales_ziel(boese), None, "{boese:?}");
        }
        assert_eq!(lokal_oder_start("//evil.example"), "/");
    }

    #[test]
    fn xml_bekommt_nur_gueltige_zeichen() {
        let mut t = text("Hitze\u{FFFE} in der \u{FFFF}Stadt\u{1}", "hitze", 1);
        t.beschreibung = "Anriss\u{FFFF}".into();
        let s = stand_mit(vec![t]);
        let f = feed(&umgebung(&s));
        assert!(f.contains("<title>Hitze in der Stadt</title>") && f.contains("<summary>Anriss</summary>"), "{f}");
        assert!(!f.contains('\u{FFFE}') && !f.contains('\u{FFFF}') && !f.contains('\u{1}'));
    }

    #[test]
    fn ohne_adresse_keine_absoluten_links() {
        let s = stand_mit(vec![text("Hitze", "hitze", 1)]);
        let mut u = umgebung(&s);
        u.basis = String::new();
        let m = sitemap(&u);
        assert!(!m.contains("<url>") && m.contains("<urlset"), "{m}");
        let h = seite(&u, &s.seiten[0]).html;
        assert!(!h.contains("rel=\"canonical\"") && !h.contains("og:url") && !h.contains("http://") && !h.contains("https://beispiel"), "{h}");
        let f = feed(&u);
        assert!(f.contains("href=\"/beitraege/hitze/\""), "{f}");
    }

    #[test]
    fn links_aus_daten_sind_begrenzt() {
        assert_eq!(sicherer_link("/kontakt"), Some("/kontakt"));
        assert_eq!(sicherer_link("https://beispiel.example.org/x"), Some("https://beispiel.example.org/x"));
        assert_eq!(sicherer_link("javascript:alert(1)"), None);
        assert_eq!(sicherer_link("//fremd.example.org"), None);
        assert_eq!(sicherer_link("data:text/html,x"), None);
        assert!(!ist_email("a@b.c\"><script>"));
    }

    #[test]
    fn feed_und_sitemap_sind_wohlgeformt() {
        let s = stand_mit(vec![text("A & B", "a-b", 1)]);
        let u = umgebung(&s);
        let f = feed(&u);
        assert!(f.contains("<title>A &amp; B</title>"));
        assert!(f.contains("href=\"https://beispiel.example.org/beitraege/a-b/\""));
        assert!(f.contains("&lt;h2&gt;Messnetz &amp;lt;script&amp;gt;"));
        let m = sitemap(&u);
        assert!(m.contains("<loc>https://beispiel.example.org/</loc>") && m.contains("<loc>https://beispiel.example.org/beitraege/a-b/</loc>"));
        assert_eq!(robots("https://beispiel.example.org", true), "User-agent: *\nAllow: /\n\nSitemap: https://beispiel.example.org/sitemap.xml\n");
        assert_eq!(robots("", false), "User-agent: *\nDisallow: /\n");
    }

    /// Checkliste: Auf der Website zeichnet das Theme die Kästchen (`li.erledigt`), das Zeichen
    /// bleibt unsichtbar im Text (Vorleseprogramme, Darstellung ohne Stil). Der Feed kennt keine
    /// Stile und zeigt das Zeichen. Schritte bleiben ohne Zeichen und ohne Klasse.
    #[test]
    fn checkliste_auf_der_website_und_im_feed() {
        let mut t = text("Liste", "liste", 0);
        t.bloecke = json!([
            { "id": "c1", "art": "checkliste", "text": "Leim kaufen\nKlingen schärfen\nBoden fegen", "daten": { "erledigt": [true, false] } },
            { "id": "s1", "art": "schritte", "text": "Anzeichnen\nSägen" },
        ]);
        let s = stand_mit(vec![t]);
        let u = umgebung(&s);
        let h = beitrag(&u, &s.texte[0]).html;
        assert!(h.contains("<ul class=\"checkliste\"><li class=\"erledigt\"><span class=\"unsichtbar\">☑ </span>Leim kaufen</li>\n<li><span class=\"unsichtbar\">☐ </span>Klingen schärfen</li>\n<li><span class=\"unsichtbar\">☐ </span>Boden fegen</li>\n</ul>"), "{h}");
        assert!(h.contains("<ol class=\"schritte\"><li>Anzeichnen</li>\n<li>Sägen</li>\n</ol>"), "{h}");
        assert_eq!(h.matches("class=\"erledigt\"").count(), 1, "{h}");
        let f = feed(&u);
        assert!(f.contains("&lt;ul class=&quot;checkliste&quot;&gt;&lt;li&gt;☑ Leim kaufen&lt;/li&gt;\n&lt;li&gt;☐ Klingen schärfen&lt;/li&gt;"), "{f}");
        assert!(!f.contains("unsichtbar") && !f.contains("erledigt"), "{f}");
    }

    #[test]
    fn daten_in_allen_sprachen() {
        let d = Zeitpunkt::rfc3339_lesen("2026-11-03T10:00:00Z").unwrap();
        assert_eq!(datum(d, 0, "de"), "3. November 2026");
        assert_eq!(datum(d, 0, "en"), "November 3, 2026");
        assert_eq!(datum(d, 0, "fr"), "3 novembre 2026");
        assert_eq!(datum(d, 0, "es"), "3 de noviembre de 2026");
    }

    /// Das Datum gilt in der Ortszeit, mit der der Zeitpunkt gesetzt wurde: 0 Uhr am 1. März in
    /// Mitteleuropa ist in UTC noch der 28. Februar, ein Abend in New York in UTC schon morgen.
    #[test]
    fn datum_in_der_ortszeit_des_versatzes() {
        let mitternacht = Zeitpunkt::rfc3339_lesen("2027-03-01T00:00:00+01:00").unwrap();
        assert_eq!(datum(mitternacht, 0, "de"), "28. Februar 2027", "ohne Versatz wie bisher in UTC");
        assert_eq!(datum(mitternacht, 60, "de"), "1. März 2027");
        let abend = Zeitpunkt::rfc3339_lesen("2026-11-03T21:30:00-05:00").unwrap();
        assert_eq!(datum(abend, 0, "en"), "November 4, 2026");
        assert_eq!(datum(abend, -300, "en"), "November 3, 2026");
        // Über die Jahresgrenze, an den Rändern der Zeitzonen der Erde.
        let silvester = Zeitpunkt::rfc3339_lesen("2026-12-31T11:00:00Z").unwrap();
        assert_eq!(datum(silvester, 840, "fr"), "1 janvier 2027");
        assert_eq!(datum(Zeitpunkt::rfc3339_lesen("2027-01-01T11:00:00Z").unwrap(), -720, "es"), "31 de diciembre de 2026");
    }

    #[test]
    fn optionen_im_rahmen() {
        let s = stand_mit(vec![]);
        let mut u = umgebung(&s);
        let ohne = seite(&u, &s.seiten[0]).html;
        assert!(!ohne.contains("rel=\"icon\"") && !ohne.contains("publisher-hinweis") && !ohne.contains("wartung-leiste"));
        let leiste = Leiste::vorschau_geschuetzt("de", "/beitraege/x?inhalt=1".into(), false);
        u.optionen = Optionen { favicon: true, publisher_hinweis: true, hinweis_leiste: Some(leiste), ..Default::default() };
        let mit = seite(&u, &s.seiten[0]).html;
        assert!(mit.contains("<link rel=\"icon\" type=\"image/png\" href=\"/favicon.png\">\n<link rel=\"apple-touch-icon\" href=\"/favicon.png\">\n"), "{mit}");
        assert!(mit.contains("<div class=\"wartung-leiste hinweis-leiste\" role=\"note\"><p>Vorschau: Dieser Beitrag ist passwortgeschützt. Besucher sehen dieses Passwortfenster. <a href=\"/beitraege/x?inhalt=1\">Inhalt ansehen</a></p></div>"), "{mit}");
        assert!(mit.contains("<a class=\"publisher-hinweis\" href=\"https://slowautomatics.com\" target=\"_blank\" rel=\"noopener noreferrer\" aria-label=\"Publisher by SlowAutomatics (öffnet in neuem Tab)\">"));
        assert!(mit.contains("stroke=\"currentColor\""));
        // Die Leiste steht oben, der Hinweis im Fuß.
        assert!(mit.find("wartung-leiste").unwrap() < mit.find("<header").unwrap());
        assert!(mit.find("publisher-hinweis").unwrap() > mit.find("<footer").unwrap());
        assert!(mit.find("publisher-hinweis").unwrap() < mit.find("</footer>").unwrap());
        assert!(!mit.contains("style=\""), "die CSP der Website erlaubt keine Stilattribute");
        for (sprache, text) in [("en", "opens in a new tab"), ("fr", "s’ouvre dans un nouvel onglet"), ("es", "se abre en una pestaña nueva")] {
            let mut s2 = stand_mit(vec![]);
            s2.website.sprache = sprache.into();
            let mut u2 = umgebung(&s2);
            u2.optionen = u.optionen.clone();
            let h = seite(&u2, &s2.seiten[0]).html;
            assert!(h.contains(text), "{sprache}");
        }
    }

    /// Eine Website auf Englisch: Texte erscheinen, wie sie sind, ohne Hinweis und indexierbar.
    #[test]
    fn texte_in_der_sprache_der_website() {
        let mut s = stand_mit(vec![text("Heat in the city", "hitze", 1)]);
        s.website.sprache = "en".into();
        let u = umgebung(&s);
        let h = seite(&u, &s.seiten[0]).html;
        assert!(h.contains("<html lang=\"en\">") && h.contains("<section class=\"block block-aufmacher\" lang=\"en\">"), "{h}");
        assert!(h.contains("<h3 class=\"teaser-titel\"><a href=\"/beitraege/hitze/\">Heat in the city</a>"), "{h}");
        assert!(!h.contains("sprachkuerzel") && !h.contains("hreflang="), "{h}");
        let t = beitrag(&u, &s.texte[0]).html;
        assert!(t.contains("<article class=\"beitrag\" lang=\"en\">") && !t.contains("sprachhinweis") && !t.contains("noindex"), "{t}");
        assert!(t.contains("<p class=\"beitrag-meta\"><span class=\"autor\">By Kim Beispiel"), "Wörter der Website in ihrer Sprache: {t}");
        let f = feed(&u);
        assert!(f.contains("xml:lang=\"en\"") && f.contains("<entry>\n<title>Heat in the city</title>"), "{f}");
        assert_eq!(sitemap(&u).matches("<url>").count(), 3);
    }

    /// Jede Seite trägt die Richtlinie als `<meta>` gleich nach dem Zeichensatz, nennt Theme-Dateien
    /// unter ihren Adressen aus dem Bau und ihre Farben in `website.css`, ohne `<style>`.
    #[test]
    fn kopf_der_statischen_seite() {
        let s = stand_mit(vec![]);
        let dateien = Statisch { dateien: [("basis.css", "/theme/basis-1a2b.css"), ("website.css", "/website-3c4d.css")].into_iter().map(|(n, a)| (n.to_string(), a.to_string())).collect(), https: true };
        let u = Umgebung::neu(&s, Zeitpunkt::jetzt(), "https://beispiel.example.org".into(), Optionen::default(), &dateien);
        let h = seite(&u, &s.seiten[0]).html;
        assert!(h.starts_with("<!doctype html>\n<html lang=\"de\">\n<head>\n<meta charset=\"utf-8\">\n<meta http-equiv=\"Content-Security-Policy\" content=\""), "{h}");
        assert!(h.contains("upgrade-insecure-requests"), "HTTPS ist erzwungen");
        assert!(h.contains("<link rel=\"stylesheet\" href=\"/theme/basis-1a2b.css\">") && h.contains("<link rel=\"stylesheet\" href=\"/website-3c4d.css\">\n</head>"), "{h}");
        assert!(!h.contains("<style") && !h.contains("?v="), "{h}");
        let stil = website_stil(&s);
        assert!(stil.starts_with(":root{--farbe-hintergrund:#") && stil.ends_with("}\n"), "{stil}");
    }

    #[test]
    fn dunkles_schema_setzt_color_scheme() {
        let mut s = stand_mit(vec![]);
        s.website.farben.schema = "nacht".into();
        assert!(farbstil(&s).contains("color-scheme:dark"));
        s.website.farben = Farben { schema: "eigen".into(), eigene: EigeneFarben { hintergrund: "red;}*{x".into(), text: "#000000".into(), akzent: "#000000".into() } };
        assert!(farbstil(&s).contains("--farbe-hintergrund:#f3f2f2"));
    }

    // ------------------------------------------------------------ ab 0.1.7

    const SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SHA_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    /// Ein Stand mit zwei Bildern (eins mit Maßen und Bildausschnitt) und einer Seite
    /// mit Galerie, Einbettung, Link-Liste und Zitat.
    fn stand_mit_bloecken() -> (Stand, Uuid, Uuid) {
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let mut s = stand_mit(vec![]);
        s.medien.insert(a, Medium { sha256: SHA_A.into(), typ: "image/jpeg".into(), name: "a.jpg".into(), alt: "Hof am Abend".into(), nur_geschuetzt: vec![], breite: Some(1200), hoehe: Some(800), fokus: Some(Fokus { x: 30, y: 70 }) });
        s.medien.insert(b, Medium { sha256: SHA_B.into(), typ: "image/png".into(), name: "b.png".into(), alt: String::new(), nur_geschuetzt: vec![], breite: None, hoehe: None, fokus: None });
        s.seiten[0].bloecke = crate::website::bausteine::aus_seite(&[
            Baustein { id: "g1".into(), art: "galerie".into(), daten: json!({ "titel": "Bilder", "spalten": 3, "bilder": [{ "medien": a.to_string(), "unterschrift": "Abends" }, { "medien": b.to_string() }, { "medien": Uuid::new_v4().to_string() }] }) },
            Baustein { id: "e1".into(), art: "einbettung".into(), daten: json!({ "adresse": "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ", "titel": "Ein Lied" }) },
            Baustein { id: "e2".into(), art: "einbettung".into(), daten: json!({ "adresse": "https://evil.example/embed" }) },
            Baustein { id: "l1".into(), art: "links".into(), daten: json!({ "titel": "Links", "links": [{ "beschriftung": "Bandcamp", "adresse": "https://beispiel.example.org/x" }, { "beschriftung": "Blog", "adresse": "/blog" }, { "beschriftung": "Böse", "adresse": "javascript:alert(1)" }] }) },
            Baustein { id: "z1".into(), art: "zitat".into(), daten: json!({ "text": "Ein Satz.", "von": "Kim Beispiel, Zeitung" }) },
        ], "E-Mail");
        (s, a, b)
    }

    const DRITTE: [&str; 8] = ["youtube.com", "youtube-nocookie", "youtu.be", "vimeo.com", "spotify.com", "bandcamp.com", "googlevideo", "<iframe"];

    #[test]
    fn neue_bausteine_ohne_klick_ohne_dritte() {
        let (s, _, _) = stand_mit_bloecken();
        let mut u = umgebung(&s);
        u.anfrage.pfad = "/".into();
        let d = seite(&u, &s.seiten[0]);
        let h = &d.html;
        // Galerie: Links auf das Bild in voller Größe, Unterschrift, unbekanntes Medium fehlt.
        assert!(h.contains("<div class=\"galerie galerie-spalten-3\" id=\"galerie-g1\">"), "{h}");
        assert_eq!(h.matches("class=\"galerie-link\"").count(), 2);
        assert!(h.contains(&format!("<a class=\"galerie-link\" href=\"/medien/{SHA_A}-1200.jpg\">")), "{h}");
        assert!(h.contains(&format!("src=\"/medien/{SHA_B}.png\"")), "ohne bekannte Breite: {h}");
        assert!(h.contains("<figcaption class=\"galerie-unterschrift\">Abends</figcaption>"));
        assert!(h.contains("aria-label=\"Bild in voller Größe 2\""), "Link ohne Alternativtext braucht einen Namen");
        // Bild: die eine Datei (kein `srcset`, keine kleineren Größen), Maße, Bildausschnitt als
        // Klasse mit Regel in `website.css`.
        assert!(h.contains(&format!("<img class=\"galerie-bild fokus-30-70 sv-150\" src=\"/medien/{SHA_A}-1200.jpg\" width=\"1200\" height=\"800\"")), "{h}");
        assert!(!h.contains("srcset") && !h.contains("sizes="), "{h}");
        assert!(h.contains("class=\"galerie-bild fokus-30-70 sv-150\""), "{h}");
        let stil = website_stil(&s);
        assert!(stil.contains(".fokus-30-70{object-position:30% 70%;--fokus-x:30%;--fokus-y:70%}") && stil.contains(".sv-150{--sv:1.50}"), "{stil}");
        assert!(!h.contains("<style") && h.contains("<link rel=\"stylesheet\" href=\"/theme/website.css\">"), "{h}");
        // Das erste große Bild lädt sofort, alle anderen verzögert.
        assert_eq!(h.matches("fetchpriority=\"high\"").count(), 1);
        assert!(h.contains("loading=\"lazy\" decoding=\"async\""));
        // Einbettung: nur die Vorschau, kein Rahmen, kein Host des Anbieters (den nennt nur die
        // Richtlinie im Kopf); die fremde Adresse fehlt ganz.
        let koerper = &h[h.find("<body").unwrap()..];
        for x in DRITTE { assert!(!koerper.contains(x), "{x} vor dem Klick: {h}"); }
        assert!(h.contains("frame-src https://www.youtube-nocookie.com"), "{h}");
        assert!(h.contains("<a class=\"knopf einbettung-laden\" href=\"/einbettung/e1/#einbettung-e1\" rel=\"nofollow\">Inhalt von YouTube laden</a>"), "{h}");
        assert_eq!(u.sammler.einbettungen(), ["e1"], "die Seite mit geladenem Rahmen entsteht als eigener Ordner");
        assert!(h.contains("YouTube (Google)") && h.contains("role=\"status\" aria-live=\"polite\""));
        assert!(!h.contains("einbettung-e2") && !h.contains("evil.example"));
        assert!(d.rahmen == vec!["https://www.youtube-nocookie.com"], "{:?}", d.rahmen);
        assert!(h.contains("<script src=\"/theme/basis.js\" defer></script>"), "{h}");
        // Link-Liste: eine Liste mit geprüften Links (Etappe 2a), ohne Verweis auf diese Website;
        // eigene Seiten mit `/` am Ende, javascript: fehlt.
        assert!(h.contains("<li><a href=\"https://beispiel.example.org/x\" rel=\"noopener noreferrer\">Bandcamp</a></li>"), "{h}");
        assert!(h.contains("<li><a href=\"/blog/\" rel=\"noopener noreferrer\">Blog</a></li>") && !h.contains("javascript:") && !h.contains("Böse"));
        // Zitat mit Quelle.
        assert!(h.contains("<figcaption class=\"zitat-quelle\">Kim Beispiel, Zeitung</figcaption>"));
        // Keine Stilattribute (die CSP erlaubt keine), keine Inline-Skripte.
        assert!(!h.contains("style=\"") && !h.contains(" onclick=") && !h.contains(" onload=") && !h.contains(" onerror="), "{h}");
        assert_eq!(h.matches("<script").count(), 1);
    }

    #[test]
    fn einbettung_nach_dem_klick_ohne_skript() {
        let (s, _, _) = stand_mit_bloecken();
        let mut u = umgebung(&s);
        u.anfrage = Anfrage { pfad: "/".into(), einbettung: Some("e1".into()), ..Anfrage::default() };
        let d = seite(&u, &s.seiten[0]);
        let h = &d.html;
        assert!(h.contains("<iframe src=\"https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ\" title=\"Ein Lied\" sandbox=\"allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox\" referrerpolicy=\"strict-origin-when-cross-origin\" allow=\"encrypted-media; picture-in-picture; fullscreen\" allowfullscreen></iframe>"), "{h}");
        assert_eq!(h.matches("<iframe").count(), 1);
        assert!(!h.contains("allow-top-navigation") && !h.contains("allow-forms"));
        // Ohne passende Seite: keine Vorschau, kein Rahmen, keine Erlaubnis.
        let mut ohne = stand_mit(vec![]);
        ohne.seiten[0].bloecke = json!([]);
        let u2 = umgebung(&ohne);
        let d2 = seite(&u2, &ohne.seiten[0]);
        assert!(d2.rahmen.is_empty() && !d2.html.contains("<script"));
    }

    #[test]
    fn einbettung_in_texten_und_im_feed() {
        let mut t = text("Mit Musik", "musik", 0);
        t.bloecke = json!([
            { "id": "s1", "art": "einbettung", "daten": { "adresse": "https://open.spotify.com/embed/album/4aawyAB9vmqN3uQ7FjRGTy" } },
            { "id": "z1", "art": "zitat", "text": "Ein Satz.", "daten": { "von": "Zeitung" } },
            { "id": "e\"x", "art": "einbettung", "daten": { "adresse": "https://open.spotify.com/embed/album/4aawyAB9vmqN3uQ7FjRGTy" } },
        ]);
        t.angaben = vec![crate::inhalte::Angabe { bezeichnung: "Auftraggeber".into(), wert: "Stadtwerke".into() }, crate::inhalte::Angabe { bezeichnung: "Ort".into(), wert: String::new() }];
        let s = stand_mit(vec![t]);
        let mut u = umgebung(&s);
        u.anfrage = Anfrage { pfad: "/beitraege/musik/".into(), ..Anfrage::default() };
        let d = beitrag(&u, &s.texte[0]);
        let h = &d.html;
        assert!(h.contains("href=\"/beitraege/musik/einbettung/s1/#einbettung-s1\""), "{h}");
        assert_eq!(h.matches("einbettung-laden").count(), 1, "unsichere Blockkennung: kein Block");
        let koerper = &h[h.find("<body").unwrap()..];
        for x in DRITTE { assert!(!koerper.contains(x), "{x}: {h}"); }
        assert!(h.contains("<figure class=\"zitat\">\n<blockquote><p>Ein Satz.</p></blockquote>\n<figcaption class=\"zitat-quelle\">Zeitung</figcaption>"), "{h}");
        // Attributtabelle: eigene Angaben ohne leere Felder, dazu Kategorie und Datum.
        assert!(h.contains("<dl class=\"angaben\">\n<div class=\"angabe angabe-eigen\"><dt>Auftraggeber</dt><dd>Stadtwerke</dd></div>"), "{h}");
        assert!(!h.contains("<dt>Ort</dt>"));
        assert!(h.contains("<div class=\"angabe angabe-grund angabe-kategorie\"><dt>Kategorie</dt><dd><a href=\"/kategorie/stadtklima/\">Stadtklima</a></dd></div>"));
        assert!(!h.contains("angabe-schlagworte") && h.contains("angabe-datum\"><dt>Datum</dt><dd><time datetime="));
        assert_eq!(d.rahmen, vec!["https://open.spotify.com"]);
        // Nach dem Klick: Audio mit fester Höhe, ohne Verweis.
        u.anfrage.einbettung = Some("s1".into());
        let h = beitrag(&u, &s.texte[0]).html;
        assert!(h.contains("<iframe src=\"https://open.spotify.com/embed/album/4aawyAB9vmqN3uQ7FjRGTy\"") && h.contains("referrerpolicy=\"no-referrer\" allow=\"encrypted-media\" height=\"352\"></iframe>"), "{h}");
        // Verschlüsselt (E12): keine eigene Seite, der Rahmen wartet in einer Vorlage.
        let mut v = umgebung(&s);
        v.anfrage = Anfrage { pfad: "/beitraege/musik/".into(), verschluesselt: true, ..Anfrage::default() };
        let h = beitrag(&v, &s.texte[0]).html;
        assert!(h.contains("href=\"#einbettung-s1\"") && h.contains("<template class=\"einbettung-vorlage\"><div class=\"einbettung-rahmen einbettung-audio\"><iframe src=\"https://open.spotify.com/"), "{h}");
        assert!(v.sammler.einbettungen().is_empty());
        // Im Feed nie ein Rahmen, nur ein Link auf den Text.
        let f = feed(&umgebung(&s));
        assert!(!f.contains("iframe") && !f.contains("spotify.com") && f.contains("musik/#einbettung-s1"), "{f}");
    }

    #[test]
    fn ohne_eigene_angaben_bleibt_die_tabelle_verborgen() {
        let s = stand_mit(vec![text("Hitze", "hitze", 0)]);
        let h = beitrag(&umgebung(&s), &s.texte[0]).html;
        assert!(h.contains("<dl class=\"angaben angaben-ohne-eigene\">"), "{h}");
        assert!(!h.contains("<script") && !h.contains("srcset"));
    }

    fn bild_medium(sha: char, breite: u32, hoehe: u32, fokus: Option<Fokus>) -> Medium {
        Medium { sha256: sha.to_string().repeat(64), typ: "image/jpeg".into(), name: format!("{sha}.jpg"), alt: String::new(), nur_geschuetzt: vec![], breite: Some(breite), hoehe: Some(hoehe), fokus }
    }

    fn abbildung(id: Uuid) -> Value { json!([{ "id": "b1", "art": "abbildung", "text": "", "daten": { "medien": id.to_string() } }]) }

    /// Hinaus gehen die Bilder der Texte und ihre Vorschaubilder (E3), keine anderen.
    #[test]
    fn hinaus_gehen_die_bilder_der_texte() {
        let [bild, vorschau, fremd] = [(); 3].map(|_| Uuid::new_v4());
        let mut t = text("Hitze", "hitze", 1);
        (t.bloecke, t.medien, t.vorschaubild) = (abbildung(bild), vec![bild], Some(vorschau));
        let mut s = stand_mit(vec![t]);
        for (id, z) in [(bild, 'a'), (vorschau, 'b'), (fremd, 'c')] { s.medien.insert(id, bild_medium(z, 800, 600, None)); }
        assert_eq!(stand::gezeigte_medien(&s), BTreeSet::from([bild, vorschau]));
        let h = beitrag(&umgebung(&s), &s.texte[0]).html;
        assert!(h.contains(&"a".repeat(64)) && !h.contains(&"c".repeat(64)), "{h}");
    }

    /// Bildausschnitt und Seitenverhältnis stehen in `website.css` nur für Bilder, die die Website
    /// öffentlich zeigt: Die Datei liegt offen, und eine Regel nur für ein Bild eines geschützten
    /// Inhalts verriete sein Format.
    #[test]
    fn website_stil_nur_fuer_oeffentliche_bilder() {
        let (mut s, _, _) = stand_mit_bloecken();
        let [geheim, im_beitrag] = [(); 2].map(|_| Uuid::new_v4());
        let mut geschuetzt = s.seiten[0].clone();
        (geschuetzt.id, geschuetzt.slug, geschuetzt.schutz.aktiv) = (Uuid::new_v4(), "/intern".into(), true);
        geschuetzt.bloecke = json!([{ "id": "g", "art": "abbildung", "text": "", "daten": { "medien": geheim.to_string() } }]);
        let mut beitrag_ = text("Nur mit Passwort", "geheim", 1);
        (beitrag_.bloecke, beitrag_.medien) = (abbildung(im_beitrag), vec![im_beitrag]);
        beitrag_.schutz = Some(crate::inhalte::BeitragsSchutz { hash: "x".into(), kurz_zeigen: false });
        let offen = text("Offen", "offen", 2);
        s.medien.insert(geheim, Medium { nur_geschuetzt: vec![geschuetzt.id], ..bild_medium('c', 1670, 1000, Some(Fokus { x: 11, y: 12 })) });
        s.medien.insert(im_beitrag, Medium { nur_geschuetzt: vec![beitrag_.id], ..bild_medium('d', 1210, 1000, Some(Fokus { x: 13, y: 14 })) });
        s.seiten.push(geschuetzt);
        s.texte = vec![beitrag_, offen];
        let stil = website_stil(&crate::website::ausgabe::oeffentlicher_stand(&s));
        // Das öffentliche Bild der Galerie hat seine Regeln.
        assert!(stil.contains(".fokus-30-70{") && stil.contains(".sv-150{"), "{stil}");
        for nie in [".sv-167", ".fokus-11-12", ".sv-121", ".fokus-13-14"] { assert!(!stil.contains(nie), "{nie}: {stil}"); }
    }
}
