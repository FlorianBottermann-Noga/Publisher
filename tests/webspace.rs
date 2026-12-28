//! Einrichtung des Webspace über die Befehle (docs/UMBAU.md › 12.3, „Einrichten“) gegen den
//! SFTP-Server im Test: Host-Schlüssel zeigen und bestätigen, anmelden, Web-Ordner wählen,
//! `publisher/` daneben oder innen, Quarantäne, Trennen.

use crate::gemeinsam::sftp::{self, Zugang as ServerZugang};
use crate::gemeinsam::http::{Art, Einstellung, Webserver};
use crate::gemeinsam::webspace::{aufbau, ADRESSE, BENUTZER, PASSWORT, WEB};
use crate::gemeinsam;
use axum::http::StatusCode;
use serde_json::{json, Value};

#[tokio::test]
async fn einrichten_schritt_fuer_schritt() {
    let mut a = aufbau().await;
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!(l["eingerichtet"], false);
    assert_eq!(l["sshSchluessel"], Value::Null);

    // 1. Der Host-Schlüssel wird gezeigt, ohne Anmeldung.
    let port = a.server.port;
    let v = a.ok("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER })).await;
    assert_eq!(v["hostSchluessel"]["fingerabdruck"], a.fingerabdruck());
    assert_eq!(v["hostSchluessel"]["art"], "ssh-ed25519");
    assert_eq!(v["bekannt"], false);
    assert_eq!(a.server.anmeldungen(), 0);
    let r = a.befehl("webspace_anmelden", json!({ "art": "schluessel" })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("host_nicht_bestaetigt")), "{}", r.text);

    // Bestätigt wird nur der gezeigte Fingerabdruck.
    let r = a.befehl("webspace_host_bestaetigen", json!({ "fingerabdruck": "SHA256:nichtDerGezeigte" })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("fingerabdruck_anders")), "{}", r.text);
    let f = a.fingerabdruck();
    a.ok("webspace_host_bestaetigen", json!({ "fingerabdruck": f })).await;
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!(l["hostSchluessel"]["fingerabdruck"], f);
    assert_eq!(l["gezeigt"], Value::Null);
    // Derselbe Server noch einmal: bekannt, nichts ändert sich.
    let v = a.ok("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER })).await;
    assert_eq!(v["bekannt"], true);

    // 2. Der SSH-Schlüssel entsteht einmal; ohne Eintrag beim Hoster scheitert die Anmeldung.
    let k1 = a.ok("webspace_ssh_schluessel", json!({})).await;
    assert_eq!(k1["erzeugt"], true);
    let zeile = k1["oeffentlich"].as_str().unwrap().to_string();
    assert!(zeile.starts_with("ssh-ed25519 ") && zeile.ends_with(" slowautomatics-publisher"), "{zeile}");
    let k2 = a.ok("webspace_ssh_schluessel", json!({})).await;
    assert_eq!((k2["erzeugt"].clone(), k2["oeffentlich"].as_str()), (json!(false), Some(zeile.as_str())));
    let r = a.befehl("webspace_anmelden", json!({ "art": "schluessel" })).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (424, Some("anmeldung_abgelehnt")), "{}", r.text);
    let k = russh::keys::PublicKey::from_openssh(&zeile).unwrap();
    a.server.zugang(ServerZugang { benutzer: BENUTZER.into(), passwort: None, schluessel: Some(k) });
    let m = a.ok("webspace_anmelden", json!({ "art": "schluessel" })).await;
    assert_eq!(m["anmeldung"], "schluessel");
    assert_eq!(m["start"], "/home/web123");

    // 3. Ordner wählen: Die Liste beginnt, wo SFTP beginnt.
    let o = a.ok("webspace_ordner", json!({})).await;
    assert_eq!(o["pfad"], "/home/web123");
    assert_eq!(o["eltern"], "/home");
    assert_eq!(o["eintraege"], json!([{ "name": "html", "art": "ordner", "groesse": o["eintraege"][0]["groesse"] }]));
    let r = a.befehl("webspace_ordner", json!({ "pfad": "/home/web123/../.." })).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Was schon im Web-Ordner liegt, wird gezeigt und erst nach Bestätigung verschoben.
    a.server.protokoll();
    let r = a.befehl("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html" })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("webordner_belegt")), "{}", r.text);
    let namen: Vec<&str> = r.json["details"]["eintraege"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(namen, ["cgi-bin", "index.php"], ".well-known bleibt mit dem Beweis der Zertifikatsprüfung");
    assert!(a.platte("/home/web123/html/index.php").exists(), "ohne Bestätigung wird nichts verschoben");

    let e = a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html", "quarantaene": true })).await;
    assert_eq!(e["webOrdner"], "/home/web123/html");
    assert_eq!(e["publisherOrdner"], "/home/web123/publisher");
    assert_eq!(e["publisherLage"], "daneben");
    assert_eq!(e["verschoben"], 2);
    let q = e["quarantaene"].as_str().unwrap().to_string();
    assert!(q.starts_with("quarantaene/einrichtung-"), "{q}");
    assert_eq!(sftp::dateien(&a.platte("/home/web123/html")), [".well-known/acme-challenge/x"]);
    let pub_dateien = sftp::dateien(&a.platte("/home/web123/publisher"));
    assert!(pub_dateien.contains(&format!("{q}/index.php")), "{pub_dateien:?}");
    assert!(pub_dateien.contains(&".publisher-website".to_string()) && pub_dateien.contains(&".htaccess".to_string()), "{pub_dateien:?}");
    let schritte = a.server.protokoll();
    assert!(schritte.contains(&"chmod /home/web123/publisher 711".to_string()), "{schritte:?}");
    assert!(schritte.contains(&"chmod /home/web123/publisher/quarantaene 700".to_string()), "{schritte:?}");

    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!(l["eingerichtet"], true);
    assert_eq!(l["dateien"], 2, "Merkzeichen und .htaccess in publisher/");

    // Noch einmal derselbe Ordner: Das eigene publisher/ wird wiedererkannt, nichts verschoben.
    std::fs::write(a.platte("/home/web123/html/index.html"), "eigene Website").unwrap();
    let e2 = a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html" })).await;
    assert_eq!((e2["publisherOrdner"].as_str(), e2["verschoben"].as_u64()), (Some("/home/web123/publisher"), Some(0)));
    assert!(!a.server.protokoll().iter().any(|s| s.starts_with("mkdir")), "kein neuer Ordner");

    // Ins Protokoll kommt jeder ändernde Befehl, aber nichts von seinen Argumenten.
    let p = gemeinsam::protokoll(&a.s, "webspace_ordner_setzen").await;
    assert_eq!(p.len(), 3);
    assert_eq!(p[0], (None, "fehlgeschlagen".into(), Some("webordner_belegt".into())));
}

#[tokio::test]
async fn in_well_known_bleibt_beim_einrichten_nur_das_noetige() {
    // In .well-known/ bleiben nur Beweise der Zertifikatsprüfung und security.txt; eine eigene
    // .htaccess oder eine Seite dort ist fremd und wandert mit ihrem Pfad in die Quarantäne.
    let mut a = aufbau().await;
    let wk = a.platte("/home/web123/html/.well-known");
    std::fs::write(wk.join("security.txt"), "Contact: mailto:sicherheit@example.org\n").unwrap();
    std::fs::write(wk.join(".htaccess"), "Options +Indexes\n").unwrap();
    std::fs::write(wk.join("x.html"), "<p>fremd</p>").unwrap();
    std::fs::write(wk.join("acme-challenge/y.php"), "<?php").unwrap();
    a.angemeldet().await;
    let r = a.befehl("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html" })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("webordner_belegt")), "{}", r.text);
    let mut namen: Vec<&str> = r.json["details"]["eintraege"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    namen.sort();
    assert_eq!(namen, [".well-known/.htaccess", ".well-known/acme-challenge/y.php", ".well-known/x.html", "cgi-bin", "index.php"]);
    let e = a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html", "quarantaene": true })).await;
    assert_eq!(e["verschoben"], 5);
    assert_eq!(sftp::dateien(&a.platte("/home/web123/html")), [".well-known/acme-challenge/x", ".well-known/security.txt"]);
    let q = e["quarantaene"].as_str().unwrap();
    let pub_dateien = sftp::dateien(&a.platte("/home/web123/publisher"));
    for p in [".well-known/.htaccess", ".well-known/acme-challenge/y.php", ".well-known/x.html"] {
        assert!(pub_dateien.contains(&format!("{q}/{p}")), "{p}: {pub_dateien:?}");
    }

    // .well-known als Datei oder als Verknüpfung ist fremd.
    for verknuepfung in [false, true] {
        let mut a = aufbau().await;
        let wk = a.platte("/home/web123/html/.well-known");
        if verknuepfung {
            a.server.verknuepfung("/home/web123/html/.well-known", "/etc");
        } else {
            std::fs::remove_dir_all(&wk).unwrap();
            std::fs::write(&wk, "kein Ordner").unwrap();
        }
        a.angemeldet().await;
        let r = a.befehl("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html" })).await;
        let mut namen: Vec<&str> = r.json["details"]["eintraege"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
        namen.sort();
        assert_eq!(namen, [".well-known", "cgi-bin", "index.php"], "Verknüpfung {verknuepfung}");
        a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html", "quarantaene": true })).await;
        assert!(!wk.exists(), "Verknüpfung {verknuepfung}");
    }
}

#[tokio::test]
async fn publisher_innen_wenn_daneben_nicht_geht() {
    // Ein fremdes publisher/ neben dem Web-Ordner bleibt unberührt.
    let mut a = aufbau().await;
    std::fs::create_dir_all(a.platte("/home/web123/publisher")).unwrap();
    std::fs::write(a.platte("/home/web123/publisher/fremd.txt"), "von jemand anderem").unwrap();
    std::fs::remove_file(a.platte("/home/web123/html/index.php")).unwrap();
    std::fs::remove_dir(a.platte("/home/web123/html/cgi-bin")).unwrap();
    a.angemeldet().await;
    let e = a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html" })).await;
    assert_eq!(e["publisherLage"], "innen");
    let innen = e["publisherOrdner"].as_str().unwrap();
    let name = innen.strip_prefix("/home/web123/html/").unwrap();
    assert!(publisher::schaufenster::webspace::ist_innen_name(name), "{name}");
    assert_eq!(sftp::dateien(&a.platte("/home/web123/publisher")), ["fremd.txt"]);
    // Beim nächsten Mal wird das eigene innere publisher/ wiedererkannt.
    let e2 = a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html" })).await;
    assert_eq!(e2["publisherOrdner"].as_str(), Some(innen));

    // Darf über dem Web-Ordner nichts entstehen, kommt publisher/ ebenfalls nach innen.
    let mut b = aufbau().await;
    b.server.schreibschutz("/home/web123");
    b.angemeldet().await;
    let e = b.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html", "quarantaene": true })).await;
    assert_eq!(e["publisherLage"], "innen");
    assert!(!b.platte("/home/web123/publisher").exists());
    let innen = e["publisherOrdner"].as_str().unwrap().strip_prefix("/home/web123/html/").unwrap().to_string();
    let im_web = sftp::dateien(&b.platte("/home/web123/html"));
    assert!(im_web.iter().any(|p| p.starts_with(&format!("{innen}/quarantaene/einrichtung-")) && p.ends_with("/index.php")), "{im_web:?}");
    assert!(im_web.contains(&format!("{innen}/.htaccess")), "{im_web:?}");
}

#[tokio::test]
async fn passwort_nur_nach_gelungener_anmeldung_und_nie_im_protokoll() {
    let mut a = aufbau().await;
    let port = a.server.port;
    a.ok("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER })).await;
    let f = a.fingerabdruck();
    a.ok("webspace_host_bestaetigen", json!({ "fingerabdruck": f })).await;

    let r = a.befehl("webspace_anmelden", json!({ "art": "passwort", "passwort": "falsch-falsch-falsch" })).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (424, Some("anmeldung_abgelehnt")), "{}", r.text);
    assert!(!r.text.contains("falsch-falsch"));
    assert_eq!(a.ok("webspace_lesen", json!({})).await["passwortGemerkt"], false);

    let m = a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!(m["anmeldung"], "passwort");
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!((l["passwortGemerkt"].clone(), l["anmeldung"].clone()), (json!(true), json!("passwort")));
    assert!(!l.to_string().contains(PASSWORT));
    // Die Werkstatt verbindet sich jetzt mit dem gemerkten Passwort.
    let o = a.ok("webspace_ordner", json!({ "pfad": "/home/web123/html" })).await;
    assert_eq!(o["pfad"], "/home/web123/html");

    // Nach einer Anmeldung mit Schlüssel verlässt das Passwort den Schlüsselbund.
    let zeile = a.ok("webspace_ssh_schluessel", json!({})).await["oeffentlich"].as_str().unwrap().to_string();
    a.server.zugang(ServerZugang { benutzer: BENUTZER.into(), passwort: Some(PASSWORT.into()), schluessel: Some(russh::keys::PublicKey::from_openssh(&zeile).unwrap()) });
    a.ok("webspace_anmelden", json!({ "art": "schluessel" })).await;
    assert_eq!(a.ok("webspace_lesen", json!({})).await["passwortGemerkt"], false);

    // Weder Protokoll noch Datenbank enthalten das Passwort.
    let zeilen: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as("SELECT name, objekt, code FROM protokoll").fetch_all(&a.s.z.db).await.unwrap();
    assert!(zeilen.iter().any(|(n, _, _)| n == "webspace_anmelden"));
    assert!(!format!("{zeilen:?}").contains(PASSWORT));
    a.s.z.db.close().await;
    for e in std::fs::read_dir(&a.s.z.konfig.daten).unwrap().flatten() {
        if e.path().is_file() {
            let roh = std::fs::read(e.path()).unwrap();
            assert!(!roh.windows(PASSWORT.len()).any(|w| w == PASSWORT.as_bytes()), "{} enthält das Passwort", e.path().display());
        }
    }
}

#[tokio::test]
async fn einmal_mit_passwort_traegt_den_schluessel_ein() {
    // Mit dem Passwort trägt die Werkstatt ihren SSH-Schlüssel in ~/.ssh/authorized_keys ein,
    // meldet sich zur Probe mit ihm an und vergisst das Passwort. Was dort stand, bleibt.
    let mut a = aufbau().await;
    a.server.heim_schluessel(true);
    let datei = a.platte("/home/web123/.ssh/authorized_keys");
    std::fs::create_dir_all(datei.parent().unwrap()).unwrap();
    let vorher = "# Laptop
ssh-ed25519 AAAAvorhanden alex@example.org";
    std::fs::write(&datei, vorher).unwrap();
    a.bestaetigt().await;
    a.server.protokoll();
    let m = a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!((m["anmeldung"].as_str(), m["schluesselEingetragen"].as_bool()), (Some("schluessel"), Some(true)), "{m}");
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!((l["anmeldung"].as_str(), l["passwortGemerkt"].as_bool()), (Some("schluessel"), Some(false)));
    let zeile = l["sshSchluessel"].as_str().unwrap().to_string();
    assert_eq!(std::fs::read_to_string(&datei).unwrap(), format!("{vorher}
{zeile}
"));
    let schritte = a.server.protokoll();
    assert!(schritte.iter().any(|s| s.starts_with("posix-rename ") && s.ends_with(" /home/web123/.ssh/authorized_keys")), "{schritte:?}");
    assert!(schritte.iter().any(|s| s.starts_with("chmod /home/web123/.ssh/.publisher-") && s.ends_with(" 600")), "{schritte:?}");

    // Ab jetzt ohne Passwort: Der Server nimmt keins mehr an, die Werkstatt kommt trotzdem hinein.
    a.server.zugang(ServerZugang { benutzer: BENUTZER.into(), passwort: None, schluessel: None });
    a.ok("webspace_ordner", json!({})).await;

    // Noch einmal: Der Schlüssel steht schon da, die Datei bleibt unberührt.
    a.server.zugang(ServerZugang { benutzer: BENUTZER.into(), passwort: Some(PASSWORT.into()), schluessel: None });
    let m = a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!(m["schluesselEingetragen"], true);
    assert!(!a.server.protokoll().iter().any(|s| s.contains("authorized_keys")));
    assert_eq!(std::fs::read_to_string(&datei).unwrap(), format!("{vorher}
{zeile}
"));
}

#[tokio::test]
async fn ohne_schluessel_beim_hoster_bleibt_das_passwort() {
    // Nimmt der Webspace keine Schlüssel aus authorized_keys an (etwa SFTP ohne Shell), bleibt
    // nichts zurück, was die Werkstatt angelegt hat, und das Passwort kommt in den Schlüsselbund.
    let mut a = aufbau().await;
    a.bestaetigt().await;
    let m = a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!((m["anmeldung"].as_str(), m["schluesselEingetragen"].as_bool(), m["schluesselFehler"].as_str()), (Some("passwort"), Some(false), None), "{m}");
    assert!(!a.platte("/home/web123/.ssh").exists(), "{:?}", a.server.protokoll());
    assert_eq!(a.ok("webspace_lesen", json!({})).await["passwortGemerkt"], true);

    // Ohne posix-rename ersetzt die Werkstatt eine vorhandene authorized_keys nicht; eine
    // Verknüpfung an ihrer Stelle lässt sie in Ruhe.
    a.server.heim_schluessel(true);
    a.server.posix_rename(false);
    let datei = a.platte("/home/web123/.ssh/authorized_keys");
    std::fs::create_dir_all(datei.parent().unwrap()).unwrap();
    std::fs::write(&datei, "ssh-ed25519 AAAAvorhanden alex@example.org
").unwrap();
    let m = a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!((m["anmeldung"].as_str(), m["schluesselEingetragen"].as_bool()), (Some("passwort"), Some(false)));
    assert!(m["schluesselFehler"].as_str().is_some_and(|t| t.contains("posix-rename")), "der Grund: {m}");
    assert_eq!(std::fs::read_to_string(&datei).unwrap(), "ssh-ed25519 AAAAvorhanden alex@example.org
");
    a.server.posix_rename(true);
    a.server.protokoll();
    a.server.verknuepfung("/home/web123/.ssh/authorized_keys", "/etc/ssh/authorized_keys");
    let m = a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert!(m["schluesselFehler"].as_str().is_some_and(|t| t.contains("Verknüpfung")), "der Grund: {m}");
    assert_eq!(std::fs::read_to_string(&datei).unwrap(), "ssh-ed25519 AAAAvorhanden alex@example.org
");
    assert!(!a.server.protokoll().iter().any(|s| s.contains("authorized_keys")));

    // Scheitert das Schreiben, verschwindet auch ein eben angelegtes .ssh/ wieder.
    a.server.keine_verknuepfungen();
    std::fs::remove_dir_all(a.platte("/home/web123/.ssh")).unwrap();
    a.server.schreibschutz("/home/web123/.ssh");
    let m = a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!((m["anmeldung"].as_str(), m["schluesselFehler"].is_string()), (Some("passwort"), true), "{m}");
    assert!(!a.platte("/home/web123/.ssh").exists(), "{:?}", a.server.protokoll());
}

#[tokio::test]
async fn ssh_bleibt_aus_dem_web_ordner() {
    // Ein Ordner mit .ssh ist ein Heimatordner, kein Web-Ordner: Die Suche übergeht ihn, wählen
    // lässt er sich nicht. Liegt der Startordner doch im Web-Ordner, trägt Publisher dort keinen
    // Schlüssel ein, sonst käme .ssh auf die Website und der Abgleich in die Quarantäne.
    let mut a = aufbau().await;
    std::fs::create_dir_all(a.platte("/home/web123/.ssh")).unwrap();
    a.angemeldet().await;
    let w = Webserver::starten(Einstellung { ordner: a.platte("/home/web123"), art: Art::Apache }, &[ADRESSE]).await;
    publisher::schaufenster::pruefung::testnetz_setzen(&a.s.z, w.netz());
    let f = a.ok("webspace_ordner_finden", json!({})).await;
    assert_eq!((f["webOrdner"].clone(), f["geprueft"].clone()), (Value::Null, json!([WEB])), "{f}");
    let r = a.befehl("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123", "quarantaene": true })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("webordner_heim")), "{}", r.text);
    assert!(a.platte("/home/web123/.ssh").is_dir() && a.platte(WEB).is_dir() && !a.platte("/home/publisher").exists());

    std::fs::remove_dir(a.platte("/home/web123/.ssh")).unwrap();
    a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123", "quarantaene": true })).await;
    a.server.heim_schluessel(true);
    let m = a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    assert_eq!((m["anmeldung"].as_str(), m["schluesselEingetragen"].as_bool()), (Some("passwort"), Some(false)), "{m}");
    assert!(m["schluesselFehler"].as_str().is_some_and(|t| t.contains("Web-Ordner")), "{m}");
    assert!(!a.platte("/home/web123/.ssh").exists());
}

#[tokio::test]
async fn den_web_ordner_findet_die_probe() {
    // Publisher legt eine Probedatei in die üblichen Ordner und ruft sie über die Adresse ab: Wo
    // sie erscheint, liegt der Web-Ordner. Gewählt wird er erst danach.
    let mut a = aufbau().await;
    std::fs::create_dir_all(a.platte("/home/web123/public_html")).unwrap();
    a.angemeldet().await;
    let w = Webserver::starten(Einstellung { ordner: a.platte(WEB), art: Art::Apache }, &[ADRESSE]).await;
    publisher::schaufenster::pruefung::testnetz_setzen(&a.s.z, w.netz());
    let f = a.ok("webspace_ordner_finden", json!({})).await;
    assert_eq!(f, json!({ "webOrdner": WEB, "https": true, "httpsGrund": null, "geprueft": ["/home/web123/public_html", WEB] }));
    assert!(sftp::dateien(&a.platte("/home/web123/public_html")).is_empty());
    assert!(!sftp::dateien(&a.platte(WEB)).iter().any(|d| d.contains("publisher-probe")));
    assert_eq!(a.ok("webspace_lesen", json!({})).await["webOrdner"], Value::Null, "noch nichts gewählt");

    // Nur über HTTP: gefunden, mit dem Grund.
    let ohne = Webserver::starten(Einstellung { ordner: a.platte(WEB), art: Art::Apache }, &["anders.test"]).await;
    publisher::schaufenster::pruefung::testnetz_setzen(&a.s.z, ohne.netz());
    let f = a.ok("webspace_ordner_finden", json!({})).await;
    assert_eq!((f["webOrdner"].as_str(), f["https"].as_bool(), f["httpsGrund"]["ergebnis"].as_str()), (Some(WEB), Some(false), Some("zertifikat")), "{f}");

    // Antwortet unter der Adresse gar kein Webserver, endet die Suche beim ersten Ordner.
    drop((w, ohne));
    let f = a.ok("webspace_ordner_finden", json!({})).await;
    assert_eq!((f["webOrdner"].clone(), f["geprueft"].clone()), (Value::Null, json!(["/home/web123/public_html"])), "{f}");
}

#[tokio::test]
async fn anderer_host_schluessel_und_neu_verbinden() {
    let mut a = aufbau().await;
    a.angemeldet().await;
    a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html", "quarantaene": true })).await;
    // Mit Passwort angemeldet, solange der Webspace keine Schlüssel annimmt: Es liegt im
    // Schlüsselbund.
    let mit_schluessel = a.ok("webspace_lesen", json!({})).await["sshSchluessel"].as_str().map(|z| russh::keys::PublicKey::from_openssh(z).unwrap());
    a.server.zugang(ServerZugang { benutzer: BENUTZER.into(), passwort: Some(PASSWORT.into()), schluessel: None });
    a.ok("webspace_anmelden", json!({ "art": "passwort", "passwort": PASSWORT })).await;
    a.server.zugang(ServerZugang { benutzer: BENUTZER.into(), passwort: Some(PASSWORT.into()), schluessel: mit_schluessel });
    assert_eq!(a.ok("webspace_lesen", json!({})).await["passwortGemerkt"], true);
    let alt = a.fingerabdruck();

    a.server.host_schluessel_wechseln();
    a.server.protokoll();
    let r = a.befehl("webspace_ordner", json!({})).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (424, Some("host_schluessel_anders")), "{}", r.text);
    let port = a.server.port;
    let r = a.befehl("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER })).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (424, Some("host_schluessel_anders")), "{}", r.text);
    assert_eq!(r.json["details"]["gemerkt"], alt);
    assert_eq!(r.json["details"]["gezeigt"], a.fingerabdruck());
    assert_eq!(a.ok("webspace_lesen", json!({})).await["hostSchluessel"]["fingerabdruck"], alt, "nichts geändert");
    assert!(a.server.protokoll().is_empty(), "nichts geschrieben");

    // „Neu verbinden“: der alte Schlüssel ist vergessen, der neue wird gezeigt. Mit dem alten
    // Schlüssel gehen Anmeldung und gemerktes Passwort.
    let v = a.ok("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER, "neu": true })).await;
    assert_eq!(v["hostSchluessel"]["fingerabdruck"], a.fingerabdruck());
    assert_eq!(v["anmeldungZurueckgesetzt"], true, "{v}");
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!((l["hostSchluessel"].clone(), l["gezeigt"]["fingerabdruck"].clone()), (Value::Null, json!(a.fingerabdruck())));
    assert_eq!((l["eingerichtet"].clone(), l["anmeldung"].clone(), l["angemeldet"].clone(), l["passwortGemerkt"].clone()), (json!(false), Value::Null, Value::Null, json!(false)), "{l:#}");
    let f = a.fingerabdruck();
    a.ok("webspace_host_bestaetigen", json!({ "fingerabdruck": f })).await;
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!((l["eingerichtet"].clone(), l["webOrdner"].clone()), (json!(false), json!("/home/web123/html")), "Ordner bleiben, die Anmeldung fehlt");
    // Bis zur neuen Anmeldung verbindet sich nichts, auch nicht im Hintergrund.
    let anmeldungen = a.server.anmeldungen();
    let r = a.befehl("webspace_ordner", json!({})).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("nicht_angemeldet")), "{}", r.text);
    publisher::betrieb::hintergrund_runde(&a.s.z).await.unwrap();
    assert_eq!(a.server.anmeldungen(), anmeldungen, "keine Anmeldung ohne den Betreiber");
    a.ok("webspace_anmelden", json!({ "art": "schluessel" })).await;
    assert_eq!(a.ok("webspace_lesen", json!({})).await["eingerichtet"], true);
    a.ok("webspace_ordner", json!({})).await;
    // Derselbe Schlüssel noch einmal mit „neu“: bekannt, die Anmeldung bleibt.
    let v = a.ok("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER, "neu": true })).await;
    assert_eq!((v["bekannt"].clone(), v["anmeldungZurueckgesetzt"].clone()), (json!(true), json!(false)));
    assert_eq!(a.ok("webspace_lesen", json!({})).await["eingerichtet"], true);

    // Ein anderes Konto beginnt die Einrichtung von vorn, aber nur ausdrücklich.
    let r = a.befehl("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": "anderer" })).await;
    assert_eq!((r.status, r.json["code"].as_str()), (StatusCode::CONFLICT, Some("webspace_anderer")), "{}", r.text);
    a.ok("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": "anderer", "neu": true })).await;
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!((l["benutzer"].clone(), l["webOrdner"].clone(), l["dateien"].clone()), (json!("anderer"), Value::Null, json!(0)));
    assert_eq!(l["sshSchluessel"], Value::Null, "ein anderes Konto bekommt einen neuen SSH-Schlüssel");
}

#[tokio::test]
async fn verschobene_wurzel_und_trennen() {
    let mut a = aufbau().await;
    a.angemeldet().await;
    a.ok("webspace_ordner_setzen", json!({ "webOrdner": "/home/web123/html", "quarantaene": true })).await;
    let (_, s) = publisher::schaufenster::webspace::verbinden_eingerichtet(&a.s.z).await.unwrap();
    s.schliessen().await;

    // Zeigt der Web-Ordner plötzlich woandershin, bricht jede Verbindung ab.
    std::fs::create_dir_all(a.platte("/anderswo")).unwrap();
    a.server.verknuepfung("/home/web123/html", "/anderswo");
    let f = publisher::schaufenster::webspace::verbinden_eingerichtet(&a.s.z).await.err().unwrap();
    assert_eq!(f.code, "wurzel_verschoben", "{f}");
    a.server.keine_verknuepfungen();

    let t = a.ok("webspace_trennen", json!({})).await;
    assert_eq!(t["getrennt"], true);
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!((l["eingerichtet"].clone(), l["host"].clone(), l["dateien"].clone()), (json!(false), Value::Null, json!(0)));
    assert_eq!((l["sshSchluessel"].clone(), l["passwortGemerkt"].clone()), (Value::Null, json!(false)), "Schlüssel und Passwort verlassen den Schlüsselbund");
    assert!(a.platte("/home/web123/publisher/.publisher-website").exists(), "auf dem Webspace bleibt alles liegen");
}
