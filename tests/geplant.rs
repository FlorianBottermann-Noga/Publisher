//! Geplante Beiträge (docs/UMBAU.md 12.4, Schritt 5, `website::geplant`): „Erscheint am“ beim
//! Vormerken eines Texts, der noch nie online war.
//!
//! Der Kanarienvogel: Ein Merkwort steht im Titel und im Text des geplanten Beitrags, im
//! Alternativtext und im Dateinamen eines Bilds nur dieses Beitrags und in einer Kategorie nur
//! seiner (ab Etappe 4b zeigt kein Menüpunkt mehr auf Texte). Vor dem Zeitpunkt steht das
//! Merkwort in keiner Datei der Ausgabe, in keiner gängigen Schreibweise (auch nicht in Feed,
//! Sitemap, Suchindex, `stand.json` und Kategorieseiten), und sein Bild fehlt. Mit
//! einer Bauzeit nach dem Zeitpunkt steht der Beitrag in Liste, Feed, Sitemap und Suche, und das
//! Bild ist da.

use crate::gemeinsam::{self, beispiel, statisch, Browser, Testserver};
use base64::Engine;
use publisher::statik;
use publisher::zeit::{Dauer, Zeitpunkt};
use serde_json::{json, Value};

/// Das Merkwort (Buchstaben und Ziffern: Es übersteht auch den Slug, klein geschrieben).
const MERKWORT: &str = "Zukunft5QW8Merkwort";

/// Schreibweisen, in denen das Merkwort durchsickern könnte (wie `statik_abnahme`).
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

/// Ein Zeitpunkt nach RFC 3339 mit dem Versatz +01:00 (wie aus einer Ortszeit in Mitteleuropa),
/// auf Sekunden.
fn mit_versatz(t: Zeitpunkt) -> String { format!("{}+01:00", (t + Dauer::stunden(1)).formatieren("%Y-%m-%dT%H:%M:%S")) }

/// Ein Zeitpunkt in `minuten` Minuten, auf Sekunden, wie ihn `mit_versatz` hinausschickt.
fn in_minuten(minuten: i64) -> Zeitpunkt { Zeitpunkt::rfc3339_lesen(&mit_versatz(Zeitpunkt::jetzt() + Dauer::minuten(minuten))).unwrap() }

fn id(v: &Value) -> String { v["id"].as_str().expect("id").to_string() }

async fn hochladen(s: &Testserver, b: &Browser, name: &str, inhalt: &[u8]) -> String {
    let a = beispiel::mehrteilig(s, b, "/api/medien", &[("datei", name, inhalt)]).await;
    assert_eq!(a.status, axum::http::StatusCode::OK, "{name}: {}", a.text);
    a.json[0]["id"].as_str().unwrap().to_string()
}

/// Die Prüfsumme der öffentlichen Kopie eines Bilds in der letzten Veröffentlichung.
async fn kopie(s: &Testserver, medium: &str) -> String {
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    let st: Value = serde_json::from_str(&inhalt).unwrap();
    st["medien"][medium]["sha256"].as_str().unwrap_or_else(|| panic!("{medium} nicht im Stand")).to_string()
}

/// Kein Merkwort in irgendeiner Datei der Ausgabe (Web-Ordner und `publisher/`) und in keinem
/// Pfad; das Bild mit der Prüfsumme `bild` fehlt.
fn ohne_merkwort(aus: &statisch::Ausgabe, bild: &str, wann: &str) {
    for nadel in schreibweisen(MERKWORT) {
        assert_eq!(aus.wo_ueberall(&nadel), None, "{wann}: Merkwort ({})", String::from_utf8_lossy(&nadel));
    }
    let klein = MERKWORT.to_lowercase();
    assert!(aus.web.keys().all(|p| !p.to_lowercase().contains(&klein)), "{wann}: {:?}", aus.web.keys().collect::<Vec<_>>());
    assert!(aus.web.keys().all(|p| !p.contains(bild)), "{wann}: Das Bild nur des geplanten Beitrags ist in der Ausgabe");
}

async fn status(s: &Testserver, b: &mut Browser, text: &str) -> Value { s.ok(b, "text_lesen", json!({ "id": text })).await["status"].clone() }

async fn protokoll_erschienen(s: &Testserver) -> Vec<Option<String>> {
    let arten: Vec<String> = sqlx::query_scalar("SELECT DISTINCT art FROM protokoll WHERE name = 'beitrag_erschienen'").fetch_all(&s.z.db).await.unwrap();
    assert!(arten.iter().all(|a| a == "automatisch"), "{arten:?}");
    gemeinsam::protokoll(s, "beitrag_erschienen").await.into_iter().map(|x| x.0).collect()
}

/// Ein veröffentlichter Text ohne Plan (Kategorie „Werkstatt“, ein Bild).
struct Grund {
    werkstatt: String,
    bild: String,
}

async fn grund(s: &Testserver, b: &mut Browser) -> Grund {
    let werkstatt = id(&s.ok(b, "kategorie_anlegen", json!({ "name": "Werkstatt" })).await);
    let bild = hochladen(s, b, "Werkbank.png", &beispiel::png(640, 400, [184, 121, 31], [43, 37, 32], 1)).await;
    let t = s.ok(b, "text_anlegen", json!({ "titel": "Alltag in der Werkstatt", "kategorien": [werkstatt], "bloecke": [
        { "id": "a1", "art": "absatz", "text": "Heute ging es um Leim und Geduld." },
        { "id": "a2", "art": "abbildung", "text": "", "daten": { "medien": bild, "alt": "Werkbank" } }
    ] })).await;
    s.ok(b, "text_veroeffentlichung_setzen", json!({ "id": id(&t), "veroeffentlicht": true })).await;
    Grund { werkstatt, bild }
}

/// Ein Text mit dem Merkwort (siehe oben), vorgemerkt mit „Erscheint am“ `am`.
struct Geplant {
    id: String,
    slug: String,
    bild: String,
}

async fn geplant_anlegen(s: &Testserver, b: &mut Browser, g: &Grund, am: Zeitpunkt) -> Geplant {
    let kategorie = id(&s.ok(b, "kategorie_anlegen", json!({ "name": format!("Plan {MERKWORT}") })).await);
    let bild = hochladen(s, b, &format!("{MERKWORT}.png"), &beispiel::png(600, 400, [40, 90, 160], [240, 235, 220], 2)).await;
    s.ok(b, "bibliothek_angaben_setzen", json!({ "id": bild, "beschreibung": format!("Bild {MERKWORT}") })).await;
    let t = s.ok(b, "text_anlegen", json!({ "titel": format!("Vorschau {MERKWORT}"), "beschreibung": format!("Bald: {MERKWORT}"),
        "kategorien": [g.werkstatt, kategorie], "bloecke": [
        { "id": "p1", "art": "absatz", "text": format!("Neuigkeit {MERKWORT} aus der Werkstatt.") },
        { "id": "p2", "art": "abbildung", "text": "", "daten": { "medien": bild, "alt": format!("Alt {MERKWORT}") } },
        { "id": "p3", "art": "abbildung", "text": "", "daten": { "medien": g.bild, "alt": "Werkbank" } }
    ] })).await;
    let text = id(&t);
    let k = s.ok(b, "text_veroeffentlichung_setzen", json!({ "id": text, "veroeffentlicht": true, "erscheintAm": mit_versatz(am) })).await;
    assert_eq!(k["status"]["website"], "geplant", "{k}");
    assert_eq!(k["status"]["erscheintAm"], json!(am), "{k}");
    assert_eq!(k["status"]["planbar"], true);
    assert_eq!(k["status"].get("erscheintRevision"), None, "noch in keiner Veröffentlichung");
    assert_eq!(k["veroeffentlichtAm"], json!(am), "Der Zeitpunkt ist sein Datum");
    Geplant { slug: k["slug"].as_str().unwrap().to_string(), id: text, bild }
}

#[tokio::test]
async fn kanarienvogel_vor_und_nach_dem_zeitpunkt() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    let g = grund(&s, &mut b).await;
    let am = in_minuten(2 * 24 * 60);
    let p = geplant_anlegen(&s, &mut b, &g, am).await;
    let v = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    let texte = v["aenderungen"].as_array().unwrap().iter().find(|a| a["art"] == "texte").expect("Texte");
    let neu = texte["texte"].as_array().unwrap().iter().find(|a| a["textId"] == json!(p.id) && a["aenderung"] == "neu").expect("neu");
    assert_eq!(neu["erscheintAm"], json!(am), "{neu}");
    assert_eq!(v["geplant"]["naechster"]["id"], json!(p.id), "{}", v["geplant"]);
    assert_eq!(v["geplant"]["naechster"]["inVeroeffentlichung"], false, "noch nicht veröffentlicht");

    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let bild = kopie(&s, &p.bild).await;
    let geteilt = kopie(&s, &g.bild).await;

    // Vor dem Zeitpunkt: nichts vom Beitrag in der Ausgabe.
    let aus = statisch::Ausgabe::lesen(&s).await;
    ohne_merkwort(&aus, &bild, "vor dem Zeitpunkt");
    for datei in ["feed.xml", "sitemap.xml", "suche.json"] {
        assert!(aus.web.contains_key(datei), "{datei} gehört zur Ausgabe");
    }
    assert!(aus.publisher.contains_key("stand.json"));
    assert!(aus.web.keys().any(|p| p.contains(&geteilt)), "Das geteilte Bild bleibt (der andere Text zeigt es)");
    assert!(aus.muss("/kategorie/werkstatt/").contains("Alltag in der Werkstatt"));
    assert!(aus.seite("/tag/holz/").is_none(), "ab Etappe 7 keine Schlagworte");
    assert!(aus.seite(&format!("/beitraege/{}/", p.slug)).is_none());
    assert_eq!(s.website(&format!("/beitraege/{}", p.slug)).await.status, axum::http::StatusCode::NOT_FOUND);
    let lage = statik::lage(&s.z).await.unwrap();
    assert!(!lage.veraltet, "{lage:?}");

    // Die Werkstatt weiß, dass er geplant ist; die Vorschau zeigt den Stand, wie er jetzt gebaut würde.
    let st = status(&s, &mut b, &p.id).await;
    assert_eq!((st["website"].as_str(), st.get("onlineRevision")), (Some("geplant"), Some(&Value::Null)), "{st}");
    assert_eq!(st["erscheintAm"], json!(am));
    assert_eq!(st["erscheintRevision"], st["websiteRevision"], "in der Veröffentlichung");
    let v = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    assert_eq!(v["geplant"]["naechster"]["inVeroeffentlichung"], true, "{}", v["geplant"]);
    let liste = s.ok(&mut b, "texte_liste", json!({ "bereich": "website" })).await;
    let eintrag = liste.as_array().unwrap().iter().find(|x| x["id"] == json!(p.id)).expect("in der Liste der Website-Beiträge");
    assert_eq!(eintrag["erscheintAm"], json!(am));
    let start = s.entwurf("/").await;
    assert!(!start.text.contains(MERKWORT), "Vorschau des Entwurfs");
    assert_eq!(s.entwurf(&format!("/beitraege/{}", p.slug)).await.status, axum::http::StatusCode::NOT_FOUND);
    let vorschau = s.ok(&mut b, "text_lesen", json!({ "id": p.id })).await;
    assert!(vorschau["titel"].as_str().unwrap().contains(MERKWORT), "Der Text selbst bleibt, wie er ist");
    assert!(protokoll_erschienen(&s).await.is_empty());

    // Nach dem Zeitpunkt (Bauzeit gesetzt): überall, wo Beiträge stehen.
    statik::bauen_zu(&s.z, am + Dauer::minuten(1)).await.unwrap().expect("gebaut");
    let aus = statisch::Ausgabe::lesen(&s).await;
    let titel = format!("Vorschau {MERKWORT}");
    let seite = aus.muss(&format!("/beitraege/{}/", p.slug));
    assert!(seite.contains(&format!("Neuigkeit {MERKWORT}")) && seite.contains(&format!("Alt {MERKWORT}")), "{seite}");
    assert!(aus.muss("/kategorie/werkstatt/").contains(&titel), "Liste");
    let klein = MERKWORT.to_lowercase();
    assert!(aus.seite(&format!("/kategorie/plan-{klein}/")).is_some_and(|h| h.contains(&titel)), "eigene Kategorie");
    assert!(aus.text("feed.xml").unwrap().contains(&titel), "Feed");
    assert!(aus.text("sitemap.xml").unwrap().contains(&format!("/beitraege/{}/", p.slug)), "Sitemap");
    assert!(aus.text("suche.json").unwrap().contains(&titel), "Suche");
    assert!(aus.muss("/blog/").contains(&titel), "Blog");
    assert!(aus.web.keys().any(|x| x.contains(&bild)), "Das Bild ist da");
    assert!(aus.publisher["stand.json"].windows(klein.len()).any(|w| w == klein.as_bytes()));
    assert_eq!(protokoll_erschienen(&s).await, [Some(p.id.clone())]);
}

#[tokio::test]
async fn faelligkeit_macht_die_ausgabe_veraltet_und_die_runde_baut_neu() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    let g = grund(&s, &mut b).await;
    let p = geplant_anlegen(&s, &mut b, &g, in_minuten(60)).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let vorher = statik::lage(&s.z).await.unwrap();
    assert!(!vorher.veraltet, "{vorher:?}");

    // Vor dem Zeitpunkt tut die Runde nichts.
    publisher::betrieb::hintergrund_runde(&s.z).await.unwrap();
    assert_eq!(statik::lage(&s.z).await.unwrap().ordner, vorher.ordner);
    assert!(protokoll_erschienen(&s).await.is_empty());

    // Die Zeit vergeht (der Zeitpunkt rückt in die Vergangenheit, wie nach einem Neustart).
    let war = Zeitpunkt::jetzt() - Dauer::minuten(1);
    sqlx::query("UPDATE texte SET veroeffentlicht_am = $2 WHERE id = $1").bind(uuid::Uuid::parse_str(&p.id).unwrap()).bind(war).execute(&s.z.db).await.unwrap();
    let lage = statik::lage(&s.z).await.unwrap();
    assert!(lage.veraltet, "fällig: {lage:?}");
    assert_eq!(status(&s, &mut b, &p.id).await["website"], "online", "Sein Zeitpunkt ist erreicht, die Veröffentlichung enthält ihn");

    publisher::betrieb::hintergrund_runde(&s.z).await.unwrap();
    let nachher = statik::lage(&s.z).await.unwrap();
    assert!(!nachher.veraltet && nachher.fehler.is_none(), "{nachher:?}");
    assert_ne!(nachher.ordner, vorher.ordner, "neu gebaut");
    let aus = statisch::Ausgabe::lesen(&s).await;
    let seite = aus.muss(&format!("/beitraege/{}/", p.slug));
    assert!(seite.contains(&format!("Neuigkeit {MERKWORT}")), "{seite}");
    assert!(seite.contains(&format!("datetime=\"{}\"", war.rfc3339_sekunden())), "sein Zeitpunkt ist sein Datum: {seite}");
    assert_eq!(protokoll_erschienen(&s).await, [Some(p.id.clone())]);

    // Einmal erschienen, ist er online: kein zweiter Eintrag, kein neuer Plan.
    publisher::betrieb::hintergrund_runde(&s.z).await.unwrap();
    assert_eq!(statik::lage(&s.z).await.unwrap().ordner, nachher.ordner);
    assert_eq!(protokoll_erschienen(&s).await.len(), 1);
    let st = status(&s, &mut b, &p.id).await;
    assert_eq!((st["website"].as_str(), st["planbar"].as_bool()), (Some("online"), Some(false)), "{st}");
    let a = s.befehl(&mut b, "text_veroeffentlichung_setzen", json!({ "id": p.id, "veroeffentlicht": true, "erscheintAm": mit_versatz(Zeitpunkt::jetzt() + Dauer::tage(3)) })).await;
    assert_eq!((a.status.as_u16(), a.json["code"].as_str()), (409, Some("konflikt")), "{}", a.text);
}

#[tokio::test]
async fn erscheint_am_wird_geprueft() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    let t = id(&s.ok(&mut b, "text_anlegen", json!({ "titel": "Noch nie online", "bloecke": [{ "art": "absatz", "text": "Eins." }] })).await);
    let abgelehnt = |a: gemeinsam::Antwort, wie: &str| {
        assert_eq!((a.status.as_u16(), a.json["code"].as_str(), a.json["details"]["feld"].as_str()), (422, Some("ungueltig"), Some("erscheintAm")), "{wie}: {}", a.text);
        a.json["text"].as_str().unwrap().to_string()
    };
    let mit = |erscheint: &str| json!({ "id": t, "veroeffentlicht": true, "erscheintAm": erscheint });
    let text = abgelehnt(s.befehl(&mut b, "text_veroeffentlichung_setzen", mit(&mit_versatz(Zeitpunkt::jetzt() - Dauer::stunden(1)))).await, "Vergangenheit");
    assert!(text.contains("Vergangenheit"), "{text}");
    let text = abgelehnt(s.befehl(&mut b, "text_veroeffentlichung_setzen", mit(&mit_versatz(Zeitpunkt::jetzt() + Dauer::tage(400)))).await, "mehr als ein Jahr");
    assert!(text.contains("ein Jahr"), "{text}");
    abgelehnt(s.befehl(&mut b, "text_veroeffentlichung_setzen", mit("morgen früh")).await, "kein Zeitpunkt");
    abgelehnt(s.befehl(&mut b, "text_veroeffentlichung_setzen", mit("2027-03-01T09:00:00")).await, "ohne Zeitzone");
    abgelehnt(s.befehl(&mut b, "text_veroeffentlichung_setzen", json!({ "id": t, "veroeffentlicht": false, "erscheintAm": mit_versatz(Zeitpunkt::jetzt() + Dauer::tage(1)) })).await, "beim Zurückziehen");
    let st = status(&s, &mut b, &t).await;
    assert_eq!(st["website"], "nicht_online", "abgelehnt ändert nichts: {st}");

    // Ein Jahr voraus geht.
    let am = in_minuten(365 * 24 * 60 - 5);
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", mit(&mit_versatz(am))).await;
    assert_eq!((k["status"]["website"].as_str(), &k["status"]["erscheintAm"]), (Some("geplant"), &json!(am)));

    // Ein Text, der schon online ist, behält sein Datum.
    let online = id(&s.ok(&mut b, "text_anlegen", json!({ "titel": "Schon online", "bloecke": [{ "art": "absatz", "text": "Zwei." }] })).await);
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": online, "veroeffentlicht": true })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let vorher = s.ok(&mut b, "text_lesen", json!({ "id": online })).await;
    assert_eq!(vorher["status"]["website"], "online");
    let a = s.befehl(&mut b, "text_veroeffentlichung_setzen", json!({ "id": online, "veroeffentlicht": true, "erscheintAm": mit_versatz(Zeitpunkt::jetzt() + Dauer::tage(1)) })).await;
    assert_eq!((a.status.as_u16(), a.json["code"].as_str()), (409, Some("konflikt")), "{}", a.text);
    assert!(a.json["text"].as_str().unwrap().contains("schon auf der Website"), "{}", a.text);
    let nachher = s.ok(&mut b, "text_lesen", json!({ "id": online })).await;
    assert_eq!(nachher["veroeffentlichtAm"], vorher["veroeffentlichtAm"]);
    // Leer heißt „sofort“ und ändert an einem Text ohne Plan nichts.
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": online, "veroeffentlicht": true, "erscheintAm": "" })).await;
    assert_eq!(k["veroeffentlichtAm"], vorher["veroeffentlichtAm"]);
}

#[tokio::test]
async fn vor_dem_zeitpunkt_aendern_und_zuruecknehmen() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    let g = grund(&s, &mut b).await;
    let p = geplant_anlegen(&s, &mut b, &g, in_minuten(2 * 24 * 60)).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let bild = kopie(&s, &p.bild).await;
    let seite = format!("/beitraege/{}/", p.slug);

    // Verschieben ohne neue Veröffentlichung: Der neue Zeitpunkt gilt, die Ausgabe ist gleich
    // wieder aktuell.
    let st = status(&s, &mut b, &p.id).await;
    let spaeter = in_minuten(5 * 24 * 60);
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": p.id, "veroeffentlicht": true, "revision": st["websiteRevision"], "erscheintAm": mit_versatz(spaeter) })).await;
    assert_eq!((k["status"]["website"].as_str(), &k["status"]["erscheintAm"]), (Some("geplant"), &json!(spaeter)), "{}", k["status"]);
    assert!(!statik::lage(&s.z).await.unwrap().veraltet);
    statik::bauen_zu(&s.z, Zeitpunkt::jetzt() + Dauer::tage(3)).await.unwrap();
    ohne_merkwort(&statisch::Ausgabe::lesen(&s).await, &bild, "nach dem alten, vor dem neuen Zeitpunkt");
    statik::bauen_zu(&s.z, spaeter + Dauer::minuten(1)).await.unwrap();
    assert!(statisch::Ausgabe::lesen(&s).await.seite(&seite).is_some(), "zum neuen Zeitpunkt");
    assert_eq!(protokoll_erschienen(&s).await, [Some(p.id.clone())]);
    // Ein Probebau setzt fest, dass er erschienen ist; für den Rest gilt wieder die echte Zeit.
    sqlx::query("UPDATE texte SET website_erstmals_online = NULL WHERE id = $1").bind(uuid::Uuid::parse_str(&p.id).unwrap()).execute(&s.z.db).await.unwrap();
    s.neu_bauen().await;

    // Zurücknehmen: Er war nie online, und auch die Veröffentlichung, die ihn enthält, zeigt ihn
    // nie mehr, auch nicht nach erneutem Vormerken.
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": p.id, "veroeffentlicht": false })).await;
    assert_eq!((k["status"]["website"].as_str(), k["status"]["planbar"].as_bool(), &k["veroeffentlichtAm"]), (Some("nicht_online"), Some(true), &Value::Null), "{k}");
    assert!(!statik::lage(&s.z).await.unwrap().veraltet);
    statik::bauen_zu(&s.z, spaeter + Dauer::tage(1)).await.unwrap();
    ohne_merkwort(&statisch::Ausgabe::lesen(&s).await, &bild, "zurückgenommen");
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": p.id, "veroeffentlicht": true })).await;
    assert_eq!(k["status"]["website"], "vorbereitet", "erscheint mit der nächsten Veröffentlichung: {}", k["status"]);
    statik::bauen_zu(&s.z, spaeter + Dauer::tage(1)).await.unwrap();
    ohne_merkwort(&statisch::Ausgabe::lesen(&s).await, &bild, "wieder vorgemerkt, noch nicht veröffentlicht");
    assert_eq!(protokoll_erschienen(&s).await.len(), 1, "nur der Probebau");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert!(statisch::Ausgabe::lesen(&s).await.seite(&seite).is_some(), "mit der nächsten Veröffentlichung");
    assert_eq!(status(&s, &mut b, &p.id).await["website"], "online");

    // „Sofort“ für einen geplanten Text, den die Veröffentlichung enthält: Er erscheint gleich.
    let t = id(&s.ok(&mut b, "text_anlegen", json!({ "titel": "Gleich da", "bloecke": [{ "art": "absatz", "text": "Drei." }] })).await);
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": t, "veroeffentlicht": true, "erscheintAm": mit_versatz(Zeitpunkt::jetzt() + Dauer::tage(1)) })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert!(statisch::Ausgabe::lesen(&s).await.seite("/beitraege/gleich-da/").is_none());
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": t, "veroeffentlicht": true, "erscheintAm": "" })).await;
    assert_eq!(k["status"]["website"], "online", "{}", k["status"]);
    assert!(statisch::Ausgabe::lesen(&s).await.seite("/beitraege/gleich-da/").is_some(), "gleich neu gebaut");
    assert_eq!(protokoll_erschienen(&s).await, [Some(p.id.clone()), Some(t.clone())]);

    // Vor dem Zeitpunkt in den Papierkorb: Er erscheint nicht.
    let weg = id(&s.ok(&mut b, "text_anlegen", json!({ "titel": "Doch nicht", "bloecke": [{ "art": "absatz", "text": "Vier." }] })).await);
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": weg, "veroeffentlicht": true, "erscheintAm": mit_versatz(Zeitpunkt::jetzt() + Dauer::tage(1)) })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    s.ok(&mut b, "text_loeschen", json!({ "id": weg })).await;
    assert!(!statik::lage(&s.z).await.unwrap().veraltet);
    statik::bauen_zu(&s.z, Zeitpunkt::jetzt() + Dauer::tage(2)).await.unwrap();
    assert!(statisch::Ausgabe::lesen(&s).await.seite("/beitraege/doch-nicht/").is_none(), "im Papierkorb");
}

const MONATE: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

/// „3. November 2026“ für den Kalendertag, den `t` mit dem Versatz `minuten` zur UTC hat.
fn tag_in_ortszeit(t: Zeitpunkt, minuten: i64) -> String {
    let o = t + Dauer::minuten(minuten);
    format!("{}. {} {}", o.tag(), MONATE[o.monat() as usize - 1], o.jahr())
}

/// Das Datum eines Beitrags steht auf der Website in der Ortszeit, in der sein Zeitpunkt gesetzt
/// wurde, nicht in UTC: Der Versatz kommt mit „Erscheint am“ (`text_website_setzen`, so wie die
/// Oberfläche den Zeitpunkt schickt) oder, für einen Beitrag, der sofort erscheint, mit
/// `website_veroeffentlichen {versatzMinuten}`. `<time datetime>` bleibt der Zeitpunkt in UTC. Ohne
/// Angabe bleibt es bei UTC, und der Versatz ist begrenzt.
#[tokio::test]
async fn datum_in_der_ortszeit_des_zeitpunkts() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    // In zwei Tagen um 23:30 UTC: In Mitteleuropa (Sommerzeit, +02:00) ist dann schon der nächste Tag.
    let tag = (Zeitpunkt::jetzt() + Dauer::tage(2)).datum();
    let am = Zeitpunkt::aus_utc(tag.jahr(), tag.monat(), tag.tag(), 23, 30, 0).unwrap();
    let geschrieben = format!("{}+02:00", (am + Dauer::stunden(2)).formatieren("%Y-%m-%dT%H:%M:%S"));
    let geplant = id(&s.ok(&mut b, "text_anlegen", json!({ "titel": "Spät am Abend", "bloecke": [{ "id": "a1", "art": "absatz", "text": "Kurz vor Mitternacht." }] })).await);
    let k = s.ok(&mut b, "text_website_setzen", json!({ "id": geplant, "ort": "beitrag", "erscheintAm": geschrieben })).await;
    assert_eq!(k["geplantAm"], json!(am), "{k}");
    // Derselbe Augenblick mit `Z` geschrieben und dem Versatz als eigenem Feld (Honolulu, -10:00).
    let fern = id(&s.ok(&mut b, "text_anlegen", json!({ "titel": "Am Nachmittag auf der Insel", "bloecke": [{ "id": "a1", "art": "absatz", "text": "Dort ist es noch hell." }] })).await);
    s.ok(&mut b, "text_website_setzen", json!({ "id": fern, "ort": "beitrag", "erscheintAm": am.rfc3339_sekunden(), "versatzMinuten": -600 })).await;
    // Ohne Versatz wie bisher: UTC.
    let ohne = id(&s.ok(&mut b, "text_anlegen", json!({ "titel": "Ohne Angabe", "bloecke": [{ "id": "a1", "art": "absatz", "text": "Nur der Zeitpunkt." }] })).await);
    s.ok(&mut b, "text_website_setzen", json!({ "id": ohne, "ort": "beitrag", "erscheintAm": am.rfc3339_sekunden() })).await;
    // Ein Beitrag, der sofort erscheint: Sein Datum ist jetzt, in der Ortszeit des Veröffentlichens.
    // Der Versatz ist so gewählt, dass der Kalendertag dort sicher ein anderer ist als in UTC.
    let sofort = id(&s.ok(&mut b, "text_anlegen", json!({ "titel": "Gleich jetzt", "bloecke": [{ "id": "a1", "art": "absatz", "text": "Ohne Plan." }] })).await);
    s.ok(&mut b, "text_website_setzen", json!({ "id": sofort, "ort": "beitrag" })).await;
    let versatz: i64 = if Zeitpunkt::jetzt().stunde() >= 11 { 840 } else { -720 };

    for falsch in [json!(841), json!(-721), json!(1.5), json!("60")] {
        let a = s.befehl(&mut b, "website_veroeffentlichen", json!({ "versatzMinuten": falsch })).await;
        assert_eq!(a.status, axum::http::StatusCode::UNPROCESSABLE_ENTITY, "{falsch}: {}", a.text);
    }
    let a = s.befehl(&mut b, "text_website_setzen", json!({ "id": ohne, "erscheintAm": am.rfc3339_sekunden(), "versatzMinuten": 900 })).await;
    assert_eq!((a.status, a.json["details"]["feld"].as_str()), (axum::http::StatusCode::UNPROCESSABLE_ENTITY, Some("versatzMinuten")), "{}", a.text);
    s.ok(&mut b, "website_veroeffentlichen", json!({ "versatzMinuten": versatz })).await;
    let erschienen = Zeitpunkt::rfc3339_lesen(s.ok(&mut b, "text_lesen", json!({ "id": sofort })).await["veroeffentlichtAm"].as_str().unwrap()).unwrap();

    statik::bauen_zu(&s.z, am + Dauer::minuten(1)).await.unwrap().expect("gebaut");
    let aus = statisch::Ausgabe::lesen(&s).await;
    let seite = |slug: &str| aus.muss(&format!("/beitraege/{slug}/"));
    let utc = tag_in_ortszeit(am, 0);
    let zeit = format!("datetime=\"{}\"", am.rfc3339_sekunden());

    let spaet = seite("spaet-am-abend");
    let morgen = tag_in_ortszeit(am, 120);
    assert_ne!(morgen, utc);
    assert!(spaet.contains(&morgen) && !spaet.contains(&utc), "das Datum in der Ortszeit des Zeitpunkts ({morgen}, nicht {utc}): {spaet}");
    assert!(spaet.contains(&zeit), "der Zeitpunkt selbst bleibt UTC: {spaet}");
    let insel = seite("am-nachmittag-auf-der-insel");
    assert!(insel.contains(&utc) && !insel.contains(&morgen) && insel.contains(&zeit), "13:30 Uhr in Honolulu ist derselbe Kalendertag wie in UTC: {insel}");
    let ohne_angabe = seite("ohne-angabe");
    assert!(ohne_angabe.contains(&utc) && !ohne_angabe.contains(&morgen), "ohne Versatz UTC: {ohne_angabe}");

    let jetzt = seite("gleich-jetzt");
    let dort = tag_in_ortszeit(erschienen, versatz);
    assert_ne!(dort, tag_in_ortszeit(erschienen, 0));
    assert!(jetzt.contains(&dort) && !jetzt.contains(&tag_in_ortszeit(erschienen, 0)), "sofort erschienen: {dort}: {jetzt}");
    assert!(jetzt.contains(&format!("datetime=\"{}\"", erschienen.rfc3339_sekunden())), "{jetzt}");

    // Überall, wo das Datum steht: Blogliste und Suche.
    let blog = aus.muss("/blog/");
    assert!(blog.contains(&morgen) && blog.contains(&dort), "{blog}");
    let suche: Value = serde_json::from_str(&aus.text("suche.json").unwrap()).unwrap();
    let suche = suche.to_string();
    assert!(suche.contains(&morgen) && suche.contains(&dort), "{suche}");

    // Der Versatz steht in der Veröffentlichung, nicht im Rechner: Ein zweiter Bau ergibt dasselbe.
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    let st: Value = serde_json::from_str(&inhalt).unwrap();
    let im_stand = |titel: &str| st["texte"].as_array().unwrap().iter().find(|t| t["titel"] == titel).unwrap_or_else(|| panic!("{titel} fehlt im Stand")).get("versatz_minuten").cloned();
    assert_eq!((im_stand("Spät am Abend"), im_stand("Am Nachmittag auf der Insel"), im_stand("Ohne Angabe"), im_stand("Gleich jetzt")), (Some(json!(120)), Some(json!(-600)), None, Some(json!(versatz))));
}
