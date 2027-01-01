/* Attrappe: Website (erfundene Beispieldaten, Website von „Alex Beispiel“).
 * Bildet die Befehle nach, die oberflaeche/backend/app/seiten/website.js
 * im Kopfkommentar beschreibt (Formen wie src/website.rs). Der Entwurf liegt unter z.website, der zuletzt
 * veröffentlichte Stand unter z.website.veroeffentlicht.stand; die Liste der
 * Änderungen entsteht aus dem Vergleich beider. Zugriff, Hinweis im Fuß und
 * Favicon wirken sofort (wie beim Server) und stehen nicht im Stand; das Favicon prüft die
 * Attrappe wie der Server (quadratisches PNG ab 48 Pixeln) und zeigt ein erfundenes SVG-Zeichen.
 * Bilder aus veröffentlichten Texten (daten.medien, bild, bildId, medienId) gehen mit der
 * Veröffentlichung öffentlich; öffentlich ist danach, was stand.medien nennt. Ab Etappe 2c sind
 * Seiten Texte mit Ort „seite“ (06-textstatus.js, A.seiten): Die Saat legt sie in z.texte an,
 * gleich in der Website-Fassung (die Startseite „start“, die Blogseite „forschung“, frisch „blog“);
 * website_lesen nennt sie ohne Blöcke, der Stand nennt die Seiten und die Beiträge der
 * Website-Fassung. Ab Etappe 1 von docs/VEREINFACHUNG.md hält die Attrappe frühere Stände
 * (`frueher`; die Beispielwebsite ihre vorige als Nummer 11), und website_stand_wiederherstellen
 * veröffentlicht einen davon erneut: Die Texte folgen ihm, Gelöschtes sperrt (409 `geloescht`). */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  var THEMES = ["sentimental", "linie", "satz", "fluss", "atelier", "portfolio"];
  /* Theme-Metadaten wie src/website/themes.rs (website_lesen.themes): die sechs kuratierten Themes,
   * ein Aussehen je Theme. */
  function themeListe() {
    var namen = { sentimental: "Sentimental", linie: "Linie", satz: "Satz", fluss: "Fluss", atelier: "Atelier", portfolio: "Portfolio" };
    // Ab dem Baukasten: welche Teile des eigenen Designs ein Theme zulässt. Wie im Kern alle sechs
    // Themes alle sieben Teile; ein Ablauf kann einzelne sperren (window.__attrappeDesignOhne, je Theme
    // eine Liste), um die gesperrte Gruppe zu prüfen.
    var ohne = window.__attrappeDesignOhne || {};
    // `dunkel`: Das Theme hat eine dunkle Fassung (Sentimental), die Vorschau bietet „Hell“ und „Dunkel“.
    return THEMES.map(function (k) { return { kennung: k, name: namen[k], beschreibung: "th_" + k, design: DESIGN_TEILE.filter(function (x) { return (ohne[k] || []).indexOf(x) < 0; }), dunkel: k === "sentimental" }; });
  }
  /* Das eigene Design über dem Theme (website.design, website_design_setzen): immer vollständig, ohne
   * Angabe die Vorgaben. Unbekannte Werte lehnt der Kern mit dem Namen des Felds ab. */
  // Die Schriften aus dem Katalog des Kerns (oberflaeche-pruefen.mjs setzt ihn vor die Attrappe), wie
  // website::schriften: „mit Charakter“ (titel) nur für Überschriften.
  var SCHRIFTEN = [{ id: "source-serif-4", name: "Source Serif 4", art: "serif", ersatz: "serif" }].concat((window.__PUBLISHER_SCHRIFTEN__ || []).map(function (x) { return { id: x.id, name: x.name, art: x.art, ersatz: x.ersatz }; }));
  function schriftwerte(text) { return ["theme", "system"].concat(SCHRIFTEN.filter(function (x) { return !text || x.art !== "titel"; }).map(function (x) { return x.id; })); }
  var DESIGN = { kopfschrift: schriftwerte(false), textschrift: schriftwerte(true), ecken: ["theme", "eckig", "sanft", "rund"], knoepfe: ["theme", "gefuellt", "umrandet", "pille"],
    abstand: ["kompakt", "normal", "grosszuegig"], breite: ["schmal", "normal", "breit"], kopf: ["standard", "mitte", "gestapelt"] };
  var DESIGN_TEILE = Object.keys(DESIGN);
  var DESIGN_VORGABE = { kopfschrift: "theme", textschrift: "theme", ecken: "theme", knoepfe: "theme", abstand: "normal", breite: "normal", kopf: "standard" };
  function designVon(w) {
    var d = {}, roh = (w && w.design) || {};
    DESIGN_TEILE.forEach(function (k) { d[k] = DESIGN[k].indexOf(roh[k]) >= 0 ? roh[k] : DESIGN_VORGABE[k]; });
    return d;
  }
  // Auch für das Anlegen einer Website in der Werkstatt (00-kern.js, werkstatt_stand.themes).
  A.themeListe = themeListe;
  var SCHEMATA = ["papier", "kreide", "sand", "druck", "fjord", "nacht", "eigen"];
  var LAYOUTS = ["liste", "raster"];

  // ------------------------------------------------------------ Seiten (Texte mit Ort „seite“)
  function b(id, art, text, daten) { return { id: id, art: art, text: text || "", daten: daten || {} }; }
  function ue(id, text) { return b(id + "-titel", "ueberschrift", text, { ebene: 2 }); }
  function woerter(bl) { return bl.reduce(function (n, x) { return n + String(x.text || "").split(/\s+/).filter(Boolean).length; }, 0); }
  /** Eine Seite wie texte::seite_anlegen: gleich in der Website-Fassung (Revision 1). */
  function seite(id, titel, slug, beschreibung, erstellt, bloecke) {
    return { id: id, titel: titel, beschreibung: beschreibung, kategorien: [], bloecke: bloecke, revision: 1, erstellt: erstellt, geaendert: erstellt,
      veroeffentlicht: true, veroeffentlichtAm: erstellt, websiteRevision: 1, websiteOrt: "seite", ort: "seite", slug: slug, startseite: id === "start",
      versionen: [{ revision: 1, gespeichert: erstellt, woerter: woerter(bloecke), titel: titel, bloecke: A.klon(bloecke) }] };
  }

  /** Wie die Einrichtung des Servers (src/website.rs › vorlagen): Startseite, Blog, Über mich und Kontakt. */
  function ersteSeiten(z) {
    var l = [seite("start", "Startseite", "startseite", "", "2026-12-01T09:00:00", [b("b-s1", "aufmacher", "Hier entsteht eine neue Website.", { titel: "Willkommen", cta: "Zum Blog", link: "/blog" })]),
      seite("blog", "Blog", "blog", "", "2026-12-01T09:00:01", [b("b-b1", "textliste", "", { titel: "Neue Texte" })]),
      seite("ueber", "Über mich", "ueber-mich", "Wer hinter dieser Website steht.", "2026-12-01T09:00:02", [ue("b-u1", "Über mich")]),
      seite("kontakt", "Kontakt", "kontakt", "", "2026-12-01T09:00:03", [ue("b-k1", "Kontakt")])];
    l.forEach(function (t) { t.statusBereit = true; z.texte.push(t); });
    return l.map(function (t) { return t.titel; });
  }
  /** Wie website::standardseiten_offen: nie Seiten, auch keine im Papierkorb, und niemand hat geantwortet. */
  A.standardseitenOffen = function (z) {
    return !z.website.standardseiten && !(z.texte || []).some(function (t) { return t.ort === "seite"; }) && !(z.papierkorb || []).some(function (p) { return p.text && p.text.ort === "seite"; });
  };
  /** Wie website::standardseiten_anlegen: die gewählten Seiten (leer: „ohne Seiten beginnen“), die
   *  Rechtsseiten mit Platzhalter und nur als Entwurf (56-angaben.js › A.rechtsseite). */
  var ERSTE = { startseite: "start", blog: "blog", ueber: "ueber", kontakt: "kontakt" }, RECHT = ["impressum", "datenschutz", "nutzungsbedingungen"];
  A.befehl("website_standardseiten_anlegen", function (a, z) {
    if (!Array.isArray(a.seiten)) throw A.fehler("ungueltig", "Das Argument seiten fehlt.");
    if (a.seiten.some(function (x) { return !ERSTE[x] && RECHT.indexOf(x) < 0; })) throw A.fehler("ungueltig", "Unbekannte Seite.", { feld: "seiten" });
    if (a.seiten.length && z.texte.some(function (t) { return t.ort === "seite"; })) throw A.fehler("konflikt", "Die Website hat schon Seiten. Lege weitere unter Website › Seiten an.", { grund: "seiten" }, 409);
    z.website.standardseiten = true;
    var ids = a.seiten.map(function (x) { return ERSTE[x]; }), vorher = z.texte.length;
    if (!a.seiten.length) return { titel: [] };
    ersteSeiten(z);
    z.texte = z.texte.filter(function (t, i) { return i < vorher || ids.indexOf(t.id) >= 0; });
    z.website.blog = { seiteId: ids.indexOf("blog") >= 0 ? "blog" : null, layout: "liste" };
    var titel = z.texte.slice(vorher).map(function (t) { return t.titel; });
    return { titel: titel.concat(RECHT.filter(function (x) { return a.seiten.indexOf(x) >= 0; }).map(function (x) { return A.rechtsseite(z, x).titel; })) };
  });

  A.saat("website", function (z) {
    if (z.frisch) {
      // Noch nichts veröffentlicht. Ab 1.0.0 beginnt eine neue Einrichtung ohne Website und ohne Seiten
      // (z.ohneSeiten); die Seiten kommen auf Wunsch (website_standardseiten_anlegen).
      var mit = !z.ohneSeiten;
      if (mit) ersteSeiten(z);
      return { name: "", adresse: "", theme: "sentimental", farben: { schema: "papier", eigene: { hintergrund: "#f3f2f2", text: "#201e1d", akzent: "#0088b0" } },
        blog: { seiteId: mit ? "blog" : null, layout: "liste" }, zugriff: "oeffentlich", zugriffPasswort: false, publisherHinweis: true, favicon: null, veroeffentlicht: { zuletzt: null, nummer: 0, stand: null }, standardseiten: mit };
    }
    [
      seite("start", "Startseite", "startseite", "Stadtklimaforschung im Quartier: Messnetz, Veröffentlichungen und Lehre.", "2026-05-04T09:00:00", [
        b("b-s1", "aufmacher", "Ich untersuche, wie sich Innenstädte in heißen Nächten aufheizen, und übersetze Messdaten in Texte für Fachwelt, Verwaltung und Öffentlichkeit.", { titel: "Stadtklima messen, verstehen und verständlich machen", cta: "Zur Forschung", link: "/forschung" }),
        b("b-s2", "textliste", "", { titel: "Neue Texte" }),
        ue("b-s3", "Das Messnetz"), b("b-s3", "bild_text", "Vierzehn Stationen zeichnen seit 2025 Temperatur und Feuchte in Innenstadt und Umland auf. Die Daten stehen für Lehre und Verwaltung offen."),
        b("b-s4", "aufruf", "Für Kooperationen, Vorträge und Datenanfragen erreichst du mich über das Kontaktformular.", { titel: "Zusammenarbeiten", cta: "Kontakt aufnehmen", link: "/kontakt" })
      ]),
      seite("forschung", "Forschung", "forschung", "Nächtliche Wärmeinseln, Grünflächen und das Messnetz im Quartier.", "2026-05-04T09:01:00", [
        ue("b-f1", "Nächtliche Wärmeinseln"), b("b-f1", "absatz", "In Strahlungsnächten bleibt die Innenstadt deutlich wärmer als das Umland. Meine Arbeit fragt, wo die Unterschiede am größten sind und was Grünflächen dagegen ausrichten."),
        ue("b-f2", "Schwerpunkte"), b("b-f2", "karten", "", { eintraege: [{ titel: "Messnetz", text: "Vierzehn Stationen in Innenstadt und Umland." }, { titel: "Stadtgrün", text: "Kühlwirkung von Parks und Höfen." }, { titel: "Hitzevorsorge", text: "Daten für Planung und Verwaltung." }] }),
        b("b-f3", "textliste", "", { titel: "Veröffentlichungen" })
      ]),
      seite("lehre", "Lehre", "lehre", "Seminare und Materialien zur Stadtökologie.", "2026-05-04T09:02:00", [
        ue("b-l1", "Seminar Stadtökologie"), b("b-l1", "absatz", "Im Wintersemester arbeiten wir mit echten Messdaten aus dem Netz im Quartier. Der Reader steht angemeldeten Teilnehmenden zur Verfügung."),
        ue("b-l2", "Ablauf"), b("b-l2", "schritte", "Messdaten auswählen\nAuswertung im Team\nErgebnisse vorstellen"),
        b("b-l3", "zitat", "Zum ersten Mal habe ich gesehen, wie sich meine eigene Straße nachts verhält.", { von: "Teilnehmerin, Sommersemester 2026" })
      ]),
      seite("ueber", "Über mich", "ueber-mich", "Alex Beispiel, Stadtklimaforschung.", "2026-05-04T09:03:00", [
        ue("b-u1", "Über mich"), b("b-u1", "bild_text", "Ich forsche seit 2019 zum Stadtklima. Mich interessiert, wie Messung, Planung und Öffentlichkeit zusammenkommen.", { bildseite: "rechts" })
      ]),
      seite("kontakt", "Kontakt", "kontakt", "Kontakt für Kooperationen, Vorträge und Datenanfragen.", "2026-05-04T09:04:00", [
        ue("b-k1", "Kontakt"), b("b-k1", "absatz", "Schreib mir. Ich antworte in der Regel innerhalb von zwei Werktagen.", { kontakt: true })
      ]),
      seite("impressum", "Impressum", "impressum", "", "2026-05-04T09:05:00", [
        ue("b-i1", "Impressum"), b("b-i1", "absatz", "Angaben gemäß § 5 DDG: Alex Beispiel, Musterstraße 1, 00000 Beispielstadt. Kontakt: kontakt@example.org")
      ])
    ].forEach(function (t) { z.texte.push(t); });
    var w = {
      name: "Alex Beispiel", adresse: "beispiel.example.org", theme: "sentimental",
      farben: { schema: "papier", eigene: { hintergrund: "#f3f2f2", text: "#201e1d", akzent: "#0088b0" } },
      blog: { seiteId: "forschung", layout: "liste" }, zugriff: "oeffentlich"
    };
    w.veroeffentlicht = { zuletzt: "2026-10-28T18:40:00", nummer: 12, stand: null };
    w.zugriffPasswort = false;
    w.publisherHinweis = true; w.favicon = null;
    // Drei Beispieltexte (aus 05-texte.js) stehen schon auf der Website. Der
    // Zustand mit den Texten existiert bereits, wenn diese Saat läuft.
    var am = { "t-stadtklima": "2026-10-28T18:40:00", "t-seminar": "2026-10-28T18:40:00", "t-newsletter": "2026-10-30T10:00:00" };
    (z.texte || []).forEach(function (t) { if (am[t.id]) { t.veroeffentlicht = true; t.veroeffentlichtAm = am[t.id]; } });
    return w;
  });

  function klon(x) { return JSON.parse(JSON.stringify(x)); }
  /** Medien, auf die Blöcke eines Texts verweisen (alle Schlüssel, die der Server liest). */
  function bildVerweise(t) {
    var ids = [];
    (t.bloecke || []).forEach(function (x) {
      var d = x.daten || {};
      ["medien", "bildId", "medienId", "bild"].forEach(function (k) { if (typeof d[k] === "string" && d[k] && ids.indexOf(d[k]) < 0) ids.push(d[k]); });
    });
    return ids;
  }
  function bildDatei(z, id) {
    var d = ((z.medien || {}).dateien || []).find(function (x) { return x.id === id; });
    return d && !d.papierkorb && /^image\//.test(d.typ) && !/svg/.test(d.typ) ? d : null;
  }
  /** Die Website-Fassung: Seiten und Beiträge der vorgemerkten Revisionen (wie
   *  website::inhalte_laden), dazu die Bilder ihrer Blöcke. */
  function stand(z) {
    var w = z.website;
    var texte = {}, seiten = [], medien = [];
    (z.texte || []).filter(function (t) { return t.veroeffentlicht; }).forEach(function (t) {
      var rev = t.websiteRevision != null ? t.websiteRevision : t.revision;
      if (t.websiteOrt === "seite") seiten.push({ id: t.id, titel: t.titel, slug: t.startseite ? "/" : "/" + t.slug, beschreibung: t.beschreibung || "", startseite: !!t.startseite, revision: rev, erstellt: t.erstellt });
      else texte[t.id] = { titel: t.titel, revision: rev };
      bildVerweise(t).forEach(function (id) { if (bildDatei(z, id) && medien.indexOf(id) < 0) medien.push(id); });
    });
    seiten.sort(function (x, y) { return (y.startseite ? 1 : 0) - (x.startseite ? 1 : 0) || (x.erstellt < y.erstellt ? -1 : 1); });
    seiten.forEach(function (x) { delete x.erstellt; });
    return { name: w.name, adresse: w.adresse, seiten: seiten, theme: w.theme, farben: klon(w.farben), design: designVon(w), blog: klon(w.blog), texte: texte, medien: medien };
  }
  /* Beim ersten Lesen gilt der Ausgangsstand als veröffentlicht. */
  function vorbereiten(z) {
    var w = z.website;
    // Beim ersten Lesen gilt der Beispielstand als veröffentlicht; eine frische Website hat noch keinen.
    if (!w.veroeffentlicht.stand && w.veroeffentlicht.nummer !== 0) w.veroeffentlicht.stand = stand(z);
    if (!w.veroeffentlicht.stand) return w;
    if (Array.isArray(w.veroeffentlicht.stand.texte)) w.veroeffentlicht.stand = stand(z);
    return w;
  }
  // Eine Teständerung (A.testAendern) gehört nie zum veröffentlichten Beispielstand.
  A.vorAenderung.push(function (z) { if (z.website) vorbereiten(z); });
  function leererStand() { return { name: "", adresse: "", seiten: [], theme: "", farben: {}, blog: {}, texte: {} }; }
  function aenderungen(z) {
    var w = vorbereiten(z), alt = w.veroeffentlicht.stand || leererStand(), neu = stand(z), aus = [];
    var altSeiten = {}; alt.seiten.forEach(function (x) { altSeiten[x.id] = x; });
    neu.seiten.forEach(function (x) {
      if (!altSeiten[x.id]) aus.push({ art: "seite_neu", seiteId: x.id, titel: x.titel });
      else if (JSON.stringify(altSeiten[x.id]) !== JSON.stringify(x)) aus.push({ art: "seite", seiteId: x.id, titel: x.titel });
    });
    alt.seiten.forEach(function (x) { if (!neu.seiten.some(function (y) { return y.id === x.id; })) aus.push({ art: "seite_geloescht", seiteId: x.id, titel: x.titel }); });
    var tx = [];
    Object.keys(neu.texte).forEach(function (id) {
      if (!alt.texte[id]) tx.push({ textId: id, titel: neu.texte[id].titel, aenderung: "neu" });
      else if (alt.texte[id].revision !== neu.texte[id].revision) tx.push({ textId: id, titel: neu.texte[id].titel, aenderung: "revision" });
    });
    Object.keys(alt.texte).forEach(function (id) { if (!neu.texte[id]) tx.push({ textId: id, titel: alt.texte[id].titel, aenderung: "zurueckgenommen" }); });
    if (tx.length) aus.push({ art: "texte", texte: tx });
    if (alt.name !== neu.name || alt.adresse !== neu.adresse) aus.push({ art: "einstellungen", felder: ["name"] });
    if (alt.blog.layout && JSON.stringify(alt.blog) !== JSON.stringify(neu.blog)) aus.push({ art: "blog" });
    if (alt.theme && alt.theme !== neu.theme) aus.push({ art: "theme", titel: neu.theme });
    if (alt.farben.schema && JSON.stringify(alt.farben) !== JSON.stringify(neu.farben)) aus.push({ art: "farben", titel: neu.farben.schema });
    if (alt.farben.schema && JSON.stringify(designVon(alt)) !== JSON.stringify(neu.design)) aus.push({ art: "design" });
    return aus;
  }
  /** Die Seiten des Entwurfs in der Form der Oberfläche (ohne Blöcke; die Navigation ergänzt 55-aufbau.js). */
  function seitenUi(z) { return A.seiten(z).map(function (x) { var k = klon(x); delete k.bloecke; return k; }); }
  function oeffentlich(z, w) {
    return { name: w.name, adresse: w.adresse, theme: w.theme, farben: w.farben, design: designVon(w), seiten: seitenUi(z), blog: w.blog };
  }

  /* Was sofort wirkt, in beiden Fassungen gleich (wie beim Server). */
  function sofort(w) {
    return { zugriff: w.zugriff === "passwort" ? "passwort" : "oeffentlich", zugriffPasswort: !!w.zugriffPasswort, zugriffName: w.zugriffName || "gast",
      publisherHinweis: w.publisherHinweis !== false, wartung: !!w.wartung, wartungText: w.wartungText || "", favicon: faviconZustand(w) };
  }
  function nummer(w) { return w.veroeffentlicht.nummer || null; }
  A.befehl("website_lesen", function (a, z) {
    var w = vorbereiten(z);
    if (a.fassung === "veroeffentlicht") {
      var st = w.veroeffentlicht.stand || leererStand();
      return Object.assign({ name: st.name, adresse: st.adresse, theme: st.theme, farben: st.farben, design: designVon(st), seiten: st.seiten, blog: st.blog, texte: Object.keys(st.texte || {}), veroeffentlicht: w.veroeffentlicht.zuletzt, nummer: nummer(w), themes: themeListe(), schriften: klon(SCHRIFTEN), vorschau: "/_entwurf", vorschauWebsite: "" }, sofort(w));
    }
    return Object.assign(oeffentlich(z, w), { standardseitenOffen: A.standardseitenOffen(z), veroeffentlicht: w.veroeffentlicht.zuletzt, nummer: nummer(w), themes: themeListe(), schriften: klon(SCHRIFTEN), vorschau: "/_entwurf", vorschauWebsite: "" }, sofort(w));
  });
  A.befehl("website_theme_setzen", function (a, z) {
    var w = vorbereiten(z);
    if (THEMES.indexOf(a.theme) < 0) throw A.fehler("ungueltig", "Unbekanntes Theme.");
    w.theme = a.theme;
    return { theme: w.theme };
  });
  A.befehl("website_farben_setzen", function (a, z) {
    var w = vorbereiten(z);
    if (SCHEMATA.indexOf(a.schema) < 0) throw A.fehler("ungueltig", "Unbekanntes Farbschema.");
    w.farben.schema = a.schema;
    if (a.eigene) ["hintergrund", "text", "akzent"].forEach(function (k) { if (/^#[0-9a-f]{6}$/i.test(a.eigene[k] || "")) w.farben.eigene[k] = a.eigene[k]; });
    return klon(w.farben);
  });
  A.befehl("website_design_setzen", function (a, z) {
    var w = vorbereiten(z), teil = a.design;
    if (!teil || typeof teil !== "object" || Array.isArray(teil)) throw A.fehler("ungueltig", "Das Design fehlt.", { feld: "design" });
    var neu = designVon(w);
    Object.keys(teil).forEach(function (k) {
      if (!DESIGN[k]) throw A.fehler("ungueltig", "Unbekannter Teil des Designs: " + k + ".", { feld: k });
      if (DESIGN[k].indexOf(teil[k]) < 0) throw A.fehler("ungueltig", "Unbekannter Wert für " + k + ".", { feld: k });
      neu[k] = teil[k];
    });
    w.design = neu;
    return klon(neu);
  });
  A.befehl("website_blog_setzen", function (a, z) {
    var w = vorbereiten(z);
    if (a.seiteId != null && !A.seiten(z).some(function (x) { return x.id === a.seiteId; })) throw A.fehler("nicht_gefunden", "Diese Seite gibt es nicht (mehr).");
    if (a.layout != null && LAYOUTS.indexOf(a.layout) < 0) throw A.fehler("ungueltig", "Unbekanntes Layout.");
    if (a.seiteId !== undefined) w.blog.seiteId = a.seiteId;
    if (a.layout != null) w.blog.layout = a.layout;
    return klon(w.blog);
  });
  /* Die erzeugte statische Website wie `statik::lage` (ab 1.0.0). Ein Test setzt `w.bauFehler`, um
   * einen gescheiterten Bau zu zeigen; die nächste Veröffentlichung baut neu und gelingt. */
  function ausgabe(w, o, z) {
    var n = nummer(w);
    if (!n) return { ordner: null, veraltet: false, fehler: null, warnungen: [], nichtHochladbar: null };
    var f = w.bauFehler || null;
    return { ordner: n + "-a1b2c3d4", veraltet: !!f, fehler: f, warnungen: [],
      nichtHochladbar: o.zugriff === "passwort" ? "Die ganze Website hat ein Passwort. Übertragen lässt sie sich erst, wenn der Webspace eingerichtet ist; bis dahin sperrt .htaccess jeden Zugriff."
        : A.ohneHttps ? A.ohneHttps(z) : null };
  }
  function stand2(z) {
    var w = vorbereiten(z), o = sofort(w);
    return { zuletzt: w.veroeffentlicht.zuletzt, nummer: nummer(w), zugriff: o.zugriff, zugriffPasswort: o.zugriffPasswort, zugriffName: o.zugriffName, wartung: o.wartung, aenderungen: aenderungen(z), ausgabe: ausgabe(w, o, z),
      frueher: frueher(w).map(function (x) { return { nummer: x.nummer, erstellt: x.erstellt }; }) };
  }
  /** Die früheren Stände, neueste zuerst; die Beispielwebsite beginnt mit ihrer vorigen (Nummer 11). */
  function frueher(w) {
    if (!w.frueher) w.frueher = w.veroeffentlicht.stand && nummer(w) > 1 ? [{ nummer: nummer(w) - 1, erstellt: "2026-10-21T09:15:00", stand: klon(w.veroeffentlicht.stand) }] : [];
    return w.frueher;
  }
  function ablegen(w) { frueher(w); if (nummer(w)) w.frueher.unshift({ nummer: nummer(w), erstellt: w.veroeffentlicht.zuletzt, stand: w.veroeffentlicht.stand, aufbau: w.veroeffentlicht.aufbau }); }
  A.befehl("website_stand_wiederherstellen", function (a, z) {
    var w = vorbereiten(z), alt = frueher(w).find(function (x) { return x.nummer === a.nummer; });
    if (a.nummer === nummer(w)) throw A.fehler("konflikt", "Diese Veröffentlichung ist die aktuelle.");
    if (!alt) throw A.fehler("nicht_gefunden", "Diese Veröffentlichung gibt es nicht mehr.");
    var da = function (id) { return (z.texte || []).some(function (t) { return t.id === id; }); };
    var weg = (alt.stand.seiten || []).filter(function (s) { return !da(s.id); }).map(function (s) { return s.titel; })
      .concat(Object.keys(alt.stand.texte || {}).filter(function (id) { return !(z.texte || []).some(function (t) { return t.id === id; }); }).map(function (id) { return alt.stand.texte[id].titel; }));
    if (weg.length) throw A.fehler("konflikt", "Diese Veröffentlichung enthält, was du inzwischen gelöscht hast: " + weg.map(function (x) { return "„" + x + "“"; }).join(", ") + ". Gelöscht bleibt gelöscht: Wähle eine neuere Veröffentlichung oder stelle es zuerst wieder her.", { grund: "geloescht" });
    ablegen(w);
    w.veroeffentlicht = { zuletzt: A.jetzt(), nummer: nummer(w) + 1, stand: klon(alt.stand), aufbau: alt.aufbau ? klon(alt.aufbau) : undefined };
    (z.texte || []).forEach(function (t) {
      var x = alt.stand.texte[t.id], s = (alt.stand.seiten || []).find(function (y) { return y.id === t.id; });
      t.veroeffentlicht = !!(x || s); t.websiteRevision = x ? x.revision : s ? s.revision : null; t.websiteOrt = s ? "seite" : x ? "beitrag" : null;
    });
    delete w.bauFehler;
    return Object.assign(stand2(z), { wiederhergestellt: alt.nummer, warnungen: [] });
  });
  A.befehl("website_veroeffentlichung", function (a, z) { return stand2(z); });
  A.befehl("website_veroeffentlichen", function (a, z) {
    var w = vorbereiten(z);
    if (!z.texte.some(function (t) { return t.ort === "seite" && t.startseite; })) throw A.fehler("keine_startseite", "Die Website hat noch keine Startseite. Lege unter Website › Seiten eine an, oder mache dort eine Seite zur Startseite.", null, 409);
    delete w.bauFehler;
    ablegen(w);
    w.veroeffentlicht = { zuletzt: A.jetzt(), nummer: (w.veroeffentlicht.nummer || 0) + 1, stand: stand(z) };
    return Object.assign(stand2(z), { bericht: { seiten: w.veroeffentlicht.stand.seiten.length, texte: Object.keys(w.veroeffentlicht.stand.texte).length, medien: w.veroeffentlicht.stand.medien.length, warnungen: [] } });
  });
  /* Wie werkstatt_website_herunterladen (src/statik/paket.rs): das Paket der neuesten Veröffentlichung
   * über den Dialog des Systems (ws.dialog; er „wählt“ ws.dialogWahl.speichern, ohne Angabe bricht der
   * Betreiber ab; ws.dialogWahl.dateien zählt die Dateien). Mit Passwort für die ganze Website 409. Was
   * wohin ging, merkt sich die Attrappe in ws.gespeichert ({paket, pfad}). */
  A.werkstattBefehl("werkstatt_website_herunterladen", function (a, ws) {
    if (!ws.dialog) throw A.fehler("nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Lade das Paket über den Link herunter.");
    var w = vorbereiten(A.zustand());
    if (!nummer(w)) throw A.fehler("konflikt", "Es gibt noch keine Veröffentlichung. Veröffentliche zuerst; das Paket zeigt die letzte.");
    if (w.zugriff === "passwort") throw A.fehler("konflikt", "Die ganze Website hat ein Passwort. Das verlangt der Webserver, und ein Paket kann es nicht mitbringen.", { grund: "passwort" });
    var wahl = ws.dialogWahl || {}, ziel = wahl.speichern || null;
    if (!ziel) return { gespeichert: null };
    ws.gespeichert = { paket: true, pfad: ziel };
    return { gespeichert: ziel, dateien: wahl.dateien || 42, zuGross: [] };
  });
  A.befehl("website_zugriff_setzen", function (a, z) {
    var w = vorbereiten(z);
    if (["oeffentlich", "passwort"].indexOf(a.zugriff) < 0) throw A.fehler("ungueltig", "Unbekannter Zugriff.");
    if (a.zugriff === "passwort" && z.webspace && z.webspace.cloudflare) throw A.fehler("konflikt", "Cloudflare Pages kann kein Passwort für die ganze Website verlangen: Sie stünde offen im Netz. Nimm einen Webspace mit SFTP. Einzelne Beiträge und Seiten kannst du auch hier mit einem Passwort verschlüsseln.", { grund: "passwort" }, 409);
    // Wie der Server ab 1.0.0 (E13): 12 Zeichen bis 72 Bytes (bcrypt), Anmeldename für .htpasswd.
    var name = null;
    if (a.name != null) {
      name = String(a.name).trim();
      if (!/^[A-Za-z0-9._-]{1,64}$/.test(name)) throw A.fehler("ungueltig", "Der Anmeldename braucht 1 bis 64 Zeichen: Buchstaben ohne Umlaute, Ziffern, Punkt, Unterstrich oder Bindestrich.", { feld: "name" });
    }
    if (a.passwort) {
      var pw = String(a.passwort);
      if (Array.from(pw).length < 12 || !pw.trim()) throw A.fehler("ungueltig", "Das Passwort braucht mindestens 12 Zeichen.", { feld: "passwort" });
      if (new TextEncoder().encode(pw).length > 72) throw A.fehler("ungueltig", "Das Passwort für die ganze Website darf höchstens 72 Bytes lang sein (mit Umlauten und Sonderzeichen sind das weniger Zeichen).", { feld: "passwort" });
    }
    if (a.zugriff === "passwort" && !a.passwort && !w.zugriffPasswort) throw A.fehler("ungueltig", "Für den Passwortschutz der ganzen Website fehlt noch ein Passwort.", { feld: "passwort" });
    if (a.passwort) w.zugriffPasswort = true;
    if (name) w.zugriffName = name;
    w.zugriff = a.zugriff;
    return stand2(z);
  });
  A.befehl("website_optionen_setzen", function (a, z) {
    var w = vorbereiten(z);
    if (a.publisherHinweis != null) { if (typeof a.publisherHinweis !== "boolean") throw A.fehler("ungueltig", "Das Argument publisherHinweis hat nicht die erwartete Form."); w.publisherHinweis = a.publisherHinweis; }
    if (a.wartung != null) { if (typeof a.wartung !== "boolean") throw A.fehler("ungueltig", "Das Argument wartung hat nicht die erwartete Form."); w.wartung = a.wartung; }
    if (a.wartungText != null) {
      if (Array.from(String(a.wartungText)).length > 500) throw A.fehler("ungueltig", "Der Hinweis ist zu lang (höchstens 500 Zeichen).", { feld: "wartungText" });
      w.wartungText = String(a.wartungText).trim();
    }
    return { publisherHinweis: w.publisherHinweis !== false, wartung: !!w.wartung, wartungText: w.wartungText || "" };
  });

  // ------------------------------------------------------------ Favicon
  // Wie der Server (src/website/favicon.rs): nur eine quadratische PNG-Datei ab 48 Pixeln, erkannt
  // am Kopf (Signatur und IHDR), nicht am Namen. Sie ginge, wie sie ist, auf die Website; die
  // Vorschau zeigt hier statt der Datei ein erfundenes SVG-Zeichen mit dem Anfangsbuchstaben.
  function zeichen(w) {
    var buchstabe = (String(w.name || "P").trim()[0] || "P").toUpperCase().replace(/[<>&"']/g, "P");
    var svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="27" fill="#1f4f7a"/>' +
      '<text x="32" y="43" text-anchor="middle" font-family="Georgia, serif" font-size="30" fill="#ffffff">' + buchstabe + "</text></svg>";
    return "data:image/svg+xml," + encodeURIComponent(svg);
  }
  function faviconZustand(w) {
    var f = w.favicon;
    if (!f) return { gesetzt: false, stand: null, seite: null, adresse: null };
    return { gesetzt: true, stand: f.stand, seite: f.seite, adresse: zeichen(w) };
  }
  function neuerStand() { return Math.random().toString(16).slice(2, 14); }
  var SIGNATUR = [137, 80, 78, 71, 13, 10, 26, 10];
  A.routen["/api/website/favicon"] = function (felder, z) {
    var d = felder.bild;
    if (!d) throw A.fehler("ungueltig", "Es wurde kein Bild übertragen (Feld „bild“).");
    if (d.size > 15 * 1024 * 1024) throw A.fehler("zu_gross", "Das Bild ist zu groß (höchstens 15 MB).");
    return d.slice(0, 24).arrayBuffer().then(function (kopf) {
      var b = new Uint8Array(kopf);
      var png = b.length === 24 && SIGNATUR.every(function (x, i) { return b[i] === x; }) && String.fromCharCode(b[12], b[13], b[14], b[15]) === "IHDR";
      if (!png) throw A.fehler("ungueltig", "Das Favicon muss eine PNG-Datei sein. Speichere dein Bild als PNG, quadratisch und am besten 512 × 512 Pixel groß, und lade es neu hoch.");
      var v = new DataView(kopf), breite = v.getUint32(16), hoehe = v.getUint32(20);
      if (breite !== hoehe) throw A.fehler("ungueltig", "Das Favicon muss quadratisch sein; dieses Bild ist " + breite + " × " + hoehe + " Pixel groß. Schneide es quadratisch zu, am besten auf 512 × 512 Pixel, und lade es neu hoch.");
      if (breite < 48) throw A.fehler("ungueltig", "Das Favicon ist zu klein (" + breite + " × " + breite + " Pixel). Es braucht mindestens 48 × 48 Pixel, am besten 512 × 512.");
      var w = vorbereiten(z);
      w.favicon = { stand: neuerStand(), seite: breite };
      return faviconZustand(w);
    });
  };
  A.befehl("website_favicon_entfernen", function (a, z) {
    var w = vorbereiten(z);
    w.favicon = null;
    return faviconZustand(w);
  });
})();
