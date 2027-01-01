/* Publisher · Website › Angaben (docs/VEREINFACHUNG.md › Etappe 4a).
 * Eine Seite mit fünf Abschnitten:
 *  - Website: Name, Adresse, Kurzbeschreibung und Sprache (erscheinen mit der nächsten Veröffentlichung);
 *  - Pflichtangaben: Name, Anschrift, E-Mail, auf Wunsch Telefon;
 *  - Impressum und Datenschutzerklärung: je eine Seite der Website, gewählt oder aus der Vorlage
 *    angelegt (in der Sprache der Website, mit den Pflichtangaben gefüllt; danach ein gewöhnlicher Text);
 *  - Kontaktformular: wo es steht, ob es annimmt, und die Adresse für die Benachrichtigung (sofort);
 *  - Zugriff: das Passwort für die ganze Website (website_optionen.js, sofort).
 * Ersetzt Website › Einstellungen und Website › Kontaktformular; ihre alten Wege führen hierher
 * (website.js › umleiten). Das Formular selbst ist der Baustein „Kontaktformular“ im Texteditor.
 *
 * Alle Felder speichern sich selbst (`selbst`), ohne Knopf; der Seitenkopf zeigt in einer Anzeige, ob alles
 * gespeichert ist, ein Fehler steht an seinem Feld. Nur das Passwort für die ganze Website hat einen eigenen
 * Knopf: Es gilt erst als Ganzes und sofort im Netz.
 *
 * Befehle:
 *  website_lesen → {…, name, sprache, adresse, beschreibung, angaben: Angaben, seiten,
 *    aufbau: {rahmen: {impressum, datenschutz: {seite|null, url|null, zustand, titel}|null}}}
 *    Angaben = {name, anschrift (Zeilen mit \n), email, telefon}
 *  website_grunddaten_setzen {name?, adresse?, beschreibung?, sprache?} → {name, sprache, adresse, beschreibung}
 *  website_angaben_setzen {name?, anschrift?, email?, telefon?} → Angaben; 422 mit details.feld
 *  website_rechtsseite_anlegen {art: "impressum"|"datenschutz"|"nutzungsbedingungen"} → {id, titel, slug}; ohne Name,
 *    Anschrift und E-Mail 422 mit details {feld: "angaben", fehlend}
 *  website_rahmen_setzen {impressum?|datenschutz?: {seite}|null} → {rahmen, pflicht}
 *  website_kontaktformular_lesen → {empfaenger, grenzen: {email}, seiten: [{id, titel, slug}],
 *    status: {webspace, bereit, annahme, datenschutzSeite}}
 *  website_kontaktformular_setzen {empfaenger} → wie lesen; 422 mit details.feld */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("wan", {
    de: {
      titel: "Angaben", stOk: "Gespeichert", stLaeuft: "Wird gespeichert …", stOffen: "Noch nicht gespeichert", stFehler: "Nicht gespeichert", nichtGespeichert: "Angaben nicht gespeichert: {g}", zuAngaben: "Zu den Angaben", erneut: "Erneut versuchen", website: "Website", pflicht: "Pflichtangaben",
      pflichtText: "Name, Anschrift und E-Mail für Impressum und Datenschutzerklärung. Das Telefon ist freiwillig.",
      name: "Name", nameText: "Person oder Organisation, die die Website anbietet.",
      anschrift: "Anschrift", anschriftText: "Straße und Hausnummer, Postleitzahl und Ort, je in einer Zeile. Ein Postfach genügt nicht.",
      email: "E-Mail", telefon: "Telefon (freiwillig)",
      anWirkung: "Impressum und Datenschutzerklärung übernehmen sie, wenn sie aus der Vorlage entstehen.",
      recht: "Rechtliche Seiten",
      rechtText: "Sie stehen im Fuß jeder Seite. Die Vorlage füllt die Pflichtangaben ein und beschreibt, was Publisher technisch tut. Prüfe sie trotzdem und ergänze, was für deine Website gilt, etwa den Namen deines Hosters. Das ist keine Rechtsberatung.",
      impressum: "Impressum", datenschutz: "Datenschutzerklärung", seiteFuer: "Seite für {n}", keineSeite: "Keine Seite",
      ausVorlage: "Aus Vorlage anlegen", neuAusVorlage: "Neu aus Vorlage anlegen",
      vorlageFehlt: "Für die Vorlage fehlen noch Name, Anschrift oder E-Mail in den Pflichtangaben.",
      angelegt: "Seite „{n}“ angelegt.", pruefen: "Die Seite geht mit der nächsten Veröffentlichung online. Vorher in Ruhe prüfen.", oeffnen: "Seite öffnen",

      zFehlt: "Fehlt noch.", zGeloescht: "Die gewählte Seite ist gelöscht.", zGeschuetzt: "Die gewählte Seite ist verschlüsselt; Besucher lesen sie nur mit Passwort.",
      zUngueltig: "Die frühere eigene Adresse ist ungültig.", zPlatzhalter: "Hier steht erst ein Hinweis. Füge deine Angaben ein.", nutzungsbedingungen: "Nutzungsbedingungen", freiwillig: "Freiwillig. Für sie gibt es keine Vorlage, nur eine Seite mit Hinweis, was hineingehört.", seiteAnlegen: "Seite anlegen", wartung: "Wartungsmodus", wartungText: "Solange er an ist, zeigt deine Website statt ihrer Seiten nur einen Hinweis. Impressum, Datenschutzerklärung und Nutzungsbedingungen bleiben erreichbar. Er wirkt sofort, ohne Veröffentlichung, und ändert nichts an deinen Seiten.", wartungSchalter: "Website im Wartungsmodus zeigen", wartungSatz: "Hinweis für Besucher", wartungSatzText: "Zum Beispiel, bis wann die Wartung dauert. Leer steht dort der vorgegebene Satz.", wartungVorgabe: "Diese Website wird gerade überarbeitet und ist bald wieder da.", wartungAn: "Der Wartungsmodus ist an.", wartungAus: "Der Wartungsmodus ist aus. Die Website zeigt wieder ihre Seiten.", wartungNichts: "Die Website ist noch nicht veröffentlicht. Der Modus gilt, sobald sie online ist.", zUrl: "Eigene Adresse: {u}", zugriff: "Zugriff"
    },
    en: {
      titel: "Details", stOk: "Saved", stLaeuft: "Saving …", stOffen: "Not saved yet", stFehler: "Not saved", nichtGespeichert: "Details not saved: {g}", zuAngaben: "Go to details", erneut: "Try again", website: "Website", pflicht: "Required details",
      pflichtText: "Name, postal address and email for the legal notice and privacy policy. The phone number is optional.",
      name: "Name", nameText: "The person or organisation providing the website.",
      anschrift: "Postal address", anschriftText: "Street and number, postcode and town, each on its own line. A PO box is not enough.",
      email: "Email", telefon: "Phone (optional)",
      anWirkung: "The legal notice and privacy policy take them over when they are created from the template.",
      recht: "Legal pages",
      rechtText: "They appear in the footer of every page. The template fills in the required details and describes what Publisher does technically. Check it all the same and add what applies to your website, such as the name of your hosting provider. This is not legal advice.",
      impressum: "Legal notice", datenschutz: "Privacy policy", seiteFuer: "Page for {n}", keineSeite: "No page",
      ausVorlage: "Create from template", neuAusVorlage: "Create again from template",
      vorlageFehlt: "The template still needs the name, postal address and email in the required details.",
      angelegt: "Page “{n}” created.", pruefen: "The page goes online with the next publication. Check it carefully beforehand.", oeffnen: "Open page",

      zFehlt: "Missing.", zGeloescht: "The selected page has been deleted.", zGeschuetzt: "The selected page is encrypted; visitors can only read it with a password.",
      zUngueltig: "The earlier custom address is invalid.", zPlatzhalter: "So far there is only a note here. Add your details.", nutzungsbedingungen: "Terms of use", freiwillig: "Optional. There is no template for them, only a page with a note about what belongs there.", seiteAnlegen: "Create page", wartung: "Maintenance mode", wartungText: "While it is on, your website shows only a note instead of its pages. The legal notice, privacy policy and terms of use stay available. It takes effect immediately, without publishing, and changes nothing about your pages.", wartungSchalter: "Show the website in maintenance mode", wartungSatz: "Note for visitors", wartungSatzText: "For example, how long the maintenance takes. If empty, the default sentence appears.", wartungVorgabe: "This website is being worked on and will be back soon.", wartungAn: "Maintenance mode is on.", wartungAus: "Maintenance mode is off. The website shows its pages again.", wartungNichts: "The website is not published yet. The mode applies as soon as it is online.", zUrl: "Custom address: {u}", zugriff: "Access"
    },
    fr: {
      titel: "Informations", stOk: "Enregistré", stLaeuft: "Enregistrement …", stOffen: "Pas encore enregistré", stFehler: "Non enregistré", nichtGespeichert: "Informations non enregistrées : {g}", zuAngaben: "Vers les informations", erneut: "Réessayer", website: "Site web", pflicht: "Informations obligatoires",
      pflichtText: "Nom, adresse postale et e-mail pour les mentions légales et la politique de confidentialité. Le téléphone est facultatif.",
      name: "Nom", nameText: "La personne ou l’organisation qui édite le site.",
      anschrift: "Adresse postale", anschriftText: "Rue et numéro, code postal et ville, chacun sur une ligne. Une boîte postale ne suffit pas.",
      email: "E-mail", telefon: "Téléphone (facultatif)",
      anWirkung: "Les mentions légales et la politique de confidentialité les reprennent lorsqu’elles sont créées à partir du modèle.",
      recht: "Pages légales",
      rechtText: "Elles figurent dans le pied de chaque page. Le modèle reprend les informations obligatoires et décrit ce que Publisher fait techniquement. Vérifie-les tout de même et complète ce qui vaut pour ton site, par exemple le nom de ton hébergeur. Ceci n’est pas un conseil juridique.",
      impressum: "Mentions légales", datenschutz: "Politique de confidentialité", seiteFuer: "Page pour {n}", keineSeite: "Aucune page",
      ausVorlage: "Créer à partir du modèle", neuAusVorlage: "Recréer à partir du modèle",
      vorlageFehlt: "Pour le modèle, il manque encore le nom, l’adresse postale ou l’e-mail dans les informations obligatoires.",
      angelegt: "Page « {n} » créée.", pruefen: "La page sera en ligne à la prochaine publication. À vérifier tranquillement avant.", oeffnen: "Ouvrir la page",

      zFehlt: "Manquant.", zGeloescht: "La page choisie a été supprimée.", zGeschuetzt: "La page choisie est chiffrée ; les visiteurs ne la lisent qu’avec un mot de passe.",
      zUngueltig: "L’ancienne adresse personnalisée n’est pas valide.", zPlatzhalter: "Il n’y a ici qu’une note pour l’instant. Ajoute tes informations.", nutzungsbedingungen: "Conditions d’utilisation", freiwillig: "Facultatif. Il n’y a pas de modèle, seulement une page avec une note sur ce qui doit y figurer.", seiteAnlegen: "Créer la page", wartung: "Mode maintenance", wartungText: "Tant qu’il est activé, ton site n’affiche qu’une note à la place de ses pages. Les mentions légales, la politique de confidentialité et les conditions d’utilisation restent accessibles. Il agit aussitôt, sans publication, et ne change rien à tes pages.", wartungSchalter: "Afficher le site en mode maintenance", wartungSatz: "Note pour les visiteurs", wartungSatzText: "Par exemple, la durée de la maintenance. Si le champ est vide, la phrase par défaut s’affiche.", wartungVorgabe: "Ce site est en cours de maintenance et sera bientôt de retour.", wartungAn: "Le mode maintenance est activé.", wartungAus: "Le mode maintenance est désactivé. Le site affiche à nouveau ses pages.", wartungNichts: "Le site n’est pas encore publié. Le mode s’applique dès qu’il est en ligne.", zUrl: "Adresse personnalisée : {u}", zugriff: "Accès"
    },
    es: {
      titel: "Datos", stOk: "Guardado", stLaeuft: "Guardando …", stOffen: "Aún sin guardar", stFehler: "Sin guardar", nichtGespeichert: "Datos sin guardar: {g}", zuAngaben: "Ir a los datos", erneut: "Reintentar", website: "Sitio web", pflicht: "Datos obligatorios",
      pflichtText: "Nombre, dirección postal y correo electrónico para el aviso legal y la política de privacidad. El teléfono es opcional.",
      name: "Nombre", nameText: "La persona u organización que ofrece el sitio web.",
      anschrift: "Dirección postal", anschriftText: "Calle y número, código postal y localidad, cada uno en una línea. Un apartado de correos no basta.",
      email: "Correo electrónico", telefon: "Teléfono (opcional)",
      anWirkung: "El aviso legal y la política de privacidad los recogen cuando se crean a partir de la plantilla.",
      recht: "Páginas legales",
      rechtText: "Aparecen en el pie de cada página. La plantilla rellena los datos obligatorios y describe lo que Publisher hace técnicamente. Aun así, revísalas y añade lo que se aplique a tu sitio, por ejemplo el nombre de tu proveedor de alojamiento. Esto no es asesoramiento jurídico.",
      impressum: "Aviso legal", datenschutz: "Política de privacidad", seiteFuer: "Página para {n}", keineSeite: "Ninguna página",
      ausVorlage: "Crear a partir de la plantilla", neuAusVorlage: "Crear de nuevo a partir de la plantilla",
      vorlageFehlt: "Para la plantilla aún faltan el nombre, la dirección postal o el correo electrónico en los datos obligatorios.",
      angelegt: "Página «{n}» creada.", pruefen: "La página se publica con la próxima publicación. Conviene revisarla antes con calma.", oeffnen: "Abrir la página",

      zFehlt: "Falta.", zGeloescht: "La página elegida se ha eliminado.", zGeschuetzt: "La página elegida está cifrada; los visitantes solo la leen con contraseña.",
      zUngueltig: "La dirección propia anterior no es válida.", zPlatzhalter: "Aquí solo hay una nota por ahora. Añade tus datos.", nutzungsbedingungen: "Condiciones de uso", freiwillig: "Opcional. No hay plantilla, solo una página con una nota sobre lo que debe incluir.", seiteAnlegen: "Crear página", wartung: "Modo de mantenimiento", wartungText: "Mientras está activado, tu sitio muestra solo una nota en lugar de sus páginas. El aviso legal, la política de privacidad y las condiciones de uso siguen accesibles. Actúa de inmediato, sin publicar, y no cambia nada en tus páginas.", wartungSchalter: "Mostrar el sitio en modo de mantenimiento", wartungSatz: "Nota para los visitantes", wartungSatzText: "Por ejemplo, hasta cuándo dura el mantenimiento. Si está vacío, aparece la frase predeterminada.", wartungVorgabe: "Este sitio web está en mantenimiento y volverá pronto.", wartungAn: "El modo de mantenimiento está activado.", wartungAus: "El modo de mantenimiento está desactivado. El sitio vuelve a mostrar sus páginas.", wartungNichts: "El sitio aún no está publicado. El modo se aplica en cuanto esté en línea.", zUrl: "Dirección propia: {u}", zugriff: "Acceso"
    }
  });

  P.texte("wse", {
    de: {
      wsName: "Name der Website", wsAdresse: "Adresse", wsBeschreibung: "Kurzbeschreibung",
      wsBeschreibungText: "Für Suchmaschinen und Vorschauen beim Teilen. Bis 160 Zeichen werden vollständig angezeigt.",
      wsErscheint: "Name, Sprache und Beschreibung erscheinen mit der nächsten Veröffentlichung auf der Website.",
      spr_haupt: "Sprache",
      spr_hauptText: "Die Sprache der Website und aller ihrer Texte. Die Sprache der Oberfläche gilt für alle Websites (Einstellungen › Du und Publisher).",
      zugriffText: "Wirkt sofort, ohne Veröffentlichung."
    },
    en: {
      wsName: "Website name", wsAdresse: "Address", wsBeschreibung: "Short description",
      wsBeschreibungText: "For search engines and link previews. Up to 160 characters are shown in full.",
      wsErscheint: "Name, language and description appear on the website with the next publication.",
      spr_haupt: "Language",
      spr_hauptText: "The language of the website and all its texts. The interface language applies to all websites (Settings › You and Publisher).",
      zugriffText: "Takes effect immediately, without publishing."
    },
    fr: {
      wsName: "Nom du site", wsAdresse: "Adresse", wsBeschreibung: "Description courte",
      wsBeschreibungText: "Pour les moteurs de recherche et les aperçus de liens. Jusqu’à 160 caractères s’affichent en entier.",

      wsErscheint: "Le nom, la langue et la description apparaissent sur le site lors de la prochaine publication.",
      spr_haupt: "Langue",
      spr_hauptText: "La langue du site et de tous ses textes. La langue de l’interface vaut pour tous les sites (Paramètres › Toi et Publisher).",
      zugriffText: "S’applique aussitôt, sans publication."
    },
    es: {
      wsName: "Nombre del sitio", wsAdresse: "Dirección", wsBeschreibung: "Descripción breve",
      wsBeschreibungText: "Para buscadores y vistas previas de enlaces. Hasta 160 caracteres se muestran completos.",
      wsErscheint: "El nombre, el idioma y la descripción aparecen en el sitio con la próxima publicación.",
      spr_haupt: "Idioma",
      spr_hauptText: "El idioma del sitio y de todos sus textos. El idioma de la interfaz vale para todos los sitios (Ajustes › Tú y Publisher).",
      zugriffText: "Se aplica al instante, sin publicar."
    }
  });

  // Das Kontaktformular: Zustand und Benachrichtigung; vTitel, vText und bildZuerst nutzt der Editor
  // (editor_bausteine.js) für den Baustein.
  P.texte("wkf", {
    de: {
      titel: "Kontaktformular", text: "Das Formular ist ein Abschnitt, den du in eine Seite einfügst: im Editor mit „Einfügen“ unter „Abschnitte der Website“.",
      vTitel: "Schreib uns", vText: "Wir freuen uns über deine Nachricht.", bildZuerst: "Auf dem Handy das Bild vor dem Formular",
      ohneWebspace: "Das Formular nimmt Briefe an, sobald ein Webspace eingerichtet ist. Bis dahin erscheint es auf der Website nicht.",
      ohneBriefkasten: "Der Briefkasten fehlt noch auf dem Webspace. Er kommt mit, sobald eine Seite mit dem Formular veröffentlicht ist.",
      ohneProbe: "Der Briefkasten liegt auf dem Webspace, seine Probe steht aus oder scheiterte. Bis sie besteht, erscheint das Formular nicht.",
      annahmeText: "Das Formular nimmt Briefe an. Sie liegen verschlüsselt auf dem Webspace, bis Publisher sie in den Briefkasten holt.",
      zumWebspace: "Zum Webspace", zumBriefkasten: "Zum Briefkasten",
      bn: "Benachrichtigung", bnText: "Kommt ein Brief an, schickt der Webspace eine kurze E-Mail an diese Adresse: ohne Inhalt, nur dass Post im Briefkasten liegt (höchstens eine je Stunde). Leer: keine Benachrichtigung.",
      bnAdresse: "E-Mail-Adresse für die Benachrichtigung", bnHilfe: "Gilt sofort. Sie steht nur im Briefkasten auf dem Webspace, nie auf der Website.",
      ohneDatenschutz: "Am Formular fehlt der Link zur Datenschutzerklärung. Sie lässt sich oben unter Impressum und Datenschutzerklärung anlegen.",
      aufSeiten: "Steht auf", aufKeiner: "Noch auf keiner Seite."
    },
    en: {
      titel: "Contact form", text: "The form is a section you insert into a page: in the editor with “Insert” under “Website sections”.",
      vTitel: "Write to us", vText: "We look forward to your message.", bildZuerst: "On a phone, the image before the form",
      ohneWebspace: "The form accepts letters as soon as a web space is set up. Until then it does not appear on the website.",
      ohneBriefkasten: "The mailbox is not on the web space yet. It comes along as soon as a page with the form is published.",
      ohneProbe: "The mailbox is on the web space, but its test is pending or failed. The form does not appear until the test passes.",
      annahmeText: "The form accepts letters. They stay encrypted on the web space until Publisher collects them into the mailbox.",
      zumWebspace: "Go to web space", zumBriefkasten: "Go to mailbox",
      bn: "Notification", bnText: "When a letter arrives, the web space sends a short email to this address: without content, only that there is mail in the mailbox (at most one per hour). Empty: no notification.",
      bnAdresse: "Email address for notifications", bnHilfe: "Applies immediately. It is stored only in the mailbox on the web space, never on the website.",
      ohneDatenschutz: "The form has no link to a privacy policy yet. It can be created above under Legal notice and privacy policy.",
      aufSeiten: "Used on", aufKeiner: "Not on any page yet."
    },
    fr: {
      titel: "Formulaire de contact", text: "Le formulaire est une section à insérer dans une page : dans l’éditeur avec « Insérer » sous « Sections du site ».",
      vTitel: "Écris-nous", vText: "Nous attendons ton message avec plaisir.", bildZuerst: "Sur mobile, l’image avant le formulaire",
      ohneWebspace: "Le formulaire accepte des lettres dès qu’un hébergement est configuré. D’ici là, il n’apparaît pas sur le site.",
      ohneBriefkasten: "La boîte aux lettres n’est pas encore sur l’hébergement. Elle suit dès qu’une page avec le formulaire est publiée.",
      ohneProbe: "La boîte aux lettres est sur l’hébergement, mais son test est en attente ou a échoué. Le formulaire n’apparaît qu’une fois le test réussi.",
      annahmeText: "Le formulaire accepte des lettres. Elles restent chiffrées sur l’hébergement jusqu’à ce que Publisher les relève dans la boîte aux lettres.",
      zumWebspace: "Vers l’hébergement", zumBriefkasten: "Vers la boîte aux lettres",
      bn: "Notification", bnText: "Quand une lettre arrive, l’hébergement envoie un court e-mail à cette adresse : sans contenu, seulement pour dire que du courrier attend dans la boîte aux lettres (au plus un par heure). Vide : aucune notification.",
      bnAdresse: "Adresse e-mail pour les notifications", bnHilfe: "S’applique aussitôt. Elle ne figure que dans la boîte aux lettres sur l’hébergement, jamais sur le site.",
      ohneDatenschutz: "Le formulaire n’a pas encore de lien vers une politique de confidentialité. Elle peut être créée plus haut, sous Mentions légales et politique de confidentialité.",
      aufSeiten: "Utilisé sur", aufKeiner: "Sur aucune page pour l’instant."
    },
    es: {
      titel: "Formulario de contacto", text: "El formulario es una sección que insertas en una página: en el editor con «Insertar» en «Secciones del sitio».",
      vTitel: "Escríbenos", vText: "Nos alegrará recibir tu mensaje.", bildZuerst: "En el móvil, la imagen antes del formulario",
      ohneWebspace: "El formulario acepta cartas en cuanto haya un alojamiento configurado. Hasta entonces no aparece en el sitio.",
      ohneBriefkasten: "El buzón todavía no está en el alojamiento. Llega en cuanto se publique una página con el formulario.",
      ohneProbe: "El buzón está en el alojamiento, pero su prueba está pendiente o ha fallado. El formulario no aparece hasta que la prueba se supere.",
      annahmeText: "El formulario acepta cartas. Quedan cifradas en el alojamiento hasta que Publisher las recoge en el buzón.",
      zumWebspace: "Ir al alojamiento", zumBriefkasten: "Ir al buzón",
      bn: "Aviso", bnText: "Cuando llega una carta, el alojamiento envía un correo breve a esta dirección: sin contenido, solo que hay correo en el buzón (como mucho uno por hora). Vacío: ningún aviso.",
      bnAdresse: "Correo electrónico para los avisos", bnHilfe: "Se aplica al instante. Solo figura en el buzón del alojamiento, nunca en el sitio.",
      ohneDatenschutz: "Al formulario aún le falta el enlace a una política de privacidad. Puede crearse más arriba, en Aviso legal y política de privacidad.",
      aufSeiten: "Se usa en", aufKeiner: "Todavía en ninguna página."
    }
  });

  var SPRACHEN = [["de", "Deutsch"], ["en", "English"], ["fr", "Français"], ["es", "Español"]];
  var hat = function (o, k) { return Object.prototype.hasOwnProperty.call(o, k); };
  function geladen(k) { var d = (P.zustand.daten || {})[k]; return d && d.status === "ok" ? d.wert : null; }
  /** Nach dem Speichern den Entwurf im Hintergrund neu lesen (die Seite bleibt stehen) und andere
   *  Fassungen (website@…) verwerfen. `laden` ist websiteDaten aus website.js. */
  var laden = null;
  function websiteNeu() {
    var d = P.zustand.daten || {};
    Object.keys(d).forEach(function (k) { if (k.indexOf("website@") === 0) delete d[k]; });
    if (laden) laden("website", {}, true); else delete d.website;
  }
  function abschnitt(id, titel, text, inhalt) {
    return h("section", { class: "wan-abschnitt", id: id, "data-k": id, "aria-labelledby": id + "-titel" },
      h("h2", { class: "web-h2", id: id + "-titel" }, titel), text ? h("p", { class: "web-p" }, text) : null, inhalt);
  }

  // ------------------------------------------------------------ Selbst speichern
  /* Ein Feld speichert, wenn man es verlässt oder Enter drückt, freie Texte (`ruhe`) auch kurz nach der
   * letzten Eingabe; ein Wechsel der Seite schickt ab, was noch offen ist. Je Feld ein Befehl, einer nach dem
   * andern: Ein ungültiges Feld hält die anderen nicht auf, und der Fehler gehört zu genau einem Feld. Die
   * Antwort geht in den jetzigen Stand (P.websiteStand), nie in das Objekt, mit dem gezeichnet wurde.
   * Solange der Cursor im Feld steht, bleibt die Eingabe, wie sie ist, auch wenn der Kern sie bereinigt
   * (Leerzeichen am Ende, leere Zeilen); verlässt man es, zeigt das Feld den gespeicherten Wert.
   * o = {k: Präfix der Kennungen, stand() → {feld: Wert}, befehl(feld, wert) → Promise, antwort(r),
   *   ruhe: {feld: (wert) → darf er auch ohne Verlassen hinaus?}} */
  var RUHE = 900, FORMULARE = [], WARTEND = [];
  function selbst(o) {
    var z = { k: o.k, entwurf: {}, gesichert: {}, fehler: {}, uhr: {}, faellig: [], unterwegs: null };
    function stand(k) { return (o.stand() || {})[k] || ""; }
    function imFeld(k) { var a = document.activeElement; return !!(a && a.getAttribute && a.getAttribute("data-k") === o.k + "-" + k); }
    function loslassen(k) { if (!z.offen(k) && !z.fehler[k] && !imFeld(k)) { delete z.entwurf[k]; delete z.gesichert[k]; } }
    z.wert = function (k) { return hat(z.entwurf, k) ? z.entwurf[k] : stand(k); };
    z.offen = function (k) { return hat(z.entwurf, k) && z.entwurf[k] !== z.gesichert[k] && z.entwurf[k].trim() !== stand(k).trim(); };
    z.eingabe = function (k, wert) {
      z.entwurf[k] = wert; delete z.fehler[k];
      clearTimeout(z.uhr[k]); delete z.uhr[k];
      if (o.ruhe && o.ruhe[k] && o.ruhe[k](wert) && z.offen(k)) z.uhr[k] = setTimeout(function () { z.abschicken(k); }, RUHE);
      P.planen();
    };
    z.abschicken = function (k) {
      clearTimeout(z.uhr[k]); delete z.uhr[k];
      if (z.offen(k)) { if (z.faellig.indexOf(k) < 0) z.faellig.push(k); weiter(); }
      else { delete z.fehler[k]; loslassen(k); P.planen(); }
    };
    // Ein Neuaufbau der Seite ersetzt das Feld nur; dann bleibt der Fokus darin, und nichts ist verlassen.
    z.verlassen = function (k) { setTimeout(function () { if (!imFeld(k)) z.abschicken(k); }, 0); };
    function weiter() {
      if (z.unterwegs) return;
      var k = z.faellig.shift();
      if (!k) { if (!beschaeftigt()) WARTEND.splice(0).forEach(function (f) { f(); }); return; }
      if (!z.offen(k)) return weiter();
      var wert = z.entwurf[k];
      z.unterwegs = k; delete z.fehler[k]; P.planen();
      o.befehl(k, wert.trim()).then(function (r) { z.gesichert[k] = wert; o.antwort(r); loslassen(k); }, function (f) {
        if (z.entwurf[k] !== wert) return;
        z.fehler[k] = f;
        // Nicht mehr auf der Seite: Der Fehler steht dort am Feld, die Meldung führt hin.
        if (!aufSeite()) B.toast(t("wan.nichtGespeichert", { g: B.fehlerText(f) }), { text: t("wan.zuAngaben"), k: "wan-toast", onClick: function () { P.websiteFokus = o.k + "-" + k; P.navigiere("website", "angaben"); } }, true);
      }).then(function () { z.unterwegs = null; P.planen(); weiter(); });
    }
    FORMULARE.push(z);
    return z;
  }
  function aufSeite() { var w = P.zustand.weg; return !!w && w.name === "website" && w.teile[0] === "angaben"; }
  function beschaeftigt() { return FORMULARE.some(function (z) { return z.unterwegs || z.faellig.length; }); }
  function offenesAbschicken() { FORMULARE.forEach(function (z) { Object.keys(z.entwurf).forEach(z.abschicken); }); }
  P.beiWegwechsel(offenesAbschicken);
  /** Der eine Speicherstand der Seite für ihren Kopf. */
  function speicherstand() {
    var einer = function (f) { return FORMULARE.some(f); };
    var st = einer(function (z) { return Object.keys(z.fehler).length; }) ? ["stFehler", "warning-circle"]
      : re.laeuft || beschaeftigt() || einer(function (z) { return Object.keys(z.uhr).length; }) ? ["stLaeuft", "circle-notch"]
      : einer(function (z) { return Object.keys(z.entwurf).some(z.offen); }) ? ["stOffen", "pencil-simple"] : ["stOk", "check"];
    return { k: "wan-stand", icon: st[1], text: t("wan." + st[0]), fehler: st[0] === "stFehler" };
  }
  /** Eine Zeile mit einem Feld, das sich selbst speichert. o = {id, k?, titel, text?, mehrzeilig?, wahl?: [[wert, name]],
   *  attr, beschreibung?: Kennung, unter?: Knoten unter dem Feld}. */
  // E-Mail und Adressen sind type="text" mit inputmode: type="email" kennt keine Auswahl (selectionStart ist
  // null), und der Kern könnte den Cursor nach dem Neuaufbau nicht zurücksetzen. Geprüft wird im Kern.
  function zeile(z, k, o) {
    var kennung = z.k + "-" + k, f = z.fehler[k], wert = z.wert(k);
    var attr = Object.assign({ class: "input", "data-k": kennung, "aria-labelledby": o.id + "-titel", "aria-invalid": f ? "true" : null,
      "aria-describedby": [f ? kennung + "-fehler" : null, o.beschreibung || null].filter(Boolean).join(" ") || null }, o.wahl
      ? { onChange: function (e) { z.eingabe(k, e.target.value); z.abschicken(k); } }
      : { value: wert, onInput: function (e) { z.eingabe(k, e.target.value); }, onBlur: function () { z.verlassen(k); },
          onKeydown: o.mehrzeilig ? null : function (e) { if (e.key === "Enter" && !e.isComposing) { e.preventDefault(); z.abschicken(k); } } }, o.attr);
    var feld = o.wahl ? h("select", attr, o.wahl.map(function (x) { return h("option", { value: x[0], lang: x[0], selected: wert === x[0] || null }, x[1]); }))
      : h(o.mehrzeilig ? "textarea" : "input", attr);
    return B.einstellung({ id: o.id, k: o.k, titel: o.titel, text: o.text, steuerung: h("div", { class: "wan-feld" }, feld, o.unter || null,
      f ? h("p", { class: "wan-fehler", id: kennung + "-fehler", "data-k": kennung + "-fehler", role: "alert" }, icon("warning-circle"), h("span", null, B.fehlerText(f))) : null,
      // Was der Kern ablehnt, ändert man im Feld; alles andere lässt sich noch einmal versuchen.
      f && f.code !== "ungueltig" ? B.knopf({ icon: "arrow-clockwise", text: t("wan.erneut"), klasse: "pb-umrandet", k: kennung + "-erneut", onClick: function () { z.abschicken(k); } }) : null) });
  }
  function voll(v) { return !!v.trim(); }
  function immer() { return true; }

  // ------------------------------------------------------------ Website: Name, Adresse, Kurzbeschreibung, Sprache
  var ws = selbst({ k: "ws",
    stand: function () {
      var w = geladen("website"), ad = String((w && w.adresse) || "").trim();
      return w && { name: w.name || "", sprache: w.sprache || "de", adresse: ad && !/^https?:\/\//i.test(ad) ? "https://" + ad : ad, beschreibung: w.beschreibung || "" };
    },
    ruhe: { name: voll, beschreibung: immer },
    befehl: function (k, wert) { var a = {}; a[k] = wert; return Verbindung.befehl("website_grunddaten_setzen", a); },
    antwort: function (r) {
      if (!r) return;
      P.websiteStand.website(r);
      if (P.zustand.website) P.zustand.website = Object.assign({}, P.zustand.website, { name: r.name, adresse: r.adresse });
      // Der Wechsler unter dem Logo (seiten/werkstatt.js) nennt die geöffnete Website mit Name, Adresse und Sprache.
      var wk = P.zustand.werkstatt;
      if (wk && Array.isArray(wk.websites)) {
        wk.websites = wk.websites.map(function (x) { return x.offen ? Object.assign({}, x, { name: r.name, adresse: r.adresse, sprache: r.sprache || x.sprache }) : x; });
      }
      websiteNeu(); P.veroeff.auffrischen();
    } });
  function websiteAbschnitt() {
    var n = ws.wert("beschreibung").length;
    return abschnitt("wan-website", t("wan.website"), t("wse.wsErscheint"),
      h("div", { class: "wse-form", role: "group", "data-k": "ws-form", "aria-labelledby": "wan-website-titel" },
        zeile(ws, "name", { id: "wse-name", titel: t("wse.wsName"), attr: { maxlength: "120", autocomplete: "off" } }),
        zeile(ws, "adresse", { id: "wse-adresse", titel: t("wse.wsAdresse"),
          attr: { type: "text", inputmode: "url", autocomplete: "url", autocapitalize: "none", spellcheck: "false", placeholder: "https://beispiel.example.org" } }),
        zeile(ws, "beschreibung", { id: "wse-beschreibung", titel: t("wse.wsBeschreibung"), text: t("wse.wsBeschreibungText"), mehrzeilig: true, beschreibung: "ws-zaehler",
          attr: { rows: "3", lang: ws.wert("sprache") },
          unter: h("span", { class: "wse-zaehler", id: "ws-zaehler", "data-k": "ws-zaehler", "data-ueber": n > 160 ? "1" : null }, n + " / 160") }),
        zeile(ws, "sprache", { id: "wse-sprache", titel: t("wse.spr_haupt"), text: h("span", { id: "ws-haupt-text" }, t("wse.spr_hauptText")), beschreibung: "ws-haupt-text", wahl: SPRACHEN })));
  }

  // ------------------------------------------------------------ Pflichtangaben
  function anWerte(w) { var a = (w && w.angaben) || {}; return { name: a.name || "", anschrift: a.anschrift || "", email: a.email || "", telefon: a.telefon || "" }; }
  function vollstaendig(w) { var a = anWerte(w); return !!(a.name.trim() && a.anschrift.trim() && a.email.trim()); }
  var an = selbst({ k: "an",
    stand: function () { return anWerte(geladen("website")); },
    ruhe: { name: immer, anschrift: immer },
    befehl: function (k, wert) { var a = {}; a[k] = wert; return Verbindung.befehl("website_angaben_setzen", a); },
    antwort: function (r) { if (r) { P.websiteStand.website({ angaben: r }); P.veroeff.auffrischen(); } } });
  function angabenAbschnitt(w) {
    return abschnitt("wan-pflicht", t("wan.pflicht"), t("wan.pflichtText"), [
      h("div", { class: "wse-form", role: "group", "data-k": "an-form", "aria-labelledby": "wan-pflicht-titel" },
        zeile(an, "name", { id: "wan-name", titel: t("wan.name"), text: t("wan.nameText"), attr: { maxlength: "120", autocomplete: "name", placeholder: w.name || "" } }),
        zeile(an, "anschrift", { id: "wan-anschrift", titel: t("wan.anschrift"), text: t("wan.anschriftText"), mehrzeilig: true, attr: { rows: "3", maxlength: "300", autocomplete: "street-address" } }),
        zeile(an, "email", { id: "wan-email", titel: t("wan.email"), attr: { type: "text", inputmode: "email", autocapitalize: "none", maxlength: "254", autocomplete: "email", spellcheck: "false", placeholder: "alex@example.org" } }),
        zeile(an, "telefon", { id: "wan-telefon", titel: t("wan.telefon"), attr: { type: "tel", maxlength: "40", autocomplete: "tel" } })),
      h("p", { class: "wa-klein" }, t("wan.anWirkung"))]);
  }

  // ------------------------------------------------------------ Impressum und Datenschutzerklärung
  var re = { laeuft: null, neu: null };
  function rechtSetzen(art, id) {
    var a = {};
    a[art] = id ? { seite: id } : null;
    re.laeuft = art; P.planen();
    Verbindung.befehl("website_rahmen_setzen", a).then(function (r) {
      re.laeuft = null;
      var jetzt = geladen("website");
      if (r && r.rahmen && jetzt && jetzt.aufbau) P.websiteStand.website({ aufbau: Object.assign({}, jetzt.aufbau, { rahmen: r.rahmen, pflicht: r.pflicht || jetzt.aufbau.pflicht }) });
      websiteNeu(); P.veroeff.auffrischen(); P.planen();
    }, function (f) { re.laeuft = null; B.fehlerToast(f); P.planen(); });
  }
  function rechtAnlegen(art) {
    re.laeuft = art; re.neu = null; P.planen();
    Verbindung.befehl("website_rechtsseite_anlegen", { art: art }).then(function (x) {
      re.laeuft = null; re.neu = { art: art, id: x.id };
      websiteNeu(); B.daten("texte", "texte_liste", {}, true); P.veroeff.auffrischen();
      B.toast(t("wan.angelegt", { n: x.titel })); P.planen();
    }, function (f) { re.laeuft = null; B.fehlerToast(f); P.planen(); });
  }
  function rechtsseite(w, art) {
    var r = ((w.aufbau || {}).rahmen || {})[art] || null, zustand = r ? r.zustand : "fehlt", name = t("wan." + art);
    var seite = r && r.seite ? (w.seiten || []).find(function (x) { return x.id === r.seite; }) : null;
    var warnung = { fehlt: "wan.zFehlt", geloescht: "wan.zGeloescht", geschuetzt: "wan.zGeschuetzt", ungueltig: "wan.zUngueltig", platzhalter: "wan.zPlatzhalter" }[zustand];
    // Nutzungsbedingungen sind freiwillig: Ohne sie fehlt nichts.
    var frei = art === "nutzungsbedingungen";
    if (frei && !r) warnung = null;
    return h("div", { class: "wan-recht", "data-k": "wan-recht-" + art, "data-zustand": zustand },
      B.einstellung({ id: "wan-recht-" + art, titel: name,
        text: warnung ? h("span", { class: "wan-warnung", "data-k": "wan-recht-hinweis-" + art }, icon("warning-circle"), h("span", null, t(warnung))) : r && r.url ? t("wan.zUrl", { u: r.url }) : frei && !r ? t("wan.freiwillig") : null,
        steuerung: h("div", { class: "wan-feld" },
          h("select", { class: "input", "aria-label": t("wan.seiteFuer", { n: name }), "data-k": "wan-recht-" + art + "-wahl", disabled: !!re.laeuft || null,
            onChange: function (e) { rechtSetzen(art, e.target.value || null); } },
            h("option", { value: "", selected: !(r && r.seite) || null }, t("wan.keineSeite")),
            (w.seiten || []).map(function (x) { return h("option", { value: x.id, selected: (r && r.seite === x.id) || null }, x.titel + " (" + x.slug + ")"); })),
          h("div", { class: "wan-knoepfe", "data-align": "start" },
            seite ? h("a", { class: "btn btn-ghost pb-umrandet", href: P.adresse("text", seite.id), "data-k": "wan-recht-" + art + "-oeffnen" }, t("wan.oeffnen")) : null,
            frei && r && r.seite ? null : B.knopf({ icon: "file-plus", text: t(frei ? "wan.seiteAnlegen" : r && r.seite && zustand !== "platzhalter" ? "wan.neuAusVorlage" : "wan.ausVorlage"), k: "wan-recht-" + art + "-vorlage",
              klasse: "pb-umrandet", aus: (!frei && !vollstaendig(w)) || !!re.laeuft, onClick: function () { rechtAnlegen(art); } }))) }),
      re.neu && re.neu.art === art ? B.hinweis({ icon: "magnifying-glass", k: "wan-recht-pruefen-" + art, text: t("wan.pruefen") }) : null);
  }
  function rechtAbschnitt(w) {
    return abschnitt("wan-recht", t("wan.recht"), t("wan.rechtText"), [
      h("div", { class: "wse-form" }, rechtsseite(w, "impressum"), rechtsseite(w, "datenschutz"), rechtsseite(w, "nutzungsbedingungen")),
      vollstaendig(w) ? null : h("p", { class: "wa-klein", "data-k": "wan-vorlage-fehlt" }, t("wan.vorlageFehlt"))]);
  }

  // ------------------------------------------------------------ Kontaktformular
  function kfDaten(neu) { return B.daten("wkf", "website_kontaktformular_lesen", {}, neu); }
  function kfWert() { var e = kfDaten(); return e && e.status === "ok" ? e.wert : null; }
  /** Der nächste fehlende Schritt bis zur Annahme: Webspace, Briefkasten auf dem Webspace, Probe. */
  function zustandHinweis(st) {
    if (st.annahme) return B.hinweis({ icon: "check-circle", k: "wkf-annahme", text: t("wkf.annahmeText"), link: { text: t("wkf.zumBriefkasten"), ziel: ["briefkasten"], k: "wkf-zum-briefkasten" } });
    if (!st.webspace) return B.hinweis({ icon: "hard-drives", k: "wkf-ohne-webspace", text: t("wkf.ohneWebspace"), link: { text: t("wkf.zumWebspace"), ziel: ["website", "webspace"], k: "wkf-zum-webspace" } });
    if (!st.bereit) return B.hinweis({ icon: "paper-plane-tilt", k: "wkf-ohne-briefkasten", text: t("wkf.ohneBriefkasten"), link: { text: t("wkf.zumWebspace"), ziel: ["website", "webspace"], k: "wkf-zum-webspace" } });
    return B.hinweis({ icon: "clock", k: "wkf-ohne-probe", text: t("wkf.ohneProbe"), link: { text: t("wkf.zumBriefkasten"), ziel: ["briefkasten"], k: "wkf-zum-briefkasten" } });
  }
  // Die Adresse geht gleich in den Briefkasten auf dem Webspace, darum erst, wenn man das Feld verlässt.
  var kf = selbst({ k: "wkf",
    stand: function () { var v = kfWert(); return v && { empfaenger: v.empfaenger || "" }; },
    befehl: function (k, wert) { return Verbindung.befehl("website_kontaktformular_setzen", { empfaenger: wert }); },
    antwort: function (r) { if (r) P.zustand.daten.wkf = { status: "ok", wert: r }; } });
  function benachrichtigung() {
    return zeile(kf, "empfaenger", { id: "wkf-bn", k: "wkf-benachrichtigung", titel: t("wkf.bn"), text: t("wkf.bnText"), beschreibung: "wkf-empfaenger-hilfe",
      attr: { type: "text", inputmode: "email", autocapitalize: "none", autocomplete: "email", spellcheck: "false", maxlength: "254", placeholder: "redaktion@example.org", "aria-labelledby": null, "aria-label": t("wkf.bnAdresse") },
      unter: h("span", { class: "wa-klein", id: "wkf-empfaenger-hilfe" }, t("wkf.bnHilfe")) });
  }
  function kontaktAbschnitt() {
    return abschnitt("wan-kontakt", t("wkf.titel"), t("wkf.text"), B.jeNach(kfDaten(), t("wkf.titel"), function (v) {
      return h("div", { class: "wse-form" }, zustandHinweis(v.status),
        B.einstellung({ k: "wkf-seiten", titel: t("wkf.aufSeiten"),
          text: v.seiten.length && !v.status.datenschutzSeite ? h("span", { class: "wan-warnung", "data-k": "wkf-ohne-datenschutz" }, icon("warning-circle"), h("span", null, t("wkf.ohneDatenschutz"))) : null,
          steuerung: h("div", { class: "wan-feld" }, h("span", null, v.seiten.length ? v.seiten.map(function (s, i) {
            return [i ? ", " : null, h("a", { href: P.adresse("text", s.id) }, s.titel), " (" + s.slug + ")"];
          }) : t("wkf.aufKeiner"))) }),
        benachrichtigung());
    }));
  }

  // ------------------------------------------------------------ Zugriff
  function zugriffAbschnitt() {
    var e = B.daten("webVeroeff", "website_veroeffentlichung");
    return abschnitt("wan-zugriff", t("wan.zugriff"), t("wse.zugriffText"),
      B.jeNach(e, t("wan.zugriff"), function (v) { return h("div", { class: "wse-gruppe", "data-k": "ws-zugriff-karte" }, P.websiteOptionen.zugriff(v || {})); }));
  }

  // ------------------------------------------------------------ Wartungsmodus
  // Wirkt sofort (website_optionen_setzen {wartung, wartungText}): Der Kern baut neu und überträgt.
  var wa = selbst({ k: "wwa",
    stand: function () { var w = geladen("website"); return w && { text: w.wartungText || "" }; },
    befehl: function (k, wert) { return Verbindung.befehl("website_optionen_setzen", { wartungText: wert }); },
    antwort: function (r) { if (r) P.websiteStand.website({ wartung: r.wartung, wartungText: r.wartungText }); } });
  var waLaeuft = null;
  function wartungSchalten(an) {
    if (waLaeuft != null) return;
    waLaeuft = an; P.planen();
    Verbindung.befehl("website_optionen_setzen", { wartung: an }).then(function (r) {
      waLaeuft = null; P.websiteStand.website({ wartung: r.wartung, wartungText: r.wartungText }); P.veroeff.auffrischen(); P.planen();
      B.toast(t(an ? "wan.wartungAn" : "wan.wartungAus"));
    }, function (f) { waLaeuft = null; P.planen(); B.fehlerToast(f); });
  }
  function wartungAbschnitt(w) {
    var an = waLaeuft != null ? waLaeuft : !!w.wartung;
    return abschnitt("wan-wartung", t("wan.wartung"), t("wan.wartungText"), h("div", { class: "wse-form", "data-k": "wan-wartung-karte", "data-an": an ? "1" : null },
      B.einstellung({ id: "wan-wartung-schalter", titel: t("wan.wartungSchalter"), text: an && !w.veroeffentlicht ? t("wan.wartungNichts") : null, steuerung: B.schalter(an, wartungSchalten, t("wan.wartungSchalter"), waLaeuft != null, "wan-wartung-an") }),
      zeile(wa, "text", { id: "wan-wartung-satz", titel: t("wan.wartungSatz"), text: t("wan.wartungSatzText"), mehrzeilig: true, attr: { rows: "3", maxlength: "500", placeholder: t("wan.wartungVorgabe") } })));
  }

  // ------------------------------------------------------------ Seite
  // Neuladen oder Schließen fragt nach, solange ein Feld nicht gespeichert ist.
  function offen() { return beschaeftigt() || FORMULARE.some(function (z) { return Object.keys(z.entwurf).some(z.offen); }); }
  P.ungespeichert("website-angaben", offen);

  P.stil("wan", [
    ".wan{display:flex;flex-direction:column;gap:40px}",
    ".wan-abschnitt{display:flex;flex-direction:column;gap:14px}",
    ".wan-knoepfe{display:flex;flex-wrap:wrap;gap:8px}",
    ".wan-warnung{display:flex;gap:6px;align-items:flex-start;color:var(--color-text)}",
    ".wan-warnung>i{flex:none;font-size:16px;margin-top:1px;color:var(--pub-warning)}",
    ".wan-feld{display:flex;flex-direction:column;gap:6px;width:420px;max-width:100%}",
    ".wan-feld>.input{width:100%;box-sizing:border-box}",
    ".wan-feld>textarea{resize:vertical;min-height:72px;font:inherit;line-height:1.5}",
    ".wan-feld>.wse-zaehler{align-self:flex-end}",
    ".wan-feld>.pb-umrandet{align-self:flex-start}",
    ".wan-feld>[aria-invalid=true]{border-color:var(--pub-danger);border-width:2px}",
    ".wan-fehler{display:flex;gap:6px;align-items:flex-start;margin:0;font-size:13px;line-height:1.45;font-weight:600;color:var(--pub-danger)}",
    ".wan-fehler>i{flex:none;font-size:16px;margin-top:1px}"
  ].join("\n"));

  P.websiteAngaben = {
    /** Steht noch eine Eingabe da, die nicht gespeichert ist? */
    offen: offen,
    /** Lässt Eingaben fallen, die der Kern nicht annahm („Nicht speichern“, app/schliessen.js). */
    verwerfen: function () {
      FORMULARE.forEach(function (z) {
        Object.keys(z.uhr).forEach(function (k) { clearTimeout(z.uhr[k]); delete z.uhr[k]; });
        z.entwurf = {}; z.gesichert = {}; z.fehler = {};
      });
    },
    /** Schickt ab, was noch offen ist, und wartet, bis nichts mehr unterwegs ist (vor dem Veröffentlichen). */
    sichern: function () {
      offenesAbschicken();
      return new Promise(function (fertig) { if (beschaeftigt()) WARTEND.push(fertig); else fertig(); });
    },
    /** Beim Betreten neu laden, was sich inzwischen geändert haben kann. */
    betreten: function (websiteDaten) {
      laden = websiteDaten;
      websiteDaten("website", {}, true); B.daten("webVeroeff", "website_veroeffentlichung", {}, true); kfDaten(true);
    },
    /** g = {e (website_lesen), s (Website), webSeite (Seite mit „Veröffentlichen · n“ aus website.js),
     *  websiteDaten} */
    seite: function (g) {
      var s = g.s, stand = s ? speicherstand() : null, handy = B.breite() === "handy";
      laden = g.websiteDaten || laden;
      // Auf dem Handy zeigt der Kopf keinen Speicherstand (sonst nur im Menü „…“). Ohne Knopf zum
      // Speichern muss er zu sehen sein: Dort steht er in der Zeile unter dem Titel.
      var zeileOben = handy && stand ? [h("span", { class: "pb-stand", role: "status", "data-k": stand.k, "data-fehler": stand.fehler ? "1" : null }, icon(stand.icon), stand.text)] : null;
      return g.webSeite({
        titel: t("wan.titel"), scroll: "web-angaben", stand: handy ? null : stand, kontext: zeileOben,
        inhaltAttr: { class: "web-inhalt web-einst-seite wan", "data-bereich": "angaben", "data-k": "web-angaben" },
        inhalt: s ? [websiteAbschnitt(), angabenAbschnitt(s), rechtAbschnitt(s), kontaktAbschnitt(), zugriffAbschnitt(), wartungAbschnitt(s)]
          : B.jeNach(g.e, t("wan.titel"), function () { return null; })
      });
    }
  };
})();
