//! Einrichten, Hochladen, Briefkasten und Selbstprüfung gegen einen echten Apache mit OpenSSH
//! (docs/UMBAU.md › 12.3, Abnahme: „Selbstprüfung gegen den Apache-Container“).
//!
//! Läuft nur mit `PUBLISHER_APACHE_PROBE=<ordner>`: der Ordner, den der Container
//! `werkzeuge/webspace-probe/` als `/probe-aussen` eingebunden hat (Wurzelzertifikat der Test-CA,
//! Fingerabdruck des Host-Schlüssels, Einrichtung, `authorized_keys`). Die CI startet den Container
//! nacheinander in drei Einrichtungen und diesen Test je einmal (Job „Selbstprüfung gegen Apache“):
//!
//! - `normal`: alles grün. Nur der Briefkasten ist gelb, weil Docker die Anfragen über sein eigenes
//!   Netz weiterreicht und der Briefkasten deshalb keine öffentliche Absenderadresse sieht; genau das
//!   soll er melden.
//! - `ohne_htaccess` (`AllowOverride None`): keine Köpfe und keine Weiterleitung (gelb), Skripte im
//!   Web-Ordner laufen (rot); was Apache selbst verbirgt (`.ht*`), bleibt verborgen.
//! - `ohne_php`: Der Briefkasten antwortet mit seinem Quelltext; die Probe scheitert mit `kein_php`,
//!   die Werkstatt nimmt `briefkasten.php` wieder heraus, und die Selbstprüfung nennt es rot.
//!
//! In jeder Einrichtung bekommt ein Besucher unter `/briefkasten.php` nie den Quelltext: mit PHP die
//! Absage auf `GET` (405), ohne PHP ist die Datei fort, und `.htaccess` sperrt den Namen (403).
//!
//! In der Einrichtung `normal` folgt die Angriffsübung des Abgleichs (docs/UMBAU.md › 12.4,
//! Abnahme; [`abgleich_ueben`]): Über eine zweite SFTP-Anmeldung (ein eigener Schlüssel des Tests)
//! verändert sie eine Seite bei gleicher Größe, legt `shell.php` ab, löscht eine Seite und fälscht
//! `stand.json`. Eine Verknüpfung nach außen legt der Webspace selbst an (`/probe-aussen/verknuepfen`,
//! `start.sh`), weil die Werkstatt keine anlegen kann. Danach lässt sie Apache etwas in die
//! Startseite schieben, ohne eine Datei zu ändern (`/probe-aussen/einschleusen`, `probe.conf`).
//!
//! Zuletzt der Wartungsmodus ([`wartung_ueben`], docs/SICHERHEIT.md › 6.7): 503 mit dem Hinweis, die
//! Rechtsseiten erreichbar, Selbstprüfung und Abgleich ohne neuen Befund.

use crate::gemeinsam::{eingerichtet, Browser, Testserver};
use publisher::schaufenster::pruefung::{self, Abruf, Netz, Testnetz};
use publisher::schaufenster::verbindung::{self, Anmeldung, Art, Zugang};
use serde_json::{json, Value};
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};

const SFTP_PORT: u16 = 2222;

fn stufen(p: &Value) -> Vec<(String, String)> {
    p["punkte"].as_array().unwrap().iter().map(|x| (x["name"].as_str().unwrap().to_string(), x["stufe"].as_str().unwrap().to_string())).collect()
}

fn stufe<'a>(punkte: &'a [(String, String)], name: &str) -> &'a str { punkte.iter().find(|(n, _)| n == name).map(|(_, s)| s.as_str()).unwrap_or_else(|| panic!("{name} fehlt: {punkte:?}")) }

#[tokio::test]
async fn einrichten_hochladen_und_selbstpruefung() {
    let Some(ordner) = std::env::var_os("PUBLISHER_APACHE_PROBE").map(PathBuf::from) else {
        eprintln!("PUBLISHER_APACHE_PROBE fehlt: Der Test gegen Apache läuft nur mit dem Container (werkzeuge/webspace-probe/).");
        return;
    };
    let lesen = |n: &str| std::fs::read_to_string(ordner.join(n)).unwrap_or_else(|e| panic!("{n}: {e}")).trim().to_string();
    let modus = lesen("modus");
    let fingerabdruck = lesen("fingerabdruck");
    let ca_der = std::fs::read(ordner.join("ca.der")).unwrap();

    let (s, mut b) = eingerichtet("Apache", "Probe").await;
    pruefung::testnetz_setzen(&s.z, Testnetz { ca_der, ip: IpAddr::V4(Ipv4Addr::LOCALHOST), https_port: 443, http_port: 80 });
    s.seite_anlegen(&mut b, json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": { "titel": "Schreib uns" } }] })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;

    // Einrichten wie in der Oberfläche: Fingerabdruck vergleichen, Schlüssel beim „Hoster“ eintragen.
    let v = s.ok(&mut b, "webspace_verbinden", json!({ "host": "127.0.0.1", "port": SFTP_PORT, "benutzer": "web" })).await;
    assert_eq!(v["hostSchluessel"]["fingerabdruck"], fingerabdruck.as_str(), "{v}");
    s.ok(&mut b, "webspace_host_bestaetigen", json!({ "fingerabdruck": fingerabdruck })).await;
    let zeile = s.ok(&mut b, "webspace_ssh_schluessel", json!({})).await["oeffentlich"].as_str().unwrap().to_string();
    let r = s.befehl(&mut b, "webspace_anmelden", json!({ "art": "schluessel" })).await;
    assert_eq!(r.json["code"], "anmeldung_abgelehnt", "ohne Eintrag beim Hoster: {}", r.text);
    // Dazu ein eigener Schlüssel des Tests: Mit ihm spielt er in der Übung den Angreifer.
    let angreifer = verbindung::ssh_schluessel_erzeugen();
    let angreifer_zeile = verbindung::ssh_oeffentlich(&verbindung::ssh_schluessel(&angreifer).unwrap());
    std::fs::write(ordner.join("authorized_keys"), format!("{zeile}\n{angreifer_zeile}\n")).unwrap();
    s.ok(&mut b, "webspace_anmelden", json!({ "art": "schluessel" })).await;
    let r = s.befehl(&mut b, "webspace_ordner_setzen", json!({ "webOrdner": "/home/web/html" })).await;
    assert_eq!(r.json["code"], "webordner_belegt", "{}", r.text);
    assert_eq!(r.json["details"]["eintraege"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect::<Vec<_>>(), ["index.php"], "{}", r.text);
    s.ok(&mut b, "webspace_ordner_setzen", json!({ "webOrdner": "/home/web/html", "quarantaene": true })).await;
    let a = s.ok(&mut b, "webspace_adresse_pruefen", json!({})).await;
    assert_eq!(a["https"], true, "HTTPS mit der Test-CA: {a}");

    // Hochladen; mit briefkasten.php folgt die Probe im selben Lauf.
    s.ok(&mut b, "webspace_hochladen", json!({ "warten": true })).await;
    let u = s.ok(&mut b, "webspace_lesen", json!({})).await["letzteUebertragung"].clone();
    assert!(u["fehler"].is_null() && u["hochgeladen"].as_i64().unwrap_or(0) > 0, "{u}");
    let bk = s.ok(&mut b, "briefkasten_lesen", json!({})).await;
    let p = s.ok(&mut b, "webspace_pruefen", json!({})).await;
    let punkte = stufen(&p);
    let briefkasten = match Netz::neu(&s.z, "beispiel.example.org").unwrap().holen(true, "/briefkasten.php").await {
        Abruf::Antwort { status, koerper, .. } => {
            assert!(!koerper.windows(5).any(|w| w == b"<?php"), "{modus}: Quelltext ausgeliefert");
            status
        }
        a => panic!("{modus}: /briefkasten.php antwortet nicht: {a:?}"),
    };
    assert_eq!(briefkasten, if modus == "ohne_php" { 403 } else { 405 }, "{modus}: GET /briefkasten.php");
    eprintln!("Einrichtung {modus}: {punkte:?}\nBriefkasten: {}", bk["probe"]);
    match modus.as_str() {
        "normal" => {
            assert!(bk["bereit"].is_string() && bk["probe"]["ausgang"] == "bestanden", "{bk:#}");
            assert_eq!(bk["probe"]["absenderOeffentlich"], false, "Docker reicht weiter: {bk:#}");
            for (name, s) in &punkte {
                let erwartet = if name == "briefkasten" { "gelb" } else { "gruen" };
                assert_eq!(s, erwartet, "{name}: {p:#}");
            }
            for name in ["startseite", "weiterleitung", "koepfe", "verborgen", "skripte", "wordpress", "autor", "briefkasten"] {
                stufe(&punkte, name);
            }
            assert_eq!(p["stufe"], "gelb", "{p:#}");
            abgleich_ueben(&s, &mut b, &ordner, angreifer).await;
            wartung_ueben(&s, &mut b).await;
        }
        "ohne_htaccess" => {
            assert_eq!(p["stufe"], "rot", "{p:#}");
            assert_eq!(stufe(&punkte, "startseite"), "gruen", "{p:#}");
            assert_eq!(stufe(&punkte, "weiterleitung"), "gelb", "{p:#}");
            assert_eq!(stufe(&punkte, "koepfe"), "gelb", "{p:#}");
            assert_eq!(stufe(&punkte, "skripte"), "rot", "PHP läuft im Web-Ordner: {p:#}");
            assert_eq!(stufe(&punkte, "verborgen"), "gruen", "Apache verbirgt .ht* selbst, publisher/ liegt daneben: {p:#}");
            assert_eq!(stufe(&punkte, "wordpress"), "gruen", "{p:#}");
        }
        "ohne_php" => {
            assert_eq!((bk["probe"]["ausgang"].as_str(), bk["probe"]["grund"].as_str()), (Some("gescheitert"), Some("kein_php")), "{bk:#}");
            assert!(bk["bereit"].is_null(), "{bk:#}");
            assert_eq!(stufe(&punkte, "briefkasten"), "rot", "{p:#}");
            assert_eq!(stufe(&punkte, "startseite"), "gruen", "{p:#}");
            assert_eq!(stufe(&punkte, "koepfe"), "gruen", "{p:#}");
            assert_eq!(stufe(&punkte, "skripte"), "gruen", "{p:#}");
        }
        m => panic!("unbekannte Einrichtung {m}"),
    }
}

fn zahl(v: &Value, feld: &str) -> i64 { v[feld].as_i64().unwrap_or_else(|| panic!("{feld} fehlt: {v:#}")) }

fn saetze(v: &Value) -> String { v["meldungen"].as_array().unwrap().iter().map(|m| m.as_str().unwrap()).collect::<Vec<_>>().join(" ") }

async fn abgleichen(s: &Testserver, b: &mut Browser) -> Value { s.ok(b, "abgleich_starten", json!({ "warten": true })).await }

/// Die Angriffsübung des Abgleichs gegen Apache und OpenSSH (wie `abgleich::erkennt_alles_fremdes_
/// in_die_quarantaene_der_rest_repariert` gegen den SFTP-Server der Tests): Alles wird erkannt,
/// Fremdes liegt unverändert in der Quarantäne, der Rest ist repariert; was der Webserver selbst
/// einschiebt, ist rot und bleibt unrepariert.
async fn abgleich_ueben(s: &Testserver, b: &mut Browser, ordner: &Path, angreifer: zeroize::Zeroizing<Vec<u8>>) {
    // Nach dem Hochladen glich die Werkstatt von selbst ab: grün.
    let l = s.ok(b, "abgleich_lesen", json!({})).await;
    assert_eq!((l["letzter"]["anlass"].as_str(), l["letzter"]["stufe"].as_str()), (Some("hochladen"), Some("gruen")), "{l:#}");
    let w = s.ok(b, "webspace_lesen", json!({})).await;
    let web = w["webOrdner"].as_str().unwrap_or_else(|| panic!("webOrdner: {w:#}")).to_string();
    let publisher = w["publisherOrdner"].as_str().unwrap_or_else(|| panic!("publisherOrdner: {w:#}")).to_string();

    let ziel = verbindung::Ziel::neu("127.0.0.1", SFTP_PORT).unwrap();
    let host = verbindung::host_schluessel(&ziel).await.unwrap();
    let sftp = verbindung::verbinden(&Zugang { ziel, benutzer: "web".into(), host_schluessel: host.openssh, anmeldung: Anmeldung::Schluessel(angreifer) }).await.unwrap();
    sftp.wurzel_pruefen(&web).await.unwrap();
    sftp.wurzel_pruefen(&publisher).await.unwrap();

    // Eine Seite bei gleicher Größe verändert, ein Skript abgelegt, eine Seite gelöscht, stand.json
    // gefälscht.
    let index = sftp.lesen(&web, "index.html", 1 << 20).await.unwrap();
    let stelle = index.windows(7).rposition(|x| x == b"</html>").expect("</html>");
    let mut boese = index.clone();
    boese[stelle..stelle + 7].copy_from_slice(b"</HTML>");
    sftp.schreiben_bytes(&web, "index.html", &boese, 0o755).await.unwrap();
    let shell = b"<?php system($_GET['c']);";
    sftp.schreiben_bytes(&web, "shell.php", shell, 0o755).await.unwrap();
    assert!(sftp.loeschen(&web, "schreiben/index.html").await.unwrap(), "schreiben/index.html fehlte schon");
    let stand = sftp.lesen(&publisher, "stand.json", 4 << 20).await.unwrap();
    let gefaelscht = String::from_utf8(stand.clone()).unwrap().replacen("\"index.html\"", "\"Index.html\"", 1);
    assert_ne!(gefaelscht.as_bytes(), &stand[..]);
    sftp.schreiben_bytes(&publisher, "stand.json", gefaelscht.as_bytes(), 0o700).await.unwrap();
    // Eine Verknüpfung nach außen, `verweis` → /home/web/draussen (ein Ordner von `web` mit einer
    // Datei, die bleiben muss). Über SFTP kann die Werkstatt keine anlegen; der Webspace legt sie
    // selbst an (start.sh).
    let draussen = "/home/web/draussen/bleibt.txt";
    std::fs::write(ordner.join("verknuepfen"), "1").unwrap();
    let mut verknuepft = false;
    for _ in 0..50 {
        if sftp.art(&format!("{web}/verweis")).await.unwrap().is_some_and(|(art, _)| art == Art::Verknuepfung) {
            verknuepft = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    assert!(verknuepft, "Der Webspace legt keine Verknüpfung an (start.sh)");
    assert_eq!(sftp.art(draussen).await.unwrap().map(|(art, _)| art), Some(Art::Datei));

    let r = abgleichen(s, b).await;
    eprintln!("Abgleich nach dem Angriff: {r:#}");
    assert_eq!((r["anlass"].as_str(), r["stufe"].as_str()), (Some("knopf"), Some("rot")), "{r:#}");
    assert_eq!((zahl(&r, "fremd"), zahl(&r, "fehlend"), zahl(&r, "veraendert")), (2, 1, 2), "shell.php und verweis; schreiben/index.html; index.html und stand.json: {r:#}");
    assert_eq!((zahl(&r, "repariert"), zahl(&r, "offen")), (5, 0), "{r:#}");
    let t = saetze(&r);
    for erwartet in ["shell.php", "verweis", "keine gültige Unterschrift", "schreiben/index.html", "index.html"] {
        assert!(t.contains(erwartet), "{erwartet}: {t}");
    }
    assert_eq!(sftp.lesen(&web, "index.html", 1 << 20).await.unwrap(), index, "index.html repariert");
    assert!(sftp.lesen(&web, "schreiben/index.html", 1 << 20).await.is_ok(), "schreiben/index.html wieder da");
    assert_eq!(sftp.lesen(&publisher, "stand.json", 4 << 20).await.unwrap(), stand, "stand.json repariert");
    assert!(sftp.lesen(&web, "shell.php", 1024).await.is_err(), "shell.php nicht mehr im Web-Ordner");
    let q = r["quarantaene"].as_str().unwrap_or_else(|| panic!("quarantaene: {r:#}")).to_string();
    assert!(q.starts_with("quarantaene/abgleich-"), "{q}");
    assert_eq!(sftp.lesen(&publisher, &format!("{q}/shell.php"), 1024).await.unwrap(), shell, "unverändert in der Quarantäne");
    assert_eq!(sftp.art(&format!("{web}/verweis")).await.unwrap(), None, "verweis nicht mehr im Web-Ordner");
    assert_eq!(sftp.art(&format!("{publisher}/{q}/verweis")).await.unwrap().map(|(art, _)| art), Some(Art::Verknuepfung), "als Verknüpfung in der Quarantäne");
    assert_eq!(sftp.art(draussen).await.unwrap().map(|(art, _)| art), Some(Art::Datei), "der Verknüpfung folgt der Abgleich nicht");
    let netz = Netz::neu(&s.z, "beispiel.example.org").unwrap();
    match netz.holen(true, "/shell.php").await {
        // Fort (404) oder, weil `.htaccess` Skripte im Web-Ordner verweigert, schon vorher gesperrt.
        Abruf::Antwort { status, koerper, .. } => assert!(matches!(status, 403 | 404) && !koerper.windows(5).any(|w| w == b"<?php"), "/shell.php: {status}"),
        a => panic!("/shell.php: {a:?}"),
    }
    let r = abgleichen(s, b).await;
    assert_eq!(r["stufe"], "gruen", "noch einmal: alles stimmt: {r:#}");
    // Die Quarantäne löschen: Der Verknüpfung darin folgt die Werkstatt nicht.
    let name = q.trim_start_matches("quarantaene/");
    let weg = s.ok(b, "quarantaene_loeschen", json!({ "name": name })).await;
    eprintln!("Quarantäne gelöscht: {weg:#}");
    assert_eq!(weg["name"], name, "{weg:#}");
    assert_eq!(sftp.art(&format!("{publisher}/{q}")).await.unwrap(), None, "die Quarantäne ist fort");
    assert_eq!(sftp.art(draussen).await.unwrap().map(|(art, _)| art), Some(Art::Datei), "draußen bleibt alles");

    // Apache schiebt etwas in die Startseite; die Dateien auf dem Webspace bleiben, wie sie sind.
    let schalter = ordner.join("einschleusen");
    std::fs::write(&schalter, "1").unwrap();
    let mut eingeschleust = false;
    for _ in 0..50 {
        if let Abruf::Antwort { koerper, .. } = netz.holen(true, "/").await {
            if koerper.windows(15).any(|w| w == b"boese.example/x") {
                eingeschleust = true;
                break;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    assert!(eingeschleust, "Apache schiebt nichts ein (probe.conf, mod_substitute)");
    let r = abgleichen(s, b).await;
    eprintln!("Abgleich mit Einschleusen: {r:#}");
    assert_eq!(r["stufe"], "rot", "{r:#}");
    assert!(zahl(&r, "anders") >= 1, "{r:#}");
    assert_eq!((zahl(&r, "veraendert"), zahl(&r, "fremd"), zahl(&r, "repariert"), zahl(&r, "offen")), (0, 0, 0, 0), "nichts zu reparieren: {r:#}");
    let t = saetze(&r);
    assert!(t.contains("liefert eine Datei anders aus") && t.contains("Hoster"), "{t}");
    assert_eq!(sftp.lesen(&web, "index.html", 1 << 20).await.unwrap(), index, "die Datei bleibt, wie sie ist");
    std::fs::remove_file(&schalter).unwrap();
    let mut gruen = Value::Null;
    for _ in 0..10 {
        gruen = abgleichen(s, b).await;
        if gruen["stufe"] == "gruen" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    assert_eq!(gruen["stufe"], "gruen", "ohne Einschleusen wieder grün: {gruen:#}");
    sftp.schliessen().await;
}

/// Der Wartungsmodus gegen Apache: Hinweis mit 503 unter jeder gesperrten Adresse, die Rechtsseite
/// und ihre Dateien mit 200, was verborgen ist, bleibt verborgen; ausgeschaltet ist alles zurück.
async fn wartung_ueben(s: &Testserver, b: &mut Browser) {
    s.ok(b, "website_angaben_setzen", json!({ "name": "Alex Beispiel", "anschrift": "Beispielweg 1\n12345 Beispielstadt", "email": "alex@example.org" })).await;
    s.ok(b, "website_rechtsseite_anlegen", json!({ "art": "impressum" })).await;
    s.ok(b, "website_veroeffentlichen", json!({})).await;
    s.ok(b, "website_optionen_setzen", json!({ "wartung": true, "wartungText": "Wir bauen um." })).await;
    s.ok(b, "webspace_hochladen", json!({ "warten": true })).await;
    let u = s.ok(b, "webspace_lesen", json!({})).await["letzteUebertragung"].clone();
    assert!(u["fehler"].is_null(), "{u:#}");

    let netz = Netz::neu(&s.z, "beispiel.example.org").unwrap();
    let holen = async |pfad: &str| match netz.holen(true, pfad).await {
        Abruf::Antwort { status, koerper, .. } => (status, String::from_utf8_lossy(&koerper).into_owned()),
        a => panic!("{pfad}: {a:?}"),
    };
    for pfad in ["/", "/index.html", "/schreiben/", "/gibt-es-nicht", "/404.html", "/feed.xml", "/?author=1"] {
        let (status, h) = holen(pfad).await;
        assert!(status == 503 && h.contains("Wir bauen um."), "{pfad}: {status}\n{h}");
    }
    let (status, h) = holen("/impressum/").await;
    assert!(status == 200 && h.contains("Beispielweg 1"), "/impressum/: {status}");
    let theme = h.split("href=\"/theme/").nth(1).and_then(|r| r.split('"').next()).expect("ein Stil").to_string();
    assert_eq!(holen(&format!("/theme/{theme}")).await.0, 200, "/theme/{theme}");
    assert_eq!(holen("/robots.txt").await.0, 200);
    assert_eq!(holen("/briefkasten.php").await.0, 405, "der Briefkasten bleibt");
    for pfad in ["/.htaccess", "/.publisher/x", "/impressum/fehlt"] {
        let (status, _) = holen(pfad).await;
        assert!(matches!(status, 403 | 404), "{pfad}: {status}");
    }

    // Selbstprüfung und Abgleich kennen den Modus.
    let p = s.ok(b, "webspace_pruefen", json!({})).await;
    for (name, s) in stufen(&p) {
        assert_eq!(s, if name == "briefkasten" { "gelb" } else { "gruen" }, "{name}: {p:#}");
    }
    let r = abgleichen(s, b).await;
    assert_eq!(r["stufe"], "gruen", "{r:#}");

    s.ok(b, "website_optionen_setzen", json!({ "wartung": false })).await;
    s.ok(b, "webspace_hochladen", json!({ "warten": true })).await;
    let (status, h) = holen("/").await;
    assert!(status == 200 && !h.contains("Wir bauen um."), "wieder da: {status}");
    assert_eq!(holen("/schreiben/").await.0, 200);
    assert_eq!(abgleichen(s, b).await["stufe"], "gruen");
}
