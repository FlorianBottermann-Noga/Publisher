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

Der Befehl prüft Signatur und Prüfsumme des Pakets, bevor er etwas installiert. Danach sucht Publisher von
selbst nach Updates und bietet sie an; auch derselbe Befehl aktualisiert es.

**macOS** oder ohne Befehl: das Paket aus den
[Releases](https://github.com/FlorianBottermann-Noga/Publisher/releases/latest) laden und der
[Anleitung](docs/INSTALLATION.md) folgen. Die Pakete tragen keine Signatur von Microsoft oder Apple; was
die Systeme deshalb fragen, steht dort.

## Was Publisher kann

- **Schreiben:** ein Blatt, eine Werkzeugleiste, die Tastenkürzel von Word. Seitenansicht, Druck und PDF
  zeigen dieselben Seiten.
- **Word:** `.docx` öffnen und speichern.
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

**Der Quelltext ist einsehbar, aber nicht frei verwendbar.** Es gilt die
[PolyForm Noncommercial License 1.0.0](LICENSE.md):

| Wer | Darf Publisher nutzen? |
|---|---|
| Privatpersonen, für nicht kommerzielle Zwecke | ja, kostenlos |
| Schulen, Hochschulen und andere Bildungseinrichtungen | ja, kostenlos |
| Gemeinnützige Organisationen | ja, kostenlos |
| Behörden, Gemeinden und öffentliche Verwaltung | ja, kostenlos |
| Unternehmen, Selbstständige und jede andere kommerzielle Nutzung | nur mit schriftlicher Erlaubnis |

Ohne Erlaubnis darf niemand Publisher oder Teile davon verkaufen oder in ein kommerzielles Angebot
übernehmen, auch nicht verändert.

**Kommerzielle Nutzung: bitte vorher fragen.** Florian Bottermann-Noga steht einer kommerziellen Nutzung
grundsätzlich offen gegenüber, möchte aber vorher ausdrücklich kontaktiert und um Einwilligung gebeten
werden: **mail@bottermann-noga.com**. Dieser Hinweis ist noch keine Erlaubnis; sie gilt erst mit einer
schriftlichen Zusage.

Verbindlich ist der Text in [LICENSE.md](LICENSE.md). Bestandteile Dritter stehen unter ihren eigenen
Lizenzen, siehe [DRITTANBIETER.md](DRITTANBIETER.md).

© 2026 Florian Bottermann-Noga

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

Once a day Publisher asks GitHub for a new version; you can turn this off. It only accepts signed updates.

Install with one command:

```powershell
# Windows 10 or 11, in PowerShell
irm https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.ps1 | iex
```

```bash
# Debian, Ubuntu, Linux Mint, Fedora
curl -fsSL https://raw.githubusercontent.com/FlorianBottermann-Noga/Publisher/main/installieren.sh | sh
```

**License:** source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE.md). Free for
personal noncommercial use, education, charitable organizations and government institutions. Any commercial
use, including selling Publisher or parts of it, needs written permission.
The author is open to commercial use in principle, but asks to be contacted expressly beforehand and asked
for consent: mail@bottermann-noga.com.
