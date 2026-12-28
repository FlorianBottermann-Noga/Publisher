//! Wo eine geöffnete Website liegt, woher die Oberfläche kommt und welcher Schlüsselbund gilt.
//!
//! Die Werkstatt setzt die Pfade (Programmdatenordner des Systems, mitgelieferte Oberfläche) und
//! gibt jeder Website ihren Schlüsselbund und den Ordner für Sicherungen; Tests und der Prüfserver
//! nehmen Oberfläche und Themes aus dem Repository und einen Schlüsselbund im Arbeitsspeicher.

use crate::herkunft::Herkunft;
use crate::schluesselbund::Schluesselbund;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock};

/// Der Ordner für die Sicherungen aller Websites (`werkstatt.json`, `sicherungsordner`): Die
/// Werkstatt setzt ihn, jede Website liest ihn hier. `None`: jede Website sichert in ihren eigenen
/// Ordner (`<website>/sicherungen/`).
#[derive(Clone, Debug, Default)]
pub struct Sicherungsordner(Arc<RwLock<Option<PathBuf>>>);

impl Sicherungsordner {
    pub fn lesen(&self) -> Option<PathBuf> { self.0.read().unwrap_or_else(PoisonError::into_inner).clone() }
    pub fn setzen(&self, ordner: Option<PathBuf>) { *self.0.write().unwrap_or_else(PoisonError::into_inner) = ordner; }
}

/// Die Fassung dieses Programms (aus Cargo.toml).
pub const FASSUNG: &str = env!("CARGO_PKG_VERSION");

/// Name der Datenbank im Ordner einer Website.
pub const DATENBANK: &str = "werkstatt.sqlite";

#[derive(Clone, Debug)]
pub struct Konfig {
    /// Ordner der Website: `werkstatt.sqlite`, `dateien/` (Originale der Bibliothek),
    /// `oeffentlich/` (veröffentlichte Bilder ohne Metadaten), `sicherungen/` (ohne
    /// gewählten Ordner für Sicherungen und vor riskanten Schritten, wenn er fehlt); ab Phase 2
    /// `ausgabe/` (zuletzt erzeugter Stand).
    pub daten: PathBuf,
    /// Ordner der Oberfläche (HTML, CSS, JavaScript).
    pub oberflaeche: PathBuf,
    /// Ordner der Website-Gestaltungen.
    pub themes: PathBuf,
    /// Der Schlüsselbund der Werkstatt (`schluesselbund`).
    pub schluesselbund: Schluesselbund,
    /// Die Herkünfte von Werkstatt und Vorschau (`herkunft`): Die Vorschau nennt die Werkstatt
    /// in `frame-ancestors`, die Oberfläche bekommt die Adresse der Vorschau.
    pub herkunft: Herkunft,
    /// Der Ordner für Sicherungen, den die Werkstatt allen Websites gibt (geteilt).
    pub sicherungsordner: Sicherungsordner,
}

impl Konfig {
    pub fn neu(daten: impl Into<PathBuf>, oberflaeche: impl Into<PathBuf>, themes: impl Into<PathBuf>, schluesselbund: Schluesselbund) -> Konfig {
        Konfig { daten: daten.into(), oberflaeche: oberflaeche.into(), themes: themes.into(), schluesselbund, herkunft: Herkunft::default(), sicherungsordner: Sicherungsordner::default() }
    }

    /// Dieselbe Konfiguration mit dem Ordner für Sicherungen der Werkstatt.
    pub fn mit_sicherungsordner(mut self, ordner: Sicherungsordner) -> Konfig {
        self.sicherungsordner = ordner;
        self
    }

    /// Dieselbe Konfiguration mit anderen Herkünften (Prüfserver).
    pub fn mit_herkunft(mut self, herkunft: Herkunft) -> Konfig {
        self.herkunft = herkunft;
        self
    }

    /// Eine Website in `daten`; Oberfläche und Themes aus dem Repository, Schlüsselbund im
    /// Arbeitsspeicher (Tests).
    pub fn aus_repository(daten: &Path) -> Konfig {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        Konfig::neu(daten, repo.join("oberflaeche"), repo.join("themes"), Schluesselbund::im_arbeitsspeicher())
    }

    /// Für Tests: die Website liegt unter einem temporären Ordner.
    pub fn fuer_test(wurzel: &Path) -> Konfig { Konfig::aus_repository(&wurzel.join("website")) }

    /// Die Datenbankdatei der Website.
    pub fn datenbank(&self) -> PathBuf { self.daten.join(DATENBANK) }

    /// Die Kennung der Website: der Name ihres Ordners.
    pub fn kennung(&self) -> String { self.daten.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default() }
}
