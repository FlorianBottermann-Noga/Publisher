//! Unabhängige Sicherheitsprüfung der Fassung 0.1.7 (Vergleichsstand `v0.1.6`).
//!
//! Jeder Test greift direkt über `/api/befehl` und die Upload-Routen an, an der Oberfläche vorbei,
//! und prüft die erzeugte Website (ab 1.0.0 statisch: über die Vorschau und `statisch::Ausgabe`). Der Befund S-2 (fremder Link lädt eine Einbettung ohne Klick) ist
//! behoben; sein Test (`befund_…`) weist nach, dass der Angriff abgewehrt wird, wie die übrigen
//! Tests. Der Befund S-1 (SMTP-Passwort an einen geänderten Server) und die Nachweise des
//! Kontaktformulars entfielen mit 1.0.0: Es gibt keinen Versand über SMTP mehr, und die Website
//! nimmt bis zum Briefkasten keine Nachrichten an (docs/UMBAU.md › 3.2 und 12).

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::statisch::{self, Ausgabe};
use gemeinsam::{Antwort, Browser, Testserver};
use serde_json::{json, Value};

// ------------------------------------------------------------ Hilfen

async fn eingerichtet() -> (Testserver, Browser) {
    gemeinsam::eingerichtet("Stadtklima", "Texte über Stadtklima.").await
}

fn id(v: &Value) -> String { v["id"].as_str().expect("id").to_string() }

fn seite<'a>(w: &'a Value, slug: &str) -> &'a Value {
    w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == slug).unwrap_or_else(|| panic!("keine Seite {slug}"))
}

fn png(b: u32, h: u32, farbe: [u8; 3]) -> Vec<u8> {
    let bild = image::RgbImage::from_pixel(b, h, image::Rgb(farbe));
    let mut aus = Vec::new();
    bild.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

/// Ein mehrteiliger `POST`, mit oder ohne den Kopf der Oberfläche (`X-Publisher-Api`, web.rs).
async fn mehrteilig(s: &Testserver, pfad: &str, felder: &[(&str, &str, &[u8])], api_kopf: bool) -> Antwort {
    let grenze = "----publisher-sicherheit";
    let mut k: Vec<u8> = Vec::new();
    for (name, datei, inhalt) in felder {
        if datei.is_empty() {
            k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes());
        } else {
            k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{datei}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
        }
        k.extend_from_slice(inhalt);
        k.extend_from_slice(b"\r\n");
    }
    k.extend_from_slice(format!("--{grenze}--\r\n").as_bytes());
    let mut r = Request::post(pfad).header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}"));
    if api_kopf { r = r.header("x-publisher-api", "1"); }
    s.anfrage(r.body(Body::from(k)).unwrap()).await
}

async fn bild_hochladen(s: &Testserver, name: &str, farbe: [u8; 3]) -> String {
    let a = mehrteilig(s, "/api/medien", &[("datei", name, &png(600, 400, farbe))], true).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

// ============================================================ Befunde (behoben)

/// S-2: Die Zwei-Klick-Lösung ließ sich mit einem fremden Link umgehen. `?einbettung=<Block>`
/// gab den Rahmen des Anbieters sofort aus, auch wenn der Browser einem Link von einer fremden
/// Website folgte (`Sec-Fetch-Site: cross-site`). Wer so auf die Seite kam, hatte den Hinweis vor
/// dem Laden nie gesehen; sein Browser fragte trotzdem sofort bei YouTube (Google) an.
///
/// Ab 1.0.0 ist die geladene Einbettung eine eigene Seite (`…/einbettung/<block>/`). Nur ein
/// Klick auf der Website selbst öffnet sie (`Sec-Fetch-Site: same-origin`, ohne den Kopf ein
/// `Referer` mit demselben Host); ein Link von außen führt zur Seite ohne Rahmen. Die Vorschau tut
/// das selbst, auf dem Webspace die Regel in `.htaccess` (`htaccess::EINBETTUNG`).
#[tokio::test]
async fn befund_s2_fremder_link_laedt_die_einbettung_ohne_klick() {
    let (s, mut alex) = eingerichtet().await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    s.seite_aendern(&mut alex, json!({ "id": ueber["id"], "bloecke": [
        { "id": "vid", "art": "einbettung", "daten": { "adresse": "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "titel": "Ein Lied" } }
    ] })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    // Die Seite selbst: nur die Vorschau mit dem Link zum Laden (so soll es sein).
    let seite = s.website("/ueber-mich").await.text;
    assert!(!seite.contains("<iframe"), "{seite}");
    // Die Richtlinie der Seite erlaubt den Rahmen (`basis.js` setzt ihn nach dem Klick ein), nur
    // vom Anbieter dieses Blocks.
    assert!(statisch::meta_csp(&seite).unwrap().ends_with("; frame-src https://www.youtube-nocookie.com; upgrade-insecure-requests"), "{seite}");
    assert!(seite.contains("href=\"/ueber-mich/einbettung/vid/#einbettung-vid\""), "{seite}");
    // Der Klick auf der Website: der Rahmen.
    let a = s.vorschau_get_von_hier("/ueber-mich/einbettung/vid/").await;
    assert_eq!(a.status, StatusCode::OK);
    assert!(a.text.contains("<iframe") && a.text.contains("https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ"), "{}", a.text);
    // Ein Link auf einer fremden Website (Forum, E-Mail, Werbung), eine eingetippte Adresse, ein
    // Browser ohne Fetch-Metadaten: jeweils die Seite ohne Rahmen.
    let faelle: [(Option<&str>, Option<&str>); 6] = [
        (Some("cross-site"), Some("https://fremd.example/forum/beitrag")),
        (Some("same-site"), Some("https://www.beispiel.example.org/")),
        (Some("none"), None),
        (Some("SAME-ORIGIN-x"), None),
        (None, Some("https://fremd.example/forum/beitrag")),
        (None, None),
    ];
    for (herkunft, referer) in faelle {
        for pfad in ["/ueber-mich/einbettung/vid/", "/ueber-mich/einbettung/vid"] {
            let mut r = Request::get(pfad).header("sec-fetch-mode", "navigate").header("sec-fetch-dest", "document");
            if let Some(h) = herkunft { r = r.header("sec-fetch-site", h); }
            if let Some(x) = referer { r = r.header(header::REFERER, x); }
            let a = s.vorschau_anfrage(r.body(Body::empty()).unwrap()).await;
            let wo = format!("{pfad} {herkunft:?} {referer:?}");
            assert_eq!(a.status, StatusCode::SEE_OTHER, "{wo}: Rahmen des Anbieters ohne Klick auf der Website: {}", a.text);
            assert_eq!(a.koepfe[header::LOCATION], "/ueber-mich/", "{wo}");
            assert!(!a.text.contains("<iframe"), "{wo}");
        }
    }
    // Auf dem Webspace: dieselbe Regel in `.htaccess`, die Seite mit Rahmen liegt bereit.
    let aus = Ausgabe::lesen(&s).await;
    assert!(aus.text(".htaccess").unwrap().contains(publisher::statik::htaccess::EINBETTUNG));
    assert!(aus.web.contains_key("ueber-mich/einbettung/vid/index.html"));
    for (p, b) in &aus.web {
        if statisch::enthaelt(b, b"<iframe") { assert!(p.contains("/einbettung/"), "Rahmen auf {p}"); }
    }
}

// ============================================================ Nachweise (halten)

// ------------------------------------------------------------ Neue Blöcke, Menü und Fuß

/// Alles, was aus Blöcken, Angaben, dem Menü und dem Fuß kommt, steht nur maskiert in der
/// Website; Adressen mit Schema `javascript:` oder `data:` nimmt der Server gar nicht an.
#[tokio::test]
async fn neue_bloecke_menue_und_fuss_maskieren_alle_daten() {
    let (s, mut alex) = eingerichtet().await;
    let bild = bild_hochladen(&s, "plakat.png", [200, 40, 40]).await;
    // Text mit Zitat, Angaben, Galerie und Einbettung voller Nutzlasten.
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Plakat", "bloecke": [
        { "art": "absatz", "text": "Ein Absatz." },
        { "art": "zitat", "text": "Ein Zitat.", "daten": { "von": "<svg onload=alert(1)>" } },
        { "art": "galerie", "daten": { "spalten": 2, "bilder": [{ "medien": bild, "alt": "\"><script>alert(2)</script>", "unterschrift": "<b onmouseover=alert(3)>x</b>" }] } },
        { "id": "e1", "art": "einbettung", "daten": { "adresse": "https://youtu.be/dQw4w9WgXcQ", "titel": "\"><script>alert(4)</script>" } }
    ], "angaben": [{ "bezeichnung": "<script>alert(5)</script>", "wert": "\"><img src=x onerror=alert(6)>" }] })).await;
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    // Seite mit Link-Liste und Zitat.
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    for falsch in ["javascript:alert(1)", "data:text/html,<script>alert(1)</script>", "//fremd.example", "/\\fremd.example", "vbscript:x", " javascript:alert(1)"] {
        let link = json!([{ "id": "l", "art": "liste", "text": "X", "daten": { "formate": { "t": [{ "art": "link", "von": 0, "bis": 1, "wert": falsch }] } } }]);
        let a = s.befehl(&mut alex, "text_speichern", json!({ "id": ueber["id"], "revision": ueber["revision"], "bloecke": link })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{falsch}: {}", a.text);
        for wo in ["menue", "impressum"] {
            let a = if wo == "menue" {
                s.befehl(&mut alex, "website_menue_setzen", json!({ "reihenfolge": [falsch] })).await
            } else {
                s.befehl(&mut alex, "website_rahmen_setzen", json!({ "impressum": { "url": falsch } })).await
            };
            assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{wo} {falsch}: {}", a.text);
        }
    }
    s.seite_aendern(&mut alex, json!({ "id": ueber["id"], "titel": "<script>alert(12)</script>", "bloecke": [
        { "id": "z1", "art": "zitat", "daten": { "text": "Gesagt.", "von": "<img src=x onerror=alert(7)>" } },
        { "id": "l1", "art": "links", "daten": { "titel": "<script>alert(8)</script>", "text": "<i>t</i>", "links": [
            { "beschriftung": "<script>alert(9)</script>", "adresse": "/kontakt?x=\"><script>alert(10)</script>" },
            { "beschriftung": "Fremd", "adresse": "https://beispiel.example.org/\"onmouseover=alert(11)" }
        ] } }
    ] })).await;
    // Menü (der Titel der Seite oben) und Fuß (Name der Website, Kontaktangaben) mit Nutzlasten.
    s.ok(&mut alex, "website_grunddaten_setzen", json!({ "name": "<script>alert(15)</script> Alex" })).await;
    for falsch in ["kontakt@example.org\"><script>alert(16)</script>", "javascript:alert(17)@example.org"] {
        assert_eq!(s.befehl(&mut alex, "website_angaben_setzen", json!({ "email": falsch })).await.status, StatusCode::UNPROCESSABLE_ENTITY, "{falsch}");
    }
    assert_eq!(s.befehl(&mut alex, "website_angaben_setzen", json!({ "telefon": "javascript:alert(13)" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    s.ok(&mut alex, "website_angaben_setzen", json!({ "email": "kontakt@example.org" })).await;
    s.ok(&mut alex, "website_rahmen_setzen", json!({ "kontaktZeigen": true, "sozial": [{ "plattform": "mastodon", "url": "https://beispiel.example.org/@alex" }] })).await;
    for url in ["https://beispiel.example.org/@alex\"onmouseover=alert(18)", "http://beispiel.example.org/@alex", "javascript:alert(19)"] {
        let a = s.befehl(&mut alex, "website_rahmen_setzen", json!({ "sozial": [{ "plattform": "mastodon", "url": url }] })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{url}: {}", a.text);
    }
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;

    let roh = ["<script>alert", "<svg onload", "<img src=x", "<b onmouseover", "\"onmouseover", "<i>t</i>", "href=\"javascript:", "mailto:javascript", "tel:javascript"];
    let slug = t["slug"].as_str().unwrap();
    let seiten = ["/".to_string(), "/ueber-mich/".into(), format!("/beitraege/{slug}/"), format!("/beitraege/{slug}/einbettung/e1/"), "/feed.xml".into()];
    for p in &seiten {
        let h = s.vorschau_get_von_hier(p).await.text;
        assert!(h.len() > 200, "{p}: {h}");
        for r in roh { assert!(!h.contains(r), "{r} unmaskiert auf {p}:\n{h}"); }
        // Skripte nur die eigenen, eingebunden über `src`.
        assert_eq!(h.matches("<script").count(), h.matches("<script src=\"/theme/").count(), "{p}");
        if p.ends_with('/') && !p.contains("/einbettung/") { statisch::csp_pruefen(&h, p); }
    }
    // Keine Seite der Website trägt eine Nutzlast unmaskiert (auch Kategorien, Suche, Sitemap).
    let aus = Ausgabe::lesen(&s).await;
    for (p, b) in aus.web.iter().filter(|(p, _)| p.ends_with(".html") || p.ends_with(".xml")) {
        for r in roh { assert!(!statisch::enthaelt(b, r.as_bytes()), "{r} unmaskiert in {p}"); }
    }
    let start = s.website("/").await.text;
    assert!(start.contains("&lt;script&gt;alert(15)&lt;/script&gt;"), "{start}");
    assert!(start.contains("<a href=\"/ueber-mich/\">&lt;script&gt;alert(12)&lt;/script&gt;</a>"), "der Titel im Menü maskiert: {start}");
    assert!(start.contains("<a href=\"mailto:kontakt@example.org\">"), "{start}");
}

/// Logo hochladen nur mit dem Kopf der Oberfläche (ab 1.0.0 an Stelle von Anmeldung, zweitem
/// Faktor und CSRF-Nachweis, web.rs); ein Entwurf ist öffentlich nicht abrufbar.
#[tokio::test]
async fn logo_nur_mit_api_kopf_und_entwurf_nicht_oeffentlich() {
    let (s, mut alex) = eingerichtet().await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let a = mehrteilig(&s, "/api/website/logo", &[("art", "", b"haupt"), ("bild", "logo.png", &png(40, 20, [10, 20, 30]))], true).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    let sha = a.json["rahmen"]["logo"]["sha256"].as_str().unwrap().to_string();
    let pfad = format!("/api/website/logo/{sha}");
    // Ohne den Kopf (etwa ein fremdes Formular): abgewiesen, das Logo bleibt.
    let a = mehrteilig(&s, "/api/website/logo", &[("bild", "x.png", &png(8, 8, [1, 2, 3]))], false).await;
    assert_eq!(a.status, StatusCode::FORBIDDEN, "ohne Kopf: {}", a.text);
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    assert!(w.to_string().contains(&sha), "das Logo bleibt: {w}");
    // Die Bearbeitung liest den Entwurf des Logos.
    assert_eq!(s.get(&alex, &pfad).await.status, StatusCode::OK);
    // Unveröffentlicht: Die erzeugte Website kennt es nicht, unter keinem Namen.
    let aus = Ausgabe::lesen(&s).await;
    assert!(!aus.web.keys().any(|p| p.contains(&sha)), "{:?}", aus.web.keys().collect::<Vec<_>>());
    assert_eq!(aus.wo(sha.as_bytes()), None);
    for p in [format!("/medien/{sha}-40.png"), format!("/medien/{sha}.png"), format!("/medien/{sha}")] {
        assert_eq!(s.website(&p).await.status, StatusCode::NOT_FOUND, "{p}");
    }
    // Veröffentlicht: als Kopie mit Breite im Namen.
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website("/").await.text;
    let logo = statisch::verweis(&h, &format!("/medien/{sha}-")).unwrap_or_else(|| panic!("Logo auf der Startseite: {h}")).to_string();
    assert_eq!(logo, format!("/medien/{sha}-40.png"));
    let r = s.website(&logo).await;
    assert_eq!((r.status, r.koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, "image/png"));
}

/// Ein Bild der Bibliothek in der Galerie eines Texts wird erst mit der Veröffentlichung
/// öffentlich, als Kopie; vorher gibt es davon nichts unter `/medien/`.
#[tokio::test]
async fn galerie_erst_mit_der_veroeffentlichung() {
    let (s, mut alex) = eingerichtet().await;
    let bild = bild_hochladen(&s, "familie.png", [10, 200, 10]).await;
    let galerie = json!({ "titel": "Kims Galerie", "bloecke": [{ "art": "galerie", "daten": { "bilder": [{ "medien": bild }] } }] });
    let t = s.ok(&mut alex, "text_anlegen", galerie).await;
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    let dateien = || std::fs::read_dir(s.z.konfig.daten.join("oeffentlich")).map(|d| d.filter_map(|e| e.ok()).filter(|e| !e.file_name().to_string_lossy().starts_with('.')).count()).unwrap_or(0);
    assert_eq!(dateien(), 0, "vor der Veröffentlichung keine öffentliche Kopie");
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(dateien() > 0, "mit der Veröffentlichung öffentliche Kopien");
}

/// Filter nehmen keine eingeschleusten Ausdrücke an: Unbekannte Typgruppen lehnt der Server ab.
#[tokio::test]
async fn typgruppe_ohne_einschleusung() {
    let (s, mut alex) = eingerichtet().await;
    bild_hochladen(&s, "bild.png", [1, 2, 3]).await;
    for g in ["bild' OR '1'='1", "bild;--", "BILD", "bild ", "%", "image/png"] {
        let a = s.befehl(&mut alex, "bibliothek_liste", json!({ "typgruppe": g })).await;
        if g.trim() == "bild" {
            assert_eq!(a.status, StatusCode::OK, "{g:?}");
        } else {
            assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{g:?}: {}", a.text);
        }
    }
}

/// Bildausschnitt: nur Zahlen von 0 bis 100 kommen in den Seitenstil (ab 1.0.0
/// `theme/website-<sha>.css`); was anderes ankommt, lehnt der Server ab.
#[tokio::test]
async fn bildausschnitt_nimmt_nur_zahlen() {
    let (s, mut alex) = eingerichtet().await;
    let bild = bild_hochladen(&s, "hof.png", [90, 90, 200]).await;
    for f in [json!({ "x": 101, "y": 0 }), json!({ "x": -1, "y": 0 }), json!({ "x": "50%;}body{display:none", "y": 0 }), json!({ "x": 1.5, "y": 2 }), json!("10 20")] {
        let a = s.befehl(&mut alex, "bibliothek_fokus_setzen", json!({ "id": bild, "fokus": f })).await;
        assert!(a.status == StatusCode::UNPROCESSABLE_ENTITY || a.status == StatusCode::BAD_REQUEST, "{f}: {} {}", a.status, a.text);
    }
    let d = s.ok(&mut alex, "bibliothek_datei_angaben", json!({ "id": bild })).await;
    assert_eq!(d["fokus"], Value::Null, "nichts gespeichert");
}
