//! Betrieb: Sicherungen, Stand und Diagnose, Hintergrundaufgaben einer Website.
//!
//! - `sicherung`: verschlüsselte Sicherungen (age) von Datenbank und Dateien einer Website
//!
//! Die Werkstatt ist ein Einzelplatz (docs/UMBAU.md, E4): Jeder Befehl gilt der geöffneten
//! Website, und jeder ändernde steht danach im Protokoll (`befehle::ausfuehren`). Sprache der
//! Oberfläche und Wiederherstellungsschlüssel gehören der Werkstatt (`werkstatt.rs`); sie setzt
//! den Empfänger der Sicherung in jeder Website ([`empfaenger_setzen`]).

pub mod sicherung;

use crate::befehle::{lesen, schreiben, Kontext, Vertrag};
use crate::fehler::{Ergebnis, Fehler};
use crate::schluesselbund::Art;
use crate::web::Status;
use crate::zeit::{Dauer, Zeitpunkt};
use axum::body::Body;
use axum::extract::{Path as Pfad, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const BEFEHLE: &[Vertrag] = &[
    lesen("diagnose"),
    // Sicherung
    lesen("sicherung_liste"),
    schreiben("sicherung_anlegen"),
];

/// Schlüssel in `einstellungen` (mit Bereichspräfix, damit nichts mit anderen Bereichen kollidiert).
/// Bis zur Werkstatt stand unter `betrieb.oberflaeche` die Sprache der Oberfläche; der Eintrag
/// bleibt in alten Websites liegen und wird nicht mehr gelesen.
pub const EINSTELLUNG_SICHERUNG: &str = "betrieb.sicherung";

/// Die Sprachen der Oberfläche (`werkstatt.json`).
pub const SPRACHEN: [&str; 4] = ["de", "en", "fr", "es"];

pub async fn ausfuehren(k: &Kontext, name: &str, _a: &Value) -> Option<Ergebnis<Value>> {
    let z = &k.z;
    Some(match name {
        "diagnose" => diagnose(z).await,
        "sicherung_liste" => sicherung_liste(z).await,
        "sicherung_anlegen" => sicherung_anlegen(z).await,
        _ => return None,
    })
}

pub fn routen() -> Router<Status> {
    Router::new().route("/api/sicherungen/{id}", get(sicherung_herunterladen))
}

/// Höchste Migration, die dieses Programm mitbringt.
pub fn schema_eingebaut() -> i64 {
    sqlx::migrate!("./migrationen").iter().map(|m| m.version).max().unwrap_or(0)
}

// ------------------------------------------------------------ Einstellungen

async fn einstellung_lesen<T: DeserializeOwned + Default>(z: &Status, schluessel: &str) -> Ergebnis<T> {
    Ok(crate::db::einstellung(&z.db, schluessel).await?.and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default())
}

/// Liest eine Einstellung, ändert sie und schreibt sie zurück, in einer Transaktion mit
/// Schreibsperre: Zwei Änderungen zugleich überschreiben einander nie mit einem alten Stand (etwa
/// den Empfänger der Sicherung). Scheitert `aendern`, bleibt alles, wie es war.
pub(crate) async fn einstellung_aendern<T, R>(z: &Status, schluessel: &str, aendern: impl FnOnce(&mut T) -> Ergebnis<R>) -> Ergebnis<(T, R)>
where
    T: Serialize + DeserializeOwned + Default,
{
    let mut tx = crate::db::schreiben(&z.db).await?;
    let alt: Option<Value> = sqlx::query_scalar("SELECT wert FROM einstellungen WHERE schluessel = $1").bind(schluessel).fetch_optional(&mut *tx).await?;
    let mut t: T = alt.and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    let r = aendern(&mut t)?;
    sqlx::query(crate::db::sql!(
        "INSERT INTO einstellungen (schluessel, wert, geaendert) VALUES ($1, $2, {}) \
         ON CONFLICT (schluessel) DO UPDATE SET wert = excluded.wert, geaendert = excluded.geaendert",
        crate::db::JETZT
    ))
    .bind(schluessel)
    .bind(serde_json::to_value(&t)?)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((t, r))
}

// ------------------------------------------------------------ Sicherung

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
struct SicherungsEinstellung {
    /// Fest täglich (docs/VEREINFACHUNG.md 4.7): Nur „aus“ (setzen allein Prüfungen direkt in der
    /// Datenbank) schaltet die geplanten Sicherungen ab; jeder andere Wert, auch ein früher
    /// gespeichertes „woechentlich“, gilt als täglich (`sicherung::faellig`).
    rhythmus: String,
    /// Öffentlicher age-Empfänger; der private Schlüssel ist nur beim Betreiber.
    empfaenger: Option<String>,
    eingerichtet: Option<String>,
}

/// Wie viele fertige Sicherungen (geplant und manuell) mindestens bleiben, fest wie der Rhythmus
/// (`sicherung::zu_loeschen`); ein früher gespeichertes `aufbewahren` gilt nicht mehr.
pub const AUFBEWAHREN: usize = 10;

impl Default for SicherungsEinstellung {
    fn default() -> Self {
        SicherungsEinstellung { rhythmus: "taeglich".into(), empfaenger: None, eingerichtet: None }
    }
}

pub(crate) async fn quelle(z: &Status) -> Ergebnis<sicherung::Quelle> { sicherung::Quelle::von(&z.konfig, &z.db).await }

/// Wo die Sicherungen dieser Website liegen.
pub(crate) async fn orte(z: &Status) -> Ergebnis<sicherung::Orte> { Ok(sicherung::Orte::von(&z.konfig, crate::werkstatt::website_id(&z.db).await?)) }

/// Der Empfänger der Sicherung dieser Website, falls einer gesetzt ist.
pub(crate) async fn sicherung_empfaenger(z: &Status) -> Ergebnis<Option<String>> { empfaenger_in(&z.db).await }

/// Wie [`sicherung_empfaenger`], direkt aus einer Datenbank (auch vor einer Migration).
pub(crate) async fn empfaenger_in(db: &crate::db::Pool) -> Ergebnis<Option<String>> {
    let wert = crate::db::einstellung(db, EINSTELLUNG_SICHERUNG).await?;
    Ok(wert.and_then(|v| serde_json::from_value::<SicherungsEinstellung>(v).ok()).and_then(|e| e.empfaenger).filter(|e| sicherung::empfaenger_gueltig(e)))
}

/// Der letzte gescheiterte Versuch einer geplanten Sicherung je Website (auch einer, der keinen
/// Eintrag hinterließ, etwa weil der Ordner fehlte), bis eine gelingt.
fn fehlschlaege() -> &'static Mutex<HashMap<PathBuf, Zeitpunkt>> {
    static F: OnceLock<Mutex<HashMap<PathBuf, Zeitpunkt>>> = OnceLock::new();
    F.get_or_init(Default::default)
}

fn fehlschlag(z: &Status) -> Option<Zeitpunkt> { fehlschlaege().lock().unwrap_or_else(|e| e.into_inner()).get(&z.konfig.daten).copied() }

/// Der nächste Termin der geplanten Sicherung, als RFC 3339 (UTC) für die Oberfläche.
fn naechste(z: &Status, e: &SicherungsEinstellung, liste: &[sicherung::Eintrag]) -> Option<String> {
    e.empfaenger.as_ref()?;
    let (letzte, gescheitert) = sicherung::geplante(liste);
    let gescheitert = gescheitert.max(fehlschlag(z));
    sicherung::naechster_termin(&e.rhythmus, letzte, gescheitert, Zeitpunkt::jetzt()).map(|t| t.rfc3339_sekunden())
}

/// Der Ordner für Sicherungen, für die Oberfläche: der gewählte (oder keiner), ob er erreichbar
/// ist, der eigene Ordner der Website und wie viele Sicherungen dort liegen.
fn ordner_json(orte: &sicherung::Orte) -> Value {
    json!({
        "gewaehlt": orte.gewaehlt().map(|o| o.display().to_string()),
        "erreichbar": orte.erreichbar(),
        "eigen": orte.eigen().display().to_string(),
        "imEigenen": sicherung::anzahl_im_eigenen(orte),
    })
}

/// Setzt den Empfänger der Sicherung: den öffentlichen Teil des Wiederherstellungsschlüssels der
/// Werkstatt. `true`, wenn er sich geändert hat; dann gilt die Sicherung ab jetzt als damit
/// eingerichtet. Ältere Sicherungen bleiben mit dem alten Schlüssel lesbar.
pub(crate) async fn empfaenger_setzen(z: &Status, empfaenger: &str) -> Ergebnis<bool> {
    let empfaenger = empfaenger.trim().to_string();
    if !sicherung::empfaenger_gueltig(&empfaenger) {
        return Err(Fehler::ungueltig("Das ist kein gültiger Empfänger (age1…)."));
    }
    if sicherung_empfaenger(z).await?.as_deref() == Some(empfaenger.as_str()) {
        return Ok(false);
    }
    let (_, geaendert) = einstellung_aendern(z, EINSTELLUNG_SICHERUNG, move |e: &mut SicherungsEinstellung| {
        if e.empfaenger.as_deref() == Some(empfaenger.as_str()) {
            return Ok(false);
        }
        e.empfaenger = Some(empfaenger);
        e.eingerichtet = Some(sicherung::jetzt());
        Ok(true)
    })
    .await?;
    Ok(geaendert)
}

async fn empfaenger(z: &Status) -> Ergebnis<String> {
    let e: SicherungsEinstellung = einstellung_lesen(z, EINSTELLUNG_SICHERUNG).await?;
    e.empfaenger.ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_eingerichtet", "Die Sicherung ist noch nicht eingerichtet: Es fehlt der Wiederherstellungsschlüssel. Er entsteht beim Einrichten von Publisher."))
}

async fn sicherung_anlegen(z: &Status) -> Ergebnis<Value> {
    let empf = empfaenger(z).await?;
    let e = sicherung::anlegen_im_hintergrund(quelle(z).await?, empf, "manuell").await?;
    Ok(sicherung_json(&e))
}

fn sicherung_json(e: &sicherung::Eintrag) -> Value {
    let mut v = serde_json::to_value(e).unwrap_or(Value::Null);
    if e.status == "fertig" {
        v["download"] = json!(format!("/api/sicherungen/{}", e.id));
    }
    v
}

async fn sicherung_liste(z: &Status) -> Ergebnis<Value> {
    let e: SicherungsEinstellung = einstellung_lesen(z, EINSTELLUNG_SICHERUNG).await?;
    let orte = orte(z).await?;
    let eintraege = sicherung::liste(&orte);
    let liste: Vec<Value> = eintraege.iter().map(sicherung_json).collect();
    Ok(json!({
        "sicherungen": liste,
        "ordner": ordner_json(&orte),
        "eingerichtet": e.empfaenger.is_some(),
        // Fingerabdruck des Empfängers: Sicherungen mit einem anderen sind für einen anderen
        // Schlüssel verschlüsselt (etwa nach einem Wechsel); die Oberfläche hebt sie hervor.
        "schluessel": e.empfaenger.as_deref().map(sicherung::fingerabdruck),
        "naechste": naechste(z, &e, &eintraege),
    }))
}

/// `GET /api/sicherungen/{id}`: die verschlüsselte Datei einer fertigen Sicherung. Ohne den
/// Wiederherstellungsschlüssel ist sie nicht lesbar; den Router bedient nur das eigene Fenster.
async fn sicherung_herunterladen(State(z): State<Status>, Pfad(id): Pfad<String>) -> Response {
    let id = id.trim_end_matches(".age").to_string();
    let ergebnis = async {
        let nicht_da = || Fehler::nicht_gefunden("Diese Sicherung gibt es nicht (mehr).");
        let orte = orte(&z).await?;
        let e = sicherung::eintrag_lesen(&orte, &id).ok_or_else(nicht_da)?;
        let p = sicherung::datei(&orte, &id).ok_or_else(nicht_da)?;
        let f = tokio::fs::File::open(&p).await?;
        let laenge = f.metadata().await?.len();
        Ok::<_, Fehler>((e, f, laenge))
    }
    .await;
    match ergebnis {
        Ok((e, f, laenge)) => {
            let mut r = Response::new(Body::from_stream(tokio_util::io::ReaderStream::new(f)));
            let k = r.headers_mut();
            k.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream"));
            k.insert(header::CONTENT_LENGTH, HeaderValue::from(laenge));
            k.insert(header::CACHE_CONTROL, HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
            if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", sicherung::dateiname(&e))) {
                k.insert(header::CONTENT_DISPOSITION, v);
            }
            r
        }
        Err(f) => f.into_response(),
    }
}

// ------------------------------------------------------------ Diagnose

fn pruefung(id: &str, titel: &str, stufe: &str, text: impl Into<String>) -> Value {
    json!({ "id": id, "titel": titel, "stufe": stufe, "ok": stufe == "ok", "text": text.into() })
}

/// Was auf diesem Rechner über die Website wahr ist, in einfachen Sätzen: was ist, und was zu tun
/// ist. Einzelheiten zu Fehlern stehen im Programmprotokoll.
async fn diagnose(z: &Status) -> Ergebnis<Value> {
    let mut p = Vec::new();
    // `quick_check` liest die ganze Datei; eine Website ist klein.
    let befund: Vec<String> = sqlx::query_scalar("PRAGMA quick_check(5)").fetch_all(&z.db).await.unwrap_or_else(|f| vec![f.to_string()]);
    let db_ok = befund == ["ok"];
    if !db_ok {
        tracing::error!("Diagnose: Datenbank: {}", befund.join("; "));
    }
    p.push(pruefung("datenbank", "Datenbank", if db_ok { "ok" } else { "fehler" }, if db_ok { "In Ordnung." } else { "Die Datenbank ist beschädigt. Bewahre die vorhandenen Sicherungen auf, am besten als Kopie auf einem anderen Datenträger." }));

    let schema = crate::db::schema_stand(&z.db).await.unwrap_or(0);
    let eingebaut = schema_eingebaut();
    p.push(if schema == eingebaut {
        pruefung("schema", "Datenbankschema", "ok", format!("Stand {schema}."))
    } else {
        pruefung("schema", "Datenbankschema", "warnung", format!("Stand {schema}; dieses Programm bringt Stand {eingebaut} mit. Die Website stammt wohl aus einer neueren Fassung von Publisher."))
    });

    let ok = crate::werkstatt::ordner_beschreibbar(&z.konfig.daten);
    if !ok {
        tracing::warn!("Diagnose: {} ist nicht beschreibbar", z.konfig.daten.display());
    }
    p.push(pruefung("ordner", "Ordner der Website", if ok { "ok" } else { "fehler" }, if ok { "Beschreibbar." } else { "Nicht beschreibbar: Publisher kann weder Dateien noch Sicherungen speichern. Prüfe die Rechte des Ordners." }));

    // Probe: schreiben, lesen, entfernen. Bis Publisher dort Schlüssel ablegt (Phase 2 und 3), ist
    // ein unerreichbarer Schlüsselbund nur eine Warnung.
    let bund = &z.konfig.schluesselbund;
    let website = crate::werkstatt::website_id(&z.db).await?.unwrap_or_else(uuid::Uuid::nil);
    p.push(match (bund.probe(website).await, bund.art()) {
        (Ok(()), Art::System) => pruefung("schluesselbund", "Schlüsselbund", "ok", "Erreichbar: Publisher kann Schlüssel dort ablegen, lesen und entfernen."),
        (Ok(()), Art::Arbeitsspeicher) => pruefung("schluesselbund", "Schlüsselbund", "ok", "Nur im Arbeitsspeicher (Prüfbetrieb): Einträge gehen beim Beenden verloren."),
        (Err(_), _) => pruefung("schluesselbund", "Schlüsselbund", "warnung", "Nicht erreichbar oder gesperrt. Publisher legt dort später die Schlüssel zum Veröffentlichen ab. Entsperre den Schlüsselbund des Systems (unter Linux etwa GNOME Schlüsselbund oder KWallet) und prüfe noch einmal."),
    });

    let e: SicherungsEinstellung = einstellung_lesen(z, EINSTELLUNG_SICHERUNG).await?;
    let orte = orte(z).await?;
    p.push(match orte.gewaehlt() {
        None => pruefung("sicherungsordner", "Ordner für Sicherungen", "warnung", "Kein Ordner gewählt: Die Sicherungen liegen auf demselben Datenträger wie die Website und gehen mit ihm verloren. Wähle unter Einstellungen › Sicherung und Schlüssel einen Ordner auf einem anderen Datenträger."),
        Some(o) if !orte.erreichbar() => pruefung("sicherungsordner", "Ordner für Sicherungen", "fehler", format!("Nicht erreichbar ({}): Es entstehen keine geplanten Sicherungen. Schließe den Datenträger an oder wähle einen anderen Ordner.", o.display())),
        Some(o) if !crate::werkstatt::ordner_beschreibbar(o) => pruefung("sicherungsordner", "Ordner für Sicherungen", "fehler", format!("Nicht beschreibbar ({}): Es entstehen keine geplanten Sicherungen. Prüfe die Rechte des Ordners oder wähle einen anderen.", o.display())),
        Some(o) => pruefung("sicherungsordner", "Ordner für Sicherungen", "ok", format!("{}.", o.display())),
    });
    match &e.empfaenger {
        None => p.push(pruefung("sicherung", "Sicherung", "fehler", "Nicht eingerichtet: Es entstehen keine Sicherungen.")),
        // Ohne den Schlüssel zum Signieren entsteht keine Sicherung (docs/SICHERUNG.md); ist das
        // Schlüsselbund nicht erreichbar, sagt es die Zeile darüber.
        Some(empf) if matches!(sicherung::signatur_vorhanden(&z.konfig.schluesselbund, empf).await, Ok(false)) => p.push(pruefung(
            "sicherung",
            "Sicherung",
            "fehler",
            "Der Schlüssel zum Signieren fehlt im Schlüsselbund: Es entstehen keine Sicherungen. Erzeuge unter Einstellungen › Sicherung und Schlüssel einen neuen Wiederherstellungsschlüssel.",
        )),
        Some(empf) => {
            let liste = sicherung::liste(&orte);
            let fp = sicherung::fingerabdruck(empf);
            let letzte = liste.iter().find(|x| x.status == "fertig");
            let frisch = letzte.and_then(|l| Zeitpunkt::rfc3339_lesen(&l.erstellt)).map(|t| (Zeitpunkt::jetzt() - t) < Dauer::tage(8)).unwrap_or(false);
            let (stufe, text) = match (letzte, frisch, e.rhythmus.as_str()) {
                (Some(l), true, _) => ("ok", format!("Letzte Sicherung {}.", l.erstellt)),
                (_, _, "aus") => ("warnung", "Geplante Sicherungen sind ausgeschaltet.".to_string()),
                (Some(l), false, _) => ("warnung", format!("Die letzte Sicherung ist älter als eine Woche ({}).", l.erstellt)),
                (None, _, _) => ("warnung", "Es gibt noch keine Sicherung.".to_string()),
            };
            p.push(pruefung("sicherung", "Sicherung", stufe, format!("{text} Verschlüsselt für den Schlüssel mit Fingerabdruck {fp}; er muss zu deinem Wiederherstellungsschlüssel passen. Eine Kopie auf einem anderen Datenträger schützt, falls dieser Rechner ausfällt.")));
        }
    }

    p.push(match crate::protokoll::pruefen_mit_anker(&z.db, &z.konfig.schluesselbund).await {
        Ok(pr) => protokoll_pruefung(&pr),
        Err(f) => pruefung("protokoll", "Protokoll", "fehler", format!("Nicht prüfbar: {}", f.text)),
    });

    // Nur, wenn eine Aufgabe im Hintergrund zuletzt an einem Programmfehler abbrach
    // ([`abgeschirmt`]); sonst gibt es nichts zu sagen.
    let abgebrochen: Vec<&str> = abgebrochen(z).iter().filter_map(|k| AUFGABEN.iter().find(|(a, _)| a == k)).map(|(_, n)| *n).collect();
    if let Some((letzte, vorne)) = abgebrochen.split_last() {
        let (wer, ist) = if vorne.is_empty() { (letzte.to_string(), "ist") } else { (format!("{} und {letzte}", vorne.join(", ")), "sind") };
        // Die Namen beginnen mit einem Artikel in ASCII („der“, „die“, „das“).
        let wer = wer[..1].to_uppercase() + &wer[1..];
        p.push(pruefung("hintergrund", "Aufgaben im Hintergrund", "fehler", format!("{wer} {ist} zuletzt an einem Programmfehler abgebrochen. Die übrigen Aufgaben laufen weiter, und Publisher versucht es alle fünf Minuten wieder. Bleibt diese Meldung, starte Publisher neu; die Einzelheiten stehen im Programmprotokoll.")));
    }

    let gesamt = if p.iter().any(|x| x["stufe"] == "fehler") { "fehler" } else if p.iter().any(|x| x["stufe"] == "warnung") { "warnung" } else { "ok" };
    Ok(json!({ "zeit": sicherung::jetzt(), "fassung": crate::konfig::FASSUNG, "gesamt": gesamt, "pruefungen": p }))
}

/// Die Zeile „Protokoll“ der Diagnose: was die Kette und der Anker im Schlüsselbund zeigen, und
/// ehrlich, was nicht geprüft ist (`protokoll`, Abschnitt Anker).
fn protokoll_pruefung(pr: &crate::protokoll::Pruefung) -> Value {
    let n = pr.eintraege;
    let anker = pr.anker.as_ref();
    let nummer = anker.and_then(|a| a.nummer).unwrap_or(0);
    if let Some(b) = pr.bruch {
        return pruefung("protokoll", "Protokoll", "fehler", format!("Die Kette bricht bei Eintrag {b}: Das Protokoll wurde außerhalb von Publisher geändert."));
    }
    let (stufe, text) = match anker.map(|a| a.stand).unwrap_or("nicht_pruefbar") {
        "bestaetigt" => ("ok", format!("Die Kette der {n} Einträge ist lückenlos und passt zum Stand, den Publisher im Schlüsselbund festhält (Eintrag {nummer}).")),
        "neu" => ("ok", format!("Die Kette der {n} Einträge ist lückenlos. Ihren Stand hält Publisher ab jetzt auch im Schlüsselbund fest; was vorher geschah, kann er nicht bezeugen.")),
        "veraltet" => ("warnung", format!("Die Kette der {n} Einträge ist lückenlos. Der Stand im Schlüsselbund war älter als die Aufbewahrung und ist jetzt neu gesetzt; ob das Protokoll davor neu geschrieben wurde, ist nicht geprüft.")),
        "falsch" => ("fehler", format!("Das Protokoll passt nicht zum Stand im Schlüsselbund (Eintrag {nummer}): Einträge wurden außerhalb von Publisher entfernt oder neu geschrieben, oder die Datenbank wurde durch eine ältere ersetzt.")),
        _ => ("warnung", format!("Die Kette der {n} Einträge ist lückenlos. Den Stand im Schlüsselbund konnte Publisher nicht lesen; ob jemand das ganze Protokoll neu geschrieben hat, ist nicht geprüft.")),
    };
    pruefung("protokoll", "Protokoll", stufe, text)
}

// ------------------------------------------------------------ Hintergrund

/// Die Aufgaben einer Runde in ihrer Reihenfolge: Kennung (im Protokoll) und Name (in der
/// Diagnose).
const AUFGABEN: [(&str, &str); 7] = [
    ("papierkorb", "der Papierkorb"),
    ("website", "das Aufräumen der Website"),
    ("protokoll", "die Aufbewahrung des Protokolls"),
    ("sicherung", "die geplante Sicherung"),
    ("geplante_beitraege", "die geplanten Beiträge"),
    ("briefkasten", "der Briefkasten"),
    ("abgleich", "der Abgleich des Webspace"),
];

/// Aufgaben, die zuletzt mit einer Panik (einem Programmfehler) abbrachen, je Website: bis
/// dieselbe Aufgabe wieder ohne durchläuft.
fn paniken() -> &'static Mutex<HashMap<(PathBuf, &'static str), Zeitpunkt>> {
    static P: OnceLock<Mutex<HashMap<(PathBuf, &'static str), Zeitpunkt>>> = OnceLock::new();
    P.get_or_init(Default::default)
}

/// Die Aufgaben dieser Website, die zuletzt mit einer Panik abbrachen, in der Reihenfolge der Runde.
fn abgebrochen(z: &Status) -> Vec<&'static str> {
    let p = paniken().lock().unwrap_or_else(|e| e.into_inner());
    AUFGABEN.iter().map(|(k, _)| *k).filter(|k| p.contains_key(&(z.konfig.daten.clone(), *k))).collect()
}

/// Nur im Debug-Bau, für Tests: Diese Aufgabe der Website gerät ab jetzt in jeder Runde in Panik,
/// bis `None` das aufhebt. Kennungen wie in [`AUFGABEN`], dazu `abgleich_lauf` (mitten im Lauf
/// eines Abgleichs, `schaufenster::abgleich`).
#[cfg(debug_assertions)]
pub fn testpanik_setzen(z: &Status, aufgabe: Option<&'static str>) {
    let mut t = testpaniken().lock().unwrap_or_else(|e| e.into_inner());
    match aufgabe {
        Some(a) => t.insert(z.konfig.daten.clone(), a),
        None => t.remove(&z.konfig.daten),
    };
}

#[cfg(debug_assertions)]
fn testpaniken() -> &'static Mutex<HashMap<PathBuf, &'static str>> {
    static T: OnceLock<Mutex<HashMap<PathBuf, &'static str>>> = OnceLock::new();
    T.get_or_init(Default::default)
}

/// Nur im Debug-Bau: Soll diese Aufgabe der Website für einen Test in Panik geraten?
#[cfg(debug_assertions)]
pub(crate) fn testpanik(z: &Status, aufgabe: &str) -> bool { testpaniken().lock().unwrap_or_else(|e| e.into_inner()).get(&z.konfig.daten) == Some(&aufgabe) }

/// Der Text einer Panik, für das Programmprotokoll.
pub(crate) fn panik_text(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "ohne Text".into())
}

/// Führt eine Aufgabe der Runde aus und fängt eine Panik darin ab. Ohne das beendete die erste
/// Panik einer Aufgabe den ganzen Hintergrund der Website, still und bis zum nächsten Öffnen:
/// keine geplante Sicherung, kein Abgleich, kein Abholen mehr. So laufen die übrigen Aufgaben
/// weiter, und die abgebrochene kommt in der nächsten Runde wieder dran. `catch_unwind` statt
/// eines eigenen `tokio::spawn`: Die Aufgabe bleibt Teil der Runde, und das Schließen der Website
/// bricht sie mit ab.
async fn abgeschirmt(z: &Status, aufgabe: &'static str, f: impl std::future::Future<Output = ()>) {
    #[cfg(debug_assertions)]
    let f = async move {
        if testpanik(z, aufgabe) {
            panic!("Testpanik in der Aufgabe {aufgabe}");
        }
        f.await
    };
    let schluessel = (z.konfig.daten.clone(), aufgabe);
    match futures_util::FutureExt::catch_unwind(std::panic::AssertUnwindSafe(f)).await {
        Ok(()) => {
            paniken().lock().unwrap_or_else(|e| e.into_inner()).remove(&schluessel);
        }
        Err(p) => {
            // `{:?}`: Der Text kann Namen vom Webspace enthalten (docs/SICHERHEIT.md › 9).
            tracing::error!(aufgabe, "Hintergrund: Die Aufgabe ist mit einer Panik abgebrochen: {:?}. Die übrigen Aufgaben laufen weiter.", panik_text(&*p));
            let neu = paniken().lock().unwrap_or_else(|e| e.into_inner()).insert(schluessel, Zeitpunkt::jetzt()).is_none();
            // Ins Protokoll nur die erste Panik einer Reihe, ohne ihren Text (er kann Inhalte
            // nennen); die nächsten stehen im Programmprotokoll.
            if neu {
                let f = Fehler::neu(StatusCode::INTERNAL_SERVER_ERROR, "panik", "Die Aufgabe ist an einem Programmfehler abgebrochen.");
                crate::protokoll::automatisch(&z.db, "hintergrund", Some(aufgabe.to_string()), Some(&f)).await;
            }
        }
    }
}

/// Hintergrundaufgaben einer geöffneten Website. Die Werkstatt zweigt sie beim Öffnen einmal ab
/// (`tokio::spawn(betrieb::hintergrund(z))`) und bricht sie ab, wenn sie die Website schließt.
/// Alle fünf Minuten läuft eine [`hintergrund_runde`]; jede Aufgabe darin ist gegen eine Panik
/// abgeschirmt ([`abgeschirmt`]), die Runde als Ganzes noch einmal.
pub async fn hintergrund(z: Status) {
    match orte(&z).await {
        Ok(o) => sicherung::verwaiste_bereinigen(&o, &z.konfig.daten),
        Err(f) => tracing::warn!("Betrieb: Reste abgebrochener Sicherungen nicht geprüft: {}", f.text),
    }
    tokio::time::sleep(Duration::from_secs(30)).await;
    let mut takt = tokio::time::interval(Duration::from_secs(300));
    loop {
        takt.tick().await;
        match futures_util::FutureExt::catch_unwind(std::panic::AssertUnwindSafe(hintergrund_runde(&z))).await {
            Ok(Ok(())) => {}
            Ok(Err(f)) => tracing::warn!("Betrieb (Hintergrund): {}", f.text),
            Err(p) => tracing::error!("Betrieb (Hintergrund): Die Runde ist mit einer Panik abgebrochen: {:?}. Die nächste beginnt wie geplant.", panik_text(&*p)),
        }
    }
}

/// Eine Runde der Hintergrundaufgaben (öffentlich für Tests): Papierkorb, Website, Aufbewahrung
/// des Protokolls, geplante Sicherung; dann, nur bei eingeschalteter Website-Funktion, was ins
/// Netz geht: nachholen, was ausgeschaltet liegen blieb, geplante Beiträge, Briefkasten (alle 30
/// Minuten abholen), Abgleich des Webspace (nach dem Start, dann alle sechs Stunden). Jede Aufgabe
/// läuft, auch wenn eine frühere scheitert oder in Panik gerät.
pub async fn hintergrund_runde(z: &Status) -> Ergebnis<()> {
    // Texte und Dateien, die 30 Tage im Papierkorb liegen, endgültig löschen.
    abgeschirmt(z, "papierkorb", async {
        match crate::inhalte::papierkorb_aufraeumen(z).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(texte = n, "Papierkorb: endgültig gelöscht"),
            Err(f) => tracing::warn!("Papierkorb (Hintergrund): {}", f.text),
        }
        match crate::medien::papierkorb_aufraeumen(z).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(dateien = n, "Papierkorb: endgültig gelöscht"),
            Err(f) => tracing::warn!("Papierkorb (Hintergrund): {}", f.text),
        }
        match crate::medien::eingang_aufraeumen(z).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(dateien = n, "Bibliothek: Reste abgebrochener Annahmen entfernt"),
            Err(f) => tracing::warn!("Bibliothek (Hintergrund): {}", f.text),
        }
    })
    .await;
    // Alte Veröffentlichungen, öffentliche Ablage, Logos, gelöschte Seiten nach ihrer Frist.
    abgeschirmt(z, "website", async {
        if let Err(f) = crate::website::aufraeumen(z).await {
            tracing::warn!("Website (Hintergrund): {}", f.text);
        }
    })
    .await;
    abgeschirmt(z, "protokoll", async {
        match crate::protokoll::aufbewahren(&z.db, &z.konfig.schluesselbund).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(eintraege = n, "Protokoll: nach der Aufbewahrung gelöscht"),
            Err(f) => tracing::warn!("Protokoll (Hintergrund): {}", f.text),
        }
    })
    .await;
    // Die geplante Sicherung braucht nur diesen Rechner; sie läuft vor allem, was den Webspace
    // braucht, damit ein langsamer Server sie nie aufhält (Nachprüfung N-2).
    abgeschirmt(z, "sicherung", async {
        if let Err(f) = geplante_sicherung(z).await {
            tracing::warn!("Geplante Sicherung (Hintergrund): {}", f.text);
        }
    })
    .await;
    // Ab hier geht es über das Netz; bei ausgeschalteter Website-Funktion ruht das.
    if !z.website_an() {
        return Ok(());
    }
    // Was liegen blieb, während die Website-Funktion aus war (ein neues Passwort, eine geänderte
    // Benachrichtigung): jetzt bauen und hochladen.
    abgeschirmt(z, "nachholen", async {
        match crate::schaufenster::nachholen(z).await {
            Ok(false) => {}
            Ok(true) => tracing::info!("Website: nach dem Einschalten neu gebaut"),
            Err(f) => tracing::warn!("Website nachholen (Hintergrund): {}", f.text),
        }
    })
    .await;
    // Geplante Beiträge: Ist einer fällig, neu bauen und hochladen. Lief Publisher zu seinem
    // Zeitpunkt nicht, geschieht das in der ersten Runde nach dem Start (E22).
    abgeschirmt(z, "geplante_beitraege", async {
        match crate::website::geplant::nachziehen_wenn_noetig(z).await {
            Ok(false) => {}
            Ok(true) => tracing::info!("Geplante Beiträge: neu gebaut"),
            Err(f) => tracing::warn!("Geplante Beiträge (Hintergrund): {}", f.text),
        }
    })
    .await;
    abgeschirmt(z, "briefkasten", async {
        if let Err(f) = crate::schaufenster::abholen::wenn_faellig(z).await {
            tracing::warn!("Briefkasten (Hintergrund): {}", f.text);
        }
    })
    .await;
    // Der Abgleich des Webspace: in der ersten Runde nach dem Start, dann alle sechs Stunden.
    abgeschirmt(z, "abgleich", async {
        match crate::schaufenster::abgleich::wenn_faellig(z).await {
            Ok(Some(a)) => tracing::info!(stufe = ?a.stufe, anlass = a.anlass, "Abgleich (Hintergrund)"),
            Ok(None) => {}
            Err(f) => tracing::warn!("Abgleich (Hintergrund): {}", f.text),
        }
    })
    .await;
    Ok(())
}

/// Die geplante Sicherung, wenn sie fällig ist, und danach das Aufräumen alter Sicherungen.
async fn geplante_sicherung(z: &Status) -> Ergebnis<()> {
    let e: SicherungsEinstellung = einstellung_lesen(z, EINSTELLUNG_SICHERUNG).await?;
    if let Some(empf) = &e.empfaenger {
        let q = quelle(z).await?;
        let (letzte, gescheitert) = sicherung::geplante(&sicherung::liste(&q.orte));
        let vorher = fehlschlag(z);
        if sicherung::faellig(&e.rhythmus, letzte, gescheitert.max(vorher), Zeitpunkt::jetzt()) {
            match sicherung::anlegen(&q, empf, "geplant").await {
                Ok((s, _)) => {
                    fehlschlaege().lock().unwrap_or_else(|e| e.into_inner()).remove(&z.konfig.daten);
                    tracing::info!("Geplante Sicherung {} ({} Bytes)", s.id, s.groesse);
                    crate::protokoll::automatisch(&z.db, "sicherung_geplant", Some(s.id), None).await;
                }
                Err(f) => {
                    fehlschlaege().lock().unwrap_or_else(|e| e.into_inner()).insert(z.konfig.daten.clone(), Zeitpunkt::jetzt());
                    tracing::warn!("Geplante Sicherung fehlgeschlagen: {}", f.text);
                    // Ins Protokoll nur der erste Fehlschlag einer Reihe; die nächsten Versuche
                    // (stündlich) stehen im Programmprotokoll.
                    if vorher.is_none() {
                        crate::protokoll::automatisch(&z.db, "sicherung_geplant", None, Some(&f)).await;
                    }
                }
            }
        }
        sicherung::aufraeumen(&q.orte, AUFBEWAHREN);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tower::ServiceExt;

    async fn befehl(k: &Kontext, name: &str, a: Value) -> Ergebnis<Value> {
        assert!(BEFEHLE.iter().any(|v| v.name == name), "{name} steht im Verzeichnis");
        ausfuehren(k, name, &a).await.expect("ein Befehl dieses Bereichs")
    }

    async fn holen(z: &Status, pfad: &str) -> Response {
        crate::web::app(z.clone()).oneshot(axum::http::Request::get(pfad).body(Body::empty()).unwrap()).await.unwrap()
    }

    #[tokio::test]
    async fn sicherung_und_diagnose() {
        let d = tempfile::tempdir().unwrap();
        let z = crate::zustand::Zustand::oeffnen(crate::konfig::Konfig::fuer_test(d.path())).await.unwrap();
        // Die feste Kennung, die sonst die Werkstatt setzt: Ohne sie gibt es keinen Anker des Protokolls.
        crate::db::einstellung_setzen(&z.db, crate::werkstatt::EINSTELLUNG_WEBSITE, &json!({ "id": uuid::Uuid::new_v4() })).await.unwrap();
        let k = Kontext::neu(z.clone(), None);

        // Ohne Empfänger keine Sicherung; den Empfänger setzt die Werkstatt.
        assert_eq!(befehl(&k, "sicherung_anlegen", json!({})).await.unwrap_err().code, "nicht_eingerichtet");
        assert_eq!(befehl(&k, "sicherung_liste", json!({})).await.unwrap()["eingerichtet"], false);
        let (geheim, empf) = sicherung::schluessel_erzeugen();
        assert!(geheim.starts_with("AGE-SECRET-KEY-1"));
        assert!(empfaenger_setzen(&z, "age1kaputt").await.is_err());
        // Ohne den Schlüssel zum Signieren keine Sicherung; die Diagnose sagt es.
        empfaenger_setzen(&z, &empf).await.unwrap();
        assert_eq!(befehl(&k, "sicherung_anlegen", json!({})).await.unwrap_err().code, "signatur_fehlt");
        let dg = befehl(&k, "diagnose", json!({})).await.unwrap();
        let zeile = dg["pruefungen"].as_array().unwrap().iter().find(|p| p["id"] == "sicherung").unwrap().clone();
        assert_eq!(zeile["stufe"], "fehler", "{zeile}");
        assert!(zeile["text"].as_str().unwrap().contains("Signieren"), "{zeile}");
        assert!(sicherung::liste(&orte(&z).await.unwrap()).is_empty(), "kein Eintrag ohne Signatur");
        sicherung::signatur_ablegen(&z.konfig.schluesselbund, &geheim).await.unwrap();
        sqlx::query("DELETE FROM einstellungen WHERE schluessel = $1").bind(EINSTELLUNG_SICHERUNG).execute(&z.db).await.unwrap();
        assert!(empfaenger_setzen(&z, &format!(" {empf}\n")).await.unwrap());
        assert!(!empfaenger_setzen(&z, &empf).await.unwrap(), "derselbe Empfänger ändert nichts");
        assert_eq!(sicherung_empfaenger(&z).await.unwrap().as_deref(), Some(empf.as_str()));
        let l = befehl(&k, "sicherung_liste", json!({})).await.unwrap();
        assert_eq!(l["eingerichtet"], true);
        assert_eq!(l["schluessel"], json!(sicherung::fingerabdruck_des_schluessels(&geheim).unwrap()));

        let (fertig, _) = sicherung::anlegen(&quelle(&z).await.unwrap(), &empfaenger(&z).await.unwrap(), "manuell").await.unwrap();
        let l = befehl(&k, "sicherung_liste", json!({})).await.unwrap();
        assert_eq!(l["sicherungen"][0]["download"], json!(format!("/api/sicherungen/{}", fertig.id)));
        assert!(l["naechste"].is_string(), "täglich nach der letzten geplanten: {l}");
        let a = holen(&z, &format!("/api/sicherungen/{}", fertig.id)).await;
        assert_eq!(a.status(), StatusCode::OK);
        assert!(a.headers()[header::CONTENT_DISPOSITION].to_str().unwrap().contains("publisher-sicherung-"));
        let roh = http_body_util::BodyExt::collect(a.into_body()).await.unwrap().to_bytes();
        assert_eq!(roh.len() as u64, fertig.groesse);
        assert_eq!(holen(&z, "/api/sicherungen/gibt-es-nicht").await.status(), StatusCode::NOT_FOUND);

        let dg = befehl(&k, "diagnose", json!({})).await.unwrap();
        let stufe = |dg: &Value, id: &str| dg["pruefungen"].as_array().unwrap().iter().find(|p| p["id"] == id).unwrap()["stufe"].as_str().unwrap().to_string();
        for id in ["datenbank", "schema", "ordner", "schluesselbund", "sicherung", "protokoll"] {
            assert_eq!(stufe(&dg, id), "ok", "{id}: {dg}");
        }
        // Ohne gewählten Ordner liegen die Sicherungen auf dem Datenträger der Website: gelb.
        assert_eq!(stufe(&dg, "sicherungsordner"), "warnung");
        let anderswo = d.path().join("anderswo");
        std::fs::create_dir(&anderswo).unwrap();
        z.konfig.sicherungsordner.setzen(Some(anderswo.clone()));
        assert_eq!(stufe(&befehl(&k, "diagnose", json!({})).await.unwrap(), "sicherungsordner"), "ok");
        let l = befehl(&k, "sicherung_liste", json!({})).await.unwrap();
        assert_eq!((l["ordner"]["erreichbar"].as_bool(), l["ordner"]["imEigenen"].as_u64()), (Some(true), Some(1)), "{l}");
        std::fs::remove_dir(&anderswo).unwrap();
        assert_eq!(stufe(&befehl(&k, "diagnose", json!({})).await.unwrap(), "sicherungsordner"), "fehler", "der gewählte Ordner fehlt: rot");
        assert_eq!(befehl(&k, "sicherung_anlegen", json!({})).await.unwrap_err().code, "sicherungsordner");
        assert_eq!(befehl(&k, "sicherung_liste", json!({})).await.unwrap()["sicherungen"].as_array().map(Vec::len), Some(1), "die ältere im eigenen Ordner bleibt sichtbar");
        z.konfig.sicherungsordner.setzen(None);
        sicherung::loeschen(&orte(&z).await.unwrap(), &fertig.id).unwrap();
        assert!(sicherung::liste(&orte(&z).await.unwrap()).is_empty());
        z.db.close().await;
    }

    /// Eine Aufgabe, die in Panik gerät, hält die übrigen nicht an, auch nicht in der nächsten
    /// Runde. Die Panik steht einmal im Protokoll und in der Diagnose, bis die Aufgabe wieder
    /// durchläuft.
    #[tokio::test]
    async fn eine_panik_im_hintergrund_haelt_die_runde_nicht_an() {
        let d = tempfile::tempdir().unwrap();
        let z = crate::zustand::Zustand::oeffnen(crate::konfig::Konfig::fuer_test(d.path())).await.unwrap();
        let k = Kontext::neu(z.clone(), None);
        let (geheim, empf) = sicherung::schluessel_erzeugen();
        sicherung::signatur_ablegen(&z.konfig.schluesselbund, &geheim).await.unwrap();
        empfaenger_setzen(&z, &empf).await.unwrap();
        let geplante = |z: &Status| {
            let z = z.clone();
            async move { sicherung::liste(&orte(&z).await.unwrap()).iter().filter(|s| s.art == "geplant" && s.status == "fertig").count() }
        };
        let eintraege = |z: &Status| {
            let z = z.clone();
            async move {
                let v: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as("SELECT name, objekt, code FROM protokoll WHERE art = 'automatisch' AND name = 'hintergrund'").fetch_all(&z.db).await.unwrap();
                v
            }
        };
        let hintergrund = |dg: &Value| dg["pruefungen"].as_array().unwrap().iter().find(|p| p["id"] == "hintergrund").cloned();

        testpanik_setzen(&z, Some("briefkasten"));
        hintergrund_runde(&z).await.unwrap();
        assert_eq!(geplante(&z).await, 1, "die geplante Sicherung nach dem Briefkasten lief trotzdem");
        assert_eq!(eintraege(&z).await, vec![("hintergrund".to_string(), Some("briefkasten".to_string()), Some("panik".to_string()))]);
        let dg = befehl(&k, "diagnose", json!({})).await.unwrap();
        let h = hintergrund(&dg).expect("die Diagnose nennt die Panik");
        assert_eq!(h["stufe"], "fehler");
        assert!(h["text"].as_str().unwrap().starts_with("Der Briefkasten ist zuletzt an einem Programmfehler abgebrochen."), "{h}");
        assert_eq!(dg["gesamt"], "fehler");

        // Die nächste Runde läuft wieder ganz durch; die zweite Panik der Reihe steht nur im
        // Programmprotokoll.
        testpanik_setzen(&z, Some("sicherung"));
        hintergrund_runde(&z).await.unwrap();
        hintergrund_runde(&z).await.unwrap();
        assert_eq!(eintraege(&z).await.len(), 2, "Briefkasten und Sicherung, je einmal");
        let text = hintergrund(&befehl(&k, "diagnose", json!({})).await.unwrap()).unwrap()["text"].as_str().unwrap().to_string();
        assert!(text.starts_with("Die geplante Sicherung ist zuletzt"), "der Briefkasten lief wieder durch: {text}");

        // Ohne Panik verschwindet die Meldung.
        testpanik_setzen(&z, None);
        hintergrund_runde(&z).await.unwrap();
        assert!(hintergrund(&befehl(&k, "diagnose", json!({})).await.unwrap()).is_none());
        assert!(crate::protokoll::pruefen(&z.db).await.unwrap().in_ordnung);
        z.db.close().await;
    }
}
