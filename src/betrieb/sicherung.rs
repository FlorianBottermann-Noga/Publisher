//! Sicherungen: Datenbank, Dateien und Schlüssel einer Website, verschlüsselt mit age (X25519)
//! und signiert mit Ed25519.
//!
//! Eine Sicherung ist eine age-Datei (`<id>.age`) mit einem tar.gz darin (Format 4, ab 1.0.0), in
//! genau dieser Reihenfolge:
//!
//! ```text
//! schluessel.json    {format, eintraege: [{name, wert}]}: die Einträge des Schlüsselbunds, die die
//!                    Datenbank kennt (Base64), nie der Wiederherstellungsschlüssel
//! datenbank.sqlite   Schnappschuss der Datenbank (VACUUM INTO)
//! daten/...          die Dateien der Website (Bibliothek, öffentliche Kopien) ohne die Datenbank,
//!                    die Sicherungen, die Ausgabe und Einträge mit Punkt am Anfang
//! manifest.json      {format, id, art, fassung, schema, erstellt, inhalt, schluessel,
//!                     pruefschluessel, schluessel_fehlen, protokoll_anker, kennung, website}
//! manifest.json.sig  64 Bytes: Ed25519 über die Bytes von manifest.json
//! ```
//!
//! **Signiert.** `inhalt` fasst alles davor zusammen ([`Inhalt`]: Zahl der Einträge, Bytes und
//! SHA-256 über ein Verzeichnis aus Art, Pfad, Größe und SHA-256 jedes Eintrags). Den Schlüssel zum
//! Signieren leitet Publisher mit HKDF-SHA256 und eigenem Zweck aus dem Wiederherstellungsschlüssel
//! ab ([`signatur_aus`]). Er liegt im Schlüsselbund, je Empfänger ein Konto ([`signatur_konto`]),
//! abgelegt beim Einrichten, bei einem neuen Wiederherstellungsschlüssel und beim Wiederherstellen.
//! Prüfen kann so jede Werkstatt, die den Wiederherstellungsschlüssel kennt, auch eine leere. Ohne
//! gültige Signatur und ohne passendes Verzeichnis wird nichts wiederhergestellt; wer nur den
//! öffentlichen Empfänger kennt (er steht in `werkstatt.json`), kann keine Sicherung bauen, die
//! Publisher annimmt. Format 1 bis 3 (vor 1.0.0, ohne Signatur) lassen sich nicht zurückspielen.
//!
//! Publisher kennt nur den öffentlichen Empfänger. Lesbar ist eine Sicherung nur mit dem
//! Wiederherstellungsschlüssel (`AGE-SECRET-KEY-1…`), den der Betreiber bei der Einrichtung
//! einmal sieht; mit dem Standardwerkzeug `age -d -i schluessel.txt` lässt sie sich auch ohne
//! Publisher öffnen. Neben jeder Sicherung liegt `<id>.json` mit ihren Eckdaten (unverschlüsselt,
//! ohne Inhalte), damit Listen ohne Schlüssel möglich sind; dazu der Fingerabdruck des
//! Empfängers ([`fingerabdruck`]), damit ein still gewechselter Schlüssel auffällt.
//!
//! **Wo.** Hat der Betreiber einen Ordner für Sicherungen gewählt (`werkstatt.json`, für alle
//! Websites), liegen neue Sicherungen in `<ordner>/<kennung>/`, sonst in `<website>/sicherungen/`
//! ([`Orte`]). Ältere bleiben, wo sie sind, und stehen weiter in der Liste. Ist der gewählte Ordner
//! nicht erreichbar, scheitern geplante und manuelle Sicherungen mit einem klaren Satz; eine
//! Sicherung vor einem riskanten Schritt (`vor_schritt`) weicht in den eigenen Ordner aus.
//!
//! **Wann und wie lange.** Geplant: täglich, sobald seit der letzten gelungenen geplanten
//! Sicherung 24 Stunden vergangen sind ([`faellig`]). Aufbewahrung: [`zu_loeschen`].
//!
//! Den Schnappschuss schreibt SQLite mit `VACUUM INTO` in eine Datei im Ordner der Website
//! (`.sicherung-<id>.sqlite`): eine in sich stimmige Kopie, auch während die Datenbank im WAL-Modus
//! weiterarbeitet. Er liegt dort nur, solange die Sicherung läuft, gleich geschützt wie die
//! Datenbank daneben.
//!
//! Je Website läuft in diesem Prozess höchstens eine Sicherung zur Zeit (`Sperre`). Verknüpfungen
//! im Ordner der Website werden übergangen, nie verfolgt, beim Sichern wie beim Auspacken.

use crate::db::Pool;
use crate::fehler::{Ergebnis, Fehler};
use crate::konfig::Konfig;
use crate::schluesselbund::Schluesselbund;
use crate::zeit::{Dauer, Ortszeit, Zeitpunkt};
use age::secrecy::ExposeSecret;
use axum::http::StatusCode;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use uuid::Uuid;
use zeroize::{Zeroize, Zeroizing};

/// Die Arten im Ordner der Sicherungen: von Hand, nach dem Zeitplan, vor einem riskanten Schritt
/// (Zurücksetzen, Migration).
pub const ARTEN: [&str; 3] = ["manuell", "geplant", "vor_schritt"];
/// Die Art der Notfallsicherung auf dem Webspace ([`notfall_anlegen`],
/// `schaufenster::notfall`). Sie hat keinen Eintrag in den Ordnern der Sicherungen; ihre Läufe
/// stehen in der Tabelle `notfallsicherungen`.
pub const NOTFALL: &str = "notfall";
/// Die Originale der Bibliothek im Ordner der Website; eine Notfallsicherung lässt sie auf Wunsch
/// weg.
pub const ORIGINALE: &str = "dateien";

/// Format des Archivs: 4 signiert (ab 1.0.0). Vorher 3 mit den Schlüsseln, 2 mit SQLite ohne
/// Schlüssel, 1 mit `pg_dump` (bis 0.29), alle ohne Signatur.
pub const FORMAT: u32 = 4;
/// Formate, die sich zurückspielen lassen.
pub const LESBARE_FORMATE: [u32; 1] = [FORMAT];
/// Name des Schnappschusses im Archiv.
pub const DATENBANK_IM_ARCHIV: &str = "datenbank.sqlite";
/// Name der Schlüssel im Archiv.
pub const SCHLUESSEL_IM_ARCHIV: &str = "schluessel.json";
/// Name des Inhaltsverzeichnisses im Archiv (vorletzter Eintrag).
pub const MANIFEST_IM_ARCHIV: &str = "manifest.json";
/// Name der Signatur im Archiv (letzter Eintrag).
pub const SIGNATUR_IM_ARCHIV: &str = "manifest.json.sig";
/// Name des Schlüssels zum Signieren im Schlüsselbund (Konto [`signatur_konto`]).
pub const SIGNATUR: &str = "sicherung-signatur";
/// Zweck der Ableitung (HKDF, `info`): Für keinen anderen Zweck ergibt derselbe
/// Wiederherstellungsschlüssel denselben Schlüssel.
const SIGNATUR_ZWECK: &[u8] = b"SlowAutomatics Publisher 1.0 Sicherungssignatur";
/// Größtes Inhaltsverzeichnis, das Publisher liest.
const MANIFEST_GRENZE: u64 = 1024 * 1024;
/// Beim Auspacken höchstens das 64-Fache der verschlüsselten Datei, mindestens 1 GiB ([`Grenzen`]).
const GRENZE_FAKTOR: u64 = 64;
const GRENZE_MINDESTENS: u64 = 1 << 30;
/// Beim Auspacken höchstens ein Eintrag je 512 Bytes der Datei, mindestens 100 000.
const BYTES_JE_EINTRAG: u64 = 512;
const EINTRAEGE_MINDESTENS: u64 = 100_000;
/// So lautet es, wenn der Schlüssel zum Signieren fehlt.
const SIGNATUR_FEHLT: &str = "Der Schlüssel zum Signieren der Sicherungen fehlt im Schlüsselbund. Erzeuge unter Einstellungen › Sicherung und Schlüssel einen neuen Wiederherstellungsschlüssel; danach gelingen Sicherungen wieder.";
/// So lautet es, wenn eine Sicherung nicht gültig signiert ist.
const NICHT_SIGNIERT: &str = "Die Signatur der Sicherung passt nicht: Sie stammt nicht aus Publisher mit diesem Wiederherstellungsschlüssel, oder jemand hat sie verändert. Publisher stellt sie nicht wieder her.";
/// Anfang des Namens eines Schnappschusses im Ordner der Website.
const SCHNAPPSCHUSS: &str = ".sicherung-";
/// Größte `schluessel.json`, die Publisher liest.
const SCHLUESSEL_GRENZE: u64 = 1024 * 1024;
/// So viele Sicherungen vor einem riskanten Schritt bleiben.
pub const VOR_SCHRITT_BEHALTEN: usize = 3;
/// Für so viele Kalendermonate bleibt je die neueste fertige Sicherung.
pub const MONATE_BEHALTEN: i32 = 12;

/// Eckdaten einer Sicherung (liegen als `<id>.json` neben der Sicherung).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Eintrag {
    pub id: String,
    /// `manuell`, `geplant` oder `vor_schritt` ([`ARTEN`]).
    pub art: String,
    /// `laeuft`, `fertig` oder `fehlgeschlagen`.
    pub status: String,
    pub erstellt: String,
    #[serde(default)]
    pub ende: Option<String>,
    #[serde(default)]
    pub groesse: u64,
    pub fassung: String,
    pub schema: i64,
    /// Bei `fehlgeschlagen` der Grund; bei `fertig` ein Hinweis (etwa fehlende Schlüssel).
    #[serde(default)]
    pub meldung: Option<String>,
    /// Fingerabdruck des Empfängers, für den die Sicherung verschlüsselt ist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schluessel: Option<String>,
    /// Die feste Kennung der Website (UUID); in einem gemeinsamen Ordner zählen nur die eigenen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

/// Inhaltsverzeichnis in der Sicherung.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SicherungsManifest {
    pub format: u32,
    pub id: String,
    pub art: String,
    pub fassung: String,
    pub schema: i64,
    pub erstellt: String,
    /// Was vor dem Manifest im Archiv steht.
    pub inhalt: Inhalt,
    /// Fingerabdruck des Empfängers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schluessel: Option<String>,
    /// Der öffentliche Teil des Schlüssels, der signiert hat (hex, 32 Bytes Ed25519); zur
    /// Auskunft. Geprüft wird immer gegen den, der aus dem eingegebenen Wiederherstellungsschlüssel
    /// folgt.
    pub pruefschluessel: String,
    /// Einträge, die die Datenbank kennt, die aber beim Sichern im Schlüsselbund fehlten (oder alle,
    /// wenn es nicht erreichbar war); sie stehen nicht in `schluessel.json`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub schluessel_fehlen: Vec<String>,
    /// Der Anker des Protokolls beim Sichern (`{nummer, eintragHash, zeit}`, wie im Schlüsselbund,
    /// `protokoll::ANKER`); fehlt, wenn das Schlüsselbund nicht erreichbar war.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protokoll_anker: Option<serde_json::Value>,
    /// Der Name des Ordners der Website (ab Format 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kennung: Option<String>,
    /// Die feste Kennung der Website, UUID (ab Format 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

/// Was vor dem Manifest im Archiv steht, zusammengefasst ([`Verzeichnis`]). Die Signatur über das
/// Manifest deckt so jedes Byte der Sicherung.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Inhalt {
    /// Zahl der Einträge (Dateien und Ordner).
    pub eintraege: u64,
    /// Summe der Größen aller Dateien.
    pub bytes: u64,
    /// SHA-256 des Verzeichnisses (hex): je Eintrag in Archivfolge eine Zeile
    /// `datei <größe> <sha256> <länge>:<pfad>` oder `ordner <länge>:<pfad>`, Pfade mit `/`.
    pub sha256: String,
}

/// Rechnet [`Inhalt`] Eintrag für Eintrag, beim Schreiben wie beim Auspacken.
#[derive(Default)]
struct Verzeichnis {
    h: Sha256,
    eintraege: u64,
    bytes: u64,
}

impl Verzeichnis {
    fn datei(&mut self, pfad: &str, groesse: u64, sha256: &[u8]) {
        self.h.update(format!("datei {groesse} {} {}:{pfad}\n", hex::encode(sha256), pfad.len()));
        self.eintraege += 1;
        self.bytes += groesse;
    }

    fn ordner(&mut self, pfad: &str) {
        self.h.update(format!("ordner {}:{pfad}\n", pfad.len()));
        self.eintraege += 1;
    }

    fn inhalt(&self) -> Inhalt { Inhalt { eintraege: self.eintraege, bytes: self.bytes, sha256: hex::encode(self.h.clone().finalize()) } }
}

/// Der Pfad eines Eintrags im Verzeichnis: seine Teile mit `/` verbunden, auf jedem System gleich.
fn pfad_text(p: &Path) -> String { p.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/") }

/// Liest mit und rechnet nebenher SHA-256 und die Zahl der Bytes.
struct MitHash<R> {
    innen: R,
    h: Sha256,
    n: u64,
}

impl<R> MitHash<R> {
    fn neu(innen: R) -> MitHash<R> { MitHash { innen, h: Sha256::new(), n: 0 } }
}

impl<R: Read> Read for MitHash<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.innen.read(buf)?;
        self.h.update(&buf[..n]);
        self.n += n as u64;
        Ok(n)
    }
}

// ------------------------------------------------------------ Signatur

/// HKDF-SHA256 (RFC 5869) für 32 Bytes. `hkdf` ist keine eigene Abhängigkeit; die zwei Schritte
/// sind HMAC, und das gibt es schon.
fn hkdf_32(salz: &[u8], ikm: &[u8], info: &[u8]) -> Zeroizing<[u8; 32]> {
    use hmac::{Hmac, Mac};
    let mut extrakt = <Hmac<Sha256> as Mac>::new_from_slice(salz).expect("HMAC nimmt jede Schlüssellänge");
    extrakt.update(ikm);
    let prk: Zeroizing<[u8; 32]> = Zeroizing::new(extrakt.finalize().into_bytes().into());
    let mut erweitern = <Hmac<Sha256> as Mac>::new_from_slice(prk.as_slice()).expect("HMAC nimmt jede Schlüssellänge");
    erweitern.update(info);
    erweitern.update(&[1]);
    Zeroizing::new(erweitern.finalize().into_bytes().into())
}

/// Der Schlüssel zum Signieren der Sicherungen: HKDF-SHA256 über die Textform des
/// Wiederherstellungsschlüssels (`AGE-SECRET-KEY-1…`, groß), ohne Salz, mit eigenem Zweck. Wer den
/// Wiederherstellungsschlüssel hat, kann ihn jederzeit neu ableiten; aus dem Schlüssel zum Signieren
/// folgt umgekehrt nichts über den Wiederherstellungsschlüssel.
fn signatur_aus(identitaet: &age::x25519::Identity) -> ed25519_dalek::SigningKey {
    let text = identitaet.to_string();
    let saat = hkdf_32(&[], text.expose_secret().as_bytes(), SIGNATUR_ZWECK);
    ed25519_dalek::SigningKey::from_bytes(&saat)
}

/// Das Konto des Schlüssels zum Signieren im Schlüsselbund (`<uuid>/sicherung-signatur`): eine
/// UUID aus dem Empfänger. Jeder Wiederherstellungsschlüssel hat so seinen eigenen, und eine
/// Website, die noch für einen früheren sichert, findet ihren.
pub fn signatur_konto(empfaenger: &str) -> Uuid {
    let h = Sha256::digest([b"SlowAutomatics Publisher Sicherungssignatur\0".as_slice(), empfaenger.trim().as_bytes()].concat());
    let mut b = [0u8; 16];
    b.copy_from_slice(&h[..16]);
    uuid::Builder::from_random_bytes(b).into_uuid()
}

async fn signatur_speichern(bund: &Schluesselbund, empfaenger: &str, s: &ed25519_dalek::SigningKey) -> Ergebnis<()> {
    bund.setzen(signatur_konto(empfaenger), SIGNATUR, Zeroizing::new(s.as_bytes().to_vec())).await
}

/// Legt den Schlüssel zum Signieren ab, der zum Wiederherstellungsschlüssel `schluessel` gehört
/// (beim Einrichten, bei einem neuen Schlüssel, beim Zurücksetzen).
pub async fn signatur_ablegen(bund: &Schluesselbund, schluessel: &str) -> Ergebnis<()> {
    let identitaet = identitaet_lesen(schluessel)?;
    signatur_speichern(bund, &identitaet.to_public().to_string(), &signatur_aus(&identitaet)).await
}

/// Der Schlüssel zum Signieren für Sicherungen an `empfaenger`; fehlt er, 409 `signatur_fehlt`.
async fn signatur_lesen(bund: &Schluesselbund, empfaenger: &str) -> Ergebnis<ed25519_dalek::SigningKey> {
    let fehlt = || Fehler::neu(StatusCode::CONFLICT, "signatur_fehlt", SIGNATUR_FEHLT);
    let roh = bund.lesen(signatur_konto(empfaenger), SIGNATUR).await?.filter(|r| r.len() == 32).ok_or_else(fehlt)?;
    let mut saat = Zeroizing::new([0u8; 32]);
    saat.copy_from_slice(&roh);
    Ok(ed25519_dalek::SigningKey::from_bytes(&saat))
}

/// Liegt der Schlüssel zum Signieren für `empfaenger` im Schlüsselbund (für die Diagnose)?
pub async fn signatur_vorhanden(bund: &Schluesselbund, empfaenger: &str) -> Ergebnis<bool> {
    Ok(bund.lesen(signatur_konto(empfaenger), SIGNATUR).await?.is_some_and(|r| r.len() == 32))
}

/// Was gesichert wird.
#[derive(Clone, Debug)]
pub struct Quelle {
    /// Die Datenbank der Website (für den Schnappschuss).
    pub db: Pool,
    /// Der Ordner der Website.
    pub daten: PathBuf,
    /// Fassung und Schemastand der gesicherten Datenbank.
    pub fassung: String,
    pub schema: i64,
    /// Der Name des Ordners der Website.
    pub kennung: String,
    /// Die feste Kennung der Website; ohne sie kommen keine Schlüssel in die Sicherung.
    pub website: Option<Uuid>,
    pub schluesselbund: Schluesselbund,
    /// Wo die Sicherung hinkommt.
    pub orte: Orte,
}

impl Quelle {
    /// Alles für eine Sicherung der Website `konfig` mit ihrer Datenbank `db` (auch vor einer
    /// Migration, mit dem alten Schema).
    pub async fn von(konfig: &Konfig, db: &Pool) -> Ergebnis<Quelle> {
        let website = crate::werkstatt::website_id(db).await?;
        Ok(Quelle {
            db: db.clone(),
            daten: konfig.daten.clone(),
            fassung: crate::konfig::FASSUNG.into(),
            schema: crate::db::schema_stand(db).await?,
            kennung: konfig.kennung(),
            website,
            schluesselbund: konfig.schluesselbund.clone(),
            orte: Orte::von(konfig, website),
        })
    }
}

/// Ergebnis einer fertigen Sicherung.
#[derive(Clone, Debug)]
pub struct Fertig {
    pub groesse: u64,
    pub sha256: String,
}

/// Wo die Sicherungen einer Website liegen: ihr eigener Ordner (`<website>/sicherungen/`) und,
/// wenn der Betreiber einen gewählt hat, `<ordner>/<kennung>/`.
#[derive(Clone, Debug)]
pub struct Orte {
    eigen: PathBuf,
    /// Der gewählte Ordner für alle Websites.
    gewaehlt: Option<PathBuf>,
    kennung: String,
    /// Die feste Kennung der Website (UUID als Text).
    website: Option<String>,
}

impl Orte {
    pub fn von(konfig: &Konfig, website: Option<Uuid>) -> Orte {
        let kennung = konfig.kennung();
        let gewaehlt = konfig.sicherungsordner.lesen().filter(|_| crate::werkstatt::kennung_gueltig(&kennung));
        Orte { eigen: ordner(&konfig.daten), gewaehlt, kennung, website: website.map(|w| w.to_string()) }
    }

    /// Der eigene Ordner der Website (`<website>/sicherungen/`).
    pub fn eigen(&self) -> &Path { &self.eigen }

    /// Der gewählte Ordner für alle Websites, wenn es einen gibt.
    pub fn gewaehlt(&self) -> Option<&Path> { self.gewaehlt.as_deref() }

    /// `<ordner>/<kennung>/` im gewählten Ordner.
    fn im_gewaehlten(&self) -> Option<PathBuf> { self.gewaehlt.as_ref().map(|o| o.join(&self.kennung)) }

    /// Ist der gewählte Ordner da (ein Ordner, keine Verknüpfung)? Ohne gewählten Ordner `true`.
    pub fn erreichbar(&self) -> bool { self.gewaehlt.as_deref().is_none_or(|o| art(o).ok().flatten() == Some(Art::Ordner)) }

    /// Der Ordner für eine neue Sicherung, bei Bedarf angelegt. Ist der gewählte Ordner nicht
    /// erreichbar, weicht nur eine Sicherung vor einem riskanten Schritt (`notfalls_eigen`) in den
    /// eigenen Ordner aus; jede andere scheitert mit einem klaren Satz.
    pub fn ziel(&self, notfalls_eigen: bool) -> Ergebnis<PathBuf> {
        let (Some(basis), Some(o)) = (self.gewaehlt.as_deref(), self.im_gewaehlten()) else {
            ordner_anlegen(&self.eigen)?;
            return Ok(self.eigen.clone());
        };
        let angelegt = if self.erreichbar() { ordner_anlegen(&o) } else { Err(io::Error::new(io::ErrorKind::NotFound, "nicht erreichbar")) };
        match angelegt {
            Ok(()) => Ok(o),
            Err(f) if notfalls_eigen => {
                tracing::warn!("Sicherung: Der Ordner für Sicherungen ist nicht erreichbar ({f}); die Sicherung vor dem Schritt kommt in den Ordner der Website.");
                ordner_anlegen(&self.eigen)?;
                Ok(self.eigen.clone())
            }
            Err(f) => {
                tracing::warn!("Sicherung: Der Ordner für Sicherungen ist nicht erreichbar: {f}");
                Err(nicht_erreichbar(basis))
            }
        }
    }

    /// Die Ordner, aus denen die Liste kommt: der eigene und der gewählte, wenn er erreichbar ist.
    fn lesbare(&self) -> Vec<PathBuf> {
        let mut v = vec![self.eigen.clone()];
        if let Some(o) = self.im_gewaehlten().filter(|_| self.erreichbar()) {
            v.push(o);
        }
        v
    }

    /// Gehört ein Eintrag zu dieser Website? Ein Eintrag einer anderen (etwa mit derselben Kennung
    /// in einer anderen Werkstatt am selben gemeinsamen Ordner) bleibt unbeachtet.
    fn eigener(&self, e: &Eintrag) -> bool {
        match (&e.website, &self.website) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        }
    }
}

/// Der Satz, wenn der gewählte Ordner fehlt.
pub fn nicht_erreichbar(ordner: &Path) -> Fehler {
    Fehler::neu(
        StatusCode::CONFLICT,
        "sicherungsordner",
        format!("Der Ordner für Sicherungen ist nicht erreichbar ({}). Schließe den Datenträger an oder wähle unter Einstellungen › Sicherung und Schlüssel einen anderen Ordner.", ordner.display()),
    )
}

/// Kennung einer neuen Sicherung.
pub fn neue_id() -> String { uuid::Uuid::new_v4().to_string() }

/// Nur Kennungen, die als Dateiname taugen (Kleinbuchstaben, Ziffern, Bindestrich).
pub fn id_gueltig(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Jetzt als RFC 3339 in ganzen Sekunden (UTC).
pub fn jetzt() -> String { Zeitpunkt::jetzt().rfc3339_sekunden() }

fn zufall() -> String { uuid::Uuid::new_v4().simple().to_string()[..12].to_string() }

pub fn ordner(daten: &Path) -> PathBuf { daten.join("sicherungen") }

/// Name der Datei beim Herunterladen: Tag der Sicherung und Anfang der Kennung.
pub fn dateiname(e: &Eintrag) -> String {
    let tag: String = e.erstellt.chars().take(10).filter(|c| c.is_ascii_digit() || *c == '-').collect();
    let kurz: String = e.id.chars().take(8).collect();
    format!("publisher-sicherung-{tag}-{kurz}.age")
}

// ------------------------------------------------------------ Schlüssel

/// Erzeugt ein neues Schlüsselpaar: (Wiederherstellungsschlüssel, öffentlicher Empfänger). Der
/// Schlüssel kommt gleich als `Zeroizing`; die Kopie von age (`SecretString`) überschreibt sich
/// selbst.
pub fn schluessel_erzeugen() -> (Zeroizing<String>, String) {
    let id = age::x25519::Identity::generate();
    let empfaenger = id.to_public().to_string();
    (Zeroizing::new(id.to_string().expose_secret().to_string()), empfaenger)
}

pub fn empfaenger_gueltig(e: &str) -> bool {
    age::x25519::Recipient::from_str(e.trim()).is_ok()
}

/// Kurzer Fingerabdruck eines Empfängers (`age1…`): die ersten 64 Bit von SHA-256 über den
/// Empfänger, in Vierergruppen. Nachrechnen ohne Publisher:
/// `age-keygen -y schluessel.txt | tr -d '\n' | sha256sum | cut -c1-16`.
pub fn fingerabdruck(empfaenger: &str) -> String {
    let h = hex::encode(Sha256::digest(empfaenger.trim().as_bytes()));
    h.as_bytes()[..16].chunks(4).map(|c| String::from_utf8_lossy(c).to_string()).collect::<Vec<_>>().join(" ")
}

/// Fingerabdruck des Empfängers, der zu einem Wiederherstellungsschlüssel gehört.
pub fn fingerabdruck_des_schluessels(schluessel: &str) -> Ergebnis<String> {
    Ok(fingerabdruck(&empfaenger_des_schluessels(schluessel)?))
}

/// Der öffentliche Empfänger (`age1…`) zu einem Wiederherstellungsschlüssel.
pub fn empfaenger_des_schluessels(schluessel: &str) -> Ergebnis<String> { Ok(identitaet_lesen(schluessel)?.to_public().to_string()) }

/// Der Wiederherstellungsschlüssel und sein Empfänger, wenn `s` (ohne Leerraum am Rand) genau der
/// Schlüssel in seiner einzigen Schreibweise ist (`AGE-SECRET-KEY-1…`, groß) und nichts sonst:
/// keine weiteren Zeilen, keine Kommentare, keine kleinen Buchstaben.
pub fn schluessel_genau(s: &str) -> Option<(Zeroizing<String>, String)> {
    let id = age::x25519::Identity::from_str(s.trim()).ok()?;
    let schluessel = Zeroizing::new(id.to_string().expose_secret().to_string());
    (schluessel.as_str() == s.trim()).then(|| (schluessel, id.to_public().to_string()))
}

fn identitaet_lesen(s: &str) -> Ergebnis<age::x25519::Identity> {
    // Der Schlüssel darf mit Leerzeichen, Zeilenumbrüchen oder als Datei mit Kommentaren kommen.
    let zeile = s.lines().map(str::trim).find(|z| z.starts_with("AGE-SECRET-KEY-")).unwrap_or(s.trim());
    let gross = Zeroizing::new(zeile.to_ascii_uppercase());
    age::x25519::Identity::from_str(&gross)
        .map_err(|_| Fehler::ungueltig("Das ist kein gültiger Wiederherstellungsschlüssel (er beginnt mit AGE-SECRET-KEY-1).").mit_details(serde_json::json!({ "feld": "schluessel" })))
}

// ------------------------------------------------------------ Dateien

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Art {
    Ordner,
    Datei,
    Anderes,
}

/// Was unter `p` liegt, ohne einer Verknüpfung zu folgen (eine Verknüpfung ist `Anderes`).
fn art(p: &Path) -> io::Result<Option<Art>> {
    match std::fs::symlink_metadata(p) {
        Ok(m) if m.file_type().is_dir() => Ok(Some(Art::Ordner)),
        Ok(m) if m.file_type().is_file() => Ok(Some(Art::Datei)),
        Ok(_) => Ok(Some(Art::Anderes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Die Einträge eines Ordners nach Namen, mit ihrer Art (ohne Verknüpfungen zu folgen).
fn eintraege(o: &Path) -> io::Result<Vec<(OsString, Art)>> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(o)? {
        let e = e?;
        let t = e.file_type()?;
        v.push((e.file_name(), if t.is_dir() { Art::Ordner } else if t.is_file() { Art::Datei } else { Art::Anderes }));
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(v)
}

/// Legt einen Ordner an (unter Unix nur für den Eigentümer); ein vorhandener Ordner genügt, eine
/// Verknüpfung nicht.
pub(crate) fn ordner_anlegen(p: &Path) -> io::Result<()> {
    #[cfg(unix)]
    let b = {
        let mut b = std::fs::DirBuilder::new();
        std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
        b
    };
    #[cfg(not(unix))]
    let b = std::fs::DirBuilder::new();
    match b.create(p) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            if art(p)? == Some(Art::Ordner) {
                Ok(())
            } else {
                Err(e)
            }
        }
        r => r,
    }
}

/// Legt eine Datei neu an: nie über eine vorhandene oder eine Verknüpfung hinweg, unter Unix nur
/// für den Eigentümer lesbar.
fn neu_anlegen(p: &Path) -> io::Result<File> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(p)
}

/// Öffnet eine gewöhnliche Datei. Ist sie inzwischen etwas anderes (etwa gegen eine Verknüpfung
/// ausgetauscht), `None`.
fn datei_oeffnen(p: &Path) -> io::Result<Option<File>> {
    let vorher = std::fs::symlink_metadata(p)?;
    if !vorher.file_type().is_file() {
        return Ok(None);
    }
    let f = File::open(p)?;
    let m = f.metadata()?;
    Ok((m.is_file() && dieselbe(&vorher, &m)).then_some(f))
}

#[cfg(unix)]
fn dieselbe(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    a.dev() == b.dev() && a.ino() == b.ino()
}

#[cfg(not(unix))]
fn dieselbe(_a: &std::fs::Metadata, _b: &std::fs::Metadata) -> bool { true }

/// Entfernt eine Datei oder einen Ordner samt Inhalt (Verknüpfungen nur selbst).
fn entfernen(p: &Path) -> io::Result<()> {
    match art(p)? {
        Some(Art::Ordner) => std::fs::remove_dir_all(p),
        Some(_) => std::fs::remove_file(p),
        None => Ok(()),
    }
}

/// Schreibt eine Datei vollständig oder gar nicht: erst unter einem Arbeitsnamen, dann umbenennen.
pub(crate) fn atomar_schreiben(o: &Path, name: &str, inhalt: &[u8]) -> io::Result<()> {
    let teil = o.join(format!(".{name}.{}.teil", zufall()));
    let r = (|| {
        let mut f = neu_anlegen(&teil)?;
        f.write_all(inhalt)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&teil, o.join(name))
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&teil);
    }
    r
}

fn json_lesen<T: serde::de::DeserializeOwned>(p: &Path) -> Option<T> {
    if art(p).ok()? != Some(Art::Datei) {
        return None;
    }
    let mut roh = Vec::new();
    File::open(p).ok()?.take(1024 * 1024).read_to_end(&mut roh).ok()?;
    serde_json::from_slice(&roh).ok()
}

/// Ein Name, der auf jedem System derselbe Eintrag ist: nicht leer, nicht `.` oder `..`, ohne
/// Trenner, Doppelpunkt oder Steuerzeichen, ohne Punkt oder Leerzeichen am Ende (Windows schneidet
/// sie ab) und keiner der Gerätenamen von Windows.
fn name_gueltig(n: &OsStr) -> bool {
    let Some(s) = n.to_str() else { return false };
    if s.is_empty() || s.len() > 255 || s.ends_with('.') || s.ends_with(' ') {
        return false;
    }
    if s.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        return false;
    }
    let stamm = s.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let nummeriert = (stamm.starts_with("COM") || stamm.starts_with("LPT")) && stamm.len() == 4 && stamm.as_bytes()[3].is_ascii_digit();
    !(matches!(stamm.as_str(), "CON" | "PRN" | "AUX" | "NUL") || nummeriert)
}

/// Was von der obersten Ebene des Website-Ordners in eine Sicherung gehört: nicht die Datenbank
/// (sie kommt als Schnappschuss), nicht die Sicherungen selbst, nicht die statische Ausgabe (sie
/// entsteht aus der Datenbank neu), nichts mit Punkt am Anfang (Zwischenspeicher wie
/// `.vorschauen`, Arbeitsdateien).
fn gehoert_zur_ablage(name: &OsStr) -> bool {
    let n = name.to_string_lossy();
    let db = crate::konfig::DATENBANK;
    !(n == "sicherungen" || n == crate::statik::AUSGABE || n.starts_with('.') || n == db || n.strip_prefix(db).is_some_and(|r| r.starts_with('-')))
}

// ------------------------------------------------------------ Liste

fn eintrag_in(o: &Path, id: &str) -> Option<Eintrag> {
    if !id_gueltig(id) {
        return None;
    }
    json_lesen::<Eintrag>(&o.join(format!("{id}.json"))).filter(|e| e.id == id)
}

/// Eine Sicherung und der Ordner, in dem sie liegt.
fn finden(orte: &Orte, id: &str) -> Option<(Eintrag, PathBuf)> {
    orte.lesbare().into_iter().find_map(|o| eintrag_in(&o, id).filter(|e| orte.eigener(e)).map(|e| (e, o)))
}

pub fn eintrag_lesen(orte: &Orte, id: &str) -> Option<Eintrag> { finden(orte, id).map(|(e, _)| e) }

fn eintrag_schreiben(o: &Path, e: &Eintrag) -> Ergebnis<()> {
    atomar_schreiben(o, &format!("{}.json", e.id), &serde_json::to_vec_pretty(e)?)?;
    Ok(())
}

/// Die verschlüsselte Datei einer Sicherung (nur wenn fertig).
pub fn datei(orte: &Orte, id: &str) -> Option<PathBuf> {
    let (e, o) = finden(orte, id)?;
    let p = o.join(format!("{id}.age"));
    (e.status == "fertig" && art(&p).ok()? == Some(Art::Datei)).then_some(p)
}

/// Die Sicherungen in einem Ordner.
fn liste_in(o: &Path) -> Vec<Eintrag> {
    let Ok(alle) = eintraege(o) else { return Vec::new() };
    alle.into_iter()
        .filter(|(_, a)| *a == Art::Datei)
        .filter_map(|(n, _)| n.into_string().ok())
        .filter(|n| n.ends_with(".json") && !n.starts_with('.'))
        .filter_map(|n| json_lesen::<Eintrag>(&o.join(&n)).filter(|e| id_gueltig(&e.id) && n == format!("{}.json", e.id)))
        .collect()
}

/// Alle Sicherungen der Website aus beiden Orten, neueste zuerst.
pub fn liste(orte: &Orte) -> Vec<Eintrag> {
    let mut gesehen = HashSet::new();
    let mut v: Vec<Eintrag> = orte.lesbare().iter().flat_map(|o| liste_in(o)).filter(|e| orte.eigener(e) && gesehen.insert(e.id.clone())).collect();
    v.sort_by(|a, b| b.erstellt.cmp(&a.erstellt).then(b.id.cmp(&a.id)));
    v
}

/// Wie viele Sicherungen im eigenen Ordner der Website liegen (für den Hinweis, dass ältere dort
/// bleiben, wenn ein Ordner gewählt ist).
pub fn anzahl_im_eigenen(orte: &Orte) -> usize { liste_in(&orte.eigen).iter().filter(|e| orte.eigener(e)).count() }

pub fn loeschen(orte: &Orte, id: &str) -> Ergebnis<()> {
    let (e, o) = finden(orte, id).ok_or_else(|| Fehler::nicht_gefunden("Diese Sicherung gibt es nicht (mehr)."))?;
    if e.status == "laeuft" {
        return Err(Fehler::konflikt("Diese Sicherung läuft noch."));
    }
    // Erst die Sicherung, dann ihre Eckdaten: Nie bleibt eine Sicherung ohne Eintrag zurück.
    match std::fs::remove_file(o.join(format!("{id}.age"))) {
        Err(f) if f.kind() != io::ErrorKind::NotFound => return Err(f.into()),
        _ => {}
    }
    std::fs::remove_file(o.join(format!("{id}.json")))?;
    Ok(())
}

// ------------------------------------------------------------ Sperre

/// Die Websites, für die in diesem Prozess gerade eine Sicherung läuft. Die Werkstatt ist der
/// einzige Prozess, der den Ordner einer Website öffnet.
fn laufende() -> &'static Mutex<HashSet<PathBuf>> {
    static L: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    L.get_or_init(Default::default)
}

/// Solange sie besteht, beginnt für diese Website keine zweite Sicherung.
#[derive(Debug)]
pub(crate) struct Sperre(PathBuf);

impl Sperre {
    fn nehmen(daten: &Path) -> Option<Sperre> {
        let mut l = laufende().lock().unwrap_or_else(|e| e.into_inner());
        l.insert(daten.to_path_buf()).then(|| Sperre(daten.to_path_buf()))
    }

    pub(crate) async fn warten(daten: &Path, frist: Duration) -> Option<Sperre> {
        let ende = std::time::Instant::now() + frist;
        loop {
            if let Some(s) = Sperre::nehmen(daten) {
                return Some(s);
            }
            if std::time::Instant::now() >= ende {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

impl Drop for Sperre {
    fn drop(&mut self) {
        laufende().lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
    }
}

// ------------------------------------------------------------ Anlegen

/// Liefert genau `n` Bytes: Was fehlt (eine Datei wurde während des Sicherns kürzer), wird mit
/// Nullen aufgefüllt, damit das Archiv nicht bricht.
struct GenauN<R> {
    innen: R,
    rest: u64,
    leer: bool,
}

impl<R: Read> Read for GenauN<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.rest == 0 || buf.is_empty() {
            return Ok(0);
        }
        let max = buf.len().min(self.rest.min(usize::MAX as u64) as usize);
        let n = if self.leer { 0 } else { self.innen.read(&mut buf[..max])? };
        let n = if n == 0 {
            self.leer = true;
            buf[..max].fill(0);
            max
        } else {
            n
        };
        self.rest -= n as u64;
        Ok(n)
    }
}

/// Hängt die Dateien der Website (oberste Ebene nach [`gehoert_zur_ablage`], ohne die Namen in
/// `ohne`) unter `daten/` an und trägt jeden Eintrag ins Verzeichnis ein. Verknüpfungen und alles,
/// was weder Ordner noch Datei ist, werden übergangen; was beim Öffnen etwas anderes ist als beim
/// Auflisten (ausgetauscht) oder verschwunden ist, ebenso.
fn ablage_anhaengen<W: Write>(b: &mut tar::Builder<W>, o: &Path, rel: &Path, ohne: &[&str], v: &mut Verzeichnis) -> io::Result<()> {
    let uebergehen = |f: &io::Error| matches!(f.kind(), io::ErrorKind::InvalidData | io::ErrorKind::NotFound);
    for (name, art) in eintraege(o)? {
        if rel.as_os_str().is_empty() && (!gehoert_zur_ablage(&name) || ohne.iter().any(|n| name == OsStr::new(n))) {
            continue;
        }
        // Zwischendateien auf jeder Ebene (eine Annahme in die Bibliothek, die gerade läuft oder
        // liegen blieb, eine öffentliche Kopie im Entstehen) gehören nicht in eine Sicherung.
        let n = name.to_string_lossy();
        if n.starts_with(".eingang-") || n.starts_with(".kopie-") || n.ends_with(".publisher-teil") {
            continue;
        }
        let p = o.join(&name);
        let r = rel.join(&name);
        let im_archiv = Path::new("daten").join(&r);
        match art {
            Art::Ordner => {
                let m = match std::fs::symlink_metadata(&p) {
                    Ok(m) if m.file_type().is_dir() => m,
                    Ok(_) => continue,
                    Err(f) if uebergehen(&f) => continue,
                    Err(f) => return Err(f),
                };
                let mut k = tar::Header::new_gnu();
                k.set_metadata_in_mode(&m, tar::HeaderMode::Deterministic);
                k.set_entry_type(tar::EntryType::Directory);
                k.set_size(0);
                b.append_data(&mut k, &im_archiv, io::empty())?;
                v.ordner(&pfad_text(&im_archiv));
                ablage_anhaengen(b, &p, &r, ohne, v)?;
            }
            Art::Datei => {
                let f = match datei_oeffnen(&p) {
                    Ok(Some(f)) => f,
                    Ok(None) => continue,
                    Err(f) if uebergehen(&f) => continue,
                    Err(f) => return Err(f),
                };
                let m = f.metadata()?;
                let mut k = tar::Header::new_gnu();
                k.set_metadata_in_mode(&m, tar::HeaderMode::Deterministic);
                let mut leser = MitHash::neu(GenauN { innen: f, rest: m.len(), leer: false });
                b.append_data(&mut k, &im_archiv, &mut leser)?;
                v.datei(&pfad_text(&im_archiv), leser.n, &leser.h.finalize());
            }
            Art::Anderes => {}
        }
    }
    Ok(())
}

/// Schreibt mit und rechnet nebenher SHA-256.
struct MitPruefsumme<W> {
    innen: W,
    h: Sha256,
}

impl<W: Write> Write for MitPruefsumme<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.innen.write(buf)?;
        self.h.update(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.innen.flush()
    }
}

/// Kopf einer gewöhnlichen Datei im Archiv (nur für den Eigentümer, Zeit jetzt).
fn kopf(groesse: u64) -> tar::Header {
    let mut k = tar::Header::new_gnu();
    k.set_size(groesse);
    k.set_mode(0o600);
    k.set_mtime(Zeitpunkt::jetzt().unix_sekunden().max(0) as u64);
    k.set_entry_type(tar::EntryType::Regular);
    k
}

/// Ein Eintrag des Schlüsselbunds in einer Sicherung. Der Wert steht nur im Arbeitsspeicher und
/// wird beim Verwerfen überschrieben; `Debug` zeigt nur den Namen.
pub struct Schluessel {
    pub name: String,
    pub wert: Zeroizing<Vec<u8>>,
}

impl std::fmt::Debug for Schluessel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "Schluessel({})", self.name) }
}

/// Namen, die in `schluessel.json` stehen dürfen: die Einträge, die eine Website im Schlüsselbund
/// hat. Nie der Wiederherstellungsschlüssel (er liegt nie im Schlüsselbund).
pub fn schluessel_name_gueltig(n: &str) -> bool {
    let nummer = |r: &str| !r.is_empty() && r.len() <= 18 && r.bytes().all(|b| b.is_ascii_digit());
    let hex32 = |r: &str| r.len() == 32 && r.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    n == crate::statik::STANDSCHLUESSEL
        || n == crate::protokoll::ANKER
        || n == crate::schaufenster::webspace::SSH_SCHLUESSEL
        || n == crate::schaufenster::webspace::SFTP_PASSWORT
        || n == crate::schaufenster::cloudflare::TOKEN
        || n.strip_prefix("briefkasten-").is_some_and(nummer)
        || n.strip_prefix("inhalt-").is_some_and(hex32)
}

/// Welche Einträge die Datenbank kennt: (`erwartet`: sie muss es geben, `moeglich`: es kann sie
/// geben). Eine ältere Datenbank (vor einer Migration) kennt manche Tabellen noch nicht; was sich
/// nicht lesen lässt, gibt es dort nicht.
async fn schluessel_namen(db: &Pool) -> (BTreeSet<String>, BTreeSet<String>) {
    use crate::schaufenster::cloudflare::TOKEN as CLOUDFLARE;
    use crate::schaufenster::webspace::{SFTP_PASSWORT, SSH_SCHLUESSEL};
    let mut erwartet = BTreeSet::new();
    let mut moeglich: BTreeSet<String> = [crate::statik::STANDSCHLUESSEL, crate::protokoll::ANKER, SSH_SCHLUESSEL, SFTP_PASSWORT, CLOUDFLARE].iter().map(|n| n.to_string()).collect();
    if crate::db::einstellung(db, crate::statik::EINSTELLUNG_SCHLUESSEL).await.ok().flatten().is_some() {
        erwartet.insert(crate::statik::STANDSCHLUESSEL.to_string());
    }
    let nummern: Vec<i64> = sqlx::query_scalar("SELECT nummer FROM briefkasten_schluessel WHERE entfernt IS NULL").fetch_all(db).await.unwrap_or_default();
    erwartet.extend(nummern.into_iter().map(crate::schaufenster::briefkasten::schluessel_name));
    let anmeldung: Option<String> = sqlx::query_scalar("SELECT anmeldung FROM webspace WHERE id = 1").fetch_optional(db).await.ok().flatten().flatten();
    match anmeldung.as_deref() {
        Some("schluessel") => {
            erwartet.insert(SSH_SCHLUESSEL.to_string());
        }
        Some("passwort") => {
            erwartet.insert(SFTP_PASSWORT.to_string());
        }
        _ => {}
    }
    let cloudflare: Option<i64> = sqlx::query_scalar("SELECT id FROM cloudflare WHERE id = 1").fetch_optional(db).await.ok().flatten();
    if cloudflare.is_some() { erwartet.insert(CLOUDFLARE.to_string()); }
    // Texte und, ab Etappe 2c, Seiten (sie sind Texte).
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM texte WHERE website_schutz = 'schluessel'").fetch_all(db).await.unwrap_or_default();
    erwartet.extend(ids.into_iter().map(crate::statik::verschluesselung::name));
    let liste = crate::db::einstellung(db, crate::statik::verschluesselung::EINSTELLUNG_LISTE).await.ok().flatten().unwrap_or_default();
    let vermerkt = liste.as_array().map(|a| a.iter().filter_map(|v| v.as_str()).filter_map(|s| Uuid::parse_str(s).ok()).collect::<Vec<_>>()).unwrap_or_default();
    moeglich.extend(vermerkt.into_iter().map(crate::statik::verschluesselung::name));
    (erwartet, moeglich)
}

/// Liest die Schlüssel der Website aus dem Schlüsselbund. Dazu ein Satz, wenn einer fehlt, den die
/// Datenbank nennt, oder der Schlüsselbund nicht erreichbar ist (die Sicherung gelingt trotzdem),
/// und die Namen, die deshalb fehlen (`schluessel_fehlen` im Manifest).
async fn schluessel_sammeln(q: &Quelle) -> (Vec<Schluessel>, Option<String>, Vec<String>) {
    let (erwartet, moeglich) = schluessel_namen(&q.db).await;
    let Some(website) = q.website else {
        let satz = (!erwartet.is_empty()).then(|| "Die Website hat noch keine feste Kennung; die Sicherung enthält keine Schlüssel.".to_string());
        return (Vec::new(), satz, erwartet.into_iter().collect());
    };
    let mut gelesen = Vec::new();
    let mut fehlt = Vec::new();
    for name in erwartet.union(&moeglich) {
        match q.schluesselbund.lesen(website, name).await {
            Ok(Some(wert)) => gelesen.push(Schluessel { name: name.clone(), wert }),
            Ok(None) if erwartet.contains(name) => fehlt.push(name.clone()),
            Ok(None) => {}
            Err(f) => {
                tracing::warn!("Sicherung: Schlüsselbund nicht erreichbar: {}", f.text);
                let alle = erwartet.union(&moeglich).cloned().collect();
                return (Vec::new(), Some("Der Schlüsselbund war nicht erreichbar; die Sicherung enthält keine Schlüssel. Zurückgesetzt oder wiederhergestellt fehlen dann die Schlüssel zum Veröffentlichen.".into()), alle);
            }
        }
    }
    let satz = (!fehlt.is_empty()).then(|| format!("Im Schlüsselbund fehlten Einträge, die die Website kennt ({}); die Sicherung enthält sie nicht.", fehlt.join(", ")));
    (gelesen, satz, fehlt)
}

/// `schluessel.json` im Arbeitsspeicher, der beim Verwerfen überschrieben wird. Namen sind nach
/// [`schluessel_name_gueltig`] reine ASCII-Wörter, Werte Base64: Nichts braucht Maskierung.
fn schluessel_json(schluessel: &[Schluessel]) -> Zeroizing<Vec<u8>> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let platz = 64 + schluessel.iter().map(|k| k.name.len() + k.wert.len().div_ceil(3) * 4 + 32).sum::<usize>();
    // Vorher bemessen: So wächst der Puffer nie um und lässt keine Kopie im freien Speicher.
    let mut v = Zeroizing::new(Vec::with_capacity(platz));
    v.extend_from_slice(b"{\"format\":1,\"eintraege\":[");
    let mut text = Zeroizing::new(String::with_capacity(platz));
    for (i, k) in schluessel.iter().enumerate() {
        if i > 0 {
            v.push(b',');
        }
        v.extend_from_slice(b"{\"name\":\"");
        v.extend_from_slice(k.name.as_bytes());
        v.extend_from_slice(b"\",\"wert\":\"");
        text.clear();
        b64.encode_string(k.wert.as_slice(), &mut text);
        v.extend_from_slice(text.as_bytes());
        v.extend_from_slice(b"\"}");
    }
    v.extend_from_slice(b"]}\n");
    v
}

/// Ein Eintrag aus `schluessel.json`, wie er im Archiv steht; der Text wird beim Verwerfen
/// überschrieben.
#[derive(Deserialize)]
struct SchluesselRoh {
    name: String,
    wert: String,
}

impl Drop for SchluesselRoh {
    fn drop(&mut self) { self.wert.zeroize(); }
}

#[derive(Deserialize)]
struct SchluesselDatei {
    format: u32,
    eintraege: Vec<SchluesselRoh>,
}

/// Liest `schluessel.json` aus dem Archiv (höchstens [`SCHLUESSEL_GRENZE`]); nur bekannte Namen,
/// jeder höchstens einmal.
fn schluessel_lesen<R: Read>(e: &mut R, groesse: u64) -> Ergebnis<Vec<Schluessel>> {
    let unlesbar = || Fehler::ungueltig("Die Schlüssel in der Sicherung sind unlesbar.");
    if groesse > SCHLUESSEL_GRENZE {
        return Err(unlesbar());
    }
    let mut roh = Zeroizing::new(Vec::with_capacity(groesse as usize + 1));
    e.take(SCHLUESSEL_GRENZE).read_to_end(&mut roh)?;
    let datei: SchluesselDatei = serde_json::from_slice(&roh).map_err(|_| unlesbar())?;
    if datei.format != 1 {
        return Err(unlesbar());
    }
    let b64 = base64::engine::general_purpose::STANDARD;
    let mut namen = HashSet::new();
    let mut v = Vec::with_capacity(datei.eintraege.len());
    for k in &datei.eintraege {
        if !schluessel_name_gueltig(&k.name) || !namen.insert(k.name.clone()) {
            return Err(Fehler::ungueltig("Die Sicherung enthält einen unbekannten Schlüssel."));
        }
        let mut wert = Zeroizing::new(Vec::with_capacity(k.wert.len() / 4 * 3 + 3));
        b64.decode_vec(k.wert.as_bytes(), &mut wert).map_err(|_| unlesbar())?;
        v.push(Schluessel { name: k.name.clone(), wert });
    }
    Ok(v)
}

/// Was in eine Sicherung hineinkommt, außer Datenbank und Dateien, welche Ordner der obersten
/// Ebene wegbleiben (eine Notfallsicherung ohne Originale) und womit sie signiert wird.
struct Beilagen {
    anker: Option<serde_json::Value>,
    schluessel: Vec<Schluessel>,
    fehlen: Vec<String>,
    ohne: &'static [&'static str],
    signatur: ed25519_dalek::SigningKey,
}

fn verschluesselt_schreiben(q: &Quelle, empfaenger: &str, e: &Eintrag, o: &Path, schnappschuss: &Path, beilagen: Beilagen) -> Ergebnis<Fertig> {
    let empf = age::x25519::Recipient::from_str(empfaenger.trim()).map_err(|_| Fehler::intern("Der gespeicherte Empfänger der Sicherung ist ungültig."))?;
    let mut manifest = SicherungsManifest {
        format: FORMAT,
        id: e.id.clone(),
        art: e.art.clone(),
        fassung: q.fassung.clone(),
        schema: q.schema,
        erstellt: e.erstellt.clone(),
        inhalt: Inhalt::default(),
        schluessel: Some(fingerabdruck(empfaenger)),
        pruefschluessel: hex::encode(beilagen.signatur.verifying_key().as_bytes()),
        schluessel_fehlen: beilagen.fehlen,
        protokoll_anker: beilagen.anker,
        kennung: Some(q.kennung.clone()).filter(|k| !k.is_empty()),
        website: q.website.map(|w| w.to_string()),
    };
    let teil = o.join(format!(".{}.{}.teil", e.id, zufall()));
    let ziel = o.join(format!("{}.age", e.id));
    let ergebnis = (|| -> Ergebnis<Fertig> {
        let datei = neu_anlegen(&teil)?;
        let verschluesselung = age::Encryptor::with_recipients(std::iter::once(&empf as &dyn age::Recipient)).map_err(|e| Fehler::intern(format!("Verschlüsselung: {e}")))?;
        let age_schreiber = verschluesselung.wrap_output(MitPruefsumme { innen: io::BufWriter::new(datei), h: Sha256::new() })?;
        let gz = flate2::write::GzEncoder::new(age_schreiber, flate2::Compression::new(6));
        let mut b = tar::Builder::new(gz);
        let mut v = Verzeichnis::default();
        let schluessel = schluessel_json(&beilagen.schluessel);
        b.append_data(&mut kopf(schluessel.len() as u64), SCHLUESSEL_IM_ARCHIV, schluessel.as_slice())?;
        v.datei(SCHLUESSEL_IM_ARCHIV, schluessel.len() as u64, &Sha256::digest(schluessel.as_slice()));
        drop(schluessel);
        let db = File::open(schnappschuss)?;
        let n = db.metadata()?.len();
        let mut leser = MitHash::neu(GenauN { innen: db, rest: n, leer: false });
        b.append_data(&mut kopf(n), DATENBANK_IM_ARCHIV, &mut leser)?;
        v.datei(DATENBANK_IM_ARCHIV, leser.n, &leser.h.finalize());
        ablage_anhaengen(&mut b, &q.daten, Path::new(""), beilagen.ohne, &mut v)?;
        // Zuletzt das Manifest mit dem Verzeichnis von allem davor, dann seine Signatur.
        manifest.inhalt = v.inhalt();
        let roh = serde_json::to_vec_pretty(&manifest)?;
        let signatur = ed25519_dalek::Signer::sign(&beilagen.signatur, &roh);
        b.append_data(&mut kopf(roh.len() as u64), MANIFEST_IM_ARCHIV, roh.as_slice())?;
        b.append_data(&mut kopf(64), SIGNATUR_IM_ARCHIV, signatur.to_bytes().as_slice())?;
        let gz = b.into_inner()?;
        let age_schreiber = gz.finish()?;
        let mut pruef = age_schreiber.finish()?;
        pruef.flush()?;
        let sha256 = hex::encode(pruef.h.finalize());
        let datei = pruef.innen.into_inner().map_err(|e| Fehler::from(e.into_error()))?;
        datei.sync_all()?;
        let groesse = datei.metadata()?.len();
        drop(datei);
        std::fs::rename(&teil, &ziel)?;
        Ok(Fertig { groesse, sha256 })
    })();
    if ergebnis.is_err() {
        let _ = std::fs::remove_file(&teil);
    }
    ergebnis
}

/// Schreibt einen Schnappschuss der Datenbank nach `ziel`: alles, was bis zu diesem Augenblick
/// bestätigt war, auch aus dem WAL, ohne Schreibende aufzuhalten.
async fn schnappschuss_anlegen(db: &Pool, ziel: &Path) -> Ergebnis<()> {
    let pfad = ziel.to_str().ok_or_else(|| Fehler::intern("Der Ordner der Website hat einen Namen, den die Datenbank nicht lesen kann."))?;
    sqlx::query("VACUUM INTO $1").bind(pfad).execute(db).await?;
    Ok(())
}

/// Legt eine Sicherung an und wartet, bis sie fertig ist.
pub async fn anlegen(q: &Quelle, empfaenger: &str, art: &str) -> Ergebnis<(Eintrag, Fertig)> {
    let (e, sperre, o, signatur) = beginnen(q, empfaenger, art).await?;
    ausfuehren(q.clone(), empfaenger.to_string(), e, sperre, o, signatur).await
}

/// Legt eine Sicherung an, ohne auf ihr Ende zu warten (für `sicherung_anlegen`, damit die
/// Oberfläche nicht minutenlang wartet). Liefert den Eintrag im Stand `laeuft`.
pub async fn anlegen_im_hintergrund(q: Quelle, empfaenger: String, art: &'static str) -> Ergebnis<Eintrag> {
    let (e, sperre, o, signatur) = beginnen(&q, &empfaenger, art).await?;
    let kopie = e.clone();
    tokio::spawn(async move {
        if let Err(f) = ausfuehren(q, empfaenger, e, sperre, o, signatur).await {
            tracing::warn!("Sicherung fehlgeschlagen: {}", f.text);
        }
    });
    Ok(kopie)
}

/// Legt eine Notfallsicherung (Art [`NOTFALL`]) als `<id>.age` in `ordner` an und wartet, bis sie
/// fertig ist: Format 4 wie jede Sicherung, aber ohne Eckdaten daneben und, wenn `originale` aus
/// ist, ohne die Originale der Bibliothek ([`ORIGINALE`]). `erstellt` ist die Zeit im Manifest;
/// der Name auf dem Webspace nennt dieselbe. Sie nimmt dieselbe Sperre wie jede Sicherung; läuft
/// gerade eine andere, endet sie nach kurzem Warten mit 409 `sicherung_laeuft`. Liefert die
/// Kennung, Größe und Prüfsumme und einen Hinweis (etwa fehlende Schlüssel).
pub async fn notfall_anlegen(q: &Quelle, empfaenger: &str, ordner: &Path, originale: bool, erstellt: Zeitpunkt) -> Ergebnis<(String, Fertig, Option<String>)> {
    if !empfaenger_gueltig(empfaenger) {
        return Err(Fehler::neu(StatusCode::CONFLICT, "nicht_eingerichtet", "Die Sicherung ist noch nicht eingerichtet (es gibt keinen Schlüssel)."));
    }
    let signatur = signatur_lesen(&q.schluesselbund, empfaenger).await?;
    let Some(sperre) = Sperre::warten(&q.daten, Duration::from_secs(5)).await else {
        return Err(Fehler::neu(StatusCode::CONFLICT, "sicherung_laeuft", "Es lief gerade eine andere Sicherung dieser Website."));
    };
    ordner_anlegen(ordner)?;
    let e = Eintrag {
        id: neue_id(),
        art: NOTFALL.into(),
        status: "laeuft".into(),
        erstellt: erstellt.rfc3339_millis(),
        ende: None,
        groesse: 0,
        fassung: q.fassung.clone(),
        schema: q.schema,
        meldung: None,
        schluessel: Some(fingerabdruck(empfaenger)),
        website: q.website.map(|w| w.to_string()),
    };
    let schnappschuss = q.daten.join(format!("{SCHNAPPSCHUSS}{}.sqlite", e.id));
    // Erst den Anker festhalten: So steht er auch in `schluessel.json`.
    let anker = crate::protokoll::verankern(&q.db, &q.schluesselbund).await;
    let (schluessel, hinweis, fehlen) = schluessel_sammeln(q).await;
    let ergebnis = match schnappschuss_anlegen(&q.db, &schnappschuss).await {
        Ok(()) => {
            let (q2, empf, e2, o2, s2) = (q.clone(), empfaenger.to_string(), e.clone(), ordner.to_path_buf(), schnappschuss.clone());
            let beilagen = Beilagen { anker, schluessel, fehlen, ohne: if originale { &[] } else { &[ORIGINALE] }, signatur };
            tokio::task::spawn_blocking(move || verschluesselt_schreiben(&q2, &empf, &e2, &o2, &s2, beilagen))
                .await
                .map_err(|f| Fehler::intern(format!("Notfallsicherung abgebrochen: {f}")))
                .and_then(|r| r)
        }
        Err(f) => Err(f),
    };
    let _ = std::fs::remove_file(&schnappschuss);
    drop(sperre);
    ergebnis.map(|f| (e.id, f, hinweis))
}

/// Liest den Schlüssel zum Signieren, nimmt die Sperre und legt den Eintrag `laeuft` an, im
/// gewählten Ordner oder, vor einem riskanten Schritt notfalls, im eigenen. Ohne Schlüssel zum
/// Signieren entsteht kein Eintrag.
async fn beginnen(q: &Quelle, empfaenger: &str, art: &str) -> Ergebnis<(Eintrag, Sperre, PathBuf, ed25519_dalek::SigningKey)> {
    if !ARTEN.contains(&art) {
        return Err(Fehler::ungueltig("Unbekannte Art der Sicherung."));
    }
    if !empfaenger_gueltig(empfaenger) {
        return Err(Fehler::ungueltig("Die Sicherung ist noch nicht eingerichtet (es gibt keinen Schlüssel). Richte sie unter Einstellungen › Sicherung und Schlüssel ein."));
    }
    let signatur = signatur_lesen(&q.schluesselbund, empfaenger).await?;
    let o = q.orte.ziel(art == "vor_schritt")?;
    let Some(sperre) = Sperre::warten(&q.daten, Duration::from_secs(2)).await else {
        return Err(Fehler::konflikt("Es läuft bereits eine Sicherung. Bitte warte, bis sie fertig ist."));
    };
    let e = Eintrag {
        id: neue_id(),
        art: art.into(),
        status: "laeuft".into(),
        // Millisekunden, damit zwei Sicherungen derselben Sekunde richtig sortiert werden.
        erstellt: Zeitpunkt::jetzt().rfc3339_millis(),
        ende: None,
        groesse: 0,
        fassung: q.fassung.clone(),
        schema: q.schema,
        meldung: None,
        schluessel: Some(fingerabdruck(empfaenger)),
        website: q.website.map(|w| w.to_string()),
    };
    eintrag_schreiben(&o, &e)?;
    Ok((e, sperre, o, signatur))
}

async fn ausfuehren(q: Quelle, empfaenger: String, mut e: Eintrag, sperre: Sperre, o: PathBuf, signatur: ed25519_dalek::SigningKey) -> Ergebnis<(Eintrag, Fertig)> {
    let schnappschuss = q.daten.join(format!("{SCHNAPPSCHUSS}{}.sqlite", e.id));
    // Erst den Anker festhalten: So steht er auch in `schluessel.json`.
    let anker = crate::protokoll::verankern(&q.db, &q.schluesselbund).await;
    let (schluessel, hinweis, fehlen) = schluessel_sammeln(&q).await;
    let angelegt = schnappschuss_anlegen(&q.db, &schnappschuss).await;
    let ergebnis = match angelegt {
        Ok(()) => {
            let (e2, o2, s2) = (e.clone(), o.clone(), schnappschuss.clone());
            let beilagen = Beilagen { anker, schluessel, fehlen, ohne: &[], signatur };
            tokio::task::spawn_blocking(move || verschluesselt_schreiben(&q, &empfaenger, &e2, &o2, &s2, beilagen))
                .await
                .map_err(|f| Fehler::intern(format!("Sicherung abgebrochen: {f}")))
                .and_then(|r| r)
        }
        Err(f) => Err(f),
    };
    let _ = std::fs::remove_file(&schnappschuss);
    e.ende = Some(jetzt());
    let r = match ergebnis {
        Ok(f) => {
            e.status = "fertig".into();
            e.groesse = f.groesse;
            e.meldung = hinweis;
            eintrag_schreiben(&o, &e)?;
            Ok((e, f))
        }
        Err(f) => {
            e.status = "fehlgeschlagen".into();
            e.meldung = Some(f.text.clone());
            let _ = eintrag_schreiben(&o, &e);
            Err(f)
        }
    };
    drop(sperre);
    r
}

/// Markiert Sicherungen, die als laufend eingetragen sind, aber nicht mehr laufen (das Programm
/// wurde mitten in einer Sicherung beendet), als fehlgeschlagen und räumt ihre Reste weg:
/// Arbeitsdateien in den Sicherungsordnern, Schnappschüsse im Ordner der Website. Nur, solange
/// hier keine Sicherung läuft.
pub fn verwaiste_bereinigen(orte: &Orte, daten: &Path) {
    let Some(_sperre) = Sperre::nehmen(daten) else { return };
    let reste = |ordner: &Path, passt: &dyn Fn(&str) -> bool| {
        for (n, art) in eintraege(ordner).unwrap_or_default() {
            let Some(n) = n.to_str().filter(|n| art == Art::Datei && passt(n)) else { continue };
            tracing::info!("Sicherung: Rest einer abgebrochenen Sicherung entfernt ({n})");
            let _ = std::fs::remove_file(ordner.join(n));
        }
    };
    for o in orte.lesbare() {
        for mut e in liste_in(&o).into_iter().filter(|e| e.status == "laeuft" && orte.eigener(e)) {
            e.status = "fehlgeschlagen".into();
            e.meldung = Some("Die Sicherung wurde unterbrochen, weil das Programm beendet wurde.".into());
            e.ende = Some(jetzt());
            let _ = eintrag_schreiben(&o, &e);
            // Der Rest dieser Sicherung (in einem gemeinsamen Ordner nur die eigenen).
            let id = e.id.clone();
            reste(&o, &|n| n.starts_with(&format!(".{id}.")) && n.ends_with(".teil"));
        }
        if o == orte.eigen {
            reste(&o, &|n| n.starts_with('.') && n.ends_with(".teil"));
        }
    }
    reste(daten, &|n| n.starts_with(SCHNAPPSCHUSS));
}

// ------------------------------------------------------------ Aufbewahrung

/// Welche Sicherungen gehen (Kennungen). Es bleiben:
///
/// - von `geplant` und `manuell` die neuesten `aufbewahren` fertigen, dazu je Kalendermonat
///   (Ortszeit) die neueste fertige, für die letzten [`MONATE_BEHALTEN`] Monate (der laufende
///   eingeschlossen);
/// - von `vor_schritt` die neuesten [`VOR_SCHRITT_BEHALTEN`] fertigen;
/// - immer die neueste fertige überhaupt, und jede, die noch läuft.
///
/// Fehlgeschlagene gehen nach einem Tag.
pub fn zu_loeschen(alle: &[Eintrag], aufbewahren: usize, jetzt: &Ortszeit) -> Vec<String> {
    let mut v: Vec<&Eintrag> = alle.iter().collect();
    v.sort_by(|a, b| b.erstellt.cmp(&a.erstellt).then(b.id.cmp(&a.id)));
    let zeit = |e: &Eintrag| Zeitpunkt::rfc3339_lesen(&e.erstellt);
    let fertig: Vec<&Eintrag> = v.iter().copied().filter(|e| e.status == "fertig").collect();
    let mut bleibt: HashSet<&str> = HashSet::new();
    bleibt.extend(fertig.first().map(|e| e.id.as_str()));
    bleibt.extend(fertig.iter().filter(|e| e.art == "vor_schritt").take(VOR_SCHRITT_BEHALTEN).map(|e| e.id.as_str()));
    let regulaer: Vec<&Eintrag> = fertig.iter().copied().filter(|e| e.art != "vor_schritt").collect();
    bleibt.extend(regulaer.iter().take(aufbewahren.max(1)).map(|e| e.id.as_str()));
    let monat = |t: Zeitpunkt| {
        let d = jetzt.zu(t).datum();
        d.jahr() * 12 + d.monat() as i32
    };
    let dieser = monat(jetzt.utc());
    let mut monate = HashSet::new();
    for e in &regulaer {
        let Some(m) = zeit(e).map(monat) else { continue };
        if m > dieser - MONATE_BEHALTEN && m <= dieser && monate.insert(m) {
            bleibt.insert(e.id.as_str());
        }
    }
    let gestern = jetzt.utc() - Dauer::tage(1);
    v.iter()
        .filter(|e| match e.status.as_str() {
            "fertig" => !bleibt.contains(e.id.as_str()),
            "fehlgeschlagen" => zeit(e).is_some_and(|t| t < gestern),
            _ => false,
        })
        .map(|e| e.id.clone())
        .collect()
}

/// Wendet die Aufbewahrung an ([`zu_loeschen`]) über die Sicherungen an beiden Orten. Ist der
/// gewählte Ordner nicht erreichbar, geht nichts: Die Liste wäre unvollständig.
pub fn aufraeumen(orte: &Orte, aufbewahren: usize) -> usize {
    if !orte.erreichbar() {
        return 0;
    }
    let weg = zu_loeschen(&liste(orte), aufbewahren, &Ortszeit::jetzt());
    let mut n = 0;
    for id in &weg {
        match loeschen(orte, id) {
            Ok(()) => n += 1,
            Err(f) => tracing::warn!("Sicherung {id} nicht gelöscht: {}", f.text),
        }
    }
    n
}

// ------------------------------------------------------------ Zeitplan

/// Der Abstand der geplanten Sicherungen: 24 Stunden; `None` bei `aus`. Ein früher gespeicherter
/// anderer Rhythmus gilt als täglich, damit nie eine Sicherung still ausbleibt.
fn abstand(rhythmus: &str) -> Option<Dauer> { (rhythmus != "aus").then_some(Dauer::stunden(24)) }

/// Nach einem Fehlschlag frühestens so viel später der nächste Versuch.
pub const NACH_FEHLSCHLAG: Dauer = Dauer::stunden(1);

/// Ist eine geplante Sicherung fällig? Sobald seit der letzten gelungenen geplanten Sicherung
/// (`letzte`) 24 Stunden vergangen sind, wann immer die
/// Werkstatt dann läuft; nach einem Fehlschlag frühestens eine Stunde später.
pub fn faellig(rhythmus: &str, letzte: Option<Zeitpunkt>, fehlschlag: Option<Zeitpunkt>, jetzt: Zeitpunkt) -> bool {
    let Some(a) = abstand(rhythmus) else { return false };
    letzte.is_none_or(|l| jetzt - l >= a) && fehlschlag.is_none_or(|f| jetzt - f >= NACH_FEHLSCHLAG)
}

/// Wann die nächste geplante Sicherung fällig wird (frühestens jetzt); `None` bei `aus`.
pub fn naechster_termin(rhythmus: &str, letzte: Option<Zeitpunkt>, fehlschlag: Option<Zeitpunkt>, jetzt: Zeitpunkt) -> Option<Zeitpunkt> {
    let a = abstand(rhythmus)?;
    let termine = [letzte.and_then(|l| l.plus(a)), fehlschlag.and_then(|f| f.plus(NACH_FEHLSCHLAG)), Some(jetzt)];
    termine.into_iter().flatten().max()
}

/// Die letzte gelungene und der letzte fehlgeschlagene Versuch einer geplanten Sicherung.
pub fn geplante(liste: &[Eintrag]) -> (Option<Zeitpunkt>, Option<Zeitpunkt>) {
    let zeit = |status: &str| liste.iter().filter(|s| s.art == "geplant" && s.status == status).filter_map(|s| Zeitpunkt::rfc3339_lesen(&s.erstellt)).max();
    (zeit("fertig"), zeit("fehlgeschlagen"))
}

// ------------------------------------------------------------ Wiederherstellen

/// Entschlüsselt eine Sicherung; liefert das tar.gz als Datenstrom.
pub fn entschluesseln(datei: File, schluessel: &str) -> Ergebnis<impl Read> { entschluesseln_mit(datei, &identitaet_lesen(schluessel)?) }

fn entschluesseln_mit(datei: File, identitaet: &age::x25519::Identity) -> Ergebnis<impl Read> {
    let d = age::Decryptor::new_buffered(io::BufReader::new(datei)).map_err(|_| Fehler::ungueltig("Das ist keine verschlüsselte Publisher-Sicherung (age)."))?;
    let r = d
        .decrypt(std::iter::once(identitaet as &dyn age::Identity))
        .map_err(|_| Fehler::ungueltig("Der Wiederherstellungsschlüssel passt nicht zu dieser Sicherung.").mit_details(serde_json::json!({ "feld": "schluessel" })))?;
    Ok(flate2::read::GzDecoder::new(r))
}

/// Grenzen beim Auspacken gegen eine Packbombe (wenige Bytes, die ausgepackt die Platte füllen).
/// Bilder und Originale lassen sich kaum packen, die Datenbank um ein Mehrfaches; eine Sicherung
/// von Publisher bleibt so weit unter dem 64-Fachen ihrer Datei.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grenzen {
    /// Höchstens so viele Bytes in Dateien.
    pub bytes: u64,
    /// Höchstens so viele Einträge.
    pub eintraege: u64,
}

impl Grenzen {
    /// Für eine verschlüsselte Datei mit `groesse` Bytes: das 64-Fache, mindestens 1 GiB, und ein
    /// Eintrag je 512 Bytes, mindestens 100 000.
    pub fn fuer(groesse: u64) -> Grenzen {
        Grenzen { bytes: groesse.saturating_mul(GRENZE_FAKTOR).max(GRENZE_MINDESTENS), eintraege: (groesse / BYTES_JE_EINTRAG).max(EINTRAEGE_MINDESTENS) }
    }
}

/// Liest höchstens `rest` Bytes; kommt danach noch etwas, ist das ein Fehler. Das begrenzt, was
/// das Archiv außerhalb der Dateien beansprucht (lange Namen, Füllbytes), auch im Arbeitsspeicher.
struct Begrenzt<R> {
    innen: R,
    rest: u64,
}

impl<R: Read> Read for Begrenzt<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.rest == 0 {
            let mut eins = [0u8; 1];
            return match self.innen.read(&mut eins)? {
                0 => Ok(0),
                _ => Err(io::Error::new(io::ErrorKind::InvalidData, "Sicherung zu groß")),
            };
        }
        let max = buf.len().min(self.rest.min(usize::MAX as u64) as usize);
        let n = self.innen.read(&mut buf[..max])?;
        self.rest -= n as u64;
        Ok(n)
    }
}

/// Wohin eine Sicherung ausgepackt wird.
pub struct Ziel<'a> {
    /// Die Datei für den Schnappschuss der Datenbank (es darf sie noch nicht geben).
    pub datenbank: &'a Path,
    /// Der Ordner für die Dateien der Website (`daten/…` im Archiv); es muss ihn geben.
    pub ablage: &'a Path,
    pub grenzen: Grenzen,
}

/// Legt die Ordner von `rel` unter `basis` an, einen nach dem anderen. Ein vorhandener Teil muss
/// ein Ordner sein; eine Verknüpfung wird nie verfolgt.
fn pfad_anlegen(basis: &Path, rel: &Path) -> io::Result<PathBuf> {
    let mut p = basis.to_path_buf();
    for teil in rel.components() {
        p.push(teil);
        match art(&p)? {
            Some(Art::Ordner) => {}
            None => ordner_anlegen(&p)?,
            Some(_) => return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{} ist kein Ordner", p.display()))),
        }
    }
    Ok(p)
}

/// Was aus einer Sicherung kommt, außer Datenbank und Dateien (die liegen auf der Platte).
#[derive(Debug)]
pub struct Entpackt {
    /// Das geprüfte Inhaltsverzeichnis.
    pub manifest: SicherungsManifest,
    /// Die Schlüssel, nur im Arbeitsspeicher.
    pub schluessel: Vec<Schluessel>,
    /// Was der Schnappschuss als Einträge des Schlüsselbunds kennt ([`datenbank_pruefen`]).
    pub namen: BTreeSet<String>,
    /// Der Empfänger des Wiederherstellungsschlüssels, mit dem die Sicherung lesbar war, und der
    /// Schlüssel zum Signieren dazu ([`Entpackt::signatur_ablegen`]).
    empfaenger: Option<String>,
    signatur: Option<ed25519_dalek::SigningKey>,
}

impl Entpackt {
    /// Legt den Schlüssel zum Signieren für den Wiederherstellungsschlüssel ab, mit dem diese
    /// Sicherung lesbar war: Übernimmt die Werkstatt ihn, gelingen ihre Sicherungen gleich.
    pub async fn signatur_ablegen(&self, bund: &Schluesselbund) -> Ergebnis<()> {
        match (&self.empfaenger, &self.signatur) {
            (Some(e), Some(s)) => signatur_speichern(bund, e, s).await,
            _ => Ok(()),
        }
    }
}

/// Prüft das Inhaltsverzeichnis: ein lesbares Format und kein neueres Schema als das eingebaute.
fn manifest_pruefen(m: &SicherungsManifest) -> Ergebnis<()> {
    format_pruefen(u64::from(m.format))?;
    let eingebaut = super::schema_eingebaut();
    if m.schema > eingebaut {
        return Err(Fehler::ungueltig(format!(
            "Diese Sicherung stammt aus einer neueren Fassung von Publisher ({}, Datenbankstand {}); diese Fassung kennt Stand {eingebaut}. Installiere zuerst die neuere Fassung.",
            m.fassung, m.schema
        )));
    }
    Ok(())
}

fn format_pruefen(format: u64) -> Ergebnis<()> {
    if format > u64::from(FORMAT) {
        return Err(Fehler::ungueltig(format!("Diese Sicherung stammt aus einer neueren Fassung von Publisher (Format {format}). Installiere zuerst die neuere Fassung.")));
    }
    if !LESBARE_FORMATE.iter().any(|f| u64::from(*f) == format) {
        return Err(Fehler::ungueltig(format!("Diese Sicherung hat das Format {format} (vor Publisher 1.0.0, ohne Signatur) und lässt sich mit dieser Fassung nicht zurückspielen.")));
    }
    Ok(())
}

/// Kopiert einen Eintrag von genau `groesse` Bytes und liefert seinen SHA-256.
fn kopieren_mit_hash<R: Read>(e: R, f: &mut File, groesse: u64) -> Ergebnis<[u8; 32]> {
    let mut leser = MitHash::neu(e.take(groesse));
    io::copy(&mut leser, f)?;
    if leser.n != groesse {
        return Err(Fehler::ungueltig("Die Sicherung ist beschädigt."));
    }
    Ok(leser.h.finalize().into())
}

/// Packt das tar.gz einer Sicherung (bereits entschlüsselt) sicher aus und prüft es: nur
/// `schluessel.json`, `datenbank.sqlite`, `daten/…`, zuletzt `manifest.json` und
/// `manifest.json.sig`, nur Ordner und gewöhnliche Dateien mit Namen, die auf jedem System gelten,
/// jede neu angelegt und ohne Verknüpfungen zu folgen, in den [`Grenzen`]. Die Schlüssel kommen
/// nicht auf die Platte, sondern in die Antwort. Gelingt nur, wenn `pruefschluessel` die Signatur
/// des Manifests bestätigt und das Verzeichnis des Ausgepackten zu seinem `inhalt` passt; sonst
/// gilt alles Ausgepackte nichts (der Aufrufer entfernt den Arbeitsordner).
pub fn entpacken_in<R: Read>(quelle: R, ziel: &Ziel, pruefschluessel: &ed25519_dalek::VerifyingKey) -> Ergebnis<Entpackt> {
    use tar::EntryType::{Continuous, Directory, Regular};
    let beschaedigt = || Fehler::ungueltig("Die Sicherung ist beschädigt.");
    let unlesbar = || Fehler::ungueltig("Das Inhaltsverzeichnis der Sicherung ist unlesbar.");
    let zu_gross = || Fehler::ungueltig("Die Sicherung würde ausgepackt weit größer, als eine Sicherung von Publisher sein kann. Publisher packt sie nicht weiter aus.");
    let g = ziel.grenzen;
    // Was außerhalb der Dateien im Archiv stehen darf: Köpfe, lange Namen, Füllbytes, das Manifest.
    let rahmen = g.eintraege.saturating_mul(4096).saturating_add(2 * MANIFEST_GRENZE);
    let mut archiv = tar::Archive::new(Begrenzt { innen: quelle, rest: g.bytes.saturating_add(rahmen) });
    let mut v = Verzeichnis::default();
    let mut manifest: Option<Vec<u8>> = None;
    let mut signatur: Option<[u8; 64]> = None;
    let mut schluessel: Option<Vec<Schluessel>> = None;
    let mut datenbank = false;
    let (mut bytes, mut anzahl) = (0u64, 0u64);
    for e in archiv.entries().map_err(|_| beschaedigt())? {
        let mut e = e.map_err(|_| beschaedigt())?;
        if signatur.is_some() {
            return Err(Fehler::ungueltig("Die Sicherung enthält nach ihrer Signatur noch etwas."));
        }
        anzahl += 1;
        if anzahl > g.eintraege {
            return Err(zu_gross());
        }
        let pfad = e.path().map_err(|_| Fehler::ungueltig("Die Sicherung enthält einen ungültigen Pfad."))?.into_owned();
        let sauber = pfad.components().all(|c| matches!(c, Component::Normal(n) if name_gueltig(n)));
        let fest = [MANIFEST_IM_ARCHIV, SIGNATUR_IM_ARCHIV, SCHLUESSEL_IM_ARCHIV, DATENBANK_IM_ARCHIV].iter().any(|n| pfad == Path::new(n));
        if !sauber || !(fest || pfad.starts_with("daten")) {
            return Err(Fehler::ungueltig(format!("Die Sicherung enthält einen unzulässigen Pfad ({}).", pfad.display())));
        }
        if manifest.is_some() && pfad != Path::new(SIGNATUR_IM_ARCHIV) {
            return Err(Fehler::ungueltig("In der Sicherung folgt auf das Inhaltsverzeichnis etwas anderes als die Signatur."));
        }
        let art = e.header().entry_type();
        let groesse = e.header().size().map_err(|_| beschaedigt())?;
        if matches!(art, Regular | Continuous) {
            bytes = bytes.saturating_add(groesse);
            if bytes > g.bytes {
                return Err(zu_gross());
            }
        }
        let unter_daten: Option<PathBuf> = pfad.strip_prefix("daten").ok().map(Path::to_path_buf);
        let doppelt = || Fehler::ungueltig(format!("Die Sicherung enthält {} zweimal.", pfad.display()));
        let text = pfad_text(&pfad);
        match (art, unter_daten) {
            (Directory, Some(rel)) => {
                pfad_anlegen(ziel.ablage, &rel)?;
                v.ordner(&text);
            }
            (Regular | Continuous, Some(rel)) => {
                let name = rel.file_name().ok_or_else(beschaedigt)?;
                let eltern = pfad_anlegen(ziel.ablage, rel.parent().unwrap_or(Path::new("")))?;
                let mut f = neu_anlegen(&eltern.join(name))?;
                let h = kopieren_mit_hash(&mut e, &mut f, groesse)?;
                v.datei(&text, groesse, &h);
            }
            (Regular | Continuous, None) if pfad == Path::new(MANIFEST_IM_ARCHIV) => {
                if groesse > MANIFEST_GRENZE {
                    return Err(unlesbar());
                }
                let mut roh = Vec::with_capacity(groesse as usize);
                (&mut e).take(MANIFEST_GRENZE).read_to_end(&mut roh)?;
                // Ein älteres Format (das Manifest stand dort am Anfang) fällt hier gleich auf,
                // bevor etwas ausgepackt ist. Ablehnen geht auch ohne Signatur.
                let format = serde_json::from_slice::<serde_json::Value>(&roh).ok().and_then(|m| m.get("format").and_then(serde_json::Value::as_u64)).ok_or_else(unlesbar)?;
                format_pruefen(format)?;
                manifest = Some(roh);
            }
            (Regular | Continuous, None) if pfad == Path::new(SIGNATUR_IM_ARCHIV) => {
                if manifest.is_none() || groesse != 64 {
                    return Err(beschaedigt());
                }
                let mut sig = [0u8; 64];
                e.read_exact(&mut sig).map_err(|_| beschaedigt())?;
                signatur = Some(sig);
            }
            (Regular | Continuous, None) if pfad == Path::new(SCHLUESSEL_IM_ARCHIV) => {
                if schluessel.is_some() {
                    return Err(doppelt());
                }
                let mut leser = MitHash::neu(&mut e);
                schluessel = Some(schluessel_lesen(&mut leser, groesse)?);
                if leser.n != groesse {
                    return Err(beschaedigt());
                }
                v.datei(SCHLUESSEL_IM_ARCHIV, groesse, &leser.h.finalize());
            }
            (Regular | Continuous, None) => {
                if datenbank {
                    return Err(doppelt());
                }
                let mut f = neu_anlegen(ziel.datenbank)?;
                let h = kopieren_mit_hash(&mut e, &mut f, groesse)?;
                f.sync_all()?;
                v.datei(DATENBANK_IM_ARCHIV, groesse, &h);
                datenbank = true;
            }
            _ => return Err(Fehler::ungueltig(format!("Die Sicherung enthält einen unzulässigen Eintrag ({}).", pfad.display()))),
        }
    }
    let roh = manifest.ok_or_else(|| Fehler::ungueltig("Der Sicherung fehlt ihr Inhaltsverzeichnis."))?;
    let signatur = signatur.ok_or_else(|| Fehler::ungueltig(NICHT_SIGNIERT))?;
    pruefschluessel.verify_strict(&roh, &ed25519_dalek::Signature::from_bytes(&signatur)).map_err(|_| Fehler::ungueltig(NICHT_SIGNIERT))?;
    let m = serde_json::from_slice::<SicherungsManifest>(&roh).map_err(|_| unlesbar())?;
    manifest_pruefen(&m)?;
    if m.inhalt != v.inhalt() {
        return Err(Fehler::ungueltig("Die Sicherung ist beschädigt: Ihr Inhalt passt nicht zum signierten Inhaltsverzeichnis."));
    }
    if !datenbank {
        return Err(Fehler::ungueltig("Der Sicherung fehlt die Datenbank."));
    }
    let schluessel = schluessel.ok_or_else(|| Fehler::ungueltig("Der Sicherung fehlen die Schlüssel (schluessel.json)."))?;
    Ok(Entpackt { manifest: m, schluessel, namen: BTreeSet::new(), empfaenger: None, signatur: None })
}

/// Entschlüsselt, packt nach `ziel` aus (`ziel/manifest.json`, `ziel/datenbank.sqlite`,
/// `ziel/daten/…`) und prüft die Signatur mit dem Schlüssel, der aus `schluessel` folgt; die
/// Schlüssel nur in die Antwort. `datei` muss eine gewöhnliche Datei sein, keine Verknüpfung.
pub fn entschluesseln_und_entpacken(datei: &Path, schluessel: &str, ziel: &Path) -> Ergebnis<Entpackt> {
    let unlesbar = || Fehler::nicht_gefunden("Die Sicherungsdatei ist nicht lesbar.");
    let identitaet = identitaet_lesen(schluessel)?;
    let f = datei_oeffnen(datei).map_err(|_| unlesbar())?.ok_or_else(|| Fehler::ungueltig("Die Sicherung muss eine gewöhnliche Datei sein (keine Verknüpfung, kein Ordner)."))?;
    let grenzen = Grenzen::fuer(f.metadata()?.len());
    let r = entschluesseln_mit(f, &identitaet)?;
    std::fs::create_dir_all(ziel)?;
    let ablage = ziel.join("daten");
    ordner_anlegen(&ablage)?;
    let signatur = signatur_aus(&identitaet);
    let mut e = entpacken_in(r, &Ziel { datenbank: &ziel.join(DATENBANK_IM_ARCHIV), ablage: &ablage, grenzen }, &signatur.verifying_key())?;
    e.empfaenger = Some(identitaet.to_public().to_string());
    e.signatur = Some(signatur);
    atomar_schreiben(ziel, MANIFEST_IM_ARCHIV, &serde_json::to_vec_pretty(&e.manifest)?)?;
    Ok(e)
}

/// Prüft den ausgepackten Schnappschuss `datei` mit `PRAGMA quick_check`, bevor er etwas ersetzt,
/// und merkt sich, welche Einträge des Schlüsselbunds er kennt ([`Entpackt::namen`]). Die kurze
/// Verbindung legt keine neue Datenbank an (`create_if_missing(false)`); was sie im Arbeitsordner
/// hinterlässt, verschwindet mit ihm.
pub async fn datenbank_pruefen(e: &mut Entpackt, datei: &Path) -> Ergebnis<()> {
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    let beschaedigt = || Fehler::ungueltig("Die Datenbank in der Sicherung ist beschädigt; Publisher setzt sie nicht ein.");
    let optionen = SqliteConnectOptions::new().filename(datei).create_if_missing(false).busy_timeout(Duration::from_secs(2));
    let pool = SqlitePoolOptions::new().max_connections(1).connect_with(optionen).await.map_err(|f| {
        tracing::warn!("Sicherung: Datenbank nicht zu öffnen: {f}");
        beschaedigt()
    })?;
    let r = async {
        let zeilen: Vec<String> = sqlx::query_scalar("PRAGMA quick_check").fetch_all(&pool).await.map_err(|f| {
            tracing::warn!("Sicherung: quick_check nicht gelaufen: {f}");
            beschaedigt()
        })?;
        if zeilen != ["ok"] {
            tracing::warn!("Sicherung: quick_check meldet {}", zeilen.iter().take(5).cloned().collect::<Vec<_>>().join("; "));
            return Err(beschaedigt());
        }
        e.namen = eigene_schluessel(&pool).await;
        Ok(())
    }
    .await;
    pool.close().await;
    r
}

/// Alle Einträge des Schlüsselbunds, die die Datenbank `db` als Einträge ihrer Website kennt: die
/// festen Namen, die Schlüssel des Briefkastens und der verschlüsselten Inhalte.
pub async fn eigene_schluessel(db: &Pool) -> BTreeSet<String> {
    let (erwartet, moeglich) = schluessel_namen(db).await;
    erwartet.union(&moeglich).cloned().collect()
}

/// Was nach dem Wiederherstellen aus dem Schlüsselbund der Website fort muss: Einträge, die die
/// Werkstatt als ihre erkennt (`kandidaten`: was die Datenbank vorher und die aus der Sicherung
/// kennen), die die Sicherung aber nicht enthält. Es gelten nur die Schlüssel der Sicherung. Fehlte
/// ein Eintrag schon beim Sichern im Schlüsselbund (`schluessel_fehlen`), bleibt er, wie er ist;
/// nie aber der Zugang zum Webspace oder zu Cloudflare: Ein SSH-Schlüssel, Passwort oder Token, das
/// die Sicherung nicht nennt, gehört womöglich zu einem anderen Host oder Konto.
pub fn ueberzaehlig(kandidaten: &BTreeSet<String>, e: &Entpackt) -> Vec<String> {
    use crate::schaufenster::cloudflare::TOKEN as CLOUDFLARE;
    use crate::schaufenster::webspace::{SFTP_PASSWORT, SSH_SCHLUESSEL};
    let in_sicherung: BTreeSet<&str> = e.schluessel.iter().map(|k| k.name.as_str()).collect();
    kandidaten
        .iter()
        .filter(|n| schluessel_name_gueltig(n) && !in_sicherung.contains(n.as_str()))
        .filter(|n| [SSH_SCHLUESSEL, SFTP_PASSWORT, CLOUDFLARE].contains(&n.as_str()) || !e.manifest.schluessel_fehlen.contains(n))
        .cloned()
        .collect()
}

/// Ersetzt die Dateien der Website durch die ausgepackten (`<entpackt>/daten`). Datenbank und
/// Sicherungen bleiben, ebenso alles, was die Sicherung nicht enthält.
pub fn ablage_wiederherstellen(entpackt: &Path, daten: &Path) -> Ergebnis<()> {
    let quelle = entpackt.join("daten");
    match art(&quelle)? {
        Some(Art::Ordner) => ablage_einsetzen(&quelle, daten),
        None => Ok(()),
        Some(_) => Err(Fehler::ungueltig("Die ausgepackte Sicherung ist unvollständig.")),
    }
}

/// Die Datei der Datenbank und ihre Begleiter (WAL, gemeinsamer Speicher).
fn datenbank_dateien() -> [String; 3] {
    let db = crate::konfig::DATENBANK;
    [db.to_string(), format!("{db}-wal"), format!("{db}-shm")]
}

/// Setzt eine ausgepackte Sicherung (`entpackt`, aus [`entschluesseln_und_entpacken`]) in den
/// Ordner der Website ein; die Datenbank muss geschlossen sein. Erst die Datenbank (die bisherige
/// samt `-wal` und `-shm` kommt nach `<entpackt>/vorher/`), dann die Dateien. Scheitert ein
/// Schritt, kommt der alte Stand vollständig zurück.
pub fn einsetzen(entpackt: &Path, daten: &Path) -> Ergebnis<()> {
    let vorher = entpackt.join("vorher");
    ordner_anlegen(&vorher)?;
    let mut beiseite = Vec::new();
    let mut schritt = || -> io::Result<()> {
        for n in datenbank_dateien() {
            if art(&daten.join(&n))?.is_some() {
                std::fs::rename(daten.join(&n), vorher.join(&n))?;
                beiseite.push(n);
            }
        }
        std::fs::rename(entpackt.join(DATENBANK_IM_ARCHIV), daten.join(crate::konfig::DATENBANK))
    };
    let r = schritt();
    let zurueck = |beiseite: &[String]| {
        let _ = std::fs::rename(daten.join(crate::konfig::DATENBANK), entpackt.join(DATENBANK_IM_ARCHIV));
        for n in beiseite {
            let _ = entfernen(&daten.join(n));
            if let Err(f) = std::fs::rename(vorher.join(n), daten.join(n)) {
                tracing::error!("Zurücksetzen: {n} nicht zurückgelegt: {f}");
            }
        }
    };
    if let Err(f) = r {
        zurueck(&beiseite);
        tracing::error!("Zurücksetzen: Datenbank nicht ersetzt: {f}");
        return Err(Fehler::intern("Die Datenbank der Website ließ sich nicht ersetzen. Die Website ist unverändert."));
    }
    if let Err(f) = ablage_wiederherstellen(entpackt, daten) {
        zurueck(&beiseite);
        return Err(f);
    }
    Ok(())
}

/// Setzt alle Einträge von `quelle` (nach [`gehoert_zur_ablage`]) in `daten` ein. Erst
/// beiseitelegen, dann einsetzen, zuletzt löschen. Scheitert ein Schritt, kommt der alte Stand
/// vollständig zurück; die Dateien sind nie halb ersetzt.
pub fn ablage_einsetzen(quelle: &Path, daten: &Path) -> Ergebnis<()> {
    let namen: Vec<OsString> = eintraege(quelle)?.into_iter().map(|(n, _)| n).filter(|n| gehoert_zur_ablage(n)).collect();
    ablage_einsetzen_namen(quelle, &namen, daten)
}

fn ablage_einsetzen_namen(quelle: &Path, namen: &[OsString], daten: &Path) -> Ergebnis<()> {
    let marke = zufall();
    let mut beiseite: Vec<(OsString, PathBuf)> = Vec::new();
    let mut eingesetzt: Vec<PathBuf> = Vec::new();
    let mut schritt = || -> io::Result<()> {
        for name in namen {
            let ziel = daten.join(name);
            if art(&ziel)?.is_some() {
                let b = daten.join(format!(".alt-{marke}-{}", name.to_string_lossy()));
                std::fs::rename(&ziel, &b)?;
                beiseite.push((name.clone(), b));
            }
            verschieben(&quelle.join(name), &ziel)?;
            eingesetzt.push(ziel);
        }
        Ok(())
    };
    match schritt() {
        Ok(()) => {
            for (_, b) in beiseite {
                let _ = entfernen(&b);
            }
            Ok(())
        }
        Err(e) => {
            // Rückweg: Eingesetztes wieder heraus, Beiseitegelegtes zurück an seinen Platz.
            for z in eingesetzt {
                let _ = entfernen(&z);
            }
            let mut offen = Vec::new();
            for (name, b) in beiseite.into_iter().rev() {
                let ziel = daten.join(&name);
                let _ = entfernen(&ziel);
                if std::fs::rename(&b, &ziel).is_err() {
                    offen.push(b.display().to_string());
                }
            }
            tracing::error!("Dateien der Website nicht ersetzt: {e}");
            let rest = if offen.is_empty() { "Die bisherigen Dateien sind unverändert.".to_string() } else { format!("Bitte im Ordner der Website von Hand zurückbenennen: {}.", offen.join(", ")) };
            Err(Fehler::intern(format!("Die Dateien der Website ließen sich nicht ersetzen. {rest}")))
        }
    }
}

/// Umbenennen; liegt das Ziel auf einem anderen Datenträger, kopieren und dann löschen.
fn verschieben(von: &Path, nach: &Path) -> io::Result<()> {
    match std::fs::rename(von, nach) {
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {
            if let Err(e) = kopieren(von, nach) {
                let _ = entfernen(nach);
                return Err(e);
            }
            entfernen(von)
        }
        r => r,
    }
}

/// Kopiert Ordner und gewöhnliche Dateien (eine ausgepackte Sicherung enthält nichts anderes).
fn kopieren(von: &Path, nach: &Path) -> io::Result<()> {
    match art(von)? {
        Some(Art::Ordner) => {
            ordner_anlegen(nach)?;
            for (n, _) in eintraege(von)? {
                kopieren(&von.join(&n), &nach.join(&n))?;
            }
            Ok(())
        }
        Some(Art::Datei) => {
            let mut q = File::open(von)?;
            let mut z = neu_anlegen(nach)?;
            io::copy(&mut q, &mut z)?;
            Ok(())
        }
        _ => Err(io::Error::other(format!("{} ist weder Ordner noch Datei", von.display()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ablage_anlegen(wurzel: &Path, dateien: &[(&str, &str)]) {
        for (pfad, inhalt) in dateien {
            let p = wurzel.join(pfad);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, inhalt).unwrap();
        }
    }

    fn lesen(p: &Path) -> Option<String> {
        std::fs::read_to_string(p).ok()
    }

    /// Eine Website mit Datenbank und fester Kennung in `<wurzel>/website`.
    async fn website(wurzel: &Path) -> (Konfig, Pool, Uuid) {
        let konfig = Konfig::fuer_test(wurzel);
        std::fs::create_dir_all(&konfig.daten).unwrap();
        let db = crate::db::oeffnen(&konfig.datenbank()).await.unwrap();
        crate::db::migrieren(&db).await.unwrap();
        let id = Uuid::new_v4();
        crate::db::einstellung_setzen(&db, crate::werkstatt::EINSTELLUNG_WEBSITE, &serde_json::json!({ "id": id })).await.unwrap();
        (konfig, db, id)
    }

    /// Das entschlüsselte tar einer Sicherung, roh.
    fn tar_roh(datei: &Path, schluessel: &str) -> Vec<u8> {
        let mut roh = Vec::new();
        entschluesseln(File::open(datei).unwrap(), schluessel).unwrap().read_to_end(&mut roh).unwrap();
        roh
    }

    fn enthaelt(heuhaufen: &[u8], nadel: &[u8]) -> bool { heuhaufen.windows(nadel.len()).any(|w| w == nadel) }

    /// Format 4 hin und zurück: Die Datenbank kommt als lesbarer Schnappschuss zurück, die Dateien
    /// ohne Datenbank, Sicherungen und Zwischenspeicher, die Schlüssel der Website nur in den
    /// Arbeitsspeicher. Der Wiederherstellungsschlüssel steht in keiner Datei des Archivs; ein
    /// Schlüssel, den die Datenbank nennt, der aber fehlt, steht in der Meldung.
    #[tokio::test]
    async fn sicherung_hin_und_zurueck() {
        let d = tempfile::tempdir().unwrap();
        let (konfig, db, id) = website(d.path()).await;
        let daten = konfig.daten.clone();
        crate::db::einstellung_setzen(&db, "probe", &serde_json::json!({ "a": 1 })).await.unwrap();
        crate::db::einstellung_setzen(&db, crate::statik::EINSTELLUNG_SCHLUESSEL, &serde_json::json!({ "oeffentlich": "x" })).await.unwrap();
        let inhalt = Uuid::new_v4();
        crate::db::einstellung_setzen(&db, crate::statik::verschluesselung::EINSTELLUNG_LISTE, &serde_json::json!([inhalt.to_string()])).await.unwrap();
        // Der Briefkasten kennt einen Schlüssel, der im Schlüsselbund fehlt.
        sqlx::query("INSERT INTO briefkasten_schluessel (oeffentlich) VALUES (zeroblob(32))").execute(&db).await.unwrap();
        let bund = &konfig.schluesselbund;
        bund.setzen(id, crate::statik::STANDSCHLUESSEL, Zeroizing::new(b"stand-geheim".to_vec())).await.unwrap();
        bund.setzen(id, &crate::statik::verschluesselung::name(inhalt), Zeroizing::new(vec![0u8, 1, 2, 255])).await.unwrap();
        bund.setzen(id, crate::schaufenster::webspace::SFTP_PASSWORT, Zeroizing::new(b"sftp-geheim".to_vec())).await.unwrap();
        ablage_anlegen(&daten, &[("dateien/ab/cd", "inhalt"), (".vorschauen/x", "nicht"), ("ausgabe/aktuell", "nicht")]);
        let (geheim, empf) = schluessel_erzeugen();
        signatur_ablegen(bund, &geheim).await.unwrap();
        let q = Quelle::von(&konfig, &db).await.unwrap();

        let (e, fertig) = anlegen(&q, &empf, "manuell").await.unwrap();
        assert_eq!((e.status.as_str(), e.groesse), ("fertig", fertig.groesse));
        assert_eq!(e.website.as_deref(), Some(id.to_string().as_str()));
        assert!(e.meldung.as_deref().is_some_and(|m| m.contains("briefkasten-1")), "{:?}", e.meldung);
        assert_eq!(liste(&q.orte), vec![e.clone()]);
        assert!(eintraege(&daten).unwrap().iter().all(|(n, _)| !n.to_string_lossy().starts_with(SCHNAPPSCHUSS)), "kein Schnappschuss bleibt liegen");

        let datei_pfad = datei(&q.orte, &e.id).unwrap();
        let roh = tar_roh(&datei_pfad, &geheim);
        for nadel in [geheim.as_bytes(), geheim.to_lowercase().as_bytes(), b"AGE-SECRET-KEY"] {
            assert!(!enthaelt(&roh, nadel), "der Wiederherstellungsschlüssel steht in keiner Datei des Archivs");
        }
        assert!(!enthaelt(&roh, b"stand-geheim"), "Schlüssel nur als Base64");

        let ziel = d.path().join("entpackt");
        let x = entschluesseln_und_entpacken(&datei_pfad, &geheim, &ziel).unwrap();
        let m = &x.manifest;
        assert_eq!((m.format, m.id.as_str(), m.schluessel.clone()), (FORMAT, e.id.as_str(), Some(fingerabdruck(&empf))));
        assert_eq!((m.kennung.as_deref(), m.website.clone()), (Some("website"), Some(id.to_string())));
        assert_eq!(m.schluessel_fehlen, vec!["briefkasten-1".to_string()], "im Manifest, was beim Sichern fehlte");
        assert_eq!(m.erstellt, e.erstellt);
        assert_eq!(m.protokoll_anker.as_ref().and_then(|a| a["nummer"].as_i64()), None, "ein leeres Protokoll hat keinen Anker");
        let mut namen: Vec<(String, Vec<u8>)> = x.schluessel.iter().map(|k| (k.name.clone(), k.wert.to_vec())).collect();
        namen.sort();
        let mut erwartet = vec![
            (crate::statik::verschluesselung::name(inhalt), vec![0u8, 1, 2, 255]),
            (crate::schaufenster::webspace::SFTP_PASSWORT.to_string(), b"sftp-geheim".to_vec()),
            (crate::statik::STANDSCHLUESSEL.to_string(), b"stand-geheim".to_vec()),
        ];
        erwartet.sort();
        assert_eq!(namen, erwartet, "die Schlüssel kommen zurück");
        assert!(!format!("{:?}", x.schluessel).contains("geheim"), "Debug zeigt keine Werte");
        assert!(!ziel.join(SCHLUESSEL_IM_ARCHIV).exists() && !ziel.join("daten").join(SCHLUESSEL_IM_ARCHIV).exists(), "die Schlüssel kommen nicht auf die Platte");
        assert_eq!(lesen(&ziel.join("daten/dateien/ab/cd")).as_deref(), Some("inhalt"));
        for weg in [".vorschauen", "sicherungen", "ausgabe", crate::konfig::DATENBANK] {
            assert!(!ziel.join("daten").join(weg).exists(), "{weg}");
        }
        let zurueck = crate::db::oeffnen(&ziel.join(DATENBANK_IM_ARCHIV)).await.unwrap();
        assert_eq!(crate::db::einstellung(&zurueck, "probe").await.unwrap(), Some(serde_json::json!({ "a": 1 })));
        zurueck.close().await;
        let f = entschluesseln_und_entpacken(&datei_pfad, &schluessel_erzeugen().0, &d.path().join("x")).unwrap_err();
        assert!(f.text.contains("passt nicht"), "{}", f.text);

        // Nach einem Abbruch: Der Eintrag wird fehlgeschlagen, die Reste verschwinden.
        let mut haengt = e.clone();
        haengt.id = neue_id();
        haengt.status = "laeuft".into();
        eintrag_schreiben(q.orte.eigen(), &haengt).unwrap();
        let (schnappschuss, teil) = (format!("{SCHNAPPSCHUSS}{}.sqlite", haengt.id), format!("sicherungen/.{}.x.teil", haengt.id));
        ablage_anlegen(&daten, &[(schnappschuss.as_str(), "rest"), (teil.as_str(), "rest")]);
        verwaiste_bereinigen(&q.orte, &daten);
        assert_eq!(eintrag_lesen(&q.orte, &haengt.id).unwrap().status, "fehlgeschlagen");
        assert!(eintraege(&daten).unwrap().iter().all(|(n, _)| !n.to_string_lossy().starts_with(SCHNAPPSCHUSS)));
        assert!(eintraege(q.orte.eigen()).unwrap().iter().all(|(n, _)| !n.to_string_lossy().ends_with(".teil")));
        db.close().await;
    }

    /// Ein Ordner für alle Websites: Neue Sicherungen kommen nach `<ordner>/<kennung>/`, ältere
    /// bleiben im eigenen Ordner und stehen weiter in der Liste; Sicherungen einer anderen Website
    /// im selben Ordner zählen nicht. Fehlt der Ordner, scheitern manuelle und geplante Sicherungen
    /// mit einem klaren Satz, eine vor einem riskanten Schritt weicht in den eigenen Ordner aus.
    #[tokio::test]
    async fn ordner_fuer_alle_websites() {
        let d = tempfile::tempdir().unwrap();
        let (konfig, db, _) = website(d.path()).await;
        let (geheim, empf) = schluessel_erzeugen();
        signatur_ablegen(&konfig.schluesselbund, &geheim).await.unwrap();
        let (alt, _) = anlegen(&Quelle::von(&konfig, &db).await.unwrap(), &empf, "manuell").await.unwrap();

        let gewaehlt = d.path().join("sicherungen-alle");
        std::fs::create_dir(&gewaehlt).unwrap();
        konfig.sicherungsordner.setzen(Some(gewaehlt.clone()));
        let q = Quelle::von(&konfig, &db).await.unwrap();
        let (neu, _) = anlegen(&q, &empf, "geplant").await.unwrap();
        assert!(gewaehlt.join("website").join(format!("{}.age", neu.id)).is_file());
        assert!(konfig.daten.join("sicherungen").join(format!("{}.age", alt.id)).is_file(), "die ältere bleibt, wo sie ist");
        assert_eq!(liste(&q.orte).iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), [neu.id.as_str(), alt.id.as_str()]);
        assert_eq!(anzahl_im_eigenen(&q.orte), 1);
        assert!(datei(&q.orte, &alt.id).is_some() && datei(&q.orte, &neu.id).is_some());

        // Eine fremde Website mit derselben Kennung (andere Werkstatt am selben Ordner).
        let mut fremd = neu.clone();
        fremd.id = neue_id();
        fremd.website = Some(Uuid::new_v4().to_string());
        eintrag_schreiben(&gewaehlt.join("website"), &fremd).unwrap();
        assert!(eintrag_lesen(&q.orte, &fremd.id).is_none());
        assert_eq!(liste(&q.orte).len(), 2);
        assert!(loeschen(&q.orte, &fremd.id).is_err());

        // Der Ordner fehlt (Datenträger abgezogen).
        std::fs::rename(&gewaehlt, d.path().join("abgezogen")).unwrap();
        assert!(!q.orte.erreichbar());
        for art in ["manuell", "geplant"] {
            let f = anlegen(&q, &empf, art).await.unwrap_err();
            assert_eq!(f.code, "sicherungsordner", "{}", f.text);
            assert!(f.text.contains("nicht erreichbar"), "{}", f.text);
        }
        assert!(!gewaehlt.exists(), "der fehlende Ordner wird nicht angelegt");
        let (vor, _) = anlegen(&q, &empf, "vor_schritt").await.unwrap();
        assert!(konfig.daten.join("sicherungen").join(format!("{}.age", vor.id)).is_file());
        assert_eq!(aufraeumen(&q.orte, 1), 0, "ohne den Ordner räumt nichts auf");
        db.close().await;
    }

    type Roh<'a> = (&'a [u8], tar::EntryType, &'a [u8]);

    /// Ein Archiv im Format 4 wie von `verschluesselt_schreiben`, aus Einträgen von Hand: danach
    /// das Manifest mit ihrem Verzeichnis (nach `aendern`) und seine Signatur mit `s`.
    fn signiert(eintraege: &[Roh], s: &ed25519_dalek::SigningKey, aendern: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
        let mut v = Verzeichnis::default();
        for (name, art, inhalt) in eintraege {
            let p = std::str::from_utf8(name).unwrap();
            if *art == tar::EntryType::Directory {
                v.ordner(p);
            } else {
                v.datei(p, inhalt.len() as u64, &Sha256::digest(inhalt));
            }
        }
        let mut m = serde_json::json!({ "format": FORMAT, "id": "x", "art": "manuell", "fassung": "1.0.0", "schema": 1, "erstellt": "2026-12-07T00:00:00Z", "inhalt": v.inhalt(), "pruefschluessel": "" });
        aendern(&mut m);
        let roh = serde_json::to_vec(&m).unwrap();
        let sig = ed25519_dalek::Signer::sign(s, &roh).to_bytes();
        let mut alle = eintraege.to_vec();
        alle.push((b"manifest.json", tar::EntryType::Regular, &roh));
        alle.push((b"manifest.json.sig", tar::EntryType::Regular, &sig));
        archiv(&alle)
    }

    /// Format 4 mit Signatur ist lesbar. Frühere Formate (ohne Signatur) werden gleich am Manifest
    /// abgelehnt, bevor etwas ausgepackt ist; ebenso ein neueres Format, ein neueres Schema, eine
    /// Sicherung ohne Schlüssel und unbekannte Schlüssel.
    #[test]
    fn formate_und_schema() {
        use tar::EntryType::Regular;
        let d = tempfile::tempdir().unwrap();
        let s = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
        let auspacken = |roh: Vec<u8>, n: &str| {
            let ablage = d.path().join(n).join("daten");
            std::fs::create_dir_all(&ablage).unwrap();
            entpacken_in(roh.as_slice(), &Ziel { datenbank: &d.path().join(n).join(DATENBANK_IM_ARCHIV), ablage: &ablage, grenzen: Grenzen::fuer(0) }, &s.verifying_key())
        };
        let gut: &[u8] = br#"{"format":1,"eintraege":[{"name":"standschluessel","wert":"AAEC"}]}"#;
        let mit = |schluessel: &'static [u8]| -> Vec<Roh<'static>> { vec![(b"schluessel.json", Regular, schluessel), (b"datenbank.sqlite", Regular, b"x"), (b"daten/a", Regular, b"a")] };
        let vier = auspacken(signiert(&mit(gut), &s, |_| {}), "vier").unwrap();
        assert_eq!((vier.manifest.format, vier.schluessel[0].wert.as_slice()), (4, &[0u8, 1, 2][..]));
        for f in [2u32, 3] {
            let alt = format!(r#"{{"format":{f},"id":"x","art":"manuell","fassung":"1.0.0","schema":1,"erstellt":"2026-12-04T00:00:00Z","inhalt":[]}}"#);
            let e = auspacken(archiv(&[(b"manifest.json", Regular, alt.as_bytes()), (b"datenbank.sqlite", Regular, b"x")]), &format!("alt{f}")).unwrap_err();
            assert!(e.text.contains(&format!("Format {f}")), "{}", e.text);
            assert!(!d.path().join(format!("alt{f}")).join(DATENBANK_IM_ARCHIV).exists(), "abgelehnt, bevor etwas ausgepackt ist");
        }
        let e = auspacken(signiert(&mit(gut), &s, |m| m["format"] = serde_json::json!(5)), "fuenf").unwrap_err();
        assert!(e.text.contains("neueren Fassung"), "{}", e.text);
        let neuer = super::super::schema_eingebaut() + 1;
        let e = auspacken(signiert(&mit(gut), &s, |m| m["schema"] = serde_json::json!(neuer)), "neuer").unwrap_err();
        assert!(e.text.contains("neueren Fassung"), "{}", e.text);
        let e = auspacken(signiert(&[(b"datenbank.sqlite", Regular, b"x")], &s, |_| {}), "ohne").unwrap_err();
        assert!(e.text.contains("Schlüssel"), "{}", e.text);
        let boese: &[u8] = br#"{"format":1,"eintraege":[{"name":"updates-passwort","wert":"AAEC"}]}"#;
        let e = auspacken(signiert(&mit(boese), &s, |_| {}), "boese").unwrap_err();
        assert!(e.text.contains("unbekannten Schlüssel"), "{}", e.text);
        for name in ["standschluessel", "protokoll-anker", "ssh-schluessel", "sftp-passwort", "briefkasten-12", "inhalt-0123456789abcdef0123456789abcdef"] {
            assert!(schluessel_name_gueltig(name), "{name}");
        }
        for name in ["", "updates-passwort", "sicherung-signatur", "briefkasten-", "briefkasten-x", "inhalt-0123", "../standschluessel", "AGE-SECRET-KEY-1"] {
            assert!(!schluessel_name_gueltig(name), "{name}");
        }
    }

    /// Verschlüsselt ein tar (gz, age) für `empf`, wie es jeder könnte, der den Empfänger kennt.
    fn verpacken(tar: &[u8], empf: &str, ziel: &Path) {
        let r = age::x25519::Recipient::from_str(empf).unwrap();
        let mut w = age::Encryptor::with_recipients(std::iter::once(&r as &dyn age::Recipient)).unwrap().wrap_output(File::create(ziel).unwrap()).unwrap();
        let mut gz = flate2::write::GzEncoder::new(&mut w, flate2::Compression::fast());
        gz.write_all(tar).unwrap();
        gz.finish().unwrap();
        w.finish().unwrap();
    }

    /// Nur eine Sicherung mit gültiger Signatur und passendem Verzeichnis kommt zurück (G5). Ohne
    /// Schlüssel zum Signieren entsteht keine. Eine leere Werkstatt, die nur den
    /// Wiederherstellungsschlüssel kennt, prüft und packt aus; neu verpackt (wie jeder, der den
    /// Empfänger kennt) ist sie unverändert gültig. Abgelehnt: eine veränderte oder zusätzliche
    /// Datei, ein verändertes Manifest, eine fehlende Signatur, eine mit einem anderen Schlüssel und
    /// etwas nach der Signatur.
    #[tokio::test]
    async fn nur_signiert_und_unveraendert() {
        use tar::EntryType::Regular;
        let d = tempfile::tempdir().unwrap();
        let (konfig, db, _) = website(d.path()).await;
        ablage_anlegen(&konfig.daten, &[("dateien/ab/cd", "inhalt"), ("dateien/ef", "zwei")]);
        let (geheim, empf) = schluessel_erzeugen();
        let q = Quelle::von(&konfig, &db).await.unwrap();
        let f = anlegen(&q, &empf, "manuell").await.unwrap_err();
        assert_eq!(f.code, "signatur_fehlt", "{}", f.text);
        assert!(liste(&q.orte).is_empty(), "ohne Signatur kein Eintrag");
        assert!(!signatur_vorhanden(&konfig.schluesselbund, &empf).await.unwrap());
        signatur_ablegen(&konfig.schluesselbund, &geheim).await.unwrap();
        assert!(signatur_vorhanden(&konfig.schluesselbund, &empf).await.unwrap());
        let (e, _) = anlegen(&q, &empf, "manuell").await.unwrap();
        let datei_pfad = datei(&q.orte, &e.id).unwrap();
        let pruef = signatur_aus(&identitaet_lesen(&geheim).unwrap()).verifying_key();
        let x = entschluesseln_und_entpacken(&datei_pfad, &geheim, &d.path().join("gut")).unwrap();
        assert_eq!(x.manifest.pruefschluessel, hex::encode(pruef.as_bytes()));
        assert_eq!((x.manifest.inhalt.eintraege, x.manifest.inhalt.bytes > 0), (6, true), "Schlüssel, Datenbank, zwei Ordner, zwei Dateien: {:?}", x.manifest.inhalt);

        let roh = tar_roh(&datei_pfad, &geheim);
        let mut archiv_roh = tar::Archive::new(roh.as_slice());
        let eintraege: Vec<(Vec<u8>, tar::EntryType, Vec<u8>)> = archiv_roh
            .entries()
            .unwrap()
            .map(|e| {
                let mut e = e.unwrap();
                let name = e.path_bytes().into_owned();
                let art = e.header().entry_type();
                let mut inhalt = Vec::new();
                e.read_to_end(&mut inhalt).unwrap();
                (name, art, inhalt)
            })
            .collect();
        let namen: Vec<String> = eintraege.iter().map(|(n, _, _)| String::from_utf8_lossy(n).trim_end_matches('/').to_string()).collect();
        assert_eq!(namen, ["schluessel.json", "datenbank.sqlite", "daten/dateien", "daten/dateien/ab", "daten/dateien/ab/cd", "daten/dateien/ef", "manifest.json", "manifest.json.sig"]);
        let pruefen = |name: &str, neu: &[(Vec<u8>, tar::EntryType, Vec<u8>)]| {
            let tar = archiv(&neu.iter().map(|(a, b, c)| (a.as_slice(), *b, c.as_slice())).collect::<Vec<_>>());
            let p = d.path().join(format!("{name}.age"));
            verpacken(&tar, &empf, &p);
            entschluesseln_und_entpacken(&p, &geheim, &d.path().join(name))
        };
        pruefen("neu-verpackt", &eintraege).unwrap();
        let mut v = eintraege.clone();
        v[5].2 = b"ZWEI".to_vec();
        assert!(pruefen("datei-anders", &v).unwrap_err().text.contains("signierten Inhaltsverzeichnis"));
        let mut v = eintraege.clone();
        v.insert(6, (b"daten/dateien/neu".to_vec(), Regular, b"x".to_vec()));
        assert!(pruefen("datei-mehr", &v).unwrap_err().text.contains("signierten Inhaltsverzeichnis"));
        let mut v = eintraege.clone();
        v[6].2 = String::from_utf8(v[6].2.clone()).unwrap().replace(&e.erstellt, "2020-01-01T00:00:00.000Z").into_bytes();
        assert!(pruefen("manifest-anders", &v).unwrap_err().text.contains("Signatur der Sicherung passt nicht"));
        let mut v = eintraege.clone();
        v.pop();
        assert!(pruefen("ohne-signatur", &v).unwrap_err().text.contains("Signatur der Sicherung passt nicht"));
        let mut v = eintraege.clone();
        v[7].2 = ed25519_dalek::Signer::sign(&ed25519_dalek::SigningKey::from_bytes(&[9u8; 32]), &v[6].2).to_bytes().to_vec();
        assert!(pruefen("fremd-signiert", &v).unwrap_err().text.contains("Signatur der Sicherung passt nicht"));
        let mut v = eintraege.clone();
        v.push((b"daten/spaeter".to_vec(), Regular, b"x".to_vec()));
        assert!(pruefen("danach", &v).unwrap_err().text.contains("nach ihrer Signatur"));
        // Ein falscher Wiederherstellungsschlüssel öffnet sie gar nicht erst.
        assert!(entschluesseln_und_entpacken(&datei_pfad, &schluessel_erzeugen().0, &d.path().join("falsch")).unwrap_err().text.contains("passt nicht"));
        assert!(pruef.verify_strict(b"x", &ed25519_dalek::Signature::from_bytes(&[0u8; 64])).is_err());
        db.close().await;
    }

    /// Eine Packbombe: Mehr Bytes oder Einträge als die Grenzen erlauben, und das Auspacken endet,
    /// bevor die zu große Datei auf der Platte liegt.
    #[test]
    fn packbombe_wird_nicht_ausgepackt() {
        use tar::EntryType::Regular;
        let d = tempfile::tempdir().unwrap();
        let ablage = d.path().join("daten");
        std::fs::create_dir(&ablage).unwrap();
        let datenbank = d.path().join(DATENBANK_IM_ARCHIV);
        let s = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
        let ziel = Ziel { datenbank: &datenbank, ablage: &ablage, grenzen: Grenzen { bytes: 1000, eintraege: 10 } };
        let gross = vec![0u8; 2000];
        let f = entpacken_in(archiv(&[(b"daten/gross", Regular, &gross)]).as_slice(), &ziel, &s.verifying_key()).unwrap_err();
        assert!(f.text.contains("weit größer"), "{}", f.text);
        assert!(!ablage.join("gross").exists(), "nichts davon auf der Platte");
        let namen: Vec<Vec<u8>> = (0..11).map(|i| format!("daten/{i}").into_bytes()).collect();
        let viele: Vec<Roh> = namen.iter().map(|n| (n.as_slice(), Regular, b"x".as_slice())).collect();
        let f = entpacken_in(archiv(&viele).as_slice(), &ziel, &s.verifying_key()).unwrap_err();
        assert!(f.text.contains("weit größer"), "{}", f.text);
        assert_eq!(Grenzen::fuer(0), Grenzen { bytes: 1 << 30, eintraege: 100_000 });
        assert_eq!(Grenzen::fuer(1 << 30), Grenzen { bytes: 64 << 30, eintraege: (1 << 30) / 512 });
    }

    /// HKDF-SHA256 wie RFC 5869, Testfälle 1 und 3 (die ersten 32 Bytes).
    #[test]
    fn hkdf_wie_rfc_5869() {
        let salz: Vec<u8> = (0x00..=0x0c).collect();
        let info: Vec<u8> = (0xf0..=0xf9).collect();
        assert_eq!(hex::encode(*hkdf_32(&salz, &[0x0b; 22], &info)), "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf");
        assert_eq!(hex::encode(*hkdf_32(&[], &[0x0b; 22], &[])), "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d");
    }

    /// Der Schlüssel zum Signieren folgt allein aus dem Wiederherstellungsschlüssel (gleich, wie er
    /// eingegeben ist), je Schlüssel ein anderer und ein eigenes Konto im Schlüsselbund.
    #[test]
    fn signatur_folgt_aus_dem_wiederherstellungsschluessel() {
        let (geheim, empf) = schluessel_erzeugen();
        let a = signatur_aus(&identitaet_lesen(&geheim).unwrap());
        let b = signatur_aus(&identitaet_lesen(&format!(" {}\n", geheim.to_lowercase())).unwrap());
        assert_eq!(a.to_bytes(), b.to_bytes());
        let (anderer, empf2) = schluessel_erzeugen();
        assert_ne!(a.to_bytes(), signatur_aus(&identitaet_lesen(&anderer).unwrap()).to_bytes());
        assert_ne!(signatur_konto(&empf), signatur_konto(&empf2));
        assert_eq!(signatur_konto(&empf), signatur_konto(&format!(" {empf}\n")));
    }

    /// Welche Schlüssel nach dem Wiederherstellen fort sind (G5, G9): alles, was die Werkstatt als
    /// ihr erkennt und die Sicherung nicht enthält; was beim Sichern fehlte, bleibt, außer dem
    /// Zugang zum Webspace.
    #[test]
    fn nur_die_schluessel_der_sicherung() {
        let m = SicherungsManifest {
            format: FORMAT,
            id: "x".into(),
            art: "manuell".into(),
            fassung: "1.0.0".into(),
            schema: 1,
            erstellt: "2026-12-07T00:00:00Z".into(),
            inhalt: Inhalt::default(),
            schluessel: None,
            pruefschluessel: String::new(),
            schluessel_fehlen: vec!["briefkasten-3".into(), "sftp-passwort".into()],
            protokoll_anker: None,
            kennung: None,
            website: None,
        };
        let k = |n: &str| Schluessel { name: n.into(), wert: Zeroizing::new(vec![1]) };
        let e = Entpackt { manifest: m, schluessel: vec![k("standschluessel"), k("briefkasten-1")], namen: BTreeSet::new(), empfaenger: None, signatur: None };
        let kandidaten: BTreeSet<String> = ["standschluessel", "protokoll-anker", "ssh-schluessel", "sftp-passwort", "briefkasten-1", "briefkasten-3", "inhalt-0123456789abcdef0123456789abcdef", "fremd"].iter().map(|n| n.to_string()).collect();
        assert_eq!(ueberzaehlig(&kandidaten, &e), ["inhalt-0123456789abcdef0123456789abcdef", "protokoll-anker", "sftp-passwort", "ssh-schluessel"]);
    }

    #[test]
    fn ablage_wird_ersetzt_und_sicherungen_bleiben() {
        let d = tempfile::tempdir().unwrap();
        let (daten, entpackt) = (d.path().join("daten"), d.path().join("entpackt"));
        ablage_anlegen(&daten, &[("dateien/alt", "alt"), ("ausgabe/index.html", "alt"), ("sicherungen/s.age", "bleibt")]);
        ablage_anlegen(&entpackt, &[("daten/dateien/neu", "neu"), ("daten/oeffentlich/x", "neu"), ("daten/sicherungen/fremd.age", "nicht übernehmen")]);
        ablage_wiederherstellen(&entpackt, &daten).unwrap();
        assert_eq!(lesen(&daten.join("dateien/neu")).as_deref(), Some("neu"));
        assert!(!daten.join("dateien/alt").exists());
        assert_eq!(lesen(&daten.join("oeffentlich/x")).as_deref(), Some("neu"));
        assert_eq!(lesen(&daten.join("ausgabe/index.html")).as_deref(), Some("alt"), "nicht in der Sicherung: bleibt");
        assert_eq!(lesen(&daten.join("sicherungen/s.age")).as_deref(), Some("bleibt"));
        assert!(!daten.join("sicherungen/fremd.age").exists());
        let reste: Vec<_> = std::fs::read_dir(&daten).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with('.')).collect();
        assert!(reste.is_empty(), "nichts Beiseitegelegtes bleibt liegen");
    }

    /// Scheitert das Einsetzen mittendrin, ist der alte Stand vollständig wieder da.
    #[test]
    fn ablage_bleibt_bei_einem_fehler_unveraendert() {
        let d = tempfile::tempdir().unwrap();
        let (daten, entpackt) = (d.path().join("daten"), d.path().join("entpackt"));
        ablage_anlegen(&daten, &[("dateien/alt", "alt"), ("oeffentlich/alt", "alt")]);
        ablage_anlegen(&entpackt, &[("daten/dateien/neu", "neu")]);
        // Der zweite Eintrag fehlt (wie ein Abbruch beim Einsetzen).
        let fehler = ablage_einsetzen_namen(&entpackt.join("daten"), &[OsString::from("dateien"), OsString::from("oeffentlich")], &daten).unwrap_err();
        assert!(fehler.text.contains("bisherigen Dateien sind unverändert"), "{}", fehler.text);
        assert_eq!(lesen(&daten.join("dateien/alt")).as_deref(), Some("alt"));
        assert!(!daten.join("dateien/neu").exists());
        assert_eq!(lesen(&daten.join("oeffentlich/alt")).as_deref(), Some("alt"));
        let reste: Vec<_> = std::fs::read_dir(&daten).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(reste.len(), 2, "{reste:?}");
    }

    /// Über Datenträgergrenzen wird kopiert statt umbenannt. Läuft nur, wo /dev/shm ein anderes
    /// Dateisystem ist.
    #[cfg(target_os = "linux")]
    #[test]
    fn ablage_ueber_dateisystemgrenzen() {
        use std::os::unix::fs::MetadataExt;
        let d = tempfile::tempdir().unwrap();
        let Ok(shm) = tempfile::tempdir_in("/dev/shm") else { return };
        if std::fs::metadata(d.path()).unwrap().dev() == std::fs::metadata(shm.path()).unwrap().dev() {
            return;
        }
        let daten = d.path().join("daten");
        ablage_anlegen(&daten, &[("dateien/alt", "alt")]);
        ablage_anlegen(shm.path(), &[("daten/dateien/a/b", "neu"), ("daten/briefe/1", "neu"), ("daten/ausgabe/index.html", "neu")]);
        ablage_wiederherstellen(shm.path(), &daten).unwrap();
        assert_eq!(lesen(&daten.join("dateien/a/b")).as_deref(), Some("neu"));
        assert_eq!(lesen(&daten.join("briefe/1")).as_deref(), Some("neu"));
        // Die statische Ausgabe entsteht aus der Datenbank neu und gehört nicht zur Ablage.
        assert!(!daten.join(crate::statik::AUSGABE).exists());
        assert!(!daten.join("dateien/alt").exists());
        assert!(!shm.path().join("daten/dateien").exists(), "Quelle nach dem Kopieren entfernt");
    }

    fn zeit(t: &str) -> Zeitpunkt { Zeitpunkt::rfc3339_lesen(t).unwrap() }

    /// Fällig nach Ablauf des Rhythmus seit der letzten gelungenen geplanten Sicherung, ohne
    /// Zeitfenster; nach einem Fehlschlag frühestens eine Stunde später. Je Fall: Rhythmus, letzte,
    /// letzter Fehlschlag, jetzt, fällig, nächster Termin.
    #[test]
    fn faelligkeit() {
        type Fall = (&'static str, Option<&'static str>, Option<&'static str>, &'static str, bool, Option<&'static str>);
        let faelle: [Fall; 8] = [
            ("taeglich", None, None, "2026-12-07T14:00:00Z", true, Some("2026-12-07T14:00:00Z")),
            ("taeglich", Some("2026-12-06T14:00:01Z"), None, "2026-12-07T14:00:00Z", false, Some("2026-12-07T14:00:01Z")),
            ("taeglich", Some("2026-12-06T14:00:00Z"), None, "2026-12-07T14:00:00Z", true, Some("2026-12-07T14:00:00Z")),
            // Mitten am Tag, ohne Nachtfenster; lange aus: sofort.
            ("taeglich", Some("2026-11-01T09:00:00Z"), None, "2026-12-07T14:00:00Z", true, Some("2026-12-07T14:00:00Z")),
            // Ein früher gespeicherter Rhythmus gilt als täglich.
            ("woechentlich", Some("2026-12-01T14:00:00Z"), None, "2026-12-07T14:00:00Z", true, Some("2026-12-07T14:00:00Z")),
            // Nach einem Fehlschlag eine Stunde warten.
            ("taeglich", Some("2026-12-05T14:00:00Z"), Some("2026-12-07T13:30:00Z"), "2026-12-07T14:00:00Z", false, Some("2026-12-07T14:30:00Z")),
            ("taeglich", Some("2026-12-05T14:00:00Z"), Some("2026-12-07T13:00:00Z"), "2026-12-07T14:00:00Z", true, Some("2026-12-07T14:00:00Z")),
            ("aus", None, None, "2026-12-07T14:00:00Z", false, None),
        ];
        for (rhythmus, letzte, fehlschlag, jetzt, ist_faellig, termin) in faelle {
            let (l, f, j) = (letzte.map(zeit), fehlschlag.map(zeit), zeit(jetzt));
            assert_eq!(faellig(rhythmus, l, f, j), ist_faellig, "{rhythmus} {letzte:?} {fehlschlag:?} {jetzt}");
            assert_eq!(naechster_termin(rhythmus, l, f, j).map(|t| t.rfc3339_sekunden()).as_deref(), termin, "{rhythmus} {letzte:?} {jetzt}");
        }
        // Über die Umstellung der Sommerzeit zählen Stunden, nicht Uhrzeiten.
        assert!(faellig("taeglich", Some(zeit("2026-03-28T22:00:00Z")), None, zeit("2026-03-29T22:00:00Z")));
        assert!(!faellig("taeglich", Some(zeit("2026-03-28T22:00:00Z")), None, zeit("2026-03-29T21:59:59Z")));
        let liste = [eintrag("a", "geplant", "fertig", "2026-12-05T01:00:00Z"), eintrag("b", "geplant", "fehlgeschlagen", "2026-12-06T01:00:00Z"), eintrag("c", "manuell", "fertig", "2026-12-07T01:00:00Z"), eintrag("d", "geplant", "laeuft", "2026-12-07T02:00:00Z")];
        assert_eq!(geplante(&liste), (Some(zeit("2026-12-05T01:00:00Z")), Some(zeit("2026-12-06T01:00:00Z"))), "nur geplante zählen");
    }

    fn eintrag(id: &str, art: &str, status: &str, erstellt: &str) -> Eintrag {
        Eintrag { id: id.into(), art: art.into(), status: status.into(), erstellt: erstellt.into(), ende: None, groesse: 1, fassung: "1.0.0".into(), schema: 1, meldung: None, schluessel: None, website: None }
    }

    /// Die Aufbewahrung als Tabelle: Je Fall die Sicherungen (Kennung, Art, Status, erstellt),
    /// `aufbewahren`, jetzt (Europe/Berlin) und welche gehen.
    #[test]
    fn aufbewahrung() {
        let g = |id: &'static str, t: &'static str| (id, "geplant", "fertig", t);
        type Zeile = (&'static str, &'static str, &'static str, &'static str);
        type Fall = (&'static str, Vec<Zeile>, usize, &'static str, Vec<&'static str>);
        let faelle: Vec<Fall> = vec![
            ("die neuesten N", vec![g("a", "2026-12-07T01:00:00Z"), g("b", "2026-12-06T01:00:00Z"), g("c", "2026-12-05T01:00:00Z")], 2, "2026-12-07T12:00:00Z", vec!["c"]),
            ("N reicht", vec![g("a", "2026-12-07T01:00:00Z"), g("b", "2026-12-06T01:00:00Z"), g("c", "2026-12-05T01:00:00Z")], 3, "2026-12-07T12:00:00Z", vec![]),
            ("dazu je Monat die neueste", vec![g("a", "2026-12-07T01:00:00Z"), g("b", "2026-12-06T01:00:00Z"), g("c", "2026-11-20T01:00:00Z"), g("d", "2026-11-10T01:00:00Z"), g("e", "2026-10-31T23:30:00Z")], 1, "2026-12-07T12:00:00Z", vec!["b", "d", "e"]),
            // 23:30 UTC am 31. Oktober ist in Berlin (MEZ) schon der 1. November: Ortszeit entscheidet.
            ("Monat in Ortszeit", vec![g("a", "2026-12-07T01:00:00Z"), g("e", "2026-10-31T23:30:00Z"), g("f", "2026-10-30T10:00:00Z")], 1, "2026-12-07T12:00:00Z", vec![]),
            ("zwölf Monate, der laufende eingeschlossen", vec![g("a", "2026-12-07T01:00:00Z"), g("j", "2026-01-15T10:00:00Z"), g("k", "2025-12-15T10:00:00Z")], 1, "2026-12-07T12:00:00Z", vec!["k"]),
            ("manuell zählt mit geplant", vec![("a", "manuell", "fertig", "2026-12-07T01:00:00Z"), g("b", "2026-12-06T01:00:00Z"), g("c", "2026-12-05T01:00:00Z")], 2, "2026-12-07T12:00:00Z", vec!["c"]),
            ("vor_schritt: die letzten drei", vec![("v1", "vor_schritt", "fertig", "2026-12-07T04:00:00Z"), ("v2", "vor_schritt", "fertig", "2026-12-07T03:00:00Z"), ("v3", "vor_schritt", "fertig", "2026-12-07T02:00:00Z"), ("v4", "vor_schritt", "fertig", "2026-12-07T01:00:00Z"), g("a", "2026-11-01T01:00:00Z")], 1, "2026-12-07T12:00:00Z", vec!["v4"]),
            ("vor_schritt zählt nicht für N und Monate", vec![("v1", "vor_schritt", "fertig", "2026-12-07T04:00:00Z"), g("a", "2026-12-06T01:00:00Z"), g("b", "2026-12-05T01:00:00Z")], 1, "2026-12-07T12:00:00Z", vec!["b"]),
            ("fehlgeschlagene nach einem Tag", vec![g("a", "2026-12-07T01:00:00Z"), ("x", "geplant", "fehlgeschlagen", "2026-12-07T00:00:00Z"), ("y", "geplant", "fehlgeschlagen", "2026-12-06T11:00:00Z"), ("z", "vor_schritt", "fehlgeschlagen", "2026-12-01T11:00:00Z")], 1, "2026-12-07T12:00:00Z", vec!["y", "z"]),
            ("laufende bleiben", vec![("l", "geplant", "laeuft", "2026-10-01T00:00:00Z"), g("a", "2026-12-07T01:00:00Z")], 1, "2026-12-07T12:00:00Z", vec![]),
            ("die neueste fertige bleibt immer", vec![("n", "vor_schritt", "fertig", "2026-12-07T05:00:00Z")], 1, "2026-12-07T12:00:00Z", vec![]),
            ("aufbewahren 0 gilt als 1", vec![g("a", "2026-12-07T01:00:00Z"), g("b", "2026-12-07T00:30:00Z")], 0, "2026-12-07T12:00:00Z", vec!["b"]),
        ];
        for (name, zeilen, n, jetzt, erwartet) in faelle {
            let alle: Vec<Eintrag> = zeilen.iter().map(|(id, art, status, t)| eintrag(id, art, status, t)).collect();
            let j = Ortszeit::in_zone(zeit(jetzt), "Europe/Berlin").expect("Zone (tzdata)");
            let mut weg = zu_loeschen(&alle, n, &j);
            weg.sort();
            assert_eq!(weg, erwartet, "{name}");
        }
    }

    #[test]
    fn schluessel_passen_zusammen() {
        let (geheim, empf) = schluessel_erzeugen();
        assert!(geheim.starts_with("AGE-SECRET-KEY-1"));
        assert!(empf.starts_with("age1"));
        assert!(empfaenger_gueltig(&empf));
        assert_eq!(identitaet_lesen(&format!("  {}\n", geheim.to_lowercase())).unwrap().to_public().to_string(), empf);
        // Der Fingerabdruck ist aus beiden Seiten gleich und lässt sich mit sha256sum nachrechnen.
        let f = fingerabdruck(&empf);
        assert_eq!(f, fingerabdruck_des_schluessels(&geheim).unwrap());
        assert_eq!(f.len(), 19);
        assert_eq!(f.replace(' ', ""), hex::encode(Sha256::digest(empf.as_bytes()))[..16]);
        assert_ne!(f, fingerabdruck(&schluessel_erzeugen().1));
    }

    #[test]
    fn namen_fuer_jedes_system() {
        for gut in ["a", ".htaccess", "bild-1.webp", "Äpfel", "console.txt", "com10"] {
            assert!(name_gueltig(OsStr::new(gut)), "{gut}");
        }
        for schlecht in ["", ".", "..", "a:b", "a\\b", "a*", "a.", "a ", "CON", "nul.txt", "Com1", "lpt9.log", "a\u{1}b"] {
            assert!(!name_gueltig(OsStr::new(schlecht)), "{schlecht:?}");
        }
        assert!(gehoert_zur_ablage(OsStr::new("dateien")) && gehoert_zur_ablage(OsStr::new("werkstatt.sqlite.alt")));
        for nein in ["sicherungen", ".vorschauen", "werkstatt.sqlite", "werkstatt.sqlite-wal", "werkstatt.sqlite-shm"] {
            assert!(!gehoert_zur_ablage(OsStr::new(nein)), "{nein}");
        }
    }

    fn archiv(eintraege: &[(&[u8], tar::EntryType, &[u8])]) -> Vec<u8> {
        let mut roh = Vec::new();
        {
            let mut b = tar::Builder::new(&mut roh);
            for (name, art, inhalt) in eintraege {
                let mut k = tar::Header::new_gnu();
                k.set_size(inhalt.len() as u64);
                k.set_entry_type(*art);
                k.set_mode(0o644);
                // `append_data` würde `..` ablehnen; der Name wird deshalb von Hand gesetzt.
                k.as_old_mut().name[..name.len()].copy_from_slice(name);
                if *art == tar::EntryType::Symlink {
                    k.set_link_name("/etc").unwrap();
                }
                k.set_cksum();
                b.append(&k, *inhalt).unwrap();
            }
            b.finish().unwrap();
        }
        roh
    }

    #[test]
    fn entpacken_verweigert_ausbrueche() {
        use tar::EntryType::{Regular, Symlink};
        let d = tempfile::tempdir().unwrap();
        let ablage = d.path().join("daten");
        std::fs::create_dir(&ablage).unwrap();
        let datenbank = d.path().join(DATENBANK_IM_ARCHIV);
        let ziel = Ziel { datenbank: &datenbank, ablage: &ablage, grenzen: Grenzen::fuer(0) };
        let pruef = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]).verifying_key();
        for boese in [archiv(&[(b"daten/../../boese", Regular, b"boese")]), archiv(&[(b"daten/link", Symlink, b"")]), archiv(&[(b"daten/CON", Regular, b"x")])] {
            let f = entpacken_in(boese.as_slice(), &ziel, &pruef).unwrap_err();
            assert!(f.text.contains("unzulässig"), "{}", f.text);
        }
        // Eine Sicherung aus 0.x (pg_dump) wird erkannt, bevor etwas ausgepackt wird.
        let alt = br#"{"format":1,"id":"x","art":"manuell","fassung":"0.29.0","schema":120,"erstellt":"2026-11-04T00:00:00Z","inhalt":[]}"#;
        let f = entpacken_in(archiv(&[(b"manifest.json", Regular, alt), (b"datenbank.dump", Regular, b"x")]).as_slice(), &ziel, &pruef).unwrap_err();
        assert!(f.text.contains("Format 1"), "{}", f.text);
        assert!(!datenbank.exists());
        // Eine Verknüpfung, die jemand während des Auspackens in den Zielordner legt, wird nie verfolgt.
        #[cfg(unix)]
        {
            let draussen = tempfile::tempdir().unwrap();
            std::os::unix::fs::symlink(draussen.path(), ablage.join("dateien")).unwrap();
            let f = entpacken_in(archiv(&[(b"datenbank.sqlite", Regular, b"x"), (b"daten/dateien/a", Regular, b"boese")]).as_slice(), &ziel, &pruef);
            assert!(f.is_err());
            assert_eq!(std::fs::read_dir(draussen.path()).unwrap().count(), 0);
            assert!(!d.path().join("boese").exists());
        }
    }

    #[cfg(unix)]
    #[test]
    fn ablage_anhaengen_folgt_keinen_verknuepfungen() {
        let d = tempfile::tempdir().unwrap();
        let draussen = tempfile::tempdir().unwrap();
        std::fs::write(draussen.path().join("geheim.txt"), b"geheim").unwrap();
        let wal = format!("{}-wal", crate::konfig::DATENBANK);
        ablage_anlegen(d.path(), &[("dateien/a", "inhalt"), ("sicherungen/x.age", "nicht"), (".vorschauen/y", "nicht"), (crate::konfig::DATENBANK, "nicht"), (wal.as_str(), "nicht")]);
        std::os::unix::fs::symlink(draussen.path().join("geheim.txt"), d.path().join("dateien").join("verknuepft")).unwrap();
        std::os::unix::fs::symlink(draussen.path(), d.path().join("oeffentlich")).unwrap();
        let mut b = tar::Builder::new(Vec::new());
        ablage_anhaengen(&mut b, d.path(), Path::new(""), &[], &mut Verzeichnis::default()).unwrap();
        let roh = b.into_inner().unwrap();
        let mut a = tar::Archive::new(roh.as_slice());
        let namen: Vec<String> = a.entries().unwrap().map(|e| e.unwrap().path().unwrap().to_string_lossy().to_string()).collect();
        assert_eq!(namen, vec!["daten/dateien", "daten/dateien/a"]);
        assert!(!roh.windows(6).any(|w| w == b"geheim"));
        assert!(!roh.windows(5).any(|w| w == b"nicht"));
    }
}
