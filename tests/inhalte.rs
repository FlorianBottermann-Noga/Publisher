//! Inhalte: Texte, Revisionen, Kategorien, Verlauf und Protokoll der Änderungen,
//! veröffentlichte Texte für die Website.

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::{Browser, Testserver};
use serde_json::{json, Value};
use uuid::Uuid;

fn id(v: &Value) -> String {
    v["id"].as_str().expect("id").to_string()
}

async fn neuer_text(s: &Testserver, b: &mut Browser, titel: &str) -> Value {
    s.ok(b, "text_anlegen", json!({ "titel": titel, "bloecke": [{ "art": "ueberschrift", "text": "Anfang", "daten": { "ebene": 2 } }, { "art": "absatz", "text": "Kim Beispiel schreibt einen kurzen Absatz." }] })).await
}

fn ids(liste: &Value) -> Vec<String> {
    liste.as_array().unwrap().iter().map(id).collect()
}

/// Die Einträge des Verlaufs eines Texts (`text_verlauf`), ältester zuerst.
async fn verlauf(s: &Testserver, b: &mut Browser, text: &str) -> Vec<Value> {
    s.ok(b, "text_verlauf", json!({ "id": text })).await["eintraege"].as_array().expect("eintraege").clone()
}

/// Wie viele Revisionen die Einträge `bearbeitet` zusammenfassen (einer je Text und Tag).
fn bearbeitete_revisionen(v: &[Value]) -> i64 {
    v.iter().filter(|e| e["art"] == "bearbeitet").map(|e| e["revisionen"]["anzahl"].as_i64().expect("anzahl")).sum()
}

/// Ein Befehl ohne den Kopf `X-Publisher-Api`, wie ihn ein fremdes Formular schicken könnte.
async fn ohne_api_kopf(s: &Testserver, name: &str, argumente: Value) -> gemeinsam::Antwort {
    let r = Request::post("/api/befehl")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "name": name, "argumente": argumente }).to_string()))
        .unwrap();
    s.anfrage(r).await
}

#[tokio::test]
async fn anlegen_liefert_die_form_der_oberflaeche() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let t = s.ok(&mut b, "text_anlegen", json!({ "titel": "  Ein erster Text  ", "beschreibung": "Für Alex", "bloecke": [{ "art": "absatz", "text": "Eins zwei drei", "daten": {} }, { "id": "b-eigen", "art": "zitat", "text": "vier" }] })).await;
    for feld in ["id", "titel", "beschreibung", "kategorien", "woerter", "revision", "erstellt", "geaendert", "veroeffentlicht", "veroeffentlichtAm", "bloecke", "slug", "sprache", "status"] {
        assert!(t.get(feld).is_some(), "{feld} fehlt in {t}");
    }
    // Ab 0.9.0 ohne Rechte am Text (gemeinsamer Bestand); ab 1.0.0 ohne Konten, KI und Hinweise.
    for feld in ["tags", "geteilt", "darf", "besitzer", "geteiltMit", "meineAktionen", "autor", "eigener", "hinweiseOffen", "kiKennzeichnung"] {
        assert!(t.get(feld).is_none(), "{feld} gibt es nicht mehr: {t}");
    }
    assert_eq!(t["titel"], "Ein erster Text");
    assert_eq!((t["revision"].as_i64(), t["woerter"].as_i64()), (Some(1), Some(4)));
    assert_eq!(t["veroeffentlicht"].as_bool(), Some(false));
    assert_eq!(t["slug"], "ein-erster-text");
    assert!(t["bloecke"][0]["id"].as_str().unwrap().starts_with("b-"));
    assert!(t["bloecke"][0].get("daten").is_none(), "leere Daten fallen weg");
    assert_eq!(t["bloecke"][1]["id"], "b-eigen");
    let liste = s.ok(&mut b, "texte_liste", json!({})).await;
    assert_eq!(ids(&liste), vec![id(&t)]);
    assert!(liste[0].get("bloecke").is_none(), "die Liste trägt keine Blöcke");
    // Der Verlauf hält das Anlegen mit Revision 1 fest, das Protokoll den Befehl (ohne Inhalt).
    let v = verlauf(&s, &mut b, &id(&t)).await;
    assert_eq!(v.iter().map(|e| (e["art"].as_str().unwrap(), e["revision"].as_i64())).collect::<Vec<_>>(), vec![("angelegt", Some(1))]);
    assert_eq!(gemeinsam::protokoll(&s, "text_anlegen").await, vec![(None, "erfolgreich".to_string(), None)]);
    // Ohne Konten gibt es keine eigenen Texte mehr (1.0.0): Der Bereich ist unbekannt.
    let a = s.befehl(&mut b, "texte_liste", json!({ "bereich": "eigene" })).await;
    assert_eq!((a.status, a.json["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("bereich")));
    // Ohne den Kopf der Oberfläche legt niemand etwas an.
    assert_eq!(ohne_api_kopf(&s, "text_anlegen", json!({ "titel": "Von außen" })).await.status, StatusCode::FORBIDDEN);
    assert_eq!(ids(&s.ok(&mut b, "texte_liste", json!({})).await), vec![id(&t)]);
}

#[tokio::test]
async fn konflikt_unveraendert_und_versionen() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let t = neuer_text(&s, &mut b, "Revisionen").await;
    let tid = id(&t);
    let mut bloecke = t["bloecke"].clone();
    bloecke[1]["text"] = json!("Eins zwei drei");
    let t2 = s.ok(&mut b, "text_speichern", json!({ "id": tid, "revision": 1, "beschreibung": "Für Alex", "bloecke": bloecke })).await;
    assert_eq!((t2["revision"].as_i64(), t2["woerter"].as_i64(), t2["titel"].as_str()), (Some(2), Some(4), Some("Revisionen")));
    assert_eq!(t2["bloecke"][0]["id"], t["bloecke"][0]["id"], "Block-Kennungen bleiben");
    // Dasselbe noch einmal (verlorene Bestätigung): keine neue Revision, kein Konflikt.
    let nochmal = s.ok(&mut b, "text_speichern", json!({ "id": tid, "revision": 1, "beschreibung": "Für Alex", "bloecke": bloecke })).await;
    assert_eq!(nochmal, t2);
    // `daten: {}` zählt wie keine Daten.
    let mut mit_leer = bloecke.clone();
    mit_leer[1]["daten"] = json!({});
    assert_eq!(s.ok(&mut b, "text_speichern", json!({ "id": tid, "revision": 2, "bloecke": mit_leer })).await["revision"], 2);
    // Ein veralteter Stand: Konflikt mit Kennung, Revision und Zeit, nichts überschrieben.
    let a = s.befehl(&mut b, "text_speichern", json!({ "id": tid, "revision": 1, "titel": "Fremd" })).await;
    assert_eq!(a.status, StatusCode::CONFLICT);
    assert_eq!(a.json["code"], "konflikt");
    assert_eq!(a.json["details"]["id"], tid.as_str());
    assert_eq!(a.json["details"]["revision"], 2);
    assert_eq!(a.json["details"]["geaendert"], t2["geaendert"]);
    assert_eq!(s.ok(&mut b, "text_lesen", json!({ "id": tid })).await["titel"], "Revisionen");
    // Umbenennen ist eine Revision; mit veralteter Revision ein Konflikt.
    let k = s.ok(&mut b, "text_umbenennen", json!({ "id": tid, "titel": "Neuer Titel", "revision": 2 })).await;
    assert_eq!((k["revision"].as_i64(), k.get("bloecke")), (Some(3), None));
    assert_eq!(s.befehl(&mut b, "text_umbenennen", json!({ "id": tid, "titel": "Anders", "revision": 2 })).await.status, StatusCode::CONFLICT);
    assert_eq!(s.befehl(&mut b, "text_umbenennen", json!({ "id": tid, "titel": "  ", "revision": 3 })).await.json["code"], "ungueltig");
    // Versionen: neueste zuerst, alle bleiben.
    let v = s.ok(&mut b, "text_versionen", json!({ "id": tid })).await;
    let revs: Vec<i64> = v.as_array().unwrap().iter().map(|x| x["revision"].as_i64().unwrap()).collect();
    assert_eq!(revs, vec![3, 2, 1]);
    assert_eq!((v[0]["titel"].as_str(), v[1]["woerter"].as_i64()), (Some("Neuer Titel"), Some(4)));
    // Ohne Konten nennt eine Version niemanden, der sie gespeichert hat (1.0.0).
    assert!(v[0].get("von").is_none(), "{v}");
    let alt = s.ok(&mut b, "text_version_lesen", json!({ "id": tid, "revision": 1 })).await;
    assert_eq!((alt["revision"].as_i64(), alt["titel"].as_str()), (Some(1), Some("Revisionen")));
    assert_eq!(alt["bloecke"].as_array().unwrap().len(), 2);
    assert_eq!(s.befehl(&mut b, "text_version_lesen", json!({ "id": tid, "revision": 9 })).await.status, StatusCode::NOT_FOUND);
    // Wiederherstellen ist ein gewöhnliches Speichern des alten Stands.
    let zurueck = s.ok(&mut b, "text_speichern", json!({ "id": tid, "revision": 3, "titel": alt["titel"], "bloecke": alt["bloecke"] })).await;
    assert_eq!((zurueck["revision"].as_i64(), &zurueck["bloecke"]), (Some(4), &alt["bloecke"]));
    // Jede Revision bleibt als Version. Der Verlauf (statt der früheren Ereignisse) nennt das
    // Anlegen und fasst die Bearbeitungen je Tag zusammen: die Revisionen 2 bis 4.
    let revs: Vec<i64> = s.ok(&mut b, "text_versionen", json!({ "id": tid })).await.as_array().unwrap().iter().map(|x| x["revision"].as_i64().unwrap()).collect();
    assert_eq!(revs, vec![4, 3, 2, 1]);
    let e = verlauf(&s, &mut b, &tid).await;
    assert_eq!((e[0]["art"].as_str(), e[0]["revision"].as_i64()), (Some("angelegt"), Some(1)));
    assert_eq!(e.iter().find(|x| x["art"] == "bearbeitet").expect("bearbeitet")["revision"], 2);
    assert_eq!(bearbeitete_revisionen(&e), 3, "{e:?}");
    // Das Protokoll nennt jedes Speichern mit der Kennung des Texts, auch den Konflikt.
    let p = gemeinsam::protokoll(&s, "text_speichern").await;
    assert_eq!(p.len(), 5);
    assert!(p.iter().all(|x| x.0.as_deref() == Some(tid.as_str())), "{p:?}");
    assert_eq!(p.iter().filter_map(|x| x.2.as_deref()).collect::<Vec<_>>(), vec!["konflikt"]);
    // Revisionen sind auch in der Datenbank unveränderlich.
    let f = sqlx::query("UPDATE text_revisionen SET titel = 'Fälschung' WHERE text_id = $1").bind(Uuid::parse_str(&tid).unwrap()).execute(&s.z.db).await;
    assert!(f.is_err());
}

#[tokio::test]
async fn eingaben_werden_geprueft() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    for (argumente, code) in [
        (json!({ "titel": "   " }), "ungueltig"),
        (json!({}), "ungueltig"),
        (json!({ "titel": "T", "bloecke": [{ "art": "gedicht", "text": "x" }] }), "ungueltig"),
        (json!({ "titel": "T", "bloecke": [{ "art": "tabelle", "daten": [1, 2] }] }), "ungueltig"),
        (json!({ "titel": "T", "bloecke": [{ "art": "abbildung", "daten": { "medien": "kein-medium" } }] }), "ungueltig"),
        (json!({ "titel": "T", "bloecke": [{ "art": "absatz", "text": "a".repeat(50_001) }] }), "zu_gross"),
        (json!({ "titel": "T", "kategorien": [Uuid::new_v4()] }), "ungueltig"),
        (json!({ "titel": "T", "kategorien": ["kategorie-gibtesnicht"] }), "ungueltig"),
        (json!({ "titel": "x".repeat(301) }), "zu_gross"),
    ] {
        let a = s.befehl(&mut b, "text_anlegen", argumente.clone()).await;
        assert_eq!(a.json["code"], code, "{argumente}: {}", a.text);
    }
    let viele: Vec<Value> = (0..5001).map(|_| json!({ "art": "umbruch" })).collect();
    assert_eq!(s.befehl(&mut b, "text_anlegen", json!({ "titel": "T", "bloecke": viele })).await.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(ids(&s.ok(&mut b, "texte_liste", json!({})).await).is_empty(), "nichts halb angelegt");
    assert_eq!(s.befehl(&mut b, "text_lesen", json!({ "id": "txt-fehlt" })).await.json["code"], "nicht_gefunden");
    assert_eq!(s.befehl(&mut b, "text_lesen", json!({ "id": Uuid::new_v4() })).await.json["code"], "nicht_gefunden");
}

#[tokio::test]
async fn slug_duplikat_und_veroeffentlichung() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let a = neuer_text(&s, &mut b, "Über die Größe der Bäume").await;
    let zweiter = neuer_text(&s, &mut b, "Über die Größe der Bäume").await;
    assert_eq!(a["slug"], "ueber-die-groesse-der-baeume");
    assert_eq!(zweiter["slug"], "ueber-die-groesse-der-baeume-2");
    // Unveröffentlicht folgt der Slug dem Titel …
    let a2 = s.ok(&mut b, "text_umbenennen", json!({ "id": id(&a), "titel": "Nächte im Juli", "revision": a["revision"] })).await;
    assert_eq!(a2["slug"], "naechte-im-juli");
    // … ab der ersten Veröffentlichung steht er fest, auch nach dem Zurückziehen.
    let v = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": id(&a), "veroeffentlicht": true })).await;
    let a3 = s.ok(&mut b, "text_umbenennen", json!({ "id": id(&a), "titel": "Ganz anders", "revision": v["revision"] })).await;
    assert_eq!(a3["slug"], "naechte-im-juli");
    let erst = a3["veroeffentlichtAm"].clone();
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": id(&a), "veroeffentlicht": false })).await;
    let wieder = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": id(&a), "veroeffentlicht": true })).await;
    assert_eq!(wieder["veroeffentlichtAm"], erst, "das Datum der ersten Veröffentlichung bleibt");
    // Duplizieren: eine eigenständige Kopie, unveröffentlicht.
    let kopie = s.ok(&mut b, "text_duplizieren", json!({ "id": id(&zweiter) })).await;
    assert_ne!(kopie["id"], zweiter["id"]);
    assert_eq!(kopie["titel"], "Über die Größe der Bäume (Kopie)");
    assert_eq!(kopie["slug"], "ueber-die-groesse-der-baeume-kopie");
    assert_eq!((kopie["revision"].as_i64(), kopie["veroeffentlicht"].as_bool()), (Some(1), Some(false)));
    assert_eq!(kopie["bloecke"], zweiter["bloecke"]);
    assert_eq!(s.ok(&mut b, "text_lesen", json!({ "id": id(&kopie) })).await["titel"], kopie["titel"]);
}

#[tokio::test]
async fn taxonomie_zaehlung_und_loeschen() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let recht = s.ok(&mut b, "kategorie_anlegen", json!({ "name": "Recht" })).await;
    assert_eq!((recht["name"].as_str(), recht["anzahl"].as_i64()), (Some("Recht"), Some(0)));
    let alltag = s.ok(&mut b, "kategorie_anlegen", json!({ "name": "  Ärger  im   Alltag " })).await;
    assert_eq!(alltag["name"], "Ärger im Alltag");
    // Ab Etappe 7 sind Kategorien die einzige Einordnung (docs/VEREINFACHUNG.md 4.10).
    for (befehl, args) in [("tag_anlegen", json!({ "name": "Recht" })), ("begriff_farbe_setzen", json!({ "id": id(&recht), "farbe": "#336699" }))] {
        assert_eq!(s.befehl(&mut b, befehl, args).await.json["code"], "unbekannt", "{befehl}");
    }
    assert_eq!(s.befehl(&mut b, "kategorie_anlegen", json!({ "name": "RECHT" })).await.json["code"], "ungueltig");
    assert_eq!(s.befehl(&mut b, "kategorie_anlegen", json!({ "name": " " })).await.json["code"], "ungueltig");
    let umbenannt = s.ok(&mut b, "kategorie_umbenennen", json!({ "id": id(&recht), "name": "RECHT" })).await;
    assert_eq!(umbenannt["name"], "RECHT", "die eigene Schreibweise darf sich ändern");
    assert_eq!(s.befehl(&mut b, "kategorie_umbenennen", json!({ "id": id(&recht), "name": "ärger im alltag" })).await.json["code"], "ungueltig");

    // Zuordnen: Doppelte fallen weg, die Reihenfolge bleibt.
    let erster = s.ok(&mut b, "text_anlegen", json!({ "titel": "Erster mit Begriffen", "kategorien": [id(&recht), id(&alltag), id(&recht)] })).await;
    assert_eq!(erster["kategorien"], json!([id(&recht), id(&alltag)]));
    let zweiter = s.ok(&mut b, "text_anlegen", json!({ "titel": "Zweiter mit Begriff", "kategorien": [id(&recht)] })).await;
    // Gezählt werden alle Texte.
    let tax = s.ok(&mut b, "taxonomie_liste", json!({})).await;
    assert_eq!(tax["kategorien"].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap()).collect::<Vec<_>>(), vec!["Ärger im Alltag", "RECHT"]);
    let zahl = |tax: &Value, bid: &str| {
        let x = tax["kategorien"].as_array().unwrap().iter().find(|x| x["id"] == bid).unwrap().clone();
        assert!(x.get("gesamt").is_none(), "{x}");
        x["anzahl"].as_i64().unwrap()
    };
    assert_eq!(zahl(&tax, &id(&recht)), 2);
    assert_eq!(zahl(&tax, &id(&alltag)), 1);

    // Löschen nimmt den Begriff aus allen Texten, mit neuer Revision.
    let r = s.ok(&mut b, "kategorie_loeschen", json!({ "id": id(&recht) })).await;
    assert_eq!(r["texte"], 2);
    let p2 = s.ok(&mut b, "text_lesen", json!({ "id": id(&erster) })).await;
    assert_eq!((p2["kategorien"].clone(), p2["revision"].as_i64()), (json!([id(&alltag)]), Some(2)));
    assert_eq!(s.ok(&mut b, "text_version_lesen", json!({ "id": id(&erster), "revision": 1 })).await["kategorien"], json!([id(&alltag)]), "die alte Version nennt den gelöschten Begriff nicht mehr");
    assert_eq!(s.ok(&mut b, "text_lesen", json!({ "id": id(&zweiter) })).await["revision"], 2);
    let revs: Vec<i64> = s.ok(&mut b, "text_versionen", json!({ "id": id(&erster) })).await.as_array().unwrap().iter().map(|x| x["revision"].as_i64().unwrap()).collect();
    assert_eq!(revs, vec![2, 1], "die neue Revision steht in den Versionen");
    assert_eq!(s.befehl(&mut b, "text_speichern", json!({ "id": id(&erster), "revision": 2, "kategorien": [id(&recht)] })).await.json["code"], "ungueltig");
    assert_eq!(s.befehl(&mut b, "kategorie_loeschen", json!({ "id": id(&recht) })).await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.ok(&mut b, "taxonomie_liste", json!({})).await, json!({ "kategorien": [{ "id": id(&alltag), "name": "Ärger im Alltag", "anzahl": 1 }] }));
}

#[tokio::test]
async fn taxonomie_zusammenfuehren() {
    // Ab 0.25.0 (Schreibwerkstatt › Einordnung): Eine Kategorie geht in einer anderen auf.
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let essay = s.ok(&mut b, "kategorie_anlegen", json!({ "name": "Essay" })).await;
    let essays = s.ok(&mut b, "kategorie_anlegen", json!({ "name": "Essays" })).await;
    let lehre = s.ok(&mut b, "kategorie_anlegen", json!({ "name": "Lehre" })).await;
    // An derselben Stelle, ohne Doppel; ein Text ohne den Begriff bleibt unberührt.
    let a = s.ok(&mut b, "text_anlegen", json!({ "titel": "Erster Beispieltext", "kategorien": [id(&lehre), id(&essays)] })).await;
    let zweiter = s.ok(&mut b, "text_anlegen", json!({ "titel": "Zweiter Beispieltext", "kategorien": [id(&essays), id(&essay)] })).await;
    let c = s.ok(&mut b, "text_anlegen", json!({ "titel": "Dritter Beispieltext", "kategorien": [id(&lehre)] })).await;
    let korb = s.ok(&mut b, "text_anlegen", json!({ "titel": "Im Papierkorb", "kategorien": [id(&essays)] })).await;
    s.ok(&mut b, "text_loeschen", json!({ "id": id(&korb) })).await;

    // Gleiche Kategorie, unbekanntes Ziel, unbekannte Kategorie: nichts ändert sich.
    let r = s.befehl(&mut b, "kategorie_zusammenfuehren", json!({ "id": id(&essays), "ziel": id(&essays) })).await;
    assert_eq!((r.status, r.json["details"]["feld"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("ziel")));
    let r = s.befehl(&mut b, "kategorie_zusammenfuehren", json!({ "id": id(&essays), "ziel": Uuid::new_v4() })).await;
    assert_eq!((r.status, r.json["details"]["feld"].as_str()), (StatusCode::NOT_FOUND, Some("ziel")));
    assert_eq!(s.befehl(&mut b, "kategorie_zusammenfuehren", json!({ "id": Uuid::new_v4(), "ziel": id(&essay) })).await.status, StatusCode::NOT_FOUND);
    assert_eq!(s.ok(&mut b, "text_lesen", json!({ "id": id(&a) })).await["revision"], 1);

    let r = s.ok(&mut b, "kategorie_zusammenfuehren", json!({ "id": id(&essays), "ziel": id(&essay) })).await;
    assert_eq!((r["ok"].as_bool(), r["texte"].as_i64()), (Some(true), Some(2)));
    assert_eq!((r["ziel"]["name"].as_str(), r["ziel"]["anzahl"].as_i64(), r["ziel"].get("farbe")), (Some("Essay"), Some(2), None));
    let a2 = s.ok(&mut b, "text_lesen", json!({ "id": id(&a) })).await;
    assert_eq!((a2["kategorien"].clone(), a2["revision"].as_i64()), (json!([id(&lehre), id(&essay)]), Some(2)));
    let b2 = s.ok(&mut b, "text_lesen", json!({ "id": id(&zweiter) })).await;
    assert_eq!((b2["kategorien"].clone(), b2["revision"].as_i64()), (json!([id(&essay)]), Some(2)));
    assert_eq!(s.ok(&mut b, "text_lesen", json!({ "id": id(&c) })).await["revision"], 1);
    let tax = s.ok(&mut b, "taxonomie_liste", json!({})).await;
    let namen: Vec<_> = tax["kategorien"].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(namen, vec!["Essay", "Lehre"]);
    // Der Text im Papierkorb trägt nach dem Wiederherstellen das Ziel, ohne neue Revision.
    s.ok(&mut b, "text_wiederherstellen", json!({ "id": id(&korb) })).await;
    let k2 = s.ok(&mut b, "text_lesen", json!({ "id": id(&korb) })).await;
    assert_eq!((k2["kategorien"].clone(), k2["revision"].as_i64()), (json!([id(&essay)]), Some(1)));
    assert_eq!(s.befehl(&mut b, "kategorie_zusammenfuehren", json!({ "id": id(&essays), "ziel": id(&essay) })).await.status, StatusCode::NOT_FOUND, "schon zusammengeführt");
    // Das Protokoll nennt jeden Versuch, gelungen ist genau einer (statt des früheren Ereignisses).
    let p = gemeinsam::protokoll(&s, "kategorie_zusammenfuehren").await;
    assert_eq!(p.iter().map(|x| x.2.as_deref()).collect::<Vec<_>>(), vec![Some("ungueltig"), Some("nicht_gefunden"), Some("nicht_gefunden"), None, Some("nicht_gefunden")]);
    assert_eq!((p[3].0.as_deref(), p[3].1.as_str()), (Some(id(&essays).as_str()), "erfolgreich"));
}

#[tokio::test]
async fn veroeffentlichte_texte_mit_vorhandenen_medien() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let bild = gemeinsam::medium_roh(&s, "Messstation.png", "image/png").await;
    // Ein Bild, das es beim Einfügen gab und das danach verschwindet (ab 0.2.0 lässt sich eine
    // unbekannte Kennung nicht mehr eintragen: Die Antwort verriete sonst, welche es gibt).
    let verschwunden = gemeinsam::medium_roh(&s, "Verschwunden.png", "image/png").await;
    let kat = s.ok(&mut b, "kategorie_anlegen", json!({ "name": "Fachtext" })).await;
    let t = s
        .ok(&mut b, "text_anlegen", json!({
            "titel": "Stadtklima im Quartier",
            "kategorien": [id(&kat)],
            "bloecke": [
                { "id": "b01", "art": "absatz", "text": "Einleitung" },
                { "id": "b02", "art": "abbildung", "text": "Die Station", "daten": { "medien": bild.to_string() } },
                { "id": "b03", "art": "bild_text", "text": "Gelöschtes Bild", "daten": { "medien": verschwunden.to_string() } }
            ]
        }))
        .await;
    let tid = id(&t);
    sqlx::query("DELETE FROM medien WHERE id = $1").bind(verschwunden).execute(&s.z.db).await.unwrap();

    // Veröffentlichte Texte für die Website: nur veröffentlichte, mit Namen und vorhandenen Medien.
    neuer_text(&s, &mut b, "Unveröffentlicht").await;
    assert!(publisher::inhalte::veroeffentlichte_texte(&s.z, publisher::inhalte::Fassung::Website).await.unwrap().is_empty());
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": tid, "veroeffentlicht": true })).await;
    let v = publisher::inhalte::veroeffentlichte_texte(&s.z, publisher::inhalte::Fassung::Website).await.unwrap();
    assert_eq!(v.len(), 1);
    let p = &v[0];
    // Ohne Konten kennt ein Text keine Person: Die Autorzeile bleibt leer (1.0.0).
    assert_eq!((p.titel.as_str(), p.slug.as_str(), p.autor.as_str(), p.revision), ("Stadtklima im Quartier", "stadtklima-im-quartier", "", 1));
    assert_eq!(p.kategorien, vec!["Fachtext".to_string()]);
    assert_eq!(p.medien, vec![bild], "nur Medien, die es gibt");
    assert_eq!(p.bloecke[1]["daten"]["medien"], bild.to_string());
    // Ein Medium im Papierkorb wird nicht mitveröffentlicht.
    sqlx::query("UPDATE medien SET papierkorb = 1 WHERE id = $1").bind(bild).execute(&s.z.db).await.unwrap();
    assert!(publisher::inhalte::veroeffentlichte_texte(&s.z, publisher::inhalte::Fassung::Website).await.unwrap()[0].medien.is_empty());
}
