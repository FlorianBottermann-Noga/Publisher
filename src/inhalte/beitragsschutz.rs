//! Passwortschutz eines Beitrags auf der Website (docs/TEXTE.md, ab 1.0.0 verschlüsselt: E12,
//! `statik::verschluesselung`).
//!
//! `text_website_schutz_setzen {id, passwort?, entfernen?, kurzZeigen?}`:
//! - mit `passwort` setzt oder ändert der Befehl das Passwort (12 bis 1024 Zeichen); `kurzZeigen`
//!   gilt dann mit, sonst bleibt die Option, wie sie war (neu: aus);
//! - mit `entfernen: true` nimmt er den Schutz weg (die Option mit);
//! - nur mit `kurzZeigen` ändert er die Option eines schon geschützten Texts.
//!
//! Einen Text, den es nicht gibt, beantwortet der Befehl mit 404.
//!
//! Aus dem Passwort entsteht ein Schlüssel (Salz und `K` aus PBKDF2), der im Schlüsselbund liegt;
//! die Datenbank sagt nur `website_schutz = 'schluessel'`. Das Passwort steht nirgends, in keiner
//! Antwort, keinem Verlauf und keinem Protokoll; der Textkopf nennt nur, dass es einen Schutz gibt
//! (`websiteSchutz`). Ob ein Beitrag geschützt ist, wirkt wie alles andere erst mit der nächsten
//! Veröffentlichung (`VeroeffentlichterText::schutz`); ein neues Passwort dagegen mit dem nächsten
//! Bau, den der Befehl gleich anstößt: Die Website wird immer mit dem Schlüssel verschlüsselt, der
//! gerade im Schlüsselbund liegt. Jedes Setzen zieht ein neues Salz, auch für dasselbe Passwort.
//!
//! Schutz aus einer früheren Fassung (Argon2) lässt sich nicht umrechnen: `neu_setzen`, bis ein
//! neues Passwort gesetzt ist; bis dahin verweigert das Veröffentlichen den Beitrag.
//!
//! Ein Text muss dafür weder vorgemerkt noch online sein: So lässt sich ein Beitrag schützen,
//! bevor er zum ersten Mal erscheint, und er ist nie ungeschützt öffentlich.

use super::verlauf::{self, Art};
use crate::fehler::{Ergebnis, Fehler};
use crate::statik::verschluesselung;
use crate::web::Status;
use serde_json::{json, Value};
use uuid::Uuid;

/// Was der Befehl tun soll (aus den Argumenten).
#[derive(Debug, Default)]
pub struct Auftrag {
    pub passwort: Option<String>,
    pub entfernen: bool,
    pub kurz_zeigen: Option<bool>,
}


/// Gibt es den Text (sonst 404)?
async fn pruefen(c: &mut sqlx::SqliteConnection, id: Uuid) -> Ergebnis<()> {
    let da: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1 AND geloescht_am IS NULL)").bind(id).fetch_one(&mut *c).await?;
    if da { Ok(()) } else { Err(super::texte::nicht_gefunden()) }
}

/// Setzt, ändert oder entfernt den Schutz und liefert den Textkopf (mit `websiteSchutz`).
pub async fn setzen(z: &Status, id: Uuid, a: Auftrag) -> Ergebnis<Value> {
    let neues_passwort = a.passwort.is_some();
    let k = setzen_ohne_bau(z, id, a).await?;
    // Ein neues Passwort gilt mit dem nächsten Bau; ein entfernter Schutz erst mit der nächsten
    // Veröffentlichung, sein Schlüssel bleibt so lange (`statik::schluessel_aufraeumen`).
    if neues_passwort { crate::schaufenster::nachziehen(z).await; }
    crate::statik::schluessel_aufraeumen(z).await;
    Ok(k)
}

async fn setzen_ohne_bau(z: &Status, id: Uuid, a: Auftrag) -> Ergebnis<Value> {
    if a.entfernen && (a.passwort.is_some() || a.kurz_zeigen == Some(true)) {
        return Err(Fehler::ungueltig("Entweder ein neues Passwort oder den Schutz entfernen, nicht beides."));
    }
    if !a.entfernen && a.passwort.is_none() && a.kurz_zeigen.is_none() {
        return Err(Fehler::ungueltig("Bitte gib ein Passwort an.").mit_details(json!({ "feld": "passwort" })));
    }
    if let Some(p) = &a.passwort { verschluesselung::passwort_regel(p)?; }
    // Erst den Text, dann der Schlüssel (teuer), beides vor der Schreibsperre. Erst wenn er im
    // Schlüsselbund liegt, sagt die Datenbank „schluessel“.
    {
        let mut c = z.db.acquire().await?;
        pruefen(&mut c, id).await?;
    }
    if let Some(p) = &a.passwort { verschluesselung::setzen(z, id, p).await?; }
    let mut tx = crate::db::schreiben(&z.db).await?;
    let vorher: Option<(Option<String>, bool)> = sqlx::query_as("SELECT website_schutz, website_kurz_zeigen FROM texte WHERE id = $1 AND geloescht_am IS NULL").bind(id).fetch_optional(&mut *tx).await?;
    let (alt_schutz, alt_kurz) = vorher.ok_or_else(super::texte::nicht_gefunden)?;
    let war = alt_schutz.is_some();
    let (neu_schutz, neu_kurz, aktion) = if a.entfernen {
        (None, false, "entfernt")
    } else if a.passwort.is_some() {
        (Some("schluessel".to_string()), a.kurz_zeigen.unwrap_or(war && alt_kurz), if war { "geaendert" } else { "gesetzt" })
    } else {
        // Nur die Option: Ohne Schutz gibt es sie nicht.
        if !war { return Err(Fehler::ungueltig("Bitte gib zuerst ein Passwort an.").mit_details(json!({ "feld": "passwort" }))); }
        (alt_schutz.clone(), a.kurz_zeigen.unwrap_or(alt_kurz), "option")
    };
    let geaendert = aktion == "gesetzt" || aktion == "geaendert" || (aktion == "entfernt" && war) || (aktion == "option" && neu_kurz != alt_kurz);
    if geaendert {
        sqlx::query("UPDATE texte SET website_schutz = $2, website_kurz_zeigen = $3 WHERE id = $1").bind(id).bind(&neu_schutz).bind(neu_kurz).execute(&mut *tx).await?;
        // Verlauf ohne Passwort und ohne Schlüssel: nur was geschah und die Option.
        let daten = json!({ "aktion": aktion, "kurzZeigen": neu_kurz });
        verlauf::eintragen(&mut tx, &verlauf::Eintrag::neu(id, Art::WebsiteSchutz, None).daten(daten)).await?;
    }
    let k = super::texte::kopf_nach_aenderung(&mut tx, id).await?;
    tx.commit().await?;
    Ok(serde_json::to_value(k)?)
}

