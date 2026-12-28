//! Paket F2 der Korrekturfassung 0.8.3: Darstellung und Editor-Logik.
//!
//! Je Befund der Gesamtprüfung ein Nachweis (SK-5 bis SK-8, SK-10, SK-19): Fußnoten in
//! Lesereihenfolge auf der Website, Bildtexte, Absätze und leere Tabellen, Zeilenenden,
//! die Bildgrenze der Galerie und der schlanke Befehl für die Seitenleiste. Die Nachweise zur
//! Dateiausgabe (PDF, Word, HTML), zur Zusammenarbeit und zu übernommenen Vorschlägen (SK-2) sind
//! mit diesen Funktionen entfallen.

use crate::gemeinsam;

use axum::http::{header, StatusCode};
use gemeinsam::{Browser, Testserver};
use publisher::inhalte::{bloecke_pruefen, inline, Block};
use serde_json::{json, Value};

// ------------------------------------------------------------ Hilfen

async fn eingerichtet() -> (Testserver, Browser) {
    gemeinsam::eingerichtet("Alex Beispiel", "Texte und Bilder.").await
}

fn png(breite: u32, hoehe: u32, n: u8) -> Vec<u8> {
    let img = image::RgbImage::from_fn(breite, hoehe, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, n]));
    let mut aus = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: Vec<u8>) -> String {
    use axum::body::Body;
    use axum::http::Request;
    let grenze = "----publisher-f2";
    let mut k: Vec<u8> = Vec::new();
    k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
    k.extend_from_slice(&inhalt);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    // Uploads sind ändernde Anfragen: nur mit dem Kopf der eigenen Oberfläche.
    let mut r = Request::post("/api/medien")
        .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}"))
        .header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() { r = r.header(header::COOKIE, c); }
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

/// Legt einen Text an, gibt ihn frei, merkt ihn vor und veröffentlicht die Website. Liefert den
/// Text und das HTML seiner Seite.
async fn veroeffentlicht(s: &Testserver, b: &mut Browser, args: Value) -> (Value, String) {
    let t = s.ok(b, "text_anlegen", args).await;
    s.ok(b, "text_veroeffentlichung_setzen", json!({ "id": t["id"], "veroeffentlicht": true })).await;
    s.ok(b, "website_veroeffentlichen", json!({})).await;
    let seite = s.website(&format!("/beitraege/{}", t["slug"].as_str().unwrap())).await;
    assert_eq!(seite.status, StatusCode::OK);
    (t, seite.text)
}

/// Die Fußnotenverweise einer Website-Seite in Dokumentreihenfolge: (Nummer, Anmerkung).
fn website_verweise(h: &str) -> Vec<(u64, String)> {
    let mut aus = Vec::new();
    for teil in h.split("<sup class=\"fussnotenhinweis\">").skip(1) {
        let titel = teil.split("title=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
        let nr = teil.split("\">").nth(1).unwrap().split('<').next().unwrap().parse().unwrap();
        aus.push((nr, titel));
    }
    aus
}

/// Die Einträge der Anmerkungslisten einer Website-Seite in Reihenfolge.
fn website_anmerkungen(h: &str) -> Vec<String> {
    h.split("<ol class=\"fussnoten\">").skip(1).flat_map(|l| {
        let l = l.split("</ol>").next().unwrap();
        l.split("<li id=").skip(1).map(|e| e.split('>').nth(1).unwrap().split("</li").next().unwrap().to_string()).collect::<Vec<_>>()
    }).collect()
}

fn fussnote(von: u64, wert: &str) -> Value { json!({ "art": "fussnote", "von": von, "bis": von, "wert": wert }) }

// ------------------------------------------------------------ SK-5

/// Die Website nummeriert Fußnoten durchgehend in Lesereihenfolge (nicht nach der Schlüsselordnung
/// der Felder und nicht je Block ab 1) und zeigt eine Anmerkungsliste am Textende.
#[tokio::test]
async fn sk5_fussnoten_durchgehend_in_lesereihenfolge() {
    let (s, mut alex) = eingerichtet().await;
    let tabelle: String = (0..11).map(|i| format!("Z{i}")).collect::<Vec<_>>().join("\n");
    let (_, h) = veroeffentlicht(&s, &mut alex, json!({ "titel": "Fußnotenprobe", "bloecke": [
        { "id": "a", "art": "absatz", "text": "Absatz", "daten": { "formate": { "t": [fussnote(6, "Eins")] } } },
        { "id": "z", "art": "zitat", "text": "Zitat", "daten": { "von": "Quelle", "formate": { "t": [fussnote(5, "Zwei")], "q": [fussnote(6, "Drei")] } } },
        { "id": "s", "art": "spalten", "text": "Links", "daten": { "rechts": "Rechts", "formate": { "t": [fussnote(5, "Vier")], "r": [fussnote(6, "Fünf")] } } },
        { "id": "t", "art": "tabelle", "text": tabelle, "daten": { "formate": { "c2_0": [fussnote(2, "Sechs")], "c10_0": [fussnote(3, "Sieben")] } } },
        { "id": "f", "art": "bildfolge", "text": "", "daten": { "spalten": 1, "bilder": [{ "medien": null, "unterschrift": "Bild", "blasen": [{ "art": "sprache", "text": "Blase" }] }], "formate": { "p0_b0": [fussnote(5, "Neun")], "p0_u": [fussnote(4, "Acht")] } } },
        { "id": "l", "art": "zeitleiste", "text": "", "daten": { "eintraege": [{ "zeit": "2026", "titel": "Titel", "text": "Text" }], "formate": { "e0_text": [fussnote(4, "Elf")], "e0_titel": [fussnote(5, "Zehn")] } } },
        { "id": "b", "art": "absatz", "text": "Zwei Noten", "daten": { "formate": { "t": [fussnote(10, "Dreizehn"), { "art": "fussnote", "von": 0, "bis": 4, "wert": "Zwölf" }] } } }
    ] })).await;
    let erwartet = ["Eins", "Zwei", "Drei", "Vier", "Fünf", "Sechs", "Sieben", "Acht", "Neun", "Zehn", "Elf", "Zwölf", "Dreizehn"];
    let verweise = website_verweise(&h);
    assert_eq!(verweise.iter().map(|v| v.0).collect::<Vec<_>>(), (1..=13).collect::<Vec<u64>>(), "Nummern in Lesereihenfolge: {verweise:?}");
    assert_eq!(verweise.iter().map(|v| v.1.as_str()).collect::<Vec<_>>(), erwartet, "{verweise:?}");
    assert_eq!(h.matches("<ol class=\"fussnoten\">").count(), 1, "eine Anmerkungsliste am Textende");
    assert_eq!(website_anmerkungen(&h), erwartet);
}

// ------------------------------------------------------------ SK-6

/// Bildtexte behalten Fett, Links und Fußnoten (ursprünglich für Atelier geprüft, ab Etappe 3 in
/// Linie); die Fußnote steht in der Anmerkungsliste. Bild und Text bleibt im Text (Bild und Text
/// nebeneinander).
#[tokio::test]
async fn sk6_bildtexte_behalten_formate_links_und_fussnoten() {
    let (s, mut alex) = eingerichtet().await;
    let m1 = hochladen(&s, &alex, "Bild eins.png", png(80, 60, 1)).await;
    let m2 = hochladen(&s, &alex, "Bild zwei.png", png(60, 80, 2)).await;
    let bloecke = json!([
        { "id": "a", "art": "abbildung", "text": "Mit Fett und Link", "daten": { "medien": m1, "formate": { "t": [
            { "art": "fett", "von": 4, "bis": 8 }, { "art": "link", "von": 13, "bis": 17, "wert": "https://example.org/werk" }, fussnote(17, "Beleg zum Bild") ] } } },
        { "id": "p", "art": "absatz", "text": "Text dazwischen", "daten": { "formate": { "t": [fussnote(15, "Beleg im Text")] } } },
        { "id": "b", "art": "bild_text", "text": "Schlichte Unterschrift", "daten": { "medien": m2 } }
    ]);
    let (t, _) = veroeffentlicht(&s, &mut alex, json!({ "titel": "Bildprobe", "bloecke": bloecke })).await;
    let pfad = format!("/beitraege/{}", t["slug"].as_str().unwrap());
    s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "linie" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website(&pfad).await.text;
    assert!(h.contains("Mit <strong>Fett</strong> und <a href=\"https://example.org/werk\" rel=\"noopener noreferrer\">Link</a><sup class=\"fussnotenhinweis\">"), "{h}");
    assert_eq!(website_verweise(&h).iter().map(|v| v.1.as_str()).collect::<Vec<_>>(), ["Beleg zum Bild", "Beleg im Text"]);
    assert_eq!(website_anmerkungen(&h), ["Beleg zum Bild", "Beleg im Text"]);
    // Bild und Text bleibt im Text, Bild und Text nebeneinander (docs/VEREINFACHUNG.md › Etappe 0).
    assert!(h.contains("<div class=\"spalte-text\">
<p>Schlichte Unterschrift</p>"), "{h}");
    assert!(!h.contains(">Schlichte Unterschrift</figcaption>"), "{h}");
    // Das Paar trägt keine Klasse „mitte“: Die setzt in Beiträgen den Text mittig; die Höhe gleicht
    // das Theme über „bild-und-text“ aus.
    assert!(h.contains("<div class=\"zwei-spalten bild-und-text\">\n<div class=\"spalte-bild\"><img class=\"abbildung-bild"), "{h}");
    assert!(!h.contains("zwei-spalten mitte"), "{h}");
}

// ------------------------------------------------------------ SK-8

/// Leere Tabellen entfallen; Absätze in Spalten, in formatierten Absätzen und in Bildblöcken ohne
/// Bild bleiben getrennte Absätze, mit oder ohne Formate gleich.
#[tokio::test]
async fn sk8_leere_tabellen_entfallen_und_absaetze_bleiben_absaetze() {
    let (s, mut alex) = eingerichtet().await;
    let (_, h) = veroeffentlicht(&s, &mut alex, json!({ "titel": "Absatzprobe", "bloecke": [
        { "id": "t", "art": "tabelle", "text": "" },
        { "id": "s", "art": "spalten", "text": "Erster Absatz\n\nZweiter Absatz", "daten": { "rechts": "Rechts eins\n\nRechts zwei" } },
        { "id": "f", "art": "absatz", "text": "Eins\n\nZwei", "daten": { "formate": { "t": [{ "art": "fett", "von": 0, "bis": 4 }] } } },
        { "id": "o", "art": "absatz", "text": "Drei\n\nVier" },
        { "id": "b", "art": "abbildung", "text": "Ohne Bild\n\nZweiter Teil" }
    ] })).await;
    assert!(!h.contains("<table"), "leere Tabelle: {h}");
    assert!(h.contains("<div>\n<p>Erster Absatz</p>\n<p>Zweiter Absatz</p>\n</div>\n<div>\n<p>Rechts eins</p>\n<p>Rechts zwei</p>\n</div>"), "{h}");
    assert!(h.contains("<p><strong>Eins</strong></p>\n<p>Zwei</p>"), "{h}");
    assert!(h.contains("<p>Drei</p>\n<p>Vier</p>"), "{h}");
    assert!(h.contains("<p>Ohne Bild</p>\n<p>Zweiter Teil</p>"), "{h}");
    assert!(!h.contains("<br>\n<br>"), "{h}");
}

// ------------------------------------------------------------ SK-19

/// CRLF: Beim Speichern wird es zu LF und die Formate wandern mit; gespeicherte Altdaten mit CRLF
/// zeigt die Darstellung mit denselben Stellen.
#[tokio::test]
async fn sk19_zeilenenden_verschieben_keine_formate() {
    let b = bloecke_pruefen(vec![serde_json::from_value(json!({"id":"a","art":"absatz","text":"a\r\nb\r\nc","daten":{"formate":{"t":[{"art":"fett","von":3,"bis":4},{"art":"fussnote","von":7,"bis":7,"wert":"Ende"}]}}})).unwrap()]).unwrap();
    assert_eq!(b[0].text, "a\nb\nc");
    assert_eq!(b[0].daten.as_ref().unwrap()["formate"]["t"], json!([{"art":"fett","von":2,"bis":3},{"art":"fussnote","von":5,"bis":5,"wert":"Ende"}]));
    // Altdaten (vor 0.8.3 mit CRLF gespeichert) zeichnet die Website richtig.
    let mut alt = json!([{"id":"a","art":"absatz","text":"a\r\nb","daten":{"formate":{"t":[{"art":"fett","von":3,"bis":4}]}}}]);
    inline::vorbereiten(&mut alt);
    assert_eq!(inline::html(alt[0]["text"].as_str().unwrap(), &alt[0]["daten"], "t"), "a<br>\n<strong>b</strong>");
    // Über den Befehl bis auf die Website.
    let (s, mut alex) = eingerichtet().await;
    let (t, h) = veroeffentlicht(&s, &mut alex, json!({ "titel": "Zeilenprobe", "bloecke": [{ "id": "a", "art": "absatz", "text": "a\r\nb", "daten": { "formate": { "t": [{ "art": "fett", "von": 3, "bis": 4 }] } } }] })).await;
    assert!(h.contains("<p>a<br>\n<strong>b</strong></p>"), "{h}");
    assert_eq!(t["bloecke"][0]["text"], "a\nb");
}

// ------------------------------------------------------------ SK-10

#[test]
fn sk10_galerie_nennt_ihre_grenze() {
    let galerie = Block { id: "g1".into(), art: "galerie".into(), text: String::new(), daten: Some(json!({ "bilder": vec![json!({ "medien": uuid::Uuid::new_v4() }); 61] })) };
    assert!(bloecke_pruefen(vec![galerie]).unwrap_err().text.contains("Galerie hat höchstens 60 Bilder"));
}

// ------------------------------------------------------------ SK-7

/// Setzt den Zeitpunkt der letzten Bearbeitung eines Textes `minuten` in die Vergangenheit.
async fn geaendert_vor(s: &Testserver, id: &Value, minuten: i64) {
    let id = uuid::Uuid::parse_str(id.as_str().unwrap()).unwrap();
    sqlx::query("UPDATE texte SET geaendert = strftime('%Y-%m-%dT%H:%M:%f000Z', 'now', '-' || $2 || ' minutes') WHERE id = $1")
        .bind(id)
        .bind(minuten)
        .execute(&s.z.db)
        .await
        .unwrap();
}

/// `texte_zuletzt`: schlank (nur Kennung, Titel, Bearbeitung, Kategorien), begrenzt, mit
/// erbetenen älteren Texten, aus dem ganzen Bestand (ab 0.9.0).
#[tokio::test]
async fn sk7_texte_zuletzt_schlank_und_begrenzt() {
    let (s, mut alex) = eingerichtet().await;
    let kategorie = s.ok(&mut alex, "kategorie_anlegen", json!({ "name": "Notizen" })).await;
    // Die Seiten der Einrichtung sind auch Texte; hier älter als alle.
    sqlx::query("UPDATE texte SET geaendert = strftime('%Y-%m-%dT%H:%M:%f000Z', 'now', '-1 days') WHERE ort = 'seite'").execute(&s.z.db).await.unwrap();
    let mut ids = Vec::new();
    for n in 0..7 {
        let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": format!("Text {n}"), "kategorien": if n == 6 { json!([kategorie["id"]]) } else { json!([]) }, "bloecke": [] })).await;
        geaendert_vor(&s, &t["id"], 10 - n).await;
        ids.push(t["id"].clone());
    }
    // Ohne Konten gibt es keine fremden Texte mehr; der älteste Text steht für den ganzen Bestand.
    let alt = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Alter Text", "bloecke": [] })).await;
    geaendert_vor(&s, &alt["id"], 60).await;
    let l = s.ok(&mut alex, "texte_zuletzt", json!({})).await;
    let titel: Vec<&str> = l.as_array().unwrap().iter().map(|x| x["titel"].as_str().unwrap()).collect();
    assert_eq!(titel, ["Text 6", "Text 5", "Text 4", "Text 3", "Text 2"]);
    let mut felder: Vec<&String> = l[0].as_object().unwrap().keys().collect();
    felder.sort();
    assert_eq!(felder, ["geaendert", "id", "kategorien", "titel"]);
    assert_eq!(l[0]["kategorien"], json!([kategorie["id"]]));
    let l = s.ok(&mut alex, "texte_zuletzt", json!({ "anzahl": 2, "dazu": [ids[0], alt["id"]] })).await;
    let titel: Vec<&str> = l.as_array().unwrap().iter().map(|x| x["titel"].as_str().unwrap()).collect();
    assert_eq!(titel, ["Text 6", "Text 5", "Text 0", "Alter Text"], "erbetene ältere Texte");
    let k = s.ok(&mut alex, "texte_zuletzt", json!({ "anzahl": 1, "dazu": [alt["id"]] })).await;
    assert_eq!(k.as_array().unwrap().iter().map(|x| x["titel"].as_str().unwrap()).collect::<Vec<_>>(), ["Text 6", "Alter Text"]);
    for falsch in [json!({ "anzahl": 0 }), json!({ "anzahl": 21 }), json!({ "dazu": vec![ids[0].clone(); 21] })] {
        assert_eq!(s.befehl(&mut alex, "texte_zuletzt", falsch).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}
