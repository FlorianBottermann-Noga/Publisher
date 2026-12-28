//! Die Probe des Briefkastens (docs/UMBAU.md › 12.3 „Briefkasten im Bau“, docs/SICHERHEIT.md › 7).
//!
//! Die Werkstatt schreibt dem Briefkasten auf dem Webspace wie ein Besucher: Rechenaufgabe,
//! `Origin` der Website, alle Felder des Formulars, eine Kennung `probe` und ihre Unterschrift
//! über Kennung und Aufgabe (`probe_nachweis`, docs/SICHERHEIT.md › 7.6). Nur mit ihr gilt eine
//! Probe als Probe: Sie zählt nicht zur Tagesgrenze und schickt keine E-Mail. Dann holt die
//! Werkstatt den Eingang ab; erst wenn die Probe dort liegt und sich mit dem gültigen Schlüssel
//! öffnen lässt, gilt der Briefkasten als bereit (`webspace.briefkasten_bereit`) und die Seiten
//! zeigen das Formular.
//!
//! Drei Ausgänge:
//! - **bestanden**: Das Formular nimmt an. Sah der Briefkasten eine private Absenderadresse, oder
//!   reicht ein Zwischenserver die Adresse des Besuchers nur im Kopf weiter, trifft die Bremse je
//!   Absender alle Besucher zugleich; die Selbstprüfung zeigt das gelb.
//! - **gescheitert**: Der Briefkasten kann auf diesem Webspace nicht annehmen (PHP läuft nicht,
//!   `sodium` fehlt, `publisher/` ist nicht beschreibbar, die Adresse passt nicht). Das Formular ist
//!   wieder aus. Liefert der Server `briefkasten.php` als Text aus, statt PHP auszuführen, bleibt
//!   die Datei aus dem Bau, bis eine Probe auf Knopfdruck es erneut versucht: Sonst läge die Adresse
//!   für Benachrichtigungen offen.
//! - **offen**: Nichts Sicheres (keine Verbindung, Bremse, Eingang voll, noch eine ältere
//!   `briefkasten.php` im Zwischenspeicher von PHP). Am Formular ändert sich nichts; das nächste
//!   Hochladen versucht es wieder.
//!
//! Sie läuft nach einem Hochladen, wenn `briefkasten.php` anders ist als bei der letzten Probe,
//! und auf Knopfdruck (`briefkasten_probe`). Ändert sich dadurch, ob das Formular annimmt, baut die
//! Werkstatt die Website neu und lädt sie noch einmal hoch.
//!
//! Liegt `publisher/` im Web-Ordner, prüft sie dabei auch, ob der Server es sperrt
//! ([`sperre_pruefen`]); erst dann kommt `briefkasten.php` in den Bau.

use super::pruefung::{Abruf, Netz};
use super::{abholen, briefkasten, webspace};
use crate::fehler::{Ergebnis, Fehler};
use crate::statik::{self, AUSGABE, HOCHGELADEN};
use crate::web::Status;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Die Einstellung mit der letzten Probe.
pub const EINSTELLUNG: &str = "briefkasten.probe";
/// Die Adresse, von der die Probe kommt (`.invalid` gibt es nie).
pub const ABSENDER: &str = "probe@publisher.invalid";
/// Was eine Probe schreibt, immer gleich: `briefkasten.php` nimmt als Probe nichts anderes an
/// (`PROBE_FELDER` dort), so trägt eine mitgelesene Probe keine andere Nachricht.
pub const PROBE_FELDER: [(&str, &str); 7] = [
    ("name", "Werkstatt"),
    ("email", ABSENDER),
    ("betreff", "Probe"),
    ("nachricht", "Probe der Werkstatt: Diese Nachricht prüft den Briefkasten und wird gleich wieder abgeholt."),
    ("einwilligung", "ja"),
    ("seite", "/"),
    ("baustein", "probe"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ausgang {
    Bestanden,
    Gescheitert,
    Offen,
}

/// Das Ergebnis einer Probe.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub zeit: String,
    /// SHA-256 der geprüften `briefkasten.php`.
    pub sha256: String,
    pub ausgang: Ausgang,
    /// Kurz, für Programme: `angenommen`, `kein_php`, `methode`, `einrichtung`, `herkunft`, …
    pub grund: String,
    /// Ein Satz für die Oberfläche: was geschah und was zu tun ist.
    pub text: String,
    /// Sah der Briefkasten eine öffentliche Absenderadresse? (nur wenn bestanden)
    pub absender_oeffentlich: Option<bool>,
    /// Reicht ein Zwischenserver die Adresse des Besuchers nur in einem Kopf weiter? (nur wenn
    /// bestanden; `None` bei Proben früherer Fassungen)
    #[serde(default)]
    pub zwischenserver: Option<bool>,
}

impl Probe {
    /// Bestanden, aber die Bremse je Absender sieht nicht die Besucher, sondern einen
    /// Zwischenserver: Die Selbstprüfung zeigt das gelb.
    pub fn mit_vorbehalt(&self) -> bool { self.ausgang == Ausgang::Bestanden && (self.absender_oeffentlich == Some(false) || self.zwischenserver == Some(true)) }
}

/// Die letzte Probe, wenn es eine gibt.
pub async fn letzte(z: &Status) -> Ergebnis<Option<Probe>> {
    Ok(crate::db::einstellung(&z.db, EINSTELLUNG).await?.and_then(|v| serde_json::from_value(v).ok()))
}

/// Liefert der Webspace `briefkasten.php` als Text aus? Dann bleibt sie aus dem Bau.
pub async fn ohne_php(z: &Status) -> Ergebnis<bool> { Ok(letzte(z).await?.is_some_and(|p| p.grund == "kein_php")) }

// ------------------------------------------------------------ Rechenaufgabe

/// Null-Bits am Anfang eines Hashwerts.
pub fn null_bits(h: &[u8]) -> u32 {
    let mut n = 0;
    for b in h {
        n += b.leading_zeros();
        if *b != 0 { break; }
    }
    n
}

/// Die Lösung der Rechenaufgabe wie im Browser (`briefkasten.js`): die kleinste Zahl, für die
/// SHA-256(`aufgabe:loesung`) mit `schwierigkeit` Null-Bits beginnt.
pub fn loesen(aufgabe: &str, schwierigkeit: u32) -> u64 {
    use sha2::{Digest, Sha256};
    let mut l = 0u64;
    loop {
        let mut h = Sha256::new();
        h.update(aufgabe.as_bytes());
        h.update(b":");
        h.update(l.to_string().as_bytes());
        if null_bits(&h.finalize()) >= schwierigkeit { return l; }
        l += 1;
    }
}

fn unixzeit() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

fn zufall(n: usize) -> String {
    use rand::RngCore;
    let mut b = vec![0u8; n];
    rand::rngs::OsRng.fill_bytes(&mut b);
    hex::encode(b)
}

/// `application/x-www-form-urlencoded`, wie ein Browser es schickt.
pub fn formular(felder: &[(&str, &str)]) -> String {
    fn kodieren(s: &str, aus: &mut String) {
        for b in s.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'*' => aus.push(b as char),
                b' ' => aus.push('+'),
                _ => aus.push_str(&format!("%{b:02X}")),
            }
        }
    }
    let mut aus = String::new();
    for (i, (n, w)) in felder.iter().enumerate() {
        if i > 0 { aus.push('&'); }
        kodieren(n, &mut aus);
        aus.push('=');
        kodieren(w, &mut aus);
    }
    aus
}

// ------------------------------------------------------------ Probe

/// Was der Briefkasten auf eine Anfrage sagte: Status und `ergebnis` aus dem JSON, bei einem
/// Fehler dessen `grund` (`{"ergebnis": "fehler", "grund": …}`).
fn ergebnis(a: &Abruf) -> Option<(u16, String, Value)> {
    let Abruf::Antwort { status, koerper, .. } = a else { return None };
    let j: Value = serde_json::from_slice(koerper).ok()?;
    let e = match j.get("ergebnis")?.as_str()? {
        "fehler" => j.get("grund")?.as_str()?,
        e => e,
    };
    Some((*status, e.to_string(), j))
}

fn ohne_verbindung(a: &Abruf) -> Option<String> {
    match a {
        Abruf::Antwort { .. } => None,
        Abruf::Zertifikat(t) => Some(format!("Das Zertifikat der Website ist nicht gültig ({t}).")),
        Abruf::Keine(_) => Some("Die Website ist gerade nicht erreichbar.".into()),
        Abruf::Zeit => Some("Die Website antwortete nicht rechtzeitig.".into()),
    }
}

struct Ziel {
    netz: Netz,
    https: bool,
    herkunft: String,
    sprache: String,
    php: String,
}

/// Die Probe unter der Sperre des Webspace. Merkt sich das Ergebnis; `Ok(None)`, wenn auf dem
/// Webspace kein Briefkasten liegt.
pub(crate) async fn probe_gesperrt(z: &Status) -> Ergebnis<Option<Probe>> {
    let Some(ziel) = ziel(z).await? else { return Ok(None) };
    let sha256 = statik::sha256(ziel.php.as_bytes());
    let (ausgang, grund, text, absender) = durchfuehren(z, &ziel).await?;
    let (absender_oeffentlich, zwischenserver) = absender.map_or((None, None), |(o, zs)| (Some(o), zs));
    let p = Probe { zeit: crate::zeit::Zeitpunkt::jetzt().rfc3339_millis(), sha256, ausgang, grund, text, absender_oeffentlich, zwischenserver };
    match p.ausgang {
        Ausgang::Bestanden => tracing::info!("Briefkasten: Probe bestanden"),
        Ausgang::Gescheitert => tracing::warn!("Briefkasten: Probe gescheitert ({})", p.grund),
        Ausgang::Offen => tracing::info!("Briefkasten: Probe offen ({})", p.grund),
    }
    crate::db::einstellung_setzen(&z.db, EINSTELLUNG, &serde_json::to_value(&p)?).await?;
    Ok(Some(p))
}

/// Adresse, Herkunft und die hochgeladene `briefkasten.php`.
async fn ziel(z: &Status) -> Ergebnis<Option<Ziel>> {
    let w = webspace::zeile(z).await?.ok_or_else(|| Fehler::konflikt("Für diese Website ist kein Webspace eingerichtet."))?;
    let adresse = match (&w.adresse, &w.adresse_geprueft) {
        (Some(a), Some(_)) => a.clone(),
        _ => return Err(Fehler::konflikt("Prüfe erst die Adresse der Website (Website › Webspace).")),
    };
    let ausgabe = z.konfig.daten.join(AUSGABE);
    let Some(ordner) = statik::zeiger(&ausgabe, HOCHGELADEN) else { return Ok(None) };
    let Ok(php) = tokio::fs::read_to_string(ausgabe.join(ordner).join("web").join(briefkasten::DATEI)).await else { return Ok(None) };
    let https = w.https.is_some();
    let sprache: String = sqlx::query_scalar("SELECT sprache FROM website WHERE id = 1").fetch_one(&z.db).await?;
    Ok(Some(Ziel { netz: Netz::neu(z, &adresse)?, https, herkunft: format!("{}://{adresse}", if https { "https" } else { "http" }), sprache, php }))
}

/// Ausgang, Grund, Text und, wenn bestanden, was der Briefkasten über den Absender sah
/// (öffentliche Adresse, Zwischenserver).
type Befund = (Ausgang, String, String, Option<(bool, Option<bool>)>);

fn befund(a: Ausgang, grund: &str, text: impl Into<String>) -> Befund { (a, grund.into(), text.into(), None) }

/// Der gültige Schlüssel, wenn die hochgeladene `briefkasten.php` ihn trägt: Mit ihm unterschreibt
/// die Werkstatt die Probe, und nur er darf sie öffnen.
async fn probe_schluessel(z: &Status, php: &str) -> Ergebnis<Result<(i64, crypto_box::SecretKey), Befund>> {
    let gueltig: Option<(i64, Vec<u8>)> = sqlx::query_as("SELECT nummer, oeffentlich FROM briefkasten_schluessel WHERE abgeloest IS NULL ORDER BY nummer DESC LIMIT 1").fetch_optional(&z.db).await?;
    let oben = briefkasten::oeffentlich_aus(php);
    let Some(nummer) = gueltig.filter(|(_, o)| oben.is_some_and(|p| p.as_slice() == o.as_slice())).map(|(n, _)| n) else {
        return Ok(Err(befund(Ausgang::Offen, "alter_schluessel", "Auf dem Webspace liegt noch briefkasten.php mit einem früheren Schlüssel. Übertrage die Website; danach läuft die Probe von selbst.")));
    };
    Ok(match briefkasten::privat(z, nummer).await? {
        Some(k) => Ok((nummer, k)),
        None => Err(befund(Ausgang::Offen, "schluessel_fehlt", "Der private Schlüssel des Briefkastens fehlt im Schlüsselbund. Übertrage die Website; Publisher legt dabei einen neuen an.")),
    })
}

async fn durchfuehren(z: &Status, ziel: &Ziel) -> Ergebnis<Befund> {
    let pfad = format!("/{}", briefkasten::DATEI);
    // Läuft PHP, und hat es sodium? Ein GET beantwortet der Briefkasten mit 405.
    let a = ziel.netz.holen(ziel.https, &pfad).await;
    if let Some(t) = ohne_verbindung(&a) { return Ok(befund(Ausgang::Offen, "verbindung", t)); }
    match (ergebnis(&a), &a) {
        (Some((405, e, _)), _) if e == "methode" => {}
        (Some((503, e, _)), _) if e == "einrichtung" => {
            return Ok(befund(Ausgang::Gescheitert, "einrichtung", "PHP auf dem Webspace kann den Briefkasten nicht betreiben: Es fehlt die Erweiterung „sodium“, oder der Weg zu publisher/ stimmt nicht. Frage den Hoster nach PHP 8.1 oder neuer mit sodium."));
        }
        (_, Abruf::Antwort { status: 200, koerper, .. }) if koerper.windows(5).any(|w| w == b"<?php") => {
            return Ok(befund(Ausgang::Gescheitert, "kein_php", "Der Webspace führt PHP nicht aus, sondern liefert briefkasten.php als Text aus. Publisher nimmt die Datei wieder heraus; das Kontaktformular bleibt aus. Frage den Hoster nach PHP, dann starte die Probe noch einmal."));
        }
        (_, Abruf::Antwort { status: 404, .. }) => {
            return Ok(befund(Ausgang::Gescheitert, "fehlt", "Unter der Adresse fehlt briefkasten.php. Prüfe die Adresse und übertrage die Website noch einmal."));
        }
        (_, Abruf::Antwort { status: s @ (401 | 403), .. }) => {
            return Ok(befund(Ausgang::Gescheitert, "verweigert", format!("Der Webspace verweigert briefkasten.php (Status {s}). Beachtet er .htaccess mit „AllowOverride All“? Manche Hoster erlauben PHP nur mit „ExecCGI“; frage dort nach.")));
        }
        (_, Abruf::Antwort { status, .. }) => {
            return Ok(befund(Ausgang::Gescheitert, "antwort", format!("briefkasten.php antwortet unerwartet (Status {status}). Läuft PHP auf dem Webspace?")));
        }
        _ => unreachable!("ohne Verbindung schon behandelt"),
    }

    let (nummer, geheim) = match probe_schluessel(z, &ziel.php).await? {
        Ok(k) => k,
        Err(b) => return Ok(b),
    };

    // Eine Nachricht wie von einem Besucher, mit der Unterschrift der Werkstatt.
    let kennung = zufall(16);
    let mut jetzt = unixzeit();
    let mut versuch = 0;
    let antwort = loop {
        versuch += 1;
        let aufgabe = format!("{jetzt}:{}", zufall(16));
        let loesung = {
            let aufgabe = aufgabe.clone();
            tokio::task::spawn_blocking(move || loesen(&aufgabe, briefkasten::SCHWIERIGKEIT)).await.map_err(|e| Fehler::intern(format!("Rechenaufgabe: {e}")))?
        };
        let nachweis = briefkasten::probe_nachweis(&geheim, &kennung, &aufgabe);
        let loesung = loesung.to_string();
        let mut felder = PROBE_FELDER.to_vec();
        felder.extend([("sprache", ziel.sprache.as_str()), ("probe", &kennung), ("probe_nachweis", &nachweis), ("aufgabe", &aufgabe), ("loesung", &loesung)]);
        let koerper = formular(&felder);
        let a = ziel.netz.senden(ziel.https, &pfad, &ziel.herkunft, koerper).await;
        if let Some(t) = ohne_verbindung(&a) { return Ok(befund(Ausgang::Offen, "verbindung", t)); }
        match ergebnis(&a) {
            // Die Uhr der Werkstatt geht anders als die des Servers: einmal mit dessen Zeit.
            Some((400, e, j)) if e == "aufgabe_alt" && versuch == 1 => match j.get("jetzt").and_then(Value::as_u64) {
                Some(t) => jetzt = t,
                None => break (400, e),
            },
            Some((s, e, _)) => break (s, e),
            None => {
                let s = if let Abruf::Antwort { status, .. } = &a { *status } else { 0 };
                return Ok(befund(Ausgang::Gescheitert, "antwort", format!("briefkasten.php antwortet auf die Probe unerwartet (Status {s}).")));
            }
        }
    };
    match (antwort.0, antwort.1.as_str()) {
        (200, "angenommen") => {}
        (403, "herkunft") => {
            return Ok(befund(Ausgang::Gescheitert, "herkunft", "Der Briefkasten erwartet Briefe von einer anderen Adresse. Stimmen die Adresse unter Website › Angaben und die geprüfte Adresse überein? Prüfe die Adresse noch einmal und veröffentliche."));
        }
        // Die Tagesgrenze hält eine Probe nicht auf; 429 heißt hier nur die Bremse je Absender.
        (429, "bremse") => {
            return Ok(befund(Ausgang::Offen, "bremse", "Von diesem Anschluss kamen in dieser Stunde schon fünf Briefe oder Proben. Die Probe läuft bei der nächsten Übertragung noch einmal, oder in einer Stunde auf Knopfdruck."));
        }
        (400, "probe") => {
            return Ok(befund(
                Ausgang::Offen,
                "probe_abgewiesen",
                "Der Briefkasten erkannte die Unterschrift der Probe nicht. Wahrscheinlich antwortet auf dem Webspace noch eine frühere briefkasten.php, weil PHP Skripte eine Weile zwischenspeichert. Starte die Probe in ein paar Minuten noch einmal; sonst läuft sie bei der nächsten Übertragung.",
            ));
        }
        (503, "voll") => {
            return Ok(befund(Ausgang::Offen, "voll", "Der Eingang des Briefkastens ist voll. Hole die Briefe ab, dann starte die Probe noch einmal."));
        }
        (503, "einrichtung") => {
            return Ok(befund(Ausgang::Gescheitert, "einrichtung", "PHP darf in publisher/ nicht schreiben, oder der Ordner fehlt. Prüfe die Rechte beim Hoster (der Ordner gehört dem Benutzer, unter dem PHP läuft)."));
        }
        (s, e) => {
            return Ok(befund(Ausgang::Gescheitert, "antwort", format!("Der Briefkasten nahm die Probe nicht an ({s}, „{e}“).")));
        }
    }

    // Abholen: Liegt die Probe im Eingang und lässt sie sich öffnen?
    let bericht = match abholen::abholen_gesperrt(z).await {
        Ok(b) => b,
        Err(f) => {
            return Ok(befund(
                Ausgang::Gescheitert,
                "abholen",
                format!("Der Briefkasten nahm die Probe an, aber Publisher kann den Eingang nicht abholen ({}). Läuft PHP beim Hoster unter einem anderen Benutzer als SFTP? Frage dort nach PHP mit dem eigenen Benutzer (etwa PHP-FPM).", f.text),
            ));
        }
    };
    match bericht.proben.iter().find(|p| p.kennung == kennung) {
        // Nur der gültige Schlüssel zählt: Öffnete ein früherer die Probe, antwortet noch eine
        // ältere briefkasten.php, und mit ihr gingen Briefe an einen Schlüssel, der bald fort ist.
        Some(p) if p.schluessel == nummer => {
            let text = match (p.absender_oeffentlich, p.zwischenserver) {
                (false, _) => "Der Briefkasten nimmt Briefe an. Er sah aber eine private Absenderadresse: Ein Zwischenserver steht davor, und die Bremse je Absender trifft alle Besucher zugleich. Frage den Hoster, ob PHP die Adresse des Besuchers sieht.",
                (true, Some(true)) => "Der Briefkasten nimmt Briefe an. Vor dem Webspace steht aber ein Zwischenserver (etwa ein CDN): Er reicht die Adresse des Besuchers nur in einem Kopf weiter, und PHP sieht seine eigene. Die Bremse je Absender trifft dann alle Besucher zugleich. Frage den Hoster, ob PHP die Adresse des Besuchers sehen kann (etwa mit mod_remoteip).",
                _ => "Der Briefkasten nimmt Briefe an; die Probe kam verschlüsselt in Publisher an.",
            };
            Ok((Ausgang::Bestanden, "angenommen".into(), text.into(), Some((p.absender_oeffentlich, p.zwischenserver))))
        }
        Some(_) => Ok(befund(
            Ausgang::Offen,
            "alter_schluessel",
            "Die Probe kam an, aber mit einem früheren Schlüssel: Auf dem Webspace antwortet noch eine ältere briefkasten.php. Starte die Probe in ein paar Minuten noch einmal; sonst läuft sie bei der nächsten Übertragung.",
        )),
        None if bericht.zurueckgestellt > 0 => Ok(befund(
            Ausgang::Offen,
            "zurueckgestellt",
            "Der Briefkasten nahm die Probe an. Im Eingang liegen aber mehr Briefe, als ein Abholen auf einmal holt; die Probe war noch nicht dabei. Hole die Briefe ab, dann starte die Probe noch einmal.",
        )),
        None => Ok(befund(Ausgang::Gescheitert, "nicht_im_eingang", "Der Briefkasten nahm die Probe an, aber sie lag nicht im Eingang von publisher/. Liegen Web-Ordner und publisher/ beim Hoster anders, als Publisher sie kennt?")),
    }
}

// ------------------------------------------------------------ Sperre von publisher/

/// Liegt `publisher/` im Web-Ordner, schützt es nur `.htaccess`. Die Werkstatt fragt deshalb
/// `stand.json` darin über die Adresse der Website ab, wie die Selbstprüfung: 403, 404 oder 410
/// bestätigen die Sperre, 200 nimmt sie zurück; ohne Antwort, mit Passwort (401) oder bevor etwas
/// hochgeladen ist, bleibt es, wie es war. Der Befund steht als [`briefkasten::SPERRE`] in den
/// Einstellungen, damit ein Bau ohne Anfrage weiß, ob `briefkasten.php` hinaus darf.
///
/// Gibt zurück, was die Anfrage ergab (`Some(true)`: gesperrt, `Some(false)`: lesbar, `None`:
/// nichts Sicheres oder nicht nötig) und ob sich die Bestätigung dadurch geändert hat (dann muss
/// neu gebaut werden).
pub(crate) async fn sperre_pruefen(z: &Status, w: &webspace::Zeile) -> Ergebnis<(Option<bool>, bool)> {
    if w.publisher_lage.as_deref() != Some("innen") || w.adresse_geprueft.is_none() { return Ok((None, false)); }
    let (Some(adresse), Some(rel)) = (w.adresse.as_deref(), w.publisher_ordner.as_deref().zip(w.web_ordner.as_deref()).and_then(|(p, web)| p.strip_prefix(web))) else {
        return Ok((None, false));
    };
    // Erst nach einem Hochladen liegt stand.json dort; vorher hieße 404 nichts.
    if statik::zeiger(&z.konfig.daten.join(AUSGABE), HOCHGELADEN).is_none() { return Ok((None, false)); }
    let gesperrt = match Netz::neu(z, adresse)?.holen(w.https.is_some(), &format!("{rel}/stand.json")).await {
        Abruf::Antwort { status: 403 | 404 | 410, .. } => true,
        Abruf::Antwort { status: 200, .. } => false,
        _ => return Ok((None, false)),
    };
    let vorher = briefkasten::sperre_bestaetigt(z, w).await?;
    if gesperrt {
        crate::db::einstellung_setzen(&z.db, briefkasten::SPERRE, &briefkasten::sperre_fuer(w)).await?;
    } else {
        sqlx::query("DELETE FROM einstellungen WHERE schluessel = $1").bind(briefkasten::SPERRE).execute(&z.db).await?;
    }
    if gesperrt != vorher { tracing::info!(gesperrt, "Briefkasten: Sperre von publisher/ geprüft"); }
    Ok((Some(gesperrt), gesperrt != vorher))
}

/// Warum `briefkasten.php` bei `publisher/` im Web-Ordner nicht hinaus darf.
fn sperre_fehlt(w: &webspace::Zeile, befund: Option<bool>) -> Fehler {
    let text = if w.adresse_geprueft.is_none() {
        "publisher/ liegt im Web-Ordner. Ob es von außen gesperrt ist, prüft Publisher über die Adresse der Website; bis dahin kommt briefkasten.php nicht auf den Webspace. Prüfe die Adresse und übertrage die Website (beides unter Website › Webspace)."
    } else if befund == Some(false) {
        "publisher/ liegt im Web-Ordner, und Dateien daraus sind von außen zu lesen: Der Webspace beachtet .htaccess nicht. Deshalb kommt briefkasten.php nicht auf den Webspace, und das Kontaktformular bleibt aus. Frage beim Hoster nach „AllowOverride All“ oder wähle einen Web-Ordner, neben dem publisher/ Platz hat."
    } else {
        "publisher/ liegt im Web-Ordner, und noch ist nicht bestätigt, dass es von außen gesperrt ist. Bis dahin kommt briefkasten.php nicht auf den Webspace. Übertrage die Website und starte die Probe noch einmal."
    };
    Fehler::neu(StatusCode::CONFLICT, "sperre_unbestaetigt", text)
}

// ------------------------------------------------------------ Befehl

/// `briefkasten_probe`: die Probe auf Knopfdruck. Hielt die letzte Probe PHP für abwesend, kommt
/// `briefkasten.php` zuerst wieder in den Bau und auf den Webspace; die Probe läuft dann nach dem
/// Hochladen. Liegt `publisher/` im Web-Ordner, prüft sie zuerst dessen Sperre: Ohne Bestätigung
/// antwortet sie mit 409 `sperre_unbestaetigt` und dem Grund; ändert sich die Bestätigung, wird
/// neu gebaut und hochgeladen (die Probe folgt dem Hochladen). Kommt oder geht das Formular, wird
/// neu gebaut und hochgeladen.
pub async fn probe_befehl(k: &crate::befehle::Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    if ohne_php(z).await? {
        sqlx::query("DELETE FROM einstellungen WHERE schluessel = $1").bind(EINSTELLUNG).execute(&z.db).await?;
        statik::nachziehen(z).await;
        super::hochladen::hochladen(z).await?;
        return Ok(serde_json::json!({ "probe": letzte(z).await?, "hochgeladen": true }));
    }
    if let Some(w) = webspace::zeile(z).await?.filter(|w| w.publisher_lage.as_deref() == Some("innen")) {
        let (befund, geaendert) = {
            let _sperre = super::sperren(z).await;
            sperre_pruefen(z, &w).await?
        };
        if !briefkasten::sperre_bestaetigt(z, &w).await? { return Err(sperre_fehlt(&w, befund)); }
        if geaendert {
            statik::nachziehen(z).await;
            super::hochladen::hochladen(z).await?;
            return Ok(serde_json::json!({ "probe": letzte(z).await?, "hochgeladen": true }));
        }
    }
    let p = {
        let _sperre = super::sperren(z).await;
        probe_gesperrt(z).await?
    }
    .ok_or_else(|| Fehler::konflikt("Auf dem Webspace liegt noch kein Briefkasten. Er kommt mit einem Kontaktformular auf einer veröffentlichten Seite; lade die Website hoch."))?;
    let neu = uebernehmen(z, &p).await?;
    if neu {
        statik::nachziehen(z).await;
        super::hochladen::hochladen(z).await?;
    }
    Ok(serde_json::json!({ "probe": p, "hochgeladen": neu }))
}

// ------------------------------------------------------------ Tor

/// Übernimmt eine Probe ins Tor des Formulars. `true`: Die Website muss neu gebaut und
/// hochgeladen werden (das Formular kommt oder geht, oder `briefkasten.php` muss weg).
pub(crate) async fn uebernehmen(z: &Status, p: &Probe) -> Ergebnis<bool> {
    let vorher = webspace::zeile(z).await?.and_then(|w| w.briefkasten_bereit).is_some();
    match p.ausgang {
        Ausgang::Bestanden => {
            sqlx::query(crate::db::sql!(
                "UPDATE webspace SET briefkasten_bereit = coalesce(briefkasten_bereit, {j}), briefkasten_sha256 = $1, geaendert = {j} WHERE id = 1",
                j = crate::db::JETZT
            ))
            .bind(&p.sha256)
            .execute(&z.db)
            .await?;
            Ok(!vorher)
        }
        Ausgang::Gescheitert => {
            sqlx::query(crate::db::sql!("UPDATE webspace SET briefkasten_bereit = NULL, briefkasten_sha256 = NULL, geaendert = {} WHERE id = 1", crate::db::JETZT)).execute(&z.db).await?;
            Ok(vorher || p.grund == "kein_php")
        }
        Ausgang::Offen => Ok(false),
    }
}

/// Nach einem Hochladen: Ist `briefkasten.php` neu oder anders als bei der letzten Probe, und ist
/// die Adresse geprüft, läuft die Probe. Liegt `publisher/` im Web-Ordner, prüft es vorher dessen
/// Sperre ([`sperre_pruefen`]). `true`: neu bauen und hochladen.
pub(crate) async fn nach_hochladen(z: &Status) -> Ergebnis<bool> {
    let _sperre = super::sperren(z).await;
    let Some(w) = webspace::zeile(z).await? else { return Ok(false) };
    if w.adresse_geprueft.is_none() { return Ok(false); }
    // Ändert sich die Bestätigung, kommt oder geht briefkasten.php; die Probe folgt dem nächsten
    // Hochladen.
    if sperre_pruefen(z, &w).await?.1 { return Ok(true); }
    let ausgabe = z.konfig.daten.join(AUSGABE);
    let Some(ordner) = statik::zeiger(&ausgabe, HOCHGELADEN) else { return Ok(false) };
    let Ok(php) = tokio::fs::read(ausgabe.join(ordner).join("web").join(briefkasten::DATEI)).await else { return Ok(false) };
    let sha = statik::sha256(&php);
    if letzte(z).await?.is_some_and(|p| p.sha256 == sha && p.ausgang != Ausgang::Offen) { return Ok(false); }
    let Some(p) = probe_gesperrt(z).await? else { return Ok(false) };
    uebernehmen(z, &p).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rechenaufgabe_wie_im_browser() {
        assert_eq!(null_bits(&[0, 0, 0x1f]), 19);
        assert_eq!(null_bits(&[0x80]), 0);
        assert_eq!(null_bits(&[0, 0]), 16);
        let aufgabe = "1764930000:0123456789abcdef0123456789abcdef";
        let l = loesen(aufgabe, 12);
        use sha2::{Digest, Sha256};
        assert!(null_bits(&Sha256::digest(format!("{aufgabe}:{l}").as_bytes())) >= 12);
        assert!((0..l).all(|k| null_bits(&Sha256::digest(format!("{aufgabe}:{k}").as_bytes())) < 12), "die kleinste Lösung");
    }

    #[test]
    fn vorbehalt_bei_zwischenserver() {
        let p = |ausgang, o, zs| Probe { zeit: String::new(), sha256: String::new(), ausgang, grund: String::new(), text: String::new(), absender_oeffentlich: o, zwischenserver: zs };
        assert!(!p(Ausgang::Bestanden, Some(true), Some(false)).mit_vorbehalt());
        assert!(!p(Ausgang::Bestanden, Some(true), None).mit_vorbehalt(), "Probe einer früheren Fassung");
        assert!(p(Ausgang::Bestanden, Some(false), Some(false)).mit_vorbehalt(), "private Adresse");
        assert!(p(Ausgang::Bestanden, Some(true), Some(true)).mit_vorbehalt(), "Zwischenserver");
        assert!(!p(Ausgang::Offen, Some(true), Some(true)).mit_vorbehalt());
        let alt: Probe = serde_json::from_value(serde_json::json!({ "zeit": "", "sha256": "", "ausgang": "bestanden", "grund": "angenommen", "text": "", "absenderOeffentlich": true })).unwrap();
        assert_eq!(alt.zwischenserver, None, "gespeicherte Proben ohne das Feld bleiben lesbar");
    }

    /// Die Probe schreibt genau, was `briefkasten.php` als Probe annimmt (Nachprüfung N-3).
    #[test]
    fn probe_felder_wie_im_briefkasten() {
        let php = briefkasten::VORLAGE;
        let anfang = php.find("const PROBE_FELDER = [").expect("PROBE_FELDER in briefkasten.php");
        let block = &php[anfang..anfang + php[anfang..].find("];").unwrap()];
        assert_eq!(block.matches("=>").count(), PROBE_FELDER.len());
        for (name, wert) in PROBE_FELDER {
            assert!(!wert.contains(['\'', '\\']), "{name}");
            assert!(block.contains(&format!("    '{name}' => '{wert}',\n")), "{name} fehlt oder weicht ab");
        }
    }

    #[test]
    fn formular_wie_im_browser() {
        assert_eq!(formular(&[("name", "Kim Beispiel"), ("nachricht", "a&b=c\nü")]), "name=Kim+Beispiel&nachricht=a%26b%3Dc%0A%C3%BC");
    }
}
