//! Abnahme der statischen Website (docs/UMBAU.md 12.2, docs/SICHERHEIT.md 14): der
//! Kanarienvogel. Ein Merkwort steht überall, wo etwas nicht hinausgehen darf: in einem Entwurf,
//! in einer älteren und einer späteren Revision veröffentlichter Texte, im Entwurf einer Seite, in
//! geschützten Beiträgen und Seiten (Inhalt, verborgene Kurzbeschreibung), in den Metadaten und
//! Dateinamen von Bildern und in jedem Passwort. Nach dem Bau enthält keine Datei der Ausgabe es,
//! weder im Web-Ordner noch in `publisher/`, in keiner gängigen Schreibweise. Dazu: nur erlaubte
//! Endungen, kein `.php`, kein Schlüsselmaterial, `.htpasswd` nur außerhalb des Web-Ordners; und
//! was geschützt ist, öffnet sich mit seinem Passwort und zeigt dann das Merkwort.

use crate::gemeinsam::{self, beispiel, statisch, Browser, Testserver};
use base64::Engine;
use publisher::statik::{self, pruefung, verschluesselung};
use serde_json::{json, Value};

/// Das Merkwort. Passwörter tragen es auch (mindestens zwölf Zeichen).
const KANARIE: &str = "Kanarie7QX4Merkwort";

fn kanarie_passwort(wofuer: &str) -> String { format!("{KANARIE}-{wofuer}") }

/// Schreibweisen, in denen das Merkwort durchsickern könnte: wie es ist, klein, groß, in Base64,
/// als Hex, als Prozent- und HTML-Kodierung kommt es ohne Sonderzeichen nicht vor.
fn schreibweisen(wort: &str) -> Vec<Vec<u8>> {
    let b64 = base64::engine::general_purpose::STANDARD;
    vec![
        wort.as_bytes().to_vec(),
        wort.to_lowercase().into_bytes(),
        wort.to_uppercase().into_bytes(),
        b64.encode(wort).trim_end_matches('=').as_bytes().to_vec(),
        hex::encode(wort).into_bytes(),
        wort.encode_utf16().flat_map(u16::to_le_bytes).collect(),
    ]
}

fn crc32(daten: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in daten {
        c ^= u32::from(b);
        for _ in 0..8 { c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }; }
    }
    !c
}

/// Ein JPEG mit dem Merkwort in einem Kommentar (COM) und in XMP (APP1).
fn jpeg_mit_metadaten() -> Vec<u8> {
    let roh = beispiel::jpeg(800, 500, [120, 90, 60], [240, 230, 210], 31);
    assert_eq!(&roh[..2], b"\xff\xd8");
    let segment = |marke: u8, inhalt: &[u8]| -> Vec<u8> {
        let mut s = vec![0xff, marke];
        s.extend_from_slice(&u16::try_from(inhalt.len() + 2).unwrap().to_be_bytes());
        s.extend_from_slice(inhalt);
        s
    };
    let xmp = format!("http://ns.adobe.com/xap/1.0/\0<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"><rdf:Description xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:creator>{KANARIE}</dc:creator></rdf:Description></rdf:RDF></x:xmpmeta>");
    let mut aus = roh[..2].to_vec();
    aus.extend(segment(0xfe, format!("Kommentar {KANARIE}").as_bytes()));
    aus.extend(segment(0xe1, xmp.as_bytes()));
    aus.extend_from_slice(&roh[2..]);
    aus
}

/// Ein PNG mit dem Merkwort in einem Text-Chunk (tEXt) gleich nach IHDR; `n` macht die Bytes
/// verschieden.
fn png_mit_metadaten(n: u8) -> Vec<u8> {
    let roh = beispiel::png(640, 480, [60, 90, 120], [230, 235, 240], n);
    let ende_ihdr = 8 + 4 + 4 + 13 + 4;
    let mut chunk_daten = b"tEXt".to_vec();
    chunk_daten.extend_from_slice(format!("Author\0{KANARIE}").as_bytes());
    let mut aus = roh[..ende_ihdr].to_vec();
    aus.extend_from_slice(&u32::try_from(chunk_daten.len() - 4).unwrap().to_be_bytes());
    aus.extend_from_slice(&chunk_daten);
    aus.extend_from_slice(&crc32(&chunk_daten).to_be_bytes());
    aus.extend_from_slice(&roh[ende_ihdr..]);
    aus
}

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: &[u8]) -> String {
    let a = beispiel::mehrteilig(s, b, "/api/medien", &[("datei", name, inhalt)]).await;
    assert_eq!(a.status, axum::http::StatusCode::OK, "{name}: {}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

async fn seite_speichern(s: &Testserver, b: &mut Browser, slug: &str, felder: Value) {
    let w = s.ok(b, "website_lesen", json!({})).await;
    let x = beispiel::seite(&w, slug);
    let mut felder = felder;
    felder["id"] = x["id"].clone();
    s.seite_aendern(b, json!(felder)).await;
}

/// Prüft eine gebaute Ausgabe: kein Merkwort in irgendeiner Schreibweise, nur erlaubte Endungen,
/// kein Schlüsselmaterial aus dem Schlüsselbund.
async fn sauber(s: &Testserver, aus: &statisch::Ausgabe, wann: &str) {
    for nadel in schreibweisen(KANARIE) {
        assert_eq!(aus.wo_ueberall(&nadel), None, "{wann}: Merkwort ({})", String::from_utf8_lossy(&nadel));
    }
    for p in aus.web.keys() {
        assert!(pruefung::endung_erlaubt(p), "{wann}: {p} gehört nicht in den Web-Ordner");
        assert!(!p.to_ascii_lowercase().contains(".php") && !p.contains(".htpasswd"), "{wann}: {p}");
    }
    assert!(aus.publisher.keys().all(|p| p == "stand.json" || p == ".htpasswd"), "{wann}: {:?}", aus.publisher.keys().collect::<Vec<_>>());
    for (p, inhalt) in aus.web.iter().chain(aus.publisher.iter()) {
        for nadel in [&b"PRIVATE KEY"[..], b"BEGIN ", b"AGE-SECRET-KEY"] {
            assert!(!statisch::enthaelt(inhalt, nadel), "{wann}: {p} enthält {}", String::from_utf8_lossy(nadel));
        }
    }
    // Jeder Schlüssel im Schlüsselbund dieser Website: weder roh noch in Base64 oder Hex.
    let website = publisher::werkstatt::website_id(&s.z.db).await.unwrap().unwrap();
    let mut namen: Vec<String> = verschluesselung::vermerkte(&s.z).await.unwrap().into_iter().map(verschluesselung::name).collect();
    namen.push(statik::STANDSCHLUESSEL.to_string());
    let b64 = base64::engine::general_purpose::STANDARD;
    let mut geprueft = 0;
    for n in namen {
        let Some(roh) = s.z.konfig.schluesselbund.lesen(website, &n).await.unwrap() else { continue };
        let mut geheim: Vec<Vec<u8>> = Vec::new();
        if let Ok(v) = serde_json::from_slice::<Value>(&roh) {
            // Inhaltsschlüssel: `k` ist geheim, Salz und Runden stehen absichtlich auf der Seite.
            let k = b64.decode(v["k"].as_str().unwrap()).unwrap();
            geheim.extend([b64.encode(&k).into_bytes(), hex::encode(&k).into_bytes(), k]);
        } else {
            geheim.extend([b64.encode(&*roh).into_bytes(), hex::encode(&*roh).into_bytes(), roh.to_vec()]);
        }
        for g in geheim {
            assert_eq!(aus.wo_ueberall(&g), None, "{wann}: Schlüsselmaterial aus {n}");
        }
        geprueft += 1;
    }
    assert!(geprueft >= 3, "{wann}: Standschlüssel und mindestens zwei Inhaltsschlüssel geprüft ({geprueft})");
}

#[tokio::test]
async fn kanarienvogel() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen aus einer kleinen Werkstatt.").await;
    beispiel::bauen(&s, &mut b).await;
    // Die Suche gehört dazu (ab Etappe 4b von selbst im Kopfmenü): ihr Index ist eine weitere
    // Datei mit Texten.

    // Bilder mit dem Merkwort in Metadaten und Dateinamen, gezeigt auf einer öffentlichen Seite;
    // ein weiteres nur in einem geschützten Beitrag (geht verschlüsselt hinaus).
    let jpeg = hochladen(&s, &b, &format!("Werkstatt-{KANARIE}.jpg"), &jpeg_mit_metadaten()).await;
    let png = hochladen(&s, &b, &format!("{KANARIE}.png"), &png_mit_metadaten(32)).await;
    let png_geheim = hochladen(&s, &b, &format!("Geheim-{KANARIE}.png"), &png_mit_metadaten(33)).await;
    s.ok(&mut b, "bibliothek_angaben_setzen", json!({ "id": jpeg, "beschreibung": "Ein Brett im Licht" })).await;
    let galerie = s.seite_anlegen(&mut b, json!({ "titel": "Galerie", "slug": "galerie", "navigation": "keine", "bloecke": [
        { "id": "g-text", "art": "text", "daten": { "titel": "Galerie", "text": "Bilder aus der Werkstatt." } },
        { "id": "g-bild", "art": "abbildung", "daten": { "medien": jpeg, "text": "Ein Brett.", "alt": "Brett" } },
        { "id": "g-galerie", "art": "galerie", "daten": { "spalten": 2, "bilder": [{ "medien": png, "alt": "Fenster" }, { "medien": jpeg, "alt": "Brett" }] } }
    ] })).await;
    let galerie_id = beispiel::id(&galerie);

    // Ein Entwurf, nie vorgemerkt.
    s.ok(&mut b, "text_anlegen", json!({ "titel": format!("Entwurf {KANARIE}"), "beschreibung": KANARIE, "bloecke": [{ "art": "absatz", "text": format!("Noch geheim: {KANARIE}") }] })).await;

    // Ältere Revision: Revision 1 mit Merkwort, veröffentlicht wird Revision 2 ohne.
    let alt = s.ok(&mut b, "text_anlegen", json!({ "titel": "Zweiter Anlauf", "bloecke": [{ "id": "a1", "art": "absatz", "text": format!("Erster Versuch mit {KANARIE}.") }] })).await;
    let alt_id = beispiel::id(&alt);
    let t = s.ok(&mut b, "text_lesen", json!({ "id": alt_id })).await;
    s.ok(&mut b, "text_speichern", json!({ "id": alt_id, "revision": t["revision"], "bloecke": [{ "id": "a1", "art": "absatz", "text": "Der zweite Versuch ist sauber." }] })).await;
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": alt_id, "veroeffentlicht": true })).await;

    // Spätere Revision: veröffentlicht wird Revision 1, Revision 2 mit Merkwort bleibt Arbeitsstand
    // (ab Etappe 1 von docs/VEREINFACHUNG.md: Der Text ist beim Veröffentlichen zurückgehalten).
    let neu = s.ok(&mut b, "text_anlegen", json!({ "titel": "Arbeitsstand", "bloecke": [{ "id": "n1", "art": "absatz", "text": "Das ist veröffentlicht." }] })).await;
    let neu_id = beispiel::id(&neu);
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": neu_id, "veroeffentlicht": true })).await;
    let t = s.ok(&mut b, "text_lesen", json!({ "id": neu_id })).await;
    s.ok(&mut b, "text_speichern", json!({ "id": neu_id, "revision": t["revision"], "beschreibung": KANARIE, "bloecke": [{ "id": "n1", "art": "absatz", "text": format!("Noch nicht freigegeben: {KANARIE}") }] })).await;

    // Geschützter Beitrag: Merkwort im Inhalt, in der verborgenen Kurzbeschreibung, im Bild und im
    // Passwort.
    let geheim = s.ok(&mut b, "text_anlegen", json!({ "titel": "Nur für Mitglieder", "beschreibung": format!("Kurz: {KANARIE}"), "bloecke": [
        { "id": "s1", "art": "absatz", "text": format!("Vertraulich: {KANARIE}") },
        { "id": "s2", "art": "abbildung", "text": "Nur hier.", "daten": { "medien": png_geheim, "alt": "Fenster" } }
    ] })).await;
    let geheim_id = beispiel::id(&geheim);
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": geheim_id, "veroeffentlicht": true })).await;
    s.ok(&mut b, "text_website_schutz_setzen", json!({ "id": geheim_id, "passwort": kanarie_passwort("Beitrag") })).await;

    // Geschützte Seite mit Merkwort im Inhalt und im Passwort.
    let tresor = s.seite_anlegen(&mut b, json!({ "titel": "Tresor", "slug": "tresor", "navigation": "keine", "bloecke": [
        { "id": "t1", "art": "text", "daten": { "titel": "Tresor", "text": format!("Hinter der Tür: {KANARIE}") } }
    ] })).await;
    let _ = beispiel::id(&tresor);
    seite_speichern(&s, &mut b, "/tresor", json!({ "schutz": { "aktiv": true, "passwort": kanarie_passwort("Seite") } })).await;

    let v = s.ok(&mut b, "website_veroeffentlichen", json!({ "zurueckhalten": [neu_id] })).await;
    assert_eq!(v["bericht"]["warnungen"], json!([]), "{v}");
    let aus = statisch::Ausgabe::lesen(&s).await;
    sauber(&s, &aus, "nach dem Veröffentlichen").await;

    // Was hinausgehen soll, ist da: die sauberen Revisionen, die Bilder (ohne Metadaten), die
    // Galerie; die geschützten Inhalte öffnen sich mit ihrem Passwort und zeigen das Merkwort.
    let blog = aus.seite("/beitraege/zweiter-anlauf/").expect("Zweiter Anlauf");
    assert!(blog.contains("Der zweite Versuch ist sauber."), "{blog}");
    assert!(aus.muss("/beitraege/arbeitsstand/").contains("Das ist veröffentlicht."));
    let g = aus.muss("/galerie/");
    assert!(g.contains("alt=\"Brett\"") && g.contains("alt=\"Fenster\""), "{g}");
    let offen = aus.oeffnen("/beitraege/nur-fuer-mitglieder/", &kanarie_passwort("Beitrag")).expect("Beitrag öffnet");
    assert!(offen.html.contains(KANARIE) && offen.bilder.len() == 1, "{offen:?}");
    let bild = aus.bild(offen.bilder.values().next().unwrap()).expect("Bild öffnet");
    assert!(bild.starts_with(b"\x89PNG") && !statisch::enthaelt(&bild, KANARIE.as_bytes()), "das verschlüsselte Bild ist die Kopie ohne Metadaten");
    assert!(aus.oeffnen("/tresor/", &kanarie_passwort("Seite")).expect("Seite öffnet").html.contains(KANARIE));
    assert!(aus.oeffnen("/tresor/", &kanarie_passwort("Beitrag")).is_none(), "jeder Inhalt hat sein Passwort");

    // Entwurf einer Seite mit Merkwort, danach neu gebaut, aber nicht veröffentlicht.
    s.seite_aendern(&mut b, json!({ "id": galerie_id, "bloecke": [{ "id": "g-text", "art": "text", "daten": { "titel": "Galerie", "text": format!("Entwurf: {KANARIE}") } }] })).await;
    s.neu_bauen().await;
    sauber(&s, &statisch::Ausgabe::lesen(&s).await, "Seitenentwurf").await;

    // Passwort für die ganze Website: nur als bcrypt-Hash in `publisher/.htpasswd`.
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": kanarie_passwort("Website") })).await;
    let aus = statisch::Ausgabe::lesen(&s).await;
    assert!(aus.publisher.contains_key(".htpasswd"));
    sauber(&s, &aus, "mit Passwort für die ganze Website").await;
}

/// Die Verweisprüfung (`statisch::verweise_pruefen`) findet, was sie finden soll: an einem kleinen
/// Web-Ordner ohne Fehler nichts, mit je einem Fehler jeder Art genau diesen.
#[test]
fn verweispruefung_findet_fehler() {
    use std::collections::BTreeMap;
    let basis = "https://beispiel.example.org";
    let sha = "a".repeat(64);
    let (css, js, bild) = (format!("theme/basis-{sha}.css"), format!("theme/basis-{sha}.js"), format!("medien/{sha}-480.jpg"));
    let kopf = format!("<!doctype html><html><head><link rel=\"stylesheet\" href=\"/{css}\"><script src=\"/{js}\" defer></script></head><body><main id=\"inhalt\">");
    let seite = |rumpf: &str| format!("{kopf}{rumpf}</main></body></html>").into_bytes();
    let start = format!("<a href=\"#inhalt\">Zum Inhalt</a><a href=\"/blog/\">Blog</a><img src=\"/{bild}\" alt=\"\"><a href=\"https://example.org/x?y=1&amp;z=2\">fremd</a><a href=\"mailto:post@example.org\">Post</a>");
    let gut = || -> BTreeMap<String, Vec<u8>> {
        BTreeMap::from([
            ("index.html".to_string(), seite(&start)),
            ("blog/index.html".to_string(), seite("<h2 id=\"neu\">Neu</h2><a href=\"/#inhalt\">Start</a><a href=\"https://beispiel.example.org/blog/#neu\">hier</a>")),
            (css.clone(), b"@font-face{src:url(\"schriften/x.woff2\")}body{background:url(data:image/png;base64,AA==)}".to_vec()),
            ("theme/schriften/x.woff2".to_string(), vec![0]),
            (js.clone(), Vec::new()),
            (bild.clone(), vec![0]),
            ("sitemap.xml".to_string(), format!("<urlset><url><loc>{basis}/blog/</loc></url></urlset>").into_bytes()),
        ])
    };
    let leer = BTreeMap::new();
    let fehler = |w: &BTreeMap<String, Vec<u8>>, offen: &BTreeMap<String, statisch::Geoeffnet>| statisch::verweise_pruefen(w, basis, offen).join("\n");
    assert_eq!(fehler(&gut(), &leer), "", "ein Web-Ordner ohne Fehler");

    let erwarte = |w: BTreeMap<String, Vec<u8>>, meldungen: &[&str]| {
        let f = fehler(&w, &leer);
        for m in meldungen { assert!(f.contains(m), "erwartet „{m}“ in:\n{f}"); }
    };
    let mut w = gut();
    w.remove(&bild);
    erwarte(w, &[&format!("index.html: /{bild} gibt es nicht")]);
    let mut w = gut();
    w.insert("blog/index.html".into(), seite("<a href=\"/#fehlt\">x</a><a href=\"/blog/#neu\">weg</a>"));
    erwarte(w, &["Anker /#fehlt fehlt in index.html", "Anker /blog/#neu fehlt in blog/index.html"]);
    let mut w = gut();
    w.insert("index.html".into(), seite("<a href=\"/blog\">a</a><a href=\"/blog/?seite=2\">b</a><a href=\"blog/\">c</a><a href=\"javascript:alert(1)\">d</a><a href=\"/#\">e</a>"));
    erwarte(w, &["/blog ohne / am Ende", "Parameter in /blog/?seite=2", "relative Adresse blog/", "index.html: javascript:alert(1)", "leerer Anker in /#", &format!("{bild}: von keiner Seite verwiesen")]);
    let mut w = gut();
    w.insert("theme/alt.js".into(), Vec::new());
    w.insert(css.clone(), b"body{background:url(fehlt.png)}".to_vec());
    erwarte(w, &["theme/alt.js: von keiner Seite verwiesen", "url(fehlt.png) gibt es nicht", "theme/schriften/x.woff2: von keiner Seite verwiesen"]);
    let mut w = gut();
    w.insert("index.html".into(), format!("<html><head><script src=\"/theme/basis.js\"></script><link rel=\"stylesheet\" href=\"/theme/x.css\"></head><body>{start}</body></html>").into_bytes());
    erwarte(w, &["Skript \"/theme/basis.js\" nicht aus theme/", "Stil \"/theme/x.css\" nicht aus theme/"]);
    // Kleinere Größen gibt es ab 1.0.0 nicht: `srcset` ist ein Fehler, auch mit Dateien, die es gibt.
    let mut w = gut();
    w.insert("blog/index.html".into(), seite(&format!("<h2 id=\"neu\">Neu</h2><img src=\"/{bild}\" srcset=\"/{bild} 480w\" alt=\"\">")));
    erwarte(w, &["blog/index.html: <img> mit srcset"]);
    let mut w = gut();
    w.insert("sitemap.xml".into(), format!("<urlset><url><loc>{basis}/weg/</loc></url></urlset>").into_bytes());
    erwarte(w, &[&format!("sitemap.xml: {basis}/weg/ gibt es nicht")]);

    // Ein geöffneter Tresor: Seine Bilder sind die verschlüsselten Dateien, seine Anker zählen mit.
    let geheim = "b".repeat(64);
    let tresor = |datei: &str| BTreeMap::from([("blog/index.html".to_string(), statisch::Geoeffnet {
        html: format!("<h2 id=\"drinnen\">Drinnen</h2><img src=\"/medien/{geheim}-960.png\" alt=\"\">"),
        bilder: serde_json::from_value(json!({ geheim.clone(): { "datei": datei, "schluessel": "", "iv": "", "typ": "image/png" } })).unwrap(),
    })]);
    let mut w = gut();
    w.insert("blog/index.html".into(), seite("<h2 id=\"neu\">Neu</h2><a href=\"#drinnen\">Drinnen</a>"));
    w.insert("medien/cc.bin".into(), vec![1]);
    assert_eq!(fehler(&w, &tresor("/medien/cc.bin")), "", "Tresor mit seiner Datei");
    let f = fehler(&w, &tresor("/medien/dd.bin"));
    assert!(f.contains(&format!("verschlüsseltes Bild {geheim} fehlt (medien/dd.bin)")) && f.contains("medien/cc.bin: von keiner Seite verwiesen"), "{f}");
    assert!(fehler(&w, &leer).contains("Anker #drinnen fehlt in blog/index.html"), "ohne Tresor fehlt der Anker");
}
