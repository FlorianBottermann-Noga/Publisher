/* Publisher · Nutzungsbedingungen: der Text (docs/OBERFLAECHE.md › Nutzungsbedingungen).
 *
 * Nur Daten: Die Seite „nutzungsbedingungen“ zeichnet daraus Kopf, Inhaltsverzeichnis und Abschnitte.
 * Form: {fassung, stand (ISO-Datum), hinweis, abschnitte: [{id, titel, inhalt: [Absatz | {liste: [Punkt]}]}]}.
 * `id` ist die Sprungmarke (`/admin/nutzungsbedingungen#<id>`); auf `veroeffentlichen` springt der
 * Browserablauf (tests/oberflaeche/ablauf_bereiche/navigation.py, nutzungsbedingungen_0200).
 *
 * Fassung 1 (Stand 1. 1. 2027). Von SlowAutomatics freigegeben ist der Stand vom
 * 24. 12. 2026; seither sind PDF und Schrift (Abschnitte 2 und 3), der Bezug über GitHub (1 und 3), die
 * Updates von GitHub (2, 9 und 11), der Gerichtsstand (16) und
 * die wählbaren Schriften der Website (3 und 4) und Cloudflare Pages (1, 2, 5, 6, 8, 9, 12 und 14) nachgeführt, der Betreiber prüft sie vor der Fassung. Der Text liegt nur auf Deutsch vor. Die Einrichtung fragt die Zustimmung ab (seiten/werkstatt.js);
 * die Werkstatt speichert Zeitpunkt und Stand in werkstatt.json, nie in einer Website (src/werkstatt.rs,
 * STAND_RECHTSTEXTE: das spätere `stand` dieses Texts und von app/datenschutzhinweise_text.js).
 * Sätze haben höchstens 25 Wörter, Aufzählungen stehen als Liste, Wege heißen wie in navigation.js.
 *
 * Jede Aussage ist am Code geprüft (Abschnitt: Stellen):
 *  1, 2  werkstatt/src/main.rs (eigene Protokolle, kein offener Port; ein TcpListener nur im Prüfserver
 *        src/bin/pruefserver.rs), src/statik.rs, src/schaufenster/hochladen.rs, oberflaeche/backend/app/navigation.js;
 *        src/dokumente.rs und src/dokumente/ (Word im Kern, Hinweise beim Öffnen), werkstatt/src/main.rs (Druck und PDF über die Web-Engine), src/werkstatt.rs und
 *        src/befehle.rs (Website-Funktion, 409 website_aus), src/betrieb.rs (Hintergrund ohne Netz).
 *  3     LICENSE, DRITTANBIETER.md (im Paket laut werkstatt/tauri.conf.json › resources), themes/basis.css, src/website/schriften.rs und
 *        werkzeuge/schriften-holen.py (nur OFL-1.1, Lizenztexte in oberflaeche/gemeinsam/schriften/).
 *  4     seiten/website_aufbau.js (Hinweis auf Impressum und Datenschutzerklärung), seiten/website_angaben.js und
 *        src/website/angaben.rs (Wahl der Seite, Vorlage), src/website/darstellung/aufbau.rs (rechtslinks), src/website/richtlinie.rs
 *        (CSP, keine fremden Quellen), src/website/schriften.rs und src/statik/theme.rs (gewählte Schriften aus dem Paket
 *        auf den Webspace), src/website/darstellung.rs (Einbettung erst nach Klick, noopener),
 *        src/website/sozial.rs (Symbole ohne Abruf), themes/entschluesseln.js (sessionStorage).
 *  5     src/statik.rs, src/website/ausgabe.rs (Dateien, robots.txt), src/website/geplant.rs, src/betrieb.rs,
 *        src/medien/metadaten.rs, src/bilder.rs (15 MiB, 12 000 Pixel, 25 Megapixel),
 *        src/statik/verschluesselung.rs (12 Zeichen, PBKDF2, Schlüsselbund), src/website/darstellung/suche.rs,
 *        seiten/website.js (Kurzbeschreibung geschützter Texte), src/statik/htaccess.rs.
 *  6     src/schaufenster/webspace.rs (Einrichten, Schlüssel eintragen, Quarantäne, .well-known, Trennen), verbindung.rs
 *        (Host-Schlüssel, Kennung mit Fassung), pruefung.rs (Probedatei, Web-Ordner finden, Selbstprüfung; meldet sich wie ein Browser, W5), abgleich.rs
 *        (Zeiten, „Automatisch reparieren“), hochladen.rs (löscht nur Eigenes); src/werkstatt.rs und src/system.rs
 *        (werkstatt_website_ansehen, im_browser_oeffnen); cloudflare.rs (Cloudflare Pages statt eines Webspace).
 *  7     briefkasten/briefkasten.php (Felder, Grenzen, Bremse, Rechenaufgabe, Benachrichtigung, PHP 8.1),
 *        src/schaufenster/briefkasten.rs, probe.rs, abholen.rs (30 Minuten, Quarantäne), briefe.rs,
 *        src/db.rs (secure_delete), src/website/kontaktformular/formular.rs und texte.rs (ohne JavaScript),
 *        src/website/kontaktformular.rs (feste Texte, Datenschutzseite), seiten/website_angaben.js.
 *  1     src/werkstatt.rs (Zustimmung, STAND_RECHTSTEXTE), seiten/werkstatt.js (Einrichtung).
 *  8     werkstatt/src/main.rs (Ordner je System), src/werkstatt.rs (datenordner_pruefen, Einstellungen),
 *        src/rechte.rs und src/system.rs (Rechte des gewählten Ordners), src/konfig.rs, src/schluesselbund.rs,
 *        src/protokoll.rs (400 Tage), oberflaeche/backend/app/rahmen.js (localStorage je Website).
 *  9     verbindung.rs (SFTP), pruefung.rs (HTTPS ohne Weiterleitung und Proxy, Zertifikate vom System),
 *        src/updates.rs (QUELLE, folgen), src/inhalte/bloecke.rs, src/statik/vorschau.rs und
 *        src/website/vorschau.rs (Einbettungen erst nach Klick), docs/INSTALLATION.md (WebView2).
 * 10     src/betrieb.rs, src/betrieb/sicherung.rs (fester Rhythmus, Aufbewahrung, Inhalt), src/zustand.rs und
 *        src/werkstatt.rs (Sicherung vor einem Schritt, Wiederherstellungsschlüssel), src/schaufenster/notfall.rs,
 *        src/werkstatt/vom_webspace.rs (Zurückholen, Anmeldung wie 6), seiten/werkstatt.js (Ordner beim Einrichten,
 *        „Website wiederherstellen“).
 * 11     src/updates.rs (QUELLE, vonSelbst, 30 Sekunden, täglich, Ed25519, HTTPS, Installation), src/werkstatt.rs
 *        (updates_im_hintergrund: erst nach der Zustimmung).
 * 12     src/inhalte/papierkorb.rs und src/medien.rs (ein Papierkorb, fest 30 Tage), src/betrieb.rs (Aufräumen), src/website/aufraeumen.rs,
 *        src/werkstatt.rs und seiten/werkstatt.js (Website entfernen), docs/INSTALLATION.md (Deinstallieren).
 * 13     src/betrieb.rs (Hintergrundrunden), src/werkstatt.rs und seiten/werkstatt.js (Beim Schließen, einmalige Frage).
 * Ändert sich eine dieser Stellen, wird der Text mit ihr nachgeführt (AGENTS.md › Nutzungsbedingungen mitführen). */
(function () {
  "use strict";
  P.nutzungsbedingungenText = {
    fassung: "Fassung 1",
    stand: "2027-01-01",
    abschnitte: [
      { id: "geltung", titel: "1 Geltung und Anbieter", inhalt: [
        "Diese Bedingungen gelten für das Programm SlowAutomatics Publisher, im Folgenden „Publisher“.",
        "Anbieter von Publisher und dein Vertragspartner ist SlowAutomatics, ein Projekt von Florian Bottermann-Noga, Im Hufschmied 8, 45894 Gelsenkirchen, Deutschland, mail@bottermann-noga.com.",
        "„Du“ bist die Person, die Publisher auf dem eigenen Rechner nutzt und damit eigene Websites betreibt.",
        "Du erhältst Publisher als Installationspaket von SlowAutomatics, abgelegt bei GitHub. Die Bedingungen werden Teil des Vertrags, wenn du ihnen bei der Einrichtung zustimmst.",
        "Bei der Einrichtung bittet Publisher dich, diesen Bedingungen zuzustimmen. Es speichert nur auf deinem Rechner, wann du zugestimmt hast und welchem Stand.",
        "SlowAutomatics überlässt dir Publisher unentgeltlich.",
        "Für die Besucher deiner Websites gelten diese Bedingungen nicht. Ihnen gegenüber bist du verantwortlich, nicht SlowAutomatics."
      ] },
      { id: "leistungen", titel: "2 Was Publisher ist", inhalt: [
        "Publisher ist ein Programm für Windows, macOS und Linux. Damit schreibst du Texte und gestaltest Websites auf deinem Rechner.",
        "Das Fenster nutzt die Web-Engine deines Systems. Publisher öffnet keinen Port, über den andere Rechner es erreichen.",
        "Was du veröffentlichst, baut Publisher zu einer statischen Website. Diese lädt es über SFTP auf deinen Webspace oder, wenn du das wählst, zu Cloudflare Pages.",
        "Den Webspace mietest du selbst bei einem Hoster deiner Wahl. SlowAutomatics ist kein Hoster und betreibt keinen Server für deine Websites.",
        "Für Publisher brauchst du kein Konto und keine Anmeldung bei SlowAutomatics.",
        "Publisher bringt dafür mit:",
        { liste: [
          "die Schreibwerkstatt für Texte, die auch Word-Dokumente (.docx) öffnet, Texte druckt und sie als Word-Dokument oder PDF speichert",
          "die Bibliothek für Bilder, Dokumente, Filme und andere Dateien",
          "die Website mit Seiten, Blog, Gestaltung und Kontaktformular",
          "den Briefkasten, der Nachrichten aus dem Kontaktformular verschlüsselt annimmt",
          "die Selbstprüfung und den Abgleich deines Webspace",
          "verschlüsselte Sicherungen auf deinem Rechner und die Notfallsicherung auf dem Webspace",
          "die Suche nach Updates, die du selbst lädst und installierst"
        ] },
        "Die Website-Funktion schaltest du unter Einstellungen › Du und Publisher aus, wenn du nur schreiben willst. Dann blendet Publisher Website, Briefkasten, Veröffentlichen und Webspace aus und baut für die Website keine Verbindung ins Netz auf. Deine Daten bleiben.",
        "Word-Dokumente liest und schreibt Publisher selbst, ohne Microsoft Word und ohne Dienst im Netz. Ein Word-Dokument kommt nicht immer vollständig mit; was fehlt, sagt Publisher beim Öffnen.",
        "Ein PDF entsteht aus der Seitenansicht: unter Windows und Linux direkt, unter macOS über den Druckdialog des Systems.",
        "Alle Websites liegen im Ordner von Publisher auf deinem Rechner."
      ] },
      { id: "nutzungsrecht", titel: "3 Nutzungsrecht", inhalt: [
        "Die Rechte an Publisher liegen bei Florian Bottermann-Noga, soweit sie nicht Dritten zustehen. Das gilt für Programm, Oberfläche, Themes und Dokumentation.",
        "Publisher ist Open Source und steht unter der GNU General Public License, Version 3 (GPL 3). Ihr Text liegt jedem Paket in der Datei LICENSE bei.",
        "Jeder darf Publisher kostenlos nutzen, ansehen und ändern, auch beruflich. Den Quelltext findest du unter github.com/FlorianBottermann-Noga/Publisher.",
        "Du darfst Publisher weitergeben, auch verändert und auch gegen Geld. Dann gehören die GPL 3 und der Quelltext dazu.",
        "Diese Bedingungen schränken deine Rechte aus der GPL 3 nicht ein. Widersprechen sie sich, gilt die GPL 3. Abschnitt 14 ergänzt sie bei Gewährleistung und Haftung.",
        "Was Publisher für deine Website erzeugt, darfst du dort nutzen, auch nach dem Ende dieses Vertrags. Dazu gehören Theme-Dateien, Schriften und briefkasten.php. Die GPL 3 stellt dafür keine Bedingungen an dich.",
        "Bestandteile Dritter stehen unter ihren eigenen Lizenzen. Die Hinweise liegen jedem Paket in der Datei DRITTANBIETER.md bei.",
        "Alle Schriften, die Publisher mitbringt, stehen unter der SIL Open Font License 1.1. Die Lizenztexte liegen jedem Paket bei.",
        "Source Serif 4 bettet Publisher auch in deine Word-Dokumente und PDF ein. Für die Dokumente selbst gilt diese Lizenz nicht.",
        "Deine gesetzlichen Rechte bleiben unberührt."
      ] },
      { id: "inhalte", titel: "4 Deine Inhalte", inhalt: [
        "Deine Texte, Bilder und Dateien bleiben deine. SlowAutomatics erhält daran keine Rechte und bekommt sie nicht zu sehen.",
        "Du bist für alles verantwortlich, was du mit Publisher veröffentlichst.",
        "Du brauchst die Rechte an allem, was du verwendest, etwa an Texten, Bildern und Musik. Für Bilder von Personen brauchst du deren Einverständnis, wo das Gesetz es verlangt.",
        "Nutze Publisher nicht für rechtswidrige Inhalte und nicht, um andere anzugreifen.",
        "Impressum und Datenschutzerklärung verantwortest du selbst. Unter Website › Angaben wählst du je eine Seite oder legst sie aus einer Vorlage an.",
        "Die Vorlage ist ein Entwurf ohne rechtliche Prüfung. Prüfe und ergänze die Seite, bevor du sie veröffentlichst.",
        "Gewählte Seiten verlinkt der Fuß deiner Website.",
        "Fehlen sie, weist Publisher darauf hin. Veröffentlichen kannst du trotzdem.",
        "Ob deine Website Gesetze einhält, prüft Publisher nicht.",
        "Für deine Website, so wie Publisher sie baut, gilt:",
        { liste: [
          "Sie setzt keine Cookies und lädt nichts von fremden Servern, auch keine Schriften.",
          "Die Schriften, die du unter Website › Aussehen wählst, liegen auf deinem Webspace. Google Fonts oder ein ähnlicher Dienst wird nicht abgerufen.",
          "Eingebettete Videos und Musik von YouTube, Vimeo, Spotify oder Bandcamp laden erst nach einem Klick des Besuchers.",
          "Neben einer solchen Einbettung steht ein Link zu deiner Datenschutzerklärung, wenn du eine angegeben hast.",
          "Symbole für soziale Netzwerke liefert deine Website selbst aus, ohne Abruf bei der Plattform.",
          "Öffnet ein Besucher einen geschützten Inhalt, merkt sich sein Browser den Schlüssel, bis er den Tab schließt."
        ] },
        "Diese Punkte gehören in deine Datenschutzerklärung, soweit du sie nutzt."
      ] },
      { id: "veroeffentlichen", titel: "5 Veröffentlichen", inhalt: [
        "Öffentlich wird nur, was du veröffentlichst. Daraus baut Publisher die Website und lädt sie auf deinen Webspace.",
        "Geplante Beiträge erscheinen zur gewählten Zeit, wenn Publisher dann läuft. Sonst erscheinen sie kurz nach dem nächsten Start.",
        "Auf deinen Webspace gehen:",
        { liste: [
          "deine veröffentlichten Seiten und Beiträge mit ihren Bildern",
          "Theme, Schriften, Logo und Favicon",
          "Suchindex, Feed, Sitemap und robots.txt",
          "die Datei .htaccess mit Regeln für den Webserver",
          "briefkasten.php, wenn eine Seite ein Kontaktformular hat"
        ] },
        "Aus Bildern entfernt Publisher Metadaten wie Aufnahmeort, Kamera und Vorschaubild. Was auf dem Bild zu sehen ist, bleibt.",
        "Ein Bild darf höchstens 15 MiB groß sein, 12 000 Pixel je Seite und 25 Megapixel haben. Sonst geht es nicht hinaus.",
        "Seiten und Beiträge mit Passwort gehen nur verschlüsselt hinaus. Lesen kann sie, wer das Passwort kennt.",
        "Ein solches Passwort hat mindestens 12 Zeichen. Publisher speichert es nicht, nur einen daraus abgeleiteten Schlüssel im Schlüsselbund.",
        "Wer die verschlüsselte Datei hat, kann Passwörter ohne Grenze durchprobieren. Ein kurzes oder leicht zu ratendes Passwort schützt deshalb wenig.",
        "Titel, Adresse und Datum geschützter Inhalte bleiben öffentlich. Die Kurzbeschreibung ist nur öffentlich, wenn du sie zeigen lässt.",
        "Ein Passwort für die ganze Website stellst du unter Website › Angaben › Zugriff ein.",
        "Es wirkt nur, wenn der Webserver die .htaccess beachtet. Die Selbstprüfung zeigt rot, wenn nicht.",
        "Ohne dieses Passwort erlaubt robots.txt Suchmaschinen das Durchsuchen deiner Website.",
        "Was du zurückziehst, entfernt Publisher beim nächsten Übertragen vom Webspace.",
        "Zu Cloudflare Pages gehen dieselben Dateien, nur ohne .htaccess und briefkasten.php.",
        "Cloudflare behält jede Veröffentlichung unter einer eigenen Adresse. Publisher löscht dort nach jedem gelungenen Übertragen seine früheren Veröffentlichungen.",
        "Was schon vorher im Projekt stand, löscht Publisher nicht.",
        "Was einmal öffentlich war, können andere kopiert haben. Suchmaschinen und Archive behalten Kopien oft auch danach."
      ] },
      { id: "webspace", titel: "6 Dein Webspace", inhalt: [
        "Den Webspace richtest du unter Website › Webspace ein. Er braucht SFTP und für deine Adresse HTTPS.",
        "Beim ersten Verbinden zeigt Publisher den Fingerabdruck des Servers. Vergleiche ihn mit der Angabe deines Hosters, bevor du bestätigst.",
        "Ändert sich der Schlüssel des Servers später, bricht Publisher die Verbindung ab.",
        "Erst danach fragt Publisher nach deinem Passwort. Mit ihm meldet es sich einmal an.",
        "Dabei trägt Publisher einen eigenen SSH-Schlüssel in .ssh/authorized_keys auf dem Webspace ein und vergisst das Passwort.",
        "Nimmt der Webspace keine Schlüssel an, merkt sich Publisher das Passwort. Schlüssel und Passwort liegen im Schlüsselbund des Systems.",
        "Den Schlüssel kannst du auch selbst beim Hoster eintragen.",
        "Auf dem Webspace gilt:",
        { liste: [
          "Publisher überträgt die Website in den Web-Ordner. Ihn findet es mit einer Probedatei, oder du wählst ihn selbst.",
          "Einen Ordner mit .ssh, also deinen Heimatordner, nimmt Publisher nie als Web-Ordner.",
          "Daneben legt es den Ordner publisher/ an, unter anderem für Briefe, Notfallsicherungen und Quarantäne. Geht das nicht, liegt er versteckt im Web-Ordner.",
          "Was beim Einrichten schon im Web-Ordner liegt, verschiebt Publisher erst nach deiner Bestätigung in die Quarantäne.",
          "Im Ordner .well-known bleibt nur, was Hoster für Zertifikate brauchen.",
          "Publisher löscht nur Dateien, die es selbst übertragen hat."
        ] },
        "Der Abgleich prüft, ob auf dem Webspace genau deine Website liegt. Er läuft nach jedem Übertragen, nach dem Start und dann alle sechs Stunden.",
        "Mit „Automatisch reparieren“ verschiebt er fremde Dateien in die Quarantäne und überträgt Fehlendes und Verändertes neu. Ab Werk ist das eingeschaltet.",
        "Aus der Quarantäne löscht Publisher nichts von selbst. Endgültig löschen kannst du dort nach einer Rückfrage.",
        "Die Selbstprüfung ruft deine Website ab wie ein Besucher. Sie läuft auf Knopfdruck und, sobald die Adresse geprüft ist, nach jedem Übertragen.",
        "Beim Suchen des Web-Ordners legt Publisher kurz eine Probedatei in die üblichen Ordner. Dazu kommen die Ordner mit dem Namen deiner Domain und der Ordner, in dem SFTP beginnt. Ist einer davon eine Verknüpfung, landet sie an deren Ziel.",
        "Beim Prüfen der Adresse und bei der Selbstprüfung legt es sie in den Web-Ordner.",
        "Danach löscht es sie wieder.",
        "Diese Abrufe sieht dein Hoster. Publisher nennt sich dabei mit seiner Fassung.",
        "„Webspace trennen“ lässt Publisher den Zugang vergessen und entfernt Passwort und SSH-Schlüssel aus dem Schlüsselbund.",
        "Was auf dem Webspace liegt, bleibt dort, auch der eingetragene Schlüssel. Er öffnet den Webspace weiter, auch aus älteren Sicherungen, bis du seine Zeile „slowautomatics-publisher“ in .ssh/authorized_keys löschst.",
        "Statt eines Webspace kannst du unter Website › Webspace Cloudflare Pages wählen. Dafür schließt du selbst einen Vertrag mit Cloudflare.",
        "Publisher braucht dann Konto-ID, Projekt und ein API-Token. Das Token liegt im Schlüsselbund des Systems.",
        "Gib dem Token nur das Recht, Cloudflare Pages zu bearbeiten. Wer es hat, kann alle Projekte dort in deinem Konto verändern.",
        "Kontaktformular, Passwort für die ganze Website, Notfallsicherung, Selbstprüfung und Abgleich gibt es mit Cloudflare Pages nicht.",
        "„Cloudflare trennen“ lässt Publisher die Angaben vergessen und entfernt das Token aus dem Schlüsselbund. Website und Token bei Cloudflare bleiben, bis du sie dort löschst.",
        "„Website ansehen“ öffnet deine Website im Browser deines Systems, sobald sie über HTTPS online ist.",
        "Für Betrieb, Sicherheit und Erreichbarkeit ist dein Hoster zuständig, bei Cloudflare Pages Cloudflare.",
        "Die Regeln in .htaccess wirken nur auf Servern, die sie beachten, etwa Apache und LiteSpeed.",
        "SlowAutomatics sagt nicht zu, dass Publisher mit jedem Hoster funktioniert."
      ] },
      { id: "briefkasten", titel: "7 Kontaktformular und Briefkasten", inhalt: [
        "Das Kontaktformular schickt Nachrichten an briefkasten.php auf deinem Webspace. Dafür braucht der Webspace PHP ab 8.1 mit sodium.",
        "Das Formular erscheint erst, wenn eine Probe gezeigt hat, dass der Briefkasten annimmt.",
        "Ohne JavaScript sehen Besucher statt des Formulars einen Hinweis auf dein Impressum.",
        "Ein Brief enthält:",
        { liste: [
          "E-Mail-Adresse und Nachricht, Name und Betreff nur, wenn der Absender sie angibt",
          "Seite, Sprache und Zeitpunkt des Absendens"
        ] },
        "Der Briefkasten verschlüsselt jeden Brief sofort. Öffnen kann ihn nur Publisher auf deinem Rechner.",
        "Er setzt kein Cookie, speichert keine IP-Adresse und schreibt kein eigenes Protokoll. Was dein Hoster protokolliert, bestimmt dein Hoster.",
        "Gegen Missbrauch löst der Browser des Besuchers eine kleine Rechenaufgabe.",
        "Außerdem nimmt der Briefkasten vom selben Absender höchstens fünf Briefe je Stunde an, insgesamt höchstens 200 am Tag.",
        "Dafür merkt er sich nur einen kurzen Prüfwert der IP-Adresse mit einem täglich neuen Zufallswert. Auf jeden Wert passen viele tausend Adressen.",
        "Alte Werte löscht er bei jeder Anfrage, sonst Publisher beim Abholen.",
        "Liegen 2000 Briefe oder 20 MiB im Eingang, nimmt er nichts mehr an.",
        "Publisher holt die Briefe alle 30 Minuten ab, solange es läuft. Danach löscht es sie auf dem Webspace.",
        "In Publisher findest du sie unter Briefkasten. Sie liegen unverschlüsselt in der Datenbank deiner Website, bis du sie löschst.",
        "Löschen ist endgültig. Ältere Sicherungen enthalten den Brief aber noch.",
        "Auf Wunsch schickt dein Webspace eine E-Mail ohne Inhalt, wenn Post da ist, höchstens eine je Stunde.",
        "Die Adresse dafür trägst du unter Website › Angaben › Kontaktformular ein. Sie steht nur in briefkasten.php, nie auf der Website.",
        "Gegenüber den Absendern bist du verantwortlich. Du informierst sie in deiner Datenschutzerklärung und beantwortest ihre Anfragen.",
        "Das Formular verweist auf die Datenschutzerklärung deiner Website. Eine Einwilligung fragt es nicht ab."
      ] },
      { id: "daten", titel: "8 Daten auf deinem Rechner", inhalt: [
        "Publisher speichert alles in seinem Ordner auf deinem Rechner:",
        { liste: [
          "unter Windows in %LOCALAPPDATA%\\Publisher\\",
          "unter macOS in ~/Library/Application Support/Publisher/",
          "unter Linux in ~/.local/share/publisher/"
        ] },
        "Bei der Einrichtung kannst du stattdessen einen eigenen Ordner für deine Daten wählen. Cloud-Ordner und Netzlaufwerke nimmt Publisher nicht an.",
        "Einen eigenen Ordner gibt Publisher nur für dein Benutzerkonto frei. Fehlt er beim Start, etwa weil das Laufwerk nicht angeschlossen ist, zeigt Publisher keine Website.",
        "Jede Website hat im Ordner für die Daten einen eigenen Ordner, unter anderem mit Datenbank und den Originalen deiner Bilder und Dateien.",
        "Sprache, Anrede, deinen Namen, falls du ihn angibst, und den Zeitpunkt deiner Zustimmung speichert Publisher in der Datei werkstatt.json in seinem Ordner.",
        "Die Datenbank ist nicht verschlüsselt. Verschlüssele deshalb dein Laufwerk, etwa mit BitLocker, FileVault oder LUKS.",
        "Passwörter und Schlüssel liegen im Schlüsselbund des Systems unter „SlowAutomatics Publisher“.",
        "Ansichten, zuletzt geöffnete Texte und den Suchverlauf merkt sich die Oberfläche im Speicher der Web-Engine.",
        "Wichtige Vorgänge stehen im Protokoll unter Einstellungen › Über Publisher. Einträge verfallen nach 400 Tagen.",
        "SlowAutomatics erhält keine dieser Daten. Publisher sendet keine Nutzungsstatistik und keine Fehlerberichte.",
        "Wer dein Benutzerkonto auf dem Rechner nutzen kann, kann auch deine Daten lesen.",
        "Mehr dazu steht in den Datenschutzhinweisen unter Einstellungen › Über Publisher."
      ] },
      { id: "netz", titel: "9 Verbindungen nach außen", inhalt: [
        "Publisher selbst baut nur diese Verbindungen auf:",
        { liste: [
          "SFTP zu deinem Webspace: beim Einrichten und Übertragen, beim Abholen der Briefe, beim Abgleich und für die Notfallsicherung",
          "HTTPS zur Adresse deiner Website: beim Prüfen der Adresse, bei Selbstprüfung und Abgleich und für die Probe des Briefkastens",
          "HTTP zur selben Adresse, wenn HTTPS fehlt, und um die Weiterleitung auf HTTPS zu prüfen",
          "HTTPS zu Cloudflare (api.cloudflare.com), nur wenn du Cloudflare Pages gewählt hast: beim Verbinden und Übertragen",
          "HTTPS zu GitHub, um Updates zu suchen und auf deinen Klick zu laden, oder zu deiner eigenen Quelle",
          "Einbettungen von YouTube, Vimeo, Spotify oder Bandcamp in der Vorschau, erst nach deinem Klick"
        ] },
        "Dabei nutzt Publisher keinen Proxy. Bei der Prüfung deiner Website folgt es keiner Weiterleitung.",
        "Zertifikate prüft dein Betriebssystem. Was System und Web-Engine dabei oder sonst übertragen, regelt Publisher nicht.",
        "Unter Windows lädt das Installationsprogramm WebView2 bei Microsoft, wenn es fehlt."
      ] },
      { id: "sicherungen", titel: "10 Sicherungen", inhalt: [
        "Publisher sichert jede Website täglich und verschlüsselt auf deinem Rechner.",
        "Es behält:",
        { liste: [
          "die letzten zehn Sicherungen",
          "die neueste jedes Monats für zwölf Monate",
          "die letzten drei vor einer Wiederherstellung oder einer Umstellung der Datenbank",
          "immer die neueste"
        ] },
        "Den Ordner wählst du beim Einrichten oder unter Einstellungen › Sicherung und Schlüssel. Ohne Wahl liegen die Sicherungen im Ordner der Website.",
        "Eine Sicherung auf demselben Laufwerk hilft nicht, wenn das Laufwerk ausfällt.",
        "Eine Sicherung enthält Datenbank und Dateien der Website und ihre Schlüssel aus dem Schlüsselbund. Den Wiederherstellungsschlüssel enthält sie nie.",
        "Öffnen lässt sie sich nur mit dem Wiederherstellungsschlüssel. Publisher zeigt ihn beim Einrichten ein einziges Mal und speichert ihn nicht.",
        "Zurück spielt Publisher nur Sicherungen, die es selbst mit einem Schlüssel aus dem Wiederherstellungsschlüssel signiert hat.",
        "Geht er verloren, kann niemand deine Sicherungen lesen, auch nicht SlowAutomatics.",
        "Einen neuen erzeugst du unter Einstellungen › Sicherung und Schlüssel. Ältere Sicherungen bleiben nur mit dem alten lesbar.",
        "Die Notfallsicherung legt eine verschlüsselte Sicherung in den Ordner publisher/ auf deinem Webspace.",
        "Sie entsteht nach einem Übertragen, wenn die letzte gelungene älter als einen Tag ist, und auf Knopfdruck. Publisher behält dort drei.",
        "Ab Werk enthält sie die Originale deiner Bilder und Dateien. Das schaltest du unter Website › Webspace ab.",
        "Dein Hoster speichert diese Dateien, lesen kann er sie ohne den Wiederherstellungsschlüssel nicht.",
        "Zurück holst du eine Notfallsicherung im Fenster „Website wiederherstellen“ mit „Vom Webspace (Notfallsicherung)“. Publisher meldet sich dafür an wie in Abschnitt 6 und trägt dabei einen eigenen Schlüssel ein.",
        "Sicherungen ersetzen keine eigene Vorsorge. Bewahre wichtige Daten zusätzlich an einem anderen Ort auf."
      ] },
      { id: "updates", titel: "11 Updates", inhalt: [
        "Neue Fassungen veröffentlicht SlowAutomatics bei GitHub. Dort sucht Publisher ab Werk nach Updates.",
        "Es fragt 30 Sekunden nach dem Start, danach täglich und beim Klick auf „Jetzt prüfen“, aber erst nach deiner Zustimmung zu diesen Bedingungen.",
        "Gibt es eine neue Fassung, zeigt Publisher einen Hinweis in der Seitenleiste. Ein Paket lädt es erst auf deinen Klick.",
        "Es nimmt nur Pakete mit gültiger Signatur von SlowAutomatics an, die neuer sind als deine Fassung.",
        "Unter Windows installiert Publisher nach deiner Bestätigung und beendet sich dafür. Unter macOS und Linux installierst du das Paket selbst.",
        "GitHub sieht dabei deine IP-Adresse, den Zeitpunkt und die Fassung von Publisher.",
        "Unter Einstellungen › Updates schaltest du die Suche aus oder trägst eine eigene Quelle ein. Dann musst du selbst auf neue Fassungen achten.",
        "SlowAutomatics stellt Updates bereit, solange es Publisher weiterentwickelt. Eine feste Mindestdauer sagt es nicht zu. Gesetzliche Pflichten zur Aktualisierung bleiben unberührt."
      ] },
      { id: "loeschen", titel: "12 Löschen und Entfernen", inhalt: [
        "So lange bleibt Gelöschtes:",
        { liste: [
          "Texte, Seiten der Website und Dateien 30 Tage im Papierkorb",
          "frühere Veröffentlichungen 90 Tage, nachdem eine neuere sie abgelöst hat; die aktuelle und die vorige immer",
          "Briefe, bis du sie löschst",
          "Einträge im Protokoll 400 Tage"
        ] },
        "Was du löschst, kann in älteren Sicherungen noch stehen. Es verschwindet erst mit ihnen.",
        "Unter Einstellungen › Du und Publisher kannst du eine Website entfernen. Ihr Ordner wandert dann in den Ordner „entfernt“; gelöscht wird nichts.",
        "Schlüsselbund und Webspace bleiben dabei unberührt.",
        "Beim Deinstallieren löscht Publisher keine Website.",
        "Willst du alles löschen, lösche den Ordner von Publisher, einen eigenen Ordner für deine Daten und im Schlüsselbund die Einträge „SlowAutomatics Publisher“. Deinen Webspace leerst du selbst, auch die Zeile „slowautomatics-publisher“ in .ssh/authorized_keys. Bei Cloudflare löschst du Projekt und API-Token."
      ] },
      { id: "grenzen", titel: "13 Grenzen des Schutzes", inhalt: [
        "Publisher schützt deine Websites, so gut es kann. Vollständige Sicherheit gibt es nicht.",
        { liste: [
          "Schadsoftware auf deinem Rechner kann lesen, was Publisher sieht.",
          "Wer Zugang zu deinem Webspace hat, kann deine Website verändern. Der Abgleich bemerkt das erst bei seinem nächsten Lauf.",
          "Gegen Überlastung durch sehr viele Anfragen schützt Publisher deine Website nicht.",
          "Geplante Beiträge, Abholen, Abgleich und Sicherungen laufen nur, solange Publisher läuft."
        ] },
        "Mit dem Rechner startet Publisher nicht von selbst.",
        "Ab Werk beendet das Schließen des Fensters Publisher. „Im Hintergrund weiterlaufen“ schaltest du unter Einstellungen › Du und Publisher ein.",
        "Beim ersten geplanten Beitrag und beim ersten Kontaktformular fragt Publisher einmal danach."
      ] },
      { id: "haftung", titel: "14 Gewährleistung und Haftung", inhalt: [
        "Ob deine Website erreichbar ist, hängt von deinem Hoster oder Cloudflare ab, nicht von SlowAutomatics.",
        "Für Mängel gelten die gesetzlichen Regeln für eine unentgeltliche Überlassung: SlowAutomatics haftet für einen Mangel nur, wenn es ihn arglistig verschwiegen hat.",
        "SlowAutomatics haftet unbeschränkt bei Vorsatz und grober Fahrlässigkeit.",
        "Das gilt auch bei Verletzung von Leben, Körper oder Gesundheit und nach dem Produkthaftungsgesetz.",
        "Bei leichter Fahrlässigkeit haftet SlowAutomatics nur für die Verletzung wesentlicher Pflichten, begrenzt auf den typischen, vorhersehbaren Schaden.",
        "Bei Datenverlust haftet SlowAutomatics nur für den Aufwand, der bei regelmäßigen Sicherungen entstanden wäre.",
        "Machen Dritte wegen deiner Inhalte Ansprüche gegen SlowAutomatics geltend, stellst du SlowAutomatics davon frei, soweit du das zu vertreten hast."
      ] },
      { id: "aenderungen", titel: "15 Änderungen", inhalt: [
        "Diese Bedingungen beschreiben die Fassung von Publisher, zu der sie gehören. Ändert sich eine Funktion, passt SlowAutomatics den Text mit der nächsten Fassung an.",
        "Den Text der installierten Fassung findest du unter Einstellungen › Über Publisher, mit Datum im Kopf.",
        "Ändern sich diese Bedingungen oder die Datenschutzhinweise mit einem Update, fragt Publisher beim nächsten Start erneut nach deiner Zustimmung.",
        "Geänderte Bedingungen gelten erst, wenn du ihnen zustimmst. SlowAutomatics nennt die Änderungen in den Neuerungen des Updates.",
        "Ohne deine Zustimmung lässt sich die neue Fassung nicht nutzen."
      ] },
      { id: "schluss", titel: "16 Schlussbestimmungen", inhalt: [
        "Es gilt das Recht der Bundesrepublik Deutschland. Zwingende Schutzvorschriften deines Wohnsitzstaats bleiben unberührt.",
        "Bist du Kaufmann, eine juristische Person des öffentlichen Rechts oder ein öffentlich-rechtliches Sondervermögen, ist Gerichtsstand der Wohnsitz des Anbieters.",
        "Ist eine Bestimmung unwirksam, bleiben die übrigen wirksam.",
        "Fragen zu diesen Bedingungen beantwortet SlowAutomatics unter mail@bottermann-noga.com."
      ] }
    ]
  };
})();
