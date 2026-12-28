/* Attrappe: Beispieltexte (erfundene Beispieldaten). Die Befehle stehen in 04-inhalte.js.
 *
 * Der Haupttext „Stadtklima im Quartier“ (t-stadtklima) ist das
 * Beispielmanuskript aus dem Design (Blöcke b01–b11), anonymisiert: keine
 * echte Stadt, keine echten Personen oder Einrichtungen. */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;

  function b(id, art, text, daten) { return { id: id, art: art, text: text, daten: daten || {} }; }
  function klon(x) { return JSON.parse(JSON.stringify(x)); }
  function woerter(bl) { return bl.reduce(function (n, x) { return n + String(x.text || "").split(/\s+/).filter(Boolean).length; }, 0); }

  var STADTKLIMA = [
    b("b01", "ueberschrift", "1 Einleitung", { ebene: 2 }),
    b("b02", "absatz", "Städte speichern tagsüber Wärme in Gebäuden und versiegelten Flächen und geben sie nachts nur langsam ab. Diese städtische Wärmeinsel ist nach Muster (1982) vor allem ein nächtliches Phänomen."),
    b("b03", "absatz", "Im Untersuchungsgebiet lag die mittlere nächtliche Temperaturdifferenz zwischen Innenstadt und Umland im Juli 2026 bei 4,8 K. In einzelnen Strahlungsnächten wurden Differenzen von über 7 K gemessen."),
    b("b04", "ueberschrift", "2 Messkampagne", { ebene: 2 }),
    b("b05", "absatz", "Von Juni bis September 2026 zeichneten vierzehn stationäre Sensoren Lufttemperatur und Feuchte im Zehn-Minuten-Takt auf. Ergänzend fanden mobile Messfahrten statt."),
    b("b06", "absatz", "Mobile Messungen liefern dabei grundsätzlich genauere Ergebnisse als stationäre Netze."),
    b("b07", "ueberschrift", "3 Ergebnisse", { ebene: 2 }),
    b("b08", "absatz", "Parks mit mehr als zwei Hektar Fläche kühlten in den Messnächten deutlich schneller ab als dicht bebaute Quartiere. Im Stadtpark lag die Temperatur gegen 4 Uhr im Mittel 3,1 K unter dem Wert am Marktplatz."),
    b("b09", "absatz", "Anwohnerinnen und Anwohner der Bahnhofstraße beschrieben die Nächte im Juli als „kaum erträglich“; mehrere gaben an, die Fenster nachts geschlossen zu halten."),
    b("b10", "ueberschrift", "4 Diskussion", { ebene: 2 }),
    b("b11", "absatz", "Die Ergebnisse legen nahe, dass zusätzliche Grünflächen die nächtliche Überwärmung in dicht bebauten Quartieren spürbar verringern können.")
  ];

  /** Frühere Fassungen: Rev. 44 nannte noch dreizehn Sensoren, Rev. 46 endete vor der Diskussion. */
  function versionen() {
    function v(rev, zeit, bl) { return { revision: rev, gespeichert: zeit, woerter: woerter(bl), titel: "Stadtklima im Quartier", bloecke: klon(bl) }; }
    var r44 = klon(STADTKLIMA).filter(function (x) { return ["b10", "b11"].indexOf(x.id) < 0; });
    r44.forEach(function (x) { if (x.id === "b05") x.text = x.text.replace("vierzehn", "dreizehn"); });
    var r46 = klon(STADTKLIMA).filter(function (x) { return x.id !== "b11"; });
    var r47 = klon(STADTKLIMA);
    r47.forEach(function (x) { if (x.id === "b05") x.text = "Von Juni bis September 2026 zeichneten vierzehn stationäre Sensoren Lufttemperatur und Feuchte auf. Ergänzend fanden mobile Messfahrten statt."; });
    return [v(48, "2026-10-29T07:42:00", STADTKLIMA), v(47, "2026-10-29T07:38:00", r47), v(46, "2026-10-28T23:58:00", r46), v(45, "2026-10-28T22:10:00", r46), v(44, "2026-10-28T21:47:00", r44)];
  }

  A.saat("texte", function (z) {
    if (z.frisch) return [];
    function t(id, titel, beschreibung, kats, rev, geaendert, bloecke, vers) {
      return { id: id, titel: titel, beschreibung: beschreibung, kategorien: kats, revision: rev, erstellt: "2026-09-01T09:00:00", geaendert: geaendert, veroeffentlicht: false, bloecke: bloecke, versionen: vers || [{ revision: rev, gespeichert: geaendert, woerter: woerter(bloecke), titel: titel, bloecke: klon(bloecke) }] };
    }
    return [
      t("t-stadtklima", "Stadtklima im Quartier", "Nächtliche Wärmeinseln in der Innenstadt", ["k-fach"], 48, "2026-10-29T07:42:00", klon(STADTKLIMA), versionen()),
      t("t-antrag", "Förderantrag 2027", "Anschlussfinanzierung Messnetz", ["k-antrag"], 31, "2026-10-11T10:00:00", [
        b("a1", "ueberschrift", "1 Ziel des Vorhabens", { ebene: 2 }),
        b("a2", "absatz", "Das Messnetz aus vierzehn Stationen soll ab 2027 dauerhaft betrieben und um fünf Standorte in Randlagen ergänzt werden."),
        b("a3", "ueberschrift", "2 Arbeitsprogramm", { ebene: 2 }),
        b("a4", "schritte", "Stationen warten und kalibrieren\nDaten offen bereitstellen\nErgebnisse mit der Stadtverwaltung abstimmen")
      ]),
      t("t-seminar", "Seminar Stadtökologie", "Reader Wintersemester 2026/27", ["k-lehre"], 12, "2026-10-27T10:00:00", [
        b("s1", "ueberschrift", "Sitzung 1: Stadt als Ökosystem", { ebene: 2 }),
        b("s2", "absatz", "Gliederung folgt. Die Texte zur ersten Sitzung liegen im Projektordner."),
        b("s3", "infokasten", "Leseauftrag: Reader S. 1–34, besonders die Abschnitte zur Kühlwirkung innerstädtischer Parks.")
      ]),
      t("t-hofgruen", "Höfe, die kühlen", "Reportage aus drei Innenhöfen im Quartier", ["k-essay"], 9, "2026-11-02T16:20:00", [
        b("hg1", "absatz", "Im Hof hinter der Bäckerei stehen seit dem Frühjahr vier Hochbeete und ein Ahorn. Die Nachbarschaft hat sie selbst gepflanzt."),
        b("hg2", "absatz", "„Abends sitzen wir jetzt draußen“, sagt eine Bewohnerin. Messungen bestätigen den Eindruck: Der Hof kühlt schneller ab als die Straße davor.")
      ]),
      t("t-glossar", "Glossar Stadtklima", "Begriffe von Albedo bis Wärmeinsel", ["k-lehre"], 4, "2026-11-01T11:05:00", [
        b("gl1", "ueberschrift", "Albedo", { ebene: 2 }),
        b("gl2", "absatz", "Anteil des Sonnenlichts, den eine Fläche zurückwirft. Helle Dächer haben eine hohe Albedo.")
      ]),
      t("t-newsletter", "Newsletter November", "Neues aus dem Messnetz", ["k-news"], 6, "2026-10-30T09:40:00", [
        b("nl1", "absatz", "Diesen Monat: zwei neue Stationen, ein Rückblick auf den Sommer und ein Termin für die nächste Führung."),
        b("nl2", "abbildung", "Das Messnetz mit vierzehn Stationen", { medien: "m-karte" })
      ]),
      t("t-entwurf-jo", "Notizen zur Lesung", "Privater Entwurf", [], 2, "2026-10-26T20:10:00", [
        b("jo1", "absatz", "Fragen für das Gespräch nach der Lesung sammeln.")
      ])
    ];
  });
})();
