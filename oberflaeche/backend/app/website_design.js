/* Publisher · Website › Aussehen: das eigene Design über dem gewählten Theme.
 *
 * Schrift, Ecken, Knöpfe, Abstände, Breite und Kopfzeile, jede Wahl eine Kachel mit einer kleinen Skizze
 * aus CSS (keine Bilder), damit man sieht, was sie bewirkt, bevor die Vorschau daneben neu lädt. Was ein
 * Theme selbst festlegt (website_lesen.themes[].design nennt, was es zulässt), steht gesperrt da, mit dem
 * Grund daneben. website.js verteilt die Teile auf die Reiter: Schrift und die Feinheiten unter „Farben und
 * Schrift“, die Kopfzeile unter „Kopf und Menü“.
 *
 * Daten: website_lesen.design = {schrift, ecken, knoepfe, abstand, breite, kopf}, immer vollständig;
 * website_design_setzen {design: {…teilweise}} mischt und antwortet mit dem ganzen Design. Gesendet wird
 * über setzen() aus website.js (sofort anzeigen, bei Fehler zurücknehmen, danach lädt die Vorschau neu). */
(function () {
  "use strict";
  var h = P.h, t = P.t, icon = P.icon;

  P.texte("wds", {
    de: { probeKopf: "Überschrift", probeText: "So liest sich der Text.", schrift: "Schrift", ecken: "Ecken", knoepfe: "Knöpfe", abstand: "Abstände", breite: "Breite", kopf: "Kopfzeile",
      w_theme: "Wie im Theme", w_klassisch: "Klassisch", w_modern: "Modern", w_buch: "Buch", w_eckig: "Eckig", w_sanft: "Sanft", w_rund: "Rund",
      w_gefuellt: "Gefüllt", w_umrandet: "Umrandet", w_pille: "Pille", w_kompakt: "Kompakt", w_normal: "Normal", w_grosszuegig: "Großzügig",
      w_schmal: "Schmal", w_breit: "Breit", w_standard: "Standard", w_mitte: "Zentriert", w_gestapelt: "Gestapelt",
      fest: "„{t}“ legt das selbst fest.", zuruecksetzen: "Zurücksetzen", zuruecksetzenTip: "Ecken, Knöpfe, Abstände und Breite wieder wie im Theme",
      zurueckgesetzt: "Die Feinheiten folgen wieder dem Theme.", ae: "Schrift, Formen oder Kopfzeile geändert", kachel: "{g}: {w}" },
    en: { probeKopf: "Heading", probeText: "This is how the text reads.", schrift: "Typeface", ecken: "Corners", knoepfe: "Buttons", abstand: "Spacing", breite: "Width", kopf: "Header",
      w_theme: "As in the theme", w_klassisch: "Classic", w_modern: "Modern", w_buch: "Book", w_eckig: "Square", w_sanft: "Soft", w_rund: "Round",
      w_gefuellt: "Filled", w_umrandet: "Outlined", w_pille: "Pill", w_kompakt: "Compact", w_normal: "Normal", w_grosszuegig: "Generous",
      w_schmal: "Narrow", w_breit: "Wide", w_standard: "Standard", w_mitte: "Centred", w_gestapelt: "Stacked",
      fest: "“{t}” sets this itself.", zuruecksetzen: "Reset", zuruecksetzenTip: "Corners, buttons, spacing and width as in the theme again",
      zurueckgesetzt: "The finer points follow the theme again.", ae: "Typeface, shapes or header changed", kachel: "{g}: {w}" },
    fr: { probeKopf: "Titre", probeText: "Voici l’allure du texte.", schrift: "Typographie", ecken: "Coins", knoepfe: "Boutons", abstand: "Espacements", breite: "Largeur", kopf: "En-tête",
      w_theme: "Comme le thème", w_klassisch: "Classique", w_modern: "Moderne", w_buch: "Livre", w_eckig: "Carrés", w_sanft: "Doux", w_rund: "Ronds",
      w_gefuellt: "Pleins", w_umrandet: "Contour", w_pille: "Pilule", w_kompakt: "Compacts", w_normal: "Normal", w_grosszuegig: "Généreux",
      w_schmal: "Étroite", w_breit: "Large", w_standard: "Standard", w_mitte: "Centré", w_gestapelt: "Empilé",
      fest: "« {t} » le définit lui-même.", zuruecksetzen: "Réinitialiser", zuruecksetzenTip: "Coins, boutons, espacements et largeur de nouveau comme dans le thème",
      zurueckgesetzt: "Les détails suivent de nouveau le thème.", ae: "Typographie, formes ou en-tête modifiés", kachel: "{g} : {w}" },
    es: { probeKopf: "Título", probeText: "Así se lee el texto.", schrift: "Tipografía", ecken: "Esquinas", knoepfe: "Botones", abstand: "Espaciado", breite: "Ancho", kopf: "Cabecera",
      w_theme: "Como el tema", w_klassisch: "Clásica", w_modern: "Moderna", w_buch: "Libro", w_eckig: "Rectas", w_sanft: "Suaves", w_rund: "Redondas",
      w_gefuellt: "Rellenos", w_umrandet: "Con borde", w_pille: "Píldora", w_kompakt: "Compacto", w_normal: "Normal", w_grosszuegig: "Amplio",
      w_schmal: "Estrecho", w_breit: "Ancho", w_standard: "Estándar", w_mitte: "Centrada", w_gestapelt: "Apilada",
      fest: "«{t}» lo define por sí mismo.", zuruecksetzen: "Restablecer", zuruecksetzenTip: "Esquinas, botones, espaciado y ancho de nuevo como en el tema",
      zurueckgesetzt: "Los detalles vuelven a seguir el tema.", ae: "Tipografía, formas o cabecera cambiadas", kachel: "{g}: {w}" }
  });

  /* Die Teile in der Reihenfolge der Seite, ihre Werte und die Vorgabe (wie website::design im Kern). */
  var TEILE = [
    ["schrift", ["theme", "klassisch", "modern", "buch"]],
    ["ecken", ["theme", "eckig", "sanft", "rund"]],
    ["knoepfe", ["theme", "gefuellt", "umrandet", "pille"]],
    ["abstand", ["kompakt", "normal", "grosszuegig"]],
    ["breite", ["schmal", "normal", "breit"]],
    ["kopf", ["standard", "mitte", "gestapelt"]]
  ];
  var VORGABE = { schrift: "theme", ecken: "theme", knoepfe: "theme", abstand: "normal", breite: "normal", kopf: "standard" };
  var ECKEN = { eckig: "0", sanft: "6px", rund: "16px" }, KNOPF = { gefuellt: "6px", umrandet: "6px", pille: "999px" };

  function vollstaendig(d) {
    var aus = {};
    TEILE.forEach(function (x) { var v = d && d[x[0]]; aus[x[0]] = x[1].indexOf(v) >= 0 ? v : VORGABE[x[0]]; });
    return aus;
  }
  /** Was das Theme zulässt: ohne Liste vom Kern alles. */
  function erlaubt(info, teil) { return !info || !Array.isArray(info.design) || info.design.indexOf(teil) >= 0; }

  /** Die Skizze einer Wahl: nur Flächen und Linien, die das Prinzip zeigen. `th` sind die Formen des Themes. */
  function skizze(teil, wert, th) {
    var z = function (w, st) { return h("span", { class: "wds-z", style: "width:" + w + (st ? ";" + st : "") }); };
    var inhalt;
    if (teil === "schrift") {
      // Überschrift und Text in den Schriften, die auch die Website nimmt.
      var f = P.abschnitte.schriften(th.id, wert);
      inhalt = [h("span", { class: "wds-probe-kopf", style: { fontFamily: f.kopf, fontWeight: f.gewicht, letterSpacing: f.laufweite } }, t("wds.probeKopf")),
        h("span", { class: "wds-probe-text", style: { fontFamily: f.text } }, t("wds.probeText"))];
    } else if (teil === "ecken") {
      var r = wert === "theme" ? th.ecken : ECKEN[wert];
      inhalt = [h("span", { class: "wds-karte", style: { borderRadius: r } }, h("span", { class: "wds-bild", style: { borderRadius: r } }), z("80%"))];
    } else if (teil === "knoepfe") {
      var form = wert === "theme" ? "gefuellt" : wert;
      inhalt = [h("span", { class: "wds-knopf", "data-form": form, style: { borderRadius: wert === "theme" ? th.knopf : KNOPF[wert] } }, h("span", { class: "wds-z wds-z-knopf" }))];
    } else if (teil === "abstand") {
      inhalt = [h("span", { class: "wds-stapel", "data-wert": wert }, z("90%"), z("70%"), z("82%"))];
    } else if (teil === "breite") {
      inhalt = [h("span", { class: "wds-spalte", "data-wert": wert }, z("100%"), z("100%"), z("64%"))];
    } else {
      inhalt = [h("span", { class: "wds-kopf", "data-wert": wert }, h("span", { class: "wds-logo" }), h("span", { class: "wds-menue" }, z("10px"), z("12px"), z("9px")))];
    }
    return h("span", { class: "wds-skizze", "data-teil": teil, "aria-hidden": "true" }, inhalt);
  }

  /** Pfeiltasten zwischen den Kacheln einer Gruppe (wie bei Radiogruppen üblich), ohne zu wählen. */
  function pfeile(e) {
    var n = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!n) return;
    var l = [].slice.call(e.currentTarget.querySelectorAll(".wds-kachel:not([disabled])")), i = l.indexOf(document.activeElement);
    if (i < 0 || !l.length) return;
    e.preventDefault();
    l[(i + n + l.length) % l.length].focus();
  }

  /** Ob einer der Teile von der Vorgabe abweicht. */
  function angepasst(s, teile) { var d = vollstaendig(s.design); return teile.some(function (k) { return d[k] !== VORGABE[k]; }); }
  /** Die Gruppen der genannten Teile: o = {s (website_lesen), setzen (website.js), info, teile: [Name],
   *  zuruecksetzen (Knopf darunter), theme: {id, name, ecken, knopf}}. */
  function teil(o) {
    var s = o.s, info = o.info, th = o.theme, d = vollstaendig(s.design), nur = o.teile.length === 1;
    function senden(neu, meldung) {
      o.setzen("website_design_setzen", { design: neu }, function (w) { w.design = Object.assign(vollstaendig(w.design), neu); }, meldung,
        function (r) { return r && typeof r === "object" && !Array.isArray(r) ? { design: vollstaendig(r) } : null; });
    }
    function waehlen(name, wert) {
      if (d[name] === wert) return;
      var neu = {}; neu[name] = wert;
      senden(neu);
      B.fokus("wds-" + name + "-" + wert);
    }
    function zuruecksetzen() {
      var neu = {}; o.teile.forEach(function (k) { neu[k] = VORGABE[k]; });
      senden(neu, t("wds.zurueckgesetzt"));
    }
    return h("div", { class: "wds" },
      TEILE.filter(function (x) { return o.teile.indexOf(x[0]) >= 0; }).map(function (x) {
        var name = x[0], frei = erlaubt(info, name), titelId = "wds-" + name + "-titel";
        return h("div", { class: "wds-gruppe", "data-k": "wds-" + name, "data-fest": frei ? null : "1" },
          h("div", { class: "wds-gruppe-kopf" },
            h("h3", { class: nur ? "pb-unsichtbar" : "wds-gruppe-titel", id: titelId }, t("wds." + name)),
            frei ? null : h("span", { class: "wds-fest", id: "wds-" + name + "-fest", "data-k": "wds-" + name + "-fest" }, icon("lock-simple"), t("wds.fest", { t: th.name }))),
          h("div", { class: "wds-kacheln", "data-anzahl": String(x[1].length), role: "radiogroup", "aria-labelledby": titelId, "aria-describedby": frei ? null : "wds-" + name + "-fest", "aria-disabled": frei ? null : "true", onKeydown: pfeile },
            x[1].map(function (wert) {
              var an = d[name] === wert, wn = t("wds.w_" + wert);
              return h("button", { type: "button", class: "wds-kachel", role: "radio", "aria-checked": String(an), "data-k": "wds-" + name + "-" + wert, "data-wert": wert,
                title: t("wds.kachel", { g: t("wds." + name), w: wn }), disabled: frei ? null : true, tabindex: an ? "0" : "-1",
                onClick: function () { waehlen(name, wert); } },
                skizze(name, wert, th), h("span", { class: "wds-name" }, wn), an ? icon("check-circle", null, { class: "wds-haken" }) : null);
            })));
      }),
      o.zuruecksetzen ? h("div", { class: "wds-fuss" }, B.knopf({ icon: "arrow-counter-clockwise", text: t("wds.zuruecksetzen"), titel: t("wds.zuruecksetzenTip"), k: "wds-zuruecksetzen", aus: !angepasst(s, o.teile), onClick: zuruecksetzen })) : null);
  }

  P.websiteDesign = { teil: teil, angepasst: angepasst };
})();
