/* Publisher · Hilfe (ab Etappe 6 verlinkt unter Einstellungen › Über Publisher, in der Suche Strg + K).
 * Eine Seite (B.seite): Titel des Kapitels im Seitenkopf; ab 900 px Breite stehen links die Suche und
 * die Kapitel, beim Rollen bleiben sie stehen, daneben das Kapitel mit Abschnitten, Schrittfolgen und
 * Beispielen. Darunter (Handy, schmales Fenster) steht die Suche oben, die Kapitel klappt der Knopf
 * „Kapitel“ daneben auf. Weg: /admin/hilfe/<kapitel>. Die Inhalte sind Teil der
 * Oberfläche (keine Serverdaten) und liegen in allen vier Sprachen vor.
 * Ein Kapitel: {id, titel, lead, bloecke:[{h, p, schritte:[…] der Reihe nach, punkte:[…] ohne Reihenfolge, beispiel}]}. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("hilfe", {
    de: { titel: "Hilfe", themen: "Hilfethemen", suchen: "In der Hilfe suchen", suchenAria: "Hilfe durchsuchen", leeren: "Suche leeren", ergebnisse: "Suchergebnisse", treffer: "{n} Abschnitte gefunden für „{q}“.", treffer1: "1 Abschnitt gefunden für „{q}“.", nichts: "Nichts gefunden. Versuche ein anderes Wort.", weiter: "Weiter: {t}", beispiel: "Beispiel", zumKapitel: "Zum Kapitel {t}" },
    en: { titel: "Help", themen: "Help topics", suchen: "Search help", suchenAria: "Search help", leeren: "Clear search", ergebnisse: "Search results", treffer: "{n} sections found for “{q}”.", treffer1: "1 section found for “{q}”.", nichts: "Nothing found. Try another word.", weiter: "Next: {t}", beispiel: "Example", zumKapitel: "Go to chapter {t}" },
    fr: { titel: "Aide", themen: "Sujets d’aide", suchen: "Rechercher dans l’aide", suchenAria: "Rechercher dans l’aide", leeren: "Effacer la recherche", ergebnisse: "Résultats de recherche", treffer: "{n} sections trouvées pour « {q} ».", treffer1: "1 section trouvée pour « {q} ».", nichts: "Aucun résultat. Essaie un autre mot.", weiter: "Suite : {t}", beispiel: "Exemple", zumKapitel: "Aller au chapitre {t}" },
    es: { titel: "Ayuda", themen: "Temas de ayuda", suchen: "Buscar en la ayuda", suchenAria: "Buscar en la ayuda", leeren: "Borrar búsqueda", ergebnisse: "Resultados de búsqueda", treffer: "{n} secciones encontradas para «{q}».", treffer1: "1 sección encontrada para «{q}».", nichts: "No se ha encontrado nada. Prueba con otra palabra.", weiter: "Siguiente: {t}", beispiel: "Ejemplo", zumKapitel: "Ir al capítulo {t}" }
  });

  // Symbole der Kapitel wie im Navigationsregister.
  var SYMBOLE = { start: "compass", schreiben: "pencil-simple", bibliothek: "books", website: "globe-simple", aufbau: "paint-brush",
    verschluesselt: "lock-simple", webspace: "hard-drives", briefkasten: "envelope-simple", betrieb: "archive", vollbild: "corners-out", tastatur: "keyboard" };

  // ------------------------------------------------------------ Kapitel
  /* Die Inhalte stehen in hilfe_cms.js; bis 0.24.0 hatte die Hilfe mit KI hier eine eigene Fassung (HILFE).
   * Was es nicht mehr gibt, hat kein Kapitel mehr. Ist die Website-Funktion ausgeschaltet
   * (P.websiteAn), fehlen die Kapitel zur Website, auch in der Suche. Mit der Anrede „sie“
   * gilt die Höflichkeitsform aus app/anrede_sie.js (P.hilfeCmsFoermlich), wo es sie für die Sprache gibt. */
  var NUR_WEBSITE = ["website", "aufbau", "verschluesselt", "webspace", "briefkasten"];
  function kapitel() {
    var sp = P.sprache(), f = P.zustand.anrede === "sie" && P.hilfeCmsFoermlich && P.hilfeCmsFoermlich[sp];
    var l = f || (P.hilfeCms && (P.hilfeCms[sp] || P.hilfeCms.de)) || [];
    return P.websiteAn() ? l : l.filter(function (k) { return NUR_WEBSITE.indexOf(k.id) < 0; });
  }
  function kapitelVon(weg) {
    var l = kapitel(), id = weg.teile[0];
    return l.find(function (k) { return k.id === id; }) || l[0];
  }


  // auf: die Kapitelliste im schmalen Fenster ist aufgeklappt.
  var suche = { q: "", auf: false };
  P.texte("hilfe", { de: { kapitel: "Kapitel" }, en: { kapitel: "Chapters" }, fr: { kapitel: "Chapitres" }, es: { kapitel: "Capítulos" } });

  /** Text mit hervorgehobenen Suchtreffern. */
  function markiert(text, q) {
    if (!q) return text;
    var aus = [], klein = text.toLowerCase(), pos = 0, i;
    while ((i = klein.indexOf(q, pos)) >= 0) {
      aus.push(text.slice(pos, i), h("mark", { class: "ph-treffer" }, text.slice(i, i + q.length)));
      pos = i + q.length;
    }
    aus.push(text.slice(pos));
    return aus;
  }
  function block(b, q, kap) {
    return h("section", { class: "ph-block" },
      kap ? h("button", { class: "ph-kapitel", type: "button", title: t("hilfe.zumKapitel", { t: kap.titel }), onClick: function () { suche.q = ""; P.navigiere("hilfe", kap.id); } }, kap.titel) : null,
      h("h2", null, markiert(b.h, q)),
      b.p ? h("p", null, markiert(b.p, q)) : null,
      b.schritte && b.schritte.length ? h("ol", { class: "ph-schritte" }, b.schritte.map(function (s, i) { return h("li", null, h("span", { "aria-hidden": "true" }, String(i + 1)), h("span", null, markiert(s, q))); })) : null,
      b.punkte && b.punkte.length ? h("ul", { class: "ph-schritte ph-punkte" }, b.punkte.map(function (s) { return h("li", null, h("span", { "aria-hidden": "true" }), h("span", null, markiert(s, q))); })) : null,
      b.beispiel ? h("div", { class: "ph-beispiel" }, h("span", null, icon("lightbulb"), t("hilfe.beispiel")), h("span", null, markiert(b.beispiel, q))) : null);
  }
  function passt(b, q) { return [b.h, b.p, b.beispiel].concat(b.schritte || [], b.punkte || []).join(" ").toLowerCase().indexOf(q) >= 0; }

  // Die Kapitel auch in der Suchpalette (⌘K).
  var vorherigeAktionen = P.paletteAktionen;
  P.paletteAktionen = function () {
    return (vorherigeAktionen ? vorherigeAktionen() : []).concat(kapitel().map(function (k) {
      return { ziel: ["hilfe", k.id], text: t("hilfe.titel") + " › " + k.titel, icon: SYMBOLE[k.id] || "lifebuoy", go: function () { suche.q = ""; P.navigiere("hilfe", k.id); } };
    }));
  };

  P.seite("hilfe", {
    // „Hilfe“ nennt das Register: /admin/hilfe heißt so und zeigt das erste Kapitel. Ein gewähltes Kapitel
    // und die Treffer der Suche stehen darunter.
    krumen: function (weg) {
      var q = suche.q.trim();
      return q ? [{ text: t("hilfe.ergebnisse"), icon: "magnifying-glass" }] : weg.teile[0] ? [{ text: kapitelVon(weg).titel, ziel: ["hilfe", kapitelVon(weg).id] }] : [];
    },
    betreten: function () { suche.q = ""; suche.auf = false; },
    // Ein anderes Kapitel beginnt oben.
    wechsel: function () {
      suche.q = ""; suche.auf = false;
      P.danach(function () { var el = B.scroller("hilfe"); if (el) el.scrollTop = 0; });
    },
    bau: function (weg) {
      var liste = kapitel(), k = kapitelVon(weg), q = suche.q.trim().toLowerCase();
      var ix = liste.indexOf(k), naechstes = liste[ix + 1];
      var inhalt;
      if (q) {
        var treffer = [];
        liste.forEach(function (kap) { kap.bloecke.forEach(function (b) { if (passt(b, q)) treffer.push(block(b, q, kap)); }); });
        inhalt = [
          h("p", { class: "ph-lead", role: "status" }, treffer.length ? t(treffer.length === 1 ? "hilfe.treffer1" : "hilfe.treffer", { n: treffer.length, q: suche.q.trim() }) : t("hilfe.nichts")),
          treffer
        ];
      } else {
        inhalt = [
          k.lead ? h("p", { class: "ph-lead" }, k.lead) : null,
          k.bloecke.map(function (b) { return block(b, "", null); }),
          naechstes ? h("div", { class: "ph-weiter" }, h("a", { class: "btn btn-ghost pb-umrandet pe-btn", href: P.adresse("hilfe", naechstes.id), "data-k": "hilfe-weiter" }, h("span", null, t("hilfe.weiter", { t: naechstes.titel })), icon("arrow-right"))) : null
        ];
      }
      var kapitelNav = h("nav", { class: "ph-kapitelliste", id: "ph-kapitelliste", "aria-label": t("hilfe.themen") }, liste.map(function (x) {
        var an = !q && x === k;
        return h("a", { class: "ph-kapitel-eintrag", href: P.adresse("hilfe", x.id), "aria-current": an ? "page" : null, "data-k": "hilfe-kapitel-" + x.id,
          // Schmal klappt die Liste nach der Wahl zu; der Fokus geht an ihren Knopf zurück.
          onClick: function () { suche.q = ""; if (suche.auf) { suche.auf = false; B.fokus("hilfe-liste-knopf"); } P.planen(); } }, icon(SYMBOLE[x.id] || "info"), h("span", null, x.titel));
      }));
      var sucheFeld = h("label", { class: "ph-suche" }, icon("magnifying-glass"),
        h("input", { type: "search", "data-k": "hilfe-suche", value: suche.q, placeholder: t("hilfe.suchen"), "aria-label": t("hilfe.suchenAria"),
          // Schmal weicht die aufgeklappte Liste den Treffern.
          onInput: function (e) { suche.q = e.target.value; suche.auf = false; P.planen(); },
          onKeydown: function (e) { if (e.key === "Escape" && suche.q) { e.stopPropagation(); suche.q = ""; P.planen(); } } }),
        suche.q ? h("button", { class: "btn btn-ghost btn-icon ph-leeren", type: "button", title: t("hilfe.leeren"), "aria-label": t("hilfe.leeren"), "data-k": "hilfe-suche-leeren", onClick: function () { suche.q = ""; P.planen(); B.fokus("hilfe-suche"); } }, icon("x")) : null);
      var listeKnopf = B.knopf({ icon: "list-bullets", text: t("hilfe.kapitel"), k: "hilfe-liste-knopf", klasse: "pb-umrandet ph-liste-knopf", offen: suche.auf, onClick: function () { suche.auf = !suche.auf; P.planen(); } });
      listeKnopf.setAttribute("aria-controls", "ph-kapitelliste");
      return B.seite({ titelOben: true,
        scroll: "hilfe",
        inhaltAttr: { class: "ph-inhalt" },
        inhalt: h("div", { class: "ph-teile" },
          h("div", { class: "ph-leiste", "data-auf": suche.auf ? "1" : null, onKeydown: function (e) { if (e.key === "Escape" && suche.auf) { e.stopPropagation(); suche.auf = false; P.planen(); B.fokus("hilfe-liste-knopf"); } } },
            h("div", { class: "ph-leiste-kopf" }, sucheFeld, listeKnopf), kapitelNav),
          h("div", { class: "ph-spalte" }, inhalt))
      });
    }
  });
})();
