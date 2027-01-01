//! Website: Seiten mit Revisionen, Veröffentlichung als fester Stand und die erzeugte Website
//! (nur aus der neuesten Veröffentlichung, abgerufen wie ein Besucher über die Vorschau,
//! `Testserver::website`). Ändern nur aus der eigenen Oberfläche (`X-Publisher-Api`);
//! Passwortschutz für Seiten und die ganze Website, Medien, Hinweis im Fuß und Favicon.

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::statisch::{self, Ausgabe};
use gemeinsam::{Browser, Testserver};
use serde_json::{json, Value};

/// Eingerichtete Website (genau wie nach der Einrichtung) und ein Browser.
async fn eingerichtet() -> (Testserver, Browser) { gemeinsam::eingerichtet("Alex Beispiel", "Texte über Stadtklima und Hitze.").await }

fn seite<'a>(w: &'a Value, slug: &str) -> &'a Value {
    w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == slug).unwrap_or_else(|| panic!("keine Seite {slug} in {w}"))
}

/// Ein Befehl ohne `X-Publisher-Api`, wie ihn ein fremdes Formular oder eine fremde Seite schicken
/// könnte.
async fn befehl_ohne_kopf(s: &Testserver, name: &str, argumente: Value) -> gemeinsam::Antwort {
    let koerper = json!({ "name": name, "argumente": argumente }).to_string();
    s.anfrage(Request::post("/api/befehl").header(header::CONTENT_TYPE, "application/json").body(Body::from(koerper)).unwrap()).await
}

/// Alle Einträge des Protokolls als Text (jede Spalte), für die Suche nach Geheimnissen.
async fn protokoll_text(s: &Testserver) -> String {
    let zeilen: Vec<String> = sqlx::query_scalar(
        "SELECT json_object('zeit', zeit, 'art', art, 'name', name, 'objekt', objekt, 'ergebnis', ergebnis, 'code', code, 'anfrage', anfrage) FROM protokoll",
    )
    .fetch_all(&s.z.db)
    .await
    .unwrap();
    zeilen.join("\n")
}

fn erfolgreich(objekt: Option<&str>) -> (Option<String>, String, Option<String>) { (objekt.map(String::from), "erfolgreich".into(), None) }

fn fehlgeschlagen(objekt: Option<&str>, code: &str) -> (Option<String>, String, Option<String>) {
    (objekt.map(String::from), "fehlgeschlagen".into(), Some(code.into()))
}

async fn veroeffentlichungen(s: &Testserver) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM veroeffentlichungen").fetch_one(&s.z.db).await.unwrap()
}

/// Der Inhalt der neuesten Veröffentlichung.
async fn letzter_stand(s: &Testserver) -> Value {
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    serde_json::from_str(&inhalt).unwrap()
}

/// Legt eine Veröffentlichung mit Texten und Medien an, wie sie `website_veroeffentlichen` mit
/// dem Bereich Inhalte bauen würde, und erzeugt die Website daraus.
async fn veroeffentlichung_mit(s: &Testserver, b: &mut Browser, texte: Value, medien: Value) {
    s.ok(b, "website_veroeffentlichen", json!({})).await;
    stand_einsetzen(s, texte, medien).await;
}

/// Setzt eine Veröffentlichung mit diesen Texten und Medien auf die letzte und baut neu (ohne
/// Veröffentlichen, das die Ablage aufräumt).
async fn stand_einsetzen(s: &Testserver, texte: Value, medien: Value) {
    let nummer: i64 = sqlx::query_scalar("SELECT MAX(nummer) FROM veroeffentlichungen").fetch_one(&s.z.db).await.unwrap();
    let mut inhalt = letzter_stand(s).await;
    inhalt["texte"] = texte;
    inhalt["medien"] = medien;
    sqlx::query("INSERT INTO veroeffentlichungen (nummer, inhalt) VALUES ($1, $2)").bind(nummer + 1).bind(inhalt.to_string()).execute(&s.z.db).await.unwrap();
    s.neu_bauen().await;
}

/// Ein veröffentlichter Text, wie ihn ältere Veröffentlichungen mit Autorzeile und Schlagworten
/// enthalten (ohne Konten bleibt `autor` heute leer, ab Etappe 7 gibt es keine Schlagworte).
fn text(titel: &str, slug: &str, kategorie: &str, tag: &str, am: &str) -> Value {
    json!({
        "id": uuid::Uuid::new_v4(), "titel": titel, "slug": slug, "beschreibung": format!("Anriss zu {titel}"), "autor": "Kim Beispiel",
        "kategorien": [kategorie], "tags": [tag], "revision": 4, "veroeffentlicht_am": am,
        "bloecke": [
            { "id": "b1", "art": "absatz", "text": format!("Erster Absatz von {titel}."), "daten": {} },
            { "id": "b2", "art": "ueberschrift", "text": "Messnetz", "daten": { "ebene": 2 } }
        ],
        "medien": []
    })
}

// ------------------------------------------------------------ Nur aus der eigenen Oberfläche

/// Ohne Konten gibt es keine Rechte mehr: Lesen, Gestalten, Veröffentlichen und die Einstellungen
/// der Website (Grunddaten, Zugriff) gehen alle aus der eigenen Oberfläche (`X-Publisher-Api`),
/// ohne den Kopf nichts davon.
#[tokio::test]
async fn nur_aus_der_eigenen_oberflaeche() {
    let (s, mut b) = eingerichtet().await;
    for (befehl, arg) in [
        ("website_lesen", json!({})),
        ("website_theme_setzen", json!({ "theme": "satz" })),
        ("website_veroeffentlichen", json!({})),
        ("website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "nur-fuer-uns" })),
    ] {
        let a = befehl_ohne_kopf(&s, befehl, arg).await;
        assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::FORBIDDEN, Some("verboten")), "{befehl}: {}", a.text);
        assert!(gemeinsam::protokoll(&s, befehl).await.is_empty(), "{befehl} lief nicht");
    }
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!((w["theme"].as_str(), w["nummer"].as_i64(), w["zugriff"].as_str()), (Some("sentimental"), Some(1), Some("oeffentlich")), "nichts geändert: {w}");
    assert_eq!((w["name"].as_str(), w["sprache"].as_str()), (Some("Alex Beispiel"), Some("de")));
    assert!(w.get("seiten").is_some() && w.get("favicon").is_some(), "{w}");
    assert_eq!((w["wartung"].as_bool(), w["wartungText"].as_str()), (Some(false), Some("")), "{w}");

    s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    s.seite_anlegen(&mut b, json!({ "titel": "Erlaubt" })).await;
    s.ok(&mut b, "website_theme_setzen", json!({ "theme": "linie" })).await;
    s.ok(&mut b, "website_farben_setzen", json!({ "schema": "sand" })).await;
    s.ok(&mut b, "website_blog_setzen", json!({ "layout": "raster" })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    s.ok(&mut b, "website_grunddaten_setzen", json!({ "name": "Anders" })).await;
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "oeffentlich" })).await;
    // Wartungsmodus und eigener Wartungstext sind entfallen; „wartung“ ist kein Zugriff mehr.
    for (befehl, arg) in [("website_wartung_setzen", json!({ "an": true })), ("website_wartung_text_setzen", json!({ "sprache": "de", "titel": "x", "text": "" }))] {
        let a = s.befehl(&mut b, befehl, arg).await;
        assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::NOT_FOUND, Some("unbekannt")), "{befehl}: {}", a.text);
    }
    assert_eq!(s.befehl(&mut b, "website_zugriff_setzen", json!({ "zugriff": "wartung" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
}

// ------------------------------------------------------------ Seiten (ab Etappe 2c Texte)

#[tokio::test]
async fn seiten_sind_texte_mit_adresse() {
    let (s, mut b) = eingerichtet().await;
    let t = s.ok(&mut b, "text_anlegen", json!({ "titel": "Über die Forschung" })).await;
    let id = t["id"].as_str().unwrap().to_string();
    let k = s.ok(&mut b, "text_website_setzen", json!({ "id": id, "ort": "seite" })).await;
    assert_eq!((&k["ort"], &k["slug"], &k["revision"], &k["websiteAenderung"]), (&json!("seite"), &json!("ueber-die-forschung"), &json!(1), &json!("neu")), "{k}");
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let neu = seite(&w, "/ueber-die-forschung");
    assert_eq!(neu["schutz"], json!({ "aktiv": false, "gesetzt": false, "neuSetzen": false }));
    assert!(w["aufbau"]["menue"].as_array().unwrap().iter().any(|e| e["id"] == neu["id"] && e["zeigen"] == true), "eine neue Seite steht im Menü");

    // Seiten und Beiträge haben je eigene Adressen: Eine zweite Seite mit gleichem Titel bekommt
    // eine freie, ein Beitrag mit gleichem Titel die erste.
    let zweite = s.seite_anlegen(&mut b, json!({ "titel": "Über die Forschung" })).await;
    assert_eq!(zweite["slug"], "/ueber-die-forschung-2");
    let beitrag = s.ok(&mut b, "text_anlegen", json!({ "titel": "Über die Forschung" })).await;
    assert_eq!(s.ok(&mut b, "text_website_setzen", json!({ "id": beitrag["id"], "ort": "beitrag" })).await["slug"], "ueber-die-forschung");

    // Die Adresse einer Seite: frei unter den Seiten, nicht reserviert, gilt im Entwurf sofort und
    // ohne neue Revision.
    for adresse in ["/ueber-die-forschung-2", "/blog", "/beitraege", "/", "  "] {
        let a = s.befehl(&mut b, "text_website_setzen", json!({ "id": id, "adresse": adresse })).await;
        assert_eq!((a.status, a.json["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("adresse")), "{adresse}: {}", a.text);
    }
    assert_eq!(s.befehl(&mut b, "text_website_setzen", json!({ "id": beitrag["id"], "adresse": "/anders" })).await.status, StatusCode::UNPROCESSABLE_ENTITY, "nur Seiten haben eine Adresse");
    let k = s.ok(&mut b, "text_website_setzen", json!({ "id": id, "adresse": "/Forschung" })).await;
    assert_eq!((&k["slug"], &k["revision"]), (&json!("forschung"), &json!(1)));

    // Der Inhalt wie bei jedem Text: Revisionen, Konflikt, geprüfte Blöcke; das Protokoll nennt den
    // Text, nie seinen Inhalt.
    let bloecke = gemeinsam::textbloecke(json!([
        { "id": "b-1", "art": "aufmacher", "daten": { "titel": "Forschung", "text": "Messen und verstehen.", "cta": "Mehr", "bild": "" } },
        { "id": "b-2", "art": "kartenraster", "daten": { "titel": "Schwerpunkte", "karten": [{ "titel": "Messnetz", "text": "Vierzehn Stationen." }] } }
    ]));
    assert_eq!(s.ok(&mut b, "text_speichern", json!({ "id": id, "revision": 1, "titel": "Forschung", "bloecke": bloecke })).await["revision"], 2);
    assert_eq!(s.befehl(&mut b, "text_speichern", json!({ "id": id, "revision": 1, "titel": "Überschrieben" })).await.status, StatusCode::CONFLICT);
    let a = s.befehl(&mut b, "text_speichern", json!({ "id": id, "revision": 2, "bloecke": [{ "id": "x", "art": "skript", "text": "" }] })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", a.text);
    let p = protokoll_text(&s).await;
    assert!(!p.contains("Messnetz"), "{p}");

    // Die Startseite bleibt eine Seite und im Papierkorb landet sie nicht, bis eine andere sie ablöst.
    let start = seite(&w, "/")["id"].clone();
    // Auch das frühere Vormerken (`text_veroeffentlichung_setzen`) zieht sie nicht zurück.
    for (befehl, args) in [
        ("text_website_setzen", json!({ "id": start, "ort": "beitrag" })),
        ("text_website_setzen", json!({ "id": start, "startseite": false })),
        ("text_veroeffentlichung_setzen", json!({ "id": start, "veroeffentlicht": false })),
        ("text_loeschen", json!({ "id": start })),
    ] {
        let a = s.befehl(&mut b, befehl, args.clone()).await;
        assert_eq!((a.status, a.json["details"]["grund"].as_str()), (StatusCode::CONFLICT, Some("startseite")), "{args}: {}", a.text);
    }
    let k = s.ok(&mut b, "text_lesen", json!({ "id": start })).await;
    assert_eq!((&k["ort"], &k["startseite"]), (&json!("seite"), &json!(true)), "die Startseite ist unverändert: {k}");
    assert_eq!(s.ok(&mut b, "text_website_setzen", json!({ "id": id, "startseite": true })).await["startseite"], true);
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!(seite(&w, "/")["id"], id.as_str());
    assert!(w["seiten"].as_array().unwrap().iter().any(|x| x["id"] == start && x["slug"] != "/" && x["startseite"] == false), "{w}");
    s.ok(&mut b, "text_loeschen", json!({ "id": start })).await;

    // Liegt die Blogseite im Papierkorb, hat die Website keinen Blog; zurückgeholt ist er wieder da.
    let blog = seite(&w, "/blog")["id"].clone();
    assert_eq!(w["blog"]["seiteId"], blog);
    s.ok(&mut b, "text_loeschen", json!({ "id": blog })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website("/blog").await.status, StatusCode::NOT_FOUND);
    s.ok(&mut b, "text_wiederherstellen", json!({ "id": blog })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website("/blog").await.status, StatusCode::OK);
}

/// Das frühere Vormerken (`text_veroeffentlichung_setzen`) setzt den Wunsch über dieselben
/// Prüfungen wie `text_website_setzen`: Eine Seite, die es zurückzieht, wechselt den Adressraum und
/// bekommt dort eine freie Adresse, statt an der eines anderen Texts zu scheitern; scheitert das
/// Vormerken, bleibt auch der Wunsch.
#[tokio::test]
async fn frueheres_vormerken_prueft_wie_der_wunsch() {
    let (s, mut b) = eingerichtet().await;
    let seite = s.ok(&mut b, "text_anlegen", json!({ "titel": "Notizen" })).await["id"].clone();
    assert_eq!(s.ok(&mut b, "text_website_setzen", json!({ "id": seite, "ort": "seite" })).await["slug"], "notizen");
    let anderer = s.ok(&mut b, "text_anlegen", json!({ "titel": "Notizen" })).await;
    assert_eq!((&anderer["slug"], &anderer["ort"]), (&json!("notizen"), &json!("hier")), "{anderer}");
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": seite, "veroeffentlicht": false })).await;
    assert_eq!((&k["ort"], &k["slug"], &k["veroeffentlicht"]), (&json!("hier"), &json!("notizen-2"), &json!(false)), "{k}");

    // Vormerken macht aus einem Text, der hier bleibt, einen Beitrag; eine Seite bleibt Seite.
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": anderer["id"], "veroeffentlicht": true })).await;
    assert_eq!((&k["ort"], &k["websiteOrt"], &k["veroeffentlicht"]), (&json!("beitrag"), &json!("beitrag"), &json!(true)), "{k}");
    // Eine Revision, die es nicht gibt: 404, und der Text bleibt, wo er war.
    let dritter = s.ok(&mut b, "text_anlegen", json!({ "titel": "Dritter" })).await["id"].clone();
    let a = s.befehl(&mut b, "text_veroeffentlichung_setzen", json!({ "id": dritter, "veroeffentlicht": true, "revision": 99 })).await;
    assert_eq!(a.status, StatusCode::NOT_FOUND, "{}", a.text);
    let k = s.ok(&mut b, "text_lesen", json!({ "id": dritter })).await;
    assert_eq!((&k["ort"], &k["websiteAenderung"]), (&json!("hier"), &Value::Null), "kein halber Wunsch: {k}");
}

#[tokio::test]
async fn gestaltung_blog_und_grunddaten() {
    let (s, mut b) = eingerichtet().await;
    assert_eq!(s.befehl(&mut b, "website_theme_setzen", json!({ "theme": "barock" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(s.ok(&mut b, "website_theme_setzen", json!({ "theme": "fluss" })).await, json!({ "theme": "fluss" }));
    assert_eq!(s.befehl(&mut b, "website_farben_setzen", json!({ "schema": "neon" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    let a = s.befehl(&mut b, "website_farben_setzen", json!({ "schema": "eigen", "eigene": { "hintergrund": "red;}body{x" } })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY);
    let f = s.ok(&mut b, "website_farben_setzen", json!({ "schema": "eigen", "eigene": { "hintergrund": "#FAFAF0", "akzent": "#aa3300" } })).await;
    // Was fehlt, kommt aus dem bisherigen Schema (ab 0.14.0 „klar“).
    assert_eq!(f, json!({ "schema": "eigen", "eigene": { "hintergrund": "#fafaf0", "text": "#24343a", "akzent": "#aa3300" } }));

    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich")["id"].clone();
    assert_eq!(s.ok(&mut b, "website_blog_setzen", json!({ "seiteId": ueber, "layout": "raster" })).await, json!({ "seiteId": ueber, "layout": "raster" }));
    // Ab Etappe 4b nur Liste oder Karten (`raster`).
    for falsch in ["chaos", "magazin", "index"] {
        assert_eq!(s.befehl(&mut b, "website_blog_setzen", json!({ "layout": falsch })).await.status, StatusCode::UNPROCESSABLE_ENTITY, "{falsch}");
    }
    assert_eq!(s.befehl(&mut b, "website_blog_setzen", json!({ "seiteId": uuid::Uuid::new_v4() })).await.status, StatusCode::NOT_FOUND);
    // Nur das Layout ändern lässt die Blogseite stehen; `null` heißt „kein Blog“.
    assert_eq!(s.ok(&mut b, "website_blog_setzen", json!({ "layout": "liste" })).await["seiteId"], ueber);
    assert!(s.ok(&mut b, "website_blog_setzen", json!({ "seiteId": null })).await["seiteId"].is_null());

    let g = s.ok(&mut b, "website_grunddaten_setzen", json!({ "name": "Kim Beispiel", "sprache": "en", "adresse": "http://beispiel.example.org/" })).await;
    assert_eq!(g, json!({ "name": "Kim Beispiel", "sprache": "en", "adresse": "beispiel.example.org", "beschreibung": "Texte über Stadtklima und Hitze." }));
    assert_eq!(s.befehl(&mut b, "website_grunddaten_setzen", json!({ "sprache": "la" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Alles steht in den Änderungen und wirkt erst mit der Veröffentlichung.
    let v = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    let arten: Vec<&str> = v["aenderungen"].as_array().unwrap().iter().map(|a| a["art"].as_str().unwrap()).collect();
    for art in ["theme", "farben", "blog", "einstellungen"] { assert!(arten.contains(&art), "{art} fehlt in {arten:?}"); }
    let vorher = s.website("/").await.text;
    assert!(vorher.contains("<html lang=\"de\">") && vorher.contains("/theme/sentimental-"), "die erste Veröffentlichung der Einrichtung (ab 0.14.0 „Sentimental“)");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let nachher = s.website("/").await.text;
    assert!(nachher.contains("<html lang=\"en\">") && nachher.contains("/theme/fluss-"), "{nachher}");
    // Eigene Farben stehen in der Stildatei der Website, nie in der Seite (SICHERHEIT 6.3).
    let farben = s.website(statisch::verweis(&nachher, "/theme/website-").expect("Stil der Website")).await.text;
    assert!(farben.contains("--farbe-hintergrund:#fafaf0") && farben.contains("--farbe-akzent:#aa3300"), "{farben}");
    assert!(!nachher.contains("<style") && !nachher.contains("#aa3300"));
    // Ohne Konten gibt es keine Anmeldung mehr, also auch keinen Link dorthin.
    assert!(nachher.contains("Kim Beispiel") && !nachher.contains("/admin/anmelden") && !nachher.contains("Sign in"), "{nachher}");
}

// ------------------------------------------------------------ Einrichtung und Veröffentlichung

/// Vor der ersten Veröffentlichung (die Einrichtung legt sie sofort an) gibt es keine erzeugte
/// Website: Die Vorschau sagt es an jeder Adresse. Die Werkstatt zeigt unter `/` keine Website,
/// sie führt zur Oberfläche; einen Assistenten unter `/setup` gibt es nicht mehr.
#[tokio::test]
async fn vor_der_ersten_veroeffentlichung_gibt_es_keine_website() {
    let s = gemeinsam::starten().await;
    for pfad in ["/", "/irgendwas", "/blog/", "/feed.xml", "/robots.txt"] {
        let a = s.vorschau_get(pfad).await;
        assert_eq!(a.status, StatusCode::NOT_FOUND, "{pfad}");
        assert!(a.text.contains("Es gibt noch keine erzeugte Website"), "{pfad}: {}", a.text);
        assert!(!a.koepfe.contains_key(header::LOCATION), "{pfad}");
    }
    let a = s.get(&Browser::default(), "/").await;
    assert_eq!((a.status, a.koepfe.get(header::LOCATION).and_then(|v| v.to_str().ok())), (StatusCode::FOUND, Some("/admin/")));
    for pfad in ["/blog", "/robots.txt", "/feed.xml", "/favicon.png", "/medien/x"] {
        assert_eq!(s.get(&Browser::default(), pfad).await.status, StatusCode::NOT_FOUND, "{pfad}");
    }
    let a = s.get(&Browser::default(), "/api/gibt-es-nicht").await;
    assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::NOT_FOUND, Some("nicht_gefunden")));
}

#[tokio::test]
async fn einrichtung_legt_seiten_an_und_ist_sofort_erreichbar() {
    let (s, mut b) = eingerichtet().await;
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!(w["name"], "Alex Beispiel");
    assert_eq!(w["adresse"], "beispiel.example.org");
    // Ab 0.14.0 startet eine neue Website mit „Sentimental“ im Farbschema „klar“.
    assert_eq!(w["theme"], "sentimental");
    assert_eq!(w["farben"]["schema"], "klar");
    assert_eq!(w["zugriff"], "oeffentlich");
    assert_eq!(w["nummer"], 1);
    assert!(w["veroeffentlicht"].is_string());
    let slugs: Vec<&str> = w["seiten"].as_array().unwrap().iter().map(|x| x["slug"].as_str().unwrap()).collect();
    assert_eq!(slugs, ["/", "/blog", "/ueber-mich", "/kontakt"]);
    let start = s.ok(&mut b, "text_lesen", json!({ "id": seite(&w, "/")["id"] })).await;
    let arten: Vec<&str> = start["bloecke"].as_array().unwrap().iter().map(|x| x["art"].as_str().unwrap()).collect();
    // Ab Etappe 3 aus den Seitenvorlagen (`website::vorlagen`), mit einem Aufruf zum Kontakt.
    assert_eq!(arten, ["aufmacher", "ueberschrift", "absatz", "absatz", "textliste", "aufruf"], "{start}");
    // Der Editor bekommt Startseite, Über mich, Kontakt und Projekt in der Sprache der Website.
    let v = s.ok(&mut b, "website_vorlagen_lesen", json!({})).await;
    let kennungen: Vec<&str> = v["vorlagen"].as_array().unwrap().iter().map(|x| x["kennung"].as_str().unwrap()).collect();
    assert_eq!(kennungen, ["startseite", "ueber", "team", "angebot", "projekt", "kontakt"], "{v}");
    assert_eq!((v["vorlagen"][4]["titel"].as_str(), v["vorlagen"][0]["bloecke"][0]["daten"]["titel"].as_str()), (Some("Projekt"), Some("Alex Beispiel")), "{v}");
    // Ab 1.0.0 aus den Abschnitten des Baukastens; die ersten Seiten bleiben ohne erfundene Stimmen.
    let arten_von = |v: &Value| v["bloecke"].as_array().unwrap().iter().map(|x| x["art"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert!(arten_von(&v["vorlagen"][0]).contains(&"stimmen".to_string()) && arten_von(&v["vorlagen"][3]).contains(&"angebote".to_string()) && arten_von(&v["vorlagen"][2]).contains(&"personen".to_string()), "{v}");
    assert!(!arten_von(&start).contains(&"stimmen".to_string()), "{start}");
    assert_eq!(start["bloecke"][0]["daten"]["gestaltung"], json!({ "hintergrund": "sanft", "abstand": "gross", "ausrichtung": "mitte" }), "{start}");
    let kontakt = s.ok(&mut b, "text_lesen", json!({ "id": seite(&w, "/kontakt")["id"] })).await;
    assert_eq!((kontakt["bloecke"][0]["art"].as_str(), &kontakt["bloecke"][1]["daten"]["kontakt"]), (Some("ueberschrift"), &json!(true)), "{kontakt}");
    let menue: Vec<&str> = w["aufbau"]["menue"].as_array().unwrap().iter().map(|e| e["titel"].as_str().unwrap()).collect();
    assert_eq!(menue, ["Blog", "Über mich", "Kontakt", "Suche"], "{}", w["aufbau"]);
    assert_eq!(w["blog"]["seiteId"], seite(&w, "/blog")["id"]);
    // Der Entwurf entspricht der ersten Veröffentlichung.
    let v = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    assert_eq!(v["aenderungen"], json!([]), "{v}");
    assert_eq!(veroeffentlichungen(&s).await, 1);

    let start = s.website("/").await;
    assert_eq!(start.status, StatusCode::OK);
    let h = &start.text;
    assert!(h.starts_with("<!doctype html>"));
    assert!(h.contains("<html lang=\"de\">"));
    assert!(h.contains("<title>Alex Beispiel</title>"));
    assert!(h.contains("<meta name=\"description\" content=\"Texte über Stadtklima und Hitze.\">"));
    assert!(h.contains("<meta property=\"og:title\" content=\"Alex Beispiel\">"));
    assert!(h.contains("<link rel=\"canonical\" href=\"https://beispiel.example.org/\">"));
    assert!(h.contains("<h1 class=\"titel-gross\">Alex Beispiel</h1>"));
    assert!(h.contains("Noch keine Texte veröffentlicht."));
    assert!(h.contains("<a class=\"knopf\" href=\"/blog/\">Zu den Texten</a>"));
    assert!(h.contains("<a class=\"knopf\" href=\"/kontakt/\">Zum Kontakt</a>"), "{h}");
    assert!(h.contains("<nav class=\"hauptnavigation\" aria-label=\"Hauptnavigation\">"));
    assert!(h.contains("<li><a href=\"/blog/\">Blog</a></li>") && !h.contains("aria-current=\"page\">Startseite</a>"), "die Startseite steht nicht im Menü");
    // Die Website kennt keine Verwaltung (keine Anmeldung, kein Link zur Werkstatt).
    assert!(!h.contains("/admin") && !h.contains("class=\"anmelden\""), "{h}");
    assert!(h.contains("<a class=\"sprung\" href=\"#inhalt\">"));
    assert!(!h.contains("<script"), "keine Skripte auf dieser Website");
    // Die Richtlinie steht in der Seite (für Hoster ohne `.htaccess`) und kommt als Kopf.
    assert!(h.contains("<meta http-equiv=\"Content-Security-Policy\" content=\"default-src &#39;none&#39;;"), "{h}");
    let csp = start.koepfe[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
    assert!(csp.starts_with("default-src 'none'") && !csp.contains("unsafe-inline") && csp.contains("style-src 'self';"), "{csp}");

    for pfad in ["/blog", "/ueber-mich", "/kontakt"] {
        let a = s.website(pfad).await;
        assert_eq!(a.status, StatusCode::OK, "{pfad}");
        assert!(a.text.contains(" · Alex Beispiel</title>"));
    }
    // Kontaktseite ohne Formular, das nichts senden kann.
    assert!(!s.website("/kontakt").await.text.contains("<form"));
    // Jede Seite ist ein Ordner: ohne Schrägstrich am Ende geht es dorthin (wie `mod_dir`).
    let a = s.vorschau_get("/blog").await;
    assert_eq!(a.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(a.koepfe[header::LOCATION], "/blog/");
}

#[tokio::test]
async fn einrichtung_in_anderer_sprache() {
    let s = gemeinsam::starten().await;
    publisher::website::grundeinstellungen(&s.z, "Kim Beispiel", "fr", None, None, true).await.unwrap();
    let h = s.website("/").await.text;
    assert!(h.contains("<html lang=\"fr\">") && h.contains("/a-propos/") && !h.contains(">Accueil</a></li>"), "{h}");
    assert!(!h.contains("Connexion") && !h.contains("/admin/anmelden"), "keine Anmeldung mehr: {h}");
    assert!(publisher::website::grundeinstellungen(&s.z, " ", "de", None, None, true).await.is_err());
}

#[tokio::test]
async fn einrichtung_laesst_sich_wiederholen() {
    // Scheitert ein späterer Schritt der Einrichtung, versucht man es erneut, vielleicht mit
    // anderen Angaben: Die unberührten Vorlagen werden ersetzt, nicht verdoppelt.
    let s = gemeinsam::starten().await;
    publisher::website::grundeinstellungen(&s.z, "Kim Beispiel", "en", None, None, true).await.unwrap();
    publisher::website::grundeinstellungen(&s.z, "Alex Beispiel", "de", Some("beispiel.example.org"), None, true).await.unwrap();
    let seiten: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM texte WHERE ort = 'seite'").fetch_one(&s.z.db).await.unwrap();
    assert_eq!(seiten, 4);
    let h = s.website("/").await.text;
    assert!(h.contains("<html lang=\"de\">") && h.contains("<h1 class=\"titel-gross\">Alex Beispiel</h1>") && !h.contains("Kim Beispiel"), "{h}");
    assert_eq!(s.website("/ueber-mich").await.status, StatusCode::OK);
    assert_eq!(s.website("/about").await.status, StatusCode::NOT_FOUND);

    // Bearbeitete Seiten überstehen einen weiteren Aufruf.
    let mut b = Browser::default();
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    s.seite_aendern(&mut b, json!({ "id": ueber["id"], "titel": "Über uns" })).await;
    publisher::website::grundeinstellungen(&s.z, "Alex Beispiel", "de", None, None, true).await.unwrap();
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!(w["seiten"].as_array().unwrap().len(), 4);
    assert_eq!(seite(&w, "/ueber-mich")["titel"], "Über uns");
    assert_eq!(w["nummer"], 3, "jeder Aufruf veröffentlicht");
}

#[tokio::test]
async fn entwuerfe_bleiben_privat_bis_zur_veroeffentlichung() {
    let (s, mut b) = eingerichtet().await;
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    s.seite_aendern(&mut b, json!({ "id": ueber["id"], "bloecke": [{ "id": "x", "art": "text", "daten": { "titel": "Über mich", "text": "ENTWURF-GEHEIM-1" } }] })).await;
    let neu = s.seite_anlegen(&mut b, json!({ "titel": "Projekte", "bloecke": [{ "art": "text", "daten": { "text": "ENTWURF-GEHEIM-2" } }] })).await;
    s.ok(&mut b, "text_loeschen", json!({ "id": seite(&w, "/kontakt")["id"] })).await;

    // Öffentlich unverändert: alter Text, neue Seite unbekannt, gelöschte Seite noch da.
    let a = s.website("/ueber-mich").await;
    assert!(!a.text.contains("ENTWURF-GEHEIM-1") && a.text.contains("Hier stelle ich mich bald"));
    assert_eq!(s.website("/projekte").await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.website("/kontakt").await.status, StatusCode::OK);
    assert!(!s.website("/").await.text.contains("Projekte"));
    assert_eq!(Ausgabe::lesen(&s).await.wo(b"ENTWURF-GEHEIM"), None, "kein Entwurf in der erzeugten Website");
    // Die veröffentlichte Fassung in der Werkstatt ebenso.
    let vf = s.ok(&mut b, "website_lesen", json!({ "fassung": "veroeffentlicht" })).await;
    assert!(!vf.to_string().contains("ENTWURF-GEHEIM"));
    assert_eq!(vf["texte"], json!([]));

    let v = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    // Seiten stehen wie alle Texte in der Liste dessen, was „Veröffentlichen“ täte.
    let aenderung = |id: &Value| v["texte"].as_array().unwrap().iter().find(|x| x["textId"] == *id).map(|x| x["aenderung"].clone());
    assert_eq!(aenderung(&ueber["id"]), Some(json!("revision")), "{v}");
    assert_eq!(aenderung(&neu["id"]), Some(json!("neu")), "{v}");
    // Eine Seite im Papierkorb geht, wie jeder Text dort, mit der nächsten Veröffentlichung.
    assert_eq!(aenderung(&seite(&w, "/kontakt")["id"]), None, "{v}");
    assert!(v["aenderungen"].as_array().unwrap().iter().any(|x| x["art"] == "seite_geloescht" && x["titel"] == "Kontakt"), "{v}");
    assert_eq!(v["zuletzt"], w["veroeffentlicht"]);

    let r = s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(r["nummer"], 2);
    assert_eq!(r["aenderungen"], json!([]));
    assert_eq!(r["bericht"]["seiten"], 4);
    assert!(s.website("/ueber-mich").await.text.contains("ENTWURF-GEHEIM-1"));
    assert!(s.website("/projekte").await.text.contains("ENTWURF-GEHEIM-2"));
    assert_eq!(s.website("/kontakt").await.status, StatusCode::NOT_FOUND);

    // Spätere Änderungen sickern nicht durch, bis wieder veröffentlicht wird.
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let p = seite(&w, "/projekte").clone();
    s.seite_aendern(&mut b, json!({ "id": p["id"], "titel": "Projekte", "bloecke": [{ "art": "text", "daten": { "text": "ENTWURF-GEHEIM-3" } }] })).await;
    let a = s.website("/projekte").await;
    assert!(a.text.contains("ENTWURF-GEHEIM-2") && !a.text.contains("ENTWURF-GEHEIM-3"));
    // Die Einrichtung veröffentlicht ohne Befehl; hier kam genau eine Veröffentlichung dazu.
    assert_eq!(veroeffentlichungen(&s).await, 2);
    assert_eq!(gemeinsam::protokoll(&s, "website_veroeffentlichen").await, vec![erfolgreich(None)]);
}

#[tokio::test]
async fn veroeffentlichungen_sind_unveraenderlich() {
    let (s, _) = eingerichtet().await;
    let r = sqlx::query("UPDATE veroeffentlichungen SET inhalt = '{}' WHERE nummer = 1").execute(&s.z.db).await;
    assert!(r.is_err(), "Inhalt einer Veröffentlichung darf sich nicht ändern");
    let r = sqlx::query("UPDATE veroeffentlichungen SET erstellt = '2020-01-01T00:00:00.000000Z' WHERE nummer = 1").execute(&s.z.db).await;
    assert!(r.is_err(), "auch ihr Zeitpunkt nicht");
}

#[tokio::test]
async fn fehlende_medien_verhindern_die_veroeffentlichung_nicht() {
    let (s, mut b) = eingerichtet().await;
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    // Ein Bild, das es beim Einsetzen gab und das danach verschwindet (ab 0.2.0 lässt sich eine
    // unbekannte Kennung nicht mehr eintragen).
    let medium = gemeinsam::medium_roh(&s, "Portrait.jpg", "image/jpeg").await;
    s.seite_aendern(&mut b, json!({ "id": ueber["id"], "bloecke": [
        { "art": "text_bild", "daten": { "titel": "Über mich", "text": "Hallo", "bild": "Portrait.jpg", "bildId": medium } },
        { "art": "abbildung", "daten": { "bild": "Nur_ein_Name.png", "text": "Unterschrift" } }
    ] })).await;
    sqlx::query("DELETE FROM medien WHERE id = $1").bind(medium).execute(&s.z.db).await.unwrap();
    let r = s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let warnungen = r["bericht"]["warnungen"].as_array().unwrap();
    assert!(warnungen.iter().any(|x| x.as_str().unwrap().contains("nicht verfügbar")), "{r}");
    assert!(warnungen.iter().any(|x| x.as_str().unwrap().contains("Nur_ein_Name.png")), "{r}");
    // Wie in Texten (Etappe 2a): ohne Bild steht der Text da, ohne Platzhalter.
    let h = s.website("/ueber-mich").await.text;
    assert!(!h.contains("/medien/") && !h.contains("bild-platz") && h.contains("<p>Hallo</p>") && h.contains("<p>Unterschrift</p>"), "{h}");
}

// ------------------------------------------------------------ Texte, Feed, Sitemap

#[tokio::test]
async fn texte_kommen_aus_der_veroeffentlichung() {
    let (s, mut b) = eingerichtet().await;
    let texte = json!([
        text("Hitze in der Stadt", "hitze-in-der-stadt", "Stadtklima", "Nacht & Hitze", "2026-10-30T08:00:00Z"),
        text("Grüne Höfe", "gruene-hoefe", "Stadtgrün", "Nacht & Hitze", "2026-10-31T08:00:00Z")
    ]);
    veroeffentlichung_mit(&s, &mut b, texte, json!({})).await;

    let a = s.website("/beitraege/hitze-in-der-stadt").await;
    assert_eq!(a.status, StatusCode::OK);
    let h = &a.text;
    assert!(h.contains("<h1 class=\"titel-gross\">Hitze in der Stadt</h1>"));
    assert!(h.contains("Von Kim Beispiel") && h.contains("<time datetime=\"2026-10-30T08:00:00Z\">30. Oktober 2026</time>"), "{h}");
    assert!(h.contains("href=\"/kategorie/stadtklima/\"") && !h.contains("/tag/") && !h.contains("Nacht &amp; Hitze"), "Schlagworte alter Stände zeigt die Website nicht: {h}");
    assert!(h.contains("<p>Erster Absatz von Hitze in der Stadt.</p>") && h.contains("<h2 id=\"g-") && h.contains(">Messnetz</h2>"), "Überschriften tragen Sprungmarken: {h}");
    assert!(h.contains("<meta property=\"og:type\" content=\"article\">"));
    assert!(h.contains("<meta property=\"article:published_time\" content=\"2026-10-30T08:00:00Z\">"));

    // Start zeigt die neuesten zuerst, der Blog alle.
    let start = s.website("/").await.text;
    let (i1, i2) = (start.find("Grüne Höfe").unwrap(), start.find("Hitze in der Stadt").unwrap());
    assert!(i1 < i2);
    assert!(s.website("/blog").await.text.contains("/beitraege/gruene-hoefe/"));

    let k = s.website("/kategorie/stadtgruen").await;
    assert_eq!(k.status, StatusCode::OK);
    assert!(k.text.contains("Grüne Höfe") && !k.text.contains("Hitze in der Stadt"));
    assert_eq!(s.website("/tag/nacht-hitze").await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.website("/kategorie/gibt-es-nicht").await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.website("/beitraege/entwurf").await.status, StatusCode::NOT_FOUND);

    let f = s.website("/feed.xml").await;
    assert_eq!(f.status, StatusCode::OK);
    assert!(f.text.starts_with("<?xml") && f.text.contains("<feed xmlns=\"http://www.w3.org/2005/Atom\" xml:lang=\"de\">"));
    assert!(f.text.contains("<link rel=\"alternate\" type=\"text/html\" href=\"https://beispiel.example.org/beitraege/gruene-hoefe/\"/>"), "{}", f.text);
    assert!(f.text.contains("<author><name>Kim Beispiel</name></author>") && f.text.contains("<category term=\"Stadtgrün\"/>") && !f.text.contains("Nacht &amp; Hitze"));
    assert_eq!(f.text.matches("<entry>").count(), 2);

    let m = s.website("/sitemap.xml").await;
    assert_eq!(m.koepfe[header::CONTENT_TYPE], "application/xml; charset=utf-8");
    for loc in ["https://beispiel.example.org/", "https://beispiel.example.org/blog/", "https://beispiel.example.org/kontakt/", "https://beispiel.example.org/beitraege/hitze-in-der-stadt/"] {
        assert!(m.text.contains(&format!("<loc>{loc}</loc>")), "{loc} fehlt");
    }
    let r = s.website("/robots.txt").await.text;
    assert!(r.contains("Allow: /\n") && r.contains("Sitemap: https://beispiel.example.org/sitemap.xml"), "{r}");
    assert!(!r.contains("/admin") && !r.contains("/api"), "keine Verwaltung, die robots.txt verraten könnte: {r}");

    // Die veröffentlichte Fassung nennt ihre Texte.
    let vf = s.ok(&mut b, "website_lesen", json!({ "fassung": "veroeffentlicht" })).await;
    assert_eq!(vf["texte"].as_array().unwrap().len(), 2);
    // Ohne Texte im Bereich Inhalte meldet der nächste Stand „zurückgenommen“.
    let v = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    let t = v["aenderungen"].as_array().unwrap().iter().find(|x| x["art"] == "texte").expect("texte");
    assert_eq!(t["texte"].as_array().unwrap().len(), 2);
    assert_eq!(t["texte"][0]["aenderung"], "zurueckgenommen");
}

#[tokio::test]
async fn unbekannte_adressen_und_schnittstelle() {
    let (s, _) = eingerichtet().await;
    let a = s.website("/gibt-es-nicht").await;
    assert_eq!(a.status, StatusCode::NOT_FOUND);
    assert!(a.text.contains("Seite nicht gefunden") && a.text.contains("/theme/sentimental-") && a.text.contains("href=\"/\">Zur Startseite</a>"));
    assert!(a.text.contains("<meta name=\"robots\" content=\"noindex\">"));
    let a = s.get(&Browser::default(), "/api/gibt-es-nicht").await;
    assert_eq!(a.status, StatusCode::NOT_FOUND);
    assert_eq!(a.json["code"], "nicht_gefunden");
    for pfad in ["/beitraege/../admin", "/.htaccess", "/publisher/stand.json", "/theme/../index.html", "//beispiel.example/"] {
        let a = s.vorschau_get(pfad).await;
        assert_eq!(a.status, StatusCode::NOT_FOUND, "{pfad}");
    }

    // Themes und ihre Grundlage: auf der Website als Datei mit Prüfsumme, nur die des Themes.
    let h = s.website("/").await.text;
    let css = s.website(statisch::verweis(&h, "/theme/sentimental-").expect("Stil des Themes")).await;
    assert_eq!(css.status, StatusCode::OK);
    assert_eq!(css.koepfe[header::CONTENT_TYPE], "text/css; charset=utf-8");
    assert!(css.text.contains(".theme-sentimental"));
    assert!(s.website(statisch::verweis(&h, "/theme/basis-").unwrap()).await.text.contains("--farbe-hintergrund"));
    assert_eq!(s.website("/theme/sentimental.css").await.status, StatusCode::NOT_FOUND, "nur mit Prüfsumme");
    assert_eq!(Ausgabe::lesen(&s).await.web.keys().filter(|p| p.starts_with("theme/raster-")).count(), 0, "kein fremdes Theme");
    // Der Entwurf nennt die Dateien, die der Bau aus ihm nähme: bei gleichem Stand dieselben
    // Namen, ohne Prüfsumme und fremde Themes nichts.
    let e = s.entwurf("/").await.text;
    let im_entwurf = statisch::verweis(&e, "/_entwurf/theme/sentimental-").expect("Stil des Themes im Entwurf");
    assert_eq!(im_entwurf, format!("/_entwurf{}", statisch::verweis(&h, "/theme/sentimental-").unwrap()));
    let css = s.vorschau_get(im_entwurf).await;
    assert_eq!((css.status, css.koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, "text/css; charset=utf-8"));
    assert!(css.text.contains(".theme-sentimental"));
    for nicht in ["/_entwurf/theme/sentimental.css", "/_entwurf/theme/raster.css", "/_entwurf/theme/unbekannt.css"] {
        assert_eq!(s.vorschau_get(nicht).await.status, StatusCode::NOT_FOUND, "{nicht}");
    }
    assert_eq!(s.vorschau_get("/_entwurf/theme/schriften/..%2F..%2Fgeheim.woff2").await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn html_aus_daten_wird_maskiert() {
    let (s, mut b) = eingerichtet().await;
    let neu = s.seite_anlegen(&mut b, json!({
        "titel": "<script>alert('titel')</script>",
        "beschreibung": "\"><script>alert('meta')</script>",
        "slug": "/angriff",
        "bloecke": [
            { "art": "text", "daten": { "titel": "<img src=x onerror=alert(1)>", "text": "<script>alert('text')</script>" } },
            { "art": "aufruf", "daten": { "titel": "Los", "cta": "Klick", "link": "/kontakt" } },
            { "art": "kontakt", "daten": { "titel": "Kontakt", "email": "x@y.z\"><script>alert(1)</script>" } },
            { "art": "tabelle", "daten": { "zeilen": [["<b>Kopf</b>"], ["<i>Zelle</i>"]] } }
        ]
    })).await;
    assert_eq!(neu["slug"], "/angriff");
    // Ein Knopf mit `javascript:` kommt gar nicht erst in den Text.
    let t = s.ok(&mut b, "text_lesen", json!({ "id": neu["id"] })).await;
    let mut bloecke = t["bloecke"].clone();
    let knopf = bloecke.as_array_mut().unwrap().iter_mut().find(|x| x["art"] == "aufruf").unwrap();
    knopf["daten"]["link"] = json!("javascript:alert(1)");
    let x = s.befehl(&mut b, "text_speichern", json!({ "id": neu["id"], "revision": t["revision"], "bloecke": bloecke })).await;
    assert_eq!((x.status, x.json["details"]["art"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("aufruf")), "{}", x.text);
    s.ok(&mut b, "website_grunddaten_setzen", json!({ "name": "Alex <script>alert('name')</script>" })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let a = s.website("/angriff").await;
    assert_eq!(a.status, StatusCode::OK);
    let h = &a.text;
    assert!(!h.contains("<script"), "{h}");
    assert!(!h.contains("<img src=x"));
    assert!(!h.contains("javascript:"));
    assert!(!h.contains("<b>Kopf</b>"));
    assert!(h.contains("&lt;script&gt;alert(&#39;titel&#39;)&lt;/script&gt;"));
    assert!(h.contains("content=\"&quot;&gt;&lt;script&gt;alert(&#39;meta&#39;)&lt;/script&gt;\""));
    assert!(h.contains("&lt;img src=x onerror=alert(1)&gt;"));
    assert!(h.contains("Alex &lt;script&gt;"));
}

// ------------------------------------------------------------ Schutz und Zugriff

/// Eine geschützte Seite geht ab 1.0.0 nur verschlüsselt hinaus (docs/UMBAU.md, E12): ohne
/// Passwort gar nicht, mit Passwort als Tresor, den nur das Passwort öffnet. Ein neues Passwort
/// bringt ein neues Salz und einen neuen Schlüssel; das alte öffnet nichts mehr.
#[tokio::test]
async fn geschuetzte_seite_nur_verschluesselt() {
    let (s, mut b) = eingerichtet().await;
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    let id = ueber["id"].as_str().unwrap().to_string();
    // Schutz aus einer früheren Fassung, noch ohne Schlüssel (`neu_setzen`): Veröffentlichen wird
    // verweigert, nichts geht im Klartext hinaus.
    sqlx::query("UPDATE texte SET website_schutz = 'neu_setzen' WHERE id = $1").bind(uuid::Uuid::parse_str(&id).unwrap()).execute(&s.z.db).await.unwrap();
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!(seite(&w, "/ueber-mich")["schutz"], json!({ "aktiv": true, "gesetzt": false, "neuSetzen": true }));
    let staende = "SELECT COUNT(*) FROM veroeffentlichungen";
    let vorher: i64 = sqlx::query_scalar(staende).fetch_one(&s.z.db).await.unwrap();
    let ordner = publisher::statik::lage(&s.z).await.unwrap().ordner;
    let a = s.befehl(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(a.status, StatusCode::CONFLICT, "{}", a.text);
    assert!(a.text.contains("Über mich") && a.text.contains("passwort_neu_setzen"), "{}", a.text);
    let nachher: i64 = sqlx::query_scalar(staende).fetch_one(&s.z.db).await.unwrap();
    assert_eq!((nachher, publisher::statik::lage(&s.z).await.unwrap().ordner), (vorher, ordner), "kein Stand und kein Bau ohne Passwort");

    let r = s.seite_aendern(&mut b, json!({ "id": id, "schutz": { "aktiv": true, "passwort": "seminar-2026" }, "bloecke": [{ "art": "text", "daten": { "titel": "Reader", "text": "GESCHUETZTER-INHALT" } }] })).await;
    assert_eq!(r["schutz"], json!({ "aktiv": true, "gesetzt": true, "neuSetzen": false }));
    assert!(!r.to_string().contains("seminar-2026") && !r.to_string().contains("\"hash\""), "weder Passwort noch Markierung an der Oberfläche: {r}");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let vf = s.ok(&mut b, "website_lesen", json!({ "fassung": "veroeffentlicht" })).await;
    assert!(!vf.to_string().contains("seminar-2026") && !vf.to_string().contains("\"hash\""));
    let p = protokoll_text(&s).await;
    assert!(!p.is_empty() && !p.contains("seminar-2026"), "kein Passwort im Protokoll: {p}");

    let aus = Ausgabe::lesen(&s).await;
    let html = aus.muss("/ueber-mich");
    assert!(html.contains("Diese Seite ist passwortgeschützt.") && html.contains("<form class=\"schutz-form entschluesseln\">"), "{html}");
    assert!(html.contains("<meta name=\"robots\" content=\"noindex"), "{html}");
    assert_eq!(aus.wo_ueberall(b"GESCHUETZTER-INHALT"), None, "der Inhalt steht nirgends im Klartext");
    assert_eq!(aus.wo_ueberall(b"seminar-2026"), None, "das Passwort steht nirgends");
    assert!(!aus.text("sitemap.xml").unwrap().contains("/ueber-mich"));
    for falsch in ["falsch", "", "Seminar-2026", "seminar-2026\n"] {
        assert!(aus.oeffnen("/ueber-mich", falsch).is_none(), "{falsch:?}");
    }
    assert!(aus.oeffnen("/ueber-mich", "seminar-2026").expect("das Passwort öffnet").html.contains("GESCHUETZTER-INHALT"));

    // Die Vorschau liefert dieselbe Seite aus, nur lesend: Ein Passwort lässt sich dort nicht
    // schicken, und die Werkstatt selbst zeigt keine Website mehr.
    let a = s.website("/ueber-mich").await;
    assert_eq!(a.status, StatusCode::OK);
    assert!(statisch::verschluesselt(&a.text) && !a.text.contains("GESCHUETZTER-INHALT"));
    let r = Request::post("/ueber-mich/").header(header::CONTENT_TYPE, "application/x-www-form-urlencoded").body(Body::from("passwort=seminar-2026")).unwrap();
    let a = s.vorschau_anfrage(r).await;
    assert!(a.status.is_client_error() && a.set_cookie.is_empty() && !a.text.contains("GESCHUETZTER-INHALT"), "{}", a.status);
    assert_eq!(s.get(&Browser::default(), "/ueber-mich").await.status, StatusCode::NOT_FOUND);

    // Ein neues Passwort: neues Salz, neuer Schlüssel; das alte öffnet nichts mehr.
    let salz = |h: &str| { let i = h.find("data-salz=\"").unwrap() + 11; h[i..i + h[i..].find('"').unwrap()].to_string() };
    s.seite_aendern(&mut b, json!({ "id": id, "schutz": { "aktiv": true, "passwort": "neues-passwort" } })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let neu = Ausgabe::lesen(&s).await;
    assert_ne!(salz(&neu.muss("/ueber-mich")), salz(&html));
    assert!(neu.oeffnen("/ueber-mich", "seminar-2026").is_none());
    assert!(neu.oeffnen("/ueber-mich", "neues-passwort").expect("das neue Passwort öffnet").html.contains("GESCHUETZTER-INHALT"));
}

/// Passwort für die ganze Website (E13): wirkt sofort, ohne Veröffentlichung, weil die Website
/// sofort neu entsteht, mit `.htpasswd` neben dem Web-Ordner und einer `robots.txt`, die alles
/// sperrt. Hochladen lässt sie sich erst, wenn der Webspace den Pfad für `AuthUserFile` kennt
/// (Phase 3). (Den Wartungsmodus, der früher darüber lag, gibt es nicht mehr.)
#[tokio::test]
async fn passwort_fuer_die_ganze_website() {
    let (s, mut b) = eingerichtet().await;
    for zugriff in ["wartung", "vorschau", "geheim"] {
        let a = s.befehl(&mut b, "website_zugriff_setzen", json!({ "zugriff": zugriff })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{zugriff}: {}", a.text);
    }
    let a = s.befehl(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort" })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "ohne Passwort kein Passwortschutz");
    let offen = Ausgabe::lesen(&s).await;
    assert!(!offen.publisher.contains_key(".htpasswd") && offen.text("robots.txt").unwrap().contains("Allow: /\n"));
    let r = s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "nur-fuer-uns" })).await;
    assert_eq!(r["zugriff"], "passwort");
    assert_eq!(r["zugriffPasswort"], true);

    assert_eq!(veroeffentlichungen(&s).await, 1, "ohne neue Veröffentlichung");
    let zu = Ausgabe::lesen(&s).await;
    assert!(String::from_utf8_lossy(&zu.publisher[".htpasswd"]).starts_with("gast:$2"), "bcrypt mit dem Namen gast");
    assert_eq!(zu.text("robots.txt").unwrap(), "User-agent: *\nDisallow: /\n");
    assert_eq!(zu.wo_ueberall(b"nur-fuer-uns"), None, "das Passwort steht nirgends");
    assert_eq!(zu.text("index.html"), offen.text("index.html"), "die Seiten bleiben dieselben, den Schutz leistet der Webspace");
    assert!(publisher::statik::lage(&s.z).await.unwrap().nicht_hochladbar.is_some());

    // Wieder öffentlich; das Passwort bleibt für später gespeichert.
    let r = s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "oeffentlich" })).await;
    assert_eq!(r["zugriffPasswort"], true);
    let wieder = Ausgabe::lesen(&s).await;
    assert!(!wieder.publisher.contains_key(".htpasswd") && wieder.text("robots.txt") == offen.text("robots.txt"));
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort" })).await;
    assert!(Ausgabe::lesen(&s).await.publisher.contains_key(".htpasswd"));

    // Ins Protokoll kommt jeder Versuch, das Passwort nie.
    let p = gemeinsam::protokoll(&s, "website_zugriff_setzen").await;
    let ungueltig = fehlgeschlagen(None, "ungueltig");
    assert_eq!(p, vec![ungueltig.clone(), ungueltig.clone(), ungueltig.clone(), ungueltig, erfolgreich(None), erfolgreich(None), erfolgreich(None)]);
    assert!(!protokoll_text(&s).await.contains("nur-fuer-uns"));
}

// ------------------------------------------------------------ Medien

/// Die Website trägt nur Bilder, die die Veröffentlichung als Bild nennt und eine Seite oder ein
/// Text zeigt: Was kein Bild ist, was sie nicht nennt, was nichts zeigt und was nur geschützte
/// Seiten zeigen, steht nicht im Klartext darin. Das Aufräumen der Ablage lässt nur, was die
/// aktuelle Veröffentlichung als Bild nennt.
#[tokio::test]
async fn medien_nur_aus_der_veroeffentlichung() {
    let (s, mut b) = eingerichtet().await;
    let ablage = s.z.konfig.daten.join("oeffentlich");
    // Der Bau prüft jede Datei der Ablage gegen ihre Prüfsumme.
    let sha = |b: &[u8]| hex::encode(<sha2::Sha256 as sha2::Digest>::digest(b));
    let enthalten = sha(b"PNG-Bild");
    let fremd = sha(b"nicht veroeffentlicht");
    let html = sha(b"<html>");
    let geschuetzt = sha(b"PNG-Reader");
    let unbenutzt = sha(b"PNG-unbenutzt");
    // „Über mich“ geschützt; ein Bild nur dieser Seite gibt es höchstens verschlüsselt.
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let ueber = seite(&w, "/ueber-mich").clone();
    s.seite_aendern(&mut b, json!({ "id": ueber["id"], "schutz": { "aktiv": true, "passwort": "seminar-2026" } })).await;
    let ueber_id: uuid::Uuid = ueber["id"].as_str().unwrap().parse().unwrap();
    // Die Ablage erst nach dem Veröffentlichen füllen: Veröffentlichen räumt sie auf.
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    std::fs::create_dir_all(&ablage).unwrap();
    std::fs::write(ablage.join(&enthalten), b"PNG-Bild").unwrap();
    std::fs::write(ablage.join(&fremd), b"nicht veroeffentlicht").unwrap();
    std::fs::write(ablage.join(&html), b"<html>").unwrap();
    std::fs::write(ablage.join(&geschuetzt), b"PNG-Reader").unwrap();
    std::fs::write(ablage.join(&unbenutzt), b"PNG-unbenutzt").unwrap();
    // Ein Text zeigt die Karte; ein Bild, das weder Seite noch Text zeigt, geht nicht hinaus.
    let karte = uuid::Uuid::new_v4();
    let mut t = text("Karte", "karte", "Stadtklima", "messnetz", "2026-10-01T08:00:00Z");
    t["medien"] = json!([karte]);
    let medien = json!({
        karte.to_string(): { "sha256": enthalten, "typ": "image/png", "name": "Karte.png" },
        uuid::Uuid::new_v4().to_string(): { "sha256": unbenutzt, "typ": "image/png", "name": "Unbenutzt.png" },
        uuid::Uuid::new_v4().to_string(): { "sha256": html, "typ": "text/html", "name": "Reader.html" },
        uuid::Uuid::new_v4().to_string(): { "sha256": geschuetzt, "typ": "image/png", "name": "Reader.png", "nur_geschuetzt": [ueber_id] }
    });
    stand_einsetzen(&s, json!([t]), medien).await;

    let aus = Ausgabe::lesen(&s).await;
    let a = s.website(&format!("/medien/{enthalten}.png")).await;
    assert_eq!(a.status, StatusCode::OK);
    assert_eq!(a.koepfe[header::CONTENT_TYPE], "image/png");
    assert_eq!(a.text.as_bytes(), b"PNG-Bild");
    let bilder: Vec<&String> = aus.web.keys().filter(|p| p.starts_with("medien/")).collect();
    assert_eq!(bilder, [&format!("medien/{enthalten}.png")], "nur das öffentliche Bild");
    assert_eq!(aus.wo_ueberall(b"nicht veroeffentlicht"), None);
    assert_eq!(aus.wo_ueberall(b"PNG-Reader"), None);
    assert_eq!(aus.wo(b"<html>").filter(|p| p.starts_with("medien/")), None);
    for sha in [&fremd, &html, &geschuetzt, &unbenutzt] {
        assert!(!aus.web.keys().any(|p| p.contains(sha.as_str())), "{sha}");
    }
    // Das Aufräumen lässt nur, was die aktuelle Veröffentlichung als Bild nennt.
    publisher::website::aufraeumen(&s.z).await.unwrap();
    let mut da: Vec<String> = std::fs::read_dir(&ablage).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    da.sort();
    let mut bleibt = vec![enthalten, geschuetzt, unbenutzt];
    bleibt.sort();
    assert_eq!(da, bleibt);
}

// ------------------------------------------------------------ Ende zu Ende mit Inhalten und Medien

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89\0\0\0\rIDATx\xdac\x10\xe8\xd8\xf0\x1f\0\x04<\x02H\xd0\xd9\xa9\x01\0\0\0\0IEND\xaeB`\x82";

/// Ein Bild in die Bibliothek, wie aus der Oberfläche (mit `X-Publisher-Api`).
async fn bild_hochladen(s: &Testserver, name: &str) -> String {
    let grenze = "----publisher-website-test";
    let mut k: Vec<u8> = format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: image/png\r\n\r\n").into_bytes();
    k.extend_from_slice(PNG);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    let r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

/// Das Blogbild gehört zur Vormerkung des Texts (ab 0.8.3, SI-3). (Die Ausgabe als PDF, DOCX und
/// HTML gibt es in der Werkstatt nicht mehr.)
#[tokio::test]
async fn blogbild_gehoert_zur_vormerkung() {
    let (s, mut alex) = eingerichtet().await;
    let bild = bild_hochladen(&s, "Karte.png").await;
    let t = s.ok(&mut alex, "text_anlegen", json!({
        "titel": "Kühle Höfe",
        "bloecke": [
            { "art": "absatz", "text": "Schatten und 22 °C." },
            { "art": "abbildung", "text": "", "daten": { "medien": bild } }
        ]
    })).await;
    let id = t["id"].clone();
    let t = s.ok(&mut alex, "text_speichern", json!({ "id": id, "revision": t["revision"], "bloecke": [{ "art": "absatz", "text": "Text ohne eingebettetes Bild." }] })).await;
    let k = s.ok(&mut alex, "text_vorschaubild_setzen", json!({ "id": id, "medium": bild })).await;
    assert_eq!(k["vorschaubild"], bild);
    assert_eq!(k["revision"], t["revision"]);
    assert_eq!(k["veroeffentlicht"], false);
    // Ab 0.9.0 geht das Vormerken direkt von der aktuellen Revision, ohne interne Freigabe.
    let k = s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true })).await;
    assert!(k["status"].get("intern").is_none() && k["status"].get("internFreigegebeneRevision").is_none(), "{k}");
    assert_eq!(k["status"]["websiteRevision"], t["revision"]);
    let slug = k["slug"].as_str().unwrap();
    let pfad = format!("/beitraege/{slug}");
    assert_eq!(s.website(&pfad).await.status, StatusCode::NOT_FOUND);
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let stand = letzter_stand(&s).await;
    assert_eq!(stand["texte"][0]["vorschaubild"], bild);
    assert!(stand["medien"].get(&bild).is_some());
    assert_eq!(s.website(&pfad).await.status, StatusCode::OK);
    // Entfernen wirkt erst mit der nächsten Vormerkung.
    let blogbild_geaendert = |a: &Value| a["aenderungen"].as_array().unwrap().iter().any(|x| x["art"] == "texte" && x["texte"].as_array().unwrap().iter().any(|y| y["aenderung"] == "vorschaubild"));
    s.ok(&mut alex, "text_vorschaubild_setzen", json!({ "id": id, "medium": null })).await;
    assert!(!blogbild_geaendert(&s.ok(&mut alex, "website_veroeffentlichung", json!({})).await));
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true, "revision": t["revision"] })).await;
    assert!(blogbild_geaendert(&s.ok(&mut alex, "website_veroeffentlichung", json!({})).await));
}

/// Die Gliederung (docs/TEXTE.md) gilt sofort im Entwurf und geht wie das Titelbild erst mit
/// „Veröffentlichen“ online.
#[tokio::test]
async fn gliederung_geht_mit_veroeffentlichen() {
    let (s, mut alex) = eingerichtet().await;
    let t = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Messnetz", "bloecke": [
        { "art": "ueberschrift", "text": "Aufbau", "daten": { "ebene": 2 } }, { "art": "absatz", "text": "Zwölf Sensoren." },
        { "art": "ueberschrift", "text": "Ergebnisse", "daten": { "ebene": 2 } }, { "art": "absatz", "text": "Warme Nächte." }
    ] })).await;
    let id = t["id"].clone();
    let k = s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true })).await;
    assert_eq!(k["gliederung"], Value::Null, "Vorgabe: keine Gliederung");
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let pfad = format!("/beitraege/{}", k["slug"].as_str().unwrap());
    assert!(!s.website(&pfad).await.text.contains("class=\"gliederung\""));
    let f = s.befehl(&mut alex, "text_gliederung_setzen", json!({ "id": id, "gliederung": "rechts" })).await;
    assert_eq!((f.status, f.json["code"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("ungueltig")), "{}", f.text);
    let k = s.ok(&mut alex, "text_gliederung_setzen", json!({ "id": id, "gliederung": "links" })).await;
    assert_eq!((k["gliederung"].clone(), k["websiteGliederung"].clone(), k["websiteAenderung"].clone()), (json!("links"), Value::Null, json!("revision")), "{k}");
    assert!(s.entwurf(&pfad).await.text.contains("<nav class=\"gliederung\" data-ort=\"links\""), "der Entwurf zeigt sie sofort");
    assert!(!s.website(&pfad).await.text.contains("class=\"gliederung\""), "die Website erst nach „Veröffentlichen“");
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true })).await;
    let a = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert!(a["aenderungen"].as_array().unwrap().iter().any(|x| x["art"] == "texte" && x["texte"][0]["aenderung"] == "gliederung"), "{a}");
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let h = s.website(&pfad).await.text;
    assert!(h.contains("<nav class=\"gliederung\" data-ort=\"links\"") && h.contains("<a href=\"#g-") && h.contains("<h2 id=\"g-"), "{h}");
    assert_eq!(letzter_stand(&s).await["texte"][0]["gliederung"], "links");
    let k = s.ok(&mut alex, "text_gliederung_setzen", json!({ "id": id, "gliederung": null })).await;
    assert_eq!((k["gliederung"].clone(), k["websiteGliederung"].clone(), k["websiteAenderung"].clone()), (Value::Null, json!("links"), json!("revision")), "{k}");
}

#[tokio::test]
async fn veroeffentlichter_text_mit_bild_von_ende_zu_ende() {
    let (s, mut alex) = eingerichtet().await;

    // Ein Text mit Bild, vorgemerkt für die Website.
    let medium = bild_hochladen(&s, "Messstation.png").await;
    let original: String = sqlx::query_scalar("SELECT sha256 FROM medien WHERE id = $1").bind(uuid::Uuid::parse_str(&medium).unwrap()).fetch_one(&s.z.db).await.unwrap();
    s.ok(&mut alex, "bibliothek_angaben_setzen", json!({ "id": medium, "beschreibung": "Messstation \"Markt\" am Abend" })).await;
    let kat = s.ok(&mut alex, "kategorie_anlegen", json!({ "name": "Stadtklima" })).await;
    let t = s.ok(&mut alex, "text_anlegen", json!({
        "titel": "Nächte in der Stadt",
        "beschreibung": "Warum die Innenstadt nachts warm bleibt.",
        "kategorien": [kat["id"]],
        "bloecke": [
            { "art": "absatz", "text": "Erster Absatz über Wärmeinseln." },
            { "art": "abbildung", "text": "Die Station am Marktplatz.", "daten": { "medien": medium } },
            { "art": "liste", "text": "Temperatur" }, { "art": "liste", "text": "Feuchte" }
        ]
    })).await;
    let id = t["id"].as_str().unwrap().to_string();
    let slug = t["slug"].as_str().unwrap().to_string();
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true })).await;
    // Ein Entwurf bleibt privat.
    let entwurf = s.ok(&mut alex, "text_anlegen", json!({ "titel": "Noch geheim", "bloecke": [{ "art": "absatz", "text": "ENTWURF-TEXT" }] })).await;

    // Noch nicht auf der Website: erst die Veröffentlichung der Website nimmt den Text auf.
    assert_eq!(s.website(&format!("/beitraege/{slug}")).await.status, StatusCode::NOT_FOUND);
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    let texte = v["aenderungen"].as_array().unwrap().iter().find(|a| a["art"] == "texte").expect("texte");
    assert_eq!(texte["texte"], json!([{ "textId": id, "titel": "Nächte in der Stadt", "aenderung": "neu" }]));

    let r = s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(r["bericht"]["texte"], 1);
    assert_eq!(r["bericht"]["medien"], 1);
    assert_eq!(r["bericht"]["warnungen"], json!([]), "{r}");
    assert_eq!(letzter_stand(&s).await["texte"][0]["id"], id.as_str());
    assert_eq!(gemeinsam::protokoll(&s, "website_veroeffentlichen").await, vec![erfolgreich(None)]);
    // Auf die Website geht die Datei ohne Metadaten unter der Prüfsumme ihrer Bytes; dieses PNG
    // trägt keine, bleibt also Byte für Byte das Original (ab 1.0.0, docs/SICHERHEIT.md 10).
    let sha = letzter_stand(&s).await["medien"][medium.as_str()]["sha256"].as_str().expect("Kopie im Stand").to_string();
    assert_eq!(sha, original);

    let a = s.website(&format!("/beitraege/{slug}")).await;
    assert_eq!(a.status, StatusCode::OK);
    let h = &a.text;
    assert!(h.contains("<h1 class=\"titel-gross\">Nächte in der Stadt</h1>"));
    // Ohne Konten trägt ein neuer Text keine Autorzeile.
    assert!(!h.contains("class=\"autor\""), "{h}");
    assert!(h.contains("href=\"/kategorie/stadtklima/\">Stadtklima</a>"), "{h}");
    // Das Bild als Datei mit Prüfsumme und Breite im Namen.
    let bildadresse = statisch::verweis(h, &format!("/medien/{sha}")).expect("das Bild in der Seite").to_string();
    assert!(bildadresse.ends_with(".png") && h.contains(" alt=\"Messstation &quot;Markt&quot; am Abend\""), "{h}");
    assert!(h.contains("<figcaption>Die Station am Marktplatz.</figcaption>"));
    assert!(h.contains("<ul>\n<li>Temperatur</li>\n<li>Feuchte</li>\n</ul>"));
    assert!(h.contains(&format!("<meta property=\"og:image\" content=\"https://beispiel.example.org{bildadresse}\">")), "{h}");
    let start = s.website("/").await.text;
    assert!(start.contains(&format!("/beitraege/{slug}/")) && !start.contains("Noch geheim"));
    assert_eq!(s.website(&format!("/beitraege/{}", entwurf["slug"].as_str().unwrap())).await.status, StatusCode::NOT_FOUND);
    assert!(s.website("/kategorie/stadtklima").await.text.contains("Nächte in der Stadt"));
    assert!(s.website("/feed.xml").await.text.contains(&format!("https://beispiel.example.org/medien/{sha}")));

    // Das Bild kommt aus der öffentlichen Ablage, als Bild.
    let bild = s.website(&bildadresse).await;
    assert_eq!(bild.status, StatusCode::OK);
    assert_eq!(bild.koepfe[header::CONTENT_TYPE], "image/png");
    assert!(!bild.koepfe.contains_key(header::CONTENT_DISPOSITION));
    assert_eq!(bild.text, String::from_utf8_lossy(&publisher::medien::metadaten::fuer_die_website("image/png", PNG).unwrap().daten));

    // Eine neue Revision bleibt unsichtbar, bis sie vorgemerkt (ab 0.3.0, docs/TEXTE.md) und die
    // Website veröffentlicht ist.
    let t = s.ok(&mut alex, "text_lesen", json!({ "id": id })).await;
    let neu = s.ok(&mut alex, "text_speichern", json!({ "id": id, "revision": t["revision"], "bloecke": [{ "art": "absatz", "text": "NEUE-REVISION ohne Bild." }] })).await;
    let a = s.website(&format!("/beitraege/{slug}")).await;
    assert!(!a.text.contains("NEUE-REVISION") && a.text.contains("Erster Absatz über Wärmeinseln."));
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    assert!(v["aenderungen"].as_array().unwrap().iter().all(|a| a["art"] != "texte"), "nur gespeichert, nicht vorgemerkt: {v}");
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": true, "revision": neu["revision"] })).await;
    let v = s.ok(&mut alex, "website_veroeffentlichung", json!({})).await;
    let texte = v["aenderungen"].as_array().unwrap().iter().find(|a| a["art"] == "texte").expect("texte");
    assert_eq!(texte["texte"][0]["aenderung"], "revision");
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert!(s.website(&format!("/beitraege/{slug}")).await.text.contains("NEUE-REVISION"));
    // Das Bild verwendet die neue Fassung nicht mehr; es gehört nicht mehr zur Website.
    assert_eq!(s.website(&bildadresse).await.status, StatusCode::NOT_FOUND);

    // Zurückgenommen: weg mit der nächsten Veröffentlichung.
    s.ok(&mut alex, "text_veroeffentlichung_setzen", json!({ "id": id, "veroeffentlicht": false })).await;
    assert_eq!(s.website(&format!("/beitraege/{slug}")).await.status, StatusCode::OK);
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website(&format!("/beitraege/{slug}")).await.status, StatusCode::NOT_FOUND);
    assert!(!s.website("/feed.xml").await.text.contains("Nächte in der Stadt"));
}

// ------------------------------------------------------------ Hinweis im Fuß, Favicon

#[tokio::test]
async fn hinweis_publisher_im_fuss_wirkt_sofort() {
    let (s, mut b) = eingerichtet().await;
    let h = s.website("/").await.text;
    assert!(h.contains("<a class=\"publisher-hinweis\" href=\"https://slowautomatics.com\" target=\"_blank\" rel=\"noopener noreferrer\" aria-label=\"Publisher by SlowAutomatics (öffnet in neuem Tab)\">"), "{h}");
    assert!(h.contains("<span>Publisher by SlowAutomatics</span>"));
    assert_eq!(s.ok(&mut b, "website_lesen", json!({})).await["publisherHinweis"], true);
    // Ohne neue Veröffentlichung abgeschaltet und wieder an.
    assert_eq!(s.ok(&mut b, "website_optionen_setzen", json!({ "publisherHinweis": false })).await, json!({ "publisherHinweis": false, "wartung": false, "wartungText": "" }));
    assert!(!s.website("/").await.text.contains("publisher-hinweis"));
    assert!(!s.website("/gibt-es-nicht").await.text.contains("publisher-hinweis"));
    assert_eq!(s.ok(&mut b, "website_lesen", json!({})).await["publisherHinweis"], false);
    assert_eq!(s.ok(&mut b, "website_lesen", json!({ "fassung": "veroeffentlicht" })).await["publisherHinweis"], false);
    assert_eq!(s.ok(&mut b, "website_veroeffentlichung", json!({})).await["aenderungen"], json!([]), "keine unveröffentlichte Änderung");
    s.ok(&mut b, "website_optionen_setzen", json!({ "publisherHinweis": true })).await;
    assert!(s.website("/").await.text.contains("publisher-hinweis"));
    assert_eq!(s.ok(&mut b, "website_optionen_setzen", json!({})).await, json!({ "publisherHinweis": true, "wartung": false, "wartungText": "" }));
    assert_eq!(s.befehl(&mut b, "website_optionen_setzen", json!({ "publisherHinweis": "ja" })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        gemeinsam::protokoll(&s, "website_optionen_setzen").await,
        vec![erfolgreich(None), erfolgreich(None), erfolgreich(None), fehlgeschlagen(None, "ungueltig")]
    );
}

/// Ein Bild als PNG: dunkler Kreis auf durchsichtigem Grund.
fn png_bild(breite: u32, hoehe: u32) -> Vec<u8> {
    let (mx, my, r) = (breite as f32 / 2.0, hoehe as f32 / 2.0, breite.min(hoehe) as f32 * 0.4);
    let b = image::RgbaImage::from_fn(breite, hoehe, |x, y| {
        let (dx, dy) = (x as f32 - mx, y as f32 - my);
        if dx * dx + dy * dy < r * r { image::Rgba([30, 60, 120, 255]) } else { image::Rgba([0, 0, 0, 0]) }
    });
    let mut aus = Vec::new();
    b.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
    aus
}

/// Ein PNG-Chunk mit Prüfsumme.
fn png_chunk(art: &[u8; 4], inhalt: &[u8]) -> Vec<u8> {
    let mut aus = (inhalt.len() as u32).to_be_bytes().to_vec();
    aus.extend_from_slice(art);
    aus.extend_from_slice(inhalt);
    let mut crc = flate2::Crc::new();
    crc.update(art);
    crc.update(inhalt);
    aus.extend_from_slice(&crc.sum().to_be_bytes());
    aus
}

/// `roh` mit einem Chunk direkt hinter dem IHDR (Signatur 8 Bytes, IHDR 25 Bytes).
fn mit_chunk(roh: &[u8], art: &[u8; 4], inhalt: &[u8]) -> Vec<u8> {
    let mut aus = roh[..33].to_vec();
    aus.extend(png_chunk(art, inhalt));
    aus.extend_from_slice(&roh[33..]);
    aus
}

/// Lädt ein Favicon hoch; `api`: mit `X-Publisher-Api` wie aus der Oberfläche.
async fn favicon_hochladen(s: &Testserver, bild: &[u8], api: bool) -> gemeinsam::Antwort {
    let grenze = "----publisher-favicon-test";
    let mut k: Vec<u8> = Vec::new();
    k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"bild\"; filename=\"favicon.png\"\r\nContent-Type: image/png\r\n\r\n").as_bytes());
    k.extend_from_slice(bild);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    let mut r = Request::post("/api/website/favicon").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}"));
    if api { r = r.header("x-publisher-api", "1"); }
    s.anfrage(r.body(Body::from(k)).unwrap()).await
}

/// Das Favicon: eine quadratische PNG-Datei des Betreibers, auf der Website als `/favicon.png`
/// (sofort, ohne Veröffentlichung) und für die Oberfläche (`/api/website/favicon/favicon.png`),
/// Byte für Byte wie hochgeladen, nur ohne Metadaten. Publisher rechnet nichts daraus.
#[tokio::test]
async fn favicon_hochladen_ausliefern_und_entfernen() {
    let (s, mut b) = eingerichtet().await;
    for pfad in ["/favicon.png", "/favicon.ico"] {
        assert_eq!(s.website(pfad).await.status, StatusCode::NOT_FOUND, "{pfad}");
        assert_eq!(s.get(&Browser::default(), &format!("/api/website/favicon{pfad}")).await.status, StatusCode::NOT_FOUND, "{pfad}");
    }
    assert!(!s.website("/").await.text.contains("rel=\"icon\""));
    let leer = json!({ "gesetzt": false, "stand": null, "seite": null, "adresse": null });
    assert_eq!(s.ok(&mut b, "website_lesen", json!({})).await["favicon"], leer);

    // Mit einem Textchunk (Urheber), wie ihn Bildprogramme schreiben.
    let roh = png_bild(256, 256);
    let a = favicon_hochladen(&s, &mit_chunk(&roh, b"tEXt", b"Author\0Alex Beispiel"), true).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    assert_eq!(a.koepfe[header::CACHE_CONTROL], "private, no-store");
    let f = a.json.clone();
    let stand = f["stand"].as_str().unwrap().to_string();
    assert_eq!(stand.len(), 12);
    let adresse = format!("/api/website/favicon/favicon.png?v={stand}");
    assert_eq!(f, json!({ "gesetzt": true, "stand": stand, "seite": 256, "adresse": adresse }));
    assert_eq!(s.ok(&mut b, "website_lesen", json!({})).await["favicon"], f);
    // Der Upload steht als Anfrage im Protokoll (ohne Inhalt).
    assert_eq!(gemeinsam::protokoll(&s, "website_favicon").await, vec![erfolgreich(None)]);

    // Im Entwurf gleich, auf der Website mit der nächsten Veröffentlichung (ab Format 6 im Stand),
    // und dieselben Bytes für die Oberfläche: die hochgeladene Datei ohne den Textchunk.
    assert!(s.entwurf("/").await.text.contains("rel=\"icon\""));
    assert_eq!(s.website("/favicon.png").await.status, StatusCode::NOT_FOUND);
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(veroeffentlichungen(&s).await, 2);
    let png = "image/png".parse::<axum::http::HeaderValue>().unwrap();
    let r = s.website("/favicon.png").await;
    assert_eq!((r.status, &r.koepfe[header::CONTENT_TYPE]), (StatusCode::OK, &png));
    // `Antwort::text` ist für Bilder verlustbehaftet, deshalb die Bytes roh.
    assert_eq!(rohe_antwort(&s.vorschau, "/favicon.png").await, roh, "wie hochgeladen, nur ohne Metadaten");
    let r = s.get(&Browser::default(), &adresse).await;
    assert_eq!((r.status, &r.koepfe[header::CONTENT_TYPE]), (StatusCode::OK, &png));
    assert_eq!(r.koepfe[header::CACHE_CONTROL], "private, max-age=86400");
    assert_eq!(r.koepfe[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(rohe_antwort(&s.app, &adresse).await, roh);
    let r = s.anfrage(Request::get("/api/website/favicon/favicon.png").header(header::IF_NONE_MATCH, format!("\"{stand}\"")).body(Body::empty()).unwrap()).await;
    assert_eq!(r.status, StatusCode::NOT_MODIFIED);
    // Keine berechneten Größen und kein ICO mehr, auch nicht für die Oberfläche.
    for pfad in ["/favicon.ico", "/favicon-32.png", "/icon-192.png", "/icon-512.png", "/apple-touch-icon.png"] {
        assert_eq!(s.website(pfad).await.status, StatusCode::NOT_FOUND, "{pfad}");
        assert_eq!(s.get(&Browser::default(), &format!("/api/website/favicon{pfad}")).await.status, StatusCode::NOT_FOUND, "{pfad}");
    }
    assert_eq!(s.get(&Browser::default(), "/api/website/favicon/favicon.php").await.status, StatusCode::NOT_FOUND);

    // In jeder Seite verlinkt, als Icon und für Startbildschirme dieselbe Datei, auch mit Passwort
    // für die ganze Website.
    const LINKS: &str = "<link rel=\"icon\" type=\"image/png\" href=\"/favicon.png\">\n<link rel=\"apple-touch-icon\" href=\"/favicon.png\">\n";
    let h = s.website("/").await.text;
    assert!(h.contains(LINKS), "{h}");
    assert_eq!(h.matches("favicon").count(), 2, "{h}");
    assert!(s.website("/gibt-es-nicht").await.text.contains(LINKS));
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "nur-fuer-uns" })).await;
    assert!(s.website("/").await.text.contains(LINKS));
    assert_eq!(s.website("/favicon.png").await.status, StatusCode::OK);
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "oeffentlich" })).await;

    // Abgelehnt, mit einem Satz, was zu tun ist; das Favicon bleibt.
    let mut jpeg = Vec::new();
    image::RgbImage::from_pixel(256, 256, image::Rgb([30, 60, 120])).write_to(&mut std::io::Cursor::new(&mut jpeg), image::ImageFormat::Jpeg).unwrap();
    let php = mit_chunk(&png_bild(64, 64), b"iCCP", b"<?php system($_GET['c']); ?>\0\0x");
    for (bild, satz) in [(png_bild(300, 200), "300 × 200"), (png_bild(32, 32), "mindestens 48 × 48"), (jpeg, "PNG-Datei"), (php, "PHP")] {
        let a = favicon_hochladen(&s, &bild, true).await;
        assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("ungueltig")), "{satz}: {}", a.text);
        assert!(a.json["text"].as_str().unwrap().contains(satz), "{satz}: {}", a.text);
    }
    assert_eq!(s.ok(&mut b, "website_lesen", json!({})).await["favicon"], f, "unverändert");
    assert_eq!(rohe_antwort(&s.vorschau, "/favicon.png").await, roh);
    let gescheitert = fehlgeschlagen(None, "422");
    assert_eq!(gemeinsam::protokoll(&s, "website_favicon").await, vec![erfolgreich(None), gescheitert.clone(), gescheitert.clone(), gescheitert.clone(), gescheitert]);

    // Entfernen: für die Oberfläche gleich 404, auf der Website mit der nächsten Veröffentlichung
    // kein Verweis mehr; nochmal entfernen ist kein Fehler.
    let weg = s.ok(&mut b, "website_favicon_entfernen", json!({})).await;
    assert_eq!(weg, leer);
    assert_eq!(s.get(&Browser::default(), "/api/website/favicon/favicon.png").await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.website("/favicon.png").await.status, StatusCode::OK);
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website("/favicon.png").await.status, StatusCode::NOT_FOUND);
    assert!(!s.website("/").await.text.contains("rel=\"icon\""));
    s.ok(&mut b, "website_favicon_entfernen", json!({})).await;
    // Den Befehl zum Hintergrund gibt es nicht mehr.
    let a = s.befehl(&mut b, "website_favicon_hintergrund_setzen", json!({ "entfernen": false })).await;
    assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::NOT_FOUND, Some("unbekannt")), "{}", a.text);
}

/// Die Bytes einer Antwort von `router` (Bilder), die `200` sein muss.
async fn rohe_antwort(router: &axum::Router, pfad: &str) -> Vec<u8> {
    use http_body_util::BodyExt;
    use tower::ServiceExt;
    let r = router.clone().oneshot(Request::get(pfad).body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(r.status(), StatusCode::OK, "{pfad}");
    r.into_body().collect().await.unwrap().to_bytes().to_vec()
}

/// Ohne Konten und CSRF-Token: Hochladen und die Befehle des Favicons nur aus der eigenen
/// Oberfläche (`X-Publisher-Api`). Abgelehntes kommt nicht ins Protokoll; ein Upload mit dem Kopf
/// steht dort als Anfrage `website_favicon`, gescheitert mit dem HTTP-Status als Code.
#[tokio::test]
async fn favicon_nur_aus_der_eigenen_oberflaeche() {
    let (s, mut b) = eingerichtet().await;
    let a = favicon_hochladen(&s, &png_bild(64, 64), false).await;
    assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::FORBIDDEN, Some("verboten")), "{}", a.text);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM website_favicon").fetch_one(&s.z.db).await.unwrap();
    assert_eq!(n, 0);
    assert!(gemeinsam::protokoll(&s, "website_favicon").await.is_empty(), "abgelehnt, ohne Eintrag");

    // Kein Bild, falsches Format.
    assert_eq!(favicon_hochladen(&s, b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>", true).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = Request::post("/api/website/favicon").header(header::CONTENT_TYPE, "application/json").header("x-publisher-api", "1");
    assert_eq!(s.anfrage(r.body(Body::from("{}")).unwrap()).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    let gescheitert = fehlgeschlagen(None, "422");
    assert_eq!(gemeinsam::protokoll(&s, "website_favicon").await, vec![gescheitert.clone(), gescheitert]);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM website_favicon").fetch_one(&s.z.db).await.unwrap();
    assert_eq!(n, 0);

    // Entfernen: nur mit dem Kopf.
    assert_eq!(favicon_hochladen(&s, &png_bild(64, 64), true).await.status, StatusCode::OK);
    let a = befehl_ohne_kopf(&s, "website_favicon_entfernen", json!({})).await;
    assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::FORBIDDEN, Some("verboten")), "{}", a.text);
    assert!(gemeinsam::protokoll(&s, "website_favicon_entfernen").await.is_empty(), "lief nicht");
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    assert_eq!((w["favicon"]["gesetzt"].as_bool(), w["favicon"]["seite"].as_i64()), (Some(true), Some(64)), "nichts geändert");
    s.ok(&mut b, "website_favicon_entfernen", json!({})).await;
}

/// Ältere Stände bleiben lesbar: einer im Format von 0.1.3 (mit der KI-Angabe von damals und einer
/// Autorzeile) und mit Sprachfassungen, wie sie Stände bis Etappe 2b von docs/VEREINFACHUNG.md
/// trugen (`sprachen`, `beschreibungen`, `begriffe`, `fassungen`). Die Website zeigt nur, was es
/// noch gibt; von den Fassungen geht nichts hinaus.
#[tokio::test]
async fn alte_staende_bleiben_lesbar() {
    let (s, mut alex) = eingerichtet().await;
    s.ok(&mut alex, "website_veroeffentlichen", json!({})).await;
    let (nummer, inhalt): (i64, String) = sqlx::query_as("SELECT nummer, inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    let mut inhalt: Value = serde_json::from_str(&inhalt).unwrap();
    inhalt["format"] = json!(1);
    inhalt["website"]["sprachen"] = json!(["en"]);
    inhalt["website"]["beschreibungen"] = json!({ "en": "ALT-BESCHREIBUNG-EN" });
    inhalt["begriffe"] = json!({ "Stadtklima": { "en": "ALT-BEGRIFF-EN" } });
    for seite in inhalt["seiten"].as_array_mut().unwrap() {
        if seite["slug"] == "/ueber-mich" {
            seite["ki_kennzeichnung"] = json!("unterstuetzt");
            seite["fassungen"] = json!([{ "sprache": "en", "titel": "ALT-SEITE-EN", "beschreibung": "", "bloecke": [] }]);
        }
    }
    inhalt["texte"] = json!([{
        "id": uuid::Uuid::new_v4(), "titel": "Alter Text", "slug": "alter-text", "beschreibung": "", "autor": "Kim Beispiel", "sprache": "de",
        "kategorien": ["Stadtklima"], "tags": [], "revision": 2, "veroeffentlicht_am": "2026-10-01T08:00:00Z",
        "bloecke": [{ "id": "b1", "art": "absatz", "text": "ALT-INHALT" }], "medien": [], "ki_kennzeichnung": "unterstuetzt",
        "fassungen": [{ "sprache": "en", "titel": "ALT-TEXT-EN", "beschreibung": "", "bloecke": [{ "id": "b1", "art": "absatz", "text": "ALT-INHALT-EN" }], "medien": [] }]
    }]);
    sqlx::query("INSERT INTO veroeffentlichungen (nummer, inhalt) VALUES ($1, $2)").bind(nummer + 1).bind(inhalt.to_string()).execute(&s.z.db).await.unwrap();
    s.neu_bauen().await;
    // Die KI-Angabe alter Stände zeigt die Website ab 1.0.0 nicht mehr; lesbar bleiben sie.
    let h = s.website("/ueber-mich").await.text;
    assert!(h.contains("<html lang=\"de\">") && !h.contains("ki-kennzeichnung") && !h.contains("ki-label"), "{h}");
    assert!(!h.contains("sprachwahl"), "eine Sprache: kein Umschalter");
    let a = s.website("/beitraege/alter-text").await;
    assert_eq!(a.status, StatusCode::OK);
    assert!(a.text.contains("<article class=\"beitrag\" lang=\"de\">") && a.text.contains("ALT-INHALT") && !a.text.contains("ki-label") && !a.text.contains("sprachhinweis"), "{}", a.text);
    // Ältere Veröffentlichungen tragen noch eine Autorzeile; sie bleibt.
    assert!(a.text.contains("<span class=\"autor\">") && a.text.contains("Kim Beispiel"), "{}", a.text);
    let blog = s.website("/blog").await.text;
    assert!(blog.contains("Alter Text") && !blog.contains("data-ki="), "{blog}");
    assert!(s.website("/feed.xml").await.text.contains("ALT-INHALT"));
    assert_eq!(s.website("/en/").await.status, StatusCode::NOT_FOUND);
    let aus = Ausgabe::lesen(&s).await;
    for nie in ["ALT-BESCHREIBUNG-EN", "ALT-BEGRIFF-EN", "ALT-SEITE-EN", "ALT-TEXT-EN", "ALT-INHALT-EN"] {
        assert_eq!(aus.wo(nie.as_bytes()), None, "{nie}");
    }
    // Die Oberfläche liest den alten Stand.
    let v = s.ok(&mut alex, "website_lesen", json!({ "fassung": "veroeffentlicht" })).await;
    assert_eq!(seite(&v, "/ueber-mich")["titel"], "Über mich");
    assert!(seite(&v, "/ueber-mich").get("kiKennzeichnung").is_none() && seite(&v, "/ueber-mich").get("fassungen").is_none());
}
