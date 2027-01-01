//! Bausteine für Kopf, Kopfmenü und Fuß (ab 0.1.7, ab Etappe 4b vereinfacht), auf denen die
//! Themes aufsetzen.
//!
//! Jeder Baustein liest nur aus dem veröffentlichten Stand (`Umgebung`), maskiert alles, was aus
//! Daten kommt, und liefert fertiges HTML ohne Stilattribute (die CSP der Website erlaubt keine;
//! Farben und Bildregeln stehen in `website.css`). Fehlt etwas, liefert er nichts. `rahmen` in
//! `darstellung` setzt die Bausteine in der Anordnung der Themes zusammen; Sentimental ordnet sie
//! anders an.
//!
//! Klassen (für die Stylesheets unter `themes/`):
//!
//! | Baustein | HTML |
//! |---|---|
//! | `marke` | `a.marke` (Name) oder `a.marke.mit-logo` > `img.logo` |
//! | `menue_html` | `nav.hauptnavigation` > `ul` > `li` > `a` (`aria-current="page"`) |
//! | `copyright` | Text für `p.fuss-name` |
//! | `kontakt_html` | `p.fuss-kontakt` > `a` (E-Mail, `mailto:`), `span.fuss-trenner`, `a` (Telefon, `tel:`) |
//! | `recht_html` | `nav.fuss-recht` > `ul` > `li` > `a` (Impressum, Datenschutzerklärung) |
//! | `sozial_html` | `nav.sozial` > `ul` > `li` > `a` (`rel="noopener noreferrer"`) > `svg.sozial-symbol` + `span.unsichtbar` |

use super::{eigener_link, esc, Kopf, Umgebung};
use crate::website::menue::SUCHE;
use crate::website::rahmen::url_ok;
use crate::website::sozial;
use crate::website::stand::Rechtslink;
use std::fmt::Write;
use uuid::Uuid;

/// Wörter der Bausteine je Sprache der Website.
pub struct AufbauWoerter {
    pub impressum: &'static str,
    pub datenschutz: &'static str,
    pub nutzungsbedingungen: &'static str,
    pub rechtliches: &'static str,
    pub sozial: &'static str,
    pub startseite: &'static str,
}

pub fn woerter(sprache: &str) -> &'static AufbauWoerter {
    const DE: AufbauWoerter = AufbauWoerter { impressum: "Impressum", datenschutz: "Datenschutzerklärung", nutzungsbedingungen: "Nutzungsbedingungen", rechtliches: "Rechtliches", sozial: "Soziale Medien", startseite: "Startseite" };
    const EN: AufbauWoerter = AufbauWoerter { impressum: "Legal notice", datenschutz: "Privacy policy", nutzungsbedingungen: "Terms of use", rechtliches: "Legal", sozial: "Social media", startseite: "Home" };
    const FR: AufbauWoerter = AufbauWoerter { impressum: "Mentions légales", datenschutz: "Politique de confidentialité", nutzungsbedingungen: "Conditions d’utilisation", rechtliches: "Informations légales", sozial: "Réseaux sociaux", startseite: "Accueil" };
    const ES: AufbauWoerter = AufbauWoerter { impressum: "Aviso legal", datenschutz: "Política de privacidad", nutzungsbedingungen: "Condiciones de uso", rechtliches: "Información legal", sozial: "Redes sociales", startseite: "Inicio" };
    match sprache {
        "en" => &EN,
        "fr" => &FR,
        "es" => &ES,
        _ => &DE,
    }
}

// ------------------------------------------------------------ Kopfmenü

/// Ein Eintrag des Kopfmenüs, wie er erscheint.
pub struct MenueEintrag {
    pub titel: String,
    pub adresse: String,
    /// Die aktuelle Seite (`aria-current="page"`).
    pub aktuell: bool,
    seite: Option<Uuid>,
}

/// Die Einträge des Kopfmenüs: Seiten (ohne Passwort) und die Suche, wie der Stand sie nennt.
/// Aktuell ist der Eintrag, dessen Adresse die der Seite ist; gibt es keinen, der Eintrag der Seite
/// `aktuell` (bei Texten: die Blogseite).
pub fn menue_eintraege(u: &Umgebung, k: &Kopf) -> Vec<MenueEintrag> {
    let st = u.stand;
    let mut e: Vec<MenueEintrag> = st
        .kopfmenue
        .iter()
        .filter_map(|id| {
            if id == SUCHE {
                return Some(MenueEintrag { titel: super::suche::woerter(&u.sprache).titel.to_string(), adresse: u.adresse("/suche"), aktuell: false, seite: None });
            }
            let s = st.seite(Uuid::parse_str(id).ok()?).filter(|s| !s.schutz.aktiv)?;
            Some(MenueEintrag { titel: s.titel.clone(), adresse: u.adresse(&s.slug), aktuell: false, seite: Some(s.id) })
        })
        .collect();
    if k.markieren {
        let hier = u.adresse(&k.ort);
        if let Some(x) = e.iter_mut().find(|x| x.adresse == hier) {
            x.aktuell = true;
        } else if let Some(x) = k.aktuell.and_then(|id| e.iter_mut().find(|x| x.seite == Some(id))) {
            x.aktuell = true;
        }
    }
    e
}

/// Das Kopfmenü als `<nav class="hauptnavigation">`; leer ohne Einträge.
pub fn menue_html(u: &Umgebung, k: &Kopf) -> String {
    let e = menue_eintraege(u, k);
    if e.is_empty() { return String::new(); }
    let mut h = format!("<nav class=\"hauptnavigation\" aria-label=\"{}\">\n<ul>\n", esc(u.w().hauptnavigation));
    for x in &e {
        let an = if x.aktuell { " aria-current=\"page\"" } else { "" };
        let _ = writeln!(h, "<li><a href=\"{}\"{an}>{}</a></li>", esc(&x.adresse), esc(&x.titel));
    }
    h.push_str("</ul>\n</nav>\n");
    h
}

// ------------------------------------------------------------ Kopf

/// Die Marke: das Logo (mit dem Namen der Website als Alternativtext), sonst der Name. Ohne Name
/// und Logo nichts.
pub fn marke(u: &Umgebung, name: &str, start: &str) -> String {
    let Some(l) = u.stand.rahmen.logo.as_ref() else {
        return if name.is_empty() { String::new() } else { format!("<a class=\"marke\" href=\"{}\">{}</a>\n", esc(start), esc(name)) };
    };
    let alt = if name.trim().is_empty() { woerter(&u.sprache).startseite } else { name };
    format!(
        "<a class=\"marke mit-logo\" href=\"{}\"><img class=\"logo\" src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\" decoding=\"async\"></a>\n",
        esc(start),
        esc(&u.logo_adresse(l)),
        esc(alt),
        l.breite,
        l.hoehe
    )
}

// ------------------------------------------------------------ Fuß

/// Das Copyright: „© Jahr Name der Website“. Unmaskiert. Das Jahr ist das der Veröffentlichung,
/// nicht das der Uhr: Derselbe Stand ergibt dieselben Bytes (UMBAU 12.2).
pub fn copyright(u: &Umgebung, name: &str) -> String { format!("© {} {}", u.erstellt.jahr(), name.trim()).trim_end().to_string() }

/// Die Kontaktangaben im Fuß (ab Format 8, nur auf Wunsch): E-Mail und Telefon als Links.
pub fn kontakt_html(u: &Umgebung) -> String {
    let Some(k) = &u.stand.rahmen.kontaktdaten else { return String::new() };
    if !super::ist_email(&k.email) { return String::new(); }
    let mut h = format!("<p class=\"fuss-kontakt\"><a href=\"mailto:{}\">{}</a>", esc(&k.email), esc(&k.email));
    // `tel:` nur mit Ziffern und einem führenden Plus.
    let nummer: String = k.telefon.chars().enumerate().filter(|(i, c)| c.is_ascii_digit() || (*i == 0 && *c == '+')).map(|(_, c)| c).collect();
    if nummer.chars().filter(char::is_ascii_digit).count() >= 3 {
        let _ = write!(h, "<span class=\"fuss-trenner\" aria-hidden=\"true\"> · </span><a href=\"tel:{}\">{}</a>", esc(&nummer), esc(k.telefon.trim()));
    }
    h.push_str("</p>\n");
    h
}

fn rechtslink(u: &Umgebung, x: &Option<Rechtslink>) -> Option<(String, bool)> {
    let x = x.as_ref()?;
    match (&x.seite, &x.url) {
        (Some(id), _) => u.stand.seite(*id).filter(|s| !s.schutz.aktiv).map(|s| (u.adresse(&s.slug), false)),
        (None, Some(url)) if url_ok(url) => {
            let extern_ = !url.starts_with('/');
            Some((if extern_ { url.clone() } else { eigener_link(u, url) }, extern_))
        }
        _ => None,
    }
}

/// Impressum, Datenschutzerklärung und Nutzungsbedingungen: (Beschriftung, Adresse, extern), nur, was
/// der Stand enthält.
pub fn rechtslinks(u: &Umgebung) -> Vec<(&'static str, String, bool)> {
    let w = woerter(&u.sprache);
    let r = &u.stand.rahmen;
    [(w.impressum, &r.impressum), (w.datenschutz, &r.datenschutz), (w.nutzungsbedingungen, &r.nutzungsbedingungen)].into_iter().filter_map(|(n, x)| rechtslink(u, x).map(|(a, e)| (n, a, e))).collect()
}

/// Die Datenschutzerklärung aus Website › Angaben: (Adresse, extern), wenn der Stand sie enthält.
pub fn datenschutz_link(u: &Umgebung) -> Option<(String, bool)> { rechtslink(u, &u.stand.rahmen.datenschutz) }

/// Das Impressum aus Website › Angaben: (Adresse, extern), wenn der Stand es enthält.
pub fn impressum_link(u: &Umgebung) -> Option<(String, bool)> { rechtslink(u, &u.stand.rahmen.impressum) }

/// Die Links zu Impressum und Datenschutzerklärung (auf jeder Seite, in jedem Theme).
pub fn recht_html(u: &Umgebung) -> String {
    let l = rechtslinks(u);
    if l.is_empty() { return String::new(); }
    let mut h = format!("<nav class=\"fuss-recht\" aria-label=\"{}\">\n<ul>\n", esc(woerter(&u.sprache).rechtliches));
    for (n, a, e) in l {
        let ext = if e { " class=\"extern\" rel=\"noopener noreferrer\"" } else { "" };
        let _ = writeln!(h, "<li><a href=\"{}\"{ext}>{}</a></li>", esc(&a), esc(n));
    }
    h.push_str("</ul>\n</nav>\n");
    h
}

/// Die Social-Media-Links als eigene Symbole (kein Skript, nichts von der Plattform).
pub fn sozial_html(u: &Umgebung) -> String {
    let links: Vec<(&sozial::Plattform, &str)> = u.stand.rahmen.sozial.iter().filter(|s| s.url.starts_with("https://") && url_ok(&s.url)).filter_map(|s| sozial::plattform(&s.plattform).map(|p| (p, s.url.as_str()))).collect();
    if links.is_empty() { return String::new(); }
    let mut h = format!("<nav class=\"sozial\" aria-label=\"{}\">\n<ul>\n", esc(woerter(&u.sprache).sozial));
    for (p, url) in links {
        let _ = writeln!(h, "<li><a href=\"{}\" rel=\"noopener noreferrer\" title=\"{}\">{}<span class=\"unsichtbar\">{}</span></a></li>", esc(url), esc(p.name), sozial::symbol(p), esc(p.name));
    }
    h.push_str("</ul>\n</nav>\n");
    h
}
