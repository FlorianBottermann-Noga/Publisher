//! Zeit im Kern: Zeitpunkte (UTC), Kalendertage, Dauern, Zeitpunkte mit Versatz und die
//! Ortszeit des Servers, gerechnet mit jiff.
//!
//! Jedes Format, das der Kern mit Zeiten ausgibt oder speichert (JSON der Befehle, Hashkette des
//! Audits, Signaturen und Manifeste der Sicherungen, Dateinamen, Kopfzeilen, Feeds), und jede
//! Annahme beim Lesen liegt hier an einer Stelle. Beides ist Zeichen für Zeichen das, was der
//! Kern bis 0.23 über chrono 0.4 schrieb und las; die Tests in `zeit/tests.rs` halten es mit
//! wörtlichen Erwartungen fest.
//!
//! Darstellbar sind die Jahre -9999 bis 9999 (jiff). Was darüber hinausgeht (aus der Datenbank,
//! beim Rechnen), wird auf den ersten bzw. letzten darstellbaren Zeitpunkt begrenzt, statt den
//! Server anhalten zu lassen; beim Lesen von Text gilt es als ungültig.

mod datenbank;
mod lesen;
#[cfg(test)]
mod tests;

use jiff::civil;
use jiff::tz::{AmbiguousOffset, Offset, TimeZone};
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use std::fmt::{self, Write as _};
use std::ops::{Add, Sub};
use std::str::FromStr;

/// Ein Zeitpunkt, auf die Nanosekunde genau, immer in UTC.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Zeitpunkt(Timestamp);

/// Ein Kalendertag ohne Uhrzeit und Zone.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Datum(civil::Date);

/// Eine Zeitspanne mit Vorzeichen.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
pub struct Dauer(SignedDuration);

/// Ein Zeitpunkt mit dem Versatz, mit dem er angegeben wurde (Termine nach RFC 3339).
/// Vergleiche gelten dem Zeitpunkt, nicht dem Versatz.
#[derive(Clone, Copy, Debug)]
pub struct ZeitpunktMitVersatz {
    zeit: Timestamp,
    versatz: Offset,
}

/// Ein Zeitpunkt in der Zeitzone des Servers (Termine der geplanten Sicherungen). Die Zone
/// bestimmt jiff wie zuvor chrono: `TZ`, sonst `/etc/localtime`, sonst UTC.
#[derive(Clone, Debug)]
pub struct Ortszeit {
    zeit: Timestamp,
    zone: TimeZone,
}

/// Wie die Sekunden nach RFC 3339 geschrieben werden.
#[derive(Clone, Copy)]
enum Bruch {
    Keiner,
    Millis,
    Mikros,
    /// Nur so viele Stellen wie nötig: keine, 3, 6 oder 9.
    Auto,
}

/// `JJJJ-MM-TT`; Jahre außerhalb von 0 bis 9999 mit Vorzeichen (`-0001`, `+10000`).
fn datum_schreiben(aus: &mut String, d: civil::Date) {
    let j = i32::from(d.year());
    if (0..=9999).contains(&j) {
        let _ = write!(aus, "{j:04}");
    } else {
        let _ = write!(aus, "{j:+05}");
    }
    let _ = write!(aus, "-{:02}-{:02}", d.month(), d.day());
}

/// RFC 3339 eines Zeitpunkts in der Ortszeit des Versatzes, bei null mit `Z` oder `+00:00`.
fn rfc3339_schreiben(z: Timestamp, versatz: Offset, bruch: Bruch, mit_z: bool) -> String {
    let t = versatz.to_datetime(z);
    let mut aus = String::with_capacity(32);
    datum_schreiben(&mut aus, t.date());
    let _ = write!(aus, "T{:02}:{:02}:{:02}", t.hour(), t.minute(), t.second());
    let n = t.subsec_nanosecond();
    let _ = match bruch {
        Bruch::Keiner => Ok(()),
        Bruch::Millis => write!(aus, ".{:03}", n / 1_000_000),
        Bruch::Mikros => write!(aus, ".{:06}", n / 1_000),
        Bruch::Auto if n == 0 => Ok(()),
        Bruch::Auto if n % 1_000_000 == 0 => write!(aus, ".{:03}", n / 1_000_000),
        Bruch::Auto if n % 1_000 == 0 => write!(aus, ".{:06}", n / 1_000),
        Bruch::Auto => write!(aus, ".{n:09}"),
    };
    let s = versatz.seconds();
    if s == 0 && mit_z {
        aus.push('Z');
    } else {
        let m = s.unsigned_abs() / 60;
        let _ = write!(aus, "{}{:02}:{:02}", if s < 0 { '-' } else { '+' }, m / 60, m % 60);
    }
    aus
}

fn begrenzt(n: i128) -> Timestamp {
    Timestamp::from_nanosecond(n).unwrap_or(if n < 0 { Timestamp::MIN } else { Timestamp::MAX })
}

/// Teile eines gelesenen Zeitpunkts mit Versatz zu einem Zeitpunkt.
fn zeitpunkt_aus(t: &lesen::Teile) -> Option<(Timestamp, Offset)> {
    let versatz = Offset::from_seconds(t.versatz_pruefen()?).ok()?;
    Some((versatz.to_timestamp(t.ortszeit()?).ok()?, versatz))
}

impl Zeitpunkt {
    pub const UNIX_EPOCHE: Zeitpunkt = Zeitpunkt(Timestamp::UNIX_EPOCH);
    /// Der früheste und der späteste darstellbare Zeitpunkt.
    pub const MIN: Zeitpunkt = Zeitpunkt(Timestamp::MIN);
    pub const MAX: Zeitpunkt = Zeitpunkt(Timestamp::MAX);

    pub fn jetzt() -> Zeitpunkt { Zeitpunkt(Timestamp::now()) }

    /// Sekunden und Nanosekunden (unter einer Sekunde) seit 1970.
    pub fn aus_unix(sekunden: i64, nanos: u32) -> Option<Zeitpunkt> {
        if nanos >= 1_000_000_000 {
            return None;
        }
        Timestamp::from_nanosecond(i128::from(sekunden) * 1_000_000_000 + i128::from(nanos)).ok().map(Zeitpunkt)
    }

    pub fn aus_unix_sekunden(sekunden: i64) -> Option<Zeitpunkt> { Self::aus_unix(sekunden, 0) }

    pub fn aus_unix_millis(millis: i64) -> Option<Zeitpunkt> { Timestamp::from_millisecond(millis).ok().map(Zeitpunkt) }

    /// Eine Zeit des Dateisystems; außerhalb des Darstellbaren begrenzt.
    pub fn aus_systemzeit(t: std::time::SystemTime) -> Zeitpunkt {
        Zeitpunkt(Timestamp::try_from(t).unwrap_or_else(|_| if t < std::time::UNIX_EPOCH { Timestamp::MIN } else { Timestamp::MAX }))
    }

    /// Ein Zeitpunkt aus Tag und Uhrzeit in UTC.
    pub fn aus_utc(jahr: i32, monat: u32, tag: u32, stunde: u32, minute: u32, sekunde: u32) -> Option<Zeitpunkt> {
        let t = civil::DateTime::new(
            i16::try_from(jahr).ok()?, i8::try_from(monat).ok()?, i8::try_from(tag).ok()?,
            i8::try_from(stunde).ok()?, i8::try_from(minute).ok()?, i8::try_from(sekunde).ok()?, 0,
        ).ok()?;
        Offset::UTC.to_timestamp(t).ok().map(Zeitpunkt)
    }

    fn nanos(self) -> i128 { self.0.as_nanosecond() }
    fn zivil(self) -> civil::DateTime { Offset::UTC.to_datetime(self.0) }

    /// Ganze Sekunden seit 1970, abgerundet (vor 1970 also weg von null).
    pub fn unix_sekunden(self) -> i64 { self.nanos().div_euclid(1_000_000_000) as i64 }
    /// Mikrosekunden seit 1970, abgerundet.
    pub fn unix_mikros(self) -> i64 { self.nanos().div_euclid(1_000) as i64 }

    /// RFC 3339 mit `+00:00` und so vielen Bruchstellen wie nötig (0, 3, 6 oder 9).
    pub fn rfc3339(self) -> String { rfc3339_schreiben(self.0, Offset::UTC, Bruch::Auto, false) }
    /// RFC 3339 auf Sekunden mit `Z`.
    pub fn rfc3339_sekunden(self) -> String { rfc3339_schreiben(self.0, Offset::UTC, Bruch::Keiner, true) }
    pub fn rfc3339_millis(self) -> String { rfc3339_schreiben(self.0, Offset::UTC, Bruch::Millis, true) }
    pub fn rfc3339_mikros(self) -> String { rfc3339_schreiben(self.0, Offset::UTC, Bruch::Mikros, true) }
    /// Die Form in JSON (serde) und in `Debug`: wie [`Self::rfc3339`], aber mit `Z`.
    fn rfc3339_z(self) -> String { rfc3339_schreiben(self.0, Offset::UTC, Bruch::Auto, true) }

    /// Formatiert nach einem Muster im Stil von `strftime`, in UTC. Der Kern braucht nur
    /// `%Y %m %d %H %M %S`, `%-m %-d` (ohne führende Null), `%.6f` (Punkt und sechs Stellen),
    /// `%6f` (sechs Stellen) und `%%`; jede andere Angabe ist ein Fehler im Programm.
    pub fn formatieren(self, muster: &str) -> String {
        let t = self.zivil();
        let mikros = t.subsec_nanosecond() / 1_000;
        let mut aus = String::with_capacity(muster.len() + 8);
        let mut rest = muster;
        while let Some(i) = rest.find('%') {
            aus.push_str(&rest[..i]);
            rest = &rest[i..];
            let (laenge, _) = match rest.as_bytes().get(1..3) {
                Some(b"-m") => (3, write!(aus, "{}", t.month())),
                Some(b"-d") => (3, write!(aus, "{}", t.day())),
                Some(b"6f") => (3, write!(aus, "{mikros:06}")),
                Some(b".6") if rest[3..].starts_with('f') => (4, write!(aus, ".{mikros:06}")),
                _ => match rest.as_bytes().get(1) {
                    Some(b'Y') => {
                        let j = i32::from(t.year());
                        (2, if (0..=9999).contains(&j) { write!(aus, "{j:04}") } else { write!(aus, "{j:+05}") })
                    }
                    Some(b'm') => (2, write!(aus, "{:02}", t.month())),
                    Some(b'd') => (2, write!(aus, "{:02}", t.day())),
                    Some(b'H') => (2, write!(aus, "{:02}", t.hour())),
                    Some(b'M') => (2, write!(aus, "{:02}", t.minute())),
                    Some(b'S') => (2, write!(aus, "{:02}", t.second())),
                    Some(b'%') => (2, write!(aus, "%")),
                    _ => panic!("Muster „{muster}“ enthält eine Angabe, die der Kern nicht formatiert"),
                },
            };
            rest = &rest[laenge..];
        }
        aus.push_str(rest);
        aus
    }

    pub fn datum(self) -> Datum { Datum(self.zivil().date()) }
    pub fn jahr(self) -> i32 { i32::from(self.zivil().year()) }
    pub fn monat(self) -> u32 { self.zivil().month() as u32 }
    pub fn tag(self) -> u32 { self.zivil().day() as u32 }
    pub fn stunde(self) -> u32 { self.zivil().hour() as u32 }
    pub fn minute(self) -> u32 { self.zivil().minute() as u32 }
    pub fn sekunde(self) -> u32 { self.zivil().second() as u32 }

    /// RFC 3339 streng (vierstelliges Jahr, `T`/`t`/Leerzeichen, Versatz `Z` oder `±hh:mm`),
    /// nach UTC umgerechnet.
    pub fn rfc3339_lesen(s: &str) -> Option<Zeitpunkt> { ZeitpunktMitVersatz::rfc3339_lesen(s).map(|t| t.utc()) }

    /// RFC 2822 (E-Mail, HTTP), nach UTC umgerechnet.
    pub fn rfc2822_lesen(s: &str) -> Option<Zeitpunkt> { zeitpunkt_aus(&lesen::rfc2822(s)?).map(|t| Zeitpunkt(t.0)) }

    /// Tag und Uhrzeit ohne Zone nach einem Muster (`%Y %m %d %H %M %S %.f`), als UTC.
    pub fn lesen_mit(s: &str, muster: &str) -> Option<Zeitpunkt> {
        Offset::UTC.to_timestamp(lesen::nach_muster(s, muster)?.ortszeit()?).ok().map(Zeitpunkt)
    }

    /// `self + d`, `None` außerhalb des Darstellbaren.
    pub fn plus(self, d: Dauer) -> Option<Zeitpunkt> { self.0.checked_add(d.0).ok().map(Zeitpunkt) }
}

/// Wie serde und `FromStr` lasen: RFC 3339 locker (siehe `lesen::rfc3339_locker`).
impl FromStr for Zeitpunkt {
    type Err = String;
    fn from_str(s: &str) -> Result<Zeitpunkt, String> {
        lesen::rfc3339_locker(s).and_then(|t| zeitpunkt_aus(&t)).map(|t| Zeitpunkt(t.0)).ok_or_else(|| format!("„{s}“ ist kein Zeitpunkt nach RFC 3339"))
    }
}

impl fmt::Debug for Zeitpunkt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.rfc3339_z()) }
}

impl Serialize for Zeitpunkt {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.serialize_str(&self.rfc3339_z()) }
}

impl<'de> Deserialize<'de> for Zeitpunkt {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Zeitpunkt, D::Error> {
        struct Leser;
        impl serde::de::Visitor<'_> for Leser {
            type Value = Zeitpunkt;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("an RFC 3339 formatted date and time string") }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Zeitpunkt, E> { v.parse().map_err(E::custom) }
        }
        d.deserialize_str(Leser)
    }
}

/// Rechnen über das Darstellbare hinaus begrenzt auf [`Zeitpunkt::MIN`] bzw. [`Zeitpunkt::MAX`].
impl Add<Dauer> for Zeitpunkt {
    type Output = Zeitpunkt;
    fn add(self, d: Dauer) -> Zeitpunkt { Zeitpunkt(begrenzt(self.nanos() + d.0.as_nanos())) }
}

impl Sub<Dauer> for Zeitpunkt {
    type Output = Zeitpunkt;
    fn sub(self, d: Dauer) -> Zeitpunkt { Zeitpunkt(begrenzt(self.nanos() - d.0.as_nanos())) }
}

impl Sub for Zeitpunkt {
    type Output = Dauer;
    fn sub(self, b: Zeitpunkt) -> Dauer { Dauer(self.0.duration_since(b.0)) }
}

impl Dauer {
    pub const fn tage(n: i64) -> Dauer { Dauer(SignedDuration::from_hours(n.saturating_mul(24))) }
    pub const fn stunden(n: i64) -> Dauer { Dauer(SignedDuration::from_hours(n)) }
    pub const fn minuten(n: i64) -> Dauer { Dauer(SignedDuration::from_mins(n)) }
    pub const fn sekunden(n: i64) -> Dauer { Dauer(SignedDuration::from_secs(n)) }
    /// Ganze Tage, Stunden, Minuten, Sekunden; zur Null hin gerundet.
    pub fn ganze_tage(self) -> i64 { self.0.as_secs() / 86_400 }
    pub fn ganze_stunden(self) -> i64 { self.0.as_secs() / 3_600 }
    pub fn ganze_minuten(self) -> i64 { self.0.as_secs() / 60 }
    pub fn ganze_sekunden(self) -> i64 { self.0.as_secs() }
}

impl Datum {
    pub fn aus_jmt(jahr: i32, monat: u32, tag: u32) -> Option<Datum> {
        civil::Date::new(i16::try_from(jahr).ok()?, i8::try_from(monat).ok()?, i8::try_from(tag).ok()?).ok().map(Datum)
    }

    /// Ein Tag nach einem Muster (`%Y %m %d`).
    pub fn lesen_mit(s: &str, muster: &str) -> Option<Datum> { lesen::nach_muster(s, muster)?.datum().map(Datum) }

    pub fn jahr(self) -> i32 { i32::from(self.0.year()) }
    pub fn monat(self) -> u32 { self.0.month() as u32 }
    pub fn tag(self) -> u32 { self.0.day() as u32 }

    /// `n` Tage später (früher, wenn negativ); begrenzt auf den ersten bzw. letzten Tag.
    pub fn plus_tage(self, n: i64) -> Datum {
        let weiter = jiff::Span::new().try_days(n).ok().and_then(|s| self.0.checked_add(s).ok());
        Datum(weiter.unwrap_or(if n < 0 { civil::Date::MIN } else { civil::Date::MAX }))
    }

    pub fn naechster_tag(self) -> Option<Datum> { self.0.tomorrow().ok().map(Datum) }

    /// Tage von `b` bis hierher (negativ, wenn `b` später ist).
    pub fn tage_seit(self, b: Datum) -> i64 { self.0.duration_since(b.0).as_secs() / 86_400 }

    /// Mitternacht dieses Tages in UTC (begrenzt auf das Darstellbare).
    pub fn mitternacht_utc(self) -> Zeitpunkt {
        Zeitpunkt(Offset::UTC.to_timestamp(self.0.to_datetime(civil::Time::midnight())).unwrap_or(if self.0.year() < 0 { Timestamp::MIN } else { Timestamp::MAX }))
    }

    fn text(self) -> String {
        let mut aus = String::with_capacity(10);
        datum_schreiben(&mut aus, self.0);
        aus
    }
}

/// `JJJJ-MM-TT` (so auch in JSON).
impl fmt::Display for Datum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.text()) }
}

impl fmt::Debug for Datum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.text()) }
}

impl Serialize for Datum {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.serialize_str(&self.text()) }
}

impl ZeitpunktMitVersatz {
    /// RFC 3339 streng, der Versatz bleibt erhalten.
    pub fn rfc3339_lesen(s: &str) -> Option<ZeitpunktMitVersatz> {
        zeitpunkt_aus(&lesen::rfc3339_streng(s)?).map(|(zeit, versatz)| ZeitpunktMitVersatz { zeit, versatz })
    }
    pub fn utc(self) -> Zeitpunkt { Zeitpunkt(self.zeit) }
    /// Der Versatz zur UTC in ganzen Minuten, östlich positiv (`+01:00` ist 60).
    pub fn versatz_minuten(self) -> i32 { self.versatz.seconds() / 60 }
    /// Auf Sekunden, in der Ortszeit des Versatzes (`Z` bei null).
    pub fn rfc3339_sekunden(self) -> String { rfc3339_schreiben(self.zeit, self.versatz, Bruch::Keiner, true) }
}

impl PartialEq for ZeitpunktMitVersatz {
    fn eq(&self, b: &Self) -> bool { self.zeit == b.zeit }
}
impl Eq for ZeitpunktMitVersatz {}
impl PartialOrd for ZeitpunktMitVersatz {
    fn partial_cmp(&self, b: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(b)) }
}
impl Ord for ZeitpunktMitVersatz {
    fn cmp(&self, b: &Self) -> std::cmp::Ordering { self.zeit.cmp(&b.zeit) }
}

/// Die Auflösung einer Ortszeit, wie chrono 0.4 sie für die Zone des Servers rechnete (und
/// damit die Termine der Sicherungen bis 0.23): In einer Lücke gilt der Anfang der Lücke noch
/// mit dem alten Versatz (er ist der Zeitpunkt der Umstellung), alles danach gibt es nicht. In
/// einer Überlappung, ihr Ende eingeschlossen, kommt zuerst der Zeitpunkt mit dem kleineren
/// Versatz, also der spätere; ihn lieferte `earliest()`. Liefert den ersten und, bei zweien,
/// den zweiten Zeitpunkt.
fn aufloesen(zone: &TimeZone, t: civil::DateTime) -> (Option<Timestamp>, Option<Timestamp>) {
    match zone.to_ambiguous_timestamp(t).offset() {
        AmbiguousOffset::Unambiguous { offset } => {
            // Das Ende einer Überlappung (der letzte Augenblick davor gehört zu ihr) zählte
            // chrono noch mit: dann gibt es auch den Zeitpunkt der Umstellung selbst.
            let ende = t.checked_sub(SignedDuration::from_nanos(1)).ok().map(|v| zone.to_ambiguous_timestamp(v).offset());
            let zweiter = match ende {
                Some(AmbiguousOffset::Fold { before, after }) if after == offset => before.to_timestamp(t).ok(),
                _ => None,
            };
            (offset.to_timestamp(t).ok(), zweiter)
        }
        AmbiguousOffset::Gap { before, .. } => {
            let z = before.to_timestamp(t).ok();
            let am_anfang = z.and_then(|z| z.checked_sub(SignedDuration::from_nanos(1)).ok()).is_some_and(|v| zone.to_offset(v) == before);
            (z.filter(|_| am_anfang), None)
        }
        AmbiguousOffset::Fold { before, after } => {
            let (klein, gross) = if before.seconds() <= after.seconds() { (before, after) } else { (after, before) };
            (klein.to_timestamp(t).ok(), gross.to_timestamp(t).ok())
        }
    }
}

impl Ortszeit {
    pub fn jetzt() -> Ortszeit { Ortszeit { zeit: Timestamp::now(), zone: TimeZone::system() } }

    /// Ein Zeitpunkt in einer benannten Zone (IANA), etwa für Tests der Sommerzeit.
    pub fn in_zone(zeit: Zeitpunkt, zone: &str) -> Option<Ortszeit> { TimeZone::get(zone).ok().map(|zone| Ortszeit { zeit: zeit.0, zone }) }

    /// Ein anderer Zeitpunkt in derselben Zone.
    pub fn zu(&self, zeit: Zeitpunkt) -> Ortszeit { Ortszeit { zeit: zeit.0, zone: self.zone.clone() } }

    /// Eine eindeutige Ortszeit in der Zone des Servers.
    pub fn lokal(jahr: i32, monat: u32, tag: u32, stunde: u32, minute: u32, sekunde: u32) -> Option<Ortszeit> {
        let t = civil::DateTime::new(
            i16::try_from(jahr).ok()?, i8::try_from(monat).ok()?, i8::try_from(tag).ok()?,
            i8::try_from(stunde).ok()?, i8::try_from(minute).ok()?, i8::try_from(sekunde).ok()?, 0,
        ).ok()?;
        let zone = TimeZone::system();
        match aufloesen(&zone, t) {
            (Some(zeit), None) => Some(Ortszeit { zeit, zone }),
            _ => None,
        }
    }

    fn zivil(&self) -> civil::DateTime { self.zone.to_datetime(self.zeit) }
    pub fn utc(&self) -> Zeitpunkt { Zeitpunkt(self.zeit) }
    pub fn datum(&self) -> Datum { Datum(self.zivil().date()) }
    pub fn tag(&self) -> u32 { self.zivil().day() as u32 }
    pub fn stunde(&self) -> u32 { self.zivil().hour() as u32 }
    pub fn ist_sonntag(&self) -> bool { self.zivil().weekday() == civil::Weekday::Sunday }

    /// `stunde`:00 Uhr an einem Tag in derselben Zone (aufgelöst wie in `aufloesen`).
    pub fn am(&self, datum: Datum, stunde: u32) -> Option<Ortszeit> {
        let t = datum.0.to_datetime(civil::Time::new(i8::try_from(stunde).ok()?, 0, 0, 0).ok()?);
        aufloesen(&self.zone, t).0.map(|zeit| Ortszeit { zeit, zone: self.zone.clone() })
    }
}

impl PartialEq for Ortszeit {
    fn eq(&self, b: &Self) -> bool { self.zeit == b.zeit }
}
impl Eq for Ortszeit {}
impl PartialOrd for Ortszeit {
    fn partial_cmp(&self, b: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(b)) }
}
impl Ord for Ortszeit {
    fn cmp(&self, b: &Self) -> std::cmp::Ordering { self.zeit.cmp(&b.zeit) }
}

impl Sub for &Ortszeit {
    type Output = Dauer;
    fn sub(self, b: &Ortszeit) -> Dauer { Dauer(self.zeit.duration_since(b.zeit)) }
}
