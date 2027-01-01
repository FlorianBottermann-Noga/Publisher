//! Cloudflare Pages als Ziel (docs/SICHERHEIT.md › 6.6) gegen eine Schnittstelle im Test: verbinden,
//! nach dem Veröffentlichen von selbst übertragen, nur Geändertes, kein Token nach außen, keine offene
//! Website trotz Passwort, entweder Cloudflare oder ein Webspace.

use crate::gemeinsam::cloudflare::{projekt_json, Cloudflare, KONTO, NUR_LESEN, TOKEN};
use crate::gemeinsam::statisch;
use crate::gemeinsam::{eingerichtet, Antwort, Browser, Testserver};
use publisher::schaufenster::{cloudflare, hochladen, pruefung};
use publisher::statik;
use serde_json::{json, Value};
use std::collections::BTreeMap;

struct Aufbau {
    s: Testserver,
    b: Browser,
    cf: Cloudflare,
}

impl Aufbau {
    async fn ok(&mut self, name: &str, a: Value) -> Value { self.s.ok(&mut self.b, name, a).await }
    async fn befehl(&mut self, name: &str, a: Value) -> Antwort { self.s.befehl(&mut self.b, name, a).await }
    async fn seite(&mut self, titel: &str, slug: &str, text: &str) -> Value {
        self.s.seite_anlegen(&mut self.b, json!({ "titel": titel, "slug": slug, "bloecke": [{ "id": format!("{slug}-1"), "art": "text", "daten": { "titel": titel, "text": text } }] })).await
    }
    async fn verbinden(&mut self) -> Value { self.ok("cloudflare_verbinden", json!({ "konto": KONTO, "projekt": "beispiel", "token": TOKEN })).await }
    async fn hochladen(&mut self) -> Value { self.ok("webspace_hochladen", json!({ "warten": true })).await }

    /// Die gültige Ausgabe ohne versteckte Dateien.
    fn lokal(&self) -> BTreeMap<String, Vec<u8>> {
        let ausgabe = self.s.z.konfig.daten.join(statik::AUSGABE);
        let ordner = statik::zeiger(&ausgabe, statik::AKTUELL).expect("eine Ausgabe");
        statisch::dateien(&ausgabe.join(ordner).join("web")).into_iter().filter(|(p, _)| !p.starts_with('.')).collect()
    }

    async fn token_im_bund(&self) -> bool {
        let id = publisher::werkstatt::website_id(&self.s.z.db).await.unwrap().unwrap();
        self.s.z.konfig.schluesselbund.lesen(id, cloudflare::TOKEN).await.unwrap().is_some()
    }
}

/// Eine Website mit einer Seite und ein leeres Projekt „beispiel“ bei Cloudflare.
async fn aufbau() -> Aufbau {
    let (s, b) = eingerichtet("Cloudflare", "Probe").await;
    let cf = Cloudflare::starten().await;
    cf.projekt("beispiel");
    pruefung::testnetz_setzen(&s.z, cf.netz());
    let mut a = Aufbau { s, b, cf };
    a.seite("Werkstatt", "werkstatt", "Bretter und Leim.").await;
    a
}

fn code(r: &Antwort) -> String { r.json["code"].as_str().unwrap_or_default().to_string() }

#[tokio::test]
async fn veroeffentlichen_uebertraegt_von_selbst() {
    let mut a = aufbau().await;
    let r = a.verbinden().await;
    assert_eq!((r["angelegt"].as_bool(), r["cloudflare"]["adresse"].as_str()), (Some(false), Some("beispiel.pages.dev")));
    assert_eq!(r["cloudflare"]["online"], Value::Null);

    let v = a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    let n = a.lokal().len();
    assert_eq!(v["hochladen"]["hochgeladen"].as_u64().unwrap() + v["hochladen"]["unveraendert"].as_u64().unwrap(), n as u64, "{v}");
    let oben = a.cf.letzte();
    assert_eq!(oben.dateien, a.lokal(), "bei Cloudflare steht genau die Ausgabe");
    assert_eq!((oben.projekt.as_str(), oben.zweig.as_str()), ("beispiel", "main"));
    assert!(!oben.dateien.keys().any(|p| p.starts_with('.') || p.contains("/.") || p.contains("stand.json")), "nichts Internes: {:?}", oben.dateien.keys());
    assert!(oben.koepfe.contains("Content-Security-Policy: default-src 'none'") && oben.koepfe.contains("Strict-Transport-Security"), "{}", oben.koepfe);
    let w = a.ok("webspace_lesen", json!({})).await;
    assert!(w["cloudflare"]["online"].is_string() && w["letzteUebertragung"]["fehler"].is_null(), "{w}");
    assert_eq!(w["eingerichtet"], false, "ein Webspace ist das nicht");

    // Eine Änderung: nur, was neu ist, geht hinaus; die Liste nennt trotzdem alles.
    a.seite("Notizen", "notizen", "Was diese Woche entstand.").await;
    let v = a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    assert!(v["hochladen"]["unveraendert"].as_u64().unwrap() > 0 && v["hochladen"]["hochgeladen"].as_u64().unwrap() < a.lokal().len() as u64, "{v}");
    assert_eq!(a.cf.letzte().dateien, a.lokal());

    // Dasselbe noch einmal: kein Inhalt geht hinaus.
    let b = a.hochladen().await;
    assert_eq!((b["hochgeladen"].as_u64(), b["unveraendert"].as_u64()), (Some(0), Some(a.lokal().len() as u64)), "{b}");
}

/// Die Medientypen, mit denen Cloudflare die Dateien ausliefert.
#[tokio::test]
async fn medientypen_gehen_mit() {
    let mut a = aufbau().await;
    a.verbinden().await;
    a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    let l = a.cf.lage.lock().unwrap();
    let typen: std::collections::BTreeSet<&str> = l.typen.values().map(String::as_str).collect();
    assert!(typen.contains("text/html; charset=utf-8") && typen.contains("text/css; charset=utf-8") && typen.contains("font/woff2"), "{typen:?}");
    assert!(!typen.contains("application/octet-stream"), "{typen:?}");
}

#[tokio::test]
async fn das_token_bleibt_im_schluesselbund() {
    let mut a = aufbau().await;
    a.verbinden().await;
    assert!(a.token_im_bund().await);
    let w = a.ok("webspace_lesen", json!({})).await;
    assert!(w["cloudflare"]["tokenGemerkt"] == true && !w.to_string().contains(TOKEN));
    let zeile: String = sqlx::query_scalar("SELECT json_group_array(json_array(konto, projekt, zweig, adresse, domains)) FROM cloudflare").fetch_one(&a.s.z.db).await.unwrap();
    let protokoll: String = sqlx::query_scalar("SELECT json_group_array(json_array(name, objekt, code)) FROM protokoll").fetch_one(&a.s.z.db).await.unwrap();
    assert!(!zeile.contains(TOKEN) && !protokoll.contains(TOKEN) && protokoll.contains("cloudflare_verbinden"));

    // Ohne neues Token gilt das gemerkte, aber nur für dasselbe Konto.
    a.cf.projekt("anderes");
    a.ok("cloudflare_verbinden", json!({ "konto": KONTO, "projekt": "anderes" })).await;
    let r = a.befehl("cloudflare_verbinden", json!({ "konto": "f".repeat(32), "projekt": "anderes" })).await;
    assert_eq!((r.status.as_u16(), r.json["details"]["feld"].as_str()), (422, Some("token")), "{}", r.text);

    a.cf.anfragen();
    assert_eq!(a.ok("cloudflare_trennen", json!({})).await["getrennt"], true);
    assert!(!a.token_im_bund().await);
    assert!(a.cf.anfragen().is_empty(), "Trennen fragt Cloudflare nicht");
    assert_eq!(a.ok("webspace_lesen", json!({})).await["cloudflare"], Value::Null);
    a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    assert_eq!(a.cf.anzahl(), 0, "getrennt geht nichts mehr hinaus");
}

#[tokio::test]
async fn verbinden_sagt_was_fehlt() {
    let mut a = aufbau().await;
    let mit = |projekt: &str, token: &str| json!({ "konto": KONTO, "projekt": projekt, "token": token });
    for (args, status, code_, feld) in [
        (json!({ "konto": "kurz", "projekt": "beispiel", "token": TOKEN }), 422, "ungueltig", "konto"),
        (mit("Mein Projekt", TOKEN), 422, "ungueltig", "projekt"),
        (mit("beispiel", "kurz"), 422, "ungueltig", "token"),
        (mit("beispiel", "ein-falsches-token-abcdefghijkl"), 424, "cloudflare_token", "token"),
        (mit("beispiel", NUR_LESEN), 424, "cloudflare_token", "token"),
    ] {
        let r = a.befehl("cloudflare_verbinden", args).await;
        assert_eq!((r.status.as_u16(), code(&r).as_str(), r.json["details"]["feld"].as_str()), (status, code_, Some(feld)), "{}", r.text);
    }
    assert!(!a.token_im_bund().await, "ein abgelehntes Token wird nicht gemerkt");

    // Ein Projekt, das es nicht gibt, entsteht nur auf Wunsch.
    let r = a.befehl("cloudflare_verbinden", mit("neu", TOKEN)).await;
    assert_eq!((r.status.as_u16(), code(&r).as_str()), (424, "cloudflare_projekt_fehlt"), "{}", r.text);
    let mut args = mit("neu", TOKEN);
    args["anlegen"] = json!(true);
    assert_eq!(a.ok("cloudflare_verbinden", args).await["angelegt"], true);
    assert_eq!(a.cf.lage.lock().unwrap().projekte["neu"]["production_branch"], "main");

    // Aus Git gebaut: dorthin geht nichts.
    a.cf.projekt("git");
    a.cf.projekt_setzen("git", "source", json!({ "type": "github" }));
    assert_eq!(code(&a.befehl("cloudflare_verbinden", mit("git", TOKEN)).await), "cloudflare_git");

    // Eine andere Website ersetzt Publisher nur nach Bestätigung.
    a.cf.projekt("belegt");
    a.cf.projekt_setzen("belegt", "canonical_deployment", json!({ "id": "alt" }));
    let r = a.befehl("cloudflare_verbinden", mit("belegt", TOKEN)).await;
    assert_eq!((r.status.as_u16(), code(&r).as_str(), r.json["details"]["adresse"].as_str()), (409, "cloudflare_belegt", Some("belegt.pages.dev")), "{}", r.text);
    assert_eq!(a.ok("webspace_lesen", json!({})).await["cloudflare"]["projekt"], "neu", "bis dahin bleibt das bisherige");
    let mut args = mit("belegt", TOKEN);
    args["ersetzen"] = json!(true);
    a.ok("cloudflare_verbinden", args).await;
}

/// Die Adresse der Grunddaten gilt erst als öffentlich, wenn das Projekt sie als Domain hat.
#[tokio::test]
async fn domain_des_projekts() {
    let mut a = aufbau().await;
    a.ok("website_grunddaten_setzen", json!({ "adresse": "www.example.org" })).await;
    let c = a.verbinden().await["cloudflare"].clone();
    assert_eq!((c["domainFehlt"].as_bool(), c["oeffentlich"].as_str()), (Some(true), Some("beispiel.pages.dev")));
    let f = cloudflare::oeffentliche_adresse(&a.s.z).await.unwrap_err();
    assert_eq!(f.code, "nicht_online", "vor der ersten Veröffentlichung gibt es nichts anzusehen");

    a.cf.projekt_setzen("beispiel", "domains", json!(["beispiel.pages.dev", "www.example.org"]));
    a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    let c = a.ok("webspace_lesen", json!({})).await["cloudflare"].clone();
    assert_eq!((c["domainFehlt"].as_bool(), c["oeffentlich"].as_str()), (Some(false), Some("www.example.org")), "{c}");
    assert_eq!(cloudflare::oeffentliche_adresse(&a.s.z).await.unwrap().as_deref(), Some("https://www.example.org/"));
}

/// Ein Passwort für die ganze Website kann Cloudflare Pages nicht verlangen: Keine Reihenfolge der
/// Schritte bringt sie offen ins Netz.
#[tokio::test]
async fn nie_offen_trotz_passwort() {
    let mut a = aufbau().await;
    let passwort = json!({ "zugriff": "passwort", "passwort": "ein-langes-Passwort-7", "name": "gast" });
    a.ok("website_zugriff_setzen", passwort.clone()).await;
    let r = a.befehl("cloudflare_verbinden", json!({ "konto": KONTO, "projekt": "beispiel", "token": TOKEN })).await;
    assert_eq!((r.status.as_u16(), r.json["details"]["grund"].as_str()), (409, Some("passwort")), "{}", r.text);
    assert!(a.cf.anfragen().is_empty());

    a.ok("website_zugriff_setzen", json!({ "zugriff": "oeffentlich" })).await;
    a.verbinden().await;
    let r = a.befehl("website_zugriff_setzen", passwort).await;
    assert_eq!((r.status.as_u16(), r.json["details"]["grund"].as_str()), (409, Some("passwort")), "{}", r.text);

    // Auch an der Prüfung vorbei (etwa aus einer fremden Datenbank) geht nichts hinaus.
    sqlx::query("UPDATE website SET zugriff = 'passwort'").execute(&a.s.z.db).await.unwrap();
    a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(r.status.as_u16(), 409, "{}", r.text);
    assert_eq!(a.cf.anzahl(), 0);
}

#[tokio::test]
async fn entweder_cloudflare_oder_webspace() {
    let mut a = crate::gemeinsam::webspace::aufbau().await;
    let cf = Cloudflare::starten().await;
    cf.projekt("beispiel");
    let args = json!({ "konto": KONTO, "projekt": "beispiel", "token": TOKEN });
    a.seite_anlegen(json!({ "titel": "Werkstatt", "slug": "werkstatt", "bloecke": [] })).await;
    a.eingerichtet().await;
    let r = a.befehl("cloudflare_verbinden", args.clone()).await;
    assert_eq!((r.status.as_u16(), code(&r).as_str()), (409, "webspace_verbunden"), "{}", r.text);
    a.ok("webspace_trennen", json!({})).await;

    // Eine angefangene Einrichtung hält nicht auf und geht samt Schlüssel.
    a.bestaetigt().await;
    a.ok("webspace_ssh_schluessel", json!({})).await;
    pruefung::testnetz_setzen(&a.s.z, cf.netz());
    a.ok("cloudflare_verbinden", args).await;
    let w = a.ok("webspace_lesen", json!({})).await;
    assert!(w["host"].is_null() && w["sshSchluessel"].is_null() && w["cloudflare"].is_object(), "{w}");

    let port = a.server.port;
    let r = a.befehl("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": "web123" })).await;
    assert_eq!((r.status.as_u16(), code(&r).as_str()), (409, "cloudflare_verbunden"), "{}", r.text);
}

#[tokio::test]
async fn stoerungen() {
    let mut a = aufbau().await;
    a.verbinden().await;
    // Kurz gestört und die Erlaubnis läuft mittendrin ab: Der Lauf gelingt.
    {
        let mut l = a.cf.lage.lock().unwrap();
        l.gestoert = 2;
        l.abgelaufen = 1;
    }
    let v = a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    assert!(v["hochladen"]["hochgeladen"].as_u64().unwrap() > 0, "{v}");
    assert_eq!((a.cf.anzahl(), a.cf.letzte().dateien), (1, a.lokal()));
    let online = a.ok("webspace_lesen", json!({})).await["cloudflare"]["online"].clone();

    // Lange gestört: ein Fehler mit Code, der beim nächsten Mal vergeht.
    a.cf.lage.lock().unwrap().gestoert = 1000;
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!((r.status.as_u16(), code(&r).as_str()), (424, "cloudflare_abgelehnt"), "{}", r.text);
    let w = a.ok("webspace_lesen", json!({})).await;
    assert_eq!(w["letzteUebertragung"]["fehler"], "cloudflare_abgelehnt");
    assert_eq!(w["cloudflare"]["online"], online, "online bleibt die vorige Fassung");
    a.cf.lage.lock().unwrap().gestoert = 0;

    // Das Umschalten scheitert.
    a.cf.lage.lock().unwrap().scheitert = true;
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!(code(&r), "cloudflare_gescheitert", "{}", r.text);

    // Mehr Dateien, als das Konto erlaubt: Es geht gar nichts hinaus.
    a.cf.lage.lock().unwrap().dateien_erlaubt = Some(1);
    a.cf.anfragen();
    let r = a.befehl("webspace_hochladen", json!({ "warten": true })).await;
    assert_eq!((r.status.as_u16(), code(&r).as_str()), (413, "cloudflare_zu_viele"), "{}", r.text);
    assert!(a.cf.anfragen().iter().all(|x| !x.starts_with("POST")), "nichts gesendet");
    a.cf.lage.lock().unwrap().dateien_erlaubt = None;
    a.hochladen().await;
}

/// Bei ausgeschalteter Website-Funktion geht nichts ins Netz (Sicherheitsregel 10).
#[tokio::test]
async fn aus_heisst_aus() {
    let mut a = aufbau().await;
    a.verbinden().await;
    a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    a.cf.anfragen();
    a.s.z.website_setzen(false);
    for (name, args) in [("cloudflare_verbinden", json!({ "konto": KONTO, "projekt": "beispiel", "token": TOKEN })), ("cloudflare_trennen", json!({})), ("webspace_hochladen", json!({ "warten": true }))] {
        let r = a.befehl(name, args).await;
        assert_eq!((r.status.as_u16(), code(&r).as_str()), (409, "website_aus"), "{name}: {}", r.text);
    }
    assert!(!hochladen::im_hintergrund(&a.s.z));
    publisher::schaufenster::nachziehen(&a.s.z).await;
    hochladen::abwarten(&a.s.z).await;
    assert!(a.cf.anfragen().is_empty());
}

/// Was zurückgezogen ist, bleibt auch unter der Adresse einer früheren Veröffentlichung nicht stehen;
/// fremde Veröffentlichungen rührt Publisher nicht an.
#[tokio::test]
async fn fruehere_veroeffentlichungen_verschwinden() {
    let mut a = aufbau().await;
    a.cf.lage.lock().unwrap().vorhanden.push("fremd".into());
    a.cf.projekt_setzen("beispiel", "canonical_deployment", json!({ "id": "fremd" }));
    a.ok("cloudflare_verbinden", json!({ "konto": KONTO, "projekt": "beispiel", "token": TOKEN, "ersetzen": true })).await;
    a.ok("website_veroeffentlichen", json!({ "warten": true })).await;
    assert_eq!(a.cf.lage.lock().unwrap().vorhanden, ["fremd", "v-1"]);

    // Scheitert das Löschen, gilt die Übertragung trotzdem, und der nächste Lauf holt es nach.
    a.cf.lage.lock().unwrap().loeschen_scheitert = 1;
    a.hochladen().await;
    assert_eq!(a.cf.lage.lock().unwrap().vorhanden, ["fremd", "v-1", "v-2"]);
    a.hochladen().await;
    assert_eq!(a.cf.lage.lock().unwrap().vorhanden, ["fremd", "v-3"]);

    // Schaltet Cloudflare nicht um, bleibt die Fassung, die Besucher sehen.
    a.cf.lage.lock().unwrap().scheitert = true;
    assert_eq!(code(&a.befehl("webspace_hochladen", json!({ "warten": true })).await), "cloudflare_gescheitert");
    assert_eq!(a.cf.lage.lock().unwrap().vorhanden, ["fremd", "v-3", "v-4"]);
    a.hochladen().await;
    assert_eq!(a.cf.lage.lock().unwrap().vorhanden, ["fremd", "v-5"]);
}

/// Veröffentlichen ohne `warten` überträgt im Hintergrund.
#[tokio::test]
async fn im_hintergrund() {
    let mut a = aufbau().await;
    a.cf.lage.lock().unwrap().projekte.insert("beispiel".into(), projekt_json("beispiel", "haupt"));
    a.verbinden().await;
    let v = a.ok("website_veroeffentlichen", json!({})).await;
    assert_eq!(v["hochladen"]["gestartet"], true, "{v}");
    hochladen::abwarten(&a.s.z).await;
    assert_eq!((a.cf.anzahl(), a.cf.letzte().zweig.as_str()), (1, "haupt"), "der Zweig des Projekts, den Besucher sehen");
    assert_eq!(hochladen::fortschritt(&a.s.z), None);
}
