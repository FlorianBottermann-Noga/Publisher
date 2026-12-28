//! Aufräumen nach Löschpflichten: öffentliche Ablage und alte Veröffentlichungen.
//!
//! - **Öffentliche Ablage** (`<daten>/oeffentlich`): Darin bleibt nur, was die aktuelle
//!   Veröffentlichung zeigt (und nur Bilder). Ein zurückgezogenes Bild ist damit gleich nach der
//!   nächsten Veröffentlichung auch auf der Platte weg, ebenso die kleineren Größen und neu
//!   kodierten Kopien älterer Fassungen.
//! - **Alte Veröffentlichungen** (`veroeffentlichungen`): Die aktuelle und die vorige bleiben
//!   immer. Ältere löscht das Aufräumen, sobald sie länger als [`AUFBEWAHRUNG_TAGE`] nicht mehr
//!   die aktuelle sind.
//! - **Logos** (ab 0.1.7, `website_logos`): Logos, die weder der Entwurf noch eine der
//!   verbliebenen Veröffentlichungen nennt, fallen eine Stunde nach dem Hochladen weg
//!   (`rahmen::aufraeumen`).
//! - **Schlüssel verschlüsselter Inhalte** (ab 1.0.0, Schlüsselbund): Was weder der Entwurf noch
//!   die neueste Veröffentlichung geschützt zeigt, verliert seinen Schlüssel
//!   (`statik::schluessel_aufraeumen`, auch nach jeder Veröffentlichung).
//!
//! Läuft in jeder Hintergrundrunde (`betrieb`) und nach jeder Veröffentlichung (nur die Ablage).
//! Eine Sperre hält das Aufräumen von einer laufenden Veröffentlichung fern, deren Bilder schon
//! liegen, deren Stand aber noch nicht feststeht.

use crate::fehler::Ergebnis;
use crate::web::Status;
use crate::zeit::{Dauer, Zeitpunkt};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

/// So viele Veröffentlichungen bleiben immer: die aktuelle und die vorige.
pub const BEHALTEN: i32 = 2;
/// So lange bleibt eine ältere Veröffentlichung, nachdem sie abgelöst wurde. Fest, weil die
/// Werkstatt keine einstellbare Aufbewahrung mehr hat; 90 Tage war die bisherige Vorgabe.
pub const AUFBEWAHRUNG_TAGE: u32 = 90;

/// Was eine Runde getan hat (für das Protokoll und Tests).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Aufgeraeumt {
    /// Aus der öffentlichen Ablage entfernte Dateien.
    pub dateien: u64,
    /// Gelöschte alte Veröffentlichungen.
    pub veroeffentlichungen: u64,
    /// Gelöschte Logos, die weder Entwurf noch eine aufbewahrte Veröffentlichung nennt (ab 0.1.7).
    pub logos: u64,
}

impl Aufgeraeumt {
    pub fn etwas(&self) -> bool { *self != Aufgeraeumt::default() }
}

/// Die Sperre der öffentlichen Ablage, je Datenbank im Prozess. Dieselbe Sperre hält jede
/// Veröffentlichung bis zu ihrem Ende.
pub(crate) async fn ablage_sperren(z: &Status) -> tokio::sync::OwnedMutexGuard<()> {
    static SPERREN: OnceLock<Mutex<HashMap<PathBuf, Arc<tokio::sync::Mutex<()>>>>> = OnceLock::new();
    let sperre = {
        let mut m = SPERREN.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
        m.entry(z.konfig.datenbank()).or_default().clone()
    };
    sperre.lock_owned().await
}

/// Eine Runde: alte Veröffentlichungen, dann die öffentliche Ablage.
pub async fn aufraeumen(z: &Status) -> Ergebnis<Aufgeraeumt> {
    let veroeffentlichungen = alte_loeschen(z, AUFBEWAHRUNG_TAGE).await?;
    let dateien = ablage_aufraeumen(z).await?;
    let logos = super::rahmen::aufraeumen(z).await?;
    // Schlüssel verschlüsselter Inhalte, die nichts mehr braucht (etwa nach dem Leeren des
    // Papierkorbs).
    crate::statik::schluessel_aufraeumen(z).await;
    let a = Aufgeraeumt { dateien, veroeffentlichungen, logos };
    if a.etwas() {
        tracing::info!(dateien = a.dateien, veroeffentlichungen = a.veroeffentlichungen, logos = a.logos, "Website: aufgeräumt");
    }
    Ok(a)
}

/// Löscht Veröffentlichungen außer den `BEHALTEN` neuesten, die seit mehr als `tage` Tagen nicht
/// mehr die aktuelle sind (ihre Nachfolgerin ist so alt). `tage` = 0: nichts.
async fn alte_loeschen(z: &Status, tage: u32) -> Ergebnis<u64> {
    if tage == 0 { return Ok(0); }
    let grenze = Zeitpunkt::jetzt() - Dauer::tage(i64::from(tage));
    Ok(sqlx::query(
        "DELETE FROM veroeffentlichungen \
         WHERE nummer <= (SELECT MAX(nummer) FROM veroeffentlichungen) - $2 \
         AND EXISTS (SELECT 1 FROM veroeffentlichungen n WHERE n.nummer > veroeffentlichungen.nummer AND n.erstellt < $1)",
    )
    .bind(grenze)
    .bind(BEHALTEN)
    .execute(&z.db)
    .await?
    .rows_affected())
}

/// Hält die öffentliche Ablage auf dem Stand der aktuellen Veröffentlichung; liefert die Zahl der
/// entfernten Dateien.
pub(super) async fn ablage_aufraeumen(z: &Status) -> Ergebnis<u64> {
    let _sperre = ablage_sperren(z).await;
    let kopf: Option<(i32, Zeitpunkt)> = sqlx::query_as("SELECT nummer, erstellt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_optional(&z.db).await?;
    let mut behalten = BTreeSet::new();
    if let Some((nummer, erstellt)) = kopf {
        let stand = super::stand_laden(z, nummer, erstellt).await?;
        // Nur Bilder; was eine alte Veröffentlichung sonst enthielt, wird nicht mehr ausgeliefert.
        for m in stand.medien.values().filter(|m| crate::medien::ist_bild(&m.typ)) {
            behalten.insert(m.sha256.clone());
        }
    }
    crate::medien::oeffentliche_ablage_aufraeumen(z, &behalten).await
}
