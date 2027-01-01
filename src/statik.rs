//! Die statische Website (docs/UMBAU.md 12.2): Aus der neuesten Veröffentlichung entsteht ein
//! Ordner, den jeder Webspace ohne Skripte ausliefert.
//!
//! ```text
//! <website>/ausgabe/
//!   aktuell                       Name des gültigen Ordners (unteilbar ersetzt)
//!   hochgeladen                   Name des zuletzt hochgeladenen Ordners (ab Phase 3)
//!   hochladen                     Name des Ordners, der gerade hochgeladen wird (ab Phase 3)
//!   <nummer>-<sha8>/web/…         Web-Ordner
//!   <nummer>-<sha8>/publisher/    stand.json (signiert), .htpasswd (wahlweise)
//!   .bau-<zufall>/                im Bau
//! ```
//!
//! [`erzeugen`] rechnet nur (gleiche Eingabe, gleiche Bytes) und prüft das Ergebnis
//! ([`pruefung`]); [`schreiben`] legt es ab; [`bauen`] holt die Eingabe aus der Werkstatt, unter
//! der Sperre der öffentlichen Ablage, und merkt sich den Ausgang (`statik.bau`): Schlägt ein Bau
//! fehl oder ändert sich eine Eingabe außerhalb des Stands, gilt die Ausgabe als veraltet.
//!
//! Der Standschlüssel (Ed25519) signiert `stand.json`. Sein privater Teil liegt im Schlüsselbund
//! (`<uuid>/standschluessel`), der öffentliche in der Datenbank (`statik.standschluessel`). Fehlt
//! der private Teil, obwohl der öffentliche bekannt ist, bricht der Bau ab: Ein neuer Schlüssel
//! entsteht nie stillschweigend.
//!
//! Geschützte Beiträge und Seiten gehen nur verschlüsselt hinaus (E12, [`verschluesselung`]): Ihr
//! Inhalt steht im Tresor der Seite, ihre Bilder als `medien/<sha256>.bin`. Den Schlüssel jedes
//! Inhalts hält der Schlüsselbund; fehlt er, bricht der Bau ab. Das Passwort für die ganze Website
//! (E13) geht als `publisher/.htpasswd` (bcrypt) neben den Web-Ordner.

pub mod htaccess;
pub mod paket;
pub mod pruefung;
pub mod stand_json;
pub mod theme;
pub mod verschluesselung;
pub mod vorschau;

use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use crate::website::ausgabe::{self, Statisch, Werte};
use crate::website::geplant::{self, Plan};
use crate::website::stand::Stand;
use crate::zeit::Zeitpunkt;
use ed25519_dalek::SigningKey;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;
use zeroize::Zeroizing;

pub use htaccess::Webspace;
pub use theme::sha256;

/// Ordner der Ausgabe im Ordner der Website.
pub const AUSGABE: &str = "ausgabe";
/// Zeiger auf den gültigen Ordner.
pub const AKTUELL: &str = "aktuell";
/// Zeiger auf den zuletzt hochgeladenen Ordner (schreibt Phase 3); er bleibt beim Aufräumen.
pub const HOCHGELADEN: &str = "hochgeladen";
/// Zeiger auf den Ordner, der gerade hochgeladen wird; auch er bleibt beim Aufräumen.
pub const IM_HOCHLADEN: &str = "hochladen";
/// Vorsilbe der Ordner im Bau.
const BAU: &str = ".bau-";
/// Vorsilbe eines ersetzten Ordners, bis er gelöscht ist.
const ALT: &str = ".alt-";
/// Name des Standschlüssels im Schlüsselbund.
pub const STANDSCHLUESSEL: &str = "standschluessel";
/// Einstellung mit dem öffentlichen Standschlüssel: `{"oeffentlich": "<base64>"}`.
pub const EINSTELLUNG_SCHLUESSEL: &str = "statik.standschluessel";
/// Einstellung mit dem Ausgang des letzten Baus.
pub const EINSTELLUNG_BAU: &str = "statik.bau";
/// Einstellung (`true`), solange ein Bau aussteht, der bei ausgeschalteter Website-Funktion
/// unterblieb ([`nachziehen`]). Der nächste Bau löscht sie.
pub const EINSTELLUNG_OFFEN: &str = "statik.bau_offen";

/// Das Favicon im Web-Ordner (`website::favicon`): die quadratische PNG-Datei des Betreibers
/// unter festem Namen in der Wurzel.
pub const FAVICON: &str = "favicon.png";

/// Woher die Bytes einer Datei kommen.
#[derive(Debug)]
pub enum Inhalt {
    Bytes(Vec<u8>),
    /// Eine Datei der öffentlichen Ablage; beim Schreiben wird ihre Prüfsumme nachgerechnet.
    Ablage(PathBuf),
}

/// Eine Datei des Web-Ordners.
#[derive(Debug)]
pub struct Datei {
    pub inhalt: Inhalt,
    pub sha256: String,
    pub groesse: u64,
}

impl Datei {
    fn aus_bytes(b: Vec<u8>) -> Datei { Datei { sha256: sha256(&b), groesse: b.len() as u64, inhalt: Inhalt::Bytes(b) } }

    /// Die Bytes, wenn sie im Speicher stehen.
    pub fn bytes(&self) -> Option<&[u8]> {
        match &self.inhalt {
            Inhalt::Bytes(b) => Some(b),
            Inhalt::Ablage(_) => None,
        }
    }
}

/// Alles, was in einen Bau eingeht.
pub struct Eingabe {
    pub stand: Arc<Stand>,
    /// Im Wartungsmodus der eigene Satz (leer: der vorgegebene) und der ganze Stand, dessen Bilder
    /// liegen bleiben; `stand` enthält dann nur die Rechtsseiten (`website::wartung`).
    pub wartung: Option<(String, Arc<Stand>)>,
    pub nummer: i32,
    pub erstellt: Zeitpunkt,
    pub website: Uuid,
    /// Ordner der Themes (`Konfig::themes`); fehlt eine Datei dort, gilt die eingebaute.
    pub themes: PathBuf,
    /// Ordner der Schriften (`<oberflaeche>/gemeinsam/schriften`).
    pub schriften: PathBuf,
    /// Die öffentliche Ablage (`<website>/oeffentlich`).
    pub ablage: PathBuf,
    /// Die Logos des Stands (die Dateien des Betreibers ohne Metadaten), nach Prüfsumme.
    pub logos: BTreeMap<String, Vec<u8>>,
    /// Das Favicon ([`FAVICON`]), wenn es eins gibt.
    pub favicon: Option<Vec<u8>>,
    pub publisher_hinweis: bool,
    /// Ohne Passwort für die ganze Website.
    pub offen: bool,
    pub webspace: Webspace,
    /// Die Schlüssel geschützter Beiträge und Seiten nach ihrer Kennung.
    pub schluessel: BTreeMap<Uuid, verschluesselung::Schluessel>,
    /// Die Zeile für `publisher/.htpasswd` (`<name>:<bcrypt>`), wenn die ganze Website ein Passwort
    /// hat und es gesetzt ist.
    pub htpasswd: Option<String>,
    /// `briefkasten.php` und, wenn er bereit ist, das Formular (`schaufenster::briefkasten`).
    pub briefkasten: Option<crate::schaufenster::briefkasten::Bau>,
}

/// Hat der Stand geschützte Beiträge oder Seiten?
pub fn hat_geschuetzte(stand: &Stand) -> bool { !geschuetzte_inhalte(stand).is_empty() }

/// Die Kennungen der geschützten Beiträge und Seiten eines Stands.
pub fn geschuetzte_inhalte(stand: &Stand) -> Vec<Uuid> {
    stand.seiten.iter().filter(|s| s.schutz.aktiv).map(|s| s.id).chain(stand.texte.iter().filter(|t| t.geschuetzt()).map(|t| t.id)).collect()
}

/// Die Prüfsumme in der Adresse eines Bilds (`/medien/<sha>.jpg`, `/medien/<sha>-<breite>.webp`).
fn bild_kennung(v: &str) -> Option<&str> {
    let rest = v.strip_prefix("/medien/")?;
    let (sha, endung) = rest.split_at_checked(64)?;
    if !sha.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) { return None; }
    let endung = match endung.split_once('.') {
        Some((breite, e)) if breite.is_empty() || (breite.len() > 1 && breite.starts_with('-') && breite[1..].bytes().all(|c| c.is_ascii_digit())) => e,
        _ => return None,
    };
    ["jpg", "png", "gif", "webp"].contains(&endung).then_some(sha)
}

/// Ein erzeugter Stand, noch nicht abgelegt.
#[derive(Debug)]
pub struct Ausgabe {
    /// Jede Datei des Web-Ordners nach Pfad.
    pub web: BTreeMap<String, Datei>,
    /// `publisher/stand.json`, signiert.
    pub stand_json: Vec<u8>,
    /// Was die Prüfung bemängelt, ohne den Bau abzubrechen.
    pub warnungen: Vec<String>,
    /// Die Ursprünge aller eingebetteten Anbieter (für die Köpfe des Pakets, [`paket`]).
    pub rahmen: Vec<String>,
}

impl Ausgabe {
    /// Der Name des Ordners: `<nummer>-<sha8>`, die Prüfsumme aus `stand.json`.
    pub fn ordnername(&self, nummer: i32) -> String { format!("{nummer}-{}", &sha256(&self.stand_json)[..8]) }
}

/// Ein Pfad im Web-Ordner, den jedes Dateisystem gleich versteht.
pub fn pfad_sicher(p: &str) -> bool {
    !p.is_empty()
        && p.split('/').all(|t| !t.is_empty() && t != "." && t != ".." && t.len() <= 200 && !t.ends_with('.') && t.chars().all(|c| !c.is_control() && !"\\:*?\"<>|".contains(c)))
}

fn einfuegen(web: &mut BTreeMap<String, Datei>, pfad: String, d: Datei) -> Ergebnis<()> {
    if !pfad_sicher(&pfad) { return Err(Fehler::intern(format!("Ungültiger Pfad im Web-Ordner: {pfad}"))); }
    if web.contains_key(&pfad) {
        return Err(Fehler::konflikt(format!("Die Adresse /{} gäbe es zweimal. Meist heißt eine Seite wie ein Bereich, den die Website selbst braucht (etwa „seite“ neben einer Liste, die blättert). Benenne die Seite um und veröffentliche neu.", pfad.trim_end_matches("index.html"))));
    }
    web.insert(pfad, d);
    Ok(())
}

/// Erzeugt den Web-Ordner und `stand.json`. Rechnet nur; liest dazu Dateien der Themes und der
/// öffentlichen Ablage. Gleiche Eingabe, gleiche Bytes.
pub fn erzeugen(e: &Eingabe, schluessel: &SigningKey) -> Ergebnis<Ausgabe> {
    let sicht = ausgabe::oeffentlicher_stand(&e.stand);
    let stil = ausgabe::website_stil(&sicht);
    // Das Formular nimmt erst an, wenn der Briefkasten auf dem Webspace eine Probe bestand.
    let annahme = e.briefkasten.as_ref().filter(|b| b.bereit);
    let theme = theme::dateien(&e.themes, &e.schriften, &sicht.website.theme, &sicht.website.design, &stil, hat_geschuetzte(&e.stand), annahme.is_some())?;
    let statisch = Statisch { dateien: theme.adressen.clone(), https: true };
    let werte = Werte { favicon: e.favicon.is_some(), publisher_hinweis: e.publisher_hinweis, offen: e.offen, kontakt: annahme.is_some(), wartung: e.wartung.as_ref().map(|w| w.0.clone()) };
    let mut web = BTreeMap::new();
    let mut rahmen = BTreeSet::new();

    // Bilder, die die Hauptsprache öffentlich zeigt; nur sie gehen offen hinaus (E3, E12). In Wartung
    // zählt der ganze Stand: Seine Bilder bleiben auf dem Webspace liegen.
    let mit_bildern = e.wartung.as_ref().map(|(_, s)| ausgabe::oeffentlicher_stand(s));
    let mit_bildern = mit_bildern.as_ref().unwrap_or(&sicht);
    let oeffentlich = crate::website::stand::oeffentlich_gezeigt(mit_bildern);
    let offen_sha: BTreeSet<&str> = mit_bildern.medien.iter().filter(|(id, _)| oeffentlich.contains(id)).map(|(_, m)| m.sha256.as_str()).collect();
    // Jedes andere Bild, das ein geschützter Inhalt zeigt, geht nur verschlüsselt hinaus, auch
    // eines, das sonst nur eine Fassung in einer anderen Sprache zeigt. Nach der Prüfsumme jeder
    // Datei: Typ und Name.
    let geschuetzte_bilder: BTreeMap<&str, (&str, &str)> = e
        .stand
        .medien
        .values()
        .filter(|m| !offen_sha.contains(m.sha256.as_str()) && crate::medien::ist_bild(&m.typ))
        .map(|m| (m.sha256.as_str(), (m.typ.as_str(), m.name.as_str())))
        .collect();
    // Der Inhalt geschützter Beiträge und Seiten, gelesen vor dem Verschlüsseln (für die Prüfung).
    let mut geheim: BTreeMap<String, pruefung::Befund> = BTreeMap::new();
    let mut tresor = |g: ausgabe::Geheim| -> Ergebnis<ausgabe::Tresor> {
        let k = e.schluessel.get(&g.id).ok_or_else(|| {
            Fehler::konflikt(format!("„{}“ ist geschützt, aber sein Schlüssel fehlt auf diesem Rechner. Setze das Passwort neu und veröffentliche dann.", g.titel))
        })?;
        let mut befund = pruefung::seite(&g.html);
        // Jedes Bild nur geschützter Inhalte geht verschlüsselt hinaus, mit diesem Schlüssel.
        let mut bilder = serde_json::Map::new();
        for v in &befund.verweise {
            let Some(sha) = bild_kennung(v) else { continue };
            let Some((typ, name)) = geschuetzte_bilder.get(sha) else { continue };
            if bilder.contains_key(sha) { continue; }
            let bytes = std::fs::read(e.ablage.join(sha)).map_err(|_| Fehler::intern(format!("Das Bild „{name}“ fehlt in der öffentlichen Ablage. Veröffentliche neu.")))?;
            if sha256(&bytes) != sha { return Err(Fehler::intern(format!("Das Bild „{name}“ hat sich in der öffentlichen Ablage verändert. Veröffentliche neu."))); }
            let b = verschluesselung::bild(k, sha, &bytes);
            let pfad = format!("medien/{}.bin", sha256(&b.daten));
            bilder.insert(sha.to_string(), b.angabe(&format!("/{pfad}"), typ));
            if !web.contains_key(&pfad) { einfuegen(&mut web, pfad, Datei::aus_bytes(b.daten))?; }
        }
        // Ihre Adressen gibt es im Web-Ordner nicht; das Skript setzt die entschlüsselten ein.
        befund.verweise.retain(|v| bild_kennung(v).is_none_or(|sha| !bilder.contains_key(sha)));
        geheim.insert(ausgabe::datei_zu(g.adresse), befund);
        let klartext = Zeroizing::new(serde_json::to_vec(&json!({ "html": g.html, "bilder": bilder })).map_err(|f| Fehler::intern(f.to_string()))?);
        let v = verschluesselung::inhalt(k, g.adresse, &klartext);
        Ok(ausgabe::Tresor { salz: k.salz_b64(), runden: k.runden(), iv: v.iv_b64(), daten: v.daten_b64() })
    };
    let dokumente = ausgabe::dokumente(&e.stand, e.erstellt, &statisch, &werte, &mut tresor)?;
    for d in dokumente {
        rahmen.extend(d.rahmen.iter().copied());
        einfuegen(&mut web, d.pfad, Datei::aus_bytes(d.inhalt.into_bytes()))?;
    }
    for t in theme.dateien { einfuegen(&mut web, t.pfad, Datei::aus_bytes(t.bytes))?; }

    // Bilder: je Bild genau eine Datei, die des Betreibers ohne Metadaten. Was nur geschützte
    // Inhalte zeigen, geht nicht im Klartext hinaus, was nur Fassungen anderer Sprachen zeigen,
    // gar nicht (E3).
    for (_, m) in mit_bildern.medien.iter().filter(|(id, m)| oeffentlich.contains(id) && crate::medien::ist_bild(&m.typ)) {
        let sha = m.sha256.as_str();
        if sha.len() != 64 || !sha.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) {
            return Err(Fehler::intern(format!("Das Bild „{}“ hat eine ungültige Kennung.", m.name)));
        }
        let pfad = ausgabe::medien_datei(sha, m.breite, &m.typ);
        if web.contains_key(&pfad) { continue; } // dasselbe Bild zweimal in der Bibliothek
        let quelle = e.ablage.join(sha);
        let groesse = std::fs::metadata(&quelle).map_err(|_| Fehler::intern(format!("Das Bild „{}“ fehlt in der öffentlichen Ablage. Veröffentliche neu.", m.name)))?.len();
        einfuegen(&mut web, pfad, Datei { inhalt: Inhalt::Ablage(quelle), sha256: sha.to_string(), groesse })?;
    }
    if let Some(l) = &sicht.rahmen.logo {
        let daten = e.logos.get(&l.sha256).filter(|d| sha256(d) == l.sha256).ok_or_else(|| Fehler::intern("Ein Logo der Veröffentlichung fehlt in der Datenbank."))?;
        // Die Endung nennt dem Webspace den Medientyp: Sie muss zu dem passen, was die Datei ist.
        if !crate::medien::ist_bild(&l.typ) || crate::medien::typ_erkennen(daten, "") != l.typ {
            return Err(Fehler::intern("Ein Logo der Veröffentlichung hat nicht die Bildart, die der Stand nennt. Lade es neu hoch und veröffentliche neu."));
        }
        let pfad = ausgabe::medien_datei(&l.sha256, Some(l.breite), &l.typ);
        if !web.contains_key(&pfad) { einfuegen(&mut web, pfad, Datei::aus_bytes(daten.clone()))?; }
    }
    if let Some(f) = &e.favicon { einfuegen(&mut web, FAVICON.to_string(), Datei::aus_bytes(f.clone()))?; }
    if let Some(b) = &e.briefkasten {
        einfuegen(&mut web, crate::schaufenster::briefkasten::DATEI.into(), Datei::aus_bytes(b.php.clone().into_bytes()))?;
    }
    let rahmen: Vec<&str> = rahmen.into_iter().collect();
    let webspace = Webspace { briefkasten: e.briefkasten.is_some(), ..e.webspace.clone() };
    einfuegen(&mut web, ".htaccess".into(), Datei::aus_bytes(htaccess::text(&rahmen, &webspace, e.offen, e.wartung.as_ref().map(|_| crate::website::wartung::offene_adressen(&e.stand)).as_deref()).into_bytes()))?;

    let pfade: BTreeSet<String> = web.keys().cloned().collect();
    let bericht = pruefung::pruefen(&pfade, &|p| web.get(p).and_then(Datei::bytes).and_then(|b| std::str::from_utf8(b).ok()).map(str::to_string), true, &geheim);
    if !bericht.fehler.is_empty() {
        for f in &bericht.fehler { tracing::error!("Statische Website: {f}"); }
        return Err(Fehler::intern(format!("Die statische Website verletzt eine Regel ({} Fehler, der erste: {}).", bericht.fehler.len(), bericht.fehler[0])));
    }

    let liste = stand_json::Liste {
        format: stand_json::FORMAT,
        website: e.website,
        veroeffentlichung: e.nummer,
        erstellt: e.erstellt.rfc3339(),
        programm: env!("CARGO_PKG_VERSION").to_string(),
        schluessel: stand_json::oeffentlich_b64(&schluessel.verifying_key()),
        dateien: web.iter().map(|(p, d)| stand_json::Eintrag { pfad: p.clone(), groesse: d.groesse, sha256: d.sha256.clone() }).collect(),
    };
    let stand_json = stand_json::signieren(&liste, schluessel)?;
    let rahmen = rahmen.into_iter().map(str::to_string).collect();
    Ok(Ausgabe { web, stand_json, warnungen: bericht.warnungen, rahmen })
}

// ------------------------------------------------------------ Ablegen

fn zufall() -> String {
    use rand::RngCore;
    let mut b = [0u8; 8];
    rand::rngs::OsRng.fill_bytes(&mut b);
    hex::encode(b)
}

/// Kopiert eine Datei der Ablage und rechnet dabei ihre Prüfsumme nach.
fn kopieren(quelle: &Path, ziel: &Path, d: &Datei) -> Ergebnis<()> {
    let mut ein = std::fs::File::open(quelle)?;
    let mut aus = std::fs::File::create(ziel)?;
    let mut h = Sha256::new();
    let mut n = 0u64;
    let mut puffer = vec![0u8; 64 * 1024];
    loop {
        let k = ein.read(&mut puffer)?;
        if k == 0 { break; }
        h.update(&puffer[..k]);
        aus.write_all(&puffer[..k])?;
        n += k as u64;
    }
    aus.flush()?;
    if n != d.groesse || hex::encode(h.finalize()) != d.sha256 {
        return Err(Fehler::intern(format!("Eine Datei der öffentlichen Ablage hat sich verändert ({}). Veröffentliche neu.", quelle.display())));
    }
    Ok(())
}

fn ordner_schreiben(bau: &Path, a: &Ausgabe, publisher: &[(&str, &[u8])]) -> Ergebnis<()> {
    let web = bau.join("web");
    for (pfad, d) in &a.web {
        let ziel = pfad.split('/').fold(web.clone(), |p, t| p.join(t));
        if let Some(o) = ziel.parent() { std::fs::create_dir_all(o)?; }
        match &d.inhalt {
            Inhalt::Bytes(b) => std::fs::write(&ziel, b)?,
            Inhalt::Ablage(q) => kopieren(q, &ziel, d)?,
        }
    }
    let p = bau.join("publisher");
    std::fs::create_dir_all(&p)?;
    std::fs::write(p.join("stand.json"), &a.stand_json)?;
    for (name, b) in publisher { std::fs::write(p.join(name), b)?; }
    Ok(())
}

/// Ersetzt eine Zeigerdatei unteilbar.
pub(crate) fn zeiger_setzen(ordner: &Path, name: &str, wert: &str) -> Ergebnis<()> {
    let neu = ordner.join(format!("{BAU}{name}-{}", zufall()));
    std::fs::write(&neu, wert)?;
    std::fs::rename(&neu, ordner.join(name)).inspect_err(|_| { let _ = std::fs::remove_file(&neu); })?;
    Ok(())
}

/// Der Ordner, auf den ein Zeiger zeigt (nur ein Name wie `<nummer>-<sha8>`).
pub fn zeiger(ordner: &Path, name: &str) -> Option<String> {
    let w = std::fs::read_to_string(ordner.join(name)).ok()?;
    let w = w.trim();
    ist_standordner(w).then(|| w.to_string())
}

fn ist_standordner(n: &str) -> bool {
    n.split_once('-').is_some_and(|(nr, sha)| !nr.is_empty() && nr.len() <= 10 && nr.bytes().all(|c| c.is_ascii_digit()) && sha.len() == 8 && sha.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()))
}

/// Entfernt, was nicht mehr gebraucht wird: Ordner außer dem aktuellen und dem zuletzt
/// hochgeladenen, Reste abgebrochener Bauten. Andere Namen bleiben unberührt.
fn aufraeumen(ordner: &Path) {
    let behalten: BTreeSet<String> = [AKTUELL, HOCHGELADEN, IM_HOCHLADEN].iter().filter_map(|z| zeiger(ordner, z)).collect();
    let Ok(eintraege) = std::fs::read_dir(ordner) else { return };
    for e in eintraege.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        let pfad = e.path();
        let weg = if n.starts_with(BAU) || n.starts_with(ALT) { true } else { ist_standordner(&n) && !behalten.contains(&n) };
        if !weg { continue; }
        let r = if pfad.is_dir() { std::fs::remove_dir_all(&pfad) } else { std::fs::remove_file(&pfad) };
        if let Err(f) = r { tracing::warn!("Ausgabe: {} nicht entfernt: {f}", pfad.display()); }
    }
}

/// Legt `a` unter `ordner` (`<website>/ausgabe`) als `<nummer>-<sha8>` ab, setzt `aktuell` und
/// räumt auf. `publisher`: weitere Dateien neben `stand.json` (`.htpasswd`). Gibt den Namen des
/// Ordners zurück. Der Aufrufer hält die Sperre der Ablage.
pub fn schreiben(ordner: &Path, nummer: i32, a: &Ausgabe, publisher: &[(&str, &[u8])]) -> Ergebnis<String> {
    std::fs::create_dir_all(ordner)?;
    aufraeumen(ordner);
    let name = a.ordnername(nummer);
    let bau = ordner.join(format!("{BAU}{}", zufall()));
    if let Err(f) = ordner_schreiben(&bau, a, publisher) {
        let _ = std::fs::remove_dir_all(&bau);
        return Err(f);
    }
    let ziel = ordner.join(&name);
    if ziel.exists() {
        // Derselbe Stand noch einmal (etwa „Neu erzeugen“): der neue ersetzt den alten.
        let alt = ordner.join(format!("{ALT}{}", zufall()));
        if let Err(f) = std::fs::rename(&ziel, &alt) {
            let _ = std::fs::remove_dir_all(&bau);
            return Err(f.into());
        }
    }
    std::fs::rename(&bau, &ziel)?;
    zeiger_setzen(ordner, AKTUELL, &name)?;
    aufraeumen(ordner);
    Ok(name)
}

// ------------------------------------------------------------ In der Werkstatt

/// Der Standschlüssel der Website; beim ersten Bau entsteht er.
async fn standschluessel(z: &Status, website: Uuid) -> Ergebnis<SigningKey> {
    let bekannt = crate::db::einstellung(&z.db, EINSTELLUNG_SCHLUESSEL).await?.and_then(|w| w.get("oeffentlich").and_then(Value::as_str).map(str::to_string));
    let privat = z.konfig.schluesselbund.lesen(website, STANDSCHLUESSEL).await?;
    let schluessel = match privat {
        Some(p) => {
            let roh: [u8; 32] = p.as_slice().try_into().map_err(|_| Fehler::intern("Der Standschlüssel im Schlüsselbund ist beschädigt."))?;
            SigningKey::from_bytes(&roh)
        }
        None if bekannt.is_some() => {
            return Err(Fehler::konflikt("Der Standschlüssel fehlt im Schlüsselbund dieses Rechners. Ohne ihn lässt sich die Website nicht signieren. Stelle eine Sicherung wieder her, die ihn enthält."));
        }
        None => {
            use rand::RngCore;
            let mut roh = Zeroizing::new([0u8; 32]);
            rand::rngs::OsRng.fill_bytes(roh.as_mut());
            z.konfig.schluesselbund.setzen(website, STANDSCHLUESSEL, Zeroizing::new(roh.to_vec())).await?;
            SigningKey::from_bytes(&roh)
        }
    };
    let oeffentlich = stand_json::oeffentlich_b64(&schluessel.verifying_key());
    match bekannt {
        Some(b) if b == oeffentlich => {}
        Some(_) => return Err(Fehler::konflikt("Der Standschlüssel im Schlüsselbund passt nicht zu dem, den diese Website kennt. Die Website wird nicht signiert.")),
        None => crate::db::einstellung_setzen(&z.db, EINSTELLUNG_SCHLUESSEL, &json!({ "oeffentlich": oeffentlich })).await?,
    }
    Ok(schluessel)
}

/// Was außerhalb des Stands in den Bau eingeht, als eine Kennung: Ändert sie sich, ist die
/// Ausgabe veraltet. Dazu gehört der Plan der geplanten Beiträge (`website::geplant`): Der Bau
/// sieht den Stand, wie er zur Bauzeit erscheint, und wird ein Beitrag fällig, ändert sich die
/// Kennung.
async fn eingabe_laden(z: &Status, nummer: i32, erstellt: Zeitpunkt, stand: Arc<Stand>, website: Uuid, plan: &Plan) -> Ergebnis<(Eingabe, String)> {
    let projiziert = match geplant::anwenden(&stand, plan) {
        Cow::Borrowed(_) => None,
        Cow::Owned(s) => Some(s),
    };
    let stand = projiziert.map(Arc::new).unwrap_or(stand);
    // Der Briefkasten richtet sich nach dem ganzen Stand: Er bleibt in Wartung, damit kein Brief
    // verloren geht, der gerade unterwegs ist, und danach keine neue Probe nötig ist.
    let briefkasten = crate::schaufenster::briefkasten::fuer_bau(z, &stand).await?;
    let (stand, wartung) = match crate::website::wartung::laden(&z.db).await? {
        Some(text) => (Arc::new(crate::website::wartung::anwenden(&stand)), Some((text, stand))),
        None => (stand, None),
    };
    let (zugriff, zugriff_hash, zugriff_name, publisher_hinweis, favicon_stand): (String, Option<String>, String, bool, Option<String>) =
        sqlx::query_as("SELECT zugriff, zugriff_hash, zugriff_name, publisher_hinweis, favicon_stand FROM website WHERE id = 1").fetch_one(&z.db).await?;
    let offen = zugriff == "oeffentlich";
    let htpasswd = if offen { None } else { zugriff_hash.filter(|h| h.starts_with("$2y$")).map(|h| format!("{zugriff_name}:{h}\n")) };
    // Die Schlüssel geschützter Inhalte; ein neuer (neues Passwort) macht die Ausgabe veraltet.
    let mut schluessel = BTreeMap::new();
    for id in geschuetzte_inhalte(&stand) {
        if let Some(k) = verschluesselung::laden(z, website, id).await? { schluessel.insert(id, k); }
    }
    let abdruecke: Vec<String> = schluessel.iter().map(|(id, k)| format!("{id}={}", k.fingerabdruck())).collect();
    // Das Favicon des Stands (ab Format 6); ein älterer Stand nimmt das geprüfte von heute
    // (`seite > 0`, `website::favicon`), dann zählt dessen Stand zur Kennung.
    let (favicon, favicon_stand) = if stand.mit_einstellungen() {
        let daten = match &stand.favicon {
            None => None,
            Some(f) => {
                let d: Option<Vec<u8>> = sqlx::query_scalar("SELECT daten FROM website_logos WHERE sha256 = $1").bind(&f.sha256).fetch_optional(&z.db).await?;
                Some(d.filter(|d| sha256(d) == f.sha256).ok_or_else(|| Fehler::intern("Das Favicon der Veröffentlichung fehlt in der Datenbank."))?)
            }
        };
        (daten, None)
    } else {
        (sqlx::query_scalar("SELECT daten FROM website_favicon WHERE id = 1 AND seite > 0").fetch_optional(&z.db).await?, favicon_stand)
    };
    let gesucht: Vec<String> = stand.rahmen.logo.iter().map(|l| l.sha256.clone()).collect();
    let logos: BTreeMap<String, Vec<u8>> = if gesucht.is_empty() {
        BTreeMap::new()
    } else {
        sqlx::query_as::<_, (String, Vec<u8>)>("SELECT sha256, daten FROM website_logos WHERE sha256 IN (SELECT value FROM json_each($1))").bind(crate::db::liste(&gesucht)).fetch_all(&z.db).await?.into_iter().collect()
    };
    let webspace = crate::schaufenster::webspace::fuer_bau(z).await?;
    let mut text = format!(
        "{nummer}|{}|{}|{zugriff}|{publisher_hinweis}|{}|https|{}|{}|{}|{}",
        erstellt.rfc3339(),
        env!("CARGO_PKG_VERSION"),
        favicon_stand.unwrap_or_default(),
        webspace.htpasswd.as_deref().unwrap_or_default(),
        htpasswd.as_deref().unwrap_or_default(),
        abdruecke.join(","),
        briefkasten.as_ref().map(crate::schaufenster::briefkasten::Bau::abdruck).unwrap_or_default()
    );
    // Ohne geplante Beiträge bleibt die Kennung, wie sie war: Eine Ausgabe gilt nach dem Update
    // nicht deswegen als veraltet.
    let plan = plan.kennung();
    if !plan.is_empty() {
        text.push('|');
        text.push_str(&plan);
    }
    // Ebenso ohne Wartungsmodus.
    if let Some((satz, _)) = &wartung {
        text.push_str("|wartung:");
        text.push_str(satz);
    }
    let kennung = sha256(text.as_bytes());
    let e = Eingabe {
        stand,
        wartung,
        nummer,
        erstellt,
        website,
        themes: z.konfig.themes.clone(),
        schriften: z.konfig.oberflaeche.join("gemeinsam").join("schriften"),
        ablage: z.konfig.daten.join("oeffentlich"),
        logos,
        favicon,
        publisher_hinweis,
        offen,
        webspace,
        schluessel,
        htpasswd,
        briefkasten,
    };
    Ok((e, kennung))
}

/// Ausgang eines Baus.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Gebaut {
    pub nummer: i32,
    pub ordner: String,
    pub dateien: usize,
    pub warnungen: Vec<String>,
}

/// Baut die neueste Veröffentlichung unter der Sperre der öffentlichen Ablage und merkt sich den
/// Ausgang. `None`: Es gibt noch keine Veröffentlichung.
pub async fn bauen(z: &Status) -> Ergebnis<Option<Gebaut>> { bauen_zu(z, Zeitpunkt::jetzt()).await }

/// Wie [`bauen`], mit der Bauzeit als Angabe: Sie entscheidet, welche geplanten Beiträge
/// erscheinen (`website::geplant`). Das Programm baut immer zur Zeit des Rechners; Tests setzen
/// sie, um einen Beitrag nach seinem Zeitpunkt zu sehen.
pub async fn bauen_zu(z: &Status, bauzeit: Zeitpunkt) -> Ergebnis<Option<Gebaut>> {
    let _sperre = crate::website::ablage_sperren(z).await;
    let Some((nummer, erstellt, stand)) = crate::website::letzter_stand(z).await? else { return Ok(None) };
    let website = crate::werkstatt::website_id(&z.db).await?.ok_or_else(|| Fehler::konflikt("Diese Website hat noch keine feste Kennung; öffne sie in Publisher."))?;
    let plan = geplant::plan(z, &stand, erstellt, bauzeit).await;
    // Auch ein gescheiterter Bau vermerkt den Plan, für den er galt (`geplant::nachziehen_wenn_noetig`).
    let plan_kennung = plan.as_ref().ok().map(Plan::kennung);
    let ergebnis = async {
        let plan = plan?;
        let schluessel = standschluessel(z, website).await?;
        let (e, kennung) = eingabe_laden(z, nummer, erstellt, stand, website, &plan).await?;
        let ordner = z.konfig.daten.join(AUSGABE);
        let (name, a) = tokio::task::spawn_blocking(move || -> Ergebnis<(String, Ausgabe)> {
            let a = erzeugen(&e, &schluessel)?;
            let publisher: Vec<(&str, &[u8])> = e.htpasswd.iter().map(|h| (".htpasswd", h.as_bytes())).collect();
            let name = schreiben(&ordner, e.nummer, &a, &publisher)?;
            Ok((name, a))
        })
        .await
        .map_err(|f| Fehler::intern(format!("Bau abgebrochen: {f}")))??;
        Ok::<_, Fehler>((Gebaut { nummer, ordner: name, dateien: a.web.len(), warnungen: a.warnungen }, kennung, plan))
    }
    .await;
    let vermerk = match &ergebnis {
        Ok((g, kennung, _)) => json!({ "nummer": g.nummer, "ordner": g.ordner, "kennung": kennung, "warnungen": g.warnungen, "fehler": null, "plan": plan_kennung }),
        Err(f) => json!({ "nummer": nummer, "ordner": null, "kennung": null, "warnungen": [], "fehler": f.text, "plan": plan_kennung }),
    };
    crate::db::einstellung_setzen(&z.db, EINSTELLUNG_BAU, &vermerk).await?;
    // Dieser Bau sah alles, was bei ausgeschalteter Website-Funktion liegen blieb ([`nachziehen`]).
    sqlx::query("DELETE FROM einstellungen WHERE schluessel = $1").bind(EINSTELLUNG_OFFEN).execute(&z.db).await?;
    let (g, _, plan) = ergebnis?;
    if let Err(f) = geplant::erschienen_vermerken(z, &plan).await { tracing::warn!("Geplante Beiträge: {}", f.text); }
    Ok(Some(g))
}

/// Baut nach einer Veröffentlichung oder einer Änderung, die außerhalb des Stands in die Seiten
/// eingeht (Publisher-Hinweis, Zugriff). Ein Fehler steht im Vermerk (`statik.bau`), die
/// Änderung selbst gilt.
///
/// Bei ausgeschalteter Website-Funktion ruht der Bau: Ein Bau außerhalb einer Veröffentlichung
/// zeigte sonst einen geplanten Beitrag als erschienen (`geplant::erschienen_vermerken`), obwohl
/// nichts hinausgeht. Die Änderung selbst gilt; dass ein Bau aussteht, merkt sich die Website
/// ([`EINSTELLUNG_OFFEN`]), und die erste Hintergrundrunde nach dem Einschalten holt ihn samt
/// Hochladen nach (`schaufenster::nachholen`).
pub async fn nachziehen(z: &Status) {
    if !z.website_an() {
        if let Err(f) = crate::db::einstellung_setzen(&z.db, EINSTELLUNG_OFFEN, &json!(true)).await {
            tracing::warn!("Statische Website: ausstehenden Bau nicht vermerkt: {}", f.text);
        }
        return;
    }
    if let Err(f) = bauen(z).await { tracing::warn!("Statische Website nicht erzeugt: {}", f.text); }
}

/// Steht ein Bau aus, der bei ausgeschalteter Website-Funktion unterblieb ([`nachziehen`])?
pub async fn bau_offen(z: &Status) -> Ergebnis<bool> { Ok(crate::db::einstellung(&z.db, EINSTELLUNG_OFFEN).await?.is_some()) }

/// Wie es um die Ausgabe steht (für die Oberfläche als `ausgabe` in `website_veroeffentlichung`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lage {
    /// Der gültige Ordner, wenn es einen gibt.
    pub ordner: Option<String>,
    /// Die Ausgabe zeigt nicht die neueste Veröffentlichung mit den heutigen Einstellungen.
    pub veraltet: bool,
    /// Warum der letzte Bau scheiterte.
    pub fehler: Option<String>,
    pub warnungen: Vec<String>,
    /// Warum die Ausgabe nicht auf den Webspace darf, obwohl sie gebaut ist (etwa: Die ganze
    /// Website hat ein Passwort, aber `.htpasswd` hat noch keinen Ort; HTTPS ist für die Adresse
    /// nicht geprüft). `None`: Sie darf.
    pub nicht_hochladbar: Option<String>,
}

/// Der Stand der Ausgabe für die Oberfläche.
pub async fn lage(z: &Status) -> Ergebnis<Lage> {
    let vermerk = crate::db::einstellung(&z.db, EINSTELLUNG_BAU).await?.unwrap_or(Value::Null);
    let ordner = zeiger(&z.konfig.daten.join(AUSGABE), AKTUELL).filter(|o| z.konfig.daten.join(AUSGABE).join(o).is_dir());
    let fehler = vermerk.get("fehler").and_then(Value::as_str).map(str::to_string);
    let warnungen = vermerk.get("warnungen").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    let mut nicht_hochladbar = None;
    let aktuell = match crate::website::letzter_stand(z).await? {
        None => true,
        Some((nummer, erstellt, stand)) => match (crate::werkstatt::website_id(&z.db).await?, &ordner) {
            (Some(w), Some(o)) => {
                // Wird ein geplanter Beitrag fällig, ändert sich der Plan und mit ihm die Kennung.
                let plan = geplant::plan(z, &stand, erstellt, Zeitpunkt::jetzt()).await?;
                let (e, kennung) = eingabe_laden(z, nummer, erstellt, stand, w, &plan).await?;
                if !e.offen {
                    nicht_hochladbar = if e.htpasswd.is_none() {
                        Some("Die ganze Website hat ein Passwort, aber es ist nicht gesetzt (seit Fassung 1.0.0 gilt ein neues Verfahren). Setze es unter Website › Angaben neu.".to_string())
                    } else if e.webspace.htpasswd.is_none() {
                        Some("Die ganze Website hat ein Passwort. Übertragen lässt sie sich erst, wenn der Webspace eingerichtet ist; bis dahin sperrt .htaccess jeden Zugriff.".to_string())
                    } else {
                        None
                    };
                }
                vermerk.get("kennung").and_then(Value::as_str) == Some(kennung.as_str()) && vermerk.get("ordner").and_then(Value::as_str) == Some(o.as_str())
            }
            _ => false,
        },
    };
    // Ohne geprüftes HTTPS geht nichts auf den Webspace (SICHERHEIT 6.2).
    if nicht_hochladbar.is_none() && ordner.is_some() { nicht_hochladbar = crate::schaufenster::webspace::ohne_https(z).await?; }
    Ok(Lage { ordner, veraltet: !aktuell || fehler.is_some(), fehler, warnungen, nicht_hochladbar })
}

/// Vor dem Veröffentlichen (E12): Jeder geschützte Beitrag und jede geschützte Seite braucht einen
/// Schlüssel. Ein Schutz aus einer früheren Fassung (`neu_setzen`) oder ein fehlender Schlüssel
/// verhindert die Veröffentlichung, statt einen Inhalt offen hinauszugeben.
pub async fn schutz_pruefen(z: &Status, seiten: &[crate::website::stand::Seite], texte: &[crate::inhalte::VeroeffentlichterText]) -> Ergebnis<()> {
    let mut fehlt = Vec::new();
    let geschuetzt = seiten.iter().filter(|s| s.schutz.aktiv).map(|s| (s.id, s.titel.as_str(), s.schutz.mit_schluessel())).chain(
        texte.iter().filter_map(|t| t.schutz.as_ref().map(|s| (t.id, t.titel.as_str(), s.hash == crate::website::stand::SCHUTZ_SCHLUESSEL))),
    );
    let mut website = None;
    for (id, titel, gesetzt) in geschuetzt {
        let w = match website {
            Some(w) => w,
            None => *website.insert(crate::werkstatt::website_id(&z.db).await?.ok_or_else(|| Fehler::intern("Die Website hat noch keine Kennung."))?),
        };
        if !gesetzt || verschluesselung::laden(z, w, id).await?.is_none() { fehlt.push(format!("„{titel}“")); }
    }
    if fehlt.is_empty() { return Ok(()); }
    Err(Fehler::konflikt(format!(
        "{} geschützt, aber ohne gültiges Passwort: {}. Geschützte Inhalte gehen nur verschlüsselt hinaus; dazu braucht jeder ein Passwort, das in dieser Fassung auf diesem Rechner gesetzt wurde. Setze es neu und veröffentliche dann.",
        if fehlt.len() == 1 { "Ein Inhalt ist" } else { "Diese Inhalte sind" },
        fehlt.join(", ")
    ))
    .mit_details(json!({ "grund": "passwort_neu_setzen" })))
}

/// Entfernt jeden Schlüssel geschützter Inhalte (aus der Liste `verschluesselung::vermerkte`), den
/// nichts mehr braucht: Er bleibt, solange der Inhalt im Entwurf geschützt ist (auch ein Text oder
/// eine Seite im Papierkorb) oder geschützt in
/// der neuesten Veröffentlichung steht. Ein entfernter Schutz gibt seinen Schlüssel also erst mit
/// der Veröffentlichung frei, die den Inhalt ohne ihn zeigt. Fehler stehen nur im Protokoll.
pub async fn schluessel_aufraeumen(z: &Status) {
    let ergebnis = async {
        let ids = verschluesselung::vermerkte(z).await?;
        if ids.is_empty() { return Ok(()); }
        let Some(website) = crate::werkstatt::website_id(&z.db).await? else { return Ok(()) };
        let veroeffentlicht: BTreeSet<Uuid> = match crate::website::letzter_stand(z).await? {
            Some((_, _, s)) => geschuetzte_inhalte(&s).into_iter().collect(),
            None => BTreeSet::new(),
        };
        for id in ids {
            if veroeffentlicht.contains(&id) { continue; }
            let gebraucht: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1 AND website_schutz IS NOT NULL)",
            )
            .bind(id)
            .fetch_one(&z.db)
            .await?;
            if !gebraucht { verschluesselung::entfernen(z, website, id).await?; }
        }
        Ok::<_, Fehler>(())
    }
    .await;
    if let Err(f) = ergebnis { tracing::warn!("Schlüssel geschützter Inhalte nicht aufgeräumt: {}", f.text); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfade_und_ordnernamen() {
        for gut in ["index.html", "blog/seite/2/index.html", ".htaccess", "theme/schriften/a-b.woff2"] { assert!(pfad_sicher(gut), "{gut}"); }
        for schlecht in ["", "a//b", "../a", "a/./b", "a\\b", "c:x", "a/b.", "a\u{0}b"] { assert!(!pfad_sicher(schlecht), "{schlecht:?}"); }
        assert!(ist_standordner("12-0a1b2c3d"));
        for n in ["12-0A1B2C3D", "x-0a1b2c3d", "12-0a1b2c3", "-0a1b2c3d", ".bau-0a1b2c3d"] { assert!(!ist_standordner(n), "{n}"); }
    }

    fn ausgabe(text: &str) -> Ausgabe {
        let mut web = BTreeMap::new();
        web.insert("index.html".to_string(), Datei::aus_bytes(text.as_bytes().to_vec()));
        Ausgabe { web, stand_json: text.as_bytes().to_vec(), warnungen: Vec::new(), rahmen: Vec::new() }
    }

    #[test]
    fn ablegen_ersetzt_den_zeiger_und_raeumt_auf() {
        let d = tempfile::tempdir().unwrap();
        let o = d.path();
        std::fs::create_dir_all(o.join(".bau-reste/web")).unwrap();
        std::fs::create_dir_all(o.join("fremd")).unwrap();
        let eins = schreiben(o, 1, &ausgabe("eins"), &[]).unwrap();
        assert_eq!(zeiger(o, AKTUELL).as_deref(), Some(eins.as_str()));
        assert_eq!(std::fs::read_to_string(o.join(&eins).join("web/index.html")).unwrap(), "eins");
        assert_eq!(std::fs::read(o.join(&eins).join("publisher/stand.json")).unwrap(), b"eins");
        assert!(!o.join(".bau-reste").exists(), "Reste abgebrochener Bauten verschwinden");
        assert!(o.join("fremd").exists(), "Unbekanntes bleibt");

        // Der zuletzt hochgeladene bleibt, ältere verschwinden.
        zeiger_setzen(o, HOCHGELADEN, &eins).unwrap();
        let zwei = schreiben(o, 2, &ausgabe("zwei"), &[(".htpasswd", b"gast:x")]).unwrap();
        let drei = schreiben(o, 3, &ausgabe("drei"), &[]).unwrap();
        assert!(o.join(&eins).is_dir() && !o.join(&zwei).exists() && o.join(&drei).is_dir());
        assert_eq!(zeiger(o, AKTUELL).as_deref(), Some(drei.as_str()));
        // Derselbe Stand noch einmal: derselbe Name, neu geschrieben.
        assert_eq!(schreiben(o, 3, &ausgabe("drei"), &[]).unwrap(), drei);
        let namen: Vec<String> = std::fs::read_dir(o).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        assert!(namen.iter().all(|n| !n.starts_with('.')), "{namen:?}");
    }

    #[test]
    fn veraenderte_ablage_bricht_ab() {
        let d = tempfile::tempdir().unwrap();
        let q = d.path().join("bild");
        std::fs::write(&q, b"anders").unwrap();
        let mut a = ausgabe("x");
        a.web.insert("medien/a.png".into(), Datei { inhalt: Inhalt::Ablage(q), sha256: sha256(b"bild"), groesse: 6 });
        let o = d.path().join("ausgabe");
        assert!(schreiben(&o, 1, &a, &[]).is_err());
        assert!(zeiger(&o, AKTUELL).is_none());
        assert!(std::fs::read_dir(&o).unwrap().next().is_none(), "nichts Halbes bleibt liegen");
    }
}
