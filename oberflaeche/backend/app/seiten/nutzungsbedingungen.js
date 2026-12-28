/* Publisher · Nutzungsbedingungen und Datenschutzhinweise (docs/OBERFLAECHE.md › Nutzungsbedingungen).
 *
 * Zwei Seiten gleicher Bauart: /admin/nutzungsbedingungen und /admin/datenschutzhinweise, unter
 * Einstellungen › Über Publisher und in der Suche (Strg+K). Jede zeichnet nur, was ihr Text vorgibt
 * (`P.nutzungsbedingungenText` aus app/nutzungsbedingungen_text.js, `P.datenschutzhinweiseText` aus
 * app/datenschutzhinweise_text.js): Fassung und Stand, den Entwurfshinweis, ein Inhaltsverzeichnis mit
 * Sprungmarken und die Abschnitte als Überschrift, Absätze und Listen in einer lesbaren Spalte. Sie ruft
 * keinen Befehl auf und speichert nichts. Die Einrichtung (seiten/werkstatt.js) zeigt denselben Text in
 * einem Fenster (`P.rechtstexte.text`).
 *
 * Sprungmarken: Jede Überschrift trägt die `id` ihres Abschnitts; `/admin/nutzungsbedingungen#<id>`
 * rollt beim Öffnen dorthin und setzt den Fokus auf die Überschrift.
 * Das Inhaltsverzeichnis springt ohne Neuladen und hält die Marke in der Adresse fest.
 *
 * Die Texte liegen nur auf Deutsch vor (`lang="de"`); die Bedienelemente sind viersprachig, in en/fr/es
 * steht über dem Text ein Satz dazu. „Drucken“ ruft den Druckdialog des Browsers; gedruckt wird nur der
 * Text (Druckstil unten).
 *
 * Kennungen (`data-k`): Die Nutzungsbedingungen tragen `nb-…`, die Datenschutzhinweise `dh-…`; die
 * Klassen (`nb-…`) teilen sich beide. */
(function () {
  "use strict";
  var h = P.h, t = P.t;

  P.texte("nb", {
    de: { titel: "Nutzungsbedingungen", stand: "Stand {d}", inhalt: "Inhalt", drucken: "Drucken", leer: "Die Nutzungsbedingungen sind auf dieser Installation noch nicht hinterlegt.",
      hinweis: "Entwurf", nurDeutsch: "Die Nutzungsbedingungen liegen nur auf Deutsch vor." },
    en: { titel: "Terms of use", stand: "As of {d}", inhalt: "Contents", drucken: "Print", leer: "The terms of use have not been provided on this installation yet.",
      hinweis: "Draft", nurDeutsch: "The terms of use exist in German only. The German text below applies." },
    fr: { titel: "Conditions d’utilisation", stand: "Version du {d}", inhalt: "Sommaire", drucken: "Imprimer", leer: "Les conditions d’utilisation ne sont pas encore disponibles sur cette installation.",
      hinweis: "Projet", nurDeutsch: "Les conditions d’utilisation n’existent qu’en allemand. Le texte allemand ci-dessous fait foi." },
    es: { titel: "Condiciones de uso", stand: "Versión del {d}", inhalt: "Contenido", drucken: "Imprimir", leer: "Las condiciones de uso todavía no están disponibles en esta instalación.",
      hinweis: "Borrador", nurDeutsch: "Las condiciones de uso solo existen en alemán. Se aplica el texto en alemán que sigue." }
  });
  P.texte("dh", {
    de: { titel: "Datenschutzhinweise", leer: "Die Datenschutzhinweise sind auf dieser Installation noch nicht hinterlegt.",
      nurDeutsch: "Die Datenschutzhinweise liegen nur auf Deutsch vor." },
    en: { titel: "Privacy notice", leer: "The privacy notice has not been provided on this installation yet.",
      nurDeutsch: "The privacy notice exists in German only. The German text below applies." },
    fr: { titel: "Informations sur la confidentialité", leer: "Les informations sur la confidentialité ne sont pas encore disponibles sur cette installation.",
      nurDeutsch: "Les informations sur la confidentialité n’existent qu’en allemand. Le texte allemand ci-dessous fait foi." },
    es: { titel: "Aviso de privacidad", leer: "El aviso de privacidad todavía no está disponible en esta instalación.",
      nurDeutsch: "El aviso de privacidad solo existe en alemán. Se aplica el texto en alemán que sigue." }
  });

  /* Die beiden Texte: Seite, Rollbereich, Präfix der Kennungen, ihre Texte der Oberfläche und die Quelle. */
  var ARTEN = {
    nutzungsbedingungen: { seite: "nutzungsbedingungen", scroll: "nutzung", k: "nb", titel: "nb.titel", leer: "nb.leer", nurDeutsch: "nb.nurDeutsch", quelle: function () { return P.nutzungsbedingungenText; } },
    datenschutzhinweise: { seite: "datenschutzhinweise", scroll: "datenschutz", k: "dh", titel: "dh.titel", leer: "dh.leer", nurDeutsch: "dh.nurDeutsch", quelle: function () { return P.datenschutzhinweiseText; } }
  };

  function text(a) { var x = a.quelle(); return x && Array.isArray(x.abschnitte) ? x : null; }
  function abschnitte(a) { var x = text(a); return x ? x.abschnitte.filter(function (s) { return s && s.id && s.titel; }) : []; }
  /** Ein ISO-Datum (JJJJ-MM-TT) als Datum der Sprache, ohne Zeitzonenversatz. */
  function datum(iso) {
    var m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(String(iso || ""));
    if (!m) return String(iso || "");
    return P.zeit(new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3])), "datum");
  }
  /** Ein Stück Inhalt: ein Absatz (Zeichenkette) oder eine Liste ({liste: [Punkt]}); nur Text. */
  function stueck(x) {
    if (x && typeof x === "object" && Array.isArray(x.liste)) return h("ul", { class: "nb-liste" }, x.liste.map(function (p) { return h("li", null, String(p)); }));
    return x == null || x === "" ? null : h("p", null, String(x));
  }
  /** Ein Abschnitt. Auf der Seite trägt die Überschrift (h2) die `id` des Abschnitts als Sprungmarke;
   * im Fenster der Einrichtung (`imFenster`) ist sie ein h3 ohne `id`. */
  function abschnitt(a, s, imFenster) {
    return h("section", { class: "nb-abschnitt", "data-k": a.k + "-ab-" + s.id, "aria-labelledby": imFenster ? null : s.id },
      imFenster ? h("h3", { "data-k": a.k + "-t-" + s.id }, s.titel) : h("h2", { id: s.id, tabindex: "-1", "data-k": a.k + "-t-" + s.id }, s.titel),
      (s.inhalt || []).map(stueck));
  }
  /** Kopf des Texts: Fassung, Stand, Entwurfshinweis und, außer auf Deutsch, der Satz zur Sprache. */
  function kopf(a, x) {
    return [
      h("p", { class: "nb-meta", "data-k": a.k + "-meta" }, h("b", { "data-k": a.k + "-fassung" }, x.fassung), " · ", h("span", { "data-k": a.k + "-stand" }, t("nb.stand", { d: datum(x.stand) }))),
      x.hinweis ? B.hinweis({ icon: "warning", art: "warnung", role: "note", titel: t("nb.hinweis"), text: h("span", { lang: "de" }, x.hinweis), k: a.k + "-hinweis" }) : null,
      P.sprache() !== "de" ? B.hinweis({ icon: "translate", role: "note", text: t(a.nurDeutsch), k: a.k + "-nur-deutsch" }) : null
    ];
  }

  function seite(a) {
    // marke: die Sprungmarke aus der Adresse, zu der die Seite nach dem nächsten Zeichnen rollt.
    var Z = { marke: null };
    function markeAusAdresse() {
      var roh = (location.hash || "").replace(/^#/, ""), id = roh;
      try { id = decodeURIComponent(roh); } catch (e) { id = roh; }
      return abschnitte(a).some(function (s) { return s.id === id; }) ? id : null;
    }
    /** Rollt zur Überschrift des Abschnitts und setzt den Fokus dorthin (für Tastatur und Vorlesen). */
    function springen(id) {
      var el = document.querySelector(".nb-seite " + P.auswahl("data-k", a.k + "-t-" + id));
      if (!el) return false;
      el.scrollIntoView({ block: "start" });
      el.focus({ preventScroll: true });
      return true;
    }
    function tocKlick(id) {
      return function (e) {
        if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
        e.preventDefault();
        if (history.replaceState) history.replaceState(history.state, "", location.pathname + location.search + "#" + encodeURIComponent(id));
        springen(id);
      };
    }
    function inhaltsverzeichnis(l) {
      return h("nav", { class: "nb-inhaltsverzeichnis", "aria-labelledby": a.k + "-inhalt-titel", "data-k": a.k + "-inhaltsverzeichnis" },
        h("h2", { class: "nb-inhalt-titel", id: a.k + "-inhalt-titel" }, t("nb.inhalt")),
        h("ol", null, l.map(function (s) {
          return h("li", null, h("a", { href: "#" + encodeURIComponent(s.id), "data-k": a.k + "-zu-" + s.id, onClick: tocKlick(s.id) }, s.titel));
        })));
    }
    function nachZeichnen() {
      if (!Z.marke) return;
      var id = Z.marke;
      // Erst wenn die Überschrift steht (das erste Zeichnen kann vor dem Rahmen liegen).
      P.danach(function () { if (Z.marke === id && springen(id)) Z.marke = null; });
    }
    P.seite(a.seite, {
      betreten: function () { Z.marke = markeAusAdresse(); },
      wechsel: function () { Z.marke = markeAusAdresse(); },
      bau: function () {
        var x = text(a), l = abschnitte(a);
        nachZeichnen();
        return B.seite({
          titel: t(a.titel), icon: "scroll", scroll: a.scroll, attr: { class: "nb-seite" },
          aktionen: x ? [{ icon: "printer", text: t("nb.drucken"), k: a.k + "-drucken", onClick: function () { Verbindung.drucken().catch(function () {}); } }] : null,
          status: x ? { links: [x.fassung, t("nb.stand", { d: datum(x.stand) })] } : null,
          inhaltAttr: { class: "nb-inhalt" },
          inhalt: !x ? B.leer({ k: a.k + "-leer", icon: "scroll", text: t(a.leer) })
            : h("article", { class: "nb-spalte", "data-k": a.k + "-text" },
              kopf(a, x),
              inhaltsverzeichnis(l),
              h("div", { class: "nb-text", lang: "de" }, l.map(function (s) { return abschnitt(a, s); })))
        });
      }
    });
  }
  seite(ARTEN.nutzungsbedingungen);
  seite(ARTEN.datenschutzhinweise);

  /** Für das Fenster der Einrichtung (seiten/werkstatt.js): Titel und Inhalt eines Texts
   * („nutzungsbedingungen“ oder „datenschutzhinweise“), ohne Inhaltsverzeichnis; fehlt der Text, der
   * Leerzustand. */
  P.rechtstexte = {
    titel: function (art) { return t(ARTEN[art].titel); },
    inhalt: function (art) {
      var a = ARTEN[art], x = text(a);
      if (!x) return B.leer({ k: a.k + "-leer", icon: "scroll", text: t(a.leer) });
      return h("article", { class: "nb-spalte nb-im-fenster", "data-k": a.k + "-text" },
        kopf(a, x),
        h("div", { class: "nb-text", lang: "de" }, abschnitte(a).map(function (s) { return abschnitt(a, s, true); })));
    }
  };

  P.stil("nutzungsbedingungen", [
    ".nb-inhalt { display:block; }",
    ".nb-spalte { max-width:760px; display:flex; flex-direction:column; gap:16px; font-size:16px; line-height:1.65; color:var(--pub-text); overflow-wrap:break-word; }",
    ".nb-meta { margin:0; color:var(--pub-text-muted); font-size:var(--pub-text-sm, 14px); }",
    ".nb-meta b { color:var(--pub-text); font-weight:var(--pub-weight-semibold, 600); }",
    ".nb-inhaltsverzeichnis { border:1px solid var(--pub-border); border-radius:var(--radius-md, 8px); padding:14px 18px; }",
    ".nb-inhalt-titel { margin:0 0 6px; font:inherit; font-weight:var(--pub-weight-semibold, 600); font-size:var(--pub-text-sm, 14px); color:var(--pub-text-muted); }",
    ".nb-inhaltsverzeichnis ol { list-style:none; margin:0; padding:0; columns:2; column-gap:28px; }",
    ".nb-inhaltsverzeichnis li { break-inside:avoid; }",
    ".nb-inhaltsverzeichnis a { display:block; padding:4px 0; font-size:15px; line-height:1.45; color:var(--pub-accent); text-decoration:none; }",
    ".nb-inhaltsverzeichnis a:hover { text-decoration:underline; }",
    ".nb-text { display:flex; flex-direction:column; gap:28px; }",
    ".nb-abschnitt { display:flex; flex-direction:column; gap:10px; }",
    ".nb-abschnitt h2 { margin:0; font-family:inherit; font-size:19px; line-height:1.3; font-weight:var(--pub-weight-semibold, 600); scroll-margin-top:16px; }",
    ".nb-abschnitt h2:focus-visible { outline:2px solid var(--pub-accent); outline-offset:4px; border-radius:2px; }",
    ".nb-abschnitt p { margin:0; }",
    ".nb-abschnitt h3 { margin:0; font-family:inherit; font-size:16px; line-height:1.35; font-weight:var(--pub-weight-semibold, 600); }",
    ".nb-im-fenster { max-width:none; font-size:15px; line-height:1.6; gap:12px; }",
    ".nb-im-fenster .nb-text { gap:20px; }",
    ".nb-liste { margin:0; padding-left:1.4em; display:flex; flex-direction:column; gap:6px; }",
    "@media (max-width: 640px) { .nb-inhaltsverzeichnis ol { columns:1; } .nb-inhaltsverzeichnis a { padding:10px 0; min-height:44px; box-sizing:border-box; } .nb-spalte { font-size:15.5px; } }",
    // Druck: nur der Text, ohne Rahmen der Anwendung; alle Rollbereiche geben ihre Höhe frei.
    "@media print {",
    "  body:has(.nb-seite) .pb-nav, body:has(.nb-seite) .pb-krumen, body:has(.nb-seite) .pb-statusleiste, body:has(.nb-seite) .pb-toast, body:has(.nb-seite) .pb-toasts,",
    "  .nb-seite .pb-seitenaktionen, .nb-seite .pb-seite-mehr, .nb-seite .pb-primaer, .nb-seite .pb-werkzeugleiste { display:none !important; }",
    "  html:has(.nb-seite), body:has(.nb-seite), body:has(.nb-seite) * { overflow:visible !important; }",
    "  body:has(.nb-seite), body:has(.nb-seite) :is(#app, .pb-app, .pb-rahmen, .pb-haupt, .pb-inhalt, .pb-seite, .pb-seite-koerper, .pb-seiteninhalt) { display:block !important; position:static !important; height:auto !important; max-height:none !important; min-height:0 !important; width:auto !important; }",
    "  .nb-spalte { max-width:none; font-size:11pt; line-height:1.5; color:#000; }",
    "  .nb-inhaltsverzeichnis { border-color:#999; }",
    "  .nb-inhaltsverzeichnis a { color:#000; }",
    "  .nb-abschnitt h2 { break-after:avoid; }",
    "  .nb-abschnitt p, .nb-liste li { orphans:3; widows:3; }",
    "}"
  ].join("\n"));

  P.nutzungsbedingungen = { SEITE: ARTEN.nutzungsbedingungen.seite, adresse: function (marke) { return P.adresse(ARTEN.nutzungsbedingungen.seite) + (marke ? "#" + encodeURIComponent(marke) : ""); } };
})();
