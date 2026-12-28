//! SQLite: eine Datei je Website (`werkstatt.sqlite` im Ordner der Website), Migrationen und
//! Einstellungen.
//!
//! Regeln für SQL in Publisher (docs/UMBAU.md › 12):
//!
//! - **Zeitpunkte** sind TEXT in UTC mit genau sechs Nachkommastellen
//!   (`2026-12-04T06:37:38.123456Z`). So schreibt sie `Zeitpunkt` (`zeit/datenbank.rs`); in SQL
//!   liefert [`JETZT`] den Augenblick in derselben Form. Text und Zeit sortieren dadurch gleich.
//! - **Kennungen** (`uuid`) sind BLOBs mit 16 Bytes, so wie sqlx `Uuid` schreibt und liest.
//! - **JSON** ist TEXT und wird mit den JSON-Funktionen von SQLite gelesen.
//! - **Listen als Argument** gehen als JSON-Text hinein und werden mit `json_each` gelesen
//!   ([`liste`], [`kennungen`] mit `unhex(value)`).
//! - **Schreibende Transaktionen** beginnen mit `BEGIN IMMEDIATE` ([`schreiben`]): Sie halten die
//!   Schreibsperre ab dem ersten Lesen, also kann niemand dazwischen schreiben. Das ersetzt
//!   `FOR UPDATE` und die Sperren von PostgreSQL.

use crate::fehler::Ergebnis;
use serde_json::Value;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use std::path::Path;
use std::time::Duration;
use uuid::Uuid;

pub type Db = sqlx::Sqlite;
pub type Pool = sqlx::SqlitePool;
pub type Tx<'a> = sqlx::Transaction<'a, Db>;

/// Der Augenblick in SQL, in der Form der gespeicherten Zeitpunkte. Innerhalb einer Anweisung ist
/// er überall derselbe. Die Sicht `uhr` legt Migration 0001 an.
pub const JETZT: &str = "(SELECT jetzt FROM uhr)";

/// SQL, das zur Laufzeit aus festen Teilen entsteht: Konstanten wie [`JETZT`], Spaltenlisten und
/// Spaltennamen aus festen Tabellen im Code, Platzhalter `$n`. Nie aus Eingaben; Werte gehen immer
/// über `bind`. sqlx verlangt dafür `AssertSqlSafe`, damit jede solche Stelle auffällt.
macro_rules! sql {
    ($($teil:tt)*) => { ::sqlx::AssertSqlSafe(format!($($teil)*)) };
}
pub(crate) use sql;

/// Öffnet die Datenbank einer Website und legt die Datei an, wenn es sie noch nicht gibt.
///
/// WAL, damit Lesende nie auf Schreibende warten; `synchronous = FULL`, damit ein bestätigter
/// Commit auch einen Stromausfall übersteht; Fremdschlüssel immer an; `secure_delete`, damit
/// Gelöschtes (etwa ein Brief) nicht in freien Seiten der Datei liegen bleibt.
pub async fn oeffnen(datei: &Path) -> Result<Pool, sqlx::Error> {
    nur_fuer_den_eigentuemer(datei)?;
    let optionen = SqliteConnectOptions::new()
        .filename(datei)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Full)
        .foreign_keys(true)
        .pragma("secure_delete", "ON")
        .busy_timeout(Duration::from_secs(10))
        .collation("natuerlich", natuerlich);
    SqlitePoolOptions::new().max_connections(8).acquire_timeout(Duration::from_secs(30)).connect_with(optionen).await
}

/// Unter Unix ist die Datenbank nur für den Eigentümer lesbar (0600, `crate::rechte`). SQLite gibt
/// `-wal` und `-shm` die Rechte der Datenbank; eine neue Datenbank legt die Werkstatt deshalb selbst
/// als leere Datei mit 0600 an (eine leere Datei ist eine leere Datenbank). Rechte aus einer
/// früheren Fassung setzt sie dabei zurück.
fn nur_fuer_den_eigentuemer(datei: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, crate::rechte::DATEI);
        match o.open(datei) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
        for endung in ["", "-wal", "-shm"] {
            let mut name = datei.as_os_str().to_owned();
            name.push(endung);
            crate::rechte::datei(Path::new(&name))?;
        }
    }
    #[cfg(not(unix))]
    let _ = datei;
    Ok(())
}

/// Die Sortierfolge `natuerlich` (`ORDER BY titel COLLATE natuerlich`), wie im Wörterbuch
/// (DIN 5007-1): Umlaute und andere Zeichen mit Akzent wie ihr Grundbuchstabe, ß wie ss, ohne
/// Unterschied von Groß- und Kleinschreibung. Das eingebaute `NOCASE` kennt nur ASCII. Bei
/// Gleichheit entscheiden erst die Akzente, dann der genaue Text, damit die Folge fest ist.
pub fn natuerlich(a: &str, b: &str) -> std::cmp::Ordering {
    grund(a).cmp(&grund(b)).then_with(|| klein(a).cmp(&klein(b))).then_with(|| a.cmp(b))
}

/// Ohne Akzente und Groß- und Kleinschreibung, ß als ss.
fn grund(s: &str) -> String {
    use unicode_normalization::char::is_combining_mark;
    use unicode_normalization::UnicodeNormalization;
    let mut aus = String::with_capacity(s.len());
    for c in s.nfd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase) {
        if c == 'ß' {
            aus.push_str("ss");
        } else {
            aus.push(c);
        }
    }
    aus
}

fn klein(s: &str) -> String { s.chars().flat_map(char::to_lowercase).collect() }

/// Spielt alle Migrationen ein. Sie liegen im Programm (`migrationen/`), damit Programm und
/// Schema immer zusammenpassen.
pub async fn migrieren(pool: &Pool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrationen").run(pool).await
}

/// Die höchste eingespielte Migration (für Sicherungen und Kompatibilitätsprüfungen).
pub async fn schema_stand(pool: &Pool) -> Ergebnis<i64> {
    let v: Option<i64> = sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations WHERE success").fetch_one(pool).await?;
    Ok(v.unwrap_or(0))
}

/// Der Stand einer Datenbank, die schon Migrationen hat; `None` für eine neue (leere) Datei.
pub async fn schema_falls_vorhanden(pool: &Pool) -> Ergebnis<Option<i64>> {
    let da: i64 = sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = '_sqlx_migrations'").fetch_one(pool).await?;
    if da == 0 {
        return Ok(None);
    }
    Ok(Some(schema_stand(pool).await?))
}

/// Eine Transaktion, die schreiben wird: hält die Schreibsperre der Datei von Anfang an.
pub async fn schreiben(pool: &Pool) -> Ergebnis<Tx<'static>> {
    Ok(pool.begin_with("BEGIN IMMEDIATE").await?)
}

pub async fn einstellung(pool: &Pool, schluessel: &str) -> Ergebnis<Option<Value>> {
    Ok(sqlx::query_scalar("SELECT wert FROM einstellungen WHERE schluessel = $1").bind(schluessel).fetch_optional(pool).await?)
}

pub async fn einstellung_setzen(pool: &Pool, schluessel: &str, wert: &Value) -> Ergebnis<()> {
    sqlx::query(
        "INSERT INTO einstellungen (schluessel, wert, geaendert) VALUES ($1, $2, (SELECT jetzt FROM uhr)) \
         ON CONFLICT (schluessel) DO UPDATE SET wert = excluded.wert, geaendert = excluded.geaendert",
    )
    .bind(schluessel)
    .bind(wert)
    .execute(pool)
    .await?;
    Ok(())
}

/// Nach dem endgültigen Löschen (etwa eines Briefs): `secure_delete` überschreibt die Seiten nur in
/// der neuen Fassung, die im WAL landet. Die alte Fassung steht noch im WAL (bis SQLite es
/// überschreibt) und in der Datei der Datenbank (bis zum nächsten Checkpoint). Ein Checkpoint mit
/// `TRUNCATE` schreibt alles in die Datenbank und leert das WAL. Hält gerade jemand einen Lesezugriff
/// offen, gelingt das nicht ganz; dann holt der nächste Checkpoint es nach, und nur das
/// Programmprotokoll sagt es.
pub async fn wal_leeren(pool: &Pool) -> Ergebnis<()> {
    let (besetzt, _, _): (i64, i64, i64) = sqlx::query_as("PRAGMA wal_checkpoint(TRUNCATE)").fetch_one(pool).await?;
    if besetzt != 0 {
        tracing::warn!("Datenbank: WAL nicht geleert, weil gerade gelesen wird; das holt der nächste Checkpoint nach.");
    }
    Ok(())
}

/// Eine Liste als Argument für `json_each($n)` (Texte, Zahlen).
pub fn liste<T: serde::Serialize>(werte: &[T]) -> String {
    serde_json::to_string(werte).unwrap_or_else(|_| "[]".into())
}

/// Kennungen als Argument: `… IN (SELECT unhex(value) FROM json_each($n))`.
pub fn kennungen(ids: &[Uuid]) -> String {
    liste(&ids.iter().map(|i| i.simple().to_string()).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn schema_jetzt_listen_und_schreibsperre() {
        let ordner = tempfile_ordner();
        let pool = oeffnen(&ordner.join("werkstatt.sqlite")).await.unwrap();
        migrieren(&pool).await.unwrap();
        assert!(schema_stand(&pool).await.unwrap() >= 1);

        // Mitgebautes SQLite ab 3.54.0 (RUSTSEC-2026-0459: Seitencache mit fremder WAL-Datei).
        let fassung: String = sqlx::query_scalar("SELECT sqlite_version()").fetch_one(&pool).await.unwrap();
        let teile: Vec<u32> = fassung.split('.').map(|t| t.parse().unwrap()).collect();
        assert!((teile[0], teile[1]) >= (3, 54), "SQLite {fassung}");

        let jetzt: String = sqlx::query_scalar(crate::db::sql!("SELECT {JETZT}")).fetch_one(&pool).await.unwrap();
        assert_eq!(jetzt.len(), "2026-12-04T06:37:38.123456Z".len(), "{jetzt}");
        let gelesen = crate::zeit::Zeitpunkt::rfc3339_lesen(&jetzt).expect("lesbar");
        assert!((crate::zeit::Zeitpunkt::jetzt() - gelesen).ganze_sekunden().abs() < 5);

        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM json_each($1) WHERE unhex(value) IN ($2, $3)")
            .bind(kennungen(&[a, b]))
            .bind(a)
            .bind(b)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(n, 2);

        einstellung_setzen(&pool, "probe", &serde_json::json!({"a": 1})).await.unwrap();
        assert_eq!(einstellung(&pool, "probe").await.unwrap(), Some(serde_json::json!({"a": 1})));

        let mut tx = schreiben(&pool).await.unwrap();
        sqlx::query("UPDATE einstellungen SET wert = '2' WHERE schluessel = 'probe'").execute(&mut *tx).await.unwrap();
        tx.commit().await.unwrap();

        let folge: Vec<String> =
            sqlx::query_scalar("SELECT value FROM json_each('[\"Zebra\",\"äpfel\",\"Birne\",\"Äpfel\"]') ORDER BY value COLLATE natuerlich")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(folge, ["Äpfel", "äpfel", "Birne", "Zebra"]);
        let _ = std::fs::remove_dir_all(&ordner);
    }

    /// Gelöschtes steht trotz `secure_delete` noch im WAL; erst [`wal_leeren`] tilgt es aus WAL und
    /// Datenbank.
    #[tokio::test]
    async fn geloeschtes_bleibt_nicht_im_wal() {
        let ordner = tempfile_ordner();
        let datei = ordner.join("werkstatt.sqlite");
        let pool = oeffnen(&datei).await.unwrap();
        let marke = "Brief-mit-Inhalt-0123456789";
        sqlx::query("CREATE TABLE b (t TEXT)").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO b VALUES ($1)").bind(marke).execute(&pool).await.unwrap();
        sqlx::query("DELETE FROM b").execute(&pool).await.unwrap();
        let wal = ordner.join("werkstatt.sqlite-wal");
        let enthaelt = |p: &Path| std::fs::read(p).unwrap_or_default().windows(marke.len()).any(|w| w == marke.as_bytes());
        assert!(enthaelt(&wal), "ohne Checkpoint steht der gelöschte Text noch im WAL");
        wal_leeren(&pool).await.unwrap();
        assert!(!enthaelt(&wal) && !enthaelt(&datei));
        assert_eq!(std::fs::metadata(&wal).map(|m| m.len()).unwrap_or(0), 0);
        pool.close().await;
        let _ = std::fs::remove_dir_all(&ordner);
    }

    #[test]
    fn natuerlich_wie_im_woerterbuch() {
        use std::cmp::Ordering::*;
        assert_eq!(natuerlich("öl", "Pflaume"), Less, "Umlaut wie sein Grundbuchstabe");
        assert_eq!(natuerlich("Äpfel", "Apfelsine"), Less);
        assert_eq!(natuerlich("Äpfel", "Apfel"), Greater, "bei gleichem Grund: ohne Akzent zuerst");
        assert_eq!(natuerlich("Straße", "Strasse"), Greater);
        assert_eq!(natuerlich("Straße", "Strassen"), Less, "ß wie ss");
        assert_eq!(natuerlich("Ärger", "ärger"), Less);
        assert_eq!(natuerlich("apfel", "Birne"), Less);
        assert_eq!(natuerlich("x", "x"), Equal);
    }

    fn tempfile_ordner() -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("publisher-db-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&p).unwrap();
        p
    }
}
