/* Publisher · Dokumente öffnen (Word, LibreOffice, RTF): aus dem Programm („Dokument öffnen …“ unter
 * „Mehr“ im Editor) oder vom System übergeben („Öffnen mit“, Doppelklick, wenn Publisher das Programm
 * für Word-Dokumente ist).
 *
 * Jedes Dokument wird ein Text und steht danach im Editor. Dann fragt genau ein Fenster, ob das
 * Original auch in die Bibliothek soll; was nicht mitkam, steht im selben Fenster. Kennt Publisher die
 * Datei schon, öffnet es den vorhandenen Text und fragt nicht noch einmal. Die Oberfläche bekommt nie
 * einen Pfad, nur den Dateinamen und eine Nummer (docs/SICHERHEIT.md 10).
 *
 * Ob etwas wartet, sagt der Stand der Werkstatt (`dokumenteWartend`: beim Start und bei jeder Rückkehr
 * ins Fenster, seiten/werkstatt.js) oder die Hülle mit dem Ereignis `publisher-dokumente`, wenn ein
 * zweiter Start dem laufenden Publisher Dokumente übergibt. Ohne geöffnete Website warten sie. */
(function () {
  "use strict";
  var h = P.h, t = P.t, icon = P.icon;
  P.texte("dok", {
    de: {
      titel: "Auch in die Bibliothek aufnehmen?",
      eins: "„{x}“ ist jetzt ein Text in Publisher. Die Datei selbst bleibt unverändert. Möchtest du das Original auch in die Bibliothek legen?",
      mehrere: "{n} Dokumente stehen jetzt unter „Alle Texte“. Die Dateien selbst bleiben unverändert. Möchtest du die Originale auch in die Bibliothek legen?",
      ja: "Ja, aufnehmen", nein: "Nein", aufgenommen: "Das Original liegt in der Bibliothek.", aufgenommenN: "{n} Originale liegen in der Bibliothek.",
      laeuft: "Publisher öffnet das Dokument …", schonDa: "„{x}“ war schon geöffnet. Hier ist dein Text dazu.",
      nichtTitel: "Nicht geöffnet", fehlt: "Nicht alles kam mit:", je: "„{x}“: {grund}",
      hGrafiken: "{n} Grafiken (etwa Diagramme, Formen oder Bilder in anderen Formaten). Texte zeigen PNG, JPEG, GIF und WebP.",
      hKeinBild: "„{x}“ ist kein Bild, das ein Text zeigen kann. Die Datei liegt in der Bibliothek.",
      hTabelle: "Eine Tabelle war zu groß für einen Text.", hKopfFuss: "Kopf- und Fußzeilen."
    },
    en: {
      titel: "Add to the library as well?",
      eins: "“{x}” is now a text in Publisher. The file itself stays unchanged. Would you like to put the original in the library as well?",
      mehrere: "{n} documents are now under “All texts”. The files themselves stay unchanged. Would you like to put the originals in the library as well?",
      ja: "Yes, add", nein: "No", aufgenommen: "The original is in the library.", aufgenommenN: "{n} originals are in the library.",
      laeuft: "Publisher is opening the document …", schonDa: "“{x}” was already open. Here is your text for it.",
      nichtTitel: "Not opened", fehlt: "Not everything came along:", je: "“{x}”: {grund}",
      hGrafiken: "{n} graphics (such as charts, shapes or images in other formats). Texts show PNG, JPEG, GIF and WebP.",
      hKeinBild: "“{x}” is not an image a text can show. The file is in the library.",
      hTabelle: "A table was too large for a text.", hKopfFuss: "Headers and footers."
    },
    fr: {
      titel: "Ajouter aussi à la bibliothèque ?",
      eins: "« {x} » est maintenant un texte dans Publisher. Le fichier lui-même reste inchangé. Veux-tu aussi placer l’original dans la bibliothèque ?",
      mehrere: "{n} documents se trouvent maintenant sous « Tous les textes ». Les fichiers eux-mêmes restent inchangés. Veux-tu aussi placer les originaux dans la bibliothèque ?",
      ja: "Oui, ajouter", nein: "Non", aufgenommen: "L’original est dans la bibliothèque.", aufgenommenN: "{n} originaux sont dans la bibliothèque.",
      laeuft: "Publisher ouvre le document …", schonDa: "« {x} » était déjà ouvert. Voici ton texte.",
      nichtTitel: "Non ouvert", fehlt: "Tout n’a pas été repris :", je: "« {x} » : {grund}",
      hGrafiken: "{n} graphiques (diagrammes, formes ou images d’autres formats). Les textes affichent PNG, JPEG, GIF et WebP.",
      hKeinBild: "« {x} » n’est pas une image qu’un texte peut afficher. Le fichier est dans la bibliothèque.",
      hTabelle: "Un tableau était trop grand pour un texte.", hKopfFuss: "Les en-têtes et pieds de page."
    },
    es: {
      titel: "¿Añadir también a la biblioteca?",
      eins: "«{x}» es ahora un texto en Publisher. El archivo en sí no cambia. ¿Quieres poner también el original en la biblioteca?",
      mehrere: "{n} documentos están ahora en «Todos los textos». Los archivos en sí no cambian. ¿Quieres poner también los originales en la biblioteca?",
      ja: "Sí, añadir", nein: "No", aufgenommen: "El original está en la biblioteca.", aufgenommenN: "{n} originales están en la biblioteca.",
      laeuft: "Publisher está abriendo el documento …", schonDa: "«{x}» ya estaba abierto. Aquí está tu texto.",
      nichtTitel: "No abierto", fehlt: "No todo se transfirió:", je: "«{x}»: {grund}",
      hGrafiken: "{n} gráficos (como diagramas, formas o imágenes en otros formatos). Los textos muestran PNG, JPEG, GIF y WebP.",
      hKeinBild: "«{x}» no es una imagen que un texto pueda mostrar. El archivo está en la biblioteca.",
      hTabelle: "Una tabla era demasiado grande para un texto.", hKopfFuss: "Encabezados y pies de página."
    }
  });

  /** Die offene Frage: {neu, fehler}, je die Antworten des Kerns. */
  var frage = null, laeuft = false, nochmal = false, gestartet = false;
  /** Dateiname je Text, der in dieser Sitzung aus einem Dokument kam (app/schliessen.js). */
  var dateien = {};

  function hinweisText(x) {
    if (x.code === "grafiken") return t("dok.hGrafiken", { n: x.anzahl });
    if (x.code === "kein_bild") return t("dok.hKeinBild", { x: x.name });
    if (x.code === "bild_fehler") return t("dok.je", { x: x.name, grund: x.text || "" });
    if (x.code === "tabelle_zu_gross") return t("dok.hTabelle");
    if (x.code === "kopf_fuss") return t("dok.hKopfFuss");
    return String(x.code || x);
  }

  /** Zeigt geöffnete Dokumente (Antworten des Kerns): den ersten Text im Editor, dann die Frage. */
  function zeigen(liste) {
    var texte = liste.filter(function (r) { return r.id; }), neu = texte.filter(function (r) { return !r.schonDa; }), fehler = liste.filter(function (r) { return r.fehler; });
    if (!liste.length) return;
    texte.forEach(function (r) { dateien[r.id] = r.name; });
    if (texte.length) {
      B.neuLaden("texte");
      // Ein Dokument zeigt sich wie in Word in Seiten, solange niemand selbst eine Ansicht gewählt hat.
      if (!P.editor.merkLesen("ansicht", "")) P.editor.merken("ansicht", "einzeln");
      P.navigiere("text", texte[0].id);
    }
    if (!neu.length && fehler.length < 2) {
      if (fehler.length) B.toast(t("dok.je", { x: fehler[0].name, grund: fehler[0].fehler }), null, true);
      else B.toast(t("dok.schonDa", { x: texte[0].name }));
      return;
    }
    // Kommen Dokumente dazu, während die Frage offen ist, gilt sie für alle.
    frage = { neu: (frage ? frage.neu : []).concat(neu), fehler: (frage ? frage.fehler : []).concat(fehler) };
    P.setze({ toast: null });
  }

  /** Öffnet der Reihe nach, was das System übergeben hat. */
  function abholen() {
    var w = P.zustand.werkstatt;
    if (laeuft || !gestartet || !w || !w.offen) { nochmal = true; return; }
    laeuft = true; nochmal = false;
    var liste = [], uhr = setTimeout(function () { B.toast(t("dok.laeuft")); }, 800);
    function weiter() {
      return Verbindung.werkstatt("werkstatt_dokument_von_aussen", {}).then(function (r) { if (r && r.name) { liste.push(r); return weiter(); } });
    }
    function fertig(f) {
      clearTimeout(uhr); laeuft = false;
      zeigen(liste);
      if (f) B.fehlerToast(f);
      if (nochmal) abholen();
    }
    weiter().then(function () { fertig(null); }, fertig);
  }

  function aufnehmen() {
    var nummern = frage.neu.map(function (r) { return r.original; });
    frage = null; P.planen();
    Verbindung.werkstatt("werkstatt_dokument_in_bibliothek", { originale: nummern }).then(function (r) {
      var f = (r.fehler || [])[0];
      if (f) B.toast(t("dok.je", { x: f.name, grund: f.text }), null, true);
      else B.toast(r.hochgeladen > 1 ? t("dok.aufgenommenN", { n: r.hochgeladen }) : t("dok.aufgenommen"));
    }, B.fehlerToast);
  }

  function fenster() {
    if (!frage) return null;
    function zu() { frage = null; P.planen(); }
    var n = frage.neu.length, l = [];
    // Was nicht mitkam, und was nicht aufging; der Dateiname steht davor, sobald es mehrere sind.
    frage.neu.forEach(function (r) { (r.hinweise || []).forEach(function (x) { l.push(n > 1 ? t("dok.je", { x: r.name, grund: hinweisText(x) }) : hinweisText(x)); }); });
    frage.fehler.forEach(function (r) { l.push(t("dok.je", { x: r.name, grund: r.fehler })); });
    return B.fenster({ k: "dok-frage", titel: t(n ? "dok.titel" : "dok.nichtTitel"), icon: n ? "folder-plus" : "warning-circle", breite: "520px", onSchliessen: zu,
      beschreibung: n ? t(n > 1 ? "dok.mehrere" : "dok.eins", { x: n ? frage.neu[0].name : "", n: n }) : null,
      inhalt: l.length ? [n ? h("p", { class: "ta-satz" }, t("dok.fehlt")) : null, h("ul", { class: "ta-dok-hinweise", "data-k": "dok-hinweise" }, l.map(function (x) { return h("li", null, x); }))] : null,
      fuss: n ? [h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "dok-nein", onClick: zu }, t("dok.nein")),
        h("button", { class: "btn btn-primary", type: "button", "data-k": "dok-ja", "data-autofokus": "dok-ja", onClick: aufnehmen }, icon("check"), t("dok.ja"))] : null });
  }

  window.addEventListener("publisher-dokumente", abholen);
  P.dokumente = {
    /** Die Oberfläche steht, eine Website ist offen (rahmen.js). */
    starten: function (w) { gestartet = true; if (nochmal || (w && w.dokumenteWartend)) abholen(); },
    abholen: abholen, fenster: fenster,
    datei: function (id) { return dateien[id] || null; },
    /** „Dokument öffnen …“: der Dialog des Systems. Den Fehler (etwa im Browser) zeigt der Aufrufer. */
    waehlen: function () { return Verbindung.werkstatt("werkstatt_dokument_oeffnen", {}).then(function (r) { if (r && r.id) zeigen([r]); }); }
  };
})();
