/* Publisher: die Suche der statischen Website (E19, ab 1.0.0; src/website/darstellung/suche.rs,
 * docs/UMBAU.md 12.2).
 *
 * Die Seite trägt `<section class="suche" data-index data-leer data-treffer1 data-treffer
 * data-mehr data-fehler>` mit dem Formular (`?q=`), einer Statuszeile, der leeren Trefferliste und
 * einer Vorlage für das Zeichen „geschützt“. Das Skript lädt den Index (`suche.json`, nur von
 * dieser Website) beim ersten Suchen und sucht ohne Unterschied von Groß- und Kleinschreibung und
 * ohne Akzente: Jedes Wort muss im Titel, im Anriss oder in einer Kategorie vorkommen. Texte mit allen Wörtern im Titel stehen vorn, dann die mit einigen, sonst gilt die
 * Reihenfolge des Index (die neuesten zuerst). Höchstens 50 Treffer.
 *
 * Alles entsteht mit DOM-Methoden und textContent, nie über innerHTML. Eine Adresse aus dem Index
 * gilt nur, wenn sie mit genau einem `/` beginnt. Die Suche bleibt in der Adresse der Seite
 * (history.replaceState), damit Neuladen und Zurück sie behalten. Ohne fetch tut das Skript
 * nichts; dann schickt das Formular die Seite mit `?q=` neu, und sie bleibt leer. */
(function () {
  "use strict";
  var abschnitt = document.querySelector("section.suche[data-index]");
  if (!abschnitt || !window.fetch || !window.JSON) return;
  var form = abschnitt.querySelector("form.suche-form");
  var feld = form && form.querySelector("input[name=q]");
  var status = abschnitt.querySelector(".suche-status");
  var liste = abschnitt.querySelector(".suche-treffer");
  var vorlage = abschnitt.querySelector("template.suche-vorlage");
  var quelle = abschnitt.getAttribute("data-index") || "";
  if (!form || !feld || !status || !liste || !lokal(quelle)) return;

  var HOECHSTENS = 50, LAENGE = 100, WARTEN = 250;
  var eintraege = null, laden = null, uhr = 0, folge = 0;

  /* Eine Adresse dieser Website: genau ein `/` am Anfang, kein `\`, kein Leerraum. */
  function lokal(a) { return typeof a === "string" && /^\/(?![\/\\])[^\s\\]*$/.test(a); }
  function text(v) { return typeof v === "string" ? v : ""; }
  function liste_(v) { return Array.isArray(v) ? v.filter(function (x) { return typeof x === "string"; }) : []; }

  /* Klein, ohne Akzente, ß als ss. */
  function normal(s) {
    s = String(s || "").toLowerCase();
    if (s.normalize) s = s.normalize("NFD").replace(/[̀-ͯ]/g, "");
    return s.replace(/ß/g, "ss");
  }
  function woerter(q) { return normal(q).split(/[\s.,;:!?„“”«»"'()\[\]{}\/\\|+*-]+/).filter(Boolean).slice(0, 10); }

  function melden(t) {
    status.textContent = "";
    // Kurz leer, dann neu: So lesen Bildschirmleser auch dieselbe Meldung noch einmal vor.
    window.setTimeout(function () { status.textContent = t || ""; }, 30);
  }
  function wort(name, n, m) {
    return (abschnitt.getAttribute("data-" + name) || "").replace("{n}", String(n)).replace("{m}", String(m));
  }

  /* Der Index, einmal geladen und vorbereitet. */
  function index() {
    if (eintraege) return Promise.resolve(eintraege);
    if (laden) return laden;
    laden = window.fetch(quelle, { credentials: "same-origin", headers: { Accept: "application/json" } })
      .then(function (r) { if (!r.ok) throw new Error("Index " + r.status); return r.json(); })
      .then(function (d) {
        if (!d || d.format !== 1 || !Array.isArray(d.texte)) throw new Error("Index unlesbar");
        eintraege = d.texte.filter(function (t) { return t && lokal(t.adresse) && text(t.titel); }).map(function (t, i) {
          return {
            t: t, nr: i, titel: normal(t.titel),
            alles: normal([t.titel, text(t.anriss), liste_(t.kategorien).join(" ")].join("\n"))
          };
        });
        return eintraege;
      });
    laden.catch(function () { laden = null; });
    return laden;
  }

  function treffer(alle, q) {
    var w = woerter(q);
    if (!w.length) return [];
    var aus = [];
    alle.forEach(function (e) {
      for (var i = 0; i < w.length; i++) if (e.alles.indexOf(w[i]) < 0) return;
      var imTitel = 0;
      w.forEach(function (x) { if (e.titel.indexOf(x) >= 0) imTitel++; });
      aus.push({ e: e, rang: imTitel === w.length ? 2 : imTitel ? 1 : 0 });
    });
    aus.sort(function (a, b) { return b.rang - a.rang || a.e.nr - b.e.nr; });
    return aus.map(function (x) { return x.e.t; });
  }

  function el(name, klasse, inhalt) {
    var e = document.createElement(name);
    if (klasse) e.className = klasse;
    if (inhalt) e.textContent = inhalt;
    return e;
  }
  /* Absätze wie auf dem Server: Leerzeilen trennen, einfache Umbrüche bleiben. */
  function absaetze(wurzel, s, lang) {
    s.replace(/\r\n/g, "\n").split("\n\n").forEach(function (a) {
      a = a.trim();
      if (!a) return;
      var p = el("p", "anriss");
      if (lang) p.setAttribute("lang", lang);
      a.split("\n").forEach(function (z, i) {
        if (i) p.appendChild(document.createElement("br"));
        p.appendChild(document.createTextNode(z));
      });
      wurzel.appendChild(p);
    });
  }
  function eintrag(t) {
    var art = el("article", "teaser teaser-zeile");
    var innen = el("div", "teaser-text");
    var sp = t.sprache && typeof t.sprache === "object" && /^[a-z]{2}$/.test(t.sprache.kennung) ? t.sprache : null;
    var kicker = el("p", "kicker");
    var kat = liste_(t.kategorien);
    if (kat.length) kicker.appendChild(document.createTextNode(kat[0] + " · "));
    var zeit = el("time", "", text(t.datumText));
    if (text(t.datum)) zeit.setAttribute("datetime", t.datum);
    kicker.appendChild(zeit);
    var marken = el("span", "kicker-marken");
    if (sp) {
      var k = el("span", "sprachkuerzel");
      k.setAttribute("lang", sp.kennung);
      var kurz = el("span", "", text(sp.kurz));
      kurz.setAttribute("aria-hidden", "true");
      k.appendChild(kurz);
      k.appendChild(el("span", "unsichtbar", text(sp.name)));
      marken.appendChild(k);
    }
    if (t.geschuetzt === true && vorlage && vorlage.content) marken.appendChild(document.importNode(vorlage.content, true));
    if (marken.firstChild) {
      kicker.appendChild(document.createTextNode(" "));
      kicker.appendChild(marken);
    }
    innen.appendChild(kicker);
    var h = el("h2", "teaser-titel");
    if (sp) h.setAttribute("lang", sp.kennung);
    var a = el("a", "", t.titel);
    a.setAttribute("href", t.adresse);
    h.appendChild(a);
    innen.appendChild(h);
    if (text(t.anriss)) absaetze(innen, t.anriss, sp ? sp.kennung : "");
    art.appendChild(innen);
    return art;
  }

  function leeren() { while (liste.firstChild) liste.removeChild(liste.firstChild); }

  function suchen(q) {
    var nr = ++folge;
    q = q.trim().slice(0, LAENGE);
    if (!woerter(q).length) { leeren(); melden(""); return; }
    index().then(function (alle) {
      if (nr !== folge) return;
      var t = treffer(alle, q);
      leeren();
      t.slice(0, HOECHSTENS).forEach(function (x) { liste.appendChild(eintrag(x)); });
      melden(!t.length ? wort("leer") : t.length === 1 ? wort("treffer1") : t.length > HOECHSTENS ? wort("mehr", HOECHSTENS, t.length) : wort("treffer", t.length));
    }, function () {
      if (nr !== folge) return;
      leeren();
      melden(wort("fehler"));
    });
  }

  function merken(q) {
    if (!window.history || !window.history.replaceState) return;
    q = q.trim().slice(0, LAENGE);
    window.history.replaceState(null, "", window.location.pathname + (q ? "?q=" + encodeURIComponent(q) : ""));
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    window.clearTimeout(uhr);
    merken(feld.value);
    suchen(feld.value);
  });
  feld.addEventListener("input", function () {
    window.clearTimeout(uhr);
    uhr = window.setTimeout(function () { merken(feld.value); suchen(feld.value); }, WARTEN);
  });

  var anfang = "";
  if (window.URLSearchParams) anfang = new window.URLSearchParams(window.location.search).get("q") || "";
  anfang = anfang.slice(0, LAENGE);
  // Auch vom Formular ohne Skript („kuhle+hofe“) bleibt dieselbe Schreibweise: Eine Suche hat eine Adresse.
  if (anfang) { feld.value = anfang; merken(anfang); suchen(anfang); }
})();
