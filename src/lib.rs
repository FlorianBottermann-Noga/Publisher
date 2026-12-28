//! SlowAutomatics Publisher: der Kern der Werkstatt (docs/UMBAU.md › 2.2).
//!
//! Eine Website ist ein Ordner mit einer SQLite-Datei und den Dateien der Bibliothek. Die
//! Werkstatt ([`werkstatt`]) verwaltet die Websites eines Rechners, öffnet eine davon und bedient
//! ihren Router ([`werkstatt::app`] vor [`web::app`]) über das eigene Protokoll des Programmfensters
//! (`werkstatt/`); die Browsertests nutzen denselben Router über den Prüfserver.
//!
//! `unsafe`-Code steht nur in [`system`] (Schnittstellen von Windows); sonst lehnt der Übersetzer
//! ihn ab (`[lints.rust]` in `Cargo.toml`, auch für Prüfserver und Tests).

pub mod befehle;
pub mod betrieb;
pub mod bilder;
pub mod db;
pub mod dokumente;
pub mod fehler;
pub mod herkunft;
pub mod huelle;
pub mod inhalte;
pub mod konfig;
pub mod medien;
pub mod oberflaeche;
pub mod protokoll;
pub mod rechte;
pub mod schaufenster;
pub mod schluesselbund;
pub mod statik;
#[cfg(windows)]
#[allow(unsafe_code)]
pub mod system;
pub mod updates;
pub mod web;
pub mod website;
pub mod werkstatt;
pub mod zeit;
pub mod zustand;
