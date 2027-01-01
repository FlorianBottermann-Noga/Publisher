/* Publisher: Rahmen der Oberfläche (ab 0.25.0 nach docs/ENTWURF-0.25.0.md E1 bis E5).
 *
 * Links die Seitenleiste aus dem Navigationsregister (navigation.js): oben Klappknopf und Suche (Strg + K;
 * ab 1.0.0 ohne Logo), zuerst die Übersicht (Startseite), dann die Bereiche mit höchstens zwei Ebenen,
 * im Fuß „Einstellungen“, Papierkorb und Hilfe; gebaut nach dem Seitenleisten-Standard
 * (publisher.css, docs/OBERFLAECHE.md › Seitenleisten), den auch die rechte Leiste (B.leisteRechts)
 * teilt. Rechts der Hauptbereich: Kopfzeile (Zurück und Vor, Brotkrumen: was über der Seite steht) und die Seite.
 * Brotkrumen, Seitentitel und Browser-Tab kommen aus dem Register (P.nav.stand); die Seiten bauen ihr
 * Layout mit B.seite (bausteine.js).
 *
 * Seitenleiste: Ein Klick auf das Label eines Bereichs öffnet seine Standardseite, der Pfeil klappt nur.
 * Die Gruppe der aktiven Seite ist offen (bis man sie zuklappt; der nächste Seitenwechsel öffnet sie
 * wieder), bewusstes Auf und Zu der übrigen wird je Bereich gemerkt; der aktive Eintrag rückt beim
 * Laden in den Blick. Alle Einträge sind echte Links; der Baum ist ein ARIA-Baum mit einem Tabstopp
 * (↑ ↓ wandern, → öffnet bzw. geht zum ersten Kind, ← schließt bzw. geht zum Bereich, Leertaste klappt).
 *
 * Breiten: Desktop ausgeklappt (Breite des Designsystems) oder eingeklappt nach Wahl; eingeklappt eine
 * Leiste aus den Symbolen der Bereiche (48 px) mit Namensschild, ein Symbol öffnet ein kleines Menü mit
 * seinen Einträgen. Tablet (600 bis 1023 px) immer eingeklappt, der Klappknopf legt die ganze Leiste
 * über den Inhalt. Handy (unter 600 px) Kopfzeile mit Menüknopf, Titel der Seite und Suchsymbol; der
 * Menüknopf öffnet die Leiste als Schublade.
 *
 * Wege sind Pfade unter /admin/ (kern.js, Tabelle in navigation.js). Die Werkstatt ist ein Einzelplatz
 * ohne Konten und ohne Anmeldung (docs/UMBAU.md, E4): Der Rahmen lädt beim Start den Stand der
 * Werkstatt (werkstatt_stand) und zeigt dann die Seite, ohne Einrichtung oder geöffnete Website nur die
 * Werkstatt (seiten/werkstatt.js). Die Seitenleiste nennt die geöffnete Website; ein Klick wechselt sie. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("r", {
    de: {
      texte: "Texte",
      ohneTitel: "Ohne Titel", zurueck: "Zurück", vor: "Vor", verlauf: "Verlauf",
      einklappen: "Linke Seitenleiste einklappen", ausklappen: "Linke Seitenleiste ausklappen",
      suchen: "Suchen", suchenLang: "Suchen und springen (⌘K)", suchFeld: "Bereiche, Texte und Dateien", nichts: "Nichts gefunden für „{q}“.",
      waehlen: "↑ ↓ wählen", oeffnen: "↵ öffnen", krumen: "Brotkrumen", krumenMehr: "Weitere Ebenen", module: "Navigation", baum: "Bereiche und Seiten",
      menueAuf: "Menü öffnen", menueZu: "Menü schließen", menue: "Menü",
      gruppeAuf: "{g} aufklappen", gruppeZu: "{g} zuklappen"
    },
    en: {
      texte: "Texts",
      ohneTitel: "Untitled", zurueck: "Back", vor: "Forward", verlauf: "History",
      einklappen: "Collapse left sidebar", ausklappen: "Expand left sidebar",
      suchen: "Search", suchenLang: "Search and jump (⌘K)", suchFeld: "Areas, texts and files", nichts: "Nothing found for “{q}”.",
      waehlen: "↑ ↓ select", oeffnen: "↵ open", krumen: "Breadcrumbs", krumenMehr: "More levels", module: "Navigation", baum: "Areas and pages",
      menueAuf: "Open menu", menueZu: "Close menu", menue: "Menu",
      gruppeAuf: "Expand {g}", gruppeZu: "Collapse {g}"
    },
    fr: {
      texte: "Textes",
      ohneTitel: "Sans titre", zurueck: "Retour", vor: "Avancer", verlauf: "Historique",
      einklappen: "Réduire la barre latérale gauche", ausklappen: "Développer la barre latérale gauche",
      suchen: "Rechercher", suchenLang: "Rechercher et aller à (⌘K)", suchFeld: "Rubriques, textes et fichiers", nichts: "Aucun résultat pour « {q} ».",
      waehlen: "↑ ↓ choisir", oeffnen: "↵ ouvrir", krumen: "Fil d’Ariane", krumenMehr: "Autres niveaux", module: "Navigation", baum: "Domaines et pages",
      menueAuf: "Ouvrir le menu", menueZu: "Fermer le menu", menue: "Menu",
      gruppeAuf: "Développer {g}", gruppeZu: "Réduire {g}"
    },
    es: {
      texte: "Textos",
      ohneTitel: "Sin título", zurueck: "Atrás", vor: "Adelante", verlauf: "Historial",
      einklappen: "Contraer barra lateral izquierda", ausklappen: "Expandir barra lateral izquierda",
      suchen: "Buscar", suchenLang: "Buscar y saltar (⌘K)", suchFeld: "Áreas, textos y archivos", nichts: "Nada encontrado para «{q}».",
      waehlen: "↑ ↓ elegir", oeffnen: "↵ abrir", krumen: "Ruta de navegación", krumenMehr: "Más niveles", module: "Navegación", baum: "Áreas y páginas",
      menueAuf: "Abrir menú", menueZu: "Cerrar menú", menue: "Menú",
      gruppeAuf: "Expandir {g}", gruppeZu: "Contraer {g}"
    }
  });

  P.texte("ui081", {
    de: { oeffnen: "Öffnen", letztBereiche: "Zuletzt geöffnete Bereiche", letztTexte: "Zuletzt bearbeitete Texte", letztDateien: "Zuletzt hinzugefügte Dateien", suchBereiche: "Passende Bereiche", suchTexte: "Passende Texte", suchDateien: "Passende Dateien", keineEintraege: "Noch keine Einträge" },
    en: { oeffnen: "Open", letztBereiche: "Recently visited areas", letztTexte: "Recently edited texts", letztDateien: "Recently added files", suchBereiche: "Matching areas", suchTexte: "Matching texts", suchDateien: "Matching files", keineEintraege: "No entries yet" },
    fr: { oeffnen: "Ouvrir", letztBereiche: "Rubriques visitées récemment", letztTexte: "Textes modifiés récemment", letztDateien: "Fichiers ajoutés récemment", suchBereiche: "Rubriques correspondantes", suchTexte: "Textes correspondants", suchDateien: "Fichiers correspondants", keineEintraege: "Aucune entrée pour le moment" },
    es: { oeffnen: "Abrir", letztBereiche: "Áreas visitadas recientemente", letztTexte: "Textos editados recientemente", letztDateien: "Archivos añadidos recientemente", suchBereiche: "Áreas coincidentes", suchTexte: "Textos coincidentes", suchDateien: "Archivos coincidentes", keineEintraege: "Todavía no hay entradas" }
  });

  function merken(k, v) { try { if (v) localStorage.setItem(k, v); else localStorage.removeItem(k); } catch (e) {} }
  function lesen(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }
  P.merken = merken; P.lesen = lesen;
  /** Der Schlüssel für etwas, das die Oberfläche je Website merkt (zuletzt geöffnete Texte, Ansichten,
   *  Suchverlauf; docs/UMBAU.md 12.1): `<schlüssel>@<kennung der geöffneten Website>`. Was für die ganze
   *  Werkstatt gilt (Breite der Seitenleiste, Rasteransicht, Editor), bleibt ohne Kennung. */
  P.jeWebsite = function (k) { var w = P.zustand.werkstatt; return w && w.offen ? k + "@" + w.offen : k; };
  /** Vergisst alles, was die Oberfläche je Website gemerkt hat (`…@<kennung>`), etwa die Titel der
   *  zuletzt geöffneten Texte. Beim Entfernen einer Website: Sonst stünden ihre Titel weiter in der
   *  Webansicht, und eine neue Website mit derselben Kennung bekäme sie. */
  P.vergessen = function (kennung) {
    try {
      var ende = "@" + kennung, weg = [];
      for (var i = 0; i < localStorage.length; i++) { var k = localStorage.key(i); if (k && k.length > ende.length && k.slice(-ende.length) === ende) weg.push(k); }
      weg.forEach(function (k) { localStorage.removeItem(k); });
    } catch (e) { /* ohne Speicher gibt es nichts zu vergessen */ }
  };

  /* Ab 0.8.3: Manuelle Formulare melden ihren Entwurf (ENTWURF-0.5.0 §12): P.ungespeichert(schluessel,
   * fn) mit fn() → true, solange etwas nicht gespeichert ist. Ein Wechsel innerhalb der App behält
   * den Entwurf ohnehin; Neuladen, Schließen des Tabs oder ein fremder Link fragen dann nach. */
  var entwuerfe = {};
  P.ungespeichert = function (schluessel, fn) { if (fn) entwuerfe[schluessel] = fn; else delete entwuerfe[schluessel]; };
  P.hatUngespeichertes = function () { return Object.keys(entwuerfe).some(function (k) { try { return !!entwuerfe[k](); } catch (e) { return false; } }); };
  window.addEventListener("beforeunload", function (e) { if (P.hatUngespeichertes()) { e.preventDefault(); e.returnValue = ""; } });

  // ------------------------------------------------------------ Geöffnete Texte
  /* Die zuletzt geöffneten Texte (für texte_zuletzt und die Suche). Die sichtbare Liste unter Texte
   * verwendet die tatsächlichen Bearbeitungszeiten des Kerns und bietet keine Entfernen-Aktion.
   * Gelöschte Texte fallen heraus. */
  var OFFENE_MAX = 5, OFFENE = "publisher.offeneTexte";
  function offeneLesen() {
    var l = [];
    try { l = JSON.parse(lesen(P.jeWebsite(OFFENE)) || "[]"); } catch (e) { l = []; }
    return Array.isArray(l) ? l.filter(function (x) { return x && typeof x.id === "string"; }).slice(0, OFFENE_MAX) : [];
  }
  function offeneSchreiben(l) { merken(P.jeWebsite(OFFENE), l.length ? JSON.stringify(l.slice(0, OFFENE_MAX)) : ""); }
  function textliste() { var e = (P.zustand.daten || {}).texte; return e && e.status === "ok" && Array.isArray(e.wert) ? e.wert : null; }
  P.offeneTexte = {
    /** [{id, titel}], der zuletzt geöffnete zuerst; ohne Texte, die die Textliste nicht mehr kennt. */
    liste: function () {
      // Abgleich mit der vollen Textliste, sonst mit texte_zuletzt (enthält die gemerkten über `dazu`).
      var l = offeneLesen(), alle = textliste() || P.zustand.texteZuletzt || null;
      if (!alle) return l;
      var neu = l.filter(function (x) { return alle.some(function (y) { return y.id === x.id; }); }).map(function (x) {
        var y = alle.find(function (z) { return z.id === x.id; });
        return { id: x.id, titel: y && y.titel != null ? y.titel : x.titel };
      });
      if (JSON.stringify(neu) !== JSON.stringify(l)) offeneSchreiben(neu);
      return neu;
    },
    /** Nach vorn holen (der Rahmen ruft das für jeden Weg text/<id>). */
    oeffnen: function (id, titel) {
      if (!id) return;
      var l = offeneLesen(), alt = l.find(function (x) { return x.id === id; });
      if (l[0] && l[0].id === id && (titel == null || l[0].titel === titel)) return;
      var neu = [{ id: id, titel: titel != null ? titel : alt ? alt.titel : "" }].concat(l.filter(function (x) { return x.id !== id; }));
      offeneSchreiben(neu);
    },
    /** Titel eines Eintrags setzen (nach dem Laden oder Umbenennen). */
    titel: function (id, titel) {
      var l = offeneLesen(), x = l.find(function (y) { return y.id === id; });
      if (!x || x.titel === titel) return;
      x.titel = titel; offeneSchreiben(l); P.planen();
    },
    /** Aus der Liste nehmen (der Text bleibt). */
    entfernen: function (id) { offeneSchreiben(offeneLesen().filter(function (x) { return x.id !== id; })); P.planen(); }
  };
  /* Hintergrundabgleich der Textliste (EDITOR.md 0.7.0: nach dem Speichern, beim Zurückkehren ins
   * Fenster und alle 30 Sekunden). Ab 0.8.3 (Befund SK-7) fragt der Rahmen dafür den schlanken Befehl
   * texte_zuletzt (die neuesten Texte und die gemerkten offenen, nur Kennung, Titel, Datum,
   * Kategorien) und lädt die volle Textliste nur neu, wenn sich darin etwas geändert hat. Kennt der
   * Kern den Befehl nicht, bleibt es beim Neuladen der vollen Liste. */
  var ZULETZT_ANZAHL = 8, zuletztFehlt = false, zuletztLaeuft = false;
  function gleicheZeit(a, b) { return a === b || (!!a && !!b && Date.parse(a) === Date.parse(b)); }
  function zuletztGeaendert(alle, neu) {
    var nach = {};
    alle.forEach(function (x) { nach[x.id] = x; });
    var oben = alle.slice().sort(function (a, b) { return (b.geaendert || "") < (a.geaendert || "") ? -1 : 1; }).slice(0, ZULETZT_ANZAHL).map(function (x) { return x.id; });
    // Ein neuer oder neu sichtbarer Text, ein anderer Titel oder eine neue Bearbeitungszeit.
    return neu.some(function (x) { var a = nach[x.id]; return !a || a.titel !== x.titel || !gleicheZeit(a.geaendert, x.geaendert); }) ||
      oben.some(function (id) { return !neu.some(function (x) { return x.id === id; }); });
  }
  function letzteTexteAuffrischen() {
    if (document.hidden || !textliste()) return;
    if (zuletztFehlt) { B.daten("texte", "texte_liste", {}, true); return; }
    if (zuletztLaeuft) return;
    zuletztLaeuft = true;
    var dazu = offeneLesen().map(function (x) { return x.id; }).slice(0, 20);
    Verbindung.befehl("texte_zuletzt", dazu.length ? { anzahl: ZULETZT_ANZAHL, dazu: dazu } : { anzahl: ZULETZT_ANZAHL }).then(function (l) {
      zuletztLaeuft = false;
      var neu = Array.isArray(l) ? l : [], alle = textliste();
      P.zustand.texteZuletzt = neu;
      if (alle && zuletztGeaendert(alle, neu)) B.daten("texte", "texte_liste", {}, true);
    }, function (f) {
      zuletztLaeuft = false;
      if (Verbindung.nichtAngebunden(f)) { zuletztFehlt = true; letzteTexteAuffrischen(); }
    });
  }
  window.addEventListener("focus", letzteTexteAuffrischen); setInterval(letzteTexteAuffrischen, 30000);
  // ------------------------------------------------------------ Breiten
  /* Desktop (ab 1024 px): ausgeklappt oder eingeklappt nach Wahl (publisher.leisteZu). Tablet (600 bis
   * 1023 px): immer die Symbolleiste; der Klappknopf legt den ganzen Baum über den Inhalt. Handy (unter
   * 600 px): keine Leiste; der Menüknopf der Kopfzeile öffnet den Baum als Schublade von links.
   * Über- und Schublade (P.zustand.leisteOffen) sind modal: Schleier, Fokusfalle, Esc und Klick daneben
   * schließen, der Rest ist inert, nach der Navigation geht sie zu, der Fokus kehrt zum Knopf zurück.
   * Die Grenzen stehen gleich in publisher.css und bausteine.js (B.breite). */
  var MQ_HANDY = window.matchMedia("(max-width: 599px)"), MQ_TABLET = window.matchMedia("(max-width: 1023px)");
  function modus() { return MQ_HANDY.matches ? "handy" : MQ_TABLET.matches ? "tablet" : "desktop"; }
  P.leistenModus = modus;
  function modusWechsel() { P.zustand.leisteOffen = false; P.zustand.navOffen = null; P.planen(); }
  [MQ_HANDY, MQ_TABLET].forEach(function (m) { if (m.addEventListener) m.addEventListener("change", modusWechsel); else if (m.addListener) m.addListener(modusWechsel); });

  // ------------------------------------------------------------ Bildschirmtastatur (ab 0.3.2)
  /* Die Bildschirmtastatur legt sich über die untere Hälfte, ohne dass das Layout kleiner wird; nur
   * der sichtbare Ausschnitt (visualViewport) schrumpft. Solange sie offen ist, stehen auf <html>
   * data-tastatur="1" und --pb-vv-hoehe, --pb-vv-oben, --pb-tastatur: Die App passt sich in den
   * sichtbaren Ausschnitt, und das Feld mit dem Cursor rückt in den Blick. Zwei-Finger-Zoom
   * verkleinert den Ausschnitt auch; das gilt nicht als Tastatur. */
  var tastaturOffen = false;
  function tastatur() {
    var vv = window.visualViewport, de = document.documentElement;
    if (!vv) return;
    var unten = Math.max(0, Math.round(window.innerHeight - vv.height - vv.offsetTop));
    var offen = (vv.scale || 1) < 1.05 && unten > 150;
    if (offen) {
      de.style.setProperty("--pb-vv-hoehe", Math.round(vv.height) + "px");
      de.style.setProperty("--pb-vv-oben", Math.round(vv.offsetTop) + "px");
      de.style.setProperty("--pb-tastatur", unten + "px");
      de.setAttribute("data-tastatur", "1");
    } else if (tastaturOffen) {
      ["--pb-vv-hoehe", "--pb-vv-oben", "--pb-tastatur"].forEach(function (n) { de.style.removeProperty(n); });
      de.removeAttribute("data-tastatur");
    }
    var neu = offen && !tastaturOffen;
    tastaturOffen = offen;
    if (neu) requestAnimationFrame(cursorImBlick);
  }
  function cursorImBlick() {
    var a = document.activeElement;
    if (!a || !(a.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(a.tagName))) return;
    var r = a.getBoundingClientRect(), s = window.getSelection && window.getSelection();
    if (a.isContentEditable && s && s.rangeCount) {
      var rr = s.getRangeAt(0).getClientRects();
      if (rr.length) r = rr[rr.length - 1];
    }
    for (var x = a.parentElement; x && x !== document.body; x = x.parentElement) {
      var st = getComputedStyle(x);
      if (!/(auto|scroll)/.test(st.overflowY) || x.scrollHeight <= x.clientHeight) continue;
      var b = x.getBoundingClientRect(), rand = 24, oben = b.top, unten = b.bottom, mitte = (b.top + b.bottom) / 2;
      // Klebende Leisten im rollenden Bereich verdecken seinen Rand: oben die Werkzeuge, unten die
      // Formatierung (auf dem Handy bis zu drei Zeilen). Sichtbar ist nur, was dazwischen liegt.
      x.querySelectorAll(".pb-werkzeuge, .pb-seitenkopf, .ta-leiste").forEach(function (l) {
        if (l.contains(a) || !l.getClientRects().length || !/^(sticky|fixed)$/.test(getComputedStyle(l).position)) return;
        var lr = l.getBoundingClientRect();
        if (lr.bottom <= b.top || lr.top >= b.bottom) return;
        if (lr.top + lr.height / 2 < mitte) oben = Math.max(oben, lr.bottom); else unten = Math.min(unten, lr.top);
      });
      if (r.bottom > unten - rand) x.scrollTop += r.bottom - unten + rand;
      else if (r.top < oben + rand) x.scrollTop -= oben + rand - r.top;
      return;
    }
  }
  if (window.visualViewport) {
    window.visualViewport.addEventListener("resize", tastatur);
    window.visualViewport.addEventListener("scroll", tastatur);
  }
  // Bei offener Tastatur bleibt die Schreibmarke auch beim Tippen im Blick (der Browser rollt nur,
  // wenn sie den rollenden Bereich verlässt, nicht wenn sie unter die Formatierung rutscht).
  var markePlan = 0;
  document.addEventListener("selectionchange", function () {
    if (tastaturOffen && !markePlan) markePlan = requestAnimationFrame(function () { markePlan = 0; cursorImBlick(); });
  });
  window.addEventListener("resize", tastatur);

  /** Der Knopf, der die Über- oder Schublade geöffnet hat (für den Fokus nach dem Schließen). */
  function oeffner() { return document.querySelector(modus() === "handy" ? '[data-k="nav-menue"]' : 'nav.pb-nav [data-k="nav-klappe"]'); }
  function ueberOeffnen() {
    P.setze({ leisteOffen: true, navOffen: null, offen: null, palette: null });
    P.danach(function () { var b = document.querySelector('.pb-nav-schublade [data-k="nav-klappe"]'); if (b) b.focus(); });
  }
  function ueberSchliessen() {
    if (!P.zustand.leisteOffen) return;
    P.setze({ leisteOffen: false, offen: null });
    P.danach(function () { var b = oeffner(); if (b) b.focus(); });
  }
  P.leisteSchliessen = ueberSchliessen;
  /** Fokusfalle der Über- und Schublade: Tab und Umschalt+Tab bleiben darin (wie B.fenster). */
  function falle(e) {
    if (e.key !== "Tab") return;
    var l = [].filter.call(e.currentTarget.querySelectorAll("a[href]:not([tabindex='-1']), button:not([disabled]):not([tabindex='-1']), input:not([disabled]), [tabindex]:not([tabindex='-1'])"), function (x) { return x.offsetParent !== null || x === document.activeElement; });
    if (!l.length) return;
    var erst = l[0], letzt = l[l.length - 1];
    if (e.shiftKey && document.activeElement === erst) { e.preventDefault(); letzt.focus(); }
    else if (!e.shiftKey && document.activeElement === letzt) { e.preventDefault(); erst.focus(); }
  }
  // Eingeblendet wird nur beim Öffnen; jedes weitere Zeichnen (Zähler, Klappen) steht still.
  var schubladeZuletzt = false;
  // Wischen nach links schließt die Schublade (Handy).
  var wisch = null;
  function wischStart(e) { var p = e.touches && e.touches[0]; wisch = p ? { x: p.clientX, y: p.clientY } : null; }
  function wischEnde(e) {
    var p = e.changedTouches && e.changedTouches[0];
    if (wisch && p && wisch.x - p.clientX > 60 && Math.abs(p.clientY - wisch.y) < 60) ueberSchliessen();
    wisch = null;
  }

  /** Die Seitenleiste mit allem, was je nach Breite dazugehört (Platzhalter, Schleier, Schublade). */
  function leistenteil(z, m, stand) {
    var ueber = m !== "desktop" && !!z.leisteOffen;
    var neu = ueber && !schubladeZuletzt;
    schubladeZuletzt = ueber;
    var nav = seitenleiste(z, stand, { modus: m, zu: m === "tablet" ? !ueber : m === "desktop" && !!z.leisteZu, ueber: ueber, verborgen: m === "handy" && !ueber });
    if (!ueber) return nav;
    return [m === "tablet" ? h("div", { class: "pb-nav-platz", "aria-hidden": "true" }) : null,
      h("div", { class: "pb-nav-schleier", "data-neu": neu ? "1" : null, "aria-hidden": "true", onClick: ueberSchliessen }),
      h("div", { class: "pb-nav-schublade", role: "dialog", "aria-modal": "true", "aria-label": t("r.menue"), "data-modus": m, "data-neu": neu ? "1" : null, onKeydown: falle,
        onTouchstart: wischStart, onTouchend: wischEnde }, nav)];
  }

  // ------------------------------------------------------------ Seitenleiste
  function chevron(offen) { return B.chevron(offen); }
  /** Auf und Zu der Bereiche, je Bereich gemerkt (publisher.leiste.offen.<id>); Vorgabe: zu. Der
   *  Bereich der aktiven Seite ist offen, bis man ihn zuklappt; ein Seitenwechsel öffnet ihn wieder. */
  var offenMerk = {}, aktivZu = null;
  function offenGemerkt(id) {
    if (!(id in offenMerk)) offenMerk[id] = lesen("publisher.leiste.offen." + id) === "1";
    return offenMerk[id];
  }
  function bereichVonAktiv(stand) { var k = stand.kette && stand.kette[0]; return k ? k.id : null; }
  function istOffen(g, stand) {
    if (!g.kinder.length) return false;
    if (g.id === bereichVonAktiv(stand)) return aktivZu !== g.id;
    return offenGemerkt(g.id);
  }
  function offenSetzen(g, an, stand) {
    if (g.id === bereichVonAktiv(stand)) aktivZu = an ? null : g.id;
    else { offenMerk[g.id] = !!an; merken("publisher.leiste.offen." + g.id, an ? "1" : ""); }
    baumFokus = g.id;
    P.planen();
  }
  P.beiWegwechsel(function () { aktivZu = null; });

  /** Stand der Seitenleiste: Bereiche mit Kindern und der aktive Ort (P.nav.stand). */
  function navStand(z) {
    var s = P.nav.stand(z.weg), leiste = P.nav.leiste();
    var aktiv = s.aktiv, inLeiste = null;
    // In der Leiste ist der aktive Eintrag der tiefste Vorfahr, der dort steht (Einstellungen: keiner).
    for (var i = s.kette.length - 1; i >= 0 && !inLeiste; i--) {
      var k = s.kette[i];
      leiste.forEach(function (g) { if (g.id === k.id) inLeiste = g; g.kinder.forEach(function (x) { if (x.id === k.id) inLeiste = x; }); });
    }
    return { leiste: leiste, aktiv: aktiv, inLeiste: inLeiste, kette: s.kette, krumen: s, aktivPfad: s.kette.map(function (k) { return k.id; }) };
  }
  P.navStand = function () { return navStand(P.zustand); };

  // Welcher Eintrag den Tabstopp des Baums hat (zuletzt fokussiert, sonst der aktive, sonst der erste).
  var baumFokus = null;
  function sichtbareIds(stand) {
    var l = [];
    stand.leiste.forEach(function (g) { l.push(g.id); if (istOffen(g, stand)) g.kinder.forEach(function (x) { l.push(x.id); }); });
    return l;
  }
  function tabstopp(stand) {
    var l = sichtbareIds(stand);
    if (baumFokus && l.indexOf(baumFokus) >= 0) return baumFokus;
    for (var i = stand.kette.length - 1; i >= 0; i--) if (l.indexOf(stand.kette[i].id) >= 0) return stand.kette[i].id;
    return l[0] || null;
  }

  /** Ein Eintrag (Bereich oder Seite) als Baumeintrag. o = {stand, ts, ebene, offen, beiKlick, praefix} */
  function eintrag(k, o) {
    var stand = o.stand, ich = stand.inLeiste === k || (stand.inLeiste && stand.inLeiste.id === k.id);
    var an = !ich && stand.aktivPfad.indexOf(k.id) >= 0;
    var name = P.nav.text(k), hatKinder = o.ebene === 1 && k.kinder && k.kinder.length > 0;
    var kennung = (o.praefix || "nav-") + k.id, zahl = P.nav.zahl(k);
    return h("a", {
      class: "pb-nav-eintrag", role: "treeitem", "data-k": kennung, "data-ebene": String(o.ebene), "data-id": k.id, href: P.nav.href(k),
      "aria-level": String(o.ebeneAria || o.ebene), "aria-expanded": hatKinder ? String(!!o.offen) : null,
      "aria-current": ich ? "page" : null, "data-aktuell": ich ? "1" : null, "data-an": an ? "1" : null,
      "aria-label": zahl ? name + " (" + zahl.text + ")" : name, title: o.ebene === 1 ? null : name, tabindex: o.ts === k.id ? "0" : "-1", "data-zahl": zahl ? String(zahl.n) : null,
      onClick: function (e) {
        if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
        if (o.beiKlick) o.beiKlick(e, k);
      }
    }, k.icon ? icon(k.icon) : null, h("span", { class: "pb-nav-text" }, h("span", null, name), zahl ? h("span", { class: "pb-zaehler", "aria-hidden": "true", "data-k": kennung + "-zahl" }, String(zahl.n)) : null));
  }
  /** Der Baum der ausgeklappten Leiste (auch in der Schublade): Bereiche mit ihren Seiten. */
  function baum(stand) {
    var ts = tabstopp(stand);
    return h("ul", { class: "pb-nav-unter pb-baum", role: "tree", "aria-label": t("r.baum"), onKeydown: baumTasten }, stand.leiste.map(function (g) {
      var offen = istOffen(g, stand), listeId = "pb-baum-" + g.id;
      var ich = stand.inLeiste === g, klapp = t(offen ? "r.gruppeZu" : "r.gruppeAuf", { g: P.nav.text(g) });
      return h("li", { class: "pb-baum-knoten", role: "none", "data-ebene": "1", "data-id": g.id, "data-offen": offen ? "1" : null },
        h("div", { class: "pb-baum-zeile", "data-aktuell": ich ? "1" : null },
          eintrag(g, { stand: stand, ts: ts, ebene: 1, offen: offen }),
          g.kinder.length ? h("button", { class: "pb-nav-chevron", type: "button", tabindex: "-1", "data-k": "nav-" + g.id + "-klappe", title: klapp, "aria-label": klapp,
            "aria-expanded": String(offen), "aria-controls": offen ? listeId : null,
            onClick: function (e) {
              P.stopp(e); offenSetzen(g, !offen, stand);
              // Auch nach einem Mausklick geht die Bedienung mit den Pfeiltasten weiter.
              P.danach(function () { var a = document.querySelector("nav.pb-nav " + P.auswahl("data-k", "nav-" + g.id)); if (a) a.focus({ preventScroll: true }); });
            } }, chevron(offen)) : null),
        offen ? h("ul", { class: "pb-nav-unter", role: "group", id: listeId }, g.kinder.map(function (x) {
          return h("li", { class: "pb-baum-knoten", role: "none", "data-ebene": "2", "data-id": x.id },
            h("div", { class: "pb-baum-zeile", "data-aktuell": stand.inLeiste === x ? "1" : null }, eintrag(x, { stand: stand, ts: ts, ebene: 2 })));
        })) : null);
    }));
  }
  function bereichVonId(stand, id) {
    var r = null;
    stand.leiste.forEach(function (g) { if (g.id === id) r = { g: g }; g.kinder.forEach(function (x) { if (x.id === id) r = { g: g, x: x }; }); });
    return r;
  }
  /** Tastatur im Baum (Seitenleiste, Schublade). */
  function baumTasten(e) {
    var el = e.target && e.target.closest ? e.target.closest('[role="treeitem"]') : null;
    if (!el) return;
    var baumEl = e.currentTarget, l = [].slice.call(baumEl.querySelectorAll('[role="treeitem"]')), i = l.indexOf(el), k = e.key;
    var stand = navStand(P.zustand), pos = bereichVonId(stand, el.getAttribute("data-id"));
    function geh(x) { if (!x) return; e.preventDefault(); x.focus(); }
    if (!pos) return;
    if (k === "ArrowDown") geh(l[Math.min(l.length - 1, i + 1)]);
    else if (k === "ArrowUp") geh(l[Math.max(0, i - 1)]);
    else if (k === "Home") geh(l[0]);
    else if (k === "End") geh(l[l.length - 1]);
    else if (k === "ArrowRight" && !pos.x) {
      e.preventDefault();
      if (!pos.g.kinder.length) return;
      if (!istOffen(pos.g, stand)) { offenSetzen(pos.g, true, stand); return; }
      geh(baumEl.querySelector(P.auswahl("data-id", pos.g.kinder[0].id) + '[role="treeitem"]'));
    } else if (k === "ArrowLeft") {
      e.preventDefault();
      if (pos.x) { geh(baumEl.querySelector(P.auswahl("data-id", pos.g.id) + '[role="treeitem"]')); return; }
      if (pos.g.kinder.length && istOffen(pos.g, stand)) offenSetzen(pos.g, false, stand);
    } else if (k === " " && !pos.x && pos.g.kinder.length) {
      e.preventDefault(); offenSetzen(pos.g, !istOffen(pos.g, stand), stand);
    }
  }
  // Der Tabstopp wandert mit dem Fokus (ohne Neuzeichnen).
  document.addEventListener("focusin", function (e) {
    var a = e.target;
    if (!a || !a.matches || !a.matches('.pb-baum [role="treeitem"]')) return;
    baumFokus = a.getAttribute("data-id");
    var b = a.closest(".pb-baum");
    b.querySelectorAll('[role="treeitem"][tabindex="0"]').forEach(function (x) { if (x !== a) x.setAttribute("tabindex", "-1"); });
    a.setAttribute("tabindex", "0");
  });

  /** Rollt nur die Liste der Leiste, bis der Eintrag ganz sichtbar ist. Bewusst nicht scrollIntoView:
   *  Chromium setzt damit den Startpunkt der Tab-Folge auf den Eintrag. */
  function eintragZeigen(a) {
    var liste = a.closest(".pb-nav-liste");
    if (!liste) return;
    var l = liste.getBoundingClientRect(), r = a.getBoundingClientRect();
    if (r.top < l.top) liste.scrollTop -= l.top - r.top;
    else if (r.bottom > l.bottom) liste.scrollTop += Math.min(r.bottom - l.bottom, r.top - l.top);
  }
  // Der aktive Eintrag rückt beim Laden und nach jedem Seitenwechsel in den Blick.
  var gezeigt = null;
  function aktivZeigen(id) {
    if (!id || id === gezeigt) return;
    gezeigt = id;
    P.danach(function () { var a = document.querySelector('nav.pb-nav .pb-nav-liste [aria-current="page"]'); if (a) eintragZeigen(a); });
  }

  /** o = {modus, zu (nur Symbole), ueber (über dem Inhalt oder Schublade), verborgen (Handy, zu)} */
  function seitenleiste(z, stand, o) {
    var zu = !!o.zu, handy = o.modus === "handy";
    // Der Knopf oben: Desktop ein- und ausklappen (gemerkt), Tablet die Leiste über den Inhalt legen
    // und wieder schließen, in der Schublade des Handys schließen.
    var klappe = handy ? { text: t("r.menueZu"), icon: "x", an: true, tun: ueberSchliessen }
      : o.modus === "tablet" ? { text: t(zu ? "r.ausklappen" : "r.einklappen"), icon: "sidebar-simple", an: !zu, tun: zu ? ueberOeffnen : ueberSchliessen }
      : { text: t(zu ? "r.ausklappen" : "r.einklappen"), icon: "sidebar-simple", an: !zu, tun: function () { P.setze({ leisteZu: !zu, navOffen: null }); merken("publisher.leisteZu", !zu ? "1" : ""); } };
    aktivZeigen(stand.inLeiste ? stand.inLeiste.id : null);
    var pop = zu && !z.offen && z.navOffen && stand.leiste.some(function (g) { return g.id === z.navOffen.id; }) ? z.navOffen : null;
    var popSchl = pop ? pop.id + (pop.art === "schild" ? ":schild" : ":menue") : null;
    var popNeu = !!popSchl && popSchl !== popZuletzt;
    popZuletzt = popSchl;
    if (pop) P.danach(popPlatzieren);
    var liste = zu ? stand.leiste.map(function (g) { return symbolEintrag(g, stand, pop && pop.id === g.id ? pop : null, popNeu); }) : baum(stand);
    var fussAktiv = stand.aktiv ? stand.aktiv.id : null;
    // Seitenleisten-Standard (ab 1.0.0, docs/OBERFLAECHE.md): Kopf auf einer Höhe mit der Kopfzeile, der
    // Klappknopf außen (hier links) an derselben Stelle, offen wie eingeklappt; daneben die Suche, die
    // eingeklappt als erstes Symbol der Liste steht. Ohne Marke: Den Weg zum Anfang zeigen „Übersicht“
    // in der Liste und das erste Glied der Brotkrumen.
    return h("nav", { class: "pb-leiste pb-nav", id: "pb-nav", "aria-label": t("r.module"), "data-seite": "links", "data-zu": zu ? "1" : null, "data-pop": pop ? "1" : null, "data-ueber": o.ueber ? "1" : null, hidden: o.verborgen || null },
      h("div", { class: "pb-leiste-kopf pb-nav-kopf" },
        h("button", { class: "btn btn-ghost btn-icon pb-leiste-klappe pb-nav-klappe", type: "button", "data-k": "nav-klappe", title: klappe.text, "aria-label": klappe.text, "aria-expanded": String(klappe.an), onClick: klappe.tun }, icon(klappe.icon)),
        zu ? null : h("div", { class: "pb-nav-suche" }, suchKnopf(false, "nav-suche"))),
      // Die geöffnete Website und der Wechsel zu einer anderen (seiten/werkstatt.js); eingeklappt nicht.
      zu || !P.werkstatt ? null : P.werkstatt.wechsler(z),
      h("div", { class: "pb-leiste-liste pb-nav-liste", "data-scroll": "pb-nav-liste", onScroll: function () { if (P.zustand.navOffen) popPlatzieren(); } },
        zu ? suchKnopf(true, "nav-suche") : null, liste),
      updateAngebot(),
      // Fuß: „Einstellungen“, daneben der Papierkorb (Texte und Dateien) und die Hilfe als Symbole mit
      // Namensschild und Namen für Vorlesende; eingeklappt untereinander.
      h("div", { class: "pb-leiste-fuss pb-nav-fuss" },
        fussEintrag("einstellungen", "einst", fussAktiv, zu), fussEintrag("papierkorb", "papierkorb", fussAktiv, true), fussEintrag("hilfe", "hilfe", fussAktiv, true)));
  }
  /** Liegt eine neue Fassung bereit (P.updates, seiten/einstellungen_updates.js), steht über dem Fuß ein
   *  Knopf: Ein Klick lädt und installiert sie. Eingeklappt ist nur sein Symbol zu sehen. */
  function updateAngebot() {
    var f = P.updates && P.updates.angebot();
    if (!f) return null;
    var was = P.updates.laeuft(), text = was ? t(was === "laden" ? "upd.angebotLaedt" : "upd.angebotInstalliert") : t("upd.angebot", { f: f });
    var lang = was ? text : t("upd.angebotLang", { f: f });
    return h("div", { class: "pb-nav-angebot" },
      h("button", { class: "pb-leiste-eintrag pb-nav-eintrag", type: "button", "data-k": "nav-update", title: lang, "aria-label": lang, "aria-busy": was ? "true" : null, "aria-disabled": was ? "true" : null, onClick: P.updates.aktualisieren },
        icon(was ? "circle-notch" : "arrow-circle-up"), h("span", { class: "pb-nav-text" }, h("span", null, text))));
  }
  /** Ein Eintrag im Fuß (Knoten des Registers, `ausserhalb`); `symbol`: nur das Symbol ist zu sehen. */
  function fussEintrag(id, kurz, aktiv, symbol) {
    var k = P.nav.knoten(id), an = aktiv === id, name = P.nav.text(k);
    return h("a", { class: "pb-leiste-eintrag pb-nav-eintrag " + (id === "einstellungen" ? "pb-nav-einst" : "pb-nav-fuss-symbol"), href: P.nav.href(k), "data-k": "nav-" + kurz,
      "aria-current": an ? "page" : null, "data-an": an ? "1" : null, title: symbol ? name : null, "aria-label": symbol ? name : null },
      icon(k.icon), h("span", { class: "pb-nav-text" }, h("span", null, name)));
  }

  // ------------------------------------------------------------ Eingeklappte Seitenleiste
  /* Eingeklappt zeigt die Seitenleiste nur die Bereiche als Symbole. Ein Bereich mit Seiten öffnet ein
   * kleines Menü mit ihnen rechts daneben: beim Überfahren (kurz verzögert), per Klick oder Tippen auf
   * das Symbol und mit der Tastatur. Im Menü gilt die Tastatur des Baums; Esc und ← führen zum Symbol
   * zurück. Einträge ohne Seiten (Heute) navigieren direkt und zeigen beim Überfahren ein Namensschild.
   *
   * P.zustand.navOffen = {id, art}: "maus" (Überfahren; schließt, wenn der Zeiger geht), "fest"
   * (Klick, Tastatur; schließt mit Klick außerhalb, Esc, Fokus woanders oder Seitenwechsel) oder
   * "schild" (Tastaturfokus auf dem Symbol: nur der Name). Bewusst nicht P.zustand.offen: Das
   * Überfahren soll die Menüs der Seiten nicht berühren, und der Editor behält seine Schreibmarke.
   *
   * Der Weg vom Symbol ins Menü ist dreifach gesichert: Es schließt erst nach ZU_MS, eine unsichtbare
   * Brücke füllt die Lücke, und ein anderer Bereich übernimmt erst nach WECHSEL_MS. */
  var AUF_MS = 100, WECHSEL_MS = 200, ZU_MS = 300;
  var popZuletzt = null;
  var hoverTimer = 0, hoverZiel;
  var gesperrt = null, zeigerZone = null;

  function symbolEintrag(g, stand, pop, popNeu) {
    var gruppe = g.kinder.length > 0;
    var name = P.nav.text(g), zahl = gruppe ? null : P.nav.zahl(g);
    var an = stand.aktivPfad.indexOf(g.id) >= 0;
    var menue = !!pop && gruppe && pop.art !== "schild";
    var knopf = h(gruppe ? "button" : "a", Object.assign({
      class: "pb-nav-eintrag", type: gruppe ? "button" : null, "data-k": "nav-" + g.id, "data-nav-zone": g.id, "aria-label": zahl ? name + " (" + zahl.text + ")" : name, title: zahl ? name + " (" + zahl.text + ")" : name, "data-zahl": zahl ? String(zahl.n) : null,
      "aria-current": an ? (gruppe ? "true" : "page") : null, "data-an": an ? "1" : null, "data-aktuell": an ? "1" : null, "data-offen": pop ? "1" : null,
      "aria-haspopup": gruppe ? "true" : null, "aria-expanded": gruppe ? String(menue) : null, "aria-controls": gruppe ? "pb-nav-menue-" + g.id : null,
      onClick: gruppe ? function (e) { gruppeKlick(e, g.id); } : null,
      onKeydown: function (e) { gruppeTaste(e, g.id, gruppe); }
    }, gruppe ? {} : { href: P.nav.href(g) }), icon(g.icon), h("span", { class: "pb-nav-text" }, h("span", null, name), zahl ? h("span", { class: "pb-zaehler", "aria-hidden": "true" }, String(zahl.n)) : null));
    if (!gruppe) return [knopf, pop ? namensschild(g, popNeu) : null];
    return [knopf, flaeche(g, stand, pop, popNeu),
      menue ? h("span", { class: "pb-flyout-bruecke", "data-nav-zone": g.id, "aria-hidden": "true" }) : null];
  }
  /** Menü eines Bereichs: Titel wie das Symbol, darunter seine Seiten. Es steht immer im Dokument
   *  (verborgen, solange es zu ist), damit aria-controls stets auf etwas zeigt. */
  function flaeche(g, stand, pop, popNeu) {
    var menue = !!pop && pop.art !== "schild", titelId = "pb-nav-titel-" + g.id;
    var ts = g.kinder.some(function (x) { return stand.inLeiste === x; }) ? stand.inLeiste.id : g.kinder[0].id;
    return h("div", {
      class: "pb-flyout", "data-nav-zone": g.id, "data-art": pop ? (menue ? "menue" : "schild") : null, "data-neu": popNeu ? "1" : null, hidden: pop ? null : true
    },
      h("div", { class: "pb-flyout-titel", id: titelId, "aria-hidden": "true" }, h("span", null, P.nav.text(g))),
      menue ? h("ul", { class: "pb-nav-unter pb-baum pb-flyout-liste", role: "tree", id: "pb-nav-menue-" + g.id, "aria-labelledby": titelId, onKeydown: function (e) { flaecheTasten(e, g.id); } },
        g.kinder.map(function (x) {
          return h("li", { class: "pb-baum-knoten", role: "none", "data-ebene": "2", "data-id": x.id },
            h("div", { class: "pb-baum-zeile", "data-aktuell": stand.inLeiste === x ? "1" : null },
              eintrag(x, { stand: stand, ts: ts, ebene: 2, ebeneAria: 1, beiKlick: function () { navSetzen(null); } })));
        }))
        : h("div", { id: "pb-nav-menue-" + g.id, hidden: true }));
  }
  function flaecheTasten(e, id) {
    var l = [].slice.call(e.currentTarget.querySelectorAll('[role="treeitem"]')), i = l.indexOf(document.activeElement), k = e.key;
    function geh(x) { if (!x) return; e.preventDefault(); x.focus(); }
    if (k === "ArrowDown") geh(l[Math.min(l.length - 1, i + 1)]);
    else if (k === "ArrowUp") geh(l[Math.max(0, i - 1)]);
    else if (k === "Home") geh(l[0]);
    else if (k === "End") geh(l[l.length - 1]);
    else if (k === "ArrowLeft" || k === "Escape") { e.preventDefault(); e.stopPropagation(); zumSymbol(id); }
    else if (k === "Tab") navSetzen(null);
  }
  function namensschild(g, popNeu) {
    return h("div", { class: "pb-flyout", "data-art": "schild", "data-neu": popNeu ? "1" : null, "aria-hidden": "true" },
      h("div", { class: "pb-flyout-titel" }, h("span", null, P.nav.text(g))));
  }
  /** Legt das offene Menü (oder das Schild) neben sein Symbol, fest zum Fenster, nie hinaus. */
  function popPlatzieren() {
    var o = P.zustand.navOffen;
    var leiste = document.querySelector("nav.pb-nav[data-pop]");
    var knopf = o && leiste && leiste.querySelector(P.auswahl("data-nav-zone", o.id) + ".pb-nav-eintrag");
    var pop = knopf && leiste.querySelector(".pb-flyout:not([hidden])");
    if (!pop) return;
    var RAND = 8, ABSTAND = 8;
    var r = knopf.getBoundingClientRect(), hoehe = pop.offsetHeight, vh = window.innerHeight;
    var oben = Math.max(RAND, Math.min(r.top - 1, vh - RAND - hoehe));
    var links = leiste.getBoundingClientRect().right + ABSTAND;
    pop.style.top = oben + "px"; pop.style.left = links + "px";
    var bruecke = leiste.querySelector(".pb-flyout-bruecke");
    if (bruecke) {
      var b0 = Math.min(r.top, oben), b1 = Math.max(r.bottom, oben + hoehe);
      bruecke.style.top = b0 + "px"; bruecke.style.height = (b1 - b0) + "px";
      bruecke.style.left = r.right + "px"; bruecke.style.width = (links - r.right) + "px";
    }
  }
  function eingeklappt() { return !!document.querySelector('nav.pb-nav[data-zu="1"]'); }
  function zoneVon(el) {
    var z = el && el.closest ? el.closest("[data-nav-zone]") : null;
    return z ? z.getAttribute("data-nav-zone") : null;
  }
  function navSetzen(o) {
    var alt = P.zustand.navOffen || null;
    if (!o) {
      hoverAbbrechen();
      // Ein Neuaufbau unter dem ruhenden Zeiger ist kein neuer Öffnungswunsch.
      if (alt && zeigerZone) gesperrt = zeigerZone;
    }
    if (!o && !alt) return;
    if (o && alt && o.id === alt.id && o.art === alt.art) return;
    P.setze({ navOffen: o });
  }
  function festOeffnen(id) {
    var teil = { navOffen: { id: id, art: "fest" } };
    if (P.zustand.offen) teil.offen = null;
    P.setze(teil);
  }
  function punkte(id) {
    var m = document.querySelector(".pb-flyout" + P.auswahl("data-nav-zone", id) + " .pb-baum");
    return m ? [].slice.call(m.querySelectorAll('[role="treeitem"]')) : [];
  }
  function menueOeffnen(id, wohin) {
    hoverAbbrechen();
    festOeffnen(id);
    P.danach(function () {
      var l = punkte(id);
      if (!l.length) return;
      var z = wohin === "letzt" ? l[l.length - 1] : l[0];
      z.focus({ preventScroll: true });
    });
  }
  function zumSymbol(id) {
    hoverAbbrechen();
    var b = document.querySelector(".pb-nav-eintrag" + P.auswahl("data-nav-zone", id));
    if (b) b.focus();
    gesperrt = id;
    navSetzen(null);
  }
  function gruppeKlick(e, id) {
    var o = P.zustand.navOffen;
    hoverAbbrechen();
    if (o && o.id === id && o.art === "fest") { gesperrt = id; navSetzen(null); return; }
    if (e.detail === 0) menueOeffnen(id, "erst");
    else festOeffnen(id);
  }
  function gruppeTaste(e, id, gruppe) {
    var k = e.key;
    if (gruppe && (k === "Enter" || k === " ")) {
      e.preventDefault(); e.stopPropagation();
      hoverAbbrechen();
      var o = P.zustand.navOffen;
      if (o && o.id === id && o.art === "fest") zumSymbol(id);
      else menueOeffnen(id, "erst");
    } else if (gruppe && k === "ArrowRight") {
      e.preventDefault(); e.stopPropagation(); menueOeffnen(id, "erst");
    } else if (k === "ArrowDown" || k === "ArrowUp" || k === "Home" || k === "End") {
      // Zwischen den Symbolen wandern.
      e.preventDefault();
      var l = [].slice.call(document.querySelectorAll("nav.pb-nav[data-zu] .pb-nav-liste > .pb-nav-eintrag")), i = l.indexOf(e.currentTarget);
      var j = k === "Home" ? 0 : k === "End" ? l.length - 1 : k === "ArrowDown" ? Math.min(l.length - 1, i + 1) : Math.max(0, i - 1);
      var z = l[j];
      if (z) z.focus();
    } else if ((k === "Escape" || k === "ArrowLeft") && P.zustand.navOffen) {
      e.preventDefault(); e.stopPropagation();
      hoverAbbrechen();
      gesperrt = id; navSetzen(null);
    }
  }
  function hoverAbbrechen() { clearTimeout(hoverTimer); hoverZiel = undefined; }
  function planeHover(ziel, ms) {
    if (hoverZiel === ziel) return;
    clearTimeout(hoverTimer);
    hoverZiel = ziel;
    hoverTimer = setTimeout(function () {
      hoverZiel = undefined;
      var o = P.zustand.navOffen;
      if (ziel === null) { if (o && o.art === "maus") navSetzen(null); return; }
      if (!eingeklappt() || P.zustand.offen || P.zustand.palette || !document.querySelector(".pb-nav-eintrag" + P.auswahl("data-nav-zone", ziel))) return;
      navSetzen({ id: ziel, art: "maus" });
    }, ms);
  }
  document.addEventListener("pointerover", function (e) {
    if (e.pointerType === "touch") return;
    var zone = zoneVon(e.target);
    zeigerZone = zone;
    if (zone !== gesperrt) gesperrt = null;
    if (!eingeklappt() || P.zustand.offen || P.zustand.palette) { hoverAbbrechen(); return; }
    var o = P.zustand.navOffen;
    if (zone && zone === gesperrt) hoverAbbrechen();
    else if (zone && o && o.id === zone && o.art !== "schild") hoverAbbrechen();
    else if (zone) planeHover(zone, o && o.id !== zone && o.art !== "schild" && document.getElementById("pb-nav-menue-" + o.id) ? WECHSEL_MS : AUF_MS);
    else if (o && o.art === "maus") planeHover(null, ZU_MS);
    else hoverAbbrechen();
  });
  document.addEventListener("pointerout", function (e) {
    if (e.pointerType === "touch" || e.relatedTarget) return;
    zeigerZone = null;
    var o = P.zustand.navOffen;
    if (o && o.art === "maus") planeHover(null, ZU_MS);
    else hoverAbbrechen();
  });
  // Klick außerhalb schließt (Einfangphase, weil Menüknöpfe der Seiten den Klick anhalten).
  document.addEventListener("click", function (e) {
    var o = P.zustand.navOffen;
    if (o && zoneVon(e.target) !== o.id) navSetzen(null);
  }, true);
  document.addEventListener("focusin", function (e) {
    var o = P.zustand.navOffen, el = e.target, zone = zoneVon(el);
    if (zone && (zone === gesperrt || (o && o.id === zone))) return;
    var sichtbar = false;
    try { sichtbar = el.matches("nav.pb-nav[data-zu] .pb-nav-liste > .pb-nav-eintrag:focus-visible"); } catch (x) {}
    if (zone && sichtbar && eingeklappt()) { navSetzen({ id: zone, art: "schild" }); return; }
    if (o && o.art !== "maus" && zoneVon(e.relatedTarget) === o.id) navSetzen(null);
  });
  window.addEventListener("resize", function () { if (P.zustand.navOffen) popPlatzieren(); });
  P.beiWegwechsel(function () {
    hoverAbbrechen(); P.zustand.navOffen = null;
    if (P.zustand.leisteOffen) { P.zustand.leisteOffen = false; P.danach(function () { var b = oeffner(); if (b) b.focus(); }); }
  });

  // ------------------------------------------------------------ Kopfzeile
  /** Brotkrumen (E3): ab 1.0.0 nur, was über der Seite steht (P.nav.stand, eltern), jedes Glied ein Link;
   *  die Seite selbst nennt ihr Seitenkopf. Steht nichts darüber, entfällt die Navigation. Reicht der
   *  Platz nicht, werden mittlere Glieder zu „…“ mit Ausklappmenü (krumenMessen); erstes und letztes
   *  bleiben sichtbar.
   *  Den Titel nennt die Kopfzeile nur, wo ihn sonst nichts dauerhaft zeigt: auf dem Handy und auf Seiten
   *  ohne Seitenkopf (`ohneKopf`, der Editor: Dort rollt der Titel mit dem Blatt davon). Vorlesende haben
   *  dafür die h1 der Seite. */
  var krumenMenue = false;
  function kopfzeile(z, stand, ohneKopf) {
    var ort = stand.krumen, liste = ort.eltern, handy = modus() === "handy", mitTitel = handy || ohneKopf;
    var menue = handy ? h("button", { class: "btn btn-ghost btn-icon pb-menueknopf", type: "button", "data-k": "nav-menue", title: t("r.menueAuf"), "aria-label": t("r.menueAuf"),
      "aria-expanded": String(!!z.leisteOffen), "aria-controls": "pb-nav", "aria-haspopup": "dialog", onClick: ueberOeffnen }, icon("list")) : null;
    // Was die Seite hinter ihrem Titel zeigt (der Stand eines Texts, textstatus.js).
    var selbst = ort.titel ? ort.segmente[ort.segmente.length - 1] : null, nach = (selbst && selbst.nach) || null;
    var mitte = liste.slice(1, -1);
    P.danach(krumenMessen);
    // Vor jedem Glied sein Symbol (das der Seitenleiste, bei Objekten das ihre), als Teil des Links.
    function inhalt(k) { return [k.icon ? icon(k.icon) : null, h("span", { class: "pb-krume-text" }, k.text)]; }
    return h("header", { class: "pb-krumen", "data-titel": mitTitel ? "1" : null }, menue,
      // Zurück und Vor im Verlauf des Fensters (ab 1.0.0, P.verlauf); auf dem Handy führt das System zurück.
      handy ? null : h("div", { class: "pb-verlauf", role: "group", "aria-label": t("r.verlauf") }, verlaufKnopf("zurueck"), verlaufKnopf("vor")),
      liste.length ? h("nav", { "aria-label": t("r.krumen"), "data-k": "krumen" },
        h("ol", null, liste.map(function (k, i) {
          var seg = !k.href ? h("span", Object.assign({ class: "pb-krume", "data-k": k.k, title: k.text }, k.attr || {}), inhalt(k))
            // Auf dem Handy sind die Brotkrumen nur für Vorlesende da (optisch verborgen): kein Tab-Halt.
            : h("a", Object.assign({ class: "pb-krume", href: k.href, "data-k": k.k, title: k.text, tabindex: handy ? "-1" : null }, k.attr || {}), inhalt(k));
          var li = h("li", { "data-nr": String(i) }, seg);
          // Auf dem Handy sind die Brotkrumen nur für Vorlesende da: dort ohne „…“.
          if (i === 0 && mitte.length && !handy) {
            return [li, h("li", { class: "pb-krumen-mehr", hidden: true },
              h("button", { class: "pb-krumen-knopf", type: "button", "data-k": "krumen-mehr", "aria-label": t("r.krumenMehr"), title: t("r.krumenMehr"), "aria-expanded": String(krumenMenue),
                "aria-controls": krumenMenue ? "pb-krumen-menue" : null, onClick: function () { krumenMenue = !krumenMenue; P.planen(); } }, "…"),
              // Das Menü entsteht erst beim Öffnen (sonst stünden seine Links doppelt im Dokument).
              krumenMenue ? h("ul", { class: "pb-krumen-menue", id: "pb-krumen-menue" }, mitte.map(function (m, j) {
                return h("li", { "data-nr": String(j + 1) }, m.href ? h("a", { href: m.href, onClick: function () { krumenMenue = false; } }, inhalt(m)) : h("span", null, inhalt(m)));
              })) : null)];
          }
          return li;
        }))) : null,
      mitTitel ? h("span", { class: "pb-kopf-titelzeile" }, h("span", { class: "pb-kopf-titel", "aria-hidden": "true", title: handy ? null : ort.name }, ort.name), nach) : null,
      // Ab 1.0.0 steht die Suche in der Seitenleiste (seitenleiste); auf dem Handy, wo sie in der
      // Schublade liegt, zusätzlich als Symbol hier.
      handy ? suchKnopf(true, "kopf-suche") : null,
      // Ab Etappe 1 von docs/VEREINFACHUNG.md „Veröffentlichen · n“ auf jeder Seite (website.js), ab 1.0.0
      // ganz rechts oben.
      P.veroeff && P.websiteAn() ? P.veroeff.knopf() : null);
  }
  /** „Zurück“ oder „Vor“ (history.back/forward); ohne Ziel abgeschaltet. */
  function verlaufKnopf(art) {
    var zurueck = art === "zurueck", wort = t("r." + art), an = zurueck ? P.verlauf.zurueck() : P.verlauf.vor();
    return h("button", { class: "btn btn-ghost btn-icon pb-iknopf pb-verlauf-knopf", type: "button", "data-k": "kopf-" + art, title: wort, "aria-label": wort, disabled: !an || null,
      onClick: function () { if (zurueck) history.back(); else history.forward(); } }, icon(zurueck ? "arrow-left" : "arrow-right"));
  }
  /** „Suchen“ (⌘K/Strg+K): ab 1.0.0 als Feld oben in der Seitenleiste neben dem Klappknopf, eingeklappt
   *  und auf dem Handy als Symbol. */
  function suchKnopf(symbol, k) {
    return h("button", { class: symbol ? "btn btn-ghost btn-icon pb-iknopf pb-suchsymbol" : "pb-suchknopf", type: "button", "data-k": k, title: t("r.suchenLang").replace("⌘K", suchKuerzel()),
      "aria-label": t("r.suchen"), "aria-keyshortcuts": "Meta+K Control+K", onClick: function () { paletteOeffnen(); } },
      icon("magnifying-glass"), symbol ? null : [h("span", { class: "pb-suchknopf-text" }, t("r.suchen")), h("kbd", null, suchKuerzel())]);
  }
  /** Fasst mittlere Segmente zu „…“ zusammen, bis die Brotkrumen in eine Zeile passen. */
  function krumenMessen() {
    var nav = document.querySelector('.pb-krumen > nav[data-k="krumen"]'), ol = nav && nav.querySelector("ol");
    if (!ol || modus() === "handy") return;
    var segs = [].slice.call(ol.querySelectorAll(":scope > li[data-nr]")), mehr = ol.querySelector(":scope > .pb-krumen-mehr");
    if (!mehr || segs.length < 3) return;
    var punkte = [].slice.call(mehr.querySelectorAll(".pb-krumen-menue > li"));
    segs.forEach(function (li) { li.hidden = false; });
    segs[0].removeAttribute("data-kurz");
    mehr.hidden = true;
    // Es passt, solange nichts überläuft und kein Glied seinen Text kürzt, außer es ist schon so breit wie
    // erlaubt (höchstens 32ch, danach Ellipse). Der Text steht ab 1.0.0 neben dem Symbol in .pb-krume-text.
    var passt = function () {
      if (ol.scrollWidth > ol.clientWidth + 1) return false;
      return segs.every(function (li) {
        var k = li.hidden ? null : li.querySelector(".pb-krume"), tx = k && k.querySelector(".pb-krume-text");
        if (!tx || tx.scrollWidth <= tx.clientWidth + 1) return true;
        var max = parseFloat(getComputedStyle(k).maxWidth);
        return isFinite(max) && k.getBoundingClientRect().width >= max - 1;
      });
    };
    var versteckt = {};
    for (var i = 1; i < segs.length - 1 && !passt(); i++) { segs[i].hidden = true; mehr.hidden = false; versteckt[i] = true; }
    // Zuletzt bleibt vom ersten Glied nur sein Symbol (mit breiter Schrift des Systems blieb dem
    // letzten sonst keine Breite).
    if (!passt()) segs[0].setAttribute("data-kurz", "1");
    punkte.forEach(function (p) { p.hidden = !versteckt[+p.getAttribute("data-nr")]; });
    if (mehr.hidden) krumenMenue = false;
  }
  document.addEventListener("click", function (e) {
    if (krumenMenue && !(e.target.closest && e.target.closest(".pb-krumen-mehr"))) { krumenMenue = false; P.planen(); }
  }, true);
  window.addEventListener("resize", function () { krumenMessen(); });

  // ------------------------------------------------------------ Suchpalette
  function suchKuerzel() { return P.suche.kuerzel(); }
  function paletteOeffnen() { P.suche.oeffnen(); }
  function paletteSchliessen(rueck) { P.suche.schliessen(rueck); }
  window.addEventListener("keydown", function (e) {
    if ((e.metaKey || e.ctrlKey) && !e.altKey && !e.shiftKey && (e.key.toLowerCase() === "k" || e.code === "KeyK")) {
      e.preventDefault(); e.stopPropagation(); if (e.repeat) return;
      if (P.zustand.palette) paletteSchliessen(true); else paletteOeffnen();
    }
  }, true);
  document.addEventListener("keydown", function (e) {
    if (e.defaultPrevented) return;
    if (e.key === "Escape" && P.zustand.palette) { e.preventDefault(); paletteSchliessen(true); }
    else if (e.key === "Escape" && P.zustand.offen) { P.setze({ offen: null }); }
    else if (e.key === "Escape" && krumenMenue) { krumenMenue = false; P.planen(); P.danach(function () { var b = document.querySelector('[data-k="krumen-mehr"]'); if (b) b.focus(); }); }
    else if (e.key === "Escape" && P.zustand.navOffen) { gesperrt = P.zustand.navOffen.id; var id = P.zustand.navOffen.id; navSetzen(null); var b = document.querySelector(".pb-nav-eintrag" + P.auswahl("data-nav-zone", id)); if (b && document.activeElement && document.activeElement.closest && document.activeElement.closest(".pb-flyout")) b.focus(); }
    else if (e.key === "Escape" && P.zustand.leisteOffen && !P.zustand.palette && !(e.target.closest && e.target.closest(".pb-palette"))) { e.preventDefault(); ueberSchliessen(); }
  });

  // ------------------------------------------------------------ Werkstatt und Stand der Website
  /** Übernimmt den Stand der Werkstatt (werkstatt_stand oder die Antwort eines ihrer Befehle) nach
   *  P.zustand.werkstatt, dazu Name und Adresse der geöffneten Website nach P.zustand.website. */
  /** Eine Adresse der Vorschau (eigene Herkunft, werkstatt_stand.vorschau): `pfad` der erzeugten
   *  Website, der Entwurf unter "/_entwurf/…". Ohne bekannte Herkunft dieselbe wie die Oberfläche. */
  P.vorschauAdresse = function (pfad) {
    var w = P.zustand.werkstatt;
    return ((w && w.vorschau) || "") + (pfad || "/");
  };
  P.werkstattUebernehmen = function (w) {
    if (!w) return;
    // Links und Rahmen dürfen außer der eigenen Herkunft nur auf die Vorschau zeigen (P.h, kern.js).
    P.herkunftErlauben(w.vorschau);
    var offen = (w.websites || []).filter(function (x) { return x.offen; })[0] || null;
    // Die Anrede gehört der Werkstatt, sobald Schritt 1 gespeichert ist; vorher gilt die dort gewählte
    // (wie die Sprache in diesem Browser gemerkt, damit sie ein Neuladen übersteht).
    var anrede = w.eingerichtet || w.zustimmung ? (w.anrede === "sie" ? "sie" : "du") : P.zustand.anrede || (lesen("publisher.anrede") === "sie" ? "sie" : "du");
    P.setze({ werkstatt: w, anrede: anrede, website: offen ? { kennung: offen.kennung, name: offen.name || "", adresse: offen.adresse || "" } : null });
  };

  /** Ist die Website-Funktion an (Einstellungen › Du und Publisher, werkstatt.json)? Aus ist Publisher
   *  nur Schreibwerkstatt: Website, Briefkasten, Veröffentlichen und Webspace sind ausgeblendet. */
  P.websiteAn = function () { var w = P.zustand.werkstatt; return !w || w.websiteFunktion !== false; };
  /** Seiten, die es nur mit eingeschalteter Website gibt; die Übersicht (website ohne Teile) bleibt. */
  function nurMitWebsite(weg) { return weg.name === "briefkasten" || (weg.name === "website" && (weg.teile || []).length > 0); }

  // ------------------------------------------------------------ Gesamtbau
  function bau(z) {
    // Nur bei einem Wechsel setzen: Schon dasselbe noch einmal zu setzen, lässt die Engine den Stil der ganzen Seite neu rechnen.
    if (document.documentElement.lang !== P.sprache()) document.documentElement.lang = P.sprache();
    var d = P.seiten[z.weg.name];
    var fokus = !!(z.fokus && d && d.fokusFaehig), m = modus();
    if (fokus && z.leisteOffen) z.leisteOffen = false;
    var inhalt;
    B.rechteLeiste();
    try { inhalt = !P.websiteAn() && nurMitWebsite(z.weg) && P.werkstatt ? P.werkstatt.websiteAusSeite() : d ? (d.bau ? d.bau(z.weg, z) : B.laden()) : null; }
    catch (f) { console.error(f); inhalt = h("div", { class: "pb-fehlerflaeche" }, B.fehler({ text: String(f && f.message || f) })); }
    // Die Leiste nach der Seite: Sie hat ihre Daten (Titel, Objekt) dann schon gemeldet.
    var stand = navStand(z);
    // Browser-Tab (E3): letztes Segment, bei Objekten die Liste, dann „Publisher“.
    if (document.title !== stand.krumen.tab) document.title = stand.krumen.tab;
    P.suche.zeichnen(z, stand);
    // Die rechte Seitenleiste der Seite (B.seite, rechts.leiste) steht wie die linke über die ganze Höhe
    // neben dem Hauptbereich, auch im Vollbild. Liegt eine der beiden über dem Inhalt, ist alles andere träge.
    // Öffnet die rechte ein Fenster der Seite (etwa „Versionen und Verlauf“), liegt es über ihr: Dann ist
    // sie träge und nicht der Hauptbereich, in dem das Fenster steht; geschlossen gilt wieder die Leiste.
    var rl = B.rechteLeiste(), rUeber = !!(rl && rl.ueber), lUeber = !fokus && m !== "desktop" && !!z.leisteOffen;
    var fensterDarueber = rUeber && inhalt instanceof Element && !!inhalt.querySelector(".pb-modal-schleier");
    var links = fokus ? null : leistenteil(z, m, stand), rechts = rl ? rl.knoten : null;
    if (rUeber && links instanceof Node) links.setAttribute("inert", "");
    if ((lUeber || fensterDarueber) && rechts) rechts.forEach(function (x) { x.setAttribute("inert", ""); });
    return h("div", { class: "pb-app", inert: z.palette ? true : null, "data-modus": m, "data-leiste": fokus ? "aus" : m === "desktop" && !z.leisteZu ? "offen" : m === "handy" ? "aus" : "zu",
        "data-rleiste": rl ? (rl.offen ? "offen" : "zu") : null },
      links,
      h("main", { class: "pb-main", inert: lUeber || (rUeber && !fensterDarueber) ? true : null },
        fokus ? null : kopfzeile(z, stand, inhalt instanceof Element && (inhalt.matches("[data-ohne-kopf]") || !!inhalt.querySelector("[data-ohne-kopf]"))),
        h("div", { class: "pb-panel", "data-fokus": fokus ? "1" : null }, inhalt),
        B.toastKnoten()),
      rechts,
      // Fenster der Werkstatt (neue Website, Entfernen, neuer Schlüssel; seiten/werkstatt.js).
      // Darunter, wenn keines offen ist: die Frage nach dem Öffnen eines Dokuments (dokumente.js).
      // Solange ein Update installiert wird, steht nur dessen Fenster da (einstellungen_updates.js).
      (P.updates ? P.updates.fenster() : null) || (P.werkstatt ? P.werkstatt.ueber(z) : null) || P.dokumente.fenster(),
      // „Kategorien verwalten“ (seiten/taxonomie.js): dasselbe Fenster von jeder Seite aus.
      P.kategorienFenster(),
      // Das Fenster „Veröffentlichen“ (website.js).
      fokus || !P.veroeff || !P.websiteAn() ? null : P.veroeff.fenster(),
      // „Änderungen speichern?“ vor dem Schließen liegt über allem (schliessen.js).
      P.schluss.fenster());
  }

  // ------------------------------------------------------------ Start
  /* Ohne Konten und Anmeldung (docs/UMBAU.md, E4): Erst der Stand der Werkstatt (Sprache der Oberfläche,
   * geöffnete Website), dann der erste Weg; Startseite ist die Übersicht. Ist die Werkstatt noch
   * nicht eingerichtet, fehlt die Zustimmung oder ist keine Website offen, zeigt die Oberfläche nur
   * die Werkstatt (Einrichtung oder die Liste der Websites, seiten/werkstatt.js) unter /admin/ und
   * betritt keine Seite, die eine Website bräuchte. Antwortet der Kern nicht, steht die Oberfläche trotzdem, in der zuletzt
   * gewählten Sprache, und jede Seite meldet ihren Fehler selbst. */
  window.addEventListener("DOMContentLoaded", function () {
    P.zustand.leisteZu = lesen("publisher.leisteZu") === "1";
    var app = document.getElementById("app");
    app.replaceChildren(B.laden());
    Verbindung.werkstatt("werkstatt_stand", {}).then(function (w) { P.werkstattUebernehmen(w); return w; }, function () { return null; }).then(function (w) {
      // Die Sprache gehört der Werkstatt; vor der Einrichtung gilt die hier gewählte (seiten/werkstatt.js).
      var spr = (w && w.eingerichtet && w.sprache) || lesen("publisher.sprache") || (w && w.sprache);
      if (spr && P.SPRACHEN.indexOf(spr) >= 0) { P.zustand.sprache = spr; merken("publisher.sprache", spr); }
      // Ohne Zustimmung zum aktuellen Stand der Rechtstexte (zugestimmt) zeigt sie zuerst Schritt 1.
      if (w && (!w.eingerichtet || !w.zugestimmt || !w.offen)) {
        if (location.pathname !== "/admin/") history.replaceState(null, "", "/admin/" + location.search);
        P.werkstatt.starten(app);
        return;
      }
      B.daten("webVeroeff", "website_veroeffentlichung");
      P.start(app, bau, { basis: "/admin/", start: "website" });
      P.dokumente.starten(w);
    });
  });
})();
