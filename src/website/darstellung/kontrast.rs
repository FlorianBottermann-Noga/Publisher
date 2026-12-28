//! Lesbare Knöpfe in jedem Farbschema (ab 0.1.7).
//!
//! `basis.css` mischt die Flächen der Website aus den drei Farben der Veröffentlichung
//! (`color-mix(in oklch, …)`). Der Knopf (`.knopf`) hat den Hintergrund `--f-a700` (82 % Akzent,
//! 18 % Textfarbe) und Schrift in der Hintergrundfarbe. In manchen Schemata reicht das nicht für
//! 4,5 : 1 (WCAG 2.1, 1.4.3), etwa in „sand“ (etwa 4,2 : 1). Dann rechnet das Programm hier dieselbe
//! Mischung nach und gibt in `website.css` eine dunklere Mischung derselben Farben als
//! `--farbe-knopf` mit (und, falls nötig, `--farbe-knopf-hover`); `basis.css` nimmt sie statt
//! `--f-a700` bzw. `--f-a800`. Schemata, in denen der Knopf schon lesbar ist, bleiben unverändert.

/// Mindestkontrast für Text auf dem Knopf, mit etwas Luft für Rundungen im Browser.
const ZIEL: f64 = 4.55;
/// Anteil des Akzents an `--f-a700` (Knopf) und `--f-a800` (Knopf beim Überfahren) in basis.css.
pub const A700: u8 = 82;
pub const A800: u8 = 66;

type Rgb = [f64; 3];

fn hex(f: &str) -> Option<Rgb> {
    if !super::stand::ist_farbe(f) { return None; }
    let k = |i: usize| u8::from_str_radix(&f[i..i + 2], 16).ok().map(|x| x as f64 / 255.0);
    Some([k(1)?, k(3)?, k(5)?])
}

fn als_hex(c: Rgb) -> String {
    let k = |x: f64| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", k(c[0]), k(c[1]), k(c[2]))
}

fn linear(c: f64) -> f64 { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
fn gamma(c: f64) -> f64 { if c <= 0.003_130_8 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 } }

/// sRGB → OKLCH; ohne Buntheit hat der Farbton keine Bedeutung (`None`, wie in CSS).
fn oklch(c: Rgb) -> (f64, f64, Option<f64>) {
    let [r, g, b] = c.map(linear);
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let ll = 0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s;
    let a = 1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s;
    let bb = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s;
    let chroma = a.hypot(bb);
    (ll, chroma, (chroma > 1e-4).then(|| bb.atan2(a).to_degrees().rem_euclid(360.0)))
}

/// OKLCH → sRGB, außerhalb des Farbraums beschnitten.
fn aus_oklch(ll: f64, chroma: f64, ton: f64) -> Rgb {
    let (a, bb) = (chroma * ton.to_radians().cos(), chroma * ton.to_radians().sin());
    let l = (ll + 0.396_337_777_4 * a + 0.215_803_757_3 * bb).powi(3);
    let m = (ll - 0.105_561_345_8 * a - 0.063_854_172_8 * bb).powi(3);
    let s = (ll - 0.089_484_177_5 * a - 1.291_485_548_0 * bb).powi(3);
    let r = 4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s;
    let g = -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s;
    let b = -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s;
    [r, g, b].map(|x| gamma(x.clamp(0.0, 1.0)))
}

/// Wie `color-mix(in oklch, a <anteil>%, b)`: Helligkeit und Buntheit linear, der Farbton auf
/// dem kürzeren Weg; fehlt er einer Farbe, gilt der der anderen.
pub fn mischen(a: Rgb, anteil: u8, b: Rgb) -> Rgb {
    let p = f64::from(anteil.min(100)) / 100.0;
    let ((l1, c1, h1), (l2, c2, h2)) = (oklch(a), oklch(b));
    let ton = match (h1.or(h2), h2.or(h1)) {
        (Some(mut x), Some(mut y)) => {
            if y - x > 180.0 { x += 360.0 } else if x - y > 180.0 { y += 360.0 }
            (x * p + y * (1.0 - p)).rem_euclid(360.0)
        }
        _ => 0.0,
    };
    aus_oklch(l1 * p + l2 * (1.0 - p), c1 * p + c2 * (1.0 - p), ton)
}

/// Wie `color-mix(in oklab, a <anteil>%, b)`: alle drei Achsen linear (neutrale Töne aus Text und
/// Hintergrund, `basis.css`); nur die Tests rechnen damit.
#[cfg(test)]
fn mischen_lab(a: Rgb, anteil: u8, b: Rgb) -> Rgb {
    let p = f64::from(anteil.min(100)) / 100.0;
    let ((l1, c1, h1), (l2, c2, h2)) = (oklch(a), oklch(b));
    let achsen = |c: f64, h: Option<f64>| { let w = h.unwrap_or(0.0).to_radians(); (c * w.cos(), c * w.sin()) };
    let ((a1, b1), (a2, b2)) = (achsen(c1, h1), achsen(c2, h2));
    let (x, y) = (a1 * p + a2 * (1.0 - p), b1 * p + b2 * (1.0 - p));
    let c = x.hypot(y);
    aus_oklch(l1 * p + l2 * (1.0 - p), c, if c > 0.0 { y.atan2(x).to_degrees().rem_euclid(360.0) } else { 0.0 })
}

/// Kontrastverhältnis nach WCAG 2.1 (1 bis 21).
pub fn kontrast(a: Rgb, b: Rgb) -> f64 {
    let hell = |c: Rgb| { let [r, g, b] = c.map(linear); 0.2126 * r + 0.7152 * g + 0.0722 * b };
    let (x, y) = (hell(a), hell(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Der erste Anteil des Akzents ab `von` abwärts, dessen Mischung mit der Textfarbe genug Kontrast
/// zur Hintergrundfarbe hat; reicht keiner, die Textfarbe selbst (Anteil 0).
fn lesbar(akzent: Rgb, text: Rgb, grund: Rgb, von: u8) -> (u8, Rgb) {
    (0..=von).rev().map(|p| (p, mischen(akzent, p, text))).find(|(_, c)| kontrast(*c, grund) >= ZIEL).unwrap_or((0, text))
}

/// Die Knopffarben für `website.css` (`--farbe-knopf:#…;` und wenn nötig
/// `--farbe-knopf-hover:#…;`), leer, wenn `--f-a700` schon lesbar ist oder eine Farbe ungültig.
pub fn knopf_stil(hintergrund: &str, text: &str, akzent: &str) -> String {
    let (Some(bg), Some(fg), Some(acc)) = (hex(hintergrund), hex(text), hex(akzent)) else { return String::new() };
    if kontrast(mischen(acc, A700, fg), bg) >= ZIEL { return String::new(); }
    let (p, knopf) = lesbar(acc, fg, bg, A700 - 1);
    let mut aus = format!("--farbe-knopf:{};", als_hex(knopf));
    // Beim Überfahren dunkler als der Knopf; --f-a800 genügt, solange es das ist und lesbar bleibt.
    if p <= A800 || kontrast(mischen(acc, A800, fg), bg) < ZIEL {
        let (_, dunkler) = lesbar(acc, fg, bg, p.saturating_sub(A700 - A800));
        aus.push_str(&format!("--farbe-knopf-hover:{};", als_hex(dunkler)));
    }
    aus
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::website::stand::SCHEMATA;

    /// Die Farbe, die der Knopf in einem Schema tatsächlich hat (eigene oder `--f-a700`).
    fn knopf(bg: &str, fg: &str, acc: &str) -> (Rgb, Rgb, String) {
        let stil = knopf_stil(bg, fg, acc);
        let wert = |name: &str| stil.split(';').find_map(|x| x.strip_prefix(name)).and_then(hex);
        let k = wert("--farbe-knopf:").unwrap_or_else(|| mischen(hex(acc).unwrap(), A700, hex(fg).unwrap()));
        let hover = wert("--farbe-knopf-hover:").unwrap_or_else(|| mischen(hex(acc).unwrap(), A800, hex(fg).unwrap()));
        (k, hover, stil)
    }

    #[test]
    fn mischung_wie_css() {
        let rot = hex("#ff0000").unwrap();
        let blau = hex("#0000ff").unwrap();
        assert_eq!(als_hex(mischen(rot, 100, blau)), "#ff0000");
        assert_eq!(als_hex(mischen(rot, 0, blau)), "#0000ff");
        // Grau hat keinen Farbton: Die Mischung bleibt beim Farbton der bunten Farbe.
        let grau = hex("#808080").unwrap();
        let (_, _, ton) = oklch(mischen(rot, 50, grau));
        let (_, _, ton_rot) = oklch(rot);
        assert!((ton.unwrap() - ton_rot.unwrap()).abs() < 0.5);
        assert!((kontrast(hex("#000000").unwrap(), hex("#ffffff").unwrap()) - 21.0).abs() < 1e-9);
    }

    #[test]
    fn knoepfe_sind_in_jedem_schema_lesbar() {
        for (name, bg, fg, acc) in SCHEMATA {
            let (k, hover, stil) = knopf(bg, fg, acc);
            let g = hex(bg).unwrap();
            assert!(kontrast(k, g) >= 4.5, "{name}: Knopf {:.2}", kontrast(k, g));
            assert!(kontrast(hover, g) >= 4.5, "{name}: beim Überfahren {:.2}", kontrast(hover, g));
            // Nur „sand“ braucht eine eigene Farbe; die anderen bleiben, wie sie sind.
            assert_eq!(stil.is_empty(), name != "sand", "{name}: {stil}");
        }
        // „sand“ vorher: etwa 4,2 : 1.
        let (_, bg, fg, acc) = SCHEMATA.iter().find(|s| s.0 == "sand").unwrap();
        let vorher = kontrast(mischen(hex(acc).unwrap(), A700, hex(fg).unwrap()), hex(bg).unwrap());
        assert!((4.1..4.5).contains(&vorher), "{vorher}");
        assert_eq!(knopf_stil(bg, fg, acc), "--farbe-knopf:#956427;");
    }

    /// Abschnitte mit Hintergrund (Website-Baukasten, `--g-…` in basis.css): Text auf „Akzent“
    /// und „dunkel“ und der aufgehellte Akzent auf „dunkel“ (Links, Knöpfe) haben mindestens
    /// 4,5 : 1, in jedem Schema und mit eigenen Farben; auf „sanft“ auch gedämpfte Schrift, Links und
    /// der umrandete Knopf (--f-a900, auch auf dem Grund des Aufrufs).
    #[test]
    fn abschnitte_sind_in_jedem_schema_lesbar() {
        let css = include_str!("../../../themes/basis.css");
        for formel in [
            "--g-akzent-grund: color-mix(in oklch, var(--f-knopf) 85%, var(--f-fg));",
            "--g-akzent-text: var(--f-bg);",
            "--g-dunkel-grund: color-mix(in oklch, var(--f-akzent) 18%, #11161a);",
            "--g-dunkel-text: color-mix(in oklch, var(--f-akzent) 6%, #ffffff);",
            "--g-dunkel-akzent: color-mix(in oklch, var(--f-akzent) 35%, #ffffff);",
            "background: color-mix(in oklab, var(--f-fg) 5%, var(--f-bg));",
            "--f-n700: color-mix(in oklab, var(--f-fg) 70%, var(--f-bg));",
            "color: var(--f-a900); box-shadow: inset 0 0 0 2px currentColor;",
        ] {
            assert!(css.contains(formel), "basis.css rechnet anders als dieser Test: {formel}");
        }
        let (weiss, dunkel) = (hex("#ffffff").unwrap(), hex("#11161a").unwrap());
        let eigene = [("eigen blass", "#ffffff", "#000000", "#fafafa"), ("eigen dunkel", "#000000", "#ffffff", "#0000ff"), ("eigen gelb", "#fffbe6", "#333333", "#ffd400")];
        for (name, bg, fg, acc) in SCHEMATA.iter().copied().chain(eigene) {
            let (k, _, _) = knopf(bg, fg, acc);
            let (g, f, a) = (hex(bg).unwrap(), hex(fg).unwrap(), hex(acc).unwrap());
            let akzent = mischen(k, 85, f);
            assert!(kontrast(akzent, g) >= 4.5, "{name}: Text auf Akzent {:.2}", kontrast(akzent, g));
            let grund = mischen(a, 18, dunkel);
            for (was, farbe) in [("Text", mischen(a, 6, weiss)), ("Akzent", mischen(a, 35, weiss))] {
                assert!(kontrast(farbe, grund) >= 4.5, "{name}: {was} auf dunkel {:.2}", kontrast(farbe, grund));
            }
        }
        for (name, bg, fg, acc) in SCHEMATA {
            let (g, f, a) = (hex(bg).unwrap(), hex(fg).unwrap(), hex(acc).unwrap());
            let sanft = mischen_lab(f, 5, g);
            for (was, farbe, grund) in [("Text", f, sanft), ("gedämpft", mischen_lab(f, 70, g), sanft), ("Link", mischen(a, 66, f), sanft), ("umrandeter Knopf", mischen(a, 48, f), sanft), ("umrandeter Knopf im Aufruf", mischen(a, 48, f), mischen(a, 12, g))] {
                assert!(kontrast(farbe, grund) >= 4.5, "{name}: {was} {:.2}", kontrast(farbe, grund));
            }
        }
    }

    /// Sentimental, dunkle Fassung: Kräftige Flächen (Abschnitt „kräftig“, Hintergrund „Akzent“)
    /// sind dunkel im Ton des Akzents, die Schrift darauf ist die helle der Seite. Sie hat mindestens
    /// 4,5 : 1 mit dem Akzent jedes Schemas und mit eigenen Akzenten, auf beiden Rechenwegen des
    /// Themes: gemischt mit dem dunklen Grund, und mit fester Helligkeit, wo der Browser eine Farbe
    /// aus einer anderen rechnen kann. Knöpfe auf diesen Flächen tauschen dieselben zwei Farben.
    #[test]
    fn kraeftige_flaechen_der_dunklen_fassung_sind_lesbar() {
        let css = include_str!("../../../themes/sentimental/theme.css");
        for formel in [
            "--f-kraeftig: color-mix(in oklch, var(--farbe-akzent, #006b73) 40%, #11191c);",
            "--f-kraeftig: oklch(from var(--farbe-akzent, #006b73) .42 c h);",
            "--f-auf-kraeftig: #e5eeef;",
            "--g-akzent-grund: var(--f-kraeftig);",
            "--g-akzent-text: var(--f-auf-kraeftig);",
        ] {
            assert!(css.contains(formel), "sentimental/theme.css rechnet anders als dieser Test: {formel}");
        }
        let basis = include_str!("../../../themes/basis.css");
        assert!(basis.contains(".abschnitt-kraeftig { background: var(--f-kraeftig, var(--f-knopf)); color: var(--f-auf-kraeftig, var(--f-bg)); }"));
        let (schrift, grund) = (hex("#e5eeef").unwrap(), hex("#11191c").unwrap());
        let eigene = ["#006b73", "#fafafa", "#ffffff", "#000000", "#0000ff", "#ffd400", "#ff0000", "#00ff00", "#ff00ff", "#00ffff", "#ffff00"];
        for akzent in SCHEMATA.iter().map(|s| s.3).chain(eigene) {
            let a = hex(akzent).unwrap();
            let (_, buntheit, ton) = oklch(a);
            for (weg, flaeche) in [("gemischt", mischen(a, 40, grund)), ("feste Helligkeit", aus_oklch(0.42, buntheit, ton.unwrap_or(0.0)))] {
                assert!(kontrast(schrift, flaeche) >= 4.5, "{akzent}: Schrift auf kräftig, {weg} {:.2}", kontrast(schrift, flaeche));
            }
        }
    }

    #[test]
    fn eigene_farben_ohne_kontrast_nehmen_die_textfarbe() {
        // Ein Akzent fast wie der Hintergrund: Der Knopf wird dunkler, bis er lesbar ist.
        let (k, hover, stil) = knopf("#ffffff", "#000000", "#fafafa");
        assert!(stil.contains("--farbe-knopf:") && stil.contains("--farbe-knopf-hover:"), "{stil}");
        assert!(kontrast(k, hex("#ffffff").unwrap()) >= 4.5 && kontrast(hover, hex("#ffffff").unwrap()) >= 4.5);
        // Ungültige Farben: nichts (der Stil der Seite prüft sie ohnehin).
        assert_eq!(knopf_stil("red;}", "#000000", "#ffffff"), "");
    }
}
