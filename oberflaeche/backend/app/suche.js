/* Die Suchpalette (Strg + K, auf macOS ⌘K) bleibt außerhalb des neu gezeichneten App-Rahmens verbunden. Dadurch
 * überstehen Eingabe, Auswahl, Fokus und Scrollstand auch eintreffende Hintergrundantworten.
 * Gruppen: Bereiche (aus dem Navigationsregister), Texte und Dateien der Bibliothek; Texte und Dateien
 * findet sie im Namen und in der Beschreibung (eine Volltextsuche in Dateien gibt es ab Etappe 7 von
 * docs/VEREINFACHUNG.md nicht mehr). Ohne Eingabe zeigt sie die zuletzt besuchten Bereiche (je Website
 * gemerkt, P.jeWebsite), die zuletzt bearbeiteten Texte und die zuletzt hinzugefügten Dateien. */
(function () {
  "use strict";
  var h = P.h, t = P.t, icon = P.icon, fenster = null, letzterWeg = null;
  /** Das Kürzel der Suche, passend zum System (P.kuerzel: „Strg + K“, auf macOS „⌘K“). */
  function kuerzel() { return P.kuerzel("Mod+K"); }
  function schluessel(art) { return P.jeWebsite("publisher.suche." + art); }
  function lesen(art) {
    try { var l = JSON.parse(localStorage.getItem(schluessel(art)) || "[]"); return Array.isArray(l) ? l.filter(function (x) { return typeof x === "string"; }) : []; } catch (e) { return []; }
  }
  function merken(art, id) {
    if (!id) return;
    var l = [id].concat(lesen(art).filter(function (x) { return x !== id; })).slice(0, 30);
    try { localStorage.setItem(schluessel(art), JSON.stringify(l)); } catch (e) {}
  }
  function zielschluessel(weg) { return P.adresse.apply(null, weg); }
  function eindeutig(l) {
    var gesehen = new Set();
    return l.filter(function (x) { if (!x || gesehen.has(x.id)) return false; gesehen.add(x.id); return true; });
  }
  /* Ab 0.25.0 kommen die Ziele aus dem Navigationsregister (navigation.js): jede Seite der Leiste, jede
   * Einstellungsseite, Hilfe und Nutzungsbedingungen. Gefunden werden sie über ihren Namen, ihren Pfad
   * („Schreibwerkstatt › Alle Texte“), ihre Beschreibung und alte Begriffe (Aliasse, etwa „Mediathek“
   * für die Bibliothek). */
  function bereiche() {
    var l = P.nav.suchziele().map(function (x) {
      return { id: zielschluessel(x.ziel), text: x.text, icon: x.icon, begriffe: [x.text].concat(x.begriffe || []), go: function () { P.navigiere.apply(null, x.ziel); } };
    });
    // Seiten können weitere Ziele beitragen (die Kapitel der Hilfe).
    (P.paletteAktionen ? P.paletteAktionen() : []).forEach(function (x) {
      l.push({ id: Array.isArray(x.ziel) ? zielschluessel(x.ziel) : "aktion:" + x.text, text: x.text, icon: x.icon, begriffe: [x.text], go: x.go });
    });
    // Gleiche Ziele erscheinen nur einmal (ein Bereich führt zu seiner Standardseite): mit dem
    // genauesten Pfad und den Begriffen aller, damit etwa „Mediathek“ und „Bibliothek“ treffen.
    var nach = {}, aus = [];
    l.forEach(function (x) {
      var da = nach[x.id];
      if (!da) { nach[x.id] = x; aus.push(x); return; }
      da.begriffe = da.begriffe.concat(x.begriffe);
      if (String(x.text).length > String(da.text).length) { da.text = x.text; da.icon = x.icon; }
    });
    return aus;
  }
  function bereichMerken() {
    var w = P.zustand.weg, weg = JSON.stringify([w.name, w.teile]);
    if (weg === letzterWeg) return;
    letzterWeg = weg;
    var k = P.nav.stand(w).aktiv;
    while (k && !k.route) k = P.nav.knoten(k.eltern);
    if (!k) return;
    var id = zielschluessel(P.nav.ziel(k).route);
    if (bereiche().some(function (x) { return x.id === id; })) merken("bereiche", id);
  }
  function oeffnen() {
    if (P.zustand.palette) return;
    if (fenster) fenster.remove(); fenster = null;
    var aktiv = document.activeElement;
    var p = { q: "", i: 0, fokus: aktiv && aktiv.getAttribute("data-k") };
    P.setze({ palette: p, navOffen: null, offen: null });
    var e = (P.zustand.daten || {}).texte;
    B.daten("texte", "texte_liste", {}, !!e && e.status !== "laedt" && !e.laeuft);
    var dateien = (P.zustand.daten || {}).suchdateien;
    B.daten("suchdateien", "bibliothek_liste", {}, !!dateien && dateien.status !== "laedt" && !dateien.laeuft);
  }
  function schliessen(rueck) {
    var p = P.zustand.palette;
    if (!p) return;
    if (fenster) fenster.remove(); fenster = null;
    P.setze({ palette: null });
    if (rueck) P.danach(function () {
      var ziel = p.fokus ? document.querySelector(P.auswahl("data-k", p.fokus)) : null;
      // Sonst das sichtbare „Suchen“ (Seitenleiste oder, auf dem Handy, das Symbol oben).
      if (!ziel || !ziel.offsetParent) ziel = [].filter.call(document.querySelectorAll('[data-k="nav-suche"], [data-k="kopf-suche"]'), function (x) { return x.offsetParent; })[0] || ziel;
      if (ziel) ziel.focus({ preventScroll: true });
    });
  }
  function grundform(w) { return String(w || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase(); }
  function gruppen(p) {
    var q = grundform(p.q.trim()), alleBereiche = bereiche();
    var bereichsliste = q ? alleBereiche.filter(function (x) { return x.begriffe.some(function (b) { return grundform(b).indexOf(q) >= 0; }); }) : lesen("bereiche").map(function (id) { return alleBereiche.find(function (x) { return x.id === id; }); }).filter(Boolean).slice(0, 3);
    var texte = (((P.zustand.daten || {}).texte || {}).wert || []).slice().sort(function (a, b) { return String(b.geaendert || "").localeCompare(String(a.geaendert || "")) || String(a.id).localeCompare(String(b.id)); });
    texte = eindeutig(texte).filter(function (x) { return !q || grundform(x.titel + " " + (x.beschreibung || "")).indexOf(q) >= 0; });
    if (!q) texte = texte.slice(0, 3);
    var dateien = ((((P.zustand.daten || {}).suchdateien || {}).wert) || []).filter(function (x) { return !x.papierkorb && (!q || grundform(x.name + " " + (x.beschreibung || "")).indexOf(q) >= 0); })
      .sort(function (a, b) { return String(b.erstellt || "").localeCompare(String(a.erstellt || "")) || String(a.id).localeCompare(String(b.id)); });
    if (!q) dateien = dateien.slice(0, 3);
    return [
      { id: "bereiche", icon: "compass", titel: t("ui081." + (q ? "suchBereiche" : "letztBereiche")), e: bereichsliste },
      { id: "texte", icon: "pencil-simple", titel: t("ui081." + (q ? "suchTexte" : "letztTexte")), e: texte.map(function (x) { return { id: x.id, text: x.titel || t("r.ohneTitel"), icon: "file-text", go: function () { P.navigiere("text", x.id); } }; }) },
      { id: "dateien", icon: "images", titel: t("ui081." + (q ? "suchDateien" : "letztDateien")), e: dateien.map(function (x) { return { id: x.id, text: x.name, icon: "file", go: function () { P.bibliothek.oeffnen(x.id); } }; }) }
    ];
  }
  function auswaehlen(p, rollen) {
    p.i = Math.max(0, Math.min(p.i, p.eintraege.length - 1));
    var knoepfe = p.liste.querySelectorAll('[role="option"]');
    knoepfe.forEach(function (k, i) { k.setAttribute("aria-selected", String(i === p.i)); });
    p.feld.setAttribute("aria-activedescendant", knoepfe[p.i] ? knoepfe[p.i].id : "");
    if (rollen && knoepfe[p.i]) knoepfe[p.i].scrollIntoView({ block: "nearest" });
  }
  function aktualisieren(p) {
    if (!p.zeichnen) p.zeichnen = function () { ergebnisseZeichnen(p); };
    P.nachBedienung(p.zeichnen);
  }
  function ergebnisseZeichnen(p) {
    if (P.zustand.palette !== p || !p.knoten) return;
    var g = gruppen(p), signatur = JSON.stringify([P.sprache(), p.q, g.map(function (x) { return [x.id, x.titel, x.e.map(function (e) { return [e.id, e.text, e.icon]; })]; })]);
    p.eintraege = [];
    g.forEach(function (x) { p.eintraege.push.apply(p.eintraege, x.e); });
    if (p.signatur !== signatur) {
      p.signatur = signatur; var nr = -1;
      // Mit Suchbegriff zeigt die Palette nur Gruppen mit Treffern; gibt es gar keinen, steht das einmal
      // da (nicht je Gruppe). Ohne Suchbegriff bleiben alle drei Gruppen mit ihren letzten Einträgen.
      var gesucht = !!p.q.trim(), sichtbar = gesucht ? g.filter(function (x) { return x.e.length; }) : g;
      p.liste.replaceChildren.apply(p.liste, sichtbar.length ? sichtbar.map(function (g) {
        return h("section", { class: "pb-palette-gruppe", role: "group", "data-suchgruppe": g.id, "aria-labelledby": "suche-gruppe-" + g.id },
          h("div", { class: "pb-label pb-palette-gruppe-titel", id: "suche-gruppe-" + g.id }, icon(g.icon), g.titel),
          g.e.length ? g.e.map(function (e) { var i = ++nr; return h("button", { class: "pb-palette-eintrag", id: "suchergebnis-" + i, type: "button", role: "option", tabindex: "-1", "data-suchziel": e.id, onMousedown: function (ev) { ev.preventDefault(); }, onClick: function () { schliessen(false); e.go(); } }, icon(e.icon), h("span", null, e.text)); }) : h("p", { class: "pb-palette-gruppe-leer" }, t("ui081.keineEintraege")));
      }) : [h("p", { class: "pb-palette-gruppe-leer pb-palette-leer", role: "status", "data-k": "palette-leer" }, t("r.nichts", { q: p.q.trim() }))]);
    }
    auswaehlen(p, false);
  }
  function bauen(p) {
    p.liste = h("div", { class: "pb-palette-liste", id: "globale-suchergebnisse", role: "listbox", "aria-label": t("r.suchen") });
    p.feld = h("input", { "data-k": "palette", placeholder: t("r.suchFeld"), "aria-label": t("r.suchen"), role: "combobox", "aria-expanded": "true", "aria-autocomplete": "list", "aria-controls": "globale-suchergebnisse", autocomplete: "off", spellcheck: "false",
      onInput: function (e) { p.q = e.target.value; p.i = 0; p.liste.scrollTop = 0; aktualisieren(p); },
      onKeydown: function (e) {
        if (e.isComposing) return;
        if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); p.i += e.key === "ArrowDown" ? 1 : -1; auswaehlen(p, true); }
        else if (e.key === "Enter" && p.eintraege[p.i]) { e.preventDefault(); var ziel = p.eintraege[p.i]; schliessen(false); ziel.go(); }
      } });
    p.knoten = h("div", { class: "pb-palette-schleier", onClick: function () { schliessen(true); } },
      h("div", { class: "pb-palette", role: "dialog", "aria-modal": "true", "aria-label": t("r.suchen"), onClick: P.stopp, onKeydown: function (e) {
        if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); schliessen(true); }
        if (e.key === "Tab") { var k = e.currentTarget.querySelector('[data-k="palette-schliessen"]'); if (e.shiftKey && document.activeElement === p.feld) { e.preventDefault(); k.focus(); } else if (!e.shiftKey && document.activeElement === k) { e.preventDefault(); p.feld.focus(); } }
      } },
      h("div", { class: "pb-palette-eingabe" }, icon("magnifying-glass"), p.feld, h("kbd", null, kuerzel()), B.iknopf({ icon: "x", titel: t("b.schliessen"), k: "palette-schliessen", onClick: function () { schliessen(true); } })),
      p.liste,
      h("div", { class: "pb-palette-fuss" }, h("span", null, t("r.waehlen")), h("span", null, t("r.oeffnen")), h("span", null, "Esc · ", t("b.schliessen")))));
    fenster = p.knoten; document.body.appendChild(fenster);
    P.danach(function () { if (P.zustand.palette === p) p.feld.focus({ preventScroll: true }); });
  }
  function zeichnen(z) {
    bereichMerken();
    if (!z.palette) { if (fenster) fenster.remove(); fenster = null; return; }
    var p = z.palette;
    if (!p.knoten) bauen(p);
    aktualisieren(p);
  }
  P.beiWegwechsel(function () { if (P.zustand.palette) schliessen(false); });
  P.suche = { oeffnen: oeffnen, schliessen: schliessen, zeichnen: zeichnen, kuerzel: kuerzel };
})();
