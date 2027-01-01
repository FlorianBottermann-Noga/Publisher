//! Die Dateiablage: privat unter `<daten>/dateien/<sha256>`, öffentlich (nur Bilder ohne
//! Metadaten, die die aktuelle Veröffentlichung enthält) unter `<daten>/oeffentlich/<sha256 der
//! öffentlichen Datei>`.
//!
//! Inhaltsadressiert: Dieselbe Datei liegt nur einmal auf der Platte, egal wie oft sie
//! hochgeladen wird. Hochgeladene Dateien laufen erst in eine Eingangsdatei (während der
//! SHA-256 mitläuft), damit nie eine halbe Datei unter einem Hash liegt. Umbenannt wird erst,
//! nachdem ihr Eintrag in der Datenbank steht (`Angenommen::festschreiben`): Löscht jemand
//! gleichzeitig den letzten Eintrag mit demselben Hash und entfernt die Datei, legt das
//! Hochladen sie danach wieder hin, statt auf eine verschwundene Datei zu zeigen.

use super::erkennen;
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use axum::extract::multipart::{Field, MultipartError};
use axum::body::Bytes;
use futures_util::{Stream, StreamExt};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

/// Höchstgröße einer Datei der Bibliothek (2 GiB, auch für Filme). So groß kommt eine Datei nur
/// über den Dialog des Systems herein ([`annehmen_von_platte`]): Der Kern liest sie dann selbst
/// von der Platte, in Stücken.
pub const MAX_DATEI: u64 = 2 * 1024 * 1024 * 1024;

/// Höchstgröße einer Datei, die durch das Fenster kommt (`POST /api/medien`, Ziehen und Ablegen):
/// Die Web-Engine reicht den Körper einer Anfrage nur ganz weiter und hielte eine größere Datei
/// ganz im Speicher (`web::KOERPER_GRENZE`).
pub const MAX_UEBER_FENSTER: u64 = 100 * 1024 * 1024;
const _: () = assert!(MAX_UEBER_FENSTER <= MAX_DATEI);

pub fn privat(z: &Status) -> PathBuf {
    z.konfig.daten.join("dateien")
}

pub fn oeffentlich(z: &Status) -> PathBuf {
    z.konfig.daten.join("oeffentlich")
}

/// Der Pfad einer Datei. Der Hash kommt nur aus der Datenbank (geprüft auf 64 Hex-Zeichen),
/// nie aus einer Anfrage, und ist damit kein Weg aus dem Ordner hinaus.
pub fn pfad(z: &Status, sha256: &str) -> PathBuf {
    privat(z).join(sha256)
}

/// Eine angenommene Datei, bevor ihre Angaben in der Datenbank stehen.
pub struct Angenommen {
    pub sha256: String,
    pub groesse: i64,
    pub typ: &'static str,
    eingang: Eingang,
}

impl Angenommen {
    /// Legt die Datei unter ihrem Hash ab (nach dem Eintrag in der Datenbank). Eine schon
    /// vorhandene gleiche Datei wird ersetzt; der Inhalt ist derselbe.
    pub async fn festschreiben(mut self, z: &Status) -> Ergebnis<()> {
        if let Some(e) = self.eingang.0.take() {
            if let Err(f) = tokio::fs::rename(&e, pfad(z, &self.sha256)).await {
                let _ = tokio::fs::remove_file(&e).await;
                return Err(f.into());
            }
        }
        Ok(())
    }
}


/// Entfernt die Eingangsdatei, wenn die Annahme scheitert.
struct Eingang(Option<PathBuf>);

impl Drop for Eingang {
    fn drop(&mut self) {
        if let Some(p) = self.0.take() {
            let _ = std::fs::remove_file(p);
        }
    }
}

pub fn uebertragung(e: MultipartError) -> Fehler {
    if e.status() == axum::http::StatusCode::PAYLOAD_TOO_LARGE {
        zu_gross_fuer_das_fenster()
    } else {
        Fehler::ungueltig("Die Übertragung der Datei ist abgebrochen. Bitte versuche es noch einmal.")
    }
}

pub fn zu_gross() -> Fehler {
    Fehler::zu_gross("Eine Datei darf höchstens 2 GB groß sein.")
}

/// Größer als [`MAX_UEBER_FENSTER`], durch das Fenster: Über „Hochladen“ (Dialog des Systems)
/// geht sie.
pub fn zu_gross_fuer_das_fenster() -> Fehler {
    Fehler::zu_gross(format!(
        "Durch Ziehen und Ablegen gehen Dateien bis {} MB. Größere Dateien bis 2 GB wählst du über „Hochladen“.",
        MAX_UEBER_FENSTER / (1024 * 1024)
    ))
}

/// Nimmt ein Feld einer mehrteiligen Anfrage an (höchstens [`MAX_UEBER_FENSTER`]).
pub async fn annehmen(z: &Status, feld: &mut Field<'_>, name: &str) -> Ergebnis<Angenommen> {
    annehmen_aus(z, feld.map(|s| s.map_err(uebertragung)), name, MAX_UEBER_FENSTER, zu_gross_fuer_das_fenster).await
}

/// Nimmt eine Datei an, die der Betreiber im Dialog des Systems gewählt hat (höchstens
/// [`MAX_DATEI`]). Der Pfad kommt nur aus diesem Dialog, nie aus einer Anfrage
/// (docs/SICHERHEIT.md 10).
pub async fn annehmen_von_platte(z: &Status, pfad: &Path, name: &str) -> Ergebnis<Angenommen> {
    let datei = tokio::fs::File::open(pfad).await.map_err(|f| {
        tracing::warn!("Datei für die Bibliothek nicht lesbar: {f}");
        Fehler::ungueltig(format!("„{name}“ ließ sich nicht lesen."))
    })?;
    if datei.metadata().await.is_ok_and(|m| m.len() > MAX_DATEI) {
        return Err(zu_gross());
    }
    let lesen = tokio_util::io::ReaderStream::with_capacity(datei, 256 * 1024);
    annehmen_aus(z, lesen.map(|s| s.map_err(|_| Fehler::ungueltig(format!("„{name}“ ließ sich nicht ganz lesen.")))), name, MAX_DATEI, zu_gross).await
}

/// Nimmt Bytes an, die der Kern selbst gelesen hat (die Bilder eines Word-Dokuments,
/// `dokumente::text_aus_dokument`; höchstens [`MAX_DATEI`]).
pub async fn annehmen_bytes(z: &Status, daten: Vec<u8>, name: &str) -> Ergebnis<Angenommen> {
    annehmen_aus(z, futures_util::stream::once(async move { Ok(Bytes::from(daten)) }), name, MAX_DATEI, zu_gross).await
}

/// Schreibt die Stücke in die Ablage (Größe begrenzt, SHA-256 nebenbei) und erkennt den Typ an
/// den ersten Bytes.
async fn annehmen_aus(z: &Status, quelle: impl Stream<Item = Ergebnis<Bytes>>, name: &str, grenze: u64, zu_gross: fn() -> Fehler) -> Ergebnis<Angenommen> {
    let mut quelle = std::pin::pin!(quelle);
    let ordner = privat(z);
    tokio::fs::create_dir_all(&ordner).await?;
    let eingang_pfad = ordner.join(format!(".eingang-{}", uuid::Uuid::new_v4().simple()));
    let eingang = Eingang(Some(eingang_pfad.clone()));
    let mut datei = crate::rechte::anlegen(&eingang_pfad).await?;
    let mut hasher = Sha256::new();
    let mut groesse: u64 = 0;
    let mut kopf: Vec<u8> = Vec::with_capacity(erkennen::KOPF_BYTES);
    while let Some(stueck) = quelle.next().await.transpose()? {
        groesse += stueck.len() as u64;
        if groesse > grenze {
            return Err(zu_gross());
        }
        if kopf.len() < erkennen::KOPF_BYTES {
            let n = (erkennen::KOPF_BYTES - kopf.len()).min(stueck.len());
            kopf.extend_from_slice(&stueck[..n]);
        }
        hasher.update(&stueck);
        datei.write_all(&stueck).await?;
    }
    if groesse == 0 {
        return Err(Fehler::ungueltig("Die Datei ist leer."));
    }
    datei.flush().await?;
    datei.sync_all().await?;
    drop(datei);
    let sha256 = hex::encode(hasher.finalize());
    let typ = erkennen::typ_erkennen(&kopf, name);
    Ok(Angenommen { sha256, groesse: groesse as i64, typ, eingang })
}

/// Legt `daten` unter `name` in die öffentliche Ablage, über eine Zwischendatei (nie als fester
/// Link auf das Original: Die öffentliche Datei ist eine eigene Datei ohne Metadaten). Eine schon
/// vorhandene Datei gleichen Namens hat denselben Inhalt und bleibt.
pub async fn oeffentlich_ablegen(z: &Status, name: &str, daten: &[u8]) -> Ergebnis<()> {
    if name.len() != 64 || !name.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Fehler::intern("Ungültiger Name in der öffentlichen Ablage."));
    }
    if tokio::fs::try_exists(oeffentlich(z).join(name)).await? {
        return Ok(());
    }
    let ordner = oeffentlich(z);
    tokio::fs::create_dir_all(&ordner).await?;
    let zwischen = ordner.join(format!(".kopie-{}", uuid::Uuid::new_v4().simple()));
    let mut wache = Eingang(Some(zwischen.clone()));
    let mut f = crate::rechte::anlegen(&zwischen).await?;
    f.write_all(daten).await?;
    f.flush().await?;
    f.sync_all().await?;
    drop(f);
    tokio::fs::rename(&zwischen, ordner.join(name)).await?;
    wache.0 = None;
    Ok(())
}

/// Entfernt alles aus der öffentlichen Ablage, was nicht in `behalten` steht. Zwischendateien
/// (`.kopie-…`) bleiben eine Stunde, damit eine laufende Ablage nicht ihre Datei verliert.
pub async fn oeffentlich_aufraeumen(z: &Status, behalten: &std::collections::BTreeSet<String>) -> Ergebnis<u64> {
    let ordner = oeffentlich(z);
    let mut eintraege = match tokio::fs::read_dir(&ordner).await {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e.into()),
    };
    let mut n = 0;
    while let Some(e) = eintraege.next_entry().await? {
        let name = e.file_name().to_string_lossy().into_owned();
        if behalten.contains(&name) { continue; }
        if name.starts_with('.') {
            let alt = e.metadata().await.ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|d| d > std::time::Duration::from_secs(3600));
            if !alt { continue; }
        }
        match tokio::fs::remove_file(e.path()).await {
            Ok(()) => n += 1,
            Err(f) if f.kind() == std::io::ErrorKind::NotFound => {}
            Err(f) => tracing::warn!("Öffentliche Datei {name} ließ sich nicht entfernen: {f}"),
        }
    }
    Ok(n)
}

/// Entfernt Eingangsdateien (`.eingang-*`), die älter als einen Tag sind: Reste einer Annahme, die
/// ein Absturz oder das Beenden mitten im Kopieren liegen ließ ([`Eingang`] räumt sonst selbst auf).
/// Ebenso, was das endgültige Löschen beiseite liegen ließ ([`beiseite_aufraeumen`]).
pub async fn eingang_aufraeumen(z: &Status) -> Ergebnis<u64> {
    let mut eintraege = match tokio::fs::read_dir(privat(z)).await {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e.into()),
    };
    let mut n = 0;
    let mut beiseite = Vec::new();
    while let Some(e) = eintraege.next_entry().await? {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with(BEISEITE) {
            beiseite.push(name);
            continue;
        }
        if !name.starts_with(".eingang-") { continue; }
        let alt = e.metadata().await.ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|d| d > std::time::Duration::from_secs(24 * 3600));
        if alt && tokio::fs::remove_file(e.path()).await.is_ok() { n += 1; }
    }
    Ok(n + beiseite_aufraeumen(z, beiseite).await?)
}

/// So beginnt der Name einer Datei, die das endgültige Löschen beiseitegelegt hat:
/// `.loeschen-<sha256>-<Zufall>`.
const BEISEITE: &str = ".loeschen-";

/// Eine private Datei, die das endgültige Löschen beiseitegelegt hat, bis feststeht, ob ihr
/// letzter Eintrag wirklich aus der Datenbank ist ([`beiseitelegen`]).
pub struct Beiseite {
    ort: PathBuf,
    beiseite: PathBuf,
}

/// Legt die private Datei `sha256` beiseite, in der Transaktion, die ihren letzten Eintrag löscht.
/// Nach dem Commit verschwindet sie ([`Beiseite::entfernen`]); scheitert er, kommt sie zurück
/// ([`Beiseite::zuruecklegen`]). Die öffentliche Kopie bleibt, solange eine Veröffentlichung sie
/// braucht (danach räumt `website::aufraeumen` sie ab).
///
/// `None`: Es gibt die Datei nicht, oder sie ließ sich nicht bewegen (etwa unter Windows, solange
/// ein anderes Programm sie offen hält). Dann bleibt sie liegen wie bisher, und das Löschen des
/// Eintrags geht weiter: Ein Hindernis an einer Datei soll den Papierkorb nicht aufhalten.
pub async fn beiseitelegen(z: &Status, sha256: &str) -> Option<Beiseite> {
    let ort = pfad(z, sha256);
    let beiseite = privat(z).join(format!("{BEISEITE}{sha256}-{}", uuid::Uuid::new_v4().simple()));
    match tokio::fs::rename(&ort, &beiseite).await {
        Ok(()) => Some(Beiseite { ort, beiseite }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            tracing::warn!("Datei {sha256} ließ sich nicht entfernen: {e}");
            None
        }
    }
}

impl Beiseite {
    /// Der Eintrag ist aus der Datenbank: Die Datei verschwindet.
    pub async fn entfernen(self) {
        if let Err(e) = tokio::fs::remove_file(&self.beiseite).await {
            if e.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!("Datei {} ließ sich nicht entfernen: {e}", self.beiseite.display());
            }
        }
    }

    /// Der Commit ist gescheitert, den Eintrag gibt es noch: Die Datei liegt wieder an ihrem Ort.
    pub async fn zuruecklegen(self) {
        if let Err(e) = tokio::fs::rename(&self.beiseite, &self.ort).await {
            if e.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!("Datei {} ließ sich nicht zurücklegen: {e}", self.beiseite.display());
            }
        }
    }
}

/// Räumt auf, was beiseite liegen blieb (das Programm endete mitten im endgültigen Löschen, oder
/// Entfernen oder Zurücklegen scheiterte): Braucht ein Eintrag die Datei und fehlt sie an ihrem
/// Ort, kommt sie zurück; sonst verschwindet sie. Liefert, wie viele verschwanden.
///
/// Mit der Schreibsperre der Datenbank: Ein endgültiges Löschen, das gerade läuft, hält sie vom
/// Beiseitelegen bis zum Commit; hier ist es also ganz davor oder ganz danach.
async fn beiseite_aufraeumen(z: &Status, namen: Vec<String>) -> Ergebnis<u64> {
    if namen.is_empty() {
        return Ok(0);
    }
    let mut tx = crate::db::schreiben(&z.db).await?;
    let mut n = 0;
    for name in namen {
        let Some(sha256) = name.strip_prefix(BEISEITE).and_then(|r| r.split('-').next()).filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())) else { continue };
        let gebraucht: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM medien WHERE sha256 = $1)").bind(sha256).fetch_one(&mut *tx).await?;
        let beiseite = privat(z).join(&name);
        let ort = pfad(z, sha256);
        let r = if gebraucht && tokio::fs::symlink_metadata(&ort).await.is_err() {
            tokio::fs::rename(&beiseite, &ort).await
        } else {
            tokio::fs::remove_file(&beiseite).await.map(|()| n += 1)
        };
        match r {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => tracing::warn!("Beiseitegelegte Datei {name} ließ sich nicht aufräumen: {e}"),
        }
    }
    Ok(n)
}
