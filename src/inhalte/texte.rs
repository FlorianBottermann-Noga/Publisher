//! Texte: Titel, Beschreibung, Blöcke und Kategorien, mit Revision und unveränderlichen
//! Schnappschüssen.
//!
//! Jede Änderung trägt die Revision, die der Browser kennt. Weicht sie ab, wurde inzwischen
//! anderswo gespeichert (ein zweites Fenster): dann `konflikt`, nie stilles Überschreiben. Geprüft
//! wird in einer schreibenden Transaktion (`db::schreiben`), damit zwei gleichzeitige
//! Speicherungen nicht beide gewinnen. Jede neue Revision legt einen Schnappschuss ab; alle
//! bleiben, solange es den Text gibt.
//!
//! Block-Kennungen sind stabil. Fehlt einem Block die Kennung (neu eingefügt) oder kommt sie
//! doppelt vor (kopierter Block), vergibt der Server eine.
//!
//! Ein Text steht in der Sprache seiner Website; der Textkopf nennt sie (`sprache`), damit die
//! Oberfläche Felder richtig auszeichnet.

use super::bloecke::Angabe;
use super::taxonomie;
use crate::befehle::arg_opt;
use crate::db::{Tx, JETZT};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::SqliteConnection;
use std::collections::HashSet;
use uuid::Uuid;
use crate::zeit::Zeitpunkt;

/// Die Blockarten, die der Editor kennt. Die Liste ist geschlossen, damit ein Tippfehler nicht
/// unbemerkt einen Block erzeugt, den keine Ansicht darstellen kann.
pub const BLOCKARTEN: &[&str] = &[
    "absatz",
    "ueberschrift",
    "zitat",
    "liste",
    "bild_text",
    "tabelle",
    "schritte",
    "infokasten",
    "spalten",
    "abbildung",
    "umbruch",
    // ab 0.1.7 (`bloecke`)
    "galerie",
    "einbettung",
    "karten",
    "kennzahlen",
    "fragen",
    "zeitleiste",
    "checkliste",
    "trennlinie",
    // ab Etappe 2c (Seiten sind Texte; die Website zeichnet sie nur auf Seiten)
    "aufmacher",
    "aufruf",
    "textliste",
    "kontaktformular",
    // ab Etappe 3
    "abschnitt",
    // Website-Baukasten: Stimmen, Personen und Angebote (`bloecke`)
    "stimmen",
    "personen",
    "angebote",
];

pub const MAX_BLOECKE: usize = 5000;
/// Zeichen je Block. Großzügig: Ein Absatz eines Manuskripts kann lang sein, und Kürzen hieße
/// Text verlieren.
pub const MAX_BLOCKTEXT: usize = 50_000;
/// Bytes der strukturierten Daten eines Blocks (Tabelle, Spalten …) als JSON.
pub const MAX_BLOCKDATEN: usize = 200_000;
/// Bytes aller Blöcke als JSON.
pub const MAX_BLOECKE_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_TITEL: usize = 300;
pub const MAX_BESCHREIBUNG: usize = 2000;
const MAX_SLUG: usize = 80;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", from = "RohBlock")]
pub struct Block {
    #[serde(default)]
    pub id: String,
    pub art: String,
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daten: Option<Value>,
}

/// Ein Block, wie er gespeichert oder gesendet wurde. Ältere Arten kommen in der Form ab Etappe 3
/// an (`bloecke::neue_form`), aus der Datenbank wie aus einer Anfrage.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RohBlock {
    #[serde(default)]
    id: String,
    art: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    daten: Option<Value>,
}

impl From<RohBlock> for Block {
    fn from(r: RohBlock) -> Self {
        let (art, daten) = match super::bloecke::neue_form(&r.art, r.daten.as_ref()) {
            Some((art, daten)) => (art.to_string(), Some(daten)),
            None => (r.art, r.daten),
        };
        Block { id: r.id, art, text: r.text, daten }
    }
}

/// Was die Liste zeigt: alles außer den Blöcken.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextKopf {
    pub id: Uuid,
    pub titel: String,
    pub beschreibung: String,
    /// Das Blogbild des Arbeitsstands (Blog, Startseitenkacheln). Die Website zeigt es erst,
    /// wenn es mit dem Text vorgemerkt ist (`website_vorschaubild`).
    pub vorschaubild: Option<Uuid>,
    /// Das mit der Vormerkung festgehaltene Blogbild, das die nächste Veröffentlichung der
    /// Website zeigt; `null`, solange nichts vorgemerkt ist oder ohne Bild.
    pub website_vorschaubild: Option<Uuid>,
    /// Die Gliederung auf der Website (`text_gliederung_setzen`): `oben`, `links` oder `null`
    /// (keine). Wie das Titelbild sofort im Entwurf; die Website zeigt die Wahl, die mit dem Text
    /// veröffentlicht wurde (`website_gliederung`).
    pub gliederung: Option<String>,
    pub website_gliederung: Option<String>,
    pub kategorien: Vec<Uuid>,
    pub woerter: i64,
    pub revision: i64,
    pub erstellt: Zeitpunkt,
    pub geaendert: Zeitpunkt,
    pub veroeffentlicht: bool,
    pub veroeffentlicht_am: Option<Zeitpunkt>,
    pub slug: String,
    /// Die Sprache der Website (`website.sprache`), in der der Text steht.
    pub sprache: String,
    /// Der Stand auf der Website, siehe [`Textstatus`].
    pub status: Textstatus,
    /// Wo der Text erscheinen soll (ab Etappe 2c von docs/VEREINFACHUNG.md, `text_website_setzen`):
    /// `hier` (nur in der Werkstatt), `seite` (Seite der Website) oder `beitrag` (Beitrag im Blog).
    /// Die Website-Fassung (`veroeffentlicht`, `websiteOrt`, `status.websiteRevision`) setzt erst
    /// „Veröffentlichen“ darauf.
    pub ort: String,
    /// Die Seite ist die Startseite der Website (nur mit Ort `seite`; ihre Adresse ist dann `/`).
    pub startseite: bool,
    /// Wo die Website-Fassung steht: `seite`, `beitrag` oder `null` (nicht auf der Website).
    pub website_ort: Option<String>,
    /// „Erscheint am“, wie die Person es für den Text wünscht (nur für einen Text, der noch nie
    /// online war); gilt mit der nächsten Veröffentlichung.
    pub geplant_am: Option<Zeitpunkt>,
    /// Was „Veröffentlichen“ für den Text täte: `neu`, `revision` (neuere Revision oder neues
    /// Blogbild), `entfernen` oder `zeitpunkt` (anderes „Erscheint am“); `null`: nichts.
    pub website_aenderung: Option<&'static str>,
    /// Die Person hat die Änderung im Fenster „Veröffentlichen“ nicht angehakt; sie bleibt
    /// zurückgehalten, bis sie sie wieder anhakt.
    pub zurueckgehalten: bool,
    /// Passwortschutz auf der Website (`beitragsschutz`): `{kurzZeigen, neuSetzen}` oder `null`.
    /// Nie das Passwort oder sein Schlüssel; es lässt sich nur neu setzen.
    pub website_schutz: Option<WebsiteSchutz>,
}

/// Dass ein Text ein Passwort für die Website hat, und die Option dazu (für Oberfläche und Liste).
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WebsiteSchutz {
    pub kurz_zeigen: bool,
    /// Der Schutz stammt aus einer früheren Fassung (Argon2, ab 1.0.0 verschlüsselt): Das Passwort
    /// muss neu gesetzt werden, bis dahin wird nicht veröffentlicht. Nur genannt, wenn es so ist.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub neu_setzen: bool,
}

/// Der Stand eines Texts auf der Website (abgeleitet, docs/TEXTE.md).
/// `website`: `nicht_online`, `vorbereitet` (vorgemerkt, noch in keiner Veröffentlichung),
/// `geplant` (vorgemerkt mit „Erscheint am“ in der Zukunft, ab 1.0.0, `website::geplant`),
/// `online` (in der letzten Veröffentlichung), `zurueckgezogen` (war online, ist es nicht mehr).
/// `ausstehend` nennt bei `online` und `geplant` eine vorgemerkte Änderung, die erst mit der
/// nächsten Veröffentlichung der Website wirkt (`neue_revision`, `zurueckziehen`).
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Textstatus {
    pub website: &'static str,
    /// Die vorgemerkte (feste) Website-Revision; `null`, solange nichts vorgemerkt ist.
    pub website_revision: Option<i64>,
    /// Die Revision, die Besucher sehen: die der letzten Veröffentlichung, wenn er darin
    /// erschienen ist. Ein geplanter Text ist vor seinem Zeitpunkt nicht online, auch wenn die
    /// Veröffentlichung ihn schon enthält.
    pub online_revision: Option<i64>,
    pub ausstehend: Option<&'static str>,
    /// Nur bei `geplant`: wann er erscheint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erscheint_am: Option<Zeitpunkt>,
    /// Nur bei `geplant`: die Revision, die die letzte Veröffentlichung für ihn enthält. Fehlt
    /// sie, erscheint er erst, wenn die Website vorher noch veröffentlicht wird.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erscheint_revision: Option<i64>,
    /// Er war noch nie auf der Website: Nur dann gibt es „Erscheint am“. Ein Text, der schon
    /// erschienen ist, behält sein Datum (Feed, Archiv und Sitemap kennen es bereits).
    pub planbar: bool,
}

impl Textstatus {
    /// Aus dem Schalter, der vorgemerkten Revision, der letzten Veröffentlichung und dem
    /// Zeitpunkt (`veroeffentlicht_am`): Liegt er nach `jetzt` und war der Text nie online, ist er
    /// geplant. Ist er erreicht, gilt der Text als online, sobald die Veröffentlichung ihn
    /// enthält (die Hintergrundrunde baut dann neu).
    pub fn ableiten(
        vorgemerkt: bool,
        website_rev: Option<i64>,
        online_rev: Option<i64>,
        war_online: bool,
        am: Option<Zeitpunkt>,
        jetzt: Zeitpunkt,
    ) -> Textstatus {
        let erschienen = war_online || am.is_some_and(|a| a <= jetzt);
        let sichtbar = online_rev.filter(|_| erschienen);
        let geplant = vorgemerkt && !war_online && am.is_some_and(|a| a > jetzt);
        let (website, ausstehend) = match sichtbar {
            _ if geplant => ("geplant", online_rev.filter(|o| website_rev.is_some_and(|w| w != *o)).map(|_| "neue_revision")),
            Some(_) if !vorgemerkt => ("online", Some("zurueckziehen")),
            Some(o) if website_rev.is_some_and(|w| w != o) => ("online", Some("neue_revision")),
            Some(_) => ("online", None),
            None if vorgemerkt => ("vorbereitet", None),
            None if war_online => ("zurueckgezogen", None),
            None => ("nicht_online", None),
        };
        Textstatus {
            website,
            website_revision: website_rev.filter(|_| vorgemerkt),
            online_revision: sichtbar,
            ausstehend,
            erscheint_am: am.filter(|_| geplant),
            erscheint_revision: online_rev.filter(|_| geplant),
            planbar: !war_online && sichtbar.is_none(),
        }
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Text {
    #[serde(flatten)]
    pub kopf: TextKopf,
    pub bloecke: Vec<Block>,
    /// Angaben („Auftraggeber“, „Ort“).
    pub angaben: Vec<Angabe>,
}

/// Ein Eintrag der Versionsliste.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Version {
    pub revision: i64,
    pub gespeichert: Zeitpunkt,
    pub woerter: i64,
    pub titel: String,
}

/// Was die Oberfläche zum Anlegen oder Speichern schickt; `None` heißt unverändert.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Textaenderung {
    pub titel: Option<String>,
    pub beschreibung: Option<String>,
    pub kategorien: Option<Vec<String>>,
    pub bloecke: Option<Vec<Block>>,
    pub angaben: Option<Vec<Angabe>>,
}

impl Textaenderung {
    pub fn aus(a: &Value) -> Ergebnis<Textaenderung> {
        Ok(Textaenderung {
            titel: arg_opt(a, "titel")?,
            beschreibung: arg_opt(a, "beschreibung")?,
            kategorien: arg_opt(a, "kategorien")?,
            bloecke: arg_opt(a, "bloecke")?,
            angaben: arg_opt(a, "angaben")?,
        })
    }
}

/// Der fachliche Inhalt eines Texts, wie er gespeichert und verglichen wird.
#[derive(Clone, Debug, PartialEq)]
struct Stand {
    titel: String,
    beschreibung: String,
    kategorien: Vec<Uuid>,
    bloecke: Vec<Block>,
    angaben: Vec<Angabe>,
}

impl Stand {
    fn aus(t: &Text) -> Stand {
        Stand {
            titel: t.kopf.titel.clone(),
            beschreibung: t.kopf.beschreibung.clone(),
            kategorien: t.kopf.kategorien.clone(),
            bloecke: t.bloecke.clone(),
            angaben: t.angaben.clone(),
        }
    }
}

pub fn nicht_gefunden() -> Fehler {
    Fehler::nicht_gefunden("Diesen Text gibt es nicht (mehr).")
}

/// Der Konflikt nennt nur Kennung, Revision und Zeit des anderen Stands; den vollständigen Stand
/// liest die Oberfläche mit `text_lesen`.
pub(super) fn konflikt(aktuell: &TextKopf) -> Fehler {
    Fehler::konflikt("Der Text wurde inzwischen an anderer Stelle geändert.").mit_details(
        json!({ "id": aktuell.id, "revision": aktuell.revision, "geaendert": aktuell.geaendert }),
    )
}

/// Zählt Wörter: Folgen ohne Leerraum, die mindestens einen Buchstaben oder eine Ziffer enthalten
/// (ein alleinstehender Gedankenstrich zählt nicht).
pub fn woerter_zaehlen(bloecke: &[Block]) -> i64 {
    let zaehlen = |s: &str| {
        s.split_whitespace()
            .filter(|w| w.chars().any(char::is_alphanumeric))
            .count() as i64
    };
    bloecke
        .iter()
        .map(|b| {
            let mut n = zaehlen(&b.text);
            if let Some(d) = &b.daten {
                if b.art == "galerie" {
                    for bild in d
                        .get("bilder")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                    {
                        n += zaehlen(
                            bild.get("unterschrift")
                                .and_then(Value::as_str)
                                .unwrap_or(""),
                        );
                        for blase in bild
                            .get("blasen")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                        {
                            n += zaehlen(blase.get("text").and_then(Value::as_str).unwrap_or(""));
                        }
                    }
                } else if matches!(b.art.as_str(), "stimmen" | "personen" | "angebote") {
                    // Nur, was die Website als Text zeigt (ohne Bilder, Ziele, Alternativtexte).
                    for t in super::klartext::baukasten_zeilen(&b.art, d) {
                        n += zaehlen(&t.text);
                    }
                } else if matches!(
                    b.art.as_str(),
                    "karten" | "kennzahlen" | "fragen" | "zeitleiste"
                ) {
                    for e in d
                        .get("eintraege")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                    {
                        for v in e
                            .as_object()
                            .into_iter()
                            .flat_map(|e| e.values())
                            .filter_map(Value::as_str)
                        {
                            n += zaehlen(v);
                        }
                    }
                }
            }
            n
        })
        .sum()
}

fn titel_pruefen(t: &str) -> Ergebnis<String> {
    let t = super::eingabe::text_bereinigen(t);
    let t = t.trim();
    if t.is_empty() {
        return Err(Fehler::ungueltig("Ein Text braucht einen Titel."));
    }
    if t.chars().count() > MAX_TITEL {
        return Err(Fehler::zu_gross(format!(
            "Der Titel ist länger als {MAX_TITEL} Zeichen."
        )));
    }
    Ok(t.to_string())
}

pub(super) fn beschreibung_pruefen(t: &str) -> Ergebnis<String> {
    let t = super::eingabe::text_bereinigen(t);
    let t = t.trim();
    if t.chars().count() > MAX_BESCHREIBUNG {
        return Err(Fehler::zu_gross(format!(
            "Die Beschreibung ist länger als {MAX_BESCHREIBUNG} Zeichen."
        )));
    }
    Ok(t.to_string())
}

fn kennung_gueltig(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn neue_blockkennung() -> String {
    format!("b-{}", &Uuid::new_v4().simple().to_string()[..12])
}

fn gekuerzt(s: &str, n: usize) -> String {
    let mut aus: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        aus.push('…');
    }
    aus
}

/// Prüft Art und Größe und sorgt für eindeutige, gültige Kennungen. Leere Blockdaten (`{}`)
/// zählen wie keine, damit ein unverändertes Speichern keine Revision erzeugt, nur weil die
/// Oberfläche `daten: {}` mitschickt.
pub fn bloecke_pruefen(roh: Vec<Block>) -> Ergebnis<Vec<Block>> {
    if roh.len() > MAX_BLOECKE {
        return Err(Fehler::zu_gross(format!(
            "Ein Text hat höchstens {MAX_BLOECKE} Blöcke."
        )));
    }
    let mut gesehen = HashSet::new();
    let mut aus = Vec::with_capacity(roh.len());
    for mut b in roh {
        if !BLOCKARTEN.contains(&b.art.as_str()) {
            return Err(Fehler::ungueltig(format!(
                "Die Blockart „{}“ gibt es nicht.",
                gekuerzt(&b.art, 40)
            )));
        }
        if b.text.chars().count() > MAX_BLOCKTEXT {
            return Err(Fehler::zu_gross(format!(
                "Ein Block hat höchstens {MAX_BLOCKTEXT} Zeichen."
            )));
        }
        // Was XML nicht erlaubt, gehört nicht in den Text (der Feed bringt ihn als XML).
        b.text = super::eingabe::text_bereinigen(&b.text);
        if let Some(d) = b.daten.as_mut() {
            super::eingabe::json_bereinigen(d);
        }
        // Zeilenenden als LF; die Formatbereiche wandern mit, damit Speichern und Darstellen
        // dieselben Stellen meinen.
        super::inline::zeilenenden(
            &mut b.text,
            match b.daten.as_mut() {
                Some(Value::Object(o)) => Some(o),
                _ => None,
            },
        );
        if let Some(Value::Object(o)) = b.daten.as_mut() {
            let kennung: String = b.id.chars().take(64).collect();
            super::bloecke::daten_pruefen(&kennung, &b.art, o)?;
            if b.art == crate::website::kontaktformular::ART {
                crate::website::kontaktformular::daten_pruefen(&kennung, o)?;
            }
            super::inline::pruefen(&b.art, &b.text, o)?;
        }
        match &b.daten {
            None | Some(Value::Null) => b.daten = None,
            Some(Value::Object(o)) if o.is_empty() => b.daten = None,
            Some(Value::Object(o)) => {
                if serde_json::to_string(o)?.len() > MAX_BLOCKDATEN {
                    return Err(Fehler::zu_gross("Die Daten eines Blocks sind zu groß."));
                }
                match o.get("medien") {
                    None | Some(Value::Null) => {}
                    Some(Value::String(s)) if Uuid::parse_str(s).is_ok() => {}
                    Some(_) => {
                        return Err(Fehler::ungueltig(
                            "Ein Block verweist auf ein Medium mit ungültiger Kennung.",
                        ))
                    }
                }
            }
            Some(_) => return Err(Fehler::ungueltig("Die Daten eines Blocks sind ein Objekt.")),
        }
        b.id = b.id.trim().to_string();
        if !kennung_gueltig(&b.id) || gesehen.contains(&b.id) {
            b.id = neue_blockkennung();
        }
        gesehen.insert(b.id.clone());
        aus.push(b);
    }
    if serde_json::to_string(&aus)?.len() > MAX_BLOECKE_BYTES {
        return Err(Fehler::zu_gross(
            "Der Text ist zu groß, um ihn als Ganzes zu speichern.",
        ));
    }
    Ok(aus)
}

/// Medienverweise in `neu`, die `alt` noch nicht hatte (alle Schlüssel, die die Website liest).
/// Nur sie prüft das Speichern auf „nur Bilder“: Ein Text aus einer früheren Fassung bleibt so
/// bearbeitbar; veröffentlicht wird ein Nicht-Bild trotzdem nie.
pub(super) fn neue_medien(neu: &[Block], alt: &[Block]) -> Vec<Uuid> {
    let ids = |b: &[Block]| {
        b.iter()
            .filter_map(|x| x.daten.as_ref())
            .flat_map(crate::website::stand::medien_kennungen)
            .collect::<Vec<Uuid>>()
    };
    let vorher = ids(alt);
    let mut v: Vec<Uuid> = ids(neu)
        .into_iter()
        .filter(|i| !vorher.contains(i))
        .collect();
    v.sort();
    v.dedup();
    v
}

// ------------------------------------------------------------ Slug

/// Ein Slug aus dem Titel: klein, Umlaute und gängige Akzente umschrieben, sonst nur `a-z0-9`
/// und einzelne Bindestriche.
pub fn slug_aus(titel: &str) -> String {
    let mut s = String::new();
    for c in titel.chars().flat_map(char::to_lowercase) {
        let ersatz: &str = match c {
            'ä' | 'æ' => "ae",
            'ö' | 'ø' | 'œ' => "oe",
            'ü' => "ue",
            'ß' => "ss",
            'à' | 'á' | 'â' | 'ã' | 'å' | 'ā' | 'ą' => "a",
            'ç' | 'ć' | 'č' => "c",
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => "e",
            'ì' | 'í' | 'î' | 'ï' | 'ī' => "i",
            'ñ' | 'ń' | 'ň' => "n",
            'ò' | 'ó' | 'ô' | 'õ' | 'ō' => "o",
            'ù' | 'ú' | 'û' | 'ū' | 'ů' => "u",
            'ý' | 'ÿ' => "y",
            'ś' | 'š' => "s",
            'ź' | 'ż' | 'ž' => "z",
            'ł' => "l",
            'ř' => "r",
            'đ' | 'ď' => "d",
            'ť' => "t",
            c if c.is_ascii_alphanumeric() => {
                s.push(c);
                continue;
            }
            _ => "-",
        };
        s.push_str(ersatz);
    }
    let mut aus = String::new();
    for teil in s.split('-').filter(|t| !t.is_empty()) {
        if aus.len() + teil.len() + 1 > MAX_SLUG && !aus.is_empty() {
            break;
        }
        if !aus.is_empty() {
            aus.push('-');
        }
        aus.push_str(&teil[..teil.len().min(MAX_SLUG)]);
    }
    if aus.is_empty() {
        "text".into()
    } else {
        aus
    }
}

/// Vergibt einen freien Slug (mit `-2`, `-3` …). Aufgerufen in einer schreibenden Transaktion:
/// Deren Sperre hält bis zum Ende, damit zwei gleichzeitig angelegte Texte gleichen Titels nicht
/// denselben Slug ziehen.
async fn slug_vergeben(
    c: &mut SqliteConnection,
    titel: &str,
    ausser: Option<Uuid>,
) -> Ergebnis<String> {
    adresse_vergeben(c, &slug_aus(titel), ausser, false).await
}

/// Eine freie Adresse aus `basis`, sonst mit Zähler (`basis-2` …). Seiten (`seite`) und alle
/// anderen Texte haben getrennte Adressräume (`/<slug>/` und `/beitraege/<slug>/`); eine Seite
/// nimmt keine Adresse, die Publisher selbst braucht (`website::RESERVIERT`).
async fn adresse_vergeben(c: &mut SqliteConnection, basis: &str, ausser: Option<Uuid>, seite: bool) -> Ergebnis<String> {
    let mut belegt: Vec<String> = sqlx::query_scalar("SELECT slug FROM texte WHERE (slug = $1 OR slug LIKE $2) AND ($3 IS NULL OR id <> $3) AND (ort = 'seite') = $4")
        .bind(basis)
        .bind(format!("{basis}-%"))
        .bind(ausser)
        .bind(seite)
        .fetch_all(&mut *c)
        .await?;
    if seite {
        belegt.extend(crate::website::RESERVIERT.iter().map(|s| s.to_string()));
    }
    if !belegt.iter().any(|b| b == basis) {
        return Ok(basis.to_string());
    }
    let mut n = 2;
    loop {
        let s = format!("{basis}-{n}");
        if !belegt.contains(&s) {
            return Ok(s);
        }
        n += 1;
    }
}

// ------------------------------------------------------------ Lesen

/// Die Spalten des Textkopfs (Tabelle `texte` als `t`). Die Kategorien als JSON-Liste ihrer
/// Kennungen in der Folge des Texts, die Sprache die der Website.
pub(super) const KOPF: &str = "SELECT t.id, t.titel, t.beschreibung, t.vorschaubild, t.website_vorschaubild, t.gliederung, t.website_gliederung, t.woerter, t.revision, \
    t.erstellt, t.geaendert, t.veroeffentlicht, t.veroeffentlicht_am, t.slug, (SELECT w.sprache FROM website w WHERE w.id = 1) AS sprache, \
    t.website_revision, t.website_online_revision, t.website_erstmals_online IS NOT NULL AS war_online, \
    t.ort, t.startseite, t.website_ort, t.geplant_am, t.zurueckgehalten, \
    t.website_schutz IS NOT NULL AS website_schutz, coalesce(t.website_schutz = 'neu_setzen', 0) AS website_schutz_neu, t.website_kurz_zeigen, \
    (SELECT json_group_array(lower(hex(z.begriff_id)) ORDER BY z.folge) FROM text_begriffe z WHERE z.text_id = t.id) AS kategorien";

#[derive(sqlx::FromRow, Clone, Debug)]
struct Zeile {
    vorschaubild: Option<Uuid>,
    website_vorschaubild: Option<Uuid>,
    gliederung: Option<String>,
    website_gliederung: Option<String>,
    id: Uuid,
    titel: String,
    beschreibung: String,
    woerter: i64,
    revision: i64,
    erstellt: Zeitpunkt,
    geaendert: Zeitpunkt,
    veroeffentlicht: bool,
    veroeffentlicht_am: Option<Zeitpunkt>,
    slug: String,
    sprache: String,
    kategorien: Json<Vec<Uuid>>,
    website_revision: Option<i64>,
    website_online_revision: Option<i64>,
    war_online: bool,
    website_schutz: bool,
    website_schutz_neu: bool,
    website_kurz_zeigen: bool,
    ort: String,
    startseite: bool,
    website_ort: Option<String>,
    geplant_am: Option<Zeitpunkt>,
    zurueckgehalten: bool,
}

#[derive(sqlx::FromRow)]
struct VollZeile {
    #[sqlx(flatten)]
    kopf: Zeile,
    bloecke: Json<Vec<Block>>,
    angaben: Json<Vec<Angabe>>,
}

impl Zeile {
    fn kopf(self) -> TextKopf {
        let jetzt = Zeitpunkt::jetzt();
        let status = Textstatus::ableiten(
            self.veroeffentlicht,
            self.website_revision,
            self.website_online_revision,
            self.war_online,
            self.veroeffentlicht_am,
            jetzt,
        );
        let website_aenderung = website_aenderung(&self, &status, jetzt);
        TextKopf {
            id: self.id,
            titel: self.titel,
            beschreibung: self.beschreibung,
            vorschaubild: self.vorschaubild,
            website_vorschaubild: self.website_vorschaubild.filter(|_| self.veroeffentlicht),
            gliederung: self.gliederung,
            website_gliederung: self.website_gliederung.filter(|_| self.veroeffentlicht),
            kategorien: self.kategorien.0,
            woerter: self.woerter,
            revision: self.revision,
            erstellt: self.erstellt,
            geaendert: self.geaendert,
            veroeffentlicht: self.veroeffentlicht,
            veroeffentlicht_am: self.veroeffentlicht_am,
            slug: self.slug,
            sprache: self.sprache,
            status,
            website_schutz: self.website_schutz.then_some(WebsiteSchutz {
                kurz_zeigen: self.website_kurz_zeigen,
                neu_setzen: self.website_schutz_neu,
            }),
            ort: self.ort,
            startseite: self.startseite,
            website_ort: self.website_ort.filter(|_| self.veroeffentlicht),
            geplant_am: self.geplant_am,
            website_aenderung,
            zurueckgehalten: self.zurueckgehalten,
        }
    }
}

/// Was „Veröffentlichen“ für einen Text täte: der Wunsch (`ort`, `geplant_am`, die gespeicherte
/// Revision, Titelbild und Gliederung) gegen die Website-Fassung. Ein „Erscheint am“, das schon vorbei
/// ist, heißt „sofort“; `ort`: Der Text wechselt zwischen Seite und Beitrag.
fn website_aenderung(z: &Zeile, status: &Textstatus, jetzt: Zeitpunkt) -> Option<&'static str> {
    match (z.ort != "hier", z.veroeffentlicht) {
        (false, false) => None,
        (true, false) => Some("neu"),
        (false, true) => Some("entfernen"),
        (true, true) if z.website_ort.as_deref() != Some(z.ort.as_str()) => Some("ort"),
        (true, true) if z.website_revision != Some(z.revision) || z.website_vorschaubild != z.vorschaubild || z.website_gliederung != z.gliederung => Some("revision"),
        (true, true) if status.planbar && z.geplant_am.filter(|a| *a > jetzt) != status.erscheint_am => Some("zeitpunkt"),
        (true, true) => None,
    }
}

/// Der Kopf nach einer Änderung.
pub(super) async fn kopf_nach_aenderung(c: &mut SqliteConnection, id: Uuid) -> Ergebnis<TextKopf> {
    let z: Zeile = sqlx::query_as(crate::db::sql!("{KOPF} FROM texte t WHERE t.id = $1"))
        .bind(id)
        .fetch_one(&mut *c)
        .await?;
    Ok(z.kopf())
}

/// Der Text, wenn es ihn gibt. Ein Text im Papierkorb gibt es für alle Befehle außer denen des
/// Papierkorbs nicht: Lesen, Bearbeiten und Veröffentlichen gehen erst wieder nach dem
/// Wiederherstellen.
async fn voll(c: &mut SqliteConnection, id: Uuid) -> Ergebnis<Option<Text>> {
    let z: Option<VollZeile> = sqlx::query_as(crate::db::sql!(
        "{KOPF}, t.bloecke, t.angaben FROM texte t WHERE t.id = $1 AND t.geloescht_am IS NULL"
    ))
    .bind(id)
    .fetch_optional(&mut *c)
    .await?;
    Ok(z.map(|z| Text {
        kopf: z.kopf.kopf(),
        bloecke: z.bloecke.0,
        angaben: z.angaben.0,
    }))
}

pub(super) async fn voll_erwartet(c: &mut SqliteConnection, id: Uuid) -> Ergebnis<Text> {
    match voll(c, id).await? {
        Some(t) => Ok(t),
        None => Err(fehlt(c, id).await?),
    }
}

/// 404 für einen Text, den es nicht gibt. Liegt er im Papierkorb, sagt der Fehler das
/// (`details.papierkorb`), damit ein alter Link nicht ins Leere führt.
pub(super) async fn fehlt(c: &mut SqliteConnection, id: Uuid) -> Ergebnis<Fehler> {
    let im_korb: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1 AND geloescht_am IS NOT NULL)",
    )
    .bind(id)
    .fetch_one(&mut *c)
    .await?;
    Ok(if im_korb {
        Fehler::nicht_gefunden(
            "Dieser Text liegt im Papierkorb. Stelle ihn dort wieder her, um ihn zu öffnen.",
        )
        .mit_details(json!({ "papierkorb": true, "id": id }))
    } else {
        nicht_gefunden()
    })
}

/// Der Text in einer schreibenden Transaktion (`db::schreiben`): Ihre Sperre hält bis zum Ende,
/// niemand ändert ihn dazwischen.
pub(super) async fn sperren(tx: &mut Tx<'_>, id: Uuid) -> Ergebnis<Option<Text>> {
    voll(tx, id).await
}

/// Alle Texte, ohne Blöcke, zuletzt geänderte zuerst. Bei ausgeschalteter Website-Funktion ohne die
/// Seiten der Website (ab 1.0.0; sie gehören zur Website, nicht zur Schreibwerkstatt); ebenso
/// [`zuletzt`].
pub async fn liste(z: &Status) -> Ergebnis<Vec<TextKopf>> {
    let zeilen: Vec<Zeile> = sqlx::query_as(crate::db::sql!("{KOPF} FROM texte t WHERE t.geloescht_am IS NULL AND ($1 OR t.ort <> 'seite') ORDER BY t.geaendert DESC, t.id"))
        .bind(z.website_an())
        .fetch_all(&z.db)
        .await?;
    Ok(zeilen.into_iter().map(Zeile::kopf).collect())
}

/// Höchstens so viele Texte liefert `texte_zuletzt` (je Teil: neueste und `dazu`).
pub const MAX_ZULETZT: usize = 20;

#[derive(sqlx::FromRow)]
struct ZuletztZeile {
    id: Uuid,
    titel: String,
    geaendert: Zeitpunkt,
    kategorien: Json<Vec<Uuid>>,
}

/// Die zuletzt bearbeiteten Texte für die Seitenleiste: je Text nur Kennung, Titel, letzte
/// Bearbeitung und Kategorien, die neuesten `anzahl` (1 bis 20) und dazu die Texte aus `dazu`,
/// soweit es sie gibt (etwa ein direkt geöffneter älterer Text), neueste zuerst. Ohne die teuren
/// Kopfspalten und mit Grenze in der Datenbank, weil die Oberfläche das je Fenster alle 30
/// Sekunden fragt.
pub async fn zuletzt(z: &Status, anzahl: usize, dazu: &[Uuid]) -> Ergebnis<Vec<Value>> {
    let sql = "SELECT t.id, t.titel, t.geaendert, \
         (SELECT json_group_array(lower(hex(z.begriff_id)) ORDER BY z.folge) FROM text_begriffe z WHERE z.text_id = t.id) AS kategorien \
         FROM texte t WHERE t.geloescht_am IS NULL AND ($3 OR t.ort <> 'seite') AND ($2 IS NULL OR t.id IN (SELECT unhex(value) FROM json_each($2))) ORDER BY t.geaendert DESC, t.id LIMIT $1";
    let mut zeilen: Vec<ZuletztZeile> = sqlx::query_as(sql)
        .bind(anzahl as i64)
        .bind(None::<String>)
        .bind(z.website_an())
        .fetch_all(&z.db)
        .await?;
    if !dazu.is_empty() {
        let weitere: Vec<ZuletztZeile> = sqlx::query_as(sql)
            .bind(dazu.len() as i64)
            .bind(crate::db::kennungen(dazu))
            .bind(z.website_an())
            .fetch_all(&z.db)
            .await?;
        for x in weitere {
            if !zeilen.iter().any(|y| y.id == x.id) {
                zeilen.push(x);
            }
        }
        zeilen.sort_by(|a, b| b.geaendert.cmp(&a.geaendert).then(a.id.cmp(&b.id)));
    }
    Ok(zeilen.into_iter().map(|x| json!({ "id": x.id, "titel": x.titel, "geaendert": x.geaendert, "kategorien": x.kategorien.0 })).collect())
}

/// Ein Text mit Blöcken; 404, wenn es ihn nicht gibt.
pub async fn lesen(z: &Status, id: Uuid) -> Ergebnis<Text> {
    let mut c = z.db.acquire().await?;
    voll_erwartet(&mut c, id).await
}

// ------------------------------------------------------------ Schreiben

/// Schreibt einen Stand als die angegebene Revision: Text, Zuordnungen, Schnappschuss und
/// Verlauf in derselben Transaktion. `neu` ist beim Anlegen die Sprache des Originals. Solange der
/// Text nie veröffentlicht war, folgt der Slug dem Titel.
async fn ablegen(
    tx: &mut Tx<'_>,
    id: Uuid,
    s: &Stand,
    revision: i64,
    angelegt: bool,
    slug_folgt: bool,
) -> Ergebnis<()> {
    let woerter = woerter_zaehlen(&s.bloecke);
    let bloecke = Json(&s.bloecke);
    match angelegt {
        true => {
            let slug = slug_vergeben(tx, &s.titel, None).await?;
            sqlx::query("INSERT INTO texte (id, titel, beschreibung, bloecke, woerter, revision, slug, angaben) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)")
                .bind(id)
                .bind(&s.titel)
                .bind(&s.beschreibung)
                .bind(bloecke)
                .bind(woerter)
                .bind(revision)
                .bind(slug)
                .bind(Json(&s.angaben))
                .execute(&mut **tx)
                .await?;
        }
        false => {
            let slug = if slug_folgt {
                Some(slug_vergeben(tx, &s.titel, Some(id)).await?)
            } else {
                None
            };
            sqlx::query(crate::db::sql!("UPDATE texte SET titel = $2, beschreibung = $3, bloecke = $4, woerter = $5, revision = $6, geaendert = {JETZT}, slug = COALESCE($7, slug), angaben = $8 WHERE id = $1"))
                .bind(id)
                .bind(&s.titel)
                .bind(&s.beschreibung)
                .bind(bloecke)
                .bind(woerter)
                .bind(revision)
                .bind(slug)
                .bind(Json(&s.angaben))
                .execute(&mut **tx)
                .await?;
        }
    }
    sqlx::query("DELETE FROM text_begriffe WHERE text_id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    for (folge, begriff) in s.kategorien.iter().enumerate() {
        sqlx::query("INSERT INTO text_begriffe (text_id, begriff_id, folge) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(*begriff)
            .bind(folge as i64 + 1)
            .execute(&mut **tx)
            .await?;
    }
    sqlx::query("INSERT INTO text_revisionen (text_id, revision, titel, beschreibung, bloecke, kategorien, woerter, angaben) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)")
        .bind(id)
        .bind(revision)
        .bind(&s.titel)
        .bind(&s.beschreibung)
        .bind(bloecke)
        .bind(Json(&s.kategorien))
        .bind(woerter)
        .bind(Json(&s.angaben))
        .execute(&mut **tx)
        .await?;
    if angelegt {
        super::verlauf::eintragen(
            tx,
            &super::verlauf::Eintrag::neu(id, super::verlauf::Art::Angelegt, Some(revision)),
        )
        .await
    } else {
        super::verlauf::bearbeitet(tx, id, revision).await
    }
}

/// Legt einen Text mit Revision 1 an.
pub async fn anlegen(z: &Status, a: Textaenderung) -> Ergebnis<Text> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let s = Stand {
        titel: titel_pruefen(a.titel.as_deref().unwrap_or(""))?,
        beschreibung: beschreibung_pruefen(a.beschreibung.as_deref().unwrap_or(""))?,
        kategorien: taxonomie::pruefen(&mut tx, a.kategorien.as_deref().unwrap_or(&[])).await?,
        angaben: super::bloecke::angaben_pruefen(a.angaben.as_deref().unwrap_or(&[]))?,
        bloecke: bloecke_pruefen(a.bloecke.unwrap_or_default())?,
    };
    let id = Uuid::new_v4();
    // Erst das Vorhandensein, dann die Art: Die Meldung „kein Bild“ nennt den Namen der Datei.
    crate::medien::verwenden_pruefen(&mut tx, &neue_medien(&s.bloecke, &[])).await?;
    crate::medien::nur_bilder(&mut tx, &neue_medien(&s.bloecke, &[])).await?;
    ablegen(&mut tx, id, &s, 1, true, false).await?;
    let t = voll_erwartet(&mut tx, id).await?;
    tx.commit().await?;
    Ok(t)
}

/// Legt eine Seite der Website an, gleich in der Website-Fassung (die ersten Seiten einer neuen
/// Website, `website::grundeinstellungen`), in der schreibenden Transaktion des Aufrufers.
/// `adresse` ist der gewünschte Slug; ist er belegt, kommt ein Zähler dazu.
pub async fn seite_anlegen(tx: &mut Tx<'_>, titel: &str, beschreibung: &str, bloecke: Value, adresse: &str, startseite: bool) -> Ergebnis<Uuid> {
    let s = Stand {
        titel: titel_pruefen(titel)?,
        beschreibung: beschreibung_pruefen(beschreibung)?,
        kategorien: Vec::new(),
        angaben: Vec::new(),
        bloecke: bloecke_pruefen(serde_json::from_value(bloecke)?)?,
    };
    let id = Uuid::new_v4();
    ablegen(tx, id, &s, 1, true, false).await?;
    let slug = adresse_vergeben(tx, adresse, Some(id), true).await?;
    sqlx::query(crate::db::sql!("UPDATE texte SET ort = 'seite', website_ort = 'seite', slug = $2, startseite = $3, veroeffentlicht = 1, website_revision = 1, veroeffentlicht_am = {JETZT} WHERE id = $1"))
        .bind(id)
        .bind(slug)
        .bind(startseite)
        .execute(&mut **tx)
        .await?;
    Ok(id)
}

/// Legt eine Seite der Website nur als Entwurf an: Auf die Website kommt sie mit der nächsten
/// Veröffentlichung, wie eine Seite, die jemand von Hand anlegt. Sonst wie [`seite_anlegen`].
pub async fn seite_entwerfen(tx: &mut Tx<'_>, titel: &str, beschreibung: &str, bloecke: Value, adresse: &str) -> Ergebnis<Uuid> {
    let s = Stand {
        titel: titel_pruefen(titel)?,
        beschreibung: beschreibung_pruefen(beschreibung)?,
        kategorien: Vec::new(),
        angaben: Vec::new(),
        bloecke: bloecke_pruefen(serde_json::from_value(bloecke)?)?,
    };
    let id = Uuid::new_v4();
    ablegen(tx, id, &s, 1, true, false).await?;
    let slug = adresse_vergeben(tx, adresse, Some(id), true).await?;
    sqlx::query("UPDATE texte SET ort = 'seite', slug = $2 WHERE id = $1").bind(id).bind(slug).execute(&mut **tx).await?;
    Ok(id)
}

/// Ersetzt Kurzbeschreibung und Inhalt eines Texts, als neue Revision über der jetzigen.
pub async fn inhalt_ersetzen(tx: &mut Tx<'_>, id: Uuid, beschreibung: &str, bloecke: Value) -> Ergebnis<()> {
    let alt = sperren(tx, id).await?.ok_or_else(nicht_gefunden)?;
    let a = Textaenderung { beschreibung: Some(beschreibung.to_string()), bloecke: Some(serde_json::from_value(bloecke)?), ..Default::default() };
    speichern_in(tx, id, alt.kopf.revision, &a).await?;
    Ok(())
}

/// Hat die Website eine Startseite (außerhalb des Papierkorbs)?
async fn startseite_da(c: &mut SqliteConnection) -> Ergebnis<bool> {
    Ok(sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE startseite AND geloescht_am IS NULL)").fetch_one(&mut *c).await?)
}

/// Eine Seite, die aus dem Papierkorb kommt, wird Startseite, wenn sie die einzige Seite der Website
/// ist. Gibt es andere, entscheidet die Person.
pub(super) async fn startseite_zurueck(tx: &mut Tx<'_>, id: Uuid) -> Ergebnis<()> {
    if startseite_da(tx).await? { return Ok(()); }
    sqlx::query(
        "UPDATE texte SET startseite = 1 WHERE id = $1 AND ort = 'seite' AND geloescht_am IS NULL \
         AND NOT EXISTS (SELECT 1 FROM texte a WHERE a.ort = 'seite' AND a.geloescht_am IS NULL AND a.id <> $1)",
    )
    .bind(id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Speichert mit erwarteter Revision. Ein Stand, der dem gespeicherten gleicht, erzeugt keine
/// neue Revision und keinen Konflikt: So bleibt die Wiederholung eines Speicherns, dessen
/// Bestätigung verloren ging, folgenlos, und das automatische Speichern füllt die Versionsliste
/// nicht mit Doppeln.
pub async fn speichern(z: &Status, id: Uuid, revision: i64, a: &Textaenderung) -> Ergebnis<Text> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let t = speichern_in(&mut tx, id, revision, a).await?;
    tx.commit().await?;
    Ok(t)
}

/// Der Speicherdienst: prüft Eingaben, neue Medien und die erwartete Revision und legt genau
/// eine neue Revision ab (oder keine, wenn sich nichts ändert).
async fn speichern_in(tx: &mut Tx<'_>, id: Uuid, revision: i64, a: &Textaenderung) -> Ergebnis<Text> {
    let alt = sperren(tx, id).await?.ok_or_else(nicht_gefunden)?;
    let vorher = Stand::aus(&alt);
    let neu = Stand {
        titel: match &a.titel {
            Some(t) => titel_pruefen(t)?,
            None => vorher.titel.clone(),
        },
        beschreibung: match &a.beschreibung {
            Some(t) => beschreibung_pruefen(t)?,
            None => vorher.beschreibung.clone(),
        },
        kategorien: match &a.kategorien {
            Some(k) => taxonomie::pruefen(tx, k).await?,
            None => vorher.kategorien.clone(),
        },
        bloecke: match &a.bloecke {
            Some(b) => bloecke_pruefen(b.clone())?,
            None => vorher.bloecke.clone(),
        },
        angaben: match &a.angaben {
            Some(x) => super::bloecke::angaben_pruefen(x)?,
            None => vorher.angaben.clone(),
        },
    };
    if neu == vorher {
        return Ok(alt);
    }
    crate::medien::verwenden_pruefen(tx, &neue_medien(&neu.bloecke, &vorher.bloecke)).await?;
    crate::medien::nur_bilder(tx, &neue_medien(&neu.bloecke, &vorher.bloecke)).await?;
    if revision != alt.kopf.revision {
        return Err(konflikt(&alt.kopf));
    }
    // Die Adresse einer Seite folgt nie dem Titel; sie steht, wie die Person sie gewählt hat.
    let slug_folgt = neu.titel != vorher.titel && alt.kopf.veroeffentlicht_am.is_none() && alt.kopf.ort != "seite";
    ablegen(tx, id, &neu, alt.kopf.revision + 1, false, slug_folgt).await?;
    voll_erwartet(tx, id).await
}

/// Eine eigenständige Kopie mit Revision 1. Block-Kennungen bleiben (sie sind nur je Text
/// eindeutig); Versionen und Fassungen bleiben beim Original, und die Kopie ist nicht
/// veröffentlicht.
pub async fn duplizieren(z: &Status, id: Uuid) -> Ergebnis<Text> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let alt = voll_erwartet(&mut tx, id).await?;
    let mut s = Stand::aus(&alt);
    let zusatz = " (Kopie)";
    let rumpf: String = s
        .titel
        .chars()
        .take(MAX_TITEL - zusatz.chars().count())
        .collect();
    s.titel = format!("{rumpf}{zusatz}");
    let neu_id = Uuid::new_v4();
    // Keine Prüfung der Medien: Die Kopie verweist auf nichts, was das Original nicht schon hat. Ein
    // Bild, das inzwischen endgültig gelöscht ist, bleibt erlaubt wie beim Speichern des Originals.
    ablegen(&mut tx, neu_id, &s, 1, true, false).await?;
    let t = voll_erwartet(&mut tx, neu_id).await?;
    tx.commit().await?;
    Ok(t)
}

/// Legt einen Text in den Papierkorb und liefert, wann er endgültig gelöscht wird. Ein schon
/// gelöschter Text ist kein Fehler (ein zweites Fenster war schneller). Die Startseite geht nur mit
/// `auch_startseite` (Website › Seiten fragt vorher): Danach hat die Website keine, und Veröffentlichen
/// verlangt erst eine neue (`website::veroeffentlichen`).
pub async fn loeschen(z: &Status, id: Uuid, auch_startseite: bool) -> Ergebnis<Option<Zeitpunkt>> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let Some(alt) = sperren(&mut tx, id).await? else {
        return Ok(None);
    };
    if alt.kopf.startseite {
        if !auch_startseite { return Err(startseite_bleibt()); }
        // Im Papierkorb ist sie keine Startseite mehr: Es gibt höchstens eine, auch dort.
        sqlx::query("UPDATE texte SET startseite = 0 WHERE id = $1").bind(id).execute(&mut *tx).await?;
    }
    let bis = super::papierkorb::hineinlegen(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Some(bis))
}

/// Wie `text_veroeffentlichung_setzen` gerufen wurde.
#[derive(Clone, Copy, Debug, Default)]
pub struct Vormerkung {
    pub an: bool,
    /// Die Revision für die Website (Standard: die aktuelle).
    pub revision: Option<i64>,
    /// „Erscheint am“ (`erscheintAm`); `None`: unverändert.
    pub erscheinen: Option<Erscheinen>,
    /// Der Versatz der Ortszeit zur UTC in Minuten ([`versatz_aus`]) für einen Text, der jetzt
    /// sein Datum bekommt (ohne Plan); die Website zeigt das Datum in dieser Ortszeit.
    pub versatz: i32,
}

/// Wann ein Text erscheint, der noch nie online war (`website::geplant`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Erscheinen {
    /// Mit der nächsten Veröffentlichung (`erscheintAm: ""`); ein geplanter Text erscheint gleich.
    Sofort,
    /// Zum Zeitpunkt, mit dem Versatz seiner Ortszeit zur UTC in Minuten ([`versatz_aus`]).
    /// `None` beim Übernehmen des Wunschs: Es gilt der dort gemerkte (`geplant_versatz`).
    Am(Zeitpunkt, Option<i32>),
}

/// Der Versatz der Ortszeit zur UTC in Minuten, östlich positiv (60 für MEZ, -300 für New York
/// im Winter): von UTC-12:00 bis UTC+14:00, weiter reichen die Zeitzonen der Erde nicht.
pub const VERSATZ: std::ops::RangeInclusive<i32> = -720..=840;

/// `versatzMinuten` eines Befehls: der Versatz der Ortszeit zur UTC, mit dem die Website das
/// Datum eines Beitrags zeigt. Publisher kennt keine Zeitzonen; die Oberfläche gibt den Versatz
/// mit (`-new Date(zeitpunkt).getTimezoneOffset()`). `None`: nicht angegeben.
pub fn versatz_aus(a: &Value) -> Ergebnis<Option<i32>> {
    match arg_opt::<i64>(a, "versatzMinuten")? {
        None => Ok(None),
        Some(v) if i32::try_from(v).is_ok_and(|v| VERSATZ.contains(&v)) => Ok(Some(v as i32)),
        Some(_) => Err(Fehler::ungueltig(format!("Der Versatz zur UTC liegt zwischen {} und {} Minuten.", VERSATZ.start(), VERSATZ.end()))
            .mit_details(json!({ "feld": "versatzMinuten" }))),
    }
}

/// So weit im Voraus lässt sich ein Text planen.
pub const PLAN_HOECHSTENS: crate::zeit::Dauer = crate::zeit::Dauer::tage(366);

impl Erscheinen {
    /// `erscheintAm` des Befehls: fehlt es oder ist es `null`, bleibt alles, wie es ist; ein
    /// leerer Text heißt „sofort“. Ein Zeitpunkt braucht die Zeitzone (RFC 3339), damit er nicht
    /// je nach Rechner etwas anderes meint. Der Versatz der Ortszeit ist `versatzMinuten`
    /// ([`versatz_aus`]), sonst der, mit dem der Zeitpunkt geschrieben ist (`+01:00` ist 60, `Z`
    /// ist 0; außerhalb von [`VERSATZ`] ebenfalls 0).
    pub fn aus(a: &Value) -> Ergebnis<Option<Erscheinen>> {
        let Some(s) = arg_opt::<String>(a, "erscheintAm")? else { return Ok(None) };
        let s = s.trim();
        if s.is_empty() { return Ok(Some(Erscheinen::Sofort)); }
        let t = crate::zeit::ZeitpunktMitVersatz::rfc3339_lesen(s).ok_or_else(|| {
            erscheinen_fehler("Gib den Zeitpunkt mit Datum, Uhrzeit und Zeitzone an (RFC 3339, etwa 2027-03-01T09:00:00+01:00).")
        })?;
        let versatz = versatz_aus(a)?.unwrap_or_else(|| Some(t.versatz_minuten()).filter(|v| VERSATZ.contains(v)).unwrap_or(0));
        Ok(Some(Erscheinen::Am(t.utc(), Some(versatz))))
    }

    /// Prüft den Zeitpunkt beim Vormerken: in der Zukunft, höchstens ein Jahr voraus.
    fn pruefen(self, jetzt: Zeitpunkt) -> Ergebnis<Erscheinen> {
        if let Erscheinen::Am(t, _) = self {
            if t <= jetzt {
                return Err(erscheinen_fehler("Dieser Zeitpunkt liegt in der Vergangenheit. Wähle einen späteren oder lass das Feld leer, dann erscheint der Text mit der nächsten Veröffentlichung."));
            }
            if t > jetzt + PLAN_HOECHSTENS {
                return Err(erscheinen_fehler("Planen lässt sich höchstens ein Jahr im Voraus."));
            }
        }
        Ok(self)
    }
}

fn startseite_bleibt() -> Fehler {
    Fehler::konflikt("Das ist die Startseite der Website. Mache zuerst eine andere Seite zur Startseite, oder lösche sie unter Website › Seiten.").mit_details(json!({ "grund": "startseite" }))
}

fn erscheinen_fehler(text: &str) -> Fehler { Fehler::ungueltig(text).mit_details(json!({ "feld": "erscheintAm" })) }

/// `text_veroeffentlichung_setzen`, das frühere Vormerken (die Oberfläche nutzt es ab Etappe 2b
/// von docs/VEREINFACHUNG.md nicht mehr): Wunsch und Website-Fassung eines Texts in einem Zug,
/// ohne zu veröffentlichen. Der Wunsch geht über [`website_setzen`] und damit durch dieselben
/// Prüfungen wie `text_website_setzen`: Die Startseite lässt sich nicht zurückziehen (409
/// `startseite`), und wer den Adressraum wechselt (eine zurückgezogene Seite), bekommt eine freie
/// Adresse. Danach folgt die Website-Fassung ([`veroeffentlichung_setzen`]), in derselben
/// Transaktion: Scheitert sie, bleibt auch der Wunsch, wie er war.
pub async fn vormerken(z: &Status, id: Uuid, v: Vormerkung) -> Ergebnis<Value> {
    if v.erscheinen.is_some() && !v.an {
        return Err(erscheinen_fehler("„Erscheint am“ gibt es nur beim Vormerken."));
    }
    let jetzt = Zeitpunkt::jetzt();
    let mut tx = crate::db::schreiben(&z.db).await?;
    let ort: String = sqlx::query_scalar("SELECT ort FROM texte WHERE id = $1 AND geloescht_am IS NULL").bind(id).fetch_optional(&mut *tx).await?.ok_or_else(nicht_gefunden)?;
    // Vormerken macht aus einem Text, der hier bleibt, einen Beitrag; eine Seite bleibt Seite.
    let ziel = match (v.an, ort.as_str()) {
        (false, _) => "hier",
        (true, "seite") => "seite",
        (true, _) => "beitrag",
    };
    let wunsch = Websitewunsch { ort: Some(ziel.into()), adresse: None, startseite: None, erscheinen: v.erscheinen };
    website_setzen_in(&mut tx, id, wunsch, jetzt).await?;
    let k = veroeffentlichung_setzen(&mut tx, id, v, jetzt).await?;
    tx.commit().await?;
    Ok(serde_json::to_value(k)?)
}

/// Setzt den Veröffentlichungsstand: vormerken (`an`) mit einer festen Revision
/// (`website_revision`) oder zurückziehen. Er gehört nicht zum Inhalt: keine neue Revision, und
/// wer gerade schreibt, bekommt deswegen keinen Konflikt. Die Website übernimmt beides erst mit
/// ihrer nächsten Veröffentlichung, und zwar den Inhalt genau dieser Revision; spätere
/// Bearbeitung ändert daran nichts (T-07). Der Slug steht ab der ersten Vormerkung fest,
/// `veroeffentlicht_am` nennt sie.
///
/// Vorgemerkt wird direkt von jeder vorhandenen Revision (404 `revision`, wenn es sie nicht
/// gibt).
///
/// „Erscheint am“ (`erscheinen`, `website::geplant`): Ein Text, der noch nie online war, lässt
/// sich mit einem Zeitpunkt vormerken; er wird sein `veroeffentlicht_am`. Bis dahin lässt er sich
/// ändern, auf „sofort“ setzen oder zurückziehen; zurückgezogen verliert er den Zeitpunkt und
/// gilt wieder als nie online. Ein Text, der schon erschienen ist, behält sein Datum (409).
///
/// In der Transaktion des Aufrufers ([`vormerken`], [`wuensche_uebernehmen`]).
async fn veroeffentlichung_setzen(tx: &mut Tx<'_>, id: Uuid, v: Vormerkung, jetzt: Zeitpunkt) -> Ergebnis<TextKopf> {
    let Vormerkung { an, revision, erscheinen, versatz } = v;
    if erscheinen.is_some() && !an {
        return Err(erscheinen_fehler("„Erscheint am“ gibt es nur beim Vormerken."));
    }
    let erscheinen = erscheinen.map(|e| e.pruefen(jetzt)).transpose()?;
    let alt = sperren(tx, id).await?.ok_or_else(nicht_gefunden)?;
    let geplant = alt.kopf.veroeffentlicht_am.is_some_and(|a| a > jetzt);
    let (plan, plan_versatz, sofort) = match erscheinen {
        Some(Erscheinen::Am(..)) if !alt.kopf.status.planbar => {
            return Err(Fehler::konflikt("Dieser Text war schon auf der Website; sein Datum steht fest. „Erscheint am“ gibt es nur für Texte, die noch nie online waren."));
        }
        Some(Erscheinen::Am(t, v)) => (Some(t), v, false),
        // „Sofort“ ändert nur einen geplanten Zeitpunkt; sonst bleibt der des ersten Vormerkens.
        Some(Erscheinen::Sofort) => (None, None, geplant),
        None => (None, None, false),
    };
    let plan_aendert = an && (plan.is_some_and(|t| alt.kopf.veroeffentlicht_am != Some(t)) || sofort);
    let ziel = if an {
        Some(revision.unwrap_or(alt.kopf.revision))
    } else {
        None
    };
    // Wohin die Website-Fassung geht: an den Ort des Texts; ein Text „nur hier“ (das frühere
    // Vormerken) wird ein Beitrag.
    let ort_ziel: Option<&str> = an.then_some(if alt.kopf.ort == "seite" { "seite" } else { "beitrag" });
    let vorher = alt.kopf.status.website_revision;
    // Das Blogbild gehört zur festen Website-Fassung: Ein inzwischen anderes Bild übernimmt erst
    // eine erneute Vormerkung, auch derselben Revision.
    let bild = if an { alt.kopf.vorschaubild } else { None };
    let gliederung = if an { alt.kopf.gliederung.clone() } else { None };
    let aendert = alt.kopf.veroeffentlicht != an
        || (an && (vorher != ziel || alt.kopf.website_vorschaubild != bild || alt.kopf.website_gliederung != gliederung || alt.kopf.website_ort.as_deref() != ort_ziel))
        || plan_aendert;
    if let Some(r) = ziel.filter(|_| aendert) {
        if !revision_vorhanden(tx, id, r).await? {
            return Err(revision_fehlt());
        }
    }
    if aendert {
        // Bis zum ersten Vormerken folgt die Adresse dem Arbeitstitel; beim ersten Vormerken
        // entsteht sie aus dem Titel der vorgemerkten Revision. Sonst stünde der Titel einer
        // späteren, nicht vorgemerkten Revision in der öffentlichen Adresse (R30-6).
        let slug = match (ziel, alt.kopf.veroeffentlicht_am) {
            (Some(r), None) if ort_ziel != Some("seite") => {
                let titel: String = sqlx::query_scalar(
                    "SELECT titel FROM text_revisionen WHERE text_id = $1 AND revision = $2",
                )
                .bind(id)
                .bind(r)
                .fetch_one(&mut **tx)
                .await?;
                Some(slug_vergeben(tx, &titel, Some(id)).await?)
            }
            _ => None,
        };
        // `veroeffentlicht_am`: ein Plan ($6), „sofort“ für einen geplanten ($7), sonst wie
        // bisher der Zeitpunkt des ersten Vormerkens. Zurückziehen vor dem Zeitpunkt nimmt ihn
        // weg: Der Text war nie online und bekommt beim nächsten Vormerken ein neues Datum.
        // `veroeffentlicht_versatz` folgt ihm Fall für Fall: der Versatz des Plans ($10, sonst der
        // des Wunschs), der dieses Aufrufs ($11) für ein Datum von jetzt, sonst der bisherige.
        // SQLite rechnet jede rechte Seite mit den Werten vor der Änderung.
        sqlx::query(crate::db::sql!("UPDATE texte SET veroeffentlicht = $2, website_revision = $3, website_vorschaubild = $5, \
            veroeffentlicht_am = CASE WHEN $6 IS NOT NULL THEN $6 WHEN $7 THEN {JETZT} WHEN $2 THEN COALESCE(veroeffentlicht_am, {JETZT}) \
            WHEN veroeffentlicht_am > {JETZT} THEN NULL ELSE veroeffentlicht_am END, \
            veroeffentlicht_versatz = CASE WHEN $6 IS NOT NULL THEN COALESCE($10, geplant_versatz) WHEN $7 THEN $11 \
            WHEN $2 THEN CASE WHEN veroeffentlicht_am IS NULL THEN $11 ELSE veroeffentlicht_versatz END \
            WHEN veroeffentlicht_am > {JETZT} THEN 0 ELSE veroeffentlicht_versatz END, \
            slug = COALESCE($4, slug), website_ort = $8, website_gliederung = $9 WHERE id = $1"))
            .bind(id)
            .bind(an)
            .bind(ziel)
            .bind(slug)
            .bind(bild)
            .bind(plan)
            .bind(sofort)
            .bind(ort_ziel)
            .bind(&gliederung)
            .bind(plan_versatz)
            .bind(versatz)
            .execute(&mut **tx)
            .await?;
        // Vor dem Zeitpunkt zurückgezogen: Sein Eintrag in der letzten Veröffentlichung gilt nicht
        // mehr (`website::geplant`). Wird er wieder vorgemerkt, erscheint er erst mit der nächsten
        // Veröffentlichung, nicht mit dem Inhalt dieser.
        if !an && geplant && alt.kopf.status.planbar {
            sqlx::query("UPDATE texte SET website_online_revision = NULL WHERE id = $1").bind(id).execute(&mut **tx).await?;
        }
        let daten = if an {
            let mut d = json!({ "aktion": "vormerken", "vorher": vorher, "blogbild": bild });
            if alt.kopf.veroeffentlicht && alt.kopf.website_vorschaubild != bild {
                d["blogbildVorher"] = json!(alt.kopf.website_vorschaubild);
            }
            if let Some(t) = plan {
                d["erscheintAm"] = json!(t);
            }
            d
        } else {
            json!({ "aktion": "zurueckziehen" })
        };
        super::verlauf::eintragen(
            tx,
            &super::verlauf::Eintrag::neu(id, super::verlauf::Art::WebsiteVorgemerkt, ziel).daten(daten),
        )
        .await?;
    }
    // Der Wunsch folgt der Website-Fassung (ab Etappe 1): Danach wartet für diesen Text nichts.
    sqlx::query(crate::db::sql!("UPDATE texte SET ort = COALESCE(website_ort, 'hier'), startseite = startseite AND website_ort IS 'seite', zurueckgehalten = 0, \
        geplant_am = CASE WHEN veroeffentlicht AND website_erstmals_online IS NULL AND veroeffentlicht_am > {JETZT} THEN veroeffentlicht_am END, \
        geplant_versatz = CASE WHEN veroeffentlicht AND website_erstmals_online IS NULL AND veroeffentlicht_am > {JETZT} THEN veroeffentlicht_versatz ELSE 0 END WHERE id = $1"))
        .bind(id)
        .execute(&mut **tx)
        .await?;
    kopf_nach_aenderung(tx, id).await
}

/// Der Wunsch für die Website (`text_website_setzen`): Ort, Adresse einer Seite, Startseite und
/// „Erscheint am“. Was fehlt, bleibt.
pub struct Websitewunsch {
    pub ort: Option<String>,
    pub adresse: Option<String>,
    pub startseite: Option<bool>,
    pub erscheinen: Option<Erscheinen>,
}

impl Websitewunsch {
    pub fn aus(a: &Value) -> Ergebnis<Websitewunsch> {
        Ok(Websitewunsch {
            ort: crate::befehle::arg_opt(a, "ort")?,
            adresse: crate::befehle::arg_opt(a, "adresse")?,
            startseite: crate::befehle::arg_opt(a, "startseite")?,
            erscheinen: Erscheinen::aus(a)?,
        })
    }
}

pub const ORTE: [&str; 3] = ["hier", "seite", "beitrag"];

/// `text_website_setzen {id, ort?, adresse?, startseite?, erscheintAm?}` (ab Etappe 2c von
/// docs/VEREINFACHUNG.md): wo der Text erscheint (`hier`, `seite`, `beitrag`), die Adresse einer
/// Seite (`/ueber-mich`), ob sie die Startseite ist, und für einen Beitrag, der noch nie online
/// war, wann er erscheint. Das ist nur der Wunsch; die Website ändert erst „Veröffentlichen“
/// (`wuensche_uebernehmen`). Er gehört nicht zum Inhalt: keine neue Revision, kein Konflikt.
/// Adresse und Startseite gelten im Entwurf sofort. Wird ein Text zur Seite, bekommt er eine freie
/// Adresse aus seiner bisherigen und einen Punkt am Ende des Kopfmenüs (das Menü entsteht aus den
/// Seiten); verlässt er die Seiten, verlässt er auch die Menüs.
pub async fn website_setzen(z: &Status, id: Uuid, w: Websitewunsch) -> Ergebnis<TextKopf> {
    let jetzt = Zeitpunkt::jetzt();
    // Vor der Transaktion: Ein Zeitpunkt in der Vergangenheit braucht die Datenbank nicht.
    if let Some(e) = w.erscheinen { e.pruefen(jetzt)?; }
    let mut tx = crate::db::schreiben(&z.db).await?;
    let k = website_setzen_in(&mut tx, id, w, jetzt).await?;
    tx.commit().await?;
    Ok(k)
}

/// [`website_setzen`] in einer Transaktion des Aufrufers.
async fn website_setzen_in(tx: &mut Tx<'_>, id: Uuid, w: Websitewunsch, jetzt: Zeitpunkt) -> Ergebnis<TextKopf> {
    let erscheinen = w.erscheinen.map(|e| e.pruefen(jetzt)).transpose()?;
    let alt = sperren(tx, id).await?.ok_or_else(nicht_gefunden)?;
    let ort = match w.ort {
        Some(o) if ORTE.contains(&o.as_str()) => o,
        Some(_) => return Err(Fehler::ungueltig("Unbekannter Ort. Möglich sind „hier“, „seite“ und „beitrag“.")),
        None => alt.kopf.ort.clone(),
    };
    let seite = ort == "seite";
    // Die Website braucht eine Startseite (sonst hätte sie unter `/` nichts).
    if alt.kopf.startseite && (!seite || w.startseite == Some(false)) {
        return Err(startseite_bleibt());
    }
    // Der Versatz der Ortszeit gehört zum Zeitpunkt: mit einem neuen kommt seiner, ohne
    // Zeitpunkt gibt es keinen, sonst bleibt er.
    let (plan, plan_versatz) = match erscheinen {
        Some(Erscheinen::Am(..)) if ort != "beitrag" => return Err(erscheinen_fehler("„Erscheint am“ gibt es nur für Beiträge im Blog.")),
        Some(Erscheinen::Am(..)) if !alt.kopf.status.planbar => {
            return Err(Fehler::konflikt("Dieser Text war schon auf der Website; sein Datum steht fest. „Erscheint am“ gibt es nur für Texte, die noch nie online waren."));
        }
        Some(Erscheinen::Am(t, v)) => (Some(t), v),
        Some(Erscheinen::Sofort) => (None, None),
        None => (alt.kopf.geplant_am.filter(|_| ort == "beitrag"), None),
    };
    // Die Adresse: gewählt (nur für Seiten; sie muss frei sein) oder, beim Wechsel des
    // Adressraums, die bisherige oder die nächste freie.
    let slug = match w.adresse {
        Some(_) if !seite => return Err(Fehler::ungueltig("Eine eigene Adresse haben nur Seiten der Website.")),
        Some(a) => {
            let s = crate::website::seitenadresse_pruefen(&a)?;
            if adresse_vergeben(tx, &s, Some(id), true).await? != s {
                return Err(Fehler::ungueltig(format!("Die Adresse „/{s}“ hat schon eine andere Seite.")).mit_details(json!({ "feld": "adresse" })));
            }
            s
        }
        None if seite != (alt.kopf.ort == "seite") => adresse_vergeben(tx, &alt.kopf.slug, Some(id), seite).await?,
        None => alt.kopf.slug.clone(),
    };
    // Die erste Seite einer Website ohne Startseite wird von selbst die Startseite.
    let wird_erste = seite && alt.kopf.ort != "seite" && w.startseite.is_none() && !startseite_da(tx).await?;
    let startseite = seite && (wird_erste || w.startseite.unwrap_or(alt.kopf.startseite));
    if startseite && !alt.kopf.startseite {
        sqlx::query("UPDATE texte SET startseite = 0 WHERE startseite AND id <> $1").bind(id).execute(&mut **tx).await?;
    }
    sqlx::query("UPDATE texte SET ort = $2, geplant_am = $3, slug = $4, startseite = $5, \
        geplant_versatz = CASE WHEN $3 IS NULL THEN 0 ELSE COALESCE($6, geplant_versatz) END WHERE id = $1")
        .bind(id)
        .bind(&ort)
        .bind(plan)
        .bind(&slug)
        .bind(startseite)
        .bind(plan_versatz)
        .execute(&mut **tx)
        .await?;
    kopf_nach_aenderung(tx, id).await
}

/// Vor einer Veröffentlichung (`website_veroeffentlichen`): Jeder Text, für den etwas wartet
/// (`website_aenderung`), bekommt seine Website-Fassung nach dem Wunsch: die gespeicherte
/// Revision mit ihrem Blogbild und „Erscheint am“, oder er verlässt die Website. Wer in
/// `zurueckhalten` steht, bleibt, wie er ist, und zurückgehalten, bis er wieder mitgeht.
/// `versatz`: der Versatz der Ortszeit zur UTC in Minuten ([`versatz_aus`]) für jeden Text, der
/// dabei sein Datum von jetzt bekommt; ein geplanter behält den seines Zeitpunkts. Alle Texte
/// gehen in einer Transaktion: Scheitert einer, ist keiner übernommen.
/// Antwort: wie viele Texte übernommen wurden.
pub async fn wuensche_uebernehmen(z: &Status, zurueckhalten: &[Uuid], versatz: i32) -> Ergebnis<usize> {
    let jetzt = Zeitpunkt::jetzt();
    let wartend: Vec<TextKopf> = liste(z).await?.into_iter().filter(|k| k.website_aenderung.is_some()).collect();
    let mut uebernommen = 0;
    let mut tx = crate::db::schreiben(&z.db).await?;
    for k in wartend {
        if zurueckhalten.contains(&k.id) {
            if !k.zurueckgehalten {
                sqlx::query("UPDATE texte SET zurueckgehalten = 1 WHERE id = $1").bind(k.id).execute(&mut *tx).await?;
            }
            continue;
        }
        let erscheinen = match k.geplant_am.filter(|a| *a > jetzt) {
            _ if k.ort != "beitrag" || !k.status.planbar => None,
            Some(t) => Some(Erscheinen::Am(t, None)),
            None if k.status.erscheint_am.is_some() => Some(Erscheinen::Sofort),
            None => None,
        };
        veroeffentlichung_setzen(&mut tx, k.id, Vormerkung { an: k.ort != "hier", revision: None, erscheinen, versatz }, jetzt).await?;
        uebernommen += 1;
    }
    tx.commit().await?;
    Ok(uebernommen)
}

/// Ein Bild für Blog und Startseitenkacheln zuordnen. Wie eine neue Revision gehört es zum
/// Arbeitsstand: Die Website zeigt das Bild, das mit der Vormerkung festgehalten wurde
/// (`website_vorschaubild`); ein neues übernimmt erst die nächste Vormerkung. Verlauf: `blogbild`.
pub async fn vorschaubild_setzen(
    z: &Status,
    id: Uuid,
    bild: Option<Uuid>,
) -> Ergebnis<TextKopf> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let da: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1 AND geloescht_am IS NULL)",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if !da {
        return Err(nicht_gefunden());
    }
    let kopf = kopf_nach_aenderung(&mut tx, id).await?;
    if kopf.vorschaubild == bild {
        return Ok(kopf);
    }
    if let Some(m) = bild {
        crate::medien::verwenden_pruefen(&mut tx, &[m]).await?;
        let vorhanden: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM medien WHERE id = $1 AND NOT papierkorb AND typ IN (SELECT value FROM json_each($2)))")
            .bind(m).bind(crate::db::liste(crate::medien::BILDTYPEN)).fetch_one(&mut *tx).await?;
        if !vorhanden {
            return Err(Fehler::ungueltig(
                "Wähle ein vorhandenes Bild.",
            ));
        }
    }
    sqlx::query("UPDATE texte SET vorschaubild = $2 WHERE id = $1")
        .bind(id)
        .bind(bild)
        .execute(&mut *tx)
        .await?;
    let e = super::verlauf::Eintrag::neu(id, super::verlauf::Art::Blogbild, None)
        .daten(json!({ "medium": bild, "vorher": kopf.vorschaubild }));
    super::verlauf::eintragen(&mut tx, &e).await?;
    // Neu gelesen: Mit dem Bild wartet womöglich eine Änderung für die Website.
    let k = kopf_nach_aenderung(&mut tx, id).await?;
    tx.commit().await?;
    Ok(k)
}

/// Die Gliederung auf der Website wählen (`oben`, `links`, `None`: keine). Wie das Titelbild gehört
/// sie zum Arbeitsstand und geht mit dem nächsten „Veröffentlichen“ online.
pub async fn gliederung_setzen(z: &Status, id: Uuid, gliederung: Option<String>) -> Ergebnis<TextKopf> {
    if gliederung.as_deref().is_some_and(|g| g != "oben" && g != "links") {
        return Err(Fehler::ungueltig("Die Gliederung steht oben, links oder gar nicht.").mit_details(json!({ "feld": "gliederung" })));
    }
    let mut tx = crate::db::schreiben(&z.db).await?;
    let n = sqlx::query("UPDATE texte SET gliederung = $2 WHERE id = $1 AND geloescht_am IS NULL").bind(id).bind(&gliederung).execute(&mut *tx).await?;
    if n.rows_affected() == 0 {
        return Err(nicht_gefunden());
    }
    let k = kopf_nach_aenderung(&mut tx, id).await?;
    tx.commit().await?;
    Ok(k)
}

pub(super) fn revision_fehlt() -> Fehler {
    Fehler::nicht_gefunden("Diese Version des Texts gibt es nicht (mehr).")
        .mit_details(json!({ "feld": "revision" }))
}

/// Gibt es diese Revision?
async fn revision_vorhanden(c: &mut SqliteConnection, id: Uuid, revision: i64) -> Ergebnis<bool> {
    Ok(sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM text_revisionen WHERE text_id = $1 AND revision = $2)").bind(id).bind(revision).fetch_one(&mut *c).await?)
}

pub async fn versionen(
    z: &Status,
    id: Uuid,
    grenze: i64,
    vor: Option<i64>,
) -> Ergebnis<Vec<Version>> {
    let mut c = z.db.acquire().await?;
    voll_erwartet(&mut c, id).await?;
    type Zeile = (i64, Zeitpunkt, i64, String);
    let zeilen: Vec<Zeile> = sqlx::query_as(
        "SELECT revision, gespeichert, woerter, titel FROM text_revisionen \
         WHERE text_id = $1 AND ($2 IS NULL OR revision < $2) ORDER BY revision DESC LIMIT $3",
    )
    .bind(id)
    .bind(vor)
    .bind(grenze)
    .fetch_all(&mut *c)
    .await?;
    Ok(zeilen
        .into_iter()
        .map(|(revision, gespeichert, woerter, titel)| Version { revision, gespeichert, woerter, titel })
        .collect())
}

/// Ein früherer Stand als Text. Kategorien, die es inzwischen nicht mehr gibt, fallen
/// weg, damit ein Wiederherstellen über `text_speichern` nicht an einer verschwundenen Kennung
/// scheitert. Die Veröffentlichung ist die von heute.
pub async fn version_lesen(
    z: &Status,
    id: Uuid,
    revision: i64,
) -> Ergebnis<Text> {
    let mut c = z.db.acquire().await?;
    let aktuell = voll_erwartet(&mut c, id).await?;
    type Zeile = (String, String, Json<Vec<Block>>, Json<Vec<Uuid>>, i64, Zeitpunkt, Json<Vec<Angabe>>);
    let zeile: Option<Zeile> = sqlx::query_as("SELECT titel, beschreibung, bloecke, kategorien, woerter, gespeichert, angaben FROM text_revisionen WHERE text_id = $1 AND revision = $2")
        .bind(id)
        .bind(revision)
        .fetch_optional(&mut *c)
        .await?;
    let (titel, beschreibung, bloecke, kategorien, woerter, gespeichert, angaben) = zeile
        .ok_or_else(|| Fehler::nicht_gefunden("Diese Version des Texts gibt es nicht (mehr)."))?;
    Ok(Text {
        kopf: TextKopf {
            titel,
            beschreibung,
            kategorien: taxonomie::vorhandene(&mut c, &kategorien.0).await?,
            woerter,
            revision,
            geaendert: gespeichert,
            ..aktuell.kopf
        },
        bloecke: bloecke.0,
        angaben: angaben.0,
    })
}

/// Entfernt eine Kategorie aus allen Texten, die sie tragen.
/// Jeder betroffene Text bekommt eine neue Revision: Ein offener alter Stand bekommt so einen
/// Konflikt, statt beim nächsten Speichern die gelöschte Kennung wieder mitzuschicken.
pub(super) async fn begriff_entfernen(tx: &mut Tx<'_>, begriff: Uuid) -> Ergebnis<i64> {
    // Texte im Papierkorb bekommen keine neue Revision (niemand hat sie offen); ihre Zuordnung
    // verschwindet mit dem Begriff, und wiederhergestellt tragen sie ihn nicht mehr.
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT z.text_id FROM text_begriffe z JOIN texte t ON t.id = z.text_id WHERE z.begriff_id = $1 AND t.geloescht_am IS NULL ORDER BY z.text_id")
        .bind(begriff).fetch_all(&mut **tx).await?;
    for id in &ids {
        let Some(alt) = voll(tx, *id).await? else {
            continue;
        };
        let mut s = Stand::aus(&alt);
        s.kategorien.retain(|k| *k != begriff);
        ablegen(tx, *id, &s, alt.kopf.revision + 1, false, false).await?;
    }
    Ok(ids.len() as i64)
}

/// Ersetzt in allen Texten eine Kategorie durch eine andere (Zusammenführen):
/// `ziel` tritt an die Stelle von `alt`; trägt ein Text `ziel` schon, fällt `alt` nur weg.
/// Jeder betroffene Text bekommt wie bei [`begriff_entfernen`] eine neue Revision. Texte im
/// Papierkorb behalten ihre Revision; ihre Zuordnung hängt die Taxonomie danach direkt um.
pub(super) async fn begriff_ersetzen(tx: &mut Tx<'_>, alt: Uuid, ziel: Uuid) -> Ergebnis<i64> {
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT z.text_id FROM text_begriffe z JOIN texte t ON t.id = z.text_id WHERE z.begriff_id = $1 AND t.geloescht_am IS NULL ORDER BY z.text_id")
        .bind(alt).fetch_all(&mut **tx).await?;
    let mut n = 0;
    for id in &ids {
        let Some(vorher) = voll(tx, *id).await? else {
            continue;
        };
        let mut s = Stand::aus(&vorher);
        ersetzen(&mut s.kategorien, alt, ziel);
        ablegen(tx, *id, &s, vorher.kopf.revision + 1, false, false).await?;
        n += 1;
    }
    Ok(n)
}

/// `ziel` an die Stelle von `alt`, ohne Doppel (die Reihenfolge der übrigen bleibt).
fn ersetzen(l: &mut Vec<Uuid>, alt: Uuid, ziel: Uuid) {
    if l.contains(&ziel) {
        l.retain(|x| *x != alt);
    } else if let Some(x) = l.iter_mut().find(|x| **x == alt) {
        *x = ziel;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(art: &str, text: &str) -> Block {
        Block {
            id: String::new(),
            art: art.into(),
            text: text.into(),
            daten: None,
        }
    }

    #[test]
    fn zusammenfuehren_ersetzt_an_derselben_stelle_ohne_doppel() {
        let (a, b, c) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
        let mut l = vec![c, a];
        ersetzen(&mut l, a, b);
        assert_eq!(l, vec![c, b]);
        let mut l = vec![a, c, b];
        ersetzen(&mut l, a, b);
        assert_eq!(l, vec![c, b]);
        let mut l = vec![c];
        ersetzen(&mut l, a, b);
        assert_eq!(l, vec![c]);
    }

    #[test]
    fn slug_umschreibt_umlaute_und_kuerzt() {
        assert_eq!(
            slug_aus("Über die Größe der Bäume"),
            "ueber-die-groesse-der-baeume"
        );
        assert_eq!(slug_aus("  Straße & Café: 2026!  "), "strasse-cafe-2026");
        assert_eq!(
            slug_aus("„Kaum erträglich“ – Nächte im Juli"),
            "kaum-ertraeglich-naechte-im-juli"
        );
        assert_eq!(slug_aus("???"), "text");
        let lang = slug_aus(&"Wort ".repeat(60));
        assert!(lang.len() <= MAX_SLUG, "{lang}");
        assert!(!lang.ends_with('-'));
    }

    #[test]
    fn bloecke_bekommen_kennungen_und_werden_geprueft() {
        let b = bloecke_pruefen(vec![
            block("absatz", "a"),
            Block {
                id: "b-1".into(),
                ..block("absatz", "b")
            },
            Block {
                id: "b-1".into(),
                ..block("zitat", "c")
            },
        ])
        .unwrap();
        assert!(b[0].id.starts_with("b-"));
        assert_eq!(b[1].id, "b-1");
        assert_ne!(b[2].id, "b-1", "doppelte Kennung bekommt eine neue");
        assert_eq!(
            bloecke_pruefen(vec![block("gedicht", "")])
                .unwrap_err()
                .code,
            "ungueltig"
        );
        assert_eq!(
            bloecke_pruefen(vec![Block {
                daten: Some(json!([1])),
                ..block("tabelle", "")
            }])
            .unwrap_err()
            .code,
            "ungueltig"
        );
        assert_eq!(
            bloecke_pruefen(vec![Block {
                daten: Some(json!({ "medien": "kein-medium" })),
                ..block("abbildung", "")
            }])
            .unwrap_err()
            .code,
            "ungueltig"
        );
        let leer = bloecke_pruefen(vec![Block {
            daten: Some(json!({})),
            ..block("absatz", "")
        }])
        .unwrap();
        assert_eq!(leer[0].daten, None, "leere Daten zählen wie keine");
        assert_eq!(
            bloecke_pruefen(vec![block("absatz", &"a".repeat(MAX_BLOCKTEXT + 1))])
                .unwrap_err()
                .code,
            "zu_gross"
        );
        assert_eq!(
            bloecke_pruefen(vec![block("umbruch", ""); MAX_BLOECKE + 1])
                .unwrap_err()
                .code,
            "zu_gross"
        );
        let gross = json!({ "zeilen": "x".repeat(MAX_BLOCKDATEN) });
        assert_eq!(
            bloecke_pruefen(vec![Block {
                daten: Some(gross),
                ..block("tabelle", "")
            }])
            .unwrap_err()
            .code,
            "zu_gross"
        );
    }

    #[test]
    fn woerter_ohne_gedankenstriche() {
        assert_eq!(
            woerter_zaehlen(&[
                block("absatz", "Kim Beispiel – schreibt 3 Sätze."),
                block("umbruch", "")
            ]),
            5
        );
    }
}
