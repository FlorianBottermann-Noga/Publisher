//! Die Hülle: das Programmfenster um den Kern (`werkstatt/`).
//!
//! Der Kern öffnet keine Fenster und keine Dialoge. Was nur das Programmfenster kann, verlangt er
//! über [`Huelle`]: Publisher beenden oder neu starten (für ein Update), den Dialog des Systems
//! zum Wählen eines Ordners oder einer Datei zeigen und das Menü im Infobereich in der Sprache der
//! Oberfläche halten (docs/SICHERHEIT.md 10: Dateien kommen nur
//! über diesen Dialog oder einen Pfad, den der Betreiber selbst eingibt). Die Hülle meldet sich
//! nach dem Öffnen der Werkstatt an (`Werkstatt::huelle_setzen`); Tests und der Prüfserver haben
//! keine, dann antworten die Befehle, die sie brauchen, mit 409.
//!
//! Eine Sicherung speichert der Kern dorthin, wo der Betreiber es im Dialog „Speichern unter“
//! wählt ([`sicherung_speichern`]). Sie kann viele GiB groß sein und geht deshalb nicht durch die
//! Web-Engine, die jede Antwort ganz im Speicher hielte (`web::ANTWORT_GRENZE`).

use crate::betrieb::{self, sicherung};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use serde_json::{json, Value};
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

/// Die Antwort eines Dialogs: der gewählte Pfad, `None`, wenn der Betreiber abbricht.
pub type Wahl = Pin<Box<dyn Future<Output = Option<PathBuf>> + Send + 'static>>;

/// Die Antwort eines Dialogs, in dem der Betreiber mehrere Dateien wählen kann.
pub type Wahlen = Pin<Box<dyn Future<Output = Option<Vec<PathBuf>>> + Send + 'static>>;

/// Das Ergebnis von [`Huelle::als_pdf`]: geschrieben, oder warum nicht (für das Protokoll).
pub type Druck = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'static>>;

/// Was die Oberfläche auf die Frage der Hülle antwortet, ob sie schließen darf
/// (`werkstatt_schliessen`): Die Hülle schließt nie über Änderungen hinweg, die der Betreiber noch
/// nicht behalten oder verworfen hat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Schliessen {
    /// Die Frage ist angekommen; die Oberfläche sieht nach.
    Angekommen,
    /// Die Oberfläche zeigt „Änderungen speichern?“: Das Fenster muss zu sehen sein.
    Fragt,
    /// Nichts ist offen, oder der Betreiber hat entschieden.
    Ja,
    /// Der Betreiber bleibt.
    Nein,
}

impl Schliessen {
    /// Die Antwort aus `{antwort}`; eine andere gibt es nicht.
    pub fn aus(s: &str) -> Option<Schliessen> {
        Some(match s {
            "angekommen" => Schliessen::Angekommen,
            "fragt" => Schliessen::Fragt,
            "ja" => Schliessen::Ja,
            "nein" => Schliessen::Nein,
            _ => return None,
        })
    }
}

/// Was der Kern von der Hülle braucht.
pub trait Huelle: Send + Sync {
    /// Beendet Publisher geordnet, wie beim Schließen des Fensters: Websites schließen, Sperre
    /// freigeben. Kehrt sofort zurück; das Beenden geschieht danach.
    fn beenden(&self);

    /// Beendet Publisher wie [`Huelle::beenden`] und startet danach das installierte Programm, also die
    /// neue Fassung (Updates unter Linux). Vorgabe: nur beenden.
    fn neu_starten(&self) { self.beenden() }

    /// Die Antwort der Oberfläche auf die Frage der Hülle, ob sie schließen darf
    /// (`werkstatt_schliessen`). Ohne offene Frage bewirkt sie nichts: Die Oberfläche kann Publisher
    /// damit nicht von sich aus beenden. Vorgabe: nichts.
    fn schliessen_antwort(&self, _antwort: Schliessen) {}

    /// Zeigt den Dialog des Systems zum Wählen eines Ordners.
    fn ordner_waehlen(&self) -> Wahl;

    /// Zeigt den Dialog des Systems zum Wählen einer Datei mit einer der `endungen` (ohne Punkt).
    fn datei_waehlen(&self, endungen: &[&str]) -> Wahl;

    /// Die Sprache der Oberfläche hat sich geändert (`werkstatt_sprache_setzen`); das Menü des
    /// Symbols im Infobereich folgt ihr. Vorgabe: nichts.
    fn sprache_geaendert(&self, _sprache: &str) {}

    /// Zeigt den Dialog des Systems „Speichern unter“ mit dem Vorschlag `name`. Vorgabe: kein
    /// Dialog, als bräche der Betreiber ab.
    fn speichern_unter(&self, _name: &str) -> Wahl { Box::pin(async { None }) }

    /// Zeigt den Dialog des Systems zum Wählen einer oder mehrerer Dateien beliebiger Art (für die
    /// Bibliothek). Vorgabe: kein Dialog, als bräche der Betreiber ab.
    fn dateien_waehlen(&self) -> Wahlen { Box::pin(async { None }) }

    /// Legt den Wiederherstellungsschlüssel `text` in die Zwischenablage, ohne dass der Verlauf der
    /// Zwischenablage oder die Cloud ihn mitnimmt, und leert sie nach einer Minute wieder, wenn er
    /// dann noch darin steht (unter Windows `crate::system::geheim_kopieren`,
    /// `werkstatt_schluessel_kopieren`). `None`: Das kann die Hülle hier nicht (Vorgabe; macOS,
    /// Linux); dann kopiert die Oberfläche selbst. Läuft in einem eigenen Thread und darf warten.
    fn geheim_kopieren(&self, _text: &str) -> Option<std::io::Result<()>> { None }

    /// Kann die Hülle das ([`Huelle::geheim_kopieren`] gibt dann nicht `None`)? Die Oberfläche
    /// fragt es vorher (`werkstatt_stand.ablageOhneVerlauf`): Kopiert sie selbst, muss sie es noch
    /// im Klick tun; nach einer Rückfrage beim Kern zählt WebKit ihn nicht mehr. Vorgabe: nein.
    fn kann_geheim_kopieren(&self) -> bool { false }

    /// Öffnet die geprüfte Adresse der Website (`https://…/`) im Browser des Systems
    /// (`werkstatt_website_ansehen`). `false`: Das kann die Hülle hier nicht (Vorgabe).
    fn im_browser_oeffnen(&self, _adresse: &str) -> bool { false }

    /// Bereitet den Druck dessen vor, was das Fenster gerade für den Druck zeigt (`werkstatt_drucken`).
    /// `blatt`: Breite und Höhe des Blatts in Millimetern, wenn die Oberfläche ganze Blätter ohne
    /// Ränder druckt (der Druckbogen eines Texts); `None` für gewöhnliche Seiten. `true`: Die Hülle
    /// hat den Druckdialog selbst geöffnet (macOS: Dort hat `window.print()` in einem eingebetteten
    /// Fenster keine Wirkung). `false` (Vorgabe): Die Oberfläche ruft `window.print()` selbst; die
    /// Hülle hat sich höchstens das Blatt gemerkt (Linux: WebKitGTK nimmt Papier und Ränder aus der
    /// Seiteneinrichtung des Dialogs, nicht aus `@page`).
    fn drucken(&self, _blatt: Option<(f64, f64)>) -> bool { false }

    /// Kann die Hülle den Druck ohne Dialog als PDF schreiben ([`Huelle::als_pdf`])? Vorgabe: nein;
    /// dann wählt der Betreiber „Als PDF speichern“ im Druckdialog des Systems.
    fn kann_pdf(&self) -> bool { false }

    /// Schreibt, was das Fenster gerade für den Druck zeigt, als PDF nach `ziel`: Blätter von
    /// `breite_mm` × `hoehe_mm` ohne Ränder (die Ränder stehen im Blatt selbst), mit Hintergründen,
    /// ohne Kopf- und Fußzeile der Engine. So entsteht das PDF aus demselben Satz wie die
    /// Seitenansicht (docs/EDITOR.md, „Drucken und PDF“). Nur wo [`Huelle::kann_pdf`] es zusagt.
    fn als_pdf(&self, _ziel: &std::path::Path, _breite_mm: f64, _hoehe_mm: f64) -> Druck {
        Box::pin(async { Err("Hier gibt es kein PDF ohne Druckdialog.".to_string()) })
    }
}

/// `werkstatt_drucken {breiteMm?, hoeheMm?}`: der Druckdialog des Systems für das, was die
/// Oberfläche für den Druck aufgebaut hat; mit den Maßen druckt sie ganze Blätter ohne Ränder.
/// Antwort `{gedruckt}`: `false` heißt, die Oberfläche ruft `window.print()` selbst.
pub fn drucken(h: &dyn Huelle, blatt: Option<(f64, f64)>) -> Ergebnis<Value> {
    if blatt.is_some_and(|(b, h)| !(BLATT_MM.contains(&b) && BLATT_MM.contains(&h))) {
        return Err(Fehler::ungueltig("Die Größe des Blatts passt nicht."));
    }
    Ok(json!({ "gedruckt": h.drucken(blatt) }))
}

/// Kleinstes und größtes Blatt für [`text_als_pdf`], in Millimetern (A6 bis über A2 hinaus).
const BLATT_MM: std::ops::RangeInclusive<f64> = 90.0..=700.0;

/// `werkstatt_text_pdf {id, breiteMm, hoeheMm}`: speichert den Druckbogen, den die Oberfläche für
/// den Text `id` aufgebaut hat, als PDF dorthin, wo der Betreiber es im Dialog „Speichern unter“
/// wählt (Vorschlag: der Titel mit `.pdf`). Das PDF schreibt die Web-Engine des Fensters; es zeigt
/// deshalb genau den Satz der Seitenansicht. Erst unter vorläufigem Namen daneben, dann umbenannt.
/// Antwort `{gespeichert}`: Pfad oder `null` (abgebrochen); `{gespeichert: null, dialog: true}`,
/// wo die Hülle das nicht kann: Dann druckt die Oberfläche über den Dialog des Systems.
pub async fn text_als_pdf(h: &dyn Huelle, z: &Status, id: uuid::Uuid, breite_mm: f64, hoehe_mm: f64) -> Ergebnis<Value> {
    if !(BLATT_MM.contains(&breite_mm) && BLATT_MM.contains(&hoehe_mm)) {
        return Err(Fehler::ungueltig("Die Größe des Blatts passt nicht."));
    }
    let titel = crate::inhalte::texte::lesen(z, id).await?.kopf.titel;
    if !h.kann_pdf() {
        return Ok(json!({ "gespeichert": null, "dialog": true }));
    }
    let Some(ziel) = h.speichern_unter(&crate::dokumente::dateiname(&titel, "pdf")).await else {
        return Ok(json!({ "gespeichert": null }));
    };
    let mut teil = ziel.as_os_str().to_owned();
    teil.push(".publisher-teil");
    let teil = PathBuf::from(teil);
    let geschrieben = match h.als_pdf(&teil, breite_mm, hoehe_mm).await {
        Ok(()) => tokio::fs::rename(&teil, &ziel).await.map_err(|f| f.to_string()),
        Err(f) => Err(f),
    };
    if let Err(f) = geschrieben {
        let _ = tokio::fs::remove_file(&teil).await;
        tracing::warn!("PDF speichern: {f}");
        return Err(Fehler::intern("Das PDF ließ sich dort nicht speichern. Wähle einen anderen Ort oder drucke es über „Drucken“ als PDF."));
    }
    Ok(json!({ "gespeichert": ziel.display().to_string() }))
}

/// Speichert die Sicherung `id` der Website `z` dorthin, wo der Betreiber es im Dialog wählt
/// (`werkstatt_sicherung_speichern`). Den Pfad nennt nur der Dialog, nie die Oberfläche; die
/// Antwort nennt ihn zur Bestätigung (`gespeichert`, `null` nach Abbrechen).
/// Speichert `quelle` unter `ziel`: erst unter einem vorläufigen Namen daneben, dann umbenannt.
/// Bricht das Kopieren ab, bleibt am gewählten Ort kein halber Rest, und eine Datei, die dort
/// schon lag, bleibt ganz.
pub async fn kopieren_nach(quelle: &std::path::Path, ziel: &std::path::Path) -> std::io::Result<()> {
    let mut teil = ziel.as_os_str().to_owned();
    teil.push(".publisher-teil");
    let teil = PathBuf::from(teil);
    let kopiert = match tokio::fs::copy(quelle, &teil).await {
        Ok(_) => tokio::fs::rename(&teil, ziel).await,
        Err(f) => Err(f),
    };
    if kopiert.is_err() {
        let _ = tokio::fs::remove_file(&teil).await;
    }
    kopiert
}

pub async fn sicherung_speichern(h: &dyn Huelle, z: &Status, id: &str) -> Ergebnis<Value> {
    let nicht_da = || Fehler::nicht_gefunden("Diese Sicherung gibt es nicht (mehr).");
    let id = id.trim_end_matches(".age");
    let orte = betrieb::orte(z).await?;
    let eintrag = sicherung::eintrag_lesen(&orte, id).ok_or_else(nicht_da)?;
    let quelle = sicherung::datei(&orte, id).ok_or_else(nicht_da)?;
    let Some(ziel) = h.speichern_unter(&sicherung::dateiname(&eintrag)).await else {
        return Ok(json!({ "gespeichert": null }));
    };
    if let Err(f) = kopieren_nach(&quelle, &ziel).await {
        tracing::warn!("Sicherung speichern: {f}");
        return Err(Fehler::intern("Die Sicherung ließ sich dort nicht speichern. Wähle einen anderen Ort mit genug Platz."));
    }
    Ok(json!({ "gespeichert": ziel.display().to_string() }))
}
