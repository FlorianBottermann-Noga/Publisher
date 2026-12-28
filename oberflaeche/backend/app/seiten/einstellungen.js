/* Publisher · Einstellungen: eine Seite mit vier Abschnitten (docs/VEREINFACHUNG.md 4.8, Etappe 6).
 *
 *   Du und Publisher         Sprache, Name und Anrede; Websites und Hintergrund trägt seiten/werkstatt.js bei
 *   Sicherung und Schlüssel  Stand mit „Jetzt sichern“, Wiederherstellungsschlüssel, Schlüssel des Briefkastens
 *                            (mit Website-Funktion, seiten/briefkasten.js), Wiederherstellen, Ordner und
 *                            eingeklappt die Liste der Sicherungen
 *   Updates                  seiten/einstellungen_updates.js
 *   Über Publisher           Hilfe, Nutzungsbedingungen, Datenschutzhinweise, Fassung, Zustand mit
 *                            Diagnosebericht; das Protokoll eingeklappt (seiten/einstellungen_audit.js)
 *
 * Weg /admin/einstellungen; /admin/einstellungen/<abschnitt> (du, sicherung, updates, ueber) zeigt
 * dieselbe Seite und rückt den Abschnitt in den Blick (Suche, Verweise anderer Seiten). Was eine
 * Website betrifft, steht unter Website. Andere Dateien tragen Teile bei:
 *   P.einstellungen.teil({ab, reihe, zeichnen, erweitert, betreten})  ab: einer der vier Abschnitte; reihe: Platz
 *     darin (die Teile dieser Datei haben 10, 20 …); zeichnen() → Knoten; betreten() beim Betreten der
 *     Seite (etwa Daten neu laden)
 *   P.einst.{ab, intro, klein, knopf, wahl, zeile, angabe, geladen, liste, fehlerToast}  gleiche Bausteine
 *   P.einstellungen.zuruecksetzen()  öffnet „Auf eine Sicherung zurücksetzen“ (seiten/werkstatt.js)
 *
 * Befehle (src/werkstatt.rs, src/betrieb.rs, src/betrieb/sicherung.rs):
 *   werkstatt_sprache_setzen {sprache} → Stand der Werkstatt (die Sprache gilt für die ganze Werkstatt)
 *   werkstatt_profil_setzen {name?, anrede?} → Stand der Werkstatt
 *   diagnose → {zeit, fassung, gesamt, pruefungen: [{id, titel, stufe: "ok"|"warnung"|"fehler", ok, text}]}
 *   sicherung_liste → {sicherungen: [{id, art: "manuell"|"geplant"|"vor_schritt", status: "laeuft"|"fertig"|
 *     "fehlgeschlagen", erstellt, ende, groesse, fassung, schema, meldung, schluessel, website, download}],
 *     eingerichtet, schluessel, naechste, ordner: {gewaehlt, erreichbar, eigen, imEigenen}}
 *     schluessel: Fingerabdruck des Empfängers, je Sicherung und der jetzige; meldung einer fertigen:
 *     etwa ein Schlüssel, der im Schlüsselbund fehlte; naechste: die nächste geplante (täglich nach
 *     der letzten geplanten); ordner: der gewählte Ordner dieser Website, ob er erreichbar ist, der
 *     Ordner der Website und wie viele Sicherungen noch dort liegen
 *   sicherung_anlegen → Eintrag (status „laeuft“); ohne Einrichtung 409 `nicht_eingerichtet`, gewählter
 *     Ordner nicht erreichbar 409 `sicherungsordner`
 *   GET /api/sicherungen/<id> (Feld `download`): die verschlüsselte Datei einer fertigen Sicherung
 *   werkstatt_sicherung_speichern {id} → {gespeichert: Pfad | null (abgebrochen)}: Im Programmfenster
 *     speichert der Kern die Sicherung dorthin, wo der Betreiber es im Dialog „Speichern unter“ wählt;
 *     ohne Programmfenster 409 `nicht_verfuegbar` (dann der Link)
 *   werkstatt_waehlen {art: "ordner"} → {pfad | null}; ohne Programmfenster 409 `nicht_verfuegbar`
 *     (werkstatt_stand → dialog sagt vorher, ob es den Dialog gibt)
 *   werkstatt_sicherungsordner_setzen {ordner | null} → Stand der Werkstatt (sicherungsordner,
 *     sicherungsordnerErreichbar) und bisher; Fehler am Feld (details.feld „ordner“)
 *   werkstatt_website_zuruecksetzen {kennung, sicherung, schluessel} → Stand und zurueckgesetzt:
 *     {kennung, sicherung, vorher}; falscher Schlüssel 422 am Feld „schluessel“, es ändert sich nichts
 * Zeitplan und Aufbewahrung sind fest (täglich, die letzten 10; docs/VEREINFACHUNG.md 4.7). Den
 * Wiederherstellungsschlüssel gibt es einmal je Werkstatt: Er entsteht bei der Einrichtung, ein neuer
 * über „Neuen Schlüssel erzeugen …“ (werkstatt_schluessel_erneuern, seiten/werkstatt.js). Zum
 * Zurücksetzen gibt ihn der Betreiber ein; er geht nur an den Kern und bleibt nirgends stehen. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("einst", {
    de: {
      sprache: "Sprache der Oberfläche", spracheText: "Gilt für alle Bereiche von Publisher.", spracheWebsite: "Die Sprache der Website legst du unter Website › Angaben fest.", spracheGesetzt: "Sprache: Deutsch",
      profilName: "Dein Name", profilNameText: "Freiwillig. Damit begrüßt dich Publisher; der Name bleibt auf diesem Rechner.", profilNamePh: "Ohne Namen",
      anrede: "Anrede", gliederung: "Gliederung auf der Website", gliederungText: "Bei welchen Texten die Angaben den Schalter dafür zeigen. Er ist bei jedem Text zuerst aus; die Sprungliste im Editor bleibt immer.", gliederung_hier: "Texte nur hier", gliederung_seite: "Seiten", gliederung_beitrag: "Beiträge", anredeText: "Ob Publisher dich duzt oder siezt, auch auf Französisch und Spanisch. Im Englischen gibt es den Unterschied nicht.",
      anredeDu: "Du", anredeSie: "Sie", profilGesetzt: "Gespeichert.",
      wiederTitel: "Wiederherstellen", wiederText: "Ein früherer Stand dieser Website, eine Sicherungsdatei oder die Notfallsicherung vom Webspace.",
      introSicherung: "Sicherungen enthalten Datenbank und Dateien der Website und werden verschlüsselt. Publisher kennt nur den öffentlichen Schlüssel: Ohne deinen Wiederherstellungsschlüssel kann niemand eine Sicherung lesen, auch Publisher nicht.",
      sicherung: "Sicherung", sicherungen: "Sicherungen", sicherungenN: "Alle Sicherungen ({n})", jetztSichern: "Jetzt sichern", sichertGerade: "Sicherung läuft …",
      letzte: "Zuletzt gesichert", nie: "noch nie", naechste: "Publisher sichert täglich und behält die letzten zehn. Nächste Sicherung: {z}.", naechsteOhne: "Publisher sichert täglich und behält die letzten zehn.",
      thDatum: "Datum", thArt: "Art", thGroesse: "Größe", thFassung: "Fassung", thStatusS: "Status",
      sa_manuell: "von Hand", sa_geplant: "geplant", sa_vor_schritt: "vor einem riskanten Schritt", ss_fertig: "fertig", ss_laeuft: "läuft", ss_fehlgeschlagen: "fehlgeschlagen",
      herunterladen: "Herunterladen", gespeichert: "Sicherung gespeichert: {ort}", meldung: "Hinweis zu dieser Sicherung: {m}",
      schluesselTitel: "Wiederherstellungsschlüssel",
      schluesselText: "Den Schlüssel hast du beim Einrichten von Publisher einmal gesehen und aufbewahrt. Publisher speichert ihn nicht. Er gilt für alle Websites in Publisher; bewahre ihn getrennt von diesem Rechner auf, zum Beispiel ausgedruckt oder im Passwortmanager.",
      schluesselFp: "Schlüssel der Sicherungen: Kennung {f}",
      schluesselFpText: "Die Kennung muss zu deinem Wiederherstellungsschlüssel passen. Ändert sie sich, ohne dass du einen neuen Schlüssel erzeugt hast, ist das ein Warnzeichen. Bewahre ab und zu eine Kopie einer Sicherung auf einem anderen Datenträger auf.",
      andererSchluessel: "Für einen anderen Schlüssel verschlüsselt (Kennung {f})",
      einrichtenTitel: "Diese Website hat noch keinen Schlüssel für Sicherungen",
      einrichtenText: "Bis dahin entstehen keine Sicherungen. Ein neuer Wiederherstellungsschlüssel gilt für alle Websites in Publisher; Publisher zeigt ihn nur einmal.",
      ordnerTitel: "Ordner für Sicherungen",
      ordnerIntro: "Gilt für alle Websites in Publisher; jede bekommt darin einen eigenen Unterordner. Ohne gewählten Ordner liegen die Sicherungen im Ordner der Website.",
      ordnerJetzt: "Sicherungen kommen", ordnerEigen: "in den Ordner der Website", ordnerFeld: "Anderer Ordner",
      ordnerFeldHilfe: "Der vollständige Pfad eines vorhandenen Ordners, etwa auf einer externen Festplatte.",
      ordnerWaehlen: "Ordner wählen …", ordnerSpeichern: "Speichern", erweitert: "Erweitert", ordnerAufheben: "Wieder in den Ordner der Website",
      ordnerDatentraeger: "Am besten ein Ordner auf einem anderen Datenträger als dem dieses Rechners (externe Festplatte, USB-Stick, Netzlaufwerk): Fällt der Datenträger der Website aus, sind Sicherungen darauf mit verloren.",
      ordnerAltTitel: "Bisheriger Ort", ordnerAlt: "Ältere Sicherungen ({n}) bleiben dort und stehen weiter in der Liste.",
      ordnerFehltTitel: "Der Ordner für Sicherungen ist nicht erreichbar",
      ordnerFehltText: "Schließe den Datenträger an oder wähle einen anderen Ordner. Bis dahin entstehen keine geplanten Sicherungen; vor einem riskanten Schritt sichert Publisher in den Ordner der Website.",
      ordnerGesetzt: "Neue Sicherungen kommen in den gewählten Ordner", ordnerAufgehoben: "Neue Sicherungen kommen wieder in den Ordner der Website",
      zuruecksetzen: "Auf diesen Stand zurücksetzen …", mehrZu: "Weitere Aktionen für die Sicherung vom {z}",
      zrTitel: "Auf diesen Stand zurücksetzen?",
      zrText: "„{n}“ bekommt wieder den Stand vom {z}: Texte, Seiten, Dateien, Einstellungen und Schlüssel. Was du seitdem geändert hast, sichert Publisher vorher („vor einem riskanten Schritt“); damit kommst du zurück. Was auf dem Webspace liegt, vergleicht Publisher beim nächsten Veröffentlichen neu.",
      zrSchluessel: "Wiederherstellungsschlüssel", zrSchluesselHilfe: "Er beginnt mit AGE-SECRET-KEY-1. Publisher braucht ihn nur für diesen Schritt und behält ihn nicht.",
      zrKnopf: "Zurücksetzen", zrLaeuft: "Wird zurückgesetzt …", zrFertigTitel: "Auf den Stand vom {z} zurückgesetzt",
      zrFertigText: "Der Stand davor liegt als Sicherung „vor einem riskanten Schritt“ in der Liste. Beim nächsten Veröffentlichen vergleicht Publisher alle Dateien auf dem Webspace neu.",
      fassung: "Fassung", zustand: "Zustand", zustandOk: "Alle {n} Prüfungen sind in Ordnung.",
      diagnoseText: "Prüft Datenbank, Ordner der Website, Schlüsselbund, Sicherungen und Protokoll. Der Diagnosebericht enthält keine Inhalte und keine Passwörter.",
      erneut: "Erneut prüfen", berichtKopieren: "Diagnosebericht kopieren", d_warnung: "Hinweis", d_fehler: "Problem"
    },
    en: {
      sprache: "Interface language", spracheText: "Applies to all areas of Publisher.", spracheWebsite: "The language of the website is set under Website › Details.", spracheGesetzt: "Language: English",
      profilName: "Your name", profilNameText: "Optional. Publisher greets you with it; the name stays on this computer.", profilNamePh: "No name",
      anrede: "Form of address", gliederung: "Outline on the website", gliederungText: "For which texts the details show its switch. It starts off for every text; the jump list in the editor always stays.", gliederung_hier: "Texts only here", gliederung_seite: "Pages", gliederung_beitrag: "Posts", anredeText: "Informal or formal address in German, French and Spanish. English makes no difference.",
      anredeDu: "Informal", anredeSie: "Formal", profilGesetzt: "Saved.",
      wiederTitel: "Restore", wiederText: "An earlier state of this website, a backup file or the emergency backup from the web space.",
      introSicherung: "Backups contain the website’s database and files and are encrypted. Publisher only knows the public key: without your recovery key nobody can read a backup, not even Publisher.",
      sicherung: "Backup", sicherungen: "Backups", sicherungenN: "All backups ({n})", jetztSichern: "Back up now", sichertGerade: "Backup running …",
      letzte: "Last backup", nie: "never", naechste: "Publisher backs up daily and keeps the last ten. Next backup: {z}.", naechsteOhne: "Publisher backs up daily and keeps the last ten.",
      thDatum: "Date", thArt: "Type", thGroesse: "Size", thFassung: "Version", thStatusS: "Status",
      sa_manuell: "manual", sa_geplant: "scheduled", sa_vor_schritt: "before a risky step", ss_fertig: "done", ss_laeuft: "running", ss_fehlgeschlagen: "failed",
      herunterladen: "Download", gespeichert: "Backup saved: {ort}", meldung: "Note on this backup: {m}",
      schluesselTitel: "Recovery key",
      schluesselText: "You saw the key once when setting up Publisher and kept it. Publisher does not store it. It applies to all websites in Publisher; keep it away from this computer, for example printed or in a password manager.",
      schluesselFp: "Backup key: key ID {f}",
      schluesselFpText: "It must match your recovery key. If it changes without you creating a new key, that is a warning sign. From time to time, keep a copy of a backup on another drive.",
      andererSchluessel: "Encrypted for a different key (key ID {f})", einrichtenTitel: "This website has no key for backups yet",
      einrichtenText: "Until then, no backups are made. A new recovery key applies to all websites in Publisher; Publisher shows it only once.",
      ordnerTitel: "Backup folder",
      ordnerIntro: "Applies to all websites in Publisher; each gets its own subfolder there. Without a chosen folder, backups are kept in the website’s folder.",
      ordnerJetzt: "Backups go to", ordnerEigen: "the website’s folder", ordnerFeld: "Other folder",
      ordnerFeldHilfe: "The full path of an existing folder, for example on an external drive.",
      ordnerWaehlen: "Choose folder …", ordnerSpeichern: "Save", erweitert: "Advanced", ordnerAufheben: "Back to the website’s folder",
      ordnerDatentraeger: "Ideally a folder on a different drive from this computer’s (external disk, USB stick, network drive): if the website’s drive fails, backups stored on it are lost too.",
      ordnerAltTitel: "Previous location", ordnerAlt: "Older backups ({n}) stay there and remain in the list.",
      ordnerFehltTitel: "The backup folder cannot be reached",
      ordnerFehltText: "Connect the drive or choose a different folder. Until then no scheduled backups are made; before a risky step Publisher backs up into the website’s folder.",
      ordnerGesetzt: "New backups go to the chosen folder", ordnerAufgehoben: "New backups go to the website’s folder again",
      zuruecksetzen: "Restore this state …", mehrZu: "More actions for the backup of {z}",
      zrTitel: "Restore this state?",
      zrText: "“{n}” returns to its state of {z}: texts, pages, files, settings and keys. Publisher first backs up what you have changed since (“before a risky step”), so you can go back. What is on the web space is compared anew the next time you publish.",
      zrSchluessel: "Recovery key", zrSchluesselHilfe: "It starts with AGE-SECRET-KEY-1. Publisher needs it only for this step and does not keep it.",
      zrKnopf: "Restore", zrLaeuft: "Restoring …", zrFertigTitel: "Restored to the state of {z}",
      zrFertigText: "The previous state is in the list as a backup “before a risky step”. The next time you publish, Publisher compares all files on the web space anew.",
      fassung: "Version", zustand: "Health", zustandOk: "All {n} checks are fine.",
      diagnoseText: "Checks database, website folder, keychain, backups and log. The diagnostic report contains no content and no passwords.",
      erneut: "Check again", berichtKopieren: "Copy diagnostic report", d_warnung: "note", d_fehler: "problem"
    },
    fr: {
      sprache: "Langue de l’interface", spracheText: "S’applique à tout Publisher.", spracheWebsite: "Tu règles la langue du site sous Site web › Informations.", spracheGesetzt: "Langue : français",
      profilName: "Ton nom", profilNameText: "Facultatif. Publisher t’accueille avec ce nom ; il reste sur cet ordinateur.", profilNamePh: "Sans nom",
      anrede: "Forme d’adresse", gliederung: "Sommaire sur le site", gliederungText: "Pour quels textes les informations affichent son interrupteur. Il est d’abord désactivé pour chaque texte ; la liste de navigation de l’éditeur reste toujours.", gliederung_hier: "Textes seulement ici", gliederung_seite: "Pages", gliederung_beitrag: "Articles", anredeText: "Publisher te tutoie ou te vouvoie, aussi en allemand et en espagnol. En anglais, il n’y a pas de différence.",
      anredeDu: "Tutoiement", anredeSie: "Vouvoiement", profilGesetzt: "Enregistré.",
      wiederTitel: "Restaurer", wiederText: "Un état antérieur de ce site, un fichier de sauvegarde ou la sauvegarde de secours depuis l’hébergement.",
      introSicherung: "Les sauvegardes contiennent la base de données et les fichiers du site et sont chiffrées. Publisher ne connaît que la clé publique : sans ta clé de récupération, personne ne peut lire une sauvegarde, pas même Publisher.",
      sicherung: "Sauvegarde", sicherungen: "Sauvegardes", sicherungenN: "Toutes les sauvegardes ({n})", jetztSichern: "Sauvegarder maintenant", sichertGerade: "Sauvegarde en cours …",
      letzte: "Dernière sauvegarde", nie: "jamais", naechste: "Publisher sauvegarde chaque jour et garde les dix dernières. Prochaine sauvegarde : {z}.", naechsteOhne: "Publisher sauvegarde chaque jour et garde les dix dernières.",
      thDatum: "Date", thArt: "Type", thGroesse: "Taille", thFassung: "Version", thStatusS: "Statut",
      sa_manuell: "manuelle", sa_geplant: "planifiée", sa_vor_schritt: "avant une étape risquée", ss_fertig: "terminée", ss_laeuft: "en cours", ss_fehlgeschlagen: "échec",
      herunterladen: "Télécharger", gespeichert: "Sauvegarde enregistrée : {ort}", meldung: "Remarque sur cette sauvegarde : {m}",
      schluesselTitel: "Clé de récupération",
      schluesselText: "Tu as vu la clé une fois lors de la configuration de Publisher et tu l’as conservée. Publisher ne l’enregistre pas. Elle vaut pour tous les sites dans Publisher ; garde-la à l’écart de cet ordinateur, par exemple imprimée ou dans un gestionnaire de mots de passe.",
      schluesselFp: "Clé des sauvegardes : identifiant {f}",
      schluesselFpText: "L’identifiant doit correspondre à ta clé de récupération. S’il change sans que tu aies créé une nouvelle clé, c’est un signal d’alerte. Conserve de temps en temps une copie d’une sauvegarde sur un autre support.",
      andererSchluessel: "Chiffrée pour une autre clé (identifiant {f})", einrichtenTitel: "Ce site n’a pas encore de clé pour les sauvegardes",
      einrichtenText: "D’ici là, aucune sauvegarde n’est créée. Une nouvelle clé de récupération vaut pour tous les sites dans Publisher ; Publisher ne l’affiche qu’une fois.",
      ordnerTitel: "Dossier des sauvegardes",
      ordnerIntro: "Vaut pour tous les sites dans Publisher ; chacun y reçoit son propre sous-dossier. Sans dossier choisi, les sauvegardes restent dans le dossier du site.",
      ordnerJetzt: "Les sauvegardes vont dans", ordnerEigen: "le dossier du site", ordnerFeld: "Autre dossier",
      ordnerFeldHilfe: "Le chemin complet d’un dossier existant, par exemple sur un disque externe.",
      ordnerWaehlen: "Choisir un dossier …", ordnerSpeichern: "Enregistrer", erweitert: "Avancé", ordnerAufheben: "Revenir au dossier du site",
      ordnerDatentraeger: "Idéalement un dossier sur un autre support que celui de cet ordinateur (disque externe, clé USB, lecteur réseau) : si le support du site tombe en panne, les sauvegardes qu’il contient sont perdues avec lui.",
      ordnerAltTitel: "Emplacement précédent", ordnerAlt: "Les sauvegardes plus anciennes ({n}) y restent et figurent toujours dans la liste.",
      ordnerFehltTitel: "Le dossier des sauvegardes est inaccessible",
      ordnerFehltText: "Branche le support ou choisis un autre dossier. D’ici là, aucune sauvegarde planifiée n’est créée ; avant une étape risquée, Publisher sauvegarde dans le dossier du site.",
      ordnerGesetzt: "Les nouvelles sauvegardes vont dans le dossier choisi", ordnerAufgehoben: "Les nouvelles sauvegardes vont de nouveau dans le dossier du site",
      zuruecksetzen: "Revenir à cet état …", mehrZu: "Autres actions pour la sauvegarde du {z}",
      zrTitel: "Revenir à cet état ?",
      zrText: "« {n} » retrouve son état du {z} : textes, pages, fichiers, paramètres et clés. Publisher sauvegarde d’abord ce que tu as modifié depuis (« avant une étape risquée ») ; tu peux ainsi revenir en arrière. Ce qui se trouve sur l’hébergement est comparé à nouveau lors de la prochaine publication.",
      zrSchluessel: "Clé de récupération", zrSchluesselHilfe: "Elle commence par AGE-SECRET-KEY-1. Publisher n’en a besoin que pour cette étape et ne la conserve pas.",
      zrKnopf: "Revenir à cet état", zrLaeuft: "Retour en cours …", zrFertigTitel: "Revenu à l’état du {z}",
      zrFertigText: "L’état précédent figure dans la liste comme sauvegarde « avant une étape risquée ». Lors de la prochaine publication, Publisher compare à nouveau tous les fichiers de l’hébergement.",
      fassung: "Version", zustand: "État", zustandOk: "Les {n} vérifications sont en ordre.",
      diagnoseText: "Vérifie la base de données, le dossier du site, le trousseau, les sauvegardes et le journal. Le rapport de diagnostic ne contient ni contenus ni mots de passe.",
      erneut: "Vérifier à nouveau", berichtKopieren: "Copier le rapport de diagnostic", d_warnung: "remarque", d_fehler: "problème"
    },
    es: {
      sprache: "Idioma de la interfaz", spracheText: "Se aplica a todo Publisher.", spracheWebsite: "El idioma del sitio lo defines en Sitio web › Datos.", spracheGesetzt: "Idioma: español",
      profilName: "Tu nombre", profilNameText: "Opcional. Publisher te saluda con él; el nombre se queda en este ordenador.", profilNamePh: "Sin nombre",
      anrede: "Trato", gliederung: "Índice en el sitio web", gliederungText: "En qué textos los datos muestran su interruptor. Empieza desactivado en cada texto; la lista de saltos del editor siempre se mantiene.", gliederung_hier: "Textos solo aquí", gliederung_seite: "Páginas", gliederung_beitrag: "Entradas", anredeText: "Si Publisher te tutea o te trata de usted, también en alemán y francés. En inglés no hay diferencia.",
      anredeDu: "Tú", anredeSie: "Usted", profilGesetzt: "Guardado.",
      wiederTitel: "Restaurar", wiederText: "Un estado anterior de este sitio, un archivo de copia o la copia de emergencia del alojamiento web.",
      introSicherung: "Las copias contienen la base de datos y los archivos del sitio y están cifradas. Publisher solo conoce la clave pública: sin tu clave de recuperación nadie puede leer una copia, ni siquiera Publisher.",
      sicherung: "Copia de seguridad", sicherungen: "Copias de seguridad", sicherungenN: "Todas las copias ({n})", jetztSichern: "Copiar ahora", sichertGerade: "Copia en curso …",
      letzte: "Última copia", nie: "nunca", naechste: "Publisher hace una copia al día y conserva las diez últimas. Próxima copia: {z}.", naechsteOhne: "Publisher hace una copia al día y conserva las diez últimas.",
      thDatum: "Fecha", thArt: "Tipo", thGroesse: "Tamaño", thFassung: "Versión", thStatusS: "Estado",
      sa_manuell: "manual", sa_geplant: "programada", sa_vor_schritt: "antes de un paso arriesgado", ss_fertig: "lista", ss_laeuft: "en curso", ss_fehlgeschlagen: "fallida",
      herunterladen: "Descargar", gespeichert: "Copia guardada: {ort}", meldung: "Aviso sobre esta copia: {m}",
      schluesselTitel: "Clave de recuperación",
      schluesselText: "Viste la clave una vez al configurar Publisher y la guardaste. Publisher no la almacena. Vale para todos los sitios en Publisher; guárdala lejos de este ordenador, por ejemplo impresa o en un gestor de contraseñas.",
      schluesselFp: "Clave de las copias: identificador {f}",
      schluesselFpText: "El identificador debe coincidir con tu clave de recuperación. Si cambia sin que hayas creado una clave nueva, es una señal de alarma. Guarda de vez en cuando una copia de seguridad también en otro soporte.",
      andererSchluessel: "Cifrada para otra clave (identificador {f})", einrichtenTitel: "Este sitio aún no tiene clave para las copias de seguridad",
      einrichtenText: "Hasta entonces no se hace ninguna copia. Una clave de recuperación nueva vale para todos los sitios en Publisher; Publisher solo la muestra una vez.",
      ordnerTitel: "Carpeta de las copias",
      ordnerIntro: "Vale para todos los sitios en Publisher; cada uno tiene allí su propia subcarpeta. Sin carpeta elegida, las copias se guardan en la carpeta del sitio.",
      ordnerJetzt: "Las copias van a", ordnerEigen: "la carpeta del sitio", ordnerFeld: "Otra carpeta",
      ordnerFeldHilfe: "La ruta completa de una carpeta existente, por ejemplo en un disco externo.",
      ordnerWaehlen: "Elegir carpeta …", ordnerSpeichern: "Guardar", erweitert: "Avanzado", ordnerAufheben: "Volver a la carpeta del sitio",
      ordnerDatentraeger: "Mejor una carpeta en un soporte distinto del de este ordenador (disco externo, memoria USB, unidad de red): si falla el soporte del sitio, las copias guardadas en él se pierden con él.",
      ordnerAltTitel: "Ubicación anterior", ordnerAlt: "Las copias anteriores ({n}) se quedan allí y siguen en la lista.",
      ordnerFehltTitel: "No se puede acceder a la carpeta de las copias",
      ordnerFehltText: "Conecta el soporte o elige otra carpeta. Hasta entonces no se hacen copias programadas; antes de un paso arriesgado, Publisher guarda la copia en la carpeta del sitio.",
      ordnerGesetzt: "Las copias nuevas van a la carpeta elegida", ordnerAufgehoben: "Las copias nuevas vuelven a la carpeta del sitio",
      zuruecksetzen: "Volver a este estado …", mehrZu: "Más acciones para la copia del {z}",
      zrTitel: "¿Volver a este estado?",
      zrText: "«{n}» recupera su estado del {z}: textos, páginas, archivos, ajustes y claves. Antes, Publisher guarda lo que has cambiado desde entonces («antes de un paso arriesgado»); así puedes volver atrás. Lo que hay en el alojamiento se compara de nuevo en la próxima publicación.",
      zrSchluessel: "Clave de recuperación", zrSchluesselHilfe: "Empieza por AGE-SECRET-KEY-1. Publisher solo la necesita para este paso y no la guarda.",
      zrKnopf: "Volver a este estado", zrLaeuft: "Restaurando …", zrFertigTitel: "Vuelto al estado del {z}",
      zrFertigText: "El estado anterior está en la lista como copia «antes de un paso arriesgado». En la próxima publicación, Publisher compara de nuevo todos los archivos del alojamiento.",
      fassung: "Versión", zustand: "Estado", zustandOk: "Las {n} comprobaciones están en orden.",
      diagnoseText: "Comprueba base de datos, carpeta del sitio, llavero, copias y registro. El informe de diagnóstico no contiene contenidos ni contraseñas.",
      erneut: "Comprobar de nuevo", berichtKopieren: "Copiar informe de diagnóstico", d_warnung: "aviso", d_fehler: "problema"
    }
  });

  // Titel der Prüfungen nach ihrer Kennung (der Kern schickt sie deutsch); eine unbekannte Kennung
  // zeigt den Titel des Kerns. Die Erläuterungen bleiben die des Kerns.
  P.texte("diag", {
    de: {
      datenbank: "Datenbank", schema: "Datenbankschema", ordner: "Ordner der Website", schluesselbund: "Schlüsselbund", sicherungsordner: "Ordner für Sicherungen", sicherung: "Sicherung", protokoll: "Protokoll", hintergrund: "Aufgaben im Hintergrund"
    },
    en: {
      datenbank: "Database", schema: "Database schema", ordner: "Website folder", schluesselbund: "Keychain", sicherungsordner: "Backup folder", sicherung: "Backup", protokoll: "Log", hintergrund: "Background tasks"
    },
    fr: {
      datenbank: "Base de données", schema: "Schéma de base de données", ordner: "Dossier du site", schluesselbund: "Trousseau", sicherungsordner: "Dossier des sauvegardes", sicherung: "Sauvegarde", protokoll: "Journal", hintergrund: "Tâches en arrière-plan"
    },
    es: {
      datenbank: "Base de datos", schema: "Esquema de base de datos", ordner: "Carpeta del sitio", schluesselbund: "Llavero", sicherungsordner: "Carpeta de las copias", sicherung: "Copia de seguridad", protokoll: "Registro", hintergrund: "Tareas en segundo plano"
    }
  });

  // ------------------------------------------------------------ Abschnitte und Teile
  /** Die vier Abschnitte in ihrer Reihenfolge; ihre Namen stehen im Navigationsregister (nav.e_<id>). */
  var ABSCHNITTE = ["du", "sicherung", "updates", "ueber"];
  var TEILE = [];
  /* „Erweitert“ je Abschnitt (ab 1.0.0): was nur braucht, wer Publisher betreibt (Ordner von Publisher,
   * Quelle der Updates, Hintergrund, Gliederung). Eingeklappt, bis jemand es öffnet; beim Betreten der
   * Seite wieder zu. */
  var erweitertOffen = {};
  P.einstellungen = {
    teil: function (o) {
      if (!o || ABSCHNITTE.indexOf(o.ab) < 0 || typeof o.zeichnen !== "function") return;
      TEILE.push(o);
      TEILE.sort(function (a, b) { return (a.reihe || 0) - (b.reihe || 0); });
      P.planen();
    },
    /** Klappt „Erweitert“ eines Abschnitts auf und setzt den Fokus auf `fokus` (data-k) darin. */
    erweitertOeffnen: function (ab, fokus) { erweitertOffen[ab] = true; P.planen(); if (fokus) B.fokus(fokus); },
    zuruecksetzen: function () { zuruecksetzenFragen(null); }
  };
  /** Wege der Seiten bis Etappe 5 (Lesezeichen) führen zu ihrem Abschnitt, unbekannte zum Anfang. */
  var ALT = { sprache: "du", websites: "du", system: "ueber", audit: "ueber" };
  function umleiten(w) {
    var a = w.teile[0];
    if (w.teile.length === 1 && ALT[a]) return ["einstellungen", ALT[a]];
    return w.teile.length && (w.teile.length > 1 || ABSCHNITTE.indexOf(a) < 0) ? ["einstellungen"] : null;
  }

  /* Der Abschnitt im Weg (/admin/einstellungen/sicherung) rückt nach dem Zeichnen in den Blick. */
  var sprung = null;
  /** Fehlt das Element noch oder lädt darüber noch etwas, versucht es die Seite beim nächsten Zeichnen. */
  function sprungAusfuehren() {
    if (!sprung) return;
    var el = document.getElementById("pe-" + sprung);
    if (!el) return;
    var seite = el.closest(".pe-seite") || document;
    if (Array.prototype.some.call(seite.querySelectorAll(".pb-laden"), function (l) { return !!(el.compareDocumentPosition(l) & Node.DOCUMENT_POSITION_PRECEDING); })) return;
    sprung = null;
    var titel = document.getElementById(el.id + "-titel");
    if (el.scrollIntoView) el.scrollIntoView({ block: "start" });
    if (titel && titel.focus) titel.focus({ preventScroll: true });
  }

  // ------------------------------------------------------------ Kleine Bausteine
  /** Ein Abschnitt: Überschrift (h2, auf der Seite; h3 als Gruppe darin) und darunter Einstellungszeilen.
   *  Die `id` dient Sprüngen. */
  function ab(titel, inhalt, id, attr, ebene) {
    return h("section", Object.assign({ class: "pe-ab", id: id || null, "aria-labelledby": id && titel ? id + "-titel" : null }, attr || {}),
      titel ? h(ebene === 2 ? "h2" : "h3", { class: "pe-ab-titel", id: id ? id + "-titel" : null, tabindex: id ? "-1" : null, "data-k": id ? id + "-titel" : null }, titel) : null, inhalt);
  }
  function intro(text) { return h("p", { class: "pe-intro" }, text); }
  function klein(text) { return h("span", { class: "pe-klein" }, text); }
  /** Knopf einer Einstellung: umrandet (zweite Aktion), `art: "akzent"` mit Petrolrand;
   *  `ruhig: true` ohne Rand. */
  function knopf(o) {
    return h("button", { class: "btn " + (o.ruhig ? "btn-ghost" : "btn-ghost pb-umrandet") + " pe-btn", type: o.typ || "button", "data-art": o.art || null, "data-k": o.k || null, onClick: o.onClick || null, disabled: o.aus || null, title: o.titel || null, "aria-expanded": o.offen == null ? null : String(!!o.offen) }, o.icon ? icon(o.icon) : null, o.text);
  }
  /** Optionsgruppe: l = [[wert, text, sprache?]]; `aus` sperrt alle Optionen. Der fünfte Parameter
   *  ist ohne Wirkung (frühere Form). */
  function wahl(name, l, wert, waehlen, _form, aus) {
    return h("div", { class: "pe-radio", role: "radiogroup", "aria-label": name },
      l.map(function (x) { return h("button", { type: "button", role: "radio", "aria-checked": String(x[0] === wert), lang: x[2] || null, disabled: aus || null, onClick: function () { if (x[0] !== wert) waehlen(x[0]); } }, x[1]); }));
  }
  /** Einstellungszeile (B.einstellung): Beschriftung und Erklärung links, Steuerung rechts. */
  function zeile(o) { return B.einstellung(o); }
  /** Eine Angabe zum Lesen: Beschriftung links, Wert rechts. */
  function angabe(titel, wert, k) { return B.einstellung({ titel: titel, steuerung: h("span", { class: "pe-wert", "data-k": k || null }, wert == null || wert === "" ? "–" : wert) }); }
  function geladen(k) { var d = (P.zustand.daten || {})[k]; return d && d.status === "ok" ? d.wert : null; }
  function liste(w, feld) { return Array.isArray(w) ? w : (w && w[feld]) || []; }
  var fehlerToast = B.fehlerToast;
  /** Ein eingeklappter Teil: Kopf mit Pfeil, der Inhalt nur, solange er offen ist. */
  function klappe(o) {
    return [h("button", { class: "pe-klappe", type: "button", "aria-expanded": String(!!o.offen), "aria-controls": o.id, "data-k": o.k, onClick: o.umschalten },
      icon(o.offen ? "caret-down" : "caret-right"), o.titel),
      o.offen ? h("div", { class: "pe-klappe-inhalt", id: o.id }, o.inhalt()) : null];
  }

  P.einst = { ab: ab, intro: intro, klein: klein, knopf: knopf, wahl: wahl, zeile: zeile, angabe: angabe, geladen: geladen, liste: liste, fehlerToast: fehlerToast, klappe: klappe };

  // ------------------------------------------------------------ Du und Publisher
  var SPRACHEN = [["de", "Deutsch"], ["en", "English"], ["fr", "Français"], ["es", "Español"]];
  /** Die Wahl gilt sofort und für die ganze Werkstatt (werkstatt.json, docs/UMBAU.md 12.1). Der Rahmen
   *  liest sie beim Start vom Kern; publisher.sprache auf diesem Rechner ist nur der Rückfall, wenn der
   *  Kern nicht antwortet. */
  function spracheSetzen(code) {
    var vorher = P.sprache();
    P.setze({ sprache: code });
    P.merken("publisher.sprache", code);
    Verbindung.werkstatt("werkstatt_sprache_setzen", { sprache: code }).then(function (w) {
      P.werkstattUebernehmen(w);
      B.toast(t("einst.spracheGesetzt"));
    }, function (f) { P.setze({ sprache: vorher }); P.merken("publisher.sprache", vorher); fehlerToast(f); });
  }
  /* Anrede und Name (werkstatt.json, werkstatt_profil_setzen): ob Publisher duzt oder siezt (de, fr,
   * es; die Höflichkeitsform liefert app/anrede_sie.js) und wie es die Person nennt. Die Anrede gilt
   * sofort; der Name speichert sich von selbst, sobald das Feld verlassen wird oder mit der Eingabetaste
   * (ab 1.0.0 ohne Knopf „Speichern“; die Meldung „Gespeichert.“ bestätigt wie bei jeder Einstellung).
   * `name` ist das Feld, solange es geändert ist. */
  var profil = { name: null, laeuft: false };
  function profilSetzen(a) {
    if (profil.laeuft) return;
    profil.laeuft = true; P.planen();
    Verbindung.werkstatt("werkstatt_profil_setzen", a).then(function (w) {
      profil.laeuft = false;
      if (a.name != null) profil.name = null;
      P.werkstattUebernehmen(w);
      B.toast(t("einst.profilGesetzt"));
    }, function (f) { profil.laeuft = false; P.planen(); fehlerToast(f); });
  }
  function duTeil() {
    var w = P.zustand.werkstatt || {}, name = profil.name != null ? profil.name : w.name || "";
    // Zur Zeit des Tastendrucks entschieden, nicht beim letzten Zeichnen (das kann der Eingabe nachhinken).
    function speichern() { var jetzt = P.zustand.werkstatt || {}; if (profil.name != null && profil.name.trim() !== (jetzt.name || "")) profilSetzen({ name: profil.name.trim() }); }
    return [
      zeile({ titel: t("einst.sprache"), text: t("einst.spracheText") + (P.websiteAn() ? " " + t("einst.spracheWebsite") : ""), id: "pe-sprache-zeile",
        steuerung: wahl(t("einst.sprache"), SPRACHEN.map(function (s) { return [s[0], s[1], s[0]]; }), P.sprache(), spracheSetzen) }),
      zeile({ titel: t("einst.profilName"), text: t("einst.profilNameText"), id: "pe-name-zeile",
        steuerung: h("span", { class: "pe-name-steuerung" },
          h("input", { class: "input", type: "text", "data-k": "pe-name", value: name, maxlength: "80", autocomplete: "off", spellcheck: "false", placeholder: t("einst.profilNamePh"),
            "aria-label": t("einst.profilName"), disabled: profil.laeuft || null,
            onInput: function (e) { profil.name = e.target.value; },
            onKeydown: function (e) { if (e.key === "Enter") { e.preventDefault(); speichern(); } },
            // Verlassen speichert. Ein Neuaufbau der Seite ersetzt das Feld nur; dann bleibt der Fokus darin.
            onBlur: function () {
              setTimeout(function () { var a = document.activeElement; if (!(a && a.getAttribute && a.getAttribute("data-k") === "pe-name")) speichern(); }, 0);
            } })) }),
      // Das Englische kennt den Unterschied nicht; die Zeile erscheint dort nicht.
      P.sprache() !== "en" ? zeile({ titel: t("einst.anrede"), text: t("einst.anredeText"), id: "pe-anrede-zeile",
        steuerung: h("span", { "data-k": "pe-anrede" }, wahl(t("einst.anrede"), [["du", t("einst.anredeDu")], ["sie", t("einst.anredeSie")]], P.zustand.anrede === "sie" ? "sie" : "du",
          function (a) { P.setze({ anrede: a }); profilSetzen({ anrede: a }); }, null, profil.laeuft)) }) : null
    ];
  }
  /** Ab 1.0.0: Bei welchen Arten von Texten die Angaben im Editor den Schalter „Auf der Website zeigen“
   *  der Gliederung zeigen (P.editor.gliederungAngebot, in diesem Browser). Gilt sofort. */
  function gliederungZeile() {
    var an = P.editor.gliederungAngebot();
    return zeile({ titel: t("einst.gliederung"), text: t("einst.gliederungText"), id: "pe-gliederung-zeile",
      steuerung: h("div", { class: "pe-gliederung", role: "group", "aria-label": t("einst.gliederung"), "data-k": "pe-gliederung" }, ["hier", "seite", "beitrag"].map(function (ort) {
        var ja = an.indexOf(ort) >= 0;
        return h("span", { "data-k": "pe-gliederung-" + ort }, B.check({ titel: t("einst.gliederung_" + ort), an: ja, onClick: function () {
          P.editor.gliederungAnbieten(ja ? an.filter(function (x) { return x !== ort; }) : an.concat([ort])); P.planen();
        } }));
      })) });
  }

  // ------------------------------------------------------------ Sicherung und Schlüssel
  /* ordner: das Feld „Anderer Ordner“ {pfad, fehler, laeuft}; zr: das Fenster „Auf diesen Stand
   * zurücksetzen“ {eintrag, fehler, feld, laeuft}; fertig: nach dem Zurücksetzen {erstellt} (über das
   * Neuladen in sessionStorage, ohne Geheimnis); liste: „Alle Sicherungen“ ist aufgeklappt. Der
   * Wiederherstellungsschlüssel steht nur in zrSchluessel, nie in P.zustand, und ist nach dem
   * Zurücksetzen, nach einem falschen Schlüssel und mit dem Schließen des Fensters wieder leer. */
  var si = { laeuft: false, timer: 0, ordner: null, zr: null, fertig: null, speichert: null, liste: false };
  var zrSchluessel = "", ZURUECKGESETZT = "publisher.zurueckgesetzt";
  function sicherungenLaden() { B.daten("einst-sicherungen", "sicherung_liste", {}, true); }
  /** Beim Betreten: Felder leer, kein Fenster offen; nach einem Zurücksetzen (neu geladen) der Hinweis. */
  function sicherungBetreten() {
    si.ordner = null; si.zr = null; zrSchluessel = ""; si.fertig = null; si.liste = false;
    try {
      var roh = sessionStorage.getItem(ZURUECKGESETZT);
      if (roh) { sessionStorage.removeItem(ZURUECKGESETZT); si.fertig = JSON.parse(roh); si.liste = true; }
    } catch (e) { si.fertig = null; }
    sicherungenLaden();
    if (P.websiteAn()) P.briefkasten.auffrischen();
  }
  function werkstattStand() { return P.zustand.werkstatt || {}; }
  function offeneWebsite() { var w = werkstattStand(); return (w.websites || []).filter(function (x) { return x.offen; })[0] || null; }
  function sicherungenNachladen() { clearTimeout(si.timer); si.timer = setTimeout(sicherungenLaden, 1500); }
  function sichern() {
    si.laeuft = true; P.planen();
    Verbindung.befehl("sicherung_anlegen", {}).then(function (r) {
      si.laeuft = false;
      var w = geladen("einst-sicherungen"), l = liste(w, "sicherungen");
      if (w && r && r.id && !l.some(function (x) { return x.id === r.id; })) w.sicherungen = [r].concat(l);
      P.planen(); sicherungenNachladen();
    }, function (f) { si.laeuft = false; P.planen(); fehlerToast(f); });
  }
  /** Ein neuer Wiederherstellungsschlüssel gilt für die ganze Werkstatt; Rückfrage, Anzeige (genau
   *  einmal) und Bestätigung übernimmt seiten/werkstatt.js. Danach lädt die Liste neu (Fingerabdruck). */
  function schluesselErneuern() { P.werkstatt.schluesselErneuern(sicherungenLaden); }
  /** Herunterladen: Im Programmfenster (werkstatt_stand → dialog) speichert der Kern die Datei, wohin
   *  der Betreiber es im Dialog „Speichern unter“ wählt. Eine Sicherung kann viele GiB groß sein, und
   *  die Web-Engine hielte einen Download ganz im Speicher. Ohne Programmfenster (Prüfserver) ein
   *  gewöhnlicher Link. Die Datei ist ohne den Wiederherstellungsschlüssel nicht lesbar. */
  function ladenLink(x) {
    var titel = t("einst.herunterladen") + " " + P.zeit(x.erstellt), ws = P.zustand.werkstatt;
    if (ws && ws.dialog) {
      var laeuft = si.speichert === x.id;
      return h("button", { class: "btn btn-ghost pb-zeilenaktion pb-umrandet", type: "button", "data-k": "pe-sicherung-laden", title: titel, "aria-busy": laeuft ? "true" : null, disabled: !!si.speichert || null, onClick: function () { sicherungSpeichern(x); } },
        icon(laeuft ? "circle-notch" : "download-simple"), h("span", null, t("einst.herunterladen")));
    }
    return h("a", { class: "btn btn-ghost pb-zeilenaktion pb-umrandet", href: x.download || "/api/sicherungen/" + encodeURIComponent(x.id), download: "", "data-k": "pe-sicherung-laden", title: titel },
      icon("download-simple"), h("span", null, t("einst.herunterladen")));
  }
  function sicherungSpeichern(x) {
    if (si.speichert) return;
    si.speichert = x.id; P.planen();
    Verbindung.werkstatt("werkstatt_sicherung_speichern", { id: x.id }).then(function (r) {
      si.speichert = null; P.planen();
      if (r && r.gespeichert) B.toast(t("einst.gespeichert", { ort: r.gespeichert }));
    }, function (f) {
      si.speichert = null; P.planen();
      // Ohne Programmfenster: Mit dem nächsten Stand wird der Knopf wieder ein Link.
      if (f && f.code === "nicht_verfuegbar") Verbindung.werkstatt("werkstatt_stand", {}).then(P.werkstattUebernehmen, function () {});
      fehlerToast(f);
    });
  }
  var ARTEN = { geplant: "geplant", manuell: "manuell", vor_schritt: "vor_schritt" };
  function fertige(w) { return liste(w, "sicherungen").filter(function (x) { return x.status === "fertig"; }); }
  /** Zuletzt gesichert, „Jetzt sichern“ und der feste Zeitplan in einer Zeile. */
  function standZeile(w) {
    var l = liste(w, "sicherungen"), letzte = fertige(w)[0], laeuft = si.laeuft || l.some(function (x) { return x.status === "laeuft"; });
    return zeile({ titel: t("einst.letzte"), k: "pe-stand", text: w.naechste ? t("einst.naechste", { z: P.zeit(w.naechste) }) : t("einst.naechsteOhne"),
      steuerung: h("span", { class: "pe-knopfzeile" }, h("span", { class: "pe-wert", "data-k": "pe-letzte" }, letzte ? P.zeit(letzte.erstellt) : t("einst.nie")),
        knopf({ icon: laeuft ? "circle-notch" : "floppy-disk", text: t(laeuft ? "einst.sichertGerade" : "einst.jetztSichern"), art: "akzent", k: "pe-jetzt-sichern", aus: laeuft || !w.eingerichtet, onClick: sichern })) });
  }
  function sicherungsTabelle(w) {
    var l = liste(w, "sicherungen");
    return B.tabelle({ name: t("einst.sicherungen"), k: "pe-sicherungen",
      spalten: [{ id: "datum", titel: t("einst.thDatum") }, { id: "art", titel: t("einst.thArt") }, { id: "groesse", titel: t("einst.thGroesse"), prio: 2, rechts: true }, { id: "fassung", titel: t("einst.thFassung"), prio: 3 }, { id: "status", titel: t("einst.thStatusS") }],
      zeilen: l.map(function (x) {
        var fertig = x.status === "fertig";
        // Für einen anderen Schlüssel verschlüsselt als den jetzigen (etwa nach einem Wechsel).
        var fremd = fertig && x.schluessel && w.schluessel && x.schluessel !== w.schluessel;
        // Eine fertige Sicherung mit Meldung (etwa ohne einen Schlüssel aus dem Schlüsselbund).
        var meldung = fertig && x.meldung ? t("einst.meldung", { m: x.meldung }) : null;
        return { id: x.id, attr: { "data-status": x.status, "data-art": x.art, "data-fremder-schluessel": fremd ? "1" : null },
          zellen: {
            datum: B.zelle("hard-drives", [P.zeit(x.erstellt, "kurz"), fremd ? h("span", { class: "pe-fremd", title: t("einst.andererSchluessel", { f: x.schluessel }), "aria-label": t("einst.andererSchluessel", { f: x.schluessel }) }, icon("key")) : null]),
            art: t("einst.sa_" + (ARTEN[x.art] || "manuell")),
            groesse: fertig && x.groesse ? P.groesse(x.groesse) : "–",
            fassung: x.fassung || "–",
            status: h("span", { class: "pe-st", "data-status": x.status, title: x.meldung || null }, t("einst.ss_" + x.status),
              meldung ? h("span", { class: "pe-fremd", "data-k": "pe-meldung", title: meldung, "aria-label": meldung }, icon("warning")) : null) },
          aktion: fertig ? [ladenLink(x), B.zeilenMenue({ id: "pe-sicherung-" + x.id, k: "pe-sicherung-mehr", name: t("einst.mehrZu", { z: P.zeit(x.erstellt) }),
            eintraege: [{ icon: "clock-counter-clockwise", text: t("einst.zuruecksetzen"), k: "pe-zuruecksetzen", onClick: function () { zuruecksetzenFragen(x); } }] })] : null };
      }) });
  }
  function sicherungTeil() {
    var e = B.daten("einst-sicherungen", "sicherung_liste");
    return [
      intro(t("einst.introSicherung")),
      si.fertig ? B.hinweis({ icon: "check-circle", k: "pe-zurueckgesetzt", titel: t("einst.zrFertigTitel", { z: P.zeit(si.fertig.erstellt) }), text: t("einst.zrFertigText") }) : null,
      B.jeNach(e, t("einst.sicherung"), function (w) {
        w = w || {};
        var l = liste(w, "sicherungen");
        if (l.some(function (x) { return x.status === "laeuft"; })) sicherungenNachladen();
        return [
          // Nach der Einrichtung der Werkstatt hat jede Website den Schlüssel; fehlt er doch (etwa nach
          // einer Wiederherstellung), hilft ein neuer.
          w.eingerichtet ? null : B.hinweis({ art: "warnung", icon: "key", k: "pe-einrichten", titel: t("einst.einrichtenTitel"), text: t("einst.einrichtenText"),
            link: { text: t("wk.erneuernKurz"), onClick: schluesselErneuern, k: "pe-einrichten-knopf", symbol: false } }),
          standZeile(w),
          w.eingerichtet ? zeile({ titel: t("einst.schluesselTitel"), text: [t("einst.schluesselText"), w.schluessel ? h("span", { class: "pe-absatz", "data-k": "pe-schluessel-fp", title: t("einst.schluesselFpText") }, t("einst.schluesselFp", { f: w.schluessel })) : null], k: "pe-erneuern-zeile",
            steuerung: knopf({ icon: "key", text: t("wk.erneuernKurz"), k: "wk-erneuern", onClick: schluesselErneuern }) }) : null,
          P.websiteAn() ? P.briefkasten.schluesselZeile() : null,
          zeile({ titel: t("einst.wiederTitel"), text: t("einst.wiederText"), k: "pe-wieder-zeile",
            steuerung: knopf({ icon: "clock-counter-clockwise", text: t("einst.wiederTitel") + " …", k: "pe-wiederherstellen",
              onClick: function () { P.werkstatt.wiederherstellen("pe-wiederherstellen", w.eingerichtet && fertige(w).length > 0); } }) }),
          ordnerAbschnitt(w),
          l.length ? klappe({ id: "pe-sicherungsliste", k: "pe-sicherungen-klappe", offen: si.liste, titel: t("einst.sicherungenN", { n: l.length }),
            umschalten: function () { si.liste = !si.liste; P.planen(); }, inhalt: function () { return sicherungsTabelle(w); } }) : null
        ];
      }),
      si.zr ? zuruecksetzenFenster() : null,
      P.websiteAn() ? P.briefkasten.schluesselFrage() : null
    ];
  }

  /* Der Ordner für Sicherungen gilt für die ganze Werkstatt (werkstatt_sicherungsordner_setzen); die
   * Liste nennt dazu je Website, ob er erreichbar ist und wie viele ältere Sicherungen im Ordner der
   * Website liegen (sicherung_liste → ordner). Im Programmfenster (werkstatt_stand → dialog) wählt
   * „Ordner wählen …“ mit dem Dialog des Systems und speichert sofort; nur ohne Programmfenster (im
   * Browser) steht stattdessen das Feld für den Pfad mit „Speichern“ (ein Pfad gilt erst als Ganzes). */
  function ordnerAbschnitt(w) {
    var ws = werkstattStand(), o = w.ordner || {}, f = si.ordner || (si.ordner = { pfad: "", fehler: null, laeuft: null });
    var gewaehlt = ws.sicherungsordner || null, aus = !!f.laeuft;
    function ort(pfad, k) {
      return h("span", { class: "wk-ordner-steuerung" }, h("code", { class: "wk-ordner", "data-k": k }, pfad),
        B.iknopf({ icon: "copy", titel: t("wk.ortKopieren"), onClick: function () { B.kopieren(pfad); } }));
    }
    return ab(t("einst.ordnerTitel"), [
      intro(t("einst.ordnerIntro") + " " + t("einst.ordnerDatentraeger")),
      gewaehlt && o.erreichbar === false ? B.hinweis({ art: "warnung", icon: "warning", k: "pe-ordner-fehlt", titel: t("einst.ordnerFehltTitel"), text: t("einst.ordnerFehltText") }) : null,
      zeile({ titel: t("einst.ordnerJetzt"), k: "pe-ordner-zeile", steuerung: gewaehlt ? ort(gewaehlt, "pe-ordner") : h("span", { class: "pe-wert", "data-k": "pe-ordner" }, t("einst.ordnerEigen")) }),
      ws.dialog
        ? h("div", { class: "pe-knopfzeile", "data-k": "pe-ordner-wahl" },
          knopf({ icon: f.laeuft === "waehlen" ? "circle-notch" : "folder-open", text: t("einst.ordnerWaehlen"), art: "akzent", k: "pe-ordner-waehlen", aus: aus, onClick: ordnerWaehlen }),
          gewaehlt ? knopf({ icon: "arrow-u-up-left", text: t("einst.ordnerAufheben"), k: "pe-ordner-aufheben", aus: aus, onClick: function () { ordnerSetzen(null); } }) : null)
        : h("form", { class: "wk-form upd-form", "data-k": "pe-ordner-form", novalidate: true, onSubmit: function (e) { e.preventDefault(); ordnerSetzen(f.pfad.trim()); } },
          h("div", { class: "pb-feld wk-feld" },
            h("label", { class: "wk-label", "for": "pe-ordner-pfad" }, t("einst.ordnerFeld")),
            h("input", { class: "input", id: "pe-ordner-pfad", "data-k": "pe-ordner-pfad", type: "text", value: f.pfad, autocomplete: "off", spellcheck: "false", maxlength: "4096", disabled: aus || null,
              "aria-invalid": f.fehler ? "true" : null, "aria-describedby": f.fehler ? "pe-ordner-pfad-fehler" : "pe-ordner-pfad-hilfe",
              onInput: function (e) { var vorher = !!f.pfad.trim(); f.pfad = e.target.value; if (f.fehler) { f.fehler = null; P.planen(); } else if (vorher !== !!f.pfad.trim()) P.planen(); } }),
            f.fehler ? h("span", { class: "wk-fehler", id: "pe-ordner-pfad-fehler", role: "alert" }, icon("warning-circle"), f.fehler)
              : h("span", { class: "wk-hilfe", id: "pe-ordner-pfad-hilfe" }, t("einst.ordnerFeldHilfe"))),
          h("div", { class: "pe-knopfzeile" },
            h("button", { class: "btn btn-primary", type: "submit", "data-k": "pe-ordner-uebernehmen", disabled: aus || !f.pfad.trim() || null }, f.laeuft === "setzen" ? icon("circle-notch") : null, t("einst.ordnerSpeichern")),
            gewaehlt ? knopf({ icon: "arrow-u-up-left", text: t("einst.ordnerAufheben"), k: "pe-ordner-aufheben", aus: aus, onClick: function () { ordnerSetzen(null); } }) : null)),
      // Bisherige Sicherungen bleiben, wo sie sind (docs/SICHERUNG.md); die Liste zeigt sie weiter.
      gewaehlt && o.imEigenen ? zeile({ titel: t("einst.ordnerAltTitel"), text: t("einst.ordnerAlt", { n: o.imEigenen }), k: "pe-ordner-alt", steuerung: ort(o.eigen || "", "pe-ordner-alt-ort") }) : null
    ], "pe-sicherungsordner");
  }
  function ordnerWaehlen() {
    var f = si.ordner;
    if (!f || f.laeuft) return;
    f.laeuft = "waehlen"; P.planen();
    Verbindung.werkstatt("werkstatt_waehlen", { art: "ordner" }).then(function (r) {
      f.laeuft = null;
      if (r && r.pfad) { f.pfad = r.pfad; f.fehler = null; ordnerSetzen(r.pfad); } else P.planen();
    }, function (fehler) {
      // Ohne Programmfenster: Das Feld bleibt, der Knopf verschwindet mit dem nächsten Stand.
      f.laeuft = null; P.planen();
      if (fehler && fehler.code === "nicht_verfuegbar") { fehlerToast(fehler); B.fokus("pe-ordner-pfad"); Verbindung.werkstatt("werkstatt_stand", {}).then(P.werkstattUebernehmen, function () {}); }
      else fehlerToast(fehler);
    });
  }
  /** `pfad` null: wieder in den Ordner der Website. */
  function ordnerSetzen(pfad) {
    var f = si.ordner;
    if (!f || f.laeuft || pfad === "") return;
    f.laeuft = "setzen"; f.fehler = null; P.planen();
    Verbindung.werkstatt("werkstatt_sicherungsordner_setzen", { ordner: pfad }).then(function (r) {
      f.laeuft = null; f.pfad = "";
      P.werkstattUebernehmen(r);
      B.toast(t(pfad ? "einst.ordnerGesetzt" : "einst.ordnerAufgehoben"));
      sicherungenLaden();
    }, function (fehler) {
      f.laeuft = null;
      // Ohne Feld (Dialog des Systems) steht der Grund in der Meldung.
      if (fehler && fehler.details && fehler.details.feld === "ordner" && !werkstattStand().dialog) { f.fehler = B.fehlerText(fehler); B.fokus("pe-ordner-pfad"); }
      else fehlerToast(fehler);
      P.planen();
    });
  }

  /* Zurücksetzen auf eine Sicherung (werkstatt_website_zuruecksetzen): Rückfrage mit Erklärung und dem
   * Wiederherstellungsschlüssel. Ohne gewählte Sicherung (aus „Wiederherstellen …“) gilt die neueste
   * fertige; das Fenster lässt jede fertige wählen. Danach lädt die Oberfläche neu, denn alles, was sie
   * im Speicher hält, gehört zum vorigen Stand. */
  function zuruecksetzenFragen(x) {
    if (si.zr && si.zr.laeuft) return;
    var eintrag = x || fertige(geladen("einst-sicherungen"))[0];
    if (!eintrag) return;
    zrSchluessel = "";
    si.zr = { eintrag: eintrag, fehler: null, feld: null, laeuft: false };
    P.planen();
  }
  function zuruecksetzen() {
    var zr = si.zr, o = offeneWebsite();
    if (!zr || zr.laeuft || !zrSchluessel.trim() || !o) return;
    if (P.hatUngespeichertes()) { B.toast(t("wk.ungespeichert"), null, true); return; }
    var schluessel = zrSchluessel;
    zr.laeuft = true; zr.fehler = null; zr.feld = null; P.planen();
    Verbindung.werkstatt("werkstatt_website_zuruecksetzen", { kennung: o.kennung, sicherung: zr.eintrag.id, schluessel: schluessel }).then(function () {
      zrSchluessel = "";
      try { sessionStorage.setItem(ZURUECKGESETZT, JSON.stringify({ erstellt: zr.eintrag.erstellt })); } catch (e) { /* dann ohne Hinweis */ }
      location.assign("/admin/einstellungen/sicherung");
    }, function (fehler) {
      zr.laeuft = false;
      zr.fehler = B.fehlerText(fehler);
      zr.feld = fehler && fehler.details && fehler.details.feld === "schluessel" ? "schluessel" : null;
      // Ein falscher Schlüssel ist neu einzugeben; nach einem anderen Fehler bleibt er im Feld.
      if (zr.feld) zrSchluessel = "";
      P.planen();
      if (zr.feld) B.fokus("pe-zr-schluessel");
    });
  }
  function zuruecksetzenFenster() {
    var zr = si.zr, o = offeneWebsite() || {}, x = zr.eintrag, l = fertige(geladen("einst-sicherungen"));
    function zu() { if (!zr.laeuft) { si.zr = null; zrSchluessel = ""; P.planen(); } }
    var fehlerAmFeld = zr.feld === "schluessel" && zr.fehler;
    return B.rueckfrage({ k: "pe-zr-fenster", kJa: "pe-zr-ja", titel: t("einst.zrTitel"), icon: "clock-counter-clockwise", breite: "560px", onSchliessen: zu,
      text: t("einst.zrText", { n: o.name || o.kennung || "", z: P.zeit(x.erstellt) }),
      knopf: t(zr.laeuft ? "einst.zrLaeuft" : "einst.zrKnopf"), laeuft: !!zr.laeuft, aus: !zrSchluessel.trim(), onJa: zuruecksetzen,
      inhalt: h("form", { class: "wk-form", novalidate: true, autocomplete: "off", onSubmit: function (e) { e.preventDefault(); zuruecksetzen(); } },
        l.length > 1 ? h("div", { class: "pb-feld wk-feld" },
          h("label", { class: "wk-label", "for": "pe-zr-sicherung" }, t("einst.sicherung")),
          h("select", { class: "input", id: "pe-zr-sicherung", "data-k": "pe-zr-sicherung", disabled: zr.laeuft || null,
            onChange: function (e) { zr.eintrag = l.filter(function (s) { return s.id === e.target.value; })[0] || zr.eintrag; P.planen(); } },
            l.map(function (s) { return h("option", { value: s.id, selected: s.id === x.id || null }, P.zeit(s.erstellt) + " · " + t("einst.sa_" + (ARTEN[s.art] || "manuell"))); }))) : null,
        h("div", { class: "pb-feld wk-feld" },
          h("label", { class: "wk-label", "for": "pe-zr-schluessel" }, t("einst.zrSchluessel")),
          // Kein Vorschlag und kein Merken durch den Browser; der Wert lebt nur in zrSchluessel.
          h("input", { class: "input", id: "pe-zr-schluessel", "data-k": "pe-zr-schluessel", type: "password", value: zrSchluessel, autocomplete: "off", autocapitalize: "off", spellcheck: "false",
            "data-autofokus": "pe-zr-schluessel", disabled: zr.laeuft || null, "aria-invalid": fehlerAmFeld ? "true" : null, "aria-describedby": fehlerAmFeld ? "pe-zr-fehler" : "pe-zr-hilfe",
            onInput: function (e) { var vorher = !!zrSchluessel.trim(); zrSchluessel = e.target.value; if (zr.feld) { zr.feld = null; zr.fehler = null; P.planen(); } else if (vorher !== !!zrSchluessel.trim()) P.planen(); } }),
          fehlerAmFeld ? h("span", { class: "wk-fehler", id: "pe-zr-fehler", role: "alert" }, icon("warning-circle"), zr.fehler)
            : h("span", { class: "wk-hilfe", id: "pe-zr-hilfe" }, t("einst.zrSchluesselHilfe"))),
        zr.fehler && !fehlerAmFeld ? h("p", { class: "wk-fehler", role: "alert", "data-k": "pe-zr-meldung" }, icon("warning-circle"), zr.fehler) : null,
        h("button", { type: "submit", hidden: true, tabindex: "-1" })) });
  }

  // ------------------------------------------------------------ Über Publisher
  var DIAG_IK = { ok: "check-circle", warnung: "warning", fehler: "x-circle" };
  function diagTitel(x) { var k = "diag." + x.id, v = t(k); return v !== k ? v : x.titel || x.id; }
  function stufeVon(x) { return DIAG_IK[x.stufe] ? x.stufe : "ok"; }
  function diagnoseBericht() {
    var w = geladen("einst-diagnose") || {};
    return "Publisher " + (w.fassung || "") + "\n" + liste(w, "pruefungen").map(function (x) { return "[" + stufeVon(x) + "] " + diagTitel(x) + (x.text ? ": " + x.text : ""); }).join("\n");
  }
  function diagnoseLaden() { B.daten("einst-diagnose", "diagnose", {}, true); }
  /** Hilfe und die Rechtstexte, wie im Register benannt. */
  function verweis(id) {
    var k = P.nav.knoten(id);
    return k && P.nav.sichtbar(k) ? h("li", null, h("a", { class: "pe-verweis", href: P.nav.href(k), "data-k": "pe-zu-" + id }, icon(k.icon), h("span", null, P.nav.text(k)))) : null;
  }
  /** Der Zustand: nur was nicht in Ordnung ist, sonst ein Satz; den ganzen Bericht gibt es zum Kopieren. */
  function zustand(w) {
    var l = liste(w, "pruefungen"), offen = l.filter(function (x) { return stufeVon(x) !== "ok"; });
    return [
      zeile({ titel: t("einst.zustand"), text: offen.length ? t("einst.diagnoseText") : [t("einst.zustandOk", { n: l.length }), " ", t("einst.diagnoseText")], k: "pe-zustand",
        steuerung: h("span", { class: "pe-knopfzeile" },
          knopf({ icon: "arrows-clockwise", text: t("einst.erneut"), k: "pe-diagnose-erneut", onClick: diagnoseLaden }),
          knopf({ icon: "copy", text: t("einst.berichtKopieren"), k: "pe-bericht-kopieren", onClick: function () { B.kopieren(diagnoseBericht()); } })) }),
      offen.map(function (x) {
        var st = stufeVon(x);
        return h("div", { class: "pe-diag", "data-status": st, "data-k": "pe-diag-" + x.id }, B.einstellung({ titel: [icon(DIAG_IK[st], null, { class: "pe-diag-symbol" }), diagTitel(x)], text: x.text || null,
          steuerung: h("span", { class: "pe-diag-stufe" }, t("einst.d_" + st)) }));
      })
    ];
  }
  function ueberTeil() {
    var ws = werkstattStand();
    return [
      h("ul", { class: "pe-verweise", "data-k": "pe-verweise" }, ["hilfe", "nutzungsbedingungen", "datenschutzhinweise"].map(verweis)),
      angabe(t("einst.fassung"), ws.fassung, "pe-fassung"),
      B.jeNach(B.daten("einst-diagnose", "diagnose"), t("einst.zustand"), zustand)
    ];
  }

  // ------------------------------------------------------------ Seite
  [
    { ab: "du", reihe: 10, zeichnen: duTeil, erweitert: function () { return P.websiteAn() ? gliederungZeile() : null; } },
    { ab: "sicherung", reihe: 10, zeichnen: sicherungTeil, betreten: sicherungBetreten },
    { ab: "ueber", reihe: 10, zeichnen: ueberTeil, betreten: diagnoseLaden }
  ].forEach(P.einstellungen.teil);

  function seite() {
    return B.seite({ titelOben: true, scroll: "einstellungen",
      attr: { class: "pe-einstellungen" },
      inhaltAttr: { id: "einst-seite", class: "pe-seite" },
      inhalt: ABSCHNITTE.map(function (id) {
        var teile = TEILE.filter(function (x) { return x.ab === id; });
        return teile.length ? ab(t("nav.e_" + id), [teile.map(function (x) { return x.zeichnen(); }), erweitert(id, teile)], "pe-" + id, { "data-abschnitt": id }, 2) : null;
      }) });
  }
  /** „Erweitert“ am Ende eines Abschnitts: die Teile, die ihre Betreiber-Themen dafür anmelden
   *  (teil.erweitert). Ohne Inhalt entfällt die Klappe. */
  function erweitert(id, teile) {
    function da(x) { return Array.isArray(x) ? x.some(da) : x != null && x !== false; }
    var l = teile.map(function (x) { return typeof x.erweitert === "function" ? x.erweitert() : null; });
    if (!da(l)) return null;
    return klappe({ id: "pe-erweitert-" + id + "-inhalt", k: "pe-erweitert-" + id, offen: !!erweitertOffen[id], titel: t("einst.erweitert"),
      umschalten: function () { erweitertOffen[id] = !erweitertOffen[id]; P.planen(); }, inhalt: function () { return l; } });
  }
  /** Beim Betreten laden die Teile ihre Daten neu; ein Wechsel innerhalb der Seite springt nur. */
  function springen(weg) { sprung = weg.teile[0] || null; }
  P.seite("einstellungen", {
    umleiten: umleiten,
    betreten: function (weg) {
      springen(weg);
      erweitertOffen = {};
      TEILE.forEach(function (x) { if (x.betreten) { try { x.betreten(); } catch (e) { console.error(e); } } });
    },
    wechsel: springen,
    bau: function () { P.danach(sprungAusfuehren); return seite(); }
  });
})();
