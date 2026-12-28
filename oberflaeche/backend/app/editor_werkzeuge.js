/* Editor der Schreibwerkstatt: Texte der Gliederung und der Galerie „Einfügen“ (editor_abschnitte.js), die
 * Vorschau der Website auf der Arbeitsfläche und gemerkte Einstellungen des Editors in diesem Browser
 * (localStorage „publisher.editor.<name>“). */
(function () {
  "use strict";
  var h = P.h, t = P.t;
  P.texte("editor", {
    de: { gliederung: "Gliederung", bisEbene: "Überschriften bis", gliederungText: "Ein Klick führt zur Überschrift; im Drucklayout steht ihre Seite dabei.", gliederungLeer: "Wähle in der Werkzeugleiste unter „Formatvorlage“ eine Überschrift. Sie erscheint hier automatisch.", seitenansicht: "Ansicht", neu: "{n} neue Rückmeldungen" },
    en: { gliederung: "Outline", bisEbene: "Headings up to", gliederungText: "Click to go to a heading; print layout also shows its page.", gliederungLeer: "Choose a heading under “Style” in the toolbar. It appears here automatically.", seitenansicht: "View", neu: "{n} new responses" },
    fr: { gliederung: "Plan", bisEbene: "Titres jusqu’à", gliederungText: "Un clic mène au titre ; le mode Page indique aussi sa page.", gliederungLeer: "Choisis un titre sous « Style » dans la barre d’outils. Il apparaît ici automatiquement.", seitenansicht: "Affichage", neu: "{n} nouveaux retours" },
    es: { gliederung: "Índice", bisEbene: "Títulos hasta", gliederungText: "Haz clic para ir al título; el diseño de impresión muestra además su página.", gliederungLeer: "Elige un título en «Estilo», en la barra de herramientas. Aparece aquí automáticamente.", seitenansicht: "Vista", neu: "{n} respuestas nuevas" }
  });
  /* Die Galerie „Einfügen“: ein Fenster für Bausteine, Abschnitte der Website und Vorlagen. */
  P.texte("gal", {
    de: { titel: "Einfügen", gruppen: "Gruppen", g_text: "Text", g_bilder: "Bilder", g_gestaltung: "Gestaltung", g_website: "Abschnitte der Website", g_vorlagen: "Vorlagen"},
    en: { titel: "Insert", gruppen: "Groups", g_text: "Text", g_bilder: "Images", g_gestaltung: "Layout", g_website: "Website sections", g_vorlagen: "Templates"},
    fr: { titel: "Insérer", gruppen: "Groupes", g_text: "Texte", g_bilder: "Images", g_gestaltung: "Mise en page", g_website: "Sections du site", g_vorlagen: "Modèles"},
    es: { titel: "Insertar", gruppen: "Grupos", g_text: "Texto", g_bilder: "Imágenes", g_gestaltung: "Diseño", g_website: "Secciones del sitio", g_vorlagen: "Plantillas"}
  });
  function merkLesen(k, sonst) { try { return localStorage.getItem("publisher.editor." + k) || sonst; } catch (e) { return sonst; } }
  function merken(k, v) { try { localStorage.setItem("publisher.editor." + k, v); } catch (e) {} }
  /* Ab 1.0.0: Bei welchen Arten von Texten (ort hier, seite, beitrag) die Angaben den Schalter „Auf der
   * Website zeigen“ der Gliederung zeigen (Einstellungen › Du und Publisher); Vorgabe: bei allen. */
  function gliederungAngebot() { var v = merkLesen("gliederungAngebot", "hier,seite,beitrag"); return v === "-" ? [] : v.split(","); }
  function gliederungAnbieten(l) { merken("gliederungAngebot", l.length ? l.join(",") : "-"); }
  /** Vergleichsform für die Suche hinter „/“: klein, ohne Akzente und Umlautpunkte („Aufzählung“ → „aufzahlung“). */
  function suchform(s) { return String(s || "").toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/ß/g, "ss"); }
  /** Filtert das Verzeichnis der Galerie nach dem, was hinter „/“ steht: zuerst Namen, die so beginnen, dann
   *  Namen mit einem Wort, das so beginnt, dann Namen, die es enthalten. Ohne Eingabe alle, in ihrer Reihenfolge. */
  function filtern(eintraege, eingabe) {
    var q = suchform(eingabe).trim();
    if (!q) return eintraege.slice();
    var stufen = [[], [], []];
    eintraege.forEach(function (e) {
      var n = suchform(e.name), i = n.indexOf(q);
      if (i < 0) return;
      stufen[i === 0 ? 0 : /[\s\-(„“"«]/.test(n.charAt(i - 1)) ? 1 : 2].push(e);
    });
    return stufen[0].concat(stufen[1], stufen[2]);
  }

  // ------------------------------------------------------------ Vorschau
  /* „Vorschau“ im Editor: statt des Blatts die Seite, wie der Renderer der Website sie zeichnet, in drei
   * Breiten. Die Wahl des Geräts steht in der Werkzeugleiste des Editors (seiten/text.js). */
  P.texte("tvs", {
    de: { titel: "Vorschau der Website", geraet: "Gerät", handy: "Handy", tablet: "Tablet", computer: "Computer", neu: "Neu laden", rahmen: "Vorschau der Website: {g}" },
    en: { titel: "Website preview", geraet: "Device", handy: "Phone", tablet: "Tablet", computer: "Desktop", neu: "Reload", rahmen: "Website preview: {g}" },
    fr: { titel: "Aperçu du site", geraet: "Appareil", handy: "Mobile", tablet: "Tablette", computer: "Ordinateur", neu: "Recharger", rahmen: "Aperçu du site : {g}" },
    es: { titel: "Vista previa del sitio", geraet: "Dispositivo", handy: "Móvil", tablet: "Tableta", computer: "Ordenador", neu: "Recargar", rahmen: "Vista previa del sitio: {g}" }
  });
  var GERAETE = [["handy", "device-mobile", 390], ["tablet", "device-tablet", 768], ["computer", "desktop", 1280]];
  /** Ohne Wahl das Gerät, an dem man sitzt. */
  function geraet() {
    var sonst = B.breite() === "handy" ? "handy" : "computer", g = merkLesen("webGeraet", sonst);
    return GERAETE.find(function (x) { return x[0] === g; }) || GERAETE.find(function (x) { return x[0] === sonst; });
  }
  /** Die Werkzeuge der Vorschau für die Leiste: Gerät und „Neu laden“. */
  function vorschauWerkzeuge() {
    var g = geraet()[0];
    return [
      B.umschalter(GERAETE.map(function (x) {
        return { icon: x[1], text: t("tvs." + x[0]), titel: t("tvs." + x[0]) + " (" + x[2] + " px)", an: x[0] === g, k: "text-webvorschau-" + x[0], onClick: function () { merken("webGeraet", x[0]); P.planen(); } };
      }), t("tvs.geraet"), { "data-k": "text-webvorschau-geraet" }),
      B.iknopf({ icon: "arrows-clockwise", titel: t("tvs.neu"), k: "text-webvorschau-neu", onClick: function () { if (P.websiteVorschauNeu) P.websiteVorschauNeu(); } })
    ];
  }
  /** Die Fläche der Vorschau: o.src ist die Adresse des Entwurfs oder null, solange sie lädt. Das iframe ist
   *  das Portal aus website.js (P.websitePortal), genau so breit wie das Gerät, verkleinert auf den Platz. */
  function vorschau(o) {
    var g = geraet();
    if (o.src) P.danach(function () { if (P.websitePortal) P.websitePortal.zeigen(); });
    return h("section", { class: "ta-webvorschau", "data-k": "text-webvorschau", "data-geraet": g[0], "aria-label": t("tvs.titel") },
      o.src ? h("div", { class: "web-vorschau-platz ta-webvorschau-platz", "data-vorschau-platz": o.src, "data-geraet": "editor-" + g[0], "data-breite": String(g[2]), "data-genau": "1",
        "data-titel": t("tvs.rahmen", { g: t("tvs." + g[0]) }) }) : h("div", { class: "ta-webvorschau-platz" }, B.laden()));
  }

  P.editor = { merkLesen: merkLesen, merken: merken, gliederungAngebot: gliederungAngebot, gliederungAnbieten: gliederungAnbieten, filtern: filtern,
    vorschau: vorschau, vorschauWerkzeuge: vorschauWerkzeuge };
})();
