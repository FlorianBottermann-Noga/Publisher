//! Das Kontaktformular als HTML. Abgeschickt wird mit `briefkasten.js` an den Briefkasten
//! (`briefkasten.php`, docs/SICHERHEIT.md › 7); ohne Skript bleibt das Formular verborgen. Klassen
//! für die Themes:
//!
//! ```text
//! div.kontaktformular#kontaktformular        der ganze Baustein (Anker für Links); mit Bild
//!                                            (ab 0.1.7) `.mit-bild`, mit „Bild zuerst“ `.bild-zuerst`
//!   h2.titel, p.lead                         Überschrift und Einleitung des Bausteins
//!   [div.kontaktformular-spalten             nur mit Bild: div.kontaktformular-bild > img.kontaktformular-foto
//!                                            und div.kontaktformular-inhalt mit allem Folgenden, in der
//!                                            Reihenfolge für schmale Bildschirme]
//!   p.kontaktformular-hinweis                nicht erreichbar (die Website nimmt nichts an)
//!   p.kontaktformular-ohne-skript            ohne Skript: der Weg zum Impressum
//!   div.kontaktformular-status[hidden]       Meldungen von briefkasten.js (aria-live)
//!     .kontaktformular-info | .kontaktformular-erfolg | .kontaktformular-fehlermeldung
//!     p.kontaktformular-status-titel, ul.kontaktformular-fehlerliste
//!   p.kontaktformular-weiter                 „Weitere Nachricht schreiben“ nach Erfolg (Skript)
//!   form.kontaktformular-form[hidden]        data-briefkasten, -schwierigkeit, -seite, -sprache,
//!                                            -baustein, -texte (JSON)
//!     p.kontaktformular-pflichthinweis
//!     div.kontaktformular-felder
//!       div.kontaktformular-feld[data-feld=name|email|betreff|nachricht]
//!         label, span.kontaktformular-stern, input | textarea,
//!         p.kontaktformular-zusatz, p.kontaktformular-feldfehler (Skript)
//!     div.kontaktformular-falle              Honeypot, unsichtbar
//!     p.kontaktformular-datenschutz          Hinweis mit Link zur Datenschutzerklärung
//!     p.knopf-zeile > button.knopf
//! ```

use super::super::darstellung::{absaetze, baustein_bild, esc, feld, ueberschrift, Umgebung};
use super::super::stand::Seite;
use serde_json::Value;
use super::{anker, texte, BETREFF_MAX, EMAIL_MAX, NACHRICHT_MAX, NAME_MAX};
use std::fmt::Write;

/// Die Felder des Formulars: Name, E-Mail (Pflicht), Betreff, Nachricht (Pflicht).
const FELDER: [(&str, bool); 4] = [("name", false), ("email", true), ("betreff", false), ("nachricht", true)];

/// Das Formular eines Bausteins (Inhalt der Sektion, die `darstellung` darum legt). `sprache`
/// ist die Sprache des Inhalts; Beschriftungen und Meldungen stehen in der Sprache der
/// Adresse. Mit einem Bild aus der Veröffentlichung (`daten.medien`) stehen Bild und Formular
/// nebeneinander; ohne ist das HTML dasselbe wie vor 0.1.7. `block`: die Kennung des Bausteins,
/// `d`: seine Daten mit der Einleitung in `text`.
pub fn html(u: &Umgebung, s: &Seite, block: &str, d: &Value, ebene: u8, sprache: &str) -> String {
    let anker = anker(s, block);
    let bild = baustein_bild(u, d, "kontaktformular-foto");
    let zuerst = d.get("bildZuerst").and_then(Value::as_bool).unwrap_or(false);
    let klasse = match (&bild, zuerst) {
        (Some(_), true) => "kontaktformular mit-bild bild-zuerst",
        (Some(_), false) => "kontaktformular mit-bild",
        _ => "kontaktformular",
    };
    let mut h = format!("<div class=\"{klasse}\" id=\"{}\">\n", esc(&anker));
    h.push_str(&ueberschrift(ebene, feld(d, "titel"), "titel"));
    h.push_str(&absaetze(feld(d, "text"), "lead"));
    let inhalt = inhalt(u, s, block, sprache);
    match bild {
        None => h.push_str(&inhalt),
        Some(img) => {
            // Das HTML in der Reihenfolge für schmale Bildschirme (so liest es auch ein
            // Screenreader); breit steht das Bild immer links (basis.css).
            let bild = format!("<div class=\"kontaktformular-bild\">{img}</div>\n");
            let inhalt = format!("<div class=\"kontaktformular-inhalt\">\n{inhalt}</div>\n");
            let (erst, dann) = if zuerst { (bild, inhalt) } else { (inhalt, bild) };
            let _ = write!(h, "<div class=\"kontaktformular-spalten\">\n{erst}{dann}</div>\n");
        }
    }
    h.push_str("</div>\n");
    h
}

/// Die Kennung des Bausteins für den Briefkasten (`[A-Za-z0-9_.:-]{1,100}`), sonst eine feste.
fn baustein_kennung(id: &str) -> &str {
    if !id.is_empty() && id.len() <= 100 && id.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.:-".contains(&c)) { id } else { "kontaktformular" }
}

/// Die Meldungen für `briefkasten.js` (`data-texte`), in der Sprache der Adresse.
fn skript_texte(l: &str) -> String {
    let w = texte::woerter(l);
    serde_json::json!({
        "vorbereiten": w.vorbereiten,
        "senden": w.wird_gesendet,
        "netz": w.netz,
        "bremse": w.gebremst,
        "nicht_moeglich": texte::standard(l, "fehler"),
        "unbekannt": w.nicht_angenommen,
        "fehler_titel": w.fehler_titel,
        "erfolg": texte::standard(l, "erfolg"),
        "weiter": w.weitere,
        "zeilenumbruch": w.zeilenumbruch,
        "zeichen": w.zeichen,
        "zu_lang": w.zu_lang,
        "email_fehlt": w.email_fehlt,
        "email_format": w.email_format,
        "nachricht_fehlt": w.nachricht_fehlt,
    })
    .to_string()
}

/// Alles nach der Einleitung: ohne Annahme ein Hinweis, sonst der Hinweis für Besucher ohne Skript,
/// der Platz für Meldungen und das Formular (verborgen, bis `briefkasten.js` es zeigt).
fn inhalt(u: &Umgebung, s: &Seite, block: &str, sprache: &str) -> String {
    let l_adr = u.sprache.as_str();
    let w = texte::woerter(l_adr);
    let lang = if l_adr == sprache { String::new() } else { format!(" lang=\"{}\"", esc(l_adr)) };
    let mut h = String::new();
    if !u.optionen.kontakt {
        let _ = writeln!(h, "<p class=\"kontaktformular-hinweis\"{lang}>{}</p>", esc(w.nicht_verfuegbar));
        return h;
    }
    u.sammler.briefkasten_merken();
    let id = |teil: &str| format!("kf-{block}-{teil}");

    // Ohne Skript gibt es kein Formular: Die Rechenaufgabe löst der Browser.
    let impressum = super::super::darstellung::aufbau::impressum_link(u)
        .map(|(a, ext)| format!(" <a href=\"{}\"{}>{}</a>", esc(&a), if ext { " rel=\"noopener noreferrer\"" } else { "" }, esc(w.impressum_wege)))
        .unwrap_or_default();
    let _ = writeln!(h, "<p class=\"kontaktformular-ohne-skript\"{lang}>{}{impressum}</p>", esc(w.ohne_skript));
    let _ = writeln!(h, "<div class=\"kontaktformular-status\" id=\"{}\" tabindex=\"-1\" aria-live=\"polite\" hidden{lang}></div>", esc(&id("status")));
    let _ = writeln!(
        h,
        "<form class=\"kontaktformular-form\" method=\"post\" action=\"{ziel}\" accept-charset=\"utf-8\" hidden data-briefkasten=\"{ziel}\" data-schwierigkeit=\"{}\" data-seite=\"{}\" data-sprache=\"{}\" data-baustein=\"{}\" data-texte=\"{}\"{lang}>",
        crate::schaufenster::briefkasten::SCHWIERIGKEIT,
        esc(&u.adresse(&s.slug)),
        esc(l_adr),
        esc(baustein_kennung(block)),
        esc(&skript_texte(l_adr)),
        ziel = super::BRIEFKASTEN,
    );
    let _ = writeln!(h, "<p class=\"kontaktformular-pflichthinweis\">{}</p>", esc(w.pflicht_hinweis));
    h.push_str("<div class=\"kontaktformular-felder\">\n");
    for (name, pflicht) in FELDER {
        let fid = id(name);
        let stern = if pflicht { " <span class=\"kontaktformular-stern\" aria-hidden=\"true\">*</span>" } else { "" };
        let mut attr = String::new();
        if pflicht { attr.push_str(" required aria-required=\"true\""); }
        let mut zusatz = String::new();
        if name == "nachricht" {
            let _ = write!(attr, " aria-describedby=\"{}\"", esc(&id("nachricht-zusatz")));
            let _ = writeln!(zusatz, "<p class=\"kontaktformular-zusatz\" id=\"{}\">{}</p>", esc(&id("nachricht-zusatz")), esc(&w.zeichen_zaehler.replace("{n}", &NACHRICHT_MAX.to_string())));
        }
        let _ = writeln!(h, "<div class=\"kontaktformular-feld\" data-feld=\"{}\">\n<label for=\"{}\">{}{stern}</label>", name, esc(&fid), esc(texte::standard(l_adr, name)));
        match name {
            "nachricht" => {
                let _ = writeln!(h, "<textarea id=\"{}\" name=\"nachricht\" rows=\"8\" maxlength=\"{NACHRICHT_MAX}\"{attr}></textarea>", esc(&fid));
            }
            n => {
                let (typ, auto, max, extra) = match n {
                    "email" => ("email", "email", EMAIL_MAX, " spellcheck=\"false\" autocapitalize=\"off\" inputmode=\"email\""),
                    "name" => ("text", "name", NAME_MAX, ""),
                    _ => ("text", "off", BETREFF_MAX, ""),
                };
                let _ = writeln!(h, "<input id=\"{}\" name=\"{n}\" type=\"{typ}\" autocomplete=\"{auto}\" maxlength=\"{max}\"{extra}{attr}>", esc(&fid));
            }
        }
        h.push_str(&zusatz);
        h.push_str("</div>\n");
    }
    h.push_str("</div>\n");
    // Honeypot: Menschen sehen und erreichen es nicht; wer es ausfüllt, ist ein Programm.
    let _ = writeln!(h, "<div class=\"kontaktformular-falle\" aria-hidden=\"true\">\n<label for=\"{}\">{}</label>\n<input id=\"{}\" name=\"website\" type=\"text\" tabindex=\"-1\" autocomplete=\"off\" value=\"\">\n</div>", esc(&id("website")), esc(w.falle), esc(&id("website")));
    let link = crate::website::darstellung::datenschutz_ziel(u).map(|(a, e)| format!(" <a href=\"{}\"{}>{}</a>", esc(&a), if e { " rel=\"noopener noreferrer\"" } else { "" }, esc(w.datenschutz_link))).unwrap_or_default();
    let _ = writeln!(h, "<p class=\"kontaktformular-datenschutz\" id=\"{}\">{}{link}</p>", esc(&id("datenschutz")), esc(texte::standard(l_adr, "datenschutz")));
    let _ = writeln!(h, "<p class=\"knopf-zeile\"><button class=\"knopf\" type=\"submit\" aria-describedby=\"{}\">{}</button></p>\n</form>", esc(&id("datenschutz")), esc(texte::standard(l_adr, "senden")));
    h
}
