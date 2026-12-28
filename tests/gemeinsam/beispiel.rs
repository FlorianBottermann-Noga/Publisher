//! Die Beispielwebsite „Werkstatt Beispiel“: reicher Inhalt über die echten Befehle, derselbe wie
//! im Vergleichsexport aus 0.29.0 (docs/UMBAU.md 12.2, Abnahme). Alle 19 Seitenbausteine, alle
//! Blockarten der Texte, Einbettungen, zwei geschützte Beiträge und eine geschützte Seite, Bilder
//! in mehreren Formaten, Logo, Favicon, Menü, eigene Farben.
//!
//! Abweichungen von 0.29.0: keine KI-Kennzeichnung, kein Versand des Kontaktformulars (1.0.0
//! nimmt noch keine Nachrichten an, an Stelle des Formulars steht ein Hinweis).

use super::{Antwort, Browser, Testserver};
use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use publisher::zeit::{Dauer, Zeitpunkt};
use serde_json::{json, Value};

pub const PASSWORT_BEITRAG: &str = "Lesesaal-2026";
pub const PASSWORT_SEITE: &str = "Seitenpasswort-2026";
/// Was nur geschützte Inhalte enthalten (darf nie im Klartext hinausgehen).
pub const GEHEIM: [&str; 4] = ["Dieser Beitrag ist nur mit Passwort lesbar.", "Lesesaal im Hof", "Liebe Mitglieder, der Frühjahrskurs", "Nur für Freunde der Werkstatt."];

pub fn id(v: &Value) -> String {
    v["id"].as_str().or_else(|| v["seite"]["id"].as_str()).unwrap_or_else(|| panic!("keine Kennung: {v}")).to_string()
}

pub fn seite<'a>(w: &'a Value, slug: &str) -> &'a Value {
    w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == slug).unwrap_or_else(|| panic!("keine Seite {slug}"))
}

/// Ein ruhiges, festes Testbild.
fn pixel(breite: u32, hoehe: u32, a: [u8; 3], b: [u8; 3], n: u8) -> image::RgbImage {
    let (cx, cy, r) = (breite as f32 * 0.62, hoehe as f32 * 0.38, breite.min(hoehe) as f32 * 0.22);
    image::RgbImage::from_fn(breite, hoehe, |x, y| {
        let (xf, yf) = (x as f32, y as f32);
        if (xf - cx).powi(2) + (yf - cy).powi(2) < r * r { return image::Rgb(b); }
        let streifen = ((x + y + u32::from(n) * 7) / 24) % 5 == 0;
        let t = y as f32 / hoehe as f32;
        let mischen = |i: usize| (f32::from(a[i]) * (1.0 - t * 0.35) + f32::from(b[i]) * t * 0.35) as u8;
        if streifen { image::Rgb([mischen(0).saturating_sub(18), mischen(1).saturating_sub(18), mischen(2).saturating_sub(18)]) } else { image::Rgb([mischen(0), mischen(1), mischen(2).wrapping_add(n % 3)]) }
    })
}

pub fn png(breite: u32, hoehe: u32, a: [u8; 3], b: [u8; 3], n: u8) -> Vec<u8> {
    let mut aus = Vec::new();
    pixel(breite, hoehe, a, b, n).write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

pub fn jpeg(breite: u32, hoehe: u32, a: [u8; 3], b: [u8; 3], n: u8) -> Vec<u8> {
    let mut aus = Vec::new();
    pixel(breite, hoehe, a, b, n).write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Jpeg).unwrap();
    aus
}

/// Das Favicon der Beispielwebsite: quadratisch, als PNG, ohne Metadaten (geht Byte für Byte so
/// auf die Website).
pub fn favicon() -> Vec<u8> { png(256, 256, [184, 121, 31], [43, 37, 32], 99) }

/// Ein Logo in zwei Farben, so groß, wie es erscheinen soll (Publisher schneidet und verkleinert
/// nichts). Dieselben Pixel wie das Logo der Beispielwebsite in 0.29.0, das dort aus einem Bild mit
/// 8 Pixeln durchsichtigem Rand zugeschnitten wurde.
fn logo_png(breite: u32, hoehe: u32, farbe: [u8; 3]) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(breite, hoehe, |x, _| {
        if ((x + 8) / 24) % 2 == 0 { image::Rgba([farbe[0], farbe[1], farbe[2], 255]) } else { image::Rgba([43, 37, 32, 255]) }
    });
    let mut aus = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

pub async fn mehrteilig(s: &Testserver, b: &Browser, pfad: &str, felder: &[(&str, &str, &[u8])]) -> Antwort {
    let grenze = "----publisher-beispiel";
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
    let mut r = Request::post(pfad).header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() { r = r.header(header::COOKIE, c); }
    s.anfrage(r.body(Body::from(k)).unwrap()).await
}

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: Vec<u8>) -> String {
    let a = mehrteilig(s, b, "/api/medien", &[("datei", name, &inhalt)]).await;
    assert_eq!(a.status, StatusCode::OK, "{name}: {}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

/// Legt einen Text an, setzt wahlweise das Vorschaubild und merkt ihn zur Veröffentlichung vor.
async fn beitrag(s: &Testserver, b: &mut Browser, args: Value, vorschaubild: Option<&str>) -> String {
    let t = s.ok(b, "text_anlegen", args).await;
    let tid = id(&t);
    if let Some(m) = vorschaubild { s.ok(b, "text_vorschaubild_setzen", json!({ "id": tid, "medium": m })).await; }
    s.ok(b, "text_veroeffentlichung_setzen", json!({ "id": tid, "veroeffentlicht": true })).await;
    tid
}

/// Ein Inlineformat über `teil` (UTF-16-Versätze); eine Fußnote steht am Ende von `teil`.
fn format(text: &str, teil: &str, art: &str, wert: Option<&str>) -> Value {
    let i = text.find(teil).unwrap_or_else(|| panic!("{teil} fehlt"));
    let von = text[..i].encode_utf16().count();
    let bis = von + teil.encode_utf16().count();
    let mut f = if art == "fussnote" { json!({ "art": art, "von": bis, "bis": bis }) } else { json!({ "art": art, "von": von, "bis": bis }) };
    if let Some(w) = wert { f["wert"] = json!(w); }
    f
}

/// Seite neu speichern (mit der aktuellen Revision).
async fn seite_speichern(s: &Testserver, b: &mut Browser, slug: &str, mut felder: Value) {
    let w = s.ok(b, "website_lesen", json!({})).await;
    let x = seite(&w, slug);
    felder["id"] = x["id"].clone();
    s.seite_aendern(b, json!(felder)).await;
}

/// Kennungen, die Tests brauchen.
pub struct Beispiel {
    pub blog: String,
}

/// Baut den Inhalt der Beispielwebsite (ohne zu veröffentlichen).
pub async fn bauen(s: &Testserver, alex: &mut Browser) -> Beispiel {
    // Begriffe.
    let werkstatt = id(&s.ok(alex, "kategorie_anlegen", json!({ "name": "Werkstatt" })).await);
    let reisen = id(&s.ok(alex, "kategorie_anlegen", json!({ "name": "Reisen" })).await);
    let notizen = id(&s.ok(alex, "kategorie_anlegen", json!({ "name": "Notizen & Skizzen" })).await);

    // Medien (fest erzeugt, PNG und JPEG, verschiedene Formate).
    let m_titel = hochladen(s, alex, "Werkbank.png", png(1600, 900, [184, 121, 31], [43, 37, 32], 1)).await;
    let m_portrait = hochladen(s, alex, "Portrait.png", png(600, 860, [120, 150, 170], [240, 230, 210], 2)).await;
    let m_quer = hochladen(s, alex, "Werkstatt aussen.jpg", jpeg(1200, 800, [90, 120, 80], [230, 220, 200], 3)).await;
    let m_quadrat = hochladen(s, alex, "Hobelbank.jpg", jpeg(700, 700, [160, 110, 70], [250, 240, 225], 4)).await;
    let m_klein = hochladen(s, alex, "Briefkasten.png", png(320, 240, [200, 60, 50], [250, 250, 245], 5)).await;
    let m_geheim = hochladen(s, alex, "Lesesaal.png", png(1000, 600, [40, 60, 90], [220, 225, 235], 6)).await;
    let g1 = hochladen(s, alex, "Brett.png", png(900, 600, [170, 130, 90], [60, 40, 20], 7)).await;
    let g2 = hochladen(s, alex, "Kante.jpg", jpeg(640, 960, [210, 190, 150], [80, 60, 40], 8)).await;
    let g3 = hochladen(s, alex, "Zwingen.png", png(800, 800, [100, 100, 110], [240, 200, 60], 9)).await;
    for (m, alt) in [(&m_titel, "Werkbank mit Hobel und Spänen"), (&m_quer, "Die Werkstatt von außen, ein Holzschuppen"), (&m_quadrat, "Eine alte Hobelbank aus Buche"), (&g1, "Ein frisch gesägtes Eichenbrett")] {
        s.ok(alex, "bibliothek_angaben_setzen", json!({ "id": m, "beschreibung": alt })).await;
    }
    s.ok(alex, "bibliothek_fokus_setzen", json!({ "id": m_quer, "fokus": { "x": 30, "y": 40 } })).await;

    let mut veroeffentlicht: Vec<String> = Vec::new();

    // Reihe: 14 Notizen in „Werkstatt“ (mit dem großen Beitrag 15 Texte in der Kategorie).
    let mut reihe: Vec<(String, Option<String>)> = Vec::new();
    for n in 1..=14u8 {
        let bild = if n % 2 == 0 {
            let name = if n % 4 == 0 { format!("Serie {n}.png") } else { format!("Serie {n}.jpg") };
            let inhalt = if n % 4 == 0 { png(840, 560, [60 + n * 12, 120, 180 - n * 9], [250, 240, 230], 10 + n) } else { jpeg(840, 560, [60 + n * 12, 140, 160 - n * 7], [245, 235, 220], 10 + n) };
            Some(hochladen(s, alex, &name, inhalt).await)
        } else {
            None
        };
        let vorschau = if n % 3 == 0 {
            match &bild {
                Some(b) => Some(b.clone()),
                None => Some(hochladen(s, alex, &format!("Titelbild {n}.png"), png(960, 640, [200, 170 - n * 5, 120], [40, 50, 60], 40 + n)).await),
            }
        } else {
            None
        };
        let mut kategorien = vec![json!(werkstatt)];
        if n % 4 == 0 { kategorien.push(json!(reisen)); }
        let mut bloecke = vec![json!({ "id": format!("n{n}-text"), "art": "absatz", "text": format!("Notiz {n} aus der Werkstatt: heute ging es um Maserung, Leim und Geduld.") })];
        if let Some(b) = &bild { bloecke.push(json!({ "id": format!("n{n}-bild"), "art": "abbildung", "text": format!("Arbeitsstand {n}."), "daten": { "medien": b } })); }
        let mut args = json!({ "titel": format!("Werkstattnotiz {n}"), "kategorien": kategorien, "bloecke": bloecke });
        if n % 2 == 1 { args["beschreibung"] = json!(format!("Kurze Notiz Nummer {n}.")); }
        let tid = beitrag(s, alex, args, vorschau.as_deref()).await;
        veroeffentlicht.push(tid.clone());
        reihe.push((tid, bild));
    }

    // Geschützt ohne Kurzbeschreibung in Listen, mit einem Bild nur hier.
    let intern_id = beitrag(s, alex, json!({
        "titel": "Lesesaal intern", "beschreibung": "Nur für Mitglieder des Lesesaals.",
        "kategorien": [reisen],
        "angaben": [{ "bezeichnung": "Ort", "wert": "Lesesaal im Hof" }],
        "bloecke": [
            { "id": "i-text", "art": "absatz", "text": "Dieser Beitrag ist nur mit Passwort lesbar." },
            { "id": "i-bild", "art": "abbildung", "text": "Der Lesesaal.", "daten": { "medien": m_geheim, "alt": "Ein Lesesaal mit Holzregalen" } }
        ]
    }), None).await;
    s.ok(alex, "text_website_schutz_setzen", json!({ "id": intern_id, "passwort": PASSWORT_BEITRAG })).await;
    veroeffentlicht.push(intern_id);

    // Geschützt mit Kurzbeschreibung in Listen (kurzZeigen).
    let brief_id = beitrag(s, alex, json!({
        "titel": "Mitgliederbrief Frühjahr", "beschreibung": "Neuigkeiten für Mitglieder: Termine und Holzpreise.",
        "kategorien": [notizen],
        "bloecke": [{ "id": "m-text", "art": "absatz", "text": "Liebe Mitglieder, der Frühjahrskurs beginnt im April." }]
    }), None).await;
    s.ok(alex, "text_website_schutz_setzen", json!({ "id": brief_id, "passwort": PASSWORT_BEITRAG })).await;
    s.ok(alex, "text_website_schutz_setzen", json!({ "id": brief_id, "kurzZeigen": true })).await;
    veroeffentlicht.push(brief_id);

    // Klänge: Einbettungen (Spotify, Bandcamp), kleines Bild ohne Größen, Vorschaubild nicht im Text.
    let bandcamp = "<iframe style=\"border: 0; width: 100%; height: 120px;\" src=\"https://bandcamp.com/EmbeddedPlayer/album=1234567890/size=large/bgcol=ffffff/linkcol=0687f5/tracklist=false/artwork=small/transparent=true/\" seamless><a href=\"https://x.bandcamp.com/album/y\">Y</a></iframe>";
    let klang_id = beitrag(s, alex, json!({
        "titel": "Klänge aus der Werkstatt", "beschreibung": "Geräusche von Hobel und Säge, aufgenommen und vertont.",
        "kategorien": [notizen],
        "bloecke": [
            { "id": "k-text", "art": "absatz", "text": "Ein Album mit Geräuschen aus der Werkstatt." },
            { "id": "k-spotify", "art": "einbettung", "text": "", "daten": { "adresse": "https://open.spotify.com/intl-de/album/4aawyAB9vmqN3uQ7FjRGTy?si=x", "titel": "Werkstattgeräusche" } },
            { "id": "k-bandcamp", "art": "einbettung", "text": "", "daten": { "adresse": bandcamp } },
            { "id": "k-bild", "art": "abbildung", "text": "Der Briefkasten am Tor.", "daten": { "medien": m_klein } }
        ]
    }), Some(&m_titel)).await;
    veroeffentlicht.push(klang_id.clone());

    // Der große Beitrag mit allen Blockarten, Inlineformaten und Angaben.
    let einleitung = "Ein Jahr mit Holz und Licht: langsam statt schnell, mit der Werkzeugliste und dem Verband an der Hobelbank.";
    let formate = json!([
        format(einleitung, "Holz", "fett", None),
        format(einleitung, "Licht", "kursiv", None),
        format(einleitung, "langsam", "unterstrichen", None),
        format(einleitung, "schnell", "durchgestrichen", None),
        format(einleitung, "Werkzeugliste", "link", Some("/ueber-mich")),
        format(einleitung, "Verband", "link", Some("https://example.org/verband")),
        format(einleitung, "Hobelbank", "fussnote", Some("Eine alte Bank aus Buche."))
    ]);
    let jahr_id = beitrag(s, alex, jahr(einleitung, formate, [&werkstatt, &reisen], [&m_quadrat, &m_portrait, &m_quer, &g1, &g2, &g3]), Some(&m_quer)).await;
    veroeffentlicht.push(jahr_id.clone());

    // Entwurf: angelegt, nie freigegeben.
    s.ok(alex, "text_anlegen", json!({ "titel": "Entwurf: Neue Werkbank", "kategorien": [werkstatt], "bloecke": [{ "art": "absatz", "text": "Noch nicht fertig." }] })).await;

    // Feste Daten: der älteste zuerst, je 11 Tage und 37 Minuten später.
    let beginn = Zeitpunkt::aus_utc(2025, 1, 6, 9, 15, 0).unwrap();
    for (i, tid) in veroeffentlicht.iter().enumerate() {
        let am = beginn + Dauer::tage(11 * i as i64) + Dauer::minuten(37 * i as i64);
        sqlx::query("UPDATE texte SET veroeffentlicht_am = $2 WHERE id = $1").bind(uuid::Uuid::parse_str(tid).unwrap()).bind(am).execute(&s.z.db).await.unwrap();
    }

    // Seiten.
    let w = s.ok(alex, "website_lesen", json!({})).await;
    let blog = id(seite(&w, "/blog"));
    let ueber = id(seite(&w, "/ueber-mich"));
    let kontakt = id(seite(&w, "/kontakt"));
    seite_speichern(s, alex, "/", json!({ "titel": "Start", "beschreibung": "Holz, Licht und Notizen aus einer kleinen Werkstatt.", "bloecke": [
        { "id": "start-aufmacher", "art": "aufmacher", "daten": { "titel": "Werkstatt Beispiel", "text": "Möbel, Notizen und Reisen aus einer kleinen Werkstatt.\n\nAlles von Hand.", "cta": "Zum Blog", "medien": m_titel, "alt": "Werkbank mit Werkzeug" } },
        { "id": "start-text", "art": "text", "daten": { "titel": "Willkommen", "text": "Hier entstehen Tische, Regale und Kisten.\n\nUnd ab und zu ein Text darüber." } },
        { "id": "start-karten", "art": "kartenraster", "daten": { "titel": "Was hier entsteht", "karten": [{ "titel": "Möbel", "text": "Aus Eiche und Linde." }, { "titel": "Notizen", "text": "Über das Arbeiten." }, { "titel": "Reisen", "text": "Zu Sägewerken und Wäldern." }] } },
        { "id": "start-liste", "art": "textliste", "daten": { "titel": "Neu im Blog" } },
        { "id": "start-aufruf", "art": "aufruf", "daten": { "titel": "Ein Auftrag?", "text": "Schreib mir, was du brauchst.", "cta": "Kontakt aufnehmen" } },
        { "id": "start-links", "art": "links", "daten": { "titel": "Anderswo", "text": "Freunde und Werkzeuge.", "links": [{ "beschriftung": "Verband", "adresse": "https://example.org/verband" }, { "beschriftung": "Über mich", "adresse": "/ueber-mich" }] } }
    ] })).await;
    seite_speichern(s, alex, "/blog", json!({ "titel": "Blog", "beschreibung": "Alle Beiträge aus der Werkstatt.", "bloecke": [
        { "id": "blog-liste", "art": "textliste", "daten": { "titel": "Blog" } }
    ] })).await;
    seite_speichern(s, alex, "/ueber-mich", json!({ "titel": "Über mich", "bloecke": [
        { "id": "ueber-bildtext", "art": "bild_text", "daten": { "titel": "Über mich", "text": "Ich baue Möbel aus heimischem Holz.\n\nSeit 2019 in Beispielstadt.", "medien": m_portrait, "alt": "Porträt in der Werkstatt" } },
        { "id": "ueber-textbild", "art": "text_bild", "daten": { "titel": "Die Werkstatt", "text": "Ein Schuppen mit großem Fenster.", "medien": m_quer } },
        { "id": "ueber-tabelle", "art": "tabelle", "daten": { "titel": "Zahlen", "zeilen": [["Jahr", "Stücke"], ["2024", "14"], ["2025", "21"]] } },
        { "id": "ueber-schritte", "art": "schritte", "daten": { "titel": "So arbeite ich", "schritte": ["Zuhören", "Zeichnen", "Bauen"] } },
        { "id": "ueber-info", "art": "infokasten", "daten": { "text": "Besuche nur nach Absprache." } },
        { "id": "ueber-spalten", "art": "spalten", "daten": { "links": "Vormittags wird gesägt.", "rechts": "Nachmittags wird geschliffen und geölt." } },
        { "id": "ueber-zitat", "art": "zitat", "daten": { "text": "Holz verzeiht viel, aber nicht alles.", "von": "Werkstatt Beispiel" } },
        { "id": "ueber-abbildung", "art": "abbildung", "daten": { "medien": m_quadrat, "text": "Die Hobelbank.", "alt": "Hobelbank von oben" } },
        { "id": "ueber-umbruch", "art": "umbruch", "daten": {} },
        { "id": "ueber-galerie", "art": "galerie", "daten": { "titel": "Stücke", "spalten": 2, "bilder": [{ "medien": g1, "alt": "Brett", "unterschrift": "Ein Brett" }, { "medien": g3, "alt": "Zwingen" }] } },
        { "id": "ueber-video", "art": "einbettung", "daten": { "adresse": "https://vimeo.com/76979871", "titel": "Ein Film über Holz" } },
        { "id": "ueber-links", "art": "links", "daten": { "titel": "Mehr", "links": [{ "beschriftung": "Blog", "adresse": "/blog" }, { "beschriftung": "Werkstattverband", "adresse": "https://example.org/werkstattverband" }] } }
    ] })).await;
    seite_speichern(s, alex, "/kontakt", json!({ "titel": "Kontakt", "beschreibung": "So erreichst du die Werkstatt.", "bloecke": [
        { "id": "kontakt-block", "art": "kontakt", "daten": { "titel": "Kontakt", "text": "Schreib mir eine E-Mail.", "email": "post@beispiel.example.org" } },
        { "id": "kontakt-formular", "art": "kontaktformular", "daten": { "titel": "Nachricht schreiben", "text": "Oder nutze das Formular.", "medien": m_klein, "alt": "Briefkasten am Tor", "bildZuerst": true } }
    ] })).await;
    let anlegen = |titel: &'static str, slug: &'static str, bloecke: Value| json!({ "titel": titel, "slug": slug, "navigation": "keine", "bloecke": bloecke });
    let presse = id(&s.seite_anlegen(alex, anlegen("Presse", "presse", json!([
        { "id": "presse-text", "art": "text", "daten": { "titel": "Presse", "text": "Pressebilder und Hörproben auf Anfrage." } },
        { "id": "presse-spotify", "art": "einbettung", "daten": { "adresse": "https://open.spotify.com/intl-de/album/4aawyAB9vmqN3uQ7FjRGTy?si=x", "titel": "Werkstattgeräusche" } },
        { "id": "presse-bandcamp", "art": "einbettung", "daten": { "adresse": bandcamp } },
        { "id": "presse-aufruf", "art": "aufruf", "daten": { "titel": "Pressebilder", "text": "Alle Bilder in hoher Auflösung.", "cta": "Zur Startseite", "link": "/" } }
    ]))).await);
    let impressum = id(&s.seite_anlegen(alex, anlegen("Impressum", "impressum", json!([
        { "id": "impressum-text", "art": "text", "daten": { "titel": "Impressum", "text": "Werkstatt Beispiel\nMusterweg 1\n00000 Beispielstadt" } }
    ]))).await);
    let datenschutz = id(&s.seite_anlegen(alex, anlegen("Datenschutz", "datenschutz", json!([
        { "id": "datenschutz-text", "art": "text", "daten": { "titel": "Datenschutzerklärung", "text": "Diese Website setzt keine Cookies zur Wiedererkennung." } }
    ]))).await);
    s.seite_anlegen(alex, anlegen("Intern", "intern", json!([
        { "id": "intern-text", "art": "text", "daten": { "titel": "Intern", "text": "Nur für Freunde der Werkstatt." } }
    ]))).await;
    seite_speichern(s, alex, "/intern", json!({ "schutz": { "aktiv": true, "passwort": PASSWORT_SEITE } })).await;

    // Blog, Menü, Fuß, Farben, Optionen.
    s.ok(alex, "website_blog_setzen", json!({ "seiteId": blog, "layout": "liste" })).await;
    s.ok(alex, "website_menue_setzen", json!({ "reihenfolge": [blog, ueber, presse, kontakt, "suche"], "aus": [] })).await;
    s.ok(alex, "website_angaben_setzen", json!({ "email": "post@beispiel.example.org", "telefon": "+49 30 1234567" })).await;
    s.ok(alex, "website_rahmen_setzen", json!({
        "kontaktZeigen": true,
        "impressum": { "seite": impressum }, "datenschutz": { "seite": datenschutz },
        "sozial": [
            { "plattform": "instagram", "url": "https://www.instagram.com/werkstatt.beispiel" },
            { "plattform": "mastodon", "url": "https://mastodon.social/@werkstatt" },
            { "plattform": "github", "url": "https://github.com/werkstatt-beispiel" },
            { "plattform": "bandcamp", "url": "https://werkstatt.bandcamp.com" }
        ]
    })).await;
    s.ok(alex, "website_farben_setzen", json!({ "schema": "eigen", "eigene": { "hintergrund": "#f8f3ea", "text": "#2b2520", "akzent": "#b8791f" } })).await;

    // Logo und Favicon.
    let a = mehrteilig(s, alex, "/api/website/logo", &[("bild", "logo.png", &logo_png(344, 104, [184, 121, 31]))]).await;
    assert_eq!(a.status, StatusCode::OK, "Logo: {}", a.text);
    let a = mehrteilig(s, alex, "/api/website/favicon", &[("bild", "favicon.png", &favicon())]).await;
    assert_eq!(a.status, StatusCode::OK, "Favicon: {}", a.text);

    // Kontaktformular: die Adresse für die Benachrichtigung.
    s.ok(alex, "website_kontaktformular_setzen", json!({ "empfaenger": "post@beispiel.example.org" })).await;

    Beispiel { blog }
}

/// Der große Beitrag: alle Blockarten der Texte.
fn jahr(einleitung: &str, formate: Value, [werkstatt, reisen]: [&String; 2], [m_quadrat, m_portrait, m_quer, g1, g2, g3]: [&String; 6]) -> Value {
    json!({
        "titel": "Ein Jahr in der Werkstatt", "beschreibung": "Rückblick mit Bildern, Tabellen und einer Zeitleiste.",
        "kategorien": [werkstatt, reisen],
        "angaben": [{ "bezeichnung": "Ort", "wert": "Beispielstadt" }, { "bezeichnung": "Zeitraum", "wert": "2025" }],
        "bloecke": [
            { "id": "w-einleitung", "art": "absatz", "text": einleitung, "daten": { "formate": { "t": formate } } },
            { "id": "w-h2", "art": "ueberschrift", "text": "Werkzeuge und Wege", "daten": { "ebene": 2 } },
            { "id": "w-zitat", "art": "zitat", "text": "Wer langsam hobelt, sieht mehr.", "daten": { "von": "Eine alte Tischlerin" } },
            { "id": "w-l1", "art": "liste", "text": "Hobel" },
            { "id": "w-l2", "art": "liste", "text": "Säge" },
            { "id": "w-l3", "art": "liste", "text": "Stemmeisen" },
            { "id": "w-h3", "art": "ueberschrift", "text": "In dieser Reihenfolge", "daten": { "ebene": 3 } },
            { "id": "w-n1", "art": "liste", "text": "Anzeichnen", "daten": { "nummeriert": true } },
            { "id": "w-n2", "art": "liste", "text": "Sägen", "daten": { "nummeriert": true } },
            { "id": "w-n3", "art": "liste", "text": "Putzen", "daten": { "nummeriert": true } },
            { "id": "w-bildtext", "art": "bild_text", "text": "Die Hobelbank im Morgenlicht.", "daten": { "medien": m_quadrat, "alt": "Hobelbank im Licht" } },
            { "id": "w-textbild", "art": "text_bild", "text": "Späne auf dem Boden.", "daten": { "medien": m_portrait } },
            { "id": "w-tabelle", "art": "tabelle", "text": "Holz\tHärte\tGeruch\nEiche\thart\therb\nLinde\tweich\tmild" },
            { "id": "w-schritte", "art": "schritte", "text": "Brett aussuchen\nAbrichten\nDickenhobeln" },
            { "id": "w-check", "art": "checkliste", "text": "Leim kaufen\nKlingen schärfen\nBoden fegen", "daten": { "erledigt": [true, false, true] } },
            { "id": "w-info", "art": "infokasten", "text": "Alle Maße in Millimetern." },
            { "id": "w-spalten", "art": "spalten", "text": "Links steht der Plan.", "daten": { "rechts": "Rechts steht, was daraus wurde." } },
            { "id": "w-abbildung", "art": "abbildung", "text": "Die Werkstatt von außen.", "daten": { "medien": m_quer } },
            { "id": "w-umbruch", "art": "umbruch", "text": "" },
            { "id": "w-galerie", "art": "galerie", "text": "", "daten": { "spalten": 3, "bilder": [
                { "medien": g1, "alt": "Brett", "unterschrift": "Eiche, frisch gesägt" },
                { "medien": g2, "alt": "Kante" },
                { "medien": g3, "alt": "Leimzwingen", "unterschrift": "Zwingen" }
            ] } },
            { "id": "w-video", "art": "einbettung", "text": "", "daten": { "adresse": "https://www.youtube.com/watch?v=dQw4w9WgXcQ", "titel": "Rundgang durch die Werkstatt" } },
            { "id": "w-bildfolge", "art": "bildfolge", "text": "", "daten": { "spalten": 2, "bilder": [
                { "medien": g1, "unterschrift": "Erst so", "blasen": [{ "art": "sprache", "text": "Das wird ein Tisch." }] },
                { "medien": g2, "unterschrift": "dann so", "blasen": [{ "art": "gedanke", "text": "Oder ein Regal?" }, { "art": "erzaehlung", "text": "Zwei Wochen später." }] }
            ] } },
            { "id": "w-karten", "art": "karten", "text": "", "daten": { "eintraege": [{ "titel": "Eiche", "text": "Hart und schwer." }, { "titel": "Linde", "text": "Weich und hell." }] } },
            { "id": "w-zahlen", "art": "kennzahlen", "text": "", "daten": { "eintraege": [{ "wert": "12", "text": "Bretter" }, { "wert": "3", "text": "Wochen" }] } },
            { "id": "w-fragen", "art": "fragen", "text": "", "daten": { "eintraege": [{ "frage": "Welcher Leim?", "antwort": "Weißleim, wasserfest." }] } },
            { "id": "w-zeit", "art": "zeitleiste", "text": "", "daten": { "eintraege": [{ "zeit": "März", "titel": "Holz gekauft", "text": "Beim Sägewerk." }, { "zeit": "April", "titel": "Fertig", "text": "Geölt und aufgestellt." }] } },
            { "id": "w-trenn", "art": "trennlinie", "text": "" },
            { "id": "w-block", "art": "absatz", "text": "Ein Absatz im Blocksatz, lang genug, damit man sieht, dass beide Ränder gerade sind, wenn die Zeile umbricht.", "daten": { "ausrichtung": "blocksatz" } },
            { "id": "w-schluss", "art": "absatz", "text": "Danke fürs Lesen.", "daten": { "ausrichtung": "zentriert" } }
        ]
    })
}
