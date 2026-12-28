//! Nachweistests der Prüfung 0.8.3, Bereich Server: Sicherheit (SI) und Bibliothek (SK). Jeder
//! Test beschreibt das erwartete, dokumentierte Verhalten und war auf 0.8.2 rot, solange der
//! Befund bestand.
//!
//! Mit 1.0.0 entfielen die Nachweise zu Bereichen, die es nicht mehr gibt: Schreibprüfung (SI-5),
//! Rechteinventar und Absendung des Kontaktformulars (SI-6), die PostgreSQL-Migration 0098 (SI-3,
//! Bestand) sowie Update-Skript und Docker-Abbild (TB-17, TB-21).

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::{Browser, Testserver};
use serde_json::{json, Value};
use uuid::Uuid;

async fn eingerichtet() -> (Testserver, Browser) {
    gemeinsam::eingerichtet("Alex Beispiel", "Texte über Stadtklima.").await
}

fn png(breite: u32, hoehe: u32, farbe: u8) -> Vec<u8> {
    let bild = image::RgbImage::from_fn(breite, hoehe, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, farbe]));
    let mut aus = std::io::Cursor::new(Vec::new());
    bild.write_to(&mut aus, image::ImageFormat::Png).expect("PNG");
    aus.into_inner()
}

async fn hochladen(s: &Testserver, name: &str, typ: &str, inhalt: &[u8]) -> String {
    let grenze = "----publisher-pruefung083";
    let mut k: Vec<u8> = format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: {typ}\r\n\r\n").into_bytes();
    k.extend_from_slice(inhalt);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    let r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

async fn stand(s: &Testserver) -> Value {
    sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap()
}

/// SI-3: Das Blogbild (`texte.vorschaubild`) hängt an keiner Revision. Es darf das öffentliche Bild
/// eines veröffentlichten Beitrags nicht an der festen Website-Fassung vorbei ändern. Ab Etappe 1
/// von docs/VEREINFACHUNG.md (V2) gilt: Das Fenster „Veröffentlichen“ nennt das neue Bild als
/// wartende Änderung, und solange die Person den Text zurückhält, bleibt die Website, wie sie ist.
#[tokio::test]
async fn si3_blogbild_umgeht_feste_website_revision() {
    let (s, mut alex) = eingerichtet().await;
    let privat = hochladen(&s, "Privat.png", "image/png", &png(64, 48, 90)).await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Stadtklima", "bloecke": [{ "art": "absatz", "text": "Freigegebener Inhalt." }] })).await;
    let id = t["id"].as_str().unwrap().to_string();
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(stand(&s).await["medien"].get(&privat).is_none(), "vorher nicht öffentlich");
    // Ein Blogbild wird gesetzt: Es wartet, sichtbar für die Person.
    let k = s.ok(&mut alex, "text_vorschaubild_setzen", json!({ "id": id, "medium": privat })).await;
    assert_eq!(k["websiteAenderung"], "revision", "{k}");
    // Die Website wird aus einem anderen Anlass veröffentlicht, der Text zurückgehalten.
    s.ok(&mut alex, "website_veroeffentlichen", json!({ "zurueckhalten": [id] })).await;
    let st = stand(&s).await;
    let text = st["texte"].as_array().unwrap().iter().find(|x| x["id"] == id.as_str()).unwrap().clone();
    assert_eq!(text["revision"], 1, "dieselbe Website-Fassung");
    assert!(st["medien"].get(&privat).is_none(), "zurückgehaltenes Bild öffentlich: {}", text["vorschaubild"]);
}

/// SI-4 (ab Etappe 7 von docs/VEREINFACHUNG.md): Ohne Leseansicht spielt die Werkstatt weder
/// Audio noch Video ab; Dateien außer Bildern gibt es nur als ganzen Download, ohne Bereiche und
/// ohne eine eingebettete Ansicht (`?ansicht=lesen` ändert nichts).
#[tokio::test]
async fn si4_downloads_ohne_bereiche_und_ohne_leseansicht() {
    let s = gemeinsam::starten().await;
    let mut mp4 = vec![0, 0, 0, 0x18];
    mp4.extend_from_slice(b"ftypisom\0\0\x02\0isomiso2");
    mp4.extend((0..4096u32).map(|i| (i % 251) as u8));
    let id = hochladen(&s, "Clip.mp4", "video/mp4", &mp4).await;
    for pfad in [format!("/api/medien/{id}"), format!("/api/medien/{id}?ansicht=lesen")] {
        let r = Request::get(&pfad).header(header::RANGE, "bytes=0-15").body(Body::empty()).unwrap();
        let a = s.anfrage(r).await;
        // Die ganze Datei (der Text der Antwort ist verlustbehaftet, darum über Content-Length).
        assert_eq!(a.status, StatusCode::OK, "{pfad}");
        assert!(a.koepfe.get(header::ACCEPT_RANGES).is_none() && a.koepfe.get(header::CONTENT_RANGE).is_none(), "{pfad}");
        assert_eq!(a.koepfe[header::CONTENT_LENGTH], mp4.len().to_string().as_str());
        assert!(a.koepfe[header::CONTENT_DISPOSITION].to_str().unwrap().starts_with("attachment"), "{pfad}");
        assert!(a.koepfe[header::CONTENT_SECURITY_POLICY].to_str().unwrap().contains("sandbox"));
    }
}

/// SI-3: Ein neues Blogbild eines veröffentlichten Texts wartet als Änderung (ab Etappe 1 von
/// docs/VEREINFACHUNG.md); solange er zurückgehalten ist, zeigt jede Veröffentlichung der Website
/// das festgehaltene Bild, mit Häkchen geht das neue hinaus. Setzen und Übernehmen stehen im Verlauf.
#[tokio::test]
async fn si3_neues_blogbild_wirkt_erst_mit_erneuter_vormerkung() {
    let (s, mut alex) = eingerichtet().await;
    let a = hochladen(&s, "Erstes.png", "image/png", &png(40, 30, 10)).await;
    let b = hochladen(&s, "Zweites.png", "image/png", &png(40, 30, 200)).await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Hitzeschutz", "bloecke": [{ "art": "absatz", "text": "Schatten hilft." }] })).await;
    let id = t["id"].as_str().unwrap().to_string();
    s.ok(&mut alex, "text_vorschaubild_setzen", json!({ "id": id, "medium": a })).await;
    let k = s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true })).await;
    assert_eq!(k["websiteVorschaubild"], a.as_str(), "beim Vormerken festgehalten");
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let bild_im_stand = |st: &Value| st["texte"].as_array().unwrap().iter().find(|x| x["id"] == id.as_str()).unwrap()["vorschaubild"].clone();
    assert_eq!(bild_im_stand(&stand(&s).await), json!(a));
    // Ein anderes Bild wird gesetzt: Es wartet; zurückgehalten bleibt die Website beim alten.
    let k = s.ok(&mut alex, "text_vorschaubild_setzen", json!({ "id": id, "medium": b })).await;
    assert_eq!((k["vorschaubild"].as_str(), k["websiteVorschaubild"].as_str()), (Some(b.as_str()), Some(a.as_str())));
    let vorschau = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert_eq!(vorschau["texte"], json!([{ "textId": id, "titel": "Hitzeschutz", "aenderung": "revision", "zurueckgehalten": false }]), "{vorschau}");
    s.ok(&mut alex, "website_veroeffentlichen", json!({ "zurueckhalten": [id] })).await;
    assert_eq!(bild_im_stand(&stand(&s).await), json!(a), "Website zeigt weiter das festgehaltene Bild");
    // Mit Häkchen: dieselbe Revision, jetzt mit dem neuen Bild.
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let k = s.ok(&mut alex, "text_lesen", json!({ "id": id })).await;
    assert_eq!((k["websiteVorschaubild"].as_str(), k["status"]["websiteRevision"].as_i64()), (Some(b.as_str()), Some(1)));
    assert_eq!(bild_im_stand(&stand(&s).await), json!(b));
    let verlauf = s.ok(&mut alex, "text_verlauf", json!({ "id": id })).await;
    let eintraege = verlauf["eintraege"].as_array().unwrap();
    assert!(eintraege.iter().any(|e| e["art"] == "blogbild" && e["daten"]["medium"] == b.as_str() && e["daten"]["vorher"] == a.as_str()), "{verlauf}");
    assert!(eintraege.iter().any(|e| e["art"] == "website_vorgemerkt" && e["daten"]["blogbild"] == b.as_str() && e["daten"]["blogbildVorher"] == a.as_str()), "{verlauf}");
    // Zurückziehen löst das festgehaltene Bild.
    let k = s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": false })).await;
    assert!(k["websiteVorschaubild"].is_null());
    let fest: Option<Uuid> = sqlx::query_scalar("SELECT website_vorschaubild FROM texte WHERE id = $1").bind(Uuid::parse_str(&id).unwrap()).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(fest, None);
}

/// SK-12: Dateien werden nach Ordnerkennung verschoben und gelistet wie die Ordner selbst. Jeden
/// Ordnernamen gibt es einmal, jede Datei lässt sich in jeden Ordner legen; eine unbekannte
/// Kennung ist 404.
#[tokio::test]
async fn sk12_dateien_nach_ordnerkennung() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let recherche = s.ok(&mut b, "bibliothek_ordner_anlegen", json!({ "name": "Recherche" })).await["id"].as_str().unwrap().to_string();
    let a = s.befehl(&mut b, "bibliothek_ordner_anlegen", json!({ "name": "recherche" })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "den Namen gibt es schon: {}", a.text);
    let belege = s.ok(&mut b, "bibliothek_ordner_anlegen", json!({ "name": "Belege" })).await["id"].as_str().unwrap().to_string();
    let datei = gemeinsam::medium_roh(&s, "Beleg.pdf", "application/pdf").await.to_string();
    let d = s.ok(&mut b, "bibliothek_verschieben", json!({ "id": datei, "ordnerId": recherche })).await;
    assert_eq!(d["ordnerId"], recherche.as_str(), "{d}");
    let d = s.ok(&mut b, "bibliothek_verschieben", json!({ "id": datei, "ordnerId": belege })).await;
    assert_eq!(d["ordnerId"], belege.as_str(), "{d}");
    let a = s.befehl(&mut b, "bibliothek_verschieben", json!({ "id": datei, "ordnerId": Uuid::new_v4() })).await;
    assert_eq!(a.status, StatusCode::NOT_FOUND);
    // Liste nach Kennung.
    let l = s.ok(&mut b, "bibliothek_liste", json!({ "ordnerId": belege })).await;
    assert_eq!(l.as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap()).collect::<Vec<_>>(), vec![datei.as_str()]);
    let l = s.ok(&mut b, "bibliothek_liste", json!({ "ordnerId": recherche })).await;
    assert!(l.as_array().unwrap().is_empty(), "{l}");
    // Ohne Ordner (null) geht weiter; den Weg über den Namen gibt es ab Etappe 7 nicht mehr.
    let d = s.ok(&mut b, "bibliothek_verschieben", json!({ "id": datei, "ordnerId": null })).await;
    assert!(d["ordnerId"].is_null());
    let a = s.befehl(&mut b, "bibliothek_verschieben", json!({ "id": datei, "ordner": "Recherche" })).await;
    assert_eq!((a.status, a.json["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("ordnerId")), "{}", a.text);
}

/// SK-16: Eine Farbprüfung für Ordner und Begriffe (`stand::farbe_normalisieren`): `#rrggbb`,
/// ohne Leerraum, klein; alles andere 422.
#[tokio::test]
async fn sk16_eine_farbpruefung_fuer_ordner_und_begriffe() {
    let s = gemeinsam::starten().await;
    let mut alex = Browser::default();
    let o = s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({ "name": "Farben" })).await["id"].as_str().unwrap().to_string();
    s.ok(&mut alex, "bibliothek_ordner_aendern", json!({ "id": o, "farbe": " #ABCDEF " })).await;
    let farbe: String = sqlx::query_scalar("SELECT farbe FROM medien_ordner WHERE id = $1").bind(Uuid::parse_str(&o).unwrap()).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(farbe, "#abcdef");
    for falsch in ["red;display:none", "#abcd", "#gggggg", ""] {
        assert_eq!(s.befehl(&mut alex, "bibliothek_ordner_aendern", json!({ "id": o, "farbe": falsch })).await.status, StatusCode::UNPROCESSABLE_ENTITY, "{falsch:?}");
    }
    assert_eq!(publisher::website::stand::farbe_normalisieren(" #A1B2C3"), Some("#a1b2c3".into()));
    assert_eq!(publisher::website::stand::farbe_normalisieren("#a1b2c"), None);
}
