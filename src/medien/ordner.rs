//! Ordner der Bibliothek: echte Hierarchie und Darstellung (Farbe, Bild).
//!
//! Das Ordnerbild ist die Datei des Betreibers (PNG, JPEG, GIF oder WebP bis [`MAX_BILD`]), nur
//! ohne Metadaten und in den Grenzen von `metadaten::fuer_die_website`; Publisher schneidet und
//! verkleinert nichts, die Oberfläche füllt den runden Platz mit CSS (`object-fit: cover`).
//!
//! Kein Ordner wird sein eigener Unterordner. Die Datenbank kann das nicht prüfen (Trigger in
//! SQLite kennen keine rekursiven Abfragen); deshalb prüft [`eltern_pruefen`] in derselben
//! schreibenden Transaktion, die den Baum ändert. Sie hält die Schreibsperre der Datenbank vom
//! ersten Lesen an, also kann niemand dazwischen einen Kreis schließen.
use super::*;
use axum::body::Body;
use axum::http::{header, HeaderValue};
use axum::response::Response;
use base64::Engine;

/// Größtes Ordnerbild in Bytes (wie die Spalte `medien_ordner.bild` und die Oberfläche).
pub const MAX_BILD: usize = 1024 * 1024;

/// Gibt es den Ordner? (Sonst 404.)
pub(super) async fn pruefen(c: &mut SqliteConnection, id: Uuid) -> Ergebnis<()> {
    let da: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM medien_ordner WHERE id = $1)").bind(id).fetch_one(&mut *c).await?;
    if da { Ok(()) } else { Err(ordner_fehlt()) }
}
/// Den Elternordner gibt es, und `id` liegt nicht schon über ihm (kein Kreis).
pub(super) async fn eltern_pruefen(c: &mut SqliteConnection, id: Uuid, eltern: Option<Uuid>) -> Ergebnis<()> {
    if let Some(p) = eltern {
        pruefen(&mut *c, p).await?;
        let kreis: bool = sqlx::query_scalar(
            "WITH RECURSIVE v AS (SELECT id, eltern_id FROM medien_ordner WHERE id = $1 UNION SELECT o.id, o.eltern_id FROM medien_ordner o JOIN v ON o.id = v.eltern_id) SELECT EXISTS (SELECT 1 FROM v WHERE id = $2)",
        )
        .bind(p)
        .bind(id)
        .fetch_one(&mut *c)
        .await?;
        if kreis {
            return Err(Fehler::ungueltig("Ein Ordner kann nicht in sich selbst oder einen seiner Unterordner verschoben werden."));
        }
    }
    Ok(())
}
pub(super) async fn verschieben(z: &Status, id: Uuid, a: &Value) -> Ergebnis<Value> {
    let ziel: Option<Uuid> = arg_opt(a, "eltern")?;
    let mut tx = crate::db::schreiben(&z.db).await?;
    pruefen(&mut tx, id).await?;
    eltern_pruefen(&mut tx, id, ziel).await?;
    sqlx::query("UPDATE medien_ordner SET eltern_id = $2 WHERE id = $1").bind(id).bind(ziel).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(json!({"id":id,"eltern":ziel}))
}
pub(super) async fn aendern(z: &Status, id: Uuid, a: &Value) -> Ergebnis<Value> {
    let name = arg_opt::<String>(a, "name")?.map(|s| ordnername_pruefen(&s)).transpose()?;
    let farbe = match arg_opt::<String>(a, "farbe")? {
        Some(f) => Some(crate::website::stand::farbe_normalisieren(&f).ok_or_else(|| Fehler::ungueltig("Bitte wähle eine gültige Ordnerfarbe."))?),
        None => None,
    };
    let bild_neu = a.get("bild").is_some();
    let bild = match arg_opt::<String>(a, "bild")? {
        Some(s) if !s.is_empty() => Some(bild_pruefen(&s).await?),
        _ => None,
    };
    let stand = bild.as_ref().map(|b| {
        use sha2::{Digest, Sha256};
        hex::encode(Sha256::digest(&b.daten))
    });
    let mut tx = crate::db::schreiben(&z.db).await?;
    pruefen(&mut tx, id).await?;
    if let Some(n) = &name {
        if ordner_finden(&mut tx, n).await?.is_some_and(|(anderer, _)| anderer != id) {
            return Err(Fehler::ungueltig("Einen Ordner mit diesem Namen gibt es bereits."));
        }
    }
    let (daten, typ) = bild.map(|b| (b.daten, b.typ)).unzip();
    sqlx::query(
        "UPDATE medien_ordner SET name = COALESCE($2, name), schluessel = COALESCE($3, schluessel), farbe = COALESCE($4, farbe), bild = CASE WHEN $5 THEN $6 ELSE bild END, bild_typ = CASE WHEN $5 THEN $7 ELSE bild_typ END, bild_stand = CASE WHEN $5 THEN $8 ELSE bild_stand END WHERE id = $1",
    )
    .bind(id)
    .bind(&name)
    .bind(name.as_deref().map(ordner_schluessel))
    .bind(farbe)
    .bind(bild_neu)
    .bind(daten)
    .bind(typ)
    .bind(stand)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(json!({"id":id}))
}

/// Ein Ordnerbild aus der Oberfläche (Base64): die Datei des Betreibers ohne Metadaten, wenn sie
/// ein Bild ist, höchstens [`MAX_BILD`] groß, in den Grenzen und ohne PHP-Code.
async fn bild_pruefen(base64: &str) -> Ergebnis<super::metadaten::Bereinigt> {
    let zu_gross = || Fehler::zu_gross(format!("Das Ordnerbild ist zu groß (höchstens {} MB). Wähle ein kleineres Bild.", MAX_BILD / (1024 * 1024)));
    // Base64 braucht für drei Bytes vier Zeichen; mehr muss niemand dekodieren.
    if base64.len() > MAX_BILD.div_ceil(3) * 4 + 4 {
        return Err(zu_gross());
    }
    let roh = base64::engine::general_purpose::STANDARD.decode(base64.trim()).map_err(|_| Fehler::ungueltig("Das Ordnerbild ist ungültig."))?;
    if roh.len() > MAX_BILD {
        return Err(zu_gross());
    }
    let typ = erkennen::typ_erkennen(&roh[..roh.len().min(64)], "");
    if !erkennen::ist_bild(typ) {
        return Err(Fehler::ungueltig("Als Ordnerbild eignen sich PNG, JPEG, GIF und WebP."));
    }
    tokio::task::spawn_blocking(move || super::metadaten::fuer_die_website(typ, &roh))
        .await
        .map_err(|_| Fehler::intern("Das Ordnerbild ließ sich nicht lesen."))?
        .map_err(|f| Fehler { text: format!("Dieses Bild eignet sich nicht als Ordnerbild. {}", f.text), ..f })
}
/// Löschen des Behälters erhält Dateien und Unterordner auf der übergeordneten Ebene.
pub(super) async fn loeschen(z: &Status, id: Uuid) -> Ergebnis<Value> {
    let mut tx = crate::db::schreiben(&z.db).await?;
    let eltern: Option<Option<Uuid>> = sqlx::query_scalar("SELECT eltern_id FROM medien_ordner WHERE id = $1").bind(id).fetch_optional(&mut *tx).await?;
    let eltern = eltern.ok_or_else(ordner_fehlt)?;
    sqlx::query("UPDATE medien SET ordner_id = $2 WHERE ordner_id = $1").bind(id).bind(eltern).execute(&mut *tx).await?;
    sqlx::query("UPDATE medien_ordner SET eltern_id = $2 WHERE eltern_id = $1").bind(id).bind(eltern).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM medien_ordner WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(json!({"id":id,"eltern":eltern}))
}
/// Das Ordnerbild mit seinem Medientyp (404, wenn es den Ordner oder sein Bild nicht gibt).
pub(super) async fn bild(z: &Status, id: Uuid) -> Ergebnis<Response> {
    let b: Option<(Option<Vec<u8>>, Option<String>)> = sqlx::query_as("SELECT bild, bild_typ FROM medien_ordner WHERE id = $1").bind(id).fetch_optional(&z.db).await?;
    let (daten, typ) = b.ok_or_else(ordner_fehlt)?;
    let daten = daten.ok_or_else(ordner_fehlt)?;
    // Nur Bildtypen, die jeder Browser sicher darstellt; die Spalte lässt keine anderen zu.
    let typ = typ.as_deref().and_then(|t| erkennen::BILDTYPEN.iter().find(|x| **x == t)).copied().unwrap_or("image/png");
    let mut r = Response::new(Body::from(daten));
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(typ));
    r.headers_mut().insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    // Wie jede andere Bildantwort: ein Bild, das nichts ausführen darf, auch wenn es geöffnet wird.
    r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; sandbox"));
    Ok(r)
}
