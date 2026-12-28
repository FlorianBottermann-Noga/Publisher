/* Publisher · Kategorien verwalten: ein Fenster, keine eigene Seite.
 *
 * P.kategorienVerwalten(zurueck?) öffnet es über der Seite, auf der man ist: aus Alle Texte
 * („Kategorie ▾“ › „Kategorien verwalten …“, seiten/texte.js), aus der Suche und über die Adressen
 * /admin/schreibwerkstatt/kategorien und …/einordnung, die auf Alle Texte umleiten. `zurueck` ist die
 * Kennung (data-k) des Elements, das beim Schließen den Fokus bekommt. Gezeichnet wird es im Rahmen
 * (rahmen.js, P.kategorienFenster).
 *
 * Oben das Feld „Neue Kategorie …“ mit „Anlegen“ (oder Eingabetaste), darunter je Kategorie eine Zeile:
 * Name, Zahl ihrer Texte und das Menü „⋯“ (Umbenennen an Ort und Stelle, Zusammenführen, Löschen mit
 * Rückfrage). Alles gilt sofort. Meldungen stehen im Fenster: Eine Benachrichtigung läge unter ihm.
 *
 * Befehle: taxonomie_liste → {kategorien:[{id, name, anzahl}]}, kategorie_anlegen {name},
 * kategorie_umbenennen {id, name}, kategorie_loeschen {id}, kategorie_zusammenfuehren {id, ziel}
 * → {ok, texte, ziel: Kategorie}. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("tax", {
    de: { verwalten: "Kategorien verwalten …", anlegen: "Anlegen", einText: "1 Text", nTexte: "{n} Texte", umbenennen: "Umbenennen", loeschen: "Löschen",
      frage: "„{name}“ löschen?", frageKat: "Die Kategorie wird bei {n} entfernt. Die Texte selbst bleiben.", frageLeer: "Kein Text trägt diese Kategorie.", name: "Name",
      katGeloescht: "Kategorie „{name}“ gelöscht", angelegt: "„{name}“ angelegt", umbenannt: "Umbenannt in „{name}“",
      katPlatz: "Neue Kategorie …", leerKatTitel: "Noch keine Kategorien", leerKat: "Lege oben die erste an. Danach ordnest du sie in der Liste oder im Text zu.", zusammen: "Zusammenführen …", zusammenTitel: "„{name}“ zusammenführen", zusammenKat: "Alle Texte mit „{name}“ bekommen die gewählte Kategorie; „{name}“ wird danach gelöscht.",
      zusammenMit: "Zusammenführen mit", zusammenKnopf: "Zusammenführen",
      zusammenOk: "„{von}“ ist in „{ziel}“ aufgegangen ({n})." },
    en: { verwalten: "Manage categories …", anlegen: "Create", einText: "1 text", nTexte: "{n} texts", umbenennen: "Rename", loeschen: "Delete",
      frage: "Delete “{name}”?", frageKat: "The category is removed from {n}. The texts themselves stay.", frageLeer: "No text uses this category.", name: "Name",
      katGeloescht: "Category “{name}” deleted", angelegt: "“{name}” created", umbenannt: "Renamed to “{name}”",
      katPlatz: "New category …", leerKatTitel: "No categories yet", leerKat: "Create the first one above. Then assign it in the list or in the text.", zusammen: "Merge …", zusammenTitel: "Merge “{name}”", zusammenKat: "All texts with “{name}” get the chosen category; “{name}” is then deleted.",
      zusammenMit: "Merge into", zusammenKnopf: "Merge",
      zusammenOk: "“{von}” has been merged into “{ziel}” ({n})." },
    fr: { verwalten: "Gérer les catégories …", anlegen: "Créer", einText: "1 texte", nTexte: "{n} textes", umbenennen: "Renommer", loeschen: "Supprimer",
      frage: "Supprimer « {name} » ?", frageKat: "La catégorie sera retirée de {n}. Les textes restent.", frageLeer: "Aucun texte ne porte cette catégorie.", name: "Nom",
      katGeloescht: "Catégorie « {name} » supprimée", angelegt: "« {name} » créée", umbenannt: "Renommée en « {name} »",
      katPlatz: "Nouvelle catégorie …", leerKatTitel: "Pas encore de catégories", leerKat: "Crée la première ci-dessus. Attribue-la ensuite dans la liste ou dans le texte.", zusammen: "Fusionner …", zusammenTitel: "Fusionner « {name} »", zusammenKat: "Tous les textes avec « {name} » reçoivent la catégorie choisie ; « {name} » est ensuite supprimée.",
      zusammenMit: "Fusionner avec", zusammenKnopf: "Fusionner",
      zusammenOk: "« {von} » a été fusionné dans « {ziel} » ({n})." },
    es: { verwalten: "Gestionar categorías …", anlegen: "Crear", einText: "1 texto", nTexte: "{n} textos", umbenennen: "Renombrar", loeschen: "Eliminar",
      frage: "¿Eliminar «{name}»?", frageKat: "La categoría se quitará de {n}. Los textos se conservan.", frageLeer: "Ningún texto tiene esta categoría.", name: "Nombre",
      katGeloescht: "Categoría «{name}» eliminada", angelegt: "«{name}» creada", umbenannt: "Renombrada como «{name}»",
      katPlatz: "Nueva categoría …", leerKatTitel: "Aún no hay categorías", leerKat: "Crea la primera arriba. Después asígnala en la lista o en el texto.", zusammen: "Fusionar …", zusammenTitel: "Fusionar «{name}»", zusammenKat: "Todos los textos con «{name}» reciben la categoría elegida; «{name}» se elimina después.",
      zusammenMit: "Fusionar con", zusammenKnopf: "Fusionar",
      zusammenOk: "«{von}» se ha fusionado en «{ziel}» ({n})." }
  });

  // Stile in app/stil/seiten-listen.css (Abschnitt „Kategorien verwalten“).
  var SYMBOL = "folder-simple", FELD = "tax-neu-kategorie";
  /* Der Stand des Fensters, solange es offen ist: {entwurf, anlegen (läuft), meldung: {text, fehler?},
   * umbenennen: {id, wert}, loeschen: Kategorie, zusammen: {x, ziel, laeuft, fehler}, zurueck}. */
  var F = null;
  function anzahl(n) { return n === 1 ? t("tax.einText") : t("tax.nTexte", { n: P.zahl(n) }); }
  function daten() { return B.daten("taxonomie", "taxonomie_liste"); }
  function sortieren(l) { l.sort(function (a, b) { return a.name.localeCompare(b.name, P.sprache()); }); }
  function liste() { var e = daten(); return e.wert ? e.wert.kategorien || [] : []; }
  function fokusZeile(x) { B.fokus(x ? "tax-mehr-" + x.id : FELD); }
  /** Eine Meldung im Fenster: Fehler sichtbar, was gelungen ist, zeigt die Liste selbst (nur vorgelesen). */
  function melden(text, fehler) { if (F) F.meldung = text ? { text: text, fehler: !!fehler } : null; P.planen(); }
  /** Die Texte tragen danach andere Kategorien: Liste still nachführen, ohne Ladeanzeige dahinter. */
  function texteAuffrischen() { B.daten("texte", "texte_liste", {}, true); }

  function oeffnen(zurueck) {
    F = { entwurf: "", anlegen: false, meldung: null, umbenennen: null, loeschen: null, zusammen: null, zurueck: zurueck || "tx-kategorie" };
    B.daten("taxonomie", "taxonomie_liste", {}, true);
    P.setze({ offen: null });
    B.fokus(FELD);
  }
  function schliessen() { var k = F && F.zurueck; F = null; P.planen(); if (k) B.fokus(k); }

  function anlegen() {
    var f = F, wert = f.entwurf.trim();
    if (!wert || f.anlegen) return;
    f.anlegen = true; melden(null);
    Verbindung.befehl("kategorie_anlegen", { name: wert }).then(function (x) {
      f.anlegen = false;
      if (f.entwurf.trim() === wert) f.entwurf = "";
      var l = liste();
      if (!l.some(function (b) { return b.id === x.id; })) l.push(x);
      sortieren(l);
      melden(t("tax.angelegt", { name: x.name })); B.fokus(FELD);
    }, function (e) { f.anlegen = false; melden(B.fehlerText(e), true); B.fokus(FELD); });
  }

  // ------------------------------------------------------------ Umbenennen (an Ort und Stelle)
  function umbenennenStarten(x) {
    F.umbenennen = { id: x.id, wert: x.name };
    P.setze({ offen: null });
    P.danach(function () { var el = document.querySelector('[data-k="tax-umbenennen"]'); if (el) { el.focus(); el.select(); } }, true);
  }
  function umbenennenFertig(uebernehmen) {
    var u = F && F.umbenennen;
    if (!u) return;
    F.umbenennen = null; P.planen();
    var l = liste(), x = l.find(function (y) { return y.id === u.id; }), neu = String(u.wert || "").trim();
    if (!x) return;
    fokusZeile(x);
    if (!uebernehmen || !neu || neu === x.name) return;
    var alt = x.name;
    x.name = neu; sortieren(l);
    Verbindung.befehl("kategorie_umbenennen", { id: x.id, name: neu }).then(function (r) {
      if (r) Object.assign(x, r);
      sortieren(l); melden(t("tax.umbenannt", { name: neu }));
    }, function (f) { x.name = alt; sortieren(l); melden(B.fehlerText(f), true); });
  }

  // ------------------------------------------------------------ Löschen (Rückfrage)
  function loeschDialog() {
    var x = F.loeschen;
    return B.rueckfrage({ k: "tax-loeschen", gefahr: true, titel: t("tax.frage", { name: x.name }), text: x.anzahl ? t("tax.frageKat", { n: anzahl(x.anzahl) }) : t("tax.frageLeer"),
      knopf: t("tax.loeschen"), onSchliessen: function () { F.loeschen = null; P.planen(); fokusZeile(x); }, onJa: function () { loeschen(x); } });
  }
  function loeschen(x) {
    var l = liste(), i = l.indexOf(x);
    if (i >= 0) l.splice(i, 1);
    F.loeschen = null; P.planen();
    fokusZeile(l[Math.min(i, l.length - 1)]);
    Verbindung.befehl("kategorie_loeschen", { id: x.id }).then(function () {
      texteAuffrischen(); melden(t("tax.katGeloescht", { name: x.name }));
    }, function (f) { if (i >= 0) l.splice(i, 0, x); melden(B.fehlerText(f), true); });
  }

  // ------------------------------------------------------------ Zusammenführen
  function zusammenDialog() {
    var d = F.zusammen, x = d.x, andere = liste().filter(function (y) { return y.id !== x.id; });
    function zu() { if (!d.laeuft) { F.zusammen = null; P.planen(); fokusZeile(x); } }
    function ausfuehren() {
      var ziel = andere.find(function (y) { return y.id === d.ziel; });
      if (!ziel || d.laeuft) return;
      d.laeuft = true; d.fehler = null; P.planen();
      Verbindung.befehl("kategorie_zusammenfuehren", { id: x.id, ziel: ziel.id }).then(function (r) {
        var l = liste(), i = l.indexOf(x);
        if (i >= 0) l.splice(i, 1);
        // Die Liste ist schon nachgeführt (Anzahl des Ziels vom Server): kein Neuladen, der Fokus bleibt am Ziel.
        var z = l.find(function (y) { return y.id === ziel.id; }); if (z && r && r.ziel) Object.assign(z, r.ziel);
        texteAuffrischen();
        if (F) F.zusammen = null;
        melden(t("tax.zusammenOk", { von: x.name, ziel: ziel.name, n: anzahl(r && typeof r.texte === "number" ? r.texte : 0) }));
        fokusZeile(ziel);
      }, function (f) { d.laeuft = false; d.fehler = B.fehlerText(f); P.planen(); });
    }
    return B.fenster({ titel: t("tax.zusammenTitel", { name: x.name }), icon: "arrows-merge", breite: "480px", onSchliessen: zu, k: "tax-zusammen", beschreibung: t("tax.zusammenKat", { name: x.name }),
      fuss: h("button", { class: "btn btn-primary", type: "button", disabled: !d.ziel || d.laeuft || null, "data-k": "tax-zusammen-ja", onClick: ausfuehren }, icon(d.laeuft ? "circle-notch" : "arrows-merge"), t("tax.zusammenKnopf")),
      inhalt: [h("fieldset", { class: "kat-ziele", "data-k": "tax-ziele" },
        h("legend", null, t("tax.zusammenMit")),
        andere.map(function (y) {
          return h("label", { class: "kat-ziel" },
            h("input", { type: "radio", name: "tax-ziel", value: y.id, checked: d.ziel === y.id || null, disabled: d.laeuft || null, "data-k": "tax-ziel-" + y.id,
              onChange: function () { d.ziel = y.id; P.planen(); } }),
            h("span", { class: "kat-name" }, y.name), h("span", { class: "kat-anzahl" }, anzahl(y.anzahl)));
        })),
        d.fehler ? h("p", { class: "kat-meldung", role: "alert" }, d.fehler) : null] });
  }

  // ------------------------------------------------------------ Fenster
  function zeile(x, l) {
    var u = F.umbenennen, ren = u && u.id === x.id;
    return h("li", { class: "kat-zeile", "data-begriff": x.id, "data-k": "tax-zeile-" + x.id },
      ren ? h("input", {
        class: "input kat-umbenennen", "data-k": "tax-umbenennen", value: u.wert, "aria-label": t("tax.name"), maxlength: "80",
        onInput: function (e) { u.wert = e.target.value; },
        onKeydown: function (e) {
          if (e.key === "Enter") { e.preventDefault(); umbenennenFertig(true); }
          else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); umbenennenFertig(false); }
        },
        onBlur: function () {
          // Ein Neuaufbau ersetzt das Feld; nur ein echtes Verlassen übernimmt den Namen.
          setTimeout(function () {
            var akt = document.activeElement;
            if (F && F.umbenennen === u && !(akt && akt.dataset && akt.dataset.k === "tax-umbenennen")) umbenennenFertig(true);
          }, 0);
        }
      }) : h("span", { class: "kat-name", title: x.name }, x.name),
      h("span", { class: "kat-anzahl" }, anzahl(x.anzahl)),
      B.zeilenMenue({ id: "tax:" + x.id, k: "tax-mehr-" + x.id, name: t("b.mehr") + ": " + x.name,
        eintraege: [
          { icon: "pencil-simple-line", text: t("tax.umbenennen"), k: "tax-umbenennen-" + x.id, onClick: function () { umbenennenStarten(x); } },
          l.length > 1 ? { icon: "arrows-merge", text: t("tax.zusammen"), k: "tax-zusammen-" + x.id, onClick: function () { F.zusammen = { x: x, ziel: null, laeuft: false, fehler: null }; P.planen(); } } : null,
          "-",
          { icon: "trash", text: t("tax.loeschen"), gefahr: true, k: "tax-loeschen-" + x.id, onClick: function () { F.loeschen = x; P.planen(); } }
        ] }));
  }
  function inhalt() {
    var f = F, platz = t("tax.katPlatz"), m = f.meldung;
    return [h("form", { class: "kat-neu", onSubmit: function (ev) { ev.preventDefault(); anlegen(); } },
      h("input", { class: "input", "data-k": FELD, value: f.entwurf, placeholder: platz, "aria-label": platz, "aria-describedby": m && m.fehler ? "tax-meldung" : null, maxlength: "80", autocomplete: "off",
        onInput: function (ev) { f.entwurf = ev.target.value; ev.target.form.querySelector("button").disabled = !f.entwurf.trim() || f.anlegen; } }),
      h("button", { class: "btn btn-secondary", type: "submit", "data-k": "tax-hinzu-kategorie", disabled: !f.entwurf.trim() || f.anlegen || null }, t("tax.anlegen"))),
      m ? h("p", { class: m.fehler ? "kat-meldung" : "pb-unsichtbar", id: "tax-meldung", role: m.fehler ? "alert" : "status" }, m.text) : null,
      B.jeNach(daten(), t("nav.einordnung"), function (w) {
        var l = w.kategorien || [];
        return l.length ? h("ul", { class: "kat-liste", "aria-label": t("nav.einordnung") }, l.map(function (x) { return zeile(x, l); }))
          : B.leer({ icon: SYMBOL, titel: t("tax.leerKatTitel"), text: t("tax.leerKat"), k: "tax-leer-kategorie" });
      }, { skelett: 4 })];
  }

  P.kategorienVerwalten = oeffnen;
  /** Das Fenster und darüber Rückfrage oder „Zusammenführen“ (rahmen.js zeichnet es über der Seite). */
  P.kategorienFenster = function () {
    if (!F) return null;
    return [B.fenster({ k: "tax-fenster", titel: t("nav.einordnung"), icon: SYMBOL, breite: "520px", klasse: "kat-fenster", inhalt: h("div", { class: "kat-inhalt", "data-k": "tax-kategorien" }, inhalt()), onSchliessen: schliessen }),
      F.loeschen ? loeschDialog() : null, F.zusammen ? zusammenDialog() : null];
  };
  P.beiWegwechsel(function () { F = null; });

  // Die früheren Adressen der Seite: Alle Texte mit offenem Fenster (navigation.js, Wege).
  P.seite("taxonomie", { umleiten: function () { oeffnen(); return ["texte"]; } });
})();
