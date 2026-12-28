//! Ein Webserver für Tests: liefert einen Ordner auf der Platte über HTTP und HTTPS aus, wie ein
//! Hoster den Web-Ordner. Das Zertifikat stammt von einer Test-CA, die bei jedem Start neu entsteht
//! (rcgen); ihr privater Schlüssel verlässt den Speicher des Tests nie.
//!
//! Mit [`Art::Apache`] beachtet er das Nötigste aus `.htaccess` wie Apache: versteckte Dateien
//! (404), Skripte (403), Passwort für die ganze Website mit der Ausnahme für Probedateien, die
//! Weiterleitung auf HTTPS und die Köpfe aus `Header always set`. `briefkasten.php` in der Wurzel
//! reicht er mit der Ausnahme aus `.htaccess` an ein echtes `php -S` weiter, wenn PHP da ist
//! ([`php_da`]). Mit [`Art::Roh`] liefert er jede Datei, wie sie ist, auch `.htaccess`; mit `php`
//! führt er die Probe der Selbstprüfung aus, als liefe PHP. Den `Content-Type` setzt er nach der
//! Endung wie Apache, damit Browser Seiten und Skripte trotz `nosniff` annehmen, und packt Text mit
//! gzip, wenn die Anfrage es nennt (wie `mod_deflate`; nur mit [`Art::Apache`]). Derselbe Code
//! steckt im Prüfserver (`--webspace`). Die echte Prüfung gegen Apache läuft in CI
//! (`werkzeuge/webspace-probe/`, `tests/webspace_apache.rs`).
//!
//! Für den Abgleich ändert er auf Wunsch, was er für einen Pfad ausliefert, ohne die Datei
//! anzufassen ([`Webserver::einschleusen`]), wie ein Server, der Antworten verändert, und merkt sich
//! die Köpfe jeder Anfrage ([`Webserver::koepfe`]).
//!
//! Für die Updates (`tests/updates.rs`) kann er mehr: eine Anmeldung verlangen ([`Webserver::verlangen`])
//! und sich merken, welche ankam ([`Webserver::anmeldungen`]), und für einzelne Pfade besonders
//! antworten ([`Sonder`]: weiterleiten oder ohne Ende senden).

#![allow(dead_code)]

use publisher::schaufenster::pruefung::{koepfe_aus, Testnetz};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;

/// Die Köpfe der letzten Anfrage je Pfad (Namen klein).
type KoepfeJePfad = HashMap<String, Vec<(String, String)>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    /// Wie Apache mit `AllowOverride All`.
    Apache,
    /// Ohne `.htaccess`; mit `php: true` läuft PHP.
    Roh { php: bool },
}

/// Eine besondere Antwort für einen Pfad.
#[derive(Clone, Debug)]
pub enum Sonder {
    /// 302 mit diesem `Location`.
    Weiterleitung(String),
    /// 200 ohne `Content-Length`, dann Bytes ohne Ende (bis der Empfänger abbricht, höchstens
    /// 1 GiB). Wie viele ankamen, zählt [`Webserver::gesendet`].
    Endlos,
}

#[derive(Clone, Debug)]
pub struct Einstellung {
    pub ordner: PathBuf,
    pub art: Art,
}

pub struct Webserver {
    pub https_port: u16,
    pub http_port: u16,
    pub ca_der: Vec<u8>,
    einstellung: Arc<Mutex<Einstellung>>,
    php: Arc<Mutex<Option<Php>>>,
    /// Pfade aller Anfragen, mit `http:` oder `https:` davor.
    pub anfragen: Arc<Mutex<Vec<String>>>,
    eingeschleust: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    koepfe: Arc<Mutex<KoepfeJePfad>>,
    zusatz: Zusatz,
    aufgaben: Vec<tokio::task::JoinHandle<()>>,
}

/// Was die Tests der Updates brauchen.
#[derive(Clone, Default)]
struct Zusatz {
    /// Der Wert von `Authorization` jeder Anfrage, die einen hatte.
    anmeldungen: Arc<Mutex<Vec<String>>>,
    /// Ohne genau diesen Wert von `Authorization` antwortet der Server mit 401.
    verlangt: Arc<Mutex<Option<String>>>,
    sonder: Arc<Mutex<HashMap<String, Sonder>>>,
    /// Bytes, die [`Sonder::Endlos`] gesendet hat.
    gesendet: Arc<AtomicU64>,
}

impl Drop for Webserver {
    fn drop(&mut self) {
        for a in &self.aufgaben { a.abort(); }
    }
}

/// Ist PHP mit `sodium` auf dem Rechner? Mit `PUBLISHER_PHP_PFLICHT=1` (CI) muss es da sein.
pub fn php_da() -> bool {
    static DA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let da = *DA.get_or_init(|| std::process::Command::new("php").args(["-r", "exit(function_exists('sodium_crypto_box_seal') ? 0 : 1);"]).output().is_ok_and(|a| a.status.success()));
    assert!(da || std::env::var_os("PUBLISHER_PHP_PFLICHT").is_none(), "PHP mit sodium fehlt");
    if !da { eprintln!("PHP mit sodium fehlt: Dieser Test prüft den Briefkasten nicht."); }
    da
}

/// `php -S` für einen Ordner, solange der Webserver läuft.
struct Php {
    ordner: PathBuf,
    port: u16,
    prozess: std::process::Child,
}

impl Drop for Php {
    fn drop(&mut self) {
        let _ = self.prozess.kill();
        let _ = self.prozess.wait();
    }
}

/// Der Port von `php -S` für `ordner` (startet ihn, wenn nötig).
fn php_port(php: &Mutex<Option<Php>>, ordner: &Path) -> u16 {
    let mut p = php.lock().unwrap();
    if let Some(l) = p.as_ref().filter(|l| l.ordner == ordner) { return l.port; }
    *p = None;
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    // Ohne OPcache: Er liefert eine eben ersetzte briefkasten.php bis zu `revalidate_freq` Sekunden
    // alt aus. Auf einem echten Webspace fängt die Probe das ab (`probe_abgewiesen`); hier machte es
    // die Tests vom Takt abhängig.
    let prozess = std::process::Command::new("php")
        .args(["-d", "opcache.enable=0", "-S", &format!("127.0.0.1:{port}"), "-t"])
        .arg(ordner)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("php -S");
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() { break; }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    *p = Some(Php { ordner: ordner.to_path_buf(), port, prozess });
    port
}

/// Eine Test-CA und ein Zertifikat für `namen`, von ihr unterschrieben.
pub fn zertifikate(namen: &[&str]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    use rcgen::{BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair, KeyUsagePurpose};
    let ca_schluessel = KeyPair::generate().unwrap();
    let mut ca = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    ca.distinguished_name.push(DnType::CommonName, "Test-CA des Publishers");
    let ca_zert = ca.self_signed(&ca_schluessel).unwrap();
    let schluessel = KeyPair::generate().unwrap();
    let mut blatt = CertificateParams::new(namen.iter().map(|n| n.to_string()).collect::<Vec<_>>()).unwrap();
    blatt.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    blatt.distinguished_name.push(DnType::CommonName, namen[0]);
    let zert = blatt.signed_by(&schluessel, &Issuer::from_params(&ca, &ca_schluessel)).unwrap();
    (ca_zert.der().to_vec(), zert.der().to_vec(), schluessel.serialize_der())
}

impl Webserver {
    /// Startet den Server; das Zertifikat gilt für `zertifikat_fuer`.
    pub async fn starten(e: Einstellung, zertifikat_fuer: &[&str]) -> Webserver {
        let (ca_der, zert, schluessel) = zertifikate(zertifikat_fuer);
        #[allow(deprecated)]
        let anbieter = Arc::new(rustls::crypto::ring::default_provider());
        let tls = rustls::ServerConfig::builder_with_provider(anbieter)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![zert.into()], rustls::pki_types::PrivateKeyDer::Pkcs8(schluessel.into()))
            .unwrap();
        let tls = tokio_rustls::TlsAcceptor::from(Arc::new(tls));
        let https = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (https_port, http_port) = (https.local_addr().unwrap().port(), http.local_addr().unwrap().port());
        let einstellung = Arc::new(Mutex::new(e));
        let anfragen = Arc::new(Mutex::new(Vec::new()));
        let php = Arc::new(Mutex::new(None));
        let eingeschleust = Arc::new(Mutex::new(HashMap::new()));
        let koepfe = Arc::new(Mutex::new(HashMap::new()));
        let zusatz = Zusatz::default();
        let geteilt = Geteilt { einstellung: einstellung.clone(), anfragen: anfragen.clone(), php: php.clone(), eingeschleust: eingeschleust.clone(), koepfe: koepfe.clone(), https_port, zusatz: zusatz.clone() };
        let mut aufgaben = Vec::new();
        {
            let g = geteilt.clone();
            aufgaben.push(tokio::spawn(async move {
                while let Ok((t, _)) = https.accept().await {
                    let (tls, g) = (tls.clone(), g.clone());
                    tokio::spawn(async move {
                        if let Ok(s) = tls.accept(t).await { bedienen(s, true, g).await; }
                    });
                }
            }));
        }
        {
            let g = geteilt;
            aufgaben.push(tokio::spawn(async move {
                while let Ok((t, _)) = http.accept().await {
                    let g = g.clone();
                    tokio::spawn(async move { bedienen(t, false, g).await });
                }
            }));
        }
        Webserver { https_port, http_port, ca_der, einstellung, php, anfragen, eingeschleust, koepfe, zusatz, aufgaben }
    }

    /// Verlangt ab jetzt genau diesen Wert von `Authorization` (`None`: keinen).
    pub fn verlangen(&self, wert: Option<String>) { *self.zusatz.verlangt.lock().unwrap() = wert; }

    /// Die Werte von `Authorization` seit dem letzten Aufruf.
    pub fn anmeldungen(&self) -> Vec<String> { std::mem::take(&mut *self.zusatz.anmeldungen.lock().unwrap()) }

    /// Antwortet für `pfad` (ohne Abfrage) besonders; `None` hebt das auf.
    pub fn sonder(&self, pfad: &str, s: Option<Sonder>) {
        let mut m = self.zusatz.sonder.lock().unwrap();
        match s {
            Some(s) => m.insert(pfad.to_string(), s),
            None => m.remove(pfad),
        };
    }

    /// Bytes, die [`Sonder::Endlos`] bisher gesendet hat.
    pub fn gesendet(&self) -> u64 { self.zusatz.gesendet.load(Ordering::SeqCst) }

    pub fn setzen(&self, e: Einstellung) { *self.einstellung.lock().unwrap() = e; }

    /// Was die Werkstatt dieser Website im Test statt DNS und System-CAs nimmt.
    pub fn netz(&self) -> Testnetz { Testnetz { ca_der: self.ca_der.clone(), ip: IpAddr::V4(Ipv4Addr::LOCALHOST), https_port: self.https_port, http_port: self.http_port } }

    pub fn anfragen(&self) -> Vec<String> { std::mem::take(&mut *self.anfragen.lock().unwrap()) }

    /// Liefert für `pfad` (wie in der Anfrage, ohne `?…`) statt der Datei `koerper` aus, solange
    /// die Datei da ist und mit 200 käme. Die Datei selbst bleibt unverändert.
    pub fn einschleusen(&self, pfad: &str, koerper: impl Into<Vec<u8>>) { self.eingeschleust.lock().unwrap().insert(pfad.to_string(), koerper.into()); }

    /// Die Köpfe der letzten Anfrage nach `pfad`, die Namen klein geschrieben.
    pub fn koepfe(&self, pfad: &str) -> Vec<(String, String)> { self.koepfe.lock().unwrap().get(pfad).cloned().unwrap_or_default() }
}

struct Antwort {
    status: u16,
    koepfe: Vec<(String, String)>,
    koerper: Vec<u8>,
}

fn antwort(status: u16, koerper: impl Into<Vec<u8>>) -> Antwort { Antwort { status, koepfe: Vec::new(), koerper: koerper.into() } }

#[derive(Clone)]
struct Geteilt {
    einstellung: Arc<Mutex<Einstellung>>,
    anfragen: Arc<Mutex<Vec<String>>>,
    php: Arc<Mutex<Option<Php>>>,
    eingeschleust: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    koepfe: Arc<Mutex<KoepfeJePfad>>,
    https_port: u16,
    zusatz: Zusatz,
}

async fn bedienen<S: AsyncRead + AsyncWrite + Unpin>(mut s: S, https: bool, g: Geteilt) {
    let mut kopf = Vec::new();
    let mut puffer = [0u8; 4096];
    let ende = loop {
        if let Some(i) = kopf.windows(4).position(|w| w == b"\r\n\r\n") { break i + 4; }
        match s.read(&mut puffer).await {
            Ok(0) | Err(_) => return,
            Ok(n) => kopf.extend_from_slice(&puffer[..n]),
        }
        if kopf.len() > 64 * 1024 { return; }
    };
    let text = String::from_utf8_lossy(&kopf[..ende]).to_string();
    let mut zeilen = text.split("\r\n");
    let erste = zeilen.next().unwrap_or_default();
    let ziel = erste.split(' ').nth(1).unwrap_or("/").to_string();
    let mut host = String::new();
    let mut anmeldung = false;
    let mut laenge = 0usize;
    let mut alle = Vec::new();
    let mut wert_anmeldung = None;
    for z in zeilen {
        if let Some((n, w)) = z.split_once(':') {
            alle.push((n.trim().to_ascii_lowercase(), w.trim().to_string()));
            match n.trim().to_ascii_lowercase().as_str() {
                "host" => host = w.trim().to_string(),
                "authorization" => {
                    anmeldung = true;
                    wert_anmeldung = Some(w.trim().to_string());
                }
                "content-length" => laenge = w.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
    }
    while kopf.len() < ende + laenge.min(1024 * 1024) {
        match s.read(&mut puffer).await {
            Ok(0) | Err(_) => break,
            Ok(n) => kopf.extend_from_slice(&puffer[..n]),
        }
    }
    g.anfragen.lock().unwrap().push(format!("{}:{ziel}", if https { "https" } else { "http" }));
    let pfad = ziel.split('?').next().unwrap_or("/").to_string();
    let gzip = alle.iter().any(|(n, w)| n == "accept-encoding" && w.split(',').any(|x| x.split(';').next().map(str::trim) == Some("gzip")));
    g.koepfe.lock().unwrap().insert(pfad.clone(), alle);
    if let Some(w) = &wert_anmeldung {
        g.zusatz.anmeldungen.lock().unwrap().push(w.clone());
    }
    let verlangt = g.zusatz.verlangt.lock().unwrap().clone();
    if verlangt.is_some() && verlangt != wert_anmeldung {
        let b = "HTTP/1.1 401 X\r\nContent-Length: 0\r\nWWW-Authenticate: Basic realm=\"Updates\"\r\nConnection: close\r\n\r\n";
        let _ = s.write_all(b.as_bytes()).await;
        let _ = s.shutdown().await;
        return;
    }
    let sonder = g.zusatz.sonder.lock().unwrap().get(ziel.split('?').next().unwrap_or_default()).cloned();
    match sonder {
        Some(Sonder::Weiterleitung(ort)) => {
            let b = format!("HTTP/1.1 302 X\r\nContent-Length: 0\r\nLocation: {ort}\r\nConnection: close\r\n\r\n");
            let _ = s.write_all(b.as_bytes()).await;
            let _ = s.shutdown().await;
            return;
        }
        Some(Sonder::Endlos) => {
            if s.write_all(b"HTTP/1.1 200 X\r\nConnection: close\r\n\r\n").await.is_err() {
                return;
            }
            let stueck = vec![b'x'; 16 * 1024];
            while g.zusatz.gesendet.load(Ordering::SeqCst) < 1 << 30 {
                if s.write_all(&stueck).await.is_err() {
                    break;
                }
                g.zusatz.gesendet.fetch_add(stueck.len() as u64, Ordering::SeqCst);
            }
            let _ = s.shutdown().await;
            return;
        }
        None => {}
    }
    let e = g.einstellung.lock().unwrap().clone();
    if let Some(port) = an_php(&e, &ziel, https, &g.php) {
        // Wie der Server beim Hoster: Die Anfrage geht an PHP, die Antwort unverändert zurück.
        let mut zeilen: Vec<String> = text[..text.len() - 4].split("\r\n").filter(|z| !z.to_ascii_lowercase().starts_with("connection:")).map(str::to_string).collect();
        zeilen.push("Connection: close".into());
        let mut anfrage = (zeilen.join("\r\n") + "\r\n\r\n").into_bytes();
        anfrage.extend_from_slice(&kopf[ende..]);
        let mut php = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        php.write_all(&anfrage).await.unwrap();
        let mut antwort = Vec::new();
        let _ = php.read_to_end(&mut antwort).await;
        let _ = s.write_all(&antwort).await;
        let _ = s.shutdown().await;
        return;
    }
    let mut a = beantworten(&e, &ziel, https, &host, anmeldung, g.https_port);
    if a.status == 200 {
        if let Some(k) = g.eingeschleust.lock().unwrap().get(&pfad) { a.koerper = k.clone(); }
    }
    let art = inhaltsart(&e, &ziel, a.status);
    // Wie Apache mit mod_deflate: Text geht gepackt hinaus, wenn die Anfrage gzip nennt.
    if e.art == Art::Apache && gzip && !a.koerper.is_empty() && art.is_some_and(|t| t.starts_with("text/") || t.contains("json") || t.contains("xml")) {
        use std::io::Write;
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(&a.koerper).unwrap();
        a.koerper = z.finish().unwrap();
        a.koepfe.push(("Content-Encoding".into(), "gzip".into()));
        a.koepfe.push(("Vary".into(), "Accept-Encoding".into()));
    }
    let mut aus = format!("HTTP/1.1 {} X\r\nContent-Length: {}\r\nConnection: close\r\n", a.status, a.koerper.len());
    if let Some(t) = art { aus.push_str(&format!("Content-Type: {t}\r\n")); }
    for (n, w) in &a.koepfe { aus.push_str(&format!("{n}: {w}\r\n")); }
    aus.push_str("\r\n");
    let mut b = aus.into_bytes();
    b.extend_from_slice(&a.koerper);
    let _ = s.write_all(&b).await;
    let _ = s.shutdown().await;
}

/// Der `Content-Type` wie bei Apache nach der Endung (`mime.types`); Fehlerseiten sind HTML.
fn inhaltsart(e: &Einstellung, ziel: &str, status: u16) -> Option<&'static str> {
    let pfad = ziel.split('?').next().unwrap_or("/");
    let name = if pfad.ends_with('/') || e.ordner.join(pfad.trim_start_matches('/')).is_dir() { "index.html" } else { pfad.rsplit('/').next().unwrap_or_default() };
    let endung = if status == 404 { "html".to_string() } else { name.rsplit_once('.').map(|(_, x)| x.to_ascii_lowercase()).unwrap_or_default() };
    Some(match endung.as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        "json" => "application/json",
        "xml" => "application/xml",
        "txt" => "text/plain",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "ico" => "image/vnd.microsoft.icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        _ => return None,
    })
}

const SKRIPTE: &[&str] = &["php", "phtml", "phar", "pht", "phps", "pl", "pm", "py", "rb", "cgi", "fcgi", "sh", "asp", "aspx", "jsp", "shtml", "exe"];

fn ist_skript(name: &str) -> bool {
    let endung = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    SKRIPTE.contains(&endung.as_str()) || (endung.len() == 4 && endung.starts_with("php") && endung.as_bytes()[3].is_ascii_digit())
}

fn ist_probe(name: &str) -> bool {
    name.strip_prefix("publisher-probe-").and_then(|r| r.strip_suffix(".txt")).is_some_and(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()))
}

/// Führt die Probe der Selbstprüfung aus, als liefe PHP: `echo 'a' . 'b' . '-' . (6 * 7);`.
fn php(quelle: &str) -> Vec<u8> {
    let Some(rest) = quelle.strip_prefix("<?php echo ") else { return Vec::new() };
    rest.trim_end().trim_end_matches(';').split(" . ").map(|t| if t == "(6 * 7)" { "42".to_string() } else { t.trim_matches('\'').to_string() }).collect::<String>().into_bytes()
}

fn datei(wurzel: &Path, pfad: &str) -> Option<PathBuf> {
    let mut p = wurzel.to_path_buf();
    for t in pfad.split('/').filter(|t| !t.is_empty()) {
        if t == ".." || t.contains('\\') { return None; }
        p.push(t);
    }
    if p.is_dir() { p.push("index.html"); }
    p.is_file().then_some(p)
}

/// Geht die Anfrage an PHP? Nur `/briefkasten.php` mit der Ausnahme in `.htaccess`, wie Apache
/// (`<Files "briefkasten.php">` erlaubt sie auch hinter dem Passwort für die ganze Website). Über
/// HTTP leitet die Regel auf HTTPS vorher um.
fn an_php(e: &Einstellung, ziel: &str, https: bool, php: &Mutex<Option<Php>>) -> Option<u16> {
    if e.art != Art::Apache || ziel.split('?').next() != Some("/briefkasten.php") { return None; }
    let htaccess = std::fs::read_to_string(e.ordner.join(".htaccess")).unwrap_or_default();
    if !htaccess.contains("<Files \"briefkasten.php\">\n  Require all granted\n</Files>") { return None; }
    if !https && htaccess.contains("RewriteRule ^ https://") { return None; }
    if !e.ordner.join("briefkasten.php").is_file() || !php_da() { return None; }
    Some(php_port(php, &e.ordner))
}

fn beantworten(e: &Einstellung, ziel: &str, https: bool, host: &str, anmeldung: bool, https_port: u16) -> Antwort {
    let pfad = ziel.split('?').next().unwrap_or("/").to_string();
    let name = pfad.rsplit('/').next().unwrap_or_default();
    let htaccess = std::fs::read_to_string(e.ordner.join(".htaccess")).unwrap_or_default();
    let nicht_da = || antwort(404, std::fs::read(e.ordner.join("404.html")).unwrap_or_else(|_| b"404".to_vec()));
    match e.art {
        Art::Roh { php: laeuft } => match datei(&e.ordner, &pfad) {
            Some(d) if laeuft && name.ends_with(".php") => antwort(200, php(&std::fs::read_to_string(d).unwrap_or_default())),
            Some(d) => antwort(200, std::fs::read(d).unwrap()),
            None => nicht_da(),
        },
        Art::Apache => {
            let mut a = (|| {
                if htaccess.contains("Require valid-user") && !ist_probe(name) && !anmeldung {
                    let mut a = antwort(401, "Anmeldung nötig");
                    a.koepfe.push(("WWW-Authenticate".into(), "Basic realm=\"Geschützte Website\"".into()));
                    return a;
                }
                if htaccess.contains("\nRequire all denied\n") { return antwort(403, "verboten"); }
                if !https && htaccess.contains("RewriteRule ^ https://") {
                    let rechner = host.rsplit_once(':').map_or(host, |(h, _)| h);
                    let mut a = antwort(301, "");
                    a.koepfe.push(("Location".into(), format!("https://{rechner}:{https_port}{ziel}")));
                    return a;
                }
                if pfad.split('/').any(|t| t.starts_with('.') && t != ".well-known") { return nicht_da(); }
                if ist_skript(name) { return antwort(403, "verboten"); }
                match datei(&e.ordner, &pfad) {
                    Some(d) => antwort(200, std::fs::read(d).unwrap()),
                    None => nicht_da(),
                }
            })();
            a.koepfe.extend(koepfe_aus(&htaccess));
            a
        }
    }
}
