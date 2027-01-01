//! Cloudflare Pages für Tests: die Schnittstelle, die `schaufenster::cloudflare` benutzt, als
//! HTTPS-Server auf 127.0.0.1 mit einer Test-CA. Er hält Projekte, Inhalte und Veröffentlichungen im
//! Speicher, prüft Token und Erlaubnis und merkt sich jede Anfrage. Nichts erreicht das echte
//! Cloudflare.

#![allow(dead_code)]

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use publisher::schaufenster::pruefung::Testnetz;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use tokio::net::{TcpListener, TcpStream};

pub const KONTO: &str = "0123456789abcdef0123456789abcdef";
pub const TOKEN: &str = "nur-fuer-den-test-abcdefghijklmnop";
/// Ein Token, das nur lesen darf.
pub const NUR_LESEN: &str = "nur-lesen-fuer-den-test-abcdefghij";

/// Eine Veröffentlichung, wie sie ankam.
#[derive(Clone, Debug)]
pub struct Veroeffentlichung {
    pub projekt: String,
    pub zweig: String,
    /// Pfad → Inhalt.
    pub dateien: BTreeMap<String, Vec<u8>>,
    pub koepfe: String,
}

#[derive(Default)]
pub struct Lage {
    pub projekte: BTreeMap<String, Value>,
    pub inhalte: BTreeMap<String, Vec<u8>>,
    pub typen: BTreeMap<String, String>,
    pub veroeffentlicht: Vec<Veroeffentlichung>,
    /// Kennungen der Veröffentlichungen, die es noch gibt.
    pub vorhanden: Vec<String>,
    /// So viele der nächsten Löschungen scheitern.
    pub loeschen_scheitert: u32,
    /// Methode und Pfad jeder Anfrage.
    pub anfragen: Vec<String>,
    /// Zahl der Inhalte je Hochladen.
    pub hochgeladen: Vec<usize>,
    /// So viele der nächsten Anfragen enden mit 503.
    pub gestoert: u32,
    /// So viele der nächsten Uploads finden die Erlaubnis abgelaufen.
    pub abgelaufen: u32,
    /// Das Umschalten der nächsten Veröffentlichung scheitert.
    pub scheitert: bool,
    /// So viele Dateien erlaubt das Konto.
    pub dateien_erlaubt: Option<u64>,
    erlaubnisse: u32,
}

pub struct Cloudflare {
    pub lage: Arc<Mutex<Lage>>,
    port: u16,
    ca_der: Vec<u8>,
    aufgabe: tokio::task::JoinHandle<()>,
}

impl Drop for Cloudflare {
    fn drop(&mut self) { self.aufgabe.abort(); }
}

struct Tls {
    tcp: TcpListener,
    tls: tokio_rustls::TlsAcceptor,
}

impl axum::serve::Listener for Tls {
    type Io = tokio_rustls::server::TlsStream<TcpStream>;
    type Addr = SocketAddr;
    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            let Ok((s, a)) = self.tcp.accept().await else { continue };
            if let Ok(s) = self.tls.accept(s).await { return (s, a); }
        }
    }
    fn local_addr(&self) -> std::io::Result<SocketAddr> { self.tcp.local_addr() }
}

type Z = Arc<Mutex<Lage>>;

fn gut(v: Value) -> Response { Json(json!({ "success": true, "errors": [], "messages": [], "result": v })).into_response() }
fn schlecht(status: u16, code: i64, text: &str) -> Response { (StatusCode::from_u16(status).unwrap(), Json(json!({ "success": false, "errors": [{ "code": code, "message": text }], "messages": [], "result": null }))).into_response() }

fn ausweis(h: &HeaderMap) -> &str { h.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or_default() }

/// Vor jeder Anfrage: merken, Störung, Token.
fn eingang(z: &Z, m: &Method, u: &Uri, h: &HeaderMap, lesend: bool) -> Option<Response> {
    let mut l = z.lock().unwrap();
    l.anfragen.push(format!("{m} {}", u.path().trim_start_matches("/client/v4")));
    assert!(!u.to_string().contains(TOKEN), "das Token steht nie in der Adresse");
    if l.gestoert > 0 {
        l.gestoert -= 1;
        return Some(schlecht(503, 0, "gerade nicht"));
    }
    let a = ausweis(h);
    if a == TOKEN || (lesend && a == NUR_LESEN) { None } else { Some(schlecht(403, 10000, "Authentication error")) }
}

/// Vor jedem Zugriff auf Inhalte: Hier gilt die Erlaubnis, nicht das Token.
fn mit_erlaubnis(z: &Z, m: &Method, u: &Uri, h: &HeaderMap) -> Option<Response> {
    let mut l = z.lock().unwrap();
    l.anfragen.push(format!("{m} {}", u.path().trim_start_matches("/client/v4")));
    if l.gestoert > 0 {
        l.gestoert -= 1;
        return Some(schlecht(503, 0, "gerade nicht"));
    }
    if l.abgelaufen > 0 && u.path().ends_with("/upload") {
        l.abgelaufen -= 1;
        return Some(schlecht(400, 8_000_013, "expired"));
    }
    if ausweis(h).starts_with("kopf.") { None } else { Some(schlecht(401, 8_000_013, "Authorization failed")) }
}

async fn projekt(State(z): State<Z>, Path((konto, name)): Path<(String, String)>, m: Method, u: Uri, h: HeaderMap) -> Response {
    if let Some(r) = eingang(&z, &m, &u, &h, true) { return r; }
    let l = z.lock().unwrap();
    match l.projekte.get(&name).filter(|_| konto == KONTO) { Some(p) => gut(p.clone()), None => schlecht(404, 8_000_007, "Project not found") }
}

async fn projekt_anlegen(State(z): State<Z>, Path(_): Path<String>, m: Method, u: Uri, h: HeaderMap, Json(v): Json<Value>) -> Response {
    if let Some(r) = eingang(&z, &m, &u, &h, false) { return r; }
    let name = v["name"].as_str().unwrap().to_string();
    let p = projekt_json(&name, v["production_branch"].as_str().unwrap());
    z.lock().unwrap().projekte.insert(name, p.clone());
    gut(p)
}

/// Ein leeres Projekt, wie Cloudflare es beschreibt.
pub fn projekt_json(name: &str, zweig: &str) -> Value {
    json!({ "name": name, "subdomain": format!("{name}.pages.dev"), "production_branch": zweig, "domains": [format!("{name}.pages.dev")], "source": null, "canonical_deployment": null })
}

async fn erlaubnis(State(z): State<Z>, Path(_): Path<(String, String)>, m: Method, u: Uri, h: HeaderMap) -> Response {
    if let Some(r) = eingang(&z, &m, &u, &h, false) { return r; }
    let mut l = z.lock().unwrap();
    l.erlaubnisse += 1;
    let inhalt = match l.dateien_erlaubt { Some(n) => json!({ "max_file_count_allowed": n }), None => json!({}) };
    gut(json!({ "jwt": format!("kopf.{}.{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(inhalt.to_string()), l.erlaubnisse) }))
}

async fn fehlen(State(z): State<Z>, m: Method, u: Uri, h: HeaderMap, Json(v): Json<Value>) -> Response {
    if let Some(r) = mit_erlaubnis(&z, &m, &u, &h) { return r; }
    let l = z.lock().unwrap();
    gut(json!(v["hashes"].as_array().unwrap().iter().filter(|k| !l.inhalte.contains_key(k.as_str().unwrap())).collect::<Vec<_>>()))
}

async fn inhalte(State(z): State<Z>, m: Method, u: Uri, h: HeaderMap, Json(v): Json<Value>) -> Response {
    if let Some(r) = mit_erlaubnis(&z, &m, &u, &h) { return r; }
    let mut l = z.lock().unwrap();
    let liste = v.as_array().unwrap();
    l.hochgeladen.push(liste.len());
    for d in liste {
        assert_eq!(d["base64"], true);
        let k = d["key"].as_str().unwrap().to_string();
        assert!(k.len() == 32 && k.bytes().all(|b| b.is_ascii_hexdigit()));
        l.typen.insert(k.clone(), d["metadata"]["contentType"].as_str().unwrap().into());
        l.inhalte.insert(k, base64::engine::general_purpose::STANDARD.decode(d["value"].as_str().unwrap()).unwrap());
    }
    gut(Value::Null)
}

async fn vermerken(State(z): State<Z>, m: Method, u: Uri, h: HeaderMap, Json(_): Json<Value>) -> Response { mit_erlaubnis(&z, &m, &u, &h).unwrap_or_else(|| gut(Value::Null)) }

/// Ein Feld aus `multipart/form-data`.
fn feld(koerper: &str, grenze: &str, name: &str) -> Option<String> {
    koerper.split(&format!("--{grenze}")).find(|t| t.contains(&format!("name=\"{name}\""))).and_then(|t| t.split_once("\r\n\r\n")).map(|(_, w)| w.strip_suffix("\r\n").unwrap_or(w).to_string())
}

async fn veroeffentlichen(State(z): State<Z>, Path((_, name)): Path<(String, String)>, m: Method, u: Uri, h: HeaderMap, b: Bytes) -> Response {
    if let Some(r) = eingang(&z, &m, &u, &h, false) { return r; }
    let typ = h["content-type"].to_str().unwrap();
    let grenze = typ.strip_prefix("multipart/form-data; boundary=").unwrap();
    let b = std::str::from_utf8(&b).unwrap();
    let manifest: BTreeMap<String, String> = serde_json::from_str(&feld(b, grenze, "manifest").unwrap()).unwrap();
    let mut l = z.lock().unwrap();
    let mut dateien = BTreeMap::new();
    for (pfad, k) in manifest {
        assert!(pfad.starts_with('/'));
        let Some(i) = l.inhalte.get(&k) else { return schlecht(400, 8_000_000, "An asset is missing") };
        dateien.insert(pfad[1..].to_string(), i.clone());
    }
    l.veroeffentlicht.push(Veroeffentlichung { projekt: name.clone(), zweig: feld(b, grenze, "branch").unwrap(), dateien, koepfe: feld(b, grenze, "_headers").unwrap() });
    let id = format!("v-{}", l.veroeffentlicht.len());
    l.vorhanden.push(id.clone());
    gut(json!({ "id": id, "latest_stage": { "name": "queued", "status": "active" } }))
}

async fn nachsehen(State(z): State<Z>, Path((_, name, id)): Path<(String, String, String)>, m: Method, u: Uri, h: HeaderMap) -> Response {
    if let Some(r) = eingang(&z, &m, &u, &h, true) { return r; }
    let mut l = z.lock().unwrap();
    let scheitert = std::mem::take(&mut l.scheitert);
    if !scheitert { l.projekte.get_mut(&name).unwrap()["canonical_deployment"] = json!({ "id": id }); }
    gut(json!({ "id": id, "latest_stage": { "name": "deploy", "status": if scheitert { "failure" } else { "success" } } }))
}

async fn loeschen(State(z): State<Z>, Path((_, name, id)): Path<(String, String, String)>, m: Method, u: Uri, h: HeaderMap) -> Response {
    if let Some(r) = eingang(&z, &m, &u, &h, false) { return r; }
    let mut l = z.lock().unwrap();
    assert_ne!(l.projekte[&name]["canonical_deployment"]["id"], id.as_str(), "nie die, die Besucher sehen");
    if l.loeschen_scheitert > 0 {
        l.loeschen_scheitert -= 1;
        return schlecht(400, 1, "geht nicht");
    }
    let vorher = l.vorhanden.len();
    l.vorhanden.retain(|x| *x != id);
    if l.vorhanden.len() < vorher { gut(Value::Null) } else { schlecht(404, 8_000_009, "Deployment not found") }
}

impl Cloudflare {
    pub async fn starten() -> Cloudflare {
        let (ca_der, zert, schluessel) = super::http::zertifikate(&[publisher::schaufenster::cloudflare::RECHNER]);
        #[allow(deprecated)]
        let anbieter = Arc::new(rustls::crypto::ring::default_provider());
        let tls = rustls::ServerConfig::builder_with_provider(anbieter)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![zert.into()], rustls::pki_types::PrivateKeyDer::Pkcs8(schluessel.into()))
            .unwrap();
        let tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = tcp.local_addr().unwrap().port();
        let lage = Z::default();
        let r = Router::new()
            .route("/client/v4/accounts/{konto}/pages/projects", post(projekt_anlegen))
            .route("/client/v4/accounts/{konto}/pages/projects/{name}", get(projekt))
            .route("/client/v4/accounts/{konto}/pages/projects/{name}/upload-token", get(erlaubnis))
            .route("/client/v4/accounts/{konto}/pages/projects/{name}/deployments", post(veroeffentlichen))
            .route("/client/v4/accounts/{konto}/pages/projects/{name}/deployments/{id}", get(nachsehen).delete(loeschen))
            .route("/client/v4/pages/assets/check-missing", post(fehlen))
            .route("/client/v4/pages/assets/upload", post(inhalte))
            .route("/client/v4/pages/assets/upsert-hashes", post(vermerken))
            .layer(DefaultBodyLimit::max(64 * 1024 * 1024))
            .with_state(lage.clone());
        let l = Tls { tcp, tls: tokio_rustls::TlsAcceptor::from(Arc::new(tls)) };
        let aufgabe = tokio::spawn(async move { axum::serve(l, r).await.unwrap() });
        Cloudflare { lage, port, ca_der, aufgabe }
    }

    pub fn netz(&self) -> Testnetz { Testnetz { ca_der: self.ca_der.clone(), ip: IpAddr::V4(Ipv4Addr::LOCALHOST), https_port: self.port, http_port: self.port } }

    /// Ein leeres Projekt wie nach dem Anlegen bei Cloudflare.
    pub fn projekt(&self, name: &str) { self.lage.lock().unwrap().projekte.insert(name.into(), projekt_json(name, "main")); }

    /// Ändert ein Feld eines Projekts.
    pub fn projekt_setzen(&self, name: &str, feld: &str, wert: Value) { self.lage.lock().unwrap().projekte.get_mut(name).unwrap()[feld] = wert; }

    pub fn anfragen(&self) -> Vec<String> { std::mem::take(&mut self.lage.lock().unwrap().anfragen) }

    pub fn letzte(&self) -> Veroeffentlichung { self.lage.lock().unwrap().veroeffentlicht.last().cloned().expect("eine Veröffentlichung") }

    pub fn anzahl(&self) -> usize { self.lage.lock().unwrap().veroeffentlicht.len() }
}
