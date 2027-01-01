/* Attrappe: Website-Status eines Texts, öffentliche Fassung und Textverlauf (ab 0.3.0;
 * docs/TEXTE.md, Kern in src/inhalte/texte.rs, verlauf.rs, oeffentlich.rs).
 * Erfundene Beispieldaten.
 *
 * - Textkopf bekommt `status: {website, websiteRevision, onlineRevision, ausstehend}`. Der Status
 *   folgt aus Schalter, vorgemerkter Revision und letzter Veröffentlichung (`onlineRevision`,
 *   `warOnline`).
 * - text_veroeffentlichung_setzen {id, veroeffentlicht, revision?}: Vormerken geht direkt
 *   von jeder gespeicherten Revision (ENTWURF-0.9.0 §3.1).
 * - texte_liste {bereich: "website"} und text_oeffentliche_fassung_lesen aus der letzten
 *   Veröffentlichung; text_verlauf {id, letzte?} → {eintraege: [{id, zeit, art, revision, daten,
 *   revisionen?}], weitere}. „bearbeitet“ gibt es höchstens einmal je Text und Tag.
 * - Geplante Beiträge (ab 1.0.0, src/website/geplant.rs): text_veroeffentlichung_setzen nimmt
 *   `erscheintAm` (RFC 3339 mit Zeitzone, leer heißt „sofort“) für einen Text, der noch nie online
 *   war; er wird sein `veroeffentlichtAm`. Der Status heißt bis dahin „geplant“ (`erscheintAm`,
 *   `erscheintRevision`, `planbar`), die Liste der Website nennt ihn mit `erscheintAm`, und
 *   website_veroeffentlichung nennt `geplant: {anzahl, naechster}`. Zurückgezogen vor dem Zeitpunkt
 *   gilt sein Eintrag in der letzten Veröffentlichung nicht mehr.
 * - Ein Knopf zum Veröffentlichen (ab Etappe 1 von docs/VEREINFACHUNG.md, src/inhalte/texte.rs):
 *   Der Textkopf nennt den Wunsch (`ort`, `startseite`, `geplantAm`), den Ort der Website-Fassung
 *   (`websiteOrt`), `slug`, `zurueckgehalten` und `websiteAenderung` (neu, revision, ort,
 *   entfernen, zeitpunkt); text_website_setzen {id, ort?, adresse?, startseite?, erscheintAm?, versatzMinuten?}
 *   setzt den Wunsch wie der Kern (Adresse und Startseite einer Seite gelten sofort; die
 *   Startseite bleibt eine Seite, 409 `startseite`). website_veroeffentlichung nennt `texte` (die
 *   wartenden), und website_veroeffentlichen {zurueckhalten?} übernimmt jeden wartenden Text außer
 *   den zurückgehaltenen. Vormerken (text_veroeffentlichung_setzen) gleicht den Wunsch an.
 * - Gliederung (ab 1.0.0, docs/TEXTE.md): text_gliederung_setzen {id, gliederung: "oben" | "links" |
 *   null} gilt sofort (`gliederung`); Vormerken hält sie fest (`websiteGliederung`), eine andere Wahl
 *   ist wie beim Kern die Änderung „revision“.
 * - Seiten sind Texte (ab Etappe 2c): A.seiten(z) nennt die Seiten des Entwurfs wie
 *   website::seiten_laden (die Startseite zuerst, dann nach Anlage), mit `slug` „/“ oder „/<slug>“
 *   und dem Schutz des Texts. Die öffentliche Liste der Texte nennt nur Beiträge. */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  function fehler(c, t, d, s) { return A.fehler(c, t, d, s); }

  // ------------------------------------------------------------ Daten
  A.saat("textEreignisse", function (z) {
    if (z.frisch) return [];
    function e(text, art, stunden, rev, extra) { return Object.assign({ id: A.kennung("v"), textId: text, art: art, zeit: A.vorStunden(stunden), revision: rev, daten: {} }, extra || {}); }
    return [
      e("t-hitzetelefon", "angelegt", 48, 1), e("t-hitzetelefon", "bearbeitet", 8, 2, { revisionen: { von: 2, bis: 3, anzahl: 2 } })
    ];
  });

  var HITZETELEFON = [
    { id: "ht1", art: "absatz", text: "Ab Juni ist das Hitzetelefon des Quartiersbüros werktags erreichbar. Freiwillige rufen ältere Nachbarinnen und Nachbarn an, wenn es heiß wird.", daten: {} },
    { id: "ht2", art: "infokasten", text: "Montag bis Freitag, 9 bis 13 Uhr. Rückruf auch am Wochenende.", daten: {} },
    { id: "ht3", art: "abbildung", text: "Das Team des Quartiersbüros", daten: { medien: "m-karte", alt: "Karte des Quartiers" } }
  ];

  /** Website-Status für Texte ohne Angabe (auch wenn die Beispieltexte erst nach der Einrichtung
   *  kommen) und einmalig je Zustand der Text „Hitzetelefon im Quartier“. */
  function vorbereiten(z) {
    (z.texte || []).forEach(function (t) {
      if (t.veroeffentlicht && !t.websiteOrt) t.websiteOrt = "beitrag";
      if (t.ort === undefined) wunschWieFassung(t);
      // Ein geplanter Text, dessen Zeitpunkt vorbei ist und den die letzte Veröffentlichung
      // enthält, ist erschienen (wie geplant::erschienen_vermerken beim Bau).
      if (!t.warOnline && t.onlineRevision != null && t.veroeffentlichtAm && !spaeter(t.veroeffentlichtAm)) {
        t.warOnline = true;
      }
      if (t.statusBereit) return;
      t.statusBereit = true;
      if (t.veroeffentlicht) {
        t.websiteRevision = t.revision; t.onlineRevision = t.revision; t.warOnline = true; t.onlineOrt = t.websiteOrt;
      }
    });
    if (z.e030 || z.frisch) return;
    z.e030 = true;
    if (!(z.texte || []).some(function (t) { return t.id === "t-hitzetelefon"; })) {
      var v = [1, 2, 3].map(function (r) { return { revision: r, gespeichert: A.vorStunden(r === 1 ? 48 : r === 2 ? 8 : 6), woerter: 30, titel: "Hitzetelefon im Quartier", bloecke: A.klon(r === 1 ? HITZETELEFON.slice(0, 1) : HITZETELEFON) }; }).reverse();
      z.texte.push({ id: "t-hitzetelefon", titel: "Hitzetelefon im Quartier", beschreibung: "Ein Angebot für heiße Tage", kategorien: ["k-news"], revision: 3, erstellt: A.vorStunden(48), geaendert: A.vorStunden(6),
        veroeffentlicht: false, bloecke: A.klon(HITZETELEFON), versionen: v, statusBereit: true });
    }
  }
  function roh(z, id) { return (z.texte || []).find(function (x) { return x.id === id; }) || null; }
  function revisionVon(t, rev) { var v = (t.versionen || []).find(function (x) { return x.revision === rev; }); return v || (t.revision === rev ? { revision: rev, titel: t.titel, bloecke: t.bloecke } : null); }

  /** Liegt der Zeitpunkt in der Zukunft? */
  function spaeter(iso) { var d = iso ? Date.parse(iso) : NaN; return !isNaN(d) && d > Date.now(); }
  /** Wie Textstatus::ableiten: `am` ist der Zeitpunkt des Erscheinens (`veroeffentlichtAm`). Sichtbar
   *  ist die Revision der letzten Veröffentlichung erst, wenn der Text erschienen ist. */
  function websiteStatus(x, am) {
    var erschienen = !!x.warOnline || (!!am && !spaeter(am));
    var online = x.onlineRevision != null && erschienen ? x.onlineRevision : null, vor = x.veroeffentlicht ? (x.websiteRevision != null ? x.websiteRevision : x.revision) : null;
    var geplant = !!x.veroeffentlicht && !x.warOnline && spaeter(am), inVer = x.onlineRevision != null ? x.onlineRevision : null;
    var s = { website: geplant ? "geplant" : online != null ? "online" : x.veroeffentlicht ? "vorbereitet" : x.warOnline ? "zurueckgezogen" : "nicht_online",
      websiteRevision: vor, onlineRevision: online,
      ausstehend: geplant ? (inVer != null && vor != null && vor !== inVer ? "neue_revision" : null)
        : online != null ? (!x.veroeffentlicht ? "zurueckziehen" : vor !== online ? "neue_revision" : null) : null,
      planbar: !x.warOnline && online == null };
    if (geplant) { s.erscheintAm = am; if (inVer != null) s.erscheintRevision = inVer; }
    return s;
  }
  /** Der Wunsch folgt der Website-Fassung (wie nach dem Vormerken im Kern). */
  function wunschWieFassung(t) {
    t.ort = t.veroeffentlicht ? t.websiteOrt || "beitrag" : "hier"; t.startseite = !!t.startseite && t.ort === "seite"; t.zurueckgehalten = false;
    t.geplantAm = t.veroeffentlicht && t.ort === "beitrag" && !t.warOnline && spaeter(t.veroeffentlichtAm) ? t.veroeffentlichtAm : null;
    t.geplantVersatz = t.geplantAm ? t.veroeffentlichtVersatz || 0 : 0;
  }
  /** Wie website_aenderung im Kern: was „Veröffentlichen“ für den Text täte (neu, ort, revision,
   *  entfernen, zeitpunkt) oder null. */
  function websiteAenderung(t) {
    if (t.ort === undefined) wunschWieFassung(t);
    var auf = t.ort !== "hier", vor = !!t.veroeffentlicht;
    if (!auf) return vor ? "entfernen" : null;
    if (!vor) return "neu";
    if (t.websiteOrt !== t.ort) return "ort";
    if ((t.websiteRevision != null ? t.websiteRevision : t.revision) !== t.revision) return "revision";
    if ((t.websiteGliederung || null) !== (t.gliederung || null)) return "revision";
    var s = websiteStatus(t, t.veroeffentlichtAm), plan = spaeter(t.geplantAm) ? t.geplantAm : null;
    return s.planbar && plan !== (s.erscheintAm || null) ? "zeitpunkt" : null;
  }
  /** Die Texte, für die „Veröffentlichen“ etwas täte (website_veroeffentlichung › texte). */
  function wartendeTexte(z) {
    return (z.texte || []).map(function (t) {
      var ae = websiteAenderung(t);
      if (!ae) return null;
      var x = { textId: t.id, titel: t.titel, aenderung: ae, zurueckgehalten: !!t.zurueckgehalten };
      if (t.geplantAm && ae !== "entfernen" && websiteStatus(t, t.veroeffentlichtAm).planbar) x.erscheintAm = t.geplantAm;
      return x;
    }).filter(Boolean);
  }
  /** Vor der Veröffentlichung: jeden wartenden Text nach seinem Wunsch vormerken oder zurückziehen,
   *  außer den zurückgehaltenen (wie wuensche_uebernehmen im Kern). */
  function wuenscheUebernehmen(a, z, A_) {
    var zurueck = Array.isArray(a.zurueckhalten) ? a.zurueckhalten : [], setzen = A.befehlFn("text_veroeffentlichung_setzen");
    (z.texte || []).forEach(function (t) {
      if (!websiteAenderung(t)) return;
      if (zurueck.indexOf(t.id) >= 0) { t.zurueckgehalten = true; return; }
      // `versatzMinuten` des Veröffentlichens gilt für ein Datum von jetzt; ein geplanter Text behält
      // den Versatz seines Wunschs.
      var s = websiteStatus(t, t.veroeffentlichtAm), arg = { id: t.id, veroeffentlicht: t.ort !== "hier", versatzMinuten: a.versatzMinuten };
      if (t.ort === "beitrag" && s.planbar) { if (spaeter(t.geplantAm)) { arg.erscheintAm = t.geplantAm; arg.wunschVersatz = t.geplantVersatz || 0; } else if (s.erscheintAm) arg.erscheintAm = ""; }
      setzen(arg, z, A_);
    });
  }
  /** Wartet der Text auf seinen Zeitpunkt, obwohl die letzte Veröffentlichung ihn enthält? */
  function wartet(t) { return t.onlineRevision != null && !t.warOnline && spaeter(t.veroeffentlichtAm); }
  function ergaenzen(z, k) {
    if (!k || typeof k !== "object" || !k.id) return k;
    var t = roh(z, k.id);
    if (!t) return k;
    k.status = websiteStatus(t, t.veroeffentlichtAm);
    k.websiteAenderung = websiteAenderung(t);
    k.ort = t.ort; k.startseite = !!t.startseite; k.websiteOrt = t.veroeffentlicht ? t.websiteOrt || null : null;
    k.geplantAm = t.geplantAm || null; k.zurueckgehalten = !!t.zurueckgehalten;
    k.gliederung = t.gliederung || null; k.websiteGliederung = t.veroeffentlicht ? t.websiteGliederung || null : null;
    if (t.slug) k.slug = t.slug;
    return k;
  }
  ["texte_liste", "text_lesen", "text_anlegen", "text_speichern", "text_umbenennen", "text_duplizieren", "text_version_lesen"].forEach(function (n) {
    var alt = A.befehlFn(n);
    if (!alt) return;
    A.befehl(n, function (a, z) {
      vorbereiten(z);
      if (n === "texte_liste" && a.bereich === "website") return websiteListe(z);
      var w = alt(a, z);
      if (n === "text_anlegen" || n === "text_duplizieren") {
        // Ein neuer Text (auch die Kopie einer Seite) bleibt zunächst hier.
        Object.assign(roh(z, w.id), { statusBereit: true, ort: "hier", startseite: false, websiteOrt: null, geplantAm: null, zurueckgehalten: false });
        verlauf(z, w.id, "angelegt", 1);
      }
      if (n === "text_speichern" || n === "text_umbenennen") bearbeitet(z, a.id, w.revision);
      return Array.isArray(w) ? w.map(function (k) { return ergaenzen(z, k); }) : ergaenzen(z, w);
    });
  });

  // ------------------------------------------------------------ Verlauf
  function verlauf(z, text, art, revision, extra) {
    z.textEreignisse = z.textEreignisse || [];
    var e = Object.assign({ id: A.kennung("v"), textId: text, art: art, zeit: A.jetzt(), revision: revision, daten: {} }, extra || {});
    z.textEreignisse.push(e);
    return e;
  }
  /** Wie der Server: höchstens ein Eintrag „bearbeitet“ je Text und Tag; er nennt die Revisionen des Tages. */
  function bearbeitet(z, text, revision) {
    var heute = A.jetzt().slice(0, 10);
    var e = (z.textEreignisse || []).find(function (x) { return x.textId === text && x.art === "bearbeitet" && String(x.zeit).slice(0, 10) === heute; });
    if (e) { e.revisionen = { von: e.revisionen ? e.revisionen.von : e.revision, bis: revision, anzahl: (e.revisionen ? e.revisionen.anzahl : 1) + 1 }; return; }
    verlauf(z, text, "bearbeitet", revision, { revisionen: { von: revision, bis: revision, anzahl: 1 } });
  }
  A.textVerlauf = verlauf;
  A.befehl("text_verlauf", function (a, z) {
    vorbereiten(z);
    var t = roh(z, a.id);
    if (!t) throw fehler("nicht_gefunden", "Diesen Text gibt es nicht (mehr).");
    var alle = (z.textEreignisse || []).filter(function (e) { return e.textId === t.id; }).sort(function (x, y) { return x.zeit < y.zeit ? -1 : 1; });
    var l = alle, weitere = false;
    if (a.letzte && l.length > a.letzte) { weitere = true; l = l.slice(l.length - a.letzte); }
    return { eintraege: l.map(function (e) {
      var x = { id: e.id, zeit: e.zeit, art: e.art, revision: e.revision, daten: e.daten || {} };
      if (e.revisionen) x.revisionen = e.revisionen;
      return x;
    }), weitere: weitere };
  });

  // ------------------------------------------------------------ Vormerken
  var setzen0 = A.befehlFn("text_veroeffentlichung_setzen");
  /** „Erscheint am“ wie Erscheinen::aus und pruefen im Kern: fehlt es, bleibt alles (undefined);
   *  leer heißt „sofort“ (""); sonst RFC 3339 mit Zeitzone, in der Zukunft, höchstens 366 Tage
   *  voraus. Nur beim Vormerken. */
  function erscheinen(a) {
    if (a.erscheintAm == null) return undefined;
    var s = String(a.erscheintAm).trim();
    function f(text) { return fehler("ungueltig", text, { feld: "erscheintAm" }); }
    var d = /^\d{4}-\d\d-\d\d[Tt]\d\d:\d\d:\d\d(\.\d+)?([Zz]|[+-]\d\d:\d\d)$/.test(s) ? Date.parse(s) : NaN;
    if (s && isNaN(d)) throw f("Gib den Zeitpunkt mit Datum, Uhrzeit und Zeitzone an (RFC 3339, etwa 2027-03-01T09:00:00+01:00).");
    if (!a.veroeffentlicht) throw f("„Erscheint am“ gibt es nur beim Vormerken.");
    if (!s) return "";
    if (d <= Date.now()) throw f("Dieser Zeitpunkt liegt in der Vergangenheit. Wähle einen späteren oder lass das Feld leer, dann erscheint der Text mit der nächsten Veröffentlichung.");
    if (d > Date.now() + 366 * 864e5) throw f("Planen lässt sich höchstens ein Jahr im Voraus.");
    return new Date(d).toISOString();
  }
  A.erscheinen = erscheinen;
  /** Wie texte::versatz_aus im Kern: `versatzMinuten` ist der Versatz der Ortszeit zur UTC in Minuten
   *  (östlich positiv, 60 für MEZ), eine ganze Zahl von -720 bis 840; fehlt er, undefined. In dieser
   *  Ortszeit zeigt die Website das Datum eines Beitrags. */
  function versatz(a) {
    var v = a.versatzMinuten;
    if (v == null) return undefined;
    if (typeof v !== "number" || Math.floor(v) !== v || v < -720 || v > 840) throw fehler("ungueltig", "Der Versatz zur UTC liegt zwischen -720 und 840 Minuten.", { feld: "versatzMinuten" });
    return v;
  }
  /** Der Versatz zu „Erscheint am“: `versatzMinuten`, sonst der, mit dem der Zeitpunkt geschrieben ist
   *  (`+01:00` ist 60, `Z` ist 0; außerhalb der Grenzen 0), wie Erscheinen::aus im Kern. */
  function versatzZu(a) {
    var v = versatz(a);
    if (v !== undefined) return v;
    var m = /([+-])(\d\d):(\d\d)$/.exec(String(a.erscheintAm || "").trim());
    var aus = m ? (m[1] === "-" ? -1 : 1) * (Number(m[2]) * 60 + Number(m[3])) : 0;
    return aus < -720 || aus > 840 ? 0 : aus;
  }
  A.befehl("text_veroeffentlichung_setzen", function (a, z) {
    vorbereiten(z);
    var t = roh(z, a.id);
    var plan = erscheinen(a);
    var geplant = !!t && spaeter(t.veroeffentlichtAm), planbar = !!t && websiteStatus(t, t.veroeffentlichtAm).planbar;
    if (t && plan && !planbar) throw fehler("konflikt", "Dieser Text war schon auf der Website; sein Datum steht fest. „Erscheint am“ gibt es nur für Texte, die noch nie online waren.");
    // „Sofort“ ändert nur einen geplanten Zeitpunkt; sonst bleibt der des ersten Vormerkens.
    var neuAm = plan ? plan : plan === "" && geplant ? A.jetzt() : null;
    if (t && a.veroeffentlicht) {
      var ziel = a.revision || t.revision, ortZiel = t.ort === "seite" ? "seite" : "beitrag";
      var vorher = t.veroeffentlicht ? t.websiteRevision : null;
      var planAendert = !!neuAm && neuAm !== t.veroeffentlichtAm;
      if (t.veroeffentlicht && vorher === ziel && !planAendert && t.websiteOrt === ortZiel && (t.websiteGliederung || null) === (t.gliederung || null)) return ergaenzen(z, A.textKopf(t, z));
      if (!(t.versionen || []).some(function (v) { return v.revision === ziel; }) && ziel !== t.revision) throw fehler("nicht_gefunden", "Diese Version des Texts gibt es nicht (mehr).", { feld: "revision" });
      var war = t.veroeffentlicht, am = t.veroeffentlichtAm; t.veroeffentlicht = false;
      var w = setzen0(Object.assign({}, a, { veroeffentlicht: true }), z);
      if (war && am) { t.veroeffentlichtAm = am; w.veroeffentlichtAm = am; }
      if (neuAm) { t.veroeffentlichtAm = neuAm; w.veroeffentlichtAm = neuAm; }
      t.websiteRevision = ziel; t.websiteOrt = ortZiel; t.websiteGliederung = t.gliederung || null;
      var daten = { aktion: "vormerken", vorher: vorher };
      if (plan) daten.erscheintAm = plan;
      if (vorher !== ziel || !war || planAendert) verlauf(z, t.id, "website_vorgemerkt", ziel, { daten: daten });
      return ergaenzen(z, w);
    }
    var war2 = t && t.veroeffentlicht;
    var w2 = setzen0(a, z);
    if (t && war2 && !a.veroeffentlicht) { t.websiteRevision = null; t.websiteOrt = null; t.websiteGliederung = null; verlauf(z, t.id, "website_vorgemerkt", null, { daten: { aktion: "zurueckziehen" } }); }
    // Vor dem Zeitpunkt zurückgezogen: Der Eintrag in der letzten Veröffentlichung gilt nicht mehr.
    if (t && !a.veroeffentlicht && geplant && planbar) t.onlineRevision = null;
    return ergaenzen(z, w2);
  });
  A.befehl("text_gliederung_setzen", function (a, z) {
    vorbereiten(z);
    var t = roh(z, a.id);
    if (!t) throw fehler("nicht_gefunden", "Diesen Text gibt es nicht (mehr).");
    var g = a.gliederung == null ? null : String(a.gliederung);
    if (g !== null && g !== "oben" && g !== "links") throw fehler("ungueltig", "Die Gliederung steht oben, links oder gar nicht.", { feld: "gliederung" });
    t.gliederung = g;
    var k = A.befehlFn("text_lesen")({ id: t.id }, z, A);
    delete k.bloecke; delete k.angaben;
    return k;
  });
  // Vormerken gleicht den Wunsch an: Danach wartet für diesen Text nichts. Der Wunsch geht durch
  // dieselben Prüfungen wie text_website_setzen (texte::vormerken im Kern): Die Startseite lässt sich
  // nicht zurückziehen, und eine zurückgezogene Seite bekommt unter den übrigen Texten eine freie
  // Adresse.
  var setzen1 = A.befehlFn("text_veroeffentlichung_setzen");
  A.befehl("text_veroeffentlichung_setzen", function (a, z, A_) {
    vorbereiten(z);
    var t = roh(z, a.id), zurueck = !!t && !a.veroeffentlicht && a.erscheintAm == null;
    var v = versatz(a);
    if (zurueck && t.startseite) throw A.startseiteBleibt();
    var seiteGeht = zurueck && t.ort === "seite", hatte = !!t && !!t.veroeffentlichtAm, geplantVorher = !!t && spaeter(t.veroeffentlichtAm);
    var w = setzen1(a, z, A_);
    if (t) {
      if (seiteGeht) t.slug = vergeben(z, slugVon(t), t.id, false);
      // Der Versatz gehört zum Datum: der des Plans, sonst der dieses Aufrufs für ein Datum von jetzt.
      if (a.veroeffentlicht && a.erscheintAm) t.veroeffentlichtVersatz = a.wunschVersatz != null ? a.wunschVersatz : versatzZu(a);
      else if (a.veroeffentlicht && (!hatte || (a.erscheintAm === "" && geplantVorher))) t.veroeffentlichtVersatz = v || 0;
      else if (!t.veroeffentlichtAm) t.veroeffentlichtVersatz = 0;
      wunschWieFassung(t); ergaenzen(z, w);
      if (w && typeof w === "object" && seiteGeht) w.slug = t.slug;
    }
    return w;
  });
  var ORTE = ["hier", "seite", "beitrag"];
  var RESERVIERT = ["beitraege", "kategorie", "tag", "medien", "theme", "admin", "api", "setup", "gesund", "de", "en", "fr", "es", "seite", "suche", "einbettung"];
  function slugAus(x) { return String(x).toLowerCase().replace(/ä/g, "ae").replace(/ö/g, "oe").replace(/ü/g, "ue").replace(/ß/g, "ss").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, ""); }
  function slugVon(t) { return t.slug || slugAus(t.titel); }
  /** Wie website::seitenadresse_pruefen: ohne „/“, nicht leer, nicht reserviert. */
  function seitenadresse(roh) {
    var s = slugAus(String(roh).trim().replace(/^\/+|\/+$/g, ""));
    if (!s) throw fehler("ungueltig", "Diese Adresse ist nicht möglich. Bitte verwende Buchstaben, Ziffern oder Bindestriche.", { feld: "adresse" });
    if (RESERVIERT.indexOf(s) >= 0) throw fehler("ungueltig", "Die Adresse „/" + s + "“ ist für Publisher reserviert.", { feld: "adresse" });
    return s;
  }
  /** Wie texte::adresse_vergeben: Seiten und alle anderen Texte haben getrennte Adressräume. */
  function vergeben(z, basis, ausser, seite) {
    var belegt = (z.texte || []).filter(function (x) { return x.id !== ausser && (x.ort === "seite") === seite; }).map(slugVon).concat(seite ? RESERVIERT : []);
    var s = basis, n = 2;
    while (belegt.indexOf(s) >= 0) s = basis + "-" + n++;
    return s;
  }
  A.befehl("text_website_setzen", function (a, z) {
    vorbereiten(z);
    var t = roh(z, a.id);
    if (!t) throw fehler("nicht_gefunden", "Diesen Text gibt es nicht (mehr).");
    var ort = a.ort == null ? t.ort : a.ort;
    if (ORTE.indexOf(ort) < 0) throw fehler("ungueltig", "Unbekannter Ort. Möglich sind „hier“, „seite“ und „beitrag“.");
    var seite = ort === "seite";
    if (t.startseite && (!seite || a.startseite === false)) throw A.startseiteBleibt();
    var plan = erscheinen(Object.assign({}, a, { veroeffentlicht: true }));
    var planVersatz = plan ? versatzZu(a) : undefined;
    if (plan && ort !== "beitrag") throw fehler("ungueltig", "„Erscheint am“ gibt es nur für Beiträge im Blog.", { feld: "erscheintAm" });
    if (plan && !websiteStatus(t, t.veroeffentlichtAm).planbar) throw fehler("konflikt", "Dieser Text war schon auf der Website; sein Datum steht fest. „Erscheint am“ gibt es nur für Texte, die noch nie online waren.");
    var slug = slugVon(t);
    if (a.adresse != null) {
      if (!seite) throw fehler("ungueltig", "Eine eigene Adresse haben nur Seiten der Website.");
      slug = seitenadresse(a.adresse);
      if (vergeben(z, slug, t.id, true) !== slug) throw fehler("ungueltig", "Die Adresse „/" + slug + "“ hat schon eine andere Seite.", { feld: "adresse" });
    } else if (seite !== (t.ort === "seite")) slug = vergeben(z, slug, t.id, seite);
    // Die erste Seite einer Website ohne Startseite wird es von selbst.
    var erste = seite && t.ort !== "seite" && a.startseite == null && !z.texte.some(function (x) { return x.startseite; });
    var start = seite && (erste || (a.startseite == null ? !!t.startseite : !!a.startseite));
    if (start && !t.startseite) z.texte.forEach(function (x) { x.startseite = false; });
    t.ort = ort; t.slug = slug; t.startseite = start;
    t.geplantAm = ort !== "beitrag" ? null : plan === undefined ? t.geplantAm || null : plan || null;
    t.geplantVersatz = !t.geplantAm ? 0 : planVersatz !== undefined ? planVersatz : t.geplantVersatz || 0;
    return ergaenzen(z, A.textKopf(t, z));
  });
  A.startseiteBleibt = function () { return fehler("konflikt", "Das ist die Startseite der Website. Mache zuerst eine andere Seite zur Startseite, oder lösche sie unter Website › Seiten.", { grund: "startseite" }); };

  /** Die Seiten des Entwurfs (wie website::seiten_laden), mit ihren Blöcken für die Attrappe. */
  A.seiten = function (z) {
    return (z.texte || []).map(function (t, i) { return [t, i]; }).filter(function (x) { return x[0].ort === "seite"; })
      .sort(function (x, y) { return (y[0].startseite ? 1 : 0) - (x[0].startseite ? 1 : 0) || (x[0].erstellt < y[0].erstellt ? -1 : x[0].erstellt > y[0].erstellt ? 1 : x[1] - y[1]); })
      .map(function (x) {
        var t = x[0], s = t.websiteSchutz;
        return { id: t.id, titel: t.titel, slug: t.startseite ? "/" : "/" + slugVon(t), beschreibung: t.beschreibung || "", revision: t.revision, startseite: !!t.startseite,
          schutz: { aktiv: !!s, gesetzt: !!s && !s.neuSetzen, neuSetzen: !!(s && s.neuSetzen) }, bloecke: t.bloecke || [] };
      });
  };

  // ------------------------------------------------------------ Öffentliche Fassung
  function websiteText(z, t) {
    var v = revisionVon(t, t.onlineRevision) || { titel: t.titel, bloecke: t.bloecke };
    var kats = (z.kategorien || []).filter(function (x) { return (t.kategorien || []).indexOf(x.id) >= 0; }).map(function (x) { return x.name; });
    var seite = t.onlineOrt === "seite", adresse = seite ? (t.startseite ? "/" : "/" + slugVon(t)) : "/beitraege/" + slugVon(t);
    return { id: t.id, art: seite ? "website_seite" : "website_beitrag", titel: v.titel, beschreibung: t.beschreibung || "", slug: slugVon(t), adresse: adresse, veroeffentlichtAm: t.veroeffentlichtAm || t.geaendert,
      kategorien: kats, sprache: (z.website && z.website.sprache) || "de", revision: t.onlineRevision, bloecke: v.bloecke };
  }
  /** Wie oeffentlich::liste: Ein wartender Text nennt `erscheintAm` (auch als Datum) und steht vorn. */
  function mitZeitpunkt(t, x) {
    if (wartet(t)) { x.erscheintAm = t.veroeffentlichtAm; x.veroeffentlichtAm = t.veroeffentlichtAm; }
    return x;
  }
  function websiteListe(z) {
    vorbereiten(z);
    var l = (z.texte || []).filter(function (t) { return t.onlineRevision != null && t.onlineOrt !== "seite"; });
    return l.filter(wartet).concat(l.filter(function (t) { return !wartet(t); })).map(function (t) { var x = mitZeitpunkt(t, websiteText(z, t)); delete x.bloecke; return x; });
  }
  A.befehl("text_oeffentliche_fassung_lesen", function (a, z) {
    vorbereiten(z);
    var t = roh(z, a.id);
    if (!t || t.onlineRevision == null) throw fehler("nicht_gefunden", "Diesen Text gibt es auf der Website nicht (mehr).");
    var x = mitZeitpunkt(t, websiteText(z, t));
    x.bloecke = (x.bloecke || []).map(function (b) { var k = A.klon(b); if (k.daten && k.daten.medien) { delete k.daten.medien; k.daten.oeffentlich = { platzhalter: true }; } return k; });
    x.angaben = [];
    return x;
  });

  // ------------------------------------------------------------ Später geladene Bereiche
  // Website (50–55) registriert ihre Befehle nach dieser Datei; erweitert wird deshalb erst, wenn
  // alle Teile der Attrappe geladen sind (vor dem Start des Rahmens).
  window.addEventListener("DOMContentLoaded", function () {
    // Wiederherstellen (website_stand_wiederherstellen) zieht die Texte ebenso nach.
    ["website_veroeffentlichen", "website_stand_wiederherstellen"].forEach(function (name) {
      var veroeff = A.befehlFn(name);
      if (veroeff) A.befehl(name, function (a, z, A_) {
        vorbereiten(z);
        var vorher = {};
        (z.texte || []).forEach(function (t) { vorher[t.id] = t.onlineRevision; });
        var w = veroeff(a, z, A_);
        (z.texte || []).forEach(function (t) {
          var neu = t.veroeffentlicht ? (t.websiteRevision || t.revision) : null;
          t.onlineRevision = neu; t.onlineOrt = neu != null ? t.websiteOrt || "beitrag" : null;
          // Ein geplanter Text ist erst zu seinem Zeitpunkt erschienen (vorbereiten zieht nach).
          if (neu != null && !spaeter(t.veroeffentlichtAm)) t.warOnline = true;
          if (neu != null && vorher[t.id] !== neu) verlauf(z, t.id, "website_veroeffentlicht", neu);
          if (neu == null && vorher[t.id] != null) verlauf(z, t.id, "website_zurueckgezogen", vorher[t.id]);
        });
        // Ab 0.19.0: Texte im Papierkorb gehen mit der Veröffentlichung von der Website (wie der Server).
        (z.papierkorb || []).forEach(function (e) {
          var t = e.text;
          if (t.onlineRevision != null) verlauf(z, t.id, "website_zurueckgezogen", t.onlineRevision);
          t.onlineRevision = null;
        });
        return w;
      });
    });
    // Geplante Beiträge im Stand der Veröffentlichung (wie website::veroeffentlichung_stand): Ein
    // neuer Text nennt seinen Zeitpunkt, `geplant` den nächsten; `inVeroeffentlichung`, wenn die
    // letzte Veröffentlichung ihn schon enthält.
    function mitGeplant(z, w) {
      if (!w || typeof w !== "object") return w;
      var l = (z.texte || []).filter(function (t) { return t.veroeffentlicht && spaeter(t.veroeffentlichtAm); })
        .sort(function (x, y) { return Date.parse(x.veroeffentlichtAm) - Date.parse(y.veroeffentlichtAm); });
      (w.aenderungen || []).forEach(function (g) {
        if (g.art !== "texte" || !Array.isArray(g.texte)) return;
        g.texte.forEach(function (x) {
          var t = x.aenderung === "neu" ? l.find(function (y) { return y.id === x.textId; }) : null;
          if (t) x.erscheintAm = t.veroeffentlichtAm;
        });
      });
      var n = l[0];
      w.geplant = { anzahl: l.length, naechster: n ? { id: n.id, titel: n.titel, erscheintAm: n.veroeffentlichtAm, inVeroeffentlichung: wartet(n) } : null };
      return w;
    }
    ["website_veroeffentlichung", "website_veroeffentlichen", "website_stand_wiederherstellen"].forEach(function (n) {
      var alt = A.befehlFn(n);
      if (alt) A.befehl(n, function (a, z, A_) {
        vorbereiten(z);
        if (n === "website_veroeffentlichen") { versatz(a); wuenscheUebernehmen(a, z, A_); }
        var w = mitGeplant(z, alt(a, z, A_));
        if (w && typeof w === "object") w.texte = wartendeTexte(z);
        return w;
      });
    });
  });
})();
