//! Papierkorb der Texte ab 0.19.0 (`src/inhalte/papierkorb.rs`, docs/TEXTE.md): `text_loeschen`
//! legt einen Text in den Papierkorb, wo er für alle übrigen Wege (Listen, Editor, Website) fehlt,
//! bis er wiederhergestellt oder endgültig gelöscht wird oder seine Frist abläuft. Die Frist ist ab
//! 1.0.0 fest 30 Tage (docs/VEREINFACHUNG.md 4.8).

use crate::gemeinsam;

use axum::http::StatusCode;
use gemeinsam::{Browser, Testserver};
use publisher::zeit::{Dauer, Zeitpunkt};
use serde_json::{json, Value};
use uuid::Uuid;

fn id(v: &Value) -> String { v["id"].as_str().unwrap_or_else(|| panic!("keine id in {v}")).to_string() }

fn kennung(text: &str) -> Uuid { Uuid::parse_str(text).expect("Kennung") }

/// Die Texte, die das Programm nach Ablauf der Frist von selbst gelöscht hat (Protokoll).
async fn von_selbst(s: &Testserver) -> Vec<String> {
    gemeinsam::protokoll(s, "papierkorb_frist_abgelaufen").await.into_iter().map(|x| x.0.expect("mit Kennung")).collect()
}

async fn text(s: &Testserver, b: &mut Browser, titel: &str) -> String {
    let t = s.ok(b, "text_anlegen", json!({ "titel": titel, "bloecke": [{ "art": "absatz", "text": format!("Inhalt von {titel}.") }] })).await;
    id(&t)
}

fn ids(liste: &Value) -> Vec<String> { liste.as_array().unwrap().iter().map(id).collect() }

/// Die Texte der Liste ohne die Seiten der Einrichtung (auch sie sind Texte).
fn ohne_seiten(liste: &Value) -> Vec<String> { liste.as_array().unwrap().iter().filter(|t| t["ort"] != "seite").map(id).collect() }

async fn im_papierkorb(s: &Testserver, b: &mut Browser) -> Vec<String> { ids(&s.ok(b, "texte_papierkorb", json!({})).await["texte"]) }

/// Setzt den Zeitpunkt des Löschens zurück, als läge der Text schon `tage` Tage im Papierkorb.
async fn geloescht_vor(s: &Testserver, text: &str, tage: i64) {
    sqlx::query("UPDATE texte SET geloescht_am = $2 WHERE id = $1")
        .bind(kennung(text))
        .bind(Zeitpunkt::jetzt() - Dauer::tage(tage))
        .execute(&s.z.db)
        .await
        .unwrap();
}

async fn gibt_es(s: &Testserver, text: &str) -> bool {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1)").bind(kennung(text)).fetch_one(&s.z.db).await.unwrap()
}

/// Stunden bis `endgueltigAm` einer Antwort von `text_loeschen`.
fn stunden_bis(r: &Value) -> i64 {
    let bis = Zeitpunkt::rfc3339_lesen(r["endgueltigAm"].as_str().unwrap()).unwrap();
    (bis - Zeitpunkt::jetzt()).ganze_stunden()
}

/// Löschen, ansehen, wiederherstellen, endgültig löschen; die Website folgt mit der nächsten
/// Veröffentlichung, der Text bleibt dabei vorgemerkt.
#[tokio::test]
async fn loeschen_wiederherstellen_endgueltig() {
    let (s, mut b) = gemeinsam::eingerichtet("Alex Beispiel", "Texte über Stadtklima.").await;
    let t = s.ok(&mut b, "text_anlegen", json!({ "titel": "Hitze im Hof", "bloecke": [{ "art": "absatz", "text": "Der Hof wird im Sommer heiß." }] })).await;
    let (tid, slug) = (id(&t), t["slug"].as_str().unwrap().to_string());
    let bleibt = text(&s, &mut b, "Schatten am Fluss").await;
    s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": tid, "veroeffentlicht": true })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let seite = format!("/beitraege/{slug}");
    assert_eq!(s.website(&seite).await.status, StatusCode::OK);

    // In den Papierkorb, mit der Frist der Website (Vorgabe 30 Tage).
    let r = s.ok(&mut b, "text_loeschen", json!({ "id": tid })).await;
    assert_eq!((r["ok"].as_bool(), r["geloescht"].as_bool(), r["papierkorb"].as_bool()), (Some(true), Some(true), Some(true)), "{r}");
    assert!((29 * 24..=30 * 24).contains(&stunden_bis(&r)), "{r}");
    // Statt des früheren Ereignisses nennt das Protokoll den Befehl mit der Kennung des Texts.
    assert_eq!(gemeinsam::protokoll(&s, "text_loeschen").await, vec![(Some(tid.clone()), "erfolgreich".to_string(), None)]);

    // Für alle übrigen Wege fehlt er.
    assert_eq!(ohne_seiten(&s.ok(&mut b, "texte_liste", json!({})).await), vec![bleibt.clone()]);
    let zuletzt = s.ok(&mut b, "texte_zuletzt", json!({})).await.to_string();
    assert!(!zuletzt.contains(&tid), "{zuletzt}");
    let l = s.befehl(&mut b, "text_lesen", json!({ "id": tid })).await;
    assert_eq!(l.status, StatusCode::NOT_FOUND, "{}", l.text);
    assert_eq!(l.json["details"], json!({ "papierkorb": true, "id": tid }), "{}", l.text);
    // Befehle zu KI, Quellen, Gliederung und Zusammenarbeit gibt es ab 1.0.0 nicht mehr; sie
    // stünden hier nur noch als „unbekannt“.
    for (befehl, argumente) in [
        ("text_speichern", json!({ "id": tid, "revision": 1, "bloecke": [{ "art": "absatz", "text": "x" }] })),
        ("text_umbenennen", json!({ "id": tid, "titel": "Neu", "revision": 1 })),
        ("text_duplizieren", json!({ "id": tid })),
        ("text_veroeffentlichung_setzen", json!({ "id": tid, "veroeffentlicht": false })),
        ("text_verlauf", json!({ "id": tid })),
        ("text_versionen", json!({ "id": tid })),
        ("text_version_lesen", json!({ "id": tid, "revision": 1 })),
        ("text_vorschaubild_setzen", json!({ "id": tid, "medium": null })),
        ("text_gliederung_setzen", json!({ "id": tid, "gliederung": "oben" })),
        ("text_loeschen", json!({ "id": tid })),
    ] {
        let a = s.befehl(&mut b, befehl, argumente).await;
        if befehl == "text_loeschen" {
            // Wie bis 0.18.0: einen fehlenden Text zu löschen ist kein Fehler.
            assert_eq!((a.status, a.json["geloescht"].as_bool()), (StatusCode::OK, Some(false)), "{}", a.text);
        } else {
            assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::NOT_FOUND, Some("nicht_gefunden")), "{befehl}: {}", a.text);
        }
    }

    // Der Papierkorb nennt den Text mit Frist; ohne Konten ohne Angabe, wer ihn gelöscht hat.
    let p = s.ok(&mut b, "texte_papierkorb", json!({})).await;
    assert_eq!(p["tage"].as_i64(), Some(30), "{p}");
    let eintrag = &p["texte"][0];
    assert_eq!(id(eintrag), tid);
    assert_eq!(eintrag["titel"], "Hitze im Hof");
    for feld in ["geloeschtVon", "autor"] {
        assert!(eintrag.get(feld).is_none(), "{feld} gibt es nicht mehr: {eintrag}");
    }
    assert_eq!(eintrag["endgueltigAm"], r["endgueltigAm"]);
    assert_eq!((eintrag["vorgemerkt"].as_bool(), eintrag["online"].as_bool()), (Some(true), Some(true)), "{eintrag}");

    // Die Website zieht ihn mit der nächsten Veröffentlichung zurück.
    assert_eq!(s.website(&seite).await.status, StatusCode::OK, "bis zur Veröffentlichung bleibt er online");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website(&seite).await.status, StatusCode::NOT_FOUND);
    let p = s.ok(&mut b, "texte_papierkorb", json!({})).await;
    assert_eq!((p["texte"][0]["vorgemerkt"].as_bool(), p["texte"][0]["online"].as_bool()), (Some(true), Some(false)), "{p}");

    // Endgültig löschen geht nur aus dem Papierkorb.
    let a = s.befehl(&mut b, "text_endgueltig_loeschen", json!({ "id": bleibt })).await;
    assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_im_papierkorb")), "{}", a.text);
    assert!(gibt_es(&s, &bleibt).await);

    // Wiederherstellen: unverändert, vorgemerkt; die nächste Veröffentlichung bringt ihn zurück.
    let w = s.ok(&mut b, "text_wiederherstellen", json!({ "id": tid })).await;
    assert_eq!((w["ok"].as_bool(), w["wiederhergestellt"].as_bool()), (Some(true), Some(true)), "{w}");
    assert_eq!(w["text"]["id"], tid.as_str());
    assert_eq!(w["text"]["revision"], 1);
    assert_eq!(s.ok(&mut b, "text_wiederherstellen", json!({ "id": tid })).await["wiederhergestellt"], false, "zweimal ist kein Fehler");
    assert_eq!(gemeinsam::protokoll(&s, "text_wiederherstellen").await, vec![(Some(tid.clone()), "erfolgreich".to_string(), None); 2]);
    let l = s.ok(&mut b, "text_lesen", json!({ "id": tid })).await;
    assert_eq!((l["titel"].as_str(), l["revision"].as_i64()), (Some("Hitze im Hof"), Some(1)));
    assert!(im_papierkorb(&s, &mut b).await.is_empty());
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(s.website(&seite).await.status, StatusCode::OK);

    // Endgültig: mit allen Revisionen und dem Verlauf; danach ist er nirgends mehr, auch nicht
    // im Papierkorb.
    s.ok(&mut b, "text_loeschen", json!({ "id": tid })).await;
    let r = s.ok(&mut b, "text_endgueltig_loeschen", json!({ "id": tid })).await;
    assert_eq!((r["ok"].as_bool(), r["geloescht"].as_bool()), (Some(true), Some(true)), "{r}");
    assert!(!gibt_es(&s, &tid).await);
    for tabelle in ["text_revisionen", "text_ereignisse", "text_begriffe"] {
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {tabelle} WHERE text_id = $1"))).bind(kennung(&tid)).fetch_one(&s.z.db).await.unwrap();
        assert_eq!(n, 0, "{tabelle}");
    }
    assert_eq!(gemeinsam::protokoll(&s, "text_endgueltig_loeschen").await[1], (Some(tid.clone()), "erfolgreich".to_string(), None));
    let l = s.befehl(&mut b, "text_lesen", json!({ "id": tid })).await;
    assert_eq!(l.status, StatusCode::NOT_FOUND);
    assert!(l.json["details"].get("papierkorb").is_none(), "{}", l.text);
    assert_eq!(s.ok(&mut b, "text_endgueltig_loeschen", json!({ "id": tid })).await["geloescht"], false);
    assert_eq!(s.befehl(&mut b, "text_wiederherstellen", json!({ "id": tid })).await.status, StatusCode::NOT_FOUND);
    assert!(im_papierkorb(&s, &mut b).await.is_empty());
}

/// Ab 1.0.0 bleibt ein Text 30 Tage im Papierkorb, fest; eine Frist aus einer älteren Fassung in
/// `einstellungen` gilt nicht mehr. Das Aufräumen löscht abgelaufene Texte endgültig.
#[tokio::test]
async fn dreissig_tage_und_aufraeumen() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    publisher::db::einstellung_setzen(&s.z.db, "papierkorb.tage", &json!(7)).await.unwrap();
    let p = s.ok(&mut b, "texte_papierkorb", json!({})).await;
    assert_eq!((p["tage"].as_i64(), p.get("fristen")), (Some(30), None), "{p}");
    assert_eq!(s.befehl(&mut b, "papierkorb_frist_setzen", json!({ "tage": 7 })).await.status, StatusCode::NOT_FOUND, "nicht mehr einstellbar");

    let alt = text(&s, &mut b, "Lange gelöscht").await;
    let frisch = text(&s, &mut b, "Gerade gelöscht").await;
    let neuer = text(&s, &mut b, "Vor 29 Tagen gelöscht").await;
    let r = s.ok(&mut b, "text_loeschen", json!({ "id": alt })).await;
    assert!((29 * 24..=30 * 24).contains(&stunden_bis(&r)), "{r}");
    s.ok(&mut b, "text_loeschen", json!({ "id": frisch })).await;
    s.ok(&mut b, "text_loeschen", json!({ "id": neuer })).await;

    // 31 Tage später: Der alte Text ist abgelaufen und fehlt sofort, die jüngeren nicht.
    geloescht_vor(&s, &alt, 31).await;
    geloescht_vor(&s, &neuer, 29).await;
    let mut da = im_papierkorb(&s, &mut b).await;
    da.sort();
    let mut erwartet = vec![frisch.clone(), neuer.clone()];
    erwartet.sort();
    assert_eq!(da, erwartet);
    assert_eq!(s.befehl(&mut b, "text_wiederherstellen", json!({ "id": alt })).await.status, StatusCode::NOT_FOUND, "abgelaufen");
    assert_eq!(publisher::inhalte::papierkorb_aufraeumen(&s.z).await.unwrap(), 1);
    assert!(!gibt_es(&s, &alt).await && gibt_es(&s, &frisch).await && gibt_es(&s, &neuer).await);
    assert_eq!(publisher::inhalte::papierkorb_aufraeumen(&s.z).await.unwrap(), 0);
    // Im Protokoll: von selbst gelöscht, mit der Kennung des Texts.
    assert_eq!(von_selbst(&s).await, vec![alt.to_string()]);
    let arten: Vec<String> = sqlx::query_scalar("SELECT DISTINCT art FROM protokoll WHERE name = 'papierkorb_frist_abgelaufen'").fetch_all(&s.z.db).await.unwrap();
    assert_eq!(arten, ["automatisch"]);
}

/// `papierkorb_leeren` löscht genau die genannten Texte, soweit sie im Papierkorb liegen.
#[tokio::test]
async fn papierkorb_leeren_nur_was_genannt_ist() {
    let s = gemeinsam::starten().await;
    let mut alex = Browser::default();
    let a = text(&s, &mut alex, "Erster").await;
    let b = text(&s, &mut alex, "Zweiter").await;
    let spaeter = text(&s, &mut alex, "Gerade erst gelöscht").await;
    let aktiv = text(&s, &mut alex, "Bleibt").await;
    for t in [&a, &b, &spaeter] {
        s.ok(&mut alex, "text_loeschen", json!({ "id": t })).await;
    }
    assert_eq!(s.befehl(&mut alex, "papierkorb_leeren", json!({})).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    let zu_viele: Vec<String> = (0..5001).map(|_| Uuid::new_v4().to_string()).collect();
    assert_eq!(s.befehl(&mut alex, "papierkorb_leeren", json!({ "ids": zu_viele })).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    // Die Oberfläche schickt, was sie zeigt; was danach gelöscht wurde, bleibt.
    let r = s.ok(&mut alex, "papierkorb_leeren", json!({ "ids": [a, b, aktiv, "keine-kennung", Uuid::new_v4()] })).await;
    assert_eq!(r, json!({ "ok": true, "geloescht": 2 }));
    assert!(!gibt_es(&s, &a).await && !gibt_es(&s, &b).await);
    assert_eq!(im_papierkorb(&s, &mut alex).await, vec![spaeter.clone()]);
    assert_eq!(ohne_seiten(&s.ok(&mut alex, "texte_liste", json!({})).await), vec![aktiv.clone()]);
    assert_eq!(s.ok(&mut alex, "papierkorb_leeren", json!({ "ids": [] })).await["geloescht"], 0);
}
