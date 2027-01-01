/* Attrappe: Updates der Werkstatt (src/updates.rs, docs/UPDATES.md) in den Formen des Kerns, beschrieben
 * im Kopf von oberflaeche/backend/app/seiten/einstellungen_updates.js. Es gibt kein Netz und keine
 * Signatur; eine erfundene Quelle antwortet sofort.
 *
 * Die Einstellung liegt wie in werkstatt.json im Stand der Werkstatt (stand.updates: {adresse, benutzer,
 * passwort: ob eines gespeichert ist}). Das Passwort selbst liegt wie im Schlüsselbund getrennt davon
 * (localStorage „publisher.attrappe.schluesselbund“) und steht in keiner Antwort. Letzte Prüfung, das
 * gefundene Update und das geladene Paket liegen in stand.updatesErgebnis (wie updates.json).
 *
 * Ohne Adresse antwortet dieselbe Quelle als GitHub (QUELLE_WERK); w.updatesGithubLeer = true: Dort ist noch
 * nichts veröffentlicht. Eine eigene Quelle antwortet unter jeder https-Adresse; enthält die Adresse „fehlt“, liegt dort nichts (404).
 * Was sie anbietet, legt ein Ablauftest mit A.werkstattAendern(function (w) { w.updatesQuelle = {…}; })
 * fest; fehlende Angaben nimmt die Attrappe aus QUELLE:
 *   fassung, datum, neuerungen {de, en?, fr?, es?}
 *   dateien    {system: Größe}; fehlt das eigene System, hat das Update kein Paket dafür
 *   signatur   "gut" oder "falsch" (die Prüfung lehnt ab wie der Kern, Grund „signatur“)
 *   verlangt   {benutzer, passwort} oder null: Ohne passende Anmeldung lehnt die Quelle ab
 *   laden      "gut" oder "pruefsumme" (die geladene Datei passt nicht und ist gelöscht)
 * Außerdem: w.updatesSystem (Vorgabe windows-x86_64; unter macOS installiert der Betreiber selbst),
 * w.updatesVonHand = true (ein Linux, auf dem Publisher nicht selbst installieren kann),
 * w.updatesScheitert = "abgebrochen" (kein Passwort) oder "installation" (die Paketverwaltung bricht ab),
 * w.updatesOhneFenster = true (wie der Prüfserver ohne Programmfenster),
 * w.updatesVeraendert = true (das Paket hat sich seit dem Laden verändert), w.updatesWurzel (ein
 * anderer Ordner der Werkstatt, etwa mit Zeichen, die eine Shell auswertet). Installiert
 * Publisher, steht seine Fassung in w.updatesGestartet. */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  var LS_SCHLUESSELBUND = "publisher.attrappe.schluesselbund";
  var ENDUNG = { "windows-x86_64": ".exe", "macos-aarch64": ".dmg", "macos-x86_64": ".dmg", "linux-x86_64-deb": ".deb", "linux-x86_64-rpm": ".rpm" };
  var QUELLE = {
    fassung: "0.2.0", datum: "2026-12-01",
    neuerungen: {
      de: "Updates kommen jetzt mit Signatur: Publisher übernimmt nur, was SlowAutomatics signiert hat.\nDie Seite Einstellungen › Updates zeigt Fassung, Neuerungen und Größe.",
      en: "Updates now come signed: Publisher only accepts what SlowAutomatics has signed.\nThe Settings › Updates page shows version, what’s new and size.",
      fr: "Les mises à jour sont maintenant signées : Publisher n’accepte que ce que SlowAutomatics a signé.\nLa page Paramètres › Mises à jour montre la version, les nouveautés et la taille.",
      es: "Las actualizaciones llegan ahora firmadas: Publisher solo acepta lo que SlowAutomatics ha firmado.\nLa página Ajustes › Actualizaciones muestra la versión, las novedades y el tamaño."
    },
    dateien: { "windows-x86_64": 48211968, "macos-aarch64": 51380224, "macos-x86_64": 52428800, "linux-x86_64-deb": 39845888, "linux-x86_64-rpm": 40108032 },
    signatur: "gut", verlangt: null, laden: "gut"
  };
  var QUELLE_WERK = "https://github.com/FlorianBottermann-Noga/Publisher/releases/latest/download";
  var NICHT_INSTALLIEREN = "Publisher hat nichts davon übernommen; installiere nichts aus dieser Quelle.";

  function feld(text, f) { return A.fehler("ungueltig", text, { feld: f }); }
  function konflikt(code, text) { return A.fehler(code, text, null, 409); }
  function steuerzeichen(s) { return /[\u0000-\u001f\u007f-\u009f]/.test(s); }
  function schluesselbund() { try { return localStorage.getItem(LS_SCHLUESSELBUND); } catch (e) { return null; } }
  function schluesselbundSetzen(p) { try { if (p == null) localStorage.removeItem(LS_SCHLUESSELBUND); else localStorage.setItem(LS_SCHLUESSELBUND, p); } catch (e) {} }

  /** SemVer 2.0.0 wie updates::Fassung: -1, 0 oder 1; null, wenn eine der beiden keine Fassung ist. */
  function teile(f) {
    var m = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/.exec(f || "");
    return m ? { n: [+m[1], +m[2], +m[3]], vor: m[4] ? m[4].split(".") : [] } : null;
  }
  function vergleich(a, b) {
    a = teile(a); b = teile(b);
    if (!a || !b) return null;
    for (var i = 0; i < 3; i++) if (a.n[i] !== b.n[i]) return a.n[i] < b.n[i] ? -1 : 1;
    if (!a.vor.length || !b.vor.length) return a.vor.length === b.vor.length ? 0 : a.vor.length ? -1 : 1;
    for (var j = 0; j < Math.min(a.vor.length, b.vor.length); j++) {
      var x = a.vor[j], y = b.vor[j], xz = /^\d+$/.test(x), yz = /^\d+$/.test(y);
      if (x === y) continue;
      if (xz && yz) return +x < +y ? -1 : 1;
      if (xz !== yz) return xz ? -1 : 1;
      return x < y ? -1 : 1;
    }
    return a.vor.length === b.vor.length ? 0 : a.vor.length < b.vor.length ? -1 : 1;
  }

  function einstellung(w) { var e = w.updates || {}; return { adresse: e.adresse || null, benutzer: e.benutzer || null, passwort: !!e.passwort, vonHand: !!e.nurVonHand }; }
  function adresse(e) { return e.adresse || QUELLE_WERK; }
  function ergebnis(w) { return w.updatesErgebnis || (w.updatesErgebnis = { letzte: null, angebot: null, paket: null }); }
  function system(w) { return w.updatesSystem || "windows-x86_64"; }
  function quelle(w) { return Object.assign({}, QUELLE, w.updatesQuelle || {}); }
  function dateiname(f, sys) { return "publisher-" + f + "-" + sys + (ENDUNG[sys] || ""); }
  function ort(w, datei) { return (w.updatesWurzel || A.wurzel) + "/updates/" + datei; }

  /** Wie Updates::stand_json: nie mit dem Passwort. */
  function stand(w) {
    var e = einstellung(w), r = ergebnis(w), sys = system(w), u = null;
    if (r.angebot && r.angebot.adresse === adresse(e)) {
      var m = r.angebot.manifest, g = m.dateien && m.dateien[sys];
      u = { fassung: m.fassung, datum: m.datum, neuerungen: m.neuerungen, datei: g ? dateiname(m.fassung, sys) : null, groesse: g || null };
    }
    var p = r.paket ? { fassung: r.paket.fassung, datei: r.paket.datei, groesse: r.paket.groesse, zeit: r.paket.zeit, ort: ort(w, r.paket.datei) } : null;
    return { fassung: A.fassung, system: sys, adresse: e.adresse, benutzer: e.benutzer, passwort: e.passwort, vonSelbst: !e.vonHand, laeuft: null,
      letzte: r.letzte, update: u, paket: p, installieren: selbst(w) ? "starten" : "von_hand" };
  }
  /** Wie updates::installiert_selbst. */
  function selbst(w) { return !/^macos-/.test(system(w)) && !w.updatesVonHand; }

  /** Wie updates::eingabe_pruefen und Werkstatt::updates_einstellen. */
  function einstellen(a, w) {
    var bekannt = ["adresse", "benutzer", "passwort", "passwortEntfernen"];
    var form = typeof a.adresse === "string" && Object.keys(a).every(function (k) { return bekannt.indexOf(k) >= 0; })
      && (a.benutzer == null || typeof a.benutzer === "string") && (a.passwort == null || typeof a.passwort === "string")
      && (a.passwortEntfernen == null || typeof a.passwortEntfernen === "boolean");
    if (!form) throw A.fehler("ungueltig", "Die Angaben zu den Updates haben nicht die erwartete Form ({adresse, benutzer?, passwort?, passwortEntfernen?}).");
    var alt = einstellung(w), adresse = a.adresse.trim() || null;
    if (adresse) {
      if (adresse.length > 2000) throw feld("Die Adresse ist zu lang.", "adresse");
      if (!/^https:\/\//i.test(adresse)) throw feld("Die Adresse muss mit https:// beginnen.", "adresse");
      var u;
      try { u = new URL(adresse); } catch (e) { throw feld("Das ist keine gültige Adresse (etwa https://beispiel.example.org/updates).", "adresse"); }
      if (u.username || u.password) throw feld("Benutzer und Passwort gehören nicht in die Adresse. Trag sie in die Felder darunter ein; das Passwort kommt in den Schlüsselbund.", "adresse");
      if (!u.hostname) throw feld("Der Adresse fehlt der Rechner (etwa beispiel.example.org).", "adresse");
      if (/[?#]/.test(adresse)) throw feld("Die Adresse darf kein „?“ und kein „#“ enthalten.", "adresse");
      adresse = u.href.replace(/\/+$/, "");
    }
    var benutzer = (a.benutzer || "").trim() || null;
    if (benutzer && (benutzer.length > 256 || steuerzeichen(benutzer))) throw feld("Der Benutzer ist zu lang oder enthält Steuerzeichen.", "benutzer");
    if (benutzer && benutzer.indexOf(":") >= 0) throw feld("Der Benutzer darf keinen Doppelpunkt enthalten.", "benutzer");
    var pw = a.passwort || null, entfernen = !!a.passwortEntfernen;
    if (pw && entfernen) throw feld("Ein neues Passwort und „Passwort entfernen“ zugleich gehen nicht.", "passwort");
    if (pw && (pw.length > 1024 || steuerzeichen(pw))) throw feld("Das Passwort ist zu lang oder enthält Steuerzeichen.", "passwort");
    var mit = pw ? true : entfernen ? false : alt.passwort;
    if (mit && !benutzer) throw feld("Zu einem Passwort gehört ein Benutzer. Trag ihn ein oder entferne das Passwort.", "benutzer");
    if (!adresse && benutzer) throw feld("Benutzer und Passwort gelten nur für eine eigene Quelle. Trag ihre Adresse ein.", "adresse");
    if (pw) schluesselbundSetzen(pw); else if (entfernen) schluesselbundSetzen(null);
    w.updates = { adresse: adresse, benutzer: benutzer, passwort: mit };
    if (alt.vonHand) w.updates.nurVonHand = true; else if (!adresse && !mit) delete w.updates;
    if (pw || adresse !== alt.adresse || benutzer !== alt.benutzer) { var r = ergebnis(w); r.letzte = null; r.angebot = null; }
    return stand(w);
  }

  /** Was die Quelle ablehnt, in den Gründen und Texten des Kerns; null, wenn sie ein gültiges Manifest liefert. */
  function ablehnung(e, q, w) {
    if (!e.adresse && w.updatesGithubLeer) return { grund: "nicht_gefunden", text: "Bei GitHub liegt gerade keine veröffentlichte Fassung von Publisher (werkstatt.json.sig fehlt). Publisher versucht es beim nächsten Mal wieder." };
    if (/fehlt/.test(e.adresse)) return { grund: "nicht_gefunden", text: "Unter dieser Adresse liegt kein Update (werkstatt.json.sig fehlt). Prüfe die Adresse." };
    if (e.passwort && schluesselbund() == null) return { grund: "passwort_fehlt", text: "Das Passwort für die Quelle der Updates fehlt im Schlüsselbund. Trag es neu ein." };
    var v = q.verlangt;
    if (v && !e.benutzer) return { grund: "anmeldung", text: "Die Quelle verlangt eine Anmeldung. Trag Benutzer und Passwort ein." };
    if (v && (e.benutzer !== v.benutzer || (e.passwort ? schluesselbund() : null) !== v.passwort)) return { grund: "anmeldung", text: "Die Quelle lehnt die Anmeldung ab. Prüfe Benutzer und Passwort." };
    if (q.signatur !== "gut") return { grund: "signatur", text: "Das Update ist nicht von SlowAutomatics signiert: nicht installieren! Vielleicht hat jemand die Dateien an der Quelle verändert. " + NICHT_INSTALLIEREN };
    if (!teile(q.fassung)) return { grund: "manifest", text: "Das Manifest ist zwar signiert, aber fehlerhaft: „fassung“ ist keine Fassung nach SemVer. " + NICHT_INSTALLIEREN };
    return null;
  }

  var BEFEHLE = {
    updates_stand: function (a, w) { return stand(w); },
    updates_einstellungen_setzen: function (a, w) { return einstellen(a, w); },
    updates_von_selbst_setzen: function (a, w) {
      if (typeof a.an !== "boolean") throw A.fehler("ungueltig", "Es fehlt, ob Publisher von selbst nach Updates suchen soll ({an: true oder false}).");
      w.updates = Object.assign({ adresse: null, benutzer: null, passwort: false }, w.updates, { nurVonHand: true });
      if (a.an) { delete w.updates.nurVonHand; if (!w.updates.adresse && !w.updates.passwort) delete w.updates; }
      return stand(w);
    },
    updates_pruefen: function (a, w) {
      var e = einstellung(w), r = ergebnis(w), q = quelle(w), zeit = A.jetzt(), f = q.fassung, nein;
      r.angebot = null;
      if ((nein = ablehnung(e, q, w))) r.letzte = { zeit: zeit, ergebnis: "fehler", grund: nein.grund, text: nein.text, fassung: null };
      else if (vergleich(f, A.fassung) > 0) {
        var ohne = !(q.dateien && q.dateien[system(w)]);
        r.letzte = { zeit: zeit, ergebnis: "update", grund: null, fassung: f,
          text: ohne ? "Publisher " + f + " ist da, aber ohne Paket für dieses System. Installiere es von Hand, sobald es eines gibt." : "Publisher " + f + " ist da." };
        r.angebot = { adresse: adresse(e), manifest: { fassung: f, datum: q.datum, neuerungen: q.neuerungen, dateien: q.dateien } };
      } else {
        r.letzte = { zeit: zeit, ergebnis: "aktuell", grund: null, fassung: f,
          text: vergleich(f, A.fassung) < 0 ? "Publisher ist aktuell (" + A.fassung + "). Die Quelle nennt die ältere Fassung " + f + "; zurück geht es nie." : "Publisher ist aktuell (" + A.fassung + ")." };
      }
      return stand(w);
    },
    updates_laden: function (a, w) {
      var e = einstellung(w), r = ergebnis(w), sys = system(w);
      var m = r.angebot && r.angebot.adresse === adresse(e) ? r.angebot.manifest : null;
      if (!m) throw konflikt("kein_update", "Es gibt kein geprüftes Update zum Laden. Prüfe zuerst, ob es eines gibt.");
      var g = m.dateien && m.dateien[sys];
      if (!g) throw konflikt("kein_paket", "Dieses Update hat kein Paket für dieses System.");
      if (quelle(w).laden === "pruefsumme") throw A.fehler("pruefsumme", "Die geladene Datei passt nicht zur Prüfsumme im signierten Manifest. Publisher hat sie gelöscht: nicht installieren. Versuche es später noch einmal.", null, 424);
      r.paket = { fassung: m.fassung, datei: dateiname(m.fassung, sys), groesse: g, zeit: A.jetzt() };
      w.updatesVeraendert = false;
      return stand(w);
    },
    updates_installieren: function (a, w) {
      var r = ergebnis(w), p = r.paket;
      if (!p) throw konflikt("kein_paket", "Es liegt kein geprüftes Paket bereit. Lade das Update zuerst.");
      if (w.updatesVeraendert) {
        r.paket = null; w.updatesVeraendert = false;
        throw konflikt("pruefsumme", "Das geladene Paket fehlt oder hat sich seit dem Laden verändert. Publisher hat es gelöscht und installiert nichts. Lade das Update noch einmal.");
      }
      if (!selbst(w)) throw konflikt("von_hand", "Unter diesem System installierst du das geprüfte Paket selbst, wie beim ersten Mal. Es liegt hier: " + ort(w, p.datei));
      if (w.updatesOhneFenster) throw konflikt("ohne_fenster", "Installieren geht nur im Programmfenster von Publisher.");
      if (w.updatesScheitert === "abgebrochen") throw konflikt("abgebrochen", "Ohne das Passwort bleibt alles, wie es ist. Ein Klick auf das Update versucht es noch einmal.");
      if (w.updatesScheitert === "installation") throw konflikt("installation", "Das Update ist nicht installiert. Die Paketverwaltung von Linux hat abgebrochen. Unter Einstellungen › Updates steht der Befehl für das Terminal.");
      w.updatesGestartet = p.fassung;
      return { gestartet: true, fassung: p.fassung };
    }
  };
  Object.keys(BEFEHLE).forEach(function (name) { A.werkstattBefehl(name, BEFEHLE[name]); });
})();
