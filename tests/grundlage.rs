//! Grundgerüst: Lebenszeichen, Befehlsweg, Schutzköpfe und das Protokoll mit seiner Kette.

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use gemeinsam::Browser;
use publisher::protokoll::{self, Eintrag};
use publisher::zeit::{Dauer, Zeitpunkt};
use serde_json::json;

#[tokio::test]
async fn lebenszeichen_nennt_fassung_und_schema() {
    let s = gemeinsam::starten().await;
    let a = s.get(&Browser::default(), "/gesund").await;
    assert_eq!(a.status, StatusCode::OK);
    assert_eq!(a.json["fassung"], publisher::konfig::FASSUNG);
    assert_eq!(a.json["datenbank"], true);
    assert!(a.json["schema"].as_i64().unwrap() >= 1);
    assert!(a.koepfe.get("content-security-policy").is_some());
    // Wer zwischengespeichert werden darf, sagt es selbst; sonst nie.
    assert_eq!(a.koepfe[axum::http::header::CACHE_CONTROL], "no-store");
}

#[tokio::test]
async fn unbekannter_befehl_heisst_unbekannt() {
    let s = gemeinsam::starten().await;
    let a = s.befehl(&mut Browser::default(), "gibt_es_nicht", json!({})).await;
    assert_eq!(a.status, StatusCode::NOT_FOUND);
    assert_eq!(a.json["code"], "unbekannt");
}

/// Befehle nur von der eigenen Oberfläche (docs/SICHERHEIT.md 10): der Kopf mit dem Wert `1`, keine
/// fremde Herkunft (`Origin`, wenn die Web-Engine ihn schickt) und keine Anfrage von einer anderen
/// Seite (`Sec-Fetch-Site`). Die Oberfläche im Fenster (absolute Adresse) und im Prüfserver (`Host`)
/// kommt durch.
#[tokio::test]
async fn befehle_nur_mit_api_kopf() {
    let s = gemeinsam::starten().await;
    let anfrage = |adresse: &str, koepfe: &[(&str, &str)], name: &str| {
        let mut r = Request::post(adresse).header("content-type", "application/json");
        for (k, v) in koepfe {
            r = r.header(*k, *v);
        }
        r.body(Body::from(json!({ "name": "kategorie_anlegen", "argumente": { "name": name } }).to_string())).unwrap()
    };
    let fremd: [&[(&str, &str)]; 7] = [
        &[],
        &[("x-publisher-api", "0")],
        &[("x-publisher-api", "ja")],
        &[("x-publisher-api", "1"), ("origin", "https://fremd.example")],
        &[("x-publisher-api", "1"), ("origin", "null")],
        &[("x-publisher-api", "1"), ("host", "werkstatt.localhost"), ("origin", "http://vorschau.localhost")],
        &[("x-publisher-api", "1"), ("sec-fetch-site", "cross-site")],
    ];
    for koepfe in fremd {
        let a = s.anfrage(anfrage("/api/befehl", koepfe, "Fremd")).await;
        assert_eq!(a.status, StatusCode::FORBIDDEN, "{koepfe:?}");
    }
    assert!(gemeinsam::protokoll(&s, "kategorie_anlegen").await.is_empty(), "abgewiesen, bevor etwas geschieht");

    let eigen: [(&str, &[(&str, &str)]); 3] = [
        ("http://werkstatt.localhost/api/befehl", &[("x-publisher-api", "1"), ("origin", "http://werkstatt.localhost"), ("sec-fetch-site", "same-origin")]),
        ("werkstatt://localhost/api/befehl", &[("x-publisher-api", "1"), ("origin", "werkstatt://localhost")]),
        ("/api/befehl", &[("x-publisher-api", "1"), ("host", "127.0.0.1:7341"), ("origin", "http://127.0.0.1:7341")]),
    ];
    for (i, (adresse, koepfe)) in eigen.into_iter().enumerate() {
        let a = s.anfrage(anfrage(adresse, koepfe, &format!("Eigen {i}"))).await;
        assert_eq!(a.status, StatusCode::OK, "{adresse} {koepfe:?}: {}", a.text);
    }
    assert_eq!(gemeinsam::protokoll(&s, "kategorie_anlegen").await.len(), 3);
}

/// Ändernde Befehle stehen im Protokoll, mit Ergebnis und Fehlercode, ohne Inhalte; lesende
/// nicht. Die Kette ist in Ordnung.
#[tokio::test]
async fn aendernde_befehle_stehen_im_protokoll() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let k = s.ok(&mut b, "kategorie_anlegen", json!({ "name": "Geheimer Name" })).await;
    let id = k["id"].as_str().expect("Kennung").to_string();
    s.ok(&mut b, "kategorie_umbenennen", json!({ "id": id, "name": "Anderer Name" })).await;
    let a = s.befehl(&mut b, "kategorie_anlegen", json!({ "name": "" })).await;
    assert!(!a.status.is_success());
    s.ok(&mut b, "taxonomie_liste", json!({})).await;

    let angelegt = gemeinsam::protokoll(&s, "kategorie_anlegen").await;
    assert_eq!(angelegt.len(), 2);
    assert_eq!((angelegt[0].1.as_str(), angelegt[0].2.as_deref()), ("erfolgreich", None));
    assert_eq!((angelegt[1].1.as_str(), angelegt[1].2.as_deref()), ("fehlgeschlagen", Some("ungueltig")));
    assert_eq!(gemeinsam::protokoll(&s, "kategorie_umbenennen").await[0].0.as_deref(), Some(id.as_str()), "Objekt ist die Kennung");
    assert!(gemeinsam::protokoll(&s, "taxonomie_liste").await.is_empty(), "lesende Befehle nicht");
    let alles: Vec<String> = sqlx::query_scalar("SELECT art || name || coalesce(objekt, '') || coalesce(code, '') FROM protokoll").fetch_all(&s.z.db).await.unwrap();
    assert!(alles.iter().all(|z| !z.contains("Geheim") && !z.contains("Anderer")), "keine Inhalte: {alles:?}");

    let p = s.ok(&mut b, "protokoll_pruefen", json!({})).await;
    assert_eq!(p, json!({ "eintraege": 3, "inOrdnung": true, "bruch": null, "anker": { "stand": "neu", "nummer": null } }));
    let p = s.ok(&mut b, "protokoll_pruefen", json!({})).await;
    assert_eq!(p["anker"], json!({ "stand": "bestaetigt", "nummer": 3 }), "die erste Prüfung hat den Anker gesetzt");
    let l = s.ok(&mut b, "protokoll_liste", json!({ "anzahl": 2 })).await;
    assert_eq!(l["eintraege"].as_array().unwrap().len(), 2);
    assert_eq!(l["weitere"], true);
    assert_eq!(l["eintraege"][0]["nummer"], 3, "neueste zuerst");
}

/// Ändern verbietet die Datenbank; wer den Trigger umgeht, bricht die Kette, und die Prüfung
/// findet die Stelle.
#[tokio::test]
async fn protokoll_kette_findet_aenderungen() {
    let s = gemeinsam::starten().await;
    for n in ["a", "b", "c"] {
        protokoll::eintragen(&s.z.db, "befehl", &format!("probe_{n}"), None, None, None).await.unwrap();
    }
    assert!(sqlx::query("UPDATE protokoll SET name = 'anders' WHERE nummer = 2").execute(&s.z.db).await.is_err());
    assert!(sqlx::query("DELETE FROM protokoll WHERE nummer = 1").execute(&s.z.db).await.is_err(), "junge Einträge bleiben");

    sqlx::query("DROP TRIGGER protokoll_unveraenderlich").execute(&s.z.db).await.unwrap();
    sqlx::query("UPDATE protokoll SET name = 'anders' WHERE nummer = 2").execute(&s.z.db).await.unwrap();
    let p = protokoll::pruefen(&s.z.db).await.unwrap();
    assert_eq!((p.eintraege, p.in_ordnung, p.bruch), (3, false, Some(2)));
}

/// Schreibt die Kette ab Eintrag 1 neu, wie es könnte, wer die Datenbank schreiben kann: Sie
/// stimmt danach in sich.
async fn kette_neu_rechnen(s: &gemeinsam::Testserver, aendern: impl Fn(&mut Eintrag)) {
    let _ = sqlx::query("DROP TRIGGER protokoll_unveraenderlich").execute(&s.z.db).await;
    let mut alle: Vec<Eintrag> = sqlx::query_as(
        "SELECT nummer, zeit, art, name, objekt, ergebnis, code, anfrage, vorheriger_hash, eintrag_hash FROM protokoll ORDER BY nummer",
    )
    .fetch_all(&s.z.db)
    .await
    .unwrap();
    let mut vorheriger = protokoll::ANFANG.to_string();
    for e in alle.iter_mut() {
        aendern(e);
        e.vorheriger_hash = vorheriger.clone();
        e.eintrag_hash = protokoll::eintrag_hash(e);
        vorheriger = e.eintrag_hash.clone();
        sqlx::query("UPDATE protokoll SET name = $2, zeit = $3, vorheriger_hash = $4, eintrag_hash = $5 WHERE nummer = $1")
            .bind(e.nummer)
            .bind(&e.name)
            .bind(e.zeit)
            .bind(&e.vorheriger_hash)
            .bind(&e.eintrag_hash)
            .execute(&s.z.db)
            .await
            .unwrap();
    }
}

/// Der Stand der Kette im Schlüsselbund (G4): Die erste Prüfung setzt den Anker, die nächste
/// bestätigt ihn und rückt ihn vor. Eine Kette, die jemand mit der Datenbank ganz neu rechnet, und
/// eine am Ende gekürzte (eine ältere Datenbank) stimmen in sich, passen aber nicht zum Anker; die
/// Diagnose sagt es, und der Anker bleibt, wo er war. Eine Sicherung nimmt ihn mit.
#[tokio::test]
async fn protokoll_anker_im_schluesselbund() {
    let s = gemeinsam::starten().await;
    let bund = s.z.konfig.schluesselbund.clone();
    let website = publisher::werkstatt::website_id(&s.z.db).await.unwrap().unwrap();
    let anker = || async { serde_json::from_slice::<serde_json::Value>(&bund.lesen(website, protokoll::ANKER).await.unwrap().unwrap()).unwrap()["nummer"].clone() };
    let stand = |p: &protokoll::Pruefung| p.anker.as_ref().map(|a| (a.stand, a.nummer));
    for n in ["a", "b", "c"] {
        protokoll::eintragen(&s.z.db, "befehl", &format!("probe_{n}"), None, None, None).await.unwrap();
    }
    let p = protokoll::pruefen_mit_anker(&s.z.db, &bund).await.unwrap();
    assert_eq!((p.in_ordnung, stand(&p)), (true, Some(("neu", None))));
    assert_eq!(anker().await, 3);
    protokoll::eintragen(&s.z.db, "befehl", "probe_d", None, None, None).await.unwrap();
    let p = protokoll::pruefen_mit_anker(&s.z.db, &bund).await.unwrap();
    assert_eq!((p.in_ordnung, stand(&p)), (true, Some(("bestaetigt", Some(3)))));
    assert_eq!(anker().await, 4, "der Anker rückt ans Ende");

    // Ganz neu gerechnet: Eintrag 2 heißt anders, alle Prüfsummen stimmen wieder.
    kette_neu_rechnen(&s, |e| {
        if e.nummer == 2 {
            e.name = "anders".into();
        }
    })
    .await;
    assert!(protokoll::pruefen(&s.z.db).await.unwrap().in_ordnung, "die Kette allein merkt nichts");
    let p = protokoll::pruefen_mit_anker(&s.z.db, &bund).await.unwrap();
    assert_eq!((p.in_ordnung, p.bruch, stand(&p)), (false, None, Some(("falsch", Some(4)))));
    let mut b = Browser::default();
    let d = s.ok(&mut b, "diagnose", json!({})).await;
    let zeile = d["pruefungen"].as_array().unwrap().iter().find(|x| x["id"] == "protokoll").unwrap().clone();
    assert_eq!(zeile["stufe"], "fehler", "{zeile}");
    assert!(zeile["text"].as_str().unwrap().contains("passt nicht zum Stand im Schlüsselbund (Eintrag 4)"), "{zeile}");
    assert_eq!(anker().await, 4, "ein Anker, der nicht passt, bleibt");
    let r = s.ok(&mut b, "protokoll_pruefen", json!({})).await;
    assert_eq!((r["inOrdnung"].as_bool(), r["anker"]["stand"].as_str()), (Some(false), Some("falsch")), "{r}");

    // Eine zweite Website: Die Kette ist am Ende gekürzt (wie eine ältere Kopie der Datenbank).
    let s = gemeinsam::starten().await;
    let bund = s.z.konfig.schluesselbund.clone();
    for n in ["a", "b", "c"] {
        protokoll::eintragen(&s.z.db, "befehl", &format!("probe_{n}"), None, None, None).await.unwrap();
    }
    protokoll::pruefen_mit_anker(&s.z.db, &bund).await.unwrap();
    sqlx::query("DROP TRIGGER protokoll_nur_alte_loeschen").execute(&s.z.db).await.unwrap();
    sqlx::query("DELETE FROM protokoll WHERE nummer = 3").execute(&s.z.db).await.unwrap();
    assert!(protokoll::pruefen(&s.z.db).await.unwrap().in_ordnung);
    let p = protokoll::pruefen_mit_anker(&s.z.db, &bund).await.unwrap();
    assert_eq!((p.in_ordnung, stand(&p)), (false, Some(("falsch", Some(3)))));
    // Ein Anker, dessen Eintrag die Aufbewahrung gelöscht hat (über 400 Tage ohne Prüfung), ist
    // nicht mehr vergleichbar; ein jüngerer vor dem Anfang der Kette dagegen falsch.
    let website = publisher::werkstatt::website_id(&s.z.db).await.unwrap().unwrap();
    let alt = Zeitpunkt::jetzt() - Dauer::tage(500);
    publisher::db::einstellung_setzen(&s.z.db, "protokoll.anfang", &json!({ "hash": "f".repeat(64), "nummer": 1 })).await.unwrap();
    sqlx::query("DELETE FROM protokoll WHERE nummer = 1").execute(&s.z.db).await.unwrap();
    let setzen = |zeit: Zeitpunkt| {
        let bund = bund.clone();
        async move { bund.setzen(website, protokoll::ANKER, zeroize::Zeroizing::new(serde_json::to_vec(&json!({ "nummer": 0, "eintragHash": "e".repeat(64), "zeit": zeit })).unwrap())).await.unwrap() }
    };
    setzen(Zeitpunkt::jetzt()).await;
    assert_eq!(stand(&protokoll::pruefen_mit_anker(&s.z.db, &bund).await.unwrap()), Some(("falsch", Some(0))));
    setzen(alt).await;
    assert_eq!(stand(&protokoll::pruefen_mit_anker(&s.z.db, &bund).await.unwrap()), Some(("veraltet", Some(0))));
}

/// Der Anfang der Kette im Anker (N-4 der Nachprüfung): Nur die Aufbewahrung von Publisher rückt
/// ihn vor, und zwar im Schlüsselbund, bevor sie löscht. Wer die Kette am Anfang kürzt und den
/// Anfang in der Datenbank passend setzt, bis zum Anker oder davor, fällt auf; ebenso ein Anfang,
/// an den der erste Eintrag nicht anschließt. Ein unlesbarer Anker hält die Aufbewahrung an.
#[tokio::test]
async fn anfang_der_kette_im_anker() {
    let anker_im_bund = |s: &gemeinsam::Testserver| {
        let bund = s.z.konfig.schluesselbund.clone();
        let db = s.z.db.clone();
        async move {
            let website = publisher::werkstatt::website_id(&db).await.unwrap().unwrap();
            serde_json::from_slice::<serde_json::Value>(&bund.lesen(website, protokoll::ANKER).await.unwrap().unwrap()).unwrap()
        }
    };
    let stand = |p: &protokoll::Pruefung| p.anker.as_ref().map(|a| a.stand);
    let hashes = |s: &gemeinsam::Testserver| {
        let db = s.z.db.clone();
        async move {
            let v: Vec<(i64, String)> = sqlx::query_as("SELECT nummer, eintrag_hash FROM protokoll ORDER BY nummer").fetch_all(&db).await.unwrap();
            v
        }
    };
    // Fünf Einträge, die ersten beiden alt genug für die Aufbewahrung.
    let neue = || async {
        let s = gemeinsam::starten().await;
        for n in ["a", "b", "c", "d", "e"] {
            protokoll::eintragen(&s.z.db, "befehl", &format!("probe_{n}"), None, None, None).await.unwrap();
        }
        kette_neu_rechnen(&s, |e| {
            if e.nummer <= 2 {
                e.zeit = Zeitpunkt::jetzt() - Dauer::tage(500);
            }
        })
        .await;
        let p = protokoll::pruefen_mit_anker(&s.z.db, &s.z.konfig.schluesselbund).await.unwrap();
        assert_eq!((p.in_ordnung, stand(&p)), (true, Some("neu")));
        s
    };

    // Die Aufbewahrung vermerkt den Anfang im Anker; danach stimmt alles.
    let s = neue().await;
    let h = hashes(&s).await;
    assert_eq!(anker_im_bund(&s).await["anfang"], json!({ "nummer": 0, "hash": protokoll::ANFANG }));
    assert_eq!(protokoll::aufbewahren(&s.z.db, &s.z.konfig.schluesselbund).await.unwrap(), 2);
    assert_eq!(anker_im_bund(&s).await["anfang"], json!({ "nummer": 2, "hash": h[1].1 }));
    let p = protokoll::pruefen_mit_anker(&s.z.db, &s.z.konfig.schluesselbund).await.unwrap();
    assert_eq!((p.in_ordnung, stand(&p)), (true, Some("bestaetigt")));
    // N-4: alles bis zum Anker (Eintrag 5) gelöscht und der Anfang auf ihn gesetzt; die Kette
    // allein stimmt dann, der Anker nicht.
    sqlx::query("DROP TRIGGER protokoll_nur_alte_loeschen").execute(&s.z.db).await.unwrap();
    sqlx::query("DELETE FROM protokoll WHERE nummer <= 5").execute(&s.z.db).await.unwrap();
    publisher::db::einstellung_setzen(&s.z.db, "protokoll.anfang", &json!({ "hash": h[4].1, "nummer": 5 })).await.unwrap();
    assert!(protokoll::pruefen(&s.z.db).await.unwrap().in_ordnung, "die Kette allein merkt nichts");
    let p = protokoll::pruefen_mit_anker(&s.z.db, &s.z.konfig.schluesselbund).await.unwrap();
    assert_eq!((p.in_ordnung, stand(&p)), (false, Some("falsch")));

    // Am Anfang gekürzt, vor dem Anker: Einträge 1 bis 3 fort, Anfang auf 3.
    let s = neue().await;
    let h = hashes(&s).await;
    sqlx::query("DROP TRIGGER protokoll_nur_alte_loeschen").execute(&s.z.db).await.unwrap();
    sqlx::query("DELETE FROM protokoll WHERE nummer <= 3").execute(&s.z.db).await.unwrap();
    publisher::db::einstellung_setzen(&s.z.db, "protokoll.anfang", &json!({ "hash": h[2].1, "nummer": 3 })).await.unwrap();
    assert!(protokoll::pruefen(&s.z.db).await.unwrap().in_ordnung);
    let p = protokoll::pruefen_mit_anker(&s.z.db, &s.z.konfig.schluesselbund).await.unwrap();
    assert_eq!((p.in_ordnung, stand(&p)), (false, Some("falsch")));
    // Derselbe Hash unter einer kleineren Nummer: Der erste Eintrag schließt nicht an.
    publisher::db::einstellung_setzen(&s.z.db, "protokoll.anfang", &json!({ "hash": h[2].1, "nummer": 1 })).await.unwrap();
    let p = protokoll::pruefen(&s.z.db).await.unwrap();
    assert_eq!((p.in_ordnung, p.bruch), (false, Some(4)));

    // Ein unlesbarer Anker: Die Aufbewahrung löscht nichts.
    let s = neue().await;
    let website = publisher::werkstatt::website_id(&s.z.db).await.unwrap().unwrap();
    s.z.konfig.schluesselbund.setzen(website, protokoll::ANKER, zeroize::Zeroizing::new(b"kaputt".to_vec())).await.unwrap();
    assert!(protokoll::aufbewahren(&s.z.db, &s.z.konfig.schluesselbund).await.is_err());
    assert_eq!(hashes(&s).await.len(), 5, "nichts gelöscht");
}

/// Die Aufbewahrung löscht alte Einträge vom Anfang der Kette her; die Kette bleibt prüfbar und
/// zählt weiter, wo sie war.
#[tokio::test]
async fn aufbewahrung_haelt_die_kette() {
    let s = gemeinsam::starten().await;
    for n in ["a", "b", "c"] {
        protokoll::eintragen(&s.z.db, "befehl", &format!("probe_{n}"), None, None, None).await.unwrap();
    }
    // Die ersten beiden Einträge 500 Tage zurückdatieren und die Kette neu rechnen.
    sqlx::query("DROP TRIGGER protokoll_unveraenderlich").execute(&s.z.db).await.unwrap();
    let mut alle: Vec<Eintrag> = sqlx::query_as(
        "SELECT nummer, zeit, art, name, objekt, ergebnis, code, anfrage, vorheriger_hash, eintrag_hash FROM protokoll ORDER BY nummer",
    )
    .fetch_all(&s.z.db)
    .await
    .unwrap();
    let mut vorheriger = protokoll::ANFANG.to_string();
    for e in alle.iter_mut() {
        if e.nummer <= 2 {
            e.zeit = Zeitpunkt::jetzt() - Dauer::tage(500);
        }
        e.vorheriger_hash = vorheriger.clone();
        e.eintrag_hash = protokoll::eintrag_hash(e);
        vorheriger = e.eintrag_hash.clone();
        sqlx::query("UPDATE protokoll SET zeit = $2, vorheriger_hash = $3, eintrag_hash = $4 WHERE nummer = $1")
            .bind(e.nummer)
            .bind(e.zeit)
            .bind(&e.vorheriger_hash)
            .bind(&e.eintrag_hash)
            .execute(&s.z.db)
            .await
            .unwrap();
    }
    assert!(protokoll::pruefen(&s.z.db).await.unwrap().in_ordnung);

    assert_eq!(protokoll::aufbewahren(&s.z.db, &s.z.konfig.schluesselbund).await.unwrap(), 2);
    let p = protokoll::pruefen(&s.z.db).await.unwrap();
    assert_eq!((p.eintraege, p.in_ordnung), (1, true));
    let anfang = publisher::db::einstellung(&s.z.db, "protokoll.anfang").await.unwrap().expect("Anfang gemerkt");
    assert_eq!(anfang, json!({ "hash": alle[1].eintrag_hash, "nummer": 2 }));

    protokoll::eintragen(&s.z.db, "befehl", "probe_d", None, None, None).await.unwrap();
    let nummern: Vec<i64> = sqlx::query_scalar("SELECT nummer FROM protokoll ORDER BY nummer").fetch_all(&s.z.db).await.unwrap();
    assert_eq!(nummern, [3, 4]);
    assert!(protokoll::pruefen(&s.z.db).await.unwrap().in_ordnung);
    assert_eq!(protokoll::aufbewahren(&s.z.db, &s.z.konfig.schluesselbund).await.unwrap(), 0, "nichts mehr alt genug");
}
