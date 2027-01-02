/* Markieren und Bewegen über Absätze hinweg (ab 1.4.0), wie in Word und LibreOffice.
 *
 * Jeder Absatz ist ein eigenes Schreibfeld; die Engine markiert und bewegt die Schreibmarke nur in einem davon.
 * Was darüber hinausgeht, führt diese Datei selbst:
 *   - Ein Bereich `m = {d, a, f}` reicht vom Anker a bis zum Ende f. Jede Stelle ist {id, pos}: der Block und
 *     der Versatz in seinem Textfeld; pos ist null bei Bausteinen ohne laufenden Text (Bild, Tabelle …), die
 *     immer ganz dazugehören.
 *   - Gemalt wird er als gewöhnliche Auswahl des Dokuments. Solange er gilt, hat das Blatt den Fokus und die
 *     Felder an seinen Enden sind nicht beschreibbar (sonst schnitte die Engine die Auswahl am Feldrand ab).
 *   - Eine getippte Taste löscht den Bereich und landet im verbundenen Feld.
 * Die Lage einer Stelle kommt aus den Rechtecken der Zeichen (ort, versatzBei). Das gilt auch außerhalb des
 * sichtbaren Teils und über die Seiten des Drucklayouts. Ausschneiden, Kopieren und Einfügen: editor_ablage.js. */
(function () {
  "use strict";
  var K = null, m = null, ziehen = null, ziel = null;
  var t = P.t;
  P.texte("bereich", {
    de: { nurEiner: "Markiere dafür Text in einem einzigen Absatz." },
    en: { nurEiner: "Select text within a single paragraph for this." },
    fr: { nurEiner: "Sélectionne pour cela du texte dans un seul paragraphe." },
    es: { nurEiner: "Selecciona para ello texto de un solo párrafo." }
  });

  function blatt() { return document.querySelector("[data-blatt]"); }
  function flaeche() { return document.querySelector("[data-flaeche]"); }
  function zeileVon(id) { var b = blatt(); return b ? b.querySelector(P.auswahl("data-bid", id)) : null; }
  function textig(b) { return !!b && !!K.TEXTARTIG[b.art]; }
  function block(d, id) { return d.bloecke[K.index(d, id)]; }
  function feldVon(id) { var el = K.feld(id + ":t"); return el && el.isConnected ? el : null; }
  function gleich(a, b) { return !!a && !!b && a.id === b.id && a.pos === b.pos; }
  /** Anfang oder Ende eines Blocks als Stelle. */
  function rand(b, ende) { return b ? { id: b.id, pos: textig(b) ? (ende ? b.text.length : 0) : null } : null; }

  // ------------------------------------------------------------ Lage
  /** Das Rechteck des Zeichens an der Stelle n, oder null (Zeilenumbruch ohne eigenes Rechteck). */
  function zeichen(el, n) {
    var p = K.punkt(el, n), q = K.punkt(el, n + 1), r = document.createRange();
    r.setStart(p[0], p[1]); r.setEnd(q[0], q[1]);
    var l = r.getClientRects();
    return l.length ? l[l.length - 1] : null;
  }
  /** Die Schreibmarke an der Stelle n: {x, o, u} am Bildschirm. */
  function ort(el, n) {
    var text = el.textContent, r = n < text.length ? zeichen(el, n) : null;
    if (r) return { x: r.left, o: r.top, u: r.bottom };
    r = n > 0 ? zeichen(el, n - 1) : null;
    if (r && text[n - 1] !== "\n") return { x: r.right, o: r.top, u: r.bottom };
    var k = el.getBoundingClientRect(), hoch = zeilenHoehe(el);
    if (r) return { x: k.left, o: r.top + hoch, u: r.bottom + hoch };
    var mitte = getComputedStyle(el).textAlign === "center";
    return { x: mitte ? (k.left + k.right) / 2 : k.left, o: k.top, u: k.top + Math.min(hoch, k.height || hoch) };
  }
  /** Die Höhe einer Zeile am Bildschirm; im Drucklayout ist das Papier skaliert. */
  function zeilenHoehe(el) {
    var cs = getComputedStyle(el), d = el._d;
    return (parseFloat(cs.lineHeight) || parseFloat(cs.fontSize) * 1.4) * (d && !K.fliessend(d) ? d.zoom || d.fit : 1);
  }
  /** Die Seite im Drucklayout, auf der ein Rechteck beginnt; im Web-Layout immer 0. */
  function seite(d, r) { var fm = K.fliessend(d) ? null : K.flussMass(d); return fm ? K.seiteVon(fm, r) : 0; }
  /** Der linke Rand der Seite an der Lage x, wenn die Blätter nebeneinander stehen (text.js › stapelArt); sonst immer 0:
   *  Untereinander folgen sie derselben Lesefolge wie die Zeilen. */
  function spalte(d, x) {
    var fm = K.fliessend(d) ? null : K.flussMass(d);
    return fm && fm.g.quer ? fm.x + K.seiteVon(fm, { left: x }) * fm.g.weite * fm.sc : 0;
  }
  /** Der Versatz im Feld, der dem Punkt (x, y) am nächsten liegt: halbierte Suche über die Zeichen in Lesefolge. */
  function versatzBei(d, el, x, y, sp) {
    var text = el.textContent, u = 0, o = text.length, luft = 0, hoch = text ? zeilenHoehe(el) : 0;
    if (sp == null) sp = spalte(d, x);
    while (u < o) {
      var i = (u + o) >> 1, r = zeichen(el, i), vor;
      if (!r) { u = i + 1; continue; }
      luft = Math.max(0, (hoch - r.height) / 2);
      var s = spalte(d, r.left);
      if (Math.abs(s - sp) > 1) vor = s < sp;
      else if (r.bottom + luft <= y) vor = true;
      else if (r.top - luft > y) vor = false;
      else vor = (r.left + r.right) / 2 < x;
      if (vor) u = i + 1; else o = i;
    }
    // Rechts vom Ende einer umbrochenen Zeile: vor dem Leerzeichen oder Umbruch bleiben, sonst stünde die Marke in der nächsten.
    if (u > 0 && /\s/.test(text[u - 1])) {
      var v = zeichen(el, u - 1), nach = u < text.length ? zeichen(el, u) : null;
      if (v && v.bottom + luft > y && Math.abs(spalte(d, v.left) - sp) < 1 && (text[u - 1] === "\n" || (nach && !eineZeile(d, v, nach)))) u--;
    }
    return grenze(text, u);
  }
  function grenze(text, n) { return n > 0 && n < text.length && /[\uDC00-\uDFFF]/.test(text[n]) && /[\uD800-\uDBFF]/.test(text[n - 1]) ? n - 1 : n; }
  function eineZeile(d, a, b) { return Math.abs((a.top + a.bottom) - (b.top + b.bottom)) < Math.max(a.height, b.height) && Math.abs(spalte(d, a.left) - spalte(d, b.left)) < 1; }
  function alsRechteck(p) { return { left: p.x, right: p.x, top: p.o, bottom: p.u, height: p.u - p.o }; }

  /** Die Stelle im Text, die dem Punkt am Bildschirm am nächsten liegt, auch neben und zwischen den Absätzen. */
  function stelleBei(d, x, y) {
    var b = blatt(), best = null, weite = Infinity, sp = spalte(d, x);
    if (!b) return null;
    var zeilen = b.querySelectorAll(":scope > .ta-zeile[data-bid]");
    for (var i = 0; i < zeilen.length; i++) {
      var l = zeilen[i].getClientRects();
      for (var j = 0; j < l.length; j++) {
        if (sp && Math.abs(spalte(d, l[j].left) - sp) > 1) continue;
        var ab = y < l[j].top ? l[j].top - y : y > l[j].bottom ? y - l[j].bottom : 0;
        if (ab < weite) { weite = ab; best = { z: zeilen[i], r: l[j] }; }
      }
      if (!sp && l.length && l[0].top > y) break;
    }
    if (!best) return null;
    var bl = block(d, best.z.getAttribute("data-bid")), el = textig(bl) ? feldVon(bl.id) : null;
    if (!bl) return null;
    if (!el) return { id: bl.id, pos: null };
    // Ein Absatz, der über das Seitenende läuft, hat je Seite ein Rechteck.
    var da = el.getClientRects(), teil = (da.length > 1 && [].filter.call(da, function (r) { return seite(d, r) === seite(d, best.r); })[0]) || da[0] || el.getBoundingClientRect();
    return { id: bl.id, pos: versatzBei(d, el, Math.max(teil.left, Math.min(x, teil.right)), Math.max(teil.top + 1, Math.min(y, teil.bottom - 1)), spalte(d, teil.left)) };
  }

  // ------------------------------------------------------------ Bewegen
  /** Eine Zeile höher oder tiefer im selben Feld, möglichst bei x (gemessen ab dem Rand der Spalte); null am Rand des Felds. */
  function zeileWeiter(d, el, n, ri, x) {
    var len = el.textContent.length, hier = alsRechteck(ort(el, n)), u, o, r;
    if (ri > 0) {
      u = n; o = len;
      while (u < o) { var i = (u + o) >> 1; r = zeichen(el, i); if (!r || eineZeile(d, hier, r)) u = i + 1; else o = i; }
      if (u >= len) {
        // Eine leere letzte Zeile (Umschalt+Enter am Ende) hat kein Zeichen mehr.
        if (len && el.textContent[len - 1] === "\n" && n < len) return len;
        return null;
      }
    } else {
      u = 0; o = n;
      while (u < o) { var k = (u + o) >> 1; r = zeichen(el, k); if (r && eineZeile(d, hier, r)) o = k; else u = k + 1; }
      if (u <= 0) return null;
      u--;
    }
    r = zeichen(el, u) || alsRechteck(ort(el, u));
    return versatzBei(d, el, x + spalte(d, r.left), (r.top + r.bottom) / 2, spalte(d, r.left));
  }
  function zeilenRand(d, el, n, ende) { var p = ort(el, n); return versatzBei(d, el, ende ? 1e7 : -1e7, (p.o + p.u) / 2, spalte(d, p.x)); }
  function zeichenWeiter(text, n, ri) {
    if (ri > 0) { var c = text.codePointAt(n); n += c > 0xffff ? 2 : 1; while (n < text.length && /[\u0300-\u036f\u200d\ufe0f]/.test(text[n])) n += text[n] === "\u200d" ? 1 + (text.codePointAt(n + 1) > 0xffff ? 2 : 1) : 1; return Math.min(n, text.length); }
    n--; while (n > 0 && /[\u0300-\u036f\u200d\ufe0f\uDC00-\uDFFF]/.test(text[n])) n--;
    return n;
  }
  function wortWeiter(text, n, ri) {
    var teil;
    if (ri > 0) { teil = text.slice(n).match(/^(?:[\p{L}\p{N}_]+|[^\p{L}\p{N}_\s]+)?\s*/u)[0]; return n + Math.max(1, teil.length); }
    teil = text.slice(0, n).match(/(?:[\p{L}\p{N}_]+|[^\p{L}\p{N}_\s]+)?\s*$/u)[0]; return n - Math.max(1, teil.length);
  }
  var WEG = { ArrowLeft: 1, ArrowRight: 1, ArrowUp: 1, ArrowDown: 1, Home: 1, End: 1, PageUp: 1, PageDown: 1 };
  /** Was Bild auf und Bild ab überspringen: fast die Höhe der Fläche. */
  function seitenHoehe() { var f = flaeche(); return f ? Math.max(80, f.clientHeight - 80) : 400; }
  /** Wohin eine Taste von der Stelle s führt (über Absätze hinweg); am Rand des Texts bleibt es bei seinem Anfang oder Ende. */
  function wohin(d, s, e) {
    var k = e.key, i = K.index(d, s.id), b = d.bloecke[i], el = s.pos == null ? null : feldVon(s.id), mod = e.ctrlKey || e.metaKey;
    var wort = P.istMac ? e.altKey : e.ctrlKey, ri = /Left|Up|Home/.test(k) ? -1 : 1, naechster = d.bloecke[i + ri];
    if (!b) return null;
    if ((k === "Home" || k === "End") && mod) return rand(d.bloecke[ri < 0 ? 0 : d.bloecke.length - 1], ri > 0);
    if (P.istMac && e.metaKey && /Up|Down/.test(k)) return rand(d.bloecke[ri < 0 ? 0 : d.bloecke.length - 1], ri > 0);
    if (!el) return rand(naechster, ri < 0) || s;
    var text = b.text;
    if (k === "Home" || k === "End") return { id: b.id, pos: zeilenRand(d, el, s.pos, ri > 0) };
    if (k === "ArrowLeft" || k === "ArrowRight") {
      if (ri < 0 ? s.pos <= 0 : s.pos >= text.length) return rand(naechster, ri < 0) || s;
      if (P.istMac && e.metaKey) return { id: b.id, pos: zeilenRand(d, el, s.pos, ri > 0) };
      return { id: b.id, pos: (wort ? wortWeiter : zeichenWeiter)(text, s.pos, ri) };
    }
    if (/^Arrow/.test(k) && wort) return ri < 0 ? (s.pos > 0 ? { id: b.id, pos: 0 } : rand(naechster, false) || s) : rand(naechster, false) || rand(b, true);
    var x = zielX(d, el, s.pos);
    if (/^Page/.test(k)) { var p = ort(el, s.pos), q = stelleBei(d, x + spalte(d, p.x), (p.o + p.u) / 2 + ri * seitenHoehe()); return q || rand(naechster, ri < 0) || rand(b, ri > 0); }
    var n = zeileWeiter(d, el, s.pos, ri, x);
    if (n != null) return { id: b.id, pos: n };
    return naechster ? amRand(d, naechster, ri, x) : rand(b, ri > 0);
  }
  /** Bild auf und Bild ab: die Schreibmarke fast eine Fläche weiter, auch aus und in Bausteine mit eigenen
   *  Feldern (Tabelle, Bildunterschrift, Kasten). Wahr, wenn sie gewandert ist. */
  function seitenweise(d, el, n, ri) {
    var x = zielX(d, el, n), p = ort(el, n), y = (p.o + p.u) / 2 + ri * seitenHoehe(), sx = x + spalte(d, p.x), q = stelleBei(d, sx, y), f = flaeche();
    if (!q) return false;
    var feld = q.pos != null ? feldVon(q.id) : feldBei(q.id, sx, y), pos = q.pos != null ? q.pos : feld ? versatzBei(d, feld, sx, y) : null;
    if (feld === el && pos === n) return false;
    var halt = ziel;
    if (f) f.scrollTop += ri * seitenHoehe();
    if (feld) { K.wandern(d, q.id, feld._key, pos); inBlickFeld(d, feld, pos); } else marke(d, q, ri < 0);
    ziel = halt; ziel.eigen = true;
    return true;
  }
  /** Das Feld eines Bausteins, das dem Punkt am nächsten liegt, etwa die Zelle einer Tabelle. */
  function feldBei(id, x, y) {
    var z = zeileVon(id), weite = Infinity, best = null;
    [].forEach.call(z ? z.querySelectorAll(".ta-ed") : [], function (el) {
      if (!el._key) return;
      [].forEach.call(el.getClientRects(), function (r) {
        var ab = 1e4 * Math.max(0, r.top - y, y - r.bottom) + Math.max(0, r.left - x, x - r.right);
        if (ab < weite) { weite = ab; best = el; }
      });
    });
    return best;
  }
  /** Die erste (ri > 0) oder letzte Zeile eines Blocks bei x. */
  function amRand(d, b, ri, x) {
    var el = textig(b) ? feldVon(b.id) : null;
    return el ? { id: b.id, pos: reiheBei(d, el, ri, x) } : rand(b, ri < 0);
  }
  function reiheBei(d, el, ri, x) { var p = ort(el, ri > 0 ? 0 : el.textContent.length); return versatzBei(d, el, x + spalte(d, p.x), (p.o + p.u) / 2, spalte(d, p.x)); }
  /** Die waagrechte Lage, an der Pfeil auf und ab festhalten, auch über kurze Zeilen und Absätze hinweg. */
  function zielX(d, el, n) {
    if (!ziel) { var p = ort(el, n); ziel = { x: p.x - spalte(d, p.x), eigen: false }; }
    return ziel.x;
  }

  /** Die Schreibmarke in den Blick rücken. */
  function zeigen(d, s, nah) {
    var el = s && s.pos != null ? feldVon(s.id) : null, z = s && !el ? zeileVon(s.id) : null;
    if (!el && !z) return;
    var r = z && z.getBoundingClientRect();
    inBlick(el ? ort(el, s.pos) : { x: r.left, o: r.top, u: r.bottom }, nah);
  }
  /** Die Fläche so weit rollen, dass p = {x, o, u} zu sehen ist; waagrecht nur, wo das Blatt breiter ist als sie. */
  function inBlick(p, nah) {
    var f = flaeche(); if (!f) return;
    var r = f.getBoundingClientRect(), luft = nah == null ? Math.min(48, r.height / 6) : nah;
    if (p.o < r.top + luft) f.scrollTop -= r.top + luft - p.o;
    else if (p.u > r.bottom - luft) f.scrollTop += p.u - r.bottom + luft;
    if (f.scrollWidth <= f.clientWidth + 1) return;
    if (p.x < r.left + 24) f.scrollLeft -= r.left + 24 - p.x;
    else if (p.x > r.left + f.clientWidth - 24) f.scrollLeft += p.x - r.left - f.clientWidth / 3;
  }

  // ------------------------------------------------------------ Der Bereich
  function aktiv(d) { return !!m && (!d || m.d === d); }
  /** Anfang und Ende in Lesefolge: {vi, vp, bi, bp}; vp und bp sind null bei Bausteinen ohne Text. */
  function enden(d) {
    var ai = K.index(d, m.a.id), fi = K.index(d, m.f.id);
    var um = fi < ai || (fi === ai && m.f.pos != null && m.f.pos < m.a.pos), v = um ? m.f : m.a, b = um ? m.a : m.f;
    return { vi: um ? fi : ai, vp: v.pos, bi: um ? ai : fi, bp: b.pos };
  }
  function sperren(el) { if (el._bearbeitbar) return; el._bearbeitbar = el.getAttribute("contenteditable"); el.setAttribute("contenteditable", "false"); gesperrt.push(el); }
  function oeffnen(el) { if (!el._bearbeitbar) return; el.setAttribute("contenteditable", el._bearbeitbar); el._bearbeitbar = null; }
  var gesperrt = [];
  function domStelle(s, ende) {
    var el = s.pos == null ? null : feldVon(s.id);
    if (el) return K.punkt(el, s.pos);
    var z = zeileVon(s.id);
    return z ? [z.parentNode, [].indexOf.call(z.parentNode.childNodes, z) + (ende ? 1 : 0)] : null;
  }
  function malen(ohneFokus) {
    var d = m.d, b = blatt(), e = enden(d);
    if (!b || e.vi < 0 || e.bi < 0) { beenden(); return; }
    if (!ohneFokus && document.activeElement !== b) { b.setAttribute("tabindex", "-1"); b.focus({ preventScroll: true }); }
    var neu = [m.a, m.f].map(function (s) { return s.pos == null ? null : feldVon(s.id); }).filter(Boolean);
    gesperrt = gesperrt.filter(function (x) { if (neu.indexOf(x) >= 0) return true; oeffnen(x); return false; });
    neu.forEach(sperren);
    var vorwaerts = d.bloecke[e.vi].id === m.a.id && (e.vi !== e.bi || e.vp === m.a.pos);
    var p = domStelle(m.a, !vorwaerts), q = domStelle(m.f, vorwaerts), s = window.getSelection();
    if (p && q && (s.anchorNode !== p[0] || s.anchorOffset !== p[1] || s.focusNode !== q[0] || s.focusOffset !== q[1])) s.setBaseAndExtent(p[0], p[1], q[0], q[1]);
    leisteStand(d);
  }
  function setzen(d, a, f) {
    if (m && m.d !== d) beenden();
    m = { d: d, a: a, f: f };
    malen();
  }
  /** Der Bereich gilt nicht mehr; die Felder sind wieder beschreibbar. */
  function beenden() {
    if (!m) return;
    m = null; gesperrt.splice(0).forEach(oeffnen);
    var b = blatt();
    if (b && b.hasAttribute("tabindex")) { if (document.activeElement === b) b.blur(); b.removeAttribute("tabindex"); }
  }
  /** Die Schreibmarke an eine Stelle setzen; Bausteine ohne Text bekommen sie in ihrem ersten oder letzten Feld. */
  function marke(d, s, ende) {
    beenden();
    var b = block(d, s.id), key = s.pos != null ? s.id + ":t" : K.ersteTaste(b, ende);
    if (key) { K.wandern(d, s.id, key, s.pos != null ? s.pos : ende ? -1 : 0); zeigen(d, s); }
    else K.blockOhneFeld(d, s.id);
  }
  /** Liegen beide Enden im selben Absatz, führt wieder die Engine die Auswahl. */
  function abschliessen() {
    if (!m) return;
    var d = m.d, a = m.a, f = m.f;
    if (a.id === f.id && a.pos != null && f.pos != null) {
      beenden();
      var el = feldVon(a.id); if (!el) return;
      el.focus({ preventScroll: true });
      var p = K.punkt(el, a.pos), q = K.punkt(el, f.pos);
      window.getSelection().setBaseAndExtent(p[0], p[1], q[0], q[1]);
      return;
    }
    var fb = block(d, f.id), neu = textig(fb) ? fb.id : null;
    if (d.fokusBlock !== neu) { d.fokusBlock = neu; K.spaeterZeichnen(); }
  }
  function alles(d) {
    var a = rand(d.bloecke[0], false), f = rand(d.bloecke[d.bloecke.length - 1], true);
    setzen(d, a, f); abschliessen();
  }
  /** Die markierten Textstücke: je Block [Block, von, bis]. */
  function stuecke(d) {
    var e = enden(d), aus = [];
    for (var i = e.vi; i <= e.bi; i++) {
      var b = d.bloecke[i];
      if (textig(b)) aus.push([b, i === e.vi && e.vp != null ? e.vp : 0, i === e.bi && e.bp != null ? e.bp : b.text.length]);
    }
    return aus;
  }
  /** Die markierten Blöcke; ein Absatz, an dem nur der Rand berührt ist, zählt nicht. */
  function bloecke(d) {
    var e = enden(d), l = d.bloecke.slice(e.vi, e.bi + 1);
    if (l.length > 1 && e.bp === 0 && d.bloecke[e.bi].text) l.pop();
    return l;
  }

  /** Den Bereich löschen; liefert das Feld mit der Schreibmarke. Es steht sofort im Blatt: Die nächste Taste landet darin. */
  function loeschen(d) {
    var e = enden(d), v = d.bloecke[e.vi], b = d.bloecke[e.bi], rest = { daten: {} }, alle = e.vi === 0 && e.bi === d.bloecke.length - 1;
    K.sichern(d); beenden();
    var bleibt, pos = 0, weg, vText = textig(v), bText = textig(b), restText = bText ? b.text.slice(e.bp) : "";
    if (vText && e.vp > 0) {
      // Der Anfang bleibt, der Rest des letzten Absatzes schließt an.
      if (bText) {
        if (b !== v && restText) K.quelleBewahren(d, b);
        P.inline.teilen(b, rest, "t", b === v ? e.vp : e.bp, e.bp);
      }
      if (b !== v) P.inline.teilen(v, { daten: {} }, "t", e.vp, v.text.length);
      pos = e.vp; v.text = v.text.slice(0, pos) + restText;
      P.inline.verbinden(v, rest, pos);
      if (b !== v && v.daten && v.daten.von) { v.daten = Object.assign({}, v.daten); delete v.daten.von; if (v.daten.formate) delete v.daten.formate.q; }
      bleibt = v; weg = [e.vi + 1, e.bi - e.vi];
    } else if (restText) {
      // Der letzte Absatz bleibt mit dem, was hinter der Markierung steht.
      P.inline.teilen(b, rest, "t", 0, e.bp); b.text = restText;
      if (b.daten) { b.daten = Object.assign({}, b.daten); delete b.daten.formate; }
      P.inline.verbinden(b, rest, 0);
      bleibt = b; weg = [e.vi, e.bi - e.vi];
    } else {
      // Alles Markierte geht ganz; an seiner Stelle steht ein leerer Absatz (im leeren Text immer ohne Format).
      bleibt = K.neuerBlock("absatz");
      if (!alle && vText) bleibt.id = v.id;
      d.bloecke.splice(e.vi, e.bi - e.vi + 1, bleibt); weg = null;
    }
    if (weg && weg[1]) d.bloecke.splice(weg[0], weg[1]);
    var key = bleibt.id + ":t", el = K.blattAngleichen(d, key);
    K.geaendert(d); d.schnappKey = key; d.letzteSchnapp = Date.now();
    K.fokussieren(d, bleibt.id, key, pos);
    zeigen(d, { id: bleibt.id, pos: pos });
    return el;
  }

  // ------------------------------------------------------------ Formate über Absätze
  function zeichenAn(d, art) {
    var l = stuecke(d).filter(function (x) { return x[2] > x[1]; });
    return l.length > 0 && l.every(function (x) {
      // Das Format muss das ganze Stück decken, auch aus mehreren anschließenden Bereichen.
      var bis = x[1];
      P.inline.liste(x[0], "t").forEach(function (f) { if (f.art === art && f.von <= bis && f.bis > bis) bis = f.bis; });
      return bis >= x[2];
    });
  }
  function zeichenSetzen(d, art) {
    if (art === "link" || art === "fussnote") { B.toast(t("bereich.nurEiner")); return; }
    var an = zeichenAn(d, art);
    K.sichern(d);
    stuecke(d).forEach(function (x) { if (x[2] > x[1]) P.inline.bereichSetzen(x[0], "t", x[1], x[2], art, null, an); });
    K.geaendert(d); P.planen();
  }
  function leisteStand(d) {
    ["fett", "kursiv", "unterstrichen", "durchgestrichen"].forEach(function (art) {
      var k = document.querySelector(P.auswahl("data-k", "text-band-" + art));
      if (k && k.hasAttribute("aria-pressed")) k.setAttribute("aria-pressed", String(zeichenAn(d, art)));
    });
  }

  // ------------------------------------------------------------ Tasten
  var UMSCHALTER = /^(Shift|Control|Alt|AltGraph|Meta|CapsLock|NumLock|OS|ContextMenu)$/;
  /** Schreibt diese Taste etwas? Auch tote Tasten (´, ^) und Eingabemethoden. */
  function schreibt(e) {
    if (/^(Dead|Process|Unidentified)$/.test(e.key)) return true;
    // Alt mit einem Buchstaben ist ein Kürzel; am Mac schreibt es Sonderzeichen, anderswo tut das AltGr.
    return Array.from(e.key).length === 1 && ((!e.ctrlKey && !e.metaKey && (!e.altKey || P.istMac)) || !!(e.getModifierState && e.getModifierState("AltGraph")));
  }
  /** Tasten, solange ein Bereich gilt: Das Blatt hat den Fokus. */
  document.addEventListener("keydown", function (e) {
    if (!m || e.defaultPrevented || e.isComposing || UMSCHALTER.test(e.key)) return;
    var d = m.d, b = blatt(), mod = e.ctrlKey || e.metaKey, k = e.key;
    if (K.imEditor() !== d || (e.target !== b && e.target !== document.body)) return;
    if (!/^(ArrowUp|ArrowDown|PageUp|PageDown)$/.test(k)) ziel = null;
    if (mod && !e.altKey && /^[acvx]$/i.test(k)) {
      if (/a/i.test(k)) { e.preventDefault(); alles(d); }
      // Strg+V: Das Einfügen geht in das verbundene Feld (editor_ablage.js nimmt das Löschen zurück, wenn nichts kommt).
      else if (/v/i.test(k)) { P.ablage.ersetzt = Date.now(); loeschen(d); }
      return;
    }
    if (K.kuerzel(d, e)) return;
    if (WEG[k]) {
      e.preventDefault();
      if (e.shiftKey) { var f = wohin(d, m.f, e); if (f) { setzen(d, m.a, f); zeigen(d, f); abschliessen(); } return; }
      var en = enden(d), vorn = /Left|Up|Home/.test(k), s = vorn ? { id: d.bloecke[en.vi].id, pos: en.vp } : { id: d.bloecke[en.bi].id, pos: en.bp };
      if (/Up|Down|Home|End/.test(k) || mod) s = wohin(d, s, e) || s;
      marke(d, s, !vorn); if (ziel) ziel.eigen = true;
      return;
    }
    if (k === "Backspace" || k === "Delete") { e.preventDefault(); loeschen(d); return; }
    if (k === "Enter") { e.preventDefault(); var el = loeschen(d); if (el) el._o.onKey({ key: "Enter", shiftKey: e.shiftKey, ctrlKey: mod, preventDefault: function () {} }, el); return; }
    if (schreibt(e)) loeschen(d);
  }, true);

  /** Tasten in einem Feld, die über seinen Rand führen (aus tasten, seiten/text.js). Wahr, wenn erledigt. */
  function imFeld(d, b, e, el, art) {
    var k = e.key, mod = e.ctrlKey || e.metaKey;
    if (!/^(ArrowUp|ArrowDown|PageUp|PageDown)$/.test(k) && !UMSCHALTER.test(k)) ziel = null;
    if (b && mod && !e.altKey && !e.shiftKey && k.toLowerCase() === "a") { e.preventDefault(); alles(d); return true; }
    if (!WEG[k] || (e.altKey && !P.istMac) || (P.istMac && e.metaKey && /Left|Right/.test(k))) return false;
    if (b && mod && !e.shiftKey && (k === "Home" || k === "End")) { e.preventDefault(); marke(d, rand(d.bloecke[k === "Home" ? 0 : d.bloecke.length - 1], k === "End"), k === "End"); return true; }
    var s = window.getSelection(); if (!s.rangeCount || !el.contains(s.focusNode)) return false;
    var f = K.versatz(el, s.focusNode, s.focusOffset), len = el.textContent.length, fest = s.isCollapsed, ri = /Left|Up|Home/.test(k) ? -1 : 1, hoch = k === "ArrowUp" || k === "ArrowDown";
    if (/^Page/.test(k) && !e.shiftKey && !mod) { if (!seitenweise(d, el, f, ri)) return false; e.preventDefault(); return true; }
    var laufend = textig(b) && el._key === b.id + ":t";
    if (laufend && (e.shiftKey || mod || /^Page/.test(k) || (fest && /Left|Right/.test(k) && (ri < 0 ? f === 0 : f === len)))) {
      if (!fest && !e.shiftKey) return false;
      // Im eigenen Absatz führt die Engine; gerechnet wird nur, wo die Taste ihn verlassen kann.
      if (/Left|Right/.test(k) && (ri < 0 ? f > 0 : f < len)) return false;
      if ((k === "Home" || k === "End") && !mod) return false;
      var w = wohin(d, { id: b.id, pos: f }, e);
      if (!w) return false;
      if (w.id === b.id && !(w.pos !== f && (mod || /^Page/.test(k)))) return false;
      e.preventDefault();
      if (!e.shiftKey) { marke(d, w, ri < 0); if (ziel) ziel.eigen = true; return true; }
      setzen(d, { id: b.id, pos: K.versatz(el, s.anchorNode, s.anchorOffset) }, w); zeigen(d, w); abschliessen();
      return true;
    }
    if (!hoch || e.shiftKey || mod || !fest) return false;
    // Pfeil auf und ab: in der ersten und letzten Zeile weiter in den nächsten Absatz, bei derselben waagrechten Lage.
    var x = zielX(d, el, f), n = zeileWeiter(d, el, f, ri, x);
    if (n != null) { if (!ziel.eigen) return false; e.preventDefault(); K.auswahlSetzen(el, n, n); inBlickFeld(d, el, n); return true; }
    var halt = ziel, weiter = art[ri < 0 ? "oben" : "unten"], ging = weiter ? weiter() !== false : !!b && K.springen(d, b, ri);
    if (!ging) return false;
    e.preventDefault(); ziel = halt; ziel.eigen = true;
    var neu = document.activeElement;
    if (neu && neu !== el && neu._d === d) { n = reiheBei(d, neu, ri, x); K.auswahlSetzen(neu, n, n); inBlickFeld(d, neu, n); }
    return true;
  }
  /** Die Fläche rollt zur Schreibmarke an der Stelle n eines Felds (n < 0: an sein Ende). */
  function inBlickFeld(d, el, n) { inBlick(ort(el, n < 0 ? el.textContent.length : n)); }

  // ------------------------------------------------------------ Maus
  /** Wo die Auswahl gerade steht: der Anker für Umschalt und Klick. */
  function anker(d) {
    if (m && m.d === d) return m.a;
    var s = window.getSelection(), el = document.activeElement;
    if (!el || el._d !== d || !el._key || !s.rangeCount || !el.contains(s.anchorNode)) return null;
    var id = el._key.split(":")[0], b = block(d, id);
    return !b ? null : textig(b) && el._key === id + ":t" ? { id: id, pos: K.versatz(el, s.anchorNode, s.anchorOffset) } : { id: id, pos: null };
  }
  var BEDIENUNG = "button, a[href], input, textarea, select, label, [data-bedien], .ta-griffe, .ta-blockleiste, .pb-menue, [role=menu]";
  document.addEventListener("mousedown", function (e) {
    var d = K && K.imEditor(); ziehen = null;
    // Im Drucklayout zählt das ganze Papier, auch sein Rand und der leere Rest einer Seite.
    var b = d && e.target.closest ? e.target.closest("[data-blatt], [data-papier]") : null;
    if (!b) return;
    // Das Kontextmenü (Kopieren, Ausschneiden) gilt der Markierung: Sie bleibt beim Rechtsklick stehen.
    if (e.button === 2 && m) { e.preventDefault(); return; }
    if (e.button !== 0) return;
    ziel = null;
    if (e.target.closest(BEDIENUNG)) { beenden(); return; }
    var el = e.target.closest(".ta-ed"), s = stelleBei(d, e.clientX, e.clientY), a;
    if (e.shiftKey && s && (a = anker(d)) && (m || a.id !== s.id)) {
      e.preventDefault(); setzen(d, a, s); ziehen = { d: d, a: a };
      return;
    }
    beenden();
    if (el) {
      var id = el._key && el._key !== "titel" ? el._key.split(":")[0] : null, bl = id && block(d, id);
      if (bl) ziehen = { d: d, a: textig(bl) && el._key === id + ":t" && s && s.id === id ? s : { id: id, pos: null }, nativ: true };
      return;
    }
    // Neben oder zwischen den Absätzen: Die Schreibmarke geht an die nächste Stelle, wie in Word.
    if (s && s.pos != null && !e.target.closest(".ta-ort, .ta-bildblock, .bs")) { e.preventDefault(); marke(d, s); ziehen = { d: d, a: s }; }
  }, true);
  document.addEventListener("mousemove", function (e) {
    if (!ziehen) return;
    if (!(e.buttons & 1)) { loslassen(); return; }
    ziehen.x = e.clientX; ziehen.y = e.clientY;
    if (!ziehen.plan) ziehen.plan = requestAnimationFrame(schritt);
  }, true);
  function schritt() {
    var z = ziehen; if (!z) return;
    z.plan = 0;
    var s = stelleBei(z.d, z.x, z.y);
    if (!s) return;
    if (!m && z.nativ && s.id === z.a.id) return;
    if (!m && !z.nativ && gleich(s, z.a)) return;
    setzen(z.d, z.a, s);
    // Am Rand der Fläche rollt der Text mit, je weiter draußen, desto schneller.
    var f = flaeche(), r = f && f.getBoundingClientRect(), ueber = !r ? 0 : z.y < r.top + 24 ? z.y - r.top - 24 : z.y > r.bottom - 24 ? z.y - r.bottom + 24 : 0;
    if (ueber) { f.scrollTop += Math.max(-40, Math.min(40, ueber / 2)); z.plan = requestAnimationFrame(schritt); }
  }
  function loslassen() {
    var z = ziehen; if (!z) return;
    if (z.plan) { cancelAnimationFrame(z.plan); schritt(); if (ziehen && ziehen.plan) cancelAnimationFrame(ziehen.plan); }
    ziehen = null; abschliessen();
  }
  document.addEventListener("mouseup", function (e) { if (e.button === 0) loslassen(); }, true);
  // Beim Ziehen will auch die Engine die Auswahl führen: Es gilt der Bereich.
  document.addEventListener("selectionchange", function () { if (m && ziehen) malen(true); });
  // Markierten Text mit der Maus zu verschieben, ginge am Modell vorbei.
  document.addEventListener("dragstart", function (e) { var z = e.target.nodeType === 3 ? e.target.parentElement : e.target; if (z && z.closest && z.closest("[data-blatt]") && !z.closest("[draggable=true]")) e.preventDefault(); }, true);
  // Wer in ein Feld geht, beendet den Bereich.
  document.addEventListener("focusin", function (e) { if (m && !ziehen && e.target !== blatt() && e.target.closest("[data-blatt]")) beenden(); }, true);

  P.bereich = {
    anbinden: function (kern) { K = kern; },
    aktiv: aktiv, beenden: beenden, imFeld: imFeld, alles: alles, bloecke: bloecke, enden: enden, loeschen: loeschen, zeigen: zeigen,
    zeichenAn: zeichenAn, zeichenSetzen: zeichenSetzen,
    markeZeigen: inBlickFeld, inBlick: inBlick,
    /** Nach jedem Zeichnen: Die Auswahl steht wieder da, ohne den Fokus aus einem Menü zu holen. */
    nachBau: function (d) {
      if (!m) return;
      if (m.d !== d || K.index(d, m.a.id) < 0 || K.index(d, m.f.id) < 0) { beenden(); return; }
      var akt = document.activeElement;
      malen(!(akt === document.body || akt === blatt()));
    },
    /** Zurück in den Text (Esc in der Leiste): Das Blatt bekommt den Fokus wieder. */
    fokus: function () { if (m) malen(); },
    merken: function (d) { return aktiv(d) ? { a: m.a, f: m.f } : null; },
    laden: function (d, s) { if (block(d, s.a.id) && block(d, s.f.id)) { m = { d: d, a: s.a, f: s.f }; P.danach(function () { if (m && m.d === d) malen(); }); } }
  };
})();
