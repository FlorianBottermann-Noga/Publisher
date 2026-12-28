//! Ordner der Bibliothek: Die Hierarchie erhält Dateien beim Löschen und verhindert Kreise (auch
//! bei gleichzeitigem Verschieben); Ordnerbilder kommen ohne Metadaten in ihrem eigenen Typ. Das
//! Ordnerarchiv als ZIP gibt es ab 1.0.0 nicht mehr (docs/UMBAU.md › 3.2).
use crate::gemeinsam;
use axum::{
    body::Body,
    http::{header, Request, StatusCode},
};
use base64::Engine;
use gemeinsam::Browser;
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;
use uuid::Uuid;

#[tokio::test]
async fn ordnerbaum_und_loeschen_erhaelt_inhalte() {
    let s = gemeinsam::starten().await;
    let mut alex = Browser::default();
    let a = s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({"name":"Recherche"})).await;
    let b = s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({"name":"Material","eltern":a["id"]})).await;
    let c = s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({"name":"Quellen","eltern":b["id"]})).await;
    let medium = gemeinsam::medium_roh(&s, "Notiz.txt", "text/plain").await;
    s.ok(&mut alex, "bibliothek_verschieben", json!({"id":medium,"ordnerId":b["id"]})).await;
    let aid = Uuid::parse_str(a["id"].as_str().unwrap()).unwrap();
    // Verschieben und zurück; einen Kreis lässt der Kern nicht zu.
    s.ok(&mut alex, "bibliothek_ordner_verschieben", json!({"id":b["id"],"eltern":null})).await;
    s.ok(&mut alex, "bibliothek_ordner_verschieben", json!({"id":b["id"],"eltern":a["id"]})).await;
    assert_eq!(s.befehl(&mut alex, "bibliothek_ordner_verschieben", json!({"id":b["id"],"eltern":Uuid::new_v4()})).await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.befehl(&mut alex, "bibliothek_ordner_verschieben", json!({"id":a["id"],"eltern":c["id"]})).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    let vorher = s.ok(&mut alex, "bibliothek_ordner", json!({})).await;
    assert_eq!(s.befehl(&mut alex, "bibliothek_ordner_anlegen", json!({"name":"Kein verwaister Ordner","eltern":Uuid::new_v4()})).await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.ok(&mut alex, "bibliothek_ordner", json!({})).await, vorher);
    // Ab 1.0.0 ohne Konten: Ordner nennen weder `besitzer` noch `eigene`.
    assert!(vorher.as_array().unwrap().iter().all(|o| o.get("besitzer").is_none() && o.get("eigene").is_none()), "{vorher}");
    s.ok(&mut alex, "bibliothek_ordner_aendern", json!({"id":b["id"],"name":"Belege","farbe":"#ab7733"})).await;
    let dateien = s.ok(&mut alex, "bibliothek_liste", json!({})).await;
    assert_eq!(dateien[0]["ordner"], "Belege");
    assert_eq!(dateien[0]["ordnerId"], b["id"]);
    s.ok(&mut alex, "bibliothek_ordner_loeschen", json!({"id":b["id"]})).await;
    let oid: Option<Uuid> = sqlx::query_scalar("SELECT ordner_id FROM medien WHERE id=$1").bind(medium).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(oid, Some(aid));
    let eltern: Option<Uuid> = sqlx::query_scalar("SELECT eltern_id FROM medien_ordner WHERE id=$1").bind(Uuid::parse_str(c["id"].as_str().unwrap()).unwrap()).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(eltern, Some(aid));
    assert_eq!(s.ok(&mut alex, "bibliothek_ordner", json!({})).await.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn gleichzeitiges_verschieben_kann_keinen_kreis_bilden() {
    let s = gemeinsam::starten().await;
    let mut alex = Browser::default();
    let a = s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({"name":"A"})).await;
    let b = s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({"name":"B"})).await;
    let (mut x, mut y) = (alex.clone(), alex.clone());
    let (r1, r2) = tokio::join!(s.befehl(&mut x, "bibliothek_ordner_verschieben", json!({"id":a["id"],"eltern":b["id"]})), s.befehl(&mut y, "bibliothek_ordner_verschieben", json!({"id":b["id"],"eltern":a["id"]})));
    assert!((r1.status == StatusCode::OK && r2.status == StatusCode::UNPROCESSABLE_ENTITY) || (r2.status == StatusCode::OK && r1.status == StatusCode::UNPROCESSABLE_ENTITY), "{} {}", r1.status, r2.status);
}

/// Ab 1.0.0 ohne Sitzungen (den Router bedient nur das eigene Fenster, web.rs): Das Ordnerbild
/// gibt es ohne Anmeldung, nie in einem Zwischenspeicher. Publisher erzeugt keine Bilder: Es ist
/// die Datei des Betreibers ohne Metadaten, in ihrem eigenen Typ (zugeschnitten und verkleinert
/// zeigt sie die Oberfläche).
#[tokio::test]
async fn bild_kommt_ohne_metadaten() {
    let s = gemeinsam::starten().await;
    let mut alex = Browser::default();
    let a = s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({"name":"Bilder"})).await;
    let id = a["id"].as_str().unwrap();
    let b64 = |d: &[u8]| base64::engine::general_purpose::STANDARD.encode(d);
    let pfad = format!("/api/bibliothek/ordner/{id}/bild");
    let holen = |pfad: String| {
        let app = s.app.clone();
        async move {
            let r = app.oneshot(Request::get(&pfad).body(Body::empty()).unwrap()).await.unwrap();
            let (k, b) = (r.headers().clone(), r.into_body().collect().await.unwrap().to_bytes().to_vec());
            (k, b)
        }
    };
    // Ein JPEG mit Kommentar (Name) vor den Bilddaten.
    let mut jpeg = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(300, 200, image::Rgb([10, 100, 150])).write_to(&mut jpeg, image::ImageFormat::Jpeg).unwrap();
    let jpeg = jpeg.into_inner();
    let kommentar = b"Alex Beispiel, Werkstatt";
    let mut mit = jpeg[..2].to_vec();
    mit.extend_from_slice(&[0xFF, 0xFE, 0, u8::try_from(kommentar.len() + 2).unwrap()]);
    mit.extend_from_slice(kommentar);
    mit.extend_from_slice(&jpeg[2..]);
    s.ok(&mut alex, "bibliothek_ordner_aendern", json!({"id":id,"bild":b64(&mit),"farbe":"#347a91"})).await;
    let (k, bytes) = holen(pfad.clone()).await;
    assert_eq!(k[header::CACHE_CONTROL], "private, no-store");
    assert_eq!(k[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(k[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(bytes, jpeg, "die Datei ohne den Kommentar, sonst Byte für Byte");
    // Eine neue Farbe lässt das Bild, wie es ist.
    s.ok(&mut alex, "bibliothek_ordner_aendern", json!({"id":id,"farbe":"#ffffff"})).await;
    assert_eq!(s.befehl(&mut alex, "bibliothek_ordner_aendern", json!({"id":id,"farbe":"red;display:none"})).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(holen(pfad.clone()).await.1, jpeg);
    // Ein PNG bleibt PNG.
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(8, 4, image::Rgba([10, 100, 150, 255])).write_to(&mut png, image::ImageFormat::Png).unwrap();
    let png = png.into_inner();
    s.ok(&mut alex, "bibliothek_ordner_aendern", json!({"id":id,"bild":b64(&png)})).await;
    let (k, bytes) = holen(pfad.clone()).await;
    assert_eq!((k[header::CONTENT_TYPE].to_str().unwrap(), bytes), ("image/png", png.clone()));
    // Abgelehnt, und das bisherige Bild bleibt: kein Bild, zu groß, PHP an einer Stelle, die
    // bliebe (Farbprofil), über den Grenzen eines Bildes.
    let mut php = jpeg[..2].to_vec();
    let mut profil = b"ICC_PROFILE\0\x01\x01".to_vec();
    profil.extend_from_slice(b"<?php echo 1; ?>");
    php.extend_from_slice(&[0xFF, 0xE2, 0, u8::try_from(profil.len() + 2).unwrap()]);
    php.extend_from_slice(&profil);
    php.extend_from_slice(&jpeg[2..]);
    let mut breit = std::io::Cursor::new(Vec::new());
    image::GrayImage::new(12_001, 1).write_to(&mut breit, image::ImageFormat::Png).unwrap();
    for (was, daten, code) in [
        ("kein Bild", b"%PDF-1.4".to_vec(), "ungueltig"),
        // Höchstens 1 MB (`medien::ordner::MAX_BILD`).
        ("zu groß", vec![0xFF; 1024 * 1024 + 1], "zu_gross"),
        ("PHP", php, "ungueltig"),
        ("12 001 Pixel breit", breit.into_inner(), "zu_gross"),
    ] {
        let a = s.befehl(&mut alex, "bibliothek_ordner_aendern", json!({"id":id,"bild":b64(&daten)})).await;
        assert_eq!(a.json["code"], code, "{was}: {}", a.text);
        assert_eq!(holen(pfad.clone()).await.1, png, "{was}");
    }
    s.ok(&mut alex, "bibliothek_ordner_aendern", json!({"id":id,"bild":null})).await;
    assert_eq!(s.get(&alex, &pfad).await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.get(&alex, "/api/bibliothek/ordner/kein-ordner/bild").await.status, StatusCode::NOT_FOUND);
}

/// Das Ordnerarchiv als ZIP fiel mit 1.0.0 weg (docs/UMBAU.md › 3.2): Unter seiner Adresse gibt es
/// weder ein Archiv noch ein Original.
#[tokio::test]
async fn ordnerarchiv_gibt_es_nicht_mehr() {
    let s = gemeinsam::starten().await;
    let mut alex = Browser::default();
    let a = s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({"name":"Recherche"})).await;
    let medium = gemeinsam::medium_roh(&s, "Beleg.txt", "text/plain").await;
    let sha: String = sqlx::query_scalar("SELECT sha256 FROM medien WHERE id=$1").bind(medium).fetch_one(&s.z.db).await.unwrap();
    std::fs::create_dir_all(s.z.konfig.daten.join("dateien")).unwrap();
    std::fs::write(publisher::medien::blob_pfad(&s.z, &sha), "Originale bleiben erhalten.").unwrap();
    s.ok(&mut alex, "bibliothek_verschieben", json!({"id":medium,"ordnerId":a["id"]})).await;
    let r = s.get(&alex, &format!("/api/bibliothek/ordner/{}/archiv", a["id"].as_str().unwrap())).await;
    assert!(!r.status.is_success(), "{}", r.status);
    assert_ne!(r.koepfe.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()), Some("application/zip"));
    assert!(!r.text.contains("Originale bleiben erhalten."));
}
