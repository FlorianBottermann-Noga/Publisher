/* Attrappe: Website › Angaben (Etappe 4a), wie src/website/angaben.rs und kontaktformular.rs.
 *   website_lesen → zusätzlich {angaben: {name, anschrift, email, telefon}}
 *   website_angaben_setzen {name?, anschrift?, email?, telefon?} → Angaben; 422 mit details.feld
 *   website_rechtsseite_anlegen {art: "impressum"|"datenschutz"} → {id, titel, slug}: eine Seite aus
 *     der Vorlage in der Sprache der Website (hier gekürzt), im Fuß gesetzt; ohne Name, Anschrift
 *     und E-Mail 422 mit details {feld: "angaben", fehlend}
 *   website_kontaktformular_lesen → {empfaenger, grenzen: {email}, seiten, status}
 *   website_kontaktformular_setzen {empfaenger} → wie …_lesen
 * Texte, Betreff und Einwilligung des Formulars sind fest; nur das Favicon wartet noch auf
 * „Veröffentlichen“ (website_veroeffentlichung › aenderungen `favicon`).
 * Ob das Formular Nachrichten annimmt (status.webspace, .bereit, .annahme), sagt der Webspace mit dem
 * Briefkasten (A.kontaktStatus, 59-webspace-briefkasten.js).
 * text_anlegen und text_speichern prüfen die Daten des Blocks wie kontaktformular::daten_pruefen:
 * wahlweise ein Bild der Bibliothek (medien), alt höchstens 300 Zeichen, bildZuerst nur ja oder
 * nein. Seiten sind ab Etappe 2c Texte (A.seiten). */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  var LEER = { name: "", anschrift: "", email: "", telefon: "" };

  function adresse(e) { return /^[A-Za-z0-9.!#$%&*+\/=?^_`{|}~-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$/.test(e) && e.length <= 254; }
  function feldFehler(text, feld) { return A.fehler("ungueltig", text, { feld: feld }); }

  // ------------------------------------------------------------ Pflichtangaben
  function angaben(z) {
    var w = z.website || (z.website = {});
    if (!w.angaben) w.angaben = z.frisch ? A.klon(LEER) : { name: "Alex Beispiel", anschrift: "Beispielweg 1\n12345 Beispielstadt", email: "alex@example.org", telefon: "" };
    return w.angaben;
  }
  function fehlend(x) { return ["name", "anschrift", "email"].filter(function (k) { return !String(x[k] || "").trim(); }); }
  var lesenWebsite = A.befehlFn("website_lesen");
  A.befehl("website_lesen", function (a, z, A_) {
    var w = lesenWebsite(a, z, A_);
    if (w && !w.angaben) w.angaben = A.klon(angaben(z));
    return w;
  });
  A.befehl("website_angaben_setzen", function (a, z) {
    var alt = angaben(z), neu = A.klon(alt);
    // Erst alles prüfen, dann übernehmen: Der Server ändert bei einem Fehler auch nichts.
    if (a.name != null) {
      neu.name = String(a.name).replace(/\s+/g, " ").trim();
      if (neu.name.length > 120) throw feldFehler("Der Name ist zu lang (höchstens 120 Zeichen).", "name");
    }
    if (a.anschrift != null) {
      var zeilen = String(a.anschrift).split(/\r\n|\r|\n/).map(function (x) { return x.replace(/\s+/g, " ").trim(); }).filter(Boolean);
      if (zeilen.length > 5) throw feldFehler("Die Anschrift hat höchstens 5 Zeilen.", "anschrift");
      neu.anschrift = zeilen.join("\n");
      if (neu.anschrift.length > 300) throw feldFehler("Die Anschrift ist zu lang (höchstens 300 Zeichen).", "anschrift");
    }
    if (a.email != null) {
      neu.email = String(a.email).trim();
      if (neu.email && !adresse(neu.email)) throw feldFehler("Bitte gib eine gültige E-Mail-Adresse an, z. B. alex@example.org.", "email");
    }
    if (a.telefon != null) {
      neu.telefon = String(a.telefon).trim();
      if (neu.telefon && (neu.telefon.length > 40 || !/^[0-9 +\-\/().]+$/.test(neu.telefon) || !/[0-9]/.test(neu.telefon))) throw feldFehler("Bitte gib die Telefonnummer nur mit Ziffern und + - / ( ) . an.", "telefon");
    }
    z.website.angaben = neu;
    return A.klon(neu);
  });

  // ------------------------------------------------------------ Impressum und Datenschutzerklärung
  var VORLAGE = {
    impressum: {
      de: ["Impressum", "impressum", "Angaben gemäß § 5 DDG", "Kontakt", "Verantwortlich für den Inhalt nach § 18 Abs. 2 MStV"],
      en: ["Legal notice", "legal-notice", "Provider", "Contact", "Responsible for the content"],
      fr: ["Mentions légales", "mentions-legales", "Éditeur du site", "Contact", "Directeur de la publication"],
      es: ["Aviso legal", "aviso-legal", "Titular del sitio web", "Contacto", "Responsable del contenido"]
    },
    datenschutz: {
      de: ["Datenschutzerklärung", "datenschutz", "Verantwortlich", "Das Wichtigste in Kürze", "Publisher setzt keine Cookies und lädt nichts von fremden Servern."],
      en: ["Privacy policy", "privacy", "Controller", "In brief", "Publisher sets no cookies and loads nothing from other servers."],
      fr: ["Politique de confidentialité", "confidentialite", "Responsable du traitement", "L’essentiel", "Publisher ne dépose aucun cookie et ne charge rien depuis d’autres serveurs."],
      es: ["Política de privacidad", "privacidad", "Responsable", "Lo esencial", "Publisher no usa cookies ni carga nada de servidores ajenos."]
    }
  };
  function bloecke(art, v, x) {
    var wer = x.name + "\n" + x.anschrift, kontakt = (x.telefon ? x.telefon + "\n" : "") + x.email;
    var h2 = function (t) { return { art: "ueberschrift", text: t, daten: { ebene: 2 } }; }, p = function (t) { return { art: "absatz", text: t }; };
    return art === "impressum" ? [h2(v[2]), p(wer), h2(v[3]), p(kontakt), h2(v[4]), p(wer)]
      : [h2(v[2]), p(wer + "\n" + x.email), h2(v[3]), p(v[4])];
  }
  /** Die Rechtsseite `art` mit Platzhalter, nur als Entwurf (angaben::platzhalter_anlegen). */
  A.rechtsseite = function (z, art) {
    var v = art === "nutzungsbedingungen" ? ["Nutzungsbedingungen", "nutzungsbedingungen"] : VORLAGE[art].de;
    var t = A.befehlFn("text_anlegen")({ titel: v[0], bloecke: [{ art: "absatz", text: "Diese Angaben sind noch redaktionell einzufügen, passend zu dieser Website." }] }, z, A);
    var start = z.texte.find(function (x) { return x.startseite; });
    A.befehlFn("text_website_setzen")({ id: t.id, ort: "seite", adresse: v[1], startseite: start ? null : false }, z, A);
    var r = {}; r[art] = { seite: t.id };
    A.befehlFn("website_rahmen_setzen")(r, z, A);
    return { id: t.id, titel: v[0], slug: "/" + v[1] };
  };
  A.befehl("website_rechtsseite_anlegen", function (a, z) {
    if (a.art === "nutzungsbedingungen") return A.rechtsseite(z, a.art);
    if (!VORLAGE[a.art]) throw feldFehler("Unbekannte Art: impressum oder datenschutz.", "art");
    var x = angaben(z), f = fehlend(x);
    if (f.length) throw A.fehler("ungueltig", "Bitte trag zuerst Name, Anschrift und E-Mail in die Pflichtangaben ein.", { feld: "angaben", fehlend: f });
    var v = VORLAGE[a.art][(z.website || {}).sprache || "de"] || VORLAGE[a.art].de;
    // Steht dort eine Seite mit Platzhalter, füllt die Vorlage diese.
    var offen = A.befehlFn("website_lesen")({}, z, A).aufbau.rahmen[a.art];
    if (offen && offen.zustand === "platzhalter") {
      var alt = z.texte.find(function (y) { return y.id === offen.seite; });
      A.befehlFn("text_speichern")({ id: alt.id, revision: alt.revision, bloecke: bloecke(a.art, v, x) }, z, A);
      return { id: alt.id, titel: v[0], slug: "/" + alt.slug };
    }
    var t = A.befehlFn("text_anlegen")({ titel: v[0], bloecke: bloecke(a.art, v, x) }, z, A);
    var belegt = A.seiten(z).map(function (s) { return s.slug; }), slug = v[1], n = 2;
    while (belegt.indexOf("/" + slug) >= 0) slug = v[1] + "-" + n++;
    A.befehlFn("text_website_setzen")({ id: t.id, ort: "seite", adresse: slug, startseite: z.texte.some(function (y) { return y.startseite; }) ? null : false }, z, A);
    var r = {}; r[a.art] = { seite: t.id };
    A.befehlFn("website_rahmen_setzen")(r, z, A);
    return { id: t.id, titel: v[0], slug: "/" + slug };
  });

  // ------------------------------------------------------------ Kontaktformular
  function mitFormular(s) { return (s.bloecke || []).some(function (b) { return b.art === "kontaktformular"; }); }
  function kf(z) { var k = z.kontaktformular || (z.kontaktformular = {}); if (k.empfaenger === undefined) k.empfaenger = ""; return k; }
  function lesen(z) {
    var w = z.website || {}, alle = A.seiten(z);
    var seiten = alle.filter(mitFormular).sort(function (x, y) { return String(x.titel).localeCompare(String(y.titel), "de"); });
    return {
      empfaenger: kf(z).empfaenger, grenzen: { email: 254 },
      status: Object.assign(A.kontaktStatus ? A.kontaktStatus(z) : { webspace: false, bereit: false, annahme: false }, {
        datenschutzSeite: !!(((w.aufbau || {}).rahmen || {}).datenschutz) || alle.some(function (s) { return s.slug === "/datenschutz"; }) }),
      seiten: seiten.map(function (s) { return { id: s.id, titel: s.titel, slug: s.slug }; })
    };
  }
  A.befehl("website_kontaktformular_lesen", function (a, z) { return lesen(z); });
  A.befehl("website_kontaktformular_setzen", function (a, z) {
    if (a.empfaenger == null) throw feldFehler("Die Adresse fehlt.", "empfaenger");
    var e = String(a.empfaenger).trim();
    if (e && !adresse(e)) throw feldFehler("Bitte gib eine gültige E-Mail-Adresse an, z. B. redaktion@example.org.", "empfaenger");
    kf(z).empfaenger = e;
    return lesen(z);
  });

  // Ab Format 6 führt der Stand das Favicon (src/website.rs › veroeffentlichung_stand). Nur lesen:
  // Lesebefehle ändern den Zustand nie (00-kern.js › sichern).
  function favicon(z) { return JSON.stringify((z.website || {}).favicon || null); }
  var standLesen = A.befehlFn("website_veroeffentlichung");
  A.befehl("website_veroeffentlichung", function (a, z, A_) {
    var v = standLesen(a, z, A_), w = (z.website || {}).veroeffentlicht || {};
    if (v && w.stand && (w.favicon || "null") !== favicon(z)) v.aenderungen.push({ art: "favicon" });
    return v;
  });
  var standVeroeffentlichen = A.befehlFn("website_veroeffentlichen");
  A.befehl("website_veroeffentlichen", function (a, z, A_) {
    var f = favicon(z), r = standVeroeffentlichen(a, z, A_);
    z.website.veroeffentlicht.favicon = f;
    return r;
  });

  /** Der Baustein mit Bild (ab 0.1.7): nur Bilder der Bibliothek, Reihenfolge ja oder nein. */
  function bausteinePruefen(bl, z) {
    (bl || []).forEach(function (b) {
      if (b.art !== "kontaktformular") return;
      var d = b.daten || {};
      var falsch = function (text) { return A.fehler("ungueltig", text, { feld: "bloecke", block: b.id, art: "kontaktformular" }); };
      if (d.medien) {
        var x = (((z.medien || {}).dateien) || []).find(function (y) { return y.id === d.medien && !y.papierkorb; });
        if (!x || !/^image\//.test(x.typ)) throw falsch("Das Bild am Kontaktformular verweist auf keine hochgeladene Datei.");
      }
      if (d.alt != null && (typeof d.alt !== "string" || d.alt.trim().length > 300)) throw falsch("Der Alternativtext ist zu lang (höchstens 300 Zeichen).");
      if (d.bildZuerst != null && typeof d.bildZuerst !== "boolean") throw falsch("„Bild zuerst“ ist ja oder nein.");
    });
  }
  ["text_anlegen", "text_speichern"].forEach(function (n) {
    var alt = A.befehlFn(n);
    A.befehl(n, function (a, z, A_) { bausteinePruefen(a.bloecke, z); return alt(a, z, A_); });
  });
})();
