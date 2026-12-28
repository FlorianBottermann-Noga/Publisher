//! Passwortgeschützte Beiträge (ab 0.4.0, Entwurf 0.4.0 §4, docs/TEXTE.md; ab 1.0.0 verschlüsselt,
//! E12, docs/UMBAU.md 12.2): je Regel ein Test mit Gegenprobe, geprüft an der statischen Website,
//! wie `statik` sie baut.
//!
//! Der Inhalt eines geschützten Beitrags steht nirgends im Klartext (Beitrag, Feed, Sitemap,
//! Listen, Kacheln, Startseite, Kategorie, Kopf, Bilder, `stand.json`);
//! mit dem Passwort öffnet er sich, mit einem anderen nicht; jeder Beitrag hat seinen eigenen
//! Schlüssel, an seine Adresse gebunden; ein neues Passwort gilt mit dem nächsten Bau; ein
//! gemeinsames Bild bleibt öffentlich; Entfernen; Regeln des Passworts; das Passwort steht in
//! keinem Protokoll, keiner Datei und keiner Antwort.

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::statisch::{self, Ausgabe};
use gemeinsam::{Browser, Testserver};
use publisher::statik::{self, verschluesselung};
use serde_json::{json, Value};
use std::sync::{Mutex, OnceLock};

const PASSWORT: &str = "Lesesaal-Passwort-2026";
const GEHEIM: &str = "GEHEIMER-INHALT-7F3";
const KURZ: &str = "GEHEIME-KURZBESCHREIBUNG";
const ORT: &str = "GEHEIMER-ORT";
const OFFEN: &str = "OFFENER-INHALT-2C1";
const OFFEN_KURZ: &str = "OFFENE-KURZBESCHREIBUNG";

// ------------------------------------------------------------ Protokoll mitschreiben

static PUFFER: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Schreibt alle Felder jedes Ereignisses und jedes Abschnitts in [`PUFFER`] (alle Stufen).
struct Mitschrift;

struct Felder;

impl tracing::field::Visit for Felder {
    fn record_str(&mut self, f: &tracing::field::Field, v: &str) {
        PUFFER.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(format!("{}={v}\n", f.name()).as_bytes());
    }
    fn record_debug(&mut self, f: &tracing::field::Field, v: &dyn std::fmt::Debug) {
        PUFFER.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(format!("{}={v:?}\n", f.name()).as_bytes());
    }
}

impl tracing::Subscriber for Mitschrift {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool { true }
    fn new_span(&self, a: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        a.record(&mut Felder);
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, r: &tracing::span::Record<'_>) { r.record(&mut Felder) }
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, e: &tracing::Event<'_>) { e.record(&mut Felder) }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

/// Schreibt das Protokoll des Servers (alle Stufen) in [`PUFFER`], für den Nachweis, dass das
/// Passwort in keinem Protokoll steht. Einmal je Testprogramm.
fn protokoll_an() {
    static AN: OnceLock<()> = OnceLock::new();
    AN.get_or_init(|| {
        let _ = tracing::subscriber::set_global_default(Mitschrift);
    });
}

fn protokoll() -> String { String::from_utf8_lossy(&PUFFER.lock().unwrap_or_else(|e| e.into_inner())).into_owned() }

// ------------------------------------------------------------ Aufbau

async fn eingerichtet() -> (Testserver, Browser) { gemeinsam::eingerichtet("Alex Beispiel", "Texte über Stadtklima.").await }

fn png(breite: u32, hoehe: u32, farbe: u8) -> Vec<u8> {
    let bild = image::RgbImage::from_fn(breite, hoehe, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, farbe]));
    let mut aus = std::io::Cursor::new(Vec::new());
    bild.write_to(&mut aus, image::ImageFormat::Png).expect("PNG");
    aus.into_inner()
}

async fn bild_hochladen(s: &Testserver, b: &Browser, name: &str, bild: &[u8]) -> String {
    let grenze = "----publisher-beitragsschutz";
    let mut k: Vec<u8> = format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: image/png\r\n\r\n").into_bytes();
    k.extend_from_slice(bild);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    let mut r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    if let Some(c) = b.cookie_kopf() {
        r = r.header(header::COOKIE, c);
    }
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

/// Legt einen Text an, gibt ihn intern frei und merkt ihn vor; liefert (Kennung, Slug). Texte, die
/// geschützt werden, tragen die Angabe [`ORT`], offene („Offen…“) eine andere.
async fn text_vormerken(s: &Testserver, b: &mut Browser, titel: &str, kurz: &str, bloecke: Value, kategorien: Value) -> (String, String) {
    let ort = if titel.starts_with("Offen") { "Offener Ort" } else { ORT };
    let t = s
        .ok(b, "text_anlegen", json!({ "titel": titel, "beschreibung": kurz, "kategorien": kategorien, "bloecke": bloecke, "angaben": [{ "bezeichnung": "Ort", "wert": ort }] }))
        .await;
    let id = t["id"].as_str().unwrap().to_string();
    let k = s.ok(b, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true })).await;
    (id, k["slug"].as_str().unwrap().to_string())
}

struct Lage {
    s: Testserver,
    alex: Browser,
    id: String,
    slug: String,
    /// Bild nur im geschützten Beitrag: die öffentliche Datei (ohne Metadaten; kleinere Größen
    /// gibt es ab 1.0.0 nicht).
    sha: String,
    offen_slug: String,
    offen_sha: String,
    kategorie: String,
    /// SHA-256 der Originale in der Bibliothek (so adressiert die Vorschau ihre Bilder): das Bild
    /// nur im geschützten Beitrag und das des offenen Beitrags.
    original: String,
    offen_original: String,
}

impl Lage {
    fn adresse(&self) -> String { format!("/beitraege/{}/", self.slug) }
    fn uuid(&self) -> uuid::Uuid { uuid::Uuid::parse_str(&self.id).unwrap() }
}

/// Eine Website mit einem geschützten Beitrag (Bild, Kurzbeschreibung, Angaben) und einem
/// ungeschützten zur Gegenprobe, beide veröffentlicht.
async fn lage() -> Lage {
    let (s, mut alex) = eingerichtet().await;
    let kat = s.ok(&mut alex, "kategorie_anlegen", json!({ "name": "Mitglieder" })).await;
    let bild = bild_hochladen(&s, &alex, "Lesesaal.png", &png(1000, 600, 40)).await;
    let offen_bild = bild_hochladen(&s, &alex, "Marktplatz.png", &png(120, 80, 200)).await;
    let (id, slug) = text_vormerken(
        &s,
        &mut alex,
        "Lesesaal für Mitglieder",
        KURZ,
        json!([{ "art": "absatz", "text": GEHEIM }, { "art": "abbildung", "text": "Bildunterschrift GEHEIM", "daten": { "medien": bild } }]),
        json!([kat["id"]]),
    )
    .await;
    let r = s.ok(&mut alex, "text_website_schutz_setzen", json!({ "id": id, "passwort": PASSWORT })).await;
    assert_eq!(r["websiteSchutz"], json!({ "kurzZeigen": false }), "{r}");
    let (_, offen_slug) = text_vormerken(
        &s,
        &mut alex,
        "Offener Beitrag",
        OFFEN_KURZ,
        json!([{ "art": "absatz", "text": OFFEN }, { "art": "abbildung", "text": "Markt", "daten": { "medien": offen_bild } }]),
        json!([kat["id"]]),
    )
    .await;
    let v = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(v["bericht"]["warnungen"], json!([]), "{v}");
    let inhalt = stand(&s).await;
    assert_eq!(inhalt["format"], 8);
    let m = &inhalt["medien"][&bild];
    let sha = m["sha256"].as_str().unwrap().to_string();
    assert!(m.get("varianten").is_none(), "keine kleineren Größen: {m}");
    assert_eq!(m["nur_geschuetzt"], json!([id]), "nur geschützt: {m}");
    let offen_sha = inhalt["medien"][&offen_bild]["sha256"].as_str().unwrap().to_string();
    let original = original_von(&s, &bild).await;
    let offen_original = original_von(&s, &offen_bild).await;
    Lage { s, alex, id, slug, sha, offen_slug, offen_sha, kategorie: "mitglieder".into(), original, offen_original }
}

/// SHA-256 des Originals eines Mediums der Bibliothek.
async fn original_von(s: &Testserver, medium: &str) -> String {
    sqlx::query_scalar("SELECT sha256 FROM medien WHERE id = $1").bind(uuid::Uuid::parse_str(medium).unwrap()).fetch_one(&s.z.db).await.unwrap()
}

async fn stand(s: &Testserver) -> Value {
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    serde_json::from_str(&inhalt).unwrap()
}

/// Was vom geschützten Beitrag nie im Klartext hinausgeht.
const GEHEIMNISSE: [&str; 5] = [GEHEIM, KURZ, ORT, "Bildunterschrift GEHEIM", "argon2"];

/// Nichts vom Inhalt in irgendeiner Datei der Ausgabe (Web-Ordner und `publisher/`): kein Text, keine
/// Prüfsumme der Bilder, keine Datei mit den Bytes eines der Bilder.
fn nirgends(was: &str, a: &Ausgabe, l: &Lage) {
    for x in GEHEIMNISSE {
        assert_eq!(a.wo_ueberall(x.as_bytes()), None, "{was}: {x}");
    }
    let ablage = l.s.z.konfig.daten.join("oeffentlich");
    let sha = &l.sha;
    assert_eq!(a.wo_ueberall(sha.as_bytes()), None, "{was}: Prüfsumme {sha}");
    let bytes = std::fs::read(ablage.join(sha)).expect("Bild in der Ablage");
    for (p, b) in &a.web {
        assert!(b != &bytes && statik::sha256(b) != *sha, "{was}: {p} ist das Bild {sha}");
    }
}

/// Ein Text ohne Inhalt des geschützten Beitrags (eine Seite, ein Feed).
fn ohne_inhalt(was: &str, text: &str, l: &Lage) {
    for x in GEHEIMNISSE {
        assert!(!text.contains(x), "{was}: {x} steht darin:\n{text}");
    }
    assert!(!text.contains(l.sha.as_str()), "{was}: Bild {} steht darin:\n{text}", l.sha);
}

/// Alle Zeilen einer Tabelle als Text (jede Spalte), für die Suche nach Passwort und Hash.
async fn zeilen(s: &Testserver, sql: &'static str) -> Vec<String> { sqlx::query_scalar(sql).fetch_all(&s.z.db).await.unwrap() }

// ------------------------------------------------------------ Ohne Passwort: nirgends Inhalt

#[tokio::test]
async fn ohne_passwort_steht_der_inhalt_nirgends() {
    let l = lage().await;
    let a = Ausgabe::lesen(&l.s).await;
    nirgends("Ausgabe", &a, &l);

    // Die Beitragsseite: Kopf und Passwortfenster mit Tresor, sonst nichts.
    let h = a.muss(&l.adresse());
    assert!(statisch::verschluesselt(&h), "{h}");
    // Ohne Konten trägt ein Beitrag keine Person: keine Autorzeile, Titel und Datum bleiben.
    assert!(h.contains("<h1 class=\"titel\">Lesesaal für Mitglieder</h1>") && !h.contains("class=\"autor\"") && h.contains("<time datetime="), "{h}");
    assert!(h.contains("Dieser Beitrag ist passwortgeschützt.") && h.contains("<form class=\"schutz-form entschluesseln\">"), "{h}");
    assert!(h.contains("class=\"schutz-marke\"") && h.contains("<span class=\"unsichtbar\">Passwortgeschützt</span>"), "{h}");
    assert!(
        h.contains("<meta name=\"robots\" content=\"noindex\">") && !h.contains("og:description") && !h.contains("og:image") && !h.contains("rel=\"canonical\""),
        "{h}"
    );
    assert!(!h.contains("ld+json"), "kein JSON-LD");
    assert!(h.contains("/theme/entschluesseln-") && h.contains(".js\" defer"), "das Skript zum Öffnen: {h}");
    // Gegenprobe: Der offene Beitrag ist Klartext, ohne Tresor und ohne das Skript.
    let o = a.muss(&format!("/beitraege/{}/", l.offen_slug));
    assert!(o.contains(OFFEN) && !statisch::verschluesselt(&o) && !o.contains("entschluesseln"), "{o}");

    // Eine Sprache je Website (E3): keine englische Fassung, auch nicht verschlüsselt.
    assert!(a.web.keys().all(|p| !p.starts_with("en/")), "{:?}", a.web.keys().collect::<Vec<_>>());

    // Listen, Startseite, Kategorie: Titel und Zeichen, keine Kurzbeschreibung, kein Bild.
    for p in ["/", "/blog/", &format!("/kategorie/{}/", l.kategorie)] {
        let t = a.muss(p);
        ohne_inhalt(p, &t, &l);
        assert!(t.contains(&format!("/beitraege/{}/\"", l.slug)) && t.contains("schutz-marke"), "{p}: Eintrag mit Zeichen: {t}");
        // Gegenprobe: Der offene Beitrag zeigt Kurzbeschreibung und Bild.
        if p.contains("blog") || p.contains("kategorie") {
            assert!(t.contains(OFFEN_KURZ) && t.contains(&l.offen_sha), "{p}: Gegenprobe: {t}");
        }
        assert!(!t.contains("entschluesseln"), "{p}: Listen brauchen kein Skript zum Öffnen");
    }

    // Feed: nur Titel und Link; der offene Beitrag mit Inhalt.
    let f = a.muss("/feed.xml");
    let eintrag = f.split("<entry").find(|e| e.contains(&format!("/beitraege/{}/\"", l.slug))).expect("Eintrag des geschützten Beitrags");
    assert!(!eintrag.contains("<summary>") && !eintrag.contains("<content") && !eintrag.contains("<category"), "{eintrag}");
    assert!(eintrag.contains("<title>"), "{eintrag}");
    assert!(f.contains(OFFEN), "Gegenprobe");

    // Sitemap: ohne den geschützten Beitrag, mit dem offenen.
    let m = a.muss("/sitemap.xml");
    assert!(!m.contains(&format!("/beitraege/{}/<", l.slug)), "{m}");
    assert!(m.contains(&format!("/beitraege/{}/<", l.offen_slug)), "Gegenprobe: {m}");

    // Bilder: Von dem Bild nur im geschützten Beitrag gibt es keine Datei unter seiner Prüfsumme,
    // nur verschlüsselte; das offene Bild liegt da.
    assert!(a.web.keys().all(|p| !p.contains(l.sha.as_str())), "{}", l.sha);
    assert!(a.web.keys().any(|p| p.starts_with(&format!("medien/{}", l.offen_sha))), "Gegenprobe");
    let bin: Vec<&String> = a.web.keys().filter(|p| p.ends_with(".bin")).collect();
    assert_eq!(bin.len(), 1, "ein verschlüsseltes Bild: {bin:?}");
}

// ------------------------------------------------------------ Mit Passwort

#[tokio::test]
async fn mit_dem_passwort_oeffnet_sich_der_inhalt() {
    let l = lage().await;
    let a = Ausgabe::lesen(&l.s).await;
    let g = a.oeffnen(&l.adresse(), PASSWORT).expect("das Passwort öffnet den Beitrag");
    let h = &g.html;
    assert!(h.contains(GEHEIM) && h.contains(ORT) && h.contains("Bildunterschrift GEHEIM"), "{h}");
    assert!(h.contains("<h1") && h.contains("Lesesaal für Mitglieder"), "{h}");
    // Das Bild: im Inhalt unter der Adresse seiner Datei, ohne `srcset`; die Angaben nennen die
    // verschlüsselte Datei, und die öffnet sich zu genau der Datei ohne Metadaten.
    assert!(h.contains(&format!("src=\"/medien/{}-1000.png\"", l.sha)) && !h.contains("srcset"), "{h}");
    assert_eq!(g.bilder.keys().collect::<Vec<_>>(), vec![&l.sha], "{:?}", g.bilder);
    let angabe = &g.bilder[&l.sha];
    assert_eq!(angabe["typ"], "image/png");
    let bytes = a.bild(angabe).expect("das Bild öffnet sich");
    assert_eq!(bytes, std::fs::read(l.s.z.konfig.daten.join("oeffentlich").join(&l.sha)).unwrap());
    // Was sich öffnet, folgt denselben Regeln wie jede Seite (die Prüfung des Baus): keine
    // Skripte, keine Stile, keine Ereignisattribute.
    let b = statik::pruefung::seite(h);
    assert!(b.verstoesse.is_empty() && b.skripte.is_empty() && b.richtlinien.is_empty(), "{b:?}");

    // Gegenproben: ein anderes Passwort, ein leeres, ein fast richtiges.
    for falsch in ["Lesesaal-Passwort-2025", "", " Lesesaal-Passwort-2026", "lesesaal-passwort-2026"] {
        assert!(a.oeffnen(&l.adresse(), falsch).is_none(), "{falsch:?}");
    }
    // Dasselbe Passwort in Unicode anders geschrieben (NFD) öffnet ebenso (NFC beim Ableiten).
    let s = &l.s;
    let mut alex = l.alex.clone();
    s.ok(&mut alex, "text_website_schutz_setzen", json!({ "id": l.id, "passwort": "Bücherstube-2026" })).await;
    let a = Ausgabe::lesen(s).await;
    assert!(a.oeffnen(&l.adresse(), "Bu\u{308}cherstube-2026").is_some(), "NFD");
    assert!(a.oeffnen(&l.adresse(), "Bücherstube-2026").is_some(), "NFC");
}

#[tokio::test]
async fn jeder_beitrag_hat_seinen_schluessel() {
    let mut l = lage().await;
    let (b_id, b_slug) = text_vormerken(&l.s, &mut l.alex, "Zweiter Lesesaal", "", json!([{ "art": "absatz", "text": "ZWEITER-INHALT" }]), json!([])).await;
    l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": b_id, "passwort": PASSWORT })).await;
    l.s.ok(&mut l.alex, "website_veroeffentlichen", json!({})).await;
    let a = Ausgabe::lesen(&l.s).await;
    assert_eq!(a.wo(b"ZWEITER-INHALT"), None);
    let erster = a.muss(&l.adresse());
    let zweiter = a.muss(&format!("/beitraege/{b_slug}/"));
    assert!(a.oeffnen(&format!("/beitraege/{b_slug}/"), PASSWORT).unwrap().html.contains("ZWEITER-INHALT"), "Gegenprobe");
    // Dasselbe Passwort, aber je Beitrag ein eigenes Salz und damit ein eigener Schlüssel.
    let salz = |h: &str| h.split("data-salz=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
    assert_ne!(salz(&erster), salz(&zweiter));
    // Der Tresor ist an seine Adresse gebunden: An anderer Stelle öffnet er sich nicht.
    assert!(statisch::oeffnen(&erster, &l.adresse(), PASSWORT).is_some(), "Gegenprobe");
    assert!(statisch::oeffnen(&erster, &format!("/beitraege/{b_slug}/"), PASSWORT).is_none());
    assert!(statisch::oeffnen(&erster, "/", PASSWORT).is_none());

    // Eine geschützte Seite mit demselben Passwort: ebenfalls ein eigener Schlüssel.
    let mut alex = l.alex.clone();
    let w = l.s.ok(&mut alex, "website_lesen", json!({})).await;
    let ueber = w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == "/ueber-mich").unwrap().clone();
    l.s.seite_aendern(&mut alex, json!({ "id": ueber["id"], "schutz": { "aktiv": true, "passwort": PASSWORT } })).await;
    l.s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let a = Ausgabe::lesen(&l.s).await;
    let seite = a.muss("/ueber-mich/");
    assert!(statisch::verschluesselt(&seite));
    assert_ne!(salz(&seite), salz(&a.muss(&l.adresse())));
    assert!(a.oeffnen("/ueber-mich/", PASSWORT).is_some(), "Gegenprobe Seite");
}

#[tokio::test]
async fn ein_neues_passwort_gilt_mit_dem_naechsten_bau() {
    let mut l = lage().await;
    let vorher = Ausgabe::lesen(&l.s).await.muss(&l.adresse());
    // Ein neues Passwort gilt sofort: Der Bau läuft gleich danach, ohne neue Veröffentlichung.
    l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "passwort": "Ein-ganz-neues-Passwort" })).await;
    let lage = statik::lage(&l.s.z).await.unwrap();
    assert!(!lage.veraltet, "{lage:?}");
    let a = Ausgabe::lesen(&l.s).await;
    assert!(a.oeffnen(&l.adresse(), PASSWORT).is_none(), "das alte Passwort öffnet nichts mehr");
    assert!(a.oeffnen(&l.adresse(), "Ein-ganz-neues-Passwort").is_some());
    nirgends("nach dem neuen Passwort", &a, &l);
    // Im Dialog „Veröffentlichen“ ist das keine offene Änderung.
    let v = l.s.ok(&mut l.alex, "website_veroeffentlichung", json!({})).await;
    assert!(!v.to_string().contains("schutz_geaendert"), "{v}");
    // Dasselbe Passwort noch einmal gesetzt: ein neues Salz, ein neuer Schlüssel, ein anderer Tresor.
    let davor = a.muss(&l.adresse());
    assert_ne!(davor, vorher);
    l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "passwort": "Ein-ganz-neues-Passwort" })).await;
    let a = Ausgabe::lesen(&l.s).await;
    assert_ne!(a.muss(&l.adresse()), davor);
    assert!(a.oeffnen(&l.adresse(), "Ein-ganz-neues-Passwort").is_some());
}

// ------------------------------------------------------------ Das Formular

/// Das Passwort verlässt den Browser nie: Das Feld hat keinen Namen und das Formular weder Ziel
/// noch Methode, es gerät also in keine Adresse und zu keinem Server. Ohne Skript sagt die Seite,
/// warum sich nichts öffnet.
#[tokio::test]
async fn das_passwort_bleibt_im_browser() {
    let l = lage().await;
    let a = Ausgabe::lesen(&l.s).await;
    let h = a.muss(&l.adresse());
    let form = &h[h.find("<form").unwrap()..h.find("</form>").unwrap()];
    assert!(!form.contains("action=") && !form.contains("method=") && !form.contains("name="), "{form}");
    assert!(form.contains("<input id=\"passwort\" type=\"password\" autocomplete=\"current-password\" required>"), "{form}");
    assert!(h.contains("data-falsch=\"Das Passwort stimmt nicht.\""), "{h}");
    assert!(h.contains("<noscript><p class=\"fehler\">"), "{h}");
    assert!(h.contains("role=\"status\" aria-live=\"polite\""), "{h}");
    // Die Website nimmt nirgends ein Formular an: Keine Seite hat ein Formular mit Ziel.
    for (p, b) in &a.web {
        if p.ends_with(".html") {
            assert!(!statisch::enthaelt(b, b"method=\"post\""), "{p}");
        }
    }
}

// ------------------------------------------------------------ Gemeinsame Bilder, Entfernen

#[tokio::test]
async fn ein_gemeinsames_bild_bleibt_oeffentlich() {
    let (s, mut alex) = eingerichtet().await;
    let gemeinsam_text = bild_hochladen(&s, &alex, "Gemeinsam.png", &png(64, 64, 10)).await;
    let gemeinsam_seite = bild_hochladen(&s, &alex, "Seite.png", &png(64, 64, 90)).await;
    let nur_geschuetzt = bild_hochladen(&s, &alex, "Nur.png", &png(64, 64, 170)).await;
    let (id, slug) = text_vormerken(
        &s,
        &mut alex,
        "Geschützt",
        "",
        json!([{ "art": "abbildung", "text": "", "daten": { "medien": gemeinsam_text } }, { "art": "abbildung", "text": "", "daten": { "medien": gemeinsam_seite } }, { "art": "abbildung", "text": "", "daten": { "medien": nur_geschuetzt } }]),
        json!([]),
    )
    .await;
    s.ok(&mut alex, "text_website_schutz_setzen", json!({ "id": id, "passwort": PASSWORT })).await;
    text_vormerken(&s, &mut alex, "Offen", "", json!([{ "art": "abbildung", "text": "", "daten": { "medien": gemeinsam_text } }]), json!([])).await;
    // Dasselbe Bild auf einer ungeschützten Seite.
    let w = s.ok(&mut alex, "website_lesen", json!({})).await;
    let ueber = w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == "/ueber-mich").unwrap().clone();
    s.seite_aendern(
        &mut alex,
        json!({ "id": ueber["id"], "bloecke": [{ "art": "bild_text", "daten": { "titel": "Bild", "text": "Text", "medien": gemeinsam_seite } }] }))
    .await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let st = stand(&s).await;
    let sha = |m: &str| st["medien"][m]["sha256"].as_str().unwrap().to_string();
    let a = Ausgabe::lesen(&s).await;
    for (m, wo) in [(&gemeinsam_text, "Text"), (&gemeinsam_seite, "Seite")] {
        assert!(st["medien"][m].get("nur_geschuetzt").is_none(), "{wo}: {}", st["medien"][m]);
        assert!(a.web.keys().any(|p| p.starts_with(&format!("medien/{}", sha(m)))), "{wo}: die Kopie liegt offen da");
    }
    // Gegenprobe: das Bild nur im geschützten Beitrag gibt es nur verschlüsselt.
    assert_eq!(st["medien"][&nur_geschuetzt]["nur_geschuetzt"], json!([id]));
    assert_eq!(a.wo(sha(&nur_geschuetzt).as_bytes()), None);
    // Der geschützte Beitrag nennt auch die gemeinsamen Bilder nur im Tresor; geöffnet verweist er
    // auf ihre offenen Kopien, und nur das eine Bild kommt aus einer verschlüsselten Datei.
    let h = a.muss(&format!("/beitraege/{slug}/"));
    assert!(!h.contains(&sha(&gemeinsam_text)) && !h.contains(&sha(&nur_geschuetzt)));
    let g = a.oeffnen(&format!("/beitraege/{slug}/"), PASSWORT).unwrap();
    assert!(g.html.contains(&format!("/medien/{}", sha(&gemeinsam_text))) && g.html.contains(&format!("/medien/{}", sha(&gemeinsam_seite))), "{}", g.html);
    assert_eq!(g.bilder.keys().cloned().collect::<Vec<_>>(), vec![sha(&nur_geschuetzt)]);
}

#[tokio::test]
async fn schutz_entfernen_macht_den_beitrag_wieder_oeffentlich() {
    let mut l = lage().await;
    // Die Option allein, dann entfernen; der Dialog „Veröffentlichen“ nennt jede Änderung.
    let r = l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "kurzZeigen": true })).await;
    assert_eq!(r["websiteSchutz"], json!({ "kurzZeigen": true }));
    let v = l.s.ok(&mut l.alex, "website_veroeffentlichung", json!({})).await;
    assert!(v.to_string().contains("\"aenderung\":\"schutz_kurz\""), "{v}");
    let r = l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "entfernen": true })).await;
    assert_eq!(r["websiteSchutz"], Value::Null);
    let v = l.s.ok(&mut l.alex, "website_veroeffentlichung", json!({})).await;
    let texte = v["aenderungen"].as_array().unwrap().iter().find(|a| a["art"] == "texte").expect("texte");
    assert_eq!(texte["texte"], json!([{ "textId": l.id, "titel": "Lesesaal für Mitglieder", "aenderung": "schutz_entfernt" }]));
    // Bis zur Veröffentlichung bleibt er geschützt, und sein Schlüssel bleibt im Schlüsselbund.
    statik::bauen(&l.s.z).await.unwrap();
    let a = Ausgabe::lesen(&l.s).await;
    assert!(statisch::verschluesselt(&a.muss(&l.adresse())));
    nirgends("vor der Veröffentlichung", &a, &l);
    assert!(verschluesselung::vorhanden(&l.s.z, l.uuid()).await.unwrap());

    l.s.ok(&mut l.alex, "website_veroeffentlichen", json!({})).await;
    let a = Ausgabe::lesen(&l.s).await;
    let h = a.muss(&l.adresse());
    assert!(h.contains(GEHEIM) && h.contains("og:description") && !statisch::verschluesselt(&h), "{h}");
    assert!(a.web.keys().any(|p| p.starts_with(&format!("medien/{}", l.sha))), "das Bild liegt offen da");
    assert!(a.web.keys().all(|p| !p.ends_with(".bin")));
    assert!(a.muss("/sitemap.xml").contains(&format!("/beitraege/{}/<", l.slug)));
    assert!(a.muss("/feed.xml").contains(GEHEIM));
    assert!(!a.muss("/blog/").contains("schutz-marke"));
    assert!(a.web.keys().all(|p| !p.contains("entschluesseln")), "ohne geschützte Inhalte kein Skript zum Öffnen");
    // Mit der Veröffentlichung verlässt der Schlüssel den Schlüsselbund.
    assert!(!verschluesselung::vorhanden(&l.s.z, l.uuid()).await.unwrap());
    // Ohne Schutz gibt es die Option nicht; ein zweites Entfernen ändert nichts (kein Eintrag im
    // Verlauf des Texts).
    let a = l.s.befehl(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "kurzZeigen": true })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY);
    let verlauf = "SELECT count(*) FROM text_ereignisse WHERE art = 'website_schutz'";
    let vorher: i64 = sqlx::query_scalar(verlauf).fetch_one(&l.s.z.db).await.unwrap();
    l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "entfernen": true })).await;
    let nachher: i64 = sqlx::query_scalar(verlauf).fetch_one(&l.s.z.db).await.unwrap();
    assert_eq!(vorher, nachher);
}

#[tokio::test]
async fn kurzbeschreibung_nur_mit_option_und_nur_in_listen() {
    let mut l = lage().await;
    l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "kurzZeigen": true })).await;
    l.s.ok(&mut l.alex, "website_veroeffentlichen", json!({})).await;
    let a = Ausgabe::lesen(&l.s).await;
    assert!(a.muss("/blog/").contains(KURZ), "mit der Option in der Liste");
    let h = a.muss(&l.adresse());
    assert!(!h.contains(KURZ), "nicht am Passwortfenster und nicht im Kopf: {h}");
    assert!(!a.muss("/feed.xml").contains(KURZ), "nicht im Feed");
    // Das Bild bleibt auch mit der Option aus der Liste.
    assert!(!a.muss("/blog/").contains(&l.sha));
}

// ------------------------------------------------------------ Schutz setzen

/// Den Schutz setzen, ändern und entfernen; wer den Text liest, sieht nur, ob es ihn gibt, nie
/// Passwort oder Schlüssel. Dazu die Regeln des Passworts.
#[tokio::test]
async fn schutz_setzen_aendern_und_entfernen() {
    let (s, mut alex) = eingerichtet().await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Alex' Beitrag", "bloecke": [{ "art": "absatz", "text": "Inhalt" }] })).await;
    let id = t["id"].as_str().unwrap().to_string();
    let uid = uuid::Uuid::parse_str(&id).unwrap();
    let r = s.ok(&mut alex, "text_website_schutz_setzen", json!({ "id": id, "passwort": PASSWORT })).await;
    assert_eq!(r["websiteSchutz"], json!({ "kurzZeigen": false }), "{r}");
    let spalte = || async { sqlx::query_scalar::<_, Option<String>>("SELECT website_schutz FROM texte WHERE id = $1").bind(uid).fetch_one(&s.z.db).await.unwrap() };
    assert_eq!(spalte().await.as_deref(), Some("schluessel"), "die Datenbank sagt nur, dass es einen Schlüssel gibt");
    assert!(verschluesselung::vorhanden(&s.z, uid).await.unwrap());
    s.ok(&mut alex, "text_website_schutz_setzen", json!({ "id": id, "passwort": "Noch-ein-Passwort", "kurzZeigen": true })).await;
    let k = s.ok(&mut alex, "text_lesen", json!({ "id": id })).await;
    assert_eq!(k["websiteSchutz"], json!({ "kurzZeigen": true }));
    assert!(!k.to_string().contains("schluessel") && !k.to_string().contains("Noch-ein-Passwort"));
    s.ok(&mut alex, "text_website_schutz_setzen", json!({ "id": id, "entfernen": true })).await;
    assert_eq!(spalte().await, None);
    // Nie veröffentlicht: Der Schlüssel geht gleich mit.
    assert!(!verschluesselung::vorhanden(&s.z, uid).await.unwrap());
    // Regeln des Passworts: 12 bis 1024 Zeichen, nicht nur Leerraum, keine Steuerzeichen.
    let eigen = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Alex' Text", "bloecke": [] })).await;
    let eid = eigen["id"].as_str().unwrap().to_string();
    for args in [
        json!({ "id": eid, "passwort": "kurz" }),
        json!({ "id": eid, "passwort": "elf-Zeichen" }),
        json!({ "id": eid, "passwort": " ".repeat(12) }),
        json!({ "id": eid, "passwort": "x".repeat(1025) }),
        json!({ "id": eid, "passwort": "Bücher-12345\u{7}" }),
        json!({ "id": eid }),
    ] {
        let a = s.befehl(&mut alex, "text_website_schutz_setzen", args.clone()).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{args}: {}", a.text);
        assert_eq!(a.json["details"]["feld"], "passwort");
    }
    let a = s.befehl(&mut alex, "text_website_schutz_setzen", json!({ "id": eid, "passwort": PASSWORT, "entfernen": true })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(s.ok(&mut alex, "text_website_schutz_setzen", json!({ "id": eid, "passwort": "Bücher-12345" })).await.get("websiteSchutz").is_some(), "12 Zeichen (nicht Bytes) genügen");
    assert!(s.ok(&mut alex, "text_website_schutz_setzen", json!({ "id": eid, "passwort": "x".repeat(1024) })).await.get("websiteSchutz").is_some());
    assert_eq!(s.befehl(&mut alex, "text_website_schutz_setzen", json!({ "id": uuid::Uuid::new_v4(), "passwort": PASSWORT })).await.status, StatusCode::NOT_FOUND);
}

/// Ein geschützter Beitrag ohne Schlüssel (ein Schutz aus einer früheren Fassung, `neu_setzen`)
/// verhindert die Veröffentlichung, statt offen hinauszugehen; mit neuem Passwort geht es.
#[tokio::test]
async fn ohne_schluessel_keine_veroeffentlichung() {
    let mut l = lage().await;
    sqlx::query("UPDATE texte SET website_schutz = 'neu_setzen' WHERE id = $1").bind(l.uuid()).execute(&l.s.z.db).await.unwrap();
    let k = l.s.ok(&mut l.alex, "text_lesen", json!({ "id": l.id })).await;
    assert_eq!(k["websiteSchutz"], json!({ "kurzZeigen": false, "neuSetzen": true }), "{k}");
    // Ein neuer Beitrag wartet auf dieselbe Veröffentlichung, ein anderer soll die Website verlassen.
    let neu = l.s.ok(&mut l.alex, "text_anlegen", json!({ "titel": "Wartet noch" })).await["id"].clone();
    l.s.ok(&mut l.alex, "text_website_setzen", json!({ "id": neu, "ort": "beitrag" })).await;
    let offen: String = sqlx::query_scalar("SELECT lower(hex(id)) FROM texte WHERE slug = $1").bind(&l.offen_slug).fetch_one(&l.s.z.db).await.unwrap();
    let offen = uuid::Uuid::parse_str(&offen).unwrap().to_string();
    l.s.ok(&mut l.alex, "text_website_setzen", json!({ "id": offen, "ort": "hier" })).await;
    let a = l.s.befehl(&mut l.alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(a.status, StatusCode::CONFLICT, "{}", a.text);
    assert!(a.text.contains("„Lesesaal für Mitglieder“") && a.text.contains("passwort_neu_setzen"), "{}", a.text);
    // Die gescheiterte Veröffentlichung hat nichts übernommen: Beide warten weiter, und im Fenster
    // „Veröffentlichen“ lassen sie sich weiter zurückhalten.
    let k = l.s.ok(&mut l.alex, "text_lesen", json!({ "id": neu })).await;
    assert_eq!((&k["websiteAenderung"], &k["veroeffentlicht"], &k["veroeffentlichtAm"]), (&json!("neu"), &json!(false), &Value::Null), "{k}");
    let k = l.s.ok(&mut l.alex, "text_lesen", json!({ "id": offen })).await;
    assert_eq!((&k["websiteAenderung"], &k["veroeffentlicht"]), (&json!("entfernen"), &json!(true)), "{k}");
    // Zurück zum Stand davor, für die Proben unten.
    l.s.ok(&mut l.alex, "text_website_setzen", json!({ "id": offen, "ort": "beitrag" })).await;
    l.s.ok(&mut l.alex, "text_website_setzen", json!({ "id": neu, "ort": "hier" })).await;
    // Ein Schlüssel, der im Schlüsselbund fehlt, wirkt ebenso.
    l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "passwort": PASSWORT })).await;
    let website = publisher::werkstatt::website_id(&l.s.z.db).await.unwrap().unwrap();
    verschluesselung::entfernen(&l.s.z, website, l.uuid()).await.unwrap();
    assert_eq!(l.s.befehl(&mut l.alex, "website_veroeffentlichen", json!({})).await.status, StatusCode::CONFLICT);
    // Auch der Bau einer schon veröffentlichten Fassung bricht dann ab, statt den Inhalt offen
    // hinauszugeben.
    let f = statik::bauen(&l.s.z).await.unwrap_err();
    assert!(f.text.contains("Lesesaal für Mitglieder"), "{}", f.text);
    // Gegenprobe: mit neuem Passwort.
    l.s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "passwort": PASSWORT })).await;
    l.s.ok(&mut l.alex, "website_veroeffentlichen", json!({})).await;
    assert!(Ausgabe::lesen(&l.s).await.oeffnen(&l.adresse(), PASSWORT).is_some());
}

// ------------------------------------------------------------ Kein Passwort in Protokollen

#[tokio::test]
async fn das_passwort_steht_in_keinem_protokoll_und_keinem_verlauf() {
    protokoll_an();
    let mut l = lage().await;
    let s = &l.s;
    let geheim = "Sehr-geheimes-Beitragspasswort-9Q";
    let mut antworten = Vec::new();
    antworten.push(s.befehl(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "passwort": geheim })).await.text);
    antworten.push(s.befehl(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "passwort": geheim, "kurzZeigen": true })).await.text);
    antworten.push(s.befehl(&mut l.alex, "text_lesen", json!({ "id": l.id })).await.text);
    antworten.push(s.befehl(&mut l.alex, "texte_liste", json!({})).await.text);
    antworten.push(s.befehl(&mut l.alex, "website_veroeffentlichung", json!({})).await.text);
    antworten.push(s.befehl(&mut l.alex, "website_veroeffentlichen", json!({})).await.text);
    antworten.push(s.befehl(&mut l.alex, "texte_liste", json!({ "bereich": "website" })).await.text);
    antworten.push(s.befehl(&mut l.alex, "text_oeffentliche_fassung_lesen", json!({ "id": l.id })).await.text);
    antworten.push(s.befehl(&mut l.alex, "text_verlauf", json!({ "id": l.id })).await.text);
    antworten.push(s.befehl(&mut l.alex, "protokoll_liste", json!({})).await.text);
    // Der Schlüssel im Schlüsselbund: abgeleitet, nicht das Passwort; er steht in keiner Datei.
    let website = publisher::werkstatt::website_id(&s.z.db).await.unwrap().unwrap();
    let eintrag = s.z.konfig.schluesselbund.lesen(website, &verschluesselung::name(l.uuid())).await.unwrap().expect("Schlüssel");
    let eintrag: Value = serde_json::from_slice(&eintrag).unwrap();
    assert!(!eintrag.to_string().contains(geheim));
    let k = eintrag["k"].as_str().unwrap().to_string();
    let a = Ausgabe::lesen(s).await;
    assert!(a.oeffnen(&l.adresse(), geheim).is_some(), "Gegenprobe: die Ausgabe hat das neue Passwort");
    assert_eq!(a.wo_ueberall(geheim.as_bytes()), None);
    assert_eq!(a.wo_ueberall(k.as_bytes()), None, "der Schlüssel steht in keiner Datei");
    for x in [GEHEIM, ORT, PASSWORT] {
        assert_eq!(a.wo_ueberall(x.as_bytes()), None, "{x}");
    }
    s.ok(&mut l.alex, "text_website_schutz_setzen", json!({ "id": l.id, "entfernen": true })).await;
    for (i, t) in antworten.iter().enumerate() {
        assert!(!t.contains(geheim) && !t.contains(PASSWORT) && !t.contains(&k), "Antwort {i}: {t}");
        assert!(!t.contains("$argon2") && !t.contains("\"schluessel\""), "Antwort {i} nennt einen Hash oder die Markierung: {t}");
    }
    let kopf: Value = serde_json::from_str(&antworten[2]).unwrap();
    assert_eq!(kopf["websiteSchutz"], json!({ "kurzZeigen": true }));
    // Kette der Befehle und Verlauf des Texts: nirgends das Passwort, nirgends ein Schlüssel.
    let protokoll_zeilen = zeilen(
        s,
        "SELECT json_object('zeit', zeit, 'art', art, 'name', name, 'objekt', objekt, 'ergebnis', ergebnis, 'code', code, 'anfrage', anfrage) FROM protokoll",
    )
    .await;
    let verlauf_zeilen = zeilen(
        s,
        "SELECT json_object('text_id', hex(text_id), 'revision', revision, 'art', art, 'zeit', zeit, 'daten', json(daten), 'tag', tag) FROM text_ereignisse",
    )
    .await;
    assert!(!protokoll_zeilen.is_empty() && !verlauf_zeilen.is_empty());
    for (tabelle, alles) in [("protokoll", &protokoll_zeilen), ("text_ereignisse", &verlauf_zeilen)] {
        for zeile in alles {
            assert!(!zeile.contains(geheim) && !zeile.contains(PASSWORT) && !zeile.contains(&k), "{tabelle}: {zeile}");
            assert!(!zeile.contains("argon2"), "{tabelle} nennt einen Hash: {zeile}");
        }
    }
    let ok = (Some(l.id.clone()), "erfolgreich".to_string(), None);
    assert_eq!(gemeinsam::protokoll(s, "text_website_schutz_setzen").await, vec![ok.clone(), ok.clone(), ok.clone(), ok]);
    let verlauf: Vec<String> = sqlx::query_scalar("SELECT daten FROM text_ereignisse WHERE art = 'website_schutz' AND text_id = $1 ORDER BY id")
        .bind(l.uuid())
        .fetch_all(&s.z.db)
        .await
        .unwrap();
    let aktionen: Vec<String> = verlauf.iter().map(|d| serde_json::from_str::<Value>(d).unwrap()["aktion"].as_str().unwrap().to_string()).collect();
    assert_eq!(aktionen, ["gesetzt", "geaendert", "geaendert", "entfernt"]);
    // Die Veröffentlichung trägt nur die Markierung, nie Passwort, Hash oder Schlüssel.
    let alle = zeilen(s, "SELECT inhalt FROM veroeffentlichungen").await;
    assert!(alle.iter().any(|x| x.contains("\"hash\":\"schluessel\"")), "Gegenprobe: Markierung im Stand");
    assert!(alle.iter().all(|x| !x.contains(geheim) && !x.contains(PASSWORT) && !x.contains(&k) && !x.contains("argon2")));
    let gespeichert = zeilen(s, "SELECT coalesce(website_schutz, '') FROM texte").await;
    assert!(gespeichert.iter().all(|x| x.is_empty() || x == "schluessel"), "{gespeichert:?}");
    // Das Protokoll des Servers (alle Stufen); dass es mitschreibt, zeigt die Gegenprobe.
    tracing::info!("Gegenprobe des Protokolls");
    let p = protokoll();
    assert!(p.contains("Gegenprobe des Protokolls"), "das Protokoll schreibt mit");
    assert!(!p.contains(geheim) && !p.contains(PASSWORT) && !p.contains(&k), "Protokoll: {p}");
}

// ------------------------------------------------------------ Vorschau und Werkstatt

/// Die Vorschau des Entwurfs zeigt einen geschützten Beitrag wie der Bau: mit Passwortfenster,
/// aber leerem Tresor, dazu die Leiste „Inhalt ansehen“; mit `?inhalt=1` den Inhalt an der Stelle
/// des Fensters samt den Bildern, die nur geschützte Beiträge verwenden. Eine Sprache wie im
/// Web-Ordner (E3). Die Vorschau hat ihre eigene Herkunft (lesend, ohne `/api`) und nimmt kein
/// Passwort an.
#[tokio::test]
async fn vorschau_und_werkstatt_sehen_den_inhalt_mit_hinweis() {
    let l = lage().await;
    let s = &l.s;
    let mut alex = l.alex.clone();
    // Ohne `/` am Ende weiter zur Adresse mit, wie im Web-Ordner.
    let v = s.vorschau_get(&format!("/_entwurf/beitraege/{}", l.slug)).await;
    assert_eq!(v.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(v.koepfe[header::LOCATION], format!("/_entwurf/beitraege/{}/", l.slug).as_str());
    // Vorschau des Entwurfs: Passwortfenster wie für Besucher, dazu der Hinweis mit Link.
    let v = s.vorschau_get(&format!("/_entwurf/beitraege/{}/", l.slug)).await;
    assert_eq!(v.status, StatusCode::OK);
    ohne_inhalt("Vorschau", &v.text, &l);
    assert!(v.text.contains("<section class=\"block verschluesselt\" data-salz=\"\" data-runden=\"0\"") && v.text.contains("class=\"schutz-form entschluesseln\""), "{}", v.text);
    assert!(v.text.contains("wartung-leiste hinweis-leiste"), "{}", v.text);
    assert!(v.text.contains(&format!("href=\"/_entwurf/beitraege/{}/?inhalt=1\">Inhalt ansehen</a>", l.slug)), "{}", v.text);
    let v = s.vorschau_get(&format!("/_entwurf/beitraege/{}/?inhalt=1", l.slug)).await;
    assert!(v.text.contains(GEHEIM) && v.text.contains("Passwortfenster ansehen") && !v.text.contains("class=\"block verschluesselt\""), "{}", v.text);
    let bild = format!("/_entwurf/medien/{}-", l.original);
    assert!(v.text.contains("hinweis-leiste") && v.text.contains(&bild), "{}", v.text);
    assert_eq!(v.koepfe[header::CACHE_CONTROL], "private, no-store");
    assert_eq!(v.koepfe["x-robots-tag"], "noindex");
    let bild = &v.text[v.text.find(&bild).unwrap()..];
    let bild = &bild[..bild.find(['"', ' ']).unwrap()];
    assert_eq!(s.vorschau_get(bild).await.status, StatusCode::OK, "{bild}");
    let liste = s.vorschau_get("/_entwurf/blog/").await;
    ohne_inhalt("Vorschau Blog", &liste.text, &l);
    assert!(liste.text.contains("schutz-marke") && liste.text.contains(&format!("/_entwurf/medien/{}-", l.offen_original)), "{}", liste.text);
    let offen = &liste.text[liste.text.find(&format!("/_entwurf/medien/{}-", l.offen_original)).unwrap()..];
    let offen = &offen[..offen.find(['"', ' ']).unwrap()];
    assert_eq!(s.vorschau_get(offen).await.status, StatusCode::OK, "{offen}");
    // Die Vorschau nimmt nichts an: kein POST, auch nicht mit dem Kopf der Oberfläche.
    let pfad = format!("/_entwurf/beitraege/{}/", l.slug);
    for kopf in [false, true] {
        let mut r = Request::post(&pfad).header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        if kopf { r = r.header("x-publisher-api", "1"); }
        let a = s.vorschau_anfrage(r.body(Body::from(format!("passwort={PASSWORT}"))).unwrap()).await;
        assert_eq!(a.status, StatusCode::METHOD_NOT_ALLOWED, "{}", a.text);
        assert!(a.set_cookie.is_empty() && !a.text.contains(GEHEIM));
    }

    // Register „Website-Beiträge“: Inhalt und Bild als Adresse, `websiteSchutz` ohne Schlüssel.
    let f = s.ok(&mut alex, "text_oeffentliche_fassung_lesen", json!({ "id": l.id })).await;
    assert!(f.to_string().contains(GEHEIM) && f.to_string().contains(&format!("/api/website/kopie/{}", l.sha)), "{f}");
    assert_eq!(f["websiteSchutz"], json!({ "kurzZeigen": false }));
    let liste = s.ok(&mut alex, "texte_liste", json!({ "bereich": "website" })).await;
    let e = liste.as_array().unwrap().iter().find(|x| x["id"] == l.id.as_str()).unwrap();
    assert_eq!(e["websiteSchutz"], json!({ "kurzZeigen": false }));
    // Die Texte-Liste trägt den Schutz für den Chip.
    let texte = s.ok(&mut alex, "texte_liste", json!({})).await;
    let e = texte.as_array().unwrap().iter().find(|x| x["id"] == l.id.as_str()).unwrap();
    assert_eq!(e["websiteSchutz"], json!({ "kurzZeigen": false }));
    let offen = texte.as_array().unwrap().iter().find(|x| x["slug"] == l.offen_slug.as_str()).unwrap();
    assert_eq!(offen["websiteSchutz"], Value::Null, "Gegenprobe");
}

// ------------------------------------------------------------ Alle Themes

#[tokio::test]
async fn alle_themes_zeigen_liste_und_passwortfenster() {
    let mut l = lage().await;
    for theme in publisher::website::themes::DEFINITIONEN.iter().map(|d| d.kennung) {
        l.s.ok(&mut l.alex, "website_theme_setzen", json!({ "theme": theme })).await;
        l.s.ok(&mut l.alex, "website_veroeffentlichen", json!({})).await;
        let was = theme.to_string();
        let a = Ausgabe::lesen(&l.s).await;
        nirgends(&was, &a, &l);
        for p in ["/", "/blog/", &format!("/kategorie/{}/", l.kategorie)] {
            let t = a.muss(p);
            assert!(t.contains("schutz-marke") && t.contains("Passwortgeschützt"), "{was} {p}: {t}");
        }
        let h = a.muss(&l.adresse());
        assert!(h.contains("class=\"schutz-form entschluesseln\"") && h.contains("Lesesaal für Mitglieder"), "{was}: {h}");
        let g = a.oeffnen(&l.adresse(), PASSWORT).unwrap_or_else(|| panic!("{was}: öffnet nicht"));
        assert!(g.html.contains(GEHEIM) && g.bilder.contains_key(&l.sha), "{was}: {}", g.html);
    }
}

// ------------------------------------------------------------ Im Browser

const PASSWORT_SEITE: &str = "Seiten-Passwort-2026";
const SEITEN_GEHEIMNIS: &str = "SEITEN-GEHEIMNIS-4D2";

/// Die Tresore, die `tests/oberflaeche/statik_tresor.py` in Chromium öffnet: der geschützte
/// Beitrag aus [`lage`] mit Bild und Galerie, eine geschützte Seite mit Bild, Galerie und
/// Einbettung. Der Test prüft, dass sich beide hier öffnen und die Einbettung als Vorlage
/// mitkommt. Mit `STATIK_TRESOR_AUSGABE=<ordner>` legt er die Web-Ordner aller Themes als
/// `<theme>/` dort ab, dazu `tresore.json` mit Adressen, Testpasswörtern und dem, was nach
/// dem Öffnen dastehen muss (nur Testdaten).
#[tokio::test]
async fn tresore_fuer_den_browser() {
    let ziel = std::env::var_os("STATIK_TRESOR_AUSGABE").map(std::path::PathBuf::from);
    let mut l = lage().await;
    let (s, alex) = (&l.s, &mut l.alex);
    let g1 = bild_hochladen(s, alex, "Regal.png", &png(900, 600, 90)).await;
    let g2 = bild_hochladen(s, alex, "Leiter.png", &png(600, 900, 150)).await;
    let s_bild = bild_hochladen(s, alex, "Hof.png", &png(800, 500, 10)).await;
    // Der geschützte Beitrag bekommt eine Galerie (zwei Bilder nur hier).
    let t = s.ok(alex, "text_lesen", json!({ "id": l.id })).await;
    let mut bloecke = t["bloecke"].as_array().unwrap().clone();
    bloecke.push(json!({ "art": "galerie", "text": "", "daten": { "spalten": 2, "bilder": [{ "medien": g1, "alt": "Regal", "unterschrift": "Das Regal" }, { "medien": g2, "alt": "Leiter" }] } }));
    s.ok(alex, "text_speichern", json!({ "id": l.id, "revision": t["revision"], "bloecke": bloecke })).await;
    s.ok(alex, "text_veroeffentlichung_setzen", json!({ "id": l.id, "veroeffentlicht": true })).await;
    // Eine geschützte Seite mit Bild, Galerie und Einbettung.
    let seite = s
        .seite_anlegen(alex, json!({ "titel": "Mitglieder", "slug": "mitglieder", "navigation": "keine", "bloecke": [
            { "id": "m-text", "art": "text", "daten": { "titel": "Für Mitglieder", "text": SEITEN_GEHEIMNIS } },
            { "id": "m-bild", "art": "abbildung", "daten": { "medien": s_bild, "text": "Der Hof.", "alt": "Ein Hof mit Bänken" } },
            { "id": "m-galerie", "art": "galerie", "daten": { "titel": "Regale", "spalten": 2, "bilder": [{ "medien": g1, "alt": "Regal" }, { "medien": g2, "alt": "Leiter", "unterschrift": "Die Leiter" }] } },
            { "id": "m-video", "art": "einbettung", "daten": { "adresse": "https://vimeo.com/76979871", "titel": "Ein Film für Mitglieder" } }
        ] }))
        .await;
    s.seite_aendern(alex, json!({ "id": seite["id"], "schutz": { "aktiv": true, "passwort": PASSWORT_SEITE } })).await;
    let v = s.ok(alex, "website_veroeffentlichen", json!({})).await;
    // Nur der Hinweis, dass eine Datenschutzerklärung fehlt (die Einbettung liegt im Tresor).
    let warnungen = v["bericht"]["warnungen"].as_array().unwrap();
    assert!(warnungen.len() == 1 && warnungen[0].as_str().unwrap().starts_with("Die Website bettet Inhalte anderer Anbieter ein"), "{v}");

    let a = Ausgabe::lesen(s).await;
    let beitrag = a.oeffnen(&l.adresse(), PASSWORT).expect("Beitrag");
    assert!(beitrag.html.contains(GEHEIM) && beitrag.html.contains("class=\"galerie-link\"") && beitrag.bilder.len() >= 3, "{}", beitrag.html);
    let m = a.oeffnen("/mitglieder/", PASSWORT_SEITE).expect("Seite");
    assert!(m.html.contains(SEITEN_GEHEIMNIS) && m.html.contains("<template class=\"einbettung-vorlage\"><div class=\"einbettung-rahmen"), "{}", m.html);
    assert!(m.bilder.len() >= 3, "{:?}", m.bilder.keys());
    assert!(a.wo(SEITEN_GEHEIMNIS.as_bytes()).is_none() && a.wo(b"vimeo.com/76979871").is_none(), "nichts davon im Klartext");
    assert!(!a.web.keys().any(|p| p.starts_with("mitglieder/einbettung/")), "keine Seite mit geladenem Rahmen");

    let Some(ziel) = ziel else { return };
    std::fs::create_dir_all(&ziel).unwrap();
    let beschreibung = json!({
        "tresore": [
            { "adresse": l.adresse(), "passwort": PASSWORT, "geheim": [GEHEIM, "Bildunterschrift GEHEIM", "Das Regal"], "bilder": 3, "einbettung": false },
            { "adresse": "/mitglieder/", "passwort": PASSWORT_SEITE, "geheim": [SEITEN_GEHEIMNIS, "Die Leiter"], "bilder": 3, "einbettung": true }
        ],
        "offen": [format!("/beitraege/{}/", l.offen_slug)],
    });
    std::fs::write(ziel.join("tresore.json"), serde_json::to_string_pretty(&beschreibung).unwrap()).unwrap();
    for theme in publisher::website::themes::DEFINITIONEN.iter().map(|d| d.kennung) {
        l.s.ok(&mut l.alex, "website_theme_setzen", json!({ "theme": theme })).await;
        l.s.ok(&mut l.alex, "website_veroeffentlichen", json!({})).await;
        let a = Ausgabe::lesen(&l.s).await;
        let aus = ziel.join(theme);
        for (p, inhalt) in &a.web {
            let datei = aus.join(p);
            std::fs::create_dir_all(datei.parent().unwrap()).unwrap();
            std::fs::write(datei, inhalt).unwrap();
        }
    }
}
