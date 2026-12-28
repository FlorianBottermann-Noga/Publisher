# Theme „Sentimental“ (ab 0.14.0)

Das Design von SentimentalFramework wird ein
globales Theme des Publishers und dort das Standard-Design. SentimentalFramework nutzt es wie jede
andere Installation, ohne eigene Abweichungen in der Basis; projektbezogen bleiben nur Inhalte und
Einstellungen (Name, Logo bzw. Wortmarke, Texte, Menüs, Farbschema).

## Kurz

- **Kennung** `sentimental`, sichtbarer Name „Sentimental“, eine Gestaltung (Revision 1, seit
  0.14.0). Renderer `darstellung::sentimental` (nur der Rahmen), Stil
  `themes/sentimental/theme.css`, **kein Skript**: Wie „Blatt“ lädt eine neue Installation keine
  Skripte und speichert nichts im Browser.
- **Standard neuer Installationen:** Die Einrichtung setzt Theme „Sentimental“ und das neue
  Farbschema **„klar“** (Weiß `#ffffff`, Schiefer `#24343a`, Petrol `#006b73`;
  `website::themes::STANDARD_THEME`, `STANDARD_SCHEMA`). Bis 0.13 waren es „Blatt“ und „papier“.
- **Bestehende Installationen** behalten ihr Theme und ihre Farben; ein Programmupdate ändert keine
  veröffentlichte Website. Wer wechseln will: Website › Themes › Sentimental, dann
  Website › Farben › Klar (wahlweise), dann veröffentlichen.
- **Alle Inhaltselemente** zeichnet der gemeinsame Aufbau (`darstellung`): Seiten und Bausteine,
  Texte mit allen Auszeichnungen, Blog als Liste oder Karten, Kategorien, Bilder,
  Galerien, das Kopfmenü, der Fuß und das Kontaktformular,
  Wartungs- und Schutzseiten. Das Theme gestaltet sie über
  `theme.css`; die Kacheln, Kachelwahl, KI-Kennzeichnung und strenge CSP bleiben
  wie bei allen Themes.

| Hell, Startseite mit Kacheln | Hell, Text |
|---|---|
| ![Sentimental, Startseite](theme-sentimental/start-1440.jpg) | ![Sentimental, Text](theme-sentimental/text-1440.jpg) |

| Bausteine, hell | Bausteine, dunkel |
|---|---|
| ![Sentimental, alle Bausteine](theme-sentimental/bausteine-1440.jpg) | ![Sentimental, alle Bausteine dunkel](theme-sentimental/bausteine-dunkel.jpg) |

| Blog als Zeitleiste | Text, dunkel | Smartphone (390 px) | 320 px |
|---|---|---|---|
| ![Sentimental, Blog](theme-sentimental/blog-1440.jpg) | ![Sentimental, Text dunkel](theme-sentimental/text-dunkel.jpg) | ![Sentimental, Smartphone](theme-sentimental/bausteine-390.jpg) | ![Sentimental, 320 px](theme-sentimental/bausteine-320.jpg) |

Alle Bilder zeigen die erfundene Beispielwebsite aus `tests/themes_020.rs` (Alex Beispiel) im
Farbschema „klar“, dazu die Seite `/bausteine` mit allen Bausteinen ohne Bild:
`THEMES020_PORT=8766 THEMES020_THEME=sentimental THEMES020_GESTALTUNG=1 THEMES020_SCHEMA=klar THEMES020_BAUSTEINE=1 cargo test --test alle -- --ignored themes_020::vorschau_fuer_bildschirmpruefung --nocapture`
und Chromium (dunkel mit `--force-dark-mode`).

## Was das Theme ausmacht

| Merkmal | Gestaltung | Warum |
|---|---|---|
| Schrift | „Source Serif 4“ (liegt bei Publisher) für Marke, Überschriften, Navigation und Lesetext; Systemgrotesk für Rubriken, Angaben, Tabellen, Knöpfe und den Fuß | wie SentimentalFramework: ruhiger Lesetext, klare kleine Beschriftungen; keine fremden Schriften |
| Wortmarke | ohne Logo der Name in zwei Zeilen, die zweite kursiv in der Akzentfarbe; getrennt am ersten Leerzeichen oder an einem Binnengroßbuchstaben („SentimentalFramework“ → „Sentimental“ / „Framework“); vorgelesen als ganzer Name (`aria-label`); ein Wort bleibt einzeilig | die Marke von SentimentalFramework ohne Bilddatei, in hell und dunkel lesbar; jede andere Website bekommt dieselbe Form aus ihrem Namen |
| Kopf | Marke links, Navigation rechts (Punkte 44 px hoch, aktiv in der Akzentfarbe, die Linie sitzt als Unterstreichung dicht unter dem Wort), feine Linie darunter; unter 820 px steht die Navigation linksbündig unter der Marke | wie SentimentalFramework; ohne Skript und ohne verstecktes Menü, jeder Weg ist sofort sichtbar |
| Rubriken | klein, gesperrt, in Versalien, mit einem Punkt in der Akzentfarbe | die „Eyebrows“ von SentimentalFramework |
| Karten | Fläche in der Grundfarbe, feine Linie, versetzter Schatten ohne Weichzeichner (Karten, Aufruf, Schutz, Kontaktformular) | das Kartenbild von SentimentalFramework; der Versatz bleibt in beiden Farbmodi sichtbar |
| Blog „liste“ | Zeitleiste: feine Linie links, je Text ein Ring in der Akzentfarbe | der Entwicklungsstand („So wächst SentimentalFramework“) als Zeitleiste; ab Etappe 4b gibt es daneben nur „raster“ (Karten) |
| Infokasten, Zitat | Infokasten mit Linie links statt Fläche; Zitat groß in der Serife zwischen zwei Linien, linksbündig und höchstens 46 rem breit; in Beiträgen wie jedes Zitat dort mit Linie links | ruhig, ohne Farbflächen |
| Fuß | „© Jahr Name“, auf Wunsch E-Mail und Telefon, Impressum und Datenschutzerklärung (Links in der Akzentfarbe), Social Media und Hinweis; keine Anmeldung, kein Fußmenü (ab Etappe 4b) | wie SentimentalFramework; Pflichtwege auf jeder Seite |
| Hell und dunkel | dunkel nach der Einstellung des Geräts (`prefers-color-scheme`); Hintergrund `#11191c`, Text `#e5eeef`, der Akzent behält seinen Farbton und wird aufgehellt (OKLCH-Helligkeit 0,8; ältere Browser mischen ihn mit Weiß); kräftige Flächen (Abschnitt „kräftig“, Hintergrund „Akzent“) sind dunkel im Ton des Akzents mit heller Schrift | SentimentalFramework hat beide Modi; jedes Farbschema funktioniert, weil nur Grund und Text ersetzt werden und alles andere aus `basis.css` gemischt ist |

## Hell und dunkel

Die Website folgt der Einstellung des Geräts (`prefers-color-scheme`). Einen Schalter zum Umstellen
hat das Theme bewusst nicht: Er bräuchte ein Skript und müsste die Wahl im Browser speichern;
Publisher-Websites laden aber ohne Anlass keine Skripte und speichern nichts beim Besucher
([DATENSCHUTZ.md](DATENSCHUTZ.md) › Beim Hoster › Die Website). Die bisherige Website von
SentimentalFramework hatte einen Schalter; er entfällt mit der Umschaltung.

`color-scheme` und `meta theme-color` richten sich im Seitenstil nach dem Farbschema; im dunklen
Modus setzt `theme.css` `color-scheme: dark`, damit Formulare und Bildlaufleisten passen.

**Vorschau in Publisher** (ab 1.0.0): Dieselben Regeln gelten auch für `:root[data-farbmodus="dunkel"]`,
und `[data-farbmodus="hell"]` hebt die Regel des Geräts auf (beide mit `:where`, so gewichtig wie
`:root`; ein Test hält die Werte gleich). Das Attribut setzt nur die Vorschau (Website › Aussehen,
„Hell“ und „Dunkel“), nie die Website. **Neutrale Töne** (Flächen, Linien, gedämpfte Schrift) mischt
`basis.css` in OKLab: Chromium verliert beim Mischen zweier fast unbunter Farben in OKLCH den Farbton,
und die dunkle Fassung bekam rötliche Flächen.

**Kräftige Flächen** (Abschnitt „kräftig“, Hintergrund „Akzent“): Hell tragen sie die Farbe der
Knöpfe. Dunkel ist diese Farbe der aufgehellte Akzent; als Fläche wäre sie das Hellste der Seite.
Die dunkle Fassung setzt deshalb `--f-kraeftig` (Akzent mit 40 % im dunklen Grund gemischt, oder
mit fester OKLCH-Helligkeit 0,42, wo der Browser eine Farbe aus einer anderen rechnen kann) und
`--f-auf-kraeftig` (`#e5eeef`); `basis.css` nimmt beide, wenn ein Theme sie setzt. Die aus einer
anderen Farbe gerechneten Werte stehen in einem eigenen `@supports`-Block: Eine zweite Angabe im
selben Block gälte auch in Browsern, die sie nicht verstehen, und die Farbe fiele dort aus.
`kontrast.rs` (`kraeftige_flaechen_der_dunklen_fassung_sind_lesbar`) prüft die Schrift darauf für
den Akzent jedes Schemas und für eigene Akzente (mindestens 4,5 : 1).

## Logo

Ist ein Logo hinterlegt (Website › Rahmen), zeigt das Theme es wie jedes andere
(`aufbau::marke`) statt der Wortmarke. Ein Logo als Bilddatei färbt sich im dunklen Modus nicht
um; die Wortmarke schon. Für SentimentalFramework genügt deshalb der Name als Wortmarke.

## Prüfung

- `tests/theme_sentimental.rs`: neue Installation mit Theme und Schema, Wortmarke in Kopf und Fuß,
  kein Theme-Skript, strenge CSP (Hash des Seitenstils, keine
  Inline-Stile oder -Skripte), Stil ohne fremde Adressen; bestehende Websites behalten ihr Theme;
  einzeilige Wortmarke.
- `darstellung::sentimental` (Einheitstest): Trennung der Wortmarke.
- Alle übrigen Tests der Website laufen ab 0.14.0 mit diesem Theme als Vorgabe der Einrichtung
  (keine Skripte, keine Cookies, nichts Fremdes, Maskierung, Sprachen, KI-Kennzeichnung).
- Bildschirmprüfung mit Chromium bei 320, 390, 1440 und 1920 px, hell und dunkel (Bilder oben):
  Startseite, Text, Blog, alle Bausteine, Kontakt.

## Offen

- Inhalte von SentimentalFramework (Startseite, Beispiele, Entwicklungsstand, Rechtstexte) kommen
  mit dem Migrationswerkzeug (Umbau Schritt 4) als Seiten und Texte in den Publisher.
