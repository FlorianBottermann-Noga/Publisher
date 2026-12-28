//! Der Briefkasten im Bau (docs/UMBAU.md › 12.3 „Briefkasten im Bau“, docs/SICHERHEIT.md › 7):
//! `briefkasten.php` mit den Werten der Website, die Ausnahme in `.htaccess`, das Formular erst
//! nach einer gelungenen Probe und `briefkasten.js` nur auf Seiten mit Formular.
//!
//! Wo PHP auf dem Rechner ist, prüft PHP selbst die gefüllte Vorlage (`php -l` und die Werte).
//! Mit `PUBLISHER_PHP_PFLICHT=1` (CI) fehlt PHP nicht still.

use crate::gemeinsam::statisch;
use crate::gemeinsam::webspace::{aufbau, Aufbau, WEB};
use publisher::schaufenster::briefkasten;
use publisher::statik;
use serde_json::{json, Value};
use std::path::PathBuf;

async fn mit_formular(a: &mut Aufbau) {
    a.seite_anlegen(json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": { "titel": "Schreib uns" } }] })).await;
    a.seite_anlegen(json!({ "titel": "Werkstatt", "slug": "werkstatt", "bloecke": [{ "id": "w1", "art": "text", "daten": { "titel": "Werkstatt", "text": "Bretter." } }] })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
}

fn ausgabe(a: &Aufbau) -> PathBuf {
    let o = a.s.z.konfig.daten.join(statik::AUSGABE);
    let ordner = statik::zeiger(&o, statik::AKTUELL).expect("eine Ausgabe");
    o.join(ordner).join("web")
}

fn lesen(a: &Aufbau, pfad: &str) -> Option<String> { std::fs::read_to_string(ausgabe(a).join(pfad)).ok() }

/// Der Abschnitt `<werte>` als PHP ausgewertet (oder `None` ohne PHP).
fn php_werte(php: &str) -> Option<Value> {
    let Ok(v) = std::process::Command::new("php").arg("--version").output() else {
        assert!(std::env::var_os("PUBLISHER_PHP_PFLICHT").is_none(), "PHP fehlt");
        eprintln!("PHP fehlt: Die gefüllte Vorlage prüft nur Rust.");
        return None;
    };
    assert!(v.status.success());
    let ordner = tempfile::tempdir().unwrap();
    let datei = ordner.path().join("briefkasten.php");
    std::fs::write(&datei, php).unwrap();
    let l = std::process::Command::new("php").arg("-l").arg(&datei).output().unwrap();
    assert!(l.status.success(), "php -l: {}", String::from_utf8_lossy(&l.stdout));
    let anfang = php.find("// <werte>").unwrap();
    let ende = php.find("// </werte>").unwrap();
    let pruefen = format!(
        "<?php\n{}\necho json_encode([FASSUNG, OEFFENTLICHER_SCHLUESSEL, ABLAGE, HERKUENFTE, SCHWIERIGKEIT, BETREFF_FELD, EINWILLIGUNG, BENACHRICHTIGUNG, BENACHRICHTIGUNG_BETREFF, BENACHRICHTIGUNG_TEXT, PROBE_SCHLUESSEL], JSON_UNESCAPED_UNICODE);\n",
        &php[anfang..ende]
    );
    let p = ordner.path().join("werte.php");
    std::fs::write(&p, pruefen).unwrap();
    let aus = std::process::Command::new("php").arg(&p).output().unwrap();
    assert!(aus.status.success(), "{}", String::from_utf8_lossy(&aus.stderr));
    Some(serde_json::from_slice(&aus.stdout).unwrap())
}

#[tokio::test]
async fn briefkasten_erst_mit_webspace_und_formular_erst_nach_der_probe() {
    let mut a = aufbau().await;
    mit_formular(&mut a).await;
    // Ohne Webspace: kein Briefkasten, das Formular ein Hinweis.
    assert!(lesen(&a, "briefkasten.php").is_none());
    let seite = lesen(&a, "schreiben/index.html").unwrap();
    assert!(seite.contains("class=\"kontaktformular-hinweis\"") && !seite.contains("<form"), "{seite}");
    assert!(!lesen(&a, ".htaccess").unwrap().contains("briefkasten"));

    // Mit Web-Ordner: briefkasten.php mit den Werten dieser Website, die Ausnahme in .htaccess.
    a.eingerichtet().await;
    let php = lesen(&a, "briefkasten.php").expect("briefkasten.php");
    let (nummer, oeffentlich) = briefkasten::schluessel(&a.s.z).await.unwrap();
    assert_eq!(nummer, 1);
    assert!(php.contains(&format!("const OEFFENTLICHER_SCHLUESSEL = '{}';", hex::encode(oeffentlich))));
    // Der Schlüssel für die Unterschrift der Probe kommt aus dem privaten Schlüssel; er selbst steht
    // nirgends.
    let geheim = briefkasten::privat(&a.s.z, nummer).await.unwrap().unwrap();
    let probe_schluessel = hex::encode(briefkasten::probe_signierer(&geheim).verifying_key().to_bytes());
    assert!(php.contains(&format!("const PROBE_SCHLUESSEL = '{probe_schluessel}';")));
    assert!(!php.contains(&hex::encode(geheim.to_bytes())) && !php.contains(&hex::encode(briefkasten::probe_signierer(&geheim).to_bytes())));
    assert!(php.contains("const ABLAGE = '../publisher';"));
    assert!(php.contains("const HERKUENFTE = ['https://beispiel.example.org'];"), "nur über HTTPS");
    let h = lesen(&a, ".htaccess").unwrap();
    assert!(h.contains("<Files \"briefkasten.php\">") && h.contains("RewriteRule ^.+/briefkasten\\.php$ - [F,NC]"), "{h}");
    let seite = lesen(&a, "schreiben/index.html").unwrap();
    assert!(seite.contains("class=\"kontaktformular-hinweis\"") && !seite.contains("briefkasten-"), "noch keine Probe: {seite}");
    assert!(!statisch::dateien(&ausgabe(&a)).keys().any(|p| p.starts_with("theme/briefkasten-")));
    if let Some(w) = php_werte(&php) {
        assert_eq!(w[1], hex::encode(oeffentlich));
        assert_eq!(w[2], "../publisher");
        assert_eq!(w[3], json!(["https://beispiel.example.org"]));
        assert_eq!((w[4].as_i64(), w[5].as_bool(), w[6].as_bool()), (Some(18), Some(true), Some(false)));
        assert_eq!(w[10], probe_schluessel);
    }

    // Vor der ersten gelungenen Probe steht keine Adresse für Benachrichtigungen darin: Liefert der
    // Server PHP als Text aus, läse sie sonst jeder (Datenschutz, D3).
    a.ok("website_kontaktformular_setzen", json!({ "empfaenger": "redaktion@example.org" })).await;
    let ohne = lesen(&a, "briefkasten.php").unwrap();
    assert!(ohne.contains("const BENACHRICHTIGUNG = '';") && !ohne.contains("redaktion@"), "{ohne}");

    // Nach einer gelungenen Probe: das Formular mit Skript, das Skript nur auf dieser Seite.
    sqlx::query("UPDATE webspace SET briefkasten_bereit = '2026-12-05T12:00:00.000000Z', briefkasten_sha256 = '0000000000000000000000000000000000000000000000000000000000000000'").execute(&a.s.z.db).await.unwrap();
    statik::nachziehen(&a.s.z).await;
    let lage = statik::lage(&a.s.z).await.unwrap();
    assert!(!lage.veraltet && lage.fehler.is_none(), "{lage:?}");
    let seite = lesen(&a, "schreiben/index.html").unwrap();
    let skript = statisch::dateien(&ausgabe(&a)).into_keys().find(|p| p.starts_with("theme/briefkasten-")).expect("briefkasten.js");
    assert_eq!(std::fs::read(ausgabe(&a).join(&skript)).unwrap(), briefkasten::SKRIPT);
    assert!(seite.contains(&format!("<script src=\"/{skript}\" defer></script>")), "{seite}");
    assert!(!lesen(&a, "werkstatt/index.html").unwrap().contains("briefkasten-"), "nur Seiten mit Formular");
    let form = &seite[seite.find("<form").unwrap()..];
    let form = &form[..form.find('>').unwrap()];
    for teil in ["class=\"kontaktformular-form\"", "method=\"post\" action=\"/briefkasten.php\"", " hidden ", "data-briefkasten=\"/briefkasten.php\"", "data-schwierigkeit=\"18\"", "data-seite=\"/schreiben/\"", "data-sprache=\"de\"", "data-baustein=\"kf1\""] {
        assert!(form.contains(teil), "{teil}: {form}");
    }
    let texte = form.split("data-texte=\"").nth(1).unwrap().split('"').next().unwrap().replace("&quot;", "\"").replace("&amp;", "&");
    let texte: Value = serde_json::from_str(&texte).unwrap();
    for k in ["vorbereiten", "senden", "netz", "bremse", "nicht_moeglich", "fehler_titel", "erfolg", "weiter", "unbekannt", "zu_lang", "email_fehlt", "email_format", "nachricht_fehlt"] {
        assert!(texte[k].as_str().is_some_and(|t| !t.is_empty()), "{k}: {texte}");
    }
    assert!(seite.contains("<p class=\"kontaktformular-ohne-skript\">Für das Formular braucht es JavaScript.</p>"), "ohne Impressum nur der Satz: {seite}");
    assert!(seite.contains("name=\"website\"") && seite.contains("name=\"betreff\"") && !seite.contains("name=\"formular\""));
    assert!(!seite.contains("kontaktformular-hinweis"));

    // Die Adresse für die Benachrichtigung wirkt sofort; Betreff-Feld und Einwilligung sind seit
    // Etappe 4a fest (immer ein Betreff, keine Einwilligung).
    a.ok("website_kontaktformular_setzen", json!({ "empfaenger": "redaktion@example.org" })).await;
    let php = lesen(&a, "briefkasten.php").unwrap();
    assert!(php.contains("const BETREFF_FELD = true;\nconst EINWILLIGUNG = false;\nconst BENACHRICHTIGUNG = 'redaktion@example.org';"), "{php}");
    let seite = lesen(&a, "schreiben/index.html").unwrap();
    assert!(seite.contains("name=\"betreff\"") && !seite.contains("einwilligung"));
    let w = a.ok("website_veroeffentlichung", json!({})).await;
    assert!(w["aenderungen"].as_array().unwrap().is_empty(), "{w}");
    assert!(!statik::lage(&a.s.z).await.unwrap().veraltet);

    // Hochladen: briefkasten.php geht kurz vor .htaccess hinaus. Danach läuft die Probe gegen den
    // Webspace; sie braucht PHP. Ohne PHP scheitert sie, das Formular geht zurück, und hinaus geht
    // ein Briefkasten ohne Adresse (wie vor der ersten Probe).
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let oben = std::fs::read_to_string(a.platte(WEB).join("briefkasten.php")).unwrap();
    if crate::gemeinsam::http::php_da() {
        assert_eq!(oben, php);
    } else {
        assert!(oben.contains("const BENACHRICHTIGUNG = '';") && !oben.contains("redaktion@"), "{oben}");
        assert_eq!(Some(oben), lesen(&a, "briefkasten.php"), "oben liegt die neue Ausgabe");
    }
}

#[tokio::test]
async fn werte_die_php_liest() {
    let mut a = aufbau().await;
    a.ok("website_grunddaten_setzen", json!({ "adresse": "www.o-brien.example" })).await;
    mit_formular(&mut a).await;
    a.ok("website_kontaktformular_setzen", json!({ "empfaenger": "o.brien@example.org" })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.eingerichtet().await;
    // Die Adresse kommt erst nach einer gelungenen Probe hinein.
    assert!(lesen(&a, "briefkasten.php").unwrap().contains("const BENACHRICHTIGUNG = '';"));
    sqlx::query("UPDATE webspace SET briefkasten_bereit = '2026-12-05T12:00:00.000000Z', briefkasten_sha256 = '0000000000000000000000000000000000000000000000000000000000000000'").execute(&a.s.z.db).await.unwrap();
    statik::nachziehen(&a.s.z).await;
    let php = lesen(&a, "briefkasten.php").unwrap();
    assert!(php.contains("const HERKUENFTE = ['https://www.o-brien.example'];"));
    if let Some(w) = php_werte(&php) {
        assert_eq!(w[8], "Neue Nachricht über das Kontaktformular", "PHP liest denselben Betreff");
        assert_eq!(w[7], "o.brien@example.org");
        assert_eq!(w[0], env!("CARGO_PKG_VERSION"));
        assert!(w[9].as_str().unwrap().contains("Hol ihn in Publisher ab"));
    }
}
