//! Abgleich des Webspace mit Quarantäne und Reparatur (docs/UMBAU.md › 12.4, Schritt 2;
//! docs/SICHERHEIT.md › 9) gegen den SFTP-Server und den Webserver der Tests: eine Seite bei
//! gleicher Größe verändert, `shell.php` und anderes Fremdes, eine gelöschte Seite, `stand.json`
//! gefälscht und alt, eine Verknüpfung nach außen, eine Antwort, die der Webserver verändert;
//! Reparatur aus und „Jetzt reparieren“; Quarantäne lesen und löschen; die Hintergrundrunde.

use crate::gemeinsam;
use crate::gemeinsam::http::{Art, Einstellung, Webserver};
use crate::gemeinsam::sftp;
use crate::gemeinsam::statisch;
use crate::gemeinsam::webspace::{aufbau, Aufbau, WEB};
use publisher::schaufenster::pruefung;
use publisher::statik;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const ADRESSE: &str = "www.werkstatt.test";
const PUBLISHER: &str = "/home/web123/publisher";

async fn seite(a: &mut Aufbau, titel: &str, slug: &str, text: &str) -> Value {
    a.seite_anlegen(json!({ "titel": titel, "slug": slug, "bloecke": [{ "id": format!("{slug}-1"), "art": "text", "daten": { "titel": titel, "text": text } }] })).await
}

/// Eine Website mit zwei Seiten, veröffentlicht, auf einem eingerichteten Webspace.
async fn eingerichtet() -> Aufbau {
    let mut a = aufbau().await;
    seite(&mut a, "Werkstatt", "werkstatt", "Bretter und Leim.").await;
    seite(&mut a, "Notizen", "notizen", "Was diese Woche entstand.").await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.eingerichtet().await;
    a
}

/// Dazu die Adresse über HTTPS geprüft und hochgeladen; der Webserver liefert den Web-Ordner aus.
async fn oben() -> (Aufbau, Webserver) {
    let mut a = eingerichtet().await;
    let w = Webserver::starten(Einstellung { ordner: a.platte(WEB), art: Art::Apache }, &[ADRESSE]).await;
    pruefung::testnetz_setzen(&a.s.z, w.netz());
    a.ok("website_grunddaten_setzen", json!({ "adresse": ADRESSE })).await;
    // „Website ansehen“ öffnet nur die geprüfte Adresse über HTTPS (werkstatt_website_ansehen).
    use publisher::schaufenster::webspace::oeffentliche_adresse;
    assert_eq!(oeffentliche_adresse(&a.s.z).await.unwrap_err().code, "nicht_online");
    assert_eq!(a.ok("webspace_adresse_pruefen", json!({})).await["https"], true);
    assert_eq!(oeffentliche_adresse(&a.s.z).await.unwrap(), format!("https://{ADRESSE}/"));
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    (a, w)
}

async fn abgleichen(a: &mut Aufbau, reparieren: Option<bool>) -> Value {
    let mut args = json!({ "warten": true });
    if let Some(r) = reparieren { args["reparieren"] = json!(r); }
    a.ok("abgleich_starten", args).await
}

/// Die Dateien der hochgeladenen Ausgabe im Web-Ordner.
fn lokal(a: &Aufbau) -> BTreeMap<String, Vec<u8>> {
    let ausgabe = a.s.z.konfig.daten.join(statik::AUSGABE);
    let ordner = statik::zeiger(&ausgabe, statik::HOCHGELADEN).expect("hochgeladen");
    statisch::dateien(&ausgabe.join(ordner).join("web"))
}

/// Was im Web-Ordner auf dem Server liegt, ohne `.well-known`.
fn im_web(a: &Aufbau) -> BTreeMap<String, Vec<u8>> {
    statisch::dateien(&a.platte(WEB)).into_iter().filter(|(p, _)| !p.starts_with(".well-known/")).collect()
}

fn zahl(v: &Value, feld: &str) -> i64 { v[feld].as_i64().unwrap_or_else(|| panic!("{feld} fehlt: {v:#}")) }

fn saetze(v: &Value) -> String { v["meldungen"].as_array().unwrap().iter().map(|m| m.as_str().unwrap()).collect::<Vec<_>>().join(" ") }

/// Jede Änderung auf dem Server lag in einer der beiden Wurzeln.
fn nur_in_den_wurzeln(protokoll: &[String]) {
    for z in protokoll {
        for p in z.split(' ').skip(1).filter(|p| p.starts_with('/')) {
            assert!(p.starts_with(&format!("{WEB}/")) || p.starts_with(&format!("{PUBLISHER}/")), "außerhalb der Wurzeln: {z}");
        }
    }
}

#[tokio::test]
async fn erkennt_alles_fremdes_in_die_quarantaene_der_rest_repariert() {
    let (mut a, w) = oben().await;

    // Nach dem Hochladen glich die Werkstatt von selbst ab: grün, über HTTPS wie ein Besucher.
    let l = a.ok("abgleich_lesen", json!({})).await;
    let erster = l["letzter"].clone();
    assert_eq!((erster["anlass"].as_str(), erster["stufe"].as_str()), (Some("hochladen"), Some("gruen")), "{l:#}");
    assert!(zahl(&erster, "geprueft") > 3 && l["reparieren"] == true && l["laeuft"] == false && l["moeglich"] == true, "{l:#}");
    // Wie ein Browser, nicht als Publisher erkennbar; der Webserver packt Text mit gzip, und grün
    // heißt: Die Prüfung entpackt es zu denselben Bytes.
    let k = w.koepfe("/");
    assert!(k.contains(&("referer".into(), format!("https://{ADRESSE}:{}/", w.https_port))), "{k:?}");
    assert!(k.contains(&("cache-control".into(), "no-cache".into())), "{k:?}");
    let ua = k.iter().find(|(n, _)| n == "user-agent").map(|(_, w)| w.to_ascii_lowercase()).unwrap_or_default();
    assert!(ua.starts_with("mozilla/5.0 (windows nt 10.0") && ua.contains(" chrome/") && !ua.contains("publisher"), "{ua}");
    for kopf in [("accept-encoding", "gzip, deflate"), ("sec-fetch-dest", "document"), ("sec-fetch-mode", "navigate"), ("sec-fetch-site", "same-origin")] {
        assert!(k.contains(&(kopf.0.into(), kopf.1.into())), "{kopf:?}: {k:?}");
    }
    let css = w.koepfe(&format!("/{}", lokal(&a).keys().find(|p| p.ends_with(".css")).expect("ein Stil")));
    assert!(css.contains(&("sec-fetch-dest".into(), "style".into())), "{css:?}");
    assert_eq!(a.ok("webspace_lesen", json!({})).await["letzterAbgleich"]["nummer"], erster["nummer"]);

    let lokal = lokal(&a);
    let web = a.platte(WEB);
    // Eine Seite bei gleicher Größe verändert.
    let index = std::fs::read(web.join("index.html")).unwrap();
    let stelle = index.windows(7).rposition(|x| x == b"</html>").expect("</html>");
    let mut boese = index.clone();
    boese[stelle..stelle + 7].copy_from_slice(b"</HTML>");
    std::fs::write(web.join("index.html"), &boese).unwrap();
    // Fremdes: ein Skript, ein Ordner, ein Rest, eine Verknüpfung nach außen und ein Skript in
    // einem Ordner der Website.
    std::fs::write(web.join("shell.php"), "<?php system($_GET['c']);").unwrap();
    std::fs::create_dir_all(web.join("alt/tief")).unwrap();
    std::fs::write(web.join("alt/tief/x.txt"), "alt").unwrap();
    std::fs::write(web.join(".publisher-0123456789abcdef.tmp"), "Rest").unwrap();
    std::fs::create_dir_all(web.join("verweis")).unwrap();
    a.server.verknuepfung(&format!("{WEB}/verweis"), "/etc");
    let ordner = lokal.keys().find_map(|p| p.split_once('/').map(|(o, _)| o.to_string())).unwrap();
    std::fs::write(web.join(&ordner).join("x.php"), "<?php").unwrap();
    // Eine Seite gelöscht.
    let weg = lokal.keys().find(|p| p.ends_with("/index.html")).unwrap().clone();
    std::fs::remove_file(web.join(&weg)).unwrap();
    // stand.json mit falscher Signatur.
    let stand = std::fs::read(a.platte(PUBLISHER).join("stand.json")).unwrap();
    let gefaelscht = String::from_utf8(stand.clone()).unwrap().replacen("\"index.html\"", "\"Index.html\"", 1);
    assert_ne!(gefaelscht.as_bytes(), &stand[..]);
    std::fs::write(a.platte(PUBLISHER).join("stand.json"), &gefaelscht).unwrap();

    a.server.protokoll();
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["anlass"].as_str(), r["stufe"].as_str()), (Some("knopf"), Some("rot")), "{r:#}");
    assert_eq!(zahl(&r, "fremd"), 4, "shell.php, alt/, verweis, {ordner}/x.php: {r:#}");
    assert_eq!(zahl(&r, "fehlend"), 1, "{r:#}");
    assert_eq!(zahl(&r, "veraendert"), 2, "index.html und stand.json: {r:#}");
    assert_eq!((zahl(&r, "anders"), zahl(&r, "repariert"), zahl(&r, "offen")), (0, 7, 0), "{r:#}");
    let s = saetze(&r);
    for erwartet in ["shell.php", "alt/", "keine gültige Unterschrift", &weg, "index.html", "stimmen sie jetzt", "Reste abgebrochener Läufe"] {
        assert!(s.contains(erwartet), "{erwartet}: {s}");
    }

    // Der Web-Ordner gleicht wieder der Ausgabe; das Fremde liegt unverändert in der Quarantäne.
    assert_eq!(im_web(&a), lokal);
    assert_eq!(std::fs::read(a.platte(PUBLISHER).join("stand.json")).unwrap(), stand);
    let q = r["quarantaene"].as_str().unwrap().to_string();
    assert!(q.starts_with("quarantaene/abgleich-"), "{q}");
    let qd = a.platte(&format!("{PUBLISHER}/{q}"));
    assert_eq!(std::fs::read_to_string(qd.join("shell.php")).unwrap(), "<?php system($_GET['c']);");
    assert_eq!(std::fs::read_to_string(qd.join("alt/tief/x.txt")).unwrap(), "alt");
    assert!(qd.join("verweis").is_dir() && qd.join(&ordner).join("x.php").is_file(), "{:?}", sftp::dateien(&qd));
    assert!(!web.join("verweis").exists() && sftp::vorlaeufige(&web).is_empty());
    let protokoll = a.server.protokoll();
    nur_in_den_wurzeln(&protokoll);
    assert!(protokoll.contains(&format!("chmod {PUBLISHER}/{q} 700")), "{protokoll:?}");
    assert!(!protokoll.iter().any(|z| z.starts_with("remove ") && z.contains("/quarantaene/")), "in der Quarantäne wird nichts gelöscht: {protokoll:?}");

    // Noch einmal: alles stimmt.
    let r2 = abgleichen(&mut a, None).await;
    assert_eq!(r2["stufe"], "gruen", "{r2:#}");
    assert!(a.server.protokoll().is_empty(), "ohne Fund wird nichts geschrieben");
}

#[tokio::test]
async fn in_well_known_bleibt_nur_was_hoster_brauchen() {
    let (mut a, _w) = oben().await;
    let web = a.platte(WEB);
    let wk = web.join(".well-known");
    // Geduldet: Beweise der Zertifikatsprüfung (acme-challenge/x stammt aus dem Aufbau) und
    // security.txt.
    std::fs::write(wk.join("acme-challenge/Abc-12_x"), "beweis").unwrap();
    std::fs::write(wk.join("security.txt"), "Contact: mailto:sicherheit@example.org\n").unwrap();
    // Fremd: eine eigene .htaccess, eine Seite, ein Skript unter acme-challenge/, ein anderer Ordner.
    std::fs::write(wk.join(".htaccess"), "Options +Indexes\n").unwrap();
    std::fs::write(wk.join("x.html"), "<p>fremd</p>").unwrap();
    std::fs::write(wk.join("acme-challenge/y.php"), "<?php").unwrap();
    std::fs::create_dir_all(wk.join("pki-validation")).unwrap();
    std::fs::write(wk.join("pki-validation/ABC.txt"), "fremd").unwrap();

    a.server.protokoll();
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["stufe"].as_str(), zahl(&r, "fremd"), zahl(&r, "repariert")), (Some("rot"), 4, 4), "{r:#}");
    let s = saetze(&r);
    assert!(s.contains("acme-challenge/") && s.contains("security.txt") && s.contains("DNS-Eintrag"), "{s}");
    assert_eq!(
        sftp::dateien(&wk),
        ["acme-challenge/Abc-12_x", "acme-challenge/x", "security.txt"],
        "nur was Hoster brauchen, bleibt"
    );
    let q = r["quarantaene"].as_str().unwrap().to_string();
    let qd = a.platte(&format!("{PUBLISHER}/{q}"));
    assert_eq!(
        sftp::dateien(&qd),
        [".well-known/.htaccess", ".well-known/acme-challenge/y.php", ".well-known/pki-validation/ABC.txt", ".well-known/x.html"]
    );
    nur_in_den_wurzeln(&a.server.protokoll());
    assert_eq!(abgleichen(&mut a, None).await["stufe"], "gruen");

    // .well-known als Datei: fremd, ebenso als Verknüpfung; der Abgleich folgt ihr nicht.
    std::fs::rename(&wk, web.join("wk-alt")).unwrap();
    std::fs::write(&wk, "kein Ordner").unwrap();
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["stufe"].as_str(), zahl(&r, "fremd"), zahl(&r, "repariert")), (Some("rot"), 2, 2), ".well-known und wk-alt/: {r:#}");
    assert!(!wk.exists() && !web.join("wk-alt").exists());
    std::fs::create_dir_all(wk.join("acme-challenge")).unwrap();
    std::fs::write(wk.join("acme-challenge/x"), "beweis").unwrap();
    a.server.verknuepfung(&format!("{WEB}/.well-known"), "/etc");
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["stufe"].as_str(), zahl(&r, "fremd")), (Some("rot"), 1), "{r:#}");
    assert!(!wk.exists(), "die Verknüpfung liegt in der Quarantäne");
    a.server.keine_verknuepfungen();
    assert_eq!(abgleichen(&mut a, None).await["stufe"], "gruen");
}

#[tokio::test]
async fn alte_stand_json_und_was_der_webserver_einschleust() {
    let (mut a, w) = oben().await;
    let alt = std::fs::read(a.platte(PUBLISHER).join("stand.json")).unwrap();
    seite(&mut a, "Werkzeug", "werkzeug", "Hobel, Säge, Stemmeisen.").await;
    let v = a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    assert!(v["hochladen"]["hochgeladen"].as_u64().unwrap() > 0, "{v}");
    let neu = std::fs::read(a.platte(PUBLISHER).join("stand.json")).unwrap();
    assert_ne!(alt, neu);
    assert_eq!(a.ok("abgleich_lesen", json!({})).await["letzter"]["stufe"], "gruen");

    // Ein alter, gültig signierter Stand: rot, und die Werkstatt bringt den neuen zurück.
    std::fs::write(a.platte(PUBLISHER).join("stand.json"), &alt).unwrap();
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["stufe"].as_str(), zahl(&r, "veraendert"), zahl(&r, "repariert")), (Some("rot"), 1, 1), "{r:#}");
    assert!(saetze(&r).contains("anderen Stand"), "{r:#}");
    assert_eq!(std::fs::read(a.platte(PUBLISHER).join("stand.json")).unwrap(), neu);

    // Der Webserver schiebt etwas in die Startseite; die Datei auf dem Webspace bleibt, wie sie ist.
    let index = std::fs::read(a.platte(WEB).join("index.html")).unwrap();
    let mut boese = index.clone();
    boese.extend_from_slice(b"<script src=\"https://boese.example/x.js\"></script>");
    w.einschleusen("/", boese);
    a.server.protokoll();
    let r = abgleichen(&mut a, None).await;
    assert_eq!(r["stufe"], "rot", "{r:#}");
    assert_eq!((zahl(&r, "anders"), zahl(&r, "veraendert"), zahl(&r, "repariert"), zahl(&r, "offen")), (1, 0, 0, 0), "{r:#}");
    let s = saetze(&r);
    assert!(s.contains("liefert eine Datei anders aus") && s.contains("/ (anderer Inhalt)") && s.contains("Hoster"), "{s}");
    assert!(a.server.protokoll().is_empty(), "nichts zu reparieren, nichts geschrieben");
    assert_eq!(std::fs::read(a.platte(WEB).join("index.html")).unwrap(), index);

    // Die Datei auf dem Webspace ist verändert, und der Webserver schiebt etwas ein: Die Werkstatt
    // repariert die Datei; was der Server tut, bleibt rot.
    let mut kaputt = index.clone();
    let i = kaputt.len() - 2;
    kaputt[i] ^= 0x20;
    std::fs::write(a.platte(WEB).join("index.html"), &kaputt).unwrap();
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["stufe"].as_str(), zahl(&r, "veraendert"), zahl(&r, "anders"), zahl(&r, "repariert"), zahl(&r, "offen")), (Some("rot"), 1, 1, 1, 0), "{r:#}");
    assert_eq!(std::fs::read(a.platte(WEB).join("index.html")).unwrap(), index, "die Datei ist repariert");
}

#[tokio::test]
async fn ohne_reparatur_nur_ein_bericht_und_jetzt_reparieren() {
    let (mut a, _w) = oben().await;
    assert_eq!(a.ok("abgleich_einstellungen_setzen", json!({ "reparieren": false })).await["reparieren"], false);
    assert_eq!(a.ok("abgleich_lesen", json!({})).await["reparieren"], false);
    let lokal = lokal(&a);
    let weg = lokal.keys().find(|p| p.ends_with("/index.html")).unwrap().clone();
    std::fs::remove_file(a.platte(WEB).join(&weg)).unwrap();
    std::fs::write(a.platte(WEB).join("shell.php"), "<?php").unwrap();

    a.server.protokoll();
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["stufe"].as_str(), zahl(&r, "fremd"), zahl(&r, "fehlend"), zahl(&r, "repariert"), zahl(&r, "offen")), (Some("rot"), 1, 1, 0, 2), "{r:#}");
    assert!(r["quarantaene"].is_null(), "{r:#}");
    assert!(saetze(&r).contains("„Jetzt reparieren“"), "{r:#}");
    assert!(a.server.protokoll().is_empty(), "nur berichtet");
    assert!(a.platte(WEB).join("shell.php").exists() && !a.platte(WEB).join(&weg).exists());

    // „Jetzt reparieren“: einmal mit Reparatur, die Einstellung bleibt.
    let r = abgleichen(&mut a, Some(true)).await;
    assert_eq!((zahl(&r, "repariert"), zahl(&r, "offen")), (2, 0), "{r:#}");
    assert!(!a.platte(WEB).join("shell.php").exists());
    assert_eq!(im_web(&a), lokal);
    assert_eq!(a.ok("abgleich_lesen", json!({})).await["reparieren"], false);

    // Im Hintergrund: Der Befehl kehrt gleich zurück, das Ergebnis kommt in abgleich_lesen.
    let vorher = a.ok("abgleich_lesen", json!({})).await["letzter"]["nummer"].as_i64().unwrap();
    assert_eq!(a.ok("abgleich_starten", json!({})).await["gestartet"], true);
    let mut l = Value::Null;
    for _ in 0..200 {
        l = a.ok("abgleich_lesen", json!({})).await;
        if l["laeuft"] == false && l["letzter"]["nummer"].as_i64() > Some(vorher) { break; }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!((l["letzter"]["anlass"].as_str(), l["letzter"]["stufe"].as_str()), (Some("knopf"), Some("gruen")), "{l:#}");

    // Im Protokoll: die Befehle als Befehl, die Läufe ohne Befehl als automatisch.
    let befehle = gemeinsam::protokoll(&a.s, "abgleich_starten").await;
    assert_eq!(befehle.len(), 3, "{befehle:?}");
    assert!(befehle.iter().all(|(_, e, _)| e == "erfolgreich"), "{befehle:?}");
    let automatisch = gemeinsam::protokoll(&a.s, "abgleich").await;
    assert_eq!(automatisch.len(), 2, "nach dem Hochladen und im Hintergrund: {automatisch:?}");
    assert!(automatisch.iter().all(|(o, e, _)| o.is_some() && e == "erfolgreich"), "{automatisch:?}");
}

#[tokio::test]
async fn ohne_https_gelb_quarantaene_lesen_und_loeschen_und_die_hintergrundrunde() {
    let mut a = eingerichtet().await;
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    // Eine neue Adresse ist noch nicht über HTTPS geprüft: Hochgeladen wird nicht mehr, und der
    // Abgleich prüft nur über SFTP.
    a.ok("website_grunddaten_setzen", json!({ "adresse": "www.neu.example" })).await;
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert!(r.status.as_u16() == 409 && r.text.contains("Prüfe die Adresse www.neu.example"), "{}", r.text);
    let l = abgleichen(&mut a, None).await;
    assert_eq!(l["stufe"], "gelb", "ohne geprüfte Adresse nur über SFTP: {l:#}");
    assert!(saetze(&l).contains("über SFTP geprüft"), "{l:#}");

    // Fremdes wandert in die Quarantäne; dort lässt es sich ansehen.
    std::fs::write(a.platte(WEB).join("shell.php"), "<?php echo 1;").unwrap();
    std::fs::create_dir_all(a.platte(WEB).join("alt")).unwrap();
    std::fs::write(a.platte(WEB).join("alt/x.txt"), "alt").unwrap();
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["stufe"].as_str(), zahl(&r, "fremd"), zahl(&r, "repariert")), (Some("rot"), 2, 2), "{r:#}");
    let q = a.ok("quarantaene_lesen", json!({})).await;
    let ordner = q["ordner"].as_array().unwrap();
    let abg = ordner.iter().find(|o| o["anlass"] == "abgleich").unwrap_or_else(|| panic!("{q:#}")).clone();
    let name = abg["name"].as_str().unwrap().to_string();
    assert_eq!(format!("quarantaene/{name}"), r["quarantaene"].as_str().unwrap());
    assert_eq!((abg["dateien"].as_u64(), abg["bytes"].as_u64(), abg["loeschbar"].as_bool()), (Some(2), Some(16), Some(true)), "{abg:#}");
    assert_eq!(abg["namen"], json!(["alt/x.txt", "shell.php"]), "{abg:#}");
    assert!(abg["zeit"].as_str().is_some_and(|z| z.ends_with('Z')), "{abg:#}");
    let ein = ordner.iter().find(|o| o["anlass"] == "einrichtung").unwrap_or_else(|| panic!("{q:#}"));
    assert_eq!((ein["dateien"].as_u64(), ein["namen"].clone()), (Some(1), json!(["index.php"])), "der leere Ordner cgi-bin zählt nicht: {ein:#}");

    // Eine Verknüpfung in der Quarantäne zählt als ein Eintrag; ihr folgt die Werkstatt nicht.
    a.server.verknuepfung(&format!("{PUBLISHER}/quarantaene/{name}/alt"), WEB);
    let q = a.ok("quarantaene_lesen", json!({})).await;
    let abg = q["ordner"].as_array().unwrap().iter().find(|o| o["name"] == name.as_str()).unwrap().clone();
    assert_eq!(abg["namen"], json!(["alt", "shell.php"]), "{abg:#}");
    a.server.keine_verknuepfungen();

    // Löschen nur mit einem Namen, den die Werkstatt vergibt, und nur in der Quarantäne.
    for falsch in ["", "..", "../html", "fremd", "abgleich-20261205T101112Z/..", "eingang/../..", "abgleich-20261205T101112Z-1000"] {
        let r = a.befehl("quarantaene_loeschen", json!({ "name": falsch })).await;
        assert_eq!(r.status.as_u16(), 422, "{falsch}: {}", r.text);
    }
    let r = a.befehl("quarantaene_loeschen", json!({ "name": "abgleich-20000101T000000Z" })).await;
    assert_eq!(r.status.as_u16(), 404, "{}", r.text);
    a.server.protokoll();
    let d = a.ok("quarantaene_loeschen", json!({ "name": name })).await;
    assert_eq!(d["geloescht"], 3, "shell.php, alt, alt/x.txt: {d}");
    assert!(!a.platte(&format!("{PUBLISHER}/quarantaene/{name}")).exists());
    for z in a.server.protokoll() {
        assert!(z.split(' ').skip(1).all(|p| p.starts_with(&format!("{PUBLISHER}/quarantaene/{name}"))), "{z}");
    }
    let q = a.ok("quarantaene_lesen", json!({})).await;
    assert!(q["ordner"].as_array().unwrap().iter().all(|o| o["anlass"] != "abgleich"), "{q:#}");

    // Die Hintergrundrunde: Der letzte Abgleich lag nach dem Start, also keiner; lag er davor,
    // folgt einer mit dem Anlass „start“.
    let zahl_der_laeufe = |a: &Aufbau| {
        let db = a.s.z.db.clone();
        async move { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM abgleiche").fetch_one(&db).await.unwrap() }
    };
    let n = zahl_der_laeufe(&a).await;
    publisher::betrieb::hintergrund_runde(&a.s.z).await.unwrap();
    assert_eq!(zahl_der_laeufe(&a).await, n);
    sqlx::query("UPDATE abgleiche SET begonnen = '2000-01-01T00:00:00.000000Z'").execute(&a.s.z.db).await.unwrap();
    publisher::betrieb::hintergrund_runde(&a.s.z).await.unwrap();
    assert_eq!(zahl_der_laeufe(&a).await, n + 1);
    assert_eq!(a.ok("abgleich_lesen", json!({})).await["letzter"]["anlass"], "start");

    // Getrennt: Die Werkstatt vergisst die Abgleiche, und keiner ist mehr möglich.
    a.ok("webspace_trennen", json!({})).await;
    let l = a.ok("abgleich_lesen", json!({})).await;
    assert!(l["letzter"].is_null() && l["moeglich"] == false, "{l:#}");
    let r = a.befehl("abgleich_starten", json!({ "warten": true })).await;
    assert_eq!(r.status.as_u16(), 409, "{}", r.text);
}

/// Eine Panik mitten im Abgleich (Testhaken, nur im Debug-Bau) beendet seinen Lauf rot mit einem
/// Satz, statt die Zeile unbeendet zu lassen; die Runde im Hintergrund läuft weiter, und der
/// nächste Abgleich ist wieder grün.
#[tokio::test]
async fn eine_panik_im_abgleich_endet_rot_und_die_runde_laeuft_weiter() {
    let (mut a, _w) = oben().await;
    publisher::betrieb::testpanik_setzen(&a.s.z, Some("abgleich_lauf"));
    let r = abgleichen(&mut a, None).await;
    assert_eq!((r["stufe"].as_str(), r["fehler"].as_str()), (Some("rot"), Some("panik")), "{r:#}");
    assert!(r["beendet"].is_string() && saetze(&r).contains("Programmfehler"), "{r:#}");
    assert_eq!(a.ok("abgleich_lesen", json!({})).await["laeuft"], false);

    // Im Hintergrund: Der Abgleich gerät in Panik, die Runde kommt zu Ende.
    sqlx::query("UPDATE abgleiche SET begonnen = '2000-01-01T00:00:00.000000Z'").execute(&a.s.z.db).await.unwrap();
    publisher::betrieb::hintergrund_runde(&a.s.z).await.unwrap();
    let l = a.ok("abgleich_lesen", json!({})).await;
    assert_eq!((l["letzter"]["anlass"].as_str(), l["letzter"]["stufe"].as_str(), l["laeuft"].as_bool()), (Some("start"), Some("rot"), Some(false)), "{l:#}");
    let automatisch = gemeinsam::protokoll(&a.s, "abgleich").await;
    assert!(automatisch.iter().any(|(_, e, c)| e == "fehlgeschlagen" && c.as_deref() == Some("panik")), "{automatisch:?}");

    publisher::betrieb::testpanik_setzen(&a.s.z, None);
    assert_eq!(abgleichen(&mut a, None).await["stufe"], "gruen");
}
