/* Publisher · Vor dem Schließen: „Änderungen speichern?“ (ab 1.4.0).
 *
 * Publisher sichert Texte nebenher, damit ein Absturz nichts kostet. Ob die Änderungen gelten, entscheidet
 * aber die Person: mit „Speichern“ im Editor, mit „Veröffentlichen“ oder hier. Gefragt wird, bevor die
 * Arbeit an den Texten endet: Das Fenster schließt, „Publisher beenden“ im Infobereich, ein Update startet
 * neu, eine andere Website geht auf. Ist nichts offen, geschieht es ohne Frage.
 *
 * Die Hülle hält das Schließen an und meldet sich mit dem Ereignis `publisher-schliessen` (fester Satz,
 * werkstatt/src/main.rs); die Antworten gehen mit `werkstatt_schliessen {antwort}` zurück: `angekommen`
 * sofort (sonst schließt sie nach einigen Sekunden ohne Frage), `fragt`, wenn das Fenster hier steht, und am
 * Ende `ja` oder `nein`. Welche Texte offen sind, weiß der Editor (P.texteOffen, seiten/text.js). */
(function () {
  "use strict";
  var h = P.h, t = P.t, icon = P.icon;
  P.texte("schluss", {
    de: {
      titel: "Änderungen speichern?", eins: "Du hast „{x}“ geändert und noch nicht gespeichert.", mehrere: "Das hast du geändert und noch nicht gespeichert:",
      ohne: "Ohne Speichern gilt wieder der Stand von vorher. Deine Änderungen findest du dann noch unter „Mehr › Versionen“.",
      neu: "Ohne Speichern kommt der neue Text in den Papierkorb.", ohneMehrere: "Ohne Speichern gilt wieder der Stand von vorher (Änderungen dann unter „Mehr › Versionen“), und neue Texte kommen in den Papierkorb.",
      datei: "Die Datei „{x}“ selbst ändert Publisher nicht. Eine neue Word-Datei bekommst du mit „Exportieren › Als Word speichern …“.",
      speichern: "Speichern", nicht: "Nicht speichern", abbrechen: "Abbrechen", angaben: "Angaben der Website", feld: "Ein Feld unter Website › Angaben lässt sich so nicht speichern.", haengt: "Das Speichern antwortet nicht.", fehler: "Das hat nicht geklappt: {grund}", trotzdem: "Ohne Speichern schließen"
    },
    en: {
      titel: "Save changes?", eins: "You have changed “{x}” and not saved it yet.", mehrere: "You have changed these and not saved them yet:",
      ohne: "Without saving, the previous state applies again. You can then still find your changes under “More › Versions”.",
      neu: "Without saving, the new text goes to the trash.", ohneMehrere: "Without saving, the previous state applies again (changes are then under “More › Versions”), and new texts go to the trash.",
      datei: "Publisher does not change the file “{x}” itself. For a new Word file, use “Export › Save as Word …”.",
      speichern: "Save", nicht: "Don’t save", abbrechen: "Cancel", angaben: "Website details", feld: "A field under Website › Details cannot be saved like this.", haengt: "Saving does not respond.", fehler: "That did not work: {grund}", trotzdem: "Close without saving"
    },
    fr: {
      titel: "Enregistrer les modifications ?", eins: "Tu as modifié « {x} » sans l’enregistrer.", mehrere: "Tu as modifié ceci sans l’enregistrer :",
      ohne: "Sans enregistrement, l’état précédent s’applique à nouveau. Tu retrouves alors tes modifications sous « Plus › Versions ».",
      neu: "Sans enregistrement, le nouveau texte va dans la corbeille.", ohneMehrere: "Sans enregistrement, l’état précédent s’applique à nouveau (modifications sous « Plus › Versions ») et les nouveaux textes vont dans la corbeille.",
      datei: "Publisher ne modifie pas le fichier « {x} » lui-même. Pour un nouveau fichier Word, utilise « Exporter › Enregistrer au format Word … ».",
      speichern: "Enregistrer", nicht: "Ne pas enregistrer", abbrechen: "Annuler", angaben: "Informations du site", feld: "Un champ sous Site web › Informations ne peut pas être enregistré ainsi.", haengt: "L’enregistrement ne répond pas.", fehler: "Cela n’a pas fonctionné : {grund}", trotzdem: "Fermer sans enregistrer"
    },
    es: {
      titel: "¿Guardar los cambios?", eins: "Has cambiado «{x}» y aún no lo has guardado.", mehrere: "Has cambiado esto y aún no lo has guardado:",
      ohne: "Sin guardar, vuelve a valer el estado anterior. Tus cambios siguen entonces en «Más › Versiones».",
      neu: "Sin guardar, el texto nuevo va a la papelera.", ohneMehrere: "Sin guardar, vuelve a valer el estado anterior (los cambios siguen en «Más › Versiones») y los textos nuevos van a la papelera.",
      datei: "Publisher no cambia el archivo «{x}» en sí. Para un nuevo archivo de Word, usa «Exportar › Guardar como Word …».",
      speichern: "Guardar", nicht: "No guardar", abbrechen: "Cancelar", angaben: "Datos del sitio", feld: "Un campo en Sitio web › Datos no se puede guardar así.", haengt: "El guardado no responde.", fehler: "No ha funcionado: {grund}", trotzdem: "Cerrar sin guardar"
    }
  });

  /** Die offene Frage: {texte: [{id, titel, neu}], angaben, laeuft, fehler, trotzdem, wartend: [Antwortende]}. */
  var F = null, sucht = null;

  /** Merkt sich Fokus und Schreibmarke; die Antwort stellt beides wieder her. */
  var zurueck = null;
  function stelle() {
    var el = document.activeElement, s = getSelection(), r = s.rangeCount ? s.getRangeAt(0).cloneRange() : null;
    if (!el || el === document.body) return null;
    return function () {
      if (!el.isConnected) return;
      el.focus({ preventScroll: true });
      if (r && el.contains(r.startContainer) && el.contains(r.endContainer)) { s.removeAllRanges(); s.addRange(r); }
    };
  }

  /** Was offen ist; die Felder der Website schicken sich dabei selbst ab. Hängt das Speichern, steht die Frage
   *  nach FRIST trotzdem da: Das Fenster muss sich immer schließen lassen. */
  var FRIST = 3000;
  function mitFrist(p) { return Promise.race([p, new Promise(function (_, nein) { setTimeout(function () { nein({ code: "haengt" }); }, FRIST); })]); }
  function offen() {
    var angaben = P.websiteAngaben ? mitFrist(P.websiteAngaben.sichern()).catch(function () { /* steht unten als offen da */ }) : Promise.resolve();
    return angaben.then(function () { return P.texteOffen ? P.texteOffen.liste(FRIST) : []; }).then(function (l) {
      return { texte: l, angaben: !!(P.websiteAngaben && P.websiteAngaben.offen()) };
    });
  }
  /** Fragt, wenn etwas offen ist. Erfüllt sich mit `true` (es kann weitergehen) oder `false` (die Person bleibt).
   *  `gezeigt` wird gerufen, sobald das Fenster steht. Eine zweite Bitte hängt sich an die offene Frage. */
  function fragen(gezeigt) {
    if (F) { if (gezeigt) gezeigt(); return new Promise(function (ja) { F.wartend.push(ja); }); }
    if (!sucht) sucht = offen().then(function (o) { sucht = null; return o; }, function (f) { sucht = null; throw f; });
    return sucht.then(function (o) {
      if (!o.texte.length && !o.angaben) return true;
      if (!F) { zurueck = stelle(); F = { texte: o.texte, angaben: o.angaben, laeuft: false, fehler: null, trotzdem: false, wartend: [] }; P.planen(); B.fokus("schluss-ja"); }
      if (gezeigt) gezeigt();
      return new Promise(function (ja) { F.wartend.push(ja); });
    });
  }
  function antworten(ja) {
    var w = F.wartend, z = zurueck; F = null; zurueck = null; P.planen();
    // Wer bleibt, schreibt weiter, wo die Schreibmarke stand.
    P.danach(function () { if (z) z(); }, true);
    w.forEach(function (x) { x(ja); });
  }
  function ids() { return F.texte.map(function (x) { return x.id; }); }
  function speichern() {
    if (F.laeuft) return;
    F.laeuft = true; F.fehler = null; P.planen();
    mitFrist(P.texteOffen.speichern(ids())).then(function () { return offen(); }).then(function (o) {
      if (!F) return;
      // Was sich nicht speichern ließ, steht weiter da.
      if (!o.texte.length && !o.angaben) { antworten(true); return; }
      F.texte = o.texte; F.angaben = o.angaben; F.laeuft = false; F.fehler = o.angaben ? t("schluss.feld") : null; P.planen();
    }).catch(function (f) { misslungen(f, false); });
  }
  function nicht() {
    if (F.laeuft) return;
    if (F.trotzdem) { antworten(true); return; }
    F.laeuft = true; F.fehler = null; P.planen();
    mitFrist(P.texteOffen.verwerfen(ids())).then(function () { if (F.angaben) P.websiteAngaben.verwerfen(); antworten(true); }).catch(function (f) { misslungen(f, true); });
  }
  function misslungen(f, trotzdem) {
    if (!F) return;
    F.laeuft = false; F.trotzdem = trotzdem; F.fehler = f && f.code === "konflikt" ? t("text.konfliktTitel") : f && f.code === "haengt" ? t("schluss.haengt") : B.fehlerText(f); P.planen();
  }

  function fenster() {
    if (!F) return null;
    var namen = F.texte.map(function (x) { return x.titel; }).concat(F.angaben ? [t("schluss.angaben")] : []), eins = namen.length === 1;
    var neue = F.texte.filter(function (x) { return x.neu; }).length, datei = F.texte.map(function (x) { return P.dokumente.datei(x.id); }).filter(Boolean)[0];
    var folge = !F.texte.length ? null : t(!neue ? "schluss.ohne" : neue === F.texte.length ? "schluss.neu" : "schluss.ohneMehrere");
    return B.fenster({ k: "schluss", titel: t("schluss.titel"), icon: "floppy-disk", breite: "520px", onSchliessen: function () { if (!F.laeuft) antworten(false); },
      beschreibung: eins ? t("schluss.eins", { x: namen[0] }) : t("schluss.mehrere"),
      inhalt: [eins ? null : h("ul", { class: "ta-dok-hinweise", "data-k": "schluss-liste" }, namen.map(function (x) { return h("li", null, x); })),
        folge ? h("p", { class: "ta-satz" }, folge) : null,
        datei ? h("p", { class: "ta-satz", "data-k": "schluss-datei" }, t("schluss.datei", { x: datei })) : null,
        F.fehler ? h("p", { class: "ta-satz", role: "alert", "data-k": "schluss-fehler" }, icon("warning-circle"), " ", t("schluss.fehler", { grund: F.fehler })) : null],
      fuss: [h("button", { class: "btn btn-ghost pe-btn", type: "button", "data-k": "schluss-abbrechen", disabled: F.laeuft, onClick: function () { antworten(false); } }, t("schluss.abbrechen")),
        h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "schluss-nein", disabled: F.laeuft, onClick: nicht }, t(F.trotzdem ? "schluss.trotzdem" : "schluss.nicht")),
        h("button", { class: "btn btn-primary", type: "button", "data-k": "schluss-ja", "data-autofokus": "schluss-ja", disabled: F.laeuft, onClick: speichern }, icon(F.laeuft ? "circle-notch" : "check"), t("schluss.speichern"))] });
  }

  // Der Reihe nach: Die nächste Antwort geht hinaus, wenn die vorige angekommen ist.
  var kette = Promise.resolve();
  function antwort(a) { kette = kette.then(function () { return Verbindung.werkstatt("werkstatt_schliessen", { antwort: a }); }).catch(function () { /* ohne Hülle wartet niemand */ }); }
  window.addEventListener("publisher-schliessen", function () {
    antwort("angekommen");
    fragen(function () { antwort("fragt"); }).then(function (ja) { antwort(ja ? "ja" : "nein"); }, function () { antwort("ja"); });
  });
  P.schluss = { fragen: fragen, fenster: fenster };
})();
