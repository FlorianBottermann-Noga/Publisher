//! Die Website als Paket zum Herunterladen (ZIP), für Anbieter ohne SFTP wie Cloudflare Pages oder
//! Netlify: Man zieht die Datei dort hinein. Der Inhalt ist der Web-Ordner der neuesten
//! Veröffentlichung, wie [`super::erzeugen`] ihn baut, mit zwei Unterschieden zum Webspace:
//!
//! - **HTTPS ist immer erzwungen** wie auf dem Webspace, ohne dass die Werkstatt es dort prüfen könnte: `.htaccess` leitet auf
//!   HTTPS um und setzt HSTS (Apache, LiteSpeed), [`KOEPFE`] setzt dieselben Köpfe samt HSTS für
//!   Anbieter, die diese Datei lesen; Cloudflare Pages leitet HTTP ohnehin auf HTTPS. Jede Seite
//!   trägt `upgrade-insecure-requests`.
//! - **Kein Briefkasten:** Ohne PHP nimmt das Formular keine Nachrichten an; an seiner Stelle steht
//!   der Hinweis wie vor dem Einrichten des Webspace.
//!
//! Mit Passwort für die ganze Website gibt es kein Paket: Das Passwort verlangt der Webserver über
//! `.htpasswd` außerhalb des Web-Ordners, das kann ein Paket nicht mitbringen, und die Website ginge
//! offen hinaus. Geschützte Beiträge und Seiten gehen wie immer nur verschlüsselt hinaus.
//!
//! Das ZIP speichert die Dateien ungepackt (Bilder und Schriften sind es schon) mit der Zeit der
//! Veröffentlichung, ohne ZIP64: gleiche Veröffentlichung, gleiche Bytes.

use super::{erzeugen, htaccess, Ausgabe, Datei, Inhalt, Webspace};
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use crate::zeit::Zeitpunkt;
use axum::body::Body;
use axum::extract::State;
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde_json::json;
use std::borrow::Cow;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Die Datei mit den Köpfen für Cloudflare Pages und Netlify; ausgeliefert wird sie dort nicht.
pub const KOEPFE: &str = "_headers";
/// Was Cloudflare Pages beim Hineinziehen höchstens als eine Datei nimmt.
const CF_GROESSE: u64 = 25 * 1024 * 1024;

/// Was im Paket steht, für die Antwort an die Oberfläche.
pub struct Paket {
    /// Vorschlag für den Namen: `<adresse>-<JJJJ-MM-TT>.zip` mit Adresse und Tag der Veröffentlichung.
    pub dateiname: String,
    pub dateien: usize,
    /// Dateien über 25 MiB: Cloudflare Pages nimmt sie beim Hineinziehen nicht an (wie mehr als
    /// 1000 Dateien; beides sagt die Oberfläche).
    pub zu_gross: Vec<String>,
}

/// Wohin das Paket geht.
enum Ziel {
    Datei(PathBuf),
    Speicher,
}

pub fn routen() -> Router<Status> { Router::new().route("/api/website/paket", get(herunterladen)) }

/// Prüft, ob es ein Paket geben kann, und nennt seinen Namen, bevor der Dialog erscheint.
pub async fn dateiname(z: &Status) -> Ergebnis<String> {
    let (_, erstellt, stand) = crate::website::letzter_stand(z).await?.ok_or_else(|| Fehler::konflikt("Es gibt noch keine Veröffentlichung. Veröffentliche zuerst; das Paket zeigt die letzte."))?;
    let zugriff: String = sqlx::query_scalar("SELECT zugriff FROM website WHERE id = 1").fetch_one(&z.db).await?;
    if zugriff != "oeffentlich" { return Err(mit_passwort()); }
    let name: String = stand.website.adresse.trim().chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '-' }).collect();
    let name = name.trim_matches(|c| c == '.' || c == '-');
    Ok(format!("{}-{}.zip", if name.is_empty() { "website" } else { name }, &erstellt.rfc3339()[..10]))
}

fn mit_passwort() -> Fehler {
    Fehler::konflikt("Die ganze Website hat ein Passwort. Das verlangt der Webserver, und ein Paket kann es nicht mitbringen: Die Website ginge offen hinaus. Übertrage sie per SFTP auf deinen Webspace, oder nimm das Passwort unter Website › Angaben heraus.")
        .mit_details(json!({ "grund": "passwort" }))
}

/// Schreibt das Paket der neuesten Veröffentlichung nach `ziel`.
pub async fn speichern(z: &Status, ziel: &Path) -> Ergebnis<Paket> { Ok(bauen(z, Ziel::Datei(ziel.to_path_buf())).await?.0) }

/// Baut das Paket der neuesten Veröffentlichung, unter der Sperre der öffentlichen Ablage (deren
/// Bilder es liest), zur Zeit des Rechners wie der Bau (geplante Beiträge).
async fn bauen(z: &Status, ziel: Ziel) -> Ergebnis<(Paket, Option<Vec<u8>>)> {
    let dateiname = dateiname(z).await?;
    let _sperre = crate::website::ablage_sperren(z).await;
    let (nummer, erstellt, stand) = crate::website::letzter_stand(z).await?.ok_or_else(|| Fehler::konflikt("Es gibt noch keine Veröffentlichung."))?;
    let website = crate::werkstatt::website_id(&z.db).await?.ok_or_else(|| Fehler::konflikt("Diese Website hat noch keine feste Kennung; öffne sie in Publisher."))?;
    let plan = crate::website::geplant::plan(z, &stand, erstellt, Zeitpunkt::jetzt()).await?;
    let schluessel = super::standschluessel(z, website).await?;
    let (mut e, _) = super::eingabe_laden(z, nummer, erstellt, stand, website, &plan).await?;
    if !e.offen { return Err(mit_passwort()); }
    e.webspace = Webspace { htpasswd: None, briefkasten: false };
    e.briefkasten = None;
    let speicher = matches!(ziel, Ziel::Speicher);
    tokio::task::spawn_blocking(move || -> Ergebnis<(Paket, Option<Vec<u8>>)> {
        let a = erzeugen(&e, &schluessel)?;
        let rahmen: Vec<&str> = a.rahmen.iter().map(String::as_str).collect();
        let koepfe = htaccess::koepfe(&rahmen);
        let dateien = a.web.len() + 1;
        if speicher && a.web.values().map(|d| d.groesse).sum::<u64>() > crate::web::ANTWORT_GRENZE as u64 {
            return Err(Fehler::zu_gross("Die Website ist zu groß für einen Download über den Link. Speichere das Paket im Programmfenster."));
        }
        let zu_gross = a.web.iter().filter(|(_, d)| d.groesse > CF_GROESSE).map(|(p, _)| p.clone()).collect();
        let paket = Paket { dateiname, dateien, zu_gross };
        match ziel {
            Ziel::Datei(p) => {
                let f = std::fs::File::create(&p)?;
                zip(std::io::BufWriter::new(f), &a, &koepfe, erstellt)?.into_inner().map_err(|f| f.into_error())?.sync_all()?;
                Ok((paket, None))
            }
            Ziel::Speicher => Ok((paket, Some(zip(Vec::new(), &a, &koepfe, erstellt)?))),
        }
    })
    .await
    .map_err(|f| Fehler::intern(format!("Paket abgebrochen: {f}")))?
}

/// `GET /api/website/paket`: das Paket als Download, ohne Programmfenster (Prüfserver, Browser).
/// Im Programmfenster speichert die Hülle es über den Dialog (`werkstatt_website_herunterladen`),
/// denn die Web-Engine hielte jede Antwort ganz im Speicher.
async fn herunterladen(State(z): State<Status>) -> Response {
    match bauen(&z, Ziel::Speicher).await {
        Ok((p, Some(b))) => {
            let mut r = Response::new(Body::from(b));
            let k = r.headers_mut();
            k.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/zip"));
            k.insert(header::CACHE_CONTROL, HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
            if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", p.dateiname)) { k.insert(header::CONTENT_DISPOSITION, v); }
            r
        }
        Ok((_, None)) => Fehler::intern("Kein Paket.").into_response(),
        Err(f) => f.into_response(),
    }
}

/// Speichert das Paket dorthin, wo der Betreiber es im Dialog „Speichern unter“ wählt; erst unter
/// einem vorläufigen Namen daneben, dann umbenannt, wie eine Sicherung (`huelle`).
pub async fn speichern_mit(h: &dyn crate::huelle::Huelle, z: &Status) -> Ergebnis<serde_json::Value> {
    let name = dateiname(z).await?;
    let Some(ziel) = h.speichern_unter(&name).await else { return Ok(json!({ "gespeichert": null })) };
    let mut teil = ziel.clone().into_os_string();
    teil.push(".publisher-teil");
    let teil = PathBuf::from(teil);
    let p = match speichern(z, &teil).await {
        Ok(p) => p,
        Err(f) => {
            let _ = tokio::fs::remove_file(&teil).await;
            return Err(f);
        }
    };
    if let Err(f) = tokio::fs::rename(&teil, &ziel).await {
        let _ = tokio::fs::remove_file(&teil).await;
        tracing::warn!("Paket speichern: {f}");
        return Err(Fehler::intern("Das Paket ließ sich dort nicht speichern. Wähle einen anderen Ort mit genug Platz."));
    }
    Ok(json!({ "gespeichert": ziel.display().to_string(), "dateien": p.dateien, "zuGross": p.zu_gross }))
}

/// Die Bytes einer Datei; aus der Ablage mit nachgerechneter Prüfsumme.
fn bytes(d: &Datei) -> Ergebnis<Cow<'_, [u8]>> {
    match &d.inhalt {
        Inhalt::Bytes(b) => Ok(Cow::Borrowed(b)),
        Inhalt::Ablage(q) => {
            let b = std::fs::read(q)?;
            if b.len() as u64 != d.groesse || super::sha256(&b) != d.sha256 {
                return Err(Fehler::intern(format!("Eine Datei der öffentlichen Ablage hat sich verändert ({}). Veröffentliche neu.", q.display())));
            }
            Ok(Cow::Owned(b))
        }
    }
}

/// Das ZIP: jede Datei des Web-Ordners und [`KOEPFE`], ungepackt, Namen in UTF-8.
fn zip<W: Write>(w: W, a: &Ausgabe, koepfe: &str, zeit: Zeitpunkt) -> Ergebnis<W> {
    let mut z = Zip { w, pos: 0, verzeichnis: Vec::new(), anzahl: 0, zeit: dos_zeit(zeit) };
    z.datei(KOEPFE, koepfe.as_bytes())?;
    for (pfad, d) in &a.web { z.datei(pfad, &bytes(d)?)?; }
    z.ende()
}

/// Zeit und Tag im Format von MS-DOS, wie ZIP sie führt (ab 1980, auf zwei Sekunden).
fn dos_zeit(t: Zeitpunkt) -> [u16; 2] {
    let jahr = t.jahr().clamp(1980, 2107) as u16;
    [((t.stunde() as u16) << 11) | ((t.minute() as u16) << 5) | (t.sekunde() as u16 / 2), ((jahr - 1980) << 9) | ((t.monat() as u16) << 5) | t.tag() as u16]
}

struct Zip<W: Write> {
    w: W,
    pos: u64,
    verzeichnis: Vec<u8>,
    anzahl: u16,
    zeit: [u16; 2],
}

fn zu_gross() -> Fehler { Fehler::zu_gross("Die Website ist zu groß für ein Paket (höchstens 4 GiB und 65 535 Dateien). Übertrage sie per SFTP auf deinen Webspace.") }

impl<W: Write> Zip<W> {
    fn datei(&mut self, name: &str, b: &[u8]) -> Ergebnis<()> {
        let groesse = u32::try_from(b.len()).map_err(|_| zu_gross())?;
        let start = u32::try_from(self.pos).map_err(|_| zu_gross())?;
        self.anzahl = self.anzahl.checked_add(1).ok_or_else(zu_gross)?;
        let mut crc = flate2::Crc::new();
        crc.update(b);
        let name = name.as_bytes();
        // Version 2.0, Namen in UTF-8 (Bit 11), ungepackt; dann Zeit, Tag, CRC-32, Größen, Namenslänge, keine Zusätze.
        let mut kern = Vec::with_capacity(26);
        for v in [20, 0x0800, 0, self.zeit[0], self.zeit[1]] { kern.extend_from_slice(&u16::to_le_bytes(v)); }
        for v in [crc.sum(), groesse, groesse] { kern.extend_from_slice(&v.to_le_bytes()); }
        for v in [name.len() as u16, 0] { kern.extend_from_slice(&v.to_le_bytes()); }
        self.w.write_all(&0x0403_4b50u32.to_le_bytes())?;
        self.w.write_all(&kern)?;
        self.w.write_all(name)?;
        self.w.write_all(b)?;
        self.pos += 30 + name.len() as u64 + b.len() as u64;
        // Im Verzeichnis: erstellt mit 2.0, derselbe Kern, ohne Kommentar, Teil 0, ohne Attribute, wo die Datei beginnt.
        self.verzeichnis.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        self.verzeichnis.extend_from_slice(&20u16.to_le_bytes());
        self.verzeichnis.extend_from_slice(&kern);
        self.verzeichnis.extend_from_slice(&[0; 10]);
        self.verzeichnis.extend_from_slice(&start.to_le_bytes());
        self.verzeichnis.extend_from_slice(name);
        Ok(())
    }

    fn ende(mut self) -> Ergebnis<W> {
        let start = u32::try_from(self.pos).map_err(|_| zu_gross())?;
        let laenge = u32::try_from(self.verzeichnis.len()).map_err(|_| zu_gross())?;
        self.w.write_all(&self.verzeichnis)?;
        self.w.write_all(&0x0605_4b50u32.to_le_bytes())?;
        for v in [0, 0, self.anzahl, self.anzahl] { self.w.write_all(&u16::to_le_bytes(v))?; }
        self.w.write_all(&laenge.to_le_bytes())?;
        self.w.write_all(&start.to_le_bytes())?;
        self.w.write_all(&[0, 0])?;
        self.w.flush()?;
        Ok(self.w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeit_im_format_von_ms_dos() {
        let t = Zeitpunkt::aus_utc(2026, 12, 9, 15, 37, 59).unwrap();
        assert_eq!(dos_zeit(t), [(15 << 11) | (37 << 5) | 29, (46 << 9) | (12 << 5) | 9]);
        assert_eq!(dos_zeit(Zeitpunkt::aus_utc(1970, 1, 1, 0, 0, 0).unwrap())[1] >> 9, 0, "vor 1980 gilt 1980");
    }

    #[test]
    fn zip_ohne_kompression() {
        let mut z = Zip { w: Vec::new(), pos: 0, verzeichnis: Vec::new(), anzahl: 0, zeit: [0, 33] };
        z.datei("a.txt", b"hallo").unwrap();
        z.datei("ordner/ü.html", b"").unwrap();
        let b = z.ende().unwrap();
        assert_eq!(&b[..4], b"PK\x03\x04");
        assert_eq!(u32::from_le_bytes(b[14..18].try_into().unwrap()), 0xb972_31d1, "CRC-32 von „hallo“");
        assert_eq!(&b[30..35], b"a.txt");
        assert_eq!(&b[35..40], b"hallo");
        let ende = &b[b.len() - 22..];
        assert_eq!(&ende[..4], b"PK\x05\x06");
        assert_eq!(u16::from_le_bytes([ende[10], ende[11]]), 2, "zwei Einträge");
        let start = u32::from_le_bytes(ende[16..20].try_into().unwrap()) as usize;
        assert_eq!(&b[start..start + 4], b"PK\x01\x02");
        assert_eq!(u16::from_le_bytes([b[start + 8], b[start + 9]]), 0x0800, "Namen in UTF-8");
    }
}
