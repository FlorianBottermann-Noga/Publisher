//! Publisher: die Werkstatt. Ein Programmfenster, das die Oberfläche aus dem Kern zeigt
//! (docs/UMBAU.md › 2.2, E18).
//!
//! Die Oberfläche spricht mit dem Kern über ein eigenes Protokoll des Fensters, nicht über das
//! Netz: Unter Windows heißt die Adresse `http://werkstatt.localhost/`, unter macOS und Linux
//! `werkstatt://localhost/`. Jede Anfrage geht direkt an den Router des Kerns
//! ([`publisher::werkstatt::app`], dahinter die geöffnete Website). Es gibt keinen Port, den ein
//! anderes Programm erreichen könnte.
//!
//! Was eine Website zeigt (Entwurf und erzeugte Website), kommt über ein zweites Protokoll in
//! eigener Herkunft: `http://vorschau.localhost/` unter Windows, sonst `vorschau://localhost/`
//! ([`publisher::werkstatt::vorschau_app`], docs/SICHERHEIT.md 10). Die Oberfläche zeigt sie in
//! einem Rahmen; „In neuem Tab öffnen“ und „Zur Website“ öffnen das Fenster der Vorschau, das sie
//! nie verlässt. Es gibt höchstens eines; ein weiterer Klick lädt die neue Adresse darin. Andere
//! neue Fenster gibt es nicht.
//!
//! Die Brücke von Tauri bleibt ungenutzt: Es gibt keine eigenen Befehle und keine Fähigkeiten
//! (der Ordner `capabilities/` fehlt mit Absicht), also kann die Seite im Fenster nichts am
//! System aufrufen. Das Fenster verlässt die eigene Adresse nie (`im_hauptfenster`,
//! `zurueck_zur_oberflaeche`). Die automatische Ausfüllhilfe der Web-Engine ist in beiden Fenstern
//! aus: Sie merkte sich sonst, was in Feldern stand (docs/SICHERHEIT.md 10).
//!
//! Was durch die Hülle geht, ist begrenzt ([`bedienen`]): Eine ändernde Anfrage, die nicht von
//! der Oberfläche kommt oder größer ist als jede, die der Kern annimmt, weist sie gleich ab; eine
//! Antwort über `publisher::web::ANTWORT_GRENZE` gibt sie nicht weiter, weil die Web-Engine sie
//! ganz im Speicher hielte. Eine Sicherung speichert deshalb der Kern selbst, an den Ort aus dem
//! Dialog „Speichern unter“ (`Huelle::speichern_unter`).
//!
//! Vor allem anderen entfernt `main` Umgebungsvariablen, mit denen ein anderes Programm die
//! Web-Engine fernsteuern oder austauschen könnte ([`fremde_steuerung_entfernen`]).
//!
//! Die Hülle meldet sich beim Kern an ([`Fenster`], `publisher::huelle::Huelle`): Hat der Kern
//! unter Windows das geprüfte Installationsprogramm gestartet, beendet er Publisher darüber, wie
//! beim Schließen des Fensters; unter Linux startet danach die neue Fassung. Für Sicherungen zeigt
//! sie den Dialog des Systems zum Wählen eines Ordners oder einer Datei und „Speichern unter“ (rfd,
//! über dem Hauptfenster); der Kern bekommt nur den gewählten Pfad. Unter Windows legt sie den Wiederherstellungsschlüssel über den Kern ohne
//! Verlauf in die Zwischenablage (`Huelle::geheim_kopieren`, `publisher::system`); ihr Hauptfenster
//! besitzt sie dabei, und beim Beenden räumt sie sie auf. `unsafe`-Code hat die Hülle keinen.
//!
//! Im Infobereich (Windows), in der Menüleiste (macOS) oder als Anzeige (Linux, mit
//! `libayatana-appindicator3`) hat Publisher ein Symbol mit dem Menü „Publisher öffnen“ und
//! „Publisher beenden“ ([`infobereich`]). Ist „Im Hintergrund weiterlaufen“ eingestellt, versteckt
//! Schließen das Hauptfenster nur: Abgleich, Sicherungen und geplante Beiträge laufen weiter
//! (UMBAU 12.4, Schritt 6). Ohne Symbol schließt das Fenster wie gewohnt.
//!
//! Vor dem Schließen und vor „Publisher beenden“ fragt die Hülle die Oberfläche, ob es Änderungen
//! gibt, die der Betreiber noch nicht gespeichert hat ([`vor_dem_ende`]).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Schnittstellen von Windows ruft nur der Kern (`publisher::system`); die Hülle hat keinen
// `unsafe`-Code.
#![forbid(unsafe_code)]

use axum::body::Body;
use axum::response::IntoResponse;
use publisher::dokumente::oeffnen as uebergabe;
use publisher::fehler::Fehler;
use publisher::herkunft::{self, PROTOKOLL_VORSCHAU, PROTOKOLL_WERKSTATT};
use publisher::schluesselbund::Schluesselbund;
use publisher::huelle::{Huelle, Schliessen, Wahl, Wahlen};
use publisher::werkstatt::Werkstatt;
use publisher::web::{ANTWORT_GRENZE, KOERPER_GRENZE};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tauri::http::{header, Method, Request, Response, StatusCode, Uri};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::{NewWindowResponse, PageLoadEvent, PageLoadPayload};
use tauri::{AppHandle, Manager, RunEvent, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Window, WindowEvent, Wry};
use tower::ServiceExt;

/// Die Werkstatt und ihre Router (davor der Router der Werkstatt, dahinter die geöffnete Website).
struct Kern {
    /// `None`, wenn Publisher auf diesem Rechner schon läuft: Dann zeigt das Fenster nur das.
    werkstatt: Option<Arc<Werkstatt>>,
    router: axum::Router,
    vorschau: axum::Router,
}

/// Die Hülle für den Kern: Sie beendet Publisher geordnet (`RunEvent::Exit` schließt danach die
/// Websites und gibt die Sperre frei), zeigt die Dialoge des Systems und hält das Menü im
/// Infobereich in der Sprache der Oberfläche.
struct Fenster(AppHandle);

impl Fenster {
    /// Ein Dialog des Systems über dem Hauptfenster.
    fn dialog(&self) -> rfd::AsyncFileDialog {
        let d = rfd::AsyncFileDialog::new();
        match self.0.get_webview_window(HAUPT) {
            Some(f) => d.set_parent(&f),
            None => d,
        }
    }
}

/// So lange darf die Web-Engine für ein PDF brauchen (lange Texte mit vielen Bildern).
#[cfg(any(windows, target_os = "linux"))]
const PDF_FRIST: Duration = Duration::from_secs(180);

/// Unter Windows schreibt WebView2 das PDF, aufgerufen im Kern (`publisher::system::webview2_pdf`):
/// Nur dort steht `unsafe`-Code. Das Ende meldet WebView2 über `melden`.
#[cfg(windows)]
fn pdf_schreiben(
    w: &tauri::webview::PlatformWebview,
    ziel: &Path,
    breite_mm: f64,
    hoehe_mm: f64,
    melden: std::sync::mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    publisher::system::webview2_pdf(&w.controller(), &w.environment(), ziel, breite_mm, hoehe_mm, melden)
}

/// Das Blatt für WebKitGTK: ein übliches Papier, wenn die Maße eines treffen (damit ein Drucker es
/// kennt), sonst ein eigenes; immer ohne Ränder, denn die Ränder stehen im Blatt selbst. WebKitGTK
/// nimmt die Ränder aus dieser Einrichtung, nicht aus `@page`.
#[cfg(target_os = "linux")]
fn blatt_gtk(breite_mm: f64, hoehe_mm: f64) -> gtk::PageSetup {
    use gtk::{PageOrientation, PageSetup, PaperSize, Unit};
    const BEKANNT: [(&str, f64, f64); 3] = [("iso_a4", 210.0, 297.0), ("iso_a5", 148.0, 210.0), ("na_letter", 215.9, 279.4)];
    let nah = |a: f64, b: f64| (a - b).abs() < 0.6;
    let (kurz, lang) = if breite_mm <= hoehe_mm { (breite_mm, hoehe_mm) } else { (hoehe_mm, breite_mm) };
    let blatt = PageSetup::new();
    match BEKANNT.iter().find(|(_, b, h)| nah(*b, kurz) && nah(*h, lang)) {
        Some((name, _, _)) => {
            blatt.set_paper_size(&PaperSize::new(Some(name)));
            blatt.set_orientation(if breite_mm > hoehe_mm { PageOrientation::Landscape } else { PageOrientation::Portrait });
        }
        None => blatt.set_paper_size(&PaperSize::new_custom("publisher", "Publisher", breite_mm, hoehe_mm, Unit::Mm)),
    }
    blatt.set_top_margin(0.0, Unit::Mm);
    blatt.set_bottom_margin(0.0, Unit::Mm);
    blatt.set_left_margin(0.0, Unit::Mm);
    blatt.set_right_margin(0.0, Unit::Mm);
    blatt
}

/// Lässt WebKitGTK den Inhalt des Fensters so, wie er gedruckt würde, als PDF nach `ziel` schreiben:
/// über den Drucker „In Datei drucken“ von GTK, ohne Dialog, auf Blättern von `breite_mm` ×
/// `hoehe_mm` ohne Ränder. Das Ende meldet WebKitGTK über `melden`.
#[cfg(target_os = "linux")]
fn pdf_schreiben(w: &webkit2gtk::WebView, ziel: &Path, breite_mm: f64, hoehe_mm: f64, melden: std::sync::mpsc::SyncSender<Result<(), String>>) -> Result<(), String> {
    use webkit2gtk::PrintOperationExt;
    let adresse = gtk::glib::filename_to_uri(ziel, None).map_err(|f| f.to_string())?;
    let e = gtk::PrintSettings::new();
    // Der Drucker heißt in GTK so, wie die Sprache des Systems ihn übersetzt.
    e.set_printer(&gtk::glib::dgettext(Some("gtk30"), "Print to File"));
    e.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(adresse.as_str()));
    e.set(gtk::PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some("pdf"));
    let druck = webkit2gtk::PrintOperation::new(w);
    druck.set_print_settings(&e);
    druck.set_page_setup(&blatt_gtk(breite_mm, hoehe_mm));
    let gescheitert = std::rc::Rc::new(std::cell::Cell::new(false));
    let (merker, fehler) = (gescheitert.clone(), melden.clone());
    druck.connect_failed(move |_, f| {
        merker.set(true);
        let _ = fehler.try_send(Err(f.to_string()));
    });
    druck.connect_finished(move |_| {
        if !gescheitert.get() {
            let _ = melden.try_send(Ok(()));
        }
    });
    druck.print();
    Ok(())
}

/// Das Blatt des nächsten Drucks unter Linux (`Huelle::drucken`): Der Druckbogen eines Texts braucht
/// Papier ohne Ränder, und WebKitGTK nimmt beides aus der Seiteneinrichtung des Dialogs.
#[cfg(target_os = "linux")]
static BLATT: Mutex<Option<(f64, f64)>> = Mutex::new(None);

#[cfg(target_os = "linux")]
fn blatt_vormerken(blatt: Option<(f64, f64)>) { *BLATT.lock().unwrap_or_else(PoisonError::into_inner) = blatt; }

/// Stellt den Druckdialog von WebKitGTK auf das vorgemerkte Blatt ein, einmal je Druck: Jedes
/// `window.print()` löst im Fenster das Signal „print“ aus, bevor der Dialog erscheint.
#[cfg(target_os = "linux")]
fn druckdialog_einrichten(fenster: &WebviewWindow) {
    let eingerichtet = fenster.with_webview(|w| {
        use webkit2gtk::{PrintOperationExt, WebViewExt};
        w.inner().connect_print(|_, druck| {
            if let Some((b, h)) = BLATT.lock().unwrap_or_else(PoisonError::into_inner).take() {
                druck.set_page_setup(&blatt_gtk(b, h));
            }
            false
        });
    });
    if let Err(f) = eingerichtet {
        tracing::warn!("Druckdialog: {f}");
    }
}

/// Zeigt einen Dialog in einem eigenen Thread und wartet auf die Wahl, ohne die Laufzeit des
/// Kerns aufzuhalten (wie tauri-plugin-dialog).
fn zeigen(f: impl FnOnce() -> Option<PathBuf> + Send + 'static) -> Wahl {
    Box::pin(async move { tauri::async_runtime::spawn_blocking(f).await.ok().flatten() })
}

/// Nach dem Beenden das installierte Programm starten ([`Huelle::neu_starten`])?
#[cfg(target_os = "linux")]
static NEU_STARTEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Huelle for Fenster {
    fn beenden(&self) {
        tracing::info!("Werkstatt: beendet sich für ein Update");
        self.0.exit(0);
    }

    #[cfg(target_os = "linux")]
    fn neu_starten(&self) {
        tracing::info!("Werkstatt: startet mit der neuen Fassung neu");
        NEU_STARTEN.store(true, std::sync::atomic::Ordering::SeqCst);
        self.0.exit(0);
    }

    fn schliessen_antwort(&self, antwort: Schliessen) { antwort_zum_ende(&self.0, antwort); }

    fn ordner_waehlen(&self) -> Wahl {
        let d = self.dialog();
        zeigen(move || tauri::async_runtime::block_on(d.pick_folder()).map(|h| h.path().to_path_buf()))
    }

    fn datei_waehlen(&self, endungen: &[&str]) -> Wahl {
        let d = self.dialog().add_filter(endungen.iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(", "), endungen);
        zeigen(move || tauri::async_runtime::block_on(d.pick_file()).map(|h| h.path().to_path_buf()))
    }

    fn speichern_unter(&self, name: &str) -> Wahl {
        let mut d = self.dialog().set_file_name(name);
        if let Some(endung) = Path::new(name).extension().and_then(|e| e.to_str()) {
            d = d.add_filter(format!(".{endung}"), &[endung]);
        }
        zeigen(move || tauri::async_runtime::block_on(d.save_file()).map(|h| h.path().to_path_buf()))
    }

    fn dateien_waehlen(&self) -> Wahlen {
        let d = self.dialog();
        Box::pin(async move {
            tauri::async_runtime::spawn_blocking(move || tauri::async_runtime::block_on(d.pick_files()).map(|l| l.iter().map(|h| h.path().to_path_buf()).collect()))
                .await
                .ok()
                .flatten()
        })
    }

    fn sprache_geaendert(&self, sprache: &str) {
        let Some(symbol) = self.0.tray_by_id(INFOBEREICH) else { return };
        if let Err(f) = menue(&self.0, sprache).and_then(|m| symbol.set_menu(Some(m))) {
            tracing::warn!("Menü im Infobereich: {f}");
        }
    }

    /// Unter Windows über den Kern (`publisher::system::geheim_kopieren`); das Hauptfenster besitzt
    /// die Zwischenablage, wie bei jedem Programm, das kopiert. Unter macOS und Linux kopiert die
    /// Oberfläche selbst (docs/SICHERHEIT.md 10).
    #[cfg(windows)]
    fn geheim_kopieren(&self, text: &str) -> Option<std::io::Result<()>> {
        let fenster = self.0.get_webview_window(HAUPT).and_then(|f| f.hwnd().ok()).map_or(std::ptr::null_mut(), |h| h.0);
        Some(publisher::system::geheim_kopieren(text, fenster))
    }

    fn kann_geheim_kopieren(&self) -> bool { cfg!(windows) }

    /// macOS: Die Hülle öffnet den Druckdialog, denn `window.print()` hat in einem eingebetteten
    /// WKWebView keine Wirkung. Linux: Die Oberfläche ruft `window.print()` selbst; die Hülle merkt
    /// sich nur das Blatt für den Dialog (`blatt_vormerken`). Windows: nichts zu tun, WebView2 nimmt
    /// Papier und Ränder aus `@page`.
    fn drucken(&self, _blatt: Option<(f64, f64)>) -> bool {
        #[cfg(target_os = "macos")]
        let gedruckt = match self.0.get_webview_window(HAUPT).map(|f| f.print()) {
            Some(Ok(())) => true,
            Some(Err(f)) => {
                tracing::warn!("Drucken: {f}");
                false
            }
            None => false,
        };
        #[cfg(target_os = "linux")]
        blatt_vormerken(_blatt);
        #[cfg(not(target_os = "macos"))]
        let gedruckt = false;
        gedruckt
    }

    /// Unter Windows schreibt WebView2 das PDF selbst (`PrintToPdf`), unter Linux WebKitGTK über
    /// „In Datei drucken“. Unter macOS führt der Weg über den Druckdialog („Als PDF sichern“).
    fn kann_pdf(&self) -> bool { cfg!(any(windows, target_os = "linux")) }

    #[cfg(any(windows, target_os = "linux"))]
    fn als_pdf(&self, ziel: &Path, breite_mm: f64, hoehe_mm: f64) -> publisher::huelle::Druck {
        let fenster = self.0.get_webview_window(HAUPT);
        let ziel = ziel.to_path_buf();
        Box::pin(async move {
            let fenster = fenster.ok_or_else(|| "kein Hauptfenster".to_string())?;
            let (melden, antwort) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
            let frueh = melden.clone();
            fenster
                .with_webview(move |w| {
                    #[cfg(target_os = "linux")]
                    let w = w.inner();
                    if let Err(f) = pdf_schreiben(&w, &ziel, breite_mm, hoehe_mm, melden) {
                        let _ = frueh.try_send(Err(f));
                    }
                })
                .map_err(|f| f.to_string())?;
            // Die Web-Engine meldet das Ende auf dem Thread der Oberfläche; gewartet wird daneben.
            tauri::async_runtime::spawn_blocking(move || antwort.recv_timeout(PDF_FRIST).unwrap_or_else(|_| Err("die Web-Engine hat das PDF nicht rechtzeitig geschrieben".to_string())))
                .await
                .map_err(|f| f.to_string())?
        })
    }

    /// Unter Windows über den Kern (`publisher::system::im_browser_oeffnen`), sonst mit `open`
    /// (macOS) bzw. `xdg-open` (Linux) aus ihrem festen Ordner; gewartet wird in einem eigenen Thread.
    fn im_browser_oeffnen(&self, adresse: &str) -> bool {
        #[cfg(windows)]
        let r = publisher::system::im_browser_oeffnen(adresse);
        #[cfg(not(windows))]
        let r = std::process::Command::new(if cfg!(target_os = "macos") { "/usr/bin/open" } else { "/usr/bin/xdg-open" })
            .arg(adresse)
            .spawn()
            .map(|mut kind| {
                std::thread::spawn(move || kind.wait());
            });
        r.map_err(|f| tracing::warn!("Browser des Systems: {f}")).is_ok()
    }
}

/// Die Kennung des Symbols im Infobereich.
const INFOBEREICH: &str = "publisher";
/// Das Hauptfenster.
const HAUPT: &str = "haupt";
/// Das Fenster der Vorschau (höchstens eines, [`vorschaufenster`]).
const VORSCHAU: &str = "vorschau";

/// Die Schalter für WebView2 (unter macOS und Linux ohne Wirkung). Die ersten drei setzt wry
/// sonst selbst (kleines Menü, PDF-Leiste, SmartScreen), sie gelten mit eigenen Schaltern nicht
/// mehr von allein. Dazu kein Netz im Hintergrund: Ohne diese Schalter fragt die Engine nach
/// Komponenten und Einstellungen von Microsoft und bindet dafür UDP an 0.0.0.0 (Paketprobe unter
/// Windows, AGENTS.md, Regel 6). Beide Fenster brauchen dieselben Schalter, sonst bräuchte jedes
/// einen eigenen Datenordner.
const WEBVIEW2_SCHALTER: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
--disable-background-networking --disable-component-update --disable-domain-reliability --no-pings";

/// Ob das Hauptfenster schon eine Anfrage an `/api/` gestellt hat (dann läuft die Oberfläche).
static OBERFLAECHE_LAEUFT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Welches Protokoll eine Anfrage bedient.
#[derive(Clone, Copy)]
enum Wer {
    Werkstatt,
    Vorschau,
}

/// Was das Programmprotokoll ohne `PUBLISHER_LOG` schreibt: im ausgelieferten Programm nur
/// Warnungen und Fehler. Die Ausgabe eines Programms landet unter Linux oft im Journal des Systems,
/// und Meldungen der Stufe `info` nennen Rechner, Pfade auf dem Webspace und Namen von Briefen
/// (D5, docs/DATENSCHUTZ.md). Wer mehr sehen will, setzt `PUBLISHER_LOG=info`.
const PROTOKOLL_VORGABE: &str = if cfg!(debug_assertions) { "info" } else { "warn" };

fn main() {
    // Der Aufruf mit Rechten des Systems, der ein Update installiert: ohne Fenster, ohne Werkstatt.
    #[cfg(target_os = "linux")]
    if std::env::args_os().nth(1).is_some_and(|a| a == publisher::updates::linux::AUFRUF) {
        std::process::exit(publisher::updates::linux::einspielen());
    }
    // Zuerst, solange es nur diesen einen Thread gibt: Danach liest die Protokollierung, und Tauri
    // startet Threads, die die Umgebung lesen könnten, während sie sich ändert.
    fremde_steuerung_entfernen();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_env("PUBLISHER_LOG").unwrap_or_else(|_| PROTOKOLL_VORGABE.into()))
        .init();
    // „Öffnen mit“ und der Doppelklick auf ein Dokument nennen es im Aufruf.
    let dokumente = uebergabe::aus_aufruf(std::env::args_os().skip(1));
    let app = tauri::Builder::default()
        .on_window_event(schliessen_fragen)
        .register_asynchronous_uri_scheme_protocol(PROTOKOLL_WERKSTATT, |ctx, anfrage, antwort| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn(async move {
                antwort.respond(bedienen(&app, anfrage, Wer::Werkstatt).await);
            });
        })
        .register_asynchronous_uri_scheme_protocol(PROTOKOLL_VORSCHAU, |ctx, anfrage, antwort| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn(async move {
                antwort.respond(bedienen(&app, anfrage, Wer::Vorschau).await);
            });
        })
        .setup(move |app| {
            match tauri::async_runtime::block_on(oeffnen(app.handle()))? {
                Ok(werkstatt) => {
                    tracing::info!("Werkstatt: {}", werkstatt.wurzel().display());
                    werkstatt.huelle_setzen(Arc::new(Fenster(app.handle().clone())));
                    let sprache = tauri::async_runtime::block_on(werkstatt.sprache());
                    match infobereich_sicher(app.handle(), &sprache) {
                        Ok(()) => werkstatt.infobereich_setzen(true),
                        Err(f) => tracing::warn!("Kein Symbol im Infobereich ({f}); Schließen beendet Publisher."),
                    }
                    werkstatt.dokumente_vormerken(dokumente);
                    lauschen(app.handle().clone(), werkstatt.clone());
                    app.manage(Kern { router: publisher::werkstatt::app(werkstatt.clone()), vorschau: publisher::werkstatt::vorschau_app(werkstatt.clone()), werkstatt: Some(werkstatt) });
                }
                Err(wurzel) => {
                    // Das laufende Publisher holt sein Fenster nach vorn und öffnet die Dokumente; dann
                    // braucht es dieses nicht.
                    if anklopfen(&wurzel, &dokumente, Duration::from_secs(3)) {
                        tracing::info!("Werkstatt: läuft schon; ihr Fenster ist wieder vorn");
                        std::process::exit(0);
                    }
                    tracing::warn!("Werkstatt: läuft schon ({})", wurzel.display());
                    let seite = publisher::werkstatt::laeuft_schon_app(&wurzel);
                    app.manage(Kern { router: seite.clone(), vorschau: seite, werkstatt: None });
                }
            }
            let handle = app.handle().clone();
            WebviewWindowBuilder::new(app, HAUPT, WebviewUrl::CustomProtocol(adresse("/admin/")))
                .title("Publisher")
                .inner_size(1280.0, 860.0)
                .min_inner_size(390.0, 600.0)
                .general_autofill_enabled(false)
                .additional_browser_args(WEBVIEW2_SCHALTER)
                .on_navigation(im_hauptfenster)
                .on_page_load(zurueck_zur_oberflaeche)
                .on_new_window(move |ziel, _| {
                    // Nur die Vorschau bekommt ein eigenes Fenster; gebaut wird es nach diesem
                    // Aufruf (ein Fenster im Aufruf selbst blockierte die Web-Engine).
                    if vorschau_adresse(&ziel) {
                        let h = handle.clone();
                        tauri::async_runtime::spawn(async move { vorschaufenster(&h, ziel) });
                    }
                    NewWindowResponse::Deny
                })
                .build()
                .map(|_fenster| {
                    #[cfg(target_os = "linux")]
                    druckdialog_einrichten(&_fenster);
                })?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|f| startfehler(&f.to_string()));
    app.run(|app, ereignis| match ereignis {
        // Beim Beenden die geöffneten Websites schließen: Hintergrundaufgaben halten an, die
        // Datenbank schreibt ihr Journal zurück.
        RunEvent::Exit => {
            // Steht der kopierte Wiederherstellungsschlüssel noch in der Zwischenablage, ist er
            // danach fort, auch vor Ablauf der Minute.
            #[cfg(windows)]
            if let Err(f) = publisher::system::geheim_aufraeumen() {
                tracing::warn!("Zwischenablage nicht geleert: {f}");
            }
            if let Some(w) = app.try_state::<Kern>().and_then(|k| k.werkstatt.clone()) {
                tauri::async_runtime::block_on(w.schliessen());
            }
            // Erst jetzt ist die Sperre der Werkstatt frei für die neue Fassung.
            #[cfg(target_os = "linux")]
            if NEU_STARTEN.load(std::sync::atomic::Ordering::SeqCst) {
                if let Err(f) = std::process::Command::new(publisher::updates::linux::PROGRAMM).stdin(std::process::Stdio::null()).spawn() {
                    tracing::error!("Die neue Fassung startete nicht: {f}");
                }
            }
        }
        // macOS: Ein Klick auf das Symbol im Dock holt das versteckte Fenster zurück.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { has_visible_windows: false, .. } => hervorholen(app),
        _ => {}
    });
}

/// Soll Publisher eine Umgebungsvariable vergessen? Mit diesen könnte ein anderes Programm, das
/// Publisher startet oder eine Verknüpfung dazu anlegt, die Web-Engine fernsteuern, mitlesen oder
/// austauschen: WebView2 nimmt aus `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` etwa
/// `--remote-debugging-port`, aus `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` eine andere Engine und aus
/// `WEBVIEW2_USER_DATA_FOLDER` einen anderen Speicher; WebKitGTK öffnet mit
/// `WEBKIT_INSPECTOR_SERVER` einen Port für die Entwicklerwerkzeuge, `TAURI_WEBVIEW_AUTOMATION`
/// erlaubt die Steuerung über WebDriver, `GTK_DEBUG=interactive` öffnet den Inspektor von GTK.
/// Publisher braucht keine davon. Unter Windows zählt die Groß- und Kleinschreibung nicht.
/// `WEBKIT_DISABLE_DMABUF_RENDERER` und `WEBKIT_DISABLE_COMPOSITING_MODE` bleiben: Sie helfen
/// unter Linux bei Grafiktreibern, die sonst ein leeres Fenster zeigen.
fn steuert_die_engine(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    const VORN: &[&str] = &["WEBVIEW2_", "WEBKIT_INSPECTOR_", "WEBKIT_FORCE_"];
    const GANZ: &[&str] = &["WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS", "TAURI_WEBVIEW_AUTOMATION", "GTK_DEBUG"];
    VORN.iter().any(|v| n.starts_with(v)) || GANZ.contains(&n.as_str())
}

/// Entfernt die Variablen aus [`steuert_die_engine`] aus der Umgebung dieses Prozesses; die
/// Web-Engine und ihre Hilfsprozesse erben sie dann nicht. Nur am Anfang von `main` aufrufen:
/// `remove_var` ist in Edition 2021 nicht `unsafe`, aber nur sicher, solange kein anderer Thread
/// die Umgebung liest.
fn fremde_steuerung_entfernen() {
    for (name, _) in std::env::vars_os() {
        if steuert_die_engine(&name.to_string_lossy()) {
            std::env::remove_var(&name);
        }
    }
}

/// Die Texte des Menüs im Infobereich in der Sprache der Oberfläche: (öffnen, beenden).
fn menuetexte(sprache: &str) -> (&'static str, &'static str) {
    match sprache {
        "en" => ("Open Publisher", "Quit Publisher"),
        "fr" => ("Ouvrir Publisher", "Quitter Publisher"),
        "es" => ("Abrir Publisher", "Salir de Publisher"),
        _ => ("Publisher öffnen", "Publisher beenden"),
    }
}

/// Das Menü des Symbols im Infobereich.
fn menue(app: &AppHandle, sprache: &str) -> tauri::Result<Menu<Wry>> {
    let (oeffnen, beenden) = menuetexte(sprache);
    let oeffnen = MenuItem::with_id(app, "oeffnen", oeffnen, true, None::<&str>)?;
    let beenden = MenuItem::with_id(app, "beenden", beenden, true, None::<&str>)?;
    Menu::with_items(app, &[&oeffnen, &beenden])
}

/// Das Symbol im Infobereich: Klick (links) zeigt das Fenster, das Menü öffnet es oder beendet
/// Publisher geordnet (`RunEvent::Exit`).
fn infobereich(app: &AppHandle, sprache: &str) -> Result<(), Box<dyn std::error::Error>> {
    let bild = app.default_window_icon().ok_or("Das Programm hat kein Symbol.")?.clone();
    TrayIconBuilder::with_id(INFOBEREICH)
        .icon(bild)
        .tooltip("Publisher")
        .menu(&menue(app, sprache)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "oeffnen" => hervorholen(app),
            "beenden" => vor_dem_ende(app, true),
            _ => {}
        })
        .on_tray_icon_event(|symbol, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                hervorholen(symbol.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// [`infobereich`], ohne dass Publisher daran scheitert: Unter Linux lädt das Symbol
/// `libayatana-appindicator3` erst zur Laufzeit und bricht ab, wenn sie fehlt.
fn infobereich_sicher(app: &AppHandle, sprache: &str) -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(target_os = "linux") {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| infobereich(app, sprache)))
            .unwrap_or_else(|_| Err("libayatana-appindicator3 fehlt".into()))
    } else {
        infobereich(app, sprache)
    }
}

/// Ein zweiter Start klopft an: Er legt [`publisher::werkstatt::ZEIGEN`] in die Wurzel und wartet
/// höchstens `frist`, bis das laufende Publisher die Datei entfernt hat. `false`: Niemand hat
/// geantwortet (die Datei ist wieder fort); dann zeigt das Fenster „Publisher läuft schon“.
///
/// Die `dokumente`, die dieser Start öffnen soll, liegen schon da, wenn er anklopft
/// ([`uebergabe::uebergeben`]): Wer die Datei zum Anklopfen entfernt, findet sie danach sicher.
fn anklopfen(wurzel: &Path, dokumente: &[PathBuf], frist: Duration) -> bool {
    let uebergeben = match dokumente {
        [] => None,
        d => uebergabe::uebergeben(wurzel, d).inspect_err(|f| tracing::warn!("Dokumente ließen sich nicht übergeben: {f}")).ok(),
    };
    let datei = wurzel.join(publisher::werkstatt::ZEIGEN);
    if std::fs::write(&datei, b"").is_err() {
        return false;
    }
    let ende = std::time::Instant::now() + frist;
    while std::time::Instant::now() < ende {
        std::thread::sleep(Duration::from_millis(100));
        if !datei.exists() {
            return true;
        }
    }
    let _ = std::fs::remove_file(&datei);
    // Niemand hat sie geholt: Sie sollen nicht später von selbst aufgehen.
    if let Some(u) = uebergeben {
        let _ = std::fs::remove_file(u);
    }
    false
}

/// Das laufende Publisher achtet auf das Anklopfen eines zweiten Starts ([`anklopfen`]) und holt
/// dann sein Fenster nach vorn, auch aus dem Hintergrund. Hat der zweite Start Dokumente übergeben,
/// öffnet die Oberfläche sie. Ein Rest eines früheren Laufs zählt nicht.
fn lauschen(app: AppHandle, werkstatt: Arc<Werkstatt>) {
    let datei = werkstatt.wurzel().join(publisher::werkstatt::ZEIGEN);
    let _ = std::fs::remove_file(&datei);
    // Was ein zweiter Start übergab, während dieses Publisher noch startete.
    werkstatt.dokumente_vormerken(uebergabe::abholen(werkstatt.wurzel()));
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(400));
        if datei.exists() && std::fs::remove_file(&datei).is_ok() {
            tracing::info!("Werkstatt: ein zweiter Start holt das Fenster nach vorn");
            werkstatt.dokumente_vormerken(uebergabe::abholen(werkstatt.wurzel()));
            let h = app.clone();
            let _ = app.run_on_main_thread(move || {
                hervorholen(&h);
                dokumente_melden(&h);
            });
        }
    });
}

/// Sagt der Oberfläche, dass vielleicht Dokumente warten; sie holt sie mit
/// `werkstatt_dokument_von_aussen`. Der Satz ist fest: Kein Name und kein Pfad geht auf diesem Weg in
/// die Seite.
fn dokumente_melden(app: &AppHandle) {
    if let Some(f) = app.get_webview_window(HAUPT) {
        if let Err(f) = f.eval("window.dispatchEvent(new Event('publisher-dokumente'))") {
            tracing::warn!("Dokumente melden: {f}");
        }
    }
}

/// Holt das Hauptfenster nach vorn, auch wenn es versteckt oder minimiert ist.
fn hervorholen(app: &AppHandle) {
    if let Some(f) = app.get_webview_window(HAUPT) {
        nach_vorn(&f);
    }
}

/// Zeigt ein Fenster und holt es nach vorn.
fn nach_vorn(f: &WebviewWindow) {
    let _ = f.unminimize();
    let _ = f.show();
    let _ = f.set_focus();
}

/// Die Frage an die Oberfläche, ob Publisher schließen darf ([`vor_dem_ende`]).
#[derive(Default)]
struct Frage {
    /// Jede Bitte zählt weiter: So weiß ihre Frist, ob sie noch zu ihr gehört.
    nr: u64,
    /// Die offene Frage: `true` will ganz beenden („Publisher beenden“ im Infobereich), `false` nur
    /// das Fenster schließen.
    offen: Option<bool>,
    /// Die Oberfläche hat sich gemeldet; jetzt entscheidet der Betreiber, ohne Frist.
    angekommen: bool,
}

impl Frage {
    /// Merkt sich die Frage und nennt ihre Nummer. Steht schon eine, gilt sie neu: Wer erst das
    /// Fenster schloss und dann „Publisher beenden“ wählt, will beenden.
    fn stellen(&mut self, beenden: bool) -> u64 {
        *self = Frage { nr: self.nr + 1, offen: Some(beenden || self.offen == Some(true)), angekommen: false };
        self.nr
    }

    /// `Some(beenden)` heißt: jetzt schließen. Ohne offene Frage bewirkt eine Antwort nichts.
    fn beantworten(&mut self, antwort: Schliessen) -> Option<bool> {
        match antwort {
            Schliessen::Angekommen | Schliessen::Fragt => { self.angekommen = true; None }
            Schliessen::Ja => self.offen.take(),
            Schliessen::Nein => { self.offen = None; None }
        }
    }

    /// Die Frist der Frage `nr` ist um: Hat sich niemand gemeldet, schließt Publisher trotzdem.
    fn abgelaufen(&mut self, nr: u64) -> Option<bool> {
        if self.nr == nr && !self.angekommen { self.offen.take() } else { None }
    }
}

static FRAGE: Mutex<Frage> = Mutex::new(Frage { nr: 0, offen: None, angekommen: false });

fn frage() -> std::sync::MutexGuard<'static, Frage> { FRAGE.lock().unwrap_or_else(PoisonError::into_inner) }

/// So lange darf die Oberfläche brauchen, um sich auf die Frage zu melden. Antwortet sie nicht
/// (abgestürzt, hängt), schließt Publisher trotzdem; was sie zuletzt sicherte, bleibt.
const FRIST_ZUM_ENDE: Duration = Duration::from_secs(5);

/// Der Betreiber will das Fenster schließen oder Publisher beenden. Zuerst sieht die Oberfläche nach,
/// ob es Änderungen gibt, die er noch nicht gespeichert hat, und fragt ihn dann; sie antwortet mit
/// `werkstatt_schliessen`. Der Satz an sie ist fest wie in [`dokumente_melden`]. Steht noch keine
/// Oberfläche, gibt es nichts zu fragen.
fn vor_dem_ende(app: &AppHandle, beenden: bool) {
    let offen = app.try_state::<Kern>().is_some_and(|k| k.werkstatt.is_some()) && OBERFLAECHE_LAEUFT.load(std::sync::atomic::Ordering::Relaxed);
    let Some(f) = app.get_webview_window(HAUPT).filter(|_| offen) else { return enden(app, beenden) };
    let nr = frage().stellen(beenden);
    if let Err(f) = f.eval("window.dispatchEvent(new Event('publisher-schliessen'))") {
        tracing::warn!("Vor dem Schließen fragen: {f}");
    }
    let h = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FRIST_ZUM_ENDE);
        let um = frage().abgelaufen(nr);
        if let Some(beenden) = um {
            tracing::warn!("Die Oberfläche antwortet nicht; Publisher schließt ohne Frage");
            let g = h.clone();
            let _ = h.run_on_main_thread(move || enden(&g, beenden));
        }
    });
}

/// Die Antwort der Oberfläche auf [`vor_dem_ende`].
fn antwort_zum_ende(app: &AppHandle, antwort: Schliessen) {
    let jetzt = frage().beantworten(antwort);
    let h = app.clone();
    let _ = app.run_on_main_thread(move || match jetzt {
        Some(beenden) => enden(&h, beenden),
        None if antwort == Schliessen::Fragt => hervorholen(&h),
        None => {}
    });
}

/// Schließt das Hauptfenster oder beendet Publisher, ohne noch einmal zu fragen. Läuft Publisher im
/// Hintergrund weiter (Einstellung an und ein Symbol im Infobereich da), wird das Fenster nur
/// versteckt.
fn enden(app: &AppHandle, beenden: bool) {
    if beenden {
        return app.exit(0);
    }
    let Some(f) = app.get_webview_window(HAUPT) else { return };
    let weiter = app.try_state::<Kern>().and_then(|k| k.werkstatt.clone()).is_some_and(|w| w.im_hintergrund());
    let r = if weiter { f.hide() } else { f.destroy() };
    match r {
        Ok(()) if weiter => tracing::info!("Werkstatt: läuft im Hintergrund weiter"),
        Ok(()) => {}
        Err(f) => tracing::warn!("Fenster schließen: {f}"),
    }
}

/// Der Betreiber schließt das Hauptfenster: erst fragen ([`vor_dem_ende`]). Die Vorschau schließt sofort.
fn schliessen_fragen(fenster: &Window, ereignis: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = ereignis {
        if fenster.label() == HAUPT {
            api.prevent_close();
            vor_dem_ende(fenster.app_handle(), false);
        }
    }
}

/// Öffnet die Werkstatt im lokalen Programmdatenordner (unter Windows `%LOCALAPPDATA%\Publisher\`):
/// Ein Ordner, den das System zwischen Rechnern abgleicht, verträgt keine geöffnete SQLite-Datei
/// (E20). Oberfläche und Themes kommen aus dem Programm, im Entwicklungsbau aus dem Repository.
/// Schlüssel liegen in beiden im Schlüsselbund des Systems. `Err(wurzel)` im Ergebnis: Ein
/// anderer Prozess hält die Werkstatt (`werkstatt_laeuft`).
///
/// Der Entwicklungsbau (auch die Verknüpfung aus werkzeuge/neueste-fassung.ps1 und .sh) hat einen
/// eigenen Ordner (`Publisher-Entwicklung`): Seine noch unveröffentlichten Migrationen und Testdaten
/// berühren die Daten eines installierten Publisher nicht. Die Einträge im Schlüsselbund hängen an
/// den Kennungen der Websites und kommen sich deshalb ebenfalls nicht in die Quere.
async fn oeffnen(app: &AppHandle) -> Result<Result<Arc<Werkstatt>, PathBuf>, Box<dyn std::error::Error>> {
    let name = ordnername(cfg!(target_os = "linux"), cfg!(debug_assertions));
    let wurzel = app.path().local_data_dir()?.join(name);
    let r = if cfg!(debug_assertions) {
        Werkstatt::aus_repository(&wurzel, Schluesselbund::system()).await
    } else {
        let r = app.path().resource_dir()?;
        Werkstatt::oeffnen(wurzel.clone(), r.join("oberflaeche"), r.join("themes"), Schluesselbund::system()).await
    };
    match r {
        Ok(w) => Ok(Ok(w)),
        Err(f) if f.code == "werkstatt_laeuft" => Ok(Err(wurzel)),
        Err(f) => Err(f.into()),
    }
}

/// Name des Programmdatenordners: unter Linux klein geschrieben, im Entwicklungsbau mit eigenem Namen.
fn ordnername(linux: bool, entwicklung: bool) -> &'static str {
    match (linux, entwicklung) {
        (true, false) => "publisher",
        (true, true) => "publisher-entwicklung",
        (false, false) => "Publisher",
        (false, true) => "Publisher-Entwicklung",
    }
}

/// Ohne Konsole (Windows) sähe niemand, warum Publisher nicht aufgeht: ein Fenster des Systems
/// mit dem Grund, dann Ende.
fn startfehler(grund: &str) -> ! {
    tracing::error!("Publisher konnte nicht starten: {grund}");
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Publisher")
        .set_description(format!("Publisher konnte nicht starten. / Publisher could not start.\n\n{grund}"))
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
    std::process::exit(1)
}

/// Eine Adresse des eigenen Protokolls.
fn adresse(pfad: &str) -> Url { format!("{}{pfad}", herkunft::protokoll(PROTOKOLL_WERKSTATT)).parse().expect("feste Adresse") }

/// Gleiche Herkunft: Schema, Host und Port.
fn gleiche_herkunft(a: &Url, b: &Url) -> bool { (a.scheme(), a.host_str(), a.port()) == (b.scheme(), b.host_str(), b.port()) }

/// Das Fenster zeigt nur die eigene Oberfläche; jede andere Adresse (ein Link nach draußen, eine
/// umgeleitete Seite) wird nicht geladen. Eigen heißt: Schema, Host und Port wie bei [`adresse`]
/// auf diesem System, also unter Windows weder `https` noch `werkstatt://`.
fn eigene_adresse(ziel: &Url) -> bool { gleiche_herkunft(ziel, &adresse("/")) }

/// Eine Adresse der Vorschau (`vorschau.localhost` unter Windows, sonst `vorschau://localhost`).
fn vorschau_adresse(ziel: &Url) -> bool {
    let v: Url = format!("{}/", herkunft::protokoll(PROTOKOLL_VORSCHAU)).parse().expect("feste Adresse");
    gleiche_herkunft(ziel, &v)
}

/// Was im Hauptfenster laden darf. Unter Windows fragt WebView2 hier nur für das Fenster selbst:
/// nur die eigene Adresse. Unter macOS und Linux fragt wry auch für jeden Rahmen darin, ohne zu
/// sagen, für welchen; dort darf deshalb auch die Vorschau laden, sonst bliebe ihr Rahmen in der
/// Oberfläche leer. Dass das Fenster selbst dabei nie bei der Vorschau bleibt, sorgt
/// [`zurueck_zur_oberflaeche`]; eine fremde Adresse lädt auf keinem System.
fn im_hauptfenster(ziel: &Url) -> bool { eigene_adresse(ziel) || (!cfg!(windows) && vorschau_adresse(ziel)) }

/// Hat das Hauptfenster selbst eine andere Adresse geladen als die eigene (nur unter macOS und
/// Linux möglich, und nur die Vorschau, [`im_hauptfenster`]), holt es die Oberfläche zurück.
/// Diese Meldung kommt auf allen Systemen nur für das Fenster, nie für einen Rahmen darin.
fn zurueck_zur_oberflaeche(fenster: WebviewWindow, p: PageLoadPayload<'_>) {
    if p.event() != PageLoadEvent::Started || eigene_adresse(p.url()) {
        return;
    }
    tracing::warn!("Hauptfenster: zurück zur Oberfläche");
    // Erst nach dieser Meldung: Ein neues Laden mitten in der Meldung über das alte verträgt
    // nicht jede Web-Engine.
    let f = fenster.clone();
    let _ = fenster.run_on_main_thread(move || {
        let _ = f.navigate(adresse("/admin/"));
    });
}

/// Das Fenster der Vorschau. Es verlässt die Vorschau nie und öffnet keine weiteren Fenster. Es
/// gibt höchstens eines: Ist es schon offen, lädt es `ziel` und kommt nach vorn. Sonst könnte eine
/// Seite in der Vorschau mit vielen Klicks oder Skripten Fenster um Fenster öffnen.
fn vorschaufenster(app: &AppHandle, ziel: Url) {
    // Zwei Klicks kurz nacheinander bauen sonst zwei Fenster mit derselben Kennung.
    static BAUEN: Mutex<()> = Mutex::new(());
    let _ein_bau = BAUEN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(f) = app.get_webview_window(VORSCHAU) {
        if let Err(e) = f.navigate(ziel) {
            tracing::warn!("Fenster der Vorschau: {e}");
        }
        nach_vorn(&f);
        return;
    }
    let r = WebviewWindowBuilder::new(app, VORSCHAU, WebviewUrl::CustomProtocol(ziel))
        .title("Publisher · Vorschau")
        .inner_size(1200.0, 860.0)
        .min_inner_size(360.0, 480.0)
        .general_autofill_enabled(false)
        .additional_browser_args(WEBVIEW2_SCHALTER)
        .on_navigation(vorschau_adresse)
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_document_title_changed(|fenster, titel| {
            let _ = fenster.set_title(&format!("{titel} · Vorschau"));
        })
        .build();
    if let Err(f) = r {
        tracing::error!("Fenster der Vorschau: {f}");
    }
}

/// Reicht eine Anfrage des Fensters an den Router seines Protokolls und dessen Antwort zurück.
///
/// wry hat den Körper der Anfrage schon ganz gelesen, und die Web-Engine bekommt die Antwort nur
/// ganz. Deshalb weist die Hülle vorab ab, was der Kern ohnehin ablehnte ([`vorab_ablehnen`]),
/// statt es noch einmal zu kopieren, und gibt keine Antwort über [`ANTWORT_GRENZE`] weiter.
async fn bedienen(app: &AppHandle, anfrage: Request<Vec<u8>>, wer: Wer) -> Response<Vec<u8>> {
    let Some(k) = app.try_state::<Kern>() else {
        return leer(StatusCode::SERVICE_UNAVAILABLE);
    };
    let router = match wer {
        Wer::Werkstatt => k.router.clone(),
        Wer::Vorschau => k.vorschau.clone(),
    };
    let (mut teile, koerper) = anfrage.into_parts();
    teile.uri = wie_die_engine(&teile.uri, wer);
    // Die Paketprobe wartet auf diese Zeile: Erst dann hat die Web-Engine die Oberfläche über das
    // eigene Protokoll geladen und ihr Skript läuft.
    if matches!(wer, Wer::Werkstatt) && teile.uri.path().starts_with("/api/") && !OBERFLAECHE_LAEUFT.swap(true, std::sync::atomic::Ordering::Relaxed) {
        tracing::info!("Oberfläche: erste Anfrage über das eigene Protokoll");
    }
    let antwort = match vorab_ablehnen(&teile, koerper.len(), wer) {
        Some(f) => f.into_response(),
        None => match router.oneshot(Request::from_parts(teile, Body::from(koerper))).await {
            Ok(a) => a,
            Err(nie) => match nie {},
        },
    };
    match ganz(antwort).await {
        Ok(a) => a,
        Err(f) => ganz(f.into_response()).await.unwrap_or_else(|_| leer(StatusCode::INTERNAL_SERVER_ERROR)),
    }
}

/// Die Adresse einer Anfrage so, wie die Seite sie geladen hat. WebView2 kennt eigene Schemata nur
/// als `http://werkstatt.localhost` (`herkunft::protokoll`), und so nennt die Seite ihre Herkunft
/// auch in `Origin`. wry gibt dem Handler die Adresse aber zurückübersetzt als
/// `werkstatt://localhost/…`. Der Kern vergleicht `Origin` mit der Adresse der Anfrage
/// (`publisher::web::von_der_oberflaeche`) und wiese sonst unter Windows jede ändernde Anfrage der
/// eigenen Oberfläche ab. Übersetzt wird nur genau diese Form; unter macOS und Linux sind beide
/// Formen gleich, dort bleibt die Adresse, wie sie ist.
fn wie_die_engine(uri: &Uri, wer: Wer) -> Uri {
    let name = match wer {
        Wer::Werkstatt => PROTOKOLL_WERKSTATT,
        Wer::Vorschau => PROTOKOLL_VORSCHAU,
    };
    let herkunft = herkunft::protokoll(name);
    let von_wry = uri.scheme_str() == Some(name) && uri.authority().map(|a| a.as_str()) == Some("localhost");
    if !von_wry || herkunft == format!("{name}://localhost") {
        return uri.clone();
    }
    let pfad = uri.path_and_query().map_or("/", |p| p.as_str());
    format!("{herkunft}{pfad}").parse().unwrap_or_else(|_| uri.clone())
}

/// Die ganze Antwort für die Web-Engine, höchstens [`ANTWORT_GRENZE`] groß.
async fn ganz(antwort: axum::response::Response) -> Result<Response<Vec<u8>>, Fehler> {
    let (teile, koerper) = antwort.into_parts();
    if laenge(&teile.headers).is_some_and(|n| n > ANTWORT_GRENZE as u64) {
        return Err(zu_gross_fuer_das_fenster());
    }
    match axum::body::to_bytes(koerper, ANTWORT_GRENZE).await {
        Ok(b) => Ok(Response::from_parts(teile, b.to_vec())),
        Err(e) => {
            tracing::error!("Antwort des Kerns nicht lesbar oder zu groß: {e}");
            Err(zu_gross_fuer_das_fenster())
        }
    }
}

/// `Content-Length`, wenn angegeben.
fn laenge(h: &tauri::http::HeaderMap) -> Option<u64> { h.get(header::CONTENT_LENGTH)?.to_str().ok()?.parse().ok() }

/// Weist eine Anfrage ab, bevor sie zum Kern geht: 413 über [`KOERPER_GRENZE`] (der größte Körper,
/// den der Kern annimmt, für eine Datei der Bibliothek), 403 für eine ändernde Anfrage an die
/// Werkstatt, die nicht von der eigenen Oberfläche kommt (`publisher::web::von_der_oberflaeche`,
/// dieselbe Prüfung wie im Kern). `None`: Der Kern entscheidet.
fn vorab_ablehnen(teile: &tauri::http::request::Parts, gelesen: usize, wer: Wer) -> Option<Fehler> {
    if gelesen > KOERPER_GRENZE || laenge(&teile.headers).is_some_and(|n| n > KOERPER_GRENZE as u64) {
        return Some(Fehler::zu_gross("Die Anfrage ist zu groß."));
    }
    let lesend = matches!(teile.method, Method::GET | Method::HEAD);
    if matches!(wer, Wer::Werkstatt) && !lesend && !publisher::web::von_der_oberflaeche(&teile.headers, &teile.uri) {
        return Some(publisher::web::nur_fuer_die_oberflaeche());
    }
    None
}

/// Eine Antwort, die größer wäre als [`ANTWORT_GRENZE`].
fn zu_gross_fuer_das_fenster() -> Fehler {
    Fehler::neu(StatusCode::INTERNAL_SERVER_ERROR, "antwort_zu_gross", "Das ist zu groß für das Fenster von Publisher.")
}

fn leer(status: StatusCode) -> Response<Vec<u8>> {
    let mut r = Response::new(Vec::new());
    *r.status_mut() = status;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_die_eigene_adresse() {
        assert!(eigene_adresse(&adresse("/admin/texte")));
        assert!(!eigene_adresse(&"https://example.org/".parse().unwrap()));
        assert!(!eigene_adresse(&"werkstatt://fremd/".parse().unwrap()));
        assert!(!eigene_adresse(&"file:///etc/passwd".parse().unwrap()));
        assert_eq!(eigene_adresse(&"http://werkstatt.localhost/admin/".parse().unwrap()), cfg!(windows));
        assert_eq!(eigene_adresse(&"werkstatt://localhost/admin/".parse().unwrap()), !cfg!(windows));
        assert!(!eigene_adresse(&"https://werkstatt.localhost/admin/".parse().unwrap()));
        assert!(!eigene_adresse(&"http://werkstatt.localhost:8080/admin/".parse().unwrap()));
        assert!(!eigene_adresse(&"werkstatt://localhost:8080/admin/".parse().unwrap()));
        // Die Vorschau ist eine andere Herkunft: Das Hauptfenster lädt sie nie selbst.
        assert!(!eigene_adresse(&"http://vorschau.localhost/".parse().unwrap()));
        assert!(!eigene_adresse(&"vorschau://localhost/".parse().unwrap()));
    }

    /// Unter Windows der ganze Weg eines PDFs: Ein Fenster wie das Programmfenster zeigt einen
    /// Druckbogen wie der des Editors (docs/EDITOR.md, „Drucken und PDF“), [`Huelle::als_pdf`] lässt
    /// WebView2 ihn schreiben. Jedes Blatt wird genau eine Seite in seiner Größe, hoch und quer.
    #[cfg(windows)]
    #[test]
    fn druckbogen_als_pdf() {
        const BLAETTER: usize = 3;
        const FORMATE: [(&str, f64, f64); 2] = [("hoch", 210.0, 297.0), ("quer", 297.0, 210.0)];
        fn bogen(breite: f64, hoehe: f64) -> String {
            let blatt = "<section><p>Ein Blatt mit Text, das ganz auf eine Seite geht.</p></section>".repeat(BLAETTER);
            format!(
                "<!doctype html><html lang=\"de\"><meta charset=\"utf-8\"><title>Bogen</title><style>@page {{ size: {breite}mm {hoehe}mm; margin: 0; }} \
                 body {{ margin: 0; }} section {{ box-sizing: border-box; width: {breite}mm; height: calc({hoehe}mm - 1px); padding: 25mm; overflow: hidden; \
                 break-after: page; break-inside: avoid; background: #eef; }} section:last-child {{ break-after: auto; }}</style>{blatt}</html>"
            )
        }
        /// Breite und Höhe jeder Seite in Punkt, aus den Seitenobjekten des PDFs.
        fn seiten(pdf: &[u8]) -> Vec<(f64, f64)> {
            String::from_utf8_lossy(pdf)
                .split("/MediaBox")
                .skip(1)
                .map(|rest| {
                    let kasten = rest.trim_start().trim_start_matches('[').split(']').next().unwrap_or_default();
                    let z: Vec<f64> = kasten.split_whitespace().filter_map(|n| n.parse().ok()).collect();
                    assert_eq!(z.len(), 4, "MediaBox „{kasten}“");
                    (z[2] - z[0], z[3] - z[1])
                })
                .collect()
        }
        let d = std::env::temp_dir().join(format!("publisher-pdf-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (laedt, geladen) = std::sync::mpsc::sync_channel::<()>(4);
        let (melden, ergebnis) = std::sync::mpsc::sync_channel::<Result<Vec<Vec<u8>>, String>>(1);
        let ordner = d.clone();
        let app = tauri::Builder::default()
            .any_thread()
            .register_uri_scheme_protocol("bogen", |_, anfrage| {
                let (_, b, h) = FORMATE.into_iter().find(|(name, ..)| anfrage.uri().path().ends_with(name)).unwrap_or(FORMATE[0]);
                tauri::http::Response::builder().header("content-type", "text/html; charset=utf-8").body(bogen(b, h).into_bytes()).unwrap()
            })
            .setup(move |app| {
                let ziel = |name: &str| -> Url { format!("http://bogen.localhost/{name}").parse().unwrap() };
                let fenster = WebviewWindowBuilder::new(app, HAUPT, WebviewUrl::CustomProtocol(ziel(FORMATE[0].0)))
                    .additional_browser_args(WEBVIEW2_SCHALTER)
                    .data_directory(ordner.join("webview2"))
                    .on_page_load(move |_, seite| {
                        if matches!(seite.event(), PageLoadEvent::Finished) {
                            let _ = laedt.try_send(());
                        }
                    })
                    .build()?;
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    let huelle = Fenster(handle.clone());
                    let alle = FORMATE
                        .into_iter()
                        .enumerate()
                        .map(|(i, (name, breite, hoehe))| {
                            if i > 0 {
                                fenster.navigate(ziel(name)).map_err(|f| f.to_string())?;
                            }
                            geladen.recv_timeout(Duration::from_secs(60)).map_err(|_| format!("„{name}“ lädt nicht"))?;
                            let datei = ordner.join(format!("{name}.pdf"));
                            tauri::async_runtime::block_on(huelle.als_pdf(&datei, breite, hoehe))?;
                            std::fs::read(&datei).map_err(|f| f.to_string())
                        })
                        .collect();
                    let _ = melden.send(alle);
                    handle.exit(0);
                });
                Ok(())
            })
            .build(tauri::generate_context!())
            .unwrap();
        app.run_return(|_, _| {});
        let pdfs = ergebnis.recv_timeout(Duration::from_secs(1)).expect("das Fenster schloss ohne Ergebnis").unwrap();
        for ((name, breite, hoehe), pdf) in FORMATE.into_iter().zip(&pdfs) {
            let s = seiten(pdf);
            assert_eq!(s.len(), BLAETTER, "{name}: je Blatt eine Seite, keine leere dazwischen: {s:?}");
            for (b, h) in s {
                assert!((b - breite / 25.4 * 72.0).abs() < 1.5 && (h - hoehe / 25.4 * 72.0).abs() < 1.5, "{name}: {b} × {h} pt");
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn anklopfen_ohne_und_mit_antwort() {
        let d = std::env::temp_dir().join(format!("publisher-anklopfen-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let datei = d.join(publisher::werkstatt::ZEIGEN);
        // Niemand antwortet: false, und die Datei ist wieder fort.
        assert!(!anklopfen(&d, &[d.join("Brief.docx")], Duration::from_millis(300)));
        assert_eq!(uebergabe::abholen(&d), Vec::<PathBuf>::new(), "was niemand holt, geht nicht später auf");
        assert!(!datei.exists());
        // Ein laufendes Publisher entfernt die Datei: true. Unter Windows hält manchmal ein anderes
        // Programm (Virenschutz) eine neue Datei kurz fest; die Wache versucht es deshalb so lange, wie
        // der zweite Start wartet.
        let frist = Duration::from_secs(15);
        let wache = {
            let datei = datei.clone();
            std::thread::spawn(move || {
                let ende = std::time::Instant::now() + frist;
                while std::time::Instant::now() < ende {
                    if std::fs::remove_file(&datei).is_ok() {
                        return true;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                false
            })
        };
        assert!(anklopfen(&d, &[d.join("Brief.docx")], frist));
        assert!(wache.join().unwrap());
        assert_eq!(uebergabe::abholen(&d), [d.join("Brief.docx")], "das Dokument liegt bereit, sobald es antwortet");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Vor dem Schließen fragt die Hülle; geschlossen wird nach „Ja“ oder ohne jede Antwort, nie ungefragt.
    #[test]
    fn vor_dem_schliessen_wird_gefragt() {
        let mut f = Frage::default();
        assert_eq!(f.beantworten(Schliessen::Ja), None, "ohne Frage schließt die Oberfläche nichts");
        let eins = f.stellen(false);
        assert_eq!(f.beantworten(Schliessen::Angekommen), None);
        assert_eq!(f.abgelaufen(eins), None, "angekommen: Der Betreiber hat alle Zeit");
        assert_eq!(f.beantworten(Schliessen::Fragt), None);
        assert_eq!(f.beantworten(Schliessen::Nein), None);
        assert_eq!(f.beantworten(Schliessen::Ja), None, "nach „Abbrechen“ gilt kein altes Ja");

        // Erst das Fenster, dann „Publisher beenden“: Beenden gilt, und eine alte Frist zählt nicht mehr.
        let zwei = f.stellen(false);
        let drei = f.stellen(true);
        assert_eq!([f.abgelaufen(eins), f.abgelaufen(zwei)], [None, None]);
        f.stellen(false);
        assert_eq!(f.abgelaufen(drei), None);
        assert_eq!(f.beantworten(Schliessen::Ja), Some(true));
        let vier = f.stellen(false);
        assert_eq!(f.abgelaufen(vier), Some(false), "niemand antwortet: schließen wie früher");
        assert_eq!(f.beantworten(Schliessen::Ja), None);
    }

    #[test]
    fn menue_in_jeder_sprache() {
        for s in ["de", "en", "fr", "es"] {
            let (a, b) = menuetexte(s);
            assert!(a.contains("Publisher") && b.contains("Publisher") && a != b, "{s}");
        }
        assert_eq!(menuetexte("xx"), menuetexte("de"));
    }

    /// Das Hauptfenster: unter Windows nur die eigene Adresse; unter macOS und Linux auch die
    /// Vorschau, weil dort jeder Rahmen hier gefragt wird. Fremdes nirgends.
    #[test]
    fn hauptfenster_und_rahmen() {
        assert!(im_hauptfenster(&adresse("/admin/")));
        let v: Url = format!("{}/beitraege/x/", herkunft::protokoll(PROTOKOLL_VORSCHAU)).parse().unwrap();
        assert_eq!(im_hauptfenster(&v), !cfg!(windows));
        for fremd in ["https://example.org/", "http://localhost/", "file:///etc/passwd", "about:blank", "data:text/html,x"] {
            assert!(!im_hauptfenster(&fremd.parse().unwrap()), "{fremd}");
        }
    }

    #[test]
    fn umgebung_ohne_fernsteuerung() {
        for weg in [
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "webview2_additional_browser_arguments",
            "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER",
            "WEBVIEW2_USER_DATA_FOLDER",
            "WEBVIEW2_RELEASE_CHANNEL_PREFERENCE",
            "WEBVIEW2_PIPE_FOR_SCRIPT_DEBUGGER",
            "WEBKIT_INSPECTOR_SERVER",
            "WEBKIT_INSPECTOR_HTTP_SERVER",
            "WEBKIT_FORCE_SANDBOX",
            "WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS",
            "TAURI_WEBVIEW_AUTOMATION",
            "GTK_DEBUG",
        ] {
            assert!(steuert_die_engine(weg), "{weg}");
        }
        for bleibt in ["PATH", "PUBLISHER_LOG", "WEBKIT_DISABLE_DMABUF_RENDERER", "WEBKIT_DISABLE_COMPOSITING_MODE", "GTK_THEME", "WEBVIEW2", "LANG"] {
            assert!(!steuert_die_engine(bleibt), "{bleibt}");
        }
    }

    /// Vor dem Kern: zu große Anfragen 413, ändernde Anfragen an die Werkstatt ohne den Kopf der
    /// Oberfläche oder aus fremder Herkunft 403; lesende und die der Oberfläche gehen weiter.
    #[test]
    fn vorab_abgewiesen() {
        let teile = |methode: Method, koepfe: &[(&str, String)]| {
            let mut r = Request::builder().method(methode).uri(adresse("/api/befehl").as_str());
            for (k, v) in koepfe {
                r = r.header(*k, v);
            }
            r.body(()).unwrap().into_parts().0
        };
        let eigen = herkunft::protokoll(PROTOKOLL_WERKSTATT).to_string();
        let api = ("x-publisher-api", "1".to_string());
        let status = |f: Option<Fehler>| f.map(|f| f.status);
        assert_eq!(status(vorab_ablehnen(&teile(Method::POST, &[api.clone(), ("origin", eigen.clone())]), 10, Wer::Werkstatt)), None);
        assert_eq!(status(vorab_ablehnen(&teile(Method::GET, &[]), 0, Wer::Werkstatt)), None);
        assert_eq!(status(vorab_ablehnen(&teile(Method::POST, &[]), 10, Wer::Werkstatt)), Some(StatusCode::FORBIDDEN));
        assert_eq!(status(vorab_ablehnen(&teile(Method::POST, &[("x-publisher-api", "0".into())]), 10, Wer::Werkstatt)), Some(StatusCode::FORBIDDEN));
        let fremd = ("origin", herkunft::protokoll(PROTOKOLL_VORSCHAU).to_string());
        assert_eq!(status(vorab_ablehnen(&teile(Method::POST, &[api.clone(), fremd]), 10, Wer::Werkstatt)), Some(StatusCode::FORBIDDEN));
        assert_eq!(status(vorab_ablehnen(&teile(Method::POST, std::slice::from_ref(&api)), KOERPER_GRENZE + 1, Wer::Werkstatt)), Some(StatusCode::PAYLOAD_TOO_LARGE));
        let angekuendigt = ("content-length", (KOERPER_GRENZE as u64 + 1).to_string());
        assert_eq!(status(vorab_ablehnen(&teile(Method::POST, &[api.clone(), angekuendigt]), 0, Wer::Werkstatt)), Some(StatusCode::PAYLOAD_TOO_LARGE));
        // Die Vorschau kennt nur GET und HEAD; das sagt ihr Router selbst.
        assert_eq!(status(vorab_ablehnen(&teile(Method::POST, &[]), 10, Wer::Vorschau)), None);
    }

    /// wry gibt dem Handler unter Windows `werkstatt://localhost/…`, die Seite nennt in `Origin`
    /// aber `http://werkstatt.localhost`. Nach [`wie_die_engine`] (wie in [`bedienen`]) kommt eine
    /// Anfrage der Oberfläche durch, eine aus der Vorschau weiter nicht.
    #[test]
    fn adresse_wie_die_engine() {
        let von_wry: Uri = "werkstatt://localhost/api/befehl?x=1".parse().unwrap();
        let u = wie_die_engine(&von_wry, Wer::Werkstatt);
        if cfg!(windows) {
            assert_eq!(u.to_string(), "http://werkstatt.localhost/api/befehl?x=1");
        } else {
            assert_eq!(u, von_wry);
        }
        let v = wie_die_engine(&"vorschau://localhost/".parse().unwrap(), Wer::Vorschau);
        assert_eq!(v.to_string(), format!("{}/", herkunft::protokoll(PROTOKOLL_VORSCHAU)));
        // Nur genau die Form von wry wird übersetzt.
        for bleibt in ["vorschau://localhost/x", "werkstatt://fremd/x", "werkstatt://localhost:8080/x", "http://werkstatt.localhost/x", "/api/befehl"] {
            let u: Uri = bleibt.parse().unwrap();
            assert_eq!(wie_die_engine(&u, Wer::Werkstatt), u, "{bleibt}");
        }
        let anfrage = |origin: String| {
            let r = Request::builder().method(Method::POST).uri(von_wry.clone()).header("x-publisher-api", "1").header("origin", origin);
            let mut t = r.body(()).unwrap().into_parts().0;
            t.uri = wie_die_engine(&t.uri, Wer::Werkstatt);
            t
        };
        assert!(vorab_ablehnen(&anfrage(herkunft::protokoll(PROTOKOLL_WERKSTATT)), 10, Wer::Werkstatt).is_none());
        let fremd = vorab_ablehnen(&anfrage(herkunft::protokoll(PROTOKOLL_VORSCHAU)), 10, Wer::Werkstatt);
        assert_eq!(fremd.map(|f| f.status), Some(StatusCode::FORBIDDEN));
    }

    /// Eine Antwort über der Grenze kommt als Fehler, den die Oberfläche zeigen kann, nicht ganz.
    #[test]
    fn antwort_begrenzt() {
        let gross = axum::response::Response::builder().header("content-length", (ANTWORT_GRENZE as u64 + 1).to_string()).body(Body::empty()).unwrap();
        let f = tauri::async_runtime::block_on(ganz(gross)).unwrap_err();
        assert_eq!((f.status, f.code), (StatusCode::INTERNAL_SERVER_ERROR, "antwort_zu_gross"));
        let klein = axum::response::Response::builder().body(Body::from("ok")).unwrap();
        assert_eq!(tauri::async_runtime::block_on(ganz(klein)).unwrap().body(), b"ok");
    }

    #[test]
    fn nur_die_vorschau_bekommt_ein_fenster() {
        assert_eq!(vorschau_adresse(&"http://vorschau.localhost/beitraege/x/".parse().unwrap()), cfg!(windows));
        assert_eq!(vorschau_adresse(&"vorschau://localhost/_entwurf/".parse().unwrap()), !cfg!(windows));
        assert!(!vorschau_adresse(&adresse("/admin/")));
        assert!(!vorschau_adresse(&"https://vorschau.localhost/".parse().unwrap()));
        assert!(!vorschau_adresse(&"https://example.org/".parse().unwrap()));
        assert!(!vorschau_adresse(&"http://vorschau.localhost:81/".parse().unwrap()));
    }

    #[test]
    fn entwicklungsbau_mit_eigenem_ordner() {
        assert_eq!(ordnername(false, false), "Publisher", "derselbe Ordner wie bisher für installierte Pakete");
        assert_eq!(ordnername(true, false), "publisher");
        assert_ne!(ordnername(false, true), ordnername(false, false));
        assert_ne!(ordnername(true, true), ordnername(true, false));
    }
}
