/* Test-Attrappe: Word, PDF und Drucken (werkstatt_text_speichern_als, werkstatt_text_docx_oeffnen,
 * werkstatt_text_pdf und werkstatt_drucken). Word nur mit dem Dialog des Systems (w.dialog): „Speichern
 * unter“ wählt w.dialogWahl.speichern, „Öffnen“ w.dialogWahl.docx ({titel, bloecke, hinweise}); ohne Angabe
 * bricht der Betreiber ab. Was gespeichert wurde, merkt sich w.dokument ({id, format, seite, pfad}; beim
 * PDF {id, format: "pdf", breiteMm, hoeheMm, pfad}).
 * Das PDF macht die Hülle aus dem Druckbogen der Oberfläche. Die Attrappe antwortet wie der Browser und
 * macOS mit {gespeichert: null, dialog: true} (die Oberfläche geht dann den Druckweg); mit w.pdfDirekt
 * speichert sie wie Windows und Linux direkt nach w.dialogWahl.speichern. werkstatt_drucken antwortet
 * {gedruckt: false} (die Oberfläche ruft dann window.print()), mit w.druckHuelle {gedruckt: true} wie
 * unter macOS; w.gedruckt sammelt die Aufrufe mit ihren Maßen. */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  A.werkstattBefehl("werkstatt_text_speichern_als", function (a, w) {
    if (!w.dialog) throw A.fehler("nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems.");
    if (a.format !== "docx" && a.format !== "pdf") throw A.fehler("ungueltig", "Unbekanntes Format.", { feld: "format" });
    A.befehlFn("text_lesen")({ id: a.id }, A.zustand());
    var ziel = (w.dialogWahl || {}).speichern || null;
    if (ziel) w.dokument = { id: a.id, format: a.format, seite: a.seite || null, pfad: ziel.replace(/\.[a-z]+$/i, "") + "." + a.format };
    return { gespeichert: ziel ? w.dokument.pfad : null };
  });
  function mass(a) {
    ["breiteMm", "hoeheMm"].forEach(function (k) { if (typeof a[k] !== "number" || !(a[k] >= 50 && a[k] <= 2000)) throw A.fehler("ungueltig", "Die Maße des Blatts fehlen.", { feld: k }); });
  }
  A.werkstattBefehl("werkstatt_text_pdf", function (a, w) {
    mass(a);
    A.befehlFn("text_lesen")({ id: a.id }, A.zustand());
    if (!w.pdfDirekt) return { gespeichert: null, dialog: true };
    var ziel = (w.dialogWahl || {}).speichern || null;
    if (ziel) w.dokument = { id: a.id, format: "pdf", breiteMm: a.breiteMm, hoeheMm: a.hoeheMm, pfad: ziel.replace(/\.[a-z]+$/i, "") + ".pdf" };
    return { gespeichert: ziel ? w.dokument.pfad : null };
  });
  A.werkstattBefehl("werkstatt_drucken", function (a, w) {
    if (a.breiteMm != null || a.hoeheMm != null) mass(a);
    w.gedruckt = (w.gedruckt || []).concat([{ breiteMm: a.breiteMm == null ? null : a.breiteMm, hoeheMm: a.hoeheMm == null ? null : a.hoeheMm }]);
    return { gedruckt: !!w.druckHuelle };
  });
  A.werkstattBefehl("werkstatt_text_docx_oeffnen", function (a, w) {
    if (!w.dialog) throw A.fehler("nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems.");
    var doc = (w.dialogWahl || {}).docx;
    if (!doc) return { id: null };
    var t = A.befehlFn("text_anlegen")({ titel: doc.titel, bloecke: doc.bloecke }, A.zustand());
    return { id: t.id, titel: t.titel, bilder: 0, hinweise: doc.hinweise || [] };
  });
})();
