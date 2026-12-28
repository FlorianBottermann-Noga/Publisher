//! Erhalt von Zeichenformaten und neuen Bausteinen über Revisionen.
use crate::gemeinsam;
use axum::http::StatusCode;
use gemeinsam::Browser;
use publisher::inhalte::{bloecke_pruefen, Block};
use serde_json::{json, Value};

#[tokio::test]
async fn zeichenformate_ueberleben_die_revision() {
    let s = gemeinsam::starten().await;
    let mut alex = Browser::default();
    let t = s.ok(&mut alex, "text_anlegen", json!({"titel":"Zeichenprobe","bloecke":[{"id":"a","art":"absatz","text":"😀 Beispiel","daten":{"formate":{"t":[{"von":3,"bis":11,"art":"fett"},{"von":3,"bis":11,"art":"kursiv"},{"von":11,"bis":11,"art":"fussnote","wert":"Quelle mit Umlaut: Höfe."},{"von":3,"bis":11,"art":"link","wert":"https://example.org/quelle"}]}}}]})).await;
    let id = &t["id"];
    let alt = t["bloecke"].clone();
    assert_eq!(s.ok(&mut alex,"text_lesen",json!({"id":id})).await["bloecke"],alt);
    let mut neu = alt.clone();neu[0]["daten"]["formate"]["t"][0]["art"]=json!("unterstrichen");
    s.ok(&mut alex,"text_speichern",json!({"id":id,"revision":1,"bloecke":neu})).await;
    let v = s.ok(&mut alex,"text_version_lesen",json!({"id":id,"revision":1})).await;
    assert_eq!(v["bloecke"],alt);
    // Ein zweites Fenster der Oberfläche liest denselben Bestand.
    assert_eq!(s.ok(&mut Browser::default(),"text_lesen",json!({"id":id})).await["revision"],2,"gemeinsamer Bestand");
}

#[test]
fn folgen_und_sammlungen_werden_begrenzt_und_sicher_geprueft() {
    let block = |art:&str,daten:Value| Block{id:"b1".into(),art:art.into(),text:String::new(),daten:Some(daten)};
    let b = bloecke_pruefen(vec![block("galerie",json!({"anordnung":"folge","spalten":2,"bilder":[{"medien":null,"unterschrift":"Beispiel","blasen":[{"art":"sprache","text":"<script>Hallo</script>"}]}],"formate":{"p0_b0":[{"von":8,"bis":13,"art":"fett"}]}}))]).unwrap();
    assert_eq!(b[0].daten.as_ref().unwrap()["bilder"][0]["blasen"][0]["text"],"<script>Hallo</script>");
    for daten in [json!({"spalten":4,"bilder":[]}),json!({"bilder":[{"medien":"ungueltig"}]}),json!({"bilder":[{"medien":null,"blasen":[{"art":"html","text":"x"}]}]}),json!({"bilder":vec![json!({"medien":null});61]}),json!({"anordnung":"karussell"})] {
        assert!(bloecke_pruefen(vec![block("galerie",daten)]).is_err());
    }
    // Ältere Arten kommen in der Form ab Etappe 3 an (`bloecke::neue_form`).
    let alt: Vec<Block> = serde_json::from_value(json!([{"art":"bildfolge","daten":{"bilder":[]}},{"art":"text_bild","text":"x"}])).unwrap();
    assert_eq!(alt.iter().map(|b|(b.art.as_str(),b.daten.as_ref().unwrap().clone())).collect::<Vec<_>>(), [("galerie",json!({"bilder":[],"anordnung":"folge"})),("bild_text",json!({"bildseite":"rechts"}))]);
    // Gespeichert wird nur „rechts“; `bild` bleibt ein Medienschlüssel.
    for (seite, gespeichert) in [(json!("links"),Some(false)),(json!(null),Some(false)),(json!("rechts"),Some(true)),(json!("oben"),None),(json!(1),None)] {
        let b = bloecke_pruefen(vec![block("bild_text",json!({"bildseite":seite}))]);
        assert_eq!(b.map(|b|b[0].daten.as_ref().and_then(|d|d.get("bildseite")).is_some()).ok(), gespeichert, "{seite}");
    }
    assert!(bloecke_pruefen(vec![block("fragen",json!({"eintraege":vec![json!({});31]}))]).is_err());
    for art in ["karten","kennzahlen","fragen","zeitleiste"] {
        assert!(bloecke_pruefen(vec![block(art,json!({"eintraege":[{}]}))]).is_ok());
    }
    assert!(bloecke_pruefen(vec![block("checkliste",json!({"erledigt":[true,false]}))]).is_ok());
    assert!(bloecke_pruefen(vec![block("checkliste",json!({"erledigt":["ja"]}))]).is_err());
}

#[tokio::test]
async fn bildfolgen_pruefen_ihre_medien() {
    let s=gemeinsam::starten().await;
    let mut alex=Browser::default();
    let bildfolge=|m:Value| json!({"titel":"Bildfolge","bloecke":[{"art":"bildfolge","daten":{"spalten":1,"bilder":[{"medien":m,"blasen":[]}]}}]});
    let r=s.befehl(&mut alex,"text_anlegen",bildfolge(json!(uuid::Uuid::new_v4()))).await;
    assert_eq!(r.status,StatusCode::NOT_FOUND,"unbekanntes Medium");
    let pdf=gemeinsam::medium_roh(&s,"Notiz.pdf","application/pdf").await;
    let r=s.befehl(&mut alex,"text_anlegen",bildfolge(json!(pdf))).await;
    assert_eq!(r.status,StatusCode::UNPROCESSABLE_ENTITY,"nur Bilder");
    let bild=gemeinsam::medium_roh(&s,"Bild vom Hof.png","image/png").await;
    s.ok(&mut alex,"text_anlegen",bildfolge(json!(bild))).await;
}
