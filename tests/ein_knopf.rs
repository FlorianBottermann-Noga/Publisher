//! Ein Knopf zum Veröffentlichen (docs/VEREINFACHUNG.md › Etappe 1, V2/E29): Ein Text sagt selbst,
//! ob er auf die Website gehört und wann er erscheint (`text_website_setzen`). „Veröffentlichen“
//! übernimmt die gespeicherte Revision jedes Texts, für den etwas wartet; was die Person nicht
//! anhakt (`zurueckhalten`), bleibt, wie es ist, und zurückgehalten, bis es mitgeht.

use crate::gemeinsam::{self, Browser, Testserver};
use publisher::zeit::{Dauer, Zeitpunkt};
use serde_json::{json, Value};

fn id(v: &Value) -> String { v["id"].as_str().expect("id").to_string() }

async fn anlegen(s: &Testserver, b: &mut Browser, titel: &str, text: &str) -> String {
    id(&s.ok(b, "text_anlegen", json!({ "titel": titel, "bloecke": [{ "art": "absatz", "text": text }] })).await)
}

async fn lesen(s: &Testserver, b: &mut Browser, t: &str) -> Value { s.ok(b, "text_lesen", json!({ "id": t })).await }

/// Was das Fenster „Veröffentlichen“ zeigt: je Text (Kennung, Änderung, zurückgehalten), sortiert.
async fn wartend(s: &Testserver, b: &mut Browser) -> Vec<(String, String, bool)> {
    let v = s.ok(b, "website_veroeffentlichung", json!({})).await;
    let mut l: Vec<_> = v["texte"].as_array().expect("texte").iter()
        .map(|x| (x["textId"].as_str().unwrap().to_string(), x["aenderung"].as_str().unwrap().to_string(), x["zurueckgehalten"].as_bool().unwrap()))
        .collect();
    l.sort();
    l
}

/// Die Texte der letzten Veröffentlichung: (Kennung, Revision).
async fn im_stand(s: &Testserver) -> Vec<(String, i64)> {
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    let st: Value = serde_json::from_str(&inhalt).unwrap();
    let mut l: Vec<_> = st["texte"].as_array().unwrap().iter().map(|t| (t["id"].as_str().unwrap().to_string(), t["revision"].as_i64().unwrap())).collect();
    l.sort();
    l
}

fn sortiert(mut l: Vec<(String, String, bool)>) -> Vec<(String, String, bool)> { l.sort(); l }

fn eintrag(t: &str, aenderung: &str, zurueck: bool) -> (String, String, bool) { (t.to_string(), aenderung.to_string(), zurueck) }

#[tokio::test]
async fn ein_knopf_uebernimmt_die_gespeicherte_revision_und_haelt_zurueck() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;

    // Ein neuer Text bleibt hier; für ihn wartet nichts.
    let a = anlegen(&s, &mut b, "Erster Beitrag", "Erste Fassung.").await;
    let k = lesen(&s, &mut b, &a).await;
    assert_eq!((k["ort"].as_str(), &k["websiteAenderung"], k["zurueckgehalten"].as_bool()), (Some("hier"), &Value::Null, Some(false)), "{k}");
    assert!(wartend(&s, &mut b).await.is_empty());

    // Auf die Website: Er wartet als „neu“; die Website-Fassung bleibt leer, bis veröffentlicht wird.
    let k = s.ok(&mut b, "text_website_setzen", json!({ "id": a, "ort": "beitrag" })).await;
    assert_eq!((k["ort"].as_str(), k["websiteAenderung"].as_str(), k["veroeffentlicht"].as_bool(), k["status"]["website"].as_str()),
        (Some("beitrag"), Some("neu"), Some(false), Some("nicht_online")), "{k}");
    let z = anlegen(&s, &mut b, "Zweiter Beitrag", "Noch nicht fertig.").await;
    s.ok(&mut b, "text_website_setzen", json!({ "id": z, "ort": "beitrag" })).await;
    assert_eq!(wartend(&s, &mut b).await, sortiert(vec![eintrag(&a, "neu", false), eintrag(&z, "neu", false)]));

    // Veröffentlichen ohne Häkchen beim zweiten: Nur der erste geht online; der zweite bleibt
    // zurückgehalten und wartet weiter.
    let v = s.ok(&mut b, "website_veroeffentlichen", json!({ "zurueckhalten": [z] })).await;
    assert_eq!(v["texte"], json!([{ "textId": z, "titel": "Zweiter Beitrag", "aenderung": "neu", "zurueckgehalten": true }]), "{v}");
    let ka = lesen(&s, &mut b, &a).await;
    assert_eq!((ka["status"]["website"].as_str(), &ka["websiteAenderung"]), (Some("online"), &Value::Null), "{ka}");
    let rev1 = ka["revision"].as_i64().unwrap();
    assert_eq!(im_stand(&s).await, vec![(a.clone(), rev1)]);
    let kz = lesen(&s, &mut b, &z).await;
    assert_eq!((kz["status"]["website"].as_str(), kz["zurueckgehalten"].as_bool()), (Some("nicht_online"), Some(true)), "{kz}");

    // Bearbeiten: Die neue Revision wartet; die Website zeigt weiter die veröffentlichte.
    let neu = s.ok(&mut b, "text_speichern", json!({ "id": a, "revision": rev1, "bloecke": [{ "art": "absatz", "text": "Zweite Fassung." }] })).await;
    let rev2 = neu["revision"].as_i64().unwrap();
    assert!(rev2 > rev1);
    let ka = lesen(&s, &mut b, &a).await;
    assert_eq!((ka["websiteAenderung"].as_str(), ka["status"]["onlineRevision"].as_i64()), (Some("revision"), Some(rev1)), "{ka}");
    assert_eq!(wartend(&s, &mut b).await, sortiert(vec![eintrag(&a, "revision", false), eintrag(&z, "neu", true)]));

    // Wieder ohne den zweiten: Der erste geht mit Revision 2 online.
    s.ok(&mut b, "website_veroeffentlichen", json!({ "zurueckhalten": [z] })).await;
    assert_eq!(im_stand(&s).await, vec![(a.clone(), rev2)]);
    // Jetzt mit Häkchen: Der zweite geht mit, zurückgehalten ist nichts mehr.
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let kz = lesen(&s, &mut b, &z).await;
    assert_eq!((kz["status"]["website"].as_str(), kz["zurueckgehalten"].as_bool(), &kz["websiteAenderung"]), (Some("online"), Some(false), &Value::Null), "{kz}");
    assert_eq!(im_stand(&s).await.len(), 2);
    assert!(wartend(&s, &mut b).await.is_empty());

    // Von der Website nehmen: wartet als „entfernen“, bis veröffentlicht wird.
    let k = s.ok(&mut b, "text_website_setzen", json!({ "id": a, "ort": "hier" })).await;
    assert_eq!((k["websiteAenderung"].as_str(), k["status"]["website"].as_str()), (Some("entfernen"), Some("online")), "{k}");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(lesen(&s, &mut b, &a).await["status"]["website"], "zurueckgezogen");
    assert_eq!(im_stand(&s).await, vec![(z.clone(), lesen(&s, &mut b, &z).await["revision"].as_i64().unwrap())]);

    // Eine unbekannte Kennung in `zurueckhalten` ist ein Fehler, und nichts geschieht.
    let x = s.befehl(&mut b, "website_veroeffentlichen", json!({ "zurueckhalten": ["kein-text"] })).await;
    assert_eq!((x.status.as_u16(), x.json["details"]["feld"].as_str()), (422, Some("zurueckhalten")), "{}", x.text);
}

#[tokio::test]
async fn erscheint_am_gilt_mit_dem_knopf() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    let t = anlegen(&s, &mut b, "Geplant", "Kommt später.").await;
    let am = Zeitpunkt::rfc3339_lesen(&(Zeitpunkt::jetzt() + Dauer::tage(2)).formatieren("%Y-%m-%dT%H:%M:%SZ")).unwrap();
    let mit = |x: Value| { let mut a = json!({ "id": t }); a.as_object_mut().unwrap().extend(x.as_object().unwrap().clone()); a };

    // „Erscheint am“ gibt es nur für Texte auf der Website.
    let x = s.befehl(&mut b, "text_website_setzen", mit(json!({ "erscheintAm": am }))).await;
    assert_eq!((x.status.as_u16(), x.json["details"]["feld"].as_str()), (422, Some("erscheintAm")), "{}", x.text);
    let x = s.befehl(&mut b, "text_website_setzen", mit(json!({ "ort": "beitrag", "erscheintAm": (Zeitpunkt::jetzt() - Dauer::stunden(1)).formatieren("%Y-%m-%dT%H:%M:%SZ") }))).await;
    assert_eq!(x.status.as_u16(), 422, "Vergangenheit: {}", x.text);

    // Mit Zeitpunkt: wartet als „neu“ und nennt ihn; nach dem Knopf ist der Text geplant.
    let k = s.ok(&mut b, "text_website_setzen", mit(json!({ "ort": "beitrag", "erscheintAm": am }))).await;
    assert_eq!((k["websiteAenderung"].as_str(), &k["geplantAm"]), (Some("neu"), &json!(am)), "{k}");
    let v = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    assert_eq!(v["texte"][0]["erscheintAm"], json!(am), "{v}");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let k = lesen(&s, &mut b, &t).await;
    assert_eq!((k["status"]["website"].as_str(), &k["status"]["erscheintAm"], &k["websiteAenderung"]), (Some("geplant"), &json!(am), &Value::Null), "{k}");

    // „Sofort“ wartet als neuer Zeitpunkt und gilt mit dem Knopf.
    let k = s.ok(&mut b, "text_website_setzen", mit(json!({ "erscheintAm": "" }))).await;
    assert_eq!((k["websiteAenderung"].as_str(), &k["geplantAm"]), (Some("zeitpunkt"), &Value::Null), "{k}");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let k = lesen(&s, &mut b, &t).await;
    assert_eq!((k["status"]["website"].as_str(), &k["websiteAenderung"]), (Some("online"), &Value::Null), "{k}");

    // Ein Text, der schon online war, behält sein Datum.
    let x = s.befehl(&mut b, "text_website_setzen", mit(json!({ "erscheintAm": am }))).await;
    assert_eq!(x.status.as_u16(), 409, "{}", x.text);
}

/// Das frühere Vormerken (`text_veroeffentlichung_setzen`, ohne Aufrufer in der Oberfläche) setzt den Wunsch
/// mit: Danach wartet für den Text nichts.
#[tokio::test]
async fn vormerken_setzt_den_wunsch_mit() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    let t = anlegen(&s, &mut b, "Vorgemerkt", "Wie früher.").await;
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": t, "veroeffentlicht": true })).await;
    assert_eq!((k["ort"].as_str(), &k["websiteAenderung"], k["status"]["website"].as_str()), (Some("beitrag"), &Value::Null, Some("vorbereitet")), "{k}");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(lesen(&s, &mut b, &t).await["status"]["website"], "online");
    let k = s.ok(&mut b, "text_veroeffentlichung_setzen", json!({ "id": t, "veroeffentlicht": false })).await;
    assert_eq!((k["ort"].as_str(), &k["websiteAenderung"]), (Some("hier"), &Value::Null), "{k}");
}

/// Eine frühere Veröffentlichung wiederherstellen: Sie wird die neueste, die Texte folgen ihr, und
/// was der Entwurf anders will, wartet wieder. Gelöscht bleibt gelöscht, Schutz geht vor.
#[tokio::test]
async fn fruehere_veroeffentlichung_wiederherstellen() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    let nummer = |v: &Value| v["nummer"].as_i64().unwrap();
    let frueher = |v: &Value| v["frueher"].as_array().unwrap().iter().map(|x| x["nummer"].as_i64().unwrap()).collect::<Vec<_>>();
    let a = anlegen(&s, &mut b, "Erster Beitrag", "Erste Fassung.").await;
    s.ok(&mut b, "text_website_setzen", json!({ "id": a, "ort": "beitrag" })).await;
    let p1 = nummer(&s.ok(&mut b, "website_veroeffentlichen", json!({})).await);
    let rev1 = lesen(&s, &mut b, &a).await["revision"].as_i64().unwrap();
    let rev2 = s.ok(&mut b, "text_speichern", json!({ "id": a, "revision": rev1, "bloecke": [{ "art": "absatz", "text": "Zweite Fassung." }] })).await["revision"].as_i64().unwrap();
    let z = anlegen(&s, &mut b, "Zweiter Beitrag", "Kommt dazu.").await;
    s.ok(&mut b, "text_website_setzen", json!({ "id": z, "ort": "beitrag" })).await;
    let p2 = nummer(&s.ok(&mut b, "website_veroeffentlichen", json!({})).await);
    assert_eq!(frueher(&s.ok(&mut b, "website_veroeffentlichung", json!({})).await)[0], p1);

    // Die aktuelle und eine unbekannte lassen sich nicht wiederherstellen.
    assert_eq!(s.befehl(&mut b, "website_stand_wiederherstellen", json!({ "nummer": p2 })).await.status.as_u16(), 409);
    assert_eq!(s.befehl(&mut b, "website_stand_wiederherstellen", json!({ "nummer": 99 })).await.status.as_u16(), 404);

    // Gelöscht bleibt gelöscht: Mit dem zweiten im Papierkorb kommt kein Stand mit ihm zurück.
    s.ok(&mut b, "text_loeschen", json!({ "id": z })).await;
    let p3 = nummer(&s.ok(&mut b, "website_veroeffentlichen", json!({})).await);
    let x = s.befehl(&mut b, "website_stand_wiederherstellen", json!({ "nummer": p2 })).await;
    assert_eq!((x.status.as_u16(), x.json["details"]["grund"].as_str()), (409, Some("geloescht")), "{}", x.text);
    assert!(x.text.contains("„Zweiter Beitrag“"), "{}", x.text);

    // Die erste: Sie wird die neueste mit Revision 1; die gespeicherte Revision 2 wartet.
    let v = s.ok(&mut b, "website_stand_wiederherstellen", json!({ "nummer": p1 })).await;
    assert_eq!((nummer(&v), v["wiederhergestellt"].as_i64()), (p3 + 1, Some(p1)), "{v}");
    assert_eq!(frueher(&v)[..3], [p3, p2, p1], "{v}");
    assert_eq!(im_stand(&s).await, vec![(a.clone(), rev1)]);
    let k = lesen(&s, &mut b, &a).await;
    assert_eq!((k["status"]["onlineRevision"].as_i64(), k["websiteAenderung"].as_str(), k["ort"].as_str()), (Some(rev1), Some("revision"), Some("beitrag")), "{k}");
    assert_eq!(wartend(&s, &mut b).await, vec![eintrag(&a, "revision", false)]);
    // Der Knopf bringt die gespeicherte wieder.
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(im_stand(&s).await, vec![(a.clone(), rev2)]);

    // Schutz geht vor: Ist der Text heute geschützt, kommt kein Stand zurück, in dem er offen war.
    s.ok(&mut b, "text_website_schutz_setzen", json!({ "id": a, "passwort": "Ein-sicheres-Passwort-2026" })).await;
    let x = s.befehl(&mut b, "website_stand_wiederherstellen", json!({ "nummer": p1 })).await;
    assert_eq!((x.status.as_u16(), x.json["details"]["grund"].as_str()), (409, Some("schutz")), "{}", x.text);
    assert_eq!(nummer(&s.ok(&mut b, "website_veroeffentlichung", json!({})).await), p3 + 2, "nichts geschehen");
}

/// Die letzte Veröffentlichung, wie sie gespeichert ist.
async fn letzter_stand(s: &Testserver) -> Value {
    let inhalt: String = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap();
    serde_json::from_str(&inhalt).unwrap()
}

async fn favicon(s: &Testserver, b: &Browser, farbe: [u8; 3]) {
    let a = gemeinsam::beispiel::mehrteilig(s, b, "/api/website/favicon", &[("bild", "favicon.png", &gemeinsam::beispiel::png(64, 64, farbe, [255, 255, 255], 3))]).await;
    assert_eq!(a.status.as_u16(), 200, "{}", a.text);
}

/// Favicon und Kontaktformular warten wie alles andere auf den Knopf (ab Format 6 führt der Stand
/// sie); Wiederherstellen bringt das Favicon des Stands zurück. Ein Stand vor Format 6 nimmt beide
/// wie bisher aus den Einstellungen.
#[tokio::test]
async fn favicon_wartet_auf_den_knopf() {
    let (s, mut b) = gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen.").await;
    let arten = |v: Value| v["aenderungen"].as_array().unwrap().iter().filter_map(|a| a["art"].as_str()).filter(|a| *a == "favicon").map(str::to_string).collect::<Vec<_>>();
    s.seite_anlegen(&mut b, json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": { "titel": "Schreib uns" } }] })).await;
    let p1 = s.ok(&mut b, "website_veroeffentlichen", json!({})).await["nummer"].as_i64().unwrap();
    assert!(arten(s.ok(&mut b, "website_veroeffentlichung", json!({})).await).is_empty());

    // Im Entwurf gleich, auf der Website erst mit dem Knopf.
    favicon(&s, &b, [200, 30, 30]).await;
    assert_eq!(arten(s.ok(&mut b, "website_veroeffentlichung", json!({})).await), ["favicon"]);
    assert_eq!(s.website("/favicon.png").await.status.as_u16(), 404);
    let st = letzter_stand(&s).await;
    assert!(st["favicon"].is_null(), "{st}");
    let p2 = s.ok(&mut b, "website_veroeffentlichen", json!({})).await["nummer"].as_i64().unwrap();
    assert!(arten(s.ok(&mut b, "website_veroeffentlichung", json!({})).await).is_empty());
    assert_eq!(s.website("/favicon.png").await.status.as_u16(), 200);
    let st = letzter_stand(&s).await;
    assert_eq!((st["format"].as_i64(), st["favicon"]["seite"].as_i64()), (Some(8), Some(64)), "{st}");
    // Die Einstellungen des Kontaktformulars führt der Stand seit Etappe 4a nicht mehr.
    assert!(st.get("kontaktformular").is_none(), "{st}");
    let erstes = st["favicon"]["sha256"].as_str().unwrap().to_string();

    // Ein neues Favicon, veröffentlicht; dann die Veröffentlichung davor wiederhergestellt: Die
    // Website zeigt das erste wieder, das neue wartet.
    favicon(&s, &b, [30, 30, 200]).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_ne!(letzter_stand(&s).await["favicon"]["sha256"].as_str(), Some(erstes.as_str()));
    s.ok(&mut b, "website_stand_wiederherstellen", json!({ "nummer": p2 })).await;
    assert_eq!(letzter_stand(&s).await["favicon"]["sha256"].as_str(), Some(erstes.as_str()));
    assert_eq!(arten(s.ok(&mut b, "website_veroeffentlichung", json!({})).await), ["favicon"]);
    // Die erste hatte keins.
    s.ok(&mut b, "website_stand_wiederherstellen", json!({ "nummer": p1 })).await;
    assert_eq!(s.website("/favicon.png").await.status.as_u16(), 404);

    // Ein Stand vor Format 6: das Favicon von heute.
    sqlx::query("INSERT INTO veroeffentlichungen (nummer, inhalt) SELECT nummer + 1, json_remove(json_set(inhalt, '$.format', 5), '$.favicon') FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1")
        .execute(&s.z.db).await.unwrap();
    s.neu_bauen().await;
    let heute: Vec<u8> = sqlx::query_scalar("SELECT daten FROM website_favicon").fetch_one(&s.z.db).await.unwrap();
    let o = s.z.konfig.daten.join(publisher::statik::AUSGABE);
    let ordner = publisher::statik::zeiger(&o, publisher::statik::AKTUELL).unwrap();
    assert_eq!(std::fs::read(o.join(ordner).join("web/favicon.png")).unwrap(), heute);
}
