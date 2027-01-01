/* Test-Attrappe des Publisher-Kerns, NUR für die Browser-Vorschau
 * (node werkzeuge/oberflaeche-pruefen.mjs, dann dist-vorschau/) und die
 * Ablauftests. Wird nie ausgeliefert. Alle Namen, Adressen und Inhalte sind
 * erfunden (Alex Beispiel, @example.org).
 *
 * Die Dateien dieses Ordners werden in Namensfolge zu attrappe.js
 * zusammengefügt. Dieser Kern stellt bereit:
 *   A.befehl(name, fn)         einen Befehl beantworten (fn(argumente, zustand, A))
 *   A.befehlFn(name)           die bisher registrierte Funktion eines Befehls (zum Erweitern
 *                              in einer späteren Datei, die ihn neu registriert)
 *   A.saat(schluessel, wert)   Anfangsdaten für einen Bereich
 *   A.hochladen(url, felder, fortschritt), A.gesund()   Uploads und Lebenszeichen
 *   A.ruhig(ms)                erfüllt sich, sobald kein Befehl und kein Upload mehr läuft (höchstens
 *                              nach `ms`; für die Ablauftests)
 *   A.werkstatt(name, argumente)   ein Befehl der Werkstatt (wie POST /api/werkstatt)
 *   A.werkstattAendern(f)      den Stand der Werkstatt ändern (für Ablauftests)
 *   A.werkstattBefehl(name, fn)   einen Befehl der Werkstatt beantworten (fn(argumente, stand, A); `stand`
 *                              ist der Stand der Werkstatt wie werkstatt.json, Änderungen daran bleiben);
 *                              A.fassung und A.wurzel nennen Fassung und Ordner der Werkstatt
 *   A.abgelegtOhneVerlauf      was werkstatt_schluessel_kopieren zuletzt „ohne Verlauf“ abgelegt hat
 *                              (nur im Arbeitsspeicher, mit w.ablageOhneVerlauf)
 *   A.testAendern(f)           den Zustand der geöffneten Website ändern (für Ablauftests); vorher
 *                              laufen die Funktionen in A.vorAenderung, mit denen ein Bereich
 *                              festlegt, was er sonst erst beim ersten Befehl festlegt
 * Wie der Kern kennt die Attrappe keine Konten, Sitzungen und Rechte (docs/UMBAU.md, E4). Der Zustand
 * liegt in localStorage, damit mehrere Tabs dieselben Daten sehen.
 *
 * Werkstatt (src/werkstatt.rs, docs/UMBAU.md 12.1): Ihr Stand (wie werkstatt.json) liegt unter
 * „publisher.attrappe.werkstatt“, jede Website hat einen eigenen Zustand: die Beispielwebsite
 * „alex-beispiel“ unter „publisher.attrappe“, jede weitere unter „publisher.attrappe@<kennung>“. Eine
 * neue Website beginnt frisch (z.frisch: ohne Beispieldaten). Geöffnet ist die zuletzt geöffnete, sonst
 * die erste; ohne Website antworten die Befehle der Website mit 409 `keine_website` wie der Kern.
 *
 * Wiederherstellen vom Webspace (src/werkstatt/vom_webspace.rs): ein Vorgang im Arbeitsspeicher dieses
 * Tabs (VOM), Schritt für Schritt wie im Kern. Der Webspace sftp.example.org hat den Web-Ordner
 * /home/alex/public_html mit publisher/ daneben und drei Notfallsicherungen der Website „Stadtgarten
 * Beispiel“; /home/alex/alte-seite hat kein publisher/ (409 `kein_publisher`). Das Passwort „falsch“
 * lehnt der Server ab (424); mit dem richtigen trägt der Kern den Schlüssel des Vorgangs ein. Ohne
 * webOrdner findet die Suche public_html. Für Ablauftests (A.werkstattAendern):
 *   w.testVomAbgelaufen = true   der nächste Schritt meldet 409 `vorgang_abgelaufen`
 *   w.testVomNichtGefunden = true   die nächste Suche findet kein publisher/
 *
 * Grundeinrichtung (Werkstatt::grundeinrichtung): Name, Anrede, Ordner für die Daten und die Zustimmung zum
 * Stand der Rechtstexte (STAND_RECHTSTEXTE wie im Kern). Ein Ordner mit „OneDrive“ im Pfad gilt als
 * Cloud-Ordner (422 am Feld „datenordner“). Für Ablauftests (A.werkstattAendern):
 *   w.zustimmung = null             die Werkstatt fragt erneut nach der Zustimmung
 *   w.datenordnerErreichbar = false der gewählte Ordner für die Daten fehlt
 *
 * Adressparameter:
 *   ?neu          setzt die Werkstatt auf die Beispielwerkstatt zurück (eingerichtet, eine Website
 *                 mit den Beispieldaten); die Sprache der Oberfläche bleibt
 *   ?einrichtung  eine leere Werkstatt: Die Oberfläche beginnt mit der Einrichtung */
(function () {
  "use strict";
  var LS = "publisher.attrappe", LS_WERKSTATT = "publisher.attrappe.werkstatt", BEISPIEL = "alex-beispiel";
  var FASSUNG = "0.1.0", WURZEL = "/Users/alex/Library/Application Support/Publisher";
  // Fingerabdruck des Empfängers der Beispielwerkstatt (wie 60-betrieb.js, erfunden).
  var FINGERABDRUCK = "3f2a 9c1b 7e44 0d58";
  var befehle = {}, saaten = {};
  // Für Ablauftests (testVerzoegern): Befehle, deren nächste Antwort später ankommt.
  var spaeter = {};
  /* Mitschnitt der Fachbefehle (ab dem Baukasten der Website): Name und Argumente, wie die Oberfläche sie
   * schickt, damit ein Ablauf prüfen kann, was gesendet wurde, nicht nur, was die Attrappe daraus machte.
   * Nur im Speicher dieser Seite, die letzten 300. */
  var mitschnitt = [];
  // Für Ablauftests (ruhig): Befehle und Uploads, die noch unterwegs sind. Bis 0.29 zählte sie
  // Verbindung.ruhig für die Abmeldung; die Oberfläche braucht das ab 1.0.0 nicht mehr, die Tests schon
  // (warten, bis nichts mehr neu zeichnet, statt einer festen Zeit).
  var laufend = 0, ruhigWarten = [];
  function verfolgen(v) {
    laufend++;
    function fertig() { laufend = Math.max(0, laufend - 1); if (!laufend) ruhigWarten.splice(0).forEach(function (f) { f(); }); }
    v.then(fertig, fertig);
    return v;
  }
  // Zustand der geöffneten Website und ihre Kennung.
  var Z = null, zKennung = null;
  // Stand, den dieser Tab zuletzt gelesen, übernommen oder geschrieben hat (JSON; siehe sichern()).
  var basis = null;
  // ?neu setzt die Beispielwebsite nur beim ersten Lesen dieser Seite zurück.
  var neuErledigt = false;

  function klon(x) { return x == null ? x : JSON.parse(JSON.stringify(x)); }
  function warte(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function fehler(code, text, details, status) { return { code: code, text: text, details: details || null, status: status != null ? status : code in STATUS ? STATUS[code] : 422 }; }
  var STATUS = { kein_vorgang: 409, vorgang_abgelaufen: 409, kein_publisher: 409, fingerabdruck_anders: 409, host_nicht_bestaetigt: 409, ssh_schluessel_fehlt: 409, ordner_fehlt: 409,
    anmeldung_abgelehnt: 424, zustimmung_fehlt: 409, nicht_gefunden: 404, unbekannt: 404, konflikt: 409, nicht_eingerichtet: 409, keine_website: 409, andere_website: 409, nicht_verfuegbar: 409, sicherungsordner: 409, zu_gross: 413, ungueltig: 422, gebremst: 429, netz: 0 };
  function jetzt() { return new Date().toISOString(); }
  function vorStunden(h) { return new Date(Date.now() - h * 3600e3).toISOString(); }
  function kennung(p) { return (p || "x") + Math.random().toString(36).slice(2, 9); }
  function parameter(n) { return new RegExp("[?&]" + n + "\\b").test(location.search); }
  function keineWebsite() { return fehler("keine_website", "Es ist keine Website geöffnet. Lege eine an oder öffne eine."); }
  /** Wie der Kern (werkstatt::weiter): Die Anfrage nennt eine Website, offen ist eine andere. */
  function andereWebsite(erwartet) {
    return erwartet && erwartet !== offeneWebsite() ? fehler("andere_website", "Inzwischen ist eine andere Website geöffnet. Lade die Oberfläche neu.") : null;
  }

  /** Der Speicherplatz einer Website in localStorage. */
  function lsWebsite(k) { return k === BEISPIEL ? LS : LS + "@" + k; }
  function saen(z) { Object.keys(saaten).forEach(function (k) { if (z[k] === undefined) z[k] = klon(typeof saaten[k] === "function" ? saaten[k](z) : saaten[k]); }); return z; }

  function zustand() {
    var k = offeneWebsite();
    if (!k) throw keineWebsite();
    if (Z && zKennung === k) return Z;
    // Eine andere Website ist offen (ein anderer Tab hat gewechselt): ihren Zustand laden.
    Z = null; basis = null; zKennung = k;
    var zurueck = k === BEISPIEL && parameter("neu") && !neuErledigt;
    neuErledigt = true;
    try { if (!zurueck) { var roh = localStorage.getItem(lsWebsite(k)); Z = JSON.parse(roh || "null"); if (Z) basis = roh; } } catch (e) { Z = null; }
    Z = saen(Z || { fassung: FASSUNG, schema: 1, einstellungen: { sprache: "de" } });
    return Z;
  }
  /* Mehrere Tabs teilen sich den „Kern“ über localStorage. Jeder Tab hält den Zustand im Speicher;
   * Änderungen anderer Tabs kommen verzögert an (Ereignis „storage“). Darum:
   * - `basis` ist der Stand, den dieser Tab zuletzt gelesen, übernommen oder geschrieben hat.
   * - sichern() schreibt nur, wenn sich der Zustand seitdem geändert hat; Lesebefehle schreiben nie.
   * - Hat inzwischen ein anderer Tab geschrieben, legt dieser Tab nur seine eigenen Änderungen auf den
   *   neuesten Stand (aufsetzen) und schreibt dann; ein Befehl beginnt ebenfalls auf dem neuesten Stand.
   * Grenze: Schreiben zwei Tabs fast gleichzeitig, gewinnt der spätere Schreiber. */

  /** Die Änderungen von `a` (gespeicherter Stand) nach `b` (Zustand im Speicher) als Liste von Schritten
   *  {pfad, wert} | {pfad, weg} | {pfad, anhaengen, wert}. Listen gleicher Länge vergleicht sie je Eintrag,
   *  verlängerte Listen hängen nur die neuen Einträge an, alles andere ersetzt den Wert. */
  function unterschiede(a, b, pfad, aus) {
    if (a === b) return aus;
    var ao = a !== null && typeof a === "object", bo = b !== null && typeof b === "object";
    if (ao && bo && Array.isArray(a) === Array.isArray(b) && !(b instanceof Date)) {
      if (Array.isArray(a)) {
        if (a.length === b.length) { for (var i = 0; i < a.length; i++) unterschiede(a[i], b[i], pfad.concat([i]), aus); return aus; }
        if (b.length > a.length && JSON.stringify(b.slice(0, a.length)) === JSON.stringify(a)) {
          aus.push({ pfad: pfad, anhaengen: klon(b.slice(a.length)), wert: klon(b) });
          return aus;
        }
        aus.push({ pfad: pfad, wert: klon(b) });
        return aus;
      }
      Object.keys(a).forEach(function (k) { if (b[k] === undefined) aus.push({ pfad: pfad.concat([k]), weg: true }); });
      Object.keys(b).forEach(function (k) {
        if (b[k] === undefined || typeof b[k] === "function") return;
        if (!(k in a)) aus.push({ pfad: pfad.concat([k]), wert: klon(b[k]) }); else unterschiede(a[k], b[k], pfad.concat([k]), aus);
      });
      return aus;
    }
    if (JSON.stringify(a) !== JSON.stringify(b)) aus.push({ pfad: pfad, wert: klon(b) });
    return aus;
  }
  function anwenden(ziel, s) {
    var x = ziel, n = s.pfad.length;
    for (var i = 0; i < n - 1; i++) {
      var k = s.pfad[i];
      if (x[k] === null || typeof x[k] !== "object") x[k] = typeof s.pfad[i + 1] === "number" ? [] : {};
      x = x[k];
    }
    var l = s.pfad[n - 1];
    if (s.weg) { if (!Array.isArray(x)) delete x[l]; }
    else if (s.anhaengen && Array.isArray(x[l])) Array.prototype.push.apply(x[l], s.anhaengen);
    else x[l] = s.wert;
  }
  /** Übernimmt `neu` in den Zustand im Speicher, ohne ihn zu ersetzen: Wer `z` aus zustand() hält
   *  (laufende Befehle, Hochladen), arbeitet danach auf dem neuen Stand weiter. */
  function uebernehmen(neu) {
    Object.keys(Z).forEach(function (k) { if (!(k in neu)) delete Z[k]; });
    Object.keys(neu).forEach(function (k) { Z[k] = neu[k]; });
  }
  /** Setzt die noch nicht gesicherten eigenen Änderungen auf den gespeicherten Stand `roh`. */
  function aufsetzen(roh) {
    var neu = JSON.parse(roh);
    if (basis !== null && JSON.stringify(Z) !== basis) unterschiede(JSON.parse(basis), Z, [], []).forEach(function (s) { anwenden(neu, s); });
    uebernehmen(neu);
    basis = roh;
  }
  /** Den neuesten Stand anderer Tabs übernehmen, auch bevor ihr Ereignis „storage“ hier ankam. */
  function auffrischen() {
    if (!Z || basis === null) return;
    var roh = null;
    try { roh = localStorage.getItem(lsWebsite(zKennung)); } catch (e) { return; }
    if (roh !== null && roh !== basis) { try { aufsetzen(roh); } catch (e) {} }
  }
  function sichern() {
    if (!Z) return;
    var jetzt = JSON.stringify(Z);
    if (jetzt === basis) return;
    auffrischen();
    jetzt = JSON.stringify(Z);
    try { localStorage.setItem(lsWebsite(zKennung), jetzt); basis = jetzt; } catch (e) {}
  }
  // Das Ereignis kann für einen Stand kommen, den dieser Tab schon übernommen hat; maßgeblich ist der
  // Wert im Speicher, nicht e.newValue.
  window.addEventListener("storage", function (e) { if (Z && e.key === lsWebsite(zKennung) && e.newValue) auffrischen(); });

  // ------------------------------------------------------------ Werkstatt
  /* Der Stand der Werkstatt wie werkstatt.json: {format, sprache, zuletzt, websites: [Kennungen],
   * schluessel (Fingerabdruck des Empfängers), schluesselSeit, sicherungsordner, hintergrund}. Geheimnisse gibt es hier
   * wie dort nicht. Nur in der Attrappe, für Ablauftests über A.werkstattAendern: dialog (es gibt den
   * Dialog des Systems, wie im Programmfenster), dialogWahl ({ordner, sicherung, speichern}: was er „wählt“; ohne
   * Angabe bricht der Betreiber ab), sicherungsordnerErreichbar (false: der gewählte Ordner fehlt), infobereich (die
   * Hülle hat ein Symbol im Infobereich; erst dann wirkt „Im Hintergrund weiterlaufen“), ablageOhneVerlauf (die Hülle
   * legt den Wiederherstellungsschlüssel selbst in die Zwischenablage, ohne Verlauf, wie unter Windows).
   * Einen Ordner oder eine Sicherungsdatei gibt es nicht, wenn der Pfad „fehlt“ enthält; der Schlüssel
   * A.FALSCHER_SCHLUESSEL passt zu keiner Sicherung, jeder andere der Form AGE-SECRET-KEY-1… zu allen.
   * Eine Sicherungsdatei gehört zu der Website, nach der ihr Ordner heißt (<ordner>/<kennung>/<id>.age,
   * wie im Ordner für Sicherungen); gibt es die in der Werkstatt schon, lehnt die Attrappe ab wie der
   * Kern bei gleicher fester Kennung. */
  var W = null;
  function werkstattLeer(sprache) { return { format: 1, sprache: sprache || "de", zuletzt: null, websites: [], schluessel: null, schluesselSeit: null }; }
  // Wie STAND_RECHTSTEXTE im Kern: das spätere `stand` der Nutzungsbedingungen und Datenschutzhinweise.
  var STAND_RECHTSTEXTE = "2027-01-02";
  function werkstattBeispiel(sprache) {
    return { format: 1, sprache: sprache || "de", anrede: "du", zuletzt: BEISPIEL, websites: [BEISPIEL], schluessel: FINGERABDRUCK, schluesselSeit: "2026-11-27T09:12:00.000Z",
      zustimmung: { fassung: STAND_RECHTSTEXTE, zeit: "2026-11-27T09:11:00.000Z" } };
  }
  function werkstattGueltig(w) { return !!w && typeof w === "object" && Array.isArray(w.websites); }
  /** Vergisst die Zustände der Websites außer der Beispielwebsite (mit `auchBeispiel` auch sie). */
  function websitesVergessen(auchBeispiel) {
    try {
      for (var i = localStorage.length - 1; i >= 0; i--) {
        var k = localStorage.key(i);
        if (k && (k.indexOf(LS + "@") === 0 || (auchBeispiel && k === LS))) localStorage.removeItem(k);
      }
    } catch (e) { /* ohne localStorage gibt es nichts zu vergessen */ }
  }
  function werkstattSichern() { try { localStorage.setItem(LS_WERKSTATT, JSON.stringify(W)); } catch (e) {} }
  function werkstattGespeichert() { try { var w = JSON.parse(localStorage.getItem(LS_WERKSTATT) || "null"); return werkstattGueltig(w) ? w : null; } catch (e) { return null; } }
  /** Den neuesten Stand anderer Tabs übernehmen; nur zu Beginn eines Befehls, nie mittendrin. */
  function werkstattAuffrischen() { if (!W) { werkstatt(); return; } var w = werkstattGespeichert(); if (w) W = w; }
  window.addEventListener("storage", function (e) { if (e.key === LS_WERKSTATT && e.newValue) werkstattAuffrischen(); });
  /** Der Stand der Werkstatt; beim ersten Lesen der Seite wirken ?neu und ?einrichtung. */
  function werkstatt() {
    if (W) return W;
    var alt = werkstattGespeichert(), sprache = alt && alt.sprache || "de";
    if (parameter("einrichtung")) { W = werkstattLeer(sprache); websitesVergessen(true); Z = null; basis = null; zKennung = null; }
    else if (parameter("neu") || !alt) { W = werkstattBeispiel(sprache); websitesVergessen(false); }
    else W = alt;
    werkstattSichern();
    return W;
  }
  /** Wie der Kern: die zuletzt geöffnete Website, sonst die erste. */
  function offeneWebsite() {
    var w = werkstatt();
    return w.zuletzt && w.websites.indexOf(w.zuletzt) >= 0 ? w.zuletzt : w.websites[0] || null;
  }
  var SPRACHEN = ["de", "en", "fr", "es"];
  function spracheGueltig(s, feld) { if (SPRACHEN.indexOf(s) < 0) throw fehler("ungueltig", "Diese Sprache gibt es nicht (de, en, fr, es).", { feld: feld || "sprache" }); return s; }
  function themes() { return A.themeListe ? A.themeListe().map(function (t) { return { kennung: t.kennung, name: t.name }; }) : []; }
  function standardTheme() { var l = themes(); return l.length ? l[0].kennung : "sentimental"; }
  /** Wie werkstatt::kennung_aus: klein, Umlaute umschrieben, höchstens 34 Zeichen, bei Gleichheit mit Zähler. */
  function kennungAus(name, belegt) {
    var b = String(name).toLowerCase().replace(/ä/g, "ae").replace(/ö/g, "oe").replace(/ü/g, "ue").replace(/ß/g, "ss")
      .normalize("NFKD").replace(/[̀-ͯ]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 34).replace(/-+$/, "");
    if (!b) b = "website";
    if (/^(con|prn|aux|nul|com\d|lpt\d)$/.test(b)) b += "-website";
    if (belegt.indexOf(b) < 0) return b;
    for (var n = 2; ; n++) if (belegt.indexOf(b + "-" + n) < 0) return b + "-" + n;
  }
  function geheimnis() {
    var z = "QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L", s = "AGE-SECRET-KEY-1";
    for (var i = 0; i < 58; i++) s += z[Math.random() * z.length | 0];
    return s;
  }
  /* Der zuletzt erzeugte Schlüssel, nur im Arbeitsspeicher: Der Kern prüft bei
   * werkstatt_schluessel_kopieren, ob er zum Empfänger der Werkstatt gehört; die Attrappe hat keinen. */
  var LETZTER_SCHLUESSEL = null;
  function fingerabdruck() { return [0, 1, 2, 3].map(function () { var s = ""; for (var i = 0; i < 4; i++) s += "0123456789abcdef"[Math.random() * 16 | 0]; return s; }).join(" "); }
  var HINWEIS = "Bewahre diesen Schlüssel sicher und getrennt von diesem Rechner auf (etwa im Passwortmanager oder ausgedruckt). Er gilt für alle Websites in Publisher. Ohne ihn lässt sich keine Sicherung lesen, auch nicht von Publisher selbst. Er wird nur dieses eine Mal angezeigt.";

  /** Name, Adresse und Sprache einer Website wie im Stand des Kerns. */
  function websiteEintrag(k, offen) {
    var w = null;
    if (k === offen) w = zustand().website;
    else { try { var roh = JSON.parse(localStorage.getItem(lsWebsite(k)) || "null"); w = roh && roh.website; } catch (e) { w = null; } }
    // Die Beispielwebsite entsteht beim ersten Öffnen; bis dahin hat sie ihre Beispielangaben.
    if (!w && k === BEISPIEL) w = { name: "Alex Beispiel", adresse: "beispiel.example.org", sprache: "de" };
    if (!w) return { kennung: k, offen: false, fehler: "Die Datenbank der Website lässt sich nicht lesen." };
    return { kennung: k, offen: k === offen, name: w.name || "", adresse: w.adresse || "", sprache: w.sprache || "de" };
  }
  function werkstattStand() {
    var w = werkstatt(), offen = offeneWebsite();
    var daten = w.datenordner || WURZEL;
    return { fassung: FASSUNG, sprache: w.sprache, eingerichtet: !!w.schluessel, schluessel: w.schluessel || null, schluesselSeit: w.schluesselSeit || null, offen: offen,
      websites: w.websites.slice().sort().map(function (k) { return websiteEintrag(k, offen); }), ordner: daten, themes: themes(), standardTheme: standardTheme(),
      name: w.name || null, anrede: w.anrede === "sie" ? "sie" : "du", zugestimmt: zugestimmt(), zustimmung: w.zustimmung || null, rechtstexte: STAND_RECHTSTEXTE,
      datenordner: daten, datenordnerVorgabe: WURZEL, datenordnerErreichbar: w.datenordnerErreichbar !== false,
      datenordnerWaehlbar: !w.schluessel && !w.websites.length,
      sicherungsordner: w.sicherungsordner || null, sicherungsordnerErreichbar: !w.sicherungsordner || w.sicherungsordnerErreichbar !== false, dialog: !!w.dialog, ablageOhneVerlauf: !!w.ablageOhneVerlauf,
      hintergrund: !!w.hintergrund, hintergrundGefragt: !!w.hintergrundGefragt, infobereich: !!w.infobereich, dokumenteWartend: (w.dokumente || []).length, websiteFunktion: !w.websiteAus,
      // Die Herkunft der Vorschau; in der Attrappe dieselbe wie die Oberfläche (der Prüfserver hat
      // eine eigene, siehe werkzeuge/browserablauf.sh).
      vorschau: "" };
  }
  function zugestimmt() { var w = werkstatt(); return !!(w.zustimmung && w.zustimmung.fassung === STAND_RECHTSTEXTE); }
  function zustimmungFehlt() { return fehler("zustimmung_fehlt", "Stimme zuerst den Nutzungsbedingungen zu (Einrichtung, Schritt 1).", { feld: "zustimmung" }); }
  /** Wie werkstatt::name_pruefen: höchstens 80 Zeichen, ohne Steuerzeichen; leer heißt ohne Namen. */
  function namePruefen(n) {
    var x = String(n == null ? "" : n).trim();
    if (x.length > 80) throw fehler("ungueltig", "Der Name ist zu lang (höchstens 80 Zeichen).", { feld: "name" });
    if (/[\u0000-\u001f\u007f]/.test(x)) throw fehler("ungueltig", "Der Name enthält Steuerzeichen.", { feld: "name" });
    return x || null;
  }
  function anredePruefen(a) { if (a !== "du" && a !== "sie") throw fehler("ungueltig", "Die Anrede ist „du“ oder „sie“.", { feld: "anrede" }); return a; }
  /** Wie Werkstatt::grundeinrichtung_mit (ohne Rechte und Sperre). */
  function grundeinrichtung(a) {
    var sprache = spracheGueltig(a.sprache);
    if (a.zustimmung !== true) throw fehler("ungueltig", "Bitte stimme den Nutzungsbedingungen zu.", { feld: "zustimmung" });
    var name = a.name !== undefined ? namePruefen(a.name) : W.name || null, anrede = a.anrede !== undefined ? anredePruefen(a.anrede) : W.anrede || "du";
    var d = a.datenordner == null ? "" : String(a.datenordner).trim(), daten = W.datenordner || WURZEL;
    if (d && d !== daten) {
      if (W.schluessel || W.websites.length) throw fehler("konflikt", "Den Ordner für die Daten wählst du nur in der Einrichtung, solange es noch keine Website gibt.", { feld: "datenordner" });
      if (!absolut(d)) throw fehler("ungueltig", "Gib den Ordner mit seinem vollständigen Pfad an.", { feld: "datenordner" });
      if (/onedrive|dropbox|icloud/i.test(d)) throw fehler("ungueltig", "Dieser Ordner wird mit einem Cloud-Dienst abgeglichen (etwa OneDrive, Dropbox oder iCloud). Das verträgt die geöffnete Datenbank nicht, und deine Daten blieben nicht nur auf diesem Rechner. Wähle einen Ordner außerhalb.", { feld: "datenordner" });
      W.datenordner = d === WURZEL ? null : d;
    }
    W.sprache = sprache; W.name = name; W.anrede = anrede;
    W.zustimmung = { fassung: STAND_RECHTSTEXTE, zeit: jetzt() };
    werkstattSichern();
  }
  /** Wie werkstatt::erste_website: der Name der Person, sonst „Meine Website“ in der Sprache. */
  function ersteWebsite(sprache) {
    return W.name || { de: "Meine Website", en: "My website", fr: "Mon site web", es: "Mi sitio web" }[sprache] || "Meine Website";
  }
  /** Der Empfänger der Werkstatt gilt in der geöffneten Website (wie Werkstatt::angleichen). */
  function angleichen(z) {
    var s = z.sicherung, w = werkstatt();
    if (!s || !w.schluessel || (s.eingerichtet && s.schluessel === w.schluessel)) return false;
    s.eingerichtet = true; s.schluessel = w.schluessel;
    if (A.protokollieren) A.protokollieren(z, "werkstatt", "schluessel_uebernommen", null);
    return true;
  }
  /** Wechselt zur Website `k`: erst den Zustand der bisherigen sichern, dann den der neuen laden. */
  function einsetzen(k) {
    sichern();
    W.zuletzt = k; werkstattSichern();
    Z = null; basis = null; zKennung = null;
    angleichen(zustand());
    sichern();
  }
  /** Prüft die Angaben einer neuen Website wie Werkstatt::anlegen_intern und legt sie frisch an. */
  function websiteAnlegen(a, schluessel, ereignis) {
    var bekannt = ["name", "adresse", "sprache", "theme", "seiten"];
    Object.keys(a || {}).forEach(function (k) { if (bekannt.indexOf(k) < 0) throw fehler("ungueltig", "Die Angaben zur Website haben nicht die erwartete Form ({name, adresse?, sprache?, theme?, seiten?})."); });
    var name = String(a.name == null ? "" : a.name).trim();
    if (!name) throw fehler("ungueltig", "Bitte gib der Website einen Namen.", { feld: "name" });
    if (name.length > 120) throw fehler("ungueltig", "Der Name ist zu lang (höchstens 120 Zeichen).", { feld: "name" });
    var sprache = spracheGueltig(a.sprache || W.sprache), theme = a.theme || standardTheme();
    if (!themes().some(function (t) { return t.kennung === theme; })) throw fehler("ungueltig", "Unbekanntes Theme.", { feld: "theme" });
    var adresse = String(a.adresse || "").trim().replace(/^https?:\/\//i, "").replace(/\/+$/, "").toLowerCase();
    if (adresse.length > 253 || !/^[a-z0-9.:-]*$/.test(adresse)) throw fehler("ungueltig", "Bitte gib die Adresse als Domain an, z. B. beispiel.example.org.", { feld: "adresse" });
    var k = kennungAus(name, W.websites);
    var z = saen({ fassung: FASSUNG, schema: 1, frisch: true, ohneSeiten: !!W.websiteAus || a.seiten === false, einstellungen: { sprache: sprache } });
    Object.assign(z.website, { name: name, adresse: adresse, sprache: sprache, theme: theme });
    z.sicherung.eingerichtet = true; z.sicherung.schluessel = schluessel;
    if (A.protokollieren) A.protokollieren(z, "werkstatt", ereignis || "website_anlegen", null);
    try { localStorage.setItem(lsWebsite(k), JSON.stringify(z)); } catch (e) {}
    W.websites.push(k);
    return k;
  }

  /** Ein absoluter Pfad (Unix oder Windows), wie der Kern ihn verlangt. */
  function absolut(p) { return /^\//.test(p) || /^[A-Za-z]:[\\/]/.test(p); }
  var FALSCHER_SCHLUESSEL = "AGE-SECRET-KEY-1" + new Array(59).join("Q");
  /** Wie werkstatt::geheimnis und sicherung::identitaet_lesen; der Wert steht in keiner Meldung. */
  function schluesselPruefen(s) {
    var feld = function (t) { return fehler("ungueltig", t, { feld: "schluessel" }); };
    if (typeof s !== "string" || !s.trim()) throw feld("Bitte gib den Wiederherstellungsschlüssel ein.");
    if (!/^AGE-SECRET-KEY-1[0-9A-Z]{58}$/i.test(s.trim())) throw feld("Das ist kein gültiger Wiederherstellungsschlüssel (er beginnt mit AGE-SECRET-KEY-1).");
    return s.trim().toUpperCase();
  }

  var WERKSTATT = {
    werkstatt_stand: function () { return werkstattStand(); },
    werkstatt_einrichten: function (a) {
      if (W.schluessel) throw fehler("konflikt", "Publisher ist schon eingerichtet. Einen neuen Wiederherstellungsschlüssel gibt es unter Einstellungen › Sicherung und Schlüssel.");
      var sprache = spracheGueltig(a.sprache);
      if ("zustimmung" in a) grundeinrichtung(a);
      if (!zugestimmt()) throw zustimmungFehlt();
      // Ohne Website legt die Einrichtung still die erste an (werkstatt::erste_website). Ab 1.0.0 beginnt
      // Publisher dann als Schreibwerkstatt: Website-Funktion aus, keine Seiten (Werkstatt::einrichten).
      var schreibwerkstatt = !a.website && !W.websites.length;
      var website = a.website || (W.websites.length ? null : { name: ersteWebsite(sprache) });
      if (schreibwerkstatt) W.websiteAus = true;
      var geheim = geheimnis(), fp = fingerabdruck(), vorher = W.sprache;
      W.sprache = sprache;
      var k = null;
      try { k = website ? websiteAnlegen(website, fp) : null; } catch (f) { W.sprache = vorher; throw f; }
      W.schluessel = fp; W.schluesselSeit = jetzt();
      if (k) einsetzen(k); else if (offeneWebsite()) einsetzen(offeneWebsite());
      LETZTER_SCHLUESSEL = geheim;
      return { kennung: offeneWebsite(), wiederherstellungsschluessel: geheim, schluessel: fp, hinweis: HINWEIS };
    },
    werkstatt_grundeinrichtung: function (a) { grundeinrichtung(a); return werkstattStand(); },
    werkstatt_profil_setzen: function (a) {
      var name = a.name !== undefined ? namePruefen(a.name) : W.name || null, anrede = a.anrede !== undefined ? anredePruefen(a.anrede) : W.anrede || "du";
      W.name = name; W.anrede = anrede; werkstattSichern();
      return werkstattStand();
    },
    werkstatt_sprache_setzen: function (a) { W.sprache = spracheGueltig(a.sprache); return werkstattStand(); },
    werkstatt_hintergrund_setzen: function (a) {
      if (!a || a.an == null) throw fehler("ungueltig", "Das Argument an fehlt.");
      if (typeof a.an !== "boolean") throw fehler("ungueltig", "Das Argument an hat nicht die erwartete Form.");
      W.hintergrund = a.an; W.hintergrundGefragt = true; werkstattSichern(); return werkstattStand();
    },
    // Wie src/werkstatt.rs › website_funktion_setzen: aus ist Publisher nur Schreibwerkstatt; das
    // Einschalten sagt, ob nach den ersten Seiten zu fragen ist (50-website.js › A.standardseitenOffen).
    werkstatt_website_funktion_setzen: function (a) {
      if (!a || typeof a.an !== "boolean") throw fehler("ungueltig", "Das Argument an fehlt.");
      W.websiteAus = !a.an; werkstattSichern();
      return Object.assign(werkstattStand(), { standardseitenOffen: !!(a.an && offeneWebsite() && A.standardseitenOffen(zustand())) });
    },
    werkstatt_schluessel_erneuern: function () {
      if (!W.schluessel) throw fehler("nicht_eingerichtet", "Publisher ist noch nicht eingerichtet.");
      var geheim = geheimnis();
      W.schluessel = fingerabdruck(); W.schluesselSeit = jetzt(); werkstattSichern();
      if (offeneWebsite()) { angleichen(zustand()); sichern(); }
      LETZTER_SCHLUESSEL = geheim;
      return { wiederherstellungsschluessel: geheim, schluessel: W.schluessel, uebernommen: true, hinweis: HINWEIS };
    },
    /** Wie Werkstatt::schluessel_kopieren: nur der gültige Schlüssel der Werkstatt, nur mit einer Hülle,
     *  die ihn ohne Verlauf ablegt (w.ablageOhneVerlauf); sonst kopiert die Oberfläche selbst. */
    werkstatt_schluessel_kopieren: function (a) {
      var s = (a || {}).schluessel;
      if (typeof s !== "string" || !s.trim()) throw fehler("ungueltig", "Bitte gib den Wiederherstellungsschlüssel ein.", { feld: "schluessel" });
      if (!W.schluessel) throw fehler("nicht_eingerichtet", "Publisher ist noch nicht eingerichtet.");
      if (s.trim() !== LETZTER_SCHLUESSEL) throw fehler("ungueltig", "Das ist nicht der Wiederherstellungsschlüssel von Publisher auf diesem Rechner.", { feld: "schluessel" });
      if (!W.ablageOhneVerlauf) throw fehler("nicht_verfuegbar", "Hier legt Publisher den Schlüssel nicht selbst in die Zwischenablage.");
      A.abgelegtOhneVerlauf = LETZTER_SCHLUESSEL;
      return { kopiert: true };
    },
    werkstatt_website_anlegen: function (a) {
      if (!W.schluessel) throw fehler("nicht_eingerichtet", "Richte zuerst Publisher ein; dabei entsteht der Wiederherstellungsschlüssel.");
      einsetzen(websiteAnlegen(a, W.schluessel));
      return werkstattStand();
    },
    werkstatt_website_oeffnen: function (a) {
      if (W.websites.indexOf(a.kennung) < 0) throw fehler("nicht_gefunden", "Diese Website gibt es nicht (mehr).");
      if (a.kennung !== offeneWebsite()) einsetzen(a.kennung);
      return werkstattStand();
    },
    werkstatt_website_entfernen: function (a) {
      var k = a.kennung, offen = offeneWebsite();
      if (W.websites.indexOf(k) < 0) throw fehler("nicht_gefunden", "Diese Website gibt es nicht (mehr).");
      if (k === offen) throw fehler("konflikt", "Die geöffnete Website lässt sich nicht entfernen. Öffne vorher eine andere.");
      var d = new Date(), zwei = function (n) { return ("0" + n).slice(-2); };
      var ordner = WURZEL + "/entfernt/" + k + "-" + d.getFullYear() + zwei(d.getMonth() + 1) + zwei(d.getDate()) + "-" + zwei(d.getHours()) + zwei(d.getMinutes()) + zwei(d.getSeconds());
      W.websites = W.websites.filter(function (x) { return x !== k; });
      try { localStorage.removeItem(lsWebsite(k)); } catch (e) {}
      if (offen && A.protokollieren) A.protokollieren(zustand(), "werkstatt", "website_entfernen", k);
      var s = werkstattStand();
      s.entfernt = { kennung: k, ordner: ordner };
      return s;
    },
    werkstatt_waehlen: function (a) {
      if (a.art !== "ordner" && a.art !== "sicherung" && a.art !== "datenordner") throw fehler("ungueltig", "Gewählt wird ein Ordner („ordner“, „datenordner“) oder eine Sicherung („sicherung“).");
      if (!W.dialog) throw fehler("nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Gib den Pfad von Hand ein.");
      return { pfad: (W.dialogWahl || {})[a.art] || null };
    },
    werkstatt_sicherungsordner_setzen: function (a) {
      var bisher = W.sicherungsordner || null;
      if (a.ordner == null) W.sicherungsordner = null;
      else {
        var p = String(a.ordner).trim(), feld = function (t) { return fehler("ungueltig", t, { feld: "ordner" }); };
        if (!p || !absolut(p)) throw feld("Gib den Ordner mit seinem vollständigen Pfad an.");
        if (/fehlt/.test(p)) throw feld("Diesen Ordner gibt es nicht. Lege ihn an oder schließe den Datenträger an.");
        if (p === WURZEL || p.indexOf(WURZEL + "/") === 0) throw feld("Wähle einen Ordner außerhalb des Ordners von Publisher, am besten auf einem anderen Datenträger.");
        W.sicherungsordner = p;
      }
      W.sicherungsordnerErreichbar = true;
      var s = werkstattStand();
      s.bisher = bisher;
      return s;
    },
    werkstatt_website_zuruecksetzen: function (a) {
      if (W.websites.indexOf(a.kennung) < 0 || a.kennung !== offeneWebsite()) throw fehler("nicht_gefunden", "Diese Website ist nicht im Betrieb. Öffne sie zuerst.");
      var schluessel = schluesselPruefen(a.schluessel), z = zustand();
      // Die Sicherungen bildet 60-betrieb.js nach: erst der jetzige Stand als „vor_schritt“.
      var r = A.aufSicherung(z, a.sicherung, schluessel === FALSCHER_SCHLUESSEL);
      if (A.protokollieren) A.protokollieren(z, "werkstatt", "website_zurueckgesetzt", a.sicherung);
      var s = werkstattStand();
      s.zurueckgesetzt = { kennung: a.kennung, sicherung: a.sicherung, vorher: r.vorher };
      return s;
    },
    werkstatt_website_wiederherstellen: function (a) {
      var p = String(a.pfad == null ? "" : a.pfad).trim(), feld = function (t) { return fehler("ungueltig", t, { feld: "pfad" }); };
      if (!p || !absolut(p)) throw feld("Gib die Sicherungsdatei mit ihrem vollständigen Pfad an.");
      if (!/\.age$/i.test(p) || /fehlt/.test(p)) throw feld("Diese Datei gibt es nicht.");
      if (!W.schluessel && !zugestimmt()) throw zustimmungFehlt();
      var schluessel = schluesselPruefen(a.schluessel);
      if (a.sprache != null) spracheGueltig(a.sprache);
      if (schluessel === FALSCHER_SCHLUESSEL) throw fehler("ungueltig", "Der Wiederherstellungsschlüssel passt nicht zu dieser Sicherung.", { feld: "schluessel" });
      var teile = p.split(/[\\/]/), basis = teile.length > 1 ? teile[teile.length - 2] : "";
      if (!/^[a-z0-9][a-z0-9-]*$/.test(basis)) basis = "website";
      if (W.websites.indexOf(basis) >= 0) throw fehler("konflikt", "Diese Website gibt es in Publisher schon („" + basis + "“). Setze sie dort unter Einstellungen › Sicherung und Schlüssel auf die Sicherung zurück.");
      var name = basis.split("-").map(function (x) { return x.charAt(0).toUpperCase() + x.slice(1); }).join(" ");
      // Eine Werkstatt ohne Schlüssel übernimmt den der Sicherung und zeigt keinen neuen.
      if (!W.schluessel) { W.schluessel = fingerabdruck(); W.schluesselSeit = jetzt(); if (a.sprache) W.sprache = a.sprache; }
      var k = websiteAnlegen({ name: name }, W.schluessel, "website_wiederhergestellt");
      einsetzen(k);
      var s = werkstattStand();
      s.wiederhergestellt = { kennung: k };
      return s;
    }
  };

  // ------------------------------------------------------------ Vom Webspace (vom_webspace.rs)
  var VOM = null, VOM_FRIST = 30 * 60e3;
  var VOM_HOST = { art: "ssh-ed25519", fingerabdruck: "SHA256:k3XbS0mGq1n7Vw9cTzQ2pLr8eYhJ4uAfD6sNoE5iKxw" };
  var VOM_START = "/home/alex", VOM_WEB = "/home/alex/public_html", VOM_PUBLISHER = "/home/alex/publisher", VOM_NAME = "Stadtgarten Beispiel";
  var VOM_BAUM = {
    "/home/alex": [{ name: ".profile", art: "datei", groesse: 807 }, { name: "alte-seite", art: "ordner", groesse: 0 }, { name: "logs", art: "ordner", groesse: 0 },
      { name: "public_html", art: "ordner", groesse: 0 }, { name: "publisher", art: "ordner", groesse: 0 }],
    "/home/alex/alte-seite": [{ name: "index.php", art: "datei", groesse: 4120 }],
    "/home/alex/logs": [{ name: "access.log", art: "datei", groesse: 182311 }],
    "/home/alex/public_html": [{ name: ".htaccess", art: "datei", groesse: 2214 }, { name: "index.html", art: "datei", groesse: 18342 }, { name: "medien", art: "ordner", groesse: 0 }],
    "/home/alex/public_html/medien": [],
    "/home/alex/publisher": [{ name: ".htaccess", art: "datei", groesse: 14 }, { name: "eingang", art: "ordner", groesse: 0 }, { name: "sicherung", art: "ordner", groesse: 0 }],
    "/home/alex/publisher/eingang": [], "/home/alex/publisher/sicherung": []
  };
  // Ein Ordnername ist fremder Text: einer mit Anführungszeichen, Klammer und Markup (ohne "/",
  // das kein Name auf dem Webspace enthalten kann).
  var VOM_FIES = "Alt \"2019\"] <b>fett";
  VOM_BAUM["/home/alex"].push({ name: VOM_FIES, art: "ordner", groesse: 0 });
  VOM_BAUM["/home/alex/" + VOM_FIES] = [];
  function vomSicherungen() {
    var zwei = function (n) { return ("0" + n).slice(-2); };
    return [3, 27, 51].map(function (h, i) {
      var d = new Date(Date.now() - h * 3600e3);
      var name = "notfall-" + d.getUTCFullYear() + zwei(d.getUTCMonth() + 1) + zwei(d.getUTCDate()) + "-" + zwei(d.getUTCHours()) + zwei(d.getUTCMinutes()) + zwei(d.getUTCSeconds()) + "-" + ["3f2a9c1e", "a07d5b42", "c61e08f9"][i] + ".age";
      return { datei: name, zeit: d.toISOString().replace(/\.\d+Z$/, "Z"), groesse: [50331648, 49283072, 48234496][i] };
    });
  }
  /** Der laufende Vorgang; ein abgelaufener wird verworfen (409 vorgang_abgelaufen). */
  function vomVorgang() {
    if (W.testVomAbgelaufen) { delete W.testVomAbgelaufen; VOM = null; throw fehler("vorgang_abgelaufen", "Das Wiederherstellen vom Webspace ist nach 30 Minuten abgelaufen. Beginne noch einmal mit Rechner, Port und Benutzer."); }
    if (!VOM) throw fehler("kein_vorgang", "Es läuft kein Wiederherstellen vom Webspace. Beginne mit Rechner, Port und Benutzer.");
    if (Date.now() - VOM.ab > VOM_FRIST) { VOM = null; throw fehler("vorgang_abgelaufen", "Das Wiederherstellen vom Webspace ist nach 30 Minuten abgelaufen. Beginne noch einmal mit Rechner, Port und Benutzer."); }
    return VOM;
  }
  /** Der SSH-Schlüssel des Vorgangs (entsteht beim ersten Mal). */
  function vomSsh(v) {
    var z = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", s = "";
    if (v.ssh) return;
    for (var i = 0; i < 43; i++) s += z[Math.random() * 64 | 0];
    v.ssh = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI" + s + " publisher";
  }
  function vomKennung() { return W.websites.indexOf("stadtgarten-beispiel") >= 0 ? "stadtgarten-beispiel" : null; }
  var VOM_BEFEHLE = {
    werkstatt_webspace_verbinden: function (a) {
      var host = String(a.host || "").trim().toLowerCase(), benutzer = String(a.benutzer || "").trim(), port = a.port == null || a.port === "" ? 22 : Number(a.port);
      VOM = null;
      if (!host || !/^[a-z0-9.-]{1,253}$/.test(host)) throw fehler("ungueltig", "Bitte gib den Rechner an, etwa sftp.example.org.", { feld: "host" });
      if (!(port >= 1 && port <= 65535 && port === Math.floor(port))) throw fehler("ungueltig", "Der Port ist eine Zahl von 1 bis 65535.", { feld: "port" });
      if (!benutzer || benutzer.length > 64) throw fehler("ungueltig", "Bitte gib den Benutzer an.", { feld: "benutzer" });
      VOM = { ab: Date.now(), host: host, port: port, benutzer: benutzer, bestaetigt: false, ssh: null, anmeldung: null, web: null, sicherungen: [] };
      return { hostSchluessel: VOM_HOST };
    },
    werkstatt_webspace_host_bestaetigen: function (a) {
      var v = vomVorgang();
      if (String(a.fingerabdruck || "").trim() !== VOM_HOST.fingerabdruck) throw fehler("fingerabdruck_anders", "Dieser Fingerabdruck ist nicht der, den der Webspace gezeigt hat. Verbinde neu und vergleiche noch einmal.");
      v.bestaetigt = true;
      return { hostSchluessel: VOM_HOST };
    },
    werkstatt_webspace_ssh_schluessel: function () { var v = vomVorgang(); vomSsh(v); return { oeffentlich: v.ssh }; },
    werkstatt_webspace_anmelden: function (a) {
      var v = vomVorgang();
      if (!v.bestaetigt) throw fehler("host_nicht_bestaetigt", "Bestätige erst den Host-Schlüssel des Webspace.");
      if (a.art === "schluessel") { if (!v.ssh) throw fehler("ssh_schluessel_fehlt", "Erzeuge zuerst einen SSH-Schlüssel und trage ihn beim Hoster ein."); }
      else if (a.art === "passwort") {
        if (!a.passwort) throw fehler("ungueltig", "Bitte gib das Passwort für SFTP an.", { feld: "passwort" });
        if (a.passwort === "falsch") throw fehler("anmeldung_abgelehnt", "Der Server hat die Anmeldung abgelehnt.");
      } else throw fehler("ungueltig", "Die Art der Anmeldung ist „schluessel“ oder „passwort“.");
      // Mit Passwort trägt der Kern den Schlüssel des Vorgangs ein (webspace::schluessel_mitbringen).
      if (a.art === "passwort") vomSsh(v);
      v.anmeldung = "schluessel"; v.web = null; v.sicherungen = [];
      return { anmeldung: "schluessel", start: VOM_START, schluesselEingetragen: a.art === "passwort" };
    },
    werkstatt_webspace_ordner: function (a) {
      var v = vomVorgang();
      if (!v.anmeldung) throw fehler("nicht_angemeldet", "Melde dich zuerst am Webspace an.", null, 409);
      var pfad = a.pfad ? String(a.pfad).replace(/\/+$/, "") || "/" : VOM_START, l = VOM_BAUM[pfad];
      if (!l) throw fehler("ungueltig", "Diesen Ordner gibt es auf dem Webspace nicht.", { feld: "pfad" });
      var i = pfad.lastIndexOf("/");
      return { pfad: pfad, eltern: pfad === "/" ? null : i > 0 ? pfad.slice(0, i) : "/", eintraege: klon(l), weitere: 0 };
    },
    werkstatt_webspace_ordner_setzen: function (a) {
      var v = vomVorgang(), suche = a.webOrdner == null, pfad = suche ? (W.testVomNichtGefunden ? VOM_START : VOM_WEB) : String(a.webOrdner).replace(/\/+$/, "");
      delete W.testVomNichtGefunden;
      if (!v.anmeldung) throw fehler("nicht_angemeldet", "Melde dich zuerst am Webspace an.", null, 409);
      if (!VOM_BAUM[pfad] || pfad === "/") throw fehler("ungueltig", "Diesen Ordner gibt es auf dem Webspace nicht.", { feld: "webOrdner" });
      if (pfad !== VOM_WEB) {
        v.web = null; v.sicherungen = [];
        throw fehler("kein_publisher", (suche ? "In den üblichen Web-Ordnern" : "In diesem Ordner") + " und daneben liegt kein Ordner publisher/ einer Website (es fehlt sein Merkzeichen). Wähle den Web-Ordner, in den Publisher die Website übertragen hat.", { feld: "webOrdner", webOrdner: pfad });
      }
      v.web = pfad; v.sicherungen = vomSicherungen();
      return { webOrdner: pfad, publisherOrdner: VOM_PUBLISHER, publisherLage: "daneben", sicherungen: klon(v.sicherungen), grenze: 17179869184, vorhanden: vomKennung() };
    },
    werkstatt_webspace_wiederherstellen: function (a) {
      if (!W.schluessel && !zugestimmt()) throw zustimmungFehlt();
      var schluessel = schluesselPruefen(a.schluessel);
      if (a.sprache != null) spracheGueltig(a.sprache);
      var v = vomVorgang();
      if (!v.web) throw fehler("ordner_fehlt", "Wähle zuerst den Web-Ordner der Website.");
      if (!v.sicherungen.some(function (x) { return x.datei === a.datei; })) throw fehler("ungueltig", "Diese Notfallsicherung steht nicht in der Liste. Wähle eine aus der Liste.", { feld: "datei" });
      if (vomKennung()) throw fehler("konflikt", "Diese Website gibt es in Publisher schon („" + vomKennung() + "“). Setze sie dort unter Einstellungen › Sicherung und Schlüssel auf eine Sicherung zurück.");
      if (schluessel === FALSCHER_SCHLUESSEL) throw fehler("ungueltig", "Der Wiederherstellungsschlüssel passt nicht zu dieser Sicherung.", { feld: "schluessel" });
      if (!W.schluessel) { W.schluessel = fingerabdruck(); W.schluesselSeit = jetzt(); if (a.sprache) W.sprache = a.sprache; }
      var k = websiteAnlegen({ name: VOM_NAME }, W.schluessel, "website_wiederhergestellt");
      // Die Anmeldung des Vorgangs ersetzt die gesicherte; was oben liegt, gilt als unbekannt.
      try {
        var z = JSON.parse(localStorage.getItem(lsWebsite(k)));
        z.website.adresse = "stadtgarten.example.org";
        z.webspace = { host: v.host, port: v.port, benutzer: v.benutzer, hostSchluessel: VOM_HOST, anmeldung: v.anmeldung, angemeldet: jetzt(),
          sshSchluessel: v.anmeldung === "schluessel" ? v.ssh : null, passwortGemerkt: v.anmeldung === "passwort", webOrdner: v.web, publisherOrdner: VOM_PUBLISHER,
          publisherLage: "daneben", adresse: "stadtgarten.example.org", adresseGeprueft: vorStunden(3), https: true, briefkastenBereit: vorStunden(3), dateien: 0 };
        localStorage.setItem(lsWebsite(k), JSON.stringify(z));
      } catch (e) {}
      VOM = null;
      einsetzen(k);
      var s = werkstattStand();
      s.wiederhergestellt = { kennung: k };
      return s;
    },
    werkstatt_webspace_abbrechen: function () { var war = !!VOM; VOM = null; return { abgebrochen: war }; }
  };
  Object.keys(VOM_BEFEHLE).forEach(function (n) { WERKSTATT[n] = VOM_BEFEHLE[n]; });

  var A = window.__PUBLISHER_ATTRAPPE__ = {
    /** Ein Fachbefehl (wie POST /api/befehl); `erwartet` ist die Website der Oberfläche (X-Publisher-Website). */
    befehl: function (name, a, erwartet) {
      // Zweite Bedeutung: Registrierung, wenn eine Funktion übergeben wird.
      if (typeof a === "function") { befehle[name] = { fn: a }; return; }
      mitschnitt.push({ name: name, argumente: klon(a || {}) });
      if (mitschnitt.length > 300) mitschnitt.shift();
      werkstattAuffrischen();
      var anders = andereWebsite(erwartet);
      if (anders) return verfolgen(warte(40).then(function () { throw anders; }));
      if (!offeneWebsite()) return verfolgen(warte(40).then(function () { throw keineWebsite(); }));
      zustand();
      var b = befehle[name];
      if (!b) return verfolgen(warte(60).then(function () { throw fehler("unbekannt", "Unbekannter Befehl: " + name); }));
      return verfolgen(warte(70 + Math.random() * 110).then(function () {
        // Erst jetzt den Zustand nehmen: Ein anderer Tab kann ihn während der Wartezeit geändert haben.
        werkstattAuffrischen();
        var spaetAnders = andereWebsite(erwartet);
        if (spaetAnders) throw spaetAnders;
        var z = zustand();
        auffrischen();
        // Wie befehle::braucht_website: Bei ausgeschalteter Website ruht, was ins Netz geht.
        if (W.websiteAus && (/^(webspace|quarantaene)_/.test(name) ||
            ["website_veroeffentlichen", "website_stand_wiederherstellen", "notfall_hochladen", "briefkasten_abholen", "briefkasten_probe", "briefkasten_schluessel_erneuern", "abgleich_starten"].indexOf(name) >= 0))
          throw fehler("website_aus", "Die Website ist ausgeschaltet. Du schaltest sie unter Einstellungen › Du und Publisher wieder ein.", null, 409);
        var w = b.fn(a || {}, z, A);
        sichern();
        // Berechnet jetzt, ausgeliefert später: wie eine Antwort, die das Netz aufhält.
        var k = klon(w), ms = spaeter[name];
        if (ms) { delete spaeter[name]; return warte(ms).then(function () { return k; }); }
        return k;
      }).catch(function (e) { sichern(); throw (e && e.code ? e : fehler("fehler", String(e && e.message || e), null, 500)); }));
    },
    befehlFn: function (name) { return befehle[name] ? befehle[name].fn : null; },
    /** Ist die Website-Funktion an (werkstatt.json, Zustand::website_an)? */
    websiteAn: function () { return !W.websiteAus; },
    mitschnitt: mitschnitt,
    saat: function (k, w) { saaten[k] = w; },
    fehler: fehler, jetzt: jetzt, vorStunden: vorStunden, kennung: kennung, klon: klon, warte: warte,
    zustand: zustand, sichern: sichern,
    // Uploads beantworten die Bereiche (A.routen, etwa 40-bibliothek); das Lebenszeichen antwortet hier.
    routen: {},
    hochladen: function (url, felder, fortschritt, erwartet) {
      werkstattAuffrischen();
      var anders = andereWebsite(erwartet);
      if (anders) return verfolgen(warte(40).then(function () { throw anders; }));
      if (!offeneWebsite()) return verfolgen(warte(40).then(function () { throw keineWebsite(); }));
      var z = zustand(), f = null;
      Object.keys(A.routen).forEach(function (r) { if (url.indexOf(r) === 0) f = A.routen[r]; });
      if (!f) return verfolgen(warte(80).then(function () { throw fehler("unbekannt", "Unbekannte Adresse: " + url); }));
      var schritte = 6, i = 0;
      return verfolgen(new Promise(function (ja, nein) {
        function weiter() {
          if (i < schritte) { i++; if (fortschritt) fortschritt(i / schritte); setTimeout(weiter, 90); return; }
          // Eine Route darf auch ein Versprechen liefern (etwa, um den Kopf einer Datei zu lesen).
          function gescheitert(e) { sichern(); nein(e && e.code ? e : fehler("fehler", String(e), null, 500)); }
          try { auffrischen(); Promise.resolve(f(felder || {}, z, A)).then(function (w) { sichern(); ja(klon(w)); }, gescheitert); } catch (e) { gescheitert(e); }
        }
        weiter();
      }));
    },
    /** Erfüllt sich, sobald kein Befehl und kein Upload mehr läuft, höchstens nach `ms`. */
    ruhig: function (ms) {
      if (!laufend) return Promise.resolve();
      return new Promise(function (ja) { ruhigWarten.push(ja); if (ms) setTimeout(ja, ms); });
    },
    gesund: function () {
      werkstattAuffrischen();
      // Ohne geöffnete Website antwortet der Kern nur mit seiner Fassung (src/werkstatt.rs, leer).
      if (!offeneWebsite()) return warte(60).then(function () { return { fassung: FASSUNG, website: false }; });
      var z = zustand();
      return warte(60).then(function () {
        return { fassung: z.fassung, datenbank: true, schema: z.schema };
      });
    },
    /** Ein Befehl der Werkstatt (wie POST /api/werkstatt). */
    werkstatt: function (name, a) {
      return verfolgen(warte(60 + Math.random() * 90).then(function () {
        var f = WERKSTATT[name];
        if (!f) throw fehler("unbekannt", "Unbekannter Befehl: " + name);
        werkstattAuffrischen();
        if (Z) auffrischen();
        // Wie src/werkstatt/vom_webspace.rs: Auch das Wiederherstellen vom Webspace verbindet sich.
        if (W.websiteAus && /^werkstatt_webspace_/.test(name) && name !== "werkstatt_webspace_abbrechen")
          throw fehler("website_aus", "Die Website ist ausgeschaltet. Du schaltest sie unter Einstellungen › Du und Publisher wieder ein.", null, 409);
        var w = f(a || {});
        werkstattSichern(); sichern();
        return klon(w);
      }).catch(function (e) { werkstattSichern(); sichern(); throw (e && e.code ? e : fehler("fehler", String(e && e.message || e), null, 500)); }));
    },
    /** Einen Befehl der Werkstatt in einer späteren Datei beantworten (etwa 61-updates.js). */
    werkstattBefehl: function (name, fn) { WERKSTATT[name] = function (a) { return fn(a, W, A); }; },
    fassung: FASSUNG, wurzel: WURZEL, FALSCHER_SCHLUESSEL: FALSCHER_SCHLUESSEL,
    /** Der Stand der Werkstatt (nur lesen) und die geöffnete Website, für die Bereiche (60-betrieb.js). */
    werkstattLesen: function () { return werkstatt(); }, offen: function () { return offeneWebsite(); },
    // Für Ablauftests: den Stand der Werkstatt ändern (etwa alle Websites fort: w.websites = []).
    werkstattAendern: function (f) { sichern(); werkstattAuffrischen(); f(W); werkstattSichern(); Z = null; basis = null; zKennung = null; },
    /** Der Ordner der geöffneten Website (wie Konfig::daten: <wurzel>/websites/<kennung>). */
    websiteOrdner: function () { return WURZEL + "/websites/" + (offeneWebsite() || ""); },
    zuruecksetzen: function () {
      try { localStorage.removeItem(LS_WERKSTATT); localStorage.removeItem(LS); } catch (e) {}
      websitesVergessen(true);
      W = null; Z = null; basis = null; zKennung = null;
    },
    // Für Ablauftests: den Zustand im Speicher ändern und sichern. Wer localStorage direkt
    // beschreibt, verliert die Änderung, sobald ein laufender Befehl den alten Zustand sichert.
    // Vorher legen die Bereiche fest, was sie sonst erst beim ersten Befehl festlegen
    // (`vorAenderung`, etwa der Beispielstand als veröffentlicht): Eine Teständerung gehört nie
    // zum Ausgangsstand, gleich ob die Oberfläche schon einen Befehl geschickt hat.
    vorAenderung: [],
    testAendern: function (f) { var z = zustand(); auffrischen(); A.vorAenderung.forEach(function (v) { v(z); }); f(z); sichern(); },
    // Für Ablauftests: Die nächste Antwort auf `name` wird sofort berechnet, kommt aber erst `ms`
    // später an (eine Antwort, die eine jüngere überholt).
    testVerzoegern: function (name, ms) { spaeter[name] = ms; }
  };
})();
