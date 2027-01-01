//! Wartungsmodus (ab 1.3.0, `website_optionen_setzen {wartung, wartungText}`): Solange er an ist,
//! zeigt die Website statt ihrer Seiten einen Hinweis. Er wirkt sofort, ohne Veröffentlichung, und
//! ändert weder Entwurf noch Veröffentlichung: Der Bau sieht den Stand nur anders ([`anwenden`]).
//!
//! Erreichbar bleiben Impressum, Datenschutzerklärung und Nutzungsbedingungen (Website › Angaben):
//! Das Impressum muss auch eine Website in Wartung nennen. Alle anderen Seiten, die Beiträge, die
//! Suche, der Feed und die Sitemap verlassen den Webspace, bis der Modus endet. Die Bilder bleiben
//! liegen (nur ihre Adresse mit Prüfsumme führt zu ihnen), damit Ein- und Ausschalten nicht jedes Mal
//! alle Bilder neu überträgt. `.htaccess` antwortet mit 503, damit Suchmaschinen wiederkommen
//! (`statik::htaccess::wartung`); ohne diese Regel zeigen Startseite und Fehlerseite denselben Hinweis.

use super::stand::{Rahmen, Stand};
use crate::db::Pool;
use crate::fehler::{Ergebnis, Fehler};
use serde_json::json;
use uuid::Uuid;

/// Höchstlänge des eigenen Satzes.
pub const TEXT_MAX: usize = 500;

/// Der Satz der Website, wenn der Wartungsmodus an ist (leer: der vorgegebene).
pub async fn laden(db: &Pool) -> Ergebnis<Option<String>> {
    let (an, text): (bool, String) = sqlx::query_as("SELECT wartung, wartung_text FROM website WHERE id = 1").fetch_one(db).await?;
    Ok(an.then_some(text))
}

/// Der eigene Satz: ohne Steuerzeichen außer dem Zeilenumbruch, höchstens [`TEXT_MAX`] Zeichen.
pub(super) fn text_pruefen(roh: &str) -> Ergebnis<String> {
    let t = crate::inhalte::eingabe::text_bereinigen(roh).trim().to_string();
    if t.chars().count() > TEXT_MAX {
        return Err(Fehler::ungueltig(format!("Der Hinweis ist zu lang (höchstens {TEXT_MAX} Zeichen).")).mit_details(json!({ "feld": "wartungText" })));
    }
    Ok(t)
}

/// Die Seiten, die erreichbar bleiben: die Rechtsseiten aus Kopf und Fuß.
fn rechtsseiten(r: &Rahmen) -> Vec<Uuid> { [&r.impressum, &r.datenschutz, &r.nutzungsbedingungen].into_iter().filter_map(|x| x.as_ref().and_then(|x| x.seite)).collect() }

/// Der Stand, wie ihn die Website in Wartung zeigt: nur die Rechtsseiten ohne Passwort, kein Beitrag,
/// kein Menü. Die Startseite steht nie darin, auch nicht, wenn sie eine Rechtsseite ist: Unter `/`
/// steht der Hinweis.
pub fn anwenden(stand: &Stand) -> Stand {
    let bleiben = rechtsseiten(&stand.rahmen);
    let mut s = stand.clone();
    s.seiten.retain(|x| bleiben.contains(&x.id) && !x.ist_start() && !x.schutz.aktiv);
    s.texte.clear();
    s.kopfmenue.clear();
    s
}

/// Die Adressen der Seiten, die erreichbar bleiben, ohne Schrägstrich am Anfang (`impressum`).
pub fn offene_adressen(stand: &Stand) -> Vec<String> { stand.seiten.iter().map(|s| s.slug.trim_matches('/').to_string()).filter(|s| !s.is_empty()).collect() }
