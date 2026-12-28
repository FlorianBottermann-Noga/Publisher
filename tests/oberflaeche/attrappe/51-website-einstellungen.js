/* Attrappe: Website › Angaben, Abschnitt Website (erfundene Beispieldaten). Ergänzt 50-website.js, ohne es
 * zu ändern; die Werte liegen wie der übrige Entwurf in z.website.
 *   website_lesen → zusätzlich {sprache, beschreibung, publisherHinweis}
 *   website_grunddaten_setzen {name, sprache, adresse, beschreibung} → {name, sprache, adresse, beschreibung}
 *     (die Adresse speichert der Server als Domain ohne https://)
 * Eine Website hat genau eine Sprache (E33); Inhalte tragen keine eigene. */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  var SPRACHEN = ["de", "en", "fr", "es"];
  var FELDER = ["sprache", "beschreibung", "publisherHinweis"];

  function website(z) {
    var w = z.website || (z.website = {});
    if (w.sprache === undefined) w.sprache = "de";
    if (w.beschreibung === undefined) w.beschreibung = z.frisch ? "" : "Stadtklimaforschung im Quartier: Messnetz, Veröffentlichungen und Lehre.";
    if (w.publisherHinweis === undefined) w.publisherHinweis = true;
    return w;
  }

  // website_lesen bleibt der Befehl aus 50-website.js; hier wird nur seine Antwort ergänzt.
  var ausfuehren = A.befehl;
  A.befehl = function (name, a) {
    var p = ausfuehren.apply(A, arguments);
    if (name !== "website_lesen" || typeof a === "function") return p;
    return p.then(function (w) {
      var z = A.zustand(), e = website(z);
      if (w) FELDER.forEach(function (k) { if (w[k] === undefined) w[k] = JSON.parse(JSON.stringify(e[k])); });
      A.sichern();
      return w;
    });
  };

  A.befehl("website_grunddaten_setzen", function (a, z) {
    var w = website(z), neu = {};
    // Erst alles prüfen, dann übernehmen: Der Server ändert bei einem Fehler auch nichts.
    if (a.name != null) {
      neu.name = String(a.name).trim();
      if (!neu.name) throw A.fehler("ungueltig", "Bitte gib der Website einen Namen.");
      if (neu.name.length > 120) throw A.fehler("ungueltig", "Der Name ist zu lang (höchstens 120 Zeichen).");
    }
    if (a.sprache != null) {
      if (SPRACHEN.indexOf(a.sprache) < 0) throw A.fehler("ungueltig", "Unbekannte Sprache.");
      neu.sprache = a.sprache;
    }
    if (a.adresse != null) {
      neu.adresse = String(a.adresse).trim().replace(/^https?:\/\//i, "").replace(/\/+$/, "").toLowerCase();
      if (neu.adresse.length > 253 || !/^[a-z0-9.:-]*$/.test(neu.adresse)) throw A.fehler("ungueltig", "Bitte gib die Adresse als Domain an, z. B. beispiel.example.org.");
    }
    if (a.beschreibung != null) {
      neu.beschreibung = String(a.beschreibung).trim();
      if (neu.beschreibung.length > 500) throw A.fehler("ungueltig", "Die Beschreibung ist zu lang (höchstens 500 Zeichen).");
    }
    Object.assign(w, neu);
    return { name: w.name, sprache: w.sprache, adresse: w.adresse, beschreibung: w.beschreibung };
  });
})();
