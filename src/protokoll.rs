//! Das Protokoll (Einstellungen › Über Publisher › Protokoll): was das Programm geändert hat.
//!
//! Jeder ändernde Befehl hinterlässt einen Eintrag mit Zeit, Name, Ergebnis und, wenn der Befehl
//! sich auf ein Objekt bezieht, dessen Kennung. Ebenso jede andere ändernde Anfrage an `/api/…`
//! (Hochladen in die Bibliothek, Logo, Favicon; Art `anfrage`, eingetragen von `web.rs`), und was
//! das Programm von selbst tut und Folgen hat (Art `automatisch`: Texte nach Ablauf der Frist im
//! Papierkorb endgültig löschen, geplante Sicherungen). Inhalte (Titel, Texte, Dateinamen,
//! Passwörter) stehen nie darin, auch nicht in Fehlercodes.
//!
//! Die Einträge bilden eine Kette: Jeder trägt den SHA-256 seines Vorgängers und seinen eigenen
//! über alle Felder ([`eintrag_hash`]). Wer einen Eintrag nachträglich ändert, entfernt oder
//! einschiebt, bricht die Kette; `protokoll_pruefen` findet die Stelle. Ändern verbietet schon die
//! Datenbank (Trigger in Migration 0001); löschen darf nur die Aufbewahrung, und nur am Anfang der
//! Kette ([`aufbewahren`]).
//!
//! **Anker.** Die Kette allein beweist nur, dass sie in sich stimmt: Wer die Datenbank schreiben
//! kann, könnte sie ganz neu rechnen, am Ende kürzen oder die Datenbank durch eine ältere Kopie
//! ersetzen. Deshalb hält die Werkstatt den Stand der Kette (Nummer und Hash eines Eintrags) auch
//! im Schlüsselbund fest ([`ANKER`], je Website), bei jeder Prüfung und vor jeder Sicherung
//! ([`pruefen_mit_anker`]). Passt die Datenbank nicht mehr zu ihm, ist das Protokoll außerhalb von
//! Publisher geändert worden. Der Anker hält auch den Anfang der Kette fest (`anfang`: Nummer und
//! Hash des letzten Eintrags, den die Aufbewahrung gelöscht hat). Nur die Aufbewahrung rückt ihn
//! vor, und zwar bevor sie löscht; wer selbst Einträge am Anfang löscht und die Nummern dahinter
//! weiterzählt, fällt damit auf. Was nach dem letzten Festhalten dazukam, schützt nur die Kette; wer
//! auch an das Schlüsselbund kommt (Schadsoftware unter dem Konto des Betreibers), kann beides
//! ändern (docs/SICHERHEIT.md 10 und 13).

use crate::befehle::{self, arg_opt, lesen, Kontext, Vertrag};
use crate::db::Pool;
use crate::fehler::{Ergebnis, Fehler};
use crate::schluesselbund::Schluesselbund;
use crate::zeit::{Dauer, Zeitpunkt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub const BEFEHLE: &[Vertrag] = &[lesen("protokoll_liste"), lesen("protokoll_pruefen")];

/// Der Vorgänger des ersten Eintrags.
pub const ANFANG: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// So lange bleiben Einträge, dann löscht die Aufbewahrung sie vom Anfang der Kette her.
pub const AUFBEWAHRUNG_TAGE: i64 = 400;

/// Name des Ankers im Schlüsselbund (`<website>/protokoll-anker`): der zuletzt geprüfte Stand der
/// Kette als JSON ([`Anker`]). Er ist kein Geheimnis, liegt aber außerhalb der Datenbank, wo ihn
/// nur ändern kann, wer auch an das Schlüsselbund kommt. Sicherungen nehmen ihn mit.
pub const ANKER: &str = "protokoll-anker";

pub async fn ausfuehren(k: &Kontext, name: &str, a: &Value) -> Option<Ergebnis<Value>> {
    Some(match name {
        "protokoll_liste" => liste(&k.z.db, a).await,
        "protokoll_pruefen" => pruefen_mit_anker(&k.z.db, &k.z.konfig.schluesselbund).await.and_then(befehle::wert),
        _ => return None,
    })
}

#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Eintrag {
    pub nummer: i64,
    pub zeit: Zeitpunkt,
    pub art: String,
    pub name: String,
    pub objekt: Option<String>,
    pub ergebnis: String,
    pub code: Option<String>,
    pub anfrage: Option<String>,
    pub vorheriger_hash: String,
    pub eintrag_hash: String,
}

/// Der Hash eines Eintrags über alle Felder in fester Reihenfolge. Jedes Feld steht mit seiner
/// Länge davor, damit keine zwei verschiedenen Einträge dieselbe Bytefolge ergeben.
pub fn eintrag_hash(e: &Eintrag) -> String {
    let mut h = Sha256::new();
    let mut feld = |w: &str| {
        h.update((w.len() as u64).to_be_bytes());
        h.update(w.as_bytes());
    };
    feld(&e.nummer.to_string());
    feld(&e.zeit.datenbanktext());
    feld(&e.art);
    feld(&e.name);
    feld(e.objekt.as_deref().unwrap_or("\u{0}"));
    feld(&e.ergebnis);
    feld(e.code.as_deref().unwrap_or("\u{0}"));
    feld(e.anfrage.as_deref().unwrap_or("\u{0}"));
    feld(&e.vorheriger_hash);
    hex::encode(h.finalize())
}

/// Die Kennung des Objekts eines Befehls, wenn ein Argument eine ist (nie freier Text).
fn objekt(a: &Value) -> Option<String> {
    const SCHLUESSEL: [&str; 8] = ["id", "textId", "text_id", "seiteId", "seite_id", "mediumId", "medium_id", "ordnerId"];
    SCHLUESSEL
        .iter()
        .filter_map(|s| a.get(*s).and_then(Value::as_str))
        .find_map(|w| uuid::Uuid::parse_str(w).ok())
        .map(|u| u.to_string())
}

/// Schreibt einen Eintrag ans Ende der Kette.
pub async fn eintragen(
    db: &Pool,
    art: &str,
    name: &str,
    objekt: Option<String>,
    fehler: Option<&Fehler>,
    anfrage: Option<&str>,
) -> Ergebnis<()> {
    anhaengen(db, art, name, objekt, fehler.is_none(), fehler.map(|f| f.code.to_string()), anfrage).await
}

/// Eine ändernde Anfrage außerhalb von `/api/befehl` (Hochladen in die Bibliothek, Logo, Favicon)
/// ist gelaufen: Eintrag der Art `anfrage`, benannt nach ihrem Pfad (`/api/website/logo` wird
/// `website_logo`), mit dem HTTP-Status als Code, wenn sie scheiterte.
pub async fn anfrage(db: &Pool, pfad: &str, status: axum::http::StatusCode, anfrage: &str) {
    let ok = status.is_success() || status.is_redirection();
    let code = (!ok).then(|| status.as_u16().to_string());
    let name = anfrage_name(pfad);
    if let Err(f) = anhaengen(db, "anfrage", &name, None, ok, code, Some(anfrage)).await {
        tracing::error!("Protokoll: Eintrag für {name} nicht geschrieben: {}", f.text);
    }
}

/// Etwas, das das Programm von selbst erledigt hat (Art `automatisch`): ein Text, dessen Frist im
/// Papierkorb ablief, eine geplante Sicherung. Scheitert der Eintrag, steht es im Log.
pub async fn automatisch(db: &Pool, name: &str, objekt: Option<String>, fehler: Option<&Fehler>) {
    if let Err(f) = eintragen(db, "automatisch", name, objekt, fehler, None).await {
        tracing::error!("Protokoll: Eintrag für {name} nicht geschrieben: {}", f.text);
    }
}

/// Der Name einer Anfrage im Protokoll: ihr Pfad ohne `/api/`, nur aus `a`–`z`, `0`–`9` und `_`.
fn anfrage_name(pfad: &str) -> String {
    let n: String = pfad
        .trim_start_matches("/api/")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .take(80)
        .collect();
    let n = n.trim_matches('_');
    if n.is_empty() { "anfrage".into() } else { n.into() }
}

async fn anhaengen(
    db: &Pool,
    art: &str,
    name: &str,
    objekt: Option<String>,
    ok: bool,
    code: Option<String>,
    anfrage: Option<&str>,
) -> Ergebnis<()> {
    let mut tx = crate::db::schreiben(db).await?;
    let letzter: Option<(i64, String)> =
        sqlx::query_as("SELECT nummer, eintrag_hash FROM protokoll ORDER BY nummer DESC LIMIT 1").fetch_optional(&mut *tx).await?;
    // Nach dem Löschen durch die Aufbewahrung zählt die Kette dort weiter, wo sie war.
    let hoechste: i64 = sqlx::query_scalar("SELECT COALESCE((SELECT seq FROM sqlite_sequence WHERE name = 'protokoll'), 0)")
        .fetch_one(&mut *tx)
        .await?;
    let anfang = einstellung_anfang(&mut tx).await?;
    let vorheriger = match &letzter {
        Some((_, h)) => h.clone(),
        None => anfang.hash,
    };
    let mut e = Eintrag {
        nummer: hoechste.max(letzter.as_ref().map(|l| l.0).unwrap_or(0)).max(anfang.nummer) + 1,
        zeit: Zeitpunkt::jetzt(),
        art: art.into(),
        name: name.into(),
        objekt,
        ergebnis: if ok { "erfolgreich" } else { "fehlgeschlagen" }.into(),
        code,
        anfrage: anfrage.map(String::from),
        vorheriger_hash: vorheriger,
        eintrag_hash: String::new(),
    };
    e.eintrag_hash = eintrag_hash(&e);
    sqlx::query(
        "INSERT INTO protokoll (nummer, zeit, art, name, objekt, ergebnis, code, anfrage, vorheriger_hash, eintrag_hash) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(e.nummer)
    .bind(e.zeit)
    .bind(&e.art)
    .bind(&e.name)
    .bind(&e.objekt)
    .bind(&e.ergebnis)
    .bind(&e.code)
    .bind(&e.anfrage)
    .bind(&e.vorheriger_hash)
    .bind(&e.eintrag_hash)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Der Vorgänger des ersten noch vorhandenen Eintrags ([`Anfang`]).
async fn einstellung_anfang(tx: &mut crate::db::Tx<'_>) -> Ergebnis<Anfang> {
    let w: Option<Value> =
        sqlx::query_scalar("SELECT wert FROM einstellungen WHERE schluessel = 'protokoll.anfang'").fetch_optional(&mut **tx).await?;
    Ok(Anfang::aus(w))
}

/// Ein ändernder Befehl ist gelaufen. Scheitert der Eintrag, steht es im Programmprotokoll; der
/// Befehl selbst ist dann schon geschehen und bleibt es.
pub async fn befehl(k: &Kontext, v: &Vertrag, a: &Value, r: &Ergebnis<Value>) {
    let fehler = r.as_ref().err();
    if let Err(f) = eintragen(&k.z.db, "befehl", v.name, objekt(a), fehler, Some(&k.anfrage_id)).await {
        tracing::error!("Protokoll: Eintrag für {} nicht geschrieben: {}", v.name, f.text);
    }
}

async fn liste(db: &Pool, a: &Value) -> Ergebnis<Value> {
    let vor: Option<i64> = arg_opt(a, "vor")?;
    let anzahl: i64 = arg_opt::<i64>(a, "anzahl")?.unwrap_or(100).clamp(1, 500);
    let eintraege: Vec<Eintrag> = sqlx::query_as(
        "SELECT nummer, zeit, art, name, objekt, ergebnis, code, anfrage, vorheriger_hash, eintrag_hash \
         FROM protokoll WHERE ($1 IS NULL OR nummer < $1) ORDER BY nummer DESC LIMIT $2",
    )
    .bind(vor)
    .bind(anzahl)
    .fetch_all(db)
    .await?;
    let weitere = eintraege.len() as i64 == anzahl;
    Ok(json!({ "eintraege": eintraege, "weitere": weitere }))
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Pruefung {
    pub eintraege: i64,
    /// Die Kette stimmt und widerspricht dem Anker nicht (falls verglichen).
    pub in_ordnung: bool,
    /// Die Nummer des ersten Eintrags, an dem die Kette bricht.
    pub bruch: Option<i64>,
    /// Der Vergleich mit dem Anker im Schlüsselbund; nur bei [`pruefen_mit_anker`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anker: Option<AnkerStand>,
}

/// Ein festgehaltener Stand der Kette: Nummer, Hash und Zeit eines Eintrags, dazu der Anfang der
/// Kette, wie ihn die Aufbewahrung von Publisher zuletzt gesetzt hat.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Anker {
    pub nummer: i64,
    pub eintrag_hash: String,
    pub zeit: Zeitpunkt,
    /// Bis wohin die Aufbewahrung von Publisher die Kette gelöscht hat. Nur [`aufbewahren`] rückt
    /// ihn vor, und zwar bevor es löscht; so verrät sich jedes andere Kürzen am Anfang der Kette.
    /// Fehlt er (ein Anker, der vor ihm geschrieben wurde), gilt die Regel ohne ihn
    /// ([`anker_suchen`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anfang: Option<Anfang>,
}

/// Der Vorgänger des ersten vorhandenen Eintrags: Nummer und Hash des zuletzt von der Aufbewahrung
/// gelöschten, vor der ersten Aufbewahrung 0 und [`ANFANG`] (`protokoll.anfang` in den
/// Einstellungen).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Anfang {
    pub nummer: i64,
    pub hash: String,
}

impl Anfang {
    fn aus(wert: Option<Value>) -> Anfang {
        wert.and_then(|v| Some(Anfang { nummer: v.get("nummer")?.as_i64()?, hash: v.get("hash")?.as_str()?.to_string() }))
            .unwrap_or_else(|| Anfang { nummer: 0, hash: ANFANG.into() })
    }
}

/// Wie die Datenbank zum Anker im Schlüsselbund steht.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct AnkerStand {
    /// `bestaetigt`: Der Eintrag des Ankers steht unverändert in der Kette. `neu`: Es gab noch
    /// keinen Anker. `veraltet`: Der Eintrag des Ankers ist der Aufbewahrung zum Opfer gefallen
    /// (über 400 Tage ohne Prüfung und Sicherung), nicht vergleichbar. `nicht_pruefbar`: Das
    /// Schlüsselbund war nicht erreichbar. `falsch`: Die Datenbank passt nicht zum Anker.
    pub stand: &'static str,
    /// Die Nummer des verglichenen Eintrags.
    pub nummer: Option<i64>,
}

/// Prüft die ganze Kette vom ersten vorhandenen Eintrag an (ohne Anker; [`pruefen_mit_anker`]).
pub async fn pruefen(db: &Pool) -> Ergebnis<Pruefung> {
    let mut tx = db.begin().await?;
    let anfang = einstellung_anfang(&mut tx).await?;
    let mut vorheriger = anfang.hash;
    let alle: Vec<Eintrag> = sqlx::query_as(
        "SELECT nummer, zeit, art, name, objekt, ergebnis, code, anfrage, vorheriger_hash, eintrag_hash FROM protokoll ORDER BY nummer",
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    // Auch der erste Eintrag schließt lückenlos an: an den Anfang, den die Aufbewahrung gesetzt hat.
    let mut erwartet = anfang.nummer + 1;
    for e in &alle {
        if e.nummer != erwartet || e.vorheriger_hash != vorheriger || eintrag_hash(e) != e.eintrag_hash {
            return Ok(Pruefung { eintraege: alle.len() as i64, in_ordnung: false, bruch: Some(e.nummer), anker: None });
        }
        vorheriger = e.eintrag_hash.clone();
        erwartet = e.nummer + 1;
    }
    Ok(Pruefung { eintraege: alle.len() as i64, in_ordnung: true, bruch: None, anker: None })
}

/// Prüft die Kette und vergleicht sie mit dem Anker im Schlüsselbund. Stimmt die Kette und
/// widerspricht der Anker nicht, rückt er an ihr Ende; sonst bleibt er, wo er war, und die Prüfung
/// meldet weiter, was nicht passt.
pub async fn pruefen_mit_anker(db: &Pool, bund: &Schluesselbund) -> Ergebnis<Pruefung> {
    let mut p = pruefen(db).await?;
    let stand = anker_vergleichen(db, bund, p.in_ordnung).await;
    if stand.stand == "falsch" {
        p.in_ordnung = false;
    }
    p.anker = Some(stand);
    Ok(p)
}

/// Für eine Sicherung: prüft wie [`pruefen_mit_anker`] (der Anker rückt dabei vor) und liefert den
/// Anker, wie er danach im Schlüsselbund steht; ohne erreichbares Schlüsselbund nichts. Fehler
/// halten die Sicherung nicht auf.
pub async fn verankern(db: &Pool, bund: &Schluesselbund) -> Option<Value> {
    if let Err(f) = pruefen_mit_anker(db, bund).await {
        tracing::warn!("Protokoll: vor der Sicherung nicht geprüft: {}", f.text);
    }
    let website = crate::werkstatt::website_id(db).await.ok().flatten()?;
    let roh = bund.lesen(website, ANKER).await.ok().flatten()?;
    serde_json::from_slice(&roh).ok()
}

/// Das Ende der Kette.
async fn kopf(db: &Pool) -> Ergebnis<Option<Anker>> {
    let k: Option<(i64, String, Zeitpunkt)> =
        sqlx::query_as("SELECT nummer, eintrag_hash, zeit FROM protokoll ORDER BY nummer DESC LIMIT 1").fetch_optional(db).await?;
    Ok(k.map(|(nummer, eintrag_hash, zeit)| Anker { nummer, eintrag_hash, zeit, anfang: None }))
}

async fn anker_vergleichen(db: &Pool, bund: &Schluesselbund, kette_in_ordnung: bool) -> AnkerStand {
    let nicht_pruefbar = AnkerStand { stand: "nicht_pruefbar", nummer: None };
    let Ok(Some(website)) = crate::werkstatt::website_id(db).await else { return nicht_pruefbar };
    let anker: Option<Anker> = match bund.lesen(website, ANKER).await {
        Ok(None) => None,
        // Ein Anker, der sich nicht lesen lässt, hat nicht Publisher geschrieben.
        Ok(Some(roh)) => match serde_json::from_slice(&roh) {
            Ok(a) => Some(a),
            Err(_) => return AnkerStand { stand: "falsch", nummer: None },
        },
        Err(f) => {
            tracing::warn!("Protokoll: Anker im Schlüsselbund nicht lesbar: {}", f.text);
            return nicht_pruefbar;
        }
    };
    let db_anfang = match crate::db::einstellung(db, "protokoll.anfang").await {
        Ok(w) => Anfang::aus(w),
        Err(f) => {
            tracing::warn!("Protokoll: Anfang der Kette nicht gelesen: {}", f.text);
            return nicht_pruefbar;
        }
    };
    let stand = match &anker {
        None => "neu",
        Some(a) => match anker_suchen(db, a, &db_anfang).await {
            Ok(s) => s,
            Err(f) => {
                tracing::warn!("Protokoll: Anker nicht verglichen: {}", f.text);
                return nicht_pruefbar;
            }
        },
    };
    if kette_in_ordnung && stand != "falsch" {
        match kopf(db).await {
            Ok(Some(mut k)) => {
                // Den Anfang führt das Schlüsselbund; aus der Datenbank kommt er nur in einen neuen
                // Anker (oder in einen, der ihn noch nicht kannte).
                k.anfang = Some(anker.as_ref().and_then(|a| a.anfang.clone()).unwrap_or_else(|| db_anfang.clone()));
                if anker.as_ref() != Some(&k) {
                    match serde_json::to_vec(&k) {
                        Ok(v) => {
                            if let Err(f) = bund.setzen(website, ANKER, zeroize::Zeroizing::new(v)).await {
                                tracing::warn!("Protokoll: Anker nicht festgehalten: {}", f.text);
                            }
                        }
                        Err(f) => tracing::warn!("Protokoll: Anker nicht festgehalten: {f}"),
                    }
                }
            }
            Ok(None) => {}
            Err(f) => tracing::warn!("Protokoll: Ende der Kette nicht gelesen: {}", f.text),
        }
    }
    AnkerStand { stand, nummer: anker.map(|a| a.nummer) }
}

/// Vergleicht den Anker mit der Kette. Zuerst den Anfang: Ist die Kette am Anfang weiter gelöscht,
/// als die Aufbewahrung im Anker vermerkt hat, hat jemand an Publisher vorbei gekürzt. Dann den
/// Eintrag des Ankers: Steht er in der Kette, muss sein Hash stimmen. Fehlt er hinter dem Anfang, ist
/// die Kette am Ende gekürzt, die Datenbank älter oder ein Eintrag entfernt. Fehlt er vor dem Anfang,
/// hat ihn die Aufbewahrung gelöscht (über 400 Tage ohne Prüfung und Sicherung): bestätigt, wenn er
/// genau der Anfang ist, sonst nicht mehr vergleichbar. Ein Anker ohne Anfang (von vorher) gilt
/// dort nur, wenn sein Eintrag alt genug für die Aufbewahrung war.
async fn anker_suchen(db: &Pool, a: &Anker, db_anfang: &Anfang) -> Ergebnis<&'static str> {
    if let Some(k) = &a.anfang {
        if db_anfang.nummer > k.nummer || (db_anfang.nummer == k.nummer && db_anfang.hash != k.hash) {
            return Ok("falsch");
        }
    }
    let hash: Option<String> = sqlx::query_scalar("SELECT eintrag_hash FROM protokoll WHERE nummer = $1").bind(a.nummer).fetch_optional(db).await?;
    if let Some(h) = hash {
        return Ok(if h == a.eintrag_hash { "bestaetigt" } else { "falsch" });
    }
    if a.nummer > db_anfang.nummer {
        return Ok("falsch");
    }
    let von_der_aufbewahrung = a.anfang.is_some() || a.zeit < Zeitpunkt::jetzt() - Dauer::tage(AUFBEWAHRUNG_TAGE);
    if !von_der_aufbewahrung {
        return Ok("falsch");
    }
    Ok(if db_anfang.nummer == a.nummer && db_anfang.hash == a.eintrag_hash { "bestaetigt" } else { "veraltet" })
}

/// Löscht Einträge, die älter als [`AUFBEWAHRUNG_TAGE`] sind, vom Anfang der Kette her und merkt
/// sich Nummer und Hash des letzten gelöschten als neuen Anfang. Gibt es einen Anker, rückt zuerst
/// sein Anfang im Schlüsselbund vor ([`Anker::anfang`]); ist das Schlüsselbund nicht erreichbar oder
/// der Anker unlesbar, löscht die Aufbewahrung nichts und versucht es in der nächsten Runde.
pub async fn aufbewahren(db: &Pool, bund: &Schluesselbund) -> Ergebnis<u64> {
    let grenze = Zeitpunkt::jetzt() - Dauer::tage(AUFBEWAHRUNG_TAGE);
    let letzter_alter: Option<(i64, String)> =
        sqlx::query_as("SELECT nummer, eintrag_hash FROM protokoll WHERE zeit < $1 ORDER BY nummer DESC LIMIT 1")
            .bind(grenze)
            .fetch_optional(db)
            .await?;
    let Some((nummer, hash)) = letzter_alter else { return Ok(0) };
    if let Some(website) = crate::werkstatt::website_id(db).await? {
        if let Some(roh) = bund.lesen(website, ANKER).await? {
            let mut a: Anker = serde_json::from_slice(&roh)
                .map_err(|_| Fehler::konflikt("Der Anker des Protokolls im Schlüsselbund ist unlesbar; die Aufbewahrung löscht nichts."))?;
            if a.anfang.as_ref().is_none_or(|k| k.nummer < nummer) {
                a.anfang = Some(Anfang { nummer, hash: hash.clone() });
                let v = serde_json::to_vec(&a).map_err(|f| Fehler::intern(f.to_string()))?;
                bund.setzen(website, ANKER, zeroize::Zeroizing::new(v)).await?;
            }
        }
    }
    let mut tx = crate::db::schreiben(db).await?;
    // Gelöscht wird nur bis zu dem Eintrag, der eben im Anker vermerkt wurde, und nur, wenn er noch
    // so dasteht.
    let noch_da: Option<String> = sqlx::query_scalar("SELECT eintrag_hash FROM protokoll WHERE nummer = $1 AND zeit < $2")
        .bind(nummer)
        .bind(grenze)
        .fetch_optional(&mut *tx)
        .await?;
    if noch_da.as_deref() != Some(hash.as_str()) {
        return Ok(0);
    }
    let n = sqlx::query("DELETE FROM protokoll WHERE nummer <= $1").bind(nummer).execute(&mut *tx).await?.rows_affected();
    sqlx::query(
        "INSERT INTO einstellungen (schluessel, wert, geaendert) VALUES ('protokoll.anfang', $1, (SELECT jetzt FROM uhr)) \
         ON CONFLICT (schluessel) DO UPDATE SET wert = excluded.wert, geaendert = excluded.geaendert",
    )
    .bind(json!({ "hash": hash, "nummer": nummer }))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_von_anfragen_passen_zur_tabelle() {
        assert_eq!(anfrage_name("/api/medien"), "medien");
        assert_eq!(anfrage_name("/api/website/logo"), "website_logo");
        assert_eq!(anfrage_name("/api/Website/Favicon.ico"), "website_favicon_ico");
        assert_eq!(anfrage_name("/api/"), "anfrage");
        assert_eq!(anfrage_name(&format!("/api/{}", "x".repeat(200))).len(), 80);
    }

    #[test]
    fn objekt_nur_als_kennung() {
        let id = "0b9d3c4e-6f1a-4c2b-9e7d-2a5f8c1d3e4b";
        assert_eq!(objekt(&json!({ "textId": id })).as_deref(), Some(id));
        assert_eq!(objekt(&json!({ "id": "kein-uuid", "seiteId": id })).as_deref(), Some(id));
        assert_eq!(objekt(&json!({ "titel": id })), None, "freie Felder nie");
        assert_eq!(objekt(&json!({ "seite": { "id": id } })), None, "verschachtelt nie");
    }
}
