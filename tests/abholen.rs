//! Probe, Abholen und Briefe (docs/UMBAU.md › 12.3, docs/SICHERHEIT.md › 7) gegen den SFTP-Server
//! und den Webserver im Test, der `briefkasten.php` an ein echtes `php -S` reicht.
//!
//! Ohne PHP mit `sodium` prüfen die Tests nur, was ohne PHP geht; mit `PUBLISHER_PHP_PFLICHT=1`
//! (CI) muss PHP da sein.

use crate::gemeinsam::http::{php_da, Art, Einstellung, Webserver};
use crate::gemeinsam::webspace::{aufbau, Aufbau, WEB};
use publisher::schaufenster::pruefung::{self, Abruf};
use publisher::schaufenster::{briefkasten, probe};
use serde_json::{json, Value};

const ADRESSE: &str = "beispiel.example.org";
const PUBLISHER: &str = "/home/web123/publisher";

async fn mit_formular(art: Art) -> (Aufbau, Webserver) {
    let mut a = aufbau().await;
    a.seite_anlegen(json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": { "titel": "Schreib uns" } }] })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.eingerichtet().await;
    let w = Webserver::starten(Einstellung { ordner: a.platte(WEB), art }, &[ADRESSE]).await;
    pruefung::testnetz_setzen(&a.s.z, w.netz());
    let p = a.ok("webspace_adresse_pruefen", json!({})).await;
    assert_eq!(p["https"], true, "{p}");
    (a, w)
}

/// Ein Besucher schreibt wie `briefkasten.js`: Rechenaufgabe, Felder, `Origin` der Website.
async fn schreiben(a: &Aufbau, felder: &[(&str, &str)]) -> (u16, Value) {
    let netz = pruefung::Netz::neu(&a.s.z, ADRESSE).unwrap();
    let jetzt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let aufgabe = format!("{jetzt}:{}", uuid::Uuid::new_v4().simple());
    let loesung = probe::loesen(&aufgabe, briefkasten::SCHWIERIGKEIT).to_string();
    let mut alle = vec![("aufgabe", aufgabe.as_str()), ("loesung", loesung.as_str()), ("seite", "/schreiben/"), ("sprache", "de"), ("baustein", "kf1"), ("website", "")];
    alle.extend_from_slice(felder);
    match netz.senden(true, "/briefkasten.php", &format!("https://{ADRESSE}"), probe::formular(&alle)).await {
        Abruf::Antwort { status, koerper, .. } => (status, serde_json::from_slice(&koerper).unwrap_or(Value::Null)),
        anders => panic!("keine Antwort: {anders:?}"),
    }
}

fn eingang(a: &Aufbau) -> Vec<String> {
    let mut n: Vec<String> = std::fs::read_dir(a.platte(&format!("{PUBLISHER}/eingang"))).map(|d| d.map(|e| e.unwrap().file_name().into_string().unwrap()).collect()).unwrap_or_default();
    n.sort();
    n
}

async fn im_schluesselbund(a: &Aufbau, nummer: i64) -> bool {
    let w = publisher::werkstatt::website_id(&a.s.z.db).await.unwrap().unwrap();
    a.s.z.konfig.schluesselbund.lesen(w, &briefkasten::schluessel_name(nummer)).await.unwrap().is_some()
}

fn seite(a: &Aufbau) -> String { std::fs::read_to_string(a.platte(WEB).join("schreiben/index.html")).unwrap() }

/// Heute in UTC als `JJJJMMTT`, wie der Briefkasten Salz, Zähler und Hinweise benennt.
fn heute() -> String { publisher::zeit::Zeitpunkt::jetzt().formatieren("%Y%m%d") }

/// Ein Brief, versiegelt mit dem öffentlichen Schlüssel `o`, wie ihn der Briefkasten schriebe.
fn versiegeln(o: [u8; 32], brief: &Value) -> Vec<u8> {
    let mut t = serde_json::to_vec(brief).unwrap();
    t.resize(t.len().div_ceil(1024) * 1024, b' ');
    crypto_box::PublicKey::from(o).seal(&mut rand::rngs::OsRng, &t).unwrap()
}

fn brief_json(name: &str) -> Value {
    json!({
        "art": "publisher-brief", "fassung": "1.0.0", "empfangen": "2026-12-05T10:00:00Z", "seite": "/schreiben/", "sprache": "de", "baustein": "kf1",
        "felder": { "name": name, "email": "kim@example.org", "betreff": "", "nachricht": "Hallo", "einwilligung": null },
    })
}

/// Der Weg zum Eingang auf der Platte des Servers im Test.
fn eingang_ordner(a: &Aufbau) -> std::path::PathBuf { a.platte(&format!("{PUBLISHER}/eingang")) }

#[tokio::test]
async fn probe_abholen_lesen_und_schluessel_wechseln() {
    if !php_da() { return; }
    let (mut a, _w) = mit_formular(Art::Apache).await;
    let r = a.befehl("briefkasten_probe", json!({})).await;
    assert_eq!(r.status.as_u16(), 409, "noch nichts oben: {}", r.text);

    // Hochladen: Probe bestanden, also neu gebaut und noch einmal hochgeladen, jetzt mit Formular.
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert!(b["bereit"].is_string() && b["imBau"] == true && b["hochgeladen"] == true, "{b}");
    assert_eq!((b["probe"]["ausgang"].as_str(), b["probe"]["grund"].as_str()), (Some("bestanden"), Some("angenommen")), "{b}");
    assert_eq!(b["probe"]["absenderOeffentlich"], false, "php -S sieht 127.0.0.1");
    assert_eq!(b["probe"]["zwischenserver"], false, "kein Kopf mit weitergereichter Adresse");
    assert_eq!((b["anzahl"].as_i64(), b["schluessel"]["nummer"].as_i64()), (Some(0), Some(1)), "die Probe ist kein Brief: {b}");
    assert!(b["schluessel"]["hochgeladen"].is_string(), "{b}");
    assert!(seite(&a).contains("data-briefkasten=\"/briefkasten.php\""), "das Formular ist oben");
    assert!(eingang(&a).is_empty(), "die Probe ist abgeholt: {:?}", eingang(&a));
    let p = a.ok("webspace_lesen", json!({})).await["letztePruefung"].clone();
    let punkt = p["punkte"].as_array().unwrap().iter().find(|x| x["name"] == "briefkasten").cloned().unwrap_or_else(|| panic!("{p}"));
    assert_eq!(punkt["stufe"], "gelb", "private Absenderadresse: {punkt}");

    // Ein Besucher schreibt; die Werkstatt holt ab.
    let (status, j) = schreiben(&a, &[("name", "Kim Beispiel"), ("email", "kim@example.org"), ("betreff", "Frage"), ("nachricht", "Hallo,\nwie geht es?")]).await;
    assert_eq!((status, j["ergebnis"].as_str()), (200, Some("angenommen")), "{j}");
    let (status, j) = schreiben(&a, &[("name", "Kim"), ("email", "keine-adresse"), ("nachricht", "x")]).await;
    assert_eq!((status, j["felder"]["email"].as_str()), (422, Some("format")), "{j}");
    // Eine Probe kann nur die Werkstatt schicken.
    let (status, j) = schreiben(&a, &[("name", ""), ("email", "x@example.org"), ("nachricht", "x"), ("probe", "0123456789abcdef0123456789abcdef")]).await;
    assert_eq!((status, j["grund"].as_str()), (400, Some("probe")), "{j}");
    assert_eq!(eingang(&a).len(), 1);
    let bericht = a.ok("briefkasten_abholen", json!({})).await;
    assert_eq!((bericht["neu"].as_u64(), bericht["uebrig"].as_u64()), (Some(1), Some(0)), "{bericht}");
    assert!(eingang(&a).is_empty());

    // Was nicht passt, wandert in die Quarantäne: kein Brief, falsches JSON, unbekannte Felder.
    let o = briefkasten::oeffentlich_aus(&std::fs::read_to_string(a.platte(WEB).join("briefkasten.php")).unwrap()).unwrap();
    let schluessel = crypto_box::PublicKey::from(o);
    let versiegelt = |t: &[u8]| schluessel.seal(&mut rand::rngs::OsRng, t).unwrap();
    let ordner = a.platte(&format!("{PUBLISHER}/eingang"));
    std::fs::write(ordner.join("20261205T100000Z-0000000000000001.brief"), b"kein Brief").unwrap();
    std::fs::write(ordner.join("20261205T100000Z-0000000000000002.brief"), versiegelt(b"{\"art\": \"publisher-brief\"")).unwrap();
    std::fs::write(ordner.join("20261205T100000Z-0000000000000003.brief"), versiegelt(br#"{"art":"publisher-brief","fassung":"1.0.0","empfangen":"2026-12-05T10:00:00Z","seite":"/","sprache":"de","baustein":"kf1","felder":{"name":"","email":"a@b.example","betreff":"","nachricht":"x","einwilligung":null,"anhang":"x"}}"#)).unwrap();
    std::fs::write(ordner.join("notiz.txt"), b"bleibt liegen").unwrap();
    let bericht = a.ok("briefkasten_abholen", json!({})).await;
    assert_eq!(bericht["neu"], 0);
    let q: Vec<&str> = bericht["quarantaene"].as_array().unwrap().iter().map(|x| x[0].as_str().unwrap()).collect();
    assert_eq!(q.len(), 3, "{bericht}");
    for n in 1..=3 {
        assert!(a.platte(&format!("{PUBLISHER}/quarantaene/eingang/20261205T100000Z-000000000000000{n}.brief")).is_file());
    }
    assert_eq!(eingang(&a), ["notiz.txt"], "Fremdes bleibt liegen");

    // Schlüsselwechsel: Ein Brief mit dem alten Schlüssel kommt noch an, dann geht der alte.
    // Der Briefkasten nennt die Datei nach der Sekunde der Ankunft; zwei Briefe derselben Sekunde
    // stehen zwar stets gleich, aber nicht nach Ankunft. Damit „die neuesten zuerst“ unten eindeutig
    // ist, kommt dieser Brief in einer späteren Sekunde an als der erste.
    let jetzt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(1050 - u64::from(jetzt.subsec_millis()))).await;
    let (status, _) = schreiben(&a, &[("name", ""), ("email", "alex@example.org"), ("betreff", ""), ("nachricht", "Noch mit dem alten Schlüssel.")]).await;
    assert_eq!(status, 200);
    let e = a.ok("briefkasten_schluessel_erneuern", json!({ "warten": true })).await;
    assert_eq!((e["nummer"].as_i64(), e["hochladen"].as_bool()), (Some(2), Some(true)), "{e}");
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["schluessel"]["nummer"].as_i64(), b["alteSchluessel"].as_i64(), b["anzahl"].as_i64()), (Some(2), Some(0), Some(2)), "{b}");
    assert_eq!(b["probe"]["ausgang"], "bestanden", "neue briefkasten.php, neue Probe: {b}");
    assert!(!im_schluesselbund(&a, 1).await && im_schluesselbund(&a, 2).await, "der alte private Schlüssel ist fort");
    let o2 = briefkasten::oeffentlich_aus(&std::fs::read_to_string(a.platte(WEB).join("briefkasten.php")).unwrap()).unwrap();
    assert_ne!(o, o2);

    // Lesen, markieren, löschen.
    let l = a.ok("briefe_lesen", json!({})).await;
    assert_eq!((l["anzahl"].as_i64(), l["ungelesen"].as_i64()), (Some(2), Some(2)), "{l}");
    let erster = l["briefe"][1].clone();
    assert_eq!((erster["name"].as_str(), erster["email"].as_str(), erster["betreff"].as_str()), (Some("Kim Beispiel"), Some("kim@example.org"), Some("Frage")), "älter, also zweiter: {l}");
    assert_eq!(erster["auszug"], "Hallo, wie geht es?");
    assert!(erster.get("nachricht").is_none(), "die Liste zeigt nur den Anfang");
    let id = erster["id"].as_str().unwrap();
    let ganz = a.ok("brief_lesen", json!({ "id": id })).await;
    assert_eq!((ganz["nachricht"].as_str(), ganz["seite"].as_str(), ganz["gelesen"].is_null()), (Some("Hallo,\nwie geht es?"), Some("/schreiben/"), true), "{ganz}");
    let g = a.ok("brief_gelesen_setzen", json!({ "id": id, "gelesen": true })).await;
    assert_eq!(g["ungelesen"], 1);
    assert_eq!(a.ok("briefe_lesen", json!({ "nurUngelesen": true })).await["briefe"].as_array().unwrap().len(), 1);
    let weg = a.ok("brief_loeschen", json!({ "id": id })).await;
    assert_eq!(weg["ungelesen"], 1);
    let r = a.befehl("brief_lesen", json!({ "id": id })).await;
    assert_eq!(r.status.as_u16(), 404);
    let r = a.befehl("brief_loeschen", json!({ "id": "kein-brief" })).await;
    assert_eq!(r.status.as_u16(), 404);

    // Im Hintergrund holt die Werkstatt in der ersten Runde ab, dann erst nach 30 Minuten.
    let (status, _) = schreiben(&a, &[("name", ""), ("email", "lou@example.org"), ("betreff", ""), ("nachricht", "Aus dem Hintergrund.")]).await;
    assert_eq!(status, 200);
    publisher::betrieb::hintergrund_runde(&a.s.z).await.unwrap();
    assert_eq!(a.ok("briefkasten_lesen", json!({})).await["anzahl"], 2, "abgeholt");
}

#[tokio::test]
async fn ohne_php_bleibt_das_formular_aus() {
    // Ein Webspace, der .php als Text ausliefert.
    let (mut a, w) = mit_formular(Art::Roh { php: false }).await;
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["probe"]["ausgang"].as_str(), b["probe"]["grund"].as_str()), (Some("gescheitert"), Some("kein_php")), "{b}");
    assert!(b["bereit"].is_null() && b["imBau"] == false && b["hochgeladen"] == false, "{b}");
    assert!(!a.platte(WEB).join("briefkasten.php").exists(), "die Datei ist wieder fort");
    assert!(seite(&a).contains("kontaktformular-hinweis") && !seite(&a).contains("<form"));
    let p = a.ok("webspace_lesen", json!({})).await["letztePruefung"].clone();
    let punkt = p["punkte"].as_array().unwrap().iter().find(|x| x["name"] == "briefkasten").cloned().unwrap_or_else(|| panic!("{p}"));
    assert_eq!(punkt["stufe"], "rot", "{punkt}");

    // Der Hoster schaltet PHP ein: Die Probe auf Knopfdruck bringt den Briefkasten zurück.
    if !php_da() { return; }
    w.setzen(Einstellung { ordner: a.platte(WEB), art: Art::Apache });
    let r = a.ok("briefkasten_probe", json!({})).await;
    assert_eq!((r["probe"]["ausgang"].as_str(), r["hochgeladen"].as_bool()), (Some("bestanden"), Some(true)), "{r}");
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert!(b["bereit"].is_string() && b["imBau"] == true, "{b}");
    assert!(seite(&a).contains("data-briefkasten=\"/briefkasten.php\""));
}

#[tokio::test]
async fn ohne_geprueften_webspace_keine_probe() {
    let mut a = aufbau().await;
    a.seite_anlegen(json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": {} }] })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["imBau"].as_bool(), b["schluessel"].is_null(), b["anzahl"].as_i64()), (Some(false), true, Some(0)), "ohne Webspace kein Briefkasten und kein Schlüssel: {b}");
    a.ordner_gewaehlt().await;
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(r.status.as_u16(), 409, "ohne geprüfte Adresse geht nichts hinaus: {}", r.text);
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert!(b["imBau"] == true && b["hochgeladen"] == false && b["probe"].is_null() && b["bereit"].is_null(), "ohne geprüfte Adresse keine Probe: {b}");
    let r = a.befehl("briefkasten_probe", json!({})).await;
    assert_eq!(r.status.as_u16(), 409, "{}", r.text);
}

/// Fremde Proben zählen nicht, die Tagesgrenze meldet sich beim Abholen, die Werkstatt räumt die
/// Bremse mit auf, und antwortet noch eine ältere briefkasten.php, sagt die Probe das
/// (docs/SICHERHEIT.md › 7.3, 7.6).
#[tokio::test]
async fn tagesgrenze_fremde_probe_und_aufraeumen() {
    if !php_da() { return; }
    let (mut a, _w) = mit_formular(Art::Apache).await;
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(a.ok("briefkasten_lesen", json!({})).await["probe"]["ausgang"], "bestanden");
    let bremse = a.platte(&format!("{PUBLISHER}/bremse"));
    let tageszaehler = bremse.join(format!("tag-{}", heute()));

    // Proben ohne gültige Unterschrift: abgewiesen, bevor etwas zählt.
    let felder = [("name", ""), ("email", "x@example.org"), ("betreff", ""), ("nachricht", "x")];
    let falsch = "ab".repeat(64);
    for nachweis in [None, Some(falsch.as_str())] {
        let mut f = felder.to_vec();
        f.push(("probe", "0123456789abcdef0123456789abcdef"));
        if let Some(n) = nachweis { f.push(("probe_nachweis", n)); }
        let (status, j) = schreiben(&a, &f).await;
        assert_eq!((status, j["grund"].as_str()), (400, Some("probe")), "{j}");
    }
    assert!(eingang(&a).is_empty() && !tageszaehler.exists(), "nichts abgelegt, nichts gezählt");

    // Die Tagesgrenze weist mit eigenem Grund ab und hinterlässt einen Hinweis für die Werkstatt.
    std::fs::write(&tageszaehler, "200").unwrap();
    let (status, j) = schreiben(&a, &felder).await;
    assert_eq!((status, j["grund"].as_str()), (429, Some("tagesdeckel")), "{j}");
    assert!(bremse.join(format!("deckel-{}", heute())).is_file());

    // Die Probe kommt trotzdem an und zählt nicht; ihr Abholen meldet die Tagesgrenze.
    let r = a.ok("briefkasten_probe", json!({})).await;
    assert_eq!(r["probe"]["ausgang"], "bestanden", "{r}");
    assert_eq!(std::fs::read_to_string(&tageszaehler).unwrap(), "200");
    let h = heute();
    let tag = format!("{}-{}-{}", &h[..4], &h[4..6], &h[6..]);
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["tagesdeckel"].as_str(), b["abgeholt"]["tagesdeckel"].as_str()), (Some(tag.as_str()), Some(tag.as_str())), "{b}");
    assert!(!bremse.join(format!("deckel-{h}")).exists(), "gemeldet und gelöscht");

    // Was der Briefkasten liegen ließ, räumt die Werkstatt beim Abholen weg.
    let alt = ["salz-20000101", "tag-20000101", "absender/2000010100-abcd"];
    for d in alt { std::fs::write(bremse.join(d), "1").unwrap(); }
    let bericht = a.ok("briefkasten_abholen", json!({})).await;
    assert!(bericht["tagesdeckel"].is_null(), "schon gemeldet: {bericht}");
    for d in alt { assert!(!bremse.join(d).exists(), "{d}"); }
    assert!(bremse.join(format!("salz-{h}")).is_file() && tageszaehler.is_file(), "was heute gilt, bleibt");
    let namen: Vec<String> = std::fs::read_dir(bremse.join("absender")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert!(!namen.is_empty() && namen.iter().all(|n| n.len() == 15), "nur 16 Bit des HMAC: {namen:?}");

    // Antwortet noch eine ältere briefkasten.php (etwa aus dem Zwischenspeicher von PHP), weist
    // sie die Unterschrift ab: Die Probe bleibt offen und sagt warum; am Formular ändert sich nichts.
    let datei = a.platte(WEB).join("briefkasten.php");
    let echt = std::fs::read_to_string(&datei).unwrap();
    let anfang = echt.find("const PROBE_SCHLUESSEL = '").unwrap() + "const PROBE_SCHLUESSEL = '".len();
    let mut aelter = echt.clone();
    aelter.replace_range(anfang..anfang + 64, &"11".repeat(32));
    std::fs::write(&datei, aelter).unwrap();
    let r = a.ok("briefkasten_probe", json!({})).await;
    assert_eq!((r["probe"]["ausgang"].as_str(), r["probe"]["grund"].as_str(), r["hochgeladen"].as_bool()), (Some("offen"), Some("probe_abgewiesen"), Some(false)), "{r}");
    assert!(r["probe"]["text"].as_str().unwrap().contains("frühere briefkasten.php"), "{r}");
    assert!(a.ok("briefkasten_lesen", json!({})).await["bereit"].is_string());
    std::fs::write(&datei, echt).unwrap();
}

/// Was unter dem Namen eines Briefs im Eingang liegt, aber keiner ist, wandert in die Quarantäne;
/// ist sie voll, wird gelöscht (docs/SICHERHEIT.md › 7.4).
#[tokio::test]
async fn fremdes_im_eingang_und_volle_quarantaene() {
    let mut a = aufbau().await;
    a.seite_anlegen(json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": {} }] })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.eingerichtet().await;
    let (_, o) = briefkasten::schluessel(&a.s.z).await.unwrap();
    let ordner = eingang_ordner(&a);
    let q = a.platte(&format!("{PUBLISHER}/quarantaene/eingang"));
    std::fs::create_dir_all(&ordner).unwrap();
    std::fs::create_dir_all(&q).unwrap();
    let n = |i: u32| format!("20261205T100000Z-{i:016x}.brief");
    std::fs::write(ordner.join(n(1)), versiegeln(o, &brief_json("Kim"))).unwrap();
    std::fs::write(ordner.join(n(2)), vec![0u8; 64 * 1024 + 1]).unwrap();
    std::fs::write(q.join(n(2)), b"schon da").unwrap();
    std::fs::write(ordner.join(n(3)), b"Verknuepfung").unwrap();
    a.server.verknuepfung(&format!("{PUBLISHER}/eingang/{}", n(3)), "/home/web123/anderswo");
    std::fs::create_dir(ordner.join(n(4))).unwrap();
    std::fs::write(ordner.join(n(5)), versiegeln(o, &brief_json("\u{202E}Kim"))).unwrap();
    let mut probe = brief_json("Werkstatt");
    probe["probe"] = "0123456789abcdef0123456789abcdef".into();
    probe["probe_aufgabe"] = "1764930000:0123456789abcdef0123456789abcdef".into();
    probe["probe_nachweis"] = "ab".repeat(64).into();
    probe["absender_oeffentlich"] = true.into();
    std::fs::write(ordner.join(n(6)), versiegeln(o, &probe)).unwrap();

    let b = a.ok("briefkasten_abholen", json!({})).await;
    assert_eq!((b["neu"].as_u64(), b["uebrig"].as_u64(), b["zurueckgestellt"].as_u64(), b["quarantaeneVoll"].as_u64()), (Some(1), Some(0), Some(0), Some(0)), "{b}");
    let gruende: Vec<(String, String)> = serde_json::from_value(b["quarantaene"].clone()).unwrap();
    assert_eq!(gruende.len(), 5, "{b}");
    let grund = |i: u32| gruende.iter().find(|(d, _)| *d == n(i)).map(|(_, g)| g.clone()).unwrap_or_else(|| panic!("{} fehlt: {b}", n(i)));
    assert!(grund(2).contains("größer"), "{}", grund(2));
    assert!(grund(3).contains("Verknüpfung"), "{}", grund(3));
    assert!(grund(4).contains("Ordner"), "{}", grund(4));
    assert_eq!(grund(5), "name", "Steuerzeichen der Schreibrichtung im Namen");
    assert!(grund(6).contains("Unterschrift"), "eine Probe ohne Unterschrift der Werkstatt verschwindet nicht still: {}", grund(6));
    assert!(eingang(&a).is_empty(), "{:?}", eingang(&a));
    assert_eq!(std::fs::read(q.join(n(2))).unwrap(), b"schon da", "nichts überschrieben");
    let daneben = std::fs::read_dir(&q).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with(&format!("{}.", n(2)))).count();
    assert_eq!(daneben, 1, "die zweite mit Zufall daneben");
    assert!(q.join(n(3)).is_file() && q.join(n(4)).is_dir() && q.join(n(5)).is_file() && q.join(n(6)).is_file());

    // Ist die Quarantäne voll, wird gelöscht statt verschoben.
    for i in 0..2000 { std::fs::write(q.join(format!("voll-{i}")), b"").unwrap(); }
    std::fs::write(ordner.join(n(7)), b"kaputt").unwrap();
    let b = a.ok("briefkasten_abholen", json!({})).await;
    assert_eq!((b["quarantaeneVoll"].as_u64(), b["quarantaene"].as_array().map(Vec::len), b["uebrig"].as_u64()), (Some(1), Some(0), Some(0)), "{b}");
    assert!(eingang(&a).is_empty() && !q.join(n(7)).exists());
}

/// Ein Brief, den der Server nicht lesen lässt, hält die neueren nicht auf: Er bleibt liegen und
/// zählt als übrig, die anderen kommen an. Lässt er sich wieder lesen, kommt er mit dem nächsten Lauf.
#[tokio::test]
async fn unlesbarer_brief_haelt_die_anderen_nicht_auf() {
    let mut a = aufbau().await;
    a.seite_anlegen(json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": {} }] })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.eingerichtet().await;
    let (_, o) = briefkasten::schluessel(&a.s.z).await.unwrap();
    let ordner = eingang_ordner(&a);
    std::fs::create_dir_all(&ordner).unwrap();
    let n = |i: u32| format!("20261205T100000Z-{i:016x}.brief");
    std::fs::write(ordner.join(n(1)), versiegeln(o, &brief_json("Kim"))).unwrap();
    std::fs::write(ordner.join(n(2)), versiegeln(o, &brief_json("Sam"))).unwrap();
    let gesperrt = format!("{PUBLISHER}/eingang/{}", n(1));
    a.server.unlesbar(&gesperrt, true);

    let b = a.ok("briefkasten_abholen", json!({})).await;
    assert_eq!((b["neu"].as_u64(), b["uebrig"].as_u64()), (Some(1), Some(1)), "der ältere bleibt liegen, der neuere kommt an: {b}");
    assert_eq!(eingang(&a), vec![n(1)]);
    let namen = |l: &Value| l["briefe"].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(namen(&a.ok("briefe_lesen", json!({})).await), vec!["Sam"]);

    a.server.unlesbar(&gesperrt, false);
    let b = a.ok("briefkasten_abholen", json!({})).await;
    assert_eq!((b["neu"].as_u64(), b["uebrig"].as_u64()), (Some(1), Some(0)), "{b}");
    assert!(eingang(&a).is_empty(), "{:?}", eingang(&a));
    let mut alle = namen(&a.ok("briefe_lesen", json!({})).await);
    alle.sort();
    assert_eq!(alle, vec!["Kim", "Sam"]);
}

/// Liegt publisher/ im Web-Ordner, geht briefkasten.php erst hinaus, wenn bestätigt ist, dass der
/// Server es sperrt; sonst sagt die Werkstatt, warum das Formular fehlt.
#[tokio::test]
async fn innen_erst_mit_bestaetigter_sperre() {
    let mut a = aufbau().await;
    a.server.schreibschutz("/home/web123");
    a.seite_anlegen(json!({ "titel": "Schreiben", "slug": "schreiben", "bloecke": [{ "id": "kf1", "art": "kontaktformular", "daten": {} }] })).await;
    a.ok("website_veroeffentlichen", json!({})).await;
    a.angemeldet().await;
    let e = a.ok("webspace_ordner_setzen", json!({ "webOrdner": WEB, "quarantaene": true })).await;
    assert_eq!(e["publisherLage"], "innen");
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["imBau"].as_bool(), b["sperre"]["bestaetigt"].as_bool(), b["sperre"]["adresseGeprueft"].as_bool()), (Some(false), Some(false), Some(false)), "{b}");

    // Ein Server, der .htaccess nicht beachtet, liefert publisher/ aus: briefkasten.php bleibt draußen.
    let w = Webserver::starten(Einstellung { ordner: a.platte(WEB), art: Art::Roh { php: false } }, &[ADRESSE]).await;
    pruefung::testnetz_setzen(&a.s.z, w.netz());
    a.ok("webspace_adresse_pruefen", json!({})).await;
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["imBau"].as_bool(), b["hochgeladen"].as_bool(), b["sperre"]["bestaetigt"].as_bool()), (Some(false), Some(false), Some(false)), "{b}");
    assert!(!a.platte(WEB).join("briefkasten.php").exists());
    assert!(seite(&a).contains("kontaktformular-hinweis") && !seite(&a).contains("<form"));
    let r = a.befehl("briefkasten_probe", json!({})).await;
    assert_eq!((r.status.as_u16(), r.json["code"].as_str()), (409, Some("sperre_unbestaetigt")), "{}", r.text);
    assert!(r.json["text"].as_str().unwrap().contains(".htaccess"), "{}", r.text);

    // Wie Apache mit „AllowOverride All“: Die Sperre ist bestätigt, briefkasten.php geht hinaus,
    // die Probe folgt, mit ihr das Formular.
    w.setzen(Einstellung { ordner: a.platte(WEB), art: Art::Apache });
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["imBau"].as_bool(), b["hochgeladen"].as_bool(), b["sperre"]["bestaetigt"].as_bool()), (Some(true), Some(true), Some(true)), "{b}");
    assert!(a.platte(WEB).join("briefkasten.php").is_file());
    if php_da() {
        assert_eq!(b["probe"]["ausgang"], "bestanden", "{b}");
        assert!(seite(&a).contains("data-briefkasten=\"/briefkasten.php\""));
    }

    // Liefert der Server publisher/ wieder aus, geht briefkasten.php mit dem nächsten Hochladen.
    w.setzen(Einstellung { ordner: a.platte(WEB), art: Art::Roh { php: false } });
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["imBau"].as_bool(), b["sperre"]["bestaetigt"].as_bool()), (Some(false), Some(false)), "{b}");
    assert!(!a.platte(WEB).join("briefkasten.php").exists());
}

/// Der alte private Schlüssel bleibt, bis mit dem neuen etwas ankam: Antwortet auf dem Webspace
/// noch die alte briefkasten.php, verschlüsselt sie weiter mit dem alten (docs/SICHERHEIT.md › 7.5).
#[tokio::test]
async fn alter_schluessel_bleibt_bis_der_neue_ankommt() {
    if !php_da() { return; }
    let (mut a, _w) = mit_formular(Art::Apache).await;
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(a.ok("briefkasten_lesen", json!({})).await["probe"]["ausgang"], "bestanden");

    // Ein neuer Schlüssel gilt als hochgeladen, oben antwortet aber noch die alte briefkasten.php.
    let (zwei, _) = briefkasten::neuer_schluessel(&a.s.z).await.unwrap();
    sqlx::query("UPDATE briefkasten_schluessel SET hochgeladen = strftime('%Y-%m-%dT%H:%M:%f000Z', 'now', '-1 minutes') WHERE nummer = $1").bind(zwei).execute(&a.s.z.db).await.unwrap();
    let (status, _) = schreiben(&a, &[("name", ""), ("email", "alex@example.org"), ("betreff", ""), ("nachricht", "Mit dem alten Schlüssel.")]).await;
    assert_eq!(status, 200);
    let bericht = a.ok("briefkasten_abholen", json!({})).await;
    assert_eq!((bericht["neu"].as_u64(), bericht["schluesselEntfernt"].as_array().map(Vec::len)), (Some(1), Some(0)), "{bericht}");
    assert!(im_schluesselbund(&a, 1).await, "mit dem neuen kam noch nichts an");
    let r = a.ok("briefkasten_probe", json!({})).await;
    assert_eq!((r["probe"]["ausgang"].as_str(), r["probe"]["grund"].as_str()), (Some("offen"), Some("alter_schluessel")), "{r}");

    // Mit der neuen briefkasten.php kommt die Probe mit dem neuen Schlüssel an; dann geht der alte.
    publisher::statik::nachziehen(&a.s.z).await;
    a.ok("webspace_hochladen", json!({ "warten": true })).await;
    let b = a.ok("briefkasten_lesen", json!({})).await;
    assert_eq!((b["probe"]["ausgang"].as_str(), b["alteSchluessel"].as_i64(), b["anzahl"].as_i64()), (Some("bestanden"), Some(0), Some(1)), "{b}");
    assert!(!im_schluesselbund(&a, 1).await && im_schluesselbund(&a, zwei).await);
}
