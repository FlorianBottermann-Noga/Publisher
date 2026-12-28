//! Zeitpunkte und Kalendertage in SQLite (`zeit/datenbank.rs`): TEXT in fester Form, Hin- und
//! Rückweg, `NULL`, Bruchteile feiner als eine Mikrosekunde, die Form von SQLite selbst, „jetzt“
//! aus der Sicht `uhr` und die Sortierung als Text.

use publisher::db::{self, Pool};
use publisher::zeit::{Datum, Dauer, Zeitpunkt};

async fn datenbank() -> (tempfile::TempDir, Pool) {
    let d = tempfile::tempdir().expect("tempdir");
    let pool = db::oeffnen(&d.path().join("probe.sqlite")).await.expect("öffnen");
    db::migrieren(&pool).await.expect("migrieren");
    (d, pool)
}

fn z(sek: i64, nanos: u32) -> Zeitpunkt { Zeitpunkt::aus_unix(sek, nanos).unwrap() }

#[tokio::test]
async fn zeitpunkte_hin_und_zurueck() {
    let (_d, pool) = datenbank().await;
    let faelle = [
        (z(1794907800, 0), "2026-11-17T09:30:00.000000Z"),
        (z(1794907800, 123_456_000), "2026-11-17T09:30:00.123456Z"),
        (z(1794907800, 500_000_000), "2026-11-17T09:30:00.500000Z"),
        (z(1794907800, 1_000), "2026-11-17T09:30:00.000001Z"),
        // Feiner als Mikrosekunden: abgeschnitten.
        (z(1794907800, 123_456_789), "2026-11-17T09:30:00.123456Z"),
        (z(1794907800, 999), "2026-11-17T09:30:00.000000Z"),
        (z(-1, 500_000_000), "1969-12-31T23:59:59.500000Z"),
        (z(1709208000, 0), "2024-02-29T12:00:00.000000Z"),
        (z(-62135596800, 0), "0001-01-01T00:00:00.000000Z"),
    ];
    for (t, text) in faelle {
        let (s, art): (String, String) = sqlx::query_as("SELECT $1, typeof($1)").bind(t).fetch_one(&pool).await.unwrap();
        assert_eq!((s.as_str(), art.as_str()), (text, "text"), "{t:?}");
        let r: Zeitpunkt = sqlx::query_scalar("SELECT $1").bind(t).fetch_one(&pool).await.unwrap();
        assert_eq!(r.rfc3339_mikros(), text);
        // Ein gelesener Wert geht unverändert wieder hinein.
        let r2: Zeitpunkt = sqlx::query_scalar("SELECT $1").bind(r).fetch_one(&pool).await.unwrap();
        assert_eq!(r2, r);
    }
    let n: Option<Zeitpunkt> = sqlx::query_scalar("SELECT $1").bind(None::<Zeitpunkt>).fetch_one(&pool).await.unwrap();
    assert_eq!(n, None);
    let n: Option<Zeitpunkt> = sqlx::query_scalar("SELECT NULL").fetch_one(&pool).await.unwrap();
    assert_eq!(n, None);
}

/// Andere Formen werden gelesen und umgerechnet: RFC 3339 mit Versatz und die Form von SQLite
/// (`datetime()`, ohne Zone, in UTC). Was kein Zeitpunkt ist, ist ein Fehler.
#[tokio::test]
async fn andere_formen_lesen() {
    let (_d, pool) = datenbank().await;
    let faelle = [
        ("2026-11-17T10:30:00.123456+01:00", "2026-11-17T09:30:00.123456Z"),
        ("2026-11-17T09:30:00Z", "2026-11-17T09:30:00.000000Z"),
        ("2026-11-17 09:30:00", "2026-11-17T09:30:00.000000Z"),
        ("2026-11-17 09:30:00.5", "2026-11-17T09:30:00.500000Z"),
    ];
    for (roh, erwartet) in faelle {
        let t: Zeitpunkt = sqlx::query_scalar("SELECT $1").bind(roh).fetch_one(&pool).await.unwrap();
        assert_eq!(t.rfc3339_mikros(), erwartet, "{roh}");
    }
    let t: Zeitpunkt = sqlx::query_scalar("SELECT datetime('2026-11-17T09:30:00Z', '+1 day')").fetch_one(&pool).await.unwrap();
    assert_eq!(t.rfc3339_mikros(), "2026-11-18T09:30:00.000000Z");
    assert!(sqlx::query_scalar::<_, Zeitpunkt>("SELECT 'gestern'").fetch_one(&pool).await.is_err());
    assert!(sqlx::query_scalar::<_, Zeitpunkt>("SELECT 1794907800").fetch_one(&pool).await.is_err(), "Zahlen sind keine Zeitpunkte");
}

/// `db::JETZT` und die Vorgaben der Spalten haben dieselbe Form wie geschriebene Zeitpunkte.
#[tokio::test]
async fn jetzt_in_sql() {
    let (_d, pool) = datenbank().await;
    let vorher = Zeitpunkt::jetzt();
    let t: Zeitpunkt = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT {}", db::JETZT))).fetch_one(&pool).await.unwrap();
    let text: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT {}", db::JETZT))).fetch_one(&pool).await.unwrap();
    assert_eq!(text.len(), "2026-11-17T09:30:00.123456Z".len());
    assert!(text.ends_with("000Z"), "SQLite rechnet auf Millisekunden: {text}");
    assert!((t - vorher).ganze_sekunden().abs() < 5);

    sqlx::query("INSERT INTO einstellungen (schluessel, wert) VALUES ('probe', '1')").execute(&pool).await.unwrap();
    let geaendert: String = sqlx::query_scalar("SELECT geaendert FROM einstellungen WHERE schluessel = 'probe'").fetch_one(&pool).await.unwrap();
    assert_eq!(geaendert.len(), text.len());
    assert!(Zeitpunkt::rfc3339_lesen(&geaendert).is_some());
}

/// Weil jede Stelle eine feste Breite hat, sortiert der Text wie die Zeit (Jahre 1 bis 9999).
#[tokio::test]
async fn text_sortiert_wie_die_zeit() {
    let (_d, pool) = datenbank().await;
    let basis = z(1794907800, 0);
    let mut zeiten = vec![
        basis,
        basis + Dauer::tage(1),
        basis - Dauer::tage(10_000),
        z(1794907800, 1_000),
        z(1794907800, 999_999_000),
        z(-62135596800, 0),
        // Der späteste Zeitpunkt, den jiff kennt, liegt am 30. 12. 9999.
        z(253402128000, 0),
    ];
    let liste: Vec<String> = zeiten.iter().map(|t| t.datenbanktext()).collect();
    let sortiert: Vec<Zeitpunkt> =
        sqlx::query_scalar("SELECT value FROM json_each($1) ORDER BY value").bind(db::liste(&liste)).fetch_all(&pool).await.unwrap();
    zeiten.sort();
    assert_eq!(sortiert, zeiten);
    let spaeter: i64 = sqlx::query_scalar("SELECT count(*) FROM json_each($1) WHERE value > $2")
        .bind(db::liste(&liste))
        .bind(basis)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(spaeter, 4);
}

#[tokio::test]
async fn kalendertage_hin_und_zurueck() {
    let (_d, pool) = datenbank().await;
    for (d, text) in [((2026, 11, 17), "2026-11-17"), ((1999, 12, 31), "1999-12-31"), ((2000, 2, 29), "2000-02-29"), ((1, 1, 1), "0001-01-01")] {
        let d = Datum::aus_jmt(d.0, d.1, d.2).unwrap();
        let (r, s): (Datum, String) = sqlx::query_as("SELECT $1, $1").bind(d).fetch_one(&pool).await.unwrap();
        assert_eq!((r, s.as_str()), (d, text));
        assert_eq!(r.to_string(), text);
    }
    let n: Option<Datum> = sqlx::query_scalar("SELECT NULL").fetch_one(&pool).await.unwrap();
    assert_eq!(n, None);
    let heute: Datum = sqlx::query_scalar("SELECT date('2026-11-17T23:30:00Z')").fetch_one(&pool).await.unwrap();
    assert_eq!(heute.to_string(), "2026-11-17");
    assert!(sqlx::query_scalar::<_, Datum>("SELECT '17.11.2026'").fetch_one(&pool).await.is_err());
}
