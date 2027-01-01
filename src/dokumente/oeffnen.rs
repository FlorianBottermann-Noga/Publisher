//! Ein Dokument von der Platte öffnen: gewählt im Dialog, oder vom System übergeben, wenn Publisher
//! das Programm für Word-Dokumente ist („Öffnen mit“, Doppelklick).
//!
//! Es wird ein Text der geöffneten Website; die Datei selbst ändert Publisher nie. Ob das Original
//! auch in die Bibliothek kommt, entscheidet der Betreiber danach ([`in_bibliothek`]). Die
//! Oberfläche bekommt dafür nur eine Nummer: Den Pfad kennt allein der Kern (docs/SICHERHEIT.md 10).

use super::{lesen, ordnername, text_aus_dokument};
use crate::fehler::{Ergebnis, Fehler};
use crate::huelle::Huelle;
use crate::inhalte::texte;
use crate::web::Status;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};
use uuid::Uuid;

/// Die Endungen, die der Dialog zeigt. Gelesen wird nach dem Inhalt, nicht nach der Endung.
pub const ENDUNGEN: &[&str] = &["docx", "doc", "odt", "rtf", "docm", "dotx", "ott"];
/// Größtes Dokument, das Publisher öffnet.
pub const MAX_DOKUMENT: u64 = 100 * 1024 * 1024;
/// So viele Dokumente nimmt ein Aufruf entgegen, und so viele warten höchstens.
const MAX_WARTEND: usize = 50;
/// So viele Dokumente merkt sich eine Website, um sie beim nächsten Mal wiederzuerkennen.
const MAX_GEMERKT: usize = 500;
/// Die Einstellung mit den geöffneten Dokumenten: `[[Kennung, Text], …]`, das neueste zuletzt.
const EINSTELLUNG: &str = "dokumente.geoeffnet";

// ------------------------------------------------------------------ Was wartet

/// Was Publisher zu öffnen hat und welche Originale noch in die Bibliothek können.
#[derive(Default)]
pub struct Dokumente(Mutex<Innen>);

#[derive(Default)]
struct Innen {
    wartend: VecDeque<PathBuf>,
    originale: VecDeque<Original>,
    nummer: u64,
}

/// Ein geöffnetes Dokument, dessen Datei der Betreiber noch in die Bibliothek aufnehmen kann.
struct Original {
    nummer: u64,
    /// Die Website, in der es geöffnet wurde.
    website: String,
    pfad: PathBuf,
    /// Der Ordner, in dem seine Bilder liegen.
    ordner: Option<String>,
}

impl Dokumente {
    fn innen(&self) -> std::sync::MutexGuard<'_, Innen> { self.0.lock().unwrap_or_else(PoisonError::into_inner) }

    /// Merkt Dokumente vor, die das System übergibt. Die Oberfläche öffnet sie der Reihe nach.
    pub fn vormerken(&self, pfade: Vec<PathBuf>) {
        let mut i = self.innen();
        for p in pfade {
            if i.wartend.len() < MAX_WARTEND && !i.wartend.contains(&p) { i.wartend.push_back(p); }
        }
    }

    pub fn wartend(&self) -> usize { self.innen().wartend.len() }

    /// Öffnet das nächste Dokument, das wartet: `{name: null}`, wenn keines mehr wartet. Lässt es
    /// sich nicht öffnen, steht der Grund in `fehler`, und die übrigen kommen trotzdem dran.
    pub async fn naechstes(&self, z: &Status, website: &str) -> Ergebnis<Value> {
        let Some(pfad) = self.innen().wartend.pop_front() else { return Ok(json!({ "name": null })) };
        Ok(self.oeffnen(z, website, &pfad).await.unwrap_or_else(|f| {
            tracing::warn!("Dokument öffnen: {}", f.text);
            json!({ "name": dateiname(&pfad), "fehler": f.text })
        }))
    }

    /// Zeigt den Dialog des Systems und öffnet das gewählte Dokument; `{id: null}`, wenn der
    /// Betreiber abbricht.
    pub async fn waehlen(&self, h: &dyn Huelle, z: &Status, website: &str) -> Ergebnis<Value> {
        match h.datei_waehlen(ENDUNGEN).await {
            Some(pfad) => self.oeffnen(z, website, &pfad).await,
            None => Ok(json!({ "id": null })),
        }
    }

    /// Öffnet ein Dokument als Text: `{name, id, titel, bilder, hinweise, original}`. Hat diese
    /// Website genau diese Datei schon geöffnet und gibt es den Text noch, kommt er zurück
    /// (`schonDa`), statt ein zweites Mal zu entstehen.
    async fn oeffnen(&self, z: &Status, website: &str, pfad: &Path) -> Ergebnis<Value> {
        let name = dateiname(pfad);
        let roh = datei_lesen(pfad).await?;
        let kennung = kennung(&name, &roh);
        if let Some(text) = geoeffnet(z, &kennung).await? {
            return Ok(json!({ "name": name, "id": text.id, "titel": text.titel, "bilder": 0, "hinweise": [], "schonDa": true }));
        }
        let doc = tokio::task::spawn_blocking(move || lesen(&roh)).await.map_err(|_| super::aufbau::kaputt())??;
        let stamm = pfad.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let mut v = text_aus_dokument(z, doc, &stamm).await?;
        if let Some(id) = v["id"].as_str() { merken(z, &kennung, id).await?; }
        let ordner = (v["bilder"].as_u64() > Some(0)).then(|| ordnername(v["titel"].as_str().unwrap_or("")));
        v["name"] = json!(name);
        v["original"] = json!(self.original(website, pfad, ordner));
        Ok(v)
    }

    fn original(&self, website: &str, pfad: &Path, ordner: Option<String>) -> u64 {
        let mut i = self.innen();
        i.nummer += 1;
        let nummer = i.nummer;
        if i.originale.len() >= MAX_WARTEND { i.originale.pop_front(); }
        i.originale.push_back(Original { nummer, website: website.to_string(), pfad: pfad.to_path_buf(), ordner });
        nummer
    }

    /// Nimmt die Dateien geöffneter Dokumente in die Bibliothek auf, neben ihre Bilder:
    /// `{hochgeladen, fehler: [{name, text}]}`. Eine Nummer gilt einmal und nur in ihrer Website.
    pub async fn in_bibliothek(&self, z: &Status, website: &str, nummern: &[u64]) -> Ergebnis<Value> {
        let originale: Vec<Original> = {
            let mut i = self.innen();
            let (ja, nein) = std::mem::take(&mut i.originale).into_iter().partition(|o| o.website == website && nummern.contains(&o.nummer));
            i.originale = nein;
            Vec::from(ja)
        };
        if originale.is_empty() { return Err(Fehler::ungueltig("Dieses Dokument ist nicht mehr bekannt. Füge die Datei in der Bibliothek hinzu.")); }
        let (mut hochgeladen, mut fehler) = (0, Vec::new());
        for o in originale {
            match crate::medien::von_platte_hinzufuegen(z, o.ordner.as_deref(), std::slice::from_ref(&o.pfad)).await {
                Ok(r) => {
                    hochgeladen += r.hochgeladen.len();
                    fehler.extend(r.fehler.into_iter().map(|f| json!({ "name": f.name, "text": f.text })));
                }
                Err(f) => fehler.push(json!({ "name": dateiname(&o.pfad), "text": f.text })),
            }
        }
        Ok(json!({ "hochgeladen": hochgeladen, "fehler": fehler }))
    }
}

fn dateiname(pfad: &Path) -> String { pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() }

/// Einmal öffnen und begrenzt lesen: Eine Verknüpfung auf ein Gerät oder eine Röhre (etwa /dev/zero)
/// meldet die Größe 0 und liefert ohne Ende.
async fn datei_lesen(pfad: &Path) -> Ergebnis<Vec<u8>> {
    let lesefehler = || Fehler::ungueltig("Das Dokument ließ sich nicht lesen. Gibt es die Datei noch, und darfst du sie öffnen?");
    // Vor dem Öffnen: Eine Röhre ließe schon das Öffnen warten.
    if !tokio::fs::metadata(pfad).await.map_err(|_| lesefehler())?.is_file() { return Err(lesefehler()); }
    let datei = tokio::fs::File::open(pfad).await.map_err(|_| lesefehler())?;
    let mut roh = Vec::new();
    tokio::io::AsyncReadExt::read_to_end(&mut tokio::io::AsyncReadExt::take(datei, MAX_DOKUMENT + 1), &mut roh).await.map_err(|_| lesefehler())?;
    if roh.len() as u64 > MAX_DOKUMENT { return Err(Fehler::zu_gross("Ein Dokument darf höchstens 100 MB groß sein.")); }
    Ok(roh)
}

// ------------------------------------------------------------------ Was schon geöffnet war

/// Name und Inhalt zusammen: Eine Kopie unter anderem Namen ist ein anderes Dokument.
fn kennung(name: &str, roh: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(name.as_bytes());
    h.update([0]);
    h.update(roh);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Der Text, der aus diesem Dokument entstand, wenn es ihn noch gibt (nicht im Papierkorb).
async fn geoeffnet(z: &Status, kennung: &str) -> Ergebnis<Option<texte::TextKopf>> {
    let liste: Vec<(String, String)> = crate::db::einstellung(&z.db, EINSTELLUNG).await?.and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    let Some(id) = liste.iter().rev().find(|(k, _)| k == kennung).and_then(|(_, t)| Uuid::parse_str(t).ok()) else { return Ok(None) };
    Ok(texte::lesen(z, id).await.ok().map(|t| t.kopf))
}

async fn merken(z: &Status, kennung: &str, text: &str) -> Ergebnis<()> {
    crate::betrieb::einstellung_aendern(z, EINSTELLUNG, |liste: &mut Vec<(String, String)>| {
        liste.retain(|(k, _)| k != kennung);
        liste.push((kennung.to_string(), text.to_string()));
        let zu_viel = liste.len().saturating_sub(MAX_GEMERKT);
        liste.drain(..zu_viel);
        Ok(())
    })
    .await?;
    Ok(())
}

// ------------------------------------------------------------------ Vom System übergeben

/// Die Dokumente aus dem Aufruf des Programms (`publisher Brief.docx`, `publisher file:///…`):
/// vollständige Pfade, ohne Schalter.
pub fn aus_aufruf(argumente: impl Iterator<Item = OsString>) -> Vec<PathBuf> {
    argumente
        .filter(|a| !a.is_empty() && !a.as_encoded_bytes().starts_with(b"-"))
        .filter_map(|a| match a.to_str().filter(|t| t.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("file:"))) {
            Some(adresse) => reqwest::Url::parse(adresse).ok()?.to_file_path().ok(),
            None => std::path::absolute(a).ok(),
        })
        .take(MAX_WARTEND)
        .collect()
}

/// So beginnen die Dateien, mit denen ein zweiter Start dem laufenden Publisher Dokumente übergibt.
const UEBERGABE: &str = "werkstatt.dokumente-";
/// Danach ist eine Übergabe ein Rest: Niemand soll Tage später ein Dokument aufgehen sehen.
const UEBERGABE_GILT: Duration = Duration::from_secs(60);

/// Ein zweiter Start legt die Pfade in die Wurzel der Werkstatt, bevor er anklopft
/// (`werkstatt/src/main.rs`). Der Ordner gehört dem Betreiber allein; es gibt keinen Port und keinen
/// Dienst. Die Datei entsteht unter vorläufigem Namen: Das laufende Publisher liest nie eine halbe.
pub fn uebergeben(wurzel: &Path, pfade: &[PathBuf]) -> std::io::Result<PathBuf> {
    let jetzt = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let ziel = wurzel.join(format!("{UEBERGABE}{jetzt:024}-{}", std::process::id()));
    let teil = wurzel.join(format!("werkstatt.teil-{}", std::process::id()));
    std::fs::write(&teil, pfade.iter().map(|p| als_bytes(p)).collect::<Vec<_>>().join(&0))?;
    std::fs::rename(&teil, &ziel).inspect_err(|_| { let _ = std::fs::remove_file(&teil); })?;
    Ok(ziel)
}

/// Holt ab, was zweite Starts übergeben haben, das älteste zuerst.
pub fn abholen(wurzel: &Path) -> Vec<PathBuf> {
    let Ok(ordner) = std::fs::read_dir(wurzel) else { return Vec::new() };
    let mut dateien: Vec<PathBuf> = ordner.flatten().filter(|e| e.file_name().to_string_lossy().starts_with(UEBERGABE)).map(|e| e.path()).collect();
    dateien.sort();
    let mut aus = Vec::new();
    for d in dateien {
        let frisch = std::fs::metadata(&d).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().unwrap_or_default() < UEBERGABE_GILT);
        let inhalt = std::fs::read(&d).unwrap_or_default();
        if std::fs::remove_file(&d).is_ok() && frisch { aus.extend(inhalt.split(|b| *b == 0).filter(|b| !b.is_empty()).map(aus_bytes).filter(|p| p.is_absolute())); }
    }
    aus
}

// Ein Pfad muss unter Linux kein UTF-8 sein; er geht deshalb Byte für Byte hin und zurück.
#[cfg(unix)]
fn als_bytes(p: &Path) -> Vec<u8> { std::os::unix::ffi::OsStrExt::as_bytes(p.as_os_str()).to_vec() }
#[cfg(unix)]
fn aus_bytes(b: &[u8]) -> PathBuf { PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b)) }
#[cfg(not(unix))]
fn als_bytes(p: &Path) -> Vec<u8> { p.to_string_lossy().into_owned().into_bytes() }
#[cfg(not(unix))]
fn aus_bytes(b: &[u8]) -> PathBuf { PathBuf::from(String::from_utf8_lossy(b).into_owned()) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfade_aus_dem_aufruf() {
        let d = tempfile::tempdir().unwrap();
        let brief = d.path().join("Brief an Kim.docx");
        let adresse = reqwest::Url::from_file_path(&brief).unwrap().to_string();
        assert!(adresse.contains("%20"), "{adresse}");
        let a = ["--hidden", "", &brief.display().to_string(), &adresse, "file://fremd.example.org/x.docx", "x.odt"].map(OsString::from);
        let pfade = aus_aufruf(a.into_iter());
        // Ein fremder Rechner ist unter Windows ein Netzlaufwerk, sonst kein Pfad.
        let pfade: Vec<_> = pfade.into_iter().filter(|p| !p.to_string_lossy().contains("fremd")).collect();
        assert_eq!(pfade, [brief.clone(), brief, std::env::current_dir().unwrap().join("x.odt")]);
    }

    #[test]
    fn uebergabe_an_das_laufende_publisher() {
        let d = tempfile::tempdir().unwrap();
        let pfade = [d.path().join("Größe 1.docx"), d.path().join("b.doc")];
        uebergeben(d.path(), &pfade).unwrap();
        uebergeben(d.path(), &pfade[1..]).unwrap();
        assert_eq!(abholen(d.path()), [pfade[0].clone(), pfade[1].clone(), pfade[1].clone()], "in ihrer Reihenfolge");
        assert_eq!(abholen(d.path()), Vec::<PathBuf>::new(), "jede Übergabe gilt einmal");
        // Ein Rest von früher verschwindet, ohne dass etwas aufgeht.
        let alt = uebergeben(d.path(), &pfade).unwrap();
        std::fs::File::options().write(true).open(&alt).unwrap().set_modified(SystemTime::now() - Duration::from_secs(120)).unwrap();
        assert_eq!(abholen(d.path()), Vec::<PathBuf>::new());
        assert!(std::fs::read_dir(d.path()).unwrap().next().is_none(), "nichts bleibt liegen");
    }

    #[cfg(unix)]
    #[test]
    fn pfad_ohne_utf8() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"Gr\xf6\xdfe.doc"));
        uebergeben(d.path(), std::slice::from_ref(&p)).unwrap();
        assert_eq!(abholen(d.path()), [p]);
    }
}
