//! Das Kontaktformular: ein Baustein (`kontaktformular`), der sich in jede Seite einfügen lässt,
//! und seine Einstellung unter Website › Angaben.
//!
//! - **Darstellung** ([`html`]): semantisches HTML ohne Skript mit Klassen für die Themes
//!   (`kontaktformular`, `kontaktformular-form`, `kontaktformular-feld`, …; siehe
//!   docs/OBERFLAECHE.md), sichtbaren Beschriftungen, Prüfung im Browser über HTML-Attribute und
//!   Fehlern am Feld (`aria-describedby`) mit einer Statusmeldung (`aria-live`). Alle Wörter in
//!   der Sprache der Adresse (`/en/…`).
//! - **Annahme** ([`Lage::annahme`]): Nachrichten nimmt der Briefkasten auf dem Webspace an
//!   (`schaufenster::briefkasten`), erst wenn eine Probe dort gelungen ist. Dann erscheint das
//!   Formular mit Skript (`briefkasten.js`); ohne Skript steht ein Hinweis mit dem Weg zum
//!   Impressum da. Vorher, und in der Vorschau, steht an Stelle des Formulars ein Hinweis.
//! - **Einstellung** (Website › Angaben, ab Etappe 4a): nur die Adresse für die Benachrichtigung;
//!   sie wirkt sofort (`website_kontaktformular_setzen`). Beschriftungen und Hinweise sind die
//!   Standardtexte in der Sprache der Website ([`texte::standard`]). Das Formular hat immer ein
//!   Betreff-Feld und keine Einwilligung (Rechtsgrundlage ist Art. 6 Abs. 1 lit. f DSGVO, wie in der
//!   Vorlage der Datenschutzerklärung, `website::angaben`) und verweist auf die
//!   Datenschutzerklärung der Website.

pub mod texte;

mod formular;

pub use formular::html;

use super::stand::Seite;
use crate::befehle::{arg, Kontext};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use serde_json::{json, Map, Value};
use uuid::Uuid;

/// Die Art des Bausteins.
pub const ART: &str = "kontaktformular";
/// Höchstlänge des Alternativtexts zum Bild am Formular (wie in Galerien).
pub const BILD_ALT_MAX: usize = 300;
/// Größengrenze für Formulare der Website (`POST` der Seitenpasswörter).
pub const GRENZE: usize = 96 * 1024;
/// Höchstlängen der Felder (Zeichen).
pub const NAME_MAX: usize = 100;
pub const EMAIL_MAX: usize = 254;
pub const BETREFF_MAX: usize = 150;
pub const NACHRICHT_MAX: usize = 5000;

// ------------------------------------------------------------ Einstellung

/// Die Adresse für die Benachrichtigung ohne Inhalt, die der Briefkasten schickt (docs/SICHERHEIT.md
/// › Briefkasten; leer: keine). Die Werkstatt selbst sendet keine E-Mail.
pub async fn empfaenger(z: &Status) -> Ergebnis<String> {
    Ok(sqlx::query_scalar("SELECT empfaenger FROM kontaktformular WHERE id = 1").fetch_one(&z.db).await?)
}

/// Prüft die Daten des Blocks beim Speichern eines Texts (`text_anlegen`, `text_speichern`;
/// bis Etappe 2c die Seiten). Ab 0.1.7 hat er wahlweise ein Bild aus der Bibliothek wie die anderen
/// Bildbausteine (`medien` als Kennung, `bild` als Name für die Oberfläche, `alt`; dass es ein
/// Bild ist, prüft `neue_medien_pruefen`, öffentlich wird nur die Kopie der Veröffentlichung) und
/// `bildZuerst`: auf schmalen Bildschirmen das Bild vor dem Formular (sonst danach). 422
/// `ungueltig` mit `details {feld: "bloecke", block, art}`.
pub fn daten_pruefen(block: &str, d: &mut Map<String, Value>) -> Ergebnis<()> {
    let falsch = |t: &str| Fehler::ungueltig(t).mit_details(json!({ "feld": "bloecke", "block": block, "art": ART }));
    match d.get("medien") {
        None | Some(Value::Null) => {}
        Some(Value::String(m)) if m.trim().is_empty() => { d.remove("medien"); }
        Some(Value::String(m)) => {
            let id = Uuid::parse_str(m.trim()).map_err(|_| falsch("Das Bild am Kontaktformular verweist auf keine hochgeladene Datei."))?;
            d.insert("medien".into(), json!(id.to_string()));
        }
        Some(_) => return Err(falsch("Das Bild am Kontaktformular verweist auf keine hochgeladene Datei.")),
    }
    match d.get("alt") {
        None | Some(Value::Null) => {}
        Some(Value::String(a)) => {
            let a = a.split_whitespace().collect::<Vec<_>>().join(" ");
            if a.chars().count() > BILD_ALT_MAX { return Err(falsch(&format!("Der Alternativtext ist zu lang (höchstens {BILD_ALT_MAX} Zeichen)."))); }
            if a.is_empty() { d.remove("alt"); } else { d.insert("alt".into(), json!(a)); }
        }
        Some(_) => return Err(falsch("Der Alternativtext hat nicht die erwartete Form.")),
    }
    match d.get("bildZuerst") {
        None | Some(Value::Null) => { d.remove("bildZuerst"); }
        Some(Value::Bool(_)) => {}
        Some(_) => return Err(falsch("„Bild zuerst“ ist ja oder nein.")),
    }
    Ok(())
}

/// Steht auf der Seite ein Kontaktformular?
pub fn auf_seite(s: &Seite) -> bool { s.bloecke().iter().any(|b| b["art"] == ART) }

/// Der Anker eines Formulars: das erste auf der Seite heißt `kontaktformular` (dorthin führen
/// Links wie im Fuß-Kontaktblock), weitere `kontaktformular-<baustein>`.
pub fn anker(s: &Seite, baustein: &str) -> String {
    let erstes = s.bloecke().iter().find(|b| b["art"] == ART).and_then(|b| b["id"].as_str());
    if erstes == Some(baustein) { "kontaktformular".into() } else { format!("kontaktformular-{baustein}") }
}

/// Die Adresse der ersten Seite mit Kontaktformular im veröffentlichten Stand, mit Anker
/// (für Knöpfe ohne eigenes Ziel und den Fuß-Kontaktblock).
pub fn ziel(stand: &super::stand::Stand) -> Option<String> {
    stand.seiten.iter().find(|s| auf_seite(s)).map(|s| format!("{}#kontaktformular", s.slug))
}

/// Wohin das Formular schickt (im Web-Ordner neben `index.html`).
pub const BRIEFKASTEN: &str = "/briefkasten.php";

// ------------------------------------------------------------ Befehle

/// Ausführung der Befehle `website_kontaktformular_*` (Verträge in `website::BEFEHLE`).
pub async fn ausfuehren(k: &Kontext, name: &str, a: &Value) -> Option<Ergebnis<Value>> {
    let r = match name {
        "website_kontaktformular_lesen" => lesen(k).await,
        "website_kontaktformular_setzen" => setzen(k, a).await,
        _ => return None,
    };
    Some(r)
}

/// `website_kontaktformular_lesen` → `{empfaenger, grenzen: {email}, seiten: [{id, titel, slug}],
/// status: {webspace, bereit, annahme, datenschutzSeite}}`.
async fn lesen(k: &Kontext) -> Ergebnis<Value> {
    let empfaenger = empfaenger(&k.z).await?;
    // Ohne Datenschutzerklärung der Website (Angaben) und ohne Seite unter /datenschutz fehlt am
    // Formular der Link (`darstellung::datenschutz_ziel`).
    let datenschutz_da: bool = sqlx::query_scalar(
        "SELECT COALESCE((SELECT COALESCE(json_type(rahmen, '$.datenschutz'), 'null') <> 'null' FROM website WHERE id = 1), 0) \
         OR EXISTS (SELECT 1 FROM texte WHERE ort = 'seite' AND slug = 'datenschutz' AND geloescht_am IS NULL)",
    )
    .fetch_one(&k.z.db)
    .await?;
    let (webspace, oben, annahme) = crate::schaufenster::briefkasten::fuer_formular(&k.z).await?;
    // Die Seiten, auf denen das Formular steht.
    let seiten: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT s.id, s.titel, CASE WHEN s.startseite THEN '/' ELSE '/' || s.slug END FROM texte s \
         WHERE s.ort = 'seite' AND s.geloescht_am IS NULL \
         AND EXISTS (SELECT 1 FROM json_each(s.bloecke) b WHERE json_extract(b.value, '$.art') = 'kontaktformular') \
         ORDER BY s.titel COLLATE natuerlich",
    )
    .fetch_all(&k.z.db)
    .await?;
    Ok(json!({
        "empfaenger": empfaenger,
        "grenzen": { "email": EMAIL_MAX },
        "seiten": seiten.iter().map(|(id, titel, slug)| json!({ "id": id, "titel": titel, "slug": slug })).collect::<Vec<_>>(),
        "status": {
            // Ein Webspace ist eingerichtet, der Briefkasten liegt dort, die Probe ist gelungen.
            "webspace": webspace,
            "bereit": oben,
            "annahme": annahme,
            "datenschutzSeite": datenschutz_da,
        },
    }))
}

fn feldfehler(text: impl Into<String>, feld: &str) -> Fehler { Fehler::ungueltig(text).mit_details(json!({ "feld": feld })) }

/// Eine E-Mail-Adresse in einfacher Form (`name@example.org`): ohne Leerraum, Steuerzeichen und
/// Zeichen, die in Kopfzeilen stören, mit einem Rechnernamen aus mindestens zwei Teilen.
pub(super) fn email(roh: &str) -> Option<String> {
    let a = roh.trim();
    if a.chars().count() > EMAIL_MAX || a.chars().any(|c| c.is_whitespace() || c.is_control() || "<>\"'(),;:\\[]".contains(c)) { return None; }
    let (lokal, rechner) = a.rsplit_once('@')?;
    if lokal.is_empty() || lokal.len() > 64 || lokal.contains('@') { return None; }
    let teile: Vec<&str> = rechner.split('.').collect();
    let teil_ok = |t: &&str| !t.is_empty() && !t.starts_with('-') && !t.ends_with('-') && t.chars().all(|c| c.is_alphanumeric() || c == '-');
    (teile.len() >= 2 && teile.iter().all(teil_ok)).then(|| a.to_string())
}

/// `website_kontaktformular_setzen {empfaenger}`: Die Adresse für die Benachrichtigung wirkt
/// sofort; leer heißt keine Benachrichtigung.
async fn setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let roh: String = arg(a, "empfaenger")?;
    let neu = if roh.trim().is_empty() {
        String::new()
    } else {
        email(&roh).ok_or_else(|| feldfehler("Bitte gib eine gültige E-Mail-Adresse an, z. B. redaktion@example.org.", "empfaenger"))?
    };
    let mut tx = crate::db::schreiben(&k.z.db).await?;
    let vorher: String = sqlx::query_scalar("SELECT empfaenger FROM kontaktformular WHERE id = 1").fetch_one(&mut *tx).await?;
    if neu != vorher {
        sqlx::query("UPDATE kontaktformular SET empfaenger = $1, geaendert = (SELECT jetzt FROM uhr) WHERE id = 1").bind(&neu).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    // Die Adresse steht in briefkasten.php; mit Webspace geht sie gleich hinaus.
    if neu != vorher { crate::schaufenster::nachziehen(&k.z).await; }
    lesen(k).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_adressen() {
        assert_eq!(email(" alex@example.org ").as_deref(), Some("alex@example.org"));
        assert_eq!(email("alex.beispiel+web@mail.example.org").as_deref(), Some("alex.beispiel+web@mail.example.org"));
        for falsch in ["", "alex", "alex@", "@example.org", "alex@localhost", "alex beispiel@example.org", "a@b@example.org", "alex@-example.org", "alex@example..org", "\"Alex\" <alex@example.org>", "alex@example.org\r\nBcc: x@example.org"] {
            assert_eq!(email(falsch), None, "{falsch:?}");
        }
    }
}
