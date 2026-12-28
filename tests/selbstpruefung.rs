//! Prüfung der Adresse und Selbstprüfung über HTTPS (docs/SICHERHEIT.md › 6.4, docs/UMBAU.md ›
//! 12.3) gegen den SFTP-Server und einen Webserver im Test mit eigener Test-CA.

use crate::gemeinsam::http::{Art, Einstellung, Webserver};
use crate::gemeinsam::webspace::{aufbau, Aufbau, WEB};
use publisher::schaufenster::pruefung;
use publisher::statik;
use serde_json::{json, Value};

const ADRESSE: &str = "www.werkstatt.test";

async fn bereit() -> Aufbau {
    let mut a = aufbau().await;
    a.seite_anlegen(json!({ "titel": "Werkstatt", "slug": "werkstatt", "bloecke": [{ "id": "w-1", "art": "text", "daten": { "titel": "Werkstatt", "text": "Bretter und Leim." } }] })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.ordner_gewaehlt().await;
    a
}

async fn webserver(a: &Aufbau, art: Art, zertifikat_fuer: &str) -> Webserver {
    let w = Webserver::starten(Einstellung { ordner: a.platte(WEB), art }, &[zertifikat_fuer]).await;
    pruefung::testnetz_setzen(&a.s.z, w.netz());
    w
}

async fn hochladen(a: &mut Aufbau) -> Value { a.ok("webspace_hochladen", json!({ "warten": true })).await }

/// Die letzte Selbstprüfung: Stufe und je Punkt die Stufe.
async fn letzte(a: &mut Aufbau) -> (String, Vec<(String, String)>, Value) {
    let p = a.ok("webspace_lesen", json!({})).await["letztePruefung"].clone();
    assert!(p.is_object(), "eine Selbstprüfung: {p}");
    let punkte = p["punkte"].as_array().unwrap().iter().map(|x| (x["name"].as_str().unwrap().to_string(), x["stufe"].as_str().unwrap().to_string())).collect();
    (p["stufe"].as_str().unwrap().to_string(), punkte, p)
}

fn stufe<'a>(punkte: &'a [(String, String)], name: &str) -> &'a str { punkte.iter().find(|(n, _)| n == name).map(|(_, s)| s.as_str()).unwrap_or_else(|| panic!("{name} fehlt: {punkte:?}")) }

/// Nichts von der Werkstatt bleibt im Web-Ordner liegen.
fn keine_proben(a: &Aufbau) {
    let reste: Vec<String> = crate::gemeinsam::statisch::dateien(&a.platte(WEB)).into_keys().filter(|p| p.contains("probe-")).collect();
    assert!(reste.is_empty(), "{reste:?}");
}

fn htaccess(a: &Aufbau) -> String {
    let ausgabe = a.s.z.konfig.daten.join(statik::AUSGABE);
    let ordner = statik::zeiger(&ausgabe, statik::AKTUELL).unwrap();
    std::fs::read_to_string(ausgabe.join(ordner).join("web/.htaccess")).unwrap()
}

#[tokio::test]
async fn adresse_pruefen_und_alles_gruen() {
    let mut a = bereit().await;
    let w = webserver(&a, Art::Apache, ADRESSE).await;
    a.ok("website_grunddaten_setzen", json!({ "adresse": "" })).await;
    let r = a.befehl("webspace_adresse_pruefen", json!({})).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (409, Some("adresse_fehlt")), "{}", r.text);

    a.ok("website_grunddaten_setzen", json!({ "adresse": "https://www.werkstatt.test/" })).await;
    assert!(htaccess(&a).contains("Strict-Transport-Security"), "HTTPS ist immer erzwungen");
    let lage = statik::lage(&a.s.z).await.unwrap();
    assert!(lage.nicht_hochladbar.as_deref().is_some_and(|g| g.contains("Prüfe die Adresse www.werkstatt.test")), "erst mit geprüftem HTTPS hinaus: {lage:?}");
    let p = a.ok("webspace_adresse_pruefen", json!({})).await;
    assert_eq!((p["adresse"].as_str(), p["https"].as_bool()), (Some(ADRESSE), Some(true)), "{p}");
    assert!(statik::lage(&a.s.z).await.unwrap().nicht_hochladbar.is_none());
    let anfragen = w.anfragen();
    assert!(anfragen.len() == 1 && anfragen[0].starts_with("https:/publisher-probe-"), "nur die Probe, nur über HTTPS: {anfragen:?}");
    keine_proben(&a);
    let ws = a.ok("webspace_lesen", json!({})).await;
    assert!(ws["adresseGeprueft"].is_string() && ws["https"].is_string(), "{ws}");
    let lage = statik::lage(&a.s.z).await.unwrap();
    assert!(!lage.veraltet, "neu gebaut: {lage:?}");
    let h = htaccess(&a);
    assert!(h.contains("Strict-Transport-Security") && h.contains("RewriteRule ^ https://"), "{h}");

    // Nach dem Hochladen prüft sich die Website selbst.
    hochladen(&mut a).await;
    let (gesamt, punkte, p) = letzte(&mut a).await;
    assert_eq!(gesamt, "gruen", "{p:#}");
    for name in ["startseite", "weiterleitung", "koepfe", "verborgen", "skripte", "wordpress", "autor"] {
        assert_eq!(stufe(&punkte, name), "gruen", "{name}: {p:#}");
    }
    assert_eq!(p["adresse"], ADRESSE);
    keine_proben(&a);
    let anfragen = w.anfragen();
    assert!(anfragen.contains(&"http:/".to_string()) && anfragen.iter().any(|x| x.starts_with("https:/medien/probe-") || x.starts_with("https:/probe-")), "{anfragen:?}");

    // Auf Knopfdruck dasselbe.
    let p2 = a.ok("webspace_pruefen", json!({})).await;
    assert_eq!(p2["stufe"], "gruen", "{p2:#}");
}

#[tokio::test]
async fn ohne_htaccess_zeigt_die_pruefung_rot() {
    let mut a = bereit().await;
    let w = webserver(&a, Art::Roh { php: true }, ADRESSE).await;
    a.ok("website_grunddaten_setzen", json!({ "adresse": ADRESSE })).await;
    assert_eq!(a.ok("webspace_adresse_pruefen", json!({})).await["https"], true);
    hochladen(&mut a).await;
    let (gesamt, punkte, p) = letzte(&mut a).await;
    assert_eq!(gesamt, "rot", "{p:#}");
    assert_eq!(stufe(&punkte, "startseite"), "gruen");
    assert_eq!(stufe(&punkte, "verborgen"), "rot", ".htaccess ist lesbar: {p:#}");
    assert_eq!(stufe(&punkte, "skripte"), "rot", "PHP lief: {p:#}");
    assert_eq!(stufe(&punkte, "koepfe"), "gelb");
    assert_eq!(stufe(&punkte, "weiterleitung"), "gelb");
    assert_eq!(stufe(&punkte, "wordpress"), "gruen");
    keine_proben(&a);

    // Ohne PHP kommt das Skript als Text zurück.
    w.setzen(Einstellung { ordner: a.platte(WEB), art: Art::Roh { php: false } });
    let p = a.ok("webspace_pruefen", json!({})).await;
    let skripte = p["punkte"].as_array().unwrap().iter().find(|x| x["name"] == "skripte").unwrap().clone();
    assert_eq!(skripte["stufe"], "gelb", "{p:#}");
    keine_proben(&a);
}

#[tokio::test]
async fn fremder_ordner_und_falsches_zertifikat() {
    let mut a = bereit().await;
    a.ok("website_grunddaten_setzen", json!({ "adresse": ADRESSE })).await;

    // Unter der Adresse liegt ein anderer Ordner.
    let anderer = tempfile::tempdir().unwrap();
    std::fs::write(anderer.path().join("index.html"), "fremd").unwrap();
    let w = webserver(&a, Art::Apache, ADRESSE).await;
    w.setzen(Einstellung { ordner: anderer.path().to_path_buf(), art: Art::Apache });
    let r = a.befehl("webspace_adresse_pruefen", json!({})).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (424, Some("adresse_passt_nicht")), "{}", r.text);
    assert_eq!(r.json["details"]["https"], json!({ "ergebnis": "antwort", "status": 404 }), "die Probe fehlt dort: {}", r.text);
    keine_proben(&a);
    assert!(a.ok("webspace_lesen", json!({})).await["adresseGeprueft"].is_null());
    drop(w);

    // Das Zertifikat gilt für einen anderen Namen: Die Adresse stimmt, HTTPS nicht, und nichts
    // geht hinaus.
    let w = webserver(&a, Art::Apache, "anders.test").await;
    let p = a.ok("webspace_adresse_pruefen", json!({})).await;
    assert_eq!(p["https"], false, "{p}");
    assert_eq!(p["httpsGrund"]["ergebnis"], "zertifikat", "{p}");
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(r.status.as_u16(), 409, "{}", r.text);
    assert!(r.text.contains("antwortet nicht über HTTPS mit gültigem Zertifikat"), "{}", r.text);
    assert!(!a.platte(WEB).join("index.html").exists(), "nichts hochgeladen");
    keine_proben(&a);
    drop(w);

    // Gilt das Zertifikat später nicht mehr, zeigt die Selbstprüfung es rot.
    let w = webserver(&a, Art::Apache, ADRESSE).await;
    assert_eq!(a.ok("webspace_adresse_pruefen", json!({})).await["https"], true);
    hochladen(&mut a).await;
    drop(w);
    let _w = webserver(&a, Art::Apache, "anders.test").await;
    let p = a.ok("webspace_pruefen", json!({})).await;
    assert_eq!(p["stufe"], "rot", "{p:#}");
    assert!(p["punkte"][0]["text"].as_str().unwrap().contains("Zertifikat"), "{p:#}");
    keine_proben(&a);
}

#[tokio::test]
async fn passwort_fuer_die_ganze_website() {
    let mut a = bereit().await;
    a.ok("website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "ein-langes-gaeste-passwort" })).await;
    a.ok("website_grunddaten_setzen", json!({ "adresse": ADRESSE })).await;
    let w = webserver(&a, Art::Apache, ADRESSE).await;
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(r.status.as_u16(), 409, "ohne geprüfte Adresse geht nichts hinaus: {}", r.text);
    assert!(a.ok("webspace_lesen", json!({})).await["letztePruefung"].is_null(), "ohne geprüfte Adresse keine Selbstprüfung");

    // Die Probedatei ist vom Passwort ausgenommen, sonst nichts.
    let p = a.ok("webspace_adresse_pruefen", json!({})).await;
    assert_eq!(p["https"], true, "{p}");
    keine_proben(&a);
    w.anfragen();
    hochladen(&mut a).await;
    let (gesamt, punkte, p) = letzte(&mut a).await;
    assert_eq!(stufe(&punkte, "startseite"), "gruen", "401 über HTTPS: {p:#}");
    for name in ["koepfe", "verborgen", "skripte", "wordpress", "autor"] {
        assert_eq!(stufe(&punkte, name), "gruen", "{name}: {p:#}");
    }
    // Apache fragt über HTTP nach dem Passwort, bevor .htaccess umleitet: ehrlich gelb.
    assert_eq!((gesamt.as_str(), stufe(&punkte, "weiterleitung")), ("gelb", "gelb"), "{p:#}");
    keine_proben(&a);
}
