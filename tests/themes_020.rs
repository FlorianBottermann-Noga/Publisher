//! Die sechs kuratierten Themes (docs/VEREINFACHUNG.md, Etappe 3, V3/E30), je mit einem Aussehen:
//!
//! - Theme-Metadaten vom Server (`website_lesen.themes`): Sentimental, Linie, Satz und Fluss; die
//!   Kennungen der entfallenen Themes (Blatt, Raster, Folio, „baldruin“, „noga“) nimmt der Kern
//!   nicht mehr an.
//! - Ältere Stände mit einem entfallenen oder unbekannten Theme (mit oder ohne das alte Feld
//!   `gestaltung`) zeichnet die Website im Standard-Theme; kein Theme bringt ein Skript mit.
//! - Das Theme im Entwurf, öffentlich erst mit der Veröffentlichung.
//! - Vorschau des Entwurfs mit dem Renderer der Website (ab 1.0.0 `/_entwurf/…` in der Herkunft
//!   der Vorschau): privat und nicht indexiert, Bilder des Entwurfs nur dort; bei gleichem Stand
//!   dieselben Bilder, Ausschnitte und Proportionen wie öffentlich.

use crate::gemeinsam;

use axum::http::{header, StatusCode};
use gemeinsam::statisch::{self, Ausgabe};
use gemeinsam::{Browser, Testserver};
use serde_json::{json, Value};

// ------------------------------------------------------------ Hilfen

async fn eingerichtet() -> (Testserver, Browser) {
    gemeinsam::eingerichtet("Alex Beispiel", "Grafik und Illustration.").await
}

fn id(v: &Value) -> String { v["id"].as_str().expect("id").to_string() }

fn seite<'a>(w: &'a Value, slug: &str) -> &'a Value {
    w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == slug).unwrap_or_else(|| panic!("keine Seite {slug}"))
}

/// Ein ruhiges Testbild: Fläche, Streifen und ein Kreis in den Farben `a` und `b`, je Aufruf
/// anders (`n`), damit die Bibliothek keine gleichen Dateien zusammenlegt.
fn bild(breite: u32, hoehe: u32, a: [u8; 3], b: [u8; 3], n: u8) -> Vec<u8> {
    let (cx, cy, r) = (breite as f32 * 0.62, hoehe as f32 * 0.38, breite.min(hoehe) as f32 * 0.22);
    let img = image::RgbImage::from_fn(breite, hoehe, |x, y| {
        let (xf, yf) = (x as f32, y as f32);
        if (xf - cx).powi(2) + (yf - cy).powi(2) < r * r { return image::Rgb(b); }
        let streifen = ((x + y + u32::from(n) * 7) / 24) % 5 == 0;
        let t = y as f32 / hoehe as f32;
        let mischen = |i: usize| (f32::from(a[i]) * (1.0 - t * 0.35) + f32::from(b[i]) * t * 0.35) as u8;
        if streifen { image::Rgb([mischen(0).saturating_sub(18), mischen(1).saturating_sub(18), mischen(2).saturating_sub(18)]) } else { image::Rgb([mischen(0), mischen(1), mischen(2).wrapping_add(n % 3)]) }
    });
    let mut aus = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: Vec<u8>) -> String {
    use axum::body::Body;
    use axum::http::Request;
    let grenze = "----publisher-themes-020";
    let mut k: Vec<u8> = Vec::new();
    k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
    k.extend_from_slice(&inhalt);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    // Uploads sind ändernde Anfragen: nur mit dem Kopf der eigenen Oberfläche.
    let mut r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() { r = r.header(header::COOKIE, c); }
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

async fn veroeffentlichter_text(s: &Testserver, b: &mut Browser, args: Value) -> Value {
    let t = s.ok(b, "text_anlegen", args).await;
    s.ok(b, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    t
}

async fn letzter_stand(s: &Testserver) -> Value {
    sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap()
}

/// Was die Beispielwebsite enthält (Kennungen für die Tests).
#[allow(dead_code)]
struct Beispiel {
    fabel: Value,
    maulwurf: Value,
    entwurf: Value,
    /// Hochformat (560 × 800), erstes Bild des Texts „Fabelsalat“.
    poster: String,
    /// Bild, das nur im Entwurf einer Seite steht (noch nicht öffentlich).
    nur_entwurf: String,
}

/// Eine Website für jedes Theme: Kacheln auf der Startseite (eine davon mit einem anderen als
/// dem ersten Bild ihres Texts), Texte mit Bildern verschiedener Formate, Angaben und Kategorien,
/// ein Text ohne Bild, ein Werkstattbericht, ein Entwurf, Galerien, Seiten
/// „Über mich“, Presse, Impressum und Datenschutz, das Kopfmenü, die E-Mail-Adresse im Fuß,
/// Social Media, Englisch als zweite Sprache, genug Texte zum Blättern; dann veröffentlicht.
async fn beispiel(s: &Testserver, alex: &mut Browser, theme: &str) -> Beispiel {
    let illustration = s.ok(alex, "kategorie_anlegen", json!({ "name": "Illustration" })).await;
    let grafik = s.ok(alex, "kategorie_anlegen", json!({ "name": "Grafikdesign" })).await;

    let p1 = hochladen(s, alex, "Fabelsalat Plakat.png", bild(560, 800, [214, 92, 64], [36, 52, 92], 1)).await;
    let p2 = hochladen(s, alex, "Fabelsalat Detail.png", bild(900, 600, [238, 198, 92], [70, 40, 30], 2)).await;
    let p3 = hochladen(s, alex, "Fabelsalat Skizze.png", bild(700, 700, [120, 160, 140], [30, 50, 40], 3)).await;
    let m1 = hochladen(s, alex, "Mole Hole Hefte.png", bild(960, 720, [70, 110, 170], [240, 220, 180], 4)).await;
    let m2 = hochladen(s, alex, "Mole Hole Seite.png", bild(600, 860, [190, 190, 200], [20, 20, 30], 5)).await;
    let e1 = hochladen(s, alex, "Atelier Wand.png", bild(1200, 640, [150, 120, 100], [250, 245, 235], 6)).await;
    for (m, alt) in [(&p1, "Plakat „Fabelsalat“ mit Fuchs und Rabe"), (&m1, "Vier Comichefte nebeneinander"), (&p2, "Rabe mit Käse")] {
        s.ok(alex, "bibliothek_angaben_setzen", json!({ "id": m, "beschreibung": alt })).await;
    }
    // Ein Bildausschnitt: in Kacheln mit festem Format zählt er (gleich in Vorschau und Website).
    s.ok(alex, "bibliothek_fokus_setzen", json!({ "id": m1, "fokus": { "x": 30, "y": 40 } })).await;
    let fabel = veroeffentlichter_text(s, alex, json!({
        "titel": "Fabelsalat", "beschreibung": "Plakat und Illustrationen für ein Lesefest mit Fabeln.",
        "kategorien": [illustration["id"], grafik["id"]],
        "angaben": [{ "bezeichnung": "Auftraggeber", "wert": "Stadtbibliothek Beispielstadt" }, { "bezeichnung": "Format", "wert": "A1, Siebdruck" }, { "bezeichnung": "Leer", "wert": "" }],
        "bloecke": [
            { "art": "abbildung", "text": "Das Plakat im Format A1.", "daten": { "medien": p1 } },
            { "art": "abbildung", "text": "Ausschnitt: der Rabe.", "daten": { "medien": p2, "alt": "Ausschnitt: Rabe mit Käse" } },
            { "art": "absatz", "text": "Für das Lesefest entstanden ein Plakat, Postkarten und Illustrationen für die Ausstellung im Lesesaal." },
            { "art": "abbildung", "text": "", "daten": { "medien": p3, "alt": "Bleistiftskizze des Fuchses" } }
        ]
    })).await;
    let maulwurf = veroeffentlichter_text(s, alex, json!({
        "titel": "From the Mole Hole", "beschreibung": "Ein Comic in vier Heften über das Leben unter der Wiese.",
        "kategorien": [illustration["id"]],
        "bloecke": [
            { "art": "abbildung", "text": "", "daten": { "medien": m1 } },
            { "art": "absatz", "text": "Vier Hefte, je 24 Seiten, gedruckt auf Recyclingpapier." },
            { "art": "galerie", "id": "g1", "daten": { "spalten": 2, "bilder": [{ "medien": m2, "alt": "Eine Comicseite", "unterschrift": "Heft 2, Seite 7" }, { "medien": p3, "alt": "Skizze" }] } },
            { "art": "zitat", "text": "Ein Maulwurf sieht mehr, als man denkt.", "daten": { "von": "Kim Beispiel" } }
        ]
    })).await;
    veroeffentlichter_text(s, alex, json!({ "titel": "Notizen zum Zeichnen", "beschreibung": "Gedanken ohne Bild.", "kategorien": [grafik["id"]], "bloecke": [{ "art": "absatz", "text": "Nur Text." }] })).await;
    veroeffentlichter_text(s, alex, json!({ "titel": "Werkstattbericht", "beschreibung": "Mit maschineller Hilfe gekürzt.", "kategorien": [grafik["id"]], "bloecke": [{ "art": "abbildung", "text": "Die Werkstatt.", "daten": { "medien": e1 } }, { "art": "absatz", "text": "Wie ein Plakat entsteht." }] })).await;
    // Genug weitere Texte, damit die Blogübersicht in „Atelier“ blättert (12 je Seite).
    for n in 1..=10 {
        let m = hochladen(s, alex, &format!("Serie {n}.png"), bild(if n % 3 == 0 { 600 } else { 840 }, if n % 3 == 0 { 800 } else { 560 }, [60 + n as u8 * 12, 120, 180 - n as u8 * 9], [250, 240, 230], 10 + n as u8)).await;
        veroeffentlichter_text(s, alex, json!({ "titel": format!("Serie {n}"), "kategorien": [grafik["id"]], "bloecke": [{ "art": "abbildung", "text": "", "daten": { "medien": m } }] })).await;
    }
    let entwurf = s.ok(alex, "text_anlegen", json!({ "titel": "ENTWURF-THEMES", "kategorien": [illustration["id"]], "bloecke": [{ "art": "abbildung", "daten": { "medien": p2 } }] })).await;
    let nur_entwurf = hochladen(s, alex, "Nur im Entwurf.png", bild(800, 500, [30, 90, 60], [220, 230, 210], 40)).await;

    let w = s.ok(alex, "website_lesen", json!({})).await;
    let start = seite(&w, "/");
    s.seite_aendern(alex, json!({ "id": start["id"], "bloecke": [{ "id": "t1", "art": "textliste", "text": "" }] })).await;
    let ueber = seite(&w, "/ueber-mich");
    let kontakt = seite(&w, "/kontakt");
    s.seite_aendern(alex, json!({ "id": ueber["id"], "titel": "Über mich", "bloecke": [
        { "id": "u1", "art": "text", "daten": { "titel": "Über mich", "text": "Ich zeichne Plakate, Buchcover und Comics.\n\nSeit 2019 selbstständig in Beispielstadt." } },
        { "id": "u2", "art": "zitat", "daten": { "text": "Zeichnen heißt genau hinsehen.", "von": "Alex Beispiel" } },
        { "id": "u3", "art": "galerie", "daten": { "titel": "Ausstellungen", "spalten": 3, "bilder": [{ "medien": p1, "alt": "Plakat" }, { "medien": m1, "alt": "Hefte" }, { "medien": p2, "alt": "Detail" }] } }
    ] })).await;
    let presse = s.seite_anlegen(alex, json!({ "titel": "Presse", "navigation": "keine", "bloecke": [{ "id": "pr1", "art": "text", "daten": { "titel": "Presse", "text": "Pressebilder auf Anfrage." } }] })).await;
    let impressum = s.seite_anlegen(alex, json!({ "titel": "Impressum", "navigation": "keine", "bloecke": [{ "id": "i1", "art": "text", "daten": { "titel": "Impressum", "text": "Alex Beispiel, Musterstraße 1, 00000 Beispielstadt." } }] })).await;
    let datenschutz = s.seite_anlegen(alex, json!({ "titel": "Datenschutz", "navigation": "keine", "bloecke": [{ "id": "d1", "art": "text", "daten": { "titel": "Datenschutzerklärung", "text": "Diese Website setzt keine Cookies zur Wiedererkennung." } }] })).await;
    // Das Kopfmenü in eigener Reihenfolge (ab Etappe 4b ohne Unterpunkte, Kategorien und Fußmenü).
    let blog = seite(&w, "/blog");
    s.ok(alex, "website_menue_setzen", json!({ "reihenfolge": [blog["id"], ueber["id"], id(&presse), kontakt["id"], "suche"], "aus": [] })).await;
    s.ok(alex, "website_angaben_setzen", json!({ "email": "alex@example.org" })).await;
    s.ok(alex, "website_rahmen_setzen", json!({
        "kontaktZeigen": true,
        "impressum": { "seite": impressum["id"] }, "datenschutz": { "seite": datenschutz["id"] },
        "sozial": [{ "plattform": "instagram", "url": "https://instagram.example/alex" }]
    })).await;
    s.ok(alex, "website_theme_setzen", json!({ "theme": theme })).await;
    s.ok(alex, "website_veroeffentlichen", json!({})).await;
    Beispiel { fabel, maulwurf, entwurf, poster: p1, nur_entwurf }
}

/// Die strenge CSP einer erzeugten Seite (`statisch::csp_pruefen`); Skripte nur aufgeschoben.
fn csp_pruefen(a: &gemeinsam::Antwort, wo: &str) {
    statisch::csp_pruefen(&a.text, wo);
    for s in a.text.match_indices("<script").map(|(i, _)| &a.text[i..i + a.text[i..].find('>').unwrap()]) {
        assert!(s.contains(" defer"), "{wo}: {s}");
    }
}

/// Die Richtlinie einer Seite des Entwurfs: im Dokument wie im Web-Ordner (`<meta>`, keine
/// Inline-Stile, -Skripte oder Handler, Skripte nur aus den Theme-Dateien, die hier unter
/// `/_entwurf/theme/` liegen), im Kopf dieselbe mit `frame-ancestors` der Werkstatt.
fn csp_pruefen_entwurf(a: &gemeinsam::Antwort, wo: &str) {
    statisch::csp_pruefen(&a.text.replace(" src=\"/_entwurf/theme/", " src=\"/theme/"), wo);
    let meta = statisch::meta_csp(&a.text).unwrap();
    let kopf = a.koepfe.get(header::CONTENT_SECURITY_POLICY).and_then(|v| v.to_str().ok()).unwrap_or_else(|| panic!("{wo}: keine CSP"));
    let (vor, nach) = meta.split_once("; object-src").unwrap();
    assert!(kopf.starts_with(&format!("{vor}; frame-ancestors ")) && kopf.contains(&format!("; object-src{nach}")) && !kopf.contains("upgrade-insecure-requests"), "{wo}: {kopf} / {meta}");
    for s in a.text.match_indices("<script").map(|(i, _)| &a.text[i..i + a.text[i..].find('>').unwrap()]) {
        assert!(s.contains(" src=\"/_entwurf/theme/") && s.contains(" defer"), "{wo}: {s}");
    }
}

/// Die `<img>`-Elemente einer Seite in ihrer Reihenfolge, ohne Adressen (die Vorschau nennt das
/// Bild nach dem Hash des Originals, die Website nach dem der Datei ohne Metadaten): Klassen
/// (Ausschnitt, Seitenverhältnis), Breite, Höhe, Alternativtext, Laden. Ein `srcset` gibt es ab
/// 1.0.0 weder hier noch dort.
fn bilder_ohne_adressen(h: &str) -> Vec<String> {
    fn ohne(tag: &str, attr: &str) -> String {
        match tag.find(&format!(" {attr}=\"")) {
            Some(i) => {
                let rest = &tag[i + attr.len() + 3..];
                format!("{}{}", &tag[..i], &rest[rest.find('"').map(|e| e + 1).unwrap_or(rest.len())..])
            }
            None => tag.to_string(),
        }
    }
    h.match_indices("<img ").map(|(i, _)| ohne(&h[i..i + h[i..].find('>').unwrap()], "src")).collect()
}


/// Die Stildatei der erzeugten Website (eigene Farben, Ausschnitte, Seitenverhältnisse), die eine
/// Seite einbindet.
async fn website_stil(s: &Testserver, h: &str) -> String { s.website(statisch::verweis(h, "/theme/website-").expect("Stildatei der Website")).await.text }

/// Die Theme-Dateien eines gebauten Stands (`theme/<name>-<sha>.<endung>` ohne Prüfsumme und Basis).
fn theme_dateien(aus: &Ausgabe) -> Vec<String> {
    let mut v: Vec<String> = aus
        .web
        .keys()
        .filter_map(|p| p.strip_prefix("theme/"))
        .filter(|p| !p.contains('/'))
        .filter_map(|p| { let (stamm, endung) = p.rsplit_once('.')?; Some(format!("{}.{endung}", stamm.rsplit_once('-')?.0)) })
        .filter(|p| !["basis.css", "basis.js", "textbausteine.css", "website.css", "suche.js", "entschluesseln.js"].contains(&p.as_str()))
        .collect();
    v.sort();
    v
}

// ------------------------------------------------------------ Sechs Themes und Metadaten

#[tokio::test]
async fn sechs_themes_und_metadaten_vom_server() {
    let (s, mut alex) = eingerichtet().await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let themes = w["themes"].as_array().expect("themes");
    let kennungen: Vec<&str> = themes.iter().map(|t| t["kennung"].as_str().unwrap()).collect();
    assert_eq!(kennungen, ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"]);
    // Ab dem Website-Baukasten nennt jedes Theme die Angaben des eigenen Designs, die es kennt.
    assert_eq!(themes[2], json!({ "kennung": "satz", "name": "Satz", "beschreibung": "th_satz", "design": ["kopfschrift", "textschrift", "ecken", "knoepfe", "abstand", "breite", "kopf"], "dunkel": false }));
    assert_eq!(themes[0]["dunkel"], true, "Sentimental hat eine dunkle Fassung");
    assert_eq!(w["theme"], "sentimental", "das Standard-Theme neuer Installationen");
    assert!(w.get("gestaltung").is_none() && w.get("themeOptionen").is_none(), "{w}");
    assert_eq!(w["vorschau"], format!("{}/_entwurf", s.z.konfig.herkunft.vorschau));
    assert_eq!(w["vorschauWebsite"], s.z.konfig.herkunft.vorschau);

    assert_eq!(s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "satz" })).await, json!({ "theme": "satz" }));
    assert_eq!(s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "fluss" })).await, json!({ "theme": "fluss" }));
    for name in ["noga", "baldruin", "blatt", "Satz", "barock"] {
        assert_eq!(s.befehl(&mut alex, "website_theme_setzen", json!({ "theme": name })).await.status, StatusCode::UNPROCESSABLE_ENTITY, "{name}: entfallen oder unbekannt");
    }
    // Ohne den Kopf der Oberfläche (statt des früheren CSRF-Nachweises): abgewiesen.
    let ohne = axum::http::Request::post("/api/befehl")
        .header(header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(json!({ "name": "website_theme_setzen", "argumente": { "theme": "linie" } }).to_string()))
        .unwrap();
    assert_eq!(s.anfrage(ohne).await.status, StatusCode::FORBIDDEN);
    assert_eq!(s.ok(&mut alex, "website_lesen", json!({})).await["theme"], "fluss", "abgewiesene Versuche ändern nichts");
    // Im Protokoll: zwei Änderungen, fünf abgewiesene Versuche; der Versuch ohne Kopf erreicht den
    // Befehl nicht.
    let p = gemeinsam::protokoll(&s, "website_theme_setzen").await;
    assert_eq!(p.iter().filter(|e| e.1 == "erfolgreich").count(), 2, "{p:?}");
    assert_eq!(p.iter().filter(|e| e.1 == "fehlgeschlagen").count(), 5, "{p:?}");
}

// ------------------------------------------------------------ Ältere Stände und Dateien

#[tokio::test]
async fn alte_staende_im_standard_theme() {
    let (s, mut alex) = eingerichtet().await;
    beispiel(&s, &mut alex, "satz").await;
    let st = letzter_stand(&s).await;
    assert!(st["website"].get("gestaltung").is_none(), "{}", st["website"]);
    assert_eq!(st["website"]["theme"], "satz");
    // Stände, wie frühere Fassungen sie schrieben (mit oder ohne `gestaltung`), mit entfallenen
    // und unbekannten Kennungen: im Standard-Theme, ohne Skript eines Themes.
    let mut alt = st.clone();
    for (theme, gestaltung, erwartet) in [
        ("baldruin", None, "sentimental"),
        ("noga", Some(1), "sentimental"),
        ("blatt", Some(9), "sentimental"),
        ("barock", Some(2), "sentimental"),
        ("linie", Some(2), "linie"),
    ] {
        alt["website"]["theme"] = json!(theme);
        match gestaltung {
            Some(g) => alt["website"]["gestaltung"] = json!(g),
            None => { alt["website"].as_object_mut().unwrap().remove("gestaltung"); }
        }
        sqlx::query("INSERT INTO veroeffentlichungen (nummer, inhalt) VALUES ((SELECT MAX(nummer) + 1 FROM veroeffentlichungen), $1)").bind(alt.to_string()).execute(&s.z.db).await.unwrap();
        s.neu_bauen().await;
        let a = s.website("/").await;
        assert_eq!(a.status, StatusCode::OK, "{theme} {gestaltung:?}");
        assert!(a.text.contains(&format!("<body class=\"theme-{erwartet}\">")), "{theme} {gestaltung:?}: {}", &a.text[..a.text.find("<body").unwrap() + 60]);
        let aus = Ausgabe::lesen(&s).await;
        assert_eq!(theme_dateien(&aus), [format!("{erwartet}.css")], "{theme} {gestaltung:?}");
        assert!(aus.web.keys().all(|p| !p.contains(theme) || theme == "linie"), "{theme} {gestaltung:?}");
    }
    // Keine fremden Quellen in den Stylesheets der Themes.
    for d in &publisher::website::themes::DEFINITIONEN {
        let css = d.stil.eingebaut;
        assert!(!css.contains("@import") && !css.contains("url(http"), "{}", d.kennung);
    }
}

// ------------------------------------------------------------ Theme erst mit der Veröffentlichung

#[tokio::test]
async fn theme_wirkt_erst_mit_der_veroeffentlichung() {
    let (s, mut alex) = eingerichtet().await;
    beispiel(&s, &mut alex, "linie").await;
    let vorher = s.website("/").await.text;
    assert!(vorher.contains("<body class=\"theme-linie\">"), "{vorher}");
    s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "satz" })).await;
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert_eq!(v["aenderungen"], json!([{ "art": "theme", "titel": "satz" }]), "{v}");
    assert_eq!(s.website("/").await.text, vorher, "der Entwurf ändert die Website nicht");
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let nachher = s.website("/").await;
    csp_pruefen(&nachher, "/");
    let h = &nachher.text;
    assert!(h.contains("<body class=\"theme-satz\">") && statisch::verweis_mit(h, "/theme/satz-", ".css").is_some(), "{h}");
    assert_eq!(theme_dateien(&Ausgabe::lesen(&s).await), ["satz.css"]);
    // Zurück: wieder genau die Ausgabe von vorher.
    s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "linie" })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website("/").await.text, vorher);
}

// ------------------------------------------------------------ Vorschau des Entwurfs

/// Hell oder dunkel: Die Vorschau zeigt die Fassung, die die Oberfläche wählt (`?farbmodus=`),
/// unabhängig vom Gerät, auf allen Seiten beider Vorschauen, bis eine andere Wahl kommt. Die
/// Website selbst bekommt davon nichts.
#[tokio::test]
async fn vorschau_hell_oder_dunkel_nach_wahl() {
    let (s, mut alex) = eingerichtet().await;
    beispiel(&s, &mut alex, "sentimental").await;
    let modus = |h: &str| h.find("<html").map(|i| h[i..].split('>').next().unwrap_or("").to_string()).unwrap_or_default();
    assert!(!modus(&s.vorschau_get("/_entwurf/").await.text).contains("data-farbmodus"), "ohne Wahl wie das Gerät");
    let dunkel = s.vorschau_get("/_entwurf/?farbmodus=dunkel").await;
    assert_eq!(dunkel.status, StatusCode::OK);
    assert!(dunkel.text.contains("<html data-farbmodus=\"dunkel\" lang="), "{}", modus(&dunkel.text));
    // Gemerkt: auch Seiten ohne den Wert (Links in der Vorschau) und die erzeugte Website.
    assert!(modus(&s.vorschau_get("/_entwurf/").await.text).contains("data-farbmodus=\"dunkel\""));
    assert!(modus(&s.vorschau_get("/").await.text).contains("data-farbmodus=\"dunkel\""), "die veröffentlichte Fassung");
    assert!(modus(&s.vorschau_get("/_entwurf/?farbmodus=hell").await.text).contains("data-farbmodus=\"hell\""));
    assert!(modus(&s.vorschau_get("/").await.text).contains("data-farbmodus=\"hell\""));
    // Ein anderer Wert hebt die Wahl auf; nur `<html` bekommt das Attribut, sonst nichts.
    let dunkel = s.vorschau_get("/_entwurf/?farbmodus=dunkel").await.text;
    let geraet = s.vorschau_get("/_entwurf/?farbmodus=geraet").await.text;
    assert!(!geraet.contains("data-farbmodus"), "{}", modus(&geraet));
    assert_eq!(dunkel.replacen(" data-farbmodus=\"dunkel\"", "", 1), geraet);
    assert!(!modus(&s.website("/").await.text).contains("data-farbmodus"));
    // Die Dateien der Website selbst kennen die Wahl nicht; das Theme hat beide Wege.
    let aus = Ausgabe::lesen(&s).await;
    assert!(aus.web.iter().all(|(p, b)| !String::from_utf8_lossy(b).contains("data-farbmodus=") || p.ends_with(".css")));
    let css = aus.web.iter().find(|(p, _)| p.starts_with("theme/sentimental-")).map(|(_, b)| String::from_utf8_lossy(b).to_string()).expect("Stylesheet des Themes");
    assert!(css.contains("@media (prefers-color-scheme: dark)") && css.contains(":root:where([data-farbmodus=\"dunkel\"])"));
}

#[tokio::test]
async fn vorschau_privat_und_ohne_index() {
    let (s, mut alex) = eingerichtet().await;
    let b = beispiel(&s, &mut alex, "fluss").await;
    // Ein Bild nur im Entwurf einer Seite und eine Änderung, die noch niemand veröffentlicht hat.
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let presse = seite(&w, "/presse");
    s.seite_aendern(&mut alex, json!({ "id": presse["id"], "bloecke": [
        { "id": "pr1", "art": "text", "daten": { "titel": "Presse", "text": "NUR-IM-ENTWURF" } },
        { "id": "pr2", "art": "abbildung", "daten": { "medien": b.nur_entwurf, "text": "Ausstellungsansicht" } }
    ] })).await;
    let original: String = sqlx::query_scalar("SELECT sha256 FROM medien WHERE id = $1").bind(uuid::Uuid::parse_str(&b.nur_entwurf).unwrap()).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(s.website(&format!("/medien/{original}")).await.status, StatusCode::NOT_FOUND, "nicht öffentlich");
    assert!(!s.website("/presse").await.text.contains("NUR-IM-ENTWURF"));
    let aus = Ausgabe::lesen(&s).await;
    assert!(aus.wo(b"NUR-IM-ENTWURF").is_none() && aus.web.keys().all(|p| !p.contains(original.as_str())));

    // Ohne Konten und Sitzungen zeigt die Vorschau (nur über das Programmfenster erreichbar, in
    // eigener Herkunft) den Entwurf jedem, der sie bedient; jede Antwort bleibt privat und nicht
    // indexiert, und nur die Werkstatt darf sie einbetten.
    let werkstatt = s.z.konfig.herkunft.werkstatt.clone();
    let presse = s.entwurf("/presse").await.text;
    let im_entwurf = statisch::verweis(&presse, &format!("/_entwurf/medien/{original}-")).unwrap_or_else(|| panic!("Bild des Entwurfs: {presse}")).to_string();
    assert_eq!(im_entwurf, format!("/_entwurf/medien/{original}-800.png"), "Name wie im Web-Ordner, mit der Breite des Originals");
    for pfad in ["/_entwurf", "/_entwurf/", "/_entwurf/presse/", &im_entwurf] {
        let a = s.vorschau_get(pfad).await;
        assert_eq!(a.status, StatusCode::OK, "{pfad}");
        assert_eq!(a.koepfe[header::CACHE_CONTROL], "private, no-store", "{pfad}");
        assert_eq!(a.koepfe["x-robots-tag"], "noindex", "{pfad}");
        let csp = a.koepfe[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
        assert!(!csp.contains("frame-ancestors 'self'"), "{pfad}: {csp}");
        if !pfad.contains("/medien/") { assert!(csp.contains(&format!("frame-ancestors {werkstatt};")), "{pfad}: {csp}"); }
    }
    // Der Entwurf mit dem Renderer der Website.
    {
        let wer = "Vorschau";
        let a = s.entwurf("/presse").await;
        assert_eq!(a.status, StatusCode::OK, "{wer}: {}", a.text);
        assert_eq!(a.koepfe[header::CACHE_CONTROL], "private, no-store");
        assert_eq!(a.koepfe["x-robots-tag"], "noindex");
        assert_eq!(a.koepfe[header::CONTENT_TYPE], "text/html; charset=utf-8");
        csp_pruefen_entwurf(&a, wer);
        let h = &a.text;
        // `noindex` setzt die Vorschau dazu; sonst der Kopf, den der Bau schriebe (`canonical` auf
        // die Website).
        assert!(h.contains("<meta charset=\"utf-8\">
<meta name=\"robots\" content=\"noindex\">") && h.contains("<link rel=\"canonical\" href=\"https://beispiel.example.org/presse/\">"), "{h}");
        assert!(h.contains("NUR-IM-ENTWURF") && h.contains("<body class=\"theme-fluss\">"), "{h}");
        assert!(h.contains(&format!("src=\"{im_entwurf}\"")) && !h.contains("src=\"/medien/"), "Bilder nur über die Vorschau: {h}");
        // Links und Theme-Dateien bleiben im Entwurf; eine Anmeldung gibt es nicht.
        assert!(h.contains("href=\"/_entwurf/beitraege/fabelsalat/\"") || h.contains("href=\"/_entwurf/blog/\""), "{h}");
        assert!(!h.contains("href=\"/blog") && !h.contains("href=\"/theme/") && !h.contains("anmelden\""), "{h}");
        let basis = statisch::verweis(h, "/_entwurf/theme/basis-").unwrap_or_else(|| panic!("Grundlage mit Prüfsumme: {h}"));
        let stil = s.vorschau_get(basis).await;
        assert_eq!((stil.status, stil.koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, "text/css; charset=utf-8"), "Theme-Datei des Entwurfs");
        assert!(stil.text.contains("url(\"/_entwurf/theme/schriften/") && !stil.text.contains("url(\"/theme/"), "Schriften des Entwurfs: {}", &stil.text[..300.min(stil.text.len())]);
        let schrift = &stil.text[stil.text.find("/_entwurf/theme/schriften/").unwrap()..];
        let schrift = &schrift[..schrift.find('"').unwrap()];
        assert_eq!(s.vorschau_get(schrift).await.status, StatusCode::OK, "{schrift}");
        let bild = s.vorschau_get(&im_entwurf).await;
        assert_eq!(bild.status, StatusCode::OK, "{wer}");
        assert_eq!(bild.koepfe[header::CONTENT_TYPE], "image/png");
        assert_eq!(bild.koepfe[header::CACHE_CONTROL], "private, no-store");
        assert_eq!(bild.koepfe["x-robots-tag"], "noindex");
        assert!(bild.koepfe[header::CONTENT_SECURITY_POLICY].to_str().unwrap().contains("sandbox"));
    }
    // Nur Bilder, die der Entwurf zeigt; Unsinn und fremde Hashes nicht.
    let fremd = hochladen(&s, &alex, "Nicht verwendet.png", bild(300, 200, [1, 2, 3], [4, 5, 6], 60)).await;
    let fremd: String = sqlx::query_scalar("SELECT sha256 FROM medien WHERE id = $1").bind(uuid::Uuid::parse_str(&fremd).unwrap()).fetch_one(&s.z.db).await.unwrap();
    for pfad in [format!("/_entwurf/medien/{fremd}-300.png"), format!("/_entwurf/medien/{original}"), format!("/_entwurf/medien/{original}-800.jpg"), "/_entwurf/medien/abc".into(), format!("/_entwurf/medien/{}-300.png", "A".repeat(64)), "/_entwurf/medien/..%2f..%2fetc".into()] {
        assert_eq!(s.vorschau_get(&pfad).await.status, StatusCode::NOT_FOUND, "{pfad}");
    }
    // Nichts wird gesendet: Formulare der Website gehen in der Vorschau ins Leere, mit und ohne
    // den Kopf der Oberfläche.
    use axum::body::Body;
    use axum::http::Request;
    for kopf in [false, true] {
        let mut r = Request::post("/_entwurf/kontakt").header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        if kopf { r = r.header("x-publisher-api", "1"); }
        let a = s.vorschau_anfrage(r.body(Body::from("formular=kontakt")).unwrap()).await;
        assert_eq!(a.status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(a.koepfe[header::CACHE_CONTROL], "private, no-store");
    }
    // Seiten, Texte, Listen und 404 wie im Web-Ordner, eine Sprache (E3); die Vorschau speichert
    // nichts.
    let nummer: i32 = sqlx::query_scalar("SELECT MAX(nummer) FROM veroeffentlichungen").fetch_one(&s.z.db).await.unwrap();
    for (pfad, status) in [("/_entwurf/", StatusCode::OK), ("/_entwurf/beitraege/fabelsalat/", StatusCode::OK), ("/_entwurf/blog/seite/2/", StatusCode::NOT_FOUND), ("/_entwurf/blog?seite=2", StatusCode::MOVED_PERMANENTLY), ("/_entwurf/en/", StatusCode::NOT_FOUND), ("/_entwurf/kategorie/illustration/", StatusCode::OK), ("/_entwurf/gibt-es-nicht/", StatusCode::NOT_FOUND), ("/_entwurf/beitraege/entwurf-themes/", StatusCode::NOT_FOUND), ("/_entwurf/404.html", StatusCode::OK), ("/_entwurf/feed.xml", StatusCode::NOT_FOUND)] {
        let a = s.vorschau_get(pfad).await;
        assert_eq!(a.status, status, "{pfad}");
        assert!(!a.text.contains("ENTWURF-THEMES"), "{pfad}: kein unveröffentlichter Text");
    }
    assert_eq!(sqlx::query_scalar::<_, i32>("SELECT MAX(nummer) FROM veroeffentlichungen").fetch_one(&s.z.db).await.unwrap(), nummer);
    let kopien: i64 = sqlx::query_scalar("SELECT count(*) FROM medien_oeffentlich WHERE sha256 = $1").bind(&original).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(kopien, 0, "keine öffentliche Kopie für die Vorschau");
}

/// Abnahme 18: Bei gleichem Inhalts- und Theme-Stand zeigt die Vorschau dieselben Bilder mit
/// demselben Ausschnitt und denselben Proportionen wie die Website, in jedem Theme.
#[tokio::test]
async fn vorschau_zeigt_bei_gleichem_stand_dasselbe_wie_die_website() {
    let (s, mut alex) = eingerichtet().await;
    beispiel(&s, &mut alex, "linie").await;
    for theme in publisher::website::themes::DEFINITIONEN.iter().map(|d| d.kennung) {
        s.ok(&mut alex, "website_theme_setzen", json!({ "theme": theme })).await;
        s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
        for pfad in ["/", "/blog", "/beitraege/fabelsalat", "/beitraege/from-the-mole-hole", "/ueber-mich", "/kategorie/illustration"] {
            let oeffentlich = s.website(pfad).await.text;
            let vorschau = s.entwurf(pfad).await.text;
            let (a, v) = (bilder_ohne_adressen(&oeffentlich), bilder_ohne_adressen(&vorschau));
            assert!(!a.is_empty(), "{theme} {pfad}: Bilder erwartet");
            assert_eq!(a, v, "{theme} {pfad}: Klassen, Maße, Alternativtexte und Laden der Bilder");
            // Dieselbe Stildatei (Farben, Ausschnitte, Seitenverhältnisse) und dieselben übrigen
            // Theme-Dateien, mit derselben Prüfsumme im Namen.
            let stil = website_stil(&s, &oeffentlich).await;
            let entwurf_stil = s.vorschau_get(statisch::verweis(&vorschau, "/_entwurf/theme/website-").expect("Stildatei des Entwurfs")).await.text;
            assert_eq!(stil, entwurf_stil, "{theme} {pfad}");
            let dateien = |h: &str, vor: &str| h.match_indices(&format!("\"{vor}/theme/")).map(|(i, _)| { let r = &h[i + 1 + vor.len()..]; r[..r.find('"').unwrap()].to_string() }).collect::<Vec<_>>();
            assert_eq!(dateien(&oeffentlich, ""), dateien(&vorschau, "/_entwurf"), "{theme} {pfad}");
        }
    }
    // Ein Unterschied im Entwurf zeigt sich nur in der Vorschau.
    s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "satz" })).await;
    assert!(s.vorschau_get("/_entwurf/").await.text.contains("<body class=\"theme-satz\">"));
    let zuletzt = publisher::website::themes::DEFINITIONEN.last().unwrap().kennung;
    assert!(s.website("/").await.text.contains(&format!("<body class=\"theme-{zuletzt}\">")));
}

