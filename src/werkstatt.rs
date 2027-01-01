//! Die Werkstatt: alle Websites dieses Rechners, eine davon geöffnet (docs/UMBAU.md › 12.1).
//!
//! Die Wurzel (unter Windows `%LOCALAPPDATA%\Publisher\`) enthält:
//!
//! - `werkstatt.json`: Format, Sprache der Oberfläche, Anrede (`du` oder `sie`), der freiwillige
//!   Name der Person, die Zustimmung zu den Rechtstexten (`zustimmung`: Stand und Zeit), der Ordner
//!   für die Daten, wenn er nicht die Wurzel ist (`datenordner`), zuletzt geöffnete Website,
//!   öffentlicher Empfänger des Wiederherstellungsschlüssels, Ordner für Sicherungen
//!   (`sicherungsordner`, für alle Websites), Quelle der Updates, „Im Hintergrund weiterlaufen“
//!   (`hintergrund`) und, sobald ein Passwort der Quelle im Schlüsselbund liegt, die feste Kennung
//!   der Werkstatt (`id`, eine UUID; Konto `<id>/updates-passwort`). Kein Geheimnis.
//! - `websites/<kennung>/`: je Website ein Ordner ([`Konfig`]). Die Kennung entsteht einmal aus dem
//!   Namen ([`kennung_aus`]) und ändert sich nie. Kein Pfad kommt aus einer Eingabe: Die
//!   Oberfläche nennt nur Kennungen, und jede wird mit [`Werkstatt::kennungen`] verglichen.
//! - `entfernt/<kennung>-<zeitpunkt>/`: entfernte Websites. Publisher löscht keine Website; der
//!   Ordner bleibt, bis der Betreiber ihn selbst löscht.
//! - `werkstatt.sperre`: leer; trägt die Dateisperre über Prozesse ([`SPERRE`]).
//! - `werkstatt.zeigen`: nur kurz und leer; ein zweiter Start klopft damit an ([`ZEIGEN`]).
//! - `updates.json` und `updates/`: die letzte Prüfung auf Updates und das geprüfte Paket
//!   ([`crate::updates`]).
//!
//! `websites/` und `entfernt/` liegen im Ordner für die Daten. Das ist die Wurzel, wenn die
//! Einrichtung keinen anderen gewählt hat. Einen anderen nimmt sie nur, solange es weder Website
//! noch Schlüssel gibt, und nur mit vollständigem Pfad, nicht in einem abgeglichenen Cloud-Ordner und
//! nicht auf einem Netzlaufwerk (unter Windows erkannt; docs/UMBAU.md › E20, docs/SICHERHEIT.md ›
//! 10). Sie setzt seine Rechte wie die der Wurzel und hält auch darin eine Sperre
//! `werkstatt.sperre`, damit keine zweite Werkstatt dieselben Daten öffnet. Fehlt er beim Start,
//! öffnet sie keine Website (`datenordnerErreichbar`).
//!
//! Jede Website ist im Betrieb, solange die Werkstatt läuft: Datenbank offen, Hintergrundaufgaben
//! an (docs/UMBAU.md › 12.4, Schritt 1). Die Oberfläche zeigt eine davon, die geöffnete. [`app`]
//! ist der Router vor ihrem: `/api/werkstatt` nimmt die Befehle der Werkstatt ([`BEFEHLE`]), alles
//! andere geht an die geöffnete Website ([`web::app`]). Ohne Website liefert die Werkstatt selbst
//! die Oberfläche; `/api/…` antwortet dann mit 409 `keine_website`.
//!
//! Eine Werkstatt gehört einem Prozess: Solange sie läuft, hält sie eine Dateisperre des Systems
//! auf `werkstatt.sperre`. Ein zweiter Start auf derselben Wurzel endet mit 409
//! `werkstatt_laeuft` und öffnet keine Website ([`laeuft_schon_app`] zeigt dann nur einen Satz).
//!
//! Die Einrichtung (docs/UMBAU.md › E24 bis E26) beginnt mit der Grundeinrichtung: Name, Anrede,
//! Ordner für die Daten und die Zustimmung zum Stand der Rechtstexte ([`STAND_RECHTSTEXTE`]). Ohne
//! diese Zustimmung richtet die Werkstatt nichts ein und stellt nichts wieder her (409
//! `zustimmung_fehlt`); ändert sich der Stand, fragt die Oberfläche beim nächsten Start erneut.
//! Die erste Website legt `werkstatt_einrichten` still an, mit dem Namen der Person.
//!
//! Ein Wiederherstellungsschlüssel gilt für die ganze Werkstatt: Jede Website verschlüsselt ihre
//! Sicherungen für denselben Empfänger. Ein neuer Schlüssel gilt sofort für alle Websites im
//! Betrieb; ältere Sicherungen bleiben mit dem alten lesbar.
//!
//! Auch die Updates gelten für die ganze Werkstatt ([`crate::updates`]): Die Werkstatt prüft kurz
//! nach dem Öffnen und dann täglich, solange sie läuft, wenn eine Quelle eingetragen ist. Zum
//! Installieren unter Windows braucht sie die Hülle ([`Huelle`]), die Publisher beendet.
//!
//! Sicherungen (docs/SICHERUNG.md): Den Ordner für alle Websites wählt der Betreiber im Dialog des
//! Systems, den die Hülle zeigt (`werkstatt_waehlen`), oder er gibt den Pfad ein. Eine Website
//! lässt sich auf eine ihrer Sicherungen zurücksetzen ([`Werkstatt::zuruecksetzen`]); aus einer
//! Sicherungsdatei entsteht eine neue Website ([`Werkstatt::wiederherstellen`]), ebenso aus einer
//! Notfallsicherung auf dem Webspace ([`vom_webspace`]). Der Wiederherstellungsschlüssel steht dabei
//! nur im Arbeitsspeicher (`Zeroizing`), nie in einer Datei, einem Protokoll oder einer Antwort.

mod vom_webspace;

use crate::befehle::{arg, arg_opt, lesen, schreiben, Befehl, Kontext, Vertrag};
use crate::betrieb::{self, sicherung};
use crate::fehler::{Ergebnis, Fehler};
use crate::herkunft::Herkunft;
use crate::konfig::{Konfig, DATENBANK, FASSUNG};
use crate::oberflaeche;
use crate::schluesselbund::Schluesselbund;
use crate::updates::{self, Updates};
use crate::web::{self, Status};
use crate::website;
use crate::zeit::Zeitpunkt;
use crate::zustand::Zustand;
use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use crate::konfig::Sicherungsordner;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::Duration;
use tokio::task::JoinHandle;
use tower::ServiceExt;
use zeroize::Zeroizing;

use crate::dokumente::oeffnen::Dokumente;
pub use crate::huelle::Huelle;

/// Die Einstellungen der Werkstatt in ihrer Wurzel.
pub const DATEI: &str = "werkstatt.json";
/// Ordner der Websites in der Wurzel.
pub const WEBSITES: &str = "websites";
/// Ordner der entfernten Websites in der Wurzel.
pub const ENTFERNT: &str = "entfernt";
/// Datei mit der Sperre über Prozesse in der Wurzel.
pub const SPERRE: &str = "werkstatt.sperre";
/// Ein zweiter Start des Programmfensters legt diese leere Datei in die Wurzel; das laufende holt
/// sein Fenster nach vorn und entfernt sie (`werkstatt/src/main.rs`). Kein Port, kein D-Bus.
pub const ZEIGEN: &str = "werkstatt.zeigen";
/// Einstellung einer Website mit ihrer festen Kennung (`{id}`, eine UUID): Sie bleibt, auch wenn
/// der Ordner einmal anders heißt (etwa nach einer Wiederherstellung), und benennt die Einträge
/// der Website im Schlüsselbund (`<id>/<name>`).
pub const EINSTELLUNG_WEBSITE: &str = "werkstatt.website";

/// Die feste Kennung der Website ([`EINSTELLUNG_WEBSITE`]); `None` für eine Website, die noch
/// keine Werkstatt geöffnet hat.
pub async fn website_id(db: &crate::db::Pool) -> Ergebnis<Option<uuid::Uuid>> {
    let wert = crate::db::einstellung(db, EINSTELLUNG_WEBSITE).await?;
    Ok(wert.as_ref().and_then(|w| w.get("id")).and_then(Value::as_str).and_then(|s| uuid::Uuid::parse_str(s).ok()))
}

const FORMAT: u32 = 1;
const KENNUNG_MAX: usize = 40;
/// Körper von `/api/werkstatt`: nur kurze Angaben.
const BEFEHL_GRENZE: usize = 64 * 1024;

const HINWEIS_SCHLUESSEL: &str = "Bewahre diesen Schlüssel sicher und getrennt von diesem Rechner auf (etwa im Passwortmanager oder ausgedruckt). Er gilt für alle Websites in Publisher. Ohne ihn lässt sich keine Sicherung lesen, auch nicht von Publisher selbst. Er wird nur dieses eine Mal angezeigt.";

/// Die Befehle der Werkstatt (`/api/werkstatt`). Sie gehören zu keiner Website und stehen deshalb
/// nicht in [`crate::befehle::vertraege`].
pub const BEFEHLE: &[Vertrag] = &[
    lesen("werkstatt_stand"),
    schreiben("werkstatt_einrichten"),
    schreiben("werkstatt_grundeinrichtung"),
    schreiben("werkstatt_profil_setzen"),
    schreiben("werkstatt_sprache_setzen"),
    schreiben("werkstatt_hintergrund_setzen"),
    schreiben("werkstatt_website_funktion_setzen"),
    schreiben("werkstatt_schluessel_erneuern"),
    lesen("werkstatt_schluessel_kopieren"),
    schreiben("werkstatt_website_anlegen"),
    schreiben("werkstatt_website_oeffnen"),
    schreiben("werkstatt_website_entfernen"),
    lesen("werkstatt_waehlen"),
    lesen("werkstatt_sicherung_speichern"),
    schreiben("werkstatt_bibliothek_hinzufuegen"),
    lesen("werkstatt_bibliothek_speichern"),
    lesen("werkstatt_text_speichern_als"),
    lesen("werkstatt_text_pdf"),
    lesen("werkstatt_drucken"),
    lesen("werkstatt_schliessen"),
    schreiben("werkstatt_dokument_oeffnen"),
    schreiben("werkstatt_dokument_von_aussen"),
    schreiben("werkstatt_dokument_in_bibliothek"),
    lesen("werkstatt_website_herunterladen"),
    lesen("werkstatt_website_ansehen"),
    schreiben("werkstatt_sicherungsordner_setzen"),
    schreiben("werkstatt_website_zuruecksetzen"),
    schreiben("werkstatt_website_wiederherstellen"),
    lesen("werkstatt_webspace_verbinden"),
    lesen("werkstatt_webspace_host_bestaetigen"),
    lesen("werkstatt_webspace_ssh_schluessel"),
    lesen("werkstatt_webspace_anmelden"),
    lesen("werkstatt_webspace_ordner"),
    lesen("werkstatt_webspace_ordner_setzen"),
    schreiben("werkstatt_webspace_wiederherstellen"),
    lesen("werkstatt_webspace_abbrechen"),
    lesen("updates_stand"),
    schreiben("updates_einstellungen_setzen"),
    schreiben("updates_von_selbst_setzen"),
    schreiben("updates_pruefen"),
    schreiben("updates_laden"),
    schreiben("updates_installieren"),
];

// ------------------------------------------------------------ Einstellungen

/// Inhalt von `werkstatt.json`. Felder, die eine neuere Fassung schreibt, bleiben erhalten.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
struct Einstellungen {
    format: u32,
    /// Sprache der Oberfläche ([`betrieb::SPRACHEN`]).
    sprache: String,
    /// Kennung der zuletzt geöffneten Website.
    zuletzt: Option<String>,
    /// Öffentlicher age-Empfänger (`age1…`); der private Schlüssel ist nur beim Betreiber.
    empfaenger: Option<String>,
    /// Seit wann dieser Empfänger gilt.
    schluessel_seit: Option<String>,
    /// Der Ordner für die Sicherungen aller Websites (absolut); ohne ihn sichert jede Website in
    /// ihren eigenen Ordner.
    #[serde(skip_serializing_if = "Option::is_none")]
    sicherungsordner: Option<String>,
    /// Feste Kennung der Werkstatt (UUID) für ihre eigenen Einträge im Schlüsselbund. Sie entsteht
    /// einmal, sobald die Werkstatt den ersten braucht, und ändert sich nie.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    /// Die Quelle der Updates ([`updates::Einstellung`]).
    #[serde(skip_serializing_if = "updates::Einstellung::leer")]
    updates: updates::Einstellung,
    /// Beim Schließen des Fensters im Hintergrund weiterlaufen (UMBAU 12.4, Schritt 6; E22). Wirkt
    /// nur, wenn die Hülle ein Symbol im Infobereich hat ([`Werkstatt::infobereich_setzen`]).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    hintergrund: bool,
    /// Die Frage nach dem Hintergrund ist beantwortet (docs/VEREINFACHUNG.md 4.7): Die Oberfläche
    /// stellt sie einmal, beim ersten geplanten Beitrag oder Kontaktformular; jede Wahl beantwortet sie.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    hintergrund_gefragt: bool,
    /// Die Website-Funktion ist ausgeschaltet: Publisher nur als Schreibwerkstatt
    /// ([`Werkstatt::website_funktion_setzen`]). Fehlt der Eintrag, ist sie an (Werkstätten von vor
    /// 1.0.0); eine neue Einrichtung beginnt ab 1.0.0 mit ausgeschalteter Website ([`Werkstatt::einrichten`]).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    website_aus: bool,
    /// Wie die Person heißt (freiwillig): für die Oberfläche und als Name der ersten Website.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// Anrede der Oberfläche: `du` oder `sie` ([`ANREDEN`]).
    anrede: String,
    /// Zustimmung zu den Nutzungsbedingungen (und Kenntnis der Datenschutzhinweise) in der
    /// Einrichtung: welche Fassung, wann. Ohne sie richtet sich die Werkstatt nicht ein.
    #[serde(skip_serializing_if = "Option::is_none")]
    zustimmung: Option<Zustimmung>,
    /// Der Ordner für die Daten (`websites/`, `entfernt/`), wenn er nicht die Wurzel ist; gewählt
    /// in der Einrichtung, solange es noch keine Website gibt ([`Werkstatt::datenordner_pruefen`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    datenordner: Option<String>,
    #[serde(flatten)]
    weitere: serde_json::Map<String, Value>,
}

/// Eine Zustimmung in `werkstatt.json`: Stand der Rechtstexte ([`STAND_RECHTSTEXTE`]) und Zeitpunkt.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Zustimmung {
    fassung: String,
    zeit: String,
}

/// Die Anreden der Oberfläche; die erste ist die Vorgabe.
pub const ANREDEN: &[&str] = &["du", "sie"];
/// Höchstlänge des Namens in Zeichen.
const NAME_MAX: usize = 80;
/// Stand der Rechtstexte, denen die Einrichtung zustimmen lässt: das spätere Datum aus
/// `oberflaeche/backend/app/nutzungsbedingungen_text.js` und `datenschutzhinweise_text.js`
/// (`stand`; ein Test hält beide gleich). Ein neuer Stand fragt beim nächsten Start erneut.
pub const STAND_RECHTSTEXTE: &str = "2027-01-02";

impl Default for Einstellungen {
    fn default() -> Self {
        Einstellungen {
            format: FORMAT,
            sprache: "de".into(),
            zuletzt: None,
            empfaenger: None,
            schluessel_seit: None,
            sicherungsordner: None,
            id: None,
            updates: updates::Einstellung::default(),
            hintergrund: false,
            hintergrund_gefragt: false,
            website_aus: false,
            name: None,
            anrede: ANREDEN[0].into(),
            zustimmung: None,
            datenordner: None,
            weitere: Default::default(),
        }
    }
}

impl Einstellungen {
    /// Liest `werkstatt.json`; fehlt sie, gilt die Vorgabe. Ist sie unlesbar, legt die Werkstatt
    /// sie beiseite (`werkstatt.json.<zeitpunkt>.defekt`) und beginnt mit der Vorgabe; den
    /// Empfänger übernimmt sie dann von der nächsten Website, die einen hat.
    fn lesen(wurzel: &Path) -> std::io::Result<Einstellungen> {
        let pfad = wurzel.join(DATEI);
        let roh = match std::fs::read(&pfad) {
            Ok(r) => r,
            Err(f) if f.kind() == std::io::ErrorKind::NotFound => return Ok(Einstellungen::default()),
            Err(f) => return Err(f),
        };
        let mut e = match serde_json::from_slice::<Einstellungen>(&roh) {
            Ok(e) => e,
            Err(f) => {
                let beiseite = wurzel.join(format!("{DATEI}.{}.defekt", zeitstempel()));
                tracing::error!("Werkstatt: {DATEI} ist nicht lesbar ({f}); beiseitegelegt als {}", beiseite.display());
                std::fs::rename(&pfad, &beiseite)?;
                Einstellungen::default()
            }
        };
        if !betrieb::SPRACHEN.contains(&e.sprache.as_str()) {
            e.sprache = "de".into();
        }
        if e.zuletzt.as_deref().is_some_and(|k| !kennung_gueltig(k)) {
            e.zuletzt = None;
        }
        if e.empfaenger.as_deref().is_some_and(|x| !sicherung::empfaenger_gueltig(x)) {
            tracing::error!("Werkstatt: Der Empfänger in {DATEI} ist ungültig und wird nicht verwendet.");
            e.empfaenger = None;
            e.schluessel_seit = None;
        }
        if e.sicherungsordner.as_deref().is_some_and(|o| !Path::new(o).is_absolute()) {
            tracing::error!("Werkstatt: Der Ordner für Sicherungen in {DATEI} ist kein absoluter Pfad und wird nicht verwendet.");
            e.sicherungsordner = None;
        }
        if e.id.as_deref().is_some_and(|i| uuid::Uuid::parse_str(i).is_err()) {
            tracing::error!("Werkstatt: Die Kennung in {DATEI} ist ungültig und wird nicht verwendet.");
            e.id = None;
        }
        if !ANREDEN.contains(&e.anrede.as_str()) {
            e.anrede = ANREDEN[0].into();
        }
        e.name = e.name.take().and_then(|n| name_pruefen(&n).ok().flatten());
        if e.zustimmung.as_ref().is_some_and(|z| z.fassung.trim().is_empty() || z.zeit.trim().is_empty()) {
            e.zustimmung = None;
        }
        if e.datenordner.as_deref().is_some_and(|o| !Path::new(o).is_absolute()) {
            tracing::error!("Werkstatt: Der Ordner für die Daten in {DATEI} ist kein absoluter Pfad und wird nicht verwendet.");
            e.datenordner = None;
        }
        e.updates = std::mem::take(&mut e.updates).bereinigt();
        Ok(e)
    }

    /// Hat die Person den geltenden Rechtstexten zugestimmt?
    fn zugestimmt(&self) -> bool { self.zustimmung.as_ref().is_some_and(|z| z.fassung == STAND_RECHTSTEXTE) }

    /// Die feste Kennung der Werkstatt, wenn sie schon eine hat.
    fn id(&self) -> Option<uuid::Uuid> { self.id.as_deref().and_then(|i| uuid::Uuid::parse_str(i).ok()) }

    fn speichern(&self, wurzel: &Path) -> Ergebnis<()> {
        let mut text = serde_json::to_vec_pretty(self).map_err(|_| Fehler::intern("Die Einstellungen von Publisher ließen sich nicht schreiben."))?;
        text.push(b'\n');
        sicherung::atomar_schreiben(wurzel, DATEI, &text)?;
        Ok(())
    }
}

/// Zeitpunkt für Dateinamen (UTC, ohne Doppelpunkte).
fn zeitstempel() -> String { Zeitpunkt::jetzt().formatieren("%Y%m%d-%H%M%S") }

// ------------------------------------------------------------ Kennungen

/// Eine gültige Kennung: 1 bis 40 Zeichen aus a–z, 0–9 und `-`, nicht am Anfang oder Ende, und
/// kein Name, den Windows für Geräte vorbehält. Damit ist sie als Ordnername auf jedem System
/// sicher und kann nie aus dem Ordner `websites/` hinausführen.
pub fn kennung_gueltig(k: &str) -> bool {
    !k.is_empty()
        && k.len() <= KENNUNG_MAX
        && k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !k.starts_with('-')
        && !k.ends_with('-')
        && !reserviert(k)
}

/// Namen, die Windows für Geräte vorbehält.
fn reserviert(k: &str) -> bool {
    let nummeriert = k.len() == 4 && (k.starts_with("com") || k.starts_with("lpt")) && k.as_bytes()[3].is_ascii_digit();
    matches!(k, "con" | "prn" | "aux" | "nul") || nummeriert
}

/// Die Kennung einer neuen Website aus ihrem Namen: klein, Umlaute umschrieben, höchstens 34
/// Zeichen und, wenn `belegt`, mit `-2`, `-3` … am Ende. Immer [`kennung_gueltig`].
pub fn kennung_aus(name: &str, belegt: impl Fn(&str) -> bool) -> String {
    let mut basis: String = website::stand::slug_aus(name).chars().take(KENNUNG_MAX - 6).collect();
    while basis.ends_with('-') {
        basis.pop();
    }
    if basis.is_empty() {
        basis = "website".into();
    }
    if reserviert(&basis) {
        basis.push_str("-website");
    }
    if !belegt(&basis) {
        return basis;
    }
    (2..100_000)
        .map(|n| format!("{basis}-{n}"))
        .find(|k| !belegt(k))
        .unwrap_or_else(|| format!("website-{}", &uuid::Uuid::new_v4().simple().to_string()[..12]))
}

// ------------------------------------------------------------ Werkstatt

/// Angaben für eine neue Website.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeueWebsite {
    pub name: String,
    #[serde(default)]
    pub adresse: Option<String>,
    /// Sprache der Website; ohne Angabe die der Oberfläche.
    #[serde(default)]
    pub sprache: Option<String>,
    /// Ohne Angabe das Standard-Theme.
    #[serde(default)]
    pub theme: Option<String>,
    /// `false`: ohne Seiten beginnen; die Oberfläche fragt danach (ab 1.3.0). Ohne Angabe bekommt die
    /// Website ihre ersten Seiten sofort.
    #[serde(default)]
    pub seiten: Option<bool>,
}

/// Schritt 1 der Einrichtung (`werkstatt_grundeinrichtung`; dieselben Angaben nimmt
/// `werkstatt_einrichten`): wie die Person heißt und angesprochen werden will, wo die Daten liegen,
/// und ihre Zustimmung zu den Rechtstexten. Fehlt ein Feld, bleibt sein bisheriger Wert.
#[derive(Debug, Default, Deserialize)]
pub struct Grundeinrichtung {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub anrede: Option<String>,
    #[serde(default)]
    pub datenordner: Option<String>,
    #[serde(default)]
    pub zustimmung: bool,
}

pub struct Werkstatt {
    wurzel: PathBuf,
    /// Der Ordner mit `websites/` und `entfernt/`: die Wurzel oder der in der Einrichtung gewählte
    /// (`datenordner`). Er wechselt nur in der Einrichtung, solange es keine Website gibt.
    daten: RwLock<PathBuf>,
    oberflaeche: PathBuf,
    themes: PathBuf,
    /// Gilt für alle Websites; jede bekommt ihn mit ihrer [`Konfig`].
    schluesselbund: Schluesselbund,
    /// Herkünfte von Werkstatt und Vorschau; jede Website bekommt sie mit ihrer [`Konfig`].
    herkunft: Herkunft,
    /// Router ohne geöffnete Website: Oberfläche, `/gesund`, sonst 409 oder 404.
    leer: Router,
    /// Router der Vorschau ohne geöffnete Website: nur ein Hinweis.
    leer_vorschau: Router,
    /// Die geöffnete (angezeigte) Website; eine aus [`Werkstatt::betrieb`].
    offen: RwLock<Option<Arc<Offen>>>,
    /// Alle Websites im Betrieb, nach Kennung.
    betrieb: RwLock<BTreeMap<String, Arc<Offen>>>,
    /// Warum sich eine Website nicht öffnen ließ (für die Liste).
    ladefehler: RwLock<BTreeMap<String, String>>,
    /// Die Sperre über Prozesse ([`SPERRE`]); `None`, sobald die Werkstatt geschlossen ist.
    sperre: Mutex<Option<std::fs::File>>,
    /// Die Sperre im gewählten Ordner für die Daten ([`SPERRE`] dort): Zwei Publisher arbeiten nie
    /// zugleich in einem Ordner. `None` für die Wurzel und solange der Ordner nicht erreichbar ist.
    daten_sperre: Mutex<Option<std::fs::File>>,
    /// Die Einstellungen, zugleich die Sperre: Öffnen, Anlegen, Entfernen und Ändern laufen
    /// nacheinander, nie zwei zugleich.
    einstellungen: tokio::sync::Mutex<Einstellungen>,
    /// Updates der Werkstatt ([`crate::updates`]).
    updates: Updates,
    /// Die Prüfung auf Updates im Hintergrund ([`Werkstatt::updates_planen`]).
    planung: Mutex<Option<JoinHandle<()>>>,
    /// Das Programmfenster, wenn es eines gibt ([`Werkstatt::huelle_setzen`]).
    huelle: RwLock<Option<Arc<dyn Huelle>>>,
    /// Der Ordner für Sicherungen; jede Website bekommt ihn mit ihrer [`Konfig`].
    sicherungsordner: Sicherungsordner,
    /// Die Einstellung `hintergrund`, ohne Warten lesbar für die Hülle ([`Werkstatt::im_hintergrund`]).
    hintergrund: AtomicBool,
    /// Hat die Hülle ein Symbol im Infobereich? ([`Werkstatt::infobereich_setzen`])
    infobereich: AtomicBool,
    /// Das Wiederherstellen vom Webspace: ein Vorgang zur Zeit, nur im Arbeitsspeicher
    /// ([`vom_webspace`]).
    vom_webspace: vom_webspace::Vorgaenge,
    /// Dokumente, die das System zum Öffnen übergeben hat, und die zuletzt geöffneten.
    dokumente: Dokumente,
}

/// Der Zugang, mit dem eine Website vom Webspace geholt wurde ([`vom_webspace`]): Er ersetzt in der
/// neuen Website den gesicherten.
struct Uebernahme {
    ziel: crate::schaufenster::verbindung::Ziel,
    benutzer: String,
    /// Der bestätigte Host-Schlüssel (OpenSSH-Form).
    host_schluessel: String,
    anmeldung: crate::schaufenster::verbindung::Anmeldung,
    web: String,
    publisher: String,
    lage: &'static str,
}

/// Eine Website im Betrieb.
struct Offen {
    kennung: String,
    z: Status,
    router: Router,
    /// Der Router der Vorschau (eigene Herkunft, nur lesend).
    vorschau: Router,
    /// Papierkorb, Aufbewahrung, geplante Sicherungen (`betrieb::hintergrund`).
    hintergrund: Mutex<Option<JoinHandle<()>>>,
}

impl Werkstatt {
    /// Öffnet die Werkstatt in `wurzel`: nimmt die Sperre ([`SPERRE`]; 409 `werkstatt_laeuft`,
    /// wenn ein anderer Prozess sie hält), nimmt jede Website in Betrieb und zeigt die zuletzt
    /// geöffnete (sonst die erste, die sich öffnen ließ). Lässt sich keine öffnen, startet die
    /// Werkstatt ohne Website; die Oberfläche zeigt dann die Liste.
    pub async fn oeffnen(wurzel: impl Into<PathBuf>, oberflaeche: impl Into<PathBuf>, themes: impl Into<PathBuf>, schluesselbund: Schluesselbund) -> Ergebnis<Arc<Werkstatt>> {
        Werkstatt::oeffnen_mit(wurzel, oberflaeche, themes, schluesselbund, Herkunft::fenster()).await
    }

    /// Wie [`Werkstatt::oeffnen`] mit eigenen Herkünften (Prüfserver).
    pub async fn oeffnen_mit(wurzel: impl Into<PathBuf>, oberflaeche: impl Into<PathBuf>, themes: impl Into<PathBuf>, schluesselbund: Schluesselbund, herkunft: Herkunft) -> Ergebnis<Arc<Werkstatt>> {
        let wurzel = wurzel.into();
        let oberflaeche = oberflaeche.into();
        crate::rechte::ordner(&wurzel)?;
        let sperre = sperre_nehmen(&wurzel)?;
        let e = Einstellungen::lesen(&wurzel)?;
        // Ein gewählter Ordner für die Daten entsteht nie beim Start: Fehlt er (ein Laufwerk ist
        // nicht angeschlossen), bleibt die Werkstatt ohne Websites und sagt es (`datenordnerErreichbar`),
        // statt an seiner Stelle einen leeren anzulegen.
        let daten = e.datenordner.as_ref().map(PathBuf::from).unwrap_or_else(|| wurzel.clone());
        let mut daten_sperre = None;
        if daten == wurzel || ordner_da(&daten) {
            if daten != wurzel {
                daten_sperre = Some(sperre_nehmen(&daten)?);
            }
            crate::rechte::ordner(&daten.join(WEBSITES))?;
            reste_aufraeumen(&daten.join(WEBSITES));
        } else {
            tracing::error!("Werkstatt: Der Ordner für die Daten ({}) ist nicht erreichbar.", daten.display());
        }
        let updates = Updates::neu(&wurzel, schluesselbund.clone());
        let sicherungsordner = Sicherungsordner::default();
        sicherungsordner.setzen(e.sicherungsordner.as_ref().map(PathBuf::from));
        let hintergrund = AtomicBool::new(e.hintergrund);
        let w = Arc::new(Werkstatt {
            leer: leer(oberflaeche.clone()),
            leer_vorschau: website::vorschau::ohne_website(&herkunft),
            herkunft,
            wurzel,
            daten: RwLock::new(daten),
            oberflaeche,
            themes: themes.into(),
            schluesselbund,
            offen: RwLock::new(None),
            betrieb: RwLock::new(BTreeMap::new()),
            ladefehler: RwLock::new(BTreeMap::new()),
            sperre: Mutex::new(Some(sperre)),
            daten_sperre: Mutex::new(daten_sperre),
            einstellungen: tokio::sync::Mutex::new(e),
            updates,
            planung: Mutex::new(None),
            huelle: RwLock::new(None),
            sicherungsordner,
            hintergrund,
            infobereich: AtomicBool::new(false),
            vom_webspace: vom_webspace::Vorgaenge::default(),
            dokumente: Dokumente::default(),
        });
        w.updates_planen();
        let mut e = w.einstellungen.lock().await;
        let kennungen = w.kennungen()?;
        for k in &kennungen {
            if let Err(f) = w.laden(&mut e, k).await {
                tracing::error!("Werkstatt: Die Website {k} lässt sich nicht öffnen: {}", f.text);
            }
        }
        let erste = e.zuletzt.clone().filter(|k| w.im_betrieb(k).is_some()).or_else(|| kennungen.iter().find(|k| w.im_betrieb(k).is_some()).cloned());
        if let Some(o) = erste.and_then(|k| w.im_betrieb(&k)) {
            w.anzeigen(&mut e, o);
        }
        drop(e);
        Ok(w)
    }

    /// Wie [`Werkstatt::oeffnen`], Oberfläche und Themes aus dem Repository (Tests, Prüfserver,
    /// Entwicklungsbau der Werkstatt).
    pub async fn aus_repository(wurzel: &Path, schluesselbund: Schluesselbund) -> Ergebnis<Arc<Werkstatt>> {
        Werkstatt::aus_repository_mit(wurzel, schluesselbund, Herkunft::fenster()).await
    }

    /// Wie [`Werkstatt::aus_repository`] mit eigenen Herkünften (Prüfserver).
    pub async fn aus_repository_mit(wurzel: &Path, schluesselbund: Schluesselbund, herkunft: Herkunft) -> Ergebnis<Arc<Werkstatt>> {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        Werkstatt::oeffnen_mit(wurzel, repo.join("oberflaeche"), repo.join("themes"), schluesselbund, herkunft).await
    }

    /// Die Herkünfte von Werkstatt und Vorschau.
    pub fn herkunft(&self) -> &Herkunft { &self.herkunft }

    pub fn wurzel(&self) -> &Path { &self.wurzel }

    /// Der Ordner für die Daten ([`Werkstatt::daten`]).
    fn daten(&self) -> PathBuf { self.daten.read().unwrap_or_else(PoisonError::into_inner).clone() }

    fn websites(&self) -> PathBuf { self.daten().join(WEBSITES) }

    /// Ist der Ordner für die Daten da? Die Wurzel ist es immer; ein gewählter Ordner nur, wenn die
    /// Werkstatt seine Sperre hält und es ihn als Ordner gibt (keine Verknüpfung): nicht, solange
    /// sein Laufwerk fehlt, und nicht, wenn es erst nach dem Start wieder da ist (dann ist er bis
    /// zum nächsten Start nicht in Gebrauch).
    fn daten_erreichbar(&self) -> bool {
        let d = self.daten();
        d == self.wurzel || (self.daten_sperre.lock().unwrap_or_else(PoisonError::into_inner).is_some() && ordner_da(&d))
    }

    /// 409 `datenordner_fehlt`, wenn der Ordner für die Daten nicht erreichbar ist: Dann entsteht
    /// keine Website, sonst läge sie an einem Ort, den die Werkstatt beim nächsten Start nicht sucht.
    fn daten_noetig(&self) -> Ergebnis<()> {
        if self.daten_erreichbar() {
            return Ok(());
        }
        Err(Fehler::neu(StatusCode::CONFLICT, "datenordner_fehlt", format!("Der Ordner für deine Daten ist nicht erreichbar ({}). Schließe das Laufwerk an und starte Publisher neu.", self.daten().display())))
    }

    fn konfig(&self, kennung: &str) -> Konfig {
        Konfig::neu(self.websites().join(kennung), &self.oberflaeche, &self.themes, self.schluesselbund.clone())
            .mit_herkunft(self.herkunft.clone())
            .mit_sicherungsordner(self.sicherungsordner.clone())
    }

    /// Die Websites: Ordner (keine Verknüpfungen) unter `websites/` mit gültiger Kennung und einer
    /// Datenbank, sortiert. Ist der Ordner für die Daten nicht erreichbar, keine.
    pub fn kennungen(&self) -> Ergebnis<Vec<String>> {
        let mut v = Vec::new();
        if !self.daten_erreichbar() {
            return Ok(v);
        }
        for eintrag in std::fs::read_dir(self.websites())? {
            let eintrag = eintrag?;
            let Ok(art) = eintrag.file_type() else { continue };
            let Some(name) = eintrag.file_name().to_str().map(String::from) else { continue };
            let mit_datenbank = std::fs::symlink_metadata(eintrag.path().join(DATENBANK)).is_ok_and(|m| m.is_file());
            if art.is_dir() && kennung_gueltig(&name) && mit_datenbank {
                v.push(name);
            }
        }
        v.sort();
        Ok(v)
    }

    fn offen(&self) -> Option<Arc<Offen>> { self.offen.read().unwrap_or_else(PoisonError::into_inner).clone() }

    /// Die Website `kennung`, wenn sie im Betrieb ist.
    fn im_betrieb(&self, kennung: &str) -> Option<Arc<Offen>> { self.betrieb.read().unwrap_or_else(PoisonError::into_inner).get(kennung).cloned() }

    /// Alle Websites im Betrieb.
    fn alle(&self) -> Vec<Arc<Offen>> { self.betrieb.read().unwrap_or_else(PoisonError::into_inner).values().cloned().collect() }

    /// Der Zustand der geöffneten Website.
    pub fn website(&self) -> Option<Status> { self.offen().map(|o| o.z.clone()) }

    /// Die Kennung der geöffneten Website.
    pub fn geoeffnet(&self) -> Option<String> { self.offen().map(|o| o.kennung.clone()) }

    /// Die Zustände aller Websites im Betrieb, nach Kennung.
    pub fn websites_im_betrieb(&self) -> Vec<(String, Status)> { self.alle().into_iter().map(|o| (o.kennung.clone(), o.z.clone())).collect() }

    /// Schließt alle Websites und gibt die Sperre frei (beim Beenden des Programms). Danach lässt
    /// sich dieselbe Wurzel wieder öffnen.
    pub async fn schliessen(&self) {
        self.planung_beenden();
        let _e = self.einstellungen.lock().await;
        self.offen.write().unwrap_or_else(PoisonError::into_inner).take();
        let alle = std::mem::take(&mut *self.betrieb.write().unwrap_or_else(PoisonError::into_inner));
        for o in alle.into_values() {
            schliessen(&o).await;
        }
        let sperren = [&self.daten_sperre, &self.sperre];
        for f in sperren.into_iter().filter_map(|s| s.lock().unwrap_or_else(PoisonError::into_inner).take()) {
            if let Err(fehler) = f.unlock() {
                tracing::warn!("Werkstatt: Sperre nicht freigegeben: {fehler}");
            }
        }
    }

    /// Zeigt `kennung`. Ist sie nicht im Betrieb (beim Start gescheitert oder inzwischen
    /// dazugekommen), öffnet die Werkstatt sie jetzt; scheitert das, bleibt die bisherige
    /// geöffnet.
    async fn oeffnen_intern(&self, e: &mut Einstellungen, kennung: &str) -> Ergebnis<()> {
        if self.geoeffnet().as_deref() == Some(kennung) {
            return Ok(());
        }
        if !self.kennungen()?.iter().any(|k| k == kennung) {
            return Err(Fehler::nicht_gefunden("Diese Website gibt es nicht (mehr)."));
        }
        let o = match self.im_betrieb(kennung) {
            Some(o) => o,
            None => self.laden(e, kennung).await?,
        };
        self.anzeigen(e, o);
        Ok(())
    }

    /// Nimmt `kennung` in Betrieb: Datenbank öffnen, an die Werkstatt angleichen,
    /// Hintergrundaufgaben starten. Scheitert das, steht der Grund in der Liste.
    async fn laden(&self, e: &mut Einstellungen, kennung: &str) -> Ergebnis<Arc<Offen>> {
        let r = async {
            let z = Zustand::oeffnen(self.konfig(kennung)).await?;
            if let Err(f) = self.angleichen(&z, e).await {
                z.db.close().await;
                return Err(f);
            }
            Ok(z)
        }
        .await;
        match r {
            Ok(z) => Ok(self.in_betrieb(kennung, z)),
            Err(f) => {
                self.ladefehler.write().unwrap_or_else(PoisonError::into_inner).insert(kennung.into(), f.text.clone());
                Err(f)
            }
        }
    }

    /// Nimmt `z` in den Betrieb auf: Router und Hintergrundaufgaben.
    fn in_betrieb(&self, kennung: &str, z: Status) -> Arc<Offen> {
        let hintergrund = tokio::spawn(betrieb::hintergrund(z.clone()));
        let o = Arc::new(Offen { kennung: kennung.into(), router: web::app(z.clone()), vorschau: website::vorschau_app(z.clone()), z, hintergrund: Mutex::new(Some(hintergrund)) });
        self.ladefehler.write().unwrap_or_else(PoisonError::into_inner).remove(kennung);
        self.betrieb.write().unwrap_or_else(PoisonError::into_inner).insert(kennung.into(), o.clone());
        tracing::info!("Werkstatt: Website {kennung} geöffnet");
        o
    }

    /// Nimmt eine geschlossene Website aus dem Betrieb (und aus der Anzeige), etwa wenn sie sich
    /// nach dem Zurücksetzen nicht wieder öffnen ließ.
    fn ausser_betrieb(&self, kennung: &str) {
        self.betrieb.write().unwrap_or_else(PoisonError::into_inner).remove(kennung);
        let mut offen = self.offen.write().unwrap_or_else(PoisonError::into_inner);
        if offen.as_ref().is_some_and(|o| o.kennung == kennung) {
            *offen = None;
        }
    }

    /// Zeigt `o` und merkt sie als zuletzt geöffnete. Die bisherige bleibt im Betrieb.
    fn anzeigen(&self, e: &mut Einstellungen, o: Arc<Offen>) {
        let kennung = o.kennung.clone();
        *self.offen.write().unwrap_or_else(PoisonError::into_inner) = Some(o);
        if e.zuletzt.as_deref() != Some(kennung.as_str()) {
            e.zuletzt = Some(kennung);
            if let Err(f) = e.speichern(&self.wurzel) {
                tracing::warn!("Werkstatt: zuletzt geöffnete Website nicht gespeichert: {}", f.text);
            }
        }
    }

    /// Bringt eine Website auf den Stand der Werkstatt: feste Kennung für den Schlüsselbund und
    /// Empfänger der Sicherung. Hat die Werkstatt noch keinen Empfänger, die Website aber schon
    /// (eine Website von vor der Werkstatt, oder `werkstatt.json` ging verloren), übernimmt die
    /// Werkstatt den der Website: Der Wiederherstellungsschlüssel des Betreibers gilt weiter.
    async fn angleichen(&self, z: &Status, e: &mut Einstellungen) -> Ergebnis<()> {
        z.website_setzen(!e.website_aus);
        if crate::db::einstellung(&z.db, EINSTELLUNG_WEBSITE).await?.is_none() {
            crate::db::einstellung_setzen(&z.db, EINSTELLUNG_WEBSITE, &json!({ "id": uuid::Uuid::new_v4() })).await?;
        }
        match e.empfaenger.clone() {
            Some(empf) => {
                if betrieb::empfaenger_setzen(z, &empf).await? {
                    crate::protokoll::eintragen(&z.db, "werkstatt", "schluessel_uebernommen", None, None, None).await?;
                }
            }
            None => {
                if let Some(empf) = betrieb::sicherung_empfaenger(z).await? {
                    let mut neu = e.clone();
                    neu.empfaenger = Some(empf);
                    neu.schluessel_seit = Some(sicherung::jetzt());
                    neu.speichern(&self.wurzel)?;
                    *e = neu;
                    tracing::info!("Werkstatt: Empfänger der Sicherung von der Website übernommen");
                }
            }
        }
        Ok(())
    }

    /// Legt eine Website an (Grunddaten, erste Seiten, Theme, Empfänger) und liefert sie geöffnet,
    /// aber noch nicht eingesetzt. Scheitert ein Schritt, ist der Ordner wieder fort.
    async fn anlegen_intern(&self, e: &Einstellungen, neu: &NeueWebsite) -> Ergebnis<(String, Status)> {
        let Some(empf) = e.empfaenger.clone() else {
            return Err(Fehler::neu(StatusCode::CONFLICT, "nicht_eingerichtet", "Richte zuerst Publisher ein; dabei entsteht der Wiederherstellungsschlüssel."));
        };
        self.daten_noetig()?;
        let name = neu.name.trim();
        if name.is_empty() {
            return Err(Fehler::ungueltig("Bitte gib der Website einen Namen.").mit_details(json!({ "feld": "name" })));
        }
        let sprache = neu.sprache.clone().unwrap_or_else(|| e.sprache.clone());
        if !website::stand::SPRACHEN.contains(&sprache.as_str()) {
            return Err(Fehler::ungueltig("Diese Sprache gibt es nicht (de, en, fr, es).").mit_details(json!({ "feld": "sprache" })));
        }
        let theme = neu.theme.as_deref().unwrap_or(website::themes::STANDARD_THEME);
        if website::themes::definition(theme).is_none() {
            return Err(Fehler::ungueltig("Unbekanntes Theme.").mit_details(json!({ "feld": "theme" })));
        }
        let websites = self.websites();
        let kennung = kennung_aus(name, |k| std::fs::symlink_metadata(websites.join(k)).is_ok());
        let ordner = websites.join(&kennung);
        crate::rechte::ordner_neu(&ordner)?;
        let ergebnis = async {
            let z = Zustand::oeffnen(self.konfig(&kennung)).await?;
            match grundlegen(&z, name, &sprache, neu.adresse.as_deref(), theme, &empf, !e.website_aus && neu.seiten != Some(false)).await {
                Ok(()) => Ok(z),
                Err(f) => {
                    z.db.close().await;
                    Err(f)
                }
            }
        }
        .await;
        match ergebnis {
            Ok(z) => {
                tracing::info!("Werkstatt: Website {kennung} angelegt");
                Ok((kennung, z))
            }
            Err(f) => {
                if let Err(fehler) = std::fs::remove_dir_all(&ordner) {
                    tracing::warn!("Werkstatt: Ordner {} nach gescheitertem Anlegen nicht entfernt: {fehler}", ordner.display());
                }
                Err(f)
            }
        }
    }

    // -------------------------------------------------------- Befehle

    /// Die Werkstatt auf einen Blick: Sprache, Schlüssel, Websites.
    pub async fn stand(&self) -> Ergebnis<Value> {
        let e = self.einstellungen.lock().await;
        self.stand_mit(&e).await
    }

    async fn stand_mit(&self, e: &Einstellungen) -> Ergebnis<Value> {
        let offen = self.offen();
        let mut websites = Vec::new();
        for k in self.kennungen()? {
            let ist_offen = offen.as_ref().is_some_and(|o| o.kennung == k);
            let ladefehler = self.ladefehler.read().unwrap_or_else(PoisonError::into_inner).get(&k).cloned();
            let gelesen = match (self.im_betrieb(&k), ladefehler) {
                (Some(o), _) => grunddaten(&o.z.db).await,
                (None, Some(text)) => Err(Fehler::intern(text)),
                (None, None) => grunddaten_geschlossen(&self.konfig(&k).datenbank()).await,
            };
            let mut v = json!({ "kennung": k, "offen": ist_offen });
            match gelesen {
                Ok((name, adresse, sprache)) => {
                    v["name"] = json!(name);
                    v["adresse"] = json!(adresse);
                    v["sprache"] = json!(sprache);
                }
                Err(f) => v["fehler"] = json!(f.text),
            }
            websites.push(v);
        }
        let daten = self.daten();
        Ok(json!({
            "fassung": FASSUNG,
            "sprache": e.sprache,
            // Die Person (Einrichtung, Einstellungen › Du und Publisher).
            "name": e.name,
            "anrede": e.anrede,
            // Zustimmung zu den Rechtstexten: `zugestimmt` nur für den geltenden Stand.
            "zugestimmt": e.zugestimmt(),
            "zustimmung": e.zustimmung,
            "rechtstexte": STAND_RECHTSTEXTE,
            // Ordner für die Daten: wo die Websites liegen; wählbar nur in der Einrichtung, solange
            // es keine Website gibt; `datenordnerVorgabe` ist die Wurzel.
            "datenordner": daten.display().to_string(),
            "datenordnerVorgabe": self.wurzel.display().to_string(),
            "datenordnerErreichbar": self.daten_erreichbar(),
            "datenordnerWaehlbar": e.empfaenger.is_none() && websites.is_empty() && self.alle().is_empty(),
            // Beim Schließen des Fensters weiterlaufen; `infobereich`: Die Hülle hat ein Symbol
            // im Infobereich, nur dann wirkt die Einstellung.
            "hintergrund": e.hintergrund,
            "hintergrundGefragt": e.hintergrund_gefragt,
            // Die Website-Funktion (aus: nur Schreibwerkstatt).
            "websiteFunktion": !e.website_aus,
            "infobereich": self.infobereich.load(Ordering::SeqCst),
            "eingerichtet": e.empfaenger.is_some(),
            "schluessel": e.empfaenger.as_deref().map(sicherung::fingerabdruck),
            "schluesselSeit": e.schluessel_seit,
            "offen": offen.map(|o| o.kennung.clone()),
            "websites": websites,
            // Der Ordner mit den Websites (für Einstellungen › Du und Publisher und das Druckblatt).
            "ordner": daten.display().to_string(),
            "sicherungsordner": e.sicherungsordner,
            "sicherungsordnerErreichbar": e.sicherungsordner.as_deref().is_none_or(|o| std::fs::symlink_metadata(o).is_ok_and(|m| m.is_dir())),
            // Gibt es den Dialog des Systems (`werkstatt_waehlen`)? Nur im Programmfenster.
            "dialog": self.huelle.read().unwrap_or_else(PoisonError::into_inner).is_some(),
            // Legt die Hülle den Wiederherstellungsschlüssel ohne Verlauf ab
            // (`werkstatt_schluessel_kopieren`)? Nur im Programmfenster unter Windows.
            "ablageOhneVerlauf": self.huelle.read().unwrap_or_else(PoisonError::into_inner).as_ref().is_some_and(|h| h.kann_geheim_kopieren()),
            // So viele Dokumente hat das System übergeben, die noch niemand geöffnet hat.
            "dokumenteWartend": self.dokumente.wartend(),
            // Die Herkunft der Vorschau: Entwurf unter `/_entwurf/`, die erzeugte Website darunter.
            "vorschau": self.herkunft.vorschau,
            // Für das Anlegen einer Website (auch in der Einrichtung, wenn noch keine offen ist).
            "themes": website::themes::DEFINITIONEN.iter().map(|d| json!({ "kennung": d.kennung, "name": d.name })).collect::<Vec<_>>(),
            "standardTheme": website::themes::STANDARD_THEME,
        }))
    }

    /// Schritt 1 der Einrichtung: Sprache, Name, Anrede, Ordner für die Daten und Zustimmung zu den
    /// Rechtstexten ([`Grundeinrichtung`]). Einen Schlüssel erzeugt dieser Schritt nicht. Den
    /// Ordner wählt nur, wer noch keine Website hat; liegen im gewählten schon Websites (etwa nach
    /// einer Neuinstallation), nimmt die Werkstatt sie in Betrieb und übernimmt ihren Schlüssel.
    pub async fn grundeinrichtung(&self, sprache: &str, g: &Grundeinrichtung) -> Ergebnis<()> {
        let mut e = self.einstellungen.lock().await;
        let vorher = e.sprache.clone();
        self.grundeinrichtung_mit(&mut e, sprache, g).await?;
        drop(e);
        if vorher != sprache {
            self.sprache_melden(sprache);
        }
        Ok(())
    }

    async fn grundeinrichtung_mit(&self, e: &mut Einstellungen, sprache: &str, g: &Grundeinrichtung) -> Ergebnis<()> {
        sprache_pruefen(sprache)?;
        if !g.zustimmung {
            return Err(Fehler::ungueltig("Bitte stimme den Nutzungsbedingungen zu.").mit_details(json!({ "feld": "zustimmung" })));
        }
        let name = match &g.name {
            Some(n) => name_pruefen(n)?,
            None => e.name.clone(),
        };
        let anrede = match &g.anrede {
            Some(a) => anrede_pruefen(a)?,
            None => e.anrede.clone(),
        };
        let mut neu = e.clone();
        let mut wechsel = None;
        if let Some(p) = g.datenordner.as_deref().map(str::trim).filter(|p| !p.is_empty() && Path::new(p) != self.daten()) {
            if e.empfaenger.is_some() || !self.kennungen()?.is_empty() || !self.alle().is_empty() {
                return Err(Fehler::konflikt("Den Ordner für die Daten wählst du nur in der Einrichtung, solange es noch keine Website gibt.").mit_details(json!({ "feld": "datenordner" })));
            }
            let o = if Path::new(p) == self.wurzel { self.wurzel.clone() } else { datenordner_pruefen(p, &self.wurzel)? };
            let sperre = if o == self.wurzel { None } else { Some(datenordner_sperren(&o)?) };
            neu.datenordner = (o != self.wurzel).then(|| o.display().to_string());
            wechsel = Some((o, sperre));
        }
        neu.sprache = sprache.into();
        neu.name = name;
        neu.anrede = anrede;
        neu.zustimmung = Some(Zustimmung { fassung: STAND_RECHTSTEXTE.into(), zeit: sicherung::jetzt() });
        neu.speichern(&self.wurzel)?;
        *e = neu;
        if let Some((o, sperre)) = wechsel {
            self.daten_wechseln(e, o, sperre).await?;
        }
        Ok(())
    }

    /// Nimmt den Ordner für die Daten in Gebrauch (nur, solange keine Website im Betrieb ist), mit
    /// seiner Sperre (`None` für die Wurzel): `websites/` darin, und Websites, die dort schon
    /// liegen, kommen in Betrieb.
    async fn daten_wechseln(&self, e: &mut Einstellungen, o: PathBuf, sperre: Option<std::fs::File>) -> Ergebnis<()> {
        let alt = std::mem::replace(&mut *self.daten_sperre.lock().unwrap_or_else(PoisonError::into_inner), sperre);
        if let Some(f) = alt {
            let _ = f.unlock();
        }
        crate::rechte::ordner(&o.join(WEBSITES))?;
        reste_aufraeumen(&o.join(WEBSITES));
        *self.daten.write().unwrap_or_else(PoisonError::into_inner) = o;
        tracing::info!("Werkstatt: Ordner für die Daten gewählt");
        let kennungen = self.kennungen()?;
        for k in &kennungen {
            if let Err(f) = self.laden(e, k).await {
                tracing::error!("Werkstatt: Die Website {k} lässt sich nicht öffnen: {}", f.text);
            }
        }
        if self.offen().is_none() {
            if let Some(o) = kennungen.iter().find_map(|k| self.im_betrieb(k)) {
                self.anzeigen(e, o);
            }
        }
        Ok(())
    }

    /// `werkstatt_profil_setzen`: Name und Anrede ändern (Einstellungen › Du und Publisher).
    pub async fn profil_setzen(&self, name: Option<&str>, anrede: Option<&str>) -> Ergebnis<()> {
        let name = name.map(name_pruefen).transpose()?;
        let anrede = anrede.map(anrede_pruefen).transpose()?;
        let mut e = self.einstellungen.lock().await;
        let mut neu = e.clone();
        if let Some(n) = name {
            neu.name = n;
        }
        if let Some(a) = anrede {
            neu.anrede = a;
        }
        if neu != *e {
            neu.speichern(&self.wurzel)?;
            *e = neu;
        }
        Ok(())
    }

    /// Sagt der Hülle die neue Sprache (Menü des Symbols im Infobereich). Nie unter der Sperre der
    /// Einstellungen: Die Hülle fragt dabei die Werkstatt.
    fn sprache_melden(&self, sprache: &str) {
        let h = self.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some(h) = h {
            h.sprache_geaendert(sprache);
        }
    }

    /// Richtet die Werkstatt ein: Schritt 1 ([`Werkstatt::grundeinrichtung`], wenn `grund` ihn
    /// mitbringt; sonst muss er schon geschehen sein), Wiederherstellungsschlüssel und, wenn es
    /// noch keine gibt, die erste Website: die genannte oder eine mit dem Namen der Person
    /// (`erste_website`). Liefert den Schlüssel; er steht nur in dieser Antwort. Lagen im
    /// gewählten Ordner für die Daten schon Websites mit Schlüssel, gilt der bisherige; dann
    /// kommt keiner (`uebernommen`).
    pub async fn einrichten(&self, sprache: &str, website: Option<&NeueWebsite>, grund: Option<&Grundeinrichtung>) -> Ergebnis<Value> {
        let mut e = self.einstellungen.lock().await;
        if e.empfaenger.is_some() {
            return Err(Fehler::konflikt("Publisher ist schon eingerichtet. Einen neuen Wiederherstellungsschlüssel gibt es unter Einstellungen › Sicherung und Schlüssel."));
        }
        sprache_pruefen(sprache)?;
        let vorher = e.sprache.clone();
        if let Some(g) = grund {
            self.grundeinrichtung_mit(&mut e, sprache, g).await?;
            if e.empfaenger.is_some() {
                drop(e);
                if vorher != sprache {
                    self.sprache_melden(sprache);
                }
                return Ok(json!({ "kennung": self.geoeffnet(), "uebernommen": true }));
            }
        }
        if !e.zugestimmt() {
            return Err(zustimmung_fehlt());
        }
        self.daten_noetig()?;
        let vorhanden = self.kennungen()?;
        // Publisher beginnt als Schreibwerkstatt (ab 1.0.0): Die erste Website entsteht still als
        // Ablage der Texte, mit ausgeschalteter Website-Funktion und ohne Seiten; beides kommt mit
        // dem Einschalten (website_funktion_setzen). Wer eine Website ausdrücklich anlegt, behält sie.
        let schreibwerkstatt = website.is_none() && vorhanden.is_empty();
        let erste = erste_website(sprache, e.name.as_deref());
        let website = website.or(vorhanden.is_empty().then_some(&erste));
        let (geheim, empf) = sicherung::schluessel_erzeugen();
        self.signatur_ablegen(&geheim).await;
        let mut neu = e.clone();
        if schreibwerkstatt {
            neu.website_aus = true;
        }
        neu.sprache = sprache.into();
        neu.empfaenger = Some(empf.clone());
        neu.schluessel_seit = Some(sicherung::jetzt());
        // Erst die Website, dann die Einstellungen: Scheitert etwas, ist nichts eingerichtet, und
        // kein Schlüssel gilt, den der Betreiber nie gesehen hat.
        let angelegt = match website {
            Some(w) => Some(self.anlegen_intern(&neu, w).await?),
            None => None,
        };
        if let Err(f) = neu.speichern(&self.wurzel) {
            if let Some((k, z)) = angelegt {
                z.db.close().await;
                let _ = std::fs::remove_dir_all(self.websites().join(k));
            }
            return Err(f);
        }
        *e = neu;
        let kennung = match angelegt {
            Some((k, z)) => {
                let o = self.in_betrieb(&k, z);
                self.anzeigen(&mut e, o);
                Some(k)
            }
            None => {
                for o in self.alle() {
                    if let Err(f) = self.angleichen(&o.z, &mut e).await {
                        tracing::warn!("Werkstatt: Empfänger nicht in die Website {} übernommen: {}", o.kennung, f.text);
                    }
                }
                if self.offen().is_none() {
                    if let Some(k) = vorhanden.first() {
                        if let Err(f) = self.oeffnen_intern(&mut e, k).await {
                            tracing::warn!("Werkstatt: Website {k} nach dem Einrichten nicht geöffnet: {}", f.text);
                        }
                    }
                }
                self.geoeffnet()
            }
        };
        drop(e);
        if vorher != sprache {
            self.sprache_melden(sprache);
        }
        tracing::info!("Werkstatt: eingerichtet");
        Ok(json!({
            "kennung": kennung,
            "wiederherstellungsschluessel": geheim.as_str(),
            "schluessel": sicherung::fingerabdruck(&empf),
            "hinweis": HINWEIS_SCHLUESSEL,
        }))
    }

    /// Legt den Schlüssel zum Signieren der Sicherungen für den Wiederherstellungsschlüssel
    /// `geheim` im Schlüsselbund ab (`sicherung::signatur_ablegen`). Gelingt das nicht (das
    /// Schlüsselbund ist gesperrt), bleibt der Schlüssel trotzdem gültig: Sicherungen scheitern dann
    /// mit einem klaren Satz, und die Diagnose zeigt es, bis ein neuer Schlüssel ihn ablegt.
    async fn signatur_ablegen(&self, geheim: &str) {
        if let Err(f) = sicherung::signatur_ablegen(&self.schluesselbund, geheim).await {
            tracing::warn!("Werkstatt: Schlüssel zum Signieren der Sicherungen nicht abgelegt: {}", f.text);
        }
    }

    /// Ein neuer Wiederherstellungsschlüssel für die ganze Werkstatt. Er gilt sofort für alle
    /// Websites im Betrieb; eine, die sich gerade nicht öffnen lässt, bekommt ihn beim nächsten
    /// Öffnen. Ältere Sicherungen bleiben nur mit dem alten Schlüssel lesbar.
    pub async fn schluessel_erneuern(&self) -> Ergebnis<Value> {
        let mut e = self.einstellungen.lock().await;
        if e.empfaenger.is_none() {
            return Err(Fehler::neu(StatusCode::CONFLICT, "nicht_eingerichtet", "Publisher ist noch nicht eingerichtet."));
        }
        let (geheim, empf) = sicherung::schluessel_erzeugen();
        self.signatur_ablegen(&geheim).await;
        let mut neu = e.clone();
        neu.empfaenger = Some(empf.clone());
        neu.schluessel_seit = Some(sicherung::jetzt());
        neu.speichern(&self.wurzel)?;
        *e = neu;
        // Der Schlüssel gilt jetzt; die Antwort darf ihn deshalb nicht verlieren. Gelingt die
        // Übernahme in eine Website nicht, holt das nächste Öffnen sie nach.
        let mut uebernommen = true;
        for o in self.alle() {
            if let Err(f) = self.angleichen(&o.z, &mut e).await {
                tracing::warn!("Werkstatt: neuer Empfänger nicht in die Website {} übernommen: {}", o.kennung, f.text);
                uebernommen = false;
            }
        }
        tracing::info!("Werkstatt: neuer Wiederherstellungsschlüssel");
        Ok(json!({
            "wiederherstellungsschluessel": geheim.as_str(),
            "schluessel": sicherung::fingerabdruck(&empf),
            "uebernommen": uebernommen,
            "hinweis": HINWEIS_SCHLUESSEL,
        }))
    }

    /// Legt den Wiederherstellungsschlüssel über die Hülle in die Zwischenablage, ohne Verlauf und
    /// ohne Cloud ([`Huelle::geheim_kopieren`], docs/SICHERHEIT.md 10). Nur genau den gültigen
    /// Schlüssel dieser Werkstatt ([`sicherung::schluessel_genau`]): Beliebigen Text legt dieser Weg
    /// nicht ab, auch nicht um den Schlüssel herum.
    pub async fn schluessel_kopieren(&self, schluessel: Zeroizing<String>) -> Ergebnis<Value> {
        let empfaenger = self.einstellungen.lock().await.empfaenger.clone();
        let Some(empfaenger) = empfaenger else {
            return Err(Fehler::neu(StatusCode::CONFLICT, "nicht_eingerichtet", "Publisher ist noch nicht eingerichtet."));
        };
        let Some(schluessel) = sicherung::schluessel_genau(&schluessel).filter(|(_, e)| e == empfaenger.trim()).map(|(s, _)| s) else {
            return Err(Fehler::ungueltig("Das ist nicht der Wiederherstellungsschlüssel von Publisher auf diesem Rechner.").mit_details(json!({ "feld": "schluessel" })));
        };
        let nicht_hier = || Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier legt Publisher den Schlüssel nicht selbst in die Zwischenablage.");
        let h = self.huelle.read().unwrap_or_else(PoisonError::into_inner).clone().ok_or_else(nicht_hier)?;
        let belegt = |f: &dyn std::fmt::Display| {
            tracing::warn!("Zwischenablage: {f}");
            Fehler::neu(StatusCode::SERVICE_UNAVAILABLE, "zwischenablage", "Die Zwischenablage ließ sich gerade nicht beschreiben; vielleicht hält ein anderes Programm sie offen. Versuche es gleich noch einmal, oder drucke den Schlüssel aus.")
        };
        match tokio::task::spawn_blocking(move || h.geheim_kopieren(&schluessel)).await {
            Ok(Some(Ok(()))) => Ok(json!({ "kopiert": true })),
            Ok(None) => Err(nicht_hier()),
            Ok(Some(Err(f))) => Err(belegt(&f)),
            Err(f) => Err(belegt(&f)),
        }
    }

    pub async fn sprache_setzen(&self, sprache: &str) -> Ergebnis<()> {
        sprache_pruefen(sprache)?;
        let mut e = self.einstellungen.lock().await;
        if e.sprache != sprache {
            let mut neu = e.clone();
            neu.sprache = sprache.into();
            neu.speichern(&self.wurzel)?;
            *e = neu;
            drop(e);
            self.sprache_melden(sprache);
        }
        Ok(())
    }

    /// `werkstatt_hintergrund_setzen`: beim Schließen des Fensters im Hintergrund weiterlaufen
    /// (`werkstatt.json`, Vorgabe aus). Gilt sofort und beantwortet die Frage danach.
    pub async fn hintergrund_setzen(&self, an: bool) -> Ergebnis<()> {
        let mut e = self.einstellungen.lock().await;
        if e.hintergrund != an || !e.hintergrund_gefragt {
            let mut neu = e.clone();
            neu.hintergrund = an;
            neu.hintergrund_gefragt = true;
            neu.speichern(&self.wurzel)?;
            *e = neu;
        }
        self.hintergrund.store(an, Ordering::SeqCst);
        Ok(())
    }

    /// `werkstatt_website_funktion_setzen`: die Website-Funktion für alle Websites ein- oder
    /// ausschalten (`werkstatt.json`). Aus: Die Oberfläche blendet Website, Briefkasten,
    /// Veröffentlichen und Webspace aus, alles, was ins Netz geht, ruht
    /// (`Zustand::website_noetig`), und die Textliste zeigt die Seiten der Website nicht. Daten
    /// bleiben unverändert. Gilt sofort. Seiten legt das Einschalten nie von selbst an (bis 1.2.0 tat
    /// es das): Geliefert wird, ob die geöffnete Website noch nach ihren ersten Seiten gefragt werden
    /// soll ([`website::standardseiten_offen`]); anlegen lässt sie `website_standardseiten_anlegen`.
    pub async fn website_funktion_setzen(&self, an: bool) -> Ergebnis<bool> {
        let mut e = self.einstellungen.lock().await;
        if e.website_aus == an {
            let mut neu = e.clone();
            neu.website_aus = !an;
            neu.speichern(&self.wurzel)?;
            *e = neu;
        }
        drop(e);
        for o in self.alle() { o.z.website_setzen(an); }
        tracing::info!("Werkstatt: Website-Funktion {}", if an { "an" } else { "aus" });
        match self.website().filter(|_| an) {
            Some(z) => website::standardseiten_offen(&mut *z.db.acquire().await?).await,
            None => Ok(false),
        }
    }

    /// Die Hülle übergibt Dokumente, die der Betreiber mit Publisher öffnet („Öffnen mit“,
    /// Doppelklick). Die Oberfläche holt sie mit `werkstatt_dokument_von_aussen` ab, sobald eine
    /// Website offen ist (`werkstatt_stand.dokumenteWartend`).
    pub fn dokumente_vormerken(&self, pfade: Vec<PathBuf>) { self.dokumente.vormerken(pfade); }

    /// Die Hülle meldet, ob sie ein Symbol im Infobereich hat. Ohne Symbol schließt das Fenster
    /// wie gewohnt, auch mit der Einstellung `hintergrund`.
    pub fn infobereich_setzen(&self, da: bool) { self.infobereich.store(da, Ordering::SeqCst); }

    /// Soll Schließen das Fenster nur verstecken? Einstellung an und ein Symbol im Infobereich da.
    /// Wartet nie (die Hülle fragt im Ereignis des Fensters).
    pub fn im_hintergrund(&self) -> bool { self.hintergrund.load(Ordering::SeqCst) && self.infobereich.load(Ordering::SeqCst) }

    /// Die Sprache der Oberfläche (für das Menü des Symbols im Infobereich).
    pub async fn sprache(&self) -> String { self.einstellungen.lock().await.sprache.clone() }

    /// Legt eine Website an und öffnet sie. Liefert ihre Kennung.
    pub async fn website_anlegen(&self, neu: &NeueWebsite) -> Ergebnis<String> {
        let mut e = self.einstellungen.lock().await;
        let (kennung, z) = self.anlegen_intern(&e, neu).await?;
        let o = self.in_betrieb(&kennung, z);
        self.anzeigen(&mut e, o);
        Ok(kennung)
    }

    pub async fn website_oeffnen(&self, kennung: &str) -> Ergebnis<()> {
        let mut e = self.einstellungen.lock().await;
        self.oeffnen_intern(&mut e, kennung).await
    }

    /// Entfernt eine Website aus der Werkstatt: Sie verlässt den Betrieb, dann kommt ihr Ordner
    /// unter `entfernt/`; gelöscht wird nichts. Die geöffnete Website lässt sich nicht entfernen.
    /// Liefert den neuen Ordner.
    pub async fn website_entfernen(&self, kennung: &str) -> Ergebnis<PathBuf> {
        let mut e = self.einstellungen.lock().await;
        if !self.kennungen()?.iter().any(|k| k == kennung) {
            return Err(Fehler::nicht_gefunden("Diese Website gibt es nicht (mehr)."));
        }
        let offen = self.offen();
        if offen.as_ref().is_some_and(|o| o.kennung == kennung) {
            return Err(Fehler::konflikt("Die geöffnete Website lässt sich nicht entfernen. Öffne vorher eine andere."));
        }
        let entfernt = self.daten().join(ENTFERNT);
        std::fs::create_dir_all(&entfernt)?;
        let basis = format!("{kennung}-{}", zeitstempel());
        let ziel = std::iter::once(basis.clone())
            .chain((2..1000).map(|n| format!("{basis}-{n}")))
            .map(|n| entfernt.join(n))
            .find(|p| std::fs::symlink_metadata(p).is_err())
            .ok_or_else(|| Fehler::konflikt("Gerade eben wurde diese Website schon oft entfernt. Versuche es gleich noch einmal."))?;
        // Erst schließen: Eine offene Datenbank hält den Ordner fest.
        let war_im_betrieb = self.betrieb.write().unwrap_or_else(PoisonError::into_inner).remove(kennung);
        if let Some(o) = &war_im_betrieb {
            schliessen(o).await;
        }
        if let Err(f) = std::fs::rename(self.websites().join(kennung), &ziel) {
            tracing::warn!("Werkstatt: Website {kennung} nicht verschoben: {f}");
            if war_im_betrieb.is_some() {
                if let Err(f) = self.laden(&mut e, kennung).await {
                    tracing::warn!("Werkstatt: Website {kennung} nach gescheitertem Entfernen nicht wieder geöffnet: {}", f.text);
                }
            }
            return Err(Fehler::konflikt("Der Ordner der Website ist noch in Benutzung (etwa von einer laufenden Sicherung oder einem anderen Programm). Versuche es gleich noch einmal."));
        }
        self.ladefehler.write().unwrap_or_else(PoisonError::into_inner).remove(kennung);
        tracing::info!("Werkstatt: Website {kennung} entfernt, jetzt in {}", ziel.display());
        // Der Ordner ist verschoben; was danach scheitert, ändert daran nichts mehr und wird nur
        // gemeldet, damit die Antwort sagt, was geschehen ist.
        if let Some(o) = &offen {
            if let Err(f) = crate::protokoll::eintragen(&o.z.db, "werkstatt", "website_entfernen", Some(kennung.to_string()), None, None).await {
                tracing::warn!("Werkstatt: Entfernen von {kennung} nicht im Protokoll: {}", f.text);
            }
        }
        if e.zuletzt.as_deref() == Some(kennung) {
            let mut neu = e.clone();
            neu.zuletzt = offen.map(|o| o.kennung.clone());
            match neu.speichern(&self.wurzel) {
                Ok(()) => *e = neu,
                Err(f) => tracing::warn!("Werkstatt: werkstatt.json nach dem Entfernen von {kennung} nicht gespeichert: {}", f.text),
            }
        }
        Ok(ziel)
    }

    // -------------------------------------------------------- Sicherungen

    /// Zeigt den Dialog des Systems (über die Hülle): `ordner` für den Ordner der Sicherungen,
    /// `datenordner` für den Ordner der Daten (Einrichtung), `sicherung` für eine Sicherungsdatei (`.age`). `None`, wenn der Betreiber abbricht. Ohne
    /// Programmfenster (Prüfserver, Tests) 409 `nicht_verfuegbar`; die Oberfläche bietet dann das
    /// Feld für den Pfad.
    pub async fn waehlen(&self, art: &str) -> Ergebnis<Option<PathBuf>> {
        if !matches!(art, "ordner" | "sicherung" | "datenordner") {
            return Err(Fehler::ungueltig("Gewählt wird ein Ordner („ordner“, „datenordner“) oder eine Sicherung („sicherung“)."));
        }
        let h = self.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
        let h = h.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Gib den Pfad von Hand ein."))?;
        let wahl = if art == "sicherung" { h.datei_waehlen(&["age"]) } else { h.ordner_waehlen() };
        let wahl = wahl.await;
        // Für die Daten: In einem Ordner mit anderem Inhalt schlägt die Werkstatt „Publisher“ darin vor.
        Ok(if art == "datenordner" { wahl.map(datenordner_vorschlag) } else { wahl })
    }

    /// Prüft einen Ordner für Sicherungen: ein absoluter Pfad, den es gibt, ein Ordner (keine
    /// Verknüpfung), außerhalb der Werkstatt und beschreibbar (eine Probedatei entsteht und geht).
    fn sicherungsordner_pruefen(&self, pfad: &str) -> Ergebnis<PathBuf> {
        let feld = |t: &str| Fehler::ungueltig(t).mit_details(json!({ "feld": "ordner" }));
        let p = PathBuf::from(pfad.trim());
        if pfad.trim().is_empty() || !p.is_absolute() {
            return Err(feld("Gib den Ordner mit seinem vollständigen Pfad an."));
        }
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.file_type().is_symlink() => return Err(feld("Das ist eine Verknüpfung. Wähle den Ordner, auf den sie zeigt.")),
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(feld("Das ist kein Ordner.")),
            Err(_) => return Err(feld("Diesen Ordner gibt es nicht. Lege ihn an oder schließe den Datenträger an.")),
        }
        // Nicht in der Werkstatt: Sicherungen im Ordner einer Website kämen in deren Sicherungen.
        let echt = std::fs::canonicalize(&p)?;
        let daten = std::fs::canonicalize(self.daten()).ok();
        if echt.starts_with(std::fs::canonicalize(&self.wurzel)?) || daten.is_some_and(|d| echt.starts_with(d)) {
            return Err(feld("Wähle einen Ordner außerhalb des Ordners von Publisher, am besten auf einem anderen Datenträger."));
        }
        if !ordner_beschreibbar(&p) {
            return Err(feld("In diesen Ordner kann Publisher nicht schreiben. Prüfe die Rechte oder wähle einen anderen."));
        }
        Ok(p)
    }

    /// Setzt den Ordner für die Sicherungen aller Websites (`None`: jede Website sichert wieder in
    /// ihren eigenen Ordner). Je Website entsteht darin `<kennung>/`, ohne einer Verknüpfung zu
    /// folgen. Bisherige Sicherungen bleiben, wo sie sind; liefert den bisherigen Ort.
    pub async fn sicherungsordner_setzen(&self, pfad: Option<&str>) -> Ergebnis<Option<String>> {
        let mut e = self.einstellungen.lock().await;
        let neu_ordner = match pfad {
            Some(p) => Some(self.sicherungsordner_pruefen(p)?),
            None => None,
        };
        if let Some(o) = &neu_ordner {
            for k in self.kennungen()? {
                sicherung::ordner_anlegen(&o.join(&k)).map_err(|f| {
                    tracing::warn!("Werkstatt: {} nicht angelegt: {f}", o.join(&k).display());
                    Fehler::ungueltig(format!("Im Ordner ließ sich der Ordner „{k}“ für die Website nicht anlegen (gibt es dort schon eine Datei oder Verknüpfung dieses Namens?).")).mit_details(json!({ "feld": "ordner" }))
                })?;
            }
        }
        let bisher = e.sicherungsordner.clone();
        let mut neu = e.clone();
        neu.sicherungsordner = neu_ordner.map(|o| o.display().to_string());
        neu.speichern(&self.wurzel)?;
        *e = neu;
        self.sicherungsordner.setzen(e.sicherungsordner.as_ref().map(PathBuf::from));
        tracing::info!("Werkstatt: Ordner für Sicherungen {}", if e.sicherungsordner.is_some() { "gewählt" } else { "aufgehoben" });
        Ok(bisher)
    }

    /// Setzt die Website `kennung` auf ihre Sicherung `id` zurück (docs/SICHERUNG.md):
    ///
    /// 1. Der Fingerabdruck des Schlüssels muss zu dem der Sicherung passen; der Schlüssel zum
    ///    Signieren kommt (wieder) in den Schlüsselbund.
    /// 2. Der jetzige Stand kommt in eine Sicherung `vor_schritt`.
    /// 3. Die Sicherung wird in einen Arbeitsordner der Website ausgepackt und geprüft (Signatur,
    ///    Inhaltsverzeichnis, `quick_check`); Kennung und Zeitpunkt müssen die der Liste sein.
    /// 4. Die Website schließt: Hintergrund aus, laufendes Hochladen, Abgleich und Abholen abwarten,
    ///    Datenbank zu.
    /// 5. Datenbank (samt `-wal` und `-shm`) und Dateien werden ersetzt.
    /// 6. Die Schlüssel der Sicherung kommen in den Schlüsselbund; eigene, die sie nicht enthält,
    ///    gehen (`sicherung::ueberzaehlig`).
    /// 7. Die Website öffnet wieder (Migration, wenn das Schema älter ist), vergisst, was auf dem
    ///    Webspace liegt (der nächste Lauf vergleicht neu), und geht in Betrieb.
    ///
    /// Scheitert ein Schritt vor dem Ersetzen, bleibt alles, wie es war; danach ist der Rückweg die
    /// Sicherung aus Schritt 2, und der Satz nennt sie. Kennung und feste Kennung bleiben.
    pub async fn zuruecksetzen(&self, kennung: &str, id: &str, schluessel: Zeroizing<String>) -> Ergebnis<Value> {
        let mut e = self.einstellungen.lock().await;
        let o = self.im_betrieb(kennung).ok_or_else(|| Fehler::nicht_gefunden("Diese Website ist nicht im Betrieb. Öffne sie zuerst."))?;
        let z = o.z.clone();
        let website = website_id(&z.db).await?.ok_or_else(|| Fehler::intern("Die Website hat noch keine feste Kennung."))?;
        let orte = betrieb::orte(&z).await?;
        let nicht_da = || Fehler::nicht_gefunden("Diese Sicherung gibt es nicht (mehr).");
        let eintrag = sicherung::eintrag_lesen(&orte, id).filter(|x| x.status == "fertig").ok_or_else(nicht_da)?;
        let datei = sicherung::datei(&orte, id).ok_or_else(nicht_da)?;
        let schluessel_feld = |t: String| Fehler::ungueltig(t).mit_details(json!({ "feld": "schluessel" }));
        let fp = sicherung::fingerabdruck_des_schluessels(&schluessel).map_err(|f| schluessel_feld(f.text))?;
        if let Some(soll) = eintrag.schluessel.as_deref().filter(|s| *s != fp) {
            return Err(schluessel_feld(format!("Dieser Wiederherstellungsschlüssel passt nicht zu dieser Sicherung (sie ist für den Schlüssel mit Fingerabdruck {soll} verschlüsselt). Es wurde nichts verändert.")));
        }
        if eintrag.website.as_deref().is_some_and(|w| w != website.to_string()) {
            return Err(Fehler::ungueltig("Diese Sicherung gehört zu einer anderen Website."));
        }
        let empfaenger = betrieb::sicherung_empfaenger(&z).await?.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_eingerichtet", "Die Sicherung dieser Website ist nicht eingerichtet."))?;
        // Der Schlüssel zum Signieren folgt aus dem eingegebenen; fehlte er im Schlüsselbund, gelingt
        // so auch die Sicherung des jetzigen Stands.
        self.signatur_ablegen(&schluessel).await;
        let (vorher, _) = sicherung::anlegen(&betrieb::quelle(&z).await?, &empfaenger, "vor_schritt")
            .await
            .map_err(|f| Fehler::neu(f.status, f.code, format!("Der jetzige Stand ließ sich vorher nicht sichern ({}). Es wurde nichts verändert.", f.text.trim_end_matches('.'))))?;
        let unveraendert = |f: Fehler| Fehler { text: format!("{} Es wurde nichts verändert.", f.text), ..f };

        // Auspacken in einen Arbeitsordner der Website (Punkt am Anfang: nie in einer Sicherung).
        let arbeit = z.konfig.daten.join(format!(".zuruecksetzen-{}", uuid::Uuid::new_v4().simple()));
        let entpackt = auspacken(datei, schluessel, arbeit.clone()).await;
        // Erst nach der Signatur zählt, was die Sicherung über sich sagt: Kennung und Zeitpunkt müssen
        // die sein, die die Liste zeigte (sonst läge unter diesem Namen eine andere, etwa ältere).
        let entpackt = match entpackt.and_then(|x| match x.manifest.website.as_deref() {
            Some(w) if w != website.to_string() => Err(Fehler::ungueltig("Diese Sicherung gehört zu einer anderen Website.")),
            None => Err(Fehler::ungueltig("Der Sicherung fehlt die feste Kennung der Website.")),
            _ if x.manifest.id != id || x.manifest.erstellt != eintrag.erstellt => {
                Err(Fehler::ungueltig("Diese Datei ist nicht die Sicherung, die die Liste zeigt (Kennung oder Zeitpunkt weichen ab). Jemand hat sie ausgetauscht."))
            }
            _ => Ok(x),
        }) {
            Ok(x) => x,
            Err(f) => {
                let _ = std::fs::remove_dir_all(&arbeit);
                return Err(unveraendert(f));
            }
        };

        // Schließen: Nichts lädt hoch, gleicht ab, holt ab, baut oder sichert, solange ersetzt wird.
        let lauf = crate::schaufenster::hochladen::anhalten(&z).await;
        let webspace = crate::schaufenster::sperren(&z).await;
        let ablage = website::ablage_sperren(&z).await;
        let Some(sperre) = sicherung::Sperre::warten(&z.konfig.daten, Duration::from_secs(60)).await else {
            let _ = std::fs::remove_dir_all(&arbeit);
            return Err(Fehler::konflikt("Es läuft gerade eine Sicherung dieser Website. Versuche es gleich noch einmal; es wurde nichts verändert."));
        };
        let war_offen = self.geoeffnet().as_deref() == Some(kennung);
        // Welche Einträge des Schlüsselbunds die Datenbank bis jetzt kannte: Was die Sicherung davon
        // nicht enthält, ist danach fort.
        let namen_vorher = sicherung::eigene_schluessel(&z.db).await;
        schliessen(&o).await;
        let (a, d) = (arbeit.clone(), z.konfig.daten.clone());
        let eingesetzt = tokio::task::spawn_blocking(move || sicherung::einsetzen(&a, &d)).await.map_err(|_| Fehler::intern("Das Zurücksetzen wurde abgebrochen.")).and_then(|r| r);
        drop(sperre);
        if let Err(f) = eingesetzt {
            let _ = std::fs::remove_dir_all(&arbeit);
            drop((ablage, webspace, lauf));
            match self.laden(&mut e, kennung).await {
                Ok(neu) if war_offen => self.anzeigen(&mut e, neu),
                Ok(_) => {}
                Err(g) => {
                    tracing::error!("Werkstatt: Website {kennung} nach gescheitertem Zurücksetzen nicht wieder geöffnet: {}", g.text);
                    self.ausser_betrieb(kennung);
                }
            }
            return Err(f);
        }

        // Ersetzt. Ab hier ist der Rückweg die Sicherung von eben; sie enthält auch die Schlüssel,
        // die hier verschwinden.
        let mut probleme = Vec::new();
        for k in &entpackt.schluessel {
            if let Err(f) = self.schluesselbund.setzen(website, &k.name, k.wert.clone()).await {
                tracing::warn!("Werkstatt: Schlüssel {} nicht in den Schlüsselbund geschrieben: {}", k.name, f.text);
                probleme.push(format!("Schlüssel „{}“ nicht in den Schlüsselbund geschrieben", k.name));
            }
        }
        let kandidaten: std::collections::BTreeSet<String> = namen_vorher.union(&entpackt.namen).cloned().collect();
        for n in sicherung::ueberzaehlig(&kandidaten, &entpackt) {
            if let Err(f) = self.schluesselbund.entfernen(website, &n).await {
                tracing::warn!("Werkstatt: Schlüssel {n} nicht aus dem Schlüsselbund entfernt: {}", f.text);
                probleme.push(format!("Schlüssel „{n}“, den die Sicherung nicht kennt, nicht aus dem Schlüsselbund entfernt"));
            }
        }
        let erstellt = entpackt.manifest.erstellt.clone();
        drop(entpackt);
        let _ = std::fs::remove_dir_all(&arbeit);
        drop((ablage, webspace, lauf));
        let geoeffnet = async {
            let z = Zustand::oeffnen(self.konfig(kennung)).await?;
            nach_wiederherstellung(&z, id, "website_zurueckgesetzt").await?;
            self.angleichen(&z, &mut e).await?;
            Ok::<_, Fehler>(z)
        }
        .await;
        match geoeffnet {
            Ok(neu) => {
                let neu = self.in_betrieb(kennung, neu);
                if war_offen {
                    self.anzeigen(&mut e, neu);
                }
            }
            Err(f) => {
                self.ausser_betrieb(kennung);
                self.ladefehler.write().unwrap_or_else(PoisonError::into_inner).insert(kennung.into(), f.text.clone());
                probleme.push(format!("die Website ließ sich danach nicht öffnen ({})", f.text.trim_end_matches('.')));
            }
        }
        tracing::info!("Werkstatt: Website {kennung} auf die Sicherung {id} zurückgesetzt; der vorige Stand ist die Sicherung {}", vorher.id);
        if !probleme.is_empty() {
            return Err(Fehler::intern(format!(
                "Die Website ist auf die Sicherung zurückgesetzt, aber: {}. Der Stand davor liegt als Sicherung „vor einem riskanten Schritt“ vom {} bereit.",
                probleme.join("; "),
                vorher.erstellt
            )));
        }
        Ok(json!({ "kennung": kennung, "sicherung": id, "erstellt": erstellt, "vorher": vorher.id }))
    }

    /// Macht aus einer Sicherungsdatei eine neue Website (docs/SICHERUNG.md, „Aus einer Datei“).
    /// Ist die Werkstatt noch nicht eingerichtet, wird sie es dabei: Sie merkt sich nur den
    /// öffentlichen Teil des Schlüssels und zeigt keinen neuen. Liefert die Kennung und den
    /// Zeitpunkt der Sicherung aus ihrem signierten Manifest.
    pub async fn wiederherstellen(&self, pfad: &str, schluessel: Zeroizing<String>, sprache: Option<&str>) -> Ergebnis<(String, String)> {
        let feld = |t: &str| Fehler::ungueltig(t).mit_details(json!({ "feld": "pfad" }));
        let p = PathBuf::from(pfad.trim());
        if pfad.trim().is_empty() || !p.is_absolute() {
            return Err(feld("Gib die Sicherungsdatei mit ihrem vollständigen Pfad an."));
        }
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.file_type().is_file() => {}
            Ok(_) => return Err(feld("Das ist keine gewöhnliche Datei (keine Verknüpfung, kein Ordner).")),
            Err(_) => return Err(feld("Diese Datei gibt es nicht.")),
        }
        let empfaenger = sicherung::empfaenger_des_schluessels(&schluessel).map_err(|f| Fehler::ungueltig(f.text).mit_details(json!({ "feld": "schluessel" })))?;
        if let Some(s) = sprache {
            sprache_pruefen(s)?;
        }
        let mut e = self.einstellungen.lock().await;
        if e.empfaenger.is_none() && !e.zugestimmt() {
            return Err(zustimmung_fehlt());
        }
        self.daten_noetig()?;
        // Der Arbeitsordner liegt neben den Websites (derselbe Datenträger); mit dem Punkt am
        // Anfang ist er keine Kennung und erscheint nie als Website.
        let arbeit = self.websites().join(format!(".wiederherstellen-{}", uuid::Uuid::new_v4().simple()));
        let r = async {
            let entpackt = auspacken(p, schluessel, arbeit.clone()).await?;
            self.aus_sicherung_anlegen(&mut e, &arbeit, entpackt, &empfaenger, sprache, None).await
        }
        .await;
        let _ = std::fs::remove_dir_all(&arbeit);
        r
    }

    /// Macht aus einer ausgepackten Sicherung (`arbeit`, aus `sicherung::entschluesseln_und_
    /// entpacken`) eine neue Website mit der festen Kennung und den Schlüsseln der gesicherten, und
    /// nimmt sie in Betrieb. Gibt es schon eine Website mit derselben festen Kennung, lehnt sie ab
    /// (dafür gibt es „Zurücksetzen“). `empfaenger` ist der öffentliche Teil des Schlüssels, mit
    /// dem die Sicherung lesbar war: Er richtet eine Werkstatt ein, die es noch nicht ist. Vom
    /// Webspace (`uebernahme`) ersetzt danach der Zugang, mit dem die Sicherung geholt wurde, den
    /// gesicherten: im Schlüsselbund (SSH-Schlüssel oder Passwort) und in der Datenbank. Im
    /// Schlüsselbund gelten nur die Schlüssel der Sicherung (`sicherung::ueberzaehlig`). Liefert die
    /// Kennung und den Zeitpunkt der Sicherung.
    async fn aus_sicherung_anlegen(&self, e: &mut Einstellungen, arbeit: &Path, entpackt: sicherung::Entpackt, empfaenger: &str, sprache: Option<&str>, uebernahme: Option<&Uebernahme>) -> Ergebnis<(String, String)> {
        let m = &entpackt.manifest;
        let (website, name) = geschlossen_lesen(&arbeit.join(sicherung::DATENBANK_IM_ARCHIV)).await?;
        let website = match (website, m.website.as_deref().map(uuid::Uuid::parse_str)) {
            (Some(w), Some(Ok(im_manifest))) if w != im_manifest => return Err(Fehler::ungueltig("Die Sicherung ist beschädigt (die Kennung der Website passt nicht zur Datenbank).")),
            (Some(w), _) => w,
            (None, Some(Ok(w))) => w,
            _ => return Err(Fehler::ungueltig("Der Sicherung fehlt die feste Kennung der Website; so lässt sie sich nicht als neue Website einsetzen.")),
        };
        if let Some(k) = self.website_mit_id(website).await? {
            return Err(Fehler::konflikt(format!("Diese Website gibt es in Publisher schon („{k}“). Setze sie dort unter Einstellungen › Sicherung und Schlüssel auf die Sicherung zurück.")));
        }
        let basis = m.kennung.clone().filter(|k| kennung_gueltig(k)).or(name).unwrap_or_else(|| "website".into());
        let websites = self.websites();
        let kennung = kennung_aus(&basis, |k| std::fs::symlink_metadata(websites.join(k)).is_ok());
        let ordner = websites.join(&kennung);
        crate::rechte::ordner_neu(&ordner)?;
        // Was vorher unter dieser festen Kennung im Schlüsselbund lag (etwa von einer entfernten
        // Website), kommt zurück, wenn das Wiederherstellen scheitert.
        let mut vorher: Vec<(String, Option<Zeroizing<Vec<u8>>>)> = Vec::new();
        let r = async {
            let (a, o) = (arbeit.to_path_buf(), ordner.clone());
            tokio::task::spawn_blocking(move || sicherung::einsetzen(&a, &o)).await.map_err(|_| Fehler::intern("Das Wiederherstellen wurde abgebrochen."))??;
            for k in &entpackt.schluessel {
                self.merken(website, &k.name, &mut vorher).await?;
                self.schluesselbund.setzen(website, &k.name, k.wert.clone()).await?;
            }
            // Was unter dieser festen Kennung noch liegt (etwa von einer entfernten Website), aber
            // nicht in der Sicherung steht, gilt nicht weiter.
            for n in sicherung::ueberzaehlig(&entpackt.namen, &entpackt) {
                self.merken(website, &n, &mut vorher).await?;
                self.schluesselbund.entfernen(website, &n).await?;
            }
            if let Err(f) = entpackt.signatur_ablegen(&self.schluesselbund).await {
                tracing::warn!("Werkstatt: Schlüssel zum Signieren der Sicherungen nicht abgelegt: {}", f.text);
            }
            if let Some(u) = uebernahme {
                use crate::schaufenster::verbindung::Anmeldung;
                use crate::schaufenster::webspace::{SFTP_PASSWORT, SSH_SCHLUESSEL};
                // Die Anmeldung, mit der die Sicherung eben geholt wurde, ersetzt die gesicherte.
                for n in [SSH_SCHLUESSEL, SFTP_PASSWORT] {
                    self.merken(website, n, &mut vorher).await?;
                }
                match &u.anmeldung {
                    Anmeldung::Schluessel(roh) => {
                        self.schluesselbund.setzen(website, SSH_SCHLUESSEL, roh.clone()).await?;
                        self.schluesselbund.entfernen(website, SFTP_PASSWORT).await?;
                    }
                    Anmeldung::Passwort(p) => self.schluesselbund.setzen(website, SFTP_PASSWORT, Zeroizing::new(p.as_bytes().to_vec())).await?,
                }
            }
            let z = Zustand::oeffnen(self.konfig(&kennung)).await?;
            let fertig = async {
                nach_wiederherstellung(&z, &m.id, "website_wiederhergestellt").await?;
                if let Some(u) = uebernahme {
                    let anmeldung = match u.anmeldung {
                        crate::schaufenster::verbindung::Anmeldung::Schluessel(_) => "schluessel",
                        crate::schaufenster::verbindung::Anmeldung::Passwort(_) => "passwort",
                    };
                    let ueber = crate::schaufenster::webspace::Uebernahme {
                        ziel: &u.ziel,
                        benutzer: &u.benutzer,
                        host_schluessel: &u.host_schluessel,
                        anmeldung,
                        web: &u.web,
                        publisher: &u.publisher,
                        lage: u.lage,
                    };
                    crate::schaufenster::webspace::uebernehmen(&z, &ueber).await?;
                }
                if e.empfaenger.is_none() {
                    // Die Werkstatt war nicht eingerichtet: Sie übernimmt den Schlüssel, mit dem
                    // die Sicherung lesbar war, und zeigt keinen neuen.
                    let mut neu = e.clone();
                    neu.empfaenger = Some(empfaenger.to_string());
                    neu.schluessel_seit = Some(sicherung::jetzt());
                    if let Some(s) = sprache {
                        neu.sprache = s.into();
                    }
                    neu.speichern(&self.wurzel)?;
                    *e = neu;
                    tracing::info!("Werkstatt: eingerichtet mit dem Schlüssel einer Sicherung");
                }
                self.angleichen(&z, e).await
            }
            .await;
            match fertig {
                Ok(()) => Ok(z),
                Err(f) => {
                    z.db.close().await;
                    Err(f)
                }
            }
        }
        .await;
        match r {
            Ok(z) => {
                tracing::info!("Werkstatt: Website {kennung} aus der Sicherung {} wiederhergestellt", m.id);
                let o = self.in_betrieb(&kennung, z);
                self.anzeigen(e, o);
                Ok((kennung, m.erstellt.clone()))
            }
            Err(f) => {
                for (n, alt) in vorher {
                    let _ = match alt {
                        Some(w) => self.schluesselbund.setzen(website, &n, w).await,
                        None => self.schluesselbund.entfernen(website, &n).await.map(|_| ()),
                    };
                }
                if let Err(fehler) = std::fs::remove_dir_all(&ordner) {
                    tracing::warn!("Werkstatt: Ordner {} nach gescheitertem Wiederherstellen nicht entfernt: {fehler}", ordner.display());
                }
                Err(f)
            }
        }
    }

    /// Merkt für den Rückweg, was unter `name` im Schlüsselbund der Website lag (nur beim ersten
    /// Mal je Name).
    async fn merken(&self, website: uuid::Uuid, name: &str, vorher: &mut Vec<(String, Option<Zeroizing<Vec<u8>>>)>) -> Ergebnis<()> {
        if !vorher.iter().any(|(n, _)| n == name) {
            let alt = self.schluesselbund.lesen(website, name).await?;
            vorher.push((name.to_string(), alt));
        }
        Ok(())
    }

    // -------------------------------------------------------- Updates

    /// Die Hülle meldet sich an: Erst damit kann die Werkstatt unter Windows ein Update
    /// installieren (sie beendet Publisher danach über die Hülle).
    pub fn huelle_setzen(&self, h: Arc<dyn Huelle>) { *self.huelle.write().unwrap_or_else(PoisonError::into_inner) = Some(h); }

    /// Nur für Tests: Updates mit diesem Schlüssel prüfen und über dieses Netz fragen. Die Prüfung
    /// im Hintergrund hält an; der Test prüft selbst. Ein ausgelieferter Bau (ohne
    /// `debug_assertions`) kennt diese Funktion nicht (AGENTS.md).
    #[cfg(debug_assertions)]
    #[doc(hidden)]
    pub fn updates_testen(&self, schluessel: updates::Pruefschluessel, netz: Option<crate::schaufenster::pruefung::Testnetz>) {
        self.planung_beenden();
        self.updates.vertrauen_setzen(schluessel, netz);
    }

    /// Startet die Prüfung im Hintergrund: kurz nach dem Öffnen, dann täglich. Sie hält die
    /// Werkstatt nicht fest; ist die geschlossen oder fort, endet sie.
    fn updates_planen(self: &Arc<Self>) {
        let schwach = Arc::downgrade(self);
        let h = tokio::spawn(async move {
            tokio::time::sleep(updates::START_VERZOEGERUNG).await;
            loop {
                let Some(w) = schwach.upgrade() else { return };
                w.updates_im_hintergrund().await;
                drop(w);
                tokio::time::sleep(updates::TAKT).await;
            }
        });
        *self.planung.lock().unwrap_or_else(PoisonError::into_inner) = Some(h);
    }

    fn planung_beenden(&self) {
        if let Some(h) = self.planung.lock().unwrap_or_else(PoisonError::into_inner).take() {
            h.abort();
        }
    }

    /// Eine Runde im Hintergrund: Soll die Werkstatt von selbst suchen und ist die Prüfung fällig,
    /// prüft sie. Vor der Zustimmung zu den geltenden Rechtstexten geht keine Anfrage hinaus: Erst
    /// dort steht, wer dabei die IP-Adresse sieht. Läuft gerade eine Prüfung vom Knopf, wartet sie bis
    /// zur nächsten Runde.
    async fn updates_im_hintergrund(&self) {
        let zugestimmt = self.einstellungen.lock().await.zugestimmt();
        let (e, id) = self.updates_einstellung().await;
        if !zugestimmt || !e.von_selbst() || !self.updates.faellig() {
            return;
        }
        if let Err(f) = self.updates.pruefen(&e, id).await {
            tracing::debug!("Updates: Prüfung im Hintergrund übersprungen: {}", f.text);
        }
    }

    /// Die Quelle und die feste Kennung, als Abschrift: Prüfen und Laden halten die Einstellungen
    /// nicht fest, solange sie im Netz warten.
    async fn updates_einstellung(&self) -> (updates::Einstellung, Option<uuid::Uuid>) {
        let e = self.einstellungen.lock().await;
        (e.updates.clone(), e.id())
    }

    /// Fassung, Quelle, letzte Prüfung, ein gefundenes Update und ein geladenes Paket. Nie mit dem
    /// Passwort.
    pub async fn updates_stand(&self) -> Value {
        let (e, _) = self.updates_einstellung().await;
        self.updates.stand_json(&e)
    }

    /// Setzt die Quelle der Updates. Ein Passwort geht in den Schlüsselbund (Konto
    /// `<werkstatt-id>/updates-passwort`), nie in eine Datei; ein leeres lässt das bisherige.
    pub async fn updates_einstellen(&self, eingabe: updates::Eingabe) -> Ergebnis<Value> {
        let mut e = self.einstellungen.lock().await;
        let (quelle, passwort) = updates::eingabe_pruefen(&e.updates, eingabe)?;
        let mut neu = e.clone();
        neu.updates = quelle;
        let mut neues_konto = None;
        let passwort_neu = match passwort {
            updates::Passwort::Behalten => false,
            updates::Passwort::Setzen(p) => {
                let id = match e.id() {
                    Some(id) => id,
                    None => {
                        let id = uuid::Uuid::new_v4();
                        neu.id = Some(id.to_string());
                        neues_konto = Some(id);
                        id
                    }
                };
                self.schluesselbund.setzen(id, updates::PASSWORT, p).await?;
                true
            }
            updates::Passwort::Entfernen => {
                if let Some(id) = e.id() {
                    self.schluesselbund.entfernen(id, updates::PASSWORT).await?;
                }
                e.updates.passwort
            }
        };
        if let Err(f) = neu.speichern(&self.wurzel) {
            // Eine Kennung, die nicht in werkstatt.json steht, findet niemand mehr.
            if let Some(id) = neues_konto {
                let _ = self.schluesselbund.entfernen(id, updates::PASSWORT).await;
            }
            return Err(f);
        }
        let geaendert = passwort_neu || e.updates.adresse != neu.updates.adresse || e.updates.benutzer != neu.updates.benutzer;
        *e = neu;
        let quelle = e.updates.clone();
        drop(e);
        if geaendert {
            self.updates.quelle_geaendert();
            tracing::info!("Updates: Quelle geändert ({})", if quelle.adresse.is_some() { "eigene" } else { "GitHub" });
        }
        Ok(self.updates.stand_json(&quelle))
    }

    /// „Von selbst nach Updates suchen“ ein- oder ausschalten. „Jetzt prüfen“ geht in beiden Fällen.
    pub async fn updates_von_selbst_setzen(&self, an: bool) -> Ergebnis<Value> {
        let mut e = self.einstellungen.lock().await;
        let mut neu = e.clone();
        neu.updates.nur_von_hand = !an;
        neu.speichern(&self.wurzel)?;
        *e = neu;
        Ok(self.updates.stand_json(&e.updates))
    }

    /// Prüft jetzt (Knopf „Jetzt prüfen“). Auch eine Ablehnung ist ein Ergebnis und steht im
    /// Stand; ein Fehler kommt nur, wenn schon etwas läuft.
    pub async fn updates_pruefen(&self) -> Ergebnis<Value> {
        let (e, id) = self.updates_einstellung().await;
        self.updates.pruefen(&e, id).await?;
        Ok(self.updates.stand_json(&e))
    }

    /// Lädt das Paket des gefundenen Updates und prüft es (Knopf „Laden“).
    pub async fn updates_laden(&self) -> Ergebnis<Value> {
        let (e, id) = self.updates_einstellung().await;
        self.updates.laden(&e, id).await?;
        Ok(self.updates.stand_json(&e))
    }

    /// Startet unter Windows das geprüfte Installationsprogramm und beendet Publisher.
    pub async fn updates_installieren(&self) -> Ergebnis<Value> {
        let h = self.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
        self.updates.installieren(h).await
    }
}

/// Räumt beim Start weg, was ein Absturz mitten in einem Vorgang liegen ließ: die Arbeitsordner von
/// „Wiederherstellen“ (`websites/.wiederherstellen-*`) und „Zurücksetzen“
/// (`<website>/.zuruecksetzen-*`) mit einer entschlüsselten Datenbank und den Schlüsseln darin,
/// beiseitegelegte Dateien (`<website>/.alt-*`) und die Arbeitsdatei der Notfallsicherung
/// (`<website>/.notfall`). Das geschieht nur unter der Sperre der Werkstatt (kein Vorgang läuft),
/// nur für Namen, wie die Werkstatt sie selbst vergibt, und nie durch eine Verknüpfung hindurch:
/// Eine Verknüpfung mit einem solchen Namen bleibt liegen, ebenso alles, was weder Ordner noch
/// Datei ist. Was ein abgebrochenes Zurücksetzen schon beiseitegelegt hatte, steckt in der
/// Sicherung „vor einem riskanten Schritt“, die vor dem Ersetzen entstand.
fn reste_aufraeumen(websites: &Path) {
    let hex = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let namen = |o: &Path| -> Vec<(String, PathBuf)> {
        std::fs::read_dir(o).map(|d| d.filter_map(Result::ok).filter_map(|e| Some((e.file_name().into_string().ok()?, e.path()))).collect()).unwrap_or_default()
    };
    let entfernen = |p: &Path| {
        let r = match std::fs::symlink_metadata(p) {
            // `remove_dir_all` folgt keiner Verknüpfung im Ordner; es entfernt nur die Verknüpfung.
            Ok(m) if m.file_type().is_dir() => std::fs::remove_dir_all(p),
            Ok(m) if m.file_type().is_file() => std::fs::remove_file(p),
            _ => return,
        };
        match r {
            Ok(()) => tracing::info!("Werkstatt: Rest eines abgebrochenen Vorgangs entfernt ({})", p.display()),
            Err(f) => tracing::warn!("Werkstatt: Rest eines abgebrochenen Vorgangs nicht entfernt ({}): {f}", p.display()),
        }
    };
    for (n, p) in namen(websites) {
        if n.strip_prefix(".wiederherstellen-").is_some_and(|r| hex(r, 32)) {
            entfernen(&p);
            continue;
        }
        if !kennung_gueltig(&n) || !std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_dir()) {
            continue;
        }
        for (m, q) in namen(&p) {
            let unser = m == ".notfall"
                || m.strip_prefix(".zuruecksetzen-").is_some_and(|r| hex(r, 32))
                || m.strip_prefix(".alt-").and_then(|r| r.split_once('-')).is_some_and(|(marke, rest)| hex(marke, 12) && !rest.is_empty());
            if unser {
                entfernen(&q);
            }
        }
    }
}

/// Nimmt die Sperre der Werkstatt in `wurzel` ([`SPERRE`]). Hält ein anderer Prozess sie, endet
/// das mit 409 `werkstatt_laeuft`.
fn sperre_nehmen(wurzel: &Path) -> Ergebnis<std::fs::File> {
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(wurzel.join(SPERRE))?;
    match f.try_lock() {
        Ok(()) => Ok(f),
        Err(std::fs::TryLockError::WouldBlock) => Err(Fehler::neu(StatusCode::CONFLICT, "werkstatt_laeuft", "Publisher läuft auf diesem Rechner schon.")),
        Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
    }
}

/// Nimmt die Sperre in einem gewählten Ordner für die Daten; hält sie ein anderer Publisher, endet
/// das mit 409 `datenordner_belegt`.
fn datenordner_sperren(o: &Path) -> Ergebnis<std::fs::File> {
    sperre_nehmen(o).map_err(|f| {
        if f.code == "werkstatt_laeuft" {
            Fehler::neu(StatusCode::CONFLICT, "datenordner_belegt", "Mit diesem Ordner arbeitet gerade ein anderes Publisher. Wähle einen anderen.").mit_details(json!({ "feld": "datenordner" }))
        } else {
            f
        }
    })
}

/// Liegt `p` auf einem Netzlaufwerk? Nur unter Windows erkennbar (UNC-Pfad oder verbundenes
/// Laufwerk); anderswo nein.
fn auf_netzlaufwerk(p: &Path) -> bool {
    #[cfg(windows)]
    {
        crate::system::auf_netzlaufwerk(p)
    }
    #[cfg(not(windows))]
    {
        let _ = p;
        false
    }
}

/// Läuft Publisher schon (die Sperre hält ein anderer Prozess): Das zweite Fenster zeigt nur
/// diesen Satz, in der Sprache aus `werkstatt.json`, und öffnet keine Website.
pub fn laeuft_schon_app(wurzel: &Path) -> Router {
    let sprache = std::fs::read(wurzel.join(DATEI))
        .ok()
        .and_then(|roh| serde_json::from_slice::<Value>(&roh).ok())
        .and_then(|v| v.get("sprache").and_then(Value::as_str).map(str::to_string))
        .filter(|s| betrieb::SPRACHEN.contains(&s.as_str()))
        .unwrap_or_else(|| "de".into());
    let (titel, text) = match sprache.as_str() {
        "en" => ("Publisher is already running", "Publisher is already open on this computer, perhaps in the background (icon in the notification area). It does not start a second time; you can close this window."),
        "fr" => ("Publisher est déjà ouvert", "Publisher est déjà ouvert sur cet ordinateur, peut-être en arrière-plan (icône dans la zone de notification). Il ne démarre pas une deuxième fois ; vous pouvez fermer cette fenêtre."),
        "es" => ("Publisher ya está abierto", "Publisher ya está abierto en este ordenador, quizá en segundo plano (icono en el área de notificación). No se inicia una segunda vez; puedes cerrar esta ventana."),
        _ => ("Publisher läuft schon", "Publisher ist auf diesem Rechner schon geöffnet, vielleicht im Hintergrund (Symbol im Infobereich). Ein zweites Mal startet es nicht; dieses Fenster kannst du schließen."),
    };
    let html = format!("<!DOCTYPE html>\n<html lang=\"{sprache}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>Publisher</title>\n</head>\n<body>\n<main>\n<h1>{titel}</h1>\n<p>{text}</p>\n</main>\n</body>\n</html>\n");
    Router::new()
        .fallback(move || {
            let html = html.clone();
            async move { (StatusCode::OK, [(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"))], html) }
        })
        .layer(axum::middleware::map_response(web::sicherheitskoepfe))
}

/// Hält die Hintergrundaufgaben an und schließt die Datenbank. Laufende Anfragen und
/// Transaktionen enden vorher; danach schlägt jede weitere fehl.
async fn schliessen(o: &Offen) {
    let h = o.hintergrund.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(h) = h {
        h.abort();
        let _ = h.await;
    }
    if tokio::time::timeout(Duration::from_secs(10), o.z.db.close()).await.is_err() {
        tracing::warn!("Werkstatt: Die Datenbank der Website {} schloss nicht innerhalb von 10 Sekunden.", o.kennung);
    }
}

/// Entschlüsselt und packt eine Sicherung nach `arbeit` aus (neben der Laufzeit).
/// Entschlüsselt, packt aus und prüft die Signatur (`sicherung::entschluesseln_und_entpacken`),
/// dann die Datenbank (`PRAGMA quick_check`). Erst danach darf etwas ersetzt werden.
async fn auspacken(datei: PathBuf, schluessel: Zeroizing<String>, arbeit: PathBuf) -> Ergebnis<sicherung::Entpackt> {
    let db = arbeit.join(sicherung::DATENBANK_IM_ARCHIV);
    let mut e = tokio::task::spawn_blocking(move || sicherung::entschluesseln_und_entpacken(&datei, &schluessel, &arbeit))
        .await
        .map_err(|_| Fehler::intern("Das Auspacken der Sicherung wurde abgebrochen."))??;
    sicherung::datenbank_pruefen(&mut e, &db).await?;
    Ok(e)
}

/// Nach dem Zurücksetzen oder Wiederherstellen: Was auf dem Webspace liegt, ist ungewiss. Die
/// Werkstatt vergisst die Liste der hochgeladenen Dateien, die Abgleiche und welche Ausgabe oben
/// liegt; der nächste Lauf vergleicht neu. Dazu ein Eintrag im Protokoll mit der Sicherung.
async fn nach_wiederherstellung(z: &Status, sicherung: &str, name: &str) -> Ergebnis<()> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    sqlx::query("DELETE FROM webspace_dateien").execute(&mut *tx).await?;
    crate::schaufenster::abgleich::vergessen(&mut tx).await?;
    tx.commit().await?;
    let ausgabe = z.konfig.daten.join(crate::statik::AUSGABE);
    for zeiger in [crate::statik::HOCHGELADEN, crate::statik::IM_HOCHLADEN] {
        let _ = std::fs::remove_file(ausgabe.join(zeiger));
    }
    crate::protokoll::eintragen(&z.db, "werkstatt", name, Some(sicherung.to_string()), None, None).await
}

/// Die feste Kennung und der Name einer Website aus einer geschlossenen Datenbank, über eine
/// kurze Verbindung, die nichts anlegt und nichts schreibt.
async fn geschlossen_lesen(datei: &Path) -> Ergebnis<(Option<uuid::Uuid>, Option<String>)> {
    use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
    use sqlx::Connection;
    let optionen = SqliteConnectOptions::new().filename(datei).create_if_missing(false).busy_timeout(Duration::from_secs(2));
    let mut c = SqliteConnection::connect_with(&optionen).await?;
    let wert: Result<Option<Value>, sqlx::Error> = sqlx::query_scalar("SELECT wert FROM einstellungen WHERE schluessel = $1").bind(EINSTELLUNG_WEBSITE).fetch_optional(&mut c).await;
    let name: Option<Option<String>> = sqlx::query_scalar("SELECT name FROM website WHERE id = 1").fetch_optional(&mut c).await.ok().flatten();
    let _ = c.close().await;
    let id = wert?.as_ref().and_then(|w| w.get("id")).and_then(Value::as_str).and_then(|s| uuid::Uuid::parse_str(s).ok());
    Ok((id, name.flatten().filter(|n| !n.trim().is_empty())))
}

/// Die Angaben von Schritt 1 aus den Argumenten eines Befehls ([`Grundeinrichtung`]).
fn grundeinrichtung_aus(a: &Value) -> Ergebnis<Grundeinrichtung> {
    serde_json::from_value(a.clone()).map_err(|_| Fehler::ungueltig("Die Angaben der Einrichtung haben nicht die erwartete Form ({sprache, name?, anrede?, datenordner?, zustimmung})."))
}

/// Nimmt ein Geheimnis aus den Argumenten (es bleibt dort leer zurück) in einen Speicher, der
/// beim Verwerfen überschrieben wird.
fn geheimnis(a: &mut Value, name: &str) -> Ergebnis<Zeroizing<String>> {
    match a.get_mut(name) {
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(Zeroizing::new(std::mem::take(s))),
        _ => Err(Fehler::ungueltig("Bitte gib den Wiederherstellungsschlüssel ein.").mit_details(json!({ "feld": name }))),
    }
}

fn sprache_pruefen(sprache: &str) -> Ergebnis<()> {
    if betrieb::SPRACHEN.contains(&sprache) {
        Ok(())
    } else {
        Err(Fehler::ungueltig("Diese Sprache gibt es nicht (de, en, fr, es).").mit_details(json!({ "feld": "sprache" })))
    }
}

/// Der Name der Person: ohne Leerraum am Rand, höchstens [`NAME_MAX`] Zeichen, keine Steuerzeichen.
/// Leer heißt: kein Name.
fn name_pruefen(name: &str) -> Ergebnis<Option<String>> {
    let feld = |t: &str| Fehler::ungueltig(t).mit_details(json!({ "feld": "name" }));
    let n = name.trim();
    if n.chars().count() > NAME_MAX {
        return Err(feld("Der Name ist zu lang (höchstens 80 Zeichen)."));
    }
    if n.chars().any(char::is_control) {
        return Err(feld("Der Name enthält Steuerzeichen."));
    }
    Ok((!n.is_empty()).then(|| n.to_string()))
}

fn anrede_pruefen(anrede: &str) -> Ergebnis<String> {
    if ANREDEN.contains(&anrede) {
        Ok(anrede.into())
    } else {
        Err(Fehler::ungueltig("Die Anrede ist „du“ oder „sie“.").mit_details(json!({ "feld": "anrede" })))
    }
}

/// 409 `zustimmung_fehlt`: Ohne Zustimmung zu den geltenden Rechtstexten richtet sich die
/// Werkstatt nicht ein, weder neu noch aus einer Sicherung.
fn zustimmung_fehlt() -> Fehler {
    Fehler::neu(StatusCode::CONFLICT, "zustimmung_fehlt", "Stimme zuerst den Nutzungsbedingungen zu (Einrichtung, Schritt 1).").mit_details(json!({ "feld": "zustimmung" }))
}

/// Gibt es `p` als Ordner (keine Verknüpfung)?
fn ordner_da(p: &Path) -> bool { std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_dir()) }

/// Kann Publisher im Ordner `p` eine Datei anlegen, beschreiben und wieder entfernen? Die eine
/// Schreibprobe für gewählte Ordner (Daten, Sicherungen) und für die Diagnose. Die Probedatei
/// `.publisher-probe-<Zufall>` entsteht nur neu (nie über etwas Vorhandenes) und bleibt nicht liegen.
pub(crate) fn ordner_beschreibbar(p: &Path) -> bool {
    let probe = p.join(format!(".publisher-probe-{}", uuid::Uuid::new_v4().simple()));
    let geschrieben = std::fs::OpenOptions::new().write(true).create_new(true).open(&probe).and_then(|mut f| std::io::Write::write_all(&mut f, b"probe"));
    let entfernt = std::fs::remove_file(&probe);
    geschrieben.is_ok() && entfernt.is_ok()
}

/// Liegt `p` in einem Ordner, den ein Cloud-Dienst abgleicht? Erkannt werden OneDrive (auch über
/// die Umgebungsvariablen, die Windows dafür setzt, und für die Ordner Dokumente und Desktop, wenn
/// OneDrive sie sichert), Dropbox, Google Drive, iCloud Drive, Nextcloud, ownCloud und pCloud an
/// ihren üblichen Ordnernamen. Eine geöffnete SQLite-Datei verträgt keinen Abgleich (UMBAU.md E20).
fn im_cloud_ordner(p: &Path) -> bool {
    let klein = |s: &std::ffi::OsStr| s.to_string_lossy().to_lowercase();
    for v in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Some(o) = std::env::var_os(v).filter(|o| !o.is_empty()) {
            let basis: Vec<String> = Path::new(&o).components().map(|c| klein(c.as_os_str())).collect();
            let pfad: Vec<String> = p.components().map(|c| klein(c.as_os_str())).collect();
            if !basis.is_empty() && pfad.starts_with(&basis) {
                return true;
            }
        }
    }
    p.components().any(|c| {
        let n = klein(c.as_os_str());
        matches!(n.as_str(), "onedrive" | "dropbox" | "google drive" | "googledrive" | "my drive" | "icloud drive" | "iclouddrive" | "mobile documents" | "cloudstorage" | "nextcloud" | "owncloud" | "pcloud drive")
            || n.starts_with("onedrive - ")
            || n.starts_with("dropbox (")
    })
}
/// Ist der Ordner leer (bis auf Dateien, die das System selbst anlegt) oder schon ein Ordner für die
/// Daten von Publisher (mit `websites/`)?
fn leer_oder_publisher(p: &Path) -> std::io::Result<bool> {
    let mut leer = true;
    for eintrag in std::fs::read_dir(p)? {
        let eintrag = eintrag?;
        let name = eintrag.file_name().to_string_lossy().to_lowercase();
        if name == WEBSITES && ordner_da(&eintrag.path()) {
            return Ok(true);
        }
        if !matches!(name.as_str(), "desktop.ini" | "thumbs.db" | ".ds_store" | ".localized") {
            leer = false;
        }
    }
    Ok(leer)
}

/// Prüft einen Ordner für die Daten und legt ihn an, wenn es ihn noch nicht gibt (nur ihn, nicht
/// seine Eltern). Er braucht einen vollständigen Pfad ohne „.“ und „..“, ist kein ganzes Laufwerk,
/// keine Verknüpfung, nicht auf einem Netzlaufwerk und nicht in einem Cloud-Ordner, nicht in der Wurzel und nicht über ihr, leer
/// oder schon ein Ordner für die Daten, beschreibbar, und er nimmt Rechte nur für den eigenen
/// Benutzer an ([`crate::rechte::gewaehlter_ordner`]). Liefert den Pfad.
fn datenordner_pruefen(pfad: &str, wurzel: &Path) -> Ergebnis<PathBuf> {
    let feld = |t: &str| Fehler::ungueltig(t).mit_details(json!({ "feld": "datenordner" }));
    let p = PathBuf::from(pfad.trim());
    if pfad.trim().is_empty() || !p.is_absolute() {
        return Err(feld("Gib den Ordner mit seinem vollständigen Pfad an."));
    }
    if p.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::CurDir)) {
        return Err(feld("Gib den Pfad ohne „.“ und „..“ an."));
    }
    if p.parent().is_none() {
        return Err(feld("Wähle einen Ordner, nicht ein ganzes Laufwerk."));
    }
    if auf_netzlaufwerk(&p) {
        return Err(feld("Dieser Ordner liegt auf einem Netzlaufwerk. Dort verträgt die geöffnete Datenbank Abbrüche nicht, und deine Daten blieben nicht nur auf diesem Rechner. Wähle einen Ordner auf diesem Rechner."));
    }
    if im_cloud_ordner(&p) {
        return Err(feld("Dieser Ordner wird mit einem Cloud-Dienst abgeglichen (etwa OneDrive, Dropbox oder iCloud). Das verträgt die geöffnete Datenbank nicht, und deine Daten blieben nicht nur auf diesem Rechner. Wähle einen Ordner außerhalb."));
    }
    let w = std::fs::canonicalize(wurzel)?;
    let innen = |echt: &Path| echt.starts_with(&w) || w.starts_with(echt);
    let neu = match std::fs::symlink_metadata(&p) {
        Ok(m) if m.file_type().is_symlink() => return Err(feld("Das ist eine Verknüpfung. Wähle den Ordner, auf den sie zeigt.")),
        Ok(m) if m.is_dir() => {
            if innen(&std::fs::canonicalize(&p)?) {
                return Err(feld("Wähle einen Ordner außerhalb des Programmordners von Publisher."));
            }
            if !leer_oder_publisher(&p)? {
                return Err(feld("In diesem Ordner liegen schon andere Dateien. Wähle einen leeren Ordner oder lege darin einen neuen an, etwa „Publisher“."));
            }
            false
        }
        Ok(_) => return Err(feld("Das ist kein Ordner.")),
        Err(_) => {
            let eltern = p.parent().unwrap_or(&p);
            if !ordner_da(eltern) {
                return Err(feld("Den übergeordneten Ordner gibt es nicht. Lege ihn an oder schließe das Laufwerk an."));
            }
            let name = p.file_name().ok_or_else(|| feld("Gib den Ordner mit seinem vollständigen Pfad an."))?;
            if innen(&std::fs::canonicalize(eltern)?.join(name)) {
                return Err(feld("Wähle einen Ordner außerhalb des Programmordners von Publisher."));
            }
            crate::rechte::ordner_neu(&p).map_err(|f| {
                tracing::warn!("Werkstatt: Ordner für die Daten {} nicht angelegt: {f}", p.display());
                feld("Diesen Ordner konnte Publisher nicht anlegen. Prüfe die Rechte oder wähle einen anderen.")
            })?;
            true
        }
    };
    let weg = |f: Fehler| {
        if neu {
            let _ = std::fs::remove_dir(&p);
        }
        f
    };
    if !ordner_beschreibbar(&p) {
        return Err(weg(feld("In diesen Ordner kann Publisher nicht schreiben. Prüfe die Rechte oder wähle einen anderen.")));
    }
    if let Err(f) = crate::rechte::gewaehlter_ordner(&p) {
        tracing::warn!("Werkstatt: Rechte für den Ordner der Daten {} nicht gesetzt: {f}", p.display());
        return Err(weg(feld("Diesen Ordner kann Publisher nicht nur für dich sperren; das Laufwerk kennt vermutlich keine Zugriffsrechte (etwa ein USB-Stick mit FAT oder exFAT). Wähle einen Ordner auf einem anderen Laufwerk.")));
    }
    Ok(p)
}

/// Für die Wahl im Dialog: Ist der gewählte Ordner weder leer noch schon ein Ordner für die Daten,
/// schlägt die Werkstatt einen neuen Ordner „Publisher“ darin vor. Gibt es den schon (mit anderem
/// Inhalt), bleibt es beim gewählten; die Prüfung sagt dann, was nicht passt.
fn datenordner_vorschlag(gewaehlt: PathBuf) -> PathBuf {
    if !ordner_da(&gewaehlt) || leer_oder_publisher(&gewaehlt).unwrap_or(true) {
        return gewaehlt;
    }
    let darin = gewaehlt.join("Publisher");
    if std::fs::symlink_metadata(&darin).is_err() || (ordner_da(&darin) && leer_oder_publisher(&darin).unwrap_or(false)) {
        darin
    } else {
        gewaehlt
    }
}

/// Die erste Website, wenn die Einrichtung keine nennt: in der Sprache der Oberfläche, mit dem
/// Namen der Person oder einem allgemeinen. Alles Weitere stellt der Betreiber später unter
/// Website › Angaben ein.
fn erste_website(sprache: &str, name: Option<&str>) -> NeueWebsite {
    let allgemein = match sprache {
        "en" => "My website",
        "fr" => "Mon site web",
        "es" => "Mi sitio web",
        _ => "Meine Website",
    };
    NeueWebsite { name: name.unwrap_or(allgemein).into(), adresse: None, sprache: Some(sprache.into()), theme: None, seiten: None }
}

/// Die ersten Schritte einer neuen Website: feste Kennung, Grunddaten und erste Seiten, Theme,
/// Empfänger der Sicherung, Eintrag im Protokoll. Die Kennung kommt zuerst: Die erste
/// Veröffentlichung baut schon die statische Website, und die braucht sie (Schlüsselbund).
async fn grundlegen(z: &Status, name: &str, sprache: &str, adresse: Option<&str>, theme: &str, empfaenger: &str, seiten: bool) -> Ergebnis<()> {
    crate::db::einstellung_setzen(&z.db, EINSTELLUNG_WEBSITE, &json!({ "id": uuid::Uuid::new_v4() })).await?;
    website::grundeinstellungen(z, name, sprache, adresse, None, seiten).await?;
    if theme != website::themes::STANDARD_THEME {
        let b = Befehl { name: "website_theme_setzen".into(), argumente: json!({ "theme": theme }) };
        crate::befehle::ausfuehren(&Kontext::neu(z.clone(), None), &b).await?;
    }
    betrieb::empfaenger_setzen(z, empfaenger).await?;
    crate::protokoll::eintragen(&z.db, "werkstatt", "website_anlegen", None, None, None).await
}

/// Name, Adresse und Sprache einer Website.
type Grunddaten = (String, String, String);
type GrunddatenRoh = (Option<String>, Option<String>, Option<String>);

const GRUNDDATEN: &str = "SELECT name, adresse, sprache FROM website WHERE id = 1";

fn grunddaten_aus((n, a, s): GrunddatenRoh) -> Grunddaten { (n.unwrap_or_default(), a.unwrap_or_default(), s.unwrap_or_default()) }

async fn grunddaten(db: &crate::db::Pool) -> Ergebnis<Grunddaten> {
    let roh: GrunddatenRoh = sqlx::query_as(GRUNDDATEN).fetch_one(db).await?;
    Ok(grunddaten_aus(roh))
}

/// Name, Adresse und Sprache einer geschlossenen Website, über eine kurze Verbindung, die nichts
/// anlegt und nichts schreibt.
async fn grunddaten_geschlossen(datei: &Path) -> Ergebnis<Grunddaten> {
    use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
    use sqlx::Connection;
    let optionen = SqliteConnectOptions::new().filename(datei).create_if_missing(false).busy_timeout(Duration::from_secs(2));
    let mut c = SqliteConnection::connect_with(&optionen).await?;
    let r: Result<GrunddatenRoh, sqlx::Error> = sqlx::query_as(GRUNDDATEN).fetch_one(&mut c).await;
    let _ = c.close().await;
    Ok(grunddaten_aus(r?))
}

// ------------------------------------------------------------ Router

/// Der Router der Werkstatt: `/api/werkstatt`, sonst die geöffnete Website (oder ohne Website
/// die Oberfläche).
pub fn app(w: Arc<Werkstatt>) -> Router {
    let csp = HeaderValue::from_str(&w.herkunft.csp_oberflaeche()).unwrap_or(HeaderValue::from_static(web::CSP_OBERFLAECHE));
    Router::new()
        .route("/api/werkstatt", post(befehl))
        .fallback(weiter)
        .layer(axum::middleware::map_response(web::sicherheitskoepfe))
        .layer(axum::middleware::map_response(move |r: Response| richtlinie_mit_vorschau(r, csp.clone())))
        .with_state(w)
}

/// Die Oberfläche darf die Vorschau in einem Rahmen zeigen (`Herkunft::csp_oberflaeche`). Nur
/// die feste Richtlinie der Oberfläche wird ersetzt; wer eine eigene setzt, behält sie.
async fn richtlinie_mit_vorschau(mut r: Response, csp: HeaderValue) -> Response {
    let h = r.headers_mut();
    if h.get(header::CONTENT_SECURITY_POLICY).is_some_and(|v| v.as_bytes() == web::CSP_OBERFLAECHE.as_bytes()) {
        h.insert(header::CONTENT_SECURITY_POLICY, csp);
    }
    r
}

/// Der Router der Vorschau (eigene Herkunft, docs/SICHERHEIT.md 10): die geöffnete Website
/// ([`website::vorschau_app`]), ohne Website ein Hinweis. Er kennt weder `/api` noch `/admin`.
pub fn vorschau_app(w: Arc<Werkstatt>) -> Router {
    Router::new().fallback(vorschau_weiter).with_state(w)
}

async fn vorschau_weiter(State(w): State<Arc<Werkstatt>>, anfrage: Request) -> Response {
    let router = w.offen().map(|o| o.vorschau.clone()).unwrap_or_else(|| w.leer_vorschau.clone());
    match router.oneshot(anfrage).await {
        Ok(r) => r,
        Err(nie) => match nie {},
    }
}

/// Führt einen Befehl der Werkstatt aus. Er gehört ihr: Ein Geheimnis darin (der
/// Wiederherstellungsschlüssel) wird herausgenommen und nach Gebrauch überschrieben.
pub async fn ausfuehren(w: &Werkstatt, mut b: Befehl) -> Ergebnis<Value> {
    if let Some(r) = vom_webspace::ausfuehren(w, &b.name, &mut b.argumente).await {
        return r;
    }
    let a = &b.argumente;
    match b.name.as_str() {
        "werkstatt_stand" => w.stand().await,
        "werkstatt_einrichten" => {
            let sprache: String = arg(a, "sprache")?;
            let website: Option<NeueWebsite> = arg_opt(a, "website")?;
            // Bringt der Aufruf Schritt 1 mit (`zustimmung`), geschieht er hier mit.
            let grund = if a.get("zustimmung").is_some() { Some(grundeinrichtung_aus(a)?) } else { None };
            w.einrichten(&sprache, website.as_ref(), grund.as_ref()).await
        }
        "werkstatt_grundeinrichtung" => {
            let sprache: String = arg(a, "sprache")?;
            w.grundeinrichtung(&sprache, &grundeinrichtung_aus(a)?).await?;
            w.stand().await
        }
        "werkstatt_profil_setzen" => {
            let (name, anrede): (Option<String>, Option<String>) = (arg_opt(a, "name")?, arg_opt(a, "anrede")?);
            w.profil_setzen(name.as_deref(), anrede.as_deref()).await?;
            w.stand().await
        }
        "werkstatt_sprache_setzen" => {
            let sprache: String = arg(a, "sprache")?;
            w.sprache_setzen(&sprache).await?;
            w.stand().await
        }
        "werkstatt_hintergrund_setzen" => {
            let an: bool = arg(a, "an")?;
            w.hintergrund_setzen(an).await?;
            w.stand().await
        }
        "werkstatt_website_funktion_setzen" => {
            let an: bool = arg(a, "an")?;
            let fragen = w.website_funktion_setzen(an).await?;
            let mut stand = w.stand().await?;
            stand["standardseitenOffen"] = json!(fragen);
            Ok(stand)
        }
        "werkstatt_schluessel_erneuern" => w.schluessel_erneuern().await,
        "werkstatt_schluessel_kopieren" => {
            let schluessel = geheimnis(&mut b.argumente, "schluessel")?;
            w.schluessel_kopieren(schluessel).await
        }
        "werkstatt_website_anlegen" => {
            let neu: NeueWebsite = serde_json::from_value(a.clone()).map_err(|_| Fehler::ungueltig("Die Angaben zur Website haben nicht die erwartete Form ({name, adresse?, sprache?, theme?, seiten?})."))?;
            w.website_anlegen(&neu).await?;
            w.stand().await
        }
        "werkstatt_website_oeffnen" => {
            let kennung: String = arg(a, "kennung")?;
            w.website_oeffnen(&kennung).await?;
            w.stand().await
        }
        "werkstatt_website_entfernen" => {
            let kennung: String = arg(a, "kennung")?;
            let ordner = w.website_entfernen(&kennung).await?;
            let mut s = w.stand().await?;
            s["entfernt"] = json!({ "kennung": kennung, "ordner": ordner.display().to_string() });
            Ok(s)
        }
        "werkstatt_waehlen" => {
            let art: String = arg(a, "art")?;
            Ok(json!({ "pfad": w.waehlen(&art).await?.map(|p| p.display().to_string()) }))
        }
        "werkstatt_sicherung_speichern" => {
            // Über den Dialog der Hülle, nicht als Download: Eine Sicherung kann viele GiB groß sein
            // (`huelle::sicherung_speichern`).
            let id: String = arg(a, "id")?;
            let o = w.offen().ok_or_else(keine_website)?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            let h = h.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Lade die Sicherung über den Link herunter."))?;
            crate::huelle::sicherung_speichern(h.as_ref(), &o.z, &id).await
        }
        "werkstatt_bibliothek_hinzufuegen" => {
            // Über den Dialog des Systems: Der Kern liest die Dateien selbst von der Platte, auch
            // Filme bis 2 GB, die die Web-Engine ganz im Speicher hielte (`medien::von_platte_hinzufuegen`).
            let ordner: Option<String> = arg_opt(a, "ordner")?;
            let o = w.offen().ok_or_else(keine_website)?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            let h = h.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Ziehe die Dateien in die Bibliothek."))?;
            let Some(pfade) = h.dateien_waehlen().await else {
                return Ok(json!({ "hochgeladen": null, "fehler": [] }));
            };
            crate::befehle::wert(crate::medien::von_platte_hinzufuegen(&o.z, ordner.as_deref(), &pfade).await?)
        }
        "werkstatt_bibliothek_speichern" => {
            let id: String = arg(a, "id")?;
            let o = w.offen().ok_or_else(keine_website)?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            let h = h.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Lade die Datei über den Link herunter."))?;
            crate::medien::original_speichern(h.as_ref(), &o.z, &id).await
        }
        "werkstatt_text_speichern_als" => {
            // Ein Text als Word-Dokument, gesetzt im Kern (`dokumente`), gespeichert über
            // den Dialog des Systems.
            let id: uuid::Uuid = arg(a, "id")?;
            let format: String = arg(a, "format")?;
            let seite: crate::dokumente::Seite = arg_opt(a, "seite")?.unwrap_or_default();
            let o = w.offen().ok_or_else(keine_website)?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            let h = h.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems zum Speichern."))?;
            crate::dokumente::speichern_als(h.as_ref(), &o.z, id, &format, seite).await
        }
        "werkstatt_text_pdf" => {
            // Der Druckbogen der Oberfläche als PDF, geschrieben von der Web-Engine des Fensters
            // (`huelle::text_als_pdf`): derselbe Satz wie die Seitenansicht.
            let id: uuid::Uuid = arg(a, "id")?;
            let breite: f64 = arg(a, "breiteMm")?;
            let hoehe: f64 = arg(a, "hoeheMm")?;
            let o = w.offen().ok_or_else(keine_website)?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            let h = h.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems zum Speichern."))?;
            crate::huelle::text_als_pdf(h.as_ref(), &o.z, id, breite, hoehe).await
        }
        "werkstatt_drucken" => {
            // Der Druckdialog des Systems; ohne Hülle druckt die Oberfläche selbst.
            let blatt = match (arg_opt::<f64>(a, "breiteMm")?, arg_opt::<f64>(a, "hoeheMm")?) {
                (Some(b), Some(h)) => Some((b, h)),
                _ => None,
            };
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            match h {
                Some(h) => crate::huelle::drucken(h.as_ref(), blatt),
                None => Ok(serde_json::json!({ "gedruckt": false })),
            }
        }
        "werkstatt_schliessen" => {
            // Die Antwort auf die Frage der Hülle, ob sie schließen darf; ohne Hülle gibt es keine Frage.
            let antwort = arg::<String>(a, "antwort")?;
            let antwort = crate::huelle::Schliessen::aus(&antwort).ok_or_else(|| Fehler::ungueltig("Diese Antwort gibt es nicht.").mit_details(serde_json::json!({ "feld": "antwort" })))?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            if let Some(h) = h {
                h.schliessen_antwort(antwort);
            }
            Ok(serde_json::json!({ "ok": true }))
        }
        "werkstatt_dokument_oeffnen" => {
            // Ein Dokument als neuer Text; der Pfad kommt nur aus dem Dialog des Systems.
            let o = w.offen().ok_or_else(keine_website)?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            let h = h.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems zum Öffnen."))?;
            w.dokumente.waehlen(h.as_ref(), &o.z, &o.kennung).await
        }
        "werkstatt_dokument_von_aussen" => {
            // Das nächste Dokument, das das System übergeben hat; ohne Website bleibt es vorgemerkt.
            let o = w.offen().ok_or_else(keine_website)?;
            w.dokumente.naechstes(&o.z, &o.kennung).await
        }
        "werkstatt_dokument_in_bibliothek" => {
            let o = w.offen().ok_or_else(keine_website)?;
            w.dokumente.in_bibliothek(&o.z, &o.kennung, &arg::<Vec<u64>>(a, "originale")?).await
        }
        "werkstatt_website_herunterladen" => {
            // Das Paket der Website (ZIP) über den Dialog der Hülle, wie eine Sicherung (`statik::paket`).
            let o = w.offen().ok_or_else(keine_website)?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            let h = h.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Lade das Paket über den Link herunter."))?;
            crate::statik::paket::speichern_mit(h.as_ref(), &o.z).await
        }
        "werkstatt_website_ansehen" => {
            // Die geprüfte Adresse im Browser des Systems, nie eine aus der Oberfläche (docs/SICHERHEIT.md 10).
            let o = w.offen().ok_or_else(keine_website)?;
            o.z.website_noetig()?;
            let adresse = crate::schaufenster::webspace::oeffentliche_adresse(&o.z).await?;
            let h = w.huelle.read().unwrap_or_else(PoisonError::into_inner).clone();
            if !h.is_some_and(|h| h.im_browser_oeffnen(&adresse)) {
                return Err(Fehler::neu(StatusCode::CONFLICT, "nicht_verfuegbar", "Hier öffnet Publisher keinen Browser."));
            }
            Ok(json!({ "geoeffnet": adresse }))
        }
        "werkstatt_sicherungsordner_setzen" => {
            let ordner: Option<String> = arg_opt(a, "ordner")?;
            let bisher = w.sicherungsordner_setzen(ordner.as_deref()).await?;
            let mut s = w.stand().await?;
            s["bisher"] = json!(bisher);
            Ok(s)
        }
        "werkstatt_website_zuruecksetzen" => {
            let (kennung, id): (String, String) = (arg(a, "kennung")?, arg(a, "sicherung")?);
            let schluessel = geheimnis(&mut b.argumente, "schluessel")?;
            let r = w.zuruecksetzen(&kennung, &id, schluessel).await?;
            let mut s = w.stand().await?;
            s["zurueckgesetzt"] = r;
            Ok(s)
        }
        "werkstatt_website_wiederherstellen" => {
            let (pfad, sprache): (String, Option<String>) = (arg(a, "pfad")?, arg_opt(a, "sprache")?);
            let schluessel = geheimnis(&mut b.argumente, "schluessel")?;
            let (kennung, erstellt) = w.wiederherstellen(&pfad, schluessel, sprache.as_deref()).await?;
            let mut s = w.stand().await?;
            s["wiederhergestellt"] = json!({ "kennung": kennung, "erstellt": erstellt });
            Ok(s)
        }
        "updates_stand" => Ok(w.updates_stand().await),
        "updates_einstellungen_setzen" => {
            // Die Meldung nennt nie, was ankam: Darin kann das Passwort stehen. Die Angaben ziehen
            // um statt kopiert zu werden; das Passwort steht danach nur in `Eingabe`.
            let e: updates::Eingabe = serde_json::from_value(std::mem::take(&mut b.argumente)).map_err(|_| Fehler::ungueltig("Die Angaben zu den Updates haben nicht die erwartete Form ({adresse, benutzer?, passwort?, passwortEntfernen?})."))?;
            w.updates_einstellen(e).await
        }
        "updates_von_selbst_setzen" => {
            let an = a.get("an").and_then(Value::as_bool).ok_or_else(|| Fehler::ungueltig("Es fehlt, ob Publisher von selbst nach Updates suchen soll ({an: true oder false})."))?;
            w.updates_von_selbst_setzen(an).await
        }
        "updates_pruefen" => w.updates_pruefen().await,
        "updates_laden" => w.updates_laden().await,
        "updates_installieren" => w.updates_installieren().await,
        name => Err(Fehler::unbekannt(name)),
    }
}

async fn befehl(State(w): State<Arc<Werkstatt>>, anfrage: Request) -> Response {
    let (teile, koerper) = anfrage.into_parts();
    let h = teile.headers;
    if !web::von_der_oberflaeche(&h, &teile.uri) {
        return web::nur_fuer_die_oberflaeche().into_response();
    }
    let zu_gross = || Fehler::zu_gross("Die Anfrage ist zu groß.").into_response();
    let angekuendigt = h.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
    if angekuendigt.is_some_and(|n| n > BEFEHL_GRENZE as u64) {
        return zu_gross();
    }
    let Some(bytes) = crate::befehle::koerper_lesen(koerper, BEFEHL_GRENZE).await else { return zu_gross() };
    let Ok(b) = serde_json::from_slice::<Befehl>(&bytes) else {
        return Fehler::neu(StatusCode::BAD_REQUEST, "ungueltig", "Die Anfrage ist kein gültiger Befehl ({name, argumente} als JSON).").into_response();
    };
    let mut r = match ausfuehren(&w, b).await {
        Ok(v) => Json(v).into_response(),
        Err(f) => f.into_response(),
    };
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(web::NICHT_SPEICHERN));
    r
}

/// Der Kopf, mit dem die Oberfläche sagt, für welche Website eine Anfrage gedacht ist.
pub const KOPF_WEBSITE: &str = "x-publisher-website";

/// Alles außer `/api/werkstatt`: an die geöffnete Website, sonst an den Router ohne Website.
///
/// Nennt die Anfrage eine Website (`X-Publisher-Website`) und ist inzwischen eine andere offen
/// (ein Wechsel in einem anderen Fenster, eine Anfrage, die den Wechsel überholt hat), antwortet
/// die Werkstatt mit 409 `andere_website`, statt sie an die falsche Website zu geben. Geprüft und
/// weitergereicht wird an dieselbe geöffnete Website.
async fn weiter(State(w): State<Arc<Werkstatt>>, anfrage: Request) -> Response {
    let offen = w.offen();
    if let Some(erwartet) = anfrage.headers().get(KOPF_WEBSITE) {
        if offen.as_ref().map(|o| o.kennung.as_bytes()) != Some(erwartet.as_bytes()) {
            return Fehler::neu(StatusCode::CONFLICT, "andere_website", "Inzwischen ist eine andere Website geöffnet. Lade die Oberfläche neu.").into_response();
        }
    }
    let router = offen.map(|o| o.router.clone()).unwrap_or_else(|| w.leer.clone());
    match router.oneshot(anfrage).await {
        Ok(r) => r,
        Err(nie) => match nie {},
    }
}

/// Ohne geöffnete Website: die Oberfläche (sie zeigt Einrichtung oder Liste), `/gesund`, sonst
/// 409 `keine_website` für die Schnittstelle und 404.
fn leer(oberflaeche: PathBuf) -> Router {
    Router::new()
        .route("/gesund", get(|| async { Json(json!({ "fassung": FASSUNG, "website": false })) }))
        .merge(oberflaeche::routen::<oberflaeche::Ort>())
        .fallback(ohne_website)
        .layer(axum::middleware::from_fn(nur_eigene_oberflaeche))
        .with_state(oberflaeche::Ort::neu(oberflaeche))
}

fn keine_website() -> Fehler { Fehler::neu(StatusCode::CONFLICT, "keine_website", "Es ist keine Website geöffnet. Lege eine an oder öffne eine.") }

async fn ohne_website(uri: Uri) -> Response {
    let pfad = uri.path();
    if pfad == "/" {
        return (StatusCode::FOUND, [(header::LOCATION, HeaderValue::from_static("/admin/"))]).into_response();
    }
    if pfad == "/api" || pfad.starts_with("/api/") {
        return keine_website().into_response();
    }
    (StatusCode::NOT_FOUND, "Nicht gefunden.").into_response()
}

/// Wie in [`web::app`]: Ändernde Anfragen nur mit dem Kopf der Oberfläche.
async fn nur_eigene_oberflaeche(anfrage: Request, weiter: Next) -> Response {
    let lesend = matches!(*anfrage.method(), Method::GET | Method::HEAD);
    if !lesend && !web::von_der_oberflaeche(anfrage.headers(), anfrage.uri()) {
        return web::nur_fuer_die_oberflaeche().into_response();
    }
    weiter.run(anfrage).await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Die eine Schreibprobe (gewählte Ordner und Diagnose) lässt nichts liegen.
    #[test]
    fn schreibprobe_laesst_nichts_liegen() {
        let d = tempfile::tempdir().unwrap();
        assert!(ordner_beschreibbar(d.path()));
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0);
        assert!(!ordner_beschreibbar(&d.path().join("gibt-es-nicht")));
        let datei = d.path().join("datei");
        std::fs::write(&datei, b"x").unwrap();
        assert!(!ordner_beschreibbar(&datei), "eine Datei ist kein Ordner");
    }
    use axum::body::Body;
    use http_body_util::BodyExt;

    #[test]
    fn kennungen_sind_sicher() {
        for gut in ["standard", "alex-beispiel", "a", "website-2", "com10", "lpt", "x1-y2"] {
            assert!(kennung_gueltig(gut), "{gut}");
        }
        let lang = "a".repeat(41);
        for schlecht in ["", "../x", "a/b", "a\\b", "A", "-a", "a-", "ä", "a b", ".", "..", "con", "nul", "com1", "lpt9", lang.as_str()] {
            assert!(!kennung_gueltig(schlecht), "{schlecht}");
        }
        let frei = |_: &str| false;
        assert_eq!(kennung_aus("Über mich & Co.", frei), "ueber-mich-co");
        assert_eq!(kennung_aus("  ", frei), "website");
        assert_eq!(kennung_aus("日本語", frei), "website");
        assert_eq!(kennung_aus("CON", frei), "con-website");
        assert_eq!(kennung_aus("../../etc/passwd", frei), "etc-passwd");
        let k = kennung_aus(&"Sehr langer Name ".repeat(10), frei);
        assert!(k.len() <= 34 && !k.ends_with('-'), "{k}");
        let belegt = |k: &str| ["alex", "alex-2"].contains(&k);
        assert_eq!(kennung_aus("Alex", belegt), "alex-3");
        for name in ["Ölmühle Süd", "-x-", "COM3", "a".repeat(200).as_str(), "Æsir · Œuvre", "İstanbul"] {
            let k = kennung_aus(name, |k| k.len() < 6);
            assert!(kennung_gueltig(&k), "{name} → {k}");
        }
    }

    async fn befehl_roh(w: &Arc<Werkstatt>, koerper: &str, mit_kopf: bool) -> (StatusCode, Value, axum::http::HeaderMap) {
        let mut r = axum::http::Request::post("/api/werkstatt").header(header::CONTENT_TYPE, "application/json");
        if mit_kopf {
            r = r.header("x-publisher-api", "1");
        }
        let a = app(w.clone()).oneshot(r.body(Body::from(koerper.to_string())).unwrap()).await.unwrap();
        let status = a.status();
        let koepfe = a.headers().clone();
        let bytes = a.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null), koepfe)
    }

    async fn befehl(w: &Arc<Werkstatt>, name: &str, argumente: Value) -> (StatusCode, Value) {
        assert!(BEFEHLE.iter().any(|v| v.name == name), "{name} steht in BEFEHLE");
        let (s, v, _) = befehl_roh(w, &json!({ "name": name, "argumente": argumente }).to_string(), true).await;
        (s, v)
    }

    async fn ok(w: &Arc<Werkstatt>, name: &str, argumente: Value) -> Value {
        let (s, v) = befehl(w, name, argumente).await;
        assert_eq!(s, StatusCode::OK, "{name}: {v}");
        v
    }

    async fn holen(w: &Arc<Werkstatt>, methode: Method, pfad: &str, mit_kopf: bool) -> (StatusCode, axum::http::HeaderMap, String) {
        let mut r = axum::http::Request::builder().method(methode).uri(pfad);
        if mit_kopf {
            r = r.header("x-publisher-api", "1");
        }
        let a = app(w.clone()).oneshot(r.body(Body::empty()).unwrap()).await.unwrap();
        let (s, h) = (a.status(), a.headers().clone());
        let bytes = a.into_body().collect().await.unwrap().to_bytes();
        (s, h, String::from_utf8_lossy(&bytes).to_string())
    }

    /// Wie [`holen`], aber an den Router der Vorschau.
    async fn vorschau(w: &Arc<Werkstatt>, methode: Method, pfad: &str) -> (StatusCode, axum::http::HeaderMap, String) {
        let r = axum::http::Request::builder().method(methode).uri(pfad).header("x-publisher-api", "1");
        let a = vorschau_app(w.clone()).oneshot(r.body(Body::empty()).unwrap()).await.unwrap();
        let (s, h) = (a.status(), a.headers().clone());
        let bytes = a.into_body().collect().await.unwrap().to_bytes();
        (s, h, String::from_utf8_lossy(&bytes).to_string())
    }

    async fn empfaenger(z: &Status) -> Option<String> { betrieb::sicherung_empfaenger(z).await.unwrap() }

    fn website<'a>(stand: &'a Value, kennung: &str) -> &'a Value {
        stand["websites"].as_array().unwrap().iter().find(|w| w["kennung"] == kennung).unwrap_or_else(|| panic!("{kennung} fehlt: {stand}"))
    }

    /// Im Hintergrund weiterlaufen: Vorgabe aus; die Einstellung steht in `werkstatt.json` und gilt
    /// nach dem Neustart; sie wirkt nur mit einem Symbol im Infobereich.
    #[tokio::test]
    async fn im_hintergrund_weiterlaufen() {
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((s["hintergrund"].as_bool(), s["infobereich"].as_bool(), s["hintergrundGefragt"].as_bool()), (Some(false), Some(false), Some(false)));
        assert!(!w.im_hintergrund());
        assert_eq!(befehl(&w, "werkstatt_hintergrund_setzen", json!({ "an": "ja" })).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(befehl(&w, "werkstatt_hintergrund_setzen", json!({})).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        let s = ok(&w, "werkstatt_hintergrund_setzen", json!({ "an": true })).await;
        assert_eq!((s["hintergrund"].clone(), s["hintergrundGefragt"].clone()), (json!(true), json!(true)));
        assert!(!w.im_hintergrund(), "ohne Symbol im Infobereich schließt das Fenster wie gewohnt");
        w.infobereich_setzen(true);
        assert!(w.im_hintergrund());
        assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["infobereich"], true);
        let datei: Value = serde_json::from_slice(&std::fs::read(d.path().join(DATEI)).unwrap()).unwrap();
        assert_eq!(datei["hintergrund"], true);
        w.schliessen().await;
        drop(w);

        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        assert!(!w.im_hintergrund(), "die neue Hülle meldet ihr Symbol erst noch");
        w.infobereich_setzen(true);
        assert!(w.im_hintergrund(), "die Einstellung gilt nach dem Neustart");
        ok(&w, "werkstatt_hintergrund_setzen", json!({ "an": false })).await;
        assert!(!w.im_hintergrund());
        let datei: Value = serde_json::from_slice(&std::fs::read(d.path().join(DATEI)).unwrap()).unwrap();
        assert!(datei.get("hintergrund").is_none(), "aus ist die Vorgabe und steht nicht in der Datei: {datei}");
        assert_eq!(datei["hintergrundGefragt"], true, "auch „Nein“ beantwortet die Frage: {datei}");
        w.schliessen().await;
    }

    /// Die Hülle erfährt jede neue Sprache (für das Menü im Infobereich), nur wenn sie sich ändert.
    #[tokio::test]
    async fn huelle_folgt_der_sprache() {
        struct Merken(Mutex<Vec<String>>);
        impl Huelle for Merken {
            fn beenden(&self) {}
            fn ordner_waehlen(&self) -> crate::huelle::Wahl { Box::pin(async { None }) }
            fn datei_waehlen(&self, _: &[&str]) -> crate::huelle::Wahl { Box::pin(async { None }) }
            fn sprache_geaendert(&self, s: &str) { self.0.lock().unwrap().push(s.into()); }
        }
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let h = Arc::new(Merken(Mutex::new(Vec::new())));
        w.huelle_setzen(h.clone());
        ok(&w, "werkstatt_sprache_setzen", json!({ "sprache": "fr" })).await;
        ok(&w, "werkstatt_sprache_setzen", json!({ "sprache": "fr" })).await;
        assert_eq!(befehl(&w, "werkstatt_sprache_setzen", json!({ "sprache": "xx" })).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        ok(&w, "werkstatt_sprache_setzen", json!({ "sprache": "de" })).await;
        assert_eq!(*h.0.lock().unwrap(), ["fr", "de"]);
        assert_eq!(w.sprache().await, "de");
        w.schliessen().await;
    }

    /// Die Antworten der Oberfläche auf „Darf ich schließen?“ gehen an die Hülle, andere gibt es nicht.
    #[tokio::test]
    async fn schliessen_fragt_die_oberflaeche() {
        use crate::huelle::Schliessen;
        struct Merken(Mutex<Vec<Schliessen>>);
        impl Huelle for Merken {
            fn beenden(&self) { panic!("beendet wird nur nach der Frage der Hülle") }
            fn ordner_waehlen(&self) -> crate::huelle::Wahl { Box::pin(async { None }) }
            fn datei_waehlen(&self, _: &[&str]) -> crate::huelle::Wahl { Box::pin(async { None }) }
            fn schliessen_antwort(&self, a: Schliessen) { self.0.lock().unwrap().push(a); }
        }
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        assert_eq!(ok(&w, "werkstatt_schliessen", json!({ "antwort": "ja" })).await, json!({ "ok": true }), "ohne Hülle geschieht nichts");
        let h = Arc::new(Merken(Mutex::new(Vec::new())));
        w.huelle_setzen(h.clone());
        for a in ["angekommen", "fragt", "nein", "ja"] {
            ok(&w, "werkstatt_schliessen", json!({ "antwort": a })).await;
        }
        for falsch in [json!({ "antwort": "sofort" }), json!({ "antwort": "" }), json!({})] {
            assert_eq!(befehl(&w, "werkstatt_schliessen", falsch.clone()).await.0, StatusCode::UNPROCESSABLE_ENTITY, "{falsch}");
        }
        assert_eq!(*h.0.lock().unwrap(), [Schliessen::Angekommen, Schliessen::Fragt, Schliessen::Nein, Schliessen::Ja]);
        w.schliessen().await;
    }

    /// Den Wiederherstellungsschlüssel legt nur die Hülle in die Zwischenablage, und nur den gültigen
    /// dieser Werkstatt; ohne Hülle oder wo sie es nicht kann, kopiert die Oberfläche selbst.
    #[tokio::test]
    async fn schluessel_kopieren_nur_ueber_die_huelle() {
        /// Was die Hülle „ablegt“; `kann`: `None` wie macOS und Linux, sonst gelingt es oder nicht.
        struct Ablage(Mutex<Vec<String>>, Mutex<Option<bool>>);
        impl Huelle for Ablage {
            fn beenden(&self) {}
            fn ordner_waehlen(&self) -> crate::huelle::Wahl { Box::pin(async { None }) }
            fn datei_waehlen(&self, _: &[&str]) -> crate::huelle::Wahl { Box::pin(async { None }) }
            fn kann_geheim_kopieren(&self) -> bool { self.1.lock().unwrap().is_some() }
            fn geheim_kopieren(&self, text: &str) -> Option<std::io::Result<()>> {
                let kann = (*self.1.lock().unwrap())?;
                if !kann {
                    return Some(Err(std::io::Error::other("belegt")));
                }
                self.0.lock().unwrap().push(text.into());
                Some(Ok(()))
            }
        }
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let (fremd, _) = sicherung::schluessel_erzeugen();
        let (st, v) = befehl(&w, "werkstatt_schluessel_kopieren", json!({ "schluessel": fremd.as_str() })).await;
        assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_eingerichtet")), "{v}");
        let r = ok(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": true, "website": { "name": "Alex Beispiel" } })).await;
        let geheim = r["wiederherstellungsschluessel"].as_str().unwrap().to_string();

        // Ohne Hülle (Prüfserver): nicht hier; ein anderer Schlüssel oder keiner gilt nirgends.
        let ablage = |s: Value| s["ablageOhneVerlauf"].as_bool();
        assert_eq!(ablage(ok(&w, "werkstatt_stand", json!({})).await), Some(false));
        let (st, v) = befehl(&w, "werkstatt_schluessel_kopieren", json!({ "schluessel": geheim })).await;
        assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_verfuegbar")), "{v}");
        // Auch nicht der eigene mit Text darum oder in kleinen Buchstaben: Abgelegt würde sonst mehr
        // als der Schlüssel.
        let falsch = [
            json!({ "schluessel": fremd.as_str() }),
            json!({ "schluessel": "irgendein Text" }),
            json!({ "schluessel": format!("Text davor\n{geheim}\nText danach") }),
            json!({ "schluessel": format!("# Kommentar\n{geheim}") }),
            json!({ "schluessel": geheim.to_lowercase() }),
            json!({}),
        ];
        for falsch in falsch {
            let (st, v) = befehl(&w, "werkstatt_schluessel_kopieren", falsch.clone()).await;
            assert_eq!((st, v["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("schluessel")), "{falsch}: {v}");
        }

        let h = Arc::new(Ablage(Mutex::new(Vec::new()), Mutex::new(None)));
        w.huelle_setzen(h.clone());
        assert_eq!(ablage(ok(&w, "werkstatt_stand", json!({})).await), Some(false), "die Hülle kann es hier nicht");
        let (st, v) = befehl(&w, "werkstatt_schluessel_kopieren", json!({ "schluessel": geheim })).await;
        assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_verfuegbar")), "die Hülle kann es hier nicht: {v}");
        *h.1.lock().unwrap() = Some(false);
        assert_eq!(ablage(ok(&w, "werkstatt_stand", json!({})).await), Some(true));
        let (st, v) = befehl(&w, "werkstatt_schluessel_kopieren", json!({ "schluessel": geheim })).await;
        assert_eq!((st, v["code"].as_str()), (StatusCode::SERVICE_UNAVAILABLE, Some("zwischenablage")), "{v}");
        *h.1.lock().unwrap() = Some(true);
        assert_eq!(ok(&w, "werkstatt_schluessel_kopieren", json!({ "schluessel": format!(" {geheim}\n") })).await, json!({ "kopiert": true }));
        let (st, _) = befehl(&w, "werkstatt_schluessel_kopieren", json!({ "schluessel": fremd.as_str() })).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "auch mit Hülle nur der eigene");
        assert_eq!(*h.0.lock().unwrap(), std::slice::from_ref(&geheim), "abgelegt ohne Leerraum, nur der eigene");

        // Nach einem neuen Schlüssel gilt der alte nicht mehr.
        let neu = ok(&w, "werkstatt_schluessel_erneuern", json!({})).await["wiederherstellungsschluessel"].as_str().unwrap().to_string();
        assert_eq!(befehl(&w, "werkstatt_schluessel_kopieren", json!({ "schluessel": geheim })).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        ok(&w, "werkstatt_schluessel_kopieren", json!({ "schluessel": neu })).await;
        assert_eq!(h.0.lock().unwrap().last(), Some(&neu));
        w.schliessen().await;
    }

    /// Ohne Website: Die Oberfläche kommt, `/api/…` antwortet 409, ändernde Anfragen brauchen den
    /// Kopf der Oberfläche, jede Antwort trägt die Sicherheitsköpfe.
    #[tokio::test]
    async fn ohne_website() {
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((s["eingerichtet"].as_bool(), s["offen"].is_null(), s["websites"].as_array().map(Vec::len)), (Some(false), true, Some(0)));
        assert_eq!(s["sprache"], "de");
        assert_eq!(s["themes"].as_array().map(Vec::len), Some(website::themes::DEFINITIONEN.len()));
        assert!(s["themes"].as_array().unwrap().iter().any(|t| t["kennung"] == s["standardTheme"]));

        let (st, h, text) = holen(&w, Method::GET, "/admin/", false).await;
        assert_eq!(st, StatusCode::OK);
        assert!(text.contains("<html"), "{text}");
        assert!(h.get(header::CONTENT_SECURITY_POLICY).is_some() && h.get("x-frame-options").is_some());
        // Die Oberfläche darf die Vorschau einbetten, sonst nichts Fremdes.
        let csp = h[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
        assert!(csp.contains(&format!("; frame-src {};", w.herkunft().vorschau)), "{csp}");
        assert_eq!(holen(&w, Method::GET, "/admin/einstellungen/sicherung", false).await.0, StatusCode::OK);
        assert_eq!(holen(&w, Method::GET, "/_entwurf/", false).await.0, StatusCode::NOT_FOUND, "der Entwurf liegt nicht in der Werkstatt");
        // Die Vorschau ohne Website: ein Hinweis, eingebettet nur in die Werkstatt; nichts außer GET.
        let (st, h, text) = vorschau(&w, Method::GET, "/_entwurf/").await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert!(text.contains("keine Website"), "{text}");
        assert_eq!(h[header::CONTENT_SECURITY_POLICY], format!("default-src 'none'; frame-ancestors {}", w.herkunft().werkstatt));
        assert_eq!(vorschau(&w, Method::POST, "/api/befehl").await.0, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(vorschau(&w, Method::GET, "/admin/").await.0, StatusCode::NOT_FOUND, "keine Oberfläche in der Vorschau");
        let (st, _, text) = holen(&w, Method::GET, "/gesund", false).await;
        assert_eq!(st, StatusCode::OK);
        assert!(text.contains("\"website\":false"), "{text}");
        assert_eq!(holen(&w, Method::GET, "/", false).await.0, StatusCode::FOUND);
        assert_eq!(holen(&w, Method::GET, "/irgendwas", false).await.0, StatusCode::NOT_FOUND);
        let (st, _, text) = holen(&w, Method::POST, "/api/befehl", true).await;
        assert_eq!(st, StatusCode::CONFLICT);
        assert!(text.contains("keine_website"), "{text}");
        assert_eq!(holen(&w, Method::POST, "/api/befehl", false).await.0, StatusCode::FORBIDDEN);
        assert_eq!(holen(&w, Method::GET, "/api/medien/x", false).await.0, StatusCode::CONFLICT);
        let r = axum::http::Request::post("/api/befehl").header("x-publisher-api", "1").header(KOPF_WEBSITE, "alex");
        let a = app(w.clone()).oneshot(r.body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(a.status(), StatusCode::CONFLICT);
        let text = String::from_utf8_lossy(&a.into_body().collect().await.unwrap().to_bytes()).to_string();
        assert!(text.contains("andere_website"), "eine Oberfläche für eine Website, die nicht mehr offen ist: {text}");

        // Eine Website anlegen geht erst nach der Einrichtung; die braucht einen Namen.
        let (st, v) = befehl(&w, "werkstatt_website_anlegen", json!({ "name": "Alex" })).await;
        assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_eingerichtet")));
        // Ohne Zustimmung aus Schritt 1 richtet sich nichts ein; abgelehnt wird vor jeder Änderung.
        let (st, v) = befehl(&w, "werkstatt_einrichten", json!({ "sprache": "de" })).await;
        assert_eq!((st, v["code"].as_str(), v["details"]["feld"].as_str()), (StatusCode::CONFLICT, Some("zustimmung_fehlt"), Some("zustimmung")), "{v}");
        let (st, v) = befehl(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": false })).await;
        assert_eq!((st, v["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("zustimmung")), "{v}");
        assert_eq!(befehl(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": "ja" })).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(befehl(&w, "werkstatt_einrichten", json!({ "sprache": "it", "zustimmung": true, "website": { "name": "Alex" } })).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(befehl(&w, "werkstatt_schluessel_erneuern", json!({})).await.0, StatusCode::CONFLICT);
        assert!(!d.path().join(DATEI).exists(), "abgelehnte Aufrufe schreiben nichts");
        assert!(w.kennungen().unwrap().is_empty());
    }

    /// Die Schnittstelle der Werkstatt: nur mit dem Kopf der Oberfläche, nur POST, kleine Körper,
    /// nur bekannte Befehle; nie zwischengespeichert.
    #[tokio::test]
    async fn schnittstelle_der_werkstatt() {
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let einrichten = json!({ "name": "werkstatt_einrichten", "argumente": { "sprache": "en", "zustimmung": true, "website": { "name": "Alex" } } }).to_string();
        let (st, _, _) = befehl_roh(&w, &einrichten, false).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert!(!d.path().join(DATEI).exists() && w.kennungen().unwrap().is_empty(), "abgewiesen, bevor etwas geschieht");
        assert_eq!(holen(&w, Method::GET, "/api/werkstatt", true).await.0, StatusCode::METHOD_NOT_ALLOWED);
        let gross = json!({ "name": "werkstatt_stand", "argumente": { "x": "y".repeat(BEFEHL_GRENZE) } }).to_string();
        assert_eq!(befehl_roh(&w, &gross, true).await.0, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(befehl_roh(&w, "kein json", true).await.0, StatusCode::BAD_REQUEST);
        let (st, v, _) = befehl_roh(&w, r#"{"name":"website_lesen","argumente":{}}"#, true).await;
        assert_eq!((st, v["code"].as_str()), (StatusCode::NOT_FOUND, Some("unbekannt")), "Befehle der Website gehen nicht über /api/werkstatt");
        let (st, _, koepfe) = befehl_roh(&w, r#"{"name":"werkstatt_stand","argumente":{}}"#, true).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(koepfe[header::CACHE_CONTROL], web::NICHT_SPEICHERN);
        assert!(koepfe.get(header::CONTENT_SECURITY_POLICY).is_some());
        let (st, _) = befehl(&w, "werkstatt_website_anlegen", json!({ "name": "Alex", "ordner": "../x" })).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "unbekannte Angaben werden abgelehnt");
    }

    /// Einrichten, mehrere Websites, Wechseln, Entfernen, neuer Schlüssel, erneut öffnen.
    /// Unter Unix sind Wurzel, `websites/`, der Ordner der Website und die Datenbank samt `-wal`
    /// und `-shm` nur für den Eigentümer, auch wenn die Wurzel vorher offener war.
    #[cfg(unix)]
    #[tokio::test]
    async fn nur_fuer_den_eigentuemer() {
        use std::os::unix::fs::PermissionsExt;
        let modus = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        let d = tempfile::tempdir().unwrap();
        let wurzel = d.path().join("werkstatt");
        std::fs::create_dir(&wurzel).unwrap();
        std::fs::set_permissions(&wurzel, std::fs::Permissions::from_mode(0o755)).unwrap();
        let w = Werkstatt::aus_repository(&wurzel, Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        ok(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": true, "website": { "name": "Alex", "adresse": "https://alex.example.org/" } })).await;
        let z = w.website().unwrap();
        sqlx::query("INSERT INTO einstellungen (schluessel, wert) VALUES ('probe.rechte', '1')").execute(&z.db).await.unwrap();
        let ordner = wurzel.join(WEBSITES).join("alex");
        for o in [&wurzel, &wurzel.join(WEBSITES), &ordner] {
            assert_eq!(modus(o), 0o700, "{}", o.display());
        }
        for n in ["", "-wal", "-shm"] {
            let p = ordner.join(format!("{}{n}", crate::konfig::DATENBANK));
            assert_eq!(modus(&p), 0o600, "{}", p.display());
        }
        w.schliessen().await;
    }

    /// Reste eines Absturzes (G7): Arbeitsordner mit entschlüsselter Datenbank, beiseitegelegte
    /// Dateien und die Arbeitsdatei der Notfallsicherung verschwinden beim nächsten Start; fremde
    /// Namen und Verknüpfungen bleiben, und nichts hinter einer Verknüpfung wird gelöscht.
    #[tokio::test]
    async fn reste_eines_absturzes_verschwinden_beim_start() {
        let d = tempfile::tempdir().unwrap();
        let wurzel = d.path().join("werkstatt");
        let w = Werkstatt::aus_repository(&wurzel, Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        ok(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": true, "website": { "name": "Alex", "adresse": "https://alex.example.org/" } })).await;
        w.schliessen().await;
        drop(w);
        let websites = wurzel.join(WEBSITES);
        let ordner = websites.join("alex");
        let hex32 = uuid::Uuid::new_v4().simple().to_string();
        let weg = [
            websites.join(format!(".wiederherstellen-{hex32}")),
            ordner.join(format!(".zuruecksetzen-{hex32}")),
            ordner.join(".alt-0123456789ab-dateien"),
            ordner.join(".notfall"),
        ];
        for o in &weg {
            std::fs::create_dir_all(o.join("vorher")).unwrap();
            std::fs::write(o.join(crate::konfig::DATENBANK), b"entschluesselt").unwrap();
        }
        let datei = ordner.join(".alt-0123456789ab-logo.png");
        std::fs::write(&datei, b"alt").unwrap();
        let bleibt = [ordner.join(".zuruecksetzen-fremd"), ordner.join(".alt-kurz"), websites.join(".wiederherstellen-0123"), ordner.join("dateien")];
        for o in &bleibt {
            std::fs::create_dir_all(o).unwrap();
        }
        // Eine Verknüpfung mit dem Namen eines Arbeitsordners: Sie bleibt, ihr Ziel erst recht.
        let draussen = d.path().join("draussen");
        std::fs::create_dir(&draussen).unwrap();
        std::fs::write(draussen.join("wichtig.txt"), b"bleibt").unwrap();
        let verknuepfung = ordner.join(format!(".zuruecksetzen-{}", uuid::Uuid::new_v4().simple()));
        #[cfg(unix)]
        let verknuepft = std::os::unix::fs::symlink(&draussen, &verknuepfung).is_ok();
        #[cfg(windows)]
        let verknuepft = std::os::windows::fs::symlink_dir(&draussen, &verknuepfung).is_ok();

        let w = Werkstatt::aus_repository(&wurzel, Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        for o in weg.iter().chain([&datei]) {
            assert!(std::fs::symlink_metadata(o).is_err(), "entfernt: {}", o.display());
        }
        for o in &bleibt {
            assert!(o.is_dir(), "bleibt: {}", o.display());
        }
        if verknuepft {
            assert!(std::fs::symlink_metadata(&verknuepfung).is_ok(), "die Verknüpfung bleibt");
        }
        assert_eq!(std::fs::read(draussen.join("wichtig.txt")).unwrap(), b"bleibt");
        assert!(w.website().is_some(), "die Website öffnet wie zuvor");
        w.schliessen().await;
    }

    #[tokio::test]
    async fn websites_anlegen_wechseln_und_entfernen() {
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();

        let r = ok(&w, "werkstatt_einrichten", json!({ "sprache": "en", "zustimmung": true, "website": { "name": "Alex Beispiel", "adresse": "https://alex.example.org/" } })).await;
        let geheim = r["wiederherstellungsschluessel"].as_str().unwrap().to_string();
        assert!(geheim.starts_with("AGE-SECRET-KEY-1"));
        assert_eq!(r["schluessel"], json!(sicherung::fingerabdruck_des_schluessels(&geheim).unwrap()));
        assert_eq!(r["kennung"], "alex-beispiel");
        let datei = std::fs::read_to_string(d.path().join(DATEI)).unwrap();
        assert!(datei.contains("age1") && !datei.contains("AGE-SECRET-KEY"), "nur der öffentliche Teil: {datei}");
        assert_eq!(befehl(&w, "werkstatt_einrichten", json!({ "sprache": "de" })).await.0, StatusCode::CONFLICT);

        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((s["eingerichtet"].as_bool(), s["offen"].as_str(), s["sprache"].as_str()), (Some(true), Some("alex-beispiel"), Some("en")));
        assert_eq!(website(&s, "alex-beispiel")["name"], "Alex Beispiel");
        assert_eq!(website(&s, "alex-beispiel")["sprache"], "en", "die Website übernimmt die Sprache der Einrichtung");
        let alex = w.website().unwrap();
        let empf = empfaenger(&alex).await.unwrap();
        assert_eq!(sicherung::fingerabdruck(&empf), s["schluessel"].as_str().unwrap());
        let id = crate::db::einstellung(&alex.db, EINSTELLUNG_WEBSITE).await.unwrap().unwrap();
        assert!(uuid::Uuid::parse_str(id["id"].as_str().unwrap()).is_ok(), "{id}");
        // Über den Router der Werkstatt erreicht ein Befehl die geöffnete Website.
        let r = axum::http::Request::post("/api/befehl").header("x-publisher-api", "1").header(header::CONTENT_TYPE, "application/json");
        let a = app(w.clone()).oneshot(r.body(Body::from(r#"{"name":"kategorie_anlegen","argumente":{"name":"Hitze"}}"#)).unwrap()).await.unwrap();
        assert_eq!(a.status(), StatusCode::OK);

        // Eine zweite Website mit gleichem Namen bekommt eine eigene Kennung; sie ist danach offen.
        let s = ok(&w, "werkstatt_website_anlegen", json!({ "name": "Alex Beispiel", "sprache": "fr", "theme": "linie" })).await;
        assert_eq!(s["offen"], "alex-beispiel-2");
        assert_eq!(s["websites"].as_array().unwrap().len(), 2);
        assert_eq!(website(&s, "alex-beispiel")["name"], "Alex Beispiel", "die geschlossene Website nennt ihren Namen");
        assert_eq!(website(&s, "alex-beispiel")["offen"], false);
        let zweite = w.website().unwrap();
        assert_eq!(w.websites_im_betrieb().iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["alex-beispiel", "alex-beispiel-2"], "beide sind im Betrieb");
        assert_eq!(empfaenger(&zweite).await.as_deref(), Some(empf.as_str()), "ein Schlüssel für alle Websites");
        let theme: String = sqlx::query_scalar("SELECT theme FROM website WHERE id = 1").fetch_one(&zweite.db).await.unwrap();
        assert_eq!(theme, "linie");
        assert!(!alex.db.is_closed(), "die vorige Website bleibt im Betrieb");
        let protokoll: Vec<(String, String)> = sqlx::query_as("SELECT art, name FROM protokoll ORDER BY nummer").fetch_all(&zweite.db).await.unwrap();
        assert!(protokoll.contains(&("werkstatt".into(), "website_anlegen".into())), "{protokoll:?}");

        // Ungültige Angaben: nichts entsteht.
        for falsch in [json!({ "name": " " }), json!({ "name": "X", "theme": "gibt-es-nicht" }), json!({ "name": "X", "sprache": "it" }), json!({ "name": "X", "adresse": "javascript:alert(1)" })] {
            let (st, v) = befehl(&w, "werkstatt_website_anlegen", falsch.clone()).await;
            assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{falsch}: {v}");
        }
        assert_eq!(w.kennungen().unwrap(), ["alex-beispiel", "alex-beispiel-2"]);
        assert_eq!(std::fs::read_dir(d.path().join(WEBSITES)).unwrap().count(), 2, "kein halber Ordner bleibt");

        // Wechseln und Entfernen.
        for (k, code) in [("../alex-beispiel", StatusCode::NOT_FOUND), ("gibt-es-nicht", StatusCode::NOT_FOUND), ("alex-beispiel-2", StatusCode::CONFLICT)] {
            assert_eq!(befehl(&w, "werkstatt_website_entfernen", json!({ "kennung": k })).await.0, code, "{k}");
        }
        assert_eq!(befehl(&w, "werkstatt_website_oeffnen", json!({ "kennung": "../websites/alex-beispiel" })).await.0, StatusCode::NOT_FOUND);
        let s = ok(&w, "werkstatt_website_oeffnen", json!({ "kennung": "alex-beispiel" })).await;
        assert_eq!(s["offen"], "alex-beispiel");
        assert!(!zweite.db.is_closed(), "die andere bleibt im Betrieb");
        // Eine Oberfläche, die noch für die vorige Website geladen ist, erreicht die neue nicht.
        for (fuer, status) in [("alex-beispiel-2", StatusCode::CONFLICT), ("alex-beispiel", StatusCode::OK)] {
            let r = axum::http::Request::post("/api/befehl").header("x-publisher-api", "1").header(KOPF_WEBSITE, fuer).header(header::CONTENT_TYPE, "application/json");
            let a = app(w.clone()).oneshot(r.body(Body::from(r#"{"name":"website_lesen","argumente":{}}"#)).unwrap()).await.unwrap();
            assert_eq!(a.status(), status, "{fuer}");
            let text = String::from_utf8_lossy(&a.into_body().collect().await.unwrap().to_bytes()).to_string();
            assert_eq!(text.contains("andere_website"), status == StatusCode::CONFLICT, "{text}");
        }
        let begriffe: i64 = sqlx::query_scalar("SELECT count(*) FROM begriffe").fetch_one(&w.website().unwrap().db).await.unwrap();
        assert_eq!(begriffe, 1, "dieselben Daten wie vor dem Wechsel");
        let s = ok(&w, "werkstatt_website_entfernen", json!({ "kennung": "alex-beispiel-2" })).await;
        let ordner = PathBuf::from(s["entfernt"]["ordner"].as_str().unwrap());
        assert!(ordner.starts_with(d.path().join(ENTFERNT)) && ordner.join(DATENBANK).is_file(), "{ordner:?}");
        assert_eq!(w.kennungen().unwrap(), ["alex-beispiel"]);
        assert!(zweite.db.is_closed(), "die entfernte hat den Betrieb verlassen");
        assert_eq!(w.websites_im_betrieb().len(), 1);
        let objekt: Option<String> = sqlx::query_scalar("SELECT objekt FROM protokoll WHERE art = 'werkstatt' AND name = 'website_entfernen'").fetch_one(&w.website().unwrap().db).await.unwrap();
        assert_eq!(objekt.as_deref(), Some("alex-beispiel-2"), "das Protokoll der geöffneten Website nennt die entfernte");

        // Neuer Schlüssel: gilt sofort für die geöffnete Website, steht in ihrem Protokoll.
        let r = ok(&w, "werkstatt_schluessel_erneuern", json!({})).await;
        assert_eq!(r["uebernommen"], true);
        let neu_geheim = r["wiederherstellungsschluessel"].as_str().unwrap();
        assert_ne!(neu_geheim, geheim);
        let z = w.website().unwrap();
        let neu_empf = empfaenger(&z).await.unwrap();
        assert_ne!(neu_empf, empf);
        assert_eq!(sicherung::fingerabdruck(&neu_empf), sicherung::fingerabdruck_des_schluessels(neu_geheim).unwrap());
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM protokoll WHERE art = 'werkstatt' AND name = 'schluessel_uebernommen'").fetch_one(&z.db).await.unwrap();
        assert_eq!(n, 1);
        assert!(crate::protokoll::pruefen(&z.db).await.unwrap().in_ordnung);
        ok(&w, "werkstatt_sprache_setzen", json!({ "sprache": "es" })).await;
        assert_eq!(befehl(&w, "werkstatt_sprache_setzen", json!({ "sprache": "xx" })).await.0, StatusCode::UNPROCESSABLE_ENTITY);

        // Eine Website mit altem Schlüssel bekommt den neuen beim Öffnen.
        let s = ok(&w, "werkstatt_website_anlegen", json!({ "name": "Kim" })).await;
        assert_eq!(website(&s, "kim")["sprache"], "es", "ohne Angabe die Sprache der Oberfläche");
        ok(&w, "werkstatt_website_oeffnen", json!({ "kennung": "alex-beispiel" })).await;
        // Eine zweite Werkstatt auf derselben Wurzel startet nicht, solange die erste läuft.
        let zweite_werkstatt = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await;
        assert_eq!(zweite_werkstatt.err().map(|f| f.code), Some("werkstatt_laeuft"));
        let seite = laeuft_schon_app(d.path()).oneshot(axum::http::Request::get("/admin/").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(seite.status(), StatusCode::OK);
        let text = String::from_utf8_lossy(&seite.into_body().collect().await.unwrap().to_bytes()).to_string();
        assert!(text.contains("lang=\"es\"") && text.contains("Publisher ya está abierto"), "{text}");
        w.schliessen().await;
        assert!(w.website().is_none());
        assert!(w.websites_im_betrieb().is_empty());
        drop(w);
        // Ein alter Empfänger in einer Website (etwa aus einer Wiederherstellung) wird ersetzt.
        let kim = Zustand::oeffnen(Konfig::aus_repository(&d.path().join(WEBSITES).join("kim"))).await.unwrap();
        betrieb::empfaenger_setzen(&kim, &empf).await.unwrap();
        kim.db.close().await;

        // Erneut geöffnet: zuletzt geöffnete Website, Sprache und Schlüssel wie zuvor.
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((s["offen"].as_str(), s["sprache"].as_str()), (Some("alex-beispiel"), Some("es")));
        assert_eq!(s["schluessel"].as_str(), Some(sicherung::fingerabdruck(&neu_empf).as_str()));
        ok(&w, "werkstatt_website_oeffnen", json!({ "kennung": "kim" })).await;
        assert_eq!(empfaenger(&w.website().unwrap()).await.as_deref(), Some(neu_empf.as_str()));
        w.schliessen().await;
    }

    /// Eine Website von vor der Werkstatt (Ordner `standard` mit eigenem Schlüssel) und eine
    /// unlesbare `werkstatt.json`: Die Werkstatt übernimmt den Empfänger, statt einen neuen
    /// Schlüssel zu verlangen. Eine kaputte Website verhindert den Start nicht.
    #[tokio::test]
    async fn alte_website_und_kaputte_dateien() {
        let d = tempfile::tempdir().unwrap();
        let alt = Zustand::oeffnen(Konfig::aus_repository(&d.path().join(WEBSITES).join("standard"))).await.unwrap();
        website::grundeinstellungen(&alt, "Alex Beispiel", "de", None, None, true).await.unwrap();
        let (_, empf) = sicherung::schluessel_erzeugen();
        betrieb::empfaenger_setzen(&alt, &empf).await.unwrap();
        alt.db.close().await;
        std::fs::create_dir_all(d.path().join(WEBSITES).join("kaputt")).unwrap();
        std::fs::write(d.path().join(WEBSITES).join("kaputt").join(DATENBANK), b"keine Datenbank").unwrap();
        std::fs::create_dir_all(d.path().join(WEBSITES).join("Ungueltig")).unwrap();
        std::fs::write(d.path().join(WEBSITES).join("Ungueltig").join(DATENBANK), b"").unwrap();
        std::fs::write(d.path().join(DATEI), b"{ kaputt").unwrap();

        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!(s["offen"], "standard", "die erste Website, die sich öffnen lässt: {s}");
        assert_eq!(w.kennungen().unwrap(), ["kaputt", "standard"], "ohne gültige Kennung keine Website");
        assert!(website(&s, "kaputt")["fehler"].is_string(), "{s}");
        assert!(std::fs::read_dir(d.path()).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().ends_with(".defekt")), "die unlesbare Datei liegt beiseite");
        assert_eq!(s["eingerichtet"], true, "den Empfänger übernimmt die Werkstatt von der Website: {s}");
        assert_eq!(s["schluessel"].as_str(), Some(sicherung::fingerabdruck(&empf).as_str()));
        assert_eq!(website(&s, "standard")["name"], "Alex Beispiel");
        assert_eq!(befehl(&w, "werkstatt_website_oeffnen", json!({ "kennung": "kaputt" })).await.0, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(w.geoeffnet().as_deref(), Some("standard"), "scheitert das Öffnen, bleibt die bisherige offen");
        w.schliessen().await;
    }

    /// Von selbst sucht die Werkstatt erst nach der Zustimmung zu den Rechtstexten nach Updates und nur,
    /// solange der Schalter an ist. Die Quelle hier antwortet nie (ein Anschluss dieses Rechners, auf dem
    /// nichts lauscht); eine gescheiterte Prüfung zeigt, dass gefragt wurde.
    #[tokio::test]
    async fn updates_von_selbst_erst_nach_der_zustimmung() {
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        w.planung_beenden();
        ok(&w, "updates_einstellungen_setzen", json!({ "adresse": "https://127.0.0.1:1/updates" })).await;
        w.updates_im_hintergrund().await;
        assert!(w.updates_stand().await["letzte"].is_null(), "ohne Zustimmung keine Anfrage");
        ok(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": true, "website": { "name": "Alex Beispiel" } })).await;
        ok(&w, "updates_von_selbst_setzen", json!({ "an": false })).await;
        w.updates_im_hintergrund().await;
        assert!(w.updates_stand().await["letzte"].is_null(), "abgeschaltet: keine Anfrage");
        ok(&w, "updates_von_selbst_setzen", json!({ "an": true })).await;
        w.updates_im_hintergrund().await;
        let s = w.updates_stand().await;
        assert_eq!(s["letzte"]["grund"], "verbindung", "{s}");
        // Danach erst nach einer Stunde wieder.
        assert!(!w.updates.faellig());
        // Eine Zustimmung zu einem älteren Stand der Rechtstexte genügt nicht.
        w.updates.quelle_geaendert();
        w.einstellungen.lock().await.zustimmung.as_mut().unwrap().fassung = "2026-01-01".into();
        w.updates_im_hintergrund().await;
        assert!(w.updates_stand().await["letzte"].is_null(), "neuer Stand der Rechtstexte: erst fragen");
        w.schliessen().await;
    }

    /// Schritt 1 der Einrichtung: Name, Anrede, Zustimmung. Ohne Website entsteht die erste mit
    /// dem Namen der Person (sonst einem allgemeinen) in der Sprache der Oberfläche; Name und
    /// Anrede lassen sich später ändern und gelten nach dem Neustart.
    #[tokio::test]
    async fn einrichtung_mit_name_anrede_und_zustimmung() {
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((s["zugestimmt"].as_bool(), s["anrede"].as_str(), s["name"].is_null(), s["rechtstexte"].as_str()), (Some(false), Some("du"), true, Some(STAND_RECHTSTEXTE)), "{s}");
        assert_eq!((s["datenordnerWaehlbar"].as_bool(), s["datenordnerErreichbar"].as_bool()), (Some(true), Some(true)), "{s}");
        assert_eq!(s["datenordner"], s["datenordnerVorgabe"]);
        for (argumente, feld) in [
            (json!({ "sprache": "de", "zustimmung": false }), "zustimmung"),
            (json!({ "sprache": "de", "zustimmung": true, "name": "x".repeat(81) }), "name"),
            (json!({ "sprache": "de", "zustimmung": true, "name": "Alex\u{7}" }), "name"),
            (json!({ "sprache": "de", "zustimmung": true, "anrede": "ihr" }), "anrede"),
            (json!({ "sprache": "it", "zustimmung": true }), "sprache"),
        ] {
            let (st, v) = befehl(&w, "werkstatt_grundeinrichtung", argumente.clone()).await;
            assert_eq!((st, v["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some(feld)), "{argumente}: {v}");
        }
        assert!(!d.path().join(DATEI).exists(), "abgelehnte Aufrufe schreiben nichts");

        let s = ok(&w, "werkstatt_grundeinrichtung", json!({ "sprache": "en", "name": "  Alex Beispiel ", "anrede": "sie", "zustimmung": true })).await;
        assert_eq!((s["name"].as_str(), s["anrede"].as_str(), s["sprache"].as_str(), s["zugestimmt"].as_bool(), s["eingerichtet"].as_bool()), (Some("Alex Beispiel"), Some("sie"), Some("en"), Some(true), Some(false)), "{s}");
        let datei: Value = serde_json::from_slice(&std::fs::read(d.path().join(DATEI)).unwrap()).unwrap();
        assert_eq!(datei["zustimmung"]["fassung"], STAND_RECHTSTEXTE, "{datei}");
        assert!(datei["zustimmung"]["zeit"].as_str().is_some_and(|z| !z.is_empty()), "{datei}");

        // Schritt 2: der Schlüssel und die erste Website, ohne nach ihr zu fragen.
        let r = ok(&w, "werkstatt_einrichten", json!({ "sprache": "en" })).await;
        assert!(r["wiederherstellungsschluessel"].as_str().is_some_and(|k| k.starts_with("AGE-SECRET-KEY-1")), "{r}");
        assert_eq!(r["kennung"], "alex-beispiel");
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((website(&s, "alex-beispiel")["name"].as_str(), website(&s, "alex-beispiel")["sprache"].as_str()), (Some("Alex Beispiel"), Some("en")), "{s}");
        assert_eq!(s["datenordnerWaehlbar"], false);

        // Später: Name und Anrede ändern; leer heißt ohne Namen.
        let s = ok(&w, "werkstatt_profil_setzen", json!({ "name": "", "anrede": "du" })).await;
        assert_eq!((s["name"].is_null(), s["anrede"].as_str()), (true, Some("du")), "{s}");
        assert_eq!(befehl(&w, "werkstatt_profil_setzen", json!({ "anrede": "Sie" })).await.0, StatusCode::UNPROCESSABLE_ENTITY);
        ok(&w, "werkstatt_profil_setzen", json!({ "name": "Kim Beispiel", "anrede": "sie" })).await;
        w.schliessen().await;
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((s["name"].as_str(), s["anrede"].as_str(), s["zugestimmt"].as_bool()), (Some("Kim Beispiel"), Some("sie"), Some(true)), "{s}");
        w.schliessen().await;

        // Ohne Namen heißt die erste Website allgemein, in der Sprache der Oberfläche; Schritt 1
        // geht auch mit `werkstatt_einrichten` in einem Aufruf.
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let r = ok(&w, "werkstatt_einrichten", json!({ "sprache": "fr", "zustimmung": true })).await;
        assert_eq!(r["kennung"], "mon-site-web", "{r}");
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((website(&s, "mon-site-web")["name"].as_str(), s["anrede"].as_str()), (Some("Mon site web"), Some("du")), "{s}");
        w.schliessen().await;
    }

    /// Ab 1.0.0 beginnt Publisher als Schreibwerkstatt: Die stille erste Website hat die
    /// Website-Funktion aus und keine Seiten. Das Einschalten fragt nur nach den ersten Seiten; auf
    /// Wunsch entstehen sie (in der Sprache der Website, mit Veröffentlichung 1); ausgeschaltet fehlen sie in der Textliste
    /// und bei den zuletzt bearbeiteten. Wer eine Website ausdrücklich anlegt, behält sie an.
    #[tokio::test]
    async fn schreibwerkstatt_zuerst_website_auf_wunsch() {
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        ok(&w, "werkstatt_einrichten", json!({ "sprache": "en", "name": "Alex Beispiel", "zustimmung": true })).await;
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!(s["websiteFunktion"], false, "{s}");
        let datei: Value = serde_json::from_slice(&std::fs::read(d.path().join(DATEI)).unwrap()).unwrap();
        assert_eq!(datei["websiteAus"], true, "{datei}");
        let z = w.website().expect("die erste Website ist offen");
        let zahl = |sql: &'static str| { let z = z.clone(); async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(&z.db).await.unwrap() } };
        assert_eq!((zahl("SELECT COUNT(*) FROM texte").await, zahl("SELECT COUNT(*) FROM veroeffentlichungen").await), (0, 0), "leer, nichts veröffentlicht");
        assert!(crate::inhalte::texte::liste(&z).await.unwrap().is_empty());

        let s = ok(&w, "werkstatt_website_funktion_setzen", json!({ "an": true })).await;
        assert_eq!((s["websiteFunktion"].as_bool(), s["standardseitenOffen"].as_bool()), (Some(true), Some(true)), "{s}");
        assert_eq!(zahl("SELECT COUNT(*) FROM texte").await, 0, "das Einschalten legt nichts an, es fragt nur");
        let titel = website::standardseiten_anlegen(&z, &website::ERSTE_SEITEN).await.unwrap();
        assert!(titel.len() == 4 && titel[0] == "Home" && titel.contains(&"About me".to_string()), "in der Sprache der Website: {titel:?}");
        assert_eq!((zahl("SELECT COUNT(*) FROM texte WHERE ort = 'seite'").await, zahl("SELECT COUNT(*) FROM veroeffentlichungen").await), (4, 1));
        assert_eq!(crate::inhalte::texte::liste(&z).await.unwrap().len(), 4);
        let mein = crate::inhalte::texte::anlegen(&z, crate::inhalte::texte::Textaenderung::aus(&json!({ "titel": "Notizen" })).unwrap()).await.unwrap().kopf.id;

        // Aus: Die Seiten gehören zur Website und verschwinden aus der Schreibwerkstatt.
        let s = ok(&w, "werkstatt_website_funktion_setzen", json!({ "an": false })).await;
        assert_eq!((s["websiteFunktion"].as_bool(), s["standardseitenOffen"].as_bool()), (Some(false), Some(false)), "{s}");
        let liste = crate::inhalte::texte::liste(&z).await.unwrap();
        assert_eq!(liste.iter().map(|t| t.id).collect::<Vec<_>>(), vec![mein], "nur der eigene Text");
        let zuletzt = crate::inhalte::texte::zuletzt(&z, 20, &[]).await.unwrap();
        assert_eq!(zuletzt.len(), 1, "{zuletzt:?}");

        // Wieder an: Die Seiten sind zurück, nichts doppelt. Gefragt wird nur einmal.
        let s = ok(&w, "werkstatt_website_funktion_setzen", json!({ "an": true })).await;
        assert_eq!(s["standardseitenOffen"], false, "{s}");
        assert_eq!(crate::inhalte::texte::liste(&z).await.unwrap().len(), 5);
        sqlx::query("DELETE FROM texte WHERE ort = 'seite'").execute(&z.db).await.unwrap();
        ok(&w, "werkstatt_website_funktion_setzen", json!({ "an": false })).await;
        let s = ok(&w, "werkstatt_website_funktion_setzen", json!({ "an": true })).await;
        assert_eq!((s["standardseitenOffen"].as_bool(), zahl("SELECT COUNT(*) FROM texte WHERE ort = 'seite'").await), (Some(false), 0), "{s}");
        w.schliessen().await;

        // Eine ausdrücklich angelegte Website bleibt an und hat ihre Seiten sofort.
        let d = tempfile::tempdir().unwrap();
        let w = Werkstatt::aus_repository(d.path(), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        ok(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": true, "website": { "name": "Kim Beispiel" } })).await;
        assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["websiteFunktion"], true);
        let z = w.website().unwrap();
        assert_eq!(crate::inhalte::texte::liste(&z).await.unwrap().len(), 4);
        w.schliessen().await;
    }

    /// Der Ordner für die Daten: wählbar in der Einrichtung, solange es keine Website gibt; geprüft
    /// (vollständiger Pfad, kein Cloud-Ordner, nicht im Programmordner, leer oder schon einer für
    /// Publisher), nur für den eigenen Benutzer. Die Websites liegen danach dort. Fehlt er beim
    /// Start, legt die Werkstatt ihn nicht neu an und legt keine Website an.
    #[tokio::test]
    async fn ordner_fuer_die_daten() {
        let d = tempfile::tempdir().unwrap();
        let wurzel = d.path().join("programm");
        let w = Werkstatt::aus_repository(&wurzel, Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let voll = d.path().join("voll");
        std::fs::create_dir(&voll).unwrap();
        std::fs::write(voll.join("brief.txt"), b"x").unwrap();
        std::fs::create_dir(d.path().join("OneDrive")).unwrap();
        let mut schlecht = vec![
            "daten".to_string(),
            d.path().join("fehlt").join("daten").display().to_string(),
            wurzel.join("innen").display().to_string(),
            voll.display().to_string(),
            voll.join("brief.txt").display().to_string(),
            d.path().join("x").join("..").join("daten").display().to_string(),
            d.path().join("OneDrive").join("Publisher").display().to_string(),
        ];
        if cfg!(windows) {
            schlecht.push(r"\\server.example.org\freigabe\Publisher".to_string());
        }
        for p in &schlecht {
            let (st, v) = befehl(&w, "werkstatt_grundeinrichtung", json!({ "sprache": "de", "zustimmung": true, "datenordner": p })).await;
            assert_eq!((st, v["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("datenordner")), "{p}: {v}");
        }
        assert!(!d.path().join("fehlt").exists() && !wurzel.join("innen").exists() && !d.path().join("OneDrive").join("Publisher").exists(), "abgelehnt, bevor etwas entsteht");

        let daten = d.path().join("daten");
        let s = ok(&w, "werkstatt_grundeinrichtung", json!({ "sprache": "de", "name": "Alex Beispiel", "zustimmung": true, "datenordner": daten.display().to_string() })).await;
        assert_eq!((s["datenordner"].as_str(), s["ordner"].as_str()), (Some(daten.display().to_string().as_str()), Some(daten.display().to_string().as_str())), "{s}");
        #[cfg(windows)]
        {
            let rechte = crate::system::ordner_rechte(&daten).unwrap();
            let ich = crate::system::eigene_sid_in_sddl().unwrap();
            assert!(rechte.starts_with("D:P") && rechte.contains(&format!(";;;{ich})")), "nur für den eigenen Benutzer ({ich}): {rechte}");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&daten).unwrap().permissions().mode() & 0o777, 0o700);
        }
        ok(&w, "werkstatt_einrichten", json!({ "sprache": "de" })).await;
        assert!(daten.join(WEBSITES).join("alex-beispiel").join(DATENBANK).is_file(), "die Website liegt im gewählten Ordner");
        assert!(!wurzel.join(WEBSITES).join("alex-beispiel").exists());
        let (st, v) = befehl(&w, "werkstatt_grundeinrichtung", json!({ "sprache": "de", "zustimmung": true, "datenordner": d.path().join("anders").display().to_string() })).await;
        assert_eq!((st, v["details"]["feld"].as_str()), (StatusCode::CONFLICT, Some("datenordner")), "nur, solange es keine Website gibt: {v}");
        // Unverändert nennen ist kein Wechsel.
        ok(&w, "werkstatt_grundeinrichtung", json!({ "sprache": "de", "zustimmung": true, "datenordner": daten.display().to_string() })).await;
        ok(&w, "werkstatt_website_anlegen", json!({ "name": "Kim" })).await;
        let s = ok(&w, "werkstatt_website_entfernen", json!({ "kennung": "alex-beispiel" })).await;
        assert!(Path::new(s["entfernt"]["ordner"].as_str().unwrap()).starts_with(daten.join(ENTFERNT)), "{s}");
        w.schliessen().await;

        // Neustart: Die Website kommt aus dem gewählten Ordner.
        let w = Werkstatt::aus_repository(&wurzel, Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        assert_eq!(w.geoeffnet().as_deref(), Some("kim"));
        w.schliessen().await;

        // Das Laufwerk fehlt: keine Websites, kein neuer leerer Ordner an seiner Stelle.
        let weg = d.path().join("daten-weg");
        std::fs::rename(&daten, &weg).unwrap();
        let w = Werkstatt::aus_repository(&wurzel, Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!((s["datenordnerErreichbar"].as_bool(), s["websites"].as_array().map(Vec::len), s["eingerichtet"].as_bool()), (Some(false), Some(0), Some(true)), "{s}");
        let (st, v) = befehl(&w, "werkstatt_website_anlegen", json!({ "name": "Neu" })).await;
        assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("datenordner_fehlt")), "{v}");
        assert!(!daten.exists(), "der fehlende Ordner entsteht nicht neu");
        std::fs::rename(&weg, &daten).unwrap();
        let s = ok(&w, "werkstatt_stand", json!({})).await;
        assert_eq!(s["datenordnerErreichbar"], false, "erst nach dem nächsten Start wieder in Gebrauch: {s}");
        w.schliessen().await;
        let w = Werkstatt::aus_repository(&wurzel, Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        assert_eq!(w.geoeffnet().as_deref(), Some("kim"), "wieder da");
        w.schliessen().await;

        // Neu installiert (ohne werkstatt.json): Wer den Ordner wieder wählt, findet seine Websites,
        // und es gilt der bisherige Schlüssel; einen neuen gibt es nicht.
        let zwei = Werkstatt::aus_repository(&d.path().join("neu"), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let r = ok(&zwei, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": true, "datenordner": daten.display().to_string() })).await;
        assert_eq!((r["uebernommen"].as_bool(), r["wiederherstellungsschluessel"].is_null(), r["kennung"].as_str()), (Some(true), true, Some("kim")), "{r}");
        let s = ok(&zwei, "werkstatt_stand", json!({})).await;
        assert_eq!(s["eingerichtet"], true, "{s}");

        // Ein zweites Publisher (andere Wurzel) bekommt den Ordner nicht, solange dieses darin arbeitet.
        let drei = Werkstatt::aus_repository(&d.path().join("drei"), Schluesselbund::im_arbeitsspeicher()).await.unwrap();
        let (st, v) = befehl(&drei, "werkstatt_grundeinrichtung", json!({ "sprache": "de", "zustimmung": true, "datenordner": daten.display().to_string() })).await;
        assert_eq!((st, v["code"].as_str(), v["details"]["feld"].as_str()), (StatusCode::CONFLICT, Some("datenordner_belegt"), Some("datenordner")), "{v}");
        let s = ok(&drei, "werkstatt_stand", json!({})).await;
        assert_eq!((s["zugestimmt"].as_bool(), s["datenordner"].as_str()), (Some(false), Some(d.path().join("drei").display().to_string().as_str())), "nichts gespeichert: {s}");
        zwei.schliessen().await;
        ok(&drei, "werkstatt_grundeinrichtung", json!({ "sprache": "de", "zustimmung": true, "datenordner": daten.display().to_string() })).await;
        drei.schliessen().await;
    }

    #[test]
    fn cloud_ordner_und_vorschlag() {
        let wurzel = if cfg!(windows) { PathBuf::from("C:\\") } else { PathBuf::from("/") };
        let p = |teile: &[&str]| teile.iter().fold(wurzel.clone(), |p, t| p.join(t));
        for c in [&["Users", "alex", "OneDrive", "Dokumente"][..], &["Users", "alex", "OneDrive - Beispiel GmbH", "x"], &["home", "alex", "Dropbox", "a"], &["Users", "alex", "Library", "Mobile Documents", "com~apple~CloudDocs"], &["Users", "alex", "Library", "CloudStorage", "GoogleDrive-x"], &["home", "alex", "Nextcloud"]] {
            assert!(im_cloud_ordner(&p(c)), "{c:?}");
        }
        for c in [&["Users", "alex", "Dokumente", "Publisher"][..], &["Daten", "Publisher"], &["home", "alex", "dropboxen"]] {
            assert!(!im_cloud_ordner(&p(c)), "{c:?}");
        }
        let d = tempfile::tempdir().unwrap();
        assert_eq!(datenordner_vorschlag(d.path().join("neu")), d.path().join("neu"));
        assert_eq!(datenordner_vorschlag(d.path().to_path_buf()), d.path(), "leer");
        std::fs::write(d.path().join("brief.txt"), b"x").unwrap();
        assert_eq!(datenordner_vorschlag(d.path().to_path_buf()), d.path().join("Publisher"), "mit anderem Inhalt");
        std::fs::create_dir(d.path().join("Publisher")).unwrap();
        std::fs::write(d.path().join("Publisher").join("fremd.txt"), b"x").unwrap();
        assert_eq!(datenordner_vorschlag(d.path().to_path_buf()), d.path(), "„Publisher“ ist schon anders belegt");
    }

    /// Der Stand der Rechtstexte, dem die Einrichtung zustimmen lässt, ist das spätere Datum der
    /// beiden Texte der Oberfläche: Ändert sich einer, fragt Publisher beim nächsten Start erneut.
    #[test]
    fn stand_der_rechtstexte() {
        let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("oberflaeche").join("backend").join("app");
        let stand = |datei: &str| {
            let text = std::fs::read_to_string(app.join(datei)).unwrap();
            let i = text.find("stand: \"").unwrap_or_else(|| panic!("{datei} ohne stand")) + 8;
            text[i..i + 10].to_string()
        };
        let spaeter = [stand("nutzungsbedingungen_text.js"), stand("datenschutzhinweise_text.js")].into_iter().max().unwrap();
        assert_eq!(STAND_RECHTSTEXTE, spaeter);
    }
}
