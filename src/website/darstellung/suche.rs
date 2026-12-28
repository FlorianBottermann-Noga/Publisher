//! Die Suche der Website (E19, ab 1.0.0; docs/UMBAU.md 12.2): die Seite `/suche/` und ihr Index
//! `suche.json`. Gesucht wird im Browser (`themes/suche.js`), denn die Website hat keinen Server,
//! der sucht. Der Index entsteht aus der Sicht, aus der auch die Seiten gezeichnet werden: Was
//! dort fehlt (der Inhalt geschützter Beiträge), kann auch die Suche nicht finden.
//!
//! Ein Eintrag je Text, neueste zuerst: `{titel, anriss?, datum, datumText, kategorien,
//! adresse}`. Ein geschützter Text steht nur mit Titel, Adresse, Datum und `geschuetzt: true`
//! darin, mit Anriss nur, wenn die Kurzbeschreibung gezeigt werden darf; seine Kategorien findet
//! die Suche nicht.

use super::{datum, esc, rahmen, zeit, Dokument, Kopf, Umgebung, SCHLOSS};
use serde_json::{json, Value};
use std::fmt::Write;

/// Die Wörter der Suche. Die Zahlen setzt das Skript ein (`{n}`, `{m}`).
pub struct SuchWoerter {
    /// Titel der Seite und Beschriftung des Menüpunkts.
    pub titel: &'static str,
    pub feld: &'static str,
    pub knopf: &'static str,
    pub ohne_skript: &'static str,
    pub leer: &'static str,
    pub treffer1: &'static str,
    pub treffer: &'static str,
    pub mehr: &'static str,
    pub fehler: &'static str,
}

pub fn woerter(sprache: &str) -> &'static SuchWoerter {
    const DE: SuchWoerter = SuchWoerter {
        titel: "Suche",
        feld: "Suchbegriff",
        knopf: "Suchen",
        ohne_skript: "Die Suche läuft im Browser. Bitte erlaube JavaScript für diese Seite.",
        leer: "Nichts gefunden.",
        treffer1: "Ein Treffer.",
        treffer: "{n} Treffer.",
        mehr: "Die ersten {n} von {m} Treffern.",
        fehler: "Die Suche ist gerade nicht verfügbar.",
    };
    const EN: SuchWoerter = SuchWoerter {
        titel: "Search",
        feld: "Search term",
        knopf: "Search",
        ohne_skript: "The search runs in your browser. Please allow JavaScript for this page.",
        leer: "Nothing found.",
        treffer1: "One result.",
        treffer: "{n} results.",
        mehr: "The first {n} of {m} results.",
        fehler: "Search is not available right now.",
    };
    const FR: SuchWoerter = SuchWoerter {
        titel: "Recherche",
        feld: "Terme recherché",
        knopf: "Rechercher",
        ohne_skript: "La recherche fonctionne dans le navigateur. Merci d’autoriser JavaScript pour cette page.",
        leer: "Aucun résultat.",
        treffer1: "Un résultat.",
        treffer: "{n} résultats.",
        mehr: "Les {n} premiers résultats sur {m}.",
        fehler: "La recherche n’est pas disponible pour le moment.",
    };
    const ES: SuchWoerter = SuchWoerter {
        titel: "Buscar",
        feld: "Término de búsqueda",
        knopf: "Buscar",
        ohne_skript: "La búsqueda funciona en el navegador. Permite JavaScript para esta página.",
        leer: "No se encontró nada.",
        treffer1: "Un resultado.",
        treffer: "{n} resultados.",
        mehr: "Los primeros {n} de {m} resultados.",
        fehler: "La búsqueda no está disponible en este momento.",
    };
    match sprache {
        "en" => &EN,
        "fr" => &FR,
        "es" => &ES,
        _ => &DE,
    }
}

/// Die Seite `/suche/`: Formular, Status und die leere Trefferliste. Das Formular schickt `?q=` an
/// dieselbe Seite; das Skript liest es, lädt den Index und zeigt die Treffer, ohne neu zu laden.
/// Ohne Skript sagt die Seite, warum nichts geschieht. Die Vorlage trägt das Zeichen „geschützt“,
/// das das Skript für geschützte Texte klont.
pub fn seite(u: &Umgebung) -> Dokument {
    let w = woerter(&u.sprache);
    let ww = u.w();
    let mut main = String::with_capacity(2048);
    let _ = write!(
        main,
        "<section class=\"block suche\" data-index=\"{}\" data-leer=\"{}\" data-treffer1=\"{}\" data-treffer=\"{}\" data-mehr=\"{}\" data-fehler=\"{}\">\n<div class=\"lesespalte\">\n",
        esc(&u.adresse("/suche.json")),
        esc(w.leer),
        esc(w.treffer1),
        esc(w.treffer),
        esc(w.mehr),
        esc(w.fehler)
    );
    let _ = writeln!(main, "<h1 class=\"titel\">{}</h1>", esc(w.titel));
    let _ = writeln!(
        main,
        "<form class=\"suche-form\" role=\"search\" action=\"{}\" method=\"get\">\n<label for=\"suche-q\">{}</label>\n<div class=\"suche-zeile\">\n<input id=\"suche-q\" name=\"q\" type=\"search\" maxlength=\"100\" autocomplete=\"off\" enterkeyhint=\"search\">\n<button class=\"knopf\" type=\"submit\">{}</button>\n</div>\n</form>",
        esc(&u.adresse("/suche")),
        esc(w.feld),
        esc(w.knopf)
    );
    let _ = writeln!(main, "<noscript><p class=\"suche-hinweis\">{}</p></noscript>", esc(w.ohne_skript));
    main.push_str("<p class=\"suche-status\" role=\"status\" aria-live=\"polite\"></p>\n<div class=\"teaser-liste suche-treffer\"></div>\n");
    let _ = writeln!(
        main,
        "<template class=\"suche-vorlage\"><span class=\"schutz-marke\" lang=\"{}\">{SCHLOSS}<span aria-hidden=\"true\">{}</span><span class=\"unsichtbar\">{}</span></span></template>",
        esc(&u.sprache),
        esc(ww.marke_geschuetzt),
        esc(ww.marke_geschuetzt_lang)
    );
    main.push_str("</div>\n</section>\n");
    let name = &u.stand.website.name;
    let mut k = Kopf::neu(format!("{} · {name}", w.titel), "", "/suche".into());
    // Eine Seite ohne eigenen Inhalt: nicht für Suchmaschinen, nicht in der Sitemap.
    k.noindex = true;
    k.suche = true;
    rahmen(u, k, &main)
}

/// Der Index `suche.json` für die Sprache der Umgebung (siehe Moduldokumentation).
pub fn index(u: &Umgebung) -> String {
    let texte: Vec<Value> = u
        .stand
        .texte_neueste_zuerst()
        .into_iter()
        .map(|t| {
            let mut v = json!({
                "titel": t.titel,
                "datum": zeit(t.veroeffentlicht_am),
                "datumText": datum(t.veroeffentlicht_am, t.versatz_minuten, &u.sprache),
                "adresse": u.adresse(&format!("/beitraege/{}", t.slug)),
            });
            // Die öffentliche Sicht hat die Kurzbeschreibung geschützter Texte schon geleert, wo sie
            // nicht gezeigt werden darf (`stand::beitrag_verschliessen`); hier noch einmal.
            let darf = t.schutz.as_ref().is_none_or(|s| s.kurz_zeigen);
            let anriss = t.beschreibung.trim();
            if darf && !anriss.is_empty() { v["anriss"] = json!(anriss); }
            if t.geschuetzt() {
                v["geschuetzt"] = json!(true);
            } else {
                v["kategorien"] = json!(t.kategorien);
            }
            v
        })
        .collect();
    json!({ "format": 1, "sprache": u.sprache, "texte": texte }).to_string()
}
