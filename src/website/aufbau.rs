//! Kopfmenü und Kopf und Fuß zusammen (ab 0.1.7, ab Etappe 4b vereinfacht): aus dem Entwurf
//! laden, für die Bearbeitung beschreiben und für eine Veröffentlichung auf das beschränken, was
//! der Stand enthält (`projizieren`). Die Einzelheiten stehen in `menue` und `rahmen`.

use super::darstellung::suche::woerter as suche_woerter;
use super::menue::{self, Menue, SUCHE};
use super::rahmen;
use super::stand::{Aufbau, Rahmen, Seite, Stand};
use crate::befehle::Kontext;
use crate::fehler::Ergebnis;
use serde_json::{json, Value};
use sqlx::SqliteConnection;
use std::collections::BTreeSet;
use uuid::Uuid;

/// Eine Seite des Entwurfs, wie Menü und Pflichtangaben sie brauchen.
#[derive(sqlx::FromRow)]
pub struct SeiteKurz {
    pub id: Uuid,
    pub titel: String,
    pub startseite: bool,
    pub veroeffentlicht: bool,
    pub geschuetzt: bool,
    /// Eine Rechtsseite, in der noch der Platzhalter steht (`angaben::platzhalter`).
    pub platzhalter: bool,
}

/// Die Seiten des Entwurfs in der Reihenfolge von `website::seiten_laden` (Startseite zuerst).
pub async fn seiten(c: &mut SqliteConnection) -> Ergebnis<Vec<SeiteKurz>> {
    Ok(sqlx::query_as(
        "SELECT id, titel, startseite, veroeffentlicht, website_schutz IS NOT NULL AS geschuetzt, \
         EXISTS (SELECT 1 FROM json_each(texte.bloecke) b WHERE json_extract(b.value, '$.text') IN (SELECT value FROM json_each($1))) AS platzhalter FROM texte \
         WHERE ort = 'seite' AND geloescht_am IS NULL ORDER BY startseite DESC, erstellt, rowid",
    )
    .bind(crate::db::liste(&super::angaben::platzhalter()))
    .fetch_all(&mut *c)
    .await?)
}

/// Seiten, die nie im Menü stehen: die Startseite, Impressum, Datenschutzerklärung und Nutzungsbedingungen.
fn ohne(r: &Rahmen, start: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    start.chain([&r.impressum, &r.datenschutz, &r.nutzungsbedingungen].into_iter().filter_map(|x| x.as_ref().and_then(|x| x.seite))).collect()
}

/// Was eine Veröffentlichung mit den Seiten `seiten` von Menü und Kopf und Fuß enthält.
pub async fn projizieren(c: &mut SqliteConnection, seiten: &[Seite]) -> Ergebnis<Aufbau> {
    let m = menue::laden(c).await?;
    let r = rahmen::laden(c).await?;
    let ok = |id: Uuid| seiten.iter().any(|s| s.id == id && !s.schutz.aktiv);
    let ids: Vec<Uuid> = seiten.iter().map(|s| s.id).collect();
    let kopfmenue = m
        .eintraege(&ids, &ohne(&r, seiten.iter().filter(|s| s.ist_start()).map(|s| s.id)))
        .into_iter()
        .filter(|(id, an)| *an && (id == SUCHE || Uuid::parse_str(id).is_ok_and(ok)))
        .map(|(id, _)| id)
        .collect();
    let logo_da: BTreeSet<String> = match &r.logo {
        Some(l) => sqlx::query_scalar::<_, String>("SELECT sha256 FROM website_logos WHERE sha256 = $1").bind(&l.sha256).fetch_all(&mut *c).await?.into_iter().collect(),
        None => BTreeSet::new(),
    };
    let angaben = super::angaben::laden(c).await?;
    Ok(Aufbau { kopfmenue, rahmen: rahmen::projizieren(&r, &ok, &|sha| logo_da.contains(sha), &angaben) })
}

/// Das Menü des Entwurfs für die Oberfläche: `[{id, titel, zeigen, zustand}]`, `zustand` `ok`,
/// `unveroeffentlicht` oder `geschuetzt` (beides erscheint nicht).
pub fn menue_fuer_oberflaeche(m: &Menue, r: &Rahmen, seiten: &[SeiteKurz], sprache: &str) -> Value {
    let ids: Vec<Uuid> = seiten.iter().map(|s| s.id).collect();
    let liste: Vec<Value> = m
        .eintraege(&ids, &ohne(r, seiten.iter().filter(|s| s.startseite).map(|s| s.id)))
        .into_iter()
        .map(|(id, zeigen)| {
            let (titel, zustand) = match seiten.iter().find(|s| s.id.to_string() == id) {
                Some(s) => (s.titel.clone(), if s.geschuetzt { "geschuetzt" } else if s.veroeffentlicht { "ok" } else { "unveroeffentlicht" }),
                None => (suche_woerter(sprache).titel.to_string(), "ok"),
            };
            json!({ "id": id, "titel": titel, "zeigen": zeigen, "zustand": zustand })
        })
        .collect();
    Value::Array(liste)
}

/// Der Entwurf in der Form der Oberfläche (`website_lesen`): `{menue, rahmen, pflicht}`.
pub async fn oberflaeche(c: &mut SqliteConnection) -> Ergebnis<Value> {
    let m = menue::laden(c).await?;
    let r = rahmen::laden(c).await?;
    let s = seiten(c).await?;
    let sprache: String = sqlx::query_scalar("SELECT sprache FROM website WHERE id = 1").fetch_one(&mut *c).await?;
    Ok(json!({ "menue": menue_fuer_oberflaeche(&m, &r, &s, &sprache), "rahmen": rahmen::fuer_oberflaeche(&r, &s), "pflicht": rahmen::pflicht(&r, &s) }))
}

/// Wie [`oberflaeche`], als Antwort der Befehle, die Menü oder Kopf und Fuß ändern.
pub async fn oberflaeche_laden(k: &Kontext) -> Ergebnis<Value> {
    let mut c = k.z.db.acquire().await?;
    oberflaeche(&mut c).await
}

/// Die Pflichtangaben des Entwurfs für Veröffentlichen (`rahmen::pflicht`).
pub async fn pflicht(c: &mut SqliteConnection) -> Ergebnis<Vec<Value>> {
    let r = rahmen::laden(c).await?;
    Ok(rahmen::pflicht(&r, &seiten(c).await?))
}

/// Ein veröffentlichter Stand in derselben Form (Prüfung der veröffentlichten Fassung).
pub fn oberflaeche_stand(st: &Stand) -> Value {
    let titel = |id: &str| if id == SUCHE { suche_woerter(&st.website.sprache).titel.to_string() } else { st.seiten.iter().find(|s| s.id.to_string() == id).map(|s| s.titel.clone()).unwrap_or_default() };
    let menue: Vec<Value> = st.kopfmenue.iter().map(|id| json!({ "id": id, "titel": titel(id), "zeigen": true, "zustand": "ok" })).collect();
    json!({ "menue": menue, "rahmen": rahmen::aus_stand(st), "pflicht": [] })
}
