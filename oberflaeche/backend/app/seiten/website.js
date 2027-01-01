/* Publisher · Website (ab 0.5.0 nach docs/ENTWURF-0.5.0.md; ab 0.25.0 nach docs/ENTWURF-0.25.0.md E12;
 * ab Etappe 2c von docs/VEREINFACHUNG.md sind Seiten Texte, ab Etappe 4 hat der Bereich vier Seiten).
 * Jede Seite des Bereichs ist eine Seite im Rahmen (B.seite). In der Seitenleiste stehen (Register,
 * navigation.js) Übersicht, Seiten, Aussehen, Angaben und Webspace. Website › Seiten baut
 * website_seiten.js: alle Seiten in der Reihenfolge des Menüs, „Neue Seite“. Website › Aussehen hat fünf
 * Reiter (Theme, Farben und Schrift, Kopf und Menü, Blog, Fuß), daneben die Vorschau des Entwurfs; Logo und
 * Fuß baut website_aufbau.js, das eigene Design website_design.js. Website › Angaben baut
 * website_angaben.js, die Übersicht website_uebersicht.js. Eine Seite der Website ist ein Text mit dem Ort
 * „Seite der Website“ (app/textstatus.js): Geschrieben wird sie im Texteditor, Adresse und Startseite
 * stehen dort unter Veröffentlichung; ins Menü kommt sie von selbst. `/admin/website/vorschau/<seite>` zeigt
 * den Entwurf (oder die veröffentlichte Fassung), gebaut wie die Website aus denselben Theme-Dateien, in
 * eigener Herkunft (iframe auf <vorschau>/_entwurf/<pfad>, website_lesen.vorschau; die erzeugte
 * Website unter website_lesen.vorschauWebsite).
 *
 * Wege: /admin/website (Übersicht) · /admin/website/seiten (P.websiteSeiten; …/neu öffnet „Neue Seite“) ·
 * /admin/website/vorschau[/<seiteId>] · /admin/website/aussehen (Theme), …/aussehen/farben, …/kopf, …/blog,
 * …/fuss · /admin/website/angaben (P.websiteAngaben) · /admin/website/webspace (P.webspace,
 * website_webspace.js). Die alten Wege /admin/website/gestaltung/… und /admin/website/blog/… führen zum
 * passenden Reiter (die Menüs zu Website › Seiten), /admin/website/einstellungen/… und
 * /admin/website/kontaktformular/… zu den Angaben; beide springen zum Abschnitt (umleiten, P.websiteFokus).
 * Ein alter Weg /admin/website/seiten/<id> öffnet den Text dieser Seite, jeder andere unbekannte Weg unter
 * /admin/website die Übersicht.
 *
 * Eine Website hat genau eine Sprache, website.sprache (E33); P.websiteSprache() nennt sie.
 *
 * Befehle:
 *  website_lesen {fassung?: "veroeffentlicht"} → Website =
 *    {name, adresse, theme, farben:{schema, eigene:{hintergrund, text, akzent}},
 *     seiten:[Seite], blog:{seiteId|null, layout}, veroeffentlicht (Zeitpunkt|null), zugriff, angaben,
 *     aufbau (website_aufbau.js), texte?:[textId] (nur in der veröffentlichten Fassung: die damals
 *     veröffentlichten Beiträge)}
 *    Seite = {id (des Texts), titel, slug ("/" für die Startseite, sonst "/<slug>"), beschreibung,
 *             schutz:{aktiv, gesetzt, neuSetzen}, revision, startseite}
 *    theme ∈ sentimental|linie|satz|fluss|atelier|portfolio (die sechs kuratierten Themes, docs/VEREINFACHUNG.md
 *      Etappe 3); farben.schema ∈ papier|kreide|sand|druck|fjord|nacht|klar|eigen
 *    themes:[{kennung, name, beschreibung}], vorschau (Adresse der Vorschau des Entwurfs,
 *      <herkunft der vorschau>/_entwurf), vorschauWebsite (Herkunft der Vorschau, darunter die
 *      erzeugte Website)
 *    blog.layout ∈ liste|raster („Karten“; ältere Stände: magazin wird raster, index wird liste)
 *  · website_theme_setzen {theme} → {theme} (ein Aussehen je Theme, docs/VEREINFACHUNG.md Etappe 3)
 *  website_farben_setzen {schema, eigene?} → farben · website_blog_setzen {seiteId?, layout?} → blog
 *    (seiteId: eine Seite, also ein Text mit Ort „seite“)
 *  website_veroeffentlichung → {zuletzt, nummer, zugriff, zugriffPasswort, aenderungen:[Änderung], texte}
 *    Änderung = {art: seite|seite_neu|seite_geloescht|blog|theme|farben|einstellungen|favicon, seiteId?, titel?}
 *      oder {art: "menue"} oder {art: "rahmen", felder: [logo|recht|sozial|kontakt]}
 *      oder {art: "texte", texte:[{textId, titel, aenderung: neu|revision|zurueckgenommen}]};
 *    texte: die wartenden Texte [{textId, titel, aenderung: neu|ort|revision|entfernen|zeitpunkt,
 *      zurueckgehalten, erscheintAm?}]
 *  werkstatt_website_herunterladen → {gespeichert, dateien, zuGross} (das Paket für Anbieter ohne SFTP über
 *    „Speichern unter“, Website › Webspace; ohne Programmfenster ein Link auf GET /api/website/paket)
 *  website_veroeffentlichen {zurueckhalten?, versatzMinuten?} → wie website_veroeffentlichung
 *    (versatzMinuten: Versatz der Ortszeit zur UTC, für das Datum neuer Beiträge)
 *    (dazu bericht {seiten, texte, medien, warnungen}); Bilder aus Texten gehen ab 0.9.0 ohne
 *    eigene Bestätigung mit (gemeinsamer Bestand; bis 0.8.4 „Bilder bestätigen“)
 *  Menü, Logo, Fuß und Pflichtangaben baut website_aufbau.js (website_menue_setzen,
 *    website_rahmen_setzen, POST /api/website/logo).
 *  Zugriff (wirkt sofort) und Favicon baut website_optionen.js; dort stehen
 *    website_zugriff_setzen, POST /api/website/favicon und website_favicon_* mit ihren Formen.
 *    website_lesen liefert dazu publisherHinweis und favicon.
 * Texte kommen aus `texte_liste`, ihr Ort ist `text_website_setzen` (app/textstatus.js); die
 * Blogseite prüft text_lesen (hat sie eine Textliste?) und ergänzt sie mit text_speichern.
 * „Website ansehen“ (Übersicht) öffnet die veröffentlichte Website. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("web", {
    de: {
      titel: "Website",
      gesichert: "Entwurf gespeichert", gesichertUm: "Entwurf automatisch gespeichert um {zeit}", sichert: "Wird gespeichert …",
      veroeffentlichen: "Veröffentlichen", texte: "Texte",
      desktop: "Computer", tablet: "Tablet", smartphone: "Handy",

      vMehr: "Mehr erfahren", vKontakt: "Kontakt",
      aktiv: "Aktiv", aktivieren: "Aktivieren", themeAktivieren: "{n} aktivieren", themeAktiviert: "Theme „{n}“ aktiviert.",
      farbschema: "Farbschema", eigeneFarben: "Eigene Farben", untenFestlegen: "Unten festlegen", hintergrund: "Hintergrund", textfarbe: "Text", akzent: "Akzent", eigeneHinweis: "Flächen, Linien und Abstufungen entstehen aus diesen drei Farben.",
      th_linie: "Große Grotesk-Zeile, breites Bild, keine Rundungen.", th_satz: "Zentrierte Lesespalte für lange Texte.", th_fluss: "Weiche Karten, große Rundungen.", th_atelier: "Weißer Raum: große, ganze Bilder, viel Luft.", th_portfolio: "Werkraster: quadratische Kacheln, großer Name.", th_sentimental: "Ruhig und hell: Serifenschrift, feine Linien.",
      sc_papier: "Papierweiß, Cyan", sc_kreide: "Weiß, reines Schwarz", sc_sand: "Creme, Ocker", sc_druck: "Hellgrau, Magenta", sc_fjord: "Blaugrau, Petrol", sc_nacht: "Dunkel, warmes Gold", sc_klar: "Weiß, Schiefer, Petrol",
      vorschauStart: "Start", essay: "Essay",
      blogText: "Auf der Blogseite erscheinen alle veröffentlichten Texte, neueste zuerst. Auf anderen Seiten zeigt die Textliste nur die drei neuesten.",
      blogseite: "Blogseite", keinBlog: "Kein Blog", blogOk: "Alle veröffentlichten Texte erscheinen auf „{t}“ ({s}).", blogOhne: "Ohne Blogseite erscheinen Texte nur in Textlisten auf einzelnen Seiten.",
      blogFehlt: "„{t}“ enthält noch keine Textliste.", textlisteEinfuegen: "Textliste einfügen", textlisteEingefuegt: "Textliste auf „{t}“ eingefügt.", blogLayout: "Blog-Layout", layoutGesetzt: "Blog-Layout „{n}“.", blogGesetzt: "Blogseite: „{n}“.", blogAus: "Kein Blog mehr.",
      blogseiteBearbeiten: "Blogseite bearbeiten", alleTexte: "Alle Texte",
      ly_liste: "Liste", ly_raster: "Karten",
      lyd_liste: "Bild links, Anriss rechts. Für Beiträge, die man anlesen möchte.", lyd_raster: "Karten mit Bild nebeneinander. Für Texte mit starken Bildern.",
      jetztVeroeff: "Jetzt veröffentlichen", zuletzt: "Zuletzt veröffentlicht: {z}", nie: "Noch nie veröffentlicht", ansehen: "Ansehen", offen: "{n} unveröffentlichte Änderungen", offen1: "1 unveröffentlichte Änderung",
      ae_seite: "Seite „{t}“", ae_seite_neu: "Neue Seite „{t}“", ae_seite_geloescht: "Seite „{t}“ gelöscht", ae_texte: "Veröffentlichte Texte geändert", ae_blog: "Blogeinstellungen geändert", ae_theme: "Theme „{t}“ aktiviert", ae_farben: "Farbschema „{t}“", ae_einstellungen: "Grunddaten der Website geändert", ae_textliste: "Texte: {l}", at_neu: "„{t}“ neu", at_revision: "„{t}“ überarbeitet", at_zurueckgenommen: "„{t}“ zurückgenommen",
      zPw: "Passwort für die ganze Website", zPwSetzen: "Passwort setzen", zPwNeu: "Neues Passwort setzen", zPwGesetzt: "Ein Passwort ist gesetzt. Anmeldename: {n}.", zPwNeuFeld: "Neues Passwort", zName: "Anmeldename", zNameRegel: "Der Anmeldename braucht 1 bis 64 Zeichen: Buchstaben ohne Umlaute, Ziffern, Punkt, Unterstrich oder Bindestrich.", zNameToast: "Anmeldename geändert.", zPwRegel: "Mindestens 12 Zeichen, höchstens 72 Bytes (Umlaute und Sonderzeichen zählen doppelt oder mehr).", zPwZuKurz: "Noch zu kurz: mindestens 12 Zeichen.", zPwZuLang: "Zu lang: höchstens 72 Bytes. Umlaute und Sonderzeichen zählen doppelt oder mehr.", zPwFehltTitel: "Passwort für die ganze Website neu setzen", zPwFehlt: "Seit 1.0.0 prüft der Webserver das Passwort selbst; ein Passwort aus einer früheren Fassung gilt nicht mehr. Bis ein neues gesetzt ist, überträgt Publisher die Website nicht auf den Webspace.", zSpeichern: "Speichern", zPwToast: "Passwortschutz für die Website aktiv.",
      prOhne: "Ohne Beschreibung für Suchmaschinen: {l}", prOk: "Alle Seiten im Menü haben Titel und Beschreibung.",
      prSchutz: "Verschlüsselt, aber ohne gültiges Passwort: {l}", prSchutzOk: "Verschlüsselte Seiten und Beiträge haben ein Passwort.",
      zWer: "Wer die Website sehen darf", z_oeffentlich: "Öffentlich", z_passwort: "Passwortgeschützt",
      zh_oeffentlich: "Ohne Anmeldung erreichbar. Kopien bleiben auch nach einer Rücknahme im Umlauf.", zh_passwort: "Der Webserver fragt bei jedem Abruf nach Anmeldename und Passwort, auch bei Bildern und Downloads (HTTP-Anmeldung über .htaccess, für Apache und LiteSpeed). Dafür muss der Webspace eingerichtet sein.",
      veroeffToast: "Veröffentlicht. Publisher überträgt die Website jetzt auf den Webspace.", veroeffOhneWebspace: "Veröffentlicht, aber noch nicht online: Verbinde zuerst deinen Webspace.",
      veroeffNichtHoch: "Veröffentlicht, aber noch nicht auf dem Webspace. Unter Webspace steht, warum.", webspaceVerbinden: "Webspace verbinden", zumWebspace: "Zum Webspace",
      zurueck: "Zurück zum Bearbeiten",
      nochNicht: "Die Website ist noch nicht veröffentlicht.", nochNichtText: "Mit „Veröffentlichen“ oben rechts gibst du den ersten Stand frei.",
      // Die Vorschau mit dem Renderer der Website (ab 0.2.0).
      vFassung: "Fassung", vEntwurf: "Entwurf", vVeroeff: "Veröffentlicht", vGeraet: "Gerät", vNeuerTab: "In neuem Tab öffnen", vRahmen: "Vorschau der Website: {f}, {g}",
      vHinweisEntwurf: "Der Entwurf, gebaut wie die Website aus denselben Theme-Dateien: gleiche Bilder, Ausschnitte und Proportionen. Er bleibt auf diesem Rechner und ist nur für dich sichtbar; Formulare senden nichts.",
      vHinweisVeroeff: "Die veröffentlichte Website, wie Besucherinnen und Besucher sie sehen."
    },
    en: {
      titel: "Website",
      gesichert: "Draft saved", gesichertUm: "Draft saved automatically at {zeit}", sichert: "Saving …",
      veroeffentlichen: "Publish", texte: "Texts",
      desktop: "Desktop", tablet: "Tablet", smartphone: "Phone",

      vMehr: "Learn more", vKontakt: "Contact",
      aktiv: "Active", aktivieren: "Activate", themeAktivieren: "Activate {n}", themeAktiviert: "Theme “{n}” activated.",
      farbschema: "Colour scheme", eigeneFarben: "Custom colours", untenFestlegen: "Set below", hintergrund: "Background", textfarbe: "Text", akzent: "Accent", eigeneHinweis: "Surfaces, lines and shades are derived from these three colours.",
      th_linie: "Large grotesque line, wide image, no rounding.", th_satz: "Centred reading column for long texts.", th_fluss: "Soft cards, large rounding.", th_atelier: "White space: large, uncropped images, lots of air.", th_portfolio: "Work grid: square tiles, large name.", th_sentimental: "Calm and bright: serif type, fine lines.",
      sc_papier: "Paper white, cyan", sc_kreide: "White, pure black", sc_sand: "Cream, ochre", sc_druck: "Light grey, magenta", sc_fjord: "Blue grey, petrol", sc_nacht: "Dark, warm gold", sc_klar: "White, slate, petrol",
      vorschauStart: "Home", essay: "Essay",
      blogText: "The blog page shows all published texts, newest first. On other pages the text list shows only the three newest.",
      blogseite: "Blog page", keinBlog: "No blog", blogOk: "All published texts appear on “{t}” ({s}).", blogOhne: "Without a blog page, texts only appear in text lists on individual pages.",
      blogFehlt: "“{t}” does not contain a text list yet.", textlisteEinfuegen: "Insert text list", textlisteEingefuegt: "Text list inserted on “{t}”.", blogLayout: "Blog layout", layoutGesetzt: "Blog layout “{n}”.", blogGesetzt: "Blog page: “{n}”.", blogAus: "No blog any more.",
      blogseiteBearbeiten: "Edit blog page", alleTexte: "All texts",
      ly_liste: "List", ly_raster: "Cards",
      lyd_liste: "Image left, teaser right. For articles readers want to skim.", lyd_raster: "Cards with images side by side. For texts with strong images.",
      jetztVeroeff: "Publish now", zuletzt: "Last published: {z}", nie: "Never published", ansehen: "View", offen: "{n} unpublished changes", offen1: "1 unpublished change",
      ae_seite: "Page “{t}”", ae_seite_neu: "New page “{t}”", ae_seite_geloescht: "Page “{t}” deleted", ae_texte: "Published texts changed", ae_blog: "Blog settings changed", ae_theme: "Theme “{t}” activated", ae_einstellungen: "Website basics changed", ae_textliste: "Texts: {l}", at_neu: "“{t}” new", at_revision: "“{t}” revised", at_zurueckgenommen: "“{t}” withdrawn",
      zPw: "Password for the whole website", zPwSetzen: "Set password", zPwNeu: "Set a new password", zPwGesetzt: "A password is set. User name: {n}.", zPwNeuFeld: "New password", zName: "User name", zNameRegel: "The user name needs 1 to 64 characters: letters without accents, digits, full stop, underscore or hyphen.", zNameToast: "User name changed.", zPwRegel: "At least 12 characters, at most 72 bytes (accented letters and symbols count double or more).", zPwZuKurz: "Too short: at least 12 characters.", zPwZuLang: "Too long: at most 72 bytes. Accented letters and symbols count double or more.", zPwFehltTitel: "Set the password for the whole website again", zPwFehlt: "Since 1.0.0 the web server checks the password itself; a password from an earlier version no longer applies. Until a new one is set, Publisher does not transfer the website to the web space.", zSpeichern: "Save", zPwToast: "Password protection for the website is active.", ae_farben: "Colour scheme “{t}”",
      prOhne: "No description for search engines: {l}", prOk: "All pages in the menu have a title and description.",
      prSchutz: "Encrypted, but without a valid password: {l}", prSchutzOk: "Encrypted pages and posts have a password.",
      zWer: "Who may see the website", z_oeffentlich: "Public", z_passwort: "Password protected",
      zh_oeffentlich: "Reachable without signing in. Copies stay in circulation even after withdrawal.", zh_passwort: "The web server asks for a user name and password on every request, including images and downloads (HTTP authentication via .htaccess, for Apache and LiteSpeed). This requires a web space that is set up.",
      veroeffToast: "Published. Publisher is now transferring the website to the web space.", veroeffOhneWebspace: "Published, but not online yet: connect your web space first.",
      veroeffNichtHoch: "Published, but not on the web space yet. The Web space page says why.", webspaceVerbinden: "Connect web space", zumWebspace: "Open web space",
      zurueck: "Back to editing",
      nochNicht: "The website has not been published yet.", nochNichtText: "Release the first version with “Publish” at the top right.",
      vFassung: "Version", vEntwurf: "Draft", vVeroeff: "Published", vGeraet: "Device", vNeuerTab: "Open in new tab", vRahmen: "Website preview: {f}, {g}",
      vHinweisEntwurf: "The draft, built like the website from the same theme files: same images, crops and proportions. It stays on this computer and only you can see it; forms send nothing.",
      vHinweisVeroeff: "The published website as visitors see it."
    },
    fr: {
      titel: "Site web",
      gesichert: "Brouillon enregistré", gesichertUm: "Brouillon enregistré automatiquement à {zeit}", sichert: "Enregistrement …",
      veroeffentlichen: "Publier", texte: "Textes",
      desktop: "Ordinateur", tablet: "Tablette", smartphone: "Mobile",

      vMehr: "En savoir plus", vKontakt: "Contact",
      aktiv: "Actif", aktivieren: "Activer", themeAktivieren: "Activer {n}", themeAktiviert: "Thème « {n} » activé.",
      farbschema: "Palette de couleurs", eigeneFarben: "Couleurs personnalisées", untenFestlegen: "À définir ci-dessous", hintergrund: "Fond", textfarbe: "Texte", akzent: "Accent", eigeneHinweis: "Surfaces, lignes et nuances découlent de ces trois couleurs.",
      th_linie: "Grande ligne linéale, image large, sans arrondis.", th_satz: "Colonne de lecture centrée pour les textes longs.", th_fluss: "Cartes douces, grands arrondis.", th_atelier: "Espace blanc : grandes images entières, beaucoup d’air.", th_portfolio: "Grille d’œuvres : vignettes carrées, grand nom.", th_sentimental: "Calme et clair : caractères à empattement, lignes fines.",
      sc_papier: "Blanc papier, cyan", sc_kreide: "Blanc, noir pur", sc_sand: "Crème, ocre", sc_druck: "Gris clair, magenta", sc_fjord: "Gris bleu, pétrole", sc_nacht: "Sombre, or chaud", sc_klar: "Blanc, ardoise, pétrole",
      vorschauStart: "Accueil", essay: "Essai",
      blogText: "La page blog affiche tous les textes publiés, du plus récent au plus ancien. Sur les autres pages, la liste n’affiche que les trois derniers.",
      blogseite: "Page blog", keinBlog: "Pas de blog", blogOk: "Tous les textes publiés apparaissent sur « {t} » ({s}).", blogOhne: "Sans page blog, les textes n’apparaissent que dans des listes sur certaines pages.",
      blogFehlt: "« {t} » ne contient pas encore de liste de textes.", textlisteEinfuegen: "Insérer une liste de textes", textlisteEingefuegt: "Liste de textes insérée sur « {t} ».", blogLayout: "Mise en page du blog", layoutGesetzt: "Mise en page du blog « {n} ».", blogGesetzt: "Page blog : « {n} ».", blogAus: "Plus de blog.",
      blogseiteBearbeiten: "Modifier la page blog", alleTexte: "Tous les textes",
      ly_liste: "Liste", ly_raster: "Cartes",
      lyd_liste: "Image à gauche, chapeau à droite. Pour les articles qu’on veut parcourir.", lyd_raster: "Cartes avec image côte à côte. Pour des textes avec des images fortes.",
      jetztVeroeff: "Publier maintenant", zuletzt: "Dernière publication : {z}", nie: "Jamais publié", ansehen: "Voir", offen: "{n} modifications non publiées", offen1: "1 modification non publiée",
      ae_seite: "Page « {t} »", ae_seite_neu: "Nouvelle page « {t} »", ae_seite_geloescht: "Page « {t} » supprimée", ae_texte: "Textes publiés modifiés", ae_blog: "Paramètres du blog modifiés", ae_theme: "Thème « {t} » activé", ae_einstellungen: "Informations de base du site modifiées", ae_textliste: "Textes : {l}", at_neu: "« {t} » nouveau", at_revision: "« {t} » révisé", at_zurueckgenommen: "« {t} » retiré",
      zPw: "Mot de passe pour tout le site", zPwSetzen: "Définir le mot de passe", zPwNeu: "Définir un nouveau mot de passe", zPwGesetzt: "Un mot de passe est défini. Identifiant : {n}.", zPwNeuFeld: "Nouveau mot de passe", zName: "Identifiant", zNameRegel: "L’identifiant compte de 1 à 64 caractères : lettres sans accents, chiffres, point, tiret bas ou trait d’union.", zNameToast: "Identifiant modifié.", zPwRegel: "Au moins 12 caractères, au plus 72 octets (les lettres accentuées et les symboles comptent double ou plus).", zPwZuKurz: "Trop court : au moins 12 caractères.", zPwZuLang: "Trop long : au plus 72 octets. Les lettres accentuées et les symboles comptent double ou plus.", zPwFehltTitel: "Redéfinir le mot de passe du site entier", zPwFehlt: "Depuis 1.0.0, le serveur web vérifie lui-même le mot de passe ; un mot de passe d’une version antérieure ne vaut plus. Tant qu’un nouveau n’est pas défini, Publisher ne transfère pas le site vers l’hébergement.", zSpeichern: "Enregistrer", zPwToast: "Protection par mot de passe du site active.", ae_farben: "Palette « {t} »",
      prOhne: "Sans description pour les moteurs de recherche : {l}", prOk: "Toutes les pages du menu ont un titre et une description.",
      prSchutz: "Chiffré, mais sans mot de passe valide : {l}", prSchutzOk: "Les pages et articles chiffrés ont un mot de passe.",
      zWer: "Qui peut voir le site", z_oeffentlich: "Public", z_passwort: "Protégé par mot de passe",
      zh_oeffentlich: "Accessible sans connexion. Les copies restent en circulation même après un retrait.", zh_passwort: "Le serveur web demande un identifiant et un mot de passe à chaque accès, y compris pour les images et les téléchargements (authentification HTTP via .htaccess, pour Apache et LiteSpeed). Il faut pour cela un hébergement configuré.",
      veroeffToast: "Publié. Publisher transfère maintenant le site vers l’hébergement.", veroeffOhneWebspace: "Publié, mais pas encore en ligne : connecte d’abord ton hébergement.",
      veroeffNichtHoch: "Publié, mais pas encore sur l’hébergement. La page Hébergement indique pourquoi.", webspaceVerbinden: "Connecter l’hébergement", zumWebspace: "Voir l’hébergement",
      zurueck: "Retour à l’édition",
      nochNicht: "Le site n’est pas encore publié.", nochNichtText: "Avec « Publier » en haut à droite, tu valides la première version.",
      vFassung: "Version", vEntwurf: "Brouillon", vVeroeff: "Publié", vGeraet: "Appareil", vNeuerTab: "Ouvrir dans un nouvel onglet", vRahmen: "Aperçu du site : {f}, {g}",
      vHinweisEntwurf: "Le brouillon, construit comme le site à partir des mêmes fichiers de thème : mêmes images, cadrages et proportions. Il reste sur cet ordinateur, visible uniquement pour toi ; les formulaires n’envoient rien.",
      vHinweisVeroeff: "Le site publié, tel que les visiteurs le voient."
    },
    es: {
      titel: "Sitio web",
      gesichert: "Borrador guardado", gesichertUm: "Borrador guardado automáticamente a las {zeit}", sichert: "Guardando …",
      veroeffentlichen: "Publicar", texte: "Textos",
      desktop: "Ordenador", tablet: "Tableta", smartphone: "Móvil",

      vMehr: "Saber más", vKontakt: "Contacto",
      aktiv: "Activo", aktivieren: "Activar", themeAktivieren: "Activar {n}", themeAktiviert: "Tema «{n}» activado.",
      farbschema: "Esquema de colores", eigeneFarben: "Colores propios", untenFestlegen: "Definir abajo", hintergrund: "Fondo", textfarbe: "Texto", akzent: "Acento", eigeneHinweis: "Superficies, líneas y matices se derivan de estos tres colores.",
      th_linie: "Gran línea de palo seco, imagen ancha, sin redondeos.", th_satz: "Columna de lectura centrada para textos largos.", th_fluss: "Tarjetas suaves, redondeos grandes.", th_atelier: "Espacio blanco: imágenes grandes y enteras, mucho aire.", th_portfolio: "Cuadrícula de obras: mosaicos cuadrados, nombre grande.", th_sentimental: "Tranquilo y claro: letra con serifa, líneas finas.",
      sc_papier: "Blanco papel, cian", sc_kreide: "Blanco, negro puro", sc_sand: "Crema, ocre", sc_druck: "Gris claro, magenta", sc_fjord: "Gris azulado, petróleo", sc_nacht: "Oscuro, oro cálido", sc_klar: "Blanco, pizarra, petróleo",
      vorschauStart: "Inicio", essay: "Ensayo",
      blogText: "La página del blog muestra todos los textos publicados, los más recientes primero. En otras páginas, la lista solo muestra los tres últimos.",
      blogseite: "Página del blog", keinBlog: "Sin blog", blogOk: "Todos los textos publicados aparecen en «{t}» ({s}).", blogOhne: "Sin página de blog, los textos solo aparecen en listas de algunas páginas.",
      blogFehlt: "«{t}» aún no contiene una lista de textos.", textlisteEinfuegen: "Insertar lista de textos", textlisteEingefuegt: "Lista de textos insertada en «{t}».", blogLayout: "Maquetación del blog", layoutGesetzt: "Maquetación del blog «{n}».", blogGesetzt: "Página del blog: «{n}».", blogAus: "Ya no hay blog.",
      blogseiteBearbeiten: "Editar página del blog", alleTexte: "Todos los textos",
      ly_liste: "Lista", ly_raster: "Tarjetas",
      lyd_liste: "Imagen a la izquierda, entradilla a la derecha. Para artículos que se quieren hojear.", lyd_raster: "Tarjetas con imagen una junto a otra. Para textos con imágenes fuertes.",
      jetztVeroeff: "Publicar ahora", zuletzt: "Última publicación: {z}", nie: "Nunca publicado", ansehen: "Ver", offen: "{n} cambios sin publicar", offen1: "1 cambio sin publicar",
      ae_seite: "Página «{t}»", ae_seite_neu: "Nueva página «{t}»", ae_seite_geloescht: "Página «{t}» eliminada", ae_texte: "Textos publicados modificados", ae_blog: "Ajustes del blog modificados", ae_theme: "Tema «{t}» activado", ae_einstellungen: "Datos básicos del sitio modificados", ae_textliste: "Textos: {l}", at_neu: "«{t}» nuevo", at_revision: "«{t}» revisado", at_zurueckgenommen: "«{t}» retirado",
      zPw: "Contraseña para todo el sitio", zPwSetzen: "Establecer contraseña", zPwNeu: "Establecer una contraseña nueva", zPwGesetzt: "Hay una contraseña establecida. Usuario: {n}.", zPwNeuFeld: "Contraseña nueva", zName: "Usuario", zNameRegel: "El usuario necesita de 1 a 64 caracteres: letras sin tildes, cifras, punto, guion bajo o guion.", zNameToast: "Usuario cambiado.", zPwRegel: "Al menos 12 caracteres y como máximo 72 bytes (las letras con tilde y los símbolos cuentan doble o más).", zPwZuKurz: "Demasiado corta: al menos 12 caracteres.", zPwZuLang: "Demasiado larga: como máximo 72 bytes. Las letras con tilde y los símbolos cuentan doble o más.", zPwFehltTitel: "Volver a establecer la contraseña de todo el sitio", zPwFehlt: "Desde 1.0.0 el servidor web comprueba la contraseña él mismo; una contraseña de una versión anterior ya no vale. Hasta que se establezca una nueva, Publisher no transfiere el sitio al alojamiento.", zSpeichern: "Guardar", zPwToast: "Protección con contraseña del sitio activa.", ae_farben: "Esquema «{t}»",
      prOhne: "Sin descripción para buscadores: {l}", prOk: "Todas las páginas del menú tienen título y descripción.",
      prSchutz: "Cifrado, pero sin contraseña válida: {l}", prSchutzOk: "Las páginas y entradas cifradas tienen contraseña.",
      zWer: "Quién puede ver el sitio", z_oeffentlich: "Público", z_passwort: "Protegido con contraseña",
      zh_oeffentlich: "Accesible sin iniciar sesión. Las copias siguen circulando incluso tras retirarlo.", zh_passwort: "El servidor web pide usuario y contraseña en cada acceso, también para imágenes y descargas (autenticación HTTP mediante .htaccess, para Apache y LiteSpeed). Para ello el alojamiento web debe estar configurado.",
      veroeffToast: "Publicado. Publisher está transfiriendo el sitio al alojamiento.", veroeffOhneWebspace: "Publicado, pero aún no está en línea: conecta primero tu alojamiento web.",
      veroeffNichtHoch: "Publicado, pero aún no está en el alojamiento. La página Alojamiento web explica por qué.", webspaceVerbinden: "Conectar el alojamiento", zumWebspace: "Ver el alojamiento",
      zurueck: "Volver a editar",
      nochNicht: "El sitio aún no está publicado.", nochNichtText: "Con «Publicar» arriba a la derecha apruebas la primera versión.",
      vFassung: "Versión", vEntwurf: "Borrador", vVeroeff: "Publicado", vGeraet: "Dispositivo", vNeuerTab: "Abrir en una pestaña nueva", vRahmen: "Vista previa del sitio: {f}, {g}",
      vHinweisEntwurf: "El borrador, construido como el sitio con los mismos archivos de tema: mismas imágenes, encuadres y proporciones. Se queda en este ordenador, solo visible para ti; los formularios no envían nada.",
      vHinweisVeroeff: "El sitio publicado, tal como lo ven los visitantes."
    }
  });
  /* Website › Aussehen: r_* sind die Reiter. */
  P.texte("wae", {
    de: { r_theme: "Theme", r_farben: "Farben und Schrift", r_kopf: "Kopf und Menü", r_blog: "Blog", r_fuss: "Fuß",
      theme: "Theme", themeText: "Jedes Theme legt Aufbau, Schrift und Formen fest.", farben: "Farben", schrift: "Schrift", menue: "Menü", blog: "Blog", fuss: "Fuß",
      fein: "Feinheiten", feinText: "Ecken, Knöpfe, Abstände, Breite", feinAngepasst: "angepasst", menueText: "Welche Seiten im Menü stehen und in welcher Reihenfolge, stellst du unter Seiten ein.", menueLink: "Zu den Seiten",
      vorschau: "Vorschau", vorschauText: "Entwurf der Startseite. Online geht er mit der nächsten Veröffentlichung.", vorschauBlog: "Entwurf der Blogseite. Online geht er mit der nächsten Veröffentlichung.", vorschauGross: "Ganze Vorschau öffnen", geraet: "Gerät", rahmen: "Vorschau des Entwurfs: {g}",
      farbmodus: "Hell oder dunkel", hell: "Hell", dunkel: "Dunkel", dunkelText: "{t} passt sich dem Gerät an: Wer es dunkel eingestellt hat, sieht die dunkle Fassung." },
    en: { r_theme: "Theme", r_farben: "Colours and typeface", r_kopf: "Header and menu", r_blog: "Blog", r_fuss: "Footer",
      theme: "Theme", themeText: "Each theme sets layout, typeface and shapes.", farben: "Colours", schrift: "Typeface", menue: "Menu", blog: "Blog", fuss: "Footer",
      fein: "Finer points", feinText: "Corners, buttons, spacing, width", feinAngepasst: "adjusted", menueText: "You choose under Pages which pages are in the menu and in which order.", menueLink: "Go to pages",
      vorschau: "Preview", vorschauText: "Draft of the home page. It goes online with the next publication.", vorschauBlog: "Draft of the blog page. It goes online with the next publication.", vorschauGross: "Open full preview", geraet: "Device", rahmen: "Preview of the draft: {g}",
      farbmodus: "Light or dark", hell: "Light", dunkel: "Dark", dunkelText: "{t} adapts to the device: visitors who set it to dark see the dark version." },
    fr: { r_theme: "Thème", r_farben: "Couleurs et typographie", r_kopf: "En-tête et menu", r_blog: "Blog", r_fuss: "Pied de page",
      theme: "Thème", themeText: "Chaque thème définit la structure, la typographie et les formes.", farben: "Couleurs", schrift: "Typographie", menue: "Menu", blog: "Blog", fuss: "Pied de page",
      fein: "Détails", feinText: "Coins, boutons, espacements, largeur", feinAngepasst: "ajustés", menueText: "Tu choisis sous Pages quelles pages figurent dans le menu et dans quel ordre.", menueLink: "Vers les pages",
      vorschau: "Aperçu", vorschauText: "Brouillon de la page d’accueil. Il est mis en ligne à la prochaine publication.", vorschauBlog: "Brouillon de la page blog. Il est mis en ligne à la prochaine publication.", vorschauGross: "Ouvrir l’aperçu complet", geraet: "Appareil", rahmen: "Aperçu du brouillon : {g}",
      farbmodus: "Clair ou sombre", hell: "Clair", dunkel: "Sombre", dunkelText: "{t} s’adapte à l’appareil : qui l’a réglé en sombre voit la version sombre." },
    es: { r_theme: "Tema", r_farben: "Colores y tipografía", r_kopf: "Cabecera y menú", r_blog: "Blog", r_fuss: "Pie",
      theme: "Tema", themeText: "Cada tema define estructura, tipografía y formas.", farben: "Colores", schrift: "Tipografía", menue: "Menú", blog: "Blog", fuss: "Pie",
      fein: "Detalles", feinText: "Esquinas, botones, espaciado, ancho", feinAngepasst: "ajustados", menueText: "En Páginas eliges qué páginas aparecen en el menú y en qué orden.", menueLink: "Ir a las páginas",
      vorschau: "Vista previa", vorschauText: "Borrador de la página de inicio. Se pone en línea con la próxima publicación.", vorschauBlog: "Borrador de la página del blog. Se pone en línea con la próxima publicación.", vorschauGross: "Abrir la vista previa completa", geraet: "Dispositivo", rahmen: "Vista previa del borrador: {g}",
      farbmodus: "Claro u oscuro", hell: "Claro", dunkel: "Oscuro", dunkelText: "{t} se adapta al dispositivo: quien lo tiene en oscuro ve la versión oscura." }
  });
  /* Texte des Layouts ab 0.5.0 (Seitenkopf, Werkzeugleiste, Kontextspalte, Statusleiste). */
  P.texte("web5", {
    de: {
      zugriffLink: "Zugriff"
    },
    en: {
      zugriffLink: "Access"
    },
    fr: {
      zugriffLink: "Accès"
    },
    es: {
      zugriffLink: "Acceso"
    }
  });

  /* Die erzeugte statische Website (ab 1.0.0, `ausgabe` aus website_veroeffentlichung). */
  P.texte("web10", {
    de: {
      veraltetTitel: "Die erzeugte Website ist nicht auf dem neuesten Stand.", veraltetText: "Sie entspricht nicht der letzten Veröffentlichung mit den heutigen Einstellungen. Veröffentliche noch einmal, dann ist sie wieder aktuell.",
      fehlerTitel: "Die Website ließ sich nicht erzeugen.",
      hochladenTitel: "Wird noch nicht übertragen", hinweise1: "1 Hinweis beim Erzeugen", hinweiseN: "{n} Hinweise beim Erzeugen", hinweiseText: "Meist ein Link, der ins Leere führt. Die Website ist trotzdem erzeugt.",
      pruefOk: "Die erzeugte Website ist auf dem neuesten Stand.", pruefVeraltet: "Die erzeugte Website ist nicht auf dem neuesten Stand.", pruefFehler: "Die Website ließ sich nicht erzeugen."
    },
    en: {
      veraltetTitel: "The generated website is not up to date.", veraltetText: "It does not match the last publication with today’s settings. Publish again to bring it up to date.",
      fehlerTitel: "The website could not be generated.",
      hochladenTitel: "Not transferred yet", hinweise1: "1 note from generating", hinweiseN: "{n} notes from generating", hinweiseText: "Usually a link that leads nowhere. The website has been generated anyway.",
      pruefOk: "The generated website is up to date.", pruefVeraltet: "The generated website is not up to date.", pruefFehler: "The website could not be generated."
    },
    fr: {
      veraltetTitel: "Le site généré n’est pas à jour.", veraltetText: "Il ne correspond pas à la dernière publication avec les réglages actuels. Publie-le à nouveau pour le mettre à jour.",
      fehlerTitel: "Le site n’a pas pu être généré.",
      hochladenTitel: "Pas encore transféré", hinweise1: "1 remarque lors de la génération", hinweiseN: "{n} remarques lors de la génération", hinweiseText: "Le plus souvent un lien qui ne mène nulle part. Le site a quand même été généré.",
      pruefOk: "Le site généré est à jour.", pruefVeraltet: "Le site généré n’est pas à jour.", pruefFehler: "Le site n’a pas pu être généré."
    },
    es: {
      veraltetTitel: "El sitio generado no está actualizado.", veraltetText: "No corresponde a la última publicación con los ajustes actuales. Vuelve a publicarlo para ponerlo al día.",
      fehlerTitel: "No se pudo generar el sitio.",
      hochladenTitel: "Todavía no se transfiere", hinweise1: "1 aviso al generar", hinweiseN: "{n} avisos al generar", hinweiseText: "Casi siempre un enlace que no lleva a ninguna parte. El sitio se ha generado de todos modos.",
      pruefOk: "El sitio generado está actualizado.", pruefVeraltet: "El sitio generado no está actualizado.", pruefFehler: "No se pudo generar el sitio."
    }
  });

  // ------------------------------------------------------------ Gestaltung
  var GERAETE = {
    desktop: { icon: "desktop", W: 1280, rad: "10px", pad: "64px 80px", hdrPad: "22px 80px", boxPad: "48px 40px", h1: "56px", h2: "36px", h3: "22px", lead: "20px", body: "17px", quote: "30px", logo: "22px", heroCols: "minmax(0,1.1fr) minmax(0,0.9fr)", cols2: "minmax(0,1fr) minmax(0,1fr)", cols3: "repeat(3,minmax(0,1fr))", gap: "48px", stapel: false },
    tablet: { icon: "device-tablet", W: 820, rad: "22px", pad: "48px 48px", hdrPad: "18px 48px", boxPad: "40px 32px", h1: "44px", h2: "30px", h3: "20px", lead: "18px", body: "17px", quote: "26px", logo: "20px", heroCols: "minmax(0,1fr)", cols2: "minmax(0,1fr) minmax(0,1fr)", cols3: "repeat(2,minmax(0,1fr))", gap: "32px", stapel: false },
    smartphone: { icon: "device-mobile", W: 390, rad: "34px", pad: "36px 22px", hdrPad: "16px 22px", boxPad: "32px 20px", h1: "34px", h2: "26px", h3: "19px", lead: "17px", body: "16px", quote: "22px", logo: "18px", heroCols: "minmax(0,1fr)", cols2: "minmax(0,1fr)", cols3: "minmax(0,1fr)", gap: "24px", stapel: true }
  };
  var SERIF = '"Source Serif 4", Georgia, serif', GROTESK = '"Helvetica Neue", Helvetica, Arial, sans-serif', SYS = 'system-ui, -apple-system, "Segoe UI", sans-serif';
  // Ruhige Themes; jedes legt Aufbau, Schrift und Formen fest, die Farben kommen aus dem Farbschema.
  // Hier nur, wie der Editor ein Theme nachbildet (Schlüssel = Kennung). Namen und Beschreibungen
  // kommen vom Server (website_lesen.themes, `themeListe`); `name` gilt nur ohne diese Liste.
  var THEMES = {
    // Sentimental (ab 0.14.0, Standard neuer Installationen): Marke links, Wege rechts, Serife,
    // feine Linien; im Editor wie der Aufmacher mit Bild daneben nachgebildet.
    sentimental: { name: "Sentimental", layout: "split", body: SERIF, pill: "6px", lg: "6px", md: "4px", hW: "600", hLs: "-0.02em", navTf: "none", navLs: "0", navSize: "16px", logoW: "650", line: "line" },
    linie: { name: "Linie", layout: "statement", body: GROTESK, pill: "0", lg: "0", md: "0", hW: "500", hLs: "-0.03em", navTf: "uppercase", navLs: "0.1em", navSize: "12px", logoW: "500", line: "strong", einspaltig: true },
    satz: { name: "Satz", layout: "essay", body: SERIF, pill: "4px", lg: "4px", md: "3px", hW: "400", hLs: "-0.01em", navTf: "none", navLs: "0", navSize: "15px", logoW: "400", line: "none", einspaltig: true },
    fluss: { name: "Fluss", layout: "card", body: SYS, pill: "999px", lg: "18px", md: "12px", hW: "600", hLs: "-0.02em", navTf: "none", navLs: "0", navSize: "15px", logoW: "700", line: "none" },
    // Ab 1.0.0 für Bilder und Kunst: Atelier zeigt das Werk zuerst und ganz, Portfolio ein Raster
    // quadratischer Kacheln unter großem Namen.
    atelier: { name: "Atelier", layout: "galerie", body: GROTESK, head: SERIF, pill: "0", lg: "0", md: "0", hW: "300", hLs: "-0.015em", navTf: "uppercase", navLs: "0.14em", navSize: "11px", logoW: "400", line: "none", einspaltig: true },
    portfolio: { name: "Portfolio", layout: "kacheln", body: SYS, pill: "4px", lg: "4px", md: "2px", hW: "700", hLs: "-0.035em", navTf: "none", navLs: "0", navSize: "14px", logoW: "800", line: "none" }
  };
  var SCHEMATA = {
    papier: { name: "Papier", bg: "#f3f2f2", fg: "#201e1d", acc: "#0088b0" },
    kreide: { name: "Kreide", bg: "#ffffff", fg: "#111111", acc: "#111111" },
    sand: { name: "Sand", bg: "#f7f2e9", fg: "#2b2520", acc: "#b7791f" },
    druck: { name: "Druck", bg: "#ececea", fg: "#1a1a1a", acc: "#d6006c" },
    fjord: { name: "Fjord", bg: "#eef2f4", fg: "#1f2a30", acc: "#1b7f8c" },
    nacht: { name: "Nacht", bg: "#141414", fg: "#f1efea", acc: "#e9c46a" },
    klar: { name: "Klar", bg: "#ffffff", fg: "#24343a", acc: "#006b73" }
  };
  var LAYOUTS = ["liste", "raster"];

  /** Die Themes vom Server (website_lesen.themes): [{kennung, name, beschreibung}]; ohne sie die
   *  eingebaute Liste. */
  function themeListe(s) {
    if (s && Array.isArray(s.themes) && s.themes.length) return s.themes;
    return Object.keys(THEMES).map(function (k) {
      return { kennung: k, name: THEMES[k].name, beschreibung: "th_" + k };
    });
  }
  function themeInfo(s, k) { return themeListe(s).find(function (x) { return x.kennung === k; }) || null; }
  /** Der sichtbare Name eines Themes (die Kennung bleibt technisch). */
  function themeName(s, k) { var x = themeInfo(s, k); return x ? x.name : (THEMES[k] || { name: k }).name; }
  /* Hell oder dunkel in der Vorschau (ab 1.0.0): Ein Theme mit dunkler Fassung (Sentimental) folgt
   * auf der Website dem Gerät der Besucher. Die Vorschau zeigt stattdessen immer die gewählte
   * Fassung, ohne Wahl hell wie die Karten der Themes: Die Adresse trägt `farbmodus=`, der Kern
   * setzt die Fassung an jede Seite der Vorschau (statik::vorschau::farbmodus). */
  function farbmodus() { return W.vorschauFarbmodus === "dunkel" ? "dunkel" : "hell"; }
  function mitFarbmodus(src) {
    if (!src || src === "about:blank") return src;
    var i = src.indexOf("#"), vor = i < 0 ? src : src.slice(0, i), nach = i < 0 ? "" : src.slice(i);
    return vor + (vor.indexOf("?") < 0 ? "?" : "&") + "farbmodus=" + farbmodus() + nach;
  }
  /** Ob das aktive Theme eine dunkle Fassung hat (website_lesen.themes[].dunkel). */
  function hatDunkel(s) { var x = s ? themeInfo(s, s.theme) : null; return !!(x && x.dunkel); }
  /** Der Umschalter „Hell | Dunkel“ der Vorschau; nur für Themes mit dunkler Fassung. */
  function farbmodusUmschalter(s, k) {
    if (!hatDunkel(s)) return null;
    return B.umschalter([["hell", "sun"], ["dunkel", "moon"]].map(function (x) {
      return { icon: x[1], titel: t("wae." + x[0]), an: farbmodus() === x[0], k: k + "-" + x[0], onClick: function () { W.vorschauFarbmodus = x[0]; P.planen(); } };
    }), t("wae.farbmodus"), { "data-k": k });
  }
  /** Der Satz unter der Vorschau, wenn das Theme dem Gerät folgt. */
  function dunkelHinweis(s) { return hatDunkel(s) ? t("wae.dunkelText", { t: themeName(s, s.theme) }) : null; }
  /** Die Adresse der Vorschau des Entwurfs (Renderer der Website). */
  function vorschauBasis(s) { return (s && s.vorschau) || P.vorschauAdresse("/_entwurf"); }
  /** Die erzeugte Website (zuletzt veröffentlicht) in der Vorschau unter `pfad`. */
  function vorschauWebsite(s, pfad) { return (s && s.vorschauWebsite != null ? s.vorschauWebsite : P.vorschauAdresse("")) + pfad; }
  function mix(a, p, b) { return "color-mix(in oklch, " + a + " " + p + "%, " + b + ")"; }
  /* Knöpfe wie auf der Website (src/website/darstellung/kontrast.rs): Hat --f-a700 keine 4,5 : 1
     zur Schrift (etwa im Schema „sand“), eine dunklere Mischung derselben Farben. Dieselbe
     Rechnung in OKLCH; liefert null, wo der Knopf schon lesbar ist. */
  var KONTRAST_ZIEL = 4.55;
  function rgb(f) { return /^#[0-9a-f]{6}$/i.test(f || "") ? [1, 3, 5].map(function (i) { return parseInt(f.substr(i, 2), 16) / 255; }) : null; }
  function linear(c) { return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); }
  function gammaK(c) { return c <= 0.0031308 ? 12.92 * c : 1.055 * Math.pow(c, 1 / 2.4) - 0.055; }
  function oklch(c) {
    var r = linear(c[0]), g = linear(c[1]), b = linear(c[2]);
    var l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b), m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b), s2 = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    var L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s2, A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s2, B2 = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s2;
    var C = Math.hypot(A, B2);
    return [L, C, C > 1e-4 ? ((Math.atan2(B2, A) * 180 / Math.PI) + 360) % 360 : null];
  }
  function mischen(a, p, b) {
    var x = oklch(a), y = oklch(b), q = p / 100, h1 = x[2] == null ? y[2] : x[2], h2 = y[2] == null ? x[2] : y[2], ton = 0;
    if (h1 != null) { if (h2 - h1 > 180) h1 += 360; else if (h1 - h2 > 180) h2 += 360; ton = ((h1 * q + h2 * (1 - q)) % 360) * Math.PI / 180; }
    var L = x[0] * q + y[0] * (1 - q), C = x[1] * q + y[1] * (1 - q), A = C * Math.cos(ton), B2 = C * Math.sin(ton);
    var l = Math.pow(L + 0.3963377774 * A + 0.2158037573 * B2, 3), m = Math.pow(L - 0.1055613458 * A - 0.0638541728 * B2, 3), s2 = Math.pow(L - 0.0894841775 * A - 1.291485548 * B2, 3);
    return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s2, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s2, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s2].map(function (v) { return gammaK(Math.min(1, Math.max(0, v))); });
  }
  function kontrast(a, b) {
    var hell = function (c) { return 0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2]); };
    var x = hell(a), y = hell(b);
    return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
  }
  function alsHex(c) { return "#" + c.map(function (v) { return ("0" + Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16)).slice(-2); }).join(""); }
  function lesbar(acc, fg, bg, von) {
    for (var p = von; p >= 0; p--) { var c = mischen(acc, p, fg); if (kontrast(c, bg) >= KONTRAST_ZIEL) return [p, c]; }
    return [0, fg];
  }
  function knopfFarben(bg, fg, acc) {
    var b = rgb(bg), f = rgb(fg), a = rgb(acc);
    if (!b || !f || !a || kontrast(mischen(a, 82, f), b) >= KONTRAST_ZIEL) return {};
    var k = lesbar(a, f, b, 81), aus = { knopf: alsHex(k[1]) };
    if (k[0] <= 66 || kontrast(mischen(a, 66, f), b) < KONTRAST_ZIEL) aus.hover = alsHex(lesbar(a, f, b, Math.max(0, k[0] - 16))[1]);
    return aus;
  }
  function farbenAus(s) {
    var bg = s.bg, fg = s.fg, acc = s.acc, k = knopfFarben(bg, fg, acc);
    return { bg: bg, fg: fg, acc: acc, surface: mix(fg, 4, bg), raised: mix(fg, 2, bg), n200: mix(fg, 10, bg), n300: mix(fg, 17, bg), n500: mix(fg, 40, bg), n600: mix(fg, 52, bg), n700: mix(fg, 64, bg), n800: mix(fg, 80, bg), a100: mix(acc, 12, bg), a200: mix(acc, 24, bg), a300: mix(acc, 42, bg), a700: mix(acc, 82, fg), a800: mix(acc, 66, fg), a900: mix(acc, 48, fg),
      knopf: k.knopf || mix(acc, 82, fg) };
  }
  function schemaVon(site) {
    var f = site.farben || {}, e = f.eigene || {};
    // Eigene Farben kommen aus den Daten und werden Teil von Stilen (siteVars): nur als #rrggbb.
    if (f.schema === "eigen") return { name: t("web.eigeneFarben"), bg: P.farbe(e.hintergrund) || "#f3f2f2", fg: P.farbe(e.text) || "#201e1d", acc: P.farbe(e.akzent) || "#0088b0" };
    return SCHEMATA[f.schema] || SCHEMATA.papier;
  }
  function kopfLinie(th, c) { return th.line === "strong" ? "2px solid " + c.fg : th.line === "line" ? "1px solid " + c.n200 : "1px solid transparent"; }
  /** CSS-Variablen für eine Website-Fläche: Theme (--s-*), Farben und Gerätemaße (--d-*). */
  function siteVars(site, geraet) {
    var th = THEMES[site.theme] || THEMES.sentimental, c = farbenAus(schemaVon(site)), d = GERAETE[geraet] || GERAETE.desktop;
    var v = Object.assign({}, c, { body: th.body, head: th.head || th.body, pill: th.pill, lg: th.lg, md: th.md, hw: th.hW, hls: th.hLs, navtf: th.navTf, navls: th.navLs, navsize: th.navSize, logow: th.logoW, hdrline: kopfLinie(th, c) });
    var aus = [];
    for (var k in v) aus.push("--s-" + k + ":" + v[k]);
    var dd = { rad: d.rad, pad: d.pad, padx: d.pad.split(" ")[1] || d.pad, hdrpad: d.hdrPad, boxpad: d.boxPad, h1: d.h1, h2: d.h2, h3: d.h3, lead: d.lead, body: d.body, quote: d.quote, logo: d.logo, herocols: th.einspaltig && !d.stapel ? "minmax(0,1fr)" : d.heroCols, cols2: d.cols2, cols3: d.cols3, gap: d.gap, listcols: d.stapel ? "minmax(0,1fr)" : "minmax(0,0.8fr) minmax(0,1.6fr)", idxcols: d.stapel ? "minmax(0,1fr)" : "120px minmax(0,1fr) auto" };
    for (var k2 in dd) aus.push("--d-" + k2 + ":" + dd[k2]);
    return aus.join(";");
  }

  P.stil("website", [
    ".web-kind{position:relative;display:flex;align-items:center;gap:8px;width:100%;box-sizing:border-box;min-height:32px;padding:4px 8px 4px 27px;border:0;background:transparent;cursor:pointer;font-family:inherit;font-size:13.5px;line-height:1.2;text-align:left;color:var(--color-neutral-800)}",
    ".web-kind:hover{color:var(--color-accent-800)}",
    ".web-kind::before{content:'';position:absolute;left:14px;top:4px;bottom:4px;width:2px;border-radius:1px;background:var(--color-neutral-300);pointer-events:none}",
    ".web-kind[aria-current=page],.web-kind[aria-checked=true]{font-weight:600;color:var(--color-accent-800)}",
    ".web-kind[aria-current=page]::before,.web-kind[aria-checked=true]::before{background:var(--color-accent)}",
    ".web-kind[data-schema]{min-height:36px;gap:10px}",
    ".web-kind[data-schema]::before{top:0;bottom:0}",
    ".web-kind>.web-kind-name{flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}",
    ".web-swatch{flex:none;display:flex;align-items:center;justify-content:center;gap:2px;width:40px;height:20px;box-sizing:border-box;border-radius:var(--radius-sm);border:1px solid var(--color-neutral-300)}",
    ".web-swatch>span{width:9px;height:9px;border-radius:50%}",
    ".web-farbe{display:flex;align-items:center;gap:10px;font-size:14px;cursor:pointer}",
    ".web-farbe input{flex:none;width:34px;height:26px;padding:2px;border:1px solid var(--color-neutral-300);border-radius:var(--radius-sm);background:var(--color-raised);cursor:pointer}",
    ".web-farbe>span:nth-child(2){flex:1}",
    ".web-farbe>span:last-child{font-size:12px;font-family:ui-monospace,monospace;color:var(--color-neutral-700)}",
    ".web-abschnitt{display:flex;flex-direction:column;gap:10px}",
    ".web-h2{font-family:var(--pub-font-ui);font-weight:var(--pub-weight-semibold);font-size:var(--pub-text-lg);line-height:1.3;margin:0;color:var(--pub-text)}",
    ".web-p{margin:0;font-size:var(--pub-text-sm);line-height:1.5;color:var(--pub-text-muted);text-wrap:pretty;max-width:72ch}",
    ".web-theme{display:flex;flex-direction:column;padding:0;border:1px solid var(--color-neutral-300);outline:none;border-radius:var(--radius-md);background:var(--color-raised);overflow:hidden;cursor:pointer;font-family:inherit;text-align:left;color:var(--color-text);box-shadow:var(--shadow-sm)}",
    ".web-theme:hover{border-color:var(--color-accent-300);box-shadow:var(--shadow-md)}",
    ".web-theme[aria-checked=true]{border-color:var(--color-accent-700);outline:2px solid var(--color-accent-700);outline-offset:-1px}",
    ".tv{aspect-ratio:4/3;overflow:hidden;display:flex;flex-direction:column;box-sizing:border-box;background:var(--s-bg);color:var(--s-fg);font-family:var(--s-body)}",
    ".tv-kopf{flex:none;display:flex;align-items:center;gap:8px;padding:9px 14px;border-bottom:var(--s-hdrline)}",
    ".tv-name{flex:1;min-width:0;font-family:var(--s-head);font-weight:var(--s-logow);font-size:9px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}",
    ".tv-nav{display:flex;gap:7px;font-size:6px;text-transform:var(--s-navtf);letter-spacing:var(--s-navls);color:var(--s-n800)}",
    ".tv-h{flex:none;font-family:var(--s-head);font-weight:var(--s-hw);line-height:1.18;letter-spacing:var(--s-hls);color:var(--s-fg);display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:3;overflow:hidden}",
    ".tv-z{display:block;height:3px;border-radius:2px;background:var(--s-n300)}",
    ".tv-b{display:block;border-radius:var(--s-lg);background:var(--s-a200)}",
    ".tv-k{align-self:flex-start;padding:4px 9px;border-radius:var(--s-pill);background:var(--s-knopf);color:var(--s-bg);font-size:7px}",
    ".web-warn{display:flex;flex-wrap:wrap;align-items:center;gap:6px 12px;font-size:13px;color:var(--color-accent-2-700)}",
    ".web-warn>span{display:flex;align-items:center;gap:6px}",
    ".web-layout{display:flex;flex-direction:column;gap:10px;padding:10px 10px 12px;border:1px solid var(--color-neutral-300);border-radius:var(--radius-lg);background:var(--color-raised);cursor:pointer;font-family:inherit;text-align:left;color:var(--color-text)}",
    ".web-layout:hover{border-color:var(--color-accent-300)}",
    ".web-layout[aria-checked=true]{border-color:var(--color-accent-700);outline:2px solid var(--color-accent-700);outline-offset:-1px}",
    ".web-layout:disabled{opacity:.5;cursor:not-allowed}",
    ".web-layout-skizze{display:block;width:100%;aspect-ratio:16/9;box-sizing:border-box;padding:10px;border-radius:var(--radius-md);background:var(--color-bg);border:1px solid var(--color-neutral-200)}",
    ".web-layout-skizze .f{display:block;border-radius:3px;background:var(--color-accent-200)}",
    ".web-layout-skizze .z{display:block;height:4px;border-radius:2px;background:var(--color-neutral-300)}",
    ".web-layout-name{display:flex;align-items:center;gap:6px;padding:0 2px;font-family:var(--pub-font-ui);font-weight:600;font-size:15px}",
    ".web-layout-name>span{flex:1}",
    ".web-layout-desc{padding:0 2px;font-size:12.5px;line-height:1.45;color:var(--color-neutral-800);text-wrap:pretty}",
    ".web-aenderung{display:flex;align-items:center;gap:10px;font-size:15px}",
    // Veröffentlichen (ab Etappe 1): Knopf oben rechts und sein Fenster.
    ".pb-veroeff-knopf{flex:none;white-space:nowrap}",
    ".pb-veroeff-knopf>.sym-circle-notch,.pb-fenster[data-k=vf] .btn>.sym-circle-notch{animation:piSpin 1s linear infinite}",
    ".vf{display:flex;flex-direction:column;gap:18px}",
    ".vf-abschnitt{display:flex;flex-direction:column;gap:8px}",
    ".vf-h{margin:0;font-size:15px;font-weight:600}",
    ".vf-liste{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:6px}",
    ".vf-text>label{display:grid;grid-template-columns:20px minmax(0,1fr);gap:2px 10px;align-items:center;cursor:pointer;font-size:15px}",
    ".vf-text input{margin:0;width:18px;height:18px}",
    ".vf-text-name{font-weight:500;overflow-wrap:anywhere}",
    ".vf-text-art{grid-column:2;font-size:13px;color:var(--color-neutral-700)}",
    ".vf-text[data-aus] .vf-text-name{color:var(--color-neutral-700)}",
    ".vf-notiz{margin:0;font-size:13px;color:var(--color-neutral-700)}",
    ".web-aenderung>i{font-size:18px;color:var(--color-accent-700)}",
    ".web-aenderung>span{flex:1}",
    ".vf-alles{display:flex;align-items:center;gap:10px;margin:0;font-size:15px;color:var(--pub-text)}",
    ".vf-alles>i{flex:none;font-size:20px;color:var(--pub-success)}",
    ".web-zugriff{border:1px solid var(--color-neutral-300);cursor:pointer;font-family:inherit;font-size:14px;padding:7px 14px;border-radius:var(--radius-pill);background:transparent;color:var(--color-neutral-800)}",
    ".web-zugriff:hover{border-color:var(--color-accent-300)}",
    ".web-zugriff[aria-checked=true]{border-color:var(--color-accent-300);background:var(--color-accent-100);color:var(--color-accent-800)}",
    // Website-Fläche (Vorschau und öffentliche Ansicht)
    ".ws{flex:none;background:var(--s-bg);color:var(--s-fg);font-family:var(--s-body);border:1px solid var(--s-n300);border-radius:var(--d-rad);box-shadow:var(--shadow-md);overflow:hidden;text-align:left}",
  ].join("\n"));


  // ------------------------------------------------------------ Zustand dieser Seite
  var W = { speicher: null };

  function klon(x) { return JSON.parse(JSON.stringify(x)); }
  function daten() { return P.zustand.daten || {}; }
  function websiteDaten(schluessel, argumente, neu) {
    var stand = P.websiteAufbau ? P.websiteAufbau.lesestand() : 0;
    return B.daten(schluessel, "website_lesen", argumente || {}, neu, function (w) {
      return darueber(P.websiteAufbau ? P.websiteAufbau.gelesen(w, stand) : w);
    });
  }
  function site() { var e = daten().website; return e && e.status === "ok" ? e.wert : null; }
  /** Die eine Sprache der Website (E33); Menüs, Rahmen und Kontaktformular halten ihre Texte unter ihr. */
  P.websiteSprache = function () { var s = site(); return (s && s.sprache) || "de"; };
  function texte() { var e = daten().texte; return (e && e.wert) || []; }
  /* Die Teile eines Wegs unter /admin/website: der Bereich der Seite (Übersicht, Seiten, Vorschau,
   * Aussehen, Angaben, Webspace) oder null für einen unbekannten Weg (umleiten führt ihn zur Übersicht). */
  function bereichVon(weg) {
    var a = weg.teile[0];
    if (!a) return "uebersicht";
    return ["seiten", "vorschau", "aussehen", "angaben", "webspace"].indexOf(a) >= 0 ? a : null;
  }
  /** Die Seite der Vorschau (…/vorschau/<id>), sonst die Startseite, oder null. Ab Etappe 2d auch ein
   *  Beitrag (aus dem Editor, „So sieht es auf der Website aus“) unter /beitraege/<slug>. */
  function vorschauSeiteVon(s, weg) {
    if (!s || !s.seiten.length) return null;
    var id = weg.teile[1], b = texte().find(function (x) { return x.id === id && x.ort === "beitrag"; });
    return b ? { id: b.id, titel: b.titel, slug: "/beitraege/" + b.slug } : s.seiten.find(function (x) { return x.id === id; }) || s.seiten.find(istStart) || null;
  }
  /** Adresse einer Seite auf der Website. */
  function oeffentlicherPfad(seite) { return seite && seite.slug ? (seite.slug.charAt(0) === "/" ? seite.slug : "/" + seite.slug) : "/"; }
  function istStart(seite) { return !!seite && (seite.startseite || seite.slug === "/"); }

  // ------------------------------------------------------------ Speichern
  function veroeffAuffrischen() { B.daten("webVeroeff", "website_veroeffentlichung", {}, true); }
  /** Die Übersicht zeigt dazu die Sicherungen und die ungelesenen Briefe (website_uebersicht.js). */
  function uebersichtAuffrischen() {
    B.daten("einst-sicherungen", "sicherung_liste", {}, true);
    if (P.briefkasten) P.briefkasten.auffrischen();
  }
  /* Antworten gehören in den jetzigen Eintrag des Datenspeichers, nie in ein Objekt aus dem Zeichnen: Jedes
   * Neuladen (B.daten, neu) setzt ein neues Objekt ein, das alte sieht dann niemand mehr. Läuft beim
   * Eintreffen der Antwort noch eine Lesung, kann sie den Stand davor bringen: dann wird neu gelesen (nur
   * die jüngste Anfrage zählt). `felder` sind die Angaben der Antwort. */
  function eintragen(schluessel, felder, lesen) {
    var e = daten()[schluessel];
    if (!e) return;
    if (e.wert) Object.assign(e.wert, felder);
    if (e.laeuft || e.status !== "ok") lesen();
  }
  P.websiteStand = {
    /** Felder von website_lesen (Name, Favicon, Angaben …). */
    website: function (felder) { eintragen("website", felder, function () { websiteDaten("website", {}, true); }); darueber(site()); },
    /** Felder von website_veroeffentlichung (Zugriff …). */
    veroeff: function (felder) { eintragen("webVeroeff", felder, veroeffAuffrischen); },
    /** Liest den Entwurf im Hintergrund neu; die Seite bleibt stehen. */
    neu: function () { websiteDaten("website", {}, true); }
  };
  /* Einstellungen der ganzen Website (Theme, Farben, Blog, Design): sofort anzeigen, dann speichern. Was noch
   * unterwegs ist (`UNTERWEGS`), liegt über jedem gelesenen Stand; scheitert es, gilt wieder, was vorher
   * galt, und der Entwurf wird neu gelesen.
   * aendern(w) trägt die Wahl in website_lesen ein, antwort(r) → Felder aus der Antwort (freiwillig). */
  var UNTERWEGS = [], EINSTELLUNGEN = ["theme", "farben", "blog", "design"];
  function darueber(w) { if (w) UNTERWEGS.forEach(function (x) { x.aendern(w); }); return w; }
  function setzen(befehl, args, aendern, meldung, antwort) {
    var s = site(), vorher = {}, auftrag = { aendern: aendern };
    if (s) EINSTELLUNGEN.forEach(function (k) { if (s[k] !== undefined) vorher[k] = klon(s[k]); });
    UNTERWEGS.push(auftrag);
    if (s) aendern(s);
    W.speicher = { status: "sichert" }; P.planen();
    function fertig() { UNTERWEGS.splice(UNTERWEGS.indexOf(auftrag), 1); }
    return Verbindung.befehl(befehl, args).then(function (r) {
      var felder = {}, jetzt = site();
      if (jetzt) { aendern(jetzt); EINSTELLUNGEN.forEach(function (k) { if (jetzt[k] !== undefined) felder[k] = jetzt[k]; }); }
      fertig();
      P.websiteStand.website(Object.assign(felder, antwort ? antwort(r) : null));
      W.speicher = { status: UNTERWEGS.length ? "sichert" : "ok", zeit: new Date() };
      veroeffAuffrischen(); P.websiteVorschauNeu();
      if (meldung) B.toast(meldung);
      P.planen();
      return r;
    }, function (f) {
      fertig();
      var jetzt = site();
      if (jetzt) { Object.assign(jetzt, vorher); darueber(jetzt); }
      websiteDaten("website", {}, true);
      W.speicher = { status: "fehler" };
      B.fehlerToast(f); P.planen();
    });
  }

  function farbschemata(s) {
    var f = s.farben || {}, schema = W.farben ? "eigen" : f.schema || "papier";
    var e = Object.assign({ hintergrund: "#f3f2f2", text: "#201e1d", akzent: "#0088b0" }, f.eigene || {}, W.farben || {});
    var reihen = Object.keys(SCHEMATA).map(function (k) { return [k, SCHEMATA[k], t("web.sc_" + k)]; })
      .concat([["eigen", { name: t("web.eigeneFarben"), bg: P.farbe(e.hintergrund) || "#f3f2f2", fg: P.farbe(e.text) || "#201e1d", acc: P.farbe(e.akzent) || "#0088b0" }, t("web.untenFestlegen")]]);
    function schemaSetzen(k) {
      if (schema === k) return;
      setzen("website_farben_setzen", { schema: k }, function (w) { w.farben = Object.assign({}, w.farben, { schema: k }); });
    }
    // Solange der Farbwähler offen ist, gilt die Farbe nur hier (W.farben); gespeichert wird die gewählte.
    function eigeneSetzen(feld, v, endgueltig) {
      W.farben = Object.assign({}, W.farben); W.farben[feld] = v;
      if (!endgueltig) { P.planen(); return; }
      var eigene = Object.assign({}, e, W.farben);
      W.farben = null;
      setzen("website_farben_setzen", { schema: "eigen", eigene: eigene }, function (w) { w.farben = { schema: "eigen", eigene: klon(eigene) }; });
    }
    return h("div", { class: "web-farbschema" },
      h("div", { class: "web-schemata", role: "radiogroup", "aria-label": t("web.farbschema") }, reihen.map(function (r) {
        var an = schema === r[0], c = farbenAus(r[1]);
        return h("button", { class: "web-kind", "data-schema": r[0], type: "button", role: "radio", "aria-checked": String(an), title: r[2], onClick: function () { schemaSetzen(r[0]); } },
          // Farben aus Daten nur geprüft (P.farbe) und als Wert (setProperty über das Stilobjekt).
          h("span", { class: "web-swatch", "aria-hidden": "true", style: { background: r[1].bg } }, h("span", { style: { background: r[1].fg } }), h("span", { style: { background: r[1].acc } }), h("span", { style: { background: c.a200 } })),
          h("span", { class: "web-kind-name" }, r[1].name), an ? icon("check", "flex:none;font-size:15px;color:var(--color-accent-700)") : null);
      })),
      // Die drei Farben gehören zur Wahl „Eigene Farben“ und stehen nur dann da.
      schema !== "eigen" ? null : h("div", { class: "web-eigene", role: "group", "aria-label": t("web.eigeneFarben") },
        [["hintergrund", "hintergrund"], ["text", "textfarbe"], ["akzent", "akzent"]].map(function (x) {
          return h("label", { class: "web-farbe" }, h("input", { type: "color", value: e[x[0]], "aria-label": t("web." + x[1]), onInput: function (ev) { eigeneSetzen(x[0], ev.target.value, false); }, onChange: function (ev) { eigeneSetzen(x[0], ev.target.value, true); } }),
            h("span", null, t("web." + x[1])), h("span", null, e[x[0]]));
        }),
        h("p", { class: "web-einst-hinweis" }, t("web.eigeneHinweis"))));
  }

  /** Die Themes als Karten (Website › Aussehen › Theme). */
  function themeTeil(s) {
    var heroTitel = s.name, heroCta = t("web.vMehr");
    function karte(info) {
      var k = info.kennung, x = THEMES[k] || THEMES.sentimental, an = s.theme === k, name = info.name;
      var z = function (w) { return h("span", { class: "tv-z", style: "width:" + w }); };
      var bild = function (st) { return h("span", { class: "tv-b halftone", style: st }); };
      var koerper;
      if (x.layout === "split") koerper = h("div", { style: "flex:1;min-height:0;display:grid;grid-template-columns:minmax(0,1.1fr) minmax(0,0.9fr);gap:12px;align-items:center;padding:14px" },
        h("div", { style: "display:flex;flex-direction:column;gap:7px" }, h("span", { class: "tv-h", style: "font-size:16px" }, heroTitel), z("90%"), z("70%"), h("span", { class: "tv-k" }, heroCta)), bild("aspect-ratio:3/4"));
      else if (x.layout === "statement") koerper = h("div", { style: "flex:1;min-height:0;display:flex;flex-direction:column;gap:10px;padding:14px" }, h("span", { class: "tv-h", style: "font-size:21px;-webkit-line-clamp:2" }, heroTitel), bild("flex:1;min-height:0"));
      else if (x.layout === "essay") koerper = h("div", { style: "flex:1;min-height:0;display:flex;flex-direction:column;align-items:center;gap:7px;padding:14px 18% 0;text-align:center" },
        h("span", { style: "font-size:6px;letter-spacing:0.1em;text-transform:uppercase;color:var(--s-a700)" }, t("web.essay")), h("span", { class: "tv-h", style: "font-size:13px" }, heroTitel), bild("width:100%;aspect-ratio:16/8"), z("100%"), z("100%"), z("82%"));
      else if (x.layout === "galerie") koerper = h("div", { style: "flex:1;min-height:0;display:flex;flex-direction:column;gap:8px;padding:12px 14px" },
        bild("flex:1;min-height:0;border-radius:0"), h("span", { class: "tv-h", style: "font-size:12px;-webkit-line-clamp:1" }, heroTitel), z("38%"));
      else if (x.layout === "kacheln") koerper = h("div", { style: "flex:1;min-height:0;display:flex;flex-direction:column;justify-content:flex-end;gap:8px;padding:12px 14px" },
        h("span", { class: "tv-h", style: "font-size:20px;-webkit-line-clamp:1" }, heroTitel),
        h("div", { style: "display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:5px" }, bild("aspect-ratio:1"), bild("aspect-ratio:1"), bild("aspect-ratio:1")));
      else koerper = h("div", { style: "flex:1;min-height:0;display:flex;align-items:center;padding:14px;background:var(--s-surface)" },
        h("div", { style: "flex:1;display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:10px;align-items:center" }, bild("aspect-ratio:1"),
          h("div", { style: "display:flex;flex-direction:column;gap:7px;padding:12px;border-radius:var(--s-lg);background:var(--s-raised)" }, h("span", { class: "tv-h", style: "font-size:11px" }, heroTitel), z("90%"), h("span", { class: "tv-k" }, heroCta))));
      return h("button", { class: "web-theme", type: "button", role: "radio", "aria-checked": String(an), title: t("web.themeAktivieren", { n: name }), "data-theme-kennung": k,
        onClick: function () {
          if (an) return;
          setzen("website_theme_setzen", { theme: k }, function (w) { w.theme = k; }, t("web.themeAktiviert", { n: name }));
        } },
        h("div", { class: "tv", style: siteVars(Object.assign({}, s, { theme: k }), "desktop"), "aria-hidden": "true" },
          h("div", { class: "tv-kopf" }, h("span", { class: "tv-name" }, s.name), h("span", { class: "tv-nav" }, h("span", null, t("web.vorschauStart")), h("span", null, t("web.texte")), h("span", null, t("web.vKontakt")))), koerper),
        h("span", { class: "web-theme-fuss" },
          h("span", { class: "web-theme-zeile" }, h("b", null, name), h("span", { class: "web-theme-status" }, an ? icon("check-circle") : null, t(an ? "web.aktiv" : "web.aktivieren"))),
          h("small", null, t("web." + (info.beschreibung || "th_" + k)))));
    }
    return h("div", { class: "web-themes", role: "radiogroup", "aria-label": t("wae.theme") }, themeListe(s).map(karte));
  }

  P.texte("web", {
    de: { at_vorschaubild: "Titelbild für „{t}“ geändert" },
    en: { at_vorschaubild: "Cover image for “{t}” changed" },
    fr: { at_vorschaubild: "Image de couverture de « {t} » modifiée" },
    es: { at_vorschaubild: "Imagen de portada de «{t}» modificada" }
  });
  function skizze(k) {
    var f = function (st) { return h("span", { class: "f", style: st }); }, z = function (w, hh) { return h("span", { class: "z", style: "width:" + w + (hh ? ";height:" + hh : "") }); };
    var innen;
    if (k === "liste") innen = h("span", { style: "display:flex;flex-direction:column;gap:7px;height:100%" }, [0, 1, 2].map(function () { return h("span", { style: "flex:1;display:flex;gap:7px;align-items:center" }, f("width:30%;height:100%"), h("span", { style: "flex:1;display:flex;flex-direction:column;gap:4px" }, z("80%"), z("55%"))); }));
    else innen = h("span", { style: "display:grid;grid-template-columns:repeat(3,1fr);gap:7px;height:100%" }, [0, 1, 2].map(function () { return h("span", { style: "display:flex;flex-direction:column;gap:4px" }, f("flex:1"), z("85%"), z("60%")); }));
    return h("span", { class: "web-layout-skizze", "aria-hidden": "true" }, innen);
  }

  /** Die Blogseite als Text (text_lesen): Nur mit einer Textliste zeigt sie die Beiträge. */
  function blogText(bp) { var e = bp ? B.daten("webBlogText:" + bp.id, "text_lesen", { id: bp.id }) : null; return e && e.status === "ok" ? e.wert : null; }
  /** „Textliste einfügen“: am Ende der Blogseite, gespeichert wie im Texteditor. */
  function textlisteEinfuegen(bp, x) {
    var bloecke = (x.bloecke || []).concat([{ art: "textliste", text: "", daten: { titel: t("web.alleTexte") } }]);
    Verbindung.befehl("text_speichern", { id: x.id, revision: x.revision, bloecke: bloecke }).then(function () {
      B.daten("webBlogText:" + bp.id, "text_lesen", { id: bp.id }, true); veroeffAuffrischen(); P.websiteVorschauNeu(); B.toast(t("web.textlisteEingefuegt", { t: bp.titel }));
    }, B.fehlerToast);
  }
  /** Blogseite (eine Auswahl) und Darstellung der Beiträge (Liste oder Karten). */
  function blogTeil(s) {
    var bp = s.seiten.find(function (x) { return s.blog && x.id === s.blog.seiteId; });
    var bt = blogText(bp), hatListe = !bt || (bt.bloecke || []).some(function (b) { return b.art === "textliste"; });
    function blogSetzen(args, meldung) {
      setzen("website_blog_setzen", args, function (w) { w.blog = Object.assign({}, w.blog, args); }, meldung);
    }
    var wahl = h("select", { class: "input", "aria-label": t("web.blogseite"), "data-k": "web-blogseite", onChange: function (ev) {
      var id = ev.target.value || null, x = s.seiten.find(function (y) { return y.id === id; });
      blogSetzen({ seiteId: id }, x ? t("web.blogGesetzt", { n: x.titel }) : t("web.blogAus"));
    } }, s.seiten.filter(function (x) { return !istStart(x); }).map(function (x) { return h("option", { value: x.id, selected: (bp && bp.id === x.id) || null }, x.titel); })
      .concat([h("option", { value: "", selected: bp ? null : true }, t("web.keinBlog"))]));
    return h("div", { class: "wae-blog" },
      B.einstellung({ id: "wae-blogseite", titel: t("web.blogseite"), text: bp ? t("web.blogOk", { t: bp.titel, s: bp.slug }) : t("web.blogOhne"), steuerung: wahl }),
      bp && !hatListe ? h("div", { class: "web-warn", "data-k": "web-blog-ohne-liste" }, h("span", null, icon("warning", "font-size:16px"), t("web.blogFehlt", { t: bp.titel })),
        B.knopf({ icon: "plus-circle", text: t("web.textlisteEinfuegen"), stil: "color:var(--color-accent-700);height:28px", k: "web-textliste-einfuegen", onClick: function () { textlisteEinfuegen(bp, bt); } })) : null,
      h("div", { class: "web-layouts", role: "radiogroup", "aria-label": t("web.blogLayout") }, LAYOUTS.map(function (k) {
        var aktiv = s.blog.layout === k;
        return h("button", { class: "web-layout", type: "button", role: "radio", "aria-checked": String(aktiv), disabled: !bp || null, "data-k": "web-layout-" + k, onClick: function () { if (!aktiv) blogSetzen({ layout: k }, t("web.layoutGesetzt", { n: t("web.ly_" + k) })); } },
          skizze(k), h("span", { class: "web-layout-name" }, h("span", null, t("web.ly_" + k)), aktiv ? icon("check-circle", "font-size:16px;color:var(--color-accent-700)") : null),
          h("span", { class: "web-layout-desc" }, t("web.lyd_" + k)));
      })),
      bp ? h("div", { class: "wa-knoepfe", "data-align": "start" }, B.knopf({ icon: "browsers", klasse: "pb-umrandet", text: t("web.blogseiteBearbeiten"), k: "web-blogseite-bearbeiten", onClick: function () { P.navigiere("text", bp.id); } })) : null);
  }

  // ------------------------------------------------------------ Veröffentlichen (ab Etappe 1, V2)
  /* Ein Knopf „Veröffentlichen · n“ oben rechts auf jeder Seite (rahmen.js) öffnet dieses Fenster
   * (docs/VEREINFACHUNG.md › 4.5); die Seite Website › Veröffentlichen gibt es nicht mehr. Oben die
   * Texte, für die etwas wartet, mit Häkchen: Ohne Häkchen bleibt ein Text zurückgehalten, bis er
   * wieder angehakt ist (der Kern merkt es sich). Darunter, was sonst mitgeht (Seiten, Gestaltung,
   * Einstellungen), und was fehlt: als Hinweis, denn es hält nichts auf; rot steht nur, was das
   * Veröffentlichen verhindert. Das Paket (ZIP) steht unter Website › Webspace. „Jetzt veröffentlichen“
   * sichert zuerst offene Seiten und Texte; dann übernimmt `website_veroeffentlichen` die angehakten
   * Texte, erzeugt die Website und überträgt sie auf den Webspace (prüft, gleicht ab, sichert); den
   * Fortschritt zeigt der Knopf. Die Zahl am Knopf zählt, was der nächste Klick veröffentlicht. */
  P.texte("vf", {
    de: { texte: "Texte", mitgehen: "Außerdem geht mit", aenderungen: "Änderungen", vt_neu: "kommt neu auf die Website", vt_revision: "überarbeitet", vt_entfernen: "geht von der Website", vt_zeitpunkt: "neuer Termin",
      zurueck: "zurückgehalten", ohneHaken: "Ohne Häkchen bleibt ein Text zurückgehalten, bis du ihn wieder anhakst.", alles: "Alles ist veröffentlicht.", laeuft: "Wird veröffentlicht …", laedtHoch: "Wird übertragen …",
      textUngesichert: "Ein Text ist noch nicht gespeichert. Veröffentlicht wird erst, wenn alle Texte gespeichert sind.",
      frueher: "Frühere Veröffentlichung wiederherstellen", frueherText: "Die Website zeigt dann wieder diesen Stand. Dein Entwurf bleibt, wie er ist; was er anders hat, wartet danach wieder auf „Veröffentlichen“.",
      frueherStand: "Stand vom {z}", wiederherstellen: "Wiederherstellen", stellt: "Wird wiederhergestellt …",
      whToast: "Wiederhergestellt. Publisher überträgt die Website jetzt auf den Webspace.", whOhneWebspace: "Wiederhergestellt, aber noch nicht online: Verbinde zuerst deinen Webspace.",
      whNichtHoch: "Wiederhergestellt, aber noch nicht auf dem Webspace. Unter Webspace steht, warum.",
      paketTitel: "Als Paket herunterladen", paketKnopf: "Herunterladen (ZIP)", paketNie: "Das Paket gibt es nach der ersten Veröffentlichung.",
      paketText: "Für andere Anbieter ohne SFTP, etwa Netlify: die zuletzt veröffentlichte Website als ZIP-Datei. Das Kontaktformular funktioniert dort nicht.",
      paketPasswort: "Mit Passwort für die ganze Website gibt es kein Paket: Das Passwort verlangt der Webserver, ein Paket kann es nicht mitbringen.",
      paketGespeichert: "Paket gespeichert: {ort}", paketViele: "Das Paket hat {n} Dateien. Cloudflare Pages nimmt beim Hineinziehen höchstens 1000; entpacke es und übertrage den Ordner mit Wrangler.",
      paketGross: "Größer als 25 MiB, das nimmt Cloudflare Pages nicht an: {l}" },
    en: { texte: "Texts", mitgehen: "Also included", aenderungen: "Changes", vt_neu: "new on the website", vt_revision: "revised", vt_entfernen: "leaves the website", vt_zeitpunkt: "new date",
      zurueck: "held back", ohneHaken: "Without a tick, a text is held back until you tick it again.", alles: "Everything is published.", laeuft: "Publishing …", laedtHoch: "Transferring …",
      textUngesichert: "A text is not saved yet. Publishing waits until all texts are saved.",
      frueher: "Restore an earlier publication", frueherText: "The website then shows this version again. Your draft stays as it is; whatever differs waits for “Publish” again.",
      frueherStand: "Version of {z}", wiederherstellen: "Restore", stellt: "Restoring …",
      whToast: "Restored. Publisher is now transferring the website to the web space.", whOhneWebspace: "Restored, but not online yet: connect your web space first.",
      whNichtHoch: "Restored, but not on the web space yet. The Web space page says why.",
      paketTitel: "Download as a package", paketKnopf: "Download (ZIP)", paketNie: "The package is available after the first publication.",
      paketText: "For other hosting providers without SFTP, such as Netlify: the most recently published website as a ZIP file. The contact form does not work there.",
      paketPasswort: "With a password for the whole website there is no package: the web server asks for the password, and a package cannot bring it along.",
      paketGespeichert: "Package saved: {ort}", paketViele: "The package has {n} files. Cloudflare Pages takes at most 1000 by drag and drop; unpack it and transfer the folder with Wrangler.",
      paketGross: "Larger than 25 MiB, which Cloudflare Pages does not accept: {l}" },
    fr: { texte: "Textes", mitgehen: "Également inclus", aenderungen: "Modifications", vt_neu: "nouveau sur le site", vt_revision: "révisé", vt_entfernen: "quitte le site", vt_zeitpunkt: "nouvelle date",
      zurueck: "retenu", ohneHaken: "Sans coche, un texte reste retenu jusqu’à ce que tu le coches à nouveau.", alles: "Tout est publié.", laeuft: "Publication …", laedtHoch: "Transfert …",
      textUngesichert: "Un texte n’est pas encore enregistré. La publication attend que tous les textes soient enregistrés.",
      frueher: "Restaurer une publication antérieure", frueherText: "Le site affiche alors à nouveau cette version. Ton brouillon reste tel quel ; ce qui diffère attend à nouveau « Publier ».",
      frueherStand: "Version du {z}", wiederherstellen: "Restaurer", stellt: "Restauration …",
      whToast: "Restauré. Publisher transfère maintenant le site vers l’hébergement.", whOhneWebspace: "Restauré, mais pas encore en ligne : connecte d’abord ton hébergement.",
      whNichtHoch: "Restauré, mais pas encore sur l’hébergement. La page Hébergement indique pourquoi.",
      paketTitel: "Télécharger en paquet", paketKnopf: "Télécharger (ZIP)", paketNie: "Le paquet est disponible après la première publication.",
      paketText: "Pour d’autres hébergeurs sans SFTP, par exemple Netlify : le site publié en dernier, en fichier ZIP. Le formulaire de contact n’y fonctionne pas.",
      paketPasswort: "Avec un mot de passe pour tout le site, pas de paquet : le serveur web demande le mot de passe, un paquet ne peut pas l’apporter.",
      paketGespeichert: "Paquet enregistré : {ort}", paketViele: "Le paquet contient {n} fichiers. Cloudflare Pages en prend au plus 1000 par glisser-déposer ; décompresse-le et transfère le dossier avec Wrangler.",
      paketGross: "Plus de 25 Mio, ce que Cloudflare Pages n’accepte pas : {l}" },
    es: { texte: "Textos", mitgehen: "También se incluye", aenderungen: "Cambios", vt_neu: "nuevo en el sitio", vt_revision: "revisado", vt_entfernen: "sale del sitio", vt_zeitpunkt: "nueva fecha",
      zurueck: "retenido", ohneHaken: "Sin marca, un texto queda retenido hasta que vuelvas a marcarlo.", alles: "Todo está publicado.", laeuft: "Publicando …", laedtHoch: "Transfiriendo …",
      textUngesichert: "Un texto aún no está guardado. La publicación espera a que todos los textos estén guardados.",
      frueher: "Restaurar una publicación anterior", frueherText: "El sitio vuelve a mostrar esa versión. Tu borrador se queda como está; lo que sea distinto vuelve a esperar a «Publicar».",
      frueherStand: "Versión del {z}", wiederherstellen: "Restaurar", stellt: "Restaurando …",
      whToast: "Restaurado. Publisher está transfiriendo el sitio al alojamiento.", whOhneWebspace: "Restaurado, pero aún no está en línea: conecta primero tu alojamiento web.",
      whNichtHoch: "Restaurado, pero aún no está en el alojamiento. La página Alojamiento web explica por qué.",
      paketTitel: "Descargar como paquete", paketKnopf: "Descargar (ZIP)", paketNie: "El paquete está disponible tras la primera publicación.",
      paketText: "Para otros proveedores sin SFTP, como Netlify: el sitio publicado por última vez, en un archivo ZIP. El formulario de contacto no funciona allí.",
      paketPasswort: "Con una contraseña para todo el sitio no hay paquete: la pide el servidor web, y un paquete no puede llevarla consigo.",
      paketGespeichert: "Paquete guardado: {ort}", paketViele: "El paquete tiene {n} archivos. Cloudflare Pages acepta como máximo 1000 al arrastrar; descomprímelo y transfiere la carpeta con Wrangler.",
      paketGross: "Más de 25 MiB, que Cloudflare Pages no acepta: {l}" }
  });
  var VF = { offen: false, haken: {}, laeuft: false, timer: 0, nr: 0, frueher: false, stellt: null, paket: false };
  var AE_ICON = { seite: "pencil-simple", seite_neu: "pencil-simple", seite_geloescht: "trash", texte: "article", blog: "newspaper", theme: "palette", farben: "swatches", design: "paint-brush", menue: "list", rahmen: "layout", favicon: "app-window" };
  function aeText(a, s) {
    var titel = a.titel;
    if (a.art === "theme") titel = themeName(s, a.titel);
    if (a.art === "farben") titel = a.titel === "eigen" ? t("web.eigeneFarben") : (SCHEMATA[a.titel] || { name: a.titel }).name;
    if (a.art === "texte" && Array.isArray(a.texte)) return t("web.ae_textliste", { l: a.texte.map(function (x) { var z = t("web.at_" + (x.aenderung || "revision"), { t: x.titel }); return z; }).join(", ") });
    if (a.art === "rahmen" && nurRecht(a)) return t("webn.ae_recht");
    if (a.art === "design") return t("wds.ae");
    if (["menue", "rahmen", "favicon"].indexOf(a.art) >= 0) return t("webn.ae_" + a.art);
    return t("web.ae_" + a.art, { t: titel });
  }
  /** Eine Änderung nur an Impressum oder Datenschutzerklärung (Website › Angaben). */
  function nurRecht(a) { var f = a.felder || []; return f.length > 0 && f.every(function (x) { return x === "recht"; }); }
  function aeZiel(a) {
    if (a.art === "seite" || a.art === "seite_neu") return function () { P.navigiere("text", a.seiteId); };
    if (a.art === "seite_geloescht" || a.art === "texte") return function () { P.navigiere("texte"); };
    if (a.art === "einstellungen") return function () { P.navigiere("website", "angaben"); };
    if (a.art === "rahmen" && nurRecht(a)) return function () { P.websiteFokus = "wan-recht"; P.navigiere("website", "angaben"); };
    if (a.art === "menue") return function () { P.navigiere("website", "seiten"); };
    var ziel = { blog: ["blog", "wae-blog"], favicon: ["kopf", "web-favicon"], farben: ["farben", "wae-farben"], design: ["farben", "wae-schrift"], rahmen: (a.felder || []).indexOf("logo") >= 0 ? ["kopf", "wae-logo"] : ["fuss", "wae-fuss"] }[a.art];
    return function () { if (ziel) P.websiteFokus = ziel[1]; P.navigiere.apply(null, ["website", "aussehen"].concat(ziel ? [ziel[0]] : [])); };
  }
  function vfWert() { var e = daten().webVeroeff; return e && e.status === "ok" ? e.wert : null; }
  /** Was wartet: {texte: [{id, titel, art, am, zurueck}], andere: [Änderung]}. Ein Text steht einzeln
   *  mit Häkchen; Texte, deren Website-Fassung schon feststeht, gehen mit. */
  function vfPunkte(v) {
    var texte = (v.texte || []).map(function (x) { return { id: x.textId, titel: x.titel, art: x.aenderung, am: x.erscheintAm || null, zurueck: !!x.zurueckgehalten }; });
    var ids = texte.map(function (x) { return x.id; }), andere = [];
    // Ab Etappe 2c ist eine Seite ein Text: Wartet sie als Text, zählt ihre Seitenänderung nicht doppelt.
    (v.aenderungen || []).forEach(function (a) {
      if (/^seite/.test(a.art) && ids.indexOf(a.seiteId) >= 0) return;
      if (a.art !== "texte" || !Array.isArray(a.texte)) { andere.push(a); return; }
      var rest = a.texte.filter(function (x) { return ids.indexOf(x.textId) < 0; });
      if (rest.length) andere.push(Object.assign({}, a, { texte: rest }));
    });
    return { texte: texte, andere: andere };
  }
  function vfAngehakt(x) { return Object.prototype.hasOwnProperty.call(VF.haken, x.id) ? VF.haken[x.id] : !x.zurueck; }
  function vfAnzahl(v) { if (!v) return 0; var p = vfPunkte(v); return p.texte.filter(vfAngehakt).length + p.andere.length; }
  /** Nach einer Änderung an Texten (Speichern, Ort): kurz danach neu zählen. Neu gezeichnet wird nur bei
   *  einem anderen Stand: Jeder Aufbau ersetzt die Knoten der Seite, auch unter dem Finger. Wie bei
   *  B.daten gilt nur die jüngste Anfrage: Ersetzt eine andere Auffrischung (auch nach dem Veröffentlichen)
   *  den Eintrag, verfällt die Antwort; läuft schon eine, zeichnet sie selbst. */
  function vfSpaeter() {
    clearTimeout(VF.timer);
    VF.timer = setTimeout(function () {
      var vorher = (P.zustand.daten || {}).webVeroeff, nr = ++VF.nr;
      if (!vorher || vorher.status !== "ok" || vorher.laeuft) return;
      Verbindung.befehl("website_veroeffentlichung", {}).then(function (w) {
        var d = P.zustand.daten || {};
        if (nr !== VF.nr || d.webVeroeff !== vorher || JSON.stringify(vorher.wert) === JSON.stringify(w)) return;
        d.webVeroeff = { status: "ok", wert: w }; P.planen();
      }, function () {});
    }, 600);
  }
  // Neu zählen nur, wo der Stand schon geladen ist: In der Einrichtung ist noch keine Website offen (409).
  P.beiWegwechsel(function () { VF.offen = false; VF.frueher = false; VF.haken = {}; if ((P.zustand.daten || {}).webVeroeff) vfSpaeter(); });
  function vfOeffnen() {
    VF.offen = true; VF.haken = {};
    veroeffAuffrischen(); P.webspace.auffrischen();
    websiteDaten("website", {}, true);
    P.planen();
    P.danach(function () { var d = document.querySelector('[data-k="vf"]'), el = d && (d.querySelector('[data-k="web-veroeffentlichen"]:not([disabled])') || d.querySelector('[data-k="vf-zu"]')); if (el) el.focus(); }, true);
  }
  function vfSchliessen() { VF.offen = false; VF.haken = {}; P.planen(); B.fokus("veroeff-knopf"); }
  function vfJetzt(v) {
    if (VF.laeuft) return;
    var zurueck = vfPunkte(v).texte.filter(function (x) { return !vfAngehakt(x); }).map(function (x) { return x.id; });
    VF.laeuft = true; P.planen();
    // Der Kern nimmt, was gespeichert ist: offene Angaben und Texte (auch Seiten) erst sichern.
    P.websiteAngaben.sichern().then(function () { return P.texteSichern ? P.texteSichern() : null; }).then(function () {
      return Verbindung.befehl("website_veroeffentlichen", { zurueckhalten: zurueck, versatzMinuten: -new Date().getTimezoneOffset() });
    }, function () { throw { text: t("vf.textUngesichert") }; }).then(function (r) {
      VF.laeuft = false; VF.offen = false; VF.haken = {};
      vfFertig(r, t("web.veroeffToast"), t("web.veroeffOhneWebspace"), t("web.veroeffNichtHoch"));
    }, function (f) { VF.laeuft = false; B.fehlerToast(f); veroeffAuffrischen(); P.planen(); });
  }
  /** Nach dem Veröffentlichen oder Wiederherstellen: alles auffrischen und ehrlich sagen, was
   *  geschieht (Etappe 0): „überträgt“ nur, wenn die Übertragung läuft (`hochladen` ist ohne Webspace
   *  oder solange die Ausgabe nicht hinausdarf null). Fehlende Bilder (`warnungen`) stehen dabei. */
  function vfFertig(r, hoch, ohne, nicht) {
    veroeffAuffrischen(); B.neuLaden("texte"); P.webspace.auffrischen();
    if (P.textKoepfeNeu) P.textKoepfeNeu();
    if (P.werkstatt) P.werkstatt.hintergrundFragen("kontakt", function () {
      return Verbindung.befehl("briefkasten_lesen", {}).then(function (b) { return !!(b && b.imBau); });
    });
    var mehr = r && Array.isArray(r.warnungen) && r.warnungen.length && r.wiederhergestellt != null ? " " + r.warnungen.join(" ") : "";
    var zumWebspace = function (text) { return { text: text, k: "web-toast-webspace", onClick: function () { P.navigiere("website", "webspace"); } }; };
    if (r && r.hochladen) B.toast(hoch + mehr);
    else if (P.webspace.verbunden() === false) B.toast(ohne + mehr, zumWebspace(t("web.webspaceVerbinden")));
    else B.toast(nicht + mehr, zumWebspace(t("web.zumWebspace")));
    P.planen(); B.fokus("veroeff-knopf");
  }
  /** „Frühere Veröffentlichung wiederherstellen“ (Übersicht): die Stände, die der Kern hält
   *  (`frueher`), neueste zuerst; je einer mit „Wiederherstellen“. */
  function whOeffnen() {
    VF.frueher = true; P.planen();
    P.danach(function () { var d = document.querySelector('[data-k="wh"]'), el = d && (d.querySelector('[data-k^="wh-los-"]:not([disabled])') || d.querySelector('[data-k="wh-zu"]')); if (el) el.focus(); }, true);
  }
  function whSchliessen() { VF.frueher = false; P.planen(); B.fokus("wu-frueher"); }
  function whJetzt(nummer) {
    if (VF.laeuft) return;
    VF.laeuft = true; VF.stellt = nummer; P.planen();
    Verbindung.befehl("website_stand_wiederherstellen", { nummer: nummer }).then(function (r) {
      VF.laeuft = false; VF.stellt = null; VF.frueher = false;
      vfFertig(r, t("vf.whToast"), t("vf.whOhneWebspace"), t("vf.whNichtHoch"));
    }, function (f) { VF.laeuft = false; VF.stellt = null; B.fehlerToast(f); veroeffAuffrischen(); P.planen(); });
  }
  function whFenster() {
    if (!VF.frueher) return null;
    var v = (daten().webVeroeff || {}).wert || {}, l = Array.isArray(v.frueher) ? v.frueher : [];
    return B.fenster({ k: "wh", titel: t("vf.frueher"), icon: "clock-counter-clockwise", breite: "520px", onSchliessen: whSchliessen, beschreibung: t("vf.frueherText"),
      inhalt: h("ul", { class: "vf-liste", "data-k": "wh-liste" }, l.map(function (x) {
        var hier = VF.stellt === x.nummer;
        return h("li", { class: "web-aenderung", "data-k": "wh-" + x.nummer }, icon("clock-counter-clockwise"), h("span", null, t("vf.frueherStand", { z: P.zeit(x.erstellt) })),
          B.aktionKnopf({ k: "wh-los-" + x.nummer, icon: hier ? "circle-notch" : null, text: hier ? t("vf.stellt") : t("vf.wiederherstellen"), aus: VF.laeuft, onClick: function () { whJetzt(x.nummer); } }, "btn-ghost pb-umrandet pb-zeilenaktion"));
      })) });
  }
  function vfTextZeile(x) {
    var an = vfAngehakt(x), art = [t("vf.vt_" + x.art)];
    if (x.am && x.art !== "entfernen") art.push(t("ts.geplantFuer", { zeit: P.zeit(x.am) }));
    if (!an) art.push(t("vf.zurueck"));
    return h("li", { class: "vf-text", "data-k": "vf-text-" + x.id, "data-aus": an ? null : "1" },
      h("label", null, h("input", { type: "checkbox", checked: an, "data-k": "vf-haken-" + x.id, onChange: function (e) { VF.haken[x.id] = !!e.target.checked; P.planen(); } }),
        h("span", { class: "vf-text-name" }, x.titel), h("span", { class: "vf-text-art" }, art.join(" · "))));
  }
  function vfFenster() {
    if (!VF.offen) return null;
    var e = daten().webVeroeff, v = vfWert(), s = site();
    if (!v) return B.fenster({ k: "vf", titel: t("web.veroeffentlichen"), icon: "cloud-arrow-up", breite: "560px", onSchliessen: vfSchliessen, inhalt: B.jeNach(e, t("web.veroeffentlichen"), function () { return null; }) });
    var p = vfPunkte(v), n = vfAnzahl(v), a = v.ausgabe || {};
    var warn = s && Array.isArray(s.seiten) ? pruefungen(s).filter(function (x) { return !x.ok; }) : [];
    var kann = n > 0 || v.nummer == null || !!a.veraltet || !!a.fehler;
    var knopf = VF.laeuft ? { icon: "circle-notch", text: t("vf.laeuft"), aus: true }
      : { icon: "cloud-arrow-up", text: t("web.jetztVeroeff"), aus: !kann, onClick: function () { vfJetzt(v); } };
    return B.fenster({ k: "vf", titel: t("web.veroeffentlichen"), icon: "cloud-arrow-up", breite: "560px", onSchliessen: vfSchliessen,
      beschreibung: v.zuletzt ? t("web.zuletzt", { z: P.zeit(v.zuletzt) }) : t("web.nie"),
      inhalt: h("div", { class: "vf" },
        P.webspace.hinweis(),
        p.texte.length ? h("section", { class: "vf-abschnitt", "aria-labelledby": "vf-texte-titel" },
          h("h3", { class: "vf-h", id: "vf-texte-titel" }, t("vf.texte")),
          h("ul", { class: "vf-liste" }, p.texte.map(vfTextZeile)),
          h("p", { class: "vf-notiz" }, t("vf.ohneHaken"))) : null,
        p.andere.length ? h("section", { class: "vf-abschnitt", "aria-labelledby": "vf-andere-titel", "data-k": "vf-andere" },
          h("h3", { class: "vf-h", id: "vf-andere-titel" }, t(p.texte.length ? "vf.mitgehen" : "vf.aenderungen")),
          h("ul", { class: "vf-liste" }, p.andere.map(function (x) {
            return h("li", { class: "web-aenderung" }, icon(AE_ICON[x.art] || "pencil-simple"), h("span", null, aeText(x, s)),
              h("button", { class: "btn btn-ghost pb-umrandet pb-zeilenaktion", type: "button", onClick: aeZiel(x) }, t("web.ansehen")));
          }))) : null,
        !p.texte.length && !p.andere.length ? h("p", { class: "vf-alles", "data-k": "vf-alles" }, icon("check-circle"), h("span", null, t("vf.alles"))) : null,
        P.websiteAufbau.pflicht(v, s),
        ausgabeBlock(v),
        v.zugriff === "passwort" ? zugriffHinweis(v) : null,
        warn.map(function (x) { return B.hinweis({ icon: "warning", art: "warnung", role: "note", k: "vf-warn-" + x.id, text: x.text, link: x.ziel ? { text: t("web.ansehen"), onClick: function () { P.navigiere.apply(null, x.ziel); }, k: "vf-warn-" + x.id + "-link" } : null }); })),
      fuss: B.aktionKnopf(Object.assign(knopf, { k: "web-veroeffentlichen" }), "btn-primary") });
  }
  /** Die Website als Paket (ZIP) für Anbieter ohne SFTP wie Cloudflare Pages (statik::paket): die
   *  zuletzt veröffentlichte Fassung, HTTPS immer erzwungen, ohne Briefkasten; ein ruhiger Abschnitt unter
   *  Website › Webspace. Im Programmfenster speichert sie der Dialog des Systems
   *  (werkstatt_website_herunterladen), sonst ein Link auf GET /api/website/paket. Mit Passwort für die
   *  ganze Website gibt es keines, vor der ersten Veröffentlichung auch nicht; dann steht da, warum. */
  function paketBlock() {
    var v = vfWert();
    if (!v) return null;
    var ws = P.zustand.werkstatt, k = { "data-k": "vf-paket", class: "btn btn-ghost pb-umrandet" }, aus;
    if (v.nummer == null) aus = h("p", { class: "web-p", "data-k": "vf-paket-nie" }, t("vf.paketNie"));
    else if (v.zugriff === "passwort") aus = h("p", { class: "web-p", "data-k": "vf-paket-passwort" }, t("vf.paketPasswort"));
    else if (ws && ws.dialog) {
      aus = h("button", Object.assign({ type: "button", "aria-busy": VF.paket ? "true" : null, disabled: VF.paket || null, onClick: paketSpeichern }, k),
        icon(VF.paket ? "circle-notch" : "download-simple"), h("span", null, t("vf.paketKnopf")));
    } else aus = h("a", Object.assign({ href: "/api/website/paket", download: "" }, k), icon("download-simple"), h("span", null, t("vf.paketKnopf")));
    var knopf = v.nummer != null && v.zugriff !== "passwort";
    return h("section", { class: "wsp-paket", "aria-labelledby": "vf-paket-titel", "data-k": "vf-paket-abschnitt" },
      h("div", null, h("h2", { class: "web-h2", id: "vf-paket-titel" }, t("vf.paketTitel")), h("p", { class: "web-p" }, t("vf.paketText")), knopf ? null : aus), knopf ? aus : null);
  }
  function paketSpeichern() {
    if (VF.paket) return;
    VF.paket = true; P.planen();
    Verbindung.werkstatt("werkstatt_website_herunterladen", {}).then(function (r) {
      VF.paket = false; P.planen();
      if (!r || !r.gespeichert) return;
      var mehr = [];
      if (r.dateien > 1000) mehr.push(t("vf.paketViele", { n: r.dateien }));
      if (r.zuGross && r.zuGross.length) mehr.push(t("vf.paketGross", { l: r.zuGross.join(", ") }));
      B.toast([t("vf.paketGespeichert", { ort: r.gespeichert })].concat(mehr).join(" "), null, mehr.length > 0);
    }, function (f) {
      VF.paket = false; P.planen();
      // Ohne Programmfenster: Mit dem nächsten Stand wird der Knopf wieder ein Link.
      if (f && f.code === "nicht_verfuegbar") Verbindung.werkstatt("werkstatt_stand", {}).then(P.werkstattUebernehmen, function () {});
      B.fehlerToast(f);
    });
  }
  /** Der Knopf oben rechts (rahmen.js): „Veröffentlichen · n“; solange veröffentlicht oder
   *  übertragen wird, sagt er es. Auf dem Handy nur das Symbol mit der Zahl. */
  function vfKnopf() {
    var v = vfWert(), n = vfAnzahl(v), hoch = P.webspace.laeuft(), laeuft = VF.laeuft;
    var titel = n ? (n === 1 ? t("web.offen1") : t("web.offen", { n: n })) : null, handy = B.breite() === "handy";
    var text = laeuft ? t("vf.laeuft") : hoch ? t("vf.laedtHoch") : t("web.veroeffentlichen");
    return B.aktionKnopf({ icon: laeuft || hoch ? "circle-notch" : "cloud-arrow-up", text: handy && titel && !laeuft && !hoch ? text + " · " + titel : text,
      zaehler: laeuft || hoch ? null : n || null, k: "veroeff-knopf", klasse: "pb-veroeff-knopf", nurSymbol: handy, titel: titel, onClick: vfOeffnen },
      n && !laeuft && !hoch ? "btn-primary" : "btn-ghost pb-umrandet");
  }
  P.veroeff = { knopf: vfKnopf, fenster: function () { return vfFenster() || whFenster(); }, oeffnen: vfOeffnen, frueher: whOeffnen, anzahl: vfAnzahl, auffrischen: vfSpaeter, paket: paketBlock };
  /** Die Prüfungen des Entwurfs vor dem Veröffentlichen (Fenster „Veröffentlichen“ und, kurz, Website ›
   *  Übersicht): Beschreibungen für Suchmaschinen (Seiten in einer Navigation) und Passwortschutz ohne
   *  Passwort; je {id, ok, text, ziel} mit dem Text der ersten betroffenen Seite als Ziel. */
  function pruefungen(s) {
    var seiten = Array.isArray(s.seiten) ? s.seiten : [];
    var titel = function (l) { return l.map(function (x) { return x.titel; }).join(", "); };
    var imMenue = {};
    ((s.aufbau && s.aufbau.menue) || []).forEach(function (e) { if (e.zeigen) imMenue[e.id] = true; });
    var ohne = seiten.filter(function (x) { return (istStart(x) || imMenue[x.id]) && !(x.beschreibung || "").trim(); });
    var ohnePw = seiten.filter(function (x) { return x.schutz && x.schutz.aktiv && !x.schutz.gesetzt; });
    return [
      { id: "beschreibung", ok: !ohne.length, text: ohne.length ? t("web.prOhne", { l: titel(ohne) }) : t("web.prOk"), ziel: ohne.length ? ["text", ohne[0].id] : null },
      { id: "schutz", ok: !ohnePw.length, text: ohnePw.length ? t("web.prSchutz", { l: titel(ohnePw) }) : t("web.prSchutzOk"), ziel: ohnePw.length ? ["text", ohnePw[0].id] : null }
    ];
  }
  /** Die erzeugte statische Website (ab 1.0.0): scheiterte der Bau oder ist sie veraltet, ein
   *  Hinweis (ab Etappe 1 erzeugt „Jetzt veröffentlichen“ sie neu); dazu, warum sie noch nicht auf den
   *  Webspace darf, und die Hinweise des letzten Baus (Verweise ins Leere). Steht alles, sagt der
   *  Block nichts. */
  function ausgabeBlock(v) {
    var a = v.ausgabe;
    if (!a || v.nummer == null) return null;
    var aus = [];
    if (a.fehler || a.veraltet) {
      aus.push(B.hinweis({ icon: "warning-circle", art: a.fehler ? "fehler" : "warnung", k: "web-ausgabe-veraltet",
        titel: t(a.fehler ? "web10.fehlerTitel" : "web10.veraltetTitel"), text: a.fehler || t("web10.veraltetText") }));
    }
    if (a.nichtHochladbar) aus.push(B.hinweis({ icon: "warning", art: "warnung", k: "web-ausgabe-hochladen", titel: t("web10.hochladenTitel"), text: a.nichtHochladbar }));
    var w = a.warnungen || [];
    if (w.length) {
      aus.push(B.hinweis({ icon: "info", k: "web-ausgabe-hinweise", titel: w.length === 1 ? t("web10.hinweise1") : t("web10.hinweiseN", { n: w.length }), text: t("web10.hinweiseText"),
        mehr: h("ul", { class: "pb-punkte" }, w.map(function (x) { return h("li", null, x); })) }));
    }
    return aus;
  }
  /** Für die Übersicht: die erzeugte Website als Prüfung (erst nach der ersten Veröffentlichung). */
  function ausgabePruefung(v) {
    var a = v && v.ausgabe;
    if (!a || v.nummer == null) return null;
    var ok = !a.fehler && !a.veraltet;
    return { id: "ausgabe", ok: ok, text: t(ok ? "web10.pruefOk" : a.fehler ? "web10.pruefFehler" : "web10.pruefVeraltet"), onClick: ok ? null : vfOeffnen };
  }
  /** Stand des Zugriffs mit Link zu Website › Angaben › Zugriff. */
  function zugriffHinweis(v) {
    var art = v.zugriff === "passwort" ? "passwort" : "oeffentlich";
    return B.hinweis({ icon: art === "passwort" ? "lock-simple" : "globe-simple", k: "web-zugriff-hinweis",
      text: t("wsu.zugriff", { z: t("wsu.z_" + art) }),
      link: { text: t("web5.zugriffLink"), onClick: function () { P.websiteFokus = "wan-zugriff"; P.navigiere("website", "angaben"); }, k: "web-zugriff-link" } });
  }

  // ------------------------------------------------------------ Vorschau (Renderer der Website)
  /* Ab 0.2.0 zeichnet der Server die Vorschau mit demselben Renderer und denselben Theme-Dateien
   * wie die Website (website::vorschau, Befund B11, Abnahme 18): den Entwurf unter
   * <vorschau>/_entwurf/<pfad>/, wahlweise die erzeugte Website unter ihrer Adresse, beides in der
   * eigenen Herkunft der Vorschau (ab 1.0.0; der Entwurf so, wie der Bau ihn nähme). Das iframe liegt außerhalb des
   * gezeichneten Baums (`portal`), weil die Oberfläche bei jedem Zeichnen neue Knoten setzt und ein
   * iframe dabei neu laden würde; der Baum enthält die Leiste und einen Platzhalter
   * [data-vorschau-platz], und solange der im Dokument steht, ist das Portal sichtbar. */
  var portal = null;
  function portalHolen() {
    if (portal) return portal;
    var rahmen = document.createElement("div");
    rahmen.className = "web-vorschau-portal";
    rahmen.hidden = true;
    document.body.appendChild(rahmen);
    portal = { rahmen: rahmen, iframe: null, src: null };
    portalRahmen(null);
    new MutationObserver(portalPruefen).observe(document.body, { childList: true, subtree: true });
    window.addEventListener("resize", portalPruefen);
    window.addEventListener("scroll", portalPruefen, true);
    return portal;
  }
  /* Ein frischer Rahmen für jede andere Adresse: Lädt ein bestehender eine neue, legt der Browser dafür einen
   * eigenen Eintrag im Verlauf an, und „Zurück“ bliebe auf derselben Seite der Oberfläche stehen. Dieselbe
   * Adresse noch einmal (nach einer Änderung am Entwurf) lädt im selben Rahmen, ohne Eintrag und ohne Blitzen. */
  function portalRahmen(src) {
    if (src && portal.adresse === src) { portal.iframe.src = src; return; }
    var iframe = document.createElement("iframe");
    iframe.className = "web-vorschau-iframe";
    iframe.setAttribute("data-k", "web-vorschau-iframe");
    /* Die Seite im Rahmen braucht Skripte (Entschlüsseln, Suche), ihre eigene Herkunft (Schlüssel in
     * sessionStorage, suche.json) und Formulare (Kennwort, Suche). Sie darf aber nie das Fenster der
     * Oberfläche umlenken und keine Fenster öffnen. Die Vorschau ist eine andere Herkunft als die
     * Oberfläche, deshalb hebt allow-same-origin den Rahmen nicht auf. no-referrer: Die Vorschau
     * erfährt nicht, auf welcher Seite der Oberfläche sie steht. */
    iframe.setAttribute("sandbox", "allow-scripts allow-same-origin allow-forms");
    iframe.setAttribute("referrerpolicy", "no-referrer");
    if (src) iframe.src = src;
    if (portal.iframe) portal.rahmen.replaceChild(iframe, portal.iframe); else portal.rahmen.appendChild(iframe);
    portal.iframe = iframe; portal.adresse = src;
  }
  /* Ab 0.5.0 ist die Vorschau eine Seite im Rahmen (Seitenkopf, Werkzeugleiste): Das Portal liegt
   * genau über dem Platzhalter im Inhalt. Flächen, die darüber aufgehen (Menüs, Schublade, Fläche
   * der eingeklappten Leiste, Suchpalette, Fenster), verdecken es, solange sie offen sind. */
  function portalPruefen() {
    if (!portal) return;
    var platz = document.querySelector("[data-vorschau-platz]");
    if (!platz) {
      if (!portal.rahmen.hidden) { portal.rahmen.hidden = true; portal.src = null; portalRahmen(null); }
      return;
    }
    var r = platz.getBoundingClientRect();
    // Eingeklappt (Website › Aussehen, schmal) hat der Platz keine Fläche.
    if (!r.width || !r.height) { portal.rahmen.hidden = true; return; }
    var src = mitFarbmodus(platz.getAttribute("data-vorschau-platz"));
    if (portal.src !== src) { portal.src = src; portalRahmen(src); }
    var st = portal.rahmen.style, ifs = portal.iframe.style;
    st.borderRadius = getComputedStyle(platz).borderRadius;
    st.left = Math.round(r.left) + "px"; st.top = Math.round(r.top) + "px"; st.width = Math.round(r.width) + "px"; st.height = Math.round(r.height) + "px";
    // Website › Aussehen: die Seite so breit wie auf dem Desktop (data-breite), verkleinert auf den Platz.
    // Mit data-genau (Website-Vorschau im Editor) auch schmaler als der Platz genau so breit, mittig:
    // Handy und Tablet zeigen dann ihre echte Breite statt der des Platzes.
    var soll = Number(platz.getAttribute("data-breite")) || 0;
    if (soll > r.width && r.width > 0) {
      var f = r.width / soll;
      ifs.position = "absolute"; ifs.left = "0"; ifs.top = "0"; ifs.width = soll + "px"; ifs.height = Math.round(r.height / f) + "px";
      ifs.transform = "scale(" + f + ")"; ifs.transformOrigin = "0 0";
    } else if (soll && platz.hasAttribute("data-genau")) {
      ifs.position = ifs.left = ifs.top = ifs.transform = ifs.transformOrigin = ""; ifs.width = soll + "px"; ifs.height = "100%";
    } else ifs.position = ifs.left = ifs.top = ifs.width = ifs.height = ifs.transform = ifs.transformOrigin = "";
    // Nur der Teil im Inhalt der Seite: Rollt der Platz aus ihm heraus, bleiben Kopf und Leisten frei.
    var huelle = platz.closest(".pb-seiteninhalt"), c = huelle ? huelle.getBoundingClientRect() : null;
    var ab = c ? [c.top - r.top, r.right - c.right, r.bottom - c.bottom, c.left - r.left].map(function (x) { return Math.max(0, Math.round(x)); }) : [0, 0, 0, 0];
    st.clipPath = ab.some(Boolean) ? "inset(" + ab.join("px ") + "px)" : "";
    portal.rahmen.setAttribute("data-geraet", platz.getAttribute("data-geraet") || "desktop");
    portal.iframe.title = platz.getAttribute("data-titel") || "";
    portal.rahmen.hidden = false;
    var verdeckt = !!document.querySelector(".pb-menue, .pb-nav-schublade, .pb-flyout:not([hidden]), .pb-palette-schleier, .pb-modal-schleier");
    portal.rahmen.style.visibility = verdeckt ? "hidden" : "";
  }

  /** Lädt die Vorschau neu, wenn sie zu sehen ist (nach einer gespeicherten Änderung am Entwurf). */
  P.websiteVorschauNeu = function () { if (portal && portal.src) { portal.src = null; portalPruefen(); } };
  /* Die Website-Vorschau im Editor (ab dem Baukasten, seiten/text.js) nutzt dasselbe Portal: Sie legt
   * einen Platzhalter an und ruft zeigen() nach dem Zeichnen. entwurf(pfad) ist die Adresse des
   * Entwurfs oder null, solange website_lesen noch lädt (dann fragt es danach). */
  P.websitePortal = {
    zeigen: function () { portalHolen(); portalPruefen(); },
    entwurf: function (pfad) {
      var e = websiteDaten("website"), s = e && e.status === "ok" ? e.wert : null;
      return s ? vorschauBasis(s) + pfad : null;
    }
  };

  /** Website › Vorschau (Weg website/vorschau[/<seite>]): Fassung und Gerät in der Werkzeugleiste. */
  function vorschauSeite(weg, z, e, s) {
    var seite = vorschauSeiteVon(s, weg);
    // Zurück zum Text der gezeigten Seite, ohne Seite zur Übersicht.
    var zurueck = { icon: "arrow-left", text: t("web.zurueck"), ziel: weg.teile[1] ? ["text", seite ? seite.id : weg.teile[1]] : ["website"], k: "web-vorschau-zurueck" };
    objektMelden(weg);
    var tx = daten().texte;
    if (!s || (weg.teile[1] && tx && tx.status === "laedt")) return B.seite({ scroll: "web-vorschau", aktionen: [zurueck], inhalt: B.jeNach(e, t("web.titel"), function () { return null; }, { skelett: 4, k: "web-vorschau-skelett" }) });
    var b = B.breite();
    // Auf dem Handy immer das Smartphone (wie im Seiteneditor, ohne Gerätewahl).
    var geraet = b === "handy" ? "smartphone" : W.vorschauGeraet || (b === "tablet" ? "tablet" : "desktop");
    var fassung = W.vorschauFassung || "entwurf";
    var pfad = oeffentlicherPfad(seite);
    // Beide Fassungen mit den Adressen des Web-Ordners (`/` am Ende, ab 1.0.0 auch der Entwurf).
    var ziel = pfad === "/" ? "/" : pfad + "/";
    var src = fassung === "entwurf" ? vorschauBasis(s) + ziel : vorschauWebsite(s, ziel);
    var platz = fassung === "veroeffentlicht" && !s.veroeffentlicht
      ? B.leer({ k: "web-vorschau-leer", icon: "globe-simple", text: [h("b", null, t("web.nochNicht")), " ", t("web.nochNichtText")],
        aktion: h("button", { class: "btn btn-ghost pb-umrandet", type: "button", "data-k": "web-vorschau-leer-aktion", onClick: vfOeffnen }, icon("cloud-arrow-up"), t("web.veroeffentlichen")) })
      : h("div", { class: "web-vorschau-platz", "data-vorschau-platz": src, "data-geraet": geraet, "data-titel": t("web.vRahmen", { f: t(fassung === "entwurf" ? "web.vEntwurf" : "web.vVeroeff"), g: t("web." + geraet) }) });
    P.danach(function () { portalHolen(); portalPruefen(); });
    return B.seite({
      scroll: "web-vorschau",
      aktionen: [zurueck, { text: t("web.vNeuerTab"), href: src, extern: true, k: "web-vorschau-tab" }],
      werkzeuge: [B.umschalter([["entwurf", t("web.vEntwurf")], ["veroeffentlicht", t("web.vVeroeff")]].map(function (x) {
        return { text: x[1], an: fassung === x[0], k: "web-vorschau-fassung-" + x[0], onClick: function () { W.vorschauFassung = x[0]; P.planen(); } };
      }), t("web.vFassung"), { "data-k": "web-vorschau-fassung" })],
      ansicht: [farbmodusUmschalter(s, "web-vorschau-farbmodus"), b === "handy" ? null : B.umschalter(Object.keys(GERAETE).map(function (g) {
        return { icon: GERAETE[g].icon, titel: t("web." + g), an: geraet === g, k: "web-vorschau-geraet-" + g, onClick: function () { W.vorschauGeraet = g; P.planen(); } };
      }), t("web.vGeraet"), { "data-k": "web-vorschau-geraet" })].filter(Boolean),
      vollbild: { an: !!z.fokus, k: z.fokus ? "web-vollbild-zu" : "web-vollbild", onClick: function () { vollbildUmschalten(z); } },
      status: { links: [seite ? seite.titel : null, t(fassung === "entwurf" ? "web.vEntwurf" : "web.vVeroeff"), t("web." + geraet)] },
      randlos: true, inhaltAttr: { class: "web-inhalt web-vorschau", "data-k": "web-vorschau" },
      inhalt: [h("p", { class: "web-vorschau-hinweis", "data-k": "web-vorschau-hinweis" }, t(fassung === "entwurf" ? "web.vHinweisEntwurf" : "web.vHinweisVeroeff"),
        dunkelHinweis(s) ? " " + dunkelHinweis(s) : null), platz]
    });
  }

  // ------------------------------------------------------------ Gemeinsame Teile der Seiten (ab 0.5.0)
  /** Speicherstand im Seitenkopf: „✓ Entwurf gespeichert“ (Uhrzeit als Hinweis), während des
   *  Sicherns „Wird gespeichert …“ (Einstellungen wie Theme und Farben, `setzen`). */
  function sicherungStand() {
    var sp = W.speicher, laeuft = UNTERWEGS.length > 0;
    return { k: "web-sicherung", icon: laeuft ? "circle-notch" : "check", text: laeuft ? t("web.sichert") : t("web.gesichert"),
      titel: !laeuft && sp && sp.zeit ? t("web.gesichertUm", { zeit: P.zeit(sp.zeit, "uhr") }) : null };
  }
  /** Eine Seite des Bereichs Website. Auf dem Handy steht der Name der Seite nur in der Kopfzeile des
   *  Rahmens (titelOben). */
  function webSeite(o) {
    return B.seite(Object.assign({ titelOben: true }, o, {
      aktionen: [].concat(o.aktionen || []),
      primaer: o.primaer || null,
      inhaltAttr: Object.assign({ class: "web-inhalt" }, o.inhaltAttr || {})
    }));
  }

  // Ein alter Anker führt gezielt zu seiner neuen Seite. Der Fokus wartet auf die geladenen Felder.
  var sprung = null;
  function sprungAusfuehren() {
    if (P.websiteFokus) { sprung = P.websiteFokus; P.websiteFokus = null; }
    if (!sprung) return;
    var el = document.querySelector(P.auswahl("data-k", sprung));
    if (!el) return;
    // Erst springen, wenn auf der Seite nichts mehr lädt: Sonst rückt das Ziel weg, sobald ein Abschnitt
    // darüber seine Daten bekommt (Website › Angaben, ab Etappe 4a).
    var inhalt = el.closest(".pb-seiteninhalt");
    if (inhalt && inhalt.querySelector(".pb-laden, [class^='pb-skelett']")) return;
    sprung = null;
    el.scrollIntoView({ block: "center" });
    var wahl = 'input:enabled,textarea:enabled,button:enabled,select:enabled';
    var feld = el.matches(wahl) ? el : el.querySelector(wahl);
    if (!feld) { el.tabIndex = -1; feld = el; }
    feld.focus({ preventScroll: true });
  }
  /* Wege früherer Fassungen: Gestaltung und Blog sind Reiter von Website › Aussehen, die Menüs stehen unter
   * Website › Seiten, Einstellungen und Kontaktformular unter Website › Angaben. */
  function umleiten(weg) {
    var a = weg.teile;
    if (a[0] === "einstellungen" && a[1] === "favicon") { sprung = "web-favicon"; return ["website", "aussehen", "kopf"]; }
    if (a[0] === "einstellungen" || a[0] === "kontaktformular") {
      sprung = a[0] === "kontaktformular" ? "wan-kontakt" : a[1] === "zugriff" ? "wan-zugriff" : null;
      return ["website", "angaben"];
    }
    if (a[0] === "angaben" && a.length > 1) return ["website", "angaben"];
    if (a[0] === "aussehen" && a.length > 1) {
      var r = reiterVon(weg);
      return a.length === 2 && r === a[1] ? null : ["website", "aussehen"].concat(r === "theme" ? [] : [r]);
    }
    if (a[0] === "seiten" && a[1] === "neu") { P.websiteSeiten.neu(); return ["website", "seiten"]; }
    // Eine Seite ist ein Text.
    if (a[0] === "seiten" && a[1]) return ["text", a[1]];
    if (a[0] === "gestaltung") {
      if (a[1] === "menues") return ["website", "seiten"];
      sprung = a[2] === "favicon" ? "web-favicon" : { farben: "wae-farben", logo: "wae-logo", "kopf-fuss": "wae-fuss" }[a[1]] || null;
      var ziel = a[2] === "favicon" ? "kopf" : { farben: "farben", logo: "kopf", "kopf-fuss": "fuss" }[a[1]];
      return ["website", "aussehen"].concat(ziel ? [ziel] : []);
    }
    if (a[0] === "blog") return ["website", "aussehen", "blog"];
    return bereichVon(weg) ? null : ["website"];
  }

  // ------------------------------------------------------------ Aussehen
  /* Fünf Reiter, der gewählte steht in der Adresse (…/aussehen/<reiter>, ohne: Theme). Links die
   * Einstellungen des Reiters, rechts die Vorschau des Entwurfs, die nach jeder gespeicherten Änderung neu
   * lädt (P.websiteVorschauNeu) und beim Rollen stehen bleibt; unter „Blog“ zeigt sie die Blogseite. Ist die
   * Seite schmal, steht die Vorschau über den Einstellungen und lässt sich einklappen (auf dem Handy ist sie
   * zuerst zu). Desktop zeigt die Seite 1280 px breit, verkleinert. */
  var REITER = ["theme", "farben", "kopf", "blog", "fuss"];
  function reiterVon(weg) { var a = weg.teile[1]; return REITER.indexOf(a) > 0 ? a : "theme"; }
  /** Ein Abschnitt; `still`: Der Reiter nennt ihn schon, die Überschrift steht nur für Vorlesende da. */
  function abschnitt(id, titel, text, inhalt, still) {
    return h("section", { class: "wae-abschnitt", id: id, "data-k": id, "aria-labelledby": id + "-titel" },
      h("h2", { class: still ? "pb-unsichtbar" : "web-h2", id: id + "-titel" }, titel), text ? h("p", { class: "web-p" }, text) : null, inhalt);
  }
  /** Ob Website › Aussehen auf dieser Website schon einmal offen war (Schritt 2 der Übersicht, Etappe
   *  4c); die Oberfläche merkt es sich je Website (P.jeWebsite), der Kern kennt es nicht. */
  var GESEHEN = "publisher.aussehen-gesehen";
  P.websiteAussehenGesehen = function () { return P.lesen(P.jeWebsite(GESEHEN)) === "1"; };
  /** Teile des eigenen Designs (website_design.js), nur wenn der Kern es kennt (website_lesen.design). */
  function designTeil(s, teile, zuruecksetzen) {
    var th = THEMES[s.theme] || THEMES.sentimental;
    return P.websiteDesign.teil({ s: s, setzen: setzen, info: themeInfo(s, s.theme), teile: teile, zuruecksetzen: zuruecksetzen, theme: { id: s.theme, name: themeName(s, s.theme), ecken: th.lg, knopf: th.pill } });
  }
  /** Aufklappzeile „Feinheiten“: Ecken, Knöpfe, Abstände und Breite, selten gebraucht. */
  var FEIN = ["ecken", "knoepfe", "abstand", "breite"];
  function feinheiten(s) {
    var offen = !!W.feinheiten;
    return h("section", { class: "wae-abschnitt wae-fein", "data-k": "wae-fein" },
      h("h2", { class: "wae-fein-kopf" }, h("button", { type: "button", class: "wae-klapp", "data-k": "wae-fein-kopf", "aria-expanded": String(offen), "aria-controls": "wae-fein-inhalt", onClick: function () { W.feinheiten = !offen; P.planen(); } },
        B.chevron(offen), h("span", null, t("wae.fein")), h("small", null, t(P.websiteDesign.angepasst(s, FEIN) ? "wae.feinAngepasst" : "wae.feinText")))),
      h("div", { id: "wae-fein-inhalt", hidden: offen ? null : true }, offen ? designTeil(s, FEIN, true) : null));
  }
  function reiterInhalt(r, s) {
    var design = s.design && typeof s.design === "object";
    if (r === "farben") return [abschnitt("wae-farben", t("wae.farben"), null, farbschemata(s)),
      design ? abschnitt("wae-schrift", t("wae.schrift"), null, designTeil(s, ["schrift"])) : null, design ? feinheiten(s) : null];
    if (r === "kopf") return [abschnitt("wae-logo", t("webn.logo"), null, P.websiteAufbau.logo(s)),
      design ? abschnitt("wae-kopf", t("wds.kopf"), null, designTeil(s, ["kopf"])) : null,
      abschnitt("wae-menue", t("wae.menue"), null, h("p", { class: "web-p" }, t("wae.menueText"), " ", h("a", { href: P.adresse("website", "seiten"), "data-k": "wae-zu-seiten" }, t("wae.menueLink")))),
      abschnitt("wae-favicon", t("webo.favicon"), null, P.websiteOptionen.favicon(s))];
    if (r === "blog") return abschnitt("wae-blog", t("wae.blog"), t("web.blogText"), blogTeil(s), true);
    if (r === "fuss") return abschnitt("wae-fuss", t("wae.fuss"), t("webn.fussText", { jahr: new Date().getFullYear(), name: s.name }), P.websiteAufbau.fuss(s), true);
    return abschnitt("wae-theme", t("wae.theme"), t("wae.themeText"), themeTeil(s), true);
  }
  function vorschauNeben(s, r) {
    var handy = B.breite() === "handy", geraet = W.aussehenGeraet || (handy ? "smartphone" : "desktop"), zu = W.vorschauZu == null ? handy : W.vorschauZu;
    var blog = r === "blog" && s.blog ? s.seiten.find(function (x) { return x.id === s.blog.seiteId; }) : null;
    P.danach(function () { portalHolen(); portalPruefen(); });
    return h("section", { class: "wae-vorschau", "data-k": "wae-vorschau", "data-zu": zu ? "1" : null, "aria-labelledby": "wae-vorschau-titel" },
      h("div", { class: "wae-vorschau-kopf" },
        h("h2", { class: "wae-vorschau-titel", id: "wae-vorschau-titel" }, t("wae.vorschau")),
        // Nur schmal, wenn die Vorschau über den Einstellungen steht (seiten-website.css).
        h("button", { class: "wae-klapp wae-vorschau-klapp", type: "button", "data-k": "wae-vorschau-klapp", "aria-expanded": String(!zu), "aria-controls": "wae-vorschau-inhalt", onClick: function () { W.vorschauZu = !zu; P.planen(); } }, B.chevron(!zu), h("span", null, t("wae.vorschau"))),
        h("div", { class: "wae-vorschau-wahl" }, farbmodusUmschalter(s, "wae-farbmodus"), B.umschalter([["desktop", "desktop"], ["smartphone", "device-mobile"]].map(function (x) {
          return { icon: x[1], titel: t("web." + x[0]), an: geraet === x[0], k: "wae-geraet-" + x[0], onClick: function () { W.aussehenGeraet = x[0]; P.planen(); } };
        }), t("wae.geraet"), { "data-k": "wae-geraet" }),
          h("a", { class: "btn btn-ghost btn-icon pb-iknopf", href: P.adresse("website", "vorschau"), title: t("wae.vorschauGross"), "aria-label": t("wae.vorschauGross"), "data-k": "wae-vorschau-gross" }, icon("corners-out")))),
      h("div", { class: "wae-vorschau-inhalt", id: "wae-vorschau-inhalt" },
        h("div", { class: "web-vorschau-platz", "data-vorschau-platz": vorschauBasis(s) + (blog ? oeffentlicherPfad(blog) + "/" : "/"), "data-geraet": geraet, "data-breite": geraet === "desktop" ? "1280" : null,
          "data-titel": t("wae.rahmen", { g: t("web." + geraet) }) }),
        h("p", { class: "wae-vorschau-text", "data-k": "wae-vorschau-text" }, t(blog ? "wae.vorschauBlog" : "wae.vorschauText"), dunkelHinweis(s) ? " " + dunkelHinweis(s) : null)));
  }
  function aussehenSeite(weg, e, s) {
    if (s && !P.websiteAussehenGesehen()) P.merken(P.jeWebsite(GESEHEN), "1");
    var r = reiterVon(weg), reiter = REITER.map(function (x) { return { id: x, text: t("wae.r_" + x), ziel: ["website", "aussehen"].concat(x === "theme" ? [] : [x]), an: x === r }; });
    if (!s) return webSeite({ scroll: "web-aussehen", reiter: reiter, inhaltAttr: { "data-bereich": "aussehen" }, inhalt: B.jeNach(e, t("web.titel"), function () { return null; }, { skelett: 4, k: "web-skelett" }) });
    return webSeite({
      // Auf dem Handy bleibt der Kopf bei den Reitern; scheitert das Speichern, sagt es eine Meldung.
      scroll: "web-aussehen-" + r, stand: sicherungStand(), statusImMenue: false, reiter: reiter,
      inhaltAttr: { "data-bereich": "aussehen", "data-k": "web-aussehen", "data-reiter": r },
      inhalt: h("div", { class: "wae" }, h("div", { class: "wae-abschnitte" }, reiterInhalt(r, s)), vorschauNeben(s, r))
    });
  }

  /** Vollbild ein oder aus. Rollt die ganze Seite (Handy, niedrige Fenster), steht der Seitenkopf
   *  danach wieder oben im Bild, damit nichts verschoben beginnt. */
  function vollbildUmschalten(z) {
    B.schliessen(); P.setze({ fokus: !z.fokus });
    P.danach(function () { var k = document.querySelector(".pb-seitenkopf"); if (k && k.getBoundingClientRect().top < 0 && k.scrollIntoView) k.scrollIntoView({ block: "start" }); });
  }
  // Esc verlässt das Vollbild, wenn kein Menü offen ist (Menüs schließt der Rahmen).
  document.addEventListener("keydown", function (e) {
    if (e.key !== "Escape" || !P.zustand.fokus || P.zustand.offen || P.zustand.palette) return;
    if (!P.zustand.weg || P.zustand.weg.name !== "website") return;
    P.setze({ fokus: false });
  }, true);

  /** Die Seite der Vorschau ist das Objekt des Wegs: „Website / Vorschau“ über dem Titel „Kontakt“. */
  function objektMelden(weg) {
    if (bereichVon(weg) !== "vorschau") return;
    var seite = vorschauSeiteVon(site(), weg);
    P.setzeObjekt(seite ? { titel: seite.titel, ziel: ["text", seite.id] } : null);
  }

  // ------------------------------------------------------------ Seite
  P.seite("website", {
    fokusFaehig: true,
    umleiten: umleiten,
    betreten: function (weg) {
      websiteDaten("website", {}, true);
      B.daten("texte", "texte_liste", {}, true);
      B.daten("taxonomie", "taxonomie_liste", {}, true);
      veroeffAuffrischen();
      var b = bereichVon(weg);
      // Aus dem Editor („So sieht es auf der Website aus“) immer der Entwurf.
      if (b === "vorschau" && weg.teile[1]) W.vorschauFassung = "entwurf";
      if (b === "angaben") P.websiteAngaben.betreten(websiteDaten);
      // Ohne Website-Funktion fragt nichts den Webspace (der Kern antwortet dann 409 website_aus).
      if ((b === "webspace" || b === "uebersicht") && P.websiteAn()) P.webspace.betreten();
      if (b === "uebersicht") uebersichtAuffrischen();
      objektMelden(weg);
    },
    wechsel: function (weg) {
      var b = bereichVon(weg);
      // Vollbild gibt es nur in der Vorschau.
      if (b !== "vorschau") P.zustand.fokus = false;
      if (b === "uebersicht") { veroeffAuffrischen(); uebersichtAuffrischen(); }
      if (b === "vorschau" || b === "aussehen" || b === "seiten") websiteDaten("website", {}, true);
      if (b === "seiten") B.daten("texte", "texte_liste", {}, true);
      if (b === "angaben") P.websiteAngaben.betreten(websiteDaten);
      // Ohne Website-Funktion fragt nichts den Webspace (der Kern antwortet dann 409 website_aus).
      if ((b === "webspace" || b === "uebersicht") && P.websiteAn()) P.webspace.betreten();
      objektMelden(weg);
    },
    bau: function (weg, z) {
      var bereich = bereichVon(weg);
      P.danach(sprungAusfuehren);
      var e = websiteDaten("website");
      B.daten("texte", "texte_liste"); B.daten("taxonomie", "taxonomie_liste"); B.daten("webVeroeff", "website_veroeffentlichung");
      var s = e && e.status === "ok" ? e.wert : null;
      if (bereich === "uebersicht") return P.websiteUebersicht.seite({ e: e, s: s, pruefungen: s && Array.isArray(s.seiten) ? pruefungen(s) : null, ausgabePruefung: ausgabePruefung });
      if (bereich === "vorschau") return vorschauSeite(weg, z, e, s);
      if (bereich === "angaben") return P.websiteAngaben.seite({ e: e, s: s, webSeite: webSeite, websiteDaten: websiteDaten });
      if (bereich === "aussehen") return aussehenSeite(weg, e, s);
      // Seiten und Webspace: wirken sofort, ohne Speicherstand. Titel und Symbol kommen aus dem Register (navigation.js).
      var teile = s ? (bereich === "seiten" ? P.websiteSeiten.ansicht(s) : P.webspace.ansicht(s) || {}) : { inhalt: B.jeNach(e, t("web.titel"), function () { return null; }, { skelett: 4, k: "web-skelett" }) };
      return [webSeite({
        scroll: "web-" + bereich, anzahl: teile.anzahl, aktionen: teile.aktionen || null, primaer: teile.primaer || null,
        inhaltAttr: { "data-bereich": bereich, "data-k": "web-" + bereich },
        inhalt: teile.inhalt
      }), teile.dialog || null];
    }
  });
})();
