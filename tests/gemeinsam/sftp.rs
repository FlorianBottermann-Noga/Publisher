//! Ein SFTP-Server für die Tests (docs/UMBAU.md › 12.3, Testumgebung), mit russh.
//!
//! Er bedient einen Ordner als `/` und verhält sich wie OpenSSH, soweit Publisher es braucht:
//! `rename` ersetzt nie ein vorhandenes Ziel, `posix-rename@openssh.com` schon (abschaltbar),
//! `readdir` und `lstat` sehen Verknüpfungen. Für die Angriffsproben täuscht er Verknüpfungen vor
//! ([`Probeserver::verknuepfung`]: `lstat` meldet eine, `realpath` führt anderswohin), wechselt auf
//! Wunsch den Host-Schlüssel und lässt nach n Schreibanfragen jede weitere scheitern, wie eine
//! abgerissene Verbindung. Ordner lassen sich gegen Anlegen sperren ([`Probeserver::schreibschutz`]),
//! und SFTP kann in einem anderen Ordner als `/` beginnen ([`Probeserver::start`]). Wie ein
//! böswilliger Server setzt er auf Wunsch die Liste eines Ordners endlos fort
//! ([`Probeserver::endlos`]) oder beantwortet jede Anfrage erst nach einer Weile
//! ([`Probeserver::verzoegern`]). Wie OpenSSH nimmt er auf Wunsch die Schlüssel aus
//! `.ssh/authorized_keys` im Startordner an ([`Probeserver::heim_schluessel`]). Er hört nur auf 127.0.0.1. Derselbe Code steckt im Prüfserver
//! (`src/bin/pruefserver.rs` mit `--webspace`, nur mit dem Merkmal `pruefserver`).

#![allow(dead_code)]

use russh::keys::{PrivateKey, PublicKey};
use russh::server::{Auth, Msg, PublicKeyOffer, Session, VerifiedPublicKey};
use russh::{Channel, ChannelId};
use russh_sftp::protocol::{Attrs, Data, File, FileAttributes, Handle, Name, OpenFlags, Packet, SftpHandle, SftpString, Status, StatusCode, Version};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const DIR: u32 = 0o040000;
const REG: u32 = 0o100000;
const LNK: u32 = 0o120000;

/// Wer sich anmelden darf.
#[derive(Clone, Debug, Default)]
pub struct Zugang {
    pub benutzer: String,
    pub passwort: Option<String>,
    pub schluessel: Option<PublicKey>,
}

struct Gemeinsam {
    basis: PathBuf,
    host: Mutex<PrivateKey>,
    zugang: Mutex<Zugang>,
    posix_rename: AtomicBool,
    /// Virtuelle Pfade, die als Verknüpfung gelten, und wohin `realpath` sie führt.
    verknuepfungen: Mutex<HashMap<String, String>>,
    /// Nach so vielen Schreibanfragen scheitert jede weitere (`None`: nie).
    grenze: Mutex<Option<usize>>,
    schreibanfragen: AtomicUsize,
    /// Was der Server getan hat: `mkdir /a`, `rename /a /b`, `posix-rename /a /b`, `remove /a`,
    /// `rmdir /a`, `chmod /a 755`.
    protokoll: Mutex<Vec<String>>,
    anmeldungen: AtomicUsize,
    /// Ordner, in denen nichts angelegt werden darf.
    gesperrt: Mutex<HashSet<String>>,
    /// Wo SFTP beginnt (`realpath .`).
    start: Mutex<String>,
    /// Ordner, deren Liste nie endet: `readdir` bringt immer weitere erfundene Einträge.
    endlos: Mutex<HashSet<String>>,
    /// Einträge, die `readdir` aus endlosen Listen geliefert hat.
    endlos_geliefert: AtomicUsize,
    /// So lange wartet der Server vor jeder Antwort.
    verzoegerung: Mutex<Option<std::time::Duration>>,
    /// Auch die Schlüssel aus `.ssh/authorized_keys` im Startordner gelten.
    heim_schluessel: AtomicBool,
    /// Dateien, die der Server nicht lesen lässt (`open` zum Lesen: keine Berechtigung).
    unlesbar: Mutex<HashSet<String>>,
}

impl Gemeinsam {
    fn notieren(&self, s: String) { self.protokoll.lock().unwrap().push(s); }

    /// Der Ordner auf der Platte zu einem Pfad des Servers; `None` bei `..` oder Unsinn.
    fn platte(&self, pfad: &str) -> Option<PathBuf> {
        let p = normal(pfad)?;
        let mut d = self.basis.clone();
        for t in p.split('/').filter(|t| !t.is_empty()) { d.push(t); }
        Some(d)
    }

    fn ist_verknuepfung(&self, pfad: &str) -> bool { normal(pfad).is_some_and(|p| self.verknuepfungen.lock().unwrap().contains_key(&p)) }

    /// Darf sich `user` mit `k` anmelden?
    fn schluessel_passt(&self, user: &str, k: &PublicKey) -> bool {
        let z = self.zugang.lock().unwrap().clone();
        if user != z.benutzer { return false; }
        if z.schluessel.as_ref().is_some_and(|s| s.key_data() == k.key_data()) { return true; }
        if !self.heim_schluessel.load(Ordering::SeqCst) { return false; }
        let start = self.start.lock().unwrap().clone();
        let Some(datei) = self.platte(&format!("{start}/.ssh/authorized_keys")) else { return false };
        let text = std::fs::read_to_string(datei).unwrap_or_default();
        text.lines().filter_map(|l| PublicKey::from_openssh(l.trim()).ok()).any(|s| s.key_data() == k.key_data())
    }

    /// Liegt `n` (normal) in einem Ordner, in dem nichts angelegt werden darf?
    fn anlegen_gesperrt(&self, n: &str) -> bool {
        let eltern = match n.rsplit_once('/') { Some(("", _)) | None => "/", Some((e, _)) => e };
        self.gesperrt.lock().unwrap().contains(eltern)
    }
}

/// `/a/./b/` → `/a/b`; relative Pfade gelten ab `/`. `None` bei `..`.
fn normal(pfad: &str) -> Option<String> {
    let mut teile = Vec::new();
    for t in pfad.split('/') {
        match t {
            "" | "." => {}
            ".." => return None,
            t => teile.push(t),
        }
    }
    Some(format!("/{}", teile.join("/")))
}

fn host_schluessel_neu() -> PrivateKey {
    use rand::RngCore;
    let mut seed = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut seed);
    PrivateKey::from(russh::keys::ssh_key::private::Ed25519Keypair::from_seed(&seed))
}

/// Ein laufender SFTP-Server für einen Test.
pub struct Probeserver {
    pub port: u16,
    g: Arc<Gemeinsam>,
    lauf: tokio::task::JoinHandle<()>,
}

impl Drop for Probeserver {
    fn drop(&mut self) { self.lauf.abort(); }
}

impl Probeserver {
    /// Startet einen Server auf 127.0.0.1 (freier Port), der `basis` als `/` bedient.
    pub async fn starten(basis: &Path, zugang: Zugang) -> Probeserver {
        std::fs::create_dir_all(basis).unwrap();
        let g = Arc::new(Gemeinsam {
            basis: basis.to_path_buf(),
            host: Mutex::new(host_schluessel_neu()),
            zugang: Mutex::new(zugang),
            posix_rename: AtomicBool::new(true),
            verknuepfungen: Mutex::new(HashMap::new()),
            grenze: Mutex::new(None),
            schreibanfragen: AtomicUsize::new(0),
            protokoll: Mutex::new(Vec::new()),
            anmeldungen: AtomicUsize::new(0),
            gesperrt: Mutex::new(HashSet::new()),
            start: Mutex::new("/".into()),
            endlos: Mutex::new(HashSet::new()),
            endlos_geliefert: AtomicUsize::new(0),
            verzoegerung: Mutex::new(None),
            heim_schluessel: AtomicBool::new(false),
            unlesbar: Mutex::new(HashSet::new()),
        });
        let lauscher = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = lauscher.local_addr().unwrap().port();
        let g2 = g.clone();
        let lauf = tokio::spawn(async move {
            loop {
                let Ok((tcp, _)) = lauscher.accept().await else { continue };
                let cfg = Arc::new(russh::server::Config {
                    keys: vec![g2.host.lock().unwrap().clone()],
                    auth_rejection_time: std::time::Duration::from_millis(5),
                    auth_rejection_time_initial: Some(std::time::Duration::from_millis(0)),
                    inactivity_timeout: Some(std::time::Duration::from_secs(120)),
                    ..Default::default()
                });
                let h = SshSitzung { g: g2.clone(), kanaele: HashMap::new() };
                tokio::spawn(async move {
                    if let Ok(s) = russh::server::run_stream(cfg, tcp, h).await {
                        let _ = s.await;
                    }
                });
            }
        });
        Probeserver { port, g, lauf }
    }

    pub fn basis(&self) -> &Path { &self.g.basis }

    /// Der Host-Schlüssel, den der Server zeigt.
    pub fn host_schluessel(&self) -> PublicKey { self.g.host.lock().unwrap().public_key().clone() }

    /// Zeigt ab der nächsten Verbindung einen anderen Host-Schlüssel.
    pub fn host_schluessel_wechseln(&self) { *self.g.host.lock().unwrap() = host_schluessel_neu(); }

    pub fn zugang(&self, z: Zugang) { *self.g.zugang.lock().unwrap() = z; }

    /// Mit `false` kennt der Server `posix-rename@openssh.com` nicht (ab der nächsten Sitzung).
    pub fn posix_rename(&self, an: bool) { self.g.posix_rename.store(an, Ordering::SeqCst); }

    /// `pfad` gilt als Verknüpfung nach `ziel` (beide als Pfade des Servers).
    pub fn verknuepfung(&self, pfad: &str, ziel: &str) { self.g.verknuepfungen.lock().unwrap().insert(normal(pfad).unwrap(), normal(ziel).unwrap()); }

    pub fn keine_verknuepfungen(&self) { self.g.verknuepfungen.lock().unwrap().clear(); }

    /// Nach `n` weiteren Schreibanfragen scheitert jede weitere; `None` hebt das auf.
    pub fn abbrechen_nach(&self, n: Option<usize>) {
        self.g.schreibanfragen.store(0, Ordering::SeqCst);
        *self.g.grenze.lock().unwrap() = n;
    }

    /// Was der Server seit dem letzten Aufruf getan hat.
    pub fn protokoll(&self) -> Vec<String> { std::mem::take(&mut *self.g.protokoll.lock().unwrap()) }

    pub fn anmeldungen(&self) -> usize { self.g.anmeldungen.load(Ordering::SeqCst) }

    /// In `ordner` (Pfad des Servers) darf niemand etwas anlegen (`PermissionDenied`).
    pub fn schreibschutz(&self, ordner: &str) { self.g.gesperrt.lock().unwrap().insert(normal(ordner).unwrap()); }

    /// SFTP beginnt in `ordner` (`realpath .`).
    pub fn start(&self, ordner: &str) { *self.g.start.lock().unwrap() = normal(ordner).unwrap(); }

    /// Die Liste von `ordner` (Pfad des Servers, der Ordner muss auf der Platte liegen) endet nie:
    /// Jedes `readdir` bringt [`ENDLOS_JE_ANTWORT`] weitere erfundene Dateien.
    pub fn endlos(&self, ordner: &str) { self.g.endlos.lock().unwrap().insert(normal(ordner).unwrap()); }

    /// Wie viele Einträge endlose Listen bisher geliefert haben.
    pub fn endlos_geliefert(&self) -> usize { self.g.endlos_geliefert.load(Ordering::SeqCst) }

    /// Mit `true` gelten auch die Schlüssel aus `.ssh/authorized_keys` im Startordner.
    pub fn heim_schluessel(&self, an: bool) { self.g.heim_schluessel.store(an, Ordering::SeqCst); }

    /// Der Server wartet vor jeder Antwort so lange; `None` hebt das auf.
    pub fn verzoegern(&self, d: Option<std::time::Duration>) { *self.g.verzoegerung.lock().unwrap() = d; }

    /// Die Datei `pfad` lässt sich nicht mehr lesen (`an`) oder wieder lesen; auflisten, verschieben
    /// und löschen gehen weiter.
    pub fn unlesbar(&self, pfad: &str, an: bool) {
        let n = normal(pfad).unwrap();
        let mut u = self.g.unlesbar.lock().unwrap();
        if an { u.insert(n); } else { u.remove(&n); }
    }
}

/// So viele erfundene Einträge bringt jedes `readdir` einer endlosen Liste.
pub const ENDLOS_JE_ANTWORT: usize = 500;

// ------------------------------------------------------------ SSH

struct SshSitzung {
    g: Arc<Gemeinsam>,
    kanaele: HashMap<ChannelId, Channel<Msg>>,
}

impl russh::server::Handler for SshSitzung {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        let z = self.g.zugang.lock().unwrap().clone();
        if user == z.benutzer && z.passwort.as_deref() == Some(password) {
            self.g.anmeldungen.fetch_add(1, Ordering::SeqCst);
            return Ok(Auth::Accept);
        }
        Ok(Auth::reject())
    }

    async fn auth_publickey_offered(&mut self, user: &str, offer: PublicKeyOffer<'_>) -> Result<Auth, Self::Error> {
        Ok(if self.g.schluessel_passt(user, offer.public_key) { Auth::Accept } else { Auth::reject() })
    }

    async fn auth_publickey(&mut self, user: &str, key: VerifiedPublicKey<'_>) -> Result<Auth, Self::Error> {
        if self.g.schluessel_passt(user, key.public_key) {
            self.g.anmeldungen.fetch_add(1, Ordering::SeqCst);
            return Ok(Auth::Accept);
        }
        Ok(Auth::reject())
    }

    async fn channel_open_session(&mut self, channel: Channel<Msg>, reply: russh::server::ChannelOpenHandle, _session: &mut Session) -> Result<(), Self::Error> {
        self.kanaele.insert(channel.id(), channel);
        reply.accept().await;
        Ok(())
    }

    async fn channel_eof(&mut self, channel: ChannelId, session: &mut Session) -> Result<(), Self::Error> {
        session.close(channel)?;
        Ok(())
    }

    async fn subsystem_request(&mut self, channel_id: ChannelId, name: &str, session: &mut Session) -> Result<(), Self::Error> {
        match (name, self.kanaele.remove(&channel_id)) {
            ("sftp", Some(kanal)) => {
                session.channel_success(channel_id)?;
                let s = SftpSitzung { g: self.g.clone(), offen: HashMap::new(), naechster: 0, posix_rename: self.g.posix_rename.load(Ordering::SeqCst) };
                russh_sftp::server::run(kanal.into_stream(), s).await;
            }
            _ => session.channel_failure(channel_id)?,
        }
        Ok(())
    }
}

// ------------------------------------------------------------ SFTP

enum Offen {
    Datei(std::fs::File),
    Ordner(Option<Vec<File>>),
    /// Eine endlose Liste: wie viele Einträge sie schon brachte.
    Endlos(usize),
}

struct SftpSitzung {
    g: Arc<Gemeinsam>,
    offen: HashMap<Vec<u8>, Offen>,
    naechster: u64,
    posix_rename: bool,
}

fn ok(id: u32) -> Status { Status { id, status_code: StatusCode::Ok, error_message: "Ok".into(), language_tag: "en-US".into() } }

fn text(s: &SftpString) -> Result<String, StatusCode> { Ok(s.to_string()) }

fn io(e: std::io::Error) -> StatusCode {
    match e.kind() {
        std::io::ErrorKind::NotFound => StatusCode::NoSuchFile,
        std::io::ErrorKind::PermissionDenied => StatusCode::PermissionDenied,
        _ => StatusCode::Failure,
    }
}

fn attribute(m: &std::fs::Metadata, verknuepfung: bool) -> FileAttributes {
    let art = if verknuepfung { LNK } else if m.is_dir() { DIR } else { REG };
    let rechte = if m.is_dir() { 0o755 } else { 0o644 };
    FileAttributes {
        size: Some(if verknuepfung { 0 } else { m.len() }),
        permissions: Some(art | rechte),
        mtime: m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as u32),
        ..Default::default()
    }
}

/// Liest einen SSH-String (`uint32` Länge, Bytes) ab `pos`.
fn ssh_string(d: &[u8], pos: &mut usize) -> Option<String> {
    let n = u32::from_be_bytes(d.get(*pos..*pos + 4)?.try_into().ok()?) as usize;
    let s = std::str::from_utf8(d.get(*pos + 4..*pos + 4 + n)?).ok()?.to_string();
    *pos += 4 + n;
    Some(s)
}

impl SftpSitzung {
    /// Wartet vor einer Antwort, wenn der Test es verlangt ([`Probeserver::verzoegern`]).
    async fn warten(&self) {
        let d = *self.g.verzoegerung.lock().unwrap();
        if let Some(d) = d { tokio::time::sleep(d).await; }
    }

    fn pfad(&self, p: &SftpString) -> Result<(String, PathBuf), StatusCode> {
        let t = text(p)?;
        let n = normal(&t).ok_or(StatusCode::PermissionDenied)?;
        let d = self.g.platte(&n).ok_or(StatusCode::PermissionDenied)?;
        Ok((n, d))
    }

    fn handle(&mut self, o: Offen) -> SftpHandle {
        self.naechster += 1;
        let h = format!("h{}", self.naechster).into_bytes();
        self.offen.insert(h.clone(), o);
        SftpHandle::from(h)
    }

    fn schreiben_erlaubt(&self) -> Result<(), StatusCode> {
        let n = self.g.schreibanfragen.fetch_add(1, Ordering::SeqCst) + 1;
        match *self.g.grenze.lock().unwrap() {
            Some(g) if n > g => Err(StatusCode::ConnectionLost),
            _ => Ok(()),
        }
    }

    fn umbenennen(&self, id: u32, von: &str, nach: &str, ersetzen: bool) -> Result<Status, StatusCode> {
        self.schreiben_erlaubt()?;
        let (a, b) = (normal(von).ok_or(StatusCode::PermissionDenied)?, normal(nach).ok_or(StatusCode::PermissionDenied)?);
        let (pa, pb) = (self.g.platte(&a).ok_or(StatusCode::PermissionDenied)?, self.g.platte(&b).ok_or(StatusCode::PermissionDenied)?);
        if self.g.anlegen_gesperrt(&b) { return Err(StatusCode::PermissionDenied); }
        if !ersetzen && pb.symlink_metadata().is_ok() { return Err(StatusCode::Failure); }
        if ersetzen && pb.is_dir() { return Err(StatusCode::Failure); }
        std::fs::rename(&pa, &pb).map_err(io)?;
        self.g.notieren(format!("{} {a} {b}", if ersetzen { "posix-rename" } else { "rename" }));
        Ok(ok(id))
    }
}

impl russh_sftp::server::Handler for SftpSitzung {
    type Error = StatusCode;

    fn unimplemented(&self) -> Self::Error { StatusCode::OpUnsupported }

    async fn init(&mut self, _version: u32, _extensions: HashMap<String, String>) -> Result<Version, Self::Error> {
        let mut v = Version::new();
        if self.posix_rename { v.extensions.insert("posix-rename@openssh.com".into(), "1".into()); }
        Ok(v)
    }

    async fn open(&mut self, id: u32, filename: SftpString, pflags: OpenFlags, _attrs: FileAttributes) -> Result<Handle, Self::Error> {
        self.warten().await;
        let (n, d) = self.pfad(&filename)?;
        if self.g.ist_verknuepfung(&n) { return Err(StatusCode::PermissionDenied); }
        if pflags.contains(OpenFlags::READ) && self.g.unlesbar.lock().unwrap().contains(&n) { return Err(StatusCode::PermissionDenied); }
        let schreibt = pflags.intersects(OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::APPEND);
        if schreibt { self.schreiben_erlaubt()?; }
        if pflags.contains(OpenFlags::CREATE) && self.g.anlegen_gesperrt(&n) && d.symlink_metadata().is_err() { return Err(StatusCode::PermissionDenied); }
        let mut o = std::fs::OpenOptions::new();
        o.read(pflags.contains(OpenFlags::READ)).write(pflags.contains(OpenFlags::WRITE)).append(pflags.contains(OpenFlags::APPEND));
        if pflags.contains(OpenFlags::CREATE) {
            if pflags.contains(OpenFlags::EXCLUDE) { o.create_new(true); } else { o.create(true); }
        }
        if pflags.contains(OpenFlags::TRUNCATE) { o.truncate(true); }
        let f = o.open(&d).map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { StatusCode::Failure } else { io(e) })?;
        Ok(Handle { id, handle: self.handle(Offen::Datei(f)) })
    }

    async fn close(&mut self, id: u32, handle: SftpHandle) -> Result<Status, Self::Error> {
        self.warten().await;
        self.offen.remove(handle.as_bytes()).ok_or(StatusCode::Failure)?;
        Ok(ok(id))
    }

    async fn read(&mut self, id: u32, handle: SftpHandle, offset: u64, len: u32) -> Result<Data, Self::Error> {
        self.warten().await;
        let Some(Offen::Datei(f)) = self.offen.get_mut(handle.as_bytes()) else { return Err(StatusCode::Failure) };
        f.seek(SeekFrom::Start(offset)).map_err(io)?;
        let mut b = vec![0u8; len.min(256 * 1024) as usize];
        let n = f.read(&mut b).map_err(io)?;
        if n == 0 { return Err(StatusCode::Eof); }
        b.truncate(n);
        Ok(Data { id, data: b })
    }

    async fn write(&mut self, id: u32, handle: SftpHandle, offset: u64, data: Vec<u8>) -> Result<Status, Self::Error> {
        self.warten().await;
        self.schreiben_erlaubt()?;
        let Some(Offen::Datei(f)) = self.offen.get_mut(handle.as_bytes()) else { return Err(StatusCode::Failure) };
        f.seek(SeekFrom::Start(offset)).map_err(io)?;
        f.write_all(&data).map_err(io)?;
        Ok(ok(id))
    }

    async fn lstat(&mut self, id: u32, path: SftpString) -> Result<Attrs, Self::Error> {
        self.warten().await;
        let (n, d) = self.pfad(&path)?;
        let m = d.symlink_metadata().map_err(io)?;
        Ok(Attrs { id, attrs: attribute(&m, self.g.ist_verknuepfung(&n)) })
    }

    async fn stat(&mut self, id: u32, path: SftpString) -> Result<Attrs, Self::Error> {
        self.warten().await;
        let (_, d) = self.pfad(&path)?;
        let m = d.metadata().map_err(io)?;
        Ok(Attrs { id, attrs: attribute(&m, false) })
    }

    async fn fstat(&mut self, id: u32, handle: SftpHandle) -> Result<Attrs, Self::Error> {
        let Some(Offen::Datei(f)) = self.offen.get(handle.as_bytes()) else { return Err(StatusCode::Failure) };
        let m = f.metadata().map_err(io)?;
        Ok(Attrs { id, attrs: attribute(&m, false) })
    }

    async fn setstat(&mut self, id: u32, path: SftpString, attrs: FileAttributes) -> Result<Status, Self::Error> {
        self.warten().await;
        let (n, d) = self.pfad(&path)?;
        d.symlink_metadata().map_err(io)?;
        if let Some(r) = attrs.permissions { self.g.notieren(format!("chmod {n} {:o}", r & 0o7777)); }
        Ok(ok(id))
    }

    async fn fsetstat(&mut self, id: u32, _handle: SftpHandle, _attrs: FileAttributes) -> Result<Status, Self::Error> { Ok(ok(id)) }

    async fn opendir(&mut self, id: u32, path: SftpString) -> Result<Handle, Self::Error> {
        self.warten().await;
        let (n, d) = self.pfad(&path)?;
        if self.g.ist_verknuepfung(&n) { return Err(StatusCode::PermissionDenied); }
        if self.g.endlos.lock().unwrap().contains(&n) {
            return Ok(Handle { id, handle: self.handle(Offen::Endlos(0)) });
        }
        let mut liste = Vec::new();
        for e in std::fs::read_dir(&d).map_err(io)? {
            let e = e.map_err(io)?;
            let name = e.file_name().to_string_lossy().to_string();
            let m = e.metadata().map_err(io)?;
            let kind = if n == "/" { format!("/{name}") } else { format!("{n}/{name}") };
            liste.push(File::new(name, attribute(&m, self.g.ist_verknuepfung(&kind))));
        }
        Ok(Handle { id, handle: self.handle(Offen::Ordner(Some(liste))) })
    }

    async fn readdir(&mut self, id: u32, handle: SftpHandle) -> Result<Name, Self::Error> {
        self.warten().await;
        match self.offen.get_mut(handle.as_bytes()) {
            Some(Offen::Ordner(liste)) => match liste.take() {
                Some(files) => Ok(Name { id, files }),
                None => Err(StatusCode::Eof),
            },
            Some(Offen::Endlos(n)) => {
                let files = (*n..*n + ENDLOS_JE_ANTWORT).map(|i| File::new(format!("erfunden-{i:09}.txt"), FileAttributes { size: Some(1), permissions: Some(REG | 0o644), ..Default::default() })).collect();
                *n += ENDLOS_JE_ANTWORT;
                self.g.endlos_geliefert.fetch_add(ENDLOS_JE_ANTWORT, Ordering::SeqCst);
                Ok(Name { id, files })
            }
            _ => Err(StatusCode::Failure),
        }
    }

    async fn remove(&mut self, id: u32, filename: SftpString) -> Result<Status, Self::Error> {
        self.warten().await;
        self.schreiben_erlaubt()?;
        let (n, d) = self.pfad(&filename)?;
        if d.is_dir() { return Err(StatusCode::Failure); }
        std::fs::remove_file(&d).map_err(io)?;
        self.g.notieren(format!("remove {n}"));
        Ok(ok(id))
    }

    async fn mkdir(&mut self, id: u32, path: SftpString, _attrs: FileAttributes) -> Result<Status, Self::Error> {
        self.warten().await;
        self.schreiben_erlaubt()?;
        let (n, d) = self.pfad(&path)?;
        if self.g.anlegen_gesperrt(&n) { return Err(StatusCode::PermissionDenied); }
        std::fs::create_dir(&d).map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { StatusCode::Failure } else { io(e) })?;
        self.g.notieren(format!("mkdir {n}"));
        Ok(ok(id))
    }

    async fn rmdir(&mut self, id: u32, path: SftpString) -> Result<Status, Self::Error> {
        self.warten().await;
        self.schreiben_erlaubt()?;
        let (n, d) = self.pfad(&path)?;
        std::fs::remove_dir(&d).map_err(|_| StatusCode::Failure)?;
        self.g.notieren(format!("rmdir {n}"));
        Ok(ok(id))
    }

    async fn realpath(&mut self, id: u32, path: SftpString) -> Result<Name, Self::Error> {
        self.warten().await;
        let t = text(&path)?;
        let t = if t.starts_with('/') { t } else { format!("{}/{t}", self.g.start.lock().unwrap()) };
        let n = normal(&t).ok_or(StatusCode::PermissionDenied)?;
        // Eine vorgetäuschte Verknüpfung auf dem Weg führt anderswohin.
        let mut echt = n.clone();
        for (von, nach) in self.g.verknuepfungen.lock().unwrap().iter() {
            if echt == *von { echt = nach.clone(); } else if let Some(rest) = echt.strip_prefix(&format!("{von}/")) { echt = format!("{nach}/{rest}"); }
        }
        Ok(Name { id, files: vec![File::dummy(echt)] })
    }

    async fn rename(&mut self, id: u32, oldpath: SftpString, newpath: SftpString) -> Result<Status, Self::Error> {
        self.warten().await;
        let (a, b) = (text(&oldpath)?, text(&newpath)?);
        self.umbenennen(id, &a, &b, false)
    }

    async fn extended(&mut self, id: u32, request: String, data: Vec<u8>) -> Result<Packet, Self::Error> {
        self.warten().await;
        if request != "posix-rename@openssh.com" || !self.posix_rename { return Err(StatusCode::OpUnsupported); }
        let mut pos = 0;
        let a = ssh_string(&data, &mut pos).ok_or(StatusCode::BadMessage)?;
        let b = ssh_string(&data, &mut pos).ok_or(StatusCode::BadMessage)?;
        Ok(Packet::Status(self.umbenennen(id, &a, &b, true)?))
    }
}

/// Alle Dateien unter `ordner` als relative Pfade mit `/`, sortiert.
pub fn dateien(ordner: &Path) -> Vec<String> {
    fn gehen(basis: &Path, o: &Path, aus: &mut Vec<String>) {
        let Ok(es) = std::fs::read_dir(o) else { return };
        for e in es.flatten() {
            let p = e.path();
            if p.is_dir() { gehen(basis, &p, aus); } else { aus.push(p.strip_prefix(basis).unwrap().to_string_lossy().replace('\\', "/")); }
        }
    }
    let mut aus = Vec::new();
    gehen(ordner, ordner, &mut aus);
    aus.sort();
    aus
}

/// Ob ein Name zu den vorläufigen Dateien gehört.
pub fn vorlaeufige(ordner: &Path) -> Vec<String> { dateien(ordner).into_iter().filter(|p| p.rsplit('/').next().is_some_and(|n| n.starts_with(".publisher-") && n.ends_with(".tmp"))).collect() }

/// Hilfsmenge für Tests, die nur wissen wollen, ob etwas vorkommt.
pub fn als_menge(v: &[String]) -> HashSet<String> { v.iter().cloned().collect() }
