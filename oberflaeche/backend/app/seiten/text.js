/* Publisher · Schreiben › Texte › ein Text.
 *
 * Der Editor: oben der Kopf mit dem Titel und dem Stand auf der Website daneben, darunter eine Zeile mit
 * Werkzeugen (ab 1.0.0, davor ein Menüband wie in Word): Rückgängig, Formatvorlage, Fett, Kursiv, Link,
 * Listen, Ausrichtung, Bild, Tabelle, „Einfügen“, rechts Vorschau, Exportieren (Word, PDF, Drucken) und
 * „Mehr“ mit allem Seltenen. Darunter das Blatt (Weblayout fließend, Drucklayout im A4-Format mit Seiten
 * und Zoom), ganz unten die Statusleiste mit Wörtern, Ansicht, Zoom und Speicherstand. Beide
 * Seitenleisten sind beim ersten Öffnen zu; rechts stehen die Angaben (Veröffentlichung, Kurzbeschreibung,
 * Titelbild, Kategorien, Passwort, weitere Angaben, Gliederung), jede eine Karte zum Aufklappen und nur,
 * wenn sie für den Text gilt.
 *
 * Eingefügt wird über eine Galerie („Einfügen“, „+“ an der leeren Zeile) oder mit „/“ am Zeilenanfang.
 * „Vorschau“ zeigt statt des Blatts die Seite, wie die Website sie zeichnet. Das Vollbild blendet
 * Seitenleiste und Kopfzeile aus; Esc beendet es (erst, wenn kein Menü oder Fenster es braucht).
 *
 * Auf dem Handy füllt der Text die Breite, die Werkzeugleiste klebt unten über der Bildschirmtastatur und
 * trägt auch die Aktionen des Blocks (am Computer der Griff links neben ihm).
 *
 * Wege: /admin/text/<id>.
 * /admin/text/<id>/stelle/<blockId> öffnet den Editor bei diesem Block, markiert ihn und rollt ihn
 * in den Blick: der Sprung aus der Suche. Fehlt der Block inzwischen, sagt es eine Meldung.
 *
 * Ein Text hat eine Sprache, die der Website (E33); `sprache` im Textkopf setzt nur `lang`.
 *
 * Bearbeitungsmodell: der Text ist eine Liste von Blöcken mit festen
 * Kennungen (der Server behält sie). Jeder Block wird einzeln bearbeitet;
 * die editierbaren Knoten überstehen den Neuaufbau (`P.bleibend`), Fokus und
 * Auswahl werden nach jedem Zeichnen wiederhergestellt. Enter teilt einen
 * Absatz, Rücktaste am Anfang verbindet ihn mit dem vorigen, Überschrift,
 * Zitat und Liste kommen aus der Werkzeugleiste.
 *
 * Speichern: etwa 1,5 s nach der letzten Eingabe `text_speichern`
 * {id, revision, titel, bloecke[, kategorien]}. Das schützt vor einem Absturz, entscheidet aber
 * nichts (ab 1.4.0): Was sich seit dem Öffnen oder dem letzten „Speichern“ geändert hat, gilt als noch
 * nicht gespeichert (d.basis, d.offen), und vor dem Schließen fragt Publisher danach (app/schliessen.js).
 * „Gespeichert“ erscheint erst nach „Speichern“ oder „Veröffentlichen“, und erst, wenn der Server die
 * neue Revision bestätigt hat. Antwortet er mit
 * `konflikt` (details {id, revision, geaendert}), wird nichts überschrieben:
 * ein Dialog bietet an, die aktuelle Version mit `text_lesen` zu laden (und
 * die eigene vorher in die Zwischenablage zu kopieren).
 *
 * Wo der Text erscheint, sagt das Seitenfeld (app/textstatus.js, dazu der Beitragsschutz aus
 * app/beitragsschutz.js); hinaus geht er mit „Veröffentlichen“ oben rechts. Kurzbeschreibung,
 * Einordnung und Angaben gehen mit text_speichern, Ort, Titelbild und Passwort mit eigenen Befehlen.
 *
 * Befehle: text_lesen, text_speichern {…, beschreibung?}, text_versionen, text_version_lesen,
 * text_vorschaubild_setzen, taxonomie_liste.
 *
 * Blockdaten: ueberschrift {ebene: 1|2|3|4}, liste {nummeriert}, spalten
 * {rechts}, alle Textblöcke {ausrichtung: "links"|"zentriert"|"blocksatz"}, zitat {von} (Quelle);
 * ab 0.1.7 galerie {anordnung?, spalten, bilder:[{medien, alt?, unterschrift?, blasen?}]}, bild_text
 * {bildseite?: "rechts"} und einbettung {adresse,
 * titel?} (Bausteine in app/bloecke.js; Bilder aus bibliothek_liste, Adresse über
 * einbettung_pruefen). Angaben ([{bezeichnung, wert}]) stehen im Seitenfeld und gehen mit
 * text_speichern {angaben} (Teil der Revision; text_lesen liefert sie);
 * tabelle und schritte halten ihren Inhalt im Text (Zeilen mit
 * Zeilenumbruch, Zellen mit Tabulator getrennt), damit Suche und Analyse
 * ihn ohne Sonderfall lesen. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("text", {
    de: {
      versionen: "Versionen", bild_text: "Bild und Text", tabelle: "Tabelle", schritte: "Schrittliste", spalten: "Zwei Spalten", infokasten: "Infokasten", abbildung: "Abbildung", umbruch: "Umbruch", galerie: "Galerie", einbettung: "Einbettung", pQuelle: "Quelle (Name, Werk)",
      angabenText: "Frei wählbare Felder wie Auftraggeber oder Ort: Die Website zeigt sie als Tabelle im Kopf des Texts, je nach Theme mit Kategorie und Datum; leere Felder erscheinen nicht",
      angabeBezeichnung: "Bezeichnung", angabeWert: "Wert", angabeNeu: "Angabe hinzufügen", angabeEntfernen: "Angabe entfernen", angabeBeispiel: "z. B. Auftraggeber",
      verwaltenTip: "Kategorien verwalten",
      vollbild: "Vollbild",
      rueckgaengig: "Rückgängig", wiederholen: "Wiederholen", absatz: "Absatz", ueberschrift: "Überschrift", aufzaehlung: "Aufzählung", zitat: "Zitat",
      fett: "Fett", kursiv: "Kursiv", link: "Link einfügen", fussnote: "Fußnote",
      pTitel: "Titel", pAbsatz: "Absatz schreiben …", pListe: "Listenpunkt", pNebenBild: "Text neben dem Bild", pUnterschrift: "Bildunterschrift", pLinks: "Linke Spalte", pRechts: "Rechte Spalte", pMitte: "Mittlere Spalte", v_startseite: "Startseite", v_ueber: "Über mich", v_kontakt: "Kontakt", v_projekt: "Projekt", v_team: "Team", v_angebot: "Angebot", pSchritt: "Schritt beschreiben", pSpalte: "Spalte",
      zeile: "Zeile", spalte: "Spalte",
      seite: "Seite {n}", seiteVon: "Seite {n} von {m}", verkleinern: "Verkleinern", vergroessern: "Vergrößern", einpassen: "Zoom {p}, ganze Seite einpassen",
      stelleFehlt: "Diese Stelle gibt es im Text nicht mehr. Der Text wurde seitdem geändert.",
      gespeichert: "Gespeichert · Version {rev} · {zeit}", offen: "Änderungen speichern. Bis dahin sichert Publisher sie vorläufig.", ausstehend: "Änderungen werden gleich gespeichert",
      speichert: "Wird gespeichert …", fehlerS: "Nicht gespeichert: {grund} Neuer Versuch läuft.", konfliktS: "Konflikt: deine Änderungen sind noch nicht gespeichert.", loesen: "Konflikt lösen",
      konfliktTitel: "Text wurde an anderer Stelle geändert", konfliktText: "Während du geschrieben hast, wurde dieser Text an anderer Stelle gespeichert (jetzt Version {rev}). Deine letzten Änderungen sind deshalb nicht gespeichert worden. Überschrieben wird nichts.",
      konfliktTipp: "Kopiere zuerst deinen Text, lade dann die aktuelle Version und füge deine Änderungen wieder ein.", konfliktLaden: "Aktuelle Version laden", konfliktKopieren: "Meinen Text kopieren", spaeter: "Später",
      kopiert: "Dein Text ist in der Zwischenablage.", geladen: "Aktuelle Version geladen.",
      versionenIntro: "Jede gespeicherte Version ist unveränderlich. Du kannst jede frühere Version ansehen und als neue Version wiederherstellen.", rev: "Version {n}", aktuell: "aktuelle Version", ansehen: "Ansehen", woerter: "{n} Wörter", einWort: "1 Wort", versionenLeer: "Noch keine gespeicherten Versionen.",
      wiederherstellen: "Diese Version wiederherstellen", wiederhergestellt: "Version {n} wiederhergestellt. Sie wird als neue Version gespeichert.",

      laedt: "Text wird geladen …", nichtGefunden: "Diesen Text gibt es nicht (mehr).", nichtGefundenText: "Vielleicht wurde er endgültig gelöscht.", zuDenTexten: "Zu den Texten", titelLos: "Ohne Titel"
    },
    en: {
      versionen: "Versions", bild_text: "Image and text", tabelle: "Table", schritte: "Step list", spalten: "Two columns", infokasten: "Info box", abbildung: "Figure", umbruch: "Page break", galerie: "Gallery", einbettung: "Embed", pQuelle: "Source (name, work)",
      angabenText: "Free fields such as client or location: the website shows them as a table at the top of the text, depending on the theme with category and date; empty fields are left out",
      angabeBezeichnung: "Label", angabeWert: "Value", angabeNeu: "Add detail", angabeEntfernen: "Remove detail", angabeBeispiel: "e.g. Client",
      verwaltenTip: "Manage categories",
      vollbild: "Full screen",
      rueckgaengig: "Undo", wiederholen: "Redo", absatz: "Paragraph", ueberschrift: "Heading", aufzaehlung: "Bulleted list", zitat: "Quote",
      fett: "Bold", kursiv: "Italic", link: "Insert link", fussnote: "Footnote",
      pTitel: "Title", pAbsatz: "Write a paragraph …", pListe: "List item", pNebenBild: "Text next to the image", pUnterschrift: "Caption", pLinks: "Left column", pRechts: "Right column", pMitte: "Middle column", v_startseite: "Home page", v_ueber: "About me", v_kontakt: "Contact", v_projekt: "Project", v_team: "Team", v_angebot: "Services", pSchritt: "Describe the step", pSpalte: "Column",
      zeile: "Row", spalte: "Column",
      seite: "Page {n}", seiteVon: "Page {n} of {m}", verkleinern: "Zoom out", vergroessern: "Zoom in", einpassen: "Zoom {p}, fit whole page",
      stelleFehlt: "This passage no longer exists in the text. The text has been changed since.",
      gespeichert: "Saved · version {rev} · {zeit}", offen: "Save changes. Until then, Publisher keeps a provisional copy.", ausstehend: "Changes will be saved shortly",
      speichert: "Saving …", fehlerS: "Not saved: {grund} Retrying.", konfliktS: "Conflict: your changes are not saved yet.", loesen: "Resolve conflict",
      konfliktTitel: "Text was changed elsewhere", konfliktText: "While you were writing, this text was saved elsewhere (now version {rev}). Your latest changes have therefore not been saved. Nothing is overwritten.",
      konfliktTipp: "Copy your text first, then load the current version and paste your changes back in.", konfliktLaden: "Load current version", konfliktKopieren: "Copy my text", spaeter: "Later",
      kopiert: "Your text is on the clipboard.", geladen: "Current version loaded.",
      versionenIntro: "Every saved version is immutable. You can view any earlier version and restore it as a new version.", rev: "Version {n}", aktuell: "current version", ansehen: "View", woerter: "{n} words", einWort: "1 word", versionenLeer: "No saved versions yet.",
      wiederherstellen: "Restore this version", wiederhergestellt: "Version {n} restored. It will be saved as a new version.",

      laedt: "Loading text …", nichtGefunden: "This text no longer exists.", nichtGefundenText: "It may have been deleted permanently.", zuDenTexten: "To the texts", titelLos: "Untitled"
    },
    fr: {
      versionen: "Versions", bild_text: "Image et texte", tabelle: "Tableau", schritte: "Liste d’étapes", spalten: "Deux colonnes", infokasten: "Encadré", abbildung: "Illustration", umbruch: "Saut de page", galerie: "Galerie", einbettung: "Intégration", pQuelle: "Source (nom, œuvre)",
      angabenText: "Champs libres comme le client ou le lieu : le site les affiche dans un tableau en tête du texte, selon le thème avec la catégorie et la date ; les champs vides n’apparaissent pas",
      angabeBezeichnung: "Intitulé", angabeWert: "Valeur", angabeNeu: "Ajouter une information", angabeEntfernen: "Retirer l’information", angabeBeispiel: "p. ex. Client",
      verwaltenTip: "Gérer les catégories",
      vollbild: "Plein écran",
      rueckgaengig: "Annuler", wiederholen: "Rétablir", absatz: "Paragraphe", ueberschrift: "Titre", aufzaehlung: "Liste à puces", zitat: "Citation",
      fett: "Gras", kursiv: "Italique", link: "Insérer un lien", fussnote: "Note de bas de page",
      pTitel: "Titre", pAbsatz: "Écrire un paragraphe …", pListe: "Élément de liste", pNebenBild: "Texte à côté de l’image", pUnterschrift: "Légende", pLinks: "Colonne de gauche", pRechts: "Colonne de droite", pMitte: "Colonne du milieu", v_startseite: "Page d’accueil", v_ueber: "À propos", v_kontakt: "Contact", v_projekt: "Projet", v_team: "Équipe", v_angebot: "Offre", pSchritt: "Décrire l’étape", pSpalte: "Colonne",
      zeile: "Ligne", spalte: "Colonne",
      seite: "Page {n}", seiteVon: "Page {n} sur {m}", verkleinern: "Zoom arrière", vergroessern: "Zoom avant", einpassen: "Zoom {p}, ajuster la page entière",
      stelleFehlt: "Ce passage n’existe plus dans le texte. Le texte a été modifié depuis.",
      gespeichert: "Enregistré · version {rev} · {zeit}", offen: "Enregistrer les modifications. D’ici là, Publisher les garde provisoirement.", ausstehend: "Les modifications seront bientôt enregistrées",
      speichert: "Enregistrement …", fehlerS: "Non enregistré : {grund} Nouvel essai en cours.", konfliktS: "Conflit : tes modifications ne sont pas encore enregistrées.", loesen: "Résoudre le conflit",
      konfliktTitel: "Le texte a été modifié ailleurs", konfliktText: "Pendant que tu écrivais, ce texte a été enregistré ailleurs (désormais version {rev}). Tes dernières modifications n’ont donc pas été enregistrées. Rien n’est écrasé.",
      konfliktTipp: "Copie d’abord ton texte, charge ensuite la version actuelle et réinsère tes modifications.", konfliktLaden: "Charger la version actuelle", konfliktKopieren: "Copier mon texte", spaeter: "Plus tard",
      kopiert: "Ton texte est dans le presse-papiers.", geladen: "Version actuelle chargée.",
      versionenIntro: "Chaque version enregistrée est immuable. Tu peux consulter toute version antérieure et la restaurer comme nouvelle version.", rev: "Version {n}", aktuell: "version actuelle", ansehen: "Voir", woerter: "{n} mots", einWort: "1 mot", versionenLeer: "Aucune version enregistrée pour l’instant.",
      wiederherstellen: "Restaurer cette version", wiederhergestellt: "Version {n} restaurée. Elle sera enregistrée comme nouvelle version.",

      laedt: "Chargement du texte …", nichtGefunden: "Ce texte n’existe plus.", nichtGefundenText: "Il a peut-être été supprimé définitivement.", zuDenTexten: "Vers les textes", titelLos: "Sans titre"
    },
    es: {
      versionen: "Versiones", bild_text: "Imagen y texto", tabelle: "Tabla", schritte: "Lista de pasos", spalten: "Dos columnas", infokasten: "Recuadro", abbildung: "Figura", umbruch: "Salto de página", galerie: "Galería", einbettung: "Inserción", pQuelle: "Fuente (nombre, obra)",
      angabenText: "Campos libres como cliente o lugar: el sitio los muestra en una tabla al principio del texto, según el tema con la categoría y la fecha; los campos vacíos no aparecen",
      angabeBezeichnung: "Etiqueta", angabeWert: "Valor", angabeNeu: "Añadir dato", angabeEntfernen: "Quitar dato", angabeBeispiel: "p. ej. Cliente",
      verwaltenTip: "Gestionar categorías",
      vollbild: "Pantalla completa",
      rueckgaengig: "Deshacer", wiederholen: "Rehacer", absatz: "Párrafo", ueberschrift: "Título", aufzaehlung: "Viñetas", zitat: "Cita",
      fett: "Negrita", kursiv: "Cursiva", link: "Insertar enlace", fussnote: "Nota al pie",
      pTitel: "Título", pAbsatz: "Escribe un párrafo …", pListe: "Elemento de lista", pNebenBild: "Texto junto a la imagen", pUnterschrift: "Pie de imagen", pLinks: "Columna izquierda", pRechts: "Columna derecha", pMitte: "Columna central", v_startseite: "Página de inicio", v_ueber: "Sobre mí", v_kontakt: "Contacto", v_projekt: "Proyecto", v_team: "Equipo", v_angebot: "Oferta", pSchritt: "Describe el paso", pSpalte: "Columna",
      zeile: "Fila", spalte: "Columna",
      seite: "Página {n}", seiteVon: "Página {n} de {m}", verkleinern: "Alejar", vergroessern: "Acercar", einpassen: "Zoom {p}, ajustar página completa",
      stelleFehlt: "Este pasaje ya no existe en el texto. El texto ha cambiado desde entonces.",
      gespeichert: "Guardado · versión {rev} · {zeit}", offen: "Guardar los cambios. Hasta entonces, Publisher los conserva de forma provisional.", ausstehend: "Los cambios se guardarán en breve",
      speichert: "Guardando …", fehlerS: "No guardado: {grund} Reintentando.", konfliktS: "Conflicto: tus cambios aún no están guardados.", loesen: "Resolver conflicto",
      konfliktTitel: "El texto se modificó en otro lugar", konfliktText: "Mientras escribías, este texto se guardó en otro lugar (ahora versión {rev}). Por eso tus últimos cambios no se han guardado. No se sobrescribe nada.",
      konfliktTipp: "Copia primero tu texto, carga luego la versión actual y vuelve a pegar tus cambios.", konfliktLaden: "Cargar la versión actual", konfliktKopieren: "Copiar mi texto", spaeter: "Más tarde",
      kopiert: "Tu texto está en el portapapeles.", geladen: "Versión actual cargada.",
      versionenIntro: "Cada versión guardada es inmutable. Puedes ver cualquier versión anterior y restaurarla como versión nueva.", rev: "Versión {n}", aktuell: "versión actual", ansehen: "Ver", woerter: "{n} palabras", einWort: "1 palabra", versionenLeer: "Aún no hay versiones guardadas.",
      wiederherstellen: "Restaurar esta versión", wiederhergestellt: "Versión {n} restaurada. Se guardará como versión nueva.",

      laedt: "Cargando texto …", nichtGefunden: "Este texto ya no existe.", nichtGefundenText: "Quizá se haya eliminado definitivamente.", zuDenTexten: "A los textos", titelLos: "Sin título"
    }
  });

  // Handy und Tablet (ab 0.3.2): Werkzeuge über der vollen Breite des Blatts.
  P.texte("textMobil", {
    de: { text: "Text", einpassen: "Zoom {p}, Seitenbreite einpassen"},
    en: { text: "Text", einpassen: "Zoom {p}, fit page width"},
    fr: { text: "Texte", einpassen: "Zoom {p}, ajuster à la largeur de la page"},
    es: { text: "Texto", einpassen: "Zoom {p}, ajustar al ancho de la página"}
  });

  // Ab 0.5.0: Seitenkopf, Werkzeugleiste, Kontextspalte und Tabellen der Teile.
  P.texte("textSeite", {
    de: {
      k_speichert: "Speichert …",
      vollbildAus: "Vollbild verlassen", zoom: "Zoom",
      keineKategorien: "Noch keine Kategorien.",
      spRevision: "Version", spGespeichert: "Gespeichert", spTitel: "Titel", spWoerter: "Wörter" },
    en: {
      k_speichert: "Saving …",
      vollbildAus: "Exit full screen", zoom: "Zoom",
      keineKategorien: "No categories yet.",
      spRevision: "Version", spGespeichert: "Saved", spTitel: "Title", spWoerter: "Words" },
    fr: {
      k_speichert: "Enregistrement …",
      vollbildAus: "Quitter le plein écran", zoom: "Zoom",
      keineKategorien: "Pas encore de catégories.",
      spRevision: "Version", spGespeichert: "Enregistrée", spTitel: "Titre", spWoerter: "Mots" },
    es: {
      k_speichert: "Guardando …",
      vollbildAus: "Salir de pantalla completa", zoom: "Zoom",
      keineKategorien: "Aún no hay categorías.",
      spRevision: "Versión", spGespeichert: "Guardada", spTitel: "Título", spWoerter: "Palabras" }
  });

  // Ab Etappe 2d: das Seitenfeld „Angaben“ und das Fenster „Versionen“.
  P.texte("ang", {
    de: { leiste: "Angaben", kurz: "Kurzbeschreibung", kurzText: "Steht unter dem Titel, in den Listen der Website und als Beschreibung für Suchmaschinen",
      titelbild: "Titelbild", titelbildText: "Das Bild zum Text in den Listen der Website, dort neu mit dem nächsten „Veröffentlichen“",
      passwort: "Passwort", weitere: "Weitere Angaben", tax: "Kategorien",
      gWebsite: "Auf der Website zeigen", gWahl: "Platz auf der Website", gOben: "Über dem Text", gLinks: "Links neben dem Text"},
    en: { leiste: "Details", kurz: "Short description", kurzText: "Appears below the title, in the website’s lists and as the description for search engines",
      titelbild: "Cover image", titelbildText: "The text’s image in the website’s lists, changed there with the next “Publish”",
      passwort: "Password", weitere: "More details", tax: "Categories",
      gWebsite: "Show on the website", gWahl: "Place on the website", gOben: "Above the text", gLinks: "Left of the text"},
    fr: { leiste: "Informations", kurz: "Courte description", kurzText: "Apparaît sous le titre, dans les listes du site et comme description pour les moteurs de recherche",
      titelbild: "Image de couverture", titelbildText: "L’image du texte dans les listes du site, remplacée à la prochaine « Publication »",
      passwort: "Mot de passe", weitere: "Autres informations", tax: "Catégories",
      gWebsite: "Afficher sur le site", gWahl: "Place sur le site", gOben: "Au-dessus du texte", gLinks: "À gauche du texte"},
    es: { leiste: "Datos", kurz: "Descripción breve", kurzText: "Aparece bajo el título, en las listas del sitio web y como descripción para los buscadores",
      titelbild: "Imagen de portada", titelbildText: "La imagen del texto en las listas del sitio web; allí cambia con la próxima «Publicación»",
      passwort: "Contraseña", weitere: "Más datos", tax: "Categorías",
      gWebsite: "Mostrar en el sitio web", gWahl: "Lugar en el sitio web", gOben: "Encima del texto", gLinks: "A la izquierda del texto"}
  });

  P.texte("band", {
    de: {
      band: "Werkzeugleiste", oeffnen: "Dokument öffnen …",
      alsWord: "Als Word speichern …", alsPdf: "Als PDF speichern …", drucken: "Drucken …", pdfDialog: "Wähle im Druckdialog „Als PDF speichern“.", seitenzahlen: "Seitenzahlen",
      unterstrichen: "Unterstrichen", durchgestrichen: "Durchgestrichen", nummerierung: "Nummerierung", links: "Linksbündig", zentriert: "Zentriert", blocksatz: "Blocksatz",
      standard: "Standard", ue: "Überschrift {n}", umbruch: "Seitenumbruch",
      gEinrichten: "Seite einrichten", format: "Format", ausrichtung: "Ausrichtung", hoch: "Hochformat", quer: "Querformat", raender: "Seitenränder", rNormal: "Normal", rSchmal: "Schmal", rBreit: "Breit",
      lesen: "Lesemodus", lesenAus: "Lesemodus beenden", kleiner: "Schrift kleiner", groesser: "Schrift größer", seitenfarbe: "Seitenfarbe", fWeiss: "Weiß", fSepia: "Sepia", fDunkel: "Dunkel", leseDauer: "{w} Wörter · etwa {n} Min. Lesezeit", web: "Weblayout", druck: "Drucklayout",
      gespeichertAls: "Gespeichert: {x}", nurProgramm: "Das geht im Programmfenster von Publisher."
    },
    en: {
      band: "Toolbar", oeffnen: "Open document …",
      alsWord: "Save as Word …", alsPdf: "Save as PDF …", drucken: "Print …", pdfDialog: "Choose “Save as PDF” in the print dialog.", seitenzahlen: "Page numbers",
      unterstrichen: "Underline", durchgestrichen: "Strikethrough", nummerierung: "Numbering", links: "Align left", zentriert: "Centre", blocksatz: "Justify",
      standard: "Normal", ue: "Heading {n}", umbruch: "Page break",
      gEinrichten: "Page setup", format: "Size", ausrichtung: "Orientation", hoch: "Portrait", quer: "Landscape", raender: "Margins", rNormal: "Normal", rSchmal: "Narrow", rBreit: "Wide",
      lesen: "Read mode", lesenAus: "Leave read mode", kleiner: "Smaller text", groesser: "Larger text", seitenfarbe: "Page colour", fWeiss: "White", fSepia: "Sepia", fDunkel: "Dark", leseDauer: "{w} words · about {n} min read", web: "Web layout", druck: "Print layout",
      gespeichertAls: "Saved: {x}", nurProgramm: "This works in the Publisher program window."
    },
    fr: {
      band: "Barre d’outils", oeffnen: "Ouvrir un document …",
      alsWord: "Enregistrer au format Word …", alsPdf: "Enregistrer au format PDF …", drucken: "Imprimer …", pdfDialog: "Choisis « Enregistrer au format PDF » dans la boîte de dialogue d’impression.", seitenzahlen: "Numéros de page",
      unterstrichen: "Souligné", durchgestrichen: "Barré", nummerierung: "Numérotation", links: "Aligner à gauche", zentriert: "Centrer", blocksatz: "Justifier",
      standard: "Normal", ue: "Titre {n}", umbruch: "Saut de page",
      gEinrichten: "Mise en page", format: "Taille", ausrichtung: "Orientation", hoch: "Portrait", quer: "Paysage", raender: "Marges", rNormal: "Normales", rSchmal: "Étroites", rBreit: "Larges",
      lesen: "Mode lecture", lesenAus: "Quitter le mode lecture", kleiner: "Texte plus petit", groesser: "Texte plus grand", seitenfarbe: "Couleur de page", fWeiss: "Blanc", fSepia: "Sépia", fDunkel: "Sombre", leseDauer: "{w} mots · environ {n} min de lecture", web: "Web", druck: "Page",
      gespeichertAls: "Enregistré : {x}", nurProgramm: "Cela fonctionne dans la fenêtre du programme Publisher."
    },
    es: {
      band: "Barra de herramientas", oeffnen: "Abrir documento …",
      alsWord: "Guardar como Word …", alsPdf: "Guardar como PDF …", drucken: "Imprimir …", pdfDialog: "Elige «Guardar como PDF» en el cuadro de diálogo de impresión.", seitenzahlen: "Números de página",
      unterstrichen: "Subrayado", durchgestrichen: "Tachado", nummerierung: "Numeración", links: "Alinear a la izquierda", zentriert: "Centrar", blocksatz: "Justificar",
      standard: "Normal", ue: "Título {n}", umbruch: "Salto de página",
      gEinrichten: "Configurar página", format: "Tamaño", ausrichtung: "Orientación", hoch: "Vertical", quer: "Horizontal", raender: "Márgenes", rNormal: "Normal", rSchmal: "Estrecho", rBreit: "Ancho",
      lesen: "Modo de lectura", lesenAus: "Salir del modo de lectura", kleiner: "Texto más pequeño", groesser: "Texto más grande", seitenfarbe: "Color de página", fWeiss: "Blanco", fSepia: "Sepia", fDunkel: "Oscuro", leseDauer: "{w} palabras · unos {n} min de lectura", web: "Diseño web", druck: "Diseño de impresión",
      gespeichertAls: "Guardado: {x}", nurProgramm: "Esto funciona en la ventana del programa Publisher."
    }
  });
  /* Die Werkzeugleiste (ab 1.0.0 statt des Menübands), die ruhige Zeile unter dem Titel und die Karten der
   * rechten Seitenleiste. Tastenkürzel stehen nicht in den Texten: P.kuerzel hängt sie passend zum System an. */
  P.texte("wl", {
    de: {
      einfuegen: "Einfügen", einfuegenTip: "Baustein, Abschnitt oder Vorlage einfügen", formatvorlage: "Formatvorlage", absatz: "Ausrichtung des Absatzes", link: "Link", bild: "Bild einfügen", tabelle: "Tabelle einfügen",
      vorschau: "Vorschau", vorschauTip: "Vorschau: so sieht der Text auf der Website aus", vorschauZu: "Zurück zum Bearbeiten", exportieren: "Exportieren", mehr: "Mehr", mehrTip: "Weitere Werkzeuge",
      versionen: "Versionen …",
      ort_hier: "Nur in der Schreibwerkstatt", ort_seite: "Seite der Website", ort_beitrag: "Beitrag im Blog", ortAendern: "Ändern", ortTip: "Wo der Text erscheint: in der rechten Seitenleiste unter „Veröffentlichung“ ändern",
      veroeffentlichung: "Veröffentlichung", angabenSatz: "Frei wählbare Felder wie Auftraggeber oder Ort", kurzSatz: "Worum es geht, in ein, zwei Sätzen", seiteSatz: "Gilt für diesen Text auf diesem Gerät: im Drucklayout, beim Drucken, als PDF und als Word-Dokument.",
      leer: "Noch leer", keins: "Keins", gewaehlt: "Gewählt", keine: "Keine", zahl: "{n} Angaben", eine: "1 Angabe", ueberschriften: "{n} Überschriften", eineUeberschrift: "1 Überschrift", website: "Auf der Website: {x}"
    },
    en: {
      einfuegen: "Insert", einfuegenTip: "Insert a block, a section or a template", formatvorlage: "Style", absatz: "Paragraph alignment", link: "Link", bild: "Insert picture", tabelle: "Insert table",
      vorschau: "Preview", vorschauTip: "Preview: how the text looks on the website", vorschauZu: "Back to editing", exportieren: "Export", mehr: "More", mehrTip: "More tools",
      versionen: "Versions …",
      ort_hier: "Only in the writing workshop", ort_seite: "Page of the website", ort_beitrag: "Blog post", ortAendern: "Change", ortTip: "Where the text appears: change it in the right sidebar under “Publication”",
      veroeffentlichung: "Publication", angabenSatz: "Free fields such as client or location", kurzSatz: "What it is about, in a sentence or two", seiteSatz: "Applies to this text on this device: in print layout, when printing, as PDF and as a Word document.",
      leer: "Still empty", keins: "None", gewaehlt: "Chosen", keine: "None", zahl: "{n} details", eine: "1 detail", ueberschriften: "{n} headings", eineUeberschrift: "1 heading", website: "On the website: {x}"
    },
    fr: {
      einfuegen: "Insérer", einfuegenTip: "Insérer un bloc, une section ou un modèle", formatvorlage: "Style", absatz: "Alignement du paragraphe", link: "Lien", bild: "Insérer une image", tabelle: "Insérer un tableau",
      vorschau: "Aperçu", vorschauTip: "Aperçu : le texte tel qu’il apparaît sur le site", vorschauZu: "Retour à l’édition", exportieren: "Exporter", mehr: "Plus", mehrTip: "Autres outils",
      versionen: "Versions …",
      ort_hier: "Seulement dans l’atelier d’écriture", ort_seite: "Page du site", ort_beitrag: "Article du blog", ortAendern: "Modifier", ortTip: "Où le texte paraît : à modifier dans la barre latérale droite, sous « Publication »",
      veroeffentlichung: "Publication", angabenSatz: "Des champs libres comme le client ou le lieu", kurzSatz: "De quoi il s’agit, en une ou deux phrases", seiteSatz: "S’applique à ce texte sur cet appareil : en mode Page, à l’impression, en PDF et en document Word.",
      leer: "Encore vide", keins: "Aucune", gewaehlt: "Choisie", keine: "Aucune", zahl: "{n} indications", eine: "1 indication", ueberschriften: "{n} titres", eineUeberschrift: "1 titre", website: "Sur le site : {x}"
    },
    es: {
      einfuegen: "Insertar", einfuegenTip: "Insertar un bloque, una sección o una plantilla", formatvorlage: "Estilo", absatz: "Alineación del párrafo", link: "Enlace", bild: "Insertar imagen", tabelle: "Insertar tabla",
      vorschau: "Vista previa", vorschauTip: "Vista previa: así se ve el texto en el sitio web", vorschauZu: "Volver a editar", exportieren: "Exportar", mehr: "Más", mehrTip: "Más herramientas",
      versionen: "Versiones …",
      ort_hier: "Solo en el taller de escritura", ort_seite: "Página del sitio", ort_beitrag: "Entrada del blog", ortAendern: "Cambiar", ortTip: "Dónde aparece el texto: se cambia en la barra lateral derecha, en «Publicación»",
      veroeffentlichung: "Publicación", angabenSatz: "Campos libres como cliente o lugar", kurzSatz: "De qué trata, en una o dos frases", seiteSatz: "Se aplica a este texto en este dispositivo: en el diseño de impresión, al imprimir, como PDF y como documento de Word.",
      leer: "Aún vacía", keins: "Ninguna", gewaehlt: "Elegida", keine: "Ninguna", zahl: "{n} datos", eine: "1 dato", ueberschriften: "{n} títulos", eineUeberschrift: "1 título", website: "En el sitio web: {x}"
    }
  });
  P.texte("textBedienung", {
    de: { speichern: "Speichern", gespeichert: "Gespeichert", bild: "Bild", bildWaehlen: "Bild auswählen", bildWechseln: "Bild wechseln", bildEntfernen: "Bild entfernen", griff: "Aktionen für diesen Baustein", absatzDarunter: "Absatz darunter", nachOben: "Nach oben", nachUnten: "Nach unten", duplizieren: "Duplizieren", loeschen: "Löschen", geloescht: "Baustein gelöscht.", blockLeiste: "Einstellungen: {x}" },
    en: { speichern: "Save", gespeichert: "Saved", bild: "Image", bildWaehlen: "Choose image", bildWechseln: "Change image", bildEntfernen: "Remove image", griff: "Actions for this block", absatzDarunter: "Paragraph below", nachOben: "Move up", nachUnten: "Move down", duplizieren: "Duplicate", loeschen: "Delete", geloescht: "Block deleted.", blockLeiste: "Settings: {x}" },
    fr: { speichern: "Enregistrer", gespeichert: "Enregistré", bild: "Image", bildWaehlen: "Choisir une image", bildWechseln: "Changer l’image", bildEntfernen: "Retirer l’image", griff: "Actions pour ce bloc", absatzDarunter: "Paragraphe en dessous", nachOben: "Monter", nachUnten: "Descendre", duplizieren: "Dupliquer", loeschen: "Supprimer", geloescht: "Bloc supprimé.", blockLeiste: "Réglages : {x}" },
    es: { speichern: "Guardar", gespeichert: "Guardado", bild: "Imagen", bildWaehlen: "Elegir imagen", bildWechseln: "Cambiar imagen", bildEntfernen: "Quitar imagen", griff: "Acciones para este bloque", absatzDarunter: "Párrafo debajo", nachOben: "Subir", nachUnten: "Bajar", duplizieren: "Duplicar", loeschen: "Eliminar", geloescht: "Bloque eliminado.", blockLeiste: "Ajustes: {x}" }
  });

  var TEXTARTIG = { absatz: 1, ueberschrift: 1, zitat: 1, liste: 1, infokasten: 1 };
  var PAD = { ueberschrift: "18px 0 6px", umbruch: "6px 0", liste: "1px 0" };
  ["zitat", "infokasten", "abbildung", "galerie", "einbettung", "bild_text", "spalten", "schritte", "checkliste", "tabelle", "trennlinie", "karten", "kennzahlen", "fragen", "zeitleiste", "aufmacher", "aufruf", "abschnitt", "textliste",
    "kontaktformular", "stimmen", "personen", "angebote"].forEach(function (a) { PAD[a] = "14px 0"; });
  /* Seite einrichten (unter „Mehr“, ab 1.0.0) wie in Word: Format, Ausrichtung und Seitenränder.
   * Maße in Twips (1/1440 Zoll) wie in src/dokumente.rs, auf dem Bildschirm px = Twips / 15. Die Wahl
   * gilt je Text auf diesem Gerät und auch für „Speichern unter“ als Word und PDF. */
  var FORMATE = { a4: [11906, 16838], a5: [8391, 11906], letter: [12240, 15840] };
  var RAENDER = { normal: [1417, 1417, 1134, 1417], schmal: [720, 720, 720, 720], breit: [1440, 2880, 1440, 2880] };
  function seiteLesen(id) {
    var s = {}; try { s = JSON.parse(P.editor.merkLesen("seite." + id, "{}")) || {}; } catch (e) { s = {}; }
    return { format: FORMATE[s.format] ? s.format : "a4", ausrichtung: s.ausrichtung === "quer" ? "quer" : "hoch", raender: RAENDER[s.raender] ? s.raender : "normal", seitenzahlen: s.seitenzahlen !== false };
  }
  function seiteEin(d) { return d.seiteEin || (d.seiteEin = seiteLesen(d.id)); }
  function seiteSetzen(d, teil, wert) {
    var s = Object.assign({}, seiteEin(d)); s[teil] = wert; d.seiteEin = s;
    P.editor.merken("seite." + d.id, JSON.stringify(s)); d.zoom = null; druckbogenWeg(); P.planen();
  }
  /* Das Blatt aus den Twips, nicht auf ganze Pixel gerundet: b und h das Papier in px (Twips / 15) für den
   * Maßstab am Bildschirm, bMm und hMm in mm (auf 0,1 mm: 210 × 297, 148 × 210, 215,9 × 279,4; so breit sind
   * Papier, Druckblatt und @page), rPt die Ränder [oben, rechts, unten, links] in pt (Twips / 20).
   * Der Satzspiegel (breite, hoehe) und die Schrittweiten von Seite zu Seite stehen in px auf 1/64 px, dem
   * Raster der Engines: So ist jede Schrittweite genau die Summe aus Satzspiegel und Abstand, und auch Seite 200
   * liegt genau auf ihrem Blatt. `weite` gilt am Bildschirm (Blatt und Lücke), `schritt` (breite + abstand) im Druckblatt. */
  var LUECKE = 24;
  /* Wie die Engine die Seiten eines Flusses untereinander legt: Chromium über umbrechende Spaltenreihen („reihe“,
   * ab 145), WebKit über die Achse der Spalten („achse“). Kann sie beides nicht (ein WebView2 ohne Aktualisierung),
   * stehen die Blätter nebeneinander und rollen waagrecht („quer“): dieselben Seiten, nur in der anderen Richtung. */
  var stapel = null;
  function stapelArt() {
    function kann(a, w) { try { return CSS.supports(a, w); } catch (e) { return false; } }
    return stapel || (stapel = kann("column-wrap", "wrap") && kann("column-height", "1px") ? "reihe" : kann("-webkit-column-axis", "vertical") ? "achse" : "quer");
  }
  function geo(d) {
    var s = seiteEin(d), m = FORMATE[s.format], b = m[0], hh = m[1], r = RAENDER[s.raender];
    if (s.ausrichtung === "quer") { b = m[1]; hh = m[0]; }
    function q(tw) { return Math.round(tw / 15 * 64) / 64; }
    function mm(tw) { return Math.round(tw * 25.4 / 1440 * 10) / 10; }
    var breite = q(b - r[1] - r[3]), schritt = q(b), art = stapelArt();
    return { b: b / 15, h: hh / 15, bMm: mm(b), hMm: mm(hh), rPt: r.map(function (v) { return v / 20; }),
      breite: breite, hoehe: q(hh - r[0] - r[2]), schritt: schritt, abstand: schritt - breite,
      stapel: art, quer: art === "quer", weite: (art === "quer" ? schritt : q(hh)) + LUECKE };
  }
  var SPEICHERN_NACH = 1500;
  // Ansichten des Editors: Weblayout (Fließtext, die Vorgabe) und Drucklayout (Seiten). Die frühere Doppelseite zählt als Drucklayout.
  function ansichtGemerkt() { var a = P.editor.merkLesen("ansicht", "fliessend"); return a === "einzeln" || a === "doppelt" ? "einzeln" : "fliessend"; }

  // ------------------------------------------------------------ Arbeitsstand je Text
  var dok = {};
  function D(id) {
    return dok[id] || (dok[id] = {
      id: id, status: "laedt", fehler: null, kopf: null, titel: "", bloecke: [], revision: 0, gespeichertUm: null,
      speichern: "gespeichert", aenderung: 0, timer: 0, laeuft: false, taxGeaendert: false, konflikt: null, konfliktZu: false, speicherFehler: null,
      fokusBlock: null, fokusZiel: null, folgen: null, zoom: null, fit: 0.6, fitArt: "breite", seite: 0, seiten: 1, lage: null, ansicht: ansichtGemerkt(), tiefe: +P.editor.merkLesen("tiefe", "3"), zu: false, rueck: [], vor: [], letzteSchnapp: 0, schnappKey: null
    });
  }
  function klon(x) { return JSON.parse(JSON.stringify(x)); }
  /** Ein geladener oder zurückgeholter Stand (Rückgängig): Blöcke, die es schon gibt, bleiben dieselben Objekte
   *  mit neuem Inhalt. So bleiben auch ihre Zeilen im Blatt stehen (zeileHolen), und nur was anders ist, ändert sich. */
  function bloeckeBehalten(d, neu) {
    var da = new Map(d.bloecke.map(function (b) { return [b.id, b]; }));
    return neu.map(function (b) {
      if (!b.daten) b.daten = {}; // Der Kern lässt leere Angaben weg; hier hat jeder Block welche.
      var alt = da.get(b.id);
      if (!alt) return b;
      da.delete(b.id);
      Object.keys(alt).forEach(function (k) { if (!(k in b)) delete alt[k]; });
      return Object.assign(alt, b);
    });
  }
  function neueId() { return "b" + Date.now().toString(36) + Math.random().toString(36).slice(2, 6); }
  function befehlArg(d, extra) { return Object.assign({ id: d.id }, extra || {}); }
  /** Weg → {id, rest (Bereich usw.)}. */
  function wegTeile(weg) { return { id: weg.teile[0], rest: weg.teile.slice(1) }; }

  /** Sprache des Texts (die der Website) für lang. */
  function textSprache(d) { return (d.kopf && d.kopf.sprache) || P.sprache(); }

  function uebernehmen(d, text) {
    var vorher = d.offen && d.status === "ok" ? fassung(d) : null, rev = d.revision;
    d.kopf = Object.assign({}, text); delete d.kopf.bloecke;
    d.titel = text.titel || "";
    d.bloecke = bloeckeBehalten(d, klon(text.bloecke || []));
    d.angaben = klon(text.angaben || []);
    // Ein leerer Text bekommt einen leeren Absatz, damit man sofort schreiben kann.
    if (!d.bloecke.length) d.bloecke.push({ id: neueId(), art: "absatz", text: "" });
    d.revision = text.revision;
    d.gespeichertUm = text.geaendert;
    d.status = "ok"; d.speichern = "gespeichert"; d.konflikt = null; d.konfliktZu = false; d.speicherFehler = null;
    d.taxGeaendert = false; d.rueck = []; d.vor = [];
    basisFolgen(d, vorher, rev);
    // Gerade mit „Neuer Text“ angelegt (seiten/texte.js): Der Titel „Ohne Titel“ ist gewählt.
    if (P.textTitelWaehlen === d.id) { d.neu = true; P.textTitelWaehlen = null; d.fokusZiel = { key: "titel", pos: 0, ende: d.titel.length }; }
  }
  // ------------------------------------------------------------ Was noch nicht gespeichert ist
  /* d.basis ist der Inhalt, den die Person zuletzt selbst gespeichert hat; beim Öffnen der geöffnete.
   * d.offen: Der Text weicht davon ab. Das Sichern nebenher (speichern) ändert daran nichts. */
  function fassung(d) {
    var k = d.kopf || {};
    return { titel: d.titel, bloecke: d.bloecke, angaben: d.angaben || [], kategorien: k.kategorien || [], beschreibung: k.beschreibung || "" };
  }
  function basisSetzen(d) { d.basis = JSON.stringify(fassung(d)); d.offen = false; }
  /** Nach dem Neulesen: Die Basis bleibt, solange etwas offen ist. Was inzwischen ein anderer Befehl setzte
   *  (der Name in „Alle Texte“, die Einordnung), gilt schon und wandert in die Basis. */
  function basisFolgen(d, vorher, rev) {
    if (!vorher || !d.basis) { basisSetzen(d); return; }
    if (d.revision === rev) return;
    var b = JSON.parse(d.basis), jetzt = fassung(d);
    ["titel", "kategorien", "beschreibung"].forEach(function (k) { if (JSON.stringify(jetzt[k]) !== JSON.stringify(vorher[k])) b[k] = jetzt[k]; });
    d.basis = JSON.stringify(b); offenPruefen(d);
  }
  function offenPruefen(d) { d.offen = gleichform(fassung(d)) !== gleichform(JSON.parse(d.basis)); }
  /** Zwei Fassungen sagen dasselbe, auch wenn ihre Angaben anders gereiht sind oder eine leere Angabe fehlt. */
  function gleichform(x) {
    return JSON.stringify(x, function (_, w) {
      if (!w || typeof w !== "object" || Array.isArray(w)) return w;
      var o = {};
      Object.keys(w).sort().forEach(function (k) { var v = w[k]; if (v != null && !(typeof v === "object" && !Object.keys(v).length)) o[k] = v; });
      return o;
    });
  }
  /** „Speichern“ (Knopf, Strg+S): Der Stand von jetzt gilt. */
  function behalten(d) {
    if (d.konflikt) { d.konfliktZu = false; P.planen(); return Promise.reject({ code: "konflikt" }); }
    var stand = d.aenderung;
    // „Rückgängig“ nach dem Speichern führt zuerst zum gespeicherten Stand.
    d.schnappKey = null;
    d.behaelt = true; standZeigen(d);
    return P.textSichern(d.id).then(function (rev) {
      d.behaelt = false;
      // Wer währenddessen weiterschreibt, hat schon wieder etwas offen.
      if (d.aenderung === stand) { basisSetzen(d); d.neu = false; }
      standZeigen(d); return rev;
    }, function (f) { d.behaelt = false; standZeigen(d); throw f; });
  }
  function vonHand(d) { if (d.offen || d.speichern !== "gespeichert") behalten(d).catch(function () { /* der Speicherstand nennt den Grund */ }); }
  /** „Nicht speichern“: Der Stand der Basis gilt wieder, als neue Version; die Änderungen davor stehen unter
   *  „Versionen“. Ein neuer Text, den noch niemand gespeichert hat, kommt in den Papierkorb. Ein Konflikt ist
   *  nicht gesichert: Dort bleibt einfach die Fassung der anderen Stelle. */
  function verwerfen(d) {
    clearTimeout(d.timer);
    if (d.konflikt) { delete dok[d.id]; return Promise.resolve(); }
    if (d.neu) return Verbindung.befehl("text_loeschen", { id: d.id }).then(function () { delete dok[d.id]; B.neuLaden("texte"); });
    var b = JSON.parse(d.basis);
    P.bereich.beenden();
    sichern(d);
    d.titel = b.titel; d.bloecke = bloeckeBehalten(d, b.bloecke); d.angaben = b.angaben;
    d.kopf.kategorien = b.kategorien; d.taxGeaendert = true; d.kopf.beschreibung = b.beschreibung; d.beschrGeaendert = true;
    geaendert(d);
    return P.textSichern(d.id).then(function () { d.offen = false; P.planen(); });
  }
  /* Für die Frage vor dem Schließen (app/schliessen.js). */
  P.texteOffen = {
    /** Sichert nebenher, was noch aussteht, und nennt dann die Texte mit offenen Änderungen. Einen Text, den es
     *  nicht mehr gibt (gelöscht, im Papierkorb), betrifft die Frage nicht. Was nach `frist` ms noch nicht
     *  gesichert ist, gilt als offen: Die Frage kommt auch, wenn das Speichern hängt. */
    liste: function (frist) {
      return Promise.all(Object.keys(dok).map(function (id) { return Promise.race([P.textSichern(id), new Promise(function (_, nein) { setTimeout(function () { nein({ code: "haengt" }); }, frist); })]).then(function () { return null; }, function (f) { return { id: id, fehler: f }; }); })).then(function (l) {
        var fehler = {}; l.forEach(function (x) { if (x) fehler[x.id] = x.fehler; });
        return Object.keys(dok).map(function (id) { return dok[id]; }).filter(function (d) {
          if (d.status !== "ok" || (fehler[d.id] && fehler[d.id].code === "nicht_gefunden")) return false;
          if (!fehler[d.id]) offenPruefen(d);
          return d.offen || !!fehler[d.id];
        }).map(function (d) { return { id: d.id, titel: d.titel.trim() || t("text.titelLos"), neu: !!d.neu }; });
      });
    },
    speichern: function (ids) { return Promise.all(ids.map(function (id) { return dok[id] ? behalten(dok[id]) : null; })); },
    verwerfen: function (ids) { return Promise.all(ids.map(function (id) { return dok[id] ? verwerfen(dok[id]) : null; })); }
  };

  function laden(id) {
    var d = D(id);
    var nr = d.ladenNr = (d.ladenNr || 0) + 1;
    var umbenennung = P.textUmbenennung && P.textUmbenennung(id);
    if (umbenennung) {
      if (d.umbenennung === umbenennung) return;
      d.umbenennung = umbenennung;
      function danach() {
        if (d.umbenennung !== umbenennung) return;
        d.umbenennung = null;
        // Den noch gespeicherten alten Cache nicht während des erneuten Lesens editierbar
        // machen. Ungespeicherte Arbeit und echte Konflikte bleiben dagegen erhalten.
        if (d.status === "ok" && d.speichern === "gespeichert" && !d.konflikt) d.status = "laedt";
        laden(id); P.planen();
      }
      umbenennung.then(danach, danach);
      return;
    }
    // Ungespeicherte Arbeit nie durch einen Neuladevorgang ersetzen.
    if (d.status === "ok" && d.speichern !== "gespeichert") return;
    var stand = d.aenderung;
    Verbindung.befehl("text_lesen", befehlArg(d)).then(function (x) {
      if (d.ladenNr !== nr || d.aenderung !== stand || d.laeuft) return;
      uebernehmen(d, x); P.planen();
    }, function (f) {
      if (d.ladenNr !== nr) return;
      if (d.status === "ok") return;
      d.status = Verbindung.nichtAngebunden(f) ? "fehlt" : "fehler"; d.fehler = f; P.planen();
    });
  }
  function aktuellerDok(weg) { var w = wegTeile(weg); return w.id ? dok[w.id] : null; }

  // ------------------------------------------------------------ Speichern
  function geaendert(d) {
    d.aenderung++; d.offen = true;
    // Ein stehender Druckbogen zeigt den alten Stand.
    if (bogen && bogen.d === d && !d.druckLaeuft) druckbogenWeg();
    if (!d.konflikt) d.speichern = "ausstehend";
    clearTimeout(d.timer);
    if (!d.konflikt) d.timer = setTimeout(function () { speichern(d); }, SPEICHERN_NACH);
    standZeigen(d); spaeterZeichnen();
  }
  /* Beim Tippen baut sich nichts neu auf: Das Feld zeigt den Buchstaben selbst, und nur was sofort stimmen
   * muss (der Speicherstand unten, Rückgängig in der Leiste) ändert sich an Ort und Stelle. Alles Übrige
   * (Wortzahl, Gliederung, Titel in der Kopfzeile) zeichnet die Seite, sobald die Hände kurz ruhen. */
  var RUHE = 350, ruheUhr = 0;
  function spaeterZeichnen() {
    clearTimeout(ruheUhr);
    ruheUhr = setTimeout(function () {
      var a = document.activeElement;
      // Mitten in einer Komposition (Akzente, asiatische Schriften) wartet der Neuaufbau.
      if (a && a._inKomposition) spaeterZeichnen(); else P.planen();
    }, RUHE);
  }
  function standZeigen(d) {
    if (imEditor() !== d) return;
    var alt = document.querySelector(".ta-speicher-aktionen");
    if (alt) alt.setAttribute("data-zustand", d.speichern);
    if (alt && alt.getAttribute("data-anzeige") !== speicherZustand(d)) {
      var neu = speicherAktionen(d), fokus = alt.contains(document.activeElement);
      alt.replaceWith(neu);
      if (fokus) neu.querySelector("button").focus({ preventScroll: true });
    }
    [["text-band-rueck", d.rueck], ["text-band-vor", d.vor]].forEach(function (x) {
      var k = document.querySelector(P.auswahl("data-k", x[0]));
      if (k && k.disabled === !!x[1].length) k.disabled = !x[1].length;
    });
  }
  function speichern(d) {
    clearTimeout(d.timer); d.timer = 0;
    if (d.konflikt || d.status !== "ok") return;
    if (d.laeuft) { d.nochmal = true; return; }
    if (d.speichern === "gespeichert") return;
    var stand = d.aenderung;
    var arg = befehlArg(d, { revision: d.revision, bloecke: klon(d.bloecke) });
    // Ganz leere Zeilen der Angaben (eben hinzugefügt) nimmt der Server nicht auf.
    if (Array.isArray(d.angaben)) arg.angaben = klon(d.angaben);
    // Ein geleerter Titel gilt: Der Kern verlangt einen Namen, also heißt der Text dann „Ohne Titel“.
    arg.titel = d.titel.trim() || t("texte.ohneTitel");
    var tax = d.taxGeaendert;
    if (tax) { arg.kategorien = (d.kopf.kategorien || []).slice(); d.taxGeaendert = false; }
    var beschr = d.beschrGeaendert;
    if (beschr) { arg.beschreibung = d.kopf.beschreibung || ""; d.beschrGeaendert = false; }
    d.laeuft = true; d.speichern = "speichert"; standZeigen(d);
    Verbindung.befehl("text_speichern", arg).then(function (x) {
      d.laeuft = false; d.speicherFehler = null;
      // Unveränderter Text: der Server antwortet ohne neue Revision, das ist kein Fehler.
      d.revision = x.revision; d.gespeichertUm = x.geaendert;
      var bl = d.bloecke, altKopf = d.kopf || {}; d.kopf = Object.assign({}, x); delete d.kopf.bloecke; d.bloecke = bl;
      // Kategorien, die während dieser Speicherung umgeschaltet wurden, kennt die
      // Antwort noch nicht: Sie bleiben, und die nächste Speicherung schickt sie (sonst gingen sie
      // verloren; ab 0.15.1, gefunden über den wackligen Ablauf editor_handy_032).
      if (d.taxGeaendert) d.kopf.kategorien = (altKopf.kategorien || []).slice();
      if (d.beschrGeaendert) d.kopf.beschreibung = altKopf.beschreibung;
      // Antwortet der Server „wie bisher“ ohne die Sprache, gilt die gelesene weiter.
      if (d.kopf.sprache === undefined) d.kopf.sprache = altKopf.sprache;
      var dd = P.zustand.daten || {};
      delete dd["text-versionen:" + d.id];
      delete dd.texte;
      // Steht wieder da, was zuletzt gespeichert war (Rückgängig), ist nichts mehr offen.
      if (d.aenderung === stand && !d.nochmal) { d.speichern = "gespeichert"; offenPruefen(d); }
      else { d.nochmal = false; d.speichern = "ausstehend"; d.timer = setTimeout(function () { speichern(d); }, 400); }
      // Die Vorschau zeigt den gespeicherten Entwurf: nach jedem Speichern neu laden.
      if (webVorschauAn(d) && P.websiteVorschauNeu) P.websiteVorschauNeu();
      standZeigen(d); spaeterZeichnen();
    }, function (f) {
      d.laeuft = false; d.nochmal = false;
      if (tax) d.taxGeaendert = true;
      if (beschr) d.beschrGeaendert = true;
      if (f && f.code === "konflikt") {
        // details: {id, revision, geaendert}; den Text selbst holt erst „Aktuelle Version laden“.
        d.konflikt = { rev: f.details && f.details.revision != null ? f.details.revision : null };
        d.konfliktZu = false; d.speichern = "konflikt";
      } else {
        d.speichern = "fehler"; d.speicherFehler = f;
        d.timer = setTimeout(function () { if (d.speichern === "fehler") { d.speichern = "ausstehend"; speichern(d); } }, 5000);
      }
      P.planen();
    });
  }
  // Vor „Veröffentlichen“ (website.js, ab Etappe 1): jeden offenen Text speichern (der Kern nimmt die
  // gespeicherte Revision, und was online geht, ist entschieden), danach ihre Köpfe neu lesen (Stand auf der Website).
  P.texteSichern = function () { return Promise.all(Object.keys(dok).map(function (k) { return dok[k].status === "ok" ? behalten(dok[k]) : null; })); };
  P.textKoepfeNeu = function () { Object.keys(dok).forEach(function (k) { if (dok[k].status === "ok") laden(k); }); };
  // Für andere Seiten (Umbenennen in der Textliste, Website): den Text über diesen Speicherweg sichern;
  // erfüllt sich mit der gespeicherten Revision, scheitert bei Konflikt oder Fehler.
  P.textSichern = function (id) {
    var d = dok[id];
    if (!d || d.status !== "ok") return Promise.resolve(d ? d.revision : null);
    if (d.konflikt) return Promise.reject({ code: "konflikt" });
    if (d.speichern !== "gespeichert" || d.laeuft) speichern(d);
    return new Promise(function (ja, nein) {
      var bis = Date.now() + 15000;
      (function warte() {
        if (d.speichern === "gespeichert" && !d.laeuft) ja(d.revision);
        else if (d.speichern === "konflikt" || d.speichern === "fehler" || Date.now() > bis) nein(d.speicherFehler || { code: d.speichern });
        else setTimeout(warte, 100);
      })();
    });
  };
  function konfliktLaden(d) {
    Verbindung.befehl("text_lesen", befehlArg(d)).then(function (x) {
      uebernehmen(d, x); basisSetzen(d); d.aenderung++; B.toast(t("text.geladen")); P.planen();
    }, function (f) { B.fehlerToast(f); });
  }
  function alsText(d) {
    return [d.titel].concat(d.bloecke.map(function (b) { var s = b.daten || {}; return b.art === "spalten" ? [b.text, s.spalten === 3 ? s.mitte : "", s.rechts].filter(Boolean).join("\n\n") : b.text; })).filter(Boolean).join("\n\n");
  }
  // Beim Verlassen der Seite nichts liegen lassen
  P.beiWegwechsel(function () {
    Object.keys(dok).forEach(function (k) { var d = dok[k]; if (d.timer && d.speichern === "ausstehend") speichern(d); });
    schnellZu(); naviZurueck();
  });
  // Noch nicht gesichert (auch eine laufende Sicherung): Neuladen und Schließen fragen nach, ein
  // Wechsel der Website wartet (rahmen.js, P.ungespeichert).
  P.ungespeichert("text-editor", function () {
    return Object.keys(dok).some(function (k) { return dok[k].status === "ok" && dok[k].speichern !== "gespeichert"; });
  });

  // ------------------------------------------------------------ Rückgängig
  function stand(d) {
    var el = document.activeElement, sel = el && el._d === d ? auswahlLesen(el) : null;
    return { titel: d.titel, bloecke: klon(d.bloecke), fokus: sel ? { block: d.fokusBlock, key: el._key, pos: sel.a } : null, bereich: P.bereich.merken(d) };
  }
  function standLaden(d, s) {
    P.bereich.beenden();
    d.titel = s.titel; d.bloecke = bloeckeBehalten(d, s.bloecke); d.schnappKey = null;
    if (s.bereich) P.bereich.laden(d, s.bereich);
    else if (s.fokus) { d.folgen = s.fokus.block; d.fokusBlock = s.fokus.block; d.fokusZiel = { key: s.fokus.key, pos: s.fokus.pos }; }
    geaendert(d); P.planen();
  }
  /** Ein Schritt für „Rückgängig“. Was danach getippt wird, ist ein eigener (schnappKey: das Feld, in dem gerade getippt wird). */
  function sichern(d) { d.rueck.push(stand(d)); if (d.rueck.length > 100) d.rueck.shift(); d.vor = []; d.letzteSchnapp = Date.now(); d.schnappKey = null; }
  function rueckgaengig(d) {
    if (!d.rueck.length) return;
    d.vor.push(stand(d)); var s = d.rueck.pop(); standLaden(d, s);
  }
  function wiederholen(d) {
    if (!d.vor.length) return;
    d.rueck.push(stand(d)); var s = d.vor.pop(); standLaden(d, s);
  }

  // ------------------------------------------------------------ Editierbare Felder
  var reg = {}; // Schlüssel → Knoten des aktuellen Zeichnens
  // Beim Bauen einer Zeile (zeileHolen): welche Felder in ihr stehen, und ob sie nur aufgefrischt werden.
  var zeilenFelder = null, auffrischen = false;
  function feldSchluessel(d, key) { return "text:" + d.id + ":" + key; }
  function attribut(el, k, v) { if (el.getAttribute(k) !== v) el.setAttribute(k, v); }
  function auswahlLesen(el) {
    var s = window.getSelection(); if (!s || !s.rangeCount) return null;
    var r = s.getRangeAt(0); if (!el.contains(r.startContainer)) return null;
    var a = versatz(el, r.startContainer, r.startOffset);
    return { a: a, e: versatz(el, r.endContainer, r.endOffset), notiz: P.inline.markeOrt(el,r,a) };
  }
  function versatz(el, k, o) { var r = document.createRange(); r.selectNodeContents(el); try { r.setEnd(k, o); } catch (e) { return 0; } return r.toString().length; }
  function punkt(el, n) {
    var w = document.createTreeWalker(el, NodeFilter.SHOW_TEXT), k, rest = n;
    while ((k = w.nextNode())) { if (rest <= k.length) return [k, rest]; rest -= k.length; }
    return [el, el.childNodes.length];
  }
  function auswahlSetzen(el, a, e, notiz) {
    var len = el.textContent.length;
    if (a == null || a < 0 || a > len) a = len;
    if (e == null || e < 0 || e > len) e = a;
    var r = document.createRange(), marke = a===e && P.inline.markePunkt(el,notiz), p1 = marke || punkt(el, a), p2 = marke || punkt(el, e);
    try { r.setStart(p1[0], p1[1]); r.setEnd(p2[0], p2[1]); var s = window.getSelection(); s.removeAllRanges(); s.addRange(r); } catch (x) {}
  }

  /** Ein editierbarer Textknoten, der den Neuaufbau übersteht.
   *  o: {klasse, stil, platzhalter, text, onText, onKey, onFokus, vorher, einzeilig} */
  function feld(d, key, o, statisch) {
    if (statisch) { var stat = h("div", { class: "ta-ed " + (o.klasse || ""), style: o.stil || null, "data-platzhalter": o.platzhalter || "" }); P.inline.feld(stat,d,key,Object.assign({},o,{lesen:auswahlLesen,setzen:auswahlSetzen}),true); return stat; }
    var el = P.bleibend(feldSchluessel(d, key), function () {
      var n = document.createElement("div");
      n.setAttribute("contenteditable", "plaintext-only");
      if (n.contentEditable !== "plaintext-only") n.setAttribute("contenteditable", "true");
      n.setAttribute("role", "textbox"); n.setAttribute("spellcheck", "false");
      function eingabe() { if (n.textContent === "" && n.firstChild) n.textContent = ""; var wo = auswahlLesen(n); P.inline.aendern(n._d,n._key,n._o.text || "",n.textContent,wo && wo.a === wo.e ? wo.a : null); n._o.onText(n.textContent); n._o.text=n.textContent; P.inline.zeichnen(n,n._d,n._key,n.textContent); }
      n.addEventListener("input", function (e) { if (e.isComposing) return; eingabe(); });
      n.addEventListener("compositionstart", function () { n._inKomposition = true; if (n._o.vorher) n._o.vorher(); P.inline.vorEingabe(n); });
      n.addEventListener("compositionend", function () { n._inKomposition = false; eingabe(); P.planen(); });
      n.addEventListener("beforeinput", function (e) {
        if (e.isComposing) return;
        if (e.inputType === "historyUndo" || e.inputType === "historyRedo") {
          e.preventDefault(); if (e.inputType === "historyUndo") rueckgaengig(n._d); else wiederholen(n._d); return;
        }
        if ((e.inputType === "deleteContentBackward" || e.inputType === "deleteContentForward") && n._o.onKey) {
          n._o.onKey({ key: e.inputType === "deleteContentBackward" ? "Backspace" : "Delete", preventDefault: function () { e.preventDefault(); } }, n);
          if (e.defaultPrevented) return;
        }
        if ((e.inputType === "insertParagraph" || e.inputType === "insertLineBreak") && n._o.onKey) {
          e.preventDefault(); n._o.onKey({ key: "Enter", shiftKey: e.inputType === "insertLineBreak", preventDefault: function () {} }, n); return;
        }
        if (n._o.vorher) n._o.vorher();
        P.inline.vorEingabe(n);
      });
      n.addEventListener("keydown", function (e) { if (n._o.onKey) n._o.onKey(e, n); });
      n.addEventListener("focus", function () { if (n._o.onFokus) n._o.onFokus(); });
      n.addEventListener("paste", function (e) { P.ablage.einfuegen(e, n); });
      return n;
    });
    el._o = o; el._key = key; el._d = d;
    attribut(el, "class", "ta-ed " + (o.klasse || ""));
    attribut(el, "style", o.stil || "");
    attribut(el, "data-platzhalter", o.platzhalter || "");
    attribut(el, "aria-label", o.name || o.platzhalter || "");
    attribut(el, "aria-multiline", o.einzeilig ? "false" : "true");
    if (o.lang) attribut(el, "lang", o.lang);
    if (!el._inKomposition) P.inline.feld(el,d,key,Object.assign({},o,{lesen:auswahlLesen,setzen:auswahlSetzen}),false);
    reg[key] = el;
    if (zeilenFelder) zeilenFelder.push(key);
    return auffrischen ? null : el;
  }

  /** Nach einer Eingabe: Modell und Feld stehen schon. Im Drucklayout zählen die Seiten mit dem nächsten Bild,
   *  und die Fläche folgt der Schreibmarke; alles andere kommt mit der nächsten Pause (spaeterZeichnen). Das Feld
   *  zeigt jetzt, was der Browser hineinschrieb, nicht mehr, was zuletzt gezeichnet wurde (zeileAnders). */
  function nachEingabe(d, id) {
    zeileAnders(d, id); geaendert(d);
    if (!fliessend(d)) druckFolgen(d);
  }
  /** Das Feld einer Zeile hat sich außerhalb des Zeichnens geändert: Das nächste Zeichnen frischt sie auch dann
   *  auf, wenn ihr Block wieder lautet wie beim letzten Mal (Strg+Z gleich nach der ersten Taste). */
  function zeileAnders(d, id) { var x = id && d.zeilen && d.zeilen.get(id); if (x) x.stand = null; }
  var folgenPlan = 0;
  function druckFolgen(d) {
    cancelAnimationFrame(folgenPlan);
    folgenPlan = requestAnimationFrame(function () {
      var m = imEditor() === d && !fliessend(d) ? flussMass(d) : null;
      if (!m) return;
      if (seitenZaehlen(d, m)) blaetterSetzen(d, m.g);
      markeFolgen(d);
    });
  }
  /** Die Zahl der Seiten aus der Marke am Ende des Flusses; wahr, wenn sie sich geändert hat. */
  function seitenZaehlen(d, m) {
    var ende = m.f.querySelector("[data-flussende]"), er = ende && ende.getClientRects()[0], vorher = d.seiten;
    d.seiten = er ? seiteVon(m, er) + 1 : 1;
    return d.seiten !== vorher;
  }
  function schnappschuss(d, key) {
    return function () {
      if (d.schnappKey !== key || Date.now() - d.letzteSchnapp > 1200) { sichern(d); d.schnappKey = key; }
      d.letzteSchnapp = Date.now();
    };
  }

  // ------------------------------------------------------------ Blockoperationen
  function index(d, id) { for (var i = 0; i < d.bloecke.length; i++) if (d.bloecke[i].id === id) return i; return -1; }
  function zellen(b) {
    var z = String(b.text || "").split("\n").map(function (r) { return r.split("\t"); });
    var n = Math.max.apply(null, z.map(function (r) { return r.length; }));
    return z.map(function (r) { while (r.length < n) r.push(""); return r; });
  }
  function ersteTaste(b, ende) {
    // Galerie und Einbettung haben keine Schreibfelder im Blatt (ihre Felder sind gewöhnliche Eingaben).
    if (!b || b.art === "umbruch" || b.art === "galerie" || b.art === "einbettung" || ["karten","kennzahlen","fragen","zeitleiste","trennlinie","textliste"].indexOf(b.art)>=0) return null;
    if (b.art === "schritte" || b.art === "checkliste") { var n = String(b.text).split("\n").length; return b.id + ":s" + (ende ? n - 1 : 0); }
    if (b.art === "tabelle") { var z = zellen(b); return b.id + ":c" + (ende ? (z.length - 1) + "_" + (z[0].length - 1) : "0_0"); }
    if (b.art === "spalten" && ende) return b.id + ":r";
    return b.id + ":t";
  }
  /** Ein Feld sofort auf seinen neuen Text bringen, mit Formaten und Fußnoten; das Modell steht schon. */
  function feldAngleichen(key, text) { var n = reg[key]; if (!n) return; P.inline.zeichnen(n, n._d, key, text); n._o.text = text; zeileAnders(n._d, key.slice(0, key.indexOf(":"))); }
  /** Fokus sofort setzen, wenn der Knoten schon im Dokument steht: sonst
   *  landen schnell getippte Zeichen bis zum nächsten Zeichnen im alten Feld. */
  function fokussieren(d, blockId, key, pos, spaeter) {
    P.bereich.beenden();
    var n = reg[key];
    d.folgen = blockId; d.fokusBlock = blockId; d.markeFolgen = true;
    if (!spaeter && n && n.isConnected && n._d === d) { n.focus({ preventScroll: true }); auswahlSetzen(n, pos, pos); d.fokusZiel = null; P.bereich.markeZeigen(d, n, pos); }
    else d.fokusZiel = { key: key, pos: pos, block: blockId };
    P.planen();
  }
  /** Nur die Schreibmarke wandert in ein anderes Feld, am Text ändert sich nichts: Der Fokus zeichnet selbst, was
   *  er ändert (fokusVon). So bleibt der Weg von Absatz zu Absatz auch bei gehaltener Taste flüssig. */
  function wandern(d, blockId, key, pos) {
    P.bereich.beenden();
    var n = reg[key];
    if (!n || !n.isConnected || n._d !== d) { fokussieren(d, blockId, key, pos); return; }
    d.fokusZiel = null; n.focus({ preventScroll: true }); auswahlSetzen(n, pos, pos);
    P.bereich.markeZeigen(d, n, pos);
  }
  function neuerBlock(art) { return P.bau.bauen(art,neuerGrundBlock); }
  function neuerGrundBlock(art) {
    var b = { id: neueId(), art: art, text: "", daten: {} };
    if (art === "ueberschrift") b.daten.ebene = 2;
    if (art === "schritte") b.text = "\n\n";
    if (art === "tabelle") b.text = "\t\t\n\t\t\n\t\t";
    if (art === "galerie") b.daten = { spalten: 2, bilder: [] };
    if (art === "einbettung") b.daten = { adresse: "" };
    return b;
  }
  function einfuegen(d, art, idx, gesichert) {
    if (!gesichert) sichern(d);
    var b = neuerBlock(art);
    d.bloecke.splice(Math.max(0, Math.min(idx, d.bloecke.length)), 0, b);
    geaendert(d);
    fokussieren(d, b.id, ersteTaste(b, false), 0);
  }
  // ------------------------------------------------------------ Einfügen
  /* Eingefügt wird auf einem Weg (ab 1.0.0): Die Galerie (editor_abschnitte.js › fenster, aus „Einfügen“ in
   * der Leiste und dem „+“ einer leeren Zeile) und die kurze Liste hinter „/“ zeigen dasselbe Verzeichnis und
   * rufen dieselbe Funktion. Wohin das Neue kommt: an die Stelle der leeren Zeile, an der man steht oder an
   * der „+“ oder „/“ stand (`ersetzt`, ihre Kennung), sonst hinter den gewählten Block, ohne Wahl ans Ende der
   * gezeigten Seite. Alles mit Rückgängig. */
  var GALERIE = "tgalerie", galerieZiel = null;
  function leererAbsatz(b) { return !!b && b.art === "absatz" && !b.text && !(b.daten && b.daten.formate); }
  function einsetzen(d, neu, ersetzt) {
    P.bereich.beenden();
    var i = index(d, ersetzt || d.fokusBlock), b = d.bloecke[i], eins = d.bloecke.length === 1;
    // Der getippte Suchtext („/tab“) gehört nicht zum Text: Rückgängig führt zur leeren Zeile zurück.
    if (b && ersetzt) { b.text = ""; feldAngleichen(b.id + ":t", ""); }
    sichern(d);
    if (leererAbsatz(b)) d.bloecke.splice.apply(d.bloecke, [i, 1].concat(neu));
    else if (eins && leererAbsatz(d.bloecke[0])) d.bloecke = neu;
    else d.bloecke.splice.apply(d.bloecke, [i >= 0 ? i + 1 : seitenEnde(d), 0].concat(neu));
    geaendert(d);
  }
  /** Einen Block ohne Schreibfeld wählen (Galerie, Trennlinie …): Der Fokus geht an seinen Griff. Das Fenster
   *  „Einfügen“ gibt ihn beim Schließen erst dem alten Feld zurück; darum gilt die Wahl danach noch einmal. */
  function blockOhneFeld(d, id) {
    d.folgen = id; d.fokusBlock = id; P.planen();
    P.danach(function () {
      var g = document.querySelector(P.auswahl("data-k", "text-griff-" + id));
      if (g) g.focus({ preventScroll: true });
      if (d.fokusBlock !== id) { d.fokusBlock = id; P.planen(); }
    }, true);
  }
  function bausteinEinfuegen(d, art, ersetzt, daten) {
    var b = neuerBlock(art), k = ersteTaste(b, false);
    if (daten) Object.assign(b.daten, daten);
    einsetzen(d, [b], ersetzt);
    if (!k && (art === "umbruch" || art === "trennlinie")) {
      // Hinter einem Umbruch oder einer Linie schreibt man weiter.
      var n = d.bloecke[index(d, b.id) + 1];
      if (!n) { n = neuerBlock("absatz"); d.bloecke.push(n); }
      if (ersteTaste(n, false)) { b = n; k = ersteTaste(n, false); }
    }
    // Ein Baustein ohne Schreibfeld ist nach dem Einfügen der gewählte: Seine Leiste mit den Einstellungen steht sofort da.
    if (k) fokussieren(d, b.id, k, 0, true); else blockOhneFeld(d, b.id);
  }
  /** Seitenvorlagen (Startseite, Über mich, Kontakt …): Der Kern liefert die Bausteine in der Sprache der
   *  Website (website_vorlagen_lesen). In einem leeren Text wird „Ohne Titel“ zum Titel der Vorlage. */
  function vorlageEinfuegen(d, k, ersetzt) {
    Verbindung.befehl("website_vorlagen_lesen", {}).then(function (x) {
      var v = (x.vorlagen || []).find(function (v) { return v.kennung === k; });
      if (!v) return;
      var neu = v.bloecke.map(function (x) { return Object.assign(klon(x), { id: neueId(), daten: klon(x.daten || {}) }); });
      var leer = d.bloecke.length === 1 && (leererAbsatz(d.bloecke[0]) || d.bloecke[0].id === ersetzt);
      einsetzen(d, neu, ersetzt);
      if (leer && (!d.titel.trim() || d.titel === t("texte.ohneTitel"))) d.titel = v.titel;
      P.planen();
    }, function (f) { B.fehlerToast(f); });
  }
  /** Fügt einen Eintrag des Verzeichnisses ein (P.abschnitte.katalog). Ein fertiger Abschnitt ist danach
   *  gewählt: seine Leiste und die Karte „Gestaltung des Abschnitts“ stehen gleich bereit. */
  function eintragEinfuegen(d, e, ersetzt) {
    schnellZu();
    if (e.typ === "vorlage") vorlageEinfuegen(d, e.id, ersetzt);
    else if (e.typ === "baustein") bausteinEinfuegen(d, e.art, ersetzt, e.daten);
    else {
      var x = e.bau(), neu = Object.assign(klon(x), { id: neueId(), daten: klon(x.daten || {}) });
      einsetzen(d, [neu], ersetzt);
      abschnittWaehlen(d, neu.id);
    }
  }
  /** Was dieser Text anbietet: Abschnitte der Website und Vorlagen nur mit der Website-Funktion, den Seitenumbruch nicht auf Seiten der Website. */
  function einfuegeWahl(d) { var seite = (d.kopf || {}).ort === "seite"; return { website: P.websiteAn(), druck: !(seite && P.websiteAn()), seite: seite }; }
  function galerieOeffnen(d, ersetzt) { schnellZu(); galerieZiel = ersetzt || null; P.setze({ offen: GALERIE }); }
  function galerieFenster(d) {
    return P.abschnitte.fenster(Object.assign(einfuegeWahl(d), {
      onEinfuegen: function (e) { var z = galerieZiel; galerieZiel = null; P.setze({ offen: null }); eintragEinfuegen(d, e, z); },
      onSchliessen: function () {
        var z = galerieZiel; galerieZiel = null; P.setze({ offen: null });
        if (z && index(d, z) >= 0) fokussieren(d, z, z + ":t", -1, true); else B.fokus("text-baustein");
      } }));
  }

  /* „/“ am Anfang einer leeren Zeile: eine kurze Liste zum Einfügen. Der Fokus bleibt in der Zeile, was dort
   * hinter dem „/“ steht, filtert („/tab“ zeigt Tabelle). Pfeile wählen, Enter fügt ein; Esc schließt und
   * lässt den getippten Text stehen. Passt nichts, verschwindet die Liste und kommt zurück, sobald wieder
   * etwas passt. schnell = {d, id (Block), i (gewählter Eintrag)}. */
  var schnell = null;
  function schnellZu() { schnell = null; }
  function schnellTreffer() {
    var b = schnell && schnell.d.bloecke[index(schnell.d, schnell.id)];
    if (!b || b.art !== "absatz" || !/^\/[^\n]{0,40}$/.test(b.text)) return null;
    return P.editor.filtern(P.abschnitte.katalog(einfuegeWahl(schnell.d)), b.text.slice(1));
  }
  /** Tasten der Zeile, solange die Liste offen ist; wahr, wenn die Liste sie verbraucht hat. */
  function schnellTaste(d, b, e) {
    if (!schnell || !b || schnell.d !== d || schnell.id !== b.id) return false;
    var l = schnellTreffer(), i = schnell.i;
    if (!l) { schnellZu(); return false; }
    if (!l.length) return false;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") schnell.i = (i + (e.key === "ArrowUp" ? l.length - 1 : 1)) % l.length;
    else if (e.key === "Escape") { if (e.stopPropagation) e.stopPropagation(); schnellZu(); }
    else if ((e.key === "Enter" && !e.shiftKey) || e.key === "Tab") { e.preventDefault(); eintragEinfuegen(d, l[Math.min(i, l.length - 1)], b.id); return true; }
    else return false;
    e.preventDefault(); P.planen();
    return true;
  }
  function schnellLegen() {
    var l = document.getElementById("ta-schnell"), el = schnell && reg[schnell.id + ":t"];
    if (!l || !el || !el.isConnected) return;
    B.platzieren(l, el, { links: true });
    // Kompakt: Sie nimmt nicht die ganze Höhe bis zum Fensterrand, der Rest rollt.
    if (parseFloat(l.style.maxHeight) > 336) l.style.maxHeight = "336px";
  }
  window.addEventListener("resize", schnellLegen);
  document.addEventListener("scroll", function (e) { if (schnell && !(e.target.id === "ta-schnell")) schnellLegen(); }, true);
  /** Wer die Zeile verlässt oder daneben klickt, schließt die Liste. Sie wird nur ausgeblendet, nicht neu
   *  gezeichnet: Ein Neuaufbau zwischen Drücken und Loslassen nähme dem Klick sein Ziel. */
  function schnellWeg() { schnellZu(); var l = document.getElementById("ta-schnell"); if (l) l.hidden = true; }
  document.addEventListener("focusin", function (e) { if (schnell && e.target !== reg[schnell.id + ":t"]) schnellWeg(); });
  document.addEventListener("mousedown", function (e) { if (schnell && !(e.target.closest && e.target.closest("#ta-schnell"))) schnellWeg(); }, true);
  function schnellListe(d) {
    var l = schnell && schnell.d === d ? schnellTreffer() : null;
    if (schnell && !l) schnellZu();
    var offen = !!(l && l.length), key = schnell && schnell.id + ":t";
    P.danach(function () {
      var feldAlt = document.querySelector('[aria-controls="ta-schnell"]'), el = offen ? reg[key] : null;
      if (feldAlt && feldAlt !== el) ["aria-controls", "aria-activedescendant", "aria-autocomplete", "aria-expanded"].forEach(function (a) { feldAlt.removeAttribute(a); });
      if (!el) return;
      el.setAttribute("aria-controls", "ta-schnell"); el.setAttribute("aria-autocomplete", "list"); el.setAttribute("aria-expanded", "true");
      el.setAttribute("aria-activedescendant", "ta-schnell-" + schnell.i);
      schnellLegen();
      var an = document.getElementById("ta-schnell-" + schnell.i);
      if (an) an.scrollIntoView({ block: "nearest" });
    });
    if (!offen) return null;
    schnell.i = Math.min(schnell.i, l.length - 1);
    // Ohne Suchtext stehen die Gruppen dabei, gefiltert nur die Treffer.
    var b = d.bloecke[index(d, schnell.id)], gruppen = b.text === "/" ? P.abschnitte.gruppenVon(l) : null;
    return h("div", { class: "ta-schnell", id: "ta-schnell", role: "listbox", "aria-label": t("wl.einfuegen"), "data-k": "text-schnell", "data-scroll": "text-schnell", style: "visibility:hidden", onMousedown: function (e) { e.preventDefault(); } },
      l.map(function (e, i) {
        var neu = gruppen && (i === 0 || l[i - 1].gruppe !== e.gruppe) ? gruppen.find(function (g) { return g.id === e.gruppe; }) : null;
        return [neu ? h("div", { class: "ta-schnell-gruppe", role: "presentation" }, neu.name) : null,
          h("div", { class: "ta-schnell-eintrag", role: "option", id: "ta-schnell-" + i, "aria-selected": String(i === schnell.i), "data-k": "text-schnell-" + e.id, onClick: function () { eintragEinfuegen(d, e, schnell.id); } },
            P.bau.symbol(e.icon), h("span", null, e.name))];
      }));
  }
  /** Wählt einen Block und holt ihn in den Blick; hat er ein Schreibfeld, steht die Schreibmarke darin. */
  function abschnittWaehlen(d, id) {
    var b = d.bloecke[index(d, id)], k = ersteTaste(b, false);
    d.fokusBlock = id; d.folgen = id;
    if (k) fokussieren(d, id, k, 0, true); else blockOhneFeld(d, id);
    P.danach(function () { var z = document.querySelector("[data-blatt] " + P.auswahl("data-bid", id)); if (z && z.scrollIntoView) z.scrollIntoView({ block: "nearest" }); });
  }
  function gestaltungSetzen(d, b, k, w) {
    sichern(d);
    var g = Object.assign({}, (b.daten || {}).gestaltung);
    if (w == null) delete g[k]; else g[k] = w;
    b.daten = Object.assign({}, b.daten);
    if (Object.keys(g).length) b.daten.gestaltung = g; else delete b.daten.gestaltung;
    d.fokusBlock = b.id; geaendert(d); P.planen();
  }
  function blockVerschieben(d, b, n) {
    var i = index(d, b.id), j = i + n;
    if (i < 0 || j < 0 || j >= d.bloecke.length) return;
    sichern(d); d.bloecke.splice(i, 1); d.bloecke.splice(j, 0, b);
    d.fokusBlock = b.id; d.folgen = b.id; geaendert(d); P.planen();
  }
  function blockDuplizieren(d, b) {
    var i = index(d, b.id); if (i < 0) return;
    var neu = Object.assign(klon(b), { id: neueId() });
    sichern(d); d.bloecke.splice(i + 1, 0, neu); geaendert(d);
    abschnittWaehlen(d, neu.id);
  }
  /** Ob der Block ein Abschnitt mit Gestaltung ist: nur auf Seiten der Website. */
  function abschnittAn(d, b) { return !!b && P.websiteAn() && (d.kopf || {}).ort === "seite" && P.abschnitte.gestaltbar(b.art); }
  function entfernen(d, id) {
    var i = index(d, id); if (i < 0) return;
    sichern(d); d.bloecke.splice(i, 1); d.fokusBlock = null;
    if (!d.bloecke.length) d.bloecke.push(neuerBlock("absatz"));
    geaendert(d);
    var v = d.bloecke[i - 1] || d.bloecke[i];
    if (v && ersteTaste(v, true)) fokussieren(d, v.id, ersteTaste(v, true), -1); else P.planen();
  }
  function nachBlock(d, b, gesichert) {
    var i = index(d, b.id), n = d.bloecke[i + 1];
    if (n && n.art === "absatz" && !n.text) fokussieren(d, n.id, ersteTaste(n), 0);
    else einfuegen(d, "absatz", i + 1, gesichert);
  }
  /** Ob in einem Absatz nichts steht, auch keine Fußnote und keine Quelle: Ihn darf eine Taste ganz entfernen. */
  function unbeschrieben(b) { return !!b && !!TEXTARTIG[b.art] && !b.text && !(b.daten || {}).von && !P.inline.hatNotiz(b, "t"); }
  /** Die Zeile eines neuen Blocks sofort an ihren Platz setzen; das nächste Zeichnen übernimmt sie, wie sie ist. */
  function zeileDazu(d, n, neben, davor) {
    var wo = index(d, n.id), z = zeileHolen(d, n, wo, nummern(d)[wo], zeilenLage(d));
    if (davor) neben.before(z); else neben.after(z);
  }
  /* Enter wie in Word (ab 1.7.0). Am Anfang eines Absatzes kommt darüber eine leere Zeile dazu, und er selbst rückt
   * nach unten, wie er ist: So schiebt Enter eine Überschrift Zeile für Zeile auf die nächste Seite. Mitten darin
   * behalten beide Teile die Art (die Quelle eines Zitats geht mit dem hinteren). Am Ende folgt ein gewöhnlicher
   * Absatz, in einer Liste der nächste Punkt. Die leere Zeile ist immer ein gewöhnlicher Absatz: Eine leere
   * Überschrift stünde sonst in der Gliederung. Liefert den Block, in dem die Schreibmarke danach steht. */
  function teilen(d, b, sel, text, setzen) {
    sichern(d);
    if (b.art === "liste" && !text) { b.art = "absatz"; delete b.daten.nummeriert; geaendert(d); fokussieren(d, b.id, b.id + ":t", 0); return b; }
    var akt = document.activeElement, zeileAlt = akt && akt.closest ? akt.closest(".ta-zeile") : null, seite = !!akt && akt._key === b.id + ":r";
    var laufend = !!TEXTARTIG[b.art] && !seite, vor = text.slice(0, sel.a), nach = text.slice(sel.e), alt = b.daten || {}, mitNotiz = P.inline.hatNotiz(b, "t");
    var n = { id: neueId(), art: b.art === "liste" ? "liste" : "absatz", text: "", daten: b.art === "liste" ? { nummeriert: !!alt.nummeriert } : {} };
    if (laufend && !sel.e && (text || mitNotiz)) {
      d.bloecke.splice(index(d, b.id), 0, n);
      geaendert(d);
      if (zeileAlt) zeileDazu(d, n, zeileAlt, true);
      fokussieren(d, b.id, b.id + ":t", 0);
      return b;
    }
    setzen(vor);
    n.text = nach;
    if (laufend && nach) { n.art = b.art; if (alt.ebene) n.daten.ebene = alt.ebene; }
    if (alt.ausrichtung && n.art === b.art) n.daten.ausrichtung = alt.ausrichtung;
    P.inline.teilen(b, n, seite ? "r" : "t", sel.a, sel.e);
    if (n.art === "zitat" && alt.von) {
      n.daten.von = alt.von; delete b.daten.von;
      if (b.daten.formate && b.daten.formate.q) { n.daten.formate = Object.assign({}, n.daten.formate, { q: b.daten.formate.q }); delete b.daten.formate.q; }
    }
    // War bis hierher alles markiert, bleibt darüber eine leere Zeile, keine leere Überschrift.
    if (laufend && nach && !vor && b.art !== "liste") { b.art = "absatz"; b.daten = alt.ausrichtung ? { ausrichtung: alt.ausrichtung } : {}; }
    d.bloecke.splice(index(d, b.id) + 1, 0, n);
    geaendert(d);
    if (zeileAlt) {
      if (akt._key === b.id + ":t" || akt._key === b.id + ":r") feldAngleichen(akt._key, vor);
      zeileDazu(d, n, zeileAlt);
    }
    fokussieren(d, n.id, n.id + ":t", 0);
    return n;
  }
  /** Strg+Enter wie in Word: Was hinter der Schreibmarke steht, beginnt eine neue Seite. */
  function seiteBeginnen(d, b, sel, text) {
    var u = neuerBlock("umbruch"), am = sel.e ? null : b;
    if (am) sichern(d); else am = teilen(d, b, sel, text, function (v) { b.text = v; });
    d.bloecke.splice(index(d, am.id), 0, u);
    geaendert(d);
    fokussieren(d, am.id, am.id + ":t", 0);
  }
  function quelleBewahren(d, b) {
    if (b.art !== "zitat" || !(b.daten || {}).von) return;
    var quelle = neuerBlock("absatz"); quelle.text = b.daten.von;
    if(b.daten.formate&&b.daten.formate.q){quelle.daten.formate={t:klon(b.daten.formate.q)};delete b.daten.formate.q;}
    d.bloecke.splice(index(d, b.id) + 1, 0, quelle);
  }
  /* Die Rücktaste am Anfang eines Absatzes, wie in Word: Sie nimmt weg, was davor steht. Eine leere Zeile oder ein
   * Seitenumbruch verschwindet, und der Absatz rückt nach, wie er ist (so nimmt sie zurück, was Enter getan hat). Steht
   * davor Text, hängt sich der Absatz dort an und übernimmt dessen Art. Ein Punkt einer Liste verliert erst sein Zeichen. */
  function verbinden(d, b) {
    var i = index(d, b.id), v = d.bloecke[i - 1], leer = unbeschrieben(b);
    if (!TEXTARTIG[b.art]) return false;
    function schlichter() {
      sichern(d); quelleBewahren(d, b); b.art = "absatz"; b.daten = Object.assign({},b.daten && b.daten.formate ? {formate:b.daten.formate} : {},b.daten && b.daten.ausrichtung ? {ausrichtung:b.daten.ausrichtung} : {}); geaendert(d); fokussieren(d, b.id, b.id + ":t", 0); return true;
    }
    if (b.art === "liste") return schlichter();
    if (!v) {
      if (!leer) return false;
      if (b.art !== "absatz") return schlichter();
      // Die leere Zeile unter dem Titel, die Enter dort angelegt hat.
      if (d.bloecke.length < 2) return false;
      sichern(d); d.bloecke.splice(i, 1); geaendert(d); fokussieren(d, null, "titel", -1); return true;
    }
    if (v.art === "umbruch" || unbeschrieben(v)) { sichern(d); d.bloecke.splice(i - 1, 1); geaendert(d); fokussieren(d, b.id, b.id + ":t", 0); return true; }
    if (TEXTARTIG[v.art]) {
      sichern(d); quelleBewahren(d, b); var pos = v.text.length; P.inline.verbinden(v,b,pos); v.text += b.text; d.bloecke.splice(i, 1); geaendert(d); feldAngleichen(v.id + ":t", v.text); fokussieren(d, v.id, v.id + ":t", pos); return true;
    }
    if (leer && ersteTaste(v, true)) { sichern(d); d.bloecke.splice(i, 1); geaendert(d); fokussieren(d, v.id, ersteTaste(v, true), -1); return true; }
    return leer && b.art !== "absatz" ? schlichter() : false;
  }
  /** Entf am Ende eines Absatzes: dasselbe nach vorn. Ist er selbst leer, verschwindet er, und der nächste bleibt, wie er ist. */
  function verbindenNaechster(d, b) {
    var i = index(d, b.id), n = d.bloecke[i + 1];
    if (!TEXTARTIG[b.art] || !n) return false;
    if (n.art === "umbruch") { sichern(d); d.bloecke.splice(i + 1, 1); geaendert(d); fokussieren(d, b.id, b.id + ":t", b.text.length); return true; }
    if (unbeschrieben(b) && ersteTaste(n, false)) { sichern(d); d.bloecke.splice(i, 1); geaendert(d); fokussieren(d, n.id, ersteTaste(n, false), 0); return true; }
    if (!TEXTARTIG[n.art]) return false;
    sichern(d); quelleBewahren(d, n); var pos = b.text.length; P.inline.verbinden(b,n,pos); b.text += n.text; d.bloecke.splice(i + 1, 1); geaendert(d); feldAngleichen(b.id + ":t", b.text); fokussieren(d, b.id, b.id + ":t", pos); return true;
  }
  function springen(d, b, richtung) {
    var i = index(d, b.id) + richtung;
    // Was kein Schreibfeld hat (Seitenumbruch, Trennlinie, Galerie …), überspringt die Schreibmarke.
    while (i >= 0 && i < d.bloecke.length && !ersteTaste(d.bloecke[i], richtung < 0)) i += richtung;
    if (i < 0) { wandern(d, null, "titel", -1); return true; }
    var z = d.bloecke[i]; if (!z) return false;
    wandern(d, z.id, ersteTaste(z, richtung < 0), richtung < 0 ? -1 : 0); return true;
  }
  function artSetzen(d, wert) {
    if (P.bereich.aktiv(d)) {
      var l = P.bereich.bloecke(d).filter(function (x) { return TEXTARTIG[x.art]; });
      if (l.length) { sichern(d); l.forEach(function (x) { artDesBlocks(d, x, wert); }); geaendert(d); P.planen(); }
      return;
    }
    var b = d.bloecke[index(d, d.fokusBlock)];
    if (!b || !TEXTARTIG[b.art]) return;
    sichern(d); artDesBlocks(d, b, wert); geaendert(d);
    fokussieren(d, b.id, b.id + ":t", -1);
  }
  function artDesBlocks(d, b, wert) {
    if (wert !== "zitat") quelleBewahren(d, b);
    var aus = (b.daten || {}).ausrichtung;
    b.daten = Object.assign({},b.daten && b.daten.formate ? {formate:b.daten.formate} : {}, aus ? { ausrichtung: aus } : {});
    if (/^h[1-4]$/.test(wert)) { b.art = "ueberschrift"; b.daten.ebene = +wert.slice(1); }
    else if (wert === "liste" || wert === "nummeriert") { b.art = "liste"; b.daten.nummeriert = wert === "nummeriert"; }
    else b.art = wert;
  }
  function hEbene(b) { var n = (b.daten || {}).ebene; return [1, 2, 3, 4].indexOf(n) >= 0 ? n : 2; }
  function artWert(b) {
    if (!b) return "absatz";
    if (b.art === "ueberschrift") return "h" + hEbene(b);
    return b.art;
  }

  /** Tastenführung in einem Textfeld eines Blocks. */
  function tasten(d, b, art) {
    return function (e, el) {
      if (e.isComposing) return;
      if (e.defaultPrevented || schnellTaste(d, b, e)) return;
      var mod = e.ctrlKey || e.metaKey, k = e.key;
      if (kuerzel(d, e)) return;
      if (P.bereich.imFeld(d, b, e, el, art)) return;
      if (b && mod && k === "Enter") {
        // Eine Seite der Website kennt keine Seiten zum Blättern, und ein Baustein lässt sich nicht teilen: Dort folgt ein Absatz.
        e.preventDefault();
        if (ohneDruck(d) || !TEXTARTIG[b.art] || el._key !== b.id + ":t") nachBlock(d, b); else seiteBeginnen(d, b, auswahlLesen(el) || { a: 0, e: 0 }, el.textContent);
        return;
      }
      if ((k === "Delete" || k === "Backspace") && !mod && P.inline.loeschen(el,k,function(){sichern(d);},function(){zeileAnders(d, b && b.id);geaendert(d);P.planen();})) { e.preventDefault(); return; }
      var s = auswahlLesen(el) || { a: 0, e: 0 }, len = el.textContent.length;
      if (k === "Enter" && e.shiftKey && !el._o.einzeilig) { e.preventDefault(); document.execCommand("insertText", false, "\n"); return; }
      if (art.tab && k === "Tab") { if (art.tab(e.shiftKey) !== false) e.preventDefault(); return; }
      if (k === "Enter") { e.preventDefault(); if (art.enter) art.enter(s, el.textContent); }
      else if (art.zurueck && k === "Backspace" && s.a === 0 && s.e === 0) { if (art.zurueck()) e.preventDefault(); }
      else if (art.entf && k === "Delete" && s.a === len && s.e === len) { if (art.entf()) e.preventDefault(); }
    };
  }
  /** Die Kürzel des Texts, im Feld wie über mehrere Absätze (editor_bereich.js). Wahr, wenn eines galt. */
  function kuerzel(d, e) {
    var mod = e.ctrlKey || e.metaKey, k = e.key, klein = String(k).toLowerCase(), tun = null;
    if (e.altKey && k === "F10") tun = leisteBetretenMitTaste;
    else if (!mod) return false;
    else if (klein === "z") tun = function () { if (e.shiftKey) wiederholen(d); else rueckgaengig(d); };
    else if (klein === "y") tun = function () { wiederholen(d); };
    else if (/^[biu]$/.test(klein)) tun = function () { zeichenSetzen(d, { b: "fett", i: "kursiv", u: "unterstrichen" }[klein]); };
    else if (e.shiftKey && klein === "k") tun = function () { zeichenSetzen(d, "link"); };
    // Wie in Word (ab 1.0.0): Strg+L, E, J richten aus; Strg+Alt+1 bis 4 setzen Überschriften (ergibt die
    // Taste ein Zeichen wie „²“ mit AltGr, bleibt es beim Zeichen); Strg+Umschalt+N Standard, Strg+Umschalt+L
    // Aufzählung.
    else if (!e.altKey && !e.shiftKey && /^[lej]$/.test(klein)) tun = function () { ausrichtungSetzen(d, { l: "links", e: "zentriert", j: "blocksatz" }[klein]); };
    else if (e.altKey && /^Digit[1-4]$/.test(e.code) && (k.length !== 1 || /[1-4]/.test(k))) tun = function () { artSetzen(d, "h" + e.code.slice(5)); };
    else if (e.shiftKey && !e.altKey && klein === "n") tun = function () { artSetzen(d, "absatz"); };
    else if (e.shiftKey && !e.altKey && klein === "l") tun = function () { artSetzen(d, "liste"); };
    // Strg+Alt+F wie in Word: die Fußnote an der Schreibmarke.
    else if (e.altKey && klein === "f") tun = function () { zeichenSetzen(d, "fussnote"); };
    if (!tun) return false;
    e.preventDefault(); tun();
    return true;
  }

  // ------------------------------------------------------------ Blöcke zeichnen
  function ausrichtStil(b) { var a = (b.daten || {}).ausrichtung; return a === "zentriert" ? "text-align:center" : a === "blocksatz" ? "text-align:justify;hyphens:auto" : ""; }
  function bildFlaeche(hoehe, text) { return h("div", { class: "ta-bildflaeche", style: "height:" + hoehe + "px", "aria-hidden": "true" }, icon("image", "font-size:26px"), text); }
  /* Ein Bild im Blatt steht in seiner natürlichen Größe, höchstens so breit wie der Satz und BILD_HOEHE hoch, dieselbe
   * Regel wie im Word-Dokument (docx.rs › BILDRAHMEN). Bis es geladen ist, hält der Rahmen die Höhe frei; seine
   * Maße merkt sich bildMasse, danach zählt das Blatt seine Seiten neu. */
  var BILD_HOEHE = 345, bildMasse = Object.create(null);
  function bildVorschau(d, dt, hoehe) {
    if (!dt.medien) return null;
    var id = dt.medien, m = bildMasse[id];
    function masse(m) { return "--bild-hoehe:" + hoehe + "px" + (m ? ";--bild-breite:" + Math.min(m[0], hoehe * m[0] / m[1]).toFixed(2) + "px;--bild-form:" + m[0] + "/" + m[1] : ""); }
    return h("div", { class: "ta-blockbild-rahmen", style: masse(m), "data-laedt": m ? null : "1" },
      h("img", { class: "ta-blockbild", src: "/api/medien/" + encodeURIComponent(id) + "/vorschau", alt: dt.alt || "",
        onLoad: function (e) {
          var b = e.target.naturalWidth, hoch = e.target.naturalHeight, rahmen = e.target.parentNode;
          if (!b || !hoch || bildMasse[id]) return;
          bildMasse[id] = [b, hoch];
          // Sofort, nicht erst beim nächsten Zeichnen: Der Druck wartet nur auf das Bild.
          if (rahmen) { rahmen.style.cssText = masse(bildMasse[id]); rahmen.removeAttribute("data-laedt"); }
          P.planen();
        },
        onError: function (e) { e.target.replaceWith(icon("image", "font-size:26px")); } }));
  }
  /* Das Bild eines Blocks; ohne Bild ein ruhiger Platzhalter der Höhe `hoehe` mit „Bild auswählen“ in der
   * Mitte. „Bild wechseln“ und „Bild entfernen“ stehen in der Leiste des gewählten Blocks (blockLeiste),
   * nicht im Textfluss. */
  function blockBild(d, b, statisch, hoehe) {
    var dt = b.daten || {}, id = dt.medien, k = "text-bild-" + b.id;
    function waehlen() {
      P.bl.bildwahlOeffnen({ quelle: "bibliothek", einzeln: true, aktuell: id, zurueck: k, onFertig: function (l) {
        if (!l.length || index(d, b.id) < 0) return;
        sichern(d);
        b.daten = Object.assign({}, b.daten, { medien: l[0].id, alt: l[0].beschreibung || l[0].name || "" });
        geaendert(d); fokussieren(d, b.id, b.id + ":t", -1, true);
      } });
    }
    if (statisch) return h("div", { class: "ta-bildblock" }, bildVorschau(d, dt, BILD_HOEHE));
    if (!id) return h("div", { class: "ta-bildblock" }, h("div", { class: "ta-bild-leer", style: "height:" + hoehe + "px" },
      B.knopf({ icon: "image", text: t("textBedienung.bildWaehlen"), k: k, onClick: waehlen })));
    (d.bildWahl || (d.bildWahl = {}))[b.id] = waehlen;
    return h("div", { class: "ta-bildblock" }, bildVorschau(d, dt, BILD_HOEHE), P.bau.bildAlt(b, function () { sichern(d); }, function () { geaendert(d); P.planen(); }));
  }
  /** Die Knöpfe „Bild wechseln“ und „Bild entfernen“ für die Leiste des gewählten Blocks (blockLeiste). */
  function bildKnoepfe(d, b) {
    var k = "text-bild-" + b.id, waehlen = d.bildWahl && d.bildWahl[b.id];
    if (!waehlen || !(b.daten || {}).medien) return [];
    return [
      leisteKnopf({ icon: "image", text: t("textBedienung.bildWechseln"), k: k, onClick: waehlen }),
      leisteKnopf({ icon: "x", titel: t("textBedienung.bildEntfernen"), k: k + "-weg", onClick: function () {
        sichern(d); delete b.daten.medien; delete b.daten.alt; geaendert(d); P.planen(); B.fokus(k);
      } })];
  }
  /* Ein Block bekommt den Fokus. Neu gezeichnet wird nur, wenn sich dadurch etwas zeigt: Die Werkzeugleiste
   * nennt die Art und die Ausrichtung des Absatzes, manche Blöcke haben eine eigene Leiste. Von einem
   * gewöhnlichen Absatz zum nächsten ändert sich nichts, und die Pfeiltasten laufen ohne Aufenthalt. */
  function fokusVon(d, b) {
    return function () {
      if (d.fokusBlock === b.id) return;
      var vorher = d.bloecke[index(d, d.fokusBlock)];
      d.fokusBlock = b.id;
      if (!handy() && d.gezeichnet === (vorher && vorher.id) && schlicht(d, vorher) && schlicht(d, b) && leistenArt(vorher) === leistenArt(b)) { d.gezeichnet = b.id; spaeterZeichnen(); }
      else P.planen();
    };
  }
  function schlicht(d, b) { return !!b && (b.art === "absatz" || b.art === "ueberschrift" || b.art === "liste") && !abschnittAn(d, b); }
  function leistenArt(b) { var dt = b.daten || {}; return [b.art, dt.ebene, !!dt.nummeriert, dt.ausrichtung || ""].join("|"); }

  function textFeld(d, b, statisch, klasse, platzhalter, extra) {
    return feld(d, b.id + ":t", Object.assign({
      klasse: klasse, stil: ausrichtStil(b), platzhalter: platzhalter, text: b.text, lang: textSprache(d),
      onText: function (v) {
        // „/“ in einer leeren Zeile öffnet die kurze Liste zum Einfügen; was folgt, filtert sie.
        var leer = !b.text; b.text = v;
        if (schnell && schnell.id === b.id) schnell.i = 0;
        else if (leer && v === "/" && b.art === "absatz") schnell = { d: d, id: b.id, i: 0 };
        nachEingabe(d, b.id);
        if (schnell) P.planen(); // Die Liste folgt jeder Taste sofort.
      },
      vorher: schnappschuss(d, b.id + ":t"),
      onFokus: fokusVon(d, b),
      onKey: tasten(d, b, {
        enter: function (s, txt) { teilen(d, b, s, txt, function (v) { b.text = v; }); },
        zurueck: function () { return verbinden(d, b); },
        entf: function () { return verbindenNaechster(d, b); }
      })
    }, extra || {}), statisch);
  }

  function blockInhalt(d, b, statisch, nr) {
    var a = b.art, dt = b.daten || {};
    if (a === "ueberschrift") return textFeld(d, b, statisch, "ta-h" + hEbene(b), "H" + hEbene(b) + " " + t("text.ueberschrift"));
    if (a === "absatz") return textFeld(d, b, statisch, "ta-p", t("text.pAbsatz"));
    if (a === "liste") return h("div", { class: "ta-liste" }, h("span", { class: "ta-punkt", "aria-hidden": "true" }, dt.nummeriert ? nr + "." : "•"), textFeld(d, b, statisch, "ta-p", t("text.pListe")));
    if (a === "zitat") return h("div", { class: "ta-zitatblock" }, textFeld(d, b, statisch, "ta-zitat", t("text.zitat")),
      feld(d, b.id + ":q", {
        klasse: "ta-quelle", platzhalter: t("text.pQuelle"), name: t("text.pQuelle"), text: dt.von || "", lang: textSprache(d), einzeilig: true,
        onText: function (v) { b.daten = Object.assign({}, b.daten, { von: v.replace(/\n/g, " ") }); if (!b.daten.von) delete b.daten.von; nachEingabe(d, b.id); },
        vorher: schnappschuss(d, b.id + ":q"), onFokus: fokusVon(d, b),
        onKey: tasten(d, b, { enter: function () { nachBlock(d, b); }, oben: function () { fokussieren(d, b.id, b.id + ":t", -1); } })
      }, statisch));
    if (a === "galerie" && dt.anordnung !== "folge") return P.bl.galerie({ block: b, quelle: "bibliothek", aus: false, statisch: statisch, ohneLeiste: true, aendern: function () { d.fokusBlock = b.id; geaendert(d); } });
    if (a === "einbettung") return P.bl.einbettung({ block: b, aus: false, statisch: statisch, aendern: function () { d.fokusBlock = b.id; geaendert(d); } });
    if (a === "infokasten") return h("div", { class: "ta-kasten" }, textFeld(d, b, statisch, "ta-kasten-text", t("text.infokasten")));
    if (a === "abbildung") return h("div", { class: "ta-bildblock", "data-mitte": dt.ausrichtung === "zentriert" ? "1" : null }, blockBild(d, b, statisch, 230), textFeld(d, b, statisch, "ta-unterschrift", t("text.pUnterschrift")));
    if (a === "bild_text") {
      // Die Seite des Bildes (ab Etappe 3): links ohne Angabe, rechts mit `bildseite: "rechts"`.
      var bild = blockBild(d, b, statisch, 170), tx = textFeld(d, b, statisch, "ta-p", t("text.pNebenBild")), rechts = dt.bildseite === "rechts";
      return h("div", { class: "ta-zweier", style: "grid-template-columns:" + (rechts ? "minmax(0,1.1fr) minmax(0,0.9fr)" : "minmax(0,0.9fr) minmax(0,1.1fr)") }, rechts ? [tx, bild] : [bild, tx]);
    }
    if (a === "spalten") {
      // Zwei oder (ab Etappe 3) drei Spalten; die mittlere steht in `mitte` (Feld „m“), die rechte in `rechts`.
      var drei = dt.spalten === 3;
      var spalte = function (k, name, platz) {
        var setzen = function (v) { var o = {}; o[name] = v; b.daten = Object.assign({}, b.daten, o); };
        return feld(d, b.id + ":" + k, {
          klasse: "ta-p", stil: ausrichtStil(b), platzhalter: platz, text: dt[name] || "", lang: textSprache(d),
          onText: function (v) { setzen(v); nachEingabe(d, b.id); },
          vorher: schnappschuss(d, b.id + ":" + k), onFokus: fokusVon(d, b),
          onKey: tasten(d, b, { enter: function (s, txt) { teilen(d, b, s, txt, setzen); } })
        }, statisch);
      };
      return h("div", { class: "ta-zweier", style: "grid-template-columns:repeat(" + (drei ? 3 : 2) + ",minmax(0,1fr));gap:24px" },
        textFeld(d, b, statisch, "ta-p", t("text.pLinks"), { onKey: tasten(d, b, { enter: function (s, txt) { teilen(d, b, s, txt, function (v) { b.text = v; }); }, zurueck: function () { return verbinden(d, b); } }) }),
        drei ? spalte("m", "mitte", t("text.pMitte")) : null, spalte("r", "rechts", t("text.pRechts")));
    }
    if ((a === "galerie" && dt.anordnung === "folge") || ["karten","kennzahlen","fragen","zeitleiste","aufmacher","aufruf","abschnitt","textliste","kontaktformular","stimmen","personen","angebote"].indexOf(a)>=0) return P.bau.inhalt({d:d,b:b,text:function(ph){return textFeld(d,b,statisch,"ta-p",ph);},bild:function(){return blockBild(d,b,statisch,170);},ro:statisch,zaehler:0,sprache:textSprache(d),sichern:function(){sichern(d);d.inlineAuswahl=null;},feld:function(pfad,txt,setzen,name,einzeilig){return feld(d,b.id+":"+pfad,{klasse:"ta-bau-wert",text:txt,name:name,platzhalter:name,lang:textSprache(d),einzeilig:einzeilig,onFokus:fokusVon(d,b),vorher:schnappschuss(d,b.id+":"+pfad),onText:function(v){setzen(v);nachEingabe(d,b.id);},onKey:tasten(d,b,{enter:function(s,txt){if(!txt||einzeilig)nachBlock(d,b);else document.execCommand("insertText",false,"\n");}})},statisch);},geaendert:function(){nachEingabe(d,b.id);}});
    if (a === "trennlinie") return h("hr",{class:"ta-trennlinie"});
    if (a === "schritte" || a === "checkliste") {
      var zeilen = String(b.text).split("\n");
      return h("ol", { class: "ta-schritte" }, zeilen.map(function (z, i) {
        return h("li", null, a === "checkliste" ? h("button",{type:"button",class:"ta-check",role:"checkbox","aria-checked":String(!!(dt.erledigt||[])[i]),"aria-label":z||t("bau.checkliste"),"data-check":String(i),disabled:statisch || null,onClick:function(){sichern(d);dt.erledigt=dt.erledigt||[];dt.erledigt[i]=!dt.erledigt[i];geaendert(d);P.planen();}},icon((dt.erledigt||[])[i]?"check-square":"square")) : h("span", { class: "ta-schritt-nr", "aria-hidden": "true" }, String(i + 1)),
          i < zeilen.length - 1 ? h("span", { class: "ta-schritt-linie", "aria-hidden": "true" }) : null,
          feld(d, b.id + ":s" + i, {
            klasse: "ta-p", stil: "padding-top:1px", platzhalter: t("text.pSchritt"), text: z, lang: textSprache(d), einzeilig: true,
            onText: function (v) { var l = String(b.text).split("\n"); l[i] = v.replace(/\n/g, " "); b.text = l.join("\n");
              var haken = document.querySelector("[data-blatt] " + P.auswahl("data-bid", b.id) + " " + P.auswahl("data-check", String(i))); if (haken) haken.setAttribute("aria-label", l[i] || t("bau.checkliste"));
              nachEingabe(d, b.id); },
            vorher: schnappschuss(d, b.id + ":s" + i), onFokus: fokusVon(d, b),
            onKey: tasten(d, b, {
              oben: function () { if (i > 0) fokussieren(d, b.id, b.id + ":s" + (i - 1), -1); else return springen(d, b, -1); },
              unten: function () { if (i < zeilen.length - 1) fokussieren(d, b.id, b.id + ":s" + (i + 1), 0); else return springen(d, b, 1); },
              enter: function (s, txt) {
                var l = String(b.text).split("\n");
                if (!txt && !P.inline.hatNotiz(b,"s"+i)) {
                  sichern(d); P.inline.listeEntfernen(b,"s",i); if(dt.erledigt)dt.erledigt.splice(i,1); l.splice(i, 1);
                  while (l.length && !l[l.length - 1]) l.pop();
                  P.inline.begrenzen(b,"s",l.length);if(dt.erledigt)dt.erledigt.length=l.length;
                  if (!l.length) { b.art = "absatz"; b.text = ""; b.daten = {}; geaendert(d); fokussieren(d, b.id, b.id + ":t", 0, true); }
                  else { b.text = l.join("\n"); nachBlock(d, b, true); geaendert(d); }
                  return;
                }
                sichern(d); P.inline.schrittTeilen(b,i,s.a,s.e);if(dt.erledigt)dt.erledigt.splice(i+1,0,false); var l = String(b.text).split("\n"); l.splice(i, 1, txt.slice(0, s.a), txt.slice(s.e)); b.text = l.join("\n"); geaendert(d); fokussieren(d, b.id, b.id + ":s" + (i + 1), 0, true); },
              zurueck: function () {
                var l = String(b.text).split("\n");
                if (i === 0) { if (l.every(function (x) { return !x; })) { entfernen(d, b.id); return true; } return false; }
                sichern(d); var pos = l[i - 1].length; l[i - 1] += l[i]; l.splice(i, 1); b.text = l.join("\n"); geaendert(d); fokussieren(d, b.id, b.id + ":s" + (i - 1), pos, true); return true;
              }
            })
          }, statisch));
      }));
    }
    if (a === "tabelle") {
      var z = zellen(b), sp = z[0].length;
      var setzeZellen = function (neu) { b.text = neu.map(function (r) { return r.join("\t"); }).join("\n"); };
      // Jede Zeile ist ein eigener Block mit gleich breiten Spalten: So bricht die Tabelle im Drucklayout zwischen den Zeilen um.
      return h("div", { class: "ta-tabelle", style: "--ta-sp:" + sp, role: "table" }, z.map(function (r, ri) {
          return h("div", { class: "ta-tzeile", role: "row" }, r.map(function (c, ci) {
            return h("div", { class: "ta-zelle", role: ri === 0 ? "columnheader" : "cell", "data-kopf": ri === 0 ? "1" : null, "data-letzt": ri === z.length - 1 ? "1" : null },
              feld(d, b.id + ":c" + ri + "_" + ci, {
                klasse: "ta-zelltext", platzhalter: ri === 0 ? t("text.pSpalte") : "", text: c, einzeilig: true, lang: textSprache(d),
                onText: function (v) { var neu = zellen(b); neu[ri][ci] = v.replace(/[\t\r\n]+/g, " "); setzeZellen(neu); nachEingabe(d, b.id); },
                vorher: schnappschuss(d, b.id + ":c" + ri + "_" + ci), onFokus: fokusVon(d, b),
                onKey: tasten(d, b, {
                  enter: function () { if (ri < z.length - 1) fokussieren(d, b.id, b.id + ":c" + (ri + 1) + "_" + ci, -1); else nachBlock(d, b); },
                  oben: function () { if (ri > 0) fokussieren(d, b.id, b.id + ":c" + (ri - 1) + "_" + ci, -1); else return springen(d, b, -1); },
                  unten: function () { if (ri < z.length - 1) fokussieren(d, b.id, b.id + ":c" + (ri + 1) + "_" + ci, 0); else return springen(d, b, 1); },
                  tab: function (rueck) {
                    var n = ri * sp + ci + (rueck ? -1 : 1);
                    if (n < 0) return false;
                    if (n >= z.length * sp) {
                      sichern(d); var neu = zellen(b); neu.push(neu[0].map(function () { return ""; })); setzeZellen(neu); geaendert(d);
                      fokussieren(d, b.id, b.id + ":c" + (neu.length - 1) + "_0", 0, true); return;
                    }
                    fokussieren(d, b.id, b.id + ":c" + Math.floor(n / sp) + "_" + (n % sp), -1);
                  }
                })
              }, statisch));
          }));
        }));
    }
    // Im Drucklayout nimmt der Seitenumbruch keinen Platz: Seine Marke liegt außerhalb des Flusses (schwebendesSetzen) und fehlt im Druck.
    if (a === "umbruch") return h("div", { class: "ta-umbruch", "data-bedien": "1", "data-schweb": statisch ? null : "marke" }, h("span"), t("text.umbruch"), h("span"));
    return textFeld(d, b, statisch, "ta-p", "");
  }

  /* Der Griff eines Blocks (ab 1.0.0): ein Knopf am linken Rand statt Papierkorb und „¶“ an jeder Zeile.
   * Er erscheint mit dem Zeiger über dem Block oder dem Fokus darin und öffnet ein kleines Menü. Löschen
   * fragt nicht nach: Die Meldung bietet „Rückgängig“. Der Griff liegt außerhalb des Textflusses
   * (seiten-schreiben.css › .ta-griffe), im Druckbogen fehlt er (data-bedien). */
  function griffMenue(d, b, gi) {
    var id = "text-block-menue:" + d.id + ":" + b.id, k = "text-griff-" + b.id, offen = B.istOffen(id), unten = handy();
    return B.menue({ id: id, name: t("textBedienung.griff"), links: true, oben: unten,
      knopf: h("button", { class: unten ? "ta-bk" : "ta-griff", type: "button", "data-k": k, title: t("textBedienung.griff"), "aria-label": t("textBedienung.griff"), "aria-haspopup": "menu", "aria-expanded": String(offen),
        onMousedown: unten ? function (e) { e.preventDefault(); } : null,
        onKeydown: unten ? null : function (e) { if (e.key === "Tab" && !e.shiftKey && !offen) leisteBetreten(e, b.id); },
        onClick: function (e) { B.umschalten(id)(e); if (!offen) B.fokus(k + "-absatz"); } }, icon("dots-six")),
      eintraege: [
        { icon: "paragraph", text: t("textBedienung.absatzDarunter"), k: k + "-absatz", onClick: function () { nachBlock(d, b); } },
        gi > 0 ? { icon: "arrow-up", text: t("textBedienung.nachOben"), k: k + "-hoch", onClick: function () { blockVerschieben(d, b, -1); B.fokus(k); } } : null,
        gi < d.bloecke.length - 1 ? { icon: "arrow-down", text: t("textBedienung.nachUnten"), k: k + "-runter", onClick: function () { blockVerschieben(d, b, 1); B.fokus(k); } } : null,
        { icon: "copy", text: t("textBedienung.duplizieren"), k: k + "-doppelt", onClick: function () { blockDuplizieren(d, b); } },
        "-",
        { icon: "trash", text: t("textBedienung.loeschen"), gefahr: true, k: k + "-loeschen", onClick: function () { entfernen(d, b.id); B.toast(t("textBedienung.geloescht"), function () { rueckgaengig(d); }); } }
      ] });
  }
  function blockGriff(d, b, gi) {
    // Auf dem Handy gehört die Breite dem Text: Dort steht der Griff des gewählten Blocks in der Werkzeugleiste.
    if (handy()) return null;
    return h("div", { class: "ta-griffe", "data-bedien": "1", "data-schweb": "griff" }, griffMenue(d, b, gi),
      // „+“ am leeren Absatz (ab Etappe 2d; sichtbar macht ihn das CSS, solange der Absatz leer ist und den Fokus hat).
      b.art === "absatz" ? h("button", { class: "ta-plus", type: "button", "data-k": "text-plus-" + b.id, title: t("wl.einfuegenTip"), "aria-label": t("wl.einfuegenTip"),
        "aria-haspopup": "dialog", onMousedown: function (e) { e.preventDefault(); }, onClick: function () { d.fokusBlock = b.id; galerieOeffnen(d, b.id); } }, icon("plus")) : null);
  }
  /** Abstände einer Zeile im Weblayout (px, als Stil der Zeile); im Drucklayout setzt sie der Satz in Punkt (CSS, nach data-art). */
  function zeilenPolster(b, abschnitt) {
    if (abschnitt) return "0"; // Die Luft zwischen Abschnitten setzt der Stil (--abschnitt-luft).
    if (b.art === "ueberschrift" && (b.daten || {}).ebene === 3) return "12px 0 4px";
    return PAD[b.art] || "3px 0";
  }
  function zeile(d, b, gi, statisch, nr) {
    var satz = !statisch && !fliessend(d);
    // Ab 0.21.0: die Stelle, zu der ein Treffer der Suche geführt hat (bis zum nächsten Weg).
    var stelle = !statisch && d.stelle === b.id;
    // Baukasten: Ein Abschnitt einer Seite zeigt Hintergrund und Ausrichtung im Blatt an; gewählt steht seine Leiste über ihm (blockLeiste).
    var abschnitt = !statisch && abschnittAn(d, b);
    return h("div", {
      class: "ta-zeile", "data-bid": statisch ? null : b.id, "data-art": b.art, "data-ebene": b.art === "ueberschrift" ? String(hEbene(b)) : null, "data-stelle": stelle ? "1" : null,
      "data-abschnitt": abschnitt ? "1" : null, "data-gewaehlt": abschnitt && d.fokusBlock === b.id ? "1" : null,
      "data-hg": abschnitt ? P.abschnitte.wert(b, "hintergrund") : null, "data-ausrichtung": abschnitt ? P.abschnitte.wert(b, "ausrichtung") : null,
      "data-breite": abschnitt ? P.abschnitte.wert(b, "breite") : null, "data-abstand": abschnitt ? P.abschnitte.wert(b, "abstand") : null,
      style: satz ? null : "padding:" + zeilenPolster(b, abschnitt),
      /* Wer in den Block geht, wählt ihn (die Leiste des gewählten Blocks, die Karte „Gestaltung“).
       * Gezeichnet zählt: Ein Feld kann d.fokusBlock schon gesetzt haben (focus kommt vor focusin), ohne
       * dass neu gezeichnet wurde. Bei Knöpfen nur still, solange der Fokus von einem Klick kommt: Ein
       * Neuaufbau ließe den Klick an einem neuen Knoten verpuffen; der Klick selbst zeichnet danach. */
      onFocusin: statisch ? null : function (e) {
        if (d.gezeichnet === b.id) return;
        d.fokusBlock = b.id;
        var el = e.target, eingabe = /^(INPUT|TEXTAREA)$/.test(el.tagName) && el.type !== "checkbox";
        if (eingabe || (el.matches && el.matches(":focus-visible"))) P.planen();
      },
      onClick: statisch ? null : function () { if (d.gezeichnet !== b.id) { d.fokusBlock = b.id; P.planen(); } }
    },
      statisch ? null : blockGriff(d, b, gi),
      h("div", { class: "ta-zinhalt" }, blockInhalt(d, b, statisch, nr), P.inline.notizen(b)));
  }

  /* Die Zeilen des Blatts bleiben zwischen zwei Aufbauten dieselben Knoten, solange sich an ihnen nichts
   * ändert. Ohne das setzte die Engine bei jedem Menü, jedem Absatzwechsel und jedem Enter den ganzen Text
   * neu, und ab etwa hundert Absätzen kämen Tasten spürbar verspätet an. Je Zeile steht im Speicher:
   *   form   alles, wovon ihr Gerüst abhängt (Art, Angaben, Nummer, offenes Menü, Fußnoten); ändert es sich,
   *          entsteht die Zeile neu
   *   stand  der ganze Block; ändert sich nur der Text, frischen die Felder sich an Ort und Stelle auf
   *   felder die Schlüssel ihrer Felder (P.bleibend), die mit ihr stehen bleiben
   * Bausteine mit eigenem Innenleben (Galerie, Karten, Aufmacher …) entstehen weiter bei jedem Zeichnen neu. */
  var FEST = { absatz: 1, ueberschrift: 1, zitat: 1, liste: 1, infokasten: 1, abbildung: 1, bild_text: 1, spalten: 1, schritte: 1, checkliste: 1, tabelle: 1, umbruch: 1, trennlinie: 1 };
  /** Was für alle Zeilen gilt: Sprache und Anrede, Gerät, Layout, Ort des Texts. */
  function zeilenLage(d) { return [P.sprache(), P.zustand.anrede, handy(), fliessend(d), textSprache(d), P.websiteAn(), (d.kopf || {}).ort].join("|"); }
  function zeilenForm(d, b, gi, nr) {
    if (!FEST[b.art]) return null;
    var dt = b.daten || {}, rest = {}, form = [b.art, rest, d.stelle === b.id, P.inline.fussnoten(b)], abschnitt = abschnittAn(d, b);
    Object.keys(dt).forEach(function (k) {
      if (k !== "formate" && !(b.art === "zitat" && k === "von") && !(b.art === "spalten" && (k === "rechts" || k === "mitte"))) rest[k] = dt[k];
    });
    if (b.art === "liste") form.push(dt.nummeriert ? nr : 0);
    if (b.art === "tabelle") { var z = zellen(b); form.push(z.length, z[0].length); }
    if (b.art === "schritte" || b.art === "checkliste") form.push(String(b.text).split("\n").length);
    if (dt.medien) form.push(bildMasse[dt.medien] || 0, B.istOffen("bau-alt:bau-alt-" + b.id));
    if (abschnitt) form.push(["hintergrund", "ausrichtung", "breite", "abstand"].map(function (k) { return P.abschnitte.wert(b, k); }));
    if (B.istOffen("text-block-menue:" + d.id + ":" + b.id)) form.push("menue", gi, d.bloecke.length);
    return JSON.stringify(form);
  }
  function zeileHolen(d, b, gi, nr, lage) {
    var da = d.zeilen || (d.zeilen = new Map()), x = da.get(b.id), form = zeilenForm(d, b, gi, nr), stand = form && JSON.stringify(b);
    // Die Felder müssen noch stehen: Nach dem Besuch einer anderen Seite gibt es sie nicht mehr.
    if (form && x && x.b === b && x.form === form && x.lage === lage && x.felder.every(function (k) { return (reg[k] = P.bleibend(feldSchluessel(d, k), null)); })) {
      if (x.stand !== stand) {
        auffrischen = true;
        try { blockInhalt(d, b, false, nr); } finally { auffrischen = false; }
        x.stand = stand;
      }
      if (x.abschnitt) { if (d.fokusBlock === b.id) x.el.setAttribute("data-gewaehlt", "1"); else x.el.removeAttribute("data-gewaehlt"); }
      return x.el;
    }
    var aussen = zeilenFelder;
    zeilenFelder = [];
    var neu = { b: b, form: form, stand: stand, lage: lage, abschnitt: abschnittAn(d, b), el: zeile(d, b, gi, false, nr), felder: zeilenFelder };
    zeilenFelder = aussen;
    if (form) da.set(b.id, neu); else da.delete(b.id);
    return neu.el;
  }
  /** Alle Zeilen des Blatts; was es im Text nicht mehr gibt, verlässt den Speicher. */
  function zeilenHolen(d, nr) {
    var lage = zeilenLage(d), gibt = new Set();
    var l = d.bloecke.map(function (b, i) { gibt.add(b.id); return zeileHolen(d, b, i, nr[i], lage); });
    if (d.zeilen) d.zeilen.forEach(function (x, id) { if (!gibt.has(id)) d.zeilen.delete(id); });
    d.gezeichnet = d.fokusBlock;
    return l;
  }

  /** Die Zeilen im Blatt sofort an den Text angleichen (nach dem Löschen und Einfügen über mehrere Absätze):
   *  Die nächste Taste soll schon im richtigen Feld landen. Liefert das Feld zum Schlüssel `key`. */
  function blattAngleichen(d, key) {
    var b = document.querySelector("[data-blatt]");
    if (!b || imEditor() !== d) return null;
    var l = zeilenHolen(d, nummern(d)), gibt = new Set(l), ende = b.querySelector(":scope > [data-flussende]");
    [].slice.call(b.children).forEach(function (x) { if (x.classList.contains("ta-zeile") && !gibt.has(x)) x.remove(); });
    var c = b.querySelector(":scope > .ta-zeile");
    l.forEach(function (x) { if (x !== c) b.insertBefore(x, c || ende); else { c = c.nextElementSibling; if (c && !c.classList.contains("ta-zeile")) c = null; } });
    return reg[key] || null;
  }

  /* Die Leiste des gewählten Blocks (ab 1.0.0): seine Einstellungen (Bild links oder rechts, Spalten,
   * Anordnung, Zeile und Spalte der Tabelle, Bild wechseln) und auf Seiten die Leiste des Abschnitts. Sie
   * liegt über der Fläche, nie im Textfluss, und wird nach dem Zeichnen über den Block gesetzt
   * (schwebendesSetzen). Knöpfe nehmen den Fokus nicht aus dem Text; mit der Tastatur führt Tab vom Griff
   * in die Leiste und von dort in den Block. */
  function leisteKnopf(o) {
    return h("button", { class: "ta-bl-knopf", type: "button", "data-k": o.k || null, title: o.titel || null, "aria-label": o.text ? null : o.titel,
      onClick: function (e) { P.stopp(e); o.onClick(e); } }, o.icon ? icon(o.icon) : null, o.text ? h("span", null, o.text) : null);
  }
  function leisteUmschalter(teile) { return h("div", { class: "bl-leiste", onClick: P.stopp }, teile); }
  function blockLeiste(d) {
    var i = index(d, d.fokusBlock), b = d.bloecke[i];
    if (!b) return null;
    var a = b.art, dt = b.daten || {}, teile = [];
    function setzeZellen(neu) { b.text = neu.map(function (r) { return r.join("\t"); }).join("\n"); }
    if (a === "bild_text") teile.push(leisteUmschalter(P.bl.umschalter({ name: t("bl.bild"), k: "bl-bild", wert: dt.bildseite === "rechts" ? "rechts" : "links", werte: [["links", t("bl.links")], ["rechts", t("bl.rechts")]],
      // Die Seite des Bildes (ab Etappe 3): links ohne Angabe, rechts mit `bildseite: "rechts"`.
      setzen: function (x) { sichern(d); b.daten = Object.assign({}, b.daten); if (x === "rechts") b.daten.bildseite = "rechts"; else delete b.daten.bildseite; geaendert(d); P.planen(); } })));
    if (a === "spalten") teile.push(leisteUmschalter(P.bl.umschalter({ name: t("bl.spalten"), k: "bl-spaltenzahl", wert: dt.spalten === 3 ? 3 : 2, werte: [[2, "2"], [3, "3"]],
      // Zwei oder (ab Etappe 3) drei Spalten; die mittlere steht in `mitte` (Feld „m“), die rechte in `rechts`.
      setzen: function (n) { sichern(d); b.daten = Object.assign({}, b.daten); if (n === 3) b.daten.spalten = 3; else delete b.daten.spalten; geaendert(d); P.planen(); } })));
    if (a === "tabelle") {
      teile.push(leisteKnopf({ icon: "rows-plus-bottom", text: t("text.zeile"), k: "text-tabelle-zeile-" + b.id, onClick: function () { sichern(d); var neu = zellen(b); neu.push(neu[0].map(function () { return ""; })); setzeZellen(neu); geaendert(d); P.planen(); } }));
      if (zellen(b)[0].length < 5) teile.push(leisteKnopf({ icon: "columns-plus-right", text: t("text.spalte"), k: "text-tabelle-spalte-" + b.id, onClick: function () { sichern(d); setzeZellen(zellen(b).map(function (r) { return r.concat([""]); })); geaendert(d); P.planen(); } }));
    }
    if (a === "galerie" && dt.anordnung !== "folge") teile.push(leisteUmschalter(P.bl.galerieLeiste({ block: b, quelle: "bibliothek", ohneLeiste: true, aendern: function () { d.fokusBlock = b.id; geaendert(d); } })));
    else { var bau = P.bau.leiste({ b: b, sichern: function () { sichern(d); d.inlineAuswahl = null; }, geaendert: function () { nachEingabe(d, b.id); P.planen(); } }); if (bau) teile.push(leisteUmschalter(bau)); }
    teile = teile.concat(bildKnoepfe(d, b));
    var ab = abschnittAn(d, b) ? P.abschnitte.leiste({ b: b, erster: i === 0, letzter: i === d.bloecke.length - 1,
      setzen: function (k, w) { gestaltungSetzen(d, b, k, w); },
      zuruecksetzen: function () { sichern(d); b.daten = Object.assign({}, b.daten); delete b.daten.gestaltung; d.fokusBlock = b.id; geaendert(d); P.planen(); },
      hoch: function () { blockVerschieben(d, b, -1); }, runter: function () { blockVerschieben(d, b, 1); }, duplizieren: function () { blockDuplizieren(d, b); } }) : null;
    if (!ab && !teile.length) return null;
    return h("div", { class: "ta-blockleiste", "data-blockleiste": "1", "data-fuer": b.id, "data-abschnitt": ab && !teile.length ? "1" : null,
      role: ab ? "group" : "toolbar", "aria-label": t("textBedienung.blockLeiste", { x: P.bau.name(a) }),
      onMousedown: function (e) { if (e.target.closest("button")) e.preventDefault(); },
      onKeydown: function (e) { leisteTaste(e, d, b); } }, ab, teile);
  }
  function fokussierbare(el) { return el ? [].filter.call(el.querySelectorAll('button, input, select, textarea, [contenteditable], [tabindex]:not([tabindex="-1"])'), function (x) { return !x.disabled && x.getClientRects().length; }) : []; }
  /** Tab am Griff führt in die Leiste seines Blocks, falls sie da ist (sie steht im Dokument hinter dem Blatt). */
  function leisteBetreten(e, blockId) {
    var f = fokussierbare(document.querySelector("[data-blockleiste]" + P.auswahl("data-fuer", blockId)));
    if (f.length) { e.preventDefault(); f[0].focus(); }
  }
  /** In der Leiste: Tab am Ende führt in den Block, Umschalt+Tab am Anfang zum Griff, Esc in den Block. */
  function leisteTaste(e, d, b) {
    if (e.key !== "Tab" && e.key !== "Escape") return;
    var f = fokussierbare(e.currentTarget), z = document.querySelector("[data-blatt] " + P.auswahl("data-bid", b.id));
    if (!z) return;
    var innen = fokussierbare(z.querySelector(".ta-zinhalt")), griff = z.querySelector(".ta-griff");
    if (e.key === "Escape" || (e.key === "Tab" && !e.shiftKey && e.target === f[f.length - 1])) { if (innen[0]) { e.preventDefault(); innen[0].focus(); } }
    else if (e.key === "Tab" && e.shiftKey && e.target === f[0] && griff) { e.preventDefault(); griff.focus(); }
  }

  function nummern(d) {
    var nr = [], n = 0;
    d.bloecke.forEach(function (b) { if (b.art === "liste" && (b.daten || {}).nummeriert) n++; else n = 0; nr.push(n); });
    return nr;
  }

  // ------------------------------------------------------------ Seiten und Zoom
  /* Das Drucklayout ist ein einziger Mehrspaltenfluss (editor › [data-fluss]): Jede Spalte ist eine Seite,
   * die Engine bricht zeilengenau um. Die Seiten stehen wie in Word untereinander (stapelArt), hinter jeder liegt
   * ihr weißes Blatt (blaetterSetzen), und die Fläche rollt durch das ganze Dokument. Die Seite einer Stelle
   * ergibt sich aus ihrer Lage (getClientRects liefert je Seite ein Rechteck), die Zahl der Seiten aus der Marke
   * am Ende des Flusses. */
  function flussMass(d) {
    var f = document.querySelector("[data-fluss]");
    if (!f) return null;
    var r = f.getBoundingClientRect();
    return { f: f, g: geo(d), sc: d.zoom || d.fit, x: r.left, y: r.top };
  }
  /** Die Seite (ab 0), auf der ein Rechteck am Bildschirm beginnt. Die 20 px: Hohe Buchstaben ragen etwas über ihre Zeile hinaus. */
  function seiteVon(m, r) { return Math.max(0, Math.floor(((m.g.quer ? r.left - m.x : r.top - m.y) / m.sc + 20) / m.g.weite)); }
  /** Wo ein Baustein ohne gewählten Block landet: nach dem letzten Block, der auf der gezeigten Seite beginnt. */
  function seitenEnde(d) {
    if (fliessend(d) || !d.lage) return d.bloecke.length;
    for (var i = d.bloecke.length - 1; i >= 0; i--) { var s = d.lage[d.bloecke[i].id]; if (s && s[0] <= d.seite) return i + 1; }
    return d.bloecke.length;
  }
  /** Ein weißes Blatt hinter dem Text, mit seiner Seitenzahl. */
  function blattBauen(d, g, n) {
    return h("div", { class: "ta-seitenblatt", "data-seitenblatt": String(n + 1), style: (g.quer ? "left:" : "top:") + n * g.weite + "px;width:" + g.bMm + "mm;height:" + g.hMm + "mm" },
      seiteEin(d).seitenzahlen ? h("span", { class: "ta-seitenzahl", "data-seitenzahl": "1", style: zahlStil(g) }, String(n + 1)) : null);
  }
  /** Breite und Höhe aller Blätter zusammen, mit den Lücken dazwischen (px ohne Maßstab). */
  function stapelMass(d, g) { var w = (d.seiten - 1) * g.weite; return g.quer ? [w + g.b, g.h] : [g.b, w + g.h]; }
  /** So viele Blätter, wie der Text Seiten hat, ohne neu zu zeichnen; dazu „Seite n von m“. */
  function blaetterSetzen(d, g) {
    var l = document.querySelector("[data-blaetter]");
    if (!l) return;
    while (l.children.length > d.seiten) l.lastChild.remove();
    while (l.children.length < d.seiten) l.appendChild(blattBauen(d, g, l.children.length));
    massstabSetzen(d, d.zoom || d.fit, g);
    seiteZeigen(d, g);
  }
  /** Die gezeigte Seite ist die in der Mitte der Fläche, wie in Word. */
  function seiteZeigen(d, g) {
    var f = document.querySelector("[data-flaeche]"), papier = document.querySelector("[data-papier]");
    if (!f || !papier) return;
    var fr = f.getBoundingClientRect(), pr = papier.getBoundingClientRect(), sc = d.zoom || d.fit;
    var n = Math.floor((g.quer ? (fr.left + fr.right) / 2 - pr.left : (fr.top + fr.bottom) / 2 - pr.top) / (g.weite * sc));
    d.seite = Math.max(0, Math.min(n, d.seiten - 1));
    papier.setAttribute("data-seite", String(d.seite + 1)); papier.setAttribute("data-seiten", String(d.seiten));
    var stand = document.querySelector("[data-seitenstand]"), text = t("text.seiteVon", { n: d.seite + 1, m: d.seiten });
    if (stand && stand.textContent !== text) stand.textContent = text;
  }
  var standPlan = 0;
  document.addEventListener("scroll", function (e) {
    if (standPlan || !e.target.hasAttribute || !e.target.hasAttribute("data-flaeche")) return;
    standPlan = requestAnimationFrame(function () { standPlan = 0; var d = imEditor(); if (d && !fliessend(d)) seiteZeigen(d, geo(d)); });
  }, true);
  /** Die Fläche folgt der Schreibmarke: Steht sie außerhalb des Blicks, etwa auf der nächsten Seite, rollt sie dorthin. */
  function markeFolgen(d, wie) {
    var b = document.querySelector("[data-blatt]"), a = document.activeElement;
    if (!b || !a || a === b || !b.contains(a) || a.closest("[data-bedien]")) return;
    var sel = window.getSelection(), r = null, unten = null;
    if (sel && sel.rangeCount && sel.focusNode && a.contains(sel.focusNode)) {
      var rg = document.createRange(), kn = sel.focusNode, ab = sel.focusOffset;
      try { rg.setStart(kn, ab); rg.collapse(true); r = rg.getClientRects()[0] || null; } catch (e) { r = null; }
      /* An einem weichen Zeilenumbruch nennt die Engine für die Marke das Ende der oberen Zeile, auch wenn sie
       * am Anfang der unteren steht (etwa nach Pfeil ab). Das folgende Zeichen zeigt die untere Zeile; nach
       * „Ende“ steht die Marke wirklich oben. */
      if (r && wie !== "ende" && kn.nodeType === 3 && ab < kn.length) { try { rg.setEnd(kn, ab + 1); unten = rg.getClientRects()[0] || null; } catch (e) { unten = null; } }
    }
    r = unten || r || a.getClientRects()[0];
    if (r) P.bereich.inBlick({ x: r.left, o: r.top, u: r.bottom });
  }
  /** Ein Block, der ganz außerhalb des Blicks liegt (nach Rückgängig, Verschieben, Einfügen), rückt hinein. */
  function blockZeigen(id) {
    var f = document.querySelector("[data-flaeche]"), z = document.querySelector("[data-blatt] " + P.auswahl("data-bid", id)), l = z ? z.getClientRects() : [];
    if (!f || !l.length) return;
    var fr = f.getBoundingClientRect(), da = [].some.call(l, function (r) { return r.bottom > fr.top + 8 && r.top < fr.bottom - 8 && r.right > fr.left && r.left < fr.right; });
    if (!da) P.bereich.inBlick({ x: l[0].left, o: l[0].top, u: Math.min(l[0].bottom, l[0].top + fr.height / 2) });
  }
  /* Was außerhalb des Flusses liegt, an seinen Block setzen. Im Drucklayout sind Griff und Marke des
   * Seitenumbruchs am Fluss selbst verankert (nicht an ihrer Zeile): Ein Element, das an einem
   * umbrochenen Block hinge, würde selbst umbrochen oder zerschnitten. Dabei entsteht die Lage aller
   * Blöcke (d.lage: erste und letzte Seite) für Gliederung und Einfügen. Die Leiste des gewählten Blocks
   * liegt über der Fläche, auf Höhe seines Anfangs. */
  function schwebendesSetzen(d) {
    var fl = document.querySelector("[data-flaeche]");
    if (!fl) return;
    var m = fliessend(d) ? null : flussMass(d);
    if (m) {
      var lage = {}, setzen = [];
      [].forEach.call(m.f.children, function (z) {
        if (!z.hasAttribute("data-bid")) return;
        var l = z.getClientRects();
        if (!l.length) return;
        lage[z.getAttribute("data-bid")] = [seiteVon(m, l[0]), seiteVon(m, l[l.length - 1])];
        setzen.push([z, (l[0].left - m.x) / m.sc, (l[0].top - m.y) / m.sc]);
      });
      d.lage = lage;
      setzen.forEach(function (x) {
        x[0].querySelectorAll("[data-schweb]").forEach(function (el) {
          el.style.left = x[1] + "px"; el.style.top = x[2] + "px";
          if (el.getAttribute("data-schweb") === "marke") el.style.width = m.g.breite + "px";
        });
      });
    } else d.lage = null;
    var bar = fl.querySelector("[data-blockleiste]");
    if (!bar) return;
    var z = fl.querySelector("[data-blatt] " + P.auswahl("data-bid", bar.getAttribute("data-fuer"))), l = z ? z.getClientRects() : [], r = l[0] || null;
    if (!r) { bar.removeAttribute("data-gesetzt"); return; }
    leisteLegen(bar, r, fl);
    bar.setAttribute("data-gesetzt", "1");
  }
  /* Wo die Leiste des gewählten Blocks steht: Sie verdeckt nie die Zeile über ihm. Neben dem Blatt, auf
   * Höhe des Blocks, solange dort Platz ist; sonst an der Werkzeugleiste (am Computer darunter, auf dem
   * Handy darüber), mittig über der Fläche. Stünde sie dort auf dem Block selbst, nimmt sie das andere Ende. */
  function leisteLegen(bar, r, fl) {
    var fr = fl.getBoundingClientRect(), blatt = fl.querySelector("[data-blatt-rahmen]").getBoundingClientRect(), frei = fr.right - blatt.right - 24;
    var ab = bar.querySelector(".ta-abschnitt-leiste");
    bar.style.maxWidth = ""; bar.style.width = ""; bar.removeAttribute("data-lage");
    if (!handy() && (bar.offsetWidth <= frei || frei >= 200)) {
      bar.setAttribute("data-lage", "neben");
      if (ab) bar.style.width = Math.min(240, Math.floor(frei)) + "px"; else bar.style.maxWidth = Math.floor(frei) + "px";
      bar.style.left = blatt.right - fr.left - fl.clientLeft + fl.scrollLeft + 12 + "px";
      bar.style.top = Math.max(4, r.top - fr.top - fl.clientTop + fl.scrollTop) + "px";
      return;
    }
    bar.setAttribute("data-lage", "fest");
    var hoch = bar.offsetHeight, oben, unten;
    if (handy()) {
      var l = document.querySelector(".ta-leiste"), k = document.querySelector(".pb-krumen");
      unten = (l ? l.getBoundingClientRect().top : window.innerHeight) - hoch - 8; oben = (k ? k.getBoundingClientRect().bottom : 0) + 8;
    } else { oben = fr.top + 8; unten = fr.bottom - hoch - 12; }
    var erst = handy() ? unten : oben, dann = handy() ? oben : unten, frei2 = r.bottom < erst - 4 || r.top > erst + hoch + 4;
    bar.style.left = Math.max(8, (fr.left + fr.right - bar.offsetWidth) / 2) + "px";
    bar.style.top = (frei2 ? erst : dann) + "px";
  }
  /** Nach jedem Zeichnen: Maßstab, Zahl der Seiten, Schwebendes, und die Fläche folgt dem Block (d.folgen) oder der Schreibmarke. */
  function blattPflegen(d) {
    var fl = fliessend(d);
    if (!fl) einpassen(d);
    var m = fl ? null : flussMass(d), folgen = d.folgen;
    if (m) { seitenZaehlen(d, m); blaetterSetzen(d, m.g); }
    schwebendesSetzen(d);
    d.folgen = null;
    if (folgen) blockZeigen(folgen);
    if (d.markeFolgen) { d.markeFolgen = false; markeFolgen(d); }
    if (m) {
      // Die Gliederung nennt die Seite jeder Überschrift: Ändert sich eine, zeichnet sie einmal neu.
      var sig = d.bloecke.map(function (b) { return b.art === "ueberschrift" && d.lage[b.id] ? d.lage[b.id][0] : ""; }).join(",");
      if (sig !== d.lageSig) { d.lageSig = sig; P.planen(); }
    }
    // Die angesprungene Stelle rückt in die Mitte, auch wenn darüber noch Bilder laden.
    if (d.stelle && d.stelleBis > Date.now()) {
      var marke = document.querySelector("[data-blatt] " + P.auswahl("data-bid", d.stelle));
      if (marke) marke.scrollIntoView({ block: "center", inline: "nearest" });
    }
  }
  /* Ab 0.5.0 (Vorlage Text › Manuskript) füllt das Blatt die Breite der Fläche, auf dem Desktop wie auf
   * dem Tablet (bis 0.4.0 stand es am Desktop ganz in der Höhe, bei etwa 60 %); es rollt senkrecht.
   * Höchstens 150 %, damit die Schrift bei eingeklappter Seitenleiste nicht ausufert. */
  function breitEinpassen() { return modusJetzt() !== "handy"; }
  function einpassen(d) {
    var f = document.querySelector("[data-flaeche]"); if (!f) return;
    var r = f.getBoundingClientRect(); if (!r.width || !r.height) return;
    var cs = getComputedStyle(f), innen = f.clientWidth - (parseFloat(cs.paddingLeft) || 0) - (parseFloat(cs.paddingRight) || 0) - 2;
    var g = geo(d);
    var vertikal = r.height - (parseFloat(cs.paddingTop) || 0) - (parseFloat(cs.paddingBottom) || 0) - 2;
    var fit = d.fitArt === "ganz" ? Math.max(0.05, Math.min(1.5, innen / g.b, vertikal / g.h)) : breitEinpassen() ? Math.max(0.2, Math.min(1.5, innen / g.b)) : Math.max(0.2, Math.min(innen / g.b, (r.height - 4) / g.h));
    if (Math.abs(fit - d.fit) > 0.002) {
      d.fit = fit;
      if (!d.zoom) massstabSetzen(d, fit, g);
    }
  }
  /** Den Maßstab direkt setzen (ohne zusätzlichen Neuaufbau, kein Flackern): scale am Papier, nur am Bildschirm.
   *  Was in der Mitte des Blicks stand, bleibt dort, auch auf Seite 30. */
  function massstabSetzen(d, sc, g) {
    var z = document.querySelector("[data-zoomwert]"), f = document.querySelector("[data-flaeche]"), rahmen = document.querySelector("[data-blatt-rahmen][data-druck]"), papier = document.querySelector("[data-papier]"), mass = stapelMass(d, g);
    if (rahmen && papier) {
      var alt = d.massstab, fr = f.getBoundingClientRect(), rr = rahmen.getBoundingClientRect(), y = fr.top + fr.height / 2 - rr.top, x = fr.left + fr.width / 2 - rr.left;
      rahmen.style.width = mass[0] * sc + "px"; rahmen.style.height = mass[1] * sc + "px";
      papier.style.width = mass[0] + "px"; papier.style.height = mass[1] + "px"; papier.style.transform = "scale(" + sc + ")";
      if (alt && alt !== sc) {
        rr = rahmen.getBoundingClientRect();
        if (f.scrollTop > 0) f.scrollTop += y * sc / alt - (fr.top + fr.height / 2 - rr.top);
        if (g.quer && f.scrollLeft > 0) f.scrollLeft += x * sc / alt - (fr.left + fr.width / 2 - rr.left);
      }
      d.massstab = sc;
    }
    if (z) { z.textContent = Math.round(sc * 100) + " %"; z.setAttribute("aria-label", t(breitEinpassen() ? "textMobil.einpassen" : "text.einpassen", { p: Math.round(sc * 100) + " %" })); }
  }
  /** Plus und Minus rechnen immer vom angezeigten Zoom aus (aus 63 % wird 70 %). */
  function zoomen(d, schritt) {
    var akt = d.zoom || d.fit;
    d.zoom = Math.max(0.3, Math.min(2, Math.round((akt + schritt) * 10) / 10));
    P.planen();
  }
  /* Die Fläche folgt der Schreibmarke nach Tasten, die sie bewegen (nicht nach jedem Neuaufbau: Wer rollt und
   * liest, bleibt, wo er ist). Bild auf und Bild ab nehmen die Schreibmarke mit (editor_bereich.js); steht sie
   * nicht im Text, rollen sie die Fläche. Strg+P druckt (drucken, unten), Strg+S speichert, F12 speichert als Word-Dokument: überall im Editor,
   * auch wenn der Fokus in der Werkzeugleiste oder in einer Karte steht. Schriften, die erst jetzt geladen sind, ändern den Umbruch: neu zählen. */
  function imEditor() {
    var z = P.zustand, d = z.weg && z.weg.name === "text" ? aktuellerDok(z.weg) : null;
    return d && d.status !== "laedt" && !z.lesen ? d : null;
  }
  window.addEventListener("keydown", function (e) {
    var d = imEditor(), z = P.zustand, ziel = e.target, mod = e.ctrlKey || e.metaKey;
    if (!d || e.defaultPrevented || e.isComposing) return;
    var ganz = mod && !e.altKey && !e.shiftKey ? { p: drucken, s: vonHand }[e.key.toLowerCase()] : e.key === "F12" && !mod && !e.altKey && !e.shiftKey ? wordSpeichern : null;
    if (ganz) { e.preventDefault(); if (!document.querySelector(".pb-modal-schleier")) ganz(d); return; }
    // Rückgängig und Wiederholen gelten auch, wenn der Fokus auf einem Knopf steht, etwa gleich nach „Text gestalten“.
    if (mod && !e.altKey && /^[zy]$/i.test(e.key) && !z.offen && !z.palette && ziel && ziel.closest && !ziel.closest("input, textarea, select, [contenteditable]") && !document.querySelector(".pb-modal-schleier") && !webVorschauAn(d)) { kuerzel(d, e); return; }
    if (fliessend(d) || z.offen || z.palette || !ziel || !ziel.closest) return;
    if (!/^(Arrow(Up|Down|Left|Right)|Home|End|PageUp|PageDown)$/.test(e.key)) return;
    var ed = ziel.closest("[data-blatt] .ta-ed"), wie = e.key === "End" && !mod ? "ende" : null;
    if (/^Page/.test(e.key) && !mod && !e.altKey && !(ed && ed._key) && (ziel === document.body || ziel.closest("[data-blatt]")) && !P.bereich.aktiv(d) && !/^(INPUT|TEXTAREA|SELECT)$/.test(ziel.tagName)) {
      var f = document.querySelector("[data-flaeche]");
      if (f) { e.preventDefault(); f.scrollTop += (e.key === "PageDown" ? 1 : -1) * Math.max(80, f.clientHeight - 80); }
      return;
    }
    if (ed) requestAnimationFrame(function () { markeFolgen(d, wie); });
  }, true);
  /** Strg und das Mausrad vergrößern wie in Word. */
  document.addEventListener("wheel", function (e) {
    var d = e.ctrlKey && e.target.closest && e.target.closest("[data-flaeche]") ? imEditor() : null;
    if (!d || fliessend(d)) return;
    e.preventDefault();
    if (Math.abs(e.deltaY) >= 1 && Date.now() - (d.radZeit || 0) > 40) { d.radZeit = Date.now(); zoomen(d, e.deltaY < 0 ? 0.1 : -0.1); }
  }, { capture: true, passive: false });
  if (document.fonts && document.fonts.addEventListener) document.fonts.addEventListener("loadingdone", function () { if (imEditor()) P.planen(); });

  window.addEventListener("resize", function () { if (P.zustand.weg && P.zustand.weg.name === "text") P.planen(); });
  // Esc schließt zuerst Fenster, Menüs und die Liste hinter „/“, dann die Vorschau, erst danach das
  // Vollbild; in der Werkzeugleiste führt es zurück in den Text (leistenTaste).
  window.addEventListener("keydown", function (e) {
    if (e.key !== "Escape" || e.defaultPrevented) return;
    var z = P.zustand;
    if (!z.weg || z.weg.name !== "text" || z.offen || z.palette || schnell || document.querySelector(".pb-modal-schleier")) return;
    var d = aktuellerDok(z.weg);
    if (d && !z.lesen && webVorschauAn(d)) { e.preventDefault(); vorschauSetzen(d, false); return; }
    var raus = e.target.closest && e.target.closest('[data-k="text-vollbild"]');
    if (!z.fokus || (!raus && e.target.closest && e.target.closest(".ta-leiste"))) return;
    if (z.lesen) { lesemodus(false); return; }
    // Auf dem Knopf „Vollbild verlassen“ tut Esc, was er sagt.
    if (raus) { e.preventDefault(); P.stopp(e); vollbildSetzen(false); return; }
    P.setze({ fokus: false });
  }, true);

  // ------------------------------------------------------------ Sprung zu einer Stelle
  /* Sprung zu einem Block: Das Blatt folgt dem Block (d.folgen, auch über den Seitenumbruch) und
   * die Zeile ist markiert, bis man den Weg verlässt. Einmal je Weg. */
  function stelleAnspringen(d, w) {
    var block = w.rest[1], weg = d.id + "/" + block;
    if (d.stelleWeg === weg) return;
    d.stelleWeg = weg;
    if (index(d, block) < 0) { d.stelle = null; B.toast(t("text.stelleFehlt"), null, true); return; }
    d.stelle = block; d.folgen = block; d.stelleBis = Date.now() + 1500;
    P.planen();
  }

  // ------------------------------------------------------------ Speicherstand
  function speicherAnzeige(d) {
    var s = d.speichern;
    if (speicherZustand(d) === "offen") return t("text.offen");
    if (s === "gespeichert") return t("text.gespeichert", { rev: d.revision, zeit: P.zeit(d.gespeichertUm, "relativ") });
    if (s === "fehler") return t("text.fehlerS", { grund: (d.speicherFehler && d.speicherFehler.text) || "" });
    return t("text." + { ausstehend: "ausstehend", speichert: "speichert", konflikt: "konfliktS" }[s]);
  }
  /** Der Speicherstand in der Statusleiste: „Gespeichert“, solange nichts offen ist, sonst der Knopf „Speichern“.
   *  Das Sichern nebenher zeigt er nicht; nur wenn es misslingt, sagt er es. data-zustand nennt es trotzdem. */
  function speicherZustand(d) {
    if (d.speichern === "fehler" || d.speichern === "konflikt") return d.speichern;
    return d.behaelt ? "speichert" : d.offen ? "offen" : "gespeichert";
  }
  function speicherAktionen(d) {
    var s = speicherZustand(d), fertig = s === "gespeichert", laeuft = s === "speichert", schlimm = s === "fehler" || s === "konflikt";
    var label = t(fertig ? "textBedienung.gespeichert" : laeuft ? "textSeite.k_speichert" : s === "konflikt" ? "text.loesen" : "textBedienung.speichern");
    return h("div", { class: "ta-speicher-aktionen", "data-zustand": d.speichern, "data-anzeige": s },
      h("button", { class: "ta-speicher-knopf", type: "button", "data-k": "text-speichern",
        title: speicherAnzeige(d) + (fertig || laeuft || schlimm ? "" : " (" + P.kuerzel("Mod+S") + ")"), "aria-label": label, "aria-disabled": String(fertig || laeuft),
        onClick: function () {
          if (fertig || laeuft) return;
          vonHand(d);
        } }, icon(fertig ? "check" : laeuft ? "arrows-clockwise" : schlimm ? "warning-circle" : "floppy-disk"), h("span", { class: "ta-speicher-text" }, label)),
      h("span", { class: "pb-unsichtbar", role: "status" }, label));
  }

  // ------------------------------------------------------------ Seitenfeld „Angaben“ (ab Etappe 2d)
  /* Was ein Text außer seinem Inhalt hat, steht an einer Stelle (docs/VEREINFACHUNG.md 4.2). Jeder Teil
   * ist eine Karte mit Symbol und Titel, anfangs eingeklappt; unter dem Titel steht in einer Zeile, was
   * gilt („Essay, Stadt“). Karten, die für diesen Text nicht gelten, fehlen. Offen oder zu merkt sich der
   * Editor in diesem Browser (publisher.editor.angaben.<teil>). */
  function angabenTeil(o) {
    var zu = P.editor.merkLesen("angaben." + o.id, "") !== "auf", id = "ta-ang-" + o.id;
    return h("section", { class: "ta-ang-teil", "data-k": o.k, "data-zu": zu ? "1" : null, "aria-labelledby": id + "-titel" },
      h("h3", { class: "ta-ang-titel", id: id + "-titel" },
        h("button", { type: "button", class: "ta-ang-klappe", "data-k": o.k + "-klappe", "aria-expanded": String(!zu), "aria-controls": zu ? null : id,
          onClick: function () { P.editor.merken("angaben." + o.id, zu ? "auf" : "zu"); P.planen(); B.fokus(o.k + "-klappe"); } },
          // Der Wert (etwa der Ort) steht immer in der Zeile unter dem Namen, auf- wie zugeklappt.
          icon(o.icon, null, { class: "ta-ang-symbol" }),
          h("span", { class: "ta-ang-name" }, h("span", null, o.titel), o.wert ? h("span", { class: "ta-ang-wert" }, o.wert) : null),
          // Derselbe Pfeil wie an den Bereichen der linken Leiste (Seitenleisten-Standard S5).
          h("span", { class: "ta-ang-pfeil", "aria-hidden": "true" }, B.chevron(!zu)))),
      zu ? null : h("div", { class: "ta-ang-rumpf", id: id }, o.satz ? h("p", { class: "ta-leise" }, o.satz) : null, o.inhalt));
  }
  function angabenFeld(d) {
    var k = d.kopf || {}, web = P.websiteAn(), ort = k.ort || "hier", seite = web && ort === "seite", g = k.gliederung;
    var schutz = k.websiteSchutz, kategorien = kategorienWert(k), kurz = String(k.beschreibung || "").trim();
    var angaben = (Array.isArray(d.angaben) ? d.angaben : []).filter(function (x) { return String(x.bezeichnung || "").trim() || String(x.wert || "").trim(); }).length;
    return h("div", { class: "ta-ang", "data-k": "text-angaben-feld" },
      web ? angabenTeil({ id: "ort", k: "text-ang-ort", icon: "globe-simple", titel: t("wl.veroeffentlichung"), wert: t("wl.ort_" + ort), inhalt: h("div", { class: "ta-ang-ort" }, P.textstatus.website(d, {})) }) : null,
      angabenTeil({ id: "kurz", k: "text-ang-kurz", icon: "text-align-left", titel: t("ang.kurz"), wert: kurz || t("wl.leer"), satz: web ? t("ang.kurzText") : t("wl.kurzSatz"), inhalt: kurzbeschreibung(d) }),
      web && (ort !== "hier" || k.vorschaubild) ? angabenTeil({ id: "titelbild", k: "text-ang-titelbild", icon: "image", titel: t("ang.titelbild"), wert: t(k.vorschaubild ? "wl.gewaehlt" : "wl.keins"), satz: t("ang.titelbildText"), inhalt: titelbild(d) }) : null,
      // Eine Seite der Website steht in keiner Kategorie und lässt sich nicht verschlüsseln.
      seite ? null : angabenTeil({ id: "einordnung", k: "text-ang-einordnung", icon: "folder", titel: t("ang.tax"), wert: kategorien, inhalt: einordnung(d) }),
      P.schutz && web && (ort === "beitrag" || schutz) ? angabenTeil({ id: "passwort", k: "text-ang-passwort", icon: "lock-simple", titel: t("ang.passwort"), wert: t(!schutz ? "schutz.aus" : schutz.neuSetzen ? "schutz.neu" : "schutz.an"), inhalt: P.schutz.abschnitt(d, { ohneTitel: true }) }) : null,
      angabenTeil({ id: "weitere", k: "text-angaben", icon: "list-dashes", titel: t("ang.weitere"), wert: !angaben ? t("wl.keine") : angaben === 1 ? t("wl.eine") : t("wl.zahl", { n: angaben }), satz: t(web ? "text.angabenText" : "wl.angabenSatz"), inhalt: angabenAbschnitt(d) }),
      angabenTeil({ id: "gliederung", k: "text-ang-gliederung", icon: "list-numbers", titel: t("editor.gliederung"),
        wert: web && g ? t("wl.website", { x: t(g === "links" ? "ang.gLinks" : "ang.gOben") }) : ueberschriftenWert(d), inhalt: gliederungTeil(d) }));
  }
  function kategorienWert(k) {
    var e = B.daten("taxonomie", "taxonomie_liste"), an = k.kategorien || [], alle = (e && e.wert && e.wert.kategorien) || [];
    var namen = alle.filter(function (x) { return an.indexOf(x.id) >= 0; }).map(function (x) { return x.name; });
    return namen.length ? namen.join(", ") : an.length && !alle.length ? null : t("wl.keine");
  }
  function ueberschriftenWert(d) {
    var n = d.bloecke.filter(function (b) { return b.art === "ueberschrift" && String(b.text || "").trim(); }).length;
    return !n ? t("wl.keine") : n === 1 ? t("wl.eineUeberschrift") : t("wl.ueberschriften", { n: n });
  }
  /** Gliederung (ab 1.0.0): der Schalter für die Website (text_gliederung_setzen, docs/TEXTE.md) mit dem
   *  Platz über oder links neben dem Text und die Sprungliste im Editor, die immer da ist. Den Schalter
   *  zeigen die Arten von Texten, die Einstellungen › Du und Publisher wählt; ist die Gliederung an, steht
   *  er immer da, damit sie sich ausschalten lässt. */
  function gliederungTeil(d) {
    var k = d.kopf || {}, g = k.gliederung || null, ort = k.ort || "hier", z = d.gliederungAuftrag || (d.gliederungAuftrag = {});
    function setzen(wert) {
      if (z.laeuft) return;
      z.laeuft = true; P.planen();
      Verbindung.befehl("text_gliederung_setzen", { id: d.id, gliederung: wert }).then(function (x) {
        z.laeuft = false;
        ["gliederung", "websiteGliederung", "websiteAenderung", "status"].forEach(function (f) { k[f] = x[f]; });
        if (P.veroeff) P.veroeff.auffrischen();
        P.planen();
      }, function (f) { z.laeuft = false; B.fehlerToast(f); P.planen(); });
    }
    // Ohne Website-Funktion bleibt nur die Sprungliste im Editor.
    var schalter = P.websiteAn() && (g || P.editor.gliederungAngebot().indexOf(ort) >= 0);
    return h("div", { class: "ta-glied" },
      schalter ? h("div", { class: "ta-glied-website", "data-k": "text-gliederung-website" },
        h("div", { class: "ta-glied-zeile" }, h("span", { id: "ta-glied-schalter" }, t("ang.gWebsite")),
          h("button", { class: "pb-schalter", type: "button", role: "switch", "aria-checked": String(!!g), "aria-labelledby": "ta-glied-schalter", "data-k": "text-gliederung-schalter",
            disabled: z.laeuft || null, onClick: function () { setzen(g ? null : "oben"); } })),
        g ? h("fieldset", { class: "ei-ort ta-glied-wahl", disabled: z.laeuft || null }, h("legend", { class: "pb-unsichtbar" }, t("ang.gWahl")),
          ["oben", "links"].map(function (x) {
            return h("label", { class: "ei-ort-wahl", "data-an": g === x ? "1" : null },
              h("input", { type: "radio", name: "ta-glied-wahl", value: x, checked: g === x, "data-k": "text-gliederung-" + x, onChange: function () { setzen(x); } }),
              h("span", null, h("b", null, t(x === "links" ? "ang.gLinks" : "ang.gOben"))));
          })) : null) : null,
      kontext(d));
  }
  /** Die Kurzbeschreibung geht mit der nächsten Speicherung (text_speichern {beschreibung}). */
  function kurzbeschreibung(d) {
    var k = d.kopf || {};
    return h("textarea", { class: "input ta-ang-kurz", rows: "3", maxlength: "2000", value: k.beschreibung || "", lang: textSprache(d), "aria-label": t("ang.kurz"), "data-k": "text-beschreibung",
      onInput: function (e) { k.beschreibung = e.target.value; d.beschrGeaendert = true; geaendert(d); } });
  }
  /** Das Titelbild (bis 2d „Blog-Vorschaubild“) gilt im Entwurf sofort (text_vorschaubild_setzen). */
  function titelbild(d) {
    var k = d.kopf || {}, z = d.bildAuftrag || (d.bildAuftrag = {}), knopf = "text-titelbild";
    function setzen(bild) {
      if (z.laeuft) return;
      z.laeuft = true; P.planen();
      Verbindung.befehl("text_vorschaubild_setzen", { id: d.id, medium: bild }).then(function (x) {
        z.laeuft = false; k.vorschaubild = x.vorschaubild; B.neuLaden("texte"); P.planen();
      }, function (f) { z.laeuft = false; B.fehlerToast(f); P.planen(); });
    }
    return [
      bildVorschau(d, { medien: k.vorschaubild }, 140),
      h("div", { class: "ta-ang-knoepfe" },
        B.knopf({ icon: "image", text: t(k.vorschaubild ? "textBedienung.bildWechseln" : "textBedienung.bildWaehlen"), k: knopf, aus: z.laeuft, onClick: function () {
          P.bl.bildwahlOeffnen({ quelle: "bibliothek", einzeln: true, aktuell: k.vorschaubild, zurueck: knopf, onFertig: function (l) { if (l.length) setzen(l[0].id); } });
        } }),
        k.vorschaubild ? B.knopf({ icon: "x", text: t("textBedienung.bildEntfernen"), k: "text-titelbild-weg", aus: z.laeuft, onClick: function () { setzen(null); B.fokus(knopf); } }) : null)
    ];
  }
  /** Die Kategorien als Chips; sie gehen mit der nächsten Speicherung. */
  function einordnung(d) {
    var e = B.daten("taxonomie", "taxonomie_liste");
    return [
      B.jeNach(e, t("ang.tax"), function (w) {
        var an = (d.kopf && d.kopf.kategorien) || [], liste = w.kategorien || [];
        return h("div", { class: "ta-ang-gruppe", "data-k": "text-kategorien" }, liste.length
          ? h("div", { class: "pb-chips ta-chips", role: "group", "aria-label": t("ang.tax") }, liste.map(function (x) {
            var ist = an.indexOf(x.id) >= 0;
            return h("button", {
              class: "ta-chip pb-begriffslabel", type: "button", "aria-pressed": String(ist),
              onClick: function () {
                d.kopf.kategorien = ist ? an.filter(function (y) { return y !== x.id; }) : an.concat([x.id]);
                d.taxGeaendert = true; geaendert(d); P.planen();
              }
            }, ist ? icon("check") : null, x.name);
          }))
          : h("p", { class: "ta-leise" }, t("textSeite.keineKategorien")));
      }),
      h("button", { class: "ta-ang-link", type: "button", "data-k": "text-tax-verwalten", "aria-haspopup": "dialog", onClick: function () { P.kategorienVerwalten("text-tax-verwalten"); } }, icon("gear-six"), h("span", null, t("text.verwaltenTip")))
    ];
  }

  /** Angaben des Texts (Bezeichnung und Wert); gespeichert wie der Text selbst. */
  function angabenAbschnitt(d) {
    var l = Array.isArray(d.angaben) ? d.angaben : (d.angaben = []);
    function aendern(neuZeichnen) { geaendert(d); if (neuZeichnen) P.planen(); }
    return h("div", { class: "ta-angaben" },
      l.map(function (x, i) {
        return h("div", { class: "ta-angabe", "data-k": "text-angabe-" + i },
          h("input", { class: "input", value: x.bezeichnung || "", placeholder: t("text.angabeBeispiel"), "aria-label": t("text.angabeBezeichnung") + " " + (i + 1), lang: textSprache(d), "data-k": "text-angabe-bezeichnung-" + i,
            onInput: function (e) { x.bezeichnung = e.target.value; aendern(); } }),
          h("input", { class: "input", value: x.wert || "", placeholder: t("text.angabeWert"), "aria-label": t("text.angabeWert") + " " + (i + 1), lang: textSprache(d), "data-k": "text-angabe-wert-" + i,
            onInput: function (e) { x.wert = e.target.value; aendern(); } }),
          B.iknopf({ icon: "trash", titel: t("text.angabeEntfernen"), gefahr: true, onClick: function () { l.splice(i, 1); aendern(true); } }));
      }),
      h("button", { class: "btn btn-ghost pb-umrandet pb-hinzu ta-angabe-neu", type: "button", "data-k": "text-angabe-neu", onClick: function () { l.push({ bezeichnung: "", wert: "" }); P.planen();
        P.danach(function () { var f = document.querySelector(P.auswahl("data-k", "text-angabe-bezeichnung-" + (l.length - 1))); if (f) f.focus(); }); } }, icon("plus"), h("span", null, t("text.angabeNeu"))));
  }

  // ------------------------------------------------------------ Werkzeugleiste
  /* EINE Zeile (ab 1.0.0 statt des Menübands und der Leiste über der Markierung): am Computer und auf dem
   * Tablet über dem Blatt, auf dem Handy unten über der Bildschirmtastatur. Von links nach rechts Rückgängig,
   * Formatvorlage, Zeichen, Listen, Ausrichtung, Einfügen; rechts Vorschau, Exportieren und „Mehr“.
   *   - Die Knöpfe nehmen den Fokus nicht aus dem Text (mousedown), Markierung und Schreibmarke bleiben.
   *   - Mit der Tastatur ist die Leiste ein Halt: Alt+F10 (oder Tab) hinein, Pfeile, Pos1 und Ende darin,
   *     Esc zurück in den Text.
   *   - Sie rollt nie: Was nicht passt, wandert in der Reihenfolge UEBERLAUF nach „Mehr“ (leisteAnpassen). */
  function zeichenSetzen(d, art) {
    if (P.bereich.aktiv(d)) { P.bereich.zeichenSetzen(d, art); return; }
    P.inline.setzen(d, art, function () { sichern(d); }, function () { geaendert(d); P.planen(); }, function (id, key, a, e) { fokussieren(d, id, key, a, true); d.fokusZiel.ende = e; });
  }
  function ausrichtungSetzen(d, wert) {
    var l = (P.bereich.aktiv(d) ? P.bereich.bloecke(d) : [d.bloecke[index(d, d.fokusBlock)]]).filter(ausrichtbar);
    if (!l.length) return;
    sichern(d);
    l.forEach(function (b) { b.daten = Object.assign({}, b.daten); if (wert === "links") delete b.daten.ausrichtung; else b.daten.ausrichtung = wert; });
    geaendert(d); P.planen();
  }
  function ausrichtbar(b) { return !!b && !!(TEXTARTIG[b.art] || b.art === "spalten" || b.art === "bild_text"); }
  /** Zurück zur Markierung im Text (Esc in der Leiste, nach einer Wahl in einem ihrer Menüs). */
  function inDenText(d) {
    if (P.bereich.aktiv(d)) { P.bereich.fokus(); return; }
    var s = d.inlineAuswahl;
    if (!s || !reg[s.key]) return;
    fokussieren(d, s.key.split(":")[0], s.key, s.a, true); d.fokusZiel.ende = s.e;
  }

  /** Alle Werkzeuge des Texts, einmal beschrieben: für die Knöpfe der Leiste und die Zeilen von „Mehr“.
   *  {k (data-k), ic, text, taste (P.kuerzel), an, aus, tun, fenster (öffnet ein Fenster: Fokus nicht in den Text)} */
  function werkzeuge(d) {
    // Gilt eine Markierung über mehrere Absätze, zeigen Vorlage und Ausrichtung den ersten von ihnen.
    var bereich = P.bereich.aktiv(d) ? P.bereich.bloecke(d).filter(function (x) { return TEXTARTIG[x.art]; })[0] || {} : null;
    var fb = bereich && bereich.id ? bereich : d.bloecke[index(d, d.fokusBlock)], dt = (fb && fb.daten) || {}, art = fb && fb.art, textartig = !!(fb && TEXTARTIG[art]);
    var liste = art === "liste" && !dt.nummeriert, nummern = art === "liste" && !!dt.nummeriert, aus = dt.ausrichtung || "links", s = P.zustand;
    function zeichen(x, ic, taste) { return { k: "text-band-" + x, ic: ic, text: t((x === "fett" || x === "kursiv" ? "text." : "band.") + x), taste: taste, an: bereich ? P.bereich.zeichenAn(d, x) : P.inline.aktiv(d, x), aus: !fb && !bereich, tun: function () { zeichenSetzen(d, x); } }; }
    function vorlage(wert, text, taste) { return { k: "text-band-vorlage-" + wert, wert: wert, text: text, taste: taste, radio: true, an: wert === "absatz" ? art === "absatz" || art === "liste" : textartig && artWert(fb) === wert, aus: !textartig, tun: function () { artSetzen(d, wert); } }; }
    function richtung(wert, ic, taste) { return { k: "text-band-" + wert, wert: wert, ic: ic, text: t("band." + wert), taste: taste, radio: true, an: ausrichtbar(fb) && aus === wert, aus: !ausrichtbar(fb), tun: function () { ausrichtungSetzen(d, wert); } }; }
    function neu(x, ic, text) { return { k: "text-band-neu-" + x, ic: ic, text: text, tun: function () { bausteinEinfuegen(d, x); } }; }
    return {
      rueck: { k: "text-band-rueck", ic: "arrow-counter-clockwise", text: t("text.rueckgaengig"), taste: "Mod+Z", aus: !d.rueck.length, tun: function () { rueckgaengig(d); } },
      vor: { k: "text-band-vor", ic: "arrow-clockwise", text: t("text.wiederholen"), taste: P.istMac ? "Mod+Shift+Z" : "Mod+Y", aus: !d.vor.length, tun: function () { wiederholen(d); } },
      vorlagen: [vorlage("absatz", t("band.standard"), "Mod+Shift+N")].concat([1, 2, 3, 4].map(function (n) { return vorlage("h" + n, t("band.ue", { n: n }), "Mod+Alt+" + n); }), [vorlage("zitat", t("text.zitat"))]),
      // Was die Auswahl zeigt: die Vorlage des Absatzes mit der Schreibmarke, im Titel „Titel“, sonst den Namen des Bausteins.
      vorlageName: !fb ? t("text.pTitel") : art === "ueberschrift" ? t("band.ue", { n: hEbene(fb) }) : art === "absatz" || art === "liste" ? t("band.standard") : P.bau.name(art), vorlageAus: !textartig,
      fett: zeichen("fett", "text-b", "Mod+B"), kursiv: zeichen("kursiv", "text-italic", "Mod+I"),
      unterstrichen: zeichen("unterstrichen", "text-underline", "Mod+U"), durchgestrichen: zeichen("durchgestrichen", "text-strikethrough"),
      link: { k: "text-band-link", ic: "link-simple", text: t("wl.link"), taste: "Mod+Shift+K", aus: !fb, tun: function () { zeichenSetzen(d, "link"); } },
      fussnote: { k: "text-band-fussnote", ic: "number-square-one", text: t("text.fussnote"), taste: "Mod+Alt+F", aus: !fb, tun: function () { zeichenSetzen(d, "fussnote"); } },
      liste: { k: "text-band-liste", ic: "list-bullets", text: t("text.aufzaehlung"), taste: "Mod+Shift+L", an: liste, aus: !textartig, tun: function () { artSetzen(d, liste ? "absatz" : "liste"); } },
      nummeriert: { k: "text-band-nummeriert", ic: "list-numbers", text: t("band.nummerierung"), an: nummern, aus: !textartig, tun: function () { artSetzen(d, nummern ? "absatz" : "nummeriert"); } },
      richtungen: [richtung("links", "text-align-left", "Mod+L"), richtung("zentriert", "text-align-center", "Mod+E"), richtung("blocksatz", "text-align-justify", "Mod+J")],
      richtungAus: !ausrichtbar(fb),
      bild: neu("abbildung", "image", t("wl.bild")), tabelle: neu("tabelle", "table", t("wl.tabelle")),
      umbruch: neu("umbruch", "seitenumbruch", t("band.umbruch")), trennlinie: neu("trennlinie", "minus", P.bau.name("trennlinie")),
      infokasten: neu("infokasten", "info", t("text.infokasten")), spalten: neu("spalten", "columns", t("text.spalten")),
      gestalten: { k: "text-gestalten", ic: "paint-brush", text: t("gst.oeffnen"), wort: t("gst.knopf"), titel: t("gst.tip"), popup: "dialog", fenster: true, tun: function () { schnellZu(); P.gestalten.oeffnen(d); } },
      vorschau: { k: "text-vorschau", ic: "eye", text: t("wl.vorschau"), titel: t(webVorschauAn(d) ? "wl.vorschauZu" : "wl.vorschauTip"), an: webVorschauAn(d), fenster: true, tun: function () { vorschauSetzen(d, !d.vorschau); } },
      ausgaben: [
        { k: "text-band-docx", ic: "file-doc", text: t("band.alsWord"), taste: "F12", fenster: true, tun: function () { wordSpeichern(d); } },
        { k: "text-band-pdf", ic: "file-pdf", text: t("band.alsPdf"), fenster: true, tun: function () { pdfSpeichern(d); } },
        { k: "text-band-drucken", ic: "printer", text: t("band.drucken"), taste: "Mod+P", fenster: true, tun: function () { drucken(d); } }],
      seite: { k: "text-band-seite", ic: "file", text: t("band.gEinrichten") + " …", popup: "dialog", fenster: true, tun: function () { P.setze({ offen: "tseite" }); } },
      oeffnen: { k: "text-band-oeffnen", ic: "folder-open", text: t("band.oeffnen"), fenster: true, tun: dokumentOeffnen },
      versionen: { k: "text-band-versionen", ic: "clock-counter-clockwise", text: t("wl.versionen"), popup: "dialog", fenster: true, tun: function () { P.setze({ offen: "tverlauf" }); } },
      lesen: { k: "text-band-lesen", ic: "book-open-text", text: t("band.lesen"), fenster: true, tun: function () { lesemodus(true); } },
      vollbild: { k: "text-vollbild", ic: s.fokus ? "corners-in" : "corners-out", text: t(s.fokus ? "textSeite.vollbildAus" : "text.vollbild"), taste: s.fokus ? "Esc" : null, fenster: true, tun: function () { vollbildSetzen(!s.fokus); } }
    };
  }
  function vollbildSetzen(an) { P.setze({ fokus: an, offen: null }); B.fokus(an ? "text-vollbild" : "text-band-mehr"); }

  /** Ein Knopf der Leiste; `teil` ist sein Name in UEBERLAUF, `wort` zeigt die Beschriftung neben dem Symbol. */
  function leistenKnopf(o, teil, wort) {
    return h("button", { type: "button", class: "ta-bk" + (wort ? " ta-bk-wort" : ""), "data-k": o.k, "data-teil": teil || null, tabindex: "-1", title: (o.titel || o.text) + (o.taste ? " (" + P.kuerzel(o.taste) + ")" : ""), "aria-label": o.text,
      "aria-pressed": o.an == null ? null : String(!!o.an), "aria-haspopup": o.popup || null, "aria-expanded": o.offen == null ? null : String(!!o.offen), disabled: o.aus || null,
      onMousedown: function (e) { e.preventDefault(); }, onClick: o.klick || o.tun }, o.ic ? P.bau.symbol(o.ic) : null, wort ? h("span", { class: "ta-bk-text" }, o.wort || o.text) : null, o.pfeil ? icon("caret-down", null, { class: "ta-bk-pfeil" }) : null);
  }
  /** Eine Zeile in einem Menü der Leiste, rechts ihr Tastenkürzel; gewählt mit Haken (menuitemradio, menuitemcheckbox). */
  function menueZeile(d, o) {
    if (o === "-") return h("div", { class: "pb-menue-trenner", "aria-hidden": "true" });
    if (o instanceof Node) return o;
    return h("button", { type: "button", class: "pb-menue-eintrag ta-mz", role: o.an == null ? "menuitem" : o.radio ? "menuitemradio" : "menuitemcheckbox", "aria-checked": o.an == null ? null : String(!!o.an),
      "aria-haspopup": o.popup || null, "data-k": o.k, "data-vorlage": o.radio && !o.ic ? o.wert : null, disabled: o.aus || null,
      onClick: function () { B.schliessen(); if (!o.fenster) inDenText(d); o.tun(); } },
      o.ic ? P.bau.symbol(o.ic) : null, h("span", null, o.text), o.an ? h("span", { class: "ta-mz-haken", "aria-hidden": "true" }, icon("check")) : null, o.taste ? h("kbd", { class: "ta-kuerzel" }, P.kuerzel(o.taste)) : null);
  }
  /** Ein Menü an einem Knopf der Leiste; geöffnet steht der Fokus auf der gewählten, sonst auf der ersten Zeile. */
  function leistenMenue(d, id, o, zeilen, teil, wort) {
    var offen = B.istOffen(id), l = zeilen.filter(Boolean), ziel = l.find(function (x) { return x.an && !x.aus; }) || l.find(function (x) { return x.k && !x.aus; });
    var m = B.menue({ id: id, name: o.text, links: !o.rechts, oben: handy(), breite: o.breite || null, inhalt: l.map(function (x) { return menueZeile(d, x); }),
      knopf: leistenKnopf(Object.assign({}, o, { popup: "menu", offen: offen, klick: function (e) { B.umschalten(id)(e); if (!offen && ziel) B.fokus(ziel.k); } }), null, wort) });
    if (teil) m.setAttribute("data-teil", teil);
    return m;
  }

  /* Reihenfolge, in der die Leiste schmaler wird: zuerst Tabelle und Bild, dann die Wörter neben den Symbolen
   * („kurz“), zuletzt Fett, Kursiv und Formatvorlage. „Einfügen“ und „Mehr“ bleiben immer stehen. */
  var UEBERLAUF = ["kurz", "tabelle", "bild", "absatz", "nummeriert", "liste", "link", "gestalten", "export", "vorschau", "vor", "rueck", "kursiv", "fett", "vorlage"];
  var leisteStufe = 0, leisteMass = "", leisteFokus = null, leisteRo = null;
  function verdraengt(teil) { return UEBERLAUF.indexOf(teil) < leisteStufe; }
  function leisteStellen(l, n) {
    var weg = UEBERLAUF.slice(0, n);
    [].forEach.call(l.querySelectorAll("[data-teil]"), function (x) { x.hidden = weg.indexOf(x.getAttribute("data-teil")) >= 0; });
    [].forEach.call(l.querySelectorAll(".ta-lgruppe"), function (g) { g.hidden = ![].some.call(g.children, function (x) { return !x.hidden; }); });
    if (weg.indexOf("kurz") >= 0) l.setAttribute("data-kurz", "1"); else l.removeAttribute("data-kurz");
  }
  function leistePasst(l) {
    var r = l.getBoundingClientRect(), rand = parseFloat(getComputedStyle(l).paddingRight) || 0, letzte = l.lastElementChild.getBoundingClientRect();
    return letzte.right <= r.right - rand + 0.5 && l.scrollWidth <= l.clientWidth;
  }
  /** Nach dem Zeichnen und bei jeder Größenänderung (ResizeObserver): so viele Knöpfe zeigen, wie passen.
   *  Gemessen wird nur, wenn sich Breite, Teile, Sprache oder Schriften geändert haben. */
  function leisteAnpassen() {
    var l = document.querySelector(".ta-leiste");
    if (!l || !l.clientWidth) return;
    var mass = [l.clientWidth, P.sprache(), document.fonts ? document.fonts.status : ""].concat([].map.call(l.querySelectorAll("[data-teil]"), function (x) { return x.getAttribute("data-teil"); })).join("|");
    if (mass === leisteMass) leisteStellen(l, leisteStufe);
    else {
      var n = 0;
      leisteStellen(l, 0);
      while (n < UEBERLAUF.length && !leistePasst(l)) leisteStellen(l, ++n);
      leisteMass = mass;
      if (n !== leisteStufe) { leisteStufe = n; if (B.istOffen("text-mehr")) P.planen(); }
    }
    var knoepfe = leistenKnoepfe(l), an = knoepfe.find(function (x) { return x.getAttribute("data-k") === leisteFokus; }) || knoepfe[0];
    knoepfe.forEach(function (x) { x.tabIndex = x === an ? 0 : -1; });
  }
  function leisteBeobachten() {
    leisteAnpassen();
    if (!window.ResizeObserver) return;
    if (!leisteRo) leisteRo = new ResizeObserver(leisteAnpassen);
    leisteRo.disconnect();
    var l = document.querySelector(".ta-leiste"); if (l) leisteRo.observe(l);
  }
  function leistenKnoepfe(l) { return [].filter.call(l.querySelectorAll("button"), function (x) { return !x.disabled && !x.closest(".pb-menue") && x.getClientRects().length; }); }
  function leistenTaste(d) {
    return function (e) {
      if (e.target.closest(".pb-menue")) return;
      if (e.key === "Escape") { if (d.vorschau) return; P.stopp(e); e.preventDefault(); inDenText(d); return; }
      if (!/^(ArrowLeft|ArrowRight|Home|End)$/.test(e.key)) return;
      var l = leistenKnoepfe(e.currentTarget), i = l.indexOf(e.target);
      if (i < 0) return;
      e.preventDefault();
      var ziel = l[e.key === "Home" ? 0 : e.key === "End" ? l.length - 1 : (i + (e.key === "ArrowLeft" ? l.length - 1 : 1)) % l.length];
      l.forEach(function (x) { x.tabIndex = x === ziel ? 0 : -1; });
      ziel.focus();
    };
  }
  /** Alt+F10 im Text: der Fokus in die Leiste. */
  function leisteBetretenMitTaste() { var x = document.querySelector('.ta-leiste button[tabindex="0"]'); if (x) x.focus(); }

  /** „Mehr“: zuoberst, was gerade nicht in die Leiste passt, dann die selteneren Werkzeuge. */
  function mehrZeilen(d, w) {
    var web = webVorschauAn(d), schmal = handy(), l = [];
    function gruppe(teile) { teile = teile.filter(Boolean); if (teile.length) l.push.apply(l, (l.length ? ["-"] : []).concat(teile)); }
    function wenn(teil, x) { return !web && verdraengt(teil) ? x : null; }
    gruppe([wenn("rueck", w.rueck), wenn("vor", w.vor)]);
    gruppe(wenn("vorlage", w.vorlagen) || []);
    gruppe([wenn("fett", w.fett), wenn("kursiv", w.kursiv)].concat(web ? [] : [w.unterstrichen, w.durchgestrichen, wenn("link", w.link), w.fussnote]));
    gruppe([wenn("liste", w.liste), wenn("nummeriert", w.nummeriert)]);
    gruppe(wenn("absatz", w.richtungen) || []);
    // Auf dem Handy steht das alles gleich daneben in „Einfügen“.
    if (!schmal && !web) gruppe([wenn("bild", w.bild), wenn("tabelle", w.tabelle), ohneDruck(d) ? null : w.umbruch, w.trennlinie, w.infokasten, w.spalten]);
    gruppe([wenn("gestalten", w.gestalten)]);
    gruppe([verdraengt("vorschau") && webVorschauMoeglich(d) ? w.vorschau : null].concat(verdraengt("export") ? w.ausgaben : []));
    gruppe([ohneDruck(d) ? null : w.seite, w.oeffnen, w.versionen, w.lesen, P.zustand.fokus ? null : w.vollbild]);
    return l;
  }
  function werkzeugleiste(d) {
    var w = werkzeuge(d), web = webVorschauAn(d), b = d.bloecke[index(d, d.fokusBlock)];
    var richtung = w.richtungen.find(function (x) { return x.an; }) || w.richtungen[0];
    function gruppe() { return h("div", { class: "ta-lgruppe" }, [].slice.call(arguments)); }
    var links = web ? h("div", { class: "ta-lgruppe" }, P.editor.vorschauWerkzeuge()) : [
      gruppe(leistenKnopf(w.rueck, "rueck"), leistenKnopf(w.vor, "vor")),
      gruppe(leistenMenue(d, "text-vorlage", { k: "text-band-vorlage", text: t("wl.formatvorlage") + ": " + w.vorlageName, titel: t("wl.formatvorlage"), wort: w.vorlageName, pfeil: true, aus: w.vorlageAus, breite: "268px" }, w.vorlagen, "vorlage", true)),
      gruppe(leistenKnopf(w.fett, "fett"), leistenKnopf(w.kursiv, "kursiv"), leistenKnopf(w.link, "link")),
      gruppe(leistenKnopf(w.liste, "liste"), leistenKnopf(w.nummeriert, "nummeriert"),
        leistenMenue(d, "text-absatz", { k: "text-band-absatz", ic: richtung.ic, text: t("wl.absatz") + ": " + richtung.text, titel: t("wl.absatz"), pfeil: true, aus: w.richtungAus, breite: "240px" }, w.richtungen, "absatz")),
      gruppe(leistenKnopf(w.bild, "bild"), leistenKnopf(w.tabelle, "tabelle"),
        leistenKnopf({ k: "text-baustein", ic: "plus", text: t("wl.einfuegen"), titel: t("wl.einfuegenTip"), popup: "dialog", offen: P.zustand.offen === GALERIE, tun: function () { galerieOeffnen(d); } }, null, true),
        leistenKnopf(Object.assign({ offen: P.zustand.offen === "tgestalten" }, w.gestalten), "gestalten", true),
        // Auf dem Handy hat der Text keinen Rand für den Griff: Die Aktionen des Blocks stehen hier.
        !handy() ? null : b ? griffMenue(d, b, index(d, b.id)) : leistenKnopf({ k: "text-griff", ic: "dots-six", text: t("textBedienung.griff"), aus: true }))];
    P.danach(leisteBeobachten);
    return h("div", { class: "ta-leiste", "data-k": "text-band", role: "toolbar", "aria-label": t("band.band"), "data-vorschau": web ? "1" : null,
      onKeydown: leistenTaste(d), onFocusin: function (e) { var k = e.target.getAttribute("data-k"); if (k && !e.target.closest(".pb-menue")) leisteFokus = k; } },
      links,
      h("div", { class: "ta-lgruppe ta-lrechts" },
        webVorschauMoeglich(d) ? leistenKnopf(w.vorschau, web ? null : "vorschau", true) : null,
        leistenMenue(d, "text-export", { k: "text-band-export", ic: "download-simple", text: t("wl.exportieren"), rechts: true, pfeil: true, breite: "272px" }, w.ausgaben, "export", true),
        leistenMenue(d, "text-mehr", { k: "text-band-mehr", ic: "dots-three", text: t("wl.mehr"), titel: t("wl.mehrTip"), rechts: true, breite: "292px" }, mehrZeilen(d, w)),
        P.zustand.fokus ? leistenKnopf(w.vollbild) : null));
  }

  /** „Seite einrichten“ (aus „Mehr“): gilt je Text auf diesem Gerät für Drucklayout, Druck, PDF und Word. */
  function seiteFenster(d) {
    var s = seiteEin(d);
    function wahl(teil, name, werte) {
      return h("label", { class: "ta-seite-wahl" }, h("span", null, name),
        h("select", { class: "input", "data-k": "text-band-" + teil, onChange: function (e) { seiteSetzen(d, teil, e.target.value); } },
          werte.map(function (w) { return h("option", { value: w[0], selected: w[0] === s[teil] || null }, w[1]); })));
    }
    return B.fenster({ k: "text-seite", titel: t("band.gEinrichten"), icon: "file", breite: "420px", onSchliessen: function () { P.setze({ offen: null }); B.fokus("text-band-mehr"); },
      inhalt: h("div", { class: "ta-seite-einrichten" },
        wahl("format", t("band.format"), [["a4", "A4"], ["a5", "A5"], ["letter", "Letter"]]),
        wahl("ausrichtung", t("band.ausrichtung"), [["hoch", t("band.hoch")], ["quer", t("band.quer")]]),
        wahl("raender", t("band.raender"), [["normal", t("band.rNormal")], ["schmal", t("band.rSchmal")], ["breit", t("band.rBreit")]]),
        h("div", { class: "ta-seite-wahl" }, h("span", { id: "ta-seitenzahlen" }, t("band.seitenzahlen")),
          h("button", { class: "pb-schalter", type: "button", role: "switch", "aria-checked": String(s.seitenzahlen), "aria-labelledby": "ta-seitenzahlen", "data-k": "text-band-seitenzahlen", onClick: function () { seiteSetzen(d, "seitenzahlen", !s.seitenzahlen); } })),
        h("p", { class: "ta-leise" }, t("wl.seiteSatz"))) });
  }

  // ------------------------------------------------------------ Vorschau
  /* „Vorschau“ schaltet die Arbeitsfläche um: statt des Blatts die Seite, wie der Renderer der Website sie
   * zeichnet (P.editor.vorschau), in der Leiste statt der Formate die Wahl des Geräts. Sie zeigt den
   * gespeicherten Entwurf, darum wird vorher gesichert; nach jedem Speichern lädt sie neu. */
  function webVorschauMoeglich(d) { var o = (d.kopf || {}).ort; return P.websiteAn() && (o === "seite" || o === "beitrag"); }
  function webVorschauAn(d) { return !!d.vorschau && !d.druckAnsicht && webVorschauMoeglich(d); }
  function webVorschauPfad(d) {
    var k = d.kopf || {};
    if (k.ort === "seite" && k.startseite) return "/";
    return (k.ort === "beitrag" ? "/beitraege/" : "/") + encodeURI(k.slug || "") + "/";
  }
  function vorschauSetzen(d, an) {
    function zeigen() {
      d.vorschau = an; schnellZu(); P.setze({ offen: null });
      // Der Knopf bekommt den Fokus, in einer schmalen Leiste „Mehr“, wo er dann steht.
      P.danach(function () {
        leisteAnpassen();
        var k = document.querySelector('[data-k="text-vorschau"]');
        if (!k || !k.getClientRects().length) k = document.querySelector('[data-k="text-band-mehr"]');
        if (k) k.focus({ preventScroll: true });
      });
    }
    if (an) P.textSichern(d.id).then(zeigen, function (f) { if (!d.konflikt) B.fehlerToast(f); }); else zeigen();
  }

  /* Ab Etappe 2d (V9) fließt der Text auf jeder Breite; Blätter, Zoom, Doppelseite und Seitenumbruch
   * zeigt die Druckansicht, auf Wunsch. Auf dem Handy fließt er immer. */
  function handy() { return modusJetzt() === "handy"; }

  /** Eine Seite der Website kennt kein Papier: kein Drucklayout, kein Seitenumbruch, kein „Seite einrichten“. */
  function ohneDruck(d) { return P.websiteAn() && (d.kopf || {}).ort === "seite"; }
  function fliessend(d) { return !d.druckAnsicht && (handy() || ohneDruck(d) || d.ansicht === "fliessend"); }
  /** Wer den Titel leert und weitergeht, sieht gleich, wie der Text dann heißt. */
  function titelBlur() {
    var el = this, d = el._d;
    // Der Neuaufbau nimmt dem Feld den Fokus nur für einen Augenblick.
    setTimeout(function () {
      if (document.activeElement === el || !document.hasFocus() || d.titel.trim() || d.status !== "ok") return;
      d.titel = t("texte.ohneTitel"); geaendert(d); P.planen();
    }, 0);
  }
  /** Die Lage des Flusses im Papier (Ränder in pt) und seine Spalte (px auf 1/64, siehe geo). */
  function satzspiegelStil(g) { return "left:" + g.rPt[3] + "pt;top:" + g.rPt[0] + "pt;width:" + g.breite + "px;column-width:" + g.breite + "px;"; }
  /** Stil des Flusses am Bildschirm: alle Seiten untereinander (stapelArt). */
  function flussStil(g) {
    var ab = g.weite - (g.quer ? g.breite : g.hoehe) + "px";
    return satzspiegelStil(g) + (g.stapel === "reihe" ? "height:auto;column-wrap:wrap;column-height:" + g.hoehe + "px;column-gap:0px;row-gap:" + ab
      : "height:" + g.hoehe + "px;column-gap:" + ab + (g.stapel === "achse" ? ";-webkit-column-axis:vertical" : ""));
  }
  /** Stil des Flusses im Druckblatt: Er zeigt eine einzige Spalte, die übrigen schneidet das Blatt ab. */
  function druckStil(g, spalte) { return satzspiegelStil(g) + "height:" + g.hoehe + "px;column-gap:" + g.abstand + "px;transform:translateX(" + (-spalte * g.schritt) + "px)"; }
  /** Die Seitenzahl steht mittig im unteren Rand (Zeile 13,5 pt); von oben gemessen, damit sie auf dem um 1 px niedrigeren Druckblatt gleich liegt. */
  function zahlStil(g) { return "top:calc(" + g.hMm + "mm - " + (g.rPt[2] / 2 + 6.75) + "pt)"; }

  /** Wo der Text erscheint: eine leise Zeile unter dem Titel (nur im Weblayout und mit der Website-Funktion),
   *  ein Klick führt zur Wahl in der rechten Seitenleiste. */
  function ortZeile(d) {
    if (!P.websiteAn() || !fliessend(d)) return null;
    // Auch sie bleibt stehen wie die Zeilen des Texts (zeileHolen), solange sie dasselbe sagt.
    var form = zeilenLage(d), x = d.ortZeile;
    if (!x || x.form !== form) x = d.ortZeile = { form: form, el: ortZeileBauen(d) };
    return x.el;
  }
  function ortZeileBauen(d) {
    return h("div", { class: "ta-ort", "data-bedien": "1" },
      h("button", { type: "button", class: "ta-ort-knopf", "data-k": "text-ort", title: t("wl.ortTip"), onClick: ortZeigen },
        h("span", null, t("wl.ort_" + ((d.kopf || {}).ort || "hier"))), h("span", { class: "ta-ort-aendern" }, t("wl.ortAendern"))));
  }
  /** Das Blatt (im Weblayout eine wachsende Spalte, im Drucklayout das Papier mit dem Fluss) oder die
   *  Vorschau; dazu die Teile der Statusleiste (Seitenblättern, Zoom, Wörter). */
  function editor(d) {
    var fl = fliessend(d), sc = d.zoom || d.fit, g = geo(d), nr = nummern(d), unten = handy() ? werkzeugleiste(d) : null;
    // Die Wortzahl wie in Word; auf dem Handy reicht der Platz der Statusleiste nicht.
    var n = handy() ? 0 : woerterZaehlen(d), woerter = handy() ? null : h("span", { class: "ta-woerter", "data-k": "text-woerter" }, n === 1 ? t("text.einWort") : t("text.woerter", { n: P.zahl(n) }));
    if (webVorschauAn(d)) return { seiten: null, zoom: null, woerter: woerter, knoten: h("div", { class: "ta-editor", "data-vorschau": "1" },
      P.editor.vorschau({ src: P.websitePortal ? P.websitePortal.entwurf(webVorschauPfad(d)) : null }), unten) };
    var titel = feld(d, "titel", {
      klasse: "ta-titel", platzhalter: t("text.pTitel"), name: t("text.pTitel"), text: d.titel, lang: textSprache(d), einzeilig: true,
      onText: function (v) { d.titel = v.replace(/\n/g, " "); nachEingabe(d, null); },
      vorher: schnappschuss(d, "titel"),
      onFokus: function () { if (d.fokusBlock) { d.fokusBlock = null; P.planen(); } },
      onKey: tasten(d, null, {
        // Wie in Word beginnt unter dem Titel eine neue Zeile; eine leere steht dort bei einem neuen Text schon. Auf einer
        // Seite der Website führt Enter zum ersten Baustein.
        enter: function () { var b = d.bloecke[0], k = ersteTaste(b); if (k && (unbeschrieben(b) || ohneDruck(d))) fokussieren(d, b.id, k, 0); else einfuegen(d, "absatz", 0); },
        unten: function () { var b = d.bloecke[0]; if (!ersteTaste(b)) return springen(d, b, 1); wandern(d, b.id, ersteTaste(b), 0); }
      })
    }, false);
    titel.addEventListener("blur", titelBlur);
    // Der Titel und die Zeilen bleiben im Dokument stehen, auch wenn die Seite rundherum neu entsteht (P.halten).
    var inhalt = [titel, ortZeile(d), zeilenHolen(d, nr)], allein = d.bloecke.length === 1 ? "1" : null, rahmen;
    if (fl) rahmen = h("div", { class: "ta-blatt-rahmen", "data-blatt-rahmen": "1", "data-fliessend": "1", "data-website": P.abschnitte.blatt(d) },
      P.halten(h("div", { class: "ta-blatt", "data-blatt": "1", "data-allein": allein, "data-k": "text-blatt", tabindex: P.bereich.aktiv(d) ? "-1" : null, role: "group", "aria-label": t("textMobil.text") }), "text:" + d.id + ":web", inhalt));
    else {
      d.seite = Math.max(0, Math.min(d.seite, d.seiten - 1));
      var mass = stapelMass(d, g), blaetter = [];
      for (var i = 0; i < d.seiten; i++) blaetter.push(blattBauen(d, g, i));
      // Der Rahmen hat die Größe aller Blätter im Maßstab; was über das Papier hinausragt, schneidet er ab.
      rahmen = h("div", { class: "ta-blatt-rahmen", "data-blatt-rahmen": "1", "data-druck": "1", style: "width:" + (mass[0] * sc) + "px;height:" + (mass[1] * sc) + "px",
        onScroll: function (e) { var x = e.currentTarget; if (x.scrollLeft) x.scrollLeft = 0; if (x.scrollTop) x.scrollTop = 0; } },
        h("div", { class: "ta-papier", "data-papier": "1", "data-stapel": g.stapel, "data-seite": String(d.seite + 1), "data-seiten": String(d.seiten), style: "width:" + mass[0] + "px;height:" + mass[1] + "px;transform:scale(" + sc + ")" },
          h("div", { class: "ta-blaetter", "data-blaetter": "1", "data-bleibt-gleich": "1", "aria-hidden": "true" }, blaetter),
          P.halten(h("div", { class: "ta-blatt ta-fluss", "data-blatt": "1", "data-allein": allein, "data-k": "text-blatt", tabindex: P.bereich.aktiv(d) ? "-1" : null, "data-fluss": "1", role: "group", "aria-label": t("textMobil.text"), style: flussStil(g) }), "text:" + d.id + ":druck",
            // Dieselbe Marke, nicht eine neue: Sonst setzt WebKit das Ende des Flusses bei jedem Zeichnen noch einmal.
            [inhalt, P.bleibend("text-flussende", function () { return h("span", { class: "ta-flussende", "data-flussende": "1", "aria-hidden": "true" }); })])));
    }
    var leiste = blockLeiste(d);

    var pz = Math.round(sc * 100) + " %";
    // „Seite n von m“ folgt dem Rollen (seiteZeigen). Zum Blättern braucht es keinen Knopf: Alle Seiten stehen untereinander.
    var seitenstand = fl ? null : h("span", { class: "ta-seite-von", "data-seitenstand": "1" }, t("text.seiteVon", { n: d.seite + 1, m: d.seiten }));
    var zoom = fl ? null : h("span", { class: "ta-zoomgruppe", role: "group", "aria-label": t("textSeite.zoom") },
      h("button", { class: "ta-zoom", type: "button", title: t("text.verkleinern"), "aria-label": t("text.verkleinern"), "data-k": "text-zoom-raus", onClick: function () { zoomen(d, -0.1); } }, icon("magnifying-glass-minus")),
      h("button", { class: "ta-zoom ta-zoomwert", type: "button", "data-zoomwert": "1", "data-k": "text-zoom-wert", "aria-pressed": String(!d.zoom), title: t("textMobil.einpassen", { p: pz }), "aria-label": t("textMobil.einpassen", { p: pz }), onClick: function () { d.zoom = null; d.fitArt="breite"; P.planen(); } }, pz),
      h("button", { class: "ta-zoom", type: "button", title: t("text.vergroessern"), "aria-label": t("text.vergroessern"), "data-k": "text-zoom-rein", onClick: function () { zoomen(d, 0.1); } }, icon("magnifying-glass-plus")),
      h("button",{class:"ta-zoom",type:"button","data-k":"text-einpassen",title:t("bau.einpassen"),"aria-label":t("bau.einpassen"),"aria-pressed":String(!d.zoom && d.fitArt==="ganz"),onClick:function(){d.zoom=null;d.fitArt="ganz";P.planen();}},icon("arrows-in")));

    P.danach(function () { blattPflegen(d); });
    return {
      seiten: seitenstand, zoom: zoom, woerter: woerter,
      knoten: h("div", { class: "ta-editor", "data-fliessend": fl ? "1" : null },
        h("div", { class: "ta-flaeche", "data-flaeche": "1", "data-scroll": "text-flaeche:" + d.id }, rahmen, leiste),
        // Auf dem Handy steht die Werkzeugleiste unten, über der Bildschirmtastatur.
        unten)
    };
  }

  // ------------------------------------------------------------ Drucken und PDF (ab 1.0.0)
  /* Gedruckt wird der Satz des Drucklayouts, nicht ein zweiter: Neben #app entsteht ein Druckbogen aus
   * festen Blättern in Papiergröße (wie das Druckblatt des Schlüssels, werkstatt.js › druckblattSetzen).
   * Jedes Blatt zeigt im Satzspiegel einen kleinen Mehrspaltenfluss in denselben Maßen mit nur den Blöcken,
   * die diese Seite berühren: Klone der sichtbaren Zeilen ohne Bedienelemente. Davor steht ein
   * Abstandhalter in der Höhe, bei der der erste dieser Blöcke in SEINER ersten Spalte beginnt; so bricht
   * die Engine ihn genau wie am Bildschirm um, und das Blatt zeigt die passende Spalte. Die Blätter sind
   * genau so breit wie das Papier (WebKit druckt nur dann maßhaltig) und 1 px niedriger (keine leere
   * Seite). „PDF“ baut denselben Bogen; die Hülle macht daraus die Datei (werkstatt_text_pdf). */
  var bogen = null;
  function druckbogenWeg() {
    if (!bogen) return;
    var x = bogen; bogen = null;
    clearTimeout(x.frist); clearInterval(x.waechter); window.removeEventListener("afterprint", druckbogenWeg);
    x.knoten.remove(); x.stil.remove(); document.body.classList.remove("ta-druckt");
  }
  function bilderFertig(wurzel) {
    return Promise.all([].map.call(wurzel.querySelectorAll("img"), function (b) {
      // Bilder außerhalb des Blicks lädt die Engine sonst gar nicht (loading="lazy").
      b.loading = "eager";
      if (b.complete) return b.naturalWidth && b.decode ? b.decode().then(null, function () {}) : null;
      return new Promise(function (ok) { b.addEventListener("load", ok, { once: true }); b.addEventListener("error", ok, { once: true }); });
    }));
  }
  /** Schriften und Bilder des Flusses sind geladen (höchstens 10 Sekunden: Ein totes Bild hält den Druck nicht auf). */
  function satzBereit() {
    var f = document.querySelector("[data-fluss]");
    var alles = (document.fonts && document.fonts.ready ? document.fonts.ready : Promise.resolve()).then(function () { return f ? bilderFertig(f) : null; });
    return Promise.race([alles, new Promise(function (ok) { setTimeout(ok, 10000); })]);
  }
  /** Ein Klon für den Druck: ohne Bedienelemente, nicht editierbar, ohne Kennungen; Eingaben mit ihrem Stand. */
  function druckKlon(el) {
    var k = el.cloneNode(true), i;
    k.querySelectorAll("[data-bedien]").forEach(function (x) { x.remove(); });
    // Der Alternativtext eines Bildes ist kein sichtbarer Inhalt: Sein Feld behält den Platz, druckt aber nicht.
    k.querySelectorAll('[data-k^="bl-alt-"]').forEach(function (x) { x.setAttribute("data-druck", "aus"); });
    [k].concat([].slice.call(k.querySelectorAll("*"))).forEach(function (x) {
      ["contenteditable", "id", "data-k", "data-bid", "data-stelle", "data-gewaehlt", "spellcheck", "tabindex", "role", "aria-label", "aria-multiline", "for", "name", "autofocus"].forEach(function (a) { x.removeAttribute(a); });
    });
    var q = el.querySelectorAll("input, textarea, select"), z = k.querySelectorAll("input, textarea, select");
    for (i = 0; i < z.length && i < q.length; i++) { z[i].value = q[i].value; if (q[i].type === "checkbox" || q[i].type === "radio") z[i].checked = q[i].checked; z[i].tabIndex = -1; }
    return k;
  }
  /** Baut den Druckbogen aus dem Fluss, wie er jetzt steht; gemessen wird ohne Zoom (genaue Werte). */
  function druckbogenBauen(d) {
    var m = flussMass(d);
    if (!m) return null;
    var g = m.g, papier = m.f.parentNode, zoom = papier.style.transform, teile = [];
    papier.style.transform = "none";
    var fr = m.f.getBoundingClientRect();
    var flach = { g: g, sc: 1, x: fr.left, y: fr.top };
    function seite(r) { return seiteVon(flach, r); }
    [].forEach.call(m.f.children, function (el) {
      if (!el.matches(".ta-titel, .ta-zeile")) return;
      var l = el.getClientRects();
      if (l.length) teile.push({ el: el, von: seite(l[0]), bis: seite(l[l.length - 1]), oben: Math.max(0, Math.round((l[0].top - fr.top - (g.quer ? 0 : seite(l[0]) * g.weite)) * 64) / 64) });
    });
    var er = m.f.querySelector("[data-flussende]").getClientRects()[0], seiten = er ? seite(er) + 1 : 1, blaetter = [];
    papier.style.transform = zoom;
    for (var p = 0; p < seiten; p++) {
      var l = teile.filter(function (x) { return x.von <= p && x.bis >= p; }), erster = l[0];
      blaetter.push(h("div", { class: "ta-druckblatt ta-papier", "data-druckblatt": String(p + 1), style: "width:" + g.bMm + "mm;height:calc(" + g.hMm + "mm - 1px)" },
        h("div", { class: "ta-fluss", style: druckStil(g, erster ? p - erster.von : 0) },
          erster && erster.oben ? h("div", { style: "height:" + erster.oben + "px" }) : null,
          l.map(function (x) { return druckKlon(x.el); })),
        seiteEin(d).seitenzahlen ? h("span", { class: "ta-seitenzahl", style: zahlStil(g) }, String(p + 1)) : null));
    }
    var x = { d: d, seiten: seiten, breiteMm: g.bMm, hoeheMm: g.hMm,
      knoten: h("section", { class: "ta-druckbogen pb-app", "data-modus": modusJetzt(), "data-druckbogen": "1", "data-seiten": String(seiten), "aria-hidden": "true" }, blaetter),
      // Die Größe des Papiers für diesen Auftrag; ohne Rand, die Ränder stehen im Blatt.
      stil: h("style", null, "@page { size: " + g.bMm + "mm " + g.hMm + "mm; margin: 0; }") };
    document.head.appendChild(x.stil); document.body.appendChild(x.knoten); document.body.classList.add("ta-druckt");
    return x;
  }
  /** Der Druckbogen zum Text, sobald Schriften und Bilder geladen sind. */
  function druckbogen(d) {
    druckbogenWeg();
    return new Promise(function (ok, fehler) {
      function bauen() {
        satzBereit().then(function () {
          blattPflegen(d);
          var x = druckbogenBauen(d);
          // Der Editor ist inzwischen verlassen: still aufgeben.
          if (!x) throw undefined;
          bogen = x;
          // Bleibt „afterprint“ aus (die Hülle druckt selbst), räumt die nächste Änderung, das Verlassen des Texts oder diese Frist auf:
          // Ein vergessener Bogen blendete sonst beim nächsten Druck (etwa des Schlüsselblatts) alles andere aus.
          x.frist = setTimeout(druckbogenWeg, 600000);
          x.waechter = setInterval(function () { if (bogen === x && imEditor() !== d) druckbogenWeg(); }, 1500);
          return bilderFertig(x.knoten);
        }).then(function () { ansichtZurueck(d); ok(bogen); }, function (f) { ansichtZurueck(d); druckbogenWeg(); fehler(f); });
      }
      // Aus dem Weblayout oder der Vorschau zeigt der Editor dafür kurz das Drucklayout.
      if (fliessend(d) || webVorschauAn(d)) { d.druckAnsicht = true; P.planen(); P.danach(bauen); } else bauen();
    });
  }
  function ansichtZurueck(d) { if (d.druckAnsicht) { d.druckAnsicht = false; P.planen(); } }
  /* Den stehenden Druckbogen drucken (Verbindung.drucken): zuerst die Hülle mit den Maßen des Blatts, nach
   * „gedruckt: false“ (Windows, Linux, Browser) window.print(). Aufgeräumt wird nach „afterprint“. */
  function bogenDrucken(hinweis) {
    var x = bogen;
    if (!x) return;
    if (hinweis) B.toast(hinweis);
    // Der Hinweis soll zu sehen sein, bevor der Dialog des Systems die Seite anhält.
    setTimeout(function () {
      if (bogen !== x) return;
      window.addEventListener("afterprint", druckbogenWeg);
      Verbindung.drucken({ breiteMm: x.breiteMm, hoeheMm: x.hoeheMm }).catch(druckbogenWeg);
    }, hinweis ? 400 : 0);
  }
  function drucken(d) {
    if (d.druckLaeuft) return;
    d.druckLaeuft = true;
    druckbogen(d).then(function () { d.druckLaeuft = false; bogenDrucken(null); }, function (f) { d.druckLaeuft = false; if (f) B.fehlerToast(f); });
  }
  /** „Als PDF speichern“: erst sichern, dann der Druckbogen; die Hülle schreibt die Datei. Kann das System nicht
   *  direkt speichern (dialog: true, macOS und Browser), führt der Druckdialog zum PDF. */
  function pdfSpeichern(d) {
    if (d.druckLaeuft) return;
    d.druckLaeuft = true;
    P.textSichern(d.id).then(function () { return druckbogen(d); }).then(function (x) {
      return Verbindung.werkstatt("werkstatt_text_pdf", { id: d.id, breiteMm: x.breiteMm, hoeheMm: x.hoeheMm });
    }).then(function (r) {
      d.druckLaeuft = false;
      if (r && r.gespeichert) { druckbogenWeg(); B.toast(t("band.gespeichertAls", { x: String(r.gespeichert).split(/[\\/]/).pop() })); }
      else if (r && r.dialog) bogenDrucken(t("band.pdfDialog"));
      else druckbogenWeg();
    }, function (f) {
      d.druckLaeuft = false; druckbogenWeg();
      if (f) nurProgramm(f);
    });
  }
  /* Druckt jemand über das Menü des Browsers, entsteht der Bogen im letzten Augenblick aus dem gezeigten
   * Drucklayout; ein Bogen eines Texts, der nicht mehr offen ist, geht vorher weg. */
  window.addEventListener("beforeprint", function () {
    var d = imEditor();
    if (bogen && bogen.d !== d) druckbogenWeg();
    if (bogen || !d || fliessend(d)) return;
    bogen = druckbogenBauen(d);
    if (bogen) window.addEventListener("afterprint", druckbogenWeg);
  });

  // ------------------------------------------------------------ Word, Wörter, Ansicht
  /** Word und PDF gibt es nur im Programmfenster: Im Browser sagt es ein Satz, alles andere ist ein Fehler. */
  function nurProgramm(f) { if (f && f.code === "nicht_verfuegbar") B.toast(t("band.nurProgramm"), null, true); else B.fehlerToast(f); }
  /** Die Wörter des Texts für die Statusleiste (Titel, Text und die übrigen Felder der Blöcke). */
  var WORT = /[\p{L}\p{N}]+(?:['’\-][\p{L}\p{N}]+)*/gu, woerterJe = new WeakMap();
  /* Auch die Einträge zählen (Fragen, Kennzahlen, Stimmen …), dieselben Felder wie im Kern (woerter_zaehlen in texte.rs). */
  var EINTRAG_TEXTE = ["titel", "text", "frage", "antwort", "wert", "zeit", "zitat", "name", "rolle", "preis"];
  function eintragsTexte(l) {
    return (l || []).reduce(function (aus, e) { return aus.concat(EINTRAG_TEXTE.map(function (k) { return e[k]; }), e.punkte || [], (e.knopf || {}).beschriftung); }, []);
  }
  function woerterZaehlen(d) {
    function z(l) { return l.reduce(function (n, s) { return n + (typeof s === "string" && s ? (s.match(WORT) || []).length : 0); }, 0); }
    // „Ohne Titel“ ist kein geschriebenes Wort: Ein neuer Text beginnt bei null.
    return d.bloecke.reduce(function (n, b) {
      // Gezählt wird nur, was sich geändert hat.
      var dt = b.daten || {}, l = [b.text, dt.von, dt.rechts, dt.mitte, dt.titel].concat(eintragsTexte(dt.eintraege)), x = woerterJe.get(b);
      if (!x || l.length !== x.l.length || l.some(function (s, i) { return s !== x.l[i]; })) woerterJe.set(b, x = { l: l, n: z(l) });
      return n + x.n;
    }, d.titel !== t("texte.ohneTitel") ? z([d.titel]) : 0);
  }
  /** „Als Word speichern“: erst sichern, dann setzt der Kern das Dokument (werkstatt_text_speichern_als).
   *  Das PDF entsteht nicht mehr dort, sondern aus dem Druckbogen (pdfSpeichern). */
  function wordSpeichern(d) {
    var s = seiteEin(d);
    P.textSichern(d.id).then(function () {
      return Verbindung.werkstatt("werkstatt_text_speichern_als", { id: d.id, format: "docx", seite: { format: s.format, ausrichtung: s.ausrichtung, raender: s.raender, seitenzahlen: s.seitenzahlen } });
    }).then(function (r) {
      if (r && r.gespeichert) B.toast(t("band.gespeichertAls", { x: String(r.gespeichert).split(/[\\/]/).pop() }));
    }, nurProgramm);
  }
  /** „Dokument öffnen“: Es wird ein neuer Text (dokumente.js). */
  function dokumentOeffnen() { P.dokumente.waehlen().then(null, nurProgramm); }
  /** Ansicht: Weblayout (Fließtext) oder Drucklayout (Seiten); auf dem Handy immer Fließtext. */
  function ansichtSetzen(d, a) { d.ansicht = a; d.zoom = null; P.editor.merken("ansicht", a); P.planen(); }
  function seitenAnsicht(d) {
    if (handy() || ohneDruck(d) || webVorschauAn(d)) return null;
    return B.umschalter([["fliessend", "text-align-left"], ["einzeln", "file"]].map(function (x) {
      return { titel: t("band." + { fliessend: "web", einzeln: "druck" }[x[0]]), icon: x[1], k: "text-ansicht-" + x[0], an: d.ansicht === x[0], onClick: function () { ansichtSetzen(d, x[0]); } };
    }), t("editor.seitenansicht"), { class: "pb-umschalter ta-seitenansicht" });
  }
  /** Kontextspalte des Manuskripts: die Gliederung aus den Überschriften. */
  function kontext(d) {
    var l = [];
    d.bloecke.forEach(function (b, i) { if (b.art === "ueberschrift" && hEbene(b) <= d.tiefe && b.text.trim()) l.push({ b: b, seite: d.lage && d.lage[b.id] ? d.lage[b.id][0] + 1 : null }); });
    return h("div", { class: "ta-gliederung", "data-k": "text-gliederung" },
      h("label", { class: "ta-gliederung-tiefe" }, t("editor.bisEbene"),
        h("select", { class: "input", "data-k": "text-gliederung-tiefe", value: String(d.tiefe), onChange: function (e) { d.tiefe = +e.target.value; P.editor.merken("tiefe", String(d.tiefe)); P.planen(); } },
          [1, 2, 3, 4].map(function (n) { return h("option", { value: n, selected: n === d.tiefe || null }, "H" + n); }))),
      h("p", { class: "ta-panel-leise" }, t("editor.gliederungText")),
      l.length ? h("nav", { "aria-label": t("editor.gliederung") }, h("ol", { class: "ta-gliederung-liste" }, l.map(function (x) {
        return h("li", { style: "--ebene:" + (hEbene(x.b) - 1) }, h("button", { type: "button", "data-k": "text-gliederung-" + x.b.id,
          onClick: function () { fokussieren(d, x.b.id, x.b.id + ":t", 0, true); } },
          h("span", { class: "ta-gliederung-text" }, x.b.text), fliessend(d) || !x.seite ? null : h("span", { class: "ta-gliederung-seite", "aria-label": t("text.seite", { n: x.seite }) }, x.seite)));
      }))) : B.hinweis({ icon: "list", text: t("editor.gliederungLeer") }));
  }

  // ------------------------------------------------------------ Fenster „Versionen“
  /** Die Versionen (ansehen, wiederherstellen) und der ganze Verlauf des Texts (textstatus.js). */
  function verlaufFenster(d) {
    // Schließen gibt den Fokus an „Mehr“, auch wenn zuvor eine Version offen war.
    return B.dialog({ titel: t("text.versionen"), icon: "clock-counter-clockwise", breite: "760px", k: "text-verlauf-fenster",
      onSchliessen: function () { B.schliessen(); B.fokus("text-band-mehr"); },
      inhalt: [P.textstatus.kopfzeile(d.kopf), versionenAnsicht(d),
        h("div", { class: "ta-ang-knoepfe" }, B.aktionKnopf({ icon: "list-bullets", text: t("ts.verlaufGanz"), k: "text-herkunft-verlauf", onClick: function () {
          B.schliessen(); P.textstatus.verlaufFensterOeffnen(Object.assign({}, d.kopf, { id: d.id, titel: d.titel }), "text-band-mehr");
        } }, "btn-ghost pb-umrandet"))] });
  }
  function versionenAnsicht(d) {
    var e = B.daten("text-versionen:" + d.id, "text_versionen", befehlArg(d));
    return h("div", { class: "text-tabellen" }, h("p", { class: "ta-satz" }, t("text.versionenIntro")),
      B.jeNach(e, t("text.versionen"), function (l) {
        return B.tabelle({ name: t("text.versionen"), k: "text-versionen",
          spalten: [{ id: "rev", titel: t("textSeite.spRevision") }, { id: "zeit", titel: t("textSeite.spGespeichert") }, { id: "titel", titel: t("textSeite.spTitel"), prio: 2 }, { id: "woerter", titel: t("textSeite.spWoerter"), rechts: true, prio: 3 }],
          zeilen: l.map(function (v) {
            var aktuell = v.revision === d.revision;
            return { id: "r" + v.revision, k: "text-version-" + v.revision, aktuell: aktuell, attr: { class: "ta-version" },
              zellen: { rev: B.zelle("clock-counter-clockwise", t("text.rev", { n: v.revision }), aktuell ? t("text.aktuell") : null), zeit: P.zeit(v.gespeichert, "kurz"), titel: v.titel || t("text.titelLos"), woerter: P.zahl(v.woerter || 0) },
              aktion: { icon: "eye", text: t("text.ansehen"), onClick: B.umschalten("tversion:" + v.revision), k: "text-version-ansehen-" + v.revision, titel: t("text.ansehen") + ": " + t("text.rev", { n: v.revision }) } };
          }),
          leer: B.leer({ icon: "clock-counter-clockwise", text: t("text.versionenLeer") }) });
      }));
  }

  function versionFenster(d, rev) {
    var e = B.daten("text-version:" + d.id + ":" + rev, "text_version_lesen", befehlArg(d, { revision: rev }));
    var aktuell = rev === d.revision;
    return B.dialog({
      titel: t("text.rev", { n: rev }), icon: "clock-counter-clockwise", breite: "760px",
      // Schließen führt zurück in die Liste, der Fokus zu „Ansehen“ dieser Version, auch
      // wenn die Liste erst nach einem Moment wieder steht (P.fokusZurueck wartet auf den Knopf).
      onSchliessen: function () { P.setze({ offen: "tverlauf" }); P.fokusZurueck("text-version-ansehen-" + rev); },
      aktionen: aktuell ? null : B.knopf({ icon: "arrow-counter-clockwise", text: t("text.wiederherstellen"), aus: !(e && e.status === "ok"), onClick: function () {
        sichern(d); d.titel = e.wert.titel || d.titel; d.bloecke = klon(e.wert.bloecke || []); if (Array.isArray(e.wert.angaben)) d.angaben = klon(e.wert.angaben); B.schliessen(); geaendert(d); speichern(d);
        B.toast(t("text.wiederhergestellt", { n: rev })); P.navigiere("text", d.id);
      } }),
      inhalt: B.jeNach(e, t("text.versionen"), function (v) { return h("div", { class: "text-version-lese", lang: textSprache(d) }, lesefassung(d, v.titel, v.bloecke || [], 15)); })
    });
  }

  /** Nur-Lese-Darstellung (Versionen, Vorschau). */
  function lesefassung(d, titel, bloecke, gr) {
    var n = 0;
    return h("div", { style: "display:flex;flex-direction:column;gap:" + Math.round(gr * 0.9) + "px" },
      titel ? h("h1", { style: "font-size:" + Math.round(gr * 2.2) + "px;line-height:1.08;margin:0" }, titel) : null,
      bloecke.map(function (b) {
        var dt = b.daten || {}, st = "margin:0;font-size:" + gr + "px;line-height:1.65;" + ausrichtStil(b);
        if (b.art === "liste" && dt.nummeriert) n++; else n = 0;
        if (b.art === "ueberschrift") return h("h" + hEbene(b), { style: "margin:" + Math.round(gr * 0.8) + "px 0 0;font-size:" + Math.round(gr * ({ 1: 1.8, 2: 1.45, 3: 1.15, 4: 1.05 }[hEbene(b)])) + "px" }, b.text);
        if (b.art === "zitat") return h("figure", { style: "margin:0;display:flex;flex-direction:column;gap:4px" }, h("blockquote", { style: st + ";font-style:italic;padding-left:24px;border-left:2px solid var(--color-accent-300);color:var(--color-neutral-800)" }, b.text),
          dt.von ? h("figcaption", { style: "padding-left:26px;font-size:" + (gr - 3) + "px;color:var(--color-neutral-700)" }, dt.von) : null);
        if (b.art === "galerie") return P.bl.galerie({ block: { id: b.id, daten: klon(dt) }, quelle: "bibliothek", aus: true, aendern: function () {} });
        if (b.art === "einbettung") return P.bl.einbettung({ block: { id: b.id, daten: klon(dt) }, aus: true, aendern: function () {} });
        if (b.art === "liste") return h("p", { style: st + ";display:grid;grid-template-columns:20px minmax(0,1fr)" }, h("span", { style: "color:var(--color-accent-700)" }, dt.nummeriert ? n + "." : "•"), h("span", null, b.text));
        if (b.art === "infokasten") return h("div", { style: st + ";background:var(--color-accent-100);border-radius:var(--radius-md);padding:12px 16px;color:var(--color-accent-900)" }, b.text);
        if (b.art === "umbruch") return h("hr", { style: "border:0;border-top:1px dashed var(--color-neutral-400);margin:8px 0;width:100%" });
        if (b.art === "schritte") return h("ol", { style: st + ";padding-left:1.4em" }, String(b.text).split("\n").map(function (z) { return h("li", null, z); }));
        if (b.art === "tabelle") return h("table", { style: "border-collapse:collapse;font-size:" + (gr - 1) + "px;border-top:1.5px solid var(--color-text);border-bottom:1.5px solid var(--color-text)" }, zellen(b).map(function (r, ri) { return h("tr", null, r.map(function (c) { return h(ri ? "td" : "th", { style: "text-align:left;padding:7px 8px;border-bottom:1px solid var(--color-neutral-300)" }, c); })); }));
        if (b.art === "spalten") return h("div", { style: "display:grid;grid-template-columns:repeat(" + (dt.spalten === 3 ? 3 : 2) + ",1fr);gap:24px" }, h("p", { style: st }, b.text), dt.spalten === 3 ? h("p", { style: st }, dt.mitte || "") : null, h("p", { style: st }, dt.rechts || ""));
        if (b.art === "abbildung" || b.art === "bild_text") {
          var hoehe = b.art === "abbildung" ? 230 : 170;
          var bild = bildVorschau(d, dt, BILD_HOEHE) || bildFlaeche(hoehe, t("textBedienung.bild"));
          if (b.art !== "abbildung") return h("div", { class: "ta-zweier" },
            dt.bildseite === "rechts" ? [h("p", { style: st }, b.text), bild] : [bild, h("p", { style: st }, b.text)]);
          return h("figure", { class: "ta-bildblock", style: "margin:0" }, bild,
            b.text ? h("figcaption", { class: "ta-unterschrift" }, b.text) : null);
        }
        if (["aufmacher", "aufruf", "abschnitt", "textliste", "kontaktformular"].indexOf(b.art) >= 0) return h("div", { style: "display:flex;flex-direction:column;gap:6px" },
          dt.titel ? h("h2", { style: "margin:0;font-size:" + Math.round(gr * 1.45) + "px" }, dt.titel) : null, b.text ? h("p", { style: st }, b.text) : null,
          dt.cta ? h("span", { class: "btn btn-secondary", style: "align-self:flex-start" }, dt.cta) : null);
        return h("p", { style: st }, b.text);
      }));
  }

  function konfliktFenster(d) {
    return B.dialog({
      titel: t("text.konfliktTitel"), icon: "warning", breite: "560px", onSchliessen: function () { d.konfliktZu = true; P.planen(); },
      inhalt: [
        h("p", { style: "margin:0;font-size:16px;line-height:1.55;text-wrap:pretty" }, t("text.konfliktText", { rev: d.konflikt.rev != null ? d.konflikt.rev : "?" })),
        h("p", { style: "margin:0;font-size:14px;line-height:1.5;color:var(--color-neutral-800)" }, t("text.konfliktTipp")),
        h("div", { style: "display:flex;gap:8px;flex-wrap:wrap;justify-content:flex-end" },
          h("button", { class: "btn btn-ghost", type: "button", onClick: function () { d.konfliktZu = true; P.planen(); } }, t("text.spaeter")),
          h("button", { class: "btn btn-secondary", type: "button", onClick: function () { B.kopieren(alsText(d), t("text.kopiert")); } }, icon("copy"), t("text.konfliktKopieren")),
          h("button", { class: "btn btn-primary", type: "button", "data-autofokus": "1", onClick: function () { konfliktLaden(d); } }, icon("arrow-clockwise"), t("text.konfliktLaden")))
      ]
    });
  }

  // ------------------------------------------------------------ Seite
  function modusJetzt() { return P.leistenModus ? P.leistenModus() : "desktop"; }
  /** Beim Betreten eines Texts: ihn laden. */
  function ladenFuer(weg, neu) {
    var w = wegTeile(weg);
    if (!w.id) return;
    var d = D(w.id);
    if (neu || d.status !== "ok" || (P.textUmbenennung && P.textUmbenennung(w.id))) laden(w.id);
    d.zu = false;
  }

  /** Ohne Seitenkopf: Den Titel und den Stand auf der Website zeigt die Kopfzeile (krumen), alle
   *  Werkzeuge stehen in der Werkzeugleiste. */
  function kopf(d) {
    return { titel: d.titel || t("text.titelLos"), ohneKopf: true };
  }
  /* Ruhiger Start: Beide Seitenleisten sind zu, bis man sie aufklappt. Die rechte merkt sich der Rahmen je
   * Gerät (B.seite, rechts.offen). Die Navigation links gehört allen Seiten: Der Editor klappt sie nur für
   * sich zu und stellt sie beim Verlassen zurück; wer sie hier einmal aufklappt, bekommt sie danach auch im
   * Editor so, wie sie sonst steht (publisher.leisteZu). */
  var naviRuhig = false;
  function naviZuklappen() {
    if (P.zustand.leisteZu || P.editor.merkLesen("navi", "") === "gewaehlt") return;
    naviRuhig = true; P.zustand.leisteZu = true;
  }
  function naviZurueck() { if (naviRuhig) { naviRuhig = false; P.zustand.leisteZu = false; } }
  function naviPruefen() { if (naviRuhig && !P.zustand.leisteZu) { naviRuhig = false; P.editor.merken("navi", "gewaehlt"); } }

  /** Der Stand in der Kopfzeile und die Zeile unter dem Titel öffnen „Veröffentlichung“ in der rechten Seitenleiste. */
  function ortZeigen() {
    P.editor.merken("angaben.ort", "auf");
    B.kontextOeffnen("text");
    P.danach(function () {
      var k = document.querySelector('[data-k="text-ang-ort-klappe"]');
      if (k) { k.scrollIntoView({ block: "nearest" }); k.focus({ preventScroll: true }); }
    });
  }
  // ------------------------------------------------------------ Lesemodus (ab 1.0.0)
  /* Wie in Word (hier „Mehr › Lesemodus“): nur der Text, ohne Werkzeugleiste, Seitenleisten, Statusleiste
   * und Bausteinknöpfe, in einer ruhigen Spalte von etwa 70 Zeichen je Zeile. Schriftgröße und Seitenfarbe (Weiß,
   * Sepia, Dunkel) merkt sich das Gerät. Bearbeitet wird nicht; Esc oder „Lesemodus beenden“ führt
   * zurück in den Editor, der Text bleibt dabei unverändert offen. */
  var LESE_STUFEN = [1, 1.15, 1.3, 1.5, 1.75, 2], LESE_FARBEN = ["weiss", "sepia", "dunkel"];
  function leseStufe() { var i = +P.editor.merkLesen("leseStufe", "2"); return i >= 0 && i < LESE_STUFEN.length ? Math.floor(i) : 2; }
  function leseFarbe() { var f = P.editor.merkLesen("leseFarbe", "weiss"); return LESE_FARBEN.indexOf(f) >= 0 ? f : "weiss"; }
  function lesemodus(an) {
    P.setze({ lesen: an, fokus: an, offen: null });
    // Ohne Rollen: Sonst stünde der Titel gleich unter der Leiste statt mit seinem Abstand darüber.
    if (an) P.danach(function () { var x = document.querySelector('[data-k="text-lese-spalte"]'); if (x) x.focus({ preventScroll: true }); }, true); else B.fokus("text-band-mehr");
  }
  function leseansicht(d) {
    var i = leseStufe(), z = LESE_STUFEN[i], farbe = leseFarbe(), nr = nummern(d), w = woerterZaehlen(d);
    function stufe(n) { return function () { P.editor.merken("leseStufe", String(n)); P.planen(); }; }
    var leiste = h("div", { class: "ta-lese-leiste", role: "toolbar", "aria-label": t("band.lesen") },
      h("span", { class: "ta-lese-dauer", "data-k": "text-lese-dauer" }, t("band.leseDauer").replace("{w}", w.toLocaleString(P.sprache())).replace("{n}", String(Math.max(1, Math.round(w / 200))))),
      h("div", { class: "ta-lese-werkzeuge" },
        B.werkzeug({ text: "A−", titel: t("band.kleiner"), aria: t("band.kleiner"), k: "text-lese-kleiner", aus: i === 0, onClick: stufe(i - 1) }),
        B.werkzeug({ text: "A+", titel: t("band.groesser"), aria: t("band.groesser"), k: "text-lese-groesser", aus: i === LESE_STUFEN.length - 1, onClick: stufe(i + 1) }),
        B.umschalter(LESE_FARBEN.map(function (f) {
          return { text: t("band.f" + f.charAt(0).toUpperCase() + f.slice(1)), k: "text-lese-farbe-" + f, an: farbe === f, onClick: function () { P.editor.merken("leseFarbe", f); P.planen(); } };
        }), t("band.seitenfarbe")),
        h("button", { type: "button", class: "btn btn-ghost pb-umrandet", "data-k": "text-lese-aus", onClick: function () { lesemodus(false); } }, icon("x"), t("band.lesenAus"))));
    // Die Blöcke wie im Blatt, nur ohne Knöpfe; die Größe skaliert die ganze Spalte (zoom), so bleibt
    // die Zeile bei jeder Stufe etwa 70 Zeichen lang, auf schmalen Fenstern so breit wie das Fenster.
    var spalte = h("article", { class: "ta-lese-spalte", tabindex: "-1", "data-k": "text-lese-spalte", lang: textSprache(d), "aria-label": d.titel || t("text.titelLos"),
        style: "zoom:" + z + ";max-width:min(540px, calc((100vw - 48px) / " + z + "))" },
      h("h1", { class: "ta-titel" }, d.titel || t("text.titelLos")),
      d.bloecke.map(function (b, k) { return zeile(d, b, k, true, nr[k]); }));
    return h("div", { class: "ta-lese", "data-k": "text-lesemodus" }, leiste, spalte);
  }
  /** Was der Editor zu B.seite beiträgt: Werkzeugleiste und Blatt, rechts die Angaben, unten der Stand. */
  function teil(d) {
    var vorne = d.konflikt && d.konfliktZu ? B.hinweis({ icon: "warning-circle", art: "warnung", text: t("text.konfliktS"), link: { text: t("text.loesen"), onClick: function () { d.konfliktZu = false; P.planen(); }, symbol: false }, k: "text-konflikt" }) : null;
    var ed = editor(d);
    return {
      scroll: "text", randlos: true,
      rechts: { leiste: true, offen: false, name: t("ang.leiste"), k: "text-angaben-spalte",
        kopf: function (form) { return form === "offen" ? h("h2", { class: "ta-ang-kopf" }, t("ang.leiste")) : null; },
        inhalt: function () { return angabenFeld(d); } },
      status: { links: [ed.seiten, ed.woerter], rechts: [seitenAnsicht(d), ed.zoom, speicherAktionen(d)] },
      inhalt: [vorne, handy() ? null : werkzeugleiste(d), ed.knoten]
    };
  }
  var kern = { TEXTARTIG: TEXTARTIG, feld: function (key) { return reg[key]; }, index: index, punkt: punkt, versatz: versatz, auswahlLesen: auswahlLesen, auswahlSetzen: auswahlSetzen,
    klon: klon, neueId: neueId, neuerBlock: neuerBlock, ersteTaste: ersteTaste, quelleBewahren: quelleBewahren, blattAngleichen: blattAngleichen,
    sichern: sichern, rueckgaengig: rueckgaengig, geaendert: nachEingabe, fokussieren: fokussieren, wandern: wandern, springen: springen, blockOhneFeld: blockOhneFeld, kuerzel: kuerzel,
    imEditor: function () { var d = imEditor(); return d && d.status === "ok" && !webVorschauAn(d) ? d : null; },
    zeile: zeile, nummern: nummern, textSprache: textSprache,
    fliessend: fliessend, flussMass: flussMass, seiteVon: seiteVon, spaeterZeichnen: spaeterZeichnen };
  P.bereich.anbinden(kern); P.ablage.anbinden(kern); P.gestalten.anbinden(kern);
  // Wege der früheren Teile (bis Etappe 2d eigene Seiten) führen in den Editor.
  var ALTE_TEILE = ["einordnung", "versionen", "veroeffentlichen", "einstellungen"];

  P.seite("text", {
    fokusFaehig: true,
    // Der Weg zur Seite: „Alle Texte“ (aus dem Register), dahinter Titel und Stand; im Editor ohne Zusatz.
    krumen: function (weg) {
      var w = wegTeile(weg), d = dok[w.id];
      if (!d || d.status !== "ok") return [];
      return [{ text: d.titel || t("text.titelLos"), ziel: ["text", w.id], nach: P.websiteAn() ? P.textstatus.marke(d, { k: "text-website-stand", onClick: ortZeigen }) : null }];
    },
    umleiten: function (weg) { var w = wegTeile(weg); return w.id && ALTE_TEILE.indexOf(w.rest[0]) >= 0 ? ["text", w.id] : null; },
    betreten: function (weg) {
      P.zustand.fokus = false; P.zustand.lesen = false;
      var w = wegTeile(weg);
      if (!w.id) return;
      // Ein Sprung zur selben Stelle (Suche) gilt bei jedem Betreten neu.
      if (dok[w.id]) dok[w.id].stelleWeg = null;
      if (dok[w.id]) dok[w.id].vorschau = false;
      naviZuklappen();
      ladenFuer(weg, true);
    },
    wechsel: function (weg) { naviZuklappen(); ladenFuer(weg, false); },
    bau: function (weg, z) {
      reg = {};
      clearTimeout(ruheUhr); // Dieses Zeichnen zeigt schon alles.
      naviPruefen();
      var w = wegTeile(weg), id = w.id;
      if (!id) { setTimeout(function () { P.navigiere("texte"); }, 0); return B.laden(); }
      var d = D(id);

      // Fokus und Auswahl des bearbeiteten Felds über den Neuaufbau retten
      var akt = document.activeElement, merk = null;
      if (!d.fokusZiel && akt && akt._key && akt._d === d) merk = { el: akt, sel: auswahlLesen(akt) };

      if (d.umbenennung || d.status === "laedt") return B.seite({ titel: t("text.laedt"), scroll: "text", attr: { class: "ta-seite" }, inhalt: B.laden(t("text.laedt")) });
      // Ab 0.19.0: Ein Text im Papierkorb (404 mit details.papierkorb) lässt sich hier wiederherstellen.
      if (d.status === "fehler" && d.fehler && d.fehler.details && d.fehler.details.papierkorb && P.textePapierkorb) {
        return B.seite({ titel: t("pk.titel"), icon: "trash", scroll: "text", attr: { class: "ta-seite" }, inhalt: P.textePapierkorb.imKorb(id, function () {
          delete dok[id];
          ladenFuer(weg, true); P.planen();
        }) });
      }
      if (d.status !== "ok" && d.fehler && d.fehler.code === "nicht_gefunden") {
        return B.seite({ titel: t("r.texte"), scroll: "text", attr: { class: "ta-seite" }, inhalt: B.leer({ icon: "file-text", titel: t("text.nichtGefunden"), text: t("text.nichtGefundenText"), k: "text-fehlt",
          primaer: { icon: "arrow-left", text: t("text.zuDenTexten"), href: P.adresse("texte") } }) });
      }
      if (d.status !== "ok") {
        return B.seite({ titel: t("r.texte"), scroll: "text", attr: { class: "ta-seite" }, inhalt: [
          d.status === "fehlt" ? B.nichtAngebunden(t("r.texte")) : B.fehler(d.fehler),
          h("div", { "data-align": "start" }, h("a", { class: "btn btn-ghost pb-umrandet", href: P.adresse("texte") }, icon("arrow-left"), t("text.zuDenTexten")))] });
      }
      // Der Baum zeigt den Titel (P.offeneTexte, rahmen.js).
      if (P.offeneTexte) P.offeneTexte.titel(id, d.titel || "");

      // Ab 1.0.0: der Lesemodus statt des Editors.
      if (z.lesen) return h("div", { class: "ta-huelle" }, B.seite({ titel: d.titel || t("text.titelLos"), ohneKopf: true, scroll: "text", randlos: true,
        attr: { class: "ta-seite", "data-bereich": "schreiben", "data-fokus": "1" }, inhaltAttr: { class: "ta-lese-flaeche", "data-lese-farbe": leseFarbe() }, inhalt: leseansicht(d) }));

      // Ab 0.21.0: /admin/text/<id>/stelle/<block> führt zu einem Block (Suche).
      if (w.rest[0] === "stelle" && w.rest[1]) stelleAnspringen(d, w);
      else if (d.stelle) { d.stelle = null; d.stelleWeg = null; }

      var o = z.offen, modal = null;
      if (o === "tverlauf") modal = verlaufFenster(d);
      else if (o && String(o).indexOf("tversion:") === 0) modal = versionFenster(d, +String(o).slice(9));
      else if (o === "tseite" && !ohneDruck(d)) modal = seiteFenster(d);
      else if (o === GALERIE) modal = galerieFenster(d);
      else if (o === "tgestalten") modal = P.gestalten.fenster(d);

      P.danach(function () {
        var ziel = d.fokusZiel;
        if (ziel) {
          var n = reg[ziel.key];
          if (n) {
            d.fokusZiel = null;
            n.focus({ preventScroll: true });
            auswahlSetzen(n, ziel.pos, ziel.ende == null ? ziel.pos : ziel.ende);
            var r = n.getBoundingClientRect(), f = document.querySelector("[data-flaeche]");
            if (f) { var fr = f.getBoundingClientRect(); if (r.top < fr.top || r.bottom > fr.bottom) n.scrollIntoView({ block: "nearest" }); }
          } else if ((ziel.versuche = (ziel.versuche || 0) + 1) > 3) d.fokusZiel = null;
        } else if (merk && merk.el.isConnected && document.activeElement !== merk.el && !z.offen) {
          merk.el.focus({ preventScroll: true });
          if (merk.sel) auswahlSetzen(merk.el, merk.sel.a, merk.sel.e, merk.sel.notiz);
        }
        P.bereich.nachBau(d);
      });

      var seite = B.seite(Object.assign(kopf(d), teil(d), {
        attr: { class: "ta-seite", "data-bereich": "schreiben", "data-fokus": z.fokus ? "1" : null },
        inhaltAttr: { class: "ta-inhalt", "data-editor-panel": "1" }
      }));
      return h("div", { class: "ta-huelle" },
        seite, modal,
        schnellListe(d),
        d.konflikt && !d.konfliktZu ? konfliktFenster(d) : null,
        P.textstatus.fenster(),
        P.schutz ? P.schutz.fenster(d) : null,
        P.bl.bildwahl(),
        P.inline.fenster());
    }
  });
})();
