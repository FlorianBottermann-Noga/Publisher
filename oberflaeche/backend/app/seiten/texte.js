/* Publisher · Schreibwerkstatt › Alle Texte (ab 0.25.0, docs/ENTWURF-0.25.0.md E4, E11).
 *
 * Seitenkopf nach E4: Titel mit Anzahl („Alle Texte (8)“), daneben EINE Chip-Zeile, rechts die
 * Hauptaktion „Neuer Text“. Die Chips grenzen die eine Liste ein: Alle · Texte · Seiten · Beiträge
 * (was der Text ist: `ort` hier, seite oder beitrag; „Seiten“ und „Beiträge“ nur mit eingeschalteter
 * Website, sonst entfallen die vier) und „Kategorie ▾“ (Menü mit allen Kategorien, mehrere wählbar,
 * „eine davon“; unten „Kategorien verwalten …“, das Fenster aus seiten/taxonomie.js). Die Auswahl steht
 * in der Adresse: `?art=texte|seiten|beitraege`, `?kategorie=<id>[,<id>]`; ein Neuladen und
 * „Zurück“ behalten sie. Keinen zweiten Reiter, keine Kacheln, keine Filterspalte.
 *
 * Liste: Spalten Titel · Kategorie · Status · Wörter · Zuletzt bearbeitet · ⋯. Vor jedem Titel ein
 * Symbol nach der Art (Text, Seite, Beitrag); ohne Kategorie steht „Ohne Kategorie“. Status ist
 * „Nicht veröffentlicht“, „Geplant“ oder „Auf der Website“ (Stand der Website: online). Jede Spalte
 * sortiert (Spaltenkopf mit aria-sort; schmal, wo die Köpfe fehlen, das Menü „Sortieren“). Die
 * Sortierung bleibt gemerkt (P.ansicht, app/ansichten.js: Seite `texte`). `?sortierung=bearbeitet`
 * (titel, kategorie, status, woerter, bearbeitet) sortiert für diesen Aufruf, ohne das Gemerkte zu
 * ändern; ein Klick auf einen Spaltenkopf nimmt den Parameter wieder aus der Adresse.
 *
 * Ganze Zeile öffnet den Text, der Titel ist ein Link in Textfarbe. Das Menü „⋯“ einer Zeile
 * (B.zeilenMenue): Öffnen, Umbenennen (direkt im Eintrag), Angaben (der Editor mit dem Seitenfeld
 * „Angaben“, dort auch das Titelbild), Duplizieren und zuletzt „In den Papierkorb“: ohne Rückfrage,
 * die Meldung bietet „Rückgängig“ (wie in der Bibliothek).
 *
 * „Neuer Text“ (`P.neuerText()`, docs/VEREINFACHUNG.md › Etappe 0) legt sofort einen Text
 * „Ohne Titel“ an und öffnet ihn im Editor; dort ist der Titel gewählt, das erste Tippen ersetzt
 * ihn. Kurzbeschreibung und Kategorien stehen im Seitenfeld „Angaben“ des Editors.
 *
 * Kategorien in der Übersicht (ab 0.1.7): Ein Klick auf die Kategorien (auch auf
 * „Ohne Kategorie“) öffnet ein Auswahlfenster am Feld: Suchfeld, Mehrfachauswahl als Kästchenliste, gewählte
 * Einträge mit Häkchen und hervorgehobenem Hintergrund. Es bleibt offen, bis
 * man außerhalb klickt, Esc drückt oder „Fertig“ wählt; der Fokus kehrt dann
 * zum Feld zurück. Tastatur: Fokus im Suchfeld, Pfeile wählen, Leertaste oder
 * Enter schaltet, Enter im Suchfeld schaltet den ersten Treffer. Jede Änderung
 * geht sofort an denselben Befehl wie im Editor, text_speichern {id, revision,
 * kategorien} (Revision wie dort; Folgeänderungen warten auf
 * die laufende Speicherung). Die Zeile zeigt immer den gespeicherten Stand: Nach
 * der Antwort übernimmt sie den Textkopf; scheitert es, bleibt der gespeicherte
 * Stand, das Fenster sagt „Änderung konnte nicht gespeichert werden. Bitte erneut
 * versuchen.“ (geschlossen als Meldung), bei 409 liest es den Text neu
 * (text_lesen) und überschreibt nichts.
 *
 * Befehle: texte_liste → [Textkopf],
 * text_anlegen {titel, beschreibung, kategorien, bloecke?} → Text,
 * text_umbenennen {id, titel, revision} → Textkopf (409 `konflikt` bei veralteter Revision: Kopf
 * neu lesen, nichts überschreiben), text_duplizieren {id} → Text,
 * text_loeschen {id} → {ok, papierkorb, endgueltigAm} (in den Papierkorb, Rückgängig mit
 * text_wiederherstellen; seiten/texte_papierkorb.js), taxonomie_liste → {kategorien:[{id, name, anzahl}]}.
 * Textkopf = {id, titel, beschreibung, kategorien:[id], woerter, ort (hier | seite | beitrag),
 * revision, erstellt, geaendert, veroeffentlicht, veroeffentlichtAm, status, slug, vorschaubild,
 * sprache (die der Website)}. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("texte", {
    de: {
      kategorien: "Kategorien",
      filterZurueck: "Filter zurücksetzen",
      neu: "Neuer Text", keineAuswahl: "Keine Texte mit dieser Auswahl.",
      ohneKat: "Ohne Kategorie",
      einWort: "1 Wort", nWoerter: "{n} Wörter",
      umbenennen: "Umbenennen", duplizieren: "Duplizieren",
      umbenannt: "Umbenannt in „{titel}“", dupliziert: "„{titel}“ dupliziert", titelFeld: "Titel", ohneTitel: "Ohne Titel" },
    en: {
      kategorien: "Categories",
      filterZurueck: "Reset filters",
      neu: "New text", keineAuswahl: "No texts match this selection.",
      ohneKat: "No category",
      einWort: "1 word", nWoerter: "{n} words",
      umbenennen: "Rename", duplizieren: "Duplicate",
      umbenannt: "Renamed to “{titel}”", dupliziert: "“{titel}” duplicated", titelFeld: "Title", ohneTitel: "Untitled" },
    fr: {
      kategorien: "Catégories",
      filterZurueck: "Réinitialiser les filtres",
      neu: "Nouveau texte", keineAuswahl: "Aucun texte pour cette sélection.",
      ohneKat: "Sans catégorie",
      einWort: "1 mot", nWoerter: "{n} mots",
      umbenennen: "Renommer", duplizieren: "Dupliquer",
      umbenannt: "Renommé en « {titel} »", dupliziert: "« {titel} » dupliqué", titelFeld: "Titre", ohneTitel: "Sans titre" },
    es: {
      kategorien: "Categorías",
      filterZurueck: "Restablecer filtros",
      neu: "Nuevo texto", keineAuswahl: "Ningún texto con esta selección.",
      ohneKat: "Sin categoría",
      einWort: "1 palabra", nWoerter: "{n} palabras",
      umbenennen: "Renombrar", duplizieren: "Duplicar",
      umbenannt: "Renombrado como «{titel}»", dupliziert: "«{titel}» duplicado", titelFeld: "Título", ohneTitel: "Sin título" }
  });

  // Ab 0.5.0: Tabelle, Werkzeugleiste und Suche der Seite Texte.
  P.texte("texteSeite", {
    de: { spTitel: "Titel", spEinordnung: "Kategorie", spBearbeitet: "Zuletzt bearbeitet",
      tabelle: "Texte" },
    en: { spTitel: "Title", spEinordnung: "Category", spBearbeitet: "Last edited",
      tabelle: "Texts" },
    fr: { spTitel: "Titre", spEinordnung: "Catégorie", spBearbeitet: "Dernière modification",
      tabelle: "Textes" },
    es: { spTitel: "Título", spEinordnung: "Categoría", spBearbeitet: "Última edición",
      tabelle: "Textos" }
  });
  // Ab 0.25.0 (E11): Filter, Spalten, Status, Sortierung, Menü „⋯“, Leerzustände.
  P.texte("txl", {
    de: { art_alle: "Alle", art_texte: "Texte", art_seiten: "Seiten", art_beitraege: "Beiträge", ist_seiten: "Seite", ist_beitraege: "Beitrag",
      katChip: "Kategorie", katEine: "Kategorie: {name}", katMehrere: "Kategorie · {n}", katAlle: "Alle Kategorien", angaben: "Angaben",
      spStatus: "Status", spWoerter: "Wörter", status_nicht: "Nicht veröffentlicht", status_website: "Auf der Website", status_geplant: "Geplant · {zeit}",
      sortieren: "Sortieren", sortNach: "Nach {s} sortieren", aufsteigend: "aufsteigend", absteigend: "absteigend",
      leerTitel: "Noch keine Texte", willkommen: "Willkommen, {n}", leerText: "Mit „Neuer Text“ legst du deinen ersten an.", keinTrefferTitel: "Kein Text passt",
      webTitel: "Website", webText: "Publisher kann aus deinen Texten auch eine eigene Website machen. Schaltest du sie ein, legt Publisher die ersten Seiten für dich an.", webSchalter: "Website einschalten" },
    en: { art_alle: "All", art_texte: "Texts", art_seiten: "Pages", art_beitraege: "Posts", ist_seiten: "Page", ist_beitraege: "Post",
      katChip: "Category", katEine: "Category: {name}", katMehrere: "Category · {n}", katAlle: "All categories", angaben: "Details",
      spStatus: "Status", spWoerter: "Words", status_nicht: "Not published", status_website: "On the website", status_geplant: "Planned · {zeit}",
      sortieren: "Sort", sortNach: "Sort by {s}", aufsteigend: "ascending", absteigend: "descending",
      leerTitel: "No texts yet", willkommen: "Welcome, {n}", leerText: "Use “New text” to create your first one.", keinTrefferTitel: "No text matches",
      webTitel: "Website", webText: "Publisher can also turn your texts into a website of your own. Switch it on and Publisher creates the first pages for you.", webSchalter: "Switch website on" },
    fr: { art_alle: "Tous", art_texte: "Textes", art_seiten: "Pages", art_beitraege: "Articles", ist_seiten: "Page", ist_beitraege: "Article",
      katChip: "Catégorie", katEine: "Catégorie : {name}", katMehrere: "Catégorie · {n}", katAlle: "Toutes les catégories", angaben: "Informations",
      spStatus: "État", spWoerter: "Mots", status_nicht: "Non publié", status_website: "Sur le site", status_geplant: "Planifié · {zeit}",
      sortieren: "Trier", sortNach: "Trier par {s}", aufsteigend: "croissant", absteigend: "décroissant",
      leerTitel: "Pas encore de textes", willkommen: "Bienvenue, {n}", leerText: "Crée le premier avec « Nouveau texte ».", keinTrefferTitel: "Aucun texte ne correspond",
      webTitel: "Site web", webText: "Publisher peut aussi faire de tes textes un site web à toi. Active-le et Publisher crée les premières pages pour toi.", webSchalter: "Activer le site web" },
    es: { art_alle: "Todos", art_texte: "Textos", art_seiten: "Páginas", art_beitraege: "Entradas", ist_seiten: "Página", ist_beitraege: "Entrada",
      katChip: "Categoría", katEine: "Categoría: {name}", katMehrere: "Categoría · {n}", katAlle: "Todas las categorías", angaben: "Datos",
      spStatus: "Estado", spWoerter: "Palabras", status_nicht: "No publicado", status_website: "En el sitio", status_geplant: "Planificado · {zeit}",
      sortieren: "Ordenar", sortNach: "Ordenar por {s}", aufsteigend: "ascendente", absteigend: "descendente",
      leerTitel: "Aún no hay textos", willkommen: "Te damos la bienvenida, {n}", leerText: "Crea el primero con «Nuevo texto».", keinTrefferTitel: "Ningún texto coincide",
      webTitel: "Sitio web", webText: "Publisher también puede convertir tus textos en un sitio web propio. Actívalo y Publisher crea las primeras páginas por ti.", webSchalter: "Activar el sitio web" }
  });


  // Einordnung direkt in der Übersicht (ab 0.1.7).
  P.texte("txEin", {
    de: {
      kategorien: "Kategorien", katBearbeiten: "Kategorien bearbeiten",
      katAria: "Kategorien von „{titel}“ bearbeiten: {werte}", keine: "keine",
      katSuche: "Kategorien durchsuchen", katLeer: "Noch keine Kategorien angelegt.",
      keinTreffer: "Nichts passt zu „{q}“.", zugeordnet: "{n} zugeordnet", fenster: "{art} von „{titel}“",
      sofort: "Jede Änderung wird sofort gespeichert.", speichert: "Wird gespeichert …", gespeichert: "Gespeichert.", fertig: "Fertig",
      fehler: "Änderung konnte nicht gespeichert werden. Bitte erneut versuchen.",
      konflikt: "Der Text wurde inzwischen an anderer Stelle geändert. Die Zeile zeigt jetzt den aktuellen Stand; deine Änderung wurde nicht übernommen. Bitte erneut versuchen.",
      fehlerIn: "„{titel}“: Änderung konnte nicht gespeichert werden. Bitte erneut versuchen."
    },
    en: {
      kategorien: "Categories", katBearbeiten: "Edit categories",
      katAria: "Edit categories of “{titel}”: {werte}", keine: "none",
      katSuche: "Search categories", katLeer: "No categories yet.",
      keinTreffer: "Nothing matches “{q}”.", zugeordnet: "{n} assigned", fenster: "{art} of “{titel}”",
      sofort: "Every change is saved right away.", speichert: "Saving …", gespeichert: "Saved.", fertig: "Done",
      fehler: "The change could not be saved. Please try again.",
      konflikt: "The text was changed elsewhere in the meantime. The row now shows the current state; your change was not applied. Please try again.",
      fehlerIn: "“{titel}”: The change could not be saved. Please try again."
    },
    fr: {
      kategorien: "Catégories", katBearbeiten: "Modifier les catégories",
      katAria: "Modifier les catégories de « {titel} » : {werte}", keine: "aucune",
      katSuche: "Rechercher une catégorie", katLeer: "Aucune catégorie pour l’instant.",
      keinTreffer: "Rien ne correspond à « {q} ».", zugeordnet: "{n} attribué(s)", fenster: "{art} de « {titel} »",
      sofort: "Chaque modification est enregistrée immédiatement.", speichert: "Enregistrement …", gespeichert: "Enregistré.", fertig: "Terminé",
      fehler: "La modification n’a pas pu être enregistrée. Merci de réessayer.",
      konflikt: "Le texte a été modifié ailleurs entre-temps. La ligne affiche maintenant l’état actuel ; ta modification n’a pas été appliquée. Merci de réessayer.",
      fehlerIn: "« {titel} » : la modification n’a pas pu être enregistrée. Merci de réessayer."
    },
    es: {
      kategorien: "Categorías", katBearbeiten: "Editar categorías",
      katAria: "Editar las categorías de «{titel}»: {werte}", keine: "ninguna",
      katSuche: "Buscar categorías", katLeer: "Aún no hay categorías.",
      keinTreffer: "Nada coincide con «{q}».", zugeordnet: "{n} asignada(s)", fenster: "{art} de «{titel}»",
      sofort: "Cada cambio se guarda al momento.", speichert: "Guardando …", gespeichert: "Guardado.", fertig: "Listo",
      fehler: "No se pudo guardar el cambio. Inténtalo de nuevo.",
      konflikt: "El texto se ha modificado en otro lugar mientras tanto. La fila muestra ahora el estado actual; tu cambio no se ha aplicado. Inténtalo de nuevo.",
      fehlerIn: "«{titel}»: no se pudo guardar el cambio. Inténtalo de nuevo."
    }
  });

  // ------------------------------------------------------------ Zustand
  /* Gemerkt (E11) je Website (P.ansicht, app/ansichten.js): die Sortierung der Liste (Seite `texte`). */
  function gemerkt() {
    var w = P.ansicht.lesen("texte");
    return sortGueltig({ spalte: w.sortierung, richtung: w.richtung }) || { spalte: "bearbeitet", richtung: "ab" };
  }
  function sortGueltig(s) {
    return s && SPALTEN[s.spalte] && (s.richtung === "auf" || s.richtung === "ab") ? { spalte: s.spalte, richtung: s.richtung } : null;
  }

  /** Einen neuen Text anlegen und gleich im Editor öffnen; der Editor wählt den Titel
   *  (P.textTitelWaehlen, seiten/text.js). Ein zweiter Klick während des Anlegens zählt nicht. */
  var anlegenLaeuft = false;
  P.neuerText = function () {
    if (anlegenLaeuft) return;
    anlegenLaeuft = true;
    Verbindung.befehl("text_anlegen", { titel: t("texte.ohneTitel"), bloecke: [{ art: "absatz", text: "" }] }).then(function (x) {
      anlegenLaeuft = false;
      var e = (P.zustand.daten || {}).texte;
      if (e && e.wert) { var kopf = Object.assign({}, x); delete kopf.bloecke; e.wert.unshift(kopf); } else B.neuLaden("texte");
      P.textTitelWaehlen = x.id;
      P.navigiere("text", x.id);
    }, function (f) { anlegenLaeuft = false; B.toast(f.text, null, true); });
  };

  // ------------------------------------------------------------ Adresse
  /* Die Auswahl der Chip-Zeile steht in der Adresse und nur dort: `art` (texte, seiten, beitraege; ohne:
   * alle) und `kategorie` (eine oder mehrere Kennungen, mit Komma). `sortierung` gilt, solange der
   * Parameter in der Adresse steht. */
  var ARTEN = ["alle", "texte", "seiten", "beitraege"];
  function abfrage() { try { return new URLSearchParams(location.search); } catch (e) { return null; } }
  function adresseSetzen(q) {
    var rest = q.toString();
    try { history.replaceState(history.state, "", location.pathname + (rest ? "?" + rest : "") + location.hash); } catch (e) {}
  }
  function abfrageOhne(namen) {
    var q = abfrage();
    if (!q || !namen.some(function (n) { return q.has(n); })) return;
    namen.forEach(function (n) { q.delete(n); });
    adresseSetzen(q);
  }
  /** Die Auswahl: {art, kategorien}. „Seiten“ und „Beiträge“ gibt es nur mit eingeschalteter Website
   *  (P.websiteAn, rahmen.js); ohne sie gilt immer „alle“. */
  function wahl() {
    var q = abfrage(), art = q ? q.get("art") : null, kat = q ? q.get("kategorie") : null;
    return { art: P.websiteAn() && ARTEN.indexOf(art) > 0 ? art : "alle", kategorien: kat ? kat.split(",").filter(Boolean) : [] };
  }
  function wahlSetzen(neu) {
    var w = Object.assign(wahl(), neu), q = abfrage();
    if (!q) return;
    if (w.art !== "alle") q.set("art", w.art); else q.delete("art");
    if (w.kategorien.length) q.set("kategorie", w.kategorien.join(",")); else q.delete("kategorie");
    adresseSetzen(q);
  }
  function wahlLeeren() { wahlSetzen({ art: "alle", kategorien: [] }); P.setze({ offen: null }); }
  /** Was ein Text ist: eine Seite der Website, ein Beitrag im Blog oder ein Text, der hier bleibt. */
  function artVon(x) { return x.ort === "seite" ? "seiten" : x.ort === "beitrag" ? "beitraege" : "texte"; }
  function sortierungAusAdresse() {
    var q = abfrage(), s = q ? q.get("sortierung") : null;
    return s && SPALTEN[s] ? { spalte: s, richtung: SPALTEN[s].richtung } : null;
  }

  // ------------------------------------------------------------ Daten
  function texteDaten() { return B.daten("texte", "texte_liste"); }
  function taxDaten() { return B.daten("taxonomie", "taxonomie_liste"); }
  function tax() { var e = taxDaten(); return e.wert || { kategorien: [] }; }
  function liste() { return texteDaten().wert || []; }
  function name(l, id) { var x = l.find(function (y) { return y.id === id; }); return x ? x.name : null; }
  function begriff(l, id) { return (l || []).find(function (x) { return x.id === id; }); }

  /** Stand eines Texts für die Spalte Status: auf der Website (online) oder nicht. */
  function online(x) { return x.status && x.status.website ? x.status.website === "online" : !!x.veroeffentlicht; }
  /** Geplant (ab 1.0.0): vorgemerkt mit „Erscheint am“ in der Zukunft. */
  function geplant(x) { return !!(x.status && x.status.website === "geplant"); }

  /* Spalten der Liste mit Sortierschlüssel und Vorgaberichtung („auf“: A–Z, alt–neu; „ab“: neueste,
   * meiste zuerst). Leere Werte stehen in beiden Richtungen hinten. */
  var SPALTEN = {
    titel: { richtung: "auf", wert: function (x) { return String(x.titel || ""); }, text: true },
    kategorie: { richtung: "auf", wert: function (x, k) { var n = (x.kategorien || []).map(function (id) { return name(k.kategorien, id); }).filter(Boolean).sort(vergleichText); return n.length ? n[0] : null; }, text: true },
    status: { richtung: "auf", wert: function (x) { return online(x) ? 2 : geplant(x) ? 1 : 0; } },
    woerter: { richtung: "ab", wert: function (x) { return +x.woerter || 0; } },
    bearbeitet: { richtung: "ab", wert: function (x) { return x.geaendert || null; } }
  };
  function vergleichText(a, b) { return String(a).localeCompare(String(b), P.sprache(), { numeric: true, sensitivity: "base" }); }
  /** Sortiert eine Kopie; bei Gleichstand zuletzt bearbeitet zuerst, dann nach Titel. */
  function sortiert(l, s, k) {
    var sp = SPALTEN[s.spalte], dreh = s.richtung === "ab" ? -1 : 1;
    function vergleich(a, b) {
      var x = sp.wert(a, k), y = sp.wert(b, k);
      if (x == null || y == null) return x == null && y == null ? 0 : x == null ? 1 : -1;
      var r = sp.text ? vergleichText(x, y) : x < y ? -1 : x > y ? 1 : 0;
      return r * dreh;
    }
    return l.map(function (x, i) { return { x: x, i: i }; }).sort(function (a, b) {
      return vergleich(a.x, b.x) || String(b.x.geaendert || "").localeCompare(String(a.x.geaendert || "")) || vergleichText(a.x.titel || "", b.x.titel || "") || a.i - b.i;
    }).map(function (y) { return y.x; });
  }
  /** Die wirksame Sortierung: die der Adresse, sonst die gemerkte. */
  function sortierung() { return sortierungAusAdresse() || gemerkt(); }
  /** Nach einer Spalte sortieren: wieder dieselbe Spalte kehrt die Richtung um. Gemerkt; der
   *  Parameter der Adresse gilt danach nicht mehr. */
  function sortieren(spalte) {
    var jetzt = sortierung();
    var neu = jetzt.spalte === spalte ? { spalte: spalte, richtung: jetzt.richtung === "auf" ? "ab" : "auf" } : { spalte: spalte, richtung: SPALTEN[spalte].richtung };
    abfrageOhne(["sortierung"]);
    P.zustand.offen = null;
    P.ansicht.setzen("texte", { sortierung: neu.spalte, richtung: neu.richtung });
  }
  /** Der Kopf einer sortierbaren Spalte: ein Knopf mit dem Namen und der Richtung; th trägt aria-sort. */
  function spaltenKopf(spalte, titel) {
    var s = sortierung(), an = s.spalte === spalte, richtung = an ? s.richtung : null;
    return {
      titel: h("button", { class: "tx-sort", type: "button", "data-k": "tx-sort-" + spalte, "data-an": an ? "1" : null,
        title: t("txl.sortNach", { s: titel }), onClick: function () { sortieren(spalte); } },
        h("span", null, titel), icon(an ? (richtung === "auf" ? "caret-up" : "caret-down") : "caret-up-down", null, { kraeftig: true, class: "tx-sort-pfeil" })),
      sortierung: an ? (richtung === "auf" ? "ascending" : "descending") : "none"
    };
  }
  /** „Sortieren“ als Menü für schmale Breiten (dort fehlen die Spaltenköpfe). */
  function sortMenue() {
    var s = sortierung(), id = "tx-sortieren", offen = B.istOffen(id);
    var namen = { titel: t("texteSeite.spTitel"), kategorie: t("texteSeite.spEinordnung"), status: t("txl.spStatus"), woerter: t("txl.spWoerter"), bearbeitet: t("texteSeite.spBearbeitet") };
    return h("span", { class: "tx-sortmenue" }, B.menue({ id: id, name: t("txl.sortieren"), breite: "min(280px, calc(100vw - 32px))",
      knopf: h("button", { class: "btn btn-ghost btn-icon pb-iknopf", type: "button", "data-k": "tx-sortieren", title: t("txl.sortieren"), "aria-label": t("txl.sortieren"),
        "aria-haspopup": "menu", "aria-expanded": String(offen), onClick: B.umschalten(id) }, icon("sort-ascending")),
      inhalt: Object.keys(SPALTEN).filter(function (sp) { return sp !== "status" || P.websiteAn(); }).map(function (sp) {
        var an = s.spalte === sp;
        return h("button", { class: "pb-menue-eintrag", role: "menuitemradio", type: "button", "aria-checked": String(an), "data-k": "tx-sortieren-" + sp,
          onClick: function (ev) { P.stopp(ev); sortieren(sp); B.fokus("tx-sortieren"); } },
          icon(an ? (s.richtung === "auf" ? "arrow-up" : "arrow-down") : "minus", an ? null : "visibility:hidden"), h("span", null, namen[sp]),
          an ? h("span", { class: "pb-unsichtbar" }, t(s.richtung === "auf" ? "txl.aufsteigend" : "txl.absteigend")) : null);
      }) }));
  }

  function woerterText(n) { return n === 1 ? t("texte.einWort") : t("texte.nWoerter", { n: P.zahl(n || 0) }); }

  // ------------------------------------------------------------ Aktionen
  var umbenennungen = Object.create(null);
  // Auch direkte Editorwege warten auf eigene Titeländerungen, bevor sie die Revision lesen.
  P.textUmbenennung = function (id) { return umbenennungen[id] || null; };
  function umbenennenStarten(x) {
    if (umbenennungen[x.id]) { B.toast(t("txEin.speichert")); return; }
    P.setze({ offen: null, texteUmbenennen: { id: x.id, wert: x.titel, text: x } });
    P.danach(function () { var el = document.querySelector('[data-k="tx-umbenennen"]'); if (el) { el.focus(); el.select(); } });
  }
  function umbenennenFertig(uebernehmen) {
    var u = P.zustand.texteUmbenennen;
    if (!u) return;
    if (umbenennungen[u.id]) { B.toast(t("txEin.speichert")); return; }
    P.setze({ texteUmbenennen: null });
    var x = u.text || liste().find(function (y) { return y.id === u.id; });
    var neu = String(u.wert || "").trim();
    if (!uebernehmen || !x || !neu || neu === x.titel) return;
    var alt = x.titel;
    // Zuerst eigene ausstehende Editorarbeit sichern. Der neue Titel erscheint erst,
    // wenn der Server ihn bestätigt; mehrere gleichzeitige Umbenennungen bleiben gesperrt.
    var bereit = P.textSichern ? P.textSichern(x.id) : Promise.resolve(null);
    var auftrag = bereit.then(function (revision) {
      return Verbindung.befehl("text_umbenennen", { id: x.id, titel: neu, revision: revision == null ? x.revision : Math.max(x.revision, revision) });
    }).then(function (k) {
      Object.assign(x, k); listenAuffrischen(); P.planen();
      B.toast(t("texte.umbenannt", { titel: neu }));
    }, function (f) {
      x.titel = alt; P.planen();
      if (f && f.code === "konflikt") {
        // Wie beim Speichern der Einordnung: Stand des Servers holen, nichts überschreiben.
        var nachladen = Verbindung.befehl("text_lesen", { id: x.id }).then(function (k) {
          var kopf = Object.assign({}, k); delete kopf.bloecke; Object.assign(x, kopf); P.planen();
        }, function () { B.neuLaden("texte"); });
        B.toast(t("txEin.konflikt"), null, true);
        return nachladen;
      }
      B.toast(B.fehlerText(f), null, true);
    });
    umbenennungen[x.id] = auftrag;
    function fertig() { if (umbenennungen[x.id] === auftrag) delete umbenennungen[x.id]; P.planen(); }
    auftrag.then(fertig, fertig);
  }
  function duplizieren(x) {
    Verbindung.befehl("text_duplizieren", { id: x.id }).then(function (k) {
      delete k.bloecke;
      listenAuffrischen();
      kategorienAuffrischen();
      B.toast(t("texte.dupliziert", { titel: x.titel }));
    }, function (f) { B.toast(B.fehlerText(f), null, true); });
  }
  /** „In den Papierkorb“ legt den Text ohne Rückfrage in den Papierkorb (30 Tage,
   *  im Fuß der Seitenleiste); die Meldung bietet „Rückgängig“ (text_wiederherstellen), wie bei den Dateien der
   *  Bibliothek. Der Fokus geht an die Zeile, die nachrückt, sonst an „Neuer Text“. */
  function loeschen(x) {
    var l = liste(), i = l.indexOf(x);
    var zeilen = [].slice.call(document.querySelectorAll('[data-k^="tx-zeile-"]')), nr = zeilen.findIndex(function (z) { return z.getAttribute("data-k") === "tx-zeile-" + x.id; });
    var nach = nr >= 0 ? zeilen[nr + 1] || zeilen[nr - 1] : null;
    if (i >= 0) l.splice(i, 1);
    P.setze({ offen: null });
    B.fokus(nach ? "tx-oeffnen-" + nach.getAttribute("data-k").slice("tx-zeile-".length) : "tx-neu");
    Verbindung.befehl("text_loeschen", { id: x.id }).then(function () {
      listenAuffrischen();
      kategorienAuffrischen(); B.neuLaden("texte-papierkorb");
      B.toast(t("pk.gelegt", { titel: x.titel || t("r.ohneTitel") }), P.textePapierkorb ? function () { P.textePapierkorb.wiederherstellen(x).catch(function () {}); } : null);
    }, function (f) { if (i >= 0) l.splice(i, 0, x); P.planen(); B.toast(B.fehlerText(f), null, true); });
  }
  // ------------------------------------------------------------ Teile eines Eintrags
  /** Liest die Liste im Hintergrund neu: Die Zeilen bleiben stehen (kein Skelett), der Fokus auch. */
  function listenAuffrischen() {
    B.daten("texte", "texte_liste", {}, true);
  }
  function kategorienAuffrischen() { B.daten("taxonomie", "taxonomie_liste", {}, true); }
  /** Das Menü „⋯“ einer Zeile (E11): Öffnen, Umbenennen, Angaben, dann was es nur hier gibt
   *  (Duplizieren) und zuletzt „In den Papierkorb“ (ohne Rückfrage, mit „Rückgängig“). */
  function menueVon(x) {
    var knopf = "tx-mehr-" + x.id;
    // Tasten bleiben in der Hülle (Enter öffnet sonst die Zeile), Esc aber erreicht den Rahmen und schließt das Menü.
    return h("div", { class: "tx-mehr", onClick: P.stopp, onKeydown: ohneEsc },
      B.zeilenMenue({ id: "text:" + x.id, k: knopf, name: t("b.mehr") + ": " + (x.titel || t("r.ohneTitel")),
        eintraege: [{ icon: "file-text", text: t("ui081.oeffnen"), k: "tx-text-oeffnen-" + x.id, onClick: function () { P.navigiere("text", x.id); } }].concat([
          { icon: "pencil-simple-line", text: t("texte.umbenennen"), k: "tx-umbenennen-" + x.id, onClick: function () { umbenennenStarten(x); } },
          // Der Editor mit dem Seitenfeld „Angaben“ (Kurzbeschreibung, Kategorien, Titelbild).
          { icon: "tag", text: t("txl.angaben"), k: "tx-text-zuordnung-" + x.id,
            onClick: function () { P.navigiere("text", x.id); P.danach(function () { B.kontextOeffnen("text"); }); } },
          // Der ganze Verlauf im Fenster (bis 1.0.0 ein Symbol an der Kachel mit einer Kurzübersicht).
          { icon: "clock-counter-clockwise", text: t("ts.verlauf"), k: "tx-verlauf-" + x.id, onClick: function () { P.textstatus.verlaufFensterOeffnen(x, knopf); } },
          "-",
          { icon: "copy", text: t("texte.duplizieren"), k: "tx-duplizieren-" + x.id, onClick: function () { duplizieren(x); } },
          "-",
          { icon: "trash", text: t("pk.menue"), k: "tx-papierkorb-" + x.id, onClick: function () { loeschen(x); } }
        ]) }));
  }
  // ------------------------------------------------------------ Einordnung in der Übersicht
  /* Offen ist höchstens ein Auswahlfenster (P.zustand.offen === EIN), sein Zustand liegt in
   * P.zustand.texteEin = {id, q, aktiv, frisch, meldung}. Gespeichert wird je Text nacheinander:
   * `wunsch` hält die Kategorien, die der Benutzer gewählt und der Server noch nicht bestätigt hat; die Zeile zeigt immer den Textkopf, also den gespeicherten Stand. */
  var EIN = "tx-ein";
  var speicher = {};
  function zst(id) { return speicher[id] || (speicher[id] = { laeuft: false, wunsch: null }); }
  function ein() { var z = P.zustand.texteEin; return P.zustand.offen === EIN && z ? z : null; }
  /** Hält Tasten von der Zeile fern (Enter öffnet sie), lässt aber Esc zum Rahmen durch. */
  function ohneEsc(e) { if (e.key !== "Escape") P.stopp(e); }
  function feldK(id) { return "tx-ein-kategorien-" + id; }
  function gleich(a, b) { return a.length === b.length && a.every(function (x, i) { return x === b[i]; }); }
  /** Was das Fenster als gewählt zeigt: der Wunsch, solange er unterwegs ist, sonst der Textkopf. */
  function auswahl(x) { return (zst(x.id).wunsch || x.kategorien || []).slice(); }
  function grundform(s) { return String(s || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase(); }
  function textVon(id) { return liste().find(function (y) { return y.id === id; }) || null; }

  function einOeffnen(x) {
    // Der Fokus geht ins Suchfeld, sobald das Fenster an seinem Platz steht (einPlatzieren).
    P.setze({ offen: EIN, texteEin: { id: x.id, q: "", aktiv: -1, frisch: true, meldung: null, pos: null, fokusStart: true } });
  }
  /** Schließt das Fenster; mit `zurueck` geht der Fokus an das Feld, das es geöffnet hat (bei Esc,
   *  „Fertig“ und Klick daneben, damit er nicht verloren geht). */
  function einSchliessen(zurueck) {
    var z = P.zustand.texteEin;
    P.setze({ offen: P.zustand.offen === EIN ? null : P.zustand.offen, texteEin: null });
    if (zurueck && z) P.danach(function () { var el = document.querySelector(P.auswahl("data-k", feldK(z.id))); if (el) el.focus({ preventScroll: true }); });
  }
  function meldung(id, art, text) {
    var z = P.zustand.texteEin;
    if (z && z.id === id) { z.meldung = { art: art, text: text || null }; P.planen(); return true; }
    return false;
  }
  /** Schaltet eine Kategorie im Fenster um und speichert sofort. */
  function einUmschalten(x, begriff) {
    var l = auswahl(x), i = l.indexOf(begriff);
    if (i >= 0) l.splice(i, 1); else l.push(begriff);
    zst(x.id).wunsch = l;
    senden(x);
    P.planen();
  }
  /** Schickt, was noch nicht gespeichert ist, mit der Revision der Zeile an text_speichern
   *  (wie der Editor). Läuft schon eine Speicherung, geht der Rest danach hinterher. */
  function senden(x) {
    var S = zst(x.id);
    if (S.laeuft) return;
    if (!S.wunsch || gleich(S.wunsch, x.kategorien || [])) { S.wunsch = null; meldung(x.id, "gespeichert"); return; }
    var arg = { id: x.id, revision: x.revision, kategorien: S.wunsch.slice() };
    S.laeuft = true;
    meldung(x.id, "speichert");
    Verbindung.befehl("text_speichern", arg).then(function (k) {
      S.laeuft = false;
      var kopf = Object.assign({}, k); delete kopf.bloecke;
      Object.assign(x, kopf);
      if (S.wunsch && gleich(S.wunsch, arg.kategorien)) S.wunsch = null;
      if (S.wunsch) senden(x); else meldung(x.id, "gespeichert");
      P.planen();
    }, function (f) {
      S.laeuft = false; S.wunsch = null;
      if (f && f.code === "konflikt") {
        // Nichts überschreiben: den Stand des Servers holen und zeigen, der Benutzer entscheidet neu.
        Verbindung.befehl("text_lesen", { id: x.id }).then(function (k) {
          var kopf = Object.assign({}, k); delete kopf.bloecke; Object.assign(x, kopf); P.planen();
        }, function () { B.neuLaden("texte"); });
        if (!meldung(x.id, "fehler", t("txEin.konflikt"))) B.toast(t("txEin.fehlerIn", { titel: x.titel }), null, true);
        return;
      }
      var grund = f && f.code !== "netz" && f.text ? B.fehlerText(f) : null;
      var offen = meldung(x.id, "fehler", t("txEin.fehler") + (grund ? " " + grund : ""));
      if (f && (f.code === "nicht_gefunden" || f.status === 404)) { B.neuLaden("texte"); offen = false; }
      else if (f && f.code === "ungueltig") B.daten("taxonomie", "taxonomie_liste", {}, true); // eine Kategorie ist inzwischen gelöscht
      if (!offen) B.toast(t("txEin.fehlerIn", { titel: x.titel }) + (grund ? " " + grund : ""), null, true);
      P.planen();
    });
  }

  /** Die Kategorien einer Zeile als Knopf, der das Auswahlfenster öffnet. */
  function feldKnopf(x, inhalt, werte) {
    var offen = !!ein() && ein().id === x.id;
    return h("button", {
      type: "button", class: "tx-feld tx-feld-kat", "data-k": feldK(x.id), "aria-haspopup": "dialog", "aria-expanded": String(offen), "aria-controls": offen ? "tx-ein" : null,
      title: t("txEin.katBearbeiten"),
      "aria-label": t("txEin.katAria", { titel: x.titel, werte: werte.length ? werte.join(", ") : t("txEin.keine") }),
      onClick: function (e) { P.stopp(e); if (offen) einSchliessen(true); else einOeffnen(x); },
      onKeydown: ohneEsc
    }, inhalt, icon("pencil-simple", null, { class: "tx-feld-stift" }));
  }

  /** Das Auswahlfenster am Feld (fest positioniert, damit kein Scrollbereich es abschneidet). */
  function einFenster() {
    var z = ein();
    if (!z) { if (P.zustand.texteEin && P.zustand.offen !== EIN) P.zustand.texteEin = null; return null; }
    var x = textVon(z.id), k = tax();
    if (!x) { P.zustand.texteEin = null; P.zustand.offen = null; return null; }
    var alle = k.kategorien;
    var gewaehlt = auswahl(x);
    /** Die Treffer zur Suche, immer aus dem aktuellen Suchtext (Tasten können schneller sein als das Zeichnen). */
    function treffer() { var q = grundform(z.q.trim()); return q ? alle.filter(function (b) { return grundform(b.name).indexOf(q) >= 0; }) : alle; }
    var gezeigt = treffer();
    if (z.aktiv >= gezeigt.length) z.aktiv = gezeigt.length - 1;
    var frisch = z.frisch; z.frisch = false;
    /** Fokus sofort auf den Eintrag `i` (−1: Suchfeld), ohne Neuaufbau; die Kästchen
     *  wandern mit einem einzigen Tab-Halt (roving tabindex). */
    function optionen() { return Array.prototype.slice.call(document.querySelectorAll("#tx-ein-liste > .pb-check")); }
    function fokus(i) {
      var l = optionen();
      var el = i < 0 ? document.querySelector('[data-k="tx-ein-suche"]') : l[i];
      if (!el) return;
      z.aktiv = i;
      if (i >= 0) l.forEach(function (o) { o.setAttribute("tabindex", o === el ? "0" : "-1"); });
      el.focus();
      if (el.scrollIntoView) el.scrollIntoView({ block: "nearest" });
    }
    /** Pfeile, Pos1 und Ende; `ich` ist der Eintrag mit dem Fokus (fehlt im Suchfeld). */
    function tasten(e, ich) {
      var l = optionen(), i = ich ? l.indexOf(ich) : -1;
      if (e.key === "ArrowDown") { e.preventDefault(); if (l.length) fokus(Math.min(i + 1, l.length - 1)); }
      else if (e.key === "ArrowUp") { e.preventDefault(); fokus(i - 1); }
      else if (e.key === "Home" && i >= 0) { e.preventDefault(); fokus(0); }
      else if (e.key === "End" && i >= 0) { e.preventDefault(); fokus(l.length - 1); }
      else if (i >= 0 && e.key.length === 1 && e.key !== " " && !e.ctrlKey && !e.metaKey && !e.altKey) {
        // Weitertippen sucht: Das Zeichen landet im Suchfeld.
        z.aktiv = -1; var s = document.querySelector('[data-k="tx-ein-suche"]'); if (s) s.focus();
      }
    }
    var stand = z.meldung || { art: "bereit" };
    var standText = stand.art === "speichert" ? t("txEin.speichert") : stand.art === "gespeichert" ? t("txEin.gespeichert") : stand.art === "fehler" ? stand.text : t("txEin.sofort");
    var leer = !alle.length
      ? h("p", { class: "tx-ein-hinweis" }, t("txEin.katLeer"),
        " ", h("button", { type: "button", onClick: function () { einSchliessen(false); P.kategorienVerwalten(feldK(x.id)); } }, t("tax.verwalten")))
      : !gezeigt.length ? h("p", { class: "tx-ein-hinweis", role: "status" }, t("txEin.keinTreffer", { q: z.q.trim() })) : null;
    var titelArt = t("txEin.kategorien");
    return h("div", { style: "display:contents" },
      h("div", { class: "pb-schleier", onClick: function () { einSchliessen(true); } }),
      h("div", {
        class: "tx-ein", id: "tx-ein", role: "dialog", "aria-label": t("txEin.fenster", { art: titelArt, titel: x.titel }), tabindex: "-1", "data-frisch": frisch ? "1" : null,
        // Jedes Zeichnen baut das Fenster neu: gleich am letzten Platz, damit der Fokus darin bleiben kann.
        style: z.pos ? "left:" + z.pos.x + "px;top:" + z.pos.y + "px;visibility:visible" : null,
        onClick: P.stopp,
        onKeydown: function (e) {
          // Esc schließt mit Fokus zurück zum Feld (der allgemeine Esc des Rahmens gäbe ihn nicht zurück).
          if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); einSchliessen(true); return; }
          if (e.key === "Tab") {
            // Der Fokus bleibt im Fenster, bis es geschlossen wird (Esc, „Fertig“, Klick außerhalb).
            var f = Array.prototype.slice.call(e.currentTarget.querySelectorAll('input, button:not([disabled]):not([tabindex="-1"])'));
            if (!f.length) return;
            var i = f.indexOf(document.activeElement);
            if (e.shiftKey && i <= 0) { e.preventDefault(); f[f.length - 1].focus(); }
            else if (!e.shiftKey && i === f.length - 1) { e.preventDefault(); f[0].focus(); }
          }
        }
      },
        h("div", { class: "tx-ein-kopf" },
          h("span", { class: "tx-ein-kopf-zeile" }, h("b", null, titelArt), gewaehlt.length ? h("small", null, t("txEin.zugeordnet", { n: gewaehlt.length })) : null),
          h("span", { class: "tx-ein-text", title: x.titel }, x.titel)),
        h("label", { class: "tx-ein-suche" }, icon("magnifying-glass"),
          h("input", {
            class: "input", type: "search", "data-k": "tx-ein-suche", value: z.q, autocomplete: "off", spellcheck: "false",
            placeholder: t("txEin.katSuche"), "aria-label": t("txEin.katSuche"), "aria-controls": "tx-ein-liste",
            onInput: function (e) { z.q = e.target.value; z.aktiv = -1; P.planen(); },
            onKeydown: function (e) {
              if (e.key === "Enter") { e.preventDefault(); var tr = treffer(); if (tr.length) einUmschalten(x, tr[0].id); }
              else tasten(e, null);
            }
          })),
        leer || h("div", { class: "tx-ein-liste", id: "tx-ein-liste", role: "group", "aria-label": titelArt, "data-scroll": "tx-ein-liste" }, gezeigt.map(function (b, i) {
          var an = gewaehlt.indexOf(b.id) >= 0;
          return h("button", {
            class: "pb-check", type: "button", role: "checkbox", "aria-checked": String(an), "data-k": "tx-ein-opt-" + b.id,
            tabindex: i === Math.max(z.aktiv, 0) ? "0" : "-1",
            onFocus: function () { z.aktiv = i; },
            onClick: function () { z.aktiv = i; einUmschalten(x, b.id); },
            onKeydown: function (e) { tasten(e, e.currentTarget); }
          }, h("span", { class: "pb-check-kasten" }, an ? icon("check", "font-size:11px", { kraeftig: true }) : null), h("span", { class: "pb-check-name" }, B.begriffslabel(b, { icon: "folder-simple" })));
        })),
        h("div", { class: "tx-ein-fuss" },
          h("span", { class: "tx-ein-stand", "data-art": stand.art, "data-k": null, role: stand.art === "fehler" ? "alert" : "status", "aria-live": stand.art === "fehler" ? "assertive" : "polite" },
            stand.art === "fehler" ? icon("warning-circle") : stand.art === "speichert" ? icon("circle-notch") : stand.art === "gespeichert" ? icon("check-circle") : null,
            h("span", null, standText)),
          B.knopf({ text: t("txEin.fertig"), k: "tx-ein-fertig", onClick: function () { einSchliessen(true); } }))));
  }
  /** Setzt das Fenster an sein Feld: darunter, sonst darüber, immer im Fenster des Browsers. */
  function einPlatzieren() {
    var pop = document.getElementById("tx-ein"), z = ein();
    if (!pop || !z) return;
    var a = document.querySelector(P.auswahl("data-k", feldK(z.id)));
    if (!a) { pop.style.visibility = "hidden"; return; }
    var r = a.getBoundingClientRect(), w = pop.offsetWidth, hh = pop.offsetHeight, vw = document.documentElement.clientWidth, vh = window.innerHeight;
    var x = Math.min(Math.max(8, r.left), vw - w - 8), y = r.bottom + 6;
    if (y + hh > vh - 8) y = r.top - hh - 6 >= 8 ? r.top - hh - 6 : Math.max(8, vh - hh - 8);
    z.pos = { x: Math.round(x), y: Math.round(y) };
    pop.style.left = z.pos.x + "px"; pop.style.top = z.pos.y + "px"; pop.style.visibility = "visible";
    if (z.fokusStart) { z.fokusStart = false; var su = pop.querySelector('[data-k="tx-ein-suche"]'); if (su) su.focus(); }
  }
  document.addEventListener("scroll", function () { if (ein()) einPlatzieren(); }, true);
  window.addEventListener("resize", function () { if (ein()) einPlatzieren(); });

  function kicker(x, k) {
    var namen = (x.kategorien || []).map(function (id) { return begriff(k.kategorien, id); }).filter(Boolean);
    var werte = namen.map(function (y) { return y.name; });
    return feldKnopf(x, namen.length ? namen.map(function (b) { return B.begriffslabel(b, { icon: "folder-simple", klasse: "tx-kategorie-label" }); }) : ohneKategorie(), werte);
  }
  /** Statt einer leeren Zelle (E11), gedämpft wie im Blog. */
  function ohneKategorie() { return h("span", { class: "tx-feld-leer tx-ohne-kat" }, t("texte.ohneKat")); }

  function titel(x) {
    var u = P.zustand.texteUmbenennen;
    if (u && u.id === x.id) {
      return h("input", {
        class: "tx-umbenennen", "data-k": "tx-umbenennen", value: u.wert, "aria-label": t("texte.titelFeld"),
        onClick: P.stopp,
        onInput: function (e) { u.wert = e.target.value; },
        onKeydown: function (e) {
          e.stopPropagation();
          if (e.key === "Enter") { e.preventDefault(); umbenennenFertig(true); }
          else if (e.key === "Escape") { e.preventDefault(); umbenennenFertig(false); }
        },
        onBlur: function () {
          // Ein Neuaufbau ersetzt das Feld; nur ein echtes Verlassen übernimmt den Namen.
          setTimeout(function () {
            var akt = document.activeElement;
            if (P.zustand.texteUmbenennen === u && !(akt && akt.dataset && akt.dataset.k === "tx-umbenennen")) umbenennenFertig(true);
          }, 0);
        }
      });
    }
    return h("span", { class: "tx-titel", lang: P.sprache() }, x.titel);
  }

  /** Status (E11): „Auf der Website“, „Geplant“ mit dem Zeitpunkt, sonst „Nicht veröffentlicht“; der
   *  Tooltip nennt den genauen Stand der Website (etwa „Vorgemerkt“). */
  function statusZelle(x) {
    var a = online(x) ? "website" : geplant(x) ? "geplant" : "nicht";
    var w = x.status && x.status.website ? P.textstatus.standName(x.status) : null;
    return h("span", { class: "tx-status-zelle", "data-k": "tx-status-" + x.id },
      h("span", { class: "tx-stand", "data-stand": a, title: w }, t("txl.status_" + a, { zeit: geplant(x) ? P.zeit(x.status.erscheintAm, "kurz") : "" })),
      // Passwortschutz des Beitrags („Verschlüsselt“, „Passwort neu setzen“; app/beitragsschutz.js).
      P.schutz ? P.schutz.chip(x) : null);
  }
  /** Die ganze Zeile öffnet den Text (Klick); mit der Tastatur der Titel als Link (Enter,
   *  Leertaste). Was in der Zeile selbst bedient wird (Felder, Menüs, Chips), öffnet nichts. */
  function oeffnenKlick(x) {
    return function (e) {
      if (e.target.closest && e.target.closest("a, button, input, select, textarea, [role=dialog], [role=menu]")) return;
      if (P.zustand.texteUmbenennen && P.zustand.texteUmbenennen.id === x.id) return;
      P.navigiere("text", x.id);
    };
  }
  function titelLink(x, inhalt) {
    return h("a", { class: "tx-titel-link", href: P.adresse("text", x.id), "data-k": "tx-oeffnen-" + x.id, lang: x.sprache || null,
      onKeydown: function (e) { if (e.key === " ") { e.preventDefault(); P.navigiere("text", x.id); } } }, inhalt);
  }
  /** Titel einer Zeile: das Symbol der Art (an der ersten Zeile), Titel (Link); darunter die
   *  Kurzbeschreibung. Beim Umbenennen steht dort das Feld. Für Vorlesende nennt ein unsichtbares Wort
   *  die Art, wenn es eine Seite oder ein Beitrag ist. */
  function titelZelle(x) {
    var u = P.zustand.texteUmbenennen, umb = u && u.id === x.id, art = artVon(x);
    return h("span", { class: "pb-zelle tx-zelle-titel", "data-art": art }, dokSymbol(x),
      h("span", { class: "pb-zelle-text" },
        art !== "texte" && P.websiteAn() ? h("span", { class: "pb-unsichtbar" }, t("txl.ist_" + art) + ": ") : null,
        umb ? titel(x) : titelLink(x, titel(x)),
        x.beschreibung ? h("small", { class: "tx-unterzeile" }, h("span", { class: "tx-beschreibung" }, x.beschreibung)) : null));
  }
  /** Text: das Glyph der Suche bei „Zuletzt bearbeitete Texte“ (suche.js); Seite: das der Website;
   *  Beitrag: das des Blogs. 20 px, gedämpft. */
  var ART_SYMBOL = { texte: "file-text", seiten: "globe-simple", beitraege: "article" };
  function dokSymbol(x) { var art = x && P.websiteAn() ? artVon(x) : "texte"; return icon(ART_SYMBOL[art], null, { class: "tx-dok", title: art === "texte" ? null : t("txl.ist_" + art) }); }
  /** Die Liste als Tabelle (E11): Titel · Kategorie · Status · Wörter · Zuletzt bearbeitet · ⋯, jede
   *  Spalte sortierbar (Knopf im Spaltenkopf, aria-sort). */
  function tabelle(gezeigt, k) {
    function sp(id, titel, o) { var s = spaltenKopf(id, titel); return Object.assign({ id: id, titel: s.titel, sortierung: s.sortierung }, o || {}); }
    return B.tabelle({ name: t("texteSeite.tabelle"), k: "tx-tabelle",
      spalten: [sp("titel", t("texteSeite.spTitel")), sp("kategorie", t("texteSeite.spEinordnung"), { breite: "22%" }), P.websiteAn() ? sp("status", t("txl.spStatus"), { breite: "160px", prio: 2 }) : null,
        sp("woerter", t("txl.spWoerter"), { breite: "96px", rechts: true, prio: 3 }), sp("bearbeitet", t("texteSeite.spBearbeitet"), { breite: "176px" })].filter(Boolean),
      zeilen: gezeigt.map(function (x) {
        return { id: x.id, k: "tx-zeile-" + x.id, attr: { class: "tx-zeile", onClick: oeffnenKlick(x) },
          zellen: {
            titel: titelZelle(x),
            kategorie: h("span", { class: "tx-labelgruppe" }, kicker(x, k)),
            status: statusZelle(x),
            woerter: h("span", { class: "tx-woerter", title: woerterText(x.woerter), "data-einheit": t("txl.spWoerter") }, P.zahl(x.woerter || 0)),
            bearbeitet: h("time", { class: "tx-datum", datetime: x.geaendert }, P.zeit(x.geaendert, "kurz"))
          },
          aktion: menueVon(x) };
      }) });
  }

  // ------------------------------------------------------------ Seite
  /** Die Chip-Zeile neben dem Titel (Reiter des Seitenkopfs): mit Website „Alle · Texte · Seiten ·
   *  Beiträge“, dann „Kategorie ▾“ und schmal „Sortieren“. Kennungen tx-art-<art>, tx-kategorie,
   *  im Menü tx-kategorie-<id>, tx-kategorie-alle und tx-kategorie-verwalten. */
  function chips(alle, k) {
    var w = wahl(), l = [];
    if (P.websiteAn()) l = ARTEN.map(function (art) {
      return { id: art, text: t("txl.art_" + art), an: w.art === art, k: "tx-art-" + art, onClick: function () { wahlSetzen({ art: art }); P.setze({ offen: null }); } };
    });
    l.push(kategorieChip(alle, k, w));
    l.push(sortMenue());
    return l;
  }
  /** „Kategorie ▾“: ein Menü mit allen Kategorien und ihrer Zahl; mehrere wählbar (eine davon genügt),
   *  das Menü bleibt dabei offen; darunter „Kategorien verwalten …“ (auch ohne Kategorien). Der Chip nennt die Wahl („Kategorie: Essay“, „Kategorie · 2“). */
  function kategorieChip(alle, k, w) {
    var id = "tx-kategorie", offen = B.istOffen(id);
    var gew = w.kategorien.map(function (x) { return begriff(k.kategorien, x); }).filter(Boolean);
    var name = !gew.length ? t("txl.katChip") : gew.length === 1 ? t("txl.katEine", { name: gew[0].name }) : t("txl.katMehrere", { n: P.zahl(gew.length) });
    // Eine Kategorie gewählt: Das Wort davor („Kategorie: “) ist ein eigener Teil; auf dem Handy steht
    // nur der Name im gewählten Chip (seiten-listen.css), der ganze Text bleibt der Name für Vorlesende.
    var ab = gew.length === 1 ? name.lastIndexOf(gew[0].name) : -1;
    var beschriftung = ab > 0 ? [h("span", { class: "tx-kat-vor" }, name.slice(0, ab)), name.slice(ab)] : name;
    function schalten(kid) {
      return function (ev) {
        P.stopp(ev);
        var jetzt = wahl().kategorien;
        wahlSetzen({ kategorien: jetzt.indexOf(kid) >= 0 ? jetzt.filter(function (y) { return y !== kid; }) : jetzt.concat([kid]) });
        P.planen(); B.fokus("tx-kategorie-" + kid);
      };
    }
    return B.menue({ id: id, name: t("texte.kategorien"), links: true, breite: "min(300px, calc(100vw - 32px))",
      knopf: h("button", { class: "pb-reiter-eintrag tx-kat-chip", type: "button", "data-k": id, "data-an": gew.length ? "1" : null, "aria-haspopup": "menu", "aria-expanded": String(offen),
        title: gew.length > 1 ? gew.map(function (x) { return x.name; }).join(", ") : null, "aria-label": ab > 0 ? name : null, onClick: B.umschalten(id) },
        h("span", null, beschriftung), icon("caret-down", null, { kraeftig: true, class: "tx-kat-pfeil" })),
      inhalt: [gew.length ? [h("button", { class: "pb-menue-eintrag", role: "menuitem", type: "button", "data-k": "tx-kategorie-alle",
        onClick: function (ev) { P.stopp(ev); wahlSetzen({ kategorien: [] }); P.setze({ offen: null }); B.fokus(id); } }, icon("arrow-u-up-left"), h("span", null, t("txl.katAlle"))),
        h("div", { class: "pb-menue-trenner", "aria-hidden": "true" })] : null,
        k.kategorien.map(function (x) {
          var an = w.kategorien.indexOf(x.id) >= 0, n = alle.filter(function (y) { return (y.kategorien || []).indexOf(x.id) >= 0; }).length;
          return h("button", { class: "pb-menue-eintrag", role: "menuitemcheckbox", type: "button", "aria-checked": String(an), "data-k": "tx-kategorie-" + x.id, onClick: schalten(x.id) },
            icon("check", an ? null : "visibility:hidden"), h("span", { lang: P.sprache() }, x.name), h("span", { class: "tx-kat-zahl" }, P.zahl(n)));
        }),
        k.kategorien.length ? h("div", { class: "pb-menue-trenner", "aria-hidden": "true" }) : null,
        h("button", { class: "pb-menue-eintrag", role: "menuitem", type: "button", "data-k": "tx-kategorie-verwalten", onClick: function (ev) { P.stopp(ev); P.kategorienVerwalten(id); } },
          icon("folder-simple"), h("span", null, t("tax.verwalten")))] });
  }

  /** Ab 0.19.0 gehört …/papierkorb dem Papierkorb (seiten/texte_papierkorb.js). */
  function imPapierkorb(weg) { return !!(weg && weg.teile && weg.teile[0] === "papierkorb" && P.textePapierkorb); }
  function listeBetreten() {
    ["texte", "taxonomie"].forEach(B.neuLaden);
    P.zustand.texteUmbenennen = null; P.zustand.texteEin = null;
  }
  var warKorb = null;
  function betreten(weg) { warKorb = imPapierkorb(weg); if (warKorb) P.textePapierkorb.betreten(weg); else listeBetreten(); }

  /** Solange die Website-Funktion aus ist (ab 1.0.0 die Vorgabe einer neuen Einrichtung): eine ruhige Karte
   *  unter der Liste, die die Website anbietet, mit dem Schalter zum Einschalten (P.werkstatt.websiteSetzen;
   *  danach erklärt ein Fenster die ersten Seiten). Die Textliste zeigt die Seiten der Website erst dann. */
  function websiteAngebot() {
    if (P.websiteAn() || !P.werkstatt || !P.werkstatt.websiteSetzen) return null;
    return h("section", { class: "tx-website-angebot", "data-k": "tx-website-angebot", "aria-labelledby": "tx-website-angebot-titel" },
      h("span", { class: "tx-website-angebot-icon", "aria-hidden": "true" }, icon("globe-simple")),
      h("div", { class: "tx-website-angebot-text" },
        h("h2", { id: "tx-website-angebot-titel" }, t("txl.webTitel")),
        h("p", null, t("txl.webText"))),
      B.schalter(false, function (an) { if (an) P.werkstatt.websiteSetzen(true, "tx-neu"); }, t("txl.webSchalter"), P.werkstatt.websiteLaeuft(), "tx-website-schalter"));
  }

  /** Seitenkopf nach E4: Titel mit Anzahl, daneben die Chip-Zeile (chips), rechts „Neuer Text“. */
  P.seite("texte", {
    krumen: function () { return []; },
    betreten: betreten,
    // Zwischen Alle Texte und Papierkorb bleibt es dieselbe Seite: Der Wechsel lädt wie das Betreten
    // frisch; innerhalb der Liste gilt die Auswahl der Adresse von selbst.
    wechsel: function (weg) { if (imPapierkorb(weg) !== warKorb) betreten(weg); },
    bau: function (weg) {
      if (imPapierkorb(weg)) return P.textePapierkorb.bau(weg);
      var e = texteDaten(), te = taxDaten(), k = tax(), alle = e.wert || [], w = wahl();
      // Kategorien, die es nicht mehr gibt, fallen aus der Auswahl (und aus der Adresse).
      if (te.wert && w.kategorien.some(function (id) { return !name(k.kategorien, id); })) {
        w.kategorien = w.kategorien.filter(function (id) { return name(k.kategorien, id); });
        wahlSetzen({ kategorien: w.kategorien });
      }
      var offenFuer = ein() ? ein().id : null;
      // Der Text, dessen Kategorien gerade offen sind, bleibt stehen, auch wenn er nicht mehr zur Auswahl passt.
      var gezeigt = sortiert(alle.filter(function (x) {
        return x.id === offenFuer || ((w.art === "alle" || artVon(x) === w.art) && (!w.kategorien.length || w.kategorien.some(function (id) { return (x.kategorien || []).indexOf(id) >= 0; })));
      }), sortierung(), k);
      if (offenFuer) P.danach(einPlatzieren);
      var inhalt = B.jeNach(e, t("nav.texte"), function () {
        // Noch kein eigener Text (gleich nach der Einrichtung; die Seiten der Website zählen nicht): mit
        // Namen begrüßt Publisher die Person (werkstatt.json); die Seiten stehen darunter. Ab 1.0.0 beginnt
        // Publisher ohne Website und ohne Seiten; darunter bietet eine Karte die Website an.
        var person = P.zustand.werkstatt && P.zustand.werkstatt.name;
        var gruss = alle.some(function (x) { return x.ort !== "seite"; }) ? null : B.leer({ icon: "file-text", titel: person ? t("txl.willkommen", { n: person }) : t("txl.leerTitel"), text: t("txl.leerText"), k: "tx-leer",
          primaer: { icon: "file-text", text: t("texte.neu"), k: "tx-leer-neu", onClick: function () { P.neuerText(); } } });
        if (!alle.length) return [gruss, websiteAngebot()];
        return [gruss,
          !gezeigt.length ? B.leer({ icon: "funnel", titel: t("txl.keinTrefferTitel"), text: t("texte.keineAuswahl"), k: "tx-leer-filter",
            sekundaer: { icon: "arrow-u-up-left", text: t("texte.filterZurueck"), k: "tx-leer-filter-weg", onClick: wahlLeeren } })
            : tabelle(gezeigt, k), websiteAngebot()];
      }, { skelett: 6 });
      var anzahl = e.status !== "ok" ? null : gezeigt.length;
      return h("div", { class: "tx-huelle" },
        B.seite({ titelOben: true,
          scroll: "texte", anzahl: anzahl, attr: { class: "tx-seite", "data-ansicht": w.art, "data-darstellung": "liste" },
          reiter: e.status === "ok" && te.status === "ok" && alle.length ? chips(alle, k) : false,
          primaer: { icon: "file-text", text: t("texte.neu"), onClick: function () { P.neuerText(); }, k: "tx-neu" },
          inhaltAttr: { class: "tx-inhalt" },
          inhalt: inhalt
        }),
        e.status === "ok" && te.status === "ok" ? einFenster() : null,
        P.textstatus.fenster(), P.bl.bildwahl());
    }
  });
})();
