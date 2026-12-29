/* Publisher · Einstellungen › Updates (ab 1.0.0, docs/UPDATES.md, src/updates.rs).
 *
 * Updates gelten für die ganze Werkstatt, nicht für eine Website. Der Abschnitt zeigt die laufende Fassung,
 * die letzte Prüfung und, wenn es eines gibt, das Update mit Fassung, Datum, Neuerungen und Größe.
 * „Jetzt prüfen“ fragt die Quelle sofort. Von selbst sucht der Kern kurz nach dem Start und dann täglich,
 * solange der Schalter an ist; was er findet, bietet die Seitenleiste an (P.updates.angebot).
 * „Laden“ holt das Paket dieses Systems und prüft es; „Installieren“ (nur Windows) startet nach einer
 * Rückfrage das Installationsprogramm, und Publisher beendet sich. Unter macOS und Linux nennt der
 * Abschnitt den Ort des Pakets und wie man es installiert. Ab Werk kommen Updates von den Releases auf
 * GitHub; eine eigene Quelle steht unter „Erweitert“. Ein Teil der Einstellungen (P.einstellungen.teil).
 *
 * Befehle (POST /api/werkstatt, docs/BEFEHLE.md „Werkstatt“):
 *   updates_stand → {fassung, system, adresse, benutzer, passwort (nur ob es eines gibt),
 *     vonSelbst, laeuft,
 *     letzte: {zeit, ergebnis: "aktuell"|"update"|"fehler", grund, text, fassung} | null,
 *     update: {fassung, datum, neuerungen: {de, en?, fr?, es?}, datei, groesse} | null,
 *     paket: {fassung, datei, groesse, zeit, ort} | null, installieren: "starten"|"von_hand"}
 *   updates_einstellungen_setzen {adresse, benutzer?, passwort?, passwortEntfernen?} → Stand
 *     (leere Adresse: GitHub; leeres Passwort: unverändert)
 *   updates_von_selbst_setzen {an} → Stand
 *   updates_pruefen → Stand (auch eine Ablehnung steht in `letzte`)
 *   updates_laden → Stand mit `paket`; 424 `pruefsumme` oder `zu_gross`, wenn die Datei nicht passt
 *   updates_installieren → {gestartet, fassung}; 409 `von_hand` (macOS, Linux), `ohne_fenster`,
 *     `pruefsumme` (das Paket hat sich verändert und ist gelöscht)
 * Kein Befehl liefert das Passwort. Das Feld leert sich nach jedem Versuch. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t, E = P.einst;

  P.texte("upd", {
    de: {
      intro: "Neue Fassungen von Publisher kommen von GitHub. Publisher übernimmt nur, was SlowAutomatics signiert hat, und nie eine ältere Fassung. Laden und installieren musst du selbst anstoßen.",
      angebot: "Publisher {f} ist da", angebotLang: "Publisher {f} ist da. Ansehen und installieren",
      vonSelbst: "Von selbst nach Updates suchen", vonSelbstAn: "Publisher sucht von selbst nach Updates", vonSelbstAus: "Publisher sucht nur noch mit „Jetzt prüfen“",
      vonSelbstText: "Kurz nach dem Start und danach einmal am Tag fragt Publisher nach einer neuen Fassung. Gibt es eine, steht unten in der Seitenleiste ein Hinweis. GitHub sieht dabei deine IP-Adresse und die Fassung von Publisher.",
      vonSelbstTextEigene: "Kurz nach dem Start und danach einmal am Tag fragt Publisher deine Quelle nach einer neuen Fassung. Gibt es eine, steht unten in der Seitenleiste ein Hinweis. Die Quelle sieht dabei deine IP-Adresse und die Fassung von Publisher.",
      fassungTitel: "Fassung", diese: "Diese Fassung: {f}", zuletzt: "Zuletzt geprüft", nie: "noch nie", jetztPruefen: "Jetzt prüfen", prueft: "Prüft …",
      aktuellTitel: "Publisher ist aktuell", quelleNennt: "Die Quelle nennt Fassung {f}.", updateTitel: "Publisher {f} ist da", fehlerTitel: "Prüfung gescheitert",
      g_signatur: "Nicht von SlowAutomatics signiert: nicht installieren", g_verbindung: "Quelle nicht erreichbar", g_zertifikat: "Zertifikat der Quelle ungültig",
      g_zeit: "Quelle antwortet nicht rechtzeitig", g_anmeldung: "Anmeldung abgelehnt", g_nicht_gefunden: "Kein Update gefunden",
      g_status: "Die Quelle meldet einen Fehler", g_weiterleitung: "Weiterleitung abgelehnt", g_zu_gross: "Antwort größer als erlaubt", g_format: "Format unbekannt",
      g_produkt: "Kein Update für Publisher", g_manifest: "Angaben fehlerhaft", g_schluesselbund: "Schlüsselbund nicht erreichbar", g_passwort_fehlt: "Passwort fehlt",
      neuTitel: "Neue Fassung", datum: "Erschienen", groesse: "Größe", neuerungen: "Neuerungen", laden: "Laden", laedt: "Lädt …",
      ladenText: "Publisher lädt das Paket für dieses System und prüft Größe und Prüfsumme. Installiert wird noch nichts.",
      ohnePaket: "Für dieses System gibt es zu dieser Fassung noch kein Paket. Sieh später wieder nach.",
      paketTitel: "Bereit zur Installation", paket: "Paket", paketText: "Geladen und geprüft: Größe und Prüfsumme passen zu den signierten Angaben von SlowAutomatics.",
      installieren: "Installieren", installierenText: "Publisher prüft das Paket noch einmal, startet das Installationsprogramm und schließt sich. Deine Websites bleiben, wie sie sind.",
      installierenFrage: "Publisher {f} installieren?", installierenFrageText: "Publisher schließt sich gleich und startet das Installationsprogramm. Deine Websites bleiben, wie sie sind; danach öffnest du Publisher wie gewohnt.",
      gestartetTitel: "Das Installationsprogramm startet", gestartetText: "Publisher schließt sich gleich. Folge den Schritten des Installationsprogramms und öffne Publisher danach wieder.",
      ort: "Ort", ortKopieren: "Ort kopieren", befehl: "Befehl", befehlKopieren: "Befehl kopieren",
      h_macos: "Beende Publisher. Öffne dann die Datei mit einem Doppelklick und zieh Publisher in den Ordner „Programme“; ersetze die alte Fassung. Deine Websites bleiben, wo sie sind.",
      h_linux: "Beende Publisher und installiere das Paket im Terminal mit dem Befehl darunter. Deine Websites bleiben, wo sie sind.",
      quelleTitel: "Eigene Quelle", quelleText: "Nur nötig, wenn deine Updates nicht von GitHub kommen sollen, etwa von einem Server in deinem Netz. Auch dort nimmt Publisher nur an, was SlowAutomatics signiert hat. Ein Passwort liegt im Schlüsselbund dieses Rechners, nicht in einer Datei.",
      adresse: "Adresse", adresseHilfe: "Beginnt mit https://. Leer lassen für GitHub.",
      benutzer: "Benutzer", benutzerHilfe: "Leer lassen, wenn die Quelle keine Anmeldung verlangt.", passwort: "Passwort", passwortPh: "unverändert",
      passwortGesetzt: "Ein Passwort ist gespeichert. Leer lassen, um es zu behalten.", passwortEntfernen: "Passwort entfernen", speichern: "Speichern",
      gespeichert: "Gespeichert", geladenToast: "Geladen und geprüft", passwortEntferntToast: "Passwort entfernt",
      schutz: "Publisher prüft die Signatur von SlowAutomatics, bevor es etwas übernimmt, und die Prüfsumme des Pakets beim Laden und noch einmal vor der Installation."
    },
    en: {
      intro: "New versions of Publisher come from GitHub. Publisher only accepts what SlowAutomatics has signed, and never an older version. Downloading and installing only happen when you start them.",
      angebot: "Publisher {f} is available", angebotLang: "Publisher {f} is available. View and install",
      vonSelbst: "Look for updates automatically", vonSelbstAn: "Publisher looks for updates automatically", vonSelbstAus: "Publisher now only looks when you choose “Check now”",
      vonSelbstText: "Shortly after starting and then once a day, Publisher asks for a new version. If there is one, a note appears at the bottom of the sidebar. GitHub sees your IP address and the version of Publisher when this happens.",
      vonSelbstTextEigene: "Shortly after starting and then once a day, Publisher asks your source for a new version. If there is one, a note appears at the bottom of the sidebar. The source sees your IP address and the version of Publisher when this happens.",
      fassungTitel: "Version", diese: "This version: {f}", zuletzt: "Last checked", nie: "never", jetztPruefen: "Check now", prueft: "Checking …",
      aktuellTitel: "Publisher is up to date", quelleNennt: "The source lists version {f}.", updateTitel: "Publisher {f} is available", fehlerTitel: "Check failed",
      g_signatur: "Not signed by SlowAutomatics: do not install", g_verbindung: "Source not reachable", g_zertifikat: "Source certificate not valid",
      g_zeit: "Source did not answer in time", g_anmeldung: "Sign-in rejected", g_nicht_gefunden: "No update found",
      g_status: "The source reports an error", g_weiterleitung: "Redirect rejected", g_zu_gross: "Response larger than allowed", g_format: "Unknown format",
      g_produkt: "Not an update for Publisher", g_manifest: "Faulty details", g_schluesselbund: "Keychain not reachable", g_passwort_fehlt: "Password missing",
      neuTitel: "New version", datum: "Released", groesse: "Size", neuerungen: "What’s new", laden: "Download", laedt: "Downloading …",
      ladenText: "Publisher downloads the package for this system and checks its size and checksum. Nothing is installed yet.",
      ohnePaket: "There is no package for this system in this version yet. Check again later.",
      paketTitel: "Ready to install", paket: "Package", paketText: "Downloaded and checked: size and checksum match the details signed by SlowAutomatics.",
      installieren: "Install", installierenText: "Publisher checks the package once more, starts the installer and closes. Your websites stay as they are.",
      installierenFrage: "Install Publisher {f}?", installierenFrageText: "Publisher will close and start the installer. Your websites stay as they are; afterwards you open Publisher as usual.",
      gestartetTitel: "The installer is starting", gestartetText: "Publisher is about to close. Follow the steps of the installer and then open Publisher again.",
      ort: "Location", ortKopieren: "Copy location", befehl: "Command", befehlKopieren: "Copy command",
      h_macos: "Quit Publisher. Then open the file with a double click and drag Publisher into the Applications folder, replacing the old version. Your websites stay where they are.",
      h_linux: "Quit Publisher and install the package in a terminal with the command below. Your websites stay where they are.",
      quelleTitel: "Your own source", quelleText: "Only needed if your updates should not come from GitHub, for example from a server in your network. There too, Publisher only accepts what SlowAutomatics has signed. A password is kept in this computer’s keychain, not in a file.",
      adresse: "Address", adresseHilfe: "Starts with https://. Leave empty for GitHub.",
      benutzer: "User name", benutzerHilfe: "Leave empty if the source does not ask you to sign in.", passwort: "Password", passwortPh: "unchanged",
      passwortGesetzt: "A password is saved. Leave empty to keep it.", passwortEntfernen: "Remove password", speichern: "Save",
      gespeichert: "Saved", geladenToast: "Downloaded and checked", passwortEntferntToast: "Password removed",
      schutz: "Publisher checks the SlowAutomatics signature before accepting anything, and the package checksum when downloading and again before installing."
    },
    fr: {
      intro: "Les nouvelles versions de Publisher viennent de GitHub. Publisher n’accepte que ce que SlowAutomatics a signé, et jamais une version plus ancienne. Le téléchargement et l’installation ne se font que lorsque tu les lances.",
      angebot: "Publisher {f} est disponible", angebotLang: "Publisher {f} est disponible. Voir et installer",
      vonSelbst: "Chercher les mises à jour automatiquement", vonSelbstAn: "Publisher cherche les mises à jour automatiquement", vonSelbstAus: "Publisher ne cherche plus qu’avec « Vérifier maintenant »",
      vonSelbstText: "Peu après le démarrage, puis une fois par jour, Publisher demande s’il y a une nouvelle version. S’il y en a une, une indication apparaît en bas de la barre latérale. GitHub voit alors ton adresse IP et la version de Publisher.",
      vonSelbstTextEigene: "Peu après le démarrage, puis une fois par jour, Publisher demande à ta source s’il y a une nouvelle version. S’il y en a une, une indication apparaît en bas de la barre latérale. La source voit alors ton adresse IP et la version de Publisher.",
      fassungTitel: "Version", diese: "Cette version : {f}", zuletzt: "Dernière vérification", nie: "jamais", jetztPruefen: "Vérifier maintenant", prueft: "Vérification …",
      aktuellTitel: "Publisher est à jour", quelleNennt: "La source indique la version {f}.", updateTitel: "Publisher {f} est disponible", fehlerTitel: "Échec de la vérification",
      g_signatur: "Pas signé par SlowAutomatics : ne pas installer", g_verbindung: "Source injoignable", g_zertifikat: "Certificat de la source non valide",
      g_zeit: "La source n’a pas répondu à temps", g_anmeldung: "Connexion refusée", g_nicht_gefunden: "Aucune mise à jour trouvée",
      g_status: "La source signale une erreur", g_weiterleitung: "Redirection refusée", g_zu_gross: "Réponse plus grande que permis", g_format: "Format inconnu",
      g_produkt: "Pas une mise à jour de Publisher", g_manifest: "Indications erronées", g_schluesselbund: "Trousseau injoignable", g_passwort_fehlt: "Mot de passe manquant",
      neuTitel: "Nouvelle version", datum: "Parue le", groesse: "Taille", neuerungen: "Nouveautés", laden: "Télécharger", laedt: "Téléchargement …",
      ladenText: "Publisher télécharge le paquet pour ce système et vérifie sa taille et sa somme de contrôle. Rien n’est encore installé.",
      ohnePaket: "Il n’y a pas encore de paquet pour ce système dans cette version. Reviens plus tard.",
      paketTitel: "Prêt à installer", paket: "Paquet", paketText: "Téléchargé et vérifié : la taille et la somme de contrôle correspondent aux indications signées par SlowAutomatics.",
      installieren: "Installer", installierenText: "Publisher vérifie encore une fois le paquet, lance le programme d’installation et se ferme. Tes sites restent tels quels.",
      installierenFrage: "Installer Publisher {f} ?", installierenFrageText: "Publisher va se fermer et lancer le programme d’installation. Tes sites restent tels quels ; ensuite tu ouvres Publisher comme d’habitude.",
      gestartetTitel: "Le programme d’installation démarre", gestartetText: "Publisher va se fermer. Suis les étapes du programme d’installation, puis rouvre Publisher.",
      ort: "Emplacement", ortKopieren: "Copier l’emplacement", befehl: "Commande", befehlKopieren: "Copier la commande",
      h_macos: "Quitte Publisher. Ouvre ensuite le fichier d’un double-clic et fais glisser Publisher dans le dossier Applications en remplaçant l’ancienne version. Tes sites restent où ils sont.",
      h_linux: "Quitte Publisher et installe le paquet dans un terminal avec la commande ci-dessous. Tes sites restent où ils sont.",
      quelleTitel: "Ta propre source", quelleText: "Utile seulement si tes mises à jour ne doivent pas venir de GitHub, mais par exemple d’un serveur de ton réseau. Là aussi, Publisher n’accepte que ce que SlowAutomatics a signé. Un mot de passe est gardé dans le trousseau de cet ordinateur, pas dans un fichier.",
      adresse: "Adresse", adresseHilfe: "Commence par https://. Laisse vide pour GitHub.",
      benutzer: "Nom d’utilisateur", benutzerHilfe: "Laisse vide si la source ne demande pas de connexion.", passwort: "Mot de passe", passwortPh: "inchangé",
      passwortGesetzt: "Un mot de passe est enregistré. Laisse vide pour le garder.", passwortEntfernen: "Supprimer le mot de passe", speichern: "Enregistrer",
      gespeichert: "Enregistré", geladenToast: "Téléchargé et vérifié", passwortEntferntToast: "Mot de passe supprimé",
      schutz: "Publisher vérifie la signature de SlowAutomatics avant d’accepter quoi que ce soit, et la somme de contrôle du paquet au téléchargement puis de nouveau avant l’installation."
    },
    es: {
      intro: "Las nuevas versiones de Publisher vienen de GitHub. Publisher solo acepta lo que SlowAutomatics ha firmado, y nunca una versión anterior. La descarga y la instalación solo ocurren cuando tú las inicias.",
      angebot: "Publisher {f} está disponible", angebotLang: "Publisher {f} está disponible. Ver e instalar",
      vonSelbst: "Buscar actualizaciones automáticamente", vonSelbstAn: "Publisher busca actualizaciones automáticamente", vonSelbstAus: "Publisher ya solo busca con «Comprobar ahora»",
      vonSelbstText: "Poco después de iniciarse y luego una vez al día, Publisher pregunta si hay una versión nueva. Si la hay, aparece un aviso abajo en la barra lateral. GitHub ve entonces tu dirección IP y la versión de Publisher.",
      vonSelbstTextEigene: "Poco después de iniciarse y luego una vez al día, Publisher pregunta a tu fuente si hay una versión nueva. Si la hay, aparece un aviso abajo en la barra lateral. La fuente ve entonces tu dirección IP y la versión de Publisher.",
      fassungTitel: "Versión", diese: "Esta versión: {f}", zuletzt: "Última comprobación", nie: "nunca", jetztPruefen: "Comprobar ahora", prueft: "Comprobando …",
      aktuellTitel: "Publisher está al día", quelleNennt: "La fuente indica la versión {f}.", updateTitel: "Publisher {f} está disponible", fehlerTitel: "La comprobación falló",
      g_signatur: "No firmado por SlowAutomatics: no instalar", g_verbindung: "Fuente no accesible", g_zertifikat: "Certificado de la fuente no válido",
      g_zeit: "La fuente no respondió a tiempo", g_anmeldung: "Inicio de sesión rechazado", g_nicht_gefunden: "No se encontró ninguna actualización",
      g_status: "La fuente informa de un error", g_weiterleitung: "Redirección rechazada", g_zu_gross: "Respuesta mayor de lo permitido", g_format: "Formato desconocido",
      g_produkt: "No es una actualización de Publisher", g_manifest: "Datos erróneos", g_schluesselbund: "Llavero no accesible", g_passwort_fehlt: "Falta la contraseña",
      neuTitel: "Nueva versión", datum: "Publicada", groesse: "Tamaño", neuerungen: "Novedades", laden: "Descargar", laedt: "Descargando …",
      ladenText: "Publisher descarga el paquete para este sistema y comprueba su tamaño y su suma de comprobación. Todavía no se instala nada.",
      ohnePaket: "Aún no hay paquete para este sistema en esta versión. Vuelve a mirar más tarde.",
      paketTitel: "Listo para instalar", paket: "Paquete", paketText: "Descargado y comprobado: el tamaño y la suma de comprobación coinciden con los datos firmados por SlowAutomatics.",
      installieren: "Instalar", installierenText: "Publisher comprueba el paquete una vez más, inicia el instalador y se cierra. Tus sitios quedan como están.",
      installierenFrage: "¿Instalar Publisher {f}?", installierenFrageText: "Publisher se cerrará e iniciará el instalador. Tus sitios quedan como están; después abres Publisher como siempre.",
      gestartetTitel: "El instalador se está iniciando", gestartetText: "Publisher se cerrará enseguida. Sigue los pasos del instalador y luego vuelve a abrir Publisher.",
      ort: "Ubicación", ortKopieren: "Copiar ubicación", befehl: "Orden", befehlKopieren: "Copiar orden",
      h_macos: "Cierra Publisher. Abre luego el archivo con un doble clic y arrastra Publisher a la carpeta Aplicaciones, sustituyendo la versión anterior. Tus sitios se quedan donde están.",
      h_linux: "Cierra Publisher e instala el paquete en un terminal con la orden de abajo. Tus sitios se quedan donde están.",
      quelleTitel: "Tu propia fuente", quelleText: "Solo hace falta si tus actualizaciones no deben venir de GitHub, sino, por ejemplo, de un servidor de tu red. También allí Publisher solo acepta lo que SlowAutomatics ha firmado. Una contraseña se guarda en el llavero de este ordenador, no en un archivo.",
      adresse: "Dirección", adresseHilfe: "Empieza por https://. Déjala vacía para GitHub.",
      benutzer: "Usuario", benutzerHilfe: "Déjalo vacío si la fuente no pide iniciar sesión.", passwort: "Contraseña", passwortPh: "sin cambios",
      passwortGesetzt: "Hay una contraseña guardada. Déjalo vacío para conservarla.", passwortEntfernen: "Quitar contraseña", speichern: "Guardar",
      gespeichert: "Guardado", geladenToast: "Descargado y comprobado", passwortEntferntToast: "Contraseña quitada",
      schutz: "Publisher comprueba la firma de SlowAutomatics antes de aceptar nada, y la suma de comprobación del paquete al descargarlo y otra vez antes de instalarlo."
    }
  });

  /* stand: die letzte Antwort des Kerns; laeuft: der Knopf, dessen Befehl gerade läuft (pruefen, laden,
   * installieren, speichern); form: die Felder der Quelle (das Passwort nur bis zum nächsten Versuch);
   * frage: die Rückfrage vor dem Installieren ist offen; gestartet: das Installationsprogramm startet. */
  var U = { stand: null, fehler: null, laeuft: null, form: null, frage: false, gestartet: null, vonSelbst: null, nr: 0, timer: 0 };

  function formAus(s) { s = s || {}; return { adresse: s.adresse || "", benutzer: s.benutzer || "", passwort: "", feld: null, fehler: null }; }
  function uebernehmen(s) {
    U.stand = s || null; U.fehler = null;
    if (!U.form) U.form = formAus(s);
    // Prüft der Kern gerade im Hintergrund, sieht die Seite gleich wieder nach.
    clearTimeout(U.timer);
    if (s && s.laeuft) U.timer = setTimeout(standLaden, 2000);
    P.planen();
  }
  /** Der Stand vom Kern; nur die Antwort der jüngsten Anfrage zählt. */
  function standLaden() {
    var nr = ++U.nr;
    Verbindung.werkstatt("updates_stand", {}).then(function (s) { if (nr === U.nr) uebernehmen(s); },
      function (f) { if (nr === U.nr) { U.fehler = f; P.planen(); } });
  }
  /** Ein Befehl der Updates; solange er läuft, sind die Knöpfe gesperrt. */
  function ausfuehren(name, a, was) {
    U.laeuft = was; U.nr++; P.planen();
    return Verbindung.werkstatt(name, a || {}).then(function (r) { U.laeuft = null; return r; }, function (f) { U.laeuft = null; P.planen(); throw f; });
  }
  /** Der Schalter gilt sofort; scheitert der Kern, springt er zurück. */
  function vonSelbstSetzen(an) {
    U.vonSelbst = an;
    ausfuehren("updates_von_selbst_setzen", { an: an }, "speichern").then(function (s) { U.vonSelbst = null; uebernehmen(s); B.toast(t(an ? "upd.vonSelbstAn" : "upd.vonSelbstAus")); },
      function (f) { U.vonSelbst = null; P.planen(); E.fehlerToast(f); });
  }
  function pruefen() { if (!U.laeuft) ausfuehren("updates_pruefen", {}, "pruefen").then(uebernehmen, function (f) { E.fehlerToast(f); standLaden(); }); }
  function paketLaden() {
    if (U.laeuft) return;
    ausfuehren("updates_laden", {}, "laden").then(function (s) { uebernehmen(s); B.toast(t("upd.geladenToast")); }, function (f) { E.fehlerToast(f); standLaden(); });
  }
  function installieren() {
    if (U.laeuft) return;
    ausfuehren("updates_installieren", {}, "installieren").then(function (r) { U.frage = false; U.gestartet = r || {}; P.planen(); },
      function (f) { U.frage = false; E.fehlerToast(f); standLaden(); });
  }
  /** Speichert die Quelle; ein leeres Passwort lässt das gespeicherte, wie es ist. */
  function speichern() {
    var f = U.form, a = { adresse: f.adresse.trim() };
    if (U.laeuft) return;
    if (f.benutzer.trim()) a.benutzer = f.benutzer.trim();
    if (f.passwort) a.passwort = f.passwort;
    ausfuehren("updates_einstellungen_setzen", a, "speichern").then(function (s) {
      U.form = formAus(s); uebernehmen(s); B.toast(t("upd.gespeichert"));
    }, function (fehler) { feldFehler(fehler); });
  }
  /** Entfernt das Passwort; Adresse und Benutzer bleiben, wie sie gespeichert sind. */
  function passwortEntfernen() {
    var s = U.stand || {}, a = { adresse: s.adresse || "", passwortEntfernen: true };
    if (U.laeuft) return;
    if (s.benutzer) a.benutzer = s.benutzer;
    ausfuehren("updates_einstellungen_setzen", a, "speichern").then(function (neu) {
      U.form.passwort = ""; uebernehmen(neu); B.toast(t("upd.passwortEntferntToast"));
    }, function (fehler) { feldFehler(fehler); });
  }
  function feldFehler(fehler) {
    var f = U.form, feld = fehler && fehler.details && fehler.details.feld;
    // Das Passwortfeld leert sich nach jedem Versuch.
    f.passwort = "";
    f.fehler = B.fehlerText(fehler);
    f.feld = ["adresse", "benutzer", "passwort"].indexOf(feld) >= 0 ? feld : null;
    if (f.feld) B.fokus("upd-" + f.feld);
    P.planen();
  }

  // ------------------------------------------------------------ Fassung und letzte Prüfung
  function ergebnis(s) {
    var l = s.letzte;
    if (U.laeuft === "pruefen" || s.laeuft === "pruefen") return B.hinweis({ icon: "arrows-clockwise", text: t("upd.prueft"), k: "upd-ergebnis", attr: { "data-ergebnis": "laeuft" } });
    if (!l) return null;
    if (l.ergebnis === "update") return B.hinweis({ icon: "arrow-circle-up", titel: t("upd.updateTitel", { f: l.fassung }), k: "upd-ergebnis", attr: { "data-ergebnis": "update" } });
    if (l.ergebnis === "aktuell") {
      return B.hinweis({ icon: "seal-check", titel: t("upd.aktuellTitel"), text: l.fassung && l.fassung !== s.fassung ? t("upd.quelleNennt", { f: l.fassung }) : null,
        k: "upd-ergebnis", attr: { "data-ergebnis": "aktuell" } });
    }
    // Der Grund benennt den Titel in der Sprache der Oberfläche; die Erläuterung ist die des Kerns.
    var schluessel = "upd.g_" + l.grund, titel = t(schluessel), signatur = l.grund === "signatur";
    return B.hinweis({ art: signatur ? "fehler" : "warnung", icon: signatur ? "seal-warning" : "warning", titel: titel === schluessel ? t("upd.fehlerTitel") : titel, text: l.text,
      k: "upd-ergebnis", attr: { "data-ergebnis": "fehler", "data-grund": l.grund || null } });
  }
  /** Zuletzt geprüft und „Jetzt prüfen“ in einer Zeile, darunter das Ergebnis. */
  function standZeile(s) {
    var laeuft = U.laeuft === "pruefen" || s.laeuft === "pruefen";
    return [E.zeile({ titel: t("upd.zuletzt"), text: h("span", { "data-k": "upd-diese" }, t("upd.diese", { f: s.fassung })), k: "upd-fassung",
      steuerung: h("span", { class: "pe-knopfzeile" }, h("span", { class: "pe-wert", "data-k": "upd-zuletzt" }, s.letzte ? P.zeit(s.letzte.zeit) : t("upd.nie")),
        E.knopf({ icon: laeuft ? "circle-notch" : "arrows-clockwise", text: t(laeuft ? "upd.prueft" : "upd.jetztPruefen"), art: "akzent", k: "upd-pruefen", aus: laeuft || !!U.laeuft, onClick: pruefen })) }),
      ergebnis(s)];
  }
  function vonSelbstZeile(s) {
    var an = U.vonSelbst != null ? U.vonSelbst : s.vonSelbst !== false;
    return E.zeile({ titel: t("upd.vonSelbst"), text: t(s.adresse ? "upd.vonSelbstTextEigene" : "upd.vonSelbstText"), k: "upd-von-selbst-zeile",
      steuerung: B.schalter(an, vonSelbstSetzen, t("upd.vonSelbst"), !!U.laeuft, "upd-von-selbst") });
  }

  // ------------------------------------------------------------ Update und Paket
  function neuerungen(n) {
    var text = (n && (n[P.sprache()] || n.de)) || "";
    return h("div", { class: "upd-neuerungen", "data-k": "upd-neuerungen" }, text.split(/\n+/).filter(Boolean).map(function (z) { return h("p", null, z); }));
  }
  function updateAbschnitt(s) {
    var u = s.update;
    if (!u) return null;
    var geladen = s.paket && s.paket.fassung === u.fassung, laedt = U.laeuft === "laden";
    return E.ab(t("upd.neuTitel"), [
      h("div", { class: "pe-zeilen", "data-k": "upd-update" },
        E.angabe(t("upd.fassungTitel"), u.fassung, "upd-neu-fassung"),
        E.angabe(t("upd.datum"), P.zeit(u.datum + "T12:00:00Z", "datum"), "upd-neu-datum"),
        u.groesse ? E.angabe(t("upd.groesse"), P.groesse(u.groesse), "upd-neu-groesse") : null),
      h("h4", { class: "upd-unter" }, t("upd.neuerungen")),
      neuerungen(u.neuerungen),
      !u.datei ? B.hinweis({ icon: "info", text: t("upd.ohnePaket"), k: "upd-ohne-paket" })
        : geladen ? null
        : E.zeile({ titel: t("upd.laden"), text: t("upd.ladenText"), k: "upd-laden-zeile",
          steuerung: E.knopf({ icon: laedt ? "circle-notch" : "download-simple", text: t(laedt ? "upd.laedt" : "upd.laden"), art: "akzent", k: "upd-laden", aus: !!U.laeuft, onClick: paketLaden }) })
    ], "upd-neu");
  }
  /** Ein Wort für die Shell: in einfachen Anführungszeichen, in denen sie nichts auswertet ($, `, \);
   *  ein einfaches Anführungszeichen im Pfad wird zu '\''. In doppelten führte ein Ordnername mit
   *  „$(…)“ einen Befehl aus, sobald der Betreiber die Zeile einfügt. */
  function shellWort(s) { return "'" + String(s).replace(/'/g, "'\\''") + "'"; }
  /** Unter macOS und Linux installiert der Betreiber selbst: Ort und Anleitung je System. */
  function vonHand(s, p) {
    var linux = /^linux-/.test(s.system || ""), befehl = linux ? (s.system === "linux-x86_64-rpm" ? "sudo dnf install " : "sudo apt install ") + shellWort(p.ort) : null;
    return [
      E.zeile({ titel: t("upd.ort"), k: "upd-ort-zeile",
        steuerung: h("span", { class: "wk-ordner-steuerung" }, h("code", { class: "wk-ordner", "data-k": "upd-ort" }, p.ort),
          B.iknopf({ icon: "copy", titel: t("upd.ortKopieren"), onClick: function () { B.kopieren(p.ort); } })) }),
      B.hinweis({ icon: linux ? "terminal-window" : "info", text: t(linux ? "upd.h_linux" : "upd.h_macos"), k: "upd-anleitung" }),
      befehl ? E.zeile({ titel: t("upd.befehl"), k: "upd-befehl-zeile",
        steuerung: h("span", { class: "wk-ordner-steuerung" }, h("code", { class: "wk-ordner", "data-k": "upd-befehl" }, befehl),
          B.iknopf({ icon: "copy", titel: t("upd.befehlKopieren"), onClick: function () { B.kopieren(befehl); } })) }) : null
    ];
  }
  function paketAbschnitt(s) {
    var p = s.paket;
    if (!p) return null;
    return E.ab(t("upd.paketTitel"), [
      E.intro(t("upd.paketText")),
      h("div", { class: "pe-zeilen", "data-k": "upd-paket" }, E.angabe(t("upd.paket"), p.datei + " · " + P.groesse(p.groesse), "upd-paket-datei")),
      s.installieren === "starten"
        ? E.zeile({ titel: t("upd.installieren"), text: t("upd.installierenText"), k: "upd-installieren-zeile",
          steuerung: E.knopf({ icon: "arrow-circle-up", text: t("upd.installieren"), art: "akzent", k: "upd-installieren", aus: !!U.laeuft || !!U.gestartet, onClick: function () { U.frage = true; P.planen(); } }) })
        : vonHand(s, p)
    ], "upd-paket-ab");
  }
  function frageFenster(s) {
    if (!U.frage || !s.paket) return null;
    var laeuft = U.laeuft === "installieren";
    function zu() { if (!laeuft) { U.frage = false; P.planen(); B.fokus("upd-installieren"); } }
    return B.fenster({ k: "upd-installieren-frage", titel: t("upd.installierenFrage", { f: s.paket.fassung }), icon: "arrow-circle-up", breite: "520px",
      beschreibung: t("upd.installierenFrageText"), onSchliessen: zu,
      fuss: [B.knopf({ icon: laeuft ? "circle-notch" : "arrow-circle-up", text: t("upd.installieren"), art: "erfolg", k: "upd-installieren-ja", aus: laeuft, onClick: installieren })] });
  }

  // ------------------------------------------------------------ Quelle
  function quelleAbschnitt(s) {
    var f = U.form || (U.form = formAus(s)), aus = !!U.laeuft;
    function fehler(feld) { return f.feld === feld && f.fehler ? h("span", { class: "wk-fehler", id: "upd-" + feld + "-fehler", role: "alert" }, icon("warning-circle"), f.fehler) : null; }
    function attr(feld) { return f.feld === feld ? { "aria-invalid": "true", "aria-describedby": "upd-" + feld + "-fehler" } : { "aria-describedby": "upd-" + feld + "-hilfe" }; }
    function zuruecksetzen(feld) { if (f.feld === feld) { f.feld = null; f.fehler = null; P.planen(); } }
    function eingabe(feld, typ, extra) {
      return h("input", Object.assign({ class: "input", id: "upd-" + feld, "data-k": "upd-" + feld, type: typ, value: f[feld], autocomplete: "off", spellcheck: "false", disabled: aus || null,
        onInput: function (e) { f[feld] = e.target.value; zuruecksetzen(feld); } }, attr(feld), extra || {}));
    }
    return E.ab(t("upd.quelleTitel"), [
      E.intro(t("upd.quelleText")),
      h("form", { class: "wk-form upd-form", "data-k": "upd-quelle-form", novalidate: true, onSubmit: function (e) { e.preventDefault(); speichern(); } },
        h("div", { class: "pb-feld wk-feld" },
          h("label", { class: "wk-label", "for": "upd-adresse" }, t("upd.adresse")),
          eingabe("adresse", "url", { inputmode: "url", maxlength: "2000", placeholder: "https://updates.example.org/publisher" }),
          fehler("adresse") || h("span", { class: "wk-hilfe", id: "upd-adresse-hilfe" }, t("upd.adresseHilfe"))),
        h("div", { class: "pb-feld wk-feld" },
          h("label", { class: "wk-label", "for": "upd-benutzer" }, t("upd.benutzer")),
          eingabe("benutzer", "text", { maxlength: "256" }),
          fehler("benutzer") || h("span", { class: "wk-hilfe", id: "upd-benutzer-hilfe" }, t("upd.benutzerHilfe"))),
        h("div", { class: "pb-feld wk-feld" },
          h("label", { class: "wk-label", "for": "upd-passwort" }, t("upd.passwort")),
          eingabe("passwort", "password", { maxlength: "1024", placeholder: s.passwort ? t("upd.passwortPh") : null }),
          fehler("passwort") || (s.passwort ? h("span", { class: "wk-hilfe", id: "upd-passwort-hilfe" }, t("upd.passwortGesetzt")) : null)),
        f.fehler && !f.feld ? h("p", { class: "wk-fehler", role: "alert" }, icon("warning-circle"), f.fehler) : null,
        h("div", { class: "pe-knopfzeile" },
          h("button", { class: "btn btn-primary", type: "submit", "data-k": "upd-speichern", disabled: aus || null }, U.laeuft === "speichern" ? icon("circle-notch") : null, t("upd.speichern")),
          s.passwort ? E.knopf({ icon: "trash", text: t("upd.passwortEntfernen"), k: "upd-passwort-entfernen", aus: aus, onClick: passwortEntfernen }) : null))
    ], "upd-quelle");
  }

  // ------------------------------------------------------------ Abschnitt
  function teil() {
    var s = U.stand;
    if (!s) return [E.intro(t("upd.intro")), U.fehler ? B.fehler(U.fehler, standLaden, "upd-fehler") : B.laden()];
    return [
      E.intro(t("upd.intro")),
      U.gestartet ? B.hinweis({ icon: "arrow-circle-up", titel: t("upd.gestartetTitel"), text: t("upd.gestartetText"), k: "upd-gestartet" }) : null,
      standZeile(s),
      updateAbschnitt(s),
      paketAbschnitt(s),
      vonSelbstZeile(s),
      h("p", { class: "pe-klein upd-schutz", "data-k": "upd-schutz" }, icon("shield-check"), h("span", null, t("upd.schutz"))),
      frageFenster(s)
    ];
  }
  // ------------------------------------------------------------ Angebot in der Seitenleiste
  /* Die Fassung, die bereitliegt: ein gefundenes Update mit Paket für dieses System oder ein schon
   * geladenes Paket; sonst null. Der Rahmen (rahmen.js) zeigt dafür einen Eintrag über „Einstellungen“.
   * Den Stand liest die Oberfläche alle paar Minuten beim Kern auf diesem Rechner; ins Netz geht dabei
   * nichts, das entscheidet allein der Kern. */
  P.updates = { angebot: function () {
    var s = U.stand;
    return !s ? null : s.update && s.update.datei ? s.update.fassung : s.paket ? s.paket.fassung : null;
  } };
  var AUFFRISCHEN_MS = 2 * 60 * 1000;
  function auffrischen() {
    var w = P.zustand.werkstatt;
    if (document.hidden || U.laeuft || !w || !w.eingerichtet || !w.zugestimmt) return;
    var nr = ++U.nr;
    // Nur neu zeichnen, wenn sich etwas geändert hat; ein Fehler hier stört niemanden.
    Verbindung.werkstatt("updates_stand", {}).then(function (s) { if (nr === U.nr && JSON.stringify(s) !== JSON.stringify(U.stand)) uebernehmen(s); }, function () {});
  }
  window.addEventListener("focus", auffrischen); setInterval(auffrischen, AUFFRISCHEN_MS);
  // Kurz nach dem Start: ein geladenes Paket sofort, das Ergebnis der ersten Suche des Kerns nach einer Minute.
  setTimeout(auffrischen, 3000); setTimeout(auffrischen, 60000);

  // Bei jedem Betreten: frischer Stand, die Felder aus dem Stand, keine offene Rückfrage.
  P.einstellungen.teil({ ab: "updates", reihe: 10, zeichnen: teil,
    // Eine eigene Quelle (Adresse, Benutzer, Passwort) braucht kaum jemand: unter „Erweitert“.
    erweitert: function () { return U.stand ? quelleAbschnitt(U.stand) : null; },
    betreten: function () { U.form = null; U.frage = false; U.gestartet = null; standLaden(); } });
})();
