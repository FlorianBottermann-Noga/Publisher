//! Was Publisher Windows direkt fragt (docs/SICHERHEIT.md 10, 12 und 13; Entscheidung des
//! Betreibers vom 7. Dezember 2026).
//!
//! Das ist der einzige Ort mit `unsafe`-Code im Kern (`[lints.rust]` in `Cargo.toml`). Jeder
//! Block ruft eine Funktion von Windows aus `windows-sys` oder von WebView2 aus `webview2-com` so auf,
//! wie Microsoft sie beschreibt, und sagt davor, warum das hält.
//!
//! - [`systemordner`]: der Ordner `System32`, wie Windows selbst ihn nennt
//!   (`GetSystemDirectoryW`), nicht wie die Umgebungsvariable `SystemRoot` ihn nennt. Von dort
//!   startet die Werkstatt PowerShell für die Benutzerkontensteuerung (`updates`).
//! - [`geheim_kopieren`]: legt den Wiederherstellungsschlüssel in die Zwischenablage, mit den
//!   Formaten, die Windows für den Verlauf der Zwischenablage (Win+V) und die Zwischenablage in der
//!   Cloud beachtet: `ExcludeClipboardContentFromMonitorProcessing`, dazu
//!   `CanIncludeInClipboardHistory` und `CanUploadToCloudClipboard` mit dem Wert 0. Dieselben setzen
//!   Passwortmanager. Nach [`GEHEIM_BLEIBT`] leert Publisher die Zwischenablage wieder, wenn der
//!   Schlüssel dann noch darin steht, gleich ob das Fenster vorn ist; beim Beenden ebenso
//!   ([`geheim_aufraeumen`]). Ob er noch darin steht, erkennt Publisher an der Nummer der
//!   Zwischenablage und an einer eigenen Marke mit einer Zufallszahl je Kopieren; den Text liest
//!   es dafür nie, auch nicht den eines anderen Programms.
//! - [`auf_netzlaufwerk`]: ob ein Pfad auf einem Netzlaufwerk liegt (`GetDriveTypeW`).
//! - [`im_browser_oeffnen`]: öffnet die geprüfte Adresse der Website im Browser des Systems, wie
//!   ein Link in einem anderen Programm (`ShellExecuteW` mit „open“).
//! - [`ordner_nur_fuer_mich`]: gibt einem selbst gewählten Ordner für die Daten eine geschützte
//!   Zugriffsliste nur für den eigenen Benutzer, SYSTEM und die Administratoren (wie das Profil).
//!   Außerhalb des Profils erbte er sonst die Rechte seines Laufwerks, auf einem zweiten Laufwerk
//!   meist „Authentifizierte Benutzer: Ändern“, und jeder Benutzer des Rechners könnte mitlesen.
//! - [`webview2_pdf`]: lässt WebView2 den Inhalt des Programmfensters als PDF schreiben (`PrintToPdf`,
//!   `werkstatt_text_pdf`), in die Datei, die der Betreiber im Dialog gewählt hat.

use std::ffi::{c_void, OsStr, OsString};
use std::io;
use std::marker::PhantomData;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::mpsc::SyncSender;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Controller, ICoreWebView2Environment, ICoreWebView2Environment6, ICoreWebView2_7, COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT,
};
use webview2_com::PrintToPdfCompletedHandler;
use windows_core::{Interface, HSTRING};
use windows_sys::Win32::Foundation::{CloseHandle, GlobalFree, LocalFree, ERROR_SUCCESS, HANDLE, HGLOBAL};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW,
    SetNamedSecurityInfoW, SDDL_REVISION_1, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    GetSecurityDescriptorDacl, GetTokenInformation, TokenUser, ACL, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, TOKEN_QUERY, TOKEN_USER,
};
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use zeroize::Zeroizing;

/// Der Ordner `System32`, wie Windows ihn nennt (`GetSystemDirectoryW`). Die Umgebungsvariable
/// `SystemRoot` erbt Publisher von dem, der es startet; diesen Ordner nicht.
pub fn systemordner() -> io::Result<PathBuf> {
    let mut puffer = vec![0u16; 260];
    for _ in 0..3 {
        let platz = u32::try_from(puffer.len()).map_err(io::Error::other)?;
        // SAFETY: `puffer` gehört uns und hat Platz für `platz` Zeichen; mehr schreibt Windows nicht.
        let n = unsafe { GetSystemDirectoryW(puffer.as_mut_ptr(), platz) } as usize;
        if n == 0 {
            return Err(io::Error::last_os_error());
        }
        if n < puffer.len() {
            puffer.truncate(n);
            let ordner = PathBuf::from(OsString::from_wide(&puffer));
            if !ordner.is_absolute() {
                return Err(io::Error::other("Windows nennt für den Systemordner keinen vollständigen Pfad"));
            }
            return Ok(ordner);
        }
        // Zu klein: `n` ist die nötige Länge samt abschließender Null.
        puffer.resize(n, 0);
    }
    Err(io::Error::other("Den Systemordner nennt Windows nicht"))
}

/// Öffnet `adresse` im Browser des Systems. Nur `https://…/` der geprüften Adresse
/// (`schaufenster::webspace::oeffentliche_adresse`); eine Adresse aus der Oberfläche kommt nie hierher.
pub fn im_browser_oeffnen(adresse: &str) -> io::Result<()> {
    if !adresse.starts_with("https://") {
        return Err(io::Error::other("Nur Adressen über HTTPS"));
    }
    let (verb, ziel) = (breit(OsStr::new("open")), breit(OsStr::new(adresse)));
    // SAFETY: Beide Zeichenketten enden mit 0 und leben bis nach dem Aufruf; kein Fenster, keine
    // Parameter und kein Ordner sind null, wie Microsoft es beschreibt.
    let r = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), ziel.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
    // Microsoft: Werte über 32 heißen Erfolg, die übrigen sind Fehlercodes.
    if r as isize > 32 { Ok(()) } else { Err(io::Error::other(format!("ShellExecuteW: {}", r as isize))) }
}

/// Eine Zeichenkette in UTF-16 mit abschließender Null, wie Windows sie erwartet.
fn breit(s: &OsStr) -> Vec<u16> { s.encode_wide().chain(std::iter::once(0)).collect() }

/// Liest eine Zeichenkette, die Windows mit `LocalAlloc` angelegt hat, und gibt ihren Speicher frei.
///
/// # Safety
/// `p` ist null oder zeigt auf eine mit 0 endende UTF-16-Zeichenkette aus `LocalAlloc`, die danach
/// niemand mehr benutzt.
unsafe fn breit_lesen_und_freigeben(p: *mut u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut n = 0;
    // SAFETY: Die Zeichenkette endet mit 0 (Zusage des Aufrufers); gelesen wird nur bis dahin.
    while unsafe { *p.add(n) } != 0 {
        n += 1;
    }
    // SAFETY: `n` Zeichen ab `p` sind gelesen und gültig.
    let s = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, n) });
    // SAFETY: `p` kam von `LocalAlloc` (Zusage des Aufrufers) und wird genau einmal freigegeben.
    unsafe { LocalFree(p.cast()) };
    s
}

/// Die SID des Benutzers, unter dem Publisher läuft, als Text (`S-1-5-21-…`).
pub fn eigene_sid() -> io::Result<String> {
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: `GetCurrentProcess` liefert ein Pseudo-Handle, das nie geschlossen wird; `token`
    // gehört danach uns und wird unten genau einmal geschlossen.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let r = (|| {
        let mut noetig = 0u32;
        // SAFETY: Ohne Puffer (null, Länge 0) nennt Windows nur die nötige Größe in `noetig`.
        unsafe { GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut noetig) };
        if noetig == 0 {
            return Err(io::Error::last_os_error());
        }
        // In `u64` angelegt: `TOKEN_USER` enthält einen Zeiger und braucht dessen Ausrichtung.
        let mut puffer = vec![0u64; (noetig as usize).div_ceil(8)];
        // SAFETY: `puffer` hat mindestens `noetig` Bytes, ist ausgerichtet und gehört uns.
        if unsafe { GetTokenInformation(token, TokenUser, puffer.as_mut_ptr().cast(), noetig, &mut noetig) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: Am Anfang des Puffers steht jetzt ein `TOKEN_USER`; seine SID liegt im selben
        // Puffer, der bis zum Ende dieses Blocks lebt.
        let sid = unsafe { (*puffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
        let mut text: *mut u16 = std::ptr::null_mut();
        // SAFETY: `sid` ist gültig (siehe oben); Windows legt den Text mit `LocalAlloc` an.
        if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `text` kam eben von `ConvertSidToStringSidW` und wird nur hier benutzt.
        Ok(unsafe { breit_lesen_und_freigeben(text) })
    })();
    // SAFETY: `token` kam von `OpenProcessToken` und wird genau einmal geschlossen.
    unsafe { CloseHandle(token) };
    r
}

/// Liegt `p` auf einem Netzlaufwerk (UNC-Pfad oder verbundenes Laufwerk)? Eine geöffnete
/// SQLite-Datei gehört nicht dorthin (Sperren übers Netz, Abbrüche).
pub fn auf_netzlaufwerk(p: &Path) -> bool {
    use std::path::{Component, Prefix};
    /// `DRIVE_REMOTE` (in `windows-sys` unter `Win32::System::WindowsProgramming`).
    const DRIVE_REMOTE: u32 = 4;
    match p.components().next() {
        Some(Component::Prefix(v)) => match v.kind() {
            Prefix::UNC(..) | Prefix::VerbatimUNC(..) => true,
            Prefix::Disk(l) | Prefix::VerbatimDisk(l) => {
                let wurzel = breit(OsStr::new(&format!("{}:\\", char::from(l))));
                // SAFETY: `wurzel` endet mit 0; Windows liest nur.
                unsafe { GetDriveTypeW(wurzel.as_ptr()) == DRIVE_REMOTE }
            }
            _ => false,
        },
        _ => false,
    }
}

/// Die eigene SID so, wie Windows sie in SDDL schreibt. Bekannte Konten kürzt Windows dort ab:
/// Das eingebaute Administratorkonto (RID 500) etwa heißt `LA`, nicht `S-1-5-21-…-500`. Wer
/// die Zugriffsliste eines Ordners als Text prüft, braucht diese Form; die lange SID allein fände
/// den eigenen Eintrag bei solchen Konten nicht.
pub fn eigene_sid_in_sddl() -> io::Result<String> {
    let text = breit(OsStr::new(&format!("O:{}", eigene_sid()?)));
    let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    // SAFETY: `text` endet mit 0; Windows legt `sd` mit `LocalAlloc` an.
    if unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(text.as_ptr(), SDDL_REVISION_1, &mut sd, std::ptr::null_mut()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut aus: *mut u16 = std::ptr::null_mut();
    // SAFETY: `sd` ist gültig; Windows legt den Text mit `LocalAlloc` an.
    let ok = unsafe { ConvertSecurityDescriptorToStringSecurityDescriptorW(sd, SDDL_REVISION_1, OWNER_SECURITY_INFORMATION, &mut aus, std::ptr::null_mut()) };
    let fehler = io::Error::last_os_error();
    // SAFETY: `sd` kam von `ConvertStringSecurityDescriptorToSecurityDescriptorW` und wird genau
    // einmal freigegeben.
    unsafe { LocalFree(sd) };
    if ok == 0 {
        return Err(fehler);
    }
    // SAFETY: `aus` kam eben von Windows und wird nur hier benutzt.
    let besitzer = unsafe { breit_lesen_und_freigeben(aus) };
    besitzer.strip_prefix("O:").map(str::to_string).ok_or_else(|| io::Error::other("Unerwartete Form des Besitzers in SDDL"))
}

/// Die Zugriffsliste eines Ordners als SDDL (`D:P(A;OICI;FA;;;SY)…`), zum Prüfen.
pub fn ordner_rechte(ordner: &Path) -> io::Result<String> {
    let pfad = breit(ordner.as_os_str());
    let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    // SAFETY: `pfad` endet mit 0; Windows legt `sd` mit `LocalAlloc` an und füllt nur ihn.
    let e = unsafe {
        GetNamedSecurityInfoW(pfad.as_ptr(), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut sd)
    };
    if e != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(e as i32));
    }
    let mut text: *mut u16 = std::ptr::null_mut();
    // SAFETY: `sd` ist gültig; Windows legt den Text mit `LocalAlloc` an.
    let ok = unsafe { ConvertSecurityDescriptorToStringSecurityDescriptorW(sd, SDDL_REVISION_1, DACL_SECURITY_INFORMATION, &mut text, std::ptr::null_mut()) };
    let fehler = io::Error::last_os_error();
    // SAFETY: `sd` kam von `GetNamedSecurityInfoW` und wird genau einmal freigegeben.
    unsafe { LocalFree(sd) };
    if ok == 0 {
        return Err(fehler);
    }
    // SAFETY: `text` kam eben von Windows und wird nur hier benutzt.
    Ok(unsafe { breit_lesen_und_freigeben(text) })
}

/// Gibt `ordner` eine geschützte Zugriffsliste: Vollzugriff nur für den eigenen Benutzer, SYSTEM
/// und die Administratoren, vererbt an alles darin; geerbte Rechte des Laufwerks gelten nicht mehr.
/// Danach liest Publisher die Liste zurück: Ein Laufwerk ohne Zugriffsrechte (FAT, exFAT) nimmt sie
/// nicht an, und das ist dann ein Fehler.
pub fn ordner_nur_fuer_mich(ordner: &Path) -> io::Result<()> {
    let sid = eigene_sid()?;
    let sddl = format!("D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FA;;;{sid})");
    let text = breit(OsStr::new(&sddl));
    let pfad = breit(ordner.as_os_str());
    let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    // SAFETY: `text` endet mit 0; Windows legt `sd` mit `LocalAlloc` an.
    if unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(text.as_ptr(), SDDL_REVISION_1, &mut sd, std::ptr::null_mut()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let r = (|| {
        let (mut da, mut vorgabe) = (0, 0);
        let mut dacl: *mut ACL = std::ptr::null_mut();
        // SAFETY: `sd` ist gültig; `dacl` zeigt danach in `sd`, der bis nach dem Setzen lebt.
        if unsafe { GetSecurityDescriptorDacl(sd, &mut da, &mut dacl, &mut vorgabe) } == 0 {
            return Err(io::Error::last_os_error());
        }
        if da == 0 || dacl.is_null() {
            return Err(io::Error::other("Die Zugriffsliste ließ sich nicht bilden"));
        }
        // SAFETY: `pfad` endet mit 0; `dacl` ist gültig (siehe oben). Besitzer, Gruppe und SACL
        // bleiben, wie sie sind (null).
        let e = unsafe {
            SetNamedSecurityInfoW(pfad.as_ptr(), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION, std::ptr::null_mut(), std::ptr::null_mut(), dacl, std::ptr::null())
        };
        if e != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(e as i32));
        }
        Ok(())
    })();
    // SAFETY: `sd` kam von `ConvertStringSecurityDescriptorToSecurityDescriptorW` und wird genau
    // einmal freigegeben; `dacl` zeigt in ihn und wird danach nicht mehr benutzt.
    unsafe { LocalFree(sd) };
    r?;
    let gesetzt = ordner_rechte(ordner)?;
    if !gesetzt.starts_with("D:P") || !gesetzt.contains(&format!(";;;{})", eigene_sid_in_sddl()?)) {
        return Err(io::Error::other("Das Laufwerk nimmt keine Zugriffsrechte an"));
    }
    Ok(())
}

/// Wie lange der Wiederherstellungsschlüssel in der Zwischenablage bleibt (wie `GEHEIM_BLEIBT` in
/// `oberflaeche/gemeinsam/bausteine.js`).
pub const GEHEIM_BLEIBT: Duration = Duration::from_secs(60);

/// Text in UTF-16 (`CF_UNICODETEXT`, in `windows-sys` unter `Win32::System::Ole`).
const CF_UNICODETEXT: u32 = 13;
/// Kein Verlauf, keine Cloud und kein anderes Programm, das die Zwischenablage beobachtet und
/// sich an die Absprache hält, nimmt den Inhalt auf.
const OHNE_BEOBACHTER: &str = "ExcludeClipboardContentFromMonitorProcessing";
/// Mit dem Wert 0: nicht in den Verlauf der Zwischenablage (Win+V).
const OHNE_VERLAUF: &str = "CanIncludeInClipboardHistory";
/// Mit dem Wert 0: nicht in die Zwischenablage in der Cloud (auf andere Geräte).
const OHNE_CLOUD: &str = "CanUploadToCloudClipboard";

/// Die eigene Marke: je Kopieren eine neue Zufallszahl (16 Bytes). Steht sie noch in der
/// Zwischenablage, ist der Schlüssel noch darin; ein anderes Programm kennt sie nicht.
const EIGENE_MARKE: &str = "SlowAutomatics.Publisher.Geheimnis";
/// Wie oft und in welchem Abstand die Uhr es nach [`GEHEIM_BLEIBT`] versucht, wenn ein anderes
/// Programm die Zwischenablage gerade offen hält (zusammen fünf Minuten).
const UHR_VERSUCHE: u32 = 60;
const UHR_ABSTAND: Duration = Duration::from_secs(5);

/// Was zuletzt als Geheimnis in die Zwischenablage ging. Der Text selbst bleibt nicht hier.
struct Abgelegt {
    /// Jedes Kopieren bekommt eine neue Nummer: Die Uhr eines früheren leert kein späteres.
    lauf: u64,
    /// Die Nummer der Zwischenablage direkt nach dem Ablegen (`GetClipboardSequenceNumber`).
    nummer: u32,
    /// Die Zufallszahl in [`EIGENE_MARKE`].
    marke: [u8; 16],
}

/// Der Stand der Ablage. Wer ihn hält, darf die Zwischenablage öffnen: immer erst er, dann die
/// Zwischenablage. So überholen sich Kopieren, Uhr und Beenden nicht.
struct Stand {
    laeufe: u64,
    abgelegt: Option<Abgelegt>,
}

static STAND: Mutex<Stand> = Mutex::new(Stand { laeufe: 0, abgelegt: None });

fn stand() -> MutexGuard<'static, Stand> { STAND.lock().unwrap_or_else(PoisonError::into_inner) }

/// Legt `text` als Geheimnis in die Zwischenablage: ohne Verlauf und ohne Cloud, und nach
/// [`GEHEIM_BLEIBT`] wieder fort, wenn es dann noch darin steht. `fenster`: das Hauptfenster von
/// Publisher als Besitzer der Zwischenablage, wie bei jedem Programm, das kopiert. Ohne Fenster
/// (null) beschreibt Microsoft, dass `SetClipboardData` nach `EmptyClipboard` scheitert; Windows 10
/// und 11 nehmen die Daten trotzdem an, und der Test von Hand prüft genau das. Gelingt ein Schritt
/// nicht, steht der Text danach nicht in der Zwischenablage.
pub fn geheim_kopieren(text: &str, fenster: *mut c_void) -> io::Result<()> {
    let marken = [format(OHNE_BEOBACHTER)?, format(OHNE_VERLAUF)?, format(OHNE_CLOUD)?];
    let eigene = format(EIGENE_MARKE)?;
    let marke: [u8; 16] = rand::random();
    // Höchstens so viele UTF-16-Einheiten wie UTF-8-Bytes: Der Puffer wächst nie um und hinterlässt
    // keine Kopie im freigegebenen Speicher.
    let mut breit = Zeroizing::new(Vec::with_capacity(2 * (text.len() + 1)));
    for z in text.encode_utf16().chain([0]) {
        breit.extend_from_slice(&z.to_ne_bytes());
    }
    let mut s = stand();
    let ablage = Ablage::oeffnen(fenster)?;
    ablage.leeren()?;
    // Erst die Marken, dann der Text. Den Verlauf füllt Windows erst nach dem Schließen; scheitert
    // vorher etwas, leert Publisher die Zwischenablage, und niemand sieht den Text ohne Marken.
    let gesetzt = marken
        .iter()
        .try_for_each(|&m| ablage.setzen(m, &0u32.to_ne_bytes()))
        .and_then(|()| ablage.setzen(eigene, &marke))
        .and_then(|()| ablage.setzen(CF_UNICODETEXT, &breit));
    if let Err(f) = gesetzt {
        let _ = ablage.leeren();
        return Err(f);
    }
    // SAFETY: ohne Vorbedingung.
    let nummer = unsafe { GetClipboardSequenceNumber() };
    drop(ablage);
    s.laeufe += 1;
    let lauf = s.laeufe;
    s.abgelegt = Some(Abgelegt { lauf, nummer, marke });
    drop(s);
    let uhr = std::thread::Builder::new().name("zwischenablage".into()).spawn(move || {
        std::thread::sleep(GEHEIM_BLEIBT);
        for versuch in 1..=UHR_VERSUCHE {
            match aufraeumen(Some(lauf)) {
                Ok(_) => return,
                Err(f) if versuch == UHR_VERSUCHE => tracing::warn!("Zwischenablage nicht geleert: {f}"),
                Err(_) => std::thread::sleep(UHR_ABSTAND),
            }
        }
    });
    if let Err(f) = uhr {
        // Ohne Uhr bliebe der Schlüssel liegen; dann lieber gleich wieder fort.
        let _ = aufraeumen(Some(lauf));
        return Err(f);
    }
    Ok(())
}

/// Leert die Zwischenablage, wenn das zuletzt abgelegte Geheimnis noch darin steht (beim Beenden
/// von Publisher). `true`, wenn sie geleert wurde.
pub fn geheim_aufraeumen() -> io::Result<bool> { aufraeumen(None) }

/// Wie [`geheim_aufraeumen`]; mit `lauf` nur, wenn das zuletzt abgelegte Geheimnis dieses ist (die
/// Uhr eines Kopierens). Vergessen ist es erst, wenn die Zwischenablage geleert ist oder sicher
/// etwas anderes enthält; scheitert vorher ein Schritt, bleibt es für den nächsten Versuch.
fn aufraeumen(lauf: Option<u64>) -> io::Result<bool> {
    let mut s = stand();
    let Some((nummer, marke)) = s.abgelegt.as_ref().filter(|a| lauf.is_none_or(|l| l == a.lauf)).map(|a| (a.nummer, a.marke)) else {
        return Ok(false);
    };
    let eigene = format(EIGENE_MARKE)?;
    let ablage = Ablage::oeffnen(std::ptr::null_mut())?;
    // Unverändert, oder die eigene Marke steht noch darin (etwa wenn ein Programm nur ein Format
    // ergänzt hat). Einen Text liest Publisher dafür nicht.
    // SAFETY: ohne Vorbedingung.
    let unseres = unsafe { GetClipboardSequenceNumber() } == nummer || ablage.daten(eigene).is_some_and(|d| d.get(..16) == Some(&marke[..]));
    if unseres {
        ablage.leeren()?;
    }
    s.abgelegt = None;
    Ok(unseres)
}

/// Die Nummer eines Formats der Zwischenablage nach seinem Namen.
fn format(name: &str) -> io::Result<u32> {
    let breit: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: `breit` endet mit einer Null und lebt über den Aufruf hinaus.
    match unsafe { RegisterClipboardFormatW(breit.as_ptr()) } {
        0 => Err(io::Error::last_os_error()),
        f => Ok(f),
    }
}

/// Die geöffnete Zwischenablage; schließt sie beim Fallenlassen. Nur in dem Thread, der sie
/// geöffnet hat (daher nicht `Send`).
struct Ablage(PhantomData<*const ()>);

impl Ablage {
    /// Öffnet die Zwischenablage. Ein anderes Programm hält sie oft kurz offen, etwa der Verlauf
    /// nach jeder Änderung; dann ein paar Versuche.
    fn oeffnen(fenster: *mut c_void) -> io::Result<Ablage> {
        let mut fehler = None;
        for versuch in 0..20 {
            // SAFETY: OpenClipboard prüft `fenster` selbst (null oder ein Fenster) und liest sonst nichts.
            if unsafe { OpenClipboard(fenster) } != 0 {
                return Ok(Ablage(PhantomData));
            }
            fehler = Some(io::Error::last_os_error());
            if versuch < 19 {
                std::thread::sleep(Duration::from_millis(25));
            }
        }
        Err(fehler.unwrap_or_else(|| io::Error::other("Zwischenablage nicht zu öffnen")))
    }

    fn leeren(&self) -> io::Result<()> {
        // SAFETY: Die Zwischenablage ist offen (`self`).
        if unsafe { EmptyClipboard() } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Legt `daten` im Format `format` ab. Den Speicher übernimmt danach Windows.
    fn setzen(&self, format: u32, daten: &[u8]) -> io::Result<()> {
        // SAFETY: GlobalAlloc gibt null oder einen eigenen Block von mindestens der verlangten Größe.
        let block = unsafe { GlobalAlloc(GMEM_MOVEABLE, daten.len().max(1)) };
        if block.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `block` ist eben angelegt und gehört uns.
        let ziel = unsafe { GlobalLock(block) }.cast::<u8>();
        if ziel.is_null() {
            let f = io::Error::last_os_error();
            // SAFETY: `block` gehört noch uns und ist nicht gesperrt.
            unsafe { GlobalFree(block) };
            return Err(f);
        }
        // SAFETY: `ziel` zeigt auf mindestens `daten.len()` beschreibbare Bytes, die sich nicht mit
        // `daten` überschneiden; danach gibt GlobalUnlock die Sperre frei.
        unsafe {
            std::ptr::copy_nonoverlapping(daten.as_ptr(), ziel, daten.len());
            GlobalUnlock(block);
        }
        // SAFETY: Die Zwischenablage ist offen; `block` ist beweglich und aus GlobalAlloc, wie
        // SetClipboardData es verlangt.
        if unsafe { SetClipboardData(format, block) }.is_null() {
            let f = io::Error::last_os_error();
            freigeben(block, daten.len());
            return Err(f);
        }
        Ok(())
    }

    /// Die Daten im Format `format`, wenn es da ist. Nur für Formate, die niemand erst auf Anfrage
    /// liefert (die eigene Marke): Fragt Publisher nach einem, das nicht da ist, wartet es auf kein
    /// anderes Programm.
    fn daten(&self, format: u32) -> Option<Vec<u8>> {
        // SAFETY: Die Zwischenablage ist offen (`self`). Den Block besitzt sie; gelesen wird nur,
        // solange er gesperrt ist, und höchstens so weit, wie er groß ist.
        unsafe {
            if IsClipboardFormatAvailable(format) == 0 {
                return None;
            }
            let block = GetClipboardData(format);
            if block.is_null() {
                return None;
            }
            let anfang = GlobalLock(block).cast::<u8>();
            if anfang.is_null() {
                return None;
            }
            let v = std::slice::from_raw_parts(anfang, GlobalSize(block)).to_vec();
            GlobalUnlock(block);
            Some(v)
        }
    }

    /// Der Text im Format `CF_UNICODETEXT`, wenn es ihn gibt (nur für den Test).
    #[cfg(test)]
    fn text(&self) -> Option<Zeroizing<String>> {
        // SAFETY: Die Zwischenablage ist offen. Den Block besitzt sie; gelesen wird nur, solange er
        // gesperrt ist, und höchstens so weit, wie er groß ist. GlobalLock liefert ausgerichteten
        // Speicher, also auch für `u16`.
        unsafe {
            let block = GetClipboardData(CF_UNICODETEXT);
            if block.is_null() {
                return None;
            }
            let anfang = GlobalLock(block).cast::<u16>();
            if anfang.is_null() {
                return None;
            }
            let alle = std::slice::from_raw_parts(anfang, GlobalSize(block) / 2);
            let ende = alle.iter().position(|&z| z == 0).unwrap_or(alle.len());
            let text = String::from_utf16(&alle[..ende]).ok().map(Zeroizing::new);
            GlobalUnlock(block);
            text
        }
    }
}

impl Drop for Ablage {
    fn drop(&mut self) {
        // SAFETY: `oeffnen` hat die Zwischenablage in diesem Thread geöffnet (`Ablage` ist nicht `Send`).
        unsafe { CloseClipboard() };
    }
}

/// Gibt einen Block frei, den Windows nicht übernommen hat, und überschreibt vorher seinen Inhalt.
fn freigeben(block: HGLOBAL, laenge: usize) {
    // SAFETY: `block` gehört uns (SetClipboardData hat ihn nicht übernommen), ist nicht gesperrt und
    // mindestens `laenge` Bytes groß.
    unsafe {
        let ziel = GlobalLock(block).cast::<u8>();
        if !ziel.is_null() {
            std::ptr::write_bytes(ziel, 0, laenge);
            GlobalUnlock(block);
        }
        GlobalFree(block);
    }
}

/// Lässt WebView2 den Inhalt des Fensters so, wie er gedruckt würde, als PDF nach `ziel` schreiben:
/// Blätter von `breite_mm` × `hoehe_mm`, ohne Ränder, im Maßstab 1, mit Hintergründen, ohne Kopf-
/// und Fußzeile. Kehrt sofort zurück; das Ende meldet WebView2 über `melden`. Aufzurufen auf dem
/// Thread der Oberfläche (die Hülle: `with_webview`).
pub fn webview2_pdf(
    fenster: &ICoreWebView2Controller,
    umgebung: &ICoreWebView2Environment,
    ziel: &Path,
    breite_mm: f64,
    hoehe_mm: f64,
    melden: SyncSender<Result<(), String>>,
) -> Result<(), String> {
    const MM_JE_ZOLL: f64 = 25.4;
    let f = |e: windows_core::Error| e.to_string();
    let fertig = PrintToPdfCompletedHandler::create(Box::new(move |ergebnis, geschrieben| {
        let _ = melden.try_send(match ergebnis {
            Ok(()) if geschrieben => Ok(()),
            Ok(()) => Err("WebView2 hat das PDF nicht geschrieben".to_string()),
            Err(f) => Err(f.to_string()),
        });
        Ok(())
    }));
    let umgebung: ICoreWebView2Environment6 = umgebung.cast().map_err(f)?;
    let pfad = HSTRING::from(ziel.as_os_str());
    // SAFETY: Beide Verweise halten lebende COM-Objekte dieses Fensters, `cast` fragt die
    // Schnittstelle vorher ab (`QueryInterface`). Der Aufruf läuft auf dem Thread, auf dem WebView2
    // sie angelegt hat; Pfad und Einstellungen leben bis zur Rückkehr, WebView2 übernimmt beides und
    // hält `fertig` selbst fest, bis es das Ende gemeldet hat.
    unsafe {
        let kern: ICoreWebView2_7 = fenster.CoreWebView2().map_err(f)?.cast().map_err(f)?;
        let e = umgebung.CreatePrintSettings().map_err(f)?;
        e.SetOrientation(COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT).map_err(f)?;
        e.SetScaleFactor(1.0).map_err(f)?;
        e.SetPageWidth(breite_mm / MM_JE_ZOLL).map_err(f)?;
        e.SetPageHeight(hoehe_mm / MM_JE_ZOLL).map_err(f)?;
        e.SetMarginTop(0.0).map_err(f)?;
        e.SetMarginBottom(0.0).map_err(f)?;
        e.SetMarginLeft(0.0).map_err(f)?;
        e.SetMarginRight(0.0).map_err(f)?;
        e.SetShouldPrintBackgrounds(true).map_err(f)?;
        e.SetShouldPrintSelectionOnly(false).map_err(f)?;
        e.SetShouldPrintHeaderAndFooter(false).map_err(f)?;
        kern.PrintToPdf(&pfad, &e, &fertig).map_err(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn systemordner_von_windows() {
        let ordner = systemordner().unwrap();
        assert!(ordner.is_absolute(), "{}", ordner.display());
        assert!(ordner.file_name().is_some_and(|n| n.eq_ignore_ascii_case("System32")), "{}", ordner.display());
        assert!(ordner.join(r"WindowsPowerShell\v1.0\powershell.exe").is_file(), "{}", ordner.display());
    }

    /// Schreibt in die Zwischenablage dieses Rechners. Was der Test selbst hineinlegt, trägt die
    /// Marken und kommt in keinen Verlauf; ein Text, der vorher ohne Marken darin stand, steht danach
    /// wieder darin, sonst bleibt sie leer.
    #[test]
    #[ignore = "schreibt in die Zwischenablage des Systems; von Hand: cargo test -p publisher --lib system:: -- --ignored"]
    fn geheim_ohne_verlauf_und_wieder_fort() {
        let null = std::ptr::null_mut();
        let ohne_beobachter = format(OHNE_BEOBACHTER).unwrap();
        let vorher = {
            let a = Ablage::oeffnen(null).unwrap();
            // SAFETY: Die Zwischenablage ist offen (`a`).
            if unsafe { IsClipboardFormatAvailable(ohne_beobachter) } != 0 { None } else { a.text() }
        };
        let breit = |text: &str| text.encode_utf16().chain([0]).flat_map(u16::to_ne_bytes).collect::<Vec<u8>>();
        // Ein anderes Programm kopiert etwas, mit der Marke für Beobachter (so kommt auch das in keinen
        // Verlauf), aber ohne die eigene Marke von Publisher.
        let fremd = |text: &str| {
            let a = Ablage::oeffnen(null).unwrap();
            a.leeren().unwrap();
            a.setzen(ohne_beobachter, &0u32.to_ne_bytes()).unwrap();
            a.setzen(CF_UNICODETEXT, &breit(text)).unwrap();
        };
        let lesen = || Ablage::oeffnen(null).unwrap().text().map(|t| t.to_string());
        let lauf = || stand().laeufe;

        geheim_kopieren("AGE-SECRET-KEY-1PROBE", null).unwrap();
        {
            let a = Ablage::oeffnen(null).unwrap();
            assert_eq!(a.text().as_deref().map(String::as_str), Some("AGE-SECRET-KEY-1PROBE"));
            assert!(a.daten(ohne_beobachter).is_some(), "{OHNE_BEOBACHTER}");
            for name in [OHNE_VERLAUF, OHNE_CLOUD] {
                assert_eq!(a.daten(format(name).unwrap()).as_deref().map(|d| &d[..4]), Some(&[0u8; 4][..]), "{name}");
            }
            let marke = stand().abgelegt.as_ref().unwrap().marke;
            assert_eq!(a.daten(format(EIGENE_MARKE).unwrap()).as_deref().map(|d| &d[..16]), Some(&marke[..]));
        }
        // Unverändert (nur geöffnet und geschlossen): Die Uhr leert die Zwischenablage, ein zweites
        // Mal ist nichts mehr zu tun.
        drop(Ablage::oeffnen(null).unwrap());
        assert!(aufraeumen(Some(lauf())).unwrap());
        assert_eq!(lesen(), None);
        assert!(!geheim_aufraeumen().unwrap());

        // Die Uhr eines früheren Kopierens lässt ein späteres stehen; das Beenden nimmt es mit.
        geheim_kopieren("AGE-SECRET-KEY-1PROBE", null).unwrap();
        let frueher = lauf();
        geheim_kopieren("AGE-SECRET-KEY-1ZWEI", null).unwrap();
        assert!(!aufraeumen(Some(frueher)).unwrap());
        assert_eq!(lesen().as_deref(), Some("AGE-SECRET-KEY-1ZWEI"));
        assert!(geheim_aufraeumen().unwrap());
        assert_eq!(lesen(), None);

        // Ergänzt ein Programm nur ein Format, ist die Nummer neu, die eigene Marke steht noch: fort.
        geheim_kopieren("AGE-SECRET-KEY-1PROBE", null).unwrap();
        {
            let a = Ablage::oeffnen(null).unwrap();
            a.setzen(format("SlowAutomatics.Publisher.Probe").unwrap(), &[1, 2, 3, 4]).unwrap();
        }
        assert!(geheim_aufraeumen().unwrap());
        assert_eq!(lesen(), None);

        // Hat danach ein anderes Programm etwas kopiert, bleibt es stehen, auch derselbe Text.
        for text in ["etwas anderes", "AGE-SECRET-KEY-1PROBE"] {
            geheim_kopieren("AGE-SECRET-KEY-1PROBE", null).unwrap();
            fremd(text);
            assert!(!geheim_aufraeumen().unwrap());
            assert_eq!(lesen().as_deref(), Some(text));
        }

        // Hält ein anderes Programm die Zwischenablage offen, scheitert das Aufräumen, ohne den
        // Schlüssel zu vergessen; der nächste Versuch leert sie.
        // Ein anderer Prozess mit einem Fenster muss es sein, wie bei Programmen, die sie wirklich
        // halten: Wer sie ohne Fenster öffnet, sperrt sie nicht für andere ohne Fenster.
        geheim_kopieren("AGE-SECRET-KEY-1PROBE", null).unwrap();
        let halten = r#"Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.Form; Add-Type -Name Ablage -Namespace Probe -MemberDefinition '[DllImport("user32.dll")] public static extern bool OpenClipboard(System.IntPtr h); [DllImport("user32.dll")] public static extern bool CloseClipboard();'; if ([Probe.Ablage]::OpenClipboard($f.Handle)) { 'offen'; Start-Sleep -Milliseconds 2500; [void][Probe.Ablage]::CloseClipboard() }"#;
        let mut halter = std::process::Command::new(systemordner().unwrap().join(r"WindowsPowerShell\v1.0\powershell.exe"))
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", halten])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut zeile = String::new();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(halter.stdout.take().unwrap()), &mut zeile).unwrap();
        assert_eq!(zeile.trim(), "offen");
        assert!(aufraeumen(Some(lauf())).is_err(), "die Zwischenablage ist offen");
        assert!(halter.wait().unwrap().success());
        assert!(aufraeumen(Some(lauf())).unwrap(), "der Schlüssel war nicht vergessen");
        assert_eq!(lesen(), None);

        let a = Ablage::oeffnen(null).unwrap();
        a.leeren().unwrap();
        if let Some(t) = vorher {
            let breit: Vec<u8> = t.encode_utf16().chain([0]).flat_map(u16::to_ne_bytes).collect();
            a.setzen(CF_UNICODETEXT, &breit).unwrap();
        }
    }
}
