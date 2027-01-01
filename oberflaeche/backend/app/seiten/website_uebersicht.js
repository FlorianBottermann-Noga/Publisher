/* Publisher · Übersicht (ab 0.25.0 Website › Übersicht, docs/ENTWURF-0.25.0.md E12; ab 1.0.0 die eigene
 * Wurzel der Navigation, navigation.js › uebersicht).
 *
 * Die Startseite von Publisher (`/admin/`). Ab 1.0.0 ein Lagebild, das von oben nach unten eine
 * Geschichte erzählt: Was braucht mich? Woran schreibe ich? Wie steht die Website? Ist meine Arbeit
 * gesichert? Links (breit) „Zu tun“ und „Schreiben“, rechts „Website“ und „Sicherung“; schmal
 * untereinander in dieser Reihenfolge. Es steht nur da, was die Befehle tatsächlich melden.
 *
 * Zu tun (wu-zutun): oben die Lage in einem Satz (wu-lage: „Alles in Ordnung.“, „3 Punkte sind offen.“,
 * vor der ersten Veröffentlichung „So kommt deine Website online“), darunter jeder offene Punkt mit Symbol, Satz und dem
 * Knopf, der ihn erledigt (Kennungen wu-tun-<id>, Knopf wu-tun-<id>-knopf), das Wichtigste zuerst:
 * fehlende Pflichtangaben, die Prüfungen mit offenen Punkten (Webspace, erzeugte Website,
 * Beschreibungen, Passwörter), nicht veröffentlichte Änderungen („Veröffentlichen“ öffnet das Fenster,
 * P.veroeff), ungelesene Nachrichten (P.briefkasten) und die Sicherung (nicht eingerichtet,
 * fehlgeschlagen, Ordner nicht erreichbar, noch keine oder seit mehr als zwei Tagen keine; „Jetzt
 * sichern“ legt eine an). Vor der ersten Veröffentlichung stehen dort stattdessen die drei Schritte bis
 * online (ab Etappe 4c Angaben, Aussehen, Webspace; Kennungen wu-erste-…): Angaben ist erledigt, sobald
 * Adresse, Name, Anschrift und E-Mail stehen, Aussehen, sobald die Seite einmal offen war
 * (P.websiteAussehenGesehen, website.js), Webspace, sobald er verbunden ist.
 *
 * Schreiben (wu-schreiben): „Neuer Text“ (P.neuerText) und „Alle Texte“, die Zahl der Texte und wie viele
 * davon auf der Website stehen oder geplant sind, der nächste geplante Beitrag (wu-geplant) und die
 * fünf zuletzt bearbeiteten Texte mit ihrem Stand.
 *
 * Website (wu-website): der Stand wie die Zahl am Knopf „Veröffentlichen“ (wu-stand: „Alles ist
 * veröffentlicht.“, „3 Änderungen nicht veröffentlicht.“, „Noch nicht online.“), zuletzt veröffentlicht,
 * Zugriff, „Website ansehen“ (erst nach der ersten Veröffentlichung) und „Frühere Veröffentlichung
 * wiederherstellen“, wenn der Kern eine hält (P.veroeff.frueher); darunter alle Prüfungen mit ihrem
 * Ergebnis (wu-pruef-<id>), erledigt werden sie unter „Zu tun“.
 *
 * Sicherung (wu-sicherung): zuletzt gesichert, der feste Zeitplan und der Weg zu Einstellungen ›
 * Sicherung.
 *
 * Befehle: website_veroeffentlichung → {zuletzt, nummer, zugriff, zugriffPasswort, aenderungen, texte,
 * pflicht, frueher, geplant, ausgabe}; texte_liste; sicherung_liste (Schlüssel einst-sicherungen wie
 * auf der Seite Einstellungen) und sicherung_anlegen; den Entwurf (website_lesen) und seine Prüfungen
 * reicht website.js herein. website.js frischt sie beim Betreten auf.
 *
 * Schnittstelle: P.websiteUebersicht.seite(g) mit g = {e, s, pruefungen, ausgabePruefung} (website.js,
 * Weg ohne Teile). */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("wsu", {
    de: {
      stAlles: "Alles ist veröffentlicht.", stOffen1: "1 Änderung nicht veröffentlicht.", stOffen: "{n} Änderungen nicht veröffentlicht.",
      zuletzt: "Zuletzt veröffentlicht: {z}",
      zugriff: "Zugriff: {z}", z_oeffentlich: "öffentlich", z_passwort: "mit Passwort", aendern: "ändern",
      zurWebsite: "Website ansehen", zurWebsiteTip: "Die veröffentlichte Website ansehen: online im Browser, sonst in einem eigenen Fenster",
      stNie: "Noch nicht veröffentlicht.", ersteTitel: "So kommt deine Website online", erledigt: "erledigt",
      erste_angaben: "Angaben eintragen", erste_angabenText: "Die Adresse der Website und deine Pflichtangaben: Name, Anschrift, E-Mail.", erste_angabenLink: "Eintragen",
      erste_aussehen: "Aussehen wählen", erste_aussehenText: "Theme, Farben, Schrift und Logo, mit Vorschau; die Vorgabe passt auch.", erste_aussehenLink: "Ansehen",
      erste_webspace: "Webspace verbinden", erste_webspaceText: "Die Zugangsdaten stehen in der Verwaltung deines Hosters.", erste_webspaceLink: "Verbinden",
      ersteDann: "Dann „Veröffentlichen“, und die Website ist online.",
      pruefungen: "Prüfungen", pruefungenText: "Veröffentlichen geht auch mit offenen Punkten.",
      pflichtOk: "Impressum und Datenschutzerklärung sind festgelegt.", ansehen: "Ansehen", festlegen: "Festlegen",
      geplant: "Nächster geplanter Beitrag: „{t}“, erscheint am {z}", geplantFehlt: "Er erscheint erst, wenn du die Website vorher veröffentlichst.",
      tunTitel: "Zu tun", lageOk: "Alles in Ordnung.", lageOkText: "Die Website ist auf dem neuesten Stand, und nichts wartet.", lage1: "1 Punkt ist offen.", lageN: "{n} Punkte sind offen.",
      tun_aenderungen1: "1 Änderung ist noch nicht veröffentlicht", tun_aenderungen: "{n} Änderungen sind noch nicht veröffentlicht", tun_aenderungenText: "Die Website zeigt sie erst nach dem Veröffentlichen.", veroeffentlichen: "Veröffentlichen",
      tun_briefe1: "1 ungelesener Brief", tun_briefe: "{n} ungelesene Briefe", tun_briefeText: "Aus dem Kontaktformular der Website.", lesen: "Lesen",
      tun_pflicht: "Pflichtangaben fehlen", tun_wartung: "Die Website ist im Wartungsmodus", tun_wartungText: "Besucher sehen nur einen Hinweis.", tun_start: "Die Website hat noch keine Startseite", tun_startText: "Ohne sie lässt sich die Website nicht veröffentlichen.", tun_seiten: "Die Website hat noch keine Seiten", tun_seitenText: "Lege die erste an, sie wird die Startseite.", seitenLink: "Seiten ansehen",
      tun_sEinrichten: "Die Sicherung ist nicht eingerichtet", tun_sEinrichtenText: "Ohne Wiederherstellungsschlüssel entsteht keine Sicherung.", einrichten: "Einrichten",
      tun_sFehler: "Die letzte Sicherung ist fehlgeschlagen", tun_sFehlerText: "Versucht am {z}.",
      tun_sOrdner: "Der Ordner für Sicherungen ist nicht erreichbar", tun_sOrdnerText: "Etwa ein Laufwerk, das gerade nicht angeschlossen ist.",
      tun_sNie: "Noch keine Sicherung", tun_sNieText: "Publisher sichert täglich; die erste steht noch aus.",
      tun_sAlt: "Seit {n} Tagen keine Sicherung", tun_sAltText: "Zuletzt gesichert: {z}.",
      jetztSichern: "Jetzt sichern", sichertGerade: "Sicherung läuft …", sicherungLaeuft: "Die Sicherung läuft.",
      schreibenTitel: "Schreiben", neuerText: "Neuer Text", alleTexte: "Alle Texte", zuletztBearbeitet: "Zuletzt bearbeitet",
      texte1: "1 Text", texteN: "{n} Texte", davonOnline: "{n} auf der Website", davonGeplant: "{n} geplant", keineTexte: "Noch keine Texte. Der erste beginnt mit „Neuer Text“.",
      websiteTitel: "Website", pruefOk: "{n} von {m} in Ordnung",
      sicherungTitel: "Sicherung", gesichert: "Zuletzt gesichert: {z}", nieGesichert: "Noch nie gesichert", sicherungPlan: "Publisher sichert täglich und behält die letzten zehn.", naechste: "Nächste Sicherung: {z}", sicherungen: "Sicherungen"
    },
    en: {
      stAlles: "Everything is published.", stOffen1: "1 change not published.", stOffen: "{n} changes not published.",
      zuletzt: "Last published: {z}",
      zugriff: "Access: {z}", z_oeffentlich: "public", z_passwort: "password protected", aendern: "change",
      zurWebsite: "View website", zurWebsiteTip: "View the published website: online in your browser, otherwise in its own window",
      stNie: "Not published yet.", ersteTitel: "How your website goes online", erledigt: "done",
      erste_angaben: "Enter your details", erste_angabenText: "The website’s address and your legal details: name, postal address, email.", erste_angabenLink: "Enter",
      erste_aussehen: "Choose the appearance", erste_aussehenText: "Theme, colours, font and logo, with a preview; the default works too.", erste_aussehenLink: "View",
      erste_webspace: "Connect the web space", erste_webspaceText: "The access details are in your hosting provider’s control panel.", erste_webspaceLink: "Connect",
      ersteDann: "Then click “Publish”, and the website is online.",
      pruefungen: "Checks", pruefungenText: "You can publish with open points too.",
      pflichtOk: "Legal notice and privacy policy are set.", ansehen: "View", festlegen: "Set",
      geplant: "Next planned post: “{t}”, appears on {z}", geplantFehlt: "It only appears if you publish the website before then.",
      tunTitel: "To do", lageOk: "All good.", lageOkText: "The website is up to date, and nothing is waiting.", lage1: "1 point is open.", lageN: "{n} points are open.",
      tun_aenderungen1: "1 change is not published yet", tun_aenderungen: "{n} changes are not published yet", tun_aenderungenText: "The website only shows them after publishing.", veroeffentlichen: "Publish",
      tun_briefe1: "1 unread letter", tun_briefe: "{n} unread letters", tun_briefeText: "From the website’s contact form.", lesen: "Read",
      tun_pflicht: "Legal details are missing", tun_wartung: "The website is in maintenance mode", tun_wartungText: "Visitors only see a note.", tun_start: "The website has no home page yet", tun_startText: "Without one, the website cannot be published.", tun_seiten: "The website has no pages yet", tun_seitenText: "Create the first one; it becomes the home page.", seitenLink: "View pages",
      tun_sEinrichten: "Backup is not set up", tun_sEinrichtenText: "Without a recovery key, no backup is made.", einrichten: "Set up",
      tun_sFehler: "The last backup failed", tun_sFehlerText: "Attempted on {z}.",
      tun_sOrdner: "The backup folder cannot be reached", tun_sOrdnerText: "For example, a drive that is not connected right now.",
      tun_sNie: "No backup yet", tun_sNieText: "Publisher backs up daily; the first one is still to come.",
      tun_sAlt: "No backup for {n} days", tun_sAltText: "Last backup: {z}.",
      jetztSichern: "Back up now", sichertGerade: "Backup running …", sicherungLaeuft: "The backup is running.",
      schreibenTitel: "Writing", neuerText: "New text", alleTexte: "All texts", zuletztBearbeitet: "Recently edited",
      texte1: "1 text", texteN: "{n} texts", davonOnline: "{n} on the website", davonGeplant: "{n} scheduled", keineTexte: "No texts yet. The first one starts with “New text”.",
      websiteTitel: "Website", pruefOk: "{n} of {m} in order",
      sicherungTitel: "Backup", gesichert: "Last backup: {z}", nieGesichert: "Never backed up", sicherungPlan: "Publisher backs up daily and keeps the last ten.", naechste: "Next backup: {z}", sicherungen: "Backups"
    },
    fr: {
      stAlles: "Tout est publié.", stOffen1: "1 modification non publiée.", stOffen: "{n} modifications non publiées.",
      zuletzt: "Dernière publication : {z}",
      zugriff: "Accès : {z}", z_oeffentlich: "public", z_passwort: "avec mot de passe", aendern: "modifier",
      zurWebsite: "Voir le site", zurWebsiteTip: "Voir le site publié : en ligne dans le navigateur, sinon dans une fenêtre à part",
      stNie: "Pas encore publié.", ersteTitel: "Comment ton site passe en ligne", erledigt: "fait",
      erste_angaben: "Saisir les informations", erste_angabenText: "L’adresse du site et tes mentions obligatoires : nom, adresse postale, e-mail.", erste_angabenLink: "Saisir",
      erste_aussehen: "Choisir l’apparence", erste_aussehenText: "Thème, couleurs, typographie et logo, avec aperçu ; le réglage par défaut convient aussi.", erste_aussehenLink: "Voir",
      erste_webspace: "Connecter l’hébergement", erste_webspaceText: "Les accès se trouvent dans l’interface de ton hébergeur.", erste_webspaceLink: "Connecter",
      ersteDann: "Ensuite « Publier », et le site est en ligne.",
      pruefungen: "Vérifications", pruefungenText: "Tu peux aussi publier avec des points ouverts.",
      pflichtOk: "Les mentions légales et la politique de confidentialité sont définies.", ansehen: "Voir", festlegen: "Définir",
      geplant: "Prochain article planifié : « {t} », paraît le {z}", geplantFehlt: "Il ne paraît que si tu publies le site avant.",
      tunTitel: "À faire", lageOk: "Tout est en ordre.", lageOkText: "Le site est à jour, et rien n’attend.", lage1: "1 point est ouvert.", lageN: "{n} points sont ouverts.",
      tun_aenderungen1: "1 modification n’est pas encore publiée", tun_aenderungen: "{n} modifications ne sont pas encore publiées", tun_aenderungenText: "Le site ne les affiche qu’après la publication.", veroeffentlichen: "Publier",
      tun_briefe1: "1 lettre non lue", tun_briefe: "{n} lettres non lues", tun_briefeText: "Depuis le formulaire de contact du site.", lesen: "Lire",
      tun_pflicht: "Il manque des mentions obligatoires", tun_wartung: "Le site est en mode maintenance", tun_wartungText: "Les visiteurs ne voient qu’une note.", tun_start: "Le site n’a pas encore de page d’accueil", tun_startText: "Sans elle, le site ne peut pas être publié.", tun_seiten: "Le site n’a pas encore de pages", tun_seitenText: "Crée la première, elle devient la page d’accueil.", seitenLink: "Voir les pages",
      tun_sEinrichten: "La sauvegarde n’est pas configurée", tun_sEinrichtenText: "Sans clé de récupération, aucune sauvegarde n’est créée.", einrichten: "Configurer",
      tun_sFehler: "La dernière sauvegarde a échoué", tun_sFehlerText: "Tentée le {z}.",
      tun_sOrdner: "Le dossier des sauvegardes est inaccessible", tun_sOrdnerText: "Par exemple un disque qui n’est pas branché en ce moment.",
      tun_sNie: "Pas encore de sauvegarde", tun_sNieText: "Publisher sauvegarde chaque jour ; la première est encore à venir.",
      tun_sAlt: "Aucune sauvegarde depuis {n} jours", tun_sAltText: "Dernière sauvegarde : {z}.",
      jetztSichern: "Sauvegarder maintenant", sichertGerade: "Sauvegarde en cours …", sicherungLaeuft: "La sauvegarde est en cours.",
      schreibenTitel: "Écrire", neuerText: "Nouveau texte", alleTexte: "Tous les textes", zuletztBearbeitet: "Modifiés récemment",
      texte1: "1 texte", texteN: "{n} textes", davonOnline: "{n} sur le site", davonGeplant: "{n} planifiés", keineTexte: "Pas encore de textes. Le premier commence par « Nouveau texte ».",
      websiteTitel: "Site web", pruefOk: "{n} sur {m} en ordre",
      sicherungTitel: "Sauvegarde", gesichert: "Dernière sauvegarde : {z}", nieGesichert: "Jamais sauvegardé", sicherungPlan: "Publisher sauvegarde chaque jour et garde les dix dernières.", naechste: "Prochaine sauvegarde : {z}", sicherungen: "Sauvegardes"
    },
    es: {
      stAlles: "Todo está publicado.", stOffen1: "1 cambio sin publicar.", stOffen: "{n} cambios sin publicar.",
      zuletzt: "Última publicación: {z}",
      zugriff: "Acceso: {z}", z_oeffentlich: "público", z_passwort: "con contraseña", aendern: "cambiar",
      zurWebsite: "Ver sitio web", zurWebsiteTip: "Ver el sitio publicado: en línea en el navegador; si no, en una ventana aparte",
      stNie: "Aún sin publicar.", ersteTitel: "Cómo se publica tu sitio web", erledigt: "hecho",
      erste_angaben: "Introducir los datos", erste_angabenText: "La dirección del sitio y tus datos legales: nombre, dirección postal, correo electrónico.", erste_angabenLink: "Introducir",
      erste_aussehen: "Elegir el aspecto", erste_aussehenText: "Tema, colores, tipografía y logotipo, con vista previa; el ajuste predeterminado también sirve.", erste_aussehenLink: "Ver",
      erste_webspace: "Conectar el alojamiento web", erste_webspaceText: "Los datos de acceso están en el panel de tu proveedor de alojamiento.", erste_webspaceLink: "Conectar",
      ersteDann: "Luego «Publicar», y el sitio está en línea.",
      pruefungen: "Comprobaciones", pruefungenText: "También puedes publicar con puntos abiertos.",
      pflichtOk: "El aviso legal y la política de privacidad están definidos.", ansehen: "Ver", festlegen: "Definir",
      geplant: "Próxima entrada planificada: «{t}», se publica el {z}", geplantFehlt: "Solo aparece si publicas el sitio antes.",
      tunTitel: "Pendiente", lageOk: "Todo en orden.", lageOkText: "El sitio web está al día y no hay nada pendiente.", lage1: "Hay 1 punto abierto.", lageN: "Hay {n} puntos abiertos.",
      tun_aenderungen1: "1 cambio aún no está publicado", tun_aenderungen: "{n} cambios aún no están publicados", tun_aenderungenText: "El sitio web solo los muestra después de publicar.", veroeffentlichen: "Publicar",
      tun_briefe1: "1 carta sin leer", tun_briefe: "{n} cartas sin leer", tun_briefeText: "Del formulario de contacto del sitio web.", lesen: "Leer",
      tun_pflicht: "Faltan datos legales obligatorios", tun_wartung: "El sitio está en modo de mantenimiento", tun_wartungText: "Los visitantes solo ven una nota.", tun_start: "El sitio aún no tiene página de inicio", tun_startText: "Sin ella, el sitio no se puede publicar.", tun_seiten: "El sitio aún no tiene páginas", tun_seitenText: "Crea la primera; será la página de inicio.", seitenLink: "Ver páginas",
      tun_sEinrichten: "La copia de seguridad no está configurada", tun_sEinrichtenText: "Sin clave de recuperación no se crea ninguna copia.", einrichten: "Configurar",
      tun_sFehler: "La última copia de seguridad falló", tun_sFehlerText: "Intentada el {z}.",
      tun_sOrdner: "No se puede acceder a la carpeta de copias", tun_sOrdnerText: "Por ejemplo, una unidad que ahora no está conectada.",
      tun_sNie: "Aún no hay copia de seguridad", tun_sNieText: "Publisher hace una copia al día; la primera aún está por llegar.",
      tun_sAlt: "Sin copia desde hace {n} días", tun_sAltText: "Última copia: {z}.",
      jetztSichern: "Copiar ahora", sichertGerade: "Copia en curso …", sicherungLaeuft: "La copia de seguridad está en curso.",
      schreibenTitel: "Escribir", neuerText: "Nuevo texto", alleTexte: "Todos los textos", zuletztBearbeitet: "Editados recientemente",
      texte1: "1 texto", texteN: "{n} textos", davonOnline: "{n} en el sitio web", davonGeplant: "{n} planificados", keineTexte: "Aún no hay textos. El primero empieza con «Nuevo texto».",
      websiteTitel: "Sitio web", pruefOk: "{n} de {m} en orden",
      sicherungTitel: "Copia de seguridad", gesichert: "Última copia: {z}", nieGesichert: "Nunca copiado", sicherungPlan: "Publisher hace una copia al día y conserva las diez últimas.", naechste: "Próxima copia: {z}", sicherungen: "Copias de seguridad"
    }
  });

  // ------------------------------------------------------------ Helfer
  /** Wie frisch etwas ist: „heute, 14:02“, „gestern, 14:02“, sonst das Datum. */
  function wann(iso) { return P.zeit(iso, "relativ"); }
  /** Ein Abschnitt mit Überschrift und, wo es sie gibt, Knöpfen rechts daneben. */
  function abschnitt(titel, k, inhalt, aktionen) {
    return h("section", { class: "wu-abschnitt", "data-k": k, "aria-labelledby": k + "-titel" },
      h("div", { class: "wu-kopf" }, h("h2", { class: "wu-h2", id: k + "-titel" }, titel),
        aktionen ? h("div", { class: "wu-kopf-aktionen" }, aktionen) : null),
      inhalt);
  }
  /** `fokus`: der Abschnitt (data-k), zu dem die Zielseite springt (P.websiteFokus, website.js). */
  function link(text, ziel, k, fokus) {
    return h("a", { class: "wu-link", href: P.adresse.apply(null, ziel), "data-k": k, onClick: fokus ? function () { P.websiteFokus = fokus; } : null }, text, icon("arrow-right"));
  }
  function anzahl(n, eins, mehr) { return n === 1 ? t(eins) : t(mehr, { n: n }); }

  // ------------------------------------------------------------ Daten
  /** Die Sicherungen dieser Website (wie Einstellungen › Sicherung); null, solange sie laden. */
  function sicherungsStand() {
    var e = B.daten("einst-sicherungen", "sicherung_liste");
    return e && e.status === "ok" ? e.wert || {} : null;
  }
  var sichert = false, nachladenTimer = null;
  function sicherungenNachladen() {
    if (nachladenTimer) return;
    nachladenTimer = setTimeout(function () { nachladenTimer = null; B.daten("einst-sicherungen", "sicherung_liste", {}, true); }, 1500);
  }
  function jetztSichern() {
    if (sichert) return;
    sichert = true; P.planen();
    Verbindung.befehl("sicherung_anlegen", {}).then(function () {
      sichert = false; B.toast(t("wsu.sicherungLaeuft")); B.daten("einst-sicherungen", "sicherung_liste", {}, true);
    }, function (f) { sichert = false; P.planen(); B.fehlerToast(f); });
  }
  function sicherungen(w) { return Array.isArray(w && w.sicherungen) ? w.sicherungen : []; }
  function letzteFertige(w) { return sicherungen(w).filter(function (x) { return x.status === "fertig"; })[0] || null; }
  function texteStand() { var e = B.daten("texte", "texte_liste"); return e && e.status === "ok" && Array.isArray(e.wert) ? e.wert : null; }
  function online(x) { return x.status && x.status.website ? x.status.website === "online" : !!x.veroeffentlicht; }
  function geplant(x) { return !!(x.status && x.status.website === "geplant"); }

  // ------------------------------------------------------------ Zu tun
  /** Die offenen Punkte, das Wichtigste zuerst. Jeder: {id, icon, titel, text?, aktion: {text, ziel?,
   *  fokus?, onClick?, aus?}}. `erst`: vor der ersten Veröffentlichung; Pflichtangaben, Webspace und
   *  Änderungen stehen dann in den drei Schritten. */
  function aufgaben(v, g, erst) {
    var l = [];
    var pflicht = v.pflicht || [], seiten = g.s && g.s.seiten;
    if (v.wartung) l.push({ id: "wartung", icon: "wrench", titel: t("wsu.tun_wartung"), text: t("wsu.tun_wartungText"),
      aktion: { text: t("wsu.ansehen"), ziel: ["website", "angaben"], fokus: "wan-wartung" } });
    if (seiten && !seiten.some(function (x) { return x.startseite || x.slug === "/"; })) l.push({ id: "start", icon: "house", titel: t(seiten.length ? "wsu.tun_start" : "wsu.tun_seiten"), text: t(seiten.length ? "wsu.tun_startText" : "wsu.tun_seitenText"),
      aktion: { text: t("wsu.seitenLink"), ziel: ["website", "seiten"] } });
    if (!erst && pflicht.length) l.push({ id: "pflicht", icon: "scales", titel: t("wsu.tun_pflicht"),
      text: pflicht.map(function (x) { return t("webn.p_" + x.zustand, { a: t("webn.w_" + x.art) }); }).join(" "),
      aktion: { text: t("wsu.festlegen"), ziel: ["website", "angaben"], fokus: "wan-recht" } });
    pruefungenVon(v, g).forEach(function (p) {
      if (p.ok || p.id === "pflicht" || (erst && p.id === "webspace")) return;
      var text = p.linkText || t("wsu." + (p.wort || "ansehen"));
      l.push({ id: p.id, icon: "warning", titel: p.text,
        aktion: p.onClick ? { text: text, onClick: p.onClick } : p.ziel ? { text: text, ziel: p.ziel, fokus: p.fokus } : null });
    });
    var n = P.veroeff.anzahl(v);
    if (!erst && n) l.push({ id: "aenderungen", icon: "cloud-arrow-up", titel: anzahl(n, "wsu.tun_aenderungen1", "wsu.tun_aenderungen"),
      text: t("wsu.tun_aenderungenText"), aktion: { text: t("wsu.veroeffentlichen"), onClick: P.veroeff.oeffnen } });
    var briefe = P.briefkasten ? P.briefkasten.ungelesen() : 0;
    if (briefe) l.push({ id: "briefe", icon: "envelope-simple", titel: anzahl(briefe, "wsu.tun_briefe1", "wsu.tun_briefe"),
      text: t("wsu.tun_briefeText"), aktion: { text: t("wsu.lesen"), ziel: ["briefkasten"] } });
    var a = sicherungsAufgabe();
    if (a) l.push(a);
    return l;
  }
  /** Was an der Sicherung zu tun ist (einrichten, Ordner, Fehler, nie, alt), oder null. Gilt auch ohne
   *  Website-Funktion: Die Sicherung schützt die Texte. */
  function sicherungsAufgabe() {
    var s = sicherungsStand(), a = null;
    if (s) {
      var l0 = sicherungen(s)[0], fertig = letzteFertige(s), laeuft = sichert || sicherungen(s).some(function (x) { return x.status === "laeuft"; });
      var tage = fertig ? Math.floor((Date.now() - new Date(fertig.erstellt).getTime()) / 864e5) : null;
      var ansehen = { text: t("wsu.ansehen"), ziel: ["einstellungen", "sicherung"] };
      var sichern = { text: t(laeuft ? "wsu.sichertGerade" : "wsu.jetztSichern"), onClick: jetztSichern, aus: laeuft };
      a = !s.eingerichtet ? { id: "s-einrichten", titel: t("wsu.tun_sEinrichten"), text: t("wsu.tun_sEinrichtenText"), aktion: { text: t("wsu.einrichten"), ziel: ["einstellungen", "sicherung"] } }
        : s.ordner && s.ordner.gewaehlt && s.ordner.erreichbar === false ? { id: "s-ordner", titel: t("wsu.tun_sOrdner"), text: t("wsu.tun_sOrdnerText"), aktion: ansehen }
        : l0 && l0.status === "fehlgeschlagen" ? { id: "s-fehler", titel: t("wsu.tun_sFehler"), text: t("wsu.tun_sFehlerText", { z: P.zeit(l0.erstellt) }), aktion: ansehen }
        : !fertig ? { id: "s-nie", titel: t("wsu.tun_sNie"), text: t("wsu.tun_sNieText"), aktion: sichern }
        : tage > 2 ? { id: "s-alt", titel: t("wsu.tun_sAlt", { n: tage }), text: t("wsu.tun_sAltText", { z: wann(fertig.erstellt) }), aktion: sichern }
        : null;
      if (a) a = Object.assign(a, { icon: "hard-drives" });
      if (laeuft) sicherungenNachladen();
    }
    return a;
  }
  function aufgabe(x) {
    var a = x.aktion, k = "wu-tun-" + x.id;
    return h("li", { class: "wu-tun", "data-k": k },
      h("span", { class: "wu-tun-symbol", "aria-hidden": "true" }, icon(x.icon)),
      h("span", { class: "wu-tun-text" }, h("strong", null, x.titel), x.text ? h("span", null, x.text) : null),
      a ? B.aktionKnopf({ text: a.text, ziel: a.ziel, aus: a.aus, k: k + "-knopf",
        onClick: a.onClick || (a.fokus ? function () { P.websiteFokus = a.fokus; } : null) }, "btn-secondary wu-tun-knopf") : null);
  }
  /** Vor der ersten Veröffentlichung: die drei Schritte bis online (docs/VEREINFACHUNG.md › Etappen 0
   *  und 4c). Der Link zu den Angaben führt zum ersten Abschnitt, dem noch etwas fehlt. */
  function ersteSchritte(s) {
    var ws = P.webspace ? P.webspace.verbunden() : null, a = (s && s.angaben) || {};
    var pflicht = !!(a.name && a.anschrift && a.email);
    var schritte = [
      { k: "angaben", fertig: !!(s && s.adresse) && pflicht, ziel: ["website", "angaben"], fokus: s && s.adresse ? "wan-pflicht" : "wan-website" },
      { k: "aussehen", fertig: !!(P.websiteAussehenGesehen && P.websiteAussehenGesehen()), ziel: ["website", "aussehen"] },
      { k: "webspace", fertig: ws === true, ziel: ["website", "webspace"] }];
    return h("div", { class: "wu-erste", "data-k": "wu-erste" },
      h("ol", { class: "wu-erste-liste" }, schritte.map(function (x, i) {
        return h("li", { class: "wu-erster", "data-k": "wu-erste-" + x.k, "data-fertig": x.fertig ? "1" : null },
          h("span", { class: "wu-erste-nr", "aria-hidden": "true" }, x.fertig ? icon("check") : String(i + 1)),
          h("span", { class: "wu-erste-text" }, h("strong", null, t("wsu.erste_" + x.k)), h("span", null, t("wsu.erste_" + x.k + "Text"))),
          x.fertig ? h("span", { class: "pb-unsichtbar" }, t("wsu.erledigt")) : link(t("wsu.erste_" + x.k + "Link"), x.ziel, "wu-erste-" + x.k + "-link", x.fokus));
      })),
      h("p", { class: "wu-leise" }, t("wsu.ersteDann")));
  }
  /** Die Lage in einem Satz und darunter, was zu tun ist. */
  function zuTun(v, g, erst) {
    var l = aufgaben(v, g, erst), ok = !erst && !l.length;
    // Vor der ersten Veröffentlichung nennt die Lage die Schritte („Noch nicht veröffentlicht.“ steht unter Website).
    var titel = erst ? t("wsu.ersteTitel") : ok ? t("wsu.lageOk") : anzahl(l.length, "wsu.lage1", "wsu.lageN");
    var offenePruefung = l.some(function (x) { return x.icon === "warning"; });
    return abschnitt(t("wsu.tunTitel"), "wu-zutun", h("div", { class: "wu-karte" },
      h("div", { class: "wu-lage", "data-k": "wu-lage", "data-art": erst ? "erst" : ok ? "ok" : "offen" },
        h("span", { class: "wu-lage-symbol", "aria-hidden": "true" }, icon(erst ? "rocket-launch" : ok ? "check-circle" : "list-checks")),
        h("span", { class: "wu-lage-text" }, h("p", { class: "wu-lage-titel", role: "status" }, titel),
          ok ? h("p", { class: "wu-leise" }, t("wsu.lageOkText")) : null)),
      erst ? ersteSchritte(g.s) : null,
      l.length ? h("ul", { class: "wu-tun-liste" }, l.map(aufgabe)) : null,
      offenePruefung ? h("p", { class: "wu-fuss wu-leise" }, t("wsu.pruefungenText")) : null));
  }

  // ------------------------------------------------------------ Schreiben
  /** Der nächste geplante Beitrag (ab 1.0.0) mit seinem Zeitpunkt; dazu, wenn die letzte
   *  Veröffentlichung ihn noch nicht enthält, dass sie vorher nötig ist. */
  function naechsterGeplant(v) {
    var x = v.geplant && v.geplant.naechster;
    if (!x) return null;
    return h("p", { class: "wu-geplant", "data-k": "wu-geplant" }, icon("calendar-dots"),
      h("span", null, t("wsu.geplant", { t: x.titel || "", z: P.zeit(x.erscheintAm) }) + (x.inVeroeffentlichung ? "" : " " + t("wsu.geplantFehlt"))),
      h("a", { href: P.adresse("text", x.id), "data-k": "wu-geplant-link" }, t("wsu.ansehen")));
  }
  function textZeile(x) {
    var a = online(x) ? "website" : geplant(x) ? "geplant" : "nicht";
    return h("li", null, h("a", { class: "wu-text", href: P.adresse("text", x.id), "data-k": "wu-text-" + x.id },
      icon("file-text"),
      h("span", { class: "wu-text-titel" }, x.titel || t("text.titelLos")),
      P.websiteAn() ? h("span", { class: "tx-stand wu-text-stand", "data-stand": a }, t("txl.status_" + a, { zeit: geplant(x) ? P.zeit(x.status.erscheintAm) : "" })) : null,
      h("span", { class: "wu-text-zeit" }, wann(x.geaendert))));
  }
  function schreiben(v) {
    var l = texteStand();
    var aktionen = [
      B.aktionKnopf({ icon: "file-text", text: t("wsu.neuerText"), k: "wu-neuer-text", onClick: function () { P.neuerText(); } }, "btn-primary"),
      B.aktionKnopf({ text: t("wsu.alleTexte"), ziel: ["texte"], k: "wu-alle-texte" }, "btn-secondary")];
    var inhalt;
    if (!l) inhalt = B.skelett({ zeilen: 3, k: "wu-texte-skelett" });
    else if (!l.length) inhalt = h("p", { class: "wu-leer wu-leise", "data-k": "wu-keine-texte" }, t("wsu.keineTexte"));
    else {
      var on = l.filter(online).length, gp = l.filter(geplant).length;
      var web = P.websiteAn();
      var zahl = [anzahl(l.length, "wsu.texte1", "wsu.texteN"), web && on ? t("wsu.davonOnline", { n: on }) : null, web && gp ? t("wsu.davonGeplant", { n: gp }) : null].filter(Boolean).join(" · ");
      var neu = l.slice().sort(function (a, b) { return String(b.geaendert || "").localeCompare(String(a.geaendert || "")); }).slice(0, 5);
      inhalt = [
        h("div", { class: "wu-zeile wu-texte-zahl", "data-k": "wu-texte-zahl" }, icon("files"), h("span", null, zahl)),
        web ? naechsterGeplant(v) : null,
        h("h3", { class: "wu-h3 wu-zeile-kopf" }, t("wsu.zuletztBearbeitet")),
        h("ul", { class: "wu-texte", "data-k": "wu-texte" }, neu.map(textZeile))];
    }
    return abschnitt(t("wsu.schreibenTitel"), "wu-schreiben", h("div", { class: "wu-karte" }, inhalt), aktionen);
  }

  // ------------------------------------------------------------ Website
  /** „Website ansehen“: online über HTTPS und im Programmfenster öffnet die Werkstatt die geprüfte
   *  Adresse im Browser des Systems (werkstatt_website_ansehen), sonst zeigt die Vorschau sie. */
  function ansehen() {
    var ws = P.zustand.werkstatt, a = { text: t("wsu.zurWebsite"), extern: true, k: "wu-zur-website", titel: t("wsu.zurWebsiteTip") };
    if (!(ws && ws.dialog && P.webspace && P.webspace.online())) return Object.assign(a, { href: P.vorschauAdresse("/") });
    return Object.assign(a, { onClick: function () { Verbindung.werkstatt("werkstatt_website_ansehen", {}).catch(function (f) { B.fehlerToast(f); }); } });
  }
  /** Die Prüfungen aus website.js, dazu die Pflichtangaben und (ab 1.0.0) die erzeugte Website und der
   *  Webspace mit der Meldung seiner Statuskarte (P.webspace.pruefung). Eine Prüfung nennt mit
   *  `linkText` ein eigenes Wort für den Knopf, mit `fokus` den Abschnitt der Zielseite. */
  function pruefungenVon(v, g) {
    var zeilen = (g.pruefungen || []).slice();
    var pflicht = v.pflicht || [];
    zeilen.push({ id: "pflicht", ok: !pflicht.length, ziel: ["website", "angaben"], fokus: "wan-recht", wort: "festlegen",
      text: pflicht.length ? pflicht.map(function (x) { return t("webn.p_" + x.zustand, { a: t("webn.w_" + x.art) }); }).join(" ") : t("wsu.pflichtOk") });
    var a = g.ausgabePruefung ? g.ausgabePruefung(v) : null;
    if (a) zeilen.push(a);
    var ws = P.webspace && v.nummer != null ? P.webspace.pruefung() : null;
    if (ws) zeilen.push(ws);
    return zeilen;
  }
  function website(v, g) {
    var n = P.veroeff.anzahl(v);
    var zugriff = v.zugriff === "passwort" ? "passwort" : "oeffentlich";
    var pr = pruefungenVon(v, g), gut = pr.filter(function (p) { return p.ok; }).length;
    var knoepfe = [v.zuletzt ? B.aktionKnopf(ansehen(), "btn-secondary") : null,
      v.frueher && v.frueher.length ? B.aktionKnopf({ icon: "clock-counter-clockwise", text: t("vf.frueher"), k: "wu-frueher", onClick: P.veroeff.frueher }, "btn-ghost wu-frueher") : null].filter(Boolean);
    return abschnitt(t("wsu.websiteTitel"), "wu-website", h("div", { class: "wu-karte" },
      h("div", { class: "wu-stand", "data-k": "wu-stand", "data-offen": n ? String(n) : null },
        h("p", { class: "wu-stand-titel" }, icon(!v.zuletzt ? "cloud-slash" : n ? "cloud-arrow-up" : "cloud-check"),
          h("span", null, !v.zuletzt ? t("wsu.stNie") : !n ? t("wsu.stAlles") : n === 1 ? t("wsu.stOffen1") : t("wsu.stOffen", { n: n }))),
        v.zuletzt ? h("p", { class: "wu-zeile", "data-k": "wu-zuletzt" }, icon("clock-counter-clockwise"), h("span", null, t("wsu.zuletzt", { z: wann(v.zuletzt) }))) : null,
        h("p", { class: "wu-zeile", "data-k": "wu-zugriff" }, icon(zugriff === "passwort" ? "lock-simple" : "globe-simple"),
          h("span", null, t("wsu.zugriff", { z: t("wsu.z_" + zugriff) }), " ",
            h("a", { href: P.adresse("website", "angaben"), "data-k": "wu-zugriff-link", onClick: function () { P.websiteFokus = "wan-zugriff"; }, "aria-label": t("wsu.zugriff", { z: t("wsu.z_" + zugriff) }) + ", " + t("wsu.aendern") }, t("wsu.aendern")))),
        knoepfe.length ? h("div", { class: "wu-knoepfe", "data-align": "start" }, knoepfe) : null),
      h("div", { class: "wu-pruefungen", "data-k": "wu-pruefungen" },
        h("h3", { class: "wu-h3 wu-zeile-kopf" }, t("wsu.pruefungen"), h("span", { class: "wu-zahl", "data-k": "wu-pruef-zahl" }, t("wsu.pruefOk", { n: gut, m: pr.length }))),
        h("ul", { class: "wu-pruefliste" }, pr.map(function (p) {
          return h("li", { class: "wu-pruef", "data-warn": p.ok ? null : "1", "data-k": "wu-pruef-" + p.id },
            icon(p.ok ? "check-circle" : "warning"), h("span", null, p.text));
        })))));
  }

  // ------------------------------------------------------------ Sicherung
  function sicherung() {
    var e = B.daten("einst-sicherungen", "sicherung_liste");
    return abschnitt(t("wsu.sicherungTitel"), "wu-sicherung", h("div", { class: "wu-karte" },
      B.jeNach(e, t("wsu.sicherungTitel"), function (w) {
        var f = letzteFertige(w || {});
        return h("div", { class: "wu-stand" },
          h("p", { class: "wu-zeile", "data-k": "wu-gesichert" }, icon("hard-drives"), h("span", null, f ? t("wsu.gesichert", { z: wann(f.erstellt) }) : t("wsu.nieGesichert"))),
          h("p", { class: "wu-leise" }, t("wsu.sicherungPlan") + (w && w.naechste ? " " + t("wsu.naechste", { z: P.zeit(w.naechste) }) + "." : "")),
          link(t("wsu.sicherungen"), ["einstellungen", "sicherung"], "wu-sicherungen-link"));
      }, { skelett: 2, k: "wu-sicherung-skelett" })));
  }

  // ------------------------------------------------------------ Seite
  function seite(g) {
    var e = B.daten("webVeroeff", "website_veroeffentlichung");
    return B.seite({
      scroll: "web-uebersicht",
      inhaltAttr: { class: "web-inhalt wu-inhalt", "data-bereich": "uebersicht" },
      inhalt: [B.jeNach(e, t("web.titel"), function (w) {
        var v = w || {}, erst = !v.zuletzt;
        // Ohne Website-Funktion (nur Schreibwerkstatt): Schreiben und Sicherung.
        if (!P.websiteAn()) {
          var sa = sicherungsAufgabe();
          return h("div", { class: "wu-raster", "data-website": "aus" },
            h("div", { class: "wu-spalte" }, sa ? abschnitt(t("wsu.tunTitel"), "wu-zutun", h("div", { class: "wu-karte" }, h("ul", { class: "wu-tun-liste" }, aufgabe(sa)))) : null, schreiben(v)),
            h("div", { class: "wu-spalte" }, sicherung()));
        }
        return h("div", { class: "wu-raster" },
          h("div", { class: "wu-spalte" }, zuTun(v, g, erst), schreiben(v)),
          h("div", { class: "wu-spalte" }, website(v, g), sicherung()));
      }, { skelett: 4, k: "wu-skelett" })]
    });
  }

  P.websiteUebersicht = { seite: seite };
})();
