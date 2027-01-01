//! Abgleich des Webspace mit der hochgeladenen Website (docs/UMBAU.md › 12.4, Schritt 2;
//! docs/SICHERHEIT.md › 9): Liegt auf dem Webspace genau, was die Werkstatt hochgeladen hat, und
//! liefert der Webserver es so aus?
//!
//! **Wann.** Nach jedem gelungenen Hochladen (nach der Selbstprüfung), in der ersten Runde der
//! Hintergrundaufgaben nach dem Start, danach alle sechs Stunden ([`wenn_faellig`]) und auf
//! Knopfdruck; nur mit eingerichtetem Webspace und einer hochgeladenen Ausgabe
//! (`ausgabe/hochgeladen`). Ein Abgleich ist ein Lauf wie das Hochladen
//! ([`hochladen::als_lauf`]): Beide laufen nie gleichzeitig. Geprüft wird unter der Sperre des
//! Webspace; die Reparatur ist ein Lauf des Hochladens, der die Sperre selbst nimmt.
//!
//! **Soll.** `stand.json` der hochgeladenen Ausgabe (Signatur geprüft), die festen Dateien in
//! `publisher/` und `.htpasswd`. Was die Werkstatt selbst hochgeladen hat (`webspace_dateien`),
//! gilt mit seiner Prüfsumme ebenfalls als eigen: Nach einem abgebrochenen Hochladen liegt schon
//! ein Teil des neuen Stands oben.
//!
//! **Prüfungen.** 1. Die Liste des Web-Ordners über SFTP, rekursiv und ohne einer Verknüpfung zu
//! folgen, außer dem inneren `publisher/`: fremd, fehlend, andere Größe. Eine Verknüpfung ist
//! immer fremd, ein fremder Ordner zählt als Ganzes. `.well-known` gilt nur als gewöhnlicher
//! Ordner nicht als fremd, und darin nur `acme-challenge/<token>` und `security.txt`
//! ([`webspace::well_known_geduldet`]); höchstens [`EINTRAEGE_MAX`] Einträge, schon beim Lesen
//! jeder Liste begrenzt. 2. `stand.json` auf dem
//! Server: Signatur und Bytes. 3. Der Inhalt: Seiten, Stile, Skripte, Feed, Sitemap, `robots.txt`
//! und `suche.json` jedes Mal über HTTPS wie bei einem Besucher, Bilder, Schriften und
//! verschlüsselte Bilder reihum ([`STICHPROBE`] je Lauf); `.htaccess`, `briefkasten.php` und
//! `publisher/` über SFTP. Weicht eine Antwort ab, entscheidet dieselbe Datei über SFTP: anders
//! heißt verändert, gleich heißt, der Webserver liefert anders aus (rot, nicht reparierbar). Ohne
//! geprüfte HTTPS-Adresse, mit Passwort für die ganze Website oder ohne Antwort über HTTPS geht
//! der Inhalt über SFTP, und das Ergebnis ist höchstens gelb.
//!
//! **Folgen** mit `abgleich.reparieren` (Vorgabe an): Fremdes wandert unverändert nach
//! `publisher/quarantaene/abgleich-<zeit>/<pfad>` und wird nie gelöscht, Reste
//! `.publisher-*.tmp` verschwinden, für Fehlendes und Verändertes vergisst die Werkstatt den
//! Eintrag in `webspace_dateien`, und ein Lauf des Hochladens bringt es zurück. Danach prüft der
//! Abgleich es noch einmal. Ohne Reparatur berichtet er nur; `abgleich_starten {reparieren}`
//! holt sie nach.

use super::hochladen::{self, Ort};
use super::pruefung::{self, Auslieferung, Netz, Stufe};
use super::verbindung::{self, Art, Sftp, RECHTE_PRIVAT};
use super::webspace::{self, QUARANTAENE};
use crate::befehle::{arg, arg_opt, Kontext};
use crate::fehler::{Ergebnis, Fehler, FREMDER_DIENST};
use crate::statik::{self, stand_json, AUSGABE, HOCHGELADEN};
use crate::web::Status;
use crate::zeit::Zeitpunkt;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

/// Repariert der Abgleich von selbst? (`true` oder `false`, Vorgabe `true`)
pub const EINSTELLUNG_REPARIEREN: &str = "abgleich.reparieren";
/// Der Pfad der zuletzt geprüften Stichprobe.
pub const EINSTELLUNG_ZEIGER: &str = "abgleich.zeiger";
/// So viele Bilder, Schriften und verschlüsselte Bilder prüft ein Lauf.
pub const STICHPROBE: usize = 24;
/// Abstand der Läufe im Hintergrund.
const TAKT_SEKUNDEN: i64 = 6 * 60 * 60;
/// So viele Einträge liest der Abgleich im Web-Ordner höchstens.
const EINTRAEGE_MAX: usize = 200_000;
/// So groß darf `stand.json` auf dem Server höchstens sein.
const STAND_MAX: u64 = 64 * 1024 * 1024;
/// So viele Einträge liest oder löscht die Quarantäne je Ordner höchstens.
const QUARANTAENE_MAX: usize = 100_000;
/// Beispiele in einem Satz.
const BEISPIELE: usize = 3;
/// Namen je Ordner der Quarantäne.
const NAMEN: usize = 5;

/// Was einen Abgleich auslöste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anlass {
    Hochladen,
    Start,
    Takt,
    Knopf,
}

impl Anlass {
    pub fn name(self) -> &'static str {
        match self {
            Anlass::Hochladen => "hochladen",
            Anlass::Start => "start",
            Anlass::Takt => "takt",
            Anlass::Knopf => "knopf",
        }
    }
}

fn stufe_name(s: Stufe) -> &'static str {
    match s {
        Stufe::Gruen => "gruen",
        Stufe::Gelb => "gelb",
        Stufe::Rot => "rot",
    }
}

// ------------------------------------------------------------ Läuft einer?

fn laufende() -> &'static Mutex<HashSet<PathBuf>> {
    static L: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    L.get_or_init(Default::default)
}

/// Ein Abgleich dieser Website läuft oder wartet auf seinen Lauf; es gibt immer nur einen.
struct Laeuft(PathBuf);

impl Laeuft {
    fn versuchen(z: &Status) -> Option<Laeuft> {
        let k = z.konfig.datenbank();
        laufende().lock().unwrap_or_else(|e| e.into_inner()).insert(k.clone()).then_some(Laeuft(k))
    }
}

impl Drop for Laeuft {
    fn drop(&mut self) { laufende().lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0); }
}

/// Läuft gerade ein Abgleich dieser Website (oder wartet er auf ein Hochladen)?
pub fn laeuft(z: &Status) -> bool { laufende().lock().unwrap_or_else(|e| e.into_inner()).contains(&z.konfig.datenbank()) }

// ------------------------------------------------------------ Ergebnis

/// Ein Lauf, wie ihn `abgleiche` festhält.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Abgleich {
    pub nummer: i64,
    pub begonnen: String,
    pub beendet: Option<String>,
    pub anlass: String,
    pub ordner: Option<String>,
    pub stufe: Option<String>,
    pub geprueft: i64,
    pub fremd: i64,
    pub fehlend: i64,
    pub veraendert: i64,
    pub anders: i64,
    pub repariert: i64,
    /// Was noch offen ist und sich reparieren lässt: fremd, fehlend und verändert ohne das
    /// Reparierte.
    pub offen: i64,
    pub quarantaene: Option<String>,
    pub meldungen: Vec<String>,
    pub fehler: Option<String>,
}

#[derive(sqlx::FromRow)]
struct Zeile {
    nummer: i64,
    begonnen: String,
    beendet: Option<String>,
    anlass: String,
    ordner: Option<String>,
    stufe: Option<String>,
    geprueft: i64,
    fremd: i64,
    fehlend: i64,
    veraendert: i64,
    anders: i64,
    repariert: i64,
    quarantaene: Option<String>,
    meldungen: sqlx::types::Json<Vec<String>>,
    fehler: Option<String>,
}

impl From<Zeile> for Abgleich {
    fn from(z: Zeile) -> Abgleich {
        Abgleich {
            offen: (z.fremd + z.fehlend + z.veraendert - z.repariert).max(0),
            nummer: z.nummer,
            begonnen: z.begonnen,
            beendet: z.beendet,
            anlass: z.anlass,
            ordner: z.ordner,
            stufe: z.stufe,
            geprueft: z.geprueft,
            fremd: z.fremd,
            fehlend: z.fehlend,
            veraendert: z.veraendert,
            anders: z.anders,
            repariert: z.repariert,
            quarantaene: z.quarantaene,
            meldungen: z.meldungen.0,
            fehler: z.fehler,
        }
    }
}

const SPALTEN: &str = "nummer, begonnen, beendet, anlass, ordner, stufe, geprueft, fremd, fehlend, veraendert, anders, repariert, quarantaene, meldungen, fehler";

/// Der letzte beendete Abgleich.
pub async fn letzter(z: &Status) -> Ergebnis<Option<Abgleich>> {
    let r: Option<Zeile> = sqlx::query_as(crate::db::sql!("SELECT {SPALTEN} FROM abgleiche WHERE beendet IS NOT NULL ORDER BY nummer DESC LIMIT 1")).fetch_optional(&z.db).await?;
    Ok(r.map(Abgleich::from))
}

async fn nach_nummer(z: &Status, nummer: i64) -> Ergebnis<Abgleich> {
    let r: Zeile = sqlx::query_as(crate::db::sql!("SELECT {SPALTEN} FROM abgleiche WHERE nummer = $1")).bind(nummer).fetch_one(&z.db).await?;
    Ok(r.into())
}

async fn reparieren_an(z: &Status) -> Ergebnis<bool> { Ok(crate::db::einstellung(&z.db, EINSTELLUNG_REPARIEREN).await?.and_then(|v| v.as_bool()).unwrap_or(true)) }

/// Der Ordner der hochgeladenen Ausgabe, wenn ein Abgleich möglich ist.
async fn voraussetzung(z: &Status) -> Ergebnis<String> {
    z.website_noetig()?;
    if !webspace::zeile(z).await?.is_some_and(|w| w.eingerichtet()) {
        return Err(Fehler::konflikt("Für diese Website ist kein Webspace eingerichtet."));
    }
    statik::zeiger(&z.konfig.daten.join(AUSGABE), HOCHGELADEN).ok_or_else(|| Fehler::konflikt("Es ist noch nichts übertragen. Der Abgleich prüft die übertragene Website."))
}

/// Was die Werkstatt vergisst, wenn der Webspace getrennt oder ein anderer Web-Ordner gewählt
/// wird (und nach dem Zurücksetzen oder Wiederherstellen einer Website): die Läufe und den Zeiger
/// der Stichprobe.
pub(crate) async fn vergessen(tx: &mut crate::db::Tx<'_>) -> Ergebnis<()> {
    sqlx::query("DELETE FROM abgleiche").execute(&mut **tx).await?;
    sqlx::query("DELETE FROM einstellungen WHERE schluessel = $1").bind(EINSTELLUNG_ZEIGER).execute(&mut **tx).await?;
    Ok(())
}

// ------------------------------------------------------------ Auslöser

/// Nach einem gelungenen Hochladen, im Lauf des Hochladens (`hochladen::danach`).
pub(super) async fn nach_hochladen(z: &Status) {
    let Some(_l) = Laeuft::versuchen(z) else { return };
    match lauf(z, Anlass::Hochladen, None, true).await {
        Ok(a) => tracing::info!(stufe = ?a.stufe, "Webspace: Abgleich nach dem Hochladen"),
        Err(f) => tracing::warn!("Webspace: kein Abgleich nach dem Hochladen: {}", f.text),
    }
}

/// Ein Abgleich als eigener Lauf; wartet auf ein laufendes Hochladen. `None`: Es läuft schon
/// einer. `reparieren` ersetzt für diesen Lauf die Einstellung.
pub async fn abgleichen(z: &Status, anlass: Anlass, reparieren: Option<bool>) -> Ergebnis<Option<Abgleich>> {
    let Some(l) = Laeuft::versuchen(z) else { return Ok(None) };
    let r = hochladen::als_lauf(z, "abgleich", lauf(z, anlass, reparieren, true)).await;
    drop(l);
    r.map(Some)
}

/// In der Hintergrundrunde (`betrieb::hintergrund_runde`): Der erste Abgleich nach dem Start des
/// Prozesses (Anlass `start`), danach alle sechs Stunden (`takt`). `None`: nicht fällig oder
/// nicht möglich.
pub async fn wenn_faellig(z: &Status) -> Ergebnis<Option<Abgleich>> {
    if voraussetzung(z).await.is_err() { return Ok(None); }
    let letzter: Option<String> = sqlx::query_scalar("SELECT begonnen FROM abgleiche ORDER BY nummer DESC LIMIT 1").fetch_optional(&z.db).await?;
    let Some(anlass) = faellig(letzter.as_deref().and_then(Zeitpunkt::rfc3339_lesen), z.gestartet, Zeitpunkt::jetzt()) else { return Ok(None) };
    abgleichen(z, anlass, None).await
}

/// Ist ein Abgleich fällig? Begann der letzte vor dem Start des Prozesses (oder gab es keinen):
/// `start`; liegt er sechs Stunden zurück: `takt`.
fn faellig(letzter: Option<Zeitpunkt>, gestartet: Zeitpunkt, jetzt: Zeitpunkt) -> Option<Anlass> {
    match letzter {
        Some(t) if t >= gestartet => ((jetzt - t).ganze_sekunden() >= TAKT_SEKUNDEN).then_some(Anlass::Takt),
        _ => Some(Anlass::Start),
    }
}

// ------------------------------------------------------------ Lauf

/// Was ein Lauf über den Webspace weiß.
struct Lage {
    web: String,
    publisher: String,
    /// Der Name des inneren `publisher/` im Web-Ordner.
    innen: Option<String>,
    /// Dateien im Web-Ordner: Pfad → (Größe, SHA-256).
    web_soll: BTreeMap<String, (u64, String)>,
    /// Dateien in `publisher/` außer `stand.json`: die festen und `.htpasswd`.
    publisher_soll: BTreeMap<String, (u64, String)>,
    stand: Vec<u8>,
    schluessel: ed25519_dalek::VerifyingKey,
    /// Der Weg über HTTPS, wenn er geht.
    netz: Option<Netz>,
    /// Warum der Inhalt über SFTP geprüft wird.
    hinweis: Option<String>,
    /// Die hochgeladene Website ist in Wartung (`website::wartung`).
    wartung: bool,
}

const SATZ_PASSWORT: &str = "Die Website verlangt ein Passwort. Der Abgleich hat den Inhalt deshalb über SFTP geprüft und sieht nicht, was der Webserver ausliefert.";
const SATZ_OHNE_HTTPS: &str = "Die Adresse der Website ist nicht über HTTPS geprüft. Der Abgleich hat den Inhalt deshalb über SFTP geprüft und sieht nicht, was der Webserver ausliefert. Prüfe die Adresse unter Website › Webspace.";

async fn lage_lesen(z: &Status, w: &webspace::Zeile) -> Ergebnis<Lage> {
    let (web, publisher) = w.wurzeln().ok_or_else(|| Fehler::konflikt("Für diese Website ist kein Webspace eingerichtet."))?;
    let ausgabe = z.konfig.daten.join(AUSGABE);
    let ordner = statik::zeiger(&ausgabe, HOCHGELADEN).ok_or_else(|| Fehler::konflikt("Es ist noch nichts übertragen."))?;
    let (soll, stand) = hochladen::soll_lesen(z, &ausgabe.join(&ordner)).await?;
    let bekannt = hochladen::bekannt(z).await?;
    let mut web_soll = BTreeMap::new();
    let mut publisher_soll = BTreeMap::new();
    for d in &soll {
        let wert = bekannt.get(&(d.ort, d.pfad.clone())).cloned().unwrap_or_else(|| (d.groesse, d.sha256.clone()));
        match d.ort {
            Ort::Web => web_soll.insert(d.pfad.clone(), wert),
            Ort::Publisher => publisher_soll.insert(d.pfad.clone(), wert),
        };
    }
    // Was die Werkstatt hochgeladen hat und noch nicht gelöscht ist, gehört ebenfalls dazu.
    for ((o, p), wert) in &bekannt {
        if *o == Ort::Web { web_soll.entry(p.clone()).or_insert_with(|| wert.clone()); }
    }
    let oeffentlich = crate::db::einstellung(&z.db, statik::EINSTELLUNG_SCHLUESSEL)
        .await?
        .and_then(|w| w.get("oeffentlich").and_then(Value::as_str).map(str::to_string))
        .ok_or_else(|| Fehler::konflikt("Der Standschlüssel dieser Website ist unbekannt."))?;
    let schluessel = stand_json::oeffentlich_lesen(&oeffentlich)?;
    let adresse = pruefung::website_adresse(z).await.ok();
    let (netz, hinweis) = if publisher_soll.contains_key(".htpasswd") {
        (None, Some(SATZ_PASSWORT.to_string()))
    } else {
        match adresse.filter(|a| w.https.is_some() && w.adresse.as_deref() == Some(a.as_str())) {
            Some(a) => (Some(Netz::neu(z, &a)?), None),
            None => (None, Some(SATZ_OHNE_HTTPS.to_string())),
        }
    };
    let wartung = tokio::fs::read_to_string(ausgabe.join(&ordner).join("web/.htaccess")).await.is_ok_and(|h| h.contains(statik::htaccess::WARTUNG));
    let innen = (w.publisher_lage.as_deref() == Some("innen")).then(|| publisher.strip_prefix(web).and_then(|r| r.strip_prefix('/')).map(str::to_string)).flatten();
    let stand = stand.bytes().map(<[u8]>::to_vec).unwrap_or_default();
    Ok(Lage { web: web.to_string(), publisher: publisher.to_string(), innen, web_soll, publisher_soll, stand, schluessel, netz, hinweis, wartung })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StandFehler {
    Fehlt,
    Gefaelscht,
    Anderer,
}

/// Was eine Prüfung fand.
#[derive(Default)]
struct Befund {
    geprueft: usize,
    /// Fremde Einträge im Web-Ordner (Pfad, Art), ein fremder Ordner als Ganzes.
    fremd: Vec<(String, Art)>,
    /// Reste abgebrochener Läufe.
    reste: Vec<String>,
    fehlend: BTreeSet<(Ort, String)>,
    veraendert: BTreeSet<(Ort, String)>,
    /// Dateien, die oben stimmen und anders ausgeliefert werden: Pfad → was kam.
    anders: BTreeMap<String, String>,
    stand: Option<StandFehler>,
    hinweis: Option<String>,
    /// Der letzte Pfad der Stichprobe.
    zeiger: Option<String>,
}

impl Befund {
    fn zu_reparieren(&self) -> bool { !self.fremd.is_empty() || !self.reste.is_empty() || !self.fehlend.is_empty() || !self.veraendert.is_empty() }
}

const STAND: &str = "stand.json";

enum Vergleich {
    Gleich,
    Anders,
    Fehlt,
}

async fn sftp_vergleich(s: &Sftp, wurzel: &str, pfad: &str, groesse: u64, sha256: &str) -> Ergebnis<Vergleich> {
    Ok(match s.pruefsumme(wurzel, pfad, groesse).await {
        Ok(None) => Vergleich::Fehlt,
        Ok(Some((g, h))) if g == groesse && h == sha256 => Vergleich::Gleich,
        Ok(Some(_)) => Vergleich::Anders,
        // Keine gewöhnliche Datei mehr (etwa eine Verknüpfung): nicht, was hochgeladen wurde.
        Err(f) if f.code == "webspace_verknuepfung" => Vergleich::Anders,
        Err(f) => return Err(f),
    })
}

/// Wird diese Datei jedes Mal geprüft (Seiten, Stile, Skripte, Feed, Sitemap, `robots.txt`,
/// `suche.json`)? Die übrigen (Bilder, Schriften, verschlüsselte Bilder) kommen reihum dran.
fn jedes_mal(pfad: &str) -> bool {
    let endung = pfad.rsplit('/').next().and_then(|n| n.rsplit_once('.')).map(|(_, e)| e.to_ascii_lowercase());
    matches!(endung.as_deref(), Some("html" | "css" | "js" | "xml" | "txt" | "json"))
}

/// Liest der Abgleich diese Datei über SFTP, weil der Webserver sie nicht herausgibt?
fn ueber_sftp(pfad: &str) -> bool { pfad == ".htaccess" || pfad == super::briefkasten::DATEI }

/// `n` Kandidaten nach dem Zeiger, reihum.
fn stichprobe<'a>(kandidaten: &[&'a str], zeiger: Option<&str>, n: usize) -> Vec<&'a str> {
    if kandidaten.len() <= n { return kandidaten.to_vec(); }
    let start = zeiger.map_or(0, |z| kandidaten.partition_point(|p| *p <= z));
    (0..n).map(|i| kandidaten[(start + i) % kandidaten.len()]).collect()
}

/// Die Adresse einer Datei auf der Website: `index.html` als Ordner, jedes Zeichen außer den
/// erlaubten als `%XX`.
fn adresse(pfad: &str) -> String {
    let (teil, ordner) = if pfad == "index.html" {
        ("", false)
    } else if let Some(o) = pfad.strip_suffix("/index.html") {
        (o, true)
    } else {
        (pfad, false)
    };
    let mut aus = String::from("/");
    for b in teil.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/!$&'()*+,;=:@".contains(&b) { aus.push(b as char) } else { aus.push_str(&format!("%{b:02X}")) }
    }
    if ordner { aus.push('/'); }
    aus
}

fn wie_ausgeliefert(a: &Auslieferung) -> String {
    match a {
        Auslieferung::Inhalt { .. } => "anderer Inhalt".into(),
        Auslieferung::Status(s) => format!("Status {s}"),
        Auslieferung::Keine(t) => t.clone(),
    }
}

/// Prüfung 1 bis 3. `nur`: nur diese Dateien auf ihren Inhalt (nach einer Reparatur), sonst alle
/// mit der Stichprobe nach `zeiger`.
async fn pruefen(s: &Sftp, l: &Lage, nur: Option<&BTreeSet<(Ort, String)>>, zeiger: Option<&str>) -> Ergebnis<Befund> {
    let mut b = Befund { hinweis: l.hinweis.clone(), ..Default::default() };
    let gewaehlt = |o: Ort, p: &str| nur.is_none_or(|n| n.contains(&(o, p.to_string())));

    // 1. Die Liste des Web-Ordners, nur in die Ordner der Website hinein und in .well-known, wenn es
    // ein gewöhnlicher Ordner ist. Die Grenze gilt schon beim Lesen einer Liste: Ein Server, der
    // ohne Ende Namen schickt, füllt nicht erst den Speicher.
    let ordner = hochladen::ordner_von(l.web_soll.keys().map(String::as_str));
    let zu_viele = || Fehler::neu(FREMDER_DIENST, "webspace_zu_viele", format!("Im Web-Ordner liegen mehr als {EINTRAEGE_MAX} Einträge; der Abgleich bricht ab."));
    let mut gesehen: HashMap<String, u64> = HashMap::new();
    let mut offen = vec![String::new()];
    let mut n = 0usize;
    while let Some(o) = offen.pop() {
        let liste = match s.auflisten_hoechstens(&l.web, &o, EINTRAEGE_MAX - n).await {
            Err(f) if f.code == "webspace_zu_viele" => return Err(zu_viele()),
            r => r?,
        };
        for e in liste {
            n += 1;
            if n > EINTRAEGE_MAX { return Err(zu_viele()); }
            if o.is_empty() && Some(e.name.as_str()) == l.innen.as_deref() { continue; }
            let pfad = if o.is_empty() { e.name.clone() } else { format!("{o}/{}", e.name) };
            match e.art {
                Art::Datei if verbindung::ist_vorlaeufig(&e.name) => b.reste.push(pfad),
                Art::Ordner if ordner.contains(&pfad) || webspace::well_known_ordner(&pfad) => offen.push(pfad),
                Art::Datei if l.web_soll.contains_key(&pfad) => {
                    gesehen.insert(pfad, e.groesse);
                }
                Art::Datei if webspace::well_known_geduldet(&pfad) => {}
                art => b.fremd.push((pfad, art)),
            }
        }
    }
    let mut inhalt: Vec<&str> = Vec::new();
    for (pfad, (g, _)) in &l.web_soll {
        match gesehen.get(pfad) {
            None => {
                b.fehlend.insert((Ort::Web, pfad.clone()));
            }
            Some(x) if x != g => {
                b.veraendert.insert((Ort::Web, pfad.clone()));
            }
            Some(_) => inhalt.push(pfad),
        }
    }

    // 2. stand.json: Bytes und Signatur.
    if gewaehlt(Ort::Publisher, STAND) {
        b.geprueft += 1;
        let fehler = match s.lesen(&l.publisher, STAND, STAND_MAX).await {
            Ok(oben) if oben == l.stand => None,
            Ok(oben) if stand_json::pruefen(&oben, &l.schluessel).is_err() => Some(StandFehler::Gefaelscht),
            Ok(_) => Some(StandFehler::Anderer),
            Err(f) if f.code == "webspace_fehlt" => Some(StandFehler::Fehlt),
            Err(f) if f.code == "webspace_zu_gross" || f.code == "webspace_verknuepfung" => Some(StandFehler::Gefaelscht),
            Err(f) => return Err(f),
        };
        if let Some(f) = fehler {
            let k = (Ort::Publisher, STAND.to_string());
            if f == StandFehler::Fehlt { b.fehlend.insert(k) } else { b.veraendert.insert(k) };
            b.stand = Some(f);
        }
    }

    // 3. Der Inhalt: publisher/ über SFTP.
    for (pfad, (g, h)) in &l.publisher_soll {
        if !gewaehlt(Ort::Publisher, pfad) { continue; }
        b.geprueft += 1;
        match sftp_vergleich(s, &l.publisher, pfad, *g, h).await? {
            Vergleich::Gleich => {}
            Vergleich::Anders => {
                b.veraendert.insert((Ort::Publisher, pfad.clone()));
            }
            Vergleich::Fehlt => {
                b.fehlend.insert((Ort::Publisher, pfad.clone()));
            }
        }
    }

    // Der Web-Ordner: jedes Mal, was Besucher lesen; reihum Bilder und Schriften.
    let auswahl: Vec<&str> = match nur {
        Some(_) => inhalt.iter().copied().filter(|p| gewaehlt(Ort::Web, p)).collect(),
        None => {
            let kandidaten: Vec<&str> = inhalt.iter().copied().filter(|p| !ueber_sftp(p) && !jedes_mal(p)).collect();
            let probe = stichprobe(&kandidaten, zeiger, STICHPROBE);
            b.zeiger = probe.last().map(|p| p.to_string());
            inhalt.iter().copied().filter(|p| ueber_sftp(p) || jedes_mal(p)).chain(probe).collect()
        }
    };
    let mut netz = l.netz.as_ref();
    for pfad in auswahl {
        let (g, h) = &l.web_soll[pfad];
        b.geprueft += 1;
        let ausgeliefert = match netz {
            // Im Wartungsmodus steht `index.html` hinter jeder gesperrten Adresse, auch hinter `/404.html`.
            Some(n) if !ueber_sftp(pfad) && !(l.wartung && pfad == "404.html") => n.auslieferung(&adresse(pfad), *g, l.wartung && pfad == "index.html").await,
            _ => Auslieferung::Keine(String::new()),
        };
        let abweichung = match ausgeliefert {
            Auslieferung::Inhalt { groesse, ref sha256 } if groesse == *g && sha256 == h => continue,
            Auslieferung::Keine(ref grund) if !grund.is_empty() => {
                // Keine Antwort über HTTPS: von hier an über SFTP, und das sagt der Abgleich.
                b.hinweis = Some(format!("Über HTTPS kam keine Antwort ({grund}). Der Abgleich hat den Inhalt deshalb über SFTP geprüft und sieht nicht, was der Webserver ausliefert."));
                netz = None;
                None
            }
            Auslieferung::Keine(_) => None,
            ref a => Some(wie_ausgeliefert(a)),
        };
        match sftp_vergleich(s, &l.web, pfad, *g, h).await? {
            Vergleich::Gleich => {
                if let Some(was) = abweichung { b.anders.insert(pfad.to_string(), was); }
            }
            Vergleich::Anders => {
                b.veraendert.insert((Ort::Web, pfad.to_string()));
            }
            Vergleich::Fehlt => {
                b.fehlend.insert((Ort::Web, pfad.to_string()));
            }
        }
    }
    b.fremd.sort_by(|x, y| x.0.cmp(&y.0));
    b.reste.sort();
    Ok(b)
}

/// Was die Reparatur unter der Sperre tat.
#[derive(Default)]
struct Reparatur {
    quarantaene: Option<String>,
    verschoben: Vec<String>,
    nicht_verschoben: Vec<String>,
    reste: usize,
}

/// Fremdes in die Quarantäne, Reste weg, und die Werkstatt vergisst Fehlendes und Verändertes,
/// damit das Hochladen es zurückbringt.
async fn aufraeumen(z: &Status, s: &Sftp, l: &Lage, b: &Befund) -> Ergebnis<Reparatur> {
    let mut r = Reparatur::default();
    for p in &b.reste {
        if s.loeschen(&l.web, p).await? { r.reste += 1; }
    }
    if !b.fremd.is_empty() {
        s.ordner_sicherstellen(&l.publisher, QUARANTAENE, RECHTE_PRIVAT).await?;
        let basis = format!("abgleich-{}", Zeitpunkt::jetzt().formatieren("%Y%m%dT%H%M%SZ"));
        let mut name = basis.clone();
        let mut i = 1;
        while s.art(&verbindung::verbinden_pfad(&l.publisher, &format!("{QUARANTAENE}/{name}"))?).await?.is_some() {
            i += 1;
            if i > 999 { return Err(Fehler::intern("In der Quarantäne ist kein Name mehr frei.")); }
            name = format!("{basis}-{i}");
        }
        let ziel = format!("{QUARANTAENE}/{name}");
        s.ordner_sicherstellen(&l.publisher, &ziel, RECHTE_PRIVAT).await?;
        r.quarantaene = Some(ziel.clone());
        for (pfad, _) in &b.fremd {
            if !statik::pfad_sicher(pfad) {
                r.nicht_verschoben.push(pfad.clone());
                continue;
            }
            match s.verschieben((&l.web, pfad), (&l.publisher, &format!("{ziel}/{pfad}")), RECHTE_PRIVAT).await {
                Ok(()) => r.verschoben.push(pfad.clone()),
                Err(f) => {
                    tracing::warn!("Abgleich: {pfad:?} ließ sich nicht in die Quarantäne verschieben: {:?}", f.text);
                    r.nicht_verschoben.push(pfad.clone());
                }
            }
        }
    }
    let mut tx = crate::db::schreiben(&z.db).await?;
    for (ort, pfad) in b.fehlend.iter().chain(&b.veraendert) {
        sqlx::query("DELETE FROM webspace_dateien WHERE ort = $1 AND pfad = $2").bind(ort.name()).bind(pfad).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(r)
}

/// Was ein Lauf erlebte, für die Auswertung.
#[derive(Default)]
struct Verlauf {
    erster: Option<Befund>,
    reparatur: Option<Reparatur>,
    reparatur_fehler: Option<Fehler>,
    zweiter: Option<Befund>,
    zweiter_fehler: Option<Fehler>,
}

/// Prüfen, reparieren, noch einmal prüfen. Ein Fehler hier heißt: Die erste Prüfung kam nicht
/// zu Ende.
async fn durchfuehren(z: &Status, reparieren: bool, v: &mut Verlauf) -> Ergebnis<()> {
    let zeiger: Option<String> = crate::db::einstellung(&z.db, EINSTELLUNG_ZEIGER).await?.and_then(|w| w.as_str().map(str::to_string));
    let (befund, reparatur) = {
        let _sperre = super::sperren(z).await;
        let (w, s) = webspace::verbinden_eingerichtet(z).await?;
        let r = async {
            let l = lage_lesen(z, &w).await?;
            let b = pruefen(&s, &l, None, zeiger.as_deref()).await?;
            let rep = if reparieren && b.zu_reparieren() { Some(aufraeumen(z, &s, &l, &b).await) } else { None };
            Ok::<_, Fehler>((b, rep))
        }
        .await;
        s.schliessen().await;
        r?
    };
    if let Some(p) = &befund.zeiger { crate::db::einstellung_setzen(&z.db, EINSTELLUNG_ZEIGER, &json!(p)).await?; }
    let nur: BTreeSet<(Ort, String)> = befund.fehlend.iter().chain(&befund.veraendert).cloned().collect();
    v.erster = Some(befund);
    match reparatur {
        None => return Ok(()),
        Some(Err(f)) => {
            v.reparatur_fehler = Some(f);
            return Ok(());
        }
        Some(Ok(r)) => v.reparatur = Some(r),
    }

    // Fehlendes und Verändertes zurück: ein Lauf des Hochladens.
    if !nur.is_empty() {
        match hochladen::hochladen_gesperrt(z).await {
            Ok(b) => {
                tracing::info!(hochgeladen = b.hochgeladen, "Abgleich: repariert ({})", b.ordner);
                hochladen::briefkasten_danach(z).await;
            }
            Err(f) => v.reparatur_fehler = Some(f),
        }
        hochladen::melden(z, |p| p.schritt = "abgleich");
    }

    // Noch einmal: die Liste und die reparierten Dateien.
    let _sperre = super::sperren(z).await;
    let r = async {
        let (w, s) = webspace::verbinden_eingerichtet(z).await?;
        let r = async {
            let l = lage_lesen(z, &w).await?;
            pruefen(&s, &l, Some(&nur), None).await
        }
        .await;
        s.schliessen().await;
        r
    }
    .await;
    match r {
        Ok(b) => v.zweiter = Some(b),
        Err(f) => v.zweiter_fehler = Some(f),
    }
    Ok(())
}

/// Stufe, Zahlen und Sätze eines Laufs.
#[derive(Debug, Default, PartialEq, Eq)]
struct Auswertung {
    stufe: Option<Stufe>,
    geprueft: usize,
    fremd: usize,
    fehlend: usize,
    veraendert: usize,
    anders: usize,
    repariert: usize,
    quarantaene: Option<String>,
    meldungen: Vec<String>,
}

fn beispiele<I: IntoIterator<Item = String>>(liste: I) -> String {
    let alle: Vec<String> = liste.into_iter().collect();
    let mut t = alle.iter().take(BEISPIELE).cloned().collect::<Vec<_>>().join(", ");
    if alle.len() > BEISPIELE { t.push_str(&format!(" und {} weitere", alle.len() - BEISPIELE)); }
    t
}

fn anzeige((ort, pfad): &(Ort, String)) -> String { if *ort == Ort::Publisher { format!("publisher/{pfad}") } else { pfad.clone() } }

fn dateien(n: usize) -> String { if n == 1 { "eine Datei".into() } else { format!("{n} Dateien") } }

fn auswerten(v: &Verlauf, fehler: Option<&Fehler>, reparieren: bool) -> Auswertung {
    let nicht_erreichbar = |f: &Fehler| matches!(f.code, "webspace_nicht_erreichbar" | "webspace_zeit");
    let Some(b) = &v.erster else {
        let Some(f) = fehler else { return Auswertung::default() };
        let stufe = if nicht_erreichbar(f) { Stufe::Gelb } else { Stufe::Rot };
        let mut satz = format!("Der Abgleich ist gescheitert: {}", f.text);
        if stufe == Stufe::Gelb { satz.push_str(" Er versucht es beim nächsten Mal wieder."); }
        return Auswertung { stufe: Some(stufe), meldungen: vec![satz], ..Default::default() };
    };
    let mut a = Auswertung { geprueft: b.geprueft, fremd: b.fremd.len(), fehlend: b.fehlend.len(), veraendert: b.veraendert.len(), ..Default::default() };
    let mut anders = b.anders.clone();
    if let Some(b2) = &v.zweiter { anders.extend(b2.anders.clone()); }
    a.anders = anders.len();

    // Was die Reparatur behob: Was die zweite Prüfung nicht mehr findet.
    let (rep_fremd, rep_dateien) = match (&v.reparatur, &v.zweiter) {
        (Some(_), Some(b2)) => {
            let noch: HashSet<&str> = b2.fremd.iter().map(|(p, _)| p.as_str()).collect();
            let fremd = b.fremd.iter().filter(|(p, _)| !noch.contains(p.as_str())).count();
            let dateien = b.fehlend.iter().chain(&b.veraendert).filter(|k| !b2.fehlend.contains(*k) && !b2.veraendert.contains(*k)).count();
            (fremd, dateien)
        }
        (Some(r), None) => (r.verschoben.len(), 0),
        _ => (0, 0),
    };
    a.repariert = rep_fremd + rep_dateien;
    a.quarantaene = v.reparatur.as_ref().and_then(|r| r.quarantaene.clone());
    let m = &mut a.meldungen;
    let dateien_gefunden = a.fehlend + a.veraendert;

    if a.fremd + dateien_gefunden + a.anders == 0 {
        m.push(format!("Der Webspace stimmt mit der Website überein: {} geprüft, nichts fehlt, nichts Fremdes liegt im Web-Ordner.", dateien(b.geprueft)));
    }

    // Fremdes.
    let fremd_anzeige = |p: &str| -> String {
        let ordner = b.fremd.iter().any(|(q, art)| q == p && *art == Art::Ordner);
        // Namen vom Server: Steuer- und Formatzeichen sichtbar, damit kein Name den Satz verdreht.
        if ordner { format!("{}/", verbindung::sichtbar(p)) } else { verbindung::sichtbar(p).into_owned() }
    };
    const WELL_KNOWN_SATZ: &str = "Publisher lässt im Web-Ordner nur die Website selbst liegen, dazu in .well-known/ die Zertifikatsprüfung des Hosters (acme-challenge/) und security.txt. Eine Bestätigung für eine Suchmaschine geht stattdessen über einen DNS-Eintrag beim Hoster.";
    match &v.reparatur {
        Some(r) if !b.fremd.is_empty() => {
            if !r.verschoben.is_empty() {
                m.push(format!(
                    "Im Web-Ordner lag Fremdes, das nicht zur Website gehört: {}. Es liegt jetzt unverändert in der Quarantäne (publisher/{}). Hast du es nicht selbst abgelegt, ändere das Passwort beim Hoster. {WELL_KNOWN_SATZ}",
                    beispiele(r.verschoben.iter().map(|p| fremd_anzeige(p))),
                    r.quarantaene.as_deref().unwrap_or(QUARANTAENE)
                ));
            }
            if !r.nicht_verschoben.is_empty() {
                m.push(format!(
                    "Im Web-Ordner liegt Fremdes, das sich nicht in die Quarantäne verschieben ließ: {}. Publisher löscht nichts Fremdes; entferne es bitte selbst, etwa im Kundenmenü des Hosters.",
                    beispiele(r.nicht_verschoben.iter().map(|p| fremd_anzeige(p)))
                ));
            }
        }
        _ if !b.fremd.is_empty() => {
            m.push(format!("Im Web-Ordner liegt Fremdes, das nicht zur Website gehört: {}. {WELL_KNOWN_SATZ}", beispiele(b.fremd.iter().map(|(p, _)| fremd_anzeige(p)))));
        }
        _ => {}
    }

    // Fehlendes und Verändertes.
    let ohne_stand = |k: &&(Ort, String)| !(k.0 == Ort::Publisher && k.1 == STAND);
    let fehlend: Vec<String> = b.fehlend.iter().filter(ohne_stand).map(anzeige).collect();
    let veraendert: Vec<String> = b.veraendert.iter().filter(ohne_stand).map(anzeige).collect();
    if !fehlend.is_empty() {
        let n = fehlend.len();
        m.push(format!("Auf dem Webspace {} {} der Website: {}.", if n == 1 { "fehlte" } else { "fehlten" }, dateien(n), beispiele(fehlend)));
    }
    if !veraendert.is_empty() {
        let n = veraendert.len();
        let wer = if n == 1 { "Eine Datei".to_string() } else { format!("{n} Dateien") };
        m.push(format!(
            "{wer} {} auf dem Webspace einen anderen Inhalt als in Publisher: {}. Hast du dort nichts von Hand geändert, ändere das Passwort beim Hoster.",
            if n == 1 { "hatte" } else { "hatten" },
            beispiele(veraendert)
        ));
    }
    match b.stand {
        Some(StandFehler::Fehlt) => m.push("Die unterschriebene Liste der Website (publisher/stand.json) fehlte auf dem Webspace.".into()),
        Some(StandFehler::Gefaelscht) => m.push("Die Liste der Website (publisher/stand.json) trägt keine gültige Unterschrift von Publisher: Jemand hat sie auf dem Webspace verändert. Ändere das Passwort beim Hoster.".into()),
        Some(StandFehler::Anderer) => m.push("Die Liste der Website (publisher/stand.json) nennt einen anderen Stand als den zuletzt übertragenen.".into()),
        None => {}
    }
    if reparieren && dateien_gefunden > 0 && v.reparatur.is_some() {
        if let Some(f) = &v.reparatur_fehler {
            m.push(format!("Die Reparatur ist gescheitert: {}", f.text));
        } else if rep_dateien == dateien_gefunden {
            m.push("Publisher hat diese Dateien neu übertragen und noch einmal geprüft; auf dem Webspace stimmen sie jetzt.".into());
        } else if v.zweiter.is_some() {
            let n = dateien_gefunden - rep_dateien;
            m.push(format!("Nach der Reparatur {} noch {} nicht. Versuche „Jetzt reparieren“ noch einmal; bleibt es so, wende dich an den Hoster.", if n == 1 { "stimmt" } else { "stimmen" }, dateien(n)));
        }
    } else if let Some(f) = &v.reparatur_fehler {
        m.push(format!("Die Reparatur ist gescheitert: {}", f.text));
    }
    if let Some(f) = &v.zweiter_fehler { m.push(format!("Die Prüfung nach der Reparatur ist gescheitert: {}", f.text)); }

    // Was der Webserver anders ausliefert.
    if !anders.is_empty() {
        m.push(format!(
            "Der Webserver liefert {} anders aus, als sie auf dem Webspace {}: {}. Das kann Publisher nicht reparieren. Wende dich an den Hoster: Vielleicht verändert der Webserver die Antworten, oder ein Zwischenspeicher hält eine alte Fassung.",
            dateien(anders.len()),
            if anders.len() == 1 { "liegt" } else { "liegen" },
            beispiele(anders.iter().map(|(p, was)| format!("{} ({was})", adresse(p))))
        ));
    }

    // Reste abgebrochener Läufe sind harmlos.
    if let Some(r) = v.reparatur.as_ref().filter(|r| r.reste > 0) {
        m.push(format!("Reste abgebrochener Läufe sind entfernt ({}).", r.reste));
    } else if !b.reste.is_empty() && v.reparatur.is_none() {
        m.push(format!("Im Web-Ordner liegen Reste abgebrochener Läufe ({}); die nächste Übertragung entfernt sie.", b.reste.len()));
    }

    let offen = (a.fremd + dateien_gefunden).saturating_sub(a.repariert);
    if !reparieren && offen > 0 {
        m.push("Die automatische Reparatur ist aus. „Jetzt reparieren“ bringt den Webspace auf den Stand in Publisher; Fremdes wandert dabei in die Quarantäne.".into());
    }
    if let Some(h) = &b.hinweis { m.push(h.clone()); }
    if let Some(f) = fehler { m.push(format!("Der Abgleich ist gescheitert: {}", f.text)); }

    let mut stufe = if b.hinweis.is_some() { Stufe::Gelb } else { Stufe::Gruen };
    if a.fremd + dateien_gefunden + a.anders > 0 || v.reparatur_fehler.is_some() || v.zweiter_fehler.is_some() { stufe = Stufe::Rot; }
    if let Some(f) = fehler { stufe = stufe.max(if nicht_erreichbar(f) { Stufe::Gelb } else { Stufe::Rot }); }
    a.stufe = Some(stufe);
    a
}

/// Ein Abgleich von Anfang bis Ende: Zeile anlegen, prüfen, reparieren, auswerten, festhalten.
/// Ein Fehler heißt: Er konnte nicht beginnen (kein Webspace, nichts hochgeladen).
async fn lauf(z: &Status, anlass: Anlass, reparieren: Option<bool>, protokollieren: bool) -> Ergebnis<Abgleich> {
    let reparieren = match reparieren {
        Some(r) => r,
        None => reparieren_an(z).await?,
    };
    let ordner = voraussetzung(z).await?;
    let nummer: i64 = sqlx::query_scalar("INSERT INTO abgleiche (anlass, ordner) VALUES ($1, $2) RETURNING nummer").bind(anlass.name()).bind(&ordner).fetch_one(&z.db).await?;
    let mut v = Verlauf::default();
    // Eine Panik (ein Programmfehler) mitten im Lauf ließe die Zeile unbeendet zurück, und der
    // Webspace zeigte still das Ergebnis des vorigen Laufs. So endet der Lauf rot mit einem Satz.
    let durchgefuehrt = futures_util::FutureExt::catch_unwind(std::panic::AssertUnwindSafe(async {
        #[cfg(debug_assertions)]
        if crate::betrieb::testpanik(z, "abgleich_lauf") {
            panic!("Testpanik im Abgleich");
        }
        durchfuehren(z, reparieren, &mut v).await
    }))
    .await;
    let fehler = match durchgefuehrt {
        Ok(r) => r.err(),
        Err(p) => {
            tracing::error!("Abgleich {nummer}: Panik: {:?}", crate::betrieb::panik_text(&*p));
            v = Verlauf::default();
            Some(Fehler::neu(
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                "panik",
                "Ein Programmfehler hat ihn abgebrochen. Der nächste Abgleich beginnt wie geplant; bleibt es dabei, starte Publisher neu. Die Einzelheiten stehen im Programmprotokoll.",
            ))
        }
    };
    if let Some(f) = &fehler { tracing::warn!("Abgleich {nummer}: {}", f.text); }
    let a = auswerten(&v, fehler.as_ref(), reparieren);
    let stufe = a.stufe.unwrap_or(Stufe::Rot);
    sqlx::query(crate::db::sql!(
        "UPDATE abgleiche SET beendet = {}, stufe = $1, geprueft = $2, fremd = $3, fehlend = $4, veraendert = $5, anders = $6, repariert = $7, \
         quarantaene = $8, meldungen = $9, fehler = $10 WHERE nummer = $11",
        crate::db::JETZT
    ))
    .bind(stufe_name(stufe))
    .bind(a.geprueft as i64)
    .bind(a.fremd as i64)
    .bind(a.fehlend as i64)
    .bind(a.veraendert as i64)
    .bind(a.anders as i64)
    .bind(a.repariert as i64)
    .bind(&a.quarantaene)
    .bind(sqlx::types::Json(&a.meldungen))
    .bind(fehler.as_ref().map(|f| f.code))
    .bind(nummer)
    .execute(&z.db)
    .await?;
    if protokollieren {
        let rot = Fehler::neu(FREMDER_DIENST, "abgleich_rot", "Der Abgleich fand Abweichungen.");
        let f = fehler.as_ref().or((stufe == Stufe::Rot).then_some(&rot));
        crate::protokoll::automatisch(&z.db, "abgleich", Some(nummer.to_string()), f).await;
    }
    nach_nummer(z, nummer).await
}

// ------------------------------------------------------------ Befehle

/// `abgleich_lesen`: der letzte Abgleich, ob einer läuft, die Einstellung und ob einer möglich ist.
pub async fn lesen(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let moeglich = voraussetzung(z).await;
    Ok(json!({
        "letzter": letzter(z).await?,
        "laeuft": laeuft(z),
        "reparieren": reparieren_an(z).await?,
        "moeglich": moeglich.is_ok(),
        "grund": moeglich.err().map(|f| f.text),
    }))
}

/// `abgleich_starten {warten?, reparieren?}`: ein Abgleich auf Knopfdruck, im Hintergrund
/// (`{gestartet}`) oder mit `warten` bis zum Ende (das Ergebnis). `reparieren` ersetzt für diesen
/// Lauf die Einstellung („Jetzt reparieren“).
pub async fn starten_befehl(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let warten: bool = arg_opt(a, "warten")?.unwrap_or(false);
    let reparieren: Option<bool> = arg_opt(a, "reparieren")?;
    let z = k.z.clone();
    voraussetzung(&z).await?;
    let Some(l) = Laeuft::versuchen(&z) else {
        if warten { return Err(Fehler::konflikt("Es läuft schon ein Abgleich. Warte, bis er fertig ist.")); }
        return Ok(json!({ "gestartet": false }));
    };
    if warten {
        // Der Befehl selbst steht im Protokoll.
        let r = hochladen::als_lauf(&z, "abgleich", lauf(&z, Anlass::Knopf, reparieren, false)).await;
        drop(l);
        return crate::befehle::wert(r?);
    }
    tokio::spawn(async move {
        if let Err(f) = hochladen::als_lauf(&z, "abgleich", lauf(&z, Anlass::Knopf, reparieren, true)).await { tracing::warn!("Abgleich: {}", f.text); }
        drop(l);
    });
    Ok(json!({ "gestartet": true }))
}

/// `abgleich_einstellungen_setzen {reparieren}`.
pub async fn einstellungen_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let reparieren: bool = arg(a, "reparieren")?;
    crate::db::einstellung_setzen(&k.z.db, EINSTELLUNG_REPARIEREN, &json!(reparieren)).await?;
    Ok(json!({ "reparieren": reparieren }))
}

// ------------------------------------------------------------ Quarantäne

/// Ein Ordner (selten eine Datei) in `publisher/quarantaene/`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct InQuarantaene {
    name: String,
    /// `einrichtung`, `abgleich`, `eingang` (Briefe) oder `unbekannt`.
    anlass: &'static str,
    zeit: Option<String>,
    art: Art,
    dateien: usize,
    bytes: u64,
    /// Die ersten Namen darin.
    namen: Vec<String>,
    loeschbar: bool,
    fehler: Option<String>,
}

/// Die Zeit im Namen (`…-20261205T101112Z`) als RFC 3339.
fn zeit_im_namen(name: &str) -> Option<String> {
    let rest = name.strip_prefix("einrichtung-").or_else(|| name.strip_prefix("abgleich-"))?;
    let z = rest.get(..16)?;
    let b = z.as_bytes();
    let ziffern = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if !(ziffern(0..8) && b[8] == b'T' && ziffern(9..15) && b[15] == b'Z') { return None; }
    Some(format!("{}-{}-{}T{}:{}:{}Z", &z[0..4], &z[4..6], &z[6..8], &z[9..11], &z[11..13], &z[13..15]))
}

/// Darf `quarantaene_loeschen` diesen Namen entfernen? Nur was die Werkstatt selbst anlegt:
/// `einrichtung-<zeit>`, `abgleich-<zeit>` (auch mit `-<n>`) und `eingang`.
pub fn loeschbar(name: &str) -> bool {
    if name == "eingang" { return true; }
    let Some(rest) = name.strip_prefix("einrichtung-").or_else(|| name.strip_prefix("abgleich-")) else { return false };
    zeit_im_namen(name).is_some() && (rest.len() == 16 || rest.get(16..17) == Some("-") && (1..=3).contains(&rest[17..].len()) && rest[17..].bytes().all(|c| c.is_ascii_digit()))
}

fn anlass_im_namen(name: &str) -> &'static str {
    if name == "eingang" {
        "eingang"
    } else if name.starts_with("einrichtung-") && zeit_im_namen(name).is_some() {
        "einrichtung"
    } else if name.starts_with("abgleich-") && zeit_im_namen(name).is_some() {
        "abgleich"
    } else {
        "unbekannt"
    }
}

/// `quarantaene_lesen`: die Ordner in `publisher/quarantaene/`, neueste zuerst, mit Anlass, Zeit,
/// Zahl und Größe der Dateien und den ersten Namen. Nur über SFTP, ohne Verknüpfungen zu folgen.
pub async fn quarantaene_lesen(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let _sperre = super::sperren(z).await;
    let (w, s) = webspace::verbinden_eingerichtet(z).await?;
    let publisher = w.publisher_ordner.clone().unwrap_or_default();
    let r = quarantaene_auflisten(&s, &publisher).await;
    s.schliessen().await;
    Ok(json!({ "ordner": r?, "pfad": format!("{publisher}/{QUARANTAENE}") }))
}

async fn quarantaene_auflisten(s: &Sftp, publisher: &str) -> Ergebnis<Vec<InQuarantaene>> {
    // Die Namen kommen vom Server und gehen sichtbar gemacht in die Oberfläche
    // (verbindung::sichtbar). Löschen lässt sich nur, was die Werkstatt selbst benannt hat
    // ([`loeschbar`]), und diese Namen ändert das nicht.
    let mut aus = Vec::new();
    for e in s.auflisten(publisher, QUARANTAENE).await? {
        let roh = e.name;
        let mut q = InQuarantaene {
            anlass: anlass_im_namen(&roh),
            zeit: zeit_im_namen(&roh),
            loeschbar: loeschbar(&roh),
            art: e.art,
            dateien: 0,
            bytes: 0,
            namen: Vec::new(),
            fehler: None,
            name: verbindung::sichtbar(&roh).into_owned(),
        };
        if q.art == Art::Ordner {
            match s.baum(publisher, &format!("{QUARANTAENE}/{roh}"), QUARANTAENE_MAX).await {
                Ok(liste) => {
                    let mut namen = Vec::new();
                    for x in liste.into_iter().filter(|x| x.art != Art::Ordner) {
                        q.dateien += 1;
                        q.bytes += x.groesse;
                        namen.push(verbindung::sichtbar(&x.name).into_owned());
                    }
                    namen.sort();
                    namen.truncate(NAMEN);
                    q.namen = namen;
                }
                Err(f) => q.fehler = Some(f.text),
            }
        } else {
            q.dateien = 1;
            q.bytes = e.groesse;
        }
        aus.push(q);
    }
    aus.sort_by(|a, b| b.zeit.cmp(&a.zeit).then_with(|| a.name.cmp(&b.name)));
    Ok(aus)
}

/// `quarantaene_loeschen {name}`: entfernt einen Ordner der Quarantäne endgültig, ohne einer
/// Verknüpfung zu folgen.
pub async fn quarantaene_loeschen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let name: String = arg(a, "name")?;
    if !loeschbar(&name) {
        return Err(Fehler::ungueltig("Diesen Eintrag der Quarantäne löscht Publisher nicht; er stammt nicht von Publisher.").mit_details(json!({ "feld": "name" })));
    }
    let z = &k.z;
    let _sperre = super::sperren(z).await;
    let (w, s) = webspace::verbinden_eingerichtet(z).await?;
    let publisher = w.publisher_ordner.clone().unwrap_or_default();
    let rel = format!("{QUARANTAENE}/{name}");
    let r = async {
        match s.art(&verbindung::verbinden_pfad(&publisher, &rel)?).await? {
            None => Err(Fehler::nicht_gefunden("Diesen Ordner gibt es in der Quarantäne nicht mehr.")),
            Some((Art::Ordner, _)) => Ok(s.ordner_entfernen(&publisher, &rel, QUARANTAENE_MAX).await?.unwrap_or(0)),
            Some(_) => {
                s.loeschen(&publisher, &rel).await?;
                Ok(1)
            }
        }
    }
    .await;
    s.schliessen().await;
    let n = r?;
    Ok(json!({ "name": name, "geloescht": n }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adressen_und_auswahl() {
        assert_eq!(adresse("index.html"), "/");
        assert_eq!(adresse("werkstatt/index.html"), "/werkstatt/");
        assert_eq!(adresse("medien/a b#c%.png"), "/medien/a%20b%23c%25.png");
        assert_eq!(adresse("über.html"), "/%C3%BCber.html");
        assert!(jedes_mal("index.html") && jedes_mal("a/website-x.css") && jedes_mal("robots.txt") && jedes_mal("suche.json") && jedes_mal("feed.xml"));
        assert!(!jedes_mal("medien/x.webp") && !jedes_mal("schrift.woff2") && !jedes_mal("x.bin") && !jedes_mal("html"));
        assert!(ueber_sftp(".htaccess") && ueber_sftp("briefkasten.php") && !ueber_sftp("a/.htaccess"));
        let k = ["a", "b", "c", "d", "e"];
        assert_eq!(stichprobe(&k, None, 2), ["a", "b"]);
        assert_eq!(stichprobe(&k, Some("b"), 2), ["c", "d"]);
        assert_eq!(stichprobe(&k, Some("d"), 3), ["e", "a", "b"]);
        assert_eq!(stichprobe(&k, Some("zz"), 2), ["a", "b"]);
        assert_eq!(stichprobe(&k[..2], Some("a"), 3), ["a", "b"]);
    }

    #[test]
    fn wann_faellig() {
        let start = Zeitpunkt::aus_utc(2026, 12, 5, 8, 0, 0).unwrap();
        let um = |h: u32, m: u32| Zeitpunkt::aus_utc(2026, 12, 5, h, m, 0).unwrap();
        assert_eq!(faellig(None, start, um(8, 1)), Some(Anlass::Start));
        assert_eq!(faellig(Some(um(7, 59)), start, um(8, 1)), Some(Anlass::Start), "vor dem Start");
        assert_eq!(faellig(Some(um(8, 5)), start, um(14, 4)), None);
        assert_eq!(faellig(Some(um(8, 5)), start, um(14, 5)), Some(Anlass::Takt));
    }

    #[test]
    fn namen_der_quarantaene() {
        for ja in ["eingang", "abgleich-20261205T101112Z", "einrichtung-20261205T101112Z", "abgleich-20261205T101112Z-2", "abgleich-20261205T101112Z-999"] {
            assert!(loeschbar(ja), "{ja}");
        }
        for nein in ["", ".", "..", "abgleich-", "abgleich-20261205T101112", "abgleich-20261205T101112Z-", "abgleich-20261205T101112Z-1000", "abgleich-20261205T101112Z/..", "../abgleich-20261205T101112Z", "eingang/x", "fremd", "abgleich-2026120xT101112Z", "abgleich-20261205T101112Z-a"] {
            assert!(!loeschbar(nein), "{nein}");
        }
        assert_eq!(zeit_im_namen("abgleich-20261205T101112Z-2").as_deref(), Some("2026-12-05T10:11:12Z"));
        assert_eq!(anlass_im_namen("einrichtung-20261205T101112Z"), "einrichtung");
        assert_eq!(anlass_im_namen("eingang"), "eingang");
        assert_eq!(anlass_im_namen("sonstwas"), "unbekannt");
    }

    #[test]
    fn auswertung() {
        // Nichts gefunden: grün; ohne HTTPS gelb.
        let leer = Verlauf { erster: Some(Befund { geprueft: 7, ..Default::default() }), ..Default::default() };
        let a = auswerten(&leer, None, true);
        assert_eq!((a.stufe, a.geprueft, a.meldungen.len()), (Some(Stufe::Gruen), 7, 1), "{a:?}");
        let gelb = Verlauf { erster: Some(Befund { hinweis: Some(SATZ_OHNE_HTTPS.into()), ..Default::default() }), ..Default::default() };
        assert_eq!(auswerten(&gelb, None, true).stufe, Some(Stufe::Gelb));

        // Gefunden und repariert: rot, mit dem, was geschah.
        let k = |p: &str| (Ort::Web, p.to_string());
        let b = Befund {
            fremd: vec![("shell.php".into(), Art::Datei), ("alt".into(), Art::Ordner)],
            fehlend: [k("a.html")].into(),
            veraendert: [k("b.html"), (Ort::Publisher, STAND.into())].into(),
            stand: Some(StandFehler::Gefaelscht),
            ..Default::default()
        };
        let r = Reparatur { quarantaene: Some("quarantaene/abgleich-20261205T101112Z".into()), verschoben: vec!["alt".into(), "shell.php".into()], ..Default::default() };
        let v = Verlauf { erster: Some(b), reparatur: Some(r), zweiter: Some(Befund::default()), ..Default::default() };
        let a = auswerten(&v, None, true);
        assert_eq!((a.stufe, a.fremd, a.fehlend, a.veraendert, a.repariert), (Some(Stufe::Rot), 2, 1, 2, 5), "{a:?}");
        let alles = a.meldungen.join(" ");
        assert!(alles.contains("alt/, shell.php") && alles.contains("Quarantäne (publisher/quarantaene/abgleich-") && alles.contains("keine gültige Unterschrift") && alles.contains("stimmen sie jetzt"), "{alles}");

        // Ohne Reparatur nur der Bericht; was anders ausgeliefert wird, bleibt rot.
        let b = Befund { fremd: vec![("x.php".into(), Art::Datei)], anders: [("index.html".to_string(), "anderer Inhalt".to_string())].into(), ..Default::default() };
        let a = auswerten(&Verlauf { erster: Some(b), ..Default::default() }, None, false);
        assert_eq!((a.stufe, a.repariert, a.anders), (Some(Stufe::Rot), 0, 1));
        let alles = a.meldungen.join(" ");
        assert!(alles.contains("„Jetzt reparieren“") && alles.contains("liefert eine Datei anders aus") && alles.contains("/ (anderer Inhalt)"), "{alles}");

        // Nicht erreichbar: gelb; ein anderer Fehler: rot.
        let f = Fehler::neu(FREMDER_DIENST, "webspace_nicht_erreichbar", "Der Webspace antwortet nicht.");
        assert_eq!(auswerten(&Verlauf::default(), Some(&f), true).stufe, Some(Stufe::Gelb));
        let f = Fehler::neu(FREMDER_DIENST, "host_schluessel_anders", "Anderer Schlüssel.");
        assert_eq!(auswerten(&Verlauf::default(), Some(&f), true).stufe, Some(Stufe::Rot));
    }
}
