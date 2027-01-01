/* Attrappe: Texte, Revisionen, Papierkorb und Kategorien wie der Kern (src/inhalte.rs,
 * src/inhalte/texte.rs, papierkorb.rs, taxonomie.rs). Ein unbekannter Text ist 404.
 * - texte_liste {bereich?: "alle"}: alle Texte (bereich „website“ liefert 06-textstatus.js).
 * - texte_zuletzt {anzahl?: 1..20 (5), dazu?: [id] (höchstens 20)} → [{id, titel, geaendert,
 *   kategorien}], neueste zuerst: der Abgleich der Seitenleiste.
 * - Einordnung aus der Textübersicht: text_speichern {id, revision, kategorien} wie im
 *   Editor; eine veraltete Revision ist ein Konflikt (409), nichts wird überschrieben.
 * - text_vorschaubild_setzen {id, medium | null}: ein Bild der Bibliothek als Blogbild → Textkopf.
 * Textkopf = {id, titel, beschreibung, sprache, kategorien, woerter, revision, erstellt, geaendert,
 *   veroeffentlicht, veroeffentlichtAm, slug, vorschaubild}; sprache ist die der Website (E33). Den
 *   Stand auf der Website und den Passwortschutz ergänzen 06-textstatus.js und 58-beitragsschutz.js.
 * Papierkorb: text_loeschen legt den Text nach z.papierkorb ([{text, geloeschtAm}]; die Startseite
 *   nicht: 409 `startseite`, A.startseiteBleibt in 06-textstatus.js); dort fehlt er
 *   allen übrigen Befehlen (text_lesen 404 mit details {papierkorb: true, id}). Die Frist ist wie
 *   beim Kern fest 30 Tage; Abgelaufenes fehlt sofort und wird beim nächsten Zugriff gelöscht.
 *   texte_papierkorb, text_wiederherstellen, text_endgueltig_loeschen und papierkorb_leeren {ids}
 *   wie der Kern.
 * Kategorien (ab Etappe 7 die einzige Einordnung): taxonomie_liste → {kategorien: [{id, name, anzahl}]}.
 * Die Beispieltexte liefert 05-texte.js. */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  // Wie texte::BLOCKARTEN; aufmacher, aufruf, textliste und kontaktformular ab Etappe 2c (Seiten sind Texte), abschnitt ab Etappe 3,
  // stimmen, personen und angebote ab dem Baukasten der Website.
  var ARTEN = ["absatz", "ueberschrift", "zitat", "liste", "bild_text", "tabelle", "schritte", "infokasten", "spalten", "abbildung", "umbruch", "galerie", "einbettung",
    "karten", "kennzahlen", "fragen", "zeitleiste", "checkliste", "trennlinie", "aufmacher", "aufruf", "textliste", "kontaktformular", "abschnitt",
    "stimmen", "personen", "angebote"];
  var TAGE = 30;
  function fehler(c, t, d) { return A.fehler(c, t, d); }

  function woerter(bloecke) { return (bloecke || []).reduce(function (n, b) { return n + String(b.text || "").split(/\s+/).filter(Boolean).length; }, 0); }
  function slug(titel) { return String(titel).toLowerCase().replace(/ä/g, "ae").replace(/ö/g, "oe").replace(/ü/g, "ue").replace(/ß/g, "ss").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, ""); }
  function neuesteZuerst(x, y) { return y.geaendert < x.geaendert ? -1 : 1; }
  /** Die eine Sprache der Website; jeder Text hat sie (E33). */
  function sprache() { var w = A.zustand().website; return (w && w.sprache) || "de"; }
  function kopf(t) {
    return { id: t.id, titel: t.titel, beschreibung: t.beschreibung || "", sprache: sprache(), kategorien: t.kategorien || [], woerter: woerter(t.bloecke), revision: t.revision,
      erstellt: t.erstellt, geaendert: t.geaendert, veroeffentlicht: !!t.veroeffentlicht, veroeffentlichtAm: t.veroeffentlichtAm || null,
      slug: t.slug || slug(t.titel), vorschaubild: t.vorschaubild || null };
  }
  /** Wie der Kern: Ein Block ohne Angaben kommt ohne `daten`. */
  function voll(t) {
    return Object.assign(kopf(t), { bloecke: (t.bloecke || []).map(function (b) {
      if (!b.daten || Object.keys(b.daten).length) return b;
      var ohne = Object.assign({}, b); delete ohne.daten; return ohne;
    }) });
  }
  function text(z, id) {
    var t = (z.texte || []).find(function (x) { return x.id === id; });
    if (!t) A.textFehlt(z, id);
    return t;
  }
  // ------------------------------------------------------------ Papierkorb
  function endgueltigAm(z, e) { return new Date(Date.parse(e.geloeschtAm) + TAGE * 864e5).toISOString(); }
  /** Die Einträge des Papierkorbs, deren Frist läuft; Abgelaufenes löscht die Attrappe dabei endgültig. */
  function korb(z) {
    z.papierkorb = (z.papierkorb || []).filter(function (e) { return Date.parse(endgueltigAm(z, e)) > Date.now(); });
    return z.papierkorb;
  }
  function imKorb(z, id) { return korb(z).find(function (e) { return e.text.id === id; }) || null; }
  /** 404 wie der Kern; liegt der Text im Papierkorb, mit details {papierkorb: true, id}. */
  A.textFehlt = function (z, id) {
    if (imKorb(z, id)) throw fehler("nicht_gefunden", "Dieser Text liegt im Papierkorb. Stelle ihn dort wieder her, um ihn zu öffnen.", { papierkorb: true, id: id });
    throw fehler("nicht_gefunden", "Diesen Text gibt es nicht (mehr).");
  };
  function bloeckePruefen(bl) {
    var gesehen = {};
    return (bl || []).map(function (b) {
      // Ältere Arten in der Form ab Etappe 3, wie bloecke::neue_form im Kern.
      var neu = { text_bild: ["bild_text", "bildseite", "rechts"], bildfolge: ["galerie", "anordnung", "folge"] }[b.art];
      if (neu) { b = Object.assign({}, b, { art: neu[0], daten: Object.assign({}, b.daten) }); b.daten[neu[1]] = neu[2]; }
      if (ARTEN.indexOf(b.art) < 0) throw fehler("ungueltig", "Unbekannte Blockart: " + b.art);
      var id = b.id && !gesehen[b.id] ? b.id : A.kennung("b"); gesehen[id] = true;
      return { id: id, art: b.art, text: String(b.text || ""), daten: b.daten || {} };
    });
  }
  function taxPruefen(z, kats) {
    (kats || []).forEach(function (k) { if (!z.kategorien.some(function (x) { return x.id === k; })) throw fehler("ungueltig", "Unbekannte Kategorie."); });
  }
  function versionMerken(t) {
    t.versionen = t.versionen || [];
    t.versionen.unshift({ revision: t.revision, gespeichert: t.geaendert, woerter: woerter(t.bloecke), titel: t.titel, bloecke: A.klon(t.bloecke) });
    t.versionen = t.versionen.slice(0, 200);
  }
  A.textKopf = kopf;

  /** Wie texte::liste: Bei ausgeschalteter Website-Funktion fehlen die Seiten der Website (ab 1.0.0). */
  function sichtbar(z) { var an = !A.websiteAn || A.websiteAn(); return (z.texte || []).filter(function (t) { return an || t.ort !== "seite"; }); }
  A.befehl("texte_liste", function (a, z) {
    var bereich = a.bereich == null ? "" : String(a.bereich).trim();
    if (bereich !== "" && bereich !== "alle") throw fehler("ungueltig", "Diesen Bereich gibt es nicht (alle, website).", { feld: "bereich" });
    return sichtbar(z).sort(neuesteZuerst).map(kopf);
  });
  A.befehl("texte_zuletzt", function (a, z) {
    var n = a.anzahl == null ? 5 : a.anzahl, dazu = a.dazu == null ? [] : a.dazu;
    if (typeof n !== "number" || Math.floor(n) !== n || n < 1 || n > 20 || !Array.isArray(dazu) || dazu.length > 20) {
      throw fehler("ungueltig", "Es gibt höchstens 20 zuletzt bearbeitete Texte je Abfrage.");
    }
    return sichtbar(z).sort(neuesteZuerst).filter(function (t, i) { return i < n || dazu.indexOf(t.id) >= 0; })
      .map(function (t) { return { id: t.id, titel: t.titel, geaendert: t.geaendert, kategorien: t.kategorien || [] }; });
  });
  A.befehl("text_lesen", function (a, z) { return voll(text(z, a.id)); });
  A.befehl("text_anlegen", function (a, z) {
    var titel = String(a.titel || "").trim();
    if (!titel) throw fehler("ungueltig", "Bitte gib dem Text einen Titel.");
    taxPruefen(z, a.kategorien);
    var t = { id: A.kennung("t"), titel: titel, beschreibung: a.beschreibung || "", kategorien: a.kategorien || [], bloecke: bloeckePruefen(a.bloecke || [{ art: "absatz", text: "" }]),
      revision: 1, erstellt: A.jetzt(), geaendert: A.jetzt(), veroeffentlicht: false };
    versionMerken(t);
    z.texte.unshift(t);
    return voll(t);
  });
  A.befehl("text_speichern", function (a, z) {
    var t = text(z, a.id);
    if (a.revision !== t.revision) throw fehler("konflikt", "Der Text wurde inzwischen an anderer Stelle geändert.", { id: t.id, revision: t.revision, geaendert: t.geaendert });
    var vorher = JSON.stringify([t.titel, t.beschreibung, t.bloecke, t.kategorien]);
    if (a.titel != null) { if (!String(a.titel).trim()) throw fehler("ungueltig", "Bitte gib dem Text einen Titel."); t.titel = String(a.titel).trim(); }
    if (a.beschreibung != null) t.beschreibung = a.beschreibung;
    if (a.bloecke) t.bloecke = bloeckePruefen(a.bloecke);
    if (a.kategorien) { taxPruefen(z, a.kategorien); t.kategorien = a.kategorien; }
    // Unveränderter Inhalt erzeugt keine Revision (wie der Kern).
    if (JSON.stringify([t.titel, t.beschreibung, t.bloecke, t.kategorien]) !== vorher) { t.revision += 1; t.geaendert = A.jetzt(); versionMerken(t); }
    return voll(t);
  });
  /** Revision ist Pflicht (wie der Kern): ohne 422 mit feld "revision", veraltet 409. */
  A.revisionPruefen = function (a, t) {
    if (a.revision == null) throw fehler("ungueltig", "Die Revision des Texts fehlt.", { feld: "revision" });
    if (a.revision !== t.revision) throw fehler("konflikt", "Der Text wurde inzwischen an anderer Stelle geändert.", { id: t.id, revision: t.revision, geaendert: t.geaendert });
  };
  A.befehl("text_umbenennen", function (a, z) {
    var t = text(z, a.id);
    A.revisionPruefen(a, t);
    var titel = String(a.titel || "").trim();
    if (!titel) throw fehler("ungueltig", "Bitte gib dem Text einen Titel.");
    t.titel = titel; t.revision += 1; t.geaendert = A.jetzt(); versionMerken(t);
    return kopf(t);
  });
  /** Wie der Kern: ein Bild der Bibliothek (nicht im Papierkorb) oder null; Antwort ist der Textkopf
   *  samt den Angaben der späteren Dateien (Stand), ohne Blöcke. */
  A.befehl("text_vorschaubild_setzen", function (a, z) {
    var t = text(z, a.id), m = a.medium == null ? null : String(a.medium);
    if (m !== null && m !== (t.vorschaubild || null)) {
      var d = ((z.medien || {}).dateien || []).find(function (x) { return x.id === m && !x.papierkorb; });
      if (!d || !/^image\//.test(d.typ)) throw fehler("ungueltig", "Wähle ein vorhandenes Bild.");
    }
    t.vorschaubild = m;
    var k = A.befehlFn("text_lesen")({ id: t.id }, z, A);
    delete k.bloecke; delete k.angaben;
    return k;
  });
  A.befehl("text_duplizieren", function (a, z) {
    var t = text(z, a.id);
    var k = A.klon(t); k.id = A.kennung("t"); k.titel = t.titel + " (Kopie)"; k.revision = 1; k.erstellt = k.geaendert = A.jetzt(); k.veroeffentlicht = false; k.versionen = []; delete k.slug;
    versionMerken(k); z.texte.unshift(k);
    return voll(k);
  });
  A.befehl("text_loeschen", function (a, z) {
    if (!a.id) throw fehler("ungueltig", "Das Argument id fehlt.", { feld: "id" });
    var t = (z.texte || []).find(function (x) { return x.id === a.id; });
    // Schon gelöscht ist kein Fehler (wie der Kern).
    if (!t) return { ok: true, geloescht: false, papierkorb: false, endgueltigAm: null };
    if (t.startseite && !a.auchStartseite) throw A.startseiteBleibt();
    t.startseite = false;
    z.texte = z.texte.filter(function (x) { return x.id !== t.id; });
    var e = { text: t, geloeschtAm: A.jetzt() };
    korb(z).unshift(e);
    return { ok: true, geloescht: true, papierkorb: true, endgueltigAm: endgueltigAm(z, e) };
  });
  A.befehl("texte_papierkorb", function (a, z) {
    var l = korb(z).slice().sort(function (x, y) { return y.geloeschtAm < x.geloeschtAm ? -1 : 1; }).map(function (e) {
      var t = e.text;
      return { id: t.id, titel: t.titel, beschreibung: t.beschreibung || "", sprache: sprache(), woerter: woerter(t.bloecke),
        geaendert: t.geaendert, geloeschtAm: e.geloeschtAm, endgueltigAm: endgueltigAm(z, e),
        vorgemerkt: !!t.veroeffentlicht, online: t.onlineRevision != null };
    });
    return { texte: l, tage: TAGE };
  });
  A.befehl("text_wiederherstellen", function (a, z) {
    if (!a.id) throw fehler("ungueltig", "Das Argument id fehlt.", { feld: "id" });
    var e = imKorb(z, a.id);
    if (!e) {
      var da = (z.texte || []).find(function (x) { return x.id === a.id; });
      if (!da) throw fehler("nicht_gefunden", "Diesen Text gibt es nicht (mehr).");
      return { ok: true, wiederhergestellt: false, text: kopf(da) };
    }
    z.papierkorb = z.papierkorb.filter(function (x) { return x !== e; });
    z.texte.unshift(e.text);
    if (e.text.ort === "seite" && !z.texte.some(function (x) { return x.ort === "seite" && x.id !== e.text.id; })) e.text.startseite = true;
    return { ok: true, wiederhergestellt: true, text: kopf(e.text) };
  });
  A.befehl("text_endgueltig_loeschen", function (a, z) {
    if (!a.id) throw fehler("ungueltig", "Das Argument id fehlt.", { feld: "id" });
    if ((z.texte || []).some(function (x) { return x.id === a.id; })) throw A.fehler("nicht_im_papierkorb", "Endgültig löschen lassen sich nur Texte im Papierkorb. Lösche den Text zuerst.", null, 409);
    var vorher = korb(z).length;
    z.papierkorb = z.papierkorb.filter(function (e) { return e.text.id !== a.id; });
    return { ok: true, geloescht: z.papierkorb.length < vorher };
  });
  A.befehl("papierkorb_leeren", function (a, z) {
    if (!Array.isArray(a.ids)) throw fehler("ungueltig", "Das Argument ids fehlt.", { feld: "ids" });
    if (a.ids.length > 5000) throw fehler("ungueltig", "Höchstens 5000 Texte auf einmal.");
    var vorher = korb(z).length;
    z.papierkorb = z.papierkorb.filter(function (e) { return a.ids.indexOf(e.text.id) < 0; });
    return { ok: true, geloescht: vorher - z.papierkorb.length };
  });
  A.befehl("text_versionen", function (a, z) {
    return (text(z, a.id).versionen || []).map(function (v) { return { revision: v.revision, gespeichert: v.gespeichert, woerter: v.woerter, titel: v.titel }; });
  });
  A.befehl("text_version_lesen", function (a, z) {
    var t = text(z, a.id), v = (t.versionen || []).find(function (x) { return x.revision === a.revision; });
    if (!v) throw fehler("nicht_gefunden", "Diese Version gibt es nicht.");
    return Object.assign(voll(t), { revision: v.revision, titel: v.titel, bloecke: v.bloecke, geaendert: v.gespeichert });
  });
  A.befehl("text_veroeffentlichung_setzen", function (a, z) {
    var t = text(z, a.id);
    t.veroeffentlicht = !!a.veroeffentlicht; t.veroeffentlichtAm = t.veroeffentlicht ? A.jetzt() : null;
    return kopf(t);
  });

  // ------------------------------------------------------------ Kategorien
  function taxListe(z) {
    return z.kategorien.map(function (x) {
      return { id: x.id, name: x.name, anzahl: z.texte.filter(function (t) { return (t.kategorien || []).indexOf(x.id) >= 0; }).length };
    }).sort(function (a, b) { return a.name.localeCompare(b.name, "de"); });
  }
  A.befehl("taxonomie_liste", function (a, z) { return { kategorien: taxListe(z) }; });
  function eindeutig(z, name, ohne) {
    var n = String(name || "").trim();
    if (!n) throw fehler("ungueltig", "Bitte gib einen Namen ein.");
    if (z.kategorien.some(function (x) { return x.id !== ohne && x.name.toLowerCase() === n.toLowerCase(); })) throw fehler("ungueltig", "Diesen Namen gibt es schon.");
    return n;
  }
  A.befehl("kategorie_anlegen", function (a, z) {
    var x = { id: A.kennung("k"), name: eindeutig(z, a.name) }; z.kategorien.push(x); return { id: x.id, name: x.name, anzahl: 0 };
  });
  A.befehl("kategorie_umbenennen", function (a, z) {
    var x = z.kategorien.find(function (y) { return y.id === a.id; }); if (!x) throw fehler("nicht_gefunden", "Gibt es nicht (mehr).");
    x.name = eindeutig(z, a.name, a.id); return taxListe(z).find(function (y) { return y.id === a.id; });
  });
  A.befehl("kategorie_loeschen", function (a, z) {
    z.kategorien = z.kategorien.filter(function (y) { return y.id !== a.id; });
    z.texte.forEach(function (t) { t.kategorien = (t.kategorien || []).filter(function (i) { return i !== a.id; }); });
    return null;
  });
  // Wie src/inhalte/taxonomie.rs: `ziel` tritt an die Stelle von `id` (ohne Doppel), jeder
  // betroffene Text bekommt eine neue Revision, Texte im Papierkorb nicht; dann ist `id` weg.
  A.befehl("kategorie_zusammenfuehren", function (a, z) {
    var x = z.kategorien.find(function (y) { return y.id === a.id; }), ziel = z.kategorien.find(function (y) { return y.id === a.ziel; });
    if (a.id === a.ziel) throw fehler("ungueltig", "Wähle eine andere Kategorie, mit der zusammengeführt wird.", { feld: "ziel" });
    if (!x) throw fehler("nicht_gefunden", "Gibt es nicht (mehr).");
    if (!ziel) throw fehler("nicht_gefunden", "Gibt es nicht (mehr).", { feld: "ziel" });
    function ersetzen(t) {
      var ids = (t.kategorien || []).slice(), i = ids.indexOf(a.id);
      if (i < 0) return false;
      if (ids.indexOf(a.ziel) >= 0) ids.splice(i, 1); else ids[i] = a.ziel;
      t.kategorien = ids;
      return true;
    }
    var n = 0;
    z.texte.forEach(function (t) { if (ersetzen(t)) { t.revision += 1; t.geaendert = A.jetzt(); versionMerken(t); n += 1; } });
    korb(z).forEach(function (e) { ersetzen(e.text); });
    z.kategorien = z.kategorien.filter(function (y) { return y.id !== a.id; });
    return { ok: true, texte: n, ziel: taxListe(z).find(function (y) { return y.id === a.ziel; }) };
  });

  A.saat("kategorien", function (z) { return z.frisch ? [] : [{ id: "k-fach", name: "Fachtext" }, { id: "k-essay", name: "Essay" }, { id: "k-antrag", name: "Antrag" }, { id: "k-lehre", name: "Lehre" }, { id: "k-news", name: "Newsletter" }]; });
})();
