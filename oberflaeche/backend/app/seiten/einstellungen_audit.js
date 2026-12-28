/* Publisher · Einstellungen › Über Publisher › Protokoll (src/protokoll.rs).
 *
 * Was das Programm an der geöffneten Website geändert hat: je ändernder Befehl ein Eintrag mit Zeit,
 * Name des Befehls, Objekt (nur eine Kennung) und Ergebnis, nie Inhalte. Jeder Eintrag trägt den Hash
 * seines Vorgängers; die Prüfung rechnet die Kette nach und nennt den ersten Eintrag, an dem sie
 * bricht, und vergleicht sie mit dem Stand, den der Kern im Schlüsselbund festhält (Anker). Es gibt
 * bewusst keinen Knopf, der einen Eintrag ändert oder löscht, und keine Einstellung zur Aufbewahrung:
 * Der Kern löscht Einträge nach 400 Tagen vom Anfang der Kette her. Ein Teil von „Über Publisher“
 * (P.einstellungen.teil), eingeklappt; erst das Aufklappen lädt Einträge und Prüfung.
 *
 * Befehle:
 *   protokoll_liste {vor?, anzahl?} → {eintraege: [{nummer, zeit, art, name, objekt, ergebnis:
 *     "erfolgreich"|"fehlgeschlagen", code, anfrage, vorherigerHash, eintragHash}], weitere}
 *     neueste zuerst; `vor`: nur Einträge mit kleinerer Nummer (die nächste Seite)
 *   protokoll_pruefen → {eintraege, inOrdnung, bruch, anker: {stand, nummer}} (bruch: Nummer des ersten
 *     Eintrags, an dem die Kette bricht; anker.stand: "bestaetigt", "neu", "veraltet",
 *     "nicht_pruefbar" oder "falsch", nummer: der verglichene Eintrag) */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t, E = P.einst;

  P.texte("au", {
    de: {
      titel: "Protokoll", intro: "Was Publisher an dieser Website geändert hat: jeder ändernde Befehl mit Zeit und Ergebnis, ohne Inhalte. Jeder Eintrag trägt eine Prüfsumme seines Vorgängers. Wird ein Eintrag nachträglich geändert, entfernt oder eingeschoben, bricht diese Kette, und die Prüfung findet die Stelle. Einträge bleiben 400 Tage.",
      grenze: "Den Stand der Kette hält Publisher bei jeder Prüfung und vor jeder Sicherung auch im Schlüsselbund des Systems fest. So fällt auf, wenn jemand das Protokoll in der Datenbank neu schreibt, kürzt oder durch ein älteres ersetzt. Wer auch an das Schlüsselbund kommt, kann beides ändern.",
      integritaet: "Integrität", okTitel: "Protokoll unversehrt", okText: "Alle {n} Einträge sind lückenlos verkettet.", bruchTitel: "Protokoll verändert",
      bruchText: "Die Kette bricht bei Eintrag {b}: Das Protokoll wurde außerhalb von Publisher geändert. Ab dieser Stelle sind die Einträge nicht verlässlich.",
      ankerBestaetigt: "Sie passen zum Stand im Schlüsselbund (Eintrag {a}).", ankerNeu: "Ihren Stand hält Publisher ab jetzt auch im Schlüsselbund fest.",
      ankerOffen: "Mit dem Stand im Schlüsselbund konnte Publisher sie diesmal nicht vergleichen.",
      ankerFalsch: "Das Protokoll passt nicht zum Stand im Schlüsselbund (Eintrag {a}): Einträge wurden außerhalb von Publisher entfernt oder neu geschrieben, oder die Datenbank wurde durch eine ältere ersetzt.",
      pruefen: "Jetzt prüfen", eintraege: "Einträge", leer: "Noch keine Einträge.", mehr: "Weitere laden", e_erfolgreich: "erfolgreich",
      e_fehlgeschlagen: "fehlgeschlagen", f_nr: "Nr.", f_zeit: "Zeit (UTC)", f_aktion: "Aktion", f_objekt: "Objekt", f_ergebnis: "Ergebnis",
      f_code: "Fehlercode", f_anfrage: "Anfrage", f_vorher: "Vorheriger Hash", f_hash: "Eintrag-Hash"
    },
    en: {
      titel: "Log", intro: "What Publisher changed on this website: every changing command with time and result, without content. Each entry carries a checksum of the one before it. If an entry is changed, removed or inserted afterwards, this chain breaks and the check finds the spot. Entries are kept for 400 days.",
      grenze: "At every check and before every backup, Publisher also records the state of the chain in the system keychain. That way it shows when someone rewrites the log in the database, shortens it or replaces it with an older one. Whoever can also reach the keychain can change both.",
      integritaet: "Integrity", okTitel: "Log intact", okText: "All {n} entries are chained without gaps.", bruchTitel: "Log altered",
      bruchText: "The chain breaks at entry {b}: the log was changed outside Publisher. From this point on, the entries are not reliable.",
      ankerBestaetigt: "They match the state in the keychain (entry {a}).", ankerNeu: "From now on, Publisher also records their state in the keychain.",
      ankerOffen: "This time Publisher could not compare them with the state in the keychain.",
      ankerFalsch: "The log does not match the state in the keychain (entry {a}): entries were removed or rewritten outside Publisher, or the database was replaced with an older one.",
      pruefen: "Check now", eintraege: "Entries", leer: "No entries yet.", mehr: "Load more", e_erfolgreich: "succeeded", e_fehlgeschlagen: "failed",
      f_nr: "No.", f_zeit: "Time (UTC)", f_aktion: "Action", f_objekt: "Object", f_ergebnis: "Result", f_code: "Error code", f_anfrage: "Request",
      f_vorher: "Previous hash", f_hash: "Entry hash"
    },
    fr: {
      titel: "Journal", intro: "Ce que Publisher a modifié sur ce site : chaque commande qui modifie quelque chose, avec l’heure et le résultat, sans contenus. Chaque entrée porte une somme de contrôle de la précédente. Si une entrée est modifiée, supprimée ou insérée après coup, cette chaîne se rompt et la vérification trouve l’endroit. Les entrées sont conservées 400 jours.",
      grenze: "À chaque vérification et avant chaque sauvegarde, Publisher note aussi l’état de la chaîne dans le trousseau du système. On voit ainsi si quelqu’un réécrit le journal dans la base de données, le raccourcit ou le remplace par un plus ancien. Qui accède aussi au trousseau peut modifier les deux.",
      integritaet: "Intégrité", okTitel: "Journal intact", okText: "Les {n} entrées sont chaînées sans lacune.", bruchTitel: "Journal modifié",
      bruchText: "La chaîne se rompt à l’entrée {b} : le journal a été modifié en dehors de Publisher. À partir de là, les entrées ne sont pas fiables.",
      ankerBestaetigt: "Elles correspondent à l’état noté dans le trousseau (entrée {a}).", ankerNeu: "Désormais, Publisher note aussi leur état dans le trousseau.",
      ankerOffen: "Cette fois, Publisher n’a pas pu les comparer à l’état noté dans le trousseau.",
      ankerFalsch: "Le journal ne correspond pas à l’état noté dans le trousseau (entrée {a}) : des entrées ont été supprimées ou réécrites en dehors de Publisher, ou la base de données a été remplacée par une plus ancienne.",
      pruefen: "Vérifier maintenant", eintraege: "Entrées", leer: "Pas encore d’entrées.", mehr: "Charger plus", e_erfolgreich: "réussi",
      e_fehlgeschlagen: "échoué", f_nr: "N°", f_zeit: "Heure (UTC)", f_aktion: "Action", f_objekt: "Objet", f_ergebnis: "Résultat", f_code: "Code d’erreur",
      f_anfrage: "Requête", f_vorher: "Hash précédent", f_hash: "Hash de l’entrée"
    },
    es: {
      titel: "Registro", intro: "Lo que Publisher cambió en este sitio: cada orden que cambia algo, con hora y resultado, sin contenidos. Cada entrada lleva una suma de comprobación de la anterior. Si una entrada se cambia, se elimina o se inserta después, esta cadena se rompe y la comprobación encuentra el punto. Las entradas se conservan 400 días.",
      grenze: "En cada comprobación y antes de cada copia, Publisher anota también el estado de la cadena en el llavero del sistema. Así se nota si alguien reescribe el registro en la base de datos, lo acorta o lo sustituye por uno más antiguo. Quien también accede al llavero puede cambiar ambos.",
      integritaet: "Integridad", okTitel: "Registro intacto", okText: "Las {n} entradas están encadenadas sin huecos.", bruchTitel: "Registro alterado",
      bruchText: "La cadena se rompe en la entrada {b}: el registro se modificó fuera de Publisher. A partir de ese punto, las entradas no son fiables.",
      ankerBestaetigt: "Coinciden con el estado anotado en el llavero (entrada {a}).", ankerNeu: "A partir de ahora, Publisher anota también su estado en el llavero.",
      ankerOffen: "Esta vez Publisher no pudo compararlas con el estado anotado en el llavero.",
      ankerFalsch: "El registro no coincide con el estado anotado en el llavero (entrada {a}): se eliminaron o reescribieron entradas fuera de Publisher, o la base de datos se sustituyó por una más antigua.",
      pruefen: "Comprobar ahora", eintraege: "Entradas", leer: "Aún no hay entradas.", mehr: "Cargar más", e_erfolgreich: "correcto",
      e_fehlgeschlagen: "fallido", f_nr: "N.º", f_zeit: "Hora (UTC)", f_aktion: "Acción", f_objekt: "Objeto", f_ergebnis: "Resultado",
      f_code: "Código de error", f_anfrage: "Solicitud", f_vorher: "Hash anterior", f_hash: "Hash de la entrada"
    }
  });

  var ANZAHL = 50;
  var AU = { eintraege: [], weitere: false, laedt: false, geladen: false, fehler: null, offen: {}, nr: 0, auf: false };

  /** Die erste Seite (`neu`) oder die nächste nach dem letzten geladenen Eintrag. Nur die Antwort der
   *  jüngsten Anfrage zählt. */
  function laden(neu) {
    var nr = ++AU.nr, letzter = AU.eintraege[AU.eintraege.length - 1], a = { anzahl: ANZAHL };
    if (!neu && letzter) a.vor = letzter.nummer;
    AU.laedt = true; AU.fehler = null;
    Verbindung.befehl("protokoll_liste", a).then(function (r) {
      if (nr !== AU.nr) return;
      var l = (r && r.eintraege) || [];
      AU.laedt = false; AU.geladen = true;
      AU.eintraege = neu ? l : AU.eintraege.concat(l);
      AU.weitere = !!(r && r.weitere);
      if (neu) AU.offen = {};
      P.planen();
    }, function (f) { if (nr !== AU.nr) return; AU.laedt = false; AU.fehler = f; P.planen(); });
    P.planen();
  }
  function pruefen() { B.daten("au-pruefung", "protokoll_pruefen", {}, true); }

  // ------------------------------------------------------------ Prüfung
  function pruefung() {
    var e = B.daten("au-pruefung", "protokoll_pruefen");
    var knopf = E.knopf({ icon: "magnifying-glass", text: t("au.pruefen"), art: "akzent", k: "au-pruefen", aus: !e || e.status === "laedt" || !!e.laeuft, onClick: pruefen });
    if (!e || e.status !== "ok") return [B.jeNach(e, t("au.integritaet"), function () { return null; }), e && e.status !== "laedt" ? knopf : null];
    var p = e.wert || {}, a = p.anker || {}, ok = p.inOrdnung !== false, symbol = ok ? "seal-check" : "warning-octagon";
    // Ohne Bruch der Kette, aber nicht im Einklang mit dem Anker: der Satz des Ankers statt des Bruchs.
    var anker = a.stand === "bestaetigt" ? t("au.ankerBestaetigt", { a: a.nummer }) : a.stand === "neu" ? t("au.ankerNeu") : t("au.ankerOffen");
    var satz = ok ? t("au.okText", { n: p.eintraege || 0 }) + " " + anker : p.bruch != null ? t("au.bruchText", { b: p.bruch }) : t("au.ankerFalsch", { a: a.nummer });
    return h("div", { id: "pe-audit-integritaet", class: "au-status", "data-status": ok ? "ok" : "bruch", "data-anker": a.stand || null, "data-k": "au-pruefung", role: "status" },
      E.zeile({ titel: [icon(symbol, null, { class: "au-status-symbol" }), t(ok ? "au.okTitel" : "au.bruchTitel")],
        text: [h("span", { class: "pe-absatz" }, satz),
          h("span", { class: "pe-absatz" }, t("au.grenze"))],
        steuerung: knopf }));
  }

  // ------------------------------------------------------------ Einträge
  function ergebnis(e) { return t(e.ergebnis === "fehlgeschlagen" ? "au.e_fehlgeschlagen" : "au.e_erfolgreich"); }
  function detail(e) {
    var zeilen = [[t("au.f_nr"), e.nummer], [t("au.f_zeit"), e.zeit], [t("au.f_aktion"), e.name, true], [t("au.f_objekt"), e.objekt, true], [t("au.f_ergebnis"), ergebnis(e)],
      [t("au.f_code"), e.code, true], [t("au.f_anfrage"), e.anfrage, true], [t("au.f_vorher"), e.vorherigerHash, true], [t("au.f_hash"), e.eintragHash, true]];
    return h("div", { class: "au-detail", id: "au-d-" + e.nummer, "data-k": "au-detail-" + e.nummer },
      h("dl", null, zeilen.filter(function (z) { return z[1] != null && z[1] !== ""; }).map(function (z) {
        return [h("dt", null, z[0]), h("dd", { class: z[2] ? "au-mono" : null }, String(z[1]))];
      })));
  }
  function eintrag(e) {
    var offen = !!AU.offen[e.nummer];
    return h("li", { class: "au-eintrag", "data-k": "au-e-" + e.nummer, "data-ergebnis": e.ergebnis },
      h("button", { class: "au-kopf", type: "button", "aria-expanded": String(offen), "aria-controls": "au-d-" + e.nummer, onClick: function () { AU.offen[e.nummer] = !offen; P.planen(); } },
        h("span", { class: "au-nr" }, "#" + e.nummer),
        h("span", { class: "au-zeit" }, P.zeit(e.zeit)),
        h("span", { class: "au-was" }, h("b", { class: "au-mono" }, e.name), e.objekt ? h("span", { class: "au-res" }, e.objekt) : null),
        h("span", { class: "au-chip", "data-ergebnis": e.ergebnis }, ergebnis(e)),
        icon(offen ? "caret-up" : "caret-down", "margin-left:auto")),
      offen ? detail(e) : null);
  }
  function eintraege() {
    if (!AU.geladen) return AU.fehler ? B.fehler(AU.fehler) : B.laden();
    return [
      AU.eintraege.length ? h("ol", { class: "au-liste", "data-k": "au-liste" }, AU.eintraege.map(eintrag)) : B.leer({ text: t("au.leer"), k: "au-leer" }),
      AU.weitere ? h("div", { class: "pe-knopfzeile" }, E.knopf({ icon: "arrow-down", text: t("au.mehr"), k: "au-mehr", aus: AU.laedt, onClick: function () { laden(false); } })) : null,
      AU.fehler ? B.fehler(AU.fehler) : null];
  }

  /** Aufklappen lädt die neuesten Einträge und prüft die Kette frisch. */
  function umschalten() {
    AU.auf = !AU.auf;
    if (AU.auf) { laden(true); pruefen(); }
    P.planen();
  }
  function teil() {
    return E.klappe({ id: "pe-audit", k: "au-klappe", offen: AU.auf, titel: t("au.titel"), umschalten: umschalten,
      inhalt: function () {
        return [E.intro(t("au.intro")),
          E.ab(t("au.integritaet"), pruefung(), "pe-audit-zustand"),
          E.ab(t("au.eintraege"), eintraege(), "pe-audit-protokoll")];
      } });
  }
  P.einstellungen.teil({ ab: "ueber", reihe: 20, zeichnen: teil, betreten: function () { AU.auf = false; } });
})();
