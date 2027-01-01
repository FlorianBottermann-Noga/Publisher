//! Die Vorschau in eigener Herkunft (ab 1.0.0, docs/SICHERHEIT.md 10, docs/UMBAU.md 12.2): der
//! Entwurf unter `/_entwurf/…`, alles andere ist die erzeugte Website (`statik::vorschau`). Der
//! Router ([`app`]) kennt nur `GET` und `HEAD`, weder `/api` noch `/admin`; jede Seite darf nur
//! die Werkstatt einbetten (`frame-ancestors`, [`koepfe_der_vorschau`]).
//!
//! **Der Entwurf, wie der Bau ihn nähme.** Hier zeichnet derselbe Code wie beim Bau der statischen
//! Website (`ausgabe::dokument_unter`, dieselben Methoden wie `ausgabe::dokumente`) den
//! **Entwurf**: Grunddaten mit Theme und Farben, Seiten, Menüs, Kopf und Fuß, Kacheln
//! und Spalten des Entwurfs, die veröffentlichten Texte und deren Bilder, projiziert wie bei einer
//! Veröffentlichung (`aufbau::projizieren`), aber ohne etwas zu speichern und ohne Dateien in der
//! öffentlichen Ablage. Die Vorschau zeigt also, was die nächste Veröffentlichung hochlüde: eine Sprache (E3),
//! Adressen mit `/` am Ende, Listen in `<liste>/seite/<n>/`, Einbettungen in
//! `…/einbettung/<block>/`, die Richtlinie als `<meta>`, Farben und Bildregeln in `website.css`.
//!
//!   /_entwurf[/<adresse>]                  die Datei unter <adresse> im Web-Ordner des Entwurfs
//!                                          (ohne `/` am Ende: weiter zur Adresse mit, wie `mod_dir`)
//!   /_entwurf/medien/<sha256>-<breite>.<e> ein Bild oder Logo des Entwurfs (nur in dieser Vorschau)
//!   /_entwurf/theme/<name>-<sha256>.<e>    Theme-Dateien und Schriften, wie der Bau sie nähme
//!
//! Der Unterstrich trennt den Entwurf von jeder Seite der erzeugten Website: Seitenadressen
//! bestehen nur aus Kleinbuchstaben, Ziffern und Bindestrichen.
//!
//! Was eine Vorschau gezeigt hat (Bilder, Theme-Dateien), bleibt je Website nur kurz abrufbar
//! (`merken`, `MERKEN`).
//!
//! **Geschützte Seiten und Texte** erscheinen wie für Besucher mit dem Passwortfenster, aber mit
//! leerem Tresor, dazu eine Leiste mit „Inhalt ansehen“ (`?inhalt=1`). Dann steht der Inhalt an
//! der Stelle des Fensters, wie `entschluesseln.js` ihn nach dem Passwort einsetzt. Nimmt das
//! Kontaktformular an, sagt eine Leiste, dass es erst auf der veröffentlichten Website sendet.
//!
//! Antworten: `private, no-store`, `X-Robots-Tag: noindex` und `<meta name="robots"
//! content="noindex">`, die Richtlinie der Website (`richtlinie::csp`), nur `GET` und `HEAD`.
//!
//! **Bilder des Entwurfs** sind oft noch nicht öffentlich. Sie kommen deshalb nie über die erzeugte
//! Website, sondern nur über `/_entwurf/medien/…` mit derselben Prüfung, und nur, wenn der Entwurf
//! sie zeigt: Bytes für Bytes die Datei, die eine Veröffentlichung hochlüde (das Original der
//! Bibliothek ohne Metadaten, `medien::ohne_metadaten`; Logos aus `website_logos`), mit ihren
//! Abmessungen. Ein Bild, das nicht veröffentlicht würde (über den Grenzen, mit PHP-Code), fehlt
//! auch hier. Nur lokale Adressen (`href`, `src`, `action`, `data-index`) zeigen in die Vorschau
//! (`umschreiben`).
//! Theme-Dateien kommen wie in der Werkstatt aus dem Programm, nicht aus der erzeugten Website:
//! Der Entwurf kann ein anderes Theme tragen.

use super::ausgabe::{self, Dokumentdatei, Statisch, Werte, Ziel};
use super::darstellung::{self, Leiste};
use super::stand::{self, Medium, Stand};
use super::{aufbau, kontaktformular};
use crate::fehler::{Ergebnis, Fehler};
use crate::herkunft::Herkunft;
use crate::statik::theme;
use crate::web::Status;
use crate::website::richtlinie::{self, Fuer};
use crate::zeit::Zeitpunkt;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Der Entwurf in der Herkunft der Vorschau (für die Oberfläche, `website_lesen.vorschau`).
pub const ADRESSE: &str = "/_entwurf";
/// Bilder der Vorschau.
const MEDIEN: &str = "/_entwurf/medien/";
/// Theme-Dateien des Entwurfs.
const THEME: &str = "/_entwurf/theme/";
/// So lange gilt, was eine Vorschau gezeigt hat (Bilder, Theme-Dateien). Kurz, damit ein
/// Zurückziehen (Text, Seitenbild, eigenes Autorenbild) praktisch sofort wirkt: Ein Browser lädt
/// Bilder und Stile einer Seite gleich nach dem HTML, also innerhalb weniger Sekunden. Was danach
/// kommt (spät nachgeladene Bilder, ein neuer Abruf), berechnet den Entwurf neu und sieht den
/// aktuellen Stand. Eine Prüfung je Abruf für alle Bilder hieße, den ganzen Entwurf je Bild neu
/// zu berechnen; das kostet viel und bringt nach 20 Sekunden nichts mehr.
const MERKEN: Duration = Duration::from_secs(20);

/// Der Router der Vorschau einer Website: der Entwurf unter [`ADRESSE`], sonst die erzeugte
/// Website. Nur `GET` und `HEAD`.
pub fn app(z: Status) -> Router {
    let werkstatt = z.konfig.herkunft.werkstatt.clone();
    Router::new()
        .route("/_entwurf", get(start))
        .route("/_entwurf/", get(start))
        .route("/_entwurf/medien/{datei}", get(medium))
        .route("/_entwurf/theme/{*datei}", get(theme_datei))
        .route("/_entwurf/{*pfad}", get(seite))
        .fallback(erzeugt)
        .layer(axum::middleware::from_fn(nur_lesen))
        .layer(axum::middleware::map_response(move |r: Response| koepfe_der_vorschau(r, werkstatt.clone())))
        .with_state(z)
}

/// Der Router der Vorschau, solange keine Website geöffnet ist: nur ein Hinweis.
pub fn ohne_website(h: &Herkunft) -> Router {
    let werkstatt = h.werkstatt.clone();
    Router::new()
        .fallback(|| async { hinweis(StatusCode::NOT_FOUND, "Es ist keine Website geöffnet.") })
        .layer(axum::middleware::from_fn(nur_lesen))
        .layer(axum::middleware::map_response(move |r: Response| koepfe_der_vorschau(r, werkstatt.clone())))
}

/// In der Vorschau wird nichts gesendet: alles außer `GET` und `HEAD` endet mit 405, bevor ein
/// Byte des Körpers gelesen wird.
async fn nur_lesen(anfrage: Request, weiter: Next) -> Response {
    if matches!(*anfrage.method(), Method::GET | Method::HEAD) { weiter.run(anfrage).await } else { nichts_senden().await }
}

/// Feste Köpfe jeder Antwort der Vorschau. Einbetten darf nur die Werkstatt: `frame-ancestors
/// 'self'` wird zur Herkunft der Werkstatt; wer gar keine Richtlinie setzt, bekommt die strengste.
async fn koepfe_der_vorschau(mut r: Response, werkstatt: String) -> Response {
    let h = r.headers_mut();
    let csp = h.get(header::CONTENT_SECURITY_POLICY).and_then(|v| v.to_str().ok()).map(str::to_string);
    let csp = match csp {
        Some(c) => c.replace("frame-ancestors 'self'", &format!("frame-ancestors {werkstatt}")),
        None => format!("default-src 'none'; frame-ancestors {werkstatt}"),
    };
    if let Ok(v) = HeaderValue::from_str(&csp) { h.insert(header::CONTENT_SECURITY_POLICY, v); }
    h.entry(header::X_CONTENT_TYPE_OPTIONS).or_insert(HeaderValue::from_static("nosniff"));
    h.entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
    h.entry("x-robots-tag").or_insert(HeaderValue::from_static("noindex"));
    r
}

/// Die erzeugte Website (`statik::vorschau`).
async fn erzeugt(State(z): State<Status>, uri: Uri, h: HeaderMap) -> Response {
    crate::statik::vorschau::ausliefern(&z, &uri, von_hier(&h), || {
        hinweis(StatusCode::NOT_FOUND, "Es gibt noch keine erzeugte Website. Sie entsteht mit der ersten Veröffentlichung; den Entwurf zeigt die Vorschau schon jetzt.")
    })
    .await
}

// ------------------------------------------------------------ Antworten

/// Kommt die Anfrage von einer Seite der Vorschau (Klick auf die Vorschau einer Einbettung oder
/// das Skript der Seite)? Nur dann zeigt der Entwurf eine Seite mit geladener Einbettung
/// (`…/einbettung/<block>/`); ein Link von außen führt zur Seite ohne Rahmen. Ohne eigenen Klick
/// geht so keine Anfrage an den Anbieter.
/// Browser senden `Sec-Fetch-Site`; ohne es zählt der `Referer` (die Vorschau sendet ihn nur an
/// sich selbst, `Referrer-Policy: same-origin`) mit demselben Host wie die Anfrage.
fn von_hier(h: &HeaderMap) -> bool {
    if let Some(v) = h.get("sec-fetch-site") {
        return v.as_bytes().eq_ignore_ascii_case(b"same-origin");
    }
    let Some(host) = h.get(header::HOST).and_then(|v| v.to_str().ok()).map(|x| x.trim().to_ascii_lowercase()) else { return false };
    let Some(referer) = h.get(header::REFERER).and_then(|v| v.to_str().ok()) else { return false };
    let rest = referer.strip_prefix("https://").or_else(|| referer.strip_prefix("http://"));
    rest.and_then(|r| r.split(['/', '?', '#']).next()).is_some_and(|a| !a.is_empty() && !a.contains('@') && a.to_ascii_lowercase() == host)
}

fn koepfe(r: &mut Response) {
    let k = r.headers_mut();
    k.insert(header::CACHE_CONTROL, HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
    k.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    k.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
}

/// Eine kleine Seite ohne Inhalte des Entwurfs (Fehler).
fn hinweis(status: StatusCode, text: &str) -> Response {
    let html = format!(
        "<!doctype html>\n<html lang=\"de\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"robots\" content=\"noindex\">\n<title>Vorschau</title>\n</head>\n<body>\n<p>{}</p>\n</body>\n</html>\n",
        darstellung::esc(text)
    );
    let mut r = (status, html).into_response();
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; frame-ancestors 'self'"));
    koepfe(&mut r);
    r
}

/// Eine Weiterleitung innerhalb der Vorschau (`ziel` ist eine Adresse der Vorschau).
fn weiter(status: StatusCode, ziel: &str) -> Response {
    let mut r = hinweis(status, "Weiter.");
    if let Ok(v) = HeaderValue::from_str(ziel) { r.headers_mut().insert(header::LOCATION, v); }
    r
}

async fn nichts_senden() -> Response {
    hinweis(StatusCode::METHOD_NOT_ALLOWED, "In der Vorschau wird nichts gesendet. Formulare der Website gehen erst auf der veröffentlichten Website ab.")
}

// ------------------------------------------------------------ Was eine Vorschau gezeigt hat

#[derive(Clone, Debug, PartialEq, Eq)]
enum Bild {
    /// Ein Bild der Bibliothek ohne Metadaten (Medientyp des Originals).
    Original(String),
    /// Ein Logo aus `website_logos` (in seiner Bildart, wie der Name sie nennt).
    Logo,
}

/// Bilder (nach ihrem Namen im Web-Ordner, `medien/<sha256>-<breite>.<endung>`) und Dateien des
/// Themes (`theme/…`, mit ihrem Inhalt).
#[derive(Debug, Default)]
struct Gezeigt {
    bilder: BTreeMap<String, Bild>,
    theme: BTreeMap<String, Vec<u8>>,
}

/// Je Datenbank (Website).
type Merkliste = Mutex<HashMap<PathBuf, (Instant, Arc<Gezeigt>)>>;

fn merkliste() -> &'static Merkliste {
    static G: OnceLock<Merkliste> = OnceLock::new();
    G.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Die Bilder, die ein Stand der Vorschau zeigt, nach ihrem Namen im Web-Ordner (wie
/// `Umgebung::bild_adresse` ihn bildet).
fn bilder_von(st: &Stand) -> BTreeMap<String, Bild> {
    let mut b: BTreeMap<String, Bild> = st.medien.values().map(|m| (ausgabe::medien_datei(&m.sha256, m.breite, &m.typ), Bild::Original(m.typ.clone()))).collect();
    if let Some(l) = &st.rahmen.logo { b.insert(ausgabe::medien_datei(&l.sha256, Some(l.breite), &l.typ), Bild::Logo); }
    b
}

/// Merkt sich, was der Entwurf `e` zeigt; nimmt dazu seine Theme-Dateien.
fn merken(website: PathBuf, e: &mut Entwurf) -> Arc<Gezeigt> {
    let g = Arc::new(Gezeigt { bilder: bilder_von(&e.stand), theme: std::mem::take(&mut e.theme).into_iter().map(|t| (t.pfad, t.bytes)).collect() });
    if let Ok(mut m) = merkliste().lock() {
        let jetzt = Instant::now();
        m.retain(|_, (wann, _)| jetzt.duration_since(*wann) < MERKEN);
        m.insert(website, (jetzt, g.clone()));
    }
    g
}

/// Was die letzte Vorschau dieser Website gezeigt hat, wenn sie jünger ist als [`MERKEN`].
fn gemerkt(website: &PathBuf) -> Option<Arc<Gezeigt>> {
    let m = merkliste().lock().ok()?;
    let (wann, g) = m.get(website)?;
    (wann.elapsed() < MERKEN).then(|| g.clone())
}

/// Sucht in dem, was die letzte Vorschau gezeigt hat; sonst im Entwurf, wie er jetzt ist.
async fn nachsehen<T>(z: &Status, suchen: impl Fn(&Gezeigt) -> Option<T>) -> Option<T> {
    let website = z.konfig.datenbank();
    if let Some(x) = gemerkt(&website).as_deref().and_then(&suchen) { return Some(x); }
    match vorbereiten(z).await {
        Ok(mut e) => suchen(&merken(website, &mut e)),
        Err(f) => {
            tracing::error!("Vorschau des Entwurfs: {}", f.text);
            None
        }
    }
}

// ------------------------------------------------------------ Der Entwurf als Stand

/// Medientyp und Abmessungen (wie angezeigt) eines Bildes, wie es auf die Website ginge.
type Masse = (String, u32, u32);
type Masseliste = Mutex<HashMap<String, Option<Masse>>>;

/// Medientyp und Abmessungen der öffentlichen Datei eines Bildes der Bibliothek, gemerkt je
/// SHA-256 (das Original ändert sich nie). `None`: Das Bild würde nicht veröffentlicht.
async fn masse(z: &Status, sha: &str, typ: &str) -> Option<Masse> {
    static SPEICHER: OnceLock<Masseliste> = OnceLock::new();
    let speicher = SPEICHER.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(x) = speicher.lock().ok().and_then(|m| m.get(sha).cloned()) { return x; }
    let ergebnis = match bereinigt(z, sha, typ).await {
        Ok((t, b, h, _)) => Some((t.to_string(), b, h)),
        // Gemerkt wird nur, was am Bild selbst liegt; eine fehlende Datei kann wiederkommen.
        Err(f) if f.code != "ungueltig" && f.code != "zu_gross" => return None,
        Err(_) => None,
    };
    if let Ok(mut m) = speicher.lock() {
        if m.len() > 10_000 { m.clear(); }
        m.insert(sha.to_string(), ergebnis.clone());
    }
    ergebnis
}

/// Höchstens so viele Bytes bereinigter Bilder merkt sich die Vorschau (eine Seite lädt ihre
/// Bilder sonst bei jedem Aufruf neu aus der Ablage).
const BEREINIGT_SPEICHER: usize = 64 * 1024 * 1024;

/// Bereinigte Bilder (SHA-256 des Originals, Medientyp, Abmessungen, Bytes), das älteste vorn.
type Bereinigte = Mutex<std::collections::VecDeque<(String, &'static str, u32, u32, Bytes)>>;

/// Ein Bild der Bibliothek, wie es auf die Website ginge: dieselben Bytes wie die öffentliche
/// Datei (`medien::ohne_metadaten`). Ein Fehler heißt, es würde nicht veröffentlicht.
async fn bereinigt(z: &Status, sha: &str, typ: &str) -> Ergebnis<(&'static str, u32, u32, Bytes)> {
    static SPEICHER: OnceLock<Bereinigte> = OnceLock::new();
    let speicher = SPEICHER.get_or_init(|| Mutex::new(std::collections::VecDeque::new()));
    let gemerkt = speicher.lock().ok().and_then(|s| s.iter().find(|x| x.0 == sha).map(|x| (x.1, x.2, x.3, x.4.clone())));
    if let Some(g) = gemerkt { return Ok(g); }
    let b = crate::medien::ohne_metadaten(z, sha, typ).await.inspect_err(|f| tracing::warn!("Vorschau des Entwurfs: Ein Bild erscheint nicht: {}", f.text))?;
    let daten = Bytes::from(b.daten);
    if daten.len() <= BEREINIGT_SPEICHER / 4 {
        if let Ok(mut s) = speicher.lock() {
            if !s.iter().any(|x| x.0 == sha) { s.push_back((sha.to_string(), b.typ, b.breite, b.hoehe, daten.clone())); }
            let mut summe: usize = s.iter().map(|x| x.4.len()).sum();
            while summe > BEREINIGT_SPEICHER {
                let Some(alt) = s.pop_front() else { break };
                summe -= alt.4.len();
            }
        }
    }
    Ok((b.typ, b.breite, b.hoehe, daten))
}

/// Der Entwurf als Stand, wie ihn die nächste Veröffentlichung enthielte (ohne öffentliche
/// Dateien anzulegen): jeder Text, der auf die Website soll, in seiner aktuellen Revision, als
/// Seite oder Beitrag (`inhalte::Fassung::Wunsch`). Die Medien stehen unter dem SHA-256 ihres
/// Originals im Stand, ihre Adressen schreibt `umschreiben` auf die Vorschau um. Bilder sind die,
/// die diese Seiten und Texte verwenden; andere Medien kommen nie hinein, auch nicht über einen
/// bekannten SHA-256.
pub(super) async fn entwurf(z: &Status) -> Ergebnis<Stand> {
    let (seiten, mut texte) = super::inhalte_laden(z, crate::inhalte::Fassung::Wunsch).await?;
    // Geplante Beiträge (`geplant`): Die Vorschau zeigt den Stand, wie er jetzt gebaut würde. Ein
    // Text vor seinem Zeitpunkt fehlt darin samt allem, was nur er braucht (Bilder über
    // `medien_pruefen`).
    let jetzt = Zeitpunkt::jetzt();
    texte.retain(|t| t.veroeffentlicht_am <= jetzt);
    let mut c = z.db.acquire().await?;
    let e = super::einstellungen_laden(&mut c).await?;
    let pruefung = super::medien_pruefen(z, &seiten, &texte).await?;
    let mut medien = BTreeMap::new();
    for (id, (oeffentlich, geschuetzt)) in pruefung.enthalten {
        type Zeile = (String, String, String, String, Option<i16>, Option<i16>, bool);
        let zeile: Option<Zeile> = sqlx::query_as("SELECT sha256, typ, name, beschreibung, fokus_x, fokus_y, papierkorb FROM medien WHERE id = $1").bind(id).fetch_optional(&mut *c).await?;
        let Some((sha256, typ, name, alt, fx, fy, papierkorb)) = zeile else { continue };
        if papierkorb || !crate::medien::ist_bild(&typ) { continue; }
        let fokus = match (fx, fy) {
            (Some(x), Some(y)) => Some(stand::Fokus { x: x.clamp(0, 100) as u8, y: y.clamp(0, 100) as u8 }),
            _ => None,
        };
        // Wie beim Veröffentlichen: Ein Bild, das nicht auf die Website ginge, fehlt.
        let Some((typ, breite, hoehe)) = masse(z, &sha256, &typ).await else { continue };
        medien.insert(id, Medium { sha256, typ, name, alt: alt.trim().chars().take(300).collect(), nur_geschuetzt: if oeffentlich { Vec::new() } else { geschuetzt }, breite: Some(breite), hoehe: Some(hoehe), fokus });
    }
    for t in texte.iter_mut() {
        t.medien.retain(|m| medien.contains_key(m));
    }
    let neu = aufbau::projizieren(&mut c, &seiten).await?;
    Ok(Stand {
        format: stand::FORMAT,
        website: e.grund,
        seiten,
        texte,
        medien,
        warnungen: Vec::new(),
        kopfmenue: neu.kopfmenue,
        rahmen: neu.rahmen,
        favicon: None,
    })
}

/// Der Entwurf, wie ein Bau ihn nähme (`statik::erzeugen`): der Stand, die Dateien des Themes
/// (mit Prüfsumme im Namen wie im Web-Ordner) und was außer dem Stand in die Seiten eingeht. Der
/// Unterschied zum Bau: kein `upgrade-insecure-requests` (die Vorschau ist kein HTTPS-Webspace).
struct Entwurf {
    stand: Stand,
    theme: Vec<theme::ThemeDatei>,
    statisch: Statisch,
    werte: Werte,
}

async fn vorbereiten(z: &Status) -> Ergebnis<Entwurf> {
    let stand = entwurf(z).await?;
    let sicht = ausgabe::oeffentlicher_stand(&stand);
    // Das Formular nimmt an, wenn der Bau aus diesem Entwurf es annehmen ließe.
    let annahme = crate::schaufenster::briefkasten::nimmt_an(z, &stand).await?;
    let (publisher_hinweis, favicon): (bool, Option<String>) = sqlx::query_as("SELECT publisher_hinweis, favicon_stand FROM website WHERE id = 1").fetch_one(&z.db).await?;
    let (themes, schriften) = (z.konfig.themes.clone(), z.konfig.oberflaeche.join("gemeinsam").join("schriften"));
    let (kennung, design, stil, geschuetzt) = (sicht.website.theme.clone(), sicht.website.design.clone(), ausgabe::website_stil(&sicht), crate::statik::hat_geschuetzte(&stand));
    let t = tokio::task::spawn_blocking(move || theme::dateien(&themes, &schriften, &kennung, &design, &stil, geschuetzt, annahme)).await.map_err(|f| Fehler::intern(format!("Theme-Dateien: {f}")))??;
    // `offen` zählt nur für `robots.txt`, die der Entwurf nicht zeigt.
    let werte = Werte { favicon: favicon.is_some(), publisher_hinweis, offen: false, kontakt: annahme, wartung: None };
    Ok(Entwurf { stand, theme: t.dateien, statisch: Statisch { dateien: t.adressen, https: false }, werte })
}

// ------------------------------------------------------------ Seiten

async fn start(State(z): State<Status>, uri: Uri, h: HeaderMap) -> Response { darstellen(&z, "/", &uri, &h).await }

async fn seite(State(z): State<Status>, Path(pfad): Path<String>, uri: Uri, h: HeaderMap) -> Response {
    darstellen(&z, &format!("/{pfad}"), &uri, &h).await
}

/// `?inhalt=1`: den Inhalt einer geschützten Seite oder eines geschützten Texts zeigen.
fn mit_inhalt(abfrage: Option<&str>) -> bool { abfrage.unwrap_or("").split('&').any(|t| t == "inhalt=1") }

async fn darstellen(z: &Status, adresse: &str, uri: &Uri, h: &HeaderMap) -> Response {
    // Wie im Web-Ordner: `//` und `\\` sind keine Wege.
    if adresse.contains("//") || adresse.contains('\\') { return hinweis(StatusCode::NOT_FOUND, "Diese Adresse gibt es nicht."); }
    // Eine Einbettung lädt nur nach einem Klick in der Vorschau selbst (wie die Regel in
    // `.htaccess`, `statik::htaccess`).
    if !von_hier(h) {
        if let Some((seite, _)) = ausgabe::einbettung_aus(adresse) { return weiter(StatusCode::SEE_OTHER, &format!("{ADRESSE}{seite}")); }
    }
    let mut e = match vorbereiten(z).await {
        Ok(e) => e,
        Err(f) => {
            tracing::error!("Vorschau des Entwurfs: {}", f.text);
            return hinweis(StatusCode::INTERNAL_SERVER_ERROR, "Die Vorschau ließ sich nicht zeichnen.");
        }
    };
    let inhalt = mit_inhalt(uri.query());
    let (status, d) = match zeichnen(&e, adresse, inhalt) {
        Ok(Some(d)) => (StatusCode::OK, d),
        // Wie `mod_dir`: eine Adresse ohne `/` am Ende führt zu der mit, wenn es sie gibt.
        Ok(None) if !adresse.ends_with('/') && matches!(zeichnen(&e, &format!("{adresse}/"), false), Ok(Some(_))) => {
            let ziel = match uri.query() {
                Some(q) => format!("{ADRESSE}{adresse}/?{q}"),
                None => format!("{ADRESSE}{adresse}/"),
            };
            return weiter(StatusCode::MOVED_PERMANENTLY, &ziel);
        }
        Ok(None) => match zeichnen(&e, "/404.html", false) {
            Ok(Some(d)) => (StatusCode::NOT_FOUND, d),
            _ => return hinweis(StatusCode::NOT_FOUND, "Diese Adresse gibt es nicht."),
        },
        Err(f) => {
            tracing::error!("Vorschau des Entwurfs, {adresse}: {}", f.text);
            return hinweis(StatusCode::INTERNAL_SERVER_ERROR, "Die Vorschau ließ sich nicht zeichnen.");
        }
    };
    merken(z.konfig.datenbank(), &mut e);
    antwort(status, d, &z.konfig.herkunft.werkstatt, crate::statik::vorschau::farbmodus(z, uri))
}

/// Zeichnet die Datei unter `adresse` wie der Bau. Geschützte Seiten und Texte erscheinen mit
/// Passwortfenster und leerem Tresor (das Skript tut damit nichts); mit `inhalt` (`?inhalt=1`)
/// steht ihr Inhalt an der Stelle des Fensters, wie `entschluesseln.js` ihn nach dem richtigen
/// Passwort einsetzt. Die Leiste oben sagt, was die Vorschau zeigt.
fn zeichnen(e: &Entwurf, adresse: &str, inhalt: bool) -> Ergebnis<Option<Dokumentdatei>> {
    let sprache = e.stand.website.sprache.as_str();
    let formular = e.werte.kontakt;
    let leiste = |ziel: &Ziel| -> Option<Leiste> {
        if ziel.geschuetzt() {
            let seite = matches!(ziel, Ziel::Seite(_));
            return Some(if inhalt { Leiste::vorschau_inhalt(sprache, adresse.to_string()) } else { Leiste::vorschau_geschuetzt(sprache, format!("{adresse}?inhalt=1"), seite) });
        }
        match ziel {
            Ziel::Seite(s) if formular && kontaktformular::auf_seite(s) => Some(Leiste::vorschau_formular(sprache)),
            _ => None,
        }
    };
    let mut geoeffnet: Option<String> = None;
    let mut geheim = |g: ausgabe::Geheim| -> Ergebnis<ausgabe::Tresor> {
        geoeffnet = Some(g.html);
        Ok(ausgabe::Tresor { salz: String::new(), runden: 0, iv: String::new(), daten: String::new() })
    };
    let d = ausgabe::dokument_unter(&e.stand, Zeitpunkt::jetzt(), &e.statisch, &e.werte, adresse, &leiste, &mut geheim)?;
    Ok(d.map(|mut d| {
        if let Some(h) = geoeffnet.filter(|_| inhalt) {
            if let Some(offen) = darstellung::tresor_oeffnen(&d.inhalt, &h) { d.inhalt = offen; }
        }
        d
    }))
}

/// Eine Datei des Entwurfs mit den Köpfen der Website (Richtlinie mit den Anbietern dieser Seite),
/// Adressen in die Vorschau umgeschrieben, eine Seite in der gewählten Fassung (hell oder dunkel,
/// `statik::vorschau::farbmodus`).
fn antwort(status: StatusCode, d: Dokumentdatei, werkstatt: &str, modus: Option<&str>) -> Response {
    let typ = crate::statik::vorschau::medientyp(&d.pfad);
    let inhalt = if d.pfad == "suche.json" { suchindex(&d.inhalt) } else { umschreiben(&d.inhalt) };
    let inhalt = if typ.starts_with("text/html") { crate::statik::vorschau::mit_farbmodus(&inhalt, modus) } else { inhalt };
    let mut r = (status, inhalt).into_response();
    let k = r.headers_mut();
    k.insert(header::CONTENT_TYPE, HeaderValue::from_static(typ));
    if let Ok(v) = HeaderValue::from_str(&richtlinie::csp(&d.rahmen, false, Fuer::Vorschau(werkstatt))) { k.insert(header::CONTENT_SECURITY_POLICY, v); }
    koepfe(&mut r);
    r
}

/// `suche.json` des Entwurfs: die Adressen der Texte in der Vorschau.
fn suchindex(json: &str) -> String {
    let mut v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    if let Some(texte) = v.get_mut("texte").and_then(serde_json::Value::as_array_mut) {
        for t in texte {
            if let Some(a) = t.get("adresse").and_then(serde_json::Value::as_str).map(adresse) { t["adresse"] = serde_json::Value::String(a); }
        }
    }
    v.to_string()
}

/// Lokale Adressen der Ausgabe in die Vorschau: Seiten, Texte und Listen unter `ADRESSE`, Bilder
/// unter `MEDIEN`, Theme-Dateien unter `THEME`. Favicon, Feed und fremde Adressen bleiben (in der
/// Herkunft der Vorschau zeigen sie auf die erzeugte Website). Werte in
/// Attributen sind maskiert (`darstellung::esc`); ein `"` beendet sie also sicher, und Text kann
/// kein Attribut vortäuschen. Dazu `noindex`, falls die Seite es nicht schon trägt.
pub(super) fn umschreiben(html: &str) -> String {
    const ATTRIBUTE: [&str; 4] = [" href=\"", " src=\"", " action=\"", " data-index=\""];
    let mut aus = String::with_capacity(html.len() + 2048);
    let mut rest = html;
    loop {
        let naechstes = ATTRIBUTE.iter().filter_map(|a| rest.find(a).map(|i| (i, *a))).min_by_key(|(i, _)| *i);
        let Some((i, attr)) = naechstes else { break };
        let anfang = i + attr.len();
        let Some(ende) = rest[anfang..].find('"').map(|e| anfang + e) else { break };
        aus.push_str(&rest[..anfang]);
        aus.push_str(&adresse(&rest[anfang..ende]));
        rest = &rest[ende..];
    }
    aus.push_str(rest);
    if !aus.contains("<meta name=\"robots\"") { aus = aus.replacen("<meta charset=\"utf-8\">\n", "<meta charset=\"utf-8\">\n<meta name=\"robots\" content=\"noindex\">\n", 1); }
    aus
}

/// Eine Adresse der Ausgabe in der Vorschau (siehe `umschreiben`).
fn adresse(url: &str) -> String {
    if let Some(datei) = url.strip_prefix("/medien/") { return format!("{MEDIEN}{datei}"); }
    if let Some(datei) = url.strip_prefix("/theme/") { return format!("{THEME}{datei}"); }
    let lokal = url.starts_with('/') && !url.starts_with("//");
    let bleibt = ["/admin/", "/api/", "/favicon.png", "/feed.xml", "/sitemap.xml", "/robots.txt"];
    if !lokal || bleibt.iter().any(|b| url.starts_with(b)) { return url.to_string(); }
    if url == "/" { return format!("{ADRESSE}/"); }
    format!("{ADRESSE}{url}")
}

// ------------------------------------------------------------ Theme-Dateien und Bilder

/// Eine Datei des Themes, wie der Bau aus dem Entwurf sie nähme (`theme/<name>-<sha256>.css`,
/// Schriften unter `theme/schriften/`). Ein Stylesheet nennt seine Schriften mit
/// `url("/theme/…")`; im Entwurf zeigen sie auf `THEME`, nicht auf die erzeugte Website.
async fn theme_datei(State(z): State<Status>, Path(datei): Path<String>) -> Response {
    let pfad = format!("theme/{datei}");
    let Some(bytes) = nachsehen(&z, |g| g.theme.get(&pfad).cloned()).await else { return hinweis(StatusCode::NOT_FOUND, "Diese Theme-Datei gibt es nicht.") };
    let typ = crate::statik::vorschau::medientyp(&datei);
    let bytes = if typ.starts_with("text/css") { String::from_utf8_lossy(&bytes).replace("url(\"/theme/", &format!("url(\"{THEME}")).into_bytes() } else { bytes };
    let mut r = Response::new(Body::from(bytes));
    let k = r.headers_mut();
    k.insert(header::CONTENT_TYPE, HeaderValue::from_static(typ));
    k.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'"));
    koepfe(&mut r);
    r
}

async fn medium(State(z): State<Status>, Path(datei): Path<String>) -> Response {
    let nicht = || hinweis(StatusCode::NOT_FOUND, "Dieses Bild zeigt die Vorschau nicht.");
    let name = format!("medien/{datei}");
    let Some(bild) = nachsehen(&z, |g| g.bilder.get(&name).cloned()).await else { return nicht() };
    let sha = &datei[..datei.len().min(64)];
    let (daten, typ): (Bytes, &'static str) = match bild {
        Bild::Logo => match sqlx::query_as::<_, (Vec<u8>, String)>("SELECT daten, typ FROM website_logos WHERE sha256 = $1").bind(sha).fetch_optional(&z.db).await {
            Ok(Some((daten, typ))) => match super::rahmen::logo_typ(&typ).filter(|t| datei.ends_with(&format!(".{}", ausgabe::bild_endung(t)))) {
                Some(t) => (daten.into(), t),
                None => return nicht(),
            },
            _ => return nicht(),
        },
        // Dieselben Bytes wie die öffentliche Datei; was nicht veröffentlicht würde, fehlt. Der
        // Name (seine Endung) kam aus demselben Medientyp.
        Bild::Original(typ) if crate::medien::ist_bild(&typ) => match bereinigt(&z, sha, &typ).await {
            Ok((t, _, _, b)) if t == typ => (b, t),
            _ => return nicht(),
        },
        _ => return nicht(),
    };
    let mut r = Response::new(Body::from(daten));
    let k = r.headers_mut();
    k.insert(header::CONTENT_TYPE, HeaderValue::from_static(typ));
    k.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; img-src 'self'; sandbox"));
    k.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    koepfe(&mut r);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Die Merkliste bleibt kurz: Ein Zurückziehen wirkt in der Vorschau praktisch sofort.
    #[test]
    fn merkliste_ist_kurz() {
        assert!(MERKEN <= Duration::from_secs(30), "{MERKEN:?}");
    }

    #[test]
    fn adressen_in_die_vorschau() {
        let sha = "a".repeat(64);
        let h = format!(
            "<!doctype html>\n<html lang=\"de\">\n<head>\n<meta charset=\"utf-8\">\n<link rel=\"stylesheet\" href=\"/theme/basis-{sha}.css\">\n<link rel=\"alternate\" type=\"application/atom+xml\" href=\"/feed.xml\">\n</head>\n<body>\n<a class=\"sprung\" href=\"#inhalt\">x</a><a href=\"/\">Start</a> <a href=\"/beitraege/x/\">T</a> <a href=\"https://example.org/\">E</a> <a href=\"mailto:alex@example.org\">M</a>\n<img src=\"/medien/{sha}-1200.jpg\" width=\"1200\" height=\"800\" alt=\"href=&quot;/x&quot;\">\n<a href=\"/medien/{sha}-1200.jpg\" class=\"galerie-link\">B</a><form action=\"/briefkasten.php\"></form><a href=\"/admin/bibliothek\">A</a><script src=\"/theme/suche-{sha}.js\" defer></script><div data-index=\"/suche.json\"></div>\n</body>\n</html>\n"
        );
        let u = umschreiben(&h);
        assert!(u.contains("<meta charset=\"utf-8\">\n<meta name=\"robots\" content=\"noindex\">\n"), "{u}");
        for x in [
            format!("href=\"/_entwurf/theme/basis-{sha}.css\""),
            "href=\"/feed.xml\"".into(),
            "href=\"#inhalt\"".into(),
            "href=\"/_entwurf/\"".into(),
            "href=\"/_entwurf/beitraege/x/\"".into(),
            "href=\"https://example.org/\"".into(),
            "href=\"mailto:alex@example.org\"".into(),
            "action=\"/_entwurf/briefkasten.php\"".into(),
            "href=\"/admin/bibliothek\"".into(),
            format!("src=\"/_entwurf/theme/suche-{sha}.js\""),
            "data-index=\"/_entwurf/suche.json\"".into(),
            "alt=\"href=&quot;/x&quot;\"".into(),
        ] {
            assert!(u.contains(&x), "{x}: {u}");
        }
        assert!(u.contains(&format!("src=\"/_entwurf/medien/{sha}-1200.jpg\" width=\"1200\"")), "{u}");
        assert!(u.contains(&format!("<a href=\"/_entwurf/medien/{sha}-1200.jpg\" class=\"galerie-link\"")), "{u}");
        assert!(!u.contains("\"/medien/"), "kein öffentliches Bild: {u}");
        // Fremde und unsaubere Adressen bleiben, wie sie sind.
        assert_eq!(adresse("//evil.example/x"), "//evil.example/x");
        assert_eq!(adresse("/kategorie/a/"), "/_entwurf/kategorie/a/");
        assert_eq!(adresse("/favicon.png"), "/favicon.png");
    }

    #[test]
    fn suchindex_mit_adressen_der_vorschau() {
        let j = suchindex(r#"{"texte":[{"titel":"A","adresse":"/beitraege/a/"}],"format":1}"#);
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["texte"][0]["adresse"], "/_entwurf/beitraege/a/");
        assert_eq!(v["format"], 1);
    }

    #[test]
    fn inhalt_nur_mit_inhalt_1() {
        assert!(mit_inhalt(Some("inhalt=1")) && mit_inhalt(Some("x=2&inhalt=1")));
        for nicht in [None, Some("inhalt=0"), Some("inhalt=1x"), Some("xinhalt=1")] {
            assert!(!mit_inhalt(nicht), "{nicht:?}");
        }
    }

    #[test]
    fn rahmen_nur_auf_klick_von_hier() {
        let mit = |paare: &[(&'static str, &'static str)]| {
            let mut h = HeaderMap::new();
            for (n, v) in paare { h.insert(*n, HeaderValue::from_static(v)); }
            von_hier(&h)
        };
        assert!(mit(&[("sec-fetch-site", "same-origin")]));
        for fremd in ["cross-site", "same-site", "none"] {
            assert!(!mit(&[("sec-fetch-site", fremd), ("host", "beispiel.example"), ("referer", "https://beispiel.example/seite")]), "{fremd}");
        }
        // Ohne Fetch-Metadaten: Referer mit demselben Host.
        assert!(mit(&[("host", "beispiel.example"), ("referer", "https://beispiel.example/seite?x=1")]));
        assert!(mit(&[("host", "127.0.0.1:8095"), ("referer", "http://127.0.0.1:8095/")]));
        for r in ["https://boese.example/", "https://beispiel.example.boese.example/", "https://beispiel.example@boese.example/", "//beispiel.example/", ""] {
            assert!(!mit(&[("host", "beispiel.example"), ("referer", Box::leak(r.to_string().into_boxed_str()))]), "{r}");
        }
        assert!(!mit(&[("host", "beispiel.example")]), "ohne Herkunft: Vorschau");
    }
}
