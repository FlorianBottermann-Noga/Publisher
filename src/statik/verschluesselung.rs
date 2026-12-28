//! Verschlüsselte Beiträge und Seiten (E12, docs/UMBAU.md 12.2).
//!
//! Beim Setzen eines Passworts entstehen ein zufälliges Salz und
//! `K = PBKDF2-SHA-256(NFC(Passwort), Salz, 600 000)`. Salz und `K` liegen im Schlüsselbund unter
//! `<website>/inhalt-<id>` (id des Texts oder der Seite, 32 Hexziffern), das Passwort nirgends. Die Datenbank sagt
//! nur, dass ein Inhalt geschützt ist (`texte.website_schutz`; Seiten sind ab Etappe 2c Texte).
//!
//! Beim Bau wird der Inhalt einer Seite (das HTML im `<main>` und die Schlüssel seiner Bilder, als
//! JSON) mit AES-256-GCM verschlüsselt, mit den Zusatzdaten `publisher/1|<adresse>`:
//!
//! - `IV = HMAC-SHA-256(K, "iv|" + adresse + "|" + hex(SHA-256(klartext)))`, davon 12 Bytes. Gleiche
//!   Eingabe gibt so gleiche Bytes, anderer Inhalt einen anderen IV.
//! - Ein Bild nur geschützter Inhalte geht als eigene Datei hinaus: verschlüsselt mit
//!   `HMAC-SHA-256(K, "bild|" + sha)` als Schlüssel und `HMAC-SHA-256(K, "bild-iv|" + sha)` (12 Bytes)
//!   als IV, Zusatzdaten `publisher/1|bild`. Schlüssel und IV stehen im verschlüsselten Inhalt.
//!
//! Im Browser rechnet `themes/entschluesseln.js` dasselbe mit Web Crypto nach.

use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;
use zeroize::Zeroizing;

/// Runden von PBKDF2 (OWASP 2023 für PBKDF2-HMAC-SHA-256).
pub const RUNDEN: u32 = 600_000;
/// Mindestlänge eines Passworts (Zeichen, nicht Bytes).
pub const PASSWORT_MIN: usize = 12;
/// Obergrenze (Zeichen).
pub const PASSWORT_MAX: usize = 1024;
/// Format der Zusatzdaten und des Eintrags im Schlüsselbund.
const KENNUNG: &str = "publisher/1";

type HmacSha256 = Hmac<Sha256>;

fn b64(d: &[u8]) -> String { base64::engine::general_purpose::STANDARD.encode(d) }
fn b64_lesen(s: &str) -> Option<Vec<u8>> { base64::engine::general_purpose::STANDARD.decode(s).ok() }

/// Prüft ein Passwort für verschlüsselte Inhalte und die ganze Website: 12 bis 1024 Zeichen,
/// nicht nur Leerraum, keine Steuerzeichen.
pub fn passwort_regel(p: &str) -> Ergebnis<()> {
    let n = p.chars().count();
    let feld = || json!({ "feld": "passwort" });
    if p.trim().is_empty() || n < PASSWORT_MIN {
        return Err(Fehler::ungueltig(format!("Das Passwort braucht mindestens {PASSWORT_MIN} Zeichen.")).mit_details(feld()));
    }
    if n > PASSWORT_MAX {
        return Err(Fehler::ungueltig(format!("Das Passwort darf höchstens {PASSWORT_MAX} Zeichen lang sein.")).mit_details(feld()));
    }
    if p.chars().any(char::is_control) {
        return Err(Fehler::ungueltig("Das Passwort darf keine Steuerzeichen enthalten.").mit_details(feld()));
    }
    Ok(())
}

/// Der Schlüssel eines Inhalts: Salz, Runden und `K`.
pub struct Schluessel {
    salz: [u8; 16],
    runden: u32,
    k: Zeroizing<[u8; 32]>,
}

impl std::fmt::Debug for Schluessel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "Schluessel({})", self.fingerabdruck()) }
}

impl Schluessel {
    /// `K` aus dem Passwort (in NFC, damit dieselbe Eingabe auf jedem System dieselben Bytes gibt).
    /// Bewusst teuer; nur in `spawn_blocking` rufen.
    pub fn ableiten(passwort: &str, salz: [u8; 16], runden: u32) -> Schluessel {
        let p: Zeroizing<String> = Zeroizing::new(passwort.nfc().collect());
        let mut k = Zeroizing::new([0u8; 32]);
        pbkdf2::pbkdf2_hmac::<Sha256>(p.as_bytes(), &salz, runden, k.as_mut());
        Schluessel { salz, runden, k }
    }

    /// Ein neuer Schlüssel mit frischem Salz.
    pub fn neu(passwort: &str) -> Schluessel {
        use rand::RngCore;
        let mut salz = [0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut salz);
        Schluessel::ableiten(passwort, salz, RUNDEN)
    }

    pub fn salz(&self) -> &[u8; 16] { &self.salz }
    /// Das Salz in Base64, wie die Seite es trägt (`data-salz`).
    pub fn salz_b64(&self) -> String { b64(&self.salz) }
    pub fn runden(&self) -> u32 { self.runden }

    /// Erkennt einen anderen Schlüssel, ohne etwas über `K` zu sagen: Jedes Setzen eines Passworts
    /// zieht ein neues Salz.
    pub fn fingerabdruck(&self) -> String { hex::encode(&Sha256::digest(self.salz)[..8]) }

    fn hmac(&self, teile: &[&[u8]]) -> [u8; 32] {
        let mut m = <HmacSha256 as Mac>::new_from_slice(self.k.as_ref()).expect("HMAC nimmt jede Schlüssellänge");
        for t in teile { m.update(t); }
        m.finalize().into_bytes().into()
    }

    /// Für den Schlüsselbund: JSON mit Format, Salz, Runden und `K`. Ohne `json!`: Dessen Wert
    /// gäbe die Werkstatt frei, ohne `K` zu überschreiben. Der Puffer ist groß genug, damit er beim
    /// Schreiben nie umzieht und keine Kopie zurücklässt.
    fn eintrag(&self) -> Zeroizing<Vec<u8>> {
        use std::fmt::Write;
        let k = Zeroizing::new(b64(self.k.as_ref()));
        let mut text = Zeroizing::new(String::with_capacity(128 + k.len()));
        let _ = write!(text, r#"{{"format":1,"salz":"{}","runden":{},"k":"{}"}}"#, b64(&self.salz), self.runden, k.as_str());
        Zeroizing::new(std::mem::take(&mut *text).into_bytes())
    }

    fn aus_eintrag(roh: &[u8]) -> Option<Schluessel> {
        let v: Value = serde_json::from_slice(roh).ok()?;
        if v.get("format").and_then(Value::as_u64) != Some(1) { return None; }
        let salz: [u8; 16] = b64_lesen(v.get("salz")?.as_str()?)?.try_into().ok()?;
        let runden = u32::try_from(v.get("runden")?.as_u64()?).ok().filter(|r| *r >= 100_000)?;
        let roh_k = Zeroizing::new(b64_lesen(v.get("k")?.as_str()?)?);
        let k: [u8; 32] = roh_k.as_slice().try_into().ok()?;
        Some(Schluessel { salz, runden, k: Zeroizing::new(k) })
    }
}

/// Ein verschlüsselter Inhalt einer Seite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verschluesselt {
    pub iv: [u8; 12],
    pub daten: Vec<u8>,
}

impl Verschluesselt {
    pub fn iv_b64(&self) -> String { b64(&self.iv) }
    pub fn daten_b64(&self) -> String { b64(&self.daten) }
}

fn zusatz_inhalt(adresse: &str) -> String { format!("{KENNUNG}|{adresse}") }
const ZUSATZ_BILD: &str = "publisher/1|bild";

fn gcm(schluessel: &[u8; 32], iv: &[u8; 12], aad: &[u8], klartext: &[u8]) -> Vec<u8> {
    let c = Aes256Gcm::new_from_slice(schluessel).expect("32 Bytes");
    c.encrypt(Nonce::from_slice(iv), Payload { msg: klartext, aad }).expect("AES-GCM verschlüsselt jede Länge unter 64 GiB")
}

/// Verschlüsselt den Inhalt der Seite unter `adresse` (`/beitraege/x/`).
pub fn inhalt(k: &Schluessel, adresse: &str, klartext: &[u8]) -> Verschluesselt {
    let sha = hex::encode(Sha256::digest(klartext));
    let iv: [u8; 12] = k.hmac(&[b"iv|", adresse.as_bytes(), b"|", sha.as_bytes()])[..12].try_into().expect("12");
    let daten = gcm(&k.k, &iv, zusatz_inhalt(adresse).as_bytes(), klartext);
    Verschluesselt { iv, daten }
}

/// Entschlüsselt einen Inhalt (Gegenprobe und Tests; im Browser `entschluesseln.js`).
pub fn inhalt_oeffnen(k: &Schluessel, adresse: &str, v: &Verschluesselt) -> Option<Vec<u8>> {
    let c = Aes256Gcm::new_from_slice(k.k.as_ref()).ok()?;
    c.decrypt(Nonce::from_slice(&v.iv), Payload { msg: &v.daten, aad: zusatz_inhalt(adresse).as_bytes() }).ok()
}

/// Ein verschlüsseltes Bild und was der Inhalt braucht, um es zu öffnen.
pub struct Bild {
    pub schluessel: [u8; 32],
    pub iv: [u8; 12],
    pub daten: Vec<u8>,
}

/// Verschlüsselt ein Bild (`sha`: Prüfsumme der öffentlichen Kopie) für die Inhalte mit `k`.
pub fn bild(k: &Schluessel, sha: &str, bytes: &[u8]) -> Bild {
    let schluessel = k.hmac(&[b"bild|", sha.as_bytes()]);
    let iv: [u8; 12] = k.hmac(&[b"bild-iv|", sha.as_bytes()])[..12].try_into().expect("12");
    let daten = gcm(&schluessel, &iv, ZUSATZ_BILD.as_bytes(), bytes);
    Bild { schluessel, iv, daten }
}

/// Entschlüsselt ein Bild (Tests).
pub fn bild_oeffnen(schluessel: &[u8; 32], iv: &[u8; 12], daten: &[u8]) -> Option<Vec<u8>> {
    let c = Aes256Gcm::new_from_slice(schluessel).ok()?;
    c.decrypt(Nonce::from_slice(iv), Payload { msg: daten, aad: ZUSATZ_BILD.as_bytes() }).ok()
}

impl Bild {
    /// Was der verschlüsselte Inhalt über das Bild sagt.
    pub fn angabe(&self, datei: &str, typ: &str) -> Value { json!({ "datei": datei, "schluessel": b64(&self.schluessel), "iv": b64(&self.iv), "typ": typ }) }
}

// ------------------------------------------------------------ Schlüsselbund

/// Name des Eintrags im Schlüsselbund.
pub fn name(id: Uuid) -> String { format!("inhalt-{}", id.simple()) }

async fn website(z: &Status) -> Ergebnis<Uuid> {
    crate::werkstatt::website_id(&z.db).await?.ok_or_else(|| Fehler::intern("Die Website hat noch keine Kennung."))
}

/// Einstellung mit den Kennungen der Inhalte, für die ein Schlüssel im Schlüsselbund liegen kann
/// (JSON-Liste, ohne Geheimnis). Der Schlüsselbund lässt sich nicht durchsuchen; so findet das
/// Aufräumen (`statik::schluessel_aufraeumen`) jeden Schlüssel, auch den einer längst gelöschten
/// Seite.
pub const EINSTELLUNG_LISTE: &str = "statik.inhaltsschluessel";

/// Nimmt `id` in die Liste auf oder streicht sie, in einer Anweisung (ohne Lesen und Schreiben
/// dazwischen).
async fn vermerken(z: &Status, id: Uuid, da: bool) -> Ergebnis<()> {
    let sql = if da {
        "INSERT INTO einstellungen (schluessel, wert, geaendert) VALUES ($1, json_array($2), (SELECT jetzt FROM uhr)) \
         ON CONFLICT (schluessel) DO UPDATE SET geaendert = excluded.geaendert, \
         wert = (SELECT json_group_array(value) FROM (SELECT value FROM json_each(einstellungen.wert) WHERE value <> $2 UNION ALL SELECT $2))"
    } else {
        "UPDATE einstellungen SET geaendert = (SELECT jetzt FROM uhr), \
         wert = (SELECT json_group_array(value) FROM json_each(einstellungen.wert) WHERE value <> $2) WHERE schluessel = $1"
    };
    sqlx::query(sql).bind(EINSTELLUNG_LISTE).bind(id.hyphenated().to_string()).execute(&z.db).await?;
    Ok(())
}

/// Die Inhalte, für die ein Schlüssel im Schlüsselbund liegen kann.
pub async fn vermerkte(z: &Status) -> Ergebnis<Vec<Uuid>> {
    let liste = crate::db::einstellung(&z.db, EINSTELLUNG_LISTE).await?.unwrap_or(Value::Null);
    Ok(liste.as_array().map(|a| a.iter().filter_map(Value::as_str).filter_map(|s| Uuid::parse_str(s).ok()).collect()).unwrap_or_default())
}

/// Leitet aus `passwort` einen neuen Schlüssel ab (neben den Threads der Laufzeit) und legt ihn für
/// den Inhalt `id` in den Schlüsselbund; ein vorhandener wird ersetzt. Die Liste nennt ihn, bevor
/// er dort liegt.
pub async fn setzen(z: &Status, id: Uuid, passwort: &str) -> Ergebnis<()> {
    passwort_regel(passwort)?;
    let website = website(z).await?;
    let p = Zeroizing::new(passwort.to_string());
    let s = tokio::task::spawn_blocking(move || Schluessel::neu(&p)).await.map_err(|_| Fehler::intern("Das Passwort konnte nicht verarbeitet werden."))?;
    vermerken(z, id, true).await?;
    z.konfig.schluesselbund.setzen(website, &name(id), s.eintrag()).await
}

/// Der Schlüssel des Inhalts `id`, oder `None`, wenn es keinen (lesbaren) gibt.
pub async fn laden(z: &Status, website: Uuid, id: Uuid) -> Ergebnis<Option<Schluessel>> {
    Ok(z.konfig.schluesselbund.lesen(website, &name(id)).await?.and_then(|roh| Schluessel::aus_eintrag(&roh)))
}

/// Gibt es für den Inhalt `id` einen Schlüssel?
pub async fn vorhanden(z: &Status, id: Uuid) -> Ergebnis<bool> {
    let website = website(z).await?;
    Ok(laden(z, website, id).await?.is_some())
}

/// Entfernt den Schlüssel des Inhalts `id` (wenn ihn nichts mehr braucht) und streicht ihn aus der
/// Liste.
pub async fn entfernen(z: &Status, website: Uuid, id: Uuid) -> Ergebnis<bool> {
    let weg = z.konfig.schluesselbund.entfernen(website, &name(id)).await?;
    vermerken(z, id, false).await?;
    Ok(weg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwortregeln() {
        assert!(passwort_regel("elf Zeichen").is_err());
        assert!(passwort_regel("zwölf Zeiche").is_ok(), "Zeichen, nicht Bytes");
        assert!(passwort_regel("            ").is_err(), "nur Leerraum");
        assert!(passwort_regel(&"x".repeat(PASSWORT_MAX)).is_ok());
        assert!(passwort_regel(&"x".repeat(PASSWORT_MAX + 1)).is_err());
        assert!(passwort_regel("geheim\u{0}wort-lang").is_err());
    }

    /// RFC 6070 hat nur SHA-1; diese Werte für SHA-256 (RFC 7914, Abschnitt 11, und Pythons
    /// `hashlib.pbkdf2_hmac`) sind vielfach nachgerechnet. Ob der Browser dasselbe rechnet, prüft
    /// der Ablauf in Chromium.
    #[test]
    fn pbkdf2_wie_ueberall() {
        let mut k = [0u8; 32];
        pbkdf2::pbkdf2_hmac::<Sha256>(b"password", b"salt", 1, &mut k);
        assert_eq!(hex::encode(k), "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b");
        pbkdf2::pbkdf2_hmac::<Sha256>(b"password", b"salt", 4096, &mut k);
        assert_eq!(hex::encode(k), "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a");
    }

    #[test]
    fn nfc_vor_dem_ableiten() {
        let a = Schluessel::ableiten("Gru\u{0308}ße aus Köln", [7; 16], 1000);
        let b = Schluessel::ableiten("Grüße aus Köln", [7; 16], 1000);
        assert_eq!(a.k.as_ref(), b.k.as_ref());
    }

    #[test]
    fn inhalt_hin_und_zurueck_und_fest() {
        let k = Schluessel::ableiten("ein langes Passwort", [1; 16], 1000);
        let a = inhalt(&k, "/beitraege/a/", b"{\"html\":\"<p>x</p>\"}");
        assert_eq!(a, inhalt(&k, "/beitraege/a/", b"{\"html\":\"<p>x</p>\"}"), "gleiche Eingabe, gleiche Bytes");
        assert_ne!(a.iv, inhalt(&k, "/beitraege/a/", b"{\"html\":\"<p>y</p>\"}").iv, "anderer Inhalt, anderer IV");
        assert_ne!(a.iv, inhalt(&k, "/beitraege/b/", b"{\"html\":\"<p>x</p>\"}").iv, "andere Adresse, anderer IV");
        assert_eq!(inhalt_oeffnen(&k, "/beitraege/a/", &a).unwrap(), b"{\"html\":\"<p>x</p>\"}");
        assert!(inhalt_oeffnen(&k, "/beitraege/b/", &a).is_none(), "an die Adresse gebunden");
        let falsch = Schluessel::ableiten("ein anderes Passwort", [1; 16], 1000);
        assert!(inhalt_oeffnen(&falsch, "/beitraege/a/", &a).is_none());
        let mut kaputt = a.clone();
        kaputt.daten[0] ^= 1;
        assert!(inhalt_oeffnen(&k, "/beitraege/a/", &kaputt).is_none(), "GCM merkt jede Änderung");
    }

    #[test]
    fn bilder_hin_und_zurueck() {
        let k = Schluessel::ableiten("ein langes Passwort", [2; 16], 1000);
        let b = bild(&k, "ab", b"\x89PNG...");
        assert_eq!(bild_oeffnen(&b.schluessel, &b.iv, &b.daten).unwrap(), b"\x89PNG...");
        assert_eq!(b.daten, bild(&k, "ab", b"\x89PNG...").daten);
        assert_ne!(b.schluessel, bild(&k, "cd", b"\x89PNG...").schluessel);
    }

    #[test]
    fn eintrag_hin_und_zurueck() {
        let k = Schluessel::ableiten("ein langes Passwort", [3; 16], 100_000);
        let e = k.eintrag();
        let l = Schluessel::aus_eintrag(&e).unwrap();
        assert_eq!((l.salz, l.runden, l.k.as_ref()), (k.salz, k.runden, k.k.as_ref()));
        assert!(Schluessel::aus_eintrag(b"{}").is_none());
        assert!(!format!("{k:?}").contains(&hex::encode(k.k.as_ref())), "Debug zeigt K nicht");
    }
}
