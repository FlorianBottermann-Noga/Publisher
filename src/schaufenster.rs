//! Das Schaufenster beim Hoster (docs/UMBAU.md › 12.3, docs/SICHERHEIT.md › 6 bis 8): verbinden,
//! einrichten, hochladen, prüfen und die Briefe des Briefkastens abholen.
//!
//! - [`verbindung`]: SSH und SFTP mit gemerktem Host-Schlüssel. Jeder Zugriff geht über eine
//!   Wurzel (Web-Ordner oder `publisher/`) und einen geprüften relativen Pfad; die Werkstatt folgt
//!   auf dem Server keiner Verknüpfung.
//! - [`webspace`]: Einrichtung Schritt für Schritt und Verbinden mit dem gemerkten Zugang.
//! - [`cloudflare`]: Cloudflare Pages statt eines Webspace; eine Website hat nur eines von beiden.
//! - [`hochladen`]: Unterschied zwischen Ausgabe und Webspace, Übertragung in der Reihenfolge der
//!   Sicherheit, Fortsetzen nach einem Abbruch.
//! - [`pruefung`]: Prüfung der Adresse (Probedatei über HTTPS) und Selbstprüfung der Website.
//! - [`briefkasten`]: Schlüssel und `briefkasten.php` für den Bau; [`probe`]: ob er auf dem
//!   Webspace annimmt (erst dann zeigen die Seiten das Formular); [`abholen`]: die Briefe in die
//!   Werkstatt; [`briefe`]: lesen und löschen.
//! - [`abgleich`]: Liegt auf dem Webspace genau die hochgeladene Website, und liefert der
//!   Webserver sie so aus? Fremdes in die Quarantäne, Fehlendes und Verändertes zurück.
//! - [`notfall`]: die Notfallsicherung in `publisher/sicherung/`, nach dem Hochladen höchstens
//!   einmal am Tag und auf Knopfdruck.
//!
//! Alles, was sich mit dem Webspace derselben Website verbindet (Einrichten, Hochladen, Abholen,
//! Prüfen, Abgleichen), läuft nacheinander unter einer Sperre ([`sperren`]). Hochladen,
//! Abgleich und Notfallsicherung sind zudem Läufe ([`hochladen::als_lauf`]): Es läuft je Website immer nur einer.

pub mod abgleich;
pub mod abholen;
pub mod briefe;
pub mod briefkasten;
pub mod cloudflare;
pub mod hochladen;
pub mod notfall;
pub mod probe;
pub mod pruefung;
pub mod verbindung;
pub mod webspace;

use crate::befehle::{lesen, schreiben, Kontext, Vertrag};
use crate::fehler::Ergebnis;
use crate::web::Status;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

pub const BEFEHLE: &[Vertrag] = &[
    lesen("webspace_lesen"),
    schreiben("webspace_verbinden"),
    schreiben("webspace_host_bestaetigen"),
    schreiben("webspace_ssh_schluessel"),
    schreiben("webspace_anmelden"),
    lesen("webspace_ordner"),
    schreiben("webspace_ordner_setzen"),
    schreiben("webspace_ordner_finden"),
    schreiben("webspace_trennen"),
    schreiben("cloudflare_verbinden"),
    schreiben("cloudflare_trennen"),
    schreiben("webspace_hochladen"),
    schreiben("webspace_adresse_pruefen"),
    schreiben("webspace_pruefen"),
    lesen("briefkasten_lesen"),
    schreiben("briefkasten_abholen"),
    schreiben("briefkasten_probe"),
    schreiben("briefkasten_schluessel_erneuern"),
    lesen("briefe_lesen"),
    lesen("brief_lesen"),
    schreiben("brief_gelesen_setzen"),
    schreiben("brief_loeschen"),
    lesen("abgleich_lesen"),
    schreiben("abgleich_starten"),
    schreiben("abgleich_einstellungen_setzen"),
    lesen("quarantaene_lesen"),
    schreiben("quarantaene_loeschen"),
    schreiben("notfall_hochladen"),
    schreiben("notfall_einstellungen_setzen"),
];

pub async fn ausfuehren(k: &Kontext, name: &str, a: &Value) -> Option<Ergebnis<Value>> {
    Some(match name {
        "webspace_lesen" => webspace::lesen(k).await,
        "webspace_verbinden" => webspace::verbinden(k, a).await,
        "webspace_host_bestaetigen" => webspace::host_bestaetigen(k, a).await,
        "webspace_ssh_schluessel" => webspace::ssh_schluessel(k).await,
        "webspace_anmelden" => webspace::anmelden(k, a).await,
        "webspace_ordner" => webspace::ordner(k, a).await,
        "webspace_ordner_setzen" => webspace::ordner_setzen(k, a).await,
        "webspace_ordner_finden" => pruefung::ordner_finden(k).await,
        "webspace_trennen" => webspace::trennen(k).await,
        "cloudflare_verbinden" => cloudflare::verbinden(k, a).await,
        "cloudflare_trennen" => cloudflare::trennen(k).await,
        "webspace_hochladen" => hochladen_befehl(k, a).await,
        "webspace_adresse_pruefen" => pruefung::adresse_pruefen(k).await,
        "webspace_pruefen" => pruefung::pruefen_befehl(k).await,
        "briefkasten_lesen" => briefkasten::lesen(k).await,
        "briefkasten_abholen" => abholen::abholen_befehl(k).await,
        "briefkasten_probe" => probe::probe_befehl(k).await,
        "briefkasten_schluessel_erneuern" => briefkasten::erneuern(k, a).await,
        "briefe_lesen" => briefe::auflisten(k, a).await,
        "brief_lesen" => briefe::lesen(k, a).await,
        "brief_gelesen_setzen" => briefe::gelesen_setzen(k, a).await,
        "brief_loeschen" => briefe::loeschen(k, a).await,
        "abgleich_lesen" => abgleich::lesen(k).await,
        "abgleich_starten" => abgleich::starten_befehl(k, a).await,
        "abgleich_einstellungen_setzen" => abgleich::einstellungen_setzen(k, a).await,
        "quarantaene_lesen" => abgleich::quarantaene_lesen(k).await,
        "quarantaene_loeschen" => abgleich::quarantaene_loeschen(k, a).await,
        "notfall_hochladen" => notfall::hochladen_befehl(k, a).await,
        "notfall_einstellungen_setzen" => notfall::einstellungen_setzen(k, a).await,
        _ => return None,
    })
}

/// `webspace_hochladen {warten?}`: lädt die aktuelle Ausgabe hoch, im Hintergrund oder mit
/// `warten` bis zum Ende (dann mit Bericht). Läuft schon ein Lauf, folgt nach ihm einer
/// (`gestartet: false`), mit `warten` nach dem Warten auf ihn.
async fn hochladen_befehl(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let warten: bool = crate::befehle::arg_opt(a, "warten")?.unwrap_or(false);
    if warten { return crate::befehle::wert(hochladen::hochladen(&k.z).await?); }
    let gestartet = hochladen::im_hintergrund(&k.z);
    Ok(serde_json::json!({ "gestartet": gestartet, "fortschritt": hochladen::fortschritt(&k.z) }))
}

/// Nach einer Änderung, die außerhalb einer Veröffentlichung in die erzeugte Website eingeht
/// (Adresse für die Benachrichtigung, Publisher-Hinweis, Zugriff, Passwörter): neu bauen und, wenn ein
/// Webspace eingerichtet ist, im Hintergrund hochladen. Ein neues Passwort oder eine geänderte
/// Benachrichtigung wartet so nicht auf die nächste Veröffentlichung. Scheitert das Hochladen, steht
/// es im Bericht des Laufs (`webspace_lesen`), die Änderung selbst gilt.
///
/// Bei ausgeschalteter Website-Funktion geschieht beides nicht (Sicherheitsregel 10: Dann geht
/// nichts ins Netz). Die Website merkt sich den ausstehenden Bau (`statik::nachziehen`);
/// [`nachholen`] holt ihn nach dem Einschalten nach.
pub async fn nachziehen(z: &Status) {
    crate::statik::nachziehen(z).await;
    if let Err(f) = nach_veroeffentlichen(z, false).await { tracing::warn!("Hochladen nach einer Änderung: {}", f.text); }
}

/// In der Hintergrundrunde, nur bei eingeschalteter Website-Funktion: Blieb ein Bau liegen, während
/// sie aus war (ein neues Passwort, eine geänderte Benachrichtigung), baut und lädt die Werkstatt
/// jetzt. `true`: Es wurde nachgeholt.
pub async fn nachholen(z: &Status) -> Ergebnis<bool> {
    if !z.website_an() || !crate::statik::bau_offen(z).await? { return Ok(false); }
    nachziehen(z).await;
    Ok(true)
}

/// Hat die Website ein Ziel, auf das die Werkstatt übertragen kann (ein eingerichteter Webspace oder
/// Cloudflare Pages)?
pub async fn ziel_da(z: &Status) -> Ergebnis<bool> {
    Ok(webspace::zeile(z).await?.is_some_and(|w| w.eingerichtet()) || cloudflare::zeile(z).await?.is_some())
}

/// Nach dem Veröffentlichen (docs/UMBAU.md › 12.3, „Hochladen“): Hat die Website ein Ziel ([`ziel_da`]) und ist
/// die neue Ausgabe hochladbar, geht sie gleich hinaus. `None`: nichts hochzuladen (auch bei
/// ausgeschalteter Website-Funktion). Mit `warten` der Bericht, sonst `{gestartet, fortschritt}`
/// wie `webspace_hochladen`.
pub async fn nach_veroeffentlichen(z: &Status, warten: bool) -> Ergebnis<Option<Value>> {
    if !z.website_an() { return Ok(None); }
    if !ziel_da(z).await? { return Ok(None); }
    let lage = crate::statik::lage(z).await?;
    if lage.ordner.is_none() || lage.fehler.is_some() || lage.veraltet || lage.nicht_hochladbar.is_some() { return Ok(None); }
    if warten { return Ok(Some(crate::befehle::wert(hochladen::hochladen(z).await?)?)); }
    let gestartet = hochladen::im_hintergrund(z);
    Ok(Some(serde_json::json!({ "gestartet": gestartet, "fortschritt": hochladen::fortschritt(z) })))
}

/// Die Sperre des Webspace, je Datenbank im Prozess: Zwei Läufe derselben Website schreiben nie
/// gleichzeitig auf den Server.
pub(crate) async fn sperren(z: &Status) -> tokio::sync::OwnedMutexGuard<()> {
    static SPERREN: OnceLock<Mutex<HashMap<PathBuf, Arc<tokio::sync::Mutex<()>>>>> = OnceLock::new();
    let sperre = {
        let mut m = SPERREN.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
        m.entry(z.konfig.datenbank()).or_default().clone()
    };
    sperre.lock_owned().await
}
