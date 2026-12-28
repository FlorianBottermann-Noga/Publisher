/* Publisher · Neue Blöcke ab 0.1.7 für den Text-Editor (seiten/text.js): Galerie und Einbettung
 * (Zwei-Klick-Lösung), dazu die Bildauswahl und die Prüfung von Links (P.bl.linkGueltig).
 *
 *   P.bl.galerie(o)     Bearbeitung einer Galerie als Raster oder Streifen: Spalten 1 bis 3 (Raster),
 *                        Bilder aus der Bibliothek hinzufügen, ordnen, entfernen, je Bild Alternativtext
 *                        (Werkzeuge am Bild, sichtbar mit Zeiger oder Fokus) und Bildunterschrift (steht
 *                        als Text unter dem Bild); die Folge bearbeitet editor_bausteine.js (P.bau)
 *   P.bl.umschalter(o)  eine kleine Wahl als Radiogruppe (Anordnung, Spalten, Seite des Bildes)
 *   P.bl.einbettung(o)  Adresse oder Einbettungscode einfügen; gespeichert wird nur, was der
 *                        Server aus der Positivliste macht (einbettung_pruefen)
 *   P.bl.bildwahl()     das Fenster zur Auswahl der Bilder (einmal je Seite zeichnen)
 *   o = {block, quelle: "bibliothek", aus (nur lesen), statisch (Messkopie), aendern()}
 *   `aendern()` ruft der Baustein nach jeder Änderung an block.daten (der Editor speichert dann).
 *
 * Blockdaten (Server: src/inhalte/bloecke.rs):
 *   galerie     {anordnung?: "streifen"|"folge" (ohne: Raster), spalten: 1|2|3, bilder: [{medien, alt?,
 *               unterschrift?, blasen? (nur die Folge zeigt sie)}]}
 *   einbettung  {adresse (feste Form aus der Positivliste), titel?}
 * Befehle: einbettung_pruefen {adresse} → {adresse, anbieter, name, video} oder 422 `ungueltig`;
 *   Bilder aus bibliothek_liste (nur art "bild", ohne Papierkorb). Eine Adresse, die der Server nicht kennt, kommt nie in die Blockdaten. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("bl", {
    de: {
      spalten: "Spalten", spaltenN: "{n} Spalten", spalte1: "1 Spalte", anordnung: "Anordnung", raster: "Raster", streifen: "Streifen", folge: "Folge", bild: "Bild", links: "Links", rechts: "Rechts", hinzufuegen: "Bilder hinzufügen", leer: "Noch keine Bilder.",
      alt: "Alternativtext", altPh: "Alternativtext (sonst die Beschreibung des Bilds)", unterschrift: "Bildunterschrift", nachVorn: "Nach vorn", nachHinten: "Nach hinten", entfernen: "Bild entfernen",
      waehlen: "Bilder wählen", uebernehmen: "Übernehmen", uebernehmenN: "{n} übernehmen", keineBilder: "Noch keine Bilder hochgeladen.", gewaehlt: "gewählt",
      einbettung: "Einbettung", adresse: "Adresse oder Einbettungscode", adressePh: "https://www.youtube.com/watch?v=…", pruefen: "Übernehmen", aendern: "Ändern", entfernenE: "Einbettung entfernen",
      erlaubt: "Möglich sind YouTube, Vimeo, Spotify und der Einbettungscode von Bandcamp. Auf der Website erscheint zuerst ein Hinweis; geladen wird erst nach einem Klick.",
      titel: "Titel (für Screenreader und als Unterschrift)", vonAnbieter: "Inhalt von {n}", eingebettet: "„{n}“ übernommen.",
      linkFalsch: "Bitte eine Adresse mit https://, http:// oder eine Seite dieser Website (/…)."
    },
    en: {
      spalten: "Columns", spaltenN: "{n} columns", spalte1: "1 column", anordnung: "Layout", raster: "Grid", streifen: "Strip", folge: "Sequence", bild: "Image", links: "Left", rechts: "Right", hinzufuegen: "Add images", leer: "No images yet.",
      alt: "Alternative text", altPh: "Alternative text (otherwise the image description)", unterschrift: "Caption", nachVorn: "Move forward", nachHinten: "Move back", entfernen: "Remove image",
      waehlen: "Choose images", uebernehmen: "Apply", uebernehmenN: "Apply {n}", keineBilder: "No images uploaded yet.", gewaehlt: "selected",
      einbettung: "Embed", adresse: "Address or embed code", adressePh: "https://www.youtube.com/watch?v=…", pruefen: "Apply", aendern: "Change", entfernenE: "Remove embed",
      erlaubt: "YouTube, Vimeo, Spotify and the Bandcamp embed code are supported. The website first shows a notice; the content only loads after a click.",
      titel: "Title (for screen readers and as caption)", vonAnbieter: "Content from {n}", eingebettet: "“{n}” applied.",
      linkFalsch: "Please use an address with https://, http:// or a page of this website (/…)."
    },
    fr: {
      spalten: "Colonnes", spaltenN: "{n} colonnes", spalte1: "1 colonne", anordnung: "Disposition", raster: "Grille", streifen: "Bande", folge: "Suite", bild: "Image", links: "Gauche", rechts: "Droite", hinzufuegen: "Ajouter des images", leer: "Pas encore d’images.",
      alt: "Texte alternatif", altPh: "Texte alternatif (sinon la description de l’image)", unterschrift: "Légende", nachVorn: "Avancer", nachHinten: "Reculer", entfernen: "Retirer l’image",
      waehlen: "Choisir des images", uebernehmen: "Appliquer", uebernehmenN: "Appliquer {n}", keineBilder: "Aucune image téléversée pour l’instant.", gewaehlt: "sélectionnée",
      einbettung: "Intégration", adresse: "Adresse ou code d’intégration", adressePh: "https://www.youtube.com/watch?v=…", pruefen: "Appliquer", aendern: "Modifier", entfernenE: "Retirer l’intégration",
      erlaubt: "YouTube, Vimeo, Spotify et le code d’intégration de Bandcamp sont possibles. Le site affiche d’abord un avis ; le contenu ne se charge qu’après un clic.",
      titel: "Titre (pour les lecteurs d’écran et comme légende)", vonAnbieter: "Contenu de {n}", eingebettet: "« {n} » appliqué.",
      linkFalsch: "Merci d’indiquer une adresse avec https://, http:// ou une page de ce site (/…)."
    },
    es: {
      spalten: "Columnas", spaltenN: "{n} columnas", spalte1: "1 columna", anordnung: "Disposición", raster: "Cuadrícula", streifen: "Tira", folge: "Secuencia", bild: "Imagen", links: "Izquierda", rechts: "Derecha", hinzufuegen: "Añadir imágenes", leer: "Aún no hay imágenes.",
      alt: "Texto alternativo", altPh: "Texto alternativo (si no, la descripción de la imagen)", unterschrift: "Pie de imagen", nachVorn: "Adelantar", nachHinten: "Retrasar", entfernen: "Quitar imagen",
      waehlen: "Elegir imágenes", uebernehmen: "Aplicar", uebernehmenN: "Aplicar {n}", keineBilder: "Todavía no hay imágenes subidas.", gewaehlt: "seleccionada",
      einbettung: "Inserción", adresse: "Dirección o código de inserción", adressePh: "https://www.youtube.com/watch?v=…", pruefen: "Aplicar", aendern: "Cambiar", entfernenE: "Quitar inserción",
      erlaubt: "Se admiten YouTube, Vimeo, Spotify y el código de inserción de Bandcamp. El sitio muestra primero un aviso; el contenido solo se carga tras un clic.",
      titel: "Título (para lectores de pantalla y como pie)", vonAnbieter: "Contenido de {n}", eingebettet: "«{n}» aplicado.",
      linkFalsch: "Usa una dirección con https://, http:// o una página de este sitio (/…)."
    }
  });

  P.stil("bloecke", [
    ".bl-galerie{display:flex;flex-direction:column;gap:10px;min-width:0}",
    ".bl-leiste{display:flex;flex-wrap:wrap;align-items:center;gap:6px 10px;font-family:var(--font-body);font-size:13px;color:var(--color-neutral-800)}",
    ".bl-spalten{display:inline-flex;border:1px solid var(--color-neutral-300);border-radius:var(--radius-md);overflow:hidden}",
    ".bl-spalten>button{border:0;background:var(--color-raised);padding:4px 10px;font:inherit;cursor:pointer;color:var(--color-text)}",
    ".bl-spalten>button+button{border-left:1px solid var(--color-neutral-300)}",
    ".bl-spalten>button[aria-checked=true]{background:var(--color-accent-100);color:var(--color-accent-800);font-weight:600}",
    ".bl-klein{display:inline-flex;align-items:center;gap:6px;padding:4px 10px;border:1px dashed var(--color-neutral-400);border-radius:var(--radius-pill);background:var(--color-raised);cursor:pointer;font-family:var(--font-body);font-size:12.5px;color:var(--color-accent-800)}",
    ".bl-raster{list-style:none;margin:0;padding:0;display:grid;gap:10px}",
    ".bl-galerie[data-anordnung=streifen] .bl-raster{grid-auto-flow:column;grid-auto-columns:minmax(150px,1fr);overflow-x:auto}",
    ".bl-bild{display:flex;flex-direction:column;gap:6px;min-width:0}",
    ".bl-bild-flaeche{position:relative;aspect-ratio:4/3;border-radius:var(--radius-md);background:var(--color-neutral-200);overflow:hidden;display:flex;align-items:center;justify-content:center;color:var(--color-neutral-700)}",
    ".bl-bild-flaeche>img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}",
    ".bl-feld{box-sizing:border-box;width:100%;font-family:var(--font-body);font-size:12.5px;padding:5px 8px;border:1px solid var(--color-neutral-300);border-radius:var(--radius-sm);background:var(--color-raised);color:var(--color-text)}",
    ".bl-feld[aria-invalid=true]{border-color:var(--color-accent-2-700)}",
    ".bl-leer{margin:0;padding:18px;border:1px dashed var(--color-neutral-400);border-radius:var(--radius-md);font-family:var(--font-body);font-size:13px;color:var(--color-neutral-700);text-align:center}",
    ".bl-leer-knopf{display:block;margin-top:10px}",
    ".bl-einbettung{display:flex;flex-direction:column;gap:8px;padding:14px 16px;border:1px solid var(--color-neutral-300);border-radius:var(--radius-md);background:var(--color-shell);font-family:var(--font-body);font-size:13px;color:var(--color-text)}",
    ".bl-einbettung-kopf{display:flex;align-items:center;gap:8px;font-weight:600;font-size:14px}",
    ".bl-einbettung-kopf>i{font-size:20px;color:var(--color-accent-700)}",
    ".bl-einbettung-adresse{font-family:ui-monospace,monospace;font-size:11.5px;color:var(--color-neutral-700);word-break:break-all}",
    ".bl-zeile{display:flex;flex-wrap:wrap;align-items:center;gap:6px}",
    ".bl-zeile>.bl-feld{flex:1 1 160px;width:auto}",
    ".bl-hinweis{margin:0;font-size:12px;line-height:1.45;color:var(--color-neutral-700)}",
    ".bl-fehler{margin:0;font-size:12.5px;line-height:1.45;color:var(--color-accent-2-800)}",
    ".bl-wahl{display:grid;grid-template-columns:repeat(auto-fill,minmax(120px,1fr));gap:10px}",
    ".bl-wahl>button{position:relative;display:flex;flex-direction:column;gap:4px;padding:6px;border:1px solid var(--color-neutral-300);border-radius:var(--radius-md);background:var(--color-raised);cursor:pointer;text-align:left;font-family:inherit;font-size:12px;color:var(--color-text);min-width:0}",
    ".bl-wahl>button[aria-pressed=true]{border-color:var(--color-accent-700);outline:2px solid var(--color-accent-700);outline-offset:-1px;background:var(--color-accent-100)}",
    ".bl-wahl>button>span:first-child{aspect-ratio:4/3;border-radius:var(--radius-sm);background:var(--color-neutral-200);overflow:hidden;display:flex;align-items:center;justify-content:center}",
    ".bl-wahl>button>span:first-child>img{width:100%;height:100%;object-fit:cover}",
    ".bl-wahl>button>span:nth-child(2){white-space:nowrap;overflow:hidden;text-overflow:ellipsis}",
    ".bl-wahl>button>i{position:absolute;top:10px;right:10px;font-size:20px;color:var(--color-accent-700);background:var(--color-raised);border-radius:50%}"
  ].join("\n"));

  // ------------------------------------------------------------ Hilfen
  var Z = {}; // Arbeitsstand je Block: Eingabe der Einbettung, Fehler, Entwürfe
  function zu(block) { return Z[block.id] || (Z[block.id] = {}); }
  function daten(block) { return block.daten || (block.daten = {}); }

  /** Die Bilder, die der Baustein anbietet: {id → {id, name, vorschau, beschreibung}}. */
  function bilder(quelle) {
    var e = B.daten("bl-bibliothek", "bibliothek_liste", {});
    var liste = e.status === "ok" ? (e.wert || []) : [];
    var aus = [];
    liste.forEach(function (x) {
      if (x.art !== "bild" || x.papierkorb) return;
      aus.push({ id: x.id, name: x.name, beschreibung: x.beschreibung || "", vorschau: x.vorschau || null });
    });
    return { status: e.status, fehler: e.fehler, liste: aus };
  }
  function bildVon(quelle, id) { return bilder(quelle).liste.find(function (x) { return x.id === id; }) || null; }

  /** Name eines Anbieters aus der festen Form einer Einbettungsadresse. */
  function anbieter(adresse) {
    var a = String(adresse || "");
    if (/^https:\/\/www\.youtube-nocookie\.com\//.test(a)) return { name: "YouTube", icon: "youtube-logo", video: true };
    if (/^https:\/\/player\.vimeo\.com\//.test(a)) return { name: "Vimeo", icon: "vimeo-logo", video: true };
    if (/^https:\/\/open\.spotify\.com\//.test(a)) return { name: "Spotify", icon: "spotify-logo", video: false };
    if (/^https:\/\/bandcamp\.com\//.test(a)) return { name: "Bandcamp", icon: "music-notes", video: false };
    return null;
  }

  /** Dieselbe Regel wie der Server (bloecke::link_pruefen): leer, https://, http:// oder /…. */
  function linkGueltig(roh) {
    var s = String(roh || "").trim();
    if (!s) return true;
    if (s.length > 2000 || /[\s\\\u0000-\u001f\u007f]/.test(s)) return false;
    if (s.charAt(0) === "/") return s.split(/[?#]/)[0].indexOf("//") < 0;
    var m = /^https?:\/\/([^/?#]*)/i.exec(s);
    if (!m) return false;
    var teile = m[1].split(":"), host = teile[0];
    if (teile.length > 2 || (teile.length === 2 && !/^\d{1,5}$/.test(teile[1]))) return false;
    return host.length > 0 && host.length <= 253 && host.split(".").every(function (x) { return /^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$/i.test(x); });
  }

  // ------------------------------------------------------------ Bildauswahl
  var wahl = null;
  function bildwahlOeffnen(o) {
    wahl = { quelle: o.quelle, einzeln: !!o.einzeln, gewaehlt: o.aktuell ? [o.aktuell] : [], onFertig: o.onFertig, zurueck: o.zurueck };
    P.setze({ offen: "bl:bildwahl" });
  }
  /** Das Fenster zur Auswahl (Mehrfachauswahl; Reihenfolge der Klicks bleibt). */
  function bildwahl() {
    if (!wahl || !B.istOffen("bl:bildwahl")) return null;
    var b = bilder(wahl.quelle);
    function schliessen() { var zurueck = wahl.zurueck; wahl = null; B.schliessen(); if (zurueck) B.fokus(zurueck); }
    var n = wahl.gewaehlt.length;
    return B.dialog({
      titel: t("bl.waehlen"), icon: "images", breite: "760px", onSchliessen: schliessen,
      aktionen: B.knopf({ icon: "check", text: n ? t("bl.uebernehmenN", { n: n }) : t("bl.uebernehmen"), aus: !n, k: "bl-wahl-ok", onClick: function () {
        var f = wahl.onFertig, ids = wahl.gewaehlt.slice();
        schliessen();
        f(ids.map(function (id) { return b.liste.find(function (x) { return x.id === id; }); }).filter(Boolean));
      } }),
      inhalt: b.status !== "ok" ? B.jeNach(b.status === "laedt" ? null : { status: b.status, fehler: b.fehler }, t("bl.waehlen"), function () { return null; })
        : !b.liste.length ? h("p", { class: "bl-leer" }, t("bl.keineBilder"))
        : h("div", { class: "bl-wahl", role: "group", "aria-label": t("bl.waehlen") }, b.liste.map(function (x) {
          var i = wahl.gewaehlt.indexOf(x.id);
          return h("button", { type: "button", "aria-pressed": String(i >= 0), "data-k": "bl-wahl-" + x.id, title: x.name,
            onClick: function () { if (i >= 0) wahl.gewaehlt.splice(i, 1); else if (wahl.einzeln) wahl.gewaehlt = [x.id]; else wahl.gewaehlt.push(x.id); P.planen(); } },
            h("span", null, x.vorschau ? h("img", { src: x.vorschau, alt: "", loading: "lazy", onError: function (e) { e.target.replaceWith(icon("image")); } }) : icon("image")),
            h("span", null, x.name),
            i >= 0 ? icon("check-circle", null, { "aria-label": t("bl.gewaehlt") }) : null);
        }))
    });
  }

  // ------------------------------------------------------------ Galerie
  /** o = {name, werte: [[wert, text, aria-label?]], wert, setzen(wert), k, ti}: Knöpfe `<k>-<wert>`. */
  function umschalter(o) {
    return [h("span", null, o.name), h("span", { class: "bl-spalten", role: "radiogroup", "aria-label": o.name }, o.werte.map(function (w) {
      return h("button", { type: "button", role: "radio", tabindex: o.ti || null, "aria-checked": String(o.wert === w[0]), "aria-label": w[2] || null, "data-k": o.k + "-" + w[0],
        onClick: function (e) { P.stopp(e); if (o.wert !== w[0]) o.setzen(w[0]); } }, w[1]);
    }))];
  }
  /** Die Anordnung einer Galerie (ab Etappe 3): Raster (ohne Angabe), Streifen oder Folge;
   *  `vorher()` (falls gegeben) läuft vor der Änderung, `nachher()` danach. */
  function anordnung(d, nachher, ti, vorher) {
    var a = ["streifen", "folge"].indexOf(d.anordnung) >= 0 ? d.anordnung : "raster";
    return umschalter({ name: t("bl.anordnung"), k: "bl-anordnung", ti: ti, wert: a, werte: ["raster", "streifen", "folge"].map(function (x) { return [x, t("bl." + x)]; }),
      setzen: function (x) { if (vorher) vorher(); if (x === "raster") delete d.anordnung; else d.anordnung = x; nachher(); } });
  }
  function galerieHinzu(o) {
    var d = daten(o.block), bl = Array.isArray(d.bilder) ? d.bilder : (d.bilder = []);
    return h("button", { class: "bl-klein", type: "button", tabindex: o.statisch ? "-1" : null, "data-k": "bl-galerie-hinzu", onClick: function (e) {
      P.stopp(e);
      bildwahlOeffnen({ quelle: o.quelle, onFertig: function (neu) { neu.forEach(function (x) { if (!bl.some(function (y) { return y.medien === x.id; })) bl.push({ medien: x.id }); }); o.aendern(); P.planen(); } });
    } }, icon("plus-circle"), t("bl.hinzufuegen"));
  }
  /** Die Einstellungen einer Galerie (Anordnung, Spalten, „Bilder hinzufügen“) als Teile einer Leiste.
   *  Schwebt die Leiste (o.ohneLeiste), steht „Bilder hinzufügen“ bei einer leeren Galerie in ihrem Platzhalter. */
  function galerieLeiste(o) {
    var b = o.block, d = daten(b), ti = o.statisch ? "-1" : null;
    var bl = Array.isArray(d.bilder) ? d.bilder : (d.bilder = []);
    var spalten = [1, 2, 3].indexOf(d.spalten) >= 0 ? d.spalten : 2, streifen = d.anordnung === "streifen";
    function aendern() { o.aendern(); P.planen(); }
    return [anordnung(d, aendern, ti),
      streifen ? null : umschalter({ name: t("bl.spalten"), k: "bl-spalten", ti: ti, wert: spalten, setzen: function (n) { d.spalten = n; aendern(); },
        werte: [1, 2, 3].map(function (n) { return [n, String(n), n === 1 ? t("bl.spalte1") : t("bl.spaltenN", { n: n })]; }) }),
      o.ohneLeiste && !bl.length ? null : galerieHinzu(o)];
  }
  function galerie(o) {
    var b = o.block, d = daten(b), aus = o.aus || o.statisch, ti = o.statisch ? "-1" : null;
    var bl = Array.isArray(d.bilder) ? d.bilder : (d.bilder = []);
    var spalten = [1, 2, 3].indexOf(d.spalten) >= 0 ? d.spalten : 2, streifen = d.anordnung === "streifen";
    function aendern() { o.aendern(); P.planen(); }
    // Im Editor der Schreibwerkstatt schwebt die Leiste über dem gewählten Block (o.ohneLeiste, galerieLeiste).
    var leiste = aus || o.ohneLeiste ? null : h("div", { class: "bl-leiste", onClick: P.stopp }, galerieLeiste(o));
    function werkzeug(symbol, name, i, k, gesperrt, fn) { return P.bau.werkzeug({ icon: symbol, titel: t("bl." + name), k: "bl-bild-" + i + "-" + k, aus: gesperrt, onClick: fn }); }
    // Der Fokus geht mit dem Bild; am Rand der Reihe ist der Knopf in diese Richtung gesperrt, dann zum anderen.
    function schieben(i, n) { return function () { var j = i + n; bl.splice(j, 0, bl.splice(i, 1)[0]); aendern(); B.fokus("bl-bild-" + j + "-" + (n < 0 ? (j ? "vor" : "nach") : (j < bl.length - 1 ? "nach" : "vor"))); }; }
    if (!bl.length) return h("div", { class: "bl-galerie" }, leiste, h("p", { class: "bl-leer" }, icon("images", "font-size:22px;display:block;margin:0 auto 6px"), t("bl.leer"),
      o.ohneLeiste && !aus ? h("span", { class: "bl-leer-knopf" }, galerieHinzu(o)) : null));
    return h("div", { class: "bl-galerie", "data-spalten": String(spalten), "data-anordnung": streifen ? "streifen" : "raster" }, leiste,
      h("ul", { class: "bl-raster", style: streifen ? null : "grid-template-columns:repeat(" + spalten + ",minmax(0,1fr))" }, bl.map(function (x, i) {
        var info = bildVon(o.quelle, x.medien);
        return h("li", { class: "bl-bild", "data-k": "bl-bild-" + i },
          h("div", { class: "bl-bild-flaeche" }, info && info.vorschau ? h("img", { src: info.vorschau, alt: x.alt || info.beschreibung || "", loading: "lazy", onError: function (e) { e.target.replaceWith(icon("image", "font-size:26px")); } }) : icon("image", "font-size:26px"),
            aus ? null : h("span", { class: "bl-bild-knoepfe bs-ui", "data-bedien": "1", onClick: P.stopp },
              bl.length > 1 ? [werkzeug("arrow-left", "nachVorn", i, "vor", i === 0, schieben(i, -1)), werkzeug("arrow-right", "nachHinten", i, "nach", i === bl.length - 1, schieben(i, 1))] : null,
              P.bau.altWerkzeug({ k: "bl-alt-" + i, name: t("bl.alt"), obj: x, geaendert: o.aendern }),
              P.bau.werkzeug({ icon: "trash", titel: t("bl.entfernen"), k: "bl-bild-" + i + "-weg", gefahr: true, onClick: function () { bl.splice(i, 1); aendern(); B.fokus(bl.length ? "bl-bild-" + Math.min(i, bl.length - 1) + "-weg" : "bl-galerie-hinzu"); } }))),
          aus ? (x.unterschrift ? h("span", { class: "bl-hinweis" }, x.unterschrift) : null)
            : P.bau.schriftfeld({ wert: x.unterschrift, name: t("bl.unterschrift"), platz: t("bl.unterschrift"), k: "bl-unterschrift-" + i, klasse: "bs-unterschrift", klick: P.stopp, eingabe: function (v) { x.unterschrift = v; o.aendern(); } }));
      })));
  }

  // ------------------------------------------------------------ Einbettung
  function einbettung(o) {
    var b = o.block, d = daten(b), z = zu(b), aus = o.aus || o.statisch, ti = o.statisch ? "-1" : null;
    var a = anbieter(d.adresse);
    function uebernehmen() {
      var roh = String(z.roh || "").trim();
      if (!roh || z.laeuft) return;
      z.laeuft = true; z.fehler = null; P.planen();
      Verbindung.befehl("einbettung_pruefen", { adresse: roh }).then(function (r) {
        z.laeuft = false; z.roh = ""; z.bearbeiten = false;
        d.adresse = r.adresse; o.aendern(); B.toast(t("bl.eingebettet", { n: r.name })); P.planen();
      }, function (f) { z.laeuft = false; z.fehler = B.fehlerText(f); P.planen(); });
    }
    var kopf = h("div", { class: "bl-einbettung-kopf" }, icon(a ? a.icon : "play-circle"), a ? t("bl.vonAnbieter", { n: a.name }) : t("bl.einbettung"));
    if (a && !z.bearbeiten) {
      return h("div", { class: "bl-einbettung", "data-k": "bl-einbettung", "data-anbieter": a.name },
        kopf, h("span", { class: "bl-einbettung-adresse" }, d.adresse),
        aus ? (d.titel ? h("span", null, d.titel) : null) : [
          h("input", { class: "bl-feld", tabindex: ti, value: d.titel || "", placeholder: t("bl.titel"), "aria-label": t("bl.titel"), "data-k": "bl-einbettung-titel", onClick: P.stopp, onInput: function (e) { d.titel = e.target.value; o.aendern(); } }),
          h("div", { class: "bl-zeile" },
            h("button", { class: "bl-klein", type: "button", tabindex: ti, onClick: function (e) { P.stopp(e); z.bearbeiten = true; z.roh = d.adresse; P.planen(); } }, icon("pencil-simple"), t("bl.aendern")),
            h("button", { class: "bl-klein", type: "button", tabindex: ti, onClick: function (e) { P.stopp(e); d.adresse = ""; o.aendern(); P.planen(); } }, icon("x"), t("bl.entfernenE")))
        ]);
    }
    var fid = "bl-e-" + b.id;
    return h("div", { class: "bl-einbettung", "data-k": "bl-einbettung" }, kopf,
      aus ? null : [
        h("label", { for: fid, class: "pb-label" }, t("bl.adresse")),
        h("div", { class: "bl-zeile" },
          h("input", { id: fid, class: "bl-feld", tabindex: ti, value: z.roh || "", placeholder: t("bl.adressePh"), "aria-invalid": z.fehler ? "true" : null, "aria-describedby": fid + "-h", "data-k": "bl-einbettung-adresse",
            onClick: P.stopp, onInput: function (e) { z.roh = e.target.value; if (z.fehler) { z.fehler = null; P.planen(); } }, onKeydown: function (e) { if (e.key === "Enter") { e.preventDefault(); uebernehmen(); } } }),
          h("button", { class: "bl-klein", type: "button", tabindex: ti, disabled: z.laeuft || null, "data-k": "bl-einbettung-ok", onClick: function (e) { P.stopp(e); uebernehmen(); } }, icon("check"), t("bl.pruefen"))),
        z.fehler ? h("p", { class: "bl-fehler", role: "alert" }, z.fehler) : null,
        h("p", { class: "bl-hinweis", id: fid + "-h" }, t("bl.erlaubt"))
      ]);
  }

  P.bl = { galerie: galerie, galerieLeiste: galerieLeiste, umschalter: umschalter, anordnung: anordnung, einbettung: einbettung, bildwahl: bildwahl, bildwahlOeffnen: bildwahlOeffnen, anbieter: anbieter, linkGueltig: linkGueltig, bilder: bilder, bildVon: bildVon };
})();
