//! Kategorien direkt in der Textübersicht (ab 0.1.7; ab Etappe 7 ohne Schlagworte): Nachweise über
//! `POST /api/befehl`.
//!
//! Die Übersicht speichert über denselben Befehl wie der Editor (`text_speichern {id, revision,
//! kategorien}`); Revisionskonflikte sind deshalb dieselben. Hier steht, dass das für den
//! schlanken Aufruf ohne Titel und Blöcke genauso gilt: ein veralteter Stand überschreibt nichts.

use crate::gemeinsam;

use axum::http::{Request, StatusCode};
use gemeinsam::{Browser, Testserver};
use serde_json::{json, Value};
use uuid::Uuid;

fn id(v: &Value) -> String {
    v["id"].as_str().expect("id").to_string()
}

async fn neuer_text(s: &Testserver, b: &mut Browser, titel: &str) -> Value {
    s.ok(b, "text_anlegen", json!({ "titel": titel, "bloecke": [{ "art": "absatz", "text": "Kim Beispiel schreibt einen kurzen Absatz." }] })).await
}

fn kennung(text: &str) -> Uuid { Uuid::parse_str(text).expect("Kennung") }

/// Kategorien und Revision eines Texts direkt aus der Datenbank.
async fn stand(s: &Testserver, text: &str) -> (Vec<String>, i64) {
    let k: Vec<Uuid> = sqlx::query_scalar("SELECT begriff_id FROM text_begriffe WHERE text_id = $1 ORDER BY folge").bind(kennung(text)).fetch_all(&s.z.db).await.unwrap();
    let r: i64 = sqlx::query_scalar("SELECT revision FROM texte WHERE id = $1").bind(kennung(text)).fetch_one(&s.z.db).await.unwrap();
    (k.iter().map(Uuid::to_string).collect(), r)
}

/// Ein Befehl ohne den Kopf `X-Publisher-Api`, wie ihn eine fremde Seite schicken könnte.
async fn ohne_api_kopf(s: &Testserver, name: &str, argumente: Value) -> gemeinsam::Antwort {
    let anfrage = Request::post("/api/befehl")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(json!({ "name": name, "argumente": argumente }).to_string()))
        .unwrap();
    s.anfrage(anfrage).await
}

#[tokio::test]
async fn einordnung_speichert_wie_der_editor() {
    let s = gemeinsam::starten().await;
    let mut kim = Browser::default();
    let t = neuer_text(&s, &mut kim, "Stadtklima im Quartier").await;
    let tid = id(&t);
    let fach = id(&s.ok(&mut kim, "kategorie_anlegen", json!({ "name": "Fachtext" })).await);
    let essay = id(&s.ok(&mut kim, "kategorie_anlegen", json!({ "name": "Essay" })).await);

    // Nur die Einordnung: Titel und Blöcke bleiben, es entsteht eine neue Revision mit Schnappschuss.
    let a = s.ok(&mut kim, "text_speichern", json!({ "id": tid, "revision": 1, "kategorien": [essay, fach] })).await;
    assert_eq!(a["kategorien"], json!([essay, fach]), "Reihenfolge wie gewählt");
    assert_eq!((a["revision"].as_i64(), a["titel"].as_str()), (Some(2), Some("Stadtklima im Quartier")));
    assert_eq!(a["bloecke"], t["bloecke"]);
    let snap: String = sqlx::query_scalar("SELECT kategorien FROM text_revisionen WHERE text_id = $1 AND revision = 2").bind(kennung(&tid)).fetch_one(&s.z.db).await.unwrap();
    assert_eq!(serde_json::from_str::<Value>(&snap).unwrap(), json!([essay, fach]));
    // Schlagworte gibt es ab Etappe 7 nicht mehr: Was eine ältere Oberfläche schickt, ändert nichts.
    let b = s.ok(&mut kim, "text_speichern", json!({ "id": tid, "revision": 2, "tags": [fach] })).await;
    assert_eq!((b["revision"].as_i64(), &b["kategorien"], b.get("tags")), (Some(2), &json!([essay, fach]), None));
    let b = s.ok(&mut kim, "text_speichern", json!({ "id": tid, "revision": 2, "kategorien": [fach, essay] })).await;
    assert_eq!((b["revision"].as_i64(), &b["kategorien"]), (Some(3), &json!([fach, essay])), "neue Reihenfolge");
    // Die Übersicht liest denselben Stand.
    let liste = s.ok(&mut kim, "texte_liste", json!({})).await;
    assert_eq!((&liste[0]["kategorien"], liste[0]["revision"].as_i64()), (&json!([fach, essay]), Some(3)));
    // Alle entfernen.
    let c = s.ok(&mut kim, "text_speichern", json!({ "id": tid, "revision": 3, "kategorien": [] })).await;
    assert_eq!((&c["kategorien"], c["revision"].as_i64()), (&json!([]), Some(4)));

    // Ein veralteter Stand überschreibt nichts: 409 mit der aktuellen Revision.
    let k = s.befehl(&mut kim, "text_speichern", json!({ "id": tid, "revision": 2, "kategorien": [fach] })).await;
    assert_eq!((k.status, k.json["code"].as_str()), (StatusCode::CONFLICT, Some("konflikt")));
    assert_eq!(k.json["details"]["revision"], 4);
    assert_eq!(stand(&s, &tid).await, (vec![], 4));
    // Unverändert mitgeschickt ist kein Konflikt und keine Revision (Wiederholung nach verlorener Antwort).
    assert_eq!(s.ok(&mut kim, "text_speichern", json!({ "id": tid, "revision": 3, "kategorien": [] })).await["revision"], 4);

    // Eingaben: nur vorhandene Kategorien, höchstens 100.
    for (args, status) in [
        (json!({ "id": tid, "revision": 4, "kategorien": [Uuid::new_v4().to_string()] }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "id": tid, "revision": 4, "kategorien": ["'); DELETE FROM texte; --"] }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "id": tid, "revision": 4, "kategorien": "Fachtext" }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "id": tid, "revision": 4, "kategorien": (0..101).map(|_| Uuid::new_v4().to_string()).collect::<Vec<_>>() }), StatusCode::PAYLOAD_TOO_LARGE),
    ] {
        assert_eq!(s.befehl(&mut kim, "text_speichern", args.clone()).await.status, status, "{args}");
    }
    assert_eq!(stand(&s, &tid).await, (vec![], 4), "abgelehnte Aufrufe ändern nichts");

    // Statt Sitzung und CSRF-Nachweis schützt ab 1.0.0 der Kopf der eigenen Oberfläche (src/web.rs):
    // ohne ihn schreibt niemand.
    let a = ohne_api_kopf(&s, "text_speichern", json!({ "id": tid, "revision": 4, "kategorien": [fach] })).await;
    assert_eq!(a.status, StatusCode::FORBIDDEN, "{}", a.text);
    assert_eq!(stand(&s, &tid).await, (vec![], 4));
}
