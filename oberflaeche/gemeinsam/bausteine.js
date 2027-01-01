/* Publisher: gemeinsame Bausteine. Jede Seite baut aus diesen Teilen,
 * damit Werkzeugleisten, Karten, Zähler, Menüs und Dialoge überall gleich
 * aussehen und sich gleich verhalten (strenger Standard aus dem Design).
 *
 * Muster ab 0.25.0 (docs/ENTWURF-0.25.0.md E4; die Seitenpakete bauen darauf):
 *
 *   B.seite(o) · Seitenkopf: links Symbol und Titel (mit Anzahl), daneben Reiter oder Filter (und Werkzeuge
 *     wie die Suche); rechts in dieser Reihenfolge Umschalter (Liste/Kacheln), Filter, Sekundäraktionen,
 *     das Menü „⋯“ und genau eine Primäraktion ganz außen. Nie Aktionen in der Mitte (publisher.css: nur
 *     das erste Element der rechten Gruppe trägt den automatischen Rand); der Kopf bricht nicht um: Reicht
 *     die Breite nicht, wandern die Sekundäraktionen in das Menü „⋯“ („Weitere Aktionen“) links neben der
 *     Primäraktion. Kennungen: Kopf data-k="kopf",
 *     Hülle der Primäraktion "kopf-primaer", Hülle des Menüs "kopf-mehr", Reiter "reiter-<id>"; die
 *     Knöpfe selbst behalten ihre eigene Kennung.
 *       titel      Seiten im Navigationsregister haben ihren Titel von dort (P.nav.stand, das Ende des
 *                  Wegs); `titel` gilt nur außerhalb des Registers, als Knoten (etwa ein bearbeitbarer
 *                  Titel) oder solange das Register den Namen nicht kennt (ein Text, der geladen
 *                  wird). `titelFest: true` erzwingt den eigenen Text.
 *       anzahl     Zahl hinter dem Titel: „Alle Texte (3)“; nennt eine Seite im Register die Zahl noch
 *                  im eigenen Titel („Texte (3)“), übernimmt der Kopf sie von dort
 *       icon       ohne Angabe das Symbol des Orts im Register
 *       reiter     [{id, text, ziel | href | onClick, an, k, zahl} | Knoten] Reiter oder Filter-Chips neben dem Titel;
 *                  ohne Angabe die Reiter des Orts aus dem Register (Unteransichten, Seiten einer
 *                  Einstellungsgruppe); false: keine
 *       umschalter Knoten (B.umschalter, Liste/Kacheln), rechts zuerst
 *       filter     Knoten (etwa ein Menü „Filter“), rechts nach dem Umschalter
 *       aktionen   Sekundäraktionen [{icon, text, onClick | ziel | href, k} | Knoten]
 *       primaer    die eine Primäraktion {icon, text, onClick | ziel | href, k} oder Knoten
 *       titelOben  true: Auf dem Handy steht der Titel nur in der Kopfzeile des Rahmens, samt der Zahl
 *                  (dort stand er schon; bis 1.0.0 doppelt). Die h1 bleibt für Vorlesende, optisch verborgen;
 *                  ein Kopf ohne weiteren Inhalt nimmt dann keinen Platz ein (data-titel-oben="1")
 *       werkzeugeUnten  true: Passt der Kopf nicht in eine Zeile, stehen Werkzeuge und Speicherstand in einer
 *                  zweiten (gemessen, data-werkzeuge-unten="1"; die Anordnung legt der Seitenstil fest)
 *     Alles Weitere (werkzeuge, ansicht, rechts, status, stand …) wie bisher, siehe unten.
 *
 *   B.zeilenMenue({id, eintraege: [{icon, text, onClick, gefahr, k}], name?, k?}) · das Menü „⋯“ einer
 *     Listenzeile („Weitere Aktionen“). Die ganze Zeile ist der Link zum Objekt, der Titel in
 *     Textfarbe; Aktionen stehen nur hier, Löschen ebenso (die Rückfrage stellt die Seite, B.dialog).
 *
 *   B.leer({icon, titel, text, primaer, sekundaer, k}) · Leerzustand: Symbol im Kreis, Titel, ein Satz,
 *     höchstens eine Primär- und eine Sekundäraktion ({text, icon, onClick | ziel | href, k}).
 *     Kennung Vorgabe "leer". (Die älteren Formen B.leer(text), {plus}, {aktion} gelten weiter.)
 *
 *   B.skelett({zeilen, k, art}) · Platzhalter beim Laden: Das Seitengerüst steht sofort, die Daten
 *     kommen als Skelett-Zeilen, sichtbar erst nach 300 ms (schnelle Seiten flackern nicht). `art`:
 *     "liste" (Vorgabe) oder "kacheln". Kennung Vorgabe "skelett".
 *   B.jeNach(e, bereich, bau, {skelett: n}) · wie bisher, beim Laden aber n Skelett-Zeilen statt „Lädt …“.
 */
window.B = (function () {
  "use strict";
  var h = P.h, icon = P.icon;

  /** Zähler: nur eine Zahl, einheitliche Farbe. */
  function zaehler(n, tip, attr) {
    if (!n) return null;
    return h("span", Object.assign({ class: "pb-zaehler", title: tip || null, "aria-label": tip || null }, attr || {}), String(n));
  }

  /** Knopf einer Werkzeugleiste (Symbol + Text). */
  function knopf(o) {
    var n = h("button", {
      class: "btn btn-ghost pb-knopf" + (o.klasse ? " " + o.klasse : ""), type: "button",
      onClick: o.onClick, title: o.titel || null, "aria-label": o.aria || null,
      "aria-pressed": o.gedrueckt == null ? null : String(!!o.gedrueckt),
      "aria-expanded": o.offen == null ? null : String(!!o.offen),
      "aria-haspopup": o.menue ? "menu" : null,
      disabled: o.aus || null, "data-gefahr": o.gefahr ? "1" : null, style: o.stil || null, "data-k": o.k || null,
      // Ab 0.8.3 ausdrücklich statt nach dem Text: Art in Dialogen (erfolg | warnung), schließt nur.
      "data-art": o.art || null, "data-schliesst": o.schliesst ? "1" : null
    }, o.icon ? icon(o.icon) : null, o.text, o.mini != null ? h("span", { class: "pb-mini", "data-null": o.mini ? null : "1" }, String(o.mini)) : null, o.caret ? icon("caret-down", "font-size:12px;opacity:.7") : null);
    n._pbAktion=o.onClick; return n;
  }
  /** Nur ein Symbol (32 × 32). */
  function iknopf(o) {
    return h("button", {
      class: "btn btn-ghost btn-icon pb-iknopf", type: "button", onClick: o.onClick, title: o.titel, "aria-label": o.titel,
      "aria-pressed": o.gedrueckt == null ? null : String(!!o.gedrueckt), "aria-expanded": o.offen == null ? null : String(!!o.offen),
      "aria-haspopup": o.menue ? "menu" : null, disabled: o.aus || null, "data-gefahr": o.gefahr ? "1" : null, style: o.stil || null, "data-k": o.k || null
    }, icon(o.icon, o.farbe ? "color:" + o.farbe : null));
  }
  function trenner() { return h("span", { class: "pb-trenner", "aria-hidden": "true" }); }

  // ------------------------------------------------------------ Seite
  /* Layout jeder Seite (API: docs/OBERFLAECHE.md › Layout). Von oben: Seitenkopf (Titel, Kontext,
   * Aktionen, eine Hauptaktion, Speicherstand), Werkzeugleiste (nur mit Werkzeugen, Ansicht oder Kontextspalte), Inhalt und Kontextspalte,
   * Statusleiste (ohne Inhalt keine).
   *
   * o = {
   *   titel,                          Text (oder Knoten) des Seitentitels (h1)
   *   kontext: [Knoten …],            Steuerungen neben dem Titel (Sprachwahl, „+ Fassung“)
   *   aktionen: [{icon, text, onClick | ziel: [Weg …] | href, k, titel, aus, gedrueckt,
   *               umrandet, gefahr, extern} | Knoten],   ruhige Textknöpfe; schmal im Menü „…“
   *   primaer: {text, icon, zaehler, onClick | ziel | href, k, titel, aus},   höchstens eine Hauptaktion
   *   stand: {text, icon, fehler, titel, k} | Text | Knoten | null,           Speicherstand
   *   werkzeuge: [Gruppe …], ansicht: [Gruppe …]   Gruppe = Knoten oder [Knoten …]; links bzw. rechts
   *   vollbild: {an, onClick, k},     Knopf ganz rechts in der Werkzeugleiste
   *   rechts: {titel, inhalt, offen, umschalter: {text, icon} , breit, k},   Kontextspalte
   *         | {leiste: true, name, kopf(form), inhalt, fuss(form), offen, k}    rechte Seitenleiste
   *                                   (Spiegelbild der linken, B.rechteLeiste; form: "offen", "schiene", "handy")
   *   status: {links: [Text | Knoten …], rechts: [Text | Knoten …]},         Statusleiste
   *   inhalt, randlos (ohne Innenabstand), scroll (Schlüssel für Bildlauf und Gemerktes),
   *   ohneKopf (kein Seitenkopf, der Titel nur für Vorlesende; die Kopfzeile des Rahmens nennt ihn),
   *   kopfRechts (Aktionen und Hauptaktion rechtsbündig), primaerVorn (Hauptaktion vor den Aktionen),
   *   werkzeugName, attr, inhaltAttr
   * } */
  var MQ_HANDY = window.matchMedia("(max-width: 599px)"), MQ_TABLET = window.matchMedia("(max-width: 1023px)"), MQ_BREIT = window.matchMedia("(min-width: 1280px)");
  /** Breite des Fensters wie im Rahmen: "handy" (unter 600 px), "tablet" (bis 1023 px), "desktop". */
  function breite() { return MQ_HANDY.matches ? "handy" : MQ_TABLET.matches ? "tablet" : "desktop"; }
  function merk(k, v) { try { if (v == null) localStorage.removeItem(k); else localStorage.setItem(k, v); } catch (e) {} }
  function merkLesen(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }

  /** Ein Knopf aus einer Beschreibung (Aktion, Hauptaktion, Werkzeug). Ziele werden echte Links. */
  function aktionKnopf(a, klasse) {
    if (!a) return null;
    if (a instanceof Node) return a;
    var href = a.href || (a.ziel ? P.adresse.apply(null, a.ziel) : null);
    var attr = {
      class: "btn " + klasse + (a.umrandet ? " pb-umrandet" : "") + (a.hinzu ? " pb-umrandet pb-hinzu" : "") + (a.klasse ? " " + a.klasse : ""), "data-k": a.k || null,
      title: a.titel || (a.nurSymbol ? a.text : null), "aria-label": a.nurSymbol ? a.text : a.aria || null, "data-gefahr": a.gefahr ? "1" : null,
      "aria-pressed": a.gedrueckt == null ? null : String(!!a.gedrueckt), "aria-expanded": a.offen == null ? null : String(!!a.offen)
    };
    var teile = [a.icon ? icon(a.icon) : null, a.nurSymbol ? null : h("span", null, a.text),
      a.zaehler ? [h("span", { class: "pb-knopf-punkt", "aria-hidden": "true" }, "·"), h("span", { class: "pb-knopf-zahl" }, String(a.zaehler))] : null,
      a.extern && !a.icon ? icon("arrow-up-right", null, { class: "pb-knopf-extern" }) : null];
    if (href && !a.aus) return h("a", Object.assign(attr, { href: href, target: a.extern ? "_blank" : null, rel: a.extern ? "noopener" : null, onClick: a.onClick || null }), teile);
    return h("button", Object.assign(attr, { type: "button", disabled: a.aus || null, onClick: a.onClick || null }), teile);
  }
  function sichtbareAktionen(l) {
    return [].concat(l || []).filter(function (a) { return a; });
  }
  function standKnoten(s, schl) {
    if (s == null || s === false) return null;
    if (s instanceof Node || Array.isArray(s)) return h("span", { class: "pb-stand", "data-k": schl + "-stand" }, s);
    if (typeof s === "string") s = { text: s };
    return h("span", { class: "pb-stand", role: "status", "data-fehler": s.fehler ? "1" : null, title: s.titel || null, "data-k": s.k || schl + "-stand" },
      icon(s.icon || (s.fehler ? "warning-circle" : "check")), h("span", null, s.text));
  }
  function textVon(x) { return x == null ? "" : x instanceof Node ? x.textContent : Array.isArray(x) ? x.map(textVon).join(" ") : typeof x === "object" ? x.text || "" : String(x); }

  /* Stufen des einzeiligen Seitenkopfs (ab 0.8.2 nur noch der Editor eines Texts, `kopfEinzeilig`;
   * alle anderen Seiten nutzen die Funktionsleiste), wenn die Breite nicht reicht (gemessen nach
   * dem Zeichnen):
   *   0  alles in einer Zeile, der Speicherstand rechts außen
   *   1  der Speicherstand rückt über die Zeile nach rechts oben
   *   2  die Aktionen wandern in das Menü „…“
   *   3  der Kontext (Sprache) steht in einer eigenen Zeile unter dem Titel
   * Der Titel bleibt einzeilig und gibt Breite ab, bis er die Mindestbreite erreicht. Auf dem Handy
   * gilt fest: Titel, Hauptaktion und „…“; Kontext als eigene Zeile; Aktionen, Speicherstand und
   * Statusleiste im Menü „…“. */
  var kopfStufen = {}, kopfUnten = {}, kopfReiterZeile = {};
  function stufeSchluessel(schl) { return schl + "@" + window.innerWidth + (P.zustand.leisteZu ? "z" : "") + (P.zustand.fokus ? "f" : ""); }
  function kopfMessen(kopf) {
    if (!kopf || !kopf.isConnected || kopf.getAttribute("data-handy")) return;
    var titel = kopf.querySelector(".pb-seitentitel");
    if (!titel) return;
    // Ab 0.25.0 (E4) auch der kompakte Kopf: Brechen die Aktionen in sich um (oder rückt die Hauptaktion
    // von den übrigen weg), stehen die Sekundäraktionen im Menü „⋯“ (Stufe 2). Dass die Aktionen als
    // Ganzes unter den Werkzeugen stehen, ist kein Umbruch.
    if (!kopf.getAttribute("data-einzeilig")) {
      kopf.setAttribute("data-stufe", "0");
      // Ab 0.25.1: Reiter werden nie abgeschnitten. Passen sie nicht neben Titel und rechte Gruppe, stehen sie
      // in einer eigenen Zeile darunter und brechen dort um (publisher.css, data-reiter-zeile). Gemessen wie der
      // Titel auf dem Handy, weil die Breite der Beschriftungen von der Schrift des Systems abhängt.
      var reiter = kopf.querySelector(":scope > .pb-reiter");
      if (reiter) {
        kopf.removeAttribute("data-reiter-zeile");
        var zeile = reiter.scrollWidth > reiter.clientWidth + 1;
        if (zeile) kopf.setAttribute("data-reiter-zeile", "1");
        kopfReiterZeile[kopf.getAttribute("data-schluessel")] = zeile;
      }
      // Option `werkzeugeUnten` (Seiteneditor der Website): Passt der Kopf nicht in eine Zeile, stehen Werkzeuge und
      // Speicherstand in der zweiten (Seitenstil), Titel und Aktionen bleiben oben. Gemessen statt an einer festen
      // Breite, weil die Breite der Beschriftungen von der Schrift des Systems abhängt (system-ui).
      if (kopf.hasAttribute("data-werkzeuge-unten")) {
        kopf.setAttribute("data-werkzeuge-unten", "0");
        var tu = titel.getBoundingClientRect().bottom, unten = false;
        [].forEach.call(kopf.children, function (x) {
          var r = x.getBoundingClientRect();
          if (r.width && !x.classList.contains("pb-stand") && r.top >= tu - 2) unten = true;
        });
        kopf.setAttribute("data-werkzeuge-unten", unten ? "1" : "0");
        kopfUnten[kopf.getAttribute("data-schluessel")] = unten;
      }
      var mehr = kopf.querySelector(":scope > .pb-seite-mehr"), akt = kopf.querySelector(":scope > .pb-seitenaktionen"), prim = kopf.querySelector(":scope > .pb-primaer");
      var oben = function (x) { var r = x && x.getBoundingClientRect(); return r && r.width ? r.top : null; };
      var tops = akt ? [].map.call(akt.children, oben).filter(function (x) { return x != null; }) : [];
      var innen = tops.length > 1 && Math.max.apply(null, tops) - Math.min.apply(null, tops) > 4;
      var getrennt = oben(akt) != null && oben(prim) != null && Math.abs(oben(akt) - oben(prim)) > 4;
      var bricht = !!mehr && (innen || getrennt);
      kopf.setAttribute("data-stufe", bricht ? "2" : "0");
      kopfStufen[kopf.getAttribute("data-schluessel")] = bricht ? 2 : 0;
      return;
    }
    function passt(s) {
      kopf.setAttribute("data-stufe", String(s));
      var t0 = titel.getBoundingClientRect();
      if (t0.width < Math.min(Number(kopf.getAttribute("data-titel-min")) || 160, kopf.clientWidth / 5)) return false;
      var l = kopf.querySelectorAll(":scope > .pb-seitenkontext, :scope > .pb-seitenaktionen, :scope > .pb-primaer, :scope > .pb-seite-mehr");
      for (var i = 0; i < l.length; i++) {
        var x = l[i];
        if (x.offsetParent === null) continue;
        if (s >= 3 && x.classList.contains("pb-seitenkontext")) continue;
        var r = x.getBoundingClientRect();
        if (r.width && r.top >= t0.bottom - 2) return false;
      }
      var st = kopf.querySelector(":scope > .pb-stand");
      if (s === 0 && st && st.getBoundingClientRect().top >= t0.bottom - 2) return false;
      return true;
    }
    var s = 0;
    while (s < 3 && !passt(s)) s++;
    kopfStufen[kopf.getAttribute("data-schluessel")] = s;
  }
  /* Bei niedrigen Fenstern und auf dem Handy klebt die Funktionsleiste so weit oben, dass nur die
   * Zeile der Werkzeuge sichtbar bleibt (wie bis 0.8.1 die eigene Werkzeugleiste): ihr Abstand zur
   * Oberkante des Kopfs wird als --pb-kopf-werkzeuge gemessen (publisher.css). Es klebt höchstens
   * ein Drittel der Fensterhöhe; ist der Kopf ab den Werkzeugen höher, klebt nichts (Stufe „aus“),
   * der Kopf rollt mit. Gemerkt je Kopf und Fenstergröße; ist „aus“ einmal gesetzt, prüft erst eine
   * neue Fenstergröße wieder. */
  var MQ_KLEBEN = window.matchMedia("(max-width: 599px), (max-height: 600px)"), kopfKleben = {};
  var KLEBE_STUFEN = [null, "aus"];
  function werkzeugAbstand(kopf) {
    var w = kopf && kopf.isConnected && kopf.querySelector(":scope > .pb-werkzeuge");
    if (!w) return;
    var sk = kopf.getAttribute("data-schluessel"), vp = window.innerWidth + "x" + window.innerHeight, alt = kopfKleben[sk];
    var schmal = MQ_KLEBEN.matches, grenze = window.innerHeight / 3;
    function probiere(stufe) {
      if (stufe) kopf.setAttribute("data-kleben", stufe); else kopf.removeAttribute("data-kleben");
      if (stufe === "aus") return true;
      var kr = kopf.getBoundingClientRect(), a = Math.max(0, Math.round(w.getBoundingClientRect().top - kr.top));
      if (kopf.style.getPropertyValue("--pb-kopf-werkzeuge") !== a + "px") kopf.style.setProperty("--pb-kopf-werkzeuge", a + "px");
      return !schmal || kr.height - a <= grenze;
    }
    var i = alt && alt.vp === vp ? Math.max(0, KLEBE_STUFEN.indexOf(alt.stufe)) : 0;
    while (i < KLEBE_STUFEN.length - 1 && !probiere(KLEBE_STUFEN[i])) i++;
    if (i === KLEBE_STUFEN.length - 1) probiere("aus");
    kopfKleben[sk] = { stufe: KLEBE_STUFEN[i], vp: vp };
  }
  function alleKoepfeMessen() { document.querySelectorAll(".pb-seitenkopf").forEach(function (k) { kopfMessen(k); werkzeugAbstand(k); }); }
  var messenPlan = 0;
  window.addEventListener("resize", function () { cancelAnimationFrame(messenPlan); messenPlan = requestAnimationFrame(alleKoepfeMessen); });
  [MQ_HANDY, MQ_TABLET, MQ_BREIT].forEach(function (m) { if (m.addEventListener) m.addEventListener("change", function () { P.planen(); }); });

  /** Titel, Symbol und Reiter des Orts aus dem Navigationsregister (nur im Backend, P.nav). */
  function ausRegister(o) {
    if (!P.nav) return { titel: o.titel, icon: o.icon, reiter: o.reiter || null, anzahl: o.anzahl != null ? P.zahl(o.anzahl) : null };
    var st = P.nav.stand(), imRegister = !!st.aktiv;
    var eigen = o.titel instanceof Node || o.titelFest || !imRegister || !st.titel;
    var titel = eigen ? o.titel : st.titel;
    // Die Zahl, die eine Seite noch in ihrem eigenen Titel nennt („Texte (3)“), bleibt beim Titel des Registers.
    var zahl = !eigen && o.anzahl == null && typeof o.titel === "string" ? /\s\(([\d.,\u00a0\u202f]+)\)$/.exec(o.titel) : null;
    var reiter = o.reiter === false ? null : o.reiter || (imRegister ? P.nav.reiter() : null);
    return { titel: titel, icon: o.icon || (st.aktiv ? P.nav.icon(st.aktiv) : null), reiter: reiter && reiter.length ? reiter : null,
      anzahl: o.anzahl != null ? P.zahl(o.anzahl) : zahl ? zahl[1] : null };
  }
  /** Reiter oder Filter neben dem Titel: Links mit aria-current, Knöpfe mit aria-pressed. */
  function reiterLeiste(l, name) {
    return h("nav", { class: "pb-reiter", "aria-label": name || P.t("b.reiter"), "data-k": "reiter", "data-scroll": "reiter" }, l.map(function (r) {
      // Ein fertiger Knoten steht, wie er ist (etwa ein Chip mit Menü: „Kategorie ▾“ unter Alle Texte).
      if (r instanceof Node) return r;
      var a = { class: "pb-reiter-eintrag", "data-k": r.k || (r.id ? "reiter-" + r.id : null) };
      var teile = [r.icon && r.mitIcon ? icon(r.icon) : null, h("span", null, r.text), r.zahl ? h("span", { class: "pb-zaehler" }, String(r.zahl)) : null];
      var href = r.href || (r.ziel ? P.adresse.apply(null, r.ziel) : null);
      if (href) return h("a", Object.assign(a, { href: href, "aria-current": r.an ? "page" : null, onClick: r.onClick || null }), teile);
      return h("button", Object.assign(a, { type: "button", "aria-pressed": String(!!r.an), onClick: r.onClick || null }), teile);
    }));
  }

  /** Handy, Option `titelOben`: Der Name der Seite steht schon in der Kopfzeile des Rahmens (rahmen.js,
   *  .pb-kopf-titel). Stimmt er mit dem Titel überein, zeigt ihn nur die Kopfzeile, samt der Zahl. */
  function titelNachOben(kopf, titel, anzahl) {
    var oben = document.querySelector(".pb-kopf-titel");
    if (!kopf || !oben || !titel || oben.textContent !== titel) return;
    kopf.setAttribute("data-titel-oben", "1");
    if (anzahl != null) oben.setAttribute("data-zahl", String(anzahl));
  }
  function seitenkopf(o, schl, statusTeile) {
    var handy = breite() === "handy";
    var reg = ausRegister(o);
    var aktionen = sichtbareAktionen(o.aktionen);
    var beschrieben = aktionen.filter(function (a) { return !(a instanceof Node); });
    var kontext = [].concat(o.kontext || []).filter(Boolean);
    var stand = standKnoten(o.stand, schl);
    var sk = stufeSchluessel(schl), stufe = kopfStufen[sk] != null ? kopfStufen[sk] : 0;
    // Das Menü „…“: die beschriebenen Aktionen, auf dem Handy dazu Speicherstand und Statusleiste.
    var menueId = "seite-mehr:" + schl;
    var info = handy && o.statusImMenue !== false ? [o.stand ? textVon(o.stand) : null].concat(statusTeile || []).filter(Boolean) : [];
    var mehr = beschrieben.length || info.length ? h("div", { class: "pb-seite-mehr", "data-k": "kopf-mehr" }, B.menue({
      id: menueId, breite: "min(280px, calc(100vw - 32px))",
      knopf: h("button", { class: "btn btn-ghost btn-icon pb-iknopf", type: "button", "data-k": schl + "-mehr", title: P.t("b.mehr"), "aria-label": P.t("b.mehr"),
        "aria-haspopup": "menu", "aria-expanded": String(istOffen(menueId)), onClick: umschalten(menueId) }, icon("dots-three")),
      inhalt: beschrieben.map(function (a) {
        return h("button", { class: "pb-menue-eintrag", role: "menuitem", type: "button", "data-gefahr": a.gefahr ? "1" : null, disabled: a.aus || null, "data-k": a.k ? a.k + "-menue" : null,
          onClick: function (ev) { P.stopp(ev); schliessen(); if (a.onClick) a.onClick(ev); else if (a.ziel) P.navigiere.apply(null, a.ziel); else if (a.href) window.open(a.href, a.extern ? "_blank" : "_self", "noopener"); } },
          a.icon ? icon(a.icon) : null, h("span", null, a.text));
      }).concat(info.length ? [beschrieben.length ? h("div", { class: "pb-menue-trenner", "aria-hidden": "true" }) : null,
        h("div", { class: "pb-menue-info", "data-k": schl + "-mehr-info" }, info.map(function (x) { return h("span", null, x); }))] : [])
    })) : null;
    var primaer = o.primaer ? h("div", { class: "pb-primaer", "data-align": "start", "data-k": "kopf-primaer" }, o.primaer instanceof Node ? o.primaer : aktionKnopf(Object.assign({}, o.primaer, { k: o.primaer.k || schl + "-primaer" }), "btn-primary")) : null;
    P.danach(function () {
      var k = document.querySelector(".pb-seitenkopf" + P.auswahl("data-schluessel", sk));
      if (!handy) kopfMessen(k);
      if (handy && o.titelOben) titelNachOben(k, typeof reg.titel === "string" ? reg.titel : null, reg.anzahl);
      if (o.kompakt) werkzeugAbstand(k);
    });
    var symbol = reg.icon || "squares-four";
    var titel = reg.titel, tip = o.titelTip || (typeof titel === "string" ? titel : null);
    var titelInhalt = reg.anzahl != null && !(titel instanceof Node) ? h("span", { class: "pb-seitentitel-text" }, titel, h("span", { class: "pb-seitentitel-zahl" }, " (" + reg.anzahl + ")")) : titel;
    // Rechts in fester Reihenfolge: Umschalter, Filter, Sekundäraktionen, Primäraktion (E4).
    var rechts = [o.umschalter, o.filter].filter(Boolean);
    var gruppe = rechts.length ? h("div", { class: "pb-kopf-rechts", "data-align": "start" }, rechts) : null;
    var sekundaer = aktionen.length ? h("div", { class: "pb-seitenaktionen", "data-align": "start" }, aktionen.map(function (a) { return a instanceof Node ? a : aktionKnopf(a, "btn-ghost pb-aktion"); })) : null;
    // Das erste Element der rechten Gruppe schiebt sie nach rechts (data-schiebt, publisher.css). Stehen die
    // Sekundäraktionen alle im Menü „⋯“ (Stufe 2, Handy), ist ihre Hülle leer: Dann schiebt „⋯“.
    var erstes = gruppe || (o.primaerVorn && primaer) || sekundaer || mehr || primaer;
    if (erstes) erstes.setAttribute("data-schiebt", "1");
    if (mehr && erstes === sekundaer && [].every.call(sekundaer.children, function (x) { return x.classList.contains("pb-aktion"); })) mehr.setAttribute("data-schiebt", "schmal");
    return h("header", { class: "pb-seitenkopf" + (o.kompakt ? " pb-funktionsleiste" : ""), "data-k": "kopf", "data-schluessel": sk, "data-kleben": o.kompakt && kopfKleben[sk] ? kopfKleben[sk].stufe : null, "data-stufe": handy ? null : String(stufe), "data-handy": handy ? "1" : null, "data-reiter-zeile": !handy && reg.reiter && kopfReiterZeile[sk] ? "1" : null, "data-werkzeuge-unten": o.werkzeugeUnten && !handy ? (kopfUnten[sk] ? "1" : "0") : null, "data-einzeilig": o.kopfEinzeilig ? "1" : null, "data-titel-min": o.kopfMinBreite || null, "data-rechts": o.kopfRechts !== false ? "1" : null, "data-reiter": reg.reiter ? "1" : null },
      h("h1", { class: "pb-seitentitel", lang: P.sprache(), title: tip }, o.kompakt ? (symbol instanceof Node ? symbol : icon(symbol)) : null,
        titelInhalt),
      reg.reiter ? reiterLeiste(reg.reiter, typeof titel === "string" ? titel : null) : null,
      kontext.length ? h("div", { class: "pb-seitenkontext", "data-align": "start" }, kontext) : null,
      kontext.length && (aktionen.length || o.primaer) ? h("span", { class: "pb-kopf-linie", "aria-hidden": "true" }) : null,
      gruppe,
      o.primaerVorn ? primaer : null,
      sekundaer,
      // E4: „⋯“ links neben der Primäraktion, die ganz außen steht.
      mehr,
      o.primaerVorn ? null : primaer,
      stand);
  }

  /** Gruppen der Werkzeugleiste, getrennt durch feine senkrechte Linien. */
  function gruppen(l) {
    var aus = [];
    [].concat(l || []).filter(function (g) { return g && (!Array.isArray(g) || g.filter(Boolean).length); }).forEach(function (g, i) {
      if (i) aus.push(h("span", { class: "pb-wz-linie", "aria-hidden": "true" }));
      aus.push(h("div", { class: "pb-wz-gruppe", "data-align": "start" }, g));
    });
    return aus;
  }
  function werkzeugleisteSeite(o, schl, ks) {
    var links = gruppen(o.werkzeuge), rechts = gruppen(o.ansicht);
    var extra = [];
    if (ks && !ks.leiste) extra.push(h("button", { class: "btn btn-ghost pb-werkzeug pb-kontext-knopf", type: "button", "data-k": ks.k + "-knopf", "aria-pressed": String(ks.offen), "aria-controls": ks.id,
      "aria-label": ks.name + (ks.zahl ? " · " + P.t("editor.neu", { n: ks.zahl }) : ""), title: P.t(ks.offen ? "b.kontextZu" : "b.kontextAuf", { x: ks.titel }), onClick: ks.umschalten },
      icon(ks.icon), ks.zahl ? h("span", { class: "pb-kontext-zaehler", role: "status", "aria-label": P.t("editor.neu", { n: ks.zahl }) }, String(ks.zahl)) : null, ks.text ? h("span", null, ks.text) : null));
    if (o.vollbild) extra.push(h("button", { class: "btn btn-ghost btn-icon pb-werkzeug", type: "button", "data-k": o.vollbild.k || schl + "-vollbild", "aria-pressed": String(!!o.vollbild.an),
      title: P.t(o.vollbild.an ? "b.vollbildAus" : "b.vollbild"), "aria-label": P.t(o.vollbild.an ? "b.vollbildAus" : "b.vollbild"), onClick: o.vollbild.onClick }, icon(o.vollbild.an ? "corners-in" : "corners-out")));
    if (!links.length && !rechts.length && !extra.length) return null;
    if (rechts.length && extra.length) rechts.push(h("span", { class: "pb-wz-linie", "aria-hidden": "true" }));
    return h("div", { class: "pb-werkzeuge", role: "group", "aria-label": o.werkzeugName || P.t("b.werkzeuge"), "data-scroll": schl + "-werkzeuge" },
      h("div", { class: "pb-werkzeuge-links", "data-align": "start" }, links),
      rechts.length || extra.length ? h("div", { class: "pb-werkzeuge-rechts", "data-align": "start" }, rechts, extra) : null);
  }

  /* Kontextspalte: Desktop eine Spalte rechts (300 px, gemerkt je Seite in publisher.kontext.<scroll>;
   * Vorgabe ab 1280 px offen, darunter zu, außer `offen` sagt es anders). Tablet eine Fläche von rechts
   * über dem Inhalt, Handy ein Blatt von unten; beide sind vorgegeben zu, gelten nur bis zum
   * Seitenwechsel und schließen mit Esc (der Fokus geht zurück zum Knopf). Gemerkt und vorgegeben wie
   * hier ist auch die rechte Seitenleiste (leisteRechts). */
  var kontextFlaeche = {};
  P.beiWegwechsel(function () { kontextFlaeche = {}; });
  function kontextOffen(schl, r) {
    var b = breite();
    if (b !== "desktop") return !!kontextFlaeche[schl];
    var g = merkLesen("publisher.kontext." + schl);
    if (g === "1") return true;
    if (g === "0") return false;
    return r.offen != null ? !!r.offen : MQ_BREIT.matches;
  }
  function kontextSetzen(schl, an) {
    if (breite() === "desktop") merk("publisher.kontext." + schl, an ? "1" : "0");
    else kontextFlaeche[schl] = an;
    P.planen();
    // Geöffnet über dem Inhalt zuerst „Schließen“ (Kontextspalte), sonst der Knopf, der umgeschaltet hat;
    // die rechte Seitenleiste hat ihn in beiden Lagen.
    P.danach(function () {
      var x = (an && breite() !== "desktop" && document.querySelector(P.auswahl("data-k", schl + "-kontext-zu"))) || document.querySelector(P.auswahl("data-k", schl + "-kontext-knopf"));
      if (x) x.focus();
    });
  }
  document.addEventListener("keydown", function (e) {
    if (e.key !== "Escape" || breite() === "desktop" || P.zustand.offen) return;
    var x = e.target && e.target.closest ? e.target.closest(".pb-kontextspalte[data-flaeche], .pb-rleiste[data-ueber]") : null;
    if (!x) return;
    e.preventDefault(); e.stopPropagation();
    kontextSetzen(x.getAttribute("data-schluessel"), false);
  });
  function kontextspalte(r, schl) {
    var offen = kontextOffen(schl, r), b = breite(), id = schl + "-kontext";
    var titel = r.titel || P.t("b.kontext");
    var u = r.umschalter === false ? null : r.umschalter || {};
    return {
      offen: offen, id: id, k: schl + "-kontext", titel: titel, name: (u && u.text) || titel,
      zahl: u && u.zahl || 0, icon: (u && u.icon) || "sidebar-simple", text: u && u.text ? u.text : null,
      umschalten: function () { kontextSetzen(schl, !offen); },
      knoten: !offen ? null : h("aside", { class: "pb-kontextspalte", id: id, "aria-labelledby": id + "-titel", "data-schluessel": schl, "data-breit": r.breit ? "1" : null,
        "data-flaeche": b === "desktop" ? null : b, "data-scroll": schl + "-kontext", "data-k": r.k || null },
        b !== "desktop" ? h("div", { class: "pb-kontext-griff", "aria-hidden": "true" }) : null,
        h("div", { class: "pb-kontext-kopf" },
          h("h2", { class: "pb-kontext-titel", id: id + "-titel" }, titel),
          b !== "desktop" ? h("button", { class: "btn btn-ghost btn-icon pb-iknopf", type: "button", "data-k": schl + "-kontext-zu", title: P.t("b.schliessen"), "aria-label": P.t("b.schliessen"),
            onClick: function () { kontextSetzen(schl, false); } }, icon("x")) : null),
        h("div", { class: "pb-kontext-inhalt" }, typeof r.inhalt === "function" ? r.inhalt() : r.inhalt))
    };
  }

  /* Rechte Seitenleiste (ab 1.0.0, rechts.leiste): das Spiegelbild der linken nach dem
   * Seitenleisten-Standard (docs/OBERFLAECHE.md). Sie reicht über die ganze Höhe des Fensters neben dem
   * Hauptbereich (der Rahmen setzt sie dorthin, B.rechteLeiste): oben die Werkzeuge der Seite
   * (rechts.kopf("offen")) und außen, hier rechts, der Knopf zum Ein- und Ausklappen, darunter rollend der
   * Inhalt, unten ein Fuß (rechts.fuss). Eingeklappt bleibt eine Schiene von 56 px mit den Werkzeugen als
   * Symbolen (rechts.kopf("schiene"), fuss("schiene")); der Knopf bleibt an seiner Stelle. Desktop gemerkt wie die
   * Kontextspalte (Vorgabe ab 1280 px offen); Tablet die Leiste, geöffnet über dem Inhalt; Handy die
   * Symbole in der Statusleiste (rechts.kopf("handy")), geöffnet eine Schublade von rechts. Über dem
   * Inhalt schließt sie mit Esc, dem Schleier oder ihrem Knopf, und der Fokus bleibt in ihr. */
  var rechteLeisteStand = null, rechteLeisteZuletzt = {};
  function teileVon(x) { return [].concat(x == null ? [] : x).filter(Boolean); }
  /** Tab und Umschalt+Tab bleiben in der geöffneten Fläche (wie die Schublade der linken Leiste). */
  function leisteFalle(e) {
    if (e.key !== "Tab") return;
    var l = [].filter.call(e.currentTarget.querySelectorAll('button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'),
      function (x) { return x.offsetParent !== null || x === document.activeElement; });
    if (!l.length) return;
    var a = l[0], z = l[l.length - 1];
    if (e.shiftKey && document.activeElement === a) { e.preventDefault(); z.focus(); }
    else if (!e.shiftKey && document.activeElement === z) { e.preventDefault(); a.focus(); }
  }
  function leisteRechts(r, schl) {
    var offen = kontextOffen(schl, r), b = breite(), id = schl + "-kontext", zu = !offen, ueber = offen && b !== "desktop";
    var name = r.name || P.t("b.kontext"), wort = P.t(offen ? "b.leisteRechtsZu" : "b.leisteRechtsAuf");
    var klappe = h("button", { class: "btn btn-ghost btn-icon pb-iknopf pb-leiste-klappe pb-rleiste-klappe", type: "button", "data-k": schl + "-kontext-knopf",
      "aria-expanded": String(offen), "aria-controls": offen ? id : null, title: wort, "aria-label": wort, onClick: function () { kontextSetzen(schl, !offen); } }, icon("sidebar-simple"));
    var form = zu ? "schiene" : "offen", fuss = teileVon(r.fuss && r.fuss(form));
    // Nur beim Öffnen gleitet sie herein, nicht bei jedem Neuzeichnen.
    var neu = ueber && !rechteLeisteZuletzt[schl];
    rechteLeisteZuletzt[schl] = ueber;
    var aside = b === "handy" && zu ? null : h("aside", { class: "pb-leiste pb-rleiste", id: id, "aria-label": name, "data-seite": "rechts", "data-zu": zu ? "1" : null, "data-ueber": ueber ? b : null,
        "data-schluessel": schl, "data-k": r.k || null, "data-neu": neu ? "1" : null, role: ueber ? "dialog" : null, "aria-modal": ueber ? "true" : null, onKeydown: ueber ? leisteFalle : null },
      h("div", { class: "pb-leiste-kopf pb-rleiste-kopf" },
        zu ? null : h("div", { class: "pb-rleiste-werkzeuge", role: "group", "aria-label": P.t("b.werkzeuge"), "data-align": "start" }, teileVon(r.kopf && r.kopf("offen"))),
        klappe),
      zu ? h("div", { class: "pb-leiste-liste pb-rleiste-liste", role: "group", "aria-label": P.t("b.werkzeuge") }, teileVon(r.kopf && r.kopf("schiene")))
        : h("div", { class: "pb-leiste-liste pb-rleiste-liste", "data-scroll": schl + "-kontext" }, typeof r.inhalt === "function" ? r.inhalt() : r.inhalt),
      fuss.length ? h("div", { class: "pb-leiste-fuss pb-rleiste-fuss" }, fuss) : null);
    return {
      leiste: true, offen: offen, ueber: ueber,
      knoten: [ueber && b === "tablet" ? h("div", { class: "pb-rleiste-platz", "aria-hidden": "true" }) : null,
        ueber ? h("div", { class: "pb-rleiste-schleier", "aria-hidden": "true", "data-neu": neu ? "1" : null, onClick: function () { kontextSetzen(schl, false); } }) : null,
        aside].filter(Boolean),
      // Auf dem Handy stehen die Werkzeuge und der Knopf rechts in der Statusleiste.
      status: b === "handy" && zu ? h("div", { class: "pb-rleiste-status", role: "group", "aria-label": name, "data-align": "start" }, teileVon(r.kopf && r.kopf("handy")), klappe) : null
    };
  }

  /** Statusleiste: links der Kontext der Seite (mit „·“), rechts Gruppen mit Linien (ab 0.8.1 ohne
   *  Tagesdatum); ohne Inhalt entfällt sie ganz. */
  function statusleiste(s) {
    var links = [].concat((s && s.links) || []).filter(function (x) { return x != null && x !== ""; });
    var rechts = [].concat((s && s.rechts) || []).filter(function (x) { return x != null && x !== ""; });
    if (!links.length && !rechts.length) return null;
    var aus = [];
    links.forEach(function (x, i) { if (i && !(x instanceof Node) && !(links[i - 1] instanceof Node)) aus.push(h("span", { class: "pb-status-punkt", "aria-hidden": "true" }, "·")); aus.push(h("span", { class: "pb-status-teil" }, x)); });
    var r = [];
    rechts.forEach(function (x, i) { if (i) r.push(h("span", { class: "pb-wz-linie", "aria-hidden": "true" })); r.push(h("span", { class: "pb-status-teil" }, x)); });
    return h("footer", { class: "pb-statusleiste" }, h("div", { class: "pb-status-links" }, aus), h("div", { class: "pb-status-rechts" }, r));
  }

  function seite(o) {
    var kompakt = o.kompakt !== false && !o.kopfEinzeilig && !o.ohneKopf;
    o = Object.assign({}, o, { kompakt: kompakt, primaerVorn: kompakt ? false : o.primaerVorn });
    var schl = o.scroll || "seite";
    var ks = o.rechts ? (o.rechts.leiste ? leisteRechts(o.rechts, schl) : kontextspalte(o.rechts, schl)) : null;
    var statusTeile = [].concat((o.status && o.status.links) || [], (o.status && o.status.rechts) || []).map(textVon).filter(Boolean);
    var attr = Object.assign({}, o.attr || {});
    attr.class = "pb-seite" + (attr.class ? " " + attr.class : "");
    var kopf = o.ohneKopf ? h("h1", { class: "pb-seitentitel pb-unsichtbar", "data-k": "kopf" }, textVon(o.titel)) : seitenkopf(o, schl, statusTeile), werkzeuge = werkzeugleisteSeite(o, schl, ks);
    if (ks && ks.leiste) rechteLeisteStand = ks;
    var status = ks && ks.status ? Object.assign({}, o.status, { rechts: [].concat((o.status && o.status.rechts) || [], [ks.status]) }) : o.status;
    if (o.kompakt && werkzeuge) {
      // Eine Funktionszeile: Bezeichnung, Auswahl/Filter (die Werkzeuge füllen die Mitte) und rechts die
      // Gruppe aus Umschalter, Aktionen, „⋯“ und zuletzt der Hauptaktion (E4).
      kopf.insertBefore(werkzeuge, kopf.querySelector(":scope > .pb-kopf-rechts, :scope > .pb-seitenaktionen, :scope > .pb-seite-mehr, :scope > .pb-primaer, :scope > .pb-stand"));
    }
    return h("div", Object.assign(attr, { "data-seite": schl, "data-kontext": ks ? (ks.offen ? "offen" : "zu") : null, "data-ohne-kopf": o.ohneKopf ? "1" : null, "data-scroll": schl + "-seite" }),
      kopf,
      o.kompakt ? null : werkzeuge,
      h("div", { class: "pb-seite-koerper" },
        o.uebergang ? o.inhalt
          : h("div", Object.assign({}, o.inhaltAttr || {}, { class: "pb-seiteninhalt" + (o.inhaltAttr && o.inhaltAttr.class ? " " + o.inhaltAttr.class : ""), "data-scroll": schl + "-inhalt", "data-randlos": o.randlos ? "1" : null }), o.inhalt),
        ks && !ks.leiste && ks.offen && breite() !== "desktop" ? h("div", { class: "pb-kontext-schleier", "aria-hidden": "true", onClick: function () { kontextSetzen(schl, false); } }) : null,
        ks && !ks.leiste ? ks.knoten : null),
      statusleiste(status));
  }
  /** Die rechte Seitenleiste der zuletzt gebauten Seite für den Rahmen ({knoten, offen, ueber} oder
   *  null); der Aufruf leert sie, der Rahmen ruft vor dem Bau der Seite einmal zum Verwerfen. */
  function rechteLeiste() { var x = rechteLeisteStand; rechteLeisteStand = null; return x; }

  /** Ein Werkzeug (Knopf ohne Rand) für die Werkzeugleiste: {icon, text, titel, onClick, gedrueckt, aus, k, nurSymbol}. */
  function werkzeug(o) { return aktionKnopf(Object.assign({ nurSymbol: !o.text || o.nurSymbol, text: o.text || o.titel }, o), "btn-ghost pb-werkzeug" + (!o.text || o.nurSymbol ? " btn-icon" : "")); }
  /** Ansichtsschalter: [{id, icon, text, titel, an, onClick | ziel, k, zahl}]; gewählt mit hellem Petrolgrund. */
  function umschalter(knoepfe, name, attr) {
    return h("div", Object.assign({ class: "pb-umschalter", role: "group", "aria-label": name || null, "data-align": "start" }, attr || {}), knoepfe.filter(Boolean).map(function (k) {
      var nurSymbol = !k.text;
      var teile = [k.icon ? icon(k.icon) : null, nurSymbol ? null : h("span", null, k.text), k.zahl ? h("span", { class: "pb-zaehler" }, String(k.zahl)) : null];
      var a = { class: "pb-umschalter-knopf", "data-k": k.k || null, title: k.titel || (nurSymbol ? k.text : null), "aria-label": nurSymbol ? k.titel : null };
      if (k.ziel) return h("a", Object.assign(a, { href: P.adresse.apply(null, k.ziel), "aria-current": k.an ? "page" : null, onClick: k.onClick || null }), teile);
      return h("button", Object.assign(a, { type: "button", "aria-pressed": String(!!k.an), onClick: k.onClick }), teile);
    }));
  }

  // ------------------------------------------------------------ Tabelle, Einstellung, Hinweis, Leer (ab 0.5.0)
  /* Tabelle (§3): Kopfzeile 13 px gedämpft, Zeilen 56 px mit feiner Linie, keine Kartenrahmen, die
   * Aktion der Zeile rechts als umrandeter Knopf mit Symbol. Unter 640 px Breite der Tabelle stehen
   * die Angaben einer Zeile unter ihrem Titel (ohne Spaltenkopf, alle Spalten).
   * o = {name, spalten: [{id, titel, breite, rechts, prio, sortierung}], zeilen: [{id, zellen: {spalte: Knoten|Text},
   *      aktion: Knoten | {icon, text, onClick | ziel, k} | [..], k, aktuell, attr}], leer: Knoten, k}
   * prio 3 fällt unter 960 px Breite der Tabelle weg, prio 2 unter 700 px; unter 560 px gestapelt.
   * `sortierung` ("ascending" | "descending" | "none", ab 0.25.0) setzt aria-sort am Spaltenkopf; den
   * Knopf zum Sortieren bringt die Seite als `titel` mit (Alle Texte). */
  function tabelle(o) {
    var spalten = (o.spalten || []).filter(Boolean);
    var zeilen = (o.zeilen || []).filter(Boolean);
    if (!zeilen.length && o.leer) return o.leer;
    var mitAktion = zeilen.some(function (z) { return z.aktion; });
    return h("div", { class: "pb-tabelle-rahmen", "data-k": o.k || null },
      h("table", { class: "pb-tabelle", role: "table", "aria-label": o.name || null },
        h("thead", { role: "rowgroup" }, h("tr", { role: "row" }, spalten.map(function (s, i) {
          return h("th", { role: "columnheader", scope: "col", "data-spalte": s.id, "data-prio": s.prio ? String(s.prio) : null, "data-rechts": s.rechts ? "1" : null, "data-erste": i === 0 ? "1" : null, "aria-sort": s.sortierung || null, style: s.breite ? "width:" + s.breite : null }, s.titel);
        }), mitAktion ? h("th", { role: "columnheader", class: "pb-tabelle-aktionskopf" }, h("span", { class: "pb-unsichtbar" }, P.t("b.aktionen"))) : null)),
        h("tbody", { role: "rowgroup" }, zeilen.map(function (z) {
          var aktion = z.aktion ? [].concat(z.aktion).filter(Boolean).map(function (a) { return a instanceof Node ? a : aktionKnopf(Object.assign({ umrandet: true }, a), "btn-ghost pb-zeilenaktion"); }) : null;
          // Gestapelt (schmal) stehen die Angaben unter dem Titel, getrennt durch „·“ nach jeder außer
          // der letzten (so steht beim Umbruch kein Punkt am Anfang einer Zeile).
          var metaLetzte = null;
          spalten.forEach(function (s, i) { var x = (z.zellen || {})[s.id]; if (i && x != null && x !== "") metaLetzte = s.id; });
          return h("tr", Object.assign({ role: "row", "data-k": z.k || null, "data-aktuell": z.aktuell ? "1" : null }, z.attr || {}),
            spalten.map(function (s, i) {
              var x = (z.zellen || {})[s.id];
              return h(i === 0 ? "th" : "td", { role: i === 0 ? "rowheader" : "cell", scope: i === 0 ? "row" : null, "data-spalte": s.id, "data-prio": s.prio ? String(s.prio) : null,
                "data-rechts": s.rechts ? "1" : null, "data-erste": i === 0 ? "1" : null, "data-leer": x == null || x === "" ? "1" : null, "data-meta-letzte": s.id === metaLetzte ? "1" : null }, x == null ? "" : x);
            }),
            mitAktion ? h("td", { role: "cell", class: "pb-tabelle-aktion", "data-align": "start" }, aktion) : null);
        }))));
  }
  /** Zelle mit Symbol und Text (Titel einer Zeile, Sichtbarkeit). */
  function zelle(ic, text, unter) {
    return h("span", { class: "pb-zelle" }, ic ? icon(ic) : null, h("span", { class: "pb-zelle-text" }, h("span", null, text), unter ? h("small", null, unter) : null));
  }

  /* Einstellungszeile (§3, wie in Obsidian): Beschriftung und Erklärung links, Steuerung rechts, eine
   * feine Linie darunter. o = {titel, text, steuerung, id, k, gefahr} */
  function einstellung(o) {
    var id = o.id || null;
    return h("div", { class: "pb-einstellung", id: id, "data-k": o.k || null, "data-gefahr": o.gefahr ? "1" : null },
      h("div", { class: "pb-einstellung-text" },
        h("span", { class: "pb-einstellung-titel", id: id ? id + "-titel" : null }, o.titel),
        o.text ? h("span", { class: "pb-einstellung-erklaerung" }, o.text) : null),
      o.steuerung ? h("div", { class: "pb-einstellung-steuerung" }, o.steuerung) : null);
  }

  /* Hinweis (§3): eine ruhige Zeile mit Symbol, Text und Link; aufklappbar, wenn es mehr gibt.
   * Farbige Fläche nur für Warnung und Fehler.
   * o = {icon, titel, meta, text, link: {text, ziel | href | onClick, k, extern}, mehr: Knoten,
   *      offen, schluessel (merkt Auf/Zu in P.zustand), kachel (Symbol in einer Fläche), art: "warnung"|"fehler",
   *      k, attr, role} */
  var hinweisOffen = {};
  /** Chevron zum Auf- und Zuklappen (zu ⌄, offen ⌃): das kräftige Phosphor-Symbol, klein gesetzt;
   *  das Duoton-Symbol wäre ein Dreieck. */
  function chevron(offen) { return icon("caret-" + (offen ? "up" : "down"), null, { kraeftig: true, class: "pb-chevron" }); }
  function hinweis(o) {
    var schl = o.schluessel || o.k || null;
    var offen = !!o.mehr && (schl && schl in hinweisOffen ? hinweisOffen[schl] : !!o.offen);
    var mehrId = schl ? "hw-" + String(schl).replace(/[^\w-]/g, "_") : P.kennung("hw");
    var link = o.link ? aktionKnopf(Object.assign({}, o.link, { icon: null, extern: !!o.link.neuerTab }), "pb-hinweis-link") : null;
    // Ab 0.25.0 (E4): Der Pfeil nach außen steht nur an echten externen Zielen; intern ein Pfeil nach rechts.
    var pfeil = o.link && (o.link.symbol || (o.link.extern ? "arrow-up-right" : "arrow-right"));
    if (link && o.link.symbol !== false && !o.link.neuerTab) link.appendChild(icon(pfeil, null, { class: "pb-hinweis-pfeil" }));
    var klapp = o.mehr ? h("button", { class: "pb-hinweis-klapp", type: "button", "aria-expanded": String(offen), "aria-controls": mehrId, "data-k": o.k ? o.k + "-klapp" : null,
      "aria-label": P.t(offen ? "b.wenigerZu" : "b.mehrAuf", { x: textVon(o.titel) }),
      onClick: function () { if (schl) hinweisOffen[schl] = !offen; else o.offen = !offen; P.planen(); } }, chevron(offen)) : null;
    var attr = Object.assign({ class: "pb-zeile-hinweis", role: o.role || (o.art ? "alert" : "status"), "data-k": o.k || null, "data-art": o.art || null, "data-kachel": o.kachel ? "1" : null, "data-offen": offen ? "1" : null }, o.attr || {});
    if (o.attr && o.attr.class) attr.class = "pb-zeile-hinweis " + o.attr.class;
    return h("div", attr,
      klapp && !o.icon ? klapp : null,
      o.icon ? h("span", { class: "pb-hinweis-symbol", "aria-hidden": "true" }, icon(o.icon)) : null,
      h("div", { class: "pb-hinweis-text" },
        o.titel || o.meta ? h("span", { class: "pb-hinweis-titel" }, o.titel ? h("b", null, o.titel) : null, o.meta ? h("span", { class: "pb-hinweis-meta" }, o.meta) : null) : null,
        o.text ? h("span", { class: "pb-hinweis-satz" }, o.text) : null,
        o.mehr ? h("div", { class: "pb-hinweis-mehr", id: mehrId, hidden: offen ? null : true }, offen ? o.mehr : null) : null),
      link ? h("div", { class: "pb-hinweis-aktion", "data-align": "start" }, link) : null,
      klapp && o.icon ? klapp : null);
  }

  /** Leerzustand (Muster ab 0.25.0, siehe Kopf der Datei): Symbol im Kreis, Titel, ein Satz, höchstens
   *  eine Primär- und eine Sekundäraktion. Ältere Formen: B.leer(text), B.leer({text, plus: {text,
   *  onClick, k}, k}) mit rundem „+“, B.leer({…, aktion: Knoten}). */
  function leer(o) {
    if (o && typeof o === "object" && !(o instanceof Node) && (o.primaer || o.sekundaer)) {
      var knoepfe = [o.primaer ? aktionKnopf(Object.assign({}, o.primaer, { k: o.primaer.k || (o.k || "leer") + "-primaer" }), "btn-primary") : null,
        o.sekundaer ? aktionKnopf(Object.assign({ umrandet: true }, o.sekundaer, { k: o.sekundaer.k || (o.k || "leer") + "-sekundaer" }), "btn-ghost") : null].filter(Boolean);
      return h("div", { class: "pb-leer", "data-k": o.k || "leer", "data-bild": "1" },
        h("span", { class: "pb-leer-symbol", "aria-hidden": "true" }, icon(o.icon || "info")),
        o.titel ? h("b", { class: "pb-leer-titel" }, o.titel) : null,
        o.text ? h("span", { class: "pb-leer-satz" }, o.text) : null,
        h("div", { class: "pb-leer-aktionen", "data-align": "start" }, knoepfe));
    }
    if (o == null || typeof o !== "object" || o instanceof Node) return h("div", { class: "pb-leer" }, h("span", { class: "pb-leer-satz" }, o));
    if (o.plus) return h("div", { class: "pb-leer pb-leer-plus", "data-k": o.k || null },
      h("button", { class: "pb-plus-rund", type: "button", "data-k": o.plus.k || null, "aria-label": o.plus.text, onClick: o.plus.onClick }, icon("plus")),
      h("span", { class: "pb-leer-satz", "aria-hidden": "true" }, o.plus.text), o.text ? h("span", { class: "pb-leer-satz pb-leer-klein" }, o.text) : null);
    // Ab 0.18.0: mit `icon` (und wahlweise `titel`) eine ruhige, mittige Fläche: Symbol, was fehlt,
    // und in `aktion` der nächste Schritt (ein Knopf oder Link).
    return h("div", { class: "pb-leer", "data-k": o.k || null, "data-bild": o.icon ? "1" : null },
      o.icon ? h("span", { class: "pb-leer-symbol", "aria-hidden": "true" }, icon(o.icon)) : null,
      o.titel ? h("b", { class: "pb-leer-titel" }, o.titel) : null,
      h("span", { class: "pb-leer-satz" }, o.text), o.aktion || null);
  }

  /** Das Element, das den Inhalt einer Seite rollt: breit die Hauptfläche, schmal (oder niedrig)
   *  der ganze Bereich bzw. ab 0.5.0 die ganze Seite (B.seite, Handy und Höhe bis 600 px). */
  function scroller(schl) {
    var l = ["-inhalt", "-bereich", "-seite"].map(function (e) { return document.querySelector(P.auswahl("data-scroll", schl + e)); });
    var rollt = function (x) { return !!x && /(auto|scroll)/.test(getComputedStyle(x).overflowY); };
    for (var n = 0; n < l.length; n++) if (rollt(l[n]) && l[n].scrollHeight > l[n].clientHeight + 1) return l[n];
    for (n = 0; n < l.length; n++) if (rollt(l[n])) return l[n];
    return l[0] || l[1] || l[2];
  }

  /** Kontrollkästchen-Zeile für Filter. */
  function check(o) {
    return h("button", { class: "pb-check", type: "button", role: "checkbox", "aria-checked": String(!!o.an), onClick: o.onClick },
      h("span", { class: "pb-check-kasten" }, o.an ? icon("check", "font-size:11px", { kraeftig: true }) : null),
      h("span", { class: "pb-check-name" }, o.titel), o.zahl != null ? h("span", { class: "pb-check-zahl" }, String(o.zahl)) : null);
  }

  /** Umschalter Liste/Raster usw.: [{icon, titel, an, onClick}] */
  function segment(knoepfe, name, mitText) {
    return h("div", { class: "pb-segment", role: "group", "aria-label": name || null, "data-text": mitText ? "1" : null },
      knoepfe.map(function (k) {
        return h("button", { type: "button", onClick: k.onClick, "aria-pressed": String(!!k.an), title: k.titel, "aria-label": mitText ? null : k.titel },
          k.icon ? icon(k.icon) : null, mitText ? k.titel : null);
      }));
  }

  // ------------------------------------------------------------ Offene Ebenen
  /** Es ist immer höchstens ein Menü/Schwebefenster offen (P.zustand.offen). */
  function istOffen(id) { return P.zustand.offen === id; }
  function umschalten(id) { return function (e) { P.stopp(e); P.setze({ offen: P.zustand.offen === id ? null : id }); }; }
  function schliessen() { P.setze({ offen: null }); }

  // Top-Layer-Flächen liegen außerhalb skalierter Manuskripte und rollender Vorfahren.
  // Alle Koordinaten beziehen sich auf den sichtbaren Ausschnitt, auch mit Bildschirmtastatur.
  var schwebend = new Set();
  function platzieren(el, anker, o) {
    o = o || {};
    if (!el || !anker || !anker.isConnected || !el.isConnected) return;
    var vv = window.visualViewport, rand = 8, x0 = vv ? vv.offsetLeft : 0, y0 = vv ? vv.offsetTop : 0;
    var w = vv ? vv.width : document.documentElement.clientWidth, h0 = vv ? vv.height : window.innerHeight;
    Object.assign(el.style, { position: "fixed", inset: "auto", margin: "0", transform: "none", maxWidth: Math.max(1, w - 2 * rand) + "px", maxHeight: Math.max(1, h0 - 2 * rand) + "px", overflowY: "auto", boxSizing: "border-box" });
    var a = anker.getBoundingClientRect(), b = el.getBoundingClientRect();
    var oben = Math.max(0, a.top - y0 - rand - 6), unten = Math.max(0, y0 + h0 - rand - a.bottom - 6);
    var hoch = o.oben ? oben >= Math.min(b.height, 180) || oben > unten : unten < b.height && oben > unten;
    var platz = Math.max(oben, unten);
    var frei = hoch ? oben : unten;
    if (platz < 120) frei = h0 - 2 * rand;
    el.style.maxHeight = Math.max(1, Math.min(h0 - 2 * rand, frei)) + "px";
    b = el.getBoundingClientRect();
    // Mit Zeiger (o.zeiger, ab 0.25.0) ein etwas größerer Abstand: Die Spitze zeigt auf die Mitte des Auslösers.
    var luft = o.zeiger ? 12 : 6, links = Math.max(x0 + rand, Math.min(o.links ? a.left : a.right - b.width, x0 + w - b.width - rand));
    var soll = hoch ? a.top - b.height - luft : a.bottom + luft, oben0 = Math.max(y0 + rand, Math.min(soll, y0 + h0 - b.height - rand));
    // o.daneben (ab 1.0.0): links neben dem Auslöser, oben bündig mit ihm (rechte Seitenleiste). Ist
    // o.daneben ein Element (die Leiste selbst), steht das Fenster neben dessen Kante, nie über ihm.
    var kante = o.daneben && o.daneben.getBoundingClientRect ? o.daneben.getBoundingClientRect().left : a.left;
    if (o.daneben && kante - luft - b.width >= x0 + rand) {
      el.style.maxHeight = Math.max(1, h0 - 2 * rand) + "px";
      b = el.getBoundingClientRect();
      links = kante - luft - b.width;
      oben0 = Math.max(y0 + rand, Math.min(a.top, y0 + h0 - b.height - rand));
    }
    el.style.left = links + "px";
    el.style.top = oben0 + "px";
    if (o.zeiger) zeigerSetzen(el, a, links, b, hoch, Math.abs(oben0 - soll) < 1);
    el.style.visibility = "visible";
  }
  /* Der kleine Zeiger einer schwebenden Fläche zur auslösenden Schaltfläche (wie im Entwurf des Abo-Fensters):
   * nur, wenn die Fläche an ihrem Auslöser anliegt, dessen Mitte über ihr liegt und ihr Inhalt nicht rollt
   * (sonst schnitte der Rand des Rollbereichs die Spitze ab). Die Spitze ist ein gedrehtes Quadrat in den
   * Farben der Fläche (publisher.css, [data-zeiger]). */
  function zeigerSetzen(el, a, links, b, hoch, anliegend) {
    var x = Math.round(a.left + a.width / 2 - links), rollt = el.scrollHeight > el.clientHeight + 1;
    if (anliegend && !rollt && x >= 16 && x <= b.width - 16) {
      el.setAttribute("data-zeiger", hoch ? "unten" : "oben");
      el.style.setProperty("--pb-zeiger-x", x + "px");
      // Beide Richtungen: Ist eine nicht „visible“ (ein Popover rollt sonst in beiden), gilt auch die andere als „auto“.
      el.style.overflow = "visible";
    } else el.removeAttribute("data-zeiger");
  }
  function flaecheOeffnen(el, anker, o) {
    if(el._schwebend && el._schwebend.anker===anker){platzieren(el,anker,o);return;}
    function oeffnen() {
      if (!anker.isConnected || !el.isConnected) return;
      if (el.showPopover) { el.setAttribute("popover","manual"); try { el.showPopover(); } catch (e) {} }
      else document.body.appendChild(el);
      var eintrag = { el: el, anker: anker, o: o };
      el._schwebend=eintrag;schwebend.add(eintrag); platzieren(el, anker, o);
      if (window.ResizeObserver) { eintrag.ro = new ResizeObserver(function () { if (anker.isConnected) platzieren(el, anker, o); }); eintrag.ro.observe(el); }
    }
    if(el.isConnected&&anker.isConnected)oeffnen();else P.danach(oeffnen);
  }
  function flaechenMessen() {
    schwebend.forEach(function (x) {
      if (!x.anker.isConnected || !x.el.isConnected) { if (x.ro) x.ro.disconnect(); x.el.remove(); schwebend.delete(x); }
      else platzieren(x.el, x.anker, x.o);
    });
  }
  // Neuaufbauten räumen auch den Portal-Rückweg älterer Browser auf.
  new MutationObserver(function () { flaechenMessen(); }).observe(document.getElementById("app") || document.body, { childList: true, subtree: true });
  window.addEventListener("resize", flaechenMessen);
  document.addEventListener("scroll", flaechenMessen, true);
  if (window.visualViewport) { visualViewport.addEventListener("resize", flaechenMessen); visualViewport.addEventListener("scroll", flaechenMessen); }
  /* Ein Neuaufbau ersetzt eine offene Fläche durch eine neue: Die war schon da, also ohne erneutes
   * Aufklappen (`data-still`, wie bei den Fenstern), sonst blinkte sie bei jeder Änderung der Seite. */
  var offenZuletzt = {};
  function schwebeflaeche(o, menue) {
    var offen = istOffen(o.id), still = offen && offenZuletzt[o.id], el;
    offenZuletzt[o.id] = offen;
    function taste(e) {
      if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); schliessen(); var k = o.knopf.getAttribute("data-k"); if (k) fokus(k); return; }
      if (!menue || !/^(ArrowDown|ArrowUp|Home|End)$/.test(e.key) || /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName)) return;
      var l = [].slice.call(el.querySelectorAll('[role^="menuitem"]:not([disabled])')), i = l.indexOf(document.activeElement);
      if (!l.length) return;
      e.preventDefault(); l[e.key === "Home" ? 0 : e.key === "End" ? l.length - 1 : (i + (e.key === "ArrowUp" ? l.length - 1 : 1)) % l.length].focus();
    }
    if (offen) {
      el = h("div", { class: menue ? "pb-menue" : "pb-schwebe", popover: "manual", role: menue ? "menu" : "dialog", "aria-label": o.name || null, "data-still": still ? "1" : null, onClick: P.stopp, onKeydown: taste,
        style: "visibility:hidden;" + (o.breite ? "width:" + o.breite + ";" : "") },
        o.inhalt || (o.eintraege || []).map(function (e) {
          if (e === "-") return h("div", { class: "pb-menue-trenner", "aria-hidden": "true" });
          if (!e) return null;
          return h("button", { class: "pb-menue-eintrag", role: "menuitem", type: "button", "data-k": e.k || null, "data-gefahr": e.gefahr ? "1" : null,
            onClick: function (ev) { P.stopp(ev); if (!e.offenLassen) schliessen(); if (e.onClick) e.onClick(ev); } }, e.icon ? icon(e.icon) : null, h("span", null, e.text), e.rechts || null);
        }));
      flaecheOeffnen(el, o.knopf, { oben: o.oben, links: menue ? !!o.links : !o.rechts, zeiger: !!o.zeiger });
    }
    return h("div", { class: "pb-menue-anker", style: "position:relative;display:flex", onClick: P.stopp }, o.knopf,
      offen ? [h("div", { class: "pb-schleier", onClick: schliessen }), el] : null);
  }
  function menue(o) { return schwebeflaeche(o, true); }
  function schwebe(o) { return schwebeflaeche(o, false); }

  /** Modaler Dialog im Stil „Neuer Text“: Leiste mit Titel, Aktionen und Schließen. */
  function dialog(o) {
    var k=o.k||o.klasse||o.titel,jetzt=Date.now(),still=fensterZuletzt[k]&&jetzt-fensterZuletzt[k]<1500;fensterZuletzt[k]=jetzt;
    var n = h("div", { class: "pb-modal-schleier", "data-still":still?"1":null, ref:function(n){n._pbZu=o.onSchliessen;}, onClick: o.onSchliessen },
      h("div", { class: "pb-modal" + (o.klasse ? " " + o.klasse : ""), role: "dialog", "aria-modal": "true", "aria-label": o.titel, onClick: P.stopp, style: o.breite ? "width:min(" + o.breite + ", 100%)" : null },
        h("div", { class: "pb-modal-leiste", role: "toolbar", "aria-label": o.titel },
          h("span", { class: "pb-label" }, o.icon ? icon(o.icon) : null, o.titel),
          o.aktionen || null,
          o.aktionen ? trenner() : null,
          iknopf({ icon: "x", titel: P.t("b.schliessen"), onClick: o.onSchliessen })),
        h("div", { class: "pb-modal-inhalt", "data-scroll": "modal" }, h("div", { class: "pb-modal-innen", style: o.innenStil || null }, o.inhalt))));
    modalAktionen(n,o);return n;
  }

  /* Modales Fenster für Abläufe mit Formularen: wie `dialog`, dazu
   *   - Überschrift als Name (aria-labelledby), optional eine Beschreibung (aria-describedby),
   *   - Fokusfalle: Tab und Umschalt+Tab bleiben im Fenster, Esc schließt (onSchliessen),
   *   - feste data-k an Schließen und Fenster, damit der Fokus jeden Neuaufbau übersteht,
   *   - die Einblendung nur beim Öffnen (der Kern baut bei jeder Änderung neu).
   * o = {k, titel, icon, breite, beschreibung, inhalt, fuss, onSchliessen, klasse}
   * Den Fokus holt modalAktionen ins Fenster; beim Schließen bringt ihn der Kern zurück zum Auslöser
   * (ab 0.8.3), eine eigene Rückgabe mit B.fokus geht vor. */
  var fensterZuletzt = {};
  function modalWoerter() {
    return { abbrechen: P.gleichbedeutend(["Abbrechen"]), erfolg: P.gleichbedeutend(["Übernehmen", "Speichern", "Anwenden"]), warnung: P.gleichbedeutend(["Entfernen"]) };
  }
  function modalAktionen(n,o){
    P.danach(function(){
      if(!n.isConnected)return;
      var l=Array.from(document.querySelectorAll(".pb-modal-schleier,.pb-palette-schleier")),oben=l[l.length-1],d=n.querySelector('[role="dialog"]');
      if(oben!==n||!d||d.contains(document.activeElement))return;
      var fokus=d.querySelector('[data-autofokus]')||d.querySelector('input:not([type="file"]):not([disabled]),textarea:not([disabled])')||d.querySelector('button:not([disabled])');
      // Ein Fenster ohne Knopf und Feld bekommt ihn selbst; sonst schriebe die Tastatur darunter weiter.
      if(!fokus){d.tabIndex=-1;fokus=d;}
      fokus.focus({preventScroll:true});
    });
    /* Gestalt der Knöpfe: ausdrücklich über data-art/data-schliesst (B.knopf {art, schliesst}); ohne
     * Angabe über die Bedeutung des Texts in allen vier Sprachen (P.gleichbedeutend), nicht über eine
     * feste Wortliste, damit fr/es dieselbe Gestalt bekommen wie de/en. „Abbrechen“, das nur schließt,
     * entfällt neben dem Schließen-Knopf. */
    var w=modalWoerter();
    Array.from(n.querySelectorAll("button")).forEach(function(k){
      var text=k.textContent.trim(),art=k.getAttribute("data-art");
      if(k._pbAktion===o.onSchliessen&&(k.hasAttribute("data-schliesst")||(!art&&w.abbrechen[text]))){k.remove();return;}
      if(k.getAttribute("data-gefahr")||k.classList.contains("btn-icon"))return;
      if(art==="erfolg"||(!art&&w.erfolg[text]))k.classList.add("pb-erfolg-sanft");
      else if(art==="warnung"||(!art&&w.warnung[text]))k.classList.add("pb-warnung-sanft");
    });
  }
  /** Steht im Fenster ein Menü offen (das „⋯“ einer Zeile), schließt Esc zuerst nur dieses. */
  function menueImFenster(n) {
    if (!P.zustand.offen || !n.querySelector(".pb-menue, .pb-schwebe")) return false;
    schliessen(); return true;
  }
  function fenster(o) {
    var k = o.k || "fenster", jetzt = Date.now(), still = fensterZuletzt[k] && jetzt - fensterZuletzt[k] < 1500;
    fensterZuletzt[k] = jetzt;
    function tasten(e) {
      if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); if (!menueImFenster(e.currentTarget) && o.onSchliessen) o.onSchliessen(); return; }
      if (e.key !== "Tab") return;
      var l = Array.prototype.filter.call(e.currentTarget.querySelectorAll("a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])"), function (x) { return x.offsetParent !== null || x === document.activeElement; });
      if (!l.length) { e.preventDefault(); return; }
      var erst = l[0], letzt = l[l.length - 1];
      if (e.shiftKey && document.activeElement === erst) { e.preventDefault(); letzt.focus(); }
      else if (!e.shiftKey && document.activeElement === letzt) { e.preventDefault(); erst.focus(); }
    }
    var n = h("div", { class: "pb-modal-schleier", ref:function(n){n._pbZu=o.onSchliessen;}, "data-still": still ? "1" : null, onClick: function (e) { if (e.target === e.currentTarget && o.onSchliessen) o.onSchliessen(); } },
      h("div", { class: "pb-modal pb-fenster" + (o.klasse ? " " + o.klasse : ""), role: "dialog", "aria-modal": "true", "aria-labelledby": k + "-titel", "aria-describedby": o.beschreibung ? k + "-beschreibung" : null,
        "data-k": k, onClick: P.stopp, onKeydown: tasten, style: o.breite ? "width:min(" + o.breite + ", 100%)" : null },
        h("div", { class: "pb-modal-leiste" },
          h("h2", { class: "pb-label pb-fenster-titel", id: k + "-titel" }, o.icon ? icon(o.icon) : null, h("span", null, o.titel)),
          // Ohne onSchliessen lässt sich das Fenster nicht schließen (etwa solange ein Update installiert).
          o.onSchliessen ? h("button", { class: "btn btn-ghost btn-icon pb-iknopf", type: "button", title: P.t("b.schliessen"), "aria-label": P.t("b.schliessen"), "data-k": k + "-zu", onClick: o.onSchliessen }, icon("x")) : null),
        h("div", { class: "pb-modal-inhalt", "data-scroll": k + "-inhalt" },
          h("div", { class: "pb-modal-innen" }, o.beschreibung ? h("p", { class: "pb-fenster-text", id: k + "-beschreibung" }, o.beschreibung) : null, o.inhalt)),
        o.fuss ? h("div", { class: "pb-fenster-fuss" }, o.fuss) : null));
    modalAktionen(n,o);return n;
  }
  /** Die eine Rückfrage vor allem, was sich nicht mit „Rückgängig“ zurückholen lässt (Löschen ohne
   *  Papierkorb, Entfernen, Zurücksetzen, einen Schlüssel ersetzen). Ein Fenster (B.fenster) mit der
   *  Frage als Titel, einem Satz, was geschieht, und im Fuß genau dem einen Knopf, der es tut;
   *  abgebrochen wird mit Schließen, Esc oder einem Klick daneben. Der Fokus beginnt auf Schließen: Die
   *  Handlung braucht eine bewusste zweite Bewegung.
   *  o = {k, titel, text, knopf, onJa, onSchliessen, icon?, gefahr?, laeuft?, aus?, inhalt?, breite?, kJa?}
   *    gefahr   true: endgültig, nichts lässt sich zurückholen (roter Knopf); sonst folgenreich, aber
   *             heilbar (Knopf als Warnung)
   *    laeuft   die Handlung läuft: Knopf gesperrt, das Fenster bleibt
   *    inhalt   Knoten unter dem Satz (etwa ein Feld, das die Handlung braucht)
   *    aus      der Knopf ist gesperrt, bis die Eingabe im Inhalt steht
   *  Kennungen: Fenster k, Knopf kJa oder k + "-ja", Schließen k + "-zu". Was in den Papierkorb geht, fragt nicht:
   *  Dort genügt die Meldung mit „Rückgängig“. */
  function rueckfrage(o) {
    var ic = o.icon || (o.gefahr ? "trash" : "warning");
    return fenster({ k: o.k, klasse: "pb-rueckfrage", titel: o.titel, icon: ic, breite: o.breite || "520px", beschreibung: o.text, inhalt: o.inhalt || null,
      onSchliessen: function () { if (!o.laeuft && o.onSchliessen) o.onSchliessen(); },
      fuss: [knopf({ icon: o.laeuft ? "circle-notch" : ic, text: o.knopf, art: o.gefahr ? null : "warnung", gefahr: !!o.gefahr, klasse: o.gefahr ? "pb-gefahr" : null, k: o.kJa || o.k + "-ja", aus: !!o.laeuft || !!o.aus, onClick: o.onJa })] });
  }
  // Auch vor der asynchronen Fokusübergabe schließt Esc das oberste sichtbare Fenster.
  document.addEventListener("keydown",function(e){
    if((e.key!=="Escape"&&e.key!=="Tab")||e.defaultPrevented)return;
    var l=Array.from(document.querySelectorAll(".pb-modal-schleier,.pb-palette-schleier")).filter(function(n){return n.getBoundingClientRect().width>0;}),oben=l[l.length-1];
    if(!oben||!oben._pbZu)return;
    if(e.key==="Escape"){e.preventDefault();e.stopImmediatePropagation();if(!menueImFenster(oben))oben._pbZu();return;}
    var d=oben.querySelector('[role="dialog"]'),k=Array.from(d.querySelectorAll('button:not([disabled]),a[href],input:not([disabled]),textarea:not([disabled]),select:not([disabled]),[tabindex="0"]')).filter(function(n){return n.getBoundingClientRect().width>0;});
    if(!k.length)return;
    if(!d.contains(document.activeElement)||(!e.shiftKey&&document.activeElement===k[k.length-1])||(e.shiftKey&&document.activeElement===k[0])){e.preventDefault();(e.shiftKey?k[k.length-1]:k[0]).focus();}
  });

  /** Fokus nach dem nächsten Zeichnen auf das Element mit diesem data-k (Öffnen, Schließen). */
  function fokus(k) { P.danach(function () { var el = k && document.querySelector(P.auswahl("data-k", k)); if (el) el.focus(); }, true); }

  /** Anker in der vorhandenen Kontextspalte, mit stiller Nachführung beim Scrollen. */
  var ankerWahl = {};
  P.beiWegwechsel(function () { ankerWahl = {}; });
  function ankerNavigation(o) {
    var aktiv = o.aktiv || o.abschnitte[0].id;
    var nav = h("nav", { class: "pb-ankerliste", "aria-label": o.titel }, o.abschnitte.map(function (x) {
      return h("a", { class: "pb-anker-eintrag", href: "#" + x.id, "data-ankerziel": x.id, "data-k": "anker-" + x.id, "aria-current": x.id === aktiv ? "location" : null,
        onClick: function (e) {
          e.preventDefault(); ankerWahl[o.scroll] = x.id; markieren(x.id);
          function springen() {
            var ziel = document.getElementById(x.id);
            if (ziel) { ziel.scrollIntoView({ block: "start" }); var titel = ziel.querySelector("h2"); if (titel) { titel.tabIndex = -1; titel.focus({ preventScroll: true }); } }
          }
          if (breite() !== "desktop") { kontextSetzen(o.scroll, false); P.danach(springen); }
          else springen();
        } }, icon(x.icon), h("span", null, x.titel));
    }));
    function markieren(id) {
      aktiv = id; if (o.waehlen) o.waehlen(id);
      nav.querySelectorAll("[data-ankerziel]").forEach(function (a) { if (a.dataset.ankerziel === id) a.setAttribute("aria-current", "location"); else a.removeAttribute("aria-current"); });
    }
    P.danach(function () {
      var f = scroller(o.scroll);
      if (!f || !nav.isConnected) return;
      function nachfuehren() {
        var rahmen = f.getBoundingClientRect(), oben = rahmen.top, id = o.abschnitte[0].id;
        // Am unteren Rand passen oft mehrere kurze Abschnitte gleichzeitig ins Bild.
        // Solange die angesprungene Überschrift sichtbar ist, bleibt sie ausgewählt.
        var gewuenscht = ankerWahl[o.scroll], ziel = gewuenscht && document.getElementById(gewuenscht), titel = ziel && ziel.querySelector("h2");
        if (titel) { var r = titel.getBoundingClientRect(); if (r.bottom > oben && r.top < rahmen.bottom) { markieren(gewuenscht); return; } }
        delete ankerWahl[o.scroll];
        o.abschnitte.forEach(function (x) { var el = document.getElementById(x.id); if (el && el.getBoundingClientRect().top <= oben + 36) id = x.id; });
        if (f.scrollHeight > f.clientHeight + 2 && f.scrollTop + f.clientHeight >= f.scrollHeight - 2) id = o.abschnitte[o.abschnitte.length - 1].id;
        markieren(id);
      }
      f.addEventListener("scroll", nachfuehren, { passive: true });
      requestAnimationFrame(nachfuehren);
    });
    return nav;
  }

  /** Eine Kategorie als Label (ab Etappe 7 ohne eigene Farbe). */
  function begriffslabel(begriff, o) {
    o = o || {};
    return h(o.onClick ? "button" : "span", { class: "pb-begriffslabel" + (o.klasse ? " " + o.klasse : ""), type: o.onClick ? "button" : null, title: o.titel || begriff.name, onClick: o.onClick || null },
      o.icon ? icon(o.icon) : null, h("span", { class: "pb-begriffsname" }, o.text || begriff.name));
  }

  /** Schalter (role="switch"); aus: gesperrt, k: Kennung (data-k), etwa für P.fokusZurueck. */
  function schalter(an, onChange, name, aus, k) {
    return h("button", { class: "pb-schalter", type: "button", role: "switch", "aria-checked": String(!!an), "aria-label": name, "data-k": k || null, disabled: aus || null, onClick: function () { onChange(!an); } });
  }

  function laden(text) { return h("div", { class: "pb-laden", role: "status" }, icon("circle-notch"), text || P.t("b.laden")); }

  /* Skelett-Zeilen (Muster ab 0.25.0): Erst nach 300 ms sichtbar. Die Wartezeit läuft je Kennung ab
   * dem ersten Zeichnen; wird das Skelett eine Sekunde lang nicht mehr gebraucht, beginnt sie neu. */
  var skelettSeit = {};
  var SKELETT_MS = 300;
  function skelett(o) {
    o = o || {};
    var k = o.k || "skelett", jetzt = Date.now(), x = skelettSeit[k];
    if (!x || jetzt - x.zuletzt > 1000) x = skelettSeit[k] = { ab: jetzt, zuletzt: jetzt };
    x.zuletzt = jetzt;
    var sichtbar = jetzt - x.ab >= SKELETT_MS;
    // Nach 300 ms sichtbar machen, aber nur, wenn das Skelett dann noch dasteht: Sind die Daten schon da, wäre
    // es ein Neuaufbau ohne Änderung (er traf Messungen und Klicks der Abläufe mitten in der Bedienung).
    if (!sichtbar) setTimeout(function () { if (document.querySelector(".pb-skelett" + P.auswahl("data-k", k) + ":not([data-sichtbar])")) P.planen(); }, SKELETT_MS - (jetzt - x.ab) + 10);
    var n = Math.max(1, Math.min(12, o.zeilen || 4)), zeilen = [];
    for (var i = 0; i < n; i++) zeilen.push(h("div", { class: "pb-skelett-zeile" }, h("span", { class: "pb-skelett-punkt" }), h("span", { class: "pb-skelett-balken", style: "width:" + (80 - (i * 13) % 35) + "%" })));
    return h("div", { class: "pb-skelett", "data-k": k, "data-art": o.art || "liste", "data-sichtbar": sichtbar ? "1" : null, role: "status", "aria-busy": "true", "aria-label": P.t("b.laden") }, zeilen);
  }

  /** Das Menü „⋯“ einer Listenzeile („Weitere Aktionen“, Muster ab 0.25.0). Der Knopf hält den Klick
   *  an, damit die klickbare Zeile darunter nicht mitreagiert. */
  function zeilenMenue(o) {
    var id = "zeile:" + o.id, offen = istOffen(id), name = o.name || P.t("b.mehr");
    return menue({ id: id, name: name, breite: o.breite || "min(260px, calc(100vw - 32px))",
      knopf: h("button", { class: "btn btn-ghost btn-icon pb-iknopf pb-zeilen-mehr", type: "button", "data-k": o.k || "zeile-mehr-" + o.id, title: name, "aria-label": name,
        "aria-haspopup": "menu", "aria-expanded": String(offen), onClick: umschalten(id) }, icon("dots-three")),
      eintraege: (o.eintraege || []).map(function (e) { return e === "-" || !e ? e : Object.assign({}, e); }) });
  }

  /** Ehrlicher Zustand für Bereiche, die diese Fassung des Kerns noch nicht anbietet. */
  function nichtAngebunden(bereich) {
    return h("div", { class: "pb-hinweis", role: "status" }, icon("plugs"),
      h("span", null, h("b", null, P.t("b.nichtAngebunden")), " ", P.t("b.nichtAngebundenText", { bereich: bereich })));
  }
  /** Ein Fehler beim Laden: was nicht ging und, mit `erneut` (Funktion), der Knopf „Erneut versuchen“
   *  (Kennung k + "-erneut", Vorgabe "fehler-erneut"). B.jeNach reicht ihn für alles durch, was B.daten
   *  geladen hat; wer selbst lädt, gibt seine Ladefunktion mit. */
  function fehler(f, erneut, k) {
    return h("div", { class: "pb-hinweis pb-fehler", role: "alert", "data-k": k || null }, icon("warning-circle"), h("span", { class: "pb-fehler-text" }, fehlerText(f)),
      typeof erneut === "function" ? h("button", { class: "pb-hinweis-link pb-fehler-erneut", type: "button", "data-k": (k || "fehler") + "-erneut", onClick: function (e) { P.stopp(e); erneut(); } },
        P.t("b.erneut"), icon("arrow-clockwise", null, { class: "pb-hinweis-pfeil" })) : null);
  }

  // ------------------------------------------------------------ Benachrichtigung
  var toastTimer = 0;
  /** Kurze Meldung unten; `fehler` zeigt sie als Warnung (länger, mit anderem Symbol). */
  /** Kurze Meldung unten rechts. `rueckgaengig`: Funktion für den Knopf „Rückgängig“ oder (ab 0.19.0)
   *  eine benannte Aktion {text, onClick, k}, etwa „Öffnen“. */
  function toast(text, rueckgaengig, fehler) {
    clearTimeout(toastTimer);
    P.setze({ toast: { text: text, rueckgaengig: rueckgaengig || null, fehler: !!fehler } });
    toastTimer = setTimeout(function () { P.setze({ toast: null }); }, rueckgaengig || fehler ? 6000 : 3200);
  }
  /** Ein Fehler als Meldung: als Warnung (role=alert, länger sichtbar), nie mit dem Haken des Erfolgs. */
  function fehlerToast(f) { toast(typeof f === "string" ? f : fehlerText(f), null, true); }
  function toastKnoten() {
    var t = P.zustand.toast;
    if (!t) return null;
    var a = t.rueckgaengig, benannt = a && typeof a === "object";
    return h("div", { class: "pb-toast", role: t.fehler ? "alert" : "status", "data-fehler": t.fehler ? "1" : null }, icon(t.fehler ? "warning-circle" : "check-circle"), h("span", null, t.text),
      a ? h("button", { type: "button", "data-k": benannt ? a.k || null : null, onClick: function () { P.setze({ toast: null }); if (benannt) a.onClick(); else a(); } }, benannt ? a.text : P.t("b.rueckgaengig")) : null);
  }

  /** Das Publisher-Zeichen (Kreis mit Punkt), wie in bilder/symbol.svg. */
  function logo(groesse) {
    return h("svg", { viewBox: "0 0 100 100", width: groesse, height: groesse, "aria-hidden": "true" },
      h("rect", { width: "100", height: "100", rx: "23", fill: "#F6F4EE" }),
      h("path", { d: "M78.32 46.55A31 31 0 1 1 53.38 22.47", fill: "none", stroke: "#2F4A7C", "stroke-width": "9", "stroke-linecap": "round" }),
      h("circle", { cx: "78", cy: "21", r: "7.5", fill: "#B7822F" }));
  }

  // ------------------------------------------------------------ Hilfen
  /** Lesbarer Fehlertext. */
  function fehlerText(f) {
    if (!f) return P.t("b.fehler");
    if (Verbindung.nichtAngebunden(f)) return P.t("b.nichtAngebunden");
    return f.text || P.t("b.fehler");
  }
  /** Text in die Zwischenablage; Rückmeldung als Toast. `geheim` (der Wiederherstellungsschlüssel):
   *  Nach einer Minute leert die Oberfläche die Zwischenablage wieder ([geheimLeeren]), und der Toast
   *  sagt das. */
  function kopieren(text, meldung, geheim) {
    var weg = navigator.clipboard && navigator.clipboard.writeText ? navigator.clipboard.writeText(text) : Promise.reject();
    return weg.then(function () {
      if (geheim) setTimeout(function () { geheimLeeren(text); }, GEHEIM_BLEIBT);
      toast(meldung || P.t(geheim ? "b.kopiertGeheim" : "b.kopiert"));
    }, function () { toast(P.t("b.kopierenFehlt"), null, true); });
  }
  var GEHEIM_BLEIBT = 60000;
  /* Ein Geheimnis soll nicht in der Zwischenablage liegen bleiben, wo jedes Programm es lesen kann.
   * Steht es noch darin, wird sie geleert. Nachsehen darf die Oberfläche nur, wenn das Lesen schon
   * erlaubt ist; sonst fragte die Web-Engine den Betreiber danach (WebView2) oder zeigte „Einsetzen“
   * (WebKit). Dann wird die Zwischenablage ohne Nachsehen geleert. Beides geht nur, solange das
   * Fenster vorn ist; sonst beim nächsten Mal, wenn es wieder nach vorn kommt. Lehnt die Web-Engine das
   * Leeren ab, folgt der nächste Versuch nach zwei Sekunden oder schon beim nächsten Klick oder
   * Tastendruck (WebKit erlaubt es nur dann), bis es geklappt hat. Was der Verlauf der
   * Zwischenablage des Systems schon mitgenommen hat, erreicht die Oberfläche nicht
   * (docs/SICHERHEIT.md 13). */
  function geheimLeeren(text) {
    var ablage = navigator.clipboard;
    if (!ablage || !ablage.writeText) return;
    if (!document.hasFocus()) { window.addEventListener("focus", function () { geheimLeeren(text); }, { once: true }); return; }
    var nochmal = function () {
      var anlaesse = ["pointerdown", "keydown"], uhr = setTimeout(los, 2000);
      function los() {
        clearTimeout(uhr);
        anlaesse.forEach(function (a) { window.removeEventListener(a, los, true); });
        geheimLeeren(text);
      }
      anlaesse.forEach(function (a) { window.addEventListener(a, los, true); });
    };
    var leeren = function () { ablage.writeText("").catch(nochmal); };
    var erlaubt = navigator.permissions && navigator.permissions.query ? navigator.permissions.query({ name: "clipboard-read" }).then(function (r) { return r.state === "granted"; }) : Promise.resolve(false);
    erlaubt.catch(function () { return false; }).then(function (ja) {
      if (!ja || !ablage.readText) return leeren();
      ablage.readText().then(function (jetzt) { if (jetzt === text) leeren(); }, leeren);
    });
  }
  /** Text als Datei speichern (ohne Server, z. B. Wiederherstellungsschlüssel). */
  function alsDatei(name, text) {
    var blob = new Blob([text], { type: "text/plain;charset=utf-8" });
    var a = document.createElement("a");
    a.href = URL.createObjectURL(blob); a.download = name;
    document.body.appendChild(a); a.click(); a.remove();
    setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
  }

  // ------------------------------------------------------------ Daten laden
  /** Lädt einmal je Schlüssel und legt {status, wert, fehler} in P.zustand.daten ab. Je Schlüssel
   *  gilt nur die Antwort der jüngsten Anfrage (ab 0.4.0): Eine Auffrischung, die vor einer
   *  neueren abging und erst danach ankommt (etwa vor „Jetzt veröffentlichen“), überschreibt
   *  deren Stand nicht. Eine optionale Übernahmefunktion gleicht die gültige Antwort vor dem
   *  Eintragen in den Cache mit zwischenzeitlichen lokalen Änderungen ab. */
  var anfragen = {};
  /* Ab 0.8.3: Schlüssel mit veränderlichem Teil („bib-suche:…:<Begriff>“, „texte-oeff:<id>“) wachsen
   * sonst über die ganze Sitzung. Je Vorsilbe (bis zum ersten „:“) bleiben die zuletzt benutzten
   * DATEN_JE_VORSILBE Einträge (geprüft bei jedem neuen Schlüssel und jeder Antwort; was noch lädt,
   * bleibt); ältere lädt ein späterer Aufruf einfach neu. */
  var DATEN_JE_VORSILBE = 24, benutzt = {}, benutztZahl = 0;
  function aufraeumen(d, schluessel) {
    var i = schluessel.indexOf(":");
    if (i < 0) return;
    var vor = schluessel.slice(0, i + 1);
    var l = Object.keys(d).filter(function (k) { return k.indexOf(vor) === 0; });
    var weg = l.length - DATEN_JE_VORSILBE;
    if (weg <= 0) return;
    // Geschützte Einträge vor dem Abschneiden herausnehmen, sonst verbrauchen sie einen Löschplatz.
    l.filter(function (k) { return k !== schluessel && !(d[k] && d[k].status === "laedt"); })
      .sort(function (a, b) { return (benutzt[a] || 0) - (benutzt[b] || 0); })
      .slice(0, weg).forEach(function (k) { delete d[k]; delete benutzt[k]; });
  }
  function daten(schluessel, befehl, argumente, neu, uebernehmen) {
    var d = P.zustand.daten || (P.zustand.daten = {});
    var e = d[schluessel];
    benutzt[schluessel] = ++benutztZahl;
    if (e && !neu) return e;
    if (!e) aufraeumen(d, schluessel);
    var nr = anfragen[schluessel] = (anfragen[schluessel] || 0) + 1;
    var gilt = function () { return anfragen[schluessel] === nr; };
    d[schluessel] = e && neu ? Object.assign({}, e, { laeuft: true }) : { status: "laedt" };
    Verbindung.befehl(befehl, argumente || {}).then(function (w) {
      if (!gilt()) return;
      d[schluessel] = { status: "ok", wert: uebernehmen ? uebernehmen(w) : w };
      aufraeumen(d, schluessel);
      P.planen();
    }, function (f) {
      if (!gilt()) return;
      d[schluessel] = { status: Verbindung.nichtAngebunden(f) ? "fehlt" : "fehler", fehler: f, schluessel: schluessel };
      aufraeumen(d, schluessel);
      P.planen();
    });
    return d[schluessel];
  }
  /** Nur die jüngste Anfrage je Schlüssel zählt (ab 0.8.3 für alle Suchen mit Eingabe): Das
   *  Versprechen erfüllt sich nur, wenn danach keine neuere Anfrage unter diesem Schlüssel abging.
   *  Eine verspätete Antwort auf einen älteren Suchbegriff verfällt still, statt die Treffer zum
   *  aktuellen Begriff zu überschreiben. B.juengste("wa-ziele", Verbindung.befehl(…)).then(…) */
  var juengsteNr = {};
  function juengste(schluessel, versprechen) {
    var nr = juengsteNr[schluessel] = (juengsteNr[schluessel] || 0) + 1;
    return new Promise(function (ja, nein) {
      versprechen.then(function (w) { if (juengsteNr[schluessel] === nr) ja(w); }, function (f) { if (juengsteNr[schluessel] === nr) nein(f); });
    });
  }
  function neuLaden(schluessel) { var d = P.zustand.daten || {}; delete d[schluessel]; P.planen(); }
  /** Je nach Ladezustand: Laden-Anzeige (mit o.skelett: Skelett-Zeilen), Hinweis, Fehler oder der
   *  gebaute Inhalt. Der Fehler bietet „Erneut versuchen“: für Daten aus B.daten lädt es denselben
   *  Schlüssel neu, sonst ruft es o.erneut. */
  function jeNach(e, bereich, bau, o) {
    if (!e || e.status === "laedt") return o && o.skelett ? skelett({ zeilen: o.skelett, k: o.k || null, art: o.art || null }) : laden();
    if (e.status === "fehlt") return nichtAngebunden(bereich);
    if (e.status === "fehler") return fehler(e.fehler, (o && o.erneut) || (e.schluessel ? function () { neuLaden(e.schluessel); } : null));
    return bau(e.wert);
  }
  /** Name einer Sprache in der Sprache der Oberfläche, etwa für die Hauptsprache der Website. */
  function sprachName(code) { return P.SPRACHEN.indexOf(code) >= 0 ? P.t("b.sprache_" + code) : String(code || "").toUpperCase(); }

  P.texte("b", {
    de: { mehr: "Weitere Aktionen", werkzeuge: "Werkzeuge", kontext: "Begleitendes", kontextAuf: "{x} einblenden", kontextZu: "{x} ausblenden", leisteRechtsAuf: "Rechte Seitenleiste ausklappen", leisteRechtsZu: "Rechte Seitenleiste einklappen", vollbild: "Vollbild", vollbildAus: "Vollbild beenden", mehrAuf: "{x}: mehr zeigen", wenigerZu: "{x}: weniger zeigen",
      aktionen: "Aktionen", reiter: "Ansichten", schliessen: "Schließen", laden: "Wird geladen …", rueckgaengig: "Rückgängig", erneut: "Erneut versuchen", fehler: "Etwas ist schiefgegangen.", nichtAngebunden: "Noch nicht verfügbar.", nichtAngebundenText: "{bereich} gibt es in dieser Fassung von Publisher noch nicht. Ein Update kann den Bereich bringen: Einstellungen › Updates.", kopiert: "In die Zwischenablage kopiert.", kopiertGeheim: "Kopiert. In einer Minute leert Publisher die Zwischenablage wieder.", kopierenFehlt: "Kopieren war nicht möglich.",
      auswahl: "Auswahl", sprache_de: "Deutsch", sprache_en: "Englisch", sprache_fr: "Französisch", sprache_es: "Spanisch" },
    en: { mehr: "More actions", werkzeuge: "Tools", kontext: "Details", kontextAuf: "Show {x}", kontextZu: "Hide {x}", leisteRechtsAuf: "Expand right sidebar", leisteRechtsZu: "Collapse right sidebar", vollbild: "Full screen", vollbildAus: "Exit full screen", mehrAuf: "{x}: show more", wenigerZu: "{x}: show less",
      aktionen: "Actions", reiter: "Views", schliessen: "Close", laden: "Loading …", rueckgaengig: "Undo", erneut: "Try again", fehler: "Something went wrong.", nichtAngebunden: "Not available yet.", nichtAngebundenText: "{bereich} is not available in this version of Publisher yet. An update may add it: Settings › Updates.", kopiert: "Copied to the clipboard.", kopiertGeheim: "Copied. Publisher will clear the clipboard again in one minute.", kopierenFehlt: "Copying was not possible.",
      auswahl: "Selection", sprache_de: "German", sprache_en: "English", sprache_fr: "French", sprache_es: "Spanish" },
    fr: { mehr: "Plus d’actions", werkzeuge: "Outils", kontext: "Compléments", kontextAuf: "Afficher {x}", kontextZu: "Masquer {x}", leisteRechtsAuf: "Développer la barre latérale droite", leisteRechtsZu: "Réduire la barre latérale droite", vollbild: "Plein écran", vollbildAus: "Quitter le plein écran", mehrAuf: "{x} : afficher plus", wenigerZu: "{x} : afficher moins",
      aktionen: "Actions", reiter: "Vues", schliessen: "Fermer", laden: "Chargement …", rueckgaengig: "Annuler", erneut: "Réessayer", fehler: "Une erreur est survenue.", nichtAngebunden: "Pas encore disponible.", nichtAngebundenText: "{bereich} n’existe pas encore dans cette version de Publisher. Une mise à jour peut l’apporter : Paramètres › Mises à jour.", kopiert: "Copié dans le presse-papiers.", kopiertGeheim: "Copié. Dans une minute, Publisher videra à nouveau le presse-papiers.", kopierenFehlt: "La copie n’a pas été possible.",
      auswahl: "Sélection", sprache_de: "Allemand", sprache_en: "Anglais", sprache_fr: "Français", sprache_es: "Espagnol" },
    es: { mehr: "Más acciones", werkzeuge: "Herramientas", kontext: "Complementos", kontextAuf: "Mostrar {x}", kontextZu: "Ocultar {x}", leisteRechtsAuf: "Expandir barra lateral derecha", leisteRechtsZu: "Contraer barra lateral derecha", vollbild: "Pantalla completa", vollbildAus: "Salir de pantalla completa", mehrAuf: "{x}: mostrar más", wenigerZu: "{x}: mostrar menos",
      aktionen: "Acciones", reiter: "Vistas", schliessen: "Cerrar", laden: "Cargando …", rueckgaengig: "Deshacer", erneut: "Reintentar", fehler: "Algo ha salido mal.", nichtAngebunden: "Aún no disponible.", nichtAngebundenText: "{bereich} todavía no existe en esta versión de Publisher. Una actualización puede añadirlo: Ajustes › Actualizaciones.", kopiert: "Copiado al portapapeles.", kopiertGeheim: "Copiado. Dentro de un minuto, Publisher vaciará de nuevo el portapapeles.", kopierenFehlt: "No se pudo copiar.",
      auswahl: "Selección", sprache_de: "Alemán", sprache_en: "Inglés", sprache_fr: "Francés", sprache_es: "Español" }
  });

  return {
    zaehler: zaehler, knopf: knopf, iknopf: iknopf,
    seite: seite, rechteLeiste: rechteLeiste, breite: breite, chevron: chevron, werkzeug: werkzeug, umschalter: umschalter, tabelle: tabelle, zelle: zelle, einstellung: einstellung, hinweis: hinweis, aktionKnopf: aktionKnopf,
    scroller: scroller, check: check, segment: segment,
    kontextOeffnen: function (schl) { kontextSetzen(schl, true); },
    // Schließt eine Kontextspalte oder rechte Seitenleiste ohne Neuzeichnen und Fokus (das tut, wer ruft).
    kontextSchliessen: function (schl) { if (breite() === "desktop") merk("publisher.kontext." + schl, "0"); else kontextFlaeche[schl] = false; },
    istOffen: istOffen, umschalten: umschalten, schliessen: schliessen, menue: menue, schwebe: schwebe, dialog: dialog, fenster: fenster, rueckfrage: rueckfrage, fokus: fokus,
    begriffslabel: begriffslabel, ankerNavigation: ankerNavigation, schalter: schalter, leer: leer, laden: laden, skelett: skelett, zeilenMenue: zeilenMenue, nichtAngebunden: nichtAngebunden, fehler: fehler,
    toast: toast, fehlerToast: fehlerToast, toastKnoten: toastKnoten, daten: daten, juengste: juengste, neuLaden: neuLaden, jeNach: jeNach,
    verankern: flaecheOeffnen, sprachName: sprachName, platzieren: platzieren, fehlerText: fehlerText, kopieren: kopieren, alsDatei: alsDatei, logo: logo
  };
})();
