//! Sicherheitsprüfung der Themes und ihres Zubehörs: Seitenrahmen und Listen aller sechs Themes,
//! Bild am Kontaktformular, Skripte der Website, Vorschau im Backend. Begonnen ab 0.1.7 für die
//! Themes mit eigenem Aufbau (Vergleichsstand `4851d4f`); mit den vier kuratierten Themes
//! (docs/VEREINFACHUNG.md, Etappe 3) entfielen Atelier und Panorama, das Blättern in Listen und
//! die Großansicht (`basis.js`, Befund T-1) samt ihren Tests.
//!
//! Jeder Test greift direkt über `/api/befehl` und die Upload-Route an, an der Oberfläche vorbei,
//! und prüft die erzeugte Website (ab 1.0.0 statisch: über die Vorschau und `statisch::Ausgabe`).
//! Skripte werden statisch geprüft.

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::statisch::{self, Ausgabe};
use gemeinsam::{Antwort, Browser, Testserver};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use uuid::Uuid;

// ------------------------------------------------------------ Hilfen

async fn eingerichtet() -> (Testserver, Browser) {
    gemeinsam::eingerichtet("Alex Beispiel", "Bilder und Texte.").await
}

fn id(v: &Value) -> String { v.get("id").or_else(|| v.get("seite").and_then(|x| x.get("id"))).and_then(Value::as_str).expect("id").to_string() }

fn seite<'a>(w: &'a Value, slug: &str) -> &'a Value {
    w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == slug).unwrap_or_else(|| panic!("keine Seite {slug}"))
}

fn png(b: u32, h: u32, farbe: [u8; 3]) -> Vec<u8> {
    let bild = image::RgbImage::from_fn(b, h, |x, y| image::Rgb([farbe[0].wrapping_add((x / 7) as u8), farbe[1], farbe[2].wrapping_add((y / 9) as u8)]));
    let mut aus = Vec::new();
    bild.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: &[u8]) -> Antwort {
    let grenze = "----publisher-themes";
    let mut k: Vec<u8> = format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").into_bytes();
    k.extend_from_slice(inhalt);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    // Uploads sind ändernde Anfragen: nur mit dem Kopf der eigenen Oberfläche.
    let mut r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() { r = r.header(header::COOKIE, c); }
    s.anfrage(r.body(Body::from(k)).unwrap()).await
}

async fn bild(s: &Testserver, b: &Browser, name: &str, farbe: [u8; 3]) -> String {
    let a = hochladen(s, b, name, &png(640, 480, farbe)).await;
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

/// Alle öffentlichen Dateien eines Stands (ab 1.0.0 genau eine je Bild, ohne kleinere Größen).
fn kopien(st: &Value) -> BTreeSet<String> {
    st["medien"].as_object().into_iter().flat_map(|o| o.values()).filter_map(|m| m["sha256"].as_str().map(String::from)).collect()
}

/// Der Seitenstil einer erzeugten Seite: `theme/website-<sha>.css`, den sie verlinkt (was bis 0.x
/// im `<style>`-Element der Seite stand).
async fn stil_von(s: &Testserver, h: &str) -> String {
    let a = statisch::verweis_mit(h, "/theme/website-", ".css").expect("Seitenstil verlinkt");
    let r = s.website(a).await;
    assert_eq!(r.status, StatusCode::OK, "{a}");
    assert!(r.koepfe[header::CONTENT_TYPE].to_str().unwrap().starts_with("text/css"), "{a}");
    r.text.trim_end().to_string()
}

/// Nur geprüfte Werte im Seitenstil: `:root` mit Farbvariablen und `color-scheme`, dazu Regeln
/// für Bildausschnitt (`.fokus-x-y`) und Seitenverhältnis (`.sv-n`). Kein Selektor, keine
/// Eigenschaft und kein Wert außerhalb dieser Grammatik.
fn stil_grammatik(stil: &str, wo: &str) {
    let zahl = |s: &str| !s.is_empty() && s.len() <= 4 && s.bytes().all(|b| b.is_ascii_digit());
    let hex = |s: &str| s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit());
    let prozent = |s: &str| s.strip_suffix('%').is_some_and(zahl);
    let mut rest = stil;
    while !rest.is_empty() {
        let auf = rest.find('{').unwrap_or_else(|| panic!("{wo}: Regel ohne Block in {stil}"));
        let zu = rest.find('}').unwrap_or_else(|| panic!("{wo}: offener Block in {stil}"));
        assert!(auf < zu, "{wo}: {stil}");
        let (sel, decls) = (&rest[..auf], &rest[auf + 1..zu]);
        assert!(!decls.contains('{'), "{wo}: {stil}");
        let sel_ok = sel == ":root"
            || sel.strip_prefix(".sv-").is_some_and(zahl)
            || sel.strip_prefix(".fokus-").and_then(|x| x.split_once('-')).is_some_and(|(a, b)| zahl(a) && zahl(b));
        assert!(sel_ok, "{wo}: Selektor {sel:?} in {stil}");
        for d in decls.split(';').filter(|d| !d.is_empty()) {
            let (n, w) = d.split_once(':').unwrap_or_else(|| panic!("{wo}: {d:?}"));
            let ok = match n {
                "--farbe-hintergrund" | "--farbe-text" | "--farbe-akzent" | "--farbe-knopf" | "--farbe-knopf-hover" | "--f-tief" | "--f-hell" => hex(w),
                "color-scheme" => w == "light" || w == "dark",
                "object-position" => w.split_once(' ').is_some_and(|(a, b)| prozent(a) && prozent(b)),
                "--fokus-x" | "--fokus-y" => prozent(w),
                "--sv" => w.split_once('.').is_some_and(|(a, b)| zahl(a) && b.len() == 2 && zahl(b)),
                _ => false,
            };
            assert!(ok, "{wo}: Deklaration {d:?} in {stil}");
        }
        rest = &rest[zu + 1..];
    }
}

/// Strenge CSP im `<meta>` und im Kopf (nur eigene Quellen, kein `unsafe`); kein Inline-Stil,
/// keine Inline-Skripte, keine Handler, nur eigene Skripte; der Seitenstil nur mit geprüften
/// Werten; Bilder nur als öffentliche Kopie dieses Stands; keine Adressen der Werkstatt.
async fn seite_pruefen(s: &Testserver, a: &Antwort, wo: &str, st: &Value) {
    let h = &a.text;
    statisch::csp_pruefen(h, wo);
    let csp = statisch::meta_csp(h).unwrap();
    assert!(!csp.contains("http") && !csp.contains('*'), "{wo}: {csp}");
    assert!(csp.contains("img-src 'self' data:;"), "{wo}: Bilder nur von der eigenen Website: {csp}");
    let kopf = a.koepfe.get(header::CONTENT_SECURITY_POLICY).and_then(|v| v.to_str().ok()).unwrap_or_else(|| panic!("{wo}: keine CSP im Kopf"));
    assert!(kopf.starts_with("default-src 'none'; script-src 'self'; style-src 'self';") && !kopf.contains("unsafe"), "{wo}: {kopf}");
    assert_eq!(h.matches("\"/theme/website-").count(), 1, "{wo}: genau ein Seitenstil");
    stil_grammatik(&stil_von(s, h).await, wo);
    for nie in ["<style", "style=\"", "style='", "<script>", "javascript:", "src=\"http", "src=\"//", "srcset=\"http", "/api/", "/_entwurf/", "<iframe", "url("] {
        assert!(!h.contains(nie), "{wo}: {nie}");
    }
    if let Some(x) = handler_attribut(h) { panic!("{wo}: Handler-Attribut {x}"); }
    for s in h.match_indices("<script").map(|(i, _)| &h[i..i + h[i..].find("</script>").unwrap()]) {
        assert!(s.starts_with("<script src=\"/theme/") && s.ends_with(" defer>"), "{wo}: {s}");
    }
    // Jedes Bild und jeder Bildlink: eine öffentliche Kopie dieses Stands.
    let k = kopien(st);
    for (i, _) in h.match_indices("/medien/") {
        let sha = h.get(i + 8..i + 72).unwrap_or("");
        assert!(k.contains(sha), "{wo}: /medien/{sha} ist keine Kopie dieses Stands");
    }
}

/// Ein Attribut `on…="` oder `on…='` (ein Ereignis-Handler); maskierte Nutzlasten haben `=&quot;`.
fn handler_attribut(h: &str) -> Option<&str> {
    for (i, _) in h.match_indices(" on") {
        let rest = &h[i + 3..];
        let n = rest.bytes().take_while(|b| b.is_ascii_lowercase()).count();
        if n > 0 && (rest[n..].starts_with("=\"") || rest[n..].starts_with("='")) { return Some(&h[i..(i + 3 + n + 2).min(h.len())]); }
    }
    None
}

/// Nutzlasten mit eindeutigen Markern; keiner darf unmaskiert in einer Seite stehen.
const P_IMG: &str = "\"><img src=x onerror=alert(1)>";
const P_SKRIPT: &str = "<script>alert(2)</script>";
const P_ATTR: &str = "\" autofocus onfocus=\"alert(4)";
const P_LIGHTBOX: &str = "\" data-lightbox=\"x\" href=\"https://fremd.example/spur.gif";
const ROH: [&str; 6] = ["<img src=x", "<script>alert", " onfocus=\"alert", "href=\"https://fremd.example", "<svg onload", "data-lightbox=\"x\""];

fn ohne_roh(h: &str, wo: &str) {
    for r in ROH { assert!(!h.contains(r), "{r} unmaskiert auf {wo}"); }
}

/// Das Passwort der geschützten Seiten dieser Tests.
const PASSWORT: &str = "geheim-123-456";

// ============================================================ Alte Spalten

/// Theme-Optionen und Gestaltungen entfallen (docs/VEREINFACHUNG.md, Etappe 3): Was in den alten
/// Spalten steht (etwa aus einer Sicherung), gelangt weder in den Stand noch auf die Website, und
/// den Befehl der Optionen gibt es nicht mehr.
#[tokio::test]
async fn alte_theme_spalten_bleiben_ungelesen() {
    let (s, mut alex) = eingerichtet().await;
    s.ok(&mut alex, "website_theme_setzen", json!({ "theme": "linie" })).await;
    sqlx::query("UPDATE website SET theme_optionen = '{\"ladeanimation\": true, \"skript\": \"<script>alert(1)</script>\", \"stil\": \"}body{display:none\"}', gestaltung = 1").execute(&s.z.db).await.unwrap();
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let stand = letzter_stand(&s).await;
    assert!(stand["website"].get("theme_optionen").is_none() && stand["website"].get("gestaltung").is_none(), "{}", stand["website"]);
    let a = s.website("/").await;
    assert!(a.text.contains("<body class=\"theme-linie\">") && !a.text.contains("alert(1)") && !a.text.contains("display:none"), "{}", a.text);
    seite_pruefen(&s, &a, "/ mit Fremdem in den alten Spalten", &stand).await;
    let aus = Ausgabe::lesen(&s).await;
    assert_eq!((aus.wo(b"}body{display:none"), aus.wo(b"alert(1)")), (None, None), "auch in keiner anderen Datei");
    let w = s.befehl(&mut alex, "website_theme_optionen_setzen", json!({ "optionen": { "ladeanimation": true } })).await;
    assert_ne!(w.status, StatusCode::OK, "den Befehl gibt es nicht mehr: {}", w.text);
}

// ============================================================ Seitenrahmen: Maskierung

/// Alles, was die Seitenrahmen und Listen der sechs Themes zeigen, steht nur maskiert in der Seite: Name,
/// Beschreibung, Titel im Menü, Kontaktangaben im Fuß und Beschreibungen,
/// Kategorie, Angaben, Alternativtexte (Block, Galerie, Bibliothek, Kontaktformular),
/// Bildunterschriften und Kennungen von Blöcken; auch im Tresor einer
/// geschützten Seite. Der Seitenstil enthält nur geprüfte Werte, auch wenn die Farben in der
/// Datenbank verfälscht sind.
#[tokio::test]
async fn rahmen_aller_themes_maskieren_alle_daten() {
    let (s, mut alex) = eingerichtet().await;
    let b1 = bild(&s, &alex, "eins.png", [200, 40, 40]).await;
    let b2 = bild(&s, &alex, "zwei.png", [40, 200, 40]).await;
    let b3 = bild(&s, &alex, "drei.png", [40, 40, 200]).await;
    s.ok(&mut alex, "bibliothek_angaben_setzen", json!({ "id": b3, "beschreibung": P_SKRIPT })).await;
    s.ok(&mut alex, "website_grunddaten_setzen", json!({ "name": format!("Alex {P_SKRIPT} Beispiel"), "beschreibung": P_IMG })).await;
    let kat = s.ok(&mut alex, "kategorie_anlegen", json!({ "name": format!("Illu {P_ATTR}") })).await;
    let t = veroeffentlichter_text(&s, &mut alex, json!({
        "titel": format!("Titel {P_ATTR}"), "beschreibung": format!("{P_IMG}\nZweite Zeile {P_SKRIPT}"),
        "kategorien": [kat["id"]],
        "angaben": [{ "bezeichnung": P_SKRIPT, "wert": P_IMG }],
        "bloecke": [
            { "art": "abbildung", "text": P_LIGHTBOX, "daten": { "medien": b1, "alt": P_ATTR } },
            { "art": "abbildung", "text": "", "daten": { "medien": b3 } },
            { "art": "absatz", "text": P_IMG },
            { "id": "g1\"><svg onload=alert(6)>", "art": "galerie", "daten": { "spalten": 2, "bilder": [{ "medien": b2, "alt": P_IMG, "unterschrift": P_LIGHTBOX }, { "medien": b1, "alt": "" }] } }
        ]
    })).await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let kontakt = seite(&w, "/kontakt");
    s.seite_aendern(&mut alex, json!({ "id": kontakt["id"], "bloecke": [
        { "id": "kf1", "art": "kontaktformular", "daten": { "titel": P_SKRIPT, "text": P_IMG, "medien": b2, "alt": P_ATTR, "bild": P_LIGHTBOX, "bildZuerst": true } },
        { "id": "ga", "art": "galerie", "daten": { "spalten": 2, "bilder": [{ "medien": b3, "unterschrift": P_ATTR }] } }
    ] })).await;
    let ueber = seite(&w, "/ueber-mich");
    s.seite_aendern(&mut alex, json!({ "id": ueber["id"], "titel": format!("Über {P_IMG}") })).await;
    s.ok(&mut alex, "website_angaben_setzen", json!({ "email": "alex@example.org", "telefon": "+49 30 1234567" })).await;
    s.ok(&mut alex, "website_rahmen_setzen", json!({ "kontaktZeigen": true })).await;
    let geschuetzt = s.seite_anlegen(&mut alex, json!({ "titel": format!("Intern {P_ATTR}"), "slug": "intern", "navigation": "keine", "bloecke": [{ "id": "i1", "art": "text", "daten": { "titel": format!("INTERN-INHALT {P_SKRIPT}"), "text": P_IMG } }] })).await;
    let g = s.ok(&mut alex, "website_lesen", json!({})).await;
    let gs = g["seiten"].as_array().unwrap().iter().find(|x| x["id"] == id(&geschuetzt).as_str()).unwrap().clone();
    s.seite_aendern(&mut alex, json!({ "id": gs["id"], "schutz": { "aktiv": true, "passwort": PASSWORT } })).await;
    let text = format!("/beitraege/{}", t["slug"].as_str().unwrap());

    for theme in ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"] {
        s.ok(&mut alex, "website_theme_setzen", json!({ "theme": theme })).await;
        s.ok(&mut alex, "website_farben_setzen", json!({ "schema": "sand" })).await;
        s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
        let st = letzter_stand(&s).await;
        let th = s.website(&text).await.text;
        let kat_slug = th.split("href=\"/kategorie/").nth(1).and_then(|x| x.split('"').next()).map(|x| format!("/kategorie/{x}")).unwrap_or_else(|| panic!("{theme}: Kategorie-Link"));
        for (p, status) in [("/", 200), ("/blog", 200), (text.as_str(), 200), (kat_slug.as_str(), 200), ("/kontakt", 200), ("/intern", 200), ("/gibt-es-nicht", 404)] {
            let wo = format!("{theme} {p}");
            let a = s.website(p).await;
            assert_eq!(a.status.as_u16(), status, "{wo}: {}", a.text.chars().take(300).collect::<String>());
            seite_pruefen(&s, &a, &wo, &st).await;
            ohne_roh(&a.text, &wo);
            assert!(!a.text.contains("INTERN-INHALT"), "{wo}");
            assert!(a.text.contains(&format!("<body class=\"theme-{theme}")), "{wo}");
        }
        // Die geschützte Seite: nur ein Tresor; auch geöffnet ist alles maskiert.
        let aus = Ausgabe::lesen(&s).await;
        assert!(statisch::verschluesselt(&aus.muss("/intern")), "{theme}: /intern nur verschlüsselt");
        let offen = aus.oeffnen("/intern", PASSWORT).expect("Passwort passt");
        assert!(offen.html.contains("INTERN-INHALT &lt;script&gt;alert(2)&lt;/script&gt;"), "{theme}: {}", offen.html);
        ohne_roh(&offen.html, &format!("{theme} /intern geöffnet"));
        assert_eq!(aus.wo(b"INTERN-INHALT"), None, "{theme}: der Inhalt steht nirgends im Klartext");
        let h = s.website("/").await.text;
        assert!(h.contains("&lt;script&gt;alert(2)&lt;/script&gt;"), "{theme}: Name maskiert");
        assert!(h.contains("Über &quot;&gt;&lt;img src=x onerror=alert(1)&gt;</a>"), "{theme}: Titel im Menü maskiert");
        assert!(h.contains("<a href=\"mailto:alex@example.org\">alex@example.org</a>"), "{theme}: Kontaktangaben im Fuß");
        let k = s.website("/kontakt").await.text;
        // Ohne Großansicht trägt kein Bildlink mehr Daten in Attributen.
        // (Die maskierte Nutzlast steht als Text da: `data-lightbox=&quot;x&quot;`.)
        assert!(!th.contains(" data-unterschrift=\"") && !th.contains(" data-lightbox=\"") && !k.contains(" data-unterschrift=\""), "{theme}: {th}");
        assert!(th.contains("id=\"galerie-g1&quot;&gt;&lt;svg onload=alert(6)&gt;\"") || !th.contains("galerie-g1"), "{theme}: Blockkennung maskiert");
        assert!(k.contains("class=\"kontaktformular-foto") && k.contains("alt=\"&quot; autofocus onfocus=&quot;alert(4)\""), "{theme}: Alternativtext am Formular");
        assert!(!k.contains(&b2) && !k.contains("fremd.example/spur"), "{theme}: weder Kennung noch Name des Bildes am Formular");
        // Keine Datei der Website trägt eine Nutzlast unmaskiert (Suchindex, Feed, Sitemap).
        for r in ROH {
            assert!(aus.web.iter().filter(|(p, _)| !p.starts_with("medien/")).all(|(p, b)| !statisch::enthaelt(b, r.as_bytes()) || p.ends_with(".json")), "{theme}: {r} unmaskiert in {:?}", aus.wo(r.as_bytes()));
        }
    }

    // Verfälschte Farben in der Datenbank (etwa aus einer alten Sicherung): Der Stil bleibt
    // geprüft, die Seite hat weiter eine strenge CSP.
    sqlx::query("UPDATE website SET farben_schema = 'eigen', farbe_hintergrund = 'red;}body{display:none', farbe_text = '#000000}*{x:y', farbe_akzent = 'url(https://fremd.example/x)'").execute(&s.z.db).await.unwrap();
    for theme in ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"] {
        s.ok(&mut alex, "website_theme_setzen", json!({ "theme": theme })).await;
        s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
        let st = letzter_stand(&s).await;
        for p in ["/", text.as_str(), "/kontakt"] {
            let a = s.website(p).await;
            seite_pruefen(&s, &a, &format!("{theme} {p} (verfälschte Farben)"), &st).await;
            let stil = stil_von(&s, &a.text).await;
            assert!(!stil.contains("display") && !stil.contains("fremd") && !stil.contains("x:y"), "{theme} {p}: {stil}");
            let meta = a.text.split("<meta name=\"theme-color\" content=\"").nth(1).and_then(|x| x.split('"').next()).unwrap_or("");
            assert!(!meta.contains('<') && !meta.contains('>'), "{theme} {p}: {meta}");
        }
    }
    // Eigene Farben über den Befehl: nur #rrggbb.
    for f in ["#fff", "red", "#ffffff;}", "#ffffff\n", "rgb(1,2,3)", "#gggggg", "#ffffff ", " #ffffff;color:red"] {
        let a = s.befehl(&mut alex, "website_farben_setzen", json!({ "schema": "eigen", "eigene": { "hintergrund": f, "text": "#000000", "akzent": "#fafafa" } })).await;
        if f.trim() == "#ffffff" { continue; }
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{f:?}: {}", a.text);
    }
    // Ein Akzent ohne Kontrast: der Knopf bekommt eine geprüfte, dunklere Farbe.
    s.ok(&mut alex, "website_farben_setzen", json!({ "schema": "eigen", "eigene": { "hintergrund": "#ffffff", "text": "#000000", "akzent": "#fafafa" } })).await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let a = s.website("/").await;
    let stil = stil_von(&s, &a.text).await;
    assert!(stil.contains("--farbe-knopf:#"), "{stil}");
    seite_pruefen(&s, &a, "eigene Farben", &letzter_stand(&s).await).await;
}

// ============================================================ Kontaktformular mit Bild

/// Das Bild am Kontaktformular: nur Bilder der Bibliothek (über jeden Schlüssel, den die Website
/// liest), öffentlich nur als Kopie der Veröffentlichung, auf einer geschützten Seite nur
/// verschlüsselt, Änderungen erst mit der nächsten Veröffentlichung, ein Bild im Papierkorb gar
/// nicht. Gilt in jedem Theme.
#[tokio::test]
async fn kontaktformular_bild_nur_als_oeffentliche_kopie() {
    let (s, mut alex) = eingerichtet().await;
    let foto = bild(&s, &alex, "portrait.png", [120, 90, 60]).await;
    let neu = bild(&s, &alex, "neu.png", [20, 90, 160]).await;
    let pdf = hochladen(&s, &alex, "Vertrag.pdf", b"%PDF-1.4\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF\n").await;
    let pdf = pdf.json[0]["id"].as_str().map(String::from);
    let anlegen = |slug: &str, daten: Value| json!({ "titel": "Schreiben", "slug": slug, "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": daten }] });

    // Kein Weg an der Bildprüfung vorbei: andere Schlüssel, Pfade, fremde Formen.
    let mut falsch = vec![json!({ "medien": "../../oeffentlich/x" }), json!({ "medien": "/medien/abc" }), json!({ "medien": { "id": foto } }), json!({ "medien": [foto] }), json!({ "medien": foto, "alt": 5 })];
    if let Some(p) = &pdf {
        for k in ["medien", "bild", "bildId", "medienId"] { falsch.push(json!({ k: p })); }
        falsch.push(json!({ "medien": foto, "bildId": p }));
    }
    for d in falsch {
        let a = s.befehl(&mut alex, "text_anlegen", json!({ "titel": "Schreiben", "bloecke": crate::gemeinsam::textbloecke(anlegen("kf-falsch", d.clone())["bloecke"].clone()) })).await;
        assert!(a.status == StatusCode::UNPROCESSABLE_ENTITY || a.status == StatusCode::NOT_FOUND, "{d}: {} {}", a.status, a.text);
    }
    // Öffentliche Seite mit Bild, geschützte Seite mit eigenem Bild.
    let offen = s.seite_anlegen(&mut alex, anlegen("kf-offen", json!({ "medien": foto, "alt": "Alex am Pult" }))).await;
    let intern_bild = bild(&s, &alex, "intern.png", [5, 5, 5]).await;
    let intern = s.seite_anlegen(&mut alex, anlegen("kf-intern", json!({ "medien": intern_bild }))).await;
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let iw = w["seiten"].as_array().unwrap().iter().find(|x| x["id"] == id(&intern).as_str()).unwrap().clone();
    s.seite_aendern(&mut alex, json!({ "id": iw["id"], "schutz": { "aktiv": true, "passwort": PASSWORT } })).await;
    // Vor der Veröffentlichung: nichts.
    assert_eq!(s.website("/kf-offen").await.status, StatusCode::NOT_FOUND);
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let st = letzter_stand(&s).await;
    let sha = st["medien"][&foto]["sha256"].as_str().expect("Kopie").to_string();
    let intern_sha = st["medien"][&intern_bild]["sha256"].as_str().expect("Kopie").to_string();
    assert_eq!(st["medien"][&intern_bild]["nur_geschuetzt"], json!([id(&intern)]));
    let intern_png = std::fs::read(s.z.konfig.daten.join("oeffentlich").join(&intern_sha)).ok();

    for theme in ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"] {
        s.ok(&mut alex, "website_theme_setzen", json!({ "theme": theme })).await;
        s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
        let st = letzter_stand(&s).await;
        let a = s.website("/kf-offen").await;
        assert_eq!(a.status, StatusCode::OK, "{theme}");
        seite_pruefen(&s, &a, &format!("{theme} /kf-offen"), &st).await;
        assert!(a.text.contains("<div class=\"kontaktformular-bild\"><img class=\"kontaktformular-foto") && a.text.contains(&format!("src=\"/medien/{sha}-")), "{theme}: {}", a.text);
        assert!(!a.text.contains(&foto) && !a.text.contains("portrait.png"), "{theme}: keine Kennung, kein Dateiname");
        let i = s.website("/kf-intern").await;
        assert_eq!(i.status, StatusCode::OK, "{theme}");
        assert!(statisch::verschluesselt(&i.text), "{theme}: /kf-intern nur verschlüsselt");
        seite_pruefen(&s, &i, &format!("{theme} /kf-intern"), &st).await;
        // Das Bild der geschützten Seite: weder im Klartext noch unter seinem Namen.
        let aus = Ausgabe::lesen(&s).await;
        assert_eq!(aus.wo(intern_sha.as_bytes()), None, "{theme}: {intern_sha} steht in der Website");
        assert!(!aus.web.keys().any(|p| p.contains(intern_sha.as_str())), "{theme}: Datei {intern_sha}");
        let geoeffnet = aus.oeffnen("/kf-intern", PASSWORT).expect("Passwort passt");
        let angabe = geoeffnet.bilder.get(&intern_sha).unwrap_or_else(|| panic!("{theme}: Bild im Tresor: {:?}", geoeffnet.bilder.keys().collect::<Vec<_>>()));
        let klar = aus.bild(angabe).expect("Bild öffnet sich");
        if let Some(png) = &intern_png { assert_eq!(&klar, png, "{theme}: das Bild der Seite"); }
        assert!(aus.web.get(angabe["datei"].as_str().unwrap().trim_start_matches('/')).is_some_and(|b| !statisch::enthaelt(b, b"\x89PNG")), "{theme}: verschlüsselt abgelegt");
    }
    let aus = Ausgabe::lesen(&s).await;
    let datei = aus.web.keys().find(|p| p.starts_with(&format!("medien/{sha}-"))).expect("Kopie des Bildes").clone();
    let r = s.website(&format!("/{datei}")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.koepfe[header::CONTENT_TYPE], "image/png");

    // Bild gewechselt, nicht veröffentlicht: öffentlich das alte, das neue gibt es nicht.
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ow = w["seiten"].as_array().unwrap().iter().find(|x| x["id"] == id(&offen).as_str()).unwrap().clone();
    s.seite_aendern(&mut alex, json!({ "id": ow["id"], "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": { "medien": neu } }] })).await;
    let h = s.website("/kf-offen").await.text;
    assert!(h.contains(&format!("/medien/{sha}-")), "der Entwurf ist nicht öffentlich");
    let neu_sha: Option<String> = sqlx::query_scalar("SELECT sha256 FROM medien WHERE id = $1").bind(Uuid::parse_str(&neu).unwrap()).fetch_optional(&s.z.db).await.unwrap();
    if let Some(x) = neu_sha { assert!(!Ausgabe::lesen(&s).await.web.keys().any(|p| p.contains(&x)), "Original des neuen Bildes"); }
    // Im Papierkorb: erscheint nicht, die Veröffentlichung meldet es.
    sqlx::query("UPDATE medien SET papierkorb = TRUE WHERE id = $1").bind(Uuid::parse_str(&neu).unwrap()).execute(&s.z.db).await.unwrap();
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let st = letzter_stand(&s).await;
    assert!(st["medien"].get(&neu).is_none(), "kein Bild aus dem Papierkorb");
    let a = s.website("/kf-offen").await;
    assert!(!a.text.contains("kontaktformular-foto") && !a.text.contains("mit-bild"), "{}", a.text);
    seite_pruefen(&s, &a, "Papierkorb", &st).await;
}

// ============================================================ Skripte der Website

/// Die Skripte der Website (`basis.js`, die Suche und das Entschlüsseln geschützter Inhalte; kein
/// Theme bringt ein eigenes mit): DOM nur über Knoten und `textContent`, kein `innerHTML` und keine
/// Auswertung von Zeichenketten, keine Verbindungen nach außen (je ein Abruf der eigenen Website:
/// die Seite der Einbettung, der Suchindex, ein verschlüsseltes Bild), keine Inline-Stile und
/// keine Handler-Attribute; ausgeliefert als Skript mit strenger CSP.
#[tokio::test]
async fn skripte_der_themes_ohne_einschleusung_und_ohne_fremde_verbindungen() {
    let (s, mut alex) = eingerichtet().await;
    let geschuetzt = s.seite_anlegen(&mut alex, json!({ "titel": "Intern", "slug": "intern", "navigation": "keine", "bloecke": [{ "id": "i1", "art": "text", "daten": { "titel": "Intern", "text": "x" } }] })).await;
    let g = s.ok(&mut alex, "website_lesen", json!({})).await;
    let gs = g["seiten"].as_array().unwrap().iter().find(|x| x["id"] == id(&geschuetzt).as_str()).unwrap().clone();
    s.seite_aendern(&mut alex, json!({ "id": gs["id"], "schutz": { "aktiv": true, "passwort": PASSWORT } })).await;
    let mut geprueft = BTreeSet::new();
    for theme in ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"] {
        s.ok(&mut alex, "website_theme_setzen", json!({ "theme": theme })).await;
        s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
        let aus = Ausgabe::lesen(&s).await;
        let skripte: Vec<&String> = aus.web.keys().filter(|p| p.ends_with(".js")).collect();
        for name in ["basis", "suche", "entschluesseln"] {
            assert!(skripte.iter().any(|p| p.starts_with(&format!("theme/{name}-"))), "{theme}: {name}.js fehlt in {skripte:?}");
        }
        assert_eq!(skripte.len(), 3, "{theme}: kein Skript eines Themes: {skripte:?}");
        for pfad in skripte {
            assert!(pfad.starts_with("theme/"), "{pfad}");
            if !geprueft.insert(pfad.clone()) { continue; }
            let a = s.website(&format!("/{pfad}")).await;
            assert_eq!(a.status, StatusCode::OK, "{pfad}");
            assert_eq!(a.koepfe[header::CONTENT_TYPE], "text/javascript; charset=utf-8", "{pfad}");
            assert!(a.koepfe[header::CONTENT_SECURITY_POLICY].to_str().unwrap().starts_with("default-src 'none'"), "{pfad}");
            assert_eq!(a.koepfe["x-content-type-options"], "nosniff", "{pfad}");
            let js = &a.text;
            assert!(js.len() > 200, "{pfad}");
            // Nur Code: Zeilen, die ganz Kommentar sind, zählen nicht.
            let code: String = js.lines().filter(|z| { let z = z.trim_start(); !z.starts_with('*') && !z.starts_with("/*") && !z.starts_with("//") }).collect::<Vec<_>>().join("\n");
            for nie in ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "new Function", "setTimeout(\"", "setInterval(", "XMLHttpRequest", "WebSocket", "sendBeacon", "EventSource", "import(", "importScripts", ".style.", ".style=", "cssText", "setAttribute(\"style", "setAttribute(\"on", "srcdoc", "localStorage", "document.cookie", "postMessage", "window.open"] {
                assert!(!code.contains(nie), "{pfad}: {nie}");
            }
            // Keine festen Adressen fremder Server.
            for (i, _) in js.match_indices("://") {
                let danach = &js[i + 3..];
                assert!(danach.starts_with('"') || danach.starts_with('\''), "{pfad}: Adresse {}", &js[i.saturating_sub(10)..(i + 40).min(js.len())]);
            }
            let ein_abruf = ["theme/basis-", "theme/suche-", "theme/entschluesseln-"].iter().any(|v| pfad.starts_with(v));
            assert_eq!(js.matches("fetch(").count(), usize::from(ein_abruf), "{pfad}: Abrufe");
            if ein_abruf { assert!(js.contains("window.fetch(") && js.contains("credentials: \"same-origin\""), "{pfad}: nur die eigene Website"); }
        }
    }
    let basis = include_str!("../themes/basis.js");
    // Der Abruf in `basis.js` holt die eigene Seite der Einbettung und übernimmt nur einen Rahmen
    // mit https-Adresse und festen Attributen.
    assert!(basis.contains("window.fetch(link.href, { credentials: \"same-origin\""));
    assert!(basis.contains("if (!src || src.indexOf(\"https://\") !== 0) throw"));
    // Das Entschlüsseln lädt nur verschlüsselte Bilder unter /medien/ (Muster `DATEI`).
    let ent = include_str!("../themes/entschluesseln.js");
    assert!(ent.contains("if (!angabe || !DATEI.test(angabe.datei || \"\") || !TYP.test(angabe.typ || \"\")) return Promise.resolve(null);"));
    // Großansicht, Menüknopf und die Schnittstelle für Skripte der Themes entfielen.
    for nie in ["anmelden(\"lightbox\"", "anmelden(\"menue\"", "P.nutze", "P.modul", "P.hilfen"] { assert!(!basis.contains(nie), "{nie}"); }
    assert!(!ent.contains("data-lightbox"));
}

// ============================================================ Vorschau im Backend

/// Die Website im Backend (Gestaltung, Bild am Kontaktformular) und die Blöcke
/// der Texte, auch die der Website (Aufmacher, Aufruf, Neueste Beiträge, Kontaktformular, ab
/// Etappe 2c), bauen das DOM nur über `h()` mit Text-Kindern: kein `html:` (innerHTML), nirgends
/// `url(` aus Daten. Die Nachbildung der Themes im Seiteneditor ist mit Etappe 2c entfallen.
#[test]
fn backend_vorschau_der_themes_ohne_html_aus_daten() {
    for (name, quelle) in [
        ("website.js", include_str!("../oberflaeche/backend/app/seiten/website.js")),
        ("text.js", include_str!("../oberflaeche/backend/app/seiten/text.js")),
        ("editor_bausteine.js", include_str!("../oberflaeche/backend/app/editor_bausteine.js")),
        ("bloecke.js", include_str!("../oberflaeche/backend/app/bloecke.js")),
        ("website_angaben.js", include_str!("../oberflaeche/backend/app/seiten/website_angaben.js")),
    ] {
        for nie in ["html:", "innerHTML", "\"html\"", "insertAdjacentHTML", "url("] { assert!(!quelle.contains(nie), "{name}: {nie}"); }
    }
    // Ab 1.0.0 kennt h() kein Attribut `html` mehr: Es gibt kein Tor zu innerHTML, und die CSP
    // verlangt Trusted Types ohne Richtlinie (docs/SICHERHEIT.md 10).
    let kern = include_str!("../oberflaeche/gemeinsam/kern.js");
    assert_eq!(kern.matches("innerHTML").count(), 0);
}
