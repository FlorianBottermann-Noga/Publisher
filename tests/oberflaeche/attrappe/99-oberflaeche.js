/* Attrappe: was sich die Oberfläche selbst merkt. Ohne Konten (docs/UMBAU.md, E4) hält das der Browser,
 * nicht der Kern: gemerkte Ansichten (app/ansichten.js, „publisher.ansichten“), zuletzt geöffnete Texte
 * („publisher.offeneTexte“), die zuletzt besuchten Bereiche der Suche („publisher.suche.…“), eingeklappte
 * Teile der Angaben und das Angebot der Gliederung im Editor („publisher.editor.angaben.…“, ab 1.0.0).
 * ?neu setzt mit den Beispieldaten auch diese Werte zurück, damit jeder Ablauf vom selben Stand ausgeht.
 * Sprache der Oberfläche und Breite der Seitenleiste bleiben. */
(function () {
  "use strict";
  if (!/[?&]neu\b/.test(location.search)) return;
  var VORSILBEN = ["publisher.ansichten", "publisher.offeneTexte", "publisher.suche.", "publisher.editor.angaben.", "publisher.editor.gliederungAngebot"];
  try {
    for (var i = localStorage.length - 1; i >= 0; i--) {
      var k = localStorage.key(i);
      if (k && VORSILBEN.some(function (v) { return k.indexOf(v) === 0; })) localStorage.removeItem(k);
    }
  } catch (e) { /* ohne localStorage gibt es nichts zurückzusetzen */ }
})();
