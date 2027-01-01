//! Die Dokumente der statischen Website (docs/UMBAU.md 12.2): jede Adresse, die ein Stand hat,
//! als Datei des Web-Ordners, gezeichnet von denselben Renderern wie die Vorschau, in der Art
//! „statisch“ (`darstellung::Statisch`).
//!
//! Gezeichnet wird aus der öffentlichen Sicht des Stands ([`oeffentlicher_stand`]): eine Sprache
//! (E3), ohne Inhalte geschützter Beiträge und Seiten. Deren Inhalt zeichnet [`dokumente`] aus dem
//! vollständigen Stand, nimmt daraus das `<main>` und gibt es dem Aufrufer ([`Geheim`]), der es
//! verschlüsselt; die Seite selbst trägt dann nur Titel, Passwortfenster und den Tresor (E12). Was
//! `statik` daraus macht (Dateinamen, Bilder, `.htaccess`, `stand.json`), steht dort.
//!
//! | Adresse | Datei |
//! |---|---|
//! | Startseite `/`, Seite `/<slug>/` | `index.html`, `<slug>/index.html` |
//! | weitere Seiten einer Liste (Themes, die blättern) | `<liste>/seite/<n>/index.html` |
//! | Text `/beitraege/<slug>/` | `beitraege/<slug>/index.html` |
//! | Kategorie | `kategorie/<slug>/index.html` (dazu `seite/<n>/`) |
//! | Einbettung geladen | `<seite>/einbettung/<block>/index.html` |
//! | Suche (E19) und ihr Index | `suche/index.html`, `suche.json` |
//! | Fehler, Feed, Sitemap, Regeln | `404.html`, `feed.xml`, `sitemap.xml`, `robots.txt` |
//!
//! [`dokumente`] zeichnet alle Dateien für den Bau, [`dokument_unter`] eine einzelne für die
//! Vorschau des Entwurfs (`website::vorschau`); beide mit denselben Methoden ([`Ziel`]), damit der
//! Entwurf genau das zeigt, was der Bau aus ihm machte.

use super::darstellung::{self, Anfrage, Dokument, Leiste, Optionen, Umgebung};
use super::stand::{self, Seite, Stand};
use crate::fehler::{Ergebnis, Fehler};
use crate::inhalte::VeroeffentlichterText;
use crate::zeit::Zeitpunkt;
use std::collections::BTreeSet;
use uuid::Uuid;

pub use super::darstellung::{bild_endung, medien_datei, website_stil, Statisch, Tresor};

/// Ein Inhalt, der nur verschlüsselt hinausgeht (E12): Kennung des Texts oder der Seite, Titel (für
/// Meldungen), Adresse und das HTML im `<main>`, wie es nach dem Entschlüsseln erscheint.
#[derive(Debug)]
pub struct Geheim<'a> {
    pub id: Uuid,
    pub titel: &'a str,
    pub adresse: &'a str,
    pub html: String,
}

/// Ein Dokument des Web-Ordners.
#[derive(Debug)]
pub struct Dokumentdatei {
    /// Pfad im Web-Ordner (`index.html`, `blog/index.html`, `feed.xml`).
    pub pfad: String,
    pub inhalt: String,
    /// Ursprünge der eingebetteten Anbieter dieser Seite (für den Kopf in `.htaccess`).
    pub rahmen: Vec<&'static str>,
}

/// Was außer dem Stand in die Seiten eingeht. Es wirkt mit dem nächsten Bau, ohne neue
/// Veröffentlichung (docs/UMBAU.md 12.2).
#[derive(Clone, Debug, Default)]
pub struct Werte {
    /// Die Website hat ein Favicon (`statik::FAVICON` in der Wurzel).
    pub favicon: bool,
    /// „Publisher by SlowAutomatics“ im Fuß.
    pub publisher_hinweis: bool,
    /// Ohne Passwort für die ganze Website: `robots.txt` erlaubt das Durchsuchen.
    pub offen: bool,
    /// Das Kontaktformular nimmt an (Briefkasten auf dem Webspace bereit); sonst ein Hinweis.
    pub kontakt: bool,
    /// Der Wartungsmodus mit seinem Satz (leer: der vorgegebene). Der Stand enthält dann nur die
    /// Rechtsseiten (`website::wartung::anwenden`).
    pub wartung: Option<String>,
}

/// Die öffentliche Sicht eines Stands für die statische Website: ohne Inhalte geschützter Beiträge (`Stand::ohne_geschuetzte_inhalte`) und geschützter Seiten. Was
/// hier fehlt, kann keine Seite zeigen; geschützte Inhalte gehen nur verschlüsselt hinaus.
pub fn oeffentlicher_stand(stand: &Stand) -> Stand {
    let mut s = stand.ohne_geschuetzte_inhalte().unwrap_or_else(|| stand.clone());
    for seite in s.seiten.iter_mut().filter(|x| x.schutz.aktiv) {
        seite.bloecke = serde_json::json!([]);
        seite.schutz.hash = None;
    }
    s
}

/// Der Pfad im Web-Ordner zu einer Adresse der statischen Website (`/` → `index.html`,
/// `/blog/` → `blog/index.html`, `/feed.xml` → `feed.xml`).
pub fn datei_zu(adresse: &str) -> String {
    let a = adresse.trim_start_matches('/');
    if a.is_empty() { "index.html".into() } else if a.ends_with('/') { format!("{a}index.html") } else { a.to_string() }
}

/// Lokale Verweise (`href="/…"`) mit Schrägstrich am Ende, wie jede Adresse der statischen
/// Website. Die Renderer setzen ihn selbst, wo sie eine Adresse bilden; Links im Fließtext
/// (`inhalte::inline`) stehen dagegen, wie sie eingegeben wurden. Text enthält kein `href="`
/// (Anführungszeichen sind dort maskiert); Dateien, Abfrage und Anker bleiben.
///
/// Der Wert ist schon maskiert, und das `#` von `&#39;` (Apostroph) ist kein Anker: Für die Suche
/// nach Abfrage und Anker steht dort kurz der Apostroph selbst. Ein `&` des Werts ist immer
/// `&amp;`, `&#39;` kann also nichts anderes sein.
fn verweise_mit_schraegstrich(html: String) -> String {
    let mut aus = String::with_capacity(html.len() + 64);
    let mut rest = html.as_str();
    while let Some(i) = rest.find("href=\"/") {
        aus.push_str(&rest[..i + 6]);
        rest = &rest[i + 6..];
        let ende = rest.find('"').unwrap_or(rest.len());
        let wert = &rest[..ende];
        if wert.starts_with("//") {
            aus.push_str(wert);
        } else if wert.contains("&#39;") {
            aus.push_str(&darstellung::mit_schraegstrich(wert.replace("&#39;", "'")).replace('\'', "&#39;"));
        } else {
            aus.push_str(&darstellung::mit_schraegstrich(wert.to_string()));
        }
        rest = &rest[ende..];
    }
    aus.push_str(rest);
    aus
}

fn datei(pfad: String, d: Dokument) -> Dokumentdatei { Dokumentdatei { pfad, inhalt: verweise_mit_schraegstrich(d.html), rahmen: d.rahmen } }

/// Was unter einer Adresse der statischen Website steht, ohne Einbettung.
#[derive(Clone, Debug)]
pub enum Ziel<'a> {
    Seite(&'a Seite),
    Text(&'a VeroeffentlichterText),
    /// Die Texte einer Kategorie, mit ihrem Slug.
    Kategorie(String),
    Suche,
    /// `suche.json`, der Index der Suche.
    Suchindex,
    /// `404.html`.
    Fehlerseite,
}

impl Ziel<'_> {
    /// Geht nur verschlüsselt hinaus (E12): eine geschützte Seite oder ein geschützter Text.
    pub fn geschuetzt(&self) -> bool {
        match self {
            Ziel::Seite(s) => s.schutz.aktiv,
            Ziel::Text(t) => t.geschuetzt(),
            _ => false,
        }
    }
}

/// Die Kategorien, die veröffentlichte Texte tragen: je eine Seite.
fn kategorien(s: &Stand) -> BTreeSet<String> {
    s.texte.iter().flat_map(|t| &t.kategorien).map(|n| stand::slug_aus(n)).filter(|x| !x.is_empty()).collect()
}

/// Die Adresse einer Seite mit geladener Einbettung: `<adresse>einbettung/<block>/`.
fn einbettung_adresse(adresse: &str, block: &str) -> String { format!("{adresse}einbettung/{block}/") }

/// Die Seite und die Kennung einer Adresse mit geladener Einbettung (`/x/einbettung/<block>/` →
/// `/x/` und `<block>`, `/einbettung/<block>/` → `/`), mit oder ohne Schrägstrich am Ende.
pub fn einbettung_aus(adresse: &str) -> Option<(&str, &str)> {
    let rest = adresse.strip_suffix('/').unwrap_or(adresse);
    let (vorne, block) = rest.rsplit_once('/')?;
    let seite = vorne.strip_suffix("einbettung")?;
    let block_gut = !block.is_empty() && block.len() <= 64 && block.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    (seite.ends_with('/') && block_gut).then_some((seite, block))
}

/// Zeichnet mit frischer Umgebung je Datei (jede Seite sammelt ihre eigenen Bildregeln und
/// Einbettungen). Der Bau ([`dokumente`]) und die Vorschau des Entwurfs ([`dokument_unter`])
/// zeichnen jede Datei mit denselben Methoden.
struct Zeichner<'a> {
    /// Der vollständige Stand (für den Inhalt geschützter Seiten und Texte).
    voll: &'a Stand,
    /// Seine öffentliche Sicht ([`oeffentlicher_stand`]), aus der alles andere entsteht.
    stand: &'a Stand,
    erstellt: Zeitpunkt,
    basis: String,
    optionen: Optionen,
    statisch: &'a Statisch,
}

impl<'a> Zeichner<'a> {
    fn neu(voll: &'a Stand, stand: &'a Stand, erstellt: Zeitpunkt, statisch: &'a Statisch, werte: &Werte) -> Zeichner<'a> {
        let optionen = Optionen { favicon: werte.favicon, publisher_hinweis: werte.publisher_hinweis, kontakt: werte.kontakt, hinweis_leiste: None, wartung: werte.wartung.is_some() };
        Zeichner { voll, stand, erstellt, basis: grundadresse(&stand.website.adresse), optionen, statisch }
    }

    fn umgebung(&self, anfrage: Anfrage) -> Umgebung<'_> {
        let mut u = Umgebung::neu(self.stand, self.erstellt, self.basis.clone(), self.optionen.clone(), self.statisch);
        u.anfrage = anfrage;
        u
    }

    /// Die Adresse von `pfad` (mit `/` am Ende).
    fn adresse(&self, pfad: &str) -> String { darstellung::mit_schraegstrich(pfad.to_string()) }

    /// Die Adresse eines Ziels.
    fn adresse_von(&self, ziel: &Ziel) -> String {
        match ziel {
            Ziel::Seite(s) => self.adresse(&s.slug),
            Ziel::Text(t) => self.adresse(&format!("/beitraege/{}", t.slug)),
            Ziel::Kategorie(slug) => self.adresse(&format!("/kategorie/{slug}")),
            Ziel::Suche => self.adresse("/suche"),
            Ziel::Suchindex => "/suche.json".into(),
            Ziel::Fehlerseite => "/404.html".into(),
        }
    }

    /// Das Ziel unter einer Adresse (ohne Einbettung); in der Reihenfolge von
    /// [`dokumente`], wo zwei Ziele dieselbe Adresse hätten (dann bricht der Bau ab).
    fn finden(&self, adresse: &str) -> Option<Ziel<'a>> {
        let s = self.stand;
        let ziele = s.seiten.iter().map(Ziel::Seite).chain(s.texte.iter().map(Ziel::Text)).chain(kategorien(s).into_iter().map(Ziel::Kategorie));
        ziele.chain([Ziel::Suche, Ziel::Suchindex, Ziel::Fehlerseite]).find(|z| self.adresse_von(z) == adresse)
    }

    /// Ein offenes Ziel, wie `u.anfrage` es erbittet (Einbettung). `None`: `suche.json` ist kein
    /// Dokument, eine Kategorie ohne Texte gibt es nicht.
    fn offen(&self, u: &Umgebung, ziel: &Ziel) -> Option<Dokument> {
        match ziel {
            Ziel::Seite(s) => Some(darstellung::seite(u, s)),
            Ziel::Text(t) => Some(darstellung::beitrag(u, t)),
            Ziel::Kategorie(slug) => darstellung::kategorie(u, slug),
            Ziel::Suche => Some(darstellung::suche::seite(u)),
            Ziel::Fehlerseite => Some(darstellung::nicht_gefunden(u)),
            Ziel::Suchindex => None,
        }
    }

    /// Ein offenes Ziel unter seiner Adresse und die Einbettungen, die es zeigt.
    fn grundseite(&self, ziel: &Ziel) -> Option<(Dokumentdatei, Vec<String>)> {
        let adresse = self.adresse_von(ziel);
        if let Ziel::Suchindex = ziel {
            // Aus derselben Sicht wie die Seite der Suche.
            let u = self.umgebung(Anfrage { pfad: self.adresse_von(&Ziel::Suche), ..Anfrage::default() });
            return Some((Dokumentdatei { pfad: "suche.json".into(), inhalt: darstellung::suche::index(&u), rahmen: Vec::new() }, Vec::new()));
        }
        let u = self.umgebung(Anfrage { pfad: adresse.clone(), ..Anfrage::default() });
        let d = self.offen(&u, ziel)?;
        Some((datei(datei_zu(&adresse), d), u.sammler.einbettungen()))
    }

    /// Ein offenes Ziel mit geladener Einbettung `block`.
    fn mit_einbettung(&self, ziel: &Ziel, block: &str) -> Option<Dokumentdatei> {
        let adresse = self.adresse_von(ziel);
        let u = self.umgebung(Anfrage { pfad: adresse.clone(), einbettung: Some(block.to_string()), ..Anfrage::default() });
        self.offen(&u, ziel).map(|d| datei(datei_zu(&einbettung_adresse(&adresse, block)), d))
    }

    /// Ein Ziel mit seinen Einbettungen mit geladenem Rahmen. `false`: Das Ziel gibt es nicht.
    fn mit_einbettungen(&self, ziel: &Ziel, aus: &mut Vec<Dokumentdatei>) -> bool {
        let Some((d, einbettungen)) = self.grundseite(ziel) else { return false };
        aus.push(d);
        for block in einbettungen {
            if let Some(d) = self.mit_einbettung(ziel, &block) { aus.push(d); }
        }
        true
    }

    /// Eine geschützte Seite oder ein geschützter Text: Der Inhalt kommt aus dem vollständigen Stand
    /// und geht an `geheim`, die Datei trägt nur Titel, Passwortfenster und den Tresor. Dieselbe
    /// Umgebung zeichnet erst den Inhalt, dann die Datei: So nennt deren Richtlinie die Anbieter
    /// der Einbettungen im Inhalt.
    fn geschuetzt(&self, ziel: &Ziel, geheim: &mut dyn FnMut(Geheim) -> Ergebnis<Tresor>) -> Ergebnis<Dokumentdatei> {
        let adresse = self.adresse_von(ziel);
        let u = self.umgebung(Anfrage { pfad: adresse.clone(), verschluesselt: true, ..Anfrage::default() });
        let d = match ziel {
            Ziel::Seite(seite) => {
                let voll = self.voll.seiten.iter().find(|x| x.id == seite.id).unwrap_or(seite);
                let html = inhalt_von(&darstellung::seite(&u, voll), &seite.titel)?;
                let tresor = geheim(Geheim { id: seite.id, titel: &seite.titel, adresse: &adresse, html })?;
                darstellung::seite_verschluesselt(&u, seite, &tresor)
            }
            Ziel::Text(t) => {
                let voll = self.voll.texte.iter().find(|x| x.id == t.id).unwrap_or(t);
                let html = inhalt_von(&darstellung::beitrag(&u, voll), &t.titel)?;
                let tresor = geheim(Geheim { id: t.id, titel: &t.titel, adresse: &adresse, html })?;
                darstellung::beitrag_verschluesselt(&u, t, &tresor)
            }
            _ => return Err(Fehler::intern("Nur Seiten und Texte sind geschützt.")),
        };
        Ok(datei(datei_zu(&adresse), d))
    }
}

/// Alle Dokumente der statischen Website aus `stand` (dem vollständigen; gezeichnet wird aus
/// seiner öffentlichen Sicht). Die Reihenfolge ist fest; doppelte Pfade (eine Seite namens
/// `seite` neben einer blätternden Startseite) prüft `statik`. `geheim` verschlüsselt den Inhalt
/// geschützter Beiträge und Seiten; scheitert es, gibt es keine Dokumente.
pub fn dokumente(stand: &Stand, erstellt: Zeitpunkt, statisch: &Statisch, werte: &Werte, geheim: &mut dyn FnMut(Geheim) -> Ergebnis<Tresor>) -> Ergebnis<Vec<Dokumentdatei>> {
    let s = oeffentlicher_stand(stand);
    let z = Zeichner::neu(stand, &s, erstellt, statisch, werte);
    let mut aus = Vec::new();

    // Seiten. Geschützte Seiten und Texte gehen nur verschlüsselt hinaus.
    for seite in &s.seiten {
        let ziel = Ziel::Seite(seite);
        if ziel.geschuetzt() {
            aus.push(z.geschuetzt(&ziel, geheim)?);
            continue;
        }
        z.mit_einbettungen(&ziel, &mut aus);
    }

    // Texte.
    for t in &s.texte {
        let ziel = Ziel::Text(t);
        if ziel.geschuetzt() {
            aus.push(z.geschuetzt(&ziel, geheim)?);
        } else {
            z.mit_einbettungen(&ziel, &mut aus);
        }
    }

    // Die Kategorien, die veröffentlichte Texte tragen.
    for slug in kategorien(&s) {
        z.mit_einbettungen(&Ziel::Kategorie(slug), &mut aus);
    }

    // In Wartung stehen Startseite und Fehlerseite für alles, was gerade fehlt: auch für Suche und Feed.
    if let Some(text) = &werte.wartung {
        for (pfad, fehlt) in [("index.html", false), ("404.html", true)] {
            let adresse = if fehlt { "/404.html" } else { "/" };
            let u = z.umgebung(Anfrage { pfad: adresse.into(), ..Anfrage::default() });
            aus.push(datei(pfad.into(), darstellung::wartung(&u, text, fehlt)));
        }
        aus.push(Dokumentdatei { pfad: "robots.txt".into(), inhalt: darstellung::robots("", werte.offen), rahmen: Vec::new() });
        return Ok(aus);
    }

    // Die Suche und ihr Index (E19), aus derselben öffentlichen Sicht, und die Fehlerseite.
    for ziel in [Ziel::Suche, Ziel::Suchindex, Ziel::Fehlerseite] {
        aus.extend(z.grundseite(&ziel).map(|(d, _)| d));
    }

    // Feed, Sitemap, Regeln für Suchmaschinen.
    let u = z.umgebung(Anfrage::default());
    aus.push(Dokumentdatei { pfad: "feed.xml".into(), inhalt: darstellung::feed(&u), rahmen: Vec::new() });
    aus.push(Dokumentdatei { pfad: "sitemap.xml".into(), inhalt: darstellung::sitemap(&u), rahmen: Vec::new() });
    aus.push(Dokumentdatei { pfad: "robots.txt".into(), inhalt: darstellung::robots(&z.basis, werte.offen), rahmen: Vec::new() });
    Ok(aus)
}

/// Die Datei unter einer Adresse, gezeichnet wie in [`dokumente`]: für die Vorschau des Entwurfs,
/// die je Abruf nur eine Adresse braucht. `adresse` wie im Web-Ordner (`/`, `/blog/seite/2/`,
/// `/ueber-mich/einbettung/<block>/`, `/suche.json`, `/404.html`); Feed, Sitemap und `robots.txt`
/// gehören nicht dazu. `leiste` setzt je Ziel einen Hinweis oben auf die Seite (die Website selbst
/// hat keinen). `geheim` bekommt den Inhalt geschützter Seiten und Texte. `None`: Unter der Adresse
/// steht nichts (dann gilt `/404.html`).
pub fn dokument_unter(stand: &Stand, erstellt: Zeitpunkt, statisch: &Statisch, werte: &Werte, adresse: &str, leiste: &dyn Fn(&Ziel) -> Option<Leiste>, geheim: &mut dyn FnMut(Geheim) -> Ergebnis<Tresor>) -> Ergebnis<Option<Dokumentdatei>> {
    let s = oeffentlicher_stand(stand);
    let mut z = Zeichner::neu(stand, &s, erstellt, statisch, werte);
    let (grund, block) = match einbettung_aus(adresse) {
        Some((g, b)) => (g, Some(b)),
        None => (adresse, None),
    };
    let Some(ziel) = z.finden(grund) else { return Ok(None) };
    z.optionen.hinweis_leiste = leiste(&ziel);
    let datei = match block {
        None if ziel.geschuetzt() => Some(z.geschuetzt(&ziel, geheim)?),
        None => z.grundseite(&ziel).map(|(d, _)| d),
        // Einbettungen gibt es nur, wo `dokumente` sie zeichnet.
        Some(b) if !ziel.geschuetzt() && matches!(ziel, Ziel::Seite(_) | Ziel::Text(_) | Ziel::Kategorie(_)) => match z.grundseite(&ziel) {
            Some((_, einbettungen)) if einbettungen.iter().any(|e| e == b) => z.mit_einbettung(&ziel, b),
            _ => None,
        },
        _ => None,
    };
    Ok(datei.filter(|d| d.pfad == datei_zu(adresse)))
}

/// Das `<main>` eines Dokuments mit Schrägstrichen wie im Web-Ordner, für den Tresor.
fn inhalt_von(d: &Dokument, titel: &str) -> Ergebnis<String> {
    let m = darstellung::main_inhalt(&d.html).ok_or_else(|| Fehler::intern(format!("Der Inhalt von „{titel}“ ließ sich nicht fassen.")))?;
    Ok(verweise_mit_schraegstrich(m.to_string()))
}

/// Die Hauptadresse der Website ohne Schrägstrich am Ende: `https://` und die Adresse aus den
/// Grunddaten (`website.adresse`), sonst leer. Ohne sie gibt es keine absoluten Links (Feed
/// relativ, keine `canonical`, leere Sitemap). Eine Anfrage bestimmt sie nie.
pub(super) fn grundadresse(website: &str) -> String {
    let adresse = website.trim();
    if !adresse.is_empty() && adresse.chars().all(|c| c.is_ascii_alphanumeric() || ".-:".contains(c)) {
        return format!("https://{adresse}");
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adressen_werden_zu_dateien() {
        assert_eq!(datei_zu("/"), "index.html");
        assert_eq!(datei_zu("/blog/"), "blog/index.html");
        assert_eq!(datei_zu("/blog/seite/2/"), "blog/seite/2/index.html");
        assert_eq!(datei_zu("/feed.xml"), "feed.xml");
    }

    #[test]
    fn fliesstext_links_bekommen_den_schraegstrich() {
        let html = "<a href=\"/ueber-mich\" rel=\"x\">a</a><a href=\"/blog#x\">b</a><link href=\"/theme/a-1.css\"><a href=\"https://e.org/x\">c</a><a href=\"//e.org\">d</a><img src=\"/medien/a\">".to_string();
        assert_eq!(verweise_mit_schraegstrich(html), "<a href=\"/ueber-mich/\" rel=\"x\">a</a><a href=\"/blog/#x\">b</a><link href=\"/theme/a-1.css\"><a href=\"https://e.org/x\">c</a><a href=\"//e.org\">d</a><img src=\"/medien/a\">");
    }

    /// Der Text ist schon maskiert: Das `#` von `&#39;` (Apostroph) ist kein Anker.
    #[test]
    fn apostroph_im_link_ist_kein_anker() {
        let html = "<a href=\"/it&#39;s\">a</a><a href=\"/it&#39;s#teil\">b</a><a href=\"/a&amp;b?x=&#39;\">c</a><a href=\"/it&#39;s/\">d</a><a href=\"/o&#39;neil.pdf\">e</a>".to_string();
        assert_eq!(
            verweise_mit_schraegstrich(html),
            "<a href=\"/it&#39;s/\">a</a><a href=\"/it&#39;s/#teil\">b</a><a href=\"/a&amp;b/?x=&#39;\">c</a><a href=\"/it&#39;s/\">d</a><a href=\"/o&#39;neil.pdf\">e</a>"
        );
        // So kommt er aus dem Fließtext eines Blocks.
        let d = serde_json::json!({ "formate": { "t": [{ "art": "link", "von": 0, "bis": 4, "wert": "/it's" }] } });
        let h = verweise_mit_schraegstrich(crate::inhalte::inline::absaetze("Link", &d, "t", ""));
        assert!(h.contains("href=\"/it&#39;s/\""), "{h}");
    }

    #[test]
    fn schraegstrich_nur_fuer_seiten() {
        use super::darstellung::mit_schraegstrich as m;
        assert_eq!(m("/".into()), "/");
        assert_eq!(m("/blog".into()), "/blog/");
        assert_eq!(m("/blog#x".into()), "/blog/#x");
        assert_eq!(m("/feed.xml".into()), "/feed.xml");
        assert_eq!(m("/beitraege/a-b".into()), "/beitraege/a-b/");
        assert_eq!(m("#anker".into()), "#anker");
    }

    #[test]
    fn einbettung_aus_der_adresse() {
        assert_eq!(einbettung_aus("/ueber-mich/einbettung/vid/"), Some(("/ueber-mich/", "vid")));
        assert_eq!(einbettung_aus("/einbettung/b-1x_2/"), Some(("/", "b-1x_2")));
        assert_eq!(einbettung_aus("/a/b/einbettung/vid"), Some(("/a/b/", "vid")));
        for nicht in ["/", "/einbettung/", "/ueber-mich/", "/xeinbettung/vid/", "/einbettung/vid/x/", "/einbettung/a.b/"] {
            assert_eq!(einbettung_aus(nicht), None, "{nicht}");
        }
    }

    /// Die Adresse einer Datei im Web-Ordner (`index.html` → `/`, `blog/index.html` → `/blog/`).
    fn adresse_zu(pfad: &str) -> String {
        match pfad.strip_suffix("index.html") {
            Some(ordner) => format!("/{ordner}"),
            None => format!("/{pfad}"),
        }
    }

    /// Die Vorschau des Entwurfs zeichnet jede Datei so wie der Bau (UMBAU 12.2): Für die
    /// Beispielwebsite aus 0.29.0 (`tests/gemeinsam/stand_beispiel.json`, ein Stand im Format 3 mit
    /// geschützten Seiten und Texten und Einbettungen) in jedem Theme liefert
    /// [`dokument_unter`] unter der Adresse jeder Datei aus [`dokumente`] genau dieselben Bytes
    /// und dieselben Anbieter. Mit und ohne annehmendes Kontaktformular.
    #[test]
    fn eine_adresse_wie_der_bau() {
        use sha2::{Digest, Sha256};
        let quelle = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gemeinsam/stand_beispiel.json");
        let beispiel: Stand = super::stand::lesen(serde_json::from_str(&std::fs::read_to_string(&quelle).unwrap()).unwrap()).unwrap();
        // Wie `statik::verschluesselung`, nur ohne Zufall: gleicher Inhalt, gleicher Tresor.
        let mut geheim = |g: Geheim| -> Ergebnis<Tresor> {
            let daten = Sha256::digest(g.html.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
            Ok(Tresor { salz: g.id.to_string(), runden: 100_000, iv: g.adresse.to_string(), daten })
        };
        let erstellt = Zeitpunkt::aus_utc(2026, 12, 5, 12, 0, 0).unwrap();
        let mut geprueft = 0;
        let (mut einbettungen, mut verschluesselt, mut formulare) = (0, 0, 0);
        for theme in super::super::themes::DEFINITIONEN.iter().map(|d| d.kennung) {
            let mut stand = beispiel.clone();
            stand.website.theme = theme.to_string();
            for annahme in [false, true] {
                let mut dateien = std::collections::BTreeMap::new();
                for name in ["basis.css", "basis.js", "textbausteine.css", "website.css", "suche.js", "entschluesseln.js", "briefkasten.js"] {
                    let (stamm, endung) = name.rsplit_once('.').unwrap();
                    dateien.insert(name.to_string(), format!("/theme/{stamm}-{}.{endung}", "a".repeat(64)));
                }
                if !annahme { dateien.remove("briefkasten.js"); }
                let statisch = Statisch { dateien, https: true };
                let werte = Werte { favicon: true, publisher_hinweis: true, offen: true, kontakt: annahme, wartung: None };
                let alle = dokumente(&stand, erstellt, &statisch, &werte, &mut geheim).unwrap();
                for d in &alle {
                    let adresse = adresse_zu(&d.pfad);
                    let einzeln = dokument_unter(&stand, erstellt, &statisch, &werte, &adresse, &|_| None, &mut geheim).unwrap();
                    if matches!(d.pfad.as_str(), "feed.xml" | "sitemap.xml" | "robots.txt") {
                        assert!(einzeln.is_none(), "{theme}: {adresse}");
                        continue;
                    }
                    let e = einzeln.unwrap_or_else(|| panic!("{theme}: {adresse} fehlt"));
                    assert_eq!(e.pfad, d.pfad, "{theme}: {adresse}");
                    assert!(e.inhalt == d.inhalt, "{theme}: {adresse} anders gezeichnet");
                    assert_eq!(e.rahmen, d.rahmen, "{theme}: {adresse}");
                    geprueft += 1;
                    if adresse.contains("/einbettung/") { einbettungen += 1; }
                    if d.inhalt.contains("<section class=\"block verschluesselt\"") { verschluesselt += 1; }
                    if annahme && d.inhalt.contains("briefkasten-") { formulare += 1; }
                    // Ohne Schrägstrich am Ende gibt es keine Seite (die Vorschau leitet weiter).
                    if adresse.len() > 1 && adresse.ends_with('/') {
                        assert!(dokument_unter(&stand, erstellt, &statisch, &werte, adresse.trim_end_matches('/'), &|_| None, &mut geheim).unwrap().is_none(), "{adresse}");
                    }
                }
            }
            // Was der Bau nicht hat, gibt es auch einzeln nicht.
            let statisch = Statisch::default();
            for nicht in ["/gibt-es-nicht/", "/blog/seite/999/", "/einbettung/gibt-es-nicht/", "/beitraege/", "/seite/2/", "/feed.xml", "/index.html", "/theme/basis.css"] {
                assert!(dokument_unter(&stand, erstellt, &statisch, &Werte::default(), nicht, &|_| None, &mut geheim).unwrap().is_none(), "{theme}: {nicht}");
            }
        }
        // Jede Art von Datei kam vor.
        assert!(geprueft > 200 && einbettungen > 0 && verschluesselt > 0 && formulare > 0, "{geprueft} {einbettungen} {verschluesselt} {formulare}");
    }

    #[test]
    fn grundadresse_aus_der_website() {
        assert_eq!(grundadresse(" example.org "), "https://example.org");
        assert_eq!(grundadresse(""), "");
        assert_eq!(grundadresse("example.org/pfad"), "");
    }
}
