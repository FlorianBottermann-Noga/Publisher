//! Das Kopfmenü der Website (ab Etappe 4b von docs/VEREINFACHUNG.md): Es entsteht aus den Seiten.
//!
//! Im Menü stehen alle Seiten außer der Startseite, dem Impressum und der Datenschutzerklärung
//! (Website › Angaben), dazu die Suche. Gespeichert wird nur, was davon abweicht: die Reihenfolge
//! (`reihenfolge`) und was ausgeblendet ist (`aus`), je als Kennung einer Seite oder [`SUCHE`].
//! Eine neue Seite steht von selbst hinter den anderen (vor der Suche, wenn diese zuletzt steht:
//! Sie bleibt am Ende), eine gelöschte fällt von selbst weg. In die
//! Veröffentlichung kommen nur Seiten, die sie ohne Passwort enthält (`projizieren`).
//!
//! Bis Etappe 4b gab es ein Kopf- und ein Fußmenü mit Punkten, Untermenüs und eigenen
//! Beschriftungen (`{kopf, fuss}`). [`laden`] hebt diese Form an ([`aus_alter_form`]): Seiten und
//! Suche der obersten Ebene des Kopfmenüs behalten ihre Reihenfolge, alle anderen Seiten und eine
//! fehlende Suche sind aus. Freie Adressen, Texte, Kategorien und das Fußmenü entfallen.

use crate::befehle::{arg_opt, Kontext};
use crate::db;
use crate::fehler::{Ergebnis, Fehler};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::SqliteConnection;
use uuid::Uuid;

/// Die Kennung der Suche im Menü.
pub const SUCHE: &str = "suche";
/// Höchstens so viele Kennungen je Liste.
const KENNUNGEN_MAX: usize = 1000;

/// Was am Kopfmenü vom Selbstverständlichen abweicht.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Menue {
    #[serde(default)]
    pub reihenfolge: Vec<String>,
    #[serde(default)]
    pub aus: Vec<String>,
}

impl Menue {
    /// Alle Einträge in ihrer Reihenfolge, je mit `zeigen`: die Seiten `seiten` (in ihrer
    /// Reihenfolge; ohne `ohne`) und die Suche. Was `reihenfolge` nennt, steht vorn, die übrigen
    /// dahinter; steht die Suche zuletzt, bleibt sie am Ende.
    pub fn eintraege(&self, seiten: &[Uuid], ohne: &[Uuid]) -> Vec<(String, bool)> {
        let mut rest: Vec<String> = seiten.iter().filter(|id| !ohne.contains(id)).map(Uuid::to_string).collect();
        rest.push(SUCHE.into());
        let mut aus = Vec::with_capacity(rest.len());
        for id in &self.reihenfolge {
            if let Some(i) = rest.iter().position(|x| x == id) { aus.push(rest.remove(i)); }
        }
        let wo = if aus.last().is_some_and(|x| x == SUCHE) { aus.len() - 1 } else { aus.len() };
        aus.splice(wo..wo, rest);
        aus.into_iter().map(|id| { let an = !self.aus.contains(&id); (id, an) }).collect()
    }
}

/// Die Form bis Etappe 4b (`{kopf: [Punkt], fuss: [Punkt]}`) als [`Menue`]: siehe Moduldoku.
/// `blog` ist die Blogseite (ein Punkt `blog` zeigte auf sie), `seiten` sind alle Seiten.
pub fn aus_alter_form(v: &Value, blog: Option<Uuid>, seiten: &[Uuid]) -> Menue {
    let kopf_leer = v.get("kopf").and_then(Value::as_array).is_none_or(Vec::is_empty);
    // Die Vorgabe einer Website ohne Seiten (`{kopf: [], fuss: []}`, Migration 0001) ist kein
    // Wunsch: Die Suche bleibt sichtbar.
    if seiten.is_empty() && kopf_leer { return Menue::default(); }
    let mut reihenfolge: Vec<String> = Vec::new();
    for p in v.get("kopf").and_then(Value::as_array).into_iter().flatten() {
        let id = match p.get("art").and_then(Value::as_str) {
            Some("seite") => p.get("ziel").and_then(Value::as_str).and_then(|s| Uuid::parse_str(s).ok()).map(|u| u.to_string()),
            Some("blog") => blog.map(|b| b.to_string()),
            Some("suche") => Some(SUCHE.to_string()),
            _ => None,
        };
        if let Some(id) = id.filter(|id| !reihenfolge.contains(id)) { reihenfolge.push(id); }
    }
    let aus = seiten.iter().map(Uuid::to_string).chain([SUCHE.to_string()]).filter(|id| !reihenfolge.contains(id)).collect();
    Menue { reihenfolge, aus }
}

/// Das Menü des Entwurfs; die Form bis Etappe 4b wird angehoben, ein von Hand verdorbener
/// Eintrag zählt als leer.
pub async fn laden(c: &mut SqliteConnection) -> Ergebnis<Menue> {
    let v: Value = sqlx::query_scalar("SELECT menues FROM website WHERE id = 1").fetch_one(&mut *c).await?;
    if v.get("kopf").is_some() || v.get("fuss").is_some() {
        let blog: Option<Uuid> = sqlx::query_scalar("SELECT blog_seite FROM website WHERE id = 1").fetch_one(&mut *c).await?;
        let seiten: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM texte WHERE ort = 'seite' AND geloescht_am IS NULL").fetch_all(&mut *c).await?;
        return Ok(aus_alter_form(&v, blog, &seiten));
    }
    Ok(serde_json::from_value(v).unwrap_or_else(|e| {
        tracing::error!("Das Menü der Website ist nicht lesbar: {e}");
        Menue::default()
    }))
}

/// Nach den Migrationen (`website::nach_der_migration`): Ein Menü in der Form bis Etappe 4b wird
/// angehoben gespeichert. So steht eine Seite, die danach entsteht, von selbst im Menü.
pub async fn alte_form_anheben(pool: &db::Pool) -> Ergebnis<()> {
    let mut tx = db::schreiben(pool).await?;
    let v: Option<Value> = sqlx::query_scalar("SELECT menues FROM website WHERE id = 1").fetch_optional(&mut *tx).await?;
    if !v.is_some_and(|v| v.get("kopf").is_some() || v.get("fuss").is_some()) { return Ok(()); }
    let m = laden(&mut tx).await?;
    sqlx::query("UPDATE website SET menues = $1 WHERE id = 1").bind(serde_json::to_value(&m)?).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

async fn speichern(c: &mut SqliteConnection, m: &Menue) -> Ergebnis<()> {
    sqlx::query("UPDATE website SET menues = $1, geaendert = (SELECT jetzt FROM uhr) WHERE id = 1").bind(serde_json::to_value(m)?).execute(&mut *c).await?;
    Ok(())
}

/// Eine Liste von Kennungen (Seite oder `suche`), ohne doppelte.
fn kennungen(a: &Value, feld: &str) -> Ergebnis<Vec<String>> {
    let roh: Vec<String> = arg_opt(a, feld)?.unwrap_or_default();
    if roh.len() > KENNUNGEN_MAX { return Err(Fehler::ungueltig("Das Menü hat zu viele Einträge.")); }
    let mut aus: Vec<String> = Vec::with_capacity(roh.len());
    for x in roh {
        let id = if x == SUCHE { x } else { Uuid::parse_str(&x).map_err(|_| Fehler::ungueltig("Ein Eintrag des Menüs ist weder eine Seite noch die Suche."))?.to_string() };
        if !aus.contains(&id) { aus.push(id); }
    }
    Ok(aus)
}

/// `website_menue_setzen {reihenfolge: [Kennung], aus: [Kennung]}` → Menü, Kopf und Fuß in der
/// Form der Oberfläche (`aufbau::oberflaeche`). Eine Kennung ist die einer Seite oder `suche`.
pub async fn setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    // Eine ältere Oberfläche (Kopf- und Fußmenü mit Punkten) setzte sonst stillschweigend die
    // Vorgabe zurück.
    if let Some(f) = a.as_object().into_iter().flat_map(|o| o.keys()).find(|f| !matches!(f.as_str(), "reihenfolge" | "aus")) {
        return Err(Fehler::ungueltig(format!("Das Menü kennt die Angabe „{f}“ nicht (nur reihenfolge und aus).")));
    }
    let neu = Menue { reihenfolge: kennungen(a, "reihenfolge")?, aus: kennungen(a, "aus")? };
    let mut tx = db::schreiben(&k.z.db).await?;
    if laden(&mut tx).await? != neu { speichern(&mut tx, &neu).await?; }
    tx.commit().await?;
    super::aufbau::oberflaeche_laden(k).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn neue_seiten_stehen_von_selbst_am_ende() {
        let (a, b, c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let m = Menue { reihenfolge: vec![SUCHE.into(), b.to_string()], aus: vec![a.to_string()] };
        let e = m.eintraege(&[a, b, c], &[]);
        assert_eq!(e, vec![(SUCHE.to_string(), true), (b.to_string(), true), (a.to_string(), false), (c.to_string(), true)]);
        // Startseite, Impressum und Datenschutzerklärung nie; eine gelöschte Seite fällt weg.
        assert_eq!(m.eintraege(&[b], &[b]), vec![(SUCHE.to_string(), true)]);
        assert_eq!(Menue::default().eintraege(&[a], &[]), vec![(a.to_string(), true), (SUCHE.to_string(), true)]);
        // Steht die Suche zuletzt, bleibt sie dort.
        let m = Menue { reihenfolge: vec![b.to_string(), SUCHE.into()], aus: vec![] };
        assert_eq!(m.eintraege(&[a, b, c], &[]), vec![(b.to_string(), true), (a.to_string(), true), (c.to_string(), true), (SUCHE.to_string(), true)]);
    }

    #[test]
    fn die_alte_form_wird_angehoben() {
        let (blog, a, b) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let alt = json!({
            "kopf": [{ "id": "1", "art": "seite", "ziel": a, "kinder": [{ "id": "2", "art": "seite", "ziel": b }] }, { "id": "3", "art": "blog" }, { "id": "4", "art": "url", "url": "https://x.example" }],
            "fuss": [{ "id": "5", "art": "suche" }],
        });
        let m = aus_alter_form(&alt, Some(blog), &[blog, a, b]);
        assert_eq!(m.reihenfolge, vec![a.to_string(), blog.to_string()]);
        assert_eq!(m.aus, vec![b.to_string(), SUCHE.to_string()], "Unterpunkte und das Fußmenü fallen weg");
        assert_eq!(aus_alter_form(&json!({ "kopf": [], "fuss": [] }), None, &[]), Menue::default(), "die Vorgabe ohne Seiten");
    }
}
