//! Medien: Hochladen nur mit dem Kopf der Oberfläche, Inhaltserkennung, Download mit sicheren
//! Köpfen, Bibliothek, öffentliche Kopie. Leseansicht, Anmerkungen, Stern und Volltextsuche gibt
//! es ab Etappe 7 von docs/VEREINFACHUNG.md nicht mehr.

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::{Antwort, Browser, Testserver};
use serde_json::{json, Value};
use uuid::Uuid;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89\0\0\0\rIDATx\xdac\x10\xe8\xd8\xf0\x1f\0\x04<\x02H\xd0\xd9\xa9\x01\0\0\0\0IEND\xaeB`\x82";
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";
const EXE: &[u8] = b"MZ\x90\0\x03\0\0\0\x04\0\0\0\xff\xff\0\0\xb8\0\0\0\0\0\0\0@\0\0\0This program cannot be run in DOS mode.";

fn mehrteilig(dateien: &[(&str, &[u8])], ordner: Option<&str>) -> (String, Vec<u8>) {
    let grenze = "----publisher-testgrenze-7f3a";
    let mut k: Vec<u8> = Vec::new();
    if let Some(o) = ordner {
        k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"ordner\"\r\n\r\n{o}\r\n").as_bytes());
    }
    for (name, inhalt) in dateien {
        // Der Browser behauptet absichtlich einen Bildtyp: Der Server darf ihm nicht glauben.
        k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: image/png\r\n\r\n").as_bytes());
        k.extend_from_slice(inhalt);
        k.extend_from_slice(b"\r\n");
    }
    k.extend_from_slice(format!("--{grenze}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={grenze}"), k)
}

/// `POST /api/medien`, mit oder ohne den Kopf der Oberfläche (`X-Publisher-Api`).
async fn hochladen_mit(s: &Testserver, dateien: &[(&str, &[u8])], ordner: Option<&str>, api_kopf: bool) -> Antwort {
    let (typ, koerper) = mehrteilig(dateien, ordner);
    let mut r = Request::post("/api/medien").header(header::CONTENT_TYPE, typ);
    if api_kopf {
        r = r.header("x-publisher-api", "1");
    }
    s.anfrage(r.body(Body::from(koerper)).unwrap()).await
}

async fn hochladen(s: &Testserver, name: &str, inhalt: &[u8], ordner: Option<&str>) -> Value {
    let a = hochladen_mit(s, &[(name, inhalt)], ordner, true).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0].clone()
}

async fn holen(s: &Testserver, pfad: &str, etag: Option<&str>) -> Antwort {
    let mut r = Request::get(pfad);
    if let Some(e) = etag {
        r = r.header(header::IF_NONE_MATCH, e);
    }
    s.anfrage(r.body(Body::empty()).unwrap()).await
}

fn kopf(a: &Antwort, name: header::HeaderName) -> String {
    a.koepfe.get(name).and_then(|v| v.to_str().ok()).unwrap_or("").to_string()
}

fn id(v: &Value) -> String {
    v["id"].as_str().expect("id").to_string()
}

fn dateien_in(s: &Testserver, ordner: &str) -> Vec<String> {
    let p = s.z.konfig.daten.join(ordner);
    let mut v: Vec<String> = std::fs::read_dir(p).map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
    v.sort();
    v
}

async fn anzahl_medien(s: &Testserver) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM medien").fetch_one(&s.z.db).await.unwrap()
}

#[tokio::test]
async fn hochladen_doppelt_und_herunterladen() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let inhalt = "# Notiz\n\nKim Beispiel notiert die Messwerte.\n".as_bytes();
    let d = hochladen(&s, "../Notiz.md", inhalt, Some("Recherche")).await;
    for feld in ["id", "name", "typ", "art", "typgruppe", "groesse", "ordner", "ordnerId", "erstellt", "geaendert", "papierkorb", "rechte", "beschreibung", "adresse", "vorschau", "fokus", "vorhanden"] {
        assert!(d.get(feld).is_some(), "{feld} fehlt in {d}");
    }
    // `geteiltMit`, `meineAktionen` und `darf` fielen mit 0.9.0 weg; ab 1.0.0 gibt es ohne Konten
    // auch nicht mehr, wer hochgeladen hat und wem die Datei gehört, und ohne KI keine KI-Angaben.
    // Ab Etappe 7 ohne Stern, „zuletzt geöffnet“, erschlossenen Text und Dateistände.
    for feld in ["geteiltMit", "meineAktionen", "darf", "hochgeladenVon", "besitzer", "eigene", "kiGesperrt", "kiStatus", "geoeffnet", "markiert", "status", "version"] {
        assert!(d.get(feld).is_none(), "{feld} gibt es nicht mehr: {d}");
    }
    assert_eq!((d["name"].as_str(), d["typ"].as_str(), d["art"].as_str()), (Some("Notiz.md"), Some("text/markdown"), Some("doc")));
    assert_eq!((d["ordner"].as_str(), d["groesse"].as_u64()), (Some("Recherche"), Some(inhalt.len() as u64)));
    assert_eq!((d["vorhanden"].as_bool(), d["vorschau"].clone()), (Some(false), Value::Null));
    // Hochladen ist eine Route, kein Befehl: Das Protokoll trägt die Anfrage ein (Art `anfrage`,
    // web.rs); das Ereignis `medium.hochgeladen` gibt es nicht mehr.

    // Dieselbe Datei noch einmal: kein zweiter Eintrag, eine Datei auf der Platte, keine Reste.
    let d2 = hochladen(&s, "Kopie.md", inhalt, None).await;
    assert_eq!((id(&d2), d2["vorhanden"].as_bool()), (id(&d), Some(true)));
    assert_eq!(anzahl_medien(&s).await, 1);
    use sha2::Digest;
    assert_eq!(dateien_in(&s, "dateien"), vec![hex::encode(sha2::Sha256::digest(inhalt))]);
    let ordner = s.ok(&mut b, "bibliothek_ordner", json!({})).await;
    assert_eq!((ordner[0]["name"].as_str(), ordner[0]["anzahl"].as_i64()), (Some("Recherche"), Some(1)));
    assert!(ordner[0].get("eigene").is_none() && ordner[0].get("besitzer").is_none(), "ohne Konten: {ordner}");
    assert_eq!(s.ok(&mut b, "bibliothek_liste", json!({})).await.as_array().unwrap().len(), 1);

    // Herunterladen: Ab 1.0.0 ohne Konten und Sitzungen (den Router bedient nur das eigene Fenster
    // der Werkstatt, web.rs), also ohne 401; die Köpfe schützen weiter.
    let pfad = format!("/api/medien/{}", id(&d));
    let a = holen(&s, &pfad, None).await;
    assert_eq!(a.status, StatusCode::OK);
    assert_eq!(a.text.as_bytes(), inhalt);
    assert_eq!(kopf(&a, header::CONTENT_TYPE), "text/plain; charset=utf-8");
    assert!(kopf(&a, header::CONTENT_DISPOSITION).starts_with("attachment; filename=\"Notiz.md\""));
    assert_eq!(kopf(&a, header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    assert!(kopf(&a, header::CONTENT_SECURITY_POLICY).contains("sandbox"));
    assert_eq!(kopf(&a, header::CACHE_CONTROL), "private, no-store", "in keinem Zwischenspeicher");
    let etag = kopf(&a, header::ETAG);
    assert_eq!(holen(&s, &pfad, Some(&etag)).await.status, StatusCode::NOT_MODIFIED);
    assert_eq!(holen(&s, &format!("/api/medien/{}", Uuid::new_v4()), None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(holen(&s, "/api/medien/kein-medium", None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(holen(&s, &format!("{pfad}/vorschau"), None).await.status, StatusCode::NOT_FOUND, "Text hat keine Vorschau");

    // Hochladen nur mit dem Kopf der Oberfläche (an Stelle von Sitzung und CSRF-Nachweis):
    // abgewiesen, bevor etwas gespeichert wird.
    let vorher = dateien_in(&s, "dateien");
    let ohne = hochladen_mit(&s, &[("a.txt", b"Text")], None, false).await;
    assert_eq!(ohne.status, StatusCode::FORBIDDEN);
    assert_eq!((dateien_in(&s, "dateien"), anzahl_medien(&s).await), (vorher, 1));
    assert_eq!(hochladen_mit(&s, &[("leer.txt", b"")], None, true).await.json["code"], "ungueltig");
    assert_eq!(hochladen_mit(&s, &[], Some("Recherche"), true).await.json["code"], "ungueltig");
    let r = Request::post("/api/medien").header(header::CONTENT_TYPE, "application/json").header("x-publisher-api", "1");
    assert_eq!(s.anfrage(r.body(Body::from("{}")).unwrap()).await.json["code"], "ungueltig");
    assert!(dateien_in(&s, "dateien").iter().all(|n| !n.starts_with('.')), "keine Eingangsdateien bleiben liegen");
    assert_eq!(anzahl_medien(&s).await, 1);

    // Im Protokoll: jede angenommene Anfrage mit ihrem Ergebnis, die ohne Kopf abgewiesene nicht.
    let ok = |e: &str| (None, e.to_string(), None);
    let fehler = (None, "fehlgeschlagen".to_string(), Some("422".to_string()));
    assert_eq!(gemeinsam::protokoll(&s, "medien").await, vec![ok("erfolgreich"), ok("erfolgreich"), fehler.clone(), fehler.clone(), fehler]);
    let arten: Vec<String> = sqlx::query_scalar("SELECT DISTINCT art FROM protokoll WHERE name = 'medien'").fetch_all(&s.z.db).await.unwrap();
    assert_eq!(arten, ["anfrage"]);
    assert!(publisher::protokoll::pruefen(&s.z.db).await.unwrap().in_ordnung);
}

#[tokio::test]
async fn erkennung_am_inhalt_schuetzt() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    // Ein Programm, das sich als Bild ausgibt: allgemeine Datei, nur als Download.
    let exe = hochladen(&s, "urlaubsfoto.png", EXE, None).await;
    assert_eq!((exe["typ"].as_str(), exe["art"].as_str(), exe["vorschau"].clone()), (Some("application/octet-stream"), Some("datei"), Value::Null));
    let a = holen(&s, &format!("/api/medien/{}", id(&exe)), None).await;
    assert_eq!(kopf(&a, header::CONTENT_TYPE), "application/octet-stream");
    assert!(kopf(&a, header::CONTENT_DISPOSITION).starts_with("attachment;"));
    assert!(kopf(&a, header::CONTENT_SECURITY_POLICY).contains("sandbox"));
    assert_eq!(kopf(&a, header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    assert_eq!(holen(&s, &format!("/api/medien/{}/vorschau", id(&exe)), None).await.status, StatusCode::NOT_FOUND);
    // HTML mit Bildendung: Text, nie HTML.
    let html = hochladen(&s, "bild.jpg", b"<!doctype html><html><script>alert(1)</script></html>", None).await;
    assert_eq!(html["typ"], "text/plain");
    let a = holen(&s, &format!("/api/medien/{}", id(&html)), None).await;
    assert_eq!(kopf(&a, header::CONTENT_TYPE), "text/plain; charset=utf-8");
    assert!(kopf(&a, header::CONTENT_DISPOSITION).starts_with("attachment;"));
    assert_eq!(kopf(&a, header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    // Ein echtes Bild mit falscher Endung ist ein Bild: eingebettet, mit Vorschau. Ab 1.0.0 ist
    // die Vorschau die Datei, wie sie auf die Website ginge (ohne Metadaten, in den Grenzen
    // geprüft), in ihrem eigenen Typ; verkleinert zeigt sie die Oberfläche.
    let png = hochladen(&s, "karte.dat", PNG, None).await;
    assert_eq!((png["typ"].as_str(), png["art"].as_str()), (Some("image/png"), Some("bild")));
    let a = holen(&s, png["vorschau"].as_str().unwrap(), None).await;
    assert_eq!(a.status, StatusCode::OK);
    assert_eq!(kopf(&a, header::CONTENT_TYPE), "image/png");
    assert_eq!(a.text, String::from_utf8_lossy(&publisher::medien::metadaten::fuer_die_website("image/png", PNG).unwrap().daten));
    assert!(kopf(&a, header::CONTENT_DISPOSITION).starts_with("inline"));
    assert_eq!(kopf(&a, header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    let a = holen(&s, &format!("/api/medien/{}", id(&png)), None).await;
    assert_eq!(kopf(&a, header::CONTENT_TYPE), "image/png");
    assert!(kopf(&a, header::CONTENT_DISPOSITION).starts_with("inline;"), "das Original eines Bildes bleibt eingebettet");
    // PDF nur als Download und in einer Sandbox (kein Betrachter im Ursprung der Oberfläche), ohne
    // Vorschau und ohne Bereichsanfragen (die Leseansicht entfiel mit Etappe 7).
    let pdf = hochladen(&s, "Bericht.pdf", PDF, None).await;
    assert_eq!((pdf["art"].as_str(), pdf["vorschau"].clone()), (Some("pdf"), Value::Null));
    let a = holen(&s, &format!("/api/medien/{}", id(&pdf)), None).await;
    assert!(kopf(&a, header::CONTENT_DISPOSITION).starts_with("attachment;"));
    assert!(kopf(&a, header::CONTENT_SECURITY_POLICY).contains("sandbox"));
    assert!(a.koepfe.get(header::ACCEPT_RANGES).is_none());
    assert_eq!(holen(&s, &format!("/api/medien/{}/vorschau", id(&pdf)), None).await.status, StatusCode::NOT_FOUND);
    for weg in ["bibliothek_datei_lesen", "bibliothek_suchen", "bibliothek_anmerkung_setzen", "bibliothek_markieren"] {
        assert_eq!(s.befehl(&mut b, weg, json!({ "id": id(&pdf), "q": "Bericht" })).await.json["code"], "unbekannt", "{weg}");
    }
}

#[tokio::test]
async fn bibliothek_ordner_und_papierkorb() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let d = hochladen(&s, "Interview.txt", "Transkript, Minute 03:10".as_bytes(), None).await;
    let did = id(&d);
    // Ab 1.0.0 ohne Konten: kein `eigene` und kein `besitzer`; das Argument `bereich` gilt nicht
    // mehr und wird übergangen (früher filterte es nach dem Konto oder war ungültig).
    let liste = s.ok(&mut b, "bibliothek_liste", json!({})).await;
    assert_eq!(liste.as_array().unwrap().len(), 1);
    assert!(liste[0].get("eigene").is_none() && liste[0].get("besitzer").is_none(), "{liste}");
    for bereich in ["eigene", "geteilt", "alle"] {
        assert_eq!(s.ok(&mut b, "bibliothek_liste", json!({ "bereich": bereich })).await, liste, "{bereich}");
    }
    assert_eq!(s.ok(&mut b, "bibliothek_umbenennen", json!({ "id": did, "name": "Interview_Anwohner.txt" })).await["name"], "Interview_Anwohner.txt");
    assert_eq!(s.ok(&mut b, "bibliothek_umbenennen", json!({ "id": did, "name": "a/b/Interview.txt" })).await["name"], "Interview.txt");
    assert_eq!(s.befehl(&mut b, "bibliothek_umbenennen", json!({ "id": did, "name": " " })).await.json["code"], "ungueltig");
    assert_eq!(s.befehl(&mut b, "bibliothek_umbenennen", json!({ "id": Uuid::new_v4(), "name": "x.txt" })).await.status, StatusCode::NOT_FOUND);
    let angaben = s.ok(&mut b, "bibliothek_angaben_setzen", json!({ "id": did, "rechte": "Einwilligung liegt vor", "beschreibung": "Gespräch mit Anwohnern" })).await;
    assert_eq!((angaben["rechte"].as_str(), angaben["beschreibung"].as_str()), (Some("Einwilligung liegt vor"), Some("Gespräch mit Anwohnern")));
    // Jeden Ordnernamen gibt es einmal (ohne Rücksicht auf Groß- und Kleinschreibung).
    let o = s.ok(&mut b, "bibliothek_ordner_anlegen", json!({ "name": "  Messkampagne " })).await;
    assert_eq!((o["name"].as_str(), o["anzahl"].as_i64()), (Some("Messkampagne"), Some(0)));
    assert!(o.get("eigene").is_none(), "{o}");
    assert_eq!(s.befehl(&mut b, "bibliothek_ordner_anlegen", json!({ "name": "MESSKAMPAGNE" })).await.json["code"], "ungueltig");
    assert_eq!(s.befehl(&mut b, "bibliothek_ordner_anlegen", json!({ "name": "a/b" })).await.json["code"], "ungueltig");
    assert_eq!(s.befehl(&mut b, "bibliothek_ordner_anlegen", json!({ "name": "Messkampagne" })).await.json["code"], "ungueltig", "den Namen gibt es schon");
    assert_eq!(s.befehl(&mut b, "bibliothek_verschieben", json!({ "id": did, "ordnerId": Uuid::new_v4() })).await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.ok(&mut b, "bibliothek_verschieben", json!({ "id": did, "ordnerId": o["id"] })).await["ordner"], "Messkampagne");
    assert_eq!(s.ok(&mut b, "bibliothek_liste", json!({ "ordnerId": o["id"] })).await.as_array().unwrap().len(), 1);
    assert!(s.ok(&mut b, "bibliothek_liste", json!({ "ordnerId": null })).await.as_array().unwrap().is_empty());
    assert_eq!(s.ok(&mut b, "bibliothek_ordner", json!({})).await[0]["name"], "Messkampagne");
    // Hochladen in einen neuen Ordner legt ihn an (gleicher Name, andere Schreibweise: derselbe).
    let neu = hochladen(&s, "Plan.txt", b"Kampagnenplan", Some("MESSKAMPAGNE")).await;
    assert_eq!(neu["ordner"], "Messkampagne");
    // Endgültig löschen nur aus dem Papierkorb.
    assert_eq!(s.befehl(&mut b, "bibliothek_endgueltig_loeschen", json!({ "id": did })).await.json["code"], "ungueltig");
    let k = s.ok(&mut b, "bibliothek_papierkorb", json!({ "id": did, "papierkorb": true })).await;
    assert_eq!(k["papierkorb"], true);
    let ordner = s.ok(&mut b, "bibliothek_ordner", json!({})).await;
    assert_eq!((ordner[0]["name"].as_str(), ordner[0]["anzahl"].as_i64()), (Some("Messkampagne"), Some(1)), "der Papierkorb zählt nicht mit");
    assert_eq!(s.ok(&mut b, "bibliothek_liste", json!({ "papierkorb": true })).await.as_array().unwrap().len(), 1);
    // Liegt die Datei im Papierkorb, legen dieselben Bytes einen neuen Eintrag an; sonst gibt es
    // sie schon (`vorhanden`).
    let wieder = hochladen(&s, "Interview.txt", "Transkript, Minute 03:10".as_bytes(), None).await;
    assert_eq!(wieder["vorhanden"], false);
    assert_ne!(id(&wieder), did);
    let noch = hochladen(&s, "Noch einmal.txt", "Transkript, Minute 03:10".as_bytes(), None).await;
    assert_eq!((noch["vorhanden"].as_bool(), id(&noch)), (Some(true), id(&wieder)));
    let sha: String = sqlx::query_scalar("SELECT sha256 FROM medien WHERE id = $1").bind(Uuid::parse_str(&did).unwrap()).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(s.ok(&mut b, "bibliothek_endgueltig_loeschen", json!({ "id": did })).await["geloescht"], true);
    assert!(dateien_in(&s, "dateien").contains(&sha), "der zweite Eintrag braucht die Datei noch");
    assert_eq!(s.ok(&mut b, "bibliothek_endgueltig_loeschen", json!({ "id": did })).await["geloescht"], false);
    // Der letzte Eintrag nimmt die Datei mit.
    s.ok(&mut b, "bibliothek_papierkorb", json!({ "id": id(&wieder), "papierkorb": true })).await;
    s.ok(&mut b, "bibliothek_endgueltig_loeschen", json!({ "id": id(&wieder) })).await;
    assert!(!dateien_in(&s, "dateien").contains(&sha));
    // Im Protokoll (an Stelle der Ereignisse `medium.geloescht`) steht jeder Aufruf mit Kennung und
    // Ergebnis; „schon gelöscht“ ist kein Fehler.
    let erfolgreich = |objekt: &str| (Some(objekt.to_string()), "erfolgreich".to_string(), None);
    assert_eq!(
        gemeinsam::protokoll(&s, "bibliothek_endgueltig_loeschen").await,
        vec![(Some(did.clone()), "fehlgeschlagen".to_string(), Some("ungueltig".to_string())), erfolgreich(&did), erfolgreich(&did), erfolgreich(&id(&wieder))]
    );
}

/// Dateien bleiben wie Texte 30 Tage im Papierkorb (docs/VEREINFACHUNG.md 4.8); dann löscht das
/// Aufräumen im Hintergrund sie endgültig, und das Protokoll nennt jede.
#[tokio::test]
async fn dateien_bleiben_dreissig_tage_im_papierkorb() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let alt = id(&hochladen(&s, "Alt.txt", b"Alte Notizen", None).await);
    let neu = id(&hochladen(&s, "Neu.txt", b"Neue Notizen", None).await);
    for d in [&alt, &neu] {
        let k = s.ok(&mut b, "bibliothek_papierkorb", json!({ "id": d, "papierkorb": true })).await;
        let bis = publisher::zeit::Zeitpunkt::rfc3339_lesen(k["endgueltigAm"].as_str().unwrap()).unwrap() - publisher::zeit::Zeitpunkt::jetzt();
        assert!(bis > publisher::zeit::Dauer::tage(29) && bis <= publisher::zeit::Dauer::tage(30), "{k}");
    }
    // Außerhalb des Papierkorbs keine Frist; wer eine Datei wieder hineinlegt, beginnt neu.
    assert!(s.ok(&mut b, "bibliothek_papierkorb", json!({ "id": neu, "papierkorb": false })).await["endgueltigAm"].is_null());
    s.ok(&mut b, "bibliothek_papierkorb", json!({ "id": neu, "papierkorb": true })).await;
    sqlx::query("UPDATE medien SET papierkorb_seit = $2 WHERE id = $1")
        .bind(Uuid::parse_str(&alt).unwrap())
        .bind(publisher::zeit::Zeitpunkt::jetzt() - publisher::zeit::Dauer::tage(31))
        .execute(&s.z.db)
        .await
        .unwrap();
    assert_eq!(publisher::medien::papierkorb_aufraeumen(&s.z).await.unwrap(), 1);
    let korb = s.ok(&mut b, "bibliothek_liste", json!({ "papierkorb": true })).await;
    assert_eq!(korb.as_array().unwrap().iter().map(id).collect::<Vec<_>>(), vec![neu.clone()]);
    let weg: Vec<Option<String>> = gemeinsam::protokoll(&s, "papierkorb_frist_abgelaufen").await.into_iter().map(|x| x.0).collect();
    assert_eq!(weg, vec![Some(alt.clone())]);
    assert_eq!(publisher::medien::papierkorb_aufraeumen(&s.z).await.unwrap(), 0);
}

/// „Verwendet in“: Titelbild, ein Bild im Text und eines tief in einer Galerie; nicht der Papierkorb,
/// nicht eine Kennung, die nur im Text steht, und ohne Website-Funktion nicht deren Seiten.
#[tokio::test]
async fn verwendet_in() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let bild = id(&hochladen(&s, "Hof.png", PNG, None).await);
    let titel = |v: Value| v.as_array().unwrap().iter().map(|x| x["titel"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert!(titel(s.ok(&mut b, "bibliothek_verwendung", json!({ "id": bild })).await).is_empty());
    let block = |art: &str, daten: Value| json!([{ "id": "b1", "art": art, "text": "", "daten": daten }]);
    let mut texte = Vec::new();
    for (name, bloecke) in [
        ("Abbildung", block("abbildung", json!({ "medien": bild }))),
        ("Galerie", block("galerie", json!({ "bilder": [{ "medien": bild, "alt": "Der Hof" }] }))),
        ("Nur genannt", json!([{ "id": "b1", "art": "absatz", "text": bild }])),
        ("Papierkorb", block("abbildung", json!({ "medien": bild }))),
        ("Titelbild", json!([])),
    ] {
        let t = s.ok(&mut b, "text_anlegen", json!({ "titel": name })).await;
        texte.push(id(&t));
        s.ok(&mut b, "text_speichern", json!({ "id": id(&t), "revision": t["revision"], "bloecke": bloecke })).await;
    }
    s.ok(&mut b, "text_loeschen", json!({ "id": texte[3] })).await;
    s.ok(&mut b, "text_vorschaubild_setzen", json!({ "id": texte[4], "medium": bild })).await;
    assert_eq!(titel(s.ok(&mut b, "bibliothek_verwendung", json!({ "id": bild })).await), ["Titelbild", "Galerie", "Abbildung"], "zuletzt geänderte zuerst");
    // Eine Seite der Website zählt mit, solange es die Website gibt.
    sqlx::query("UPDATE texte SET ort = 'seite' WHERE titel = 'Galerie'").execute(&s.z.db).await.unwrap();
    s.z.website_setzen(false);
    assert_eq!(titel(s.ok(&mut b, "bibliothek_verwendung", json!({ "id": bild })).await), ["Titelbild", "Abbildung"]);
    assert_eq!(s.befehl(&mut b, "bibliothek_verwendung", json!({ "id": Uuid::new_v4() })).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn oeffentliche_kopie() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let png = hochladen(&s, "Standort_Karte.png", PNG, None).await;
    let notiz = hochladen(&s, "Notiz.txt", b"nur Text", None).await;
    s.ok(&mut b, "bibliothek_angaben_setzen", json!({ "id": id(&png), "rechte": "eigene Rechte", "beschreibung": "Karte der Messstationen" })).await;
    // Erst die Veröffentlichung legt eine öffentliche Kopie an.
    assert!(dateien_in(&s, "oeffentlich").is_empty());
    let mid = Uuid::parse_str(&id(&png)).unwrap();
    let k = publisher::medien::fuer_veroeffentlichung(&s.z, mid).await.unwrap();
    let sha = k.sha256.clone();
    use sha2::Digest;
    // Die Datei ohne Metadaten unter dem Hash ihrer Bytes; ein PNG ohne Metadaten bleibt Byte für
    // Byte, was es war (ab 1.0.0 wieder wie bis 0.29), mit seinen Abmessungen.
    let erwartet = publisher::medien::metadaten::fuer_die_website("image/png", PNG).unwrap();
    assert_eq!(erwartet.daten, PNG);
    assert_eq!(sha, hex::encode(sha2::Sha256::digest(&erwartet.daten)));
    assert_eq!((k.typ.as_str(), k.name.as_str(), k.breite, k.hoehe), ("image/png", "Standort_Karte.png", 1, 1));
    // Nur Bilder werden je öffentlich.
    let nid = Uuid::parse_str(&id(&notiz)).unwrap();
    assert_eq!(publisher::medien::fuer_veroeffentlichung(&s.z, nid).await.unwrap_err().code, "ungueltig");
    assert_eq!(dateien_in(&s, "oeffentlich"), vec![sha.clone()]);
    let kopie = std::fs::read(s.z.konfig.daten.join("oeffentlich").join(&sha)).unwrap();
    assert_eq!(hex::encode(sha2::Sha256::digest(&kopie)), sha);
    assert_eq!(kopie, PNG);
    publisher::medien::fuer_veroeffentlichung(&s.z, mid).await.unwrap();
    assert_eq!(dateien_in(&s, "oeffentlich"), vec![sha.clone()], "wiederholbar");
    // Papierkorb und Unbekanntes werden nicht veröffentlicht; die schon veröffentlichte Kopie bleibt.
    s.ok(&mut b, "bibliothek_papierkorb", json!({ "id": id(&png), "papierkorb": true })).await;
    assert_eq!(publisher::medien::fuer_veroeffentlichung(&s.z, mid).await.unwrap_err().code, "nicht_gefunden");
    assert_eq!(publisher::medien::fuer_veroeffentlichung(&s.z, Uuid::new_v4()).await.unwrap_err().code, "nicht_gefunden");
    s.ok(&mut b, "bibliothek_endgueltig_loeschen", json!({ "id": id(&png) })).await;
    assert_eq!(dateien_in(&s, "oeffentlich"), vec![sha]);
}
