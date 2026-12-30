//! Website-Baukasten: das eigene Design der ganzen Website (`website_design_setzen`, Klassen
//! `d-…` am `<body>`), die Gestaltung einzelner Abschnitte (`daten.gestaltung`, Klassen `g-…` am
//! `<section>`) und die Bausteine Stimmen, Personen und Angebote. Geprüft werden das Speichern
//! (geschlossene Werte, Grenzen), die Darstellung in allen sechs Themes, die Maskierung jedes
//! Feldes und die strenge CSP der erzeugten Website (der Bau scheitert sonst an
//! `statik::pruefung`).
use crate::gemeinsam::{self, beispiel, statisch::{self, Ausgabe}, Browser, Testserver};
use axum::http::StatusCode;
use publisher::inhalte::{bloecke_pruefen, woerter_zaehlen, Block};
use publisher::website::design::{DESIGN, GESTALTBAR};
use serde_json::{json, Value};

const THEMES: [&str; 6] = ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"];
/// Je Theme ein anderes Farbschema, hell und dunkel.
const SCHEMATA: [&str; 4] = ["papier", "nacht", "sand", "fjord"];

/// Nutzlasten für Text und Attribute: Sie dürfen nirgends unmaskiert stehen.
const P_TEXT: &str = "<script>alert(1)</script>";
const P_ATTR: &str = "\" onmouseover=\"alert(2)";
const ROH: [&str; 2] = ["<script>alert(1)", "\" onmouseover=\"alert(2)"];

fn vorgaben() -> Value { json!({ "kopfschrift": "theme", "textschrift": "theme", "ecken": "theme", "knoepfe": "theme", "abstand": "normal", "breite": "normal", "kopf": "standard" }) }

fn block(art: &str, daten: Value) -> Block { Block { id: "b1".into(), art: art.into(), text: String::new(), daten: Some(daten) } }

fn geprueft(art: &str, daten: Value) -> Result<Value, String> {
    bloecke_pruefen(vec![block(art, daten)]).map(|b| b[0].daten.clone().unwrap_or(Value::Null)).map_err(|f| f.text.clone())
}

async fn bild(s: &Testserver, b: &Browser, name: &str) -> String {
    let a = beispiel::mehrteilig(s, b, "/api/medien", &[("datei", name, &beispiel::png(60, 80, [30, 20, 10], [160, 180, 200], 1))]).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

async fn letzter_stand(s: &Testserver) -> Value {
    sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap()
}

/// Wie viele Änderungen der Art `design` auf „Veröffentlichen“ warten.
async fn design_wartet(s: &Testserver, b: &mut Browser) -> usize {
    let v = s.ok(b, "website_veroeffentlichung", json!({})).await;
    v["aenderungen"].as_array().unwrap().iter().filter(|a| a["art"] == "design").count()
}

/// Das Stylesheet `basis.css`, wie die Seite es verlinkt.
fn basis_css(aus: &Ausgabe, html: &str) -> String {
    let pfad = statisch::verweis_mit(html, "/theme/basis-", ".css").expect("basis.css verlinkt");
    aus.text(pfad.trim_start_matches('/')).unwrap_or_else(|| panic!("{pfad} fehlt"))
}

// ============================================================ Eigenes Design

#[tokio::test]
async fn design_wird_geprueft_gemischt_und_veroeffentlicht() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Holz und Licht.").await;
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!(w["design"], vorgaben(), "{w}");
    // Jedes Theme nennt, welche Angaben es kennt (alle sechs Themes kennen alle sieben Angaben).
    assert_eq!(w["themes"].as_array().unwrap().len(), 6);
    for t in w["themes"].as_array().unwrap() {
        assert_eq!(t["design"], json!(["kopfschrift", "textschrift", "ecken", "knoepfe", "abstand", "breite", "kopf"]), "{t}");
    }
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert!(letzter_stand(&s).await["website"].get("design").is_none(), "Vorgaben stehen nicht im Stand");
    assert_eq!(design_wartet(&s, &mut b).await, 0);

    // Teilweise Angaben: Der Rest bleibt; die Antwort ist immer das ganze Design.
    let d = s.ok(&mut b, "website_design_setzen", json!({ "design": { "textschrift": "inter" } })).await;
    let mut erwartet = vorgaben();
    erwartet["textschrift"] = json!("inter");
    assert_eq!(d, erwartet);
    let d = s.ok(&mut b, "website_design_setzen", json!({ "design": { "kopf": "mitte", "ecken": "rund", "knoepfe": "pille" } })).await;
    erwartet["kopf"] = json!("mitte");
    erwartet["ecken"] = json!("rund");
    erwartet["knoepfe"] = json!("pille");
    assert_eq!(d, erwartet);
    assert_eq!(s.ok(&mut b, "website_lesen", json!({})).await["design"], erwartet);
    assert_eq!(design_wartet(&s, &mut b).await, 1, "wartet auf „Veröffentlichen“");

    // Geschlossene Werte: unbekannte Angabe, unbekannter Wert, falsche Form; nichts ändert sich.
    for (eingabe, feld) in [
        (json!({ "farbe": "rot" }), "farbe"),
        (json!({ "kopfschrift": "comic" }), "kopfschrift"),
        (json!({ "textschrift": "playfair" }), "textschrift"),
        (json!({ "schrift": "modern" }), "schrift"),
        (json!({ "abstand": 3 }), "abstand"),
        (json!({ "kopf": "Mitte" }), "kopf"),
        (json!({ "breite": "voll" }), "breite"),
        (json!("modern"), "design"),
        (json!(["modern"]), "design"),
    ] {
        let a = s.befehl(&mut b, "website_design_setzen", json!({ "design": eingabe })).await;
        assert_eq!((a.status, a.json["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some(feld)), "{eingabe}: {}", a.text);
    }
    let a = s.befehl(&mut b, "website_design_setzen", json!({})).await;
    assert!(a.status.is_client_error(), "ohne Design: {}", a.text);
    assert_eq!(s.ok(&mut b, "website_lesen", json!({})).await["design"], erwartet);

    // `null` setzt eine Angabe auf die Vorgabe zurück.
    let d = s.ok(&mut b, "website_design_setzen", json!({ "design": { "ecken": null } })).await;
    erwartet["ecken"] = json!("theme");
    assert_eq!(d, erwartet);
    let erfolgreich = gemeinsam::protokoll(&s, "website_design_setzen").await.iter().filter(|e| e.1 == "erfolgreich").count();
    assert_eq!(erfolgreich, 3, "jede Änderung im Protokoll");

    // Veröffentlicht: im Stand und in der Veröffentlichung von `website_lesen`.
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let st = letzter_stand(&s).await;
    assert_eq!((st["website"]["design"]["textschrift"].as_str(), st["website"]["design"]["kopf"].as_str()), (Some("inter"), Some("mitte")), "{st}");
    assert_eq!(design_wartet(&s, &mut b).await, 0);
    assert_eq!(s.ok(&mut b, "website_lesen", json!({ "fassung": "veroeffentlicht" })).await["design"], erwartet);
    assert!(s.website("/").await.text.contains("<body class=\"theme-sentimental d-textschrift-inter d-knoepfe-pille d-kopf-mitte\""));

    // Zurück zu den Vorgaben: wieder eine Änderung, danach ein Stand ohne Design.
    s.ok(&mut b, "website_design_setzen", json!({ "design": vorgaben() })).await;
    assert_eq!(design_wartet(&s, &mut b).await, 1);
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert!(letzter_stand(&s).await["website"].get("design").is_none());
    assert!(s.website("/").await.text.contains("<body class=\"theme-sentimental\""));
}

/// Mit allen Vorgaben ist die erzeugte Website Byte für Byte dieselbe wie ohne Design.
#[tokio::test]
async fn vorgaben_lassen_die_website_unveraendert() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Holz und Licht.").await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let vorher = Ausgabe::lesen(&s).await.web;
    s.ok(&mut b, "website_design_setzen", json!({ "design": { "kopfschrift": "fraunces", "textschrift": "literata", "ecken": "eckig", "knoepfe": "umrandet", "abstand": "kompakt", "breite": "breit", "kopf": "gestapelt" } })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let anders = Ausgabe::lesen(&s).await.web;
    assert_ne!(anders.get("index.html"), vorher.get("index.html"), "das Design ändert die Seiten");
    s.ok(&mut b, "website_design_setzen", json!({ "design": vorgaben() })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let nachher = Ausgabe::lesen(&s).await.web;
    assert_eq!(vorher.keys().collect::<Vec<_>>(), nachher.keys().collect::<Vec<_>>());
    // Nur der Zeitpunkt der Veröffentlichung in Feed und Sitemap ist ein anderer.
    let ohne_zeit = |b: &[u8]| String::from_utf8_lossy(b).replace("<lastmod>", "\n<lastmod>").lines().filter(|z| !z.trim_start().starts_with("<updated>") && !z.starts_with("<lastmod>")).collect::<Vec<_>>().join("\n");
    for (pfad, inhalt) in &vorher {
        let gleich = if matches!(pfad.as_str(), "feed.xml" | "sitemap.xml") { ohne_zeit(&nachher[pfad]) == ohne_zeit(inhalt) } else { nachher[pfad] == *inhalt };
        assert!(gleich, "{pfad} ist anders: {}", String::from_utf8_lossy(&nachher[pfad]));
    }
}

/// Gewählte Schriften liegen mit der Website auf dem Webspace, nur sie, und keine Adresse der
/// Website führt zu einem fremden Server.
#[tokio::test]
async fn gewaehlte_schriften_liegen_auf_dem_webspace() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Holz und Licht.").await;
    let schriften = |web: &std::collections::BTreeMap<String, Vec<u8>>| web.keys().filter(|k| k.starts_with("theme/schriften/")).cloned().collect::<Vec<_>>();
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let vorher = Ausgabe::lesen(&s).await.web;
    assert!(!vorher.keys().any(|k| k.starts_with("theme/schriften-")), "ohne Wahl kein weiteres Stylesheet");

    s.ok(&mut b, "website_design_setzen", json!({ "design": { "kopfschrift": "space-grotesk", "textschrift": "dm-sans" } })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let aus = Ausgabe::lesen(&s).await;
    let css = aus.web.iter().find(|(k, _)| k.starts_with("theme/schriften-") && k.ends_with(".css")).map(|(k, v)| (k.clone(), String::from_utf8_lossy(v).into_owned())).expect("schriften.css");
    let seite = aus.muss("/");
    // Nach dem Theme, damit die Wahl gilt; das Theme und die übrigen Dateien bleiben dieselben.
    let stelle = |x: &str| seite.find(x).unwrap_or_else(|| panic!("{x} fehlt: {seite}"));
    assert!(stelle(&format!("/{}", css.0)) > stelle("/theme/sentimental-"), "{seite}");
    assert!(css.1.contains("Space Grotesk") && css.1.contains("DM Sans") && !css.1.contains("Fraunces"), "{}", css.1);
    // Space Grotesk ohne, DM Sans mit Kursive, je zwei Zeichenbereiche.
    let neu: Vec<_> = schriften(&aus.web).into_iter().filter(|k| !vorher.contains_key(k)).collect();
    assert_eq!(neu.len(), 6, "{neu:?}");
    for k in &neu { assert!(css.1.contains(&format!("url(\"/{k}\")")) && aus.web[k].starts_with(b"wOF2"), "{k}"); }
    for (pfad, inhalt) in aus.web.iter().filter(|(k, _)| k.ends_with(".css")) {
        let t = String::from_utf8_lossy(inhalt);
        for ziel in t.split("url(").skip(1) { assert!(ziel.starts_with("\"/theme/") || ziel.starts_with("\"data:"), "{pfad}: url({}", ziel.chars().take(80).collect::<String>()); }
        assert!(!t.contains("@import"), "{pfad}");
    }

    // Die Vorschau zeigt dieselben Schriften, aus dem Entwurf und mit eigenen Adressen.
    let vorschau = s.vorschau_get("/_entwurf/").await.text;
    let adresse = vorschau.split('"').find(|x| x.contains("/theme/schriften-")).unwrap_or_else(|| panic!("{vorschau}")).to_string();
    let stil = s.vorschau_get(&adresse).await;
    assert_eq!(stil.status, StatusCode::OK);
    let datei = stil.text.split("url(\"").nth(1).and_then(|x| x.split('"').next()).unwrap().to_string();
    assert!(datei.starts_with("/_entwurf/theme/schriften/"), "{datei}");
    assert_eq!(s.vorschau_get(&datei).await.status, StatusCode::OK, "{datei}");

    // Die Schrift des Geräts braucht keine Datei.
    s.ok(&mut b, "website_design_setzen", json!({ "design": { "kopfschrift": "system", "textschrift": "system" } })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let system = Ausgabe::lesen(&s).await.web;
    assert_eq!(schriften(&system), schriften(&vorher));
    assert!(system.keys().any(|k| k.starts_with("theme/schriften-")));
}

/// Ein Entwurf und ein Stand mit der Angabe `schrift` von vor 1.1.0 behalten ihr Aussehen und melden
/// keine Änderung.
#[tokio::test]
async fn fruehere_schrift_bleibt() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Holz und Licht.").await;
    s.ok(&mut b, "website_design_setzen", json!({ "design": { "kopfschrift": "source-serif-4", "textschrift": "system" } })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    sqlx::query("UPDATE website SET design = $1 WHERE id = 1").bind(json!({ "schrift": "klassisch", "ecken": "theme" }).to_string()).execute(&s.z.db).await.unwrap();
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!((w["design"]["kopfschrift"].as_str(), w["design"]["textschrift"].as_str()), (Some("source-serif-4"), Some("system")));
    assert_eq!(design_wartet(&s, &mut b).await, 0);
}

// ============================================================ Gestaltung der Abschnitte

#[test]
fn gestaltung_wird_geprueft() {
    // Vorgaben fallen weg; eine leere Gestaltung entfällt ganz.
    let d = geprueft("aufruf", json!({ "titel": "Los", "gestaltung": { "hintergrund": "akzent", "breite": "normal", "abstand": "gross", "ausrichtung": "links" } })).unwrap();
    assert_eq!(d["gestaltung"], json!({ "hintergrund": "akzent", "abstand": "gross" }));
    for leer in [json!({ "hintergrund": "keiner", "breite": "normal" }), json!({}), json!(null)] {
        let d = geprueft("karten", json!({ "gestaltung": leer })).unwrap();
        assert!(d.get("gestaltung").is_none(), "{leer}: {d}");
    }
    // Jede Blockart mit eigenem Abschnitt nimmt jeden Wert an.
    let alle = json!({ "hintergrund": "dunkel", "breite": "voll", "abstand": "klein", "ausrichtung": "mitte" });
    for art in GESTALTBAR {
        let d = geprueft(art, json!({ "gestaltung": alle })).unwrap_or_else(|f| panic!("{art}: {f}"));
        assert_eq!(d["gestaltung"], alle, "{art}");
    }
    for hg in ["sanft", "akzent", "dunkel"] {
        assert_eq!(geprueft("abschnitt", json!({ "gestaltung": { "hintergrund": hg } })).unwrap()["gestaltung"]["hintergrund"], hg);
    }
    // Andere Blockarten (Absatz, Liste …) haben keine: Sie fällt beim Speichern weg.
    for art in ["absatz", "liste", "tabelle"] {
        let d = geprueft(art, json!({ "gestaltung": alle })).unwrap();
        assert!(d.get("gestaltung").is_none(), "{art}: {d}");
    }
    // Geschlossene Werte und Form.
    for falsch in [json!({ "hintergrund": "rot" }), json!({ "farbe": "rot" }), json!({ "breite": 2 }), json!({ "abstand": "riesig" }), json!({ "ausrichtung": "rechts" }), json!("sanft"), json!([])] {
        assert!(geprueft("abschnitt", json!({ "gestaltung": falsch })).is_err(), "{falsch}");
    }
    // Der kräftige Hintergrund des Abschnitts bleibt eine eigene Angabe.
    let d = geprueft("abschnitt", json!({ "hintergrund": "kraeftig", "gestaltung": { "breite": "schmal" } })).unwrap();
    assert_eq!((d["hintergrund"].as_str(), d["gestaltung"].clone()), (Some("kraeftig"), json!({ "breite": "schmal" })));
}

#[tokio::test]
async fn gestaltung_gilt_auf_seiten_nicht_in_beitraegen() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Holz und Licht.").await;
    let bloecke = json!([
        { "id": "ar", "art": "aufruf", "text": "Ich freue mich.", "daten": { "titel": "Schreib mir", "cta": "Los", "link": "/kontakt", "gestaltung": { "hintergrund": "akzent", "breite": "breit", "abstand": "gross", "ausrichtung": "mitte" } } },
        { "id": "ab", "art": "absatz", "text": "Dazwischen ein Absatz." },
        { "id": "an", "art": "abschnitt", "text": "Kräftig.", "daten": { "titel": "Werkstatt", "hintergrund": "kraeftig", "gestaltung": { "breite": "schmal" } } },
        { "id": "ka", "art": "karten", "text": "", "daten": { "eintraege": [{ "titel": "Eins", "text": "A" }], "gestaltung": { "hintergrund": "sanft", "breite": "voll" } } },
        { "id": "st", "art": "stimmen", "text": "", "daten": { "eintraege": [{ "zitat": "Sehr gut.", "name": "Kim Beispiel" }], "gestaltung": { "hintergrund": "dunkel", "abstand": "klein" } } }
    ]);
    s.seite_anlegen(&mut b, json!({ "titel": "Gestaltet", "slug": "gestaltet", "bloecke": bloecke })).await;
    let t = s.ok(&mut b, "text_anlegen", json!({ "titel": "Beitrag mit Gestaltung", "bloecke": bloecke })).await;
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": t["id"], "veroeffentlicht": true })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let aus = Ausgabe::lesen(&s).await;
    let h = aus.muss("/gestaltet");
    for klassen in ["block block-aufruf g-hg-akzent g-br-breit g-ab-gross g-au-mitte\"", "block block-abschnitt g-br-schmal\"", "block block-kartenraster g-hg-sanft g-br-voll\"", "block block-stimmen g-hg-dunkel g-ab-klein\""] {
        assert!(h.contains(&format!("<section class=\"{klassen}")), "{klassen}: {h}");
    }
    assert!(h.contains("<div class=\"abschnitt abschnitt-kraeftig\">"), "{h}");
    // Im Beitrag (und im Feed) gilt die Gestaltung nicht.
    let beitrag = aus.muss(&format!("/beitraege/{}", t["slug"].as_str().unwrap()));
    assert!(!beitrag.contains(" g-hg-") && !beitrag.contains(" g-br-") && !beitrag.contains(" g-ab-") && !beitrag.contains(" g-au-"), "{beitrag}");
    assert!(beitrag.contains("Schreib mir") && beitrag.contains("Sehr gut."), "{beitrag}");
    let feed = aus.text("feed.xml").unwrap();
    assert!(feed.contains("Sehr gut.") && !feed.contains("g-hg-"), "{feed}");
    // Die Regeln stehen in basis.css.
    let css = basis_css(&aus, &h);
    for (_, kurz, werte) in publisher::website::design::GESTALTUNG {
        for w in &werte[1..] {
            assert!(css.contains(&format!(".g-{kurz}-{w}")), "keine Regel für .g-{kurz}-{w}");
        }
    }
}

/// Ein mittig ausgerichteter Aufmacher ohne Bild steht auf einer Seite nur mit seinem Text (keine leere
/// Bildfläche); links ausgerichtet und im Beitrag bleibt die Fläche wie bisher.
#[tokio::test]
async fn mittiger_aufmacher_ohne_bild_ohne_bildflaeche() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Holz und Licht.").await;
    let mitte = json!([{ "id": "am", "art": "aufmacher", "text": "Willkommen.", "daten": { "titel": "Werkstatt", "gestaltung": { "ausrichtung": "mitte" } } }]);
    let links = json!([{ "id": "al", "art": "aufmacher", "text": "Willkommen.", "daten": { "titel": "Werkstatt" } }]);
    s.seite_anlegen(&mut b, json!({ "titel": "Mitte", "slug": "mitte", "bloecke": mitte })).await;
    s.seite_anlegen(&mut b, json!({ "titel": "Links", "slug": "links", "bloecke": links })).await;
    let t = s.ok(&mut b, "text_anlegen", json!({ "titel": "Beitrag mit Aufmacher", "bloecke": mitte })).await;
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": t["id"], "veroeffentlicht": true })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let aus = Ausgabe::lesen(&s).await;
    let h = aus.muss("/mitte");
    assert!(h.contains("<div class=\"aufmacher-raster ohne-bild\">") && !h.contains("bild-platz"), "{h}");
    let h = aus.muss("/links");
    assert!(h.contains("<div class=\"aufmacher-raster\">") && h.contains("bild-platz aufmacher-bild"), "{h}");
    let beitrag = aus.muss(&format!("/beitraege/{}", t["slug"].as_str().unwrap()));
    assert!(!beitrag.contains("ohne-bild"), "im Beitrag gilt die Gestaltung nicht: {beitrag}");
    assert!(basis_css(&aus, &aus.muss("/mitte")).contains(".aufmacher-raster.ohne-bild"), "die Regel steht in basis.css");
}

// ============================================================ Stimmen, Personen, Angebote

#[test]
fn neue_bausteine_werden_geprueft() {
    // Höchstzahlen: 12 Stimmen, 24 Personen, 6 Angebote.
    for (art, max, eintrag) in [
        ("stimmen", 12, json!({ "zitat": "Gut.", "name": "Kim Beispiel" })),
        ("personen", 24, json!({ "name": "Alex Beispiel" })),
        ("angebote", 6, json!({ "titel": "Klein" })),
    ] {
        assert!(geprueft(art, json!({ "eintraege": vec![eintrag.clone(); max] })).is_ok(), "{art} {max}");
        assert!(geprueft(art, json!({ "eintraege": vec![eintrag.clone(); max + 1] })).is_err(), "{art} {}", max + 1);
        assert!(geprueft(art, json!({ "eintraege": "viele" })).is_err(), "{art}");
        assert!(geprueft(art, json!({ "eintraege": ["kein Objekt"] })).is_err(), "{art}");
        assert!(geprueft(art, json!({ "titel": "x".repeat(201), "eintraege": [] })).is_err(), "{art}: Titel zu lang");
        // Ohne Einträge und mit leerem Titel bleibt nur die leere Liste.
        assert_eq!(geprueft(art, json!({ "titel": "  " })).unwrap(), json!({ "eintraege": [] }), "{art}");
    }
    // Bereinigt: einzeilige Felder, fremde Felder fallen weg, leere Angaben auch.
    let id = uuid::Uuid::new_v4().to_string();
    let d = geprueft("stimmen", json!({ "titel": " Stimmen ", "eintraege": [
        { "zitat": "Sehr gut.", "name": "Kim\nBeispiel", "rolle": "", "medien": id, "alt": " Ein\nBild ", "fremd": 1 }
    ] })).unwrap();
    assert_eq!(d, json!({ "titel": "Stimmen", "eintraege": [{ "zitat": "Sehr gut.", "name": "Kim Beispiel", "medien": id, "alt": "Ein Bild" }] }));
    let d = geprueft("personen", json!({ "eintraege": [{ "name": "Alex Beispiel", "rolle": "Leitung", "text": "Seit 2031.", "link": " /kontakt ", "medien": null }] })).unwrap();
    assert_eq!(d["eintraege"], json!([{ "name": "Alex Beispiel", "rolle": "Leitung", "text": "Seit 2031.", "link": "/kontakt" }]));
    let d = geprueft("angebote", json!({ "eintraege": [
        { "titel": "Klein", "preis": "10 €", "punkte": ["Eins", " ", "Zwei"], "knopf": { "beschriftung": "Anfragen", "link": "mailto:alex@example.org" }, "hervorgehoben": true },
        { "titel": "Groß", "knopf": { "beschriftung": "", "link": "" }, "hervorgehoben": false, "medien": id }
    ] })).unwrap();
    assert_eq!(d["eintraege"], json!([
        { "titel": "Klein", "preis": "10 €", "punkte": ["Eins", "Zwei"], "knopf": { "beschriftung": "Anfragen", "link": "mailto:alex@example.org" }, "hervorgehoben": true },
        { "titel": "Groß" }
    ]));
    // Abgelehnt: fremde Ziele, falsche Formen, zu lange Texte, unbekannte Bilder.
    for (art, eintrag) in [
        ("personen", json!({ "name": "A", "link": "javascript:alert(1)" })),
        ("personen", json!({ "name": "A", "link": "//fremd.example" })),
        ("personen", json!({ "name": "A", "link": 3 })),
        ("personen", json!({ "name": "x".repeat(121) })),
        ("personen", json!({ "name": "A", "medien": "kein-medium" })),
        ("stimmen", json!({ "zitat": "x".repeat(1001), "name": "A" })),
        ("stimmen", json!({ "zitat": "Gut.", "name": "A", "alt": "x".repeat(301) })),
        ("angebote", json!({ "titel": "A", "knopf": { "beschriftung": "Los", "link": "javascript:alert(1)" } })),
        ("angebote", json!({ "titel": "A", "knopf": "Los" })),
        ("angebote", json!({ "titel": "A", "hervorgehoben": "ja" })),
        ("angebote", json!({ "titel": "A", "punkte": vec!["Punkt"; 13] })),
        ("angebote", json!({ "titel": "A", "punkte": [3] })),
        ("angebote", json!({ "titel": "A", "punkte": "Eins" })),
        ("angebote", json!({ "titel": "A", "punkte": ["x".repeat(201)] })),
    ] {
        assert!(geprueft(art, json!({ "eintraege": [eintrag] })).is_err(), "{art}: {eintrag}");
    }
    // Wörter zählen die Einträge mit (ohne Titel und Knopf, wie bei den Karten).
    let mut b = block("angebote", json!({ "titel": "Nicht gezählt", "eintraege": [{ "titel": "Eins", "preis": "zwei drei", "punkte": ["vier"] }] }));
    b.text = "fünf".into();
    assert!(woerter_zaehlen(&[b]) >= 5);
}

#[tokio::test]
async fn neue_bausteine_auf_der_website_in_jedem_theme() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Holz und Licht.").await;
    let portrait = bild(&s, &b, "portrait.png").await;
    let bloecke = json!([
        { "id": "st", "art": "stimmen", "text": format!("Einleitung {P_TEXT}"), "daten": { "titel": format!("Stimmen {P_TEXT}"), "eintraege": [
            { "zitat": format!("Zitat {P_TEXT}\nZweiter Absatz"), "name": format!("Kim {P_ATTR}"), "rolle": format!("Rolle {P_TEXT}"), "medien": portrait, "alt": format!("Bild {P_ATTR}") },
            { "zitat": "", "name": "Ohne Zitat entfällt" }
        ] } },
        { "id": "pe", "art": "personen", "text": "", "daten": { "titel": "Team", "eintraege": [
            { "name": format!("Alex {P_TEXT}"), "rolle": format!("Leitung {P_ATTR}"), "text": format!("Text {P_TEXT}"), "medien": portrait, "alt": format!("Porträt {P_ATTR}"), "link": "/kontakt?a=1&b=2" },
            { "name": "Kim Beispiel", "link": "https://beispiel.example.org/kim" },
            { "name": "Sam Beispiel" }
        ] } },
        { "id": "ag", "art": "angebote", "text": "", "daten": { "titel": "Angebote", "eintraege": [
            { "titel": format!("Klein {P_TEXT}"), "preis": format!("10 € {P_ATTR}"), "text": format!("Für den Anfang {P_TEXT}"), "punkte": [format!("Punkt {P_TEXT}"), "Zweiter Punkt"], "knopf": { "beschriftung": format!("Anfragen {P_ATTR}"), "link": "https://beispiel.example.org/anfrage" } },
            { "titel": "Groß", "hervorgehoben": true, "knopf": { "beschriftung": "Schreib mir", "link": "" } }
        ] } }
    ]);
    s.seite_anlegen(&mut b, json!({ "titel": "Baukasten", "slug": "baukasten", "bloecke": bloecke })).await;
    let t = s.ok(&mut b, "text_anlegen", json!({ "titel": "Beitrag mit Baukasten", "bloecke": bloecke })).await;
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": t["id"], "veroeffentlicht": true })).await;
    let beitrag = format!("/beitraege/{}", t["slug"].as_str().unwrap());

    for theme in THEMES {
        s.ok(&mut b, "website_theme_setzen", json!({ "theme": theme })).await;
        s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
        let aus = Ausgabe::lesen(&s).await;
        let h = aus.muss("/baukasten");
        statisch::csp_pruefen(&h, theme);
        for r in ROH { assert!(!h.contains(r), "{theme}: {r} unmaskiert"); }
        // Stimmen: als erster Baustein mit Titel die Überschrift der Seite, Einleitung, Zitat in
        // figure/blockquote/figcaption.
        assert!(h.contains("<div class=\"baustein stimmen\">\n<div class=\"baustein-kopf\">\n<h1 class=\"titel-gross\">Stimmen &lt;script&gt;alert(1)&lt;/script&gt;</h1>\n<p class=\"lead\">Einleitung &lt;script&gt;"), "{theme}: {h}");
        assert!(h.contains("<ul class=\"bausteinraster stimmen-liste\" role=\"list\">\n<li class=\"stimme\">\n<figure class=\"stimme-figur\">\n<blockquote class=\"stimme-zitat\">\n<p>Zitat &lt;script&gt;alert(1)&lt;/script&gt;<br>\nZweiter Absatz</p>\n</blockquote>\n<figcaption class=\"stimme-quelle\"><img class=\"stimme-bild"), "{theme}: {h}");
        assert!(h.contains("<span class=\"stimme-name\">Kim &quot; onmouseover=&quot;alert(2)</span><span class=\"stimme-rolle\">Rolle &lt;script&gt;"), "{theme}: {h}");
        assert!(h.contains("alt=\"Bild &quot; onmouseover=&quot;alert(2)\"") && h.contains("stimme-bild"), "{theme}: {h}");
        assert!(!h.contains("Ohne Zitat entfällt"), "{theme}");
        // Personen: Bild, Name (mit Ziel als Link über die Karte), Rolle, Text.
        assert!(h.contains("<li class=\"person mit-link\">\n<img class=\"person-bild") && h.contains("alt=\"Porträt &quot; onmouseover=&quot;alert(2)\""), "{theme}: {h}");
        assert!(h.contains("<h3 class=\"person-name\"><a class=\"person-link\" href=\"/kontakt/?a=1&amp;b=2\">Alex &lt;script&gt;alert(1)&lt;/script&gt;</a></h3>\n<p class=\"person-rolle\">Leitung &quot; onmouseover=&quot;alert(2)</p>\n<p class=\"person-text\">Text &lt;script&gt;"), "{theme}: {h}");
        assert!(h.contains("<a class=\"person-link\" href=\"https://beispiel.example.org/kim\" rel=\"noopener noreferrer\">Kim Beispiel</a>"), "{theme}: {h}");
        assert!(h.contains("<li class=\"person\">\n<h3 class=\"person-name\">Sam Beispiel</h3>"), "{theme}: {h}");
        // Angebote: Titel, Preis, Text, Punkte, Knopf; das hervorgehobene mit Zeichen in Worten.
        assert!(h.contains("<li class=\"angebot\">\n<h3 class=\"angebot-titel\">Klein &lt;script&gt;alert(1)&lt;/script&gt;</h3>\n<p class=\"angebot-preis\">10 € &quot; onmouseover=&quot;alert(2)</p>\n<p class=\"angebot-text\">Für den Anfang &lt;script&gt;"), "{theme}: {h}");
        assert!(h.contains("<ul class=\"angebot-punkte\" role=\"list\">\n<li>Punkt &lt;script&gt;alert(1)&lt;/script&gt;</li>\n<li>Zweiter Punkt</li>\n</ul>"), "{theme}: {h}");
        assert!(h.contains("<a class=\"knopf\" href=\"https://beispiel.example.org/anfrage\" rel=\"noopener noreferrer\">Anfragen &quot; onmouseover=&quot;alert(2)</a>"), "{theme}: {h}");
        assert!(h.contains("<li class=\"angebot hervorgehoben\">\n<p class=\"angebot-marke\">Empfohlen</p>\n<h3 class=\"angebot-titel\">Groß</h3>"), "{theme}: {h}");
        // Ohne eigenes Ziel führt der Knopf wie beim Aufruf zur Seite mit dem Kontaktformular.
        assert!(h.contains("<p class=\"knopf-zeile\"><a class=\"knopf\" href=\"/kontakt/\">Schreib mir</a></p>"), "{theme}: {h}");
        // Der Beitrag zeigt dieselben Bausteine, Überschriften ohne Klassen der Seiten.
        let bt = aus.muss(&beitrag);
        statisch::csp_pruefen(&bt, &format!("{theme} {beitrag}"));
        for r in ROH { assert!(!bt.contains(r), "{theme} {beitrag}: {r} unmaskiert"); }
        assert!(bt.contains("<div class=\"baustein stimmen\">\n<div class=\"baustein-kopf\">\n<h2>Stimmen &lt;script&gt;"), "{theme}: {bt}");
        assert!(bt.contains("<a class=\"knopf\" href=\"/kontakt/\">Schreib mir</a>"), "{theme}: zur Seite mit dem Kontaktformular: {bt}");
        // Keine Datei der Website trägt eine Nutzlast unmaskiert (Feed, Suche, Sitemap).
        for r in ROH {
            assert!(aus.web.iter().filter(|(p, _)| !p.starts_with("medien/") && !p.ends_with(".json")).all(|(_, b)| !statisch::enthaelt(b, r.as_bytes())), "{theme}: {r} in {:?}", aus.wo(r.as_bytes()));
        }
        let css = basis_css(&aus, &h);
        for klasse in [".stimmen-liste", ".personen-liste", ".angebote-liste", ".angebot.hervorgehoben", ".angebot-punkte li::before", ".person-bild"] {
            assert!(css.contains(klasse), "{theme}: {klasse} fehlt in basis.css");
        }
    }
    // Im Feed: Bilder mit voller Adresse, Texte maskiert.
    let feed = Ausgabe::lesen(&s).await.text("feed.xml").unwrap();
    assert!(feed.contains("Zweiter Punkt") && feed.contains("https://beispiel.example.org/medien/"), "{feed}");
}

// ============================================================ Alles zusammen

/// Eine Website mit jedem Design, jeder Gestaltung und den neuen Bausteinen: Der Bau besteht die
/// Prüfung (keine Inline-Stile, keine fremden Quellen), jede Seite hat die Klassen und eine strenge
/// CSP, und `basis.css` trägt für jeden Wert eine Regel. In jedem Theme.
#[tokio::test]
async fn jede_option_in_jedem_theme_besteht_die_pruefung() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Holz und Licht.").await;
    let foto = bild(&s, &b, "bild.png").await;
    // Je Hintergrund, Breite, Abstand und Ausrichtung ein Abschnitt, verteilt auf alle Blockarten.
    let werte: Vec<Value> = [("keiner", "voll", "gross", "mitte"), ("sanft", "schmal", "klein", "mitte"), ("akzent", "breit", "gross", "links"), ("dunkel", "voll", "klein", "mitte"), ("akzent", "voll", "normal", "mitte"), ("sanft", "breit", "gross", "links")]
        .iter()
        .map(|(hg, br, ab, au)| json!({ "hintergrund": hg, "breite": br, "abstand": ab, "ausrichtung": au }))
        .collect();
    let daten = |art: &str| -> Value {
        match art {
            "aufmacher" => json!({ "titel": "Willkommen", "cta": "Weiter", "link": "/blog", "medien": foto, "alt": "Holz" }),
            "aufruf" => json!({ "titel": "Schreib mir", "cta": "Los", "link": "/kontakt" }),
            "textliste" => json!({ "titel": "Neues" }),
            "kontaktformular" => json!({ "titel": "Schreib uns" }),
            "karten" => json!({ "eintraege": [{ "titel": "Eins", "text": "A", "medien": foto, "link": "/kontakt" }, { "titel": "Zwei", "text": "B" }] }),
            "galerie" => json!({ "spalten": 3, "bilder": [{ "medien": foto, "alt": "Eins" }, { "medien": foto, "alt": "Zwei" }] }),
            "bild_text" => json!({ "medien": foto, "alt": "Holz", "titel": "Bild und Text" }),
            "abbildung" => json!({ "medien": foto, "alt": "Holz" }),
            "spalten" => json!({ "spalten": 3, "links": "Links", "mitte": "Mitte", "rechts": "Rechts" }),
            "zitat" => json!({ "von": "Kim Beispiel" }),
            "kennzahlen" => json!({ "eintraege": [{ "wert": "12", "text": "Jahre" }, { "wert": "3", "text": "Werkstätten" }] }),
            "zeitleiste" => json!({ "eintraege": [{ "zeit": "2031", "titel": "Anfang", "text": "Erste Werkstatt." }] }),
            "fragen" => json!({ "eintraege": [{ "frage": "Wann?", "antwort": "Immer." }] }),
            "abschnitt" => json!({ "titel": "Werkstatt", "hintergrund": "kraeftig" }),
            "stimmen" => json!({ "titel": "Stimmen", "eintraege": [{ "zitat": "Sehr gut.", "name": "Kim Beispiel", "rolle": "Gärtnerin", "medien": foto }, { "zitat": "Gern wieder.", "name": "Sam Beispiel" }] }),
            "personen" => json!({ "titel": "Team", "eintraege": [{ "name": "Alex Beispiel", "rolle": "Leitung", "medien": foto, "link": "/kontakt" }, { "name": "Kim Beispiel", "rolle": "Werkstatt", "medien": foto }] }),
            "angebote" => json!({ "titel": "Angebote", "eintraege": [{ "titel": "Klein", "preis": "10 €", "punkte": ["Eins", "Zwei"], "knopf": { "beschriftung": "Anfragen", "link": "/kontakt" } }, { "titel": "Groß", "preis": "20 €", "hervorgehoben": true, "knopf": { "beschriftung": "Anfragen", "link": "/kontakt" } }] }),
            _ => unreachable!("{art}"),
        }
    };
    let bloecke: Vec<Value> = GESTALTBAR
        .iter()
        .enumerate()
        .map(|(i, art)| {
            let mut d = daten(art);
            d["gestaltung"] = werte[i % werte.len()].clone();
            let text = if matches!(*art, "zitat" | "abbildung") { "Ein Satz." } else { "" };
            json!({ "id": format!("b{i}"), "art": art, "text": text, "daten": d })
        })
        .collect();
    s.seite_anlegen(&mut b, json!({ "titel": "Alles", "slug": "alles", "bloecke": bloecke })).await;

    for (n, theme) in THEMES.iter().enumerate() {
        // Je Theme andere Werte, sodass jeder Wert in mindestens einem Theme vorkommt.
        let design: serde_json::Map<String, Value> = DESIGN.iter().map(|(k, w)| (k.to_string(), json!(w[1 + n % (w.len() - 1)]))).collect();
        s.ok(&mut b, "website_design_setzen", json!({ "design": design })).await;
        s.ok(&mut b, "website_theme_setzen", json!({ "theme": theme })).await;
        s.ok(&mut b, "website_farben_setzen", json!({ "schema": SCHEMATA[n % SCHEMATA.len()] })).await;
        s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
        let aus = Ausgabe::lesen(&s).await;
        let klassen: String = DESIGN.iter().map(|(k, _)| format!(" d-{k}-{}", design[*k].as_str().unwrap())).collect();
        for p in ["/", "/alles", "/blog", "/kontakt"] {
            let h = aus.muss(p);
            let wo = format!("{theme} {p}");
            statisch::csp_pruefen(&h, &wo);
            assert!(h.contains(&format!("<body class=\"theme-{theme}{klassen}\"")), "{wo}: {}", h.lines().find(|z| z.contains("<body")).unwrap_or(""));
            for nie in ["style=\"", "<style", "url("] { assert!(!h.contains(nie), "{wo}: {nie}"); }
        }
        let h = aus.muss("/alles");
        for (i, art) in GESTALTBAR.iter().enumerate() {
            let g = &werte[i % werte.len()];
            let mut erwartet = format!("block block-{}", if *art == "karten" { "kartenraster" } else { art });
            for (k, kurz, w) in publisher::website::design::GESTALTUNG {
                let v = g[k].as_str().unwrap();
                if v != w[0] { erwartet.push_str(&format!(" g-{kurz}-{v}")); }
            }
            assert!(h.contains(&format!("<section class=\"{erwartet}\"")), "{theme}: {erwartet}");
        }
        let css = basis_css(&aus, &h);
        for (k, w) in DESIGN {
            for v in &w[1..] { assert!(css.contains(&format!(".d-{k}-{v}")), "{theme}: keine Regel für .d-{k}-{v}"); }
        }
    }
}
