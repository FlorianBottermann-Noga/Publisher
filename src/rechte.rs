//! Rechte der Ordner und Dateien der Werkstatt unter Unix (docs/SICHERHEIT.md 10).
//!
//! Was die Werkstatt ablegt, ist nur für den Benutzer, der sie startet: die Wurzel, `websites/` und
//! der Ordner jeder Website 0700, die Datenbank samt `-wal` und `-shm` und die Originale der
//! Bibliothek 0600. Die Standardrechte (umask) ließen oft andere Benutzer desselben Rechners lesen.
//! Unter Windows schützt das Profil des Benutzers; dort tun diese Funktionen nichts, außer
//! [`gewaehlter_ordner`]: Ein selbst gewählter Ordner für die Daten liegt oft außerhalb des Profils.

use std::io;
use std::path::Path;

/// Rechte eines Ordners der Werkstatt.
pub const ORDNER: u32 = 0o700;
/// Rechte einer Datei der Werkstatt.
pub const DATEI: u32 = 0o600;

/// Legt `p` an, wenn es fehlt (fehlende Eltern mit den Standardrechten), und gibt `p` selbst 0700.
pub fn ordner(p: &Path) -> io::Result<()> {
    std::fs::create_dir_all(p)?;
    setzen(p, ORDNER)
}

/// Legt den Ordner `p` neu an, gleich mit 0700; gibt es ihn schon, ist das ein Fehler.
pub fn ordner_neu(p: &Path) -> io::Result<()> {
    #[cfg(unix)]
    let b = {
        let mut b = std::fs::DirBuilder::new();
        std::os::unix::fs::DirBuilderExt::mode(&mut b, ORDNER);
        b
    };
    #[cfg(not(unix))]
    let b = std::fs::DirBuilder::new();
    b.create(p)
}

/// Ein Ordner für die Daten, den der Betreiber selbst gewählt hat: nur für ihn. Unter Unix 0700;
/// unter Windows eine geschützte Zugriffsliste nur für den eigenen Benutzer, SYSTEM und die
/// Administratoren, vererbt an alles darin ([`crate::system::ordner_nur_fuer_mich`]). Außerhalb
/// des Profils erbte der Ordner sonst die Rechte seines Laufwerks. Nimmt das Laufwerk keine
/// Zugriffsrechte an (FAT, exFAT), ist das ein Fehler.
pub fn gewaehlter_ordner(p: &Path) -> io::Result<()> {
    #[cfg(windows)]
    return crate::system::ordner_nur_fuer_mich(p);
    #[cfg(not(windows))]
    setzen(p, ORDNER)
}

/// Gibt einer vorhandenen Datei 0600; fehlt sie, ist das kein Fehler.
pub fn datei(p: &Path) -> io::Result<()> {
    match setzen(p, DATEI) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

/// Öffnet eine Datei zum Schreiben (anlegen oder leeren), neu angelegt mit 0600.
pub async fn anlegen(p: &Path) -> io::Result<tokio::fs::File> {
    let mut o = tokio::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    o.mode(DATEI);
    o.open(p).await
}

#[cfg(unix)]
fn setzen(p: &Path, modus: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if std::fs::metadata(p)?.permissions().mode() & 0o7777 == modus {
        return Ok(());
    }
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(modus))
}

#[cfg(not(unix))]
fn setzen(p: &Path, _modus: u32) -> io::Result<()> { std::fs::metadata(p).map(|_| ()) }

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn modus(p: &Path) -> u32 { std::fs::metadata(p).unwrap().permissions().mode() & 0o7777 }

    #[tokio::test]
    async fn nur_fuer_den_eigentuemer() {
        let t = tempfile::tempdir().unwrap();
        let o = t.path().join("a");
        std::fs::create_dir(&o).unwrap();
        std::fs::set_permissions(&o, std::fs::Permissions::from_mode(0o755)).unwrap();
        ordner(&o).unwrap();
        assert_eq!(modus(&o), 0o700);
        ordner_neu(&t.path().join("b")).unwrap();
        assert_eq!(modus(&t.path().join("b")), 0o700);
        let d = o.join("d");
        drop(anlegen(&d).await.unwrap());
        assert_eq!(modus(&d), 0o600);
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o644)).unwrap();
        datei(&d).unwrap();
        assert_eq!(modus(&d), 0o600);
        datei(&o.join("fehlt")).unwrap();
    }
}
