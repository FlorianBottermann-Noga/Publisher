//! Medientypfilter der Bibliothek: `bibliothek_liste` mit `typgruppe`, gefiltert in der Datenbank
//! nach dem am Inhalt erkannten Typ, nie nach der Endung; kombinierbar mit Ordner und Papierkorb;
//! die berechnete Spalte `medien.typgruppe` passt zu `medien::typgruppe`, und ihr Index greift.

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use gemeinsam::{Browser, Testserver};
use serde_json::{json, Value};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89\0\0\0\rIDATx\xdac\x10\xe8\xd8\xf0\x1f\0\x04<\x02H\xd0\xd9\xa9\x01\0\0\0\0IEND\xaeB`\x82";
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10, b'J', b'F', b'I', b'F', 0, 1];
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";
const MP3: &[u8] = b"ID3\x04\0\0\0\0\0\x0fTIT2\0\0\0\x05\0\0\0Lied";
const MP4: &[u8] = b"\0\0\0\x20ftypisom\0\0\x02\0isomiso2avc1mp41";
const ZIP: &[u8] = b"PK\x03\x04\x14\0\0\0\0\0Messwerte";
const EXE: &[u8] = b"MZ\x90\0\x03\0\0\0\x04\0\0\0\xff\xff\0\0\xb8\0\0\0\0\0\0\0@\0\0\0This program cannot be run in DOS mode.";

async fn hochladen(s: &Testserver, name: &str, inhalt: &[u8], ordner: Option<&str>) -> Value {
    let grenze = "----publisher-testgrenze-64";
    let mut k: Vec<u8> = Vec::new();
    if let Some(o) = ordner {
        k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"ordner\"\r\n\r\n{o}\r\n").as_bytes());
    }
    // Der Browser behauptet absichtlich einen Bildtyp: Der Server darf ihm nicht glauben.
    k.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{name}\"\r\nContent-Type: image/png\r\n\r\n").as_bytes());
    k.extend_from_slice(inhalt);
    k.extend_from_slice(format!("\r\n--{grenze}--\r\n").as_bytes());
    let r = Request::post("/api/medien").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={grenze}")).header("x-publisher-api", "1");
    let a = s.anfrage(r.body(Body::from(k)).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    a.json[0].clone()
}

fn namen(v: &Value) -> Vec<String> {
    let mut n: Vec<String> = v.as_array().expect("Liste").iter().map(|d| d["name"].as_str().unwrap().to_string()).collect();
    n.sort();
    n
}

#[tokio::test]
async fn filter_nach_erkanntem_typ_in_liste() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    // Namen, die über den Typ lügen: Entscheidend ist der Inhalt.
    hochladen(&s, "Messstation.png", PNG, Some("Fotos")).await;
    hochladen(&s, "Messwerte_Stadtpark.pdf", JPEG, Some("Fotos")).await;
    hochladen(&s, "Reader_Stadtklima.pdf", PDF, Some("Literatur")).await;
    hochladen(&s, "Stadtklima_Bild.png", b"%PDF-1.7\n%Stadtklima Bericht\n", None).await;
    hochladen(&s, "Interview_Stadtklima.mp3", MP3, None).await;
    hochladen(&s, "Messfahrt.mp4", MP4, None).await;
    hochladen(&s, "Messwerte.csv", "Station;Wert\nMarktplatz;4,8\n".as_bytes(), Some("Literatur")).await;
    hochladen(&s, "Kampagnenplan.docx", b"PK\x03\x04\x14\0\x06\0Kampagnenplan", None).await;
    hochladen(&s, "Notiz Stadtklima.md", "# Stadtklima\n\nNotiz zum Messnetz.".as_bytes(), None).await;
    hochladen(&s, "Rohdaten.zip", ZIP, None).await;
    let exe = hochladen(&s, "Stadtklima.jpg", EXE, None).await;
    // Jede Datei nennt ihre Gruppe.
    assert_eq!((exe["typ"].as_str(), exe["typgruppe"].as_str()), (Some("application/octet-stream"), Some("sonstige")));

    let alle = s.ok(&mut b, "bibliothek_liste", json!({})).await;
    assert_eq!(alle.as_array().unwrap().len(), 11);
    assert_eq!(s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "alle" })).await, alle, "„alle“ heißt ohne Filter");
    assert_eq!(s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "" })).await, alle);
    for (gruppe, erwartet) in [
        ("bild", vec!["Messstation.png", "Messwerte_Stadtpark.pdf"]),
        ("pdf", vec!["Reader_Stadtklima.pdf", "Stadtklima_Bild.png"]),
        ("audio", vec!["Interview_Stadtklima.mp3"]),
        ("video", vec!["Messfahrt.mp4"]),
        ("dokument", vec!["Kampagnenplan.docx", "Messwerte.csv", "Notiz Stadtklima.md"]),
        ("sonstige", vec!["Rohdaten.zip", "Stadtklima.jpg"]),
    ] {
        let l = s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": gruppe })).await;
        assert_eq!(namen(&l), erwartet, "{gruppe}");
        assert!(l.as_array().unwrap().iter().all(|d| d["typgruppe"] == gruppe), "{gruppe}: {l}");
    }

    // Kombiniert mit Ordner und Papierkorb.
    let ordner = s.ok(&mut b, "bibliothek_ordner", json!({})).await;
    let kennung = |name: &str| ordner.as_array().unwrap().iter().find(|o| o["name"] == name).unwrap()["id"].clone();
    let (fotos, literatur) = (kennung("Fotos"), kennung("Literatur"));
    assert_eq!(namen(&s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "bild", "ordnerId": fotos })).await), vec!["Messstation.png", "Messwerte_Stadtpark.pdf"]);
    assert_eq!(namen(&s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "pdf", "ordnerId": fotos })).await), Vec::<String>::new());
    assert_eq!(namen(&s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "dokument", "ordnerId": literatur })).await), vec!["Messwerte.csv"]);
    let station = alle.as_array().unwrap().iter().find(|d| d["name"] == "Messstation.png").unwrap()["id"].clone();
    s.ok(&mut b, "bibliothek_papierkorb", json!({ "id": station, "papierkorb": true })).await;
    assert_eq!(namen(&s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "bild", "papierkorb": false })).await), vec!["Messwerte_Stadtpark.pdf"]);
    assert_eq!(namen(&s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "bild", "papierkorb": true })).await), vec!["Messstation.png"]);
    assert_eq!(namen(&s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "pdf", "papierkorb": true })).await), Vec::<String>::new());

    // Unbekannte Gruppen lehnt der Server ab, statt still alles zu liefern; die Eingabe gelangt
    // nie in die Abfrage.
    for roh in [json!("exe"), json!("Bild"), json!("image/png"), json!("bild' OR '1'='1"), json!(["bild"]), json!(3)] {
        let a = s.befehl(&mut b, "bibliothek_liste", json!({ "typgruppe": roh })).await;
        assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("ungueltig")), "{roh}");
    }
}

/// Über 5000 Dateien hinaus (ab 1.0.0): `anzahl` begrenzt eine Seite, `nach` liefert die Seite hinter
/// der letzten Datei der vorigen; zusammen ergeben die Seiten genau die ganze Liste, auch mit Filter.
#[tokio::test]
async fn liste_in_seiten() {
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    for i in 0..7 {
        hochladen(&s, &format!("Messwert {i}.csv"), format!("Station;Wert\nMarktplatz;{i}\n").as_bytes(), None).await;
    }
    hochladen(&s, "Messstation.png", PNG, None).await;
    let ganz = s.ok(&mut b, "bibliothek_liste", json!({})).await;
    assert_eq!(ganz.as_array().unwrap().len(), 8);
    for (filter, n) in [(json!({}), 8), (json!({ "typgruppe": "dokument" }), 7)] {
        let alle = s.ok(&mut b, "bibliothek_liste", filter.clone()).await;
        let mut gesammelt: Vec<Value> = Vec::new();
        let mut nach: Option<Value> = None;
        loop {
            let mut a = filter.clone();
            a["anzahl"] = json!(3);
            if let Some(n) = &nach { a["nach"] = n.clone(); }
            let seite = s.ok(&mut b, "bibliothek_liste", a).await;
            let l = seite.as_array().unwrap();
            assert!(l.len() <= 3, "{filter}: {seite}");
            gesammelt.extend(l.iter().cloned());
            if l.len() < 3 { break; }
            let letzte = l.last().unwrap();
            nach = Some(json!({ "geaendert": letzte["geaendert"], "id": letzte["id"] }));
        }
        assert_eq!(gesammelt.len(), n, "{filter}");
        assert_eq!(Value::Array(gesammelt), alle, "{filter}: dieselbe Reihenfolge, keine doppelt, keine fehlt");
    }
    for roh in [json!(0), json!(5001), json!(-1), json!("3"), json!(2.5)] {
        let a = s.befehl(&mut b, "bibliothek_liste", json!({ "anzahl": roh })).await;
        assert_eq!((a.status, a.json["code"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("ungueltig")), "{roh}");
    }
    let a = s.befehl(&mut b, "bibliothek_liste", json!({ "nach": { "geaendert": "gestern", "id": "x" } })).await;
    assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "ein unlesbarer Anfang kommt nicht in die Abfrage");
}

/// Die Zeilen von `EXPLAIN QUERY PLAN` (Spalte `detail`).
async fn plan(s: &Testserver, sql: &str, gruppe: &str) -> Vec<String> {
    let zeilen: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {sql}")))
        .bind(false)
        .bind(None::<uuid::Uuid>)
        .bind(Some(false))
        .bind(5000_i64)
        .bind(gruppe)
        .fetch_all(&s.z.db)
        .await
        .unwrap();
    zeilen.into_iter().map(|z| z.3).collect()
}

#[tokio::test]
async fn datenbank_und_programm_ordnen_gleich_zu_und_der_index_greift() {
    let typen = [
        "image/png", "image/jpeg", "image/gif", "image/webp", "image/heic", "application/pdf", "audio/wav", "audio/ogg", "audio/flac", "audio/mpeg", "audio/mp4",
        "video/mp4", "video/quicktime", "video/webm", "text/plain", "text/markdown", "text/csv", "application/msword", "application/vnd.ms-excel",
        "application/vnd.ms-powerpoint", "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "application/vnd.oasis.opendocument.text", "application/vnd.oasis.opendocument.spreadsheet", "application/vnd.oasis.opendocument.presentation",
        "application/epub+zip", "application/zip", "application/octet-stream", "",
    ];
    // Ab 1.0.0 rechnet die berechnete Spalte `medien.typgruppe` (in PostgreSQL die Funktion
    // `medien_typgruppe`).
    let s = gemeinsam::starten().await;
    for t in typen {
        let id = gemeinsam::medium_roh(&s, &format!("Typ {t}"), t).await;
        let db: String = sqlx::query_scalar("SELECT typgruppe FROM medien WHERE id = $1").bind(id).fetch_one(&s.z.db).await.unwrap();
        assert_eq!(db, publisher::medien::typgruppe(t), "{t}");
        assert!(publisher::medien::TYPGRUPPEN.contains(&db.as_str()), "{t}");
    }

    // Viele Dateien: Die Abfrage der Liste mit Filter nutzt den Index (Spalte und Reihenfolge).
    let s = gemeinsam::starten().await;
    let mut b = Browser::default();
    let mut tx = publisher::db::schreiben(&s.z.db).await.unwrap();
    sqlx::query(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 6000) \
         INSERT INTO medien (id, name, sha256, typ, groesse, geaendert) \
         SELECT unhex(printf('%032x', i)), 'Datei ' || i, printf('%064x', i), \
                CASE i % 6 WHEN 0 THEN 'image/png' WHEN 1 THEN 'application/pdf' WHEN 2 THEN 'audio/mpeg' WHEN 3 THEN 'video/mp4' WHEN 4 THEN 'text/plain' ELSE 'application/zip' END, \
                1, strftime('%Y-%m-%dT%H:%M:%f000Z', 'now', '-' || i || ' minutes') FROM n",
    )
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    // Dieselbe Form wie die Abfrage von `bibliothek_liste` (ohne Ordner, ohne Papierkorb).
    let sql = "SELECT m.id, m.name, o.name AS ordner, m.typ, m.geaendert FROM medien m LEFT JOIN medien_ordner o ON o.id = m.ordner_id \
               WHERE ($1 = 0 OR o.id IS $2) AND ($3 IS NULL OR m.papierkorb = $3) AND m.typgruppe = $5 ORDER BY m.geaendert DESC, m.id LIMIT $4";
    // Vor und nach `ANALYZE` (eine neue Website hat keine Statistik).
    for analysiert in [false, true] {
        if analysiert {
            let mut tx = publisher::db::schreiben(&s.z.db).await.unwrap();
            sqlx::query("ANALYZE").execute(&mut *tx).await.unwrap();
            tx.commit().await.unwrap();
        }
        let p = plan(&s, sql, "pdf").await;
        assert!(p.iter().any(|z| z.contains("medien_typgruppe_idx")), "analysiert {analysiert}: {}", p.join("\n"));
        assert!(!p.iter().any(|z| z.contains("TEMP B-TREE")), "der Index liefert die Reihenfolge (analysiert {analysiert}): {}", p.join("\n"));
    }
    // Und die Liste liefert genau die Gruppe, neueste zuerst.
    let l = s.ok(&mut b, "bibliothek_liste", json!({ "typgruppe": "pdf" })).await;
    let l = l.as_array().unwrap();
    assert_eq!(l.len(), 1000);
    assert!(l.iter().all(|d| d["typ"] == "application/pdf"));
    assert_eq!((l[0]["name"].as_str(), l[999]["name"].as_str()), (Some("Datei 1"), Some("Datei 5995")));
}
