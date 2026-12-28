//! SSH und SFTP zum Webspace (docs/SICHERHEIT.md › 8, docs/UMBAU.md › 12.3).
//!
//! **Host-Schlüssel.** [`host_schluessel`] verbindet sich ohne Anmeldung und gibt den Schlüssel des
//! Servers zurück, damit der Betreiber den Fingerabdruck mit der Angabe des Hosters vergleicht.
//! [`verbinden`] nimmt nur den gemerkten Schlüssel an; ein anderer bricht vor der Anmeldung ab
//! (`host_schluessel_anders`), und es gibt keinen Weg, ihn trotzdem anzunehmen.
//!
//! **Anmeldung.** Mit dem SSH-Schlüssel der Website (Ed25519, im Schlüsselbund als 32 Bytes) oder
//! mit Passwort. Weder Schlüssel noch Passwort erscheinen in Meldungen oder im Protokoll.
//!
//! **Wurzeln.** Jeder Zugriff nennt eine Wurzel (absoluter, beim Einrichten mit `realpath`
//! bestimmter Ordner) und einen relativen Pfad, den [`crate::statik::pfad_sicher`] annimmt. Jeder
//! Ordner auf dem Weg wird mit `lstat` geprüft: Eine Verknüpfung oder etwas anderes als ein Ordner
//! bricht ab, bevor geschrieben wird. [`Sftp::wurzel_pruefen`] stellt bei jedem Verbinden fest, dass
//! `realpath` der Wurzel noch denselben Ordner ergibt.
//!
//! **Unteilbar schreiben.** [`Sftp::schreiben`] legt `.publisher-<zufall>.tmp` im Zielordner an,
//! prüft Größe und Prüfsumme und ersetzt das Ziel mit `posix-rename@openssh.com`. Kennt der
//! Server diese Erweiterung nicht, wird das Ziel erst gelöscht und dann umbenannt, außer bei
//! `.htaccess`, `.htpasswd`, `briefkasten.php` und `authorized_keys` ([`NUR_UNTEILBAR`]): Die
//! ersetzt die Werkstatt nie mit einer Lücke und bricht stattdessen ab.
//!
//! **Grenzen.** Eine Liste (`readdir`) liest der [`Waechter`] mit: Bringt der Server mehr
//! Einträge oder Bytes, als die Werkstatt angefordert hat, trennt er die Verbindung sofort, statt
//! alles zu sammeln. Jede Verbindung hat eine Frist ([`FRIST_GRUND`]), die mit der Arbeit wächst,
//! höchstens bis [`FRIST_HOECHSTENS`]: je Anfrage der Werkstatt und je Byte, das sie schickt oder
//! aus einer Datei liest. Was der Server sonst schickt (etwa Pakete zu Anfragen, die es nicht gibt),
//! und wie oft er beim Lesen mit kurzen Stücken antwortet, verlängert sie nicht. Gezählt wird nur
//! die Zeit, in der die Werkstatt auf den Server wartet. Ein Server, der jede Antwort bis kurz vor
//! der Frist der einzelnen Anfrage hinauszögert, hält einen Lauf so nicht unbegrenzt fest.
//!
//! **Namen vom Server** können Steuer- und Formatzeichen enthalten (etwa U+202E, das die
//! Schreibrichtung umkehrt). Ins Programmprotokoll gehen sie mit `{:?}`, in Meldungen und zur
//! Oberfläche mit [`sichtbar`].

use crate::fehler::{Ergebnis, Fehler, FREMDER_DIENST};
use axum::http::StatusCode;
use russh::client;
use russh::keys::{HashAlg, PrivateKey, PrivateKeyWithHashAlg, PublicKey, PublicKeyOrCertificate};
use russh_sftp::client::error::Error as SftpFehler;
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::{FileAttributes, FileType, OpenFlags, StatusCode as SftpStatus};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::collections::HashSet;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{ready, Context, Poll};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use zeroize::Zeroizing;

/// So lange darf der Aufbau einer Verbindung (TCP, Schlüsseltausch, Anmeldung, SFTP) dauern.
pub const FRIST_VERBINDEN: Duration = Duration::from_secs(30);
/// So lange wartet SFTP auf die Antwort zu einer Anfrage.
const FRIST_ANFRAGE_S: u64 = 60;
/// Die Frist einer Verbindung, bevor die Arbeit sie verlängert: So lange darf die Werkstatt
/// insgesamt auf den Server warten, ohne dass etwas vorangeht.
pub const FRIST_GRUND: Duration = Duration::from_secs(10 * 60);
/// So viel verlängert jede Anfrage die Frist.
const FRIST_JE_ANFRAGE: Duration = Duration::from_millis(250);
/// So viele Bytes je Sekunde muss der Server im Mittel mindestens schaffen: Jedes übertragene Byte
/// verlängert die Frist um 1/64 KiB Sekunden, eine große Website bekommt so genug Zeit.
const FRIST_BYTES_JE_S: u64 = 64 * 1024;
/// Länger wartet die Werkstatt in einer Verbindung nie auf den Server, wie viel Arbeit auch
/// anfällt: Auch ein Server, der große Dateien im Schneckentempo liefert, hält einen Lauf so
/// höchstens sechs Stunden fest. Die geplante Sicherung wartet nicht darauf; sie läuft in der
/// Hintergrundrunde vor allem, was den Webspace braucht (`betrieb::hintergrund_runde`).
pub const FRIST_HOECHSTENS: Duration = Duration::from_secs(6 * 60 * 60);
/// So lange darf das Schließen einer Verbindung dauern.
const FRIST_SCHLIESSEN: Duration = Duration::from_secs(5);
/// So viele Einträge liest [`Sftp::auflisten`] in einem Ordner höchstens.
pub const AUFLISTEN_MAX: usize = 100_000;
/// So viele Bytes darf die Antwort auf eine Liste insgesamt haben.
const LISTE_BYTES_MAX: u64 = 64 * 1024 * 1024;
/// Diese Dateien ersetzt die Werkstatt nur unteilbar: Fehlte `.htaccess` einen Augenblick, stünde
/// die Website ohne ihre Sperren und Kopfzeilen da; fehlten `.htpasswd` oder `briefkasten.php`,
/// gingen Anmeldung oder Briefkasten in dem Augenblick ins Leere.
pub const NUR_UNTEILBAR: [&str; 4] = [".htaccess", ".htpasswd", "briefkasten.php", "authorized_keys"];
/// Rechte neuer Dateien im Web-Ordner und in `publisher/` (der Webserver liest sie).
pub const RECHTE_DATEI: u32 = 0o644;
/// Rechte neuer Ordner im Web-Ordner.
pub const RECHTE_ORDNER: u32 = 0o755;
/// Rechte von `publisher/`: Der Webserver darf `.htpasswd` beim Namen lesen, auflisten kann den
/// Ordner niemand außer dem Besitzer. Eingang und Bremse legt der Briefkasten selbst mit 0700 an.
pub const RECHTE_PUBLISHER: u32 = 0o711;
/// Rechte der Ordner unter `publisher/`, die nur die Werkstatt braucht (Quarantäne, Sicherung).
pub const RECHTE_PRIVAT: u32 = 0o700;
/// Rechte von Dateien, die nur die Werkstatt liest (Notfallsicherungen).
pub const RECHTE_DATEI_PRIVAT: u32 = 0o600;
/// Kommentar am öffentlichen SSH-Schlüssel (steht beim Hoster in `authorized_keys`).
pub const KOMMENTAR: &str = "slowautomatics-publisher";
/// Vorsilbe vorläufiger Dateien.
pub const VORLAEUFIG: &str = ".publisher-";
const PUFFER: usize = 64 * 1024;

// ------------------------------------------------------------ Ziel und Schlüssel

/// Rechner und Port des Webspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ziel {
    pub host: String,
    pub port: u16,
}

impl Ziel {
    /// Prüft Rechnername (oder IP-Adresse) und Port. Kleinbuchstaben, ohne Leerraum; eine
    /// IPv6-Adresse auch in eckigen Klammern.
    pub fn neu(host: &str, port: u16) -> Ergebnis<Ziel> {
        let h = host.trim().trim_start_matches('[').trim_end_matches(']').to_ascii_lowercase();
        let feld = |t: &str| Fehler::ungueltig(t).mit_details(json!({ "feld": "host" }));
        if h.is_empty() { return Err(feld("Bitte gib den Rechner an, etwa sftp.example.org.")); }
        let ip = h.parse::<std::net::IpAddr>().is_ok();
        let name = h.len() <= 253
            && h.split('.').all(|t| !t.is_empty() && t.len() <= 63 && !t.starts_with('-') && !t.ends_with('-') && t.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'));
        if !ip && !name { return Err(feld("Dieser Rechnername ist ungültig. Erlaubt sind Buchstaben, Ziffern, Punkt und Bindestrich, etwa sftp.example.org.")); }
        if port == 0 { return Err(Fehler::ungueltig("Der Port liegt zwischen 1 und 65535.").mit_details(json!({ "feld": "port" }))); }
        Ok(Ziel { host: h, port })
    }
}

/// Ein Benutzername für SFTP: druckbar, ohne Leerraum, höchstens 100 Zeichen.
pub fn benutzer_pruefen(roh: &str) -> Ergebnis<String> {
    let b = roh.trim();
    if b.is_empty() || b.chars().count() > 100 || b.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(Fehler::ungueltig("Bitte gib den Benutzernamen für SFTP an (ohne Leerzeichen).").mit_details(json!({ "feld": "benutzer" })));
    }
    Ok(b.to_string())
}

/// Der Schlüssel eines Servers, wie ihn die Oberfläche zeigt und die Datenbank merkt.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct HostSchluessel {
    /// OpenSSH-Form ohne Kommentar (`ssh-ed25519 AAAA…`), so gemerkt.
    pub openssh: String,
    /// Art des Schlüssels (`ssh-ed25519`, `ecdsa-sha2-nistp256`, `ssh-rsa`, …).
    pub art: String,
    /// Fingerabdruck wie bei OpenSSH: `SHA256:<base64>`.
    pub fingerabdruck: String,
}

impl HostSchluessel {
    pub fn aus(k: &PublicKey) -> HostSchluessel {
        let mut k = k.clone();
        k.set_comment("");
        HostSchluessel {
            openssh: k.to_openssh().unwrap_or_default().trim().to_string(),
            art: k.algorithm().as_str().to_string(),
            fingerabdruck: k.fingerprint(HashAlg::Sha256).to_string(),
        }
    }

    /// Liest einen gemerkten Schlüssel (OpenSSH-Form).
    pub fn lesen(openssh: &str) -> Ergebnis<PublicKey> {
        PublicKey::from_openssh(openssh.trim()).map_err(|_| Fehler::intern("Der gemerkte Host-Schlüssel ist beschädigt. Verbinde den Webspace neu."))
    }

    /// Der Fingerabdruck eines gemerkten Schlüssels.
    pub fn von(openssh: &str) -> Ergebnis<HostSchluessel> { Ok(HostSchluessel::aus(&HostSchluessel::lesen(openssh)?)) }
}

/// Der SSH-Schlüssel der Website aus seinen 32 Bytes (Ed25519).
pub fn ssh_schluessel(roh: &[u8]) -> Ergebnis<PrivateKey> {
    let seed: &[u8; 32] = roh.try_into().map_err(|_| Fehler::intern("Der SSH-Schlüssel im Schlüsselbund ist beschädigt."))?;
    let paar = russh::keys::ssh_key::private::Ed25519Keypair::from_seed(seed);
    let mut k = PrivateKey::from(paar);
    k.set_comment(KOMMENTAR);
    Ok(k)
}

/// 32 zufällige Bytes für einen neuen SSH-Schlüssel.
pub fn ssh_schluessel_erzeugen() -> Zeroizing<Vec<u8>> {
    use rand::RngCore;
    let mut roh = Zeroizing::new(vec![0u8; 32]);
    rand::rngs::OsRng.fill_bytes(&mut roh);
    roh
}

/// Der öffentliche Teil in einer Zeile für `authorized_keys`.
pub fn ssh_oeffentlich(k: &PrivateKey) -> String { k.public_key().to_openssh().unwrap_or_default().trim().to_string() }

/// Wie die Werkstatt sich anmeldet.
#[derive(Clone)]
pub enum Anmeldung {
    /// Mit dem SSH-Schlüssel der Website (32 Bytes).
    Schluessel(Zeroizing<Vec<u8>>),
    Passwort(Zeroizing<String>),
}

impl std::fmt::Debug for Anmeldung {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self { Anmeldung::Schluessel(_) => "Anmeldung::Schluessel(…)", Anmeldung::Passwort(_) => "Anmeldung::Passwort(…)" })
    }
}

/// Alles, was zum Verbinden gehört.
#[derive(Debug)]
pub struct Zugang {
    pub ziel: Ziel,
    pub benutzer: String,
    /// Der gemerkte Host-Schlüssel (OpenSSH-Form).
    pub host_schluessel: String,
    pub anmeldung: Anmeldung,
}

// ------------------------------------------------------------ Verbinden

/// Prüft den Schlüssel des Servers gegen den gemerkten und hält fest, welchen er gezeigt hat.
struct Pruefer {
    erwartet: Option<PublicKey>,
    gesehen: Arc<Mutex<Option<PublicKey>>>,
}

impl client::Handler for Pruefer {
    type Error = russh::Error;

    async fn check_server_key(&mut self, k: &PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        let key = match k {
            PublicKeyOrCertificate::PublicKey { key, .. } => key.clone(),
            // Ein Zertifikat zählt mit seinem Schlüssel; der Aussteller spielt keine Rolle.
            PublicKeyOrCertificate::Certificate(c) => PublicKey::from(c.public_key().clone()),
        };
        let passt = self.erwartet.as_ref().is_some_and(|e| e.key_data() == key.key_data());
        *self.gesehen.lock().unwrap_or_else(PoisonError::into_inner) = Some(key);
        Ok(passt)
    }
}

fn konfig() -> Arc<client::Config> {
    Arc::new(client::Config {
        client_id: russh::SshId::Standard(concat!("SSH-2.0-SlowAutomaticsPublisher_", env!("CARGO_PKG_VERSION")).into()),
        inactivity_timeout: Some(Duration::from_secs(300)),
        keepalive_interval: Some(Duration::from_secs(30)),
        keepalive_max: 3,
        nodelay: true,
        ..Default::default()
    })
}

fn fremd(code: &'static str, text: impl Into<String>) -> Fehler { Fehler::neu(FREMDER_DIENST, code, text) }

fn zeit_abgelaufen() -> Fehler {
    Fehler::neu(StatusCode::SERVICE_UNAVAILABLE, "webspace_zeit", "Der Webspace antwortet nicht. Prüfe Rechner und Port und versuche es noch einmal.")
}

/// Baut die SSH-Verbindung auf. `erwartet`: der gemerkte Schlüssel; ohne ihn scheitert jede
/// Verbindung nach dem Schlüsseltausch, und `gesehen` hält den Schlüssel des Servers.
async fn ssh(ziel: &Ziel, erwartet: Option<PublicKey>) -> (Result<client::Handle<Pruefer>, Fehler>, Option<PublicKey>) {
    let gesehen = Arc::new(Mutex::new(None));
    let pruefer = Pruefer { erwartet: erwartet.clone(), gesehen: gesehen.clone() };
    let tcp = match tokio::time::timeout(FRIST_VERBINDEN, tokio::net::TcpStream::connect((ziel.host.as_str(), ziel.port))).await {
        Err(_) => return (Err(zeit_abgelaufen()), None),
        Ok(Err(f)) => {
            tracing::info!("Webspace {}:{} nicht erreichbar: {f}", ziel.host, ziel.port);
            return (Err(fremd("webspace_nicht_erreichbar", format!("Der Webspace {}:{} ist nicht erreichbar. Prüfe Rechner und Port und die Verbindung ins Netz.", ziel.host, ziel.port))), None);
        }
        Ok(Ok(t)) => t,
    };
    let _ = tcp.set_nodelay(true);
    let r = tokio::time::timeout(FRIST_VERBINDEN, client::connect_stream(konfig(), tcp, pruefer)).await;
    let gesehen = gesehen.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let r = match r {
        Err(_) => Err(zeit_abgelaufen()),
        Ok(Ok(h)) => Ok(h),
        Ok(Err(russh::Error::UnknownKey)) => match (&erwartet, &gesehen) {
            (Some(e), Some(g)) => {
                let (alt, neu) = (HostSchluessel::aus(e), HostSchluessel::aus(g));
                tracing::warn!("Webspace {}: Host-Schlüssel anders ({} statt {})", ziel.host, neu.fingerabdruck, alt.fingerabdruck);
                Err(fremd(
                    "host_schluessel_anders",
                    "Der Webspace zeigt einen anderen Host-Schlüssel als beim Einrichten. Das kann ein Umzug beim Hoster sein, aber auch ein Angriff auf die Verbindung. Publisher bricht ab. Frage beim Hoster nach dem richtigen Fingerabdruck und verbinde den Webspace dann neu.",
                )
                .mit_details(json!({ "gemerkt": alt.fingerabdruck, "gezeigt": neu.fingerabdruck, "art": neu.art })))
            }
            _ => Err(fremd("webspace_ssh", "Der Webspace hat keinen Host-Schlüssel gezeigt.")),
        },
        Ok(Err(f)) => {
            tracing::warn!("Webspace {}: SSH gescheitert: {f}", ziel.host);
            Err(fremd("webspace_ssh", format!("Die SSH-Verbindung zum Webspace ist gescheitert ({f}). Prüfe, ob dort SFTP läuft und der Port stimmt.")))
        }
    };
    (r, gesehen)
}

/// Verbindet sich ohne Anmeldung und gibt den Host-Schlüssel des Servers zurück.
pub async fn host_schluessel(ziel: &Ziel) -> Ergebnis<HostSchluessel> {
    let (r, gesehen) = ssh(ziel, None).await;
    match (r, gesehen) {
        (_, Some(k)) => Ok(HostSchluessel::aus(&k)),
        (Err(f), None) => Err(f),
        (Ok(_), None) => Err(fremd("webspace_ssh", "Der Webspace hat keinen Host-Schlüssel gezeigt.")),
    }
}

/// Verbindet, prüft den Host-Schlüssel, meldet sich an und öffnet SFTP.
pub async fn verbinden(z: &Zugang) -> Ergebnis<Sftp> {
    let erwartet = HostSchluessel::lesen(&z.host_schluessel)?;
    let (r, _) = ssh(&z.ziel, Some(erwartet)).await;
    let mut h = r?;
    let anmeldung = async {
        match &z.anmeldung {
            Anmeldung::Schluessel(roh) => {
                let k = ssh_schluessel(roh)?;
                h.authenticate_publickey(z.benutzer.clone(), PrivateKeyWithHashAlg::new(Arc::new(k), None)).await
            }
            Anmeldung::Passwort(p) => h.authenticate_password(z.benutzer.clone(), p.as_str()).await,
        }
        .map_err(|f| {
            tracing::warn!("Webspace {}: Anmeldung gescheitert: {f}", z.ziel.host);
            fremd("webspace_ssh", format!("Die Anmeldung am Webspace ist gescheitert ({f})."))
        })
    };
    let ergebnis = tokio::time::timeout(FRIST_VERBINDEN, anmeldung).await.map_err(|_| zeit_abgelaufen())??;
    if !ergebnis.success() {
        let text = match z.anmeldung {
            Anmeldung::Schluessel(_) => "Der Webspace nimmt den SSH-Schlüssel nicht an. Ist der öffentliche Teil beim Hoster eingetragen, und stimmt der Benutzername?",
            Anmeldung::Passwort(_) => "Der Webspace nimmt Benutzername und Passwort nicht an.",
        };
        return Err(fremd("anmeldung_abgelehnt", text));
    }
    let zaehler = Arc::new(Zaehler::default());
    let sftp = async {
        let kanal = h.channel_open_session().await.map_err(|f| fremd("kein_sftp", format!("Der Webspace öffnet keinen Kanal ({f}).")))?;
        kanal.request_subsystem(true, "sftp").await.map_err(|f| fremd("kein_sftp", format!("Der Webspace bietet kein SFTP an ({f}).")))?;
        let cfg = russh_sftp::client::Config { request_timeout_secs: FRIST_ANFRAGE_S, ..Default::default() };
        let strom = Waechter::neu(kanal.into_stream(), zaehler.clone());
        SftpSession::new_with_config(strom, cfg).await.map_err(|f| fremd("kein_sftp", format!("Der Webspace bietet kein SFTP an ({f}).")))
    };
    let sftp = tokio::time::timeout(FRIST_VERBINDEN, sftp).await.map_err(|_| zeit_abgelaufen())??;
    Ok(Sftp {
        ssh: h,
        sftp,
        geprueft: Mutex::new(HashSet::new()),
        posix_rename: Mutex::new(None),
        zaehler,
        frist: Mutex::new(Frist { grund: FRIST_GRUND, je_anfrage: FRIST_JE_ANFRAGE, ..Default::default() }),
    })
}

// ------------------------------------------------------------ Wächter

/// Was die Werkstatt über eine Verbindung zählt, geteilt zwischen [`Sftp`] und [`Waechter`].
#[derive(Default)]
struct Zaehler {
    /// Was die Frist verlängert: Bytes, die die Werkstatt geschickt hat, und Inhalt von Dateien, den
    /// sie gelesen hat ([`Sftp::gelesen`]). Was der Server sonst schickt, zählt nicht: Sonst hielte
    /// er die Verbindung mit Füllpaketen ewig offen.
    bytes: AtomicU64,
    /// Was die laufende Liste noch bringen darf: Einträge und Bytes. `None`: Es läuft keine.
    liste: Mutex<Option<(u64, u64)>>,
    /// Eine Liste war zu lang; die Verbindung ist getrennt.
    zu_viel: AtomicBool,
}

impl Zaehler {
    /// Zählt eine NAME-Antwort mit `anzahl` Einträgen und `laenge` Bytes. `false`: mehr, als die
    /// laufende Liste bringen darf.
    fn name_zaehlen(&self, anzahl: u64, laenge: u64) -> bool {
        let mut l = self.liste.lock().unwrap_or_else(PoisonError::into_inner);
        match l.as_mut() {
            None => true,
            Some((e, b)) if anzahl <= *e && laenge <= *b => {
                *e -= anzahl;
                *b -= laenge;
                true
            }
            Some(_) => false,
        }
    }
}

/// Typ einer NAME-Antwort in SFTP (Antwort auf `readdir` und `realpath`).
const SSH_FXP_NAME: u8 = 104;

/// Liegt zwischen dem SSH-Kanal und SFTP und liest jedes Paket vom Server mit, ohne es zu ändern:
/// Länge (4 Bytes), Typ (1), bei NAME noch Kennung (4) und Zahl der Einträge (4). russh-sftp
/// sammelt die Antworten einer Liste bis zum Ende, und erst danach könnte die Werkstatt zählen;
/// ein Server, der endlos Einträge schickt, füllte so den Speicher. Der Wächter bricht ab, sobald
/// die laufende Liste mehr bringt als angefordert: Er meldet dem Lesen einen Fehler, russh-sftp
/// beendet die Sitzung, und jede offene Anfrage scheitert sofort.
struct Waechter<S> {
    innen: S,
    z: Arc<Zaehler>,
    kopf: [u8; 13],
    kopf_n: usize,
    /// Bytes des laufenden Pakets, die noch ungelesen durchgehen.
    ueberspringen: u64,
}

impl<S> Waechter<S> {
    fn neu(innen: S, z: Arc<Zaehler>) -> Waechter<S> { Waechter { innen, z, kopf: [0; 13], kopf_n: 0, ueberspringen: 0 } }

    /// Liest Bytes vom Server mit. `false`: Eine Liste war zu lang.
    fn mitlesen(&mut self, mut d: &[u8]) -> bool {
        while !d.is_empty() {
            if self.ueberspringen > 0 {
                let n = self.ueberspringen.min(d.len() as u64) as usize;
                self.ueberspringen -= n as u64;
                d = &d[n..];
                continue;
            }
            // Bis zum Typ 5 Bytes, bei NAME 13.
            let brauche = if self.kopf_n < 5 { 5 } else { 13 };
            let n = (brauche - self.kopf_n).min(d.len());
            self.kopf[self.kopf_n..self.kopf_n + n].copy_from_slice(&d[..n]);
            self.kopf_n += n;
            d = &d[n..];
            if self.kopf_n < brauche { continue; }
            let laenge = u64::from(u32::from_be_bytes([self.kopf[0], self.kopf[1], self.kopf[2], self.kopf[3]]));
            if self.kopf_n == 5 {
                if self.kopf[4] != SSH_FXP_NAME || laenge < 9 {
                    self.ueberspringen = laenge.saturating_sub(1);
                    self.kopf_n = 0;
                }
                continue;
            }
            let anzahl = u64::from(u32::from_be_bytes([self.kopf[9], self.kopf[10], self.kopf[11], self.kopf[12]]));
            self.ueberspringen = laenge - 9;
            self.kopf_n = 0;
            if !self.z.name_zaehlen(anzahl, laenge) { return false; }
        }
        true
    }
}

fn liste_zu_lang() -> std::io::Error { std::io::Error::other("Die Liste des Servers ist länger als angefordert.") }

impl<S: AsyncRead + Unpin> AsyncRead for Waechter<S> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<std::io::Result<()>> {
        let w = &mut *self;
        if w.z.zu_viel.load(Ordering::SeqCst) { return Poll::Ready(Err(liste_zu_lang())); }
        let vorher = buf.filled().len();
        ready!(Pin::new(&mut w.innen).poll_read(cx, buf))?;
        let neu = &buf.filled()[vorher..];
        if !w.mitlesen(neu) {
            w.z.zu_viel.store(true, Ordering::SeqCst);
            return Poll::Ready(Err(liste_zu_lang()));
        }
        Poll::Ready(Ok(()))
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Waechter<S> {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<std::io::Result<usize>> {
        let n = ready!(Pin::new(&mut self.innen).poll_write(cx, buf))?;
        self.z.bytes.fetch_add(n as u64, Ordering::Relaxed);
        Poll::Ready(Ok(n))
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> { Pin::new(&mut self.innen).poll_flush(cx) }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> { Pin::new(&mut self.innen).poll_shutdown(cx) }
}

// ------------------------------------------------------------ Frist

/// Die Frist einer Verbindung: wie lange die Werkstatt insgesamt auf den Server warten darf.
#[derive(Default)]
struct Frist {
    grund: Duration,
    je_anfrage: Duration,
    /// So lange hat die Werkstatt schon gewartet.
    verbraucht: Duration,
    anfragen: u64,
    abgelaufen: bool,
}

impl Frist {
    /// Was nach `laufend` (Wartezeit der laufenden Anfrage) noch bleibt; `None`: nichts.
    fn rest(&self, bytes: u64, laufend: Duration) -> Option<Duration> {
        if self.abgelaufen { return None; }
        let arbeit = self.je_anfrage.saturating_mul(u32::try_from(self.anfragen).unwrap_or(u32::MAX)) + Duration::from_micros(bytes.saturating_mul(1_000_000) / FRIST_BYTES_JE_S);
        let gesamt = self.grund.saturating_add(arbeit).min(FRIST_HOECHSTENS.max(self.grund));
        gesamt.checked_sub(self.verbraucht + laufend).filter(|r| !r.is_zero())
    }
}

// ------------------------------------------------------------ Namen

/// Ist `c` ein Zeichen, das in einem Namen unsichtbar wirkt oder die Darstellung verändert:
/// Steuerzeichen (Cc), Formatzeichen (Cf, darunter die Richtungszeichen U+202A bis U+202E und
/// U+2066 bis U+2069) und die Trenner für Zeile und Absatz?
pub fn ist_unsichtbar(c: char) -> bool {
    c.is_control()
        || matches!(
            c as u32,
            0x00AD
                | 0x0600..=0x0605
                | 0x061C
                | 0x06DD
                | 0x070F
                | 0x0890..=0x0891
                | 0x08E2
                | 0x180E
                | 0x200B..=0x200F
                | 0x2028..=0x202E
                | 0x2060..=0x2064
                | 0x2066..=0x206F
                | 0xFEFF
                | 0xFFF9..=0xFFFB
                | 0x110BD
                | 0x110CD
                | 0x13430..=0x1343F
                | 0x1BCA0..=0x1BCA3
                | 0x1D173..=0x1D17A
                | 0xE0001
                | 0xE0020..=0xE007F
        )
}

/// Ein Name vom Server für Meldungen und die Oberfläche: Zeichen nach [`ist_unsichtbar`] als
/// `\u{…}`, damit niemand mit ihnen einen anderen Namen vortäuscht (etwa `gpj.php` rückwärts als
/// `php.jpg`).
pub fn sichtbar(name: &str) -> Cow<'_, str> {
    if !name.chars().any(ist_unsichtbar) { return Cow::Borrowed(name); }
    Cow::Owned(name.chars().map(|c| if ist_unsichtbar(c) { format!("\\u{{{:x}}}", c as u32) } else { c.to_string() }).collect())
}

// ------------------------------------------------------------ SFTP

/// Was ein Ordner auf dem Server enthält.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eintrag {
    pub name: String,
    pub art: Art,
    pub groesse: u64,
}

/// Art eines Eintrags, wie `lstat` sie sieht.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Art {
    Datei,
    Ordner,
    Verknuepfung,
    Anderes,
}

impl From<FileType> for Art {
    fn from(t: FileType) -> Art {
        match t {
            FileType::File => Art::Datei,
            FileType::Dir => Art::Ordner,
            FileType::Symlink => Art::Verknuepfung,
            FileType::Other => Art::Anderes,
        }
    }
}

/// Wie eine Datei an ihren Platz kam.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ersetzt {
    /// Unteilbar mit `posix-rename@openssh.com`.
    Unteilbar,
    /// Ohne die Erweiterung umbenannt; am Ziel lag noch nichts.
    Neu,
    /// Ziel gelöscht, dann umbenannt (der Server kennt die Erweiterung nicht): Die Datei fehlte
    /// kurz.
    MitLuecke,
}

/// Eine offene SFTP-Verbindung.
pub struct Sftp {
    ssh: client::Handle<Pruefer>,
    sftp: SftpSession,
    /// Ordner (absolut), die geprüft und keine Verknüpfung sind.
    geprueft: Mutex<HashSet<String>>,
    /// Kennt der Server `posix-rename@openssh.com`? (`None`: noch nicht versucht)
    posix_rename: Mutex<Option<bool>>,
    zaehler: Arc<Zaehler>,
    frist: Mutex<Frist>,
}

fn fehlt(f: &SftpFehler) -> bool { matches!(f, SftpFehler::Status(s) if s.status_code == SftpStatus::NoSuchFile) }

/// Ein Fehler von SFTP als Meldung. Pfad und Text des Servers können Steuer- und Formatzeichen
/// enthalten: ins Programmprotokoll mit `{:?}`, in die Meldung mit [`sichtbar`].
fn sftp_fehler(was: &str, pfad: &str, f: SftpFehler) -> Fehler {
    tracing::warn!("SFTP {was} {pfad:?}: {:?}", f.to_string());
    let pfad = sichtbar(pfad);
    match &f {
        SftpFehler::Status(s) if s.status_code == SftpStatus::PermissionDenied => {
            fremd("webspace_rechte", format!("Der Webspace verweigert das ({was} {pfad}): keine Berechtigung."))
        }
        SftpFehler::Status(s) if s.status_code == SftpStatus::NoSuchFile => fremd("webspace_fehlt", format!("Auf dem Webspace fehlt {pfad}.")),
        SftpFehler::Timeout => zeit_abgelaufen(),
        _ => fremd("webspace_sftp", format!("Der Webspace meldet einen Fehler ({was} {pfad}: {}).", sichtbar(&f.to_string()))),
    }
}

fn verknuepfung(pfad: &str) -> Fehler {
    fremd(
        "webspace_verknuepfung",
        format!("Auf dem Webspace ist {} kein gewöhnlicher Ordner (etwa eine Verknüpfung). Publisher folgt dort keinem Weg nach außen und schreibt nichts. Sieh nach, wer das angelegt hat.", sichtbar(pfad)),
    )
}

fn zu_viele(abs: &str, hoechstens: usize) -> Fehler {
    fremd(
        "webspace_zu_viele",
        format!("In {} liegen mehr Einträge, als Publisher liest (höchstens {hoechstens}). Publisher hat die Verbindung deshalb getrennt. Sieh nach, was dort liegt, etwa im Kundenmenü des Hosters.", sichtbar(abs)),
    )
}

/// Ist das ein absoluter Pfad ohne `.`, `..` und doppelte Schrägstriche (außer `/` selbst), ohne
/// Steuer- und Formatzeichen ([`ist_unsichtbar`])?
pub fn absolut_sicher(p: &str) -> bool {
    p == "/" || (p.starts_with('/') && !p.ends_with('/') && p.len() <= 1024 && p[1..].split('/').all(|t| !t.is_empty() && t != "." && t != ".." && !t.chars().any(ist_unsichtbar)))
}

/// Verbindet Wurzel und relativen Pfad; `rel` leer heißt die Wurzel selbst.
pub fn verbinden_pfad(wurzel: &str, rel: &str) -> Ergebnis<String> {
    if !absolut_sicher(wurzel) { return Err(Fehler::intern(format!("Ungültige Wurzel auf dem Webspace: {wurzel}"))); }
    if rel.is_empty() { return Ok(wurzel.to_string()); }
    if !crate::statik::pfad_sicher(rel) { return Err(Fehler::intern(format!("Ungültiger Pfad auf dem Webspace: {rel}"))); }
    Ok(if wurzel == "/" { format!("/{rel}") } else { format!("{wurzel}/{rel}") })
}

/// Der Ordner über einem Pfad (`a/b/c` → `a/b`, `c` → ``).
pub fn elternordner(rel: &str) -> &str { rel.rsplit_once('/').map_or("", |(o, _)| o) }

fn zufall() -> String {
    use rand::RngCore;
    let mut b = [0u8; 8];
    rand::rngs::OsRng.fill_bytes(&mut b);
    hex::encode(b)
}

/// Ist das der Name einer vorläufigen Datei der Werkstatt (`.publisher-<16 hex>.tmp`)?
pub fn ist_vorlaeufig(name: &str) -> bool {
    name.strip_prefix(VORLAEUFIG).and_then(|r| r.strip_suffix(".tmp")).is_some_and(|z| z.len() == 16 && z.bytes().all(|c| c.is_ascii_hexdigit()))
}

impl Sftp {
    /// Kennt der Server `posix-rename@openssh.com`? `None`, solange nicht versucht.
    pub fn posix_rename(&self) -> Option<bool> { *self.posix_rename.lock().unwrap_or_else(PoisonError::into_inner) }

    fn frist_stand(&self) -> std::sync::MutexGuard<'_, Frist> { self.frist.lock().unwrap_or_else(PoisonError::into_inner) }

    /// Nur im Debug-Bau, für Tests: eine kürzere Frist für diese Verbindung.
    #[cfg(debug_assertions)]
    pub fn frist_setzen(&self, grund: Duration, je_anfrage: Duration) {
        let mut f = self.frist_stand();
        f.grund = grund;
        f.je_anfrage = je_anfrage;
    }

    /// Wartet auf eine Anfrage an den Server, solange die Frist der Verbindung reicht ([`Frist`]).
    /// Gezählt wird nur diese Wartezeit; was die Werkstatt zwischen zwei Anfragen tut (etwa die
    /// Prüfung über HTTPS), zählt nicht. Die Frist wächst auch während der Anfrage mit den
    /// übertragenen Bytes, deshalb wird sie jede Sekunde neu bestimmt.
    async fn frist<F: std::future::Future>(&self, f: F) -> Ergebnis<F::Output> { self.warten(f, true).await }

    /// Wie [`Sftp::frist`] für ein Stück beim Lesen einer Datei: Es zählt nicht als Anfrage, denn
    /// wie oft die Werkstatt liest, bestimmt der Server mit kurzen Antworten. Die Frist wächst nur
    /// mit dem gelesenen Inhalt ([`Sftp::gelesen`]).
    async fn frist_lesen<F: std::future::Future>(&self, f: F) -> Ergebnis<F::Output> { self.warten(f, false).await }

    /// Zählt `n` Bytes gelesenen Inhalt für die Frist.
    fn gelesen(&self, n: usize) { self.zaehler.bytes.fetch_add(n as u64, Ordering::Relaxed); }

    async fn warten<F: std::future::Future>(&self, f: F, anfrage: bool) -> Ergebnis<F::Output> {
        let start = tokio::time::Instant::now();
        let mut f = std::pin::pin!(f);
        if anfrage {
            self.frist_stand().anfragen += 1;
        }
        loop {
            let rest = self.frist_stand().rest(self.zaehler.bytes.load(Ordering::Relaxed), start.elapsed());
            let Some(rest) = rest else {
                let mut st = self.frist_stand();
                if !st.abgelaufen {
                    st.abgelaufen = true;
                    st.verbraucht = st.verbraucht.saturating_add(start.elapsed());
                    tracing::warn!(gewartet_s = st.verbraucht.as_secs(), anfragen = st.anfragen, "Webspace: Frist der Verbindung abgelaufen");
                }
                return Err(Fehler::neu(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "webspace_zeit",
                    "Der Webspace antwortet so langsam, dass Publisher den Lauf abgebrochen hat. Der nächste Lauf versucht es wieder; bleibt es so, frage beim Hoster nach.",
                ));
            };
            tokio::select! {
                r = &mut f => {
                    let mut st = self.frist_stand();
                    st.verbraucht = st.verbraucht.saturating_add(start.elapsed());
                    return Ok(r);
                }
                _ = tokio::time::sleep(rest.min(Duration::from_secs(1))) => {}
            }
        }
    }

    /// Liest die Einträge des Ordners `abs` (ohne `.` und `..`), höchstens `hoechstens`. Der
    /// [`Waechter`] zählt mit und trennt die Verbindung, sobald der Server mehr schickt.
    async fn liste(&self, abs: &str, hoechstens: usize) -> Ergebnis<Vec<Eintrag>> {
        // `.` und `..` zählen beim Server mit.
        *self.zaehler.liste.lock().unwrap_or_else(PoisonError::into_inner) = Some((hoechstens as u64 + 2, LISTE_BYTES_MAX));
        let r = self.frist(self.sftp.read_dir(abs)).await;
        *self.zaehler.liste.lock().unwrap_or_else(PoisonError::into_inner) = None;
        let liste = match r? {
            Ok(l) => l,
            Err(_) if self.zaehler.zu_viel.load(Ordering::SeqCst) => {
                tracing::warn!("SFTP readdir {abs:?}: mehr als {hoechstens} Einträge, Verbindung getrennt");
                return Err(zu_viele(abs, hoechstens));
            }
            Err(f) => return Err(sftp_fehler("readdir", abs, f)),
        };
        let mut aus = Vec::new();
        for e in liste {
            // Namen, die kein UTF-8 sind, kommen hier mit Ersatzzeichen an und gelten nie als
            // eigene Datei.
            let name = e.file_name();
            if name == "." || name == ".." { continue; }
            let m = e.metadata();
            aus.push(Eintrag { name, art: m.file_type().into(), groesse: m.len() });
        }
        if aus.len() > hoechstens { return Err(zu_viele(abs, hoechstens)); }
        Ok(aus)
    }

    /// Der vollständige Pfad, den der Server für `pfad` nennt (`realpath`).
    pub async fn realpath(&self, pfad: &str) -> Ergebnis<String> {
        self.frist(self.sftp.canonicalize(pfad)).await?.map_err(|f| sftp_fehler("realpath", pfad, f))
    }

    /// Die Art von `abs` nach `lstat`, `None`, wenn es nichts gibt.
    pub async fn art(&self, abs: &str) -> Ergebnis<Option<(Art, u64)>> {
        match self.frist(self.sftp.symlink_metadata(abs)).await? {
            Ok(m) => Ok(Some((m.file_type().into(), m.len()))),
            Err(f) if fehlt(&f) => Ok(None),
            Err(f) => Err(sftp_fehler("lstat", abs, f)),
        }
    }

    /// Die Wurzel ist noch derselbe Ordner wie beim Einrichten: `realpath` ergibt sie selbst, und
    /// sie ist ein Ordner.
    pub async fn wurzel_pruefen(&self, wurzel: &str) -> Ergebnis<()> {
        if !absolut_sicher(wurzel) { return Err(Fehler::intern(format!("Ungültige Wurzel auf dem Webspace: {wurzel}"))); }
        let echt = self.realpath(wurzel).await?;
        if echt != wurzel {
            return Err(fremd(
                "wurzel_verschoben",
                format!("Auf dem Webspace führt {wurzel} jetzt nach {}. Publisher schreibt nur in die eingerichteten Ordner und bricht ab. Richte den Webspace neu ein, wenn das so gewollt ist.", sichtbar(&echt)),
            ));
        }
        match self.art(wurzel).await? {
            Some((Art::Ordner, _)) => {
                self.geprueft.lock().unwrap_or_else(PoisonError::into_inner).insert(wurzel.to_string());
                Ok(())
            }
            Some(_) => Err(verknuepfung(wurzel)),
            None => Err(fremd("webspace_fehlt", format!("Auf dem Webspace fehlt der Ordner {wurzel}."))),
        }
    }

    /// Legt `rel` unter der Wurzel an, Ordner für Ordner, und prüft jeden mit `lstat`. Die Wurzel
    /// selbst muss vorher mit [`Sftp::wurzel_pruefen`] geprüft sein.
    pub async fn ordner_sicherstellen(&self, wurzel: &str, rel: &str, rechte: u32) -> Ergebnis<()> {
        if !self.geprueft.lock().unwrap_or_else(PoisonError::into_inner).contains(wurzel) {
            return Err(Fehler::intern(format!("Die Wurzel {wurzel} ist nicht geprüft.")));
        }
        if rel.is_empty() { return Ok(()); }
        verbinden_pfad(wurzel, rel)?;
        let mut weg = String::new();
        for teil in rel.split('/') {
            if !weg.is_empty() { weg.push('/'); }
            weg.push_str(teil);
            let abs = verbinden_pfad(wurzel, &weg)?;
            if self.geprueft.lock().unwrap_or_else(PoisonError::into_inner).contains(&abs) { continue; }
            match self.art(&abs).await? {
                Some((Art::Ordner, _)) => {}
                Some(_) => return Err(verknuepfung(&abs)),
                None => {
                    if let Err(f) = self.frist(self.sftp.create_dir(abs.as_str())).await? {
                        // Gleichzeitig angelegt? Dann muss es jetzt ein Ordner sein.
                        if !matches!(self.art(&abs).await?, Some((Art::Ordner, _))) { return Err(sftp_fehler("mkdir", &abs, f)); }
                    }
                    match self.art(&abs).await? {
                        Some((Art::Ordner, _)) => {}
                        _ => return Err(verknuepfung(&abs)),
                    }
                    // Die Rechte unabhängig von der umask des Servers.
                    let attrs = FileAttributes { permissions: Some(rechte), ..Default::default() };
                    self.frist(self.sftp.set_metadata(abs.as_str(), attrs)).await?.map_err(|f| sftp_fehler("chmod", &abs, f))?;
                }
            }
            self.geprueft.lock().unwrap_or_else(PoisonError::into_inner).insert(abs);
        }
        Ok(())
    }

    /// Schreibt `rel` unteilbar aus `quelle`: vorläufige Datei, Größe und Prüfsumme prüfen, dann
    /// das Ziel ersetzen. Ordner auf dem Weg entstehen mit `rechte_ordner`.
    pub async fn schreiben(&self, wurzel: &str, rel: &str, quelle: &mut (impl AsyncRead + Unpin), groesse: u64, sha256: &str, rechte_ordner: u32) -> Ergebnis<Ersetzt> {
        self.schreiben_mit_rechten(wurzel, rel, quelle, groesse, sha256, rechte_ordner, RECHTE_DATEI).await
    }

    /// Wie [`Sftp::schreiben`], die Datei mit den Rechten `rechte_datei`. Weichen sie von
    /// [`RECHTE_DATEI`] ab, setzt die Werkstatt sie gleich nach dem Anlegen der vorläufigen Datei
    /// ausdrücklich, unabhängig von der umask des Servers, bevor ein Byte geschrieben wird.
    #[allow(clippy::too_many_arguments)]
    pub async fn schreiben_mit_rechten(&self, wurzel: &str, rel: &str, quelle: &mut (impl AsyncRead + Unpin), groesse: u64, sha256: &str, rechte_ordner: u32, rechte_datei: u32) -> Ergebnis<Ersetzt> {
        let ziel = verbinden_pfad(wurzel, rel)?;
        if rel.is_empty() { return Err(Fehler::intern("Eine Datei braucht einen Namen.")); }
        self.ordner_sicherstellen(wurzel, elternordner(rel), rechte_ordner).await?;
        match self.art(&ziel).await? {
            None | Some((Art::Datei, _)) => {}
            Some(_) => return Err(verknuepfung(&ziel)),
        }
        let ordner = verbinden_pfad(wurzel, elternordner(rel))?;
        let vorlaeufig = if ordner == "/" { format!("/{VORLAEUFIG}{}.tmp", zufall()) } else { format!("{ordner}/{VORLAEUFIG}{}.tmp", zufall()) };
        let ergebnis = self.vorlaeufig_schreiben(&vorlaeufig, quelle, groesse, sha256, rechte_datei).await;
        let ergebnis = match ergebnis {
            Ok(()) => self.ersetzen(&vorlaeufig, &ziel).await,
            Err(f) => Err(f),
        };
        if ergebnis.is_err() {
            // Auch nach abgelaufener Frist ein kurzer Versuch; was liegen bleibt, entfernt der
            // nächste Lauf (`.publisher-*.tmp`).
            let _ = tokio::time::timeout(FRIST_SCHLIESSEN, self.sftp.remove_file(vorlaeufig.as_str())).await;
        }
        ergebnis
    }

    async fn vorlaeufig_schreiben(&self, pfad: &str, quelle: &mut (impl AsyncRead + Unpin), groesse: u64, sha256: &str, rechte: u32) -> Ergebnis<()> {
        let attrs = FileAttributes { permissions: Some(rechte), ..Default::default() };
        let mut datei = self
            .frist(self.sftp.open_with_flags_and_attributes(pfad, OpenFlags::CREATE | OpenFlags::EXCLUDE | OpenFlags::WRITE | OpenFlags::TRUNCATE, attrs))
            .await?
            .map_err(|f| sftp_fehler("open", pfad, f))?;
        if rechte != RECHTE_DATEI {
            let attrs = FileAttributes { permissions: Some(rechte), ..Default::default() };
            self.frist(self.sftp.set_metadata(pfad, attrs)).await?.map_err(|f| sftp_fehler("chmod", pfad, f))?;
        }
        let mut h = Sha256::new();
        let mut n = 0u64;
        let mut puffer = vec![0u8; PUFFER];
        loop {
            let k = quelle.read(&mut puffer).await?;
            if k == 0 { break; }
            h.update(&puffer[..k]);
            n += k as u64;
            if n > groesse { break; }
            self.frist(datei.write_all(&puffer[..k])).await?.map_err(|f| sftp_fehler("write", pfad, f.into()))?;
        }
        self.frist(datei.shutdown()).await?.map_err(|f| sftp_fehler("close", pfad, f.into()))?;
        if n != groesse || hex::encode(h.finalize()) != sha256 {
            return Err(Fehler::intern(format!("Eine Datei der Website hat sich bei der Übertragung verändert ({pfad}). Veröffentliche die Website noch einmal.")));
        }
        let oben = self.frist(self.sftp.metadata(pfad)).await?.map_err(|f| sftp_fehler("stat", pfad, f))?;
        if oben.size.is_some_and(|s| s != groesse) {
            return Err(fremd("webspace_sftp", format!("Auf dem Webspace kam {pfad} nicht vollständig an.")));
        }
        Ok(())
    }

    async fn ersetzen(&self, von: &str, nach: &str) -> Ergebnis<Ersetzt> {
        let bekannt = self.posix_rename();
        if bekannt != Some(false) {
            match self.frist(self.sftp.posix_rename(von, nach)).await? {
                Ok(true) => {
                    *self.posix_rename.lock().unwrap_or_else(PoisonError::into_inner) = Some(true);
                    return Ok(Ersetzt::Unteilbar);
                }
                Ok(false) => *self.posix_rename.lock().unwrap_or_else(PoisonError::into_inner) = Some(false),
                Err(f) => return Err(sftp_fehler("posix-rename", nach, f)),
            }
        }
        // Ohne die Erweiterung ersetzt die Werkstatt nur mit einer Lücke: erst löschen, dann
        // umbenennen. Für die Dateien, ohne die die Website ungeschützt dastünde, nie.
        let name = nach.rsplit('/').next().unwrap_or(nach);
        if NUR_UNTEILBAR.contains(&name) && self.art(nach).await?.is_some() {
            tracing::warn!("Webspace: {nach:?} nicht ersetzt, der Server kennt posix-rename nicht");
            return Err(fremd(
                "webspace_ohne_posix_rename",
                format!(
                    "Der Webspace kann {name} nicht ohne Lücke ersetzen: Er kennt „posix-rename“ nicht. Einen Augenblick lang stünde die Website dann ohne diese Datei da, und Publisher ersetzt sie deshalb nicht. Die bisherige liegt unverändert auf dem Webspace. Frage beim Hoster nach SFTP mit „posix-rename@openssh.com“ (OpenSSH kennt es)."
                ),
            ));
        }
        let geloescht = match self.frist(self.sftp.remove_file(nach)).await? {
            Ok(()) => true,
            Err(f) if fehlt(&f) => false,
            Err(f) => return Err(sftp_fehler("remove", nach, f)),
        };
        self.frist(self.sftp.rename(von, nach)).await?.map_err(|f| sftp_fehler("rename", nach, f))?;
        Ok(if geloescht { Ersetzt::MitLuecke } else { Ersetzt::Neu })
    }

    /// Schreibt Bytes unteilbar (kleine Dateien).
    pub async fn schreiben_bytes(&self, wurzel: &str, rel: &str, bytes: &[u8], rechte_ordner: u32) -> Ergebnis<Ersetzt> {
        let sha = hex::encode(Sha256::digest(bytes));
        let mut q = bytes;
        self.schreiben(wurzel, rel, &mut q, bytes.len() as u64, &sha, rechte_ordner).await
    }

    /// Die Einträge eines Ordners unter der Wurzel (ohne `.` und `..`), höchstens
    /// [`AUFLISTEN_MAX`]. Fehlt der Ordner, ist die Liste leer.
    pub async fn auflisten(&self, wurzel: &str, rel: &str) -> Ergebnis<Vec<Eintrag>> { self.auflisten_hoechstens(wurzel, rel, AUFLISTEN_MAX).await }

    /// Wie [`Sftp::auflisten`], höchstens `hoechstens` Einträge; mehr bricht mit
    /// `webspace_zu_viele` ab, und die Verbindung ist danach getrennt.
    pub async fn auflisten_hoechstens(&self, wurzel: &str, rel: &str, hoechstens: usize) -> Ergebnis<Vec<Eintrag>> {
        let abs = verbinden_pfad(wurzel, rel)?;
        match self.art(&abs).await? {
            None => return Ok(Vec::new()),
            Some((Art::Ordner, _)) => {}
            Some(_) => return Err(verknuepfung(&abs)),
        }
        let mut aus = self.liste(&abs, hoechstens).await?;
        aus.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(aus)
    }

    /// Liest eine gewöhnliche Datei von höchstens `hoechstens` Bytes.
    pub async fn lesen(&self, wurzel: &str, rel: &str, hoechstens: u64) -> Ergebnis<Vec<u8>> {
        let abs = verbinden_pfad(wurzel, rel)?;
        match self.art(&abs).await? {
            Some((Art::Datei, g)) if g <= hoechstens => {}
            Some((Art::Datei, _)) => return Err(fremd("webspace_zu_gross", format!("Auf dem Webspace ist {abs} größer als erwartet."))),
            Some(_) => return Err(verknuepfung(&abs)),
            None => return Err(fremd("webspace_fehlt", format!("Auf dem Webspace fehlt {abs}."))),
        }
        let datei = self.frist(self.sftp.open_with_flags(abs.as_str(), OpenFlags::READ)).await?.map_err(|f| sftp_fehler("open", &abs, f))?;
        let mut inhalt = Vec::new();
        let r = self.frist_lesen(datei.take(hoechstens + 1).read_to_end(&mut inhalt)).await;
        self.gelesen(inhalt.len());
        r?.map_err(|f| sftp_fehler("read", &abs, f.into()))?;
        if inhalt.len() as u64 > hoechstens { return Err(fremd("webspace_zu_gross", format!("Auf dem Webspace ist {abs} größer als erwartet."))); }
        Ok(inhalt)
    }

    /// Lädt die gewöhnliche Datei `rel` (höchstens `hoechstens` Bytes) in die neue Datei `ziel` auf
    /// diesem Rechner, ohne einer Verknüpfung zu folgen: Jeder Ordner auf dem Weg unter der Wurzel
    /// und die Datei selbst werden vorher mit `lstat` geprüft, und gelesen werden höchstens
    /// `hoechstens` + 1 Bytes. Gibt es `ziel` schon, bricht es ab; wird die Datei unterwegs zu groß,
    /// verschwindet `ziel` wieder. Liefert Größe und SHA-256.
    pub async fn herunterladen(&self, wurzel: &str, rel: &str, ziel: &std::path::Path, hoechstens: u64) -> Ergebnis<(u64, String)> {
        if rel.is_empty() { return Err(Fehler::intern("Eine Datei braucht einen Namen.")); }
        let abs = verbinden_pfad(wurzel, rel)?;
        let mut weg = String::new();
        for teil in elternordner(rel).split('/').filter(|t| !t.is_empty()) {
            if !weg.is_empty() { weg.push('/'); }
            weg.push_str(teil);
            let o = verbinden_pfad(wurzel, &weg)?;
            match self.art(&o).await? {
                Some((Art::Ordner, _)) => {}
                Some(_) => return Err(verknuepfung(&o)),
                None => return Err(fremd("webspace_fehlt", format!("Auf dem Webspace fehlt der Ordner {o}."))),
            }
        }
        let zu_gross = || fremd("webspace_zu_gross", format!("Auf dem Webspace ist {abs} größer als erlaubt ({} MiB).", hoechstens / (1024 * 1024)));
        match self.art(&abs).await? {
            Some((Art::Datei, g)) if g <= hoechstens => {}
            Some((Art::Datei, _)) => return Err(zu_gross()),
            Some(_) => return Err(verknuepfung(&abs)),
            None => return Err(fremd("webspace_fehlt", format!("Auf dem Webspace fehlt {abs}."))),
        }
        let quelle = self.frist(self.sftp.open_with_flags(abs.as_str(), OpenFlags::READ)).await?.map_err(|f| sftp_fehler("open", &abs, f))?;
        let mut o = tokio::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        o.mode(0o600);
        let mut datei = o.open(ziel).await?;
        let r = async {
            let mut quelle = quelle.take(hoechstens.saturating_add(1));
            let mut h = Sha256::new();
            let mut n = 0u64;
            let mut puffer = vec![0u8; PUFFER];
            loop {
                let k = self.frist_lesen(quelle.read(&mut puffer)).await?.map_err(|f| sftp_fehler("read", &abs, f.into()))?;
                self.gelesen(k);
                if k == 0 { break; }
                n += k as u64;
                if n > hoechstens { return Err(zu_gross()); }
                h.update(&puffer[..k]);
                datei.write_all(&puffer[..k]).await?;
            }
            datei.flush().await?;
            datei.sync_all().await?;
            Ok((n, hex::encode(h.finalize())))
        }
        .await;
        drop(datei);
        if r.is_err() { let _ = tokio::fs::remove_file(ziel).await; }
        r
    }

    /// Größe und SHA-256 einer gewöhnlichen Datei, ohne sie ganz zu halten; gelesen werden
    /// höchstens `hoechstens` + 1 Bytes (eine größere Datei passt so nie). `None`, wenn es sie
    /// nicht gibt.
    pub async fn pruefsumme(&self, wurzel: &str, rel: &str, hoechstens: u64) -> Ergebnis<Option<(u64, String)>> {
        let abs = verbinden_pfad(wurzel, rel)?;
        match self.art(&abs).await? {
            None => return Ok(None),
            Some((Art::Datei, _)) => {}
            Some(_) => return Err(verknuepfung(&abs)),
        }
        let datei = self.frist(self.sftp.open_with_flags(abs.as_str(), OpenFlags::READ)).await?.map_err(|f| sftp_fehler("open", &abs, f))?;
        let mut datei = datei.take(hoechstens.saturating_add(1));
        let mut h = Sha256::new();
        let mut n = 0u64;
        let mut puffer = vec![0u8; PUFFER];
        loop {
            let k = self.frist_lesen(datei.read(&mut puffer)).await?.map_err(|f| sftp_fehler("read", &abs, f.into()))?;
            self.gelesen(k);
            if k == 0 { break; }
            h.update(&puffer[..k]);
            n += k as u64;
        }
        Ok(Some((n, hex::encode(h.finalize()))))
    }

    /// Alles unter `rel`, rekursiv und ohne einer Verknüpfung zu folgen: Jeder Ordner wird vor dem
    /// Auflisten mit `lstat` geprüft. Die Namen sind Pfade relativ zu `rel`, Eltern vor Kindern.
    /// Namen darunter dürfen alles außer `/` enthalten (fremde Dateien in der Quarantäne). Mehr
    /// als `hoechstens` Einträge oder mehr als 64 Ebenen brechen ab. Fehlt `rel`, ist die Liste
    /// leer.
    pub async fn baum(&self, wurzel: &str, rel: &str, hoechstens: usize) -> Ergebnis<Vec<Eintrag>> {
        let start = verbinden_pfad(wurzel, rel)?;
        match self.art(&start).await? {
            None => return Ok(Vec::new()),
            Some((Art::Ordner, _)) => {}
            Some(_) => return Err(verknuepfung(&start)),
        }
        let mut aus = Vec::new();
        let mut offen: Vec<(String, String, usize)> = vec![(start, String::new(), 0)];
        let zu_viele_darunter = || Ok::<_, Fehler>(fremd("webspace_zu_viele", format!("Unter {} liegen mehr als {hoechstens} Einträge.", sichtbar(&verbinden_pfad(wurzel, rel)?))));
        while let Some((abs, r, tiefe)) = offen.pop() {
            if tiefe > 0 && !matches!(self.art(&abs).await?, Some((Art::Ordner, _))) { return Err(verknuepfung(&abs)); }
            // Jeder Ordner bekommt, was vom Ganzen noch übrig ist.
            let mut liste = match self.liste(&abs, hoechstens - aus.len()).await {
                Err(f) if f.code == "webspace_zu_viele" => return Err(zu_viele_darunter()?),
                r => r?,
            };
            liste.sort_by(|a, b| a.name.cmp(&b.name));
            let mut kinder = Vec::new();
            for e in liste {
                let name = e.name;
                if name.is_empty() || name.contains(['/', '\0']) {
                    return Err(fremd("webspace_name", format!("In {} liegt ein Eintrag mit einem ungültigen Namen.", sichtbar(&abs))));
                }
                let kind = if r.is_empty() { name.clone() } else { format!("{r}/{name}") };
                if e.art == Art::Ordner {
                    if tiefe >= 64 { return Err(fremd("webspace_zu_tief", format!("Unter {} liegen mehr als 64 Ebenen von Ordnern.", sichtbar(&abs)))); }
                    kinder.push((if abs == "/" { format!("/{name}") } else { format!("{abs}/{name}") }, kind.clone(), tiefe + 1));
                }
                aus.push(Eintrag { name: kind, art: e.art, groesse: e.groesse });
                if aus.len() > hoechstens { return Err(zu_viele_darunter()?); }
            }
            offen.extend(kinder.into_iter().rev());
        }
        Ok(aus)
    }

    /// Entfernt einen Ordner mit allem darin endgültig (Quarantäne), ohne einer Verknüpfung zu
    /// folgen: Eine Verknüpfung darin verschwindet selbst, ihr Ziel bleibt. Nie die Wurzel.
    /// Antwort: Zahl der entfernten Einträge ohne den Ordner selbst. `None`, wenn es ihn nicht gab.
    pub async fn ordner_entfernen(&self, wurzel: &str, rel: &str, hoechstens: usize) -> Ergebnis<Option<usize>> {
        if rel.is_empty() { return Err(Fehler::intern("Die Wurzel wird nie gelöscht.")); }
        let abs = verbinden_pfad(wurzel, rel)?;
        if self.art(&abs).await?.is_none() { return Ok(None); }
        let liste = self.baum(wurzel, rel, hoechstens).await?;
        let kind = |n: &str| format!("{abs}/{n}");
        for e in liste.iter().filter(|e| e.art != Art::Ordner) {
            let p = kind(&e.name);
            match self.frist(self.sftp.remove_file(p.as_str())).await? {
                Ok(()) => {}
                Err(f) if fehlt(&f) => {}
                Err(f) => return Err(sftp_fehler("remove", &p, f)),
            }
        }
        let mut ordner: Vec<&Eintrag> = liste.iter().filter(|e| e.art == Art::Ordner).collect();
        ordner.sort_by_key(|e| std::cmp::Reverse(e.name.matches('/').count()));
        for e in ordner {
            let p = kind(&e.name);
            self.frist(self.sftp.remove_dir(p.as_str())).await?.map_err(|f| sftp_fehler("rmdir", &p, f))?;
        }
        self.frist(self.sftp.remove_dir(abs.as_str())).await?.map_err(|f| sftp_fehler("rmdir", &abs, f))?;
        self.geprueft.lock().unwrap_or_else(PoisonError::into_inner).retain(|p| p != &abs && !p.starts_with(&format!("{abs}/")));
        Ok(Some(liste.len()))
    }

    /// Löscht eine Datei (keine Ordner). `false`, wenn es sie nicht gab.
    pub async fn loeschen(&self, wurzel: &str, rel: &str) -> Ergebnis<bool> {
        let abs = verbinden_pfad(wurzel, rel)?;
        if rel.is_empty() { return Err(Fehler::intern("Die Wurzel wird nie gelöscht.")); }
        match self.art(&abs).await? {
            None => return Ok(false),
            Some((Art::Ordner, _)) => return Err(Fehler::intern(format!("{} ist ein Ordner.", sichtbar(&abs)))),
            Some(_) => {}
        }
        match self.frist(self.sftp.remove_file(abs.as_str())).await? {
            Ok(()) => Ok(true),
            Err(f) if fehlt(&f) => Ok(false),
            Err(f) => Err(sftp_fehler("remove", &abs, f)),
        }
    }

    /// Entfernt einen leeren Ordner; `false`, wenn er nicht leer ist oder fehlt. Nie die Wurzel.
    pub async fn ordner_entfernen_wenn_leer(&self, wurzel: &str, rel: &str) -> Ergebnis<bool> {
        if rel.is_empty() { return Ok(false); }
        let abs = verbinden_pfad(wurzel, rel)?;
        match self.art(&abs).await? {
            Some((Art::Ordner, _)) => {}
            _ => return Ok(false),
        }
        let leer = self.auflisten(wurzel, rel).await?.is_empty();
        if !leer { return Ok(false); }
        match self.frist(self.sftp.remove_dir(abs.as_str())).await? {
            Ok(()) => {
                self.geprueft.lock().unwrap_or_else(PoisonError::into_inner).remove(&abs);
                Ok(true)
            }
            Err(_) => Ok(false),
        }
    }

    /// Verschiebt einen Eintrag (Datei oder Ordner) an einen Ort, an dem noch nichts liegt, auch
    /// in eine andere Wurzel (Quarantäne). Ordner auf dem Weg zum Ziel entstehen mit `rechte`.
    pub async fn verschieben(&self, von: (&str, &str), nach: (&str, &str), rechte: u32) -> Ergebnis<()> {
        let a = verbinden_pfad(von.0, von.1)?;
        let b = verbinden_pfad(nach.0, nach.1)?;
        if von.1.is_empty() || nach.1.is_empty() { return Err(Fehler::intern("Eine Wurzel wird nie verschoben.")); }
        self.ordner_sicherstellen(nach.0, elternordner(nach.1), rechte).await?;
        if self.art(&b).await?.is_some() { return Err(Fehler::intern(format!("{} gibt es schon.", sichtbar(&b)))); }
        self.frist(self.sftp.rename(a.as_str(), b.as_str())).await?.map_err(|f| sftp_fehler("rename", &a, f))?;
        self.geprueft.lock().unwrap_or_else(PoisonError::into_inner).retain(|p| p != &a && !p.starts_with(&format!("{a}/")));
        Ok(())
    }

    /// Schließt SFTP und die SSH-Verbindung, auch bei einem Server, der nicht mehr antwortet,
    /// nach höchstens [`FRIST_SCHLIESSEN`] je Schritt.
    pub async fn schliessen(self) {
        let _ = tokio::time::timeout(FRIST_SCHLIESSEN, self.sftp.close()).await;
        let _ = tokio::time::timeout(FRIST_SCHLIESSEN, self.ssh.disconnect(russh::Disconnect::ByApplication, "", "de")).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ziele_und_benutzer() {
        assert_eq!(Ziel::neu(" SFTP.Example.org ", 22).unwrap(), Ziel { host: "sftp.example.org".into(), port: 22 });
        assert_eq!(Ziel::neu("[2001:db8::1]", 2222).unwrap().host, "2001:db8::1");
        assert_eq!(Ziel::neu("192.0.2.7", 22).unwrap().host, "192.0.2.7");
        for falsch in ["", "a b", "-x.org", "x..org", "x.org/", "user@x.org", "x.org:22", &"a".repeat(64)] {
            assert!(Ziel::neu(falsch, 22).is_err(), "{falsch:?}");
        }
        assert!(Ziel::neu("x.org", 0).is_err());
        assert_eq!(benutzer_pruefen(" web123 ").unwrap(), "web123");
        for falsch in ["", "a b", "a\nb", &"a".repeat(101)] { assert!(benutzer_pruefen(falsch).is_err(), "{falsch:?}"); }
    }

    #[test]
    fn pfade() {
        assert!(absolut_sicher("/") && absolut_sicher("/home/kunde/html"));
        for falsch in ["", "html", "/home/", "//x", "/a/../b", "/a/./b", "/a\nb"] { assert!(!absolut_sicher(falsch), "{falsch:?}"); }
        assert_eq!(verbinden_pfad("/html", "").unwrap(), "/html");
        assert_eq!(verbinden_pfad("/html", "medien/a.png").unwrap(), "/html/medien/a.png");
        assert_eq!(verbinden_pfad("/", "index.html").unwrap(), "/index.html");
        for falsch in ["../x", "a/../../x", "/etc/passwd", "a//b", "a\\b"] { assert!(verbinden_pfad("/html", falsch).is_err(), "{falsch:?}"); }
        assert!(verbinden_pfad("html", "a").is_err());
        assert_eq!(elternordner("a/b/c.html"), "a/b");
        assert_eq!(elternordner("c.html"), "");
        assert!(ist_vorlaeufig(".publisher-0123456789abcdef.tmp"));
        for n in [".publisher-0123.tmp", "publisher-0123456789abcdef.tmp", ".publisher-0123456789abcdeg.tmp", ".publisher-0123456789abcdef"] { assert!(!ist_vorlaeufig(n), "{n}"); }
    }

    #[test]
    fn namen_sichtbar() {
        assert_eq!(sichtbar("index.html"), "index.html");
        assert!(matches!(sichtbar("ä ö ü.html"), Cow::Borrowed(_)));
        assert_eq!(sichtbar("bild\u{202e}gpj.php"), "bild\\u{202e}gpj.php");
        assert_eq!(sichtbar("a\nb\u{7}\u{2066}c\u{2069}\u{200b}\u{feff}\u{2028}"), "a\\u{a}b\\u{7}\\u{2066}c\\u{2069}\\u{200b}\\u{feff}\\u{2028}");
        assert_eq!(sichtbar("\u{e0041}"), "\\u{e0041}");
        for c in ['\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{ad}', '\u{61c}', '\u{9f}'] {
            assert!(ist_unsichtbar(c), "{:x}", c as u32);
        }
        for c in ['a', 'ß', '€', ' ', '\u{301}', 'ـ'] { assert!(!ist_unsichtbar(c), "{:x}", c as u32); }
        assert!(!absolut_sicher("/home/kunde/ht\u{202e}lm") && !absolut_sicher("/home/\u{200b}html"));
    }

    /// Der Wächter liest Pakete mit, die in beliebigen Stücken ankommen, und zählt nur
    /// NAME-Antworten, während eine Liste läuft.
    #[test]
    fn waechter_zaehlt_namen() {
        fn paket(typ: u8, koerper: &[u8]) -> Vec<u8> {
            let mut p = ((koerper.len() + 1) as u32).to_be_bytes().to_vec();
            p.push(typ);
            p.extend_from_slice(koerper);
            p
        }
        fn name(anzahl: u32, rest: usize) -> Vec<u8> {
            let mut k = 7u32.to_be_bytes().to_vec();
            k.extend_from_slice(&anzahl.to_be_bytes());
            k.extend(std::iter::repeat_n(b'x', rest));
            paket(SSH_FXP_NAME, &k)
        }
        let z = Arc::new(Zaehler::default());
        let mut w = Waechter::neu((), z.clone());
        let mut strom = [paket(103, b"daten"), name(1, 30), paket(101, &[0; 20])].concat();
        // Ohne laufende Liste zählt nichts.
        assert!(w.mitlesen(&strom));
        *z.liste.lock().unwrap() = Some((5, 10_000));
        strom = [name(2, 100), paket(102, b"h"), name(3, 7), name(0, 0)].concat();
        for stueck in strom.chunks(3) { assert!(w.mitlesen(stueck)); }
        assert_eq!(z.liste.lock().unwrap().map(|(e, _)| e), Some(0));
        assert!(!w.mitlesen(&name(1, 0)), "ein Eintrag zu viel");
        // Zu viele Bytes, auch mit wenigen Einträgen.
        let mut w = Waechter::neu((), z.clone());
        *z.liste.lock().unwrap() = Some((100, 50));
        assert!(!w.mitlesen(&name(1, 100)));
    }

    #[test]
    fn frist_waechst_mit_der_arbeit() {
        let f = Frist { grund: Duration::from_secs(10), je_anfrage: Duration::from_millis(250), anfragen: 4, verbraucht: Duration::from_secs(5), abgelaufen: false };
        assert_eq!(f.rest(0, Duration::ZERO), Some(Duration::from_secs(6)));
        assert_eq!(f.rest(FRIST_BYTES_JE_S * 2, Duration::from_secs(1)), Some(Duration::from_secs(7)));
        assert_eq!(f.rest(0, Duration::from_secs(6)), None);
        assert_eq!(Frist { abgelaufen: true, ..f }.rest(u64::MAX, Duration::ZERO), None);
        // Wie viel Arbeit auch anfällt: höchstens sechs Stunden (Nachprüfung N-2).
        let viel = Frist { anfragen: u64::MAX, verbraucht: Duration::ZERO, ..f };
        assert_eq!(viel.rest(u64::MAX, Duration::ZERO), Some(FRIST_HOECHSTENS));
        assert_eq!(viel.rest(u64::MAX, FRIST_HOECHSTENS), None);
        // Eine längere Grundfrist (nur in Tests) bleibt, was sie ist.
        let lang = Frist { grund: FRIST_HOECHSTENS * 2, ..viel };
        assert_eq!(lang.rest(0, Duration::ZERO), Some(FRIST_HOECHSTENS * 2));
    }

    /// Was der Server schickt, verlängert die Frist nicht, was die Werkstatt schickt, schon
    /// (Nachprüfung N-2: Füllpakete hielten die Verbindung sonst ewig offen).
    #[tokio::test]
    async fn nur_eigene_bytes_verlaengern_die_frist() {
        let z = Arc::new(Zaehler::default());
        let vom_server = [0u8, 0, 0, 5, 101, 0, 0, 0, 9].repeat(1000);
        let mut w = Waechter::neu(&vom_server[..], z.clone());
        let mut gelesen = Vec::new();
        w.read_to_end(&mut gelesen).await.unwrap();
        assert_eq!(gelesen.len(), vom_server.len());
        assert_eq!(z.bytes.load(Ordering::Relaxed), 0);
        let mut w = Waechter::neu(Vec::new(), z.clone());
        w.write_all(&[7; 4096]).await.unwrap();
        assert_eq!(z.bytes.load(Ordering::Relaxed), 4096);
    }

    #[test]
    fn ssh_schluessel_aus_32_bytes() {
        let roh = ssh_schluessel_erzeugen();
        let k = ssh_schluessel(&roh).unwrap();
        let zeile = ssh_oeffentlich(&k);
        assert!(zeile.starts_with("ssh-ed25519 AAAA") && zeile.ends_with(KOMMENTAR), "{zeile}");
        // Dieselben Bytes, derselbe Schlüssel.
        assert_eq!(ssh_oeffentlich(&ssh_schluessel(&roh).unwrap()), zeile);
        assert!(ssh_schluessel(&[1u8; 31]).is_err());
        // Der Host-Schlüssel in OpenSSH-Form, ohne Kommentar, mit Fingerabdruck wie ssh-keygen -l.
        let h = HostSchluessel::aus(k.public_key());
        assert_eq!(h.art, "ssh-ed25519");
        assert!(h.fingerabdruck.starts_with("SHA256:") && !h.fingerabdruck.ends_with('='), "{}", h.fingerabdruck);
        assert!(!h.openssh.contains(KOMMENTAR));
        assert_eq!(HostSchluessel::von(&h.openssh).unwrap(), h);
        assert!(HostSchluessel::lesen("ssh-ed25519 kaputt").is_err());
        assert!(!format!("{:?}", Anmeldung::Passwort(Zeroizing::new("geheim".into()))).contains("geheim"));
    }
}
