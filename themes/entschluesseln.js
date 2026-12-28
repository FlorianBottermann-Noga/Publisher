/* Publisher: verschlüsselte Beiträge und Seiten der statischen Website öffnen (E12, ab 1.0.0;
 * src/statik/verschluesselung.rs, docs/UMBAU.md 12.2).
 *
 * Die Seite trägt `<section class="verschluesselt" data-salz data-runden data-iv data-inhalt
 * data-falsch data-oeffnet>` mit einem Formular, dessen Feld keinen Namen hat. Nach dem Absenden:
 *
 *   K        = PBKDF2-SHA-256(NFC(Passwort), Salz, Runden), 32 Bytes
 *   Klartext = AES-256-GCM öffnen mit K, IV und den Zusatzdaten "publisher/1|<adresse>"
 *
 * Der Klartext ist JSON `{html, bilder}`. `bilder` nennt je Prüfsumme, wie sie in den Bildadressen
 * steht, die verschlüsselte Datei (`/medien/<sha>.bin`), ihren Schlüssel, IV und Medientyp; daraus
 * werden `data:`-Adressen (die Richtlinie erlaubt `img-src 'self' data:`).
 *
 * Eingesetzt wird über DOMParser, nie über innerHTML. Der Bau prüft das HTML, bevor er es
 * verschlüsselt; das Skript lässt zusätzlich Skripte, Stile, Ereignisattribute und
 * `javascript:`-Adressen weg. Der Inhalt ersetzt die Section; dann meldet `publisher:inhalt` (an
 * <main>, mit `bubbles`), dass Großansicht und Einbettungen nachbinden können (`basis.js`). K liegt
 * bis zum Schließen des Tabs in sessionStorage (unter dem Salz): Wer die Seite neu lädt, muss das
 * Passwort nicht noch einmal eingeben. Das Passwort selbst bleibt nirgends.
 *
 * Ohne Web Crypto (sehr alte Browser, Seiten ohne sichere Herkunft) tut das Skript nichts. */
(function () {
  "use strict";
  var abschnitt = document.querySelector("section.verschluesselt[data-salz][data-runden][data-iv][data-inhalt]");
  if (!abschnitt || !window.crypto || !window.crypto.subtle || !window.TextEncoder || !window.TextDecoder || !window.DOMParser) return;
  var form = abschnitt.querySelector("form.entschluesseln");
  var feld = form && form.querySelector("input[type=password]");
  var status = abschnitt.querySelector(".entschluesseln-status");
  var runden = parseInt(abschnitt.getAttribute("data-runden"), 10);
  if (!form || !feld || !(runden >= 100000 && runden <= 10000000)) return;

  var subtle = window.crypto.subtle;
  var kodierer = new TextEncoder();
  var salz = abschnitt.getAttribute("data-salz");
  var SPEICHER = "publisher:schluessel:" + salz;
  var BILD = /^\/medien\/([0-9a-f]{64})(?:-[0-9]+)?\.(?:jpg|png|gif|webp)$/;
  var DATEI = /^\/medien\/[0-9a-f]{64}\.bin$/;
  var TYP = /^image\/(?:jpeg|png|gif|webp)$/;

  function bytes(b64) {
    var s = window.atob(b64), a = new Uint8Array(s.length);
    for (var i = 0; i < s.length; i++) a[i] = s.charCodeAt(i);
    return a;
  }
  function base64(a) {
    var s = "";
    for (var i = 0; i < a.length; i += 0x8000) s += String.fromCharCode.apply(null, a.subarray(i, i + 0x8000));
    return window.btoa(s);
  }
  /* Die Adresse der Seite, wie der Bau sie bindet: mit `/` am Ende, ohne `index.html`. */
  function adresse() {
    var p = window.location.pathname;
    return p.slice(-10) === "index.html" ? p.slice(0, -10) : p;
  }
  function melden(text) {
    if (!status) return;
    status.textContent = "";
    window.setTimeout(function () { status.textContent = text || ""; }, 30);
  }

  function ableiten(passwort) {
    var p = passwort.normalize ? passwort.normalize("NFC") : passwort;
    return subtle.importKey("raw", kodierer.encode(p), "PBKDF2", false, ["deriveBits"]).then(function (basis) {
      return subtle.deriveBits({ name: "PBKDF2", hash: "SHA-256", salt: bytes(salz), iterations: runden }, basis, 256);
    }).then(function (b) { return new Uint8Array(b); });
  }
  function oeffnen(schluessel, iv, daten, zusatz) {
    return subtle.importKey("raw", schluessel, "AES-GCM", false, ["decrypt"]).then(function (k) {
      return subtle.decrypt({ name: "AES-GCM", iv: iv, additionalData: kodierer.encode(zusatz) }, k, daten);
    }).then(function (b) { return new Uint8Array(b); });
  }

  /* Ein verschlüsseltes Bild als `data:`-Adresse; `null`, wenn es fehlt oder nicht passt. */
  function bildLaden(angabe) {
    if (!angabe || !DATEI.test(angabe.datei || "") || !TYP.test(angabe.typ || "")) return Promise.resolve(null);
    return window.fetch(angabe.datei, { credentials: "same-origin" }).then(function (r) {
      if (!r.ok) throw new Error("HTTP " + r.status);
      return r.arrayBuffer();
    }).then(function (d) {
      return oeffnen(bytes(angabe.schluessel), bytes(angabe.iv), new Uint8Array(d), "publisher/1|bild");
    }).then(function (b) {
      return "data:" + angabe.typ + ";base64," + base64(b);
    }).catch(function () { return null; });
  }

  /* Bilder nur geschützter Inhalte: Ihre Adressen gibt es im Web-Ordner nicht, nur die
     verschlüsselte Datei. Jedes wird einmal geholt, auch wenn es mehrfach vorkommt. */
  function bilderEinsetzen(wurzel, bilder) {
    var geholt = {}, arbeit = [];
    function holen(sha) { if (!geholt[sha]) geholt[sha] = bildLaden(bilder[sha]); return geholt[sha]; }
    Array.prototype.forEach.call(wurzel.querySelectorAll("img[src], a[href]"), function (el) {
      var bild = el.tagName === "IMG";
      var m = BILD.exec(el.getAttribute(bild ? "src" : "href") || "");
      if (!m || !Object.prototype.hasOwnProperty.call(bilder, m[1])) return;
      if (bild) { el.removeAttribute("srcset"); el.removeAttribute("sizes"); }
      arbeit.push(holen(m[1]).then(function (d) {
        if (bild) { if (d) el.setAttribute("src", d); else el.removeAttribute("src"); }
        // Ein Link auf ein Bild verliert seine Adresse: Einen Link auf eine `data:`-Adresse öffnen
        // Browser nicht, und das Bild steht ja schon da.
        else el.removeAttribute("href");
      }));
    });
    return Promise.all(arbeit);
  }

  /* Was das Skript nie übernimmt, auch wenn der Bau es schon ausschließt. */
  function saeubern(wurzel) {
    Array.prototype.forEach.call(wurzel.querySelectorAll("script, style, link, meta, base, object, embed"), function (x) { x.parentNode.removeChild(x); });
    Array.prototype.forEach.call(wurzel.querySelectorAll("*"), function (el) {
      Array.prototype.slice.call(el.attributes).forEach(function (a) {
        var n = a.name.toLowerCase();
        if (n.indexOf("on") === 0 || n === "style" || (/^(href|src|action|formaction|xlink:href)$/.test(n) && /^\s*javascript:/i.test(a.value))) el.removeAttribute(a.name);
      });
    });
  }

  function einsetzen(inhalt) {
    var dok = new DOMParser().parseFromString("<!doctype html><html><body>" + String(inhalt.html || "") + "</body></html>", "text/html");
    var koerper = dok.body;
    saeubern(koerper);
    Array.prototype.forEach.call(koerper.querySelectorAll("template"), function (t) { saeubern(t.content); });
    return bilderEinsetzen(koerper, inhalt.bilder && typeof inhalt.bilder === "object" ? inhalt.bilder : {}).then(function () {
      var main = abschnitt.parentNode;
      var teile = document.createDocumentFragment();
      while (koerper.firstChild) teile.appendChild(document.adoptNode(koerper.firstChild));
      main.replaceChild(teile, abschnitt);
      main.dispatchEvent(new CustomEvent("publisher:inhalt", { bubbles: true }));
      // Der Fokus geht an den Anfang des Inhalts, damit Screenreader dort weiterlesen.
      var h = main.querySelector("h1, h2");
      if (h) { h.setAttribute("tabindex", "-1"); h.focus({ preventScroll: true }); }
    });
  }

  function versuchen(k, merken) {
    return oeffnen(k, bytes(abschnitt.getAttribute("data-iv")), bytes(abschnitt.getAttribute("data-inhalt")), "publisher/1|" + adresse()).then(function (klar) {
      var inhalt = JSON.parse(new TextDecoder().decode(klar));
      if (merken) { try { window.sessionStorage.setItem(SPEICHER, base64(k)); } catch (x) { /* ohne Speicher eben jedes Mal */ } }
      return einsetzen(inhalt);
    });
  }

  var fehler = null;
  function falsch() {
    if (!fehler) {
      fehler = document.createElement("p");
      fehler.className = "fehler";
      fehler.id = "entschluesseln-fehler";
      fehler.setAttribute("role", "alert");
      form.parentNode.insertBefore(fehler, form);
    }
    fehler.textContent = abschnitt.getAttribute("data-falsch") || "";
    feld.setAttribute("aria-invalid", "true");
    feld.setAttribute("aria-describedby", "entschluesseln-fehler");
    feld.focus();
    feld.select();
  }

  // Schon in diesem Tab geöffnet?
  var gemerkt = null;
  try { gemerkt = window.sessionStorage.getItem(SPEICHER); } catch (x) { gemerkt = null; }
  if (gemerkt) {
    versuchen(bytes(gemerkt), false).catch(function () {
      try { window.sessionStorage.removeItem(SPEICHER); } catch (x) { /* nichts */ }
    });
  }

  var laeuft = false;
  form.addEventListener("submit", function (e) {
    e.preventDefault();
    if (laeuft || !feld.value) return;
    laeuft = true;
    form.setAttribute("aria-busy", "true");
    melden(abschnitt.getAttribute("data-oeffnet"));
    ableiten(feld.value).then(function (k) { return versuchen(k, true); }).catch(function () {
      laeuft = false;
      form.removeAttribute("aria-busy");
      melden("");
      falsch();
    });
  });
})();
