/* Ausschneiden, Kopieren und Einfügen im Text (ab 1.4.0).
 *
 * Kopiert wird als einfacher Text und als schlichtes HTML (Überschriften, Listen, Zitate, Tabellen, Fett,
 * Kursiv, Links): So kommt ein Ausschnitt mit seinen Formaten in Word, LibreOffice oder einer E-Mail an.
 * Für das Einfügen im selben Programm merkt sich diese Datei die Blöcke selbst (gemerkt). Passt der Text der
 * Zwischenablage noch dazu, kommen sie genau so zurück, auch Bilder und Fußnoten.
 *
 * Fremdes HTML erreicht den Browser nie, auch nicht zum Lesen: Ein eigener kleiner Leser (baum) macht daraus
 * einen Baum aus Namen, wenigen Angaben und Text. Heraus kommen nur Blöcke aus Text mit den Zeichenformaten,
 * die Publisher kennt. So läuft nichts und lädt nichts, und die Oberfläche bleibt ohne Ausnahme bei ihrer Regel,
 * nie HTML aus Zeichenketten zu bauen (Trusted Types). Links gelten nur mit http:// oder https:// und einem
 * gewöhnlichen Rechnernamen (wie link_pruefen im Kern). */
(function () {
  "use strict";
  var K = null, gemerkt = null, ohneFormat = 0;
  var MAX_FORMATE = 900; // der Kern nimmt je Block höchstens 1000
  function textig(b) { return !!K.TEXTARTIG[b.art]; }
  function formate(b, feld) { return P.inline.liste(b, feld || "t"); }

  // ------------------------------------------------------------ Kopieren
  /** Ein Stück eines Blocks als eigener Absatz derselben Art. */
  function stueck(b, feld, text, von, bis) {
    var q = { daten: { formate: {} } }, aus = { id: b.id, art: feld === "t" && textig(b) ? b.art : "absatz", text: text.slice(von, bis), daten: {} };
    if (aus.art === b.art) ["ebene", "nummeriert", "ausrichtung"].forEach(function (k) { if ((b.daten || {})[k] != null) aus.daten[k] = b.daten[k]; });
    q.daten.formate.t = K.klon(formate(b, feld));
    P.inline.teilen(q, { daten: {} }, "t", bis, bis);
    var rest = { daten: aus.daten };
    P.inline.teilen(q, rest, "t", von, von);
    return aus;
  }
  function ausschnitt(d) {
    if (P.bereich.aktiv(d)) {
      var e = P.bereich.enden(d);
      return d.bloecke.slice(e.vi, e.bi + 1).map(function (b, i, l) {
        if (!textig(b)) return K.klon(b);
        var von = i === 0 && e.vp != null ? e.vp : 0, bis = i === l.length - 1 && e.bp != null ? e.bp : b.text.length;
        return von === 0 && bis === b.text.length ? K.klon(b) : stueck(b, "t", b.text, von, bis);
      }).filter(function (b, i, l) { return !(l.length > 1 && i === l.length - 1 && textig(b) && !b.text); });
    }
    var el = document.activeElement;
    if (!el || el._d !== d || !el._key) return null;
    var s = K.auswahlLesen(el), p = el._key.indexOf(":"), b = p < 0 ? null : d.bloecke[K.index(d, el._key.slice(0, p))];
    if (!s || s.a === s.e) return null;
    return [b ? stueck(b, el._key.slice(p + 1), el.textContent, s.a, s.e) : { art: "absatz", text: el.textContent.slice(s.a, s.e), daten: {} }];
  }
  function esc(s) { return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;"); }
  var TAG = { fett: "strong", kursiv: "em", unterstrichen: "u", durchgestrichen: "s" };
  function zeilenHtml(text, l) {
    return P.inline.teile(text, l).map(function (s) {
      return s.text && s.formate.reduce(function (x, f) { return TAG[f.art] ? "<" + TAG[f.art] + ">" + x + "</" + TAG[f.art] + ">" : f.art === "link" ? '<a href="' + esc(f.wert) + '">' + x + "</a>" : x; }, esc(s.text).replace(/\n/g, "<br>"));
    }).join("");
  }
  function alsHtml(bl) {
    var aus = [], liste = null;
    bl.forEach(function (b) {
      var dt = b.daten || {}, x = zeilenHtml(b.text || "", formate(b)), rand = dt.ausrichtung === "zentriert" ? ' style="text-align:center"' : dt.ausrichtung === "blocksatz" ? ' style="text-align:justify"' : "";
      var art = b.art === "liste" ? (dt.nummeriert ? "ol" : "ul") : null;
      if (liste && liste !== art) { aus.push("</" + liste + ">"); liste = null; }
      if (art) { if (!liste) aus.push("<" + art + ">"); liste = art; aus.push("<li>" + x + "</li>"); return; }
      if (b.art === "ueberschrift") { var n = Math.max(1, Math.min(4, dt.ebene || 2)); aus.push("<h" + n + rand + ">" + x + "</h" + n + ">"); }
      else if (b.art === "zitat") aus.push("<blockquote><p>" + x + "</p>" + (dt.von ? "<p>" + esc(dt.von) + "</p>" : "") + "</blockquote>");
      else if (b.art === "tabelle") aus.push("<table>" + String(b.text).split("\n").map(function (r, i) { return "<tr>" + r.split("\t").map(function (c) { var z = i ? "td" : "th"; return "<" + z + ">" + esc(c) + "</" + z + ">"; }).join("") + "</tr>"; }).join("") + "</table>");
      else if (b.art === "schritte" || b.art === "checkliste") { var l = b.art === "schritte" ? "ol" : "ul"; aus.push("<" + l + ">" + String(b.text).split("\n").map(function (r) { return "<li>" + esc(r) + "</li>"; }).join("") + "</" + l + ">"); }
      else if (b.art === "trennlinie") aus.push("<hr>");
      else if (b.art === "spalten") [x, dt.spalten === 3 ? esc(dt.mitte || "") : "", esc(dt.rechts || "")].forEach(function (s) { if (s) aus.push("<p>" + s.replace(/\n/g, "<br>") + "</p>"); });
      else if (x || textig(b)) aus.push("<p" + rand + ">" + x + "</p>");
    });
    if (liste) aus.push("</" + liste + ">");
    return aus.join("");
  }
  function alsKlartext(bl) {
    return bl.map(function (b) { var dt = b.daten || {}; return b.art === "spalten" ? [b.text, dt.spalten === 3 ? dt.mitte : "", dt.rechts].filter(Boolean).join("\n") : b.text || ""; }).join("\n");
  }
  function kopieren(e) {
    var d = K && K.imEditor(), bl = d && e.clipboardData && !e.defaultPrevented && inText(d, e) ? ausschnitt(d) : null;
    if (!bl || !bl.length) return;
    e.preventDefault();
    var klar = alsKlartext(bl), einzeln = bl.length === 1 && textig(bl[0]);
    e.clipboardData.setData("text/plain", klar);
    e.clipboardData.setData("text/html", einzeln ? zeilenHtml(bl[0].text, formate(bl[0])) : alsHtml(bl));
    gemerkt = { klar: klar, bloecke: bl };
    if (e.type !== "cut") return;
    if (P.bereich.aktiv(d)) { P.bereich.loeschen(d); return; }
    var el = document.activeElement, s = K.auswahlLesen(el);
    K.sichern(d); ersetzen(d, el, s.a, s.e, "", []);
  }
  /** Geht es um den Text im Blatt (und nicht um ein Eingabefeld daneben)? */
  function inText(d, e) {
    if (P.bereich.aktiv(d)) return e.target === document.body || !!(e.target.closest && e.target.closest("[data-blatt]")) || document.activeElement === document.querySelector("[data-blatt]");
    var el = document.activeElement;
    return !!el && el._d === d && !!el._key;
  }

  // ------------------------------------------------------------ Einfügen
  /** Im Feld [a, e) durch Text mit Formaten ersetzen; die Schreibmarke steht danach dahinter. */
  function ersetzen(d, el, a, e, text, l) {
    var alt = el.textContent, neu = alt.slice(0, a) + text + alt.slice(e);
    P.inline.ersetzen(d, el._key, a, e, text.length, l);
    el._o.onText(neu); el._o.text = neu;
    P.inline.zeichnen(el, d, el._key, neu);
    K.auswahlSetzen(el, a + text.length, a + text.length);
    d.schnappKey = null;
    P.bereich.zeigen(d, el._key.slice(-2) === ":t" ? { id: el._key.slice(0, -2), pos: a + text.length } : null);
  }
  /** Mehrere Absätze, während die Schreibmarke im Titel steht, wie in jedem neuen Text: Die erste Zeile wird der
   *  Titel, wenn sie danach aussieht, der Rest kommt an den Anfang des Texts. Sonst stünde alles im Titel. */
  function einfuegenImTitel(d, el, bl, s) {
    var erste = (bl[0].text || "").replace(/^#\s+/, "").replace(/\s+/g, " ").trim();
    if (/^(absatz|ueberschrift)$/.test(bl[0].art) && erste && erste.length <= 120 && !/[.,;:…]["“”»]*$/.test(erste)) { ersetzen(d, el, s.a, s.e, erste, []); bl = bl.slice(1); }
    var neu = bl.map(function (x) { var n = K.klon(x); delete n.ganz; n.id = K.neueId(); n.daten = n.daten || {}; return n; }), alt = d.bloecke[0], letzt;
    if (alt && alt.art === "absatz" && !alt.text) d.bloecke.shift();
    d.bloecke = neu.concat(d.bloecke);
    letzt = neu[neu.length - 1];
    if (!textig(letzt)) { letzt = d.bloecke[neu.length]; if (!letzt || !textig(letzt)) { letzt = K.neuerBlock("absatz"); d.bloecke.splice(neu.length, 0, letzt); } }
    var pos = letzt === neu[neu.length - 1] ? letzt.text.length : 0;
    K.geaendert(d); K.blattAngleichen(d, letzt.id + ":t");
    K.fokussieren(d, letzt.id, letzt.id + ":t", pos);
    P.bereich.zeigen(d, { id: letzt.id, pos: pos });
  }
  /** Blöcke an der Schreibmarke einfügen (`vorher`: der Stand für Rückgängig ist schon gesichert). */
  function einfuegen(d, el, bl, vorher) {
    var p = el._key.indexOf(":"), b = p < 0 ? null : d.bloecke[K.index(d, el._key.slice(0, p))], feld = el._key.slice(p + 1), s = K.auswahlLesen(el) || { a: 0, e: 0 };
    if (!vorher) K.sichern(d);
    if (el._key === "titel" && bl.length > 1) return einfuegenImTitel(d, el, bl, s);
    var laufend = !!b && feld === "t" && textig(b) && !el._o.einzeilig, leer = laufend && b.art === "absatz" && !el.textContent.length;
    if (!laufend || (bl.length === 1 && textig(bl[0]) && !(leer && bl[0].art !== "absatz" && bl[0].ganz))) {
      // In eine Zelle, einen Titel oder mitten in einen Absatz: nur Text mit seinen Formaten.
      var trenner = el._o.einzeilig ? " " : "\n", text = "", l = [];
      bl.forEach(function (x, i) {
        var teil = (x.text || "").replace(el._o.einzeilig ? /[\t\r\n]+/g : /\r/g, el._o.einzeilig ? " " : "");
        if (i) text += trenner;
        if (b && teil.length === (x.text || "").length) formate(x).forEach(function (f) { l.push(Object.assign({}, f, { von: f.von + text.length, bis: f.bis + text.length })); });
        text += teil;
      });
      ersetzen(d, el, s.a, s.e, text, l);
      return;
    }
    var ganz = el.textContent, rest = { id: K.neueId(), art: b.art === "ueberschrift" ? "absatz" : b.art, text: ganz.slice(s.e), daten: {} };
    if ((b.daten || {}).nummeriert) rest.daten.nummeriert = true;
    if ((b.daten || {}).ausrichtung) rest.daten.ausrichtung = b.daten.ausrichtung;
    P.inline.teilen(b, rest, "t", s.a, s.e); b.text = ganz.slice(0, s.a);
    var neu = bl.map(function (x) { var n = K.klon(x); delete n.ganz; n.id = K.neueId(); n.daten = n.daten || {}; return n; }), i = K.index(d, b.id), erst = neu[0];
    if (!b.text && !(b.daten || {}).von) {
      // Leer vor der Marke: Der erste eingefügte Block nimmt den Platz ein.
      if (textig(erst)) { b.art = erst.art; b.text = erst.text; b.daten = erst.daten; neu.shift(); }
      else { d.bloecke.splice(i, 1); i--; }
    } else if (textig(erst)) { P.inline.verbinden(b, erst, b.text.length); b.text += erst.text; neu.shift(); }
    var letzt = neu.length ? neu[neu.length - 1] : b, pos;
    if (textig(letzt)) { pos = letzt.text.length; if (rest.text) { P.inline.verbinden(letzt, rest, pos); letzt.text += rest.text; } }
    else { neu.push(rest); if (!rest.text) { rest.art = "absatz"; rest.daten = {}; } letzt = rest; pos = 0; }
    d.bloecke.splice.apply(d.bloecke, [i + 1, 0].concat(neu));
    K.geaendert(d); K.blattAngleichen(d, letzt.id + ":t");
    K.fokussieren(d, letzt.id, letzt.id + ":t", pos);
    P.bereich.zeigen(d, { id: letzt.id, pos: pos });
  }
  function sauber(s) { return String(s || "").replace(/\r\n?/g, "\n").replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f\ufeff\ufffe\uffff]/g, ""); }
  /** Jede Zeile ein Absatz; leere Zeilen trennen nur (den Abstand setzt das Theme). */
  function ausKlartext(s) { return s.split("\n").filter(function (z) { return z.trim(); }).map(function (z) { return { art: "absatz", text: z.replace(/\t/g, " "), daten: {} }; }); }
  /** Das Einfügen in ein Feld (Ereignis paste); nur Text, wenn das Feld keine Formate kennt oder ohne Format gewünscht ist. */
  function einfuegenAus(e, el) {
    var c = e.clipboardData || window.clipboardData, d = el._d, klar = sauber(c.getData("text/plain")), html = Date.now() - ohneFormat < 1000 ? "" : c.getData("text/html") || "";
    var geloescht = Date.now() - P.ablage.ersetzt < 1000; P.ablage.ersetzt = 0; ohneFormat = ohneFormat && Date.now() - ohneFormat < 1000 ? ohneFormat : 0;
    e.preventDefault();
    var bl = null;
    if (!ohneFormat && gemerkt && klar === gemerkt.klar) bl = gemerkt.bloecke;
    else if (html) { try { bl = ausHtml(sauber(html)); } catch (f) { bl = null; } }
    if (!bl || !bl.length) { bl = ausKlartext(klar); P.gestalten.eingefuegt(klar); }
    ohneFormat = 0;
    if (!bl.length) {
      // Nur Leerraum oder nichts Lesbares: War dafür eben eine Markierung gelöscht, kommt sie zurück.
      if (klar) { K.sichern(d); var s = K.auswahlLesen(el); ersetzen(d, el, s.a, s.e, el._o.einzeilig ? " " : klar, []); } else if (geloescht) K.rueckgaengig(d);
      return;
    }
    // Leerraum am Rand eines einzelnen Worts bleibt („ und “).
    if (bl.length === 1 && textig(bl[0]) && !/\n/.test(klar) && klar.trim() === bl[0].text.trim() && klar !== bl[0].text) bl = [raender(bl[0], klar)];
    einfuegen(d, el, bl, geloescht);
  }
  function raender(b, klar) {
    var vorn = klar.match(/^\s*/)[0].length - b.text.match(/^\s*/)[0].length, neu = K.klon(b);
    neu.text = klar;
    if ((neu.daten || {}).formate && neu.daten.formate.t) neu.daten.formate.t.forEach(function (f) { f.von = Math.max(0, f.von + vorn); f.bis = Math.max(0, f.bis + vorn); });
    return neu;
  }

  // ------------------------------------------------------------ Fremdes HTML lesen
  function adresse(roh) {
    var s = String(roh || "").trim(), x = s.match(/^https?:\/\/([a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)*)(?::\d{1,5})?(?:[/?#][^\s\\]*)?$/i);
    return x && s.length <= 2000 && !/[\u0000-\u001f\u007f]/.test(s) ? s : null;
  }
  var BLOCKTAG = /^(p|div|h[1-6]|ul|ol|li|blockquote|table|thead|tbody|tfoot|tr|td|th|section|article|header|footer|main|aside|figure|figcaption|dl|dt|dd|pre|hr|address|form|center|body|html)$/;
  // Was es nicht in den Text schafft, mitsamt Inhalt. Die ersten (ROH) enden erst an ihrem eigenen Schluss, egal was darin steht.
  var ROH = /^(script|style|title|textarea|xmp|iframe|noembed|noframes|noscript|template|svg|math)$/, WEG = /^(head|object|button|select|audio|video|canvas|picture|map)$/;
  var LEER = /^(area|base|br|col|embed|hr|img|input|link|meta|param|source|track|wbr)$/;
  var ZEICHEN = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: "\u00a0", shy: "\u00ad", auml: "ä", ouml: "ö", uuml: "ü", Auml: "Ä", Ouml: "Ö", Uuml: "Ü", szlig: "ß", eacute: "é", egrave: "è", ecirc: "ê", agrave: "à", aacute: "á", acirc: "â", ccedil: "ç", iacute: "í", ntilde: "ñ", oacute: "ó", ocirc: "ô", ucirc: "û", uacute: "ú",
    euro: "€", pound: "£", copy: "©", reg: "®", trade: "™", deg: "°", sect: "§", middot: "·", bull: "•", hellip: "…", ndash: "–", mdash: "—", lsquo: "‘", rsquo: "’", sbquo: "‚", ldquo: "“", rdquo: "”", bdquo: "„", laquo: "«", raquo: "»", lsaquo: "‹", rsaquo: "›", times: "×", frac12: "½", ensp: " ", emsp: " ", thinsp: " ", iexcl: "¡", iquest: "¿" };
  function entwerten(s) {
    return s.replace(/&(?:#(\d{1,7})|#[xX]([0-9a-fA-F]{1,6})|([A-Za-z]{2,8}\d{0,2}));?/g, function (ganz, dez, hex, name) {
      if (name) return Object.prototype.hasOwnProperty.call(ZEICHEN, name) ? ZEICHEN[name] : ganz;
      var n = dez ? +dez : parseInt(hex, 16);
      return n > 0 && n <= 0x10ffff && !(n >= 0xd800 && n <= 0xdfff) ? sauber(String.fromCodePoint(n)) : "";
    });
  }
  function stil(s) { var aus = {}; String(s || "").split(";").forEach(function (x) { var i = x.indexOf(":"); if (i > 0) aus[x.slice(0, i).trim().toLowerCase()] = x.slice(i + 1).trim().toLowerCase(); }); return aus; }
  /** HTML als Baum: {tag, a: {href, style, class, align}, k: [Kinder]}; Text steht als Zeichenkette darin. */
  function baum(html) {
    var wurzel = { tag: "body", a: {}, k: [] }, stapel = [wurzel], i = 0, n = html.length, klein = html.toLowerCase(), daneben = 0, marke = /<(\/?)([a-zA-Z][^\s\/>]*)((?:[^>"']|"[^"]*"|'[^']*')*)>/y;
    function oben() { return stapel[stapel.length - 1]; }
    function text(s) { if (s) oben().k.push(entwerten(s)); }
    /** Schließt bis einschließlich zum nächsten offenen `was`, aber nie über `bis` hinaus. */
    function zu(was, bis) { for (var j = stapel.length - 1; j > 0; j--) { if (was.test(stapel[j].tag)) { stapel.length = j; return; } if (bis && bis.test(stapel[j].tag)) return; } }
    while (i < n) {
      var l = html.indexOf("<", i);
      if (l < 0) { text(html.slice(i)); break; }
      text(html.slice(i, l));
      if (html.startsWith("<!--", l)) { var e = html.indexOf("-->", l + 4); i = e < 0 ? n : e + 3; continue; }
      if (html[l + 1] === "!" || html[l + 1] === "?") { var g = html.indexOf(">", l); i = g < 0 ? n : g + 1; continue; }
      marke.lastIndex = l;
      var m = marke.exec(html);
      // Ein „<“ ohne Marke ist Text. Häuft es sich, ist das kein HTML mehr: Der Rest gilt als Text, damit das Lesen schnell bleibt.
      if (!m) { if (++daneben > 200) { text(html.slice(l)); break; } text("<"); i = l + 1; continue; }
      i = marke.lastIndex;
      var tag = m[2].toLowerCase(), roh = m[3];
      if (m[1]) { zu(new RegExp("^" + tag.replace(/[^a-z0-9]/g, ".") + "$"), /^(td|th|table)$/.test(tag) ? null : /^(td|th|table)$/); continue; }
      if (ROH.test(tag)) { if (/\/\s*$/.test(roh)) continue; var ende = klein.indexOf("</" + tag, i); i = ende < 0 ? n : (html.indexOf(">", ende) + 1 || n); continue; }
      // Was HTML ohne Schlussmarke erlaubt: Ein neuer Absatz, Punkt oder eine Zelle schließt den davor.
      if (BLOCKTAG.test(tag)) zu(/^p$/, /^(li|td|th|blockquote|div)$/);
      if (tag === "li") zu(/^li$/, /^(ul|ol)$/);
      if (tag === "td" || tag === "th") zu(/^(td|th)$/, /^table$/);
      if (tag === "tr") zu(/^tr$/, /^table$/);
      var a = {};
      roh.replace(/([a-zA-Z-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))/g, function (x, name, d, s, o) { name = name.toLowerCase(); if (/^(href|style|class|align)$/.test(name) && !(name in a)) a[name] = entwerten(d != null ? d : s != null ? s : o); return ""; });
      var neu = { tag: tag, a: a, s: stil(a.style), k: [] };
      oben().k.push(neu);
      if (!LEER.test(tag) && stapel.length < 400) stapel.push(neu);
    }
    return wurzel;
  }
  /** Der reine Text eines Teilbaums; Absätze darin trennt ein Leerzeichen. */
  function inhalt(x) { return typeof x === "string" ? x : x.k.map(inhalt).join("") + (/^(br|p|div|li)$/.test(x.tag) ? " " : ""); }
  function alle(x, tag, tief) { var aus = []; x.k.forEach(function (y) { if (typeof y === "string") return; if (tag.test(y.tag)) aus.push(y); else if (!tief || !tief.test(y.tag)) aus = aus.concat(alle(y, tag, tief)); }); return aus; }

  function ausHtml(html) {
    var aus = [], jetzt = null;
    function neu(art, daten) { jetzt = { art: art, text: "", daten: daten || {}, ganz: true, l: [] }; }
    function fertig() {
      var b = jetzt; jetzt = null;
      if (!b) return;
      var vorn = b.text.match(/^[\s\u00a0]*/)[0].length, text = b.text.replace(/^[\s\u00a0]+|[\s\u00a0]+$/g, "");
      if (!text) return;
      b.text = text;
      var l = b.l.map(function (f) { return Object.assign(f, { von: Math.max(0, f.von - vorn), bis: Math.min(text.length, f.bis - vorn) }); }).filter(function (f) { return f.bis > f.von; });
      if (l.length <= MAX_FORMATE) l.forEach(function (f) { P.inline.bereichSetzen(b, "t", f.von, f.bis, f.art, f.wert, false); });
      delete b.l; aus.push(b);
    }
    function form(x, f) {
      var s = x.s, tag = x.tag, n = Object.assign({}, f), w = s["font-weight"], z = (s["text-decoration"] || "") + " " + (s["text-decoration-line"] || "");
      if (tag === "b" || tag === "strong") n.fett = true;
      if (tag === "i" || tag === "em" || tag === "cite") n.kursiv = true;
      if (tag === "u" || tag === "ins") n.unterstrichen = true;
      if (tag === "s" || tag === "strike" || tag === "del") n.durchgestrichen = true;
      if (w) n.fett = w === "bold" || w === "bolder" || +w >= 600;
      if (s["font-style"]) n.kursiv = /^(italic|oblique)/.test(s["font-style"]);
      if (/underline/.test(z)) n.unterstrichen = true;
      if (/line-through/.test(z)) n.durchgestrichen = true;
      if (tag === "a") { var a = adresse(x.a.href); if (a) { n.link = a; n.unterstrichen = false; } }
      // Ein Link ist von sich aus unterstrichen, eine Überschrift fett: Beides zählt nicht als eigenes Format.
      if (n.link) n.unterstrichen = false;
      if (jetzt && jetzt.art === "ueberschrift") n.fett = false;
      return n;
    }
    function schreiben(s, f, roh) {
      if (!roh) {
        s = s.replace(/[ \t\r\n\f]+/g, " ");
        if (!jetzt && s === " ") return;
        if ((!jetzt || !jetzt.text || /[ \n]$/.test(jetzt.text)) && s[0] === " ") s = s.slice(1);
      }
      if (!s) return;
      if (!jetzt) neu("absatz");
      var von = jetzt.text.length, bis = von + s.length; jetzt.text += s;
      ["fett", "kursiv", "unterstrichen", "durchgestrichen"].forEach(function (k) { if (f[k]) jetzt.l.push({ von: von, bis: bis, art: k }); });
      if (f.link) jetzt.l.push({ von: von, bis: bis, art: "link", wert: f.link });
    }
    function richtung(x) { var r = x.s["text-align"] || x.a.align; return r === "center" ? { ausrichtung: "zentriert" } : r === "justify" ? { ausrichtung: "blocksatz" } : {}; }
    /** Listen aus Word sind Absätze mit „mso-list“; die Marke davor („·“, „1.“) steht in einem eigenen Bereich. */
    function wordListe(x) {
      if (!/^l\d/.test(x.s["mso-list"] || "")) return null;
      var text = "";
      (function weg(y) { y.k = y.k.filter(function (z) { if (typeof z === "string") return true; if (/^ignore/.test(z.s["mso-list"] || "")) { text += inhalt(z); return false; } weg(z); return true; }); })(x);
      return { nummeriert: /^\s*(\d+|[a-z]{1,4})[.)]/i.test(text) };
    }
    function tabelle(x) {
      var reihen = alle(x, /^tr$/, /^table$/).map(function (r) { return alle(r, /^t[dh]$/, /^table$/).map(function (c) { return inhalt(c).replace(/[\s\u00a0]+/g, " ").trim(); }); }).filter(function (r) { return r.some(Boolean); });
      var n = Math.max.apply(null, [0].concat(reihen.map(function (r) { return r.length; })));
      // Eine Spalte ist meist nur ein Gerüst: Ihr Inhalt kommt als Absätze.
      if (n < 2) return false;
      fertig(); aus.push({ art: "tabelle", text: reihen.map(function (r) { while (r.length < n) r.push(""); return r.join("\t"); }).join("\n"), daten: {}, ganz: true });
      return true;
    }
    (function geh(wurzel, f, lage) {
      wurzel.k.forEach(function (x) {
        if (typeof x === "string") { schreiben(x, f, lage.roh); return; }
        var tag = x.tag, l = Object.assign({}, lage);
        if (WEG.test(tag) || x.s.display === "none") return;
        if (tag === "br") { if (jetzt) jetzt.text = jetzt.text.replace(/ $/, "") + "\n"; return; }
        if (tag === "table" && tabelle(x)) return;
        if (tag === "hr") { fertig(); aus.push({ art: "trennlinie", text: "", daten: {}, ganz: true }); return; }
        if (!BLOCKTAG.test(tag)) { geh(x, form(x, f), l); return; }
        // Ein Blockelement beginnt einen eigenen Absatz; der erste in einem Listenpunkt (<li><p>) gehört noch zu ihm.
        var h = tag.match(/^h([1-6])$/), word = /^(p|div|li)$/.test(tag) ? wordListe(x) : null, imPunkt = lage.punkt && jetzt && !jetzt.text && /^(p|div)$/.test(tag);
        if (/^(p|div)$/.test(tag) && /(^|\s)MsoTitle/.test(x.a.class || "")) h = [0, 1];
        if (!imPunkt) fertig();
        l.punkt = tag === "li" || (imPunkt && lage.punkt);
        if (tag === "ol" || tag === "ul") l.nummeriert = tag === "ol";
        if (tag === "pre") l.roh = true;
        if (tag === "blockquote") l.zitat = true;
        if (h) neu("ueberschrift", Object.assign({ ebene: Math.min(4, +h[1]) }, richtung(x)));
        else if (word) neu("liste", word);
        else if (tag === "li") neu("liste", { nummeriert: !!lage.nummeriert });
        else if (/^(p|div|dt|dd|pre|figcaption|address|td|th)$/.test(tag) && !imPunkt) neu(l.zitat ? "zitat" : "absatz", richtung(x));
        geh(x, form(x, f), l);
        if (!imPunkt) fertig();
      });
    })(baum(html), {}, {});
    fertig();
    return aus;
  }

  document.addEventListener("copy", kopieren);
  document.addEventListener("cut", kopieren);
  // Strg+Umschalt+V fügt ohne Formate ein (wie „Nur den Text übernehmen“ in Word).
  document.addEventListener("keydown", function (e) { if ((e.ctrlKey || e.metaKey) && e.shiftKey && !e.altKey && /^v$/i.test(e.key)) ohneFormat = Date.now(); }, true);

  P.ablage = { ersetzt: 0, anbinden: function (kern) { K = kern; }, einfuegen: einfuegenAus, ausHtml: ausHtml, alsHtml: alsHtml };
})();
