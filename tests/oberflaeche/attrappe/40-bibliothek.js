/* Attrappe: Bibliothek (Medien), Formen wie src/medien.rs und src/medien/ordner.rs (erfundene
 * Beispieldaten).
 *   Datei = {id, name, typ, art, typgruppe, groesse, ordner, ordnerId, erstellt, geaendert, papierkorb,
 *            geloeschtAm, endgueltigAm, rechte, beschreibung, adresse, vorschau, fokus}; im Papierkorb
 *            bleibt eine Datei 30 Tage wie ein Text.
 *   bibliothek_liste {ordnerId?, papierkorb?, typgruppe?, anzahl?, nach?} → [Datei] (ohne papierkorb
 *     alle Dateien, auch die im Papierkorb, wie der Kern)
 *   bibliothek_ordner → [{id, name, anzahl, eltern, farbe, bild}]
 *   bibliothek_ordner_anlegen {name, eltern?} → Ordner
 *   bibliothek_ordner_aendern {id, name?, farbe?, bild? (Base64, "" entfernt)} → {id}
 *   bibliothek_ordner_verschieben {id, eltern | null} → {id, eltern}
 *   bibliothek_ordner_loeschen {id} → {id, eltern} (Dateien und Unterordner wandern eine Ebene hoch)
 *   bibliothek_verschieben {id, ordnerId | null} → Datei
 *   bibliothek_fokus_setzen {id, fokus: {x, y} | null} → Datei (nur Bilder)
 *   bibliothek_datei_angaben {id} → Datei (auch im Papierkorb)
 *   bibliothek_verwendung {id} → [{id, titel}]: Texte mit der Datei als Titelbild oder in einem Block
 *   typgruppe: bild|pdf|audio|video|dokument|sonstige wie src/medien/erkennen.rs (nach dem
 *   erkannten Typ), „alle“ oder leer ohne Filter, Unbekanntes 422 wie der Kern; jede Datei nennt
 *   ihre typgruppe. Suchen, Lesen, Anmerkungen und Stern gibt es ab Etappe 7 nicht mehr.
 *   POST /api/medien (datei, ordner: Name, sonst neu angelegt) → [Datei + {vorhanden}]
 * Die Attrappe führt Ordner unter ihrem Namen (z.medien.ordner, dateien[].ordner); Kennung,
 * Elternordner, Farbe und Bild stehen in z.medien.ordnerMeta. Bilder sind SVG-Flächen (1600 × 1000) als
 * data:-Adresse, damit die Vorschau ohne Kern etwas zeigt; der Kern liefert /api/medien/<id>/vorschau. */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  var FARBE = "#007783";

  function bild(farbe, wort) {
    var svg = "<svg xmlns='http://www.w3.org/2000/svg' width='1600' height='1000' viewBox='0 0 320 200'><rect width='320' height='200' fill='" + farbe + "'/><circle cx='250' cy='60' r='26' fill='#f6f4ee' opacity='.7'/><path d='M0 160 L80 110 L150 150 L230 90 L320 140 L320 200 L0 200Z' fill='#201e1d' opacity='.25'/><text x='20' y='34' font-family='serif' font-size='20' fill='#201e1d' opacity='.7'>" + wort + "</text></svg>";
    return "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
  }
  function tage(t, std) { var d = new Date(); d.setDate(d.getDate() - t); d.setHours(std || 9, 0, 0, 0); return d.toISOString(); }
  function art(typ, name) {
    if (/^image\//.test(typ)) return "bild";
    if (/pdf/.test(typ)) return "pdf";
    if (/^audio\//.test(typ)) return "audio";
    if (/^video\//.test(typ)) return "video";
    if (/sheet|csv/.test(typ) || /\.(xlsx?|csv)$/i.test(name)) return "xls";
    if (/^text\/|word|opendocument/.test(typ)) return "doc";
    return "datei";
  }
  var GRUPPEN = ["bild", "pdf", "audio", "video", "dokument", "sonstige"];
  function gruppe(typ, name) { var a = art(typ, name); return a === "doc" || a === "xls" ? "dokument" : a === "datei" ? "sonstige" : a; }
  /** Das Argument typgruppe wie der Kern: null ohne Filter, sonst eine Gruppe, Unbekanntes 422. */
  function gruppeArg(a) {
    var g = a.typgruppe;
    if (g == null) return null;
    if (typeof g !== "string") throw A.fehler("ungueltig", "Das Argument typgruppe hat nicht die erwartete Form.");
    g = g.trim();
    if (!g || g === "alle") return null;
    if (GRUPPEN.indexOf(g) < 0) throw A.fehler("ungueltig", "Unbekannter Medientyp. Möglich sind alle, bild, pdf, audio, video, dokument und sonstige.", { feld: "typgruppe" });
    return g;
  }
  function m(id, name, typ, groesse, ordner, t, extra) {
    return Object.assign({ id: id, name: name, typ: typ, groesse: groesse, ordner: ordner, erstellt: tage(t + 1), geaendert: tage(t), papierkorb: false,
      rechte: "", beschreibung: "", bild: null, fokus: null }, extra || {});
  }

  A.saat("medien", function (z) {
    if (z.frisch) return { ordner: [], ordnerMeta: {}, dateien: [] };
    return {
      ordner: ["Fotos", "Messkampagne", "Literatur", "Website"],
      dateien: [
        m("m-karte", "Standort_Karte.png", "image/png", 482113, "Website", 2, { rechte: "eigene Rechte", beschreibung: "Karte des Messnetzes mit vierzehn Stationen", bild: bild("#cbeeff", "Karte") }),
        m("m-station", "Messstation_Innenstadt.jpg", "image/jpeg", 1830212, "Fotos", 3, { rechte: "Foto: Kim Beispiel", beschreibung: "Messstation am Marktplatz", bild: bild("#eae7e7", "Station") }),
        m("m-park", "Stadtpark_Abend.jpg", "image/jpeg", 2210400, "Fotos", 5, { rechte: "eigene Rechte", bild: bild("#e9f8ff", "Park") }),
        m("m-hof", "Innenhof_Hochbeete.jpg", "image/jpeg", 1540900, "Fotos", 1, { rechte: "Foto: Jo Beispiel", bild: bild("#fff1f4", "Hof") }),
        m("m-messwerte", "Messwerte_Juli.csv", "text/csv", 48211, "Messkampagne", 9, { beschreibung: "Nächtliche Abkühlung je Station" }),
        m("m-protokoll", "Protokoll_Wartung.txt", "text/plain", 3120, "Messkampagne", 12),
        m("m-reader", "Reader_Stadtoekologie.pdf", "application/pdf", 5320110, "Literatur", 22, { rechte: "ungeklärt" }),
        m("m-bericht", "Zwischenbericht.pdf", "application/pdf", 2650400, "Literatur", 16, { rechte: "eigene Arbeit" }),
        m("m-plan", "Kampagnenplan.docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document", 88400, "Messkampagne", 25),
        m("m-interview", "Interview_Anwohner.m4a", "audio/mp4", 18200400, "", 13, { rechte: "Einwilligung liegt vor" }),
        m("m-messfahrt", "Messfahrt_Zeitraffer.mp4", "video/mp4", 48200400, "Messkampagne", 11, { rechte: "eigene Aufnahme" }),
        m("m-rohdaten", "Rohdaten_Juli.zip", "application/zip", 9200400, "Messkampagne", 10),
        m("m-alt", "Alter_Entwurf_Plakat.png", "image/png", 820300, "", 40, { papierkorb: true, geloeschtAm: A.vorStunden(30), bild: bild("#d7d3d3", "Plakat") })
      ]
    };
  });

  // ------------------------------------------------------------ Ordner mit Kennung
  /** Der Bestand; jeder Ordner hat seine Angaben in ordnerMeta (auch ein Ordner, den ein Ablauftest
   *  nur unter seinem Namen in z.medien.ordner einträgt). */
  function lager(z) {
    var l = z.medien;
    if (!l.ordnerMeta) l.ordnerMeta = {};
    l.ordner.forEach(function (n) { if (!l.ordnerMeta[n]) l.ordnerMeta[n] = { id: neueKennung(l, n), eltern: null, farbe: FARBE, bild: null }; });
    return l;
  }
  /** Feste Kennungen aus dem Namen (o-fotos), damit Abläufe Ordner gezielt ansprechen können. */
  function neueKennung(l, n) {
    var basis = "o-" + (n.toLowerCase().normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "ordner"), id = basis, i = 2;
    var vergeben = function (x) { return Object.keys(l.ordnerMeta).some(function (k) { return l.ordnerMeta[k].id === x; }); };
    while (vergeben(id)) id = basis + "-" + i++;
    return id;
  }
  function nameVon(z, id) { var l = lager(z); return l.ordner.find(function (n) { return l.ordnerMeta[n].id === id; }) || null; }
  function ordnerForm(z, n) {
    var l = lager(z), meta = l.ordnerMeta[n];
    return { id: meta.id, name: n, anzahl: l.dateien.filter(function (x) { return x.ordner === n && !x.papierkorb; }).length,
      eltern: meta.eltern || null, farbe: meta.farbe || FARBE, bild: meta.bild || null };
  }
  /** Der Name eines Ordners nach Kennung; sonst 404 wie der Kern. */
  function ordnerPruefen(z, id) {
    var n = id ? nameVon(z, id) : null;
    if (!n) throw A.fehler("nicht_gefunden", "Diesen Ordner gibt es nicht.");
    return n;
  }
  /** Den Elternordner gibt es, und der Ordner `n` liegt nicht schon über ihm (kein Kreis). */
  function elternPruefen(z, n, eltern) {
    if (!eltern) return null;
    var l = lager(z);
    ordnerPruefen(z, eltern);
    var eigene = n ? l.ordnerMeta[n].id : null;
    for (var x = eltern, gesehen = {}; x && !gesehen[x]; x = l.ordnerMeta[nameVon(z, x)].eltern) {
      gesehen[x] = true;
      if (x === eigene) throw A.fehler("ungueltig", "Ein Ordner kann nicht in sich selbst oder einen seiner Unterordner verschoben werden.");
    }
    return eltern;
  }
  function ordnernamePruefen(roh) {
    var n = String(roh || "").replace(/\s+/g, " ").trim();
    if (!n) throw A.fehler("ungueltig", "Bitte gib dem Ordner einen Namen.");
    if (n.length > 120) throw A.fehler("zu_gross", "Der Ordnername ist länger als 120 Zeichen.");
    if (/[\/\\\u0000-\u001f\u007f]/.test(n)) throw A.fehler("ungueltig", "Ein Ordnername enthält keine Schrägstriche und keine Steuerzeichen.");
    return n;
  }
  function gleichnamig(z, n, ohne) { return lager(z).ordner.some(function (x) { return x !== ohne && x.toLowerCase() === n.toLowerCase(); }); }
  function ordnerAnlegen(z, n, eltern) {
    var l = lager(z);
    l.ordner.push(n);
    l.ordnerMeta[n] = { id: neueKennung(l, n), eltern: eltern || null, farbe: FARBE, bild: null };
    return ordnerForm(z, n);
  }

  // ------------------------------------------------------------ Dateien
  function datei(z, x) {
    var l = lager(z), o = x.ordner || "";
    return { id: x.id, name: x.name, typ: x.typ, art: art(x.typ, x.name), typgruppe: gruppe(x.typ, x.name), groesse: x.groesse,
      ordner: o, ordnerId: o && l.ordnerMeta[o] ? l.ordnerMeta[o].id : null, erstellt: x.erstellt, geaendert: x.geaendert, papierkorb: !!x.papierkorb, geloeschtAm: x.papierkorb ? x.geloeschtAm || null : null,
      endgueltigAm: x.papierkorb && x.geloeschtAm ? new Date(Date.parse(x.geloeschtAm) + 30 * 864e5).toISOString() : null, rechte: x.rechte, beschreibung: x.beschreibung,
      // Der Kern nennt /api/medien/<id>; ohne Kern ein Sprungziel. data: geht nur als Bild
      // (vorschau), P.h setzt es nie in einen Link.
      adresse: "#datei-" + x.id, vorschau: x.bild || null, fokus: x.fokus ? A.klon(x.fokus) : null };
  }
  /** Eine Datei des Bestands; sonst gibt es sie nicht (404, auch bei bekannter Kennung). */
  function finde(z, id) {
    var x = lager(z).dateien.find(function (y) { return y.id === id; });
    if (!x) throw A.fehler("nicht_gefunden", "Diese Datei gibt es nicht (mehr).");
    return x;
  }

  A.befehl("bibliothek_liste", function (a, z) {
    var g = gruppeArg(a), o = null;
    // Nach Kennung (ordnerId, null: ohne Ordner).
    if (a.ordnerId !== undefined) o = a.ordnerId === null ? "" : nameVon(z, a.ordnerId);
    if (a.ordnerId && o === null) return [];
    // Wie der Kern: zuletzt geänderte zuerst, höchstens `anzahl` (1 bis 5000), mit `nach` die Seite
    // hinter dieser Datei.
    var anzahl = a.anzahl == null ? 5000 : a.anzahl;
    if (typeof anzahl !== "number" || anzahl % 1 || anzahl < 1 || anzahl > 5000) throw A.fehler("ungueltig", "Eine Seite der Liste hat 1 bis 5000 Dateien.", { feld: "anzahl" });
    var l = lager(z).dateien.filter(function (x) {
      return (a.papierkorb == null || !!x.papierkorb === !!a.papierkorb) && (o === null || (x.ordner || "") === o) && (!g || gruppe(x.typ, x.name) === g);
    }).map(function (x) { return datei(z, x); }).sort(function (p, q) {
      return String(q.geaendert || "").localeCompare(String(p.geaendert || "")) || String(p.id).localeCompare(String(q.id));
    });
    if (a.nach) l = l.filter(function (x) {
      var gz = String(x.geaendert || ""), nz = String(a.nach.geaendert || "");
      return gz < nz || (gz === nz && String(x.id) > String(a.nach.id));
    });
    return l.slice(0, anzahl);
  });
  A.befehl("bibliothek_ordner", function (a, z) {
    return lager(z).ordner.map(function (n) { return ordnerForm(z, n); });
  });
  A.befehl("bibliothek_ordner_anlegen", function (a, z) {
    var n = ordnernamePruefen(a.name);
    if (gleichnamig(z, n)) throw A.fehler("ungueltig", "Einen Ordner mit diesem Namen gibt es schon.");
    return ordnerAnlegen(z, n, elternPruefen(z, null, a.eltern || null));
  });
  /* Wie src/medien/ordner.rs: die Datei des Betreibers (bis 1 MB) mit ihrem Medientyp, am Inhalt
   * erkannt. Metadaten entfernt der Kern; die Attrappe übernimmt die Bytes, wie sie sind. */
  function ordnerbild(b64) {
    var s = String(b64).trim();
    if (s.length > Math.ceil(1048576 / 3) * 4 + 4) throw A.fehler("zu_gross", "Das Ordnerbild ist zu groß (höchstens 1 MB). Wähle ein kleineres Bild.");
    var typ = /^iVBORw0KGgo/.test(s) ? "image/png" : /^\/9j\//.test(s) ? "image/jpeg" : /^R0lGOD/.test(s) ? "image/gif"
      : /^UklGR/.test(s) && atob(s.slice(0, 16)).slice(8, 12) === "WEBP" ? "image/webp" : null;
    if (!typ) throw A.fehler("ungueltig", "Als Ordnerbild eignen sich PNG, JPEG, GIF und WebP.");
    return "data:" + typ + ";base64," + s;
  }

  A.befehl("bibliothek_ordner_aendern", function (a, z) {
    var neu = a.name != null ? ordnernamePruefen(a.name) : null;
    var farbe = a.farbe != null ? String(a.farbe).trim() : null;
    if (farbe != null && !/^#[0-9a-fA-F]{6}$/.test(farbe)) throw A.fehler("ungueltig", "Bitte wähle eine gültige Ordnerfarbe.");
    var n = ordnerPruefen(z, a.id), l = lager(z), meta = l.ordnerMeta[n];
    if (neu != null && neu !== n) {
      if (gleichnamig(z, neu, n)) throw A.fehler("ungueltig", "Einen Ordner mit diesem Namen gibt es bereits.");
      l.ordner[l.ordner.indexOf(n)] = neu;
      l.ordnerMeta[neu] = meta; delete l.ordnerMeta[n];
      l.dateien.forEach(function (d) { if (d.ordner === n) d.ordner = neu; });
    }
    if (farbe != null) meta.farbe = farbe.toLowerCase();
    if (a.bild !== undefined) meta.bild = a.bild ? ordnerbild(a.bild) : null;
    return { id: meta.id };
  });
  A.befehl("bibliothek_ordner_verschieben", function (a, z) {
    var n = ordnerPruefen(z, a.id), meta = lager(z).ordnerMeta[n];
    meta.eltern = elternPruefen(z, n, a.eltern || null);
    return { id: meta.id, eltern: meta.eltern };
  });
  A.befehl("bibliothek_ordner_loeschen", function (a, z) {
    var n = ordnerPruefen(z, a.id), l = lager(z), meta = l.ordnerMeta[n], eltern = meta.eltern || null, elternName = eltern ? nameVon(z, eltern) : "";
    // Wie der Kern: Dateien und Unterordner wandern zum bisherigen Elternordner, nichts wird vernichtet.
    l.dateien.forEach(function (d) { if (d.ordner === n) d.ordner = elternName || ""; });
    l.ordner.forEach(function (x) { if (l.ordnerMeta[x].eltern === meta.id) l.ordnerMeta[x].eltern = eltern; });
    l.ordner = l.ordner.filter(function (x) { return x !== n; });
    delete l.ordnerMeta[n];
    return { id: meta.id, eltern: eltern };
  });
  A.befehl("bibliothek_datei_angaben", function (a, z) { return datei(z, finde(z, a.id)); });
  // Wie medien::verwendung: unter den Medienschlüsseln in jeder Tiefe, ohne Papierkorb und ausgeblendete Seiten.
  function nennt(x, id) {
    return !!x && typeof x === "object" && Object.keys(x).some(function (k) {
      return ["medien", "bildId", "medienId", "bild"].indexOf(k) >= 0 && typeof x[k] === "string" ? x[k].trim() === id : nennt(x[k], id);
    });
  }
  A.befehl("bibliothek_verwendung", function (a, z) {
    var id = finde(z, a.id).id, an = !A.websiteAn || A.websiteAn();
    return (z.texte || []).filter(function (t) { return (an || t.ort !== "seite") && (t.vorschaubild === id || nennt(t.bloecke, id)); })
      .sort(function (x, y) { return x.geaendert < y.geaendert ? 1 : x.geaendert > y.geaendert ? -1 : 0; })
      .map(function (t) { return { id: t.id, titel: t.titel }; });
  });
  A.befehl("bibliothek_umbenennen", function (a, z) { var x = finde(z, a.id); if (!String(a.name || "").trim()) throw A.fehler("ungueltig", "Eine Datei braucht einen Namen."); x.name = String(a.name).trim(); x.geaendert = A.jetzt(); return datei(z, x); });
  A.befehl("bibliothek_verschieben", function (a, z) {
    var x = finde(z, a.id);
    // Nach Kennung (ordnerId, null: ohne Ordner), wie der Kern.
    if (a.ordnerId === undefined) throw A.fehler("ungueltig", "Der Zielordner fehlt.", { feld: "ordnerId" });
    x.ordner = a.ordnerId === null ? "" : ordnerPruefen(z, a.ordnerId); x.geaendert = A.jetzt(); return datei(z, x);
  });
  A.befehl("bibliothek_angaben_setzen", function (a, z) {
    var x = finde(z, a.id);
    if (a.rechte != null) x.rechte = String(a.rechte).trim();
    if (a.beschreibung != null) x.beschreibung = String(a.beschreibung).trim();
    x.geaendert = A.jetzt(); return datei(z, x);
  });
  A.befehl("bibliothek_fokus_setzen", function (a, z) {
    var f = a.fokus;
    if (f != null && !(f.x >= 0 && f.x <= 100 && f.y >= 0 && f.y <= 100 && f.x === Math.round(f.x) && f.y === Math.round(f.y))) throw A.fehler("ungueltig", "Der Bildausschnitt liegt zwischen 0 und 100 Prozent.", { feld: "fokus" });
    var x = finde(z, a.id);
    if (!/^image\//.test(x.typ)) throw A.fehler("ungueltig", "Einen Bildausschnitt gibt es nur für Bilder.");
    x.fokus = f == null ? null : { x: f.x, y: f.y };
    x.geaendert = A.jetzt();
    return datei(z, x);
  });
  A.befehl("bibliothek_papierkorb", function (a, z) {
    var x = finde(z, a.id);
    if (!!a.papierkorb !== !!x.papierkorb) x.geloeschtAm = a.papierkorb ? A.jetzt() : null;
    x.papierkorb = !!a.papierkorb;
    return datei(z, x);
  });
  A.befehl("bibliothek_endgueltig_loeschen", function (a, z) {
    var x = finde(z, a.id);
    lager(z).dateien = lager(z).dateien.filter(function (y) { return y.id !== x.id; });
    return { ok: true, geloescht: true };
  });

  // Upload wie POST /api/medien: ein Feld „datei“ (File), wahlweise „ordner“ (Name, sonst neu angelegt).
  A.routen["/api/medien"] = function (felder, z) {
    var f = felder.datei;
    if (!f) throw A.fehler("ungueltig", "Es wurde keine Datei mitgeschickt.");
    var typ = f.type || "application/octet-stream";
    // Dieselben Bytes im Bestand: kein zweiter Eintrag (gleicher Blob beim Kern).
    var vorhanden = lager(z).dateien.find(function (y) { return y.name === f.name && y.groesse === f.size && !y.papierkorb; });
    if (vorhanden) return [Object.assign(datei(z, vorhanden), { vorhanden: true })];
    var ordner = String(felder.ordner || "").trim();
    if (ordner) {
      var da = lager(z).ordner.find(function (x) { return x.toLowerCase() === ordner.toLowerCase(); });
      if (da) ordner = da; else { ordner = ordnernamePruefen(ordner); ordnerAnlegen(z, ordner, null); }
    }
    var x = m(A.kennung("m"), f.name, typ, f.size || 0, ordner, 0, { erstellt: A.jetzt(), geaendert: A.jetzt(),
      bild: /^image\//.test(typ) ? bild("#cbeeff", f.name.slice(0, 18)) : null });
    lager(z).dateien.unshift(x);
    return [Object.assign(datei(z, x), { vorhanden: false })];
  };

  /* Wie werkstatt_bibliothek_hinzufuegen (src/medien.rs): nur mit dem Dialog des Systems (w.dialog).
   * Er „wählt“ w.dialogWahl.dateien ([{name, typ, groesse}]); ohne Angabe bricht der Betreiber ab. */
  A.werkstattBefehl("werkstatt_bibliothek_hinzufuegen", function (a, w) {
    if (!w.dialog) throw A.fehler("nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Ziehe die Dateien in die Bibliothek.");
    var l = (w.dialogWahl || {}).dateien;
    if (!l) return { hochgeladen: null, fehler: [] };
    // Jede Datei für sich: Eine zu große oder unlesbare kommt nicht hinein, die übrigen schon.
    var z = A.zustand(), aus = { hochgeladen: [], fehler: [] };
    l.forEach(function (f) {
      if ((f.groesse || 0) > 2 * 1024 * 1024 * 1024) { aus.fehler.push({ name: f.name, text: "„" + f.name + "“ ist größer als 2 GB." }); return; }
      if (f.unlesbar) { aus.fehler.push({ name: f.name, text: "Die Datei ließ sich nicht lesen." }); return; }
      aus.hochgeladen.push(A.routen["/api/medien"]({ datei: { name: f.name, type: f.typ, size: f.groesse || 1 }, ordner: a.ordner || "" }, z)[0]);
    });
    return aus;
  });
  /* Wie werkstatt_bibliothek_speichern: „Speichern unter“ wählt w.dialogWahl.speichern. */
  A.werkstattBefehl("werkstatt_bibliothek_speichern", function (a, w) {
    if (!w.dialog) throw A.fehler("nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Lade die Datei über den Link herunter.");
    var x = finde(A.zustand(), a.id);
    var ziel = (w.dialogWahl || {}).speichern || null;
    if (ziel) w.gespeichert = { id: x.id, pfad: ziel };
    return { gespeichert: ziel };
  });
})();
