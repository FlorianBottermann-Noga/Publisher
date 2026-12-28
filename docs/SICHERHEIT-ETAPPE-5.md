# Prüfbericht Etappe 5

Stand: 9. Dezember 2026, Zweig `fassung-1.0.0`.

Geprüft wurde alles, was Etappe 5 (docs/VEREINFACHUNG.md › Etappe 5) seit abcf0835 geändert hat,
im Arbeitsbaum vor dem Commit. Was Publisher verspricht, steht in [SICHERHEIT.md](SICHERHEIT.md);
dieser Bericht sagt, was die Prüfung gefunden hat und was daraus wurde.

## Ergebnis in Kürze

- **Gefunden:** **0 kritische, 0 hohe, 1 mittlerer, 3 niedrige Befunde und 3 Hinweise** (E5-1 bis
  E5-7).
- **Behoben:** **Alle sieben.** Den mittleren und zwei niedrige Befunde belegt je ein Test. Ein
  niedriger Befund (E5-4) ist ein gewolltes Verhalten und jetzt in SICHERHEIT.md › 8 beschrieben.
  Die Hinweise sind in Code, Oberfläche, SICHERHEIT.md und den Rechtstexten behoben.
- **Wichtig:** Nicht geprüft ist das Eintragen des Schlüssels bei echten Hostern. Die Probe mit
  echten Hostern steht noch aus (docs/HOSTER.md).

## Vorgehen

1. **Unabhängig gelesen:** Eine eigene Prüfung bekam den Unterschied seit abcf0835, SICHERHEIT.md
   und die Angreifer aus SICHERHEIT.md › 4. Sie hat nur gelesen, nichts gebaut oder ausgeführt.
   Ihr Auftrag: Wege suchen, ein Versprechen zu brechen.
2. **Jeder Fund am Code bestätigt.** Alle sieben bestätigten sich; keiner wurde verworfen.
3. **Behoben und erneut geprüft:** Clippy für Kern und Hülle, die ganze Rust-Suite, alle Abläufe
   der Oberfläche und die Abnahme mit dem Prüfserver.

## Geprüfte Bereiche

| Bereich | Umfang |
|---|---|
| Anmelden | Passwort nur an den bestätigten Host-Schlüssel, Passwort in Antworten und Protokollen, Eintragen in `authorized_keys` (Verknüpfungen, Rechte, unteilbares Ersetzen, Größe, Doppel, Aufräumen), Probe mit dem Schlüssel, Schlüsselbund |
| Web-Ordner | Kandidaten der Suche, Probedateien, feindliche Antworten von `realpath`, Namen aus der Domain, Quarantäne beim Einrichten und im Abgleich |
| Vom Webspace | Vorgang im Arbeitsspeicher (Frist, Abbruch), Suche nach `publisher/`, Merkzeichen, Signatur, Übernahme in die neue Website |
| Website ansehen | Adresse nur aus der Datenbank, nur nach geprüftem HTTPS, `ShellExecuteW` unter Windows, `open`/`xdg-open` sonst, Herkunft der Anfrage |
| Oberfläche | Daten nur als Text, Fokus und Bestätigen, `hintergrundGefragt` |

## Befunde und Korrekturen

| ID | Stufe | Befund | Korrektur | Nachweis |
|---|---|---|---|---|
| E5-1 | mittel | Bei Hostern, deren Startordner zugleich Heimat- und Web-Ordner ist, legte das Anmelden `.ssh/authorized_keys` in den Web-Ordner. Die Suche nahm den Startordner als Kandidaten. Das Einrichten bot dann an, `.ssh` in die Quarantäne zu verschieben, und der Abgleich tat es mit „Automatisch reparieren“ (ab Werk an) jedes Mal wieder. Danach kam Publisher nicht mehr hinein, denn das Passwort war vergessen. Andere Schlüssel des Betreibers wanderten mit, und bis zur ersten `.htaccess` war `authorized_keys` öffentlich abrufbar. | Ein Ordner mit `.ssh` ist nie Web-Ordner: Die Suche übergeht ihn, das Einrichten lehnt ihn ab (409 `webordner_heim`, bevor etwas entsteht). Liegt der Startordner im Web-Ordner, trägt das Anmelden keinen Schlüssel ein und sagt warum. | `webspace::ssh_bleibt_aus_dem_web_ordner` |
| E5-2 | niedrig | „Vom Webspace“ prüft `public_html` vor den übrigen Ordnern. `publisher/` daneben passte auch zum Ordner einer weiteren Domain. Die neue Website bekam dann den falschen Web-Ordner. Wählte der Betreiber danach den richtigen, hielt Publisher die eigene Website für fremd und bot die Quarantäne an. | Gehört das `publisher/` der Sicherung zum gefundenen, gilt ihr Web-Ordner (innen oder daneben, wie die Lage sagt). | `notfall::vom_webspace_wiederherstellen` (Köder `public_html`) |
| E5-3 | niedrig | Im Wiederherstellen-Dialog lag der Fokus nach dem Verbinden auf „Stimmt“. Ein doppeltes Enter bestätigte den Fingerabdruck ungesehen, und das Passwort ging an einen Host-Schlüssel, den niemand verglichen hatte. | Der Fokus liegt auf dem Fingerabdruck selbst, nicht auf dem Knopf. | Ablauf `vom_webspace_100` |
| E5-4 | niedrig | Die Suche nach dem Web-Ordner folgt Verknüpfungen und legt die Probedatei an ihr Ziel, auch außerhalb des Heimatordners. SICHERHEIT.md › 8 versprach das Gegenteil; ebenso für `authorized_keys`. | Gewollt: Bei manchen Hostern zeigt `~/html` nach `/var/www/…`. Ohne das fände die Suche dort nichts. Die Probedatei hat einen zufälligen Namen und Inhalt und verschwindet auf jedem Weg. SICHERHEIT.md › 8 nennt jetzt beide Ausnahmen, die Nutzungsbedingungen › 6 die Verknüpfung. | – |
| E5-5 | Hinweis | Scheiterte das Eintragen (verknüpftes `.ssh`, Datei über 256 KiB, kein `posix-rename`), stand das nur im Log, und die Oberfläche sagte, der Webspace nehme keine Schlüssel an. Ein verknüpftes `.ssh` kann auf Manipulation deuten. Ein eben angelegtes `.ssh/` blieb leer zurück. | Die Antwort nennt den Grund (`schluesselFehler`); Website › Webspace zeigt ihn dauerhaft unter der Anmeldung, „Vom Webspace“ als Meldung. Ein eben angelegtes `.ssh/` verschwindet auch im Fehlerfall. | `webspace::ohne_schluessel_beim_hoster_bleibt_das_passwort` |
| E5-6 | Hinweis | „Trennen“ widerruft den Schlüssel nicht. Die Zeile bleibt in `authorized_keys`, der private Schlüssel steckt in älteren Sicherungen. Wer nach einem Verdacht auf Schadsoftware trennt, hielt ihn für unbrauchbar. | Die Frage beim Trennen sagt es und nennt die Zeile `slowautomatics-publisher`; ebenso SICHERHEIT.md › 8, Nutzungsbedingungen › 6 und 12, Datenschutzhinweise › 8. Ein Widerruf von selbst bräuchte beim Trennen eine Verbindung und ein zweites Ersetzen der Datei; siehe „Offen“. | – |
| E5-7 | Hinweis | SICHERHEIT.md nannte das Eintragen in `authorized_keys`, die Suche mit Proben und zurückbleibende Zeilen nicht. Die Rechtstexte nannten „Website ansehen“ nicht, ebenso nicht die Schlüsselzeile beim Löschen und die Ordner der Suche. Die Meldung „eingetragen“ erschien auch, wenn der Schlüssel schon dastand. | SICHERHEIT.md › 8 und 11, Nutzungsbedingungen › 6 und 12 und Datenschutzhinweise › 5 und 8 sind nachgezogen. Die Meldung sagt jetzt, dass der Schlüssel auf dem Webspace steht. | – |

## Geprüft ohne Befund

- **Passwort:**
  - Es geht nur an den bestätigten Host-Schlüssel; die Probe mit dem Schlüssel nutzt denselben.
  - Es steht nur in `Zeroizing`, nie in einer Antwort oder einem Protokoll.
  - Die Oberfläche leert das Feld und zeigt es erst nach dem Bestätigen. Der Kern verlangt die Bestätigung ebenfalls.
- **`authorized_keys`:**
  - Eine Verknüpfung als Datei oder als `.ssh` bricht ab.
  - Ersetzt wird nur unteilbar, mit den Rechten 700/600.
  - Vorhandene Bytes bleiben, das Zeilenende stimmt.
  - Doppel erkennt Publisher an Typ und Schlüssel. Die Zeile entsteht im Programm, also lässt sich nichts einschleusen.
  - Größer als 256 KiB liest Publisher die Datei nicht.
  - Hat Publisher die Datei neu angelegt, räumt es sie auf.
- **Feindliche Pfade:** `absolut_sicher`, `wurzel_pruefen` und der Ausschluss von `/` greifen. Namen aus der Domain gehen durch `pfad_sicher`.
- **Probe:**
  - Name und Inhalt sind zufällig.
  - Ohne Weiterleitungen; der Inhalt muss genau passen.
  - Die Datei wird auf jedem Weg gelöscht.
- **Untergeschobene Sicherung:** UUID im Merkzeichen, age, Signatur und der Abgleich von Name und Manifest verhindern sie.
- **Vorgang „Vom Webspace“:** Er verfällt nach 30 Minuten, beim Abbrechen und bei neuem Verbinden.
- **Schlüsselbund:** Trennen entfernt Passwort und SSH-Schlüssel. Eine Wiederherstellung mit Schlüssel entfernt das gesicherte Passwort.
- **„Website ansehen“:**
  - Die Anfrage nennt keine Adresse. Rechnername und Port prüft Publisher Zeichen für Zeichen, und es öffnet nur bei geprüftem HTTPS unter unveränderter Adresse.
  - `/api/werkstatt` prüft Kopf und Herkunft; die Vorschau darf nicht.
  - Unter macOS und Linux startet ein fester Pfad ohne Shell.
- **Oberfläche:** Alles entsteht über `P.h`. Namen vom Server erscheinen als Text.

## Offen und Restrisiken

- **Kein Widerruf beim Trennen (E5-6):**
  - Publisher entfernt seine Zeile in `authorized_keys` nicht von selbst. Jede Wiederherstellung und jede neue Einrichtung mit Passwort hängt eine weitere an.
  - Ein Widerruf bräuchte beim Trennen eine Verbindung, die fehlen kann, und ein zweites Ersetzen der Datei, das schwerer wöge als die Zeile.
  - Der Betreiber erfährt es beim Trennen und kann die Zeilen selbst löschen.
  - Später wäre denkbar: beim Wiederherstellen vom Webspace die Zeilen derselben Website ersetzen. Dazu müsste der Kommentar die Website nennen.
- **Robustheit, keine Sicherheitsfrage:** `ShellExecuteW` läuft ohne vorheriges `CoInitializeEx`. Das verbreitete `open`-Paket tut dasselbe.
- **Hoster mit Heimat- gleich Web-Ordner:** Dort richtet Publisher keinen Web-Ordner mit `.ssh` mehr ein. Die Meldung rät, beim Hoster einen eigenen Ordner für die Website anzulegen.

## Testergebnisse

- Clippy für Kern (mit `pruefserver`) und Hülle ohne Warnung.
- `cargo test --features pruefserver`: 229 und 241 Tests grün (2 ausgelassen wie bisher).
- Abläufe der Oberfläche: 60 von 60 Teilen grün. Im ersten vollen Lauf erwarteten zwei noch die
  alte Meldung „eingetragen“; nach dem Nachziehen sind sie grün.
- Abnahme mit dem Prüfserver: „Kernablauf bestanden.“
