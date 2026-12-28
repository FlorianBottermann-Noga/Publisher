//! Ein Webspace für Tests: der SFTP-Server im Test mit einem Heimatverzeichnis wie bei vielen
//! Hostern, dazu eine Website und Schritte der Einrichtung über die Befehle. Eingerichtet heißt
//! auch: Die Adresse antwortet über HTTPS (ein Webserver wie Apache liefert den Web-Ordner aus),
//! denn ohne geprüftes HTTPS lädt die Werkstatt nicht hoch.

#![allow(dead_code)]

use super::http::{Art, Einstellung, Webserver};
use super::sftp::{Probeserver, Zugang as ServerZugang};
use super::{Antwort, Browser, Testserver};
use publisher::schaufenster::verbindung::HostSchluessel;
use serde_json::{json, Value};

pub const BENUTZER: &str = "web123";
pub const PASSWORT: &str = "Passwort-nur-fuer-den-Test-7";
/// Die Adresse der Beispielwebsite; [`Aufbau::eingerichtet`] prüft sie, wenn die Website keine hat.
pub const ADRESSE: &str = "beispiel.example.org";

pub struct Aufbau {
    pub s: Testserver,
    pub b: Browser,
    pub server: Probeserver,
    /// Der Webserver vor dem Web-Ordner, nachdem [`Aufbau::https_pruefen`] lief.
    pub web: Option<Webserver>,
    _ordner: tempfile::TempDir,
}

/// Ein Webspace wie bei vielen Hostern: SFTP beginnt im Heimatverzeichnis, der Web-Ordner liegt
/// darin und enthält schon etwas.
pub async fn aufbau() -> Aufbau {
    let (s, b) = super::eingerichtet("Webspace", "Probe").await;
    let ordner = tempfile::tempdir().unwrap();
    let server = Probeserver::starten(&ordner.path().join("server"), ServerZugang { benutzer: BENUTZER.into(), passwort: Some(PASSWORT.into()), schluessel: None }).await;
    let basis = server.basis().to_path_buf();
    std::fs::create_dir_all(basis.join("home/web123/html/.well-known/acme-challenge")).unwrap();
    std::fs::write(basis.join("home/web123/html/.well-known/acme-challenge/x"), "beweis").unwrap();
    std::fs::write(basis.join("home/web123/html/index.php"), "<?php echo 'alt';").unwrap();
    std::fs::create_dir_all(basis.join("home/web123/html/cgi-bin")).unwrap();
    server.start("/home/web123");
    Aufbau { s, b, server, web: None, _ordner: ordner }
}

impl Aufbau {
    pub async fn befehl(&mut self, name: &str, a: Value) -> Antwort { self.s.befehl(&mut self.b, name, a).await }
    pub async fn ok(&mut self, name: &str, a: Value) -> Value { self.s.ok(&mut self.b, name, a).await }
    pub async fn seite_anlegen(&mut self, a: Value) -> Value { self.s.seite_anlegen(&mut self.b, a).await }

    pub fn fingerabdruck(&self) -> String { HostSchluessel::aus(&self.server.host_schluessel()).fingerabdruck }

    /// Schritt 1: verbinden und den Host-Schlüssel bestätigen.
    pub async fn bestaetigt(&mut self) {
        let port = self.server.port;
        self.ok("webspace_verbinden", json!({ "host": "127.0.0.1", "port": port, "benutzer": BENUTZER })).await;
        let f = self.fingerabdruck();
        self.ok("webspace_host_bestaetigen", json!({ "fingerabdruck": f })).await;
    }

    /// Schritte 1 und 2: verbinden, bestätigen, SSH-Schlüssel beim „Hoster“ eintragen, anmelden.
    pub async fn angemeldet(&mut self) {
        self.bestaetigt().await;
        let zeile = self.ok("webspace_ssh_schluessel", json!({})).await["oeffentlich"].as_str().unwrap().to_string();
        let k = russh::keys::PublicKey::from_openssh(&zeile).unwrap();
        self.server.zugang(ServerZugang { benutzer: BENUTZER.into(), passwort: Some(PASSWORT.into()), schluessel: Some(k) });
        self.ok("webspace_anmelden", json!({ "art": "schluessel" })).await;
    }

    pub fn platte(&self, pfad: &str) -> std::path::PathBuf { self.server.basis().join(pfad.trim_start_matches('/')) }

    /// Alle vier Schritte: angemeldet, Web-Ordner gewählt (was dort lag, in der Quarantäne),
    /// die Adresse der Website über HTTPS geprüft ([`Aufbau::https_pruefen`]; ohne Adresse
    /// [`ADRESSE`]). Die Antwort ist die von `webspace_ordner_setzen`.
    pub async fn eingerichtet(&mut self) -> Value {
        let r = self.ordner_gewaehlt().await;
        let adresse: String = sqlx::query_scalar("SELECT adresse FROM website WHERE id = 1").fetch_one(&self.s.z.db).await.unwrap();
        self.https_pruefen(if adresse.is_empty() { ADRESSE } else { &adresse }).await;
        r
    }

    /// Angemeldet und den Web-Ordner gewählt (was dort lag, in der Quarantäne), die Adresse noch
    /// nicht geprüft: So lädt die Werkstatt noch nicht hoch.
    pub async fn ordner_gewaehlt(&mut self) -> Value {
        self.angemeldet().await;
        self.ok("webspace_ordner_setzen", json!({ "webOrdner": WEB, "quarantaene": true })).await
    }

    /// Ein Webserver wie Apache liefert den Web-Ordner unter `adresse` über HTTPS aus; die Website
    /// bekommt diese Adresse, und die Werkstatt prüft sie (`webspace_adresse_pruefen`).
    pub async fn https_pruefen(&mut self, adresse: &str) {
        let w = Webserver::starten(Einstellung { ordner: self.platte(WEB), art: Art::Apache }, &[adresse]).await;
        publisher::schaufenster::pruefung::testnetz_setzen(&self.s.z, w.netz());
        self.ok("website_grunddaten_setzen", json!({ "adresse": adresse })).await;
        assert_eq!(self.ok("webspace_adresse_pruefen", json!({})).await["https"], true);
        self.web = Some(w);
    }
}

/// Der Web-Ordner auf dem Server im Test.
pub const WEB: &str = "/home/web123/html";
