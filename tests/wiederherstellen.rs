//! Sicherungen der Werkstatt (docs/SICHERUNG.md; docs/UMBAU.md › 12.4, Schritt 3): der Ordner für
//! alle Websites, der Dialog über die Hülle, eine Website auf eine Sicherung zurücksetzen und aus
//! einer Sicherungsdatei eine Website wiederherstellen.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use publisher::betrieb::sicherung;
use publisher::huelle::{Druck, Huelle, Wahl, Wahlen};
use publisher::schluesselbund::Schluesselbund;
use publisher::werkstatt::{self, Werkstatt};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;
use zeroize::Zeroizing;

async fn befehl(w: &Arc<Werkstatt>, name: &str, argumente: Value) -> (StatusCode, Value) {
    assert!(werkstatt::BEFEHLE.iter().any(|v| v.name == name), "{name} steht in BEFEHLE");
    let anfrage = Request::post("/api/werkstatt")
        .header("content-type", "application/json")
        .header("x-publisher-api", "1")
        .body(Body::from(json!({ "name": name, "argumente": argumente }).to_string()))
        .unwrap();
    let a = werkstatt::app(w.clone()).oneshot(anfrage).await.unwrap();
    let status = a.status();
    let roh = a.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&roh).unwrap_or(Value::Null))
}

async fn ok(w: &Arc<Werkstatt>, name: &str, argumente: Value) -> Value {
    let (s, v) = befehl(w, name, argumente).await;
    assert_eq!(s, StatusCode::OK, "{name}: {v}");
    v
}

/// Eine Werkstatt, eingerichtet mit einer Website; liefert den Wiederherstellungsschlüssel.
async fn eingerichtet(wurzel: &Path, bund: &Schluesselbund) -> (Arc<Werkstatt>, String) {
    let w = Werkstatt::aus_repository(wurzel, bund.clone()).await.unwrap();
    let r = ok(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": true, "website": { "name": "Alex Beispiel" } })).await;
    (w, r["wiederherstellungsschluessel"].as_str().unwrap().to_string())
}

async fn probe(db: &publisher::db::Pool) -> Option<Value> { publisher::db::einstellung(db, "probe").await.unwrap() }

async fn website_id(w: &Werkstatt) -> Uuid { werkstatt::website_id(&w.website().unwrap().db).await.unwrap().unwrap() }

async fn orte(w: &Werkstatt) -> sicherung::Orte {
    let z = w.website().unwrap();
    sicherung::Orte::von(&z.konfig, werkstatt::website_id(&z.db).await.unwrap())
}

fn wert(b: Option<Zeroizing<Vec<u8>>>) -> Option<Vec<u8>> { b.map(|w| w.to_vec()) }

/// Ein Stand der Website: Einstellung, Datei, Schlüssel, eine hochgeladene Datei.
async fn stand_setzen(w: &Werkstatt, bund: &Schluesselbund, n: i64) {
    let z = w.website().unwrap();
    publisher::db::einstellung_setzen(&z.db, "probe", &json!(n)).await.unwrap();
    std::fs::create_dir_all(z.konfig.daten.join("dateien")).unwrap();
    std::fs::write(z.konfig.daten.join("dateien").join("probe.txt"), format!("stand {n}")).unwrap();
    bund.setzen(website_id(w).await, "standschluessel", Zeroizing::new(format!("stand-{n}").into_bytes())).await.unwrap();
}

/// Zurücksetzen: Inhalt, Dateien und Schlüssel wie in der Sicherung. Eigene Schlüssel, die sie
/// nicht enthält (ein neuerer Briefkastenschlüssel, ein Passwort für SFTP), sind danach fort; einer,
/// den die Werkstatt nicht als ihren erkennt, bleibt. Der Stand davor liegt als Sicherung
/// `vor_schritt`; die Werkstatt vergisst, was auf dem Webspace liegt. Ein falscher Schlüssel ändert
/// nichts, und der Schlüssel steht in keiner Antwort. Eine Datei, die nicht die der Liste ist (eine
/// andere echte Sicherung an ihrem Platz), wird abgelehnt.
#[tokio::test]
async fn zuruecksetzen() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let (w, geheim) = eingerichtet(d.path(), &bund).await;
    let id = website_id(&w).await;
    stand_setzen(&w, &bund, 1).await;
    let z = w.website().unwrap();
    let empf = sicherung::empfaenger_des_schluessels(&geheim).unwrap();
    let (s1, _) = sicherung::anlegen(&sicherung::Quelle::von(&z.konfig, &z.db).await.unwrap(), &empf, "manuell").await.unwrap();

    stand_setzen(&w, &bund, 2).await;
    let inhalt = "inhalt-0123456789abcdef0123456789abcdef";
    bund.setzen(id, inhalt, Zeroizing::new(b"bleibt".to_vec())).await.unwrap();
    let nummer: i64 = sqlx::query_scalar("INSERT INTO briefkasten_schluessel (oeffentlich) VALUES (zeroblob(32)) RETURNING nummer").fetch_one(&z.db).await.unwrap();
    let briefkasten = format!("briefkasten-{nummer}");
    bund.setzen(id, &briefkasten, Zeroizing::new(b"neuer".to_vec())).await.unwrap();
    bund.setzen(id, "sftp-passwort", Zeroizing::new(b"anderer-host".to_vec())).await.unwrap();
    sqlx::query("INSERT INTO webspace_dateien (ort, pfad, groesse, sha256) VALUES ('web', 'index.html', 1, $1)").bind("0".repeat(64)).execute(&z.db).await.unwrap();
    std::fs::create_dir_all(z.konfig.daten.join("ausgabe")).unwrap();
    std::fs::write(z.konfig.daten.join("ausgabe").join("hochgeladen"), "1-0123abcd").unwrap();

    // Ein falscher, ein unlesbarer und ein fehlender Schlüssel: nichts ändert sich.
    let anderer = sicherung::schluessel_erzeugen().0.to_string();
    for (schluessel, code) in [(json!(anderer), StatusCode::UNPROCESSABLE_ENTITY), (json!("kein Schlüssel"), StatusCode::UNPROCESSABLE_ENTITY), (json!(""), StatusCode::UNPROCESSABLE_ENTITY)] {
        let (s, v) = befehl(&w, "werkstatt_website_zuruecksetzen", json!({ "kennung": "alex-beispiel", "sicherung": s1.id, "schluessel": schluessel })).await;
        assert_eq!(s, code, "{v}");
        assert_eq!(v["details"]["feld"], "schluessel", "{v}");
    }
    assert_eq!(befehl(&w, "werkstatt_website_zuruecksetzen", json!({ "kennung": "alex-beispiel", "sicherung": "gibt-es-nicht", "schluessel": geheim })).await.0, StatusCode::NOT_FOUND);
    assert_eq!(probe(&z.db).await, Some(json!(2)));
    assert_eq!(sicherung::liste(&orte(&w).await).len(), 1, "keine Sicherung vorher, wenn der Schlüssel nicht passt");

    let r = ok(&w, "werkstatt_website_zuruecksetzen", json!({ "kennung": "alex-beispiel", "sicherung": s1.id, "schluessel": geheim })).await;
    assert!(!r.to_string().contains(&geheim) && !r.to_string().contains("AGE-SECRET-KEY"), "der Schlüssel steht in keiner Antwort");
    assert_eq!(r["zurueckgesetzt"]["sicherung"], json!(s1.id));
    assert_eq!(r["zurueckgesetzt"]["erstellt"], json!(s1.erstellt), "der Zeitpunkt aus dem signierten Manifest");
    assert_eq!(r["offen"], "alex-beispiel");
    assert!(z.db.is_closed(), "die Website war geschlossen");
    let z2 = w.website().unwrap();
    assert_eq!(probe(&z2.db).await, Some(json!(1)), "Inhalt wie in der Sicherung");
    assert_eq!(std::fs::read_to_string(z2.konfig.daten.join("dateien").join("probe.txt")).unwrap(), "stand 1");
    assert_eq!(website_id(&w).await, id, "die feste Kennung bleibt");
    assert_eq!(wert(bund.lesen(id, "standschluessel").await.unwrap()), Some(b"stand-1".to_vec()), "Schlüssel wie in der Sicherung");
    assert_eq!(wert(bund.lesen(id, inhalt).await.unwrap()), Some(b"bleibt".to_vec()), "einen Schlüssel, den die Werkstatt nicht als ihren erkennt, lässt sie");
    assert_eq!(wert(bund.lesen(id, &briefkasten).await.unwrap()), None, "der neuere Briefkastenschlüssel ist fort");
    assert_eq!(wert(bund.lesen(id, "sftp-passwort").await.unwrap()), None, "ein Passwort, das die Sicherung nicht nennt, gilt nicht weiter");
    let dateien: i64 = sqlx::query_scalar("SELECT count(*) FROM webspace_dateien").fetch_one(&z2.db).await.unwrap();
    assert_eq!(dateien, 0, "der nächste Lauf vergleicht neu");
    assert!(!z2.konfig.daten.join("ausgabe").join("hochgeladen").exists());
    let protokoll: Option<String> = sqlx::query_scalar("SELECT objekt FROM protokoll WHERE art = 'werkstatt' AND name = 'website_zurueckgesetzt'").fetch_one(&z2.db).await.unwrap();
    assert_eq!(protokoll.as_deref(), Some(s1.id.as_str()), "das Protokoll nennt die Sicherung");
    assert!(std::fs::read_dir(&z2.konfig.daten).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().starts_with(".zuruecksetzen-")), "kein Arbeitsordner bleibt");

    // Der Stand davor liegt als Sicherung „vor_schritt“ und enthält Stand 2.
    let liste = sicherung::liste(&orte(&w).await);
    let vorher = liste.iter().find(|e| e.art == "vor_schritt").expect("Sicherung vor dem Zurücksetzen");
    assert_eq!(r["zurueckgesetzt"]["vorher"], json!(vorher.id));
    let entpackt = d.path().join("vorher");
    let x = sicherung::entschluesseln_und_entpacken(&sicherung::datei(&orte(&w).await, &vorher.id).unwrap(), &geheim, &entpackt).unwrap();
    assert_eq!(x.manifest.art, "vor_schritt");
    assert!(x.schluessel.iter().any(|k| k.name == "standschluessel" && k.wert.as_slice() == b"stand-2"));
    assert!(x.schluessel.iter().any(|k| k.name == briefkasten) && x.schluessel.iter().any(|k| k.name == "sftp-passwort"), "der Rückweg enthält, was verschwand");
    let db = publisher::db::oeffnen(&entpackt.join(sicherung::DATENBANK_IM_ARCHIV)).await.unwrap();
    assert_eq!(probe(&db).await, Some(json!(2)));
    db.close().await;

    // Eine andere echte Sicherung unter dem Namen einer aus der Liste: abgelehnt, nichts ändert sich.
    let z2 = w.website().unwrap();
    let (s3, _) = sicherung::anlegen(&sicherung::Quelle::von(&z2.konfig, &z2.db).await.unwrap(), &empf, "manuell").await.unwrap();
    std::fs::copy(sicherung::datei(&orte(&w).await, &s1.id).unwrap(), sicherung::datei(&orte(&w).await, &s3.id).unwrap()).unwrap();
    publisher::db::einstellung_setzen(&z2.db, "probe", &json!(3)).await.unwrap();
    let (st, v) = befehl(&w, "werkstatt_website_zuruecksetzen", json!({ "kennung": "alex-beispiel", "sicherung": s3.id, "schluessel": geheim })).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v["text"].as_str().unwrap().contains("nicht die Sicherung, die die Liste zeigt"), "{v}");
    assert_eq!(probe(&w.website().unwrap().db).await, Some(json!(3)), "nichts verändert");
    w.schliessen().await;
}

/// Aus einer Datei: In eine leere Werkstatt mit einem anderen Schlüsselbund kommt dieselbe Website
/// (Inhalt, Dateien, Schlüssel, feste Kennung), in Betrieb und angezeigt; die Werkstatt ist danach
/// mit dem Schlüssel der Sicherung eingerichtet und zeigt keinen neuen. Dieselbe Website ein
/// zweites Mal wird abgelehnt.
#[tokio::test]
async fn aus_einer_datei() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let (w, geheim) = eingerichtet(&d.path().join("eins"), &bund).await;
    let id = website_id(&w).await;
    stand_setzen(&w, &bund, 7).await;
    let z = w.website().unwrap();
    let empf = sicherung::empfaenger_des_schluessels(&geheim).unwrap();
    let (s, _) = sicherung::anlegen(&sicherung::Quelle::von(&z.konfig, &z.db).await.unwrap(), &empf, "manuell").await.unwrap();
    let datei = d.path().join("kopie.age");
    std::fs::copy(sicherung::datei(&orte(&w).await, &s.id).unwrap(), &datei).unwrap();
    let fingerabdruck = ok(&w, "werkstatt_stand", json!({})).await["schluessel"].clone();
    w.schliessen().await;

    let anderer = Schluesselbund::im_arbeitsspeicher();
    assert!(anderer.lesen(id, "standschluessel").await.unwrap().is_none());
    // Von einer früher entfernten Website liegt noch ein Passwort unter derselben Kennung.
    anderer.setzen(id, "sftp-passwort", Zeroizing::new(b"anderer-host".to_vec())).await.unwrap();
    let zwei = Werkstatt::aus_repository(&d.path().join("zwei"), anderer.clone()).await.unwrap();
    assert_eq!(ok(&zwei, "werkstatt_stand", json!({})).await["eingerichtet"], false);
    // Richtet das Wiederherstellen die Werkstatt erst ein, braucht es die Zustimmung aus Schritt 1.
    let (st, v) = befehl(&zwei, "werkstatt_website_wiederherstellen", json!({ "pfad": datei, "schluessel": geheim })).await;
    assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("zustimmung_fehlt")), "{v}");
    assert!(zwei.kennungen().unwrap().is_empty(), "nichts entsteht ohne Zustimmung");
    ok(&zwei, "werkstatt_grundeinrichtung", json!({ "sprache": "de", "zustimmung": true })).await;
    assert_eq!(ok(&zwei, "werkstatt_stand", json!({})).await["eingerichtet"], false, "zugestimmt, aber noch ohne Schlüssel");
    for (pfad, feld) in [(json!("kopie.age"), "pfad"), (json!(d.path().join("fehlt.age")), "pfad"), (json!(d.path()), "pfad")] {
        let (st, v) = befehl(&zwei, "werkstatt_website_wiederherstellen", json!({ "pfad": pfad, "schluessel": geheim })).await;
        assert_eq!((st, v["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some(feld)), "{v}");
    }
    let (st, v) = befehl(&zwei, "werkstatt_website_wiederherstellen", json!({ "pfad": datei, "schluessel": sicherung::schluessel_erzeugen().0.to_string() })).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(ok(&zwei, "werkstatt_stand", json!({})).await["eingerichtet"], false, "ein falscher Schlüssel richtet nichts ein");
    assert!(zwei.kennungen().unwrap().is_empty() && std::fs::read_dir(zwei.wurzel().join(werkstatt::WEBSITES)).map(|r| r.count()).unwrap_or(0) == 0, "nichts bleibt liegen");

    let r = ok(&zwei, "werkstatt_website_wiederherstellen", json!({ "pfad": datei, "schluessel": geheim, "sprache": "en" })).await;
    assert!(!r.to_string().contains(&geheim), "der Schlüssel steht in keiner Antwort");
    assert_eq!(r["wiederhergestellt"]["kennung"], "alex-beispiel");
    assert_eq!(r["wiederhergestellt"]["erstellt"], json!(s.erstellt), "der Zeitpunkt aus dem signierten Manifest");
    assert_eq!((r["offen"].as_str(), r["eingerichtet"].as_bool(), r["sprache"].as_str()), (Some("alex-beispiel"), Some(true), Some("en")));
    assert_eq!(r["schluessel"], fingerabdruck, "derselbe Wiederherstellungsschlüssel gilt");
    assert!(r.get("wiederherstellungsschluessel").is_none(), "kein neuer Schlüssel");
    let json_datei = std::fs::read_to_string(zwei.wurzel().join(werkstatt::DATEI)).unwrap();
    assert!(!json_datei.contains("AGE-SECRET-KEY"), "nur der öffentliche Teil: {json_datei}");
    let z2 = zwei.website().unwrap();
    assert_eq!(probe(&z2.db).await, Some(json!(7)));
    assert_eq!(std::fs::read_to_string(z2.konfig.daten.join("dateien").join("probe.txt")).unwrap(), "stand 7");
    assert_eq!(website_id(&zwei).await, id, "dieselbe feste Kennung");
    assert_eq!(wert(anderer.lesen(id, "standschluessel").await.unwrap()), Some(b"stand-7".to_vec()), "die Schlüssel kommen in den Schlüsselbund dieser Werkstatt");
    assert_eq!(wert(anderer.lesen(id, "sftp-passwort").await.unwrap()), None, "was die Sicherung nicht nennt, gilt nicht weiter");
    assert!(sicherung::signatur_vorhanden(&anderer, &empf).await.unwrap(), "die neue Werkstatt kann gleich wieder sichern");
    assert_eq!(zwei.websites_im_betrieb().len(), 1, "die Website ist im Betrieb");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM protokoll WHERE name = 'website_wiederhergestellt'").fetch_one(&z2.db).await.unwrap();
    assert_eq!(n, 1);

    let (st, v) = befehl(&zwei, "werkstatt_website_wiederherstellen", json!({ "pfad": datei, "schluessel": geheim })).await;
    assert_eq!(st, StatusCode::CONFLICT, "{v}");
    assert!(v["text"].as_str().unwrap().contains("zurück"), "{v}");
    assert_eq!(zwei.kennungen().unwrap(), ["alex-beispiel"]);
    zwei.schliessen().await;
}

/// Eine Hülle für den Test: Sie „wählt“, was der Test vorgibt.
struct Testhuelle(Option<PathBuf>);

impl Huelle for Testhuelle {
    fn beenden(&self) {}
    fn ordner_waehlen(&self) -> Wahl {
        let p = self.0.clone();
        Box::pin(async move { p })
    }
    fn datei_waehlen(&self, endungen: &[&str]) -> Wahl {
        let p = self.0.clone().map(|p| p.join(format!("x.{}", endungen[0])));
        Box::pin(async move { p })
    }
    fn speichern_unter(&self, name: &str) -> Wahl {
        let p = self.0.clone().map(|p| p.join(name));
        Box::pin(async move { p })
    }
}

/// Eine Sicherung speichern (docs/SICHERHEIT.md 10): Die Hülle zeigt „Speichern unter“, der Kern
/// kopiert die Datei dorthin, ohne dass sie durch die Web-Engine geht. Ohne Hülle 409, eine
/// unbekannte oder krumme Kennung 404, Abbrechen `null`; ein Ziel, an das sich nicht schreiben
/// lässt, hinterlässt keinen Rest.
#[tokio::test]
async fn sicherung_ueber_den_dialog() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let (w, geheim) = eingerichtet(&d.path().join("werkstatt"), &bund).await;
    let z = w.website().unwrap();
    let empf = sicherung::empfaenger_des_schluessels(&geheim).unwrap();
    let (s, _) = sicherung::anlegen(&sicherung::Quelle::von(&z.konfig, &z.db).await.unwrap(), &empf, "manuell").await.unwrap();
    let quelle = std::fs::read(sicherung::datei(&orte(&w).await, &s.id).unwrap()).unwrap();

    let (st, v) = befehl(&w, "werkstatt_sicherung_speichern", json!({ "id": s.id })).await;
    assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_verfuegbar")), "ohne Hülle bleibt der Link: {v}");

    let ziel = d.path().join("ziel");
    std::fs::create_dir(&ziel).unwrap();
    w.huelle_setzen(Arc::new(Testhuelle(Some(ziel.clone()))));
    for falsch in ["gibt-es-nicht", "../werkstatt/werkstatt", "", "A"] {
        let (st, v) = befehl(&w, "werkstatt_sicherung_speichern", json!({ "id": falsch })).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{falsch}: {v}");
    }
    let name = sicherung::dateiname(&s);
    std::fs::write(ziel.join(&name), b"alt").unwrap();
    let r = ok(&w, "werkstatt_sicherung_speichern", json!({ "id": format!("{}.age", s.id) })).await;
    assert_eq!(r["gespeichert"], json!(ziel.join(&name).display().to_string()));
    assert_eq!(std::fs::read(ziel.join(&name)).unwrap(), quelle, "dieselbe Datei, eine vorhandene ersetzt");
    let namen: Vec<String> = std::fs::read_dir(&ziel).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(namen, std::slice::from_ref(&name), "kein vorläufiger Rest");

    w.huelle_setzen(Arc::new(Testhuelle(Some(d.path().join("fehlt")))));
    let (st, v) = befehl(&w, "werkstatt_sicherung_speichern", json!({ "id": s.id })).await;
    assert_eq!(st, StatusCode::INTERNAL_SERVER_ERROR, "{v}");
    assert!(!d.path().join("fehlt").exists());
    w.huelle_setzen(Arc::new(Testhuelle(None)));
    assert_eq!(ok(&w, "werkstatt_sicherung_speichern", json!({ "id": s.id })).await, json!({ "gespeichert": null }), "abgebrochen");
    w.schliessen().await;
}

/// Eine Hülle, die Dateien für die Bibliothek „wählt“ und „Speichern unter“ nach `ziel` lenkt.
#[derive(Default)]
struct Dateihuelle {
    waehlen: Option<Vec<PathBuf>>,
    ziel: Option<PathBuf>,
    oeffnen: Option<PathBuf>,
}

impl Huelle for Dateihuelle {
    fn beenden(&self) {}
    fn ordner_waehlen(&self) -> Wahl { Box::pin(async { None }) }
    fn datei_waehlen(&self, _: &[&str]) -> Wahl {
        let p = self.oeffnen.clone();
        Box::pin(async move { p })
    }
    fn speichern_unter(&self, name: &str) -> Wahl {
        let p = self.ziel.clone().map(|p| p.join(name));
        Box::pin(async move { p })
    }
    fn dateien_waehlen(&self) -> Wahlen {
        let l = self.waehlen.clone();
        Box::pin(async move { l })
    }
}

/// Große Dateien für die Bibliothek (Filme bis 2 GB) kommen über den Dialog des Systems: Der Kern
/// liest sie selbst von der Platte, über der Grenze des Fensters (100 MB). Über 2 GB lehnt er eine
/// Datei ab, ohne sie zu lesen; die übrigen kommen trotzdem hinein, und `fehler` nennt die eine
/// (ab 1.0.0). Hinaus geht ein Original über „Speichern unter“. Ohne Hülle 409.
#[tokio::test]
async fn bibliothek_ueber_den_dialog() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let (w, _) = eingerichtet(&d.path().join("werkstatt"), &bund).await;
    let (st, v) = befehl(&w, "werkstatt_bibliothek_hinzufuegen", json!({})).await;
    assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_verfuegbar")), "{v}");

    let film = d.path().join("Urlaub.mp4");
    let gross = publisher::medien::MAX_UEBER_FENSTER + 1024 * 1024;
    {
        let mut kopf = b"\0\0\0\x18ftypmp42\0\0\0\0mp42isom".to_vec();
        kopf.resize(64, 0);
        std::fs::write(&film, &kopf).unwrap();
        std::fs::OpenOptions::new().write(true).open(&film).unwrap().set_len(gross).unwrap();
    }
    let zu_gross = d.path().join("zu-gross.bin");
    std::fs::File::create(&zu_gross).unwrap().set_len(publisher::medien::MAX_DATEI + 1).unwrap();

    w.huelle_setzen(Arc::new(Dateihuelle { waehlen: Some(vec![zu_gross.clone()]), ..Default::default() }));
    let v = ok(&w, "werkstatt_bibliothek_hinzufuegen", json!({})).await;
    assert_eq!(v["hochgeladen"], json!([]), "{v}");
    assert_eq!(v["fehler"][0]["name"], json!("zu-gross.bin"), "{v}");
    assert!(v["fehler"][0]["text"].as_str().unwrap().contains("2 GB"), "{v}");

    // Eine lesbare und eine fehlende Datei: Die lesbare kommt hinein, die fehlende steht in `fehler`.
    let notiz = d.path().join("Notiz.txt");
    std::fs::write(&notiz, "Stadtklima im Quartier").unwrap();
    let weg = d.path().join("gibt-es-nicht.txt");
    w.huelle_setzen(Arc::new(Dateihuelle { waehlen: Some(vec![zu_gross.clone(), notiz.clone(), weg.clone()]), ..Default::default() }));
    let v = ok(&w, "werkstatt_bibliothek_hinzufuegen", json!({})).await;
    assert_eq!(v["hochgeladen"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v["hochgeladen"][0]["name"], json!("Notiz.txt"), "{v}");
    let namen: Vec<&str> = v["fehler"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap()).collect();
    assert_eq!(namen, vec!["zu-gross.bin", "gibt-es-nicht.txt"], "{v}");

    w.huelle_setzen(Arc::new(Dateihuelle::default()));
    assert_eq!(ok(&w, "werkstatt_bibliothek_hinzufuegen", json!({})).await, json!({ "hochgeladen": null, "fehler": [] }), "abgebrochen");

    let ziel = d.path().join("ziel");
    std::fs::create_dir(&ziel).unwrap();
    w.huelle_setzen(Arc::new(Dateihuelle { waehlen: Some(vec![film.clone()]), ziel: Some(ziel.clone()), ..Default::default() }));
    let r = ok(&w, "werkstatt_bibliothek_hinzufuegen", json!({ "ordner": "Filme" })).await;
    let neu = &r["hochgeladen"][0];
    assert_eq!((neu["name"].as_str(), neu["groesse"].as_u64(), neu["vorhanden"].as_bool()), (Some("Urlaub.mp4"), Some(gross), Some(false)), "{r}");
    assert_eq!(neu["art"], json!("video"), "{r}");
    let nochmal = ok(&w, "werkstatt_bibliothek_hinzufuegen", json!({})).await;
    assert_eq!(nochmal["hochgeladen"][0]["vorhanden"], json!(true), "dieselben Bytes: kein zweiter Eintrag");

    let id = neu["id"].as_str().unwrap();
    let r = ok(&w, "werkstatt_bibliothek_speichern", json!({ "id": id })).await;
    assert_eq!(r["gespeichert"], json!(ziel.join("Urlaub.mp4").display().to_string()));
    assert_eq!(std::fs::metadata(ziel.join("Urlaub.mp4")).unwrap().len(), gross);
    let (st, v) = befehl(&w, "werkstatt_bibliothek_speichern", json!({ "id": Uuid::new_v4().to_string() })).await;
    assert_eq!(st, StatusCode::NOT_FOUND, "{v}");
    w.schliessen().await;
}

/// Ein Text als Word-Dokument über „Speichern unter“, und das Word-Dokument wieder geöffnet: ein
/// neuer Text mit denselben Blöcken, das Bild liegt ein zweites Mal in der Bibliothek nicht
/// (dieselben Bytes), wohl aber im Ordner des Dokuments. Ohne Hülle 409, abgebrochen `null`. Ein
/// anderes Format gibt es hier nicht mehr (422). Kommt beim Öffnen der Text nicht zustande, bleibt
/// von den Bildern des Dokuments nichts in der Bibliothek.
#[tokio::test]
async fn word_speichern_und_oeffnen() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let (w, _) = eingerichtet(&d.path().join("werkstatt"), &bund).await;
    let (st, v) = befehl(&w, "werkstatt_dokument_oeffnen", json!({})).await;
    assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_verfuegbar")), "{v}");

    let foto = d.path().join("Hof.jpg");
    image::RgbImage::from_fn(40, 20, |x, y| image::Rgb([(x * 6) as u8, (y * 12) as u8, 90])).save(&foto).unwrap();
    let ziel = d.path().join("ziel");
    std::fs::create_dir(&ziel).unwrap();
    w.huelle_setzen(Arc::new(Dateihuelle { waehlen: Some(vec![foto]), ziel: Some(ziel.clone()), ..Default::default() }));
    let bild = ok(&w, "werkstatt_bibliothek_hinzufuegen", json!({})).await["hochgeladen"][0]["id"].as_str().unwrap().to_string();
    let bloecke = json!([
        { "id": "a", "art": "ueberschrift", "text": "Anfang", "daten": { "ebene": 2 } },
        { "id": "b", "art": "absatz", "text": "Fett und ein Link.", "daten": { "formate": { "t": [
            { "art": "fett", "von": 0, "bis": 4 },
            { "art": "link", "von": 13, "bis": 17, "wert": "https://beispiel.example.org/" },
            { "art": "fussnote", "von": 18, "bis": 18, "wert": "Von Alex Beispiel." } ] } } },
        { "id": "c", "art": "liste", "text": "Eins\nZwei", "daten": { "nummeriert": true } },
        { "id": "d", "art": "abbildung", "text": "Der Hof", "daten": { "medien": bild, "alt": "Hof im März" } },
        { "id": "e", "art": "tabelle", "text": "Kopf\tSpalte\nA\tB" },
    ]);
    let text = an_die_website(&w, "text_anlegen", json!({ "titel": "Brief: an Kim", "bloecke": bloecke })).await.unwrap();
    let id = text["id"].as_str().unwrap();

    // Die Namen der Teile stehen im Dokument (ein ZIP) lesbar: mit Seitenzahlen eine Fußzeile, sonst
    // keine; die Schrift ist in jedem Fall eingebettet.
    let hat = |bytes: &[u8], teil: &str| bytes.windows(teil.len()).any(|f| f == teil.as_bytes());
    let docx = ziel.join("Brief an Kim.docx");
    let r = ok(&w, "werkstatt_text_speichern_als", json!({ "id": id, "format": "docx", "seite": { "format": "a5", "ausrichtung": "quer", "raender": "schmal", "seitenzahlen": true } })).await;
    assert_eq!(r["gespeichert"], json!(docx.display().to_string()), "{r}");
    let mit = std::fs::read(&docx).unwrap();
    assert!(mit.starts_with(b"PK") && hat(&mit, "word/footer1.xml") && hat(&mit, "word/fonts/font1.odttf"), "mit Seitenzahlen: eine Fußzeile");
    let r = ok(&w, "werkstatt_text_speichern_als", json!({ "id": id, "format": "docx" })).await;
    assert_eq!(r["gespeichert"], json!(docx.display().to_string()), "{r}");
    let ohne = std::fs::read(&docx).unwrap();
    assert!(ohne.starts_with(b"PK") && !hat(&ohne, "word/footer") && hat(&ohne, "word/fonts/font1.odttf"), "ohne Seitenzahlen: keine Fußzeile");
    // Ein PDF entsteht nicht mehr hier, sondern aus dem Satz der Seitenansicht (`werkstatt_text_pdf`):
    // Das Format ist ungültig, der Satz sagt, wo das PDF herkommt, und gespeichert wird nichts.
    for (format, satz) in [
        ("pdf", "Ein PDF speichert Publisher über „PDF“ in der Schreibwerkstatt, aus dem Satz der Seitenansicht."),
        ("odt", "Gespeichert wird als Word-Dokument (docx)."),
        ("", "Gespeichert wird als Word-Dokument (docx)."),
    ] {
        let (st, v) = befehl(&w, "werkstatt_text_speichern_als", json!({ "id": id, "format": format, "seite": { "format": "a5", "ausrichtung": "quer", "raender": "schmal" } })).await;
        assert_eq!((st, v["code"].as_str(), v["text"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("ungueltig"), Some(satz)), "{format}: {v}");
        assert_eq!(v["details"], json!({ "feld": "format" }), "{format}: {v}");
    }
    let gespeichert: Vec<String> = std::fs::read_dir(&ziel).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(gespeichert, ["Brief an Kim.docx"], "nur das Word-Dokument");

    w.huelle_setzen(Arc::new(Dateihuelle { oeffnen: Some(docx), ..Default::default() }));
    let r = ok(&w, "werkstatt_dokument_oeffnen", json!({})).await;
    assert_eq!((r["titel"].as_str(), r["bilder"].as_u64()), (Some("Brief: an Kim"), Some(1)), "{r}");
    assert_eq!(r["hinweise"], json!([]), "{r}");
    let neu = an_die_website(&w, "text_lesen", json!({ "id": r["id"] })).await.unwrap();
    let alt = an_die_website(&w, "text_lesen", json!({ "id": id })).await.unwrap();
    let ohne_ids = |t: &Value| t["bloecke"].as_array().unwrap().iter().map(|b| (b["art"].clone(), b["text"].clone(), b["daten"].clone())).collect::<Vec<_>>();
    assert_eq!(ohne_ids(&neu), ohne_ids(&alt), "dieselben Blöcke, dasselbe Bild");

    w.huelle_setzen(Arc::new(Dateihuelle::default()));
    assert_eq!(ok(&w, "werkstatt_dokument_oeffnen", json!({})).await, json!({ "id": null }), "abgebrochen");
    let kaputt = d.path().join("kaputt.docx");
    std::fs::write(&kaputt, b"kein Word").unwrap();
    w.huelle_setzen(Arc::new(Dateihuelle { oeffnen: Some(kaputt), ..Default::default() }));
    let (st, v) = befehl(&w, "werkstatt_dokument_oeffnen", json!({})).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");

    // Ein Dokument mit zwei Bildern, aus dem kein Text wird (es hat keinen Titel, und sein Name gibt
    // keinen her): Das neue Bild und der Ordner, die beim Öffnen in die Bibliothek kamen, sind
    // danach wieder fort, auch aus dem Papierkorb. Das andere Bild lag schon dort und bleibt.
    let bestand = || async {
        let dateien = |korb: bool| an_die_website(&w, "bibliothek_liste", json!({ "papierkorb": korb }));
        (dateien(false).await.unwrap(), dateien(true).await.unwrap(), an_die_website(&w, "bibliothek_ordner", json!({})).await.unwrap(), an_die_website(&w, "texte_liste", json!({})).await.unwrap())
    };
    let vorher = bestand().await;
    assert_eq!(vorher.0.as_array().map(Vec::len), Some(1), "{}", vorher.0);
    let mut png = Vec::new();
    image::RgbImage::from_pixel(8, 6, image::Rgb([200, 30, 30])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    let mut bilder = publisher::dokumente::Bilder::new();
    bilder.insert("neu".into(), publisher::dokumente::Bild { typ: "image/png", breite: 8, hoehe: 6, ausrichtung: 1, daten: png });
    bilder.insert("alt".into(), publisher::dokumente::Bild { typ: "image/jpeg", breite: 40, hoehe: 20, ausrichtung: 1, daten: std::fs::read(d.path().join("Hof.jpg")).unwrap() });
    let abbildungen: Vec<_> = serde_json::from_value(json!([
        { "art": "abbildung", "text": "Ein neues Bild", "daten": { "medien": "neu" } },
        { "art": "abbildung", "text": "Der Hof", "daten": { "medien": "alt" } },
    ])).unwrap();
    let ohne_titel = d.path().join(" .docx");
    std::fs::write(&ohne_titel, publisher::dokumente::docx::schreiben("", abbildungen.as_slice(), &bilder, Default::default()).unwrap()).unwrap();
    w.huelle_setzen(Arc::new(Dateihuelle { oeffnen: Some(ohne_titel), ..Default::default() }));
    let (st, v) = befehl(&w, "werkstatt_dokument_oeffnen", json!({})).await;
    assert_eq!((st, v["text"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("Ein Text braucht einen Titel.")), "{v}");
    assert_eq!(bestand().await, vorher, "kein verwaistes Bild, kein leerer Ordner, kein Text");
    // Dasselbe Dokument unter einem Namen, der einen Titel hergibt: Jetzt kommen Text und Bild an.
    let mit_namen = d.path().join("Zwei Bilder.docx");
    std::fs::copy(d.path().join(" .docx"), &mit_namen).unwrap();
    w.huelle_setzen(Arc::new(Dateihuelle { oeffnen: Some(mit_namen), ..Default::default() }));
    let r = ok(&w, "werkstatt_dokument_oeffnen", json!({})).await;
    assert_eq!((r["titel"].as_str(), r["bilder"].as_u64()), (Some("Zwei Bilder"), Some(2)), "{r}");
    let nachher = bestand().await;
    assert_eq!(nachher.0.as_array().map(Vec::len), Some(2), "{}", nachher.0);
    w.schliessen().await;
}

/// Dokumente, die das System übergibt („Öffnen mit“): Sie warten, bis eine Website offen ist, kommen
/// der Reihe nach als Text, und ein kaputtes hält die übrigen nicht auf. Das Original kommt nur auf
/// Wunsch in die Bibliothek, neben seine Bilder; die Datei selbst bleibt, wie sie ist. Dieselbe Datei
/// noch einmal öffnet den vorhandenen Text, solange es ihn gibt.
#[tokio::test]
async fn dokumente_von_aussen() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let vorlage = |endung: &str| std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dokumente/Lernheft").with_extension(endung)).unwrap();
    let doc = d.path().join("Mein Lernheft.doc");
    std::fs::write(&doc, vorlage("doc")).unwrap();
    let rtf = d.path().join("Notiz.rtf");
    std::fs::write(&rtf, br"{\rtf1 Nur eine Zeile.}").unwrap();

    let leer = Werkstatt::aus_repository(&d.path().join("leer"), bund.clone()).await.unwrap();
    leer.dokumente_vormerken(vec![doc.clone()]);
    let (st, v) = befehl(&leer, "werkstatt_dokument_von_aussen", json!({})).await;
    assert_eq!(st, StatusCode::CONFLICT, "ohne Website: {v}");
    assert_eq!(ok(&leer, "werkstatt_stand", json!({})).await["dokumenteWartend"], 1, "es wartet weiter");
    leer.schliessen().await;

    let (w, _) = eingerichtet(&d.path().join("werkstatt"), &bund).await;
    w.dokumente_vormerken(vec![doc.clone(), d.path().join("fort.docx"), rtf.clone(), doc.clone()]);
    assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["dokumenteWartend"], 3, "zweimal dasselbe zählt einmal");
    let erstes = ok(&w, "werkstatt_dokument_von_aussen", json!({})).await;
    assert_eq!((erstes["name"].as_str(), erstes["titel"].as_str(), erstes["bilder"].as_u64()), (Some("Mein Lernheft.doc"), Some("Lernheft Schwimmen"), Some(2)), "{erstes}");
    let v = ok(&w, "werkstatt_dokument_von_aussen", json!({})).await;
    assert_eq!(v["name"], "fort.docx", "{v}");
    assert!(v["fehler"].as_str().unwrap().contains("ließ sich nicht lesen") && v.get("id").is_none(), "{v}");
    let notiz = ok(&w, "werkstatt_dokument_von_aussen", json!({})).await;
    assert_eq!(notiz["titel"], "Notiz", "ohne Titel im Dokument: der Dateiname: {notiz}");
    assert_eq!(ok(&w, "werkstatt_dokument_von_aussen", json!({})).await, json!({ "name": null }), "keines wartet mehr");

    // In der Bibliothek liegen nur die Bilder, bis der Betreiber das Original aufnimmt.
    let namen = || async {
        let mut n: Vec<(String, String)> = an_die_website(&w, "bibliothek_liste", json!({})).await.unwrap().as_array().unwrap().iter().map(|d| (d["name"].as_str().unwrap().to_string(), d["ordner"].as_str().unwrap_or("").to_string())).collect();
        n.sort();
        n
    };
    let vorher = namen().await;
    assert_eq!(vorher.len(), 2, "{vorher:?}");
    let r = ok(&w, "werkstatt_dokument_in_bibliothek", json!({ "originale": [erstes["original"], notiz["original"]] })).await;
    assert_eq!(r, json!({ "hochgeladen": 2, "fehler": [] }));
    let nachher = namen().await;
    let ordner = |name: &str| nachher.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("{name} fehlt: {nachher:?}")).1.clone();
    assert_eq!(nachher.len(), 4, "{nachher:?}");
    assert_eq!(ordner("Mein Lernheft.doc"), vorher[0].1, "neben seinen Bildern");
    assert_eq!(ordner("Notiz.rtf"), "", "ohne Bilder in keinem Ordner");
    assert_eq!(std::fs::read(&doc).unwrap(), vorlage("doc"), "die Datei bleibt unverändert");
    let (st, v) = befehl(&w, "werkstatt_dokument_in_bibliothek", json!({ "originale": [erstes["original"]] })).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "jede Nummer gilt einmal: {v}");

    // Noch einmal dieselbe Datei, auch über den Dialog: der vorhandene Text, ohne neue Frage.
    w.huelle_setzen(Arc::new(Dateihuelle { oeffnen: Some(doc.clone()), ..Default::default() }));
    let v = ok(&w, "werkstatt_dokument_oeffnen", json!({})).await;
    assert_eq!((&v["id"], v["schonDa"].as_bool(), v.get("original")), (&erstes["id"], Some(true), None), "{v}");
    // Geändert ist es ein neues Dokument.
    std::fs::write(&doc, vorlage("rtf")).unwrap();
    let v = ok(&w, "werkstatt_dokument_oeffnen", json!({})).await;
    assert!(v["id"] != erstes["id"] && v.get("schonDa").is_none(), "{v}");
    // Liegt der Text im Papierkorb, entsteht er neu.
    an_die_website(&w, "text_loeschen", json!({ "id": v["id"] })).await.unwrap();
    let neu = ok(&w, "werkstatt_dokument_oeffnen", json!({})).await;
    assert!(neu["id"] != v["id"] && neu.get("schonDa").is_none(), "{neu}");
    w.schliessen().await;
}

/// Ein Befehl an die geöffnete Website.
async fn an_die_website(w: &Arc<Werkstatt>, name: &str, argumente: Value) -> Result<Value, publisher::fehler::Fehler> {
    let k = publisher::befehle::Kontext::neu(w.website().unwrap(), None);
    publisher::befehle::ausfuehren(&k, &publisher::befehle::Befehl { name: name.into(), argumente }).await
}

/// Die Website-Funktion ausschalten (nur Schreibwerkstatt): Was ins Netz geht oder veröffentlicht,
/// antwortet 409 `website_aus`, die Hintergrundrunde lässt das Netz aus; Schreiben geht weiter. Die
/// Wahl steht in `werkstatt.json` und gilt nach dem Neustart; Einschalten bringt alles zurück.
#[tokio::test]
async fn website_funktion_aus_und_an() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let wurzel = d.path().join("werkstatt");
    let (w, _) = eingerichtet(&wurzel, &bund).await;
    assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["websiteFunktion"], json!(true), "Vorgabe: an");
    assert_eq!(befehl(&w, "werkstatt_website_funktion_setzen", json!({})).await.0, StatusCode::UNPROCESSABLE_ENTITY);

    let s = ok(&w, "werkstatt_website_funktion_setzen", json!({ "an": false })).await;
    assert_eq!(s["websiteFunktion"], json!(false));
    for name in [
        "website_veroeffentlichen", "website_stand_wiederherstellen", "webspace_lesen", "webspace_hochladen", "notfall_hochladen", "briefkasten_abholen",
        "briefkasten_probe", "briefkasten_schluessel_erneuern", "abgleich_starten", "quarantaene_lesen", "quarantaene_loeschen",
    ] {
        let f = an_die_website(&w, name, json!({ "nummer": 1, "name": "eingang" })).await.unwrap_err();
        assert_eq!((f.status, f.code), (StatusCode::CONFLICT, "website_aus"), "{name}");
    }
    let (st, v) = befehl(&w, "werkstatt_website_ansehen", json!({})).await;
    assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("website_aus")), "{v}");
    // „Vom Webspace“ verbände sich ebenfalls mit einem Webspace; nur Abbrechen bleibt.
    for name in ["werkstatt_webspace_verbinden", "werkstatt_webspace_anmelden", "werkstatt_webspace_ordner_setzen", "werkstatt_webspace_wiederherstellen"] {
        let (st, v) = befehl(&w, name, json!({ "host": "beispiel.example.org", "benutzer": "alex" })).await;
        assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("website_aus")), "{name}: {v}");
    }
    assert_eq!(befehl(&w, "werkstatt_webspace_abbrechen", json!({})).await.0, StatusCode::OK);
    an_die_website(&w, "text_anlegen", json!({ "titel": "Nur schreiben" })).await.expect("die Schreibwerkstatt bleibt");
    publisher::betrieb::hintergrund_runde(&w.website().unwrap()).await.unwrap();
    w.schliessen().await;
    drop(w);

    let w = Werkstatt::aus_repository(&wurzel, bund.clone()).await.unwrap();
    assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["websiteFunktion"], json!(false), "gilt nach dem Neustart");
    assert_eq!(an_die_website(&w, "webspace_lesen", json!({})).await.unwrap_err().code, "website_aus", "auch für die neu geöffnete Website");
    ok(&w, "werkstatt_website_funktion_setzen", json!({ "an": true })).await;
    an_die_website(&w, "webspace_lesen", json!({})).await.expect("wieder an");
    w.schliessen().await;
}

/// Die ersten Seiten kommen auch beim Öffnen: Eine Website, die bei eingeschalteter
/// Website-Funktion in Betrieb geht und noch nie Seiten bekam (aus einer Sicherung von vor dem
/// Einschalten, oder der Schalter sah sie nie), bekäme sie sonst erst mit dem nächsten Umschalten.
/// Einmal angelegt, kommen sie nicht wieder.
#[tokio::test]
async fn erste_seiten_auch_beim_oeffnen() {
    async fn seiten(w: &Werkstatt) -> Vec<String> {
        sqlx::query_scalar("SELECT slug FROM texte WHERE ort = 'seite' ORDER BY slug").fetch_all(&w.website().unwrap().db).await.unwrap()
    }
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let wurzel = d.path().join("werkstatt");
    let w = Werkstatt::aus_repository(&wurzel, bund.clone()).await.unwrap();
    ok(&w, "werkstatt_einrichten", json!({ "sprache": "de", "zustimmung": true })).await;
    assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["websiteFunktion"], json!(false), "Publisher beginnt als Schreibwerkstatt");
    assert!(seiten(&w).await.is_empty(), "ohne Website-Funktion keine Seiten");
    w.schliessen().await;
    drop(w);

    // Die Wahl steht auf „an“, ohne dass der Schalter diese Website je sah.
    let datei = wurzel.join(werkstatt::DATEI);
    let mut e: Value = serde_json::from_slice(&std::fs::read(&datei).unwrap()).unwrap();
    assert_eq!(e["websiteAus"], json!(true), "{e}");
    e["websiteAus"] = json!(false);
    std::fs::write(&datei, serde_json::to_vec(&e).unwrap()).unwrap();

    let w = Werkstatt::aus_repository(&wurzel, bund.clone()).await.unwrap();
    assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["websiteFunktion"], json!(true));
    let erste = seiten(&w).await;
    assert_eq!(erste.len(), 4, "Startseite, Blog, Über mich, Kontakt: {erste:?}");
    let start: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM texte WHERE ort = 'seite' AND startseite").fetch_one(&w.website().unwrap().db).await.unwrap();
    assert_eq!(start, 1, "eine Startseite");
    let veroeffentlicht: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM veroeffentlichungen").fetch_one(&w.website().unwrap().db).await.unwrap();
    assert_eq!(veroeffentlicht, 1, "wie beim Einschalten entsteht Veröffentlichung 1");
    // Eine gelöschte Seite kommt mit dem nächsten Öffnen nicht wieder.
    sqlx::query("DELETE FROM texte WHERE ort = 'seite' AND NOT startseite").execute(&w.website().unwrap().db).await.unwrap();
    w.schliessen().await;
    drop(w);
    let w = Werkstatt::aus_repository(&wurzel, bund.clone()).await.unwrap();
    assert_eq!(seiten(&w).await.len(), 1);
    w.schliessen().await;
}

/// Der Ordner für alle Websites: nur ein absoluter, vorhandener, beschreibbarer Ordner außerhalb
/// der Werkstatt, keine Verknüpfung. Darin entsteht je Website `<kennung>/`. Der Dialog kommt
/// über die Hülle; ohne sie antwortet die Werkstatt 409 `nicht_verfuegbar`.
#[tokio::test]
async fn ordner_und_dialog() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let (w, geheim) = eingerichtet(&d.path().join("werkstatt"), &bund).await;
    let ordner = d.path().join("sicherungen");
    std::fs::create_dir(&ordner).unwrap();
    std::fs::write(d.path().join("datei"), b"x").unwrap();
    let schlecht = [json!("relativ/ordner"), json!(d.path().join("fehlt")), json!(d.path().join("datei")), json!(w.wurzel().join(werkstatt::WEBSITES)), json!("")];
    for o in schlecht {
        let (st, v) = befehl(&w, "werkstatt_sicherungsordner_setzen", json!({ "ordner": o })).await;
        assert_eq!((st, v["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("ordner")), "{o}: {v}");
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&ordner, d.path().join("verknuepft")).unwrap();
        let (st, v) = befehl(&w, "werkstatt_sicherungsordner_setzen", json!({ "ordner": d.path().join("verknuepft") })).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "eine Verknüpfung: {v}");
        use std::os::unix::fs::PermissionsExt;
        let gesperrt = d.path().join("gesperrt");
        std::fs::create_dir(&gesperrt).unwrap();
        std::fs::set_permissions(&gesperrt, std::fs::Permissions::from_mode(0o500)).unwrap();
        // Als root ließe sich trotzdem schreiben; dann prüft der Fall nichts.
        if std::fs::write(gesperrt.join("probe"), b"x").is_err() {
            let (st, v) = befehl(&w, "werkstatt_sicherungsordner_setzen", json!({ "ordner": gesperrt })).await;
            assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "nicht beschreibbar: {v}");
        }
    }
    assert!(!w.wurzel().join(werkstatt::DATEI).exists() || !std::fs::read_to_string(w.wurzel().join(werkstatt::DATEI)).unwrap().contains("sicherungsordner"), "abgelehnt, bevor etwas gespeichert ist");

    let s = ok(&w, "werkstatt_sicherungsordner_setzen", json!({ "ordner": ordner })).await;
    assert_eq!((s["sicherungsordner"].as_str(), s["bisher"].is_null()), (Some(ordner.display().to_string().as_str()), true), "{s}");
    assert!(ordner.join("alex-beispiel").is_dir(), "je Website ein Ordner");
    assert!(std::fs::read_dir(&ordner).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().starts_with(".publisher-probe")), "die Probedatei ist fort");
    // Eine neue Sicherung kommt dorthin, und die Liste zeigt sie.
    let z = w.website().unwrap();
    let empf = sicherung::empfaenger_des_schluessels(&geheim).unwrap();
    let (s1, _) = sicherung::anlegen(&sicherung::Quelle::von(&z.konfig, &z.db).await.unwrap(), &empf, "manuell").await.unwrap();
    assert!(sicherung::datei(&orte(&w).await, &s1.id).unwrap().starts_with(ordner.join("alex-beispiel")));
    assert!(!sicherung::ordner(&z.konfig.daten).exists() || std::fs::read_dir(sicherung::ordner(&z.konfig.daten)).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".age")));
    let s = ok(&w, "werkstatt_sicherungsordner_setzen", json!({ "ordner": null })).await;
    assert_eq!((s["sicherungsordner"].is_null(), s["bisher"].as_str()), (true, Some(ordner.display().to_string().as_str())));

    // Der Dialog: ohne Hülle 409, mit Hülle der gewählte Pfad oder nichts.
    let (st, v) = befehl(&w, "werkstatt_waehlen", json!({ "art": "ordner" })).await;
    assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_verfuegbar")));
    assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["dialog"], false, "die Oberfläche bietet nur das Feld");
    assert_eq!(befehl(&w, "werkstatt_waehlen", json!({ "art": "irgendwas" })).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    w.huelle_setzen(Arc::new(Testhuelle(Some(ordner.clone()))));
    assert_eq!(ok(&w, "werkstatt_stand", json!({})).await["dialog"], true);
    assert_eq!(ok(&w, "werkstatt_waehlen", json!({ "art": "ordner" })).await["pfad"], json!(ordner.display().to_string()));
    assert_eq!(ok(&w, "werkstatt_waehlen", json!({ "art": "sicherung" })).await["pfad"], json!(ordner.join("x.age").display().to_string()));
    w.huelle_setzen(Arc::new(Testhuelle(None)));
    assert_eq!(ok(&w, "werkstatt_waehlen", json!({ "art": "ordner" })).await, json!({ "pfad": null }), "abgebrochen");
    w.schliessen().await;
}

/// Eine Hülle, die den Druck „schreibt“: Sie merkt sich, was der Kern verlangt, und legt eine Datei
/// dorthin oder scheitert mitten im Schreiben.
#[derive(Default)]
struct Druckhuelle {
    ordner: Option<PathBuf>,
    kann: bool,
    scheitert: bool,
    verlangt: std::sync::Mutex<Vec<(PathBuf, f64, f64)>>,
    gefragt: std::sync::atomic::AtomicUsize,
    blatt: std::sync::Mutex<Option<(f64, f64)>>,
}

impl Huelle for Druckhuelle {
    fn beenden(&self) {}
    fn ordner_waehlen(&self) -> Wahl { Box::pin(async { None }) }
    fn datei_waehlen(&self, _: &[&str]) -> Wahl { Box::pin(async { None }) }
    fn speichern_unter(&self, name: &str) -> Wahl {
        self.gefragt.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let p = self.ordner.clone().map(|p| p.join(name));
        Box::pin(async move { p })
    }
    fn drucken(&self, blatt: Option<(f64, f64)>) -> bool {
        *self.blatt.lock().unwrap() = blatt;
        self.kann
    }
    fn kann_pdf(&self) -> bool { self.kann }
    fn als_pdf(&self, ziel: &Path, breite_mm: f64, hoehe_mm: f64) -> Druck {
        self.verlangt.lock().unwrap().push((ziel.to_path_buf(), breite_mm, hoehe_mm));
        let (ziel, scheitert) = (ziel.to_path_buf(), self.scheitert);
        Box::pin(async move {
            std::fs::write(&ziel, if scheitert { &b"halb"[..] } else { &b"%PDF-1.7 Probe"[..] }).map_err(|f| f.to_string())?;
            if scheitert { Err("Probe: die Engine bricht ab".to_string()) } else { Ok(()) }
        })
    }
}

/// Ein Text als PDF aus dem Druckbogen der Oberfläche (ab 1.0.0: dieselbe Web-Engine setzt
/// Seitenansicht und PDF). Der Kern fragt nach dem Ort, lässt die Hülle unter vorläufigem Namen
/// schreiben und benennt um; wo die Hülle das nicht kann, verweist er auf den Druckdialog, ohne
/// nach einem Ort zu fragen. Scheitert das Schreiben, bleibt kein Rest, und eine Datei, die dort
/// schon lag, bleibt ganz.
#[tokio::test]
async fn text_als_pdf_ueber_die_huelle() {
    let d = tempfile::tempdir().unwrap();
    let bund = Schluesselbund::im_arbeitsspeicher();
    let (w, _) = eingerichtet(&d.path().join("werkstatt"), &bund).await;
    let text = an_die_website(&w, "text_anlegen", json!({ "titel": "Brief: an Kim" })).await.unwrap();
    let id = text["id"].as_str().unwrap();
    let a4 = json!({ "id": id, "breiteMm": 210.0, "hoeheMm": 297.0 });

    let (st, v) = befehl(&w, "werkstatt_text_pdf", a4.clone()).await;
    assert_eq!((st, v["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_verfuegbar")), "ohne Hülle: {v}");
    assert_eq!(ok(&w, "werkstatt_drucken", json!({})).await, json!({ "gedruckt": false }), "ohne Hülle druckt die Oberfläche selbst");

    let ziel = d.path().join("ziel");
    std::fs::create_dir_all(&ziel).unwrap();
    let ohne = Arc::new(Druckhuelle { ordner: Some(ziel.clone()), ..Default::default() });
    w.huelle_setzen(ohne.clone());
    assert_eq!(ok(&w, "werkstatt_text_pdf", a4.clone()).await, json!({ "gespeichert": null, "dialog": true }));
    assert_eq!(ohne.gefragt.load(std::sync::atomic::Ordering::SeqCst), 0, "kein Dialog „Speichern unter“, wenn die Hülle kein PDF schreibt");
    assert_eq!(ok(&w, "werkstatt_drucken", json!({})).await, json!({ "gedruckt": false }));

    let mit = Arc::new(Druckhuelle { ordner: Some(ziel.clone()), kann: true, ..Default::default() });
    w.huelle_setzen(mit.clone());
    let pdf = ziel.join("Brief an Kim.pdf");
    let r = ok(&w, "werkstatt_text_pdf", json!({ "id": id, "breiteMm": 148.0, "hoeheMm": 210.0 })).await;
    assert_eq!(r, json!({ "gespeichert": pdf.display().to_string() }));
    assert_eq!(std::fs::read(&pdf).unwrap(), b"%PDF-1.7 Probe");
    let verlangt = mit.verlangt.lock().unwrap().clone();
    assert_eq!(verlangt.len(), 1);
    assert_eq!((verlangt[0].1, verlangt[0].2), (148.0, 210.0), "die Maße des Blatts gehen an die Engine");
    assert!(verlangt[0].0.to_string_lossy().ends_with("Brief an Kim.pdf.publisher-teil"), "erst unter vorläufigem Namen: {:?}", verlangt[0].0);
    assert!(!verlangt[0].0.exists(), "der vorläufige Name ist weg");
    assert_eq!(ok(&w, "werkstatt_drucken", json!({})).await, json!({ "gedruckt": true }));
    assert_eq!(*mit.blatt.lock().unwrap(), None, "ohne Maße: eine gewöhnliche Seite");
    assert_eq!(ok(&w, "werkstatt_drucken", json!({ "breiteMm": 210.0, "hoeheMm": 297.0 })).await, json!({ "gedruckt": true }));
    assert_eq!(*mit.blatt.lock().unwrap(), Some((210.0, 297.0)), "das Blatt geht an die Hülle");
    let (st, v) = befehl(&w, "werkstatt_drucken", json!({ "breiteMm": 2100.0, "hoeheMm": 297.0 })).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");

    w.huelle_setzen(Arc::new(Druckhuelle { ordner: Some(ziel.clone()), kann: true, scheitert: true, ..Default::default() }));
    let (st, v) = befehl(&w, "werkstatt_text_pdf", a4.clone()).await;
    assert_eq!(st, StatusCode::INTERNAL_SERVER_ERROR, "{v}");
    assert_eq!(std::fs::read(&pdf).unwrap(), b"%PDF-1.7 Probe", "die vorhandene Datei bleibt ganz");
    assert_eq!(std::fs::read_dir(&ziel).unwrap().count(), 1, "kein halber Rest");

    w.huelle_setzen(Arc::new(Druckhuelle { kann: true, ..Default::default() }));
    assert_eq!(ok(&w, "werkstatt_text_pdf", a4.clone()).await, json!({ "gespeichert": null }), "abgebrochen");

    let (st, v) = befehl(&w, "werkstatt_text_pdf", json!({ "id": id, "breiteMm": 5.0, "hoeheMm": 297.0 })).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (st, v) = befehl(&w, "werkstatt_text_pdf", json!({ "id": Uuid::new_v4(), "breiteMm": 210.0, "hoeheMm": 297.0 })).await;
    assert_eq!(st, StatusCode::NOT_FOUND, "{v}");
    w.schliessen().await;
}
