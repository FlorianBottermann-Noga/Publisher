//! Website ab Etappe 4b (docs/VEREINFACHUNG.md): das Kopfmenü von selbst (alle Seiten außer
//! Startseite, Impressum und Datenschutzerklärung, dazu die Suche; ordnen und ausblenden), der Fuß
//! („© Jahr Name“, auf Wunsch E-Mail und Telefon, Impressum und Datenschutzerklärung, Profile) und
//! das Logo.
//!
//! Nachweise wie in `nachweise_website.rs`: Ändern nur aus der eigenen Oberfläche
//! (`X-Publisher-Api`), Prüfung freier Adressen und dass unveröffentlichte, geschützte oder
//! gelöschte Seiten nicht öffentlich werden, jeweils direkt über `/api/befehl` (an der Oberfläche
//! vorbei) und die erzeugte Website (ab 1.0.0 statisch, eine Sprache: E3).

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::statisch::{self, Ausgabe};
use gemeinsam::{Antwort, Browser, Testserver};
use publisher::zeit::Zeitpunkt;
use serde_json::{json, Value};

// ------------------------------------------------------------ Hilfen

async fn eingerichtet() -> (Testserver, Browser) { gemeinsam::eingerichtet("Alex Beispiel", "Texte über Stadtklima.").await }

fn id(v: &Value) -> String { v["id"].as_str().expect("id").to_string() }

fn seite<'a>(w: &'a Value, slug: &str) -> &'a Value {
    w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == slug).unwrap_or_else(|| panic!("keine Seite {slug}"))
}

/// Ein PNG in Farbe.
fn png(b: u32, h: u32, farbe: [u8; 4]) -> Vec<u8> {
    let bild = image::RgbaImage::from_pixel(b, h, image::Rgba(farbe));
    let mut aus = Vec::new();
    bild.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

/// Ein JPEG mit EXIF (Kamera, GPS): Das Logo darf davon nichts behalten.
fn jpeg_mit_exif() -> Vec<u8> {
    let bild = image::RgbImage::from_pixel(40, 20, image::Rgb([20, 60, 120]));
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90).encode_image(&bild).unwrap();
    let exif = b"Exif\0\0MM\0*\0\0\0\x08KAMERA-BEISPIEL GPS-48.1371";
    let mut seg = vec![0xFF, 0xE1];
    seg.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
    seg.extend_from_slice(exif);
    let mut aus = jpeg[..2].to_vec();
    aus.extend_from_slice(&seg);
    aus.extend_from_slice(&jpeg[2..]);
    aus
}

/// Ein Upload als `multipart/form-data`; `api`: mit `X-Publisher-Api` wie aus der Oberfläche.
async fn mehrteilig_roh(s: &Testserver, b: &Browser, pfad: &str, felder: &[(&str, &str, &[u8])], api: bool) -> Antwort {
    let grenze = "----publisher-navigation";
    let mut k: Vec<u8> = Vec::new();
    for (name, datei, inhalt) in felder {
        if datei.is_empty() {
            k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes());
        } else {
            k.extend_from_slice(
                format!("--{grenze}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{datei}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes(),
            );
        }
        k.extend_from_slice(inhalt);
        k.extend_from_slice(b"\r\n");
    }
    k.extend_from_slice(format!("--{grenze}--\r\n").as_bytes());
    let mut r = Request::post(pfad).header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}"));
    if api {
        r = r.header("x-publisher-api", "1");
    }
    if let Some(c) = b.cookie_kopf() {
        r = r.header(header::COOKIE, c);
    }
    s.anfrage(r.body(Body::from(k)).unwrap()).await
}

async fn mehrteilig(s: &Testserver, b: &Browser, pfad: &str, felder: &[(&str, &str, &[u8])]) -> Antwort { mehrteilig_roh(s, b, pfad, felder, true).await }

async fn bild_hochladen(s: &Testserver, b: &Browser, name: &str, farbe: [u8; 4]) -> String {
    let a = mehrteilig(s, b, "/api/medien", &[("datei", name, &png(8, 6, farbe))]).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

/// Ein veröffentlichter Text mit zwei Bildern; liefert (Text, Bild 1, Bild 2).
async fn text_mit_bildern(s: &Testserver, b: &mut Browser, titel: &str, kategorie: Option<&Value>) -> (Value, String, String) {
    // Je Text andere Farben: Gleiche Dateien wären in der Bibliothek dieselben.
    let n = titel.bytes().fold(0u8, |a, x| a.wrapping_mul(31).wrapping_add(x));
    let m1 = bild_hochladen(s, b, &format!("{titel} 1.png"), [200, 30, n, 255]).await;
    let m2 = bild_hochladen(s, b, &format!("{titel} 2.png"), [30, 30, 200, n]).await;
    s.ok(b, "bibliothek_angaben_setzen", json!({ "id": m2, "beschreibung": "Plakat in Blau" })).await;
    let mut args = json!({ "titel": titel, "bloecke": [
        { "art": "absatz", "text": "Ein Absatz." },
        { "art": "abbildung", "text": "", "daten": { "medien": m1, "alt": "Rotes Plakat am Bauzaun" } },
        { "art": "abbildung", "text": "", "daten": { "medien": m2 } }
    ] });
    if let Some(k) = kategorie {
        args["kategorien"] = json!([k["id"]]);
    }
    let t = s.ok(b, "text_anlegen", args).await;
    s.ok(b, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    (t, m1, m2)
}

async fn letzter_stand(s: &Testserver) -> Value {
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    serde_json::from_str(&inhalt).unwrap()
}

/// Legt `st` als neueste Veröffentlichung ab (von Hand, an allen Befehlen vorbei) und baut die
/// Website daraus, wie „Neu erzeugen“.
async fn stand_ablegen(s: &Testserver, st: &Value) {
    let n: i64 = sqlx::query_scalar("SELECT MAX(nummer) + 1 FROM veroeffentlichungen").fetch_one(&s.z.db).await.unwrap();
    sqlx::query("INSERT INTO veroeffentlichungen (nummer, inhalt) VALUES ($1, $2)").bind(n).bind(st.to_string()).execute(&s.z.db).await.unwrap();
    s.neu_bauen().await;
}

fn nav<'a>(h: &'a str, klasse: &str) -> &'a str {
    let start = h.find(&format!("<nav class=\"{klasse}\"")).unwrap_or_else(|| panic!("kein {klasse} in {h}"));
    &h[start..start + h[start..].find("</nav>").unwrap()]
}

// ------------------------------------------------------------ Ältere Stände

/// Ein Stand vor Etappe 4b (Format 6: Menüs mit Einträgen statt der Liste `kopfmenue`) zeigt weiter
/// sein Kopfmenü, auch mit der Startseite, die ab Etappe 4b nie mehr ins Menü kommt. Stände vor
/// Format 5 gibt es nicht (E7).
#[tokio::test]
async fn aeltere_staende_behalten_ihr_kopfmenue() {
    let (s, mut alex) = eingerichtet().await;
    let impressum = s.seite_anlegen(&mut alex, json!({ "titel": "Impressum", "navigation": "fuss" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let mut alt = letzter_stand(&s).await;
    for f in ["kopfmenue", "rahmen"] {
        alt.as_object_mut().unwrap().remove(f);
    }
    alt["format"] = json!(6);
    let kopf: Vec<Value> = alt["seiten"].as_array().unwrap().iter().filter(|x| x["id"] != impressum["id"]).map(|x| json!({ "id": x["id"], "art": "seite", "ziel": x["id"] })).collect();
    alt["menues"] = json!({ "kopf": kopf, "fuss": [{ "id": "f", "art": "seite", "ziel": impressum["id"] }] });
    stand_ablegen(&s, &alt).await;
    let h = s.website("/").await.text;
    let kopf = nav(&h, "hauptnavigation");
    assert!(kopf.contains("<a href=\"/\" aria-current=\"page\">Startseite</a>"), "{kopf}");
    assert!(kopf.contains("<a href=\"/ueber-mich/\">Über mich</a>"), "{kopf}");
    assert!(!kopf.contains("Impressum") && !kopf.contains("/suche"), "{kopf}");
    assert!(h.contains(&format!("<p class=\"fuss-name\">© {} Alex Beispiel</p>", Zeitpunkt::jetzt().jahr())));
    for neu in ["fuss-recht", "fuss-kontakt", "class=\"sozial\"", "mit-logo", "fussnavigation"] {
        assert!(!h.contains(neu), "{neu} ohne Angaben");
    }
}

// ------------------------------------------------------------ Nur aus der eigenen Oberfläche

fn suche_gezeigt(w: &Value) -> bool { w["aufbau"]["menue"].as_array().unwrap().iter().find(|e| e["id"] == "suche").expect("die Suche im Menü")["zeigen"] == true }

/// Ohne Konten gibt es keine Rechte und kein CSRF-Token mehr: Jede ändernde Anfrage an `/api/`
/// braucht `X-Publisher-Api` (das kann kein fremdes Formular setzen), auch lesende Befehle über
/// `POST`. Abgelehntes kommt nicht ins Protokoll, ein Upload mit dem Kopf schon.
#[tokio::test]
async fn neue_befehle_nur_aus_der_eigenen_oberflaeche() {
    let (s, mut alex) = eingerichtet().await;
    let befehle = [
        ("website_menue_setzen", json!({ "reihenfolge": ["suche"], "aus": ["suche"] })),
        ("website_rahmen_setzen", json!({ "kontaktZeigen": true })),
        ("website_logo_entfernen", json!({})),
    ];
    for (name, args) in &befehle {
        let koerper = json!({ "name": name, "argumente": args }).to_string();
        let a = s.anfrage(Request::post("/api/befehl").header(header::CONTENT_TYPE, "application/json").body(Body::from(koerper)).unwrap()).await;
        assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::FORBIDDEN, Some("verboten")), "{name}: {}", a.text);
        assert!(gemeinsam::protokoll(&s, name).await.is_empty(), "{name} lief nicht");
    }
    assert!(suche_gezeigt(&s.ok(&mut alex, "website_lesen", json!({})).await), "nichts geschrieben");
    for (name, args) in &befehle {
        let a = s.befehl(&mut alex, name, args.clone()).await;
        assert!(a.status.is_success(), "{name}: {}", a.text);
    }
    assert!(!suche_gezeigt(&s.ok(&mut alex, "website_lesen", json!({})).await));
    // Logo hochladen: wie beim Favicon, geprüft vor dem Körper.
    let bild = png(20, 10, [10, 20, 30, 255]);
    let a = mehrteilig_roh(&s, &alex, "/api/website/logo", &[("bild", "logo.png", &bild)], false).await;
    assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::FORBIDDEN, Some("verboten")), "{}", a.text);
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM website_logos").fetch_one(&s.z.db).await.unwrap(), 0);
    assert!(gemeinsam::protokoll(&s, "website_logo").await.is_empty(), "abgelehnt, ohne Eintrag");
    let a = mehrteilig(&s, &alex, "/api/website/logo", &[("bild", "logo.png", &bild)]).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    assert_eq!(a.koepfe[header::CACHE_CONTROL], "private, no-store");
    assert_eq!(gemeinsam::protokoll(&s, "website_logo").await, vec![(None, "erfolgreich".to_string(), None)]);
    let adresse = a.json["rahmen"]["logo"]["adresse"].as_str().unwrap().to_string();
    let sha = a.json["rahmen"]["logo"]["sha256"].as_str().unwrap().to_string();
    // Das Logo des Entwurfs gibt es für die Bearbeitung (nur im eigenen Zwischenspeicher), auf
    // der Website erst nach dem Veröffentlichen.
    let logo = s.get(&Browser::default(), &adresse).await;
    assert_eq!(logo.status, StatusCode::OK);
    assert_eq!((logo.koepfe[header::CONTENT_TYPE].to_str().unwrap(), logo.koepfe[header::CACHE_CONTROL].to_str().unwrap()), ("image/png", "private, max-age=86400"));
    assert_eq!(logo.koepfe[header::CONTENT_SECURITY_POLICY], "default-src 'none'; sandbox");
    assert_eq!(s.website(&format!("/medien/{sha}")).await.status, StatusCode::NOT_FOUND);
    for falsch in ["/api/website/logo/../../werkstatt.sqlite", "/api/website/logo/ABC", &format!("/api/website/logo/{}", "0".repeat(64))] {
        assert_eq!(s.get(&Browser::default(), falsch).await.status, StatusCode::NOT_FOUND, "{falsch}");
    }
}

// ------------------------------------------------------------ Freie Adressen

#[tokio::test]
async fn freie_adressen_werden_geprueft() {
    let (s, mut alex) = eingerichtet().await;
    for boese in [
        "javascript:alert(1)",
        "JAVASCRIPT:alert(1)",
        "data:text/html,<script>alert(1)</script>",
        "//boese.example/x",
        "/\\boese.example",
        "vbscript:x",
        "https://gut.example@boese.example/",
        "kontakt",
        "https://x.example/\"><script>",
    ] {
        let a = s.befehl(&mut alex, "website_menue_setzen", json!({ "reihenfolge": [boese] })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "Menü {boese}: {}", a.text);
        let a = s.befehl(&mut alex, "website_rahmen_setzen", json!({ "impressum": { "url": boese } })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "Impressum {boese}");
        let a = s.befehl(&mut alex, "website_rahmen_setzen", json!({ "sozial": [{ "plattform": "instagram", "url": boese }] })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "Social {boese}");
    }
    // Was es nicht mehr gibt, nimmt der Kern nicht still hin (Fußmenü, Punkte, Copyright, Kontaktblock).
    for (befehl, args) in [
        ("website_menue_setzen", json!({ "menue": "kopf", "punkte": [] })),
        ("website_rahmen_setzen", json!({ "copyright": { "de": "x" } })),
        ("website_rahmen_setzen", json!({ "kontakt": null })),
    ] {
        assert_eq!(s.befehl(&mut alex, befehl, args.clone()).await.status, StatusCode::UNPROCESSABLE_ENTITY, "{befehl} {args}");
    }
    // Social-Media-Links nur mit https; unbekannte Plattformen nicht.
    assert_eq!(
        s.befehl(&mut alex, "website_rahmen_setzen", json!({ "sozial": [{ "plattform": "instagram", "url": "http://beispiel.example.org/alex" }] })).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        s.befehl(&mut alex, "website_rahmen_setzen", json!({ "sozial": [{ "plattform": "skript", "url": "https://beispiel.example.org/alex" }] })).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // Erlaubte Adressen kommen an, mit rel="noopener noreferrer".
    s.ok(
        &mut alex,
        "website_rahmen_setzen",
        json!({ "sozial": [{ "plattform": "instagram", "url": "https://instagram.example/alex" }, { "plattform": "mastodon", "url": "https://beispiel.example.org/@alex" }] }),
    )
    .await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/").await.text;
    let sozial = nav(&h, "sozial");
    assert!(sozial.contains("<a href=\"https://instagram.example/alex\" rel=\"noopener noreferrer\" title=\"Instagram\"><svg class=\"sozial-symbol\""), "{sozial}");
    assert!(sozial.contains("<span class=\"unsichtbar\">Mastodon</span>"));
    // Keine Inhalte Dritter: kein Skript, kein fremdes Bild, kein iframe, kein Stilattribut.
    for fremd in ["<script", "<iframe", "src=\"https://", "src=\"//", "style=\""] {
        assert!(!h.contains(fremd), "{fremd}");
    }
    // Ein Stand mit untergeschobener Adresse (von Hand in der Datenbank) zeigt sie nicht.
    let mut st = letzter_stand(&s).await;
    st["kopfmenue"] = json!(["javascript:alert(1)", "suche"]);
    st["rahmen"]["sozial"] = json!([{ "plattform": "x", "url": "javascript:alert(2)" }]);
    st["rahmen"]["impressum"] = json!({ "url": "data:text/html,x" });
    st["rahmen"]["kontaktZeigen"] = json!(true);
    st["rahmen"]["kontaktdaten"] = json!({ "email": "javascript:alert(3)", "telefon": "javascript:alert(4)" });
    stand_ablegen(&s, &st).await;
    let h = s.website("/").await.text;
    assert!(!h.contains("javascript:") && !h.contains("data:text"), "{h}");
    assert!(nav(&h, "hauptnavigation").contains("/suche/"));
}

// ------------------------------------------------------------ Seiten, die nicht öffentlich sind

/// Im Menü stehen alle Seiten; öffentlich erscheinen nur die ohne Passwort. Startseite, Impressum
/// und Datenschutzerklärung stehen nie darin; eine zurückgezogene Seite ist keine mehr (ab Etappe 1),
/// eine gelöschte fällt weg, eine Kennung, die keine Seite ist, bleibt ohne Wirkung.
#[tokio::test]
async fn unveroeffentlichte_und_geschuetzte_seiten_bleiben_aus_dem_menue() {
    let (s, mut alex) = eingerichtet().await;
    let geschuetzt = s.seite_anlegen(&mut alex, json!({ "titel": "GESCHUETZTE-SEITE", "slug": "mitglieder" })).await;
    s.seite_aendern(&mut alex, json!({ "id": geschuetzt["id"], "schutz": { "aktiv": true, "passwort": "geheim-123-456" } })).await;
    let entwurf = s.seite_anlegen(&mut alex, json!({ "titel": "SEITE-IM-ENTWURF", "slug": "entwurf" })).await;
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": entwurf["id"], "veroeffentlicht": false })).await;
    let weg = s.seite_anlegen(&mut alex, json!({ "titel": "GELOESCHTE-SEITE", "slug": "gleich-weg" })).await;
    let impressum = s.seite_anlegen(&mut alex, json!({ "titel": "Impressum" })).await;
    s.ok(&mut alex, "website_rahmen_setzen", json!({ "impressum": { "seite": impressum["id"] } })).await;
    s.ok(&mut alex, "text_loeschen", json!({ "id": weg["id"] })).await;
    // Eine fremde Kennung nimmt das Menü an, ohne dass sie etwas zeigt.
    let fremd = uuid::Uuid::new_v4().to_string();
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let mut reihenfolge: Vec<Value> = vec![json!(fremd)];
    reihenfolge.extend(w["aufbau"]["menue"].as_array().unwrap().iter().map(|e| e["id"].clone()));
    s.ok(&mut alex, "website_menue_setzen", json!({ "reihenfolge": reihenfolge })).await;
    // Die Bearbeitung markiert, was nicht erscheinen wird.
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let menue = w["aufbau"]["menue"].as_array().unwrap();
    let liste: Vec<(&str, &str)> = menue.iter().map(|e| (e["titel"].as_str().unwrap(), e["zustand"].as_str().unwrap())).collect();
    assert_eq!(liste, [("Blog", "ok"), ("Über mich", "ok"), ("Kontakt", "ok"), ("GESCHUETZTE-SEITE", "geschuetzt"), ("Suche", "ok")], "{}", w["aufbau"]);
    // Was öffentlich nicht erscheint, ändert das Menü nicht: Die Liste vor dem Veröffentlichen nennt es nicht.
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert!(!v["aenderungen"].as_array().unwrap().iter().any(|a| a["art"] == "menue"), "{v}");

    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let st = letzter_stand(&s).await;
    let kopf = st["kopfmenue"].to_string();
    for nie in [id(&geschuetzt), id(&entwurf), id(&weg), id(&impressum), fremd.clone()] {
        assert!(!kopf.contains(&nie), "{nie} im Kopfmenü des Stands");
    }
    for nie in ["SEITE-IM-ENTWURF", "GELOESCHTE-SEITE"] {
        assert!(!st.to_string().contains(nie), "{nie} steht im veröffentlichten Stand");
    }
    for p in ["/", "/blog", "/ueber-mich", "/gibt-es-nicht", "/mitglieder", "/impressum"] {
        let h = s.website(p).await.text;
        let kopf = nav(&h, "hauptnavigation");
        for nie in ["GESCHUETZTE-SEITE", "/mitglieder", "SEITE-IM-ENTWURF", "GELOESCHTE-SEITE", "Impressum"] {
            assert!(!kopf.contains(nie), "{nie} im Menü auf {p}");
        }
        assert!(kopf.contains("<a href=\"/suche/\">Suche</a>"), "{p}: {kopf}");
    }
    let kopf = nav(&s.website("/ueber-mich").await.text, "hauptnavigation").to_string();
    assert!(kopf.contains("<a href=\"/ueber-mich/\" aria-current=\"page\">Über mich</a>"), "{kopf}");
    // Keine Datei der Website nennt, was verborgen bleibt (auch Suchindex, Sitemap, Feed).
    let aus = Ausgabe::lesen(&s).await;
    for nie in ["SEITE-IM-ENTWURF", "GELOESCHTE-SEITE", "gleich-weg"] {
        assert_eq!(aus.wo(nie.as_bytes()), None, "{nie}");
    }
}

// ------------------------------------------------------------ Seiten und Menü

/// Eine neue Seite kommt hinter die anderen Seiten des Kopfmenüs; steht die Suche zuletzt, bleibt sie
/// dort. Ausgeblendet bleibt eine Seite draußen. Wird sie ein Beitrag, verlässt sie das Menü, ohne neue
/// Revision.
#[tokio::test]
async fn eine_seite_kommt_ins_kopfmenue_und_geht_wieder() {
    let (s, mut alex) = eingerichtet().await;
    let neu = s.seite_anlegen(&mut alex, json!({ "titel": "Projekte" })).await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ids: Vec<&Value> = w["aufbau"]["menue"].as_array().unwrap().iter().map(|e| &e["id"]).collect();
    assert_eq!((ids[ids.len() - 2], ids[ids.len() - 1]), (&neu["id"], &json!("suche")), "{}", w["aufbau"]);
    // Auch eingeordnet bleibt die Suche am Ende (steht sie weiter vorn, kommt die nächste Seite hinter alles).
    s.ok(&mut alex, "website_menue_setzen", json!({ "reihenfolge": ids, "aus": [neu["id"]] })).await;
    let zweite = s.seite_anlegen(&mut alex, json!({ "titel": "Archiv" })).await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let menue = w["aufbau"]["menue"].as_array().unwrap();
    assert_eq!((&menue[menue.len() - 2]["id"], &menue[menue.len() - 1]["id"]), (&zweite["id"], &json!("suche")), "{}", w["aufbau"]);
    assert_eq!(menue.iter().find(|e| e["id"] == neu["id"]).unwrap()["zeigen"], false);
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let kopf = nav(&s.website("/").await.text, "hauptnavigation").to_string();
    assert!(kopf.ends_with("<li><a href=\"/archiv/\">Archiv</a></li>\n<li><a href=\"/suche/\">Suche</a></li>\n</ul>\n") && !kopf.contains("Projekte"), "{kopf}");
    let t = s.ok(&mut alex, "text_website_setzen", json!({ "id": neu["id"], "ort": "beitrag" })).await;
    assert_eq!(t["revision"], neu["revision"], "keine neue Revision");
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    assert!(!w["aufbau"]["menue"].to_string().contains(neu["id"].as_str().unwrap()));
}

// ------------------------------------------------------------ Fuß

#[tokio::test]
async fn impressum_und_datenschutz_auf_jeder_seite_in_jedem_theme() {
    let (s, mut alex) = eingerichtet().await;
    // Ohne beide: Pflicht-Hinweis beim Veröffentlichen, das trotzdem geht.
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert_eq!(v["pflicht"], json!([{ "art": "impressum", "zustand": "fehlt" }, { "art": "datenschutz", "zustand": "fehlt" }]));
    let impressum = s.seite_anlegen(&mut alex, json!({ "titel": "Impressum" })).await;
    s.ok(
        &mut alex,
        "website_rahmen_setzen",
        json!({ "impressum": { "seite": impressum["id"] }, "datenschutz": { "url": "https://beispiel.example.org/datenschutz.html" } }),
    )
    .await;
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert_eq!(v["pflicht"], json!([]));
    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(r["pflicht"], json!([]));
    let (t, _, _) = text_mit_bildern(&s, &mut alex, "Hitze", None).await;
    let kat = s.ok(&mut alex, "kategorie_anlegen", json!({ "name": "Stadtklima" })).await;
    let tt = s.ok(&mut alex, "text_lesen", json!({ "id": id(&t) })).await;
    s.ok(&mut alex, "text_speichern", json!({ "id": id(&t), "revision": tt["revision"], "kategorien": [kat["id"]] })).await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let geschuetzt = seite(&w, "/ueber-mich");
    s.seite_aendern(&mut alex, json!({ "id": geschuetzt["id"], "schutz": { "aktiv": true, "passwort": "geheim-123-456" } })).await;
    for theme in ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"] {
        s.ok(&mut alex, "website_theme_setzen", json!({ "theme": theme })).await;
        s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
        for p in ["/", "/blog", "/impressum", "/beitraege/hitze", "/kategorie/stadtklima", "/gibt-es-nicht", "/ueber-mich"] {
            let h = s.website(p).await.text;
            let recht = nav(&h, "fuss-recht");
            assert!(recht.contains("<a href=\"/impressum/\">Impressum</a>"), "{theme} {p}: {recht}");
            assert!(
                recht.contains("<a href=\"https://beispiel.example.org/datenschutz.html\" class=\"extern\" rel=\"noopener noreferrer\">Datenschutzerklärung</a>"),
                "{theme} {p}"
            );
            assert!(!nav(&h, "hauptnavigation").contains("Impressum"), "{theme} {p}: das Impressum steht im Fuß, nicht im Menü");
        }
        let h = s.website("/").await.text;
        let css = s.website(statisch::verweis_mit(&h, "/theme/basis-", ".css").expect("basis.css")).await.text;
        assert!(css.contains(".fuss-recht"), "basis.css gestaltet die Links");
    }
    // Wird die Impressumseite geschützt oder gelöscht, fehlt der Link und der Hinweis erscheint.
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let i = seite(&w, "/impressum");
    s.seite_aendern(&mut alex, json!({ "id": i["id"], "schutz": { "aktiv": true, "passwort": "geheim-123-456" } })).await;
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert_eq!(v["pflicht"], json!([{ "art": "impressum", "zustand": "geschuetzt" }]));
    s.ok(&mut alex, "text_loeschen", json!({ "id": i["id"] })).await;
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert_eq!(v["pflicht"], json!([{ "art": "impressum", "zustand": "geloescht" }]));
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/").await.text;
    assert!(!nav(&h, "fuss-recht").contains("Impressum") && nav(&h, "fuss-recht").contains("Datenschutzerklärung"));
}

/// Der Fuß: „© Jahr Name“ immer, E-Mail und Telefon aus den Angaben nur auf Wunsch; das Logo.
#[tokio::test]
async fn fuss_mit_kontaktangaben_und_logo() {
    let (s, mut alex) = eingerichtet().await;
    let jahr = Zeitpunkt::jetzt().jahr();
    s.ok(&mut alex, "website_angaben_setzen", json!({ "email": "kontakt@example.org", "telefon": "+49 30 1234567" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/").await.text;
    assert!(h.contains(&format!("<p class=\"fuss-name\">© {jahr} Alex Beispiel</p>")), "{h}");
    assert!(!h.contains("fuss-kontakt") && !h.contains("kontakt@example.org"), "ohne Wunsch keine Kontaktangaben");
    let r = s.ok(&mut alex, "website_rahmen_setzen", json!({ "kontaktZeigen": true })).await;
    assert_eq!(r["rahmen"]["kontaktZeigen"], true);
    // Erst mit der Veröffentlichung sichtbar.
    assert!(!s.website("/").await.text.contains("fuss-kontakt"));
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/").await.text;
    assert!(
        h.contains("<p class=\"fuss-kontakt\"><a href=\"mailto:kontakt@example.org\">kontakt@example.org</a><span class=\"fuss-trenner\" aria-hidden=\"true\"> · </span><a href=\"tel:+49301234567\">+49 30 1234567</a></p>"),
        "{h}"
    );
    // Ohne Telefon nur die E-Mail-Adresse.
    s.ok(&mut alex, "website_angaben_setzen", json!({ "telefon": "" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(s.website("/").await.text.contains("<p class=\"fuss-kontakt\"><a href=\"mailto:kontakt@example.org\">kontakt@example.org</a></p>"));

    // Logo: die Datei des Betreibers in ihrer Bildart, nur ohne EXIF; erst nach der
    // Veröffentlichung öffentlich, nur über /medien/.
    let a = mehrteilig(&s, &alex, "/api/website/logo", &[("bild", "logo.jpg", &jpeg_mit_exif())]).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    let logo = a.json["rahmen"]["logo"].clone();
    let sha = logo["sha256"].as_str().unwrap().to_string();
    assert_eq!((logo["breite"].as_u64(), logo["hoehe"].as_u64(), logo["typ"].as_str()), (Some(40), Some(20), Some("image/jpeg")));
    let (typ, daten): (String, Vec<u8>) = sqlx::query_as("SELECT typ, daten FROM website_logos WHERE sha256 = $1").bind(&sha).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(typ, "image/jpeg");
    assert!(daten.starts_with(&[0xFF, 0xD8]), "weiter ein JPEG");
    assert!(!daten.windows(7).any(|w| w == b"KAMERA-") && !daten.windows(4).any(|w| w == b"GPS-"));
    assert_eq!(s.website(&format!("/medien/{sha}")).await.status, StatusCode::NOT_FOUND, "Entwurf");
    assert_eq!(
        mehrteilig(&s, &alex, "/api/website/logo", &[("bild", "x.svg", b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>")]).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/").await.text;
    assert!(
        h.contains(&format!("<a class=\"marke mit-logo\" href=\"/\"><img class=\"logo\" src=\"/medien/{sha}-40.jpg\" alt=\"Alex Beispiel\" width=\"40\" height=\"20\" decoding=\"async\"></a>")),
        "{h}"
    );
    let bild = s.website(&format!("/medien/{sha}-40.jpg")).await;
    assert_eq!(bild.status, StatusCode::OK);
    assert_eq!(bild.koepfe[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(Ausgabe::lesen(&s).await.web[&format!("medien/{sha}-40.jpg")], daten, "dieselben Bytes wie abgelegt");
    // Entfernt: nach der nächsten Veröffentlichung nicht mehr abrufbar.
    s.ok(&mut alex, "website_logo_entfernen", json!({})).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website(&format!("/medien/{sha}-40.jpg")).await.status, StatusCode::NOT_FOUND);
    assert!(!Ausgabe::lesen(&s).await.web.keys().any(|p| p.contains(&sha)));
    assert!(!s.website("/").await.text.contains("mit-logo"));
}

#[tokio::test]
async fn einbettung_und_kontaktformular_verweisen_auf_die_datenschutzerklaerung_aus_kopf_und_fuss() {
    let (s, mut alex) = eingerichtet().await;
    let neu = s
        .seite_anlegen(
            &mut alex,
            json!({ "titel": "Film", "slug": "film", "bloecke": [
        { "id": "vid", "art": "einbettung", "daten": { "adresse": "https://vimeo.com/76979871", "titel": "Ein Film" } },
        { "id": "kf1", "art": "kontaktformular", "daten": { "titel": "Schreib uns" } }
    ] }),)
        .await;
    assert!(neu.get("id").is_some() || neu["seite"].get("id").is_some());
    // Ohne Datenschutzerklärung: Hinweis im Bericht, kein Link an der Einbettung, Hinweis am Formular.
    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(r.to_string().contains("Website › Angaben die Datenschutzerklärung an"), "{r}");
    let h = s.website("/film").await.text;
    assert!(!h.contains("einbettung-datenschutz"), "{h}");
    assert_eq!(s.ok(&mut alex, "website_kontaktformular_lesen", json!({})).await["status"]["datenschutzSeite"], false);
    // Unter Website › Angaben festgelegt (freie Adresse): Einbettung und Formular verlinken sie.
    s.ok(&mut alex, "website_rahmen_setzen", json!({ "datenschutz": { "url": "https://beispiel.example.org/datenschutz.html" } })).await;
    assert_eq!(s.ok(&mut alex, "website_kontaktformular_lesen", json!({})).await["status"]["datenschutzSeite"], true);
    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(!r.to_string().contains("die Datenschutzerklärung an,"), "{r}");
    let h = s.website("/film").await.text;
    assert!(h.contains("<a class=\"einbettung-datenschutz\" href=\"https://beispiel.example.org/datenschutz.html\" rel=\"noopener noreferrer\">"), "{h}");
    // Auch eine Seite (der Link am Formular selbst: `kontaktformular.rs`).
    let ds = s.seite_anlegen(&mut alex, json!({ "titel": "Privatsphäre", "slug": "privatsphaere" })).await;
    let ds_id = ds.get("id").cloned().unwrap_or_else(|| ds["seite"]["id"].clone());
    s.ok(&mut alex, "website_rahmen_setzen", json!({ "datenschutz": { "seite": ds_id } })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/film").await.text;
    assert!(h.contains("<a class=\"einbettung-datenschutz\" href=\"/privatsphaere/\">"), "{h}");
    assert!(!nav(&h, "hauptnavigation").contains("Privatsphäre"), "die Datenschutzerklärung steht nicht im Menü");
}

/// Ohne eigene Reihenfolge stehen die Seiten im Menü der Website wie in der Bearbeitung: nach dem
/// Anlegen, nicht nach dem Datum der Veröffentlichung, und bei gleicher Zeit nicht nach Kennung.
/// Sonst meldete „Veröffentlichen“ eine Änderung am Menü, die es nicht gibt.
#[tokio::test]
async fn menue_ohne_eigene_reihenfolge_wie_in_der_bearbeitung() {
    let (s, mut alex) = eingerichtet().await;
    let erste = s.seite_anlegen(&mut alex, json!({ "titel": "ERSTE-SEITE", "slug": "erste" })).await;
    let zweite = s.seite_anlegen(&mut alex, json!({ "titel": "ZWEITE-SEITE", "slug": "zweite" })).await;
    // Beide zur selben Zeit angelegt; die erste später veröffentlicht als die zweite.
    sqlx::query("UPDATE texte SET erstellt = '2026-12-01T10:00:00.000000Z' WHERE id IN ($1, $2)").bind(id(&erste)).bind(id(&zweite)).execute(&s.z.db).await.unwrap();
    sqlx::query("UPDATE texte SET veroeffentlicht_am = '2026-12-03T10:00:00.000000Z' WHERE id = $1").bind(id(&erste)).execute(&s.z.db).await.unwrap();
    sqlx::query("UPDATE texte SET veroeffentlicht_am = '2026-12-02T10:00:00.000000Z' WHERE id = $1").bind(id(&zweite)).execute(&s.z.db).await.unwrap();
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;

    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let bearbeitung: Vec<String> = w["aufbau"]["menue"].as_array().unwrap().iter().map(id).filter(|i| *i == id(&erste) || *i == id(&zweite)).collect();
    assert_eq!(bearbeitung, [id(&erste), id(&zweite)], "{}", w["aufbau"]);
    let st = letzter_stand(&s).await;
    let oben: Vec<String> = st["kopfmenue"].as_array().unwrap().iter().filter_map(Value::as_str).filter(|i| *i == id(&erste) || *i == id(&zweite)).map(str::to_string).collect();
    assert_eq!(oben, bearbeitung, "{}", st["kopfmenue"]);
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert!(!v["aenderungen"].as_array().unwrap().iter().any(|a| a["art"] == "menue"), "{v}");
}
