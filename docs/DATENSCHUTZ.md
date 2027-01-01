# Datenschutz

Stand 1.0.0. Diese Übersicht sagt, welche personenbezogenen Daten Publisher wo, wofür und wie
lange verarbeitet. Sie ist die Grundlage für die Datenschutzerklärung deiner Website. Sie beschreibt,
was die Software tut. Sie ist keine Rechtsberatung und sagt nicht, welche Rechtsgrundlage, Frist oder
Formulierung in deinem Fall richtig ist. Die frühere Fassung für die Server-Fassungen bis 0.29
(Konten, Sitzungen, Docker) liegt im früheren, privaten Repository.

Für dich als Nutzer von Publisher gibt es dazu die Datenschutzhinweise in der App
(Einstellungen › Über Publisher › Datenschutzhinweise, Text in
`oberflaeche/backend/app/datenschutzhinweise_text.js`). In der Einrichtung bestätigst du, sie
gelesen zu haben; Publisher speichert das mit dem Stand der Texte (siehe „Einstellungen“). Diese
Übersicht geht weiter ins Einzelne und nennt den Code.

Publisher arbeitet an zwei Orten. Im Bild: die **Werkstatt** auf deinem Rechner und das
**Schaufenster** beim Hoster. Auf deinem Rechner schreibst, gestaltest und veröffentlichst du. Beim
Hoster liegt nur, was Besucher sehen sollen, dazu der Briefkasten (`briefkasten.php`) für das
Kontaktformular und ein privater Ordner `publisher/`. Publisher kennt keine Konten, keine Anmeldung
im Internet und keine Sitzungen.

Hinter jeder Aussage steht Code; die Dateien sind in Klammern genannt. Was Tests absichern, steht
unter „Geprüft“.

## Auf einen Blick

### Auf deinem Rechner

| Daten | Wo | Wofür | Wie lange |
|---|---|---|---|
| Texte, Seiten und Einstellungen der Website, mit allem, was du hineinschreibst (etwa die Pflichtangaben unter Website › Angaben: Name, Anschrift, E-Mail, auf Wunsch Telefon; ins Netz gehen sie nur über Impressum und Datenschutzerklärung, die du veröffentlichst) | `werkstatt.sqlite` im Ordner der Website | Schreiben, Veröffentlichen | bis du sie löschst, danach 30 Tage im Papierkorb; in früheren Veröffentlichungen bis zu 90 Tage länger |
| Dateien der Bibliothek als Originale, mit ihren Metadaten (etwa Aufnahmeort eines Fotos) | `dateien/` im Ordner der Website | Ablage, Quelle der Bilder | bis du sie löschst, danach 30 Tage im Papierkorb |
| Bilder der Website, ohne Metadaten | `oeffentlich/` und `ausgabe/` im Ordner der Website | Veröffentlichen | solange die aktuelle Veröffentlichung sie zeigt |
| Briefe: Name, E-Mail-Adresse, Betreff, Nachricht, Einwilligung, Seite, Sprache, Empfangszeit | `werkstatt.sqlite` | Lesen und Antworten | bis du sie im Briefkasten löschst; keine Frist |
| Protokoll: Zeit, Befehl, Ergebnis, Kennung des Objekts, nie Inhalte | `werkstatt.sqlite` | Nachvollziehen, was geschah | 400 Tage |
| Zugang zum Webspace: Rechnername, Port, Benutzername, Pfade, Host-Schlüssel | `werkstatt.sqlite` | Veröffentlichen, Abholen, Abgleich | bis „Webspace trennen“ |
| Zugang zu Cloudflare Pages, wenn du es statt eines Webspace nimmst: Konto-ID, Projekt, Adressen, Kennungen der eigenen Veröffentlichungen | `werkstatt.sqlite` | Veröffentlichen | bis „Cloudflare trennen“ |
| Adresse für die Benachrichtigung (deine E-Mail-Adresse) | `werkstatt.sqlite` | Hinweis auf neue Briefe | bis du das Feld leerst |
| Passwörter und Schlüssel (SFTP, SSH, API-Token für Cloudflare, Briefkasten, verschlüsselte Beiträge, Quelle der Updates) | Schlüsselbund des Systems | Anmelden, Entschlüsseln, Signieren | solange Publisher sie braucht |
| `werkstatt.json`: dein Name (freiwillig), Anrede, Sprache, Zustimmung zu den Rechtstexten (Stand und Zeit), Ordner für die Daten (wenn gewählt), Ordner für Sicherungen, ob Publisher von selbst nach Updates sucht, eine eigene Quelle der Updates mit Benutzername, öffentlicher Empfänger der Sicherungen | Ordner der Werkstatt | Einstellungen für alle Websites, Begrüßung, Nachweis der Zustimmung | bis du sie änderst; die Zustimmung, bis du einem neueren Stand zustimmst |
| Sicherungen: Datenbank, Dateien und Schlüssel der Website, verschlüsselt | `sicherungen/` oder dein Ordner für Sicherungen | Wiederherstellen | Vorgabe: die zehn neuesten, dazu je Monat eine für zwölf Monate |
| Entfernte Websites mit allem darin | `entfernt/` im Ordner der Werkstatt | Rückgängig machen | bis du den Ordner selbst löschst |
| Programmprotokoll: Warnungen und Fehler, mit `PUBLISHER_LOG=info` auch Rechnername des Webspace, Pfade, Dateinamen von Briefen | Standardausgabe des Programms | Fehlersuche | keine Datei; siehe „Programmprotokoll“ |
| Ansichten der Oberfläche, die fünf zuletzt geöffneten Texte (Kennung und Titel), Sprache und Anrede (vor der Einrichtung) | Speicher der Webansicht | Bedienung | bis sie überschrieben werden oder du die Website entfernst |

### Beim Hoster

| Daten | Wo | Wofür | Wie lange |
|---|---|---|---|
| Die veröffentlichte Website | Web-Ordner | Website | bis zum nächsten Veröffentlichen |
| Briefe, verschlüsselt | `publisher/eingang/` | Zustellung an Publisher | bis Publisher sie abholt (alle 30 Minuten, solange Publisher läuft) |
| Bremse: Tagessalz, 16 Bit eines HMAC aus Absenderadresse und Salz, Zähler, Tag einer Abweisung durch die Tagesgrenze | `publisher/bremse/` | Schutz vor Massenpost | eine Stunde bzw. ein Tag, der Tag der Tagesgrenze höchstens 31 Tage; aufgeräumt bei jeder Anfrage und beim Abholen |
| Briefe, die sich nicht öffnen ließen | `publisher/quarantaene/eingang/` | Untersuchen | bis du sie löschst; ist die Quarantäne voll (2 000 Einträge oder 20 MiB), löscht Publisher neue gleich |
| Notfallsicherungen, verschlüsselt | `publisher/sicherung/` | Wiederherstellen | die drei neuesten |
| Adresse für die Benachrichtigung | in `briefkasten.php`, erst nach einer gelungenen Probe | E-Mail an dich | bis zum nächsten Veröffentlichen ohne Adresse |
| Benutzername und Passwort-Hash für die ganze Website | `publisher/.htpasswd` | Zugriff schützen | solange die Website ein Passwort hat |
| Zugriffsprotokolle: IP-Adresse, Zeit, Adresse, Browser | beim Hoster | Sache des Hosters | Sache des Hosters |

### Im Browser der Besucher

| Daten | Wo | Wofür | Wie lange |
|---|---|---|---|
| Schlüssel eines verschlüsselten Beitrags (nicht das Passwort) | `sessionStorage` des Tabs | Neuladen ohne Passwort | bis der Tab geschlossen wird |

Sonst nichts: keine Cookies, kein `localStorage`, keine Zählpixel, keine Inhalte Dritter vor einem
Klick.

## Im Einzelnen

### Auf deinem Rechner

#### Wo alles liegt

Der Ordner der Werkstatt liegt unter Windows in `%LOCALAPPDATA%\Publisher\`, unter macOS in
`~/Library/Application Support/Publisher/`, unter Linux in `~/.local/share/publisher/`
(`werkstatt/src/main.rs`, `oeffnen`). Darin hat jede Website einen Ordner `websites/<kennung>/` mit
`werkstatt.sqlite`, `dateien/`, `oeffentlich/`, `ausgabe/` und `sicherungen/` (`src/werkstatt.rs`,
`src/medien/ablage.rs`, `src/statik.rs`). Hast du in der Einrichtung einen eigenen Ordner für die
Daten gewählt, liegen `websites/` und `entfernt/` dort. Einen Ordner, den Publisher als Ordner eines
Cloud-Dienstes oder (unter Windows) als Netzlaufwerk erkennt, lehnt es ab, damit die Daten auf diesem
Rechner bleiben. Den gewählten Ordner gibt es nur deinem Benutzerkonto frei (docs/SICHERHEIT.md › 10).

Publisher verschlüsselt diese Ordner nicht. Wer den Rechner oder deine Anmeldung hat, kann alles
darin lesen. Schalte die Laufwerksverschlüsselung des Systems ein (docs/SICHERHEIT.md › 10).

#### Inhalte

Texte, Seiten, Einordnung und die Einstellungen der Website stehen in `werkstatt.sqlite`. Ein Text
behält seine früheren Stände (Revisionen) und seinen Verlauf, solange es ihn gibt; beides
verschwindet mit dem endgültigen Löschen. Ohne Konten kennt ein Text keine Person: Er hat keinen
Autor, und auch der Feed nennt keinen (`src/inhalte.rs`).

Ein gelöschter Text kommt in den Papierkorb (unten in der Seitenleiste), ebenso eine Seite der
Website: Auch sie ist ein Text. Nach 30 Tagen löscht Publisher ihn endgültig
(`src/inhalte/papierkorb.rs`). Früher geht es dort von Hand.

Jede Veröffentlichung hält ihren Stand in der Datenbank fest. Die aktuelle und die vorige bleiben
immer; ältere löscht Publisher 90 Tage, nachdem sie abgelöst wurden (`src/website/aufraeumen.rs`).
Ein gelöschter Text steckt so lange noch in diesen Ständen. Von der erzeugten Website bleiben nur
der aktuelle und der zuletzt hochgeladene Ordner in `ausgabe/` (`src/statik.rs`).

#### Bibliothek

Die Bibliothek bewahrt jede Datei so auf, wie du sie hochlädst, als Original in `dateien/`. Fotos
behalten dort ihre Metadaten, etwa Aufnahmeort, Kamera oder Seriennummer. Das Original verlässt den
Rechner nur in Sicherungen und Notfallsicherungen.

Auf die Website kommt von einem Bild nur eine Kopie ohne Metadaten: kein EXIF, kein XMP, kein IPTC,
keine Kommentare, keine Textchunks, nichts hinter dem Bildende. Es bleiben das Farbprofil und, wenn
nötig, die Ausrichtung (`src/medien/metadaten.rs`). Dasselbe gilt für Logo und Favicon. Andere
Dateiarten der Bibliothek (PDF, Dokumente, Audio) veröffentlicht Publisher nicht (`src/medien.rs`).
Die Kopien liegen in `oeffentlich/`; was die aktuelle Veröffentlichung nicht mehr zeigt, löscht das
Aufräumen (`src/website/aufraeumen.rs`).

Eine gelöschte Datei kommt in denselben Papierkorb wie ein Text und wird nach 30 Tagen endgültig
gelöscht (`src/medien.rs`).

#### Briefe

Publisher holt die Briefe vom Webspace ab (siehe „Abholen“) und legt sie in `werkstatt.sqlite` ab:
Name, E-Mail-Adresse, Betreff (wenn das Formular danach fragt), Nachricht, Einwilligung (wenn das
Formular danach fragt), die Seite mit dem Formular, ihre Sprache, die Empfangszeit des Servers, die
Abholzeit und ob du den Brief gelesen hast (`migrationen/0003_webspace.sql`, Tabelle `briefe`).
Keine IP-Adresse, kein Browser, kein Gerät.

Du liest die Briefe unter Briefkasten. Publisher selbst sendet keine E-Mail; du antwortest aus
deinem E-Mail-Programm. „Adresse kopieren“ legt die Adresse in die Zwischenablage des Systems.

Ein Brief bleibt, bis du ihn löschst. Eine automatische Frist gibt es nicht. Beim Löschen
überschreibt die Datenbank die frei gewordenen Stellen (`secure_delete`, `src/db.rs`). Sicherungen
von vorher enthalten den Brief aber noch (siehe „Sicherungen“).

Die Probe-Nachricht, mit der Publisher den Briefkasten prüft, wird abgeholt und nicht gespeichert
(`src/schaufenster/abholen.rs`).

#### Protokoll

Einstellungen › Über Publisher › Protokoll zeigt, was Publisher wann getan hat: jeden ändernden Befehl und
was Publisher im Hintergrund selbst tut. Ein Eintrag enthält Zeit, Art, Namen des Befehls, die
Kennung des betroffenen Objekts (eine UUID), Ergebnis, einen Fehlercode und die Kennung der Anfrage
(`src/protokoll.rs`). Titel, Texte, Dateinamen, Namen und Passwörter stehen nie darin. Lesende
Befehle werden nicht protokolliert.

Die Einträge bilden eine Kette mit SHA-256. Nach 400 Tagen löscht die Hintergrundrunde einen
Eintrag vom Anfang der Kette her; die Kette bleibt prüfbar (`protokoll::aufbewahren`). Früher löschen
lässt die Datenbank nicht zu.

#### Programmprotokoll

Für die Fehlersuche schreibt Publisher Meldungen auf die Standardausgabe
(`werkstatt/src/main.rs`, `tracing_subscriber`). Das ausgelieferte Programm schreibt nur Warnungen
und Fehler; erst mit der Umgebungsvariablen `PUBLISHER_LOG=info` auch den Ablauf. Dann können
darin Rechnername und Port des Webspace, Fingerabdrücke von Host-Schlüsseln, Pfade auf dem Webspace
und die Dateinamen von Briefen stehen, nie ihr Inhalt. Publisher schreibt diese Meldungen in keine
Datei. Unter Windows hat das Programm
kein Konsolenfenster; die Meldungen gehen verloren. Unter macOS und Linux erscheinen sie im
Terminal, wenn du Publisher von dort startest. Sonst kann das System die Ausgabe in sein eigenes
Protokoll übernehmen.

#### Einstellungen

`werkstatt.json` im Ordner der Werkstatt enthält die Sprache der Oberfläche, die Anrede (du oder
Sie), deinen Namen, wenn du ihn in der Einrichtung oder unter Einstellungen › Du und Publisher
angibst, die Zustimmung zu den Nutzungsbedingungen mit dem Stand der Rechtstexte und dem Zeitpunkt
(`zustimmung`), den Ordner für die Daten, wenn du einen gewählt hast, die zuletzt geöffnete
Website, den öffentlichen Empfänger der Sicherungen, den Ordner für Sicherungen, die Quelle der
Updates mit Benutzername, ob Publisher im Hintergrund weiterläuft, und eine feste Kennung der
Werkstatt. Kein Geheimnis (`src/werkstatt.rs`). Mit deinem Namen begrüßt dich Publisher, und deine
erste Website heißt so (`erste_website`). Ins Netz geht er erst, wenn du diese Website
veröffentlichst; ihren Namen änderst du unter Website › Angaben. `werkstatt.json` bleibt im
Ordner der Werkstatt, auch wenn deine Websites in einem gewählten Ordner für die Daten liegen.

Vor der Einrichtung merkt sich die Oberfläche die gewählte Sprache und Anrede im Speicher ihrer
Webansicht (`publisher.sprache`, `publisher.anrede`); danach gelten die Werte aus `werkstatt.json`.

Die Oberfläche merkt sich im Speicher ihrer Webansicht, wie du sie eingerichtet hast (Ansichten,
Einstellungen des Editors, offene Bereiche der Seitenleiste), und die fünf zuletzt geöffneten Texte
mit Kennung und Titel (`oberflaeche/backend/app/rahmen.js`). Dieser Speicher liegt auf deinem
Rechner und geht nirgends hin. Entfernst du eine Website, vergisst die Oberfläche, was sie für diese
Website gemerkt hat (`P.vergessen`).

#### Geöffnete Dokumente

Öffnest du ein Dokument (Word, LibreOffice, RTF), liest Publisher es auf deinem Rechner. Text und Bilder
kommen in die Website, das Original nur, wenn du der Frage danach zustimmst. Damit Publisher dasselbe
Dokument wiedererkennt, merkt es sich je Website eine Prüfsumme aus Name und Inhalt mit der Kennung des
Texts, höchstens 500 (Einstellung `dokumente.geoeffnet` in `werkstatt.sqlite`, `src/dokumente/oeffnen.rs`).
Den Pfad speichert es nicht. Öffnet unter Linux ein zweiter Start ein Dokument, steht sein Pfad für
Sekundenbruchteile in einer Datei im Ordner der Werkstatt, bis das laufende Publisher sie liest und löscht.

#### Zugang zum Webspace

Website › Webspace speichert in `werkstatt.sqlite` Rechnername, Port, Benutzername, den bestätigten
Host-Schlüssel, die Pfade von Web-Ordner und `publisher/`, die Adresse der Website und wann
Prüfungen gelangen (`migrationen/0003_webspace.sql`, Tabelle `webspace`). Kein Passwort. „Webspace
trennen“ löscht diese Zeile.

Nimmst du statt dessen Cloudflare Pages, stehen dort Konto-ID, Projekt, seine Adresse und Domains, die
Kennungen der Veröffentlichungen, die Publisher angelegt hat, und wann die Website zuletzt online ging
(`migrationen/0020_cloudflare.sql`, Tabelle `cloudflare`). Kein Token. „Cloudflare trennen“ löscht
diese Zeile und das Token im Schlüsselbund; bei Cloudflare bleiben Website und Token, bis du sie dort
löschst.

#### Schlüsselbund

Geheimnisse liegen nur im Schlüsselbund des Systems (Anmeldeinformationsverwaltung unter Windows,
Schlüsselbund unter macOS, Secret Service unter Linux), Dienst „SlowAutomatics Publisher“, Konto
`<uuid>/<name>` (`src/schluesselbund.rs`): `ssh-schluessel`, `sftp-passwort` (wenn du die Anmeldung
mit Passwort gewählt hast), `cloudflare-token` (wenn die Website zu Cloudflare Pages geht), `briefkasten-<nummer>` (öffnen die Briefe), `standschluessel` (signiert
`stand.json`), `inhalt-<kennung>` (Salz und abgeleiteter Schlüssel eines verschlüsselten Beitrags,
nie das Passwort, `src/statik/verschluesselung.rs`), `updates-passwort` und `protokoll-anker`
(Nummer und Prüfwert des zuletzt geprüften Protokolleintrags, keine Inhalte, `src/protokoll.rs`).
Für alle Websites gemeinsam liegt dort unter einem eigenen Konto je Wiederherstellungsschlüssel
`sicherung-signatur`, der Schlüssel, mit dem Publisher Sicherungen signiert; er folgt aus dem
Wiederherstellungsschlüssel und kommt in keine Sicherung (docs/SICHERUNG.md › Signatur).
Unter Windows legt Publisher die Einträge nur für diesen Rechner an; auch in einer Domäne mit
servergespeicherten Profilen wandern sie nicht auf andere Rechner. Einen alten
Briefkastenschlüssel entfernt Publisher, sobald der Eingang auf dem Webspace leer ist. Den
Schlüssel eines Beitrags, den weder Entwurf noch Veröffentlichung geschützt zeigen, entfernt das
Aufräumen.

Der Wiederherstellungsschlüssel liegt nie im Schlüsselbund. Nur sein öffentlicher Teil steht in
`werkstatt.json` (docs/SICHERUNG.md).

#### Sicherungen

Eine Sicherung enthält die Datenbank (also Texte, Briefe, Protokoll, Zugang zum Webspace), die
Dateien der Bibliothek und die Schlüssel aus dem Schlüsselbund. Die Datei ist mit age für den
Wiederherstellungsschlüssel verschlüsselt und mit einem Schlüssel signiert, der aus ihm abgeleitet
ist; zurückspielen lässt sich nur, was diese Signatur trägt. Den Schnappschuss der Datenbank, aus dem sie entsteht,
legt Publisher kurz im Ordner der Website ab und löscht ihn danach (`src/betrieb/sicherung.rs`).
Neben jeder Sicherung liegt `<id>.json` mit
Eckdaten ohne Inhalte, unverschlüsselt: Art, Status, Zeiten, Größe, Fassung, Fingerabdruck, UUID der
Website (docs/SICHERUNG.md).

Ort: `sicherungen/` im Ordner der Website oder der Ordner, den du beim Einrichten oder unter
Einstellungen › Sicherung und Schlüssel wählst. Rhythmus: täglich (fest), dazu vor jedem riskanten
Schritt. Es bleiben die neuesten zehn (fest), dazu von jedem Kalendermonat die
neueste für den laufenden und die elf Monate davor, von den Sicherungen vor einem riskanten Schritt
die neuesten drei. Alles andere löscht Publisher. Ein gelöschter Brief kann deshalb bis zu einem
Jahr in Sicherungen stehen.

#### Notfallsicherung

Ist der Webspace eingerichtet, lädt Publisher nach dem Veröffentlichen höchstens einmal in 24
Stunden eine Notfallsicherung hinauf, dazu auf Knopfdruck unter Website › Webspace. Sie ist
verschlüsselt wie jede Sicherung, enthält aber nicht die erzeugte Website. Die Originale der
Bibliothek kommen mit, solange der Schalter „Originale der Bilder und Dateien mitnehmen“ an ist (Vorgabe).
Sie liegt in `publisher/sicherung/notfall-<zeit>-<kennung>.age` mit den Rechten 0600; auf dem
Webspace bleiben die drei neuesten. Liegt `publisher/` im Web-Ordner, kommt eine Notfallsicherung
erst dorthin, wenn die Selbstprüfung bestätigt hat, dass der Ordner von außen gesperrt ist
(docs/SICHERUNG.md).

#### Entfernte Websites

Entfernst du eine Website unter Einstellungen › Du und Publisher, verschiebt Publisher ihren
Ordner nach `entfernt/<kennung>-<zeitpunkt>/`. Publisher löscht keine Website; der Ordner mit allen
Texten, Briefen und Sicherungen darin bleibt, bis du ihn selbst löschst (`src/werkstatt.rs`).

#### Was Publisher nicht speichert

- **Keine IP-Adressen, keine Geräte, keine Browserkennungen.** Was eine Anfrage über ihren Absender
  mitbringt, steht nirgends in der Datenbank.
- **Keine Inhalte im Protokoll** und nirgends die Passwörter verschlüsselter Beiträge.
- **Keine Autoren.** Texte haben keinen Verfasser.
- **Keine Nutzungsdaten.** Publisher zählt nichts und meldet nichts, auch keine Abstürze. Welche
  Verbindungen es aufnimmt, steht unter „Verbindungen nach außen“.

### Beim Hoster

#### Die Website

Die Website besteht aus fertigen Dateien. Sie setzt keine Cookies und speichert nichts im Browser
der Besucher, mit einer Ausnahme (siehe „Verschlüsselte Beiträge und geschützte Website“). Schriften,
Bilder, Stile und Skripte kommen nur von der eigenen Adresse. Die Inhaltsrichtlinie jeder Seite
erlaubt nichts anderes (`default-src 'none'`, `src/website/richtlinie.rs`); sie steht in `.htaccess`
und als `<meta>` in jeder Seite. Weitere Köpfe in `.htaccess`:
`Referrer-Policy: strict-origin-when-cross-origin`, `Permissions-Policy`, `X-Frame-Options: DENY`,
mit HTTPS auch HSTS.

Auch die Schriften, die man unter Website › Aussehen wählt, liegen bei Publisher und gehen mit der
Website auf den Webspace, nur die gewählten (`src/website/schriften.rs`). Weder Publisher
noch der Browser eines Besuchers ruft Google Fonts oder einen anderen Dienst auf.

Skripte lädt eine Seite nur, wenn sie eines braucht: für Einbettungen, für die Suche, für einen
verschlüsselten Beitrag, für das Kontaktformular und bei einem Theme mit eigenem Skript
(`src/website/darstellung.rs`). Keines davon spricht mit einem fremden Rechner.

#### Einbettungen

Videos und Musik von Bandcamp, Spotify, Vimeo und YouTube bettet Publisher mit zwei Klicks ein
(`src/inhalte/bloecke.rs`, Modul `einbettung`). Andere Anbieter nimmt Publisher nicht an. Zuerst
zeigt die Seite nur eine Fläche mit einem Hinweis und einem Link zu deiner Datenschutzerklärung. Die
Adresse des Anbieters steht nicht in der Seite; nur die Inhaltsrichtlinie nennt seinen Rechner,
damit der Rahmen später laden darf. Erst nach dem Klick auf „Inhalt von … laden“ lädt der Browser
den Rahmen des Anbieters. Dann erfährt der Anbieter, was ein Browser jeder Website mitteilt, zum
Beispiel die IP-Adresse.

| Anbieter | Adresse des Rahmens | Referrer |
|---|---|---|
| Bandcamp | `https://bandcamp.com` | keiner (`no-referrer`) |
| Spotify | `https://open.spotify.com` | keiner (`no-referrer`) |
| Vimeo | `https://player.vimeo.com`, mit `dnt=1` | nur die Adresse deiner Website ohne Pfad |
| YouTube (Google) | `https://www.youtube-nocookie.com` | nur die Adresse deiner Website ohne Pfad |

Jeder Rahmen läuft in einer Sandbox mit den Rechten, die der Anbieter braucht. Was der Anbieter nach
dem Klick speichert, etwa Cookies in seinem Rahmen, liegt außerhalb von Publisher. Im Feed erscheint
statt einer Einbettung nur ein Link.

#### Suche, Feed, Sitemap

Die Suche läuft im Browser. Sie lädt `suche.json` von der eigenen Adresse; was jemand sucht, verlässt
den Browser nicht (`src/website/darstellung/suche.rs`, `themes/suche.js`). Der Index enthält Titel,
Anriss, Datum, Kategorien, Sprache und Adresse der Texte. Ein verschlüsselter Beitrag
steht nur mit Titel, Adresse und Datum darin, die Kurzbeschreibung nur, wenn du sie zeigen lässt.
`feed.xml` und `sitemap.xml` nennen nur, was ohnehin öffentlich ist, und keinen Autor.

#### Verschlüsselte Beiträge und geschützte Website

Ein verschlüsselter Beitrag liegt verschlüsselt auf dem Webspace. Das Passwort tippt der Besucher in
ein Formular ohne Ziel; es verlässt den Browser nie. Der daraus berechnete Schlüssel bleibt bis zum
Schließen des Tabs in `sessionStorage`, damit Neuladen ohne Passwort geht (`themes/entschluesseln.js`).
Geschützte Seiten tragen `noindex` und fehlen in der Sitemap.

Hat die ganze Website ein Passwort (Website › Angaben › Zugriff), fragt der Webserver danach
(HTTP Basic), und `robots.txt` sperrt alles für Suchmaschinen. Benutzername und bcrypt-Hash liegen in
`publisher/.htpasswd`, außerhalb des Web-Ordners. Wird die Website wieder öffentlich, löscht
Publisher die Datei vom Webspace.

#### Hinweis „Publisher by SlowAutomatics“

Im Fuß jeder Seite steht ein kleiner Link auf `https://slowautomatics.com`. Er lädt nichts. Erst wer
ihn anklickt, besucht diese Seite. Der Link trägt `rel="noopener noreferrer"`: Der Browser nennt ihr
nicht, von welcher Website der Besucher kommt (`src/website/darstellung.rs`).
Du schaltest den Hinweis unter Website › Aussehen im Abschnitt „Fuß“ aus. Dort schaltest du auch E-Mail und
Telefon aus deinen Pflichtangaben im Fuß ein; ohne diesen Schalter stehen sie nicht darin.

#### Briefkasten

Das Kontaktformular schickt an `briefkasten.php` im Web-Ordner, nie an einen fremden Dienst
(`briefkasten/briefkasten.js`: ohne Cookies, ohne Zwischenspeicher). Gesendet werden die Felder des
Formulars (Name, E-Mail-Adresse, Betreff, Nachricht, Einwilligung), die Seite mit dem Formular, ihre
Sprache und die gelöste Rechenaufgabe.

Statt eines Captchas löst der Browser eine Rechenaufgabe (SHA-256). Sie besteht aus einer Zeit und
einer Zufallszahl und sagt nichts über den Besucher. Ein Feld, das Menschen nicht sehen, fängt
Programme ab.

`briefkasten.php` prüft Herkunft, Rechenaufgabe und Felder. Dann baut es den Brief: die Felder, die
Seite, die Sprache und die Empfangszeit des Servers, keine IP-Adresse. Es füllt ihn auf ein
Vielfaches von 1 KiB auf und verschlüsselt ihn sofort mit dem öffentlichen Schlüssel der Website
(libsodium, versiegelte Box). Den Klartext überschreibt es im Speicher. Auf die Platte kommt nur die
verschlüsselte Datei `publisher/eingang/<JJJJMMTT>T<hhmmss>Z-<zufall>.brief` mit den Rechten 0600.
Öffnen kann sie nur Publisher auf deinem Rechner. Das Skript setzt kein Cookie, schreibt kein eigenes
Protokoll und hat keine Funktion, die Briefe ausgibt (`briefkasten/briefkasten.php`).

Am Formular steht ein Datenschutzhinweis mit Link zur Datenschutzerklärung der Website (Website ›
Angaben). Felder und Texte sind fest, in der Sprache der Website; eine Einwilligungs-Checkbox gibt
es nicht (ab Etappe 4a). Die Vorlage der Datenschutzerklärung nennt als Rechtsgrundlage das
berechtigte Interesse, die Anfrage zu beantworten (Art. 6 Abs. 1 lit. f DSGVO, bei Anfragen zu einem
Vertrag lit. b).

#### Bremse je Absender

Damit niemand den Briefkasten flutet, nimmt er von einem Absender höchstens fünf Briefe in der
Stunde an und insgesamt höchstens 200 am Tag. Dafür nimmt er die Adresse des Absenders: IPv4 ganz,
von IPv6 die ersten 56 Bit (ein Anschluss bekommt meist ein /56). Gespeichert werden davon nur 16 Bit
eines HMAC-SHA-256 mit einem Salz aus 32 Zufallsbytes, das jeden Tag neu entsteht. Auf jeden Wert
passen rund 65 000 IPv4-Adressen:

- `publisher/bremse/salz-<JJJJMMTT>`: das Salz des Tages;
- `publisher/bremse/absender/<JJJJMMTTHH>-<4 Hexziffern>`: Zähler je Absender und Stunde;
- `publisher/bremse/tag-<JJJJMMTT>`: Zähler aller Briefe des Tages;
- `publisher/bremse/deckel-<JJJJMMTT>`: leer; der Briefkasten hat an diesem Tag wegen der
  Tagesgrenze abgewiesen. Publisher zeigt das unter Briefkasten (sieben Tage lang);
- `publisher/bremse/aufgaben/<sha256>`: schon benutzte Rechenaufgaben, 35 Minuten lang;
- `publisher/bremse/benachrichtigt`: leer, nur ihr Zeitpunkt zählt.

Bei jeder Anfrage, auch einer abgelehnten, löscht der Briefkasten Salz und Tageszähler anderer Tage,
Zähler anderer Stunden, Aufgaben, die älter als 35 Minuten sind, und Marken der Tagesgrenze nach
31 Tagen. Kommt keine Anfrage, räumt Publisher beim Abholen über SFTP auf
(`briefkasten/briefkasten.php`, `bremse_aufraeumen`; `src/schaufenster/abholen.rs`).

#### Benachrichtigung

Trägst du unter Website › Angaben › Kontaktformular eine E-Mail-Adresse ein, schickt der
Webspace bei neuer Post eine kurze E-Mail dorthin, höchstens eine je Stunde. Sie enthält einen
festen Betreff in der Sprache der Website und einen festen Satz, dass Post da ist; nichts aus dem
Brief.
Gesendet wird mit der Mailfunktion des Hosters (PHP `mail()`). Die Adresse steht in
`briefkasten.php`, aber erst, wenn eine Probe gezeigt hat, dass der Webspace PHP ausführt; sonst
läge sie lesbar im Netz (`src/schaufenster/briefkasten.rs`, `fuer_bau`). Die Website zeigt sie
nirgends.

#### Abholen

Solange Publisher läuft, holt es die Briefe jeder Website über SFTP ab: in der ersten Runde nach dem
Start, danach alle 30 Minuten, und auf Knopfdruck unter Briefkasten. Erst wenn ein Brief in der
Datenbank steht, löscht Publisher ihn auf dem Server (`src/schaufenster/abholen.rs`). Ein Lauf nimmt
höchstens 2 000 Briefe oder 20 MiB, die ältesten zuerst; der Rest folgt im nächsten. Ein Brief, der
sich nicht öffnen lässt, wandert nach `publisher/quarantaene/eingang/` und bleibt dort, bis du ihn
löschst. Ist die Quarantäne voll (2 000 Einträge oder 20 MiB), löscht Publisher ihn stattdessen.

Läuft Publisher nicht, bleiben die Briefe verschlüsselt auf dem Webspace. Eine Höchstdauer gibt es
nicht. Bei 2000 Briefen oder 20 MiB nimmt der Briefkasten nichts mehr an, bis Publisher abholt.
Unter Einstellungen › Du und Publisher lässt du Publisher nach dem Schließen des Fensters im
Hintergrund weiterlaufen (Vorgabe aus); dann holt es weiter ab.

#### Was der Hoster sieht

Der Hoster sieht alle Dateien auf dem Webspace. Briefe und Notfallsicherungen kann er nicht lesen.
Er sieht aber, wann ein Brief einging (Dateiname und Zeitpunkt) und wie groß er ungefähr ist (auf
1 KiB gerundet). Er sieht die Dateien der Bremse und die Adresse für die Benachrichtigung in
`briefkasten.php`.

Die Zugriffsprotokolle des Webservers (IP-Adresse, Zeit, aufgerufene Adresse, Browser, Referrer)
führt der Hoster, nicht Publisher. Ob er sie führt, wie lange und ob gekürzt, regelt dein Vertrag mit
ihm. Für deine Datenschutzerklärung frag ihn danach. Auch die Anfragen von Publisher selbst
(Prüfungen, Abgleich) stehen dort.

### Verbindungen nach außen

Publisher öffnet keinen Netzwerkanschluss, an dem es lauscht. Es nimmt nur selbst Verbindungen auf,
und zwar diese:

| Wohin | Wann | Was |
|---|---|---|
| dein Webspace über SFTP (`src/schaufenster/verbindung.rs`) | beim Einrichten, Veröffentlichen, Abholen (alle 30 Minuten), Abgleich (nach dem Start, dann alle sechs Stunden), bei Notfallsicherung, Wiederherstellen vom Webspace und Quarantäne | Anmeldung mit SSH-Schlüssel oder Passwort; hinauf die Dateien der Website und Notfallsicherungen, herunter die Briefe. Kennung `SSH-2.0-SlowAutomaticsPublisher_<fassung>` |
| Cloudflare über HTTPS (`src/schaufenster/cloudflare.rs`), nur wenn du Cloudflare Pages statt eines Webspace verbunden hast | beim Verbinden und Veröffentlichen, auch wenn ein geplanter Beitrag erscheint | nur `api.cloudflare.com`: dein API-Token, Konto-ID und Projekt; hinauf die Dateien der Website, herunter Adressen und Stand des Projekts. Kennung `SlowAutomaticsPublisher/<fassung>` |
| deine Website über HTTPS (`src/schaufenster/pruefung.rs`) | beim Prüfen der Adresse, nach jedem Veröffentlichen (Selbstprüfung), beim Abgleich, auf Knopfdruck | Abrufe wie ein Besucher: Startseite, Probedateien, Seiten, Bilder, `/.htaccess`, `/wp-login.php`, `/?author=1` und ähnliche. Sie meldet sich wie ein gewöhnlicher Browser (Chrome unter Windows), damit ein übernommener Server ihr keinen sauberen Stand vorspielen kann (docs/SICHERHEIT.md › 6.4). Der Abgleich sendet die Adresse der Website als Referrer |
| `briefkasten.php` auf deiner Website (`src/schaufenster/probe.rs`) | nach einem Veröffentlichen, das `briefkasten.php` ändert, und auf Knopfdruck | eine Probe-Nachricht mit festen Werten (Name „Werkstatt“, Adresse `probe@publisher.invalid`) |
| GitHub für Updates über HTTPS (`src/updates.rs`), oder statt dessen deine eigene Quelle | nach deiner Zustimmung zu den Rechtstexten: 30 Sekunden nach dem Start, dann täglich (ohne Netz stündlich ein Versuch), abschaltbar unter Einstellungen › Updates; dazu auf Knopfdruck; das Paket nur auf Knopfdruck | Abruf von `werkstatt.json.sig`, `werkstatt.json` und dem Paket bei `github.com` und seinen Download-Servern `release-assets.githubusercontent.com` und `objects.githubusercontent.com`; an eine eigene Quelle dazu Benutzer und Passwort, wenn du sie eingetragen hast. Kennung `SlowAutomaticsPublisher/<fassung> (Updates)`, keine Kennung von dir oder deinem Rechner. Unter Linux installiert die Paketverwaltung des Systems das Paket und kann dabei ihre eigenen Quellen abrufen |
| Anbieter einer Einbettung | nur in der Vorschau und nur nach deinem Klick auf „Inhalt von … laden“ | der Rahmen des Anbieters, wie im Browser eines Besuchers |

Alle Abrufe über HTTP gehen ohne Proxy und ohne Cookies. Zertifikate prüft das System. Die Namen der
Rechner löst das System über seinen DNS-Server auf. Die Oberfläche selbst lädt nichts aus dem Netz;
ihre Inhaltsrichtlinie erlaubt nur eigene Quellen (`CSP_OBERFLAECHE` in `src/web.rs`). Fremde Seiten
öffnet Publisher nicht, auch nicht über Links in Texten (`werkstatt/src/main.rs`).

## Dritte

- **Dein Hoster** speichert die Website, die verschlüsselten Briefe und Notfallsicherungen, die
  Dateien der Bremse und seine eigenen Zugriffsprotokolle. Er versendet die Benachrichtigung.
- **Cloudflare** (Cloudflare, Inc., USA), nur wenn du Cloudflare Pages statt eines Webspace verbindest:
  Es ist dann dein Hoster, speichert die Website und sieht die Zugriffe deiner Besucher (IP-Adresse,
  Zeit, aufgerufene Adresse, Browser). Briefe und Notfallsicherungen gibt es dort nicht.
- **Die Anbieter der Einbettungen** (Bandcamp, Spotify, Vimeo, Google für YouTube) erhalten Daten
  erst, wenn ein Besucher auf „Inhalt von … laden“ klickt.
- **Der Mailanbieter** deiner Benachrichtigungsadresse erhält eine E-Mail ohne Inhalt eines Briefs.
- **GitHub** (GitHub, Inc., gehört zu Microsoft, USA) sieht bei der Suche nach Updates deine IP-Adresse,
  den Zeitpunkt und die Fassung von Publisher, sonst nichts. Unter Einstellungen › Updates schaltest du die
  Suche aus oder trägst eine eigene Quelle ein; dann sieht nur diese die Abrufe.
- **Ein Cloud-Dienst**, wenn dein Ordner für Sicherungen dort liegt: Er bekommt nur verschlüsselte
  Sicherungen und ihre Eckdaten.
- **slowautomatics.com** nur, wenn jemand den Hinweis im Fuß anklickt.
- **Dein Betriebssystem** hält die Schlüssel im Schlüsselbund und stellt die Webansicht, in der die
  Oberfläche läuft. Was es selbst ins Netz sendet, regelt Publisher nicht.

Keine Werbung, keine Statistikdienste, keine fremden Schriften, kein Captcha-Dienst, kein CDN, außer du
wählst mit Cloudflare Pages selbst eines als Hoster.

## Auskunft und Löschung

Fragt dich jemand, was du über ihn gespeichert hast, steht es in seinen Briefen (Briefkasten) und in
dem, was du selbst über ihn geschrieben hast. Löschst du einen Brief, ist er sofort aus der Datenbank
fort. Er bleibt aber in älteren Sicherungen (mit den Vorgaben bis zu einem Jahr), in den
Notfallsicherungen auf dem Webspace, bis drei neuere sie abgelöst haben, und in entfernten Websites
unter `entfernt/`. Einzelne Briefe aus einer Sicherung löschen kann Publisher nicht.

## Grenzen

- Auf dem Rechner ist nichts verschlüsselt außer den Sicherungen. Schadsoftware oder jemand mit
  deiner Anmeldung liest alles (docs/SICHERHEIT.md › 13).
- Für Briefe, Bibliothek und entfernte Websites gibt es keine automatische Frist. Du löschst selbst.
- Solange das Salz eines Tages in `publisher/bremse/` liegt, kann jemand mit Zugriff auf diesen
  Ordner nur prüfen, ob eine Adresse passen könnte; auf jeden Wert passen rund 65 000
  IPv4-Adressen. Ein Hoster mit Zugriffsprotokollen kennt die Adressen ohnehin.
- Steht ein Zwischenserver des Hosters vor dem Briefkasten, sieht der Briefkasten für alle Besucher
  dieselbe Adresse, und die Bremse trifft alle zugleich. Die Selbstprüfung erkennt das und sagt es
  (docs/SICHERHEIT.md › 13).
- Bei einem verschlüsselten Beitrag bleiben Adresse, Titel, Datum, Einordnung und die ungefähre Größe
  offen.
- Ohne JavaScript gibt es kein Kontaktformular. Die Seite nennt dann die Adresse aus dem Impressum.

## Geprüft

| Zusage | Test |
|---|---|
| Keine IP-Adressen und keine Geräte in der Datenbank: Anfragen mit `X-Forwarded-For`, `X-Real-IP` und Browserkennung hinterlassen keine Spur, auch nicht im WAL | `datenschutz::keine_adressen_und_keine_geraete_in_der_datenbank` |
| Das Protokoll verliert Einträge nach 400 Tagen vom Anfang her, die Kette bleibt prüfbar | `datenschutz::hintergrundrunde_loescht_alte_protokolleintraege`, `grundlage::aufbewahrung_haelt_die_kette` |
| Keine Inhalte im Protokoll, lesende Befehle nicht | `grundlage::aendernde_befehle_stehen_im_protokoll` |
| Ohne den Kopf der Oberfläche oder mit ungültigen Werten ändert sich nichts | `datenschutz::ohne_api_kopf_oder_mit_ungueltigen_werten_aendert_sich_nichts` |
| Keine Cookies, nur eigene Quellen in Richtlinie und HTML, kein `localStorage`, `sessionStorage` nur im Skript für verschlüsselte Beiträge | `datenschutz::website_setzt_keine_cookies_zur_wiedererkennung_und_laedt_nichts_fremdes` |
| Geschützte Seiten nie in Suchmaschinen | `datenschutz::geschuetzte_seiten_nie_in_suchmaschinen` |
| Einbettungen: vor dem Klick keine Adresse des Anbieters auf der Seite | `website::darstellung::tests::neue_bausteine_ohne_klick_ohne_dritte` |
| Bilder ohne Metadaten auf dem Webspace | `bilder_ohne_metadaten::bilder_kommen_ohne_metadaten_auf_den_webspace`, `nachweise_website::metadaten_in_png_webp_und_gif` |
| Passwort verschlüsselter Beiträge in keinem Protokoll und keinem Verlauf; es bleibt im Browser | `beitragsschutz::das_passwort_steht_in_keinem_protokoll_und_keinem_verlauf`, `beitragsschutz::das_passwort_bleibt_im_browser` |
| Briefkasten: kein Cookie, kein Klartext und keine Adresse auf der Platte, Brief auf 1 KiB aufgefüllt, Absender nur als 16 Bit eines HMAC, IPv6 als /56, Salz von gestern bei jeder Anfrage gelöscht | `briefkasten/tests/pruefen.php` |
| Aufräumen der Bremse durch die Werkstatt, Tagesgrenze, fremde Proben zählen nicht | `abholen::tagesgrenze_fremde_probe_und_aufraeumen` |
| Abholen: der Brief steht in Publisher und nicht mehr auf dem Server; kaputte Briefe in der Quarantäne | `abholen::probe_abholen_lesen_und_schluessel_wechseln` |
| Ohne PHP verschwindet `briefkasten.php` wieder vom Webspace | `abholen::ohne_php_bleibt_das_formular_aus` |
| Notfallsicherung verschlüsselt, Rechte 0600, höchstens drei | `notfall::nach_dem_hochladen_hoechstens_drei_mit_0600` |
| Passwort für die ganze Website: `.htpasswd` geht zuerst hinauf und verschwindet, wenn die Website wieder öffentlich ist | `hochladen::passwort_fuer_die_ganze_website` |
| Updates: Passwort in keiner Antwort und keiner Datei | `updates::anmeldung_und_passwort` |
| Papierkorb der Texte: Frist und Aufräumen | `papierkorb_0190::dreissig_tage_und_aufraeumen`, `medien::dateien_bleiben_dreissig_tage_im_papierkorb` |
| Kein offener Port im ausgelieferten Programm | `werkzeuge/paketprobe.py` (Workflow `pakete.yml`) |
| Einrichtung: Name freiwillig und geprüft, Zustimmung mit Stand und Zeit in `werkstatt.json`, abgelehnte Aufrufe schreiben nichts | `werkstatt::tests::einrichtung_mit_name_anrede_und_zustimmung` |
| Ordner für die Daten: kein Cloud-Ordner, kein Netzlaufwerk (unter Windows), nur für den eigenen Benutzer, gesperrt gegen ein zweites Publisher | `werkstatt::tests::ordner_fuer_die_daten`, `werkstatt::tests::cloud_ordner_und_vorschlag` |

Die Tests in Rust laufen mit `cargo test --locked --workspace`, die übrigen in den Workflows unter
`.github/workflows/`.
