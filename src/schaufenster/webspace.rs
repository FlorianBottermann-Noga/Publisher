//! Einrichtung des Webspace (docs/UMBAU.md › 12.3, „Einrichten“) und Verbinden mit dem gemerkten
//! Zugang.
//!
//! 1. [`verbinden`]: Rechner, Port und Benutzer; die Werkstatt zeigt den Host-Schlüssel.
//! 2. [`host_bestaetigen`]: Erst wenn der Betreiber den Fingerabdruck bestätigt, gilt der Schlüssel.
//! 3. [`anmelden`]: einmal mit dem Passwort. Die Werkstatt trägt dabei den SSH-Schlüssel der
//!    Website in `~/.ssh/authorized_keys` ein ([`schluessel_eintragen`]) und vergisst das
//!    Passwort, sobald die Anmeldung mit dem Schlüssel gelingt. Nimmt der Webspace keinen Schlüssel
//!    an, kommt das Passwort nach gelungener Anmeldung in den Schlüsselbund. Wer den Schlüssel
//!    selbst einträgt ([`ssh_schluessel`]), meldet sich gleich mit ihm an.
//! 4. [`ordner`] und [`ordner_setzen`]: den Web-Ordner wählen. `publisher/` entsteht daneben oder,
//!    wenn das nicht geht, innen als `.publisher-<16 hex>`. Was schon im Web-Ordner liegt, wandert
//!    erst nach Bestätigung in die Quarantäne.
//!
//! [`trennen`] vergisst Zugang, Pfade und Dateiliste; Passwort und SSH-Schlüssel verlassen den
//! Schlüsselbund. Beim nächsten Einrichten entsteht ein neuer Schlüssel.
//!
//! Das Wiederherstellen vom Webspace (`werkstatt::vom_webspace`) nutzt die Ordnerliste
//! ([`ordner_liste`]), sucht `publisher/` mit [`publisher_finden`] und übernimmt danach den Zugang,
//! mit dem es die Sicherung holte ([`uebernehmen`]).

use super::verbindung::{self, Anmeldung, Art, HostSchluessel, Sftp, Ziel, Zugang, RECHTE_DATEI_PRIVAT, RECHTE_PRIVAT, RECHTE_PUBLISHER};
use crate::befehle::{arg, arg_opt, wert, Kontext};
use crate::db::JETZT;
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use crate::zeit::Zeitpunkt;
use axum::http::StatusCode;
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;
use zeroize::Zeroizing;

/// Name des SSH-Schlüssels der Website im Schlüsselbund (32 Bytes, Ed25519).
pub const SSH_SCHLUESSEL: &str = "ssh-schluessel";
/// Name des SFTP-Passworts im Schlüsselbund (nur beim Rückfall auf ein Passwort).
pub const SFTP_PASSWORT: &str = "sftp-passwort";
/// Merkzeichen in `publisher/`: die Kennung der Website. So erkennt die Werkstatt ihren eigenen
/// Ordner wieder und lässt einen fremden in Ruhe.
pub const MERKZEICHEN: &str = ".publisher-website";
/// `publisher/` heißt so, wenn es neben dem Web-Ordner liegt.
pub const PUBLISHER: &str = "publisher";
/// Ordner der Quarantäne in `publisher/`.
pub const QUARANTAENE: &str = "quarantaene";
/// Bleibt im Web-Ordner liegen, wenn es ein gewöhnlicher Ordner ist: Hoster bestätigen dort
/// Zertifikate. Darin bleibt nur, was [`well_known_ordner`] und [`well_known_geduldet`] nennen.
pub const WELL_KNOWN: &str = ".well-known";

/// Ein Ordner in `.well-known/`, den die Werkstatt als gewöhnlichen Ordner duldet und dessen
/// Inhalt sie prüft: `.well-known` selbst und `.well-known/acme-challenge` (Pfade relativ zum
/// Web-Ordner).
pub fn well_known_ordner(pfad: &str) -> bool { pfad == WELL_KNOWN || pfad == ".well-known/acme-challenge" }

/// Eine gewöhnliche Datei in `.well-known/`, die liegen bleibt (docs/SICHERHEIT.md › 9): ein Beweis
/// der Zertifikatsprüfung über HTTP-01 (`acme-challenge/<token>`, nur Buchstaben, Ziffern, `_` und
/// `-`, also ohne Endung, die ein Server ausführen oder als Seite ausliefern könnte) und
/// `security.txt`. Alles andere dort (`.htaccess`, `.user.ini`, Skripte, Seiten, Verknüpfungen,
/// andere Ordner) ist fremd: Eine eigene `.htaccess` oder ein Skript in `.well-known/` hebelte die
/// Regeln der Website aus.
pub fn well_known_geduldet(pfad: &str) -> bool {
    if pfad == ".well-known/security.txt" { return true; }
    pfad.strip_prefix(".well-known/acme-challenge/").is_some_and(|t| !t.is_empty() && t.len() <= 255 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
}

/// Was in `.well-known/` des Web-Ordners nicht hingehört, mit Pfaden relativ zum Web-Ordner. Nur
/// aufrufen, wenn `.well-known` ein gewöhnlicher Ordner ist.
async fn well_known_fremd(s: &Sftp, web: &str) -> Ergebnis<Vec<verbindung::Eintrag>> {
    let mut fremd = Vec::new();
    let mut offen = vec![WELL_KNOWN.to_string()];
    while let Some(o) = offen.pop() {
        for e in s.auflisten(web, &o).await? {
            let pfad = format!("{o}/{}", e.name);
            match e.art {
                Art::Ordner if well_known_ordner(&pfad) => offen.push(pfad),
                Art::Datei if well_known_geduldet(&pfad) => {}
                _ => fremd.push(verbindung::Eintrag { name: pfad, ..e }),
            }
        }
    }
    Ok(fremd)
}
/// So lang darf ein Passwort für SFTP höchstens sein (Zeichen).
pub(crate) const PASSWORT_MAX: usize = 1024;
/// So viele Einträge zeigt die Ordnerliste höchstens.
const LISTE_MAX: usize = 500;

/// `.htaccess` in `publisher/`: Auch wenn der Ordner einmal unter einer Adresse erreichbar sein
/// sollte (innen, oder der Hoster liefert das Heimatverzeichnis aus), gibt er nichts heraus.
/// `AuthUserFile` und der Briefkasten lesen und schreiben über das Dateisystem und sind davon nicht
/// betroffen.
pub const HTACCESS_PUBLISHER: &str = "# SlowAutomatics Publisher: Dieser Ordner gibt nichts heraus.\nRequire all denied\n";

// ------------------------------------------------------------ Zeile

/// Die Zeile `webspace` (eine je Website).
#[derive(sqlx::FromRow, Clone, Debug)]
pub struct Zeile {
    pub host: String,
    pub port: i64,
    pub benutzer: String,
    pub host_schluessel: Option<String>,
    pub gezeigt: Option<String>,
    pub anmeldung: Option<String>,
    pub angemeldet: Option<String>,
    pub web_ordner: Option<String>,
    pub publisher_ordner: Option<String>,
    pub publisher_lage: Option<String>,
    pub adresse: Option<String>,
    pub adresse_geprueft: Option<String>,
    pub https: Option<String>,
    pub briefkasten_bereit: Option<String>,
    pub briefkasten_sha256: Option<String>,
    pub erstellt: String,
    pub geaendert: String,
}

impl Zeile {
    pub fn ziel(&self) -> Ergebnis<Ziel> {
        Ziel::neu(&self.host, u16::try_from(self.port).map_err(|_| Fehler::intern("Der gemerkte Port ist ungültig."))?)
    }

    /// Web-Ordner und `publisher/`, wenn gewählt.
    pub fn wurzeln(&self) -> Option<(&str, &str)> { Some((self.web_ordner.as_deref()?, self.publisher_ordner.as_deref()?)) }

    /// Host-Schlüssel bestätigt, angemeldet und Ordner gewählt: Die Werkstatt kann hochladen.
    pub fn eingerichtet(&self) -> bool { self.wurzeln().is_some() && self.host_schluessel.is_some() && self.anmeldung.is_some() }
}

pub async fn zeile(z: &Status) -> Ergebnis<Option<Zeile>> {
    Ok(sqlx::query_as::<_, Zeile>(
        "SELECT host, port, benutzer, host_schluessel, gezeigt, anmeldung, angemeldet, web_ordner, publisher_ordner, publisher_lage, \
         adresse, adresse_geprueft, https, briefkasten_bereit, briefkasten_sha256, erstellt, geaendert FROM webspace WHERE id = 1",
    )
    .fetch_optional(&z.db)
    .await?)
}

/// `https://<adresse>/`, wenn die Website dort online ist: Die Adresse der Grunddaten ist die
/// geprüfte, und sie antwortete über HTTPS (`werkstatt_website_ansehen`). Nur Rechnername und Port.
pub async fn oeffentliche_adresse(z: &Status) -> Ergebnis<String> {
    if let Some(a) = super::cloudflare::oeffentliche_adresse(z).await? { return Ok(a); }
    let grund: String = sqlx::query_scalar("SELECT adresse FROM website WHERE id = 1").fetch_one(&z.db).await?;
    let (rechner, port) = grund.split_once(':').unwrap_or((&grund, "443"));
    let sauber = !rechner.is_empty() && rechner.chars().all(|c| c.is_ascii_alphanumeric() || ".-".contains(c)) && !port.is_empty() && port.chars().all(|c| c.is_ascii_digit());
    match zeile(z).await? {
        Some(w) if sauber && w.https.is_some() && w.adresse.as_deref() == Some(grund.as_str()) => Ok(format!("https://{grund}/")),
        _ => Err(Fehler::neu(StatusCode::CONFLICT, "nicht_online", "Die Website ist noch nicht über HTTPS online (Website › Webspace).")),
    }
}

pub(crate) fn nicht_eingerichtet() -> Fehler {
    Fehler::neu(StatusCode::CONFLICT, "webspace_fehlt", "Für diese Website ist noch kein Webspace eingerichtet (Website › Webspace).")
}

/// Die feste Kennung der Website (benennt die Einträge im Schlüsselbund).
pub async fn website(z: &Status) -> Ergebnis<Uuid> {
    crate::werkstatt::website_id(&z.db).await?.ok_or_else(|| Fehler::konflikt("Diese Website hat noch keine feste Kennung; öffne sie in Publisher."))
}

/// Was vom Webspace in den Bau eingeht (`.htaccess`): der Ort von `.htpasswd` in `publisher/`.
/// HTTPS erzwingt der Bau immer; ohne geprüftes HTTPS lädt die Werkstatt nicht hoch ([`ohne_https`]).
pub async fn fuer_bau(z: &Status) -> Ergebnis<crate::statik::Webspace> {
    let Some(w) = zeile(z).await? else { return Ok(crate::statik::Webspace::default()) };
    Ok(crate::statik::Webspace {
        htpasswd: w.publisher_ordner.map(|p| format!("{p}/.htpasswd")),
        // Setzt der Bau, wenn er briefkasten.php mitbringt.
        briefkasten: false,
    })
}

/// Warum nichts auf den Webspace geht, solange HTTPS fehlt (SICHERHEIT 6.2): Die Website erzwingt
/// HTTPS immer, also lädt die Werkstatt erst hoch, wenn die heutige Adresse der Website über HTTPS
/// mit gültigem Zertifikat antwortet (`webspace_adresse_pruefen`). `None`: Es fehlt nichts, oder
/// es gibt noch keinen eingerichteten Webspace.
pub async fn ohne_https(z: &Status) -> Ergebnis<Option<String>> {
    let Some(w) = zeile(z).await?.filter(Zeile::eingerichtet) else { return Ok(None) };
    let adresse: String = sqlx::query_scalar("SELECT adresse FROM website WHERE id = 1").fetch_one(&z.db).await?;
    if w.https.is_some() && w.adresse.as_deref() == Some(adresse.as_str()) { return Ok(None); }
    Ok(Some(if adresse.is_empty() {
        "Publisher überträgt nur über HTTPS. Trage unter Website › Angaben die Adresse der Website ein und prüfe sie unter Website › Webspace.".to_string()
    } else if w.adresse.as_deref() != Some(adresse.as_str()) {
        format!("Publisher überträgt nur über HTTPS. Prüfe die Adresse {adresse} unter Website › Webspace.")
    } else {
        format!("{adresse} antwortet nicht über HTTPS mit gültigem Zertifikat, und Publisher überträgt nur über HTTPS. Richte beim Hoster ein Zertifikat ein (oft „SSL“ oder „Let’s Encrypt“) und prüfe die Adresse dann unter Website › Webspace noch einmal.")
    }))
}

// ------------------------------------------------------------ Verbinden mit dem gemerkten Zugang

/// Der gemerkte Zugang mit dem Geheimnis aus dem Schlüsselbund. Bei ausgeschalteter
/// Website-Funktion 409 `website_aus`: Dann verbindet sich die Werkstatt mit keinem Webspace, und
/// jede Verbindung mit dem gemerkten Zugang beginnt hier.
pub async fn zugang(z: &Status, w: &Zeile) -> Ergebnis<Zugang> {
    z.website_noetig()?;
    let host_schluessel = w.host_schluessel.clone().ok_or_else(|| {
        Fehler::neu(StatusCode::CONFLICT, "host_nicht_bestaetigt", "Der Host-Schlüssel des Webspace ist noch nicht bestätigt (Website › Webspace).")
    })?;
    let website = website(z).await?;
    let anmeldung = match w.anmeldung.as_deref() {
        Some("schluessel") => Anmeldung::Schluessel(ssh_roh(z, website).await?.ok_or_else(ssh_fehlt)?),
        Some("passwort") => Anmeldung::Passwort(passwort_lesen(z, website).await?.ok_or_else(|| {
            Fehler::neu(StatusCode::CONFLICT, "passwort_fehlt", "Das Passwort für den Webspace fehlt im Schlüsselbund dieses Rechners. Melde dich unter Website › Webspace neu an.")
        })?),
        _ => return Err(Fehler::neu(StatusCode::CONFLICT, "nicht_angemeldet", "Publisher hat sich noch nicht am Webspace angemeldet (Website › Webspace).")),
    };
    Ok(Zugang { ziel: w.ziel()?, benutzer: w.benutzer.clone(), host_schluessel, anmeldung })
}

/// Verbindet mit dem eingerichteten Webspace und prüft beide Wurzeln. Gibt Zeile, Verbindung und
/// die Wurzeln (Web-Ordner, `publisher/`) zurück.
pub async fn verbinden_eingerichtet(z: &Status) -> Ergebnis<(Zeile, Sftp)> {
    z.website_noetig()?;
    let w = zeile(z).await?.ok_or_else(nicht_eingerichtet)?;
    let Some((web, publisher)) = w.wurzeln() else { return Err(nicht_eingerichtet()) };
    let s = verbindung::verbinden(&zugang(z, &w).await?).await?;
    let geprueft = async {
        s.wurzel_pruefen(web).await?;
        s.wurzel_pruefen(publisher).await
    }
    .await;
    if let Err(f) = geprueft {
        s.schliessen().await;
        return Err(f);
    }
    Ok((w, s))
}

// ------------------------------------------------------------ Schlüsselbund

async fn ssh_roh(z: &Status, website: Uuid) -> Ergebnis<Option<Zeroizing<Vec<u8>>>> { z.konfig.schluesselbund.lesen(website, SSH_SCHLUESSEL).await }

fn ssh_fehlt() -> Fehler {
    Fehler::neu(StatusCode::CONFLICT, "ssh_schluessel_fehlt", "Der SSH-Schlüssel der Website fehlt im Schlüsselbund dieses Rechners. Erzeuge unter Website › Webspace einen neuen und trage ihn beim Hoster ein.")
}

async fn passwort_lesen(z: &Status, website: Uuid) -> Ergebnis<Option<Zeroizing<String>>> {
    let Some(roh) = z.konfig.schluesselbund.lesen(website, SFTP_PASSWORT).await? else { return Ok(None) };
    let text = std::str::from_utf8(&roh).map_err(|_| Fehler::intern("Das Passwort für den Webspace im Schlüsselbund ist beschädigt."))?;
    Ok(Some(Zeroizing::new(text.to_string())))
}

/// Der öffentliche Teil des SSH-Schlüssels, wenn es einen gibt.
async fn ssh_oeffentlich(z: &Status, website: Uuid) -> Ergebnis<Option<String>> {
    match ssh_roh(z, website).await? {
        Some(roh) => Ok(Some(verbindung::ssh_oeffentlich(&verbindung::ssh_schluessel(&roh)?))),
        None => Ok(None),
    }
}

// ------------------------------------------------------------ Befehle

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Uebersicht {
    eingerichtet: bool,
    host: Option<String>,
    port: Option<i64>,
    benutzer: Option<String>,
    host_schluessel: Option<HostSchluessel>,
    gezeigt: Option<HostSchluessel>,
    anmeldung: Option<String>,
    angemeldet: Option<String>,
    ssh_schluessel: Option<String>,
    passwort_gemerkt: bool,
    web_ordner: Option<String>,
    publisher_ordner: Option<String>,
    publisher_lage: Option<String>,
    adresse: Option<String>,
    adresse_geprueft: Option<String>,
    https: Option<String>,
    briefkasten_bereit: Option<String>,
    dateien: i64,
    /// Der laufende Lauf des Hochladens, wenn einer läuft.
    fortschritt: Option<super::hochladen::Fortschritt>,
    /// Der letzte Lauf.
    letzte_uebertragung: Option<Value>,
    /// Die letzte Selbstprüfung (`schaufenster::pruefung`).
    letzte_pruefung: Option<Value>,
    /// Der letzte Abgleich (`schaufenster::abgleich`).
    letzter_abgleich: Option<super::abgleich::Abgleich>,
    /// Die Notfallsicherung (`schaufenster::notfall`).
    notfall: super::notfall::Stand,
    /// Cloudflare Pages statt eines Webspace (`schaufenster::cloudflare`).
    cloudflare: Option<super::cloudflare::Uebersicht>,
}

/// `webspace_lesen`: der Stand der Einrichtung, ohne Geheimnisse.
pub async fn lesen(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let website = crate::werkstatt::website_id(&z.db).await?;
    let ssh_schluessel = match website { Some(w) => ssh_oeffentlich(z, w).await?, None => None };
    let passwort_gemerkt = match website { Some(w) => z.konfig.schluesselbund.lesen(w, SFTP_PASSWORT).await?.is_some(), None => false };
    let dateien: i64 = sqlx::query_scalar("SELECT count(*) FROM webspace_dateien").fetch_one(&z.db).await?;
    let w = zeile(z).await?;
    let fortschritt = super::hochladen::fortschritt(z);
    let letzte_uebertragung = super::hochladen::letzter(z).await?;
    let letzte_pruefung = super::pruefung::letzte(z).await?;
    let letzter_abgleich = super::abgleich::letzter(z).await?;
    let notfall = super::notfall::stand(z).await?;
    let cloudflare = super::cloudflare::uebersicht(z).await?;
    let hs = |s: &Option<String>| s.as_deref().and_then(|o| HostSchluessel::von(o).ok());
    wert(match w {
        None => Uebersicht {
            eingerichtet: false, host: None, port: None, benutzer: None, host_schluessel: None, gezeigt: None, anmeldung: None, angemeldet: None,
            ssh_schluessel, passwort_gemerkt, web_ordner: None, publisher_ordner: None, publisher_lage: None, adresse: None, adresse_geprueft: None,
            https: None, briefkasten_bereit: None, dateien, fortschritt, letzte_uebertragung, letzte_pruefung, letzter_abgleich, notfall, cloudflare,
        },
        Some(w) => Uebersicht {
            eingerichtet: w.eingerichtet(),
            host_schluessel: hs(&w.host_schluessel),
            gezeigt: hs(&w.gezeigt),
            host: Some(w.host),
            port: Some(w.port),
            benutzer: Some(w.benutzer),
            anmeldung: w.anmeldung,
            angemeldet: w.angemeldet,
            ssh_schluessel,
            passwort_gemerkt,
            web_ordner: w.web_ordner,
            publisher_ordner: w.publisher_ordner,
            publisher_lage: w.publisher_lage,
            adresse: w.adresse,
            adresse_geprueft: w.adresse_geprueft,
            https: w.https,
            briefkasten_bereit: w.briefkasten_bereit,
            dateien,
            fortschritt,
            letzte_uebertragung,
            letzte_pruefung,
            letzter_abgleich,
            notfall,
            cloudflare,
        },
    })
}

/// Vergisst alles, was zu einem anderen Server oder Konto gehört: Host-Schlüssel, Anmeldung,
/// Pfade, Prüfungen (auch die Probe des Briefkastens und die Abgleiche), die Dateiliste und welche
/// Ausgabe oben liegt. Passwort und SSH-Schlüssel verlassen den Schlüsselbund.
pub(super) async fn vergessen(z: &Status, tx: &mut crate::db::Tx<'_>) -> Ergebnis<()> {
    sqlx::query("DELETE FROM webspace_dateien").execute(&mut **tx).await?;
    sqlx::query("DELETE FROM einstellungen WHERE schluessel IN ($1, $2)").bind(super::pruefung::EINSTELLUNG).bind(super::probe::EINSTELLUNG).execute(&mut **tx).await?;
    super::abgleich::vergessen(tx).await?;
    nichts_hochgeladen(z);
    if let Some(w) = crate::werkstatt::website_id(&z.db).await? {
        z.konfig.schluesselbund.entfernen(w, SFTP_PASSWORT).await?;
        z.konfig.schluesselbund.entfernen(w, SSH_SCHLUESSEL).await?;
    }
    Ok(())
}

/// Auf diesem Webspace liegt noch keine Ausgabe: Der Zeiger `ausgabe/hochgeladen` geht, damit
/// Abgleich, Selbstprüfung und Briefkasten keinen Stand eines anderen Ordners erwarten.
pub(super) fn nichts_hochgeladen(z: &Status) { let _ = std::fs::remove_file(z.konfig.daten.join(crate::statik::AUSGABE).join(crate::statik::HOCHGELADEN)); }

/// `webspace_verbinden {host, port?, benutzer, neu?}`: zeigt den Host-Schlüssel des Servers.
///
/// - Neu oder noch nicht bestätigt: Der Schlüssel wird gezeigt und als `gezeigt` gemerkt.
/// - Derselbe Server mit dem bestätigten Schlüssel: nichts ändert sich (`bekannt`).
/// - Derselbe Server mit anderem Schlüssel: Abbruch wie beim Verbinden (`host_schluessel_anders`);
///   mit `neu` („Neu verbinden“) vergisst die Werkstatt den alten und zeigt den neuen. Sie
///   vergisst auch die Anmeldung und ein gemerktes Passwort (`anmeldungZurueckgesetzt`): Sonst
///   meldete sich jeder Lauf im Hintergrund nach dem Bestätigen mit dem gemerkten Passwort an,
///   auch bei einem Server, der nur vorgibt, der Webspace zu sein. Nach dem Bestätigen meldet sich
///   der Betreiber selbst neu an.
/// - Ein anderer Rechner, Port oder Benutzer, wenn schon ein Web-Ordner gewählt ist: nur mit
///   `neu`, denn dann beginnt die Einrichtung von vorn.
pub async fn verbinden(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let z = &k.z;
    let host: String = arg(a, "host")?;
    let port: u16 = arg_opt(a, "port")?.unwrap_or(22);
    let ziel = Ziel::neu(&host, port)?;
    let benutzer = verbindung::benutzer_pruefen(&arg::<String>(a, "benutzer")?)?;
    let neu: bool = arg_opt(a, "neu")?.unwrap_or(false);
    let _sperre = super::sperren(z).await;
    super::cloudflare::frei_fuer_webspace(z).await?;
    let alt = zeile(z).await?;
    let gleich = alt.as_ref().is_some_and(|w| w.host == ziel.host && w.port == i64::from(ziel.port) && w.benutzer == benutzer);
    if let Some(w) = &alt {
        if !gleich && w.wurzeln().is_some() && !neu {
            return Err(Fehler::neu(
                StatusCode::CONFLICT,
                "webspace_anderer",
                format!("Diese Website ist schon mit {}@{} eingerichtet. Ein anderer Rechner oder Benutzer beginnt die Einrichtung von vorn: Ordner und Dateiliste werden vergessen.", w.benutzer, w.host),
            ));
        }
    }
    let gezeigt = verbindung::host_schluessel(&ziel).await?;
    let mut tx = crate::db::schreiben(&z.db).await?;
    let mut zurueckgesetzt = false;
    let bekannt = match &alt {
        Some(w) if gleich => match w.host_schluessel.as_deref() {
            Some(h) if HostSchluessel::von(h)?.openssh == gezeigt.openssh => {
                sqlx::query("UPDATE webspace SET gezeigt = NULL WHERE id = 1").execute(&mut *tx).await?;
                true
            }
            Some(h) if !neu => {
                let alt = HostSchluessel::von(h)?;
                return Err(Fehler::neu(
                    crate::fehler::FREMDER_DIENST,
                    "host_schluessel_anders",
                    "Der Webspace zeigt einen anderen Host-Schlüssel als beim Einrichten. Das kann ein Umzug beim Hoster sein, aber auch ein Angriff auf die Verbindung. Frage beim Hoster nach dem richtigen Fingerabdruck; nur wenn er passt, verbinde neu.",
                )
                .mit_details(json!({ "gemerkt": alt.fingerabdruck, "gezeigt": gezeigt.fingerabdruck, "art": gezeigt.art })));
            }
            Some(_) => {
                // Ein anderer Schlüssel, mit „Neu verbinden“: Anmeldung und Passwort gehen mit dem
                // alten Schlüssel (siehe oben).
                let website = crate::werkstatt::website_id(&z.db).await?;
                let passwort = match website { Some(id) => z.konfig.schluesselbund.entfernen(id, SFTP_PASSWORT).await?, None => false };
                zurueckgesetzt = w.anmeldung.is_some() || passwort;
                sqlx::query(crate::db::sql!("UPDATE webspace SET host_schluessel = NULL, gezeigt = $1, anmeldung = NULL, angemeldet = NULL, geaendert = {JETZT} WHERE id = 1"))
                    .bind(&gezeigt.openssh)
                    .execute(&mut *tx)
                    .await?;
                tracing::warn!("Webspace {}: neuer Host-Schlüssel {}; Anmeldung vergessen", ziel.host, gezeigt.fingerabdruck);
                false
            }
            None => {
                sqlx::query(crate::db::sql!("UPDATE webspace SET host_schluessel = NULL, gezeigt = $1, geaendert = {JETZT} WHERE id = 1"))
                    .bind(&gezeigt.openssh)
                    .execute(&mut *tx)
                    .await?;
                false
            }
        },
        Some(_) => {
            vergessen(z, &mut tx).await?;
            sqlx::query("DELETE FROM webspace").execute(&mut *tx).await?;
            einfuegen(&mut tx, &ziel, &benutzer, &gezeigt).await?;
            false
        }
        None => {
            einfuegen(&mut tx, &ziel, &benutzer, &gezeigt).await?;
            false
        }
    };
    tx.commit().await?;
    Ok(json!({ "hostSchluessel": gezeigt.art_und_fingerabdruck(), "bekannt": bekannt, "anmeldungZurueckgesetzt": zurueckgesetzt }))
}

async fn einfuegen(tx: &mut crate::db::Tx<'_>, ziel: &Ziel, benutzer: &str, gezeigt: &HostSchluessel) -> Ergebnis<()> {
    sqlx::query("INSERT INTO webspace (id, host, port, benutzer, gezeigt) VALUES (1, $1, $2, $3, $4)")
        .bind(&ziel.host)
        .bind(i64::from(ziel.port))
        .bind(benutzer)
        .bind(&gezeigt.openssh)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

impl HostSchluessel {
    /// Was die Oberfläche zeigt.
    pub fn art_und_fingerabdruck(&self) -> Value { json!({ "art": self.art, "fingerabdruck": self.fingerabdruck }) }
}

/// `webspace_host_bestaetigen {fingerabdruck}`: merkt den gezeigten Schlüssel. Der Fingerabdruck
/// muss der sein, den die Oberfläche gezeigt hat; so bestätigt niemand einen Schlüssel, den er
/// nicht gesehen hat.
pub async fn host_bestaetigen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let z = &k.z;
    let fingerabdruck: String = arg(a, "fingerabdruck")?;
    let _sperre = super::sperren(z).await;
    let w = zeile(z).await?.ok_or_else(nicht_eingerichtet)?;
    let Some(gezeigt) = w.gezeigt.as_deref() else {
        return Err(Fehler::konflikt("Es gibt keinen Host-Schlüssel zu bestätigen. Verbinde den Webspace erst."));
    };
    let h = HostSchluessel::von(gezeigt)?;
    if h.fingerabdruck != fingerabdruck.trim() {
        return Err(Fehler::neu(StatusCode::CONFLICT, "fingerabdruck_anders", "Dieser Fingerabdruck ist nicht der, den der Webspace gezeigt hat. Verbinde neu und vergleiche noch einmal."));
    }
    sqlx::query(crate::db::sql!("UPDATE webspace SET host_schluessel = gezeigt, gezeigt = NULL, geaendert = {JETZT} WHERE id = 1")).execute(&z.db).await?;
    Ok(json!({ "hostSchluessel": h.art_und_fingerabdruck() }))
}

/// `webspace_ssh_schluessel`: der öffentliche Teil des SSH-Schlüssels der Website zum Eintragen beim
/// Hoster. Gibt es noch keinen, entsteht er.
pub async fn ssh_schluessel(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let website = website(z).await?;
    let _sperre = super::sperren(z).await;
    let (roh, erzeugt) = ssh_roh_oder_neu(z, website).await?;
    Ok(json!({ "oeffentlich": verbindung::ssh_oeffentlich(&verbindung::ssh_schluessel(&roh)?), "erzeugt": erzeugt }))
}

/// Der SSH-Schlüssel der Website; fehlt er, entsteht einer im Schlüsselbund (`true`).
async fn ssh_roh_oder_neu(z: &Status, website: Uuid) -> Ergebnis<(Zeroizing<Vec<u8>>, bool)> {
    if let Some(r) = ssh_roh(z, website).await? {
        return Ok((r, false));
    }
    let r = verbindung::ssh_schluessel_erzeugen();
    z.konfig.schluesselbund.setzen(website, SSH_SCHLUESSEL, r.clone()).await?;
    Ok((r, true))
}

/// Ein Passwort für SFTP: nicht leer, höchstens [`PASSWORT_MAX`] Zeichen, ohne Steuerzeichen.
pub(crate) fn passwort_pruefen(p: Zeroizing<String>) -> Ergebnis<Zeroizing<String>> {
    if p.is_empty() || p.chars().count() > PASSWORT_MAX || p.chars().any(char::is_control) {
        return Err(Fehler::ungueltig("Bitte gib das Passwort für SFTP an.").mit_details(json!({ "feld": "passwort" })));
    }
    Ok(p)
}

/// `webspace_anmelden {art, passwort?}`: meldet sich mit SSH-Schlüssel (`schluessel`) oder
/// Passwort (`passwort`) an und öffnet SFTP.
///
/// Mit Passwort trägt die Werkstatt dabei den SSH-Schlüssel der Website ein (es entsteht einer,
/// wenn es noch keinen gibt) und meldet sich zur Probe mit ihm an. Gelingt das, gilt der Schlüssel,
/// und das Passwort ist vergessen (`schluesselEingetragen`). Sonst kommt das Passwort in den
/// Schlüsselbund, wie es der Betreiber vor dem Absenden liest, und `schluesselFehler` nennt den
/// Grund, wenn schon das Eintragen scheiterte. Liegt der Startordner im Web-Ordner, trägt die
/// Werkstatt nichts ein: `.ssh/` käme auf die Website. Ein Passwort geht nur an den bestätigten
/// Host-Schlüssel; nach einer Anmeldung mit Schlüssel verlässt ein altes Passwort den Schlüsselbund.
pub async fn anmelden(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let z = &k.z;
    let art: String = arg(a, "art")?;
    let website = website(z).await?;
    let _sperre = super::sperren(z).await;
    let w = zeile(z).await?.ok_or_else(nicht_eingerichtet)?;
    let host_schluessel = w.host_schluessel.clone().ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "host_nicht_bestaetigt", "Bestätige erst den Host-Schlüssel des Webspace."))?;
    let anmeldung = match art.as_str() {
        "schluessel" => Anmeldung::Schluessel(ssh_roh(z, website).await?.ok_or_else(ssh_fehlt)?),
        "passwort" => Anmeldung::Passwort(passwort_pruefen(Zeroizing::new(arg(a, "passwort")?))?),
        _ => return Err(Fehler::ungueltig("Die Art der Anmeldung ist „schluessel“ oder „passwort“.")),
    };
    let zugang = Zugang { ziel: w.ziel()?, benutzer: w.benutzer.clone(), host_schluessel, anmeldung };
    let s = verbindung::verbinden(&zugang).await?;
    let start = s.realpath(".").await;
    let im_web = |heim: &str| w.web_ordner.as_deref().is_some_and(|web| heim == web || heim.starts_with(&format!("{web}/")));
    let mitgebracht = match (&start, &zugang.anmeldung) {
        (Ok(heim), Anmeldung::Passwort(_)) if im_web(heim) => Err(Fehler::konflikt("Dein Startordner auf dem Webspace liegt im Web-Ordner. Dort trägt Publisher keinen Schlüssel ein, denn .ssh käme auf die Website.")),
        (Ok(heim), Anmeldung::Passwort(_)) => async { schluessel_mitbringen(&s, heim, &zugang, ssh_roh_oder_neu(z, website).await?.0).await }.await,
        _ => Ok(false),
    };
    let eingetragen = matches!(mitgebracht, Ok(true));
    s.schliessen().await;
    let start = start?;
    let art = match &zugang.anmeldung {
        Anmeldung::Passwort(p) if !eingetragen => {
            z.konfig.schluesselbund.setzen(website, SFTP_PASSWORT, Zeroizing::new(p.as_bytes().to_vec())).await?;
            "passwort"
        }
        _ => {
            z.konfig.schluesselbund.entfernen(website, SFTP_PASSWORT).await?;
            "schluessel"
        }
    };
    sqlx::query(crate::db::sql!("UPDATE webspace SET anmeldung = $1, angemeldet = {JETZT}, geaendert = {JETZT} WHERE id = 1")).bind(art).execute(&z.db).await?;
    Ok(json!({ "anmeldung": art, "start": start, "schluesselEingetragen": eingetragen, "schluesselFehler": mitgebracht.err().map(|f| f.text) }))
}

/// Trägt über die offene Verbindung `s` (mit Passwort) den SSH-Schlüssel `roh` ein und meldet sich
/// zur Probe mit ihm an. `true`, wenn das gelang, `false`, wenn der Webspace ihn nicht annimmt, ein
/// Fehler, wenn schon das Eintragen scheiterte (etwa an einer Verknüpfung). Sonst bleibt nichts
/// zurück, was die Werkstatt angelegt hat; eine angehängte Zeile in einer vorhandenen Datei bleibt
/// (nur der öffentliche Teil, harmlos), denn ein zweites Ersetzen der Datei wöge schwerer. Auch für
/// das Wiederherstellen vom Webspace (`werkstatt_webspace_anmelden`).
pub(crate) async fn schluessel_mitbringen(s: &Sftp, heim: &str, zugang: &Zugang, roh: Zeroizing<Vec<u8>>) -> Ergebnis<bool> {
    let privat = verbindung::ssh_schluessel(&roh)?;
    let ordner_neu = s.art(&verbindung::verbinden_pfad(heim, ".ssh")?).await?.is_none();
    let eintrag = schluessel_eintragen(s, heim, &verbindung::ssh_oeffentlich(&privat)).await;
    if eintrag.is_err() && ordner_neu { let _ = s.ordner_entfernen_wenn_leer(heim, ".ssh").await; }
    let eintrag = eintrag?;
    let probe = Zugang { ziel: zugang.ziel.clone(), benutzer: zugang.benutzer.clone(), host_schluessel: zugang.host_schluessel.clone(), anmeldung: Anmeldung::Schluessel(roh) };
    let traegt = match verbindung::verbinden(&probe).await {
        Ok(t) => {
            let r = t.realpath(".").await;
            t.schliessen().await;
            r.is_ok()
        }
        Err(f) => {
            tracing::info!("Webspace: Anmeldung mit dem eingetragenen SSH-Schlüssel gescheitert ({}): {}", f.code, f.text);
            false
        }
    };
    if !traegt && eintrag == Eingetragen::Neu {
        let _ = s.loeschen(heim, AUTHORIZED_KEYS).await;
        if ordner_neu { let _ = s.ordner_entfernen_wenn_leer(heim, ".ssh").await; }
    }
    Ok(traegt)
}

/// Wo OpenSSH die erlaubten Schlüssel sucht, vom Heimatverzeichnis aus.
const AUTHORIZED_KEYS: &str = ".ssh/authorized_keys";
/// Größer liest die Werkstatt `authorized_keys` nicht; dann trägt der Betreiber selbst ein.
const AUTHORIZED_KEYS_MAX: u64 = 256 * 1024;

/// Was [`schluessel_eintragen`] tat.
#[derive(Debug, PartialEq, Eq)]
pub enum Eingetragen {
    /// Der Schlüssel stand schon in der Datei.
    Schon,
    /// An die vorhandene Datei angehängt.
    Angehaengt,
    /// Die Datei ist neu.
    Neu,
}

/// Trägt `zeile` (öffentlicher Schlüssel) in `.ssh/authorized_keys` unter `heim` ein. Vorhandene
/// Zeilen bleiben Byte für Byte; die Datei wird unteilbar ersetzt (ohne `posix-rename` bricht das
/// ab), mit den Rechten 600, `.ssh/` entsteht mit 700. Einer Verknüpfung folgt die Werkstatt nicht,
/// und eine Datei über [`AUTHORIZED_KEYS_MAX`] lässt sie in Ruhe.
pub async fn schluessel_eintragen(s: &Sftp, heim: &str, zeile: &str) -> Ergebnis<Eingetragen> {
    s.wurzel_pruefen(heim).await?;
    let alt = match s.art(&verbindung::verbinden_pfad(heim, AUTHORIZED_KEYS)?).await? {
        None => None,
        Some(_) => Some(s.lesen(heim, AUTHORIZED_KEYS, AUTHORIZED_KEYS_MAX).await?),
    };
    let schluessel: Vec<&str> = zeile.split_whitespace().take(2).collect();
    if let Some(alt) = &alt {
        let schon = String::from_utf8_lossy(alt).lines().any(|l| l.split_whitespace().collect::<Vec<_>>().windows(2).any(|p| p == schluessel.as_slice()));
        if schon { return Ok(Eingetragen::Schon); }
    }
    let mut neu = alt.clone().unwrap_or_default();
    if neu.last().is_some_and(|b| *b != b'\n') { neu.push(b'\n'); }
    neu.extend_from_slice(zeile.as_bytes());
    neu.push(b'\n');
    let sha = crate::statik::sha256(&neu);
    s.schreiben_mit_rechten(heim, AUTHORIZED_KEYS, &mut neu.as_slice(), neu.len() as u64, &sha, RECHTE_PRIVAT, RECHTE_DATEI_PRIVAT).await?;
    Ok(if alt.is_some() { Eingetragen::Angehaengt } else { Eingetragen::Neu })
}

#[derive(Serialize)]
struct EintragAus {
    name: String,
    art: Art,
    groesse: u64,
}

/// `webspace_ordner {pfad?}`: die Einträge eines Ordners auf dem Webspace, zum Wählen des
/// Web-Ordners. Ohne Pfad der Ordner, in dem SFTP beginnt. Nur lesend.
pub async fn ordner(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let z = &k.z;
    let pfad: Option<String> = arg_opt(a, "pfad")?;
    if let Some(p) = &pfad {
        if !verbindung::absolut_sicher(p) {
            return Err(Fehler::ungueltig("Der Pfad ist ungültig (absolut, ohne „..“).").mit_details(json!({ "feld": "pfad" })));
        }
    }
    let _sperre = super::sperren(z).await;
    let w = zeile(z).await?.ok_or_else(nicht_eingerichtet)?;
    let s = verbindung::verbinden(&zugang(z, &w).await?).await?;
    let r = ordner_liste(&s, pfad.as_deref()).await;
    s.schliessen().await;
    r
}

/// Die Einträge eines Ordners (`{pfad, eltern, eintraege, weitere}`, höchstens [`LISTE_MAX`]); ohne
/// Pfad der Ordner, in dem SFTP beginnt. Auch beim Wiederherstellen vom Webspace.
pub(crate) async fn ordner_liste(s: &Sftp, pfad: Option<&str>) -> Ergebnis<Value> {
    let echt = s.realpath(pfad.unwrap_or(".")).await?;
    if !verbindung::absolut_sicher(&echt) {
        return Err(Fehler::intern(format!("Der Webspace nennt einen ungültigen Pfad: {}", verbindung::sichtbar(&echt))));
    }
    let liste = s.auflisten(&echt, "").await?;
    let weitere = liste.len().saturating_sub(LISTE_MAX);
    // Namen mit Steuer- oder Formatzeichen erscheinen sichtbar gemacht; wählen lässt sich ein
    // solcher Ordner ohnehin nicht (verbindung::absolut_sicher).
    let eintraege: Vec<EintragAus> = liste
        .into_iter()
        .take(LISTE_MAX)
        .map(|e| EintragAus { name: verbindung::sichtbar(&e.name).into_owned(), art: e.art, groesse: e.groesse })
        .collect();
    let eltern = if echt == "/" { None } else { Some(eltern_absolut(&echt).to_string()) };
    Ok(json!({ "pfad": echt, "eltern": eltern, "eintraege": eintraege, "weitere": weitere }))
}

/// Der Ordner über einem absoluten Pfad (`/a/b` → `/a`, `/a` → `/`).
pub fn eltern_absolut(p: &str) -> &str {
    match p.rsplit_once('/') {
        Some(("", _)) | None => "/",
        Some((o, _)) => o,
    }
}

/// Das Merkzeichen dieser Website.
fn merkzeichen(website: Uuid) -> String { format!("{website}\n") }

/// Gehört der Ordner `rel` unter `wurzel` zu dieser Website (Merkzeichen)?
async fn eigener_publisher(s: &Sftp, wurzel: &str, rel: &str, website: Uuid) -> Ergebnis<bool> {
    let pfad = format!("{rel}/{MERKZEICHEN}");
    match s.art(&verbindung::verbinden_pfad(wurzel, &pfad)?).await? {
        Some((Art::Datei, g)) if g <= 64 => Ok(s.lesen(wurzel, &pfad, 64).await? == merkzeichen(website).as_bytes()),
        _ => Ok(false),
    }
}

fn innen_name() -> String {
    use rand::RngCore;
    let mut b = [0u8; 8];
    rand::rngs::OsRng.fill_bytes(&mut b);
    format!(".publisher-{}", hex::encode(b))
}

/// Die Website, zu der der Ordner `rel` unter `wurzel` gehört: die UUID in seinem Merkzeichen,
/// genau in der Form, die die Werkstatt schreibt. `None` ohne Merkzeichen oder mit einem anderen
/// Inhalt (ein fremder Ordner). Folgt keiner Verknüpfung.
pub(crate) async fn publisher_kennung(s: &Sftp, wurzel: &str, rel: &str) -> Ergebnis<Option<Uuid>> {
    let pfad = format!("{rel}/{MERKZEICHEN}");
    match s.art(&verbindung::verbinden_pfad(wurzel, &pfad)?).await? {
        Some((Art::Datei, g)) if g <= 64 => {
            let roh = s.lesen(wurzel, &pfad, 64).await?;
            let id = std::str::from_utf8(&roh).ok().and_then(|t| t.strip_suffix('\n')).and_then(|t| Uuid::parse_str(t).ok());
            Ok(id.filter(|id| merkzeichen(*id).as_bytes() == roh.as_slice()))
        }
        _ => Ok(None),
    }
}

/// Das `publisher/` eines Web-Ordners beim Wiederherstellen vom Webspace: innen
/// (`.publisher-<16 hex>` im Web-Ordner; er gehört sicher zu genau diesem) oder daneben
/// (`<eltern>/publisher`), jeweils nur mit gültigem Merkzeichen ([`publisher_kennung`]) und nur, wenn
/// `realpath` ihn selbst ergibt (keine Verknüpfung). Liefert Pfad, Lage und die UUID der Website.
pub(crate) async fn publisher_finden(s: &Sftp, web: &str) -> Ergebnis<Option<(String, &'static str, Uuid)>> {
    s.wurzel_pruefen(web).await?;
    for e in s.auflisten(web, "").await?.iter().filter(|e| e.art == Art::Ordner && ist_innen_name(&e.name)) {
        if let Some(id) = publisher_kennung(s, web, &e.name).await? {
            let p = verbindung::verbinden_pfad(web, &e.name)?;
            if s.wurzel_pruefen(&p).await.is_ok() {
                return Ok(Some((p, "innen", id)));
            }
        }
    }
    let eltern = eltern_absolut(web);
    if eltern != "/" && s.wurzel_pruefen(eltern).await.is_ok() {
        let p = verbindung::verbinden_pfad(eltern, PUBLISHER)?;
        if matches!(s.art(&p).await?, Some((Art::Ordner, _))) {
            if let Some(id) = publisher_kennung(s, eltern, PUBLISHER).await? {
                if s.wurzel_pruefen(&p).await.is_ok() {
                    return Ok(Some((p, "daneben", id)));
                }
            }
        }
    }
    Ok(None)
}

/// Der Zugang, mit dem eine Website vom Webspace wiederhergestellt wurde.
pub(crate) struct Uebernahme<'a> {
    pub ziel: &'a Ziel,
    pub benutzer: &'a str,
    /// Der bestätigte Host-Schlüssel (OpenSSH-Form).
    pub host_schluessel: &'a str,
    /// `schluessel` oder `passwort`.
    pub anmeldung: &'static str,
    pub web: &'a str,
    pub publisher: &'a str,
    /// `daneben` oder `innen`.
    pub lage: &'static str,
}

/// Nach dem Wiederherstellen vom Webspace (die Schlüssel setzt die Werkstatt): Der Zugang, mit dem
/// die Sicherung geholt wurde, ersetzt den gesicherten; er hat eben funktioniert. Web-Ordner und
/// `publisher/` kommen aus dem Vorgang. Sind Rechner, Port, Benutzer oder Ordner andere als in der
/// Sicherung, gelten Adresse, HTTPS, Briefkasten und Prüfungen als ungeprüft (wie bei
/// [`ordner_setzen`] mit einem anderen Ordner).
pub(crate) async fn uebernehmen(z: &Status, u: &Uebernahme<'_>) -> Ergebnis<()> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let alt = sqlx::query_as::<_, Zeile>(
        "SELECT host, port, benutzer, host_schluessel, gezeigt, anmeldung, angemeldet, web_ordner, publisher_ordner, publisher_lage, \
         adresse, adresse_geprueft, https, briefkasten_bereit, briefkasten_sha256, erstellt, geaendert FROM webspace WHERE id = 1",
    )
    .fetch_optional(&mut *tx)
    .await?;
    // Fand die Suche publisher/ neben einem anderen Ordner (public_html neben dem Ordner einer
    // weiteren Domain), gilt der Web-Ordner der Sicherung, wenn ihr publisher/ zu ihm gehört.
    let web = match &alt {
        Some(w) if w.publisher_ordner.as_deref() == Some(u.publisher) => {
            w.web_ordner.as_deref().filter(|web| eltern_absolut(u.publisher) == if u.lage == "innen" { *web } else { eltern_absolut(web) })
        }
        _ => None,
    }
    .unwrap_or(u.web)
    .to_string();
    let gleich = alt.as_ref().is_some_and(|w| {
        w.host == u.ziel.host && w.port == i64::from(u.ziel.port) && w.benutzer == u.benutzer && w.web_ordner.as_deref() == Some(web.as_str()) && w.publisher_ordner.as_deref() == Some(u.publisher)
    });
    if gleich {
        sqlx::query(crate::db::sql!(
            "UPDATE webspace SET host_schluessel = $1, gezeigt = NULL, anmeldung = $2, angemeldet = {JETZT}, publisher_lage = $3, geaendert = {JETZT} WHERE id = 1"
        ))
        .bind(u.host_schluessel)
        .bind(u.anmeldung)
        .bind(u.lage)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query("DELETE FROM webspace_dateien").execute(&mut *tx).await?;
        sqlx::query("DELETE FROM einstellungen WHERE schluessel IN ($1, $2)").bind(super::pruefung::EINSTELLUNG).bind(super::probe::EINSTELLUNG).execute(&mut *tx).await?;
        super::abgleich::vergessen(&mut tx).await?;
        sqlx::query("DELETE FROM webspace").execute(&mut *tx).await?;
        sqlx::query(crate::db::sql!(
            "INSERT INTO webspace (id, host, port, benutzer, host_schluessel, anmeldung, angemeldet, web_ordner, publisher_ordner, publisher_lage) \
             VALUES (1, $1, $2, $3, $4, $5, {JETZT}, $6, $7, $8)"
        ))
        .bind(&u.ziel.host)
        .bind(i64::from(u.ziel.port))
        .bind(u.benutzer)
        .bind(u.host_schluessel)
        .bind(u.anmeldung)
        .bind(&web)
        .bind(u.publisher)
        .bind(u.lage)
        .execute(&mut *tx)
        .await?;
        nichts_hochgeladen(z);
    }
    tx.commit().await?;
    Ok(())
}

/// Ist das der Name eines inneren `publisher/` (`.publisher-<16 hex>`)?
pub fn ist_innen_name(n: &str) -> bool { n.strip_prefix(".publisher-").is_some_and(|r| r.len() == 16 && r.bytes().all(|b| b.is_ascii_hexdigit())) }

/// Die festen Dateien in `publisher/`, die zu keiner Ausgabe gehören: Merkzeichen und `.htaccess`.
pub fn publisher_feste_dateien(website: Uuid) -> Vec<(&'static str, Vec<u8>)> {
    vec![(MERKZEICHEN, merkzeichen(website).into_bytes()), (".htaccess", HTACCESS_PUBLISHER.as_bytes().to_vec())]
}

/// `webspace_ordner_setzen {webOrdner, quarantaene?}`: wählt den Web-Ordner und legt `publisher/`
/// an. Liegt im Web-Ordner schon etwas (außer dem eigenen `publisher/` und `.well-known` als
/// gewöhnlichem Ordner mit dem, was [`well_known_geduldet`] nennt), bricht der Befehl ab und nennt
/// es (`webordner_belegt`, Namen sichtbar gemacht); mit `quarantaene` wandert es nach
/// `publisher/quarantaene/einrichtung-<zeit>/`, Fremdes aus `.well-known/` mit seinem Pfad. Einen
/// Ordner mit `.ssh` (einen Heimatordner) nimmt sie nie (`webordner_heim`).
pub async fn ordner_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let z = &k.z;
    let gewaehlt: String = arg(a, "webOrdner")?;
    let quarantaene: bool = arg_opt(a, "quarantaene")?.unwrap_or(false);
    if !verbindung::absolut_sicher(&gewaehlt) || gewaehlt == "/" {
        return Err(Fehler::ungueltig("Der Web-Ordner ist ein absoluter Pfad auf dem Webspace (nicht „/“).").mit_details(json!({ "feld": "webOrdner" })));
    }
    let website = website(z).await?;
    let _sperre = super::sperren(z).await;
    let w = zeile(z).await?.ok_or_else(nicht_eingerichtet)?;
    let s = verbindung::verbinden(&zugang(z, &w).await?).await?;
    let r = ordner_einrichten(&s, &w, &gewaehlt, quarantaene, website).await;
    s.schliessen().await;
    let e = r?;
    let mut tx = crate::db::schreiben(&z.db).await?;
    if w.web_ordner.as_deref() != Some(e.web.as_str()) || w.publisher_ordner.as_deref() != Some(e.publisher.as_str()) {
        // Ein anderer Ordner: Was dort liegt, weiß die Werkstatt nicht; Adresse und Briefkasten
        // werden neu geprüft.
        sqlx::query("DELETE FROM webspace_dateien").execute(&mut *tx).await?;
        sqlx::query("DELETE FROM einstellungen WHERE schluessel IN ($1, $2)").bind(super::pruefung::EINSTELLUNG).bind(super::probe::EINSTELLUNG).execute(&mut *tx).await?;
        super::abgleich::vergessen(&mut tx).await?;
        nichts_hochgeladen(z);
        sqlx::query("UPDATE webspace SET adresse = NULL, adresse_geprueft = NULL, https = NULL, briefkasten_bereit = NULL, briefkasten_sha256 = NULL WHERE id = 1")
            .execute(&mut *tx)
            .await?;
    }
    for (name, inhalt) in publisher_feste_dateien(website) {
        sqlx::query("INSERT INTO webspace_dateien (ort, pfad, groesse, sha256) VALUES ('publisher', $1, $2, $3) ON CONFLICT (ort, pfad) DO UPDATE SET groesse = excluded.groesse, sha256 = excluded.sha256, hochgeladen = excluded.hochgeladen")
            .bind(name)
            .bind(inhalt.len() as i64)
            .bind(crate::statik::sha256(&inhalt))
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query(crate::db::sql!("UPDATE webspace SET web_ordner = $1, publisher_ordner = $2, publisher_lage = $3, geaendert = {JETZT} WHERE id = 1"))
        .bind(&e.web)
        .bind(&e.publisher)
        .bind(e.lage)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    drop(_sperre);
    // Der Ort von .htpasswd geht in .htaccess ein.
    crate::statik::nachziehen(z).await;
    Ok(json!({ "webOrdner": e.web, "publisherOrdner": e.publisher, "publisherLage": e.lage, "verschoben": e.verschoben, "quarantaene": e.quarantaene }))
}

struct Eingerichtet {
    web: String,
    publisher: String,
    lage: &'static str,
    verschoben: usize,
    quarantaene: Option<String>,
}

async fn ordner_einrichten(s: &Sftp, w: &Zeile, gewaehlt: &str, quarantaene: bool, website: Uuid) -> Ergebnis<Eingerichtet> {
    let web = s.realpath(gewaehlt).await?;
    if !verbindung::absolut_sicher(&web) || web == "/" {
        return Err(Fehler::intern(format!("Der Webspace nennt einen ungültigen Pfad: {}", verbindung::sichtbar(&web))));
    }
    s.wurzel_pruefen(&web).await?;
    let inhalt = s.auflisten(&web, "").await?;
    if inhalt.iter().any(|e| e.name == ".ssh") {
        return Err(Fehler::neu(
            StatusCode::CONFLICT,
            "webordner_heim",
            "In diesem Ordner liegt .ssh mit SSH-Schlüsseln: Es ist dein Heimatordner, nicht der Ordner deiner Website. Wähle den Web-Ordner (oft public_html, htdocs oder html) oder lege beim Hoster einen eigenen an.",
        )
        .mit_details(json!({ "feld": "webOrdner" })));
    }

    // publisher/: der bisherige, wenn er noch passt; sonst daneben; sonst innen.
    let mut publisher: Option<(String, &'static str)> = None;
    if let (Some(alt_web), Some(alt_pub), Some(lage)) = (w.web_ordner.as_deref(), w.publisher_ordner.as_deref(), w.publisher_lage.as_deref()) {
        if alt_web == web && s.wurzel_pruefen(alt_pub).await.is_ok() {
            let eltern = eltern_absolut(alt_pub);
            let name = &alt_pub[eltern.len() + usize::from(eltern != "/")..];
            if eigener_publisher(s, eltern, name, website).await? {
                publisher = Some((alt_pub.to_string(), if lage == "innen" { "innen" } else { "daneben" }));
            }
        }
    }
    if publisher.is_none() {
        let eltern = eltern_absolut(&web).to_string();
        // Liegt der Web-Ordner direkt unter /, gibt es kein „daneben“, das nicht jeder sähe.
        if eltern != "/" && s.wurzel_pruefen(&eltern).await.is_ok() {
            let abs = verbindung::verbinden_pfad(&eltern, PUBLISHER)?;
            match s.art(&abs).await? {
                None => match s.ordner_sicherstellen(&eltern, PUBLISHER, RECHTE_PUBLISHER).await {
                    Ok(()) => publisher = Some((abs, "daneben")),
                    Err(f) if f.code == "webspace_rechte" => {}
                    Err(f) => return Err(f),
                },
                Some((Art::Ordner, _)) if eigener_publisher(s, &eltern, PUBLISHER, website).await? => publisher = Some((abs, "daneben")),
                Some(_) => {}
            }
        }
    }
    if publisher.is_none() {
        // Ein eigenes inneres publisher/ von früher?
        for e in inhalt.iter().filter(|e| e.art == Art::Ordner && ist_innen_name(&e.name)) {
            if eigener_publisher(s, &web, &e.name, website).await? {
                publisher = Some((verbindung::verbinden_pfad(&web, &e.name)?, "innen"));
                break;
            }
        }
    }
    let (publisher, lage) = match publisher {
        Some(p) => p,
        None => {
            let name = innen_name();
            s.ordner_sicherstellen(&web, &name, RECHTE_PUBLISHER).await?;
            (verbindung::verbinden_pfad(&web, &name)?, "innen")
        }
    };
    s.wurzel_pruefen(&publisher).await?;
    for (name, bytes) in publisher_feste_dateien(website) {
        s.schreiben_bytes(&publisher, name, &bytes, RECHTE_PRIVAT).await?;
    }

    // Was schon im Web-Ordner liegt. .well-known bleibt nur als gewöhnlicher Ordner, und darin nur,
    // was Hoster dort brauchen.
    let bisher = w.web_ordner.as_deref() == Some(web.as_str());
    let innen = (lage == "innen").then(|| &publisher[web.len() + 1..]);
    let well_known = inhalt.iter().any(|e| e.name == WELL_KNOWN && e.art == Art::Ordner);
    let mut fremd: Vec<verbindung::Eintrag> = inhalt
        .into_iter()
        .filter(|e| !(e.name == WELL_KNOWN && e.art == Art::Ordner) && Some(e.name.as_str()) != innen && !verbindung::ist_vorlaeufig(&e.name))
        .collect();
    if well_known && !bisher { fremd.extend(well_known_fremd(s, &web).await?); }
    if fremd.is_empty() || bisher {
        // Derselbe Web-Ordner wie bisher: Was dort liegt, ist meist die eigene Website; das
        // Hochladen unterscheidet Eigenes und Fremdes, der Abgleich bringt Fremdes in die
        // Quarantäne.
        return Ok(Eingerichtet { web, publisher, lage, verschoben: 0, quarantaene: None });
    }
    if !quarantaene {
        let namen: Vec<Value> = fremd.iter().take(100).map(|e| json!({ "name": verbindung::sichtbar(&e.name), "art": e.art, "groesse": e.groesse })).collect();
        return Err(Fehler::neu(
            StatusCode::CONFLICT,
            "webordner_belegt",
            format!("Im Web-Ordner liegen schon {} Einträge. Publisher verschiebt sie erst nach deiner Bestätigung in die Quarantäne (in publisher/, nicht von außen erreichbar); gelöscht wird nichts.", fremd.len()),
        )
        .mit_details(json!({ "eintraege": namen, "anzahl": fremd.len(), "webOrdner": web })));
    }
    let ziel = format!("{QUARANTAENE}/einrichtung-{}", Zeitpunkt::jetzt().formatieren("%Y%m%dT%H%M%SZ"));
    s.ordner_sicherstellen(&publisher, QUARANTAENE, RECHTE_PRIVAT).await?;
    s.ordner_sicherstellen(&publisher, &ziel, RECHTE_PRIVAT).await?;
    let mut verschoben = 0;
    for e in &fremd {
        if !crate::statik::pfad_sicher(&e.name) {
            return Err(Fehler::neu(
                crate::fehler::FREMDER_DIENST,
                "webspace_name",
                format!("Im Web-Ordner liegt ein Eintrag mit einem Namen, den Publisher nicht sicher verschieben kann ({:?}). Entferne ihn bitte selbst.", e.name),
            ));
        }
        s.verschieben((&web, &e.name), (&publisher, &format!("{ziel}/{}", e.name)), RECHTE_PRIVAT).await?;
        verschoben += 1;
    }
    Ok(Eingerichtet { web, publisher, lage, verschoben, quarantaene: Some(ziel) })
}

/// `webspace_trennen`: vergisst Zugang, Pfade, Prüfungen und Dateiliste und entfernt Passwort und
/// SSH-Schlüssel aus dem Schlüsselbund. Auf dem Webspace bleibt alles liegen, auch der eingetragene
/// öffentliche Schlüssel.
pub async fn trennen(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let _sperre = super::sperren(z).await;
    let mut tx = crate::db::schreiben(&z.db).await?;
    vergessen(z, &mut tx).await?;
    let n = sqlx::query("DELETE FROM webspace").execute(&mut *tx).await?.rows_affected();
    tx.commit().await?;
    drop(_sperre);
    crate::statik::nachziehen(z).await;
    Ok(json!({ "getrennt": n > 0 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_und_eltern() {
        assert_eq!(eltern_absolut("/home/kunde/html"), "/home/kunde");
        assert_eq!(eltern_absolut("/html"), "/");
        assert_eq!(eltern_absolut("/"), "/");
        assert!(ist_innen_name(&innen_name()));
        for n in [".publisher-", ".publisher-0123456789abcdeg", "publisher-0123456789abcdef", ".publisher-0123456789abcdef.tmp", ".publisher-website"] {
            assert!(!ist_innen_name(n), "{n}");
        }
        let id = Uuid::new_v4();
        let feste = publisher_feste_dateien(id);
        assert_eq!(feste[0].1, format!("{id}\n").into_bytes());
        assert!(String::from_utf8_lossy(&feste[1].1).contains("Require all denied"));
    }

    #[test]
    fn in_well_known_bleibt_wenig() {
        for gut in [".well-known/security.txt", ".well-known/acme-challenge/Abc-12_x", ".well-known/acme-challenge/x"] {
            assert!(well_known_geduldet(gut), "{gut}");
        }
        for fremd in [
            ".well-known/.htaccess",
            ".well-known/x.html",
            ".well-known/x.php",
            ".well-known/acme-challenge/x.php",
            ".well-known/acme-challenge/.htaccess",
            ".well-known/acme-challenge/",
            ".well-known/acme-challenge/a/b",
            ".well-known/pki-validation/x.txt",
            ".well-known/security.txt.php",
            "security.txt",
            ".well-known",
        ] {
            assert!(!well_known_geduldet(fremd), "{fremd}");
        }
        assert!(well_known_ordner(".well-known") && well_known_ordner(".well-known/acme-challenge"));
        assert!(!well_known_ordner(".well-known/pki-validation") && !well_known_ordner("a/.well-known"));
    }
}
