//! Theme „Sentimental“ (Kennung `sentimental`, ab 0.14.0): das Design von SentimentalFramework als
//! gemeinsame Grundlage und Standard-Theme neuer Installationen. Ruhig und hell, Serife für
//! Überschriften und Lesetext, eine Akzentfarbe für Wege und Hervorhebungen, feine Linien statt
//! Flächen; hell und dunkel nach der Einstellung des Geräts.
//!
//! Eigener Aufbau gibt es nur für den Rahmen; Seiten, Bausteine, Listen und Texte zeichnet der
//! gemeinsame Aufbau (`darstellung`), gestaltet von `themes/sentimental/theme.css`. Wie „Blatt“
//! kommt das Theme ohne Skript aus: Die Navigation bricht auf schmalen Bildschirmen unter die
//! Marke um, und hell oder dunkel folgt `prefers-color-scheme`. So lädt eine neue Installation
//! keine Skripte und speichert nichts im Browser.
//!
//! Gegenüber den anderen Themes (Begründung in `docs/THEME-SENTIMENTAL.md`):
//! - **Wortmarke:** Ohne Logo setzt das Theme den Namen der Website als zweizeilige Wortmarke
//!   (`wortmarke`): erste Zeile aufrecht, zweite kursiv in der Akzentfarbe. Getrennt wird am
//!   ersten Leerzeichen, sonst an einem Binnengroßbuchstaben („SentimentalFramework“). Vorgelesen
//!   wird der Name unverändert (`aria-label`).
//! - **Kopf:** Marke links, Navigation rechts, eine feine Linie darunter; unter 820 px steht die
//!   Navigation unter der Marke (Punkte 44 px hoch).
//! - **Fuß:** Marke und Rechtliches auf einer Zeile; darunter leise Kontaktangaben, Copyright,
//!   Social Media und der Hinweis auf Publisher.
//!
//! | Teil | HTML |
//! |---|---|
//! | Rahmen | `header.kopf.sf-kopf` > `div.sf-kopf-innen` > `a.marke` (ohne Logo `.sf-wortmarke` > `span.sf-wort-eins` + `span.sf-wort-zwei`), `div.sf-navigation` > `nav.hauptnavigation`; `main.inhalt.sf-inhalt`; `footer.fuss.sf-fuss` > `div.sf-fuss-zeile` (`div.sf-fuss-marke`, `div.sf-fuss-wege` > `nav.fuss-recht`) + `div.sf-fuss-unten` (`p.fuss-kontakt`, `p.fuss-name`, `nav.sozial`, Hinweis) |

use super::{aufbau, esc, publisher_hinweis, Dokument, HtmlKopf, Kopf, Umgebung};
use std::fmt::Write;

/// Der Name in zwei Zeilen: am ersten Leerzeichen, sonst am ersten Großbuchstaben nach einem
/// Kleinbuchstaben. `None`, wenn es keine sinnvolle Trennung gibt (ein Wort, zu lang).
pub fn wortmarke_teilen(name: &str) -> Option<(&str, &str)> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 48 || name.contains('\n') {
        return None;
    }
    if let Some((a, b)) = name.split_once(' ') {
        let b = b.trim_start();
        return (!a.is_empty() && !b.is_empty()).then_some((a, b));
    }
    let mut vorher_klein = false;
    for (i, c) in name.char_indices() {
        if c.is_uppercase() && vorher_klein && name[..i].chars().count() >= 2 {
            return Some((&name[..i], &name[i..]));
        }
        vorher_klein = c.is_lowercase();
    }
    None
}

/// Die Marke: mit Logo wie überall (`aufbau::marke`), sonst die zweizeilige Wortmarke.
fn marke(u: &Umgebung, name: &str, start: &str) -> String {
    let r = &u.stand.rahmen;
    if r.logo.is_some() || name.trim().is_empty() {
        return aufbau::marke(u, name, start);
    }
    match wortmarke_teilen(name) {
        Some((eins, zwei)) => format!(
            "<a class=\"marke sf-wortmarke\" href=\"{}\" aria-label=\"{}\"><span class=\"sf-wort-eins\" aria-hidden=\"true\">{}</span><span class=\"sf-wort-zwei\" aria-hidden=\"true\">{}</span></a>\n",
            esc(start),
            esc(name.trim()),
            esc(eins),
            esc(zwei)
        ),
        None => format!("<a class=\"marke sf-wortmarke sf-einzeilig\" href=\"{}\"><span class=\"sf-wort-eins\">{}</span></a>\n", esc(start), esc(name.trim())),
    }
}

/// Der Rahmen jeder Seite in diesem Theme, nach dem gemeinsamen Kopf (`html_kopf`).
pub(super) fn rahmen(u: &Umgebung, k: &Kopf, main: &str, kopf: HtmlKopf) -> Dokument {
    let name = u.stand.website.name.as_str();
    let start = u.adresse("/");
    let HtmlKopf { html: mut h, rahmen, .. } = kopf;
    h.push_str("<header class=\"kopf sf-kopf\">\n<div class=\"sf-kopf-innen\">\n");
    h.push_str(&marke(u, name, &start));
    let navigation = aufbau::menue_html(u, k);
    if !navigation.is_empty() {
        let _ = write!(h, "<div class=\"sf-navigation\">\n{navigation}</div>\n");
    }
    h.push_str("</div>\n</header>\n");
    let _ = write!(h, "<main id=\"inhalt\" class=\"inhalt sf-inhalt\">\n{main}\n</main>\n");

    // Fuß: Marke und Wege auf einer Zeile, darunter leise der Rest.
    h.push_str("<footer class=\"fuss sf-fuss\">\n<div class=\"sf-fuss-zeile\">\n");
    let _ = write!(h, "<div class=\"sf-fuss-marke\">\n{}</div>\n", marke(u, name, &start));
    let recht = aufbau::recht_html(u);
    if !recht.is_empty() {
        let _ = write!(h, "<div class=\"sf-fuss-wege\">\n{recht}</div>\n");
    }
    h.push_str("</div>\n<div class=\"sf-fuss-unten\">\n");
    h.push_str(&aufbau::kontakt_html(u));
    let _ = writeln!(h, "<p class=\"fuss-name\">{}</p>", esc(&aufbau::copyright(u, name)));
    h.push_str(&aufbau::sozial_html(u));
    h.push_str(&publisher_hinweis(u));
    h.push_str("</div>\n</footer>\n</body>\n</html>\n");
    Dokument { html: h, rahmen }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wortmarke_in_zwei_zeilen() {
        assert_eq!(wortmarke_teilen("SentimentalFramework"), Some(("Sentimental", "Framework")));
        assert_eq!(wortmarke_teilen("Alex Beispiel"), Some(("Alex", "Beispiel")));
        assert_eq!(wortmarke_teilen("Atelier Alex Beispiel"), Some(("Atelier", "Alex Beispiel")));
        assert_eq!(wortmarke_teilen("Übersetzungsbüro"), None, "ein Wort bleibt einzeilig");
        assert_eq!(wortmarke_teilen("ABC"), None, "Abkürzungen werden nicht getrennt");
        assert_eq!(wortmarke_teilen("iPhone"), None, "kein einzelner Buchstabe in der ersten Zeile");
        assert_eq!(wortmarke_teilen("ÄrzteVerbund"), Some(("Ärzte", "Verbund")));
        assert_eq!(wortmarke_teilen(""), None);
        assert_eq!(wortmarke_teilen(&"a".repeat(60)), None);
    }
}
