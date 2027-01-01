//! Testhilfe: je Test eine frische Website in einem eigenen Ordner (SQLite-Datei und Ablage).
//!
//! [`starten`] öffnet die Website wie die Werkstatt (`Zustand::oeffnen`, alle Migrationen) und
//! baut ihre Router: den der Werkstatt (`app`) und den der Vorschau in eigener Herkunft
//! (`vorschau`, `Testserver::vorschau_get`). Anfragen gehen ohne Netz direkt an sie. Es gibt keine Konten: Ein [`Browser`]
//! hält nur die Cookies der öffentlichen Website (Zugang zu geschützten Seiten).

#![allow(dead_code)]

pub mod beispiel;
pub mod cloudflare;
pub mod http;
pub mod sftp;
pub mod statisch;
pub mod webspace;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use publisher::{konfig::Konfig, web, zustand::Zustand};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

pub struct Testserver {
    pub z: Arc<Zustand>,
    pub app: Router,
    /// Der Router der Vorschau (eigene Herkunft): Entwurf unter `/_entwurf/`, sonst die erzeugte
    /// Website.
    pub vorschau: Router,
    /// Wird mit dem Test gelöscht; die Website liegt in `ordner/website`.
    pub ordner: tempfile::TempDir,
}

/// Was ein Browser zwischen Anfragen behält: Cookies.
#[derive(Default, Clone, Debug)]
pub struct Browser {
    pub cookies: Vec<(String, String)>,
}

impl Browser {
    pub fn cookie_kopf(&self) -> Option<String> {
        if self.cookies.is_empty() {
            None
        } else {
            Some(self.cookies.iter().map(|(n, w)| format!("{n}={w}")).collect::<Vec<_>>().join("; "))
        }
    }

    /// Übernimmt `Set-Cookie`-Köpfe einer Antwort (gelöschte Cookies fallen weg).
    pub fn uebernehmen(&mut self, set_cookie: &[String]) {
        for c in set_cookie {
            let erstes = c.split(';').next().unwrap_or("");
            if let Some((n, w)) = erstes.split_once('=') {
                self.cookies.retain(|(x, _)| x != n);
                let geloescht = w.is_empty() || c.to_ascii_lowercase().contains("max-age=0");
                if !geloescht {
                    self.cookies.push((n.to_string(), w.to_string()));
                }
            }
        }
    }
}

pub struct Antwort {
    pub status: StatusCode,
    pub json: Value,
    pub text: String,
    pub set_cookie: Vec<String>,
    pub koepfe: axum::http::HeaderMap,
}

pub async fn starten() -> Testserver {
    let ordner = tempfile::tempdir().expect("tempdir");
    let z = Zustand::oeffnen(Konfig::fuer_test(ordner.path())).await.expect("Website öffnen");
    // Die feste Kennung, die sonst die Werkstatt beim ersten Öffnen setzt: Ohne sie baut
    // `statik` nach dem Veröffentlichen nicht (Schlüsselbund und `stand.json` nennen sie).
    publisher::db::einstellung_setzen(&z.db, publisher::werkstatt::EINSTELLUNG_WEBSITE, &json!({ "id": uuid::Uuid::new_v4() })).await.expect("Kennung");
    let app = web::app(z.clone());
    let vorschau = publisher::website::vorschau_app(z.clone());
    Testserver { z, app, vorschau, ordner }
}

async fn antwort(app: &Router, req: Request<Body>) -> Antwort {
    let r = app.clone().oneshot(req).await.expect("Antwort");
    let status = r.status();
    let koepfe = r.headers().clone();
    let set_cookie = r.headers().get_all(header::SET_COOKIE).iter().filter_map(|v| v.to_str().ok().map(String::from)).collect();
    let bytes = r.into_body().collect().await.expect("Körper").to_bytes();
    let text = String::from_utf8_lossy(&bytes).to_string();
    let json = serde_json::from_str(&text).unwrap_or(Value::Null);
    Antwort { status, json, text, set_cookie, koepfe }
}

impl Testserver {
    /// Eine beliebige Anfrage an den Router der Vorschau.
    pub async fn vorschau_anfrage(&self, req: Request<Body>) -> Antwort { antwort(&self.vorschau, req).await }

    /// Ein Abruf in der Vorschau (eigene Herkunft, ohne Cookies).
    pub async fn vorschau_get(&self, pfad: &str) -> Antwort { self.vorschau_anfrage(Request::get(pfad).body(Body::empty()).unwrap()).await }

    /// Eine Adresse der erzeugten Website, abgerufen wie von einem Besucher: über die Vorschau,
    /// die `ausgabe/<aktuell>/web` wie ein Webspace ausliefert (Köpfe aus `.htaccess`, 404 mit
    /// `404.html`). Tests schreiben Seiten wie im Stand (`/blog`, `/beitraege/x`); den Schrägstrich
    /// am Ende, den jede Seite der statischen Website trägt, setzt [`statisch::adresse`].
    pub async fn website(&self, adresse: &str) -> Antwort {
        assert!(!adresse.contains('?'), "Die erzeugte Website kennt keinen Abfrageteil: {adresse}");
        self.vorschau_get(&statisch::adresse(adresse)).await
    }

    /// Eine Adresse des Entwurfs (`/_entwurf/…`), geschrieben wie in [`Testserver::website`]: Der
    /// Entwurf hat dieselben Adressen wie der Web-Ordner, den der Bau aus ihm machte.
    pub async fn entwurf(&self, adresse: &str) -> Antwort {
        let (pfad, abfrage) = adresse.split_once('?').map_or((adresse, None), |(p, q)| (p, Some(q)));
        let mut a = format!("/_entwurf{}", statisch::adresse(pfad));
        if let Some(q) = abfrage { a = format!("{a}?{q}"); }
        self.vorschau_get(&a).await
    }

    /// Baut die Website neu aus der neuesten Veröffentlichung, wie „Neu erzeugen“: für Tests, die
    /// eine Veröffentlichung direkt in die Datenbank schreiben.
    pub async fn neu_bauen(&self) {
        publisher::statik::bauen(&self.z).await.expect("Bau").expect("eine Veröffentlichung");
    }

    /// Ein Abruf in der Vorschau nach einem Klick auf einer ihrer Seiten (`Sec-Fetch-Site`).
    pub async fn vorschau_get_von_hier(&self, pfad: &str) -> Antwort {
        self.vorschau_anfrage(Request::get(pfad).header("sec-fetch-site", "same-origin").body(Body::empty()).unwrap()).await
    }

    /// Eine beliebige Anfrage an den Router.
    pub async fn anfrage(&self, req: Request<Body>) -> Antwort {
        let r = self.app.clone().oneshot(req).await.expect("Antwort");
        let status = r.status();
        let koepfe = r.headers().clone();
        let set_cookie = r.headers().get_all(header::SET_COOKIE).iter().filter_map(|v| v.to_str().ok().map(String::from)).collect();
        let bytes = r.into_body().collect().await.expect("Körper").to_bytes();
        let text = String::from_utf8_lossy(&bytes).to_string();
        let json = serde_json::from_str(&text).unwrap_or(Value::Null);
        Antwort { status, json, text, set_cookie, koepfe }
    }

    pub async fn get(&self, b: &Browser, pfad: &str) -> Antwort {
        let mut r = Request::get(pfad);
        if let Some(c) = b.cookie_kopf() {
            r = r.header(header::COOKIE, c);
        }
        self.anfrage(r.body(Body::empty()).unwrap()).await
    }

    /// Ein Abruf nach einem Klick auf einer Seite dieser Website (`Sec-Fetch-Site: same-origin`),
    /// etwa auf die Vorschau einer Einbettung.
    pub async fn get_von_hier(&self, b: &Browser, pfad: &str) -> Antwort {
        let mut r = Request::get(pfad).header("sec-fetch-site", "same-origin");
        if let Some(c) = b.cookie_kopf() {
            r = r.header(header::COOKIE, c);
        }
        self.anfrage(r.body(Body::empty()).unwrap()).await
    }

    /// Ein Fachbefehl wie aus der Oberfläche (mit `X-Publisher-Api`).
    pub async fn befehl(&self, b: &mut Browser, name: &str, argumente: Value) -> Antwort {
        let mut r = Request::post("/api/befehl").header(header::CONTENT_TYPE, "application/json").header("x-publisher-api", "1");
        if let Some(c) = b.cookie_kopf() {
            r = r.header(header::COOKIE, c);
        }
        let a = self.anfrage(r.body(Body::from(json!({ "name": name, "argumente": argumente }).to_string())).unwrap()).await;
        b.uebernehmen(&a.set_cookie);
        a
    }

    /// Wie [`Testserver::befehl`], aber erwartet Erfolg und liefert das JSON.
    pub async fn ok(&self, b: &mut Browser, name: &str, argumente: Value) -> Value {
        let a = self.befehl(b, name, argumente).await;
        assert!(a.status.is_success(), "{name} → {}: {}", a.status, a.text);
        a.json
    }

    /// Legt eine Seite an, wie bis Etappe 2c `website_seite_anlegen` (docs/VEREINFACHUNG.md): einen
    /// Text, der zur Seite wird und ans Ende des Kopfmenüs kommt. Argumente wie bei
    /// [`Testserver::seite_aendern`]. Liefert die Seite, wie `website_lesen` sie nennt.
    pub async fn seite_anlegen(&self, b: &mut Browser, mut a: Value) -> Value {
        let t = self.ok(b, "text_anlegen", json!({ "titel": a.get("titel").cloned().unwrap_or_else(|| json!("Neue Seite")) })).await;
        self.ok(b, "text_website_setzen", json!({ "id": t["id"], "ort": "seite" })).await;
        a["id"] = t["id"].clone();
        self.seite_aendern(b, a).await
    }

    /// Ändert eine Seite mit den Befehlen der Texte, wie bis Etappe 2c `website_seite_speichern`:
    /// `id`, `titel?`, `beschreibung?`, `bloecke?` (`text_speichern`; die Bausteine der alten Seiten,
    /// `{id?, art, daten}`, übersetzt `bausteine::aus_seite`), `slug?` (die Adresse, `/` macht sie
    /// zur Startseite), `navigation?` (`kopf` oder `beide` zeigt sie im Kopfmenü, `fuss` oder `keine`
    /// blendet sie dort aus; ab Etappe 4b gibt es nur noch dieses Menü) und
    /// `schutz?` (`{aktiv, passwort?}`, `text_website_schutz_setzen`).
    pub async fn seite_aendern(&self, b: &mut Browser, a: Value) -> Value {
        let id = a["id"].as_str().expect("id").to_string();
        let mut inhalt = json!({ "id": id });
        for k in ["titel", "beschreibung"] {
            if let Some(v) = a.get(k) { inhalt[k] = v.clone(); }
        }
        if let Some(v) = a.get("bloecke") { inhalt["bloecke"] = textbloecke(v.clone()); }
        if inhalt.as_object().unwrap().len() > 1 {
            inhalt["revision"] = self.ok(b, "text_lesen", json!({ "id": id })).await["revision"].clone();
            self.ok(b, "text_speichern", inhalt).await;
        }
        match a.get("slug").and_then(Value::as_str) {
            Some("/") => { self.ok(b, "text_website_setzen", json!({ "id": id, "startseite": true })).await; }
            Some(adresse) => { self.ok(b, "text_website_setzen", json!({ "id": id, "adresse": adresse })).await; }
            None => {}
        }
        if let Some(wo) = a.get("navigation").and_then(Value::as_str) {
            let w = self.ok(b, "website_lesen", json!({})).await;
            let menue = w["aufbau"]["menue"].as_array().unwrap();
            let reihenfolge: Vec<Value> = menue.iter().map(|e| e["id"].clone()).collect();
            let mut aus: Vec<Value> = menue.iter().filter(|e| e["zeigen"] == false && e["id"] != id.as_str()).map(|e| e["id"].clone()).collect();
            if !matches!(wo, "kopf" | "beide") { aus.push(json!(id)); }
            self.ok(b, "website_menue_setzen", json!({ "reihenfolge": reihenfolge, "aus": aus })).await;
        }
        match a.get("schutz") {
            Some(s) if s["aktiv"] == false => { self.ok(b, "text_website_schutz_setzen", json!({ "id": id, "entfernen": true })).await; }
            Some(s) if s.get("passwort").is_some() => { self.ok(b, "text_website_schutz_setzen", json!({ "id": id, "passwort": s["passwort"] })).await; }
            _ => {}
        }
        let w = self.ok(b, "website_lesen", json!({})).await;
        w["seiten"].as_array().unwrap().iter().find(|s| s["id"] == id.as_str()).expect("die Seite im Entwurf").clone()
    }
}

/// Blöcke für einen Text: Bausteine der alten Seiten (ohne `text`) im Format der Texte, Blöcke der
/// Texte wie sie sind. Bausteine ohne Kennung bekommen eine.
pub fn textbloecke(v: Value) -> Value {
    let liste = v.as_array().cloned().unwrap_or_default();
    if liste.iter().all(|b| b.get("text").is_some()) { return Value::Array(liste); }
    let alt: Vec<publisher::website::stand::Baustein> = liste
        .into_iter()
        .enumerate()
        .map(|(i, mut b)| {
            if b.get("id").is_none() { b["id"] = json!(format!("b{i}")); }
            serde_json::from_value(b).expect("ein Baustein")
        })
        .collect();
    publisher::website::bausteine::aus_seite(&alt, "E-Mail")
}

/// Website-Grunddaten wie nach der Einrichtung: Name, Deutsch, Adresse, Kurzbeschreibung.
pub async fn website_eingerichtet(s: &Testserver, name: &str, beschreibung: &str) {
    publisher::website::grundeinstellungen(&s.z, name, "de", Some("https://beispiel.example.org/"), Some(beschreibung), true)
        .await
        .expect("grundeinstellungen");
}

/// Frische Website mit Grunddaten und ein Browser: die Einrichtung der meisten Testdateien.
pub async fn eingerichtet(website: &str, beschreibung: &str) -> (Testserver, Browser) {
    let s = starten().await;
    website_eingerichtet(&s, website, beschreibung).await;
    (s, Browser::default())
}

/// Die Einträge des Protokolls zu einem Befehl: `(objekt, ergebnis, code)` in ihrer Reihenfolge.
pub async fn protokoll(s: &Testserver, name: &str) -> Vec<(Option<String>, String, Option<String>)> {
    sqlx::query_as("SELECT objekt, ergebnis, code FROM protokoll WHERE name = $1 ORDER BY nummer")
        .bind(name)
        .fetch_all(&s.z.db)
        .await
        .unwrap()
}

/// Legt ein Medium direkt in der Datenbank an. Inhalt gibt es nicht in der Ablage; `sha256` folgt
/// aus der Kennung.
pub async fn medium_roh(s: &Testserver, name: &str, typ: &str) -> uuid::Uuid {
    let id = uuid::Uuid::new_v4();
    let sha = format!("{:064x}", id.as_u128());
    sqlx::query("INSERT INTO medien (id, name, sha256, typ, groesse) VALUES ($1, $2, $3, $4, 10)")
        .bind(id)
        .bind(name)
        .bind(&sha)
        .bind(typ)
        .execute(&s.z.db)
        .await
        .expect("Medium");
    id
}
