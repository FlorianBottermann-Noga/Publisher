/* Publisher · Medientypfilter (ab 0.1.7) der Bibliothek.
 *
 * Gruppen wie im Server (src/medien/erkennen.rs, typgruppe): alle, bild, pdf, audio,
 * video, dokument (Text, Markdown, CSV, Office, OpenDocument, EPUB), sonstige (ZIP und
 * nicht Erkanntes). Zugeordnet wird nach dem Typ, den der Server am Inhalt erkannt hat,
 * nie nach der Endung. Gefiltert wird im Server: bibliothek_liste {typgruppe, …}; jede Datei
 * nennt `typgruppe`.
 * Unbekannte Gruppen lehnt der Server mit 422 ab.
 *
 * P.medienFilter:
 *   GRUPPEN                     die Gruppen in der Reihenfolge der Auswahl
 *   lesen(bereich) / merken(bereich, gruppe)
 *                               die Wahl für diese Sitzung (sessionStorage
 *                               „publisher.medientyp.<bereich>“; ohne Speicher gilt „alle“)
 *   argument(gruppe)            {typgruppe} für Befehle, leer für „alle“
 *   leer({k, onZuruecksetzen})  Hinweis bei null Treffern mit „Filter zurücksetzen“ */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;
  var GRUPPEN = ["alle", "bild", "pdf", "audio", "video", "dokument", "sonstige"];

  P.texte("mtf", {
    de: {
      typ: "Medientyp", alle: "Alle Medien", bild: "Bilder", pdf: "PDFs", audio: "Audio", video: "Video", dokument: "Weitere Dokumente", sonstige: "Sonstige Dateien",
      zuruecksetzen: "Filter zurücksetzen", keine: "Keine Medien gefunden, die den Filtern entsprechen."
    },
    en: {
      typ: "Media type", alle: "All media", bild: "Images", pdf: "PDFs", audio: "Audio", video: "Video", dokument: "Other documents", sonstige: "Other files",
      zuruecksetzen: "Reset filters", keine: "No media found matching the filters."
    },
    fr: {
      typ: "Type de média", alle: "Tous les médias", bild: "Images", pdf: "PDF", audio: "Audio", video: "Vidéo", dokument: "Autres documents", sonstige: "Autres fichiers",
      zuruecksetzen: "Réinitialiser les filtres", keine: "Aucun média ne correspond aux filtres."
    },
    es: {
      typ: "Tipo de medio", alle: "Todos los medios", bild: "Imágenes", pdf: "PDF", audio: "Audio", video: "Vídeo", dokument: "Otros documentos", sonstige: "Otros archivos",
      zuruecksetzen: "Restablecer filtros", keine: "No se encontraron medios que coincidan con los filtros."
    }
  });

  P.stil("medienfilter", [
    ".mtf-leer { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; padding: 20px; border: 1px dashed var(--pub-border); border-radius: var(--radius-md); background: var(--pub-canvas); }",
    ".mtf-leer > p { margin: 0; display: flex; align-items: flex-start; gap: 8px; font-size: 15px; line-height: 1.5; color: var(--pub-text); }",
    ".mtf-leer > p > i { flex: none; font-size: 18px; margin-top: 2px; color: var(--pub-accent); }"
  ].join("\n"));

  function schluessel(bereich) { return "publisher.medientyp." + bereich; }
  function lesen(bereich) {
    var v = null;
    try { v = sessionStorage.getItem(schluessel(bereich)); } catch (e) {}
    return GRUPPEN.indexOf(v) >= 0 ? v : "alle";
  }
  function merken(bereich, g) {
    try { if (g && g !== "alle") sessionStorage.setItem(schluessel(bereich), g); else sessionStorage.removeItem(schluessel(bereich)); } catch (e) {}
  }
  function argument(g) { return g && g !== "alle" ? { typgruppe: g } : {}; }

  function leer(o) {
    return h("div", { class: "mtf-leer", role: "status" },
      h("p", null, icon("funnel-simple"), h("span", null, t("mtf.keine"))),
      B.knopf({ icon: "arrow-counter-clockwise", text: t("mtf.zuruecksetzen"), k: o.k, onClick: o.onZuruecksetzen }));
  }

  P.medienFilter = { GRUPPEN: GRUPPEN, lesen: lesen, merken: merken, argument: argument, leer: leer };
})();
