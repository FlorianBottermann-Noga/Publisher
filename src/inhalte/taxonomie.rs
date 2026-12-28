//! Die Kategorien der Texte, gemeinsam für die ganze Installation (ab Etappe 7 die einzige
//! Einordnung; Schlagworte und Farben entfallen, docs/VEREINFACHUNG.md 4.10).
//!
//! Eine Kategorie hat Kennung und Namen; die Namen sind ohne Rücksicht auf Groß- und
//! Kleinschreibung eindeutig. Texte verweisen nur auf Kennungen, ein Umbenennen ändert deshalb
//! keinen Text. Ein Löschen nimmt die Kategorie aus allen Texten (`texte::begriff_entfernen`).

use super::texte;
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use serde::Serialize;
use serde_json::json;
use sqlx::SqliteConnection;
use uuid::Uuid;

pub const MAX_NAME: usize = 80;
/// Höchstens so viele Kategorien je Text.
pub const MAX_JE_TEXT: usize = 100;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Begriff {
    pub id: Uuid,
    pub name: String,
    /// Wie viele Texte sie tragen (so viele ändert ein Löschen).
    pub anzahl: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Taxonomie {
    pub kategorien: Vec<Begriff>,
}

pub fn fehlt() -> Fehler {
    Fehler::nicht_gefunden("Diese Kategorie gibt es nicht (mehr).")
}

/// Der Name in seiner gespeicherten Form: NFC, ohne unsichtbare und richtungsändernde Zeichen,
/// Leerraum zu einem Leerzeichen zusammengezogen (`eingabe::name_bereinigen`).
fn name_normal(name: &str) -> String {
    super::eingabe::name_bereinigen(name)
}

/// Der Vergleichsschlüssel eines Namens (NFKC, klein, „ß“ wie „ss“).
fn schluessel(name: &str) -> String {
    super::eingabe::vergleichsschluessel(name)
}

/// Sortierschlüssel nach DIN 5007 (Umlaute wie ihr Grundbuchstabe), unabhängig von der
/// Sortierfolge der Datenbank.
fn sortierschluessel(name: &str) -> String {
    name.to_lowercase().chars().map(|c| match c { 'ä' => 'a', 'ö' => 'o', 'ü' => 'u', c => c }).collect::<String>().replace('ß', "ss")
}

async fn name_pruefen(c: &mut SqliteConnection, name: &str, ausser: Option<Uuid>) -> Ergebnis<(String, String)> {
    let name = name_normal(name);
    if name.is_empty() {
        return Err(Fehler::ungueltig("Eine Kategorie braucht einen Namen."));
    }
    if name.chars().count() > MAX_NAME {
        return Err(Fehler::zu_gross(format!("Der Name ist länger als {MAX_NAME} Zeichen.")));
    }
    let s = schluessel(&name);
    // Verglichen wird in der Vergleichsform und in der Adresse auf der Website
    // (`/kategorie/<slug>`), die zwei Kategorien sonst teilen würden.
    let adresse = crate::website::stand::slug_aus(&name);
    let alle: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM begriffe").fetch_all(&mut *c).await?;
    let gleich = alle.iter().find(|(id, n)| Some(*id) != ausser && (schluessel(n) == s || (!adresse.is_empty() && crate::website::stand::slug_aus(n) == adresse)));
    if let Some((_, n)) = gleich {
        return Err(Fehler::ungueltig(format!("Eine Kategorie mit dem Namen „{n}“ gibt es schon (gleiche Schreibweise oder gleiche Adresse auf der Website).")));
    }
    Ok((name, s))
}

async fn alle(c: &mut SqliteConnection) -> Ergebnis<Vec<Begriff>> {
    let zeilen: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "SELECT b.id, b.name, (SELECT count(*) FROM text_begriffe z JOIN texte t ON t.id = z.text_id WHERE z.begriff_id = b.id AND t.geloescht_am IS NULL) \
         FROM begriffe b",
    )
    .fetch_all(&mut *c)
    .await?;
    let mut v: Vec<Begriff> = zeilen.into_iter().map(|(id, name, anzahl)| Begriff { id, name, anzahl }).collect();
    v.sort_by_cached_key(|b| (sortierschluessel(&b.name), b.name.clone()));
    Ok(v)
}

pub async fn liste(z: &Status) -> Ergebnis<Taxonomie> {
    let mut c = z.db.acquire().await?;
    Ok(Taxonomie { kategorien: alle(&mut c).await? })
}

async fn lesen(c: &mut SqliteConnection, id: Uuid) -> Ergebnis<Begriff> {
    alle(c).await?.into_iter().find(|b| b.id == id).ok_or_else(fehlt)
}

async fn da(c: &mut SqliteConnection, id: Uuid) -> Ergebnis<bool> {
    Ok(sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM begriffe WHERE id = $1)").bind(id).fetch_one(&mut *c).await?)
}

pub async fn anlegen(z: &Status, name: &str) -> Ergebnis<Begriff> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let (name, s) = name_pruefen(&mut tx, name, None).await?;
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO begriffe (id, name, schluessel) VALUES ($1, $2, $3)").bind(id).bind(&name).bind(&s).execute(&mut *tx).await?;
    let b = lesen(&mut tx, id).await?;
    tx.commit().await?;
    Ok(b)
}

pub async fn umbenennen(z: &Status, id: Uuid, name: &str) -> Ergebnis<Begriff> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    if !da(&mut tx, id).await? {
        return Err(fehlt());
    }
    let (name, s) = name_pruefen(&mut tx, name, Some(id)).await?;
    sqlx::query("UPDATE begriffe SET name = $2, schluessel = $3 WHERE id = $1").bind(id).bind(&name).bind(&s).execute(&mut *tx).await?;
    let b = lesen(&mut tx, id).await?;
    tx.commit().await?;
    Ok(b)
}

/// Löscht die Kategorie und nimmt sie aus allen Texten; liefert, wie viele Texte sich änderten.
pub async fn loeschen(z: &Status, id: Uuid) -> Ergebnis<i64> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    if !da(&mut tx, id).await? {
        return Err(fehlt());
    }
    let n = texte::begriff_entfernen(&mut tx, id).await?;
    sqlx::query("DELETE FROM begriffe WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(n)
}

/// Führt die Kategorie `id` mit `ziel` zusammen (Alle Texte › Kategorie › Kategorien verwalten): Jeder Text mit
/// `id` trägt danach `ziel` (an derselben Stelle, ohne Doppel), auch Texte im Papierkorb; dann
/// wird `id` gelöscht. Der Name von `ziel` bleibt. Liefert die Zahl der Texte, die eine neue
/// Revision bekamen, und die Zielkategorie mit ihrer neuen Anzahl.
pub async fn zusammenfuehren(z: &Status, id: Uuid, ziel: Uuid) -> Ergebnis<(i64, Begriff)> {
    if id == ziel {
        return Err(Fehler::ungueltig("Wähle eine andere Kategorie, mit der zusammengeführt wird.").mit_details(json!({ "feld": "ziel" })));
    }
    let mut tx = crate::db::schreiben(&z.db).await?;
    if !da(&mut tx, id).await? {
        return Err(fehlt());
    }
    if !da(&mut tx, ziel).await? {
        return Err(fehlt().mit_details(json!({ "feld": "ziel" })));
    }
    let n = texte::begriff_ersetzen(&mut tx, id, ziel).await?;
    // Was jetzt noch auf `id` zeigt, liegt im Papierkorb: umhängen, wo `ziel` fehlt; der Rest
    // verschwindet mit der Kategorie.
    sqlx::query("UPDATE text_begriffe SET begriff_id = $2 WHERE begriff_id = $1 AND NOT EXISTS (SELECT 1 FROM text_begriffe y WHERE y.text_id = text_begriffe.text_id AND y.begriff_id = $2)")
        .bind(id)
        .bind(ziel)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM begriffe WHERE id = $1").bind(id).execute(&mut *tx).await?;
    let b = lesen(&mut tx, ziel).await?;
    tx.commit().await?;
    Ok((n, b))
}

/// Prüft die Kennungen, die ein Text tragen soll: Jede muss es als Kategorie geben. Doppelte
/// fallen weg, die Reihenfolge bleibt. In einer schreibenden Transaktion gerufen, kann kein
/// gleichzeitiges Löschen dazwischenkommen.
pub async fn pruefen(c: &mut SqliteConnection, roh: &[String]) -> Ergebnis<Vec<Uuid>> {
    let mut ids: Vec<Uuid> = Vec::new();
    for r in roh {
        let r = r.trim();
        let id = Uuid::parse_str(r).map_err(|_| unbekannt(r))?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    if ids.len() > MAX_JE_TEXT {
        return Err(Fehler::zu_gross(format!("Ein Text trägt höchstens {MAX_JE_TEXT} Kategorien.")));
    }
    let da = vorhandene(c, &ids).await?;
    if let Some(fehlt) = ids.iter().find(|i| !da.contains(i)) {
        return Err(unbekannt(&fehlt.to_string()));
    }
    Ok(ids)
}

fn unbekannt(id: &str) -> Fehler {
    let kurz: String = id.chars().take(64).collect();
    Fehler::ungueltig(format!("Die Kategorie „{kurz}“ gibt es nicht."))
}

/// Nur die Kennungen, die es noch gibt (für frühere Versionen), ohne Doppel.
pub async fn vorhandene(c: &mut SqliteConnection, ids: &[Uuid]) -> Ergebnis<Vec<Uuid>> {
    let da: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM begriffe WHERE id IN (SELECT unhex(value) FROM json_each($1))").bind(crate::db::kennungen(ids)).fetch_all(&mut *c).await?;
    let mut aus = Vec::new();
    for id in ids {
        if da.contains(id) && !aus.contains(id) {
            aus.push(*id);
        }
    }
    Ok(aus)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_und_sortierung() {
        assert_eq!(name_normal("  Recht   und  Alltag "), "Recht und Alltag");
        assert_eq!(schluessel("RECHT  und Alltag"), "recht und alltag");
        let mut v = vec!["Zeit", "Ärger", "Apfel", "Ost"];
        v.sort_by_key(|n| sortierschluessel(n));
        assert_eq!(v, vec!["Apfel", "Ärger", "Ost", "Zeit"]);
    }
}
