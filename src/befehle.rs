//! Der eine Weg für Fachbefehle: `POST /api/befehl {name, argumente}`.
//!
//! Jeder Befehl steht im Verzeichnis seines Bereichs (`BEFEHLE` in `inhalte`, `medien`,
//! `website`, `betrieb`, `protokoll`, `schaufenster`). Die Werkstatt ist ein Einzelplatz ohne
//! Konten und ohne Stufen (docs/UMBAU.md, E4): Wer das Programm bedient, darf alles. Das
//! Verzeichnis sagt deshalb nur noch, ob ein Befehl etwas ändert; jeder ändernde Befehl steht
//! danach im Protokoll (nur mit der Kennung seines Objekts, nie mit Argumenten wie einem
//! Passwort). Ein Name, der in keinem Verzeichnis steht, wird nie ausgeführt. Die Liste steht in
//! docs/BEFEHLE.md.

use crate::fehler::{Ergebnis, Fehler};
use crate::zustand::Zustand;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

// ------------------------------------------------------------ Verzeichnis

#[derive(Clone, Copy, Debug)]
pub struct Vertrag {
    pub name: &'static str,
    /// Ändert etwas (steht danach im Protokoll).
    pub schreibend: bool,
}

pub const fn lesen(name: &'static str) -> Vertrag { Vertrag { name, schreibend: false } }
pub const fn schreiben(name: &'static str) -> Vertrag { Vertrag { name, schreibend: true } }

/// Alle Verträge aller Bereiche.
pub fn vertraege() -> impl Iterator<Item = &'static Vertrag> {
    crate::inhalte::BEFEHLE
        .iter()
        .chain(crate::medien::BEFEHLE.iter())
        .chain(crate::website::BEFEHLE.iter())
        .chain(crate::betrieb::BEFEHLE.iter())
        .chain(crate::protokoll::BEFEHLE.iter())
        .chain(crate::schaufenster::BEFEHLE.iter())
}

pub fn vertrag(name: &str) -> Option<&'static Vertrag> { vertraege().find(|v| v.name == name) }

// ------------------------------------------------------------ Aufruf

/// Was ein Befehl über seinen Aufruf weiß.
pub struct Kontext {
    pub z: Arc<Zustand>,
    /// Kennung dieser Anfrage für das Protokoll (`X-Publisher-Anfrage` der Oberfläche oder neu).
    pub anfrage_id: String,
}

impl Kontext {
    pub fn neu(z: Arc<Zustand>, anfrage_id: Option<&str>) -> Kontext {
        Kontext { z, anfrage_id: anfrage_kennung(anfrage_id) }
    }
}

/// Die Kennung einer Anfrage für das Protokoll: die der Oberfläche (`X-Publisher-Anfrage`), wenn
/// sie gültig ist (höchstens 64 Zeichen aus Buchstaben, Ziffern und `-`), sonst eine neue.
pub fn anfrage_kennung(roh: Option<&str>) -> String {
    roh.filter(|a| !a.is_empty() && a.len() <= 64 && a.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        .map(String::from)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string())
}

#[derive(Deserialize)]
pub struct Befehl {
    pub name: String,
    #[serde(default)]
    pub argumente: Value,
}

/// In den Argumenten können Geheimnisse stehen (Passwörter, der Wiederherstellungsschlüssel). Beim
/// Freigeben überschreibt die Werkstatt deshalb jeden Text darin; wer ein Geheimnis länger braucht,
/// nimmt es vorher als `Zeroizing` heraus (`std::mem::take`).
impl Drop for Befehl {
    fn drop(&mut self) { ueberschreiben(&mut self.argumente) }
}

/// Überschreibt alle Texte in `v` (nicht die Namen der Felder) mit Nullen.
pub fn ueberschreiben(v: &mut Value) {
    use zeroize::Zeroize;
    match v {
        Value::String(s) => s.zeroize(),
        Value::Array(a) => a.iter_mut().for_each(ueberschreiben),
        Value::Object(o) => o.values_mut().for_each(ueberschreiben),
        _ => {}
    }
}

/// Liest den Körper einer Anfrage, höchstens `grenze` Bytes, in einen Puffer, der beim Freigeben
/// überschrieben wird. Wächst er, zieht er in einen größeren um, und der alte wird dabei ebenfalls
/// überschrieben (ein `Vec` gäbe ihn sonst mit Inhalt frei). `None`, wenn der Körper größer ist oder
/// die Übertragung abbricht. Die Stücke, die HTTP liefert, gibt der Server selbst frei; die lassen
/// sich von hier nicht überschreiben.
pub async fn koerper_lesen(koerper: axum::body::Body, grenze: usize) -> Option<zeroize::Zeroizing<Vec<u8>>> {
    use futures_util::StreamExt;
    let mut daten = zeroize::Zeroizing::new(Vec::with_capacity(grenze.min(16 * 1024)));
    let mut strom = koerper.into_data_stream();
    while let Some(stueck) = strom.next().await {
        let stueck = stueck.ok()?;
        let noetig = daten.len() + stueck.len();
        if noetig > grenze {
            return None;
        }
        if noetig > daten.capacity() {
            let mut groesser = zeroize::Zeroizing::new(Vec::with_capacity((daten.capacity() * 2).max(noetig).min(grenze)));
            groesser.extend_from_slice(&daten);
            daten = groesser;
        }
        daten.extend_from_slice(&stueck);
    }
    Some(daten)
}

/// Befehle, die ins Netz gehen oder veröffentlichen. Bei ausgeschalteter Website-Funktion
/// antworten sie 409 `website_aus` (`Zustand::website_noetig`); alles andere, auch das Gestalten
/// der Website, bleibt, damit nichts verloren geht. Was davon sonst sofort auf die Website wirkte
/// (ein Passwort, die Benachrichtigung des Kontaktformulars), gilt in der Werkstatt und geht nach
/// dem Einschalten hinaus (`schaufenster::nachholen`).
///
/// Die Liste ist die Antwort an die Oberfläche, nicht der Schutz: Bauen, Hochladen und jede
/// Verbindung prüfen die Website-Funktion selbst (`statik::nachziehen`,
/// `hochladen::hochladen_gesperrt`, `webspace::zugang`, `pruefung::Netz::neu`, `cloudflare::Netz::neu`).
pub fn braucht_website(name: &str) -> bool {
    name.starts_with("webspace_")
        || name.starts_with("cloudflare_")
        || name.starts_with("quarantaene_")
        || matches!(
            name,
            "website_veroeffentlichen"
                | "website_stand_wiederherstellen"
                | "notfall_hochladen"
                | "briefkasten_abholen"
                | "briefkasten_probe"
                | "briefkasten_schluessel_erneuern"
                | "abgleich_starten"
        )
}

/// Sucht den Vertrag und reicht an den Bereich weiter; ändernde Befehle danach ins Protokoll.
pub async fn ausfuehren(k: &Kontext, b: &Befehl) -> Ergebnis<Value> {
    let v = vertrag(&b.name).ok_or_else(|| Fehler::unbekannt(&b.name))?;
    let r = match braucht_website(v.name) {
        true => match k.z.website_noetig() {
            Ok(()) => bereiche(k, v.name, &b.argumente).await,
            Err(f) => Err(f),
        },
        false => bereiche(k, v.name, &b.argumente).await,
    };
    if v.schreibend {
        crate::protokoll::befehl(k, v, &b.argumente, &r).await;
    }
    r
}

/// Reicht einen geprüften Befehl an seinen Bereich weiter.
async fn bereiche(k: &Kontext, name: &str, a: &Value) -> Ergebnis<Value> {
    if let Some(r) = crate::inhalte::ausfuehren(k, name, a).await {
        return r;
    }
    if let Some(r) = crate::medien::ausfuehren(k, name, a).await {
        return r;
    }
    if let Some(r) = crate::website::ausfuehren(k, name, a).await {
        return r;
    }
    if let Some(r) = crate::betrieb::ausfuehren(k, name, a).await {
        return r;
    }
    if let Some(r) = crate::protokoll::ausfuehren(k, name, a).await {
        return r;
    }
    if let Some(r) = crate::schaufenster::ausfuehren(k, name, a).await {
        return r;
    }
    Err(Fehler::intern(format!("Der Befehl {name} steht im Verzeichnis, wird aber von keinem Bereich ausgeführt.")))
}

// ------------------------------------------------------------ Argumente

fn kamel_zu_schlange(n: &str) -> String {
    let mut aus = String::new();
    for c in n.chars() {
        if c.is_ascii_uppercase() {
            aus.push('_');
            aus.push(c.to_ascii_lowercase());
        } else {
            aus.push(c);
        }
    }
    aus
}

fn roh<'a>(a: &'a Value, name: &str) -> Option<&'a Value> {
    a.get(name).or_else(|| a.get(kamel_zu_schlange(name))).filter(|v| !v.is_null())
}

/// Ein Pflichtargument (Namen wie in der Oberfläche: camelCase; snake_case geht auch).
pub fn arg<T: DeserializeOwned>(a: &Value, name: &str) -> Ergebnis<T> {
    let v = roh(a, name).ok_or_else(|| Fehler::ungueltig(format!("Das Argument {name} fehlt.")))?;
    serde_json::from_value(v.clone()).map_err(|_| Fehler::ungueltig(format!("Das Argument {name} hat nicht die erwartete Form.")))
}

/// Ein freiwilliges Argument; `null` zählt als fehlend.
pub fn arg_opt<T: DeserializeOwned>(a: &Value, name: &str) -> Ergebnis<Option<T>> {
    match roh(a, name) {
        None => Ok(None),
        Some(v) => serde_json::from_value(v.clone())
            .map(Some)
            .map_err(|_| Fehler::ungueltig(format!("Das Argument {name} hat nicht die erwartete Form."))),
    }
}

pub fn wert<T: Serialize>(t: T) -> Ergebnis<Value> { Ok(serde_json::to_value(t)?) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jeder_befehl_steht_genau_einmal_im_verzeichnis() {
        let mut namen: Vec<&str> = vertraege().map(|v| v.name).collect();
        let n = namen.len();
        namen.sort();
        namen.dedup();
        assert_eq!(n, namen.len(), "doppelte Befehlsnamen im Verzeichnis");
        assert!(namen.iter().all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')));
    }

    /// Geheimnisse in den Argumenten bleiben nach dem Befehl nicht im Speicher stehen.
    #[test]
    fn texte_werden_ueberschrieben() {
        let mut v = serde_json::json!({ "passwort": "geheim", "liste": ["a", { "b": "c" }], "zahl": 1 });
        ueberschreiben(&mut v);
        assert_eq!(v, serde_json::json!({ "passwort": "", "liste": ["", { "b": "" }], "zahl": 1 }));
    }

    /// Der Körper kommt vollständig an, auch in vielen Stücken (der Puffer zieht dabei um), und
    /// nie größer als die Grenze.
    #[tokio::test]
    async fn koerper_mit_grenze() {
        let stuecke = || axum::body::Body::from_stream(futures_util::stream::iter((0..50u8).map(|i| Ok::<_, std::io::Error>(vec![i; 1000]))));
        let k = koerper_lesen(stuecke(), 50_000).await.unwrap();
        assert_eq!(k.len(), 50_000);
        assert!(k.chunks(1000).enumerate().all(|(i, c)| c.iter().all(|b| usize::from(*b) == i)));
        assert!(koerper_lesen(stuecke(), 49_999).await.is_none());
        assert!(koerper_lesen(axum::body::Body::empty(), 10).await.unwrap().is_empty());
    }

    #[test]
    fn argumente_in_beiden_schreibweisen() {
        let a = serde_json::json!({ "textId": "x", "seite_id": "y", "leer": null });
        assert_eq!(arg::<String>(&a, "textId").unwrap(), "x");
        assert_eq!(arg::<String>(&a, "seiteId").unwrap(), "y");
        assert_eq!(arg_opt::<String>(&a, "leer").unwrap(), None);
        assert!(arg::<String>(&a, "fehlt").is_err());
        assert!(arg::<u32>(&a, "textId").is_err());
    }

    /// docs/BEFEHLE.md nennt jeden Befehl der Verzeichnisse (der Website und der Werkstatt) genau
    /// einmal, keinen anderen, und sagt richtig, ob er etwas ändert. Eine Befehlszeile beginnt mit
    /// „| `name` |“, die zweite Spalte ist „ja“ (ändert) oder „–“ (liest nur). Kein Name steht in
    /// beiden Verzeichnissen.
    #[test]
    fn jeder_befehl_steht_in_befehle_md() {
        let doku = include_str!("../docs/BEFEHLE.md");
        let mut zeilen: Vec<(&str, &str)> = Vec::new();
        for z in doku.lines() {
            let Some(rest) = z.strip_prefix("| `") else { continue };
            let Some((name, rest)) = rest.split_once("` |") else { continue };
            zeilen.push((name, rest.split('|').next().unwrap_or("").trim()));
        }
        let werkstatt = crate::werkstatt::BEFEHLE;
        for v in vertraege().chain(werkstatt) {
            let treffer: Vec<&str> = zeilen.iter().filter(|(n, _)| *n == v.name).map(|(_, a)| *a).collect();
            assert_eq!(treffer.len(), 1, "{} steht {} Mal in docs/BEFEHLE.md, erwartet genau einmal", v.name, treffer.len());
            let erwartet = if v.schreibend { "ja" } else { "–" };
            assert_eq!(treffer[0], erwartet, "Spalte „ändert“ für {} in docs/BEFEHLE.md", v.name);
        }
        for (name, _) in &zeilen {
            assert!(vertrag(name).is_some() || werkstatt.iter().any(|v| v.name == *name), "docs/BEFEHLE.md nennt {name}, kein Verzeichnis kennt ihn");
        }
        for v in werkstatt {
            assert!(vertrag(v.name).is_none(), "{} steht in beiden Verzeichnissen", v.name);
        }
    }
}
