/* Publisher · Bibliothek (Medien).
 * Eine Dateiablage wie ein Laufwerk: Ordner, Dateien, Liste oder Raster, „Hochladen“ als
 * Hauptaktion, „Neuer Ordner …“ als Knopf daneben und Ablegen per Ziehen. Die zuletzt hinzugefügten
 * Dateien stehen oben; Ordner und Dateien haben dasselbe Menü „⋯“ (B.zeilenMenue).
 * Eine Datei öffnet ihr Fenster (dateiFenster): ein Bild mit Vorschau und Bildausschnitt, dann für jede
 * Datei Name, Beschreibung, Rechte, Ordner, Angaben und die Texte, in denen sie steht. Jede Änderung
 * ist sofort gespeichert (beim Verlassen des Felds), der Stand steht im Fuß neben den Handlungen.
 * Leseansicht, Anmerkungen, Stern, Volltextsuche und die Ansichten „Zuletzt hinzugefügt“ und
 * „Markiert“ entfielen mit Etappe 7 von docs/VEREINFACHUNG.md (V4). Gelöschte Dateien liegen im einen
 * Papierkorb mit den Texten (seiten/texte_papierkorb.js); der alte Weg /admin/bibliothek/papierkorb
 * führt dorthin. Medien sind privat; öffentlich wird ein Bild erst, wenn eine Veröffentlichung der
 * Website es enthält.
 *
 * Befehle (Bereich medien, src/medien.rs):
 *   bibliothek_liste {ordnerId?, papierkorb?, typgruppe?, anzahl?, nach?: {geaendert, id}} → [Datei]
 *     (höchstens 5000 je Seite; „Weitere laden“ holt die nächste hinter der letzten Datei)
 *   bibliothek_ordner → [Ordner]          bibliothek_ordner_anlegen {name, eltern?} → Ordner
 *   bibliothek_datei_angaben {id} → Datei
 *   bibliothek_verwendung {id} → [{id, titel}] (Texte, in denen die Datei steht)
 *   bibliothek_angaben_setzen {id, rechte?, beschreibung?} → Datei (Beschreibung = Alternativtext)
 *   bibliothek_fokus_setzen {id, fokus: {x, y} | null} → Datei (Bildausschnitt in Prozent für
 *     zugeschnittene Kacheln der Website; nur Bilder)
 *   bibliothek_umbenennen {id, name} → Datei     bibliothek_verschieben {id, ordnerId} → Datei
 *   bibliothek_papierkorb {id, papierkorb} → Datei
 * Datei = {id, name, typ (MIME), art: pdf|doc|xls|audio|bild|video|datei, typgruppe, groesse,
 *   ordner ("" = ohne Ordner), ordnerId, erstellt, geaendert, papierkorb, geloeschtAm, endgueltigAm
 *   (im Papierkorb), rechte, beschreibung, adresse, vorschau, fokus:{x, y}|null}
 * Ordner = {id, name, anzahl, eltern, farbe, bild} (app/bibliothek_ordner.js).
 * Im Programmfenster (P.zustand.werkstatt.dialog) wählt „Hochladen“ die Dateien im Dialog des
 * Systems, und der Kern liest sie selbst, je bis 2 GB, auch Filme (werkstatt_bibliothek_hinzufuegen
 * {ordner?} → {hochgeladen: [Datei + {vorhanden}] | null, fehler: [{name, text}]}). Jede Datei kommt
 * für sich hinein; was nicht hineinkam, nennt eine Meldung mit „Einzelheiten“ (Name und Grund). „Herunterladen“ speichert dort über
 * „Speichern unter“ (werkstatt_bibliothek_speichern {id} → {gespeichert: Pfad | null}). Ziehen und
 * Ablegen geht durch das Fenster, je bis 100 MB.
 * Routen: POST /api/medien (multipart: datei, ordner) → [Datei + {vorhanden}],
 *   GET /api/medien/<id> (Original: ein Bild eingebettet, jede andere Datei als Download),
 *   GET /api/medien/<id>/vorschau (Bilder: die Datei, wie sie auf die Website ginge, ohne Metadaten
 *   und in den Grenzen geprüft; verkleinert wird sie hier nur mit CSS. Würde ein Bild nicht
 *   veröffentlicht, antwortet sie 404, und an seiner Stelle steht ein Symbol: Das Original zeigt die
 *   Werkstatt nie als Bild).
 *
 * Für andere Seiten: P.bibliothek.oeffnen(id) springt in die Bibliothek und öffnet die Datei.
 *
 * Medientypfilter (app/medienfilter.js): Die Auswahl in der Kontextspalte filtert im Server nach dem
 * am Inhalt erkannten Typ (bibliothek_liste {typgruppe, papierkorb: false}; Datei.typgruppe:
 * bild|pdf|audio|video|dokument|sonstige), in jedem Ordner, in Liste und Raster, zeigt die Zahl der
 * Treffer und lässt sich mit „Filter zurücksetzen“ aufheben. Die Wahl bleibt in der Sitzung
 * (sessionStorage „publisher.medientyp.bibliothek“). Ohne Treffer: „Keine Medien gefunden, die den
 * Filtern entsprechen.“ mit „Filter zurücksetzen“. Die Zahlen bleiben die aller Dateien. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  function mehrzahl(eins, mehr) { return function (w) { return w.n === 1 ? eins.replace("{n}", "1") : mehr.replace("{n}", P.zahl(w.n)); }; }

  P.texte("bib", {
    de: {
      hochladenKurz: "Hochladen", spName: "Name", titel: "Bibliothek",
      dateien: mehrzahl("{n} Datei", "{n} Dateien"), ansicht: "Ansicht", liste: "Liste", raster: "Raster", neuerOrdner: "Neuer Ordner",
      dateienIn: "Dateien in „{o}“",
      leerTitel: "Noch keine Dateien", leerOrdner: "Dieser Ordner ist leer", leer: "Zieh Dateien hierher oder nutze „Hochladen“.",
      inPapierkorb: "In den Papierkorb",
      verschoben: "„{n}“ in den Papierkorb verschoben.", wiederhergestellt: "„{n}“ wiederhergestellt.", oeffnen: "Öffnen", ohneOrdner: "Ohne Ordner",
      ordnerName: "Name des Ordners", ordnerFeld: "z. B. Fotos Lesung", anlegen: "Anlegen", ordnerAngelegt: "Ordner „{n}“ angelegt.",
      nichtHochgeladen: mehrzahl("1 Datei wurde nicht hochgeladen.", "{n} Dateien wurden nicht hochgeladen."), teilsHochgeladen: "{ok} hochgeladen, {fehler} nicht.", einzelheiten: "Einzelheiten", nichtHochgeladenTitel: "Nicht hochgeladen",
      mehrHinweis: "Gezeigt sind die {n} zuletzt geänderten Dateien.", weitereLaden: "Weitere laden",
      hochgeladen: mehrzahl("1 Datei hochgeladen.", "{n} Dateien hochgeladen."), laedtHoch: "Lädt hoch: {a} von {b} · {p} %", liestEin: "Dateien werden übernommen …", gespeichert: "Gespeichert: {ort}", hochladenFehler: "„{n}“ wurde nicht hochgeladen: {f}",
      ziehenHier: "Zum Hochladen loslassen", herunterladen: "Herunterladen", nameFeld: "Dateiname",
      mOrdner: "Ordner", mGroesse: "Größe", mMasse: "Maße", masse: "{b} × {h} Pixel", mVerwendet: "Verwendet in", nirgends: "In keinem Text", schautNach: "Wird nachgesehen …", nichtFeststellbar: "Das ließ sich nicht feststellen.", mHochgeladen: "Hochgeladen", art_bild: "Bild", art_pdf: "PDF", art_doc: "Textdokument", art_xls: "Tabelle", art_audio: "Audio", art_video: "Video", art_sonst: "Datei",
      alt: "Alternativtext (Bildbeschreibung)", beschreibung: "Beschreibung", rechte: "Rechte", rechteFeld: "z. B. eigenes Foto, CC BY 4.0",
      fokus: "Bildausschnitt", fokusText: "Wähle den wichtigsten Punkt des Bildes: Klick ins Bild oder die Regler. Wo die Website ein Bild beschneidet (Kacheln, Raster), bleibt dieser Punkt sichtbar. Öffentlich mit der nächsten Veröffentlichung.",
      fokusX: "Waagrecht", fokusY: "Senkrecht", fokusMitte: "Mitte", fokusGespeichert: "Bildausschnitt gespeichert.", fokusVorschau: "So wird zugeschnitten", fokusWert: "{x} % von links, {y} % von oben", fokusBild: "Bildausschnitt im Bild setzen"
    },
    en: {
      hochladenKurz: "Upload", spName: "Name", titel: "Library",
      dateien: mehrzahl("{n} file", "{n} files"), ansicht: "View", liste: "List", raster: "Grid", neuerOrdner: "New folder",
      dateienIn: "Files in “{o}”",
      leerTitel: "No files yet", leerOrdner: "This folder is empty", leer: "Drop files here or use “Upload”.",
      inPapierkorb: "Move to bin",
      verschoben: "“{n}” moved to the bin.", wiederhergestellt: "“{n}” restored.", oeffnen: "Open", ohneOrdner: "No folder",
      ordnerName: "Folder name", ordnerFeld: "e.g. Reading photos", anlegen: "Create", ordnerAngelegt: "Folder “{n}” created.",
      nichtHochgeladen: mehrzahl("1 file was not uploaded.", "{n} files were not uploaded."), teilsHochgeladen: "{ok} uploaded, {fehler} not.", einzelheiten: "Details", nichtHochgeladenTitel: "Not uploaded",
      mehrHinweis: "Showing the {n} most recently changed files.", weitereLaden: "Load more",
      hochgeladen: mehrzahl("1 file uploaded.", "{n} files uploaded."), laedtHoch: "Uploading: {a} of {b} · {p} %", liestEin: "Adding files …", gespeichert: "Saved: {ort}", hochladenFehler: "“{n}” was not uploaded: {f}",
      ziehenHier: "Release to upload", herunterladen: "Download", nameFeld: "File name",
      mOrdner: "Folder", mGroesse: "Size", mMasse: "Dimensions", masse: "{b} × {h} pixels", mVerwendet: "Used in", nirgends: "Not in any text", schautNach: "Checking …", nichtFeststellbar: "This could not be determined.", mHochgeladen: "Uploaded", art_bild: "Image", art_pdf: "PDF", art_doc: "Text document", art_xls: "Spreadsheet", art_audio: "Audio", art_video: "Video", art_sonst: "File",
      alt: "Alternative text (image description)", beschreibung: "Description", rechte: "Rights", rechteFeld: "e.g. own photo, CC BY 4.0",
      fokus: "Focal point", fokusText: "Choose the most important point of the image: click into the image or use the sliders. Where the website crops an image (tiles, grids), this point stays visible. Public with the next publication.",
      fokusX: "Horizontal", fokusY: "Vertical", fokusMitte: "Centre", fokusGespeichert: "Focal point saved.", fokusVorschau: "How it is cropped", fokusWert: "{x} % from the left, {y} % from the top", fokusBild: "Set the focal point in the image"
    },
    fr: {
      hochladenKurz: "Téléverser", spName: "Nom", titel: "Bibliothèque",
      dateien: mehrzahl("{n} fichier", "{n} fichiers"), ansicht: "Affichage", liste: "Liste", raster: "Grille", neuerOrdner: "Nouveau dossier",
      dateienIn: "Fichiers dans « {o} »",
      leerTitel: "Aucun fichier pour l’instant", leerOrdner: "Ce dossier est vide", leer: "Dépose des fichiers ou utilise « Téléverser ».",
      inPapierkorb: "Mettre à la corbeille",
      verschoben: "« {n} » mis à la corbeille.", wiederhergestellt: "« {n} » restauré.", oeffnen: "Ouvrir", ohneOrdner: "Sans dossier",
      ordnerName: "Nom du dossier", ordnerFeld: "p. ex. Photos lecture", anlegen: "Créer", ordnerAngelegt: "Dossier « {n} » créé.",
      nichtHochgeladen: mehrzahl("1 fichier n’a pas été téléversé.", "{n} fichiers n’ont pas été téléversés."), teilsHochgeladen: "{ok} téléversé(s), {fehler} non.", einzelheiten: "Détails", nichtHochgeladenTitel: "Non téléversés",
      mehrHinweis: "Les {n} fichiers modifiés le plus récemment sont affichés.", weitereLaden: "Charger plus",
      hochgeladen: mehrzahl("1 fichier téléversé.", "{n} fichiers téléversés."), laedtHoch: "Téléversement : {a} sur {b} · {p} %", liestEin: "Ajout des fichiers …", gespeichert: "Enregistré : {ort}", hochladenFehler: "« {n} » n’a pas été téléversé : {f}",
      ziehenHier: "Relâcher pour téléverser", herunterladen: "Télécharger", nameFeld: "Nom du fichier",
      mOrdner: "Dossier", mGroesse: "Taille", mMasse: "Dimensions", masse: "{b} × {h} pixels", mVerwendet: "Utilisé dans", nirgends: "Dans aucun texte", schautNach: "Vérification …", nichtFeststellbar: "Impossible de le déterminer.", mHochgeladen: "Téléversé", art_bild: "Image", art_pdf: "PDF", art_doc: "Document texte", art_xls: "Tableau", art_audio: "Audio", art_video: "Vidéo", art_sonst: "Fichier",
      alt: "Texte alternatif (description de l’image)", beschreibung: "Description", rechte: "Droits", rechteFeld: "p. ex. photo personnelle, CC BY 4.0",
      fokus: "Point focal", fokusText: "Choisis le point le plus important de l’image : clique dans l’image ou utilise les curseurs. Là où le site recadre une image (vignettes, grilles), ce point reste visible. Public lors de la prochaine publication.",
      fokusX: "Horizontal", fokusY: "Vertical", fokusMitte: "Centre", fokusGespeichert: "Point focal enregistré.", fokusVorschau: "Aperçu du recadrage", fokusWert: "{x} % depuis la gauche, {y} % depuis le haut", fokusBild: "Placer le point focal dans l’image"
    },
    es: {
      hochladenKurz: "Subir", spName: "Nombre", titel: "Biblioteca",
      dateien: mehrzahl("{n} archivo", "{n} archivos"), ansicht: "Vista", liste: "Lista", raster: "Cuadrícula", neuerOrdner: "Nueva carpeta",
      dateienIn: "Archivos en «{o}»",
      leerTitel: "Aún no hay archivos", leerOrdner: "Esta carpeta está vacía", leer: "Arrastra archivos aquí o usa «Subir».",
      inPapierkorb: "Mover a la papelera",
      verschoben: "«{n}» movido a la papelera.", wiederhergestellt: "«{n}» restaurado.", oeffnen: "Abrir", ohneOrdner: "Sin carpeta",
      ordnerName: "Nombre de la carpeta", ordnerFeld: "p. ej. Fotos lectura", anlegen: "Crear", ordnerAngelegt: "Carpeta «{n}» creada.",
      nichtHochgeladen: mehrzahl("1 archivo no se ha subido.", "{n} archivos no se han subido."), teilsHochgeladen: "{ok} subidos, {fehler} no.", einzelheiten: "Detalles", nichtHochgeladenTitel: "No subidos",
      mehrHinweis: "Se muestran los {n} archivos modificados más recientemente.", weitereLaden: "Cargar más",
      hochgeladen: mehrzahl("1 archivo subido.", "{n} archivos subidos."), laedtHoch: "Subiendo: {a} de {b} · {p} %", liestEin: "Añadiendo archivos …", gespeichert: "Guardado: {ort}", hochladenFehler: "«{n}» no se ha subido: {f}",
      ziehenHier: "Soltar para subir", herunterladen: "Descargar", nameFeld: "Nombre del archivo",
      mOrdner: "Carpeta", mGroesse: "Tamaño", mMasse: "Dimensiones", masse: "{b} × {h} píxeles", mVerwendet: "Usado en", nirgends: "En ningún texto", schautNach: "Comprobando …", nichtFeststellbar: "No se ha podido determinar.", mHochgeladen: "Subido", art_bild: "Imagen", art_pdf: "PDF", art_doc: "Documento de texto", art_xls: "Tabla", art_audio: "Audio", art_video: "Vídeo", art_sonst: "Archivo",
      alt: "Texto alternativo (descripción de la imagen)", beschreibung: "Descripción", rechte: "Derechos", rechteFeld: "p. ej. foto propia, CC BY 4.0",
      fokus: "Punto focal", fokusText: "Elige el punto más importante de la imagen: haz clic en la imagen o usa los controles. Donde el sitio recorta una imagen (mosaicos, cuadrículas), este punto sigue visible. Público con la próxima publicación.",
      fokusX: "Horizontal", fokusY: "Vertical", fokusMitte: "Centro", fokusGespeichert: "Punto focal guardado.", fokusVorschau: "Así se recorta", fokusWert: "{x} % desde la izquierda, {y} % desde arriba", fokusBild: "Fijar el punto focal en la imagen"
    }
  });


  // ------------------------------------------------------------ Zustand der Seite
  var Z = { typ: P.medienFilter.lesen("bibliothek"), raster: !!(P.lesen && P.lesen("publisher.bibRaster") === "1"), ziehen: false, datei: null, ordnerName: "", ordnerFehler: null, ausstehend: null, hoch: null };

  // ------------------------------------------------------------ Daten
  var IKON = { bild: "file-image", pdf: "file-pdf", doc: "file-doc", xls: "file-xls", audio: "file-audio", video: "file-video", sonst: "file" };
  /** Die Art, die der Kern am Inhalt erkannt hat (`datei` und Unbekanntes: „sonst“). */
  function artVon(m) { return IKON[m.art] ? m.art : "sonst"; }
  /** Ein Medium des Kerns in der Form, mit der die Seite arbeitet. */
  function datei(m) {
    return { id: m.id, m: m, name: m.name, art: artVon(m), ordner: m.ordner || "", ordnerId: m.ordnerId || null,
      groesse: m.groesse || 0, erstellt: m.erstellt, geaendert: m.geaendert, papierkorb: !!m.papierkorb, typ: m.typ || "" };
  }
  function vorschauUrl(d) { return d.m.vorschau || "/api/medien/" + encodeURIComponent(d.id) + "/vorschau"; }
  function originalUrl(d) { return d.m.adresse || "/api/medien/" + encodeURIComponent(d.id); }
  /** Alle Dateien außerhalb des Papierkorbs; mit `gruppe` nur die einer Gruppe des
   *  Medientypfilters, gefiltert im Server (bibliothek_liste {typgruppe}). */
  function dateienLaden(gruppe) {
    var mit = gruppe && gruppe !== "alle", schluessel = "bib-medien" + (mit ? ":" + gruppe : "");
    var args = Object.assign({ papierkorb: false, anzahl: seite() }, P.medienFilter.argument(gruppe));
    var e = B.daten(schluessel, "bibliothek_liste", args);
    return { e: e, schluessel: schluessel, args: args, alle: (e.wert || []).filter(Boolean).map(datei) };
  }
  /* Der Kern liefert höchstens 5000 Dateien auf einmal (MAX_LISTE in src/medien.rs, docs/BEFEHLE.md);
   * „Weitere laden“ holt die nächste Seite hinter der letzten Datei und hängt sie an.
   * P.bibliothekSeite verkleinert die Seite nur für Abläufe mit wenigen Dateien. */
  var SEITE = 5000;
  function seite() { return P.bibliothekSeite || SEITE; }
  function mehrDa(D) { var l = D.e.wert || []; return D.e.status === "ok" && !D.e.ende && l.length > 0 && l.length % seite() === 0; }
  function weitereLaden(D) {
    var d = P.zustand.daten || {}, e = d[D.schluessel];
    if (!e || e.mehrLaeuft || !(e.wert || []).length) return;
    var letzte = e.wert[e.wert.length - 1];
    d[D.schluessel] = Object.assign({}, e, { mehrLaeuft: true }); P.planen();
    Verbindung.befehl("bibliothek_liste", Object.assign({}, D.args, { nach: { geaendert: letzte.geaendert, id: letzte.id } })).then(function (r) {
      var jetzt = d[D.schluessel];
      if (!jetzt || jetzt.wert !== e.wert) return;
      var da = {}; e.wert.forEach(function (x) { da[x.id] = 1; });
      d[D.schluessel] = Object.assign({}, jetzt, { wert: e.wert.concat(r.filter(function (x) { return !da[x.id]; })), ende: r.length < seite(), mehrLaeuft: false });
      P.planen();
    }, function (f) {
      var jetzt = d[D.schluessel];
      if (jetzt) d[D.schluessel] = Object.assign({}, jetzt, { mehrLaeuft: false });
      B.toast(B.fehlerText(f), null, true); P.planen();
    });
  }
  function mehrZeile(D) {
    if (!mehrDa(D)) return null;
    return h("div", { class: "bib-mehr", "data-k": "bib-mehr" }, h("p", null, t("bib.mehrHinweis", { n: P.zahl(D.e.wert.length) })),
      B.knopf({ text: t("bib.weitereLaden"), k: "bib-weitere", aus: !!D.e.mehrLaeuft, onClick: function () { weitereLaden(D); } }));
  }
  function neuLaden() {
    var d = P.zustand.daten || {};
    Object.keys(d).forEach(function (k) { if (/^bib-medien(:|$)/.test(k)) delete d[k]; });
    B.neuLaden("bib-ordner");
  }
  function typWaehlen(g) {
    Z.typ = P.medienFilter.GRUPPEN.indexOf(g) >= 0 ? g : "alle";
    P.medienFilter.merken("bibliothek", Z.typ);
    P.planen();
  }
  function ordnerListe(alle) {
    var e = B.daten("bib-ordner", "bibliothek_ordner");
    var namen = e.status === "ok" ? (e.wert || []).map(function (o) { return typeof o === "string" ? o : o.id||o.name; }) : [];
    alle.forEach(function(d){var key=e.status==="ok"?(d.ordnerId||P.bibOrdner.meta(d.ordner).id||d.ordner):d.ordner;if(d.ordner&&!d.papierkorb&&namen.indexOf(key)<0)namen.push(key);});
    return namen;
  }
  function datum(iso) { return P.zeit(iso, "datum"); }
  // ------------------------------------------------------------ Aktionen
  function befehlMit(name, args, rueck) {
    return Verbindung.befehl(name, args).then(null, function (f) { if (rueck) rueck(); P.planen(); B.fehlerToast(f); throw f; });
  }
  function papierkorb(d, rein) {
    d.m.papierkorb = rein; P.planen();
    befehlMit("bibliothek_papierkorb", { id: d.id, papierkorb: rein }, function () { d.m.papierkorb = !rein; }).then(function () {
      B.neuLaden("bib-ordner");
      B.toast(t(rein ? "bib.verschoben" : "bib.wiederhergestellt", { n: d.name }), rein ? function () { papierkorb(d, false); } : null);
    }, function () {});
  }
  var dateiwahl = null;
  function mitDialog() { var ws = P.zustand.werkstatt; return !!(ws && ws.dialog); }
  function hochladenWaehlen(ordner) {
    if (mitDialog()) { ueberDialog(ordner); return; }
    if (!dateiwahl) {
      dateiwahl = document.createElement("input");
      dateiwahl.type = "file"; dateiwahl.multiple = true; dateiwahl.className = "pb-unsichtbar"; dateiwahl.setAttribute("aria-hidden", "true"); dateiwahl.tabIndex = -1;
      dateiwahl.setAttribute("data-k", "bib-dateiwahl");
      document.body.appendChild(dateiwahl);
      dateiwahl.addEventListener("change", function () { hochladen(Array.prototype.slice.call(dateiwahl.files || []), dateiwahl.dataset.ordner || ""); dateiwahl.value = ""; });
    }
    dateiwahl.dataset.ordner = ordner || "";
    dateiwahl.click();
  }
  /** Über den Dialog des Systems: Der Kern liest die gewählten Dateien selbst von der Platte. */
  function ueberDialog(ordner) {
    if (Z.hoch) return;
    Z.hoch = { a: 0, b: 0, anteil: 0, ok: 0, dialog: true }; P.planen();
    Verbindung.werkstatt("werkstatt_bibliothek_hinzufuegen", { ordner: ordner || null }).then(function (r) {
      Z.hoch = null; neuLaden();
      ergebnis(((r && r.hochgeladen) || []).length, (r && r.fehler) || []);
    }, function (f) {
      Z.hoch = null; P.planen();
      // Ohne Programmfenster: Mit dem nächsten Stand wählt „Hochladen“ wieder im Fenster.
      if (f && f.code === "nicht_verfuegbar") Verbindung.werkstatt("werkstatt_stand", {}).then(P.werkstattUebernehmen, function () {});
      B.fehlerToast(f);
    });
  }
  /** Das Original über „Speichern unter“ (Programmfenster): auch Dateien, die für die Web-Engine zu
   *  groß wären. */
  function speichern(d, L) {
    Verbindung.werkstatt("werkstatt_bibliothek_speichern", { id: d.id }).then(function (r) {
      if (r && r.gespeichert) standSetzen(L, "gespeichert", t("bib.gespeichert", { ort: r.gespeichert }));
    }, function (f) { standSetzen(L, "fehler", B.fehlerText(f)); });
  }
  /** Eine Meldung für alle Dateien eines Hochladens: Jede Datei kommt für sich hinein, und was nicht
   *  hineinkam, nennt „Einzelheiten“ mit Namen und Grund ({name, text}). */
  function ergebnis(ok, fehler) {
    if (!fehler.length) { if (ok) B.toast(t("bib.hochgeladen", { n: ok })); return; }
    Z.fehler = fehler;
    var text = fehler.length === 1 && !ok ? t("bib.hochladenFehler", { n: fehler[0].name, f: fehler[0].text })
      : ok ? t("bib.teilsHochgeladen", { ok: P.zahl(ok), fehler: P.zahl(fehler.length) }) : t("bib.nichtHochgeladen", { n: fehler.length });
    B.toast(text, fehler.length === 1 && !ok ? null : { text: t("bib.einzelheiten"), k: "bib-fehler-zeigen", onClick: function () { P.setze({ offen: "bib:fehler" }); } }, true);
  }
  function fehlerDialog() {
    return B.dialog({
      titel: t("bib.nichtHochgeladenTitel"), icon: "warning-circle", breite: "560px", onSchliessen: B.schliessen,
      inhalt: h("ul", { class: "bib-fehlerliste", "data-k": "bib-fehlerliste" }, (Z.fehler || []).map(function (f) {
        return h("li", null, h("strong", null, f.name), h("span", null, f.text));
      }))
    });
  }
  /** Nacheinander hochladen (POST /api/medien, Feld „datei“ und „ordner“), jede Datei für sich. */
  function hochladen(dateien, ordner) {
    if (!dateien.length) return;
    var stand = Z.hoch = { a: 0, b: dateien.length, anteil: 0, ok: 0 }, fehler = [];
    P.planen();
    var i = 0;
    function naechste() {
      if (i >= dateien.length) {
        Z.hoch = null; neuLaden();
        ergebnis(stand.ok, fehler);
        return;
      }
      var f = dateien[i++]; stand.a = i; stand.anteil = 0; P.planen();
      Verbindung.hochladen("/api/medien", { datei: f, ordner: ordner || "" }, function (x) { stand.anteil = x; P.planen(); })
        .then(function () { stand.ok++; naechste(); }, function (fe) { fehler.push({ name: f.name, text: B.fehlerText(fe) }); naechste(); });
    }
    naechste();
  }
  function ordnerAnlegen() {
    var name = Z.ordnerName.trim();
    if (!name) return;
    Verbindung.befehl("bibliothek_ordner_anlegen", { name: name, eltern:Z.ordnerEltern||null }).then(function (o) {
      var n = (o && o.name) || name;
      Z.ordnerName = ""; Z.ordnerFehler = null; B.schliessen(); B.neuLaden("bib-ordner");
      B.toast(t("bib.ordnerAngelegt", { n: n }));
      P.navigiere("bibliothek", "ordner", o.id||n);
    }, function (f) { Z.ordnerFehler = B.fehlerText(f); P.planen(); });
  }

  // ------------------------------------------------------------ Fenster einer Datei
  var FELDER = ["name", "beschreibung", "rechte"];
  function oeffnen(id) {
    B.neuLaden("bib-meta:" + id);
    var L = Z.datei = { id: id, name: null, beschreibung: null, rechte: null, stand: null, verwendet: null };
    P.setze({ offen: "bib:datei" });
    verwendungLaden(L);
  }
  /** Der Stand im Fuß des Fensters („Gespeichert.“). Ist das Fenster schon zu, meldet sich ein Fehler
   *  unten wie überall. */
  function standSetzen(L, art, text) {
    L.stand = { art: art, text: text || t("txEin." + art) };
    if (art === "fehler" && !(Z.datei === L && B.istOffen("bib:datei"))) B.toast(text, null, true);
    P.planen();
  }
  /** Schickt eine Änderung und zeigt sie sofort; scheitert sie, gilt wieder der alte Stand, und die
   *  Eingabe bleibt zum Verbessern stehen. `felder`: was am Medium gleich wechselt. */
  function sichern(L, d, befehl, args, felder, zurueck) {
    var alt = {};
    Object.keys(felder).forEach(function (k) { alt[k] = d.m[k]; });
    Object.assign(d.m, felder);
    standSetzen(L, "speichert");
    return Verbindung.befehl(befehl, Object.assign({ id: d.id }, args)).then(function (m) {
      Object.keys(felder).forEach(function (k) { if (m && k in m) d.m[k] = m[k]; });
      standSetzen(L, "gespeichert");
    }, function (f) {
      Object.assign(d.m, alt);
      if (zurueck) zurueck();
      standSetzen(L, "fehler", B.fehlerText(f));
    });
  }
  /** Hält ein Textfeld fest: beim Verlassen, mit der Eingabetaste und beim Schließen. Ohne Namen gibt es
   *  keine Datei: Ein leeres Feld zeigt wieder den alten. */
  function festhalten(L, d, feld) {
    if (L[feld] == null) return;
    var alt = d.m[feld] || "", neu = L[feld].trim(), felder = {};
    L[feld] = null;
    if (neu === alt || (feld === "name" && !neu)) { P.planen(); return; }
    felder[feld] = neu;
    sichern(L, d, feld === "name" ? "bibliothek_umbenennen" : "bibliothek_angaben_setzen", felder, felder, function () { if (L[feld] == null) L[feld] = neu; });
  }
  /* Nach Kennung wie die Ordner selbst (ab 0.8.3). */
  function verschieben(L, d, ordnerId) {
    var ziel = ordnerId ? P.bibOrdner.meta(ordnerId) : null;
    sichern(L, d, "bibliothek_verschieben", { ordnerId: ordnerId || null }, { ordner: ziel ? ziel.name : "", ordnerId: ordnerId || null }).then(function () { B.neuLaden("bib-ordner"); });
  }
  function dateiZu(L, d) {
    if (d && !d.papierkorb) FELDER.forEach(function (f) { festhalten(L, d, f); });
    Z.datei = null; B.schliessen();
  }

  /** „Verwendet in“: die Texte, in denen die Datei steht (Titelbild oder Block), sagt der Kern. */
  function verwendungLaden(L) {
    function fertig(v) { if (Z.datei === L) { L.verwendet = v; P.planen(); } }
    Verbindung.befehl("bibliothek_verwendung", { id: L.id }).then(fertig, function () { fertig("fehler"); });
  }

  // Die Maße kennt der Browser, sobald die Vorschau geladen ist (sie steht in voller Größe da).
  var masse = {};
  function bildKnoten(d, klasse) {
    return h("img", { src: vorschauUrl(d), alt: "", class: klasse || null, loading: "lazy",
      onError: function (e) { var el = e.target; if (el.dataset.ersatz) return; el.dataset.ersatz = "1"; el.replaceWith(icon(IKON[d.art])); } });
  }
  /** Das Bild im Fenster; es verrät die Maße. */
  function grossesBild(d) {
    var n = bildKnoten(d);
    n.loading = "eager";
    n.addEventListener("load", function () { if (masse[d.id] || !n.naturalWidth) return; masse[d.id] = { b: String(n.naturalWidth), h: String(n.naturalHeight) }; P.planen(); });
    return n;
  }
  /** Ein Textfeld des Fensters: gehalten wird die Eingabe in L, gesichert beim Verlassen. */
  function feldZeile(L, d, feld, titel, o) {
    var k = "bib-" + feld;
    var attr = Object.assign({ class: "input", "data-k": k, disabled: d.papierkorb || null, autocomplete: "off",
      onInput: function (e) { L[feld] = e.target.value; },
      onBlur: function () {
        // Ein Neuaufbau ersetzt das Feld; erst ein echtes Verlassen hält die Eingabe fest.
        setTimeout(function () { var a = document.activeElement; if (Z.datei === L && !(a && a.dataset && a.dataset.k === k)) festhalten(L, d, feld); }, 0);
      } }, o || {});
    var wert = L[feld] != null ? L[feld] : d.m[feld] || "";
    return h("label", { class: "pb-feld" }, h("span", { class: "pb-label" }, titel),
      attr.rows ? h("textarea", attr, wert) : h("input", Object.assign(attr, { value: wert, onKeydown: function (e) { if (e.key === "Enter") { e.preventDefault(); festhalten(L, d, feld); } } })));
  }
  function ordnerFeld(L, d) {
    var l = P.bibOrdner.liste().map(function (o) { return { id: o.id, name: P.bibOrdner.pfad(o.id).map(function (x) { return x.name; }).join(" / ") }; })
      .sort(function (a, b) { return a.name.localeCompare(b.name, P.sprache()); });
    var jetzt = d.m.ordnerId || (d.m.ordner && P.bibOrdner.meta(d.m.ordner).id) || "";
    return h("label", { class: "pb-feld" }, h("span", { class: "pb-label" }, t("bib.mOrdner")),
      h("select", { class: "input", "data-k": "bib-ordner-wahl", disabled: d.papierkorb || null, onChange: function (e) { verschieben(L, d, e.target.value); } },
        [{ id: "", name: t("bib.ohneOrdner") }].concat(l).map(function (o) { return h("option", { value: o.id, selected: o.id === jetzt || null }, o.name); })));
  }
  function verwendetIn(L) {
    var v = L.verwendet;
    if (!v) return t("bib.schautNach");
    if (v === "fehler") return t("bib.nichtFeststellbar");
    if (!v.length) return t("bib.nirgends");
    return h("ul", { class: "bib-verwendet" }, v.map(function (x) { return h("li", null, h("a", { href: P.adresse("text", x.id), "data-k": "bib-in-" + x.id }, x.titel || t("r.ohneTitel"))); }));
  }
  /** Das Fenster einer Datei: links die Vorschau (nur Bilder), daneben Name, Beschreibung, Rechte, Ordner,
   *  Angaben und „Verwendet in“; unten die Handlungen. Der Titel nennt die Art, der Name steht im Feld. */
  function dateiFenster(alle) {
    var L = Z.datei;
    var d = alle.find(function (x) { return x.id === L.id; });
    // Kennt die Liste die Datei nicht (etwa aus dem Papierkorb), kommen ihre Angaben einzeln.
    var e = d ? null : B.daten("bib-meta:" + L.id, "bibliothek_datei_angaben", { id: L.id });
    if (!d && e.status === "ok") d = datei(e.wert);
    function zu() { dateiZu(L, d); }
    if (!d) return B.fenster({ k: "bib-datei", titel: t("bib.art_sonst"), icon: IKON.sonst, breite: "520px", onSchliessen: zu, inhalt: B.jeNach(e, t("bib.art_sonst"), function () { return null; }) });
    var bild = d.art === "bild", m = masse[d.id], s = L.stand;
    var angaben = [[t("bib.mGroesse"), P.groesse(d.groesse)], m ? [t("bib.mMasse"), t("bib.masse", m)] : null, [t("bib.mHochgeladen"), datum(d.erstellt)], [t("bib.mVerwendet"), verwendetIn(L)]].filter(Boolean);
    return B.fenster({
      k: "bib-datei", titel: t("bib.art_" + d.art), icon: IKON[d.art], breite: bild ? "960px" : "520px", klasse: "bib-datei", onSchliessen: zu,
      inhalt: h("div", { class: "bib-datei-teile", "data-bild": bild ? "1" : null },
        bild ? (P.websiteAn() && !d.papierkorb ? fokusAnsicht(d) : h("div", { class: "bib-bild", "data-k": "bib-vorschau" }, P.bleibend("bib-gross:" + d.id, function () { return h("div", { style: "display:contents" }, grossesBild(d)); }))) : null,
        h("div", { class: "bib-datei-angaben" },
          feldZeile(L, d, "name", t("bib.nameFeld")),
          feldZeile(L, d, "beschreibung", t(bild ? "bib.alt" : "bib.beschreibung"), { rows: 3, maxlength: 2000 }),
          feldZeile(L, d, "rechte", t("bib.rechte"), { maxlength: 200, placeholder: t("bib.rechteFeld") }),
          ordnerFeld(L, d),
          h("dl", { class: "bib-datei-liste" }, angaben.map(function (x) { return [h("dt", null, x[0]), h("dd", null, x[1])]; })))),
      fuss: [
        d.papierkorb ? null : B.knopf({ icon: "trash", text: h("span", null, t("bib.inPapierkorb")), k: "bib-datei-papierkorb", klasse: "bib-datei-links", titel: t("bib.inPapierkorb"), onClick: function () { zu(); papierkorb(d, true); } }),
        h("span", { class: "bib-datei-stand", "data-k": "bib-stand", "data-art": s ? s.art : null, role: s && s.art === "fehler" ? "alert" : "status" }, s ? [icon(s.art === "fehler" ? "warning-circle" : s.art === "speichert" ? "circle-notch" : "check-circle"), h("span", null, s.text)] : null),
        mitDialog() ? h("button", { type: "button", class: "btn btn-secondary", "data-k": "bib-speichern", onClick: function () { speichern(d, L); } }, icon("download-simple"), t("bib.herunterladen"))
          : h("a", { class: "btn btn-secondary", href: originalUrl(d), download: d.name, "data-k": "bib-herunterladen" }, icon("download-simple"), t("bib.herunterladen")),
        h("button", { type: "button", class: "btn btn-primary", "data-k": "bib-datei-fertig", "data-autofokus": "1", onClick: zu }, t("txEin.fertig"))]
    });
  }
  /** Bild mit Bildausschnitt (Fokuspunkt): Klick ins Bild
   *  (Maus, Stift, Finger) oder die beiden Regler (Tastatur, Screenreader) setzen ihn in Prozent.
   *  Zugeklappt steht nur das Bild da; „Bildausschnitt“ zeigt Marke, Regler und Zuschnitte. Ohne
   *  Website-Funktion gibt es ihn nicht: Nur die Website beschneidet Bilder.
   *  Bild, Marke, Regler, Zuschnitte und Ansage sind ein bleibender Knoten (P.bleibend) und ändern
   *  sich selbst: Ein Neuaufbau der Seite risse sonst den Regler mitten in der Bewegung ab.
   *  Gespeichert wird kurz nach der letzten Änderung (bibliothek_fokus_setzen), still mit einem
   *  Vermerk neben „Mitte“ und in der Ansage statt einer Meldung je Schritt. Die zwei Zuschnitte
   *  zeigen, wie die Website beschneidet (quadratisch und breit). */
  function fokusAnsicht(d) {
    return P.bleibend("bib-fokus:" + d.id, function () { return fokusBauen(d); });
  }
  function fokusBauen(d) {
    var x = 50, y = 50, timer = null, nr = 0;
    var marke = h("span", { class: "bib-fokus-marke", "aria-hidden": "true" });
    var ohne = function (e) { e.target.hidden = true; };
    var proben = [h("img", { src: vorschauUrl(d), alt: "", style: "width:84px", onError: ohne }), h("img", { src: vorschauUrl(d), alt: "", style: "width:150px", onError: ohne })];
    var regler = {}, werte = {};
    function regelzeile(achse, name) {
      var id = "bib-fokus-" + achse;
      regler[achse] = h("input", { id: id, type: "range", min: "0", max: "100", step: "1", "data-k": id,
        onInput: function (e) { var v = +e.target.value; if (achse === "x") setzen(v, y, false); else setzen(x, v, false); } });
      werte[achse] = h("span", { "aria-hidden": "true" });
      return [h("label", { for: id }, name), regler[achse], werte[achse]];
    }
    var ok = h("span", { class: "bib-fokus-ok", "data-k": "bib-fokus-ok", "aria-hidden": "true", hidden: "" }, icon("check"), t("bib.fokusGespeichert"));
    var stand = h("p", { class: "pb-unsichtbar", role: "status", "aria-live": "polite", "data-k": "bib-fokus-stand" });
    var auf = false;
    var flaeche = h("span", { class: "bib-fokus-flaeche", "data-k": "bib-fokus-flaeche",
      onClick: function (e) { if (!auf) return; var r = e.currentTarget.getBoundingClientRect(); if (r.width && r.height) setzen((e.clientX - r.left) / r.width * 100, (e.clientY - r.top) / r.height * 100, true); } },
      grossesBild(d), marke);
    var schalter = h("button", { type: "button", class: "btn btn-ghost pb-knopf bib-fokus-schalter", "data-k": "bib-fokus-auf", "aria-expanded": "false", "aria-controls": "bib-fokus-teil",
      onClick: function () { auf = !auf; aufzeigen(); } }, icon("crosshair-simple"), h("span", null, t("bib.fokus")), icon("caret-down", null, { kraeftig: true, class: "pb-chevron" }));
    var teil = h("div", { class: "bib-fokus-teil", id: "bib-fokus-teil", hidden: "" },
        h("p", { class: "bib-fokus-text" }, t("bib.fokusText")),
        h("div", { class: "bib-fokus-regler" }, regelzeile("x", t("bib.fokusX")), regelzeile("y", t("bib.fokusY"))),
        h("div", { class: "bib-fokus-proben" },
          h("span", { class: "pb-label", style: "flex-basis:100%" }, t("bib.fokusVorschau")),
          proben,
          B.knopf({ icon: "crosshair-simple", text: t("bib.fokusMitte"), k: "bib-fokus-mitte", onClick: function () {
            clearTimeout(timer);
            if (!d.m.fokus && x === 50 && y === 50) return;
            anzeigen(null, false); speichern(null);
          } }),
          ok),
        stand);
    function aufzeigen() {
      schalter.setAttribute("aria-expanded", String(auf)); teil.hidden = !auf; marke.hidden = !auf;
      if (auf) flaeche.title = t("bib.fokusBild"); else flaeche.removeAttribute("title");
    }
    var knoten = h("section", { class: "bib-fokus", "aria-label": t("bib.fokus") }, h("div", { class: "bib-bild", "data-k": "bib-vorschau" }, flaeche), schalter, teil);
    /** Zeigt einen Fokus (null: Mitte) an Marke, Reglern, Zuschnitten und in der Ansage. */
    function anzeigen(f, gespeichert) {
      x = f ? f.x : 50; y = f ? f.y : 50;
      marke.style.left = x + "%"; marke.style.top = y + "%";
      proben.forEach(function (b) { b.style.objectPosition = x + "% " + y + "%"; });
      [["x", x], ["y", y]].forEach(function (a) {
        regler[a[0]].value = String(a[1]); regler[a[0]].setAttribute("aria-valuetext", a[1] + " %"); werte[a[0]].textContent = a[1] + " %";
      });
      ok.hidden = !gespeichert;
      stand.textContent = t("bib.fokusWert", { x: x, y: y }) + (gespeichert ? " " + t("bib.fokusGespeichert") : "");
    }
    function setzen(nx, ny, sofort) {
      var neu = { x: Math.max(0, Math.min(100, Math.round(nx))), y: Math.max(0, Math.min(100, Math.round(ny))) };
      anzeigen(neu, false);
      clearTimeout(timer);
      timer = setTimeout(function () { speichern(neu); }, sofort ? 0 : 500);
    }
    function speichern(fokus) {
      var mein = ++nr, alt = d.m.fokus || null;
      d.m.fokus = fokus;
      Verbindung.befehl("bibliothek_fokus_setzen", { id: d.id, fokus: fokus }).then(function (m) {
        if (m) Object.assign(d.m, m);
        if (mein === nr) anzeigen(d.m.fokus || null, true);
      }, function (f) {
        d.m.fokus = alt;
        if (mein === nr) anzeigen(alt, false);
        B.fehlerToast(f);
      });
    }
    anzeigen(d.m.fokus || null, false); aufzeigen();
    return knoten;
  }

  // ------------------------------------------------------------ Bausteine der Seite
  function symbol(d, klein) {
    return d.art === "bild" ? bildKnoten(d, klein ? "bib-mini" : null) : icon(IKON[d.art]);
  }
  /** Am Ende einer Zeile und an jeder Kachel das Menü „⋯“ wie unter Alle Texte (bis 1.0.0 ein Papierkorb, der nur beim
   *  Überfahren erschien): Öffnen, In den Papierkorb. Der Papierkorb fragt nicht, die Meldung bietet
   *  „Rückgängig“. */
  function zeilenMenue(d) {
    return B.zeilenMenue({ id: "bib:" + d.id, k: "bib-mehr-" + d.id, name: t("b.mehr") + ": " + d.name,
      eintraege: [{ icon: IKON[d.art], text: t("bib.oeffnen"), k: "bib-oeffnen-" + d.id, onClick: function () { oeffnen(d.id); } }, "-",
        { icon: "trash", text: t("bib.inPapierkorb"), k: "bib-papierkorb-" + d.id, onClick: function () { papierkorb(d, true); } }] });
  }
  /* Als Tabelle (B.tabelle): Name (Vorschau, öffnet die Datei), Ordner, Hochgeladen, Größe; die
   * Ordner der Ebene stehen als eigene Zeilen oben. */
  function zeile(d) {
    return { id: d.id, attr: { class: "bib-zeile",onClick:function(e){if(e.defaultPrevented||e.metaKey||e.ctrlKey||e.shiftKey||e.altKey||e.target.closest("button,a,input,select,textarea"))return;oeffnen(d.id);} },
      zellen: {
        name: h("button", { type: "button", class: "bib-zeile-haupt", onClick: function () { oeffnen(d.id); }, title: t("bib.oeffnen") + ": " + d.name },
          symbol(d, true), h("span", { class: "bib-name" }, d.name)),
        ordner: d.ordner || t("bib.ohneOrdner"), erstellt: datum(d.erstellt), groesse: P.groesse(d.groesse)
      },
      aktion: zeilenMenue(d) };
  }
  function ordnerZeile(o, n) {
    var m=P.bibOrdner.meta(o);
    function gehe(e){if(e&&(e.metaKey||e.ctrlKey||e.shiftKey))return;if(e){e.preventDefault();e.stopPropagation();}P.navigiere("bibliothek","ordner",m.id||o);}
    return {id:"ordner:"+(m.id||o),attr:Object.assign({class:"bib-ordner",onClick:gehe},P.bibOrdner.attribute(o)),zellen:{
      name:h("a",{class:"pb-zelle pb-zelle-link bib-ordner-link",href:P.adresse("bibliothek","ordner",m.id||o),onClick:gehe},P.bibOrdner.symbol(o),h("span",{class:"pb-zelle-text"},h("span",null,m.name),h("small",null,t("bib.dateien",{n:n})))),ordner:"",erstellt:"",groesse:""},aktion:P.bibOrdner.knopf(o)};
  }

  function kachel(d) {
    return h("div", { class: "bib-kachel" },
      h("button", { type: "button", class: "bib-kachel-haupt", onClick: function () { oeffnen(d.id); }, title: t("bib.oeffnen") + ": " + d.name },
        h("span", { class: "bib-kachel-bild" }, symbol(d, false)),
        h("b", { class: "bib-kachel-name", title: d.name }, d.name), h("small", null, P.groesse(d.groesse) + " · " + datum(d.erstellt))), h("div", { class: "bib-kachel-mehr" }, zeilenMenue(d)));
  }
  function ordnerKachel(o,n){var m=P.bibOrdner.meta(o);return h("div",Object.assign({class:"bib-ordner bib-ordner-kachel"},P.bibOrdner.attribute(o)),
    h("a",{href:P.adresse("bibliothek","ordner",m.id||o)},P.bibOrdner.symbol(o),h("span",{class:"bib-ordner-text"},h("b",{class:"bib-kachel-name",title:m.name},m.name),h("small",null,t("bib.dateien",{n:n})))),P.bibOrdner.knopf(o));}

  function dateiListe(liste, ordnerZeilen, name) {
    if (Z.raster) return [ordnerZeilen.length ? h("div", { class: "bib-ordner-raster" }, ordnerZeilen.map(function (x) { return ordnerKachel(x.o, x.n); })) : null,
      liste.length ? h("div", { class: "bib-raster", role: "list", "aria-label": name }, liste.map(function (d) { return h("div", { role: "listitem", class: "bib-raster-platz" }, kachel(d)); })) : null];
    return B.tabelle({ name: name, k: "bib-tabelle",
      // Wird es eng (etwa mit offenem Filter), weicht zuerst der Ordner: Datum und Größe sagen mehr.
      spalten: [{ id: "name", titel: t("bib.spName") }, { id: "ordner", titel: t("bib.mOrdner"), prio: 3 }, { id: "erstellt", titel: t("bib.mHochgeladen"), prio: 2 },
        { id: "groesse", titel: t("bib.mGroesse"), prio: 2, rechts: true }],
      zeilen: ordnerZeilen.map(function (x) { return ordnerZeile(x.o, x.n); }).concat(liste.map(zeile)) });
  }
  function ansichtUmschalter() {
    return B.umschalter([
      { icon: "list", titel: t("bib.liste"), an: !Z.raster, k: "bib-liste", onClick: function () { Z.raster = false; P.merken("publisher.bibRaster", ""); P.planen(); } },
      { icon: "squares-four", titel: t("bib.raster"), an: Z.raster, k: "bib-raster", onClick: function () { Z.raster = true; P.merken("publisher.bibRaster", "1"); P.planen(); } }
    ], t("bib.ansicht"));
  }
  function ordnerDialog() {
    var leer = !Z.ordnerName.trim();
    return B.fenster({
      k: "bib-ordner-neu", titel: t("bib.neuerOrdner"), icon: "folder-plus", breite: "480px", onSchliessen: B.schliessen,
      inhalt: [h("label", { class: "pb-feld" }, h("span", { class: "pb-label" }, t("bib.ordnerName")),
        h("input", { class: "input", "data-k": "bib-ordnername", "data-autofokus": "1", maxlength: 120, autocomplete: "off", value: Z.ordnerName, placeholder: t("bib.ordnerFeld"), "aria-describedby": Z.ordnerFehler ? "bib-ordner-fehler" : null,
          onInput: function (e) { var vorher = !Z.ordnerName.trim(); Z.ordnerName = e.target.value; if (vorher !== !Z.ordnerName.trim()) P.planen(); },
          onKeydown: function (e) { if (e.key === "Enter") ordnerAnlegen(); } })),
        Z.ordnerFehler ? h("p", { class: "bib-fehler", id: "bib-ordner-fehler", role: "alert" }, Z.ordnerFehler) : null],
      fuss: h("button", { type: "button", class: "btn btn-primary", "data-k": "bib-ordner-anlegen", disabled: leer || null, onClick: ordnerAnlegen }, t("bib.anlegen"))
    });
  }
  function hochStand() {
    var s = Z.hoch; if (!s) return null;
    if (s.dialog) return h("div", { class: "bib-hoch", role: "status" }, h("span", null, t("bib.liestEin")));
    var p = Math.round(((s.a - 1 + s.anteil) / s.b) * 100);
    return h("div", { class: "bib-hoch", role: "status" }, h("span", null, t("bib.laedtHoch", { a: s.a, b: s.b, p: p })), h("span", { class: "bib-fortschritt" }, h("span", { style: "width:" + p + "%" })));
  }
  // ------------------------------------------------------------ Wege
  function ansicht(weg) {
    if (weg.teile[0] !== "ordner") return { ordner: null, ordnerId: null };
    var m = P.bibOrdner.meta(weg.teile[1]);
    return { ordner: m.name || null, ordnerId: m.id || null };
  }
  function ausstehend() {
    if (Z.ausstehend) { var id = Z.ausstehend; Z.ausstehend = null; oeffnen(id); }
  }

  P.bibliothek = {
    neuLaden: neuLaden,
    /** Das Symbol einer Datei (für den Papierkorb). */
    symbol: function (m) { return IKON[artVon(m)]; },
    oeffnen: function (id) {
      Z.ausstehend = id;
      if (P.zustand.weg && P.zustand.weg.name === "bibliothek") ausstehend();
      else P.navigiere("bibliothek");
    }
  };

  function neuerOrdner(v){Z.ordnerName="";Z.ordnerFehler=null;Z.ordnerEltern=v.ordnerId||null;P.setze({offen:"bib:ordner"});}
  function medienFilterSpalte(alle){return h("div",{class:"bib-filter",role:"group","aria-label":t("mtf.typ")},P.medienFilter.GRUPPEN.map(function(g){var icons={alle:"files",bild:"image",pdf:"file-pdf",audio:"music-notes",video:"film-strip",dokument:"file-text",sonstige:"file"};return B.check({titel:h("span",{class:"bib-filter-name"},icon(icons[g]),t("mtf."+g)),an:Z.typ===g,zahl:g==="alle"?alle.filter(function(d){return !d.papierkorb;}).length:alle.filter(function(d){return !d.papierkorb&&d.m.typgruppe===g;}).length,onClick:function(){typWaehlen(g);}});}));}

  // Der Weg: „Bibliothek“ aus dem Register, dahinter die Ordner; der offene Ordner ist der Titel, die
  // darüber sind die Brotkrumen. Sie nehmen Ordner per Ziehen auf (der Rahmen übernimmt ihre Angaben).
  P.seite("bibliothek", {
    umleiten: function (weg) { return weg.teile[0] === "papierkorb" ? ["texte", "papierkorb"] : null; },
    krumen: function (weg) {
      var v = ansicht(weg);
      var k = [{ text: t("bib.titel"), knoten: "bibliothek", ziel: ["bibliothek"], attr: {
        onDragover: function (e) { if (e.dataTransfer && Array.from(e.dataTransfer.types).includes("application/x-publisher-ordner")) { e.preventDefault(); e.dataTransfer.dropEffect = "move"; } },
        onDrop: function (e) { var id = e.dataTransfer && e.dataTransfer.getData("application/x-publisher-ordner"); if (id) { e.preventDefault(); P.bibOrdner.bewegen(P.bibOrdner.meta(id), null).catch(function () {}); } }
      } }];
      var pfad = v.ordnerId ? P.bibOrdner.pfad(v.ordnerId) : [];
      pfad.forEach(function (o) { var a = P.bibOrdner.attribute(o); k.push({ text: o.name, icon: "folder-simple", ziel: ["bibliothek", "ordner", o.id], attr: { onDragover: a.onDragover, onDrop: a.onDrop, onDragleave: a.onDragleave } }); });
      if (v.ordner && !pfad.length) k.push({ text: v.ordner, icon: "folder-simple" });
      return k;
    },
    // Der Medientypfilter bleibt beim Betreten und beim Wechsel des Ordners (Sitzung).
    betreten: function () { neuLaden(); Z.typ = P.medienFilter.lesen("bibliothek"); ausstehend(); },
    wechsel: function () { ausstehend(); },
    bau: function (weg) {
      var v = ansicht(weg);
      // Die Zahlen im Baum sind die aller Dateien; der Inhalt zeigt die Gruppe des Filters.
      var D = dateienLaden(), alle = D.alle;
      var F = Z.typ === "alle" ? D : dateienLaden(Z.typ);
      var ordner = ordnerListe(alle);
      var typ = Z.typ;

      var inhalt = B.jeNach(F.e, t("bib.titel"), function () {
        var flebend = F.alle.filter(function (d) { return !d.papierkorb; });
        // Die zuletzt hinzugefügten Dateien zuerst (docs/VEREINFACHUNG.md 4.9).
        var zeilen = flebend.filter(function (d) { return v.ordnerId ? d.ordnerId === v.ordnerId : v.ordner ? d.ordner === v.ordner : !d.ordner; })
          .sort(function (a, b) { return String(b.erstellt || "").localeCompare(String(a.erstellt || "")) || String(a.id).localeCompare(String(b.id)); });
        // Mit Filter zeigt die Übersicht nur Ordner, in denen es Treffer gibt, mit deren Zahl.
        var ordnerZahl = function(o){var m=P.bibOrdner.meta(o);return flebend.filter(function(d){return d.ordnerId?P.bibOrdner.enthaelt(m.id,d.ordnerId):d.ordner===m.name;}).length;};
        var gezeigteOrdner = typ === "alle" ? ordner : ordner.filter(function (o) { return ordnerZahl(o) > 0; });
        var ordnerZeilen = gezeigteOrdner.filter(function (o) { return (P.bibOrdner.meta(o).eltern || null) === (v.ordnerId || null); }).map(function (o) { return { o: o, n: ordnerZahl(o) }; });
        var name = v.ordner ? t("bib.dateienIn", { o: v.ordner }) : t("bib.titel");
        // Ab 0.8.3 zählen auch Ordner mit passenden Dateien in Unterordnern als Treffer (BIBLIOTHEK-0.8.0).
        var nullTreffer = typ !== "alle" && !zeilen.length && !ordnerZeilen.length;
        return [
          hochStand(),
          nullTreffer ? P.medienFilter.leer({ k: "bib-typ-leer", onZuruecksetzen: function () { typWaehlen("alle"); } }) : null,
          nullTreffer ? null : zeilen.length || ordnerZeilen.length ? dateiListe(zeilen, ordnerZeilen, name) : B.leer({ k: "bib-leer", titel: t(v.ordner ? "bib.leerOrdner" : "bib.leerTitel"), text: t("bib.leer"),
            icon: v.ordner ? "folder-simple" : "folders",
            primaer: { icon: "upload-simple", text: t("bib.hochladenKurz"), k: "bib-leer-hochladen", onClick: function () { hochladenWaehlen(v.ordner); } } }),
          mehrZeile(F)
        ];
      }, { skelett: 6, k: "bib-skelett", art: Z.raster ? "kacheln" : "liste" });

      // Hochladen ist die Hauptaktion, „Neuer Ordner …“ steht daneben. Der Medientyp steht in der
      // Kontextspalte, rechts Liste oder Raster; Ordner und Rückweg stehen im Inhalt.
      return [B.seite({ titelOben: true,
        titel: v.ordner || t("bib.titel"), icon: v.ordnerId ? P.bibOrdner.symbol(v.ordnerId) : v.ordner ? "folder-simple" : "books", scroll: "bib", werkzeugName: t("bib.titel"),
        // Ein fertiger Knoten: So bleibt der Knopf auch auf dem Handy sichtbar statt im Menü „⋯“, dort als
        // Symbol, damit Ansicht, Filter und beide Knöpfe in eine Zeile passen.
        aktionen: B.knopf({ icon: "folder-plus", text: h("span", null, t("bib.neuerOrdner") + " …"), aria: t("bib.neuerOrdner") + " …", k: "bib-ordner-neu-knopf", klasse: "pb-umrandet", onClick: function () { neuerOrdner(v); } }),
        primaer: { icon: "upload-simple", text: t("bib.hochladenKurz"), k: "bib-hinzu", onClick: function () { hochladenWaehlen(v.ordner); } },
        ansicht: [ansichtUmschalter()],
        rechts:{titel:t("mtf.typ"),inhalt:function(){return medienFilterSpalte(alle);},offen:false,umschalter:{text:t("ord.filter"),icon:"funnel"},k:"bib-filter-spalte"},
        // Die Zahl steht wie in den anderen Listen hinter dem Titel (bis 1.0.0 allein in einer Fußleiste):
        // oben alle Dateien, in einem Ordner seine, samt Unterordnern; mit Medientyp nur die passenden.
        // Solange „Weitere laden“ noch etwas holen kann, ist die Zahl nicht bekannt und fehlt.
        anzahl: F.e.status === "ok" && !mehrDa(F) ? F.alle.filter(function (d) { return !d.papierkorb && (!v.ordner || (d.ordnerId ? !!v.ordnerId && P.bibOrdner.enthaelt(v.ordnerId, d.ordnerId) : d.ordner === v.ordner)); }).length : null,
        inhaltAttr: {
          class: "bib-inhalt", "data-ziehen": Z.ziehen ? "1" : null, "data-ziehen-text": t("bib.ziehenHier"),
          onDragover: function (e) { if (!e.dataTransfer || Array.prototype.indexOf.call(e.dataTransfer.types || [], "Files") < 0) return; e.preventDefault(); e.dataTransfer.dropEffect = "copy"; if (!Z.ziehen) { Z.ziehen = true; P.planen(); } },
          onDragleave: function (e) { if (Z.ziehen && (!e.relatedTarget || !e.currentTarget.contains(e.relatedTarget))) { Z.ziehen = false; P.planen(); } },
          onDrop: function (e) { if (!e.dataTransfer || !e.dataTransfer.files || !e.dataTransfer.files.length) return; e.preventDefault(); Z.ziehen = false; P.planen(); hochladen(Array.prototype.slice.call(e.dataTransfer.files), v.ordner); }
        },
        inhalt: inhalt
      }),
        B.istOffen("bib:datei") && Z.datei ? dateiFenster(alle) : null,
        B.istOffen("bib:ordner") ? ordnerDialog() : null,
        B.istOffen("bib:fehler") ? fehlerDialog() : null,
        P.bibOrdner.fenster()];
    }
  });
})();
