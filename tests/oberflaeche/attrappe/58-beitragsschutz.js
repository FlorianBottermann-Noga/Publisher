/* Attrappe: passwortgeschützte Beiträge (ab 0.4.0, src/inhalte/beitragsschutz.rs).
 * - text_website_schutz_setzen {id, passwort? | entfernen?, kurzZeigen?}: ein unbekannter Text ist
 *   404, das Passwort hat 12 bis 1024 Zeichen (ab 1.0.0, E12; 422 mit details.feld = "passwort").
 *   Gespeichert wird wie beim Kern nie das Passwort, hier nur ein Zähler je neuem Passwort (`stand`,
 *   statt des Schlüssels).
 * - Jeder Textkopf trägt `websiteSchutz: {kurzZeigen, neuSetzen?} | null`. `neuSetzen` (Schutz aus
 *   einer früheren Fassung) setzt nur ein Test (testAendern); ein neues Passwort beendet ihn.
 * - website_veroeffentlichung nennt schutz_neu, schutz_geaendert, schutz_entfernt und schutz_kurz
 *   unter den Texten, website_veroeffentlichen übernimmt den Stand. Wie der Kern verweigert es die
 *   Veröffentlichung, solange ein veröffentlichter Text `neuSetzen` trägt (409, grund
 *   „passwort_neu_setzen“). */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  function roh(z, id) { return (z.texte || []).find(function (x) { return x.id === id; }); }
  function kopfSchutz(t) {
    if (!t || !t.websiteSchutz) return null;
    var k = { kurzZeigen: !!t.websiteSchutz.kurzZeigen };
    if (t.websiteSchutz.neuSetzen) k.neuSetzen = true;
    return k;
  }
  function ergaenzen(z, x) {
    if (Array.isArray(x)) { x.forEach(function (k) { ergaenzen(z, k); }); return x; }
    if (x && typeof x === "object" && x.id && roh(z, x.id)) x.websiteSchutz = kopfSchutz(roh(z, x.id));
    return x;
  }
  ["texte_liste", "text_lesen", "text_speichern", "text_umbenennen", "text_veroeffentlichung_setzen", "text_oeffentliche_fassung_lesen"].forEach(function (n) {
    var alt = A.befehlFn(n);
    if (!alt) return;
    A.befehl(n, function (a, z, A_) { return ergaenzen(z, alt(a, z, A_)); });
  });

  A.befehl("text_website_schutz_setzen", function (a, z, A_) {
    var t = roh(z, a.id);
    if (!t) throw A.fehler("nicht_gefunden", "Diesen Text gibt es nicht (mehr).");
    if (a.entfernen && (a.passwort != null || a.kurzZeigen === true)) throw A.fehler("ungueltig", "Entweder ein neues Passwort oder den Schutz entfernen, nicht beides.");
    var alt = t.websiteSchutz || null;
    if (a.passwort != null) {
      var n = Array.from(String(a.passwort)).length;
      if (n < 12 || !String(a.passwort).trim()) throw A.fehler("ungueltig", "Das Passwort braucht mindestens 12 Zeichen.", { feld: "passwort" });
      if (n > 1024) throw A.fehler("ungueltig", "Das Passwort darf höchstens 1024 Zeichen lang sein.", { feld: "passwort" });
      // Ein neues Passwort beendet auch einen Schutz aus einer früheren Fassung (`neuSetzen`).
      t.websiteSchutz = { stand: ((alt && alt.stand) || 0) + 1, kurzZeigen: a.kurzZeigen != null ? !!a.kurzZeigen : !!(alt && alt.kurzZeigen) };
    } else if (a.entfernen) {
      t.websiteSchutz = null;
    } else if (a.kurzZeigen != null) {
      if (!alt) throw A.fehler("ungueltig", "Bitte gib zuerst ein Passwort an.", { feld: "passwort" });
      t.websiteSchutz = { stand: alt.stand, kurzZeigen: !!a.kurzZeigen };
    } else {
      throw A.fehler("ungueltig", "Bitte gib ein Passwort an.", { feld: "passwort" });
    }
    var k = A.befehlFn("text_lesen")({ id: t.id }, z, A_);
    delete k.bloecke;
    return ergaenzen(z, k);
  });

  // Website › Veröffentlichen: was sich am Schutz veröffentlichter Texte geändert hat.
  function schutzStand(z) {
    var s = {};
    (z.texte || []).filter(function (t) { return t.veroeffentlicht && t.websiteSchutz; }).forEach(function (t) { s[t.id] = { stand: t.websiteSchutz.stand, kurz: !!t.websiteSchutz.kurzZeigen }; });
    return s;
  }
  function veroeffentlicht(z) {
    var w = z.website;
    // Die Beispieldaten haben keinen geschützten Beitrag: Veröffentlicht ist anfangs keiner.
    if (!w.schutzVeroeffentlicht) w.schutzVeroeffentlicht = {};
    return w.schutzVeroeffentlicht;
  }
  function mitSchutz(z, r) {
    if (!r || !Array.isArray(r.aenderungen)) return r;
    var alt = veroeffentlicht(z), neu = schutzStand(z), tx = [];
    (z.texte || []).filter(function (t) { return t.veroeffentlicht; }).forEach(function (t) {
      var a = alt[t.id], b = neu[t.id], art = null;
      if (!a && b) art = "schutz_neu"; else if (a && !b) art = "schutz_entfernt";
      else if (a && b && a.stand !== b.stand) art = "schutz_geaendert"; else if (a && b && a.kurz !== b.kurz) art = "schutz_kurz";
      if (art) tx.push({ textId: t.id, titel: t.titel, aenderung: art });
    });
    if (!tx.length) return r;
    var e = r.aenderungen.find(function (x) { return x.art === "texte"; });
    if (e) e.texte = (e.texte || []).concat(tx); else r.aenderungen.push({ art: "texte", texte: tx });
    return r;
  }
  var stand0 = A.befehlFn("website_veroeffentlichung");
  if (stand0) A.befehl("website_veroeffentlichung", function (a, z, A_) { return mitSchutz(z, stand0(a, z, A_)); });
  var veroeff0 = A.befehlFn("website_veroeffentlichen");
  if (veroeff0) A.befehl("website_veroeffentlichen", function (a, z, A_) {
    // Wie website::vorab_pruefen im Kern, vor dem Übernehmen der Wünsche: was danach auf der Website
    // stünde (der Wunsch jedes Texts, für die zurückgehaltenen ihre Website-Fassung).
    var zurueck = Array.isArray(a.zurueckhalten) ? a.zurueckhalten : [];
    var fehlt = (z.texte || []).filter(function (t) {
      var auf = zurueck.indexOf(t.id) >= 0 || t.ort === undefined ? t.veroeffentlicht : t.ort !== "hier";
      return auf && t.websiteSchutz && t.websiteSchutz.neuSetzen;
    });
    if (fehlt.length) throw A.fehler("konflikt", (fehlt.length === 1 ? "Ein Inhalt ist" : "Diese Inhalte sind") + " geschützt, aber ohne gültiges Passwort: " + fehlt.map(function (t) { return "„" + t.titel + "“"; }).join(", ") + ". Geschützte Inhalte gehen nur verschlüsselt hinaus; dazu braucht jeder ein Passwort, das in dieser Fassung auf diesem Rechner gesetzt wurde. Setze es neu und veröffentliche dann.", { grund: "passwort_neu_setzen" }, 409);
    var r = veroeff0(a, z, A_);
    z.website.schutzVeroeffentlicht = schutzStand(z);
    return r;
  });
})();
