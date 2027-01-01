//! Texte (Manuskripte aus Blöcken), Revisionen und Kategorien.
//!
//! - Die Website zeigt die feste `website_revision` (aus `text_revisionen`); Vormerken geht direkt
//!   von jeder vorhandenen Revision, eine spätere Bearbeitung geht nie ungeprüft online (T-07).
//!   Der Stand auf der Website ist abgeleitet: nicht online, vorgemerkt, online, zurückgezogen
//!   (docs/TEXTE.md). Jede fachliche Änderung schreibt den Verlauf (`verlauf`, `text_verlauf`).
//!   `oeffentlich` liest live veröffentlichte Texte als öffentliche Fassung aus der
//!   Veröffentlichung.
//! - Medien in Blöcken und Galerien müssen vorhanden sein (sonst 404) und Bilder sein (sonst 422).
//! - Kategorien gelten für die ganze Website.
//! - Gelöschte Texte liegen bis zum Ende ihrer Frist im Papierkorb (`papierkorb`).
//!
//! Medienverweise in Blöcken: Ein Block verweist auf ein Medium der Bibliothek mit
//! `daten.medien = "<Kennung des Mediums>"` (eine Kennung je Block). Daraus entsteht die
//! Medienliste veröffentlichter Texte (`veroeffentlichte_texte`).
//!
//! Ein Text steht in der Sprache seiner Website (`website.sprache`); Fassungen in weiteren Sprachen
//! gibt es ab Etappe 2b von docs/VEREINFACHUNG.md nicht mehr.

mod beitragsschutz;
pub mod bloecke;
pub mod eingabe;
pub mod inline;
pub mod klartext;
mod oeffentlich;
mod papierkorb;
mod taxonomie;
pub(crate) mod texte;
pub mod verlauf;

pub use bloecke::Angabe;
// Papierkorb der Texte: Aufräumen im Hintergrund (`betrieb`).
pub use papierkorb::{aufraeumen as papierkorb_aufraeumen, grenze as papierkorb_grenze, TAGE as PAPIERKORB_TAGE};
pub use klartext::{klartext, Klartext};
pub use texte::{
    nicht_gefunden as text_fehlt, Block, Text, TextKopf, Textstatus, Version,
    BLOCKARTEN,
};
pub use texte::{
    bloecke_pruefen, woerter_zaehlen, MAX_BESCHREIBUNG, MAX_BLOCKTEXT, MAX_BLOECKE,
    MAX_BLOECKE_BYTES, MAX_TITEL,
};
// Ab Etappe 1 von docs/VEREINFACHUNG.md: „Veröffentlichen“ übernimmt die wartenden Texte.
pub use texte::{liste as texte_liste, wuensche_uebernehmen};

use crate::befehle::{arg, arg_opt, lesen, schreiben, wert, Kontext, Vertrag};
use crate::db::JETZT;
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use serde_json::{json, Value};
use sqlx::types::Json;
use uuid::Uuid;
use crate::zeit::Zeitpunkt;

pub const BEFEHLE: &[Vertrag] = &[
    // `bereich`: alle (Vorgabe) oder `website`, die öffentlichen Fassungen aus der aktuellen
    // Veröffentlichung.
    lesen("texte_liste"),
    // Die zuletzt bearbeiteten Texte für die Seitenleiste, schlank und begrenzt.
    lesen("texte_zuletzt"),
    lesen("text_oeffentliche_fassung_lesen"),
    lesen("text_verlauf"),
    lesen("text_lesen"),
    lesen("text_versionen"),
    lesen("text_version_lesen"),
    schreiben("text_anlegen"),
    schreiben("text_speichern"),
    schreiben("text_vorschaubild_setzen"),
    schreiben("text_gliederung_setzen"),
    schreiben("text_umbenennen"),
    schreiben("text_duplizieren"),
    // `text_loeschen` legt in den Papierkorb; endgültig löschen lassen sich nur Texte im
    // Papierkorb (sonst 409 `nicht_im_papierkorb`).
    schreiben("text_loeschen"),
    lesen("texte_papierkorb"),
    schreiben("text_wiederherstellen"),
    schreiben("text_endgueltig_loeschen"),
    schreiben("papierkorb_leeren"),
    // Wie lange gelöschte Texte im Papierkorb bleiben (1, 7, 14, 30, 90 oder 365 Tage).
    // Vormerken (von jeder vorhandenen Revision) und Zurückziehen; die Oberfläche nutzt es ab
    // Etappe 1 von docs/VEREINFACHUNG.md nicht mehr (Etappe 7 räumt es fort). Der Wunsch dabei
    // geht durch dieselben Prüfungen wie `text_website_setzen` (`texte::vormerken`).
    schreiben("text_veroeffentlichung_setzen"),
    // Ab Etappe 1: ob ein Text auf die Website gehört und wann er erscheint (wirkt mit
    // `website_veroeffentlichen`).
    schreiben("text_website_setzen"),
    // Passwortschutz auf der Website: setzen, ändern, entfernen.
    schreiben("text_website_schutz_setzen"),
    lesen("taxonomie_liste"),
    schreiben("kategorie_anlegen"),
    schreiben("kategorie_umbenennen"),
    schreiben("kategorie_loeschen"),
    schreiben("kategorie_zusammenfuehren"),
    // Prüft eine Einbettungsadresse gegen die Positivliste; liest und speichert nichts.
    lesen("einbettung_pruefen"),
];

/// Eine Kennung aus den Argumenten. Eine unlesbare Kennung kann zu nichts gehören, deshalb
/// derselbe Fehler wie für eine unbekannte.
pub(crate) fn kennung(a: &Value, name: &str, fehlt: fn() -> Fehler) -> Ergebnis<Uuid> {
    let s: String = arg(a, name)?;
    Uuid::parse_str(s.trim()).map_err(|_| fehlt())
}

pub async fn ausfuehren(k: &Kontext, name: &str, a: &Value) -> Option<Ergebnis<Value>> {
    if !BEFEHLE.iter().any(|v| v.name == name) {
        return None;
    }
    Some(befehl(k, name, a).await)
}

async fn befehl(k: &Kontext, name: &str, a: &Value) -> Ergebnis<Value> {
    let z = &k.z;
    let text_id = || kennung(a, "id", texte::nicht_gefunden);
    match name {
        "texte_liste" => {
            let bereich = arg_opt::<String>(a, "bereich")?;
            match bereich.as_deref().map(str::trim) {
                // Die öffentlichen Fassungen aus der aktuellen Veröffentlichung.
                Some("website") => oeffentlich::liste(z).await,
                None | Some("") | Some("alle") => wert(texte::liste(z).await?),
                Some(_) => Err(Fehler::ungueltig("Diesen Bereich gibt es nicht (alle, website).")
                    .mit_details(json!({ "feld": "bereich" }))),
            }
        }
        "texte_zuletzt" => {
            let anzahl = arg_opt::<usize>(a, "anzahl")?.unwrap_or(5);
            let dazu = arg_opt::<Vec<uuid::Uuid>>(a, "dazu")?.unwrap_or_default();
            if !(1..=texte::MAX_ZULETZT).contains(&anzahl) || dazu.len() > texte::MAX_ZULETZT {
                return Err(Fehler::ungueltig(format!(
                    "Es gibt höchstens {} zuletzt bearbeitete Texte je Abfrage.",
                    texte::MAX_ZULETZT
                )));
            }
            wert(texte::zuletzt(z, anzahl, &dazu).await?)
        }
        "text_oeffentliche_fassung_lesen" => oeffentlich::lesen(z, kennung(a, "id", oeffentlich::fehlt)?).await,
        "text_verlauf" => verlauf::text_verlauf(z, text_id()?, arg_opt(a, "letzte")?).await,
        "text_lesen" => wert(texte::lesen(z, text_id()?).await?),
        "text_versionen" => {
            let grenze = arg_opt::<i64>(a, "grenze")?
                .unwrap_or(5000)
                .clamp(1, 100_000);
            wert(
                texte::versionen(
                    z,
                    text_id()?,
                    grenze,
                    arg_opt(a, "vor")?,
                )
                .await?,
            )
        }
        "text_version_lesen" => wert(
            texte::version_lesen(
                z,
                text_id()?,
                arg(a, "revision")?,
            )
            .await?,
        ),
        "text_anlegen" => wert(texte::anlegen(z, texte::Textaenderung::aus(a)?).await?),
        "text_speichern" => wert(
            texte::speichern(
                z,
                text_id()?,
                arg(a, "revision")?,
                &texte::Textaenderung::aus(a)?,
            )
            .await?,
        ),
        // Mit Pflichtrevision: Eine Änderung ohne erwartete Revision überschriebe still.
        "text_umbenennen" => {
            let aenderung = texte::Textaenderung {
                titel: Some(arg(a, "titel")?),
                ..Default::default()
            };
            wert(
                texte::speichern(
                    z,
                    text_id()?,
                    revision_pflicht(a)?,
                    &aenderung,
                )
                .await?
                .kopf,
            )
        }
        "text_vorschaubild_setzen" => {
            let bild = if a.get("medium").is_some_and(Value::is_null) {
                None
            } else {
                Some(arg(a, "medium")?)
            };
            wert(texte::vorschaubild_setzen(z, text_id()?, bild).await?)
        }
        "text_gliederung_setzen" => {
            let g = if a.get("gliederung").is_some_and(Value::is_null) { None } else { Some(arg(a, "gliederung")?) };
            wert(texte::gliederung_setzen(z, text_id()?, g).await?)
        }
        "text_duplizieren" => wert(texte::duplizieren(z, text_id()?).await?),
        "text_loeschen" => {
            // `geloescht`: Der Text ist aus dem Bestand verschwunden; `endgueltigAm`: bis wann er
            // im Papierkorb liegt.
            let bis = texte::loeschen(z, text_id()?, crate::befehle::arg_opt(a, "auchStartseite")?.unwrap_or(false)).await?;
            crate::website::geplant::nach_aenderung(z).await;
            Ok(
                json!({ "ok": true, "geloescht": bis.is_some(), "papierkorb": bis.is_some(), "endgueltigAm": bis }),
            )
        }
        "texte_papierkorb" => papierkorb::liste(z).await,
        "text_wiederherstellen" => {
            let aus = papierkorb::wiederherstellen(z, text_id()?).await?;
            crate::website::geplant::nach_aenderung(z).await;
            Ok(aus)
        }
        "text_endgueltig_loeschen" => {
            let geloescht = papierkorb::endgueltig_loeschen(z, text_id()?).await?;
            crate::website::geplant::nach_aenderung(z).await;
            Ok(json!({ "ok": true, "geloescht": geloescht }))
        }
        "papierkorb_leeren" => {
            let ids: Vec<String> = arg(a, "ids")?;
            // Unlesbare Kennungen gehören zu keinem Text.
            let ids: Vec<Uuid> = ids
                .iter()
                .filter_map(|x| Uuid::parse_str(x.trim()).ok())
                .collect();
            let geloescht = papierkorb::leeren(z, &ids).await?;
            crate::website::geplant::nach_aenderung(z).await;
            Ok(json!({ "ok": true, "geloescht": geloescht }))
        }
        "text_veroeffentlichung_setzen" => {
            let v = texte::Vormerkung {
                an: arg(a, "veroeffentlicht")?,
                revision: arg_opt(a, "revision")?,
                erscheinen: texte::Erscheinen::aus(a)?,
                versatz: texte::versatz_aus(a)?.unwrap_or(0),
            };
            let aus = texte::vormerken(z, text_id()?, v).await?;
            // Ein geplanter Text, den die Veröffentlichung schon enthält, erscheint nach dem
            // neuen Plan, ohne neue Veröffentlichung (verschoben, „sofort“, zurückgezogen).
            crate::website::geplant::nach_aenderung(z).await;
            Ok(aus)
        }
        "text_website_setzen" => wert(texte::website_setzen(z, text_id()?, texte::Websitewunsch::aus(a)?).await?),
        "text_website_schutz_setzen" => {
            let auftrag = beitragsschutz::Auftrag {
                passwort: arg_opt(a, "passwort")?,
                entfernen: arg_opt(a, "entfernen")?.unwrap_or(false),
                kurz_zeigen: arg_opt(a, "kurzZeigen")?,
            };
            beitragsschutz::setzen(z, text_id()?, auftrag).await
        }
        "taxonomie_liste" => wert(taxonomie::liste(z).await?),
        "kategorie_anlegen" => wert(taxonomie::anlegen(z, &arg::<String>(a, "name")?).await?),
        "kategorie_umbenennen" => {
            let id = kennung(a, "id", taxonomie::fehlt)?;
            wert(taxonomie::umbenennen(z, id, &arg::<String>(a, "name")?).await?)
        }
        "kategorie_loeschen" => {
            let texte = taxonomie::loeschen(z, kennung(a, "id", taxonomie::fehlt)?).await?;
            Ok(json!({ "ok": true, "texte": texte }))
        }
        "kategorie_zusammenfuehren" => {
            let id = kennung(a, "id", taxonomie::fehlt)?;
            let ziel = kennung(a, "ziel", taxonomie::fehlt)?;
            let (texte, ziel) = taxonomie::zusammenfuehren(z, id, ziel).await?;
            Ok(json!({ "ok": true, "texte": texte, "ziel": ziel }))
        }
        "einbettung_pruefen" => {
            let roh: String = arg(a, "adresse")?;
            let e = bloecke::einbettung::normalisieren(&roh).ok_or_else(|| {
                Fehler::ungueltig(bloecke::einbettung::ABGELEHNT)
                    .mit_details(json!({ "feld": "adresse" }))
            })?;
            Ok(
                json!({ "adresse": e.adresse, "anbieter": e.anbieter.schluessel(), "name": e.anbieter.name(), "video": e.anbieter.video() }),
            )
        }
        _ => Err(Fehler::unbekannt(name)),
    }
}

/// Die erwartete Revision eines Befehls, der sie verlangt (422 mit `feld: "revision"`).
fn revision_pflicht(a: &Value) -> Ergebnis<i64> {
    match arg_opt::<i64>(a, "revision") {
        Ok(Some(r)) => Ok(r),
        _ => Err(
            Fehler::ungueltig("Die erwartete Revision fehlt. Bitte lade den Text neu.")
                .mit_details(json!({ "feld": "revision" })),
        ),
    }
}

/// Ein Text, wie ihn eine Veröffentlichung der Website enthält (fester Revisionsstand).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct VeroeffentlichterText {
    pub id: uuid::Uuid,
    pub titel: String,
    /// Eindeutig, für `/beitraege/<slug>`; gilt für alle Fassungen.
    pub slug: String,
    pub beschreibung: String,
    /// Die öffentliche Autorzeile (Website, Feed). Ohne Konten kennt der Text keine Person: leer
    /// (ältere Veröffentlichungen tragen noch einen Namen).
    pub autor: String,
    pub kategorien: Vec<String>,
    pub revision: i64,
    pub veroeffentlicht_am: Zeitpunkt,
    /// Der Versatz der Ortszeit zur UTC in Minuten (östlich positiv), mit dem `veroeffentlicht_am`
    /// gesetzt wurde: In dieser Ortszeit zeigt die Website das Datum (`darstellung::datum`). Fehlt
    /// in älteren Veröffentlichungen und bei 0: UTC.
    #[serde(default, skip_serializing_if = "ist_null")]
    pub versatz_minuten: i32,
    /// Blöcke wie im Editor: `[{id, art, text, daten}]`.
    pub bloecke: Value,
    /// Medien (Kennungen), die die Blöcke verwenden.
    pub medien: Vec<uuid::Uuid>,
    /// Eigenes Blogbild. Frühere Veröffentlichungen haben weiterhin kein gesondertes Bild.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vorschaubild: Option<Uuid>,
    /// Angaben des Originals (ab 0.1.7; fehlen in älteren Veröffentlichungen).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub angaben: Vec<Angabe>,
    /// Gliederung auf der Website: `oben` oder `links` (docs/TEXTE.md); fehlt: keine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gliederung: Option<String>,
    /// Passwortschutz auf der Website (Format 5 des Stands). Fehlt in älteren Veröffentlichungen:
    /// dann ungeschützt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schutz: Option<BeitragsSchutz>,
    /// Nur beim Zusammenstellen, nie im Stand (ab Etappe 2c): `Some(startseite)`, wenn der Text in
    /// dieser Fassung eine Seite ist (`website::inhalte_laden` macht daraus eine `Seite`).
    #[serde(skip)]
    pub seite: Option<bool>,
}

fn ist_null(v: &i32) -> bool { *v == 0 }

/// Welche Fassung der Texte `veroeffentlichte_texte` liest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fassung {
    /// Die Website-Fassung (`website_revision`, `website_ort`), aus der eine Veröffentlichung entsteht.
    Website,
    /// Der Wunsch (aktuelle Revision, `ort`, Titelbild): was „Veröffentlichen“ übernähme. Für die
    /// Vorschau des Entwurfs (`website::vorschau`).
    Wunsch,
}

impl VeroeffentlichterText {
    /// Ist der Beitrag auf der Website passwortgeschützt?
    pub fn geschuetzt(&self) -> bool {
        self.schutz.is_some()
    }
}

/// Der Passwortschutz eines Beitrags (docs/TEXTE.md) und ob Listen der Website die
/// Kurzbeschreibung trotzdem zeigen. Bis 0.29 stand in `hash` der Argon2id-Hash des Passworts; ab
/// 1.0.0 nur, wie es um den Schutz steht (`schluessel`: der Schlüssel liegt im Schlüsselbund,
/// `neu_setzen`: das Passwort muss neu gesetzt werden; `statik::verschluesselung`). Ältere Stände
/// tragen noch den Hash; er geht nie an die Oberfläche und in keine Antwort.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeitragsSchutz {
    pub hash: String,
    #[serde(
        default,
        skip_serializing_if = "std::ops::Not::not",
        alias = "kurz_zeigen"
    )]
    pub kurz_zeigen: bool,
}

/// Medien aus den Blöcken (`daten.medien`, Galerien), die es gibt (in `vorhanden`), ohne Doppelte.
fn medien_aus(bloecke: &[Block], vorhanden: &[Uuid]) -> Vec<Uuid> {
    let mut medien: Vec<Uuid> = Vec::new();
    for (_, m) in bloecke::medien_der_bloecke(bloecke) {
        if vorhanden.contains(&m) && !medien.contains(&m) {
            medien.push(m);
        }
    }
    medien
}

/// Alle Texte mit `veroeffentlicht = true` in ihrer vorgemerkten Revision (`website_revision`
/// aus `text_revisionen`, nie der Arbeitsstand), neueste zuerst. Die Kategorien sind die dieser
/// Revision. Die Website übernimmt sie beim Veröffentlichen in die Veröffentlichung. Mit
/// [`Fassung::Wunsch`] stattdessen jeder Text, der auf die Website soll, in seiner aktuellen
/// Revision; ein Datum hat er dann spätestens jetzt.
///
/// `medien` nennt die Medien aus `daten.medien` der Blöcke, die es noch gibt und die nicht im
/// Papierkorb liegen, damit `medien::fuer_veroeffentlichung` für jede davon gelingt.
pub async fn veroeffentlichte_texte(z: &Status, fassung: Fassung) -> Ergebnis<Vec<VeroeffentlichterText>> {
    #[derive(sqlx::FromRow)]
    struct Zeile {
        id: Uuid,
        titel: String,
        slug: String,
        beschreibung: String,
        revision: i64,
        veroeffentlicht_am: Zeitpunkt,
        versatz_minuten: i32,
        bloecke: Json<Vec<Block>>,
        kategorien: Json<Vec<String>>,
        angaben: Json<Vec<Angabe>>,
        schutz_hash: Option<String>,
        kurz_zeigen: bool,
        vorschaubild: Option<Uuid>,
        gliederung: Option<String>,
        seite: Option<bool>,
    }
    // Die Kategorien der Revision stehen dort als JSON-Liste ihrer Kennungen (mit
    // Bindestrichen), in der Folge des Texts.
    // Der Versatz der Ortszeit gehört zu dem Zeitpunkt, den `datum` wählt; ein Datum von jetzt
    // (Vorschau eines Texts ohne Zeitpunkt) hat keinen.
    let (datum, versatz, bild, glied, ort, revision, bedingung) = match fassung {
        Fassung::Website => ("t.veroeffentlicht_am", "t.veroeffentlicht_versatz", "t.website_vorschaubild", "t.website_gliederung", "t.website_ort", "t.website_revision", "t.veroeffentlicht"),
        Fassung::Wunsch => (
            "COALESCE(t.veroeffentlicht_am, t.geplant_am, (SELECT jetzt FROM uhr))",
            "CASE WHEN t.veroeffentlicht_am IS NOT NULL THEN t.veroeffentlicht_versatz WHEN t.geplant_am IS NOT NULL THEN t.geplant_versatz ELSE 0 END",
            "t.vorschaubild", "t.gliederung", "t.ort", "t.revision", "t.ort <> 'hier'",
        ),
    };
    let zeilen: Vec<Zeile> = sqlx::query_as(crate::db::sql!(
        "SELECT t.id, r.titel, t.slug, r.beschreibung, r.revision, {datum} AS veroeffentlicht_am, r.bloecke, \
         (SELECT json_group_array(b.name ORDER BY x.key) FROM json_each(r.kategorien) x JOIN begriffe b ON b.id = unhex(x.value, '-')) AS kategorien, \
         r.angaben, t.website_schutz AS schutz_hash, t.website_kurz_zeigen AS kurz_zeigen, {bild} AS vorschaubild, {glied} AS gliederung, \
         CASE {ort} WHEN 'seite' THEN t.startseite END AS seite, {versatz} AS versatz_minuten \
         FROM texte t JOIN text_revisionen r ON r.text_id = t.id AND r.revision = {revision} \
         WHERE {bedingung} AND t.geloescht_am IS NULL ORDER BY 6 DESC, t.id"
    ))
    .fetch_all(&z.db)
    .await?;
    let verwiesen: Vec<Uuid> = zeilen
        .iter()
        .flat_map(|r| {
            bloecke::medien_der_bloecke(&r.bloecke)
                .into_iter()
                .map(|(_, m)| m)
                .chain(r.vorschaubild)
        })
        .collect();
    let vorhanden: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM medien WHERE id IN (SELECT unhex(value) FROM json_each($1)) AND NOT papierkorb",
    )
    .bind(crate::db::kennungen(&verwiesen))
    .fetch_all(&z.db)
    .await?;
    let mut aus = Vec::with_capacity(zeilen.len());
    for Zeile {
        id,
        titel,
        slug,
        beschreibung,
        revision,
        veroeffentlicht_am,
        versatz_minuten,
        bloecke,
        kategorien,
        angaben,
        schutz_hash,
        kurz_zeigen,
        vorschaubild,
        gliederung,
        seite,
    } in zeilen
    {
        let medien = medien_aus(&bloecke, &vorhanden);
        aus.push(VeroeffentlichterText {
            id,
            titel,
            slug,
            beschreibung,
            autor: String::new(),
            kategorien: kategorien.0,
            revision,
            veroeffentlicht_am,
            versatz_minuten,
            bloecke: serde_json::to_value(&bloecke.0)?,
            medien,
            vorschaubild: vorschaubild.filter(|m| vorhanden.contains(m)),
            angaben: angaben.0,
            schutz: schutz_hash.map(|hash| BeitragsSchutz { hash, kurz_zeigen }),
            gliederung,
            seite,
        });
    }
    Ok(aus)
}

/// Texte und Seiten eines Stands mit ihrer Revision (Seiten sind ab Etappe 2c Texte).
fn im_stand(s: &crate::website::stand::Stand) -> Vec<(Uuid, i64)> {
    s.texte.iter().map(|t| (t.id, t.revision)).chain(s.seiten.iter().map(|x| (x.id, x.revision))).collect()
}

/// Nach einer Veröffentlichung der Website (in ihrer Transaktion, `website::veroeffentlichung_erstellen`):
/// den Stand der Texte und Seiten auf der Website nachziehen (`website_online_revision`,
/// `website_erstmals_online`) und je betroffenem Text den Verlauf schreiben:
/// `website_veroeffentlicht` (neu oder andere Revision) bzw. `website_zurueckgezogen` (nicht mehr
/// enthalten). Gelöschte Texte haben keinen Verlauf mehr. Eine Seite aus einem Stand vor dem Umzug
/// (Etappe 2c) hat eine Revision, die es als Text nicht gibt; dann gilt die Website-Fassung.
pub(crate) async fn nach_veroeffentlichung(
    tx: &mut crate::db::Tx<'_>,
    alt: Option<&crate::website::stand::Stand>,
    neu_stand: &crate::website::stand::Stand,
    nummer: i32,
) -> Ergebnis<()> {
    let neu = im_stand(neu_stand);
    let ids: Vec<Uuid> = neu.iter().map(|t| t.0).collect();
    sqlx::query("UPDATE texte SET website_online_revision = NULL WHERE website_online_revision IS NOT NULL AND id NOT IN (SELECT unhex(value) FROM json_each($1))")
        .bind(crate::db::kennungen(&ids))
        .execute(&mut **tx)
        .await?;
    for &(id, revision) in &neu {
        // Ein geplanter Text ist erst online, wenn er erscheint; dann setzt der Bau den Zeitpunkt
        // (`website::geplant`).
        sqlx::query(crate::db::sql!("UPDATE texte SET website_online_revision = COALESCE((SELECT r.revision FROM text_revisionen r WHERE r.text_id = texte.id AND r.revision = $2), website_revision), \
            website_erstmals_online = COALESCE(website_erstmals_online, CASE WHEN veroeffentlicht_am <= {JETZT} THEN {JETZT} END) WHERE id = $1"))
            .bind(id)
            .bind(revision)
            .execute(&mut **tx)
            .await?;
    }
    let vorher = alt.map(im_stand).unwrap_or_default();
    for &(id, revision) in &neu {
        if vorher.contains(&(id, revision)) {
            continue;
        }
        let e = verlauf::Eintrag::neu(id, verlauf::Art::WebsiteVeroeffentlicht, Some(revision))
            .daten(json!({ "veroeffentlichung": nummer }));
        verlauf::eintragen(tx, &e).await?;
    }
    let weg: Vec<Uuid> = vorher
        .iter()
        .filter(|x| !ids.contains(&x.0))
        .map(|x| x.0)
        .collect();
    let noch_da: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM texte WHERE id IN (SELECT unhex(value) FROM json_each($1))")
        .bind(crate::db::kennungen(&weg))
        .fetch_all(&mut **tx)
        .await?;
    for id in noch_da {
        let rev = vorher.iter().find(|x| x.0 == id).map(|x| x.1);
        let e = verlauf::Eintrag::neu(id, verlauf::Art::WebsiteZurueckgezogen, rev)
            .daten(json!({ "veroeffentlichung": nummer }));
        verlauf::eintragen(tx, &e).await?;
    }
    Ok(())
}

/// Nach dem Wiederherstellen einer früheren Veröffentlichung (`website::wiederherstellen`, in
/// ihrer Transaktion): Die Website-Fassung jedes Texts folgt dem Stand, mit Ort, Revision, Titelbild,
/// Gliederung und Datum. Sonst nähme das nächste „Veröffentlichen“ ungefragt die spätere wieder mit. Der Wunsch
/// bleibt; was er anders will, wartet danach (`website_aenderung`). Texte, die der Stand nicht
/// enthält, verlassen die Website-Fassung wie beim Zurückziehen. Eine Seite aus einem Stand vor
/// dem Umzug (Etappe 2c) behält ihre Website-Fassung (ihre Revision gibt es als Text nicht).
pub(crate) async fn website_fassung_angleichen(tx: &mut crate::db::Tx<'_>, stand: &crate::website::stand::Stand) -> Ergebnis<()> {
    let ids: Vec<Uuid> = im_stand(stand).into_iter().map(|x| x.0).collect();
    sqlx::query(crate::db::sql!("UPDATE texte SET veroeffentlicht = 0, website_revision = NULL, website_vorschaubild = NULL, website_gliederung = NULL, website_ort = NULL, \
        veroeffentlicht_am = CASE WHEN veroeffentlicht_am > {JETZT} THEN NULL ELSE veroeffentlicht_am END \
        WHERE veroeffentlicht AND id NOT IN (SELECT unhex(value) FROM json_each($1))"))
        .bind(crate::db::kennungen(&ids))
        .execute(&mut **tx)
        .await?;
    for s in &stand.seiten {
        sqlx::query(crate::db::sql!("UPDATE texte SET veroeffentlicht = 1, website_ort = 'seite', website_vorschaubild = NULL, website_gliederung = $3, \
            website_revision = COALESCE((SELECT r.revision FROM text_revisionen r WHERE r.text_id = texte.id AND r.revision = $2), website_revision, revision), \
            veroeffentlicht_am = COALESCE(veroeffentlicht_am, {JETZT}) WHERE id = $1"))
            .bind(s.id)
            .bind(s.revision)
            .bind(&s.gliederung)
            .execute(&mut **tx)
            .await?;
    }
    for t in &stand.texte {
        sqlx::query("UPDATE texte SET veroeffentlicht = 1, website_ort = 'beitrag', website_revision = $2, website_vorschaubild = $3, veroeffentlicht_am = $4, website_gliederung = $5 WHERE id = $1")
            .bind(t.id)
            .bind(t.revision)
            .bind(t.vorschaubild)
            .bind(t.veroeffentlicht_am)
            .bind(&t.gliederung)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
