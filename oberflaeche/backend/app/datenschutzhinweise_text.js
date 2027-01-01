/* Publisher · Datenschutzhinweise: der Text (docs/OBERFLAECHE.md › Datenschutzhinweise).
 *
 * Nur Daten, in derselben Form wie app/nutzungsbedingungen_text.js:
 * {fassung, stand (ISO-Datum), hinweis, abschnitte: [{id, titel, inhalt: [Absatz | {liste: [Punkt]}]}]}.
 * Die Seite „datenschutzhinweise“ (seiten/nutzungsbedingungen.js) und das Fenster der Einrichtung
 * (seiten/werkstatt.js) zeichnen daraus Kopf, Inhaltsverzeichnis und Abschnitte.
 *
 * Fassung 1 (Stand 2. 1. 2027). SlowAutomatics gibt den Text vor jeder Fassung frei (AGENTS.md). Er liegt nur auf
 * Deutsch vor. In der Einrichtung bestätigt man, ihn gelesen zu haben (eine Information, keine Einwilligung); `stand` zählt für STAND_RECHTSTEXTE in
 * src/werkstatt.rs: Das spätere Datum beider Texte gilt, und der Test stand_der_rechtstexte prüft es.
 * Sätze haben höchstens 25 Wörter, Aufzählungen stehen als Liste, Wege heißen wie in navigation.js.
 *
 * Jede Aussage ist am Code geprüft (Abschnitt: Stellen):
 *  2     werkstatt/src/main.rs (kein offener Port), src/updates.rs (QUELLE bei GitHub, vonSelbst),
 *        oberflaeche/gemeinsam/schriften/ (alle Schriften im Paket), keine Bibliothek für
 *        Statistik oder Fehlerberichte in Cargo.toml.
 *  3     src/werkstatt.rs (Einstellungen: sprache, anrede, name, zustimmung, datenordner; erste_website;
 *        datenordner_pruefen; werkstatt_profil_setzen), src/rechte.rs, src/system.rs (ordner_nur_fuer_mich).
 *  4     src/konfig.rs, src/schluesselbund.rs, src/protokoll.rs (400 Tage), app/rahmen.js (localStorage;
 *        app/seiten/website.js merkt dort, ob Website › Aussehen offen war),
 *        src/website/angaben.rs (Pflichtangaben in der Tabelle website, Migration 0012),
 *        src/website/rahmen.rs (E-Mail und Telefon im Fuß nur mit kontaktZeigen), src/medien/ablage.rs (Dateien
 *        neben der Datenbank), src/dokumente.rs (Word speichern nur über den Dialog des Systems),
 *        src/dokumente/oeffnen.rs (Dokumente aus dem Dialog oder vom System übergeben; Original nur auf Wunsch; Prüfsummen).
 *  5     dazu src/befehle.rs und src/betrieb.rs (ohne Website-Funktion keine Verbindung für die Website).
 *  5     wie Abschnitt 9 der Nutzungsbedingungen; „Website ansehen“: src/werkstatt.rs, src/system.rs.
 *  6     src/schaufenster/notfall.rs, src/schaufenster/hochladen.rs, cloudflare.rs; 8 (Webspace selbst leeren): webspace.rs (Schlüssel
 *        eintragen, Trennen lässt alles liegen).
 *  7     wie Abschnitte 4 und 7 der Nutzungsbedingungen; Schriften: src/website/schriften.rs.
 * Ändert sich eine dieser Stellen, wird der Text mit ihr nachgeführt (AGENTS.md › Nutzungsbedingungen mitführen). */
(function () {
  "use strict";
  P.datenschutzhinweiseText = {
    fassung: "Fassung 1",
    stand: "2027-01-02",
    abschnitte: [
      { id: "verantwortlich", titel: "1 Wer verantwortlich ist", inhalt: [
        "Diese Hinweise erklären, was mit personenbezogenen Daten geschieht, wenn du SlowAutomatics Publisher nutzt.",
        "Verantwortlich ist SlowAutomatics, ein Projekt von Florian Bottermann-Noga, Im Hufschmied 8, 45894 Gelsenkirchen, Deutschland, mail@bottermann-noga.com.",
        "Eine Datenschutzbeauftragte oder einen Datenschutzbeauftragten hat SlowAutomatics nicht bestellt; dazu ist es nicht verpflichtet.",
        "Für die Besucher deiner Websites bist du selbst verantwortlich, nicht SlowAutomatics. Mehr dazu in Abschnitt 7."
      ] },
      { id: "kurz", titel: "2 Das Wichtigste in Kürze", inhalt: [
        "Publisher läuft auf deinem Rechner. Deine Daten bleiben dort, solange du nichts veröffentlichst.",
        { liste: [
          "Du brauchst kein Konto bei SlowAutomatics und meldest dich nirgends an.",
          "Publisher sendet keine Nutzungsstatistik, keine Fehlerberichte und keine Werbung.",
          "Publisher schickt deine Texte an keinen fremden Dienst, auch an keinen Dienst mit künstlicher Intelligenz.",
          "Alle Schriften bringt Publisher mit. Es ruft dafür weder Google Fonts noch einen anderen Dienst auf.",
          "SlowAutomatics erhält über Publisher keine Daten von dir."
        ] },
        "Verbindungen nach außen baut Publisher nur für das auf, was du selbst anstößt oder einrichtest (Abschnitt 5)."
      ] },
      { id: "einrichtung", titel: "3 Was Publisher bei der Einrichtung speichert", inhalt: [
        "Bei der Einrichtung speichert Publisher auf deinem Rechner:",
        { liste: [
          "die Sprache der Oberfläche",
          "ob dich Publisher duzt oder siezt",
          "deinen Namen, nur wenn du ihn angibst",
          "dass und wann du den Nutzungsbedingungen zugestimmt hast, mit dem Stand der Texte",
          "den Ordner für deine Daten, wenn du einen eigenen wählst"
        ] },
        "Das steht in der Datei werkstatt.json im Ordner von Publisher (Abschnitt 8 der Nutzungsbedingungen), nicht auf deiner Website und nicht bei SlowAutomatics.",
        "Mit deinem Namen begrüßt dich Publisher, und deine erste Website heißt so. Veröffentlicht wird er erst, wenn du diese Website veröffentlichst.",
        "Name und Anrede änderst du unter Einstellungen › Du und Publisher, den Namen der Website unter Website › Angaben.",
        "Einen eigenen Ordner für deine Daten gibt Publisher nur für dein Benutzerkonto frei. Cloud-Ordner und Netzlaufwerke nimmt es nicht an."
      ] },
      { id: "inhalte", titel: "4 Deine Inhalte auf deinem Rechner", inhalt: [
        "Texte, Einstellungen deiner Websites und Briefe liegen in der Datenbank der jeweiligen Website, Dateien der Bibliothek daneben, in deinem Ordner für die Daten.",
        "Ein Dokument, das du öffnest, liest Publisher auf deinem Rechner. Text und Bilder übernimmt es, das Original nur, wenn du der Frage danach zustimmst. Damit es dasselbe Dokument wiedererkennt, merkt es sich eine Prüfsumme. Als Word-Dokument oder PDF speichert es nur dorthin, wo du es wählst.",
        "Dort liegen auch deine Pflichtangaben aus Website › Angaben: Name, Anschrift, E-Mail und, wenn du es angibst, Telefon.",
        "Ins Netz gehen sie nur über Seiten, die du veröffentlichst, etwa ein Impressum aus der Vorlage.",
        "E-Mail und Telefon zeigt der Fuß deiner Website nur, wenn du es unter Website › Aussehen › Fuß einschaltest.",
        "Die Datenbank ist nicht verschlüsselt. Verschlüssele deshalb dein Laufwerk, etwa mit BitLocker, FileVault oder LUKS.",
        "Passwörter und Schlüssel liegen im Schlüsselbund des Systems unter „SlowAutomatics Publisher“.",
        "Ansichten, zuletzt geöffnete Texte, den Suchverlauf und ob du Website › Aussehen schon geöffnet hast, merkt sich die Oberfläche im Speicher der Web-Engine.",
        "Das Protokoll unter Einstellungen › Über Publisher hält wichtige Vorgänge fest. Einträge verfallen nach 400 Tagen.",
        "Wer dein Benutzerkonto auf dem Rechner nutzen kann, kann auch deine Daten lesen."
      ] },
      { id: "verbindungen", titel: "5 Verbindungen nach außen", inhalt: [
        "Publisher selbst baut nur diese Verbindungen auf, die zur Website nur bei eingeschalteter Website-Funktion:",
        { liste: [
          "SFTP zu deinem Webspace, wenn du ihn einrichtest, veröffentlichst, Briefe abholst oder abgleichst und für die Notfallsicherung",
          "HTTPS und HTTP zur Adresse deiner Website, um den Web-Ordner zu finden und um Website und Briefkasten zu prüfen",
          "HTTPS zu Cloudflare (api.cloudflare.com), nur wenn du Cloudflare Pages statt eines Webspace gewählt hast: beim Verbinden und Übertragen",
          "HTTPS zu GitHub für Updates: kurz nach dem Start, danach täglich, beim Klick auf „Jetzt prüfen“ und beim Laden eines Updates",
          "Einbettungen von YouTube, Vimeo, Spotify oder Bandcamp in der Vorschau, erst nach deinem Klick"
        ] },
        "„Website ansehen“ öffnet deine Website im Browser deines Systems. Diese Verbindung baut der Browser auf, nach seinen eigenen Einstellungen.",
        "Die Gegenstelle sieht dabei deine IP-Adresse und den Zeitpunkt. Für deinen Hoster, Cloudflare, GitHub und die Anbieter von Einbettungen gelten deren eigene Datenschutzhinweise.",
        "GitHub gehört zu Microsoft und verarbeitet Daten auch in den USA. Bei der Suche nach Updates sieht GitHub zusätzlich die Fassung von Publisher, mehr sendet Publisher nicht.",
        "Publisher fragt GitHub erst, wenn du den Nutzungsbedingungen zugestimmt hast. Der Zweck ist, dass du neue Fassungen und behobene Sicherheitslücken nicht verpasst.",
        "Die Suche schaltest du unter Einstellungen › Updates aus. Dann fragt Publisher nur noch, wenn du auf „Jetzt prüfen“ klickst.",
        "Dort kannst du unter „Erweitert“ auch eine eigene Quelle eintragen. Dann fragt Publisher nur diese und nicht GitHub.",
        "Auch die Installationspakete liegen bei GitHub. Lädst du eines herunter, sieht GitHub deine IP-Adresse.",
        "Unter Linux installiert die Paketverwaltung deines Systems das Update. Sie kann dabei ihre eigenen Quellen abrufen. Dein Passwort fragt das System ab, Publisher sieht es nicht.",
        "Unter Windows lädt das Installationsprogramm WebView2 bei Microsoft, wenn es fehlt. Was System und Web-Engine sonst übertragen, regelt Publisher nicht."
      ] },
      { id: "webspace", titel: "6 Dein Webspace", inhalt: [
        "Was du veröffentlichst, überträgt Publisher auf deinen Webspace. Den Vertrag mit dem Hoster schließt du selbst.",
        "Die Notfallsicherung liegt verschlüsselt im Ordner publisher/ auf deinem Webspace. Lesen kann sie nur, wer deinen Wiederherstellungsschlüssel hat.",
        "Weder dein Hoster noch SlowAutomatics kann sie ohne diesen Schlüssel öffnen.",
        "Was dein Hoster protokolliert, etwa Zugriffe auf deine Website, bestimmt dein Hoster.",
        "Wählst du Cloudflare Pages, überträgt Publisher die veröffentlichte Website dorthin, dazu Konto-ID, Projekt und API-Token zur Anmeldung und die Fassung von Publisher.",
        "Cloudflare hat seinen Sitz in den USA und liefert deine Website aus Rechenzentren in vielen Ländern aus. Den Vertrag, auch zur Auftragsverarbeitung, schließt du selbst.",
        "Seine früheren Veröffentlichungen löscht Publisher dort nach jedem gelungenen Übertragen."
      ] },
      { id: "besucher", titel: "7 Besucher deiner Websites", inhalt: [
        "Gegenüber den Besuchern deiner Websites bist du verantwortlich. Sie informierst du in deiner eigenen Datenschutzerklärung.",
        "Websites aus Publisher binden ab Werk keine fremden Quellen ein. Einbettungen laden erst nach einem Klick des Besuchers.",
        "Auch die Schriften liegen auf deinem Webspace oder bei Cloudflare Pages. Der Browser der Besucher sendet dafür keine IP-Adresse an Google oder andere Anbieter.",
        "Bei Cloudflare Pages sieht Cloudflare die Aufrufe deiner Besucher samt IP-Adresse. Nenne Cloudflare dann in deiner Datenschutzerklärung.",
        "Das Kontaktformular verschlüsselt jeden Brief sofort auf deinem Webspace. Publisher holt ihn ab und löscht ihn dort.",
        "Danach liegt der Brief unverschlüsselt in der Datenbank deiner Website, bis du ihn löschst.",
        "Was genau ein Brief enthält, steht in Abschnitt 7 der Nutzungsbedingungen."
      ] },
      { id: "rechte", titel: "8 Deine Rechte", inhalt: [
        "Die Daten in Publisher liegen nur bei dir. Du siehst, änderst und löschst sie selbst, ohne Anfrage bei SlowAutomatics.",
        "Alles löschen: den Ordner von Publisher, einen eigenen Ordner für deine Daten und im Schlüsselbund die Einträge „SlowAutomatics Publisher“.",
        "Auf deinem Webspace löschst du selbst: die Website, den Ordner publisher/ und in .ssh/authorized_keys die Zeile „slowautomatics-publisher“. Bei Cloudflare löschst du Projekt und API-Token.",
        "Schreibst du SlowAutomatics eine E-Mail, etwa mit einer Frage, verwendet es Adresse und Nachricht nur für die Antwort.",
        "Rechtsgrundlage ist Art. 6 Abs. 1 lit. b DSGVO, sonst lit. f. SlowAutomatics löscht die E-Mail, wenn die Sache erledigt ist und keine Aufbewahrungspflicht besteht.",
        "Dafür hast du die Rechte auf Auskunft, Berichtigung, Löschung, Einschränkung, Datenübertragbarkeit und Widerspruch nach Art. 15 bis 21 DSGVO.",
        "Du kannst dich bei einer Aufsichtsbehörde für den Datenschutz beschweren, zum Beispiel bei der an deinem Wohnort."
      ] },
      { id: "zustimmung", titel: "9 Zustimmung bei der Einrichtung", inhalt: [
        "Bei der Einrichtung stimmst du den Nutzungsbedingungen zu und bestätigst, diese Hinweise gelesen zu haben.",
        "Die Hinweise sind eine Information. Eine Einwilligung in eine Verarbeitung durch SlowAutomatics ist das nicht, denn es gibt keine.",
        "Publisher speichert nur, wann du zugestimmt hast und welchen Stand die Texte hatten (Abschnitt 3).",
        "Ändert sich einer der beiden Texte mit einem Update, fragt Publisher beim nächsten Start erneut."
      ] },
      { id: "aenderungen", titel: "10 Änderungen", inhalt: [
        "Diese Hinweise beschreiben die Fassung von Publisher, zu der sie gehören. Ändert sich eine Funktion, passt SlowAutomatics den Text mit der nächsten Fassung an.",
        "Den Text der installierten Fassung findest du unter Einstellungen › Über Publisher, mit Datum im Kopf."
      ] }
    ]
  };
})();
