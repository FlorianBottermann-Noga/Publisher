//! Nachweise für 0.1.7, Bereich Bilder und neue Inhaltsblöcke: Jeder Test greift direkt über
//! Befehle und Routen an (an der Oberfläche vorbei) und zeigt, dass Positivliste, CSP je Seite,
//! Zwei-Klick-Lösung, Bilder ohne Metadaten, Bildausschnitt und der Schutz der Befehle durch
//! den Kopf der Oberfläche halten. Die Website prüfen sie ab 1.0.0 statisch (Vorschau und `statisch::Ausgabe`).

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::statisch::{self, Ausgabe};
use gemeinsam::{Browser, Testserver};
use serde_json::{json, Value};

// ------------------------------------------------------------ Hilfen

async fn eingerichtet() -> (Testserver, Browser) {
    gemeinsam::eingerichtet("Alex Beispiel", "Texte über Stadtklima.").await
}

fn id(v: &Value) -> String { v["id"].as_str().expect("id").to_string() }

fn kennung(v: &Value) -> uuid::Uuid { uuid::Uuid::parse_str(&id(v)).expect("Kennung") }

/// Ein Befehl ohne den Kopf `X-Publisher-Api`, wie ihn ein fremdes Formular schicken könnte.
async fn ohne_api_kopf(s: &Testserver, name: &str, argumente: Value) -> gemeinsam::Antwort {
    let r = Request::post("/api/befehl")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "name": name, "argumente": argumente }).to_string()))
        .unwrap();
    s.anfrage(r).await
}

/// Der Inhalt der neuesten Veröffentlichung (JSON als TEXT in SQLite).
async fn letzter_stand(s: &Testserver) -> Value {
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    serde_json::from_str(&inhalt).unwrap()
}

fn seite<'a>(w: &'a Value, slug: &str) -> &'a Value {
    w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == slug).unwrap_or_else(|| panic!("keine Seite {slug}"))
}

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: &[u8]) -> Value {
    let grenze = "----publisher-nachweis";
    let mut k: Vec<u8> = format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").into_bytes();
    k.extend_from_slice(inhalt);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    let mut r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() { r = r.header(header::COOKIE, c); }
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0].clone()
}

fn oeffentliche_dateien(s: &Testserver) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(s.z.konfig.daten.join("oeffentlich")).map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.retain(|n| !n.starts_with('.'));
    v.sort();
    v
}

fn csp(a: &gemeinsam::Antwort) -> String { a.koepfe.get(header::CONTENT_SECURITY_POLICY).and_then(|v| v.to_str().ok()).unwrap_or("").to_string() }

/// Eine Seite ohne ihre Richtlinie im `<meta>`: Dort stehen die Ursprünge der Anbieter, deren
/// Rahmen `basis.js` nach dem Klick einsetzt; sonst darf kein Host eines Anbieters vorkommen.
fn ohne_richtlinie(h: &str) -> String {
    let marke = "<meta http-equiv=\"Content-Security-Policy\"";
    match h.find(marke) {
        Some(i) => format!("{}{}", &h[..i], &h[i + h[i..].find('>').unwrap() + 1..]),
        None => h.to_string(),
    }
}

/// Ein Foto 1000 × 600 wie vom Telefon: EXIF mit Kamera, GPS und Ausrichtung 6 (um 90° gedreht
/// anzuzeigen), dazu ein Kommentar.
fn foto_hochkant() -> Vec<u8> {
    let bild = image::RgbImage::from_fn(1000, 600, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, 128]));
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90).encode_image(&bild).unwrap();
    let segment = |marker: u8, inhalt: &[u8]| -> Vec<u8> {
        let mut s = vec![0xFF, marker];
        s.extend_from_slice(&((inhalt.len() + 2) as u16).to_be_bytes());
        s.extend_from_slice(inhalt);
        s
    };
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
    mit.extend(segment(0xFE, b"Kommentar: aufgenommen bei Alex Beispiel"));
    mit.extend_from_slice(&jpeg[2..]);
    mit
}

fn png(b: u32, h: u32) -> Vec<u8> {
    let bild = image::RgbImage::from_pixel(b, h, image::Rgb([30, 120, 200]));
    let mut aus = Vec::new();
    bild.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

const DRITTE: [&str; 7] = ["youtube.com", "youtube-nocookie", "youtu.be", "vimeo.com", "spotify.com", "bandcamp.com", "<iframe"];

// ------------------------------------------------------------ Einbettungen: nur Positivliste

#[tokio::test]
async fn fremde_einbettungsadressen_werden_abgelehnt() {
    let (s, mut alex) = eingerichtet().await;
    let boese = [
        "javascript:alert(1)",
        "JAVASCRIPT:alert(document.domain)",
        "data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==",
        "https://evil.example/embed/dQw4w9WgXcQ",
        "https://www.youtube.com@evil.example/embed/dQw4w9WgXcQ",
        "https://evil.example\\@www.youtube.com/embed/dQw4w9WgXcQ",
        "https://www.yоutube.com/embed/dQw4w9WgXcQ",
        "https://www.youtube.com.evil.example/embed/dQw4w9WgXcQ",
        "https://www.youtube.com:444/embed/dQw4w9WgXcQ",
        "//www.youtube.com/embed/dQw4w9WgXcQ",
        "<iframe src=\"https://evil.example/\" onload=\"alert(1)\"></iframe>",
        "https://open.spotify.com/embed/album/4aawyAB9vmqN3uQ7FjRGTy\"><script>alert(1)</script>",
        "https://bandcamp.com/EmbeddedPlayer/album=1/x=\"onload=alert(1)/",
    ];
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Mit Video", "bloecke": [{ "art": "absatz", "text": "x" }] })).await;
    for b in boese {
        let a = s.befehl(&mut alex, "einbettung_pruefen", json!({ "adresse": b })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{b}: {}", a.text);
        let a = s.befehl(&mut alex, "text_speichern", json!({ "id": id(&t), "revision": t["revision"], "bloecke": [{ "art": "einbettung", "daten": { "adresse": b } }] })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "Text {b}: {}", a.text);
        assert_eq!(a.json["details"]["art"], "einbettung");
    }
    // Nichts davon steht in der Datenbank.
    let alles: String = sqlx::query_scalar("SELECT group_concat(bloecke, ' ') FROM (SELECT bloecke FROM texte UNION ALL SELECT bloecke FROM text_revisionen)").fetch_one(&s.z.db).await.unwrap();
    for x in ["evil.example", "javascript", "data:text", "onload"] { assert!(!alles.contains(x), "{x} gespeichert"); }
    // Eine erlaubte Adresse wird in ihrer festen Form gespeichert; Fremdes in den Daten fällt weg.
    let a = s.ok(&mut alex, "einbettung_pruefen", json!({ "adresse": "https://youtu.be/dQw4w9WgXcQ?t=42" })).await;
    assert_eq!(a, json!({ "adresse": "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?start=42", "anbieter": "youtube", "name": "YouTube", "video": true }));
    let gespeichert = s.ok(&mut alex, "text_speichern", json!({ "id": id(&t), "revision": t["revision"], "bloecke": [{ "art": "einbettung", "daten": { "adresse": "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "titel": "Lied", "html": "<script>" } }] })).await;
    assert_eq!(gespeichert["bloecke"][0]["daten"], json!({ "adresse": "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ", "titel": "Lied" }));
    // Ohne Konten gibt es keine Anmeldung mehr (1.0.0); ohne den Kopf der Oberfläche gibt es den
    // Befehl nicht.
    let a = ohne_api_kopf(&s, "einbettung_pruefen", json!({ "adresse": "https://youtu.be/dQw4w9WgXcQ" })).await;
    assert_eq!(a.status, StatusCode::FORBIDDEN);
}

// ------------------------------------------------------------ Zwei-Klick und CSP je Antwort

#[tokio::test]
async fn ohne_klick_kein_rahmen_und_csp_je_antwort() {
    let (s, mut alex) = eingerichtet().await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    s.seite_aendern(&mut alex, json!({ "id": ueber["id"], "bloecke": [
        { "id": "vid", "art": "einbettung", "daten": { "adresse": "https://vimeo.com/76979871", "titel": "Ein Film" } },
        { "id": "mus", "art": "einbettung", "daten": { "adresse": "<iframe style=\"border: 0; width: 100%; height: 120px;\" src=\"https://bandcamp.com/EmbeddedPlayer/album=1234567890/size=large/bgcol=ffffff/linkcol=0687f5/tracklist=false/artwork=small/transparent=true/\" seamless></iframe>" } },
        { "id": "lnk", "art": "links", "daten": { "titel": "Links", "links": [{ "beschriftung": "Kontakt", "adresse": "/kontakt" }] } }
    ] })).await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Mit Musik", "bloecke": [
        { "id": "sp1", "art": "einbettung", "daten": { "adresse": "https://open.spotify.com/intl-de/track/4uLU6hMCjMI75M1A2tKUQC?si=abc" } },
        { "art": "zitat", "text": "Hörenswert.", "daten": { "von": "Kim Beispiel" } }
    ] })).await;
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(r["bericht"]["warnungen"].to_string().contains("Datenschutz"), "ohne Datenschutzseite ein Hinweis: {r}");
    let slug = t["slug"].as_str().unwrap().to_string();

    // Vor dem Klick: kein Rahmen, kein Host eines Anbieters im HTML (außer in der Richtlinie),
    // keine Inline-Stile.
    let a = s.website("/ueber-mich").await;
    assert_eq!(a.status, StatusCode::OK);
    let ohne = ohne_richtlinie(&a.text);
    for x in DRITTE { assert!(!ohne.contains(x), "{x} vor dem Klick: {ohne}"); }
    assert!(!a.text.contains("style=\""));
    assert!(a.text.contains("href=\"/ueber-mich/einbettung/vid/#einbettung-vid\"") && a.text.contains("Inhalt von Vimeo laden"), "{}", a.text);
    assert!(statisch::verweis_mit(&a.text, "/theme/basis-", ".js").is_some(), "basis.js setzt den Rahmen nach dem Klick ein");
    statisch::csp_pruefen(&a.text, "/ueber-mich");
    // Richtlinie der Seite: eigene Skripte und genau diese zwei Anbieter, nichts sonst.
    let c = statisch::meta_csp(&a.text).unwrap();
    assert!(c.contains("script-src 'self'") && c.contains("connect-src 'self'"), "{c}");
    assert!(c.ends_with("; frame-src https://bandcamp.com https://player.vimeo.com; upgrade-insecure-requests"), "{c}");
    // Der Kopf (wie aus `.htaccess`): die Anbieter der ganzen Website, keine anderen.
    let k = csp(&a);
    for x in ["https://bandcamp.com", "https://player.vimeo.com", "https://open.spotify.com"] { assert!(k.contains(x), "{x}: {k}"); }
    assert!(!k.contains("youtube") && !k.contains("unsafe-inline") && !k.contains("unsafe-eval") && !k.contains('*'), "{k}");

    // Ein Link von außen auf die Seite mit Rahmen führt zur Seite ohne (Befund S-2).
    let a = s.vorschau_get("/ueber-mich/einbettung/vid/").await;
    assert_eq!((a.status, a.koepfe[header::LOCATION].to_str().unwrap()), (StatusCode::SEE_OTHER, "/ueber-mich/"));
    assert!(!a.text.contains("<iframe"));
    // Nach dem Klick (ohne Skript): genau dieser Rahmen, mit knapper Sandbox und Referrer-Regel.
    let a = s.vorschau_get_von_hier("/ueber-mich/einbettung/vid/").await;
    assert_eq!(a.status, StatusCode::OK);
    assert_eq!(a.text.matches("<iframe").count(), 1, "{}", a.text);
    assert!(a.text.contains("<iframe src=\"https://player.vimeo.com/video/76979871?dnt=1\" title=\"Ein Film\" sandbox=\"allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox\" referrerpolicy=\"strict-origin-when-cross-origin\""), "{}", a.text);
    assert!(!a.text.contains("bandcamp.com/EmbeddedPlayer"), "die zweite Einbettung bleibt Vorschau");
    let a = s.vorschau_get_von_hier("/ueber-mich/einbettung/mus/").await;
    assert!(a.text.contains("<iframe src=\"https://bandcamp.com/EmbeddedPlayer/album=1234567890/size=large/bgcol=ffffff/linkcol=0687f5/tracklist=false/artwork=small/transparent=true/\"") && a.text.contains("referrerpolicy=\"no-referrer\" height=\"120\"></iframe>"), "{}", a.text);
    // Unbekannte oder unsaubere Kennungen: Eine Seite dazu gibt es nicht.
    for p in ["/ueber-mich/einbettung/gibtsnicht/", "/ueber-mich/einbettung/vid%22/", "/ueber-mich/einbettung/%3Cx%3E/", "/ueber-mich/einbettung/lnk/", "/einbettung/vid/", "/kontakt/einbettung/vid/"] {
        let a = s.vorschau_get_von_hier(p).await;
        assert_eq!(a.status, StatusCode::NOT_FOUND, "{p}");
        assert!(!a.text.contains("<iframe"), "{p}");
    }
    let aus = Ausgabe::lesen(&s).await;
    let mit_rahmen: Vec<String> = aus.web.keys().filter(|p| p.contains("einbettung/")).cloned().collect();
    assert_eq!(mit_rahmen, [format!("beitraege/{slug}/einbettung/sp1/index.html"), "ueber-mich/einbettung/mus/index.html".into(), "ueber-mich/einbettung/vid/index.html".into()]);

    // Text: dieselben Regeln, nur Spotify erlaubt.
    let a = s.website(&format!("/beitraege/{slug}")).await;
    for x in DRITTE { assert!(!ohne_richtlinie(&a.text).contains(x), "{x} im Text: {}", a.text); }
    let c = statisch::meta_csp(&a.text).unwrap();
    assert!(c.ends_with("; frame-src https://open.spotify.com; upgrade-insecure-requests"), "{c}");
    assert!(a.text.contains("<figcaption class=\"zitat-quelle\">Kim Beispiel</figcaption>"));
    let a = s.vorschau_get_von_hier(&format!("/beitraege/{slug}/einbettung/sp1/")).await;
    assert!(a.text.contains("<iframe src=\"https://open.spotify.com/embed/track/4uLU6hMCjMI75M1A2tKUQC\""), "{}", a.text);

    // Seiten ohne Einbettung: kein Rahmen in der Richtlinie, kein Skript.
    for pfad in ["/", "/blog", "/kontakt", "/gibt-es-nicht"] {
        let a = s.website(pfad).await;
        let c = statisch::meta_csp(&a.text).unwrap_or_else(|| panic!("{pfad}: keine Richtlinie"));
        assert!(!c.contains("frame-src"), "{pfad}: {c}");
        assert!(!a.text.contains("<script") && !a.text.contains("style=\""), "{pfad}");
    }
    // Feed und Sitemap ohne Rahmen und ohne Anbieter; Seiten mit Rahmen stehen nicht in der Sitemap.
    for p in ["/feed.xml", "/sitemap.xml"] {
        let f = s.website(p).await.text;
        for x in DRITTE { assert!(!f.contains(x), "{x} in {p}"); }
        assert!(!f.contains("/einbettung/"), "{p}");
    }

    // Das Skript: von der eigenen Website, mit Prüfsumme im Namen, ohne eval und ohne fremde Quellen.
    let adresse = statisch::verweis_mit(&s.website("/ueber-mich").await.text, "/theme/basis-", ".js").unwrap().to_string();
    let js = s.website(&adresse).await;
    assert_eq!(js.status, StatusCode::OK);
    assert_eq!(js.koepfe.get(header::CONTENT_TYPE).unwrap(), "text/javascript; charset=utf-8");
    assert_eq!(js.koepfe.get("x-content-type-options").unwrap(), "nosniff");
    for x in ["eval(", "new Function", "innerHTML", "http://", "document.write"] { assert!(!js.text.contains(x), "{x} im Skript"); }
    for pfad in ["/theme/blatt.js", "/theme/basis.js", "/theme/../basis.js", "/theme/fremd.js", "/en/theme/basis.js", &format!("{adresse}x"), &adresse.to_uppercase()] {
        assert_eq!(s.vorschau_get(pfad).await.status, StatusCode::NOT_FOUND, "{pfad}");
    }

    // Mit Datenschutzseite verweist der Hinweis darauf, und die Warnung entfällt.
    s.seite_anlegen(&mut alex, json!({ "titel": "Datenschutz", "slug": "datenschutz", "navigation": "fuss" })).await;
    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(!r["bericht"]["warnungen"].to_string().contains("Datenschutz"), "{r}");
    let a = s.website("/ueber-mich").await;
    assert!(a.text.contains("<a class=\"einbettung-datenschutz\" href=\"/datenschutz/\">Mehr dazu in der Datenschutzerklärung</a>"), "{}", a.text);
}

// ------------------------------------------------------------ Bilder ohne Metadaten

/// Ab 1.0.0 erzeugt Publisher keine Bilder: keine kleineren Größen (`srcset`), kein Neukodieren.
/// Auf die Website geht die Datei des Betreibers ohne Metadaten, und nur, wenn sie veröffentlicht
/// ist.
#[tokio::test]
async fn nur_veroeffentlichte_bilder_ohne_metadaten() {
    let (s, mut alex) = eingerichtet().await;
    let original = foto_hochkant();
    let foto = hochladen(&s, &alex, "hof.jpg", &original).await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Hof", "bloecke": [{ "art": "galerie", "daten": { "spalten": 1, "bilder": [{ "medien": id(&foto), "alt": "Der Hof" }] } }] })).await;
    // Nicht veröffentlicht: keine Datei in der öffentlichen Ablage.
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(oeffentliche_dateien(&s).is_empty(), "{:?}", oeffentliche_dateien(&s));

    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let inhalt = letzter_stand(&s).await;
    let m = &inhalt["medien"][id(&foto)];
    // Die Ausrichtung (EXIF 6) bleibt; angezeigt wird hochkant, 600 × 1000.
    assert_eq!((m["breite"].as_u64(), m["hoehe"].as_u64(), m["typ"].as_str()), (Some(600), Some(1000), Some("image/jpeg")), "{m}");
    assert!(m.get("varianten").is_none(), "keine kleineren Größen: {m}");
    let kopie = m["sha256"].as_str().unwrap().to_string();
    assert_eq!(oeffentliche_dateien(&s), std::slice::from_ref(&kopie));

    // Ausgeliefert mit Prüfsumme und Breite im Namen (`.htaccess` gibt solchen Namen eine lange
    // Lebensdauer), genau eine Datei je Bild.
    let k_datei = format!("medien/{kopie}-600.jpg");
    let a = s.website(&format!("/{k_datei}")).await;
    assert_eq!(a.status, StatusCode::OK);
    assert_eq!(a.koepfe.get(header::CONTENT_TYPE).unwrap(), "image/jpeg");
    let aus = Ausgabe::lesen(&s).await;
    let medien: Vec<&String> = aus.web.keys().filter(|p| p.starts_with("medien/")).collect();
    assert_eq!(medien, [&k_datei], "genau die eine Datei");
    assert!(aus.text(".htaccess").unwrap().contains("Header set Cache-Control \"public, max-age=31536000, immutable\""));
    let roh: Vec<u8> = aus.web[&k_datei].clone();
    for x in [&b"Beispielkamera"[..], b"GPS-48", b"Kommentar", b"Alex"] {
        assert!(!roh.windows(x.len()).any(|w| w == x), "{} in der Datei", String::from_utf8_lossy(x));
    }
    // Das Original ohne EXIF und Kommentar, mit der Ausrichtung als minimalem EXIF; die Bilddaten
    // Byte für Byte (kein Neukodieren, keine Drehung).
    let jfif = original.windows(5).position(|w| w == b"JFIF\0").expect("JFIF") - 4;
    let nach_jfif = jfif + 2 + usize::from(u16::from_be_bytes([original[jfif + 2], original[jfif + 3]]));
    let mut exif = b"\xFF\xE1\0\x22Exif\0\0".to_vec();
    exif.extend_from_slice(b"MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0");
    assert_eq!(roh, [&original[..2], &original[jfif..nach_jfif], &exif, &original[nach_jfif..]].concat());
    // Auf der Seite: die eine Datei mit Maßen und der Link auf die Großansicht, kein `srcset`, kein
    // Stilattribut.
    let h = s.website(&format!("/beitraege/{}", t["slug"].as_str().unwrap())).await.text;
    assert!(h.contains(&format!("src=\"/{k_datei}\" width=\"600\" height=\"1000\"")), "{h}");
    assert!(h.contains(&format!("<a class=\"galerie-link\" href=\"/{k_datei}\"")), "{h}");
    assert!(!h.contains("srcset") && !h.contains(" sizes=\"") && !h.contains("style=\""), "{h}");

    // Zurückgezogen: Die Datei verschwindet mit der nächsten Veröffentlichung.
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": false })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(oeffentliche_dateien(&s).is_empty(), "{:?}", oeffentliche_dateien(&s));
    assert_eq!(s.website(&format!("/{k_datei}")).await.status, StatusCode::NOT_FOUND);
    assert!(!Ausgabe::lesen(&s).await.web.keys().any(|p| p.starts_with("medien/")));
    // Wieder veröffentlicht: dieselbe Datei unter demselben Namen.
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website(&format!("/{k_datei}")).await.status, StatusCode::OK);
    assert_eq!(Ausgabe::lesen(&s).await.web[&k_datei], roh);
}

#[tokio::test]
async fn bilder_geschuetzter_seiten_brauchen_zugang() {
    let (s, mut alex) = eingerichtet().await;
    let plan = png(1000, 500);
    let bild = hochladen(&s, &alex, "plan.png", &plan).await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    s.seite_aendern(&mut alex, json!({ "id": ueber["id"], "schutz": { "aktiv": true, "passwort": "geheim-genug" }, "bloecke": [{ "art": "abbildung", "daten": { "medien": id(&bild) } }] })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let inhalt = letzter_stand(&s).await;
    let m = &inhalt["medien"][id(&bild)];
    // Ab 1.0.0: das Bild, verschlüsselt unter einem Namen, der nichts verrät (E12); das Passwort
    // öffnet es.
    let kopie = m["sha256"].as_str().unwrap().to_string();
    let aus = Ausgabe::lesen(&s).await;
    assert!(!aus.web.keys().any(|p| p.contains(kopie.as_str())), "{kopie}: im Klartext abgelegt");
    assert_eq!(aus.wo(kopie.as_bytes()), None, "{kopie}");
    assert_eq!(s.website(&format!("/medien/{kopie}")).await.status, StatusCode::NOT_FOUND);
    assert!(aus.oeffnen("/ueber-mich", "geheim-genau").is_none());
    let offen = aus.oeffnen("/ueber-mich", "geheim-genug").expect("Passwort passt");
    assert_eq!(offen.bilder.keys().collect::<Vec<_>>(), [&kopie], "nur das Bild");
    assert!(!offen.html.contains("srcset"), "{}", offen.html);
    let angabe = &offen.bilder[&kopie];
    assert!(angabe["datei"].as_str().unwrap().starts_with("/medien/") && angabe["datei"].as_str().unwrap().ends_with(".bin"), "{angabe}");
    // Im Tresor die Datei ohne Metadaten; dieses PNG trägt keine und bleibt Byte für Byte.
    assert_eq!(aus.bild(angabe).expect("Bild öffnet sich"), plan);
}

// ------------------------------------------------------------ Bildausschnitt

#[tokio::test]
async fn bildausschnitt_gepruefte_werte() {
    let (s, mut alex) = eingerichtet().await;
    let bild = hochladen(&s, &alex, "kachel.png", &png(800, 400)).await;
    let pdf = hochladen(&s, &alex, "plan.pdf", b"%PDF-1.4\nx\n%%EOF\n").await;
    let fokus = json!({ "id": id(&bild), "fokus": { "x": 20, "y": 80 } });
    // Ohne den Kopf der Oberfläche: abgelehnt, nichts gespeichert (ohne Konten gibt es keine
    // Anmeldung und keinen CSRF-Nachweis mehr, 1.0.0); ein unbekanntes Bild ist 404.
    assert_eq!(ohne_api_kopf(&s, "bibliothek_fokus_setzen", fokus.clone()).await.status, StatusCode::FORBIDDEN);
    assert_eq!(s.befehl(&mut alex, "bibliothek_fokus_setzen", json!({ "id": uuid::Uuid::new_v4(), "fokus": { "x": 20, "y": 80 } })).await.status, StatusCode::NOT_FOUND);
    let gespeichert: Option<i64> = sqlx::query_scalar("SELECT fokus_x FROM medien WHERE id = $1").bind(kennung(&bild)).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(gespeichert, None);
    // Ungültige Werte und Nicht-Bilder.
    for falsch in [json!({ "x": 101, "y": 5 }), json!({ "x": -1, "y": 5 }), json!({ "x": "a", "y": 5 })] {
        assert_eq!(s.befehl(&mut alex, "bibliothek_fokus_setzen", json!({ "id": id(&bild), "fokus": falsch })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    assert_eq!(s.befehl(&mut alex, "bibliothek_fokus_setzen", json!({ "id": id(&pdf), "fokus": { "x": 1, "y": 1 } })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    // Setzen, und ein zweites Setzen ersetzt den Ausschnitt.
    let d = s.ok(&mut alex, "bibliothek_fokus_setzen", fokus.clone()).await;
    assert_eq!(d["fokus"], json!({ "x": 20, "y": 80 }));
    let d = s.ok(&mut alex, "bibliothek_fokus_setzen", json!({ "id": id(&bild), "fokus": { "x": 25, "y": 75 } })).await;
    assert_eq!(d["fokus"], json!({ "x": 25, "y": 75 }));
    let liste = s.ok(&mut alex, "bibliothek_liste", json!({})).await;
    assert_eq!(liste.as_array().unwrap().iter().find(|x| x["id"] == bild["id"]).unwrap()["fokus"], json!({ "x": 25, "y": 75 }));
    // Öffentlich erst mit der Veröffentlichung, als Klasse mit Regel im Seitenstil (kein Stilattribut).
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let start = seite(&w, "/").clone();
    s.seite_aendern(&mut alex, json!({ "id": start["id"], "bloecke": [{ "art": "galerie", "daten": { "spalten": 2, "bilder": [{ "medien": id(&bild) }] } }] })).await;
    assert!(!s.website("/").await.text.contains("fokus-25-75"));
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let a = s.website("/").await;
    assert!(a.text.contains("class=\"galerie-bild fokus-25-75 sv-200\""), "{}", a.text);
    assert!(!a.text.contains("style=\"") && !a.text.contains("<style"));
    // Die Regel steht im Seitenstil `website-<sha>.css`, den die Seite verlinkt; die Richtlinie
    // erlaubt nur Stile der eigenen Website.
    statisch::csp_pruefen(&a.text, "/");
    let stil = s.website(statisch::verweis_mit(&a.text, "/theme/website-", ".css").expect("Seitenstil")).await.text;
    assert!(stil.contains(".fokus-25-75{object-position:25% 75%;--fokus-x:25%;--fokus-y:75%}") && stil.contains(".sv-200{--sv:2.00}"), "{stil}");
    // Zurück in die Mitte.
    let d = s.ok(&mut alex, "bibliothek_fokus_setzen", json!({ "id": id(&bild), "fokus": null })).await;
    assert_eq!(d["fokus"], Value::Null);
}

// ------------------------------------------------------------ Galerie und Angaben

#[tokio::test]
async fn galerie_nur_mit_bildern_und_angaben_je_fassung() {
    let (s, mut alex) = eingerichtet().await;
    let pdf = hochladen(&s, &alex, "intern.pdf", b"%PDF-1.4\nVERTRAULICH\n%%EOF\n").await;
    let bild = hochladen(&s, &alex, "bild.png", &png(300, 200)).await;
    // Eine unbekannte Kennung ist 404; eine Galerie zeigt nur Bilder: Ein PDF darin lehnt das
    // Speichern ab.
    let a = s.befehl(&mut alex, "text_anlegen", json!({ "titel": "Galerie", "bloecke": [{ "art": "galerie", "daten": { "bilder": [{ "medien": id(&bild) }, { "medien": uuid::Uuid::new_v4() }] } }] })).await;
    assert_eq!(a.status, StatusCode::NOT_FOUND, "{}", a.text);
    let a = s.befehl(&mut alex, "text_anlegen", json!({ "titel": "Galerie", "bloecke": [{ "art": "galerie", "daten": { "bilder": [{ "medien": id(&bild) }, { "medien": id(&pdf) }] } }] })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", a.text);
    let a = s.befehl(&mut alex, "text_anlegen", json!({ "titel": "Galerie", "bloecke": [{ "art": "galerie", "daten": { "spalten": 7, "bilder": [] } }] })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY);
    // Angaben: bereinigt, Teil der Revision.
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Plakat", "bloecke": [{ "art": "galerie", "daten": { "bilder": [{ "medien": id(&bild), "unterschrift": "Entwurf" }] } }],
        "angaben": [{ "bezeichnung": "Auftraggeber", "wert": "Stadtwerke <b>" }, { "bezeichnung": "", "wert": "" }, { "bezeichnung": "Ort", "wert": "" }] })).await;
    assert_eq!(t["angaben"], json!([{ "bezeichnung": "Auftraggeber", "wert": "Stadtwerke <b>" }, { "bezeichnung": "Ort", "wert": "" }]));
    let neu = s.ok(&mut alex, "text_speichern", json!({ "id": id(&t), "revision": t["revision"], "angaben": [{ "bezeichnung": "Auftraggeber", "wert": "Stadtwerke" }, { "bezeichnung": "Ort", "wert": "Kassel" }] })).await;
    assert_eq!(neu["revision"], 2);
    let alt = s.ok(&mut alex, "text_version_lesen", json!({ "id": id(&t), "revision": 1 })).await;
    assert_eq!(alt["angaben"][0]["wert"], "Stadtwerke <b>");
    // Unverändert: keine neue Revision.
    let gleich = s.ok(&mut alex, "text_speichern", json!({ "id": id(&t), "revision": 2, "angaben": neu["angaben"] })).await;
    assert_eq!(gleich["revision"], 2);
    let a = s.befehl(&mut alex, "text_speichern", json!({ "id": id(&t), "revision": 2, "angaben": vec![json!({ "bezeichnung": "x", "wert": "y" }); 31] })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY);
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let slug = t["slug"].as_str().unwrap();
    let de = s.website(&format!("/beitraege/{slug}")).await.text;
    assert!(de.contains("<div class=\"angabe angabe-eigen\"><dt>Auftraggeber</dt><dd>Stadtwerke</dd></div>") && de.contains("<dt>Ort</dt><dd>Kassel</dd>"), "{de}");
    assert!(de.contains("<figcaption class=\"galerie-unterschrift\">Entwurf</figcaption>"));
}
