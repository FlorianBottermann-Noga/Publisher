/* Publisher · gemerkte Ansichten (ab 0.25.0, docs/ENTWURF-0.25.0.md E11).
 *
 * Sortierung und Ansicht einzelner Seiten (etwa Alle Texte `texte`) merkt sich die
 * Oberfläche je Website (localStorage „publisher.ansichten@<kennung>“, P.jeWebsite; docs/UMBAU.md
 * 12.1). Die Werkstatt ist ein Einzelplatz ohne Konten (E4); der Kern kennt keine Ansichten. Nach einem
 * Wechsel der Website lädt die Oberfläche neu, der Zwischenspeicher gilt also immer für eine Website.
 *
 *   P.ansicht.lesen(seite) → {sortierung?, richtung?, ansicht?} (leer: die Vorgaben der Seite)
 *   P.ansicht.setzen(seite, werte | null) merkt sofort (null vergisst) */
(function () {
  "use strict";
  var SCHLUESSEL = "publisher.ansichten";
  var werte = null;

  function sauber(o) { return o && typeof o === "object" && !Array.isArray(o) ? o : {}; }
  function alle() {
    if (werte) return werte;
    var w = null;
    try { w = JSON.parse(localStorage.getItem(P.jeWebsite(SCHLUESSEL)) || "null"); } catch (e) { w = null; }
    werte = sauber(w);
    return werte;
  }
  function sichern() { try { localStorage.setItem(P.jeWebsite(SCHLUESSEL), JSON.stringify(werte)); } catch (e) {} }

  P.ansicht = {
    lesen: function (seite) { return Object.assign({}, sauber(alle()[seite])); },
    setzen: function (seite, w) {
      var l = alle(), neu = {};
      Object.keys(sauber(w)).forEach(function (k) { if (typeof w[k] === "string") neu[k] = w[k]; });
      if (Object.keys(neu).length) l[seite] = neu; else delete l[seite];
      sichern();
      P.planen();
    }
  };
})();
