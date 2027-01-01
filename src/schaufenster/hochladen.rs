//! Hochladen der Ausgabe auf den Webspace (docs/UMBAU.md › 12.3, „Hochladen“; docs/SICHERHEIT.md
//! › 8).
//!
//! **Voraussetzung.** Die Ausgabe ist aktuell und hochladbar ([`crate::statik::lage`]), und
//! `stand.json` trägt eine gültige Signatur des Standschlüssels, den die Werkstatt kennt. Hoch
//! geht nur, was `stand.json` nennt, und jede Datei wird beim Senden gegen ihre Prüfsumme geprüft.
//!
//! **Unterschied.** Soll ist die Ausgabe. Ist ist `webspace_dateien`, ergänzt um die Auflistung
//! der betroffenen Ordner auf dem Server. Hoch geht, was fehlt, eine andere Größe hat oder laut
//! Tabelle eine andere Prüfsumme. Gelöscht wird nur, was die Werkstatt selbst hochgeladen hat;
//! Fremdes bleibt liegen und wird gezählt. Reste abgebrochener Läufe (`.publisher-*.tmp`)
//! verschwinden.
//!
//! **Reihenfolge.** Die festen Dateien in `publisher/`, Dateien mit Prüfsumme im Namen, Seiten,
//! übrige Dateien, `.htpasswd`, `briefkasten.php`, `.htaccess`; dann wird gelöscht, und leere
//! Ordner verschwinden; zuletzt `stand.json`. Verlangt die Ausgabe ein Passwort für die ganze
//! Website, gehen `.htpasswd` und `.htaccess` zuerst: Dann ist nichts Neues ungeschützt oben.
//!
//! **Fortsetzen.** Jede Datei steht in `webspace_dateien`, sobald sie unter ihrem Namen liegt.
//! Bricht die Verbindung ab, lädt der nächste Lauf nur den Rest. Der Zeiger `ausgabe/hochladen`
//! hält den Ordner während des Laufs fest; am Ende zeigt `ausgabe/hochgeladen` auf ihn.

use super::verbindung::{self, Art, Ersetzt, Sftp, RECHTE_ORDNER, RECHTE_PRIVAT};
use super::webspace::{self, WELL_KNOWN};
use crate::fehler::{Ergebnis, Fehler};
use crate::statik::{self, stand_json, AKTUELL, AUSGABE, HOCHGELADEN, IM_HOCHLADEN};
use crate::web::Status;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Wo eine Datei auf dem Webspace liegt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ort {
    Web,
    Publisher,
}

impl Ort {
    pub fn name(self) -> &'static str {
        match self {
            Ort::Web => "web",
            Ort::Publisher => "publisher",
        }
    }
}

enum Quelle {
    Datei(PathBuf),
    Bytes(Vec<u8>),
}

/// Eine Datei, wie sie auf dem Webspace liegen soll.
pub(super) struct Soll {
    pub(super) ort: Ort,
    pub(super) pfad: String,
    pub(super) groesse: u64,
    pub(super) sha256: String,
    quelle: Quelle,
}

impl Soll {
    /// Die Bytes, wenn die Datei nicht aus der Ausgabe kommt (`stand.json`, feste Dateien).
    pub(super) fn bytes(&self) -> Option<&[u8]> { if let Quelle::Bytes(b) = &self.quelle { Some(b) } else { None } }
}

/// Was ein Lauf getan hat.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Bericht {
    pub uebertragung: i64,
    pub ordner: String,
    pub hochgeladen: usize,
    pub unveraendert: usize,
    pub geloescht: usize,
    pub ordner_entfernt: usize,
    pub bytes: u64,
    /// Dateien und Ordner im Web-Ordner, die nicht von der Werkstatt stammen (bleiben liegen).
    pub fremd: usize,
    /// Dateien, die mangels `posix-rename` kurz fehlten.
    pub mit_luecke: usize,
    /// Entfernte Reste abgebrochener Läufe.
    pub reste: usize,
}

/// Wie weit der laufende Lauf ist.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Fortschritt {
    pub ordner: String,
    /// `verbinden`, `vergleichen`, `hochladen`, `loeschen`, `abschliessen`, `briefkasten`, `pruefen`,
    /// `abgleich`, `notfall`
    pub schritt: &'static str,
    pub dateien: usize,
    pub erledigt: usize,
    pub bytes: u64,
    pub bytes_gesamt: u64,
}

fn fortschritte() -> &'static Mutex<HashMap<PathBuf, Fortschritt>> {
    static F: OnceLock<Mutex<HashMap<PathBuf, Fortschritt>>> = OnceLock::new();
    F.get_or_init(Default::default)
}

/// Der Fortschritt des laufenden Laufs dieser Website, wenn einer läuft.
pub fn fortschritt(z: &Status) -> Option<Fortschritt> { fortschritte().lock().unwrap_or_else(|e| e.into_inner()).get(&z.konfig.datenbank()).cloned() }

pub(super) fn melden(z: &Status, f: impl FnOnce(&mut Fortschritt)) {
    if let Some(p) = fortschritte().lock().unwrap_or_else(|e| e.into_inner()).get_mut(&z.konfig.datenbank()) { f(p); }
}

/// Die Läufe einer Website (nach dem Pfad ihrer Datenbank): Es läuft immer nur einer. Wer während
/// eines Laufs einen bestellt, setzt `nochmal`; dann folgt ein weiterer mit dem neuesten Stand.
#[derive(Default)]
struct Laeufe {
    sperre: Arc<tokio::sync::Mutex<()>>,
    nochmal: AtomicBool,
}

fn laeufe(z: &Status) -> Arc<Laeufe> {
    static L: OnceLock<Mutex<HashMap<PathBuf, Arc<Laeufe>>>> = OnceLock::new();
    L.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).entry(z.konfig.datenbank()).or_default().clone()
}

/// Der laufende Lauf einer Website; hält seinen Eintrag im Fortschritt.
struct Laufend {
    schluessel: PathBuf,
    _sperre: tokio::sync::OwnedMutexGuard<()>,
}

impl Laufend {
    fn mit(z: &Status, sperre: tokio::sync::OwnedMutexGuard<()>) -> Laufend {
        let schluessel = z.konfig.datenbank();
        fortschritte().lock().unwrap_or_else(|e| e.into_inner()).insert(schluessel.clone(), Fortschritt { schritt: "verbinden", ..Default::default() });
        Laufend { schluessel, _sperre: sperre }
    }

    /// `None`, wenn für diese Website schon ein Lauf läuft.
    fn versuchen(z: &Status) -> Option<Laufend> { laeufe(z).sperre.clone().try_lock_owned().ok().map(|g| Laufend::mit(z, g)) }

    /// Wartet, bis ein laufender Lauf fertig ist.
    async fn warten(z: &Status) -> Laufend {
        let g = laeufe(z).sperre.clone().lock_owned().await;
        Laufend::mit(z, g)
    }
}

impl Drop for Laufend {
    // Der Eintrag geht vor der Sperre: Der nächste Lauf legt seinen erst danach an.
    fn drop(&mut self) { fortschritte().lock().unwrap_or_else(|e| e.into_inner()).remove(&self.schluessel); }
}

/// Wartet, bis kein Lauf dieser Website mehr läuft (für Tests und das Schließen).
pub async fn abwarten(z: &Status) { drop(laeufe(z).sperre.clone().lock_owned().await); }

/// Wartet, bis kein Lauf dieser Website mehr läuft, und hält jeden weiteren an, solange die
/// Antwort besteht (Zurücksetzen der Website).
pub(crate) async fn anhalten(z: &Status) -> tokio::sync::OwnedMutexGuard<()> { laeufe(z).sperre.clone().lock_owned().await }

/// Führt `f` als Lauf dieser Website aus (der Abgleich): Es wartet auf einen laufenden Lauf, und
/// solange `f` läuft, lädt nichts hoch. Wer währenddessen ein Hochladen bestellt, bekommt es
/// danach. `f` darf [`hochladen_gesperrt`] rufen, nie [`hochladen`].
pub(super) async fn als_lauf<T>(z: &Status, schritt: &'static str, f: impl std::future::Future<Output = T>) -> T {
    let l = laeufe(z);
    let laufend = Laufend::warten(z).await;
    melden(z, |p| p.schritt = schritt);
    let r = f.await;
    drop(laufend);
    if l.nochmal.load(Ordering::SeqCst) { im_hintergrund(z); }
    r
}

/// Trägt der Name eine Prüfsumme (wie `htaccess::MIT_PRUEFSUMME`)? Solche Dateien ändern sich nie
/// und gehen zuerst hinaus, damit jede neue Seite sie schon vorfindet.
pub fn mit_pruefsumme(name: &str) -> bool {
    let Some((stamm, endung)) = name.rsplit_once('.') else { return false };
    if !["css", "js", "woff2", "jpg", "png", "gif", "webp", "bin"].contains(&endung) { return false; }
    let b = stamm.as_bytes();
    if b.len() < 64 { return false; }
    (0..=b.len() - 64).any(|i| {
        let hex = b[i..i + 64].iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c));
        let (vor, nach) = (&stamm[..i], &stamm[i + 64..]);
        let vor_ok = vor.is_empty() || (vor.len() >= 2 && vor.ends_with('-') && vor[..vor.len() - 1].bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'));
        let nach_ok = nach.is_empty() || (nach.len() >= 2 && nach.starts_with('-') && nach[1..].bytes().all(|c| c.is_ascii_digit()));
        hex && vor_ok && nach_ok
    })
}

/// Der Rang einer Datei in der Reihenfolge (kleiner zuerst).
fn rang(ort: Ort, pfad: &str, passwort: bool) -> u8 {
    let name = pfad.rsplit('/').next().unwrap_or(pfad);
    let fest = webspace::publisher_feste_dateien(uuid::Uuid::nil()).iter().any(|(n, _)| *n == pfad);
    match (ort, pfad) {
        (Ort::Publisher, _) if fest => 0,
        (Ort::Publisher, ".htpasswd") if passwort => 1,
        (Ort::Web, ".htaccess") if passwort => 2,
        _ if mit_pruefsumme(name) => 3,
        (Ort::Web, p) if p.ends_with(".html") => 4,
        (Ort::Publisher, ".htpasswd") => 6,
        (Ort::Web, "briefkasten.php") => 7,
        (Ort::Web, ".htaccess") => 8,
        _ => 5,
    }
}

/// Alle Ordner auf dem Weg zu den Pfaden, die Wurzel (``) eingeschlossen.
pub(super) fn ordner_von<'a>(pfade: impl Iterator<Item = &'a str>) -> BTreeSet<String> {
    let mut o = BTreeSet::from([String::new()]);
    for p in pfade {
        let mut e = verbindung::elternordner(p);
        while !e.is_empty() && o.insert(e.to_string()) { e = verbindung::elternordner(e); }
    }
    o
}

/// Lädt die aktuelle Ausgabe hoch (unter der Sperre des Webspace). Läuft schon ein Lauf, wartet
/// es auf ihn und lädt danach den neuesten Stand.
pub async fn hochladen(z: &Status) -> Ergebnis<Bericht> {
    let l = laeufe(z);
    let laufend = Laufend::warten(z).await;
    // Dieser Lauf liest die Ausgabe erst jetzt: Ein bestellter weiterer Lauf ist damit erledigt.
    l.nochmal.store(false, Ordering::SeqCst);
    let r = hochladen_gesperrt(z).await;
    if r.is_ok() { danach(z).await; }
    drop(laufend);
    if l.nochmal.load(Ordering::SeqCst) { im_hintergrund(z); }
    r
}

/// Nach einem gelungenen Hochladen; ein Fehler hier ändert am Hochladen nichts, die Ergebnisse
/// stehen in `webspace_lesen`, `briefkasten_lesen` und `abgleich_lesen`:
///
/// 1. Der Schlüssel in `briefkasten.php` gilt als hochgeladen.
/// 2. Ist `briefkasten.php` neu oder anders als bei der letzten Probe, läuft die Probe
///    (`probe::nach_hochladen`). Kommt oder geht dadurch das Formular, wird die Website neu gebaut
///    und noch einmal hochgeladen.
/// 3. Die Selbstprüfung, wenn die Adresse geprüft ist.
/// 4. Der Abgleich (`abgleich::nach_hochladen`).
/// 5. Die Notfallsicherung, wenn sie fällig ist (`notfall::nach_hochladen`).
async fn danach(z: &Status) {
    // Bei Cloudflare Pages gibt es nichts davon (`cloudflare`): Die Veröffentlichung ist bestätigt.
    if !matches!(super::cloudflare::zeile(z).await, Ok(None)) { return; }
    // Wurde die Website-Funktion während des Laufs ausgeschaltet, endet er hier: Probe,
    // Selbstprüfung, Abgleich und Notfallsicherung bauten sonst neue Verbindungen auf.
    if !z.website_an() { return; }
    briefkasten_danach(z).await;
    if !z.website_an() { return; }
    let geprueft = matches!(webspace::zeile(z).await, Ok(Some(w)) if w.adresse_geprueft.is_some());
    if geprueft {
        melden(z, |p| p.schritt = "pruefen");
        match super::pruefung::selbstpruefung(z).await {
            Ok(p) => tracing::info!(stufe = ?p.stufe, "Webspace: Selbstprüfung"),
            Err(f) => tracing::warn!("Webspace: Selbstprüfung gescheitert: {}", f.text),
        }
    }
    if !z.website_an() { return; }
    melden(z, |p| p.schritt = "abgleich");
    super::abgleich::nach_hochladen(z).await;
    if !z.website_an() { return; }
    super::notfall::nach_hochladen(z).await;
}

/// Schritte 1 und 2 von [`danach`]; auch nach der Reparatur durch den Abgleich. Höchstens drei
/// Runden: Bestätigt die Werkstatt die Sperre von `publisher/` im Web-Ordner erst jetzt, geht
/// `briefkasten.php` mit dem nächsten Hochladen hinaus, die Probe folgt ihm, und mit ihr kommt das
/// Formular im dritten.
pub(super) async fn briefkasten_danach(z: &Status) {
    if let Err(f) = super::briefkasten::hochgeladen_merken(z).await { tracing::warn!("Briefkasten: {}", f.text); }
    for _ in 0..3 {
        if !z.website_an() { break; }
        melden(z, |p| p.schritt = "briefkasten");
        match super::probe::nach_hochladen(z).await {
            Ok(false) => break,
            Ok(true) => {
                statik::nachziehen(z).await;
                melden(z, |p| p.schritt = "verbinden");
                match hochladen_gesperrt(z).await {
                    Ok(b) => {
                        tracing::info!(hochgeladen = b.hochgeladen, "Webspace: nach der Probe des Briefkastens {} hochgeladen", b.ordner);
                        if let Err(f) = super::briefkasten::hochgeladen_merken(z).await { tracing::warn!("Briefkasten: {}", f.text); }
                    }
                    Err(f) => {
                        tracing::warn!("Webspace: Hochladen nach der Probe des Briefkastens gescheitert: {}", f.text);
                        break;
                    }
                }
            }
            Err(f) => {
                tracing::warn!("Briefkasten: Probe gescheitert: {}", f.text);
                break;
            }
        }
    }
}

/// Lädt im Hintergrund hoch. `true`: Ein Lauf hat begonnen. `false`: Es läuft schon einer; nach
/// ihm folgt ein weiterer, der lädt, was sich inzwischen geändert hat. Bei ausgeschalteter
/// Website-Funktion beginnt keiner und wird keiner bestellt (`false`).
pub fn im_hintergrund(z: &Status) -> bool {
    if !z.website_an() { return false; }
    let l = laeufe(z);
    l.nochmal.store(true, Ordering::SeqCst);
    let Some(laufend) = Laufend::versuchen(z) else { return false };
    let z = z.clone();
    tokio::spawn(async move {
        while l.nochmal.swap(false, Ordering::SeqCst) {
            match hochladen_gesperrt(&z).await {
                Ok(b) => {
                    tracing::info!(hochgeladen = b.hochgeladen, geloescht = b.geloescht, fremd = b.fremd, "Webspace: {} hochgeladen", b.ordner);
                    danach(&z).await;
                }
                Err(f) => tracing::warn!("Webspace: Hochladen gescheitert: {}", f.text),
            }
            melden(&z, |p| *p = Fortschritt { schritt: "verbinden", ..Default::default() });
        }
        drop(laufend);
        // Kam die Bestellung, nachdem die Schleife geendet hatte, aber vor der Sperre frei war?
        if l.nochmal.load(Ordering::SeqCst) { im_hintergrund(&z); }
    });
    true
}

/// Ein Lauf des Hochladens; nimmt selbst die Sperre des Webspace. Nur innerhalb eines Laufs
/// ([`Laufend`], [`als_lauf`]). Bei ausgeschalteter Website-Funktion 409 `website_aus`, bevor
/// irgendetwas gelesen, vermerkt oder verbunden wird: Jeder Weg zum Hochladen führt hier durch.
pub(super) async fn hochladen_gesperrt(z: &Status) -> Ergebnis<Bericht> {
    z.website_noetig()?;
    let _sperre = super::sperren(z).await;
    // Noch einmal unter der Sperre: Solange dieser Lauf auf sie wartete, kann jemand die
    // Website-Funktion ausgeschaltet haben.
    z.website_noetig()?;
    let lage = statik::lage(z).await?;
    let ordner = lage.ordner.ok_or_else(|| Fehler::konflikt("Es gibt noch keine erzeugte Website. Veröffentliche sie zuerst."))?;
    if let Some(f) = lage.fehler { return Err(Fehler::konflikt(format!("Die Website ließ sich nicht erzeugen: {f}"))); }
    if lage.veraltet { return Err(Fehler::konflikt("Die erzeugte Website ist nicht auf dem neuesten Stand. Veröffentliche sie noch einmal.")); }
    if let Some(g) = lage.nicht_hochladbar { return Err(Fehler::konflikt(g)); }
    let ausgabe = z.konfig.daten.join(AUSGABE);
    {
        // Unter der Sperre der Ablage: Kein Bau räumt den Ordner weg, solange er hochgeht.
        let _ablage = crate::website::ablage_sperren(z).await;
        if statik::zeiger(&ausgabe, AKTUELL).as_deref() != Some(ordner.as_str()) {
            return Err(Fehler::konflikt("Die erzeugte Website hat sich gerade geändert. Versuche es noch einmal."));
        }
        statik::zeiger_setzen(&ausgabe, IM_HOCHLADEN, &ordner)?;
    }
    melden(z, |p| p.ordner = ordner.clone());
    // Der Vermerk „geht gerade hoch“ verschwindet auf jedem Weg hinaus, auch wenn die Datenbank
    // die Übertragung nicht vermerken kann: Sonst hielte das Aufräumen diesen Ordner fest.
    let vermerk_weg = || {
        let _ = std::fs::remove_file(ausgabe.join(IM_HOCHLADEN));
    };
    let id: i64 = match sqlx::query_scalar("INSERT INTO uebertragungen (ordner) VALUES ($1) RETURNING id").bind(&ordner).fetch_one(&z.db).await {
        Ok(id) => id,
        Err(f) => {
            vermerk_weg();
            return Err(f.into());
        }
    };
    let mut bericht = Bericht { uebertragung: id, ordner: ordner.clone(), ..Default::default() };
    let r = match super::cloudflare::zeile(z).await {
        Ok(Some(c)) => super::cloudflare::lauf(z, &c, &ausgabe.join(&ordner), &mut bericht).await,
        Ok(None) => lauf(z, &ausgabe.join(&ordner), &mut bericht).await,
        Err(f) => Err(f),
    };
    let vermerkt = sqlx::query(crate::db::sql!(
        "UPDATE uebertragungen SET beendet = {}, hochgeladen = $1, geloescht = $2, bytes = $3, fremd = $4, mit_luecke = $5, fehler = $6 WHERE id = $7",
        crate::db::JETZT
    ))
    .bind(bericht.hochgeladen as i64)
    .bind(bericht.geloescht as i64)
    .bind(bericht.bytes as i64)
    .bind(bericht.fremd as i64)
    .bind(bericht.mit_luecke as i64)
    .bind(r.as_ref().err().map(|f| f.code))
    .bind(id)
    .execute(&z.db)
    .await;
    // Als hochgeladen gilt der Ordner nur, wenn auch die Datenbank es weiß.
    let gemerkt = if r.is_ok() && vermerkt.is_ok() { statik::zeiger_setzen(&ausgabe, HOCHGELADEN, &ordner) } else { Ok(()) };
    vermerk_weg();
    vermerkt?;
    gemerkt?;
    r.map(|()| bericht)
}

/// Die Dateien der Ausgabe, wie `stand.json` sie nennt, und die von `publisher/`.
pub(super) async fn soll_lesen(z: &Status, basis: &std::path::Path) -> Ergebnis<(Vec<Soll>, Soll)> {
    let stand = tokio::fs::read(basis.join("publisher").join("stand.json")).await?;
    let oeffentlich = crate::db::einstellung(&z.db, statik::EINSTELLUNG_SCHLUESSEL)
        .await?
        .and_then(|w| w.get("oeffentlich").and_then(Value::as_str).map(str::to_string))
        .ok_or_else(|| Fehler::konflikt("Der Standschlüssel dieser Website ist unbekannt."))?;
    let liste = stand_json::pruefen(&stand, &stand_json::oeffentlich_lesen(&oeffentlich)?)?;
    let website = webspace::website(z).await?;
    if liste.website != website { return Err(Fehler::konflikt("stand.json gehört zu einer anderen Website.")); }
    let mut soll = Vec::new();
    for d in liste.dateien {
        if !statik::pfad_sicher(&d.pfad) { return Err(Fehler::intern(format!("stand.json nennt einen ungültigen Pfad: {}", d.pfad))); }
        let quelle = Quelle::Datei(basis.join("web").join(&d.pfad));
        soll.push(Soll { ort: Ort::Web, pfad: d.pfad, groesse: d.groesse, sha256: d.sha256, quelle });
    }
    for (name, bytes) in webspace::publisher_feste_dateien(website) {
        soll.push(Soll { ort: Ort::Publisher, pfad: name.into(), groesse: bytes.len() as u64, sha256: statik::sha256(&bytes), quelle: Quelle::Bytes(bytes) });
    }
    if let Ok(h) = tokio::fs::read(basis.join("publisher").join(".htpasswd")).await {
        soll.push(Soll { ort: Ort::Publisher, pfad: ".htpasswd".into(), groesse: h.len() as u64, sha256: statik::sha256(&h), quelle: Quelle::Bytes(h) });
    }
    let stand_json = Soll { ort: Ort::Publisher, pfad: "stand.json".into(), groesse: stand.len() as u64, sha256: statik::sha256(&stand), quelle: Quelle::Bytes(stand) };
    Ok((soll, stand_json))
}

async fn lauf(z: &Status, basis: &std::path::Path, b: &mut Bericht) -> Ergebnis<()> {
    let (soll, stand_json) = soll_lesen(z, basis).await?;
    let (w, s) = webspace::verbinden_eingerichtet(z).await?;
    let r = uebertragen(z, &w, &s, &soll, stand_json, b).await;
    s.schliessen().await;
    r
}

/// Was die Werkstatt hochgeladen hat (Ort, Pfad) → (Größe, SHA-256).
pub(super) async fn bekannt(z: &Status) -> Ergebnis<BTreeMap<(Ort, String), (u64, String)>> {
    let zeilen: Vec<(String, String, i64, String)> = sqlx::query_as("SELECT ort, pfad, groesse, sha256 FROM webspace_dateien").fetch_all(&z.db).await?;
    Ok(zeilen.into_iter().map(|(o, p, g, s)| ((if o == "web" { Ort::Web } else { Ort::Publisher }, p), (g as u64, s))).collect())
}

async fn eingetragen(z: &Status, d: &Soll) -> Ergebnis<()> {
    sqlx::query(
        "INSERT INTO webspace_dateien (ort, pfad, groesse, sha256) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (ort, pfad) DO UPDATE SET groesse = excluded.groesse, sha256 = excluded.sha256, hochgeladen = excluded.hochgeladen",
    )
    .bind(d.ort.name())
    .bind(&d.pfad)
    .bind(d.groesse as i64)
    .bind(&d.sha256)
    .execute(&z.db)
    .await?;
    Ok(())
}

async fn senden(s: &Sftp, wurzel: &str, ort: Ort, d: &Soll) -> Ergebnis<Ersetzt> {
    let rechte = if ort == Ort::Web { RECHTE_ORDNER } else { RECHTE_PRIVAT };
    match &d.quelle {
        Quelle::Bytes(b) => {
            let mut q = b.as_slice();
            s.schreiben(wurzel, &d.pfad, &mut q, d.groesse, &d.sha256, rechte).await
        }
        Quelle::Datei(p) => {
            let mut f = tokio::fs::File::open(p).await.map_err(|e| Fehler::intern(format!("Eine Datei der Ausgabe fehlt ({}): {e}. Erzeuge die Website neu.", d.pfad)))?;
            s.schreiben(wurzel, &d.pfad, &mut f, d.groesse, &d.sha256, rechte).await
        }
    }
}

async fn uebertragen(z: &Status, w: &webspace::Zeile, s: &Sftp, soll: &[Soll], stand_json: Soll, b: &mut Bericht) -> Ergebnis<()> {
    let Some((web, publisher)) = w.wurzeln() else { return Err(Fehler::intern("Der Webspace ist nicht eingerichtet.")) };
    let wurzel = |o: Ort| if o == Ort::Web { web } else { publisher };
    // Das innere publisher/ gehört nie zur Website, ebenso wenig .well-known als gewöhnlicher Ordner
    // mit dem, was Hoster dort brauchen (webspace::well_known_geduldet).
    let innen = (w.publisher_lage.as_deref() == Some("innen")).then(|| publisher.strip_prefix(web).and_then(|r| r.strip_prefix('/'))).flatten();
    melden(z, |p| p.schritt = "vergleichen");

    // Ist: Tabelle und Auflistung der betroffenen Ordner (Eltern vor Kindern).
    let bekannt = bekannt(z).await?;
    let soll_pfade: std::collections::HashSet<(Ort, &str)> = soll.iter().map(|d| (d.ort, d.pfad.as_str())).collect();
    let mut oben: HashMap<(Ort, String), (Art, u64)> = HashMap::new();
    let mut reste: Vec<(Ort, String)> = Vec::new();
    let mut fremd = 0usize;
    for ort in [Ort::Web, Ort::Publisher] {
        let pfade = soll.iter().filter(|d| d.ort == ort).map(|d| d.pfad.as_str()).chain(bekannt.keys().filter(|(o, _)| *o == ort).map(|(_, p)| p.as_str()));
        let ordner = ordner_von(pfade);
        let mut sortiert: Vec<&String> = ordner.iter().collect();
        sortiert.sort_by_key(|o| (o.matches('/').count() + usize::from(!o.is_empty()), (*o).clone()));
        for o in sortiert {
            for e in s.auflisten(wurzel(ort), o).await? {
                let pfad = if o.is_empty() { e.name.clone() } else { format!("{o}/{}", e.name) };
                if verbindung::ist_vorlaeufig(&e.name) && e.art == Art::Datei {
                    reste.push((ort, pfad));
                    continue;
                }
                let eigen = soll_pfade.contains(&(ort, pfad.as_str())) || bekannt.contains_key(&(ort, pfad.clone())) || ordner.contains(&pfad);
                let ausgenommen = ort == Ort::Publisher
                    || (o.is_empty() && ((e.name == WELL_KNOWN && e.art == Art::Ordner) || Some(e.name.as_str()) == innen))
                    || (e.art == Art::Datei && webspace::well_known_geduldet(&pfad));
                if !eigen && !ausgenommen { fremd += 1; }
                oben.insert((ort, pfad), (e.art, e.groesse));
            }
        }
    }
    b.fremd = fremd;

    // Was hoch muss, in der Reihenfolge der Sicherheit.
    let passwort = soll.iter().any(|d| d.ort == Ort::Publisher && d.pfad == ".htpasswd");
    let mut hoch: Vec<&Soll> = Vec::new();
    for d in soll.iter() {
        match oben.get(&(d.ort, d.pfad.clone())) {
            Some((Art::Datei, g)) if *g == d.groesse && bekannt.get(&(d.ort, d.pfad.clone())).is_some_and(|(bg, bs)| *bg == d.groesse && *bs == d.sha256) => b.unveraendert += 1,
            None | Some((Art::Datei, _)) => hoch.push(d),
            Some((Art::Ordner, _)) => {
                return Err(Fehler::neu(
                    crate::fehler::FREMDER_DIENST,
                    "webspace_belegt",
                    format!("Auf dem Webspace ist {}/{} ein Ordner, die Website braucht dort eine Datei. Publisher löscht keinen fremden Ordner; entferne ihn bitte selbst.", wurzel(d.ort), d.pfad),
                ));
            }
            Some(_) => {
                return Err(Fehler::neu(
                    crate::fehler::FREMDER_DIENST,
                    "webspace_verknuepfung",
                    format!("Auf dem Webspace ist {}/{} keine gewöhnliche Datei (etwa eine Verknüpfung). Publisher schreibt dort nicht.", wurzel(d.ort), d.pfad),
                ));
            }
        }
    }
    hoch.sort_by(|x, y| (rang(x.ort, &x.pfad, passwort), x.ort, &x.pfad).cmp(&(rang(y.ort, &y.pfad, passwort), y.ort, &y.pfad)));
    let gesamt: u64 = hoch.iter().map(|d| d.groesse).sum::<u64>() + stand_json.groesse;
    melden(z, |p| {
        p.schritt = "hochladen";
        p.dateien = hoch.len() + 1;
        p.bytes_gesamt = gesamt;
    });

    // Reste weg, dann hoch.
    for (ort, pfad) in &reste {
        if s.loeschen(wurzel(*ort), pfad).await? { b.reste += 1; }
    }
    for d in hoch {
        if senden(s, wurzel(d.ort), d.ort, d).await? == Ersetzt::MitLuecke { b.mit_luecke += 1; }
        eingetragen(z, d).await?;
        b.hochgeladen += 1;
        b.bytes += d.groesse;
        let (n, by) = (b.hochgeladen, b.bytes);
        melden(z, |p| {
            p.erledigt = n;
            p.bytes = by;
        });
    }

    // Löschen, was die Werkstatt hochgeladen hat und nicht mehr gebraucht wird.
    melden(z, |p| p.schritt = "loeschen");
    let gebraucht: BTreeSet<(Ort, &str)> = soll.iter().map(|d| (d.ort, d.pfad.as_str())).chain([(Ort::Publisher, "stand.json")]).collect();
    let mut leer_werden: BTreeSet<(Ort, String)> = BTreeSet::new();
    for (ort, pfad) in bekannt.keys() {
        if gebraucht.contains(&(*ort, pfad.as_str())) { continue; }
        if matches!(oben.get(&(*ort, pfad.clone())), Some((Art::Datei, _))) && s.loeschen(wurzel(*ort), pfad).await? {
            b.geloescht += 1;
        }
        sqlx::query("DELETE FROM webspace_dateien WHERE ort = $1 AND pfad = $2").bind(ort.name()).bind(pfad).execute(&z.db).await?;
        let mut e = verbindung::elternordner(pfad);
        while !e.is_empty() {
            leer_werden.insert((*ort, e.to_string()));
            e = verbindung::elternordner(e);
        }
    }
    let soll_ordner: BTreeSet<(Ort, String)> = [Ort::Web, Ort::Publisher]
        .into_iter()
        .flat_map(|o| ordner_von(soll.iter().filter(|d| d.ort == o).map(|d| d.pfad.as_str())).into_iter().map(move |p| (o, p)))
        .collect();
    let mut leer: Vec<(Ort, String)> = leer_werden.into_iter().filter(|o| !soll_ordner.contains(o)).collect();
    leer.sort_by_key(|(_, p)| std::cmp::Reverse(p.matches('/').count()));
    for (ort, pfad) in leer {
        if s.ordner_entfernen_wenn_leer(wurzel(ort), &pfad).await? { b.ordner_entfernt += 1; }
    }

    // Zuletzt stand.json: Erst jetzt gilt der neue Stand als oben.
    melden(z, |p| p.schritt = "abschliessen");
    let schluessel = (Ort::Publisher, stand_json.pfad.clone());
    let gleich = matches!(oben.get(&schluessel), Some((Art::Datei, g)) if *g == stand_json.groesse)
        && bekannt.get(&schluessel).is_some_and(|(g, h)| *g == stand_json.groesse && *h == stand_json.sha256);
    if gleich {
        b.unveraendert += 1;
    } else {
        if senden(s, publisher, Ort::Publisher, &stand_json).await? == Ersetzt::MitLuecke { b.mit_luecke += 1; }
        eingetragen(z, &stand_json).await?;
        b.hochgeladen += 1;
        b.bytes += stand_json.groesse;
    }
    Ok(())
}

/// Der letzte Lauf (für die Oberfläche).
pub async fn letzter(z: &Status) -> Ergebnis<Option<Value>> {
    type Zeile = (i64, String, String, Option<String>, i64, i64, i64, i64, i64, Option<String>);
    let r: Option<Zeile> = sqlx::query_as("SELECT id, ordner, begonnen, beendet, hochgeladen, geloescht, bytes, fremd, mit_luecke, fehler FROM uebertragungen ORDER BY id DESC LIMIT 1")
        .fetch_optional(&z.db)
        .await?;
    Ok(r.map(|(id, ordner, begonnen, beendet, hochgeladen, geloescht, bytes, fremd, mit_luecke, fehler)| {
        serde_json::json!({
            "id": id, "ordner": ordner, "begonnen": begonnen, "beendet": beendet, "hochgeladen": hochgeladen, "geloescht": geloescht,
            "bytes": bytes, "fremd": fremd, "mitLuecke": mit_luecke, "fehler": fehler,
        })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_mit_pruefsumme_wie_in_htaccess() {
        let h = "0123456789abcdef".repeat(4);
        for ja in [format!("{h}.png"), format!("website-{h}.css"), format!("medien-{h}-640.webp"), format!("a-b-{h}-12.js"), format!("{h}.bin")] {
            assert!(mit_pruefsumme(&ja), "{ja}");
        }
        for nein in [format!("{h}.html"), format!("{h}.PNG"), format!("-{h}.png"), format!("Web-{h}.css"), format!("{h}-.png"), format!("{h}-a.png"), "index.html".into(), format!("{}.png", &h[..63])] {
            assert!(!mit_pruefsumme(&nein), "{nein}");
        }
    }

    #[test]
    fn reihenfolge() {
        let h = "a".repeat(64);
        let bild = format!("medien/{h}.png");
        let mut pfade = [
            (Ort::Web, ".htaccess"), (Ort::Web, "briefkasten.php"), (Ort::Publisher, ".htpasswd"),
            (Ort::Web, "robots.txt"), (Ort::Web, "index.html"), (Ort::Web, bild.as_str()), (Ort::Publisher, ".publisher-website"),
        ];
        pfade.sort_by_key(|(o, p)| rang(*o, p, false));
        let namen: Vec<&str> = pfade.iter().map(|(_, p)| *p).collect();
        assert_eq!(namen, [".publisher-website", bild.as_str(), "index.html", "robots.txt", ".htpasswd", "briefkasten.php", ".htaccess"]);
        // Mit Passwort zuerst .htpasswd und .htaccess.
        pfade.sort_by_key(|(o, p)| rang(*o, p, true));
        assert_eq!(pfade[1..3].iter().map(|(_, p)| *p).collect::<Vec<_>>(), [".htpasswd", ".htaccess"]);
        assert_eq!(ordner_von(["a/b/c.html", "d.html"].into_iter()), BTreeSet::from(["".into(), "a".into(), "a/b".into()]));
    }
}
