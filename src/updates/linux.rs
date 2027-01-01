//! Updates unter Linux installieren (docs/UPDATES.md): mit einem Klick, ohne Terminal.
//!
//! Die Paketverwaltung braucht Rechte des Systems. Publisher läuft ohne sie und bekommt sie auch nie:
//! Es ruft über `pkexec` das installierte Programm noch einmal auf (`/usr/bin/publisher`, das nur das
//! System ändern kann) und reicht ihm Manifest, Signatur und Paket über die Standardeingabe. Davor
//! fragt Linux im eigenen Fenster nach dem Passwort; den Satz darin nennt
//! `werkstatt/linux/com.slowautomatics.publisher.policy`.
//!
//! Der Aufruf mit Rechten des Systems ([`einspielen`]) traut dem aufrufenden Publisher nichts: Er
//! prüft die Signatur mit dem eingebauten Schlüssel, nimmt nur eine neuere Fassung, schreibt das
//! Paket in einen Ordner, den nur das System ändern kann, vergleicht dabei Größe und SHA-256 und
//! übergibt erst diese Datei der Paketverwaltung. Einen Pfad nimmt er nicht an. Wer ihn selbst
//! aufruft, kann damit nur eine echte neuere Fassung von Publisher installieren.

use super::{eigenes_system, neuer, Eintrag, Manifest, Pruefschluessel, MANIFEST_MAX, SIGNATUR_LAENGE};
use crate::fehler::{Ergebnis, Fehler};
use axum::http::StatusCode;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};
use uuid::Uuid;

/// Das erste Wort des Aufrufs mit Rechten des Systems; dasselbe steht in der Datei für polkit.
pub const AUFRUF: &str = "--update-einspielen";
/// Das installierte Programm.
pub const PROGRAMM: &str = "/usr/bin/publisher";
const PKEXEC: &str = "/usr/bin/pkexec";
const ERLAUBNIS: &str = "/usr/share/polkit-1/actions/com.slowautomatics.publisher.policy";
const APT: &str = "/usr/bin/apt-get";
const DNF: &str = "/usr/bin/dnf";
/// Hier legt der Aufruf mit Rechten des Systems das Paket ab: schreiben darf hier nur das System, und
/// nach einem Neustart des Rechners ist der Ordner leer.
const ABLAGE: &str = "/run";

/// So endet der Aufruf, wenn das Paket nicht echt, nicht neuer oder nicht für dieses System ist.
const ENDE_ABGELEHNT: i32 = 10;
/// So endet er, wenn die Paketverwaltung das Paket nicht installiert hat.
const ENDE_PAKETVERWALTUNG: i32 = 11;
/// Das meldet `pkexec`, wenn die Person das Fenster mit dem Passwort schließt.
const PKEXEC_ABGEBROCHEN: i32 = 126;

/// Kann Publisher hier selbst installieren? Nur das installierte Programm (kein Entwicklungsbau), mit
/// `pkexec`, der Erlaubnis für polkit und der Paketverwaltung zu diesem Paket. Sonst nennt die Seite
/// den Befehl für das Terminal.
pub fn moeglich() -> bool {
    let verwaltung = match eigenes_system() {
        Some("linux-x86_64-deb") => APT,
        Some("linux-x86_64-rpm") => DNF,
        _ => return false,
    };
    [PKEXEC, ERLAUBNIS, verwaltung].iter().all(|p| Path::new(p).is_file()) && std::env::current_exe().is_ok_and(|p| p == Path::new(PROGRAMM))
}

/// Lässt das geprüfte Paket `datei` installieren und wartet, bis die Paketverwaltung fertig ist.
pub(super) async fn einspielen_lassen(datei: File, manifest: Vec<u8>, signatur: Vec<u8>) -> Ergebnis<()> {
    let ende = tokio::task::spawn_blocking(move || uebergeben(datei, &manifest, &signatur)).await.map_err(std::io::Error::other).and_then(|r| r);
    let (code, meldung) = ende.map_err(|f| {
        tracing::error!("Updates: {PKEXEC} nicht gestartet: {f}");
        nicht_installiert("Linux hat nicht nach dem Passwort gefragt.")
    })?;
    if code == Some(0) {
        return Ok(());
    }
    tracing::error!("Updates: nicht installiert ({code:?}): {}", meldung.trim());
    Err(match code {
        Some(PKEXEC_ABGEBROCHEN) => Fehler::neu(StatusCode::CONFLICT, "abgebrochen", "Ohne das Passwort bleibt alles, wie es ist. Ein Klick auf das Update versucht es noch einmal."),
        Some(ENDE_ABGELEHNT) => nicht_installiert("Das Paket hat die letzte Prüfung nicht bestanden."),
        Some(ENDE_PAKETVERWALTUNG) => nicht_installiert("Die Paketverwaltung von Linux hat abgebrochen."),
        _ => nicht_installiert("Linux hat es nicht erlaubt."),
    })
}

fn nicht_installiert(grund: &str) -> Fehler {
    Fehler::neu(StatusCode::CONFLICT, "installation", format!("Das Update ist nicht installiert. {grund} Unter Einstellungen › Updates steht der Befehl für das Terminal."))
}

/// Ruft [`einspielen`] über `pkexec` auf und reicht alles hinein: die Länge des Manifests (4 Bytes), das
/// Manifest, die Signatur, das Paket. Liefert, wie der Aufruf endete und was er gemeldet hat.
fn uebergeben(mut datei: File, manifest: &[u8], signatur: &[u8]) -> std::io::Result<(Option<i32>, String)> {
    datei.rewind()?;
    let laenge = u32::try_from(manifest.len()).map_err(std::io::Error::other)?;
    let mut kind = Command::new(PKEXEC)
        .args(["--disable-internal-agent", PROGRAMM, AUFRUF])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut ein) = kind.stdin.take() {
        let geschrieben = ein.write_all(&laenge.to_be_bytes()).and_then(|()| ein.write_all(manifest)).and_then(|()| ein.write_all(signatur)).and_then(|()| std::io::copy(&mut datei, &mut ein));
        // Endet der Aufruf vorher (das Passwort fehlt), sagt sein Ergebnis, warum.
        if let Err(f) = geschrieben {
            tracing::debug!("Updates: Paket nicht ganz übergeben: {f}");
        }
    }
    let ende = kind.wait_with_output()?;
    Ok((ende.status.code(), String::from_utf8_lossy(&ende.stderr).into_owned()))
}

/// Der Aufruf mit Rechten des Systems (`publisher --update-einspielen`), ganz am Anfang von `main`.
/// Liefert den Code, mit dem das Programm endet.
pub fn einspielen() -> i32 {
    if !std::fs::metadata("/proc/self").is_ok_and(|m| m.uid() == 0) {
        eprintln!("Publisher: {AUFRUF} ruft nur das Update auf, mit Rechten des Systems.");
        return ENDE_ABGELEHNT;
    }
    match einspielen_von(&mut std::io::stdin().lock(), &Pruefschluessel::eingebaut(), Path::new(ABLAGE), paketverwaltung) {
        Ok(true) => 0,
        Ok(false) => ENDE_PAKETVERWALTUNG,
        Err(f) => {
            eprintln!("Publisher: Update abgelehnt: {f}");
            ENDE_ABGELEHNT
        }
    }
}

/// Liest Manifest, Signatur und Paket aus `ein`, prüft alles und gibt das Paket in einem neuen Ordner
/// unter `ablage` an `installieren`. Der Ordner ist danach wieder fort.
fn einspielen_von(ein: &mut impl Read, schluessel: &Pruefschluessel, ablage: &Path, installieren: impl FnOnce(&Path) -> std::io::Result<bool>) -> std::io::Result<bool> {
    let nein = |grund: &str| std::io::Error::other(grund.to_string());
    let mut laenge = [0u8; 4];
    ein.read_exact(&mut laenge)?;
    let laenge = u32::from_be_bytes(laenge);
    if u64::from(laenge) > MANIFEST_MAX {
        return Err(nein("Das Manifest ist zu groß."));
    }
    let mut roh = vec![0u8; laenge as usize];
    ein.read_exact(&mut roh)?;
    let mut signatur = [0u8; SIGNATUR_LAENGE];
    ein.read_exact(&mut signatur)?;
    if !schluessel.pruefen(&roh, &signatur) {
        return Err(nein("Die Signatur stimmt nicht."));
    }
    let m = Manifest::lesen(&roh).map_err(|a| nein(&a.text))?;
    if !neuer(&m.fassung) {
        return Err(nein("Die Fassung ist nicht neuer als die installierte."));
    }
    let eintrag = eigenes_system().and_then(|s| m.dateien.get(s)).ok_or_else(|| nein("Für dieses System gibt es kein Paket."))?;

    let ordner = ablage.join(format!("publisher-update-{}", Uuid::new_v4().simple()));
    std::fs::create_dir(&ordner)?;
    // Die Paketverwaltung liest das Paket mit einem eigenen Benutzer.
    let ergebnis = std::fs::set_permissions(&ordner, std::fs::Permissions::from_mode(0o755)).and_then(|()| {
        let pfad = ordner.join(&eintrag.datei);
        abschreiben(ein, &pfad, eintrag)?;
        installieren(&pfad)
    });
    if let Err(f) = std::fs::remove_dir_all(&ordner) {
        eprintln!("Publisher: {} nicht gelöscht: {f}", ordner.display());
    }
    ergebnis
}

/// Schreibt das Paket nach `pfad` und verlangt genau Größe und SHA-256 aus dem signierten Manifest.
fn abschreiben(ein: &mut impl Read, pfad: &Path, e: &Eintrag) -> std::io::Result<()> {
    let mut ziel = File::options().write(true).create_new(true).open(pfad)?;
    let mut h = Sha256::new();
    let mut puffer = vec![0u8; 64 * 1024];
    let mut n = 0u64;
    loop {
        let k = ein.read(&mut puffer)?;
        if k == 0 {
            break;
        }
        n += k as u64;
        if n > e.groesse {
            break;
        }
        h.update(&puffer[..k]);
        ziel.write_all(&puffer[..k])?;
    }
    if n != e.groesse || hex::encode(h.finalize()) != e.sha256 {
        return Err(std::io::Error::other("Größe oder Prüfsumme des Pakets passt nicht."));
    }
    ziel.set_permissions(std::fs::Permissions::from_mode(0o644))?;
    ziel.sync_all()
}

/// Installiert das Paket wie `installieren.sh`. Installiert Linux gerade etwas anderes, wartet apt
/// höchstens 10 Minuten (dnf von selbst). Scheitert es, holt ein zweiter Versuch vorher frische
/// Paketlisten: Die neue Fassung kann etwas brauchen, das die alten noch nicht kennen.
fn paketverwaltung(pfad: &Path) -> std::io::Result<bool> {
    // In eine Datei, nicht durch Publisher: Schließt jemand Publisher dabei, läuft die Installation weiter.
    let ausgabe = pfad.with_file_name("ausgabe.txt");
    let protokoll = File::options().create_new(true).append(true).open(&ausgabe)?;
    let lauf = |programm: &str, worte: &[&str], paket: Option<&Path>| -> std::io::Result<bool> {
        let s = Command::new(programm)
            .args(worte)
            .args(paket)
            .env_clear()
            .envs([("PATH", "/usr/sbin:/usr/bin:/sbin:/bin"), ("HOME", "/root"), ("LC_ALL", "C.UTF-8"), ("DEBIAN_FRONTEND", "noninteractive")])
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(protokoll.try_clone()?)
            .stderr(protokoll.try_clone()?)
            .status()?;
        Ok(s.success())
    };
    let gut = if pfad.extension().is_some_and(|e| e == "rpm") {
        lauf(DNF, &["install", "-y"], Some(pfad))?
    } else {
        let installieren = || lauf(APT, &["-o", "DPkg::Lock::Timeout=600", "install", "-y"], Some(pfad));
        installieren()? || {
            lauf(APT, &["update", "-q"], None)?;
            installieren()?
        }
    };
    if !gut {
        // Die letzten Zeilen nennen den Grund; Publisher schreibt sie in sein Programmprotokoll.
        let text = String::from_utf8_lossy(&std::fs::read(&ausgabe)?).into_owned();
        let zeilen: Vec<&str> = text.lines().collect();
        eprintln!("{}", zeilen[zeilen.len().saturating_sub(15)..].join("\n"));
    }
    Ok(gut)
}

#[cfg(test)]
mod tests {
    use super::super::FASSUNG;
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use serde_json::json;

    const TEST_PUB: &str = include_str!("../../vertrauen/test/paketschluessel-test.pub");
    const TEST_KEY: &str = include_str!("../../vertrauen/test/paketschluessel-test.key");

    fn unterschreiben(roh: &[u8]) -> Vec<u8> {
        use base64::Engine;
        let b64: String = TEST_KEY.lines().filter(|z| !z.starts_with("-----") && !z.starts_with('#')).collect();
        let der = base64::engine::general_purpose::STANDARD.decode(b64).unwrap();
        SigningKey::from_bytes(der[der.len() - 32..].try_into().unwrap()).sign(roh).to_bytes().to_vec()
    }

    fn manifest(fassung: &str, paket: &[u8]) -> Vec<u8> {
        let eintrag = |endung: &str| json!({ "datei": format!("publisher-{fassung}{endung}"), "groesse": paket.len(), "sha256": hex::encode(Sha256::digest(paket)) });
        serde_json::to_vec(&json!({
            "format": 1, "produkt": "publisher", "fassung": fassung, "datum": "2027-01-15", "neuerungen": { "de": "Neu." },
            "dateien": { "linux-x86_64-deb": eintrag(".deb"), "linux-x86_64-rpm": eintrag(".rpm") },
        }))
        .unwrap()
    }

    fn eingabe(manifest: &[u8], signatur: &[u8], paket: &[u8]) -> Vec<u8> { [&(manifest.len() as u32).to_be_bytes()[..], manifest, signatur, paket].concat() }

    /// Was `einspielen_von` der Paketverwaltung gab: der Inhalt der Datei; `None`, wenn es nicht so weit kam.
    fn versuch(ein: &[u8]) -> (std::io::Result<bool>, Option<Vec<u8>>) {
        let ablage = tempfile::tempdir().unwrap();
        let mut bekommen = None;
        let r = einspielen_von(&mut &ein[..], &Pruefschluessel::aus_pem(TEST_PUB).unwrap(), ablage.path(), |p| {
            assert_eq!(std::fs::metadata(p.parent().unwrap())?.permissions().mode() & 0o777, 0o755);
            bekommen = Some(std::fs::read(p)?);
            Ok(true)
        });
        assert_eq!(std::fs::read_dir(ablage.path()).unwrap().count(), 0, "der Ordner ist danach fort");
        (r, bekommen)
    }

    #[test]
    fn nur_ein_echtes_neueres_paket() {
        let paket: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let m = manifest("99.0.0", &paket);
        let s = unterschreiben(&m);
        let (r, bekommen) = versuch(&eingabe(&m, &s, &paket));
        assert!(r.unwrap());
        assert_eq!(bekommen.as_deref(), Some(&paket[..]));

        let mut anders = paket.clone();
        anders[1000] ^= 1;
        let fremd = SigningKey::from_bytes(&[9; 32]).sign(&m).to_bytes();
        let veraendert = manifest("99.0.1", &paket);
        let gleich = manifest(FASSUNG, &paket);
        let alt = manifest("0.0.1", &paket);
        let faelle: [(&str, Vec<u8>); 9] = [
            ("anderer Inhalt", eingabe(&m, &s, &anders)),
            ("zu kurz", eingabe(&m, &s, &paket[1..])),
            ("zu lang", eingabe(&m, &s, &[&paket[..], b"x"].concat())),
            ("fremder Schlüssel", eingabe(&m, &fremd, &paket)),
            ("verändertes Manifest", eingabe(&veraendert, &s, &paket)),
            ("gleiche Fassung", eingabe(&gleich, &unterschreiben(&gleich), &paket)),
            ("ältere Fassung", eingabe(&alt, &unterschreiben(&alt), &paket)),
            ("zu großes Manifest", [&u32::MAX.to_be_bytes()[..], &m].concat()),
            ("nichts", Vec::new()),
        ];
        for (was, ein) in faelle {
            let (r, bekommen) = versuch(&ein);
            assert!(r.is_err() && bekommen.is_none(), "{was}");
        }
    }

    /// Ein Entwicklungsbau oder ein Test installiert nie selbst.
    #[test]
    fn nur_das_installierte_programm() { assert!(!moeglich()); }

    /// Was das Programm verlangt, steht so auch in der Datei für polkit.
    #[test]
    fn erlaubnis_passt_zum_aufruf() {
        let p = include_str!("../../werkstatt/linux/com.slowautomatics.publisher.policy");
        assert!(p.contains(&format!("exec.path\">{PROGRAMM}<")) && p.contains(&format!("exec.argv1\">{AUFRUF}<")));
        assert_eq!(p.matches(">auth_admin<").count(), 3, "immer mit dem Passwort, nie gemerkt");
        let paket = include_str!("../../werkstatt/tauri.linux.conf.json");
        assert_eq!(paket.matches(ERLAUBNIS).count(), 2, "im deb und im rpm");
    }
}
