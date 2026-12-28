//! `publisher/stand.json` (docs/UMBAU.md 12.2, docs/SICHERHEIT.md 9): die Liste aller Dateien des
//! Web-Ordners mit Größe und Prüfsumme, signiert mit dem Standschlüssel (Ed25519).
//!
//! Kompaktes JSON mit fester Reihenfolge der Felder; die Signatur ist das letzte Feld:
//!
//! ```text
//! {"format":1,"website":"…","veroeffentlichung":12,"erstellt":"…","programm":"1.0.0",
//!  "schluessel":"<Ed25519, base64>","dateien":[{"pfad":"index.html","groesse":1234,"sha256":"…"}],
//!  "signatur":"<base64>"}
//! ```
//!
//! Signiert sind die Bytes vor `,"signatur":"` mit angehängtem `}`: genau das JSON ohne Signatur.
//! Geprüft wird byteweise, ohne das JSON neu zu schreiben, und gegen den öffentlichen Schlüssel,
//! den die Werkstatt selbst kennt, nie gegen den in der Datei.

use crate::fehler::{Ergebnis, Fehler};
use base64::Engine;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const FORMAT: u32 = 1;
const SIGNATUR: &[u8] = b",\"signatur\":\"";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Eintrag {
    pub pfad: String,
    pub groesse: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Liste {
    pub format: u32,
    pub website: Uuid,
    pub veroeffentlichung: i32,
    pub erstellt: String,
    pub programm: String,
    /// Der öffentliche Standschlüssel (base64), damit man die Datei auch ohne Werkstatt prüfen
    /// kann. Die Werkstatt prüft gegen ihre eigene Kopie.
    pub schluessel: String,
    /// Jede Datei des Web-Ordners, nach Pfad sortiert.
    pub dateien: Vec<Eintrag>,
}

fn b64() -> base64::engine::GeneralPurpose { base64::engine::general_purpose::STANDARD }

/// Der öffentliche Schlüssel als base64 (wie in `stand.json` und in der Datenbank).
pub fn oeffentlich_b64(k: &VerifyingKey) -> String { b64().encode(k.as_bytes()) }

/// Ein öffentlicher Schlüssel aus base64.
pub fn oeffentlich_lesen(s: &str) -> Ergebnis<VerifyingKey> {
    let roh = b64().decode(s.trim()).map_err(|_| Fehler::intern("Öffentlicher Standschlüssel: kein base64"))?;
    let roh: [u8; 32] = roh.try_into().map_err(|_| Fehler::intern("Öffentlicher Standschlüssel: falsche Länge"))?;
    VerifyingKey::from_bytes(&roh).map_err(|_| Fehler::intern("Öffentlicher Standschlüssel: ungültig"))
}

/// `stand.json` mit Signatur. Ed25519 signiert deterministisch (RFC 8032): gleiche Liste, gleiche
/// Bytes.
pub fn signieren(liste: &Liste, schluessel: &SigningKey) -> Ergebnis<Vec<u8>> {
    let rumpf = serde_json::to_vec(liste).map_err(|e| Fehler::intern(format!("stand.json: {e}")))?;
    let signatur = schluessel.sign(&rumpf);
    let mut aus = rumpf;
    aus.pop(); // die schließende Klammer
    aus.extend_from_slice(SIGNATUR);
    aus.extend_from_slice(b64().encode(signatur.to_bytes()).as_bytes());
    aus.extend_from_slice(b"\"}");
    Ok(aus)
}

/// Prüft `stand.json` gegen `schluessel` und liest die Liste. Jede Abweichung (anderer Schlüssel,
/// veränderte Bytes, angehängte Daten) ist ein Fehler.
pub fn pruefen(bytes: &[u8], schluessel: &VerifyingKey) -> Ergebnis<Liste> {
    let falsch = || Fehler::konflikt("stand.json ist nicht gültig signiert.");
    let i = bytes.windows(SIGNATUR.len()).rposition(|w| w == SIGNATUR).ok_or_else(falsch)?;
    let rest = &bytes[i + SIGNATUR.len()..];
    let b64_teil = rest.strip_suffix(b"\"}").ok_or_else(falsch)?;
    if b64_teil.len() != 88 { return Err(falsch()); }
    let signatur: [u8; 64] = b64().decode(b64_teil).ok().and_then(|s| s.try_into().ok()).ok_or_else(falsch)?;
    let mut rumpf = bytes[..i].to_vec();
    rumpf.push(b'}');
    schluessel.verify(&rumpf, &Signature::from_bytes(&signatur)).map_err(|_| falsch())?;
    let liste: Liste = serde_json::from_slice(&rumpf).map_err(|_| falsch())?;
    if liste.format != FORMAT || liste.schluessel != oeffentlich_b64(schluessel) { return Err(falsch()); }
    Ok(liste)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn liste(k: &SigningKey) -> Liste {
        Liste {
            format: FORMAT,
            website: Uuid::nil(),
            veroeffentlichung: 3,
            erstellt: "2026-12-04T10:00:00Z".into(),
            programm: "1.0.0".into(),
            schluessel: oeffentlich_b64(&k.verifying_key()),
            dateien: vec![Eintrag { pfad: "index.html".into(), groesse: 5, sha256: "a".repeat(64) }],
        }
    }

    #[test]
    fn signatur_ist_das_letzte_feld_und_deterministisch() {
        let k = SigningKey::from_bytes(&[7; 32]);
        let a = signieren(&liste(&k), &k).unwrap();
        assert_eq!(a, signieren(&liste(&k), &k).unwrap(), "gleiche Liste, gleiche Bytes");
        let text = String::from_utf8(a.clone()).unwrap();
        assert!(text.starts_with("{\"format\":1,\"website\":\"00000000-0000-0000-0000-000000000000\",\"veroeffentlichung\":3,"), "{text}");
        assert!(text.contains(",\"dateien\":[{\"pfad\":\"index.html\",\"groesse\":5,\"sha256\":\"aaaa"), "{text}");
        assert!(text.ends_with("\"}") && text.contains(",\"signatur\":\""), "{text}");
        let wert: serde_json::Value = serde_json::from_slice(&a).unwrap();
        assert_eq!(wert["signatur"].as_str().unwrap().len(), 88);
        assert_eq!(pruefen(&a, &k.verifying_key()).unwrap(), liste(&k));
    }

    #[test]
    fn jede_aenderung_faellt_auf() {
        let k = SigningKey::from_bytes(&[7; 32]);
        let a = signieren(&liste(&k), &k).unwrap();
        // Ein Byte der Liste, angehängte Daten, ein anderer Schlüssel.
        let mut b = a.clone();
        let i = b.iter().position(|x| *x == b'5').unwrap();
        b[i] = b'6';
        assert!(pruefen(&b, &k.verifying_key()).is_err());
        let mut c = a.clone();
        c.extend_from_slice(b"\n");
        assert!(pruefen(&c, &k.verifying_key()).is_err());
        let fremd = SigningKey::from_bytes(&[8; 32]);
        assert!(pruefen(&a, &fremd.verifying_key()).is_err());
        // Mit dem fremden Schlüssel neu signiert, aber die Werkstatt kennt ihren eigenen.
        let mut l = liste(&k);
        l.schluessel = oeffentlich_b64(&fremd.verifying_key());
        assert!(pruefen(&signieren(&l, &fremd).unwrap(), &k.verifying_key()).is_err());
    }
}
