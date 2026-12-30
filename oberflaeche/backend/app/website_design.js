/* Publisher · Website › Aussehen: das eigene Design über dem gewählten Theme.
 *
 * Schriften, Ecken, Knöpfe, Abstände, Breite und Kopfzeile, jede Wahl eine Kachel mit einer kleinen Skizze
 * aus CSS (keine Bilder), damit man sieht, was sie bewirkt, bevor die Vorschau daneben neu lädt. Was ein
 * Theme selbst festlegt (website_lesen.themes[].design nennt, was es zulässt), steht gesperrt da, mit dem
 * Grund daneben. website.js verteilt die Teile auf die Reiter: Schrift und die Feinheiten unter „Farben und
 * Schrift“, die Kopfzeile unter „Kopf und Menü“.
 *
 * Schriften: acht fertige Paare als Kacheln (PAARE), darunter je ein Feld für Überschriften und Text. Es
 * öffnet eine Liste, in der jede Schrift in sich selbst gesetzt ist. Welche es gibt, sagt der Kern
 * (website_lesen.schriften = [{id, name, art, ersatz}]); die Dateien liegen bei Publisher
 * (gemeinsam/schriften/, gemeinsam/stil/schriften.css), nichts kommt von fremden Servern.
 *
 * Daten: website_lesen.design = {kopfschrift, textschrift, ecken, knoepfe, abstand, breite, kopf}, immer vollständig;
 * website_design_setzen {design: {…teilweise}} mischt und antwortet mit dem ganzen Design. Gesendet wird
 * über setzen() aus website.js (sofort anzeigen, bei Fehler zurücknehmen, danach lädt die Vorschau neu). */
(function () {
  "use strict";
  var h = P.h, t = P.t, icon = P.icon;

  P.texte("wds", {
    de: { probeKopf: "Überschrift", probeText: "So liest sich der Text.", schrift: "Schrift", ecken: "Ecken", knoepfe: "Knöpfe", abstand: "Abstände", breite: "Breite", kopf: "Kopfzeile",
      w_theme: "Wie im Theme", kopfschrift: "Überschriften", textschrift: "Text", p_modern: "Modern", p_freundlich: "Freundlich", p_technisch: "Technisch", p_warm: "Warm", p_elegant: "Elegant", p_magazin: "Magazin", p_buch: "Buch",
      art_sans: "Ohne Serifen", art_serif: "Mit Serifen", art_titel: "Mit Charakter", system: "Schrift des Geräts", schriftWahl: "{g}: {w}. Andere Schrift wählen",
      lokal: "Publisher bringt alle Schriften mit. Auch auf der Website lädt keine von Google oder anderen fremden Servern.",
      w_eckig: "Eckig", w_sanft: "Sanft", w_rund: "Rund",
      w_gefuellt: "Gefüllt", w_umrandet: "Umrandet", w_pille: "Pille", w_kompakt: "Kompakt", w_normal: "Normal", w_grosszuegig: "Großzügig",
      w_schmal: "Schmal", w_breit: "Breit", w_standard: "Standard", w_mitte: "Zentriert", w_gestapelt: "Gestapelt",
      fest: "„{t}“ legt das selbst fest.", zuruecksetzen: "Zurücksetzen", zuruecksetzenTip: "Ecken, Knöpfe, Abstände und Breite wieder wie im Theme",
      zurueckgesetzt: "Die Feinheiten folgen wieder dem Theme.", ae: "Schrift, Formen oder Kopfzeile geändert", kachel: "{g}: {w}" },
    en: { probeKopf: "Heading", probeText: "This is how the text reads.", schrift: "Typeface", ecken: "Corners", knoepfe: "Buttons", abstand: "Spacing", breite: "Width", kopf: "Header",
      w_theme: "As in the theme", kopfschrift: "Headings", textschrift: "Text", p_modern: "Modern", p_freundlich: "Friendly", p_technisch: "Technical", p_warm: "Warm", p_elegant: "Elegant", p_magazin: "Magazine", p_buch: "Book",
      art_sans: "Sans serif", art_serif: "Serif", art_titel: "With character", system: "Device font", schriftWahl: "{g}: {w}. Choose another typeface",
      lokal: "Publisher comes with all typefaces. On the website, too, none is loaded from Google or other third-party servers.",
      w_eckig: "Square", w_sanft: "Soft", w_rund: "Round",
      w_gefuellt: "Filled", w_umrandet: "Outlined", w_pille: "Pill", w_kompakt: "Compact", w_normal: "Normal", w_grosszuegig: "Generous",
      w_schmal: "Narrow", w_breit: "Wide", w_standard: "Standard", w_mitte: "Centred", w_gestapelt: "Stacked",
      fest: "“{t}” sets this itself.", zuruecksetzen: "Reset", zuruecksetzenTip: "Corners, buttons, spacing and width as in the theme again",
      zurueckgesetzt: "The finer points follow the theme again.", ae: "Typeface, shapes or header changed", kachel: "{g}: {w}" },
    fr: { probeKopf: "Titre", probeText: "Voici l’allure du texte.", schrift: "Typographie", ecken: "Coins", knoepfe: "Boutons", abstand: "Espacements", breite: "Largeur", kopf: "En-tête",
      w_theme: "Comme le thème", kopfschrift: "Titres", textschrift: "Texte", p_modern: "Moderne", p_freundlich: "Amical", p_technisch: "Technique", p_warm: "Chaleureux", p_elegant: "Élégant", p_magazin: "Magazine", p_buch: "Livre",
      art_sans: "Sans empattement", art_serif: "Avec empattement", art_titel: "De caractère", system: "Police de l’appareil", schriftWahl: "{g} : {w}. Choisir une autre police",
      lokal: "Publisher fournit toutes les polices. Sur le site non plus, aucune n’est chargée depuis Google ou d’autres serveurs tiers.",
      w_eckig: "Carrés", w_sanft: "Doux", w_rund: "Ronds",
      w_gefuellt: "Pleins", w_umrandet: "Contour", w_pille: "Pilule", w_kompakt: "Compacts", w_normal: "Normal", w_grosszuegig: "Généreux",
      w_schmal: "Étroite", w_breit: "Large", w_standard: "Standard", w_mitte: "Centré", w_gestapelt: "Empilé",
      fest: "« {t} » le définit lui-même.", zuruecksetzen: "Réinitialiser", zuruecksetzenTip: "Coins, boutons, espacements et largeur de nouveau comme dans le thème",
      zurueckgesetzt: "Les détails suivent de nouveau le thème.", ae: "Typographie, formes ou en-tête modifiés", kachel: "{g} : {w}" },
    es: { probeKopf: "Título", probeText: "Así se lee el texto.", schrift: "Tipografía", ecken: "Esquinas", knoepfe: "Botones", abstand: "Espaciado", breite: "Ancho", kopf: "Cabecera",
      w_theme: "Como el tema", kopfschrift: "Títulos", textschrift: "Texto", p_modern: "Moderna", p_freundlich: "Cercana", p_technisch: "Técnica", p_warm: "Cálida", p_elegant: "Elegante", p_magazin: "Revista", p_buch: "Libro",
      art_sans: "Sin serifa", art_serif: "Con serifa", art_titel: "Con carácter", system: "Fuente del dispositivo", schriftWahl: "{g}: {w}. Elegir otra fuente",
      lokal: "Publisher incluye todas las fuentes. Tampoco en el sitio web se carga ninguna desde Google ni desde otros servidores ajenos.",
      w_eckig: "Rectas", w_sanft: "Suaves", w_rund: "Redondas",
      w_gefuellt: "Rellenos", w_umrandet: "Con borde", w_pille: "Píldora", w_kompakt: "Compacto", w_normal: "Normal", w_grosszuegig: "Amplio",
      w_schmal: "Estrecho", w_breit: "Ancho", w_standard: "Estándar", w_mitte: "Centrada", w_gestapelt: "Apilada",
      fest: "«{t}» lo define por sí mismo.", zuruecksetzen: "Restablecer", zuruecksetzenTip: "Esquinas, botones, espaciado y ancho de nuevo como en el tema",
      zurueckgesetzt: "Los detalles vuelven a seguir el tema.", ae: "Tipografía, formas o cabecera cambiadas", kachel: "{g}: {w}" }
  });

  /* Die Teile in der Reihenfolge der Seite, ihre Werte und die Vorgabe (wie website::design im Kern). */
  var TEILE = [
    ["ecken", ["theme", "eckig", "sanft", "rund"]],
    ["knoepfe", ["theme", "gefuellt", "umrandet", "pille"]],
    ["abstand", ["kompakt", "normal", "grosszuegig"]],
    ["breite", ["schmal", "normal", "breit"]],
    ["kopf", ["standard", "mitte", "gestapelt"]]
  ];
  var VORGABE = { kopfschrift: "theme", textschrift: "theme", ecken: "theme", knoepfe: "theme", abstand: "normal", breite: "normal", kopf: "standard" };
  var ECKEN = { eckig: "0", sanft: "6px", rund: "16px" }, KNOPF = { gefuellt: "6px", umrandet: "6px", pille: "999px" };

  /* Fertige Paare: Name, Schrift der Überschriften, Schrift des Texts (Kennungen aus dem Katalog des Kerns). */
  var PAARE = [["theme", "theme", "theme"], ["modern", "inter", "inter"], ["freundlich", "figtree", "figtree"], ["technisch", "space-grotesk", "work-sans"],
    ["warm", "fraunces", "dm-sans"], ["elegant", "playfair", "hanken-grotesk"], ["magazin", "newsreader", "instrument-sans"], ["buch", "literata", "literata"]];

  function vollstaendig(d) {
    var aus = {};
    ["kopfschrift", "textschrift"].forEach(function (k) { aus[k] = (d && d[k]) || VORGABE[k]; });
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
      // Überschrift und Text in den Schriften, die auch die Website nimmt; `wert` ist ein Paar.
      var f = P.abschnitte.schriften(th.id, wert[1], wert[2]);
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

  function schriftName(s, id) {
    if (id === "theme") return t("wds.w_theme");
    if (id === "system") return t("wds.system");
    var x = (s.schriften || []).find(function (y) { return y.id === id; });
    return x ? x.name : id;
  }
  /** Pfeiltasten, Pos1, Ende und Anfangsbuchstaben in der Liste der Schriften; wählen erst mit Eingabe oder Leertaste. */
  function listentasten(e) {
    var l = [].slice.call(e.currentTarget.querySelectorAll('[role="option"]')), i = l.indexOf(document.activeElement), n = -1;
    if (e.key === "ArrowDown") n = (i + 1) % l.length;
    else if (e.key === "ArrowUp") n = (i - 1 + l.length) % l.length;
    else if (e.key === "Home") n = 0;
    else if (e.key === "End") n = l.length - 1;
    else if (e.key.length === 1 && e.key !== " " && !e.ctrlKey && !e.metaKey && !e.altKey) {
      // Ab dem nächsten Eintrag suchen: Derselbe Buchstabe noch einmal führt zum nächsten Treffer.
      for (var k = 1; k <= l.length && n < 0; k++) if (l[(i + k) % l.length].textContent.trim().toLocaleLowerCase().indexOf(e.key.toLocaleLowerCase()) === 0) n = (i + k) % l.length;
    } else return;
    e.preventDefault(); e.stopPropagation();
    if (l[n]) { l[n].focus({ preventScroll: true }); l[n].scrollIntoView({ block: "nearest" }); }
  }
  /** Das Feld für eine Schrift: der Name in der Schrift selbst; dahinter die Liste, nach Art geordnet. Schriften
   *  „mit Charakter“ gibt es nur für Überschriften (wie im Kern, website::schriften). */
  function schriftfeld(s, th, name, jetzt, waehlen) {
    var id = "wds-" + name + "-liste", offen = B.istOffen(id), titel = t("wds." + name), stelle = name === "kopfschrift" ? "kopf" : "text";
    function familie(x) { return P.abschnitte.schriften(th.id, x, x)[stelle]; }
    function eintrag(x) {
      var an = x === jetzt;
      return h("button", { type: "button", class: "wds-schrift", role: "option", "aria-selected": String(an), tabindex: an ? "0" : "-1", "data-k": "wds-" + name + "-" + x, "data-wert": x,
        onClick: function () { B.schliessen(); if (!an) waehlen(x); B.fokus("wds-" + name); } },
        h("span", { style: { fontFamily: familie(x) } }, schriftName(s, x)), an ? icon("check") : null);
    }
    function liste() {
      var arten = [["sans"], ["serif"]].concat(name === "kopfschrift" ? [["titel"]] : []);
      return h("div", { class: "wds-schriften", role: "listbox", "aria-label": titel, "data-k": id, "data-scroll": id, onKeydown: listentasten },
        eintrag("theme"), eintrag("system"),
        arten.map(function (a) {
          return h("div", { role: "group", "aria-labelledby": id + "-" + a[0], class: "wds-schriftart" }, h("span", { class: "wds-schriftart-titel", id: id + "-" + a[0] }, t("wds.art_" + a[0])),
            (s.schriften || []).filter(function (x) { return x.art === a[0]; }).map(function (x) { return eintrag(x.id); }));
        }));
    }
    var knopf = h("button", { type: "button", class: "wds-schriftfeld", "data-k": "wds-" + name, "data-wert": jetzt, "aria-haspopup": "listbox", "aria-expanded": String(offen), "aria-label": t("wds.schriftWahl", { g: titel, w: schriftName(s, jetzt) }),
      onClick: function (e) { B.umschalten(id)(e); if (!offen) B.fokus("wds-" + name + "-" + jetzt); },
      onKeydown: function (e) { if (!offen && (e.key === "ArrowDown" || e.key === "ArrowUp")) { e.preventDefault(); e.currentTarget.click(); } } },
      h("span", { style: { fontFamily: familie(jetzt) } }, schriftName(s, jetzt)), icon("caret-down"));
    return h("div", { class: "wds-feld" }, h("span", { class: "wds-gruppe-titel", "aria-hidden": "true" }, titel),
      B.schwebe({ id: id, name: titel, knopf: knopf, breite: "min(280px, calc(100vw - 16px))", inhalt: offen ? liste() : null }));
  }
  /** Schriften: die Paare als Kacheln, darunter die beiden Felder. `senden` wie in teil(). */
  function schriften(s, info, th, d, senden) {
    var frei = erlaubt(info, "kopfschrift") && erlaubt(info, "textschrift");
    function setzen(kopf, text, k) {
      var neu = {};
      if (kopf !== d.kopfschrift) neu.kopfschrift = kopf;
      if (text !== d.textschrift) neu.textschrift = text;
      if (Object.keys(neu).length) senden(neu);
      if (k) B.fokus(k);
    }
    // Passt keines der Paare, bleibt trotzdem eine Kachel mit der Tabulatortaste erreichbar.
    var gewaehlt = PAARE.findIndex(function (x) { return x[1] === d.kopfschrift && x[2] === d.textschrift; });
    return h("div", { class: "wds-gruppe", "data-k": "wds-schrift", "data-fest": frei ? null : "1" },
      h("div", { class: "wds-gruppe-kopf" }, h("h3", { class: "pb-unsichtbar", id: "wds-schrift-titel" }, t("wds.schrift")),
        frei ? null : h("span", { class: "wds-fest", id: "wds-schrift-fest", "data-k": "wds-schrift-fest" }, icon("lock-simple"), t("wds.fest", { t: th.name }))),
      h("div", { class: "wds-kacheln", "data-anzahl": "8", role: "radiogroup", "aria-labelledby": "wds-schrift-titel", "aria-describedby": frei ? null : "wds-schrift-fest", "aria-disabled": frei ? null : "true", onKeydown: pfeile },
        PAARE.map(function (x, i) {
          var an = i === gewaehlt, wn = x[0] === "theme" ? t("wds.w_theme") : t("wds.p_" + x[0]), kopf = schriftName(s, x[1]), text = schriftName(s, x[2]);
          return h("button", { type: "button", class: "wds-kachel", role: "radio", "aria-checked": String(an), "data-k": "wds-schrift-" + x[0], "data-wert": x[0],
            title: x[0] === "theme" ? t("wds.kachel", { g: t("wds.schrift"), w: wn }) : t("wds.kachel", { g: wn, w: kopf === text ? kopf : kopf + ", " + text }), disabled: frei ? null : true, tabindex: an || (gewaehlt < 0 && !i) ? "0" : "-1",
            onClick: function () { setzen(x[1], x[2], "wds-schrift-" + x[0]); } },
            skizze("schrift", x, th), h("span", { class: "wds-name" }, wn), an ? icon("check-circle", null, { class: "wds-haken" }) : null);
        })),
      frei ? h("div", { class: "wds-felder" },
        schriftfeld(s, th, "kopfschrift", d.kopfschrift, function (x) { setzen(x, d.textschrift); }),
        schriftfeld(s, th, "textschrift", d.textschrift, function (x) { setzen(d.kopfschrift, x); })) : null,
      h("p", { class: "wds-hinweis", "data-k": "wds-schrift-lokal" }, icon("shield-check"), h("span", null, t("wds.lokal"))));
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
      o.teile.indexOf("schrift") >= 0 ? schriften(s, info, th, d, senden) : null,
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
