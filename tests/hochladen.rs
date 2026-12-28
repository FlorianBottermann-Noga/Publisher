//! Hochladen auf den Webspace (docs/UMBAU.md › 12.3, „Hochladen“; docs/SICHERHEIT.md › 8) gegen
//! den SFTP-Server im Test: Reihenfolge, nur Geändertes, Löschen nur von Eigenem, Fortsetzen nach
//! einem Abbruch, keine Verknüpfungen, Passwort für die ganze Website, Prüfsummen.

use crate::gemeinsam::http::{Art, Einstellung, Webserver};
use crate::gemeinsam::sftp;
use crate::gemeinsam::statisch;
use crate::gemeinsam::webspace::{aufbau, Aufbau, ADRESSE, WEB};
use publisher::schaufenster::pruefung;
use publisher::statik;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

const PUBLISHER: &str = "/home/web123/publisher";

async fn seite(a: &mut Aufbau, titel: &str, slug: &str, text: &str) -> Value {
    a.seite_anlegen(json!({ "titel": titel, "slug": slug, "bloecke": [{ "id": format!("{slug}-1"), "art": "text", "daten": { "titel": titel, "text": text } }] })).await
}

/// Eine Website mit zwei Seiten, veröffentlicht, und ein eingerichteter Webspace.
async fn bereit() -> Aufbau {
    let mut a = aufbau().await;
    seite(&mut a, "Werkstatt", "werkstatt", "Bretter und Leim.").await;
    seite(&mut a, "Notizen", "notizen", "Was diese Woche entstand.").await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.eingerichtet().await;
    a
}

fn ausgabe_ordner(a: &Aufbau) -> PathBuf { a.s.z.konfig.daten.join(statik::AUSGABE) }

/// Der gültige Ordner der Ausgabe und seine Dateien im Web-Ordner.
fn lokal(a: &Aufbau) -> (String, BTreeMap<String, Vec<u8>>) {
    let ordner = statik::zeiger(&ausgabe_ordner(a), statik::AKTUELL).expect("eine Ausgabe");
    let web = statisch::dateien(&ausgabe_ordner(a).join(&ordner).join("web"));
    (ordner, web)
}

/// Was im Web-Ordner auf dem Server liegt, ohne `.well-known`.
fn oben(a: &Aufbau) -> BTreeMap<String, Vec<u8>> {
    statisch::dateien(&a.platte(WEB)).into_iter().filter(|(p, _)| !p.starts_with(".well-known/")).collect()
}

/// Die Ziele aller Umbenennungen, in ihrer Reihenfolge, ohne die Probe der Selbstprüfung
/// (`probe-<hex>.php`): Mit geprüftem HTTPS prüft die Werkstatt nach jedem Hochladen.
fn umbenannt(protokoll: &[String]) -> Vec<String> {
    protokoll.iter().filter_map(|z| z.strip_prefix("posix-rename ").or_else(|| z.strip_prefix("rename "))).map(|r| r.split(' ').nth(1).unwrap().to_string())
        .filter(|z| !(z.rsplit('/').next().unwrap().starts_with("probe-") && z.ends_with(".php"))).collect()
}

async fn hochladen(a: &mut Aufbau) -> Value { a.ok("webspace_hochladen", json!({ "warten": true })).await }

fn zahl(v: &Value, feld: &str) -> usize { v[feld].as_u64().unwrap_or_else(|| panic!("{feld} fehlt: {v}")) as usize }

/// Lässt sich das Ende einer Übertragung nicht in der Datenbank vermerken, bleibt der Vermerk
/// „geht gerade hoch“ nicht stehen: Sonst hielte das Aufräumen diesen Ordner der Ausgabe fest.
#[tokio::test]
async fn vermerk_im_hochladen_bleibt_nicht_stehen() {
    let mut a = bereit().await;
    let z = a.s.z.clone();
    let vermerk = z.konfig.daten.join(publisher::statik::AUSGABE).join(publisher::statik::IM_HOCHLADEN);
    sqlx::query("CREATE TRIGGER stoerung BEFORE UPDATE ON uebertragungen BEGIN SELECT RAISE(ABORT, 'Störung im Test'); END").execute(&z.db).await.unwrap();
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_ne!(r.status.as_u16(), 200, "{}", r.text);
    assert!(!vermerk.exists(), "der Vermerk ist weg, obwohl die Übertragung nicht vermerkt werden konnte");
    let ausgabe = z.konfig.daten.join(publisher::statik::AUSGABE);
    assert_eq!(publisher::statik::zeiger(&ausgabe, publisher::statik::HOCHGELADEN), None, "ohne Vermerk in der Datenbank gilt nichts als hochgeladen");

    sqlx::query("DROP TRIGGER stoerung").execute(&z.db).await.unwrap();
    let b = hochladen(&mut a).await;
    assert!(!vermerk.exists());
    assert_eq!(publisher::statik::zeiger(&ausgabe, publisher::statik::HOCHGELADEN).as_deref(), b["ordner"].as_str());
}

#[tokio::test]
async fn erstes_hochladen_und_danach_nur_geaendertes() {
    let mut a = bereit().await;
    a.server.protokoll();
    let b1 = hochladen(&mut a).await;
    let (ordner, web1) = lokal(&a);
    assert_eq!(b1["ordner"], ordner.as_str());
    assert_eq!(zahl(&b1, "hochgeladen"), web1.len() + 1, "jede Datei und stand.json: {b1}");
    assert_eq!(zahl(&b1, "unveraendert"), 2, "Merkzeichen und .htaccess in publisher/ liegen schon");
    assert_eq!((zahl(&b1, "fremd"), zahl(&b1, "geloescht"), zahl(&b1, "mitLuecke")), (0, 0, 0), "{b1}");
    assert_eq!(oben(&a), web1, "der Web-Ordner gleicht der Ausgabe");
    assert_eq!(std::fs::read(a.platte(PUBLISHER).join("stand.json")).unwrap(), std::fs::read(ausgabe_ordner(&a).join(&ordner).join("publisher/stand.json")).unwrap());
    assert!(sftp::vorlaeufige(&a.platte(WEB)).is_empty());

    // Reihenfolge: Dateien mit Prüfsumme vor jeder Seite, .htaccess zuletzt im Web-Ordner,
    // stand.json ganz am Ende.
    let ziele = umbenannt(&a.server.protokoll());
    let stelle = |p: &str| ziele.iter().position(|z| z == p).unwrap_or_else(|| panic!("{p} nicht hochgeladen: {ziele:?}"));
    let name = |p: &str| p.rsplit('/').next().unwrap().to_string();
    let pruefsumme: Vec<usize> = web1.keys().filter(|p| publisher::schaufenster::hochladen::mit_pruefsumme(&name(p))).map(|p| stelle(&format!("{WEB}/{p}"))).collect();
    let seiten: Vec<usize> = web1.keys().filter(|p| p.ends_with(".html")).map(|p| stelle(&format!("{WEB}/{p}"))).collect();
    assert!(!pruefsumme.is_empty() && !seiten.is_empty());
    assert!(pruefsumme.iter().max() < seiten.iter().min(), "erst Dateien mit Prüfsumme, dann Seiten: {ziele:?}");
    assert_eq!(ziele[ziele.len() - 2], format!("{WEB}/.htaccess"), "{ziele:?}");
    assert_eq!(ziele.last().unwrap(), &format!("{PUBLISHER}/stand.json"));

    // Die Zeiger: hochgeladen zeigt auf den Ordner, kein Lauf hält mehr einen fest.
    assert_eq!(statik::zeiger(&ausgabe_ordner(&a), statik::HOCHGELADEN).as_deref(), Some(ordner.as_str()));
    assert!(!ausgabe_ordner(&a).join(statik::IM_HOCHLADEN).exists());
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!(l["letzteUebertragung"]["fehler"], Value::Null);
    assert_eq!(l["letzteUebertragung"]["hochgeladen"], json!(web1.len() + 1));
    assert_eq!(l["fortschritt"], Value::Null);

    // Noch einmal: nichts zu tun, nichts geschrieben.
    let b2 = hochladen(&mut a).await;
    assert_eq!(zahl(&b2, "hochgeladen"), 0, "{b2}");
    assert_eq!(zahl(&b2, "unveraendert"), web1.len() + 3);
    assert!(umbenannt(&a.server.protokoll()).is_empty());

    // Eine Seite weg, eine neu: Nur Geändertes geht hinaus, Entfallenes verschwindet mit seinem
    // Ordner.
    let w = a.ok("website_lesen", json!({})).await;
    let notizen = w["seiten"].as_array().unwrap().iter().find(|s| s["slug"] == "/notizen").unwrap()["id"].clone();
    a.ok("text_loeschen", json!({ "id": notizen })).await;
    seite(&mut a, "Werkzeug", "werkzeug", "Hobel, Säge, Stemmeisen.").await;
    // Veröffentlichen lädt selbst hoch, wenn der Webspace eingerichtet ist (hier bis zum Ende).
    let v = a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    let (ordner3, web3) = lokal(&a);
    assert_ne!(ordner3, ordner);
    let geaendert = web3.iter().filter(|(p, b)| web1.get(*p) != Some(*b)).count();
    let entfallen = web1.keys().filter(|p| !web3.contains_key(*p)).count();
    assert!(entfallen >= 1 && geaendert < web3.len(), "{entfallen} {geaendert}");
    let b3 = v["hochladen"].clone();
    assert_eq!(zahl(&b3, "hochgeladen"), geaendert + 1, "{b3}");
    assert_eq!(zahl(&b3, "geloescht"), entfallen, "{b3}");
    assert!(zahl(&b3, "ordnerEntfernt") >= 1, "{b3}");
    assert_eq!(oben(&a), web3);
    assert!(!a.platte(WEB).join("notizen").exists(), "der leere Ordner ist weg");
    assert_eq!(statik::zeiger(&ausgabe_ordner(&a), statik::HOCHGELADEN).as_deref(), Some(ordner3.as_str()));
}

#[tokio::test]
async fn veroeffentlichen_laedt_im_hintergrund_hoch_und_nichts_geht_verloren() {
    let mut a = aufbau().await;
    seite(&mut a, "Werkstatt", "werkstatt", "Bretter und Leim.").await;
    let v = a.ok("website_veroeffentlichen", json!({})).await;
    assert!(v["hochladen"].is_null(), "ohne Webspace nichts: {v}");
    a.eingerichtet().await;

    // Mit Webspace geht die neue Website von selbst hinaus.
    seite(&mut a, "Notizen", "notizen", "Was diese Woche entstand.").await;
    let v = a.ok("website_veroeffentlichen", json!({})).await;
    assert_eq!(v["hochladen"]["gestartet"], true, "{v}");
    // Während des Laufs bestellt: Nach ihm folgt einer mit dem neuesten Stand.
    seite(&mut a, "Werkzeug", "werkzeug", "Hobel.").await;
    a.ok("website_veroeffentlichen", json!({})).await;
    let r = a.ok("webspace_hochladen", json!({})).await;
    assert!(r["gestartet"].is_boolean(), "{r}");
    publisher::schaufenster::hochladen::abwarten(&a.s.z).await;
    assert_eq!(oben(&a), lokal(&a).1, "der neueste Stand ist oben");
    let l = a.ok("webspace_lesen", json!({})).await;
    assert!(l["fortschritt"].is_null() && l["letzteUebertragung"]["fehler"].is_null(), "{l}");

    // Mit warten wartet ein Auftrag auf den laufenden Lauf und lädt danach selbst.
    seite(&mut a, "Leim", "leim", "Knochenleim.").await;
    a.ok("website_veroeffentlichen", json!({})).await;
    let b = hochladen(&mut a).await;
    assert_eq!(zahl(&b, "hochgeladen"), 0, "der Lauf im Hintergrund war schneller: {b}");
    assert_eq!(oben(&a), lokal(&a).1);

    // Das Kontaktformular kennt den Webspace; ohne Formular liegt kein Briefkasten oben.
    let kf = a.ok("website_kontaktformular_lesen", json!({})).await;
    assert_eq!((kf["status"]["webspace"].as_bool(), kf["status"]["bereit"].as_bool(), kf["status"]["annahme"].as_bool()), (Some(true), Some(false), Some(false)), "{kf}");
}

#[tokio::test]
async fn abbruch_und_fortsetzen() {
    let mut a = bereit().await;
    let (_, web) = lokal(&a);
    a.server.abbrechen_nach(Some(14));
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(r.status.as_u16(), 424, "{}", r.text);
    let l = a.ok("webspace_lesen", json!({})).await;
    assert_eq!(l["letzteUebertragung"]["fehler"], "webspace_sftp");
    let bekannt = zahl(&l, "dateien");
    assert!(bekannt > 2 && bekannt < web.len() + 3, "ein Teil ist oben: {bekannt}");
    assert!(!ausgabe_ordner(&a).join(statik::IM_HOCHLADEN).exists());
    assert_eq!(statik::zeiger(&ausgabe_ordner(&a), statik::HOCHGELADEN), None);

    // Der nächste Lauf lädt nur den Rest und räumt Reste weg.
    a.server.abbrechen_nach(None);
    let b = hochladen(&mut a).await;
    assert_eq!(zahl(&b, "hochgeladen") + bekannt - 2, web.len() + 1, "{b}");
    assert_eq!(oben(&a), web);
    assert!(sftp::vorlaeufige(&a.platte(WEB)).is_empty(), "{:?}", sftp::vorlaeufige(&a.platte(WEB)));
    assert!(sftp::vorlaeufige(&a.platte(PUBLISHER)).is_empty());
}

#[tokio::test]
async fn fremdes_bleibt_und_eine_verknuepfung_bricht_ab() {
    let mut a = bereit().await;
    hochladen(&mut a).await;
    // Der Abgleich nach dem Hochladen soll hier nur berichten, nicht aufräumen (tests/abgleich.rs).
    a.ok("abgleich_einstellungen_setzen", json!({ "reparieren": false })).await;
    std::fs::write(a.platte(WEB).join("fremd.html"), "von jemand anderem").unwrap();
    std::fs::create_dir_all(a.platte(WEB).join("alt")).unwrap();
    std::fs::write(a.platte(WEB).join("alt/x.txt"), "alt").unwrap();
    let b = hochladen(&mut a).await;
    assert_eq!(zahl(&b, "fremd"), 2, "{b}");
    assert!(a.platte(WEB).join("fremd.html").exists() && a.platte(WEB).join("alt/x.txt").exists(), "Fremdes bleibt liegen");

    // Ein Ordner der Website ist plötzlich eine Verknüpfung: Abbruch, bevor etwas geschrieben wird.
    let (_, web) = lokal(&a);
    let ordner = web.keys().find_map(|p| p.split_once('/').map(|(o, _)| o.to_string())).unwrap();
    a.server.verknuepfung(&format!("{WEB}/{ordner}"), "/etc");
    a.server.protokoll();
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (424, Some("webspace_verknuepfung")), "{}", r.text);
    assert!(a.server.protokoll().is_empty(), "nichts geschrieben");
}

#[tokio::test]
async fn ohne_posix_rename_fehlt_eine_ersetzte_datei_kurz() {
    let mut a = aufbau().await;
    a.server.posix_rename(false);
    seite(&mut a, "Werkstatt", "werkstatt", "Bretter und Leim.").await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.eingerichtet().await;
    let b1 = hochladen(&mut a).await;
    assert_eq!(zahl(&b1, "mitLuecke"), 0, "neue Dateien fehlten nie: {b1}");
    let (_, web1) = lokal(&a);
    seite(&mut a, "Notizen", "notizen", "Neu.").await;
    let v = a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    let (_, web2) = lokal(&a);
    let ersetzt = web2.iter().filter(|(p, b)| web1.get(*p).is_some_and(|alt| alt != *b)).count();
    let b2 = v["hochladen"].clone();
    assert_eq!(zahl(&b2, "mitLuecke"), ersetzt + 1, "jede ersetzte Datei und stand.json: {b2}");
    assert_eq!(oben(&a), web2);

    // Mit Passwort ändert sich .htaccess. Die ersetzt Publisher ohne posix-rename nicht: Einen
    // Augenblick lang stünde die Website sonst ohne ihre Regeln und ohne Passwort da.
    let htaccess = std::fs::read(a.platte(WEB).join(".htaccess")).unwrap();
    a.ok("website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "ein-langes-gaeste-passwort" })).await;
    publisher::schaufenster::hochladen::abwarten(&a.s.z).await;
    a.server.protokoll();
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (424, Some("webspace_ohne_posix_rename")), "{}", r.text);
    assert!(r.text.contains("posix-rename@openssh.com") && r.text.contains(".htaccess"), "{}", r.text);
    assert_eq!(std::fs::read(a.platte(WEB).join(".htaccess")).unwrap(), htaccess, "die bisherige .htaccess gilt weiter");
    assert!(!a.server.protokoll().iter().any(|z| z.starts_with("remove ") && z.ends_with("/.htaccess")), "nie ohne .htaccess");
    assert!(sftp::vorlaeufige(&a.platte(WEB)).is_empty());
}

/// Ohne über HTTPS geprüfte Adresse geht nichts auf den Webspace (docs/SICHERHEIT.md › 6.2):
/// weder auf Knopfdruck noch nach dem Veröffentlichen; die Lage sagt, was fehlt.
#[tokio::test]
async fn ohne_https_geht_nichts_hinaus() {
    let mut a = aufbau().await;
    seite(&mut a, "Werkstatt", "werkstatt", "Bretter und Leim.").await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.ordner_gewaehlt().await;
    let lage = statik::lage(&a.s.z).await.unwrap();
    assert!(lage.nicht_hochladbar.as_deref().is_some_and(|g| g.contains(&format!("Prüfe die Adresse {ADRESSE}"))), "{lage:?}");

    // Der Webserver hat kein Zertifikat für die Adresse: Sie antwortet nur über HTTP.
    let w = Webserver::starten(Einstellung { ordner: a.platte(WEB), art: Art::Apache }, &["anders.test"]).await;
    pruefung::testnetz_setzen(&a.s.z, w.netz());
    let p = a.ok("webspace_adresse_pruefen", json!({})).await;
    assert_eq!(p["https"], false, "{p}");
    let lage = statik::lage(&a.s.z).await.unwrap();
    assert!(lage.nicht_hochladbar.as_deref().is_some_and(|g| g.contains("antwortet nicht über HTTPS")), "{lage:?}");
    a.server.protokoll();
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (409, Some("konflikt")), "{}", r.text);
    assert!(r.text.contains("Publisher überträgt nur über HTTPS"), "{}", r.text);
    seite(&mut a, "Notizen", "notizen", "Was diese Woche entstand.").await;
    let v = a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    assert!(v["hochladen"].is_null(), "{v}");
    publisher::schaufenster::hochladen::abwarten(&a.s.z).await;
    assert!(umbenannt(&a.server.protokoll()).is_empty(), "nichts hochgeladen");
    assert!(!a.platte(WEB).join("index.html").exists());
    drop(w);

    // Mit HTTPS geht die Website hinaus, und HTTP leitet auf HTTPS.
    a.https_pruefen(ADRESSE).await;
    hochladen(&mut a).await;
    let htaccess = std::fs::read_to_string(a.platte(WEB).join(".htaccess")).unwrap();
    assert!(htaccess.contains("RewriteRule ^ https://") && htaccess.contains("Strict-Transport-Security"), "{htaccess}");
}

#[tokio::test]
async fn passwort_fuer_die_ganze_website() {
    let mut a = aufbau().await;
    seite(&mut a, "Werkstatt", "werkstatt", "Nur für Gäste.").await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.ok("website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "ein-langes-gaeste-passwort" })).await;
    let lage = statik::lage(&a.s.z).await.unwrap();
    assert!(lage.nicht_hochladbar.is_some(), "{lage:?}");
    a.angemeldet().await;
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(r.status.as_u16(), 409, "ohne Web-Ordner kein Ort für .htpasswd: {}", r.text);

    // Mit gewähltem Ordner kennt .htaccess den Ort von .htpasswd; hinaus geht die Website erst mit
    // geprüftem HTTPS, dann .htpasswd und .htaccess zuerst.
    a.ok("webspace_ordner_setzen", json!({ "webOrdner": WEB, "quarantaene": true })).await;
    let lage = statik::lage(&a.s.z).await.unwrap();
    assert!(lage.nicht_hochladbar.as_deref().is_some_and(|g| g.contains("nur über HTTPS")), "{lage:?}");
    a.https_pruefen(ADRESSE).await;
    let lage = statik::lage(&a.s.z).await.unwrap();
    assert!(lage.nicht_hochladbar.is_none() && !lage.veraltet, "{lage:?}");
    a.server.protokoll();
    hochladen(&mut a).await;
    let ziele = umbenannt(&a.server.protokoll());
    assert_eq!(ziele[..2], [format!("{PUBLISHER}/.htpasswd"), format!("{WEB}/.htaccess")], "{ziele:?}");
    let htaccess = std::fs::read_to_string(a.platte(WEB).join(".htaccess")).unwrap();
    assert!(htaccess.contains(&format!("AuthUserFile \"{PUBLISHER}/.htpasswd\"")), "{htaccess}");
    assert!(!htaccess.contains("Require all denied\n\n"), "nicht mehr alles zu: {htaccess}");
    assert!(std::fs::read_to_string(a.platte(PUBLISHER).join(".htpasswd")).unwrap().starts_with("gast:$2y$"));

    // Wieder öffentlich: .htpasswd verschwindet vom Webspace, von selbst (der Webspace ist eingerichtet).
    a.ok("website_zugriff_setzen", json!({ "zugriff": "oeffentlich" })).await;
    publisher::schaufenster::hochladen::abwarten(&a.s.z).await;
    let u = a.ok("webspace_lesen", json!({})).await["letzteUebertragung"].clone();
    assert!(zahl(&u, "geloescht") >= 1 && u["fehler"].is_null(), "{u}");
    assert!(!a.platte(PUBLISHER).join(".htpasswd").exists());
}

#[tokio::test]
async fn veraenderte_ausgabe_geht_nicht_hinaus() {
    let mut a = bereit().await;
    let (ordner, _) = lokal(&a);
    let basis = ausgabe_ordner(&a).join(&ordner);
    let index = basis.join("web/index.html");
    let echt = std::fs::read(&index).unwrap();
    let mut falsch = echt.clone();
    falsch.extend_from_slice(b"<!-- untergeschoben -->");
    std::fs::write(&index, &falsch).unwrap();
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert!(r.status.is_server_error() && r.text.contains("verändert"), "{} {}", r.status, r.text);
    assert!(!a.platte(WEB).join("index.html").exists(), "die veränderte Seite ist nicht oben");
    assert!(sftp::vorlaeufige(&a.platte(WEB)).is_empty());
    std::fs::write(&index, &echt).unwrap();

    // Eine veränderte stand.json bricht vor jeder Verbindung ab.
    let stand = basis.join("publisher/stand.json");
    let echt = std::fs::read(&stand).unwrap();
    std::fs::write(&stand, String::from_utf8(echt.clone()).unwrap().replace("\"index.html\"", "\"Index.html\"")).unwrap();
    a.server.protokoll();
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(r.status.as_u16(), 409, "{}", r.text);
    assert!(r.text.contains("signiert"), "{}", r.text);
    assert!(a.server.protokoll().is_empty());
    std::fs::write(&stand, &echt).unwrap();
    let b = hochladen(&mut a).await;
    assert_eq!(oben(&a), lokal(&a).1, "{b}");
}

/// Ausgeschaltete Website-Funktion (AGENTS.md, Sicherheitsregel 10; Nutzungsbedingungen Abschnitt
/// 2): Dann baut Publisher für die Website keine Verbindung auf, auf keinem Weg. Befehle, die ins
/// Netz gehen, antworten 409 `website_aus`. Was sonst sofort auf die Website wirkte (Hinweis,
/// Benachrichtigung, ein geänderter Plan der geplanten Beiträge), gilt in der Werkstatt, baut aber
/// nicht und lädt nicht hoch; auch die Bausteine darunter (Nachziehen, Hochladen im Hintergrund
/// und mit Warten, Abgleich, Hintergrundrunde) tun nichts. Der SFTP-Server sieht keine Anmeldung
/// und keinen Befehl, der Webserver keine Anfrage. Nach dem Einschalten holt die Hintergrundrunde
/// nach, was liegen blieb.
#[tokio::test]
async fn website_aus_baut_nicht_laedt_nicht_verbindet_nicht() {
    let mut a = bereit().await;
    hochladen(&mut a).await;
    let z = a.s.z.clone();
    let (ordner_vorher, web_vorher) = lokal(&a);
    let oben_vorher = oben(&a);
    assert_eq!(oben_vorher, web_vorher);
    assert!(String::from_utf8_lossy(&web_vorher["index.html"]).contains("Publisher by SlowAutomatics"), "der Hinweis steht auf der Website");
    let anmeldungen = a.server.anmeldungen();
    a.server.protokoll();
    a.web.as_ref().unwrap().anfragen();

    z.website_setzen(false);
    for name in [
        "website_veroeffentlichen", "website_stand_wiederherstellen", "webspace_lesen", "webspace_hochladen", "webspace_pruefen", "webspace_adresse_pruefen",
        "notfall_hochladen", "briefkasten_abholen", "briefkasten_probe", "briefkasten_schluessel_erneuern", "abgleich_starten", "quarantaene_lesen",
        "quarantaene_loeschen",
    ] {
        let r = a.befehl(name, json!({ "warten": true, "nummer": 1, "name": "eingang" })).await;
        assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (409, Some("website_aus")), "{name}: {}", r.text);
    }

    // Diese Änderungen gelten in der Werkstatt; hinaus geht nichts.
    assert_eq!(a.ok("website_optionen_setzen", json!({ "publisherHinweis": false })).await["publisherHinweis"], false);
    a.ok("website_kontaktformular_setzen", json!({ "empfaenger": "alex@example.org" })).await;
    // Ein geplanter Beitrag wäre fällig: Der vermerkte Plan weicht ab.
    sqlx::query("UPDATE einstellungen SET wert = json_set(wert, '$.plan', 'faellig') WHERE schluessel = $1").bind(statik::EINSTELLUNG_BAU).execute(&z.db).await.unwrap();
    assert!(!publisher::website::geplant::nachziehen_wenn_noetig(&z).await.unwrap(), "ausgeschaltet zieht kein Plan nach");
    let text = a.ok("text_anlegen", json!({ "titel": "Entwurf" })).await;
    a.ok("text_loeschen", json!({ "id": text["id"] })).await;

    // Die Bausteine darunter, wie ein vergessener Aufrufer sie riefe.
    publisher::schaufenster::nachziehen(&z).await;
    assert!(publisher::schaufenster::nach_veroeffentlichen(&z, true).await.unwrap().is_none());
    assert!(!publisher::schaufenster::hochladen::im_hintergrund(&z), "kein Lauf beginnt");
    assert_eq!(publisher::schaufenster::hochladen::hochladen(&z).await.unwrap_err().code, "website_aus");
    assert_eq!(publisher::schaufenster::abgleich::abgleichen(&z, publisher::schaufenster::abgleich::Anlass::Knopf, None).await.unwrap_err().code, "website_aus");
    assert_eq!(publisher::schaufenster::pruefung::selbstpruefung(&z).await.unwrap_err().code, "website_aus");
    assert_eq!(publisher::schaufenster::abholen::abholen(&z).await.unwrap_err().code, "website_aus");
    assert_eq!(publisher::schaufenster::webspace::verbinden_eingerichtet(&z).await.err().map(|f| f.code), Some("website_aus"));
    publisher::betrieb::hintergrund_runde(&z).await.unwrap();
    publisher::schaufenster::hochladen::abwarten(&z).await;

    assert_eq!(a.server.anmeldungen(), anmeldungen, "keine Anmeldung am Webspace");
    assert_eq!(a.server.protokoll(), Vec::<String>::new(), "kein Befehl über SFTP");
    assert_eq!(a.web.as_ref().unwrap().anfragen(), Vec::<String>::new(), "keine Anfrage an die Adresse der Website");
    assert_eq!(lokal(&a), (ordner_vorher.clone(), web_vorher.clone()), "kein neuer Bau");
    assert_eq!(oben(&a), oben_vorher, "der Webspace ist unverändert");
    let uebertragungen: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM uebertragungen").fetch_one(&z.db).await.unwrap();
    assert_eq!(uebertragungen, 1, "kein Lauf ist vermerkt, auch kein gescheiterter");
    assert!(statik::bau_offen(&z).await.unwrap(), "der ausstehende Bau ist vermerkt");

    // Einschalten: Die Runde baut und lädt, was liegen blieb.
    z.website_setzen(true);
    publisher::betrieb::hintergrund_runde(&z).await.unwrap();
    publisher::schaufenster::hochladen::abwarten(&z).await;
    assert!(!statik::bau_offen(&z).await.unwrap());
    let (ordner_danach, web_danach) = lokal(&a);
    assert_ne!(ordner_danach, ordner_vorher, "neu gebaut");
    assert!(!String::from_utf8_lossy(&web_danach["index.html"]).contains("Publisher by SlowAutomatics"), "ohne den Hinweis");
    assert_eq!(oben(&a), web_danach, "und hochgeladen");
    assert!(a.server.anmeldungen() > anmeldungen);
}
