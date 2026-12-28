//! Abholen der Briefe aus `publisher/eingang/` (docs/UMBAU.md › 12.3 „Abholen“,
//! docs/SICHERHEIT.md › 7).
//!
//! Die Werkstatt listet den Eingang und nimmt je Lauf höchstens so viel, wie der Briefkasten
//! annimmt (2000 Briefe, 20 MiB); der Rest bleibt fürs nächste Mal, und der Bericht sagt es. Jeden
//! Brief (eine gewöhnliche Datei nach dem Muster des Briefkastens, höchstens 64 KiB) öffnet sie mit
//! dem gültigen und jedem noch nicht entfernten früheren Schlüssel, liest das JSON streng und prüft
//! jede Grenze noch einmal. Erst wenn der Brief in der Datenbank steht, wird er auf dem Server
//! gelöscht; `eingang_erledigt` merkt sich, was dort noch zu löschen ist.
//!
//! Was sich nicht öffnen lässt, ungültig ist oder unter dem Namen eines Briefs etwas anderes ist
//! (eine Verknüpfung, ein Ordner, eine zu große Datei), wandert nach
//! `publisher/quarantaene/eingang/`, eine Verknüpfung als Verknüpfung. Die Quarantäne wächst nicht
//! ohne Ende: Ist sie voll, wird so etwas gelöscht, und der Bericht zählt es.
//!
//! Nebenbei räumt das Abholen `publisher/bremse/` mit auf und meldet, an welchem Tag die
//! Tagesgrenze des Briefkastens Nachrichten abwies.
//!
//! Wer den öffentlichen Schlüssel kennt, kann Briefe schreiben. Auch ein geöffneter Brief ist
//! deshalb nur Text: Die Oberfläche zeigt ihn mit `textContent`, Adressen sind nicht anklickbar.

use super::verbindung::{self, Art, Eintrag, Sftp};
use super::webspace;
use crate::fehler::Ergebnis;
use crate::web::Status;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zeroize::Zeroizing;

/// Der Eingang in `publisher/`.
pub const EINGANG: &str = "eingang";
/// Die Quarantäne für Briefe, die sich nicht lesen lassen.
pub const QUARANTAENE: &str = "quarantaene/eingang";
/// Salz, Zähler und Hinweise des Briefkastens in `publisher/`.
pub const BREMSE: &str = "bremse";
/// So groß wird ein Brief höchstens (16 KiB Körper, aufgefüllt und versiegelt).
pub const BRIEF_MAX: u64 = 64 * 1024;
/// So viele Einträge mit dem Namen eines Briefs nimmt ein Lauf höchstens: so viele, wie der
/// Briefkasten annimmt (`BRIEFE_MAX`). Ein Eingang, den jemand mit SFTP-Zugang vollgestellt hat,
/// hält die Werkstatt so nicht beliebig lange auf.
pub const LAUF_BRIEFE: usize = 2000;
/// So viele Bytes liest ein Lauf höchstens (`EINGANG_MAX` im Briefkasten).
pub const LAUF_BYTES: u64 = 20 * 1024 * 1024;
/// Höchstens so viele Einträge und Bytes in der Quarantäne; darüber wird gelöscht statt verschoben.
pub const QUARANTAENE_MAX: usize = 2000;
pub const QUARANTAENE_BYTES: u64 = 20 * 1024 * 1024;
/// Die Einstellung mit dem Ergebnis des letzten Abholens.
pub const EINSTELLUNG: &str = "briefkasten.abgeholt";
/// Die Einstellung mit dem jüngsten Tag (`JJJJ-MM-TT`, UTC), an dem der Briefkasten Nachrichten
/// wegen der Tagesgrenze abwies.
pub const TAGESDECKEL: &str = "briefkasten.tagesdeckel";
/// Die Einstellung mit der höchsten Nummer eines Schlüssels, mit dem schon ein Brief oder eine
/// Probe ankam. Erst dann dürfen ältere private Schlüssel gehen.
pub const ANGEKOMMEN: &str = "briefkasten.angekommen";
/// So oft holt die Werkstatt im Hintergrund ab, solange die Website offen ist.
pub const ABSTAND: std::time::Duration = std::time::Duration::from_secs(30 * 60);

/// `<JJJJMMTT>T<hhmmss>Z-<16 hex>.brief`, wie `briefkasten.php` die Briefe nennt. Vergleicht Bytes:
/// Ein Name vom Server kann an jeder Stelle ein Zeichen aus mehreren Bytes tragen.
pub fn ist_brief(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() == 39
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'T'
        && b[9..15].iter().all(u8::is_ascii_digit)
        && &b[15..17] == b"Z-"
        && hex_klein(&b[17..33])
        && &b[33..] == b".brief"
}

fn hex_klein(b: &[u8]) -> bool { b.iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c)) }

/// `salz-JJJJMMTT`, `tag-JJJJMMTT` oder `deckel-JJJJMMTT` in `bremse/`: die Art und der Tag.
fn bremse_datei(name: &str) -> Option<(&str, u64)> {
    let (art, tag) = name.split_once('-')?;
    if !matches!(art, "salz" | "tag" | "deckel") || tag.len() != 8 || !tag.bytes().all(|c| c.is_ascii_digit()) { return None; }
    tag.parse().ok().map(|t| (art, t))
}

/// `JJJJMMTThh-<hex>` in `bremse/absender/`: die Stunde.
fn absender_stunde(name: &str) -> Option<u64> {
    let b = name.as_bytes();
    let stunde = b.get(..10)?;
    if !stunde.iter().all(u8::is_ascii_digit) || b.get(10) != Some(&b'-') || b.len() < 12 || !hex_klein(&b[11..]) { return None; }
    std::str::from_utf8(stunde).ok()?.parse().ok()
}

/// Unsichtbare Zeichen wie `UNSICHTBAR` in briefkasten.php: Der Briefkasten entfernt sie aus Name
/// und Betreff und lehnt Seite und E-Mail-Adresse mit ihnen ab. Ein Brief, der sie dort trägt, kam
/// nicht von ihm.
const UNSICHTBAR: &[(u32, u32)] = &[
    (0xAD, 0xAD),
    (0x34F, 0x34F),
    (0x61C, 0x61C),
    (0x115F, 0x115F),
    (0x1160, 0x1160),
    (0x17B4, 0x17B4),
    (0x17B5, 0x17B5),
    (0x180E, 0x180E),
    (0x3164, 0x3164),
    (0xFFA0, 0xFFA0),
    (0x600, 0x605),
    (0x6DD, 0x6DD),
    (0x70F, 0x70F),
    (0x890, 0x891),
    (0x8E2, 0x8E2),
    (0x200B, 0x200B),
    (0x200E, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
];

/// Steuerzeichen der Schreibrichtung wie `RICHTUNG` in briefkasten.php: Eine Nachricht verliert
/// sie dort.
const RICHTUNG: &[(u32, u32)] = &[(0x202A, 0x202E), (0x2066, 0x2069)];

fn in_bereichen(c: char, bereiche: &[(u32, u32)]) -> bool {
    let n = c as u32;
    bereiche.iter().any(|(a, z)| (*a..=*z).contains(&n))
}

/// Die Nichtzeichen von Unicode (`KEIN_TEXT` in briefkasten.php nimmt sie aus der Nachricht).
fn nichtzeichen(c: char) -> bool {
    let n = c as u32;
    (0xFDD0..=0xFDEF).contains(&n) || n & 0xFFFE == 0xFFFE
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Roh {
    art: String,
    fassung: String,
    empfangen: String,
    seite: String,
    sprache: String,
    baustein: String,
    felder: Felder,
    #[serde(default)]
    probe: Option<String>,
    #[serde(default)]
    probe_aufgabe: Option<String>,
    #[serde(default)]
    probe_nachweis: Option<String>,
    #[serde(default)]
    absender_oeffentlich: Option<bool>,
    #[serde(default)]
    zwischenserver: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Felder {
    name: String,
    email: String,
    betreff: String,
    nachricht: String,
    einwilligung: Option<bool>,
}

/// Was eine Probe der Werkstatt im Brief mitbringt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeAngaben {
    pub kennung: String,
    /// Die Rechenaufgabe, über die die Werkstatt mit unterschrieb.
    pub aufgabe: String,
    /// Die Unterschrift der Werkstatt (128 hex).
    pub nachweis: String,
    /// Sah der Briefkasten eine öffentliche Absenderadresse?
    pub absender_oeffentlich: bool,
    /// Reicht ein Zwischenserver die Adresse nur im Kopf weiter? (`None`: frühere briefkasten.php)
    pub zwischenserver: Option<bool>,
}

/// Ein geöffneter, geprüfter Brief.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Brief {
    pub fassung: String,
    pub empfangen: String,
    pub seite: String,
    pub sprache: String,
    pub baustein: String,
    pub name: String,
    pub email: String,
    pub betreff: String,
    pub nachricht: String,
    pub einwilligung: Option<bool>,
    /// Eine Probe der Werkstatt.
    pub probe: Option<ProbeAngaben>,
}

/// Ein einzeiliges Feld, wie der Briefkasten es weitergibt: ohne Steuerzeichen (auch U+0080 bis
/// U+009F) und ohne unsichtbare Zeichen.
fn einzeilig(s: &str, max: usize) -> bool { s.chars().count() <= max && !s.chars().any(|c| c.is_control() || in_bereichen(c, UNSICHTBAR)) }

/// `<unixzeit>:<32 hex>` wie die Rechenaufgabe.
fn aufgabe_form(a: &str) -> bool {
    a.split_once(':').is_some_and(|(t, h)| (9..=11).contains(&t.len()) && t.bytes().all(|c| c.is_ascii_digit()) && h.len() == 32 && hex_klein(h.as_bytes()))
}

/// Liest den Klartext eines Briefs streng und prüft jede Grenze aus `briefkasten.php` noch
/// einmal. `Err`: warum der Brief nicht gilt (ohne seinen Inhalt).
pub fn lesen(klartext: &[u8]) -> Result<Brief, &'static str> {
    let r: Roh = serde_json::from_slice(klartext).map_err(|_| "kein gültiges JSON in der erwarteten Form")?;
    let f = r.felder;
    let zeit = r.empfangen.as_bytes();
    let zeit_ok = zeit.len() == 20
        && zeit.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        });
    if r.art != "publisher-brief" { return Err("art"); }
    if r.fassung.is_empty() || r.fassung.len() > 32 || !r.fassung.bytes().all(|c| c.is_ascii_alphanumeric() || b".+-".contains(&c)) { return Err("fassung"); }
    if !zeit_ok { return Err("empfangen"); }
    if !r.seite.starts_with('/') || !einzeilig(&r.seite, 2000) { return Err("seite"); }
    if r.sprache.len() != 2 || !r.sprache.bytes().all(|c| c.is_ascii_lowercase()) { return Err("sprache"); }
    if r.baustein.is_empty() || r.baustein.len() > 100 || !r.baustein.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.:-".contains(&c)) { return Err("baustein"); }
    if !einzeilig(&f.name, 100) { return Err("name"); }
    if f.email.is_empty() || !einzeilig(&f.email, 254) || f.email.chars().any(char::is_whitespace) || !f.email.contains('@') { return Err("email"); }
    if !einzeilig(&f.betreff, 150) { return Err("betreff"); }
    let nachricht_ok = !f.nachricht.trim().is_empty()
        && f.nachricht.chars().count() <= 5000
        && !f.nachricht.chars().any(|c| (c.is_control() && c != '\n' && c != '\t') || in_bereichen(c, RICHTUNG) || nichtzeichen(c));
    if !nachricht_ok { return Err("nachricht"); }
    let probe = match (r.probe, r.probe_aufgabe, r.probe_nachweis, r.absender_oeffentlich) {
        (None, None, None, None) if r.zwischenserver.is_none() => None,
        (Some(kennung), Some(aufgabe), Some(nachweis), Some(absender_oeffentlich))
            if kennung.len() == 32 && hex_klein(kennung.as_bytes()) && aufgabe_form(&aufgabe) && nachweis.len() == 128 && hex_klein(nachweis.as_bytes()) =>
        {
            Some(ProbeAngaben { kennung, aufgabe, nachweis, absender_oeffentlich, zwischenserver: r.zwischenserver })
        }
        _ => return Err("probe"),
    };
    Ok(Brief {
        fassung: r.fassung,
        empfangen: r.empfangen,
        seite: r.seite,
        sprache: r.sprache,
        baustein: r.baustein,
        name: f.name,
        email: f.email,
        betreff: f.betreff,
        nachricht: f.nachricht,
        einwilligung: f.einwilligung,
        probe,
    })
}

/// Eine Probe der Werkstatt, die beim Abholen im Eingang lag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeFund {
    pub kennung: String,
    /// Die Nummer des Schlüssels, der sie öffnete.
    pub schluessel: i64,
    pub absender_oeffentlich: bool,
    pub zwischenserver: Option<bool>,
}

/// Was ein Abholen ergab.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bericht {
    pub zeit: String,
    /// Neue Briefe in der Werkstatt.
    pub neu: usize,
    /// Einträge, die nach `publisher/quarantaene/eingang/` wanderten: (Name, Grund).
    pub quarantaene: Vec<(String, String)>,
    /// Einträge, die gelöscht statt in die Quarantäne gelegt wurden, weil sie voll ist.
    pub quarantaene_voll: usize,
    /// Proben der Werkstatt.
    #[serde(skip)]
    pub proben: Vec<ProbeFund>,
    /// Einträge, die noch im Eingang liegen, weil Löschen oder Verschieben auf dem Server
    /// scheiterte.
    pub uebrig: usize,
    /// Briefe, die über der Grenze eines Laufs lagen und beim nächsten Abholen kommen.
    pub zurueckgestellt: usize,
    /// Der jüngste Tag (`JJJJ-MM-TT`), an dem die Tagesgrenze griff, wenn der Briefkasten das seit
    /// dem letzten Abholen meldete.
    pub tagesdeckel: Option<String>,
    /// Private Schlüssel, die der Schlüsselbund nun nicht mehr braucht.
    pub schluessel_entfernt: Vec<i64>,
}

/// `briefkasten_abholen`: holt die Briefe auf Knopfdruck ab.
pub async fn abholen_befehl(k: &crate::befehle::Kontext) -> Ergebnis<serde_json::Value> { crate::befehle::wert(abholen(&k.z).await?) }

/// Im Hintergrund (`betrieb::hintergrund_runde`): abholen, wenn je ein Briefkasten oben lag, der
/// Webspace eingerichtet ist und das letzte Abholen in diesem Prozess [`ABSTAND`] her ist; in der
/// ersten Runde nach dem Öffnen immer. `None`: nicht fällig.
pub async fn wenn_faellig(z: &Status) -> Ergebnis<Option<Bericht>> {
    static ZULETZT: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<std::path::PathBuf, std::time::Instant>>> = std::sync::OnceLock::new();
    let schluessel = z.konfig.datenbank();
    let faellig = ZULETZT.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).get(&schluessel).is_none_or(|t| t.elapsed() >= ABSTAND);
    if !faellig { return Ok(None); }
    let oben: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM briefkasten_schluessel WHERE hochgeladen IS NOT NULL AND entfernt IS NULL)").fetch_one(&z.db).await?;
    let eingerichtet = webspace::zeile(z).await?.is_some_and(|w| w.eingerichtet());
    if !oben || !eingerichtet { return Ok(None); }
    ZULETZT.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).insert(schluessel, std::time::Instant::now());
    abholen(z).await.map(Some)
}

/// Holt die Briefe ab (unter der Sperre des Webspace).
pub async fn abholen(z: &Status) -> Ergebnis<Bericht> {
    let _sperre = super::sperren(z).await;
    abholen_gesperrt(z).await
}

/// Wie [`abholen`], wenn die Sperre schon gehalten wird.
pub(crate) async fn abholen_gesperrt(z: &Status) -> Ergebnis<Bericht> {
    let beginn: String = sqlx::query_scalar("SELECT jetzt FROM uhr").fetch_one(&z.db).await?;
    let (w, s) = webspace::verbinden_eingerichtet(z).await?;
    let publisher = w.publisher_ordner.clone().unwrap_or_default();
    let r = lauf(z, &s, &publisher, &beginn).await;
    s.schliessen().await;
    let b = r?;
    if b.neu > 0 || !b.quarantaene.is_empty() || b.quarantaene_voll > 0 || b.zurueckgestellt > 0 {
        tracing::info!(neu = b.neu, quarantaene = b.quarantaene.len(), quarantaene_voll = b.quarantaene_voll, zurueckgestellt = b.zurueckgestellt, "Briefkasten abgeholt");
    }
    crate::db::einstellung_setzen(&z.db, EINSTELLUNG, &serde_json::to_value(&b)?).await?;
    Ok(b)
}

/// Was ein Lauf mit den Einträgen des Eingangs tut.
#[derive(Debug, Default, PartialEq, Eq)]
struct Auswahl {
    /// Gewöhnliche Dateien bis [`BRIEF_MAX`], ältere zuerst.
    briefe: Vec<String>,
    /// Unter dem Namen eines Briefs etwas anderes: (Name, Art, Größe, Grund).
    fremd: Vec<(String, Art, u64, &'static str)>,
    /// Über der Grenze eines Laufs: bleibt fürs nächste Mal.
    zurueckgestellt: usize,
}

/// Wählt aus dem Eingang, was dieser Lauf nimmt: in der Folge der Namen (der älteste Brief
/// zuerst) höchstens [`LAUF_BRIEFE`] Einträge und [`LAUF_BYTES`] zu lesende Bytes. Was schon in der
/// Werkstatt ist, muss nur noch gelöscht werden und kostet keine Bytes.
fn auswaehlen(mut eintraege: Vec<Eintrag>, erledigt: &BTreeSet<String>) -> Auswahl {
    eintraege.retain(|e| ist_brief(&e.name));
    eintraege.sort_by(|a, b| a.name.cmp(&b.name));
    let mut a = Auswahl::default();
    let mut bytes = 0u64;
    let mut voll = false;
    for e in eintraege {
        if voll || a.briefe.len() + a.fremd.len() >= LAUF_BRIEFE {
            a.zurueckgestellt += 1;
            continue;
        }
        match e.art {
            Art::Datei if e.groesse <= BRIEF_MAX => {
                if !erledigt.contains(&e.name) {
                    if bytes + e.groesse > LAUF_BYTES {
                        voll = true;
                        a.zurueckgestellt += 1;
                        continue;
                    }
                    bytes += e.groesse;
                }
                a.briefe.push(e.name);
            }
            Art::Datei => a.fremd.push((e.name, e.art, e.groesse, "größer, als ein Brief sein kann")),
            Art::Verknuepfung => a.fremd.push((e.name, e.art, e.groesse, "eine Verknüpfung, kein Brief")),
            Art::Ordner | Art::Anderes => a.fremd.push((e.name, e.art, e.groesse, "keine gewöhnliche Datei (etwa ein Ordner)")),
        }
    }
    a
}

async fn lauf(z: &Status, s: &Sftp, publisher: &str, beginn: &str) -> Ergebnis<Bericht> {
    let mut b = Bericht { zeit: beginn.to_string(), ..Bericht::default() };
    // Was schon in der Werkstatt ist, muss nur noch auf dem Server weg.
    let erledigt: BTreeSet<String> = sqlx::query_scalar("SELECT datei FROM eingang_erledigt UNION SELECT datei FROM briefe").fetch_all(&z.db).await?.into_iter().collect();
    let auswahl = auswaehlen(s.auflisten(publisher, EINGANG).await?, &erledigt);
    b.zurueckgestellt = auswahl.zurueckgestellt;

    // Was unter dem Namen eines Briefs kein Brief ist, zählte sonst still mit, und alte Schlüssel
    // gingen nie.
    let mut quarantaene = None;
    for (name, art, groesse, grund) in &auswahl.fremd {
        beiseite(s, publisher, &mut quarantaene, (name, *art, *groesse), grund, &mut b).await;
    }

    let mut schluessel = Vec::new();
    if auswahl.briefe.iter().any(|n| !erledigt.contains(n)) {
        let nummern: Vec<i64> = sqlx::query_scalar("SELECT nummer FROM briefkasten_schluessel WHERE entfernt IS NULL ORDER BY nummer DESC").fetch_all(&z.db).await?;
        for n in nummern {
            if let Some(k) = super::briefkasten::privat(z, n).await? { schluessel.push((n, k)); }
        }
    }

    let mut angekommen: Option<i64> = None;
    for name in auswahl.briefe {
        let rel = format!("{EINGANG}/{name}");
        if !erledigt.contains(&name) {
            // Ein Brief, der sich nicht lesen lässt (Rechte, inzwischen verschwunden oder
            // ausgetauscht), hält die neueren nicht auf: Er bleibt liegen und zählt als übrig.
            // Nur die abgelaufene Frist der Verbindung beendet den Lauf, denn danach scheitert
            // jede weitere Anfrage genauso.
            let versiegelt = match s.lesen(publisher, &rel, BRIEF_MAX).await {
                Ok(v) => v,
                Err(f) if f.code == "webspace_zeit" => return Err(f),
                Err(f) => {
                    tracing::warn!("Briefkasten: {name:?} ließ sich nicht lesen und bleibt liegen: {}", f.text);
                    b.uebrig += 1;
                    continue;
                }
            };
            let geoeffnet = schluessel.iter().find_map(|(n, k)| k.unseal(&versiegelt).ok().map(|t| (*n, k, Zeroizing::new(t))));
            let gelesen = match &geoeffnet {
                None => Err("mit keinem Schlüssel zu öffnen"),
                // Eine Probe zählt nur mit der Unterschrift der Werkstatt; sonst wäre sie ein
                // Brief, den niemand sieht.
                Some((n, k, t)) => lesen(t).and_then(|br| match &br.probe {
                    Some(p) if !super::briefkasten::probe_nachweis_gilt(k, &p.kennung, &p.aufgabe, &p.nachweis) => Err("Probe ohne gültige Unterschrift von Publisher"),
                    _ => Ok((*n, br)),
                }),
            };
            match gelesen {
                Ok((nummer, brief)) => {
                    let mut tx = crate::db::schreiben(&z.db).await?;
                    if let Some(p) = brief.probe {
                        b.proben.push(ProbeFund { kennung: p.kennung, schluessel: nummer, absender_oeffentlich: p.absender_oeffentlich, zwischenserver: p.zwischenserver });
                    } else {
                        let id = uuid::Uuid::new_v4();
                        sqlx::query(crate::db::sql!(
                            "INSERT INTO briefe (id, datei, empfangen, seite, sprache, baustein, name, email, betreff, nachricht, einwilligung, schluessel, fassung, abgeholt) \
                             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, {})",
                            crate::db::JETZT
                        ))
                        .bind(id.as_bytes().as_slice())
                        .bind(&name)
                        .bind(&brief.empfangen)
                        .bind(&brief.seite)
                        .bind(&brief.sprache)
                        .bind(&brief.baustein)
                        .bind(&brief.name)
                        .bind(&brief.email)
                        .bind(&brief.betreff)
                        .bind(&brief.nachricht)
                        .bind(brief.einwilligung)
                        .bind(nummer)
                        .bind(&brief.fassung)
                        .execute(&mut *tx)
                        .await?;
                        b.neu += 1;
                    }
                    sqlx::query("INSERT INTO eingang_erledigt (datei) VALUES ($1) ON CONFLICT DO NOTHING").bind(&name).execute(&mut *tx).await?;
                    tx.commit().await?;
                    angekommen = angekommen.max(Some(nummer));
                }
                Err(grund) => {
                    beiseite(s, publisher, &mut quarantaene, (&name, Art::Datei, versiegelt.len() as u64), grund, &mut b).await;
                    continue;
                }
            }
        }
        // In der Werkstatt: auf dem Server löschen, dann vergessen.
        match s.loeschen(publisher, &rel).await {
            Ok(_) => {
                sqlx::query("DELETE FROM eingang_erledigt WHERE datei = $1").bind(&name).execute(&z.db).await?;
            }
            Err(f) => {
                tracing::warn!("Briefkasten: {name} ließ sich auf dem Server nicht löschen: {}", f.text);
                b.uebrig += 1;
            }
        }
    }
    if let Some(n) = angekommen { angekommen_merken(z, n).await?; }

    // Die Bremse räumt der Briefkasten bei jeder Anfrage selbst auf; kommt lange keine, tut es
    // die Werkstatt. Ein Fehler hier hält das Abholen nicht auf.
    if let Err(f) = bremse_aufraeumen(z, s, publisher, &mut b).await {
        tracing::warn!("Briefkasten: publisher/bremse/ ließ sich nicht aufräumen: {}", f.text);
    }

    // Ist der Eingang leer, liegt der neue Schlüssel schon oben und kam mit ihm schon etwas an,
    // braucht es die alten nicht mehr (docs/SICHERHEIT.md › 7.5).
    if b.uebrig == 0 && b.zurueckgestellt == 0 {
        let rest = s.auflisten(publisher, EINGANG).await?.into_iter().filter(|e| ist_brief(&e.name)).count();
        if rest == 0 { b.schluessel_entfernt = alte_entfernen(z, beginn).await?; }
    }
    Ok(b)
}

/// Legt einen Eintrag des Eingangs beiseite: in die Quarantäne, solange sie unter ihrer Grenze
/// bleibt (`rename` verschiebt eine Verknüpfung selbst, nicht ihr Ziel), sonst gelöscht. Ein Fehler
/// hält das Abholen nicht auf; der Eintrag bleibt liegen und zählt als übrig.
async fn beiseite(s: &Sftp, publisher: &str, q: &mut Option<(usize, u64)>, (name, art, groesse): (&str, Art, u64), grund: &str, b: &mut Bericht) {
    let rel = format!("{EINGANG}/{name}");
    if q.is_none() {
        match s.auflisten(publisher, QUARANTAENE).await {
            Ok(l) => *q = Some((l.len(), l.iter().map(|e| e.groesse).sum())),
            Err(f) => {
                tracing::warn!("Briefkasten: Die Quarantäne lässt sich nicht lesen ({}); {name} bleibt im Eingang.", f.text);
                b.uebrig += 1;
                return;
            }
        }
    }
    let Some((anzahl, bytes)) = q.as_mut() else { return };
    if *anzahl < QUARANTAENE_MAX && bytes.saturating_add(groesse) <= QUARANTAENE_BYTES {
        let verschoben = match frei_in_quarantaene(s, publisher, name).await {
            Ok(ziel) => s.verschieben((publisher, &rel), (publisher, &ziel), 0o700).await,
            Err(f) => Err(f),
        };
        match verschoben {
            Ok(()) => {
                *anzahl += 1;
                *bytes += groesse;
                tracing::warn!("Briefkasten: {name} in die Quarantäne ({grund})");
                b.quarantaene.push((name.to_string(), grund.to_string()));
            }
            Err(f) => {
                tracing::warn!("Briefkasten: {name} ließ sich nicht in die Quarantäne legen ({}); er bleibt im Eingang.", f.text);
                b.uebrig += 1;
            }
        }
    } else if art != Art::Ordner {
        // Die Quarantäne ist voll: Wer mit dem öffentlichen Schlüssel den Eingang füllt, füllt sonst
        // den Webspace. Ein Ordner bleibt, weil ihn nur jemand mit SFTP-Zugang anlegen kann.
        match s.loeschen(publisher, &rel).await {
            Ok(_) => {
                tracing::warn!("Briefkasten: Die Quarantäne ist voll; {name} ist gelöscht ({grund}).");
                b.quarantaene_voll += 1;
            }
            Err(f) => {
                tracing::warn!("Briefkasten: {name} ließ sich nicht löschen ({}).", f.text);
                b.uebrig += 1;
            }
        }
    } else {
        tracing::warn!("Briefkasten: Die Quarantäne ist voll; der Ordner {name} bleibt im Eingang.");
        b.uebrig += 1;
    }
}

/// Ein freier Name in der Quarantäne: der des Eintrags, und liegt dort schon einer, mit Zufall.
async fn frei_in_quarantaene(s: &Sftp, publisher: &str, name: &str) -> Ergebnis<String> {
    let ziel = format!("{QUARANTAENE}/{name}");
    if s.art(&verbindung::verbinden_pfad(publisher, &ziel)?).await?.is_none() { return Ok(ziel); }
    use rand::RngCore;
    let mut z = [0u8; 4];
    rand::rngs::OsRng.fill_bytes(&mut z);
    Ok(format!("{ziel}.{}", hex::encode(z)))
}

/// Räumt `publisher/bremse/` mit auf (docs/SICHERHEIT.md › 7.3): Salz und Tageszähler, die
/// älter als gestern sind (die Uhr des Servers geht nicht genau wie die der Werkstatt), und
/// Absender, die älter als zwei Stunden sind. `deckel-<Tag>` heißt, der Briefkasten wies an diesem
/// Tag Nachrichten wegen der Tagesgrenze ab: Die Werkstatt merkt sich den Tag ([`TAGESDECKEL`]),
/// dann löscht sie die Datei.
async fn bremse_aufraeumen(z: &Status, s: &Sftp, publisher: &str, b: &mut Bericht) -> Ergebnis<()> {
    let jetzt = crate::zeit::Zeitpunkt::jetzt().unix_sekunden();
    let als_zahl = |sekunden: i64, muster: &str| crate::zeit::Zeitpunkt::aus_unix_sekunden(sekunden).and_then(|t| t.formatieren(muster).parse::<u64>().ok()).unwrap_or(0);
    let gestern = als_zahl(jetzt - 86_400, "%Y%m%d");
    let vor_zwei_stunden = als_zahl(jetzt - 2 * 3_600, "%Y%m%d%H");
    let mut weg = Vec::new();
    let mut deckel: Option<u64> = None;
    for e in s.auflisten(publisher, BREMSE).await? {
        if e.art != Art::Datei { continue; }
        match bremse_datei(&e.name) {
            Some(("deckel", t)) => {
                deckel = deckel.max(Some(t));
                weg.push(format!("{BREMSE}/{}", e.name));
            }
            Some((_, t)) if t < gestern => weg.push(format!("{BREMSE}/{}", e.name)),
            _ => {}
        }
    }
    for e in s.auflisten(publisher, &format!("{BREMSE}/absender")).await? {
        if e.art == Art::Datei && absender_stunde(&e.name).is_some_and(|h| h < vor_zwei_stunden) { weg.push(format!("{BREMSE}/absender/{}", e.name)); }
    }
    if let Some(t) = deckel {
        let tag = format!("{:04}-{:02}-{:02}", t / 10_000, t / 100 % 100, t % 100);
        let bisher = crate::db::einstellung(&z.db, TAGESDECKEL).await?.and_then(|v| v.as_str().map(str::to_string));
        if bisher.as_deref().is_none_or(|d| d < tag.as_str()) { crate::db::einstellung_setzen(&z.db, TAGESDECKEL, &serde_json::json!(tag)).await?; }
        tracing::warn!("Briefkasten: Am {tag} wies die Tagesgrenze Nachrichten ab.");
        b.tagesdeckel = Some(tag);
    }
    for rel in weg {
        if let Err(f) = s.loeschen(publisher, &rel).await { tracing::warn!("Briefkasten: {rel} ließ sich nicht löschen: {}", f.text); }
    }
    Ok(())
}

/// Merkt sich, dass mit dem Schlüssel `nummer` etwas ankam (nur nach oben).
async fn angekommen_merken(z: &Status, nummer: i64) -> Ergebnis<()> {
    let bisher = crate::db::einstellung(&z.db, ANGEKOMMEN).await?.and_then(|v| v.as_i64()).unwrap_or(0);
    if nummer > bisher { crate::db::einstellung_setzen(&z.db, ANGEKOMMEN, &serde_json::json!(nummer)).await?; }
    Ok(())
}

/// Entfernt die privaten Teile abgelöster Schlüssel, wenn der gültige vor `beginn` hochgeladen
/// wurde und schon ein Brief oder eine Probe mit ihm ankam. Erst dann antwortet auf dem Webspace
/// sicher die neue `briefkasten.php` und nicht noch eine ältere aus einem Zwischenspeicher von PHP,
/// die weiter mit dem alten Schlüssel verschlüsselt.
async fn alte_entfernen(z: &Status, beginn: &str) -> Ergebnis<Vec<i64>> {
    let gueltig: Option<(i64, Option<String>)> = sqlx::query_as("SELECT nummer, hochgeladen FROM briefkasten_schluessel WHERE abgeloest IS NULL ORDER BY nummer DESC LIMIT 1").fetch_optional(&z.db).await?;
    let Some((nummer, Some(oben))) = gueltig else { return Ok(Vec::new()) };
    if oben.as_str() > beginn { return Ok(Vec::new()); }
    let angekommen = crate::db::einstellung(&z.db, ANGEKOMMEN).await?.and_then(|v| v.as_i64()).unwrap_or(0);
    if angekommen < nummer { return Ok(Vec::new()); }
    let alte: Vec<i64> = sqlx::query_scalar("SELECT nummer FROM briefkasten_schluessel WHERE abgeloest IS NOT NULL AND entfernt IS NULL").fetch_all(&z.db).await?;
    let website = webspace::website(z).await?;
    for n in &alte {
        z.konfig.schluesselbund.entfernen(website, &super::briefkasten::schluessel_name(*n)).await?;
        sqlx::query(crate::db::sql!("UPDATE briefkasten_schluessel SET entfernt = {} WHERE nummer = $1", crate::db::JETZT)).bind(n).execute(&z.db).await?;
    }
    Ok(alte)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brief(json: serde_json::Value) -> Vec<u8> {
        let mut t = serde_json::to_vec(&json).unwrap();
        t.resize(1024, b' ');
        t
    }

    fn gut() -> serde_json::Value {
        serde_json::json!({
            "art": "publisher-brief", "fassung": "1.0.0", "empfangen": "2026-12-05T10:00:00Z", "seite": "/kontakt/", "sprache": "de", "baustein": "k-1",
            "felder": { "name": "Alex", "email": "alex@example.org", "betreff": "", "nachricht": "Hallo\nWelt", "einwilligung": null },
        })
    }

    const NAME: &str = "20261205T100000Z-0123456789abcdef.brief";

    #[test]
    fn namen_im_eingang() {
        assert!(ist_brief(NAME));
        for falsch in ["20261205T100000Z-0123456789ABCDEF.brief", ".0123.tmp", "20261205T100000Z-0123456789abcdef.brief.tmp", "../x.brief", "20261205T1000Z-0123456789abcdef.brief"] {
            assert!(!ist_brief(falsch), "{falsch}");
        }
    }

    /// Ein Name vom Server mit Zeichen aus mehreren Bytes an jeder Stelle: nie ein Brief, nie ein
    /// Absturz (früher schnitt `&name[15..17]` mitten in ein Zeichen).
    #[test]
    fn namen_mit_zeichen_aus_mehreren_bytes() {
        for zeichen in ["ä", "€", "😀", "\u{0}", "\u{202E}"] {
            for i in 0..NAME.len() {
                for laenge in [39, 38, 40, 41] {
                    let mut n = String::from(&NAME[..i]);
                    n.push_str(zeichen);
                    for c in NAME[i..].chars() {
                        if n.len() >= laenge { break; }
                        n.push(c);
                    }
                    assert!(!ist_brief(&n), "{n:?}");
                    let _ = bremse_datei(&n);
                    let _ = absender_stunde(&n);
                }
            }
        }
        for name in ["salz-2026120ä", "tag-ä", "deckel-€€€€€€€€", "2026120510-ä", "202612051ä-abcd", "ä", "", "-", "salz-"] {
            assert_eq!(bremse_datei(name), None, "{name}");
            assert_eq!(absender_stunde(name), None, "{name}");
        }
    }

    #[test]
    fn namen_in_der_bremse() {
        assert_eq!(bremse_datei("salz-20261205"), Some(("salz", 20261205)));
        assert_eq!(bremse_datei("tag-20261205"), Some(("tag", 20261205)));
        assert_eq!(bremse_datei("deckel-20261205"), Some(("deckel", 20261205)));
        for falsch in ["sperre", "benachrichtigt", "salz-2026120", "salz-202612055", "anders-20261205", "salz-2026-1205", ".salz-20261205.tmp"] {
            assert_eq!(bremse_datei(falsch), None, "{falsch}");
        }
        assert_eq!(absender_stunde("2026120510-abcd"), Some(2026120510));
        assert_eq!(absender_stunde(&format!("2026120510-{}", "a".repeat(64))), Some(2026120510), "Namen früherer Fassungen");
        for falsch in ["2026120510-", "2026120510-ABCD", "202612051-abcd", "2026120510abcd", ".0123456789abcdef.tmp"] {
            assert_eq!(absender_stunde(falsch), None, "{falsch}");
        }
    }

    /// `UNSICHTBAR` und `RICHTUNG` stehen gleich in briefkasten.php und hier: Was der Briefkasten
    /// durchlässt, nimmt die Werkstatt an.
    #[test]
    fn unsichtbare_zeichen_wie_im_briefkasten() {
        fn aus_php(name: &str) -> Vec<(u32, u32)> {
            let vorlage = super::super::briefkasten::VORLAGE;
            let anfang = vorlage.find(&format!("\nconst {name} = ")).unwrap_or_else(|| panic!("{name} fehlt"));
            let rest = &vorlage[anfang..];
            let rest = &rest[..rest.find("]';").unwrap()];
            let mut aus = Vec::new();
            let mut teile = rest.split("\\x{").skip(1).peekable();
            while let Some(t) = teile.next() {
                let (hex, danach) = t.split_once('}').unwrap();
                let a = u32::from_str_radix(hex, 16).unwrap();
                let z = if danach.starts_with('-') { u32::from_str_radix(teile.next().unwrap().split_once('}').unwrap().0, 16).unwrap() } else { a };
                aus.push((a, z));
            }
            aus
        }
        assert_eq!(aus_php("UNSICHTBAR"), UNSICHTBAR);
        assert_eq!(aus_php("RICHTUNG"), RICHTUNG);
        assert!(RICHTUNG.iter().all(|(a, z)| (*a..=*z).all(|n| char::from_u32(n).is_some_and(|c| in_bereichen(c, UNSICHTBAR)))), "Seite und einzeilige Felder schließen die Schreibrichtung ein");
        for bleibt in ['\u{200C}', '\u{200D}', '\u{FE0F}', '\u{E0067}', '\u{180B}'] {
            assert!(!in_bereichen(bleibt, UNSICHTBAR), "{bleibt:?} brauchen Schriften und Emoji");
        }
    }

    #[test]
    fn streng_gelesen() {
        let b = lesen(&brief(gut())).unwrap();
        assert_eq!((b.name.as_str(), b.nachricht.as_str(), b.einwilligung, b.probe), ("Alex", "Hallo\nWelt", None, None));
        let mut mehr = gut();
        mehr["felder"]["anhang"] = "x".into();
        assert!(lesen(&brief(mehr)).is_err(), "unbekannte Felder");
        for (pfad, wert) in [
            ("art", serde_json::json!("anders")),
            ("seite", serde_json::json!("kontakt")),
            ("seite", serde_json::json!("/a\u{85}b")),
            ("seite", serde_json::json!("/a\u{200B}b")),
            ("sprache", serde_json::json!("DE")),
            ("baustein", serde_json::json!("a b")),
            ("empfangen", serde_json::json!("2026-12-05 10:00:00")),
            ("empfangen", serde_json::json!("2026-12-05T10:00:0äZ")),
        ] {
            let mut v = gut();
            v[pfad] = wert;
            assert!(lesen(&brief(v)).is_err(), "{pfad}");
        }
        for (feld, wert) in [
            ("name", "a\nb".to_string()),
            ("name", "x".repeat(101)),
            ("name", "Kim\u{AD}".into()),
            ("name", "\u{202E}Kim".into()),
            ("email", "kein at".into()),
            ("email", "a@b\u{3164}.example.org".into()),
            ("betreff", "a\u{7}".into()),
            ("betreff", "a\u{9C}".into()),
            ("betreff", "\u{FEFF}a".into()),
            ("nachricht", " ".into()),
            ("nachricht", "x".repeat(5001)),
            ("nachricht", "a\u{1b}[31m".into()),
            ("nachricht", "a\u{202E}b".into()),
            ("nachricht", "a\u{2066}b".into()),
            ("nachricht", "a\u{FFFF}".into()),
        ] {
            let mut v = gut();
            v["felder"][feld] = wert.clone().into();
            assert!(lesen(&brief(v)).is_err(), "{feld}: {wert:?}");
        }
        // Was der Briefkasten in der Nachricht lässt, gilt auch hier.
        let mut v = gut();
        v["felder"]["nachricht"] = "\u{05E9}\u{05DC}\u{05D5}\u{05DD}\u{200F} \u{1F469}\u{200D}\u{1F4BB}\tx".into();
        v["felder"]["betreff"] = "\u{1F469}\u{200D}\u{1F4BB}".into();
        assert!(lesen(&brief(v)).is_ok(), "RLM, ZWJ und Tabulator bleiben");
    }

    #[test]
    fn proben_gelesen() {
        let mut probe = gut();
        probe["probe"] = "0123456789abcdef0123456789abcdef".into();
        probe["probe_aufgabe"] = "1764930000:0123456789abcdef0123456789abcdef".into();
        probe["probe_nachweis"] = "ab".repeat(64).into();
        probe["absender_oeffentlich"] = false.into();
        let p = lesen(&brief(probe.clone())).unwrap().probe.unwrap();
        assert_eq!((p.kennung.as_str(), p.absender_oeffentlich, p.zwischenserver), ("0123456789abcdef0123456789abcdef", false, None));
        probe["zwischenserver"] = true.into();
        assert_eq!(lesen(&brief(probe.clone())).unwrap().probe.unwrap().zwischenserver, Some(true));
        for (feld, wert) in [
            ("probe_nachweis", serde_json::Value::Null),
            ("probe_nachweis", "ab".repeat(63).into()),
            ("probe_aufgabe", "17649:0123".into()),
            ("probe", "0123456789ABCDEF0123456789ABCDEF".into()),
            ("absender_oeffentlich", serde_json::Value::Null),
        ] {
            let mut v = probe.clone();
            v[feld] = wert;
            assert!(lesen(&brief(v)).is_err(), "{feld}");
        }
        let mut halb = gut();
        halb["probe"] = "0123456789abcdef0123456789abcdef".into();
        assert!(lesen(&brief(halb)).is_err());
        let mut nur = gut();
        nur["zwischenserver"] = false.into();
        assert!(lesen(&brief(nur)).is_err(), "ohne Probe kein Zwischenserver");
    }

    fn eintrag(name: &str, art: Art, groesse: u64) -> Eintrag { Eintrag { name: name.into(), art, groesse } }

    fn name(i: usize) -> String { format!("20261205T100000Z-{i:016x}.brief") }

    #[test]
    fn auswahl_mit_grenzen() {
        // Fremdes zählt nicht, anderes unter dem Namen eines Briefs kommt in die Quarantäne.
        let a = auswaehlen(
            vec![
                eintrag(&name(3), Art::Datei, 2048),
                eintrag("notiz.txt", Art::Datei, 10),
                eintrag(&name(1), Art::Verknuepfung, 0),
                eintrag(&name(2), Art::Datei, BRIEF_MAX + 1),
                eintrag(&name(4), Art::Ordner, 4096),
                eintrag(&name(0), Art::Datei, BRIEF_MAX),
            ],
            &BTreeSet::new(),
        );
        assert_eq!(a.briefe, [name(0), name(3)], "älteste zuerst");
        assert_eq!(a.fremd.iter().map(|f| (f.0.clone(), f.1)).collect::<Vec<_>>(), [(name(1), Art::Verknuepfung), (name(2), Art::Datei), (name(4), Art::Ordner)]);
        assert_eq!(a.zurueckgestellt, 0);

        // Höchstens LAUF_BRIEFE Einträge.
        let viele: Vec<Eintrag> = (0..LAUF_BRIEFE + 5).rev().map(|i| eintrag(&name(i), Art::Datei, 1024)).collect();
        let a = auswaehlen(viele, &BTreeSet::new());
        assert_eq!((a.briefe.len(), a.zurueckgestellt), (LAUF_BRIEFE, 5));
        assert_eq!(a.briefe.last(), Some(&name(LAUF_BRIEFE - 1)));

        // Höchstens LAUF_BYTES zu lesen; was schon in der Werkstatt ist, kostet nichts.
        let gross: Vec<Eintrag> = (0..400).map(|i| eintrag(&name(i), Art::Datei, BRIEF_MAX)).collect();
        let erledigt: BTreeSet<String> = (0..10).map(name).collect();
        let a = auswaehlen(gross, &erledigt);
        let passen = (LAUF_BYTES / BRIEF_MAX) as usize;
        assert_eq!((a.briefe.len(), a.zurueckgestellt), (passen + 10, 400 - passen - 10));
    }
}
