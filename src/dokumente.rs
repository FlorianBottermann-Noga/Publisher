//! Dokumente für die Schreibwerkstatt: ein Text als Word-Dokument (.docx) speichern und ein
//! Dokument als neuen Text öffnen: von Word (.docx und .doc), LibreOffice (.odt) oder als .rtf.
//!
//! Alles geschieht hier im Kern, ohne fremde Dienste und ohne Bildbibliothek: Bilder gehen so in
//! das Dokument, wie sie auf die Website gingen (ohne Metadaten, `medien::fuer_dokument`), und
//! kommen beim Öffnen unverändert in die Bibliothek. Die Dialoge „Öffnen“ und „Speichern unter“
//! zeigt die Hülle.
//!
//! Ein PDF setzt der Kern nicht selbst: Es entsteht aus dem Satz der Seitenansicht, den die
//! Web-Engine des Fensters schreibt (`huelle::text_als_pdf`, Befehl `werkstatt_text_pdf`).

mod aufbau;
mod doc_lesen;
pub mod docx;
mod docx_lesen;
mod odt_lesen;
pub mod oeffnen;
mod rtf_lesen;
mod zip;

use crate::fehler::{Ergebnis, Fehler};
use crate::huelle::Huelle;
use crate::inhalte::texte::{self, Block, Textaenderung};
use crate::web::Status;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub use aufbau::Gelesen;

// ------------------------------------------------------------------ Seite

/// Papierformat.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    A4,
    A5,
    Letter,
}

/// Seitenränder wie in Word: Normal (2,5 cm), Schmal (1,27 cm), Breit (2,54 cm oben und unten,
/// 5,08 cm links und rechts).
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Raender {
    #[default]
    Normal,
    Schmal,
    Breit,
}

/// Hoch- oder Querformat.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Ausrichtung {
    #[default]
    Hoch,
    Quer,
}

/// Die Seite eines Dokuments, wie die Schreibwerkstatt sie unter „Layout“ einstellt.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Seite {
    pub format: Format,
    pub ausrichtung: Ausrichtung,
    pub raender: Raender,
    /// Seitenzahlen in der Fußzeile (Vorgabe: keine).
    pub seitenzahlen: bool,
}

impl Seite {
    /// Breite und Höhe in Twips (1/1440 Zoll, 1/20 Punkt).
    pub fn masse(&self) -> (u32, u32) {
        let (b, h) = match self.format { Format::A4 => (11906, 16838), Format::A5 => (8391, 11906), Format::Letter => (12240, 15840) };
        if self.ausrichtung == Ausrichtung::Quer { (h, b) } else { (b, h) }
    }

    /// Ränder oben, rechts, unten, links in Twips.
    pub fn raender(&self) -> [u32; 4] {
        match self.raender { Raender::Normal => [1417, 1417, 1134, 1417], Raender::Schmal => [720, 720, 720, 720], Raender::Breit => [1440, 2880, 1440, 2880] }
    }

    /// Breite des Satzspiegels in Twips.
    pub fn satzbreite(&self) -> u32 {
        let r = self.raender();
        self.masse().0 - r[1] - r[3]
    }

    /// Höhe des Satzspiegels in Twips.
    pub fn satzhoehe(&self) -> u32 {
        let r = self.raender();
        self.masse().1 - r[0] - r[2]
    }
}

// ------------------------------------------------------------------ Läufe

/// Zeichenformate eines Stücks Text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marken {
    pub fett: bool,
    pub kursiv: bool,
    pub unterstrichen: bool,
    pub durchgestrichen: bool,
}

/// Ein Stück eines Felds, wie das Word-Dokument es braucht.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stueck {
    /// Text mit Formaten, bei einem Link mit seinem Ziel.
    Text { text: String, marken: Marken, link: Option<String> },
    /// Eine Fußnote mit ihrem Text, an dieser Stelle.
    Note(String),
    /// Ein Zeilenumbruch im Feld.
    Zeile,
}

/// Ein Feld (`feld`) eines Blocks als Folge von Stücken: Text mit Formaten, Fußnoten an ihrer
/// Endstelle (Bereichsnoten vor Punktnoten, sonst in gespeicherter Reihenfolge, wie die Website
/// sie nummeriert) und Zeilenumbrüche.
pub fn stuecke(text: &str, daten: &Map<String, Value>, feld: &str) -> Vec<Stueck> {
    let z: Vec<u16> = text.encode_utf16().collect();
    let formate: Vec<&Value> = daten.get("formate").and_then(|f| f.get(feld)).and_then(Value::as_array).map(|l| l.iter().collect()).unwrap_or_default();
    let bereich = |x: &Value| -> (usize, usize) {
        let n = z.len() as u64;
        (x["von"].as_u64().unwrap_or(0).min(n) as usize, x["bis"].as_u64().unwrap_or(0).min(n) as usize)
    };
    let mut grenzen: Vec<usize> = vec![0, z.len()];
    for x in &formate {
        let (v, b) = bereich(x);
        grenzen.extend([v, b]);
    }
    grenzen.extend(z.iter().enumerate().filter(|(_, &c)| c == u16::from(b'\n')).flat_map(|(i, _)| [i, i + 1]));
    grenzen.sort_unstable();
    grenzen.dedup();
    let mut noten: Vec<(usize, bool, usize, String)> = formate
        .iter()
        .enumerate()
        .filter(|(_, x)| x["art"] == "fussnote")
        .map(|(i, x)| {
            let (v, b) = bereich(x);
            (b, v == b, i, x["wert"].as_str().unwrap_or("").trim().to_string())
        })
        .filter(|n| !n.3.is_empty())
        .collect();
    noten.sort();
    let mut aus = Vec::new();
    let mut naechste = noten.into_iter().peekable();
    for (i, &p) in grenzen.iter().enumerate() {
        while let Some(n) = naechste.next_if(|n| n.0 == p) {
            aus.push(Stueck::Note(n.3));
        }
        let Some(&ende) = grenzen.get(i + 1) else { break };
        if ende == p + 1 && z[p] == u16::from(b'\n') {
            aus.push(Stueck::Zeile);
            continue;
        }
        let deckt = |art: &str| formate.iter().any(|x| x["art"] == art && { let (v, b) = bereich(x); v <= p && ende <= b });
        let marken = Marken { fett: deckt("fett"), kursiv: deckt("kursiv"), unterstrichen: deckt("unterstrichen"), durchgestrichen: deckt("durchgestrichen") };
        let link = formate.iter().find(|x| x["art"] == "link" && { let (v, b) = bereich(x); v <= p && ende <= b }).and_then(|x| x["wert"].as_str()).map(str::to_string);
        let text = String::from_utf16_lossy(&z[p..ende]);
        // Zusammenfassen, was gleich aussieht (Grenzen anderer Formate, etwa einer Fußnote).
        if let Some(Stueck::Text { text: t, marken: m, link: l }) = aus.last_mut() {
            if *m == marken && *l == link {
                t.push_str(&text);
                continue;
            }
        }
        aus.push(Stueck::Text { text, marken, link });
    }
    aus
}

/// Ein Link, den ein Dokument außerhalb der Website öffnen kann (`https`, `http`, `mailto`).
/// Pfade der Website (`/…`) bleiben Text.
pub fn externer_link(ziel: &str) -> Option<&str> {
    let k = ziel.trim();
    let klein = k.to_ascii_lowercase();
    (klein.starts_with("https://") || klein.starts_with("http://") || klein.starts_with("mailto:")).then_some(k)
}

/// Text für XML: maskiert, ohne Zeichen, die XML 1.0 nicht erlaubt.
pub fn xml(s: &str) -> String {
    let mut aus = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => aus.push_str("&amp;"),
            '<' => aus.push_str("&lt;"),
            '>' => aus.push_str("&gt;"),
            '"' => aus.push_str("&quot;"),
            '\t' | '\n' | '\r' => aus.push(c),
            c if (c as u32) < 0x20 || matches!(c, '\u{FFFE}' | '\u{FFFF}') => {}
            c => aus.push(c),
        }
    }
    aus
}

/// Ein Text, wie die Dokumente ihn brauchen: Zeilenenden als LF (mit verschobenen Formaten).
pub fn vorbereitet(bloecke: &[Block]) -> Vec<Block> {
    bloecke
        .iter()
        .cloned()
        .map(|mut b| {
            let daten = match b.daten.as_mut() { Some(Value::Object(o)) => Some(o), _ => None };
            crate::inhalte::inline::zeilenenden(&mut b.text, daten);
            b
        })
        .collect()
}

// ------------------------------------------------------------------ Bilder

/// Ein Bild für ein Dokument: ohne Metadaten, mit Abmessungen wie angezeigt.
#[derive(Clone, Debug)]
pub struct Bild {
    /// `image/png`, `image/jpeg`, `image/gif` oder `image/webp`.
    pub typ: &'static str,
    pub breite: u32,
    pub hoehe: u32,
    /// Ausrichtung aus dem EXIF (1 bis 8), schon in Breite und Höhe eingerechnet. Die Datei selbst
    /// liegt ungedreht vor: Wer sie zeigt, dreht oder spiegelt sie danach (`docx`).
    pub ausrichtung: u16,
    pub daten: Vec<u8>,
}

/// Die Bilder eines Texts nach Kennung.
pub type Bilder = HashMap<String, Bild>;

/// Die Kennungen der Bilder, die ein Block zeigt (Abbildung, Bild und Text, Galerie).
pub fn bilder_im_block(b: &Block) -> Vec<String> {
    let Some(d) = b.daten.as_ref() else { return Vec::new() };
    match b.art.as_str() {
        "abbildung" | "bild_text" => d.get("medien").and_then(Value::as_str).map(str::to_string).into_iter().collect(),
        "galerie" => d.get("bilder").and_then(Value::as_array).into_iter().flatten().filter_map(|x| x.get("medien").and_then(Value::as_str)).map(str::to_string).collect(),
        _ => Vec::new(),
    }
}

async fn bilder_laden(z: &Status, bloecke: &[Block]) -> Bilder {
    let mut aus = Bilder::new();
    for id in bloecke.iter().flat_map(bilder_im_block) {
        if aus.contains_key(&id) { continue; }
        let Ok(u) = Uuid::parse_str(&id) else { continue };
        if let Some(b) = crate::medien::fuer_dokument(z, u).await {
            aus.insert(id, b);
        }
    }
    aus
}

// ------------------------------------------------------------------ Befehle

/// Ein Dateiname aus dem Titel: ohne Zeichen, die ein System im Namen nicht erlaubt.
pub(crate) fn dateiname(titel: &str, endung: &str) -> String {
    let rein: String = titel.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).collect();
    let rein = rein.split_whitespace().collect::<Vec<_>>().join(" ");
    let rein: String = rein.trim_matches('.').chars().take(120).collect();
    format!("{}.{endung}", if rein.is_empty() { "Dokument" } else { &rein })
}

/// `werkstatt_text_speichern_als {id, format: "docx", seite}`: schreibt den Text als Word-Dokument
/// dorthin, wo der Betreiber es im Dialog „Speichern unter“ wählt. Ein PDF entsteht nicht hier,
/// sondern aus dem Satz der Seitenansicht (`werkstatt_text_pdf`).
pub async fn speichern_als(h: &dyn Huelle, z: &Status, id: Uuid, format: &str, seite: Seite) -> Ergebnis<Value> {
    match format {
        "docx" => {}
        "pdf" => return Err(Fehler::ungueltig("Ein PDF speichert Publisher über „PDF“ in der Schreibwerkstatt, aus dem Satz der Seitenansicht.").mit_details(json!({ "feld": "format" }))),
        _ => return Err(Fehler::ungueltig("Gespeichert wird als Word-Dokument (docx).").mit_details(json!({ "feld": "format" }))),
    }
    let t = texte::lesen(z, id).await?;
    let bloecke = vorbereitet(&t.bloecke);
    let bilder = bilder_laden(z, &bloecke).await;
    let titel = t.kopf.titel.clone();
    let bytes = tokio::task::spawn_blocking(move || docx::schreiben(&titel, &bloecke, &bilder, seite))
        .await
        .map_err(|_| Fehler::intern("Das Dokument ließ sich nicht erstellen."))??;
    let Some(ziel) = h.speichern_unter(&dateiname(&t.kopf.titel, format)).await else {
        return Ok(json!({ "gespeichert": null }));
    };
    if let Err(f) = schreiben_nach(&ziel, &bytes).await {
        tracing::warn!("Dokument speichern: {f}");
        return Err(Fehler::intern("Das Dokument ließ sich dort nicht speichern. Wähle einen anderen Ort."));
    }
    Ok(json!({ "gespeichert": ziel.display().to_string() }))
}

/// Schreibt erst eine Zwischendatei daneben und benennt sie dann um: Bricht etwas ab, bleibt eine
/// vorhandene Datei unberührt.
async fn schreiben_nach(ziel: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut teil = ziel.as_os_str().to_owned();
    teil.push(".publisher-teil");
    let teil = std::path::PathBuf::from(teil);
    tokio::fs::write(&teil, bytes).await?;
    if let Err(e) = tokio::fs::rename(&teil, ziel).await {
        let _ = tokio::fs::remove_file(&teil).await;
        return Err(e);
    }
    Ok(())
}

/// Liest ein Dokument. Das Format ergibt sich aus dem Inhalt, nicht aus der Endung: Eine .doc aus
/// einem Programm oder dem Internet ist oft in Wahrheit RTF oder ein .docx.
pub fn lesen(roh: &[u8]) -> Ergebnis<Gelesen> {
    if roh.starts_with(b"PK") {
        let archiv = zip::Archiv::lesen(roh)?;
        // OpenDocument nennt sich in einer eigenen Datei; Vorlagen heißen dort `…text-template`.
        return match archiv.text("mimetype") {
            Some(m) if m.trim().starts_with(odt_lesen::MIMETYPE) => odt_lesen::lesen(&archiv),
            _ => docx_lesen::lesen(&archiv),
        };
    }
    if roh.starts_with(doc_lesen::KENNUNG) { return doc_lesen::lesen(roh); }
    rtf_lesen::lesen(roh)
}

/// Legt den Text eines gelesenen Dokuments an ([`oeffnen`]).
///
/// Die Bilder kommen vor dem Text in die Bibliothek (der Text braucht ihre Kennungen). Kommt der
/// Text danach nicht zustande, verschwinden sie wieder: Übrig bliebe sonst ein Ordner mit Bildern,
/// die zu keinem Text gehören.
pub async fn text_aus_dokument(z: &Status, mut doc: Gelesen, name: &str) -> Ergebnis<Value> {
    let titel = doc.titel.take().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| name.trim().to_string());
    let titel: String = titel.chars().take(texte::MAX_TITEL).collect();
    // Erst prüfen, ob die Blöcke als Text gehen (mit einer Platzhalter-Kennung für jedes Bild): Sonst
    // kämen die Bilder in die Bibliothek, und der Text käme danach doch nicht an.
    if doc.bloecke.len() > texte::MAX_BLOECKE {
        return Err(Fehler::zu_gross(format!("Das Dokument ist zu lang für einen Text (höchstens {} Absätze).", texte::MAX_BLOECKE)));
    }
    let probe: Vec<_> = doc.bloecke.iter().cloned().map(|mut b| {
        if let Some(Value::Object(d)) = b.daten.as_mut() {
            if d.remove(aufbau::BILD).is_some() { d.insert("medien".into(), json!("00000000-0000-4000-8000-000000000000")); }
        }
        b
    }).collect();
    texte::bloecke_pruefen(probe)?;
    if doc.bilder.is_empty() {
        return text_mit_bildern(z, doc, titel, &mut Vec::new()).await;
    }
    let vorher = Bestand::lesen(z).await?;
    let mut abgelegt = Vec::new();
    let ergebnis = text_mit_bildern(z, doc, titel, &mut abgelegt).await;
    if ergebnis.is_err() {
        vorher.wiederherstellen(z, &abgelegt).await;
    }
    ergebnis
}

/// Was vor dem Öffnen eines Dokuments in der Bibliothek lag: Nur was danach neu ist, darf ein
/// gescheitertes Öffnen wieder entfernen (dieselben Bytes gibt es in der Bibliothek nur einmal, ein
/// Bild des Dokuments kann also längst dort liegen und zu anderen Texten gehören).
struct Bestand {
    dateien: HashSet<Uuid>,
    ordner: HashSet<String>,
}

impl Bestand {
    async fn lesen(z: &Status) -> Ergebnis<Bestand> {
        let dateien: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM medien").fetch_all(&z.db).await?;
        Ok(Bestand { dateien: dateien.into_iter().collect(), ordner: Self::ordner(z).await?.into_iter().map(|(id, _)| id).collect() })
    }

    /// Die Ordner der Bibliothek: Kennung und Zahl der Dateien darin.
    async fn ordner(z: &Status) -> Ergebnis<Vec<(String, i64)>> {
        let k = crate::befehle::Kontext::neu(z.clone(), None);
        let liste = crate::medien::ausfuehren(&k, "bibliothek_ordner", &json!({})).await.unwrap_or_else(|| Ok(json!([])))?;
        Ok(liste.as_array().into_iter().flatten().filter_map(|o| Some((o.get("id")?.as_str()?.to_string(), o.get("anzahl")?.as_i64()?))).collect())
    }

    /// Entfernt, was `abgelegt` neu in die Bibliothek brachte, und einen dabei entstandenen, nun
    /// leeren Ordner. Über die Befehle der Bibliothek, damit auch der Inhalt auf der Platte geht,
    /// wenn ihn kein anderer Eintrag braucht. Gelingt das nicht (etwa: Platte voll), steht es im
    /// Protokoll des Programms; der Fehler des Öffnens bleibt der, den der Betreiber sieht.
    async fn wiederherstellen(&self, z: &Status, abgelegt: &[String]) {
        let k = crate::befehle::Kontext::neu(z.clone(), None);
        for id in abgelegt {
            if Uuid::parse_str(id).map_or(true, |u| self.dateien.contains(&u)) { continue; }
            for (befehl, a) in [("bibliothek_papierkorb", json!({ "id": id, "papierkorb": true })), ("bibliothek_endgueltig_loeschen", json!({ "id": id }))] {
                if let Some(Err(f)) = crate::medien::ausfuehren(&k, befehl, &a).await {
                    tracing::warn!("Bild eines nicht geöffneten Dokuments entfernen ({befehl}): {f}");
                    break;
                }
            }
        }
        match Self::ordner(z).await {
            Ok(jetzt) => {
                for (id, _) in jetzt.into_iter().filter(|(id, anzahl)| *anzahl == 0 && !self.ordner.contains(id)) {
                    if let Some(Err(f)) = crate::medien::ausfuehren(&k, "bibliothek_ordner_loeschen", &json!({ "id": id })).await {
                        tracing::warn!("Ordner eines nicht geöffneten Dokuments entfernen: {f}");
                    }
                }
            }
            Err(f) => tracing::warn!("Ordner eines nicht geöffneten Dokuments entfernen: {f}"),
        }
    }
}

/// Der Ordner der Bibliothek für die Bilder eines Dokuments: sein Titel.
fn ordnername(titel: &str) -> String { if titel.trim().is_empty() { "Dokument".to_string() } else { titel.chars().take(100).collect() } }

/// Die Bilder in die Bibliothek, dann der Text. `abgelegt` nennt danach jede Datei, die dabei in
/// der Bibliothek ankam (auch, wenn der Text scheitert).
async fn text_mit_bildern(z: &Status, mut doc: Gelesen, titel: String, abgelegt: &mut Vec<String>) -> Ergebnis<Value> {
    // Blöcke mit einem Bild, das in der Bibliothek nicht ankommt, entfallen.
    let mut ids: Vec<Option<String>> = Vec::with_capacity(doc.bilder.len());
    let mut hinweise = std::mem::take(&mut doc.hinweise);
    let ordner = ordnername(&titel);
    let mut angekommen = 0;
    for (i, (bildname, bytes)) in doc.bilder.drain(..).enumerate() {
        let n = if bildname.is_empty() { format!("Bild {}", i + 1) } else { bildname };
        match crate::medien::aus_bytes_hinzufuegen(z, Some(&ordner), &n, bytes).await {
            Ok(d) => {
                abgelegt.push(d.id.clone());
                if d.ist_bild { angekommen += 1; ids.push(Some(d.id)) } else { hinweise.push(json!({ "code": "kein_bild", "name": n })); ids.push(None) }
            }
            Err(f) => { hinweise.push(json!({ "code": "bild_fehler", "name": n, "text": f.text })); ids.push(None) }
        }
    }
    let mut bloecke = Vec::with_capacity(doc.bloecke.len());
    for mut b in doc.bloecke {
        if let Some(i) = b.daten.as_ref().and_then(|d| d.get(aufbau::BILD)).and_then(Value::as_u64) {
            match ids.get(i as usize).cloned().flatten() {
                Some(id) => {
                    if let Some(Value::Object(d)) = b.daten.as_mut() {
                        d.remove(aufbau::BILD);
                        d.insert("medien".into(), json!(id));
                    }
                }
                None => continue,
            }
        }
        bloecke.push(b);
    }
    let a = Textaenderung { titel: Some(titel), bloecke: Some(bloecke), ..Default::default() };
    let t = texte::anlegen(z, a).await?;
    Ok(json!({ "id": t.kopf.id, "titel": t.kopf.titel, "bilder": angekommen, "hinweise": hinweise }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

    #[test]
    fn stuecke_mit_formaten_noten_und_zeilen() {
        let daten = d(json!({ "formate": { "t": [
            { "art": "fett", "von": 0, "bis": 4 },
            { "art": "link", "von": 5, "bis": 9, "wert": "https://beispiel.example.org" },
            { "art": "fussnote", "von": 9, "bis": 9, "wert": "Punkt" },
            { "art": "fussnote", "von": 5, "bis": 9, "wert": "Bereich" },
        ] } }));
        let s = stuecke("Erst zwei\nDrei", &daten, "t");
        let t = |text: &str, fett: bool, link: Option<&str>| Stueck::Text { text: text.into(), marken: Marken { fett, ..Default::default() }, link: link.map(str::to_string) };
        assert_eq!(s, vec![
            t("Erst", true, None),
            t(" ", false, None),
            t("zwei", false, Some("https://beispiel.example.org")),
            Stueck::Note("Bereich".into()),
            Stueck::Note("Punkt".into()),
            Stueck::Zeile,
            t("Drei", false, None),
        ]);
    }

    /// Das Format steht im Inhalt: Die Meldung nennt, was Publisher öffnet, und was ein Passwort hat.
    #[test]
    fn fremde_dateien() {
        let zip = |dateien: &[(&str, &str)]| {
            let mut s = zip::Schreiber::neu();
            for (name, inhalt) in dateien { s.datei(name, inhalt.as_bytes()).unwrap(); }
            s.ende().unwrap()
        };
        const ODT: (&str, &str) = ("mimetype", odt_lesen::MIMETYPE);
        for (was, roh) in [
            ("leer", Vec::new()),
            ("Text", b"Nur Text".to_vec()),
            ("PDF", b"%PDF-1.7\n".to_vec()),
            ("halbes ZIP", zip(&[ODT])[..40].to_vec()),
            ("Kennung ohne Datei", doc_lesen::KENNUNG.to_vec()),
            ("Tabelle von Excel", zip(&[("_rels/.rels", r#"<Relationships><Relationship Id="a" Type="http://x/officeDocument" Target="xl/workbook.xml"/></Relationships>"#), ("xl/workbook.xml", "<workbook></workbook>")])),
            ("Tabelle von LibreOffice", zip(&[("mimetype", "application/vnd.oasis.opendocument.spreadsheet"), ("content.xml", "<a/>")])),
            ("ohne Inhalt", zip(&[ODT, ("content.xml", "<a></a>")])),
        ] {
            let f = lesen(&roh).err().unwrap_or_else(|| panic!("{was} gelesen"));
            assert!(f.text.ends_with("Publisher öffnet .docx, .doc, .odt und .rtf."), "{was}: {}", f.text);
        }
        let f = lesen(&zip(&[ODT, ("content.xml", "x"), ("META-INF/manifest.xml", "<m><encryption-data/></m>")])).err().unwrap();
        assert!(f.text.contains("Passwort"), "{}", f.text);
    }

    #[test]
    fn stuecke_mit_umlauten_und_emoji() {
        // UTF-16: Das Emoji zählt zwei Einheiten.
        let daten = d(json!({ "formate": { "t": [{ "art": "kursiv", "von": 3, "bis": 6 }] } }));
        let s = stuecke("😀 Übel", &daten, "t");
        assert_eq!(s[1], Stueck::Text { text: "Übe".into(), marken: Marken { kursiv: true, ..Default::default() }, link: None });
    }

    #[test]
    fn seiten_und_namen() {
        let s = Seite { format: Format::A4, ausrichtung: Ausrichtung::Quer, raender: Raender::Schmal, seitenzahlen: false };
        assert_eq!(s.masse(), (16838, 11906));
        assert_eq!(s.satzbreite(), 16838 - 1440);
        assert_eq!(s.satzhoehe(), 11906 - 1440);
        // Seitenzahlen sind eine Wahl; ohne Angabe gibt es keine.
        assert!(!serde_json::from_value::<Seite>(json!({ "format": "a5" })).unwrap().seitenzahlen);
        assert!(serde_json::from_value::<Seite>(json!({ "seitenzahlen": true })).unwrap().seitenzahlen);
        assert_eq!(dateiname("Brief: an/Kim?", "docx"), "Brief an Kim.docx");
        assert_eq!(dateiname("  ", "pdf"), "Dokument.pdf");
        assert_eq!(xml("a<b>&\"\u{1}"), "a&lt;b&gt;&amp;&quot;");
        assert_eq!(externer_link("/ueber-uns"), None);
        assert_eq!(externer_link("mailto:kim@example.org"), Some("mailto:kim@example.org"));
    }
}
