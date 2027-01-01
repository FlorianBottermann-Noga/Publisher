/* Attrappe: Kopfmenü, Kopf und Fuß der Website ab Etappe 4b (erfundene Beispieldaten), wie
 * src/website/menue.rs, rahmen.rs und aufbau.rs. Ergänzt 50-website.js und
 * 51-website-einstellungen.js über A.befehlFn, ohne sie zu ändern.
 *
 * Daten: z.website.aufbau = {menue: {reihenfolge, aus}, rahmen} (Entwurf) und
 * z.website.veroeffentlicht.aufbau (veröffentlichte Fassung in der Form der Oberfläche). Im Menü
 * stehen alle Seiten außer Startseite, Impressum und Datenschutzerklärung, dazu die Suche; eine
 * neue Seite steht von selbst hinter den anderen (vor einer Suche, die zuletzt steht). Seiten sind ab Etappe 2c Texte (A.seiten). Das Logo ist ein
 * erfundenes SVG-Zeichen als data:-Adresse statt der hochgeladenen Datei.
 *
 * Befehle: website_menue_setzen {reihenfolge, aus}, website_rahmen_setzen, website_logo_entfernen,
 * website_vorlagen_lesen, Upload /api/website/logo. Erweitert: website_lesen (aufbau),
 * website_veroeffentlichung und website_veroeffentlichen (pflicht, Änderungen menue und rahmen). */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  var SUCHE = { de: "Suche", en: "Search", fr: "Recherche", es: "Buscar" };
  var PLATTFORMEN = [["instagram", "Instagram"], ["facebook", "Facebook"], ["x", "X"], ["mastodon", "Mastodon"], ["bluesky", "Bluesky"], ["threads", "Threads"], ["youtube", "YouTube"], ["tiktok", "TikTok"],
    ["linkedin", "LinkedIn"], ["github", "GitHub"], ["pinterest", "Pinterest"], ["soundcloud", "SoundCloud"], ["spotify", "Spotify"], ["bandcamp", "Bandcamp"], ["twitch", "Twitch"], ["behance", "Behance"],
    ["tumblr", "Tumblr"], ["patreon", "Patreon"], ["telegram", "Telegram"]].map(function (x) { return { kennung: x[0], name: x[1] }; });

  function klon(x) { return x == null ? x : JSON.parse(JSON.stringify(x)); }
  function fehler(c, t, d) { return A.fehler(c, t, d); }
  function haupt(z) { return (z.website && z.website.sprache) || "de"; }
  function aufbau(z) {
    var w = z.website;
    // Die Beispielwebsite blendet ihr Impressum aus dem Menü aus (es stand früher im Fußmenü).
    if (!w.aufbau) w.aufbau = { menue: { reihenfolge: [], aus: z.frisch ? [] : ["impressum"] }, rahmen: {} };
    return w.aufbau;
  }

  A.saat("aufbau", function (z) {
    if (z.website) aufbau(z);
    return true;
  });

  // ------------------------------------------------------------ Prüfen
  function urlOk(u) {
    u = String(u || "");
    if (!u || u.length > 2000 || /[\s\u0000-\u001f\u007f\\"'<>`]/.test(u)) return false;
    var m = /^https?:\/\/([^/?#]*)/.exec(u);
    if (m) return !!m[1] && m[1].indexOf("@") < 0 && /^[A-Za-z0-9_.\-:[\]]+$/.test(m[1]) && m[1][0] !== "." && m[1][0] !== ":";
    var pfad = u.split(/[?#]/)[0];
    return pfad.charAt(0) === "/" && pfad.indexOf("//") < 0;
  }
  function urlPruefen(roh) {
    var t = String(roh || "").trim().replace(/^https:\/\//i, "https://").replace(/^http:\/\//i, "http://");
    if (!urlOk(t)) throw fehler("ungueltig", "Diese Adresse ist nicht möglich. Erlaubt sind https://…, http://… und Pfade auf dieser Website, die mit / beginnen; Umlaute im Namen der Website in der xn--Schreibweise.", { feld: "url" });
    return t;
  }
  function seite(z, id) { return A.seiten(z).find(function (x) { return x.id === id; }); }
  function text(z, id) { return (z.texte || []).find(function (x) { return x.id === id; }); }

  // ------------------------------------------------------------ Menü
  /** Seiten, die nie im Menü stehen: Impressum und Datenschutzerklärung (die Startseite ohnehin). */
  function rechtsseiten(z) {
    var r = aufbau(z).rahmen || {};
    return [r.impressum, r.datenschutz, r.nutzungsbedingungen].filter(function (x) { return x && x.seite; }).map(function (x) { return x.seite; });
  }
  /** Wie Menue::eintraege: was `reihenfolge` nennt vorn, dann die übrigen Seiten und die Suche; steht
   *  die Suche zuletzt, bleibt sie am Ende. */
  function eintraege(z) {
    var m = aufbau(z).menue, weg = rechtsseiten(z), aus = [];
    var rest = A.seiten(z).filter(function (x) { return !x.startseite && weg.indexOf(x.id) < 0; }).map(function (x) { return x.id; }).concat(["suche"]);
    m.reihenfolge.forEach(function (id) { var i = rest.indexOf(id); if (i >= 0) aus.push(rest.splice(i, 1)[0]); });
    var wo = aus.length && aus[aus.length - 1] === "suche" ? aus.length - 1 : aus.length;
    return aus.slice(0, wo).concat(rest, aus.slice(wo)).map(function (id) { return { id: id, zeigen: m.aus.indexOf(id) < 0 }; });
  }
  function menueUi(z) {
    return eintraege(z).map(function (e) {
      var s = e.id === "suche" ? null : seite(z, e.id), t = s ? text(z, s.id) : null;
      var zustand = !s ? "ok" : s.schutz.aktiv ? "geschuetzt" : t && !t.veroeffentlicht ? "unveroeffentlicht" : "ok";
      return { id: e.id, titel: s ? s.titel : SUCHE[haupt(z)], zeigen: e.zeigen, zustand: zustand };
    });
  }
  function kennungen(a, feld) {
    var l = a[feld] == null ? [] : a[feld];
    if (!Array.isArray(l)) throw fehler("ungueltig", "Die Einträge des Menüs haben nicht die erwartete Form.");
    var aus = [];
    l.forEach(function (x) {
      if (typeof x !== "string" || !/^[\w-]{1,64}$/.test(x)) throw fehler("ungueltig", "Ein Eintrag des Menüs ist weder eine Seite noch die Suche.");
      if (aus.indexOf(x) < 0) aus.push(x);
    });
    return aus;
  }
  /** Wie der Kern: Angaben, die es nicht (mehr) gibt, lehnt er ab. */
  function nurFelder(a, erlaubt, wo) {
    Object.keys(a || {}).forEach(function (f) { if (erlaubt.indexOf(f) < 0) throw fehler("ungueltig", wo + " kennt die Angabe „" + f + "“ nicht."); });
  }
  A.befehl("website_menue_setzen", function (a, z) {
    nurFelder(a, ["reihenfolge", "aus"], "Das Menü");
    aufbau(z).menue = { reihenfolge: kennungen(a, "reihenfolge"), aus: kennungen(a, "aus") };
    return aufbauUi(z);
  });

  // ------------------------------------------------------------ Kopf und Fuß
  function rechtUi(z, x) {
    if (!x) return null;
    if (x.seite) { var s = seite(z, x.seite); return { seite: x.seite, url: null, zustand: !s ? "geloescht" : s.schutz.aktiv ? "geschuetzt" : (s.bloecke || []).some(function (b) { return b.art === "absatz" && /^Diese Angaben sind noch redaktionell einzufügen/.test(b.text || ""); }) ? "platzhalter" : "ok", titel: s ? s.titel : null }; }
    return { seite: null, url: x.url, zustand: urlOk(x.url) ? "ok" : "ungueltig", titel: null };
  }
  function pflicht(z) {
    var r = aufbau(z).rahmen || {};
    return ["impressum", "datenschutz", "nutzungsbedingungen"].filter(function (a) { return a !== "nutzungsbedingungen" || r[a]; }).map(function (a) { var x = rechtUi(z, r[a]); return { art: a, zustand: x ? x.zustand : "fehlt" }; }).filter(function (x) { return x.zustand !== "ok"; });
  }
  function rahmenUi(z) {
    var r = aufbau(z).rahmen || {};
    return { logo: r.logo || null, impressum: rechtUi(z, r.impressum), datenschutz: rechtUi(z, r.datenschutz), nutzungsbedingungen: rechtUi(z, r.nutzungsbedingungen), sozial: r.sozial || [], plattformen: PLATTFORMEN, kontaktZeigen: !!r.kontaktZeigen };
  }
  function aufbauUi(z) { return { menue: menueUi(z), rahmen: rahmenUi(z), pflicht: pflicht(z) }; }
  function rechtLesen(v) {
    if (v == null) return null;
    if (v.seite && v.url) throw fehler("ungueltig", "Bitte wähle entweder eine Seite oder eine Adresse.");
    if (v.seite) return { seite: v.seite };
    if (v.url && String(v.url).trim()) return { url: urlPruefen(v.url) };
    return null;
  }
  A.befehl("website_rahmen_setzen", function (a, z) {
    nurFelder(a, ["impressum", "datenschutz", "nutzungsbedingungen", "sozial", "kontaktZeigen"], "Kopf und Fuß");
    var r = klon(aufbau(z).rahmen || {});
    ["impressum", "datenschutz", "nutzungsbedingungen"].forEach(function (n) {
      if (!(n in a)) return;
      r[n] = rechtLesen(a[n]);
      if (r[n] && r[n].seite && !seite(z, r[n].seite)) throw fehler("nicht_gefunden", "Diese Seite gibt es nicht (mehr).");
    });
    if ("sozial" in a) {
      r.sozial = (a.sozial || []).map(function (x) {
        if (!PLATTFORMEN.some(function (p) { return p.kennung === x.plattform; })) throw fehler("ungueltig", "Unbekannte Plattform: " + x.plattform);
        var u = urlPruefen(x.url);
        if (u.indexOf("https://") !== 0) throw fehler("ungueltig", "Social-Media-Links brauchen eine Adresse mit https://.", { feld: "url" });
        return { plattform: x.plattform, url: u };
      });
    }
    if ("kontaktZeigen" in a) {
      if (typeof a.kontaktZeigen !== "boolean") throw fehler("ungueltig", "kontaktZeigen ist ja oder nein.");
      r.kontaktZeigen = a.kontaktZeigen;
    }
    aufbau(z).rahmen = r;
    return aufbauUi(z);
  });
  function logoZeichen(z) {
    var b = (String(z.website.name || "P").trim()[0] || "P").toUpperCase().replace(/[<>&"']/g, "P");
    var svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 48"><rect width="160" height="48" rx="6" fill="#1f4f7a"/><text x="80" y="33" text-anchor="middle" font-family="Georgia, serif" font-size="26" fill="#fff">' + b + ' · Logo</text></svg>';
    return "data:image/svg+xml," + encodeURIComponent(svg);
  }
  A.routen["/api/website/logo"] = function (felder, z) {
    var d = felder.bild;
    if (!d) throw fehler("ungueltig", "Es wurde kein Bild übertragen (Feld „bild“).");
    if (["image/png", "image/jpeg", "image/webp", "image/gif"].indexOf(d.type) < 0) throw fehler("ungueltig", "Auf der Website erscheinen nur Bilder (PNG, JPEG, GIF, WebP).");
    return d.slice(0, 24).arrayBuffer().then(function (kopf) {
      // Wie der Server: die Datei, wie sie hochgeladen wurde, in ihrer Bildart; die Maße liest die
      // Attrappe nur aus einem PNG-Kopf, sonst sind sie erfunden.
      var b = new Uint8Array(kopf), v = new DataView(kopf);
      var png = b.length === 24 && String.fromCharCode(b[12], b[13], b[14], b[15]) === "IHDR";
      var r = aufbau(z).rahmen || (aufbau(z).rahmen = {});
      var sha = Array.from({ length: 64 }, function () { return "0123456789abcdef"[Math.floor(Math.random() * 16)]; }).join("");
      r.logo = { sha256: sha, typ: d.type, breite: png ? v.getUint32(16) : 160, hoehe: png ? v.getUint32(20) : 48, adresse: logoZeichen(z) };
      return { rahmen: { logo: r.logo } };
    });
  };
  A.befehl("website_logo_entfernen", function (a, z) {
    (aufbau(z).rahmen || {}).logo = null;
    return aufbauUi(z);
  });

  // ------------------------------------------------------------ Lesen und Veröffentlichen
  /** Was die nächste Veröffentlichung zeigte (in der Form der Oberfläche): nur, was erscheint. */
  function projektion(z) {
    var u = aufbauUi(z), r = u.rahmen, ang = z.website.angaben || {};
    ["impressum", "datenschutz", "nutzungsbedingungen"].forEach(function (a) { if (r[a] && r[a].zustand !== "ok" && r[a].zustand !== "platzhalter") r[a] = null; });
    r.kontaktdaten = r.kontaktZeigen && ang.email ? { email: ang.email, telefon: ang.telefon || null } : null;
    delete r.kontaktZeigen; delete r.plattformen;
    return { menue: u.menue.filter(function (e) { return e.zeigen && e.zustand === "ok"; }), rahmen: r, pflicht: [] };
  }
  var lesen = A.befehlFn("website_lesen");
  A.befehl("website_lesen", function (a, z, A_) {
    var w = lesen(a, z, A_);
    if (!w) return w;
    if (a.fassung === "veroeffentlicht") {
      var v = z.website.veroeffentlicht || {};
      if (v.stand && !v.aufbau) v.aufbau = projektion(z);
      w.aufbau = klon(v.aufbau) || { menue: [], rahmen: {}, pflicht: [] };
      return w;
    }
    w.aufbau = aufbauUi(z);
    return w;
  });
  function mitAufbau(z, v) {
    if (!v) return v;
    v.pflicht = pflicht(z);
    var pub = (z.website.veroeffentlicht || {}).aufbau, neu = projektion(z), ae = v.aenderungen || (v.aenderungen = []);
    if (!pub) return v;
    var ids = function (m) { return JSON.stringify((m || []).map(function (e) { return [e.id, e.titel]; })); };
    if (ids(pub.menue) !== ids(neu.menue)) ae.push({ art: "menue" });
    if (JSON.stringify(pub.rahmen) !== JSON.stringify(neu.rahmen)) ae.push({ art: "rahmen", felder: [] });
    return v;
  }
  var stand = A.befehlFn("website_veroeffentlichung");
  A.befehl("website_veroeffentlichung", function (a, z, A_) {
    var v = stand(a, z, A_), w = z.website.veroeffentlicht || {};
    if (w.stand && !w.aufbau) w.aufbau = projektion(z);
    return mitAufbau(z, v);
  });
  var veroeffentlichen = A.befehlFn("website_veroeffentlichen");
  A.befehl("website_veroeffentlichen", function (a, z, A_) {
    var neu = projektion(z);
    var r = veroeffentlichen(a, z, A_);
    z.website.veroeffentlicht.aufbau = neu;
    r.pflicht = pflicht(z);
    return r;
  });
  var standWiederherstellen = A.befehlFn("website_stand_wiederherstellen");
  A.befehl("website_stand_wiederherstellen", function (a, z, A_) { return mitAufbau(z, Object.assign(standWiederherstellen(a, z, A_), { pflicht: pflicht(z) })); });

  // Die Seitenvorlagen des Editors wie website::vorlagen::editor, gekürzt (die Attrappe spricht Deutsch).
  A.befehl("website_vorlagen_lesen", function (a, z) {
    function b(id, art, text, daten) { return { id: id, art: art, text: text, daten: daten || {} }; }
    function aufruf(id, titel, text, cta, g) { return b(id, "aufruf", text, { titel: titel, cta: cta, gestaltung: g }); }
    function liste(n, f) { return [0, 1, 2].slice(0, n).map(f); }
    var AKZENT = { hintergrund: "akzent", ausrichtung: "mitte", abstand: "gross" }, SANFT = { hintergrund: "sanft", ausrichtung: "mitte" };
    var name = (z.website && z.website.name) || "Alex Beispiel";
    var stimme = function (zitat, rolle) { return { zitat: zitat, name: "Vorname Nachname", rolle: rolle || "Firma oder Ort" }; };
    var fragen = b("fragen-liste", "fragen", "", { eintraege: liste(3, function (i) { return { frage: "Frage " + (i + 1) + "?", antwort: "Die Antwort darauf." }; }), gestaltung: { breite: "schmal" } });
    return { vorlagen: [
      { kennung: "startseite", titel: "Startseite", bloecke: [
        b("aufmacher", "aufmacher", "Schön, dass du da bist.", { titel: name, cta: "Zu den Texten", link: "/blog", gestaltung: { hintergrund: "sanft", abstand: "gross", ausrichtung: "mitte" } }),
        b("schwerpunkte", "karten", "", { spalten: 3, eintraege: liste(3, function (i) { return { titel: ["Erster", "Zweiter", "Dritter"][i] + " Schwerpunkt", text: "In einem Satz." }; }) }),
        b("vorstellung", "abschnitt", "Ein paar Sätze zur Person oder zum Projekt.", { titel: "Kurz vorgestellt", gestaltung: { breite: "schmal" } }),
        b("stimmen", "stimmen", "", { titel: "Das sagen andere", eintraege: liste(3, function () { return stimme("Was jemand über die Zusammenarbeit sagt."); }), gestaltung: { abstand: "gross" } }),
        b("neue", "textliste", "", { titel: "Neue Texte" }), aufruf("schreib", "Schreib mir", "Ich freue mich über deine Nachricht.", "Zum Kontakt", AKZENT)] },
      { kennung: "ueber", titel: "Über mich", bloecke: [b("ueber", "ueberschrift", "Über mich", { ebene: 2 }),
        b("ueber-text", "bild_text", "Wer ich bin, woran ich arbeite und was mich antreibt."),
        b("ueber-zahlen", "kennzahlen", "", { spalten: 3, eintraege: [{ wert: "12", text: "Jahre Erfahrung" }, { wert: "80", text: "Projekte" }, { wert: "3", text: "Sprachen" }], gestaltung: { ausrichtung: "mitte" } }),
        b("weg", "ueberschrift", "Mein Weg", { ebene: 2 }),
        b("weg-eintraege", "zeitleiste", "", { eintraege: [{ zeit: "2016", titel: "Der Anfang", text: "Wo alles begann." }, { zeit: "Heute", titel: "Jetzt", text: "Woran ich heute arbeite." }] }),
        aufruf("gespraech", "Lust auf ein Gespräch?", "", "Schreib mir", SANFT)] },
      { kennung: "team", titel: "Team", bloecke: [b("team", "aufmacher", "Wer hinter dieser Arbeit steht, in einem Satz.", { titel: "Team", gestaltung: SANFT }),
        b("personen", "personen", "", { eintraege: liste(3, function () { return { name: "Vorname Nachname", rolle: "Aufgabe", text: "Was diese Person einbringt." }; }), gestaltung: { abstand: "gross" } }),
        b("arbeit", "abschnitt", "Was uns verbindet.", { titel: "Wie wir arbeiten", gestaltung: { breite: "schmal" } }),
        aufruf("mitmachen", "Lust, mit uns zu arbeiten?", "Wir freuen uns auf deine Nachricht.", "Kontakt aufnehmen", AKZENT)] },
      { kennung: "angebot", titel: "Angebot", bloecke: [b("angebot", "aufmacher", "Was ich anbiete und für wen, in einem Satz.", { titel: "Angebot", gestaltung: SANFT }),
        b("leistungen", "karten", "", { spalten: 3, eintraege: liste(3, function (i) { return { titel: ["Erste", "Zweite", "Dritte"][i] + " Leistung", text: "Was dazugehört." }; }) }),
        b("preise", "angebote", "Drei Pakete.", { titel: "Preise", eintraege: [["Basis", "ab … €"], ["Plus", "ab … €"], ["Komplett", "auf Anfrage"]].map(function (p, i) {
          var e = { titel: p[0], preis: p[1], text: "Für wen das passt.", punkte: ["Was enthalten ist"], knopf: { beschriftung: "Anfragen", link: "" } };
          if (i === 1) e.hervorgehoben = true;
          return e;
        }), gestaltung: { ausrichtung: "mitte", abstand: "gross" } }),
        b("ablauf", "ueberschrift", "So läuft es ab", { ebene: 2 }),
        b("ablauf-schritte", "zeitleiste", "", { form: "schritte", eintraege: [{ zeit: "", titel: "Kennenlernen", text: "Ein erstes Gespräch." }, { zeit: "", titel: "Umsetzung", text: "Schritt für Schritt." }] }),
        b("fragen", "ueberschrift", "Häufige Fragen", { ebene: 2 }), fragen,
        aufruf("anfragen", "Passt etwas davon?", "Schreib mir.", "Anfragen", AKZENT)] },
      { kennung: "projekt", titel: "Projekt", bloecke: [b("projekt", "aufmacher", "Worum es in diesem Projekt geht, in einem Satz.", { titel: "Name des Projekts", gestaltung: { abstand: "gross" } }),
        b("zahlen", "kennzahlen", "", { spalten: 3, eintraege: [{ wert: "12", text: "Monate" }, { wert: "3", text: "Beteiligte" }, { wert: "1", text: "Ort" }], gestaltung: { hintergrund: "dunkel", breite: "voll", ausrichtung: "mitte" } }),
        b("ausgang", "ueberschrift", "Ausgangslage", { ebene: 2 }), b("ausgang-text", "absatz", "Was war der Anlass, und welche Frage stand am Anfang?"),
        b("schritte", "zeitleiste", "", { form: "schritte", eintraege: [{ zeit: "", titel: "Idee", text: "Wie alles begann." }, { zeit: "", titel: "Umsetzung", text: "Was getan wurde und wie." }, { zeit: "", titel: "Ergebnis", text: "Was daraus entstanden ist." }], gestaltung: { hintergrund: "sanft" } }),
        b("stimme", "stimmen", "", { eintraege: [stimme("Was die Auftraggeberin oder der Auftraggeber über das Ergebnis sagt.", "Rolle im Projekt")], gestaltung: { ausrichtung: "mitte" } }),
        aufruf("mehr", "Mehr erfahren?", "Schreib mir, wenn du Fragen zum Projekt hast.", "Kontakt aufnehmen", AKZENT)] },
      { kennung: "kontakt", titel: "Kontakt", bloecke: [b("kontakt", "ueberschrift", "Kontakt", { ebene: 2 }), b("kontakt-text", "absatz", "Wie du mich erreichst, steht hier in Kürze.", { kontakt: true }),
        b("fragen", "ueberschrift", "Häufige Fragen", { ebene: 2 }), fragen] }
    ] };
  });
})();
