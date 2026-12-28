//! Notfallsicherung auf dem Webspace und Wiederherstellen vom Webspace (docs/UMBAU.md › 12.4,
//! Schritt 4; docs/SICHERUNG.md; docs/SICHERHEIT.md › 6.1, 11 und 14) gegen den SFTP-Server und
//! den Webserver im Test.
//!
//! Die Website hat Inhalte, ein Bild in der Bibliothek, einen verschlüsselten Beitrag, einen
//! Webspace und einen Brief. Ohne PHP mit `sodium` prüfen die Tests nichts (mit
//! `PUBLISHER_PHP_PFLICHT=1` muss PHP da sein): Erst die bestandene Probe bringt das Formular und
//! damit Briefe.

use crate::gemeinsam::http::{php_da, Art, Einstellung, Webserver};
use crate::gemeinsam::sftp::Zugang as ServerZugang;
use crate::gemeinsam::webspace::{aufbau, Aufbau, BENUTZER, PASSWORT, WEB};
use crate::gemeinsam::{self, Browser, Testserver};
use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use publisher::betrieb::sicherung;
use publisher::schaufenster::pruefung::{self, Abruf};
use publisher::schaufenster::verbindung::HostSchluessel;
use publisher::schaufenster::{briefkasten, notfall, probe, verbindung};
use publisher::schluesselbund::Schluesselbund;
use publisher::werkstatt::{self, Werkstatt};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Read;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;
use tower::ServiceExt;
use uuid::Uuid;

const ADRESSE: &str = "beispiel.example.org";
const PUBLISHER: &str = "/home/web123/publisher";
const SICHERUNG: &str = "/home/web123/publisher/sicherung";
const BEITRAG_PASSWORT: &str = "Lesesaal-Passwort-2026";
const GEHEIM: &str = "GEHEIMER-INHALT-NOTFALL-5C2";

// ------------------------------------------------------------ Aufbau

fn png(breite: u32, hoehe: u32, farbe: u8) -> Vec<u8> {
    let bild = image::RgbImage::from_fn(breite, hoehe, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, farbe]));
    let mut aus = std::io::Cursor::new(Vec::new());
    bild.write_to(&mut aus, image::ImageFormat::Png).expect("PNG");
    aus.into_inner()
}

async fn bild_hochladen(s: &Testserver, b: &Browser, name: &str, bild: &[u8]) -> String {
    let grenze = "----publisher-notfall";
    let mut k: Vec<u8> = format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: image/png\r\n\r\n").into_bytes();
    k.extend_from_slice(bild);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    let mut r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() {
        r = r.header(header::COOKIE, c);
    }
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

/// Legt einen Text an und merkt ihn vor; liefert die Kennung.
async fn text_vormerken(a: &mut Aufbau, titel: &str, bloecke: Value) -> String {
    let t = a.ok("text_anlegen", json!({ "titel": titel, "beschreibung": "", "kategorien": [], "bloecke": bloecke, "angaben": [] })).await;
    let id = t["id"].as_str().unwrap().to_string();
    a.ok("text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true })).await;
    id
}

struct Quelle {
    a: Aufbau,
    w: Webserver,
    /// Der Wiederherstellungsschlüssel (`AGE-SECRET-KEY-1…`).
    geheim: String,
    id: Uuid,
}

/// Eine Website mit Inhalten (Seite mit Kontaktformular, Beitrag mit Bild, verschlüsselter
/// Beitrag), veröffentlicht, mit eingerichtetem Webspace (`publisher/` daneben), geprüfter Adresse
/// und eingerichteter Sicherung (Empfänger). Noch nicht hochgeladen.
async fn quelle() -> Quelle {
    let mut a = aufbau().await;
    a.seite_anlegen(json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": { "titel": "Schreib uns" } }] })).await;
    let bild = bild_hochladen(&a.s, &a.b, "Marktplatz.png", &png(640, 400, 90)).await;
    text_vormerken(&mut a, "Stadtbäume im Sommer", json!([{ "art": "absatz", "text": "Schatten und Wasser." }, { "art": "abbildung", "text": "Markt", "daten": { "medien": bild } }])).await;
    let geschuetzt = text_vormerken(&mut a, "Lesesaal für Mitglieder", json!([{ "art": "absatz", "text": GEHEIM }])).await;
    a.ok("text_website_schutz_setzen", json!({ "id": geschuetzt, "passwort": BEITRAG_PASSWORT })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.eingerichtet().await;
    let w = Webserver::starten(Einstellung { ordner: a.platte(WEB), art: Art::Apache }, &[ADRESSE]).await;
    pruefung::testnetz_setzen(&a.s.z, w.netz());
    let p = a.ok("webspace_adresse_pruefen", json!({})).await;
    assert_eq!(p["https"], true, "{p}");
    let (geheim, empf) = sicherung::schluessel_erzeugen();
    publisher::db::einstellung_setzen(&a.s.z.db, publisher::betrieb::EINSTELLUNG_SICHERUNG, &json!({ "empfaenger": empf })).await.unwrap();
    sicherung::signatur_ablegen(&a.s.z.konfig.schluesselbund, &geheim).await.unwrap();
    let id = werkstatt::website_id(&a.s.z.db).await.unwrap().unwrap();
    Quelle { a, w, geheim: geheim.to_string(), id }
}

/// Ein Besucher schreibt wie `briefkasten.js` (wie in `tests/abholen.rs`).
async fn schreiben(z: &publisher::web::Status, nachricht: &str) -> u16 {
    let netz = pruefung::Netz::neu(z, ADRESSE).unwrap();
    let jetzt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let aufgabe = format!("{jetzt}:{}", Uuid::new_v4().simple());
    let loesung = probe::loesen(&aufgabe, briefkasten::SCHWIERIGKEIT).to_string();
    let alle = [
        ("aufgabe", aufgabe.as_str()),
        ("loesung", loesung.as_str()),
        ("seite", "/schreiben/"),
        ("sprache", "de"),
        ("baustein", "kf1"),
        ("website", ""),
        ("name", "Kim Beispiel"),
        ("email", "kim@example.org"),
        ("betreff", "Frage"),
        ("nachricht", nachricht),
    ];
    match netz.senden(true, "/briefkasten.php", &format!("https://{ADRESSE}"), probe::formular(&alle)).await {
        Abruf::Antwort { status, .. } => status,
        anders => panic!("keine Antwort: {anders:?}"),
    }
}

/// Die Dateien in `publisher/sicherung/` auf der Platte des Servers, sortiert.
fn auf_dem_server(a: &Aufbau, ordner: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(a.platte(ordner)).map(|d| d.map(|e| e.unwrap().file_name().into_string().unwrap()).collect()).unwrap_or_default();
    v.sort();
    v
}

/// Entschlüsselt eine Sicherung nur mit den Bibliotheken `age`, `flate2` und `tar` (ohne
/// Publisher) und liefert jeden Eintrag des Archivs mit seinem Inhalt.
fn nur_mit_age(datei: &std::path::Path, geheim: &str) -> BTreeMap<String, Vec<u8>> {
    let identitaet = age::x25519::Identity::from_str(geheim).unwrap();
    let d = age::Decryptor::new(std::fs::File::open(datei).unwrap()).unwrap();
    let klar = d.decrypt(std::iter::once(&identitaet as &dyn age::Identity)).unwrap();
    let mut archiv = tar::Archive::new(flate2::read::GzDecoder::new(klar));
    let mut aus = BTreeMap::new();
    for e in archiv.entries().unwrap() {
        let mut e = e.unwrap();
        let pfad = e.path().unwrap().to_string_lossy().replace('\\', "/");
        let mut inhalt = Vec::new();
        e.read_to_end(&mut inhalt).unwrap();
        aus.insert(pfad, inhalt);
    }
    aus
}

/// Texte, Seiten, Medien, Briefe und Veröffentlichungen.
async fn zaehlen(db: &publisher::db::Pool) -> (i64, i64, i64, i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM texte WHERE ort <> 'seite'), (SELECT count(*) FROM texte WHERE ort = 'seite'), (SELECT count(*) FROM medien),          (SELECT count(*) FROM briefe), (SELECT count(*) FROM veroeffentlichungen)",
    )
    .fetch_one(db)
    .await
    .unwrap()
}

fn sha256(b: &[u8]) -> String {
    use sha2::Digest;
    hex::encode(sha2::Sha256::digest(b))
}

// ------------------------------------------------------------ Werkstatt

async fn anfrage(w: &Arc<Werkstatt>, pfad: &str, name: &str, argumente: Value) -> (StatusCode, Value) {
    let anfrage = Request::post(pfad)
        .header("content-type", "application/json")
        .header("x-publisher-api", "1")
        .body(Body::from(json!({ "name": name, "argumente": argumente }).to_string()))
        .unwrap();
    let a = werkstatt::app(w.clone()).oneshot(anfrage).await.unwrap();
    let status = a.status();
    let roh = a.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&roh).unwrap_or(Value::Null))
}

/// Ein Befehl der Werkstatt.
async fn befehl(w: &Arc<Werkstatt>, name: &str, argumente: Value) -> (StatusCode, Value) {
    assert!(werkstatt::BEFEHLE.iter().any(|v| v.name == name), "{name} steht in BEFEHLE");
    anfrage(w, "/api/werkstatt", name, argumente).await
}

async fn ok(w: &Arc<Werkstatt>, name: &str, argumente: Value) -> Value {
    let (s, v) = befehl(w, name, argumente).await;
    assert_eq!(s, StatusCode::OK, "{name}: {v}");
    v
}

/// Ein Befehl an die geöffnete Website der Werkstatt.
async fn website_ok(w: &Arc<Werkstatt>, name: &str, argumente: Value) -> Value {
    let (s, v) = anfrage(w, "/api/befehl", name, argumente).await;
    assert_eq!(s, StatusCode::OK, "{name}: {v}");
    v
}

fn arbeitsordner(w: &Werkstatt) -> Vec<String> {
    std::fs::read_dir(w.wurzel().join(werkstatt::WEBSITES)).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with('.')).collect()
}

// ------------------------------------------------------------ Tests

/// Nach dem Hochladen liegt eine Notfallsicherung in `publisher/sicherung/`: Ordner 0700, Datei
/// 0600, erst unter vorläufigem Namen, dann umbenannt; nur mit `age` und `tar` lesbar, ohne
/// Ausgabe, mit Originalen und Schlüsseln. Innerhalb von 24 Stunden keine zweite von selbst; auf
/// Knopfdruck schon. Es bleiben drei, Fremdes bleibt liegen, die Arbeitsdatei ist fort; ohne
/// Originale fehlt `daten/dateien/`.
#[tokio::test]
async fn nach_dem_hochladen_hoechstens_drei_mit_0600() {
    if !php_da() {
        return;
    }
    let mut q = quelle().await;
    let a = &mut q.a;
    let vorher = a.ok("webspace_lesen", json!({})).await["notfall"].clone();
    assert_eq!((vorher["moeglich"].as_bool(), vorher["letzte"].is_null(), vorher["originale"].as_bool()), (Some(true), true, Some(true)), "{vorher}");

    a.server.protokoll();
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let log = a.server.protokoll();
    let namen = auf_dem_server(a, SICHERUNG);
    assert_eq!(namen.len(), 1, "{namen:?}");
    let n = namen[0].clone();
    assert!(notfall::ist_name(&n), "{n}");
    assert!(log.contains(&format!("mkdir {SICHERUNG}")) && log.contains(&format!("chmod {SICHERUNG} 700")), "Ordner 0700: {log:?}");
    let (stelle, umbenannt) = log.iter().enumerate().find(|(_, z)| z.starts_with("posix-rename ") && z.ends_with(&format!(" {SICHERUNG}/{n}"))).unwrap_or_else(|| panic!("{log:?}"));
    let vorlaeufig = umbenannt.split(' ').nth(1).unwrap();
    assert!(verbindung::ist_vorlaeufig(vorlaeufig.rsplit('/').next().unwrap()) && vorlaeufig.starts_with(SICHERUNG), "{umbenannt}");
    let chmod = log.iter().position(|z| z == &format!("chmod {vorlaeufig} 600")).unwrap_or_else(|| panic!("Datei 0600: {log:?}"));
    assert!(chmod < stelle, "die Rechte gelten, bevor die Datei ihren Namen bekommt");

    // Tabelle, Seite und Protokoll.
    let datei = a.platte(&format!("{SICHERUNG}/{n}"));
    let roh = std::fs::read(&datei).unwrap();
    let nf = a.ok("webspace_lesen", json!({})).await["notfall"].clone();
    let l = &nf["letzte"];
    assert_eq!((l["datei"].as_str(), l["anlass"].as_str(), l["stand"].as_str()), (Some(n.as_str()), Some("automatisch"), Some("fertig")), "{nf}");
    assert_eq!((l["groesse"].as_u64(), l["sha256"].as_str()), (Some(roh.len() as u64), Some(sha256(&roh).as_str())), "{nf}");
    assert_eq!(gemeinsam::protokoll(&a.s, "notfallsicherung").await, vec![(Some(n.clone()), "erfolgreich".to_string(), None)]);
    assert!(!a.s.z.konfig.daten.join(".notfall").exists(), "die Arbeitsdatei ist fort");
    assert!(std::fs::read_dir(&a.s.z.konfig.daten).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().starts_with(".sicherung-")), "kein Schnappschuss bleibt");

    // Nur mit age und tar: Format 4, Art notfall, signiert, Datenbank, Schlüssel, Originale, keine
    // Ausgabe. Die Zeit im Namen ist die aus dem signierten Manifest.
    let inhalt = nur_mit_age(&datei, &q.geheim);
    let m: Value = serde_json::from_slice(&inhalt["manifest.json"]).unwrap();
    assert_eq!((m["format"].as_u64(), m["art"].as_str(), m["website"].as_str()), (Some(4), Some("notfall"), Some(q.id.to_string().as_str())), "{m}");
    assert_eq!(inhalt["manifest.json.sig"].len(), 64);
    assert!(notfall::name_passt(&n, m["erstellt"].as_str().unwrap(), m["id"].as_str().unwrap()), "{n}: {m}");
    assert!(inhalt.contains_key("datenbank.sqlite"));
    assert!(inhalt.keys().any(|k| k.starts_with("daten/dateien/")), "Originale der Bibliothek: {:?}", inhalt.keys().collect::<Vec<_>>());
    assert!(!inhalt.keys().any(|k| k.starts_with("daten/ausgabe")), "keine Ausgabe");
    let schluessel: Value = serde_json::from_slice(&inhalt["schluessel.json"]).unwrap();
    let namen_im_archiv: Vec<&str> = schluessel["eintraege"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    for erwartet in ["standschluessel", "briefkasten-1", "ssh-schluessel"] {
        assert!(namen_im_archiv.contains(&erwartet), "{erwartet}: {namen_im_archiv:?}");
    }
    assert!(namen_im_archiv.iter().any(|n| n.starts_with("inhalt-")), "Schlüssel des verschlüsselten Beitrags: {namen_im_archiv:?}");
    assert!(!String::from_utf8_lossy(&roh).contains(GEHEIM), "verschlüsselt");

    // Noch einmal hochladen: keine zweite innerhalb von 24 Stunden.
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(auf_dem_server(a, SICHERUNG), std::slice::from_ref(&n));

    // Fremdes in sicherung/ bleibt; auf Knopfdruck dreimal, es bleiben die neuesten drei.
    std::fs::write(a.platte(&format!("{SICHERUNG}/notiz.txt")), "vom Hoster").unwrap();
    std::fs::write(a.platte(&format!("{SICHERUNG}/notfall-alt.age")), "fremd").unwrap();
    let mut neu = Vec::new();
    for _ in 0..3 {
        tokio::time::sleep(Duration::from_millis(1100)).await;
        let l = a.ok("notfall_hochladen", json!({ "warten": true })).await;
        assert_eq!((l["anlass"].as_str(), l["stand"].as_str()), (Some("befehl"), Some("fertig")), "{l}");
        neu.push(l["datei"].as_str().unwrap().to_string());
    }
    let mut erwartet = neu.clone();
    erwartet.extend(["notfall-alt.age".to_string(), "notiz.txt".to_string()]);
    erwartet.sort();
    assert_eq!(auf_dem_server(a, SICHERUNG), erwartet, "die drei neuesten und Fremdes");
    assert!(!auf_dem_server(a, SICHERUNG).contains(&n), "die älteste ist fort");
    assert!(gemeinsam::protokoll(&a.s, "notfall_hochladen").await.iter().all(|(_, e, _)| e == "erfolgreich"));

    // Ohne Originale.
    a.ok("notfall_einstellungen_setzen", json!({ "originale": false })).await;
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let l = a.ok("notfall_hochladen", json!({ "warten": true })).await;
    let ohne = nur_mit_age(&a.platte(&format!("{SICHERUNG}/{}", l["datei"].as_str().unwrap())), &q.geheim);
    assert!(!ohne.keys().any(|k| k.starts_with("daten/dateien")), "ohne Originale: {:?}", ohne.keys().collect::<Vec<_>>());
    assert!(ohne.contains_key("datenbank.sqlite"));
    assert_eq!(a.ok("webspace_lesen", json!({})).await["notfall"]["originale"], false);
    assert_eq!(auf_dem_server(a, SICHERUNG).iter().filter(|n| notfall::ist_name(n)).count(), 3);
}

/// Ohne Empfänger keine Notfallsicherung; liegt `publisher/` im Web-Ordner, erst wenn die
/// Selbstprüfung die Sperre bestätigt hat. Bis dahin sagt `webspace_lesen` warum, und die Läufe
/// stehen als übersprungen in der Tabelle (ein gleicher Grund nur einmal).
#[tokio::test]
async fn innen_nur_mit_bestaetigter_sperre() {
    let mut a = aufbau().await;
    a.server.schreibschutz("/home/web123");
    a.ok("website_veroeffentlichen", json!({})).await;
    a.angemeldet().await;
    let e = a.ok("webspace_ordner_setzen", json!({ "webOrdner": WEB, "quarantaene": true })).await;
    assert_eq!(e["publisherLage"], "innen");
    let innen = e["publisherOrdner"].as_str().unwrap().to_string();

    // Ohne Empfänger.
    let nf = a.ok("webspace_lesen", json!({})).await["notfall"].clone();
    assert_eq!((nf["moeglich"].as_bool(), nf["code"].as_str()), (Some(false), Some("nicht_eingerichtet")), "{nf}");
    let r = a.befehl("notfall_hochladen", json!({ "warten": true })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_eingerichtet")), "{}", r.text);
    let (geheim, empf) = sicherung::schluessel_erzeugen();
    publisher::db::einstellung_setzen(&a.s.z.db, publisher::betrieb::EINSTELLUNG_SICHERUNG, &json!({ "empfaenger": empf })).await.unwrap();
    sicherung::signatur_ablegen(&a.s.z.konfig.schluesselbund, &geheim).await.unwrap();

    // Adresse noch nicht geprüft: Nichts geht hinaus, und nichts bestätigt die Sperre.
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(r.status, StatusCode::CONFLICT, "{}", r.text);
    let nf = a.ok("webspace_lesen", json!({})).await["notfall"].clone();
    assert_eq!((nf["moeglich"].as_bool(), nf["code"].as_str()), (Some(false), Some("sperre_unbestaetigt")), "{nf}");
    assert!(nf["grund"].as_str().unwrap().contains("Adresse"), "{nf}");
    let r = a.befehl("notfall_hochladen", json!({ "warten": true })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("sperre_unbestaetigt")), "{}", r.text);
    assert!(!a.platte(&format!("{innen}/sicherung")).exists());

    // Ein Server, der .htaccess nicht beachtet: Die Selbstprüfung bestätigt die Sperre nicht.
    let w = Webserver::starten(Einstellung { ordner: a.platte(WEB), art: Art::Roh { php: false } }, &[ADRESSE]).await;
    pruefung::testnetz_setzen(&a.s.z, w.netz());
    a.ok("webspace_adresse_pruefen", json!({})).await;
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let ws = a.ok("webspace_lesen", json!({})).await;
    assert_eq!(ws["letztePruefung"]["publisherGesperrt"], false, "{}", ws["letztePruefung"]);
    let nf = &ws["notfall"];
    assert_eq!((nf["moeglich"].as_bool(), nf["code"].as_str()), (Some(false), Some("sperre_unbestaetigt")), "{nf}");
    assert!(nf["grund"].as_str().unwrap().contains(".htaccess"), "{nf}");
    let r = a.befehl("notfall_hochladen", json!({ "warten": true })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("sperre_unbestaetigt")), "{}", r.text);
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let db = a.s.z.db.clone();
    let zeilen = || async {
        let v: Vec<(String, String, String)> = sqlx::query_as("SELECT anlass, stand, zeit FROM notfallsicherungen ORDER BY nummer").fetch_all(&db).await.unwrap();
        v
    };
    let vorher = zeilen().await;
    let art: Vec<(&str, &str)> = vorher.iter().map(|(a, s, _)| (a.as_str(), s.as_str())).collect();
    assert_eq!(
        art,
        [("befehl", "uebersprungen"), ("befehl", "uebersprungen"), ("automatisch", "uebersprungen"), ("befehl", "uebersprungen"), ("automatisch", "uebersprungen")],
        "je Grund und Anlass eine Zeile (ohne geprüfte Adresse lädt nichts hoch, also läuft dann auch nichts automatisch)"
    );
    // Derselbe Grund wie der letzte Lauf: keine neue Zeile, nur eine neuere Zeit.
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let nachher = zeilen().await;
    assert_eq!(nachher.len(), vorher.len());
    assert!(nachher.last().unwrap().2 > vorher.last().unwrap().2, "{nachher:?}");
    assert!(!a.platte(&format!("{innen}/sicherung")).exists(), "keine Notfallsicherung im Web-Ordner");

    // Mit einem Server wie Apache bestätigt die nächste Selbstprüfung die Sperre.
    w.setzen(Einstellung { ordner: a.platte(WEB), art: Art::Apache });
    let p = a.ok("webspace_pruefen", json!({})).await;
    assert_eq!(p["publisherGesperrt"], true, "{p}");
    let l = a.ok("notfall_hochladen", json!({ "warten": true })).await;
    let n = l["datei"].as_str().unwrap();
    assert_eq!(auf_dem_server(&a, &format!("{innen}/sicherung")), [n.to_string()]);
    let inhalt = nur_mit_age(&a.platte(&format!("{innen}/sicherung/{n}")), &geheim);
    assert!(inhalt.contains_key("manifest.json"));
}

/// Eine leere Werkstatt mit einem anderen Schlüsselbund stellt vom Webspace wieder her: Vorgang
/// Schritt für Schritt mit neuem SSH-Schlüssel, Fehlerfälle (kein Vorgang, falscher Fingerabdruck,
/// fremder Ordner ohne Merkzeichen, falscher Schlüssel, zu große Datei, abgelaufener Vorgang),
/// dann gleicher Inhalt und gleiche Schlüssel; die Anmeldung des Vorgangs ersetzt die gesicherte;
/// Hochladen und Abholen gehen weiter, ein neuer Brief lässt sich lesen.
#[tokio::test]
async fn vom_webspace_wiederherstellen() {
    if !php_da() {
        return;
    }
    let mut q = quelle().await;
    let a = &mut q.a;
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(a.ok("briefkasten_lesen", json!({})).await["probe"]["ausgang"], "bestanden");
    assert_eq!(schreiben(&a.s.z, "Hallo,\nder erste Brief.").await, 200);
    assert_eq!(a.ok("briefkasten_abholen", json!({})).await["neu"], 1);
    // Die Sicherung nach dem Brief: jetzt auf Knopfdruck.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let gesichert = a.ok("notfall_hochladen", json!({ "warten": true })).await["datei"].as_str().unwrap().to_string();

    // Was gleich sein muss: Inhalte und Schlüssel.
    let inhalte = zaehlen(&a.s.z.db).await;
    assert!(inhalte.0 >= 2 && inhalte.1 >= 1 && inhalte.2 == 1 && inhalte.3 == 1, "{inhalte:?}");
    let bund = a.s.z.konfig.schluesselbund.clone();
    let mut schluessel = BTreeMap::new();
    let alle_namen: Vec<String> = {
        let mut v = vec!["standschluessel".to_string(), "briefkasten-1".to_string()];
        let inhalt: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM texte WHERE website_schutz = 'schluessel'").fetch_all(&a.s.z.db).await.unwrap();
        assert_eq!(inhalt.len(), 1);
        v.push(publisher::statik::verschluesselung::name(inhalt[0]));
        v
    };
    for n in &alle_namen {
        schluessel.insert(n.clone(), bund.lesen(q.id, n).await.unwrap().unwrap_or_else(|| panic!("{n}")).to_vec());
    }
    let originale = crate::gemeinsam::sftp::dateien(&a.s.z.konfig.daten.join("dateien"));
    assert!(!originale.is_empty());

    // Eine leere Werkstatt mit einem anderen Schlüsselbund.
    let d = tempfile::tempdir().unwrap();
    let anderer = Schluesselbund::im_arbeitsspeicher();
    let zwei = Werkstatt::aus_repository(&d.path().join("zwei"), anderer.clone()).await.unwrap();
    let port = a.server.port;
    let fingerabdruck = HostSchluessel::aus(&a.server.host_schluessel()).fingerabdruck;

    // Ohne Vorgang geht kein Schritt.
    let (s, v) = befehl(&zwei, "werkstatt_webspace_ordner_setzen", json!({ "webOrdner": WEB })).await;
    assert_eq!((s, v["code"].as_str()), (StatusCode::CONFLICT, Some("kein_vorgang")), "{v}");

    // Verbinden, Fingerabdruck bestätigen (erst der richtige), neuer SSH-Schlüssel, anmelden.
    let h = ok(&zwei, "werkstatt_webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER })).await;
    assert_eq!(h["hostSchluessel"]["fingerabdruck"].as_str(), Some(fingerabdruck.as_str()), "{h}");
    let (s, v) = befehl(&zwei, "werkstatt_webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!((s, v["code"].as_str()), (StatusCode::CONFLICT, Some("host_nicht_bestaetigt")), "{v}");
    let (s, v) = befehl(&zwei, "werkstatt_webspace_host_bestaetigen", json!({ "fingerabdruck": "SHA256:falsch" })).await;
    assert_eq!((s, v["code"].as_str()), (StatusCode::CONFLICT, Some("fingerabdruck_anders")), "{v}");
    ok(&zwei, "werkstatt_webspace_host_bestaetigen", json!({ "fingerabdruck": fingerabdruck })).await;
    let oeffentlich = ok(&zwei, "werkstatt_webspace_ssh_schluessel", json!({})).await["oeffentlich"].as_str().unwrap().to_string();
    let (s, v) = befehl(&zwei, "werkstatt_webspace_anmelden", json!({ "art": "schluessel" })).await;
    assert_eq!((s, v["code"].as_str()), (StatusCode::from_u16(424).unwrap(), Some("anmeldung_abgelehnt")), "noch nicht beim Hoster eingetragen: {v}");
    let k = russh::keys::PublicKey::from_openssh(&oeffentlich).unwrap();
    a.server.zugang(ServerZugang { benutzer: BENUTZER.into(), passwort: Some(PASSWORT.into()), schluessel: Some(k) });
    let an = ok(&zwei, "werkstatt_webspace_anmelden", json!({ "art": "schluessel" })).await;
    assert_eq!(an["start"], "/home/web123");
    let liste = ok(&zwei, "werkstatt_webspace_ordner", json!({})).await;
    let eintraege: Vec<&str> = liste["eintraege"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert!(eintraege.contains(&"html") && eintraege.contains(&"publisher"), "{liste}");

    // Ein fremder Ordner: publisher/ ohne Merkzeichen oder mit einem fremden.
    std::fs::create_dir_all(a.platte("/home/web123/fremd/html")).unwrap();
    std::fs::create_dir_all(a.platte("/home/web123/fremd/publisher/sicherung")).unwrap();
    std::fs::write(a.platte(&format!("/home/web123/fremd/publisher/sicherung/{gesichert}")), b"fremd").unwrap();
    for merkzeichen in [None, Some("keine-kennung\n"), Some(format!("{}", q.id).as_str())] {
        if let Some(m) = merkzeichen {
            std::fs::write(a.platte("/home/web123/fremd/publisher/.publisher-website"), m).unwrap();
        }
        let (s, v) = befehl(&zwei, "werkstatt_webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/fremd/html" })).await;
        assert_eq!((s, v["code"].as_str()), (StatusCode::CONFLICT, Some("kein_publisher")), "{merkzeichen:?}: {v}");
    }

    // Wer den Webspace beschreiben kann, legt eine echte Sicherung unter einem anderen Zeitpunkt ab.
    let umbenannt = format!("notfall-20260101-000000-{}", &gesichert[gesichert.len() - 12..]);
    std::fs::copy(a.platte(&format!("{PUBLISHER}/sicherung/{gesichert}")), a.platte(&format!("{PUBLISHER}/sicherung/{umbenannt}"))).unwrap();

    // Die Suche: public_html kommt vor html, und publisher/ daneben passt zu beiden. Gefunden ist
    // public_html; nach dem Wiederherstellen gilt der Web-Ordner der Sicherung (unten).
    std::fs::create_dir(a.platte("/home/web123/public_html")).unwrap();
    let o = ok(&zwei, "werkstatt_webspace_ordner_setzen", json!({})).await;
    assert_eq!(
        (o["webOrdner"].as_str(), o["publisherOrdner"].as_str(), o["publisherLage"].as_str(), o["vorhanden"].is_null()),
        (Some("/home/web123/public_html"), Some(PUBLISHER), Some("daneben"), true),
        "{o}"
    );
    let gelistet: Vec<&str> = o["sicherungen"].as_array().unwrap().iter().map(|s| s["datei"].as_str().unwrap()).collect();
    assert_eq!(gelistet.first().copied(), Some(gesichert.as_str()), "neueste zuerst: {o}");
    assert!(o["sicherungen"][0]["zeit"].as_str().unwrap().ends_with('Z') && o["sicherungen"][0]["groesse"].as_u64().unwrap() > 0, "{o}");

    // Richtet das Wiederherstellen die Werkstatt erst ein, braucht es die Zustimmung aus Schritt 1;
    // ohne sie lädt Publisher nichts herunter.
    let (s, v) = befehl(&zwei, "werkstatt_webspace_wiederherstellen", json!({ "datei": gesichert, "schluessel": q.geheim })).await;
    assert_eq!((s, v["code"].as_str()), (StatusCode::CONFLICT, Some("zustimmung_fehlt")), "{v}");
    assert!(arbeitsordner(&zwei).is_empty() && zwei.vom_webspace_offen().await, "nichts geladen, der Vorgang bleibt");
    ok(&zwei, "werkstatt_grundeinrichtung", json!({ "sprache": "de", "zustimmung": true })).await;

    // Falscher Schlüssel, eine Datei, die nicht in der Liste steht, zu große Datei: nichts entsteht.
    let (s, v) = befehl(&zwei, "werkstatt_webspace_wiederherstellen", json!({ "datei": gesichert, "schluessel": sicherung::schluessel_erzeugen().0.to_string() })).await;
    assert_eq!((s, v["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("schluessel")), "{v}");
    let (s, v) = befehl(&zwei, "werkstatt_webspace_wiederherstellen", json!({ "datei": "notfall-20260101-000000-00000000.age", "schluessel": q.geheim })).await;
    assert_eq!((s, v["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("datei")), "{v}");
    zwei.vom_webspace_grenze_setzen(1024);
    let (s, v) = befehl(&zwei, "werkstatt_webspace_wiederherstellen", json!({ "datei": gesichert, "schluessel": q.geheim })).await;
    assert_eq!((s.as_u16(), v["code"].as_str()), (424, Some("webspace_zu_gross")), "{v}");
    zwei.vom_webspace_grenze_setzen(notfall::GRENZE);
    // Die umbenannte: Zeitpunkt im Namen und im signierten Manifest weichen ab.
    assert!(gelistet.contains(&umbenannt.as_str()), "{o}");
    let (s, v) = befehl(&zwei, "werkstatt_webspace_wiederherstellen", json!({ "datei": umbenannt, "schluessel": q.geheim })).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v["text"].as_str().unwrap().contains("nicht die Notfallsicherung, die ihr Name nennt"), "{v}");
    assert!(zwei.kennungen().unwrap().is_empty() && arbeitsordner(&zwei).is_empty(), "nichts bleibt liegen: {:?}", arbeitsordner(&zwei));
    assert_eq!(ok(&zwei, "werkstatt_stand", json!({})).await["eingerichtet"], false);
    assert!(zwei.vom_webspace_offen().await, "der Vorgang bleibt für einen neuen Versuch");

    // Wiederherstellen.
    let r = ok(&zwei, "werkstatt_webspace_wiederherstellen", json!({ "datei": gesichert, "schluessel": q.geheim, "sprache": "de" })).await;
    assert!(!r.to_string().contains(&q.geheim) && !r.to_string().contains("AGE-SECRET-KEY"), "der Schlüssel steht in keiner Antwort");
    let kennung = r["wiederhergestellt"]["kennung"].as_str().unwrap().to_string();
    let erstellt = r["wiederhergestellt"]["erstellt"].as_str().unwrap();
    assert_eq!(erstellt[..19], notfall::zeit_im_namen(&gesichert).unwrap()[..19], "der Zeitpunkt aus dem signierten Manifest: {r}");
    assert_eq!((r["offen"].as_str(), r["eingerichtet"].as_bool()), (Some(kennung.as_str()), Some(true)), "{r}");
    assert!(!zwei.vom_webspace_offen().await, "der Vorgang ist zu Ende");
    assert!(arbeitsordner(&zwei).is_empty(), "{:?}", arbeitsordner(&zwei));
    let z2 = zwei.website().unwrap();
    assert_eq!(werkstatt::website_id(&z2.db).await.unwrap(), Some(q.id), "dieselbe feste Kennung");
    assert_eq!(zaehlen(&z2.db).await, inhalte, "gleicher Inhalt");
    assert_eq!(crate::gemeinsam::sftp::dateien(&z2.konfig.daten.join("dateien")), originale, "die Originale der Bibliothek");
    for (n, w) in &schluessel {
        assert_eq!(anderer.lesen(q.id, n).await.unwrap().map(|x| x.to_vec()).as_ref(), Some(w), "{n} wie gesichert");
    }
    // Die Anmeldung des Vorgangs ersetzt die gesicherte.
    let ssh = anderer.lesen(q.id, "ssh-schluessel").await.unwrap().unwrap();
    assert_eq!(verbindung::ssh_oeffentlich(&verbindung::ssh_schluessel(&ssh).unwrap()), oeffentlich, "der neue SSH-Schlüssel");
    assert!(anderer.lesen(q.id, "sftp-passwort").await.unwrap().is_none());
    // Die neue Werkstatt kennt den Schlüssel zum Signieren und kann gleich wieder sichern.
    assert!(sicherung::signatur_vorhanden(&anderer, &sicherung::empfaenger_des_schluessels(&q.geheim).unwrap()).await.unwrap());
    let ws = website_ok(&zwei, "webspace_lesen", json!({})).await;
    assert_eq!(
        (ws["eingerichtet"].as_bool(), ws["anmeldung"].as_str(), ws["webOrdner"].as_str(), ws["publisherOrdner"].as_str(), ws["publisherLage"].as_str(), ws["dateien"].as_i64()),
        (Some(true), Some("schluessel"), Some(WEB), Some(PUBLISHER), Some("daneben"), Some(0)),
        "{ws}"
    );
    assert_eq!(ws["hostSchluessel"]["fingerabdruck"].as_str(), Some(fingerabdruck.as_str()));
    assert!(ws["adresseGeprueft"].is_string(), "derselbe Ordner: Adresse und Briefkasten bleiben geprüft: {ws}");
    std::fs::remove_dir(a.platte("/home/web123/public_html")).unwrap();
    assert!(z2.konfig.daten.join("ausgabe").is_dir(), "die Ausgabe entsteht aus der letzten Veröffentlichung neu");
    assert!(!z2.konfig.daten.join("ausgabe").join("hochgeladen").exists(), "was oben liegt, ist unbekannt");

    // Hochladen und Abholen gehen weiter; ein neuer Brief lässt sich lesen.
    pruefung::testnetz_setzen(&z2, q.w.netz());
    let b = website_ok(&zwei, "webspace_hochladen", json!({ "warten": true })).await;
    assert!(b["fehler"].is_null(), "{b}");
    assert_eq!(schreiben(&a.s.z, "Hallo,\nder zweite Brief nach dem Umzug.").await, 200);
    website_ok(&zwei, "briefkasten_abholen", json!({})).await;
    let l = website_ok(&zwei, "briefe_lesen", json!({})).await;
    assert_eq!(l["anzahl"], 2, "{l}");
    let id = l["briefe"][0]["id"].as_str().unwrap();
    let brief = website_ok(&zwei, "brief_lesen", json!({ "id": id })).await;
    assert_eq!(brief["nachricht"], "Hallo,\nder zweite Brief nach dem Umzug.", "{brief}");

    // Noch einmal dieselbe Website, mit Passwort wie im Assistenten: Die Werkstatt trägt den
    // Schlüssel des Vorgangs ein, findet publisher/ selbst und hat die Website schon.
    a.server.heim_schluessel(true);
    ok(&zwei, "werkstatt_webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER })).await;
    ok(&zwei, "werkstatt_webspace_host_bestaetigen", json!({ "fingerabdruck": fingerabdruck })).await;
    let an = ok(&zwei, "werkstatt_webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!((an["anmeldung"].as_str(), an["schluesselEingetragen"].as_bool()), (Some("schluessel"), Some(true)), "{an}");
    let eingetragen = std::fs::read_to_string(a.platte("/home/web123/.ssh/authorized_keys")).unwrap();
    let neu = ok(&zwei, "werkstatt_webspace_ssh_schluessel", json!({})).await["oeffentlich"].as_str().unwrap().to_string();
    assert!(neu != oeffentlich && eingetragen.lines().any(|l| l == neu), "der Schlüssel dieses Vorgangs: {eingetragen}");
    let o = ok(&zwei, "werkstatt_webspace_ordner_setzen", json!({})).await;
    assert_eq!((o["webOrdner"].as_str(), o["vorhanden"].as_str()), (Some(WEB), Some(kennung.as_str())), "{o}");
    let datei = o["sicherungen"][0]["datei"].clone();
    let (s, v) = befehl(&zwei, "werkstatt_webspace_wiederherstellen", json!({ "datei": datei, "schluessel": q.geheim })).await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");

    // Ein abgelaufener Vorgang: Der Schritt scheitert, der Vorgang ist danach fort.
    zwei.vom_webspace_ablaufen_lassen().await;
    let (s, v) = befehl(&zwei, "werkstatt_webspace_ordner", json!({})).await;
    assert_eq!((s, v["code"].as_str()), (StatusCode::CONFLICT, Some("vorgang_abgelaufen")), "{v}");
    let (s, v) = befehl(&zwei, "werkstatt_webspace_ordner", json!({})).await;
    assert_eq!((s, v["code"].as_str()), (StatusCode::CONFLICT, Some("kein_vorgang")), "{v}");
    assert_eq!(ok(&zwei, "werkstatt_webspace_abbrechen", json!({})).await["abgebrochen"], false);
    zwei.schliessen().await;
}
