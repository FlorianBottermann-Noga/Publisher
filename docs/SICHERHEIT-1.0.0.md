# Prüfbericht Fassung 1.0.0

Stand: 7. Dezember 2026, Zweig `fassung-1.0.0`.

Geprüft wurde der ganze Stand der Werkstatt nach dem Umbau (docs/UMBAU.md › 12.5, Schritt 1), so
wie er am 7. Dezember auf `fassung-1.0.0` lag (f41d2da0). Was Publisher verspricht und wie es das
hält, steht in [SICHERHEIT.md](SICHERHEIT.md); dieser Bericht sagt, was die Prüfung gefunden hat
und was daraus wurde.

## Ergebnis in Kürze

- **Gefunden:** Sechs Prüfungen haben je einen Bereich gelesen und angegriffen. Dazu kamen eigene
  Funde beim Bau der Pakete und beim Neufassen der Datenschutzerklärung. Gefunden wurden
  **0 kritische, 1 hoher, 7 mittlere, 21 niedrige Befunde und 33 Hinweise**; Doppelungen zwischen
  den Bereichen sind einmal gezählt.
- **Behoben:** **Der hohe, alle mittleren und alle niedrigen Befunde sind behoben**, fast jeder
  mit Test. Von den Hinweisen sind 25 behoben oder dokumentiert; acht bleiben mit Grund (gewollt,
  folgenlos oder bis zum nächsten Formatwechsel), siehe die Tabelle der Hinweise und „Offen und
  Restrisiken“.
- **Nachgeprüft:** Eine zweite Prüfung hat die Korrekturen selbst angegriffen und **2 mittlere,
  1 niedrigen Befund und 1 Hinweis** gefunden (N-1 bis N-4); zwei davon umgingen eine Korrektur.
  **Alle vier sind behoben**, jeder mit Test (siehe „Nachprüfung“).
- **Entscheidung des Betreibers umgesetzt:** Publisher darf Windows direkt aufrufen. Unter Windows
  kommt der kopierte Wiederherstellungsschlüssel jetzt weder in den Verlauf der Zwischenablage noch
  in die Cloud, und die Updates fragen Windows selbst nach dem Ordner mit PowerShell (siehe
  „Entscheidung des Betreibers“).
- **Wichtig:** Nicht geprüft ist der Betrieb bei echten Hostern (die Probe kommt später,
  docs/HOSTER.md), ebenso Gatekeeper und SmartScreen mit echten Paketen. Was die Werkstatt auf
  einem befallenen Rechner nicht schützen kann, steht unter „Nicht geprüft“.

## Vorgehen

1. **Sechs Bereiche, je für sich gelesen:** Hülle und Weg der Anfragen; Website-Ausgabe mit den
   Metadaten der Bilder; Webspace und SFTP; Briefkasten; Geheimnisse, Sicherungen und Updates;
   Oberfläche. Jede Prüfung hatte den Code, SICHERHEIT.md und die Angreifer A1 bis A9 aus
   SICHERHEIT.md › 4 und suchte nach Wegen, ein Versprechen zu brechen.
2. **Jeder Fund am Code bestätigt oder verworfen.** Unbestätigte Funde (H-H2, A-H2, G10, H-H10)
   wurden gezielt nachgeprüft, bevor sie zählten; alle vier bestätigten sich. Verworfen wurde
   eine Nebenbehauptung zu A-H5 (dasselbe Bild in mehreren geschützten Beiträgen ergebe dieselbe
   Datei): Jeder geschützte Inhalt hat eigenes Salz und eigenen Schlüssel.
3. **Behoben in vier Zweigen** (`p5-webspace`, `p5-briefkasten`, `p5-geheimnisse`,
   `p5-oberflaeche`), jeder Fund mit Test, wo einer möglich ist, dazu Dokumentation in
   SICHERHEIT.md, SICHERUNG.md, UPDATES.md, BEFEHLE.md und DATENSCHUTZ.md.
4. **Zusammengeführt und ganz geprüft:** alle automatischen Prüfungen auf dem gemeinsamen Stand
   (siehe „Testergebnisse“).
5. **Nachgeprüft:** Eine weitere Prüfung, ohne die Ergebnisse der ersten, hat die Korrekturen
   angegriffen: Hält jede, was sie verspricht, und öffnet keine einen neuen Weg? Ihre Funde sind
   am Code bestätigt und behoben (siehe „Nachprüfung“); danach liefen alle Prüfungen noch einmal.
6. **Entscheidung umgesetzt:** Nach der Erlaubnis des Betreibers sind O5 und die Grenze aus N-1 mit
   Aufrufen von Windows behoben; den neuen `unsafe`-Code hat eine weitere Prüfung eigens gelesen.

## Geprüfte Bereiche

| Bereich | Umfang |
|---|---|
| Hülle (H) | Tauri und WebView2/WebKit, Weg jeder Anfrage von der Oberfläche in den Kern (`bedienen`), Herkunft, CSP, Vorschaufenster, Umgebungsvariablen der Webansicht, „kein offener Port“, Testhaken im Release |
| Ausgabe (A) | erzeugte Seiten, `.htaccess`, Richtlinien, verschlüsselte Beiträge (PBKDF2, AES-GCM, IV), Bilder ohne Metadaten und mit PHP-Resten, Favicon und Logo, Pfade und Namen |
| Webspace (W) | SFTP über russh, Host-Schlüssel, Listen und Grenzen, unteilbares Schreiben, Abgleich und Quarantäne, `.well-known`, Selbstprüfung über HTTPS, Hintergrundrunde |
| Briefkasten (B) | `briefkasten.php` (Eingaben, Bremse, Tagesgrenze, Probe), Abholen, Quarantäne, Schlüsselwechsel, Sperre von `publisher/` |
| Geheimnisse (G) | Schlüsselbund, Rechte auf der Platte, Protokollkette, Sicherungen und Notfallsicherung, Wiederherstellen, Updates (Manifest, Signatur, Installieren), Geheimnisse im Arbeitsspeicher |
| Oberfläche (O) | Einsetzen von Daten in die Seite, Stile aus Daten, Zwischenablage, Vorschau, Befehle für die Kommandozeile |
| Datenschutz (D) | alle gespeicherten, übertragenen, protokollierten und gelöschten personenbezogenen Daten (Neufassung von DATENSCHUTZ.md) |

Ohne Befund blieben unter anderem:

- **Kein offener Port:** Die Werkstatt öffnet keinen Netzwerkanschluss; die Oberfläche spricht
  über ein eigenes Protokoll der Webansicht mit dem Kern. Die Paketprobe prüft das am
  installierten Paket auf allen drei Systemen.
- **Ende-zu-Ende-Verschlüsselung der Briefe:** Kein Weg, einen Brief ohne den privaten Schlüssel
  der Werkstatt zu lesen; kein Klartext auf dem Webspace.
- **Signatur der Updates:** `verify_strict` gegen den eingebauten Schlüssel, keine ältere oder
  gleiche Fassung, Größe und Prüfsumme vor dem Start (zum Weg nach einem Neustart siehe G1).
- **Host-Schlüssel:** Ein anderer Schlüssel beim zweiten Verbinden bricht ab.
- **Einschleusen von Skripten** in die erzeugten Seiten: Alle Werte gehen geschützt hinaus, keine
  Inline-Skripte und -Stile, jede Seite hinter einer strengen Richtlinie.
- **SQL:** Nur gebundene Parameter.
- **Pfade:** Kein Ausbruch aus Website-Ordner, Ausgabe, Web-Ordner oder Quarantäne; Verknüpfungen
  werden nicht verfolgt.
- **Bilder:** Publisher dekodiert keine Bilder; Dekompressionsbomben scheitern am Kopf.

## Befunde und Korrekturen

Die Nummern sind die der Prüfungen; ein Fund, den zwei Prüfungen fanden, steht unter beiden
Nummern (etwa W4 = A1). Die Tests stehen in SICHERHEIT.md › 14.

**Hoch**

| ID | Befund | Korrektur | Nachweis |
|---|---|---|---|
| W1 | Ein Dateiname im Eingang mit einem Zeichen aus mehreren Bytes an einer bestimmten Stelle ließ das Abholen abstürzen (Panik beim Schneiden eines Strings). Die Hintergrundrunde lief ohne Aufsicht und starb still mit: kein Abgleich, kein Abholen, keine geplante Sicherung, keine geplanten Beiträge mehr, ohne dass der Betreiber es sah. Jeder Besucher hätte das auslösen können. | Namen werden als Bytes verglichen. Jede Aufgabe im Hintergrund läuft abgeschirmt; eine Panik hält die übrigen nicht an und steht in Protokoll und Diagnose, bis die Aufgabe wieder gelingt. | `abholen::tests::namen_mit_zeichen_aus_mehreren_bytes`, `betrieb::tests::eine_panik_im_hintergrund_haelt_die_runde_nicht_an`, `abgleich::eine_panik_im_abgleich_endet_rot_und_die_runde_laeuft_weiter` |

**Mittel**

| ID | Befund | Korrektur |
|---|---|---|
| W2 | Ein böser SFTP-Server konnte eine Liste ohne Ende schicken; die Grenzen griffen erst, nachdem alles gelesen war. | Ein Wächter im SSH-Kanal zählt Einträge und Bytes jeder Liste und trennt die Verbindung, sobald der Server mehr schickt (100 000 Einträge je Ordner, 64 MiB). |
| W3 | Das Abholen hatte keine Mengengrenze; Briefe lassen sich mit dem öffentlichen Schlüssel beliebig erzeugen. | Ein Abholen nimmt höchstens 2 000 Briefe und 20 MiB, die ältesten zuerst; der Rest kommt beim nächsten Mal, die Oberfläche sagt es. |
| W4 = A1 | `.well-known/` im Web-Ordner wurde nie geprüft. Eine fremde `.htaccess` dort hätte etwa `.txt` als PHP ausführen lassen: eine Hintertür, die jede Veröffentlichung überstanden hätte. | In `.well-known/` bleiben nur `acme-challenge/<token>` und `security.txt`; alles andere ist fremd und kommt in die Quarantäne, beim Einrichten, im Abgleich und beim Hochladen. |
| B1 | Jeder konnte Proben an den Briefkasten schicken. Sie zählten für die Tagesgrenze, so dass Fremde das Formular für alle abschalten konnten, ohne dass der Betreiber es merkte. | Die Probe trägt eine Ed25519-Unterschrift der Werkstatt; fremde Proben bekommen 400, bevor etwas zählt. Die Tagesgrenze legt eine Marke an, die die Werkstatt eine Woche lang zeigt. IPv6 zählt als /56. |
| G1 | Nach einem Neustart prüfte das Installieren ein geladenes Update nur gegen eine unsignierte `updates.json`. Ein lokales Programm ohne Adminrechte hätte ein eigenes Paket unterschieben können, und die Rückfrage der Benutzerkontensteuerung hätte ihm Adminrechte gegeben. Dazu eine Lücke zwischen Prüfen und Starten. | Die Werkstatt bewahrt die Bytes des Manifests und seine Signatur auf und prüft sie vor dem Anzeigen und vor dem Installieren erneut. Unter Windows bleibt das Paket ab dem Prüfen bis nach dem Start gesperrt (niemand kann es schreiben, umbenennen oder löschen); gehasht wird über denselben Handle. |
| G2 | Unter Windows legte der Schlüsselbund Einträge als „Enterprise“ an: In einer Domäne mit servergespeicherten Profilen wären SSH-Schlüssel, Passwörter und Briefkastenschlüssel auf andere Rechner gewandert. | Einträge entstehen nur für diesen Rechner; ältere schreibt das nächste Lesen um. |
| E1 | Das Installationsprogramm für Windows installierte für den aktuellen Benutzer nach `%LOCALAPPDATA%\Publisher`, also in die Wurzel der Websites. Programm und Daten lagen im selben Ordner, beschreibbar für jedes Programm des Benutzers. | Installiert wird für alle Benutzer nach `C:\Program Files\Publisher\`; die Daten bleiben getrennt. |

**Niedrig (alle behoben)**

- Webspace:
  - W5 Selbstprüfung und Abgleich fragen wie ein Browser, nicht als Publisher erkennbar
  - W6 Neu verbinden nach einem anderen Host-Schlüssel vergisst Anmeldung und Passwort
  - W7 ohne posix-rename keine Lücke mehr beim Ersetzen von `.htaccess`, `.htpasswd` und `briefkasten.php`
- Briefkasten:
  - B2 Steuerzeichen (auch C1) in `seite` abgelehnt, Quarantäne begrenzt
  - B3 eine Probe mit dem alten Schlüssel gilt nicht, alte Schlüssel bleiben bis zum ersten Brief mit dem neuen
  - B4 `publisher/` im Web-Ordner: Briefkasten erst nach bestätigter Sperre
  - B5 = D1 Salze und Absender werden bei jeder Anfrage und beim Abholen aufgeräumt, Absender-HMAC auf 16 Bit
  - D3 die Benachrichtigungsadresse kommt erst nach bestandener Probe in den Briefkasten
- Geheimnisse:
  - G3 unter macOS und Linux Ordner 0700, Datenbank und Originale 0600
  - G4 Anker des Protokolls im Schlüsselbund; eine neu gerechnete, gekürzte oder ältere Kette fällt auf
  - G5 Sicherungen signiert (Ed25519 aus dem Wiederherstellungsschlüssel), Grenzen gegen Packbomben, beim Zurückspielen nur die Schlüssel der Sicherung
  - G6 Wiederherstellungsschlüssel und Passwörter werden nach Gebrauch überschrieben
- Ausgabe:
  - A2 jedes `<?` außer einer XML-Deklaration in den Teilen eines Bildes, die bleiben, aber keine Bilddaten sind (Farbprofil, Tabellen, Palette), führt zur Ablehnung
  - A-H2 (bestätigt) bei einem Original in einer anderen Sprache ging ein Bild unverschlüsselt hinaus, das öffentlich nur eine andere Fassung zeigt; jetzt gilt dieselbe Wahl wie bei der Darstellung
- Oberfläche:
  - O1 Werte in Selektoren nur noch über `CSS.escape`, Kennungen aus der Stelle in der Liste statt aus Ordnernamen vom Webspace
  - O2 Farben aus Daten nur als `#rrggbb`, gesetzt über `style.setProperty`
- Hülle:
  - H1 zu große und fremde ändernde Anfragen weist die Hülle vorab ab (413, 403), Antworten über 256 MiB gibt sie nicht weiter; Sicherungen speichert der Kern über „Speichern unter“
  - H2 höchstens ein Fenster der Vorschau
  - H3 = O4 der Rahmen der Vorschau hat `sandbox` und `referrerpolicy="no-referrer"`
- Datenschutz:
  - D5 das ausgelieferte Programm schreibt nur Warnungen und Fehler auf die Standardausgabe
  - D8 beim Entfernen einer Website vergisst die Oberfläche, was sie für sie gemerkt hat (Titel der zuletzt geöffneten Texte)

**Hinweise**

| ID | Hinweis | Stand |
|---|---|---|
| W8 | keine Gesamtfrist je Verbindung | behoben: Frist, die mit der Arbeit wächst |
| W9 | Namen vom Server mit Steuerzeichen in Protokoll und Meldungen | behoben: sichtbar gemacht |
| B6 | Zwischenserver nur an privater Adresse erkannt | behoben: auch an seinen Köpfen; ein CDN ohne Köpfe bleibt unerkannt (Grenze) |
| B7 | übergroße Dateien und Verknüpfungen mit Briefnamen still übersprungen; Richtungszeichen in Name und Betreff | behoben: Quarantäne; unsichtbare und Richtungszeichen fallen weg |
| G7 = D9 | Reste nach einem Absturz (Arbeitsordner, entschlüsselte Schnappschüsse) blieben liegen | behoben: der Start räumt sie weg |
| G8 = H-H6 | Testhaken auch im Release; Kommentar der Testschlüssel veraltet | behoben: nur in Debug-Bauten |
| G9 | Waisen im Schlüsselbund nach dem Zurücksetzen | behoben mit G5 |
| G10 = D2 | ein gelöschter Brief stand trotz `secure_delete` noch im WAL (bestätigt) | behoben: `wal_checkpoint(TRUNCATE)` nach dem Löschen |
| G11 | Manifeste der Updates laufen nicht ab | offen, Grenze in SICHERHEIT.md › 13 |
| A-H1 | Stilregeln für Ausschnitt und Seitenverhältnis auch für Bilder nur geschützter Inhalte: `website.css` verriet ihr Format | behoben: nur öffentliche Bilder |
| A-H3 | der Schlüssel eines geöffneten Beitrags liegt bis zum Schließen des Tabs in `sessionStorage` | gewollt, Grenze in SICHERHEIT.md › 13 |
| A-H4 | derselbe Schlüssel für AES-GCM und für die Ableitung von IV und Bildschlüsseln | offen bis zum nächsten Formatwechsel (dann HKDF); kein bekannter Angriff |
| A-H5 | IV aus dem Inhalt abgeleitet: Ob sich ein Beitrag geändert hat, sieht man an den Bytes | gewollt (kein IV doppelt), Grenze in SICHERHEIT.md › 13 |
| A-H6 | `FilesMatch` sieht nur die letzte Endung | betrifft nur fremde Dateien, die der Abgleich ohnehin in die Quarantäne legt |
| A-H7 | Freitext in Farbprofilen bleibt | gedeckt durch SICHERHEIT.md › 10 (nur Farbprofil und Ausrichtung bleiben) |
| A-H8 | Pfade wie `CON` oder `NUL` | unter Windows bricht der Bau höchstens ab; nichts wird geschrieben |
| A-H9 | die Einbettungsregel der `.htaccess` erfasste nicht jeden Pfad | behoben: auch `…/index.html`; eine Seite mit Einbettung außerhalb der Regel bricht den Bau ab |
| O3 | `html` in `P.h`, `on…` als Text | behoben: kein HTML aus Text, Trusted Types ohne Richtlinie, Prüfregel in `oberflaeche-pruefen.mjs` |
| O5 | Wiederherstellungsschlüssel in der Zwischenablage | behoben: unter Windows ohne Verlauf und Cloud, nach 60 s und beim Beenden fort (siehe „Entscheidung des Betreibers“); unter macOS und Linux nach 60 s fort, ein Verlauf dort bleibt (siehe unten) |
| O7 | Befehl für Linux in doppelten Anführungszeichen | behoben: einfache, auch mit `'`, `$(…)` und Backticks im Pfad |
| H-H1 | `X-Publisher-Api` nur auf Vorhandensein geprüft | behoben: Wert `1`, dazu `Origin` und `Sec-Fetch-Site` der eigenen Herkunft |
| H-H2 | Umgebungsvariablen der Web-Engine (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` mit `--remote-debugging-port`, `WEBKIT_INSPECTOR_SERVER`) hätten einen Anschluss zur Fernsteuerung geöffnet (bestätigt) | behoben: die Hülle entfernt sie vor allem anderen; die Paketprobe startet das Paket mit ihnen und prüft, dass kein Anschluss offen ist |
| H-H5 | CSP in `tauri.conf.json` wirkte nicht | behoben: entfernt, die Richtlinie steht nur in `src/web.rs` |
| H-H7 | veraltete Kommentare | behoben |
| H-H8 | Ausfüllhilfe der Web-Engine an | behoben: aus (wirkt unter Windows) |
| H-H9 | die Vorschau gilt Tauri als lokale Herkunft | folgenlos, die Vorschau hat keine Fähigkeiten |
| H-H10 | unter macOS und Linux sperrte die Navigation auch den Rahmen der Vorschau (bestätigt) | behoben: der Rahmen darf zur Vorschau, das Hauptfenster kehrt zur Oberfläche zurück |
| O6 | Richtungszeichen in Namen vom Webspace | behoben mit W9 und B7 |
| H-H4 | Test „kein offener Port“ fehlte | behoben: Paketprobe |
| D4 | Hinweis „Publisher by SlowAutomatics“ ohne `noreferrer` | behoben |
| D6, D7 | keine Fristen für Briefe, Papierkorb der Bibliothek, entfernte Websites, Quarantäne; alte Veröffentlichungen | dokumentiert in DATENSCHUTZ.md |
| D10 | UMBAU nannte `medien/` statt `dateien/` | behoben |

**Weitere eigene Funde**

- E2 Die Liste der Drittanbieter lag keinem Paket bei, die Lizenztexte der Bibliotheken fehlten
  ganz. Behoben: Jedes Paket enthält `DRITTANBIETER.md` und `LIZENZTEXTE.txt`; die Paketprobe
  prüft, dass beide da sind und der Lizenztext kein Platzhalter ist.
- macOS: Ohne gültiges Siegel meldet macOS eine heruntergeladene App als beschädigt und bietet
  kein „Dennoch öffnen“ an. Die App ist jetzt ad hoc versiegelt (ohne Zertifikat, F2); die
  Paketprobe prüft das Siegel (`codesign --verify --deep --strict`).

## Nachprüfung

Die zweite Prüfung fand vier Funde. Zwei davon (N-1, N-4) umgingen eine Korrektur der ersten.

| Nr. | Stufe | Fund | Korrektur | Test |
|---|---|---|---|---|
| N-1 | mittel | **Updates unter Windows, umgeht G1.** Gesperrt war nur die geprüfte Datei. Windows startet das Installationsprogramm aber über seinen Pfad: Wer zwischen Prüfen und Starten den Ordner `updates` oder einen darüber als Junction umbog, ließ eine andere Datei starten. | Die Werkstatt hält jeden Ordner auf dem Weg offen (geteilt nur Lesen und Schreiben, nicht Löschen und damit nicht Umbenennen) und lehnt Verknüpfungen auf dem Weg ab. Sonst bricht sie mit `weg` ab, löscht nichts und startet nichts. | `updates::installieren_nicht_ueber_eine_verknuepfung`, `updates::tests::weg_gesperrt_und_ohne_verknuepfung` |
| N-2 | niedrig | **Frist der Verbindung zum Webspace.** Sie wuchs mit jedem Byte in beide Richtungen und mit jedem Lesen. Ein Server konnte sie mit Füllpaketen (Antworten zu Anfragen, die es nicht gibt) oder vielen kurzen Antworten beliebig strecken; die Hintergrundrunde und mit ihr die geplante Sicherung hingen fest. | Nur was die Werkstatt schickt oder als Inhalt einer Datei liest, verlängert die Frist; ein Stück beim Lesen zählt nicht als Anfrage; insgesamt höchstens sechs Stunden. Die geplante Sicherung läuft in der Runde vor allem, was den Webspace braucht. | `verbindung::tests::nur_eigene_bytes_verlaengern_die_frist`, `verbindung::tests::frist_waechst_mit_der_arbeit` |
| N-3 | Hinweis | **Probe des Briefkastens.** Die Unterschrift deckt Kennung und Aufgabe, nicht die Felder, und die Aufgabe galt erst hinter Bremse und vollem Eingang als benutzt. Wer eine abgewiesene Probe mitlas (nur mit Einblick in HTTPS), konnte mit ihr einmal eine eigene Nachricht an der Tagesgrenze vorbeischicken. | Eine Probe schreibt immer denselben Inhalt (`PROBE_FELDER`), und als Probe nimmt der Briefkasten nichts anderes an. Sie verbraucht ihre Aufgabe vor den Grenzen. | `briefkasten/tests/pruefen.php`, `probe::tests::probe_felder_wie_im_briefkasten` |
| N-4 | mittel | **Anker des Protokolls, umgeht seine Korrektur.** Wer die Datenbank schreiben kann, konnte Einträge am Anfang der Kette löschen und den Anfang passend setzen. Der Anker bemerkte das nicht, solange sein eigener Eintrag stehen blieb. | Der Anker hält auch den Anfang der Kette fest. Nur die Aufbewahrung rückt ihn vor, und zwar bevor sie löscht; ist er unlesbar, löscht sie nichts. Die Prüfung verlangt lückenlose Nummern ab dem Anfang. | `grundlage::anfang_der_kette_im_anker` |

Dazu zwei Kleinigkeiten:

- **`srcdoc`** (HTML als Attribut eines Rahmens) prüft `P.h` nicht eigens. Die Prüfung der Quellen
  verbietet das Wort in der Oberfläche, und Trusted Types lehnen es zur Laufzeit ab. Das belegt
  jetzt ein Ablauf (`werkstatt/einrichtung_100`); geändert ist nichts.
- **„Speichern unter“** für eine Sicherung folgt einer Verknüpfung am Ziel. Das Ziel wählt der
  Betreiber selbst im Dialog des Systems; das bleibt so.

## Entscheidung des Betreibers

Am 7. Dezember hat der Betreiber erlaubt, dass Publisher Schnittstellen von Windows direkt aufruft.
Umgesetzt mit `windows-sys` 0.61 (dieselbe Fassung, die tokio, mio, rfd und der Schlüsselbund
schon mitbrachten; docs/ABHAENGIGKEITEN.md) in `src/system.rs`. Das ist der einzige Ort mit
`unsafe`-Code: Der Kern lehnt ihn sonst ab, auch in Prüfserver und Tests (`[lints.rust]` in
`Cargo.toml`), die Hülle ganz (`#![forbid(unsafe_code)]`). Jeder Block sagt davor, warum er hält.

| Nr. | Vorher | Jetzt | Test |
|---|---|---|---|
| O5 | Die Oberfläche leerte die Zwischenablage nach einer Minute, sobald das Fenster vorn war; der Verlauf der Zwischenablage (Win+V) und die Cloud behielten den Schlüssel. | Unter Windows legt der Kern den Schlüssel selbst ab (`werkstatt_schluessel_kopieren`), mit `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory` = 0 und `CanUploadToCloudClipboard` = 0, die Windows für Verlauf und Cloud beachtet; erst die Marken, dann der Text, und scheitert ein Schritt, ist die Zwischenablage leer. Der Befehl nimmt nur genau den gültigen Schlüssel der Werkstatt an. Nach einer Minute und beim Beenden leert der Kern die Zwischenablage, wenn der Schlüssel noch darin steht, auch wenn das Fenster nicht vorn ist; hält ein anderes Programm sie offen, versucht er es fünf Minuten lang wieder. Was ein anderes Programm danach kopiert hat, bleibt, ohne dass der Kern es liest (Nummer der Zwischenablage und eigene Marke mit Zufallszahl). Welcher Weg gilt, sagt der Stand der Werkstatt (`ablageOhneVerlauf`); scheitert das Ablegen, kopiert die Oberfläche nicht selbst. | `system::tests::geheim_ohne_verlauf_und_wieder_fort` (gegen die echte Zwischenablage, von Hand), `werkstatt::tests::schluessel_kopieren_nur_ueber_die_huelle`, Ablauf `einstellungen` |
| N-1 (Grenze) | PowerShell für die Benutzerkontensteuerung kam aus dem Ordner der Umgebungsvariablen `SystemRoot`. | Den Ordner `System32` nennt Windows selbst (`GetSystemDirectoryW`). | `system::tests::systemordner_von_windows` |

Eine eigene Prüfung des neuen Codes fand keinen Fehler im Umgang mit Speicher, aber fünf Schwächen,
alle behoben: Der Befehl nahm auch Text um den Schlüssel herum an und legte ihn mit ab; das Aufräumen
vergaß den Schlüssel schon vor dem Leeren (hielt ein anderes Programm die Zwischenablage offen,
blieb er liegen); es las zum Vergleich Text mit der Marke für Beobachter, also auch Passwörter
aus Passwortmanagern; Kopieren und Aufräumen konnten sich überholen; und ohne geladenen Stand kopierte
die Oberfläche unter Windows still selbst. Ein Ablauf zeigte dazu, dass die Oberfläche ohne Hülle
noch im Klick kopieren muss (WebKit), daher `ablageOhneVerlauf` im Stand.

Nicht beobachtet ist der Verlauf der Zwischenablage selbst: Der Test prüft, dass die drei Formate
mit dem Text in der Zwischenablage stehen; dass Windows sie beachtet, sagt die Beschreibung von
Microsoft.

## Offen und Restrisiken

- **Verlauf der Zwischenablage unter macOS und Linux (O5).** Dort leert die Oberfläche die
  Zwischenablage eine Minute nach dem Kopieren des Wiederherstellungsschlüssels, sobald das Fenster
  vorn ist; ein Verlauf der Zwischenablage behält ihn trotzdem. Unter macOS könnte die Hülle ihn mit
  `org.nspasteboard.ConcealedType` markieren; das ist nicht gebaut. Unter Windows nimmt ein
  Programm, das die Formate nicht beachtet, ihn trotzdem mit, und endet Publisher unerwartet, bleibt
  er in der Zwischenablage. SICHERHEIT.md › 13 rät zum Drucken oder Abschreiben.
- **Manifeste der Updates laufen nicht ab (G11).** Eine Quelle, die ein älteres gültiges Manifest
  ausliefert, hält die Werkstatt auf einer Fassung fest. Ein Ablaufdatum bräuchte ein neues Format
  des Manifests.
- **Schlüssel verschlüsselter Beiträge (A-H4)** dient für AES-GCM und für die Ableitung von IV und
  Bildschlüsseln. Ein Angriff ist nicht bekannt; beim nächsten Formatwechsel trennt HKDF die Zwecke.
- **Das Paket nach dem Prüfen (G1, N-1)** ist nur unter Windows gegen Austauschen gesperrt, mit
  dem Weg dorthin. Unter macOS und Linux startet Publisher kein Installationsprogramm mit erhöhten
  Rechten; dort installiert der Betreiber selbst. Führt der Weg zum Ordner `updates` über eine
  Junction (etwa ein verlegtes Profil), startet die Werkstatt nichts; dann startet der Betreiber das
  Installationsprogramm selbst.
- **Grenzen der Hülle (H1)** wirken erst, nachdem wry eine Anfrage ganz gelesen hat. Senden kann sie
  nur die eigene Oberfläche.
- **Richtlinien für WebView2 in der Registrierung** wirken trotz H-H2. Wer dort schreiben kann, hat
  schon die Rechte des Betreibers oder eines Administrators (A6).
- **Nicht im echten Fenster geprüft:** H2, H-H8 und die Navigation (H-H10) sind durch
  Funktionstests belegt, nicht in einem laufenden Programm. Das zeigt der erste Start eines
  Pakets.
- **Sicherungen weglassen:** Wer den Ordner für Sicherungen oder den Webspace beschreiben kann,
  kann Sicherungen löschen oder nur ältere echte liegen lassen. Ein Umbenennen fällt auf, ein
  Weglassen nicht.
- **Die Selbstprüfung ist erkennbar** an der Adresse des Rechners und am Fingerabdruck von TLS. Ein
  Server, der nur der Werkstatt die echte Seite zeigt, fällt nicht auf (SICHERHEIT.md › 13).
- **`pki-validation/`** und andere Ordner, mit denen Hoster Zertifikate bestätigen, landen in der
  Quarantäne; die Bestätigung geht dann über DNS.

## Nicht geprüft

- **Echte Hoster.** Geprüft ist nur der Apache-Container der Tests in drei Einrichtungen. Wie sich
  ein echter Hoster bei SFTP, `.htaccess`, PHP, Zwischenservern und Zertifikaten verhält, zeigt
  erst die Probe (docs/HOSTER.md).
- **Gatekeeper und SmartScreen** mit den echten Paketen aus der CI; die Anleitung beschreibt die
  Schritte, gesehen hat sie bisher niemand an einem frischen Rechner.
- **Die Laufzeit der Webansicht** (WebView2, WebKitGTK, WKWebView) selbst; Publisher hängt an ihren
  Updates.
- **Schadsoftware unter dem Konto des Betreibers (A6).** Sie kann alles, was der Betreiber kann,
  auch Schlüsselbund, Datenbank und Anker des Protokolls zusammen ändern. Publisher grenzt den
  Schaden nur ein (SICHERHEIT.md › 13).
- **Abhängigkeiten im Einzelnen.** Geprüft sind sie über `cargo deny` (RustSec, Lizenzen) in der
  CI, nicht durch eigenes Lesen.

## Testergebnisse

Auf dem Stand nach der Entscheidung des Betreibers, lokal unter Windows 11 (7. Dezember 2026). Die CI prüft dazu
Linux und macOS, den Kernablauf in WebKit und die Pakete aller drei Systeme.

| Prüfung | Ergebnis |
|---|---|
| clippy Kern (`--all-targets --all-features -D warnings`) | 0 Warnungen |
| Tests Kern | 496 bestanden, 0 gescheitert, 5 übersprungen (Schlüsselbund des Systems, drei Vorschauen für die Bildschirmprüfung, die echte Zwischenablage) |
| Test gegen die echte Zwischenablage (`system::tests::geheim_ohne_verlauf_und_wieder_fort`, von Hand mit `--ignored`) | bestanden |
| Tests des Briefkastens (`briefkasten/tests/pruefen.php`, `php -S`) | 148 Prüfungen bestanden |
| clippy Hülle | 0 Warnungen |
| Tests Hülle | 8 bestanden |
| Prüfung der Oberfläche (`oberflaeche-pruefen.mjs`) | 60 Skripte, 189 Selektoren ohne ungeschützten Wert, 134 gesendete gegen 144 Befehle des Kerns |
| Abläufe der Oberfläche (`ablauf.py`, Chromium) | 58 von 58 grün |
| Kernablauf mit Prüfserver (`kern.py` mit `briefkasten_echt.py`, Chromium) | bestanden: Einrichtung bis Briefkasten, Abgleich und Sicherung |
| Selbstprüfung gegen Apache (Container, drei Einrichtungen) | grün in `normal`, `ohne_htaccess` und `ohne_php` (`webspace_apache`), auf dem Stand der Nachprüfung; die Entscheidung des Betreibers ändert an Webspace und Website nichts |
| Trockenlauf der Paketprobe (`paketprobe.py --trockenlauf`) | still bestanden, folgsam erkannt |
