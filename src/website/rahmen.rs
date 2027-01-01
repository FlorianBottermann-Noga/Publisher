//! Kopf und Fuß der Website (ab 0.1.7, ab Etappe 4b von docs/VEREINFACHUNG.md vereinfacht): Logo,
//! Impressum, Datenschutzerklärung, Social-Media-Links und auf Wunsch die Kontaktangaben (E-Mail und
//! Telefon aus Website › Angaben). Alles gehört zum Entwurf und wird mit der nächsten
//! Veröffentlichung öffentlich. Das Copyright lautet immer „© Jahr Name der Website“.
//!
//! - `website_rahmen_setzen {impressum?, datenschutz?, nutzungsbedingungen?, sozial?, kontaktZeigen?}`: Genannte Felder
//!   werden ersetzt (`null` entfernt), die übrigen bleiben.
//! - `POST /api/website/logo` (multipart `bild`): die Datei des Betreibers (PNG, JPEG, WebP oder
//!   GIF, am Inhalt erkannt) so, wie sie hochgeladen wurde, nur ohne Metadaten
//!   (`medien::metadaten::fuer_die_website`, mit dessen Grenzen und der Prüfung auf PHP-Code).
//!   Publisher erzeugt keine Bilder: kein Zuschneiden, kein Verkleinern, kein anderes Format; das
//!   Logo erscheint in der Größe, in der es hochgeladen wurde. In `website_logos` mit Medientyp und
//!   Abmessungen (wie angezeigt). `website_logo_entfernen`.
//! - `GET /api/website/logo/<sha256>`: das Logo für die Oberfläche (Bearbeitung und
//!   veröffentlichte Fassung). Die Website trägt es als Datei mit Prüfsumme und der Endung seiner
//!   Bildart (`statik`).
//!
//! Impressum und Datenschutzerklärung sind je eine Seite der Website oder eine Adresse
//! (`https://`, `http://` oder `/…`; [`url_pruefen`]). Fehlt einer der Links oder führt er
//! nirgendwohin, meldet `pflicht` das für Veröffentlichen; das Veröffentlichen bleibt möglich.
//! Social-Media-Links nehmen nur `https://` und eine Plattform aus `sozial::PLATTFORMEN`.
//!
//! Bis Etappe 4b gab es ein zweites Logo-Element, ein eigenes Copyright je Sprache und einen freien
//! Kontaktblock. Ihre Einträge im Entwurf überliest `laden`; mit dem nächsten Speichern fallen sie weg.

use super::aufbau::SeiteKurz;
use super::angaben::Angaben;
use super::stand::{Kontaktdaten, Logo, Rahmen, Rechtslink, SozialLink, Stand};
use super::{favicon, sozial};
use crate::befehle::{arg, Kontext};
use crate::bilder;
use crate::medien::metadaten::{self, Bereinigt};
use crate::db;
use crate::zeit::{Dauer, Zeitpunkt};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{DefaultBodyLimit, Multipart, Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::SqliteConnection;
use uuid::Uuid;

/// Höchstlänge einer Adresse.
pub const URL_MAX: usize = 2000;
/// Höchstens so viele Social-Media-Links.
const SOZIAL_MAX: usize = 20;
/// Ein Körper darf ein Bild der Höchstgröße und die Verpackung tragen.
const MAX_KOERPER: usize = bilder::MAX_BYTES + 64 * 1024;

pub fn routen() -> axum::Router<Status> {
    Router::new()
        .route("/api/website/logo", post(hochladen).layer(DefaultBodyLimit::max(MAX_KOERPER)))
        .route("/api/website/logo/{sha}", get(bearbeitung_ausliefern))
}

/// Kopf und Fuß des Entwurfs; ein verdorbener Eintrag zählt als leer.
pub async fn laden(c: &mut SqliteConnection) -> Ergebnis<Rahmen> {
    let v: Value = sqlx::query_scalar("SELECT rahmen FROM website WHERE id = 1").fetch_one(&mut *c).await?;
    Ok(serde_json::from_value(v).unwrap_or_else(|e| {
        tracing::error!("Kopf und Fuß der Website sind nicht lesbar: {e}");
        Rahmen::default()
    }))
}

async fn speichern(c: &mut SqliteConnection, r: &Rahmen) -> Ergebnis<()> {
    sqlx::query("UPDATE website SET rahmen = $1, geaendert = (SELECT jetzt FROM uhr) WHERE id = 1").bind(serde_json::to_value(r)?).execute(&mut *c).await?;
    Ok(())
}

// ------------------------------------------------------------ Prüfen

/// Ist `u` eine erlaubte Adresse: `https://…`, `http://…` oder ein Pfad auf dieser Website (`/…`,
/// nie `//…`)? Ohne Leerraum, Steuerzeichen, Backslash, Anführungszeichen und spitze Klammern; bei
/// `http(s)` mit Host und ohne Zugangsdaten vor dem Host (`https://gut@boese.example`).
/// `javascript:`, `data:` und alles andere nicht.
pub fn url_ok(u: &str) -> bool {
    if u.is_empty() || u.len() > URL_MAX { return false; }
    if u.chars().any(|c| c.is_whitespace() || c.is_control() || "\\\"'<>`".contains(c)) { return false; }
    if let Some(rest) = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://")) {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        // Nur ASCII im Host (Umlaut-Domains in der xn--Schreibweise): Verwechselbare Zeichen
        // (kyrillisches „е“ statt „e“) täuschen sonst eine bekannte Adresse vor.
        return !host.is_empty() && !host.contains('@') && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c)) && !host.starts_with('.') && !host.starts_with(':');
    }
    super::darstellung::lokales_ziel(u).is_some()
}

/// Prüft eine Adresse; das Schema darf groß geschrieben sein (es wird klein).
pub fn url_pruefen(roh: &str) -> Ergebnis<String> {
    let t = roh.trim();
    let klein = t.get(..8).map(str::to_ascii_lowercase).unwrap_or_default();
    let u = if klein.starts_with("https://") { format!("https://{}", &t[8..]) } else if klein.starts_with("http://") { format!("http://{}", &t[7..]) } else { t.to_string() };
    if url_ok(&u) { return Ok(u); }
    Err(Fehler::ungueltig("Diese Adresse ist nicht möglich. Erlaubt sind https://…, http://… und Pfade auf dieser Website, die mit / beginnen; Umlaute im Namen der Website in der xn--Schreibweise.").mit_details(json!({ "feld": "url" })))
}

fn rechtslink_lesen(v: &Value) -> Ergebnis<Option<Rechtslink>> {
    if v.is_null() { return Ok(None); }
    if !v.is_object() { return Err(Fehler::ungueltig("Impressum und Datenschutzerklärung brauchen eine Seite oder eine Adresse.")); }
    let seite = v.get("seite").filter(|x| !x.is_null());
    let url = v.get("url").and_then(Value::as_str).map(str::trim).filter(|x| !x.is_empty());
    match (seite, url) {
        (Some(s), None) => {
            let id = s.as_str().and_then(|s| Uuid::parse_str(s.trim()).ok()).ok_or_else(|| Fehler::ungueltig("Diese Seite gibt es nicht (mehr)."))?;
            Ok(Some(Rechtslink { seite: Some(id), url: None }))
        }
        (None, Some(u)) => Ok(Some(Rechtslink { seite: None, url: Some(url_pruefen(u)?) })),
        (None, None) => Ok(None),
        _ => Err(Fehler::ungueltig("Bitte wähle entweder eine Seite oder eine Adresse.")),
    }
}

fn sozial_lesen(v: &Value) -> Ergebnis<Vec<SozialLink>> {
    if v.is_null() { return Ok(Vec::new()); }
    let liste = v.as_array().ok_or_else(|| Fehler::ungueltig("Die Social-Media-Links haben nicht die erwartete Form."))?;
    if liste.len() > SOZIAL_MAX { return Err(Fehler::ungueltig(format!("Höchstens {SOZIAL_MAX} Social-Media-Links."))); }
    let mut aus = Vec::new();
    for x in liste {
        let plattform: String = arg(x, "plattform")?;
        if sozial::plattform(&plattform).is_none() { return Err(Fehler::ungueltig(format!("Unbekannte Plattform: {plattform}"))); }
        let url = url_pruefen(&arg::<String>(x, "url")?)?;
        if !url.starts_with("https://") { return Err(Fehler::ungueltig("Social-Media-Links brauchen eine Adresse mit https://.").mit_details(json!({ "feld": "url" }))); }
        aus.push(SozialLink { plattform, url });
    }
    Ok(aus)
}

/// `website_rahmen_setzen`: siehe Moduldoku. Eine neu gewählte Seite muss es geben. Antwort wie
/// `aufbau::oberflaeche`.
pub async fn setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    // Was es ab Etappe 4b nicht mehr gibt (Copyright, Kontaktblock, zweites Logo), lehnt der Kern ab.
    if let Some(f) = a.as_object().into_iter().flat_map(|o| o.keys()).find(|f| !matches!(f.as_str(), "impressum" | "datenschutz" | "nutzungsbedingungen" | "sozial" | "kontaktZeigen")) {
        return Err(Fehler::ungueltig(format!("Kopf und Fuß kennen die Angabe „{f}“ nicht.")));
    }
    let feld = |n: &str| a.get(n).cloned();
    let mut tx = db::schreiben(&k.z.db).await?;
    let alt = laden(&mut tx).await?;
    let mut r = alt.clone();
    if let Some(v) = feld("impressum") { r.impressum = rechtslink_lesen(&v)?; }
    if let Some(v) = feld("datenschutz") { r.datenschutz = rechtslink_lesen(&v)?; }
    if let Some(v) = feld("nutzungsbedingungen") { r.nutzungsbedingungen = rechtslink_lesen(&v)?; }
    if let Some(v) = feld("sozial") { r.sozial = sozial_lesen(&v)?; }
    if let Some(v) = feld("kontaktZeigen") { r.kontakt_zeigen = v.as_bool().ok_or_else(|| Fehler::ungueltig("kontaktZeigen ist true oder false."))?; }
    for (neu, vorher) in [(&r.impressum, &alt.impressum), (&r.datenschutz, &alt.datenschutz), (&r.nutzungsbedingungen, &alt.nutzungsbedingungen)] {
        let Some(id) = neu.as_ref().and_then(|x| x.seite).filter(|id| vorher.as_ref().and_then(|x| x.seite) != Some(*id)) else { continue };
        let da: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1 AND ort = 'seite' AND geloescht_am IS NULL)").bind(id).fetch_one(&mut *tx).await?;
        if !da { return Err(Fehler::ungueltig("Diese Seite gibt es nicht (mehr).")); }
    }
    if r != alt {
        speichern(&mut tx, &r).await?;
    }
    tx.commit().await?;
    super::aufbau::oberflaeche_laden(k).await
}

// ------------------------------------------------------------ Logo

fn logo_adresse(l: &Logo) -> String { format!("/api/website/logo/{}", l.sha256) }

async fn hochladen(State(z): State<Status>, mp: Result<Multipart, MultipartRejection>) -> Response {
    let mut r = match hochladen_pruefen(&z, mp).await {
        Ok(v) => Json(v).into_response(),
        Err(f) => f.into_response(),
    };
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
    r
}

/// Ein Logo, wie es auf die Website geht: die Datei ohne Metadaten in ihrer Bildart, die
/// `medien::typ_erkennen` am Inhalt erkennt (nie am Namen). Rein rechnend, ohne zu dekodieren.
pub fn logo_aus(daten: &[u8]) -> Ergebnis<Bereinigt> {
    metadaten::fuer_die_website(crate::medien::typ_erkennen(daten, ""), daten)
}

/// Der Medientyp eines gespeicherten Logos als feste Zeichenkette (für die Antwort).
pub(super) fn logo_typ(typ: &str) -> Option<&'static str> { crate::medien::BILDTYPEN.iter().copied().find(|t| *t == typ) }

async fn hochladen_pruefen(z: &Status, mp: Result<Multipart, MultipartRejection>) -> Ergebnis<Value> {
    let mut mp = mp.map_err(|_| Fehler::ungueltig("Erwartet wird ein Bild als multipart/form-data im Feld „bild“."))?;
    let mut bild = None;
    while let Some(mut feld) = mp.next_field().await.map_err(favicon::uebertragung)? {
        if feld.name() == Some("bild") { bild = Some(favicon::feld_lesen(&mut feld, bilder::MAX_BYTES, "Das Bild ist zu groß (höchstens 15 MB).").await?); }
    }
    let daten = bild.ok_or_else(|| Fehler::ungueltig("Es wurde kein Bild übertragen (Feld „bild“)."))?;
    // Außerhalb der Laufzeit-Threads: Eine Datei bis 15 MB zu zerlegen braucht etwas Zeit.
    let b = tokio::task::spawn_blocking(move || logo_aus(&daten)).await.map_err(|_| Fehler::intern("Das Bild ließ sich nicht prüfen."))??;
    let sha = hex::encode(Sha256::digest(&b.daten));
    let mut tx = db::schreiben(&z.db).await?;
    sqlx::query("INSERT INTO website_logos (sha256, typ, daten, breite, hoehe) VALUES ($1, $2, $3, $4, $5) ON CONFLICT (sha256) DO NOTHING")
        .bind(&sha)
        .bind(b.typ)
        .bind(&b.daten)
        .bind(i64::from(b.breite))
        .bind(i64::from(b.hoehe))
        .execute(&mut *tx)
        .await?;
    let mut r = laden(&mut tx).await?;
    r.logo = Some(Logo { sha256: sha.clone(), typ: b.typ.to_string(), breite: b.breite, hoehe: b.hoehe });
    speichern(&mut tx, &r).await?;
    tx.commit().await?;
    let mut c = z.db.acquire().await?;
    Ok(json!({ "rahmen": logos_json(&laden(&mut c).await?) }))
}

/// `website_logo_entfernen`; Antwort wie `aufbau::oberflaeche`.
pub async fn logo_entfernen(k: &Kontext) -> Ergebnis<Value> {
    let mut tx = db::schreiben(&k.z.db).await?;
    let mut r = laden(&mut tx).await?;
    if r.logo.take().is_some() {
        speichern(&mut tx, &r).await?;
    }
    tx.commit().await?;
    super::aufbau::oberflaeche_laden(k).await
}

/// Nur die Logos (für die Antwort des Uploads; die übrigen Felder lädt die Oberfläche ohnehin).
fn logos_json(r: &Rahmen) -> Value {
    let l = |x: &Option<Logo>| x.as_ref().map(|l| json!({ "sha256": l.sha256, "typ": l.typ, "breite": l.breite, "hoehe": l.hoehe, "adresse": logo_adresse(l) }));
    json!({ "logo": l(&r.logo) })
}

fn sha_ok(sha: &str) -> bool { sha.len() == 64 && sha.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)) }

fn bild_antwort(daten: Vec<u8>, typ: &'static str, sha: &str, h: &HeaderMap, cache: &'static str) -> Response {
    let etag = format!("\"{sha}\"");
    let unveraendert = h.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    let mut r = if unveraendert { StatusCode::NOT_MODIFIED.into_response() } else { ([(header::CONTENT_TYPE, HeaderValue::from_static(typ))], daten).into_response() };
    let k = r.headers_mut();
    k.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    if let Ok(v) = HeaderValue::from_str(&etag) { k.insert(header::ETAG, v); }
    k.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    k.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; sandbox"));
    r
}

async fn bearbeitung_ausliefern(State(z): State<Status>, Path(sha): Path<String>, h: HeaderMap) -> Response {
    let r: Ergebnis<Response> = async {
        let nicht = || Fehler::nicht_gefunden("Dieses Logo gibt es nicht (mehr).");
        if !sha_ok(&sha) { return Err(nicht()); }
        let zeile: Option<(Vec<u8>, String)> = sqlx::query_as("SELECT daten, typ FROM website_logos WHERE sha256 = $1").bind(&sha).fetch_optional(&z.db).await?;
        let (daten, typ) = zeile.ok_or_else(nicht)?;
        Ok(bild_antwort(daten, logo_typ(&typ).ok_or_else(nicht)?, &sha, &h, "private, max-age=86400"))
    }
    .await;
    r.unwrap_or_else(IntoResponse::into_response)
}

/// Löscht Logos und Favicons, die weder der Entwurf noch eine aufbewahrte Veröffentlichung nennt
/// (älter als eine Stunde, damit nichts verschwindet, was gerade hochgeladen wird). Ältere Stände
/// nennen noch ein zweites Logo-Element (`logoZweit`).
pub async fn aufraeumen(z: &Status) -> Ergebnis<u64> {
    Ok(sqlx::query(
        "DELETE FROM website_logos WHERE erstellt < $1 \
         AND NOT EXISTS (SELECT 1 FROM website w WHERE json_extract(w.rahmen, '$.logo.sha256') = website_logos.sha256 OR json_extract(w.rahmen, '$.logoZweit.sha256') = website_logos.sha256) \
         AND NOT EXISTS (SELECT 1 FROM veroeffentlichungen v WHERE json_extract(v.inhalt, '$.rahmen.logo.sha256') = website_logos.sha256 OR json_extract(v.inhalt, '$.rahmen.logoZweit.sha256') = website_logos.sha256 \
         OR json_extract(v.inhalt, '$.favicon.sha256') = website_logos.sha256)",
    )
    .bind(Zeitpunkt::jetzt() - Dauer::stunden(1))
    .execute(&z.db)
    .await?
    .rows_affected())
}

// ------------------------------------------------------------ Veröffentlichung und Bearbeitung

/// Was die Veröffentlichung enthält: ein Logo, das es gibt, Seiten nur, wenn `seite_ok` sie
/// kennt, Adressen nur geprüft, Social-Media-Links nur bekannter Plattformen mit `https://`, die
/// Kontaktangaben nur auf Wunsch und mit E-Mail.
pub fn projizieren(r: &Rahmen, seite_ok: &dyn Fn(Uuid) -> bool, logo_da: &dyn Fn(&str) -> bool, a: &Angaben) -> Rahmen {
    let recht = |x: &Option<Rechtslink>| -> Option<Rechtslink> {
        let x = x.as_ref()?;
        match (&x.seite, &x.url) {
            (Some(id), _) if seite_ok(*id) => Some(Rechtslink { seite: Some(*id), url: None }),
            (None, Some(u)) if url_ok(u) => Some(Rechtslink { seite: None, url: Some(u.clone()) }),
            _ => None,
        }
    };
    Rahmen {
        logo: r.logo.clone().filter(|l| logo_da(&l.sha256)),
        impressum: recht(&r.impressum),
        datenschutz: recht(&r.datenschutz),
        nutzungsbedingungen: recht(&r.nutzungsbedingungen),
        sozial: r.sozial.iter().filter(|s| sozial::plattform(&s.plattform).is_some() && s.url.starts_with("https://") && url_ok(&s.url)).cloned().collect(),
        kontakt_zeigen: false,
        kontaktdaten: (r.kontakt_zeigen && !a.email.is_empty()).then(|| Kontaktdaten { email: a.email.clone(), telefon: a.telefon.clone() }),
    }
}

/// Wie ein Link zu Impressum oder Datenschutzerklärung steht: `ok`, `fehlt`, `geloescht`,
/// `geschuetzt` (die Seite hat ein Passwort), `platzhalter` (die Angaben sind noch einzufügen) oder
/// `ungueltig`; dazu der Titel der Seite.
fn rechtslink_zustand<'a>(x: &Option<Rechtslink>, seiten: &'a [SeiteKurz]) -> (&'static str, Option<&'a str>) {
    let Some(x) = x else { return ("fehlt", None) };
    match (&x.seite, &x.url) {
        (Some(id), _) => match seiten.iter().find(|s| s.id == *id) {
            None => ("geloescht", None),
            Some(s) if s.geschuetzt => ("geschuetzt", Some(&s.titel)),
            Some(s) if s.platzhalter => ("platzhalter", Some(&s.titel)),
            Some(s) => ("ok", Some(&s.titel)),
        },
        (None, Some(u)) if url_ok(u) => ("ok", None),
        _ => ("ungueltig", None),
    }
}

/// Pflichtangaben für Veröffentlichen: `[{art: "impressum"|"datenschutz", zustand}]` für jeden
/// Link, der fehlt, nirgendwohin führt oder zu einem Platzhalter. Nutzungsbedingungen sind
/// freiwillig und zählen erst, wenn es sie gibt. Sperrt nichts.
pub fn pflicht(r: &Rahmen, seiten: &[SeiteKurz]) -> Vec<Value> {
    [("impressum", &r.impressum), ("datenschutz", &r.datenschutz), ("nutzungsbedingungen", &r.nutzungsbedingungen)]
        .into_iter()
        .filter(|(art, x)| *art != "nutzungsbedingungen" || x.is_some())
        .filter_map(|(art, x)| {
            let (z, _) = rechtslink_zustand(x, seiten);
            (z != "ok").then(|| json!({ "art": art, "zustand": z }))
        })
        .collect()
}

/// Kopf und Fuß in der Form der Oberfläche: `{logo, impressum, datenschutz, nutzungsbedingungen,
/// sozial, plattformen, kontaktZeigen}`.
pub fn fuer_oberflaeche(r: &Rahmen, seiten: &[SeiteKurz]) -> Value {
    let mut v = logos_json(r);
    for (n, x) in [("impressum", &r.impressum), ("datenschutz", &r.datenschutz), ("nutzungsbedingungen", &r.nutzungsbedingungen)] {
        let (zustand, titel) = rechtslink_zustand(x, seiten);
        v[n] = match x {
            Some(x) => json!({ "seite": x.seite, "url": x.url, "zustand": zustand, "titel": titel }),
            None => Value::Null,
        };
    }
    v["sozial"] = json!(r.sozial);
    v["plattformen"] = json!(sozial::PLATTFORMEN.iter().map(|p| json!({ "kennung": p.kennung, "name": p.name })).collect::<Vec<_>>());
    v["kontaktZeigen"] = json!(r.kontakt_zeigen);
    v
}

/// Kopf und Fuß eines veröffentlichten Stands für die Oberfläche: das Logo unter seiner Adresse für
/// die Oberfläche.
pub fn aus_stand(st: &Stand) -> Value {
    let r = &st.rahmen;
    let recht = |x: &Option<Rechtslink>| x.as_ref().map(|x| json!({ "seite": x.seite, "url": x.url, "zustand": "ok" }));
    let mut v = logos_json(r);
    v["impressum"] = json!(recht(&r.impressum));
    v["datenschutz"] = json!(recht(&r.datenschutz));
    v["nutzungsbedingungen"] = json!(recht(&r.nutzungsbedingungen));
    v["sozial"] = json!(r.sozial);
    v["kontaktdaten"] = json!(r.kontaktdaten);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eingaben_werden_geprueft() {
        let id = Uuid::new_v4();
        assert_eq!(rechtslink_lesen(&json!({ "seite": id.to_string() })).unwrap().unwrap().seite, Some(id));
        assert_eq!(rechtslink_lesen(&json!({ "url": " https://beispiel.example.org/impressum " })).unwrap().unwrap().url.as_deref(), Some("https://beispiel.example.org/impressum"));
        assert!(rechtslink_lesen(&json!({ "url": "javascript:alert(1)" })).is_err());
        assert!(rechtslink_lesen(&json!({ "seite": id.to_string(), "url": "/x" })).is_err());
        assert_eq!(rechtslink_lesen(&json!(null)).unwrap(), None);
        assert!(sozial_lesen(&json!([{ "plattform": "instagram", "url": "http://instagram.example/x" }])).is_err(), "nur https");
        assert!(sozial_lesen(&json!([{ "plattform": "myspace", "url": "https://x.example" }])).is_err());
        assert!(sozial_lesen(&json!([{ "plattform": "x", "url": "javascript:alert(1)" }])).is_err());
        assert_eq!(sozial_lesen(&json!([{ "plattform": "mastodon", "url": "https://beispiel.example.org/@alex" }])).unwrap().len(), 1);
    }

    #[test]
    fn kontaktangaben_nur_auf_wunsch() {
        let a = Angaben { email: "alex@example.org".into(), telefon: "+49 30 1234567".into(), ..Default::default() };
        let mut r = Rahmen::default();
        assert_eq!(projizieren(&r, &|_| true, &|_| true, &a).kontaktdaten, None);
        r.kontakt_zeigen = true;
        let p = projizieren(&r, &|_| true, &|_| true, &a);
        assert_eq!(p.kontaktdaten, Some(Kontaktdaten { email: "alex@example.org".into(), telefon: "+49 30 1234567".into() }));
        assert!(!p.kontakt_zeigen, "der Wunsch selbst bleibt im Entwurf");
        assert_eq!(projizieren(&r, &|_| true, &|_| true, &Angaben::default()).kontaktdaten, None, "ohne E-Mail nichts");
    }

    fn kodiert(bild: &image::RgbaImage, format: image::ImageFormat) -> Vec<u8> {
        let mut aus = Vec::new();
        match format {
            image::ImageFormat::Jpeg => image::DynamicImage::ImageRgba8(bild.clone()).to_rgb8().write_to(&mut std::io::Cursor::new(&mut aus), format).unwrap(),
            _ => bild.write_to(&mut std::io::Cursor::new(&mut aus), format).unwrap(),
        }
        aus
    }

    /// Jede Bildart bleibt, wie sie ist, mit ihren Bytes und Maßen: kein Zuschneiden, kein
    /// Verkleinern, kein neues Format. Nur Metadaten fallen weg.
    #[test]
    fn logo_bleibt_wie_hochgeladen() {
        // Ein rotes Rechteck mit durchsichtigem Rand: Der Rand bleibt.
        let mut b = image::RgbaImage::from_pixel(60, 40, image::Rgba([0, 0, 0, 0]));
        for x in 10..30 { for y in 5..15 { b.put_pixel(x, y, image::Rgba([200, 20, 20, 255])); } }
        for (format, typ) in [(image::ImageFormat::Png, "image/png"), (image::ImageFormat::Jpeg, "image/jpeg"), (image::ImageFormat::WebP, "image/webp"), (image::ImageFormat::Gif, "image/gif")] {
            let roh = kodiert(&b, format);
            let l = logo_aus(&roh).unwrap();
            assert_eq!((l.typ, l.breite, l.hoehe), (typ, 60, 40), "{typ}");
            assert_eq!(l.daten, roh, "{typ}: dieselben Bytes");
            assert_eq!(logo_typ(l.typ), Some(typ));
        }
        // Größer als früher erlaubt (1024 Pixel): bleibt so groß.
        let gross = kodiert(&image::RgbaImage::from_pixel(1600, 200, image::Rgba([10, 20, 30, 255])), image::ImageFormat::Png);
        assert_eq!((logo_aus(&gross).unwrap().breite, logo_aus(&gross).unwrap().hoehe), (1600, 200));
        // Ein Kommentar mit Namen im JPEG fällt weg, die Bilddaten bleiben.
        let roh = kodiert(&b, image::ImageFormat::Jpeg);
        let mut mit = roh[..2].to_vec();
        mit.extend_from_slice(&[0xFF, 0xFE, 0, 15]);
        mit.extend_from_slice(b"Alex Beispiel");
        mit.extend_from_slice(&roh[2..]);
        let l = logo_aus(&mit).unwrap();
        assert_eq!((l.typ, &l.daten), ("image/jpeg", &roh));
        // SVG (kann Skript tragen), Text und Leeres: abgelehnt.
        for falsch in [&b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"[..], b"Hallo", b""] {
            assert_eq!(logo_aus(falsch).unwrap_err().code, "ungueltig");
        }
        assert_eq!(logo_typ("image/svg+xml"), None);
    }
}
