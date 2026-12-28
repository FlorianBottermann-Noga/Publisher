//! Lesen von Zeitangaben mit genau den Annahmen und Ablehnungen, die der Kern bis 0.23 hatte
//! (damals über chrono 0.4): RFC 3339 streng und locker, RFC 2822 und Muster im Stil von
//! `strftime` (nur die Angaben, die der Kern benutzt). Jedes Lesen liefert zuerst die Teile; ob
//! sie einen gültigen Tag und eine gültige Uhrzeit ergeben, prüft [`Teile`].
//!
//! Eigenheiten, die bewusst erhalten bleiben: Zahlen dürfen Leerraum vor sich haben, Jahre ohne
//! Vorzeichen haben höchstens vier Stellen, mit Vorzeichen beliebig viele; Monat, Tag, Stunde,
//! Minute und Sekunde haben eine oder zwei Stellen; Bruchteile über neun Stellen werden
//! abgeschnitten; eine Schaltsekunde (`:60`) wird angenommen.

use jiff::civil;

/// Gelesene Teile, noch ohne Prüfung, ob sie zusammen einen Zeitpunkt ergeben.
#[derive(Default)]
pub(super) struct Teile {
    jahr: Option<i64>,
    monat: Option<i64>,
    tag: Option<i64>,
    stunde: Option<i64>,
    minute: Option<i64>,
    sekunde: Option<i64>,
    nanos: Option<i64>,
    pub(super) versatz: Option<i64>,
    /// 0 = Montag … 6 = Sonntag.
    wochentag: Option<i8>,
}

impl Teile {
    fn setzen(feld: &mut Option<i64>, wert: i64, bereich: std::ops::RangeInclusive<i64>) -> Option<()> {
        if !bereich.contains(&wert) {
            return None;
        }
        match feld {
            Some(alt) if *alt != wert => None,
            _ => {
                *feld = Some(wert);
                Some(())
            }
        }
    }

    /// Der Kalendertag (mit Prüfung des Wochentags, falls einer gelesen wurde).
    pub(super) fn datum(&self) -> Option<civil::Date> {
        let jahr = i16::try_from(self.jahr?).ok()?;
        let d = civil::Date::new(jahr, i8::try_from(self.monat?).ok()?, i8::try_from(self.tag?).ok()?).ok()?;
        if let Some(w) = self.wochentag {
            if d.weekday().to_monday_zero_offset() != w {
                return None;
            }
        }
        Some(d)
    }

    /// Kalendertag und Uhrzeit. Eine Schaltsekunde wird zur letzten darstellbaren Zeit der
    /// Sekunde davor (`:59.999999999`): Unix-Sekunde, Stunde, Minute und Sekunde bleiben die
    /// von damals, und sie liegt weiter nach jeder anderen Zeit dieser Sekunde.
    pub(super) fn ortszeit(&self) -> Option<civil::DateTime> {
        let datum = self.datum()?;
        let stunde = i8::try_from(self.stunde?).ok().filter(|h| (0..24).contains(h))?;
        let minute = i8::try_from(self.minute?).ok().filter(|m| (0..60).contains(m))?;
        let (sekunde, nanos) = match (self.sekunde, self.nanos) {
            (Some(60), _) => (59, 999_999_999),
            (Some(s), n) => (s, n.unwrap_or(0)),
            (None, None) => (0, 0),
            // Bruchteile ohne Sekunden gibt es nicht.
            (None, Some(_)) => return None,
        };
        civil::DateTime::new(datum.year(), datum.month(), datum.day(), stunde, minute, i8::try_from(sekunde).ok()?, i32::try_from(nanos).ok()?).ok()
    }

    /// Der Versatz zu UTC in Sekunden, nur weniger als ein Tag.
    pub(super) fn versatz_pruefen(&self) -> Option<i32> {
        let v = i32::try_from(self.versatz?).ok()?;
        (v.abs() < 86_400).then_some(v)
    }
}

// ------------------------------------------------------------ Bausteine

/// `min` bis `max` Ziffern als Zahl; danach der Rest.
fn zahl(s: &str, min: usize, max: usize) -> Option<(&str, i64)> {
    let b = s.as_bytes();
    if b.len() < min {
        return None;
    }
    let mut n = 0i64;
    for (i, c) in b.iter().take(max).copied().enumerate() {
        if !c.is_ascii_digit() {
            return if i < min { None } else { Some((&s[i..], n)) };
        }
        n = n.checked_mul(10)?.checked_add(i64::from(c - b'0'))?;
    }
    Some((&s[max.min(b.len())..], n))
}

/// Mindestens eine Ziffer als Bruchteil einer Sekunde; über neun Stellen hinaus abgeschnitten.
fn bruchteil(s: &str) -> Option<(&str, i64)> {
    const SKALA: [i64; 10] = [0, 100_000_000, 10_000_000, 1_000_000, 100_000, 10_000, 1_000, 100, 10, 1];
    let vorher = s.len();
    let (s, v) = zahl(s, 1, 9)?;
    let v = v * SKALA[vorher - s.len()];
    Some((s.trim_start_matches(|c: char| c.is_ascii_digit()), v))
}

fn zeichen(s: &str, c: u8) -> Option<&str> {
    (s.as_bytes().first() == Some(&c)).then(|| &s[1..])
}

/// Mindestens ein Leerraum (Unicode).
fn leerraum(s: &str) -> Option<&str> {
    let rest = s.trim_start();
    (rest.len() < s.len()).then_some(rest)
}

fn doppelpunkt_oder_leer(s: &str) -> Option<&str> {
    Some(s.trim_start_matches(|c: char| c == ':' || c.is_whitespace()))
}

/// Ein Versatz `±hh:mm` (Trenner nach `trenner`), auf Wunsch auch `Z` und ohne Minuten.
fn versatz(mut s: &str, trenner: impl Fn(&str) -> Option<&str>, zulu: bool, ohne_minuten: bool, minuszeichen: bool) -> Option<(&str, i64)> {
    if zulu && matches!(s.as_bytes().first(), Some(b'Z' | b'z')) {
        return Some((&s[1..], 0));
    }
    let negativ = if let Some(r) = s.strip_prefix('+') {
        s = r;
        false
    } else if let Some(r) = s.strip_prefix('-') {
        s = r;
        true
    } else {
        s = s.strip_prefix('\u{2212}').filter(|_| minuszeichen)?;
        true
    };
    let b = s.as_bytes();
    if b.len() < 2 || !b[0].is_ascii_digit() || !b[1].is_ascii_digit() {
        return None;
    }
    let stunden = i64::from((b[0] - b'0') * 10 + (b[1] - b'0'));
    s = trenner(&s[2..])?;
    let b = s.as_bytes();
    let minuten = if b.len() >= 2 {
        match (b[0], b[1]) {
            (m1 @ b'0'..=b'5', m2 @ b'0'..=b'9') => i64::from((m1 - b'0') * 10 + (m2 - b'0')),
            _ => return None,
        }
    } else if ohne_minuten {
        0
    } else {
        return None;
    };
    s = match s.len() {
        0 => s,
        1 => return None,
        _ => &s[2..],
    };
    let v = stunden * 3600 + minuten * 60;
    Some((s, if negativ { -v } else { v }))
}

// ------------------------------------------------------------ Muster

/// Eine Angabe eines Musters.
#[derive(Clone, Copy)]
enum Angabe {
    Jahr,
    Monat,
    Tag,
    Stunde,
    Minute,
    Sekunde,
    /// `%.f`: ein Punkt und Ziffern, oder nichts.
    Bruchteil,
    /// `%#z`: `Z`, `±hh`, `±hhmm`, `±hh:mm`.
    VersatzLocker,
    Text(char),
    Leer,
}

fn angaben(muster: &str) -> Vec<Angabe> {
    let mut aus = Vec::new();
    let mut z = muster.chars().peekable();
    while let Some(c) = z.next() {
        if c != '%' {
            aus.push(if c.is_whitespace() { Angabe::Leer } else { Angabe::Text(c) });
            continue;
        }
        let a = match z.next() {
            Some('Y') => Angabe::Jahr,
            Some('m') => Angabe::Monat,
            Some('d') => Angabe::Tag,
            Some('H') => Angabe::Stunde,
            Some('M') => Angabe::Minute,
            Some('S') => Angabe::Sekunde,
            Some('.') if z.next() == Some('f') => Angabe::Bruchteil,
            Some('#') if z.next() == Some('z') => Angabe::VersatzLocker,
            _ => panic!("Muster „{muster}“ enthält eine Angabe, die der Kern nicht liest"),
        };
        aus.push(a);
    }
    aus
}

/// Eine Zahl mit führendem Leerraum; das Jahr auch mit Vorzeichen (dann beliebig lang).
fn feld(s: &str, breite: usize, vorzeichen: bool) -> Option<(&str, i64)> {
    let s = s.trim_start();
    if vorzeichen {
        if let Some(r) = s.strip_prefix('-') {
            let (r, v) = zahl(r, 1, usize::MAX)?;
            return Some((r, v.checked_neg()?));
        }
        if let Some(r) = s.strip_prefix('+') {
            return zahl(r, 1, usize::MAX);
        }
    }
    zahl(s, 1, breite)
}

/// Liest `s` nach den Angaben; liefert die Teile und den ungelesenen Rest.
fn nach_angaben<'a>(mut s: &'a str, angaben: &[Angabe], t: &mut Teile) -> Option<&'a str> {
    for a in angaben {
        match *a {
            Angabe::Text(c) => {
                let mut b = [0u8; 4];
                s = s.strip_prefix(&*c.encode_utf8(&mut b))?;
            }
            Angabe::Leer => s = s.trim_start(),
            Angabe::Jahr => {
                let (r, v) = feld(s, 4, true)?;
                Teile::setzen(&mut t.jahr, v, i64::from(i32::MIN)..=i64::from(i32::MAX))?;
                s = r;
            }
            Angabe::Monat => {
                let (r, v) = feld(s, 2, false)?;
                Teile::setzen(&mut t.monat, v, 1..=12)?;
                s = r;
            }
            Angabe::Tag => {
                let (r, v) = feld(s, 2, false)?;
                Teile::setzen(&mut t.tag, v, 1..=31)?;
                s = r;
            }
            Angabe::Stunde => {
                let (r, v) = feld(s, 2, false)?;
                Teile::setzen(&mut t.stunde, v, 0..=23)?;
                s = r;
            }
            Angabe::Minute => {
                let (r, v) = feld(s, 2, false)?;
                Teile::setzen(&mut t.minute, v, 0..=59)?;
                s = r;
            }
            Angabe::Sekunde => {
                let (r, v) = feld(s, 2, false)?;
                Teile::setzen(&mut t.sekunde, v, 0..=60)?;
                s = r;
            }
            Angabe::Bruchteil => {
                if let Some(r) = s.strip_prefix('.') {
                    let (r, v) = bruchteil(r)?;
                    Teile::setzen(&mut t.nanos, v, 0..=999_999_999)?;
                    s = r;
                }
            }
            Angabe::VersatzLocker => {
                let (r, v) = versatz(s.trim_start(), doppelpunkt_oder_leer, true, true, true)?;
                Teile::setzen(&mut t.versatz, v, i64::from(i32::MIN)..=i64::from(i32::MAX))?;
                s = r;
            }
        }
    }
    Some(s)
}

/// Liest `s` vollständig nach einem Muster (`%Y %m %d %H %M %S %.f %#z`, sonst Text; Leerraum
/// im Muster steht für beliebig viel, auch keinen).
pub(super) fn nach_muster(s: &str, muster: &str) -> Option<Teile> {
    let mut t = Teile::default();
    nach_angaben(s, &angaben(muster), &mut t).filter(|r| r.is_empty())?;
    Some(t)
}

// ------------------------------------------------------------ RFC 3339

/// RFC 3339 streng: genau `JJJJ-MM-TT`, `T`, `t` oder ein Leerzeichen, `hh:mm:ss`, wahlweise
/// Bruchteile, dann `Z`, `z` oder `±hh:mm` (auch mit dem Minuszeichen U+2212), nichts danach.
pub(super) fn rfc3339_streng(s: &str) -> Option<Teile> {
    let b = s.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let ziffer = |i: usize| b[i].is_ascii_digit().then(|| i64::from(b[i] - b'0'));
    let zwei = |i: usize| Some(ziffer(i)? * 10 + ziffer(i + 1)?);
    let mut t = Teile { jahr: Some(zwei(0)? * 100 + zwei(2)?), ..Teile::default() };
    if b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b't' | b'T' | b' ') || b[13] != b':' || b[16] != b':' {
        return None;
    }
    t.monat = Some(zwei(5)?);
    t.tag = Some(zwei(8)?);
    t.stunde = Some(zwei(11)?);
    t.minute = Some(zwei(14)?);
    t.sekunde = Some(zwei(17)?).filter(|s| *s <= 60);
    t.sekunde?;
    let mut rest = &s[19..];
    if let Some(r) = rest.strip_prefix('.') {
        let (r, n) = bruchteil(r)?;
        t.nanos = Some(n);
        rest = r;
    }
    let (rest, v) = versatz(rest, |s| zeichen(s, b':'), true, false, true)?;
    t.versatz = Some(v);
    rest.is_empty().then_some(t)
}

/// RFC 3339 locker (so las serde und `FromStr`): Leerraum vor Zahlen und um Trenner,
/// ein- oder zweistellige Felder, Jahr mit Vorzeichen, `UTC` statt eines Versatzes, Versatz
/// ohne Doppelpunkt oder mit Leerzeichen, Leerraum am Ende.
pub(super) fn rfc3339_locker(s: &str) -> Option<Teile> {
    use Angabe::*;
    let mut t = Teile::default();
    let s = nach_angaben(s, &[Jahr, Leer, Text('-'), Monat, Leer, Text('-'), Tag], &mut t)?;
    let s = match s.as_bytes().first()? {
        b't' | b'T' | b' ' => &s[1..],
        _ => return None,
    };
    let s = nach_angaben(s, &[Stunde, Leer, Text(':'), Minute, Leer, Text(':'), Sekunde, Bruchteil, Leer], &mut t)?;
    let s = s.trim_start();
    let (s, v) = match s.get(..3) {
        Some(utc) if utc.eq_ignore_ascii_case("UTC") => (&s[3..], 0),
        _ => versatz(s, doppelpunkt_oder_leer, true, false, true)?,
    };
    t.versatz = Some(v);
    s.trim_start().is_empty().then_some(t)
}

// ------------------------------------------------------------ RFC 2822

fn drei_buchstaben<'a, T: Copy>(s: &'a str, namen: &[(&[u8; 3], T)]) -> Option<(&'a str, T)> {
    let b = s.as_bytes();
    if b.len() < 3 {
        return None;
    }
    let klein = [b[0] | 32, b[1] | 32, b[2] | 32];
    namen.iter().find(|(n, _)| **n == klein).map(|(_, w)| (&s[3..], *w))
}

const WOCHENTAGE: [(&[u8; 3], i8); 7] = [(b"mon", 0), (b"tue", 1), (b"wed", 2), (b"thu", 3), (b"fri", 4), (b"sat", 5), (b"sun", 6)];
const MONATE: [(&[u8; 3], i64); 12] = [
    (b"jan", 1), (b"feb", 2), (b"mar", 3), (b"apr", 4), (b"may", 5), (b"jun", 6),
    (b"jul", 7), (b"aug", 8), (b"sep", 9), (b"oct", 10), (b"nov", 11), (b"dec", 12),
];

fn versatz_2822(s: &str) -> Option<(&str, i64)> {
    let bis = s.as_bytes().iter().position(|c| !c.is_ascii_alphabetic()).unwrap_or(s.len());
    if bis == 0 {
        return versatz(s, |s| Some(s), false, false, false);
    }
    let (name, rest) = (&s.as_bytes()[..bis], &s[bis..]);
    let stunden = |n: &[u8]| name.eq_ignore_ascii_case(n);
    let h = if stunden(b"gmt") || stunden(b"ut") || stunden(b"z") {
        0
    } else if stunden(b"edt") {
        -4
    } else if stunden(b"est") || stunden(b"cdt") {
        -5
    } else if stunden(b"cst") || stunden(b"mdt") {
        -6
    } else if stunden(b"mst") || stunden(b"pdt") {
        -7
    } else if stunden(b"pst") {
        -8
    } else if name.len() == 1 && matches!(name[0], b'a'..=b'i' | b'k'..=b'y' | b'A'..=b'I' | b'K'..=b'Y') {
        // Militärische Zonen gelten nach RFC 2822 als -0000.
        0
    } else {
        return None;
    };
    Some((rest, h * 3600))
}

/// Ein Kommentar in Klammern (verschachtelt, `\` maskiert), Leerraum davor.
fn kommentar(s: &str) -> Option<&str> {
    let s = s.trim_start();
    let b = s.as_bytes();
    if b.first() != Some(&b'(') {
        return None;
    }
    let (mut tiefe, mut maskiert) = (1usize, false);
    for (i, &c) in b.iter().enumerate().skip(1) {
        if maskiert {
            maskiert = false;
        } else if c == b'\\' {
            maskiert = true;
        } else if c == b'(' {
            tiefe += 1;
        } else if c == b')' {
            if tiefe == 1 {
                return Some(&s[i + 1..]);
            }
            tiefe -= 1;
        }
    }
    None
}

/// RFC 2822 wie in E-Mail und HTTP: `[Wtg,] T Mon JJJJ hh:mm[:ss] Zone [(Kommentar)]`, Jahre mit
/// zwei Stellen (unter 50 → 20xx, sonst 19xx) oder drei (+1900), Zonennamen aus Nordamerika.
pub(super) fn rfc2822(s: &str) -> Option<Teile> {
    let mut t = Teile::default();
    let mut s = s.trim_start();
    if let Some((r, w)) = drei_buchstaben(s, &WOCHENTAGE) {
        s = r.strip_prefix(',')?;
        t.wochentag = Some(w);
    }
    let (r, tag) = zahl(s.trim_start(), 1, 2)?;
    Teile::setzen(&mut t.tag, tag, 1..=31)?;
    let (r, monat) = drei_buchstaben(leerraum(r)?, &MONATE)?;
    t.monat = Some(monat);
    let r = leerraum(r)?;
    let (r2, mut jahr) = zahl(r, 2, usize::MAX)?;
    match (r.len() - r2.len(), jahr) {
        (2, 0..=49) => jahr += 2000,
        (2, 50..=99) | (3, _) => jahr += 1900,
        _ => {}
    }
    Teile::setzen(&mut t.jahr, jahr, i64::from(i32::MIN)..=i64::from(i32::MAX))?;
    let (r, stunde) = zahl(leerraum(r2)?, 2, 2)?;
    Teile::setzen(&mut t.stunde, stunde, 0..=23)?;
    let r = zeichen(r.trim_start(), b':')?.trim_start();
    let (mut r, minute) = zahl(r, 2, 2)?;
    Teile::setzen(&mut t.minute, minute, 0..=59)?;
    if let Some(r2) = zeichen(r.trim_start(), b':') {
        let (r3, sekunde) = zahl(r2, 2, 2)?;
        Teile::setzen(&mut t.sekunde, sekunde, 0..=60)?;
        r = r3;
    }
    let (mut r, v) = versatz_2822(leerraum(r)?)?;
    t.versatz = Some(v);
    while let Some(r2) = kommentar(r) {
        r = r2;
    }
    r.is_empty().then_some(t)
}
