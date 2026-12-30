/* Publisher: Navigationsregister (ab 0.25.0, docs/ENTWURF-0.25.0.md E1 bis E5, E13).
 *
 * Eine Datei beschreibt jeden Ort des Backends. Aus ihr entstehen Seitenleiste, Brotkrumen, Seitentitel,
 * Browser-Tab, Reiter im Seitenkopf, die Suche (Strg + K) und die Wege (Adressen) der Seiten. Seiten melden sich weiter mit P.seite(name, …) an; welcher
 * Adresse ihr Name entspricht, steht hier in WEGE (kern.js, P.wege).
 *
 * Ein Knoten: {
 *   id          eindeutig im Register; Kennung der Seitenleiste data-k="nav-<id>"
 *   titel       Textschlüssel (Bereich "nav") oder Funktion → Text
 *   icon        Name im Symbolsatz (gemeinsam/symbole.js)
 *   route       [Seite, Teil …] wie für P.adresse; ohne route führt der Knoten zu standardKind
 *   eltern      id des übergeordneten Knotens (Brotkrumen), null für Wurzeln
 *   aliasse     Textschlüssel mit alten und anderen Begriffen, durch Komma getrennt (Suche)
 *   standardKind id des Kinds, zu dem ein Klick aufs Label führt (sonst das erste sichtbare)
 *   sichtbar    Funktion → bool (etwa: der Briefkasten erst mit einem Kontaktformular)
 *   reiter      [{id, titel, route, sichtbar?}] oder Funktion → […]: Unteransichten als Reiter im Seitenkopf
 *   passt       Funktion (weg) → Zahl: eigener Vergleich mit dem Weg (0 = nein, größer = genauer)
 *   auch        [Seite …]: gilt auch auf diesen Seiten (Objekte unter einer Liste, etwa „text“ unter Alle Texte)
 *   versteckt   true: Ziel im Register (Brotkrumen, Suche), aber kein Eintrag der Seitenleiste
 *   fenster     true: Das Ziel öffnet ein Fenster auf einer anderen Seite (Kategorien in Alle Texte)
 *   ausserhalb  true: außerhalb der Liste der Seitenleiste (Papierkorb, Einstellungen und Hilfe im Fuß,
 *               die Abschnitte der Einstellungen, die Rechtstexte): eigene Wurzeln ohne Brotkrumen
 *   zahl        Funktion → Zahl: ein Zähler am Eintrag der Seitenleiste (Briefkasten: ungelesene Briefe);
 *               zahlText: Textschlüssel mit {n} für Vorlesende
 * }
 *
 * Schnittstelle (die Seitenpakete bauen darauf):
 *   P.nav.knoten(id)            Knoten oder null
 *   P.nav.sichtbar(k)           ob der Knoten in diesem Stand da ist
 *   P.nav.text(k), P.nav.icon(k)
 *   P.nav.zahl(k)               {n, text} des Zählers oder null (ohne Zähler oder bei 0)
 *   P.nav.kinder(id)            sichtbare Kinder (ohne versteckte)
 *   P.nav.ziel(k)               Knoten, zu dem k führt (seine Route, sonst die Standardseite)
 *   P.nav.href(k)               Adresse dazu
 *   P.nav.leiste()              Bereiche der Seitenleiste: [Knoten mit .kinder] (höchstens zwei Ebenen)
 *   P.nav.stand(weg?)           {aktiv, reiter, kette: [Knoten], segmente: [{text, href, attr, k, nach, icon}],
 *                               eltern, titel, name, tab}: `segmente` ist der Weg vom Bereich bis zur Seite selbst,
 *                               `eltern` davon nur, was über ihr steht (die Brotkrumen, siehe elternVon)
 *   P.nav.reiter(weg?)          Reiter des aktiven Orts: [{id, text, href, an, k}] (Seitenkopf, B.seite)
 *   P.nav.titel()               Seitentitel = letztes Segment des Wegs; leer, solange eine Seite unter einer
 *                               Liste (`auch`) ihr Objekt noch nicht nennt (ein Text, der geladen wird)
 *   P.nav.suchziele()           [{id, text, pfad, icon, ziel, begriffe}] für die Suche
 *   P.nav.alle()                alle sichtbaren Knoten mit Adresse (Hilfe, Tests)
 *   P.setzeObjekt({titel, liste?, ziel?, icon?})  eine Seite mit Objekt (Text, Ordner) meldet den Titel;
 *                               `liste` (id eines Knotens) steht davor, wenn sie nicht ohnehin im Pfad ist;
 *                               gilt bis zum nächsten Wegwechsel; null löscht.
 * Seiten können weiter `krumen(weg)` liefern: [{text, ziel?, attr?, knoten?, nach?, icon?}], Segmente nach dem Objekt
 * (Unteransichten, Ordnerpfad). Ein Segment mit `knoten` (id), demselben Ziel oder demselben Text wie
 * eines des Pfads entfällt; seine `attr` gehen auf jenes über (etwa Ablegen per Ziehen auf „Bibliothek“).
 * `nach` (ein Knoten, ab 1.0.0) zeigt die Kopfzeile hinter dem Titel, wo sie ihn nennt (der Stand eines Texts).
 * Jedes Glied hat ab 1.0.0 ein Symbol: das seines Knotens, sonst `icon` des Objekts oder Segments, sonst
 * OBJEKT_ICON (ein Text).
 */
(function () {
  "use strict";
  var t = P.t;

  P.texte("nav", {
    de: {
      schreibwerkstatt: "Schreibwerkstatt", texte: "Alle Texte", einordnung: "Kategorien", papierkorb: "Papierkorb",
      bibliothek: "Bibliothek",
      website: "Website", wsUebersicht: "Übersicht", wsSeiten: "Seiten", wsAussehen: "Aussehen", wsAngaben: "Angaben", wsVorschau: "Vorschau",
      wsWebspace: "Webspace", briefkasten: "Briefkasten", zahlUngelesen: "{n} ungelesen", zahlAbgleich: "Abgleich: {n} Funde",
      einstellungen: "Einstellungen", hilfe: "Hilfe", nutzungsbedingungen: "Nutzungsbedingungen", datenschutzhinweise: "Datenschutzhinweise",
      e_du: "Du und Publisher", e_sicherung: "Sicherung und Schlüssel", e_updates: "Updates", e_ueber: "Über Publisher",
      a_schreibwerkstatt: "Schreiben", a_papierkorb: "Gelöschte Texte, Gelöschte Dateien, Wiederherstellen", a_texte: "Texte, Schreiben, Verschlüsselter Beitrag, Passwortschutz, Geschützter Beitrag", a_einordnung: "Einordnung, Schlagworte",
      a_bibliothek: "Bilder, Fotos, Mediathek, Medien, Dateien, Dokumente, Filme, Videos", a_wsUebersicht: "Heute, Dashboard, Start, Stand", a_wsSeiten: "Menü, Reihenfolge, Neue Seite, Startseite, Navigation", a_wsAussehen: "Gestaltung, Design, Theme, Farben, Schriften, Google Fonts, Logo, Favicon, Kopf, Blog, Fuß, Profile", a_wsAngaben: "Einstellungen, Grunddaten, Impressum, Datenschutzerklärung, Pflichtangaben, Kontaktformular, Zugriff, Sprache",
      a_updates: "Aktualisierung, Neue Fassung, Version, Upgrade", a_wsWebspace: "SFTP, Hoster, Hochladen, Server, Selbstprüfung", a_briefkasten: "Nachrichten, Kontaktformular, Briefe, Post",
      a_du: "Werkstatt, Ordner von Publisher, Sprache, Anrede, Name, Websites, Website wechseln, Neue Website, Website entfernen, Hintergrund, Infobereich", a_sicherung: "Sicherungen, Backup, Wiederherstellungsschlüssel, Wiederherstellen, Zurücksetzen, Ordner für Sicherungen", a_ueber: "Fassung, Version, Diagnose, Diagnosebericht, System, Protokoll, Audit"
    },
    en: {
      schreibwerkstatt: "Writing workshop", texte: "All texts", einordnung: "Categories", papierkorb: "Bin",
      bibliothek: "Library",
      website: "Website", wsUebersicht: "Overview", wsSeiten: "Pages", wsAussehen: "Appearance", wsAngaben: "Details", wsVorschau: "Preview",
      wsWebspace: "Web space", briefkasten: "Mailbox", zahlUngelesen: "{n} unread", zahlAbgleich: "Integrity check: {n} findings",
      einstellungen: "Settings", hilfe: "Help", nutzungsbedingungen: "Terms of use", datenschutzhinweise: "Privacy notice",
      e_du: "You and Publisher", e_sicherung: "Backup and key", e_updates: "Updates", e_ueber: "About Publisher",
      a_schreibwerkstatt: "Writing", a_papierkorb: "Trash, Deleted texts, Deleted files, Restore", a_texte: "Texts, Writing, Encrypted post, Password protection, Protected post", a_einordnung: "Classification, Tags",
      a_bibliothek: "Images, Photos, Media library, Media, Files, Documents, Films, Videos", a_wsUebersicht: "Today, Dashboard, Home, Status", a_wsSeiten: "Menu, Order, New page, Home page, Navigation", a_wsAussehen: "Design, Theme, Colours, Fonts, Google Fonts, Logo, Favicon, Header, Blog, Footer, Profiles", a_wsAngaben: "Settings, Basic data, Legal notice, Privacy policy, Contact form, Access, Language",
      a_updates: "Update, New version, Version, Upgrade", a_wsWebspace: "SFTP, Hosting, Upload, Server, Self-check", a_briefkasten: "Messages, Contact form, Letters, Mail",
      a_du: "Workshop, Publisher folder, Language, Form of address, Name, Websites, Switch website, New website, Remove website, Background, Notification area", a_sicherung: "Backups, Recovery key, Restore, Backup folder", a_ueber: "Version, Diagnostics, Diagnostic report, System, Log, Audit"
    },
    fr: {
      schreibwerkstatt: "Atelier d’écriture", texte: "Tous les textes", einordnung: "Catégories", papierkorb: "Corbeille",
      bibliothek: "Bibliothèque",
      website: "Site web", wsUebersicht: "Vue d’ensemble", wsSeiten: "Pages", wsAussehen: "Apparence", wsAngaben: "Informations", wsVorschau: "Aperçu",
      wsWebspace: "Hébergement", briefkasten: "Boîte aux lettres", zahlUngelesen: "{n} non lus", zahlAbgleich: "Contrôle d’intégrité : {n} constats",
      einstellungen: "Paramètres", hilfe: "Aide", nutzungsbedingungen: "Conditions d’utilisation", datenschutzhinweise: "Confidentialité",
      e_du: "Toi et Publisher", e_sicherung: "Sauvegarde et clé", e_updates: "Mises à jour", e_ueber: "À propos de Publisher",
      a_schreibwerkstatt: "Écrire", a_papierkorb: "Textes supprimés, Fichiers supprimés, Restaurer", a_texte: "Textes, Écrire, Article chiffré, Protection par mot de passe, Article protégé", a_einordnung: "Classement, Tags",
      a_bibliothek: "Images, Photos, Médiathèque, Médias, Fichiers, Documents, Films, Vidéos", a_wsUebersicht: "Aujourd’hui, Tableau de bord, Accueil, État", a_wsSeiten: "Menu, Ordre, Nouvelle page, Page d’accueil, Navigation", a_wsAussehen: "Mise en forme, Design, Thème, Couleurs, Polices, Google Fonts, Logo, Favicon, En-tête, Blog, Pied de page, Profils", a_wsAngaben: "Paramètres, Données de base, Mentions légales, Politique de confidentialité, Formulaire de contact, Accès, Langue",
      a_updates: "Mise à jour, Nouvelle version, Version, Updates", a_wsWebspace: "SFTP, Hébergeur, Téléverser, Serveur, Autovérification", a_briefkasten: "Messages, Formulaire de contact, Lettres, Courrier",
      a_du: "Atelier, Dossier de Publisher, Langue, Forme d’adresse, Nom, Sites web, Changer de site, Nouveau site, Retirer un site, Arrière-plan, Zone de notification", a_sicherung: "Sauvegardes, Clé de récupération, Restaurer, Dossier des sauvegardes", a_ueber: "Version, Diagnostic, Rapport de diagnostic, Système, Journal, Audit"
    },
    es: {
      schreibwerkstatt: "Taller de escritura", texte: "Todos los textos", einordnung: "Categorías", papierkorb: "Papelera",
      bibliothek: "Biblioteca",
      website: "Sitio web", wsUebersicht: "Resumen", wsSeiten: "Páginas", wsAussehen: "Apariencia", wsAngaben: "Datos", wsVorschau: "Vista previa",
      wsWebspace: "Alojamiento web", briefkasten: "Buzón", zahlUngelesen: "{n} sin leer", zahlAbgleich: "Comprobación de integridad: {n} hallazgos",
      einstellungen: "Ajustes", hilfe: "Ayuda", nutzungsbedingungen: "Condiciones de uso", datenschutzhinweise: "Privacidad",
      e_du: "Tú y Publisher", e_sicherung: "Copia y clave", e_updates: "Actualizaciones", e_ueber: "Acerca de Publisher",
      a_schreibwerkstatt: "Escribir", a_papierkorb: "Textos eliminados, Archivos eliminados, Restaurar", a_texte: "Textos, Escribir, Entrada cifrada, Protección con contraseña, Entrada protegida", a_einordnung: "Clasificación, Etiquetas",
      a_bibliothek: "Imágenes, Fotos, Mediateca, Medios, Archivos, Documentos, Películas, Vídeos", a_wsUebersicht: "Hoy, Panel, Inicio, Estado", a_wsSeiten: "Menú, Orden, Página nueva, Página de inicio, Navegación", a_wsAussehen: "Diseño, Tema, Colores, Fuentes, Google Fonts, Logotipo, Favicon, Cabecera, Blog, Pie, Perfiles", a_wsAngaben: "Ajustes, Datos básicos, Aviso legal, Política de privacidad, Formulario de contacto, Acceso, Idioma",
      a_updates: "Actualización, Nueva versión, Versión, Updates", a_wsWebspace: "SFTP, Proveedor, Subir, Servidor, Autocomprobación", a_briefkasten: "Mensajes, Formulario de contacto, Cartas, Correo",
      a_du: "Taller, Carpeta de Publisher, Idioma, Trato, Nombre, Sitios web, Cambiar de sitio, Nuevo sitio, Quitar sitio, Segundo plano, Área de notificación", a_sicherung: "Copias de seguridad, Backup, Clave de recuperación, Restaurar, Carpeta de las copias", a_ueber: "Versión, Diagnóstico, Informe de diagnóstico, Sistema, Registro, Auditoría"
    }
  });

  // ------------------------------------------------------------ Wege (Adressen der Seiten)
  /* Die Seiten behalten ihre Namen; die Adressen folgen den Räumen der Seitenleiste. Was hier nicht
   * steht, liegt unter /admin/<Seitenname> (Bibliothek, Website, Einstellungen, Hilfe …). */
  P.wege([
    { pfad: "schreibwerkstatt/texte", seite: "texte", rest: "text" },
    { pfad: "schreibwerkstatt/papierkorb", seite: "texte", teile: ["papierkorb"] },
    // Die Kategorien sind ein Fenster in Alle Texte (seiten/taxonomie.js); beide Adressen öffnen es dort.
    { pfad: "schreibwerkstatt/einordnung", seite: "taxonomie" },
    { pfad: "schreibwerkstatt/kategorien", seite: "taxonomie" }
  ]);

  // ------------------------------------------------------------ Bedingungen
  function seiteDa(name) { return function () { return !!P.seiten[name]; }; }
  function websiteAn() { return !P.websiteAn || P.websiteAn(); }
  /** Ein Reiter passt, wenn sein Weg ein Anfang des aktuellen ist. */
  function wegAnfang(route, w) {
    if (!route || route[0] !== w.name) return 0;
    for (var i = 1; i < route.length; i++) if (String((w.teile || [])[i - 1]) !== String(route[i])) return 0;
    return route.length;
  }

  // ------------------------------------------------------------ Knoten
  var KNOTEN = [
    // Die Übersicht (ab 1.0.0 eine eigene Wurzel, bis dahin Website › Übersicht): die Startseite unter
    // /admin/ und erster Eintrag der Seitenleiste (website_uebersicht.js).
    { id: "uebersicht", titel: "nav.wsUebersicht", icon: "house", route: ["website"], aliasse: "nav.a_wsUebersicht",
      passt: function (w) { return w.name === "website" && !w.teile.length ? 1 : 0; } },

    // Ein Eintrag ohne Unterpunkte: Er führt zu Alle Texte. Die Kategorien sind dort ein Fenster
    // (`fenster`: ein Ziel der Suche, aber keine Seite; seiten/taxonomie.js).
    { id: "schreibwerkstatt", titel: "nav.schreibwerkstatt", icon: "pencil-simple", standardKind: "texte", aliasse: "nav.a_schreibwerkstatt" },
    { id: "texte", eltern: "schreibwerkstatt", titel: "nav.texte", icon: "files", route: ["texte"], auch: ["text"], aliasse: "nav.a_texte", versteckt: true },
    { id: "einordnung", eltern: "schreibwerkstatt", titel: "nav.einordnung", icon: "folder-simple", route: ["taxonomie"], aliasse: "nav.a_einordnung", versteckt: true, fenster: true },

    // „Bibliothek“: eine Seite mit Ordnern für Bilder, Dokumente, Filme und andere Dateien
    // (docs/VEREINFACHUNG.md 4.9, E31; hieß bis 1.0.0 „Bilder“, das bleibt als Suchwort). Ein Ordner
    // liegt unter /admin/bibliothek/ordner/<id>.
    { id: "bibliothek", titel: "nav.bibliothek", icon: "books", route: ["bibliothek"], aliasse: "nav.a_bibliothek" },

    // Die Gruppe Website und der Briefkasten nur mit eingeschalteter Website-Funktion (P.websiteAn).
    { id: "website", titel: "nav.website", icon: "globe-simple", standardKind: "website-seiten", sichtbar: websiteAn },
    // Die Vorschau (/admin/website/vorschau[/<seite>]): kein Eintrag der Seitenleiste; die Seite darin
    // meldet sich als Objekt darunter („Website / Vorschau / <Seite>“).
    { id: "website-vorschau", eltern: "website", titel: "nav.wsVorschau", icon: "eye", route: ["website", "vorschau"], versteckt: true },
    // Seiten: alle Seiten der Website in der Reihenfolge des Menüs, „Neue Seite“ (website_seiten.js).
    { id: "website-seiten", eltern: "website", titel: "nav.wsSeiten", icon: "browsers", route: ["website", "seiten"], aliasse: "nav.a_wsSeiten" },
    // Aussehen: Theme, Farben und Schrift, Kopf und Menü, Blog und Fuß in fünf Reitern mit der Vorschau
    // daneben (website.js, website_aufbau.js).
    { id: "website-aussehen", eltern: "website", titel: "nav.wsAussehen", icon: "paint-brush", route: ["website", "aussehen"], aliasse: "nav.a_wsAussehen" },
    // Angaben (docs/VEREINFACHUNG.md › Etappe 4a): Website, Pflichtangaben, Impressum und
    // Datenschutzerklärung, Kontaktformular, Zugriff (website_angaben.js).
    { id: "website-angaben", eltern: "website", titel: "nav.wsAngaben", icon: "identification-card", route: ["website", "angaben"], aliasse: "nav.a_wsAngaben" },
    // Webspace (docs/UMBAU.md 12.3, 12.4): einrichten, hochladen, Selbstprüfung, Abgleich, Quarantäne
    // (website_webspace.js). Die Zahl nennt die Funde eines roten Abgleichs.
    { id: "website-webspace", eltern: "website", titel: "nav.wsWebspace", icon: "hard-drives", route: ["website", "webspace"], aliasse: "nav.a_wsWebspace",
      zahl: function () { return P.webspace ? P.webspace.funde() : 0; }, zahlText: "nav.zahlAbgleich" },

    // Briefkasten (docs/UMBAU.md 12.3, „Abholen“): die Briefe des Kontaktformulars; ein Brief unter
    // /admin/briefkasten/<id> meldet sich als Objekt (briefkasten.js). Erst mit einem Kontaktformular
    // oder mit Briefen (docs/VEREINFACHUNG.md › Etappe 0).
    { id: "briefkasten", titel: "nav.briefkasten", icon: "envelope-simple", route: ["briefkasten"], aliasse: "nav.a_briefkasten",
      sichtbar: function () { return websiteAn() && (!P.briefkasten || P.briefkasten.sichtbar()); },
      zahl: function () { return P.briefkasten ? P.briefkasten.ungelesen() : 0; }, zahlText: "nav.zahlUngelesen" },

    // Außerhalb der Liste, im Fuß der Leiste (rahmen.js): der Papierkorb für Texte und Dateien, die
    // Einstellungen (eine Seite für jeden Weg unter /admin/einstellungen) und die Hilfe; dazu die
    // Rechtstexte (Einstellungen › Über Publisher).
    { id: "papierkorb", titel: "nav.papierkorb", icon: "trash", route: ["texte", "papierkorb"], aliasse: "nav.a_papierkorb", ausserhalb: true },
    { id: "einstellungen", titel: "nav.einstellungen", icon: "gear-six", route: ["einstellungen"], ausserhalb: true,
      passt: function (w) { return w.name === "einstellungen" ? 9 : 0; } },
    { id: "hilfe", titel: "nav.hilfe", icon: "question", route: ["hilfe"], ausserhalb: true, sichtbar: seiteDa("hilfe") },
    { id: "nutzungsbedingungen", titel: "nav.nutzungsbedingungen", icon: "scroll", route: ["nutzungsbedingungen"], ausserhalb: true, sichtbar: seiteDa("nutzungsbedingungen") },
    { id: "datenschutzhinweise", titel: "nav.datenschutzhinweise", icon: "shield-check", route: ["datenschutzhinweise"], ausserhalb: true, sichtbar: seiteDa("datenschutzhinweise") }
  ];

  /* Die vier Abschnitte der Einstellungen (docs/VEREINFACHUNG.md 4.8) sind Ziele der Suche:
   * /admin/einstellungen/<abschnitt> zeigt dieselbe Seite und springt zum Abschnitt. */
  [["du", "user-circle", "nav.a_du"], ["sicherung", "hard-drives", "nav.a_sicherung"], ["updates", "arrow-circle-up", "nav.a_updates"], ["ueber", "info", "nav.a_ueber"]].forEach(function (a) {
    KNOTEN.push({ id: "einst-" + a[0], eltern: "einstellungen", titel: "nav.e_" + a[0], icon: a[1], aliasse: a[2], route: ["einstellungen", a[0]], versteckt: true, ausserhalb: true });
  });

  // ------------------------------------------------------------ Abfragen
  var nach = {};
  KNOTEN.forEach(function (k) { nach[k.id] = k; });
  function knoten(id) { return id ? nach[id] || null : null; }
  function text(k) {
    if (!k) return "";
    var x = typeof k.titel === "function" ? k.titel() : k.titel;
    return x == null ? "" : String(x).indexOf("nav.") === 0 ? t(x) : String(x);
  }
  function sichtbar(k) {
    if (!k) return false;
    try { if (k.sichtbar && !k.sichtbar()) return false; } catch (e) { console.error(e); return false; }
    if (k.eltern) { var e = knoten(k.eltern); if (e && !sichtbar(e)) return false; }
    // Gruppen ohne eigenes Ziel gibt es nur mit einem sichtbaren Kind; die Standardseite zählt auch versteckt.
    if (!k.route) return kinderAlle(k.id).some(function (x) { return (!x.versteckt || x.id === k.standardKind) && sichtbarOhneEltern(x); });
    return true;
  }
  function sichtbarOhneEltern(k) {
    try { return !k.sichtbar || !!k.sichtbar(); } catch (e) { return false; }
  }
  function kinderAlle(id) { return KNOTEN.filter(function (k) { return k.eltern === id; }); }
  function kinder(id) { return kinderAlle(id).filter(function (k) { return !k.versteckt && sichtbar(k); }); }
  /** Der Knoten, zu dem ein Klick führt: die eigene Route, sonst die Standardseite der Gruppe. */
  function ziel(k) {
    if (!k) return null;
    if (k.route) return k;
    var s = knoten(k.standardKind);
    return ziel(s && sichtbar(s) ? s : kinder(k.id)[0] || null);
  }
  function href(k) {
    if (!k) return null;
    var z = ziel(k);
    return z ? P.adresse.apply(null, z.route) : null;
  }
  function liste(k, schl) {
    var x = k && k[schl];
    if (!x) return [];
    return String(x.indexOf("nav.") === 0 ? t(x) : x).split(",").map(function (s) { return s.trim(); }).filter(Boolean);
  }
  function reiterVon(k) {
    if (!k || !k.reiter) return [];
    var l = typeof k.reiter === "function" ? k.reiter() : k.reiter;
    return (l || []).filter(function (r) { return r && (!r.sichtbar || r.sichtbar()); });
  }

  // ------------------------------------------------------------ Aktiver Ort
  /** Wie genau passt ein Knoten (oder Reiter) zum Weg? 0: nicht. Genauer gewinnt. */
  function treffer(k, w) {
    if (!w || !k.route) return 0;
    // Ein eigener Vergleich entscheidet allein (nur `auch` gilt daneben).
    if (k.passt) return +k.passt(w) || ((k.auch || []).indexOf(w.name) >= 0 ? 0.5 : 0);
    var a = wegAnfang(k.route, w);
    if (a) return a + (a - 1 === (w.teile || []).length ? 0.25 : 0);
    return (k.auch || []).indexOf(w.name) >= 0 ? 0.5 : 0;
  }
  function tiefe(k) { var n = 0; for (var x = k; x && x.eltern; x = knoten(x.eltern)) n++; return n; }
  function aktivVon(w) {
    var best = null, bs = 0, reiter = null;
    KNOTEN.forEach(function (k) {
      if (!k.route || !sichtbar(k)) return;
      var s = treffer(k, w), r = null;
      reiterVon(k).forEach(function (x) { var rs = x.passt ? +x.passt(w) || 0 : wegAnfang(x.route, w); if (rs && (!r || rs > r.s)) r = { x: x, s: rs }; });
      if (r && r.s >= s) s = Math.max(s, r.s);
      if (s > bs || (s && s === bs && best && tiefe(k) > tiefe(best))) { best = k; bs = s; reiter = r ? r.x : null; }
    });
    // Ohne genauen Reiter gilt der erste.
    if (best && !reiter && reiterVon(best).length) reiter = reiterVon(best)[0];
    return { k: best, reiter: reiter };
  }
  function kette(k) { var l = []; for (var x = k; x; x = knoten(x.eltern)) l.unshift(x); return l; }

  // Objekt der aktuellen Seite (P.setzeObjekt); gilt bis zum nächsten Wegwechsel.
  var objekt = null;
  P.setzeObjekt = function (o) {
    var neu = o && o.titel != null ? { titel: String(o.titel), liste: o.liste || null, ziel: o.ziel || null, weg: location.pathname } : null;
    if (JSON.stringify(neu) === JSON.stringify(objekt)) return;
    objekt = neu;
    P.planen();
  };
  P.beiWegwechsel(function () { objekt = null; });

  /** Das Symbol eines Objekts ohne eigenes (ein Text). */
  var OBJEKT_ICON = "file-text";
  /** Die Eltern der Seite (ab 1.0.0 alles, was die Brotkrumen zeigen): nie die Seite selbst, die im
   *  Seitenkopf steht, und nie die Übersicht, die über nichts steht. Ein Bereich, der nur seine
   *  Standardseite öffnet und keine Unterpunkte zeigt, ist derselbe Ort wie sie (Schreibwerkstatt und Alle
   *  Texte) und entfällt. Führt ein Glied genau hierher (Website auf Website › Seiten), steht nur sein Name. */
  function elternVon(ueber, w) {
    var hier = P.adresse.apply(null, [w.name].concat(w.teile || []));
    return ueber.filter(function (s) { return !s.knoten || s.knoten.route || kinder(s.knoten.id).length; })
      .map(function (s, i) { return Object.assign({}, s, { k: "krume-" + i, href: s.href === hier ? null : s.href }); });
  }
  /** Brotkrumen, Titel und Tab zum Weg. */
  function stand(weg) {
    var w = weg || P.zustand.weg || { name: "website", teile: [] };
    var a = aktivVon(w), k = a.k, d = P.seiten[w.name];
    var segmente = kette(k).map(function (x) { return { text: text(x), href: href(x), knoten: x, icon: x.icon }; });
    if (a.reiter) segmente.push({ text: text(a.reiter), href: P.adresse.apply(null, a.reiter.route), reiter: a.reiter, icon: a.reiter.icon || (k && k.icon) });
    // Ist die Website-Funktion aus, zeigt ein Weg der Website „Die Website ist ausgeschaltet“ (rahmen.js,
    // seiten/werkstatt.js); Brotkrumen und Tab nennen den Ort trotzdem (Website oder Briefkasten).
    if (!k && (w.name === "website" || w.name === "briefkasten")) {
      var aus = knoten(w.name);
      if (aus && !sichtbar(aus)) segmente.push({ text: text(aus), href: null, icon: aus.icon });
    }
    var basis = segmente.length;
    var o = objekt && objekt.weg === location.pathname ? objekt : null;
    if (o) {
      var l = o.liste ? knoten(o.liste) : null;
      if (l && !segmente.some(function (s) { return s.knoten && s.knoten.id === l.id; })) segmente.push({ text: text(l), href: href(l), knoten: l, icon: l.icon });
      segmente.push({ text: o.titel, href: o.ziel ? P.adresse.apply(null, o.ziel) : null, objekt: true, icon: o.icon || OBJEKT_ICON });
    }
    // Was die Seite darüber hinaus nennt (Unteransicht, Ordner); was der Pfad schon nennt, entfällt,
    // seine Angaben (etwa Ablegen per Ziehen) gehen auf das vorhandene Segment über.
    var extra = [];
    try { extra = ((d && d.krumen ? d.krumen(w, P.zustand) : null) || []).filter(function (x) { return x && x.text; }); } catch (e) { console.error(e); }
    extra.forEach(function (x) {
      var ziel = x.ziel ? P.adresse.apply(null, x.ziel) : null;
      // Zuerst nach dem Knoten, dann nach dem Ziel (das tiefste Segment: ein Bereich hat dasselbe Ziel wie
      // seine Standardseite); nach dem Text nur ohne beides: Ein Ordner darf „Bibliothek“ heißen und ein Text
      // wie die Liste, in der er steht.
      var gleich = (x.knoten && segmente.find(function (s) { return s.knoten && s.knoten.id === x.knoten; })) ||
        (ziel && segmente.slice().reverse().find(function (s) { return s.knoten && s.href === ziel; })) ||
        (!x.knoten && !ziel && segmente.find(function (s) { return s.text === x.text; }));
      if (gleich) { if (x.attr) gleich.attr = x.attr; if (x.nach) gleich.nach = x.nach; return; }
      var kn = x.knoten ? knoten(x.knoten) : null;
      segmente.push({ text: x.text, href: ziel, attr: x.attr || null, nach: x.nach || null, icon: x.icon || (kn && kn.icon) || OBJEKT_ICON });
    });
    if (!segmente.length && d && d.titel) segmente.push({ text: typeof d.titel === "function" ? d.titel() : d.titel, icon: OBJEKT_ICON });
    // Eine Seite unter einer Liste, die ihr Objekt (noch) nicht nennt, etwa ein Text beim Laden: Der Weg
    // endet mit der Liste, und die steht über der Seite.
    var ohneObjekt = !!k && k.route[0] !== w.name && (k.auch || []).indexOf(w.name) >= 0 && segmente.length === basis;
    segmente.forEach(function (s, i) { s.k = "krume-" + i; });
    var letzt = segmente.length ? segmente[segmente.length - 1].text : "";
    // Browser-Tab (E3): letztes Segment; bei Objekten und Unteransichten (und Reitern) auch das davor.
    var tab = [letzt];
    if (segmente.length > basis && segmente.length > 1) tab.push(segmente[segmente.length - 2].text);
    else if (a.reiter && segmente.length > 1) tab.push(segmente[segmente.length - 2].text);
    tab.push("Publisher");
    return { aktiv: k, reiter: a.reiter, kette: kette(k), segmente: segmente, eltern: elternVon(ohneObjekt ? segmente : segmente.slice(0, -1), w),
      titel: ohneObjekt ? "" : letzt, name: letzt, tab: tab.filter(Boolean).join(" · ") };
  }

  /** Reiter des aktiven Orts für den Seitenkopf. */
  function reiter(weg) {
    var w = weg || P.zustand.weg, a = aktivVon(w || { name: "", teile: [] }), k = a.k;
    if (!k) return [];
    // Reiter, die bei jedem Aufruf neu entstehen (Website › Angaben), vergleicht die Kennung.
    return reiterVon(k).map(function (r) { return { id: r.id, text: text(r), href: P.adresse.apply(null, r.route), ziel: r.route, an: !!a.reiter && a.reiter.id === r.id, k: "reiter-" + r.id }; });
  }

  /** Bereiche der Seitenleiste in ihrer Reihenfolge; Bereiche mit .kinder (zweite Ebene). */
  function leiste() {
    return KNOTEN.filter(function (k) { return !k.eltern && !k.ausserhalb && sichtbar(k); }).map(function (k) {
      return Object.assign({}, k, { kinder: kinder(k.id) });
    });
  }
  /** Pfad eines Knotens als Text („Website › Aussehen“). */
  function pfadText(k) { return kette(k).map(text).join(" › "); }
  /** Ziele der Suche: jeder sichtbare Knoten mit Ziel (Bereiche mit ihrer Standardseite), dazu die
   *  Reiter. */
  function suchziele() {
    var aus = [];
    KNOTEN.forEach(function (k) {
      if (!sichtbar(k)) return;
      var z = ziel(k);
      if (!z) return;
      aus.push({ id: "nav:" + k.id, knoten: k, text: pfadText(k), titel: text(k), icon: k.icon || "file", ziel: z.route,
        begriffe: [text(k)].concat(liste(k, "aliasse")) });
      // Reiter (Unteransichten) sind eigene Ziele.
      reiterVon(k).forEach(function (r) {
        aus.push({ id: "nav:" + k.id + ":" + r.id, knoten: k, text: pfadText(k) + " › " + text(r), titel: text(r), icon: k.icon || "file", ziel: r.route, begriffe: [text(r)] });
      });
    });
    return aus;
  }
  function alle() {
    return KNOTEN.filter(sichtbar).map(function (k) {
      return { id: k.id, eltern: k.eltern || null, titel: text(k), icon: k.icon, adresse: href(k), route: k.route || null,
        versteckt: !!k.versteckt, ausserhalb: !!k.ausserhalb, fenster: !!k.fenster, reiter: reiterVon(k).map(function (r) { return { id: r.id, titel: text(r), adresse: P.adresse.apply(null, r.route) }; }) };
    });
  }

  P.nav = {
    knoten: knoten, sichtbar: sichtbar, text: text, icon: function (k) { return (k && k.icon) || "file"; },
    zahl: function (k) {
      var n = 0;
      try { n = k && k.zahl ? +k.zahl() || 0 : 0; } catch (e) { console.error(e); }
      return n > 0 ? { n: n, text: t(k.zahlText || "nav.zahlUngelesen", { n: n }) } : null;
    },
    kinder: kinder, ziel: ziel, href: href, leiste: leiste,
    stand: stand, reiter: reiter, titel: function () { return stand().titel; },
    suchziele: suchziele, alle: alle, pfadText: pfadText,
    aliasse: function (k) { return liste(k, "aliasse"); }
  };
})();
