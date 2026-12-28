/* Attrappe: Betrieb (Sicherung und Diagnose) und Protokoll mit erfundenen Daten in den Formen
 * des Kerns (src/betrieb.rs, src/betrieb/sicherung.rs, src/protokoll.rs; beschrieben im Kopf von
 * oberflaeche/backend/app/seiten/einstellungen.js und einstellungen_audit.js).
 *
 * Sicherung: Die Beispieldaten sind eingerichtet; eine Sicherung braucht etwa drei Sekunden, die
 * älteste ist für einen früheren Schlüssel verschlüsselt; der Zeitplan ist fest täglich (rhythmus „aus“
 * nur für Prüfungen über A.testAendern). Den Wiederherstellungsschlüssel erzeugt die
 * Werkstatt (00-kern.js, werkstatt_einrichten und werkstatt_schluessel_erneuern); eine Website übernimmt
 * dessen Empfänger. Den Stand einer Website ohne Empfänger stellt
 * A.testAendern(function (z) { z.sicherung.eingerichtet = false; z.sicherung.schluessel = null; }) her.
 * Der Ordner für Sicherungen gehört der Werkstatt (werkstatt_sicherungsordner_setzen, 00-kern.js); jede
 * Sicherung merkt sich, ob sie dort liegt (ort „gewaehlt“) oder im Ordner der Website. Zurücksetzen
 * (werkstatt_website_zuruecksetzen) legt hier nur die Sicherung „vor_schritt“ an; den Inhalt ändert die
 * Attrappe dabei nicht.
 * Protokoll: einige erfundene Einträge, verkettet wie im Kern, aber mit einer Ersatz-Prüfsumme (die
 * Attrappe rechnet kein SHA-256). Neue Einträge entstehen nur für Ereignisse der Werkstatt
 * (A.protokollieren), nicht für die Befehle der Attrappe. Ändert ein Test einen Eintrag (etwa
 * A.testAendern(function (z) { z.protokoll[3].name = "text_loeschen"; })), meldet protokoll_pruefen
 * den Bruch bei diesem Eintrag (hier Nummer 4). */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  /** Der Ordner der geöffneten Website (<wurzel>/websites/<kennung>). */
  function ordner() { return A.websiteOrdner(); }
  // Fingerabdrücke wie sicherung::fingerabdruck (erfunden): der jetzige und ein früherer Empfänger.
  var SCHLUESSEL = "3f2a 9c1b 7e44 0d58", FRUEHER = "a07c 51e9 2b6d 88f3";
  var ANFANG = "0000000000000000000000000000000000000000000000000000000000000000";

  function uuid() { return "xxxxxxxx-xxxx-4xxx-8xxx-xxxxxxxxxxxx".replace(/x/g, function () { return (Math.random() * 16 | 0).toString(16); }); }

  // ------------------------------------------------------------ Sicherung
  function eintrag(id, std, art, groesse, schluessel) {
    var t = A.vorStunden(std);
    return { id: id, art: art, status: "fertig", erstellt: t, ende: t, groesse: groesse, fassung: "0.1.0", schema: 1, meldung: null, schluessel: schluessel || SCHLUESSEL };
  }
  A.saat("sicherung", function (z) {
    return { eingerichtet: !z.frisch, schluessel: z.frisch ? null : SCHLUESSEL, rhythmus: "taeglich",
      liste: z.frisch ? [] : [
        eintrag("5b0c2e7a-1d43-4f8e-9a61-0c7d2b9e4f10", 6, "geplant", 41820311),
        eintrag("9e41d3b8-6a25-4c07-b8f2-3d1e5a7c9b62", 30, "geplant", 41500020),
        eintrag("c2a7f619-0b8e-4d35-a1c4-7e9f2d6b3a85", 54, "manuell", 40980311, FRUEHER)] };
  });

  /** Nächster Termin: ein Tag nach der letzten geplanten Sicherung, frühestens jetzt (wie
   *  sicherung::naechster_termin, ohne die Stunde nach einem Fehlschlag). */
  function naechste(s) {
    if (!s.eingerichtet || s.rhythmus === "aus") return null;
    var abstand = 24 * 3600e3;
    var letzte = s.liste.filter(function (x) { return x.art === "geplant" && x.status === "fertig"; }).map(function (x) { return Date.parse(x.erstellt); });
    var t = letzte.length ? Math.max.apply(null, letzte) + abstand : 0;
    return new Date(Math.max(t, Date.now())).toISOString();
  }
  /** Der Ordner für Sicherungen dieser Website (wie betrieb::ordner_json). */
  function ordnerInfo(z) {
    var w = A.werkstattLesen(), gewaehlt = w.sicherungsordner ? w.sicherungsordner + "/" + A.offen() : null;
    return { gewaehlt: gewaehlt, erreichbar: !gewaehlt || w.sicherungsordnerErreichbar !== false, eigen: ordner() + "/sicherungen",
      imEigenen: gewaehlt ? z.sicherung.liste.filter(function (x) { return x.ort !== "gewaehlt"; }).length : 0 };
  }
  function fortschreiben(z) {
    z.sicherung.liste.forEach(function (x) { if (x.status === "laeuft" && Date.now() - x.start > 3000) { x.status = "fertig"; x.ende = A.jetzt(); x.groesse = 41900000 + Math.round(Math.random() * 400000); } });
  }
  function sicherungJson(x) {
    var k = A.klon(x); delete k.start; delete k.ort;
    if (k.status === "fertig") k.download = "/api/sicherungen/" + k.id;
    return k;
  }
  function sicherungsListe(z) {
    var s = z.sicherung; fortschreiben(z);
    return { sicherungen: s.liste.map(sicherungJson), eingerichtet: !!s.eingerichtet, schluessel: s.eingerichtet ? s.schluessel : null, naechste: naechste(s),
      ordner: ordnerInfo(z) };
  }
  /** Die letzte fertige Sicherung (für die Diagnose). */
  function letzte(z) {
    fortschreiben(z);
    var fertig = z.sicherung.liste.filter(function (x) { return x.status === "fertig"; });
    return fertig.length ? fertig[0].erstellt : null;
  }

  A.befehl("sicherung_liste", function (a, z) { return sicherungsListe(z); });
  A.befehl("sicherung_anlegen", function (a, z) {
    if (!z.sicherung.eingerichtet) throw A.fehler("nicht_eingerichtet", "Die Sicherung ist noch nicht eingerichtet: Es fehlt der Wiederherstellungsschlüssel. Er entsteht beim Einrichten von Publisher.");
    fortschreiben(z);
    if (z.sicherung.liste.some(function (x) { return x.status === "laeuft"; })) throw A.fehler("konflikt", "Es läuft bereits eine Sicherung. Bitte warte, bis sie fertig ist.");
    var o = ordnerInfo(z);
    if (!o.erreichbar) throw A.fehler("sicherungsordner", "Der Ordner für Sicherungen ist nicht erreichbar (" + o.gewaehlt + "). Schließe den Datenträger an oder wähle unter Einstellungen › Sicherung und Schlüssel einen anderen Ordner.");
    var x = { id: uuid(), art: "manuell", status: "laeuft", erstellt: A.jetzt(), ende: null, groesse: 0, fassung: z.fassung, schema: z.schema, meldung: null, schluessel: z.sicherung.schluessel, start: Date.now(), ort: o.gewaehlt ? "gewaehlt" : "eigen" };
    z.sicherung.liste.unshift(x);
    return sicherungJson(x);
  });
  /* Wie werkstatt_sicherung_speichern (src/huelle.rs): nur mit dem Dialog des Systems (w.dialog); er
   * „wählt“ w.dialogWahl.speichern, ohne Angabe bricht der Betreiber ab. Was wohin ging, merkt sich die
   * Attrappe in w.gespeichert ({id, pfad}). */
  A.werkstattBefehl("werkstatt_sicherung_speichern", function (a, w) {
    if (!w.dialog) throw A.fehler("nicht_verfuegbar", "Hier gibt es keinen Dialog des Systems. Lade die Sicherung über den Link herunter.");
    var z = A.zustand(), id = String(a.id || "").replace(/[.]age$/, "");
    fortschreiben(z);
    if (!z.sicherung.liste.some(function (s) { return s.id === id && s.status === "fertig"; })) throw A.fehler("nicht_gefunden", "Diese Sicherung gibt es nicht (mehr).");
    var ziel = (w.dialogWahl || {}).speichern || null;
    if (ziel) w.gespeichert = { id: id, pfad: ziel };
    return { gespeichert: ziel };
  });
  /** Zurücksetzen auf die fertige Sicherung `id` (werkstatt_website_zuruecksetzen, 00-kern.js): erst
   *  der jetzige Stand als Sicherung „vor_schritt“ (in den gewählten Ordner, wenn er erreichbar ist,
   *  sonst in den der Website). `falsch`: der Schlüssel passt nicht; dann ändert sich nichts. */
  A.aufSicherung = function (z, id, falsch) {
    fortschreiben(z);
    var x = z.sicherung.liste.find(function (s) { return s.id === id && s.status === "fertig"; });
    if (!x) throw A.fehler("nicht_gefunden", "Diese Sicherung gibt es nicht (mehr).");
    if (falsch) throw A.fehler("ungueltig", "Dieser Wiederherstellungsschlüssel passt nicht zu dieser Sicherung (sie ist für den Schlüssel mit Fingerabdruck " + x.schluessel + " verschlüsselt). Es wurde nichts verändert.", { feld: "schluessel" });
    var o = ordnerInfo(z), t = A.jetzt();
    var v = { id: uuid(), art: "vor_schritt", status: "fertig", erstellt: t, ende: t, groesse: 41900000, fassung: z.fassung, schema: z.schema, meldung: null, schluessel: z.sicherung.schluessel,
      ort: o.gewaehlt && o.erreichbar ? "gewaehlt" : "eigen" };
    z.sicherung.liste.unshift(v);
    z.sicherung.zurueckgesetzt = id;
    return { vorher: v.id };
  };

  // ------------------------------------------------------------ Protokoll
  /** Ersatz für eintrag_hash: ein stabiler Wert aus 64 Hexzeichen über alle Felder (kein SHA-256). */
  function hash(e) {
    var s = JSON.stringify([e.nummer, e.zeit, e.art, e.name, e.objekt, e.ergebnis, e.code, e.anfrage, e.vorherigerHash]), aus = "", x = 2166136261;
    for (var r = 0; r < 8; r++) {
      for (var i = 0; i < s.length; i++) { x ^= s.charCodeAt(i) + r; x = (x * 16777619) >>> 0; }
      aus += ("0000000" + x.toString(16)).slice(-8);
    }
    return aus;
  }
  /** Ein Eintrag am Ende der Kette (wie protokoll::eintragen). */
  function anhaengen(l, zeit, art, name, objekt, code) {
    var e = { nummer: l.length ? l[l.length - 1].nummer + 1 : 1, zeit: zeit, art: art, name: name, objekt: objekt || null, ergebnis: code ? "fehlgeschlagen" : "erfolgreich",
      code: code || null, anfrage: art === "befehl" ? uuid() : null, vorherigerHash: l.length ? l[l.length - 1].eintragHash : ANFANG };
    e.eintragHash = hash(e);
    l.push(e);
  }
  /** Ereignisse der Werkstatt in der geöffneten Website (website_anlegen, schluessel_uebernommen,
   *  website_entfernen), wie src/werkstatt.rs sie einträgt. */
  A.protokollieren = function (z, art, name, objekt) {
    if (!Array.isArray(z.protokoll)) z.protokoll = [];
    z.protokoll.sort(function (x, y) { return x.nummer - y.nummer; });
    anhaengen(z.protokoll, A.jetzt(), art, name, objekt, null);
  };
  A.saat("protokoll", function (z) {
    if (z.frisch) return [];
    var l = [], text = "1f6a0c3e-8b27-4d9a-b5e1-6c2f7a9d0e34", seite = "a83d5f12-4c6e-4b70-9e2a-d1b7c08f5e69";
    // [vor Stunden, Name, Objekt, Fehlercode, Art (ohne Angabe: befehl)]
    [[170, "website_anlegen", null, null, "werkstatt"], [169.5, "text_anlegen", text], [169.4, "text_speichern", text],
      [120, "bibliothek_umbenennen", "e5c19b7d-2f04-4a83-8d6e-93a1b0c4f725"],
      [98, "text_speichern", seite, "konflikt"], [97.9, "text_speichern", seite],
      [60, "schluessel_uebernommen", null, null, "werkstatt"], [54, "sicherung_anlegen"], [30, "website_veroeffentlichen"],
      [6, "text_loeschen", "7b2e9d40-5a18-4f6c-a3d7-0e8c1b5f2a96"], [2, "website_grunddaten_setzen"]
    ].forEach(function (x) { anhaengen(l, A.vorStunden(x[0]), x[4] || "befehl", x[1], x[2], x[3]); });
    return l;
  });

  /** {vor?, anzahl?}: neueste zuerst; `weitere`, wenn die Seite voll ist (wie der Kern). */
  A.befehl("protokoll_liste", function (a, z) {
    if (a.vor != null && Math.floor(a.vor) !== a.vor) throw A.fehler("ungueltig", "„vor“ ist eine ganze Zahl.");
    if (a.anzahl != null && Math.floor(a.anzahl) !== a.anzahl) throw A.fehler("ungueltig", "„anzahl“ ist eine ganze Zahl.");
    var anzahl = Math.max(1, Math.min(500, a.anzahl != null ? a.anzahl : 100));
    var l = z.protokoll.filter(function (e) { return a.vor == null || e.nummer < a.vor; })
      .sort(function (x, y) { return y.nummer - x.nummer; }).slice(0, anzahl);
    return { eintraege: A.klon(l), weitere: l.length === anzahl };
  });
  /** Wie protokoll::pruefen_mit_anker: lückenlose Nummern, Vorgänger und Prüfsumme je Eintrag; den
   * Anker im Schlüsselbund gibt es hier nicht, er gilt als am letzten Eintrag bestätigt. Ein Test
   * setzt z.protokollAnkerFalsch (Nummer), um eine Datenbank zu zeigen, die nicht zu ihm passt. */
  function pruefen(z) {
    var alle = z.protokoll.slice().sort(function (x, y) { return x.nummer - y.nummer; }), vorher = ANFANG, nr = null;
    if (z.protokollAnkerFalsch != null) return { eintraege: alle.length, inOrdnung: false, bruch: null, anker: { stand: "falsch", nummer: z.protokollAnkerFalsch } };
    var anker = { stand: "bestaetigt", nummer: alle.length ? alle[alle.length - 1].nummer : null };
    for (var i = 0; i < alle.length; i++) {
      var e = alle[i];
      if ((nr != null && e.nummer !== nr + 1) || e.vorherigerHash !== vorher || hash(e) !== e.eintragHash) return { eintraege: alle.length, inOrdnung: false, bruch: e.nummer, anker: anker };
      vorher = e.eintragHash; nr = e.nummer;
    }
    return { eintraege: alle.length, inOrdnung: true, bruch: null, anker: anker };
  }
  A.befehl("protokoll_pruefen", function (a, z) { return pruefen(z); });

  // ------------------------------------------------------------ Diagnose
  A.befehl("diagnose", function (a, z) {
    function p(id, titel, stufe, text) { return { id: id, titel: titel, stufe: stufe, ok: stufe === "ok", text: text }; }
    var s = z.sicherung, u = { letzte: letzte(z) }, pr = pruefen(z), o = ordnerInfo(z), sicherung;
    if (!s.eingerichtet) sicherung = p("sicherung", "Sicherung", "fehler", "Nicht eingerichtet: Es entstehen keine Sicherungen.");
    else {
      var frisch = u.letzte && Date.now() - Date.parse(u.letzte) < 8 * 24 * 3600e3;
      var st = frisch ? ["ok", "Letzte Sicherung " + u.letzte + "."] : s.rhythmus === "aus" ? ["warnung", "Geplante Sicherungen sind ausgeschaltet."]
        : u.letzte ? ["warnung", "Die letzte Sicherung ist älter als eine Woche (" + u.letzte + ")."] : ["warnung", "Es gibt noch keine Sicherung."];
      sicherung = p("sicherung", "Sicherung", st[0], st[1] + " Verschlüsselt für den Schlüssel mit Fingerabdruck " + s.schluessel + "; er muss zu deinem Wiederherstellungsschlüssel passen. Eine Kopie auf einem anderen Datenträger schützt, falls dieser Rechner ausfällt.");
    }
    var l = [
      p("datenbank", "Datenbank", "ok", "In Ordnung."),
      p("schema", "Datenbankschema", "ok", "Stand " + z.schema + "."),
      p("ordner", "Ordner der Website", "ok", "Beschreibbar."),
      // Wie der Prüfserver: Schlüsselbund nur im Arbeitsspeicher.
      p("schluesselbund", "Schlüsselbund", "ok", "Nur im Arbeitsspeicher (Prüfbetrieb): Einträge gehen beim Beenden verloren."),
      !o.gewaehlt ? p("sicherungsordner", "Ordner für Sicherungen", "warnung", "Kein Ordner gewählt: Die Sicherungen liegen auf demselben Datenträger wie die Website und gehen mit ihm verloren. Wähle unter Einstellungen › Sicherung und Schlüssel einen Ordner auf einem anderen Datenträger.")
        : !o.erreichbar ? p("sicherungsordner", "Ordner für Sicherungen", "fehler", "Nicht erreichbar (" + o.gewaehlt + "): Es entstehen keine geplanten Sicherungen. Schließe den Datenträger an oder wähle einen anderen Ordner.")
        : p("sicherungsordner", "Ordner für Sicherungen", "ok", o.gewaehlt + "."),
      sicherung,
      pr.inOrdnung ? p("protokoll", "Protokoll", "ok", "Die Kette der " + pr.eintraege + " Einträge ist lückenlos und passt zum Stand, den Publisher im Schlüsselbund festhält (Eintrag " + pr.anker.nummer + ").")
        : pr.bruch == null ? p("protokoll", "Protokoll", "fehler", "Das Protokoll passt nicht zum Stand im Schlüsselbund (Eintrag " + pr.anker.nummer + "): Einträge wurden außerhalb von Publisher entfernt oder neu geschrieben, oder die Datenbank wurde durch eine ältere ersetzt.")
        : p("protokoll", "Protokoll", "fehler", "Die Kette bricht bei Eintrag " + pr.bruch + ": Das Protokoll wurde außerhalb von Publisher geändert.")
    ];
    var gesamt = l.some(function (x) { return x.stufe === "fehler"; }) ? "fehler" : l.some(function (x) { return x.stufe === "warnung"; }) ? "warnung" : "ok";
    return { zeit: A.jetzt(), fassung: z.fassung, gesamt: gesamt, pruefungen: l };
  });
})();
