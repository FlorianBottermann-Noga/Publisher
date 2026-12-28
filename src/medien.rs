//! Bibliothek: Upload, Ordner, Originaldateien in der privaten Ablage.
//!
//! Ordnernamen sind eindeutig (ohne Rücksicht auf Groß- und Kleinschreibung). Ab Etappe 7 von
//! docs/VEREINFACHUNG.md (V4) ist die Bibliothek kein Recherchewerkzeug mehr: Es gibt keine
//! Leseansicht, keine Anmerkungen, keinen Stern und keine Volltextsuche. Gefunden wird eine Datei
//! über Ordner, Medientyp und ihren Namen (die Suche der Oberfläche); was kein Bild ist, lässt sich
//! herunterladen.
//!
//! Dateien werden am Inhalt erkannt, nie an der Endung (`erkennen`), und liegen unter ihrem
//! SHA-256 (`ablage`). Dieselben Bytes noch einmal hochladen legt keinen zweiten Eintrag an
//! (`vorhanden: true` nennt den vorhandenen, solange er nicht im Papierkorb liegt). Der Blob
//! verschwindet erst, wenn ihn kein Eintrag mehr braucht (`blob_verwendet`).
//! Öffentlich wird eine Datei nur über `fuer_veroeffentlichung`, und nur ein Bild: als eigene
//! Datei ohne Metadaten (`metadaten::fuer_die_website`), deren Bilddaten Byte für Byte die des
//! Originals sind. Publisher erzeugt keine Bilder (Entscheidung des Betreibers vom 7. 12. 2026):
//! nichts wird neu kodiert, verkleinert oder zugeschnitten, es gibt keine kleineren Größen und
//! keine Vorschaubilder. Wer ein Bild zeigen will, bringt es so mit, wie es erscheinen soll.
//!
//! Medientypfilter: `bibliothek_liste` nimmt `typgruppe`
//! (`bild`, `pdf`, `audio`, `video`, `dokument`, `sonstige`; `alle` oder ohne: kein Filter) und
//! filtern in der Datenbank nach dem am Inhalt erkannten Typ (`erkennen::typgruppe`, berechnete
//! Spalte `medien.typgruppe` mit Index), nie nach der Endung.

mod ablage;
mod erkennen;
pub mod metadaten;
mod routen;
mod ordner;

pub use ablage::{MAX_DATEI, MAX_UEBER_FENSTER};
pub use erkennen::{art, ist_bild, typ_erkennen, typgruppe, BILDTYPEN, TYPGRUPPEN};

/// Der Ort eines Blobs in der privaten Ablage.
pub fn blob_pfad(z: &Status, sha256: &str) -> std::path::PathBuf { ablage::pfad(z, sha256) }

use crate::befehle::{arg, arg_opt, lesen, schreiben, wert, Kontext, Vertrag};
use crate::db::{self, JETZT};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use axum::Router;
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::SqliteConnection;
use uuid::Uuid;
use crate::zeit::Zeitpunkt;

pub const BEFEHLE: &[Vertrag] = &[
    lesen("bibliothek_liste"),
    lesen("bibliothek_ordner"),
    schreiben("bibliothek_ordner_anlegen"),
    schreiben("bibliothek_ordner_aendern"),
    schreiben("bibliothek_ordner_verschieben"),
    schreiben("bibliothek_ordner_loeschen"),
    lesen("bibliothek_datei_angaben"),
    lesen("bibliothek_verwendung"),
    schreiben("bibliothek_umbenennen"),
    schreiben("bibliothek_verschieben"),
    schreiben("bibliothek_angaben_setzen"),
    schreiben("bibliothek_fokus_setzen"),
    schreiben("bibliothek_papierkorb"),
    schreiben("bibliothek_endgueltig_loeschen"),
];

const MAX_ORDNERNAME: usize = 120;
const MAX_RECHTE: usize = 200;
const MAX_BESCHREIBUNG: usize = 2000;
/// So viele Dateien liefert `bibliothek_liste` höchstens auf einmal; weiter geht es mit `nach`.
pub const MAX_LISTE: i64 = 5000;

pub fn fehlt() -> Fehler {
    Fehler::nicht_gefunden("Diese Datei gibt es nicht (mehr).")
}

fn ordner_fehlt() -> Fehler {
    Fehler::nicht_gefunden("Diesen Ordner gibt es nicht.")
}

/// Eine Datei der Bibliothek, wie die Oberfläche sie zeigt.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Datei {
    pub id: Uuid,
    pub name: String,
    /// Erkannter Medientyp, z. B. `image/png`.
    pub typ: String,
    /// `pdf`, `doc`, `xls`, `audio`, `bild`, `video` oder `datei`.
    pub art: &'static str,
    /// Gruppe des Medientypfilters (ab 0.1.7): `bild`, `pdf`, `audio`, `video`, `dokument`
    /// oder `sonstige` (`erkennen::typgruppe`).
    pub typgruppe: &'static str,
    pub groesse: i64,
    /// Ordnername, leer: ohne Ordner.
    pub ordner: String,
    pub ordner_id: Option<Uuid>,
    pub erstellt: Zeitpunkt,
    pub geaendert: Zeitpunkt,
    pub papierkorb: bool,
    /// Im Papierkorb: seit wann, und wann Publisher die Datei endgültig löscht (nach
    /// [`crate::inhalte::PAPIERKORB_TAGE`] Tagen).
    pub geloescht_am: Option<Zeitpunkt>,
    pub endgueltig_am: Option<Zeitpunkt>,
    pub rechte: String,
    pub beschreibung: String,
    /// Das Original (zum Herunterladen).
    pub adresse: String,
    /// Für Bilder (`BILDTYPEN`): das Bild selbst ohne Metadaten, wie es auf die Website ginge
    /// (`GET /api/medien/{id}/vorschau`); die Oberfläche verkleinert es nur in der Anzeige.
    pub vorschau: Option<String>,
    /// Bildausschnitt in Prozent; `null`: die Mitte.
    pub fokus: Option<Fokus>,
}

/// Der Bildausschnitt eines Bildes in Prozent von links (`x`) und von oben (`y`).
#[derive(Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fokus {
    pub x: u8,
    pub y: u8,
}

#[derive(sqlx::FromRow)]
struct Zeile {
    id: Uuid,
    name: String,
    ordner: Option<String>,
    ordner_id: Option<Uuid>,
    typ: String,
    groesse: i64,
    rechte: String,
    beschreibung: String,
    papierkorb: bool,
    papierkorb_seit: Option<Zeitpunkt>,
    erstellt: Zeitpunkt,
    geaendert: Zeitpunkt,
    fokus_x: Option<i64>,
    fokus_y: Option<i64>,
}

/// Die Spalten einer Datei.
const DATEI_SQL: &str = "SELECT m.id, m.name, o.name AS ordner, o.id AS ordner_id, m.typ, m.groesse, m.rechte, m.beschreibung, \
     m.papierkorb, m.papierkorb_seit, m.erstellt, m.geaendert, m.fokus_x, m.fokus_y \
     FROM medien m LEFT JOIN medien_ordner o ON o.id = m.ordner_id";

impl Zeile {
    fn datei(self) -> Datei {
        let vorschau = erkennen::ist_bild(&self.typ).then(|| format!("/api/medien/{}/vorschau", self.id));
        let fokus = match (self.fokus_x, self.fokus_y) {
            (Some(x), Some(y)) => Some(Fokus { x: x.clamp(0, 100) as u8, y: y.clamp(0, 100) as u8 }),
            _ => None,
        };
        Datei {
            fokus,
            art: erkennen::art(&self.typ),
            typgruppe: erkennen::typgruppe(&self.typ),
            adresse: format!("/api/medien/{}", self.id),
            vorschau,
            id: self.id,
            name: self.name,
            typ: self.typ,
            groesse: self.groesse,
            ordner: self.ordner.unwrap_or_default(),
            ordner_id: self.ordner_id,
            erstellt: self.erstellt,
            geaendert: self.geaendert,
            papierkorb: self.papierkorb,
            geloescht_am: self.papierkorb_seit.filter(|_| self.papierkorb),
            endgueltig_am: self.papierkorb_seit.filter(|_| self.papierkorb).map(|t| t + crate::zeit::Dauer::tage(crate::inhalte::PAPIERKORB_TAGE)),
            rechte: self.rechte,
            beschreibung: self.beschreibung,
        }
    }
}

/// Eine Datei (404, wenn es sie nicht gibt).
async fn datei(c: &mut SqliteConnection, id: Uuid) -> Ergebnis<Datei> {
    let z: Option<Zeile> = sqlx::query_as(crate::db::sql!("{DATEI_SQL} WHERE m.id = $1")).bind(id).fetch_optional(&mut *c).await?;
    Ok(z.ok_or_else(fehlt)?.datei())
}

// ------------------------------------------------------------ Befehle

pub async fn ausfuehren(k: &Kontext, name: &str, a: &Value) -> Option<Ergebnis<Value>> {
    if !BEFEHLE.iter().any(|v| v.name == name) {
        return None;
    }
    Some(befehl(k, name, a).await)
}

/// Das Argument `ordnerId`: fehlt es, `None`; `null` heißt ohne Ordner.
fn ordner_kennung_arg(a: &Value) -> Ergebnis<Option<Option<Uuid>>> {
    match a.get("ordnerId") {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(s)) => Uuid::parse_str(s.trim()).map(|o| Some(Some(o))).map_err(|_| ordner_fehlt()),
        Some(_) => Err(Fehler::ungueltig("Der Ordner ist ungültig.").mit_details(json!({ "feld": "ordnerId" }))),
    }
}

async fn befehl(k: &Kontext, name: &str, a: &Value) -> Ergebnis<Value> {
    let z = &k.z;
    let id = || crate::inhalte::kennung(a, "id", fehlt);
    let ordner_id = || crate::inhalte::kennung(a, "id", ordner_fehlt);
    match name {
        "bibliothek_liste" => {
            let anzahl = arg_opt::<i64>(a, "anzahl")?.unwrap_or(MAX_LISTE);
            if !(1..=MAX_LISTE).contains(&anzahl) {
                return Err(Fehler::ungueltig(format!("Eine Seite der Liste hat 1 bis {MAX_LISTE} Dateien.")).mit_details(json!({ "feld": "anzahl" })));
            }
            wert(liste(z, ordner_kennung_arg(a)?, arg_opt(a, "papierkorb")?, typgruppe_arg(a)?, anzahl, arg_opt(a, "nach")?).await?)
        }
        "bibliothek_ordner" => wert(ordner_liste(z).await?),
        "bibliothek_ordner_anlegen" => wert(ordner_anlegen(z, &arg::<String>(a, "name")?, arg_opt(a, "eltern")?).await?),
        "bibliothek_ordner_aendern" => ordner::aendern(z, ordner_id()?, a).await,
        "bibliothek_ordner_verschieben" => ordner::verschieben(z, ordner_id()?, a).await,
        "bibliothek_ordner_loeschen" => ordner::loeschen(z, ordner_id()?).await,
        "bibliothek_datei_angaben" => {
            let id = id()?;
            let mut c = z.db.acquire().await?;
            wert(datei(&mut c, id).await?)
        }
        "bibliothek_verwendung" => wert(verwendung(z, id()?).await?),
        "bibliothek_umbenennen" => {
            let roh: String = arg(a, "name")?;
            if roh.trim().is_empty() {
                return Err(Fehler::ungueltig("Eine Datei braucht einen Namen."));
            }
            let neu = erkennen::dateiname(&roh);
            aendern(z, id()?, |m| m.name = Some(neu)).await.and_then(wert)
        }
        "bibliothek_verschieben" => {
            // Nach Kennung (`ordnerId`, `null`: ohne Ordner) wie die Ordner selbst.
            let ziel = ordner_kennung_arg(a)?.ok_or_else(|| Fehler::ungueltig("Der Zielordner fehlt.").mit_details(json!({ "feld": "ordnerId" })))?;
            aendern(z, id()?, |m| m.ordner = Some(ziel)).await.and_then(wert)
        }
        "bibliothek_angaben_setzen" => {
            let rechte: Option<String> = arg_opt(a, "rechte")?;
            let beschreibung: Option<String> = arg_opt(a, "beschreibung")?;
            if rechte.as_deref().is_some_and(|r| r.trim().chars().count() > MAX_RECHTE) {
                return Err(Fehler::zu_gross(format!("Die Rechteangabe ist länger als {MAX_RECHTE} Zeichen.")));
            }
            if beschreibung.as_deref().is_some_and(|b| b.trim().chars().count() > MAX_BESCHREIBUNG) {
                return Err(Fehler::zu_gross(format!("Die Beschreibung ist länger als {MAX_BESCHREIBUNG} Zeichen.")));
            }
            aendern(z, id()?, |m| {
                m.rechte = rechte.map(|r| r.trim().to_string());
                m.beschreibung = beschreibung.map(|b| b.trim().to_string());
            })
            .await
            .and_then(wert)
        }
        "bibliothek_fokus_setzen" => wert(fokus_setzen(z, id()?, arg_opt(a, "fokus")?).await?),
        "bibliothek_papierkorb" => {
            let rein: bool = arg(a, "papierkorb")?;
            aendern(z, id()?, |m| m.papierkorb = Some(rein)).await.and_then(wert)
        }
        "bibliothek_endgueltig_loeschen" => {
            let geloescht = endgueltig_loeschen(z, id()?).await?;
            Ok(json!({ "ok": true, "geloescht": geloescht }))
        }
        _ => Err(Fehler::unbekannt(name)),
    }
}

/// Das Argument `typgruppe` des Medientypfilters: fehlt, leer oder `alle` heißt
/// ohne Filter, sonst eine der `erkennen::TYPGRUPPEN`. Unbekanntes lehnt der Server ab, statt
/// still alles zu liefern.
fn typgruppe_arg(a: &Value) -> Ergebnis<Option<&'static str>> {
    let Some(roh) = arg_opt::<String>(a, "typgruppe")? else { return Ok(None) };
    let g = roh.trim();
    if g.is_empty() || g == "alle" {
        return Ok(None);
    }
    match erkennen::TYPGRUPPEN.iter().find(|x| **x == g) {
        Some(x) => Ok(Some(x)),
        None => Err(Fehler::ungueltig("Unbekannter Medientyp. Möglich sind alle, bild, pdf, audio, video, dokument und sonstige.").mit_details(json!({ "feld": "typgruppe" }))),
    }
}

/// Die Bedingung des Medientypfilters über `medien m` mit dem Platzhalter `$n`, über die Spalte
/// des Index `medien_typgruppe_idx`. Ohne Filter keine Bedingung: Ein „$n IS NULL OR …“ verdürbe
/// dem Planer den Index.
fn typgruppe_bedingung(gruppe: Option<&str>, n: usize) -> String {
    match gruppe {
        Some(_) => format!(" AND m.typgruppe = ${n}"),
        None => String::new(),
    }
}

/// Wo die nächste Seite der Liste beginnt: nach der Datei mit diesem Zeitpunkt und dieser Kennung
/// (die letzte der vorigen Seite, in der Reihenfolge der Liste).
#[derive(serde::Deserialize, Clone, Copy, Debug)]
pub struct Nach {
    pub geaendert: Zeitpunkt,
    pub id: Uuid,
}

/// Die Dateien der Bibliothek (auch die im Papierkorb, mit Kennzeichen), zuletzt geänderte
/// zuerst; mit `gruppe` nur die Dateien dieser Gruppe des Medientypfilters, mit `ordner` nur die
/// in diesem Ordner (`Some(None)`: ohne Ordner). Höchstens `anzahl` (1 bis [`MAX_LISTE`]), mit
/// `nach` die Seite hinter dieser Datei: So kommt die Oberfläche auch über 5000 Dateien hinaus.
async fn liste(z: &Status, ordner: Option<Option<Uuid>>, papierkorb: Option<bool>, gruppe: Option<&str>, anzahl: i64, nach: Option<Nach>) -> Ergebnis<Vec<Datei>> {
    let mut sql = format!("{DATEI_SQL} WHERE ($1 = 0 OR o.id IS $2) AND ($3 IS NULL OR m.papierkorb = $3){}", typgruppe_bedingung(gruppe, 5));
    if nach.is_some() {
        let n = if gruppe.is_some() { 6 } else { 5 };
        sql.push_str(&format!(" AND (m.geaendert < ${n} OR (m.geaendert = ${n} AND m.id > ${}))", n + 1));
    }
    sql.push_str(" ORDER BY m.geaendert DESC, m.id LIMIT $4");
    let mut q = sqlx::query_as::<_, Zeile>(sqlx::AssertSqlSafe(sql)).bind(ordner.is_some()).bind(ordner.flatten()).bind(papierkorb).bind(anzahl.clamp(1, MAX_LISTE));
    if let Some(g) = gruppe {
        q = q.bind(g);
    }
    if let Some(n) = nach {
        q = q.bind(n.geaendert).bind(n.id);
    }
    let zeilen = q.fetch_all(&z.db).await?;
    Ok(zeilen.into_iter().map(Zeile::datei).collect())
}

// ------------------------------------------------------------ Ordner

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Ordner {
    pub id: Uuid,
    pub name: String,
    /// Dateien im Ordner, ohne Papierkorb.
    pub anzahl: i64,
    pub eltern: Option<Uuid>,
    pub farbe: String,
    pub bild: Option<String>,
}

/// Die Vergleichsform eines Ordnernamens (NFKC, klein, ohne unsichtbare Zeichen).
fn ordner_schluessel(name: &str) -> String {
    crate::inhalte::eingabe::vergleichsschluessel(name)
}

fn ordnername_pruefen(roh: &str) -> Ergebnis<String> {
    let name = crate::inhalte::eingabe::name_bereinigen(roh);
    if name.is_empty() {
        return Err(Fehler::ungueltig("Bitte gib dem Ordner einen Namen."));
    }
    if name.chars().count() > MAX_ORDNERNAME {
        return Err(Fehler::zu_gross(format!("Der Ordnername ist länger als {MAX_ORDNERNAME} Zeichen.")));
    }
    if name.chars().any(|c| c.is_control() || c == '/' || c == '\\') {
        return Err(Fehler::ungueltig("Ein Ordnername enthält keine Schrägstriche und keine Steuerzeichen."));
    }
    Ok(name)
}

#[derive(sqlx::FromRow)]
struct OrdnerZeile {
    id: Uuid,
    name: String,
    anzahl: i64,
    eltern_id: Option<Uuid>,
    farbe: String,
    bild_stand: Option<String>,
}

/// Alle Ordner mit der Zahl ihrer Dateien (ohne Papierkorb).
async fn ordner_liste(z: &Status) -> Ergebnis<Vec<Ordner>> {
    let zeilen: Vec<OrdnerZeile> = sqlx::query_as(
        "SELECT o.id, o.name, (SELECT count(*) FROM medien m WHERE m.ordner_id = o.id AND NOT m.papierkorb) AS anzahl, o.eltern_id, o.farbe, o.bild_stand \
         FROM medien_ordner o",
    )
    .fetch_all(&z.db)
    .await?;
    let mut v: Vec<Ordner> = zeilen
        .into_iter()
        .map(|o| Ordner {
            id: o.id,
            name: o.name,
            anzahl: o.anzahl,
            eltern: o.eltern_id,
            farbe: o.farbe,
            bild: o.bild_stand.map(|s| format!("/api/bibliothek/ordner/{}/bild?v={s}", o.id)),
        })
        .collect();
    v.sort_by_cached_key(|o| (ordner_schluessel(&o.name), o.name.clone()));
    Ok(v)
}

/// Der Ordner gleichen Namens (ohne Rücksicht auf Groß- und Kleinschreibung, Unicode-Form und
/// unsichtbare Zeichen). Verglichen wird in Rust mit allen Ordnern, damit auch Ordner aus
/// Fassungen vor 0.1.6 (mit einfacherem Schlüssel) zählen.
async fn ordner_finden(c: &mut SqliteConnection, name: &str) -> Ergebnis<Option<(Uuid, String)>> {
    let s = ordner_schluessel(name);
    if let Some(n) = sqlx::query_as("SELECT id, name FROM medien_ordner WHERE schluessel = $1").bind(&s).fetch_optional(&mut *c).await? {
        return Ok(Some(n));
    }
    let alle: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM medien_ordner").fetch_all(&mut *c).await?;
    Ok(alle.into_iter().find(|(_, n)| ordner_schluessel(n) == s))
}

async fn ordner_anlegen(z: &Status, roh: &str, eltern: Option<Uuid>) -> Ergebnis<Ordner> {
    let name = ordnername_pruefen(roh)?;
    let mut tx = db::schreiben(&z.db).await?;
    if ordner_finden(&mut tx, &name).await?.is_some() {
        return Err(Fehler::ungueltig("Einen Ordner mit diesem Namen gibt es schon."));
    }
    let id = Uuid::new_v4();
    ordner::eltern_pruefen(&mut tx, id, eltern).await?;
    sqlx::query("INSERT INTO medien_ordner (id, name, schluessel, eltern_id) VALUES ($1, $2, $3, $4)").bind(id).bind(&name).bind(ordner_schluessel(&name)).bind(eltern).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Ordner { id, name, anzahl: 0, eltern, farbe: "#007783".into(), bild: None })
}

/// Der Ordner zum Hochladen: vorhanden oder neu angelegt (wie beim Ablegen per Ziehen in einen
/// neuen Ordner).
async fn ordner_sichern(c: &mut SqliteConnection, roh: &str) -> Ergebnis<Uuid> {
    let name = ordnername_pruefen(roh)?;
    if let Some((id, _)) = ordner_finden(&mut *c, &name).await? {
        return Ok(id);
    }
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO medien_ordner (id, name, schluessel) VALUES ($1, $2, $3)").bind(id).bind(&name).bind(ordner_schluessel(&name)).execute(&mut *c).await?;
    Ok(id)
}

// ------------------------------------------------------------ Hochladen (aus `routen`)

/// Eine hochgeladene Datei in der Antwort von `POST /api/medien`.
#[derive(Serialize, Clone, Debug)]
pub struct Hochgeladen {
    #[serde(flatten)]
    pub datei: Datei,
    /// Dieselbe Datei lag schon in der Bibliothek; es entstand kein neuer Eintrag.
    pub vorhanden: bool,
}

/// Höchstens so viele Dateien auf einmal aus dem Dialog des Systems.
const MAX_AUS_DEM_DIALOG: usize = 100;

/// Eine Datei aus dem Dialog, die nicht in die Bibliothek kam, mit dem Grund.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct NichtHochgeladen {
    pub name: String,
    pub text: String,
}

/// Was aus dem Dialog des Systems in die Bibliothek kam und was nicht.
#[derive(Serialize, Clone, Debug)]
pub struct AusDemDialog {
    pub hochgeladen: Vec<Hochgeladen>,
    pub fehler: Vec<NichtHochgeladen>,
}

/// Fügt die Dateien `pfade` (gewählt im Dialog des Systems, `werkstatt_bibliothek_hinzufuegen`)
/// der Bibliothek hinzu, je bis [`MAX_DATEI`]. Wie `POST /api/medien`, nur liest der Kern die
/// Dateien selbst von der Platte, statt sie durch die Web-Engine zu bekommen.
///
/// Jede Datei für sich (ab 1.0.0): Ist eine zu groß oder nicht lesbar, kommen die übrigen trotzdem
/// in die Bibliothek, und `fehler` nennt die eine mit ihrem Grund. Nur ein Fehler der Datenbank
/// bricht alles ab.
pub async fn von_platte_hinzufuegen(z: &Status, ordner: Option<&str>, pfade: &[std::path::PathBuf]) -> Ergebnis<AusDemDialog> {
    if pfade.is_empty() {
        return Err(Fehler::ungueltig("Es wurde keine Datei gewählt."));
    }
    if pfade.len() > MAX_AUS_DEM_DIALOG {
        return Err(Fehler::ungueltig(format!("Höchstens {MAX_AUS_DEM_DIALOG} Dateien auf einmal.")));
    }
    let name_von = |p: &std::path::Path| erkennen::dateiname(&p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    let mut fehler = Vec::new();
    // Erst alle Größen, dann kopieren: Eine zu große Datei soll nicht erst nach Gigabytes
    // Kopierarbeit auffallen.
    let mut pruefen = Vec::with_capacity(pfade.len());
    for p in pfade {
        let name = name_von(p);
        if tokio::fs::metadata(p).await.is_ok_and(|m| m.len() > MAX_DATEI) {
            fehler.push(NichtHochgeladen { text: format!("„{name}“ ist größer als 2 GB."), name });
        } else {
            pruefen.push((p, name));
        }
    }
    let mut dateien = Vec::with_capacity(pruefen.len());
    for (p, name) in pruefen {
        match ablage::annehmen_von_platte(z, p, &name).await {
            Ok(angenommen) => dateien.push((name, angenommen)),
            Err(f) => {
                tracing::warn!("Bibliothek: Datei aus dem Dialog nicht übernommen: {}", f.text);
                fehler.push(NichtHochgeladen { name, text: f.text });
            }
        }
    }
    let hochgeladen = if dateien.is_empty() { Vec::new() } else { eintragen(z, ordner, dateien).await? };
    Ok(AusDemDialog { hochgeladen, fehler })
}

/// Eine Datei aus einem Dokument in der Bibliothek (`aus_bytes_hinzufuegen`).
#[derive(Clone, Debug)]
pub struct AusDokument {
    pub id: String,
    /// Ein Bild, das ein Text zeigen kann (PNG, JPEG, GIF, WebP).
    pub ist_bild: bool,
}

/// Legt `daten` (ein Bild aus einem Word-Dokument) unter `name` in die Bibliothek, im Ordner
/// `ordner`. Dieselbe Datei gibt es danach nur einmal.
pub async fn aus_bytes_hinzufuegen(z: &Status, ordner: Option<&str>, name: &str, daten: Vec<u8>) -> Ergebnis<AusDokument> {
    let name = erkennen::dateiname(name);
    let angenommen = ablage::annehmen_bytes(z, daten, &name).await?;
    let h = eintragen(z, ordner, vec![(name, angenommen)]).await?;
    let d = h.into_iter().next().ok_or_else(|| Fehler::intern("Die Datei kam nicht in der Bibliothek an."))?.datei;
    Ok(AusDokument { id: d.id.to_string(), ist_bild: erkennen::ist_bild(&d.typ) })
}

/// Ein Bild der Bibliothek für ein Word-Dokument, so wie es auf die Website ginge: ohne
/// Metadaten, mit Abmessungen. `None`, wenn es fehlt, im Papierkorb liegt oder kein Bild ist.
pub async fn fuer_dokument(z: &Status, id: Uuid) -> Option<crate::dokumente::Bild> {
    let zeile: Option<(String, String, bool)> = sqlx::query_as("SELECT sha256, typ, papierkorb FROM medien WHERE id = $1").bind(id).fetch_optional(&z.db).await.ok()?;
    let (sha256, typ, papierkorb) = zeile?;
    if papierkorb || !erkennen::ist_bild(&typ) {
        return None;
    }
    let b = ohne_metadaten(z, &sha256, &typ).await.ok()?;
    Some(crate::dokumente::Bild { typ: b.typ, breite: b.breite, hoehe: b.hoehe, ausrichtung: b.ausrichtung, daten: b.daten })
}

/// Speichert das Original der Datei `id` dorthin, wo der Betreiber es im Dialog „Speichern
/// unter“ wählt (`werkstatt_bibliothek_speichern`). So geht auch eine Datei über der Grenze der
/// Web-Engine (`web::ANTWORT_GRENZE`) hinaus, etwa ein Film.
pub async fn original_speichern(h: &dyn crate::huelle::Huelle, z: &Status, id: &str) -> Ergebnis<Value> {
    let id = Uuid::parse_str(id).map_err(|_| fehlt())?;
    let zeile: Option<(String, String)> = sqlx::query_as("SELECT name, sha256 FROM medien WHERE id = $1").bind(id).fetch_optional(&z.db).await?;
    let (name, sha256) = zeile.ok_or_else(fehlt)?;
    let Some(ziel) = h.speichern_unter(&name).await else {
        return Ok(json!({ "gespeichert": null }));
    };
    if let Err(f) = crate::huelle::kopieren_nach(&ablage::pfad(z, &sha256), &ziel).await {
        tracing::warn!("Datei der Bibliothek speichern: {f}");
        return Err(Fehler::intern("Die Datei ließ sich dort nicht speichern. Wähle einen anderen Ort mit genug Platz."));
    }
    Ok(json!({ "gespeichert": ziel.display().to_string() }))
}

/// Trägt angenommene Dateien ein (eine Transaktion), legt sie danach unter ihrem Hash ab. Gibt es
/// dieselben Bytes schon (nicht im Papierkorb), entsteht kein neuer Eintrag. Ein Ordner nach
/// Namen entsteht, wenn es ihn nicht gibt.
///
/// Die Transaktion hält die Schreibsperre der Datenbank vom ersten Lesen an: Ein gleichzeitiges
/// endgültiges Löschen desselben Inhalts (`endgueltig_loeschen`) läuft ganz davor oder danach.
async fn eintragen(z: &Status, ordner: Option<&str>, dateien: Vec<(String, ablage::Angenommen)>) -> Ergebnis<Vec<Hochgeladen>> {
    let mut tx = db::schreiben(&z.db).await?;
    let ordner = match ordner.map(str::trim).filter(|o| !o.is_empty()) {
        Some(o) => Some(ordner_sichern(&mut tx, o).await?),
        None => None,
    };
    let mut ids: Vec<(Uuid, bool)> = Vec::new();
    for (name, an) in &dateien {
        let vorhanden: Option<Uuid> = sqlx::query_scalar("SELECT id FROM medien WHERE sha256 = $1 AND NOT papierkorb ORDER BY erstellt, id LIMIT 1").bind(&an.sha256).fetch_optional(&mut *tx).await?;
        if let Some(id) = vorhanden {
            ids.push((id, true));
            continue;
        }
        let id = Uuid::new_v4();
        sqlx::query("INSERT INTO medien (id, name, ordner_id, sha256, typ, groesse) VALUES ($1, $2, $3, $4, $5, $6)")
            .bind(id)
            .bind(name)
            .bind(ordner)
            .bind(&an.sha256)
            .bind(an.typ)
            .bind(an.groesse)
            .execute(&mut *tx)
            .await?;
        ids.push((id, false));
    }
    tx.commit().await?;
    for (_, an) in dateien {
        an.festschreiben(z).await?;
    }
    let mut c = z.db.acquire().await?;
    let mut aus = Vec::with_capacity(ids.len());
    for (id, vorhanden) in ids {
        aus.push(Hochgeladen { datei: datei(&mut c, id).await?, vorhanden });
    }
    Ok(aus)
}

/// Ein Text, in dem eine Datei vorkommt.
#[derive(Serialize, sqlx::FromRow, Clone, Debug, PartialEq)]
struct Verwendung {
    id: Uuid,
    titel: String,
}

/// „Verwendet in“ (ab 1.0.0): die Texte, in deren Entwurf die Datei als Titelbild oder in einem Block
/// steht, zuletzt geänderte zuerst. Ohne Papierkorb, und bei ausgeschalteter Website-Funktion ohne die
/// Seiten der Website, wie `texte_liste`. Gesucht wird unter denselben Schlüsseln, die auch die
/// Veröffentlichung liest (`MEDIENSCHLUESSEL`), in jeder Tiefe (Bilder einer Galerie, Karten).
async fn verwendung(z: &Status, id: Uuid) -> Ergebnis<Vec<Verwendung>> {
    let mut c = z.db.acquire().await?;
    datei(&mut c, id).await?;
    Ok(sqlx::query_as(
        "SELECT t.id, t.titel FROM texte t WHERE t.geloescht_am IS NULL AND ($3 OR t.ort <> 'seite') AND (t.vorschaubild = $1 OR EXISTS ( \
             SELECT 1 FROM json_tree(t.bloecke) j WHERE j.type = 'text' AND j.key IN (SELECT value FROM json_each($2)) AND lower(trim(j.atom)) = $4)) \
         ORDER BY t.geaendert DESC, t.id",
    )
    .bind(id)
    .bind(db::liste(&crate::inhalte::bloecke::MEDIENSCHLUESSEL))
    .bind(z.website_an())
    .bind(id.to_string())
    .fetch_all(&mut *c)
    .await?)
}

/// Braucht noch ein Eintrag den Blob `sha256`?
async fn blob_verwendet(c: &mut SqliteConnection, sha256: &str) -> Ergebnis<bool> {
    Ok(sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM medien WHERE sha256 = $1)")
        .bind(sha256)
        .fetch_one(&mut *c)
        .await?)
}

// ------------------------------------------------------------ Ändern

/// Was `aendern` an einer Datei setzt; `None` bleibt.
#[derive(Default)]
struct Aenderung {
    name: Option<String>,
    /// `Some(None)`: ohne Ordner.
    ordner: Option<Option<Uuid>>,
    rechte: Option<String>,
    beschreibung: Option<String>,
    papierkorb: Option<bool>,
}

/// Schreibt eine Änderung. Ein Zielordner muss es geben (sonst 404).
async fn aendern(z: &Status, id: Uuid, f: impl FnOnce(&mut Aenderung)) -> Ergebnis<Datei> {
    let mut a = Aenderung::default();
    f(&mut a);
    let mut tx = db::schreiben(&z.db).await?;
    let da: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM medien WHERE id = $1)").bind(id).fetch_one(&mut *tx).await?;
    if !da {
        return Err(fehlt());
    }
    if let Some(Some(o)) = a.ordner {
        ordner::pruefen(&mut tx, o).await?;
    }
    sqlx::query(crate::db::sql!(
        "UPDATE medien SET name = COALESCE($2, name), ordner_id = CASE WHEN $3 THEN $4 ELSE ordner_id END, rechte = COALESCE($5, rechte), \
         beschreibung = COALESCE($6, beschreibung), papierkorb = COALESCE($7, papierkorb), papierkorb_seit = CASE WHEN $7 IS NULL THEN papierkorb_seit WHEN $7 THEN COALESCE(papierkorb_seit, {JETZT}) END, geaendert = {JETZT} WHERE id = $1"
    ))
    .bind(id)
    .bind(&a.name)
    .bind(a.ordner.is_some())
    .bind(a.ordner.flatten())
    .bind(&a.rechte)
    .bind(&a.beschreibung)
    .bind(a.papierkorb)
    .execute(&mut *tx)
    .await?;
    let d = datei(&mut tx, id).await?;
    tx.commit().await?;
    Ok(d)
}

/// `bibliothek_fokus_setzen {id, fokus: {x, y} | null}`: der Bildausschnitt eines Bildes für
/// zugeschnittene Flächen der Website (Karten, wirkt mit der nächsten Veröffentlichung); nur für
/// Bilder.
async fn fokus_setzen(z: &Status, id: Uuid, fokus: Option<Fokus>) -> Ergebnis<Datei> {
    if let Some(f) = fokus {
        if f.x > 100 || f.y > 100 {
            return Err(Fehler::ungueltig("Der Bildausschnitt liegt zwischen 0 und 100 Prozent.").mit_details(json!({ "feld": "fokus" })));
        }
    }
    let mut tx = db::schreiben(&z.db).await?;
    let typ: Option<String> = sqlx::query_scalar("SELECT typ FROM medien WHERE id = $1").bind(id).fetch_optional(&mut *tx).await?;
    let typ = typ.ok_or_else(fehlt)?;
    if !erkennen::ist_bild(&typ) {
        return Err(Fehler::ungueltig("Einen Bildausschnitt gibt es nur für Bilder."));
    }
    sqlx::query(crate::db::sql!("UPDATE medien SET fokus_x = $2, fokus_y = $3, geaendert = {JETZT} WHERE id = $1"))
        .bind(id)
        .bind(fokus.map(|f| i64::from(f.x)))
        .bind(fokus.map(|f| i64::from(f.y)))
        .execute(&mut *tx)
        .await?;
    let d = datei(&mut tx, id).await?;
    tx.commit().await?;
    Ok(d)
}

/// Löscht Dateien, die länger als [`crate::inhalte::PAPIERKORB_TAGE`] Tage im Papierkorb liegen
/// (Hintergrund, `betrieb`), wie Texte (`inhalte::papierkorb_aufraeumen`). Jede steht danach im
/// Protokoll (`automatisch`, `papierkorb_frist_abgelaufen`, mit ihrer Kennung).
pub async fn papierkorb_aufraeumen(z: &Status) -> Ergebnis<u64> {
    let faellig: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM medien WHERE papierkorb AND papierkorb_seit <= $1 ORDER BY papierkorb_seit LIMIT 1000")
        .bind(crate::inhalte::papierkorb_grenze())
        .fetch_all(&z.db)
        .await?;
    let mut n = 0;
    for id in faellig {
        if endgueltig_loeschen(z, id).await? {
            crate::protokoll::automatisch(&z.db, "papierkorb_frist_abgelaufen", Some(id.to_string()), None).await;
            n += 1;
        }
    }
    Ok(n)
}

/// Löscht eine Datei aus dem Papierkorb; der Blob verschwindet erst, wenn ihn kein Eintrag mehr
/// braucht (`blob_verwendet`), und erst nach dem Commit (`ablage::beiseitelegen`). Eine öffentliche Kopie
/// bleibt (sie gehört zu einer Veröffentlichung). Eine schon gelöschte Datei ist kein Fehler.
async fn endgueltig_loeschen(z: &Status, id: Uuid) -> Ergebnis<bool> {
    let mut tx = db::schreiben(&z.db).await?;
    let zeile: Option<(bool, String)> = sqlx::query_as("SELECT papierkorb, sha256 FROM medien WHERE id = $1").bind(id).fetch_optional(&mut *tx).await?;
    let Some((papierkorb, sha256)) = zeile else { return Ok(false) };
    if !papierkorb {
        return Err(Fehler::ungueltig("Lege die Datei zuerst in den Papierkorb."));
    }
    let n = sqlx::query("DELETE FROM medien WHERE id = $1 AND papierkorb").bind(id).execute(&mut *tx).await?.rows_affected();
    if n == 0 {
        return Ok(false);
    }
    // Noch in der Transaktion geht die Datei beiseite: Ein gleichzeitiges Hochladen desselben
    // Inhalts wartet auf die Schreibsperre und legt die Datei nach seinem Eintrag wieder hin.
    // Weg ist sie erst nach dem Commit. Scheitert der (voller Datenträger), gibt es den Eintrag
    // noch, und seine Datei kommt zurück; vorher gelöscht, bliebe ein Eintrag ohne Datei.
    let beiseite = if blob_verwendet(&mut tx, &sha256).await? { None } else { ablage::beiseitelegen(z, &sha256).await };
    match tx.commit().await {
        Ok(()) => {
            if let Some(b) = beiseite {
                b.entfernen().await;
            }
            Ok(true)
        }
        Err(f) => {
            if let Some(b) = beiseite {
                b.zuruecklegen().await;
            }
            Err(f.into())
        }
    }
}

pub fn routen() -> Router<Status> {
    routen::routen()
}

/// Eine öffentliche Datei: Name in der öffentlichen Ablage (SHA-256 ihres Inhalts), Medientyp
/// (derselbe wie der des Originals), Dateiname des Originals und Abmessungen wie angezeigt (für
/// `<img width height>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OeffentlicheKopie {
    pub sha256: String,
    pub typ: String,
    pub name: String,
    pub breite: u32,
    pub hoehe: u32,
}

/// Angaben zu einem Medium für die Prüfung vor dem Veröffentlichen.
#[derive(Clone, Debug)]
pub struct Angaben {
    pub id: Uuid,
    pub name: String,
    pub typ: String,
    pub papierkorb: bool,
}

/// Name, Typ und Papierkorb der genannten Medien (die es gibt).
pub async fn angaben(z: &Status, ids: &[Uuid]) -> Ergebnis<Vec<Angaben>> {
    type Zeile = (Uuid, String, String, bool);
    let zeilen: Vec<Zeile> = sqlx::query_as("SELECT m.id, m.name, m.typ, m.papierkorb FROM medien m WHERE m.id IN (SELECT unhex(value) FROM json_each($1))")
        .bind(db::kennungen(ids))
        .fetch_all(&z.db)
        .await?;
    Ok(zeilen.into_iter().map(|(id, name, typ, papierkorb)| Angaben { id, name, typ, papierkorb }).collect())
}

/// Für Texte und Seiten: Jedes neu eingefügte Medium (Block, Galerie, Quelle, Blogbild) muss es
/// geben (sonst 404 mit `details.medien`).
pub async fn verwenden_pruefen(c: &mut SqliteConnection, ids: &[Uuid]) -> Ergebnis<()> {
    if ids.is_empty() { return Ok(()); }
    let da: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM medien WHERE id IN (SELECT unhex(value) FROM json_each($1))").bind(db::kennungen(ids)).fetch_all(&mut *c).await?;
    if let Some(m) = ids.iter().find(|m| !da.contains(m)) {
        return Err(fehlt().mit_details(json!({ "feld": "bloecke", "medien": [m] })));
    }
    Ok(())
}

/// Für Texte und Seiten beim Speichern: Blöcke dürfen nur auf Bilder verweisen, denn was ein
/// Block verwendet, kann öffentlich werden. `ids` sind die neu hinzugekommenen Verweise; was es
/// nicht gibt, bleibt erlaubt (es erscheint nicht und steht als Warnung im Bericht).
pub async fn nur_bilder(c: &mut SqliteConnection, ids: &[Uuid]) -> Ergebnis<()> {
    if ids.is_empty() { return Ok(()); }
    let andere: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, name FROM medien WHERE id IN (SELECT unhex(value) FROM json_each($1)) AND typ NOT IN (SELECT value FROM json_each($2))",
    )
    .bind(db::kennungen(ids))
    .bind(db::liste(erkennen::BILDTYPEN))
    .fetch_all(&mut *c)
    .await?;
    if let Some((_, name)) = andere.first() {
        return Err(Fehler::ungueltig(format!("„{name}“ ist kein Bild. In Texten und auf Seiten erscheinen nur Bilder (PNG, JPEG, GIF, WebP); andere Dateien bleiben Quellen.")).mit_details(json!({ "feld": "bloecke", "medien": andere.iter().map(|(id, _)| id).collect::<Vec<_>>() })));
    }
    Ok(())
}

/// Für Veröffentlichungen: legt das Bild ohne Metadaten in die öffentliche Ablage
/// `<daten>/oeffentlich/<sha256 der Datei>` (falls noch nicht geschehen). Nur Bilder
/// (`BILDTYPEN`) und nichts aus dem Papierkorb; alles andere wird nie öffentlich. Ein Bild über
/// den Grenzen oder mit PHP-Code wird nicht veröffentlicht; der Fehler sagt dem Betreiber, was zu
/// tun ist.
pub async fn fuer_veroeffentlichung(z: &Status, id: uuid::Uuid) -> Ergebnis<OeffentlicheKopie> {
    let zeile: Option<(String, String, String, bool)> = sqlx::query_as("SELECT sha256, typ, name, papierkorb FROM medien WHERE id = $1").bind(id).fetch_optional(&z.db).await?;
    let (sha256, typ, name, papierkorb) = zeile.ok_or_else(fehlt)?;
    if papierkorb {
        return Err(Fehler::nicht_gefunden("Diese Datei liegt im Papierkorb und wird nicht veröffentlicht."));
    }
    if !erkennen::ist_bild(&typ) {
        return Err(Fehler::ungueltig("Auf der Website erscheinen nur Bilder; diese Datei wird nicht veröffentlicht."));
    }
    let (kopie, breite, hoehe) = oeffentliche_kopie(z, &sha256, &typ).await?;
    Ok(OeffentlicheKopie { sha256: kopie, typ, name, breite, hoehe })
}

/// Liest höchstens `bilder::MAX_BYTES` und ein Byte mehr: Mehr nimmt `fuer_die_website` ohnehin
/// nicht an, und das eine Byte genügt für seine Meldung „zu groß“.
fn begrenzt_lesen(pfad: &std::path::Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut roh = Vec::new();
    std::fs::File::open(pfad)?.take(crate::bilder::MAX_BYTES as u64 + 1).read_to_end(&mut roh)?;
    Ok(roh)
}

/// Das Original `sha256` (Typ `typ`, beim Hochladen am Inhalt erkannt), wie es auf die Website
/// ginge: ohne Metadaten, in den Grenzen, ohne PHP (`metadaten::fuer_die_website`). Dasselbe
/// zeigen die Bibliothek und die Vorschau des Entwurfs. Gelesen und bereinigt wird außerhalb der
/// Laufzeit; dekodiert wird nichts.
pub(crate) async fn ohne_metadaten(z: &Status, sha256: &str, typ: &str) -> Ergebnis<metadaten::Bereinigt> {
    let pfad = ablage::pfad(z, sha256);
    let t = typ.to_string();
    tokio::task::spawn_blocking(move || match begrenzt_lesen(&pfad) {
        Ok(roh) => metadaten::fuer_die_website(&t, &roh),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(Fehler::nicht_gefunden("Die Datei fehlt in der Ablage.")),
        Err(e) => Err(e.into()),
    })
    .await
    .map_err(|_| Fehler::intern("Das Bild ließ sich nicht lesen."))?
}

/// Name und Abmessungen der öffentlichen Datei des Originals `sha256` ([`ohne_metadaten`]); legt
/// sie an, wenn es sie noch nicht gibt. `medien_oeffentlich` merkt sich Zuordnung und
/// Abmessungen, damit nicht jede Veröffentlichung jedes Bild neu liest.
async fn oeffentliche_kopie(z: &Status, sha256: &str, typ: &str) -> Ergebnis<(String, u32, u32)> {
    type Bekannt = (String, Option<i64>, Option<i64>);
    let bekannt: Option<Bekannt> =
        sqlx::query_as("SELECT kopie, breite, hoehe FROM medien_oeffentlich WHERE sha256 = $1 AND verfahren = $2").bind(sha256).bind(metadaten::VERFAHREN).fetch_optional(&z.db).await?;
    if let Some((k, Some(b), Some(h))) = bekannt {
        if let (Ok(b), Ok(h)) = (u32::try_from(b), u32::try_from(h)) {
            if tokio::fs::try_exists(ablage::oeffentlich(z).join(&k)).await.unwrap_or(false) {
                return Ok((k, b, h));
            }
        }
    }
    let bild = ohne_metadaten(z, sha256, typ).await.inspect_err(|f| tracing::warn!("Bild {sha256} nicht veröffentlicht: {}", f.text))?;
    use sha2::Digest;
    let name = hex::encode(sha2::Sha256::digest(&bild.daten));
    ablage::oeffentlich_ablegen(z, &name, &bild.daten).await?;
    sqlx::query(crate::db::sql!(
        "INSERT INTO medien_oeffentlich (sha256, kopie, verfahren, breite, hoehe) VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (sha256) DO UPDATE SET kopie = excluded.kopie, verfahren = excluded.verfahren, breite = excluded.breite, hoehe = excluded.hoehe, erstellt = {JETZT}"
    ))
    .bind(sha256)
    .bind(&name)
    .bind(metadaten::VERFAHREN)
    .bind(i64::from(bild.breite))
    .bind(i64::from(bild.hoehe))
    .execute(&z.db)
    .await?;
    Ok((name, bild.breite, bild.hoehe))
}

/// Entfernt liegengebliebene Eingangsdateien (älter als ein Tag); siehe `ablage::eingang_aufraeumen`.
pub async fn eingang_aufraeumen(z: &Status) -> Ergebnis<u64> {
    ablage::eingang_aufraeumen(z).await
}

/// Entfernt aus der öffentlichen Ablage alles, was nicht in `behalten` steht (Zwischendateien
/// erst, wenn sie eine Stunde alt sind). Liefert die Zahl der entfernten Dateien.
pub async fn oeffentliche_ablage_aufraeumen(z: &Status, behalten: &std::collections::BTreeSet<String>) -> Ergebnis<u64> {
    ablage::oeffentlich_aufraeumen(z, behalten).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::konfig::Konfig;
    use crate::zustand::Zustand;

    fn pruefsumme(s: &str) -> String {
        use sha2::Digest;
        hex::encode(sha2::Sha256::digest(s.as_bytes()))
    }

    /// Eine Datei direkt in der Datenbank (wie `eintragen`, ohne Ablage).
    async fn medium(z: &Status, name: &str, typ: &str, sha256: &str) -> Uuid {
        let id = Uuid::new_v4();
        sqlx::query("INSERT INTO medien (id, name, sha256, typ, groesse) VALUES ($1, $2, $3, $4, 10)")
            .bind(id)
            .bind(name)
            .bind(sha256)
            .bind(typ)
            .execute(&z.db)
            .await
            .unwrap();
        id
    }

    async fn ok(k: &Kontext, name: &str, a: Value) -> Value {
        match ausfuehren(k, name, &a).await.expect("ein Befehl der Bibliothek") {
            Ok(v) => v,
            Err(f) => panic!("{name}: {f}"),
        }
    }

    async fn fehler(k: &Kontext, name: &str, a: Value) -> Fehler {
        match ausfuehren(k, name, &a).await.expect("ein Befehl der Bibliothek") {
            Ok(v) => panic!("{name} sollte scheitern: {v}"),
            Err(f) => f,
        }
    }

    fn anzahl(v: &Value) -> usize { v.as_array().unwrap().len() }

    /// Scheitert der Commit des endgültigen Löschens, gibt es den Eintrag noch, und dann muss es
    /// auch seine Datei noch geben: Sie verschwindet erst nach dem Commit.
    #[tokio::test]
    async fn blob_bleibt_wenn_der_commit_scheitert() {
        let wurzel = tempfile::tempdir().unwrap();
        let z = Zustand::oeffnen(Konfig::fuer_test(wurzel.path())).await.unwrap();
        let k = Kontext::neu(z.clone(), None);
        let sha = pruefsumme("einzeln");
        let id = medium(&z, "Einzeln.txt", "text/plain", &sha).await;
        let blob = blob_pfad(&z, &sha);
        std::fs::create_dir_all(blob.parent().unwrap()).unwrap();
        std::fs::write(&blob, b"einzeln").unwrap();
        let reste = || std::fs::read_dir(blob.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with('.')).collect::<Vec<_>>();
        ok(&k, "bibliothek_papierkorb", json!({ "id": id, "papierkorb": true })).await;
        // Ein Verweis, den die Datenbank erst beim Commit prüft: Das Löschen der Zeile gelingt,
        // der Commit scheitert.
        sqlx::query("CREATE TABLE halter (medium REFERENCES medien(id) DEFERRABLE INITIALLY DEFERRED)").execute(&z.db).await.unwrap();
        sqlx::query("INSERT INTO halter SELECT id FROM medien WHERE id = $1").bind(id).execute(&z.db).await.unwrap();
        fehler(&k, "bibliothek_endgueltig_loeschen", json!({ "id": id })).await;
        let da: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM medien WHERE id = $1").bind(id).fetch_one(&z.db).await.unwrap();
        assert_eq!(da, 1, "der Eintrag ist noch da");
        assert_eq!(std::fs::read(&blob).ok().as_deref(), Some(&b"einzeln"[..]), "und seine Datei auch");
        assert!(reste().is_empty(), "nichts bleibt beiseite liegen: {:?}", reste());

        // Ohne das Hindernis gehen beide.
        sqlx::query("DROP TABLE halter").execute(&z.db).await.unwrap();
        assert_eq!(ok(&k, "bibliothek_endgueltig_loeschen", json!({ "id": id })).await["geloescht"], true);
        assert!(!blob.exists());
        assert!(reste().is_empty(), "{:?}", reste());

        // Was beiseite liegen blieb (das Programm endete mittendrin), räumt der Hintergrund auf:
        // zurück an ihren Ort, wenn ein Eintrag die Datei braucht, sonst weg.
        let gebraucht = pruefsumme("gebraucht");
        medium(&z, "Gebraucht.txt", "text/plain", &gebraucht).await;
        let ordner = blob.parent().unwrap();
        std::fs::write(ordner.join(format!(".loeschen-{gebraucht}-0123")), b"gebraucht").unwrap();
        std::fs::write(ordner.join(format!(".loeschen-{sha}-0123")), b"einzeln").unwrap();
        assert_eq!(eingang_aufraeumen(&z).await.unwrap(), 1);
        assert_eq!(std::fs::read(blob_pfad(&z, &gebraucht)).unwrap(), b"gebraucht");
        assert!(!blob.exists() && reste().is_empty(), "{:?}", reste());
    }

    #[tokio::test]
    async fn bibliothek_in_sqlite() {
        use base64::Engine;
        let wurzel = tempfile::tempdir().unwrap();
        let z = Zustand::oeffnen(Konfig::fuer_test(wurzel.path())).await.unwrap();
        let k = Kontext::neu(z.clone(), None);
        assert!(ausfuehren(&k, "gibt_es_nicht", &json!({})).await.is_none());

        let reader = medium(&z, "Reader.txt", "text/plain", &pruefsumme("reader")).await;
        let werte = medium(&z, "Messwerte_Juli.csv", "text/csv", &pruefsumme("werte")).await;
        let bild = medium(&z, "Station.png", "image/png", &pruefsumme("bild")).await;
        let pdf = medium(&z, "Bericht Kühlwirkung.pdf", "application/pdf", &pruefsumme("pdf")).await;
        // Was es nicht mehr gibt (Etappe 7 von docs/VEREINFACHUNG.md): Leseansicht, Anmerkungen,
        // Stern und Volltextsuche.
        for weg in ["bibliothek_suchen", "bibliothek_datei_lesen", "bibliothek_anmerkung_setzen", "bibliothek_markieren"] {
            assert!(ausfuehren(&k, weg, &json!({ "id": reader })).await.is_none(), "{weg}");
        }

        // ---- Angaben und Liste
        let d = ok(&k, "bibliothek_datei_angaben", json!({ "id": reader })).await;
        assert_eq!(d["typgruppe"], "dokument");
        assert_eq!(d["ordner"], "");
        assert_eq!(d["ordnerId"], Value::Null);
        assert_eq!(d["adresse"], format!("/api/medien/{reader}"));
        for weg in ["besitzer", "hochgeladenVon", "eigene", "kiGesperrt", "kiStatus", "markiert", "geoeffnet", "status", "version"] {
            assert!(d.get(weg).is_none(), "{weg}");
        }
        assert_eq!(fehler(&k, "bibliothek_datei_angaben", json!({ "id": "kaputt" })).await.code, "nicht_gefunden");
        assert_eq!(anzahl(&ok(&k, "bibliothek_liste", json!({})).await), 4);
        let bilder = ok(&k, "bibliothek_liste", json!({ "typgruppe": "bild" })).await;
        assert_eq!(anzahl(&bilder), 1);
        assert_eq!(bilder[0]["vorschau"], format!("/api/medien/{bild}/vorschau"));

        // ---- Ändern
        let d = ok(&k, "bibliothek_angaben_setzen", json!({ "id": bild, "beschreibung": " Gutachten zum Stadtklima ", "rechte": "CC BY 4.0" })).await;
        assert_eq!(d["beschreibung"], "Gutachten zum Stadtklima");
        assert_eq!(fehler(&k, "bibliothek_angaben_setzen", json!({ "id": bild, "rechte": "x".repeat(201) })).await.code, "zu_gross");
        let d = ok(&k, "bibliothek_fokus_setzen", json!({ "id": bild, "fokus": { "x": 10, "y": 90 } })).await;
        assert_eq!(d["fokus"], json!({ "x": 10, "y": 90 }));
        assert_eq!(ok(&k, "bibliothek_fokus_setzen", json!({ "id": bild, "fokus": null })).await["fokus"], Value::Null);
        assert_eq!(fehler(&k, "bibliothek_fokus_setzen", json!({ "id": pdf, "fokus": { "x": 1, "y": 1 } })).await.code, "ungueltig");
        assert_eq!(fehler(&k, "bibliothek_fokus_setzen", json!({ "id": bild, "fokus": { "x": 101, "y": 1 } })).await.code, "ungueltig");
        assert_eq!(ok(&k, "bibliothek_umbenennen", json!({ "id": pdf, "name": "Gutachten.pdf" })).await["name"], "Gutachten.pdf");
        assert_eq!(fehler(&k, "bibliothek_umbenennen", json!({ "id": pdf, "name": "  " })).await.code, "ungueltig");

        // ---- Ordner
        let quellen: Uuid = serde_json::from_value(ok(&k, "bibliothek_ordner_anlegen", json!({ "name": "Quellen" })).await["id"].clone()).unwrap();
        assert_eq!(fehler(&k, "bibliothek_ordner_anlegen", json!({ "name": " QUELLEN " })).await.code, "ungueltig");
        assert_eq!(fehler(&k, "bibliothek_ordner_anlegen", json!({ "name": "a/b" })).await.code, "ungueltig");
        let unter: Uuid = serde_json::from_value(ok(&k, "bibliothek_ordner_anlegen", json!({ "name": "Unter", "eltern": quellen })).await["id"].clone()).unwrap();
        assert_eq!(fehler(&k, "bibliothek_ordner_anlegen", json!({ "name": "Waise", "eltern": Uuid::new_v4() })).await.code, "nicht_gefunden");
        // Kein Ordner wird sein eigener Unterordner.
        assert_eq!(fehler(&k, "bibliothek_ordner_verschieben", json!({ "id": quellen, "eltern": unter })).await.code, "ungueltig");
        assert_eq!(fehler(&k, "bibliothek_ordner_verschieben", json!({ "id": quellen, "eltern": quellen })).await.code, "ungueltig");
        ok(&k, "bibliothek_ordner_verschieben", json!({ "id": unter, "eltern": null })).await;
        ok(&k, "bibliothek_ordner_verschieben", json!({ "id": quellen, "eltern": unter })).await;
        ok(&k, "bibliothek_ordner_verschieben", json!({ "id": quellen, "eltern": null })).await;
        ok(&k, "bibliothek_ordner_verschieben", json!({ "id": unter, "eltern": quellen })).await;

        assert_eq!(ok(&k, "bibliothek_verschieben", json!({ "id": werte, "ordnerId": quellen })).await["ordner"], "Quellen");
        assert_eq!(ok(&k, "bibliothek_verschieben", json!({ "id": werte, "ordnerId": unter })).await["ordner"], "Unter");
        assert_eq!(fehler(&k, "bibliothek_verschieben", json!({ "id": werte, "ordnerId": Uuid::new_v4() })).await.code, "nicht_gefunden");
        // Nur nach Kennung; der Name eines Ordners war der Weg älterer Aufrufer.
        assert_eq!(fehler(&k, "bibliothek_verschieben", json!({ "id": werte, "ordner": "Quellen" })).await.code, "ungueltig");
        assert_eq!(anzahl(&ok(&k, "bibliothek_liste", json!({ "ordnerId": unter })).await), 1);
        assert_eq!(anzahl(&ok(&k, "bibliothek_liste", json!({ "ordnerId": null })).await), 3);
        assert_eq!(
            ok(&k, "bibliothek_ordner", json!({})).await,
            json!([
                { "id": quellen, "name": "Quellen", "anzahl": 0, "eltern": null, "farbe": "#007783", "bild": null },
                { "id": unter, "name": "Unter", "anzahl": 1, "eltern": quellen, "farbe": "#007783", "bild": null },
            ])
        );

        // Das Ordnerbild bleibt, wie es kam (kein Zuschnitt, keine andere Größe), nur ohne
        // Metadaten, und behält seinen Medientyp.
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85).encode_image(&image::RgbImage::from_pixel(8, 6, image::Rgb([0, 119, 131]))).unwrap();
        let mit_kommentar = [&jpeg[..2], &[0xFF, 0xFE, 0, 15][..], b"Alex Beispiel", &jpeg[2..]].concat();
        ok(&k, "bibliothek_ordner_aendern", json!({ "id": quellen, "farbe": " #ABCDEF ", "bild": base64::engine::general_purpose::STANDARD.encode(&mit_kommentar) })).await;
        let o = ok(&k, "bibliothek_ordner", json!({})).await;
        assert_eq!(o[0]["farbe"], "#abcdef");
        assert!(o[0]["bild"].as_str().unwrap().starts_with(&format!("/api/bibliothek/ordner/{quellen}/bild?v=")), "{o}");
        let r = ordner::bild(&z, quellen).await.unwrap();
        assert_eq!(r.headers()[axum::http::header::CONTENT_TYPE], "image/jpeg");
        let b = axum::body::to_bytes(r.into_body(), usize::MAX).await.unwrap();
        assert_eq!(&b[..], &jpeg[..], "dieselbe Datei ohne den Kommentar");
        // Kein Bild, zu groß, über den Grenzen: abgelehnt.
        for (bild, code) in [(b"kein Bild".to_vec(), "ungueltig"), (vec![0xFF; ordner::MAX_BILD + 1], "zu_gross")] {
            assert_eq!(fehler(&k, "bibliothek_ordner_aendern", json!({ "id": quellen, "bild": base64::engine::general_purpose::STANDARD.encode(&bild) })).await.code, code);
        }
        assert_eq!(ordner::bild(&z, unter).await.expect_err("ohne Bild").code, "nicht_gefunden");
        assert_eq!(fehler(&k, "bibliothek_ordner_aendern", json!({ "id": unter, "name": "quellen" })).await.code, "ungueltig");
        ok(&k, "bibliothek_ordner_aendern", json!({ "id": quellen, "bild": "" })).await;
        assert_eq!(ok(&k, "bibliothek_ordner", json!({})).await[0]["bild"], Value::Null);
        // Löschen gibt Dateien und Unterordner an die Ebene darüber.
        assert_eq!(ok(&k, "bibliothek_ordner_loeschen", json!({ "id": unter })).await["eltern"], json!(quellen));
        assert_eq!(ok(&k, "bibliothek_datei_angaben", json!({ "id": werte })).await["ordnerId"], json!(quellen));
        assert_eq!(fehler(&k, "bibliothek_ordner_loeschen", json!({ "id": unter })).await.code, "nicht_gefunden");

        // ---- Papierkorb und endgültiges Löschen
        let gemeinsam = pruefsumme("gemeinsam");
        let erste = medium(&z, "Erste.txt", "text/plain", &gemeinsam).await;
        let zweite = medium(&z, "Zweite.txt", "text/plain", &gemeinsam).await;
        let blob = blob_pfad(&z, &gemeinsam);
        std::fs::create_dir_all(blob.parent().unwrap()).unwrap();
        std::fs::write(&blob, b"gemeinsam").unwrap();
        assert_eq!(fehler(&k, "bibliothek_endgueltig_loeschen", json!({ "id": erste })).await.code, "ungueltig");
        assert_eq!(ok(&k, "bibliothek_papierkorb", json!({ "id": erste, "papierkorb": true })).await["papierkorb"], true);
        assert_eq!(anzahl(&ok(&k, "bibliothek_liste", json!({ "papierkorb": true })).await), 1);
        assert_eq!(ok(&k, "bibliothek_endgueltig_loeschen", json!({ "id": erste })).await, json!({ "ok": true, "geloescht": true }));
        assert!(blob.exists(), "der Blob bleibt, solange ihn eine andere Datei braucht");
        assert_eq!(ok(&k, "bibliothek_endgueltig_loeschen", json!({ "id": erste })).await["geloescht"], false);
        ok(&k, "bibliothek_papierkorb", json!({ "id": zweite, "papierkorb": true })).await;
        ok(&k, "bibliothek_endgueltig_loeschen", json!({ "id": zweite })).await;
        assert!(!blob.exists(), "der letzte Eintrag nimmt den Blob mit");

        // ---- Für Website, Texte und Seiten
        let fremd = Uuid::new_v4();
        let mut c = z.db.acquire().await.unwrap();
        nur_bilder(&mut c, &[bild, fremd]).await.unwrap();
        assert_eq!(nur_bilder(&mut c, &[bild, pdf]).await.unwrap_err().details.unwrap()["medien"], json!([pdf]));
        verwenden_pruefen(&mut c, &[bild, reader]).await.unwrap();
        assert_eq!(verwenden_pruefen(&mut c, &[bild, fremd]).await.unwrap_err().details.unwrap()["medien"], json!([fremd]));
        drop(c);
        let a = angaben(&z, &[bild, fremd, pdf]).await.unwrap();
        assert_eq!(a.len(), 2);
        assert!(a.iter().any(|x| x.id == pdf && x.typ == "application/pdf" && !x.papierkorb));

        // ---- Die Spalte `medien.typgruppe` rechnet wie `erkennen::typgruppe`.
        let typen = [
            "image/png", "image/svg+xml", "application/pdf", "audio/mpeg", "video/mp4", "text/plain", "text/csv", "text/markdown", "application/vnd.ms-excel",
            "application/vnd.oasis.opendocument.text", "application/msword", "application/epub+zip", "application/zip", "application/octet-stream",
        ];
        for (i, t) in typen.iter().enumerate() {
            medium(&z, &format!("Typ {i}"), t, &pruefsumme(t)).await;
        }
        let zeilen: Vec<(String, String)> = sqlx::query_as("SELECT DISTINCT typ, typgruppe FROM medien").fetch_all(&z.db).await.unwrap();
        assert!(zeilen.len() >= typen.len());
        for (typ, gruppe) in zeilen {
            assert_eq!(gruppe, erkennen::typgruppe(&typ), "{typ}");
        }
        assert_eq!(anzahl(&ok(&k, "bibliothek_liste", json!({ "typgruppe": "sonstige" })).await), 2);
    }
}
