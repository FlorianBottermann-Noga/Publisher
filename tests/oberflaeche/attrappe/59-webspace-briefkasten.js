/* Attrappe: Website › Webspace und Briefkasten, in den Formen des Kerns (src/schaufenster/webspace.rs,
 * hochladen.rs, pruefung.rs, abgleich.rs, briefkasten.rs, briefe.rs, abholen.rs, probe.rs;
 * docs/BEFEHLE.md › Webspace und Briefkasten). Alle Namen, Rechner und Adressen sind erfunden (example.org).
 *
 * Die Beispielwebsite ist eingerichtet: sftp.example.org, angemeldet mit SSH-Schlüssel, Web-Ordner
 * /home/alex/public_html, Adresse über HTTPS geprüft, Briefkasten oben und angenommen, drei Briefe
 * (zwei ungelesen), ein weiterer liegt noch im Eingang und kommt mit „Jetzt abholen“. Eine neue
 * Website beginnt ohne Webspace.
 *
 * Der Webspace ist ein kleiner Ordnerbaum (BAUM): public_html ist leer (bis auf .well-known),
 * alte-seite ist belegt (webordner_belegt). Ein Hochladen dauert etwa zwei Sekunden: Bis dahin nennt
 * webspace_lesen den `fortschritt`, danach `letzteUebertragung`. Nach jedem Hochladen folgt sofort ein
 * Abgleich (`letzterAbgleich`); ein Abgleich auf Knopfdruck dauert knapp eine Sekunde (Schritt
 * `abgleich`). Die Quarantäne hält einen Ordner der Einrichtung und eine fremde Datei des Hosters.
 * Notfallsicherung (src/schaufenster/notfall.rs): Die letzte liegt seit dem letzten Hochladen oben
 * (50,3 MB); „Jetzt sichern“ dauert gut eine Sekunde (Schritt `notfall`). Nach einem Hochladen folgt
 * eine, wenn die letzte älter als 24 Stunden ist.
 * Für Ablauftests (A.testAendern):
 *   z.webspace = null                         ein Webspace wie bei einer neuen Website (ohne Einrichtung)
 *   z.webspace.testAnders = true             der Server zeigt einen anderen Host-Schlüssel (424)
 *   z.webspace.testCloudflare = {…}          was Cloudflare kennt: {token, projekte: {name: {belegt, git, domains}}};
 *                                            ohne Angabe gilt jedes Token und jedes Projekt ist da und leer
 *   z.webspace.testPasswort = "…"            das Passwort, das der Server annimmt (sonst jedes)
 *   z.webspace.testOhneSchluessel = true     der Server nimmt keine Schlüssel an: Das Passwort bleibt gemerkt
 *   z.webspace.testFinden = "keiner"         die Probedatei erscheint in keinem Ordner (webOrdner null)
 *   z.webspace.testFinden = "alte-seite"     die Probedatei erscheint im belegten Ordner alte-seite
 *   z.webspace.testHochladenFehler = "webspace_rechte"   der nächste Lauf scheitert so
 *   z.webspace.testAbgleich = "fremd"        der nächste Abgleich findet Fremdes (ein Name mit HTML),
 *                                            eine fehlende und eine veränderte Datei; bleibt, bis repariert
 *   z.webspace.testAbgleich = "anders"       der Webserver liefert die Startseite anders aus (bleibt)
 *   z.webspace.testNotfall = "sperre"         publisher/ liegt im Web-Ordner, die Sperre ist nicht
 *                                            bestätigt: keine Notfallsicherung (gelb, warum)
 *   z.webspace.testNotfall = "fehler"         die nächste Notfallsicherung scheitert
 *   z.briefkasten.testProbe = "gescheitert" | "offen"  der Ausgang der nächsten Probe
 *   z.briefkasten.eingang.push({…, kaputt: true})       ein Brief, der in die Quarantäne wandert
 * A.kontaktStatus(z) liefert den Zustand für website_kontaktformular_lesen (56-angaben.js). */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  var HOST = { art: "ssh-ed25519", fingerabdruck: "SHA256:k3XbS0mGq1n7Vw9cTzQ2pLr8eYhJ4uAfD6sNoE5iKxw" };
  var ANDERS = { art: "ssh-ed25519", fingerabdruck: "SHA256:Q9pW2eR7tY4uI1oP6aS3dF8gH5jK0lZxC2vB7nM4qLs" };
  var LAUF_MS = 2200;
  // Der Webspace als Ordnerbaum: Pfad → Einträge (eingerichtet: der Web-Ordner der Beispielwebsite).
  // Ein Ordnername ist fremder Text: einer mit Anführungszeichen, Klammer und Markup (FIES; ohne
  // "/", das kein Name auf dem Webspace enthalten kann).
  var FIES = "Alt \"2019\"] <b>fett";
  var BAUM = {
    "/home/alex": [{ name: ".profile", art: "datei", groesse: 807 }, { name: "alte-seite", art: "ordner", groesse: 0 }, { name: "logs", art: "ordner", groesse: 0 }, { name: "public_html", art: "ordner", groesse: 0 },
      { name: FIES, art: "ordner", groesse: 0 }],
    "/home/alex/public_html": [{ name: ".well-known", art: "ordner", groesse: 0 }],
    "/home/alex/public_html/.well-known": [],
    "/home/alex/alte-seite": [{ name: "index.php", art: "datei", groesse: 4120 }, { name: "wp-config.php", art: "datei", groesse: 3011 }, { name: "wp-content", art: "ordner", groesse: 0 }, { name: "wp-login.php", art: "datei", groesse: 1890 }],
    "/home/alex/alte-seite/wp-content": [],
    "/home/alex/logs": [{ name: "access.log", art: "datei", groesse: 182311 }]
  };
  BAUM["/home/alex/" + FIES] = [];
  var START = "/home/alex";

  function uuid() { return "xxxxxxxx-xxxx-4xxx-8xxx-xxxxxxxxxxxx".replace(/x/g, function () { return (Math.random() * 16 | 0).toString(16); }); }
  function datei(iso) { return iso.replace(/[:.]/g, "-") + "-" + Math.random().toString(16).slice(2, 10) + ".brief"; }
  function sshSchluessel() {
    var z = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", s = "";
    for (var i = 0; i < 43; i++) s += z[Math.random() * 64 | 0];
    return "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI" + s + " publisher";
  }

  // ------------------------------------------------------------ Saat
  function leer() {
    return { host: null, port: null, benutzer: null, hostSchluessel: null, gezeigt: null, anmeldung: null, angemeldet: null, sshSchluessel: null,
      passwortGemerkt: false, webOrdner: null, publisherOrdner: null, publisherLage: null, adresse: null, adresseGeprueft: null, https: null,
      briefkastenBereit: null, dateien: 0, lauf: null, uebertragungen: 0, letzteUebertragung: null, letztePruefung: null, verschoben: [],
      letzterAbgleich: null, abgleiche: 0, abgleichLauf: null, reparieren: true, quarantaene: [], notfaelle: [], notfallLauf: null, notfallOriginale: true, cloudflare: null };
  }
  /** Die Zeit im Namen eines Ordners der Quarantäne, wie der Kern sie schreibt (20261205T101112Z). */
  function stempel(ms) { return new Date(ms).toISOString().replace(/[-:]/g, "").replace(/\.\d+Z$/, "Z"); }
  function brief(std, name, email, betreff, nachricht, gelesen, seite) {
    var t = A.vorStunden(std);
    return { id: uuid(), datei: datei(t), empfangen: t, abgeholt: A.vorStunden(Math.max(0, std - 0.5)), seite: seite || "/kontakt", sprache: (seite || "").indexOf("/en/") === 0 ? "en" : "de", baustein: "b-kontakt",
      name: name, email: email, betreff: betreff, nachricht: nachricht, einwilligung: null, gelesen: gelesen ? A.vorStunden(Math.max(0, std - 1)) : null };
  }
  A.saat("webspace", function (z) {
    if (z.frisch) return leer();
    var w = leer();
    Object.assign(w, { host: "sftp.example.org", port: 22, benutzer: "alex", hostSchluessel: HOST, anmeldung: "schluessel", angemeldet: A.vorStunden(30),
      sshSchluessel: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIBeispielSchluesselNurFuerDieAttrappe0000000 publisher", webOrdner: "/home/alex/public_html",
      publisherOrdner: "/home/alex/publisher", publisherLage: "daneben", adresse: "beispiel.example.org", adresseGeprueft: A.vorStunden(30), https: true,
      briefkastenBereit: A.vorStunden(29), dateien: 48, uebertragungen: 7,
      letzteUebertragung: { uebertragung: 7, begonnen: A.vorStunden(5), beendet: A.vorStunden(4.99), ordner: "/home/alex/public_html", hochgeladen: 6, unveraendert: 42, geloescht: 1, fremd: 0, fehler: null } });
    w.letztePruefung = pruefungBauen(w);
    w.letztePruefung.zeit = A.vorStunden(4.9);
    w.abgleiche = 11;
    w.letzterAbgleich = abgleichBauen(w, "hochladen", true, Date.now() - 4.98 * 3600e3);
    w.notfaelle = [notfallLauf("automatisch", "fertig", Date.now() - 4.97 * 3600e3, 1)];
    var einrichtung = Date.now() - 30 * 3600e3;
    w.quarantaene = [
      { name: "einrichtung-" + stempel(einrichtung), anlass: "einrichtung", zeit: new Date(einrichtung - einrichtung % 1000).toISOString().replace(/\.\d+Z$/, "Z"), art: "ordner", dateien: 4, bytes: 18640,
        namen: ["alt/logo.png", "danke.html", "index.html", "kontakt.php"], loeschbar: true, fehler: null },
      { name: "notizen-vom-hoster.txt", anlass: "unbekannt", zeit: null, art: "datei", dateien: 1, bytes: 812, namen: [], loeschbar: false, fehler: null }];
    return w;
  });
  A.saat("briefkasten", function (z) {
    if (z.frisch) return { imBau: false, hochgeladen: false, probe: null, abgeholt: null, schluessel: null, alteSchluessel: 0, sperre: null, tagesdeckel: null, briefe: [], eingang: [] };
    return {
      imBau: true, hochgeladen: true,
      probe: { zeit: A.vorStunden(29), sha256: "5d1c0e7a9b3f42618e0d7c5b4a39281706f5e4d3c2b1a0918273645546372819", ausgang: "bestanden", grund: "angenommen",
        text: "Der Briefkasten nimmt Briefe an; die Probe kam verschlüsselt in Publisher an.", absenderOeffentlich: true, zwischenserver: false },
      abgeholt: { zeit: A.vorStunden(1), neu: 1, quarantaene: [], quarantaeneVoll: 0, uebrig: 0, zurueckgestellt: 0, tagesdeckel: null, schluesselEntfernt: 0 },
      schluessel: { nummer: 1, erstellt: A.vorStunden(30), hochgeladen: A.vorStunden(29) }, alteSchluessel: 0, sperre: null, tagesdeckel: null,
      briefe: [
        brief(52, "Robin Beispiel", "robin@example.org", "Frage zum Seminar im Januar", "Hallo Alex,\n\ngibt es für das Seminar im Januar noch freie Plätze? Wir wären zu zweit.\n\nViele Grüße\nRobin", true),
        brief(20, "Kim Beispiel", "kim@example.org", "Anfrage Vortrag Stadtklima", "Guten Tag,\n\nwir würden Sie gern zu einem Vortrag über Stadtklima einladen, am liebsten im März.\nMehr zur Reihe: https://veranstaltungen.example.org/reihe\n\nHerzliche Grüße\nKim Beispiel", false),
        brief(2, "", "anfrage@example.org", "", "Kurze Frage: Ist <b>dieser Text</b> fett? Und was macht <script>alert(1)</script> hier?\n\nZeile zwei.", false, "/en/contact")],
      eingang: [{ name: "Charlie Probst", email: "charlie@example.org", betreff: "Danke für den Artikel", nachricht: "Liebe:r Alex,\n\nder Artikel über Stadtbäume hat mir sehr geholfen. Danke!\n\nCharlie" }]
    };
  });
  // Fehlende Felder (etwa nach A.testAendern(z => { z.webspace = { testPasswort: "…" }; })) kommen aus leer().
  function ws(z) { var w = z.webspace || (z.webspace = {}), l = leer(); Object.keys(l).forEach(function (k) { if (w[k] === undefined) w[k] = l[k]; }); return w; }
  function bk(z) { if (!z.briefkasten) z.briefkasten = { imBau: false, hochgeladen: false, probe: null, abgeholt: null, schluessel: null, alteSchluessel: 0, sperre: null, tagesdeckel: null, briefe: [], eingang: [] }; return z.briefkasten; }
  function eingerichtet(w) { return !!(w.webOrdner && w.hostSchluessel && w.anmeldung); }
  function hatZiel(w) { return eingerichtet(w) || !!w.cloudflare; }
  function mitFormular(z) {
    return A.seiten(z).some(function (s) { return s.bloecke.some(function (b) { return b.art === "kontaktformular"; }); });
  }
  /** Wie webspace::ohne_https: Eingerichtet, aber HTTPS für die Adresse nicht geprüft, lädt der Kern
   *  nicht hoch und sagt warum; sonst null. */
  A.ohneHttps = function (z) {
    var w = ws(z), adresse = (z.website || {}).adresse || "";
    if (!eingerichtet(w) || (w.https && w.adresseGeprueft && w.adresse === adresse)) return null;
    if (!adresse) return "Publisher überträgt nur über HTTPS. Trage unter Website › Angaben die Adresse der Website ein und prüfe sie unter Website › Webspace.";
    if (w.adresse !== adresse) return "Publisher überträgt nur über HTTPS. Prüfe die Adresse " + adresse + " unter Website › Webspace.";
    return adresse + " antwortet nicht über HTTPS mit gültigem Zertifikat, und Publisher überträgt nur über HTTPS. Richte beim Hoster ein Zertifikat ein (oft „SSL“ oder „Let’s Encrypt“) und prüfe die Adresse dann unter Website › Webspace noch einmal.";
  };
  A.kontaktStatus = function (z) {
    var w = ws(z), b = bk(z), da = eingerichtet(w);
    return { webspace: da, bereit: da && !!b.hochgeladen, annahme: da && !!b.hochgeladen && !!w.briefkastenBereit };
  };

  // ------------------------------------------------------------ Hochladen (zeitgesteuert)
  /** Schließt einen Lauf ab, dessen Zeit um ist, und beginnt einen gewünschten nächsten. */
  function laufStand(z) {
    var w = ws(z), l = w.lauf;
    if (!l) return null;
    var vergangen = Date.now() - l.ab;
    if (vergangen < LAUF_MS) {
      var anteil = vergangen / LAUF_MS, erledigt = Math.min(l.dateien, Math.round(l.dateien * anteil));
      var schritt = anteil < 0.1 ? "verbinden" : anteil < 0.2 ? "vergleichen" : anteil < 0.75 ? "hochladen" : anteil < 0.85 ? "loeschen" : anteil < 0.95 ? "briefkasten" : "abschliessen";
      return { ordner: w.webOrdner, schritt: schritt, dateien: l.dateien, erledigt: schritt === "verbinden" || schritt === "vergleichen" ? 0 : erledigt, bytes: Math.round(l.bytes * anteil), bytesGesamt: l.bytes };
    }
    w.lauf = null;
    w.uebertragungen = (w.uebertragungen || 0) + 1;
    var fehler = w.testHochladenFehler || null;
    delete w.testHochladenFehler;
    w.letzteUebertragung = { uebertragung: w.uebertragungen, begonnen: new Date(l.ab).toISOString(), beendet: new Date(l.ab + LAUF_MS).toISOString(), ordner: w.webOrdner,
      hochgeladen: fehler ? 0 : l.dateien, unveraendert: fehler ? 0 : Math.max(0, w.dateien - l.dateien), geloescht: 0, fremd: 0, fehler: fehler };
    if (w.cloudflare) {
      if (!fehler) { w.cloudflare.online = w.letzteUebertragung.beendet; w.cloudflare.domains = cfProjekt(w, w.cloudflare.projekt).domains || []; }
    } else if (!fehler) {
      var b = bk(z);
      w.dateien = Math.max(w.dateien, l.dateien + 12);
      b.hochgeladen = b.imBau;
      if (b.schluessel && !b.schluessel.hochgeladen && b.imBau) b.schluessel.hochgeladen = A.jetzt();
      // Nach dem Hochladen gleicht der Kern ab (abgleich::nach_hochladen).
      w.abgleiche = (w.abgleiche || 0) + 1;
      w.letzterAbgleich = abgleichBauen(w, "hochladen", w.reparieren !== false, l.ab + LAUF_MS);
      notfallNachHochladen(z, l.ab + LAUF_MS);
    }
    if (l.nochmal) laufStarten(z);
    return w.lauf ? laufStand(z) : null;
  }
  function laufStarten(z) {
    var w = ws(z);
    if (w.lauf) { w.lauf.nochmal = true; return false; }
    w.lauf = { ab: Date.now(), dateien: 9, bytes: 1834220, nochmal: false };
    return true;
  }
  /* Wie werkstatt_website_ansehen (src/werkstatt.rs): nur im Programmfenster (ws.dialog) und über HTTPS
   * online; was „der Browser“ öffnete, merkt sich die Attrappe in ws.imBrowser. */
  A.werkstattBefehl("werkstatt_website_ansehen", function (a, s) {
    var w = ws(A.zustand());
    if (w.cloudflare && s.dialog) {
      if (!w.cloudflare.online) throw A.fehler("nicht_online", "Die Website ist noch nicht online: Veröffentliche sie zuerst.", null, 409);
      s.imBrowser = "https://" + cloudflareLesen(A.zustand()).oeffentlich + "/";
      return { geoeffnet: s.imBrowser };
    }
    if (!eingerichtet(w) || !w.https || !w.adresseGeprueft || !w.adresse) throw A.fehler("nicht_online", "Die Website ist noch nicht über HTTPS online (Website › Webspace).", null, 409);
    if (!s.dialog) throw A.fehler("nicht_verfuegbar", "Hier öffnet Publisher keinen Browser.", null, 409);
    s.imBrowser = "https://" + w.adresse + "/";
    return { geoeffnet: s.imBrowser };
  });
  function brauchtEinrichtung(w) {
    if (!eingerichtet(w)) throw A.fehler("webspace_fehlt", "Für diese Website ist noch kein Webspace eingerichtet (Website › Webspace).", null, 409);
  }
  function lesen(z) {
    var w = ws(z), f = laufStand(z);
    abgleichStand(z);
    if (!f && w.abgleichLauf) f = { ordner: w.webOrdner, schritt: "abgleich", dateien: 0, erledigt: 0, bytes: 0, bytesGesamt: 0 };
    notfallStand(z);
    if (!f && w.notfallLauf) f = { ordner: w.webOrdner, schritt: "notfall", dateien: 0, erledigt: 0, bytes: 0, bytesGesamt: 0 };
    return { eingerichtet: eingerichtet(w), host: w.host, port: w.port, benutzer: w.benutzer, hostSchluessel: w.hostSchluessel, gezeigt: w.gezeigt,
      anmeldung: w.anmeldung, angemeldet: w.angemeldet, sshSchluessel: w.sshSchluessel, passwortGemerkt: !!w.passwortGemerkt, webOrdner: w.webOrdner,
      publisherOrdner: w.publisherOrdner, publisherLage: w.publisherLage, adresse: w.adresse, adresseGeprueft: w.adresseGeprueft, https: w.https,
      briefkastenBereit: w.briefkastenBereit, dateien: w.dateien, fortschritt: f, letzteUebertragung: w.letzteUebertragung, letztePruefung: w.letztePruefung,
      letzterAbgleich: A.klon(w.letzterAbgleich), notfall: notfallLesen(z), cloudflare: cloudflareLesen(z) };
  }

  // ------------------------------------------------------------ Cloudflare Pages (cloudflare.rs)
  function cfProjekt(w, name) { var x = (w.testCloudflare || {}).projekte; return x ? x[name] || null : {}; }
  function cloudflareLesen(z) {
    var c = ws(z).cloudflare, grund = (z.website || {}).adresse || "";
    if (!c) return null;
    var passt = c.domains.indexOf(grund) >= 0;
    return { konto: c.konto, projekt: c.projekt, adresse: c.adresse, domains: c.domains.slice(), verbunden: c.verbunden, online: c.online, oeffentlich: passt ? grund : c.adresse,
      domainFehlt: !!grund && !passt && grund !== c.adresse, tokenGemerkt: !!c.token };
  }
  A.befehl("cloudflare_verbinden", function (a, z) {
    var w = ws(z), t = w.testCloudflare || {}, alt = w.cloudflare;
    var konto = String(a.konto || "").trim().replace(/^https:\/\/dash\.cloudflare\.com\/([^/?#]*).*$/, "$1").toLowerCase(), projekt = String(a.projekt || "").trim().toLowerCase();
    if (!/^[0-9a-f]{32}$/.test(konto)) throw A.fehler("ungueltig", "Die Konto-ID hat 32 Zeichen aus 0 bis 9 und a bis f. Sie steht bei Cloudflare unter „Workers und Pages“ rechts als „Account ID“.", { feld: "konto" });
    if (!/^[a-z0-9]([a-z0-9-]{0,56}[a-z0-9])?$/.test(projekt)) throw A.fehler("ungueltig", "Der Name des Projekts hat höchstens 58 Zeichen: Kleinbuchstaben ohne Umlaute, Ziffern und Bindestriche, am Anfang und Ende kein Bindestrich.", { feld: "projekt" });
    if (eingerichtet(w)) throw A.fehler("webspace_verbunden", "Diese Website geht schon auf einen Webspace. Trenne ihn unter Website › Webspace, bevor du Cloudflare verbindest.", null, 409);
    if ((z.website || {}).zugriff === "passwort") throw A.fehler("konflikt", "Cloudflare Pages kann kein Passwort für die ganze Website verlangen: Sie stünde offen im Netz.", { grund: "passwort" }, 409);
    var token = a.token || (alt && alt.konto === konto ? alt.token : null);
    if (!token) throw A.fehler("ungueltig", "Bitte gib das API-Token an.", { feld: "token" });
    if (t.token && token !== t.token) throw A.fehler("cloudflare_token", "Cloudflare lehnt das API-Token ab. Es braucht das Recht „Cloudflare Pages: Bearbeiten“ für dieses Konto und darf nicht abgelaufen sein. Lege bei Cloudflare ein neues an und verbinde neu.", { feld: "token" }, 424);
    var p = cfProjekt(w, projekt), angelegt = false;
    if (!p && !a.anlegen) throw A.fehler("cloudflare_projekt_fehlt", "Dieses Projekt gibt es in deinem Konto bei Cloudflare nicht. Prüfe Konto-ID und Namen.", null, 424);
    if (!p) { p = t.projekte[projekt] = {}; angelegt = true; }
    if (p.git) throw A.fehler("cloudflare_git", "Dieses Projekt baut Cloudflare aus einem Git-Repository; dorthin lässt sich nichts hochladen. Nimm einen anderen Namen, dann legt Publisher ein eigenes Projekt an.", { feld: "projekt" }, 409);
    var dasselbe = alt && alt.konto === konto && alt.projekt === projekt;
    if (p.belegt && !dasselbe && !a.ersetzen) throw A.fehler("cloudflare_belegt", "Unter " + projekt + ".pages.dev steht schon eine Website. Veröffentlichst du, ersetzt Publisher sie.", { adresse: projekt + ".pages.dev", domains: p.domains || [] }, 409);
    if (w.host) { vergessen(z); w = ws(z); if (t.token || t.projekte) w.testCloudflare = t; }
    w.cloudflare = { konto: konto, projekt: projekt, adresse: projekt + ".pages.dev", domains: p.domains || [], verbunden: A.jetzt(), online: dasselbe ? alt.online : null, token: token };
    return { cloudflare: cloudflareLesen(z), angelegt: angelegt };
  });
  A.befehl("cloudflare_trennen", function (a, z) { var w = ws(z), da = !!w.cloudflare; w.cloudflare = null; return { getrennt: da }; });

  // ------------------------------------------------------------ Webspace
  function vergessen(z) {
    var w = ws(z), b = bk(z), n = w.uebertragungen, u = w.letzteUebertragung;
    // Wie der Kern: Passwort und SSH-Schlüssel verlassen den Schlüsselbund.
    z.webspace = Object.assign(leer(), { uebertragungen: n, letzteUebertragung: u, abgleiche: w.abgleiche, quarantaene: w.quarantaene || [],
      notfaelle: w.notfaelle || [], notfallOriginale: w.notfallOriginale !== false });
    b.probe = null; b.hochgeladen = false;
  }
  A.befehl("webspace_lesen", function (a, z) { return lesen(z); });
  A.befehl("webspace_verbinden", function (a, z) {
    if (ws(z).cloudflare) throw A.fehler("cloudflare_verbunden", "Diese Website geht zu Cloudflare Pages. Trenne Cloudflare unter Website › Webspace, bevor du einen Webspace verbindest.", null, 409);
    var w = ws(z), host = String(a.host || "").trim().toLowerCase(), benutzer = String(a.benutzer || "").trim(), port = a.port == null || a.port === "" ? 22 : Number(a.port);
    if (!host || !/^[a-z0-9.-]{1,253}$/.test(host)) throw A.fehler("ungueltig", "Bitte gib den Rechner an, etwa sftp.example.org.", { feld: "host" });
    if (!(port >= 1 && port <= 65535 && port === Math.floor(port))) throw A.fehler("ungueltig", "Der Port ist eine Zahl von 1 bis 65535.", { feld: "port" });
    if (!benutzer || benutzer.length > 64) throw A.fehler("ungueltig", "Bitte gib den Benutzer an.", { feld: "benutzer" });
    var anderer = w.host && (w.host !== host || w.benutzer !== benutzer || w.port !== port);
    if (anderer && w.webOrdner && !a.neu) throw A.fehler("webspace_anderer", "Das ist ein anderer Server oder Benutzer als bisher. Mit „Von vorn einrichten“ beginnt die Einrichtung neu.", null, 409);
    if (anderer && a.neu) { vergessen(z); w = ws(z); }
    var gezeigt = w.testAnders ? ANDERS : HOST, zurueck = false;
    if (w.hostSchluessel && w.hostSchluessel.fingerabdruck !== gezeigt.fingerabdruck && !anderer) {
      if (!a.neu) throw A.fehler("host_schluessel_anders", "Der Server zeigt einen anderen Schlüssel als beim letzten Mal.", { gemerkt: w.hostSchluessel.fingerabdruck, gezeigt: gezeigt.fingerabdruck, art: gezeigt.art }, 424);
      // Wie der Kern: Mit dem alten Schlüssel gehen Anmeldung und gemerktes Passwort.
      zurueck = !!w.anmeldung || !!w.passwortGemerkt;
      w.hostSchluessel = null; w.anmeldung = null; w.angemeldet = null; w.passwortGemerkt = false; delete w.testAnders;
    }
    w.host = host; w.port = port; w.benutzer = benutzer;
    var bekannt = !!w.hostSchluessel && w.hostSchluessel.fingerabdruck === gezeigt.fingerabdruck;
    w.gezeigt = bekannt ? null : gezeigt;
    return { hostSchluessel: gezeigt, bekannt: bekannt, anmeldungZurueckgesetzt: zurueck };
  });
  A.befehl("webspace_host_bestaetigen", function (a, z) {
    var w = ws(z);
    if (!w.gezeigt || a.fingerabdruck !== w.gezeigt.fingerabdruck) throw A.fehler("fingerabdruck_anders", "Der Fingerabdruck passt nicht zu dem, den der Server zeigte. Verbinde neu.", null, 409);
    w.hostSchluessel = w.gezeigt; w.gezeigt = null;
    return { hostSchluessel: w.hostSchluessel };
  });
  A.befehl("webspace_ssh_schluessel", function (a, z) {
    var w = ws(z), erzeugt = !w.sshSchluessel;
    if (erzeugt) w.sshSchluessel = sshSchluessel();
    return { oeffentlich: w.sshSchluessel, erzeugt: erzeugt };
  });
  A.befehl("webspace_anmelden", function (a, z) {
    var w = ws(z), eingetragen = false, art = a.art;
    if (!w.hostSchluessel) throw A.fehler("host_nicht_bestaetigt", "Bestätige zuerst den Fingerabdruck des Servers.", null, 409);
    if (a.art === "schluessel") {
      if (!w.sshSchluessel) throw A.fehler("ssh_schluessel_fehlt", "Es gibt noch keinen SSH-Schlüssel für diese Website.", null, 409);
      w.passwortGemerkt = false;
    } else if (a.art === "passwort") {
      if (!a.passwort) throw A.fehler("ungueltig", "Bitte gib das Passwort ein.", { feld: "passwort" });
      if (w.testPasswort != null && a.passwort !== w.testPasswort) throw A.fehler("anmeldung_abgelehnt", "Der Server hat die Anmeldung abgelehnt.", null, 424);
      // Wie der Kern: einmal mit dem Passwort, dann trägt Publisher seinen Schlüssel ein und vergisst es.
      eingetragen = !w.testOhneSchluessel;
      if (eingetragen && !w.sshSchluessel) w.sshSchluessel = sshSchluessel();
      w.passwortGemerkt = !eingetragen;
      if (eingetragen) art = "schluessel";
    } else throw A.fehler("ungueltig", "Unbekannte Art der Anmeldung.", { feld: "art" });
    w.anmeldung = art; w.angemeldet = A.jetzt();
    return { anmeldung: w.anmeldung, start: START, schluesselEingetragen: eingetragen };
  });
  // Wie pruefung::ordner_finden: die Probedatei in den üblichen Ordnern, über die Adresse abgerufen.
  A.befehl("webspace_ordner_finden", function (a, z) {
    var w = ws(z), adresse = (z.website || {}).adresse;
    if (!adresse) throw A.fehler("adresse_fehlt", "Trage zuerst die Adresse der Website ein.", null, 409);
    if (!w.hostSchluessel) throw A.fehler("host_nicht_bestaetigt", "Bestätige zuerst den Fingerabdruck des Servers.", null, 409);
    if (!w.anmeldung) throw A.fehler("nicht_angemeldet", "Melde dich zuerst beim Webspace an.", null, 409);
    var https = !/^http\./.test(adresse), gefunden = w.testFinden === "keiner" ? null : START + "/" + (w.testFinden || "public_html");
    var geprueft = gefunden ? [gefunden] : [START + "/public_html", START];
    return { webOrdner: gefunden, https: !!gefunden && https, httpsGrund: gefunden && !https ? "Das Zertifikat gilt nicht für diese Adresse." : null, geprueft: geprueft };
  });
  function eintraege(w, pfad) {
    var l = BAUM[pfad];
    if (!l) return null;
    return l.filter(function (x) { return w.verschoben.indexOf(pfad + "/" + x.name) < 0; });
  }
  A.befehl("webspace_ordner", function (a, z) {
    var w = ws(z);
    if (!w.anmeldung) throw A.fehler("konflikt", "Melde dich zuerst beim Webspace an.");
    var pfad = a.pfad ? String(a.pfad).replace(/\/+$/, "") || "/" : START;
    var l = eintraege(w, pfad);
    if (!l) throw A.fehler("ungueltig", "Diesen Ordner gibt es auf dem Webspace nicht.", { feld: "pfad" });
    var i = pfad.lastIndexOf("/");
    return { pfad: pfad, eltern: pfad === "/" ? null : i > 0 ? pfad.slice(0, i) : "/", eintraege: A.klon(l), weitere: false };
  });
  A.befehl("webspace_ordner_setzen", function (a, z) {
    var w = ws(z), pfad = String(a.webOrdner || "").replace(/\/+$/, "");
    if (!w.anmeldung) throw A.fehler("konflikt", "Melde dich zuerst beim Webspace an.");
    var l = eintraege(w, pfad);
    if (!l) throw A.fehler("ungueltig", "Diesen Ordner gibt es auf dem Webspace nicht.", { feld: "webOrdner" });
    var belegt = l.filter(function (x) { return x.name !== ".well-known"; });
    var quarantaene = null;
    if (belegt.length && !a.quarantaene) throw A.fehler("webordner_belegt", "Im Web-Ordner liegt schon etwas.", { eintraege: belegt.map(function (x) { return { name: x.name, art: x.art, groesse: x.groesse }; }), anzahl: belegt.length, webOrdner: pfad }, 409);
    if (belegt.length) {
      var name = qName(w, "einrichtung", Date.now());
      quarantaene = "quarantaene/" + name;
      belegt.forEach(function (x) { w.verschoben.push(pfad + "/" + x.name); });
      w.quarantaene.push({ name: name, anlass: "einrichtung", zeit: qZeit(name), art: "ordner", dateien: belegt.length, bytes: belegt.reduce(function (s, x) { return s + (x.groesse || 0); }, 0),
        namen: belegt.map(function (x) { return x.name; }).sort().slice(0, 5), loeschbar: true, fehler: null });
    }
    if (w.webOrdner !== pfad) { w.dateien = 0; w.letztePruefung = null; w.adresseGeprueft = null; w.letzterAbgleich = null; w.abgleichLauf = null; }
    w.webOrdner = pfad; w.publisherOrdner = "/home/alex/publisher"; w.publisherLage = "daneben";
    return { webOrdner: w.webOrdner, publisherOrdner: w.publisherOrdner, publisherLage: w.publisherLage, verschoben: belegt.length, quarantaene: quarantaene };
  });
  A.befehl("webspace_adresse_pruefen", function (a, z) {
    var w = ws(z), adresse = (z.website || {}).adresse;
    brauchtEinrichtung(w);
    if (!adresse) throw A.fehler("ungueltig", "Trage zuerst die Adresse der Website ein (Website › Angaben).", { feld: "adresse" });
    if (/falsch/.test(adresse)) throw A.fehler("adresse_passt_nicht", "Unter dieser Adresse antwortet nicht der gewählte Web-Ordner.", { https: { ergebnis: "antwort", status: 404 }, http: { ergebnis: "antwort", status: 404 } }, 424);
    var https = !/^http\./.test(adresse);
    w.adresse = adresse; w.adresseGeprueft = A.jetzt(); w.https = https;
    return { adresse: adresse, https: https, httpsGrund: https ? null : "Das Zertifikat gilt nicht für diese Adresse." };
  });
  A.befehl("webspace_hochladen", function (a, z) {
    if (!ws(z).cloudflare) brauchtEinrichtung(ws(z));
    var ohne = A.ohneHttps(z);
    if (ohne) throw A.fehler("konflikt", ohne, null, 409);
    laufStand(z);
    var gestartet = laufStarten(z);
    return { gestartet: gestartet, fortschritt: laufStand(z) };
  });
  function pruefungBauen(w) {
    var p = [
      { name: "startseite", stufe: "gruen", text: "Die Startseite antwortet über HTTPS mit 200." },
      { name: "weiterleitung", stufe: w.https ? "gruen" : "gelb", text: w.https ? "HTTP leitet auf HTTPS weiter; HSTS ist gesetzt." : "Die Website läuft nur über HTTP. Frag deinen Hoster nach einem Zertifikat." },
      { name: "koepfe", stufe: "gruen", text: "Die Sicherheitsköpfe sind gesetzt." },
      { name: "verborgen", stufe: "gruen", text: "publisher/ und versteckte Dateien sind nicht erreichbar." },
      { name: "skripte", stufe: "gruen", text: "Skripte im Web-Ordner laufen nicht." },
      { name: "wordpress", stufe: "gruen", text: "Keine Spuren eines alten WordPress." },
      { name: "autor", stufe: "gruen", text: "Keine Autorenliste unter /?author=1." },
      { name: "briefkasten", stufe: w.briefkastenBereit ? "gruen" : "gelb", text: w.briefkastenBereit ? "Der Briefkasten antwortet nur auf POST." : "Der Briefkasten nimmt noch nichts an." }];
    var stufe = p.some(function (x) { return x.stufe === "rot"; }) ? "rot" : p.some(function (x) { return x.stufe === "gelb"; }) ? "gelb" : "gruen";
    return { zeit: A.jetzt(), adresse: w.adresse, ordner: w.webOrdner, stufe: stufe, punkte: p };
  }
  A.befehl("webspace_pruefen", function (a, z) {
    var w = ws(z);
    brauchtEinrichtung(w);
    if (!w.adresseGeprueft) throw A.fehler("ungueltig", "Prüfe zuerst die Adresse (Schritt 3).", null, 409);
    w.letztePruefung = pruefungBauen(w);
    return w.letztePruefung;
  });
  A.befehl("webspace_trennen", function (a, z) { vergessen(z); return { getrennt: true }; });

  // ------------------------------------------------------------ Notfallsicherung (notfall.rs)
  var NOTFALL_MS = 1300;
  function zwei(n) { return ("0" + n).slice(-2); }
  /** notfall-<JJJJMMTT-hhmmss>-<id8>.age in UTC, wie notfall::dateiname. */
  function notfallName(ms) {
    var d = new Date(ms);
    return "notfall-" + d.getUTCFullYear() + zwei(d.getUTCMonth() + 1) + zwei(d.getUTCDate()) + "-" + zwei(d.getUTCHours()) + zwei(d.getUTCMinutes()) + zwei(d.getUTCSeconds())
      + "-" + Math.random().toString(16).slice(2, 10).padEnd(8, "0") + ".age";
  }
  function notfallLauf(anlass, stand, ms, nummer, meldung, originale) {
    var l = { nummer: nummer, zeit: new Date(ms).toISOString(), anlass: anlass, stand: stand, datei: null, groesse: null, sha256: null, meldung: meldung || null };
    if (stand === "fertig") {
      l.datei = notfallName(ms);
      l.groesse = originale === false ? 6815744 : 50331648;
      l.sha256 = "9b2f4e1d0c8a7b6f5e4d3c2b1a09f8e7d6c5b4a3928170f6e5d4c3b2a1908f7e";
    }
    return l;
  }
  /** Wie notfall::hindernis: {code, grund} oder null. */
  function notfallHindernis(z, w) {
    if (!(z.sicherung || {}).eingerichtet) return { code: "nicht_eingerichtet", grund: "Die Sicherung ist noch nicht eingerichtet: Ohne Wiederherstellungsschlüssel gibt es keine Notfallsicherung (Einstellungen › Sicherung)." };
    if (!eingerichtet(w)) return { code: "webspace_fehlt", grund: "Der Webspace ist noch nicht eingerichtet." };
    if (w.testNotfall === "sperre") return { code: "sperre_unbestaetigt", grund: "Der Ordner publisher/ liegt im Web-Ordner, und die Selbstprüfung hat nicht bestätigt, dass er von außen gesperrt ist (etwa weil der Webspace .htaccess nicht beachtet). Deshalb kommt keine Notfallsicherung dorthin. Frage beim Hoster nach „AllowOverride All“ oder wähle einen Web-Ordner, neben dem publisher/ Platz hat." };
    return null;
  }
  function notfallEintragen(w, l) {
    var letzte = w.notfaelle[w.notfaelle.length - 1];
    // Ein Übersprung mit demselben Grund wie der letzte Lauf rückt nur dessen Zeit vor.
    if (l.stand === "uebersprungen" && letzte && letzte.stand === "uebersprungen" && letzte.anlass === l.anlass && letzte.meldung === l.meldung) { letzte.zeit = l.zeit; return letzte; }
    l.nummer = (letzte ? letzte.nummer : 0) + 1;
    w.notfaelle.push(l);
    return l;
  }
  /** Schließt einen Lauf ab, dessen Zeit um ist. */
  function notfallStand(z) {
    var w = ws(z), l = w.notfallLauf;
    if (!l || Date.now() - l.ab < NOTFALL_MS) return;
    w.notfallLauf = null;
    var fehler = w.testNotfall === "fehler";
    if (fehler) delete w.testNotfall;
    notfallEintragen(w, fehler ? notfallLauf(l.anlass, "fehlgeschlagen", l.ab + NOTFALL_MS, 0, "Der Webspace war nicht erreichbar.")
      : notfallLauf(l.anlass, "fertig", l.ab + NOTFALL_MS, 0, null, w.notfallOriginale));
  }
  function notfallNachHochladen(z, ms) {
    var w = ws(z), h = notfallHindernis(z, w);
    var frisch = w.notfaelle.some(function (l) { return l.stand === "fertig" && ms - Date.parse(l.zeit) < 24 * 3600e3; });
    if (frisch) return;
    if (h) { notfallEintragen(w, notfallLauf("automatisch", "uebersprungen", ms, 0, h.grund)); return; }
    if (w.testNotfall === "fehler") { delete w.testNotfall; notfallEintragen(w, notfallLauf("automatisch", "fehlgeschlagen", ms, 0, "Der Webspace war nicht erreichbar.")); return; }
    notfallEintragen(w, notfallLauf("automatisch", "fertig", ms, 0, null, w.notfallOriginale));
  }
  function notfallLesen(z) {
    var w = ws(z), h = notfallHindernis(z, w), l = w.notfaelle || [];
    var fertig = l.filter(function (x) { return x.stand === "fertig"; });
    return { moeglich: !h, code: h ? h.code : null, grund: h ? h.grund : null, originale: w.notfallOriginale !== false, laeuft: !!w.notfallLauf,
      letzte: A.klon(fertig[fertig.length - 1] || null), letzterLauf: A.klon(l[l.length - 1] || null) };
  }
  A.befehl("notfall_hochladen", function (a, z) {
    var w = ws(z), h = notfallHindernis(z, w);
    laufStand(z); notfallStand(z);
    if (h) { notfallEintragen(w, notfallLauf("befehl", "uebersprungen", Date.now(), 0, h.grund)); throw A.fehler(h.code, h.grund, null, 409); }
    if (w.notfallLauf) return { gestartet: false };
    w.notfallLauf = { ab: Date.now(), anlass: "befehl" };
    return { gestartet: true };
  });
  A.befehl("notfall_einstellungen_setzen", function (a, z) {
    if (typeof a.originale !== "boolean") throw A.fehler("ungueltig", "Das Argument originale hat nicht die erwartete Form.");
    ws(z).notfallOriginale = a.originale;
    return { originale: a.originale };
  });

  // ------------------------------------------------------------ Abgleich und Quarantäne (abgleich.rs)
  var ABGLEICH_MS = 900;
  var NAME_LOESCHBAR = /^(eingang|(einrichtung|abgleich)-\d{8}T\d{6}Z(-\d{1,3})?)$/;
  function qZeit(name) {
    var m = /-(\d{4})(\d{2})(\d{2})T(\d{2})(\d{2})(\d{2})Z/.exec(name);
    return m ? m[1] + "-" + m[2] + "-" + m[3] + "T" + m[4] + ":" + m[5] + ":" + m[6] + "Z" : null;
  }
  /** Ein freier Name in der Quarantäne (wie der Kern: bei gleicher Sekunde -2, -3 …). */
  function qName(w, art, ms) {
    var basis = art + "-" + stempel(ms), name = basis, i = 2;
    while ((w.quarantaene || []).some(function (q) { return q.name === name; })) name = basis + "-" + i++;
    return name;
  }
  function abgleichGrund(w) {
    if (!eingerichtet(w)) return "Für diese Website ist kein Webspace eingerichtet.";
    if (!w.dateien) return "Es ist noch nichts übertragen. Der Abgleich prüft die übertragene Website.";
    return null;
  }
  /** Ein beendeter Abgleich in der Form von abgleich_lesen.letzter; mit Reparatur wandert Fremdes in die
   *  Quarantäne. */
  function abgleichBauen(w, anlass, reparieren, ende) {
    var test = w.testAbgleich || null, beginn = ende - ABGLEICH_MS;
    var a = { nummer: w.abgleiche || 1, begonnen: new Date(beginn).toISOString(), beendet: new Date(ende).toISOString(), anlass: anlass, ordner: "20261205T090000Z-a1b2c3d4",
      stufe: "gruen", geprueft: w.dateien || 48, fremd: 0, fehlend: 0, veraendert: 0, anders: 0, repariert: 0, offen: 0, quarantaene: null, meldungen: [], fehler: null };
    var m = a.meldungen;
    if (test === "fremd") {
      var fremd = ["<img src=x onerror=alert(1)>.html", "shell.php"];
      a.stufe = "rot"; a.fremd = 2; a.fehlend = 1; a.veraendert = 1;
      if (reparieren) {
        var name = qName(w, "abgleich", ende);
        a.quarantaene = "quarantaene/" + name; a.repariert = 4;
        w.quarantaene.push({ name: name, anlass: "abgleich", zeit: qZeit(name), art: "ordner", dateien: 2, bytes: 61, namen: fremd.slice().sort(), loeschbar: true, fehler: null });
        m.push("Im Web-Ordner lag Fremdes, das nicht zur Website gehört: " + fremd.join(", ") + ". Es liegt jetzt unverändert in der Quarantäne (publisher/" + a.quarantaene + "). Hast du es nicht selbst abgelegt, ändere das Passwort beim Hoster. Publisher lässt im Web-Ordner nur die Website selbst liegen, dazu in .well-known/ die Zertifikatsprüfung des Hosters (acme-challenge/) und security.txt. Eine Bestätigung für eine Suchmaschine geht stattdessen über einen DNS-Eintrag beim Hoster.");
      } else {
        m.push("Im Web-Ordner liegt Fremdes, das nicht zur Website gehört: " + fremd.join(", ") + ". Publisher lässt im Web-Ordner nur die Website selbst liegen, dazu in .well-known/ die Zertifikatsprüfung des Hosters (acme-challenge/) und security.txt. Eine Bestätigung für eine Suchmaschine geht stattdessen über einen DNS-Eintrag beim Hoster.");
      }
      m.push("Auf dem Webspace fehlte eine Datei der Website: notizen/index.html.");
      m.push("Eine Datei hatte auf dem Webspace einen anderen Inhalt als in Publisher: index.html. Hast du dort nichts von Hand geändert, ändere das Passwort beim Hoster.");
      if (reparieren) { m.push("Publisher hat diese Dateien neu übertragen und noch einmal geprüft; auf dem Webspace stimmen sie jetzt."); delete w.testAbgleich; }
      else m.push("Die automatische Reparatur ist aus. „Jetzt reparieren“ bringt den Webspace auf den Stand in Publisher; Fremdes wandert dabei in die Quarantäne.");
    } else if (test === "anders") {
      a.stufe = "rot"; a.anders = 1;
      m.push("Der Webserver liefert eine Datei anders aus, als sie auf dem Webspace liegt: / (anderer Inhalt). Das kann Publisher nicht reparieren. Wende dich an den Hoster: Vielleicht verändert der Webserver die Antworten, oder ein Zwischenspeicher hält eine alte Fassung.");
    } else {
      m.push("Der Webspace stimmt mit der Website überein: " + a.geprueft + " Dateien geprüft, nichts fehlt, nichts Fremdes liegt im Web-Ordner.");
    }
    if (!w.https || !w.adresseGeprueft) {
      m.push("Die Adresse der Website ist nicht über HTTPS geprüft. Der Abgleich hat den Inhalt deshalb über SFTP geprüft und sieht nicht, was der Webserver ausliefert. Prüfe die Adresse unter Website › Webspace.");
      if (a.stufe === "gruen") a.stufe = "gelb";
    }
    a.offen = Math.max(0, a.fremd + a.fehlend + a.veraendert - a.repariert);
    return a;
  }
  /** Schließt einen Abgleich ab, dessen Zeit um ist. */
  function abgleichStand(z) {
    var w = ws(z), l = w.abgleichLauf;
    if (!l || Date.now() - l.ab < ABGLEICH_MS) return;
    w.abgleichLauf = null;
    w.abgleiche = (w.abgleiche || 0) + 1;
    w.letzterAbgleich = abgleichBauen(w, l.anlass, l.reparieren, l.ab + ABGLEICH_MS);
  }
  A.befehl("abgleich_lesen", function (a, z) {
    var w = ws(z);
    laufStand(z); abgleichStand(z);
    var grund = abgleichGrund(w);
    return { letzter: A.klon(w.letzterAbgleich), laeuft: !!w.abgleichLauf, reparieren: w.reparieren !== false, moeglich: !grund, grund: grund };
  });
  A.befehl("abgleich_starten", function (a, z) {
    var w = ws(z);
    laufStand(z); abgleichStand(z);
    var grund = abgleichGrund(w);
    if (grund) throw A.fehler("konflikt", grund);
    if (a.reparieren != null && typeof a.reparieren !== "boolean") throw A.fehler("ungueltig", "„reparieren“ ist wahr oder falsch.", { feld: "reparieren" });
    var reparieren = a.reparieren == null ? w.reparieren !== false : a.reparieren;
    if (w.abgleichLauf) {
      if (a.warten) throw A.fehler("konflikt", "Es läuft schon ein Abgleich. Warte, bis er fertig ist.");
      return { gestartet: false };
    }
    if (a.warten) {
      w.abgleiche = (w.abgleiche || 0) + 1;
      w.letzterAbgleich = abgleichBauen(w, "knopf", reparieren, Date.now());
      return A.klon(w.letzterAbgleich);
    }
    w.abgleichLauf = { ab: Date.now(), anlass: "knopf", reparieren: reparieren };
    return { gestartet: true };
  });
  A.befehl("abgleich_einstellungen_setzen", function (a, z) {
    if (typeof a.reparieren !== "boolean") throw A.fehler("ungueltig", "„reparieren“ ist wahr oder falsch.", { feld: "reparieren" });
    ws(z).reparieren = a.reparieren;
    return { reparieren: a.reparieren };
  });
  A.befehl("quarantaene_lesen", function (a, z) {
    var w = ws(z);
    brauchtEinrichtung(w);
    var l = A.klon(w.quarantaene || []).sort(function (x, y) {
      if (x.zeit !== y.zeit) return !x.zeit ? 1 : !y.zeit ? -1 : x.zeit < y.zeit ? 1 : -1;
      return x.name < y.name ? -1 : x.name > y.name ? 1 : 0;
    });
    return { pfad: w.publisherOrdner + "/quarantaene", ordner: l };
  });
  A.befehl("quarantaene_loeschen", function (a, z) {
    var w = ws(z), name = String(a.name || "");
    if (!NAME_LOESCHBAR.test(name)) throw A.fehler("ungueltig", "Diesen Eintrag der Quarantäne löscht Publisher nicht; er stammt nicht von Publisher.", { feld: "name" });
    brauchtEinrichtung(w);
    var x = (w.quarantaene || []).find(function (q) { return q.name === name; });
    if (!x) throw A.fehler("nicht_gefunden", "Diesen Ordner gibt es in der Quarantäne nicht mehr.");
    w.quarantaene = w.quarantaene.filter(function (q) { return q !== x; });
    return { name: name, geloescht: x.dateien };
  });

  // Veröffentlichen und Wiederherstellen laden hoch, wenn der Webspace eingerichtet ist
  // (schaufenster::nach_veroeffentlichen).
  ["website_veroeffentlichen", "website_stand_wiederherstellen"].forEach(function (name) {
    var veroeffentlichen = A.befehlFn(name);
    A.befehl(name, function (a, z, A_) {
      var r = veroeffentlichen(a, z, A_), w = ws(z), b = bk(z);
      b.imBau = mitFormular(z);
      if (b.imBau && !b.schluessel) b.schluessel = { nummer: 1, erstellt: A.jetzt(), hochgeladen: null };
      if (!hatZiel(w) || A.ohneHttps(z)) { r.hochladen = null; return r; }
      laufStand(z);
      if (a.warten) {
        if (w.lauf) w.lauf.ab = Date.now() - LAUF_MS;
        else { laufStarten(z); w.lauf.ab = Date.now() - LAUF_MS; }
        laufStand(z);
        var u = w.letzteUebertragung;
        if (u.fehler) throw A.fehler(u.fehler, "Die Übertragung scheiterte.", null, 424);
        r.hochladen = u;
        return r;
      }
      var gestartet = laufStarten(z);
      r.hochladen = { gestartet: gestartet, fortschritt: laufStand(z) };
      return r;
    });
  });

  // ------------------------------------------------------------ Briefkasten
  function ungelesen(b) { return b.briefe.filter(function (x) { return !x.gelesen; }).length; }
  function auszug(n) { var s = String(n || "").replace(/\s+/g, " ").trim(); return Array.from(s).slice(0, 140).join(""); }
  function ohneNachricht(x) { var y = A.klon(x); y.auszug = auszug(x.nachricht); delete y.nachricht; return y; }
  A.befehl("briefkasten_lesen", function (a, z) {
    laufStand(z);
    var w = ws(z), b = bk(z);
    return { imBau: !!b.imBau, hochgeladen: eingerichtet(w) && !!b.hochgeladen, bereit: w.briefkastenBereit, probe: b.probe, abgeholt: b.abgeholt,
      anzahl: b.briefe.length, ungelesen: ungelesen(b), schluessel: b.schluessel, alteSchluessel: b.alteSchluessel,
      sperre: b.sperre || null, tagesdeckel: b.tagesdeckel || null };
  });
  A.befehl("briefkasten_abholen", function (a, z) {
    var w = ws(z), b = bk(z);
    brauchtEinrichtung(w);
    var bericht = { zeit: A.jetzt(), neu: 0, quarantaene: [], quarantaeneVoll: 0, uebrig: 0, zurueckgestellt: 0, tagesdeckel: null, schluesselEntfernt: 0 };
    b.eingang.splice(0).forEach(function (e) {
      var t = A.jetzt(), d = datei(t);
      if (e.kaputt) { bericht.quarantaene.push([d, "entschluesseln"]); return; }
      b.briefe.push({ id: uuid(), datei: d, empfangen: t, abgeholt: t, seite: e.seite || "/kontakt", sprache: e.sprache || "de", baustein: "b-kontakt",
        name: e.name || "", email: e.email, betreff: e.betreff || "", nachricht: e.nachricht, einwilligung: e.einwilligung == null ? null : !!e.einwilligung, gelesen: null });
      bericht.neu++;
    });
    if (b.alteSchluessel && b.schluessel && b.schluessel.hochgeladen) { bericht.schluesselEntfernt = b.alteSchluessel; b.alteSchluessel = 0; }
    b.abgeholt = bericht;
    return bericht;
  });
  A.befehl("briefkasten_probe", function (a, z) {
    var w = ws(z), b = bk(z);
    brauchtEinrichtung(w);
    laufStand(z);
    // publisher/ im Web-Ordner ohne bestätigte Sperre: wie probe.rs › sperre_fehlt.
    if (b.sperre && !b.sperre.bestaetigt) throw A.fehler("sperre_unbestaetigt", "publisher/ liegt im Web-Ordner, und noch ist nicht bestätigt, dass es von außen gesperrt ist. Bis dahin kommt briefkasten.php nicht auf den Webspace. Übertrage die Website und starte die Probe noch einmal.", null, 409);
    if (!b.hochgeladen) throw A.fehler("konflikt", "Auf dem Webspace liegt noch kein Briefkasten.", null, 409);
    var ausgang = b.testProbe || "bestanden";
    delete b.testProbe;
    var texte = { bestanden: ["angenommen", "Der Briefkasten nimmt Briefe an; die Probe kam verschlüsselt in Publisher an."],
      gescheitert: ["kein_php", "Der Briefkasten antwortete nicht: PHP läuft auf diesem Webspace offenbar nicht. Das Formular bleibt aus."],
      offen: ["netz", "Der Webspace war gerade nicht erreichbar. Publisher versucht es später noch einmal."] };
    b.probe = { zeit: A.jetzt(), sha256: "5d1c0e7a9b3f42618e0d7c5b4a39281706f5e4d3c2b1a0918273645546372819", ausgang: ausgang, grund: texte[ausgang][0], text: texte[ausgang][1],
      absenderOeffentlich: ausgang === "bestanden" ? true : null, zwischenserver: ausgang === "bestanden" ? false : null };
    var vorher = !!w.briefkastenBereit, hochgeladen = false;
    if (ausgang === "bestanden" && !vorher) { w.briefkastenBereit = A.jetzt(); laufStarten(z); hochgeladen = true; }
    if (ausgang === "gescheitert" && vorher) { w.briefkastenBereit = null; laufStarten(z); hochgeladen = true; }
    return { probe: b.probe, hochgeladen: hochgeladen };
  });
  A.befehl("briefkasten_schluessel_erneuern", function (a, z) {
    var w = ws(z), b = bk(z), n = b.schluessel ? b.schluessel.nummer + 1 : 1;
    if (b.schluessel) b.alteSchluessel++;
    b.schluessel = { nummer: n, erstellt: A.jetzt(), hochgeladen: null };
    var hochladen = eingerichtet(w) && !!b.hochgeladen;
    if (hochladen) laufStarten(z);
    return { nummer: n, hochladen: hochladen };
  });
  A.befehl("briefe_lesen", function (a, z) {
    var b = bk(z), anzahl = Math.max(1, Math.min(500, Number(a.anzahl) || 100));
    var l = b.briefe.slice().sort(function (x, y) { return x.datei < y.datei ? 1 : x.datei > y.datei ? -1 : 0; });
    if (a.nurUngelesen) l = l.filter(function (x) { return !x.gelesen; });
    if (a.vor) l = l.filter(function (x) { return x.datei < a.vor; });
    return { briefe: l.slice(0, anzahl).map(ohneNachricht), weitere: l.length > anzahl, anzahl: b.briefe.length, ungelesen: ungelesen(b) };
  });
  function finden(b, id) {
    var x = b.briefe.find(function (y) { return y.id === id; });
    if (!x) throw A.fehler("nicht_gefunden", "Diesen Brief gibt es nicht (mehr).");
    return x;
  }
  A.befehl("brief_lesen", function (a, z) { return A.klon(finden(bk(z), a.id)); });
  A.befehl("brief_gelesen_setzen", function (a, z) {
    var b = bk(z), x = finden(b, a.id);
    x.gelesen = a.gelesen ? x.gelesen || A.jetzt() : null;
    return { id: x.id, gelesen: x.gelesen, ungelesen: ungelesen(b) };
  });
  A.befehl("brief_loeschen", function (a, z) {
    var b = bk(z), x = finden(b, a.id);
    b.briefe = b.briefe.filter(function (y) { return y.id !== x.id; });
    return { id: x.id, geloescht: true, ungelesen: ungelesen(b) };
  });
})();
