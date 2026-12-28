//! Der Schlüsselbund des Systems (docs/UMBAU.md › 12.1, docs/SICHERHEIT.md › 10 und 11).
//!
//! Geheimnisse, die die Werkstatt selbst braucht, liegen nur hier, nie in einer Datei der
//! Werkstatt: ab Phase 2 der Standschlüssel und die Schlüssel verschlüsselter Inhalte, ab Phase 3
//! Briefkasten- und SSH-Schlüssel. Jede Phase legt ihre Einträge zusammen mit ihrem Platz in der
//! Sicherung an. In Phase 1 prüft nur die Diagnose, ob der Schlüsselbund erreichbar ist
//! ([`Schluesselbund::probe`]).
//!
//! Speicher über keyring-core, je System der eigene: die Anmeldeinformationsverwaltung unter
//! Windows, der Schlüsselbund der Anmeldung unter macOS, unter Linux der Secret Service über D-Bus
//! (zbus, reines Rust; GNOME Schlüsselbund, KWallet und andere). Den Speicher des Systems legt
//! [`Schluesselbund::system`] erst bei der ersten Verwendung an und versucht es nach einem Fehlschlag
//! wieder: Unter Linux kann der Dienst nach dem Programm starten. Tests und der Prüfserver nehmen
//! einen Speicher im Arbeitsspeicher ([`Schluesselbund::im_arbeitsspeicher`]); nichts davon
//! erreicht das System.
//!
//! **Namen.** Dienst ist [`DIENST`], Konto `<website>/<name>`: die feste UUID der Website
//! (Einstellung `werkstatt.website`, nicht der Ordnername, damit eine wiederhergestellte Website
//! ihre Einträge wiederfindet) und ein kurzer Name aus Kleinbuchstaben, Ziffern und Bindestrich.
//! Was der ganzen Werkstatt gehört, liegt ebenso unter ihrer eigenen UUID (`id` in
//! `werkstatt.json`), etwa `<werkstatt-id>/updates-passwort` (`src/updates.rs`).
//!
//! **Kein Geheimnis in Meldungen.** Geheimnisse gehen als [`Zeroizing`] hinein und heraus. Fehler
//! des Speichers stehen nur im Programmprotokoll, beschrieben von [`beschreibung`], das nie den
//! Inhalt eines Eintrags nennt; die Antwort sagt nur, dass der Schlüsselbund nicht erreichbar ist.
//!
//! Jeder Zugriff läuft in `spawn_blocking` mit einer Frist ([`FRIST`]): Ein gesperrter
//! Schlüsselbund kann auf eine Eingabe warten, und die Werkstatt soll dabei nicht hängen.
//!
//! **Nur auf diesem Rechner.** Unter Windows legt der Speicher Einträge sonst mit
//! `CRED_PERSIST_ENTERPRISE` an: In einer Domäne mit servergespeicherten Profilen wandern sie dann
//! auf andere Rechner. Die Werkstatt verlangt `persistence = Local` ([`modifikatoren`]) und schreibt
//! einen älteren Eintrag beim Lesen so um ([`lokal_umschreiben`]).

use crate::fehler::{Ergebnis, Fehler};
use axum::http::StatusCode;
use keyring_core::{CredentialStore, Entry, Error as SpeicherFehler};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use uuid::Uuid;
use zeroize::Zeroizing;

/// Dienst aller Einträge der Werkstatt.
pub const DIENST: &str = "SlowAutomatics Publisher";
/// So lange wartet die Werkstatt höchstens auf den Schlüsselbund.
pub const FRIST: Duration = Duration::from_secs(30);
const NAME_MAX: usize = 40;
/// Die Art der Ablage, die die Werkstatt unter Windows verlangt (`CRED_PERSIST_LOCAL_MACHINE`).
const LOKAL: &str = "Local";

/// Woher die Einträge kommen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    /// Der Schlüsselbund des Systems.
    System,
    /// Nur im Arbeitsspeicher dieses Prozesses (Tests, Prüfserver).
    Arbeitsspeicher,
}

/// Zugang zum Schlüsselbund; günstig zu klonen, alle Klone teilen denselben Speicher.
#[derive(Clone)]
pub struct Schluesselbund {
    art: Art,
    speicher: Arc<Mutex<Option<Arc<CredentialStore>>>>,
}

impl std::fmt::Debug for Schluesselbund {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "Schluesselbund({:?})", self.art) }
}

impl Schluesselbund {
    /// Der Schlüsselbund des Systems (Programmfenster).
    pub fn system() -> Schluesselbund { Schluesselbund { art: Art::System, speicher: Arc::new(Mutex::new(None)) } }

    /// Ein Speicher nur im Arbeitsspeicher (Tests, Prüfserver).
    pub fn im_arbeitsspeicher() -> Schluesselbund {
        let s: Arc<CredentialStore> = keyring_core::mock::Store::new().expect("Speicher im Arbeitsspeicher");
        Schluesselbund { art: Art::Arbeitsspeicher, speicher: Arc::new(Mutex::new(Some(s))) }
    }

    pub fn art(&self) -> Art { self.art }

    /// Legt `geheimnis` unter `<website>/<name>` ab; ein vorhandener Eintrag wird ersetzt.
    pub async fn setzen(&self, website: Uuid, name: &str, geheimnis: Zeroizing<Vec<u8>>) -> Ergebnis<()> {
        self.zugriff("setzen", konto(website, name)?, move |e| e.set_secret(&geheimnis)).await
    }

    /// Der Eintrag `<website>/<name>`, oder `None`, wenn es ihn nicht gibt.
    pub async fn lesen(&self, website: Uuid, name: &str) -> Ergebnis<Option<Zeroizing<Vec<u8>>>> {
        let umschreiben = !modifikatoren(self.art).is_empty();
        self.zugriff("lesen", konto(website, name)?, move |e| match e.get_secret() {
            Ok(g) => {
                let g = Zeroizing::new(g);
                if umschreiben {
                    lokal_umschreiben(e, &g);
                }
                Ok(Some(g))
            }
            Err(SpeicherFehler::NoEntry) => Ok(None),
            Err(f) => Err(f),
        })
        .await
    }

    /// Entfernt den Eintrag `<website>/<name>`; `false`, wenn es ihn nicht gab.
    pub async fn entfernen(&self, website: Uuid, name: &str) -> Ergebnis<bool> {
        self.zugriff("entfernen", konto(website, name)?, |e| match e.delete_credential() {
            Ok(()) => Ok(true),
            Err(SpeicherFehler::NoEntry) => Ok(false),
            Err(f) => Err(f),
        })
        .await
    }

    /// Schreibt einen Eintrag mit Zufallswert, liest ihn zurück, vergleicht und entfernt ihn
    /// wieder. Der Name ist je Probe neu (`probe-<zufall>`): Zwei Proben zugleich stören einander
    /// nicht. Bleibt ein Eintrag stehen, weil schon das Lesen scheiterte, versucht die Probe das
    /// Entfernen trotzdem.
    pub async fn probe(&self, website: Uuid) -> Ergebnis<()> {
        let name = format!("probe-{}", &Uuid::new_v4().simple().to_string()[..12]);
        let wert = Zeroizing::new(rand::random::<[u8; 32]>().to_vec());
        self.setzen(website, &name, wert.clone()).await?;
        let gelesen = self.lesen(website, &name).await;
        let entfernt = self.entfernen(website, &name).await;
        match gelesen? {
            Some(g) if *g == *wert => {}
            Some(_) => {
                tracing::warn!("Schlüsselbund: Probe liest einen anderen Wert zurück");
                return Err(nicht_erreichbar());
            }
            None => {
                tracing::warn!("Schlüsselbund: Probe findet den eben geschriebenen Eintrag nicht");
                return Err(nicht_erreichbar());
            }
        }
        if !entfernt? {
            tracing::warn!("Schlüsselbund: Probe findet den Eintrag zum Entfernen nicht mehr");
            return Err(nicht_erreichbar());
        }
        Ok(())
    }

    /// Der Speicher, beim ersten Mal (und nach einem Fehlschlag wieder) angelegt.
    fn speicher(&self) -> Result<Arc<CredentialStore>, SpeicherFehler> {
        let mut s = self.speicher.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(s) = s.as_ref() {
            return Ok(s.clone());
        }
        let neu = system_speicher()?;
        *s = Some(neu.clone());
        Ok(neu)
    }

    async fn zugriff<T, F>(&self, was: &'static str, konto: String, f: F) -> Ergebnis<T>
    where
        T: Send + 'static,
        F: FnOnce(&Entry) -> Result<T, SpeicherFehler> + Send + 'static,
    {
        let bund = self.clone();
        let arbeit = tokio::task::spawn_blocking(move || {
            let s = bund.speicher()?;
            let e = Entry::new_in_store_with_modifiers(&s, DIENST, &konto, &modifikatoren(bund.art))?;
            f(&e)
        });
        match tokio::time::timeout(FRIST, arbeit).await {
            Ok(Ok(Ok(t))) => Ok(t),
            Ok(Ok(Err(f))) => {
                tracing::warn!("Schlüsselbund ({was}): {}", beschreibung(&f));
                Err(nicht_erreichbar())
            }
            Ok(Err(f)) => {
                tracing::error!("Schlüsselbund ({was}): Aufgabe abgebrochen: {f}");
                Err(nicht_erreichbar())
            }
            Err(_) => {
                tracing::warn!("Schlüsselbund ({was}): keine Antwort nach {} s", FRIST.as_secs());
                Err(nicht_erreichbar())
            }
        }
    }
}

/// Was die Werkstatt beim Anlegen eines Eintrags verlangt: unter Windows im Schlüsselbund des Systems
/// eine Ablage nur auf diesem Rechner. Die anderen Speicher kennen keine Art der Ablage (der im
/// Arbeitsspeicher lehnt jede Angabe ab). Der Schlüsselbund der Anmeldung unter macOS
/// (`keychain`) gleicht nicht über iCloud ab.
fn modifikatoren(art: Art) -> HashMap<&'static str, &'static str> {
    if cfg!(target_os = "windows") && art == Art::System {
        HashMap::from([("persistence", LOKAL)])
    } else {
        HashMap::new()
    }
}

/// Muss ein Eintrag mit diesen Attributen neu geschrieben werden, damit er nur auf diesem Rechner
/// liegt? Nur wenn der Speicher eine andere Art der Ablage nennt.
fn nicht_lokal(attribute: &HashMap<String, String>) -> bool { attribute.get("persistence").is_some_and(|p| p != LOKAL) }

/// Schreibt einen gelesenen Eintrag neu, wenn er noch mit Roaming angelegt ist (etwa von einer
/// Entwicklungsfassung). Der Eintrag selbst verlangt schon `Local` ([`modifikatoren`]), also legt
/// `set_secret` ihn so ab. Scheitert das, bleibt er lesbar; nur das Programmprotokoll sagt es.
fn lokal_umschreiben(e: &Entry, geheimnis: &[u8]) {
    match e.get_attributes() {
        Ok(a) if nicht_lokal(&a) => match e.set_secret(geheimnis) {
            Ok(()) => tracing::info!("Schlüsselbund: Eintrag liegt jetzt nur noch auf diesem Rechner"),
            Err(f) => tracing::warn!("Schlüsselbund: Eintrag nicht auf diesen Rechner umgeschrieben: {}", beschreibung(&f)),
        },
        Ok(_) => {}
        Err(f) => tracing::warn!("Schlüsselbund: Art der Ablage nicht lesbar: {}", beschreibung(&f)),
    }
}

/// Das Konto eines Eintrags: `<website>/<name>`.
fn konto(website: Uuid, name: &str) -> Ergebnis<String> {
    let gueltig = !name.is_empty()
        && name.len() <= NAME_MAX
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !gueltig {
        return Err(Fehler::intern(format!("Ungültiger Name im Schlüsselbund: {name}")));
    }
    Ok(format!("{}/{name}", website.hyphenated()))
}

fn nicht_erreichbar() -> Fehler {
    Fehler::neu(
        StatusCode::SERVICE_UNAVAILABLE,
        "schluesselbund",
        "Der Schlüsselbund des Systems ist nicht erreichbar oder gesperrt. Entsperre ihn und versuche es noch einmal.",
    )
}

/// Ein Fehler des Speichers für das Programmprotokoll, nie mit dem Inhalt eines Eintrags.
pub fn beschreibung(f: &SpeicherFehler) -> String {
    match f {
        SpeicherFehler::PlatformFailure(e) => format!("Fehler des Systems: {e}"),
        SpeicherFehler::NoStorageAccess(e) => format!("kein Zugriff (gesperrt?): {e}"),
        SpeicherFehler::NoEntry => "kein Eintrag".into(),
        SpeicherFehler::BadEncoding(_) => "Eintrag ist kein Text".into(),
        SpeicherFehler::BadDataFormat(_, e) => format!("Eintrag in unerwartetem Format: {e}"),
        SpeicherFehler::BadStoreFormat(e) => format!("Speicher in unerwartetem Format: {e}"),
        SpeicherFehler::TooLong(feld, n) => format!("{feld} länger als {n} Zeichen"),
        SpeicherFehler::Invalid(feld, grund) => format!("{feld} ungültig: {grund}"),
        SpeicherFehler::Ambiguous(e) => format!("{} Einträge passen", e.len()),
        SpeicherFehler::NoDefaultStore => "kein Speicher gesetzt".into(),
        SpeicherFehler::NotSupportedByStore(e) => format!("vom Speicher nicht unterstützt: {e}"),
        _ => "unbekannter Fehler des Speichers".into(),
    }
}

#[cfg(target_os = "windows")]
fn system_speicher() -> Result<Arc<CredentialStore>, SpeicherFehler> { Ok(windows_native_keyring_store::Store::new()?) }

#[cfg(target_os = "macos")]
fn system_speicher() -> Result<Arc<CredentialStore>, SpeicherFehler> { Ok(apple_native_keyring_store::keychain::Store::new()?) }

#[cfg(target_os = "linux")]
fn system_speicher() -> Result<Arc<CredentialStore>, SpeicherFehler> { Ok(zbus_secret_service_keyring_store::Store::new()?) }

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn system_speicher() -> Result<Arc<CredentialStore>, SpeicherFehler> {
    Err(SpeicherFehler::NotSupportedByStore("kein Schlüsselbund für dieses System".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn setzen_lesen_entfernen() {
        let s = Schluesselbund::im_arbeitsspeicher();
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        assert_eq!(s.lesen(a, "stand").await.unwrap(), None);
        s.setzen(a, "stand", Zeroizing::new(b"geheim".to_vec())).await.unwrap();
        assert_eq!(s.lesen(a, "stand").await.unwrap().as_deref().map(|v| v.as_slice()), Some(&b"geheim"[..]));
        assert_eq!(s.lesen(b, "stand").await.unwrap(), None, "je Website eigene Einträge");
        // Ein Klon sieht denselben Speicher.
        let k = s.clone();
        k.setzen(a, "stand", Zeroizing::new(b"neu".to_vec())).await.unwrap();
        assert_eq!(s.lesen(a, "stand").await.unwrap().as_deref().map(|v| v.as_slice()), Some(&b"neu"[..]));
        assert!(s.entfernen(a, "stand").await.unwrap());
        assert!(!s.entfernen(a, "stand").await.unwrap(), "schon fort");
        assert_eq!(s.lesen(a, "stand").await.unwrap(), None);
        // Ein anderer Speicher im Arbeitsspeicher teilt nichts.
        s.setzen(a, "stand", Zeroizing::new(b"x".to_vec())).await.unwrap();
        assert_eq!(Schluesselbund::im_arbeitsspeicher().lesen(a, "stand").await.unwrap(), None);
    }

    #[tokio::test]
    async fn namen() {
        let s = Schluesselbund::im_arbeitsspeicher();
        let w = Uuid::new_v4();
        assert_eq!(konto(w, "ssh-schluessel").unwrap(), format!("{}/ssh-schluessel", w.hyphenated()));
        for falsch in ["", "Stand", "1stand", "stand/x", "../stand", "stand.", "ä", &"a".repeat(41)] {
            assert!(konto(w, falsch).is_err(), "{falsch:?}");
            assert!(s.setzen(w, falsch, Zeroizing::new(vec![1])).await.is_err(), "{falsch:?}");
        }
    }

    #[tokio::test]
    async fn probe_hinterlaesst_nichts() {
        let s = Schluesselbund::im_arbeitsspeicher();
        let w = Uuid::new_v4();
        s.probe(w).await.unwrap();
        s.probe(w).await.unwrap();
        let speicher = s.speicher().unwrap();
        let reste = speicher.search(&std::collections::HashMap::from([("service", DIENST)])).unwrap();
        // Die Probe entfernt ihre Einträge; der Speicher im Arbeitsspeicher behält nur leere Hüllen.
        assert!(reste.iter().all(|e| e.get_secret().is_err()), "{} Einträge mit Inhalt", reste.len());
    }

    #[tokio::test]
    async fn fehler_nennen_keinen_inhalt() {
        let f = SpeicherFehler::BadEncoding(b"streng geheim".to_vec());
        assert!(!beschreibung(&f).contains("streng"));
        let f = SpeicherFehler::BadDataFormat(b"streng geheim".to_vec(), "kaputt".into());
        assert!(!beschreibung(&f).contains("streng"));
        assert_eq!(nicht_erreichbar().code, "schluesselbund");
    }

    /// Einträge im Schlüsselbund des Systems verlangen unter Windows die Ablage nur auf diesem
    /// Rechner; der Speicher im Arbeitsspeicher bekommt keine Angabe (er lehnte sie ab).
    #[test]
    fn nur_auf_diesem_rechner() {
        assert!(modifikatoren(Art::Arbeitsspeicher).is_empty());
        if cfg!(target_os = "windows") {
            assert_eq!(modifikatoren(Art::System), HashMap::from([("persistence", "Local")]));
        } else {
            assert!(modifikatoren(Art::System).is_empty());
        }
        let attr = |p: Option<&str>| p.map(|p| HashMap::from([("persistence".to_string(), p.to_string())])).unwrap_or_default();
        assert!(nicht_lokal(&attr(Some("Enterprise"))));
        assert!(nicht_lokal(&attr(Some("Session"))));
        assert!(!nicht_lokal(&attr(Some("Local"))));
        assert!(!nicht_lokal(&attr(None)), "ein Speicher ohne Art der Ablage bleibt, wie er ist");
    }

    /// Der Speicher von Windows nimmt die Angabe an und legt Einträge damit lokal an. Das baut nur
    /// den Eintrag; der Schlüsselbund des Rechners wird dabei weder gelesen noch geschrieben.
    #[cfg(target_os = "windows")]
    #[test]
    fn windows_legt_lokal_an() {
        let s: Arc<CredentialStore> = windows_native_keyring_store::Store::new().unwrap();
        let e = Entry::new_in_store_with_modifiers(&s, DIENST, &konto(Uuid::new_v4(), "stand").unwrap(), &modifikatoren(Art::System)).unwrap();
        assert!(format!("{e:?}").contains("persistence: Local"), "{e:?}");
        let ohne = Entry::new_in_store(&s, DIENST, &konto(Uuid::new_v4(), "stand").unwrap()).unwrap();
        assert!(format!("{ohne:?}").contains("persistence: Enterprise"), "ohne Angabe Roaming: {ohne:?}");
    }

    /// Der echte Schlüsselbund dieses Rechners: schreibt, liest und entfernt einen Eintrag
    /// `SlowAutomatics Publisher` / `<zufällige UUID>/probe-…`. Nur von Hand:
    /// `cargo test -p publisher schluesselbund::tests::system -- --ignored`.
    #[tokio::test]
    #[ignore = "braucht den Schlüsselbund des Systems"]
    async fn system() {
        let s = Schluesselbund::system();
        assert_eq!(s.art(), Art::System);
        s.probe(Uuid::new_v4()).await.unwrap();
    }
}
