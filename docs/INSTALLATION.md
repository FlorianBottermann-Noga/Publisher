# Installation

Ab 1.0.0 ist Publisher ein Programm für Windows, macOS und Linux, die **Werkstatt**. Du schreibst
und gestaltest deine Websites auf deinem Rechner. Ins Netz geht nur, was du veröffentlichst: fertige
Dateien, die Publisher per SFTP auf deinen Webspace lädt. Einen Server richtest du nicht ein: kein
Docker, keine Datenbank beim Hoster, kein offener Port auf deinem Rechner.

## Mit einem Befehl

**Windows 10 oder 11:** PowerShell öffnen (Startmenü, „PowerShell“ tippen) und ausführen:

```powershell
irm https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.ps1 | iex
```

**Linux** (Debian, Ubuntu, Linux Mint, Fedora und verwandte): Terminal öffnen und ausführen:

```bash
curl -fsSL https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.sh | sh
```

Fehlt `curl`, wie auf einem frischen Ubuntu, installiere es zuerst mit `sudo apt install curl`.

Derselbe Befehl **aktualisiert** Publisher später. Beende es vorher, auch im Infobereich. Deine Texte und
Websites bleiben.

Der Befehl holt die neueste Fassung aus den [Releases](https://github.com/FlorianBottermann-Noga/Publisher/releases/latest) und installiert erst, wenn
beides stimmt:

1. **Signatur:** Das Manifest `werkstatt.json` trägt die Signatur von SlowAutomatics (Ed25519). Der
   öffentliche Schlüssel dazu steht im Skript.
2. **Prüfsumme:** Das geladene Paket hat genau den SHA-256-Wert aus dem Manifest.

Stimmt etwas nicht, installiert er nichts und sagt, warum. Administratorrechte bekommt nur das geprüfte
Paket: Windows fragt mit der Benutzerkontensteuerung (Herausgeber: unbekannt), Linux mit deinem Passwort.
Linux braucht zum Prüfen OpenSSL ab 3.0; fehlt OpenSSL, installiert der Befehl es mit.

Installiert Linux gerade noch etwas anderes, auf einem neuen Rechner oft das erste Systemupdate, wartet der
Befehl, bis das fertig ist. Unter Debian, Ubuntu und Linux Mint bricht er nach 10 Minuten ab; dann führst du
ihn später noch einmal aus. Die Sperrdatei der Paketverwaltung löschst du nie von Hand.

Dem Skript selbst vertraust du dabei, weil es über HTTPS aus diesem Repository kommt. Willst du es vorher
lesen: [installieren.ps1](../installieren.ps1), [installieren.sh](../installieren.sh). Für macOS oder ohne
Skript gehst du so vor, wie es ab hier steht.

## Was du brauchst

**Einen Rechner** mit einem dieser Systeme, 64 Bit:

| System | Paket | Anmerkung |
|---|---|---|
| Windows 10 oder 11 (x64) | `Publisher_<fassung>_x64-setup.exe` | Installiert für alle Benutzer des Rechners |
| macOS mit Apple-Chip | `Publisher_<fassung>_aarch64.dmg` | Welcher Chip: Apple-Menü › Über diesen Mac |
| macOS mit Intel-Prozessor | `Publisher_<fassung>_x64.dmg` | |
| Debian, Ubuntu, Linux Mint und verwandte | `Publisher_<fassung>_amd64.deb` | ab Ubuntu 22.04 und Debian 12 |
| Fedora, openSUSE und verwandte | `Publisher-<fassung>-1.x86_64.rpm` | |

Publisher bringt keinen eigenen Browser mit. Das Fenster nutzt die Web-Engine des Systems: WebView2
unter Windows (in Windows 11 eingebaut; fehlt sie, holt das Installationsprogramm sie bei Microsoft),
WebKit unter macOS, WebKitGTK 4.1 unter Linux (holt die Paketverwaltung mit). Schlüssel und
Passwörter legt Publisher in den **Schlüsselbund des Systems**: die Anmeldeinformationsverwaltung unter
Windows, den Schlüsselbund unter macOS, unter Linux einen Dienst für Secret Service (GNOME
Schlüsselbund oder KWallet mit eingeschaltetem Secret Service). Ob er erreichbar ist, zeigt
Einstellungen › Über Publisher (Zustand).

**Zum Veröffentlichen** einen Webspace bei einem Hoster:

- Zugang über **SFTP** (SSH), am besten mit eigenem Schlüssel; ein Passwort geht auch.
- Die Adresse der Website mit **HTTPS** und gültigem Zertifikat.
- Damit die Schutzregeln greifen: ein Webserver, der `.htaccess` beachtet (Apache oder LiteSpeed).
  Ohne sie geht die Website trotzdem online; die Selbstprüfung sagt dann, was fehlt.
- Nur für das Kontaktformular: **PHP 8.1 oder neuer mit `sodium`**.

Was wir bei welchem Hoster geprüft haben, steht in [HOSTER.md](HOSTER.md).

## Das Paket prüfen

Die fünf Pakete jeder Fassung liegen in den [Releases](https://github.com/FlorianBottermann-Noga/Publisher/releases/latest), dazu das Manifest
`werkstatt.json` und seine Signatur `werkstatt.json.sig`. Die Pakete tragen **keine Signatur von Microsoft oder Apple**
(Entscheidung des Betreibers vom 7. Dezember 2026). Deshalb warnen Windows und macOS beim ersten
Start, siehe unten. Ob ein Paket echt ist, zeigt seine Prüfsumme: Sie muss genau dem Wert `sha256`
in `werkstatt.json` entsprechen, beim Eintrag deines Systems.

```powershell
# Windows (PowerShell): Groß- oder Kleinschreibung der Ziffern spielt keine Rolle
Get-FileHash .\Publisher_<fassung>_x64-setup.exe -Algorithm SHA256
```

```bash
# macOS
shasum -a 256 Publisher_<fassung>_aarch64.dmg
# Linux
sha256sum Publisher_<fassung>_amd64.deb
```

Das Manifest selbst ist mit dem Paketschlüssel von SlowAutomatics signiert (Ed25519). Mit OpenSSL ab
3.0 prüfst du es so (unter macOS ist `openssl` LibreSSL und kann das nicht; OpenSSL gibt es dort
etwa über Homebrew). Die Antwort muss „Signature Verified Successfully“ lauten:

```bash
cat > paketschluessel.pub <<'ENDE'
-----BEGIN PUBLIC KEY-----
MCowBQYDK2VwAyEAezhsAUfGLbwmVB9sqaEtwNLhIoEAsijFrC9m1G0D+gY=
-----END PUBLIC KEY-----
ENDE
openssl pkeyutl -verify -pubin -inkey paketschluessel.pub -rawin -in werkstatt.json -sigfile werkstatt.json.sig
```

Derselbe Schlüssel steckt im Programm: Updates nimmt die Werkstatt nur mit dieser Signatur an
(docs/UPDATES.md).

## Windows

1. `Publisher_<fassung>_x64-setup.exe` starten.
2. Windows zeigt „Der Computer wurde durch Windows geschützt“, weil das Paket keine Signatur von
   Microsoft trägt. Auf **Weitere Informationen** klicken, prüfen, dass der Dateiname stimmt, dann
   **Trotzdem ausführen**.
3. Die Benutzerkontensteuerung fragt nach Administratorrechten (Herausgeber: unbekannt). Publisher
   installiert sich nach `C:\Program Files\Publisher\` (im Explorer „Programme“) für alle Benutzer
   des Rechners.
4. Publisher aus dem Startmenü öffnen.

Die Websites liegen je Benutzer in `%LOCALAPPDATA%\Publisher\`. Dieser Ordner wird nicht zwischen
Rechnern abgeglichen, weil eine geöffnete Datenbank das nicht verträgt.

## macOS

1. Die passende `.dmg` öffnen und **Publisher** in den Ordner **Programme** ziehen.
2. Publisher aus „Programme“ öffnen. Beim ersten Mal meldet macOS, dass es Publisher nicht prüfen
   kann, weil das Programm nicht von Apple beglaubigt ist. Auf **Fertig** klicken.
3. **Systemeinstellungen › Datenschutz & Sicherheit** öffnen und nach unten zum Abschnitt
   „Sicherheit“ blättern. Dort steht, dass Publisher blockiert wurde: **Dennoch öffnen** wählen und
   mit Passwort oder Touch ID bestätigen. Unter macOS 14 und älter geht es auch so: im Finder mit
   gedrückter Ctrl-Taste auf Publisher klicken, **Öffnen**, dann noch einmal **Öffnen**.

Das ist einmal je Fassung nötig. Die Websites liegen in `~/Library/Application Support/Publisher/`.

## Linux

Im Ordner mit dem Paket (die Paketverwaltung holt die Web-Engine und was sonst fehlt):

```bash
# Debian, Ubuntu und verwandte
sudo apt install ./Publisher_<fassung>_amd64.deb
# Fedora und verwandte
sudo dnf install ./Publisher-<fassung>-1.x86_64.rpm
```

Publisher steht danach im Programmmenü, oder du startest es mit `publisher`. Für das Symbol im
Infobereich (Weiterlaufen im Hintergrund) bringt das .deb `libayatana-appindicator3` gleich mit, das
.rpm empfiehlt `libayatana-appindicator-gtk3`; fehlt es, beendet Schließen das Programm. Die Websites liegen in `~/.local/share/publisher/`.

**Word-Dokumente mit Publisher öffnen:** Klicke in der Dateiverwaltung mit der rechten Maustaste auf eine
Word-Datei, wähle **Öffnen mit …** und dann **Publisher**. Soll Publisher diese Dateien immer öffnen, schalte
im selben Fenster **Immer für diesen Dateityp verwenden** ein. Das geht je Dateityp: `.docx`, `.doc`, `.odt`
und `.rtf`. Das Dokument wird ein Text im Editor; danach fragt Publisher, ob das Original auch in die
Bibliothek soll. Die Datei selbst bleibt, wie sie ist. Als Word-Datei speicherst du den Text über
**Exportieren › Als Word speichern …**.

**Aktualisieren:** Gibt es eine neue Fassung, steht unten in der Seitenleiste **Update … installieren**. Ein
Klick genügt; Linux fragt nach deinem Passwort, und Publisher startet neu. Ohne Publisher geht es mit dem
Installationsbefehl von oben.

## Der erste Start

Die **Sprache von Publisher** wählst du oben rechts im Menü, auf jedem Schritt. Die Einrichtung
hat zwei Schritte:

1. **Grundeinrichtung:**
   - **Dein Name** (freiwillig): Damit begrüßt dich Publisher, und deine erste Website heißt so.
   - **Anrede:** Du oder Sie (auf Französisch und Spanisch ebenso; auf Englisch gibt es keine Wahl).
   - **Speicherort für deine Daten:** Ohne eigene Wahl liegen die Websites im Ordner von Publisher
     (siehe oben je System). Einen anderen Ordner wählst du nur jetzt, etwa auf einem zweiten
     Laufwerk. Nimm keinen Cloud-Ordner (OneDrive, Dropbox, iCloud und andere) und kein
     Netzlaufwerk; Publisher lehnt sie ab, soweit es sie erkennt. Den gewählten Ordner gibt Publisher
     nur deinem Benutzerkonto frei.
   - **Zustimmung:** „Ich stimme den Nutzungsbedingungen zu und habe die Datenschutzhinweise
     gelesen.“ Beide Texte öffnen sich über die Links im Satz. Ohne Haken geht es nicht weiter.
2. **Dein Wiederherstellungsschlüssel:** Publisher verschlüsselt alle Sicherungen. Lesen kann sie nur,
   wer diesen Schlüssel hat. Er steht nur dieses eine Mal auf dem Bildschirm. Kopiere ihn in deinen
   Passwortmanager oder drucke ihn aus, bewahre ihn getrennt vom Rechner auf und bestätige das. Er
   gilt für alle Websites dieser Werkstatt.

Mit **Weiter zu Schritt 2** legt Publisher deine erste Website selbst an, mit deinem Namen oder als
„Meine Website“. Mit **Los geht’s** öffnet sich danach die Schreibwerkstatt. Adresse im Netz, Theme
und Webspace stellst du später in der App ein (Website › Angaben, Website › Aussehen,
Website › Webspace). Weitere Websites legst du über „Website
wechseln“ an. Name und Anrede änderst du unter Einstellungen › Du und Publisher.

Ändern sich mit einem Update die Nutzungsbedingungen oder die Datenschutzhinweise, fragt Publisher
beim nächsten Start noch einmal nach deiner Zustimmung.

Hast du schon eine Sicherung, etwa beim Umzug auf einen neuen Rechner, wähle in Schritt 1 unten
links **Aus einer Sicherung wiederherstellen …** und dann **Aus einer Sicherungsdatei …** (eine
`.age`-Datei) oder **Vom Webspace (Notfallsicherung) …** (die Notfallsicherung im Ordner
`publisher/` deines Webspace). Auch dafür braucht es vorher den Haken bei der Zustimmung. Beides
braucht den Wiederherstellungsschlüssel. Einzelheiten: [SICHERUNG.md](SICHERUNG.md).

Publisher läuft je Benutzer nur einmal. Ein zweiter Start holt das Fenster des laufenden Publisher
nach vorn.

## Sicherungen

Jede Website sichert sich selbst, solange Publisher läuft. Wähle beim Einrichten oder unter **Einstellungen ›
Sicherung und Schlüssel** einen Ordner auf einem anderen Datenträger, etwa einer externen Festplatte. Ohne ihn liegen die
Sicherungen neben der Website und gehen mit dem Rechner verloren. Mehr in
[SICHERUNG.md](SICHERUNG.md).

## Den Webspace verbinden

Unter **Website › Webspace** führt ein Assistent in drei Schritten. Die Angaben findest du in der
Verwaltung deines Hosters, meist unter SFTP oder SSH.

1. **Adresse und Zugang.** Die Adresse der Website, Rechner, Port (meist 22) und Benutzer.
2. **Webspace bestätigen und anmelden.** Publisher verbindet sich und zeigt den Fingerabdruck des
   Servers (`SHA256:…`). Vergleiche ihn Zeichen für Zeichen mit der Angabe des Hosters. Erst
   „Stimmt mit der Angabe des Hosters überein“ merkt ihn; ein anderer Fingerabdruck bricht später
   jede Verbindung ab. Erst danach fragt Publisher nach dem Passwort. Mit ihm meldet es sich einmal
   an, trägt seinen eigenen SSH-Schlüssel auf dem Webspace ein (`.ssh/authorized_keys`) und vergisst
   das Passwort. Nimmt der Webspace keine Schlüssel an, liegt das Passwort im Schlüsselbund. Wer den
   Schlüssel lieber selbst beim Hoster einträgt, wählt „Schlüssel selbst eintragen“.
3. **Web-Ordner und Übertragung.** Publisher legt eine Probedatei in die üblichen Ordner
   (`public_html`, `htdocs`, `www`, `html`, `httpdocs`, ein Ordner mit dem Namen der Domain) und ruft
   sie über die Adresse ab; wo sie erscheint, liegt der Web-Ordner. Findet es keinen, wählst du ihn
   selbst. Liegt dort schon etwas, zeigt Publisher es und verschiebt es erst nach deiner Bestätigung
   in eine Quarantäne. Daneben (oder, wenn das nicht geht, darin) entsteht der Ordner `publisher/`
   für Notfallsicherungen und Briefe; der Webserver gibt ihn nicht heraus. Antwortet die Adresse
   nicht über HTTPS, sagt der Schritt, was beim Hoster zu tun ist: Ohne HTTPS überträgt Publisher
   nichts.

Danach zeigt die Seite nur noch, ob die Website online ist, wann sie übertragen, geprüft und
gesichert wurde, und gegebenenfalls eine Meldung mit genau einer Handlung. Alles Weitere steht
eingeklappt unter „Einzelheiten für Fachleute“.

Danach überträgt **Veröffentlichen** die Website. Nach jeder Übertragung prüft Publisher die Website
über ihre Adresse (HTTPS, Sicherheitsköpfe, gesperrte Dateien) und zeigt das Ergebnis in einfachen
Sätzen. Was dabei geschützt wird, steht in [SICHERHEIT.md](SICHERHEIT.md).

### Cloudflare Pages statt eines Webspace

Hast du keinen Webspace, aber ein Konto bei Cloudflare, wählst du unter **Website › Webspace** oben
„Cloudflare Pages“.

1. **Konto-ID.** Sie steht bei Cloudflare unter „Workers und Pages“ als „Account ID“. Du kannst auch die
   Adresse der Seite aus dem Browser einfügen.
2. **Projekt.** Der Name eines Projekts bei Cloudflare Pages, etwa `meine-website`. Gibt es ihn noch
   nicht, legt Publisher das Projekt auf Wunsch an. Zeigt es schon eine andere Website, fragt Publisher,
   bevor es sie ersetzt.
3. **API-Token.** Lege es bei Cloudflare unter „Mein Profil › API-Token“ an („Benutzerdefiniertes
   Token“), mit nur einem Recht: Konto, Cloudflare Pages, Bearbeiten, und nur für dein Konto. Cloudflare
   zeigt es einmal. Publisher merkt es sich im Schlüsselbund.

Danach überträgt **Veröffentlichen** auch hier jede Änderung von selbst. Ohne eigene Domain steht die
Website unter `<projekt>.pages.dev`. Deine Domain trägst du bei Cloudflare im Projekt unter
„Benutzerdefinierte Domänen“ ein und in Publisher unter **Website › Angaben**.

Kontaktformular, Passwort für die ganze Website, Notfallsicherung und Abgleich gibt es dort nicht. Der
Vergleich steht in [HOSTER.md](HOSTER.md).

## Das Kontaktformular

Ein Kontaktformular fügst du als Abschnitt in eine Seite ein. Mit der Website kommt dann das Skript
`briefkasten.php` auf den Webspace. Es nimmt Briefe an, verschlüsselt sie sofort und legt sie
in `publisher/` ab; lesen lassen sie sich nur auf deinem Rechner. Publisher holt sie ab
und zeigt sie unter **Briefkasten**. Vor dem ersten Einsatz prüft eine Probe, ob PHP und `sodium` beim
Hoster da sind. Das Formular schaltet sich erst frei, wenn die Probe gelungen ist.

## Updates

Publisher sucht kurz nach dem Start und dann einmal am Tag bei GitHub nach einer neuen Fassung. Gibt es
eine, steht unten in der Seitenleiste „Publisher … ist da“. Der Hinweis führt zu **Einstellungen ›
Updates**; dort lädst du das Paket und installierst es. Publisher nimmt nur an, was die Signatur von
SlowAutomatics trägt. Die Suche lässt sich dort ausschalten. Mehr in [UPDATES.md](UPDATES.md).

Unter Windows und Linux aktualisiert auch der Befehl vom Anfang.
Von Hand: das neue Paket wie oben prüfen und über die alte Fassung installieren, unter macOS die alte
in „Programme“ ersetzen. Vorher Publisher beenden, auch im Infobereich. Die Websites bleiben, wo sie
sind.

## Deinstallieren

Publisher löscht beim Deinstallieren keine Website.

- **Windows:** Einstellungen › Apps › Installierte Apps › Publisher › Deinstallieren. Das Feld
  „Lösche die Anwendungsdaten“ betrifft nur den Zwischenspeicher der Web-Engine
  (`%LOCALAPPDATA%\com.slowautomatics.publisher\`), nicht `%LOCALAPPDATA%\Publisher\`.
- **macOS:** Publisher aus „Programme“ in den Papierkorb legen.
- **Linux:** `sudo apt remove publisher` beziehungsweise `sudo dnf remove publisher`.

Willst du auch die Websites loswerden, sichere zuerst, was du behalten möchtest. Lösche dann den
Ordner der Werkstatt (siehe oben je System), einen in der Einrichtung gewählten Speicherort für deine
Daten und im Schlüsselbund des Systems die Einträge „SlowAutomatics Publisher“.
