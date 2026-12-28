/* Publisher · Papierkorb (docs/OBERFLAECHE.md › Papierkorb der Texte).
 *
 * Weg /admin/schreibwerkstatt/papierkorb, erreichbar über das Symbol im Fuß der Seitenleiste
 * (app/navigation.js): Die Seite „texte“ (seiten/texte.js) gibt den Teil „papierkorb“ hierher ab;
 * /admin/bibliothek/papierkorb führt ebenfalls hierher. Es gibt einen Papierkorb für Texte und
 * Dateien (docs/VEREINFACHUNG.md 4.8): Was gelöscht wird, liegt hier 30 Tage lang (fest), Texte mit
 * allen Versionen; dann löscht der Server es endgültig. Die Tabelle zeigt beides, zuletzt Gelöschtes
 * zuerst.
 *
 * Befehle:
 *   texte_papierkorb → {texte: [{id, titel, beschreibung, sprache, woerter, geaendert,
 *     geloeschtAm, endgueltigAm, vorgemerkt, online}], tage}
 *   text_wiederherstellen {id} → {ok, wiederhergestellt, text: Textkopf}
 *   text_endgueltig_loeschen {id} → {ok, geloescht} (409 `nicht_im_papierkorb` außerhalb des Papierkorbs)
 *   papierkorb_leeren {ids} → {ok, geloescht: n} (nur die gezeigten Texte: Was gerade erst gelöscht
 *     wurde, verschwindet so nicht ungesehen)
 *   bibliothek_liste {papierkorb: true} → [Datei mit geloeschtAm, endgueltigAm] (seiten/bibliothek.js)
 *   bibliothek_papierkorb {id, papierkorb: false} → Datei; bibliothek_endgueltig_loeschen {id} → {ok, geloescht}
 *     (beim Leeren je gezeigter Datei)
 *
 * Für andere Seiten: P.textePapierkorb.{bau, betreten, wiederherstellen(x), dauer(), imKorb(id, danach)} (texte.js legt Texte hinein, text.js zeigt einen Text im Papierkorb). */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;
  var TAGE = 30, DATEN = "texte-papierkorb", DATEIEN = "dateien-papierkorb";
  // Offene Rückfragen der Seite: {loeschen: Eintrag | null, leeren: [Eintrag] | null}; laufende Aktionen je Eintrag.
  var Z = { loeschen: null, leeren: null, laeuft: {} };

  P.texte("pk", {
    de: {
      erneut: "Erneut versuchen", fehlerTexte: "Der Papierkorb konnte nicht geladen werden. {grund}",
      titel: "Papierkorb", tabelle: "Einträge im Papierkorb",
      intro: "Gelöschte Texte und Dateien bleiben hier {d}; dann löscht Publisher sie automatisch endgültig.",
      spTitel: "Titel", spGeloescht: "Gelöscht", spEndgueltig: "Endgültig gelöscht", spWebsite: "Website",
      inTagen: "in {n} Tagen", inEinemTag: "in 1 Tag", am: "am {d}",
      online: "Noch online", onlineText: "Verschwindet mit der nächsten Veröffentlichung von der Website.",
      vorgemerkt: "Vorgemerkt", vorgemerktText: "Wiederhergestellt geht er mit der nächsten Veröffentlichung wieder online.",
      wiederherstellen: "Wiederherstellen", endgueltig: "Endgültig löschen",
      endgueltigFrage: "„{titel}“ endgültig löschen?", endgueltigText: "Der Text wird mit allen Versionen gelöscht. Das lässt sich nicht rückgängig machen.",
      endgueltigDatei: "Die Datei wird gelöscht. Texte und Seiten, die sie noch verwenden, zeigen dann eine leere Fläche. Das lässt sich nicht rückgängig machen.",
      leeren: "Papierkorb leeren", leerenFrage: "Papierkorb leeren?",
      leerenText1: "Der Eintrag im Papierkorb wird endgültig gelöscht, ein Text mit allen Versionen. Das lässt sich nicht rückgängig machen.",
      leerenTextN: "Die {n} Einträge im Papierkorb werden endgültig gelöscht, Texte mit allen Versionen. Das lässt sich nicht rückgängig machen.",
      geloescht: "„{titel}“ endgültig gelöscht.", geleert1: "1 Eintrag endgültig gelöscht.", geleertN: "{n} Einträge endgültig gelöscht.",
      wiederhergestellt: "„{titel}“ wiederhergestellt.", oeffnen: "Öffnen",
      leerTitel: "Der Papierkorb ist leer", leerText: "Gelöschte Texte und Dateien erscheinen hier und bleiben {d}, bevor Publisher sie endgültig löscht.", zuAllen: "Zu allen Texten",
      nTage: "{n} Tage",
      menue: "In den Papierkorb",
      gelegt: "„{titel}“ liegt im Papierkorb.",
      imKorbTitel: "Dieser Text liegt im Papierkorb", imKorbText: "Stelle ihn wieder her, um ihn zu öffnen und zu bearbeiten.", zumKorb: "Zum Papierkorb"
    },
    en: {
      erneut: "Try again", fehlerTexte: "The bin could not be loaded. {grund}",
      titel: "Bin", tabelle: "Items in the bin",
      intro: "Deleted texts and files stay here for {d}; then Publisher deletes them permanently.",
      spTitel: "Title", spGeloescht: "Deleted", spEndgueltig: "Deleted permanently", spWebsite: "Website",
      inTagen: "in {n} days", inEinemTag: "in 1 day", am: "on {d}",
      online: "Still online", onlineText: "Disappears from the website with the next publication.",
      vorgemerkt: "Queued", vorgemerktText: "Once restored, it goes back online with the next publication.",
      wiederherstellen: "Restore", endgueltig: "Delete permanently",
      endgueltigFrage: "Delete “{titel}” permanently?", endgueltigText: "The text is deleted with all its versions. This cannot be undone.",
      endgueltigDatei: "The file is deleted. Texts and pages that still use it will show an empty area. This cannot be undone.",
      leeren: "Empty bin", leerenFrage: "Empty the bin?",
      leerenText1: "The item in the bin is deleted permanently, a text with all its versions. This cannot be undone.",
      leerenTextN: "The {n} items in the bin are deleted permanently, texts with all their versions. This cannot be undone.",
      geloescht: "“{titel}” deleted permanently.", geleert1: "1 item deleted permanently.", geleertN: "{n} items deleted permanently.",
      wiederhergestellt: "“{titel}” restored.", oeffnen: "Open",
      leerTitel: "The bin is empty", leerText: "Deleted texts and files appear here and stay for {d} before Publisher deletes them permanently.", zuAllen: "To all texts",
      nTage: "{n} days",
      menue: "Move to bin",
      gelegt: "“{titel}” is in the bin.",
      imKorbTitel: "This text is in the bin", imKorbText: "Restore it to open and edit it.", zumKorb: "Go to bin"
    },
    fr: {
      erneut: "Réessayer", fehlerTexte: "La corbeille n’a pas pu être chargée. {grund}",
      titel: "Corbeille", tabelle: "Éléments dans la corbeille",
      intro: "Les textes et fichiers supprimés restent ici {d} ; Publisher les supprime alors définitivement.",
      spTitel: "Titre", spGeloescht: "Supprimé", spEndgueltig: "Suppression définitive", spWebsite: "Site web",
      inTagen: "dans {n} jours", inEinemTag: "dans 1 jour", am: "le {d}",
      online: "Encore en ligne", onlineText: "Disparaît du site à la prochaine publication.",
      vorgemerkt: "Programmé", vorgemerktText: "Une fois restauré, il revient en ligne à la prochaine publication.",
      wiederherstellen: "Restaurer", endgueltig: "Supprimer définitivement",
      endgueltigFrage: "Supprimer « {titel} » définitivement ?", endgueltigText: "Le texte est supprimé avec toutes ses versions. Impossible d’annuler.",
      endgueltigDatei: "Le fichier est supprimé. Les textes et pages qui l’utilisent encore afficheront une zone vide. Impossible d’annuler.",
      leeren: "Vider la corbeille", leerenFrage: "Vider la corbeille ?",
      leerenText1: "L’élément de la corbeille est supprimé définitivement, un texte avec toutes ses versions. Impossible d’annuler.",
      leerenTextN: "Les {n} éléments de la corbeille sont supprimés définitivement, les textes avec toutes leurs versions. Impossible d’annuler.",
      geloescht: "« {titel} » supprimé définitivement.", geleert1: "1 élément supprimé définitivement.", geleertN: "{n} éléments supprimés définitivement.",
      wiederhergestellt: "« {titel} » restauré.", oeffnen: "Ouvrir",
      leerTitel: "La corbeille est vide", leerText: "Les textes et fichiers supprimés apparaissent ici et y restent {d} avant que Publisher ne les supprime définitivement.", zuAllen: "Vers tous les textes",
      nTage: "{n} jours",
      menue: "Mettre à la corbeille",
      gelegt: "« {titel} » est dans la corbeille.",
      imKorbTitel: "Ce texte est dans la corbeille", imKorbText: "Restaure-le pour l’ouvrir et le modifier.", zumKorb: "Vers la corbeille"
    },
    es: {
      erneut: "Reintentar", fehlerTexte: "No se pudo cargar la papelera. {grund}",
      titel: "Papelera", tabelle: "Elementos en la papelera",
      intro: "Los textos y archivos eliminados se quedan aquí {d}; entonces Publisher los elimina definitivamente.",
      spTitel: "Título", spGeloescht: "Eliminado", spEndgueltig: "Eliminación definitiva", spWebsite: "Sitio web",
      inTagen: "en {n} días", inEinemTag: "en 1 día", am: "el {d}",
      online: "Aún en línea", onlineText: "Desaparece del sitio web con la próxima publicación.",
      vorgemerkt: "Programado", vorgemerktText: "Una vez restaurado, vuelve a estar en línea con la próxima publicación.",
      wiederherstellen: "Restaurar", endgueltig: "Eliminar definitivamente",
      endgueltigFrage: "¿Eliminar «{titel}» definitivamente?", endgueltigText: "El texto se elimina con todas sus versiones. No se puede deshacer.",
      endgueltigDatei: "El archivo se elimina. Los textos y páginas que aún lo usan mostrarán un espacio vacío. No se puede deshacer.",
      leeren: "Vaciar papelera", leerenFrage: "¿Vaciar la papelera?",
      leerenText1: "El elemento de la papelera se elimina definitivamente, un texto con todas sus versiones. No se puede deshacer.",
      leerenTextN: "Los {n} elementos de la papelera se eliminan definitivamente, los textos con todas sus versiones. No se puede deshacer.",
      geloescht: "«{titel}» eliminado definitivamente.", geleert1: "1 elemento eliminado definitivamente.", geleertN: "{n} elementos eliminados definitivamente.",
      wiederhergestellt: "«{titel}» restaurado.", oeffnen: "Abrir",
      leerTitel: "La papelera está vacía", leerText: "Los textos y archivos eliminados aparecen aquí y se quedan {d} antes de que Publisher los elimine definitivamente.", zuAllen: "A todos los textos",
      nTage: "{n} días",
      menue: "Mover a la papelera",
      gelegt: "«{titel}» está en la papelera.",
      imKorbTitel: "Este texto está en la papelera", imKorbText: "Restáuralo para abrirlo y editarlo.", zumKorb: "Ir a la papelera"
    }
  });

  // ------------------------------------------------------------ Daten
  function daten(neu) { return B.daten(DATEN, "texte_papierkorb", {}, neu); }
  function dateien(neu) { return B.daten(DATEIEN, "bibliothek_liste", { papierkorb: true }, neu); }
  /** Texte (art „text“) und Dateien (art „datei“) im Papierkorb, zuletzt gelöschte zuerst. */
  function eintraege() {
    var w = daten().wert, d = dateien().wert;
    var texte = (w && Array.isArray(w.texte) ? w.texte : []).map(function (x) { return Object.assign({ art: "text", symbol: "file-text" }, x); });
    var datei = (Array.isArray(d) ? d : []).map(function (x) {
      return { art: "datei", symbol: P.bibliothek.symbol(x), id: x.id, titel: x.name, beschreibung: x.ordner || "", geloeschtAm: x.geloeschtAm, endgueltigAm: x.endgueltigAm };
    });
    return texte.concat(datei).sort(function (a, b) { return a.geloeschtAm === b.geloeschtAm ? 0 : a.geloeschtAm < b.geloeschtAm ? 1 : -1; });
  }

  // ------------------------------------------------------------ Frist
  /** „30 Tage“: so lange bleibt, was im Papierkorb liegt. */
  function dauer() { return t("pk.nTage", { n: P.zahl(TAGE) }); }
  /** „in 12 Tagen“ bis zur endgültigen Löschung (aufgerundet, mindestens „in 1 Tag“). */
  function rest(iso) {
    var ms = Date.parse(iso) - Date.now();
    if (isNaN(ms)) return "";
    var n = Math.ceil(ms / 864e5);
    return n <= 1 ? t("pk.inEinemTag") : t("pk.inTagen", { n: P.zahl(n) });
  }

  // ------------------------------------------------------------ Aktionen
  /** Den Papierkorb im Hintergrund neu holen: Die Seite bleibt stehen (kein Laden), damit Fokus und
   *  Lage erhalten bleiben; die Liste ist schon vorher ohne die erledigten Texte. */
  function stillNeu() { var d = P.zustand.daten || {}; if (d[DATEN]) daten(true); if (d[DATEIEN]) dateien(true); }
  /** Nach jeder Änderung: der Papierkorb, die Textlisten, die Einordnung und die Bibliothek. */
  function auffrischen() {
    stillNeu();
    ["texte", "taxonomie"].forEach(B.neuLaden);
    P.bibliothek.neuLaden();
  }
  /** Nimmt Einträge schon vor der Antwort aus der gezeigten Liste. */
  function ohne(liste) {
    var weg = liste.map(function (x) { return x.id; }), d = P.zustand.daten || {}, et = d[DATEN], ed = d[DATEIEN];
    function bleibt(x) { return weg.indexOf(x.id) < 0; }
    if (et && et.status === "ok" && et.wert && Array.isArray(et.wert.texte)) et.wert.texte = et.wert.texte.filter(bleibt);
    if (ed && ed.status === "ok" && Array.isArray(ed.wert)) ed.wert = ed.wert.filter(bleibt);
    P.planen();
  }
  function fehler(f) { stillNeu(); B.toast(B.fehlerText(f), null, true); }

  /** Holt einen Text oder eine Datei zurück (Papierkorb, Rückgängig in der Textliste, Textseite).
   *  x = {id, titel, art?}; ohne art ein Text. */
  function wiederherstellen(x) {
    var datei = x.art === "datei";
    Z.laeuft[x.id] = true; ohne([x]);
    return (datei ? Verbindung.befehl("bibliothek_papierkorb", { id: x.id, papierkorb: false }) : Verbindung.befehl("text_wiederherstellen", { id: x.id })).then(function (r) {
      delete Z.laeuft[x.id];
      auffrischen();
      var titel = (r && r.text && r.text.titel) || x.titel || t("r.ohneTitel");
      B.toast(t("pk.wiederhergestellt", { titel: titel }), { text: t("pk.oeffnen"), k: "pk-toast-oeffnen",
        onClick: function () { if (datei) P.bibliothek.oeffnen(x.id); else P.navigiere("text", x.id); } });
      return r;
    }, function (f) { delete Z.laeuft[x.id]; fehler(f); throw f; });
  }
  /** Nach dem Entfernen einer Zeile: der Fokus bleibt auf der Seite (nächste Aktion oder „Zu allen Texten“). */
  function fokusDanach() {
    var l = eintraege();
    B.fokus(l.length ? "pk-wiederherstellen-" + l[0].id : "pk-zu-allen");
  }
  function endgueltig(x) {
    Z.loeschen = null; ohne([x]); fokusDanach();
    Verbindung.befehl(x.art === "datei" ? "bibliothek_endgueltig_loeschen" : "text_endgueltig_loeschen", { id: x.id }).then(function () {
      stillNeu();
      B.toast(t("pk.geloescht", { titel: x.titel || t("r.ohneTitel") }));
    }, fehler);
  }
  /** Löscht die gezeigten Einträge endgültig: die Texte mit papierkorb_leeren, die Dateien einzeln. */
  function leeren(liste) {
    Z.leeren = null; ohne(liste); fokusDanach();
    var texte = liste.filter(function (x) { return x.art !== "datei"; }).map(function (x) { return x.id; });
    var weg = texte.length ? Verbindung.befehl("papierkorb_leeren", { ids: texte }).then(function (r) { return r && typeof r.geloescht === "number" ? r.geloescht : texte.length; }) : Promise.resolve(0);
    liste.forEach(function (x) {
      if (x.art === "datei") weg = weg.then(function (n) { return Verbindung.befehl("bibliothek_endgueltig_loeschen", { id: x.id }).then(function (r) { return n + (r && r.geloescht === false ? 0 : 1); }); });
    });
    weg.then(function (n) {
      stillNeu(); P.bibliothek.neuLaden();
      B.toast(n === 1 ? t("pk.geleert1") : t("pk.geleertN", { n: P.zahl(n) }));
    }, fehler);
  }

  // ------------------------------------------------------------ Seite
  function websiteZelle(x) {
    if (x.online) return h("span", { class: "pk-website", title: t("pk.onlineText"), "data-art": "online" }, icon("globe-simple"), h("span", null, t("pk.online")), h("small", null, t("pk.onlineText")));
    if (x.vorgemerkt) return h("span", { class: "pk-website", title: t("pk.vorgemerktText"), "data-art": "vorgemerkt" }, icon("clock"), h("span", null, t("pk.vorgemerkt")), h("small", null, t("pk.vorgemerktText")));
    return "";
  }
  function tabelle(l) {
    return B.tabelle({ name: t("pk.tabelle"), k: "pk-tabelle",
      spalten: [{ id: "titel", titel: t("pk.spTitel") }, { id: "geloescht", titel: t("pk.spGeloescht"), breite: "180px", prio: 2 },
        { id: "endgueltig", titel: t("pk.spEndgueltig"), breite: "160px" }, P.websiteAn() ? { id: "website", titel: t("pk.spWebsite"), breite: "190px", prio: 3 } : null].filter(Boolean),
      zeilen: l.map(function (x) {
        var titel = x.titel || t("r.ohneTitel"), unter = x.beschreibung, k = x.id, laeuft = !!Z.laeuft[x.id];
        return { id: k, k: "pk-zeile-" + k, attr: { class: "pk-zeile" },
          zellen: {
            titel: h("span", { class: "pb-zelle pk-zelle-titel", "data-art": x.art }, icon(x.symbol, null, { class: "pk-symbol" }),
              h("span", { class: "pb-zelle-text" }, h("span", null, titel), unter ? h("small", null, unter) : null)),
            geloescht: h("span", { class: "pk-zeit" }, h("time", { datetime: x.geloeschtAm }, P.zeit(x.geloeschtAm, "kurz"))),
            endgueltig: h("span", { class: "pk-zeit", "data-k": "pk-rest-" + k }, h("span", null, rest(x.endgueltigAm)), h("small", null, t("pk.am", { d: P.zeit(x.endgueltigAm, "datum") }))),
            website: websiteZelle(x)
          },
          aktion: [
            { icon: "arrow-counter-clockwise", text: t("pk.wiederherstellen"), k: "pk-wiederherstellen-" + k, aus: laeuft, aria: t("pk.wiederherstellen") + ": " + titel,
              onClick: function () { wiederherstellen(x).catch(function () {}); fokusDanach(); } },
            h("span", { class: "pk-mehr" }, B.zeilenMenue({ id: "pk:" + k, k: "pk-mehr-" + k, name: t("b.mehr") + ": " + titel,
              eintraege: [{ icon: "trash", text: t("pk.endgueltig"), gefahr: true, k: "pk-endgueltig-" + k, onClick: function () { Z.loeschen = x; P.planen(); } }] }))
          ] };
      }) });
  }
  function einleitung() { return B.hinweis({ icon: "clock-countdown", k: "pk-intro", text: t("pk.intro", { d: dauer() }) }); }
  function leer() {
    return B.leer({ k: "pk-leer", icon: "trash", titel: t("pk.leerTitel"), text: t("pk.leerText", { d: dauer() }),
      sekundaer: { icon: "files", text: t("pk.zuAllen"), ziel: ["texte"], k: "pk-zu-allen" } });
  }
  /** Konnte der Papierkorb nicht laden: der Hinweis mit „Erneut versuchen“. */
  function stoerung(e) {
    return B.hinweis({ icon: "warning-circle", art: "warnung", k: "pk-fehler-texte", text: t("pk.fehlerTexte", { grund: B.fehlerText(e.fehler) }),
      link: { text: t("pk.erneut"), symbol: "arrow-clockwise", k: "pk-fehler-texte-erneut", onClick: function () { daten(true); dateien(true); } } });
  }
  /* Endgültig löschen und leeren: die eine Rückfrage (B.rueckfrage), denn hier gibt es kein „Rückgängig“. */
  function loeschDialog() {
    var x = Z.loeschen;
    if (!x) return null;
    return B.rueckfrage({ k: "pk-loeschen", gefahr: true, titel: t("pk.endgueltigFrage", { titel: x.titel || t("r.ohneTitel") }),
      text: t(x.art === "datei" ? "pk.endgueltigDatei" : "pk.endgueltigText"), knopf: t("pk.endgueltig"),
      onSchliessen: function () { Z.loeschen = null; P.planen(); B.fokus("pk-mehr-" + x.id); }, onJa: function () { endgueltig(x); } });
  }
  function leerenDialog() {
    var l = Z.leeren;
    if (!l) return null;
    return B.rueckfrage({ k: "pk-leeren-frage", gefahr: true, titel: t("pk.leerenFrage"), text: l.length === 1 ? t("pk.leerenText1") : t("pk.leerenTextN", { n: P.zahl(l.length) }), knopf: t("pk.leeren"),
      onSchliessen: function () { Z.leeren = null; P.planen(); }, onJa: function () { leeren(l); } });
  }

  /** Seitenkopf nach E4: „Papierkorb (n)“, rechts „Papierkorb leeren“. Solange Texte oder Dateien
   *  laden, steht das Skelett. */
  function bau() {
    var et = daten(), ed = dateien(), l = eintraege(), fertig = et.status !== "laedt" && ed.status !== "laedt", ok = et.status === "ok" && ed.status === "ok";
    var inhalt = !fertig ? B.skelett({ zeilen: 4, k: "skelett" })
      : !ok ? stoerung(et.status === "ok" ? ed : et)
      : l.length ? [einleitung(), tabelle(l)] : leer();
    return [B.seite({ titelOben: true,
      scroll: "papierkorb", attr: { class: "pk-seite" }, anzahl: fertig && ok ? l.length : null,
      aktionen: fertig && l.length ? [{ icon: "trash", text: t("pk.leeren"), k: "pk-leeren", gefahr: true,
        onClick: function () { Z.leeren = l.slice(); P.planen(); } }] : null,
      inhaltAttr: { class: "pk-inhalt" },
      inhalt: inhalt
    }), loeschDialog(), leerenDialog()];
  }

  // ------------------------------------------------------------ Textseite: ein Text im Papierkorb
  /** Statt „Diesen Text gibt es nicht“: der Hinweis mit Wiederherstellen und dem Weg zum Papierkorb.
   *  `danach` lädt den Text nach dem Wiederherstellen neu. */
  function imKorb(id, danach) {
    var laeuft = !!Z.laeuft[id];
    return B.leer({ k: "pk-im-korb", icon: "trash", titel: t("pk.imKorbTitel"), text: t("pk.imKorbText"),
      aktion: h("div", { class: "pb-leer-aktionen", "data-align": "start" },
        h("button", { class: "btn btn-primary", type: "button", "data-k": "pk-im-korb-wiederherstellen", disabled: laeuft || null,
          onClick: function () { wiederherstellen({ id: id, titel: "" }).then(function () { if (danach) danach(); }, function () {}); } },
          icon("arrow-counter-clockwise"), t("pk.wiederherstellen")),
        h("a", { class: "btn btn-ghost pb-umrandet", href: P.adresse("texte", "papierkorb"), "data-k": "pk-im-korb-zum-korb" }, icon("trash"), t("pk.zumKorb"))) });
  }

  P.stil("texte-papierkorb", [
    ".pk-inhalt { display:flex; flex-direction:column; gap:16px; }",
    ".pk-zeit { display:flex; flex-direction:column; gap:2px; min-width:0; }",
    ".pk-zeit small, .pk-website small { color:var(--pub-text-muted); font-size:var(--pub-text-xs, 12.5px); }",
    ".pk-zelle-titel { align-items:flex-start; }",
    ".pb-tabelle .pk-zelle-titel > .pk-symbol { font-size:var(--pub-icon-size); line-height:20px; color:var(--pub-text-muted); }",
    ".pk-mehr { display:inline-flex; vertical-align:middle; }",
    ".pk-website { display:grid; grid-template-columns:auto 1fr; column-gap:6px; align-items:center; min-width:0; }",
    ".pk-website > i { color:var(--pub-accent); }",
    ".pk-website small { grid-column:1 / -1; overflow-wrap:anywhere; }",
    ".pk-seite .pb-tabelle td, .pk-seite .pb-tabelle th { overflow-wrap:anywhere; }",
    // Gestapelt (schmal): jede Zeitangabe in einer Zeile, der Stand der Website in einer eigenen.
    "@container pb-tabelle (max-width: 559px) {",
    "  .pk-zeit, .pk-zeit > * { display:inline; }",
    "  .pk-zeit small::before { content:\" \"; }",
    "  .pk-seite .pb-tabelle tbody td[data-spalte=website] { flex:1 1 100%; }",
    "  .pk-seite .pb-tabelle tbody td[data-spalte=endgueltig]:has(+ td[data-spalte=website]:not([data-leer]))::after { content:none; }",
    "}"
  ].join("\n"));

  P.textePapierkorb = {
    bau: bau,
    betreten: function () { Z.loeschen = null; Z.leeren = null; daten(true); dateien(true); },
    wiederherstellen: wiederherstellen,
    dauer: dauer,
    imKorb: imKorb
  };
})();
