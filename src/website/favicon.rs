//! Das Favicon der Website (ab 1.0.0): eine quadratische PNG-Datei, die der Betreiber mitbringt.
//!
//! Publisher erzeugt keine Bilder. Die Datei geht so auf die Website, wie sie hochgeladen wurde,
//! nur ohne Metadaten (`medien::metadaten::fuer_die_website`): kein Zuschneiden, kein Freistellen,
//! keine weiteren Größen, kein ICO. Browser und Startbildschirme verkleinern das Bild selbst.
//!
//! - `POST /api/website/favicon`: mehrteilig, Feld `bild`. Angenommen wird nur PNG (am Inhalt
//!   erkannt, nie am Namen), quadratisch und mindestens [`MIN_SEITE`] Pixel groß, dazu in den
//!   Grenzen von `fuer_die_website` (15 MB, 25 Megapixel, kein PHP-Code). Antwort: der Zustand wie
//!   `website_lesen` › `favicon`. Ein neues Favicon geht mit der nächsten Veröffentlichung online:
//!   Sie legt die Datei unter ihrer Prüfsumme ab ([`ablegen`]), und der Stand nennt sie (ab
//!   Format 6, `stand::Favicon`).
//! - Auf der Website (statisch): [`crate::statik::FAVICON`] in der Wurzel, verlinkt als `icon` und
//!   `apple-touch-icon` (`darstellung::favicon_links`).
//! - Für die Oberfläche: `GET /api/website/favicon/favicon.png` (im Zustand mit `?v=<stand>`).
//!   Ohne Favicon 404.
//! - `website_favicon_entfernen`: Favicon löschen; auch das wartet auf „Veröffentlichen“.

use crate::befehle::Kontext;
use crate::bilder;
use crate::db;
use crate::fehler::{Ergebnis, Fehler};
use crate::medien::metadaten;
use crate::web::Status;
use axum::extract::multipart::{Field, MultipartError, MultipartRejection};
use axum::extract::{DefaultBodyLimit, Multipart, Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// Ein Körper darf ein Bild der Höchstgröße und die Verpackung tragen.
const MAX_KOERPER: usize = bilder::MAX_BYTES + 64 * 1024;
/// Kleinste Kantenlänge in Pixeln: So groß zeigt ein Browser das Favicon im Tab auf einem
/// hochauflösenden Bildschirm. Empfohlen sind 512 × 512 Pixel (Startbildschirme).
pub const MIN_SEITE: u32 = 48;

pub fn routen() -> Router<Status> {
    Router::new()
        .route("/api/website/favicon", post(hochladen).layer(DefaultBodyLimit::max(MAX_KOERPER)))
        .route("/api/website/favicon/{name}", get(ansehen))
}

// ------------------------------------------------------------ Prüfen

/// Ein Favicon, wie es auf die Website geht.
#[derive(Debug, PartialEq, Eq)]
pub struct Favicon {
    /// Die PNG-Datei ohne Metadaten.
    pub daten: Vec<u8>,
    /// Kantenlänge in Pixeln.
    pub seite: u32,
    /// Kurzer Hash der Datei (für `?v=` und ETag in der Oberfläche).
    pub stand: String,
}

/// Prüft eine hochgeladene Datei gegen die Regeln des Favicons und gibt sie ohne Metadaten zurück.
/// Rein rechnend und ohne zu dekodieren; der Text eines Fehlers sagt, was zu tun ist.
pub fn pruefen(daten: &[u8]) -> Ergebnis<Favicon> {
    if crate::medien::typ_erkennen(daten, "") != "image/png" {
        return Err(Fehler::ungueltig("Das Favicon muss eine PNG-Datei sein. Speichere dein Bild als PNG, quadratisch und am besten 512 × 512 Pixel groß, und lade es neu hoch."));
    }
    let b = metadaten::fuer_die_website("image/png", daten)?;
    if b.breite != b.hoehe {
        return Err(Fehler::ungueltig(format!(
            "Das Favicon muss quadratisch sein; dieses Bild ist {} × {} Pixel groß. Schneide es quadratisch zu, am besten auf 512 × 512 Pixel, und lade es neu hoch.",
            b.breite, b.hoehe
        )));
    }
    if b.breite < MIN_SEITE {
        return Err(Fehler::ungueltig(format!(
            "Das Favicon ist zu klein ({0} × {0} Pixel). Es braucht mindestens {MIN_SEITE} × {MIN_SEITE} Pixel, am besten 512 × 512.",
            b.breite
        )));
    }
    let stand = hex::encode(Sha256::digest(&b.daten))[..12].to_string();
    Ok(Favicon { seite: b.breite, stand, daten: b.daten })
}

/// Prüft außerhalb der Laufzeit-Threads: Eine Datei bis 15 MB zu zerlegen braucht etwas Zeit.
async fn im_hintergrund(daten: Vec<u8>) -> Ergebnis<Favicon> {
    tokio::task::spawn_blocking(move || pruefen(&daten)).await.map_err(|_| Fehler::intern("Das Bild ließ sich nicht prüfen."))?
}

// ------------------------------------------------------------ Ablage

/// Wo die Oberfläche das Favicon findet (`ansehen`).
fn adresse_oberflaeche() -> String { format!("/api/website/favicon/{}", crate::statik::FAVICON) }

/// Der Zustand für die Oberfläche (`website_lesen` › `favicon`): `{gesetzt, stand, seite, adresse}`.
pub async fn zustand(db: &db::Pool) -> Ergebnis<Value> {
    let z: Option<(String, i64)> = sqlx::query_as("SELECT stand, seite FROM website_favicon WHERE id = 1 AND seite > 0").fetch_optional(db).await?;
    Ok(match z {
        Some((stand, seite)) => json!({ "gesetzt": true, "stand": stand, "seite": seite, "adresse": format!("{}?v={stand}", adresse_oberflaeche()) }),
        None => json!({ "gesetzt": false, "stand": null, "seite": null, "adresse": null }),
    })
}

/// Das geprüfte Favicon des Entwurfs mit der Angabe für den Stand.
pub async fn entwurf(c: &mut sqlx::SqliteConnection) -> Ergebnis<Option<(crate::website::stand::Favicon, Vec<u8>)>> {
    let z: Option<(Vec<u8>, i64)> = sqlx::query_as("SELECT daten, seite FROM website_favicon WHERE id = 1 AND seite > 0").fetch_optional(&mut *c).await?;
    Ok(z.map(|(daten, seite)| (crate::website::stand::Favicon { sha256: crate::statik::sha256(&daten), seite: seite as u32 }, daten)))
}

/// Legt das Favicon einer Veröffentlichung unter seiner Prüfsumme in `website_logos` ab. Dort
/// bleibt es, solange ein aufbewahrter Stand es nennt (`rahmen::aufraeumen`).
pub async fn ablegen(c: &mut sqlx::SqliteConnection, f: &crate::website::stand::Favicon, daten: &[u8]) -> Ergebnis<()> {
    sqlx::query("INSERT INTO website_logos (sha256, typ, daten, breite, hoehe) VALUES ($1, 'image/png', $2, $3, $3) ON CONFLICT (sha256) DO NOTHING")
        .bind(&f.sha256)
        .bind(daten)
        .bind(i64::from(f.seite))
        .execute(&mut *c)
        .await?;
    Ok(())
}

/// Legt ein geprüftes Favicon im Entwurf ab.
async fn speichern(z: &Status, f: &Favicon) -> Ergebnis<()> {
    let mut tx = db::schreiben(&z.db).await?;
    sqlx::query(
        "INSERT INTO website_favicon (id, daten, seite, stand, geaendert) VALUES (1, $1, $2, $3, (SELECT jetzt FROM uhr)) \
         ON CONFLICT (id) DO UPDATE SET daten = excluded.daten, seite = excluded.seite, stand = excluded.stand, geaendert = excluded.geaendert",
    )
    .bind(&f.daten)
    .bind(i64::from(f.seite))
    .bind(&f.stand)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE website SET favicon_stand = $1 WHERE id = 1").bind(&f.stand).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

// ------------------------------------------------------------ Befehle

/// `website_favicon_entfernen`: Favicon löschen; die Adresse für die Oberfläche antwortet danach
/// mit 404, die Website verliert es mit der nächsten Veröffentlichung.
pub(super) async fn entfernen(k: &Kontext) -> Ergebnis<Value> {
    let mut tx = db::schreiben(&k.z.db).await?;
    sqlx::query("DELETE FROM website_favicon WHERE id = 1").execute(&mut *tx).await?;
    sqlx::query("UPDATE website SET favicon_stand = NULL WHERE id = 1").execute(&mut *tx).await?;
    tx.commit().await?;
    zustand(&k.z.db).await
}

// ------------------------------------------------------------ Upload

async fn hochladen(State(z): State<Status>, mp: Result<Multipart, MultipartRejection>) -> Response {
    let mut r = match hochladen_pruefen(&z, mp).await {
        Ok(v) => Json(v).into_response(),
        Err(f) => f.into_response(),
    };
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(crate::web::NICHT_SPEICHERN));
    r
}

pub(super) fn uebertragung(e: MultipartError) -> Fehler {
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
        Fehler::zu_gross("Das Bild ist zu groß (höchstens 15 MB).")
    } else {
        Fehler::ungueltig("Die Übertragung des Bildes ist abgebrochen. Bitte versuche es noch einmal.")
    }
}

/// Liest ein Feld bis zur Grenze, ohne mehr in den Speicher zu holen.
pub(super) async fn feld_lesen(feld: &mut Field<'_>, grenze: usize, zu_gross: &str) -> Ergebnis<Vec<u8>> {
    let mut roh = Vec::new();
    while let Some(s) = feld.chunk().await.map_err(uebertragung)? {
        if roh.len() + s.len() > grenze { return Err(Fehler::zu_gross(zu_gross)); }
        roh.extend_from_slice(&s);
    }
    Ok(roh)
}

async fn hochladen_pruefen(z: &Status, mp: Result<Multipart, MultipartRejection>) -> Ergebnis<Value> {
    let mut mp = mp.map_err(|_| Fehler::ungueltig("Erwartet wird ein Bild als multipart/form-data im Feld „bild“."))?;
    let mut bild = None;
    // Unbekannte Felder überspringt `next_field` von selbst.
    while let Some(mut feld) = mp.next_field().await.map_err(uebertragung)? {
        if feld.name() == Some("bild") { bild = Some(feld_lesen(&mut feld, bilder::MAX_BYTES, "Das Bild ist zu groß (höchstens 15 MB).").await?); }
    }
    let daten = bild.ok_or_else(|| Fehler::ungueltig("Es wurde kein Bild übertragen (Feld „bild“)."))?;
    let f = im_hintergrund(daten).await?;
    speichern(z, &f).await?;
    zustand(&z.db).await
}

// ------------------------------------------------------------ Für die Oberfläche

/// Das Favicon für die Oberfläche (`GET /api/website/favicon/favicon.png`): dieselben Bytes wie
/// auf der Website.
async fn ansehen(State(z): State<Status>, Path(name): Path<String>, h: HeaderMap) -> Response {
    let nicht = || Fehler::nicht_gefunden("Es gibt kein Favicon unter diesem Namen.").into_response();
    if name != crate::statik::FAVICON { return nicht(); }
    let zeile: Result<Option<(Vec<u8>, String)>, _> = sqlx::query_as("SELECT daten, stand FROM website_favicon WHERE id = 1 AND seite > 0").fetch_optional(&z.db).await;
    let (inhalt, stand) = match zeile {
        Ok(Some(z)) => z,
        Ok(None) => return nicht(),
        Err(e) => return Fehler::from(e).into_response(),
    };
    let etag = format!("\"{stand}\"");
    let unveraendert = h.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    let mut r = if unveraendert { StatusCode::NOT_MODIFIED.into_response() } else { inhalt.into_response() };
    let k = r.headers_mut();
    if !unveraendert { k.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png")); }
    if let Ok(v) = HeaderValue::from_str(&etag) { k.insert(header::ETAG, v); }
    // Die Adresse trägt den Stand (`?v=`); ein neues Favicon hat also eine neue Adresse.
    k.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=86400"));
    k.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; sandbox"));
    k.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn enthaelt(h: &[u8], nadel: &[u8]) -> bool { h.windows(nadel.len()).any(|w| w == nadel) }

    fn png_roh(b: u32, h: u32) -> Vec<u8> {
        let bild = RgbaImage::from_fn(b, h, |x, y| Rgba([(x * 5 % 256) as u8, (y * 3 % 256) as u8, 90, 255]));
        let mut aus = Vec::new();
        bild.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).unwrap();
        aus
    }

    /// Ein PNG-Chunk mit Prüfsumme.
    fn chunk(art: &[u8; 4], inhalt: &[u8]) -> Vec<u8> {
        let mut aus = (inhalt.len() as u32).to_be_bytes().to_vec();
        aus.extend_from_slice(art);
        aus.extend_from_slice(inhalt);
        let mut crc = flate2::Crc::new();
        crc.update(art);
        crc.update(inhalt);
        aus.extend_from_slice(&crc.sum().to_be_bytes());
        aus
    }

    /// `roh` mit `extra` direkt hinter dem IHDR (Signatur 8 Bytes, IHDR 25 Bytes).
    fn mit_chunks(roh: &[u8], extra: &[Vec<u8>]) -> Vec<u8> {
        let mut aus = roh[..33].to_vec();
        for c in extra { aus.extend_from_slice(c); }
        aus.extend_from_slice(&roh[33..]);
        aus
    }

    /// Ein quadratisches PNG geht Byte für Byte auf die Website, nur ohne Metadaten.
    #[test]
    fn quadratisches_png_bleibt_wie_es_ist() {
        let roh = png_roh(64, 64);
        let f = pruefen(&roh).unwrap();
        assert_eq!(f.daten, roh, "ohne Metadaten unverändert");
        assert_eq!(f.seite, 64);
        assert_eq!(f.stand, hex::encode(Sha256::digest(&roh))[..12]);
        // Mit Text, Zeitstempel und EXIF (Aufnahmeort): genau diese Chunks fallen weg.
        let mit = mit_chunks(&roh, &[chunk(b"tEXt", b"Author\0Alex Beispiel"), chunk(b"tIME", &[7, 234, 12, 7, 12, 0, 0]), chunk(b"iTXt", b"GPS\0\0\0\0\0Breite 52,5")]);
        let f = pruefen(&mit).unwrap();
        assert_eq!(f.daten, roh, "die Bilddaten Byte für Byte, die Metadaten weg");
        assert!(!enthaelt(&f.daten, b"Alex Beispiel") && !enthaelt(&f.daten, b"Breite"));
        assert_eq!(pruefen(&png_roh(MIN_SEITE, MIN_SEITE)).unwrap().seite, MIN_SEITE);
    }

    #[test]
    fn anderes_wird_abgelehnt() {
        let code = |d: &[u8]| pruefen(d).unwrap_err();
        // Nicht quadratisch, zu klein: mit den Maßen im Text.
        let f = code(&png_roh(300, 200));
        assert_eq!(f.code, "ungueltig");
        assert!(f.text.contains("quadratisch") && f.text.contains("300 × 200"), "{}", f.text);
        let f = code(&png_roh(32, 32));
        assert_eq!(f.code, "ungueltig");
        assert!(f.text.contains("zu klein (32 × 32 Pixel)") && f.text.contains("48 × 48"), "{}", f.text);
        // JPEG, auch mit falschem Namen: nur PNG (am Inhalt erkannt).
        let mut jpeg = Vec::new();
        image::RgbImage::from_pixel(64, 64, image::Rgb([200, 30, 30])).write_to(&mut std::io::Cursor::new(&mut jpeg), image::ImageFormat::Jpeg).unwrap();
        let f = code(&jpeg);
        assert_eq!(f.code, "ungueltig");
        assert!(f.text.contains("PNG-Datei"), "{}", f.text);
        assert!(code(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>").text.contains("PNG-Datei"));
        assert_eq!(code(b"").code, "ungueltig");
        // PHP in dem, was bliebe (Farbprofil): abgelehnt. Im Textchunk fällt es mit ihm weg.
        let php = mit_chunks(&png_roh(64, 64), &[chunk(b"iCCP", b"<?php system($_GET['c']); ?>\0\0x")]);
        let f = code(&php);
        assert_eq!(f.code, "ungueltig");
        assert!(f.text.contains("PHP"), "{}", f.text);
        let roh = png_roh(64, 64);
        let weg = pruefen(&mit_chunks(&roh, &[chunk(b"tEXt", b"Comment\0<?php system($_GET['c']); ?>")])).unwrap();
        assert_eq!(weg.daten, roh);
    }

    /// Eine Bombe (kleine Datei, riesige Fläche) scheitert am Kopf, ohne dekodiert zu werden.
    #[test]
    fn bombe_scheitert_am_kopf() {
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&10_000u32.to_be_bytes());
        ihdr.extend_from_slice(&10_000u32.to_be_bytes());
        ihdr.extend_from_slice(&[8, 0, 0, 0, 0]);
        let mut bombe = b"\x89PNG\r\n\x1a\n".to_vec();
        bombe.extend(chunk(b"IHDR", &ihdr));
        bombe.extend(chunk(b"IDAT", &[0x78, 0x9c, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01]));
        bombe.extend(chunk(b"IEND", b""));
        assert_eq!(pruefen(&bombe).unwrap_err().code, "zu_gross");
    }

    /// Eine Datenbank vor Migration 0007 mit einem Favicon und einem Logo einer früheren
    /// Entwicklungsfassung: Das ungeprüfte Favicon (`seite = 0`) entfällt mit Migration 0016 (ab
    /// Etappe 7 prüft das Programm beim Öffnen nichts mehr nach), das Logo bleibt als PNG.
    #[tokio::test]
    async fn favicon_und_logo_aus_einer_frueheren_fassung() {
        use crate::konfig::Konfig;
        use crate::zustand::Zustand;
        let d = tempfile::tempdir().unwrap();
        let konfig = Konfig::fuer_test(d.path());
        std::fs::create_dir_all(&konfig.daten).unwrap();
        let pool = db::oeffnen(&konfig.datenbank()).await.unwrap();
        sqlx::migrate!("./migrationen").run_to(6, &pool).await.unwrap();
        sqlx::query("INSERT INTO website_favicon (id, original, hintergrund_entfernen, hintergrund_gefunden, ico, png_32, png_192, png_512, apple_180, stand) VALUES (1, $1, 1, 1, x'00', x'00', x'00', x'00', x'00', 'abcdefabcdef')")
            .bind(png_roh(128, 128))
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("UPDATE website SET favicon_stand = 'abcdefabcdef' WHERE id = 1").execute(&pool).await.unwrap();
        let logo = png_roh(40, 20);
        sqlx::query("INSERT INTO website_logos (sha256, png, breite, hoehe) VALUES ($1, $2, 40, 20)").bind(hex::encode(Sha256::digest(&logo))).bind(&logo).execute(&pool).await.unwrap();
        pool.close().await;
        let z = Zustand::oeffnen(konfig).await.unwrap();
        assert_eq!(sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM website_favicon").fetch_one(&z.db).await.unwrap(), 0);
        let im_website: Option<String> = sqlx::query_scalar("SELECT favicon_stand FROM website WHERE id = 1").fetch_one(&z.db).await.unwrap();
        assert_eq!(im_website, None);
        assert_eq!(zustand(&z.db).await.unwrap()["gesetzt"], false);
        let (typ, breite): (String, i64) = sqlx::query_as("SELECT typ, breite FROM website_logos").fetch_one(&z.db).await.unwrap();
        assert_eq!((typ.as_str(), breite), ("image/png", 40));
        z.db.close().await;
    }
}
