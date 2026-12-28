//! Bausteine ab Etappe 3 (docs/VEREINFACHUNG.md 4.3): Spalten zu dritt, aufklappbare Fragen,
//! Karten mit Bild und Ziel, Abschnitt mit Hintergrund, Zeitleiste als Schritte, Aufmacher und Aufruf
//! in Beiträgen; die Prüfung beim Speichern und die Darstellung auf der Website.
use crate::gemeinsam::{self, beispiel};
use publisher::inhalte::{bloecke_pruefen, Block};
use serde_json::{json, Value};

fn block(art: &str, daten: Value) -> Block { Block { id: "b1".into(), art: art.into(), text: String::new(), daten: Some(daten) } }

#[test]
fn spalten_und_karten_werden_geprueft() {
    // Zwei Spalten ohne Angabe, drei mit `spalten: 3`; anderes lehnt das Speichern ab.
    for (spalten, gespeichert) in [(json!(2), Some(false)), (json!(null), Some(false)), (json!(3), Some(true)), (json!(4), None), (json!("drei"), None)] {
        let b = bloecke_pruefen(vec![block("spalten", json!({ "spalten": spalten, "mitte": "M" }))]);
        assert_eq!(b.map(|b| b[0].daten.as_ref().and_then(|d| d.get("spalten")).is_some()).ok(), gespeichert, "{spalten}");
    }
    // Karten: Bild, Alternativtext und Ziel bleiben, fremde Felder fallen weg.
    let id = uuid::Uuid::new_v4().to_string();
    let b = bloecke_pruefen(vec![block("karten", json!({ "eintraege": [
        { "titel": "Eins", "text": "A", "medien": id, "alt": " Ein\nBild ", "link": " /kontakt ", "fremd": 1 },
        { "titel": "Zwei", "medien": null, "link": "" },
        { "titel": "Drei", "link": "mailto:alex@example.org" }
    ] }))]).unwrap();
    assert_eq!(b[0].daten.as_ref().unwrap()["eintraege"], json!([
        { "titel": "Eins", "text": "A", "medien": id, "alt": "Ein Bild", "link": "/kontakt" },
        { "titel": "Zwei", "text": "" },
        { "titel": "Drei", "text": "", "link": "mailto:alex@example.org" }
    ]));
    for falsch in [json!({ "medien": "kein-medium" }), json!({ "medien": 7 }), json!({ "link": "javascript:alert(1)" }), json!({ "link": "//fremd.example" }), json!({ "link": 3 })] {
        assert!(bloecke_pruefen(vec![block("karten", json!({ "eintraege": [falsch] }))]).is_err(), "{falsch}");
    }
}

#[test]
fn abschnitt_und_zeitleiste_werden_geprueft() {
    // Ohne Angabe sanft bzw. Zeitleiste; gespeichert wird nur die andere Form.
    for (art, k, wert, gespeichert) in [
        ("abschnitt", "hintergrund", json!("sanft"), Some(false)), ("abschnitt", "hintergrund", json!(null), Some(false)),
        ("abschnitt", "hintergrund", json!("kraeftig"), Some(true)), ("abschnitt", "hintergrund", json!("bunt"), None),
        ("zeitleiste", "form", json!("zeitleiste"), Some(false)), ("zeitleiste", "form", json!("schritte"), Some(true)), ("zeitleiste", "form", json!(2), None),
    ] {
        let b = bloecke_pruefen(vec![block(art, json!({ k: wert }))]);
        assert_eq!(b.map(|b| b[0].daten.as_ref().and_then(|d| d.get(k)).is_some()).ok(), gespeichert, "{art} {wert}");
    }
}

#[tokio::test]
async fn aufmacher_aufruf_abschnitt_und_schritte_im_beitrag() {
    let (s, mut alex) = gemeinsam::eingerichtet("Alex Beispiel", "Beitragsbausteine.").await;
    let a = beispiel::mehrteilig(&s, &alex, "/api/medien", &[("datei", "auf.png", &beispiel::png(60, 40, [30, 20, 10], [160, 180, 200], 1))]).await;
    let bild = a.json[0]["id"].as_str().unwrap().to_string();
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Beitrag mit Gestaltung", "bloecke": [
        { "id": "am", "art": "aufmacher", "text": "Ein Einstieg.", "daten": { "titel": "Willkommen", "cta": "Weiter", "link": "https://example.org/weiter", "medien": bild, "alt": "Holz" } },
        { "id": "an", "art": "abschnitt", "text": "Auf farbigem Grund.", "daten": { "titel": "Werkstatt", "hintergrund": "kraeftig", "formate": { "t": [{ "art": "fett", "von": 4, "bis": 12 }] } } },
        { "id": "zs", "art": "zeitleiste", "daten": { "form": "schritte", "eintraege": [{ "zeit": "Nie gezeigt", "titel": "Messen", "text": "Genau." }, { "titel": "Sägen" }, {}] } },
        { "id": "ar", "art": "aufruf", "text": "Ich freue mich.", "daten": { "titel": "Schreib mir", "cta": "Ohne Ziel" } },
        { "id": "tl", "art": "textliste", "daten": { "titel": "Liste im Beitrag" } }
    ] })).await;
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": t["id"], "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website(&format!("/beitraege/{}", t["slug"].as_str().unwrap())).await.text;
    // Aufmacher im Beitrag: Überschrift ohne Klasse der Seiten, Einleitung, Knopf und Bild.
    assert!(h.contains("<div class=\"aufmacher-raster\">
<div class=\"aufmacher-text\">
<h2>Willkommen</h2>"), "{h}");
    assert!(h.contains("<a class=\"knopf\" href=\"https://example.org/weiter\">Weiter</a>") && h.contains("class=\"bild aufmacher-bild"), "{h}");
    // Abschnitt auf kräftigem Grund mit Titel und formatiertem Text.
    assert!(h.contains("<div class=\"abschnitt abschnitt-kraeftig\">
<h2>Werkstatt</h2>
<p>Auf <strong>farbigem</strong> Grund.</p>"), "{h}");
    // Schritte nummeriert, ohne Zeit; ein leerer Eintrag entfällt.
    assert!(h.contains("<ol class=\"schritte schritte-eintraege\">
<li><div><strong>Messen</strong><p>Genau.</p>"), "{h}");
    assert_eq!(h.matches("<li><div>").count(), 2, "{h}");
    assert!(!h.contains("Nie gezeigt"), "{h}");
    // Der Aufruf ohne eigenes Ziel führt wie auf Seiten zur Kontaktseite; die Textliste bleibt Seiten vorbehalten.
    assert!(h.contains("<div class=\"aufruf\">
<h2>Schreib mir</h2>
<p>Ich freue mich.</p>
<p class=\"knopf-zeile\"><a class=\"knopf\" href=\"/kontakt/\">Ohne Ziel</a></p>"), "{h}");
    assert!(!h.contains("Liste im Beitrag"), "{h}");
}

#[tokio::test]
async fn spalten_fragen_und_karten_auf_der_website() {
    let (s, mut alex) = gemeinsam::eingerichtet("Alex Beispiel", "Bausteine.").await;
    let a = beispiel::mehrteilig(&s, &alex, "/api/medien", &[("datei", "karte.png", &beispiel::png(60, 40, [10, 20, 30], [200, 180, 160], 1))]).await;
    let bild = a.json[0]["id"].as_str().unwrap().to_string();
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Bausteinprobe", "bloecke": [
        { "id": "sp", "art": "spalten", "text": "Links", "daten": { "spalten": 3, "mitte": "Mitte", "rechts": "Rechts", "formate": { "m": [{ "art": "fett", "von": 0, "bis": 5 }] } } },
        { "id": "fr", "art": "fragen", "daten": { "eintraege": [{ "frage": "Warum?", "antwort": "Darum." }, { "frage": "", "antwort": "" }] } },
        { "id": "ka", "art": "karten", "daten": { "eintraege": [
            { "titel": "Mit Ziel", "text": "Text", "medien": bild, "alt": "Ein Bild", "link": "https://example.org/karte" },
            { "titel": "Ohne Ziel", "text": "Nur Text" }] } }
    ] })).await;
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": t["id"], "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website(&format!("/beitraege/{}", t["slug"].as_str().unwrap())).await.text;
    // Drei Spalten in Lesereihenfolge, die mittlere mit ihrem Format.
    assert!(h.contains("<div class=\"zwei-spalten spalten-3 oben\">"), "{h}");
    let (l, m, r) = (h.find("<p>Links</p>").unwrap(), h.find("<p><strong>Mitte</strong></p>").unwrap(), h.find("<p>Rechts</p>").unwrap());
    assert!(l < m && m < r, "{h}");
    // Fragen klappen auf; eine leere entfällt.
    assert!(h.contains("<details class=\"frage\"><summary>Warum?</summary>\n<p>Darum.</p>"), "{h}");
    assert_eq!(h.matches("<details").count(), 1, "{h}");
    // Karten: Bild oben, der Titel ist der Link; ohne Ziel bleibt der Titel eine Überschrift.
    assert!(h.contains("<div class=\"karte mit-link\">"), "{h}");
    assert!(h.contains("<a class=\"karte-link\" href=\"https://example.org/karte\" rel=\"noopener noreferrer\">Mit Ziel</a>"), "{h}");
    assert!(h.contains("<img class=\"karte-bild") && h.contains("alt=\"Ein Bild\""), "{h}");
    assert!(h.contains("<h3 class=\"karte-titel\">Ohne Ziel</h3>"), "{h}");
    // Das Bild erscheint als Kopie der Veröffentlichung, nie mit der Kennung der Bibliothek; ebenso
    // in der öffentlichen Fassung des Texts.
    assert!(!h.contains(&bild), "{h}");
    let f = s.ok(&mut alex, "text_oeffentliche_fassung_lesen", json!({ "id": t["id"] })).await;
    let karte = &f["bloecke"][2]["daten"]["eintraege"][0];
    assert!(karte.get("medien").is_none() && karte["oeffentlich"]["adresse"].as_str().is_some_and(|a| a.starts_with("/api/website/kopie/")), "{f}");
    assert!(!f.to_string().contains(&bild), "{f}");
}
