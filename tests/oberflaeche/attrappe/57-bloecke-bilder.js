/* Attrappe: neue Blöcke und Angaben (ab 0.1.7), Formen wie src/inhalte/bloecke.rs.
 *   einbettung_pruefen {adresse} → {adresse, anbieter, name, video}; sonst 422 `ungueltig`
 *     (dieselbe Positivliste wie der Kern: YouTube über youtube-nocookie.com, Vimeo mit dnt=1,
 *     Spotify, Einbettungscode von Bandcamp; vereinfacht, aber genauso streng bei Hosts,
 *     Schemata, `@` und Zeichen außerhalb von ASCII)
 *   text_lesen/text_anlegen/text_speichern/text_version_lesen mit `angaben`
 *     ([{bezeichnung, wert}], Teil der Revision); Blöcke: Einbettungen nur mit fester Adresse */
(function () {
  "use strict";
  var A = window.__PUBLISHER_ATTRAPPE__;
  var fehler = A.fehler;
  var ABGELEHNT = "Diese Adresse lässt sich nicht einbetten. Möglich sind Videos von YouTube und Vimeo, Titel, Alben und Playlists von Spotify sowie der Einbettungscode von Bandcamp.";

  // ------------------------------------------------------------ Einbettung (Positivliste)
  function normalisieren(roh) {
    var s = String(roh || "").trim();
    var code = /^<iframe[^>]*\ssrc=(["'])([^"']*)\1/i.exec(s);
    if (code) s = code[2].replace(/&amp;/g, "&");
    if (!s || s.length > 2000 || !/^[\x21-\x7e]+$/.test(s) || s.indexOf("\\") >= 0) return null;
    var m = /^https?:\/\/([^/?#]*)([^?#]*)(\?[^#]*)?/i.exec(s);
    if (!m) return null;
    var host = m[1].toLowerCase(), pfad = m[2] || "", q = (m[3] || "").slice(1);
    if (!host || /[@:%]/.test(host) || /\.$/.test(host) || pfad.indexOf("%") >= 0 || pfad.indexOf("..") >= 0) return null;
    var teile = pfad.split("/").filter(Boolean);
    function p(n) { var x = q.split("&").map(function (y) { return y.split("="); }).find(function (y) { return y[0] === n; }); return x ? x[1] || "" : null; }
    var yid = /^[A-Za-z0-9_-]{11}$/;
    if (["youtube.com", "www.youtube.com", "m.youtube.com", "youtube-nocookie.com", "www.youtube-nocookie.com", "youtu.be"].indexOf(host) >= 0) {
      var id = host === "youtu.be" ? (teile.length === 1 ? teile[0] : null) : teile[0] === "watch" && teile.length === 1 ? p("v") : teile.length === 2 && ["embed", "shorts", "live", "v"].indexOf(teile[0]) >= 0 ? teile[1] : null;
      if (!id || !yid.test(id)) return null;
      var st = parseInt(p("start") || p("t") || "", 10);
      return { adresse: "https://www.youtube-nocookie.com/embed/" + id + (st > 0 ? "?start=" + st : ""), anbieter: "youtube", name: "YouTube", video: true };
    }
    if (["vimeo.com", "www.vimeo.com", "player.vimeo.com"].indexOf(host) >= 0) {
      var vid = host === "player.vimeo.com" ? (teile[0] === "video" && teile.length === 2 ? teile[1] : null) : teile[0];
      if (!vid || !/^\d{1,12}$/.test(vid)) return null;
      var hash = host !== "player.vimeo.com" && teile.length === 2 ? teile[1] : p("h");
      if (hash != null && !/^[0-9a-f]{6,20}$/i.test(hash)) return null;
      return { adresse: "https://player.vimeo.com/video/" + vid + (hash ? "?h=" + hash.toLowerCase() + "&dnt=1" : "?dnt=1"), anbieter: "vimeo", name: "Vimeo", video: true };
    }
    if (host === "open.spotify.com") {
      if (/^intl-[a-z]{2}$/.test(teile[0] || "")) teile.shift();
      if (teile[0] === "embed") teile.shift();
      if (teile.length !== 2 || ["track", "album", "playlist", "episode", "show", "artist"].indexOf(teile[0]) < 0 || !/^[A-Za-z0-9]{22}$/.test(teile[1])) return null;
      return { adresse: "https://open.spotify.com/embed/" + teile[0] + "/" + teile[1], anbieter: "spotify", name: "Spotify", video: false };
    }
    if ((host === "bandcamp.com" || host === "www.bandcamp.com") && (teile[0] || "").toLowerCase() === "embeddedplayer" && !q) {
      var album = null, track = null;
      for (var i = 1; i < teile.length; i++) {
        var kv = teile[i].split("=");
        if (kv[0] === "album" && /^\d{1,12}$/.test(kv[1])) album = kv[1];
        else if (kv[0] === "track" && /^\d{1,12}$/.test(kv[1])) track = kv[1];
        else if (!/^(size=(large|small)|tracklist=(true|false)|artwork=(small|none|big)|bgcol=[0-9a-f]{6}|linkcol=[0-9a-f]{6}|transparent=true|minimal=true|v=\d{1,2})$/i.test(teile[i])) return null;
      }
      if (!album && !track) return null;
      return { adresse: "https://bandcamp.com/EmbeddedPlayer/" + (album ? "album=" + album + "/" : "") + (track ? "track=" + track + "/" : "") + "size=large/", anbieter: "bandcamp", name: "Bandcamp", video: false };
    }
    return null;
  }
  A.einbettung = normalisieren;

  A.befehl("einbettung_pruefen", function (a) {
    var e = normalisieren(a.adresse);
    if (!e) throw fehler("ungueltig", ABGELEHNT, { feld: "adresse" });
    return e;
  });

  /** Wie der Server beim Speichern: Einbettungen nur in fester Form, Links nur https/http/intern (Knöpfe auch mailto). */
  function bloeckePruefen(bl) {
    (bl || []).forEach(function (b) {
      var d = b.daten || {};
      if (b.art === "einbettung" && d.adresse) {
        var e = normalisieren(d.adresse);
        if (!e) throw fehler("ungueltig", ABGELEHNT, { feld: "bloecke", block: b.id, art: "einbettung" });
        d.adresse = e.adresse;
      }
      if (b.art === "links") (d.links || []).forEach(function (l) {
        var s = String(l.adresse || "").trim();
        if (s && !(/^https?:\/\/[A-Za-z0-9.-]+(:\d{1,5})?([/?#][^\s\\]*)?$/.test(s) || (/^\/[^\s\\]*$/.test(s) && s.split(/[?#]/)[0].indexOf("//") < 0))) {
          throw fehler("ungueltig", "Diese Adresse ist nicht möglich. Erlaubt sind Adressen mit https:// oder http:// und Seiten dieser Website (beginnend mit /).", { feld: "bloecke", block: b.id, art: "links" });
        }
      });
      gestaltungPruefen(b);
      sammlungPruefen(b);
      if (b.art === "galerie" && d.spalten != null && [1, 2, 3].indexOf(d.spalten) < 0) throw fehler("ungueltig", "Eine Galerie hat eine, zwei oder drei Spalten.", { feld: "bloecke", block: b.id, art: "galerie" });
      // Ab Etappe 2c: das Ziel des Knopfs in Aufmacher und Aufruf (bloecke::knopfziel), dazu mailto:.
      if ((b.art === "aufmacher" || b.art === "aufruf") && d.link != null) {
        var z = String(d.link).trim();
        if (z && !(/^mailto:[^\s"'<>`\\]*@[^\s"'<>`\\]*$/i.test(z) || /^https?:\/\/[A-Za-z0-9.-]+(:\d{1,5})?([/?#][^\s\\]*)?$/.test(z) || (/^\/[^\s\\]*$/.test(z) && z.split(/[?#]/)[0].indexOf("//") < 0))) {
          throw fehler("ungueltig", "Dieses Ziel ist für den Knopf nicht möglich. Erlaubt sind https://…, http://…, mailto:… und Pfade auf dieser Website, die mit / beginnen.", { feld: "bloecke", block: b.id, art: b.art });
        }
      }
    });
  }
  /* Gestaltung eines Abschnitts (ab dem Baukasten der Website, bloecke::gestaltung): nur an diesen Arten,
   * nur bekannte Schlüssel und Werte; was fehlt, ist die Vorgabe. */
  var GESTALTBAR = ["aufmacher", "aufruf", "textliste", "kontaktformular", "karten", "galerie", "bild_text", "abbildung", "spalten", "zitat", "kennzahlen",
    "zeitleiste", "fragen", "abschnitt", "stimmen", "personen", "angebote"];
  var GESTALTUNG = { hintergrund: ["keiner", "sanft", "akzent", "dunkel"], breite: ["schmal", "normal", "breit", "voll"], abstand: ["klein", "normal", "gross"], ausrichtung: ["links", "mitte"] };
  function gestaltungPruefen(b) {
    var g = (b.daten || {}).gestaltung;
    if (g == null) return;
    var weg = { feld: "bloecke", block: b.id, art: b.art };
    if (GESTALTBAR.indexOf(b.art) < 0 || typeof g !== "object" || Array.isArray(g)) throw fehler("ungueltig", "Dieser Baustein hat keine Gestaltung.", weg);
    Object.keys(g).forEach(function (k) {
      if (!GESTALTUNG[k] || GESTALTUNG[k].indexOf(g[k]) < 0) throw fehler("ungueltig", "Unbekannte Gestaltung: " + k + ".", Object.assign({ gestaltung: k }, weg));
    });
  }
  /* Stimmen (höchstens 12), Personen (24) und Angebote (6): Einträge mit Text, Bild und Ziel wie Karten. */
  var SAMMLUNG = { stimmen: 12, personen: 24, angebote: 6 };
  function zielGut(z) {
    z = String(z == null ? "" : z).trim();
    return !z || /^mailto:[^\s"'<>`\\]*@[^\s"'<>`\\]*$/i.test(z) || /^https?:\/\/[A-Za-z0-9.-]+(:\d{1,5})?([/?#][^\s\\]*)?$/.test(z) || (/^\/[^\s\\]*$/.test(z) && z.split(/[?#]/)[0].indexOf("//") < 0);
  }
  function sammlungPruefen(b) {
    var max = SAMMLUNG[b.art];
    if (!max) return;
    var d = b.daten || {}, l = d.eintraege, weg = { feld: "bloecke", block: b.id, art: b.art };
    if (l == null) return;
    if (!Array.isArray(l) || l.length > max) throw fehler("ungueltig", "Höchstens " + max + " Einträge.", weg);
    l.forEach(function (e) {
      if (!e || typeof e !== "object") throw fehler("ungueltig", "Ein Eintrag ist kein Objekt.", weg);
      if (b.art === "angebote" && e.punkte != null && (!Array.isArray(e.punkte) || e.punkte.some(function (x) { return typeof x !== "string"; }))) throw fehler("ungueltig", "Die Punkte eines Angebots sind Texte.", weg);
      var ziel = b.art === "angebote" ? (e.knopf || {}).link : e.link;
      if (!zielGut(ziel)) throw fehler("ungueltig", "Dieses Ziel ist nicht möglich. Erlaubt sind https://…, http://…, mailto:… und Pfade auf dieser Website, die mit / beginnen.", weg);
    });
  }
  /** Kennungen der Medien in Blöcken (Abbildung, Bild und Text, Galerie, Einträge mit Bild). */
  function medienIn(bl) {
    var aus = [];
    (bl || []).forEach(function (b) {
      var d = b.daten || {};
      if (typeof d.medien === "string" && d.medien) aus.push(d.medien);
      (d.bilder || []).forEach(function (x) { if (x && typeof x.medien === "string") aus.push(x.medien); });
      (Array.isArray(d.eintraege) ? d.eintraege : []).forEach(function (x) { if (x && typeof x.medien === "string" && x.medien) aus.push(x.medien); });
    });
    return aus;
  }
  /** Wie der Server: Ein neu eingefügtes Medium muss es im Bestand geben (sonst 404). */
  function medienPruefen(z, bl, vorher, textId) {
    var alt = medienIn(vorher);
    medienIn(bl).forEach(function (id) {
      if (alt.indexOf(id) >= 0) return;
      var m = ((z.medien || {}).dateien || []).find(function (x) { return x.id === id; });
      if (!m) throw fehler("nicht_gefunden", "Diese Datei gibt es nicht (mehr).", { feld: "bloecke", medium: id });
    });
  }
  function angabenPruefen(l) {
    var aus = (l || []).map(function (x) { return { bezeichnung: String(x.bezeichnung || "").replace(/\s+/g, " ").trim(), wert: String(x.wert || "").trim() }; })
      .filter(function (x) { return x.bezeichnung || x.wert; });
    if (aus.length > 30) throw fehler("ungueltig", "Ein Text hat höchstens 30 Angaben.", { feld: "angaben" });
    return aus;
  }

  // ------------------------------------------------------------ Texte: Angaben
  function roh(z, id) { return (z.texte || []).find(function (x) { return x.id === id; }); }
  function mitAngaben(x, t) { x.angaben = A.klon(t.angaben || []); return x; }

  var lesen = A.befehlFn("text_lesen");
  A.befehl("text_lesen", function (a, z, A_) { var x = lesen(a, z, A_); return mitAngaben(x, roh(z, a.id)); });

  var anlegen = A.befehlFn("text_anlegen");
  A.befehl("text_anlegen", function (a, z, A_) {
    bloeckePruefen(a.bloecke);
    medienPruefen(z, a.bloecke, [], null);
    var ang = angabenPruefen(a.angaben);
    var x = anlegen(a, z, A_), t = roh(z, x.id);
    t.angaben = ang;
    return mitAngaben(x, t);
  });

  var speichern = A.befehlFn("text_speichern");
  A.befehl("text_speichern", function (a, z, A_) {
    bloeckePruefen(a.bloecke);
    var t = roh(z, a.id);
    if (a.bloecke && t) medienPruefen(z, a.bloecke, t.bloecke, t.id);
    var neu = a.angaben ? angabenPruefen(a.angaben) : null;
    var x = speichern(a, z, A_);
    var f = t = t || roh(z, a.id);
    if (neu && JSON.stringify(neu) !== JSON.stringify(f.angaben || [])) {
      // Die Angaben gehören zum Inhalt: Änderung nur an ihnen ist eine neue Revision.
      var gleicheRevision = x.revision === f.revision && x.revision === a.revision;
      f.angaben = neu;
      if (gleicheRevision) { f.revision += 1; f.geaendert = A.jetzt(); x.revision = f.revision; x.geaendert = f.geaendert; }
      var v = (f.versionen || [])[0];
      if (v && v.revision === f.revision) v.angaben = A.klon(neu);
      else { f.versionen = f.versionen || []; f.versionen.unshift({ revision: f.revision, gespeichert: f.geaendert, woerter: x.woerter, titel: f.titel, bloecke: A.klon(f.bloecke), angaben: A.klon(neu) }); }
    } else if ((f.versionen || [])[0] && f.versionen[0].revision === f.revision && !f.versionen[0].angaben) {
      f.versionen[0].angaben = A.klon(f.angaben || []);
    }
    return mitAngaben(x, t);
  });

  var versionLesen = A.befehlFn("text_version_lesen");
  A.befehl("text_version_lesen", function (a, z, A_) {
    var x = versionLesen(a, z, A_), f = roh(z, a.id);
    var v = (f.versionen || []).find(function (y) { return y.revision === a.revision; });
    x.angaben = A.klon((v && v.angaben) || (a.revision === f.revision ? f.angaben : []) || []);
    return x;
  });
})();
