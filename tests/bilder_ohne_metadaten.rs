//! Bilder ohne Metadaten (ab 1.0.0, docs/SICHERHEIT.md 10): Publisher erzeugt keine Bilder. Auf
//! den Webspace geht die Datei des Betreibers, aus der nur Metadaten entfernt sind; die Bilddaten
//! bleiben Byte für Byte, Art und Endung die des Originals, eine Animation bleibt eine, die
//! Ausrichtung bleibt als minimales EXIF. Ein Bild, das `<?php` in Metadaten, Kommentaren oder
//! hinter dem Bildende trägt, kommt ohne es auf den Webspace, in jeder Art (JPEG, PNG, WebP, GIF).
//! Die Vorschau des Entwurfs zeigt dieselben Bytes. Ein Bild mit PHP an einer Stelle, die bliebe
//! (Farbprofil), oder über den Grenzen fehlt mit einer Warnung, die das Bild nennt.

use crate::gemeinsam::{self, beispiel, statisch, Browser, Testserver};
use axum::http::{header, StatusCode};
use serde_json::{json, Value};

/// Was in den Bildern steckt und nie auf den Webspace darf.
const PHP: &[u8] = b"<?php phpinfo(); ?>";

fn enthaelt(h: &[u8], nadel: &[u8]) -> bool { statisch::enthaelt(h, nadel) }

fn segment(marke: u8, inhalt: &[u8]) -> Vec<u8> {
    let mut s = vec![0xFF, marke];
    s.extend_from_slice(&u16::try_from(inhalt.len() + 2).unwrap().to_be_bytes());
    s.extend_from_slice(inhalt);
    s
}

/// Ein Bild für die Tests: das Original, wie es hochgeladen wird, und die Datei, die auf den
/// Webspace gehört (dasselbe ohne Metadaten), mit Art und angezeigten Abmessungen.
struct Fall {
    name: &'static str,
    original: Vec<u8>,
    erwartet: Vec<u8>,
    typ: &'static str,
    endung: &'static str,
    masse: (u32, u32),
}

/// Ein JPEG mit `<?php` im Kommentar (COM), in XMP (APP1), in APP13 und hinter dem Bildende (EOI).
/// Ohne Metadaten ist es wieder genau das JPEG, wie der Kodierer es schrieb.
fn jpeg_mit_php() -> Fall {
    let roh = beispiel::jpeg(640, 400, [120, 90, 60], [240, 230, 210], 3);
    let mut aus = roh[..2].to_vec();
    aus.extend(segment(0xFE, PHP));
    let mut xmp = b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta>".to_vec();
    xmp.extend_from_slice(PHP);
    xmp.extend_from_slice(b"</x:xmpmeta>");
    aus.extend(segment(0xE1, &xmp));
    let mut iptc = b"Photoshop 3.0\0".to_vec();
    iptc.extend_from_slice(PHP);
    aus.extend(segment(0xED, &iptc));
    aus.extend_from_slice(&roh[2..]);
    aus.extend_from_slice(PHP);
    Fall { name: "Werkbank.jpg", original: aus, erwartet: roh, typ: "image/jpeg", endung: "jpg", masse: (640, 400) }
}

/// Ein Foto wie vom Telefon: EXIF mit Kamera und Ausrichtung 6 (um 90 Grad gedreht anzuzeigen).
/// Auf den Webspace gehört es mit einem EXIF, das nur noch die Ausrichtung nennt, gleich hinter
/// JFIF; angezeigt wird es hochkant.
fn jpeg_gedreht() -> Fall {
    let roh = beispiel::jpeg(640, 400, [30, 90, 160], [250, 240, 220], 4);
    // IFD0 mit Hersteller (ASCII, außerhalb) und Ausrichtung.
    let mut tiff = b"II*\0\x08\0\0\0".to_vec();
    tiff.extend_from_slice(&2u16.to_le_bytes());
    tiff.extend_from_slice(&[0x0F, 0x01, 2, 0, 16, 0, 0, 0, 38, 0, 0, 0]);
    tiff.extend_from_slice(&[0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0]);
    tiff.extend_from_slice(&0u32.to_le_bytes());
    tiff.extend_from_slice(b"Kamera Beispiel\0");
    let mut exif = b"Exif\0\0".to_vec();
    exif.extend_from_slice(&tiff);
    let mut aus = roh[..2].to_vec();
    aus.extend(segment(0xE1, &exif));
    aus.extend_from_slice(&roh[2..]);
    // JFIF steht vorn; danach das minimale EXIF (big-endian, ein Eintrag).
    assert_eq!(&roh[2..4], [0xFF, 0xE0], "JFIF zuerst");
    let jfif = 4 + usize::from(u16::from_be_bytes([roh[4], roh[5]]));
    let mut minimal = b"Exif\0\0MM\0*\0\0\0\x08".to_vec();
    minimal.extend_from_slice(&[0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0]);
    let erwartet = [&roh[..jfif], &segment(0xE1, &minimal), &roh[jfif..]].concat();
    Fall { name: "Hof.jpg", original: aus, erwartet, typ: "image/jpeg", endung: "jpg", masse: (400, 640) }
}

fn png_chunk(art: &[u8], inhalt: &[u8]) -> Vec<u8> {
    let mut c = u32::try_from(inhalt.len()).unwrap().to_be_bytes().to_vec();
    c.extend_from_slice(art);
    c.extend_from_slice(inhalt);
    let mut crc = flate2::Crc::new();
    crc.update(art);
    crc.update(inhalt);
    c.extend_from_slice(&crc.sum().to_be_bytes());
    c
}

/// Ein PNG mit `<?php` in einem Text-Chunk (tEXt) gleich nach IHDR und hinter IEND.
fn png_mit_php() -> Fall {
    let roh = beispiel::png(480, 320, [60, 90, 120], [230, 235, 240], 5);
    let ende_ihdr = 8 + 4 + 4 + 13 + 4;
    let mut text = b"Comment\0".to_vec();
    text.extend_from_slice(PHP);
    let mut aus = roh[..ende_ihdr].to_vec();
    aus.extend(png_chunk(b"tEXt", &text));
    aus.extend_from_slice(&roh[ende_ihdr..]);
    aus.extend_from_slice(PHP);
    Fall { name: "Plan.png", original: aus, erwartet: roh, typ: "image/png", endung: "png", masse: (480, 320) }
}

/// Ein erweitertes WebP (verlustfrei, mit oder ohne Transparenz) mit `<?php` in EXIF und XMP und
/// hinter dem RIFF-Container. Ohne Metadaten bleiben VP8X (ohne die Kennzeichen für EXIF und XMP)
/// und die Bilddaten.
fn webp_mit_php(name: &'static str, durchsichtig: bool) -> Fall {
    let (b, h) = (300u32, 200u32);
    let bild = image::RgbaImage::from_fn(b, h, |x, y| {
        let a = if durchsichtig && x < 40 { 0 } else { 255 };
        image::Rgba([(x % 200) as u8 + 30, (y % 150) as u8 + 50, 90, a])
    });
    let mut einfach = Vec::new();
    let (art, pixel) = if durchsichtig {
        (image::ExtendedColorType::Rgba8, bild.into_raw())
    } else {
        (image::ExtendedColorType::Rgb8, image::DynamicImage::ImageRgba8(bild).to_rgb8().into_raw())
    };
    image::codecs::webp::WebPEncoder::new_lossless(&mut einfach).encode(&pixel, b, h, art).unwrap();
    let chunk = |art: &[u8], inhalt: &[u8]| -> Vec<u8> {
        let mut c = art.to_vec();
        c.extend_from_slice(&u32::try_from(inhalt.len()).unwrap().to_le_bytes());
        c.extend_from_slice(inhalt);
        if inhalt.len() % 2 == 1 { c.push(0); }
        c
    };
    let riff = |koerper: &[u8]| -> Vec<u8> { [&b"RIFF"[..], &u32::try_from(koerper.len()).unwrap().to_le_bytes(), koerper].concat() };
    // VP8X: EXIF (0x08), XMP (0x04), Transparenz (0x10); Leinwand b × h.
    let vp8x = |kennzeichen: u8| -> Vec<u8> {
        let mut v = vec![kennzeichen | if durchsichtig { 0x10 } else { 0 }, 0, 0, 0];
        v.extend_from_slice(&(b - 1).to_le_bytes()[..3]);
        v.extend_from_slice(&(h - 1).to_le_bytes()[..3]);
        v
    };
    let mut koerper = b"WEBP".to_vec();
    koerper.extend(chunk(b"VP8X", &vp8x(0x0C)));
    koerper.extend_from_slice(&einfach[12..]);
    let mut exif = b"MM\0*\0\0\0\x08\0\0\0\0\0\0".to_vec();
    exif.extend_from_slice(PHP);
    koerper.extend(chunk(b"EXIF", &exif));
    koerper.extend(chunk(b"XMP ", PHP));
    let mut aus = riff(&koerper);
    aus.extend_from_slice(PHP);
    let erwartet = riff(&[&b"WEBP"[..], &chunk(b"VP8X", &vp8x(0)), &einfach[12..]].concat());
    Fall { name, original: aus, erwartet, typ: "image/webp", endung: "webp", masse: (b, h) }
}

/// Ein GIF mit zwei Einzelbildern, Wiederholung, `<?php` in einer Kommentar-Erweiterung und
/// hinter dem Ende.
fn gif_mit_php() -> Fall {
    let mut aus = Vec::new();
    {
        let mut e = image::codecs::gif::GifEncoder::new(&mut aus);
        e.set_repeat(image::codecs::gif::Repeat::Infinite).unwrap();
        for farbe in [[200, 60, 40, 255], [40, 60, 200, 255]] {
            let bild = image::RgbaImage::from_fn(60, 40, |x, _| if x < 30 { image::Rgba(farbe) } else { image::Rgba([250, 250, 240, 255]) });
            e.encode_frame(image::Frame::from_parts(bild, 0, 0, image::Delay::from_numer_denom_ms(200, 1))).unwrap();
        }
    }
    let ende = aus.len() - 1;
    let mut mit = aus[..ende].to_vec();
    mit.extend_from_slice(&[0x21, 0xFE, u8::try_from(PHP.len()).unwrap()]);
    mit.extend_from_slice(PHP);
    mit.extend_from_slice(&[0, 0x3B]);
    mit.extend_from_slice(PHP);
    Fall { name: "Funke.gif", original: mit, erwartet: aus, typ: "image/gif", endung: "gif", masse: (60, 40) }
}

/// Ein animiertes PNG (APNG): acTL und fcTL vor den Bilddaten. Es trägt keine Metadaten und bleibt
/// Byte für Byte, die Animation eingeschlossen.
fn apng() -> Fall {
    let roh = beispiel::png(40, 40, [10, 20, 30], [200, 210, 220], 7);
    let idat = roh.windows(4).position(|w| w == b"IDAT").unwrap() - 4;
    let mut aus = roh[..idat].to_vec();
    aus.extend(png_chunk(b"acTL", &[0, 0, 0, 1, 0, 0, 0, 0]));
    let mut fctl = 0u32.to_be_bytes().to_vec();
    for v in [40u32, 40, 0, 0] { fctl.extend_from_slice(&v.to_be_bytes()); }
    fctl.extend_from_slice(&[0, 1, 0, 10, 0, 0]);
    aus.extend(png_chunk(b"fcTL", &fctl));
    aus.extend_from_slice(&roh[idat..]);
    Fall { name: "Tanz.png", original: aus.clone(), erwartet: aus, typ: "image/png", endung: "png", masse: (40, 40) }
}

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: &[u8]) -> String {
    let a = beispiel::mehrteilig(s, b, "/api/medien", &[("datei", name, inhalt)]).await;
    assert_eq!(a.status, StatusCode::OK, "{name}: {}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

async fn original_von(s: &Testserver, id: &str) -> String {
    sqlx::query_scalar("SELECT sha256 FROM medien WHERE id = $1").bind(uuid::Uuid::parse_str(id).unwrap()).fetch_one(&s.z.db).await.unwrap()
}

/// Die neueste Veröffentlichung (Stand) aus der Datenbank.
async fn stand(s: &Testserver) -> Value {
    sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap()
}

/// Bytes einer Antwort der Vorschau (eigene Herkunft), mit Status und Köpfen.
async fn roh(s: &Testserver, pfad: &str) -> (StatusCode, Vec<u8>, axum::http::HeaderMap) {
    use tower::ServiceExt;
    let r = s.vorschau.clone().oneshot(axum::http::Request::get(pfad).body(axum::body::Body::empty()).unwrap()).await.unwrap();
    let st = r.status();
    let k = r.headers().clone();
    let b = http_body_util::BodyExt::collect(r.into_body()).await.unwrap().to_bytes().to_vec();
    (st, b, k)
}

/// Bytes einer Antwort der Werkstatt (etwa der Vorschau der Bibliothek), mit Status und Köpfen.
async fn roh_werkstatt(s: &Testserver, pfad: &str) -> (StatusCode, Vec<u8>, axum::http::HeaderMap) {
    use tower::ServiceExt;
    let r = s.app.clone().oneshot(axum::http::Request::get(pfad).body(axum::body::Body::empty()).unwrap()).await.unwrap();
    let st = r.status();
    let k = r.headers().clone();
    let b = http_body_util::BodyExt::collect(r.into_body()).await.unwrap().to_bytes().to_vec();
    (st, b, k)
}

/// Welche Art die Bytes haben (am Anfang erkannt).
fn art_von(daten: &[u8]) -> &'static str {
    if daten.starts_with(&[0xFF, 0xD8, 0xFF]) { "image/jpeg" }
    else if daten.starts_with(b"\x89PNG\r\n\x1a\n") { "image/png" }
    else if daten.starts_with(b"GIF89a") || daten.starts_with(b"GIF87a") { "image/gif" }
    else if daten.starts_with(b"RIFF") && daten.get(8..12) == Some(b"WEBP") { "image/webp" }
    else { "?" }
}

#[tokio::test]
async fn bilder_kommen_ohne_metadaten_auf_den_webspace() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Notizen aus einer kleinen Werkstatt.").await;
    let faelle = [jpeg_mit_php(), jpeg_gedreht(), png_mit_php(), webp_mit_php("Fenster.webp", false), webp_mit_php("Glas.webp", true), gif_mit_php(), apng()];
    let mut ids = Vec::new();
    for f in &faelle {
        // Die Erwartung ist selbst ein Bild ohne PHP und ohne Kamera.
        assert!(!enthaelt(&f.erwartet, b"<?php") && !enthaelt(&f.erwartet, b"Kamera"), "{}", f.name);
        // Bis auf das APNG trägt jedes Original Metadaten.
        assert_eq!(f.original == f.erwartet, f.name == "Tanz.png", "{}", f.name);
        ids.push(hochladen(&s, &b, f.name, &f.original).await);
    }
    let galerie: Vec<Value> = ids.iter().zip(&faelle).map(|(id, f)| json!({ "medien": id, "alt": f.name })).collect();
    s.seite_anlegen(&mut b, json!({ "titel": "Galerie", "slug": "galerie", "navigation": "keine", "bloecke": [
        { "id": "g-text", "art": "text", "daten": { "titel": "Galerie", "text": "Bilder aus der Werkstatt." } },
        { "id": "g-bild", "art": "abbildung", "daten": { "medien": ids[3], "text": "Ein Fenster.", "alt": "Fenster" } },
        { "id": "g-galerie", "art": "galerie", "daten": { "spalten": 2, "bilder": galerie } }
    ] })).await;
    let v = s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(v["bericht"]["warnungen"], json!([]), "{v}");
    assert_eq!(v["bericht"]["medien"], faelle.len(), "{v}");

    // Kein `<?php` (in keiner Schreibweise) und kein `<?=` in irgendeiner Datei der Ausgabe
    // (außer dem Briefkasten, der ein Skript ist). Nur `<?` zu suchen, ginge nicht: Zwei Bytes
    // kommen in gepackten Bilddaten zufällig vor.
    let aus = statisch::Ausgabe::lesen(&s).await;
    let mut bilddateien = 0;
    for (p, inhalt) in aus.web.iter().chain(aus.publisher.iter()) {
        if p == "briefkasten.php" { continue; }
        assert!(!enthaelt(&inhalt.to_ascii_lowercase(), b"<?php") && !enthaelt(inhalt, b"<?="), "{p} enthält PHP");
        if p.starts_with("medien/") { bilddateien += 1; }
    }
    assert!(bilddateien >= faelle.len(), "{bilddateien}");

    // Je Bild: genau die erwartete Datei (das Original ohne Metadaten), unter dem Hash ihrer Bytes,
    // mit Art, Endung und Abmessungen des Originals; der Webspace liefert den passenden Medientyp,
    // die Seite nennt Maße und kein `srcset`.
    let st = stand(&s).await;
    let html = aus.muss("/galerie/");
    assert!(!html.contains("srcset") && !html.contains(" sizes=\""), "{html}");
    let entwurf = s.entwurf("/galerie").await.text;
    for (id, f) in ids.iter().zip(&faelle) {
        let m = &st["medien"][id.as_str()];
        let (breite, hoehe) = f.masse;
        assert_eq!((m["typ"].as_str(), m["breite"].as_u64(), m["hoehe"].as_u64()), (Some(f.typ), Some(u64::from(breite)), Some(u64::from(hoehe))), "{}: {m}", f.name);
        assert!(m.get("varianten").is_none(), "{}: {m}", f.name);
        let sha = m["sha256"].as_str().unwrap();
        use sha2::Digest;
        assert_eq!(sha, hex::encode(sha2::Sha256::digest(&f.erwartet)), "{}: der Hash der Datei ohne Metadaten", f.name);
        let datei = format!("medien/{sha}-{breite}.{}", f.endung);
        let kopie = aus.web.get(&datei).unwrap_or_else(|| panic!("{}: {datei} fehlt; da sind {:?}", f.name, aus.web.keys().filter(|p| p.starts_with("medien/")).collect::<Vec<_>>()));
        assert!(*kopie == f.erwartet, "{}: nicht Byte für Byte das Original ohne Metadaten", f.name);
        assert_eq!(art_von(kopie), f.typ, "{}", f.name);
        assert_eq!(aus.web.keys().filter(|p| p.starts_with(&format!("medien/{sha}"))).count(), 1, "{}: eine Datei je Bild", f.name);
        assert!(html.contains(&format!("src=\"/{datei}\" width=\"{breite}\" height=\"{hoehe}\"")), "{}: {datei} nicht in der Seite: {html}", f.name);
        let a = s.website(&format!("/{datei}")).await;
        assert_eq!((a.status, a.koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, f.typ), "{}", f.name);

        // Die Vorschau des Entwurfs nennt das Bild nach dem Original und liefert dieselben Bytes,
        // mit demselben Medientyp; unter einer anderen Endung gibt es nichts.
        // (Ohne Metadaten ist die öffentliche Datei das Original selbst, mit seinem Hash.)
        let original = original_von(&s, id).await;
        assert_eq!(original == sha, f.original == f.erwartet, "{}", f.name);
        let adresse = format!("/_entwurf/medien/{original}-{breite}.{}", f.endung);
        assert!(entwurf.contains(&format!("src=\"{adresse}\" width=\"{breite}\" height=\"{hoehe}\"")), "{}: {adresse} nicht im Entwurf: {entwurf}", f.name);
        let (status, bytes, koepfe) = roh(&s, &adresse).await;
        assert_eq!((status, koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, f.typ), "{}", f.name);
        assert!(bytes == *kopie, "{}: die Vorschau zeigt andere Bytes als die Website", f.name);
        let falsch = if f.endung == "png" { "jpg" } else { "png" };
        assert_eq!(roh(&s, &format!("/_entwurf/medien/{original}-{breite}.{falsch}")).await.0, StatusCode::NOT_FOUND, "{}", f.name);

        // Die Bibliothek zeigt dieselbe Datei (die Werkstatt verkleinert sie mit CSS).
        let (status, bytes, koepfe) = roh_werkstatt(&s, &format!("/api/medien/{id}/vorschau")).await;
        assert_eq!((status, koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, f.typ), "{}", f.name);
        assert!(bytes == *kopie, "{}: die Bibliothek zeigt andere Bytes", f.name);
    }
    // Die Animationen bleiben: zwei Einzelbilder im GIF, acTL im APNG.
    use image::AnimationDecoder;
    let funke = st["medien"][ids[5].as_str()]["sha256"].as_str().unwrap();
    let gif = aus.web[&format!("medien/{funke}-60.gif")].clone();
    assert_eq!(image::codecs::gif::GifDecoder::new(std::io::Cursor::new(gif)).unwrap().into_frames().count(), 2);
    let tanz = st["medien"][ids[6].as_str()]["sha256"].as_str().unwrap();
    assert!(enthaelt(&aus.web[&format!("medien/{tanz}-40.png")], b"acTL"));
    // Das gedrehte Foto trägt nur noch die Ausrichtung.
    let hof = st["medien"][ids[1].as_str()]["sha256"].as_str().unwrap();
    let hof = &aus.web[&format!("medien/{hof}-400.jpg")];
    assert!(enthaelt(hof, b"Exif\0\0MM") && !enthaelt(hof, b"Kamera Beispiel"));
}

/// Ein JPEG mit PHP im Farbprofil (ICC), das auf die Website ginge, und ein PNG über den Grenzen
/// (12 001 Pixel breit) fehlen in der Veröffentlichung, im Entwurf und in der Bibliothek; die
/// Warnung nennt jedes Bild und sagt, warum. Das Bild daneben erscheint.
#[tokio::test]
async fn bild_mit_php_im_farbprofil_oder_zu_gross_fehlt_mit_warnung() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Notizen aus einer kleinen Werkstatt.").await;
    let roh = beispiel::jpeg(200, 100, [1, 2, 3], [200, 100, 50], 9);
    let mut profil = b"ICC_PROFILE\0\x01\x01".to_vec();
    profil.extend_from_slice(PHP);
    let mut php = roh[..2].to_vec();
    php.extend(segment(0xE2, &profil));
    php.extend_from_slice(&roh[2..]);
    let mut breit = Vec::new();
    image::GrayImage::new(12_001, 1).write_to(&mut std::io::Cursor::new(&mut breit), image::ImageFormat::Png).unwrap();
    let profilbild = hochladen(&s, &b, "Profil.jpg", &php).await;
    let streifen = hochladen(&s, &b, "Streifen.png", &breit).await;
    let plan = hochladen(&s, &b, "Plan.png", &beispiel::png(200, 100, [1, 2, 3], [200, 100, 50], 9)).await;
    s.seite_anlegen(&mut b, json!({ "titel": "Galerie", "slug": "galerie", "navigation": "keine", "bloecke": [
        { "id": "g-galerie", "art": "galerie", "daten": { "spalten": 2, "bilder": [{ "medien": profilbild, "alt": "Profil" }, { "medien": streifen, "alt": "Streifen" }, { "medien": plan, "alt": "Plan" }] } }
    ] })).await;
    let v = s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(v["bericht"]["medien"], 1, "{v}");
    let w: Vec<&str> = v["bericht"]["warnungen"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
    assert_eq!(w.len(), 2, "{v}");
    let zu = |name: &str| w.iter().find(|x| x.starts_with(&format!("Das Bild „{name}“ fehlt in der Veröffentlichung."))).unwrap_or_else(|| panic!("keine Warnung zu {name}: {w:?}"));
    assert!(zu("Profil.jpg").contains("PHP-Code"), "{w:?}");
    assert!(zu("Streifen.png").contains("12000 Pixel je Seite"), "{w:?}");
    let st = stand(&s).await;
    assert!(st["medien"].get(profilbild.as_str()).is_none() && st["medien"].get(streifen.as_str()).is_none() && st["medien"].get(plan.as_str()).is_some(), "{st}");
    let aus = statisch::Ausgabe::lesen(&s).await;
    let html = aus.muss("/galerie/");
    assert!(html.contains("alt=\"Plan\"") && !html.contains("alt=\"Profil\"") && !html.contains("alt=\"Streifen\""), "{html}");
    assert_eq!(aus.web.keys().filter(|p| p.starts_with("medien/")).count(), 1, "nur der Plan");
    for (p, inhalt) in &aus.web {
        if p != "briefkasten.php" { assert!(!enthaelt(inhalt, b"<?php"), "{p}"); }
    }
    let entwurf = s.entwurf("/galerie").await.text;
    for id in [&profilbild, &streifen] {
        let original = original_von(&s, id).await;
        assert!(!entwurf.contains(&original), "{entwurf}");
        // Die Bibliothek zeigt das Bild nicht (die Werkstatt zeigt an seiner Stelle ein Symbol).
        let (status, bytes, _) = roh_werkstatt(&s, &format!("/api/medien/{id}/vorschau")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{}", String::from_utf8_lossy(&bytes));
        assert!(!enthaelt(&bytes, b"<?php"));
    }
    assert!(entwurf.contains("alt=\"Plan\"") && !entwurf.contains("alt=\"Profil\"") && !entwurf.contains("alt=\"Streifen\""), "{entwurf}");
}
