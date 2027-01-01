//! Prüfung der Adresse beim Einrichten und Selbstprüfung der Website über HTTPS
//! (docs/SICHERHEIT.md › 6.4, docs/UMBAU.md › 12.3).
//!
//! Die Werkstatt fragt nur die Adresse der Website (`website.adresse`), folgt keiner Weiterleitung
//! und hat ein eigenes Zeitlimit. Zertifikate prüft das System wie im Browser
//! (`rustls-platform-verifier`). Sie meldet sich wie Chrome unter Windows ([`browser_koepfe`],
//! [`art_der_anfrage`]) und entpackt gzip und deflate selbst ([`Entpacker`]): Ein Server soll der
//! Prüfung nicht ansehen, dass sie keine Besucherin ist (docs/SICHERHEIT.md › 6.4 und 13).
//!
//! **Adresse** ([`adresse_pruefen`]): Eine Probedatei `publisher-probe-<16 hex>.txt` im Web-Ordner
//! zeigt, ob Ordner und Adresse zusammengehören und ob HTTPS mit gültigem Zertifikat antwortet.
//! Danach wird sie gelöscht. Ohne HTTPS geht es weiter; die Selbstprüfung zeigt es rot. Erst eine
//! gelungene Probe über HTTPS bringt Weiterleitung, HSTS und `upgrade-insecure-requests` in den
//! Bau. Dieselbe Probe findet beim Einrichten den Web-Ordner ([`ordner_finden`]).
//!
//! **Selbstprüfung** ([`selbstpruefung`]): je Punkt grün, gelb oder rot mit einem Satz, was zu tun
//! ist; die Übersicht zeigt das schlechteste Ergebnis. Sie läuft nach jedem Hochladen, wenn die
//! Adresse geprüft ist, und auf Knopfdruck. Das Ergebnis steht in der Einstellung
//! `webspace.pruefung`.

use super::verbindung::{self, Sftp, RECHTE_ORDNER};
use super::webspace;
use crate::befehle::Kontext;
use crate::fehler::{Ergebnis, Fehler, FREMDER_DIENST};
use crate::statik::{self, AUSGABE, HOCHGELADEN};
use crate::web::Status;
use crate::zeit::Zeitpunkt;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::io::Write as _;
use std::time::Duration;

/// So lange darf eine Anfrage der Prüfung dauern.
const FRIST: Duration = Duration::from_secs(15);
/// So viel liest die Prüfung von einer Antwort höchstens.
const KOERPER_MAX: usize = 8 * 1024 * 1024;
/// Die Einstellung mit dem Ergebnis der letzten Selbstprüfung.
pub const EINSTELLUNG: &str = "webspace.pruefung";

// ------------------------------------------------------------ Netz

/// Nur für Tests: wohin die Prüfung dieser Website fragt und welcher Test-CA sie vertraut. Kein
/// Befehl und keine Seite der Oberfläche erreicht diese Funktion; ohne sie gilt das System.
#[doc(hidden)]
#[derive(Clone, Debug)]
pub struct Testnetz {
    /// Das Wurzelzertifikat der Test-CA (DER). Ihm allein wird vertraut.
    pub ca_der: Vec<u8>,
    /// Wohin der Name der Adresse führt.
    pub ip: IpAddr,
    pub https_port: u16,
    pub http_port: u16,
}

fn testnetze() -> &'static Mutex<HashMap<PathBuf, Testnetz>> {
    static N: OnceLock<Mutex<HashMap<PathBuf, Testnetz>>> = OnceLock::new();
    N.get_or_init(Default::default)
}

#[doc(hidden)]
pub fn testnetz_setzen(z: &Status, n: Testnetz) { testnetze().lock().unwrap_or_else(|e| e.into_inner()).insert(z.konfig.datenbank(), n); }

/// Nur für den Prüfserver (`--webspace`): dasselbe Testnetz für jede Website dieses Prozesses, auch
/// für eine, die erst später entsteht. Eine Angabe je Website ([`testnetz_setzen`]) geht vor.
#[doc(hidden)]
pub fn testnetz_fuer_alle(n: Testnetz) { testnetze().lock().unwrap_or_else(|e| e.into_inner()).insert(PathBuf::new(), n); }

/// Das Testnetz dieser Website, sonst das für alle; im ausgelieferten Programm immer `None`.
pub(super) fn testnetz(z: &Status) -> Option<Testnetz> {
    let n = testnetze().lock().unwrap_or_else(|e| e.into_inner());
    n.get(&z.konfig.datenbank()).or_else(|| n.get(&PathBuf::new())).cloned()
}

/// Was eine Anfrage ergab.
#[derive(Clone, Debug)]
pub enum Abruf {
    Antwort { status: u16, koepfe: reqwest::header::HeaderMap, koerper: Vec<u8> },
    /// Das Zertifikat ist ungültig (abgelaufen, für einen anderen Namen, unbekannte Stelle).
    Zertifikat(String),
    /// Keine Verbindung (abgelehnt, kein TLS, Name unbekannt).
    Keine(String),
    Zeit,
}

impl Abruf {
    fn status(&self) -> Option<u16> { if let Abruf::Antwort { status, .. } = self { Some(*status) } else { None } }
    fn koerper(&self) -> Option<&[u8]> { if let Abruf::Antwort { koerper, .. } = self { Some(koerper) } else { None } }
    fn kopf(&self, name: &str) -> Option<String> {
        if let Abruf::Antwort { koepfe, .. } = self { koepfe.get(name).and_then(|v| v.to_str().ok()).map(str::to_string) } else { None }
    }

    /// Kurz, für die Oberfläche.
    fn beschreibung(&self) -> Value {
        match self {
            Abruf::Antwort { status, .. } => json!({ "ergebnis": "antwort", "status": status }),
            Abruf::Zertifikat(t) => json!({ "ergebnis": "zertifikat", "text": t }),
            Abruf::Keine(t) => json!({ "ergebnis": "keine_verbindung", "text": t }),
            Abruf::Zeit => json!({ "ergebnis": "zeit" }),
        }
    }
}

/// Was der Webserver für eine Datei ausliefert ([`Netz::auslieferung`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Auslieferung {
    /// Status 200: Größe und SHA-256 des Körpers.
    Inhalt { groesse: u64, sha256: String },
    /// Ein anderer Status.
    Status(u16),
    /// Keine Antwort (Verbindung, Zertifikat, Zeit).
    Keine(String),
}

/// Fragt die Adresse einer Website: Rechner aus `website.adresse` (`host` oder `host:port`).
pub struct Netz {
    client: reqwest::Client,
    host: String,
    port: Option<u16>,
    test: Option<Testnetz>,
    /// Als welche Fassung von Chrome sich die Prüfung meldet ([`chrome_fassung`]).
    chrome: u64,
}

/// Die Hauptfassung von Chrome an einem Tag (Sekunden seit 1970): Chrome 131 erschien am
/// 12. November 2024, seither etwa jeden Monat eine. So altert die Kennung der Prüfung nicht mit
/// Publisher; eine Fassung daneben fällt nicht auf, denn viele Browser hinken nach.
fn chrome_fassung(jetzt: u64) -> u64 {
    const CHROME_131: u64 = 1_731_369_600;
    131 + jetzt.saturating_sub(CHROME_131) / (30 * 86_400)
}

/// Die Köpfe, die Chrome unter Windows jeder Anfrage mitgibt. Die Prüfung meldet sich wie ein
/// Besucher: Ein Server, der Besuchern anderes ausliefert als der Prüfung, soll sie nicht schon an
/// ihrem Namen erkennen (docs/SICHERHEIT.md › 13 sagt, woran er sie trotzdem erkennen kann).
fn browser_koepfe(chrome: u64) -> reqwest::header::HeaderMap {
    use reqwest::header::{HeaderValue, ACCEPT_ENCODING, ACCEPT_LANGUAGE, USER_AGENT};
    let mut k = reqwest::header::HeaderMap::new();
    if let Ok(w) = HeaderValue::from_str(&format!("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{chrome}.0.0.0 Safari/537.36")) {
        k.insert(USER_AGENT, w);
    }
    k.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("de-DE,de;q=0.9,en-US;q=0.8,en;q=0.7"));
    // Nur, was die Prüfung selbst entpackt ([`Entpacker`]); Chrome nennt dazu br und zstd.
    k.insert(ACCEPT_ENCODING, HeaderValue::from_static("gzip, deflate"));
    k
}

/// Was Chrome für eine Datei als `Accept` und `Sec-Fetch-Dest`/`-Mode` nennt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Anfrageart {
    accept: &'static str,
    ziel: &'static str,
    modus: &'static str,
}

/// Die Art der Anfrage nach der Endung von `pfad`: eine Seite wie beim Aufrufen, Stile, Skripte und
/// Bilder wie aus einer Seite geladen, Schriften, `suche.json` und verschlüsselte Bilder (`.bin`)
/// wie über `fetch`.
fn art_der_anfrage(pfad: &str) -> Anfrageart {
    const SEITE: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7";
    const BILD: &str = "image/avif,image/webp,image/apng,image/svg+xml,image/*,*/*;q=0.8";
    let pfad = pfad.split(['?', '#']).next().unwrap_or_default();
    let name = pfad.rsplit('/').next().unwrap_or_default();
    let endung = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    let (accept, ziel, modus) = match endung.as_str() {
        "css" => ("text/css,*/*;q=0.1", "style", "no-cors"),
        "js" | "mjs" => ("*/*", "script", "no-cors"),
        "webp" | "png" | "jpg" | "jpeg" | "gif" | "avif" | "svg" | "ico" => (BILD, "image", "no-cors"),
        "woff2" | "woff" | "ttf" | "otf" => ("*/*", "font", "cors"),
        "json" | "bin" => ("*/*", "empty", "cors"),
        _ => (SEITE, "document", "navigate"),
    };
    Anfrageart { accept, ziel, modus }
}

pub(crate) fn rustls_einrichten() {
    static EINMAL: std::sync::Once = std::sync::Once::new();
    EINMAL.call_once(|| {
        // ring wie bei SSH: ohne C-Werkzeuge im Bau. Ihm fehlt der hybride Schlüsseltausch nach
        // ML-KEM. Die Prüfung liest nur, was ohnehin öffentlich ist; ein Geheimnis (das
        // API-Token) schickt nur `cloudflare`, und das lässt sich jederzeit widerrufen
        // (docs/SICHERHEIT.md › 13).
        #[allow(deprecated)]
        let anbieter = rustls::crypto::ring::default_provider();
        let _ = anbieter.install_default();
    });
}

/// Der eigene Fehler einer Anfrage, wenn er im Zertifikat liegt. Ein `io::Error` nennt als
/// `source` die Quelle seines inneren Fehlers, nicht diesen selbst; deshalb auch `get_ref`.
pub(crate) fn zertifikat_fehler(e: &(dyn std::error::Error + 'static)) -> Option<String> {
    if let Some(r @ rustls::Error::InvalidCertificate(_)) = e.downcast_ref::<rustls::Error>() { return Some(r.to_string()); }
    if let Some(innen) = e.downcast_ref::<std::io::Error>().and_then(std::io::Error::get_ref) {
        if let Some(t) = zertifikat_fehler(innen) { return Some(t); }
    }
    e.source().and_then(zertifikat_fehler)
}

impl Netz {
    /// Bei ausgeschalteter Website-Funktion 409 `website_aus`: Jede Anfrage an die Adresse der
    /// Website (Prüfung, Probe, Abgleich) braucht ein `Netz`.
    pub fn neu(z: &Status, adresse: &str) -> Ergebnis<Netz> {
        z.website_noetig()?;
        rustls_einrichten();
        let (host, port) = match adresse.rsplit_once(':') {
            Some((h, p)) if p.bytes().all(|b| b.is_ascii_digit()) && !h.contains(':') => (h.to_string(), p.parse::<u16>().ok()),
            _ => (adresse.to_string(), None),
        };
        if host.is_empty() || !host.chars().all(|c| c.is_ascii_alphanumeric() || ".-".contains(c)) {
            return Err(Fehler::konflikt("Die Adresse der Website ist ungültig. Trage sie unter Website › Angaben ein, etwa beispiel.example.org."));
        }
        let test = testnetz(z);
        let jetzt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let chrome = chrome_fassung(jetzt);
        let mut b = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(FRIST)
            .connect_timeout(FRIST)
            .default_headers(browser_koepfe(chrome))
            .no_proxy();
        if let Some(t) = &test {
            let ca = reqwest::Certificate::from_der(&t.ca_der).map_err(|e| Fehler::intern(format!("Test-CA: {e}")))?;
            b = b.tls_certs_only([ca]).resolve(&host, std::net::SocketAddr::new(t.ip, 0));
        }
        let client = b.build().map_err(|e| Fehler::intern(format!("HTTPS lässt sich nicht einrichten: {e}")))?;
        Ok(Netz { client, host, port, test, chrome })
    }

    /// Gibt einer Anfrage nach `pfad` die Köpfe, die Chrome dafür schickte: `Accept` und
    /// `Sec-Fetch-*` je nach Art der Datei ([`art_der_anfrage`]), über HTTPS die Client Hints.
    /// `aus_der_website`: wie aus einer ihrer Seiten heraus (`Referer` der Startseite), sonst wie
    /// eingetippt.
    fn wie_ein_browser(&self, mut a: reqwest::RequestBuilder, https: bool, art: Anfrageart, aus_der_website: bool) -> reqwest::RequestBuilder {
        a = a.header(reqwest::header::ACCEPT, art.accept);
        if art.ziel == "document" { a = a.header("upgrade-insecure-requests", "1"); }
        if aus_der_website { a = a.header(reqwest::header::REFERER, self.url(https, "/")); }
        if https {
            // Chrome nennt Client Hints und Sec-Fetch-* nur sicheren Herkünften.
            let v = self.chrome;
            a = a
                .header("sec-ch-ua", format!("\"Google Chrome\";v=\"{v}\", \"Chromium\";v=\"{v}\", \"Not_A Brand\";v=\"24\""))
                .header("sec-ch-ua-mobile", "?0")
                .header("sec-ch-ua-platform", "\"Windows\"")
                .header("sec-fetch-site", if aus_der_website { "same-origin" } else { "none" })
                .header("sec-fetch-mode", art.modus)
                .header("sec-fetch-dest", art.ziel);
            if art.ziel == "document" { a = a.header("sec-fetch-user", "?1"); }
        }
        a
    }

    /// Die Adresse für `pfad` (beginnt mit `/`).
    pub fn url(&self, https: bool, pfad: &str) -> String {
        let port = match &self.test {
            Some(t) => Some(if https { t.https_port } else { t.http_port }),
            None => self.port,
        };
        let schema = if https { "https" } else { "http" };
        // Der Standardport steht nicht in der Adresse, wie in der Weiterleitung eines Servers.
        match port.filter(|p| *p != if https { 443 } else { 80 }) {
            Some(p) => format!("{schema}://{}:{p}{pfad}", self.host),
            None => format!("{schema}://{}{pfad}", self.host),
        }
    }

    /// Die erwartete Weiterleitung von HTTP nach HTTPS für `pfad`.
    fn https_ziel(&self, pfad: &str) -> String { self.url(true, pfad) }

    /// Holt `pfad` wie ein Besucher, der die Adresse eintippt.
    pub async fn holen(&self, https: bool, pfad: &str) -> Abruf {
        abrufen(self.wie_ein_browser(self.client.get(self.url(https, pfad)), https, art_der_anfrage(pfad), false)).await
    }

    /// Holt `pfad` über HTTPS wie ein Besucher, der von der Startseite kommt (`Referer`, damit die
    /// Regel für Einbettungen nicht umleitet), am Zwischenspeicher vorbei wie beim Neuladen ohne
    /// Zwischenspeicher (`Cache-Control: no-cache`), und bildet die Prüfsumme des Körpers, ohne ihn
    /// zu halten; gepackt Ausgeliefertes entpackt sie dabei. Gelesen werden höchstens `hoechstens`
    /// + 1 Bytes; die Frist wächst mit der Größe (für den Abgleich).
    ///
    /// `auch_503`: Im Wartungsmodus kommt der Hinweis mit diesem Status.
    pub async fn auslieferung(&self, pfad: &str, hoechstens: u64, auch_503: bool) -> Auslieferung {
        let frist = FRIST + Duration::from_secs(hoechstens / (256 * 1024));
        let anfrage = self
            .wie_ein_browser(self.client.get(self.url(true, pfad)), true, art_der_anfrage(pfad), true)
            .header(reqwest::header::CACHE_CONTROL, "no-cache")
            .header(reqwest::header::PRAGMA, "no-cache")
            .timeout(frist);
        let mut r = match anfrage.send().await {
            Ok(r) => r,
            Err(e) if e.is_timeout() => return Auslieferung::Keine("Zeit abgelaufen".into()),
            Err(e) => return Auslieferung::Keine(zertifikat_fehler(&e).unwrap_or_else(|| e.to_string())),
        };
        let status = r.status().as_u16();
        if status != 200 && !(auch_503 && status == 503) { return Auslieferung::Status(status); }
        let mut e = match Entpacker::neu(&r, Pruefsumme::neu(hoechstens)) {
            Ok(e) => e,
            Err(t) => return Auslieferung::Keine(t),
        };
        loop {
            match r.chunk().await {
                // Eine volle Senke bricht das Entpacken ab; gezählt ist dann mehr als erlaubt.
                Ok(Some(c)) => {
                    if e.schreiben(&c).is_err() { break; }
                }
                Ok(None) => break,
                Err(e) if e.is_timeout() => return Auslieferung::Keine("Zeit abgelaufen".into()),
                Err(e) => return Auslieferung::Keine(e.to_string()),
            }
        }
        let ganz = e.fertig().is_ok();
        let p = e.senke();
        if !ganz && p.n <= hoechstens { return Auslieferung::Keine(NICHT_ENTPACKT.into()); }
        Auslieferung::Inhalt { groesse: p.n, sha256: hex::encode(sha2::Digest::finalize(p.h.clone())) }
    }

    /// Schickt ein Formular wie ein Browser auf der Website `herkunft` (`Origin`) über `fetch`.
    pub async fn senden(&self, https: bool, pfad: &str, herkunft: &str, koerper: String) -> Abruf {
        let art = Anfrageart { accept: "*/*", ziel: "empty", modus: "cors" };
        let anfrage = self
            .wie_ein_browser(self.client.post(self.url(https, pfad)), https, art, true)
            .header(reqwest::header::ORIGIN, herkunft)
            .header(reqwest::header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(koerper);
        abrufen(anfrage).await
    }
}

const NICHT_ENTPACKT: &str = "Die gepackte Antwort ließ sich nicht entpacken.";

/// Entpackt einen Körper mit `Content-Encoding` gzip oder deflate beim Lesen, ohne ihn gepackt zu
/// halten. Die Grenze der Senke gilt für das Entpackte: Wenige Bytes, die sich zu Gigabytes
/// entpacken, füllen nichts.
struct Entpacker<W: std::io::Write> {
    art: Packung<W>,
    /// So viele gepackte Bytes kamen an. Ohne Körper (etwa bei einer Weiterleitung) ist nichts zu
    /// entpacken, auch wenn der Kopf gzip nennt.
    gelesen: u64,
}

enum Packung<W: std::io::Write> {
    Keine(W),
    Gzip(flate2::write::GzDecoder<W>),
    Deflate(flate2::write::ZlibDecoder<W>),
}

impl<W: std::io::Write> Entpacker<W> {
    /// Nach `Content-Encoding` der Antwort; eine Packung, die die Prüfung nicht genannt hat, ist ein
    /// Fehler mit einem Satz.
    fn neu(r: &reqwest::Response, w: W) -> Result<Self, String> {
        let kodierung = r.headers().get(reqwest::header::CONTENT_ENCODING).map(|v| String::from_utf8_lossy(v.as_bytes()).trim().to_ascii_lowercase());
        Self::mit(kodierung.as_deref(), w)
    }

    fn mit(kodierung: Option<&str>, w: W) -> Result<Self, String> {
        let art = match kodierung {
            None | Some("" | "identity") => Packung::Keine(w),
            Some("gzip" | "x-gzip") => Packung::Gzip(flate2::write::GzDecoder::new(w)),
            Some("deflate") => Packung::Deflate(flate2::write::ZlibDecoder::new(w)),
            Some(k) => return Err(format!("Der Webserver packt die Antwort als {k:?}, obwohl die Prüfung nur gzip und deflate nennt.")),
        };
        Ok(Entpacker { art, gelesen: 0 })
    }

    fn schreiben(&mut self, b: &[u8]) -> std::io::Result<()> {
        self.gelesen += b.len() as u64;
        match &mut self.art {
            Packung::Keine(w) => w.write_all(b),
            Packung::Gzip(d) => d.write_all(b),
            Packung::Deflate(d) => d.write_all(b),
        }
    }

    /// Schreibt den Rest in die Senke; `Err`, wenn das Gepackte unvollständig oder kaputt war oder
    /// die Senke voll ist.
    fn fertig(&mut self) -> std::io::Result<()> {
        if self.gelesen == 0 { return Ok(()); }
        match &mut self.art {
            Packung::Keine(_) => Ok(()),
            Packung::Gzip(d) => d.try_finish(),
            Packung::Deflate(d) => d.try_finish(),
        }
    }

    fn senke(&self) -> &W {
        match &self.art {
            Packung::Keine(w) => w,
            Packung::Gzip(d) => d.get_ref(),
            Packung::Deflate(d) => d.get_ref(),
        }
    }
}

/// Zählt und hasht, was ankommt, und nimmt höchstens `hoechstens` + 1 Bytes an: Mehr braucht es
/// nicht, um „zu groß“ zu erkennen.
struct Pruefsumme {
    h: sha2::Sha256,
    n: u64,
    hoechstens: u64,
}

impl Pruefsumme {
    fn neu(hoechstens: u64) -> Pruefsumme { Pruefsumme { h: sha2::Sha256::default(), n: 0, hoechstens } }
}

impl std::io::Write for Pruefsumme {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let rest = usize::try_from(self.hoechstens.saturating_add(1).saturating_sub(self.n)).unwrap_or(usize::MAX);
        let teil = &b[..b.len().min(rest)];
        sha2::Digest::update(&mut self.h, teil);
        self.n += teil.len() as u64;
        if self.n > self.hoechstens { return Err(std::io::Error::other("zu groß")); }
        Ok(b.len())
    }

    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

/// Sammelt höchstens [`KOERPER_MAX`] Bytes; was darüber hinausgeht, fehlt.
#[derive(Default)]
struct Koerper(Vec<u8>);

impl std::io::Write for Koerper {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let rest = KOERPER_MAX - self.0.len();
        if rest == 0 && !b.is_empty() { return Err(std::io::Error::other("voll")); }
        let n = b.len().min(rest);
        self.0.extend_from_slice(&b[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

/// Schickt eine Anfrage und liest höchstens `KOERPER_MAX` Bytes der Antwort, gepackt Ausgeliefertes
/// entpackt.
async fn abrufen(anfrage: reqwest::RequestBuilder) -> Abruf {
    let mut r = match anfrage.send().await {
        Ok(r) => r,
        Err(e) if e.is_timeout() => return Abruf::Zeit,
        Err(e) => return zertifikat_fehler(&e).map(Abruf::Zertifikat).unwrap_or_else(|| Abruf::Keine(e.to_string())),
    };
    let status = r.status().as_u16();
    let koepfe = r.headers().clone();
    let mut e = match Entpacker::neu(&r, Koerper::default()) {
        Ok(e) => e,
        Err(t) => return Abruf::Keine(t),
    };
    loop {
        match r.chunk().await {
            Ok(Some(c)) => {
                if e.schreiben(&c).is_err() { break; }
            }
            Ok(None) => break,
            Err(e) if e.is_timeout() => return Abruf::Zeit,
            Err(e) => return Abruf::Keine(e.to_string()),
        }
    }
    let ganz = e.fertig().is_ok();
    let koerper = &e.senke().0;
    if !ganz && koerper.len() < KOERPER_MAX { return Abruf::Keine(NICHT_ENTPACKT.into()); }
    Abruf::Antwort { status, koepfe, koerper: koerper.clone() }
}

fn zufall(n: usize) -> String {
    use rand::RngCore;
    let mut b = vec![0u8; n];
    rand::rngs::OsRng.fill_bytes(&mut b);
    hex::encode(b)
}

pub(super) async fn website_adresse(z: &Status) -> Ergebnis<String> {
    let a: String = sqlx::query_scalar("SELECT adresse FROM website WHERE id = 1").fetch_one(&z.db).await?;
    if a.is_empty() { return Err(Fehler::neu(axum::http::StatusCode::CONFLICT, "adresse_fehlt", "Trage erst die Adresse der Website ein (Website › Angaben).")); }
    Ok(a)
}

// ------------------------------------------------------------ Adresse

/// Was die Probe über eine Adresse ergab.
struct Probe {
    https: Abruf,
    http: Option<Abruf>,
}

impl Probe {
    fn passt(a: &Abruf, inhalt: &str) -> bool { a.status() == Some(200) && a.koerper() == Some(inhalt.as_bytes()) }
}

async fn proben(s: &Sftp, web: &str, netz: &Netz) -> Ergebnis<Probe> {
    let name = format!("publisher-probe-{}.txt", zufall(8));
    let inhalt = format!("publisher-probe {}\n", zufall(16));
    let r = async {
        s.schreiben_bytes(web, &name, inhalt.as_bytes(), RECHTE_ORDNER).await?;
        let https = netz.holen(true, &format!("/{name}")).await;
        let http = if Probe::passt(&https, &inhalt) { None } else { Some(netz.holen(false, &format!("/{name}")).await) };
        Ok::<_, Fehler>(Probe { https, http })
    }
    .await;
    let weg = s.loeschen(web, &name).await;
    let p = r?;
    weg?;
    // Passt der Inhalt, stimmt die Adresse; sonst zählt die Antwort nicht.
    Ok(Probe {
        https: if Probe::passt(&p.https, &inhalt) { p.https } else { nicht_passend(p.https) },
        http: p.http.map(|h| if Probe::passt(&h, &inhalt) { h } else { nicht_passend(h) }),
    })
}

const ANDERER_ORDNER: &str = "Unter der Adresse antwortet ein anderer Ordner.";

/// Eine Antwort ohne den Inhalt der Probe heißt: Unter der Adresse liegt ein anderer Ordner.
fn nicht_passend(a: Abruf) -> Abruf {
    match a {
        Abruf::Antwort { status: 200, .. } => Abruf::Keine(ANDERER_ORDNER.into()),
        anders => anders,
    }
}

/// Hat unter der Adresse überhaupt ein Webserver geantwortet?
fn erreicht(a: &Abruf) -> bool { matches!(a, Abruf::Antwort { .. } | Abruf::Zertifikat(_)) || matches!(a, Abruf::Keine(t) if t == ANDERER_ORDNER) }

/// Die üblichen Web-Ordner unter dem Ordner, in dem SFTP beginnt. Dazu kommen Ordner mit dem
/// Namen der Domain und zuletzt der Startordner selbst.
const KANDIDATEN: [&str; 5] = ["public_html", "htdocs", "www", "html", "httpdocs"];

/// `webspace_ordner_finden`: sucht den Web-Ordner zur Adresse der Website. In jeden vorhandenen
/// Kandidaten legt die Werkstatt eine zufällige Probedatei und ruft sie über die Adresse ab, erst
/// über HTTPS, sonst über HTTP; die Datei verschwindet gleich wieder. Gewählt wird nichts, das tut
/// danach `webspace_ordner_setzen`. Antwortet unter der Adresse gar kein Webserver, endet die Suche
/// beim ersten Ordner. → `{webOrdner (oder null), https, httpsGrund, geprueft}`
pub async fn ordner_finden(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let adresse = website_adresse(z).await?;
    let sperre = super::sperren(z).await;
    let netz = Netz::neu(z, &adresse)?;
    let w = webspace::zeile(z).await?.ok_or_else(webspace::nicht_eingerichtet)?;
    let s = verbindung::verbinden(&webspace::zugang(z, &w).await?).await?;
    let r = finden(&s, &adresse, &netz).await;
    s.schliessen().await;
    drop(sperre);
    let (gefunden, geprueft) = r?;
    let (ordner, https, grund) = match gefunden {
        Some((o, p)) if p.https.status() == Some(200) => (Some(o), true, Value::Null),
        Some((o, p)) => (Some(o), false, p.https.beschreibung()),
        None => (None, false, Value::Null),
    };
    Ok(json!({ "webOrdner": ordner, "https": https, "httpsGrund": grund, "geprueft": geprueft }))
}

/// Die vorhandenen Kandidaten als echte Pfade, jeder einmal, nie „/“ und keiner mit `.ssh` (ein
/// Heimatordner ist kein Web-Ordner): [`KANDIDATEN`], mit
/// `adresse` die Ordner mit dem Namen der Domain, zuletzt der Startordner. Auch das Wiederherstellen
/// vom Webspace sucht hier (ohne Adresse) nach `publisher/`.
pub(crate) async fn kandidaten(s: &Sftp, adresse: Option<&str>) -> Ergebnis<Vec<String>> {
    let start = s.realpath(".").await?;
    let mut namen: Vec<String> = KANDIDATEN.iter().map(|n| (*n).to_string()).collect();
    if let Some(adresse) = adresse {
        let host = adresse.split(':').next().unwrap_or(adresse);
        let domain = host.strip_prefix("www.").unwrap_or(host);
        for n in [host.to_string(), domain.to_string(), format!("www.{domain}")] {
            if !namen.contains(&n) && statik::pfad_sicher(&n) && !n.contains('/') { namen.push(n); }
        }
    }
    let mut ordner = namen.iter().map(|n| verbindung::verbinden_pfad(&start, n)).collect::<Ergebnis<Vec<_>>>()?;
    ordner.push(start);
    let mut echt: Vec<String> = Vec::new();
    for o in ordner {
        if s.art(&o).await?.is_none() { continue; }
        let Ok(e) = s.realpath(&o).await else { continue };
        if e == "/" || echt.contains(&e) || s.wurzel_pruefen(&e).await.is_err() { continue; }
        if s.art(&verbindung::verbinden_pfad(&e, ".ssh")?).await?.is_none() { echt.push(e); }
    }
    Ok(echt)
}

/// Die Kandidaten der Reihe nach; der erste, dessen Probe unter der Adresse erscheint, mit ihrer Probe.
async fn finden(s: &Sftp, adresse: &str, netz: &Netz) -> Ergebnis<(Option<(String, Probe)>, Vec<String>)> {
    let mut geprueft: Vec<String> = Vec::new();
    for echt in kandidaten(s, Some(adresse)).await? {
        geprueft.push(echt.clone());
        let p = match proben(s, &echt, netz).await {
            Ok(p) => p,
            Err(f) => {
                tracing::info!("Webspace: keine Probe in {} ({})", verbindung::sichtbar(&echt), f.code);
                continue;
            }
        };
        if p.https.status() == Some(200) || p.http.as_ref().is_some_and(|h| h.status() == Some(200)) { return Ok((Some((echt, p)), geprueft)); }
        if !erreicht(&p.https) && !p.http.as_ref().is_some_and(erreicht) { break; }
    }
    Ok((None, geprueft))
}

/// `webspace_adresse_pruefen`: Gehören Web-Ordner und Adresse zusammen, und antwortet HTTPS mit
/// gültigem Zertifikat?
pub async fn adresse_pruefen(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let adresse = website_adresse(z).await?;
    let sperre = super::sperren(z).await;
    let netz = Netz::neu(z, &adresse)?;
    let (w, s) = webspace::verbinden_eingerichtet(z).await?;
    let web = w.web_ordner.clone().unwrap_or_default();
    let p = proben(&s, &web, &netz).await;
    s.schliessen().await;
    let p = p?;
    let https = p.https.status() == Some(200);
    let http = p.http.as_ref().is_some_and(|h| h.status() == Some(200));
    if !https && !http {
        let mut grund = String::new();
        if let Abruf::Antwort { status: 401, .. } = p.https { grund = " Die Adresse verlangt ein Passwort, das nicht von Publisher stammt (etwa ein Verzeichnisschutz beim Hoster). Nimm es heraus und prüfe noch einmal; das Passwort der Website setzt Publisher selbst.".into(); }
        return Err(Fehler::neu(
            FREMDER_DIENST,
            "adresse_passt_nicht",
            format!("Unter {adresse} antwortet nicht der gewählte Web-Ordner. Prüfe die Adresse unter Website › Angaben und den Web-Ordner; manche Hoster liefern einen Unterordner aus.{grund}"),
        )
        .mit_details(json!({ "https": p.https.beschreibung(), "http": p.http.as_ref().map(Abruf::beschreibung) })));
    }
    sqlx::query(crate::db::sql!(
        "UPDATE webspace SET adresse = $1, adresse_geprueft = {j}, https = CASE WHEN $2 THEN {j} END, geaendert = {j} WHERE id = 1",
        j = crate::db::JETZT
    ))
    .bind(&adresse)
    .bind(https)
    .execute(&z.db)
    .await?;
    drop(sperre);
    // Die geprüfte Adresse geht in briefkasten.php ein, und mit HTTPS darf die Website hinaus.
    statik::nachziehen(z).await;
    Ok(json!({ "adresse": adresse, "https": https, "httpsGrund": if https { Value::Null } else { p.https.beschreibung() } }))
}

// ------------------------------------------------------------ Selbstprüfung

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stufe {
    Gruen,
    Gelb,
    Rot,
}

/// Ein Punkt der Selbstprüfung.
#[derive(Clone, Debug, Serialize)]
pub struct Punkt {
    pub name: &'static str,
    pub stufe: Stufe,
    pub text: String,
}

fn punkt(name: &'static str, stufe: Stufe, text: impl Into<String>) -> Punkt { Punkt { name, stufe, text: text.into() } }

/// Das Ergebnis einer Selbstprüfung.
#[derive(Clone, Debug, Serialize)]
pub struct Pruefung {
    pub zeit: String,
    pub adresse: String,
    pub ordner: String,
    pub stufe: Stufe,
    pub punkte: Vec<Punkt>,
    /// Nur wenn `publisher/` im Web-Ordner liegt (innen): Hat die Anfrage nach `stand.json` darin
    /// gezeigt, dass die Sperre wirkt (403, 404 oder 410)? Ohne diese Bestätigung legt die Werkstatt
    /// dort keine Notfallsicherung ab (docs/SICHERHEIT.md › 6.1). 401 bestätigt nichts: Dann
    /// verlangt der Server nur das Passwort der ganzen Website.
    #[serde(rename = "publisherGesperrt", skip_serializing_if = "Option::is_none")]
    pub publisher_gesperrt: Option<bool>,
}

/// Die Köpfe, die `.htaccess` für jede Antwort setzt (`Header always set` außerhalb von
/// `<FilesMatch>`).
pub fn koepfe_aus(htaccess: &str) -> Vec<(String, String)> {
    let mut aus = Vec::new();
    let mut tiefe = 0usize;
    for z in htaccess.lines() {
        let t = z.trim();
        if t.starts_with("<FilesMatch") || t.starts_with("<Files ") { tiefe += 1; }
        if t.starts_with("</FilesMatch") || t.starts_with("</Files>") { tiefe = tiefe.saturating_sub(1); }
        if tiefe > 0 { continue; }
        if let Some(rest) = t.strip_prefix("Header always set ") {
            if let Some((name, wert)) = rest.split_once(' ') {
                aus.push((name.to_string(), wert.trim().trim_matches('"').to_string()));
            }
        }
    }
    aus
}

fn verweigert(a: &Abruf) -> bool { matches!(a.status(), Some(401 | 403 | 404 | 410)) }

/// `webspace_pruefen`: die Selbstprüfung auf Knopfdruck.
pub async fn pruefen_befehl(k: &Kontext) -> Ergebnis<Value> { crate::befehle::wert(selbstpruefung(&k.z).await?) }

/// Prüft die hochgeladene Website über ihre Adresse und merkt sich das Ergebnis.
pub async fn selbstpruefung(z: &Status) -> Ergebnis<Pruefung> {
    let adresse = website_adresse(z).await?;
    let _sperre = super::sperren(z).await;
    let ausgabe = z.konfig.daten.join(AUSGABE);
    let ordner = statik::zeiger(&ausgabe, HOCHGELADEN).ok_or_else(|| Fehler::konflikt("Es ist noch nichts übertragen."))?;
    let lokal = ausgabe.join(&ordner);
    let index = tokio::fs::read(lokal.join("web/index.html")).await?;
    let htaccess = tokio::fs::read_to_string(lokal.join("web/.htaccess")).await.unwrap_or_default();
    let passwort = lokal.join("publisher/.htpasswd").is_file();
    // Im Wartungsmodus antworten die Startseite und alles, was gerade fehlt, mit 503 und dem Hinweis
    // (`statik::htaccess::wartung`); ohne `mod_rewrite` mit 200.
    let wartung = htaccess.contains(statik::htaccess::WARTUNG);
    let w = webspace::zeile(z).await?.ok_or_else(|| Fehler::konflikt("Für diese Website ist kein Webspace eingerichtet."))?;
    let https_gemerkt = w.https.is_some() && w.adresse.as_deref() == Some(adresse.as_str());
    let netz = Netz::neu(z, &adresse)?;
    let mut punkte = Vec::new();

    // Erreichbar über HTTPS, mit genau dieser Startseite.
    let start = netz.holen(true, "/").await;
    let ueber_https = match &start {
        Abruf::Antwort { status: 401, .. } if passwort => {
            punkte.push(punkt("startseite", Stufe::Gruen, "Die Website antwortet über HTTPS und verlangt das Passwort."));
            true
        }
        Abruf::Antwort { status: 200, .. } if passwort => {
            punkte.push(punkt("startseite", Stufe::Rot, "Die Website antwortet ohne Passwort, obwohl sie eines verlangt: Der Webspace beachtet .htaccess nicht. Frage beim Hoster nach „AllowOverride“, oder nimm das Passwort heraus."));
            true
        }
        Abruf::Antwort { status: 200 | 503, koerper, .. } if wartung && *koerper == index => {
            punkte.push(punkt("startseite", Stufe::Gruen, "Die Website antwortet über HTTPS und zeigt den Hinweis des Wartungsmodus."));
            true
        }
        Abruf::Antwort { status: 200, koerper, .. } if *koerper == index => {
            punkte.push(punkt("startseite", Stufe::Gruen, "Die Website antwortet über HTTPS mit gültigem Zertifikat."));
            true
        }
        Abruf::Antwort { status: 200, .. } => {
            punkte.push(punkt("startseite", Stufe::Gelb, "Über HTTPS antwortet eine andere Fassung der Startseite. Vielleicht hält ein Zwischenspeicher des Hosters sie noch; prüfe später noch einmal."));
            true
        }
        Abruf::Antwort { status, .. } => {
            punkte.push(punkt("startseite", Stufe::Rot, format!("Die Startseite antwortet über HTTPS mit Status {status}. Prüfe Web-Ordner und Adresse.")));
            false
        }
        Abruf::Zertifikat(t) => {
            punkte.push(punkt("startseite", Stufe::Rot, format!("Das Zertifikat für {adresse} ist nicht gültig ({t}). Richte beim Hoster ein Zertifikat ein, oft „Let's Encrypt“ im Kundenmenü.")));
            false
        }
        Abruf::Keine(_) | Abruf::Zeit => {
            punkte.push(punkt("startseite", Stufe::Rot, format!("Über HTTPS ist {adresse} nicht erreichbar. Richte beim Hoster HTTPS ein, dann prüfe die Adresse noch einmal.")));
            false
        }
    };

    // HTTP leitet auf HTTPS.
    let http = netz.holen(false, "/").await;
    let nach_https = http.kopf("location").is_some_and(|o| o == netz.https_ziel("/"));
    if ueber_https && matches!(http.status(), Some(301 | 302 | 303 | 307 | 308)) && nach_https {
        punkte.push(punkt("weiterleitung", Stufe::Gruen, "HTTP leitet auf HTTPS um."));
    } else if ueber_https && !https_gemerkt {
        punkte.push(punkt("weiterleitung", Stufe::Gelb, "HTTPS ist noch nicht geprüft: Prüfe die Adresse und übertrage die Website neu, dann leitet HTTP auf HTTPS um."));
    } else if ueber_https && passwort && http.status() == Some(401) {
        // Apache prüft das Passwort vor den Regeln aus .htaccess, die umleiten.
        punkte.push(punkt("weiterleitung", Stufe::Gelb, "Über HTTP fragt die Website zuerst nach dem Passwort und leitet erst danach auf HTTPS um. Wer die Adresse ohne https:// eintippt, schickt das Passwort beim ersten Besuch unverschlüsselt. Gib die Adresse deshalb immer mit https:// weiter; danach merkt sich der Browser HTTPS."));
    } else if ueber_https {
        punkte.push(punkt("weiterleitung", Stufe::Gelb, "HTTP leitet nicht auf HTTPS um. Meist fehlt mod_rewrite, oder der Webspace beachtet .htaccess nicht."));
    }

    // Die Köpfe aus .htaccess.
    let erwartet = koepfe_aus(&htaccess);
    let antwort = if ueber_https { &start } else { &http };
    if antwort.status().is_some() && !erwartet.is_empty() {
        let fehlen: Vec<&str> = erwartet.iter().filter(|(n, w)| antwort.kopf(n).as_deref() != Some(w.as_str())).map(|(n, _)| n.as_str()).collect();
        if fehlen.is_empty() {
            punkte.push(punkt("koepfe", Stufe::Gruen, "Die Sicherheitsköpfe aus .htaccess kommen an."));
        } else if fehlen.len() == erwartet.len() {
            punkte.push(punkt("koepfe", Stufe::Gelb, "Der Webspace beachtet .htaccess nicht (oder mod_headers fehlt). Die Richtlinie in den Seiten wirkt weiter, Sperren und Passwort für die ganze Website aber nicht. Frage beim Hoster nach „AllowOverride All“."));
        } else {
            punkte.push(punkt("koepfe", Stufe::Gelb, format!("Diese Köpfe kommen nicht wie in .htaccess an: {}. Vielleicht setzt der Hoster eigene.", fehlen.join(", "))));
        }
    }

    // Nichts Verborgenes ist erreichbar.
    let schema = ueber_https;
    let mut offen = Vec::new();
    let innen = (w.publisher_lage.as_deref() == Some("innen"))
        .then(|| w.publisher_ordner.as_deref().zip(w.web_ordner.as_deref()).and_then(|(p, web)| p.strip_prefix(web)).map(|r| format!("{r}/stand.json")))
        .flatten();
    let mut publisher_gesperrt = (w.publisher_lage.as_deref() == Some("innen")).then_some(false);
    for pfad in ["/.htaccess".to_string()].into_iter().chain(innen.clone()) {
        let status = netz.holen(schema, &pfad).await.status();
        if status == Some(200) { offen.push(pfad.clone()); }
        if Some(&pfad) == innen.as_ref() { publisher_gesperrt = Some(matches!(status, Some(403 | 404 | 410))); }
    }
    punkte.push(if offen.is_empty() {
        punkt("verborgen", Stufe::Gruen, ".htaccess und publisher/ sind von außen nicht zu lesen.")
    } else {
        punkt("verborgen", Stufe::Rot, format!("Von außen lesbar: {}. Der Webspace beachtet .htaccess nicht; frage beim Hoster nach „AllowOverride All“.", offen.join(", ")))
    });

    // Skripte laufen nicht.
    let (w2, s) = webspace::verbinden_eingerichtet(z).await?;
    let skripte = skript_probe(&s, &w2, &netz, schema, &lokal).await;
    s.schliessen().await;
    punkte.push(skripte?);

    // WordPress-Adressen und Autorenseiten gibt es nicht.
    let mut antworten = Vec::new();
    for pfad in ["/wp-login.php", "/xmlrpc.php", "/wp-json/"] {
        let a = netz.holen(schema, pfad).await;
        if !verweigert(&a) && !(wartung && a.status() == Some(503)) { antworten.push(format!("{pfad} ({})", a.status().map_or("keine Antwort".into(), |s| s.to_string()))); }
    }
    punkte.push(if antworten.is_empty() {
        punkt("wordpress", Stufe::Gruen, "Adressen von WordPress antworten nicht.")
    } else {
        punkt("wordpress", Stufe::Rot, format!("Unter der Adresse antwortet etwas anderes: {}. Liegt im Web-Ordner noch eine alte Installation?", antworten.join(", ")))
    });
    let autor = netz.holen(schema, "/?author=1").await;
    punkte.push(match &autor {
        a if passwort && a.status() == Some(401) => punkt("autor", Stufe::Gruen, "/?author=1 verlangt das Passwort wie jede Seite."),
        Abruf::Antwort { status: 503, koerper, .. } if wartung && *koerper == index => punkt("autor", Stufe::Gruen, "/?author=1 zeigt den Hinweis des Wartungsmodus."),
        Abruf::Antwort { status: 200, koerper, .. } if *koerper == index => punkt("autor", Stufe::Gruen, "/?author=1 zeigt unverändert die Startseite."),
        a => punkt("autor", Stufe::Gelb, format!("/?author=1 antwortet anders als die Startseite ({}). Eine statische Website hat keine Autorenseiten.", a.status().map_or("keine Antwort".into(), |s| s.to_string()))),
    });

    // Der Briefkasten: Er antwortet, und die letzte Probe passt zu ihm.
    if let Some(p) = briefkasten_punkt(z, &netz, schema, &lokal).await? { punkte.push(p); }

    // Lücken beim Hochladen.
    let luecken: i64 = sqlx::query_scalar("SELECT coalesce((SELECT mit_luecke FROM uebertragungen WHERE beendet IS NOT NULL AND fehler IS NULL ORDER BY id DESC LIMIT 1), 0)").fetch_one(&z.db).await?;
    if luecken > 0 {
        // Nicht „ungefährlich“: Wer in diesem Augenblick eine Seite aufrief, bekam einen Fehler.
        // Die Regeln der Website bleiben aber in Kraft, denn .htaccess, .htpasswd und
        // briefkasten.php ersetzt Publisher so nie (verbindung::NUR_UNTEILBAR).
        punkte.push(punkt(
            "luecke",
            Stufe::Gelb,
            format!("Der Webspace kennt posix-rename nicht: Bei der letzten Übertragung fehlten {luecken} Dateien einen Augenblick lang, und wer sie gerade aufrief, bekam einen Fehler. .htaccess, .htpasswd und briefkasten.php ersetzt Publisher so nie; ihre Regeln gelten ohne Lücke. Frage beim Hoster nach SFTP mit „posix-rename@openssh.com“."),
        ));
    }

    let stufe = punkte.iter().map(|p| p.stufe).max().unwrap_or(Stufe::Gruen);
    let p = Pruefung { zeit: Zeitpunkt::jetzt().rfc3339_millis(), adresse, ordner, stufe, punkte, publisher_gesperrt };
    crate::db::einstellung_setzen(&z.db, EINSTELLUNG, &serde_json::to_value(&p)?).await?;
    Ok(p)
}

/// Liegt ein Briefkasten oben: Ein GET beantwortet er mit 405 (PHP läuft, `sodium` ist da), und
/// die letzte Probe zählt, wenn sie dieser `briefkasten.php` galt. Fehlt er, weil PHP als Text
/// kam, steht das hier rot.
async fn briefkasten_punkt(z: &Status, netz: &Netz, https: bool, lokal: &std::path::Path) -> Ergebnis<Option<Punkt>> {
    use super::probe::Ausgang;
    let probe = super::probe::letzte(z).await?;
    let Ok(php) = tokio::fs::read(lokal.join("web").join(super::briefkasten::DATEI)).await else {
        return Ok(probe.filter(|p| p.grund == "kein_php").map(|p| punkt("briefkasten", Stufe::Rot, p.text)));
    };
    let a = netz.holen(https, &format!("/{}", super::briefkasten::DATEI)).await;
    if a.status() != Some(405) {
        let wie = a.status().map_or("keine Antwort".to_string(), |s| format!("Status {s}"));
        return Ok(Some(punkt("briefkasten", Stufe::Rot, format!("briefkasten.php antwortet nicht wie erwartet ({wie}); das Kontaktformular nimmt dann nichts an. Starte die Probe des Briefkastens für Einzelheiten."))));
    }
    Ok(Some(match probe {
        Some(p) if p.sha256 != statik::sha256(&php) => punkt("briefkasten", Stufe::Gelb, "Der Briefkasten ist neu und noch nicht geprobt. Starte die Probe des Briefkastens."),
        Some(p) => match p.ausgang {
            Ausgang::Bestanden if p.mit_vorbehalt() => punkt("briefkasten", Stufe::Gelb, p.text),
            Ausgang::Bestanden => punkt("briefkasten", Stufe::Gruen, p.text),
            Ausgang::Gescheitert => punkt("briefkasten", Stufe::Rot, p.text),
            Ausgang::Offen => punkt("briefkasten", Stufe::Gelb, p.text),
        },
        None => punkt("briefkasten", Stufe::Gelb, "Der Briefkasten ist noch nicht geprobt; bis dahin zeigen die Seiten statt des Formulars einen Hinweis. Prüfe die Adresse, dann starte die Probe."),
    }))
}

/// Lädt kurz ein PHP-Skript hoch und ruft es auf: Es darf nicht laufen.
async fn skript_probe(s: &Sftp, w: &webspace::Zeile, netz: &Netz, https: bool, lokal: &std::path::Path) -> Ergebnis<Punkt> {
    let web = w.web_ordner.as_deref().unwrap_or_default();
    let ordner = if lokal.join("web/medien").is_dir() { "medien/" } else { "" };
    let name = format!("{ordner}probe-{}.php", zufall(8));
    let merkmal = zufall(8);
    let skript = format!("<?php echo 'publisher-' . '{merkmal}' . '-' . (6 * 7);\n");
    s.schreiben_bytes(web, &name, skript.as_bytes(), RECHTE_ORDNER).await?;
    let a = netz.holen(https, &format!("/{name}")).await;
    let weg = s.loeschen(web, &name).await;
    weg?;
    let lief = a.koerper().is_some_and(|k| String::from_utf8_lossy(k).contains(&format!("publisher-{merkmal}-42")));
    Ok(if lief {
        punkt("skripte", Stufe::Rot, "PHP läuft im Web-Ordner, obwohl .htaccess es verbietet. Der Webspace beachtet .htaccess nicht; frage beim Hoster nach „AllowOverride All“.")
    } else if a.status() == Some(401) {
        punkt("skripte", Stufe::Gruen, "Ohne Passwort ist kein Skript im Web-Ordner erreichbar.")
    } else if verweigert(&a) {
        punkt("skripte", Stufe::Gruen, "Skripte im Web-Ordner laufen nicht.")
    } else if a.status() == Some(200) {
        punkt("skripte", Stufe::Gelb, "Ein Skript im Web-Ordner kommt als Text zurück, statt verweigert zu werden. Der Webspace beachtet .htaccess nicht.")
    } else {
        punkt("skripte", Stufe::Gelb, "Ob Skripte laufen, ließ sich nicht prüfen (keine Antwort).")
    })
}

/// Die letzte Selbstprüfung, wenn es eine gibt.
pub async fn letzte(z: &Status) -> Ergebnis<Option<Value>> { crate::db::einstellung(&z.db, EINSTELLUNG).await }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn koepfe_aus_htaccess() {
        let h = crate::statik::htaccess::text(&[], &crate::statik::Webspace { briefkasten: true, ..Default::default() }, true, None);
        let k = koepfe_aus(&h);
        let namen: Vec<&str> = k.iter().map(|(n, _)| n.as_str()).collect();
        assert!(namen.contains(&"Content-Security-Policy") && namen.contains(&"Strict-Transport-Security") && namen.contains(&"X-Frame-Options"), "{namen:?}");
        assert!(!namen.contains(&"Cache-Control"), "nur Köpfe für jede Antwort");
        assert!(k.iter().all(|(_, w)| !w.starts_with('"') && !w.ends_with('"')));
    }

    #[test]
    fn meldet_sich_wie_ein_browser() {
        assert_eq!(chrome_fassung(0), 131);
        assert_eq!(chrome_fassung(1_731_369_600), 131);
        // 7. Dezember 2026: etwa zwei Jahre später, zwei Dutzend Fassungen weiter.
        assert!((150..=160).contains(&chrome_fassung(1_796_601_600)), "{}", chrome_fassung(1_796_601_600));
        let k = browser_koepfe(155);
        let ua = k[reqwest::header::USER_AGENT].to_str().unwrap();
        assert!(ua.starts_with("Mozilla/5.0 (Windows NT 10.0; Win64; x64)") && ua.contains(" Chrome/155.0.0.0 "), "{ua}");
        assert!(!ua.to_ascii_lowercase().contains("publisher") && !ua.to_ascii_lowercase().contains("pruef"), "{ua}");
        assert_eq!(k[reqwest::header::ACCEPT_ENCODING], "gzip, deflate");
        assert_eq!(art_der_anfrage("/").ziel, "document");
        assert_eq!(art_der_anfrage("/?author=1").ziel, "document");
        assert_eq!(art_der_anfrage("/notizen/").modus, "navigate");
        assert_eq!(art_der_anfrage("/theme/basis-a1b2.css").ziel, "style");
        assert_eq!(art_der_anfrage("/theme/basis.js").ziel, "script");
        assert_eq!(art_der_anfrage("/medien/a-480.WEBP").ziel, "image");
        assert_eq!(art_der_anfrage("/schriften/x.woff2").modus, "cors");
        assert_eq!(art_der_anfrage("/suche.json").ziel, "empty");
        assert_eq!(art_der_anfrage("/feed.xml").ziel, "document");
    }

    fn gepackt(art: &str, daten: &[u8]) -> Vec<u8> {
        match art {
            "gzip" => {
                let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
                z.write_all(daten).unwrap();
                z.finish().unwrap()
            }
            _ => {
                let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
                z.write_all(daten).unwrap();
                z.finish().unwrap()
            }
        }
    }

    fn entpackt(art: Option<&str>, b: &[u8], hoechstens: u64) -> (bool, u64, String) {
        let mut e = Entpacker::mit(art, Pruefsumme::neu(hoechstens)).unwrap();
        for stueck in b.chunks(7) {
            if e.schreiben(stueck).is_err() { break; }
        }
        let ganz = e.fertig().is_ok();
        let p = e.senke();
        (ganz, p.n, hex::encode(sha2::Digest::finalize(p.h.clone())))
    }

    #[test]
    fn entpackt_gzip_und_deflate_mit_grenze() {
        let text = "<!doctype html><title>Werkstatt</title>".repeat(50).into_bytes();
        let soll = crate::statik::sha256(&text);
        for art in [None, Some("gzip"), Some("deflate")] {
            let b = art.map_or(text.clone(), |a| gepackt(a, &text));
            assert_eq!(entpackt(art, &b, 1 << 20), (true, text.len() as u64, soll.clone()), "{art:?}");
            // Genau so groß wie erwartet geht; ein Byte weniger erlaubt ist „zu groß“.
            assert_eq!(entpackt(art, &b, text.len() as u64).1, text.len() as u64, "{art:?}");
            assert_eq!(entpackt(art, &b, text.len() as u64 - 1).1, text.len() as u64, "{art:?}: gezählt bis eins darüber");
        }
        // Eine Bombe: 16 MiB Nullen aus wenigen KiB; entpackt wird nur bis zur Grenze.
        let bombe = gepackt("gzip", &vec![0u8; 16 << 20]);
        assert!(bombe.len() < 64 * 1024, "{}", bombe.len());
        let (_, n, _) = entpackt(Some("gzip"), &bombe, 1000);
        assert_eq!(n, 1001);
        // Kaputt oder abgeschnitten: nicht ganz.
        let b = gepackt("gzip", &text);
        assert!(!entpackt(Some("gzip"), &b[..b.len() - 4], 1 << 20).0);
        assert!(!entpackt(Some("deflate"), b"kein zlib", 1 << 20).0);
        // Ohne Körper ist nichts zu entpacken; eine nicht genannte Packung ist ein Fehler.
        assert!(entpackt(Some("gzip"), b"", 10).0);
        assert!(Entpacker::mit(Some("br"), Koerper::default()).is_err());
        // Der Körper der Selbstprüfung hört bei KOERPER_MAX auf.
        let mut e = Entpacker::mit(Some("gzip"), Koerper::default()).unwrap();
        let _ = e.schreiben(&gepackt("gzip", &vec![b'a'; KOERPER_MAX + 10]));
        assert_eq!(e.senke().0.len(), KOERPER_MAX);
    }
}
