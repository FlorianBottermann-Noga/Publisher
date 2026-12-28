/* Publisher · Skript der Website (Grundlage, ab 0.1.7).
 *
 * Reine Verbesserung: Ohne dieses Skript funktioniert die Website vollständig. Seiten binden es
 * nur ein, wo sie es brauchen (Einbettungen und die Suchseite), mit `defer`; in der statischen
 * Website unter `theme/basis-<sha256>.js` (ab 1.0.0). Die Richtlinie der Seiten erlaubt
 * `script-src 'self'` und `connect-src 'self'`, sonst nichts. Keine Inline-Skripte, kein `eval`,
 * keine Inline-Handler, keine Daten von Dritten. Kein Theme bringt ein eigenes Skript mit (vier
 * kuratierte Themes, docs/VEREINFACHUNG.md Etappe 3); Großansicht und Menüknopf entfielen mit
 * Atelier und Panorama.
 *
 * Module: Jede Verbesserung ist ein Modul, das startet, sobald das Dokument bereit ist (jedes für
 * sich: Scheitert eines, laufen die anderen).
 *
 * Mitgeliefert: das Modul „einbettung“ (Zwei-Klick-Lösung). Die Vorschau ist ein Link auf
 * dieselbe Seite mit geladenem Rahmen (statisch `<seite>/einbettung/<block>/`, im Router
 * `?einbettung=<Block>`). Mit Skript holt ein Klick (oder Enter und Leertaste) diese Seite, nimmt
 * daraus den Rahmen und setzt ihn an die Stelle der Vorschau; der Fokus geht in den Rahmen, eine
 * aria-live-Region sagt an, was passiert. Klappt das nicht, folgt der Browser dem Link wie ohne
 * Skript. In entschlüsselten Inhalten (ab 1.0.0) liegt der Rahmen schon in der Figur, in
 * `<template class="einbettung-vorlage">` (dort lädt er nicht), und wird ohne Abruf eingesetzt.
 *
 * Inhalte, die erst später erscheinen (entschlüsselte Beiträge und Seiten, ab 1.0.0): Wer sie
 * einsetzt, löst am eingesetzten Element das Ereignis `publisher:inhalt` aus (mit `bubbles`).
 * Die Module für Inhalte („einbettung“) laufen dann noch einmal, nur für dieses Element. */
(function () {
  "use strict";
  var P = window.Publisher = window.Publisher || {};
  var module = [];
  var bereit = false;

  var h = {
    alle: function (sel, wurzel) { return Array.prototype.slice.call((wurzel || document).querySelectorAll(sel)); },
    ansage: function (el, text) {
      if (!el) return;
      // Erst leeren, dann setzen: So sagen Screenreader auch denselben Text noch einmal an.
      el.textContent = "";
      window.setTimeout(function () { el.textContent = text; }, 30);
    },
    taste: function (e) { return e.key; }
  };

  function starten(m) {
    if (m.gestartet) return;
    m.gestartet = true;
    try { m.start(h); } catch (e) { if (window.console) window.console.error("Publisher: Modul „" + m.name + "“", e); }
  }
  /* `inhalt`: Das Modul läuft für später eingesetzte Inhalte noch einmal. */
  function anmelden(name, start, inhalt) { module.push({ name: name, start: start, inhalt: !!inhalt }); }
  function alleStarten() {
    if (bereit) return;
    bereit = true;
    module.forEach(starten);
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", alleStarten);
  else window.setTimeout(alleStarten, 0);

  /* Später eingesetzte Inhalte: die Module für Inhalte noch einmal, nur unter dem Element. Vor
     dem Start ist nichts zu tun, der Start sieht das Element ohnehin. */
  document.addEventListener("publisher:inhalt", function (e) {
    var wurzel = e.target;
    if (!bereit || !wurzel || wurzel.nodeType !== 1) return;
    var hw = Object.create(h);
    hw.alle = function (sel, w) { return h.alle(sel, w || wurzel); };
    module.forEach(function (m) {
      if (!m.inhalt || !m.gestartet) return;
      try { m.start(hw); } catch (x) { if (window.console) window.console.error("Publisher: Modul „" + m.name + "“", x); }
    });
  });

  // ------------------------------------------------------------ Zwei-Klick-Einbettung
  /* Nur diese Attribute gehen vom geholten Rahmen in die Seite (alles andere bleibt weg). */
  var RAHMEN_ATTRIBUTE = ["src", "title", "sandbox", "allow", "referrerpolicy", "height", "allowfullscreen"];

  anmelden("einbettung", function (h) {
    h.alle("figure.einbettung[data-einbettung]").forEach(function (figur) {
      var link = figur.querySelector("a.einbettung-laden");
      var vorschau = figur.querySelector(".einbettung-vorschau");
      var status = figur.querySelector(".einbettung-status");
      if (!link || !vorschau) return;
      var laeuft = false;
      // Mit Skript ist der Link ein Knopf (Enter und Leertaste); ohne bleibt er ein Link.
      link.setAttribute("role", "button");

      function rueckfall() { window.location.href = link.href; }

      /* Setzt einen Rahmen nach dem Vorbild `alt` (aus der geholten Seite oder der Vorlage) an die
         Stelle der Vorschau; nur mit https-Adresse und nur die bekannten Attribute. */
      function einsetzen(alt) {
        var src = alt && alt.getAttribute("src");
        if (!src || src.indexOf("https://") !== 0) throw new Error("Kein Rahmen");
        var rahmen = document.createElement("iframe");
        RAHMEN_ATTRIBUTE.forEach(function (n) { if (alt.hasAttribute(n)) rahmen.setAttribute(n, alt.getAttribute(n)); });
        var huelle = document.createElement("div");
        huelle.className = alt.parentNode && alt.parentNode.className ? alt.parentNode.className : "einbettung-rahmen";
        huelle.appendChild(rahmen);
        vorschau.parentNode.replaceChild(huelle, vorschau);
        figur.setAttribute("data-geladen", "1");
        figur.removeAttribute("aria-busy");
        h.ansage(status, figur.getAttribute("data-fertig") || "");
        rahmen.focus();
      }

      function laden() {
        if (laeuft) return;
        laeuft = true;
        figur.setAttribute("aria-busy", "true");
        h.ansage(status, figur.getAttribute("data-laedt") || "");
        var vorlage = figur.querySelector("template.einbettung-vorlage");
        if (vorlage && vorlage.content) {
          try { einsetzen(vorlage.content.querySelector(".einbettung-rahmen iframe")); } catch (x) { rueckfall(); }
          return;
        }
        window.fetch(link.href, { credentials: "same-origin", headers: { Accept: "text/html" } }).then(function (r) {
          if (!r.ok) throw new Error("HTTP " + r.status);
          return r.text();
        }).then(function (text) {
          var dok = new DOMParser().parseFromString(text, "text/html");
          var quelle = dok.getElementById(figur.id);
          einsetzen(quelle && quelle.querySelector(".einbettung-rahmen iframe"));
        }).catch(rueckfall);
      }

      link.addEventListener("click", function (e) {
        if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
        e.preventDefault();
        laden();
      });
      link.addEventListener("keydown", function (e) {
        if (h.taste(e) === " ") { e.preventDefault(); laden(); }
      });
    });
  }, true);
})();
