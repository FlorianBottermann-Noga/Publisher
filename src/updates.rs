//! Updates der Werkstatt (docs/UMBAU.md › 12.4, Schritt 7; docs/SICHERHEIT.md 12; docs/UPDATES.md).
//!
//! **Quelle.** Ab Werk die Releases von Publisher auf GitHub ([`QUELLE`]). Unter Einstellungen ›
//! Updates lässt sich stattdessen eine eigene Adresse über HTTPS eintragen, wahlweise mit Benutzer und
//! Passwort (HTTP Basic). Sie gilt für die ganze Werkstatt und steht in `werkstatt.json`
//! (`updates: {adresse, benutzer, passwort, nurVonHand}`, [`Einstellung`]); `passwort` sagt dort nur, ob
//! es eines gibt. Das Passwort selbst liegt im Schlüsselbund, Konto `<werkstatt-uuid>/updates-passwort`
//! ([`PASSWORT`]), und steht in keiner Antwort.
//!
//! **Abruf und Signatur.** Erst `<adresse>/werkstatt.json.sig` (genau 64 Bytes), dann
//! `<adresse>/werkstatt.json` (höchstens [`MANIFEST_MAX`]; eine größere Antwort wird verworfen, ohne
//! weiterzulesen). Die Signatur (Ed25519, `verify_strict`) gilt genau diesen Bytes; erst wenn sie
//! stimmt, liest die Werkstatt JSON daraus ([`Manifest::lesen`]). Geprüft wird mit einem
//! [`Pruefschluessel`]: im Programm immer dem eingebauten `vertrauen/paketschluessel.pub`, in Tests
//! mit dem Testschlüssel, den der Test als Parameter gibt. Keine Umgebungsvariable schaltet um.
//!
//! **Nur neuer.** Eine Fassung, die nach SemVer ([`Fassung`]) nicht größer ist als die laufende
//! ([`FASSUNG`]), gilt nicht als Update. Auch ein altes, gültig signiertes Manifest bringt Publisher
//! so nie auf eine ältere Fassung zurück.
//!
//! **Wann.** Kurz nach dem Start, danach täglich, solange Publisher läuft (die Werkstatt plant das,
//! [`Updates::faellig`]), und auf Knopfdruck. Ist die Quelle nicht zu erreichen, versucht es die
//! Werkstatt nach einer Stunde wieder. Von selbst sucht sie erst nach der Zustimmung zu den
//! Rechtstexten und nur, wenn der Betreiber es nicht abgeschaltet hat (`nurVonHand`); ein
//! Entwicklungsbau fragt GitHub nie von selbst. Das Ergebnis steht im Speicher und in
//! `<wurzel>/updates.json` ([`ERGEBNIS`]: Zeit, Ergebnis, gefundene Fassung, das geprüfte Paket),
//! damit die Seite es nach einem Neustart zeigt.
//!
//! **Laden** nur auf Knopfdruck ([`Updates::laden`]): die Datei des eigenen Systems nach
//! `<wurzel>/updates/` ([`ORDNER`]), zuerst unter einem vorläufigen Namen, höchstens so groß wie das
//! Manifest sagt (mehr bricht ab), SHA-256 beim Schreiben. Passt sie nicht, ist sie gleich wieder
//! fort; sonst bekommt sie ihren Namen und gilt als geprüft. Danach räumt die Werkstatt den Ordner
//! auf: Es bleibt nur das neueste geprüfte Paket.
//!
//! **Installieren** ([`Updates::installieren`]): Die Werkstatt prüft die Signatur des Manifests, das
//! sie mit dem Paket aufbewahrt hat, noch einmal und nimmt Fassung, Größe und Prüfsumme nur daraus
//! (`updates.json` allein gilt nicht). Sie öffnet die Datei so, dass niemand sie ändern, umbenennen
//! oder löschen kann, rechnet die Prüfsumme über diesen Zugriff und hält ihn bis nach dem Start.
//! Unter Windows startet sie dann das Installationsprogramm (nur die Datei, die sie selbst geprüft
//! hat; der Pfad kommt nie aus der Oberfläche) und bittet die Hülle, Publisher geordnet zu beenden
//! ([`Huelle`]). Unter Linux installiert die Paketverwaltung, nachdem Linux nach dem Passwort gefragt
//! hat, und Publisher startet neu (`updates::linux`). Unter macOS zeigt die Seite den Ort des Pakets und
//! wie man es installiert.
//!
//! **Netz** wie bei der Selbstprüfung (`schaufenster::pruefung::Netz`): reqwest mit rustls,
//! Zertifikate prüft das System; nur HTTPS, kein Proxy, keine Cookies, Fristen für Verbindung, Antwort
//! und jedes Lesen. Weiterleitungen nur auf demselben Rechner, höchstens drei. Einzige Ausnahme: Von
//! [`QUELLE`] aus darf GitHub auf seine eigenen Download-Server leiten ([`GITHUB_DOWNLOADS`]). Was von
//! dort kommt, gilt wie überall erst mit Signatur und Prüfsumme. Tests geben ein Testnetz mit der CA der
//! Tests.

use crate::fehler::{Ergebnis, Fehler, FREMDER_DIENST};
pub use crate::huelle::Huelle;
use crate::konfig::FASSUNG;
use crate::schaufenster::pruefung::{self, Testnetz};
use crate::schluesselbund::Schluesselbund;
use crate::zeit::{Datum, Zeitpunkt};
use axum::http::StatusCode;
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;
use zeroize::Zeroizing;

#[cfg(target_os = "linux")]
pub mod linux;

/// Die Releases von Publisher auf GitHub.
const RELEASES: &str = "https://github.com/FlorianBottermann-Noga/Publisher/releases";
/// Die Quelle ab Werk: die Dateien des neuesten veröffentlichten Releases. Entwürfe sieht dort niemand.
pub const QUELLE: &str = "https://github.com/FlorianBottermann-Noga/Publisher/releases/latest/download";
/// Die Rechner, von denen GitHub die Dateien eines Releases ausliefert. Nur auf sie darf [`QUELLE`]
/// weiterleiten.
pub const GITHUB_DOWNLOADS: [&str; 2] = ["release-assets.githubusercontent.com", "objects.githubusercontent.com"];
/// Das Manifest an der Quelle.
pub const MANIFEST: &str = "werkstatt.json";
/// Die Signatur des Manifests an der Quelle: 64 rohe Bytes.
pub const SIGNATUR: &str = "werkstatt.json.sig";
/// So groß darf das Manifest höchstens sein.
pub const MANIFEST_MAX: u64 = 64 * 1024;
const SIGNATUR_LAENGE: usize = 64;
/// Ordner der geladenen Pakete in der Wurzel der Werkstatt.
pub const ORDNER: &str = "updates";
/// Das Ergebnis der letzten Prüfung und das geprüfte Paket, in der Wurzel der Werkstatt.
pub const ERGEBNIS: &str = "updates.json";
/// Name des Passworts der Quelle im Schlüsselbund (Konto `<werkstatt-uuid>/updates-passwort`).
pub const PASSWORT: &str = "updates-passwort";
/// Die Systeme, für die ein Manifest Dateien nennen kann.
pub const SYSTEME: [&str; 5] = ["windows-x86_64", "macos-aarch64", "macos-x86_64", "linux-x86_64-deb", "linux-x86_64-rpm"];
/// Die Sprachen der Neuerungen; `de` ist Pflicht.
const SPRACHEN: [&str; 4] = ["de", "en", "fr", "es"];
const PRODUKT: &str = "publisher";
const FORMAT: u64 = 1;
/// Die Werkstatt prüft kurz nach dem Start, nicht sofort: Das Fenster soll erst da sein.
pub const START_VERZOEGERUNG: Duration = Duration::from_secs(30);
/// So oft sieht die Werkstatt nach, ob eine Prüfung fällig ist. Gemessen wird an der Uhr des
/// Systems, damit ein Ruhezustand des Rechners die tägliche Prüfung nicht verschiebt.
pub const TAKT: Duration = Duration::from_secs(15 * 60);
const RHYTHMUS_SEKUNDEN: i64 = 24 * 60 * 60;
/// Nach einer Prüfung ohne Verbindung (etwa vor der Anmeldung im WLAN) wartet die nächste nicht bis morgen.
const OHNE_NETZ_SEKUNDEN: i64 = 60 * 60;
const VERBINDEN: Duration = Duration::from_secs(15);
/// Frist für Signatur und Manifest, je Anfrage vom Verbinden bis zum letzten Byte.
const ANFRAGE: Duration = Duration::from_secs(30);
/// Frist für jedes einzelne Lesen; ein Paket darf insgesamt länger brauchen.
const LESEN: Duration = Duration::from_secs(60);
/// Höchstens so lange lädt die Werkstatt ein Paket.
const LADEN: Duration = Duration::from_secs(2 * 60 * 60);
/// Weiterleitungen, denen die Werkstatt höchstens folgt ([`folgen`]).
const WEITERLEITUNGEN: usize = 3;
/// Ein Paket ist nie größer (die Angabe im Manifest wird damit begrenzt).
const PAKET_MAX: u64 = 4 * 1024 * 1024 * 1024;
const NEUERUNGEN_MAX: usize = 4000;
const ADRESSE_MAX: usize = 2000;
const BENUTZER_MAX: usize = 256;
const PASSWORT_MAX: usize = 1024;
const DATEINAME_MAX: usize = 200;

/// Der eingebaute Prüfschlüssel des Programms.
const EINGEBAUT: &str = include_str!("../vertrauen/paketschluessel.pub");

// ------------------------------------------------------------ Prüfschlüssel

/// Der Anfang jedes Ed25519-Schlüssels als SubjectPublicKeyInfo (RFC 8410): SEQUENCE,
/// AlgorithmIdentifier mit der OID 1.3.101.112 ohne Parameter, BIT STRING mit 32 Bytes.
const SPKI_ED25519: [u8; 12] = [0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];

/// Ein öffentlicher Ed25519-Schlüssel, mit dem die Werkstatt Manifeste prüft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pruefschluessel(VerifyingKey);

impl Pruefschluessel {
    /// Der Schlüssel aus `vertrauen/paketschluessel.pub`, der im Programm gilt.
    pub fn eingebaut() -> Pruefschluessel {
        // Der Test `eingebauter_schluessel` liest dieselbe Datei; ein Fehler fiele dort auf.
        Pruefschluessel::aus_pem(EINGEBAUT).expect("vertrauen/paketschluessel.pub ist ein gültiger Ed25519-Schlüssel")
    }

    /// Liest einen Schlüssel als SPKI-PEM (`-----BEGIN PUBLIC KEY-----`), streng: Vor dem Anfang
    /// stehen nur Kommentare (`#`) und leere Zeilen, dazwischen nur Base64 in kanonischer Form,
    /// danach nichts mehr; der Inhalt ist genau ein Ed25519-Schlüssel ohne Parameter, ein gültiger
    /// Punkt und keiner kleiner Ordnung. Zeilenenden mit `\r\n` gehen auch.
    pub fn aus_pem(text: &str) -> Result<Pruefschluessel, &'static str> {
        let mut zeilen = text.lines();
        loop {
            match zeilen.next() {
                None => return Err("Kein Schlüssel: „-----BEGIN PUBLIC KEY-----“ fehlt."),
                Some(z) if z.trim().is_empty() || z.starts_with('#') => continue,
                Some("-----BEGIN PUBLIC KEY-----") => break,
                Some(_) => return Err("Vor dem Schlüssel steht etwas anderes als Kommentare."),
            }
        }
        let mut b64 = String::new();
        loop {
            match zeilen.next() {
                None => return Err("„-----END PUBLIC KEY-----“ fehlt."),
                Some("-----END PUBLIC KEY-----") => break,
                Some(z) if !z.is_empty() && z.len() <= 76 && z.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b)) => b64.push_str(z),
                Some(_) => return Err("Im Schlüssel steht eine Zeile, die kein Base64 ist."),
            }
        }
        if zeilen.any(|z| !z.trim().is_empty()) {
            return Err("Nach dem Schlüssel steht noch etwas.");
        }
        let der = base64::engine::general_purpose::STANDARD.decode(&b64).map_err(|_| "Der Schlüssel ist kein gültiges Base64.")?;
        let roh = der.strip_prefix(&SPKI_ED25519[..]).ok_or("Das ist kein Ed25519-Schlüssel (SubjectPublicKeyInfo).")?;
        let roh: &[u8; 32] = roh.try_into().map_err(|_| "Der Schlüssel hat nicht die Länge eines Ed25519-Schlüssels.")?;
        let k = VerifyingKey::from_bytes(roh).map_err(|_| "Der Schlüssel ist kein gültiger Punkt der Kurve.")?;
        if k.is_weak() {
            return Err("Der Schlüssel ist schwach (kleine Ordnung).");
        }
        Ok(Pruefschluessel(k))
    }

    /// Stimmt `signatur` (genau 64 Bytes) für genau diese Bytes? Streng nach RFC 8032
    /// (`verify_strict`: kanonisches `s`, kein Punkt kleiner Ordnung).
    pub fn pruefen(&self, nachricht: &[u8], signatur: &[u8]) -> bool {
        let Ok(roh) = <&[u8; SIGNATUR_LAENGE]>::try_from(signatur) else { return false };
        self.0.verify_strict(nachricht, &Signature::from_bytes(roh)).is_ok()
    }
}

// ------------------------------------------------------------ Fassungen

/// Eine Fassung nach SemVer 2.0.0: `MAJOR.MINOR.PATCH`, wahlweise `-vorab` und `+bau`. Verglichen
/// wird nach den Regeln von SemVer (§ 11); `+bau` zählt dabei nicht.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fassung {
    kern: [u64; 3],
    vorab: Vec<Teil>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Teil {
    Zahl(u64),
    Wort(String),
}

impl Fassung {
    /// Liest eine Fassung, streng: keine führenden Nullen in Zahlen, keine leeren Teile, nur
    /// `0-9A-Za-z-` in Vorab und Bau, kein `v` davor, höchstens 64 Zeichen.
    pub fn lesen(s: &str) -> Option<Fassung> {
        if s.is_empty() || s.len() > 64 {
            return None;
        }
        let (rest, bau) = match s.split_once('+') {
            Some((r, b)) => (r, Some(b)),
            None => (s, None),
        };
        if let Some(b) = bau {
            if !b.split('.').all(|t| !t.is_empty() && t.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')) {
                return None;
            }
        }
        let (kern, vorab) = match rest.split_once('-') {
            Some((k, v)) => (k, Some(v)),
            None => (rest, None),
        };
        let mut zahlen = [0u64; 3];
        let mut teile = kern.split('.');
        for z in &mut zahlen {
            *z = zahl(teile.next()?)?;
        }
        if teile.next().is_some() {
            return None;
        }
        let vorab = match vorab {
            None => Vec::new(),
            Some(v) => v
                .split('.')
                .map(|t| {
                    if t.is_empty() || !t.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') {
                        None
                    } else if t.bytes().all(|c| c.is_ascii_digit()) {
                        zahl(t).map(Teil::Zahl)
                    } else {
                        Some(Teil::Wort(t.to_string()))
                    }
                })
                .collect::<Option<Vec<_>>>()?,
        };
        Some(Fassung { kern: zahlen, vorab })
    }
}

/// Eine Zahl ohne führende Null (außer `0` selbst).
fn zahl(t: &str) -> Option<u64> {
    if t.is_empty() || !t.bytes().all(|c| c.is_ascii_digit()) || (t.len() > 1 && t.starts_with('0')) {
        return None;
    }
    t.parse().ok()
}

impl Ord for Fassung {
    fn cmp(&self, o: &Fassung) -> Ordering {
        self.kern.cmp(&o.kern).then_with(|| match (self.vorab.is_empty(), o.vorab.is_empty()) {
            (true, true) => Ordering::Equal,
            // Eine Vorabfassung kommt vor der Fassung selbst.
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                for (a, b) in self.vorab.iter().zip(&o.vorab) {
                    let c = match (a, b) {
                        (Teil::Zahl(x), Teil::Zahl(y)) => x.cmp(y),
                        (Teil::Zahl(_), Teil::Wort(_)) => Ordering::Less,
                        (Teil::Wort(_), Teil::Zahl(_)) => Ordering::Greater,
                        (Teil::Wort(x), Teil::Wort(y)) => x.as_bytes().cmp(y.as_bytes()),
                    };
                    if c != Ordering::Equal {
                        return c;
                    }
                }
                self.vorab.len().cmp(&o.vorab.len())
            }
        })
    }
}

impl PartialOrd for Fassung {
    fn partial_cmp(&self, o: &Fassung) -> Option<Ordering> { Some(self.cmp(o)) }
}

/// Die laufende Fassung.
fn laufend() -> Fassung {
    // Der Test `laufende_fassung_ist_semver` hält fest, dass Cargo.toml eine gültige nennt.
    Fassung::lesen(FASSUNG).expect("die Fassung aus Cargo.toml ist SemVer")
}

/// Ist `f` neuer als die laufende Fassung?
fn neuer(f: &str) -> bool { Fassung::lesen(f).is_some_and(|f| f > laufend()) }

// ------------------------------------------------------------ Systeme

/// Das System dieses Programms, wie das Manifest es nennt; `None`, wenn es keine Pakete dafür gibt.
pub fn eigenes_system() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("windows-x86_64")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("macos-aarch64")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some("macos-x86_64")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        linux_paketart()
    } else {
        None
    }
}

/// Unter Linux: deb oder rpm, je nach Verteilung (`/etc/os-release`), sonst nach dem Paketwerkzeug.
fn linux_paketart() -> Option<&'static str> {
    let text = std::fs::read_to_string("/etc/os-release").or_else(|_| std::fs::read_to_string("/usr/lib/os-release")).unwrap_or_default();
    paketart_aus_os_release(&text).or_else(|| {
        if Path::new("/usr/bin/dpkg").exists() {
            Some("linux-x86_64-deb")
        } else if Path::new("/usr/bin/rpm").exists() {
            Some("linux-x86_64-rpm")
        } else {
            None
        }
    })
}

/// Die Paketart aus dem Inhalt von `os-release` (`ID` und `ID_LIKE`).
pub fn paketart_aus_os_release(text: &str) -> Option<&'static str> {
    let mut namen = Vec::new();
    for z in text.lines() {
        if let Some(w) = z.strip_prefix("ID=").or_else(|| z.strip_prefix("ID_LIKE=")) {
            namen.extend(w.trim_matches(|c| c == '"' || c == '\'').split_whitespace().map(str::to_ascii_lowercase));
        }
    }
    let ist = |l: &[&str]| namen.iter().any(|n| l.contains(&n.as_str()));
    if ist(&["debian", "ubuntu"]) {
        Some("linux-x86_64-deb")
    } else if ist(&["fedora", "rhel", "centos", "suse", "opensuse"]) {
        Some("linux-x86_64-rpm")
    } else {
        None
    }
}

/// Die Endung, die eine Datei für `system` haben muss.
fn endung(system: &str) -> &'static str {
    match system {
        "windows-x86_64" => ".exe",
        "macos-aarch64" | "macos-x86_64" => ".dmg",
        "linux-x86_64-deb" => ".deb",
        _ => ".rpm",
    }
}

/// Ein bloßer Dateiname: 1 bis 200 Zeichen aus `A–Z a–z 0–9 . _ - +`, nicht mit `.` am Anfang,
/// kein Name, den Windows für Geräte vorbehält. Damit kann er nie aus `updates/` hinausführen.
pub fn dateiname_gueltig(n: &str) -> bool {
    let stamm = n.split('.').next().unwrap_or_default().to_ascii_lowercase();
    let geraet = matches!(stamm.as_str(), "con" | "prn" | "aux" | "nul") || (stamm.len() == 4 && (stamm.starts_with("com") || stamm.starts_with("lpt")) && stamm.as_bytes()[3].is_ascii_digit());
    !n.is_empty() && n.len() <= DATEINAME_MAX && !n.starts_with('.') && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b)) && !geraet
}

// ------------------------------------------------------------ Ablehnungen

/// Warum eine Prüfung oder ein Laden nichts ergab: `grund` für die Oberfläche, `text` für Menschen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ablehnung {
    pub grund: &'static str,
    pub text: String,
}

fn ablehnung(grund: &'static str, text: impl Into<String>) -> Ablehnung { Ablehnung { grund, text: text.into() } }

impl From<Ablehnung> for Fehler {
    fn from(a: Ablehnung) -> Fehler {
        let status = match a.grund {
            "schluesselbund" => StatusCode::SERVICE_UNAVAILABLE,
            "passwort_fehlt" => StatusCode::CONFLICT,
            "intern" => StatusCode::INTERNAL_SERVER_ERROR,
            _ => FREMDER_DIENST,
        };
        Fehler::neu(status, a.grund, a.text)
    }
}

const NICHT_INSTALLIEREN: &str = "Publisher hat nichts davon übernommen; installiere nichts aus dieser Quelle.";

fn signatur_falsch() -> Ablehnung {
    ablehnung("signatur", format!("Das Update ist nicht von SlowAutomatics signiert: nicht installieren! Vielleicht hat jemand die Dateien an der Quelle verändert. {NICHT_INSTALLIEREN}"))
}

fn manifest_fehlerhaft(grund: &str) -> Ablehnung {
    ablehnung("manifest", format!("Das Manifest ist zwar signiert, aber fehlerhaft: {grund}. {NICHT_INSTALLIEREN}"))
}

fn beschaeftigt() -> Fehler { Fehler::konflikt("Publisher prüft oder lädt gerade ein Update. Warte einen Moment und versuche es dann noch einmal.") }

// ------------------------------------------------------------ Manifest

/// Eine Datei des Manifests für ein System.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Eintrag {
    /// Nur ein Dateiname ([`dateiname_gueltig`]), mit der Endung des Systems.
    pub datei: String,
    pub groesse: u64,
    /// SHA-256 in Kleinbuchstaben (64 Zeichen).
    pub sha256: String,
}

/// Ein Manifest im Format 1, gelesen aus Bytes mit geprüfter Signatur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Manifest {
    pub fassung: String,
    /// Tag der Fassung (`JJJJ-MM-TT`).
    pub datum: String,
    /// Je Sprache ein kurzer Text; `de` ist immer da.
    pub neuerungen: BTreeMap<String, String>,
    /// Je System aus [`SYSTEME`] eine Datei; Systeme, die das Manifest nicht nennt, fehlen.
    pub dateien: BTreeMap<String, Eintrag>,
}

impl Manifest {
    /// Liest ein Manifest. Nur aufrufen, wenn die Signatur über genau diese Bytes geprüft ist.
    /// Zuerst `format` (nur 1) und `produkt` (nur `publisher`), dann der Rest; unbekannte Felder,
    /// Sprachen und Systeme übergeht es.
    pub fn lesen(roh: &[u8]) -> Result<Manifest, Ablehnung> {
        let v: Value = serde_json::from_slice(roh).map_err(|_| manifest_fehlerhaft("kein gültiges JSON"))?;
        let o = v.as_object().ok_or_else(|| manifest_fehlerhaft("kein JSON-Objekt"))?;
        match o.get("format") {
            Some(Value::Number(n)) if n.as_u64() == Some(FORMAT) => {}
            anders => {
                let welches = anders.map_or_else(|| "ohne Angabe".to_string(), |w| format!("Format {}", kurz(&w.to_string(), 20)));
                return Err(ablehnung("format", format!("Das Update hat ein Format, das diese Fassung von Publisher nicht kennt ({welches}; bekannt ist Format 1). Installiere die neue Fassung von Hand.")));
            }
        }
        match o.get("produkt").and_then(Value::as_str) {
            Some(PRODUKT) => {}
            p => {
                let welches = p.map_or_else(|| "ohne Angabe".to_string(), |p| format!("„{}“", kurz(p, 40)));
                return Err(ablehnung("produkt", format!("Das Manifest gehört nicht zu Publisher ({welches}). {NICHT_INSTALLIEREN}")));
            }
        }
        let fassung = o.get("fassung").and_then(Value::as_str).filter(|f| Fassung::lesen(f).is_some()).ok_or_else(|| manifest_fehlerhaft("„fassung“ ist keine Fassung nach SemVer"))?;
        let datum = o.get("datum").and_then(Value::as_str).filter(|d| datum_gueltig(d)).ok_or_else(|| manifest_fehlerhaft("„datum“ ist kein Tag (JJJJ-MM-TT)"))?;
        let mut neuerungen = BTreeMap::new();
        let n = o.get("neuerungen").and_then(Value::as_object).ok_or_else(|| manifest_fehlerhaft("„neuerungen“ fehlt"))?;
        for s in SPRACHEN {
            match n.get(s) {
                None => {}
                Some(Value::String(t)) if !t.trim().is_empty() && t.chars().count() <= NEUERUNGEN_MAX && t.chars().all(|c| !c.is_control() || c == '\n') => {
                    neuerungen.insert(s.to_string(), t.clone());
                }
                Some(_) => return Err(manifest_fehlerhaft(&format!("die Neuerungen in „{s}“ sind kein kurzer Text"))),
            }
        }
        if !neuerungen.contains_key("de") {
            return Err(manifest_fehlerhaft("die Neuerungen auf Deutsch fehlen"));
        }
        let d = o.get("dateien").and_then(Value::as_object).ok_or_else(|| manifest_fehlerhaft("„dateien“ fehlt"))?;
        let mut dateien = BTreeMap::new();
        for s in SYSTEME {
            let Some(e) = d.get(s) else { continue };
            dateien.insert(s.to_string(), eintrag_lesen(s, e)?);
        }
        if dateien.is_empty() {
            return Err(manifest_fehlerhaft("es nennt für kein System eine Datei"));
        }
        Ok(Manifest { fassung: fassung.to_string(), datum: datum.to_string(), neuerungen, dateien })
    }
}

fn eintrag_lesen(system: &str, e: &Value) -> Result<Eintrag, Ablehnung> {
    let datei = e.get("datei").and_then(Value::as_str).ok_or_else(|| manifest_fehlerhaft(&format!("für {system} fehlt „datei“")))?;
    if !dateiname_gueltig(datei) {
        return Err(manifest_fehlerhaft(&format!("für {system} steht statt eines Dateinamens „{}“; erlaubt ist nur ein Name ohne Pfad", kurz(datei, 60))));
    }
    if !datei.to_ascii_lowercase().ends_with(endung(system)) {
        return Err(manifest_fehlerhaft(&format!("die Datei für {system} endet nicht auf {}", endung(system))));
    }
    let groesse = e.get("groesse").and_then(Value::as_u64).filter(|g| (1..=PAKET_MAX).contains(g)).ok_or_else(|| manifest_fehlerhaft(&format!("für {system} ist „groesse“ keine Größe in Bytes")))?;
    let sha256 = e.get("sha256").and_then(Value::as_str).filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).ok_or_else(|| manifest_fehlerhaft(&format!("für {system} ist „sha256“ keine Prüfsumme (64 Zeichen 0–9 und a–f)")))?;
    Ok(Eintrag { datei: datei.to_string(), groesse, sha256: sha256.to_string() })
}

fn datum_gueltig(d: &str) -> bool {
    let b = d.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !d.bytes().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return false;
    }
    let teil = |von: usize, bis: usize| d[von..bis].parse::<u32>().unwrap_or(0);
    Datum::aus_jmt(teil(0, 4) as i32, teil(5, 7), teil(8, 10)).is_some()
}

/// Höchstens `n` Zeichen aus einem fremden Text, für Meldungen.
fn kurz(s: &str, n: usize) -> String {
    let t: String = s.chars().filter(|c| !c.is_control()).take(n).collect();
    if s.chars().count() > n { format!("{t}…") } else { t }
}

// ------------------------------------------------------------ Einstellung

/// Die Quelle der Updates in `werkstatt.json` (`updates`). Kein Geheimnis: `passwort` sagt nur, ob
/// im Schlüsselbund eines liegt. Felder, die eine neuere Fassung schreibt, bleiben erhalten.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Einstellung {
    /// Eine eigene Quelle, `https://…` ohne `/` am Ende; `None`: [`QUELLE`].
    pub adresse: Option<String>,
    pub benutzer: Option<String>,
    pub passwort: bool,
    /// Publisher sucht nicht von selbst, nur mit „Jetzt prüfen“.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub nur_von_hand: bool,
    #[serde(flatten)]
    pub weitere: serde_json::Map<String, Value>,
}

impl Einstellung {
    /// Leer: Es gibt nichts zu schreiben.
    pub fn leer(&self) -> bool { self == &Einstellung::default() }

    /// Wo die Updates liegen: die eigene Quelle, sonst GitHub.
    pub fn quelle(&self) -> &str { self.adresse.as_deref().unwrap_or(QUELLE) }

    /// Sucht die Werkstatt von selbst? Ein Entwicklungsbau (auch jeder Test) fragt GitHub nie von
    /// selbst: Er entsteht aus dem Repository und bekommt neue Fassungen von dort.
    pub fn von_selbst(&self) -> bool { !self.nur_von_hand && (self.adresse.is_some() || !cfg!(debug_assertions)) }

    /// Was nicht gilt (etwa von Hand verändert), fällt weg; der Rest bleibt.
    pub fn bereinigt(mut self) -> Einstellung {
        if self.adresse.as_deref().is_some_and(|a| adresse_pruefen(a).ok().as_deref() != Some(a)) {
            tracing::error!("Updates: Die Adresse in werkstatt.json ist ungültig und wird nicht verwendet.");
            self.adresse = None;
        }
        if self.benutzer.as_deref().is_some_and(|b| benutzer_pruefen(b).is_err()) {
            tracing::error!("Updates: Der Benutzer in werkstatt.json ist ungültig und wird nicht verwendet.");
            self.benutzer = None;
        }
        self
    }
}

/// Die Angaben von `updates_einstellungen_setzen`.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Eingabe {
    /// Leer: die Releases auf GitHub.
    pub adresse: String,
    /// Fehlt oder leer: ohne Anmeldung.
    #[serde(default)]
    pub benutzer: Option<String>,
    /// Fehlt oder leer: unverändert. Beim Freigeben überschrieben.
    #[serde(default, deserialize_with = "geheim_lesen")]
    pub passwort: Option<Zeroizing<String>>,
    /// Entfernt das Passwort aus dem Schlüsselbund.
    #[serde(default)]
    pub passwort_entfernen: bool,
}

/// Liest einen Text gleich in einen `Zeroizing` (der Text zieht um, ohne Kopie).
fn geheim_lesen<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Zeroizing<String>>, D::Error> { Ok(Option::<String>::deserialize(d)?.map(Zeroizing::new)) }

/// Was mit dem Passwort im Schlüsselbund geschieht.
pub enum Passwort {
    Behalten,
    Setzen(Zeroizing<Vec<u8>>),
    Entfernen,
}

fn feld(text: &str, f: &str) -> Fehler { Fehler::ungueltig(text).mit_details(json!({ "feld": f })) }

/// Prüft eine Adresse und liefert sie in der Form, in der die Werkstatt sie merkt (ohne `/` am
/// Ende).
pub fn adresse_pruefen(a: &str) -> Ergebnis<String> {
    if a.len() > ADRESSE_MAX {
        return Err(feld("Die Adresse ist zu lang.", "adresse"));
    }
    if !a.to_ascii_lowercase().starts_with("https://") {
        return Err(feld("Die Adresse muss mit https:// beginnen.", "adresse"));
    }
    let u = reqwest::Url::parse(a).map_err(|_| feld("Das ist keine gültige Adresse (etwa https://beispiel.example.org/updates).", "adresse"))?;
    if !u.username().is_empty() || u.password().is_some() {
        return Err(feld("Benutzer und Passwort gehören nicht in die Adresse. Trag sie in die Felder darunter ein; das Passwort kommt in den Schlüsselbund.", "adresse"));
    }
    if u.host_str().is_none_or(str::is_empty) {
        return Err(feld("Der Adresse fehlt der Rechner (etwa beispiel.example.org).", "adresse"));
    }
    if u.query().is_some() || u.fragment().is_some() {
        return Err(feld("Die Adresse darf kein „?“ und kein „#“ enthalten.", "adresse"));
    }
    Ok(u.as_str().trim_end_matches('/').to_string())
}

fn benutzer_pruefen(b: &str) -> Ergebnis<()> {
    if b.chars().count() > BENUTZER_MAX || b.chars().any(char::is_control) {
        return Err(feld("Der Benutzer ist zu lang oder enthält Steuerzeichen.", "benutzer"));
    }
    if b.contains(':') {
        return Err(feld("Der Benutzer darf keinen Doppelpunkt enthalten.", "benutzer"));
    }
    Ok(())
}

/// Prüft die Angaben gegen die bisherige Einstellung. Liefert die neue und was mit dem Passwort
/// geschieht. Ein Passwort braucht einen Benutzer.
pub fn eingabe_pruefen(alt: &Einstellung, e: Eingabe) -> Ergebnis<(Einstellung, Passwort)> {
    let adresse = e.adresse.trim();
    let adresse = if adresse.is_empty() { None } else { Some(adresse_pruefen(adresse)?) };
    let benutzer = e.benutzer.as_deref().map(str::trim).filter(|b| !b.is_empty()).map(String::from);
    if let Some(b) = &benutzer {
        benutzer_pruefen(b)?;
    }
    let passwort = e.passwort.filter(|p| !p.is_empty()).map(|mut p| Zeroizing::new(std::mem::take(&mut *p).into_bytes()));
    let aenderung = match (passwort, e.passwort_entfernen) {
        (Some(_), true) => return Err(feld("Ein neues Passwort und „Passwort entfernen“ zugleich gehen nicht.", "passwort")),
        (Some(p), false) => {
            let gueltig = std::str::from_utf8(&p).is_ok_and(|t| t.chars().count() <= PASSWORT_MAX && !t.chars().any(char::is_control));
            if !gueltig {
                return Err(feld("Das Passwort ist zu lang oder enthält Steuerzeichen.", "passwort"));
            }
            Passwort::Setzen(p)
        }
        (None, true) => Passwort::Entfernen,
        (None, false) => Passwort::Behalten,
    };
    let mit_passwort = match aenderung {
        Passwort::Setzen(_) => true,
        Passwort::Entfernen => false,
        Passwort::Behalten => alt.passwort,
    };
    if mit_passwort && benutzer.is_none() {
        return Err(feld("Zu einem Passwort gehört ein Benutzer. Trag ihn ein oder entferne das Passwort.", "benutzer"));
    }
    // GitHub verlangt keine Anmeldung, und dorthin geht auch keine.
    if adresse.is_none() && benutzer.is_some() {
        return Err(feld("Benutzer und Passwort gelten nur für eine eigene Quelle. Trag ihre Adresse ein.", "adresse"));
    }
    let neu = Einstellung { adresse, benutzer, passwort: mit_passwort, nur_von_hand: alt.nur_von_hand, weitere: alt.weitere.clone() };
    Ok((neu, aenderung))
}

// ------------------------------------------------------------ Ergebnis und Ablage

/// Das Ergebnis einer Prüfung.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Pruefung {
    pub zeit: String,
    /// `aktuell`, `update` oder `fehler`.
    pub ergebnis: String,
    /// Bei `fehler`: warum (etwa `signatur`, `verbindung`).
    #[serde(default)]
    pub grund: Option<String>,
    pub text: String,
    /// Die Fassung, die die Quelle nennt (nur aus einem Manifest mit gültiger Signatur).
    #[serde(default)]
    pub fassung: Option<String>,
}

/// Ein geladenes und geprüftes Paket in `<wurzel>/updates/`.
///
/// `updates.json` kann jedes Programm ändern, das im Profil des Betreibers schreiben darf. Deshalb
/// stehen dort auch die Bytes des signierten Manifests und seine Signatur: Vor dem Zeigen und vor dem
/// Installieren prüft die Werkstatt sie erneut ([`Updates::geprueft`]) und nimmt Fassung, Größe und
/// Prüfsumme nur aus dem geprüften Manifest. Die übrigen Felder sind nur ein Merkzettel.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Paket {
    pub fassung: String,
    pub datei: String,
    pub groesse: u64,
    pub sha256: String,
    /// Wann es geladen wurde.
    pub zeit: String,
    /// Die Bytes des Manifests, wie sie signiert sind (Base64).
    #[serde(default)]
    pub manifest: String,
    /// Die Signatur dieser Bytes (Base64 von 64 Bytes).
    #[serde(default)]
    pub signatur: String,
}

/// Inhalt von `updates.json`.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Gemerkt {
    format: u32,
    pruefung: Option<Pruefung>,
    paket: Option<Paket>,
}

/// Das Manifest der letzten Prüfung, wenn es ein Update nennt: mit der Adresse, von der es kam, und
/// den signierten Bytes, damit ein geladenes Paket sie mitnehmen kann.
#[derive(Clone)]
struct Angebot {
    adresse: String,
    manifest: Manifest,
    roh: Vec<u8>,
    signatur: Vec<u8>,
}

/// Was die Werkstatt über Updates weiß.
#[derive(Default)]
struct Stand {
    letzte: Option<Pruefung>,
    angebot: Option<Angebot>,
    paket: Option<Paket>,
    /// `pruefen`, `laden` oder (unter Linux) `installieren`, solange das läuft.
    laeuft: Option<&'static str>,
    /// Unix-Sekunden, ab denen die nächste Prüfung im Hintergrund fällig ist; `None`: sofort.
    naechste: Option<i64>,
}

/// Die Updates einer Werkstatt.
pub struct Updates {
    wurzel: PathBuf,
    schluesselbund: Schluesselbund,
    vertrauen: RwLock<(Pruefschluessel, Option<Testnetz>)>,
    stand: Mutex<Stand>,
    /// Prüfen, Laden und Installieren laufen nacheinander, nie zwei zugleich.
    arbeit: tokio::sync::Mutex<()>,
}

/// Setzt `laeuft` zurück, auch wenn die Arbeit abbricht.
struct Laeuft<'a>(&'a Updates);

impl Drop for Laeuft<'_> {
    fn drop(&mut self) { self.0.stand().laeuft = None; }
}

impl Updates {
    /// Liest `updates.json` und räumt `updates/` auf: Ein Paket, das nicht mehr neuer ist als die
    /// laufende Fassung (es ist installiert) oder nicht mehr so daliegt, wie es geprüft wurde,
    /// fällt weg, ebenso alles andere im Ordner. Die Signatur prüft erst [`Updates::geprueft`],
    /// beim Zeigen und vor dem Installieren: Ein Test gibt seinen Prüfschlüssel erst danach.
    pub fn neu(wurzel: &Path, schluesselbund: Schluesselbund) -> Updates {
        let gemerkt = std::fs::read(wurzel.join(ERGEBNIS)).ok().and_then(|roh| match serde_json::from_slice::<Gemerkt>(&roh) {
            Ok(g) => Some(g),
            Err(f) => {
                tracing::warn!("Updates: {ERGEBNIS} ist nicht lesbar ({f}) und wird übergangen.");
                None
            }
        });
        let gemerkt = gemerkt.unwrap_or_default();
        let ordner = wurzel.join(ORDNER);
        let paket = gemerkt.paket.filter(|p| {
            let da = dateiname_gueltig(&p.datei) && std::fs::symlink_metadata(ordner.join(&p.datei)).is_ok_and(|m| m.is_file() && m.len() == p.groesse);
            da && neuer(&p.fassung) && !p.manifest.is_empty() && !p.signatur.is_empty()
        });
        let u = Updates {
            wurzel: wurzel.to_path_buf(),
            schluesselbund,
            vertrauen: RwLock::new((Pruefschluessel::eingebaut(), None)),
            stand: Mutex::new(Stand { letzte: gemerkt.pruefung, paket: paket.clone(), ..Default::default() }),
            arbeit: tokio::sync::Mutex::new(()),
        };
        aufraeumen(&ordner, paket.as_ref().map(|p| p.datei.as_str()));
        u
    }

    /// Nur für Tests: mit diesem Schlüssel prüfen und über dieses Netz fragen. Ein ausgelieferter
    /// Bau (ohne `debug_assertions`) kennt diese Funktion nicht.
    #[cfg(debug_assertions)]
    #[doc(hidden)]
    pub fn vertrauen_setzen(&self, schluessel: Pruefschluessel, netz: Option<Testnetz>) {
        *self.vertrauen.write().unwrap_or_else(PoisonError::into_inner) = (schluessel, netz);
    }

    /// Was das signierte Manifest eines geladenen Pakets über die Datei dieses Systems sagt:
    /// Fassung und Eintrag (Name, Größe, SHA-256). `None`, wenn die Signatur nicht zum
    /// Prüfschlüssel passt, das Manifest kein Update für dieses System nennt oder `updates.json`
    /// einen anderen Dateinamen nennt als das Manifest.
    fn geprueft(&self, p: &Paket) -> Option<(String, Eintrag)> {
        let b64 = base64::engine::general_purpose::STANDARD;
        let roh = b64.decode(&p.manifest).ok().filter(|r| r.len() as u64 <= MANIFEST_MAX)?;
        let signatur = b64.decode(&p.signatur).ok()?;
        let schluessel = self.vertrauen.read().unwrap_or_else(PoisonError::into_inner).0.clone();
        if !schluessel.pruefen(&roh, &signatur) {
            return None;
        }
        let m = Manifest::lesen(&roh).ok()?;
        let e = eigenes_system().and_then(|s| m.dateien.get(s)).cloned()?;
        (neuer(&m.fassung) && e.datei == p.datei).then_some((m.fassung, e))
    }

    fn stand(&self) -> MutexGuard<'_, Stand> { self.stand.lock().unwrap_or_else(PoisonError::into_inner) }

    fn laeuft(&self, was: &'static str) -> Laeuft<'_> {
        self.stand().laeuft = Some(was);
        Laeuft(self)
    }

    /// Ist die Prüfung im Hintergrund fällig (noch keine in diesem Lauf, oder die letzte ist einen
    /// Tag her)?
    pub fn faellig(&self) -> bool { self.stand().naechste.is_none_or(|n| Zeitpunkt::jetzt().unix_sekunden() >= n) }

    /// Die Quelle hat sich geändert: Was von der alten kam, gilt nicht mehr, und die nächste Runde
    /// im Hintergrund prüft die neue. Ein geprüftes Paket bleibt.
    pub fn quelle_geaendert(&self) {
        let mut s = self.stand();
        s.letzte = None;
        s.angebot = None;
        s.naechste = None;
        drop(s);
        self.merken();
    }

    /// Der Stand für die Seite Einstellungen › Updates. Nie mit dem Passwort.
    pub fn stand_json(&self, e: &Einstellung) -> Value {
        let s = self.stand();
        let system = eigenes_system();
        let update = s.angebot.as_ref().filter(|a| a.adresse == e.quelle()).map(|a| {
            let m = &a.manifest;
            let datei = system.and_then(|sys| m.dateien.get(sys));
            json!({
                "fassung": m.fassung,
                "datum": m.datum,
                "neuerungen": m.neuerungen,
                "datei": datei.map(|d| &d.datei),
                "groesse": datei.map(|d| d.groesse),
            })
        });
        // Ein Paket, dessen Angaben nicht (mehr) zur Signatur passen, zeigt die Seite nicht; vor
        // dem Installieren löscht die Werkstatt es.
        let paket = s.paket.as_ref().and_then(|p| self.geprueft(p).map(|(fassung, d)| (p, fassung, d))).map(|(p, fassung, d)| {
            json!({ "fassung": fassung, "datei": d.datei, "groesse": d.groesse, "zeit": p.zeit, "ort": self.wurzel.join(ORDNER).join(&d.datei).display().to_string() })
        });
        json!({
            "fassung": FASSUNG,
            "system": system,
            "adresse": e.adresse,
            "benutzer": e.benutzer,
            "passwort": e.passwort,
            "vonSelbst": !e.nur_von_hand,
            "laeuft": s.laeuft,
            "letzte": s.letzte,
            "update": update,
            "paket": paket,
            // Unter Windows und Linux installiert Publisher auf einen Klick, sonst der Betreiber selbst.
            "installieren": if installiert_selbst() { "starten" } else { "von_hand" },
        })
    }

    /// Schreibt `updates.json`; ein Fehler steht nur im Programmprotokoll.
    fn merken(&self) {
        let s = self.stand();
        let g = Gemerkt { format: 1, pruefung: s.letzte.clone(), paket: s.paket.clone() };
        drop(s);
        let r = serde_json::to_vec_pretty(&g).map_err(std::io::Error::other).and_then(|mut text| {
            text.push(b'\n');
            crate::betrieb::sicherung::atomar_schreiben(&self.wurzel, ERGEBNIS, &text)
        });
        if let Err(f) = r {
            tracing::warn!("Updates: {ERGEBNIS} nicht geschrieben: {f}");
        }
    }

    /// Prüft die Quelle aus `e` und merkt das Ergebnis (auch eine Ablehnung). `Err` nur, wenn schon
    /// etwas läuft.
    pub async fn pruefen(&self, e: &Einstellung, werkstatt: Option<Uuid>) -> Ergebnis<Pruefung> {
        let Ok(_arbeit) = self.arbeit.try_lock() else { return Err(beschaeftigt()) };
        let laeuft = self.laeuft("pruefen");
        let r = self.abfragen(e.quelle(), e, werkstatt).await;
        drop(laeuft);
        let zeit = Zeitpunkt::jetzt();
        let (p, angebot) = match r {
            Ok(a) => {
                let m = &a.manifest;
                let f = m.fassung.clone();
                if neuer(&f) {
                    let ohne_datei = eigenes_system().is_none_or(|s| !m.dateien.contains_key(s));
                    let text = if ohne_datei {
                        format!("Publisher {f} ist da, aber ohne Paket für dieses System. Installiere es von Hand, sobald es eines gibt.")
                    } else {
                        format!("Publisher {f} ist da.")
                    };
                    (Pruefung { zeit: zeit.rfc3339_millis(), ergebnis: "update".into(), grund: None, text, fassung: Some(f) }, Some(a))
                } else {
                    let text = match Fassung::lesen(&f).map(|x| x.cmp(&laufend())) {
                        Some(Ordering::Less) => format!("Publisher ist aktuell ({FASSUNG}). Die Quelle nennt die ältere Fassung {f}; zurück geht es nie."),
                        _ => format!("Publisher ist aktuell ({FASSUNG})."),
                    };
                    (Pruefung { zeit: zeit.rfc3339_millis(), ergebnis: "aktuell".into(), grund: None, text, fassung: Some(f) }, None)
                }
            }
            Err(a) => {
                tracing::warn!("Updates: Prüfung abgelehnt ({}): {}", a.grund, a.text);
                (Pruefung { zeit: zeit.rfc3339_millis(), ergebnis: "fehler".into(), grund: Some(a.grund.into()), text: a.text, fassung: None }, None)
            }
        };
        let ohne_netz = matches!(p.grund.as_deref(), Some("verbindung" | "zeit"));
        {
            let mut s = self.stand();
            s.letzte = Some(p.clone());
            s.angebot = angebot;
            s.naechste = Some(zeit.unix_sekunden() + if ohne_netz { OHNE_NETZ_SEKUNDEN } else { RHYTHMUS_SEKUNDEN });
        }
        self.merken();
        tracing::info!("Updates: geprüft, {}", p.text);
        Ok(p)
    }

    /// Holt Signatur und Manifest, prüft die Signatur und liest dann das Manifest.
    async fn abfragen(&self, adresse: &str, e: &Einstellung, werkstatt: Option<Uuid>) -> Result<Angebot, Ablehnung> {
        let anmeldung = self.anmeldung(e, werkstatt).await?;
        let (schluessel, test) = self.vertrauen.read().unwrap_or_else(PoisonError::into_inner).clone();
        let netz = Netz::neu(adresse, test.as_ref())?;
        let sig = netz.holen(&format!("{adresse}/{SIGNATUR}"), anmeldung.as_ref(), SIGNATUR_LAENGE as u64, ANFRAGE, "Die Signatur").await?;
        let sig = lesen_bis(sig, SIGNATUR_LAENGE as u64, "Die Signatur").await?;
        if sig.len() != SIGNATUR_LAENGE {
            return Err(signatur_falsch());
        }
        let roh = netz.holen(&format!("{adresse}/{MANIFEST}"), anmeldung.as_ref(), MANIFEST_MAX, ANFRAGE, "Das Manifest").await?;
        let roh = lesen_bis(roh, MANIFEST_MAX, "Das Manifest").await?;
        if !schluessel.pruefen(&roh, &sig) {
            return Err(signatur_falsch());
        }
        let manifest = Manifest::lesen(&roh)?;
        Ok(Angebot { adresse: adresse.to_string(), manifest, roh, signatur: sig })
    }

    /// Benutzer und Passwort der Quelle; das Passwort aus dem Schlüsselbund.
    async fn anmeldung(&self, e: &Einstellung, werkstatt: Option<Uuid>) -> Result<Option<Anmeldung>, Ablehnung> {
        let Some(benutzer) = e.benutzer.clone() else { return Ok(None) };
        if !e.passwort {
            return Ok(Some(Anmeldung { benutzer, passwort: None }));
        }
        let fehlt = || ablehnung("passwort_fehlt", "Das Passwort für die Quelle der Updates fehlt im Schlüsselbund. Trag es neu ein.");
        let id = werkstatt.ok_or_else(fehlt)?;
        match self.schluesselbund.lesen(id, PASSWORT).await {
            Ok(Some(p)) if std::str::from_utf8(&p).is_ok() => Ok(Some(Anmeldung { benutzer, passwort: Some(p) })),
            Ok(_) => Err(fehlt()),
            Err(_) => Err(ablehnung("schluesselbund", "Der Schlüsselbund des Systems ist nicht erreichbar oder gesperrt; ohne das Passwort fragt Publisher die Quelle nicht. Entsperre ihn und prüfe noch einmal.")),
        }
    }

    /// Lädt das Paket des eigenen Systems aus dem Update der letzten Prüfung (nur auf Knopfdruck).
    pub async fn laden(&self, e: &Einstellung, werkstatt: Option<Uuid>) -> Ergebnis<Paket> {
        let Ok(_arbeit) = self.arbeit.try_lock() else { return Err(beschaeftigt()) };
        let angebot = self.stand().angebot.clone();
        let Some(Angebot { adresse, manifest: m, roh, signatur }) = angebot.filter(|a| a.adresse == e.quelle()) else {
            return Err(Fehler::neu(StatusCode::CONFLICT, "kein_update", "Es gibt kein geprüftes Update zum Laden. Prüfe zuerst, ob es eines gibt."));
        };
        let Some(eintrag) = eigenes_system().and_then(|s| m.dateien.get(s)).cloned() else {
            return Err(Fehler::neu(StatusCode::CONFLICT, "kein_paket", "Dieses Update hat kein Paket für dieses System."));
        };
        let _laeuft = self.laeuft("laden");
        let anmeldung = self.anmeldung(e, werkstatt).await?;
        let (_, test) = self.vertrauen.read().unwrap_or_else(PoisonError::into_inner).clone();
        let netz = Netz::neu(&adresse, test.as_ref())?;
        let ordner = self.wurzel.join(ORDNER);
        std::fs::create_dir_all(&ordner)?;
        // Der Ordner selbst darf keine Verknüpfung sein: Sonst schriebe die Werkstatt anderswohin.
        if !std::fs::symlink_metadata(&ordner)?.is_dir() {
            return Err(Fehler::intern("Der Ordner „updates“ von Publisher ist keine gewöhnliche Ablage."));
        }
        let antwort = netz.holen(&paketadresse(&adresse, &m.fassung, &eintrag.datei), anmeldung.as_ref(), eintrag.groesse, LADEN, "Das Paket").await?;
        let vorlaeufig = ordner.join(format!(".laden-{}.tmp", &Uuid::new_v4().simple().to_string()[..12]));
        let r = schreiben(antwort, &vorlaeufig, &eintrag).await;
        if let Err(a) = r {
            if let Err(f) = std::fs::remove_file(&vorlaeufig) {
                if f.kind() != std::io::ErrorKind::NotFound {
                    tracing::error!("Updates: vorläufige Datei nicht gelöscht: {f}");
                }
            }
            tracing::warn!("Updates: Laden abgelehnt ({}): {}", a.grund, a.text);
            return Err(a.into());
        }
        std::fs::rename(&vorlaeufig, ordner.join(&eintrag.datei))?;
        aufraeumen(&ordner, Some(&eintrag.datei));
        let b64 = base64::engine::general_purpose::STANDARD;
        let p = Paket {
            fassung: m.fassung.clone(),
            datei: eintrag.datei.clone(),
            groesse: eintrag.groesse,
            sha256: eintrag.sha256.clone(),
            zeit: Zeitpunkt::jetzt().rfc3339_millis(),
            manifest: b64.encode(&roh),
            signatur: b64.encode(&signatur),
        };
        self.stand().paket = Some(p.clone());
        self.merken();
        tracing::info!("Updates: Publisher {} geladen und geprüft ({})", p.fassung, p.datei);
        Ok(p)
    }

    /// Prüft das geladene Paket noch einmal; unter Windows startet es das Installationsprogramm und
    /// bittet die Hülle, Publisher zu beenden. Unter Linux lässt es die Paketverwaltung installieren
    /// ([`linux`]) und bittet die Hülle dann, Publisher neu zu starten. Unter macOS, und wo Linux das
    /// nicht hergibt, installiert der Betreiber selbst (409 `von_hand`).
    ///
    /// Geprüft wird gegen das signierte Manifest, nicht gegen `updates.json` ([`Paket`]), und über
    /// denselben Zugriff, den die Werkstatt bis nach dem Start des Installationsprogramms offen hält
    /// ([`gesperrt_oeffnen`]). Ebenso hält sie jeden Ordner auf dem Weg dorthin offen, und keiner
    /// darf eine Verknüpfung sein ([`weg_sperren`]): Zwischen Prüfen und Starten kann niemand die
    /// Datei tauschen, auch nicht, indem er einen Ordner auf dem Weg umbiegt.
    pub async fn installieren(&self, huelle: Option<Arc<dyn Huelle>>) -> Ergebnis<Value> {
        let Ok(_arbeit) = self.arbeit.try_lock() else { return Err(beschaeftigt()) };
        let Some(p) = self.stand().paket.clone() else {
            return Err(Fehler::neu(StatusCode::CONFLICT, "kein_paket", "Es liegt kein geprüftes Paket bereit. Lade das Update zuerst."));
        };
        let weg = weg_sperren(&self.wurzel.join(ORDNER)).map_err(|f| {
            tracing::warn!("Updates: Weg zum Paket nicht gesichert: {f}");
            Fehler::neu(StatusCode::CONFLICT, "weg", "Der Weg zum Ordner „updates“ von Publisher führt über eine Verknüpfung, oder ein anderes Programm hält einen Ordner darauf zum Umbenennen offen. Von dort startet Publisher nichts. Starte das Installationsprogramm selbst; es liegt im Ordner „updates“ von Publisher.")
        })?;
        let geprueft = match self.geprueft(&p) {
            Some((fassung, e)) => {
                let pfad = self.wurzel.join(ORDNER).join(&e.datei);
                match gesperrt_pruefen(&pfad, &e).await {
                    Ok(Some(datei)) => Some((fassung, pfad, datei)),
                    Ok(None) => None,
                    Err(f) => {
                        tracing::warn!("Updates: Paket nicht lesbar: {f}");
                        None
                    }
                }
            }
            None => {
                tracing::warn!("Updates: Die Angaben zum geladenen Paket passen nicht zur Signatur.");
                None
            }
        };
        let Some((fassung, pfad, datei)) = geprueft else {
            // Nur einen Namen, der nie aus `updates/` hinausführt.
            if dateiname_gueltig(&p.datei) {
                if let Err(f) = std::fs::remove_file(self.wurzel.join(ORDNER).join(&p.datei)) {
                    if f.kind() != std::io::ErrorKind::NotFound {
                        tracing::error!("Updates: verändertes Paket nicht gelöscht: {f}");
                    }
                }
            }
            self.stand().paket = None;
            self.merken();
            return Err(Fehler::neu(StatusCode::CONFLICT, "pruefsumme", "Das geladene Paket fehlt oder hat sich seit dem Laden verändert. Publisher hat es gelöscht und installiert nichts. Lade das Update noch einmal."));
        };
        if !installiert_selbst() {
            return Err(Fehler::neu(StatusCode::CONFLICT, "von_hand", format!("Unter diesem System installierst du das geprüfte Paket selbst, wie beim ersten Mal. Es liegt hier: {}", pfad.display())));
        }
        let Some(huelle) = huelle else {
            return Err(Fehler::neu(StatusCode::CONFLICT, "ohne_fenster", "Installieren geht nur im Programmfenster von Publisher."));
        };
        self.ausfuehren(&p, fassung, &pfad, datei, weg, huelle).await
    }

    /// Linux: Die Paketverwaltung installiert das geprüfte Paket ([`linux`]), danach startet Publisher neu.
    #[cfg(target_os = "linux")]
    async fn ausfuehren(&self, p: &Paket, fassung: String, _pfad: &Path, datei: std::fs::File, _weg: Vec<std::fs::File>, huelle: Arc<dyn Huelle>) -> Ergebnis<Value> {
        let _laeuft = self.laeuft("installieren");
        let b64 = base64::engine::general_purpose::STANDARD;
        let lesen = |s: &str| b64.decode(s).map_err(|_| Fehler::intern("Die Angaben zum geladenen Paket sind nicht lesbar."));
        linux::einspielen_lassen(datei, lesen(&p.manifest)?, lesen(&p.signatur)?).await?;
        tracing::info!("Updates: {fassung} ist installiert; Publisher startet neu");
        // Kurz warten, damit die Antwort die Oberfläche noch erreicht.
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(1)).await;
            huelle.neu_starten();
        });
        Ok(json!({ "gestartet": true, "fassung": fassung }))
    }

    /// Windows: das Installationsprogramm starten und Publisher beenden. (Unter macOS kommt es nie so weit.)
    #[cfg(not(target_os = "linux"))]
    async fn ausfuehren(&self, _p: &Paket, fassung: String, pfad: &Path, datei: std::fs::File, weg: Vec<std::fs::File>, huelle: Arc<dyn Huelle>) -> Ergebnis<Value> {
        let datei = installationsprogramm_starten(pfad, datei).await.map_err(|f| {
            tracing::error!("Updates: Installationsprogramm nicht gestartet: {f}");
            Fehler::intern("Das Installationsprogramm wurde nicht gestartet. Hast du die Frage von Windows abgelehnt? Dann versuche es noch einmal. Sonst starte es selbst; es liegt im Ordner „updates“ von Publisher.")
        })?;
        tracing::info!("Updates: Installationsprogramm für {fassung} gestartet; Publisher beendet sich");
        // Kurz warten, damit die Antwort die Oberfläche noch erreicht. Die Datei bleibt gesperrt,
        // bis Publisher beendet ist (höchstens eine Minute): Das Installationsprogramm liest nach dem
        // Start noch einmal aus seiner eigenen Datei.
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(1)).await;
            huelle.beenden();
            tokio::time::sleep(Duration::from_secs(60)).await;
            drop(datei);
            drop(weg);
        });
        Ok(json!({ "gestartet": true, "fassung": fassung }))
    }
}

/// Installiert Publisher hier auf einen Klick, oder nennt es nur, wie es geht?
fn installiert_selbst() -> bool {
    #[cfg(target_os = "linux")]
    return linux::moeglich();
    #[cfg(not(target_os = "linux"))]
    cfg!(windows)
}

/// Der Ordner `System32`, wie Windows selbst ihn nennt ([`crate::system::systemordner`]).
#[cfg(windows)]
fn systemordner() -> std::io::Result<PathBuf> { crate::system::systemordner() }

/// Außerhalb von Windows startet Publisher kein Installationsprogramm mit PowerShell.
#[cfg(not(any(windows, target_os = "linux")))]
fn systemordner() -> std::io::Result<PathBuf> { Err(std::io::Error::other("nur unter Windows")) }

/// Startet das Installationsprogramm, solange `datei` es gesperrt hält, und gibt die Sperre zurück.
///
/// Verlangt es Rechte des Systems, startet Windows es nicht direkt (Fehler 740). Dann fragt
/// PowerShell mit `Start-Process -Verb RunAs`: Das zeigt die Frage der Benutzerkontensteuerung und
/// endet erst, wenn das Programm läuft oder der Betreiber abgelehnt hat. Der Explorer, den die
/// Werkstatt früher nahm, startet dagegen irgendwann später und ohne Rückmeldung; bis dahin wäre
/// die Sperre womöglich schon fort.
#[cfg(not(target_os = "linux"))]
async fn installationsprogramm_starten(pfad: &Path, datei: std::fs::File) -> std::io::Result<std::fs::File> {
    let pfad = pfad.to_path_buf();
    tokio::task::spawn_blocking(move || {
        match std::process::Command::new(&pfad).spawn() {
            Ok(_) => return Ok(datei),
            Err(f) if f.raw_os_error() == Some(740) => {}
            Err(f) => return Err(f),
        }
        let (Some(ordner), Some(name)) = (pfad.parent(), pfad.file_name()) else { return Err(std::io::Error::other("kein Dateiname")) };
        // Den Ordner `System32` nennt Windows selbst, nicht die Umgebungsvariable `SystemRoot`, die
        // Publisher von dem erbt, der es startet (docs/SICHERHEIT.md 12).
        let mut c = std::process::Command::new(systemordner()?.join(r"WindowsPowerShell\v1.0\powershell.exe"));
        // Der Pfad geht als Umgebungsvariable hinein, nie als Teil des Befehls; relativ zum Ordner
        // `updates`, weil `Start-Process` Platzhalter wie `[` im Pfad auswertet und der Dateiname
        // keine enthalten kann ([`dateiname_gueltig`]).
        c.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", "try { Start-Process -FilePath $env:PUBLISHER_INSTALLATIONSPROGRAMM -Verb RunAs -ErrorAction Stop; exit 0 } catch { exit 1 }"])
            .current_dir(ordner)
            .env("PUBLISHER_INSTALLATIONSPROGRAMM", Path::new(".").join(name))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: kein Konsolenfenster, das kurz aufblitzt.
            c.creation_flags(0x0800_0000);
        }
        let status = c.status()?;
        if status.success() {
            Ok(datei)
        } else {
            Err(std::io::Error::other(format!("Start-Process endete mit {status}")))
        }
    })
    .await
    .map_err(std::io::Error::other)?
}

/// Hält jeden Ordner auf dem Weg zu `ordner` offen (unterhalb des Laufwerks), so dass ihn niemand
/// umbenennen, löschen oder durch eine Verknüpfung ersetzen kann, solange die Werkstatt die
/// Zugriffe hält; ein Ordner, der schon eine Verknüpfung (Reparse Point, etwa eine Junction) ist,
/// macht den Weg ungültig.
///
/// Das Installationsprogramm startet Windows über seinen Pfad, nicht über den gesperrten Zugriff
/// auf die Datei. Bog jemand zwischen Prüfen und Starten einen Ordner auf dem Weg um (die
/// Nachprüfung N-1 in docs/SICHERHEIT-1.0.0.md), startete sonst eine andere Datei als die geprüfte.
/// Die Zugriffe verlangen Durchqueren und Attribute; geteilt wird Lesen und Schreiben, nicht
/// Löschen (dazu gehört Umbenennen). Ein nicht leerer Ordner lässt sich nicht in eine Verknüpfung
/// verwandeln, und auf dem Weg liegt stets der nächste.
#[cfg(windows)]
fn weg_sperren(ordner: &Path) -> std::io::Result<Vec<std::fs::File>> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::path::Component;
    const FILE_TRAVERSE: u32 = 0x0000_0020;
    const FILE_READ_ATTRIBUTES: u32 = 0x0000_0080;
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
    if !ordner.is_absolute() {
        return Err(std::io::Error::other("kein vollständiger Pfad"));
    }
    let mut weg = PathBuf::new();
    let mut offen = Vec::new();
    for teil in ordner.components() {
        weg.push(teil);
        match teil {
            // Laufwerk und Freigabe lassen sich nicht umbenennen.
            Component::Prefix(_) | Component::RootDir => continue,
            Component::Normal(_) => {}
            Component::CurDir | Component::ParentDir => return Err(std::io::Error::other("Pfad mit „.“ oder „..“")),
        }
        let d = std::fs::OpenOptions::new()
            .access_mode(FILE_TRAVERSE | FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&weg)?;
        let m = d.metadata()?;
        if !m.is_dir() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(std::io::Error::other(format!("{} ist kein gewöhnlicher Ordner", weg.display())));
        }
        offen.push(d);
    }
    Ok(offen)
}

/// Unter macOS und Linux startet die Werkstatt keine Datei über ihren Pfad ([`Updates::installieren`]);
/// den Weg prüft dort [`gesperrt_oeffnen`] nur an der Datei selbst.
#[cfg(not(windows))]
fn weg_sperren(_ordner: &Path) -> std::io::Result<Vec<std::fs::File>> {
    Ok(Vec::new())
}

/// Öffnet das Paket so, dass es niemand ändern kann, solange die Datei offen ist.
///
/// Unter Windows teilt die Werkstatt den Zugriff nur zum Lesen: Schreiben, Umbenennen und Löschen
/// scheitern dann für alle anderen. Eine Verknüpfung (Reparse Point) öffnet sie als solche, statt
/// ihr zu folgen, und lehnt sie ab.
#[cfg(windows)]
fn gesperrt_oeffnen(pfad: &Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
    let f = std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(pfad)?;
    let m = f.metadata()?;
    if !m.is_file() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(std::io::Error::other("keine gewöhnliche Datei"));
    }
    Ok(f)
}

/// Unter macOS und Linux prüft sie nur, dass sie eine gewöhnliche Datei liest und keine Verknüpfung
/// (dieselbe Datei vor und nach dem Öffnen). Unter Linux prüft der Aufruf mit Rechten des Systems das
/// Paket noch einmal (`linux::einspielen`).
#[cfg(not(windows))]
fn gesperrt_oeffnen(pfad: &Path) -> std::io::Result<std::fs::File> {
    let vorher = std::fs::symlink_metadata(pfad)?;
    if !vorher.is_file() {
        return Err(std::io::Error::other("keine gewöhnliche Datei"));
    }
    let f = std::fs::File::open(pfad)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let m = f.metadata()?;
        if (m.dev(), m.ino()) != (vorher.dev(), vorher.ino()) {
            return Err(std::io::Error::other("die Datei wurde beim Öffnen getauscht"));
        }
    }
    Ok(f)
}

/// Öffnet das Paket gesperrt und rechnet Länge und SHA-256 über genau diesen Zugriff. `Some` mit
/// der offenen Datei, wenn beides zum Eintrag des signierten Manifests passt.
async fn gesperrt_pruefen(pfad: &Path, e: &Eintrag) -> std::io::Result<Option<std::fs::File>> {
    let pfad = pfad.to_path_buf();
    let (groesse, sha256) = (e.groesse, e.sha256.clone());
    tokio::task::spawn_blocking(move || {
        use std::io::Read;
        let f = gesperrt_oeffnen(&pfad)?;
        let mut h = Sha256::new();
        let mut puffer = vec![0u8; 64 * 1024];
        let mut n = 0u64;
        loop {
            let k = (&f).read(&mut puffer)?;
            if k == 0 {
                break;
            }
            h.update(&puffer[..k]);
            n += k as u64;
            if n > groesse {
                return Ok(None);
            }
        }
        Ok((n == groesse && hex::encode(h.finalize()) == sha256).then_some(f))
    })
    .await
    .map_err(std::io::Error::other)?
}

/// Entfernt in `ordner` alles außer `behalten`: Dateien und Verknüpfungen (nie deren Ziel).
/// Unterordner bleiben; die legt die Werkstatt nie an.
fn aufraeumen(ordner: &Path, behalten: Option<&str>) {
    let Ok(eintraege) = std::fs::read_dir(ordner) else { return };
    for e in eintraege.flatten() {
        if behalten.is_some_and(|b| e.file_name().to_str() == Some(b)) {
            continue;
        }
        match e.file_type() {
            Ok(t) if t.is_dir() => tracing::warn!("Updates: unerwarteter Ordner in {ORDNER}/ bleibt: {}", e.path().display()),
            Ok(_) => {
                if let Err(f) = std::fs::remove_file(e.path()) {
                    tracing::warn!("Updates: {} nicht entfernt: {f}", e.path().display());
                }
            }
            Err(_) => {}
        }
    }
}

// ------------------------------------------------------------ Netz

/// Benutzer und Passwort für HTTP Basic.
struct Anmeldung {
    benutzer: String,
    passwort: Option<Zeroizing<Vec<u8>>>,
}

/// Fragt die Quelle der Updates.
struct Netz {
    client: reqwest::Client,
    /// Die Quelle ab Werk: Meldungen raten dann nicht, eine Adresse oder Anmeldung zu prüfen.
    github: bool,
}

/// Dieselbe Herkunft: HTTPS, derselbe Rechner, derselbe Port.
fn gleicher_rechner(a: &reqwest::Url, b: &reqwest::Url) -> bool {
    b.scheme() == "https" && a.host_str() == b.host_str() && a.port_or_known_default() == b.port_or_known_default()
}

/// Darf eine Anfrage an die Quelle `adresse` (als URL: `start`) auf `ziel` weitergehen? Auf denselben
/// Rechner immer; auf einen anderen nur von [`QUELLE`] zu GitHubs Download-Servern, über HTTPS auf dem
/// üblichen Anschluss.
fn folgen(adresse: &str, start: &reqwest::Url, ziel: &reqwest::Url) -> bool {
    let download = ziel.scheme() == "https" && ziel.port_or_known_default() == Some(443) && ziel.host_str().is_some_and(|h| GITHUB_DOWNLOADS.contains(&h));
    gleicher_rechner(start, ziel) || (adresse == QUELLE && download)
}

/// Wo ein Paket liegt: neben dem Manifest. Bei GitHub im Release seiner Fassung, denn „latest“ kann seit
/// der Prüfung schon die nächste sein.
fn paketadresse(adresse: &str, fassung: &str, datei: &str) -> String {
    if adresse == QUELLE { format!("{RELEASES}/download/v{fassung}/{datei}") } else { format!("{adresse}/{datei}") }
}

impl Netz {
    fn neu(adresse: &str, test: Option<&Testnetz>) -> Result<Netz, Ablehnung> {
        pruefung::rustls_einrichten();
        let intern = |t: String| ablehnung("intern", t);
        let start = reqwest::Url::parse(adresse).map_err(|_| intern("Die Adresse der Updates ist ungültig.".into()))?;
        let host = start.host_str().unwrap_or_default().to_string();
        let quelle = adresse.to_string();
        let mut b = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::custom(move |v| if folgen(&quelle, &start, v.url()) && v.previous().len() <= WEITERLEITUNGEN { v.follow() } else { v.stop() }))
            .https_only(true)
            .connect_timeout(VERBINDEN)
            .read_timeout(LESEN)
            .user_agent(concat!("SlowAutomaticsPublisher/", env!("CARGO_PKG_VERSION"), " (Updates)"))
            .no_proxy();
        if let Some(t) = test {
            let ca = reqwest::Certificate::from_der(&t.ca_der).map_err(|e| intern(format!("Test-CA: {e}")))?;
            // Ein Anschluss in der Adresse geht vor; `https_port` gilt für GitHub, das keinen nennt.
            b = [host.as_str()].iter().chain(&GITHUB_DOWNLOADS).fold(b.tls_certs_only([ca]), |b, h| b.resolve(h, std::net::SocketAddr::new(t.ip, t.https_port)));
        }
        let client = b.build().map_err(|e| intern(format!("HTTPS lässt sich nicht einrichten: {e}")))?;
        Ok(Netz { client, github: adresse == QUELLE })
    }

    /// Fragt `url` und prüft Status und angekündigte Länge; den Körper liest der Aufrufer.
    async fn holen(&self, url: &str, anmeldung: Option<&Anmeldung>, grenze: u64, frist: Duration, was: &str) -> Result<reqwest::Response, Ablehnung> {
        let mut a = self.client.get(url).timeout(frist);
        if let Some(m) = anmeldung {
            a = a.basic_auth(&m.benutzer, m.passwort.as_ref().and_then(|p| std::str::from_utf8(p).ok()));
        }
        let r = a.send().await.map_err(netzfehler)?;
        let status = r.status().as_u16();
        let name = url.rsplit('/').next().unwrap_or_default();
        match status {
            200 => {}
            300..=399 if self.github => return Err(ablehnung("weiterleitung", "GitHub leitet auf einen Rechner weiter, den Publisher nicht kennt. Dem folgt es nicht und hat nichts geladen.")),
            300..=399 => {
                // Hier kommt nur an, was die Regel der Weiterleitungen nicht verfolgt hat.
                let wohin = r.headers().get(reqwest::header::LOCATION).and_then(|l| l.to_str().ok()).and_then(|l| r.url().join(l).ok());
                let text = match &wohin {
                    Some(u) if gleicher_rechner(r.url(), u) => "Die Quelle leitet zu oft weiter. Prüfe die Adresse.".to_string(),
                    Some(u) if u.scheme() != "https" => "Die Quelle leitet auf eine Adresse ohne HTTPS weiter. Dem folgt Publisher nicht; prüfe die Adresse.".to_string(),
                    _ => {
                        let rechner = wohin.as_ref().and_then(|u| u.host_str()).map(|h| format!(" ({})", kurz(h, 80))).unwrap_or_default();
                        format!("Die Quelle leitet auf einen anderen Rechner weiter{rechner}. Dem folgt Publisher nicht; trag die Adresse ein, unter der die Updates wirklich liegen.")
                    }
                };
                return Err(ablehnung("weiterleitung", text));
            }
            404 | 410 if self.github => return Err(ablehnung("nicht_gefunden", format!("Bei GitHub liegt gerade keine veröffentlichte Fassung von Publisher ({name} fehlt). Publisher versucht es beim nächsten Mal wieder."))),
            s if self.github => return Err(ablehnung("status", format!("GitHub antwortet auf {name} mit dem Status {s}. Publisher versucht es beim nächsten Mal wieder."))),
            401 | 403 if anmeldung.is_some() => return Err(ablehnung("anmeldung", "Die Quelle lehnt die Anmeldung ab. Prüfe Benutzer und Passwort.")),
            401 | 403 => return Err(ablehnung("anmeldung", "Die Quelle verlangt eine Anmeldung. Trag Benutzer und Passwort ein.")),
            404 | 410 => return Err(ablehnung("nicht_gefunden", format!("Unter dieser Adresse liegt kein Update ({name} fehlt). Prüfe die Adresse."))),
            s => return Err(ablehnung("status", format!("Die Quelle antwortet auf {name} mit dem Status {s}. Publisher versucht es beim nächsten Mal wieder."))),
        }
        if r.content_length().is_some_and(|n| n > grenze) {
            return Err(zu_gross(was, grenze));
        }
        Ok(r)
    }
}

fn zu_gross(was: &str, grenze: u64) -> Ablehnung {
    let wie = if grenze == MANIFEST_MAX {
        "höchstens 64 KiB".to_string()
    } else if grenze == SIGNATUR_LAENGE as u64 {
        "genau 64 Bytes".to_string()
    } else {
        format!("laut Manifest {grenze} Bytes")
    };
    ablehnung("zu_gross", format!("{was} ist größer als erlaubt ({wie}). Publisher hat abgebrochen und nichts übernommen."))
}

fn netzfehler(e: reqwest::Error) -> Ablehnung {
    if e.is_timeout() {
        return ablehnung("zeit", "Die Quelle der Updates hat nicht rechtzeitig geantwortet. Publisher versucht es beim nächsten Mal wieder.");
    }
    if let Some(t) = pruefung::zertifikat_fehler(&e) {
        return ablehnung("zertifikat", format!("Das Zertifikat der Quelle ist nicht gültig ({}). Publisher hat nichts geladen.", kurz(&t, 200)));
    }
    ablehnung("verbindung", "Die Quelle der Updates ist nicht erreichbar. Prüfe die Verbindung ins Internet und bei einer eigenen Quelle die Adresse.")
}

/// Liest den Körper, höchstens `grenze` Bytes; mehr bricht ab, ohne weiterzulesen.
async fn lesen_bis(mut r: reqwest::Response, grenze: u64, was: &str) -> Result<Vec<u8>, Ablehnung> {
    let mut v = Vec::new();
    while let Some(c) = r.chunk().await.map_err(netzfehler)? {
        if v.len() as u64 + c.len() as u64 > grenze {
            return Err(zu_gross(was, grenze));
        }
        v.extend_from_slice(&c);
    }
    Ok(v)
}

/// Schreibt das Paket in die vorläufige Datei, höchstens `e.groesse` Bytes, und rechnet dabei die
/// Prüfsumme. Stimmen Länge oder Prüfsumme nicht, ist das ein Fehler (der Aufrufer löscht).
async fn schreiben(mut r: reqwest::Response, ziel: &Path, e: &Eintrag) -> Result<(), Ablehnung> {
    let platte = |f: std::io::Error| {
        tracing::error!("Updates: Schreiben des Pakets: {f}");
        ablehnung("intern", "Das Paket ließ sich nicht auf die Platte schreiben. Ist sie voll?")
    };
    let mut o = tokio::fs::OpenOptions::new();
    o.write(true).create_new(true);
    let mut f = o.open(ziel).await.map_err(platte)?;
    let mut h = Sha256::new();
    let mut n = 0u64;
    while let Some(c) = r.chunk().await.map_err(netzfehler)? {
        if n + c.len() as u64 > e.groesse {
            return Err(zu_gross("Das Paket", e.groesse));
        }
        h.update(&c);
        f.write_all(&c).await.map_err(platte)?;
        n += c.len() as u64;
    }
    f.sync_all().await.map_err(platte)?;
    drop(f);
    if n != e.groesse || hex::encode(h.finalize()) != e.sha256 {
        return Err(ablehnung("pruefsumme", "Die geladene Datei passt nicht zur Prüfsumme im signierten Manifest. Publisher hat sie gelöscht: nicht installieren. Versuche es später noch einmal."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    const TEST_PUB: &str = include_str!("../vertrauen/test/paketschluessel-test.pub");

    #[test]
    fn eingebauter_schluessel() {
        let e = Pruefschluessel::eingebaut();
        let t = Pruefschluessel::aus_pem(TEST_PUB).unwrap();
        assert_ne!(e, t, "der Testschlüssel ist nie der eingebaute");
        // Auch mit Zeilenenden von Windows.
        assert_eq!(Pruefschluessel::aus_pem(&EINGEBAUT.replace('\n', "\r\n")).unwrap(), e);
    }

    #[test]
    fn pem_streng() {
        let k = SigningKey::from_bytes(&[5; 32]);
        let der = [&SPKI_ED25519[..], k.verifying_key().as_bytes()].concat();
        let b64 = base64::engine::general_purpose::STANDARD.encode(&der);
        let pem = |innen: &str| format!("-----BEGIN PUBLIC KEY-----\n{innen}\n-----END PUBLIC KEY-----\n");
        let gut = pem(&b64);
        let p = Pruefschluessel::aus_pem(&gut).unwrap();
        let sig = k.sign(b"x").to_bytes();
        assert!(p.pruefen(b"x", &sig));
        assert!(!p.pruefen(b"y", &sig));
        assert!(!p.pruefen(b"x", &sig[..63]), "Signatur zu kurz");
        assert!(Pruefschluessel::aus_pem(&format!("# Kommentar\n\n{gut}\n\n")).is_ok());

        let mut falsche_oid = der.clone();
        falsche_oid[8] = 0x71; // 1.3.101.113 ist Ed448
        let mit_param = [&[0x30, 0x2c, 0x30, 0x07, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x05, 0x00, 0x03, 0x21, 0x00][..], k.verifying_key().as_bytes()].concat();
        let kurz = [&SPKI_ED25519[..], &k.verifying_key().as_bytes()[..31]].concat();
        let lang = [&der[..], &[0]].concat();
        // Ein Punkt kleiner Ordnung (die Identität) ist kein Schlüssel.
        let schwach = [&SPKI_ED25519[..], &[1u8; 1][..], &[0u8; 31][..]].concat();
        let b = |d: &[u8]| base64::engine::general_purpose::STANDARD.encode(d);
        // Gesetzte Bits nach dem Ende der Daten: kein kanonisches Base64. 44 Bytes enden auf ein
        // Zeichen und „=“; von diesem Zeichen bleiben die zwei unteren Bits ungenutzt (0).
        const ZEICHEN: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let (vorne, letztes) = b64.strip_suffix('=').expect("44 Bytes enden auf „=“").split_at(b64.len() - 2);
        let i = ZEICHEN.find(letztes).expect("Base64");
        assert_eq!(i % 4, 0, "kanonisch kodiert");
        let nicht_kanonisch = format!("{vorne}{}=", &ZEICHEN[i + 1..i + 2]);
        let schlecht = [
            String::new(),
            "kein PEM".into(),
            format!("Text davor\n{gut}"),
            format!("{gut}Text danach\n"),
            format!("{gut}{gut}"),
            gut.replace("-----END PUBLIC KEY-----\n", ""),
            gut.replace("PUBLIC KEY", "PRIVATE KEY"),
            pem(&format!("{b64} ")),
            pem(&b64.replace('=', "")),
            pem(&nicht_kanonisch),
            pem(&b(&falsche_oid)),
            pem(&b(&mit_param)),
            pem(&b(&kurz)),
            pem(&b(&lang)),
            pem(&b(&schwach)),
            include_str!("../vertrauen/test/paketschluessel-test.key").to_string(),
        ];
        for s in &schlecht {
            assert!(Pruefschluessel::aus_pem(s).is_err(), "angenommen: {s:?}");
        }
    }

    #[test]
    fn semver_vergleich() {
        let f = |s: &str| Fassung::lesen(s).unwrap_or_else(|| panic!("{s}"));
        // Die Reihe aus SemVer 2.0.0, § 11.
        let reihe = ["1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0-beta", "1.0.0-beta.2", "1.0.0-beta.11", "1.0.0-rc.1", "1.0.0", "1.0.1", "1.1.0", "1.10.0", "2.0.0"];
        for w in reihe.windows(2) {
            assert!(f(w[0]) < f(w[1]), "{} < {}", w[0], w[1]);
        }
        assert_eq!(f("1.0.0+bau.5").cmp(&f("1.0.0")), Ordering::Equal, "Bau zählt nicht");
        assert_eq!(f("1.0.0-alpha-1").vorab, vec![Teil::Wort("alpha-1".into())]);
        assert!(f("0.9.99") < f("1.0.0"));
        assert!(f("18446744073709551615.0.0") > f("1.0.0"));
        for s in ["", "1", "1.0", "1.0.0.0", "v1.0.0", "01.0.0", "1.00.0", "1.0.0-", "1.0.0-01", "1.0.0-a..b", "1.0.0+", "1.0.0+a..b", " 1.0.0", "1.0.0 ", "1.0.0-ä", "1.-1.0", "18446744073709551616.0.0", &"1".repeat(65)] {
            assert!(Fassung::lesen(s).is_none(), "angenommen: {s:?}");
        }
    }

    #[test]
    fn laufende_fassung_ist_semver() {
        let l = laufend();
        assert!(!neuer(FASSUNG), "gleich ist nicht neuer");
        assert!(neuer(&format!("{}.{}.{}", l.kern[0], l.kern[1], l.kern[2] + 1)));
        assert!(!neuer("0.29.0") && !neuer("kaputt"));
    }

    fn manifest(f: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut v = json!({
            "format": 1, "produkt": "publisher", "fassung": "1.2.0", "datum": "2027-01-15",
            "neuerungen": { "de": "Kürzer.\nSchneller.", "en": "Shorter.", "it": "übergangen" },
            "dateien": {
                "windows-x86_64": { "datei": "Publisher_1.2.0_x64-setup.exe", "groesse": 10, "sha256": "a".repeat(64) },
                "linux-x86_64-deb": { "datei": "publisher_1.2.0_amd64.deb", "groesse": 10, "sha256": "b".repeat(64), "neu": true },
                "haiku-x86_64": { "datei": "../x" }
            },
            "unbekannt": { "x": 1 }
        });
        f(&mut v);
        serde_json::to_vec(&v).unwrap()
    }

    #[test]
    fn manifest_lesen() {
        let m = Manifest::lesen(&manifest(|_| {})).unwrap();
        assert_eq!((m.fassung.as_str(), m.datum.as_str()), ("1.2.0", "2027-01-15"));
        assert_eq!(m.neuerungen.keys().collect::<Vec<_>>(), ["de", "en"], "unbekannte Sprachen übergangen");
        assert_eq!(m.dateien.keys().collect::<Vec<_>>(), ["linux-x86_64-deb", "windows-x86_64"], "unbekannte Systeme übergangen");
        let grund = |f: fn(&mut Value)| Manifest::lesen(&manifest(f)).unwrap_err().grund;
        assert_eq!(grund(|v| v["format"] = json!(2)), "format");
        assert_eq!(grund(|v| v["format"] = json!("1")), "format");
        assert_eq!(grund(|v| { v.as_object_mut().unwrap().remove("format"); }), "format");
        assert_eq!(grund(|v| v["produkt"] = json!("wordpress")), "produkt");
        assert_eq!(grund(|v| { v.as_object_mut().unwrap().remove("produkt"); }), "produkt");
        for falsch in [
            (|v: &mut Value| v["fassung"] = json!("1.2")) as fn(&mut Value),
            |v| v["datum"] = json!("2027-02-30"),
            |v| v["datum"] = json!("15.01.2027"),
            |v| { v["neuerungen"].as_object_mut().unwrap().remove("de"); },
            |v| v["neuerungen"]["en"] = json!(5),
            |v| v["neuerungen"]["de"] = json!("a\u{0}b"),
            |v| v["dateien"] = json!({}),
            |v| v["dateien"]["windows-x86_64"]["datei"] = json!("../Publisher.exe"),
            |v| v["dateien"]["windows-x86_64"]["datei"] = json!("C:\\Publisher.exe"),
            |v| v["dateien"]["windows-x86_64"]["datei"] = json!("sub/Publisher.exe"),
            |v| v["dateien"]["windows-x86_64"]["datei"] = json!(".Publisher.exe"),
            |v| v["dateien"]["windows-x86_64"]["datei"] = json!("CON.exe"),
            |v| v["dateien"]["windows-x86_64"]["datei"] = json!("Publisher.msi"),
            |v| v["dateien"]["linux-x86_64-deb"]["datei"] = json!("publisher.rpm"),
            |v| v["dateien"]["windows-x86_64"]["groesse"] = json!(0),
            |v| v["dateien"]["windows-x86_64"]["groesse"] = json!(-1),
            |v| v["dateien"]["windows-x86_64"]["sha256"] = json!("A".repeat(64)),
            |v| v["dateien"]["windows-x86_64"]["sha256"] = json!("a".repeat(63)),
        ] {
            assert_eq!(Manifest::lesen(&manifest(falsch)).unwrap_err().grund, "manifest");
        }
        assert_eq!(Manifest::lesen(b"[1]").unwrap_err().grund, "manifest");
        assert_eq!(Manifest::lesen(b"\xff").unwrap_err().grund, "manifest");
    }

    #[test]
    fn dateinamen() {
        for gut in ["Publisher_1.2.0_x64-setup.exe", "publisher_1.2.0_amd64.deb", "publisher-1.2.0-1.x86_64.rpm", "a+b.dmg", "com10.exe"] {
            assert!(dateiname_gueltig(gut), "{gut}");
        }
        for schlecht in ["", ".", "..", "../a.exe", "a/b.exe", "a\\b.exe", "C:a.exe", ".a.exe", "a b.exe", "ä.exe", "nul.exe", "LPT1.exe", "Aux", &"a".repeat(201)] {
            assert!(!dateiname_gueltig(schlecht), "{schlecht}");
        }
    }

    #[test]
    fn systeme() {
        assert_eq!(paketart_aus_os_release("NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\n"), Some("linux-x86_64-deb"));
        assert_eq!(paketart_aus_os_release("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n"), Some("linux-x86_64-deb"));
        assert_eq!(paketart_aus_os_release("ID=\"fedora\"\n"), Some("linux-x86_64-rpm"));
        assert_eq!(paketart_aus_os_release("ID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"\n"), Some("linux-x86_64-rpm"));
        assert_eq!(paketart_aus_os_release("ID=arch\n"), None);
        if let Some(s) = eigenes_system() {
            assert!(SYSTEME.contains(&s));
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        assert_eq!(eigenes_system(), Some("windows-x86_64"));
    }

    #[test]
    fn adressen_und_eingaben() {
        assert_eq!(adresse_pruefen("https://beispiel.example.org/updates/").unwrap(), "https://beispiel.example.org/updates");
        assert_eq!(adresse_pruefen("https://beispiel.example.org").unwrap(), "https://beispiel.example.org");
        assert_eq!(adresse_pruefen("HTTPS://Beispiel.Example.org:8443/a").unwrap(), "https://beispiel.example.org:8443/a");
        for schlecht in ["http://beispiel.example.org", "ftp://x", "beispiel.example.org", "https://alex:geheim@beispiel.example.org/", "https://alex@beispiel.example.org/", "https://beispiel.example.org/?a=1", "https://beispiel.example.org/#x", "https://", "javascript:alert(1)"] {
            assert!(adresse_pruefen(schlecht).is_err(), "{schlecht}");
        }
        let alt = Einstellung::default();
        let e = |a: &str, b: Option<&str>, p: Option<&str>, weg: bool| Eingabe { adresse: a.into(), benutzer: b.map(String::from), passwort: p.map(|p| Zeroizing::new(p.to_string())), passwort_entfernen: weg };
        let (n, p) = eingabe_pruefen(&alt, e("https://beispiel.example.org/u/", Some(" alex "), Some("geheim"), false)).unwrap();
        assert_eq!((n.adresse.as_deref(), n.benutzer.as_deref(), n.passwort), (Some("https://beispiel.example.org/u"), Some("alex"), true));
        assert!(matches!(p, Passwort::Setzen(ref x) if x.as_slice() == b"geheim"));
        // Leeres Passwort: unverändert.
        let (n2, p) = eingabe_pruefen(&n, e("https://beispiel.example.org/u", Some("alex"), Some(""), false)).unwrap();
        assert!(n2.passwort && matches!(p, Passwort::Behalten));
        let (n3, p) = eingabe_pruefen(&n, e("", None, None, true)).unwrap();
        assert!(n3.adresse.is_none() && !n3.passwort && matches!(p, Passwort::Entfernen));
        for (falsch, f) in [
            (e("https://x.example.org", None, Some("geheim"), false), "benutzer"),
            (e("https://x.example.org", Some("a:b"), None, false), "benutzer"),
            (e("https://x.example.org", Some("alex"), Some("a\nb"), false), "passwort"),
            (e("https://x.example.org", Some("alex"), Some("p"), true), "passwort"),
            (e("http://x.example.org", None, None, false), "adresse"),
            (e("", Some("alex"), None, false), "adresse"),
        ] {
            let fehler = eingabe_pruefen(&alt, falsch).err().unwrap();
            assert_eq!(fehler.details.unwrap()["feld"], f);
        }
        // Ein gemerktes Passwort ohne Benutzer geht nicht.
        assert!(eingabe_pruefen(&n, e("https://x.example.org", None, None, false)).is_err());
        let bereinigt = Einstellung { adresse: Some("http://x".into()), benutzer: Some("a:b".into()), ..Default::default() }.bereinigt();
        assert_eq!((bereinigt.adresse, bereinigt.benutzer), (None, None));
    }

    /// Ab Werk gilt GitHub; Weiterleitungen auf andere Rechner nur von dort und nur zu GitHubs
    /// Download-Servern.
    #[test]
    fn quelle_ab_werk_und_ihre_weiterleitungen() {
        assert_eq!(QUELLE, format!("{RELEASES}/latest/download"));
        assert_eq!(adresse_pruefen(QUELLE).unwrap(), QUELLE);
        let e = Einstellung::default();
        assert_eq!((e.quelle(), e.leer()), (QUELLE, true));
        // Ein Entwicklungsbau fragt GitHub nie von selbst, ein ausgelieferter schon.
        assert_eq!(e.von_selbst(), !cfg!(debug_assertions));
        let eigene = Einstellung { adresse: Some("https://beispiel.example.org/u".into()), ..Default::default() };
        assert_eq!((eigene.quelle(), eigene.von_selbst()), ("https://beispiel.example.org/u", true));
        assert!(!Einstellung { nur_von_hand: true, ..eigene.clone() }.von_selbst());
        // In werkstatt.json steht der Schalter nur, wenn er abweicht.
        assert_eq!(serde_json::to_value(&eigene).unwrap(), json!({ "adresse": "https://beispiel.example.org/u", "benutzer": null, "passwort": false }));
        assert_eq!(serde_json::to_value(Einstellung { nur_von_hand: true, ..eigene }).unwrap()["nurVonHand"], true);

        let u = |s: &str| reqwest::Url::parse(s).unwrap();
        let start = u(QUELLE);
        for gut in ["https://github.com/FlorianBottermann-Noga/Publisher/releases/download/v9.0.0/werkstatt.json", "https://release-assets.githubusercontent.com/a?sig=1", "https://objects.githubusercontent.com/a"] {
            assert!(folgen(QUELLE, &start, &u(gut)), "{gut}");
        }
        for schlecht in [
            "http://release-assets.githubusercontent.com/a", "https://release-assets.githubusercontent.com:8443/a", "https://raw.githubusercontent.com/a",
            "https://release-assets.githubusercontent.com.example.org/a", "https://x.release-assets.githubusercontent.com/a", "https://githubusercontent.com/a",
            "https://github.com.example.org/a", "http://github.com/a", "https://beispiel.example.org/a",
        ] {
            assert!(!folgen(QUELLE, &start, &u(schlecht)), "{schlecht}");
        }
        // Eine andere Quelle darf auch dorthin nicht weiterleiten, selbst eine andere Adresse bei GitHub.
        for andere in ["https://beispiel.example.org/u", "https://github.com/alex/anderes/releases/latest/download"] {
            assert!(!folgen(andere, &u(andere), &u("https://release-assets.githubusercontent.com/a")), "{andere}");
        }
        assert_eq!(paketadresse(QUELLE, "9.0.0", "a.deb"), "https://github.com/FlorianBottermann-Noga/Publisher/releases/download/v9.0.0/a.deb");
        assert_eq!(paketadresse("https://beispiel.example.org/u", "9.0.0", "a.deb"), "https://beispiel.example.org/u/a.deb");
    }

    /// Eine Junction anlegen, wie es jedes Programm des Benutzers ohne Administratorrechte kann.
    #[cfg(windows)]
    fn junction(link: &Path, ziel: &Path) {
        let s = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link).arg(ziel).stdout(std::process::Stdio::null()).status().unwrap();
        assert!(s.success(), "mklink /J scheiterte");
    }

    /// Solange die Werkstatt den Weg hält, lässt sich kein Ordner darauf umbenennen; eine
    /// Verknüpfung auf dem Weg lehnt sie ab (Nachprüfung N-1).
    #[cfg(windows)]
    #[test]
    fn weg_gesperrt_und_ohne_verknuepfung() {
        let t = tempfile::tempdir().unwrap();
        let a = t.path().join("a");
        let u = a.join("updates");
        std::fs::create_dir_all(&u).unwrap();
        std::fs::write(u.join("paket.exe"), b"MZ").unwrap();
        let weg = weg_sperren(&u).unwrap();
        assert!(weg.len() >= 2);
        assert!(std::fs::rename(&u, a.join("x")).is_err(), "„updates“ lässt sich nicht umbenennen");
        assert!(std::fs::rename(&a, t.path().join("b")).is_err(), "der Ordner darüber auch nicht");
        // Lesen und Schreiben im Ordner bleibt möglich.
        std::fs::write(u.join("neu.txt"), b"x").unwrap();
        assert_eq!(std::fs::read(u.join("paket.exe")).unwrap(), b"MZ");
        drop(weg);
        std::fs::rename(&u, a.join("x")).unwrap();
        junction(&u, &a.join("x"));
        assert!(weg_sperren(&u).is_err(), "„updates“ als Junction");
        assert!(weg_sperren(&u.join("tiefer")).is_err());
        let b = t.path().join("b");
        junction(&b, &a);
        assert!(weg_sperren(&b.join("x")).is_err(), "eine Junction weiter oben");
        assert!(weg_sperren(&a.join("x")).is_ok());
        assert!(weg_sperren(Path::new(r"relativ\updates")).is_err());
        assert!(weg_sperren(&a.join("x").join("..").join("x")).is_err());
    }
}
