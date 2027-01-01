//! Cloudflare Pages als Ziel der Veröffentlichung, statt eines Webspace mit SFTP
//! (docs/SICHERHEIT.md › 6.6).
//!
//! **Verbinden** ([`verbinden`]): Konto-ID, Projekt und ein API-Token mit dem Recht „Cloudflare Pages:
//! Bearbeiten“. Die Werkstatt fragt das Projekt ab und holt zur Probe die Erlaubnis zum Hochladen;
//! erst dann merkt sie sich die Angaben, das Token nur im Schlüsselbund. Fehlt das Projekt, legt sie es
//! auf Wunsch an. Zeigt es schon eine andere Website, ersetzt sie diese nur nach Bestätigung.
//!
//! **Übertragen** ([`lauf`]) ist ein Lauf wie beim Webspace: Jeder Weg führt durch
//! `hochladen::hochladen_gesperrt`, also geht auch hier nur hinaus, was das signierte `stand.json`
//! nennt, und jede Datei wird gegen ihre Prüfsumme geprüft. Cloudflare nennt die Dateien, die ihm
//! fehlen; nur sie gehen hinaus. Dann legt die Werkstatt eine Veröffentlichung an: die Liste aller
//! Pfade und `_headers` mit denselben Sicherheitsköpfen wie in `.htaccess`. Cloudflare schaltet sie
//! als Ganzes um. Frühere Veröffentlichungen behält es unter eigenen Adressen; damit Zurückgezogenes
//! auch dort verschwindet, löscht die Werkstatt danach die, die sie selbst angelegt hat ([`aufraeumen`]).
//!
//! **Was Cloudflare nicht kann,** bietet Publisher dort nicht an (Sicherheitsregel 8): kein Briefkasten
//! (kein PHP), kein Passwort für die ganze Website (kein `.htpasswd`), keine Notfallsicherung (es gibt
//! keinen Ort, der nicht öffentlich ist), kein Abgleich (niemand außer dem Konto kann eine
//! Veröffentlichung ändern). `.htaccess` bleibt hier, denn Cloudflare lieferte sie nur als Text aus.
//!
//! **Schnittstelle.** Das Projekt und die Veröffentlichung sind dokumentiert; den Weg der Dateien
//! (`upload-token`, `assets/…`) geht Cloudflares eigenes Werkzeug `wrangler` genauso. Es gibt nur einen
//! Rechner ([`RECHNER`]), nur HTTPS, keine Weiterleitung. Das Token steht nur im Kopf
//! `Authorization`, nie in einer Adresse, Meldung oder im Protokoll.

use super::hochladen::{self, Bericht, Ort};
use super::pruefung;
use crate::befehle::{arg, arg_opt, Kontext};
use crate::db::JETZT;
use crate::fehler::{Ergebnis, Fehler, FREMDER_DIENST};
use crate::statik::{self, htaccess, vorschau};
use crate::web::Status;
use axum::body::Bytes;
use axum::http::StatusCode;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use reqwest::Method;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;
use zeroize::Zeroizing;

/// Name des API-Tokens im Schlüsselbund.
pub const TOKEN: &str = "cloudflare-token";
/// Der einzige Rechner, den dieser Bereich fragt.
pub const RECHNER: &str = "api.cloudflare.com";
const API: &str = "https://api.cloudflare.com/client/v4";

/// So lange darf der Aufbau der Verbindung dauern.
const VERBINDEN: Duration = Duration::from_secs(15);
/// So lange darf Cloudflare schweigen, ehe die Anfrage endet.
const LESEN: Duration = Duration::from_secs(60);
/// So lange darf eine Anfrage höchstens dauern (ein Paket Dateien über eine langsame Leitung).
const FRIST: Duration = Duration::from_secs(15 * 60);
/// So viel liest die Werkstatt von einer Antwort höchstens.
const ANTWORT_MAX: usize = 16 * 1024 * 1024;
/// So groß darf eine Datei bei Cloudflare Pages sein.
pub const DATEI_MAX: u64 = 25 * 1024 * 1024;
/// So viele Dateien nimmt Cloudflare Pages, wenn die Erlaubnis keine Zahl nennt.
const DATEIEN_MAX: u64 = 20_000;
/// So viele Bytes und Dateien gehen in einer Anfrage hinaus (Cloudflare nimmt höchstens 40 MiB).
const PAKET_BYTES: u64 = 30 * 1024 * 1024;
const PAKET_DATEIEN: usize = 500;
/// So oft versucht die Werkstatt eine Anfrage, wenn Cloudflare gerade nicht kann.
const VERSUCHE: u32 = 4;
/// So oft fragt sie nach, ob eine Veröffentlichung fertig ist (dazwischen [`Netz::pause`]).
const NACHFRAGEN: u32 = 30;
/// Cloudflares Nummer für eine abgelaufene Erlaubnis zum Hochladen.
const ERLAUBNIS_ABGELAUFEN: i64 = 8_000_013;
/// Cloudflares Nummer für „Das Projekt gibt es nicht“.
const PROJEKT_FEHLT: i64 = 8_000_007;

// ------------------------------------------------------------ Zeile

/// Die Zeile `cloudflare` (eine je Website).
#[derive(sqlx::FromRow, Clone, Debug)]
pub struct Zeile {
    pub konto: String,
    pub projekt: String,
    pub zweig: String,
    pub adresse: String,
    pub domains: String,
    pub eigene: String,
    pub online: Option<String>,
    pub verbunden: String,
}

impl Zeile {
    fn domains(&self) -> Vec<String> { serde_json::from_str(&self.domains).unwrap_or_default() }
    fn eigene(&self) -> Vec<String> { serde_json::from_str(&self.eigene).unwrap_or_default() }
}

pub async fn zeile(z: &Status) -> Ergebnis<Option<Zeile>> {
    Ok(sqlx::query_as::<_, Zeile>("SELECT konto, projekt, zweig, adresse, domains, eigene, online, verbunden FROM cloudflare WHERE id = 1").fetch_optional(&z.db).await?)
}

/// Was die Oberfläche zeigt (`cloudflare` in `webspace_lesen`), ohne das Token.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Uebersicht {
    konto: String,
    projekt: String,
    adresse: String,
    domains: Vec<String>,
    verbunden: String,
    online: Option<String>,
    /// Unter dieser Adresse sehen Besucher die Website: die der Grunddaten, wenn das Projekt sie als
    /// Domain hat, sonst die feste.
    oeffentlich: String,
    /// Die Adresse der Grunddaten ist noch keine Domain des Projekts.
    domain_fehlt: bool,
    /// Ist das Token im Schlüsselbund dieses Rechners?
    token_gemerkt: bool,
}

pub async fn uebersicht(z: &Status) -> Ergebnis<Option<Uebersicht>> {
    let Some(w) = zeile(z).await? else { return Ok(None) };
    let grund: String = sqlx::query_scalar("SELECT adresse FROM website WHERE id = 1").fetch_one(&z.db).await?;
    let domains = w.domains();
    let passt = domains.contains(&grund);
    let token_gemerkt = match crate::werkstatt::website_id(&z.db).await? { Some(id) => z.konfig.schluesselbund.lesen(id, TOKEN).await?.is_some(), None => false };
    Ok(Some(Uebersicht {
        oeffentlich: if passt { grund.clone() } else { w.adresse.clone() },
        domain_fehlt: !grund.is_empty() && !passt && grund != w.adresse,
        konto: w.konto,
        projekt: w.projekt,
        adresse: w.adresse,
        domains,
        verbunden: w.verbunden,
        online: w.online,
        token_gemerkt,
    }))
}

/// `https://<adresse>/`, wenn Cloudflare die Website schon zeigt (`werkstatt_website_ansehen`).
/// `None`: Diese Website geht nicht zu Cloudflare.
pub async fn oeffentliche_adresse(z: &Status) -> Ergebnis<Option<String>> {
    let Some(u) = uebersicht(z).await? else { return Ok(None) };
    if u.online.is_none() {
        return Err(Fehler::neu(StatusCode::CONFLICT, "nicht_online", "Die Website ist noch nicht online: Veröffentliche sie zuerst."));
    }
    let sauber = !u.oeffentlich.is_empty() && u.oeffentlich.chars().all(|c| c.is_ascii_alphanumeric() || ".-".contains(c));
    if !sauber { return Err(Fehler::konflikt("Die Adresse der Website ist ungültig. Prüfe sie unter Website › Angaben.")); }
    Ok(Some(format!("https://{}/", u.oeffentlich)))
}

/// Warum eine Website mit Passwort nicht zu Cloudflare Pages geht.
pub fn mit_passwort() -> Fehler {
    Fehler::konflikt("Cloudflare Pages kann kein Passwort für die ganze Website verlangen: Sie stünde offen im Netz. Nimm einen Webspace mit SFTP, oder nimm das Passwort unter Website › Angaben heraus. Einzelne Beiträge und Seiten kannst du auch hier mit einem Passwort verschlüsseln.")
        .mit_details(json!({ "grund": "passwort" }))
}

fn schon_cloudflare() -> Fehler {
    Fehler::neu(StatusCode::CONFLICT, "cloudflare_verbunden", "Diese Website geht zu Cloudflare Pages. Trenne Cloudflare unter Website › Webspace, bevor du einen Webspace verbindest.")
}

/// Ein Webspace lässt sich nur verbinden, solange die Website nicht zu Cloudflare geht.
pub(super) async fn frei_fuer_webspace(z: &Status) -> Ergebnis<()> { if zeile(z).await?.is_some() { Err(schon_cloudflare()) } else { Ok(()) } }

// ------------------------------------------------------------ Eingaben

/// Die Konto-ID: 32 Zeichen aus 0 bis 9 und a bis f. Wer die Adresse seiner Seite bei Cloudflare
/// einfügt (`https://dash.cloudflare.com/<konto>/…`), meint die ID darin.
fn konto_lesen(eingabe: &str) -> Ergebnis<String> {
    let e = eingabe.trim();
    let e = e.strip_prefix("https://dash.cloudflare.com/").map_or(e, |r| r.split(['/', '?', '#']).next().unwrap_or_default()).to_ascii_lowercase();
    if e.len() == 32 && e.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) { return Ok(e); }
    Err(Fehler::ungueltig("Die Konto-ID hat 32 Zeichen aus 0 bis 9 und a bis f. Sie steht bei Cloudflare unter „Workers und Pages“ rechts als „Account ID“.").mit_details(json!({ "feld": "konto" })))
}

/// Der Name eines Projekts, wie Cloudflare ihn nimmt.
fn projekt_pruefen(eingabe: &str) -> Ergebnis<String> {
    let p = eingabe.trim().to_ascii_lowercase();
    let gut = (1..=58).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') && !p.starts_with('-') && !p.ends_with('-');
    if gut { return Ok(p); }
    Err(Fehler::ungueltig("Der Name des Projekts hat höchstens 58 Zeichen: Kleinbuchstaben ohne Umlaute, Ziffern und Bindestriche, am Anfang und Ende kein Bindestrich.").mit_details(json!({ "feld": "projekt" })))
}

/// Ein API-Token passt in einen Kopf und enthält keine Leerzeichen.
fn token_pruefen(eingabe: Zeroizing<String>) -> Ergebnis<Zeroizing<String>> {
    let t = Zeroizing::new(eingabe.trim().to_string());
    if (20..=512).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_graphic()) { return Ok(t); }
    Err(Fehler::ungueltig("Das sieht nicht wie ein API-Token aus. Kopiere es bei Cloudflare vollständig; es erscheint dort nur einmal.").mit_details(json!({ "feld": "token" })))
}

// ------------------------------------------------------------ Netz

/// Warum Cloudflare eine Anfrage nicht erfüllt hat.
#[derive(Debug)]
enum Absage {
    /// Keine oder keine brauchbare Antwort: Code und Satz für die Oberfläche.
    Netz(&'static str, String),
    /// Eine Antwort mit Fehler: Status, Cloudflares Nummer und Satz (Text von außen).
    Antwort { status: u16, nummer: Option<i64>, text: String },
}

impl Absage {
    fn nummer(&self) -> Option<i64> { if let Absage::Antwort { nummer, .. } = self { *nummer } else { None } }

    /// Lohnt ein neuer Versuch? Nicht erreichbar, überlastet oder gestört.
    fn voruebergehend(&self) -> bool {
        match self {
            Absage::Netz(code, _) => *code != "cloudflare_zertifikat",
            Absage::Antwort { status, .. } => *status == 429 || *status >= 500,
        }
    }

    fn projekt_fehlt(&self) -> bool { self.nummer() == Some(PROJEKT_FEHLT) || matches!(self, Absage::Antwort { status: 404, .. }) }

    fn fehler(self) -> Fehler {
        match self {
            Absage::Netz(code, text) => Fehler::neu(FREMDER_DIENST, code, text),
            Absage::Antwort { status: 401 | 403, .. } | Absage::Antwort { status: 400, nummer: Some(6003 | 6111 | 9106 | 9109 | 10000), .. } => Fehler::neu(
                FREMDER_DIENST,
                "cloudflare_token",
                "Cloudflare lehnt das API-Token ab. Es braucht das Recht „Cloudflare Pages: Bearbeiten“ für dieses Konto und darf nicht abgelaufen sein. Lege bei Cloudflare ein neues an und verbinde neu.",
            )
            .mit_details(json!({ "feld": "token" })),
            a if a.projekt_fehlt() => Fehler::neu(FREMDER_DIENST, "cloudflare_projekt_fehlt", "Dieses Projekt gibt es in deinem Konto bei Cloudflare nicht. Prüfe Konto-ID und Namen."),
            Absage::Antwort { status, text, .. } => {
                let grund = if text.is_empty() { format!("Status {status}") } else { text };
                Fehler::neu(FREMDER_DIENST, "cloudflare_abgelehnt", format!("Cloudflare hat abgelehnt: {grund}"))
            }
        }
    }
}

/// Ein Satz von außen: ohne Steuerzeichen, höchstens 200 Zeichen.
fn fremder_text(t: &str) -> String { t.chars().filter(|c| !c.is_control()).take(200).collect::<String>().trim().to_string() }

/// Fragt Cloudflares Schnittstelle.
struct Netz {
    client: reqwest::Client,
    /// Im Testnetz warten die Pausen Millisekunden statt Sekunden.
    test: bool,
}

impl Netz {
    /// Bei ausgeschalteter Website-Funktion 409 `website_aus`, wie jede Verbindung der Werkstatt.
    fn neu(z: &Status) -> Ergebnis<Netz> {
        z.website_noetig()?;
        pruefung::rustls_einrichten();
        let testnetz = pruefung::testnetz(z);
        let mut b = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .https_only(true)
            .connect_timeout(VERBINDEN)
            .read_timeout(LESEN)
            .timeout(FRIST)
            .user_agent(concat!("SlowAutomaticsPublisher/", env!("CARGO_PKG_VERSION")))
            .no_proxy();
        if let Some(t) = &testnetz {
            let ca = reqwest::Certificate::from_der(&t.ca_der).map_err(|e| Fehler::intern(format!("Test-CA: {e}")))?;
            b = b.tls_certs_only([ca]).resolve(RECHNER, std::net::SocketAddr::new(t.ip, t.https_port));
        }
        Ok(Netz { client: b.build().map_err(|e| Fehler::intern(format!("HTTPS lässt sich nicht einrichten: {e}")))?, test: testnetz.is_some() })
    }

    /// Wartet vor dem nächsten Versuch: 1, 2, 4, dann je 8 s.
    async fn pause(&self, versuch: u32) {
        let s = 1u64 << versuch.min(3);
        tokio::time::sleep(if self.test { Duration::from_millis(s) } else { Duration::from_secs(s) }).await;
    }

    /// Eine Anfrage; `ausweis` ist das Token oder die Erlaubnis zum Hochladen. Gibt `result` zurück.
    async fn einmal(&self, art: &Method, pfad: &str, ausweis: &str, koerper: Option<&(String, Bytes)>) -> Result<Value, Absage> {
        let mut a = self.client.request(art.clone(), format!("{API}{pfad}")).bearer_auth(ausweis);
        if let Some((typ, bytes)) = koerper { a = a.header(reqwest::header::CONTENT_TYPE, typ).body(bytes.clone()); }
        let mut r = a.send().await.map_err(netzfehler)?;
        let status = r.status().as_u16();
        let mut roh = Vec::new();
        while let Some(c) = r.chunk().await.map_err(netzfehler)? {
            if roh.len() + c.len() > ANTWORT_MAX { return Err(Absage::Netz("cloudflare_antwort", "Cloudflare hat unerwartet viel geantwortet. Publisher hat abgebrochen.".into())); }
            roh.extend_from_slice(&c);
        }
        let v: Value = serde_json::from_slice(&roh).unwrap_or(Value::Null);
        if (200..300).contains(&status) && v["success"] == json!(true) { return Ok(v["result"].clone()); }
        if (200..300).contains(&status) && v["success"] != json!(false) {
            return Err(Absage::Netz("cloudflare_antwort", "Cloudflare hat anders geantwortet als erwartet. Versuche es später noch einmal.".into()));
        }
        let erster = &v["errors"][0];
        Err(Absage::Antwort { status, nummer: erster["code"].as_i64(), text: fremder_text(erster["message"].as_str().unwrap_or_default()) })
    }

    /// Wie [`Netz::einmal`], mit Geduld: Kann Cloudflare gerade nicht, versucht sie es noch einmal.
    async fn fragen(&self, art: Method, pfad: &str, ausweis: &str, koerper: Option<(String, Bytes)>) -> Result<Value, Absage> {
        let mut versuch = 0;
        loop {
            match self.einmal(&art, pfad, ausweis, koerper.as_ref()).await {
                Err(a) if a.voruebergehend() && versuch + 1 < VERSUCHE => {
                    self.pause(versuch).await;
                    versuch += 1;
                }
                r => return r,
            }
        }
    }
}

fn netzfehler(e: reqwest::Error) -> Absage {
    if e.is_timeout() { return Absage::Netz("cloudflare_zeit", "Cloudflare hat nicht rechtzeitig geantwortet. Versuche es später noch einmal.".into()); }
    if let Some(t) = pruefung::zertifikat_fehler(&e) {
        return Absage::Netz("cloudflare_zertifikat", format!("Das Zertifikat von Cloudflare ist nicht gültig ({}). Publisher hat nichts gesendet.", fremder_text(&t)));
    }
    Absage::Netz("cloudflare_nicht_erreichbar", "Cloudflare ist nicht erreichbar. Prüfe die Verbindung ins Internet.".into())
}

fn json_koerper(v: &Value) -> Ergebnis<(String, Bytes)> { Ok(("application/json".into(), serde_json::to_vec(v)?.into())) }

// ------------------------------------------------------------ Projekt

/// Was die Werkstatt von einem Projekt braucht.
struct Projekt {
    zweig: String,
    adresse: String,
    domains: Vec<String>,
    /// Baut Cloudflare es selbst aus einem Git-Repository? Dann nimmt es keine Dateien an.
    git: bool,
    /// Zeigt es schon eine Website?
    belegt: bool,
}

impl Projekt {
    fn aus(v: &Value) -> Ergebnis<Projekt> {
        let unklar = || Fehler::neu(FREMDER_DIENST, "cloudflare_antwort", "Cloudflare hat das Projekt anders beschrieben als erwartet. Versuche es später noch einmal.");
        let rechner = |s: &str| !s.is_empty() && s.len() <= 253 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-');
        let adresse = v["subdomain"].as_str().filter(|s| rechner(s) && s.ends_with(".pages.dev")).ok_or_else(unklar)?.to_string();
        let zweig = v["production_branch"].as_str().filter(|s| !s.is_empty() && s.len() <= 255 && !s.chars().any(char::is_control)).ok_or_else(unklar)?.to_string();
        let domains = v["domains"].as_array().map(|l| l.iter().filter_map(Value::as_str).filter(|d| rechner(d) && *d != adresse).map(str::to_string).collect()).unwrap_or_default();
        Ok(Projekt { zweig, adresse, domains, git: v["source"].is_object(), belegt: v["canonical_deployment"].is_object() })
    }
}

fn projektpfad(konto: &str, projekt: &str) -> String { format!("/accounts/{konto}/pages/projects/{projekt}") }

/// Die Erlaubnis zum Hochladen (ein kurzlebiges JWT). Nur ein Token, das hochladen darf, bekommt sie.
async fn erlaubnis(n: &Netz, konto: &str, projekt: &str, token: &str) -> Result<Zeroizing<String>, Absage> {
    let v = n.fragen(Method::GET, &format!("{}/upload-token", projektpfad(konto, projekt)), token, None).await?;
    match v["jwt"].as_str().filter(|j| !j.is_empty() && j.bytes().all(|b| b.is_ascii_graphic())) {
        Some(j) => Ok(Zeroizing::new(j.to_string())),
        None => Err(Absage::Netz("cloudflare_antwort", "Cloudflare hat keine Erlaubnis zum Hochladen geschickt. Versuche es später noch einmal.".into())),
    }
}

/// Wie viele Dateien das Konto je Website erlaubt; die Erlaubnis nennt es (`max_file_count_allowed`).
fn dateien_erlaubt(jwt: &str) -> u64 {
    jwt.split('.')
        .nth(1)
        .and_then(|t| URL_SAFE_NO_PAD.decode(t.trim_end_matches('=')).ok())
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| v["max_file_count_allowed"].as_u64())
        .unwrap_or(DATEIEN_MAX)
}

// ------------------------------------------------------------ Befehle

/// `cloudflare_verbinden {konto, projekt, token?, anlegen?, ersetzen?}`: prüft Konto, Projekt und
/// Token und merkt sie sich. Ohne `token` gilt das gemerkte (nur für dasselbe Konto).
///
/// - Das Projekt fehlt: 424 `cloudflare_projekt_fehlt`; mit `anlegen` entsteht es.
/// - Cloudflare baut es aus Git: 409 `cloudflare_git`, denn dorthin lässt sich nichts hochladen.
/// - Es zeigt schon eine Website: 409 `cloudflare_belegt`; mit `ersetzen` weiter. Fremde
///   Veröffentlichungen löscht die Werkstatt nie, das Ersetzen lässt sich bei Cloudflare also zurücknehmen.
/// - Ein eingerichteter Webspace: 409 `webspace_verbunden`; eine angefangene Einrichtung vergisst sie.
pub async fn verbinden(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let z = &k.z;
    let konto = konto_lesen(&arg::<String>(a, "konto")?)?;
    let projekt = projekt_pruefen(&arg::<String>(a, "projekt")?)?;
    let neu = arg_opt::<String>(a, "token")?.map(Zeroizing::new).filter(|t| !t.trim().is_empty()).map(token_pruefen).transpose()?;
    let anlegen: bool = arg_opt(a, "anlegen")?.unwrap_or(false);
    let ersetzen: bool = arg_opt(a, "ersetzen")?.unwrap_or(false);
    let website = super::webspace::website(z).await?;
    let _sperre = super::sperren(z).await;
    let angefangen = super::webspace::zeile(z).await?;
    if angefangen.as_ref().is_some_and(|w| w.eingerichtet()) {
        return Err(Fehler::neu(StatusCode::CONFLICT, "webspace_verbunden", "Diese Website geht schon auf einen Webspace. Trenne ihn unter Website › Webspace, bevor du Cloudflare verbindest."));
    }
    let zugriff: String = sqlx::query_scalar("SELECT zugriff FROM website WHERE id = 1").fetch_one(&z.db).await?;
    if zugriff != "oeffentlich" { return Err(mit_passwort()); }
    let alt = zeile(z).await?;
    let token = match neu {
        Some(t) => t,
        None if alt.as_ref().is_some_and(|w| w.konto == konto) => token_lesen(z, website).await?,
        None => return Err(Fehler::ungueltig("Bitte gib das API-Token an.").mit_details(json!({ "feld": "token" }))),
    };

    let n = Netz::neu(z)?;
    let pfad = projektpfad(&konto, &projekt);
    let (p, angelegt) = match n.fragen(Method::GET, &pfad, &token, None).await {
        Ok(v) => (Projekt::aus(&v)?, false),
        Err(f) if f.projekt_fehlt() && anlegen => {
            let koerper = json_koerper(&json!({ "name": projekt, "production_branch": "main" }))?;
            (Projekt::aus(&n.fragen(Method::POST, &format!("/accounts/{konto}/pages/projects"), &token, Some(koerper)).await.map_err(Absage::fehler)?)?, true)
        }
        Err(f) => return Err(f.fehler()),
    };
    if p.git {
        return Err(Fehler::neu(StatusCode::CONFLICT, "cloudflare_git", "Dieses Projekt baut Cloudflare aus einem Git-Repository; dorthin lässt sich nichts hochladen. Nimm einen anderen Namen, dann legt Publisher ein eigenes Projekt an.").mit_details(json!({ "feld": "projekt" })));
    }
    let dasselbe = alt.as_ref().is_some_and(|w| w.konto == konto && w.projekt == projekt);
    if p.belegt && !dasselbe && !ersetzen {
        return Err(Fehler::neu(StatusCode::CONFLICT, "cloudflare_belegt", format!("Unter {} steht schon eine Website. Veröffentlichst du, ersetzt Publisher sie.", p.adresse)).mit_details(json!({ "adresse": p.adresse, "domains": p.domains })));
    }
    // Zur Probe: Ein Token, das nur lesen darf, fiele sonst erst beim Veröffentlichen auf.
    erlaubnis(&n, &konto, &projekt, &token).await.map_err(Absage::fehler)?;

    z.konfig.schluesselbund.setzen(website, TOKEN, Zeroizing::new(token.as_bytes().to_vec())).await?;
    let mut tx = crate::db::schreiben(&z.db).await?;
    if angefangen.is_some() {
        super::webspace::vergessen(z, &mut tx).await?;
        sqlx::query("DELETE FROM webspace").execute(&mut *tx).await?;
    }
    if !dasselbe { super::webspace::nichts_hochgeladen(z); }
    sqlx::query(crate::db::sql!(
        "INSERT INTO cloudflare (id, konto, projekt, zweig, adresse, domains) VALUES (1, $1, $2, $3, $4, $5) \
         ON CONFLICT (id) DO UPDATE SET konto = excluded.konto, projekt = excluded.projekt, zweig = excluded.zweig, adresse = excluded.adresse, \
         domains = excluded.domains, online = CASE WHEN $6 THEN online END, eigene = CASE WHEN $6 THEN eigene ELSE '[]' END, verbunden = {JETZT}"
    ))
    .bind(&konto)
    .bind(&projekt)
    .bind(&p.zweig)
    .bind(&p.adresse)
    .bind(serde_json::to_string(&p.domains)?)
    .bind(dasselbe)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    drop(_sperre);
    if angefangen.is_some() { statik::nachziehen(z).await; }
    Ok(json!({ "cloudflare": uebersicht(z).await?, "angelegt": angelegt }))
}

/// `cloudflare_trennen`: vergisst Konto und Projekt und entfernt das Token aus dem Schlüsselbund. Bei
/// Cloudflare bleibt alles, auch die Website und das Token; löschen kann es nur, wer dort angemeldet ist.
pub async fn trennen(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let _sperre = super::sperren(z).await;
    if let Some(w) = crate::werkstatt::website_id(&z.db).await? { z.konfig.schluesselbund.entfernen(w, TOKEN).await?; }
    let n = sqlx::query("DELETE FROM cloudflare").execute(&z.db).await?.rows_affected();
    if n > 0 { super::webspace::nichts_hochgeladen(z); }
    Ok(json!({ "getrennt": n > 0 }))
}

async fn token_lesen(z: &Status, website: uuid::Uuid) -> Ergebnis<Zeroizing<String>> {
    let fehlt = || Fehler::neu(StatusCode::CONFLICT, "cloudflare_token_fehlt", "Das API-Token für Cloudflare fehlt im Schlüsselbund dieses Rechners. Verbinde Cloudflare unter Website › Webspace neu.");
    let roh = z.konfig.schluesselbund.lesen(website, TOKEN).await?.ok_or_else(fehlt)?;
    Ok(Zeroizing::new(std::str::from_utf8(&roh).map_err(|_| fehlt())?.to_string()))
}

// ------------------------------------------------------------ Übertragen

/// Eine Datei auf dem Weg zu Cloudflare.
struct Datei {
    pfad: String,
    platte: PathBuf,
    groesse: u64,
    sha256: String,
    /// Cloudflares Kennung des Inhalts ([`kennung`]).
    kennung: String,
}

/// Die Kennung, unter der Cloudflare einen Inhalt führt, wie `wrangler` sie rechnet: BLAKE3 über den
/// Inhalt in Base64 und die Endung, davon die ersten 32 Zeichen.
fn kennung(inhalt: &[u8], pfad: &str) -> String {
    let name = pfad.rsplit('/').next().unwrap_or(pfad);
    let endung = name.rsplit_once('.').filter(|(stamm, _)| !stamm.is_empty()).map_or("", |(_, e)| e);
    let mut h = blake3::Hasher::new();
    h.update(STANDARD.encode(inhalt).as_bytes());
    h.update(endung.as_bytes());
    h.finalize().to_hex()[..32].to_string()
}

/// Liest eine Datei der Ausgabe und prüft sie gegen `stand.json`.
fn lesen(platte: &Path, pfad: &str, groesse: u64, sha256: &str) -> Ergebnis<Vec<u8>> {
    let b = std::fs::read(platte).map_err(|e| Fehler::intern(format!("Eine Datei der Ausgabe fehlt ({pfad}): {e}. Erzeuge die Website neu.")))?;
    if b.len() as u64 != groesse || statik::sha256(&b) != sha256 {
        return Err(Fehler::intern(format!("Eine Datei der Ausgabe hat sich verändert ({pfad}). Veröffentliche neu.")));
    }
    Ok(b)
}

/// Gehört der Pfad zu Cloudflare? Versteckte Dateien (`.htaccess`) nicht: Dort wirken sie nicht und
/// stünden als Text im Netz.
fn geht_hinaus(pfad: &str) -> bool { !pfad.split('/').any(|t| t.starts_with('.')) }

/// Teilt die Dateien auf Anfragen auf, jede höchstens [`PAKET_BYTES`] und [`PAKET_DATEIEN`] groß.
fn pakete<'a>(dateien: &[&'a Datei]) -> Vec<Vec<&'a Datei>> {
    let mut alle: Vec<Vec<&Datei>> = Vec::new();
    let mut voll = u64::MAX;
    for d in dateien {
        if voll.saturating_add(d.groesse) > PAKET_BYTES || alle.last().is_none_or(|p| p.len() >= PAKET_DATEIEN) {
            alle.push(Vec::new());
            voll = 0;
        }
        voll += d.groesse;
        if let Some(p) = alle.last_mut() { p.push(d); }
    }
    alle
}

/// Ein Formular (`multipart/form-data`) mit Feldern und der Datei `_headers`.
fn formular(felder: &[(&str, &str)], koepfe: &str) -> (String, Bytes) {
    let grenze = format!("publisher-{}", hex::encode(rand::random::<[u8; 24]>()));
    let mut b = Vec::new();
    for (name, wert) in felder { b.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{wert}\r\n").as_bytes()); }
    b.extend_from_slice(format!("--{grenze}\r\nContent-Disposition: form-data; name=\"_headers\"; filename=\"_headers\"\r\nContent-Type: text/plain\r\n\r\n{koepfe}\r\n--{grenze}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={grenze}"), b.into())
}

/// Die Erlaubnis zum Hochladen, die sich erneuert, wenn sie abläuft.
struct Hochlader<'a> {
    n: &'a Netz,
    w: &'a Zeile,
    token: &'a str,
    jwt: Zeroizing<String>,
}

impl Hochlader<'_> {
    async fn fragen(&mut self, pfad: &str, koerper: (String, Bytes)) -> Ergebnis<Value> {
        match self.n.fragen(Method::POST, pfad, &self.jwt, Some(koerper.clone())).await {
            Err(a) if a.nummer() == Some(ERLAUBNIS_ABGELAUFEN) || matches!(a, Absage::Antwort { status: 401 | 403, .. }) => {
                self.jwt = erlaubnis(self.n, &self.w.konto, &self.w.projekt, self.token).await.map_err(Absage::fehler)?;
                self.n.fragen(Method::POST, pfad, &self.jwt, Some(koerper)).await.map_err(Absage::fehler)
            }
            r => r.map_err(Absage::fehler),
        }
    }
}

/// Überträgt die Ausgabe in `basis` und wartet, bis Cloudflare sie zeigt. Nur aus
/// `hochladen::hochladen_gesperrt`, unter der Sperre des Webspace.
pub(super) async fn lauf(z: &Status, w: &Zeile, basis: &Path, b: &mut Bericht) -> Ergebnis<()> {
    // Noch einmal hier: Eine Website mit Passwort darf unter keinen Umständen offen hinaus.
    let zugriff: String = sqlx::query_scalar("SELECT zugriff FROM website WHERE id = 1").fetch_one(&z.db).await?;
    if zugriff != "oeffentlich" || basis.join("publisher").join(".htpasswd").exists() { return Err(mit_passwort()); }

    hochladen::melden(z, |p| p.schritt = "vergleichen");
    let web = basis.join("web");
    let (soll, _) = hochladen::soll_lesen(z, basis).await?;
    let soll: Vec<(String, u64, String)> = soll.into_iter().filter(|d| d.ort == Ort::Web && geht_hinaus(&d.pfad)).map(|d| (d.pfad, d.groesse, d.sha256)).collect();
    let zu_gross: Vec<&str> = soll.iter().filter(|(_, g, _)| *g > DATEI_MAX).map(|(p, ..)| p.as_str()).collect();
    if !zu_gross.is_empty() {
        return Err(Fehler::neu(StatusCode::PAYLOAD_TOO_LARGE, "cloudflare_zu_gross", format!("Cloudflare Pages nimmt keine Datei über 25 MiB: {}. Verkleinere sie, oder nimm einen Webspace mit SFTP.", zu_gross.iter().take(5).copied().collect::<Vec<_>>().join(", "))));
    }
    let koepfe = {
        let h = tokio::fs::read_to_string(web.join(".htaccess")).await?;
        let rahmen = vorschau::rahmen_aus(&h);
        htaccess::koepfe(&rahmen.iter().map(String::as_str).collect::<Vec<_>>())
    };
    let dateien: Vec<Datei> = tokio::task::spawn_blocking(move || {
        soll.into_iter()
            .map(|(pfad, groesse, sha256)| {
                let platte = web.join(&pfad);
                let kennung = kennung(&lesen(&platte, &pfad, groesse, &sha256)?, &pfad);
                Ok(Datei { pfad, platte, groesse, sha256, kennung })
            })
            .collect::<Ergebnis<_>>()
    })
    .await
    .map_err(|f| Fehler::intern(format!("Übertragung abgebrochen: {f}")))??;

    let website = super::webspace::website(z).await?;
    let token = token_lesen(z, website).await?;
    let n = Netz::neu(z)?;
    let jwt = erlaubnis(&n, &w.konto, &w.projekt, &token).await.map_err(Absage::fehler)?;
    let erlaubt = dateien_erlaubt(&jwt);
    if dateien.len() as u64 > erlaubt {
        return Err(Fehler::neu(StatusCode::PAYLOAD_TOO_LARGE, "cloudflare_zu_viele", format!("Die Website hat {} Dateien, dein Konto bei Cloudflare Pages erlaubt {erlaubt}. Nimm einen Webspace mit SFTP.", dateien.len())));
    }
    let mut h = Hochlader { n: &n, w, token: &token, jwt };

    // Welche Inhalte kennt Cloudflare noch nicht? Derselbe Inhalt geht nur einmal hinaus.
    let kennungen: BTreeSet<&str> = dateien.iter().map(|d| d.kennung.as_str()).collect();
    let alle = json!({ "hashes": kennungen });
    let fehlen: BTreeSet<String> = h.fragen("/pages/assets/check-missing", json_koerper(&alle)?).await?.as_array().map(|l| l.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    let mut gesehen = BTreeSet::new();
    let hoch: Vec<&Datei> = dateien.iter().filter(|d| fehlen.contains(&d.kennung) && gesehen.insert(d.kennung.as_str())).collect();
    b.unveraendert = dateien.len() - hoch.len();
    let gesamt: u64 = hoch.iter().map(|d| d.groesse).sum();
    hochladen::melden(z, |p| {
        p.schritt = "hochladen";
        p.dateien = hoch.len();
        p.bytes_gesamt = gesamt;
    });
    for paket in pakete(&hoch) {
        // Schaltet jemand die Website-Funktion aus, endet der Lauf vor dem nächsten Paket.
        z.website_noetig()?;
        let mut liste = Vec::with_capacity(paket.len());
        for d in &paket {
            let (platte, pfad, groesse, sha) = (d.platte.clone(), d.pfad.clone(), d.groesse, d.sha256.clone());
            let inhalt = tokio::task::spawn_blocking(move || lesen(&platte, &pfad, groesse, &sha)).await.map_err(|f| Fehler::intern(format!("Übertragung abgebrochen: {f}")))??;
            liste.push(json!({ "key": d.kennung, "value": STANDARD.encode(inhalt), "metadata": { "contentType": vorschau::medientyp(&d.pfad) }, "base64": true }));
        }
        h.fragen("/pages/assets/upload", json_koerper(&Value::Array(liste))?).await?;
        b.hochgeladen += paket.len();
        b.bytes += paket.iter().map(|d| d.groesse).sum::<u64>();
        let (erledigt, bytes) = (b.hochgeladen, b.bytes);
        hochladen::melden(z, |p| {
            p.erledigt = erledigt;
            p.bytes = bytes;
        });
    }
    // Merkt Cloudflare sich die Inhalte nicht, lädt nur der nächste Lauf mehr; dieser gelingt trotzdem.
    if let Err(f) = h.fragen("/pages/assets/upsert-hashes", json_koerper(&alle)?).await { tracing::warn!("Cloudflare: Inhalte nicht vermerkt: {}", f.text); }

    hochladen::melden(z, |p| p.schritt = "abschliessen");
    z.website_noetig()?;
    let liste: BTreeMap<String, &str> = dateien.iter().map(|d| (format!("/{}", d.pfad), d.kennung.as_str())).collect();
    let form = formular(&[("manifest", &serde_json::to_string(&liste)?), ("branch", &w.zweig)], &koepfe);
    let pfad = projektpfad(&w.konto, &w.projekt);
    // Ohne Wiederholung: Käme nur die Antwort nicht an, entstünde sonst eine zweite Veröffentlichung.
    let v = n.einmal(&Method::POST, &format!("{pfad}/deployments"), &token, Some(&form)).await.map_err(Absage::fehler)?;
    let mut eigene = w.eigene();
    if let Some(id) = kennung_der_veroeffentlichung(&v) { eigene.push(id); }
    eigene_merken(z, &eigene).await?;
    fertig_abwarten(&n, &pfad, &token, v).await?;
    aufraeumen(z, &n, &pfad, &token, eigene).await?;

    // Seit dem Verbinden kann eine Domain dazugekommen sein.
    let domains = match n.fragen(Method::GET, &pfad, &token, None).await {
        Ok(v) => Projekt::aus(&v).ok().map(|p| p.domains),
        Err(_) => None,
    };
    sqlx::query(crate::db::sql!("UPDATE cloudflare SET online = {JETZT}, domains = COALESCE($1, domains) WHERE id = 1"))
        .bind(domains.map(|d| serde_json::to_string(&d)).transpose()?)
        .execute(&z.db)
        .await?;
    Ok(())
}

fn kennung_der_veroeffentlichung(v: &Value) -> Option<String> {
    v["id"].as_str().filter(|i| !i.is_empty() && i.len() <= 64 && i.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')).map(str::to_string)
}

async fn eigene_merken(z: &Status, eigene: &[String]) -> Ergebnis<()> {
    sqlx::query("UPDATE cloudflare SET eigene = $1 WHERE id = 1").bind(serde_json::to_string(eigene)?).execute(&z.db).await?;
    Ok(())
}

/// Löscht alle eigenen Veröffentlichungen bis auf die letzte, die Besucher gerade sehen. Was sich
/// nicht löschen lässt, versucht der nächste Lauf wieder; die Übertragung gilt trotzdem.
async fn aufraeumen(z: &Status, n: &Netz, projekt: &str, token: &str, eigene: Vec<String>) -> Ergebnis<()> {
    let Some((letzte, fruehere)) = eigene.split_last() else { return Ok(()) };
    let mut bleibt = Vec::new();
    for id in fruehere {
        match n.fragen(Method::DELETE, &format!("{projekt}/deployments/{id}?force=true"), token, None).await {
            Ok(_) | Err(Absage::Antwort { status: 404, .. }) => {}
            Err(f) => {
                tracing::warn!("Cloudflare: frühere Veröffentlichung nicht gelöscht: {}", f.fehler().text);
                bleibt.push(id.clone());
            }
        }
    }
    bleibt.push(letzte.clone());
    eigene_merken(z, &bleibt).await
}

/// Wartet, bis Cloudflare die Veröffentlichung `v` zeigt.
async fn fertig_abwarten(n: &Netz, projekt: &str, token: &str, mut v: Value) -> Ergebnis<()> {
    let id = kennung_der_veroeffentlichung(&v);
    for runde in 0..NACHFRAGEN {
        let s = &v["latest_stage"];
        match (s["name"].as_str(), s["status"].as_str()) {
            (Some("deploy"), Some("success")) => return Ok(()),
            (_, Some("failure" | "canceled")) => return Err(Fehler::neu(FREMDER_DIENST, "cloudflare_gescheitert", "Cloudflare hat die Dateien bekommen, konnte die Website aber nicht umschalten. Besucher sehen die vorige. Versuche es noch einmal.")),
            _ => {}
        }
        let Some(id) = &id else { break };
        n.pause(runde).await;
        v = n.fragen(Method::GET, &format!("{projekt}/deployments/{id}"), token, None).await.map_err(Absage::fehler)?;
    }
    Err(Fehler::neu(FREMDER_DIENST, "cloudflare_zeit", "Cloudflare hat die Website bekommen, aber noch nicht bestätigt, dass Besucher sie sehen. Sieh in ein paar Minuten nach."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eingaben() {
        let id = "0123456789abcdef0123456789abcdef";
        for gut in [id.to_string(), format!("  {} ", id.to_uppercase()), format!("https://dash.cloudflare.com/{id}"), format!("https://dash.cloudflare.com/{id}/pages/view/beispiel?x=1")] {
            assert_eq!(konto_lesen(&gut).unwrap(), id, "{gut}");
        }
        for schlecht in ["", "0123", "https://dash.cloudflare.com/", "0123456789abcdef0123456789abcdeg", &format!("https://beispiel.example.org/{id}"), &format!("{id}/../x")] {
            assert!(konto_lesen(schlecht).is_err(), "{schlecht}");
        }
        assert_eq!(projekt_pruefen(" Meine-Seite1 ").unwrap(), "meine-seite1");
        for schlecht in ["", "-a", "a-", "a b", "a/b", "ä", "a..b", &"a".repeat(59)] { assert!(projekt_pruefen(schlecht).is_err(), "{schlecht}"); }
        let t = |s: &str| token_pruefen(Zeroizing::new(s.to_string()));
        assert!(t(" abcdefghijklmnopqrstuvwxyz ").is_ok_and(|t| t.as_str() == "abcdefghijklmnopqrstuvwxyz"));
        for schlecht in ["kurz", "abcdefghij klmnopqrstuvwxyz", "abcdefghijklmnopq\r\nX-Kopf: 1", "abcdefghijklmnopqrstuvwxyzä"] { assert!(t(schlecht).is_err(), "{schlecht:?}"); }
    }

    /// Dieselbe Kennung wie `wrangler`: BLAKE3 von Base64 und Endung, 32 Zeichen.
    #[test]
    fn kennung_wie_wrangler() {
        let roh = |s: &str| blake3::hash(s.as_bytes()).to_hex()[..32].to_string();
        assert_eq!(kennung(b"hallo", "a/b.html"), roh("aGFsbG8=html"));
        assert_eq!(kennung(b"", "ohne-endung"), roh(""));
        assert_eq!(kennung(b"hallo", "x/.htaccess"), roh("aGFsbG8="), "wie path.extname: ein Punkt am Anfang ist keine Endung");
        assert_ne!(kennung(b"hallo", "a.css"), kennung(b"hallo", "a.js"));
    }

    #[test]
    fn nichts_verstecktes() {
        assert!(geht_hinaus("index.html") && geht_hinaus("ueber-mich/index.html") && geht_hinaus("medien/a.b.png"));
        assert!(!geht_hinaus(".htaccess") && !geht_hinaus("a/.geheim") && !geht_hinaus(".well-known/x"));
    }

    #[test]
    fn pakete_halten_die_grenzen() {
        let d = |g: u64| Datei { pfad: "x".into(), platte: PathBuf::new(), groesse: g, sha256: String::new(), kennung: String::new() };
        let gross: Vec<Datei> = vec![d(DATEI_MAX), d(DATEI_MAX), d(1), d(2)];
        let p = pakete(&gross.iter().collect::<Vec<_>>());
        assert_eq!(p.iter().map(Vec::len).collect::<Vec<_>>(), [1, 3]);
        let viele: Vec<Datei> = (0..PAKET_DATEIEN + 1).map(|_| d(1)).collect();
        assert_eq!(pakete(&viele.iter().collect::<Vec<_>>()).iter().map(Vec::len).collect::<Vec<_>>(), [PAKET_DATEIEN, 1]);
        assert!(pakete(&[]).is_empty());
    }

    #[test]
    fn grenze_aus_der_erlaubnis() {
        let jwt = |v: Value| format!("kopf.{}.unterschrift", URL_SAFE_NO_PAD.encode(v.to_string()));
        assert_eq!(dateien_erlaubt(&jwt(json!({ "max_file_count_allowed": 100_000 }))), 100_000);
        assert_eq!(dateien_erlaubt(&jwt(json!({}))), DATEIEN_MAX);
        assert_eq!(dateien_erlaubt("unsinn"), DATEIEN_MAX);
    }

    #[test]
    fn projekt_von_aussen() {
        let gut = json!({ "subdomain": "beispiel-4x2.pages.dev", "production_branch": "main", "domains": ["beispiel-4x2.pages.dev", "www.example.org", "<b>", "a b"], "source": null, "canonical_deployment": null });
        let p = Projekt::aus(&gut).unwrap();
        assert_eq!((p.adresse.as_str(), p.zweig.as_str(), p.git, p.belegt), ("beispiel-4x2.pages.dev", "main", false, false));
        assert_eq!(p.domains, ["www.example.org"], "nur Rechnernamen, ohne die feste Adresse");
        for schlecht in [json!({}), json!({ "subdomain": "evil.example.org", "production_branch": "main" }), json!({ "subdomain": "a.pages.dev", "production_branch": "x\r\ny" })] {
            assert!(Projekt::aus(&schlecht).is_err(), "{schlecht}");
        }
    }

    #[test]
    fn kein_steuerzeichen_aus_fremdem_text() {
        assert_eq!(fremder_text("a\u{1b}[31m\nb"), "a[31mb");
        assert_eq!(fremder_text(&"x".repeat(500)).len(), 200);
    }
}
