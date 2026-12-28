/* Publisher: Verbindung zum Kern.
 *
 * Jeder Fachbefehl geht als `POST /api/befehl {name, argumente}` an die
 * geöffnete Website (src/web.rs, src/befehle.rs), jeder Befehl der Werkstatt
 * (Einrichtung, Websites, Sprache der Oberfläche) als `POST /api/werkstatt`
 * (src/werkstatt.rs). Ohne geöffnete Website antwortet /api/befehl mit 409
 * `keine_website`. Fachbefehle und Uploads nennen die Website, für die die
 * Oberfläche geladen ist (`X-Publisher-Website`); ist inzwischen eine andere
 * offen, antwortet der Kern mit 409 `andere_website`, statt an der falschen
 * Website zu arbeiten. Alle tragen den Kopf `X-Publisher-Api: 1`: Ohne ihn
 * nimmt der Kern keine ändernde Anfrage an, und ein fremdes Formular kann ihn
 * nicht setzen. `X-Publisher-Anfrage` trägt eine zufällige Kennung je Anfrage;
 * das Protokoll verknüpft damit die Einträge eines Vorgangs. Die Werkstatt ist
 * ein Einzelplatz ohne Konten (docs/UMBAU.md, E4): keine Sitzung, keine
 * Anmeldung, kein CSRF-Nachweis.
 *
 * Uploads (Bibliothek, Logo, Favicon) gehen als multipart an die Routen der
 * Bereiche, mit denselben Köpfen. Downloads sind gewöhnliche Links.
 *
 * In Vorschau und Tests steht statt des Kerns die Attrappe
 * (tests/oberflaeche/attrappe/, window.__PUBLISHER_ATTRAPPE__) mit erfundenen
 * Beispieldaten. Sie wird nie ausgeliefert.
 *
 * Fehler kommen als {code, text, details, status}. Befehle, die der Kern
 * (noch) nicht kennt, antworten mit `unbekannt`; die Seiten sagen dann ehrlich
 * „Noch nicht verfügbar“ statt Beispieldaten zu zeigen. */
window.Verbindung = (function () {
  "use strict";

  function attrappe() { return window.__PUBLISHER_ATTRAPPE__ || null; }
  /** Eine Kennung je Anfrage (`X-Publisher-Anfrage`) für das Protokoll (src/protokoll.rs). */
  function anfrageKennung() {
    var b = new Uint8Array(12);
    if (window.crypto && window.crypto.getRandomValues) window.crypto.getRandomValues(b); else for (var i = 0; i < b.length; i++) b[i] = Math.floor(Math.random() * 256);
    return Array.prototype.map.call(b, function (x) { return ("0" + x.toString(16)).slice(-2); }).join("");
  }
  /** Die Website, für die diese Oberfläche geladen ist (P.zustand.werkstatt.offen), sonst null. */
  function websiteDerOberflaeche() {
    var w = window.P && P.zustand && P.zustand.werkstatt;
    return w && typeof w.offen === "string" && w.offen ? w.offen : null;
  }
  function koepfe(json, website) {
    var h = { "X-Publisher-Api": "1", "X-Publisher-Anfrage": anfrageKennung() };
    if (json) h["Content-Type"] = "application/json";
    if (website) h["X-Publisher-Website"] = website;
    return h;
  }
  /* Fehler, die die Web-Engine selbst feststellt (kein Text vom Kern), in der Sprache der Oberfläche.
   * Texte vom Kern bleiben, wie er sie schickt. Gemeint ist das Programm auf diesem Rechner: Die Sätze
   * sagen „Publisher“, nie „Server“ (das wäre für die Person ihr Webspace), und was zu tun ist. */
  P.texte("verb", {
    de: { unbekannt: "Dieser Bereich fehlt in dieser Fassung von Publisher. Ein Update kann ihn bringen: Einstellungen › Updates.", zuGross: "Die Datei ist zu groß für Publisher. Mit einer kleineren Fassung klappt es.",
      gebremst: "Zu viele Versuche. Bitte warte einen Moment.", netz: "Publisher antwortet gerade nicht. Warte einen Moment; hilft das nicht, starte das Programm neu. Was schon gespeichert ist, bleibt erhalten.", fehler: "Publisher hat nicht wie erwartet geantwortet ({s}). Versuche es noch einmal; hilft das nicht, starte das Programm neu.", allgemein: "Etwas ist schiefgegangen." },
    en: { unbekannt: "This area is missing in this version of Publisher. An update may add it: Settings › Updates.", zuGross: "The file is too large for Publisher. A smaller version will work.",
      gebremst: "Too many attempts. Please wait a moment.", netz: "Publisher is not responding right now. Wait a moment; if that does not help, restart the program. Whatever is already saved stays safe.", fehler: "Publisher did not respond as expected ({s}). Try again; if that does not help, restart the program.", allgemein: "Something went wrong." },
    fr: { unbekannt: "Cette rubrique manque dans cette version de Publisher. Une mise à jour peut l’apporter : Paramètres › Mises à jour.", zuGross: "Le fichier est trop volumineux pour Publisher. Une version plus légère passera.",
      gebremst: "Trop de tentatives. Merci de patienter un instant.", netz: "Publisher ne répond pas pour le moment. Patiente un instant ; si cela ne suffit pas, redémarre le programme. Ce qui est déjà enregistré est conservé.", fehler: "Publisher n’a pas répondu comme prévu ({s}). Réessaie ; si cela ne suffit pas, redémarre le programme.", allgemein: "Une erreur est survenue." },
    es: { unbekannt: "Esta área falta en esta versión de Publisher. Una actualización puede añadirla: Ajustes › Actualizaciones.", zuGross: "El archivo es demasiado grande para Publisher. Con una versión más pequeña funcionará.",
      gebremst: "Demasiados intentos. Espera un momento, por favor.", netz: "Publisher no responde en este momento. Espera un momento; si no basta, reinicia el programa. Lo que ya está guardado se conserva.", fehler: "Publisher no respondió como se esperaba ({s}). Inténtalo de nuevo; si no basta, reinicia el programa.", allgemein: "Algo ha salido mal." }
  });
  /* Ein Fehler des Kerns hat die Form {code, text, details?} (src/fehler.rs) und gilt bei jedem Status.
   * Nur ohne einen solchen Körper bleibt es bei den Sätzen oben. */
  function kernFehler(v) { return !!v && typeof v === "object" && typeof v.code === "string" && !!v.code; }
  function fehlerAus(status, v) {
    var f;
    if (kernFehler(v)) f = { code: v.code, text: v.text, details: v.details || null };
    else if (status === 404) f = { code: "unbekannt", text: P.t("verb.unbekannt") };
    else if (status === 413) f = { code: "zu_gross", text: P.t("verb.zuGross") };
    else if (status === 429) f = { code: "gebremst", text: P.t("verb.gebremst") };
    else if (status === 502 || status === 503 || status === 504) f = { code: "netz", text: P.t("verb.netz") };
    else f = { code: "fehler", text: P.t("verb.fehler", { s: status }) };
    f.status = status;
    if (!f.text) f.text = P.t("verb.allgemein");
    return f;
  }
  function netzFehler() { return { code: "netz", text: P.t("verb.netz"), status: 0 }; }

  /* Ist inzwischen eine andere Website offen (ein Wechsel in einem anderen Fenster), antwortet der
   * Kern mit 409 `andere_website`. Die Oberfläche meldet das einmal über P.andereWebsite (rahmen.js):
   * weiterarbeiten wäre Arbeit an der falschen Website. */
  function gemeldet(f) {
    if (f && f.code === "andere_website" && window.P && typeof P.andereWebsite === "function") P.andereWebsite();
    return f;
  }
  function senden(adresse, name, a, website) {
    return fetch(adresse, { method: "POST", credentials: "same-origin", headers: koepfe(true, website), body: JSON.stringify({ name: name, argumente: a }) })
      .then(function (r) {
        return r.json().catch(function () { return null; }).then(function (v) {
          if (!r.ok) throw gemeldet(fehlerAus(r.status, v));
          return v;
        });
      }, function () { throw netzFehler(); });
  }
  /** Ein Fachbefehl der geöffneten Website. Liefert ein Versprechen mit dem Ergebnis oder {code, text, …}.
   *  Er nennt die Website der Oberfläche (`X-Publisher-Website`); ist eine andere offen, lehnt der Kern ab. */
  function befehl(name, argumente) {
    var a = argumente || {};
    var t = attrappe();
    if (t) return t.befehl(name, a, websiteDerOberflaeche()).then(null, function (f) { throw gemeldet(f); });
    return senden("/api/befehl", name, a, websiteDerOberflaeche());
  }
  /** Ein Befehl der Werkstatt (werkstatt_…), gleiche Form wie `befehl`. */
  function werkstatt(name, argumente) {
    var a = argumente || {};
    var t = attrappe();
    if (t) return t.werkstatt(name, a);
    return senden("/api/werkstatt", name, a, null);
  }

  /** Datei(en) als multipart an eine Route des Kerns (z. B. /api/medien).
   *  felder: {name: Wert oder File}; fortschritt(0..1) optional. */
  function hochladen(url, felder, fortschritt) {
    var t = attrappe();
    if (t && t.hochladen) return t.hochladen(url, felder, fortschritt, websiteDerOberflaeche()).then(null, function (f) { throw gemeldet(f); });
    return new Promise(function (ja, nein) {
      var fd = new FormData();
      Object.keys(felder || {}).forEach(function (k) { var v = felder[k]; if (v != null) fd.append(k, v); });
      var x = new XMLHttpRequest();
      x.open("POST", url);
      var h = koepfe(false, websiteDerOberflaeche());
      Object.keys(h).forEach(function (k) { x.setRequestHeader(k, h[k]); });
      if (fortschritt && x.upload) x.upload.onprogress = function (e) { if (e.lengthComputable) fortschritt(e.loaded / e.total); };
      x.onload = function () {
        var v = null; try { v = JSON.parse(x.responseText); } catch (e) { v = null; }
        if (x.status >= 200 && x.status < 300) ja(v);
        else nein(gemeldet(fehlerAus(x.status, v)));
      };
      x.onerror = function () { nein(netzFehler()); };
      x.send(fd);
    });
  }

  /** Lebenszeichen des Kerns ({fassung, datenbank, schema}; ohne geöffnete Website {fassung, website: false}). */
  function gesund() {
    var t = attrappe();
    if (t && t.gesund) return t.gesund();
    return fetch("/gesund", { cache: "no-store", credentials: "same-origin" }).then(function (r) {
      return r.json().catch(function () { return {}; }).then(function (v) { if (!r.ok) throw fehlerAus(r.status, v); return v || {}; });
    }, function () { throw netzFehler(); });
  }

  /** Druckt, was das Fenster zeigt. Zuerst die Hülle (werkstatt_drucken): Unter macOS öffnet sie den Druckdialog
   *  selbst, weil window.print() im Programmfenster dort nichts tut; unter Linux stellt sie das Blatt ein. Meldet
   *  sie „gedruckt: false“ (Windows, Linux) oder gibt es keine Hülle, folgt window.print(). `blatt` =
   *  {breiteMm, hoeheMm} für ein Blatt ohne Ränder (Druckbogen des Editors), sonst das Papier des Systems. */
  function drucken(blatt) {
    return werkstatt("werkstatt_drucken", blatt || {}).then(function (r) { return !!(r && r.gedruckt); }, function () { return false; })
      .then(function (gedruckt) { if (!gedruckt) window.print(); return gedruckt; });
  }

  /** Ist der Fehler „Befehl gibt es (noch) nicht“? */
  function nichtAngebunden(f) { return !!f && (f.code === "unbekannt" || f.code === "nicht_verfuegbar"); }

  return {
    befehl: befehl, werkstatt: werkstatt, hochladen: hochladen, gesund: gesund, drucken: drucken,
    nichtAngebunden: nichtAngebunden, istAttrappe: function () { return !!attrappe(); }
  };
})();
