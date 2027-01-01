//! Alle Integrationstests in einem Programm: Jede Datei unter `tests/` ist ein Modul, die
//! Testhilfe (`gemeinsam`) gibt es einmal.
//!
//! Einzelne Dateien laufen mit ihrem Modulnamen als Filter:
//! `cargo test --test alle -- website::` (alle Tests aus `tests/website.rs`).
//!
//! Eine neue Testdatei unter `tests/` kommt hier als `mod <name>;` dazu;
//! `alle_testdateien_eingebunden` scheitert sonst.

// Die Beispielwebsite (`gemeinsam::beispiel`) ist ein großes `json!`.
#![recursion_limit = "512"]

mod gemeinsam;

mod abgleich;
mod abholen;
mod baukasten;
mod bausteine;
mod beitragsschutz;
mod bilder_ohne_metadaten;
mod briefkasten;
mod cloudflare;
mod datenschutz;
mod dokumente;
mod editor_070;
mod ein_knopf;
mod editor_ueberschriften;
mod einordnung;
mod geplant;
mod grundlage;
mod hochladen;
mod inhalte;
mod medien;
mod medientypfilter;
mod nachweise_inhalte;
mod nachweise_website;
mod navigation;
mod notfall;
mod ordner_080;
mod papierkorb_0190;
mod pruefung083_darstellung;
mod pruefung083_sicherheit;
mod schaufenster;
mod seiten_und_wartung;
mod selbstpruefung;
mod sicherheit_017;
mod sicherheit_017_themes;
mod statik;
mod statik_abnahme;
mod theme_sentimental;
mod themes_020;
mod updates;
mod webspace;
mod webspace_apache;
mod website;
mod wiederherstellen;
mod zeit_datenbank;

/// Cargo sucht Tests nicht selbst (`autotests = false`): Eine Datei, die weder hier noch in
/// Cargo.toml steht, liefe nie.
#[test]
fn alle_testdateien_eingebunden() {
    let wurzel = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let hier = include_str!("alle.rs");
    let cargo = std::fs::read_to_string(wurzel.join("Cargo.toml")).unwrap();
    let mut fehlt = Vec::new();
    for e in std::fs::read_dir(wurzel.join("tests")).unwrap() {
        let pfad = e.unwrap().path();
        let Some(name) = pfad.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".rs")) else {
            continue;
        };
        if name == "alle" {
            continue;
        }
        if !hier.lines().any(|z| z.trim() == format!("mod {name};")) && !cargo.contains(&format!("path = \"tests/{name}.rs\"")) {
            fehlt.push(name.to_string());
        }
    }
    assert!(fehlt.is_empty(), "nicht eingebunden: {fehlt:?}");
}
