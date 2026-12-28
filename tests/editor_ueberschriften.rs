//! Überschriften in vier Ebenen bleiben im Text und in der Revision erhalten.
use crate::gemeinsam;
use gemeinsam::Browser;
use serde_json::json;
#[tokio::test]
async fn vier_ebenen_in_text_und_revision() {
    let s = gemeinsam::starten().await; let mut alex = Browser::default();
    let bloecke = json!([{"id":"h1","art":"ueberschrift","text":"Kapitel","daten":{"ebene":1}}, {"id":"h2","art":"ueberschrift","text":"Abschnitt","daten":{"ebene":2}}, {"id":"h3","art":"ueberschrift","text":"Unterabschnitt","daten":{"ebene":3}}, {"id":"h4","art":"ueberschrift","text":"Detail","daten":{"ebene":4}}]);
    let t = s.ok(&mut alex, "text_anlegen", json!({"titel":"Manuskript","bloecke":bloecke})).await; let id = t["id"].clone();
    let gelesen = s.ok(&mut alex, "text_lesen", json!({"id":id})).await; assert_eq!(gelesen["bloecke"], bloecke);
    s.ok(&mut alex, "text_speichern", json!({"id":id,"revision":gelesen["revision"],"titel":"Manuskript überarbeitet"})).await;
    let v = s.ok(&mut alex, "text_version_lesen", json!({"id":id,"revision":gelesen["revision"]})).await; assert_eq!(v["bloecke"], bloecke);
}
