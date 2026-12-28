//! Die öffentliche Fassung (Register „Website-Beiträge“).
//!
//! Positive Projektion aus dem Stand der **aktuellen Veröffentlichung** der Website
//! (`veroeffentlichungen.inhalt`), nie aus der Textakte: Was dort nicht steht (Arbeitsstand,
//! spätere Revisionen, interne Dateinamen), kann diese Sicht nicht liefern (R-03…R-05, T-08). Ein
//! zurückgezogener Text verschwindet mit der nächsten Veröffentlichung, wie auf der Website
//! (T-10). Bilder erscheinen als öffentliche Kopien (`/api/website/kopie/<sha256>`,
//! `website::kopien`), Medienkennungen der Bibliothek nie. `adresse` ist die Seite des Texts auf
//! der erzeugten Website (für die Vorschau), in jeder Fassung dieselbe: Die statische Website hat
//! nur die Hauptsprache (E3). Ein passwortgeschützter Beitrag erscheint hier mit Inhalt und Bildern, sein
//! Passwort und dessen Hash nie; `websiteSchutz` sagt nur, dass es ihn gibt.
//!
//! Geplante Beiträge (`website::geplant`): Die Sicht folgt dem Plan wie der Bau. Ein Text, der
//! noch erscheinen soll, steht mit `erscheintAm` darin (für die Werkstatt, auf der Website fehlt
//! er noch); einer, der zurückgezogen oder vorher gelöscht wurde, fehlt; ein erschienener trägt
//! seinen Zeitpunkt als Datum.

use super::VeroeffentlichterText;
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use crate::website::geplant;
use crate::website::stand::{Medium, Stand};
use crate::zeit::Zeitpunkt;
use serde_json::{json, Map, Value};
use uuid::Uuid;

use super::bloecke::MEDIENSCHLUESSEL;

pub fn fehlt() -> Fehler { Fehler::nicht_gefunden("Diesen Text gibt es auf der Website nicht (mehr).") }

/// Ein Bild als öffentliche Kopie (nur, wenn die Veröffentlichung es öffentlich enthält oder es
/// nur mit Zugang zu genau diesem Beitrag `text` gibt).
fn bild(stand: &Stand, id: Uuid, text: Uuid) -> Value {
    match stand.medien.get(&id).filter(|m: &&Medium| m.nur_geschuetzt.is_empty() || m.nur_geschuetzt.contains(&text)) {
        Some(m) => {
            let mut o = json!({ "adresse": crate::website::kopie_adresse(&m.sha256), "alt": m.alt });
            if let (Some(b), Some(h)) = (m.breite, m.hoehe) {
                o["breite"] = json!(b);
                o["hoehe"] = json!(h);
            }
            o
        }
        None => json!({ "platzhalter": true }),
    }
}

/// Blockdaten ohne Medienkennungen: jedes Bild als `oeffentlich: {adresse, alt, breite?, hoehe?}`
/// (oder Platzhalter), Galerien und Karten je Eintrag ebenso.
fn daten_projizieren(stand: &Stand, d: &Map<String, Value>, text: Uuid) -> Map<String, Value> {
    let mut aus = d.clone();
    let einzeln = MEDIENSCHLUESSEL.iter().find_map(|k| d.get(*k).and_then(Value::as_str).and_then(|s| Uuid::parse_str(s.trim()).ok()));
    for k in MEDIENSCHLUESSEL {
        aus.remove(k);
    }
    if let Some(m) = einzeln {
        aus.insert("oeffentlich".into(), bild(stand, m, text));
    }
    for (schluessel, liste) in ["bilder", "eintraege"].into_iter().filter_map(|k| match d.get(k) { Some(Value::Array(l)) => Some((k, l)), _ => None }) {
        let neu: Vec<Value> = liste
            .iter()
            .map(|e| match e.as_object() {
                Some(o) => {
                    let mut x = o.clone();
                    let m = MEDIENSCHLUESSEL.iter().find_map(|k| o.get(*k).and_then(Value::as_str).and_then(|s| Uuid::parse_str(s.trim()).ok()));
                    for k in MEDIENSCHLUESSEL {
                        x.remove(k);
                    }
                    if let Some(m) = m {
                        x.insert("oeffentlich".into(), bild(stand, m, text));
                    }
                    Value::Object(x)
                }
                None => Value::Null,
            })
            .collect();
        aus.insert(schluessel.into(), Value::Array(neu));
    }
    aus
}

fn bloecke_projizieren(stand: &Stand, bloecke: &Value, text: Uuid) -> Value {
    let Some(liste) = bloecke.as_array() else { return json!([]) };
    Value::Array(
        liste
            .iter()
            .map(|b| {
                let mut o = Map::new();
                for k in ["id", "art", "text"] {
                    if let Some(v) = b.get(k) {
                        o.insert(k.into(), v.clone());
                    }
                }
                if let Some(Value::Object(d)) = b.get("daten") {
                    o.insert("daten".into(), Value::Object(daten_projizieren(stand, d, text)));
                }
                Value::Object(o)
            })
            .collect(),
    )
}

fn adresse(t: &VeroeffentlichterText) -> String { format!("/beitraege/{}/", t.slug) }

/// Ein Eintrag des Registers „Website-Beiträge“ (`sprache`: die der Website).
fn kopf(t: &VeroeffentlichterText, sprache: &str) -> Value {
    json!({
        "id": t.id,
        "art": "website_beitrag",
        "titel": t.titel,
        "beschreibung": t.beschreibung,
        "slug": t.slug,
        "adresse": adresse(t),
        "veroeffentlichtAm": t.veroeffentlicht_am,
        "kategorien": t.kategorien,
        "sprache": sprache,
        "revision": t.revision,
        // Wie im Textkopf: nur, dass es einen Schutz gibt, und die Option.
        "websiteSchutz": t.schutz.as_ref().map(|s| json!({ "kurzZeigen": s.kurz_zeigen })),
    })
}

/// `texte_liste {bereich: "website"}` → `[Website-Beitrag]`, neueste zuerst, aus der aktuellen
/// Veröffentlichung (leer, solange es keine gibt).
pub async fn liste(z: &Status) -> Ergebnis<Value> {
    let Some((nummer, erstellt, stand)) = crate::website::letzter_stand(z).await? else { return Ok(json!([])) };
    let haupt = stand.website.sprache.clone();
    let plan = geplant::plan(z, &stand, erstellt, Zeitpunkt::jetzt()).await?;
    let sicht = geplant::anwenden(&stand, &plan);
    // Was noch erscheint, zuerst (es liegt in der Zukunft), dann wie auf der Website.
    let mut wartend: Vec<(&VeroeffentlichterText, Zeitpunkt)> = stand.texte.iter().filter_map(|t| plan.wartend.get(&t.id).map(|am| (t, *am))).collect();
    wartend.sort_by_key(|(_, am)| std::cmp::Reverse(*am));
    let veroeffentlichung = json!({ "nummer": nummer, "zeit": erstellt });
    let mut aus: Vec<Value> = wartend
        .into_iter()
        .map(|(t, am)| {
            let mut v = kopf(t, &haupt);
            v["veroeffentlichtAm"] = json!(am);
            v["erscheintAm"] = json!(am);
            v["veroeffentlichung"] = veroeffentlichung.clone();
            v
        })
        .collect();
    aus.extend(sicht.texte_neueste_zuerst().into_iter().map(|t| {
        let mut v = kopf(t, &haupt);
        v["veroeffentlichung"] = veroeffentlichung.clone();
        v
    }));
    Ok(Value::Array(aus))
}

/// `text_oeffentliche_fassung_lesen {id}` → der Beitrag, wie die Website ihn zeigt (Kopf, Blöcke
/// mit öffentlichen Bildern, Angaben). 404, wenn die aktuelle Veröffentlichung ihn nicht enthält.
pub async fn lesen(z: &Status, id: Uuid) -> Ergebnis<Value> {
    let (nummer, erstellt, stand) = crate::website::letzter_stand(z).await?.ok_or_else(fehlt)?;
    let plan = geplant::plan(z, &stand, erstellt, Zeitpunkt::jetzt()).await?;
    let wartend = plan.wartend.get(&id).copied();
    if plan.verborgen.contains(&id) && wartend.is_none() { return Err(fehlt()); }
    // Ein wartender Text fehlt in der Sicht des Plans; er steht unverändert im Stand.
    let sicht = geplant::anwenden(&stand, &plan);
    let stand: &Stand = if wartend.is_some() { &stand } else { &sicht };
    let t = stand.texte.iter().find(|t| t.id == id).ok_or_else(fehlt)?;
    let haupt = stand.website.sprache.clone();
    let mut v = kopf(t, &haupt);
    v["veroeffentlichung"] = json!({ "nummer": nummer, "zeit": erstellt });
    if let Some(am) = wartend {
        v["veroeffentlichtAm"] = json!(am);
        v["erscheintAm"] = json!(am);
    }
    v["bloecke"] = bloecke_projizieren(stand, &t.bloecke, t.id);
    v["angaben"] = json!(t.angaben);
    Ok(v)
}
