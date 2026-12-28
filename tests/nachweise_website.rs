//! Nachweise für die Sicherheitsfassung 0.1.6 (Website, Inhalte, Medien, Eingaben): Jeder Test
//! spielt einen Angriff auf 0.1.5 direkt über Befehle und Routen nach (an der Oberfläche
//! vorbei) und zeigt, dass er jetzt scheitert. Nachweise zu Konten, Profilbildern und Bremsen je
//! Konto oder Absender sind mit diesen Funktionen entfallen. Ab 1.0.0 ist die Website ein
//! erzeugter Ordner (docs/UMBAU.md 12.2): Die Nachweise lesen ihn über die Vorschau in eigener
//! Herkunft (`Testserver::website`) oder direkt (`statisch::Ausgabe`).

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::statisch::{self, Ausgabe};
use gemeinsam::{Antwort, Browser, Testserver};
use serde_json::{json, Value};
use sha2::Digest;
use std::io::Write;
use tower::ServiceExt;
use uuid::Uuid;

// ------------------------------------------------------------ Hilfen

async fn eingerichtet() -> (Testserver, Browser) {
    gemeinsam::eingerichtet("Alex Beispiel", "Texte über Stadtklima.").await
}

/// Die Kennung eines Objekts als UUID (für SQL: Kennungen stehen als BLOB in der Datenbank).
fn uuid_von(v: &Value) -> Uuid { Uuid::parse_str(&id(v)).expect("UUID") }

fn id(v: &Value) -> String { v["id"].as_str().expect("id").to_string() }

fn seite<'a>(w: &'a Value, slug: &str) -> &'a Value {
    w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == slug).unwrap_or_else(|| panic!("keine Seite {slug}"))
}

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: &[u8]) -> Value {
    let grenze = "----publisher-nachweis";
    let mut k: Vec<u8> = format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").into_bytes();
    k.extend_from_slice(inhalt);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    // Uploads sind ändernde Anfragen: nur mit dem Kopf der eigenen Oberfläche.
    let mut r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() { r = r.header(header::COOKIE, c); }
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0].clone()
}

async fn bild_hochladen(s: &Testserver, b: &Browser, pfad: &str, feld: &str, bild: &[u8]) -> Antwort {
    let grenze = "----publisher-bild";
    let mut k: Vec<u8> = format!("--{grenze}\r\nContent-Disposition: form-data; name=\"{feld}\"; filename=\"bild.png\"\r\nContent-Type: image/png\r\n\r\n").into_bytes();
    k.extend_from_slice(bild);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    let mut r = Request::post(pfad).header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() { r = r.header(header::COOKIE, c); }
    s.anfrage(r.body(Body::from(k)).unwrap()).await
}

/// Ein Formular, so wie ein Browser es schickt (die Website hatte bis 0.29 ein Passwortfenster):
/// ohne den Kopf der eigenen Oberfläche.
fn formular(pfad: &str, koerper: &str) -> Request<Body> {
    Request::post(pfad)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(koerper.to_string()))
        .unwrap()
}

/// Eine Datei der erzeugten Website, roh über die Vorschau (eigene Herkunft).
async fn roh(s: &Testserver, pfad: &str) -> (StatusCode, Vec<u8>, axum::http::HeaderMap) {
    let r = s.vorschau.clone().oneshot(Request::get(pfad).body(Body::empty()).unwrap()).await.unwrap();
    let st = r.status();
    let k = r.headers().clone();
    let b = http_body_util::BodyExt::collect(r.into_body()).await.unwrap().to_bytes().to_vec();
    (st, b, k)
}

fn enthaelt(h: &[u8], nadel: &[u8]) -> bool { h.windows(nadel.len()).any(|w| w == nadel) }

fn oeffentliche_dateien(s: &Testserver) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(s.z.konfig.daten.join("oeffentlich")).map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

/// Ein Farbprofil, wie es aussieht (Kopf mit Länge, Farbraum RGB und Kennung `acsp`, keine
/// Tags), mit einer Zeichenfolge zum Wiederfinden: So eines geht in die öffentliche Kopie mit.
fn farbprofil() -> Vec<u8> {
    let mut p = vec![0u8; 132];
    p.extend_from_slice(b"FARBPROFIL-sRGB-Beispiel");
    let n = p.len() as u32;
    p[..4].copy_from_slice(&n.to_be_bytes());
    p[12..16].copy_from_slice(b"mntr");
    p[16..20].copy_from_slice(b"RGB ");
    p[20..24].copy_from_slice(b"XYZ ");
    p[36..40].copy_from_slice(b"acsp");
    p
}

/// Das minimale EXIF, das Publisher von einer Ausrichtung übrig lässt (hier 6): IFD0 mit genau
/// diesem einen Eintrag.
const NUR_AUSRICHTUNG_6: &[u8] = b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";

/// Ein JPEG mit allem, was ein Telefon mitschreibt: EXIF mit Kamera, GPS und Ausrichtung,
/// XMP, IPTC, Kommentar, ein Farbprofil und ein angehängtes zweites Bild.
fn foto_mit_metadaten() -> (Vec<u8>, image::RgbImage) {
    let bild = image::RgbImage::from_fn(16, 8, |x, y| image::Rgb([(x * 15) as u8, (y * 30) as u8, 128]));
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95).encode_image(&bild).unwrap();
    let segment = |marker: u8, inhalt: &[u8]| -> Vec<u8> {
        let mut s = vec![0xFF, marker];
        s.extend_from_slice(&((inhalt.len() + 2) as u16).to_be_bytes());
        s.extend_from_slice(inhalt);
        s
    };
    // EXIF (Big Endian): Make, Orientation 6, Verweis auf GPS-IFD mit Breite.
    let mut t = b"MM\0*\0\0\0\x08".to_vec();
    t.extend_from_slice(&3u16.to_be_bytes());
    t.extend_from_slice(&[0x01, 0x0F, 0, 2, 0, 0, 0, 16, 0, 0, 0, 50]);
    t.extend_from_slice(&[0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0]);
    t.extend_from_slice(&[0x88, 0x25, 0, 4, 0, 0, 0, 1, 0, 0, 0, 66]);
    t.extend_from_slice(&0u32.to_be_bytes());
    t.extend_from_slice(b"Beispielkamera\0\0");
    t.extend_from_slice(b"\0\x01\0\x02\0\x02\0\0\0\x02N\0\0\0\0\0\0\0GPS-48.137-11.575");
    let mut exif = b"Exif\0\0".to_vec();
    exif.extend_from_slice(&t);
    let mut mit = jpeg[..2].to_vec();
    mit.extend(segment(0xE1, &exif));
    mit.extend(segment(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta><exif:GPSLatitude>48,8.2N</exif:GPSLatitude></x:xmpmeta>"));
    mit.extend(segment(0xED, b"Photoshop 3.0\08BIM\x04\x04\0\0\0\0\0\x10IPTC-Alex-Beispiel"));
    mit.extend(segment(0xFE, b"Kommentar: aufgenommen bei Alex Beispiel"));
    let mut icc = b"ICC_PROFILE\0\x01\x01".to_vec();
    icc.extend(farbprofil());
    mit.extend(segment(0xE2, &icc));
    mit.extend_from_slice(&jpeg[2..]);
    mit.extend_from_slice(b"\xFF\xD8MPF-ANHANG-ZWEITES-BILD\xFF\xD9");
    (mit, bild)
}

// ------------------------------------------------------------ B-1/C-3: Dateien über Texte

/// Über Texte wird nur ein Bild öffentlich, als Datei ohne Metadaten (die Bytes des Originals,
/// nur ohne Metadaten); andere Dateien nie, auch nicht über alte Verweise in den Blöcken. Ab 0.9.0 ohne Bestätigung von Bildern: Die
/// Bibliothek ist ein gemeinsamer Bestand.
#[tokio::test]
async fn ueber_texte_werden_nur_bilder_oeffentlich() {
    let (s, mut alex) = eingerichtet().await;

    // In der Bibliothek liegen vertrauliche Dateien und ein Foto.
    let pdf = hochladen(&s, &alex, "vertraulich-intern.pdf", b"%PDF-1.4\nVERTRAULICH-INTERN Gehaltsliste\n%%EOF\n").await;
    let txt = hochladen(&s, &alex, "geheim-vertrag.txt", b"GEHEIM-VERTRAG zwischen Alex Beispiel und Kim Beispiel").await;
    let (foto_roh, foto_pixel) = foto_mit_metadaten();
    let foto = hochladen(&s, &alex, "urlaub.jpg", &foto_roh).await;
    let (sha_pdf, sha_txt, sha_foto) = (sha_von(&s, &pdf).await, sha_von(&s, &txt).await, sha_von(&s, &foto).await);

    // Ein Text verweist nie auf etwas anderes als ein Bild, unter keinem Schlüssel; eine unbekannte
    // Kennung ist 404.
    let a = s.befehl(&mut alex, "text_anlegen", json!({ "titel": "Harmloser Beitrag", "bloecke": [{ "art": "abbildung", "daten": { "medien": uuid::Uuid::new_v4() } }] })).await;
    assert_eq!(a.status, StatusCode::NOT_FOUND, "{}", a.text);
    for (datei, schluessel) in [(&pdf, "medien"), (&txt, "medien"), (&pdf, "bild"), (&txt, "bildId"), (&pdf, "medienId")] {
        let a = s.befehl(&mut alex, "text_anlegen", json!({ "titel": "Harmloser Beitrag", "bloecke": [{ "art": "abbildung", "daten": { schluessel: id(datei) } }] })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{schluessel}: {}", a.text);
    }
    // Ein Text bettet das Foto ein und wird vorgemerkt.
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Harmloser Beitrag", "bloecke": [
        { "art": "absatz", "text": "Ein harmloser Text." },
        { "art": "abbildung", "text": "Urlaub", "daten": { "medien": id(&foto) } }
    ] })).await;
    let tid = id(&t);
    // Wie ein Text aus 0.1.5: Verweise auf PDF und TXT stehen schon in den Blöcken.
    let mut bloecke = t["bloecke"].clone();
    bloecke.as_array_mut().unwrap().push(json!({ "id": "alt-pdf", "art": "abbildung", "text": "", "daten": { "medien": id(&pdf) } }));
    bloecke.as_array_mut().unwrap().push(json!({ "id": "alt-txt", "art": "bild_text", "text": "", "daten": { "bild": id(&txt) } }));
    sqlx::query("UPDATE texte SET bloecke = $2 WHERE id = $1").bind(uuid_von(&t)).bind(bloecke.to_string()).execute(&s.z.db).await.unwrap();
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": tid, "veroeffentlicht": true })).await;
    // Die alten Verweise lassen den Text bearbeitbar; ein neuer Verweis auf das PDF nicht.
    let neu = s.ok(&mut alex, "text_lesen", json!({ "id": tid })).await;
    let mut b2 = neu["bloecke"].clone();
    b2[0]["text"] = json!("Ein harmloser Text, überarbeitet.");
    let r2 = s.ok(&mut alex, "text_speichern", json!({ "id": tid, "revision": neu["revision"], "bloecke": b2 })).await["revision"].clone();
    // Ab 0.3.0 geht die neue Revision erst vorgemerkt auf die Website (docs/TEXTE.md).
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": tid, "veroeffentlicht": true, "revision": r2 })).await;

    // Vorab steht der Text unter den Änderungen; eine Bestätigung von Bildern gibt es nicht mehr.
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    let texte = v["aenderungen"].as_array().unwrap().iter().find(|a| a["art"] == "texte").unwrap();
    assert_eq!(texte["texte"][0]["titel"], "Harmloser Beitrag");
    assert!(v.get("medienOffen").is_none(), "{v}");
    assert!(oeffentliche_dateien(&s).is_empty(), "{:?}", oeffentliche_dateien(&s));

    // Veröffentlichen: nur das Bild, als Kopie ohne Metadaten; PDF und TXT nie.
    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(r["bericht"]["medien"], 1, "{r}");
    let warnungen = r["bericht"]["warnungen"].to_string();
    assert!(warnungen.contains("vertraulich-intern.pdf") && warnungen.contains("geheim-vertrag.txt") && warnungen.contains("kein Bild"), "{warnungen}");
    // (Die frühere Prüfung des Ereignisses entfällt: Das Protokoll hält nur Befehl und Ergebnis fest.)
    assert_eq!(gemeinsam::protokoll(&s, "website_veroeffentlichen").await.last().map(|e| e.1.clone()).as_deref(), Some("erfolgreich"));
    let dateien = oeffentliche_dateien(&s);
    assert_eq!(dateien.len(), 1, "{dateien:?}");
    let kopie = dateien[0].clone();
    assert_ne!(kopie, sha_foto, "eine eigene Datei ohne Metadaten, nicht das Original");
    // Weder die Website noch die Oberfläche liefert PDF, TXT oder das Original.
    for sha in [&sha_pdf, &sha_txt, &sha_foto] {
        for pfad in [format!("/medien/{sha}"), format!("/medien/{sha}.pdf"), format!("/medien/{sha}.jpg"), format!("/medien/{sha}.bin")] {
            assert_eq!(roh(&s, &pfad).await.0, StatusCode::NOT_FOUND, "{pfad}");
        }
        assert_eq!(s.get(&alex, &format!("/api/website/kopie/{sha}")).await.status, StatusCode::NOT_FOUND, "{sha}");
    }
    let aus = Ausgabe::lesen(&s).await;
    for sha in [&sha_pdf, &sha_txt, &sha_foto] {
        assert!(aus.web.keys().all(|p| !p.contains(sha.as_str())), "{sha}");
    }
    assert_eq!(aus.wo_ueberall(b"VERTRAULICH-INTERN"), None);
    assert_eq!(aus.wo_ueberall(b"GEHEIM-VERTRAG"), None);
    let h = s.website(&format!("/beitraege/{}", t["slug"].as_str().unwrap())).await.text;
    assert!(h.contains(&format!("/medien/{kopie}")) && !h.contains(&id(&pdf)) && !h.contains(&id(&txt)), "{h}");
    // Die Kopie in voller Größe heißt `medien/<sha>-<breite>.jpg`.
    let adresse = statisch::verweis(&h, &format!("/medien/{kopie}")).unwrap().to_string();
    assert!(adresse.ends_with(".jpg"), "{adresse}");
    let (st, oeffentlich, k) = roh(&s, &adresse).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(k[header::CONTENT_TYPE], "image/jpeg");
    // Zwischenspeichern regelt auf dem Webspace die `.htaccess`; die Vorschau speichert nichts.
    assert_eq!(k[header::CACHE_CONTROL], "no-store");
    assert_eq!(hex::encode(sha2::Sha256::digest(&oeffentlich)), kopie);
    // Dieselbe Kopie zeigt die Oberfläche (öffentliche Fassung, Kacheln).
    let ui = s.get(&alex, &format!("/api/website/kopie/{kopie}")).await;
    assert_eq!((ui.status, ui.koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, "image/jpeg"));
    for weg in [&b"Beispielkamera"[..], b"GPS", b"xmpmeta", b"Photoshop", b"IPTC", b"Kommentar", b"MPF-ANHANG", b"Alex"] {
        assert!(!enthaelt(&oeffentlich, weg), "{} steht noch in der öffentlichen Kopie", String::from_utf8_lossy(weg));
    }
    // Vom EXIF bleibt nur die Ausrichtung 6 (angezeigt 8 × 16, gedreht wird nichts); das
    // Farbprofil geht mit, das angehängte zweite Bild nicht.
    assert!(enthaelt(&oeffentlich, NUR_AUSRICHTUNG_6) && !enthaelt(&oeffentlich, b"<?php"));
    let mut profil = b"ICC_PROFILE\0\x01\x01".to_vec();
    profil.extend(farbprofil());
    assert!(enthaelt(&oeffentlich, &profil));
    assert!(oeffentlich.ends_with(&[0xFF, 0xD9]), "nichts hinter dem Bildende");
    let st: Value = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    let m = &st["medien"][id(&foto)];
    assert_eq!((m["breite"].as_u64(), m["hoehe"].as_u64()), (Some(8), Some(16)), "{m}");
    // Die Bilddaten sind Byte für Byte die des Originals: dieselben Pixel und, ab dem ersten Scan,
    // dieselben Bytes.
    let a = image::load_from_memory_with_format(&oeffentlich, image::ImageFormat::Jpeg).unwrap().to_rgb8();
    assert_eq!(a, image::load_from_memory(&foto_roh).unwrap().to_rgb8());
    assert_eq!(a.dimensions(), foto_pixel.dimensions());
    let scan = oeffentlich.windows(2).position(|w| w == [0xFF, 0xDA]).expect("Scan");
    assert!(enthaelt(&foto_roh, &oeffentlich[scan..]), "die Bilddaten des Originals");
    // Das Original in der privaten Ablage bleibt unverändert.
    assert_eq!(std::fs::read(s.z.konfig.daten.join("dateien").join(&sha_foto)).unwrap(), foto_roh);

    s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "linie" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
}

/// Der SHA-256 des Originals eines Mediums.
async fn sha_von(s: &Testserver, medium: &Value) -> String {
    sqlx::query_scalar("SELECT sha256 FROM medien WHERE id = $1").bind(uuid_von(medium)).fetch_one(&s.z.db).await.unwrap()
}

#[tokio::test]
async fn seiten_zeigen_nur_bilder() {
    let (s, mut alex) = eingerichtet().await;
    let pdf = hochladen(&s, &alex, "vertraulich-intern.pdf", b"%PDF-1.4\nVERTRAULICH\n%%EOF\n").await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    // Kein Baustein verlinkt Dateien zum Herunterladen; ein Verweis auf ein Nicht-Bild wird abgelehnt.
    for schluessel in ["medien", "bild", "bildId", "medienId"] {
        let a = s.befehl(&mut alex, "text_speichern", json!({ "id": ueber["id"], "revision": ueber["revision"], "bloecke": [{ "id": "x", "art": "absatz", "text": "x", "daten": { schluessel: id(&pdf) } }] })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{schluessel}: {}", a.text);
    }
    let a = s.befehl(&mut alex, "text_anlegen", json!({ "titel": "Download", "bloecke": [{ "id": "a", "art": "abbildung", "text": "", "daten": { "medien": id(&pdf) } }] })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY);
    // Eine Seite aus 0.1.5 mit einem solchen Verweis (von Hand als neue Revision): Die
    // Veröffentlichung lässt die Datei weg.
    let bloecke = json!([{ "id": "a", "art": "absatz", "text": "Hallo", "daten": { "medien": id(&pdf) } }]).to_string();
    sqlx::query("INSERT INTO text_revisionen (text_id, revision, titel, bloecke) SELECT id, revision + 1, titel, $2 FROM texte WHERE id = $1").bind(uuid_von(&ueber)).bind(&bloecke).execute(&s.z.db).await.unwrap();
    sqlx::query("UPDATE texte SET revision = revision + 1, bloecke = $2 WHERE id = $1").bind(uuid_von(&ueber)).bind(&bloecke).execute(&s.z.db).await.unwrap();
    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(r["bericht"]["medien"], 0);
    assert!(r["bericht"]["warnungen"].to_string().contains("kein Bild"), "{r}");
    assert!(oeffentliche_dateien(&s).is_empty());
    let h = s.website("/ueber-mich").await.text;
    assert!(!h.contains("/medien/"), "{h}");
    assert!(Ausgabe::lesen(&s).await.web.keys().all(|p| !p.starts_with("medien/")));
}

// ------------------------------------------------------------ Metadaten in PNG, WebP, GIF

fn png_chunk(art: &[u8], inhalt: &[u8]) -> Vec<u8> {
    let mut c = (inhalt.len() as u32).to_be_bytes().to_vec();
    c.extend_from_slice(art);
    c.extend_from_slice(inhalt);
    let mut crc = flate2::Crc::new();
    crc.update(art);
    crc.update(inhalt);
    c.extend_from_slice(&crc.sum().to_be_bytes());
    c
}

/// Ab 1.0.0 wieder wie bis 0.29: Publisher entfernt ganze Chunks und Erweiterungen, die Bytes
/// der Bilddaten bleiben (docs/SICHERHEIT.md 10). Text, EXIF, XMP, Zeit und Kommentar fehlen
/// in der Datei für die Website; das Farbprofil bleibt, die Ausrichtung als minimales EXIF.
#[test]
fn metadaten_in_png_webp_und_gif() {
    use publisher::medien::metadaten::fuer_die_website;
    // Das minimale EXIF, das Publisher für eine Ausrichtung schreibt: IFD0 mit dem einen Eintrag.
    let nur_ausrichtung = |v: u8| -> Vec<u8> { [&b"MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0"[..], &[v], b"\0\0\0\0\0\0"].concat() };
    // PNG mit Text, EXIF (Ausrichtung 8, Kamera), Zeit und privatem Chunk, dazu ein Farbprofil.
    let bild = image::RgbaImage::from_fn(4, 3, |x, y| image::Rgba([(x * 60) as u8, (y * 80) as u8, 7, 255]));
    let mut png = Vec::new();
    bild.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    let idat = png.windows(4).position(|w| w == b"IDAT").unwrap() - 4;
    let mut mit = png[..idat].to_vec();
    let mut profil = b"Profil\0\0".to_vec();
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(b"PROFILDATEN").unwrap();
    profil.extend(z.finish().unwrap());
    mit.extend(png_chunk(b"iCCP", &profil));
    mit.extend(png_chunk(b"tEXt", b"Author\0Alex Beispiel"));
    mit.extend(png_chunk(b"zTXt", b"Comment\0\0x"));
    mit.extend(png_chunk(b"iTXt", b"XML:com.adobe.xmp\0\0\0\0\0<x:xmpmeta>GPS</x:xmpmeta>"));
    mit.extend(png_chunk(b"tIME", b"\x07\xea\x0b\x04\x0c\0\0"));
    mit.extend(png_chunk(b"eXIf", b"MM\0*\0\0\0\x08\0\x02\x01\x12\0\x03\0\0\0\x01\0\x08\0\0\x01\x0f\0\x02\0\0\0\x04Cam\0\0\0\0\0"));
    mit.extend(png_chunk(b"prVt", b"Alex privat"));
    mit.extend_from_slice(&png[idat..]);
    let k = fuer_die_website("image/png", &mit).unwrap();
    assert_eq!(k.typ, "image/png");
    for weg in [&b"Alex"[..], b"zTXt", b"tEXt", b"iTXt", b"xmpmeta", b"tIME", b"Cam\0", b"prVt"] { assert!(!enthaelt(&k.daten, weg), "{}", String::from_utf8_lossy(weg)); }
    // Genau das Original ohne die Metadaten: Kopf, Farbprofil, Ausrichtung, dieselben Bilddaten.
    let erwartet = [&png[..idat], &png_chunk(b"iCCP", &profil), &png_chunk(b"eXIf", &nur_ausrichtung(8)), &png[idat..]].concat();
    assert_eq!(k.daten, erwartet);
    // Ausrichtung 8 (um 90 Grad gegen den Uhrzeigersinn anzeigen): 4 × 3 wird 3 × 4 angezeigt;
    // gedreht wird nichts, die Pixel sind die des Originals.
    assert_eq!((k.breite, k.hoehe), (3, 4));
    assert_eq!(image::load_from_memory(&k.daten).unwrap().to_rgba8(), bild);

    // WebP (erweitert) mit Farbprofil, EXIF und XMP: bleibt WebP.
    let mut webp_einfach = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut webp_einfach).encode(bild.as_raw(), 4, 3, image::ExtendedColorType::Rgba8).unwrap();
    let vp8l = &webp_einfach[12..];
    let chunk = |art: &[u8], inhalt: &[u8]| -> Vec<u8> {
        let mut c = art.to_vec();
        c.extend_from_slice(&(inhalt.len() as u32).to_le_bytes());
        c.extend_from_slice(inhalt);
        if inhalt.len() % 2 == 1 { c.push(0); }
        c
    };
    let riff = |koerper: Vec<u8>| -> Vec<u8> { [&b"RIFF"[..], &(koerper.len() as u32).to_le_bytes(), &koerper].concat() };
    // VP8X: ICC (0x20), Alpha (0x10), EXIF (0x08), XMP (0x04); Leinwand 4 × 3.
    let mut koerper = b"WEBP".to_vec();
    koerper.extend(chunk(b"VP8X", &[0x3C, 0, 0, 0, 3, 0, 0, 2, 0, 0]));
    koerper.extend(chunk(b"ICCP", b"PROFILDATEN"));
    koerper.extend_from_slice(vp8l);
    koerper.extend(chunk(b"EXIF", b"MM\0*\0\0\0\x08\0\x01\x01\x0f\0\x02\0\0\0\x04Cam\0\0\0\0\0"));
    koerper.extend(chunk(b"XMP ", b"<x:xmpmeta>GPS Alex</x:xmpmeta>"));
    let webp = riff(koerper);
    let k = fuer_die_website("image/webp", &webp).unwrap();
    assert_eq!((k.typ, k.breite, k.hoehe), ("image/webp", 4, 3));
    assert!(!enthaelt(&k.daten, b"Alex") && !enthaelt(&k.daten, b"EXIF") && !enthaelt(&k.daten, b"XMP ") && !enthaelt(&k.daten, b"Cam\0"));
    // Ohne EXIF und XMP auch in den Kennzeichen; Farbprofil und Bilddaten Byte für Byte.
    let erwartet = riff([&b"WEBP"[..], &chunk(b"VP8X", &[0x30, 0, 0, 0, 3, 0, 0, 2, 0, 0]), &chunk(b"ICCP", b"PROFILDATEN"), vp8l].concat());
    assert_eq!(k.daten, erwartet);
    assert_eq!(image::load_from_memory(&k.daten).unwrap().to_rgba8(), bild);

    // GIF mit Kommentar und XMP als Anwendungserweiterung; die Animation (NETSCAPE) bleibt.
    let mut gif = Vec::new();
    {
        let mut e = image::codecs::gif::GifEncoder::new(&mut gif);
        e.set_repeat(image::codecs::gif::Repeat::Infinite).unwrap();
        e.encode_frame(image::Frame::new(bild.clone())).unwrap();
    }
    let ende = gif.len() - 1;
    let mut mit = gif[..ende].to_vec();
    mit.extend_from_slice(b"\x21\xFE\x14Kommentar Alex B. 01\x00");
    mit.extend_from_slice(b"\x21\xFF\x0BXMP DataXMP\x0F<x:xmpmeta/>GPS\x00");
    mit.push(0x3B);
    let k = fuer_die_website("image/gif", &mit).unwrap();
    assert_eq!((k.typ, k.breite, k.hoehe), ("image/gif", 4, 3));
    assert!(!enthaelt(&k.daten, b"Alex") && !enthaelt(&k.daten, b"XMP DataXMP") && enthaelt(&k.daten, b"NETSCAPE2.0"));
    assert_eq!(k.daten, gif, "genau das GIF ohne die beiden Erweiterungen");

    // Kaputtes wird abgelehnt statt ungeprüft weitergegeben.
    assert!(fuer_die_website("image/jpeg", b"\xFF\xD8\xFF\xE1\x00").is_err());
    assert!(fuer_die_website("image/png", b"\x89PNG\r\n\x1a\n\0\0").is_err());
    assert!(fuer_die_website("application/pdf", b"%PDF").is_err());
}

// ------------------------------------------------------------ C-1: offene Weiterleitung

/// Ab 1.0.0 leitet keine Website-Adresse aus dem Programm weiter: Sprachvorsätze und das
/// Passwortfenster sind mit der statischen Website entfallen (docs/UMBAU.md E3, E11). Die Vorschau
/// liefert nur Dateien des Web-Ordners und leitet allein einen Ordner ohne Schrägstrich am Ende
/// weiter (wie `mod_dir`), auf denselben Pfad dieses Hosts. Die Herkunft der Werkstatt kennt
/// außerhalb von `/admin` und `/api` nur `/`.
#[tokio::test]
async fn keine_weiterleitung_zu_fremden_hosts() {
    let (s, mut alex) = eingerichtet().await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let pruefen = |a: &Antwort, pfad: &str| {
        if let Some(l) = a.koepfe.get(header::LOCATION) {
            let l = l.to_str().unwrap();
            assert!(l.starts_with('/') && !l.starts_with("//") && !l.contains('\\'), "{pfad} → {l}");
        }
        assert!(!a.text.contains("evil.example"), "{pfad}: {}", a.text);
    };
    let boese = ["//evil.example/pfad", "//evil.example", "/blog//evil.example", "///evil.example", "/blog/%5Cevil.example", "/%2F%2Fevil.example", "/%5C%5Cevil.example", "/blog/..%2F..%2Fevil.example", "/de//evil.example/pfad", "/en//evil.example/x"];
    for pfad in boese {
        let a = s.vorschau_get(pfad).await;
        assert_eq!(a.status, StatusCode::NOT_FOUND, "{pfad}");
        assert!(a.koepfe.get(header::LOCATION).is_none(), "{pfad}");
        pruefen(&a, pfad);
        // Auch die Werkstatt antwortet darauf ohne Weiterleitung.
        let a = s.get(&alex, pfad).await;
        assert!(a.koepfe.get(header::LOCATION).is_none(), "{pfad}");
        pruefen(&a, pfad);
    }
    // Ein Rückstrich direkt im Pfad (so schickt ihn ein Werkzeug, nicht der Browser).
    if let Ok(r) = Request::get("/blog\\evil.example").body(Body::empty()) {
        let a = s.vorschau_anfrage(r).await;
        assert_eq!(a.status, StatusCode::NOT_FOUND);
        pruefen(&a, "/blog\\evil.example");
    }
    // Die eine Weiterleitung bleibt lokal und behält die Abfrage.
    let a = s.vorschau_get("/blog?x=1").await;
    assert_eq!((a.status, a.koepfe[header::LOCATION].to_str().unwrap()), (StatusCode::MOVED_PERMANENTLY, "/blog/?x=1"));
    let a = s.get(&alex, "/").await;
    assert_eq!((a.status, a.koepfe[header::LOCATION].to_str().unwrap()), (StatusCode::FOUND, "/admin/"));
    // Formulare nimmt die Vorschau nicht an: 405, bevor ein Byte gelesen ist, und ohne Ziel.
    for pfad in ["//evil.example/x", "/blog/", "/"] {
        let a = s.vorschau_anfrage(formular(pfad, "passwort=x")).await;
        assert_eq!(a.status, StatusCode::METHOD_NOT_ALLOWED, "{pfad}");
        assert!(a.koepfe.get(header::LOCATION).is_none(), "{pfad}");
    }
    // Die `.htaccess` des Webspace leitet höchstens auf HTTPS desselben Hosts weiter.
    let htaccess = Ausgabe::lesen(&s).await.text(".htaccess").unwrap();
    for zeile in htaccess.lines().map(str::trim) {
        if zeile.starts_with("Redirect") { assert!(zeile.starts_with("RedirectMatch 404 "), "{zeile}"); }
        if zeile.starts_with("RewriteRule") { assert_eq!(zeile, "RewriteRule ^ https://%{HTTP_HOST}%{REQUEST_URI} [L,R=301]"); }
        if zeile.starts_with("ErrorDocument") { assert!(zeile.split_whitespace().nth(2).is_some_and(|z| z.starts_with('/') && !z.starts_with("//")), "{zeile}"); }
    }
}

// ------------------------------------------------------------ C-2: Dekompressionsbombe

/// Ein PNG mit 12 000 × 12 000 Graustufenpixeln, das nur rund 140 KB groß ist (lauter Nullen).
fn bombe() -> Vec<u8> {
    let mut idat = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    let zeile = vec![0u8; 12_001];
    for _ in 0..12_000 { idat.write_all(&zeile).unwrap(); }
    let idat = idat.finish().unwrap();
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&12_000u32.to_be_bytes());
    ihdr.extend_from_slice(&12_000u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 0, 0, 0, 0]);
    png.extend(png_chunk(b"IHDR", &ihdr));
    png.extend(png_chunk(b"IDAT", &idat));
    png.extend(png_chunk(b"IEND", b""));
    png
}

/// Spitzenwert des Arbeitsspeichers dieses Prozesses (VmHWM) in KB. Ohne weitere Bibliothek und
/// ohne `unsafe` nennt ihn nur Linux; unter macOS und Windows `None`.
#[cfg(target_os = "linux")]
fn spitze_kb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").expect("/proc/self/status");
    let wert = status.lines().find_map(|l| l.strip_prefix("VmHWM:")).expect("VmHWM in /proc/self/status");
    Some(wert.trim().trim_end_matches("kB").trim().parse().expect("VmHWM in KB"))
}

#[cfg(not(target_os = "linux"))]
fn spitze_kb() -> Option<u64> { None }

/// Läuft nur als eigener Prozess (`bildbombe_kostet_keinen_speicher` startet ihn): lädt die
/// Bombe als Favicon hoch, lässt sie für die Website bereinigen und meldet den Zuwachs des
/// Spitzenwerts. (Profilbilder gibt es ohne Konten nicht mehr.)
#[tokio::test]
async fn bildbombe_kind() {
    if std::env::var("PUBLISHER_BOMBE_KIND").is_err() { return; }
    let (s, alex) = eingerichtet().await;
    let b = bombe();
    assert!(b.len() < 400_000, "{}", b.len());
    let vorher = spitze_kb();
    let a = bild_hochladen(&s, &alex, "/api/website/favicon", "bild", &b).await;
    assert_eq!(a.status, StatusCode::PAYLOAD_TOO_LARGE, "{}", a.text);
    // Die Datei für die Website weist sie ebenso ab, am Kopf, ohne zu dekodieren.
    assert_eq!(publisher::medien::metadaten::fuer_die_website("image/png", &b).unwrap_err().code, "zu_gross");
    if let (Some(vorher), Some(nachher)) = (vorher, spitze_kb()) {
        println!("ZUWACHS_KB={}", nachher.saturating_sub(vorher));
    }
}

#[test]
fn bildbombe_kostet_keinen_speicher() {
    // Der volle Name des Kindtests: Ab 0.8.3 ist diese Datei ein Modul des Programms `alle` (TB-4).
    let kind = match module_path!().split_once("::") {
        Some((_, modul)) => format!("{modul}::bildbombe_kind"),
        None => "bildbombe_kind".to_string(),
    };
    let aus = std::process::Command::new(std::env::current_exe().unwrap())
        .args([kind.as_str(), "--exact", "--nocapture", "--test-threads=1"])
        .env("PUBLISHER_BOMBE_KIND", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&aus.stdout).into_owned() + &String::from_utf8_lossy(&aus.stderr);
    assert!(aus.status.success(), "{text}");
    // Der Kindtest lief wirklich (der Filter traf genau ihn) und wies die Bombe ab.
    assert!(text.contains("test result: ok. 1 passed"), "{text}");
    // Den Spitzenwert misst der Test nur unter Linux (`spitze_kb`); die Abweisung prüft er überall.
    if spitze_kb().is_none() {
        return;
    }
    let zuwachs: u64 = text.split("ZUWACHS_KB=").nth(1).and_then(|v| v.split_whitespace().next()).and_then(|v| v.parse().ok()).unwrap_or_else(|| panic!("{text}"));
    // 0.1.5 dekodierte das Bild ganz (144 MB Graustufen, dazu RGBA: fast 1 GB); jetzt bleibt es
    // beim Kopf.
    assert!(zuwachs < 64 * 1024, "Spitzenwert wuchs um {zuwachs} KB");
    println!("Zuwachs des Spitzenwerts beim Hochladen der Bombe: {zuwachs} KB");
}

// ------------------------------------------------------------ C-5: Host ohne Adresse

#[tokio::test]
async fn ohne_adresse_bestimmt_der_host_keine_links() {
    let (s, mut alex) = eingerichtet().await;
    s.ok(&mut alex, "website_grunddaten_setzen", json!({ "adresse": "" })).await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Hitze", "bloecke": [{ "art": "absatz", "text": "x" }] })).await;
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    // Die Grundadresse kommt nur aus den Grunddaten (eine Einstellung der Werkstatt dafür gibt es
    // nicht mehr), nie aus dem Host einer Anfrage: Die Dateien entstehen ohne Anfrage, und die
    // Vorschau liefert sie, wie sie sind.
    assert_eq!(t["slug"], "hitze");
    for pfad in ["/", "/blog/", "/feed.xml", "/robots.txt", "/sitemap.xml", "/beitraege/hitze/"] {
        let r = s.vorschau.clone().oneshot(Request::get(pfad).header(header::HOST, "evil.example").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(r.status(), StatusCode::OK, "{pfad}");
        let b = http_body_util::BodyExt::collect(r.into_body()).await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&b);
        assert!(!text.contains("evil.example"), "{pfad}: {text}");
        if pfad == "/feed.xml" { assert!(text.contains("href=\"/beitraege/hitze/\""), "{text}"); }
        if pfad == "/sitemap.xml" { assert!(!text.contains("<url>"), "{text}"); }
    }
}

// ------------------------------------------------------------ C-6: XML-ungültige Zeichen

fn xml_gueltig(s: &str) -> bool {
    s.chars().all(|c| matches!(c as u32, 0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF))
}

#[tokio::test]
async fn feed_bleibt_gueltiges_xml() {
    let (s, mut alex) = eingerichtet().await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Hitze\u{FFFE} in der \u{FFFF}Stadt", "beschreibung": "Anriss\u{FFFF}\u{0007}", "bloecke": [{ "art": "absatz", "text": "Text\u{FFFE} mit \u{0001}Zeichen" }] })).await;
    assert_eq!(t["titel"], "Hitze in der Stadt", "beim Speichern bereinigt");
    assert_eq!(t["beschreibung"], "Anriss");
    assert_eq!(t["bloecke"][0]["text"], "Text mit Zeichen");
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_grunddaten_setzen", json!({ "name": "Alex\u{FFFF} Beispiel" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    // Auch ein Stand aus 0.1.5 mit solchen Zeichen gibt gültiges XML.
    // Ab 0.3.0 liest die Website die vorgemerkte Revision (docs/TEXTE.md); Revisionen sind
    // unveränderlich, der alte Stand kommt deshalb als neue, vorgemerkte Revision.
    sqlx::query("INSERT INTO text_revisionen (text_id, revision, titel, beschreibung, bloecke) SELECT text_id, 2, 'Alt' || char(65535) || 'er Titel', beschreibung, bloecke FROM text_revisionen WHERE text_id = $1 AND revision = 1")
        .bind(uuid_von(&t))
        .execute(&s.z.db)
        .await
        .unwrap();
    sqlx::query("UPDATE texte SET revision = 2, website_revision = 2 WHERE id = $1").bind(uuid_von(&t)).execute(&s.z.db).await.unwrap();
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let f = s.website("/feed.xml").await.text;
    assert!(xml_gueltig(&f), "{f:?}");
    assert!(f.contains("<title>Alter Titel</title>") && f.contains("<title>Alex Beispiel</title>"), "{f}");
    assert!(xml_gueltig(&s.website("/sitemap.xml").await.text));
}

// ------------------------------------------------------------ C-7: Bidi und NFC

#[tokio::test]
async fn namen_ohne_bidi_und_in_einer_form() {
    let (s, mut alex) = eingerichtet().await;
    // Dateiname mit Richtungsumkehr: gespeichert ohne sie, die echte Endung bleibt sichtbar.
    let d = hochladen(&s, &alex, "rechnung\u{202E}fdp.exe", b"MZ-kein-PDF").await;
    assert_eq!(d["name"], "rechnungfdp.exe");
    let u = s.ok(&mut alex, "bibliothek_umbenennen", json!({ "id": id(&d), "name": "bericht\u{2066}\u{200B}.pdf\u{2069}" })).await;
    assert_eq!(u["name"], "bericht.pdf");
    // Ordner: NFC und NFD, Groß und klein, unsichtbare Zeichen sind derselbe Ordner.
    s.ok(&mut alex, "bibliothek_ordner_anlegen", json!({ "name": "Café" })).await;
    for doppelt in ["Cafe\u{0301}", "CAFÉ", "Ca\u{200B}fé"] {
        let a = s.befehl(&mut alex, "bibliothek_ordner_anlegen", json!({ "name": doppelt })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{doppelt:?}");
    }
    assert_eq!(s.befehl(&mut alex, "bibliothek_ordner_anlegen", json!({ "name": "\u{200B}\u{202E}" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    // Kategorien: dasselbe, und keine zwei teilen sich eine Adresse.
    let k = s.ok(&mut alex, "kategorie_anlegen", json!({ "name": "Cafe\u{0301}" })).await;
    assert_eq!(k["name"], "Café", "in NFC gespeichert");
    for doppelt in ["Café", "café", "Cafe", "Ca\u{FEFF}fé"] {
        let a = s.befehl(&mut alex, "kategorie_anlegen", json!({ "name": doppelt })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{doppelt:?}: {}", a.text);
    }
    assert_eq!(s.befehl(&mut alex, "kategorie_anlegen", json!({ "name": "\u{200B}" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    let k = s.ok(&mut alex, "kategorie_anlegen", json!({ "name": "Hitze\u{202E}" })).await;
    assert_eq!(k["name"], "Hitze");
    // (Anzeigenamen von Konten gibt es nicht mehr; ihr Teil dieses Nachweises entfällt.)
}

// ------------------------------------------------------------ C-10: Aufräumen

#[tokio::test]
async fn ablage_und_alte_veroeffentlichungen_werden_aufgeraeumt() {
    let (s, mut alex) = eingerichtet().await;
    let (foto, _) = foto_mit_metadaten();
    let bild = hochladen(&s, &alex, "foto.jpg", &foto).await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Mit Foto", "bloecke": [{ "art": "abbildung", "daten": { "medien": id(&bild) } }] })).await;
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let kopie = oeffentliche_dateien(&s);
    assert_eq!(kopie.len(), 1);
    let h = s.website(&format!("/beitraege/{}", t["slug"].as_str().unwrap())).await.text;
    let adresse = statisch::verweis(&h, &format!("/medien/{}", kopie[0])).unwrap().to_string();
    assert_eq!(roh(&s, &adresse).await.0, StatusCode::OK);
    // Zurückgezogen: Mit der nächsten Veröffentlichung ist die Datei auch aus der Ablage weg.
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": false })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(oeffentliche_dateien(&s).is_empty(), "{:?}", oeffentliche_dateien(&s));
    assert_eq!(roh(&s, &adresse).await.0, StatusCode::NOT_FOUND);
    assert!(Ausgabe::lesen(&s).await.web.keys().all(|p| !p.contains(kopie[0].as_str())));

    // Alte Veröffentlichungen: Nummern 1 bis 3 gibt es; dazu ältere mit Autornamen.
    let max: i64 = sqlx::query_scalar("SELECT MAX(nummer) FROM veroeffentlichungen").fetch_one(&s.z.db).await.unwrap();
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen WHERE nummer = $1").bind(max).fetch_one(&s.z.db).await.unwrap();
    sqlx::query("DELETE FROM veroeffentlichungen").execute(&s.z.db).await.unwrap();
    // 1: vor 400 Tagen, 2: vor 300, 3: vor 200, 4: vor 30, 5: vor 10, 6: heute.
    for (n, tage) in [(1i64, 400i64), (2, 300), (3, 200), (4, 30), (5, 10), (6, 0)] {
        sqlx::query("INSERT INTO veroeffentlichungen (nummer, erstellt, inhalt) VALUES ($1, strftime('%Y-%m-%dT%H:%M:%f000Z', 'now', '-' || $2 || ' days'), $3)")
            .bind(n)
            .bind(tage)
            .bind(&inhalt)
            .execute(&s.z.db)
            .await
            .unwrap();
    }
    let nummern = || async { sqlx::query_scalar::<_, i64>("SELECT nummer FROM veroeffentlichungen ORDER BY nummer").fetch_all(&s.z.db).await.unwrap() };
    // Die Aufbewahrung ist fest (90 Tage) und keine Einstellung. 90 Tage: gelöscht wird, was seit mehr als 90 Tagen nicht mehr die aktuelle ist (1, 2; 3
    // wurde vor 30 Tagen abgelöst); die aktuelle und die vorige bleiben immer.
    publisher::betrieb::hintergrund_runde(&s.z).await.unwrap();
    assert_eq!(nummern().await, vec![3, 4, 5, 6]);
    // Eine weitere Runde findet nichts mehr.
    let a = publisher::website::aufraeumen(&s.z).await.unwrap();
    assert_eq!(a.veroeffentlichungen, 0);
    assert_eq!(nummern().await, vec![3, 4, 5, 6]);
    // Neue Nummern steigen weiter.
    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(r["nummer"], 7);
}

// ------------------------------------------------------------ A-3/A-4: Seitenpasswörter

/// Ab 1.0.0 sind geschützte Seiten in der statischen Website verschlüsselt (docs/UMBAU.md, E12);
/// eine Bremse gegen Raten gibt es dort nicht, also hält nur die Rechnung: PBKDF2 mit 600 000
/// Runden und 12 Zeichen als Mindestlänge. Falsche Passwörter öffnen nichts, auch fast richtige;
/// das richtige öffnet nur seine Seite, und jede Seite hat ihren eigenen Schlüssel.
#[tokio::test]
async fn seitenpasswort_oeffnet_nur_seine_seite() {
    let (s, mut alex) = eingerichtet().await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    let kontakt = seite(&w, "/kontakt").clone();
    s.seite_aendern(&mut alex, json!({ "id": ueber["id"], "schutz": { "aktiv": true, "passwort": "seminar-2026" } })).await;
    s.seite_aendern(&mut alex, json!({ "id": kontakt["id"], "schutz": { "aktiv": true, "passwort": "kontakt-2026" } })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let aus = Ausgabe::lesen(&s).await;
    for falsch in ["falsch", "", "kontakt-2026", "seminar-2026 ", "SEMINAR-2026", "seminar-2027"] {
        assert!(aus.oeffnen("/ueber-mich", falsch).is_none(), "{falsch:?}");
    }
    let offen = aus.oeffnen("/ueber-mich", "seminar-2026").expect("das richtige Passwort öffnet die Seite");
    assert!(!offen.html.trim().is_empty());
    // Das Passwort gilt nur für diese Seite; die andere öffnet nur ihr eigenes.
    assert!(aus.oeffnen("/kontakt", "seminar-2026").is_none());
    let andere = aus.oeffnen("/kontakt", "kontakt-2026").expect("die andere Seite mit ihrem Passwort");
    assert_ne!(offen.html, andere.html);
    // Eigenes Salz je Seite: Wer eine Seite geknackt hat, rechnet für die nächste neu.
    let salz = |a: &str| { let h = aus.muss(a); let i = h.find("data-salz=\"").unwrap() + 11; h[i..i + h[i..].find('"').unwrap()].to_string() };
    assert_ne!(salz("/ueber-mich"), salz("/kontakt"));
}

// ------------------------------------------------------------ D-12: Schlüssel der Zugangs-Cookies

/// Ab 1.0.0 gibt es keine Zugangs-Cookies und damit keinen Schlüssel für sie (docs/UMBAU.md E11):
/// Das Passwort der ganzen Website prüft der Webspace über `publisher/.htpasswd`. Es steht nur als
/// bcrypt-Hash da, nie im Klartext; ein Schlüssel aus einer alten Datenbank liest niemand mehr,
/// und ein Cookie öffnet oder ändert nichts.
#[tokio::test]
async fn zugangsschluessel_nicht_in_der_datenbank() {
    let (s, mut alex) = eingerichtet().await;
    // Ein Schlüssel aus 0.1.5 in der Datenbank zählt nicht mehr.
    sqlx::query("INSERT INTO einstellungen (schluessel, wert) VALUES ('website.zugangsschluessel', '\"QUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUE\"')").execute(&s.z.db).await.unwrap();
    s.ok(&mut alex, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "ganz-geheim-26" })).await;
    let aus = Ausgabe::lesen(&s).await;
    let zeile = String::from_utf8(aus.publisher[".htpasswd"].clone()).unwrap();
    let (name, hash) = zeile.trim_end().split_once(':').unwrap();
    assert_eq!(name, "gast");
    assert!(hash.starts_with("$2y$12$") || hash.starts_with("$2b$12$"), "bcrypt mit Kosten 12: {hash}");
    assert!(bcrypt::verify("ganz-geheim-26", hash).unwrap());
    assert!(!bcrypt::verify("ganz-geheim-27", hash).unwrap());
    // Weder Passwort noch alter Schlüssel stehen in der Website oder neben ihr.
    for nadel in [&b"ganz-geheim-26"[..], b"QUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUE"] {
        assert_eq!(aus.wo_ueberall(nadel), None, "{}", String::from_utf8_lossy(nadel));
    }
    assert!(!s.z.konfig.daten.join("schluessel").exists());
    // Die Vorschau setzt kein Cookie und liest keins: Mit oder ohne Cookie dieselbe Seite.
    let ohne = s.vorschau_get("/").await;
    assert!(ohne.set_cookie.is_empty() && ohne.status == StatusCode::OK);
    let mit = s.vorschau_anfrage(Request::get("/").header(header::COOKIE, "publisher_zugang_website=99999999999.00").body(Body::empty()).unwrap()).await;
    assert_eq!((mit.status, &mit.text), (StatusCode::OK, &ohne.text));
    assert!(mit.set_cookie.is_empty());
    // Ein neues Passwort ersetzt den Hash; der alte gilt nicht mehr.
    s.ok(&mut alex, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "noch-geheimer" })).await;
    let neu = String::from_utf8(Ausgabe::lesen(&s).await.publisher[".htpasswd"].clone()).unwrap();
    let neu_hash = neu.trim_end().split_once(':').unwrap().1.to_string();
    assert!(bcrypt::verify("noch-geheimer", &neu_hash).unwrap() && !bcrypt::verify("ganz-geheim-26", &neu_hash).unwrap());
}
