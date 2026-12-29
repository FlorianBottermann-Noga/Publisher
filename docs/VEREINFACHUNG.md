# Vereinfachung: Publisher nach dem KISS-Prinzip

Stand 8. 12. 2026. Ein Umsetzungsplan auf Wunsch des Betreibers: „noch einmal ganz unvoreingenommen an
die bisherige Entwicklung“, gemessen an der Vision. Grundlage ist der Zweig `fassung-1.0.0` (Commit
`261ffe56`). Für den Plan habe ich den Kern, die Oberfläche mit allen Orten und die Abläufe Schreiben,
Gestalten und Veröffentlichen durchgesehen. Die Oberfläche habe ich in der Vorschau mit Attrappe
geprüft, die Darstellung der Websites anhand der Bildschirmfotos aus den Tests.

> **Vision.** Eine minimalistische und maximal einfach zu bedienende lokale Schreibwerkstatt nach dem
> KISS-Prinzip, mit hervorragenden Textbausteinen (visuelle Elemente für ansprechende Layouts) und
> einer extrem einfachen Veröffentlichung über eine Website.

`docs/SICHERHEIT.md` gilt weiter vorrangig. Der Plan nimmt keinen Schutz weg. Er macht den Schutz nur
leiser: Was heute als Bericht, Schalter oder Fachbegriff vor der Person steht, läuft künftig im
Hintergrund und meldet sich nur, wenn etwas zu tun ist. Eine einzige vorgeschlagene Änderung am
Sicherheitskonzept ist ausdrücklich als Entscheidung markiert (V7).

## 1 Kurzfassung

Publisher ist solide gebaut, aber für eine Person mit einer Website zu breit. Das liegt nicht an
einzelnen Seiten, sondern an der Grundform.

- **Zwei Welten für Inhalte.** Texte entstehen in der Schreibwerkstatt, Seiten in einem zweiten
  Editor unter Website › Seiten. Die Startseite hat zusätzlich Kacheln, der Blog Schalter je Text.
  Es gibt zwei Bausteinsysteme mit 27 und 19 Einträgen, teils gleich benannt, aber verschieden
  gespeichert und verschieden dargestellt.
- **Veröffentlichen in fünf Stufen.** Revision, Vormerken, Stand, Ausgabe und Hochladen sind
  sichtbare Schritte. Dazu kommen Einstellungen, die „sofort“ wirken. Das Vormerken stammt aus der
  Zeit mit Redaktion und Freigabe („wenn jemand sie vormerkt“).
- **Schutz als Armaturenbrett.** Selbstprüfung, Abgleich, Notfallsicherung, Quarantäne, Diagnose und
  Protokoll haben je eigene Abschnitte und Knöpfe an vier Orten.
- **Altlasten.** Code für mehrsprachige Inhalte ist ausgeblendet, aber noch da. Dazu kommen
  eingefrorene „Gestaltungen 1“ für Websites, die es nach E7 nicht gibt, Leseansicht und Anmerkungen
  für PDFs in der Bibliothek sowie drei Papierkörbe mit drei Fristen.

Der Plan führt Publisher in acht Etappen (0 bis 7) zu dieser Form:

1. **Drei Bereiche:** Texte, Bilder, Website.
2. **Ein Inhaltstyp:** Jede Seite und jeder Beitrag ist ein Text, mit einem Editor und einer
   Bausteinbibliothek.
3. **Ein Knopf** „Veröffentlichen“, der immer sichtbar ist und alles erledigt.
4. **Ein Assistent** „Website online bringen“ statt vier Einrichtungsschritten an zwei Orten.
5. **Stiller Schutz:** eine Statuskarte; Einzelheiten eingeklappt für Fachleute.
6. **Weniger, aber hervorragend:** etwa 16 sorgfältig gestaltete Bausteine und vier kuratierte
   Themes.

Jede Etappe ist für sich lieferbar, alle Tests bleiben grün, und jede Etappe entfernt mindestens so
viel, wie sie hinzufügt.

## 2 Messbare Ziele

| Größe | Heute | Nach Etappe 4 | Nach Etappe 5 | Nach Etappe 6 | Nach Etappe 7 | Ziel |
|---|---|---|---|---|---|---|
| Orte der Navigation (Seitenleiste, Einstellungen, Hilfe) | 33, dazu 13 Reiter | 23, keine Reiter | 23, keine Reiter | 18 nach derselben Zählung, davon 4 nur Abschnitte der einen Einstellungsseite (also 14 Seiten); keine Reiter | 17 (13 Seiten und 4 Abschnitte der Einstellungsseite); Bilder ist eine Seite statt drei; keine Reiter | höchstens 12, höchstens 4 Reiter |
| Bereiche eines Texts | 5 (Editor, Einordnung, Versionen, Veröffentlichung, Einstellungen) | 1 Editor mit Seitenfeld „Angaben“, Verlauf als Fenster | wie nach 4 | wie nach 4 | wie nach 4 | 1 Editor mit Seitenfeld „Angaben“, Verlauf als Fenster |
| Fragen vor dem ersten Wort eines neuen Texts | 4 (Titel, „Worum geht es?“, Kategorie, Schlagworte) | 0 | 0 | 0 | 0 | 0 |
| Bausteinsysteme / Einträge der Palette | 2 / 27 + 19 | 1 / 20 | 1 / 20 | 1 / 20 | 1 / 20 | 1 / etwa 16 |
| Schritte, bis ein geänderter Text online ist | Vormerken je Text, dann „Veröffentlichen“ und „Jetzt veröffentlichen“ | 1 Knopf, 1 Bestätigung | 1 Knopf, 1 Bestätigung | 1 Knopf, 1 Bestätigung | 1 Knopf, 1 Bestätigung | 1 Knopf, 1 Bestätigung |
| Erstes Mal online (Pflichtweg) | etwa 6 Felder, 7 Entscheidungen, 4 Orte, 2 Ausflüge ins Hoster-Panel | 3 Schritte auf der Übersicht, davon 2 Pflicht (Angaben, Webspace); der Assistent folgt mit Etappe 5 | 3 Schritte auf der Übersicht; der Webspace als Assistent mit 3 Feldern (Rechner, Benutzer, Passwort; Adresse aus den Angaben, Port vorbelegt), 1 Bestätigung (Fingerabdruck), Web-Ordner von selbst; 1 Ausflug (Zugang und Fingerabdruck beim Hoster nachsehen) | wie nach 5 | wie nach 5 | 1 Assistent, höchstens 5 Felder, höchstens 1 Ausflug |
| Orte, an denen man den Zustand verfolgt | 4 (Übersicht, Webspace, Diagnose, Protokoll) | unverändert 4 (Etappen 5 und 6) | Statuskarte unter Webspace, dieselbe Meldung in der Übersicht; Diagnose und Protokoll folgen mit Etappe 6 | 2: die Statuskarte unter Webspace (dieselbe Meldung in der Übersicht) und Einstellungen › Über Publisher (Zustand nur mit Abweichungen, Diagnosebericht, Protokoll eingeklappt) | wie nach 6 | 1 Statuskarte |
| Begriffe, die man kennen muss | etwa 40 | nicht neu gezählt | nicht neu gezählt | nicht neu gezählt (Aufbewahrung entfällt) | nicht neu gezählt (Schlagworte entfallen) | etwa 10: Text, Baustein, Bild, Website, Seite, Beitrag, Aussehen, Webspace, Veröffentlichen, Wiederherstellungsschlüssel |
| Befehle des Kerns | 146 | 135 | 136 (ohne `webspace_ssh_schluessel_entfernen`, dazu `webspace_ordner_finden` und `werkstatt_website_ansehen`) | 131 (ohne `papierkorb_frist_setzen`, `betrieb_status`, `sicherung_stand`, `sicherung_loeschen`, `sicherung_einstellungen_setzen`) | 121 (ohne `bibliothek_suchen`, `bibliothek_datei_lesen`, `bibliothek_anmerkung_setzen`, `bibliothek_markieren`, die vier `tag_*`, `begriff_farbe_setzen` und `website_bilder`) | etwa 90 |
| Deutsche Textschlüssel der Oberfläche | etwa 2 900 (mal 4 Sprachen, dazu die Sie-Schicht) | 1 749 (gleich gezählt am Ausgangsstand 2 242: −22 %) | 1 727 | 1 668 | 1 623 | etwa 1 900 |

Die Zahlen „heute“ habe ich gezählt. Die Zielzahlen sind Schätzungen; die Abnahme jeder Etappe misst
sie nach. „Nach Etappe 4“ (9. 12. 2026): Orte sind die Einträge des Navigationsregisters (`P.nav.alle`)
ohne die Gruppenknoten; Befehle die Tabellen `BEFEHLE` unter `src/` (wie `werkzeuge/oberflaeche-pruefen.mjs`);
Textschlüssel die Schlüssel unter `de` aller `P.texte` der Oberfläche, ohne Hilfe und Sie-Schicht. „Nach Etappe 5“, „Nach Etappe 6“ und „Nach Etappe 7“ (10. 12. 2026) ebenso gezählt. Die
frühere Schätzung „etwa 2 900“ lag über dieser Zählung; das Ziel gilt relativ (minus 35 Prozent, also
etwa 1 460).

## 3 Bestand: was ich vorgefunden habe

### 3.1 Umfang

- **Kern:** Rust, 43 000 Zeilen. 146 Befehle, 31 Tabellen je Website.
- **Oberfläche:** 20 500 Zeilen JavaScript und rund 3 000 Zeilen eigenes CSS; die übrigen rund
  16 700 CSS-Zeilen sind die Symbolschrift.
- **Tests:** 32 000 Zeilen. **Dokumente:** 7 500 Zeilen.
- **Größte Dateien:**
  - `werkstatt.rs` 3 074, `website/darstellung.rs` 2 483, `betrieb/sicherung.rs` 2 439;
  - `seiten/website.js` 2 905, `seiten/text.js` 2 090.

### 3.2 Inhalte: zwei Welten und drei Wege zur Startseite

- **Texte** (Schreibwerkstatt): Manuskript als A4-Blätter mit Zoom und Doppelseite. 27 Bausteine in 5
  Reitern. Daraus werden Blogbeiträge.
- **Seiten** (Website › Seiten): ein zweiter Editor mit Abschnitten und Live-Vorschau, 19 Bausteine,
  eigene Liste mit Pfad und Status.
- **Startseitenkacheln** (Gestaltung): bis 48 Kacheln, dazu die Bausteine Aufmacher, Kartenraster
  und Textliste, die Ähnliches tun.
- **Gleicher Name, andere Daten:** Zitat, Tabelle und Spalten sind in beiden Systemen verschieden
  gespeichert (`bloecke.rs:7`). Karten heißen im Text `.textsammlung-karten`, auf Seiten `.karte`.
- **Editor und Website zeigen Verschiedenes:**
  - „Bild + Text“ steht im Editor nebeneinander, auf der Website nur als Bild mit Bildunterschrift
    (`darstellung.rs:1417`).
  - In Atelier, Gestaltung 1, verschwindet der Text ganz.
  - Die Vorschau eines Texts zeichnet JavaScript nach, nicht der Renderer; Karten, Kennzahlen, Fragen
    und Zeitleiste erscheinen darin leer.
- **Scheinvielfalt in der Palette:**
  - Acht Einträge (Bildfolge, Bildstreifen, Bilddialog, Bildmoment, Bildraster 4/6/9, Bilderzählung)
    sind ein einziger Baustein `bildfolge` mit Vorbelegung.
  - Randnotiz ist ein Infokasten, Kapitelauftakt eine Überschrift, Vergleich zwei Spalten.
  - Trennlinie und Seitenumbruch geben dasselbe `<hr>` aus.
- **Es fehlt:**
  - In Texten: Aufmacher, Aufruf mit Knopf.
  - Überall: Karten mit Bild und Link, drei Spalten, ein farbiger oder vollbreiter Abschnitt,
    aufklappbare Fragen, Seitenvorlagen.
  - Die neuen Textbausteine (Karten, Kennzahlen, Zeitleiste, Fragen) nutzen keine Theme-Farben
    (`themes/textbausteine.css`, 27 Zeilen).
- **Neuer Text:** Ein Fenster fragt Titel, „Worum geht es?“, Kategorie und Schlagworte, bevor man
  schreiben kann.

### 3.3 Veröffentlichen: fünf Stufen und zwei Wirkmodelle

- **Ein Text:** Fassung prüfen → Revision vormerken (wahlweise „Erscheint am“) → Website
  veröffentlichen, auf einer eigenen Seite des Texts. Parallel schaltet Website › Blog › Beiträge
  denselben Text mit einem Schalter.
- **„Sofort“ statt „mit der nächsten Veröffentlichung“:** Zugriff, Favicon und Kontaktformular laden
  selbst hoch.
- **Fehler und Fallen:**
  - Die Meldung „Website veröffentlicht · https://…“ erscheint auch ohne Webspace und auch, wenn
    nichts hochgeladen wurde (`website.js:2346`).
  - Wer vor dem Webspace schon veröffentlicht hat, findet „Jetzt veröffentlichen“ gesperrt und muss
    „Jetzt hochladen“ unter Webspace suchen.
  - „Zur Website“ öffnet die lokale Vorschau, nicht die Website (`website_uebersicht.js:166`).
- **Neue Person:** Die Übersicht zeigt „4 Änderungen nicht veröffentlicht“ und Warnungen, aber
  keinen Weg „so kommst du online“. Vom Webspace ist erst nach der ersten Veröffentlichung die Rede.
- **Zurücknehmen fehlt:** Den Befehl „früheren Stand erneut veröffentlichen“, den UMBAU 2.5 und E14
  versprechen, habe ich nicht gefunden. Die alten Stände hält der Kern 90 Tage.

### 3.4 Webspace und Betrieb

- **Einrichtung:** vier Schritte (Server, Anmeldung, Web-Ordner, Adresse).
  - Den Fingerabdruck vergleicht man Zeichen für Zeichen mit einer Angabe, die viele Hoster gar
    nicht nennen.
  - Den SSH-Schlüssel kopiert man ins Hoster-Panel.
  - Den Web-Ordner wählt man im Ordnerbaum.
  - Die Adresse steht an einem anderen Ort (Grunddaten).
- **Die Webspace-Seite** hat 6 Abschnitte, 5 „Jetzt …“-Knöpfe und 2 Schalter: Hochladen,
  Selbstprüfung mit 8 Punkten, Abgleich, Notfallsicherung mit Originalen, Quarantäne und Einrichtung.
- **Die Person muss selbst:**
  - einen Sicherungsordner wählen (sonst ist die Diagnose gelb);
  - die Adresse für Updates eintragen (ab Werk leer);
  - die Quarantäne „mit einem SFTP-Programm“ prüfen;
  - den Hintergrundbetrieb einschalten, sonst erscheinen weder geplante Beiträge noch Briefe.
- **Einstellungen:** 7 Seiten in 3 Gruppen. Sicherung zeigt Zeitplan, Aufbewahrung, Ordner und
  Fingerabdruck; System zeigt Datenbankschema und Schlüsselbund.

### 3.5 Altlasten und Widersprüche

- **Mehrsprachige Inhalte:** seit E3 nicht mehr ausgegeben und in der Oberfläche abgeschaltet
  (`kern.js:336`). Trotzdem gibt es 4 Tabellen, etwa 10 Befehle und `sprachfassungen.js` (507 Zeilen).
  Menüs, Kopf und Fuß zeigen weiter Sprachreiter.
- **Gestaltung 1 von Panorama und Atelier:** „eingefroren für veröffentlichte Websites“
  (`themes.rs:13`), die es nach E7 nicht gibt. Dazu Stand-Formate 1 bis 4, Bereinigungen aus 0.x und
  `medien_versionen` mit immer `nummer = 1`.
- **Bibliothek als Recherchewerkzeug:** Leseansicht, Anmerkungen, Stern und Volltextsuche, obwohl
  nur Bilder auf die Website gehen. Bei anderen Dateien steht „Die Vorschau … folgt in einer späteren
  Fassung“; das widerspricht der Leitlinie „keine vorgetäuschten Funktionen“.
- **Papierkörbe:**
  - Texte: 1 bis 365 Tage, einstellbar.
  - Seiten: 10 Minuten.
  - Bibliothek: ohne Frist.
- **Doppelte Befehle:**
  - `werkstatt_webspace_*` neben `webspace_*`;
  - `kategorie_*`, `tag_*` und `begriff_*`;
  - `website_veroeffentlichen`, `website_neu_erzeugen` und `webspace_hochladen`.
- **Texte:**
  - „jemand“ in einem Einzelplatzprogramm;
  - „gezeichnet vom Server“ in der Vorschau;
  - falsche Wege in Meldungen des Kerns: „Website › Optionen“ (`statik.rs:595`) und „Website › Kopf
    und Fuß“ (`website.rs:1237`);
  - auf Englisch steht „Scheduled“ für vorgemerkt und „Planned“ für geplant;
  - „Fingerabdruck“ meint sowohl den Host-Schlüssel als auch den Wiederherstellungsschlüssel.

### 3.6 Was gut ist und bleibt

- **Die Architektur „Werkstatt und Schaufenster“:** kein offener Port, keine Anmeldung im Netz,
  statische Dateien.
- **Die Schutzmechanik:**
  - SFTP mit festgehaltenem Host-Schlüssel;
  - signierte `stand.json` und Hochladen in fester Reihenfolge;
  - Abgleich mit Quarantäne;
  - verschlüsselte Sicherungen und Notfallsicherung;
  - der Briefkasten mit Ende-zu-Ende-Verschlüsselung;
  - entfernte Metadaten und die Protokollkette.
- **Die Einrichtung in zwei Schritten** (E24 bis E27) und der ruhige, erklärende Ton.
- **Die Themes:** saubere Typografie, die Seitenbausteine mit Theme-Variablen und Kontrastprüfung
  (`themes/basis.css`).
- **Die Testdisziplin:** Abläufe der Oberfläche, Abnahme gegen den echten Kern, Bildschirmfotos.

## 4 Zielbild

### 4.1 Drei Bereiche

```
Publisher
  [Kim Beispiel]                      ← Websitewechsel erst ab der zweiten Website
  Texte        Alle · Entwürfe · Auf der Website · Papierkorb
  Bilder
  Website      Übersicht · Aussehen · Angaben · Verbindung
  Post (2)                            ← nur, wenn ein Kontaktformular online ist
  ─────
  Einstellungen
                         [ Veröffentlichen · 3 ]   ← oben rechts, auf jeder Seite
```

Die Werkstatt öffnet in „Texte“. Die Website ist das Schaufenster dazu und kein eigenes Programm.

### 4.2 Ein Inhaltstyp, ein Editor

Alles, was man schreibt, ist ein **Text**. Wo er erscheint, legt ein einziges Feld fest:

- **Nur hier:** privat, Vorgabe für neue Texte.
- **Seite der Website:** mit Adresse (`/ueber-mich`), erscheint im Menü.
- **Beitrag im Blog:** mit Datum, Kategorie und Titelbild.
- Die **Startseite** ist eine Seite mit Kennzeichen.

So entfallen Website › Seiten als zweiter Editor, die Startseitenkacheln (die Bausteine „Neueste
Beiträge“ und „Karten“ übernehmen sie) und die Schalter unter Blog › Beiträge.

Der Editor:

- **„Neuer Text“ öffnet sofort** ein leeres Blatt, der Cursor steht im Titel.
- **Fließender Text als Standard.** Die A4-Blätter mit Zoom, Doppelseite und Seitenumbruch werden die
  „Druckansicht“, auf Wunsch (V9).
- **Formatieren beim Markieren:** Eine schwebende Leiste bietet Fett, Kursiv, Link, Überschrift,
  Liste und Zitat. Die feste Werkzeugleiste schrumpft auf Rückgängig, Bausteine und Ansicht.
- **„+“ oder „/“ zwischen Absätzen** öffnet die Bausteinbibliothek.
- **Seitenfeld „Angaben“** (einklappbar): Ort, Adresse, Kurzbeschreibung, Titelbild, Kategorie,
  „Erscheint am“, Passwort. Was heute auf fünf Bereiche verteilt ist, steht hier an einer Stelle.
- **Verlauf und Versionen** als Fenster über ein Symbol, nicht als eigener Bereich.
- **Ansicht „So sieht es auf der Website aus“:** zeichnet der echte Renderer des Kerns, nicht eine
  Nachbildung in JavaScript.

### 4.3 Eine Bausteinbibliothek, hervorragend gestaltet

Ein Datenmodell, ein Renderer, eine Palette für alle Texte. Je Baustein höchstens drei Varianten,
etwa Hintergrund (ohne, sanft, kräftig) oder Breite (Text, breit, voll). Alle Bausteine nutzen die
Farben, Rundungen und Abstände des Themes.

| Gruppe | Bausteine |
|---|---|
| Text | Überschrift, Liste, Zitat (mit Quelle), Hinweis (Infokasten), Tabelle, Fragen & Antworten (aufklappbar) |
| Bild | Bild, Bild und Text (wirklich nebeneinander, Seite wählbar), Galerie mit Anordnung Raster, Streifen oder Folge (nimmt Bildfolge und ihre Varianten auf), Einbettung (lädt erst nach Klick) |
| Gestaltung | Aufmacher (großer Einstieg mit Bild und Knopf), Spalten (2 oder 3), Karten (mit Bild und Link), Kennzahlen, Zeitleiste oder Schritte, Aufruf (mit Knopf), Abschnitt mit Hintergrund, Trennlinie |
| Website | Neueste Beiträge, Kontaktformular |

- **Seitenvorlagen** für den Anfang: Startseite, Über mich, Kontakt, Projekt. Eine Vorlage ist nur
  eine Reihe vorbelegter Bausteine mit Platzhaltertext.
- **Entfallen:** Randnotiz, Kapitelauftakt und Vergleich (Doppelungen), die acht Bildfolge-Einträge
  (jetzt Anordnungen der Galerie), der Baustein „Kontakt“ (steht in den Angaben der Website) und die
  Link-Liste (eine Liste mit Links).

### 4.4 Website: vier Orte

- **Übersicht:**
  - die Statuskarte (online, geprüft, gesichert);
  - für eine neue Website eine Anleitung in drei Schritten: Angaben, Aussehen, Verbindung;
  - offene Punkte nur, wenn sie zählen.
- **Aussehen:** eine Seite mit Live-Vorschau rechts. Darauf:
  - Theme (vier kuratierte, V3) und Farbschema (Paletten und eine eigene Farbe);
  - Logo und Favicon;
  - Fuß mit Copyright (automatisch) und Profilen.
  - Das Menü entsteht von selbst aus den Seiten; die Reihenfolge zieht man in einer kleinen Liste.
    Das Fußmenü bekommt Impressum und Datenschutz von selbst.
- **Angaben:**
  - Name, Adresse und Kurzbeschreibung der Website;
  - die **Pflichtangaben** in einem kurzen Formular: Name, Anschrift, E-Mail, auf Wunsch Telefon.
    Daraus entstehen Impressum und Datenschutzerklärung als Vorlage, passend zu dem, was Publisher
    technisch tut (V8);
  - Passwort für die ganze Website.
- **Verbindung:** der Assistent „Website online bringen“ (4.6); danach die Zusammenfassung und
  „Trennen“.

### 4.5 Ein Knopf zum Veröffentlichen

Der Knopf **„Veröffentlichen · n“** steht oben rechts auf jeder Seite. Ein Klick öffnet ein kleines
Fenster:

```
Veröffentlichen
  ☑ Text „Hitzetelefon im Quartier“ (neu)
  ☑ Seite „Über mich“ (geändert)
  ☑ Aussehen: Farbschema
  ⚠ Impressum fehlt noch          [Jetzt festlegen]
                              [ Jetzt veröffentlichen ]
```

- **Ohne Häkchen** bleibt eine Änderung zurückgehalten, bis man sie wieder anhakt. Das ersetzt das
  Vormerken von Revisionen (V2). Die feste Fassung je Text bleibt im Kern, die Person sieht sie nicht.
- **„Jetzt veröffentlichen“** erzeugt, lädt hoch, prüft, gleicht ab und sichert, mit einem
  Fortschritt.
- **Ohne Verbindung** sagt das Fenster: „Noch nicht online. Website online bringen →“.
- **Ein Wirkmodell:** Auch Zugriff, Favicon und Kontaktformular gehen mit diesem Knopf online.
- **Zurücknehmen:** „Frühere Veröffentlichung wiederherstellen“ in der Übersicht, aus den Ständen,
  die der Kern ohnehin 90 Tage hält.

### 4.6 Assistent „Website online bringen“

1. **Adresse und Zugang:** die Adresse der Website (`www.beispiel.example.org`), Rechner und Benutzer
   aus dem Hoster-Panel. Den Port schlägt Publisher mit 22 vor.
2. **Server bestätigen und anmelden:**
   - Publisher zeigt den Fingerabdruck des Host-Schlüssels.
   - Danach meldet man sich **einmal mit dem Passwort** an. Publisher trägt seinen eigenen SSH-Schlüssel
     selbst in `authorized_keys` ein und vergisst das Passwort sofort; der Ausflug zum Kopieren des
     Schlüssels entfällt.
   - Wer den Schlüssel lieber selbst einträgt, kann das weiter tun.
3. **Automatisch:**
   - Publisher findet den Web-Ordner, indem er eine zufällige Probedatei in die üblichen Kandidaten
     legt (`public_html`, `htdocs`, `www`, `html`, `httpdocs`, Ordner mit dem Namen der Domain) und
     sie über HTTPS abruft. Liegt dort schon etwas, fragt er wie heute vor der Quarantäne.
   - Danach lädt er zum ersten Mal hoch und prüft.
   - Ist die Website nicht über HTTPS erreichbar, sagt der Assistent genau, was beim Hoster zu tun ist.

**Sicherheit.** Der Fingerabdruck wird vor jedem Passwort gezeigt und festgehalten. Ein Passwort geht
nie an einen Server, dessen Schlüssel nicht bestätigt ist. Wahlweise (V7) belegt die Probedatei den
Server: Bei der Anmeldung mit Schlüssel kann ein Mittelsmann die Signatur nicht weiterreichen. Erscheint
die zufällige Probedatei über HTTPS mit gültigem Zertifikat unter der Adresse, schreibt dieser Server
nachweislich in den echten Web-Ordner. Bis dahin geht kein Geheimnis und keine Datei hinaus. Der
Vergleich von Hand bleibt der Rückfall und gilt immer bei der Anmeldung mit Passwort.

### 4.7 Stiller Schutz

- **Eine Statuskarte** in der Übersicht: „Online seit …, geprüft vor 2 Stunden, gesichert heute“.
- **Gelb oder Rot** erscheint als klare Meldung mit genau einer Handlung („Verbindung prüfen“,
  „Sicherung auf USB-Stick anlegen“).
- **Selbstprüfung, Abgleich, Notfallsicherung, Quarantäne, Diagnose und Protokoll** wandern unter
  „Einzelheiten für Fachleute“, eingeklappt. Sie laufen unverändert.
- **Die Quarantäne** lässt sich im Programm ansehen und leeren, ohne SFTP-Programm.
- **Hintergrundbetrieb:** Publisher fragt einmal danach, wenn er gebraucht wird (erster geplanter
  Beitrag, erstes Kontaktformular). Vorgabe in diesem Moment: ja.
- **Sicherungen:**
  - Die Vorgaben bleiben (täglich, die letzten 10).
  - Den Ordner auf einem anderen Datenträger bietet Schritt 2 der Einrichtung an, neben dem
    Wiederherstellungsschlüssel.
  - Wiederherstellen ist ein Assistent: aus Datei oder vom Webspace.
- **Updates:** Die Quelle ist ab Werk eingetragen (seit 1.0.1: GitHub, F3). Das Paket lädt
  Publisher selbst; installiert wird mit einem Klick. Signatur und Prüfsumme bleiben.

### 4.8 Einstellungen auf einer Seite

Vier Abschnitte statt sieben Seiten:

1. **Du und Publisher:** Name, Anrede, Sprache.
2. **Sicherung und Schlüssel:** Statuszeile, Ordner, „Jetzt sichern“, neuer Schlüssel.
3. **Updates.**
4. **Über Publisher:** Hilfe, Nutzungsbedingungen, Datenschutzhinweise, Fassung, Diagnosebericht
   kopieren, Protokoll.

- **Was eine Website betrifft,** steht unter Website.
- **Weitere Websites** legt man unter „Du und Publisher“ an. Den Wechsel zeigt die Seitenleiste erst
  ab der zweiten (V10).
- **Ein Papierkorb** für Texte und Bilder, 30 Tage. Die Frist ist nicht mehr einstellbar.

### 4.9 Bilder statt Bibliothek

Die Bibliothek wird zum Bereich **Bilder** (V4):

- Hochladen, Ordner, Alternativtext, Fokuspunkt. „Ersetzen“ gab es nicht; Etappe 7 baut es nicht
  (Zeilenregel).
- Dateien zum Herunterladen (etwa PDF) bleiben möglich, ohne Leseansicht.
- **Entfallen:** Leseansicht, Anmerkungen, Volltextsuche in Dateien, Stern, „Zuletzt hinzugefügt“ als
  eigener Ort (jetzt eine Sortierung) und „Vorschau folgt“.

### 4.10 Einordnung

Kategorien bleiben die einzige Einordnung; sie gliedern den Blog. Schlagworte entfallen (V5). Farbe
und Namen je Sprache entfallen mit der Mehrsprachigkeit.

## 5 Was unangetastet bleibt

Alles aus `docs/SICHERHEIT.md`:

- SFTP und nie FTP;
- festgehaltener Host-Schlüssel;
- signierte `stand.json` und Hochladen in fester Reihenfolge;
- Abgleich mit Reparatur und Quarantäne;
- verschlüsselte Sicherungen und Notfallsicherung;
- Briefkasten mit Ende-zu-Ende-Verschlüsselung, Spamschutz ohne fremden Dienst;
- kein Code auf dem Server außer dem Briefkasten;
- Bilder ohne Metadaten;
- CSP und Sicherheitsköpfe;
- Protokollkette mit Anker im Schlüsselbund;
- Wiederherstellungsschlüssel;
- Zustimmung mit Stand.

Der Plan ändert nur, **wann und wie** die Person davon erfährt. Die einzige Änderung an der Mechanik
ist V7. Sie kommt nur mit Zustimmung des Betreibers und einem eigenen Abschnitt in `SICHERHEIT.md`.

## 6 Etappen

Jede Etappe:

- endet grün: Clippy, Kerntests, Abläufe der Oberfläche und Abnahme gegen den Prüfserver;
- bringt Bildschirmfotos zur Durchsicht;
- trägt ihre Zeilen in NEUERUNGEN.md ein und die beschlossenen Entscheidungen als E28 ff. in
  `docs/UMBAU.md`.

Neue Tabellen oder Umbauten des Schemas kommen nur als neue Migration; bestehende Migrationen bleiben
unverändert. Eine Etappe entfernt, was sie ersetzt, in derselben Etappe.

### Etappe 0: Sofortkorrekturen (klein, ohne Entscheidung)

- **Die Meldung nach dem Veröffentlichen** sagt die Wahrheit: „Online unter …“ nur nach dem
  Hochladen, sonst „Erzeugt, noch nicht online“ mit Weg zur Verbindung.
- **„Jetzt veröffentlichen“** ist aktiv, wenn nur das Hochladen aussteht.
- **„Zur Website“** öffnet die öffentliche Adresse, wenn es eine gibt, sonst heißt der Knopf
  „Vorschau“.
- **Bild und Text** stehen auch auf der Website nebeneinander. Atelier verliert keinen Text mehr.
- **„Neuer Text“** öffnet sofort den Editor. Kurzbeschreibung und Kategorie gehen ins Seitenfeld.
- **Website-Übersicht für eine neue Website:** drei Schritte bis online (Angaben, Aussehen,
  Verbindung).
- **Sichtbarkeit:** Den Websitewechsel zeigt die Seitenleiste erst ab der zweiten Website, den
  Briefkasten erst mit Kontaktformular.
- **Texte:** „jemand“, „vom Server“, die beiden falschen Wege im Kern und „Scheduled“/„Planned“ auf
  Englisch werden korrigiert, der doppelte „Fingerabdruck“ eindeutig benannt.
- **„Vorschau folgt“** entfällt. Es heißt nur noch: „Diese Datei lässt sich herunterladen.“

Umfang klein. Sofort sichtbarer Gewinn.

**Umgesetzt am 8. 12. 2026.** Abweichungen: Das Englische sagt für „vormerken“ jetzt „queue“ und für
„geplant“ „scheduled“; das Vormerken selbst entfällt mit Etappe 1. Die Lesefassung einer Datei ohne
Vorschau heißt im Kern `vorschau: "keine"` (bisher `folgt`). „Website ansehen“ öffnet weiter die
erzeugte Website in der Vorschau: Die öffentliche Adresse im Browser des Systems zu öffnen, ändert die
Regeln der Programmhülle für neue Fenster und kommt mit Etappe 5.

### Etappe 1: Ein Knopf zum Veröffentlichen (V2)

- **Globaler Knopf** mit Fenster nach 4.5. Die Seite Website › Veröffentlichen entfällt.
- **Vormerken entfällt** aus der Oberfläche:
  - Der Kern setzt die Website-Fassung beim Veröffentlichen auf die gespeicherte Revision jedes
    angehakten Texts.
  - Zurückgehaltene Texte merkt er sich.
  - „Erscheint am“ bleibt.
- **Blog › Beiträge** mit den Schaltern entfällt. Ob ein Text auf die Website gehört, legt sein Ort
  fest.
- **Ein Wirkmodell:** Zugriff, Favicon und Kontaktformular warten auf den Knopf.
- **Zurücknehmen:** neuer Befehl `website_stand_wiederherstellen`. Er veröffentlicht einen der
  gehaltenen Stände erneut, mit Abgleich.
- **Befehle:** `website_veroeffentlichen`, `website_neu_erzeugen` und `webspace_hochladen` gehen in
  einem Befehl auf.

Umfang mittel. Größter Gewinn im Alltag.

**Umgesetzt am 8. 12. 2026**, das Wirkmodell für Favicon und Kontaktformular als zweiter Schritt am selben Tag.
Abweichungen:

- **Ort eines Texts:** Bis Etappe 2 entscheidet der Schalter „Auf der Website“ in der Veröffentlichung eines
  Texts (`text_website_setzen`, Migration 0008: `auf_website`, `geplant_am`, `zurueckgehalten`). „Erscheint am“
  steht darunter und wartet wie der Text auf den Knopf.
- **Häkchen** haben nur Texte. Seiten, Aussehen, Menüs und Sprachfassungen gehen mit („Außerdem geht mit“):
  Sie zurückzuhalten, hieße ihren Entwurf beiseitezulegen, und das kommt mit Etappe 2.
- **Vormerken** bleibt als Befehl für Sprachfassungen (bis Etappe 7) und die Schnittstelle; beim Original
  gleicht es den Wunsch an. `webspace_hochladen` bleibt bis Etappe 5 für „Jetzt hochladen“ unter Webspace;
  `website_neu_erzeugen` entfällt.
- **Zugriff** wirkt weiter sofort: Schutz hat höchsten Rang (AGENTS.md, Regel 10), ein neues Passwort darf
  nicht auf den Knopf warten. Ebenso die **Adresse für die Benachrichtigung** des Kontaktformulars: Besucher
  sehen sie nie, und eine neue Adresse soll nicht warten. Der **Publisher-Hinweis** im Fuß wirkt ebenfalls noch
  sofort (er war nicht Teil dieser Etappe).
- **Favicon und Kontaktformular** führt der Stand ab Format 6 (`stand::Favicon`, `stand::Formular`); das Favicon
  liegt unter seiner Prüfsumme in `website_logos`, solange ein aufbewahrter Stand es nennt. Ein Stand vor
  Format 6 nimmt beide wie bisher aus den Einstellungen; Stände ab Format 5 lassen sich wiederherstellen.
- **Wiederherstellen** (`website_stand_wiederherstellen`) nimmt Stände ab Format 5. Gelöscht bleibt
  gelöscht: Enthält der Stand eine inzwischen gelöschte Seite, einen gelöschten Text oder eine gelöschte
  Sprachfassung, lehnt der Kern ab. Ebenso, wenn heute geschützte Inhalte dort ungeschützt wären. Bilder liest
  er neu ein; ein fehlendes entfällt mit Warnung. Die Website-Fassungen der Texte folgen dem Stand, der Wunsch
  bleibt: Was der Entwurf anders hat, wartet danach wieder.
- **Zeilenbilanz verfehlt:** Programm (Kern, Oberfläche, Migration) +887/−781, Tests +723/−357, Dokumente
  +93/−25. Das Wiederherstellen ist neu (rund 250 Zeilen im Programm), die Tests decken das Modell neu ab.
  Den Rest gleicht Etappe 2 aus, die zwei Bausteinsysteme zu einem macht.

### Etappe 2: Ein Inhaltstyp, ein Editor, eine Bausteinbibliothek (V1, V9)

- **Datenmodell:**
  - Seiten werden Texte mit dem Ort „Seite“ (neue Migration: `texte` bekommt Ort, Pfad und
    Kennzeichen für die Startseite; `website_seiten` geht in `texte` auf).
  - Das Blogbild wird zum Titelbild des Texts.
  - Ein Bausteinformat für alle; das Zitat, die Tabelle und die Spalten der Seiten wandern in die
    Form der Texte.
- **Ein Renderer** für Bausteine (`darstellung.rs`: `baustein` und `textbloecke` werden einer).
- **Editor nach 4.2:**
  - fließender Text als Standard, Druckansicht auf Wunsch;
  - schwebende Leiste, „+“ und „/“;
  - Seitenfeld „Angaben“, Verlauf als Fenster.
  - Die fünf Bereiche des Texts werden einer.
- **Vorschau im Editor** mit dem Renderer des Kerns (den Weg dafür gibt es schon in
  `website/vorschau.rs`).
- **Palette nach 4.3**, zunächst mit den vorhandenen Bausteinen, umbenannt und zusammengelegt.
- **Entfallen:**
  - Website › Seiten als eigener Editor;
  - Startseitenkacheln;
  - Navigationseinstellung je Seite (das Menü entsteht aus den Seiten);
  - der Papierkorb der Seiten mit 10 Minuten.

Umfang groß. Hier liegt der Kern der Vereinfachung.

**Teilschritte** (festgelegt zu Beginn am 8. 12. 2026; jeder endet grün und mit eigenem Commit):

1. **2a Ein Bausteinformat, ein Renderer** (nur Kern; Daten und Oberfläche bleiben):
   - Das Format der Texte (`{id, art, text, daten}` mit Formaten und Fußnoten) gilt für alle. Was
     bisher nur Seiten konnten, wird Art dieses Formats: `aufmacher`, `aufruf`, `textliste` (in der
     Palette „Neueste Beiträge“; auf der Blogseite alle) und `kontaktformular`.
   - Seitenbausteine übersetzt eine Funktion in dieses Format (`bausteine::aus_seite`): Titel werden
     Überschriften, `text` wird Absätze, `kartenraster` Karten, `links` eine Liste mit Links,
     `kontakt` Absätze (die Adresse als Text; der Baustein entfällt nach 4.3). Tabelle, Schritte,
     Zitat und Spalten nehmen die Form der Texte an. Die Funktion dient auch der Migration in 2c.
   - `bloecke_html` zeichnet alle Arten. Auf Seiten fasst es fließende Bausteine zu Abschnitten
     (`section.block.block-text` mit `div.lesespalte`); Gestaltung, Bilder und Karten stehen in
     eigenen Abschnitten. `baustein()` entfällt, die Themes mit eigenem Aufbau nehmen denselben Weg.
   - `vergleich_0290` vergleicht Kopf und Fuß jeder Seite weiter Zeichen für Zeichen, den Inhalt der
     Seiten (`<main>`) nach Texten und Bildern (Grund in `tests/vergleich/UNTERSCHIEDE.md`).
2. **2b Mehrsprachige Inhalte entfallen** (V6, aus Etappe 7 vorgezogen): Seiten und Texte haben keine
   Fassungen in weiteren Sprachen mehr, damit Seiten in 2c ohne Fassungen in Texte übergehen. Eine
   Website hat eine Sprache; die Oberfläche bleibt viersprachig.
   **Umgesetzt am 9. 12. 2026.** Migration 0009 entfernt die Tabellen der Fassungen und die Namen
   der Begriffe je Sprache, dazu die Spalten `texte.sprache`, `website.sprachen`,
   `website.beschreibungen` und `website_seiten_geloescht.fassungen`; acht Befehle entfallen. Ein
   Text steht in der Sprache seiner Website (der Kopf nennt sie als `sprache`). Ältere Stände mit
   Fassungen bleiben lesbar; ihre Fassungen gehen nicht hinaus. Was Einträge je Sprache führt
   (Beschriftungen im Menü, Titel der Kacheln, Copyright und Kontakt im Fuß, Titel der Ziele),
   bleibt bis Etappe 4 eine Abbildung mit dem Schlüssel der Website-Sprache. Bis dahin zeigt die
   Website diese Einträge nach einem Wechsel der Website-Sprache erst wieder, wenn man sie in der
   neuen Sprache einträgt (so schon vor 2b).
3. **2c Seiten werden Texte** (Daten, Befehle, Oberfläche):
   - neue Migration: `texte` bekommt Ort (`hier`, `seite`, `beitrag`), Pfad und das Kennzeichen
     „Startseite“; `website_seiten` geht in `texte` auf, die Bausteine über `bausteine::aus_seite`;
   - das Blogbild wird zum Titelbild des Texts; der Stand bekommt ein neues Format (Seiten mit
     Bausteinen im Format der Texte);
   - das Menü entsteht aus den Seiten (Reihenfolge in einer kleinen Liste unter Aussehen);
   - entfallen: Website › Seiten als eigener Editor, die Startseitenkacheln, die Navigation je Seite
     und der Papierkorb der Seiten mit 10 Minuten (Seiten liegen im Papierkorb der Texte).
   **Umgesetzt am 9. 12. 2026.** Migration 0010 gibt `texte` die Spalten `ort`, `startseite` und
   `website_ort` (statt `auf_website`) und übernimmt die Seiten mit ihrer Kennung; ihre Bausteine
   übersetzt `website::umzug` beim ersten Start. Seiten haben einen eigenen Adressraum (`/<slug>/`),
   die Startseite lässt sich weder abwählen noch löschen (409 `startseite`). Der Stand hat Format 7;
   ältere Stände hebt `stand::lesen` an. Fünf Befehle entfallen (`website_seite_anlegen`,
   `_speichern`, `_loeschen`, `_wiederherstellen`, `website_kacheln_setzen`); `text_website_setzen`
   nimmt `ort`, `adresse` und `startseite` statt `aufWebsite`. In der Oberfläche wählt der Text
   seinen Ort (nur hier, Seite, Beitrag), eine Seite dazu Adresse und Startseite. Abweichungen: Das
   Blogbild heißt in Daten und Befehlen weiter `vorschaubild`; zum Titelbild wird es mit dem
   Seitenfeld „Angaben“ in 2d. Die Reihenfolge der Seiten stellt weiter Website › Gestaltung ›
   Menüs ein (Aussehen entsteht erst mit Etappe 4). Ältere Stände mit Kacheln bleiben lesbar und
   zeigen sie, wenn man sie wiederherstellt.
4. **2d Der Editor nach 4.2 und die Palette nach 4.3:** fließender Text als Standard, Druckansicht
   auf Wunsch; schwebende Leiste, „+“ und „/“; Seitenfeld „Angaben“; Verlauf als Fenster; die
   Vorschau zeichnet der Renderer des Kerns; die fünf Bereiche des Texts werden einer.

   Zu Beginn am 9. 12. 2026 in fünf Schritte geteilt (jeder grün und mit eigenem Commit):
   1. **Ein Text, eine Seite:** Manuskript, Einordnung, Versionen, Veröffentlichung und
      Einstellungen werden der Editor mit dem einklappbaren Seitenfeld „Angaben“ (Ort mit Adresse,
      Startseite und „Erscheint am“, Kurzbeschreibung, Titelbild, Kategorie, Schlagworte, Passwort,
      freie Angaben; darunter die Gliederung). Versionen und Verlauf öffnet ein Symbol als Fenster.
      Alte Wege `/text/<id>/<bereich>` öffnen den Editor.
   2. **Fließender Text:** Das Blatt fließt auf jeder Breite; Blätter, Zoom, Doppelseite und
      Seitenumbruch sind die „Druckansicht“ (V9). Erledigt am 9. 12. 2026: Fließtext ist die
      Vorgabe, die Ansichtswahl steht in der Statusleiste, gemessen wird nur noch für die
      Druckansicht.
   3. **Schwebende Leiste, „+“ und „/“:** Beim Markieren Fett, Kursiv, Link, Überschrift, Liste und
      Zitat; „+“ am leeren Absatz und „/“ am Anfang öffnen die Bausteine. Die feste Leiste behält
      Rückgängig, Bausteine und Ansicht. Erledigt am 9. 12. 2026: Die Leiste schwebt über der
      Markierung (Alt+F10, Esc), auf dem Handy bleibt sie unten; Unterstrichen, Durchgestrichen und
      Ausrichtung verlieren ihre Knöpfe, Strg+Alt+F setzt die Fußnote an der Schreibmarke; „+“ und
      „/“ setzen den gewählten Baustein an die Stelle des leeren Absatzes.
   4. **Palette nach 4.3:** Gruppen Text, Bild, Gestaltung, Website; Randnotiz, Kapitelauftakt und
      Vergleich fallen aus der Palette (ihre Blöcke bleiben lesbar), die acht Bildfolgen werden ein
      Eintrag mit Anordnung. Erledigt am 9. 12. 2026: vier Register mit 23 Einträgen; „Text“ beginnt
      mit Überschrift und Aufzählung (für „/“), Aufmacher und Aufruf stehen unter „Gestaltung“; die
      Bildfolge wählt Spalten, Bilder und Blasen im Baustein. Galerie und Bildfolge sowie die beiden
      Bild-und-Text-Einträge legt der Gestaltungsdurchgang zusammen.
   5. **Vorschau des Kerns und Titelbild:** „So sieht es auf der Website aus“ zeichnet die Vorschau
      in eigener Herkunft aus der gespeicherten Revision; das Blogbild heißt Titelbild. Erledigt am
      9. 12. 2026: Der Knopf im Kopf des Editors (nur für Seiten und Beiträge) sichert den Text und
      öffnet Website › Vorschau an seiner Adresse, im Entwurf, den der Kern wie beim Bau zeichnet; das
      Fenster mit der Nachbildung in JavaScript entfällt. Das Titelbild setzt nur „Angaben“ (nicht
      mehr das Menü ⋯ der Liste); Verlauf und Website nennen es Titelbild.
   **Etappe 2d umgesetzt am 9. 12. 2026** in fünf Commits; Zeilenbilanz der Etappe −13.

### Etappe 3: Hervorragende Bausteine (V3)

- **Gestaltungsdurchgang** über jeden Baustein:
  - Theme-Variablen, höchstens drei Varianten;
  - bei 390, 768 und 1440 Pixeln stimmig;
  - Kontrast nach WCAG AA;
  - dunkles Farbschema, wo das Theme eines hat.
- **Neu:** Aufmacher und Aufruf auch in Texten, Karten mit Bild und Link, drei Spalten, Abschnitt mit
  Hintergrund, aufklappbare Fragen (`<details>`), Galerie mit drei Anordnungen.
- **Seitenvorlagen:** Startseite, Über mich, Kontakt, Projekt.
- **Themes kuratieren:**
  - Eine Bildmatrix (Baustein × Theme × Breite) dient als Grundlage. Danach wählt der Betreiber vier
    Themes.
  - Die übrigen Themes und alle „Gestaltungen 1“ entfallen samt Renderer und eingefrorenen Dateien.
  - Was entfällt, regelt E7: Es gibt keine veröffentlichten Websites, die geschützt werden müssten.
- **Abnahme:** Die Bildmatrix kommt als Test mit Bildschirmfotos in `tests/bildschirmfotos-kern/`.

Umfang groß. Hier entsteht das „hervorragend“ der Vision.

**Stand:** Schritt 1, die Bildmatrix im Kernablauf (`--nur bildmatrix`), am 9. 12. 2026. Schritt 2 am selben
Tag: ein Aussehen je Theme; die „Gestaltungen 1“, die Theme-Optionen und der HTML-Vergleich mit 0.29.0
entfallen. Die Spalten `gestaltung` und `theme_optionen` bleiben ungelesen in der Datenbank.
Schritt 3a am selben Tag: „Bild und Text“ mit wählbarer Seite des Bildes statt zweier Einträge, die
Galerie mit den Anordnungen Raster, Streifen und Folge nimmt die Bildfolge auf (Palette mit 21
Einträgen); ältere Blöcke kommen beim Lesen in der neuen Form an, ohne Migration. Schritt 3b:
Spalten zu zweit oder zu dritt, aufklappbare Fragen (`<details>`), Karten mit Bild und Ziel.
Schritt 3c: Aufmacher und Aufruf auch in Beiträgen, Abschnitt mit Hintergrund (sanft oder kräftig),
„Zeitleiste oder Schritte“ als ein Eintrag; die Palette folgt 4.3 mit 20 Einträgen (ohne Checkliste
und Schrittliste, deren Blöcke lesbar bleiben). Seitenvorlagen: Startseite, Über mich, Kontakt und
Projekt im Format der Texte in vier Sprachen (`website::vorlagen`); ein leerer Text bietet sie an,
und die Einrichtung legt ihre ersten Seiten daraus an (statt aus dem früheren Seitenformat).
Gestaltungsdurchgang, Teil 1: Kennzahlen, Zeitleiste, Fragen und Fußnoten in den Farben und
Rundungen des Themes (`themes/textbausteine.css`).
Themes kuratiert am selben Tag (Wahl des Betreibers nach der Bildmatrix): Sentimental, Linie, Satz
und Fluss bleiben. Blatt, Raster, Folio, Panorama und Atelier entfallen mit ihren Renderern
(`darstellung/atelier.rs`, `panorama.rs`), Theme-Skripten und Dateien; mit ihnen die Großansicht, das
Menü hinter einem Knopf und das Blättern in Listen (`/seite/<n>/`). Migration 0011 stellt Entwürfe auf
Sentimental um; ein älterer veröffentlichter Stand erscheint im Standard-Theme.
Gestaltungsdurchgang, Teil 2 am selben Tag: Kontrast nach WCAG AA in allen sieben Farbschemata und
im dunklen Schema von Sentimental, gemessen an jeder Seite der Beispielwebsite bei 390 und 1440 px
(leise Schrift `--f-n700` dunkler, Kicker in `--f-a800`). Kennzahlen nebeneinander, Galerie schmal
zu zweit, Bildfolge in den Linien des Themes, die Spalte von Satz in voller Breite (Galerie und
Streifen schrumpften dort auf ihre Bilder), Anriss in der Kartenansicht. Die Bildmatrix räumt alte
Fotos weg und zeigt Sentimental zusätzlich dunkel.
Ab 1.0.0 kommen zwei Themes für Bilder und Kunst dazu (Wunsch des Betreibers): ein neues Atelier
(Kennung `atelier`; das frühere hieß intern `noga`) und Portfolio, beide nur als Stylesheet auf dem
gemeinsamen Aufbau, ohne eigenen Renderer und ohne Skript. Die Bildmatrix zeigt sie mit.
Gestaltungsdurchgang, Teil 3 (nach zwei Prüfungen aller Bausteine in allen sechs Themes bei 390,
768 und 1440 px): nur Stylesheets und zwei kleine Änderungen am Markup, weiter ohne Skript.
- **Überschriften** in vier klaren Stufen (Seitentitel, h2, h3, h4), ein Abstand zwischen
  Überschrift und Baustein; auf dem Handy trennen lange Wörter mit Trennstrich.
- **Kopf:** Die Linie des aktiven Menüpunkts ist eine Unterstreichung dicht unter dem Wort;
  Menüpunkte sind auf Handy und Tablet 44 px hoch; unter 600 px steht das Menü unter der Marke.
- **Reihen ohne Reste:** Drei Karten, drei Spalten, drei Stimmen und drei Angebote stehen in einer
  Reihe oder untereinander, nie als zwei und eins. Drei Spalten und Karten in Beiträgen richten sich
  nach der Breite der Lesespalte, nicht nach dem Bildschirm.
- **Platz vor dem Laden:** Bilder tragen ihr Seitenverhältnis (`sv-NNN`), der Platz steht vor dem
  Laden fest. Karten, Teaser und Personen ohne Bild bekommen neben solchen mit Bild einen ruhigen
  Platzhalter (nur wo sie nebeneinander stehen).
- **Abbildung:** Querformate füllen die Spalte, Hoch- und Quadratformate sind in der Höhe begrenzt;
  neben Text auf dem Handy höchstens 440 px hoch (der Bildschwerpunkt bestimmt den Ausschnitt).
- **Galerie:** Streifen mit Höhe nach der Breite der Galerie, auf dem Handy bis an den Rand;
  Atelier setzt die Galerie in Reihen gleicher Höhe, in der Reihenfolge der Bilder, ohne Beschnitt.
- **Zitat:** in Linie und Satz als Band über die Breite, in den anderen Themes ohne Fläche; in
  Beiträgen überall mit Linie links. Stimmen tragen ein öffnendes Anführungszeichen in der Sprache
  der Seite.
- **Angebote:** Das Schild „Empfohlen“ sitzt auf dem Rand der Karte und verschiebt den Titel nicht;
  in Linie, Atelier und Portfolio steht es an der Linie über dem Angebot.
- **Checkliste** mit gezeichneten Kästchen, **Fragen** mit 44 px hoher Zeile, **Zeitleiste** mit
  Linie von Punkt zu Punkt, **Tabellen** ohne getrennte Wörter (sie rollen im eigenen Rahmen),
  **Kennzahlen** in schmalen Spalten kleiner, damit die Zahl ganz bleibt.
- **Linie:** Linien nur vor Abschnitten, die mit einer Überschrift beginnen, so breit wie der
  Inhalt. **Satz:** Lesetext in der mitgelieferten Serife (Source Serif 4), Bild und Text ab 700 px
  nebeneinander. **Sentimental dunkel:** kräftige Flächen dunkel im Ton des Akzents
  ([THEME-SENTIMENTAL.md](THEME-SENTIMENTAL.md) › Hell und dunkel).

### Etappe 4: Aussehen und Angaben (V8)

- **Gestaltung** mit sieben Reitern wird **Aussehen** auf einer Seite mit Live-Vorschau.
- **Menü:** entsteht automatisch; die Reihenfolge stellt man in einer Liste um.
- **Kopf und Fuß:** reduziert auf Copyright (automatisch), Profile und die Pflichtangaben.
- **Blog-Layout:** bestimmt das Theme. Es bleibt eine Wahl: Liste oder Karten.
- **Angaben** mit Pflichtangaben-Formular. Daraus entstehen Impressum und Datenschutzerklärung als
  Vorlage mit dem Hinweis, sie zu prüfen.
- **Kontaktformular:** Sichtbar bleiben „an/aus“ (über den Baustein) und die Adresse für
  Benachrichtigungen.
- **„Kontakt“** gibt es nur noch einmal: die Kontaktangaben im Fuß.
- **Einträge je Sprache** (Menü, Kacheln, Kopf und Fuß, Titel der Ziele) werden einfache Texte;
  dann bleiben sie auch beim Wechsel der Website-Sprache (aus 2b).

Umfang mittel.

**Zuschnitt** (am 9. 12. 2026 festgelegt). Die Etappe läuft in drei Schritten, jeder für sich
lieferbar:

- **4a Angaben.** Website › Angaben ist eine Seite mit fünf Abschnitten:
  - Website: Name, Adresse, Kurzbeschreibung, Sprache.
  - Pflichtangaben: Name, Anschrift, E-Mail, auf Wunsch Telefon (vier Spalten der Tabelle
    `website`, Migration 0012).
  - Impressum und Datenschutzerklärung: Je ein Knopf legt eine Seite aus einer Vorlage an. Die
    Vorlage ist in der Sprache der Website geschrieben, mit den Pflichtangaben gefüllt, und sie
    beschreibt, was Publisher technisch tut: keine Cookies, kein Tracking, nichts von fremden
    Servern, Einbettungen erst nach Klick, der verschlüsselte Briefkasten, die Protokolle des
    Hosters. Die Seite ist danach ein gewöhnlicher Text. Der Hinweis, sie zu prüfen, steht in
    der Werkstatt, nicht auf der Website. Publisher gleicht die Seite danach nicht mehr mit den
    Angaben ab: Was auf ihr steht, gehört dem Text.
  - Kontaktformular: nur die Adresse für die Benachrichtigung und der Stand der Annahme. Eigene
    Texte, die Wahl der Rechtsgrundlage und der Datenschutzseite sowie der Schalter für das
    Betreff-Feld entfallen. Das Formular verweist auf die Datenschutzerklärung der Website.
  - Zugriff: das Passwort für die ganze Website.

  Website › Einstellungen und Website › Kontaktformular entfallen; ihre alten Wege führen zu den
  Angaben.

  **Stand 4a:** umgesetzt am 9. 12. 2026. Neu sind `website_angaben_setzen` und
  `website_rechtsseite_anlegen`; die Vorlagen stehen in `src/website/angaben.rs`. Das Kontaktformular
  hat feste Texte, immer das Feld Betreff und keine Einwilligung; `briefkasten.php` bleibt
  unverändert. Die Rechtstexte sind nachgeführt (Nutzungsbedingungen Entwurf 12, Datenschutzhinweise
  Entwurf 2, Stand 9. 12. 2026). Zeilenbilanz +56 (Programm −46, Tests +42, Dokumente +60); den
  Ausgleich der Etappe bringt 4b.
- **4b Aussehen.** Website › Aussehen ist eine Seite mit der Vorschau des Entwurfs daneben. Darauf
  stehen Theme, Farben, Logo und Favicon, Menü, Blog und Fuß:
  - Das Kopfmenü zeigt die Seiten von selbst (außer Startseite, Impressum und
    Datenschutzerklärung), dazu die Suche. Man ordnet die Einträge in einer Liste und blendet
    einzelne aus. Eine neue Seite steht von selbst hinter den anderen, vor einer Suche, die zuletzt
    steht.
  - Das Fußmenü entfällt. Impressum und Datenschutzerklärung stehen von selbst im Fuß.
  - Der Blog zeigt seine Beiträge als Liste oder als Karten. Magazin, Index und die Spaltenzahl
    entfallen; die Spalten bestimmt das Theme.
  - Der Fuß hat ein Copyright, das immer „© Jahr Name“ lautet, die Profile, auf Wunsch die
    Kontaktangaben (E-Mail und Telefon aus den Angaben) und den Hinweis auf Publisher.
    Freie Menüpunkte, Untermenüs, eigene Beschriftungen, das zweite Logo, das eigene Copyright und
    der freie Kontaktblock entfallen.

  Website › Gestaltung und Website › Blog entfallen. Ältere Stände bekommen beim Lesen einfache
  Texte statt Einträgen je Sprache (Stand-Format 8).

  **Stand 4b:** umgesetzt am 9. 12. 2026. Das Menü speichert nur, was vom Selbstverständlichen
  abweicht (`{reihenfolge, aus}`, `src/website/menue.rs`). Die alte Form mit Kopf- und Fußmenü hebt
  der Kern beim Lesen an: Seiten und Suche der obersten Ebene des Kopfmenüs behalten ihre
  Reihenfolge, die übrigen Seiten sind ausgeblendet. `website_menue_setzen` und
  `website_rahmen_setzen` lehnen entfallene Felder mit 422 ab. Die Vorschau neben den Abschnitten
  lädt nach jeder gespeicherten Änderung neu. Die Datenschutzhinweise (Entwurf 3) nennen E-Mail und
  Telefon im Fuß. Zeilenbilanz −2020 (Programm −1588, Tests −461, Dokumente +29); zusammen mit 4a
  bleibt die Etappe deutlich im Minus.
- **4c Abschluss.** Die Übersicht führt eine neue Website in drei Schritten: Angaben, Aussehen,
  Webspace. Dann folgen die Dokumente und die Messung der Ziele aus Abschnitt 2.

  **Stand 4c:** umgesetzt am 9. 12. 2026. Die Schritte heißen „Angaben eintragen“, „Aussehen
  ansehen“ und „Webspace verbinden“. Angaben ist erledigt, sobald Adresse, Name, Anschrift und
  E-Mail stehen; sein Link führt zum ersten Abschnitt, dem etwas fehlt. Aussehen ist erledigt, sobald
  die Seite einmal offen war (die Oberfläche merkt es sich je Website), Webspace, sobald er verbunden
  ist. Ein eigener Ablauf prüft die Schritte (`erste_schritte_4c`); bis dahin hatte sie keiner. Die
  Messung steht in Abschnitt 2 in der Spalte „Nach Etappe 4“. Zeilenbilanz +119 (Programm +12,
  Tests +92, Dokumente +15); Etappe 4 insgesamt −1845.

### Etappe 5: Website online bringen, stiller Schutz (V7 wahlweise)

- **Assistent nach 4.6:** Schlüssel eintragen mit einmaligem Passwort; den Web-Ordner findet
  Publisher über die Probedatei.
- **Die Webspace-Seite** wird zu Verbindung und Statuskarte. Die Berichte sind eingeklappt.
- **Quarantäne** im Programm.
- **Hintergrundbetrieb** wird einmal abgefragt, wenn er gebraucht wird.
- **Befehle:** `werkstatt_webspace_*` und `webspace_*` werden eine Reihe.
- **Sicherheitsprüfung** dieser Etappe wie in Phase 5 (eigener Durchgang, Bericht).

Umfang mittel bis groß.

**Umgesetzt am 9. 12. 2026** in zwei Schritten (5a–5d, 96fea8cd; 5e–5f danach). Abweichungen und
Entscheidungen:

- **Assistent (5a–5c):** Website › Webspace führt in drei Schritten: Adresse und Zugang, Server
  bestätigen und anmelden, Web-Ordner und Hochladen. Mit dem Passwort meldet sich Publisher einmal
  an, trägt seinen SSH-Schlüssel in `~/.ssh/authorized_keys` ein, prüft ihn mit einer zweiten
  Anmeldung und vergisst das Passwort; nimmt der Webspace keine Schlüssel an, bleibt es im
  Schlüsselbund, und die Zeile des Schritts sagt das dauerhaft. Den Web-Ordner findet eine
  Probedatei. Der Fingerabdruck steht vor jedem Passwort.
- **Statuskarte (5c):** online unter, hochgeladen, geprüft, gesichert; Gelb oder Rot als eine
  Meldung mit genau einer Handlung. Die Übersicht zeigt in ihren Prüfungen dieselbe Meldung statt
  zweier eigener Zeilen für Webspace und Abgleich. Selbstprüfung, Abgleich, Notfallsicherung und
  Quarantäne liegen eingeklappt unter „Einzelheiten für Fachleute“; die Quarantäne war schon in
  Phase 3 im Programm und ist dort geblieben.
- **Hintergrund (5d):** einmal gefragt beim ersten geplanten Beitrag und beim ersten
  Kontaktformular.
- **Eine Reihe (5e):** Die Befehle `werkstatt_webspace_*` (Wiederherstellen ohne geöffnete Website)
  und `webspace_*` (die geöffnete Website) behalten ihre Namen: Die einen arbeiten auf einem Vorgang
  im Arbeitsspeicher, die anderen auf der Datenbank einer Website. Gemeinsam sind jetzt die
  Schritte und ihr Code: Passwortprüfung, Schlüssel eintragen (`webspace::schluessel_mitbringen`),
  die Orte der Suche (`pruefung::kandidaten`) und in der Oberfläche Server, Fingerabdruck,
  Anmeldung und Ordnerliste (`P.webspace.teile`). „Vom Webspace“ meldet sich deshalb wie die
  Einrichtung einmal mit dem Passwort an und findet `publisher/` selbst.
- **`webspace_hochladen`** bleibt als Befehl: Veröffentlichen ruft ihn im Kern auf, und „Jetzt
  hochladen“ braucht ihn nach einem Fehler. Er ist kein zweiter Weg zum Veröffentlichen.
- **Website ansehen:** Ist die Website über HTTPS online, öffnet „Website ansehen“ im
  Programmfenster die geprüfte Adresse im Browser des Systems (`werkstatt_website_ansehen`; nur
  diese Adresse, nie eine aus der Oberfläche). Sonst zeigt die Vorschau sie wie bisher.
- **V7** (stiller Schutz wahlweise) bleibt ausgelassen.
- **Sicherheitsprüfung (5f):** eigener Durchgang mit Bericht in
  [SICHERHEIT-ETAPPE-5.md](SICHERHEIT-ETAPPE-5.md): ein mittlerer, drei niedrige Befunde und drei
  Hinweise, alle behoben. Der wichtigste: Ein Ordner mit `.ssh` ist nie Web-Ordner, sonst brächte
  die Quarantäne den eingetragenen Schlüssel fort.
- **Zeilenbilanz: verfehlt.** Etappe 5 fügt netto 816 Zeilen hinzu (Programm +284, Tests +377,
  Dokumente +155 mit dem Prüfbericht). Wie in Etappe 1 steht der Fehlbetrag hier offen. Neu sind
  Verhalten, das Arbeit abnimmt (Schlüssel selbst eintragen, Web-Ordner selbst finden, Website im
  Browser öffnen), der Schutz gegen `.ssh` im Web-Ordner und die Tests dafür. Kürzen nur für die
  Zahl hätte Schutz gekostet (Regel 10). Etappe 6 hat es zurückgeholt (−845).

### Etappe 6: Einstellungen und Betrieb (V10)

Umgesetzt am 10. 12. 2026.

- **Einstellungen** auf einer Seite nach 4.8: Du und Publisher (Sprache, Name, Anrede, Websites,
  Hintergrund), Sicherung und Schlüssel, Updates, Über Publisher (Hilfe, Rechtstexte, Fassung,
  Zustand nur mit Abweichungen, Diagnosebericht, Protokoll eingeklappt). Flyout, Übersicht, Reiter
  und „Häufig verwendet“ entfallen; alte Wege und Suchbegriffe führen zum Abschnitt.
- **Ein Papierkorb** für Texte und Dateien unter Schreibwerkstatt › Papierkorb, fest 30 Tage
  (Migration 0013: Dateien merken sich, seit wann sie dort liegen). Der Papierkorb der Bibliothek
  und die Einstellung „Aufbewahrung“ entfallen.
- **Sicherungsordner** in der Einrichtung, Schritt 2, neben dem Wiederherstellungsschlüssel.
- **Wiederherstellen** als Assistent „Woher kommt die Sicherung?“: früherer Stand dieser Website,
  Sicherungsdatei oder Webspace; derselbe in Einrichtung, „Neue Website“ und Einstellungen.
- **Sicherung:** täglich, die letzten zehn, fest nach 4.7 (die Vorgaben bleiben); ein früher
  gespeicherter anderer Rhythmus gilt als täglich. Fünf Befehle entfallen.
- **Updates:** Die Quelle bleibt eine Einstellung (Betreiber, 10. 12. 2026), ab Werk leer. Seit 1.0.1 ist
  ab Werk GitHub eingetragen (Betreiber, 29. 12. 2026).
- Nutzungsbedingungen Entwurf 13 und Datenschutzhinweise Entwurf 4 (Stand 10. 12. 2026): neue
  Wege, fester Zeitplan, ein Papierkorb; Publisher fragt deshalb erneut nach der Zustimmung.
- **Zeilenbilanz: −845** (Programm −499, Tests −328, Dokumente −18); der Fehlbetrag aus Etappe 5
  ist damit zurückgeholt.

### Etappe 7: Ballast abwerfen (V4, V5, V6)

Umgesetzt am 10. 12. 2026 in fünf Schritten; die Ergebnisse stehen unter dem Plan.

Etappe 7 läuft zum Teil schon in den Etappen davor mit.

- **Mehrsprachige Inhalte:** Tabellen (neue Migration), Befehle, `sprachfassungen.js` und die
  Verzweigungen in `text.js`. Erledigt mit 2b am 9. 12. 2026.
- **Bibliothek:** Leseansicht, Anmerkungen, Volltextsuche, Stern, `medien_versionen`.
- **Schlagworte:** Befehle `tag_*` und `begriff_*` gehen in `kategorie_*` auf.
- **Kern:**
  - Stand-Formate 1 bis 4;
  - Bereinigungen aus 0.x (`altbestand_bereinigen`, `alte_vorschauen_entfernen`,
    `uebernommenes_pruefen`);
  - Module ohne Code (`src/datenschutz.rs` enthält nur Kommentare);
  - nie aufgerufene Befehle (`sicherung_stand`, `sicherung_loeschen`; erledigt in Etappe 6).
- **Dokumente:** `docs/OBERFLAECHE.md` (1 432 Zeilen, nach Fassungen geschichtet) beschreibt nur
  noch den jetzigen Stand. `docs/SPRACHEN.md` entfällt mit Etappe 2b. Die Befehlsliste schrumpft mit.
- **Schätzung:** Rust minus 25 bis 30 Prozent, JavaScript der Oberfläche minus 30 Prozent,
  Textschlüssel minus 35 Prozent. Weniger Text heißt auch weniger Arbeit an vier Sprachen und der
  Sie-Form.

Ergebnis:

- **7a Bibliothek** (4a1fece8): Leseansicht, Anmerkungen, Volltextsuche, Stern, „zuletzt geöffnet“
  und die Dateistände entfallen (Migration 0014), mit ihnen vier Befehle. Die Bibliothek ist eine
  Seite; die zuletzt hinzugefügten Dateien stehen oben. „Ersetzen“ aus 4.9 gab es nicht und kommt
  nicht dazu. Zeilenbilanz −1 124.
- **7b „Bilder“** (b2e43bf9): Der Bereich heißt in vier Sprachen „Bilder“; Weg und Kennung bleiben
  `bibliothek`, die alten Namen finden sich über die Suche. Zeilenbilanz −5.
- **7c Schlagworte** (06c63fdb): Schlagworte und die Farben der Kategorien entfallen (Migration
  0015), mit ihnen fünf Befehle und die Schlagwortseiten der Website. Die Seite „Einordnung“ heißt
  „Kategorien“ (E38). Zeilenbilanz −408.
- **7d Kern** (42dc4afe): Stände vor Format 5, die Bereinigungen aus 0.x, die Prüfung übernommener
  Favicons beim Öffnen (jetzt Migration 0016) und das Modul `src/datenschutz.rs` ohne Code
  entfallen, dazu `website_bilder` ohne Aufrufer. `text_veroeffentlichung_setzen` bleibt als
  Befehl der Schnittstelle. Zeilenbilanz −305.
- **7e Dokumente:** `docs/OBERFLAECHE.md` beschreibt nur den jetzigen Stand (1 435 auf 714
  Zeilen); `docs/BEFEHLE.md` nennt 121 Befehle; die Messung steht in Abschnitt 2. Zeilenbilanz −696.
- **Zeilenbilanz Etappe 7: −2 538** (7a −1 124, 7b −5, 7c −408, 7d −305, 7e −696).
- **Gemessen** seit dem Ausgangsstand (`261ffe56`): Rust unter `src/` 43 263 auf 38 759 Zeilen
  (−10 Prozent), JavaScript der Oberfläche 20 508 auf 16 003 (−22 Prozent), deutsche Textschlüssel
  2 242 auf 1 623 (−28 Prozent). Die Schätzung ist nicht erreicht. Webspace, Sicherung und
  Wiederherstellen (Etappen 5 und 6) sind neu dazugekommen.

### Reihenfolge

```
0 Sofortkorrekturen ─► 1 Ein Knopf ─► 2 Ein Inhaltstyp ─► 3 Bausteine
                                                     └─► 4 Aussehen
                       5 Online bringen (unabhängig, nach 1)
                       6 Einstellungen (unabhängig)
                       7 Ballast (läuft mit, Abschluss zuletzt)
```

- **Etappe 1 vor 2:** Das neue Veröffentlichen braucht den Ort eines Texts noch nicht. Es nimmt dem
  Alltag die meiste Last ab.
- **Etappe 2 vor 3:** Gestaltet wird nur einmal, am gemeinsamen Bausteinmodell.
- **Parallel möglich:** 5 und 6 berühren andere Dateien als 2 bis 4. Sie können nebenher laufen,
  jede in einer eigenen Sitzung.

## 7 Entscheidungen des Betreibers

Für jede Frage steht meine Empfehlung dabei. Etappe 0 braucht keine Entscheidung.

**Beschlossen am 8. 12. 2026:** Der Betreiber hat alle zehn Empfehlungen angenommen („Ja, alle
übernehmen“). Sie stehen als E28 bis E37 in `docs/UMBAU.md` › 8.

| Nr | Frage | Empfehlung |
|---|---|---|
| V1 | Werden Seiten zu Texten (ein Inhaltstyp mit Ort: nur hier, Seite, Beitrag)? | **Ja.** Ein Editor, eine Bausteinbibliothek, ein Ort für alles Geschriebene. |
| V2 | Entfällt das Vormerken von Revisionen? Veröffentlicht wird dann die gespeicherte Fassung; zurückhalten geht per Häkchen. | **Ja.** Es stammt aus der Redaktionszeit; der Kern behält die feste Fassung je Text. |
| V3 | Werden die Themes auf vier kuratiert und alle „Gestaltungen 1“ entfernt? | **Ja.** Welche vier, entscheidest du anhand der Bildmatrix aus Etappe 3. |
| V4 | Wird die Bibliothek zu „Bilder“ (mit Dateien zum Herunterladen, ohne Leseansicht, Anmerkungen und Volltextsuche)? | **Ja.** Auf die Website gehen nur Bilder und Dateien; Recherche gehört nicht zum Kern der Vision. |
| V5 | Entfallen die Schlagworte, und bleiben Kategorien die einzige Einordnung? | **Ja.** Eine Einordnung genügt für einen persönlichen Blog. |
| V6 | Entfällt der Code für mehrsprachige Inhalte ganz? Bisher hielt E3 den Weg offen. | **Ja.** Die Oberfläche bleibt viersprachig; eine Website hat eine Sprache. |
| V7 | Darf bei der Anmeldung mit SSH-Schlüssel die Probedatei über HTTPS den Server belegen, statt den Fingerabdruck von Hand zu vergleichen? | **Ja, wahlweise und erst nach eigener Sicherheitsprüfung.** Der Vergleich von Hand bleibt der Rückfall und gilt immer bei der Anmeldung mit Passwort. |
| V8 | Erzeugt Publisher Impressum und Datenschutzerklärung aus einem kurzen Formular als Vorlage? | **Ja,** als Vorlage mit dem Hinweis, sie zu prüfen; der Inhalt passt zu dem, was Publisher technisch tut. |
| V9 | Wird die A4-Ansicht des Editors zur „Druckansicht“ auf Wunsch, und ist fließender Text der Standard? | **Ja.** |
| V10 | Bleiben mehrere Websites möglich, aber verborgen bis zur zweiten? | **Ja.** Es kostet wenig und stört niemanden. |

## 8 Risiken

| Risiko | Was dagegen hilft |
|---|---|
| Etappe 2 ist groß (Datenmodell, Editor, Renderer) | in drei Teilschritten: Renderer vereinen, dann Daten, dann Editor; nach jedem Teilschritt grün |
| Schutz geht beim Verstecken verloren | nur Darstellung ändern, Befehle und Prüfungen unverändert; Sicherheitsdurchgang in Etappe 5 |
| Rückschritt bei Bedienung mit Tastatur und Vorlesenden | die bestehenden Abläufe für Zugänglichkeit bleiben Pflicht; neue Fenster mit Fokusführung |
| Der Umfang wächst wieder | Regel: Jede Etappe entfernt mindestens so viele Zeilen, wie sie hinzufügt; die Bilanz steht im Commit |
| Vorlagen für Rechtstexte sind keine Rechtsberatung | klarer Hinweis; Inhalt nur zu dem, was Publisher nachweislich tut |
| Noch kein echter Hoster getestet (F5) | Der Assistent wird an der Prüfumgebung mit Apache gebaut und mit dem ersten echten Hoster abgenommen |

## 9 Nicht in diesem Plan

- **Kein neuer Funktionsbereich:** keine KI, keine Konten, kein Export nach PDF oder Word (UMBAU 3.2
  gilt weiter). Drucken geht über die Druckansicht und den Druckdialog des Systems.
- **Keine Änderung an der Verschlüsselung,** den Schlüsseln oder dem Briefkasten.
- **Die Sie-Form der Rechtstexte und Kernmeldungen** bleibt zurückgestellt (Antwort des Betreibers
  vom 8. 12. 2026). Etappe 7 verkleinert ohnehin die Menge der Texte.
