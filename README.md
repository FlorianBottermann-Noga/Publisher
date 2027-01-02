# SlowAutomatics Publisher

Eine ruhige Schreibwerkstatt mit eigener Website, in einem Programm für Windows, macOS und Linux.
Du schreibst auf deinem Rechner, druckst oder speicherst als Word oder PDF. Wenn du willst, macht
Publisher aus deinen Texten eine Website.

*[English summary](#english)*

![Der Editor: ein weißes Blatt mit einer einzigen Werkzeugleiste](docs/bilder/schreiben.png)

## Installieren

**Windows 10 oder 11:** PowerShell öffnen und ausführen:

```powershell
irm https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.ps1 | iex
```

**Linux** (Debian ab 12, Ubuntu ab 22.04, Linux Mint, Fedora): Terminal öffnen und ausführen:

```bash
curl -fsSL https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.sh | sh
```

Fehlt `curl`, wie auf einem frischen Ubuntu, installiere es zuerst mit `sudo apt install curl`.

Der Befehl prüft Signatur und Prüfsumme des Pakets, bevor er etwas installiert. Danach sucht Publisher von
selbst nach Updates und installiert sie mit einem Klick; auch derselbe Befehl aktualisiert es.

**macOS** oder ohne Befehl: das Paket aus den
[Releases](https://github.com/FlorianBottermann-Noga/Publisher/releases/latest) laden und der
[Anleitung](docs/INSTALLATION.md) folgen. Die Pakete tragen keine Signatur von Microsoft oder Apple; was
die Systeme deshalb fragen, steht dort.

## Was Publisher kann

- **Schreiben:** ein Blatt, eine Werkzeugleiste, die Tastenkürzel von Word. Seitenansicht, Druck und PDF
  zeigen dieselben Seiten. Vor dem Schließen fragt Publisher, ob es deine Änderungen speichern soll.
- **Gestalten:** Aus deinem Text macht Publisher Überschriften, Listen, Karten, Infokästen, Schritte und mehr, nach
  festen Regeln und mit Vorschau. Jedes Wort bleibt.
- **Word:** `.docx`, `.doc`, `.odt` und `.rtf` öffnen, als `.docx` speichern. Unter Linux auf Wunsch als
  Standardprogramm für diese Dateien.
- **Bibliothek:** Bilder, Dokumente und Filme an einem Ort.
- **Website, wenn du sie willst:** sechs Themes, fertige Abschnitte zum Zusammenstellen, Blog und
  Kontaktformular. Publisher überträgt die fertigen Dateien per SFTP auf deinen Webspace.
- **Gute Schriften:** 23 Schriften für Überschriften und Text, darunter Inter, Literata und Fraunces. Alle
  liegen bei Publisher und auf deinem Webspace; nichts lädt von Google Fonts.
- **Vier Sprachen:** Deutsch, Englisch, Französisch und Spanisch.

![Eine Seite der Website im Editor, wie sie später aussieht](docs/bilder/website.png)

## Was Publisher anders macht

- **Kein Konto, keine Cloud, keine KI, keine Werbung.** Deine Texte bleiben auf deinem Rechner, bis du sie
  veröffentlichst. Publisher sendet keine Nutzungsdaten. Es fragt nur einmal am Tag bei GitHub nach einer
  neuen Fassung; das lässt sich ausschalten.
- **Die Website ist einfach und schnell:** fertige Dateien ohne Datenbank, ohne Cookies und ohne Schriften
  oder Skripte von fremden Servern.
- **Verschlüsselt:** Sicherungen, Nachrichten aus dem Kontaktformular und auf Wunsch einzelne Beiträge.

Was Publisher genau verspricht und wo die Grenzen liegen, steht in [docs/SICHERHEIT.md](docs/SICHERHEIT.md).
Bei echten Hostern ist es noch nicht erprobt; den Stand nennt [docs/HOSTER.md](docs/HOSTER.md).

## Lizenz

© 2026 Florian Bottermann-Noga. **Publisher ist Open Source** und steht unter der [GNU General Public
License, Version 3](LICENSE) (GPL-3.0-only).

- **Nutzen:** Jeder darf Publisher kostenlos nutzen, privat wie beruflich, auch in Unternehmen und
  Behörden.
- **Ansehen und ändern:** Der Quelltext liegt offen. Du darfst ihn lesen, ändern und weiterverwenden.
- **Weitergeben:** Du darfst Publisher weitergeben, auch verändert und auch gegen Geld. Dann gehören die
  GPL 3 und der Quelltext dazu, und Änderungen müssen erkennbar sein.

Das gilt auch für alle früheren Versionen in diesem Repository, selbst wenn dort noch die PolyForm
Noncommercial License steht. Diese Zusammenfassung ist keine Lizenz: Verbindlich ist der englische Text
in [LICENSE](LICENSE). Der [Haftungsausschluss](#haftungsausschluss) ergänzt ihn (Abschnitt 7 a der GPL).

Deine Texte und deine fertige Website gehören dir. Als zusätzliche Erlaubnis nach Abschnitt 7 der GPL
darfst du alles, was Publisher für deine Website erzeugt, ohne Bedingungen verwenden und weitergeben,
auch die Theme-Dateien und `briefkasten.php` darin. Bestandteile Dritter stehen unter ihren eigenen
Lizenzen, siehe [DRITTANBIETER.md](DRITTANBIETER.md).

## Privates Projekt

Publisher ist ein rein privates Projekt von Florian Bottermann-Noga. Es ist außerhalb seiner Arbeitszeit
und ausschließlich mit privaten Ressourcen entstanden und hat nichts mit seiner beruflichen Tätigkeit in
der öffentlichen Verwaltung zu tun.

## Haftungsausschluss

Florian Bottermann-Noga hat Publisher nach bestem Wissen und Gewissen entwickelt, getestet und optimiert,
auch mit Hilfe von künstlicher Intelligenz. Trotzdem kann der Code Fehler enthalten. **Du nutzt Publisher
auf eigenes Risiko.** Sichere deine Daten regelmäßig und prüfe wichtige Ergebnisse selbst.

Publisher wird kostenlos und ohne Gewähr bereitgestellt. Die Haftung für Schäden aus der Nutzung ist
ausgeschlossen, soweit das Gesetz das zulässt, etwa für Schäden durch Fehler im Code, Datenverlust,
Ausfälle oder falsche Ergebnisse.

Nicht ausgeschlossen ist die Haftung bei Vorsatz und grober Fahrlässigkeit, bei Verletzung von Leben,
Körper oder Gesundheit, für arglistig verschwiegene Mängel sowie nach dem Produkthaftungsgesetz und
anderen zwingenden Vorschriften.

Die Einzelheiten stehen in den Nutzungsbedingungen, denen du beim ersten Start zustimmst (Abschnitt
„Gewährleistung und Haftung“). Für das installierte Programm gehen sie diesem Hinweis vor.

## Hilfe und Beiträge

- **Fehler oder Wunsch?** Lege ein Issue an, bitte ohne persönliche Daten.
- **Sicherheitslücke?** Bitte nicht öffentlich, sondern wie in [SECURITY.md](SECURITY.md) beschrieben.
- **Code beitragen?** Bitte erst per E-Mail absprechen. Ohne Vereinbarung über die Rechte kann ich Pull
  Requests nicht übernehmen.

## Kontakt

Florian Bottermann-Noga<br>
Im Hufschmied 8<br>
45894 Gelsenkirchen<br>
Nordrhein-Westfalen, Deutschland

E-Mail: [mail@bottermann-noga.com](mailto:mail@bottermann-noga.com)<br>
Website: [bottermann-noga.com](https://bottermann-noga.com)

## Dokumentation

- [Installation, erster Start und Webspace](docs/INSTALLATION.md)
- [Sicherung und Wiederherstellung](docs/SICHERUNG.md)
- [Updates](docs/UPDATES.md)
- [Datenschutz](docs/DATENSCHUTZ.md)
- [Neuerungen](NEUERUNGEN.md)

## Für die Entwicklung

Publisher besteht aus einem Kern in Rust, einem Fenster mit Tauri und einer Oberfläche in einfachem
JavaScript. Die Arbeitsregeln stehen in [AGENTS.md](AGENTS.md), der Aufbau in
[docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md), die Befehle der Oberfläche in [docs/BEFEHLE.md](docs/BEFEHLE.md).

```bash
cargo test --locked --workspace                       # Kern und Programm
node werkzeuge/oberflaeche-pruefen.mjs --nur-pruefen  # Oberfläche
python3 tests/oberflaeche/ablauf.py -j 4              # Abläufe der Oberfläche (Playwright)
cargo run -p publisher-werkstatt                      # Publisher aus dem Quelltext starten
```

`werkzeuge/neueste-fassung.ps1 -Einrichten` (Windows 11) und `werkzeuge/neueste-fassung.sh --einrichten`
(Linux) legen eine Verknüpfung an, die jedes Mal den neuesten Stand von `main` holt, baut und startet. Der
Entwicklungsbau hat einen eigenen Datenordner und berührt ein installiertes Publisher nicht.

## English

Publisher is a calm writing app with an optional website builder for Windows, macOS and Linux. You write on
your own computer, print or export to Word and PDF, and, if you like, publish your texts as a static website
via SFTP. No account, no cloud, no AI, no tracking. The interface speaks English, German, French and
Spanish; the documentation is in German.

Once a day Publisher asks GitHub for a new version; you can turn this off. It only accepts signed
updates and installs them with one click.

Install with one command:

```powershell
# Windows 10 or 11, in PowerShell
irm https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.ps1 | iex
```

```bash
# Debian, Ubuntu, Linux Mint, Fedora
curl -fsSL https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.sh | sh
```

If `curl` is missing, as on a fresh Ubuntu, install it first with `sudo apt install curl`.

**License:** Publisher is open source under the [GNU General Public License, version 3](LICENSE)
(GPL-3.0-only): anyone may use, study, change and share it, commercially too. Whoever passes it on,
changed or not, has to do so under the GPL 3 and with the source code. This also applies to all earlier
versions in this repository. Your texts and your website are yours. As an additional permission under
section 7 of the GPL, you may use and pass on everything Publisher generates for your website without
conditions, including the theme files and `briefkasten.php` in it.

**Private project:** Publisher is a purely private project by Florian Bottermann-Noga. It was created
outside his working hours, using private resources only, and has nothing to do with his professional work
in public administration.

**Disclaimer:** Florian Bottermann-Noga has developed, tested and optimised Publisher to the best of his
knowledge and belief, also with the help of artificial intelligence. The code may still contain errors.
**You use Publisher at your own risk.** Back up your data regularly and check important results yourself.

Publisher is provided free of charge and without warranty. Liability for damage arising from its use is
excluded as far as the law allows, for example for damage caused by errors in the code, data loss,
outages or wrong results.

Liability is not excluded for intent and gross negligence, for injury to life, body or health, for
defects that were fraudulently concealed, or under the German Product Liability Act and other mandatory
law. If the language versions differ, the German one applies.

The details are in the terms of use that you accept at the first start. For the installed program they
take precedence over this note.
