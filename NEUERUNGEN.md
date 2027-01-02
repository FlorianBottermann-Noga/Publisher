# Neuerungen

Je Fassung ein Abschnitt `## <fassung>`; was noch keine Nummer hat, sammelt `## Nächste Fassung`
(`werkzeuge/fassung.py` macht daraus die neue Nummer). Die Veröffentlichung übernimmt den Abschnitt der neuen
Fassung in das Update-Paket; Publisher zeigt ihn unter Einstellungen › Updates.
Schlicht halten: kurze Zeilen mit „- “, ohne weitere Auszeichnung.

## 1.7.0

- Im Drucklayout stehen alle Seiten untereinander, mit einem Abstand dazwischen. Du rollst wie in Word durch das ganze Dokument; die Knöpfe zum Blättern unten sind weg, „Seite 2 von 5“ zählt beim Rollen mit.
- Enter am Anfang einer Überschrift schiebt sie nach unten, Zeile für Zeile bis auf die nächste Seite. Sie bleibt eine Überschrift; bisher wurde sie zu normalem Text.
- Die Rücktaste nimmt leere Zeilen und Seitenumbrüche vor einem Absatz wieder weg, ohne ihn zu verändern, und Entf ebenso die dahinter. Enter mitten in einer Überschrift macht daraus zwei.
- Strg+Enter beginnt eine neue Seite an der Schreibmarke. Auf Seiten der Website legt es wie bisher einen Absatz darunter an.
- Bild auf und Bild ab nehmen die Schreibmarke mit, auch durch Tabellen und Bilder. Strg und das Mausrad ändern den Zoom.
- Geöffnete Word-Dokumente erscheinen gleich im Drucklayout, wenn du noch keine Ansicht gewählt hast.
- Leere Zeilen bleiben stehen, wenn du ein Word-Dokument öffnest (auch .doc, .odt und .rtf). Bisher fielen sie weg, und alles rückte nach oben.

## 1.6.0

- „Gestalten“ hilft jetzt auch bei Texten, die schon Überschriften haben. Bisher fand Publisher dort nichts.
- Mindestens drei kurze Abschnitte unter einer Überschrift werden zu Karten, zum Beispiel ein Team, Angebote oder Projekte. Das klappt auch in schlichtem Text, in dem sich Name und Beschreibung abwechseln.
- Sind Fragen oder nummerierte Schritte als Überschriften angelegt, werden daraus „Fragen & Antworten“ oder Schritte.
- Ein kurzer erster Absatz wird als Einleitung farbig hervorgehoben. Wie überall gilt: Häkchen weg, und er bleibt, wie er ist.

## 1.5.0

- „Gestalten“ in der Werkzeugleiste macht aus schlichtem Text einen gestalteten: Publisher findet Überschriften, Listen, Schritte, Infokästen, Zitate, Tabellen, Kennzahlen, Zeitleisten sowie Fragen und Antworten.
- Du siehst zuerst eine Vorschau und nimmst das Häkchen weg, wo etwas bleiben soll, wie es ist. „Übernehmen“ setzt alles auf einmal ein, „Rückgängig“ bringt den schlichten Text zurück.
- Jedes Wort bleibt stehen. Publisher folgt dabei festen Regeln auf deinem Rechner, ohne KI und ohne Internet.
- Fügst du einen ganzen Text in den Titel eines neuen Texts ein, wird die erste Zeile zum Titel, und der Rest steht darunter. Bisher landete alles im Titel.
- Die Wortzahl unten im Editor zählt jetzt auch Wörter in Kennzahlen, Zeitleisten, Karten und „Fragen & Antworten“.
- Strg+Z wirkt im Editor auch, wenn zuletzt ein Knopf geklickt war.
- Auch Text mit Zeichen wie „# Überschrift“, „**fett**“ oder „- Punkt“ wird so zu echten Überschriften, Formaten und Listen.

## 1.4.0

- Schreiben und Löschen im Editor reagieren jetzt sofort, auch in langen Texten. Bisher lief eine gehaltene Löschtaste noch lange nach und löschte zu viel.
- Über Absätze hinweg markieren: Zieh mit der Maus oder halte Umschalt und klicke. Löschen, Überschreiben, Fett, Kursiv, Ausrichtung und Formatvorlage gelten dann für alles Markierte; Strg+A markiert den ganzen Text.
- Kopieren, Ausschneiden und Einfügen über mehrere Absätze. Was du aus Word, LibreOffice oder dem Browser einfügst, behält Überschriften, Listen, Tabellen, Fett, Kursiv und Links. Strg+Umschalt+V fügt nur den Text ein.
- Die Pfeiltasten führen von Absatz zu Absatz, in Tabellen und bis zum Titel, ohne dass die Schreibmarke zur Seite springt. Strg+Pos1 und Strg+Ende führen an den Anfang und das Ende des Texts. Ein Klick neben den Text setzt die Schreibmarke an die nächste Stelle.
- Eine Fußnote bleibt an ihrem Wort, wenn du dahinter weiterschreibst. Ein Link endet an seinem Ende, und vor einem fetten Wort schreibst du in normaler Schrift, wie in Word.
- Vor dem Schließen fragt Publisher jetzt „Änderungen speichern?“, wenn du einen Text geändert und noch nicht gespeichert hast: „Speichern“, „Nicht speichern“ oder „Abbrechen“. Ebenso vor einem Update und beim Wechsel der Website.
- Unten rechts im Editor steht dafür „Speichern“, bis du es anklickst oder Strg+S drückst. Publisher sichert weiter nebenher, damit ein Absturz nichts kostet.

## 1.3.0

- Publisher legt beim Einschalten der Website keine Seiten mehr von selbst an. Es fragt, welche du willst: Startseite, Blog, Über mich, Kontakt, Impressum, Datenschutzerklärung und Nutzungsbedingungen. Du kannst auch ohne Seiten beginnen; Website › Seiten und die Übersicht zeigen das dann.
- Impressum, Datenschutzerklärung und Nutzungsbedingungen enthalten zuerst nur den Hinweis, was du noch redaktionell einfügen musst. Online gehen sie erst, wenn du veröffentlichst.
- Nutzungsbedingungen für deine Website: Unter Website › Angaben wählst du dafür eine Seite; der Link steht im Fuß.
- Website › Seiten: Am Ende jeder Zeile steht das Menü „⋯“ mit „Umbenennen“, „Zur Startseite machen“ und „In den Papierkorb“. Auch die Startseite lässt sich jetzt löschen, nach einer Rückfrage.
- Wartungsmodus: Ein Schalter unter Website › Angaben zeigt statt der Website einen Hinweis, auf Wunsch mit deinem eigenen Satz. Er wirkt sofort. Impressum, Datenschutzerklärung und Nutzungsbedingungen bleiben erreichbar.
- Publisher öffnet jetzt auch ältere Word-Dokumente (.doc ab Word 97), Dokumente von LibreOffice (.odt) und .rtf. „Dokument öffnen …“ steht im Editor unter „Mehr“ (⋯).
- Linux: Publisher lässt sich als Standardprogramm für Word-Dokumente wählen. Klicke in der Dateiverwaltung mit der rechten Maustaste auf die Datei, dann auf „Öffnen mit …“ und „Publisher“. Das Dokument öffnet sich im Editor.
- Nach dem Öffnen fragt Publisher, ob auch das Original in die Bibliothek soll. Die Datei selbst bleibt unverändert. Öffnest du dieselbe Datei noch einmal, kommt der Text, den es dazu schon gibt.
- Bilder aus Word-Dokumenten, die bisher manchmal fehlten, kommen jetzt mit.
- Updates mit einem Klick: Gibt es eine neue Fassung, steht unten in der Seitenleiste „Update … installieren“. Publisher lädt, prüft und installiert sie dann gleich. Unter Linux fragt das System nach deinem Passwort, und Publisher startet von selbst neu; der Befehl für das Terminal ist nicht mehr nötig. Unter macOS führt der Klick zur Anleitung.
- Die Werkzeugleiste im Editor räumte sich manchmal leer, wenn ein Menü offen war. Das ist behoben.
- Nutzungsbedingungen und Datenschutzhinweise (Stand 2. 1. 2027) nennen die neuen Formate, die Frage nach dem Original und das Installieren der Updates. Publisher fragt deshalb beim nächsten Start noch einmal nach deiner Zustimmung.

## 1.2.0

- Publisher ist jetzt Open Source und steht unter der GNU General Public License, Version 3. Jeder darf es kostenlos nutzen, ändern und weitergeben, auch beruflich. Für deine Texte und deine Website gilt die GPL nicht.
- Neu: Cloudflare Pages statt eines Webspace. Unter Website › Webspace wählst du, wohin deine Website geht, und gibst Konto-ID, Projekt und ein API-Token ein. Danach überträgt „Veröffentlichen“ jede Änderung von selbst, wie bisher schon auf einen Webspace mit SFTP.
- Bei Cloudflare Pages gibt es kein Kontaktformular, kein Passwort für die ganze Website, keine Notfallsicherung und keinen Abgleich. Einzelne Beiträge und Seiten lassen sich auch dort mit einem Passwort verschlüsseln.
- Nutzungsbedingungen und Datenschutzhinweise (Stand 1. 1. 2027) nennen die neue Lizenz und Cloudflare Pages. Publisher fragt deshalb beim nächsten Start noch einmal nach deiner Zustimmung.
- Unter Linux kommt die Bibliothek zbus in einer neuen Fassung mit, weil sie eine Sicherheitslücke behebt (RUSTSEC-2026-0752). Publisher war davon nicht betroffen.

## 1.1.0

- Neue Schriften für deine Website: Unter Website › Aussehen › Farben und Schrift stehen sieben fertige Paare, von „Modern“ bis „Buch“. Jede Kachel zeigt ihre Schriften, wie sie aussehen.
- Überschriften und Text stellst du auch einzeln ein, aus 23 Schriften wie Inter, Figtree, Literata, Fraunces und Playfair. Der Editor und die Vorschau zeigen deine Wahl sofort.
- Alle Schriften liegen bei Publisher und auf deinem Webspace. Weder Publisher noch deine Besucher rufen dafür Google Fonts oder einen anderen fremden Server auf.
- Hattest du schon „Klassisch“, „Modern“ oder „Buch“ gewählt, bleibt deine Website bei diesen Schriften.
- Nutzungsbedingungen und Datenschutzhinweise (Stand 30. 12. 2026) nennen die neuen Schriften und ihre Lizenz. Publisher fragt deshalb beim nächsten Start noch einmal nach deiner Zustimmung.
- Die Vorlage für deine Datenschutzerklärung sagt jetzt auch, dass die Schriften auf dem Server der Website liegen. Eine Seite, die du schon angelegt hast, ändert sich nicht.
- Unter Linux behebt eine neue Fassung der Bibliothek zbus eine Sicherheitslücke (RUSTSEC-2026-0740): Ein anderes Programm konnte Publisher vom Schlüsselbund abschneiden oder viel Arbeitsspeicher belegen.
- macOS und Linux: Lässt sich die Zwischenablage nach dem Kopieren des Wiederherstellungsschlüssels nicht gleich leeren, versucht Publisher es weiter, bis es geklappt hat. Bisher blieb der Schlüssel dann liegen.
- Die Lizenz sagt deutlicher, dass kommerzielle Nutzung denkbar ist, aber vorher eine ausdrückliche Anfrage und Einwilligung braucht. Der Lizenztext selbst ist unverändert.
- Lizenz, Nutzungsbedingungen und Datenschutzhinweise nennen jetzt die vollständigen Kontaktdaten des Anbieters.

## 1.0.2

- Ein Tippfehler in den Neuerungen zu 1.0.1 ist behoben. Sonst ist Publisher unverändert.

## 1.0.1

- Publisher sucht jetzt von selbst nach Updates: kurz nach dem Start und dann einmal am Tag, bei GitHub. Gibt es eine neue Fassung, steht unten in der Seitenleiste „Publisher … ist da“.
- Laden und installieren musst du weiter selbst anstoßen. Publisher nimmt nur an, was SlowAutomatics signiert hat, und nie eine ältere Fassung.
- Unter Einstellungen › Updates schaltest du die Suche aus oder trägst unter „Erweitert“ eine eigene Quelle ein.
- Nutzungsbedingungen und Datenschutzhinweise (Stand 29. 12. 2026) beschreiben die Suche nach Updates bei GitHub. Publisher fragt deshalb beim nächsten Start noch einmal nach deiner Zustimmung; vorher fragt es GitHub nicht.
- 1.0.1 ist die erste veröffentlichte Fassung. Was Publisher alles kann, steht in NEUERUNGEN.md unter 1.0.0.

## 1.0.0

- Publisher ist ein Programm auf deinem Rechner, für Windows, macOS und Linux. Einen Server, ein Konto und eine Anmeldung brauchst du nicht.
- Publisher beginnt als Schreibwerkstatt: schreiben, gestalten, drucken und als Word oder PDF speichern. Ohne Website bleiben deine Texte auf deinem Rechner.
- Die eigene Website schaltest du dazu, wenn du sie willst. Publisher baut sie aus einfachen Dateien und überträgt sie auf deinen Webspace.
- Was du siehst, bekommst du: Seitenansicht, Druck und PDF zeigen dieselben Zeilen auf denselben Seiten. Das Word-Dokument hat dieselbe Schrift, dieselben Größen und dieselben Ränder.
- Der Editor hat eine einzige, ruhige Werkzeugleiste. Was selten gebraucht wird, steht unter „Mehr“ (⋯). Die Tastenkürzel sind die von Word.
- „Einfügen“ zeigt alle Bausteine, Abschnitte und Vorlagen in einer Galerie. Tippst du „/“ am Zeilenanfang, erscheint eine kurze Liste, die beim Schreiben filtert.
- Seiten der Website schreibst du dort, wo sie stehen: Aufmacher, Karten, Stimmen, Angebote und alle anderen Abschnitte sehen im Editor aus wie auf der Website.
- „Vorschau“ zeigt eine Seite als Handy, Tablet oder Computer und lädt nach jedem Speichern neu.
- Sechs Themes: Sentimental, Linie, Satz, Fluss, Atelier und Portfolio. Schrift, Farben, Ecken, Knöpfe und Abstände passt du per Klick an.
- Website › Seiten zeigt alle Seiten in der Reihenfolge des Menüs. „Neue Seite“ fragt nur nach Titel und Vorlage.
- „Veröffentlichen“ oben rechts nennt, was sich ändert und was noch fehlt. Ein Klick bringt alles auf die Website.
- Verschlüsselte Beiträge: Erst der Browser des Besuchers öffnet sie mit dem Passwort. Auf dem Webspace liegt nichts davon lesbar.
- Der Briefkasten nimmt Nachrichten aus dem Kontaktformular verschlüsselt an. Nur dein Publisher kann die Briefe öffnen.
- Die Website setzt keine Cookies und lädt nichts von fremden Servern. Eingebettete Videos laden erst nach einem Klick.
- Sicherungen entstehen täglich, verschlüsselt und signiert. Lesen kann sie nur, wer deinen Wiederherstellungsschlüssel hat.
- Publisher steht unter der PolyForm Noncommercial License 1.0.0: kostenlos für nicht kommerzielle Zwecke, für Schulen, gemeinnützige Organisationen, Behörden und die öffentliche Verwaltung. Kommerziell nur mit schriftlicher Erlaubnis.
- Schreiben: Ein neuer Text öffnet sich sofort und zeigt nur Titel und Absatz. Beide Seitenleisten sind anfangs zu; der Editor merkt sich auf diesem Gerät, was du öffnest.
- Schreiben: Formatvorlagen, Ausrichtung, Listen, Tabellen, Fußnoten, Links, Bilder und Spalten stehen in der Leiste oder unter „Einfügen“. Auf dem Handy steht die Leiste unten.
- Schreiben: Jeder Baustein hat links einen Griff mit einem Menü: Absatz darunter, nach oben, nach unten, duplizieren, löschen. „Rückgängig“ holt Gelöschtes zurück.
- Schreiben: Die Einstellungen eines Bausteins, etwa Bild links oder rechts und die Zahl der Spalten, erscheinen neben dem Blatt, solange du darin arbeitest.
- Schreiben: Der Lesemodus zeigt nur den Text, mit Lesezeit, wählbarer Schriftgröße und Seitenfarbe. Esc führt zurück.
- Drucklayout: Publisher bricht den Text Zeile für Zeile um. Überschriften bleiben beim folgenden Absatz, Bilder und Tabellenzeilen werden nicht geteilt. Format, Ränder und Seitenzahlen stellst du unter „Seite einrichten“ ein.
- Bilder in Texten stehen in ihrer natürlichen Größe, höchstens so breit wie der Text. Bildunterschrift und Quelle sind freiwillig: Leer nehmen sie im Blatt, im Druck und im Word-Dokument keinen Platz.
- Drucken und PDF: Strg+P druckt, „Exportieren“ speichert als PDF oder Word. Unter macOS speicherst du das PDF im Druckdialog über „Als PDF speichern“.
- Word öffnen: Ein Word-Dokument wird ein neuer Text, mit Überschriften, Formaten, Links, Fußnoten, Listen, Tabellen und Bildern. Was nicht mitkommt, sagt Publisher dir.
- Word speichern: Listen zählen richtig weiter, Fotos stehen richtig herum, und Zitate, Infokästen und Spalten bleiben, was sie sind. Die Schrift Source Serif 4 steckt im Dokument.
- Alle Texte: Eine Zeile grenzt ein: „Alle“, „Texte“, „Seiten“, „Beiträge“ und „Kategorie“. Kategorien legst du dort in einem kleinen Fenster an, benennst sie um und führst sie zusammen.
- Papierkorb: Ein Text oder eine Datei geht ohne Rückfrage hinein, „Rückgängig“ holt sie sofort zurück. Nach 30 Tagen löscht Publisher sie endgültig.
- Bibliothek: Bilder, Dokumente und Filme liegen in Ordnern. Eine Datei darf bis 2 GB groß sein, durch Ziehen und Ablegen bis 100 MB. Beim Hochladen zählt jede Datei einzeln.
- Bibliothek: Das Fenster einer Datei zeigt Name, Beschreibung, Rechte, Ordner, Größe und Maße. „Verwendet in“ nennt die Texte, in denen ein Bild steht.
- Bilder bleiben, wie sie sind: Auf die Website geht deine Datei, nur ohne Metadaten wie Aufnahmeort und Kamera. Bring sie in der Größe mit, in der sie erscheinen soll.
- Website einschalten: Publisher legt Startseite, Blog, Über mich und Kontakt an. Schaltest du die Website wieder aus, bleiben deine Daten.
- Seiten: Die Reihenfolge änderst du durch Ziehen, mit den Pfeilen oder mit Alt und Pfeil. „Im Menü“ blendet eine Seite aus. Vorlagen gibt es für Startseite, Über mich, Team, Angebot, Projekt und Kontakt.
- Abschnitte: Hintergrund, Breite, Abstand und Ausrichtung stellst du am Abschnitt unter „Gestaltung“ ein und siehst sie sofort im Blatt.
- Aussehen: Fünf Reiter mit stehender Vorschau: Theme, Farben und Schrift, Kopf und Menü, Blog und Fuß. Die Vorschau zeigt auf Wunsch auch die dunkle Fassung.
- Angaben: Name, Adresse, Sprache, Pflichtangaben, Kontaktformular und Zugriff stehen auf einer Seite und speichern sich selbst. Impressum und Datenschutzerklärung entstehen aus einer Vorlage.
- Darstellung: Alle sechs Themes sind bei Handy, Tablet und Computer durchgesehen, mit klaren Überschriften, gleich hohen Karten und Bildern, die beim Laden nicht springen.
- Darstellung: Kleine Schrift ist in jedem Farbschema gut lesbar. Wer im System Bewegung abgeschaltet hat, sieht keine.
- Suche auf der Website: Sie steht von selbst im Menü, du kannst sie dort ausblenden.
- Beiträge planen: „Erscheint am“ veröffentlicht einen Beitrag zum gewählten Zeitpunkt von selbst, solange Publisher läuft; sonst beim nächsten Start. Bis dahin steht er nirgends auf der Website.
- Datum: Ein Beitrag trägt das Datum deiner Ortszeit, auch kurz nach Mitternacht.
- Frühere Veröffentlichung wiederherstellen: In der Übersicht wählst du einen früheren Stand. Dein Entwurf bleibt, wie er ist.
- Webspace: Drei Schritte verbinden Publisher per SFTP: Adresse und Zugang, bestätigen und anmelden, Web-Ordner. Den Web-Ordner findet Publisher selbst.
- Webspace: Mit deinem Passwort meldet sich Publisher einmal an, trägt einen eigenen Schlüssel ein und vergisst das Passwort. Den Fingerabdruck vergleichst du vorher mit der Angabe deines Hosters.
- Webspace: Übertragen wird nur über HTTPS und nur, was sich geändert hat. Danach prüft Publisher, ob der Webspace die Website richtig ausliefert.
- Webspace: Alle sechs Stunden vergleicht Publisher den Webspace mit deiner Website. Fremde Dateien kommen in die Quarantäne, Fehlendes und Verändertes überträgt es neu.
- Webspace: Die Seite zeigt nur, ob die Website online ist und was zu tun ist. Alles Weitere steht unter „Einzelheiten für Fachleute“.
- Ohne SFTP: Unter Website › Webspace lädst du die Website als Paket (ZIP) herunter, etwa für Cloudflare Pages. Das Kontaktformular funktioniert dort nicht.
- Kontaktformular: Es erscheint erst, wenn eine Probe angekommen ist. Statt eines Rätselbilds rechnet der Browser des Besuchers kurz. Auf Wunsch meldet eine E-Mail ohne Inhalt neue Briefe.
- Sicherung: Publisher behält die letzten zehn und dazu die neueste aus jedem der letzten zwölf Monate. Den Ordner wählst du selbst, am besten auf einer externen Festplatte.
- Notfallsicherung: Höchstens einmal am Tag legt Publisher eine verschlüsselte Sicherung auf deinen Webspace. Ist dein Rechner verloren, holst du die Website damit auf einen neuen.
- Wiederherstellen: „Auf diesen Stand zurücksetzen“ sichert zuerst den jetzigen Stand. Publisher spielt nur zurück, was es selbst signiert hat.
- Schlüssel: Passwörter und Schlüssel liegen nur im Schlüsselbund deines Systems. Kopierst du den Wiederherstellungsschlüssel, leert Publisher die Zwischenablage nach einer Minute.
- Protokoll: Jede Änderung steht im Protokoll. Eine Kette von Prüfsummen zeigt, ob jemand es nachträglich verändert hat.
- Updates: Publisher installiert nur, was SlowAutomatics signiert hat, und nie eine ältere Fassung. Laden und installieren stößt du selbst an.
- Mehrere Websites: Jede liegt in einem eigenen Ordner. Ab der zweiten wechselst du oben in der Seitenleiste.
- Im Hintergrund weiterlaufen: Auf Wunsch versteckt sich Publisher beim Schließen im Infobereich. Abgleich, Sicherungen und geplante Beiträge laufen dann weiter.
- Oberfläche: Fünf Einträge in der Seitenleiste, ein Wort je Handlung, ein Datumsformat und eigene Symbole. Selten Gebrauchtes steht unter „Erweitert“. Über einer Seite steht nur noch, wohin es zurückgeht, im Editor dahinter immer der Titel.
- Sprache: Publisher spricht Deutsch, Englisch, Französisch und Spanisch und duzt oder siezt dich.
- Hilfe: Suche und Kapitel stehen neben dem Text. Kapitel gibt es für jeden Bereich.
- Installation: Unter Windows und Linux genügt ein Befehl. Er prüft Signatur und Prüfsumme, bevor er etwas installiert, und aktualisiert Publisher später auch.
- Installation: Wie du ein Paket prüfst und installierst, steht in docs/INSTALLATION.md, was dein Webspace können muss, in docs/HOSTER.md. Lizenzen aller Bibliotheken liegen als LIZENZTEXTE.txt bei.
