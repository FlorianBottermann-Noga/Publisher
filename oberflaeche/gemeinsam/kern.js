/* Publisher: kleiner Darstellungskern ohne Bundler.
 *
 * Die Oberfläche wird bei jeder Zustandsänderung vollständig neu aufgebaut
 * (einmal je Animationsbild). Das hält die Seiten einfach und deckungsgleich
 * mit dem Design, dessen Vorlagen ebenfalls aus dem Zustand abgeleitet sind.
 * Was einen Neuaufbau nicht übersteht (der Editor, ein geöffnetes Eingabefeld
 * mitten im Tippen), bleibt über `P.bleibend` bzw. Fokus- und
 * Scroll-Wiederherstellung erhalten. Ein langer Inhalt (das Blatt des Editors)
 * bleibt mit `P.halten` sogar im Dokument stehen: Ein Neuaufbau tauscht dann
 * nur, was sich rundherum geändert hat.
 *
 * Seiten melden sich mit `P.seite(name, {...})` an, ihre Texte mit
 * `P.texte(bereich, {de, en, fr, es})`. Die Höflichkeitsform (Sie, vous, usted) liefert
 * `P.texteFoermlich({de, fr, es})` je vollem Schlüssel; sie gilt, solange `P.zustand.anrede` „sie“ ist.
 *
 * Liegt unter /admin/gemeinsam/ und enthält nichts, was nur eine Seite kennt. */
window.P = (function () {
  "use strict";

  // ------------------------------------------------------------ Elemente
  var SVG = "http://www.w3.org/2000/svg";
  var SVG_TAGS = { svg: 1, path: 1, circle: 1, rect: 1, g: 1, line: 1, polyline: 1, polygon: 1, defs: 1, symbol: 1, use: 1, text: 1, ellipse: 1 };

  /* Ein Stil als Text kommt nur aus dem Code der Seiten. Ein Stil als Objekt setzt h() Angabe für
   * Angabe mit el.style.setProperty: Ein Wert aus Daten (eine Farbe, eine Breite) bleibt so ein
   * Wert, aus „red;background:url(…)“ wird keine zweite Angabe, der Browser verwirft ihn. */
  function stilSetzen(el, s) {
    if (typeof s === "string") { if (s) el.setAttribute("style", s); return; }
    for (var k in s) {
      if (s[k] == null || s[k] === false) continue;
      var name = k.slice(0, 2) === "--" ? k : k.replace(/[A-Z]/g, function (c) { return "-" + c.toLowerCase(); });
      el.style.setProperty(name, String(s[k]));
    }
  }
  /** Eine Farbe aus Daten (Ordner, Begriff, Farbschema) als #rrggbb, sonst null. Nur so geprüft
   *  wird sie Teil eines Stils. */
  function farbe(x) { return typeof x === "string" && /^#[0-9a-f]{6}$/i.test(x) ? x.toLowerCase() : null; }
  /** Ein Selektor [name="wert"] mit einem Wert aus Daten, maskiert mit CSS.escape. Ein Name wie
   *  `x"]` sprengte sonst den Selektor, und querySelector bräche das Zeichnen ab. */
  function auswahl(name, wert) { return "[" + name + '="' + CSS.escape(String(wert)) + '"]'; }

  /* Adressen in href, src und action: erlaubt sind die eigene Herkunft (auch relativ und #…), die
   * Herkünfte aus P.herkunftErlauben (die Vorschau) und für Bilder data: und blob:. Alles andere
   * (javascript:, data: als Seite, fremde Server) setzt h() nicht, damit ein Wert aus Daten nie
   * Code oder ein Ziel außerhalb der Werkstatt wird. Richtlinie und Hülle sperren das ein zweites
   * Mal; diese Prüfung meldet den Fehler dort, wo er entsteht. */
  var ADRESSEN = { href: 1, src: 1, action: 1, formaction: 1, poster: 1, "xlink:href": 1 };
  var herkuenfte = {};
  function herkunftVon(u) { return u.protocol + "//" + u.host; }
  function herkunftErlauben(basis) {
    var u;
    try { u = new URL(basis); } catch (e) { return; }
    if (u.host && /^(https?|vorschau):$/.test(u.protocol)) herkuenfte[herkunftVon(u)] = true;
  }
  function adresseErlaubt(tag, v) {
    var u;
    try { u = new URL(String(v), location.href); } catch (e) { return false; }
    if (u.host && (herkunftVon(u) === herkunftVon(location) || herkuenfte[herkunftVon(u)])) return true;
    return tag === "img" && (u.protocol === "data:" || u.protocol === "blob:");
  }

  /* Hörer aus h() stehen in einer Tabelle am Element, angemeldet ist je Ereignis nur der Verteiler. So
   * kann ein Element, das im Dokument bleibt (`halten`), die Hörer seines Nachfolgers übernehmen. */
  function verteilen(e) { var f = this._pbHoerer && this._pbHoerer[e.type]; return f ? f.call(this, e) : undefined; }
  function hoeren(el, typ, f) {
    var l = el._pbHoerer || (el._pbHoerer = {});
    if (!(typ in l)) el.addEventListener(typ, verteilen);
    l[typ] = f;
  }

  /** h("div", {class, style, onClick, ...}, kinder…). Kinder dürfen Listen,
   *  Texte, Zahlen, Knoten oder leer (null/false) sein. Ereignisse (on…) nur als Funktion,
   *  Adressen nur nach `adresseErlaubt`; HTML als Text setzt h() nie. */
  function h(tag, attr) {
    var el = SVG_TAGS[tag] ? document.createElementNS(SVG, tag) : document.createElement(tag);
    if (attr) {
      for (var k in attr) {
        var v = attr[k];
        if (v == null || v === false) continue;
        if (k === "style") stilSetzen(el, v);
        else if (k === "class") el.setAttribute("class", v);
        else if (k === "ref") v(el);
        else if (k === "value" && (tag === "input" || tag === "textarea" || tag === "select")) el.value = v;
        else if (k === "checked") el.checked = !!v;
        else if (/^on/i.test(k)) {
          if (typeof v === "function") hoeren(el, k.slice(2).toLowerCase(), v);
          else console.error("P.h: " + k + " an <" + tag + "> ist keine Funktion");
        }
        else if (ADRESSEN[k.toLowerCase()] && !adresseErlaubt(tag, v)) console.error("P.h: " + k + " an <" + tag + "> verworfen (nicht erlaubte Adresse)");
        else if (v === true) el.setAttribute(k, "");
        else el.setAttribute(k, String(v));
      }
    }
    for (var i = 2; i < arguments.length; i++) anhaengen(el, arguments[i]);
    if (tag === "select" && window.P && P.auswahlEinrichten) P.auswahlEinrichten(el);
    return el;
  }
  function anhaengen(el, k) {
    if (k == null || k === false || k === true) return;
    if (Array.isArray(k)) { for (var i = 0; i < k.length; i++) anhaengen(el, k[i]); return; }
    if (k instanceof Node) { el.appendChild(k); return; }
    el.appendChild(document.createTextNode(String(k)));
  }

  /** Ein Symbol aus dem eigenen Satz (gemeinsam/symbole.js, Stil von SlowAutomatics Alias): ein
   *  <i class="pb-symbol sym-NAME"> mit einem <svg>, gebaut mit h() aus den Teilen der Zeichnung.
   *  attr.class ergänzt die Klassen, attr.kraeftig setzt den kräftigen Strich (Haken, Pfeile zum
   *  Aufklappen). Ein unbekannter Name zeichnet nichts und meldet sich in der Konsole. */
  function icon(name, stil, attr) {
    var a = Object.assign({ "aria-hidden": "true" }, attr || {});
    a.class = "pb-symbol sym-" + name + (a.kraeftig ? " pb-symbol-kraeftig" : "") + (a.class ? " " + a.class : "");
    delete a.kraeftig;
    if (stil) a.style = stil;
    return h("i", a, symbolSvg(name));
  }
  function symbolSvg(name) {
    var S = window.PublisherSymbole, z = S && S.hat(name) ? S.Z[name] : null;
    if (!z) { console.error("Symbol fehlt: " + name); z = []; }
    return h("svg", { viewBox: "0 0 24 24", focusable: "false" }, z.map(symbolTeil));
  }
  function symbolTeil(x) {
    if (typeof x === "string") return h("path", { d: x });
    if (x[0] === "c") return h("circle", { cx: x[1], cy: x[2], r: x[3] });
    if (x[0] === "d") return h("circle", { class: "fill", cx: x[1], cy: x[2], r: x[3] });
    return h("rect", { x: x[1], y: x[2], width: x[3], height: x[4], rx: x[5], transform: x[6] || null });
  }

  // ------------------------------------------------------------ Texte
  var SPRACHEN = ["de", "en", "fr", "es"];
  var woerter = { de: {}, en: {}, fr: {}, es: {} };
  // Die Höflichkeitsform je Sprache, nach vollem Schlüssel („bereich.schluessel“); nur, wo sie anders lautet.
  var foermlich = { de: {}, en: {}, fr: {}, es: {} };
  function texte(bereich, je) {
    SPRACHEN.forEach(function (s) {
      var q = je[s] || {};
      for (var k in q) woerter[s][bereich + "." + k] = q[k];
    });
  }
  /** Texte in der Höflichkeitsform: {de: {"bereich.schluessel": Text}, fr: {…}, es: {…}}. */
  function texteFoermlich(je) {
    SPRACHEN.forEach(function (s) {
      var q = je[s] || {};
      for (var k in q) foermlich[s][k] = q[k];
    });
  }
  // Wörter der vertrauten Anrede je Sprache (als ganze Wörter); Englisch kennt keine.
  var DUZEN = { de: /(^|[^\p{L}])(du|dich|dir|dein|deine|deinen|deinem|deiner|deines)(?=$|[^\p{L}])/iu,
    fr: /(^|[^\p{L}])(tu|te|toi|ton|ta|tes|t’|t')(?=$|[^\p{L}])/iu, es: /(^|[^\p{L}])(tú|tu|tus|te|ti|contigo)(?=$|[^\p{L}])/iu };
  /** Für die Prüfung (AGENTS.md › Anrede mitführen): Schlüssel der Höflichkeitsform ohne Text der
   *  Oberfläche („alt:sprache:schluessel“) und Texte mit vertrauter Anrede ohne Höflichkeitsform
   *  („fehlt:sprache:schluessel“). Leer, wenn beide Formen zusammenpassen. */
  function anredeLuecken() {
    var l = [];
    SPRACHEN.forEach(function (s) {
      for (var k in foermlich[s]) if (woerter[s][k] == null) l.push("alt:" + s + ":" + k);
      if (DUZEN[s]) for (var w in woerter[s]) if (typeof woerter[s][w] === "string" && foermlich[s][w] == null && DUZEN[s].test(woerter[s][w])) l.push("fehlt:" + s + ":" + w);
    });
    return l;
  }
  function sprache() { return zustand.sprache || "de"; }
  /** t("bereich.schluessel", {n: 3}). Fehlt eine Übersetzung, gilt Deutsch. Mit der Anrede „sie“ gilt
   *  zuerst die Höflichkeitsform der Sprache (P.texteFoermlich), sonst die vertraute. */
  function t(schluessel, werte) {
    var sp = sprache(), sie = zustand.anrede === "sie";
    var s = sie ? foermlich[sp][schluessel] : null;
    if (s == null) s = woerter[sp][schluessel];
    if (s == null && sie) s = foermlich.de[schluessel];
    if (s == null) s = woerter.de[schluessel];
    if (s == null) return schluessel;
    if (typeof s === "function") return s(werte || {});
    if (werte) s = s.replace(/\{(\w+)\}/g, function (_, n) { return werte[n] != null ? werte[n] : ""; });
    return s;
  }

  /** Alle Fassungen (vier Sprachen) der Texte, deren deutsche Fassung in `deutsch` steht, als
   *  Menge. Für Knöpfe ohne ausdrückliche Art (B.dialog), damit fr/es dieselbe Gestalt bekommen. */
  function gleichbedeutend(deutsch) {
    var aus = {};
    for (var k in woerter.de) if (deutsch.indexOf(woerter.de[k]) >= 0) SPRACHEN.forEach(function (s) { var v = woerter[s][k]; if (typeof v === "string") aus[v] = true; });
    deutsch.forEach(function (w) { aus[w] = true; });
    return aus;
  }

  // ------------------------------------------------------------ Zustand
  var zustand = {};
  var geplant = false;
  var bedienung = null, zeichnenWartet = false;
  var nachBedienungWartet = new Set(), bedienungsRahmen = 0;
  function bedienungBeenden(stand) {
    if (stand && bedienung !== stand) return;
    bedienung = null;
    if (zeichnenWartet) { zeichnenWartet = false; planen(); }
    if (nachBedienungWartet.size && !bedienungsRahmen) bedienungsRahmen = requestAnimationFrame(function () {
      bedienungsRahmen = 0;
      if (bedienung) return;
      var l = Array.from(nachBedienungWartet); nachBedienungWartet.clear();
      l.forEach(function (f) { f(); });
    });
  }
  /** Auch eigenständige Dialoge dürfen ein gedrücktes Klickziel erst nach dessen Aktion ersetzen. */
  function nachBedienung(f) {
    if (bedienung) nachBedienungWartet.add(f);
    else { nachBedienungWartet.delete(f); f(); }
  }
  // Ein Neuaufbau zwischen Drücken und Loslassen entfernt das Klickziel. Daten dürfen sich
  // währenddessen ändern; gezeichnet wird nach dem Klick. Ziehvorgänge bleiben unmittelbar.
  document.addEventListener("pointerdown", function (e) {
    if (!wurzel || e.button !== 0 || e.isPrimary === false) return;
    var stand = bedienung = { id: e.pointerId };
    Promise.resolve().then(function () {
      if ((e.pointerType !== "touch" || e.defaultPrevented) && e.target.hasPointerCapture && e.target.hasPointerCapture(e.pointerId)) bedienungBeenden(stand);
    });
  }, true);
  // Die Leertaste löst Knöpfe, Kästchen, Optionsfelder und Zusammenfassungen erst beim Loslassen
  // aus, und nur am Knoten, der auch das Drücken bekam (ab 0.26.0 auch Kästchen und Co.; vorher ging
  // ein Häkchen verloren, wenn die Seite genau dazwischen neu zeichnete).
  var LEERTASTE_ZIELE = "button, [role='button'], summary, input[type='checkbox'], input[type='radio']";
  document.addEventListener("keydown", function (e) {
    if (e.key === " " && !e.repeat && e.target.closest && e.target.closest(LEERTASTE_ZIELE)) bedienung = { taste: true };
  }, true);
  function freigabePlanen(e) {
    var stand = bedienung;
    if (!stand || (e.type === "keyup" ? !stand.taste || e.key !== " " : stand.id !== e.pointerId)) return;
    setTimeout(function () { bedienungBeenden(stand); }, 120);
  }
  document.addEventListener("pointerup", freigabePlanen, true);
  document.addEventListener("keyup", freigabePlanen, true);
  document.addEventListener("click", function () { bedienungBeenden(); }, true);
  document.addEventListener("pointercancel", function () { bedienungBeenden(); }, true);
  document.addEventListener("dragstart", function () { bedienungBeenden(); }, true);
  window.addEventListener("blur", function () { bedienungBeenden(); });
  function setze(teil) {
    if (typeof teil === "function") teil = teil(zustand);
    if (teil) Object.assign(zustand, teil);
    planen();
  }
  function planen() {
    if (geplant) return;
    geplant = true;
    requestAnimationFrame(function () { geplant = false; if (bedienung) { zeichnenWartet = true; return; } zeichnen(); });
  }

  // ------------------------------------------------------------ Seiten und Wege
  var seiten = {};
  function seite(name, def) { seiten[name] = def; }

  /* Wege sind im Backend Pfade unter /admin/ (/admin/schreibwerkstatt/texte/t1,
   * /admin/einstellungen/sprache) und laufen über die History-API; der Kern
   * liefert für jeden solchen Pfad dieselbe Seite aus (src/oberflaeche.rs). Ohne
   * `basis` (P.start) bleibt es beim Anker. Die Startseite (`start`, Vorgabe
   * „website“: die Übersicht) liegt unter der Basis selbst. */
  var basis = null, startseite = "website";
  var wegHoerer = [];

  // ------------------------------------------------------------ Verlauf (ab 1.0.0)
  /* „Zurück“ und „Vor“ im Kopf (rahmen.js) brauchen den Stand im Verlauf des Fensters: Jeder Eintrag,
   * den die App anlegt, trägt seine Nummer (history.state.pbNr), die höchste der Sitzung steht in
   * sessionStorage. Zurück geht es bis zum ersten Eintrag der App, vor bis zum letzten angelegten;
   * ein neuer Weg nach einem Zurück schneidet, wie im Browser, das Vor ab. */
  var verlaufNr = 0, verlaufMax = 0;
  function verlaufMerken() { try { sessionStorage.setItem("publisher.verlauf", String(verlaufMax)); } catch (e) {} }
  function verlaufGemerkt() { try { return +sessionStorage.getItem("publisher.verlauf") || 0; } catch (e) { return 0; } }
  function nrVon(st) { return st && typeof st.pbNr === "number" ? st.pbNr : null; }
  function schieben(url) { verlaufNr += 1; verlaufMax = verlaufNr; verlaufMerken(); history.pushState({ pbNr: verlaufNr }, "", url); }
  function ersetzen(url) { history.replaceState({ pbNr: verlaufNr }, "", url); }
  /** Ein Eintrag ohne Nummer (eine Sprungmarke über location.hash) bekommt die nächste. */
  function verlaufNachtragen() {
    var n = nrVon(history.state);
    if (n != null) { verlaufNr = n; return; }
    verlaufNr += 1; verlaufMax = verlaufNr; verlaufMerken(); ersetzen(location.href);
  }
  var verlauf = {
    zurueck: function () { return verlaufNr > 0; },
    vor: function () { return verlaufNr < verlaufMax; }
  };

  function teileLesen(roh) {
    return roh.split("/").filter(Boolean).map(function (x) { try { return decodeURIComponent(x); } catch (e) { return x; } });
  }
  /* Ab 0.25.0 (docs/ENTWURF-0.25.0.md § 3): Eine Tabelle ordnet Adressen den Seiten zu (P.wege, aus dem
   * Navigationsregister navigation.js). Ein Eintrag {pfad, seite, teile?, rest?}:
   * /admin/<pfad>[/<Rest…>] ist die Seite `seite` mit den Teilen `teile` und dem Rest dahinter; mit
   * `rest` gehört ein Weg mit Rest der Seite `rest` (Alle Texte und ein Text darin). Eine Seite mit
   * Eintrag ist unter ihrem bloßen Namen nicht erreichbar. Ohne Eintrag gilt /admin/<Seite>/<Teil…>. */
  var wegTabelle = [], gemappt = {};
  function wege(l) {
    wegTabelle = (l || []).map(function (e) { return Object.assign({ stuecke: e.pfad.split("/"), teile: [] }, e); })
      .sort(function (a, b) { return b.stuecke.length - a.stuecke.length; });
    gemappt = {};
    wegTabelle.forEach(function (e) { gemappt[e.seite] = true; if (e.rest) gemappt[e.rest] = true; });
  }
  function eintragFuer(teile) {
    return wegTabelle.find(function (e) { return e.stuecke.every(function (s, i) { return teile[i] === s; }); }) || null;
  }
  /** /admin/, /admin/schreibwerkstatt/texte/t1, /admin/einstellungen/sprache … */
  function wegLesen() {
    var roh = basis
      ? (location.pathname.indexOf(basis) === 0 ? location.pathname.slice(basis.length) : "")
      : (location.hash || "").replace(/^#\/?/, "");
    var teile = teileLesen(roh);
    var e = basis ? eintragFuer(teile) : null;
    if (e) {
      var rest = teile.slice(e.stuecke.length);
      if (rest.length && e.rest) return { name: e.rest, teile: rest };
      return { name: e.seite, teile: e.teile.concat(rest) };
    }
    // Eine Seite mit eigener Adresse gibt es unter ihrem Namen nicht (unbekannt: die Startseite).
    if (basis && teile[0] && gemappt[teile[0]]) return { name: "", teile: [] };
    return { name: teile[0] || startseite, teile: teile.slice(1) };
  }
  /** Ein Abschnitt der Adresse; Punkte kodiert, damit kein Weg nach einer
   *  Datei aussieht (der Kern unterscheidet Seitenwege an der Dateiendung). */
  function abschnitt(x) { return encodeURIComponent(String(x)).replace(/\./g, "%2E"); }
  /** Die Adresse eines Wegs: P.adresse("text", id) → /admin/schreibwerkstatt/texte/<id>. Die Startseite
   *  liegt unter der Basis selbst. Ein letzter Teil, der mit „#“ beginnt, ist die Sprungmarke
   *  (P.adresse("nutzungsbedingungen", "#<abschnitt>")). */
  function adresse(name) {
    var rest = Array.prototype.slice.call(arguments, 1).filter(function (x) { return x != null && x !== ""; });
    var marke = rest.length && typeof rest[rest.length - 1] === "string" && rest[rest.length - 1].charAt(0) === "#" ? rest.pop() : "";
    if (basis && gemappt[name]) {
      // Der genaueste Eintrag: die Seite selbst mit den meisten passenden festen Teilen, sonst die
      // Seite als Rest eines Eintrags.
      var best = null;
      wegTabelle.forEach(function (e) {
        if (e.seite !== name || !e.teile.every(function (x, i) { return String(rest[i]) === x; })) return;
        if (!best || e.teile.length > best.teile.length) best = e;
      });
      var ziel = best ? best.stuecke.concat(rest.slice(best.teile.length)) : null;
      if (!best) {
        var r = wegTabelle.find(function (e) { return e.rest === name; });
        if (r) ziel = r.stuecke.concat(rest);
      }
      if (ziel) return basis + ziel.map(abschnitt).join("/") + marke;
    }
    var teile = [name].concat(rest).filter(function (x) { return x != null && x !== ""; });
    if (!basis) return "#/" + teile.map(abschnitt).join("/");
    if (teile.length === 1 && teile[0] === startseite) return basis + marke;
    return basis + teile.map(abschnitt).join("/") + marke;
  }
  function navigiere() {
    var ziel = adresse.apply(null, arguments);
    if (!basis) {
      if (location.hash === ziel) { wegAenderung(); return; }
      location.hash = ziel;
      return;
    }
    if (location.pathname + location.hash !== ziel) schieben(ziel);
    wegAenderung();
  }
  /** Wird bei jedem Wegwechsel gerufen, bevor die neue Seite betreten wird
   *  (z. B. um Ungespeichertes der alten Seite abzuschicken). */
  function beiWegwechsel(f) { wegHoerer.push(f); }
  /** Eine unbekannte Seite führt auf die Startseite, statt leer zu bleiben. */
  function erreichbar(name) { return !!seiten[name]; }
  /** Eine Seite kann einen Weg umleiten (`umleiten(weg)` → anderer Weg als [Seite, Teil…] oder
   *  null), etwa alte Lesezeichen auf entfallene Teile. So führt kein Lesezeichen auf eine leere
   *  Seite. */
  function umleitung(w) { var d = seiten[w.name]; return d && d.umleiten ? d.umleiten(w) : null; }
  function wegAenderung() {
    wegHoerer.forEach(function (f) { try { f(); } catch (e) { console.error(e); } });
    var w = wegLesen();
    var s = erreichbar(w.name) ? w : { name: startseite, teile: [] };
    var u = s === w ? umleitung(s) : null;
    if (u) {
      s = { name: u[0], teile: u.slice(1) };
      if (history.replaceState) ersetzen(adresse.apply(null, u));
    }
    var alt = zustand.weg;
    zustand.weg = s;
    zustand.offen = null; // offene Menüs und Fenster schließen beim Seitenwechsel
    if (!alt || alt.name !== s.name) {
      var d = seiten[s.name];
      if (d && d.betreten) d.betreten(s);
    } else {
      var d2 = seiten[s.name];
      if (d2 && d2.wechsel) d2.wechsel(s);
    }
    planen();
  }

  // ------------------------------------------------------------ bleibende Knoten
  var bleibende = {};
  var genutzt = {};
  /** Ein Knoten, der den Neuaufbau übersteht (z. B. der Editor). */
  function bleibend(schluessel, erzeugen) {
    if (!bleibende[schluessel] && !erzeugen) return null;
    genutzt[schluessel] = true;
    if (!bleibende[schluessel]) { bleibende[schluessel] = erzeugen(); bleibende[schluessel]._pbBleibt = true; }
    return bleibende[schluessel];
  }

  // ------------------------------------------------------------ Ein Behälter, der im Dokument bleibt
  /* Ein Neuaufbau tauscht sonst alles aus. Bei einem langen Text hieße das: Die Engine setzt jeden Absatz neu,
   * bei jedem Menü und jedem Absatzwechsel, und das Feld mit der Schreibmarke verliert für einen Augenblick
   * den Fokus. P.halten(el, schluessel, kinder) meldet deshalb genau einen Behälter an, dessen Kinder die Seite
   * selbst wiederverwendet (dieselben Knoten, solange sich an ihnen nichts ändert). Steht beim Zeichnen schon
   * ein Behälter mit demselben Schlüssel an derselben Stelle, bleiben er und seine Vorfahren stehen: Sie
   * übernehmen Attribute und Hörer der neuen Elemente, alles neben ihnen wird getauscht, und unter den
   * Kindern bewegt sich nur, was wirklich dazukam, wegfiel oder umzog. Ein Nachbar ohne Hörer mit
   * `data-bleibt-gleich` (die Seitenzahl am Blatt) bleibt stehen, solange er gleich aussieht: Käme er neu
   * dazu, setzte WebKit daneben den ganzen Text noch einmal (bei 400 Absätzen rund 100 ms). */
  var haltNeu = null, haltAlt = null;
  function halten(el, schluessel, kinder) {
    var l = [];
    (function flach(x) { if (Array.isArray(x)) x.forEach(flach); else if (x instanceof Node) l.push(x); })(kinder);
    haltNeu = { el: el, k: schluessel, kinder: l };
    return el;
  }
  /** Von der obersten Ebene bis zum Element selbst. */
  function kette(el, wurzelEl) { var l = []; for (var n = el; n && n !== wurzelEl; n = n.parentNode) l.unshift(n); return l; }
  function angleichen(alt, neu) {
    var i, a;
    for (i = alt.attributes.length - 1; i >= 0; i--) { a = alt.attributes[i].name; if (!neu.hasAttribute(a)) alt.removeAttribute(a); }
    for (i = 0; i < neu.attributes.length; i++) { a = neu.attributes[i]; if (alt.getAttribute(a.name) !== a.value) alt.setAttribute(a.name, a.value); }
    var vorher = alt._pbHoerer || {}, jetzt = neu._pbHoerer || {}, typ;
    for (typ in vorher) if (!jetzt[typ]) vorher[typ] = null;
    for (typ in jetzt) hoeren(alt, typ, jetzt[typ]);
  }
  function kinderAngleichen(el, liste) {
    var soll = new Set(liste), k = el.firstChild, n;
    while (k) { n = k.nextSibling; if (!soll.has(k)) el.removeChild(k); k = n; }
    k = el.firstChild;
    liste.forEach(function (x) {
      if (k && k !== x && k.nextSibling === x) { n = k; k = x; el.removeChild(n); }
      if (k === x) k = k.nextSibling; else el.insertBefore(x, k);
    });
  }
  /** Tauscht den Inhalt der Wurzel gegen `neu`; ein gehaltener Behälter bleibt dabei stehen, wo es geht. */
  function tauschen(neu) {
    var jetzt = haltNeu && neu.contains(haltNeu.el) ? haltNeu : null, vorher = haltAlt;
    haltNeu = null; haltAlt = jetzt;
    if (jetzt && vorher && vorher.k === jetzt.k && wurzel.childNodes.length === 1 && wurzel.contains(vorher.el)) {
      var a = kette(vorher.el, wurzel), b = kette(jetzt.el, null);
      if (a.length === b.length && a.every(function (x, i) { return x.tagName === b[i].tagName; })) {
        a.forEach(function (alt, i) {
          angleichen(alt, b[i]);
          var bleibt = a[i + 1];
          if (!bleibt) { kinderAngleichen(alt, jetzt.kinder); return; }
          var stehen = [].slice.call(alt.children).filter(function (x) { return x !== bleibt && x.hasAttribute("data-bleibt-gleich"); });
          kinderAngleichen(alt, [].slice.call(b[i].childNodes).map(function (x) {
            return x === b[i + 1] ? bleibt : stehen.filter(function (y) { return y.isEqualNode(x); })[0] || x;
          }));
        });
        haltAlt = { el: vorher.el, k: jetzt.k };
        return;
      }
    }
    if (jetzt) jetzt.kinder.forEach(function (x) { jetzt.el.appendChild(x); });
    wurzel.replaceChildren(neu);
  }

  // ------------------------------------------------------------ Zeichnen
  var wurzel = null;
  var wurzelBau = null;
  /** P.start(element, bau, {basis: "/admin/", start: "website"}): mit `basis` sind Wege Pfade
   *  darunter, sonst Anker; `start` ist die Seite unter der Basis selbst. */
  /* Hält die Engine im Spaltensatz „break-after: avoid“ ein? Chromium (Windows) ja, WebKit (macOS, Linux) nicht:
   * Dort bliebe im Drucklayout eine Überschrift allein am Seitenende stehen. Eine kleine Probe misst es einmal
   * beim Start (kein Raten nach dem Namen der Engine); fehlt die Regel, trägt <html> die Klasse
   * „pb-ohne-haltregel“, und das Drucklayout hält die Überschrift anders bei ihrem Absatz (stil/seiten-schreiben.css). */
  function haltregelPruefen() {
    try {
      var k = document.createElement("div");
      var teil = function (hoehe, regel) { var e = document.createElement("div"); e.style.height = hoehe + "px"; if (regel) e.style[regel] = "avoid"; k.appendChild(e); return e; };
      k.style.cssText = "position:absolute;left:-9999px;top:0;width:200px;height:100px;columns:2;column-gap:0;column-fill:auto;visibility:hidden";
      teil(70);
      var kopf = teil(20, "breakAfter");
      teil(40, "breakInside");
      document.body.appendChild(k);
      // Mit der Regel rückt der Kopf zum Folgenden in die zweite Spalte; ohne sie bleibt er in der ersten.
      var fehlt = kopf.getBoundingClientRect().left - k.getBoundingClientRect().left < 50;
      document.body.removeChild(k);
      document.documentElement.classList.toggle("pb-ohne-haltregel", fehlt);
    } catch (e) { /* ohne Probe gilt die Regel der Engine */ }
  }

  function start(el, bau, o) {
    wurzel = el; wurzelBau = bau;
    haltregelPruefen();
    basis = (o && o.basis) || null;
    if (o && o.start) startseite = o.start;
    if (basis) {
      alterAnker();
      var n = nrVon(history.state);
      verlaufNr = n != null ? n : 0;
      verlaufMax = Math.max(verlaufGemerkt(), verlaufNr);
      if (n == null) { verlaufMax = verlaufNr; verlaufMerken(); ersetzen(location.href); }
      // Eine Sprungmarke derselben Seite (Abschnitt der Nutzungsbedingungen) ist ein Wechsel innerhalb der Seite.
      window.addEventListener("hashchange", function () { alterAnker(); verlaufNachtragen(); wegAenderung(); });
      window.addEventListener("popstate", function (e) { var x = nrVon(e.state); if (x != null) verlaufNr = x; wegAenderung(); });
      document.addEventListener("click", linkAbfangen);
    } else {
      window.addEventListener("hashchange", wegAenderung);
    }
    wegAenderung();
  }
  /** Alte Lesezeichen und Links (/admin/#/einstellungen/sprache) gelten weiter:
   *  der Anker wird zum Pfad, ohne neuen Eintrag im Verlauf. */
  function alterAnker() {
    if (!/^#\//.test(location.hash)) return false;
    history.replaceState(history.state, "", basis + location.hash.replace(/^#\/+/, "") + location.search);
    return true;
  }
  /** Links auf Wege des Backends (<a href="/admin/schreibwerkstatt/texte">) wechseln die Seite
   *  ohne Neuladen. Neuer Tab, Zusatztasten, Downloads, Sprungmarken (#…) und die
   *  Dateien unter /admin/ (Gemeinsames, Skripte) bleiben dem Browser. */
  function linkAbfangen(e) {
    if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    var a = e.target && e.target.closest ? e.target.closest("a[href]") : null;
    if (!a || a.hasAttribute("download") || a.getAttribute("href").charAt(0) === "#") return;
    var ziel = a.getAttribute("target");
    if (ziel && ziel !== "_self") return;
    var u;
    try { u = new URL(a.href, location.href); } catch (x) { return; }
    if (u.origin !== location.origin || u.pathname.indexOf(basis) !== 0) return;
    if (/^(gemeinsam|app)(\/|$)/.test(u.pathname.slice(basis.length))) return;
    e.preventDefault();
    var gleich = u.pathname + u.search === location.pathname + location.search;
    if (gleich && u.hash !== location.hash) { location.hash = u.hash; return; }
    if (!gleich) schieben(u.pathname + u.search + u.hash);
    wegAenderung();
  }

  /* Fokus über den Neuaufbau (ab 0.8.3 für jedes Bedienelement): Ein Element mit `data-k` wird
   * über seine Kennung wiedergefunden. Alle übrigen (Schalter, Segmente, Krumen, Listenaktionen …)
   * über einen Fokuspfad: der nächste Vorfahr mit `data-k` (sonst die Wurzel) und darin die
   * Stelle unter den Bedienelementen mit derselben Signatur (Art, Name, Beschriftung), ersatzweise
   * unter denen derselben Art. Damit muss nicht jedes Element eine eigene Kennung tragen, und eine
   * Hintergrundaktualisierung setzt die Tastaturbedienung nicht an den Anfang der Seite zurück. */
  var FOKUSBAR = 'a[href], button, input, select, textarea, summary, [tabindex], [contenteditable="true"], [contenteditable=""]';
  function fokusArt(el) {
    return [el.tagName, el.getAttribute("role") || "", el.getAttribute("type") || "", el.getAttribute("name") || ""].join("|");
  }
  function fokusSignatur(el) {
    var text = el.getAttribute("aria-label") || el.getAttribute("title") || el.textContent || el.getAttribute("placeholder") || "";
    return fokusArt(el) + "|" + (el.getAttribute("href") || "") + "|" + text.replace(/\s+/g, " ").trim().slice(0, 80);
  }
  /* „Der Fokus ist darin“ steht als Attribut (data-fokus-in) an der Zeile oder dem Baustein. „:focus-within“ vor
   * einem Nachfahren ließe WebKit bei jedem Fokuswechsel den Stil des ganzen Dokuments neu rechnen: In einem
   * langen Text hakte jeder Schritt von Absatz zu Absatz. */
  var FOKUS_IN = ".ta-zeile, .ta-bildblock, .bs-eintrag, .bs-tafel, .bs-bild, .bs-knopf-platz, .bs-blase, .bl-bild, .bl-bild-flaeche, .wst-zeile", fokusIn = [];
  function fokusInSetzen(ziel) {
    var neu = [];
    for (var x = ziel && ziel.closest ? ziel.closest(FOKUS_IN) : null; x; x = x.parentElement && x.parentElement.closest(FOKUS_IN)) neu.push(x);
    fokusIn.forEach(function (x) { if (neu.indexOf(x) < 0) x.removeAttribute("data-fokus-in"); });
    neu.forEach(function (x) { if (!x.hasAttribute("data-fokus-in")) x.setAttribute("data-fokus-in", "1"); });
    fokusIn = neu;
  }
  document.addEventListener("focusin", function (e) { fokusInSetzen(e.target); }, true);
  document.addEventListener("focusout", function (e) { fokusInSetzen(e.relatedTarget); }, true);

  function fokusPfad(aktiv) {
    var anker = aktiv.parentElement && aktiv.parentElement.closest("[data-k]");
    if (anker && !wurzel.contains(anker)) anker = null;
    var liste = Array.prototype.slice.call((anker || wurzel).querySelectorAll(FOKUSBAR));
    var sig = fokusSignatur(aktiv), art = fokusArt(aktiv);
    return {
      anker: anker ? anker.dataset.k : null, sig: sig, art: art,
      n: liste.filter(function (x) { return fokusSignatur(x) === sig; }).indexOf(aktiv),
      m: liste.filter(function (x) { return fokusArt(x) === art; }).indexOf(aktiv)
    };
  }
  function fokusFinden(f) {
    if (f.bleibt) return f.bleibt.isConnected && f.bleibt.matches(FOKUSBAR) ? f.bleibt : null;
    if (f.k) return wurzel.querySelector(auswahl("data-k", f.k));
    var bereich = f.anker ? wurzel.querySelector(auswahl("data-k", f.anker)) : wurzel;
    if (!bereich) return null;
    var liste = Array.prototype.slice.call(bereich.querySelectorAll(FOKUSBAR));
    var gleich = liste.filter(function (x) { return fokusSignatur(x) === f.sig; });
    if (f.n >= 0 && gleich[f.n]) return gleich[f.n];
    var art = liste.filter(function (x) { return fokusArt(x) === f.art; });
    return f.m >= 0 && art[f.m] ? art[f.m] : null;
  }

  /* Ab 0.8.3: Schließt ein Fenster (B.dialog, B.fenster, Palette), kehrt der Fokus dorthin zurück,
   * wo er beim Öffnen stand, auch wenn der Aufrufer ihn nicht selbst zurückgibt (Esc, X, Klick
   * daneben). Eine eigene Rückgabe (B.fokus im onSchliessen) geht vor. */
  var MODAL = ".pb-modal-schleier, .pb-palette-schleier", vorModal = null;
  function zeichnen() {
    if (!wurzel || !wurzelBau) return;
    // Fokus und Scrollstände merken (über data-k bzw. den Fokuspfad und data-scroll)
    var aktiv = document.activeElement, fokus = null;
    if (aktiv && aktiv !== document.body && aktiv !== wurzel && aktiv.dataset && wurzel.contains(aktiv)) {
      // Ein bleibender Knoten ist nach dem Zeichnen derselbe: Er braucht keinen Pfad (der liefe über jeden Knopf der Seite).
      fokus = aktiv.dataset.k ? { k: aktiv.dataset.k } : aktiv._pbBleibt ? { bleibt: aktiv } : fokusPfad(aktiv);
      fokus.a = aktiv.selectionStart; fokus.e = aktiv.selectionEnd;
    }
    var modalVorher = wurzel.querySelector(MODAL), imModal = !!(fokus && aktiv.closest(MODAL));
    if (!modalVorher) vorModal = fokus ? { f: fokus, weg: location.pathname } : null;
    var scroll = {};
    wurzel.querySelectorAll("[data-scroll]").forEach(function (x) { scroll[x.dataset.scroll] = [x.scrollTop, x.scrollLeft, x]; });
    genutzt = {}; haltNeu = null;
    var neu;
    try { neu = wurzelBau(zustand); }
    catch (f) { console.error(f); neu = h("pre", { style: "padding:24px;white-space:pre-wrap;color:var(--color-accent-2-700)" }, String(f && f.stack || f)); }
    tauschen(neu);
    for (var k in bleibende) if (!genutzt[k]) delete bleibende[k];
    wurzel.querySelectorAll("[data-scroll]").forEach(function (x) { var s = scroll[x.dataset.scroll]; if (s && s[2] !== x) { x.scrollTop = s[0]; x.scrollLeft = s[1]; } });
    var spaetererFokus = null, modalJetzt = !!wurzel.querySelector(MODAL);
    var schliesst = modalVorher && (!fokus || imModal) && !modalJetzt && vorModal && vorModal.weg === location.pathname;
    var zurueck = schliesst && !rueckgabe ? fokusFinden(vorModal.f) : null;
    if (zurueck) fokus = vorModal.f;
    // Fehlt der Auslöser beim Schließen noch (die Seite lädt eben neu), wartet die Rückgabe auf ihn,
    // es sei denn, die Seite setzt den Fokus selbst (siehe nach den Aufträgen unten).
    else if (schliesst && !rueckgabe && vorModal.f.k) { fokusZurueck(vorModal.f.k); rueckgabe.kern = true; }
    if (rueckgabe && (Date.now() > rueckgabe.bis || rueckgabe.weg !== location.pathname)) rueckgabe = null;
    var erledigt = false;
    if (rueckgabe) {
      // Sobald die Kennung (wieder) da ist, bekommt sie den Fokus; ein Autofokus dieses Aufbaus gilt
      // als erledigt. Liegt ein Fenster darüber (etwa ein neu geöffnetes), wartet sie.
      var ziel = wurzel.querySelector(auswahl("data-k", rueckgabe.k)), schleier = wurzel.querySelectorAll(MODAL);
      var oben = schleier.length ? schleier[schleier.length - 1] : null;
      if (ziel && (!oben || oben.contains(ziel))) ziel.focus({ preventScroll: true });
      if (ziel && document.activeElement === ziel) {
        rueckgabe = null; erledigt = true;
        var schon = wurzel.querySelector("[data-autofokus]");
        if (schon) letzterAutofokus = schon.dataset.k || schon.getAttribute("data-autofokus");
      }
    }
    if (!erledigt) {
      // Nur einmal je Feld fokussieren: die Knoten entstehen bei jedem Zeichnen neu,
      // darum merkt sich der Kern den Schlüssel des zuletzt fokussierten Felds. Ein neues
      // Autofokus-Feld (etwa in einem eben geöffneten Fenster) geht dem Fokuspfad vor, nicht aber
      // einem Element mit eigener Kennung, nicht der Rückkehr aus einem Fenster und nicht einer
      // ausstehenden Fokusrückgabe (bis dahin bleibt der Fokus, wo er ist).
      var auto = !rueckgabe && !zurueck && (!fokus || !fokus.k) ? wurzel.querySelector("[data-autofokus]") : null;
      var ak = auto && (auto.dataset.k || auto.getAttribute("data-autofokus"));
      if (auto && ak !== letzterAutofokus) { auto.focus(); letzterAutofokus = ak; }
      else if (fokus) {
        var z = fokusFinden(fokus);
        if (z && z !== document.activeElement) { z.focus({ preventScroll: true }); try { if (fokus.a != null) z.setSelectionRange(fokus.a, fokus.e); } catch (e) {} }
        if (z && document.activeElement !== z) spaetererFokus = z;
      }
      if (!fokus || !fokus.k) { if (!auto && !rueckgabe) letzterAutofokus = null; }
    }
    nachZeichnen.splice(0).forEach(function (f) { try { f(); } catch (e) { console.error(e); } });
    nachFokus.splice(0).forEach(function (f) { try { f(); } catch (e) { console.error(e); } });
    // Hat die Seite den Fokus selbst gesetzt (etwa B.fokus nach dem Schließen), entfällt die eigene
    // Rückgabe des Kerns; eine ausdrücklich angeforderte (P.fokusZurueck) bleibt.
    if (rueckgabe && rueckgabe.kern && document.activeElement && document.activeElement !== document.body) rueckgabe = null;
    // Schwebende Flächen werden erst beim Positionieren sichtbar. Ihr Fokus kann davor
    // nicht zurückkehren; eine bewusst neu fokussierte Stelle behält dagegen Vorrang.
    if (spaetererFokus && spaetererFokus.isConnected && document.activeElement === document.body) {
      spaetererFokus.focus({ preventScroll: true });
      try { if (fokus.a != null) spaetererFokus.setSelectionRange(fokus.a, fokus.e); } catch (e) {}
    }
  }
  var nachZeichnen = [];
  var nachFokus = [];
  var letzterAutofokus = null;
  /** Den Fokus auf die Kennung k zurückgeben, sobald sie beim Zeichnen (wieder) da ist, höchstens
   *  ms lang (Standard 3 s) und nur auf demselben Weg. Bis dahin greift kein Autofokus. Klickt oder
   *  tabbt die Person inzwischen selbst, entfällt die Rückgabe. Ab 0.8.3. */
  var rueckgabe = null;
  function fokusZurueck(k, ms) {
    rueckgabe = k ? { k: String(k), bis: Date.now() + (ms || 3000), weg: location.pathname, ab: performance.now() } : null;
  }
  function rueckgabeAbbrechen(e) { if (rueckgabe && e.timeStamp > rueckgabe.ab) rueckgabe = null; }
  document.addEventListener("pointerdown", rueckgabeAbbrechen, true);
  document.addEventListener("keydown", function (e) { if (e.key === "Tab") rueckgabeAbbrechen(e); }, true);
  /** Etwas nach dem nächsten Zeichnen tun; Fokus-Aufträge warten auf die Positionierung. */
  function danach(f, fokus) { (fokus ? nachFokus : nachZeichnen).push(f); }

  // ------------------------------------------------------------ Hilfen
  /* Tastenkürzel als Beschriftung, passend zum System: P.kuerzel("Mod+K") heißt auf macOS „⌘K“, sonst
   * „Strg + K“ (deutsch) oder „Ctrl + K“. „Mod“ ist die Befehlstaste (⌘) oder Strg, „Shift“ die
   * Umschalttaste, dazu „Alt“ und „Enter“; alles andere steht, wie es ist. Wer auf Tasten hört, nimmt
   * beide an (ctrlKey oder metaKey). */
  var MAC = /Mac|iPhone|iPad|iPod/.test((navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "");
  var MAC_TASTEN = { Mod: "⌘", Shift: "⇧", Alt: "⌥", Enter: "↵" };
  function kuerzel(folge) {
    var teile = String(folge || "").split("+"), de = sprache() === "de";
    if (MAC) return teile.map(function (x) { return MAC_TASTEN[x] || x; }).join("");
    return teile.map(function (x) { return x === "Mod" ? (de ? "Strg" : "Ctrl") : x === "Shift" && de ? "Umschalt" : x === "Enter" && de ? "Eingabe" : x; }).join(" + ");
  }
  function zahl(n) { return new Intl.NumberFormat(sprache()).format(n); }
  /** Ein Zeitpunkt, lesbar. Überall dieselben Formen (ab 1.0.0; keine Seite setzt Datum und Uhrzeit
   *  selbst zusammen):
   *    ohne Art   „29.10.2026 · 05:00 Uhr“   ausführlich: in Sätzen, Angaben und Meldungen
   *    "kurz"     „29.10.2026, 05:00“        in den Spalten von Listen
   *    "relativ"  „heute, 05:00“, „gestern, 05:00“, sonst das Datum: wo zählt, wie frisch etwas ist
   *    "datum"    „29.10.2026“ · "uhr" „05:00“ */
  function zeit(iso, art) {
    if (!iso) return "";
    var d = new Date(iso);
    if (isNaN(d)) return String(iso);
    if (art === "kurz") return zeit(d, "datum") + ", " + zeit(d, "uhr");
    if (art === "relativ") {
      var tag = function (a) { return new Date(a.getFullYear(), a.getMonth(), a.getDate()).getTime(); };
      var vor = Math.round((tag(new Date()) - tag(d)) / 864e5);
      return vor === 0 ? t("zeit.heute", { uhr: zeit(d, "uhr") }) : vor === 1 ? t("zeit.gestern", { uhr: zeit(d, "uhr") }) : zeit(d, "datum");
    }
    var opt = art === "datum" ? { day: "2-digit", month: "2-digit", year: "numeric" }
      : art === "uhr" ? { hour: "2-digit", minute: "2-digit" }
      : { day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit" };
    if (!art && sprache() === "de") {
      // Wie im Design: „29.10.2026 · 05:00 Uhr“
      return new Intl.DateTimeFormat("de", { day: "2-digit", month: "2-digit", year: "numeric" }).format(d) + " · " + new Intl.DateTimeFormat("de", { hour: "2-digit", minute: "2-digit" }).format(d) + " Uhr";
    }
    if (!art) return new Intl.DateTimeFormat(sprache(), { day: "2-digit", month: "2-digit", year: "numeric" }).format(d) + " · " + new Intl.DateTimeFormat(sprache(), { hour: "2-digit", minute: "2-digit" }).format(d);
    return new Intl.DateTimeFormat(sprache(), opt).format(d);
  }
  /** Dateigröße lesbar: 1,4 MB, 820 KB, 3,2 GB. */
  function groesse(bytes) {
    var n = Number(bytes) || 0;
    if (n >= 1e9) return zahl(Math.round(n / 1e8) / 10) + " GB";
    if (n >= 1e6) return zahl(Math.round(n / 1e5) / 10) + " MB";
    if (n >= 1e3) return zahl(Math.round(n / 1e3)) + " KB";
    return zahl(n) + " B";
  }
  /** Seitenspezifische Stile einmalig einhängen (ohne eigene Datei je Seite). */
  function stil(id, css) {
    if (document.getElementById("stil-" + id)) return;
    var el = document.createElement("style"); el.id = "stil-" + id; el.textContent = css; document.head.appendChild(el);
  }
  function kennung(praefix) { return (praefix || "x") + Math.random().toString(36).slice(2, 10); }
  function stopp(e) { if (e) { e.stopPropagation(); } }

  texte("zeit", {
    de: { heute: "heute, {uhr}", gestern: "gestern, {uhr}" },
    en: { heute: "today, {uhr}", gestern: "yesterday, {uhr}" },
    fr: { heute: "aujourd’hui, {uhr}", gestern: "hier, {uhr}" },
    es: { heute: "hoy, {uhr}", gestern: "ayer, {uhr}" }
  });

  return {
    h: h, icon: icon, texte: texte, texteFoermlich: texteFoermlich, anredeLuecken: anredeLuecken, t: t, sprache: sprache, SPRACHEN: SPRACHEN, gleichbedeutend: gleichbedeutend,
    zustand: zustand, setze: setze, planen: planen, nachBedienung: nachBedienung,
    seite: seite, seiten: seiten, navigiere: navigiere, adresse: adresse, wegLesen: wegLesen, wege: wege, erreichbar: erreichbar, beiWegwechsel: beiWegwechsel,
    wegPruefen: function () { if (zustand.weg && umleitung(zustand.weg)) wegAenderung(); },
    bleibend: bleibend, halten: halten, start: start, danach: danach, fokusZurueck: fokusZurueck, verlauf: verlauf,
    zahl: zahl, zeit: zeit, groesse: groesse, stil: stil, kennung: kennung, stopp: stopp, farbe: farbe, kuerzel: kuerzel, istMac: MAC,
    herkunftErlauben: herkunftErlauben, adresseErlaubt: adresseErlaubt, auswahl: auswahl
  };
})();
