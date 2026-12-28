//! `Zeitpunkt` und `Datum` in SQLite: als TEXT in fester Form.
//!
//! Ein Zeitpunkt steht in UTC mit genau sechs Nachkommastellen (`2026-12-04T06:37:38.123456Z`),
//! ein Tag als `2026-12-04`. Weil jede Stelle eine feste Breite hat, sortiert SQLite den Text in
//! zeitlicher Reihenfolge, und Vergleiche in SQL (`<`, `BETWEEN`, `ORDER BY`) gelten der Zeit.
//! Feinere Bruchteile als Mikrosekunden werden beim Schreiben abgeschnitten (wie zuvor in
//! PostgreSQL); ein gelesener Wert geht unverändert wieder hinein.
//!
//! Beim Lesen gilt jeder Zeitpunkt nach RFC 3339; anderer Versatz wird umgerechnet. Die Form von
//! SQLite selbst (`2026-12-04 06:37:38`, ohne Zone, in UTC) gilt ebenfalls, damit auch Werte aus
//! eingebauten Datumsfunktionen lesbar sind.

use super::{Datum, Zeitpunkt};
use sqlx::encode::IsNull;
use sqlx::error::BoxDynError;
use sqlx::sqlite::{SqliteArgumentsBuffer, SqliteTypeInfo, SqliteValueRef};
use sqlx::{Decode, Encode, Sqlite, Type};

impl Zeitpunkt {
    /// Die Form in der Datenbank.
    pub fn datenbanktext(self) -> String { self.rfc3339_mikros() }

    fn aus_datenbanktext(s: &str) -> Option<Zeitpunkt> {
        Zeitpunkt::rfc3339_lesen(s).or_else(|| Zeitpunkt::lesen_mit(s, "%Y-%m-%d %H:%M:%S%.f"))
    }
}

impl Type<Sqlite> for Zeitpunkt {
    fn type_info() -> SqliteTypeInfo { <String as Type<Sqlite>>::type_info() }
    fn compatible(ty: &SqliteTypeInfo) -> bool { <String as Type<Sqlite>>::compatible(ty) }
}

impl Encode<'_, Sqlite> for Zeitpunkt {
    fn encode_by_ref(&self, buf: &mut SqliteArgumentsBuffer) -> Result<IsNull, BoxDynError> {
        Encode::<Sqlite>::encode(self.datenbanktext(), buf)
    }
}

impl<'r> Decode<'r, Sqlite> for Zeitpunkt {
    fn decode(v: SqliteValueRef<'r>) -> Result<Zeitpunkt, BoxDynError> {
        let s = <&str as Decode<Sqlite>>::decode(v)?;
        Zeitpunkt::aus_datenbanktext(s).ok_or_else(|| format!("„{s}“ ist kein Zeitpunkt der Datenbank").into())
    }
}

impl Type<Sqlite> for Datum {
    fn type_info() -> SqliteTypeInfo { <String as Type<Sqlite>>::type_info() }
    fn compatible(ty: &SqliteTypeInfo) -> bool { <String as Type<Sqlite>>::compatible(ty) }
}

impl Encode<'_, Sqlite> for Datum {
    fn encode_by_ref(&self, buf: &mut SqliteArgumentsBuffer) -> Result<IsNull, BoxDynError> {
        Encode::<Sqlite>::encode(self.to_string(), buf)
    }
}

impl<'r> Decode<'r, Sqlite> for Datum {
    fn decode(v: SqliteValueRef<'r>) -> Result<Datum, BoxDynError> {
        let s = <&str as Decode<Sqlite>>::decode(v)?;
        Datum::lesen_mit(s, "%Y-%m-%d").ok_or_else(|| format!("„{s}“ ist kein Tag der Datenbank").into())
    }
}
