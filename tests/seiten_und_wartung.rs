//! Ab 1.3.0: die ersten Seiten nur auf Wunsch, Rechtsseiten mit Platzhalter, eine Website ohne Seiten
//! oder ohne Startseite, und der Wartungsmodus (`website::wartung`).

use crate::gemeinsam::statisch;
use crate::gemeinsam::{eingerichtet, starten, Antwort, Browser, Testserver};
use axum::http::StatusCode;
use publisher::statik;
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn grund(r: &Antwort) -> (u16, String) { (r.status.as_u16(), r.json["code"].as_str().unwrap_or_default().to_string()) }

/// Die Dateien der gültigen Ausgabe im Web-Ordner.
fn web(s: &Testserver) -> BTreeMap<String, Vec<u8>> {
    let ausgabe = s.z.konfig.daten.join(statik::AUSGABE);
    statisch::dateien(&ausgabe.join(statik::zeiger(&ausgabe, statik::AKTUELL).expect("eine Ausgabe")).join("web"))
}

fn text(w: &BTreeMap<String, Vec<u8>>, pfad: &str) -> String { String::from_utf8(w.get(pfad).unwrap_or_else(|| panic!("{pfad} fehlt: {:?}", w.keys())).clone()).unwrap() }

/// Eine Website ohne Seiten, wie nach der Einrichtung als Schreibwerkstatt.
async fn leer() -> (Testserver, Browser) {
    let s = starten().await;
    publisher::website::grundeinstellungen(&s.z, "Alex Beispiel", "de", Some("beispiel.example.org"), None, false).await.unwrap();
    (s, Browser::default())
}

const PLATZHALTER: &str = "noch redaktionell einzufügen";

#[tokio::test]
async fn erste_seiten_auf_wunsch_mit_rechtsseiten() {
    let (s, mut b) = leer().await;
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!((w["standardseitenOffen"].as_bool(), w["seiten"].as_array().unwrap().len()), (Some(true), 0), "{w}");
    let falsch = s.befehl(&mut b, "website_standardseiten_anlegen", json!({ "seiten": ["agb"] })).await;
    assert_eq!(falsch.status, StatusCode::UNPROCESSABLE_ENTITY);

    let alle = json!(["startseite", "blog", "ueber", "kontakt", "impressum", "datenschutz", "nutzungsbedingungen"]);
    let r = s.ok(&mut b, "website_standardseiten_anlegen", json!({ "seiten": alle })).await;
    assert_eq!(r["titel"], json!(["Startseite", "Blog", "Über mich", "Kontakt", "Impressum", "Datenschutzerklärung", "Nutzungsbedingungen"]));
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!(w["standardseitenOffen"], false);
    let menue: Vec<&str> = w["aufbau"]["menue"].as_array().unwrap().iter().map(|e| e["titel"].as_str().unwrap()).collect();
    assert_eq!(menue, ["Blog", "Über mich", "Kontakt", "Suche"], "Rechtsseiten stehen im Fuß, nicht im Menü");
    let offen = |w: &Value| -> Vec<(String, String)> { w["aufbau"]["pflicht"].as_array().unwrap().iter().map(|p| (p["art"].as_str().unwrap().into(), p["zustand"].as_str().unwrap().into())).collect() };
    assert_eq!(offen(&w), ["impressum", "datenschutz", "nutzungsbedingungen"].map(|a| (a.to_string(), "platzhalter".to_string())));

    // Veröffentlichung 1 enthält die vier Seiten; die Platzhalter warten, bis jemand veröffentlicht.
    let seiten = web(&s);
    assert!(seiten.contains_key("ueber-mich/index.html") && !seiten.contains_key("impressum/index.html"), "{:?}", seiten.keys());
    let v = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    let wartend: Vec<&str> = v["texte"].as_array().unwrap().iter().filter_map(|t| t["titel"].as_str()).collect();
    assert!(wartend.len() == 3 && wartend.contains(&"Impressum"), "{v}");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let seiten = web(&s);
    for p in ["impressum", "datenschutz", "nutzungsbedingungen"] {
        assert!(text(&seiten, &format!("{p}/index.html")).contains(PLATZHALTER), "{p}");
        assert!(text(&seiten, "index.html").contains(&format!("href=\"/{p}/\"")), "{p} steht im Fuß");
    }

    // Die Vorlage füllt die Seite mit Platzhalter, statt eine zweite anzulegen.
    s.ok(&mut b, "website_angaben_setzen", json!({ "name": "Alex Beispiel", "anschrift": "Beispielweg 1\n12345 Beispielstadt", "email": "alex@example.org" })).await;
    let vorher = w["aufbau"]["rahmen"]["impressum"]["seite"].clone();
    let r = s.ok(&mut b, "website_rechtsseite_anlegen", json!({ "art": "impressum" })).await;
    assert_eq!((r["id"].clone(), r["slug"].as_str()), (vorher, Some("/impressum")));
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert!(!offen(&w).iter().any(|(a, _)| a == "impressum"), "{w}");
    assert_eq!(w["seiten"].as_array().unwrap().len(), 7);

    // Ein zweites Mal geht es nicht.
    assert_eq!(grund(&s.befehl(&mut b, "website_standardseiten_anlegen", json!({ "seiten": alle })).await), (409, "konflikt".into()));
}

#[tokio::test]
async fn ohne_seiten_beginnen_und_die_startseite() {
    let (s, mut b) = leer().await;
    assert_eq!(s.ok(&mut b, "website_standardseiten_anlegen", json!({ "seiten": [] })).await["titel"], json!([]));
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!((w["standardseitenOffen"].as_bool(), w["seiten"].as_array().unwrap().len()), (Some(false), 0), "einmal nein gilt");
    assert_eq!(grund(&s.befehl(&mut b, "website_veroeffentlichen", json!({})).await), (409, "keine_startseite".into()));

    // Die erste Seite wird von selbst die Startseite, die zweite nicht.
    let mut ids = Vec::new();
    for titel in ["Werkstatt", "Notizen"] {
        let t = s.ok(&mut b, "text_anlegen", json!({ "titel": titel, "bloecke": [{ "art": "absatz", "text": "Holz und Leim." }] })).await;
        let k = s.ok(&mut b, "text_website_setzen", json!({ "id": t["id"], "ort": "seite" })).await;
        ids.push((t["id"].clone(), k["startseite"].as_bool().unwrap()));
    }
    assert_eq!(ids.iter().map(|x| x.1).collect::<Vec<_>>(), [true, false]);
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert!(text(&web(&s), "index.html").contains("Holz und Leim."));

    // Die Startseite geht nur ausdrücklich in den Papierkorb; danach braucht es eine neue.
    let start = ids[0].0.clone();
    assert_eq!(s.befehl(&mut b, "text_loeschen", json!({ "id": start })).await.status, StatusCode::CONFLICT);
    s.ok(&mut b, "text_loeschen", json!({ "id": start, "auchStartseite": true })).await;
    assert_eq!(grund(&s.befehl(&mut b, "website_veroeffentlichen", json!({})).await), (409, "keine_startseite".into()));
    let k = s.ok(&mut b, "text_website_setzen", json!({ "id": ids[1].0, "startseite": true })).await;
    assert_eq!(k["startseite"], true);
    // Zurück aus dem Papierkorb bleibt sie eine gewöhnliche Seite: Es gibt schon eine Startseite.
    let r = s.ok(&mut b, "text_wiederherstellen", json!({ "id": start })).await;
    assert_eq!(r["text"]["startseite"], false, "{r}");

    // Alle Seiten weg, eine zurück: Sie ist die einzige und damit die Startseite.
    for (id, _) in &ids { s.ok(&mut b, "text_loeschen", json!({ "id": id, "auchStartseite": true })).await; }
    assert!(s.ok(&mut b, "website_lesen", json!({})).await["seiten"].as_array().unwrap().is_empty());
    let r = s.ok(&mut b, "text_wiederherstellen", json!({ "id": start })).await;
    assert_eq!(r["text"]["startseite"], true, "{r}");
}

#[tokio::test]
async fn startseite_ohne_blog_ohne_knopf_dorthin() {
    let (s, mut b) = leer().await;
    s.ok(&mut b, "website_standardseiten_anlegen", json!({ "seiten": ["startseite", "impressum"] })).await;
    let seiten = web(&s);
    assert!(!text(&seiten, "index.html").contains("href=\"/blog/\""), "kein Knopf ins Leere");
    let l = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    assert_eq!(l["ausgabe"]["warnungen"], json!([]), "{l}");
}

#[tokio::test]
async fn wartungsmodus_zeigt_nur_hinweis_und_rechtsseiten() {
    let (s, mut b) = eingerichtet("Alex Beispiel", "Probe").await;
    s.ok(&mut b, "website_angaben_setzen", json!({ "name": "Alex Beispiel", "anschrift": "Beispielweg 1\n12345 Beispielstadt", "email": "alex@example.org" })).await;
    s.ok(&mut b, "website_rechtsseite_anlegen", json!({ "art": "impressum" })).await;
    let t = s.ok(&mut b, "text_anlegen", json!({ "titel": "GEHEIMNISVOLLES Holz", "bloecke": [{ "art": "absatz", "text": "KANARIENVOGEL im Beitrag." }] })).await;
    s.ok(&mut b, "text_website_setzen", json!({ "id": t["id"], "ort": "beitrag" })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let vorher = web(&s);

    let o = s.ok(&mut b, "website_optionen_setzen", json!({ "wartung": true, "wartungText": "Wir bauen um.\nBis <b>18 Uhr</b>." })).await;
    assert_eq!((o["wartung"].as_bool(), o["publisherHinweis"].as_bool()), (Some(true), Some(true)), "{o}");
    let w = web(&s);
    let html: Vec<&String> = w.keys().filter(|p| p.ends_with(".html")).collect();
    assert_eq!(html, ["404.html", "impressum/index.html", "index.html"]);
    assert!(!["suche.json", "feed.xml", "sitemap.xml"].iter().any(|p| w.contains_key(*p)), "{:?}", w.keys());
    for p in ["index.html", "404.html"] {
        let h = text(&w, p);
        assert!(h.contains("Wartungsarbeiten") && h.contains("Wir bauen um.") && h.contains("Bis &lt;b&gt;18 Uhr&lt;/b&gt;."), "{h}");
        assert!(h.contains("href=\"/impressum/\"") && !h.contains("hauptnavigation") && !h.contains("feed.xml"), "{h}");
    }
    assert!(!text(&w, "index.html").contains("noindex") && text(&w, "404.html").contains("noindex"));
    assert!(w.iter().all(|(p, d)| !String::from_utf8_lossy(d).contains("KANARIENVOGEL") || { panic!("Inhalt in {p}") }));
    let regeln = text(&w, ".htaccess");
    assert!(regeln.contains(statik::htaccess::WARTUNG) && regeln.contains("impressum(/|$)"), "{regeln}");
    let l = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    assert_eq!((l["wartung"].as_bool(), l["ausgabe"]["veraltet"].as_bool(), l["ausgabe"]["warnungen"].clone()), (Some(true), Some(false), json!([])), "{l}");

    // Ohne eigenen Satz gilt der vorgegebene; ein zu langer wird abgelehnt.
    s.ok(&mut b, "website_optionen_setzen", json!({ "wartungText": "  " })).await;
    assert!(text(&web(&s), "index.html").contains("bald wieder da"));
    assert_eq!(s.befehl(&mut b, "website_optionen_setzen", json!({ "wartungText": "x".repeat(501) })).await.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Aus: Die Website ist Byte für Byte wie vorher.
    s.ok(&mut b, "website_optionen_setzen", json!({ "wartung": false })).await;
    assert_eq!(web(&s), vorher);
}
