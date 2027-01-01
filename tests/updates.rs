//! Updates der Werkstatt (docs/UPDATES.md; docs/UMBAU.md › 12.4, Schritt 7): Manifest und Signatur
//! entstehen im Test, signiert mit dem privaten Testschlüssel aus `vertrauen/test/`, und liegen
//! auf einem Webserver mit Test-CA (`gemeinsam::http`). Die Werkstatt prüft mit dem öffentlichen
//! Testschlüssel, den der Test ihr gibt (`Werkstatt::updates_testen`); im Programm gilt nur der
//! eingebaute.

use crate::gemeinsam::http::{Art, Einstellung, Sonder, Webserver};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use base64::Engine;
use ed25519_dalek::{Signer, SigningKey};
use http_body_util::BodyExt;
use publisher::konfig::FASSUNG;
use publisher::schluesselbund::Schluesselbund;
use publisher::updates::{self, Pruefschluessel};
use publisher::werkstatt::{self, Werkstatt};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const RECHNER: &str = "updates.example.org";
const ANDERER: &str = "anderer.example.org";
const TEST_PUB: &str = include_str!("../vertrauen/test/paketschluessel-test.pub");
const TEST_KEY: &str = include_str!("../vertrauen/test/paketschluessel-test.key");

/// Der private Testschlüssel (PKCS#8, RFC 8410: 16 feste Bytes, dann der Seed).
fn testschluessel() -> SigningKey {
    let b64: String = TEST_KEY.lines().filter(|z| !z.starts_with('#') && !z.starts_with("-----") && !z.trim().is_empty()).collect();
    let der = base64::engine::general_purpose::STANDARD.decode(b64).unwrap();
    assert_eq!(der.len(), 48);
    assert_eq!(der[..16], [0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20]);
    let k = SigningKey::from_bytes(der[16..].try_into().unwrap());
    // Der öffentliche Testschlüssel gehört zu genau diesem privaten.
    let spki = [&[0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00][..], k.verifying_key().as_bytes()].concat();
    let pem = format!("-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----\n", base64::engine::general_purpose::STANDARD.encode(spki));
    assert_eq!(Pruefschluessel::aus_pem(&pem).unwrap(), Pruefschluessel::aus_pem(TEST_PUB).unwrap());
    k
}

/// Die laufende Fassung um eine Nebenfassung erhöht (`1.0.0` → `1.1.0`), oder um zwei.
fn hoeher(um: u64) -> String {
    let kern = FASSUNG.split(['-', '+']).next().unwrap();
    let z: Vec<u64> = kern.split('.').map(|t| t.parse().unwrap()).collect();
    format!("{}.{}.0", z[0], z[1] + um)
}

fn sha256(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }

fn eigenes_system() -> &'static str { updates::eigenes_system().expect("Für dieses System gibt es keine Pakete; die Tests der Updates laufen auf Windows, macOS und Linux mit deb oder rpm.") }

/// Der Dateiname des Pakets für `system`, wie ihn der Bau nennt.
fn dateiname(system: &str, fassung: &str) -> String {
    match system {
        "windows-x86_64" => format!("Publisher_{fassung}_x64-setup.exe"),
        "macos-aarch64" => format!("Publisher_{fassung}_aarch64.dmg"),
        "macos-x86_64" => format!("Publisher_{fassung}_x64.dmg"),
        "linux-x86_64-deb" => format!("publisher_{fassung}_amd64.deb"),
        _ => format!("publisher-{fassung}-1.x86_64.rpm"),
    }
}

/// Ein Paket: Bytes, die nach nichts aussehen, größer als ein Manifest sein darf.
fn paket(fassung: &str) -> Vec<u8> { (0..200_000u32).map(|i| (i.wrapping_mul(31) ^ fassung.len() as u32) as u8).collect() }

/// Ein Manifest im Format 1 für alle Systeme; jedes nennt dasselbe Paket.
fn manifest(fassung: &str, paket: &[u8]) -> Value {
    let mut dateien = serde_json::Map::new();
    for s in updates::SYSTEME {
        dateien.insert(s.into(), json!({ "datei": dateiname(s, fassung), "groesse": paket.len(), "sha256": sha256(paket) }));
    }
    json!({
        "format": 1,
        "produkt": "publisher",
        "fassung": fassung,
        "datum": "2027-01-15",
        "neuerungen": { "de": "Schneller und leiser.", "en": "Faster and quieter." },
        "dateien": dateien,
    })
}

struct Probe {
    w: Arc<Werkstatt>,
    schluesselbund: Schluesselbund,
    server: Webserver,
    schluessel: SigningKey,
    /// Der Web-Ordner der Quelle; die Updates liegen in `updates/`.
    quelle: tempfile::TempDir,
    wurzel: tempfile::TempDir,
    /// Jede Antwort der Werkstatt, für die Suche nach dem Passwort.
    antworten: Mutex<Vec<String>>,
}

async fn probe() -> Probe {
    let wurzel = tempfile::tempdir().unwrap();
    let quelle = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(quelle.path().join("updates")).unwrap();
    let server = Webserver::starten(Einstellung { ordner: quelle.path().to_path_buf(), art: Art::Roh { php: false } }, &[RECHNER, ANDERER, "github.com", updates::GITHUB_DOWNLOADS[0], updates::GITHUB_DOWNLOADS[1]]).await;
    let schluesselbund = Schluesselbund::im_arbeitsspeicher();
    let w = Werkstatt::aus_repository(wurzel.path(), schluesselbund.clone()).await.unwrap();
    w.updates_testen(Pruefschluessel::aus_pem(TEST_PUB).unwrap(), Some(server.netz()));
    Probe { w, schluesselbund, server, schluessel: testschluessel(), quelle, wurzel, antworten: Mutex::new(Vec::new()) }
}

impl Probe {
    fn adresse(&self) -> String { format!("https://{RECHNER}:{}/updates", self.server.https_port) }

    fn wurzel(&self) -> &Path { self.wurzel.path() }

    async fn befehl(&self, name: &str, argumente: Value) -> (StatusCode, Value) {
        assert!(werkstatt::BEFEHLE.iter().any(|v| v.name == name), "{name} fehlt in BEFEHLE");
        let koerper = json!({ "name": name, "argumente": argumente }).to_string();
        let anfrage = Request::post("/api/werkstatt").header("content-type", "application/json").header("x-publisher-api", "1").body(Body::from(koerper)).unwrap();
        let r = werkstatt::app(self.w.clone()).oneshot(anfrage).await.unwrap();
        let status = r.status();
        let bytes = r.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&bytes).to_string();
        self.antworten.lock().unwrap().push(text.clone());
        (status, serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    async fn ok(&self, name: &str, argumente: Value) -> Value {
        let (status, v) = self.befehl(name, argumente).await;
        assert_eq!(status, StatusCode::OK, "{name}: {v}");
        v
    }

    async fn quelle_setzen(&self) -> Value { self.ok("updates_einstellungen_setzen", json!({ "adresse": format!("{}/", self.adresse()) })).await }

    /// Legt eine Datei an die Quelle (`updates/<name>`).
    fn ablegen(&self, name: &str, inhalt: &[u8]) { std::fs::write(self.quelle.path().join("updates").join(name), inhalt).unwrap(); }

    /// Legt Manifest und Signatur an die Quelle, signiert mit `schluessel`.
    fn veroeffentlichen_mit(&self, roh: &[u8], schluessel: &SigningKey) {
        self.ablegen(updates::MANIFEST, roh);
        self.ablegen(updates::SIGNATUR, &schluessel.sign(roh).to_bytes());
    }

    /// Manifest (signiert mit dem Testschlüssel) und die Pakete.
    fn veroeffentlichen(&self, m: &Value, paket: &[u8]) {
        for s in updates::SYSTEME {
            if let Some(d) = m["dateien"][s]["datei"].as_str() {
                if updates::dateiname_gueltig(d) {
                    self.ablegen(d, paket);
                }
            }
        }
        self.veroeffentlichen_mit(&serde_json::to_vec_pretty(m).unwrap(), &self.schluessel);
    }

    /// „Jetzt prüfen“; liefert den Stand.
    async fn pruefen(&self) -> Value { self.ok("updates_pruefen", json!({})).await }

    /// Prüft und erwartet eine Ablehnung mit diesem Grund; kein Update im Stand.
    async fn abgelehnt(&self, grund: &str) -> Value {
        let s = self.pruefen().await;
        assert_eq!(s["letzte"]["ergebnis"], "fehler", "{s}");
        assert_eq!(s["letzte"]["grund"], grund, "{s}");
        assert!(s["update"].is_null(), "{s}");
        assert!(s["letzte"]["fassung"].is_null(), "{s}");
        s
    }

    /// Die Dateien in `<wurzel>/updates/`.
    fn geladen(&self) -> Vec<String> {
        let Ok(d) = std::fs::read_dir(self.wurzel().join(updates::ORDNER)) else { return Vec::new() };
        let mut v: Vec<String> = d.map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
        v.sort();
        v
    }
}

/// Alle Dateien unter `ordner`, rekursiv.
fn alle_dateien(ordner: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(ordner).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            v.extend(alle_dateien(&p));
        } else {
            v.push(p);
        }
    }
    v
}

#[tokio::test]
async fn gueltiges_update_wird_erkannt_geladen_und_geprueft() {
    let p = probe().await;
    let neu = hoeher(1);
    let s = p.ok("updates_stand", json!({})).await;
    assert_eq!(s["fassung"], FASSUNG);
    assert_eq!(s["system"], eigenes_system());
    assert!(s["adresse"].is_null() && s["letzte"].is_null() && s["update"].is_null() && s["paket"].is_null(), "{s}");
    assert_eq!(s["vonSelbst"], true);
    assert!(p.server.anfragen().is_empty(), "Lesen fragt nirgends");
    assert!(!p.wurzel().join(werkstatt::DATEI).exists(), "Lesen und Ablehnen schreiben nichts");

    let s = p.quelle_setzen().await;
    assert_eq!(s["adresse"], p.adresse(), "ohne / am Ende");
    let e: Value = serde_json::from_slice(&std::fs::read(p.wurzel().join(werkstatt::DATEI)).unwrap()).unwrap();
    assert_eq!(e["updates"]["adresse"], p.adresse());
    // Noch nichts an der Quelle.
    p.abgelehnt("nicht_gefunden").await;
    assert_eq!(p.server.anfragen(), ["https:/updates/werkstatt.json.sig"]);

    let bytes = paket(&neu);
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    let s = p.pruefen().await;
    assert_eq!(s["letzte"]["ergebnis"], "update", "{s}");
    assert_eq!(s["letzte"]["fassung"], neu);
    assert_eq!(s["update"]["fassung"], neu);
    assert_eq!(s["update"]["datum"], "2027-01-15");
    assert_eq!(s["update"]["neuerungen"]["de"], "Schneller und leiser.");
    assert_eq!(s["update"]["neuerungen"]["en"], "Faster and quieter.");
    assert_eq!(s["update"]["groesse"], bytes.len());
    assert_eq!(s["update"]["datei"], dateiname(eigenes_system(), &neu));
    assert!(s["paket"].is_null());
    // Erst die Signatur, dann das Manifest; das Paket lädt erst der Knopf.
    assert_eq!(p.server.anfragen(), ["https:/updates/werkstatt.json.sig", "https:/updates/werkstatt.json"]);
    let gemerkt: Value = serde_json::from_slice(&std::fs::read(p.wurzel().join(updates::ERGEBNIS)).unwrap()).unwrap();
    assert_eq!(gemerkt["pruefung"]["ergebnis"], "update");
    assert_eq!(gemerkt["pruefung"]["fassung"], neu);

    let s = p.ok("updates_laden", json!({})).await;
    let datei = dateiname(eigenes_system(), &neu);
    assert_eq!(s["paket"]["fassung"], neu);
    assert_eq!(s["paket"]["datei"], datei);
    assert_eq!(s["paket"]["groesse"], bytes.len());
    assert_eq!(p.geladen(), std::slice::from_ref(&datei));
    assert_eq!(std::fs::read(p.wurzel().join(updates::ORDNER).join(&datei)).unwrap(), bytes);
    assert_eq!(p.server.anfragen(), [format!("https:/updates/{datei}")]);

    // Eine noch neuere Fassung: Nach dem Laden bleibt nur sie.
    let neuer = hoeher(2);
    let bytes2 = paket(&neuer);
    p.veroeffentlichen(&manifest(&neuer, &bytes2), &bytes2);
    assert_eq!(p.pruefen().await["update"]["fassung"], neuer);
    assert_eq!(p.ok("updates_stand", json!({})).await["paket"]["fassung"], neu, "das geladene Paket bleibt bis zum nächsten Laden");
    let s = p.ok("updates_laden", json!({})).await;
    let datei2 = dateiname(eigenes_system(), &neuer);
    assert_eq!(s["paket"]["datei"], datei2);
    assert_eq!(p.geladen(), std::slice::from_ref(&datei2));

    // Installieren: im Test gibt es kein Programmfenster; unter macOS installiert der Betreiber selbst,
    // und unter Linux installiert nur das installierte Programm.
    let (status, f) = p.befehl("updates_installieren", json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(f["code"], if cfg!(windows) { "ohne_fenster" } else { "von_hand" }, "{f}");
    assert_eq!(p.geladen(), std::slice::from_ref(&datei2));

    // Ein Paket, das sich nach dem Laden ändert, installiert die Werkstatt nie; sie löscht es.
    let ort = p.wurzel().join(updates::ORDNER).join(&datei2);
    let mut anders = std::fs::read(&ort).unwrap();
    anders[1000] ^= 1;
    std::fs::write(&ort, &anders).unwrap();
    let (status, f) = p.befehl("updates_installieren", json!({})).await;
    assert_eq!((status, f["code"].as_str()), (StatusCode::CONFLICT, Some("pruefsumme")), "{f}");
    assert!(p.geladen().is_empty());
    assert!(p.ok("updates_stand", json!({})).await["paket"].is_null());
    let (status, f) = p.befehl("updates_installieren", json!({})).await;
    assert_eq!((status, f["code"].as_str()), (StatusCode::CONFLICT, Some("kein_paket")));

    // Wieder laden; nach einem Neustart zeigt die Werkstatt die letzte Prüfung und das Paket.
    p.ok("updates_laden", json!({})).await;
    p.w.schliessen().await;
    let w = Werkstatt::aus_repository(p.wurzel(), p.schluesselbund.clone()).await.unwrap();
    w.updates_testen(Pruefschluessel::aus_pem(TEST_PUB).unwrap(), Some(p.server.netz()));
    let s = w.updates_stand().await;
    assert_eq!(s["letzte"]["fassung"], neuer);
    assert_eq!(s["paket"]["datei"], datei2);
    assert!(s["update"].is_null(), "das Manifest selbst merkt sich die Werkstatt nicht; sie prüft neu");
    w.schliessen().await;
}

/// Ist der Ordner `updates` beim Installieren eine Verknüpfung (Junction), startet die Werkstatt
/// nichts und löscht auch nichts: Über eine Junction ließe sich zwischen Prüfen und Starten eine
/// andere Datei unterschieben (Nachprüfung N-1).
#[cfg(windows)]
#[tokio::test]
async fn installieren_nicht_ueber_eine_verknuepfung() {
    let p = probe().await;
    p.quelle_setzen().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    p.pruefen().await;
    p.ok("updates_laden", json!({})).await;
    let ordner = p.wurzel().join(updates::ORDNER);
    let woanders = p.wurzel().join("woanders");
    std::fs::rename(&ordner, &woanders).unwrap();
    let s = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&ordner).arg(&woanders).stdout(std::process::Stdio::null()).status().unwrap();
    assert!(s.success(), "mklink /J scheiterte");
    let (status, f) = p.befehl("updates_installieren", json!({})).await;
    assert_eq!((status, f["code"].as_str()), (StatusCode::CONFLICT, Some("weg")), "{f}");
    assert!(woanders.join(dateiname(eigenes_system(), &neu)).exists(), "das geprüfte Paket bleibt");
    assert!(!p.ok("updates_stand", json!({})).await["paket"].is_null());

    // Wieder ein gewöhnlicher Ordner: wie sonst bis zum fehlenden Programmfenster.
    std::fs::remove_dir(&ordner).unwrap();
    std::fs::rename(&woanders, &ordner).unwrap();
    let (status, f) = p.befehl("updates_installieren", json!({})).await;
    assert_eq!((status, f["code"].as_str()), (StatusCode::CONFLICT, Some("ohne_fenster")), "{f}");
}

/// Startet die Werkstatt neu, nachdem `aendern` `updates.json` verändert hat (so wie ein fremdes
/// Programm mit den Rechten des Betreibers es könnte).
async fn neustart(p: &Probe, aendern: impl FnOnce(&mut Value)) -> Arc<Werkstatt> {
    let ort = p.wurzel().join(updates::ERGEBNIS);
    let mut g: Value = serde_json::from_slice(&std::fs::read(&ort).unwrap()).unwrap();
    aendern(&mut g);
    std::fs::write(&ort, serde_json::to_vec_pretty(&g).unwrap()).unwrap();
    let w = Werkstatt::aus_repository(p.wurzel(), p.schluesselbund.clone()).await.unwrap();
    w.updates_testen(Pruefschluessel::aus_pem(TEST_PUB).unwrap(), Some(p.server.netz()));
    w
}

/// Installieren nach einem Neustart: abgelehnt mit `pruefsumme`, das Paket ist gelöscht und
/// nicht mehr im Stand.
async fn installieren_abgelehnt(w: &Werkstatt, ort: &Path) {
    let f = w.updates_installieren().await.unwrap_err();
    assert_eq!((f.status, f.code), (StatusCode::CONFLICT, "pruefsumme"), "{}", f.text);
    assert!(!ort.exists(), "{} ist noch da", ort.display());
    assert!(w.updates_stand().await["paket"].is_null());
    w.schliessen().await;
}

#[tokio::test]
async fn gefaelschtes_updates_json_nach_neustart_wird_abgelehnt() {
    let p = probe().await;
    p.quelle_setzen().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    p.pruefen().await;
    p.ok("updates_laden", json!({})).await;
    p.w.schliessen().await;
    let ordner = p.wurzel().join(updates::ORDNER);
    let echt = ordner.join(dateiname(eigenes_system(), &neu));
    let gemerkt = std::fs::read(p.wurzel().join(updates::ERGEBNIS)).unwrap();

    // Ein fremdes Programm legt ein eigenes Installationsprogramm ab und trägt es mit Fassung,
    // Größe und Prüfsumme in updates.json ein, mit eigenem Manifest und eigener Signatur.
    let boese = b"MZ ein anderes Programm".repeat(1000);
    let name = dateiname(eigenes_system(), "99.0.0");
    let fremd = ordner.join(&name);
    std::fs::write(&fremd, &boese).unwrap();
    let falsch = SigningKey::from_bytes(&[9; 32]);
    let roh = serde_json::to_vec(&manifest("99.0.0", &boese)).unwrap();
    let b64 = base64::engine::general_purpose::STANDARD;
    let w = neustart(&p, |g| {
        g["paket"] = json!({
            "fassung": "99.0.0", "datei": name, "groesse": boese.len(), "sha256": sha256(&boese), "zeit": "2027-01-15T00:00:00.000Z",
            "manifest": b64.encode(&roh), "signatur": b64.encode(falsch.sign(&roh).to_bytes()),
        });
    })
    .await;
    assert!(w.updates_stand().await["paket"].is_null(), "ein Paket ohne gültige Signatur zeigt die Seite nicht");
    installieren_abgelehnt(&w, &fremd).await;

    // Dasselbe mit dem echten Manifest und seiner Signatur, aber dem fremden Dateinamen: Das
    // Manifest nennt eine andere Datei.
    std::fs::write(p.wurzel().join(updates::ERGEBNIS), &gemerkt).unwrap();
    std::fs::write(&fremd, &boese).unwrap();
    let w = neustart(&p, |g| {
        g["paket"]["fassung"] = json!("99.0.0");
        g["paket"]["datei"] = json!(name);
        g["paket"]["groesse"] = json!(boese.len());
        g["paket"]["sha256"] = json!(sha256(&boese));
    })
    .await;
    installieren_abgelehnt(&w, &fremd).await;

    // Der echte Name, aber ein anderer Inhalt mit passender Prüfsumme in updates.json: Es zählt die
    // Prüfsumme aus dem signierten Manifest. Der Stand zeigt die Angaben aus dem Manifest.
    std::fs::write(p.wurzel().join(updates::ERGEBNIS), &gemerkt).unwrap();
    let mut anders = bytes.clone();
    anders[5] ^= 1;
    std::fs::write(&echt, &anders).unwrap();
    let w = neustart(&p, |g| {
        g["paket"]["fassung"] = json!("99.0.0");
        g["paket"]["sha256"] = json!(sha256(&anders));
    })
    .await;
    let s = w.updates_stand().await;
    assert_eq!(s["paket"]["fassung"], neu, "{s}");
    assert_eq!(s["paket"]["groesse"], bytes.len());
    installieren_abgelehnt(&w, &echt).await;

    // Ohne Manifest und Signatur (etwa von Hand geschrieben) gilt kein Paket; der Neustart räumt
    // die Datei fort.
    std::fs::write(p.wurzel().join(updates::ERGEBNIS), &gemerkt).unwrap();
    std::fs::write(&echt, &bytes).unwrap();
    let w = neustart(&p, |g| {
        let o = g["paket"].as_object_mut().unwrap();
        o.remove("manifest");
        o.remove("signatur");
    })
    .await;
    assert!(w.updates_stand().await["paket"].is_null());
    assert!(p.geladen().is_empty(), "{:?}", p.geladen());
    w.schliessen().await;
}

#[tokio::test]
async fn falsche_oder_fremde_signatur() {
    let p = probe().await;
    p.quelle_setzen().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    let roh = serde_json::to_vec_pretty(&manifest(&neu, &bytes)).unwrap();
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    assert_eq!(p.pruefen().await["letzte"]["ergebnis"], "update");

    // Verändertes Manifest (ein Byte mehr): Die Signatur passt nicht mehr, und das vorher
    // gefundene Update ist fort.
    p.ablegen(updates::MANIFEST, &[&roh[..], b" "].concat());
    let s = p.abgelehnt("signatur").await;
    let text = s["letzte"]["text"].as_str().unwrap();
    assert!(text.contains("nicht von SlowAutomatics signiert") && text.contains("nicht installieren"), "{text}");
    let (status, f) = p.befehl("updates_laden", json!({})).await;
    assert_eq!((status, f["code"].as_str()), (StatusCode::CONFLICT, Some("kein_update")));

    // Signiert mit einem anderen Schlüssel.
    p.veroeffentlichen_mit(&roh, &SigningKey::from_bytes(&[7; 32]));
    p.abgelehnt("signatur").await;

    // Signatur zu kurz, leer oder als Text.
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    let sig = std::fs::read(p.quelle.path().join("updates").join(updates::SIGNATUR)).unwrap();
    for falsch in [&sig[..63], &[][..], base64::engine::general_purpose::STANDARD.encode(&sig).as_bytes()] {
        p.ablegen(updates::SIGNATUR, falsch);
        let s = p.pruefen().await;
        assert_eq!(s["letzte"]["ergebnis"], "fehler");
        assert!(["signatur", "zu_gross"].contains(&s["letzte"]["grund"].as_str().unwrap()), "{s}");
    }

    // Erst die Signatur, dann JSON: Kaputtes JSON mit falscher Signatur ist ein Fall für die
    // Signatur; mit gültiger Signatur ist das Manifest fehlerhaft.
    p.veroeffentlichen_mit(b"{kaputt", &SigningKey::from_bytes(&[7; 32]));
    p.abgelehnt("signatur").await;
    p.veroeffentlichen_mit(b"{kaputt", &p.schluessel);
    p.abgelehnt("manifest").await;
}

#[tokio::test]
async fn nur_neuere_fassungen() {
    let p = probe().await;
    p.quelle_setzen().await;
    let kern = FASSUNG.split(['-', '+']).next().unwrap().to_string();
    let mut aelter = vec!["0.29.0".to_string()];
    if kern == FASSUNG {
        aelter.push(format!("{kern}-rc.1"));
    }
    for f in aelter.iter().chain([&FASSUNG.to_string(), &format!("{FASSUNG}+bau.7")]) {
        let bytes = paket(f);
        p.veroeffentlichen(&manifest(f, &bytes), &bytes);
        let s = p.pruefen().await;
        assert_eq!(s["letzte"]["ergebnis"], "aktuell", "{f}: {s}");
        assert_eq!(s["letzte"]["fassung"], f.as_str());
        assert!(s["update"].is_null(), "{f}");
        let (status, e) = p.befehl("updates_laden", json!({})).await;
        assert_eq!((status, e["code"].as_str()), (StatusCode::CONFLICT, Some("kein_update")), "{f}");
    }
    assert!(p.pruefen().await["letzte"]["text"].as_str().unwrap().contains("aktuell"));
    // Eine Vorabfassung der nächsten Fassung ist neuer.
    let vorab = format!("{}-beta.1", hoeher(1));
    let bytes = paket(&vorab);
    p.veroeffentlichen(&manifest(&vorab, &bytes), &bytes);
    assert_eq!(p.pruefen().await["update"]["fassung"], vorab);
    assert!(p.geladen().is_empty(), "Prüfen lädt nichts");
}

#[tokio::test]
async fn falsches_produkt_oder_format() {
    let p = probe().await;
    p.quelle_setzen().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    let mut m = manifest(&neu, &bytes);
    m["produkt"] = json!("wordpress");
    p.veroeffentlichen(&m, &bytes);
    p.abgelehnt("produkt").await;
    let mut m = manifest(&neu, &bytes);
    m["format"] = json!(2);
    p.veroeffentlichen(&m, &bytes);
    let s = p.abgelehnt("format").await;
    assert!(s["letzte"]["text"].as_str().unwrap().contains("Format 2"));
    // Unbekannte Felder übergeht die Werkstatt.
    let mut m = manifest(&neu, &bytes);
    m["zukunft"] = json!({ "kanal": "stabil" });
    m["dateien"]["haiku-x86_64"] = json!({ "datei": "x.hpkg" });
    m["dateien"][eigenes_system()]["signatur"] = json!("…");
    p.veroeffentlichen(&m, &bytes);
    assert_eq!(p.pruefen().await["update"]["fassung"], neu);
}

#[tokio::test]
async fn zu_grosse_antworten() {
    let p = probe().await;
    p.quelle_setzen().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    // Ein gültig signiertes Manifest über 64 KiB (mit Länge in der Antwort).
    let mut m = manifest(&neu, &bytes);
    m["polster"] = json!("x".repeat(70 * 1024));
    p.veroeffentlichen(&m, &bytes);
    let s = p.abgelehnt("zu_gross").await;
    assert!(s["letzte"]["text"].as_str().unwrap().contains("64 KiB"));

    // Ohne Länge und ohne Ende: Die Werkstatt bricht nach 64 KiB ab, statt alles zu lesen.
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    p.server.sonder("/updates/werkstatt.json", Some(Sonder::Endlos));
    p.abgelehnt("zu_gross").await;
    let gesendet = p.server.gesendet();
    assert!(gesendet < 64 * 1024 * 1024, "gesendet: {gesendet} Bytes");
    p.server.sonder("/updates/werkstatt.json", None);
    // Ebenso die Signatur.
    p.server.sonder("/updates/werkstatt.json.sig", Some(Sonder::Endlos));
    p.abgelehnt("zu_gross").await;
    p.server.sonder("/updates/werkstatt.json.sig", None);
    assert_eq!(p.pruefen().await["update"]["fassung"], neu);
}

#[tokio::test]
async fn weiterleitungen() {
    let p = probe().await;
    p.quelle_setzen().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    let port = p.server.https_port;
    // Auf einen anderen Rechner: nie.
    p.server.sonder("/updates/werkstatt.json.sig", Some(Sonder::Weiterleitung(format!("https://{ANDERER}:{port}/fremd/werkstatt.json.sig"))));
    p.server.anfragen();
    let s = p.abgelehnt("weiterleitung").await;
    assert!(s["letzte"]["text"].as_str().unwrap().contains(ANDERER), "{s}");
    assert_eq!(p.server.anfragen(), ["https:/updates/werkstatt.json.sig"]);
    // Auf HTTP: nie.
    p.server.sonder("/updates/werkstatt.json.sig", Some(Sonder::Weiterleitung(format!("http://{RECHNER}:{}/updates/werkstatt.json.sig", p.server.http_port))));
    p.abgelehnt("weiterleitung").await;
    assert_eq!(p.server.anfragen(), ["https:/updates/werkstatt.json.sig"]);
    // Auf demselben Rechner folgt sie.
    p.server.sonder("/updates/werkstatt.json.sig", Some(Sonder::Weiterleitung("/neu/werkstatt.json.sig".into())));
    std::fs::create_dir_all(p.quelle.path().join("neu")).unwrap();
    std::fs::copy(p.quelle.path().join("updates/werkstatt.json.sig"), p.quelle.path().join("neu/werkstatt.json.sig")).unwrap();
    assert_eq!(p.pruefen().await["update"]["fassung"], neu);
    assert_eq!(p.server.anfragen(), ["https:/updates/werkstatt.json.sig", "https:/neu/werkstatt.json.sig", "https:/updates/werkstatt.json"]);
    // Aber nicht im Kreis.
    p.server.sonder("/neu/werkstatt.json.sig", Some(Sonder::Weiterleitung("/updates/werkstatt.json.sig".into())));
    p.abgelehnt("weiterleitung").await;
}

/// Die Quelle ab Werk: GitHub leitet von „latest“ auf das Release seiner Fassung und von dort auf
/// seine Download-Server; das Paket kommt aus dem Release der geprüften Fassung. Auf andere Rechner
/// folgt Publisher auch GitHub nicht, und Signatur und Prüfsumme bleiben Pflicht.
#[tokio::test]
async fn quelle_ab_werk_ist_github() {
    const REPO: &str = "/FlorianBottermann-Noga/Publisher/releases";
    let p = probe().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    let datei = dateiname(eigenes_system(), &neu);
    let download = format!("https://{}", updates::GITHUB_DOWNLOADS[0]);
    let leiten = |name: &str, ziel: String| {
        p.server.sonder(&format!("{REPO}/latest/download/{name}"), Some(Sonder::Weiterleitung(format!("https://github.com{REPO}/download/v{neu}/{name}"))));
        p.server.sonder(&format!("{REPO}/download/v{neu}/{name}"), Some(Sonder::Weiterleitung(ziel)));
    };

    // Noch kein veröffentlichtes Release.
    let s = p.abgelehnt("nicht_gefunden").await;
    assert!(s["letzte"]["text"].as_str().unwrap().contains("GitHub"), "{s}");
    assert_eq!(p.server.anfragen(), [format!("https:{REPO}/latest/download/werkstatt.json.sig")]);

    // Der echte Weg: zwei Weiterleitungen je Datei, die letzte auf den Download-Server.
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    for name in [updates::SIGNATUR, updates::MANIFEST, datei.as_str()] {
        leiten(name, format!("{download}/updates/{name}"));
    }
    let s = p.pruefen().await;
    assert_eq!(s["update"]["fassung"], neu, "{s}");
    assert!(s["adresse"].is_null());
    assert_eq!(p.server.anfragen().len(), 6);
    p.ok("updates_laden", json!({})).await;
    assert_eq!(p.geladen(), std::slice::from_ref(&datei));
    assert_eq!(p.server.anfragen(), [format!("https:{REPO}/download/v{neu}/{datei}"), format!("https:/updates/{datei}")], "das Paket aus dem Release seiner Fassung, nicht aus „latest“");
    assert!(p.server.anmeldungen().is_empty(), "GitHub bekommt keine Anmeldung");

    // Auch vom Download-Server gilt nur, was zur Prüfsumme und zur Signatur passt.
    let mut anders = bytes.clone();
    anders[0] ^= 1;
    p.ablegen(&datei, &anders);
    let (status, f) = p.befehl("updates_laden", json!({})).await;
    assert_eq!((status.as_u16(), f["code"].as_str()), (424, Some("pruefsumme")), "{f}");
    let roh = serde_json::to_vec(&manifest(&neu, &bytes)).unwrap();
    p.veroeffentlichen_mit(&roh, &SigningKey::from_bytes(&[7; 32]));
    p.abgelehnt("signatur").await;

    // Auf jeden anderen Rechner folgt Publisher auch GitHub nicht.
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    p.server.anfragen();
    for fremd in [format!("https://{ANDERER}:{}/updates/werkstatt.json.sig", p.server.https_port), format!("http://{}/updates/werkstatt.json.sig", updates::GITHUB_DOWNLOADS[0])] {
        leiten(updates::SIGNATUR, fremd);
        p.abgelehnt("weiterleitung").await;
        assert_eq!(p.server.anfragen().len(), 2, "beim fremden Rechner kommt nichts an");
    }
    // Und eine eigene Quelle darf nicht zu GitHubs Download-Servern leiten.
    p.quelle_setzen().await;
    p.server.sonder("/updates/werkstatt.json.sig", Some(Sonder::Weiterleitung(format!("{download}/neu/werkstatt.json.sig"))));
    p.abgelehnt("weiterleitung").await;
}

/// „Von selbst nach Updates suchen“ lässt sich abschalten; „Jetzt prüfen“ geht weiter. Der Schalter
/// überdauert eine andere Quelle.
#[tokio::test]
async fn von_selbst_abschalten() {
    let p = probe().await;
    let s = p.ok("updates_von_selbst_setzen", json!({ "an": false })).await;
    assert_eq!(s["vonSelbst"], false);
    let e: Value = serde_json::from_slice(&std::fs::read(p.wurzel().join(werkstatt::DATEI)).unwrap()).unwrap();
    assert_eq!(e["updates"]["nurVonHand"], true);
    assert_eq!(p.quelle_setzen().await["vonSelbst"], false);
    assert_eq!(p.pruefen().await["letzte"]["grund"], "nicht_gefunden", "von Hand geht es");
    assert_eq!(p.ok("updates_einstellungen_setzen", json!({ "adresse": "" })).await["vonSelbst"], false);
    assert_eq!(p.ok("updates_von_selbst_setzen", json!({ "an": true })).await["vonSelbst"], true);
    let (status, _) = p.befehl("updates_von_selbst_setzen", json!({ "an": "ja" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn dateiname_mit_pfad() {
    let p = probe().await;
    p.quelle_setzen().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    for falsch in ["../Publisher.exe", "..\\Publisher.exe", "unter/Publisher.exe", "/tmp/Publisher.exe", "C:Publisher.exe"] {
        let mut m = manifest(&neu, &bytes);
        m["dateien"][eigenes_system()]["datei"] = json!(falsch);
        p.veroeffentlichen(&m, &bytes);
        let s = p.abgelehnt("manifest").await;
        assert!(s["letzte"]["text"].as_str().unwrap().contains("ohne Pfad"), "{s}");
    }
    assert!(p.geladen().is_empty());
}

#[tokio::test]
async fn laden_mit_falscher_pruefsumme_oder_zu_gross() {
    let p = probe().await;
    p.quelle_setzen().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    let datei = dateiname(eigenes_system(), &neu);
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    assert_eq!(p.pruefen().await["update"]["fassung"], neu);
    let laden_scheitert = |code: &'static str| {
        let p = &p;
        async move {
            let (status, f) = p.befehl("updates_laden", json!({})).await;
            assert_eq!((status.as_u16(), f["code"].as_str()), (424, Some(code)), "{f}");
            assert!(p.geladen().is_empty(), "nichts bleibt liegen: {:?}", p.geladen());
            assert!(p.ok("updates_stand", json!({})).await["paket"].is_null());
            f
        }
    };

    // Gleich groß, anderer Inhalt.
    let mut anders = bytes.clone();
    anders[0] ^= 1;
    p.ablegen(&datei, &anders);
    let f = laden_scheitert("pruefsumme").await;
    assert!(f["text"].as_str().unwrap().contains("nicht installieren"));
    // Zu kurz.
    p.ablegen(&datei, &bytes[..bytes.len() - 1]);
    laden_scheitert("pruefsumme").await;
    // Größer als angegeben (mit Länge in der Antwort).
    p.ablegen(&datei, &[&bytes[..], b"x"].concat());
    laden_scheitert("zu_gross").await;
    // Ohne Länge und ohne Ende: Abbruch nach der angegebenen Größe, die Datei ist fort.
    p.server.sonder(&format!("/updates/{datei}"), Some(Sonder::Endlos));
    laden_scheitert("zu_gross").await;
    assert!(p.server.gesendet() < 64 * 1024 * 1024);
    p.server.sonder(&format!("/updates/{datei}"), None);
    // Mit der richtigen Datei klappt es.
    p.ablegen(&datei, &bytes);
    p.ok("updates_laden", json!({})).await;
    assert_eq!(p.geladen(), [datei]);
}

#[tokio::test]
async fn anmeldung_und_passwort() {
    const PASSWORT: &str = "Geheim-Updates-7319";
    let p = probe().await;
    let neu = hoeher(1);
    let bytes = paket(&neu);
    p.veroeffentlichen(&manifest(&neu, &bytes), &bytes);
    let erwartet = format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("alex:{PASSWORT}")));
    p.server.verlangen(Some(erwartet.clone()));

    // Ungültige Angaben.
    for (falsch, feld) in [
        (json!({ "adresse": format!("http://{RECHNER}/updates") }), "adresse"),
        (json!({ "adresse": format!("https://alex:{PASSWORT}@{RECHNER}/updates") }), "adresse"),
        (json!({ "adresse": p.adresse(), "passwort": PASSWORT }), "benutzer"),
        (json!({ "adresse": p.adresse(), "benutzer": "alex", "passwort": format!("{PASSWORT}\n") }), "passwort"),
        (json!({ "adresse": p.adresse(), "benutzer": "alex", "passwort": PASSWORT, "passwortEntfernen": true }), "passwort"),
    ] {
        let (status, f) = p.befehl("updates_einstellungen_setzen", falsch).await;
        assert_eq!((status, f["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some(feld)), "{f}");
    }
    let (status, _) = p.befehl("updates_einstellungen_setzen", json!({ "adresse": p.adresse(), "passwort": PASSWORT, "geheim": PASSWORT })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Ohne Anmeldung lehnt die Quelle ab.
    p.quelle_setzen().await;
    let s = p.abgelehnt("anmeldung").await;
    assert!(s["letzte"]["text"].as_str().unwrap().contains("verlangt eine Anmeldung"));

    // Mit Benutzer und Passwort.
    let s = p.ok("updates_einstellungen_setzen", json!({ "adresse": p.adresse(), "benutzer": "alex", "passwort": PASSWORT })).await;
    assert_eq!((s["benutzer"].as_str(), s["passwort"].as_bool()), (Some("alex"), Some(true)));
    assert!(s["letzte"].is_null(), "eine neue Quelle beginnt ohne alte Prüfung");
    p.server.anmeldungen();
    assert_eq!(p.pruefen().await["update"]["fassung"], neu);
    assert_eq!(p.server.anmeldungen(), [erwartet.clone(), erwartet.clone()]);
    p.ok("updates_laden", json!({})).await;
    assert_eq!(p.server.anmeldungen(), std::slice::from_ref(&erwartet));

    // Das Passwort liegt im Schlüsselbund unter der Kennung der Werkstatt.
    let e: Value = serde_json::from_slice(&std::fs::read(p.wurzel().join(werkstatt::DATEI)).unwrap()).unwrap();
    assert_eq!(e["updates"], json!({ "adresse": p.adresse(), "benutzer": "alex", "passwort": true }));
    let id = uuid::Uuid::parse_str(e["id"].as_str().unwrap()).unwrap();
    assert_eq!(p.schluesselbund.lesen(id, updates::PASSWORT).await.unwrap().unwrap().as_slice(), PASSWORT.as_bytes());

    // Ein leeres Passwort lässt es, wie es ist.
    p.ok("updates_einstellungen_setzen", json!({ "adresse": p.adresse(), "benutzer": "alex", "passwort": "" })).await;
    assert_eq!(p.pruefen().await["letzte"]["ergebnis"], "update");
    // Ein falsches lehnt die Quelle ab.
    p.ok("updates_einstellungen_setzen", json!({ "adresse": p.adresse(), "benutzer": "alex", "passwort": "falsch" })).await;
    let s = p.abgelehnt("anmeldung").await;
    assert!(s["letzte"]["text"].as_str().unwrap().contains("lehnt die Anmeldung ab"));
    p.ok("updates_einstellungen_setzen", json!({ "adresse": p.adresse(), "benutzer": "alex", "passwort": PASSWORT })).await;
    assert_eq!(p.pruefen().await["letzte"]["ergebnis"], "update");
    let e2: Value = serde_json::from_slice(&std::fs::read(p.wurzel().join(werkstatt::DATEI)).unwrap()).unwrap();
    assert_eq!(e2["id"], e["id"], "die Kennung der Werkstatt bleibt");

    // Das Passwort steht in keiner Antwort und in keiner Datei der Werkstatt.
    let b64 = base64::engine::general_purpose::STANDARD.encode(format!("alex:{PASSWORT}"));
    for a in p.antworten.lock().unwrap().iter() {
        assert!(!a.contains(PASSWORT) && !a.contains(&b64), "Passwort in einer Antwort: {a}");
    }
    // Die Sperre hält die Werkstatt (unter Windows nicht lesbar); sie ist leer.
    let dateien: Vec<PathBuf> = alle_dateien(p.wurzel()).into_iter().filter(|d| !d.ends_with(werkstatt::SPERRE)).collect();
    assert!(dateien.iter().any(|d| d.ends_with(updates::ERGEBNIS)) && dateien.iter().any(|d| d.ends_with(werkstatt::DATEI)));
    for d in dateien {
        let inhalt = std::fs::read(&d).unwrap();
        for nadel in [PASSWORT.as_bytes(), b64.as_bytes()] {
            assert!(!inhalt.windows(nadel.len()).any(|w| w == nadel), "Passwort in {}", d.display());
        }
    }

    // Entfernen: aus dem Schlüsselbund und aus der Einstellung.
    let s = p.ok("updates_einstellungen_setzen", json!({ "adresse": p.adresse(), "benutzer": "alex", "passwortEntfernen": true })).await;
    assert_eq!(s["passwort"], false);
    assert!(p.schluesselbund.lesen(id, updates::PASSWORT).await.unwrap().is_none());
    p.abgelehnt("anmeldung").await;
    // Ohne Adresse: wieder GitHub, ohne Anmeldung.
    let s = p.ok("updates_einstellungen_setzen", json!({ "adresse": "" })).await;
    assert!(s["adresse"].is_null() && s["benutzer"].is_null() && s["update"].is_null(), "{s}");
    let e: Value = serde_json::from_slice(&std::fs::read(p.wurzel().join(werkstatt::DATEI)).unwrap()).unwrap();
    assert!(e.get("updates").is_none(), "{e}");
}

/// Python 3 für die Werkzeuge der Veröffentlichung (`PUBLISHER_PYTHON`, sonst `python3` oder
/// `python`). In der CI (`CI` gesetzt) muss es da sein; sonst entfällt der Test mit einem Hinweis.
fn python() -> Option<PathBuf> {
    let kandidaten = [std::env::var_os("PUBLISHER_PYTHON").map(PathBuf::from), Some("python3".into()), Some("python".into())];
    for k in kandidaten.into_iter().flatten() {
        let ok = std::process::Command::new(&k).args(["-c", "import sys; sys.exit(0 if sys.version_info >= (3, 9) else 1)"]).output();
        if ok.is_ok_and(|a| a.status.success()) {
            return Some(k);
        }
    }
    assert!(std::env::var_os("CI").is_none(), "Python 3 fehlt; in der CI ist es Pflicht.");
    eprintln!("Python 3 fehlt; der Test von werkzeuge/manifest-bauen.py entfällt.");
    None
}

/// Das Manifest, das die Veröffentlichung baut (`werkzeuge/manifest-bauen.py`,
/// `.github/workflows/veroeffentlichen.yml`), liest die Werkstatt: fünf Pakete mit Größe und
/// Prüfsumme, lange Neuerungen auf ganze Zeilen unter 4000 Zeichen gekürzt. Fehlt mit `--alle` ein
/// System, baut das Werkzeug nichts.
#[test]
fn manifest_aus_dem_werkzeug_der_veroeffentlichung() {
    let Some(python) = python() else { return };
    let t = tempfile::tempdir().unwrap();
    let ordner = t.path().join("pakete");
    std::fs::create_dir(&ordner).unwrap();
    let fassung = hoeher(1);
    let mut erwartet = Vec::new();
    for (i, system) in updates::SYSTEME.iter().enumerate() {
        let name = dateiname(system, &fassung);
        let inhalt = paket(&"x".repeat(i + 1));
        std::fs::write(ordner.join(&name), &inhalt).unwrap();
        erwartet.push((*system, name, inhalt.len() as u64, sha256(&inhalt)));
    }
    let neuerungen = t.path().join("neuerungen.txt");
    let lang: String = (0..400).map(|i| format!("- Neuerung {i}: etwas „mit Umlauten“ und Häkchen.\n")).collect();
    std::fs::write(&neuerungen, lang).unwrap();
    let aus = t.path().join(updates::MANIFEST);
    let bauen = || {
        std::process::Command::new(&python)
            .arg("-I")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("werkzeuge").join("manifest-bauen.py"))
            .args(["--fassung", &fassung, "--datum", "2027-01-15", "--alle"])
            .arg("--neuerungen")
            .arg(&neuerungen)
            .arg("--ordner")
            .arg(&ordner)
            .arg("--aus")
            .arg(&aus)
            .output()
            .unwrap()
    };
    let a = bauen();
    assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stderr));
    let m = updates::Manifest::lesen(&std::fs::read(&aus).unwrap()).expect("Die Werkstatt liest das Manifest der Veröffentlichung");
    assert_eq!((m.fassung.as_str(), m.datum.as_str()), (fassung.as_str(), "2027-01-15"));
    let de = &m.neuerungen["de"];
    assert!(de.chars().count() <= 4000 && de.starts_with("- Neuerung 0: etwas „mit Umlauten“") && de.ends_with("stehen bei den Paketen der Fassung."), "{de}");
    assert_eq!(m.dateien.len(), updates::SYSTEME.len());
    for (system, name, groesse, sha) in erwartet {
        let e = &m.dateien[system];
        assert_eq!((e.datei.as_str(), e.groesse, e.sha256.as_str()), (name.as_str(), groesse, sha.as_str()), "{system}");
    }
    std::fs::remove_file(ordner.join(dateiname("macos-x86_64", &fassung))).unwrap();
    std::fs::remove_file(&aus).unwrap();
    let a = bauen();
    assert!(!a.status.success() && !aus.exists(), "ohne Paket für macos-x86_64 entsteht kein Manifest");
}
