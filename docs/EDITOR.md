# Manuskript und Schreibprüfung ab 0.6.0

Die ursprünglichen Blockkennungen, Revisionen, Freigaben und Konfliktprüfungen
bleiben erhalten. Neue Migration 0095 ergänzt ausschließlich persönliche Prüfeinstellungen.

## Schreiben und Seiten

Ab 1.0.0 hat der Editor eine Werkzeugleiste (unten, „Werkzeugleiste“). Die Formatvorlagen sind
Standard, Überschrift 1 bis 4 und Zitat; die numerische Überschriftenebene wird in Speicherung,
Version, Vorschau, Website sowie PDF/Word-Ausgabe erhalten. Strg+Alt+F setzt eine Fußnote an der
Schreibmarke; Strg+B, Strg+I, Strg+U und Strg+Umschalt+K bleiben. Der Text beginnt mit seinem Titel und
einem leeren Absatz; ein geleerter Titel wird als „Ohne Titel“ gespeichert, denn jeder Text braucht im
Kern einen Namen.

Eingefügt wird über die Galerie („Einfügen“ in der Leiste, `text-baustein`; „+“ am leeren Absatz,
`text-plus-<block>`) oder mit „/“ als erstem Zeichen eines leeren Absatzes (unten, „Einfügen“). Was man
wählt, tritt an die Stelle des leeren Absatzes, sonst kommt es nach dem gewählten Baustein.

Ab Etappe 2d (V9) fließt der Text auf jeder Breite: eine Spalte in Blattbreite (794 px), die mit
dem Text wächst, ohne Seiten und Zoom; auf dem Handy in voller Breite. Die Ansicht wählt die
Statusleiste: Weblayout (der Fließtext) oder Drucklayout (`text-ansicht-fliessend`,
`text-ansicht-einzeln`; auf dem Handy immer Fließtext). Das Drucklayout zeigt das Blatt in
Papiergröße mit Zoom, Einpassen und Seitenumbruch, ab 1.7.0 alle Seiten untereinander; die Gliederung nennt dort
Seitenzahlen.
Ab 1.0.0 bricht die Web-Engine die Seiten selbst um, zeilengenau, und gedruckt wird genau dieser
Satz (unten: „Drucklayout“, „Drucken und PDF“). Doppelseite und Lineal gibt es nicht mehr; wer die
Doppelseite gemerkt hatte, sieht das Drucklayout. Die Ansicht (`publisher.editor.ansicht`) und die
Gliederungstiefe werden im Browser gemerkt. Wer noch keine gewählt hat und ein Dokument öffnet (.docx, .odt und
die anderen), sieht es ab 1.7.0 im Drucklayout, wie in Word.

**Enter, Rücktaste und Entf wirken wie in Word** (ab 1.7.0, `teilen`, `seiteBeginnen`, `verbinden`,
`verbindenNaechster` in `seiten/text.js`; geprüft in `enter_170`). Das gilt für alle Arten mit laufendem Text
(Absatz, Überschrift, Listenpunkt, Zitat, Infokasten):

- **Enter am Anfang:** Darüber entsteht ein leerer Absatz (in einer Liste ein leerer Punkt); der Absatz selbst rückt
  nach unten und bleibt, wie er ist, mit Kennung, Art und Schreibmarke. So schiebt Enter eine Überschrift auf die
  nächste Seite. Die leere Zeile ist immer ein Standardabsatz, damit keine leere Überschrift in der Gliederung steht.
- **Enter mitten darin:** Beide Teile behalten Art, Stufe und Ausrichtung; die Quelle eines Zitats geht mit dem hinteren.
- **Enter am Ende:** ein Standardabsatz, in einer Liste der nächste Punkt. Ein leerer Punkt beendet die Liste.
- **Rücktaste am Anfang:** Ein Listenpunkt verliert erst sein Zeichen. Eine leere Zeile oder ein Seitenumbruch
  davor verschwindet, und der Absatz bleibt, wie er ist. Steht davor Text, hängt er sich dort an und übernimmt
  dessen Art. In der leeren Zeile unter dem Titel führt sie an dessen Ende zurück.
- **Entf am Ende:** dasselbe nach vorn. Ein leerer Absatz verschwindet, und der nächste bleibt, wie er ist.
- **Strg+Enter** (macOS: Cmd+Enter): ein Seitenumbruch an der Schreibmarke. Seiten der Website kennen keinen; dort
  und in Bausteinen, die sich nicht teilen lassen, folgt ein Standardabsatz, wie bei „Absatz darunter“ im Menü am
  Griff. Bestehende Quellen und die zweite Spalte bleiben erhalten.

Umschalt+Enter fügt einen Zeilenumbruch ein. In der Zitatquelle und in der letzten Tabellenzeile führt Enter zu einem
Standardabsatz. Eine leere Schrittzeile beendet die Schrittliste. Tab und Umschalt+Tab bewegen sich durch Tabellenzellen;
Tab am Ende ergänzt eine Zeile. Rückgängig und Wiederholen umfassen auch Strukturänderungen und angenommene
Schreibkorrekturen. Die Website zeigt leere Absätze nicht; im Drucklayout, im Druck und in Word-Dokumenten sind sie
leere Zeilen. Beim Öffnen eines Dokuments kommen sie mit (`dokumente/aufbau.rs`, `leerzeilen_setzen`), außer vor
einem Seitenumbruch, zwischen nummerierten Punkten, am Ende des Texts und als die eine Zeile, die Word unter jeder
Tabelle verlangt.

## Gliederung

Ab Etappe 2d steht die Gliederung zuunterst in der rechten Seitenleiste (docs/OBERFLAECHE.md,
„Ein Text, eine Seite“). Ihre Sprungliste liest die aktuellen Überschriften H1 bis H4 und zeigt im
Drucklayout die Seite, auf der die Überschrift steht. Ein Klick zeigt diese Seite und setzt die
Schreibmarke in die Überschrift. Eingeklappt nennt die Karte die Zahl der Überschriften.

Ab 1.0.0 zeigt die Karte darüber den Schalter „Auf der Website zeigen“ (`text-gliederung-schalter`,
`text_gliederung_setzen`, docs/TEXTE.md): Eingeschaltet zeigt die Website ein Inhaltsverzeichnis aus
den Überschriften H1 bis H3, wahlweise „Über dem Text“ oder „Links neben dem Text“
(`text-gliederung-oben`, `text-gliederung-links`), bei Seiten und Beiträgen und in jedem Theme.
Vorgegeben ist er aus; in der Blogübersicht und im Feed steht sie nie.
Einstellungen › Du und Publisher wählt, bei welchen Arten von Texten (nur hier, Seiten, Beiträge)
der Schalter erscheint (`pe-gliederung-<ort>`, `publisher.editor.gliederungAngebot`); ist die
Gliederung eines Texts an, bleibt er dort, damit sie sich ausschalten lässt.

## Lokale Schreibprüfung

Die Prüfung läuft nach einer Schreibpause auf dem eigenen Publisher-Server und verwendet die
Sprache der Textfassung, unabhängig von der Menüsprache. Manuskripte und Wörter verlassen die
Installation nicht. Unveränderte Grundwörterbücher stehen unter `woerterbuecher/`; Quellenstände,
Prüfsummen und die gewählten Lizenzen nennt `QUELLEN.json`. Die dortigen Lizenzen werden mit dem
Abbild ausgeliefert. Spellbook wird unverändert unter MPL-2.0 verwendet. Der deutsche Wortschatz
steht unter CC0; englischer Wortschatz unter seinen SCOWL-Lizenzen, Französisch und Spanisch unter
MPL-2.0. Das deutsche Wörterbuch ergänzt eine begrenzte Prüfung zusammengesetzter Wörter.

Rote Wellenlinien markieren mögliche Rechtschreibfehler, blaue eindeutige Abstandsfehler bei
Satzzeichen, doppelte Kommas und mögliche Wortwiederholungen. Französische Satzzeichen beachten
den geschützten Abstand. Es handelt sich um Wörterbuch- und Regelprüfung, keine vollständige
semantische Grammatikprüfung. Vorschläge werden erst durch die bewusste Auswahl übernommen.

Rechtsklick auf eine Markierung oder Umschalt+F10 an der Stelle öffnet Vorschläge sowie Einmal
ignorieren, Immer ignorieren und Zum Wörterbuch hinzufügen. Letzteres steht bei Wörtern zur
Verfügung. Einmal ignorieren gilt für diese Fundstelle bis zur nächsten Änderung. Dauerhafte
Wörter und Ausnahmen werden je Konto und Sprache gespeichert. Die Wörterbuchansicht im Menü
Schreibprüfung erlaubt ihr Entfernen; auch das Ausschalten der Prüfung ist dort möglich.

Die unveränderlichen Wörterbücher werden gemeinsam gelesen. Persönliche Einträge stammen immer
aus dem Sitzungskonto, nie aus einer übergebenen Konto-ID. Kontolöschung entfernt sie per
Fremdschlüssel. Die Schreibprüfung ändert keinen Manuskriptinhalt und keine Revision. UTF-16-Offsets
passen auch bei Emoji und kombinierten Akzenten zum Browser. Sichtbare Felder werden verzögert
geprüft; überholte Antworten und Ergebnisse eines vorherigen Kontos werden verworfen. Markierungen
verwenden die CSS Highlight API, bei älteren Browsern reine Textspannen mit erhaltener Auswahl.

Grenzen der Rechnung (ab 0.8.3, `crate::plaetze`): Höchstens zwei Prüfungen oder
Vorschlagsrechnungen laufen zugleich (je Konto zwei, Vorschläge je Konto eine). Ein Platz bleibt
belegt, bis die Rechnung fertig ist, auch wenn die Anfrage vorher abbricht; wer keinen Platz
bekommt, erhält 429 `schreibpruefung_belegt`. Vorschläge der Wörterbücher (Englisch,
Französisch, Spanisch) gibt es für Wörter bis 32 Buchstaben, die Ähnlichkeitssuche über die ganze
Wortliste bis 20 Buchstaben; längere Wörter bekommen sofort eine leere Liste. So kostet ein Wort
auch im ungünstigsten Fall deutlich unter einer Sekunde Rechenzeit.

## Ergänzungen ab 0.7.0

Zeichenformate werden als geprüfte UTF-16-Bereiche in `daten.formate` gespeichert, niemals als
fremdes HTML. Felder sind `t` (Blocktext), `q` (Zitatquelle), `r` (rechte Spalte), `s<N>`
(Schritt), `c<Zeile>_<Spalte>` (Tabelle), `p<N>_u` und `p<N>_b<M>` (Bildunterschrift und
Bildtexte) sowie `e<N>_<Feld>` (Sammlungen). Nur bekannte Formate, sichere Linkadressen und
gültige Zeichengrenzen werden angenommen. Eine Fußnote kann unmittelbar an der Schreibmarke
stehen. Der Textinhalt bleibt Klartext für Suche, Kommentare und bestehende Analysewege.
Absatzteilung, Zusammenführen, Änderungen und Rückgängig führen die Zeichenbereiche mit.
Die Rechtschreibprüfung bewahrt diese Formate auch ohne CSS Highlight API.

Ein Word-Dokument enthält echte Word-Fußnoten und Hyperlink-Beziehungen (ab 1.0.0 über Exportieren ›
Als Word speichern, `werkstatt_text_speichern_als`). Die Ausgaben von 0.7.0 als PDF mit eigenem Satz und als
eigenständige HTML-Datei gibt es ab 1.0.0 nicht mehr: Das PDF ist der Druck des Drucklayouts (unten,
„Drucken und PDF“), in der Schrift des Editors, die Anmerkungen stehen wie dort unter ihrem Baustein.

Die Bausteinfamilien wurden anhand PageSetter, Stand
`40510b7a9abe483927f75bdbb4356147f456a361`, geprüft: `modelle.py`, `blockbaum.py`,
`static/js/studio.js`, `templates/blockinhalt.html`, `templates/render.html`, `export.py` und
die Webstile. Publisher übernimmt die Inhaltslogik als eigene strukturierte Familien:
Bildfolge (einschließlich Bildstreifen, Bilddialog, Bildmoment und 4/6/9-Bildraster), Karten,
Kennzahlen, Fragen/Antworten, Zeitleiste und Checkliste. Sprechblasen, Gedankenblasen und
Erzählkästen sind Bildtexte. Bestehende Galerie, Bild/Text, Tabelle, Spalten, Einbettung und
Infokasten bleiben erhalten. Kapitelauftakt, Randnotiz und Vergleich verwenden die bestehenden
Blockarten. Ab Etappe 2d (docs/VEREINFACHUNG.md 4.3) gibt es keine Einträge mehr für
Kapitelauftakt, Randnotiz und Vergleich; bestehende Blöcke bleiben unverändert. Ab Etappe 3 ist die
Bildfolge die Galerie mit der Anordnung „Folge“ (`galerie {anordnung: "folge"}`), „Text + Bild“ ist
„Bild und Text“ mit dem Bild rechts (`bild_text {bildseite: "rechts"}`); ältere Blöcke kommen beim Lesen
in dieser Form an (`bloecke::neue_form`). Formulare und Seitennavigation aus PageSetter bleiben Website-Funktionen; sie werden
nicht als scheinbar aktive Manuskriptformulare dargestellt. Alle neuen Medienverweise durchlaufen
die bestehenden Rechteprüfungen und die positive Veröffentlichungsprojektion.

Die Website lädt für die neuen Inhaltsklassen zusätzlich `themes/textbausteine.css`. Die
eingefrorene `basis.css` und die vorhandenen Theme-Dateien bleiben bytegleich; der Zusatzstil
verwendet ausschließlich die neuen Bausteinklassen und Fußnoten.

Hauptgruppenverhalten und die zuletzt gewählte Gruppe der Galerie werden in diesem Browser gemerkt.
Das eigene Anordnen der Palette (0.7.0) gibt es ab 1.0.0 nicht mehr: Die Galerie hat eine feste Folge.
Der Navigationsbereich Texte liest die fünf tatsächlichen Bearbeitungen
aus der Textliste und führt ein direkt geöffnetes älteres Projekt innerhalb dieser fünf Plätze mit,
damit seine Unterseiten erreichbar bleiben. Die Liste aktualisiert sich nach dem Speichern und beim Zurückkehren ins Fenster sowie
im aktiven Fenster alle 30 Sekunden. Das Schließen eines Hauptbereichs bleibt ausdrücklich möglich.

Aufklappende Flächen verwenden `B.platzieren` beziehungsweise `B.verankern`: Koordinaten und Grenzen
stammen aus `visualViewport`, Flächen wechseln nach oben und erhalten bei Bedarf eigenen Scrollraum.
Menüs und Schwebefenster verwenden die Popover-Top-Layer, damit transformierte Papierseiten sie
nicht skalieren oder abschneiden. Ältere Browser erhalten einen Portal-Rückweg. Resize, Scrollen
und Inhaltsänderungen führen die Lage nach; Escape führt zum Auslöser zurück. Dieselbe Logik gilt
auch für Schreibprüfung, Quellenaktionen, Hinweisfenster und Personen-/Verlaufsübersichten.

Die Anpassungen sind additive Blockdaten und persönliche Browserpräferenzen. Es gibt keine
Änderung bestehender Datenbankmigrationen; der Schemastand bleibt 95.

Ab Etappe 3 stehen Spalten zu zweit oder zu dritt (`spalten {spalten?: 3, mitte?, rechts}`, die
mittlere Spalte trägt Formate unter `m`), Fragen klappen auf der Website auf (`<details>`), und
Karten tragen je ein Bild aus der Bibliothek und ein Ziel wie der Knopf (`eintraege[] {medien?,
alt?, link?}`). Die öffentliche Fassung eines Texts nennt die Bilder von Galerien und Karten nur
als Kopie der Veröffentlichung, nie mit ihrer Kennung in der Bibliothek. Der Abschnitt mit
Hintergrund (`abschnitt {titel?, hintergrund?: "kraeftig"}`, Text im Block) und „Zeitleiste oder
Schritte“ (`zeitleiste {form?: "schritte"}`, als Schritte ohne Zeit) kommen dazu; Aufmacher, Aufruf
und Abschnitt erscheinen auch in Beiträgen, Neueste Beiträge und Kontaktformular nur auf Seiten.
Checkliste und Schrittliste stehen nicht mehr in der Palette; ihre Blöcke bleiben les- und
bearbeitbar.

Seitenvorlagen (Startseite, Über mich, Team, Angebot, Projekt, Kontakt) sind nur vorbelegte
Bausteine mit Platzhaltertext in der Sprache der Website (`website::vorlagen`). Ab 1.0.0 bestehen
sie aus Abschnitten des Baukastens samt Gestaltung und stehen als Gruppe „Vorlagen“ in der Galerie
(`text-palette-tab-vorlagen`, `text-vorlage-<art>`): In einem leeren Text ersetzen sie den leeren
Absatz, und „Ohne Titel“ wird zum Titel der Vorlage; sonst kommen sie wie ein Baustein nach dem gewählten.
Die Einrichtung einer neuen Website legt ihre ersten Seiten aus denselben Vorlagen an.


## Ergänzungen ab 0.8.0

Fußnotenmarken sind atomare, nicht editierbare Knoten außerhalb des Klartextinhalts. Entf vor der
Marke und Rücktaste dahinter entfernen das Format und die zugehörige Anmerkung. Bereichslöschen,
mobile `beforeinput`-Ereignisse und Rückgängig führen dieselben Zeichenbereiche mit. Eine Markierung
wird bei Formataktionen zusätzlich synchron gelesen, weil `selectionchange` verzögert eintreffen kann.
App-Auswahllisten bleiben unabhängig vom Manuskriptzoom. Strg/⌘K ist überall der globalen Suche
vorbehalten. Link einfügen verwendet Strg/⌘Umschalt+K.

Die Dateiausgabe von 0.8.0 mit Optionen (Gliederung, Stand, Titel, Tiefe, Position) und einem
Inhaltsverzeichnis in PDF, Word und HTML gibt es ab 1.0.0 nicht mehr. Geblieben sind das
Word-Dokument (ohne Inhaltsverzeichnis) und das PDF als Druck des Drucklayouts; beide
sichern vorher ausstehende Änderungen.


## Ergänzungen ab 0.8.3

**Fußnoten in Lesereihenfolge.** Website und Dateiausgabe bereiten einen Text mit derselben
Funktion vor (`inline::vorbereiten`): Fußnoten zählen durchgehend über den ganzen Text, in der
Reihenfolge, in der man liest (`inline::lesefelder`): Zitat vor Quelle, linke vor rechter Spalte,
Tabellen zeilenweise, Bildunterschrift vor den Bildtexten, Sammlungen in der Folge ihrer Felder,
innerhalb eines Felds nach der Stelle. Dieselbe Fußnote trägt so auf der Website, in PDF, Word
und HTML dieselbe Nummer; Word nummeriert seine echten Fußnoten in derselben Reihenfolge. Die
Website zeigt eine Anmerkungsliste am Textende statt einer je Block. Leere Schritt- und
Checklistenzeilen zeigt keine Darstellung; ihre Fußnoten zählen nicht.

**Absätze und leere Bausteine.** Leerzeilen trennen Absätze auch dann, wenn ein Absatz Formate
trägt; Spalten und Bildblöcke ohne Bild bestehen wieder aus mehreren Absätzen (wie vor 0.7.0).
Fußnoten im weggelassenen Leerraum rasten am Ende des vorigen Absatzes ein. Leere Tabellen und
Schrittlisten entfallen auf der Website und in Dateien.

**Bild und Text auf der Website** (ab Etappe 0 von docs/VEREINFACHUNG.md): In Texten stehen Bild
und Text nebeneinander wie im Editor (`zwei-spalten bild-und-text`, bei Text mit Bild das Bild
rechts; die Klasse `mitte` entfällt, weil sie in Beiträgen den Text mittig setzte, die Höhe gleicht
das Theme aus), im Feed bleibt es ein Bild mit Unterschrift.

**Checkliste auf der Website.** Das Theme zeichnet die Kästchen (`li.erledigt` gefüllt mit Haken,
sonst leer); das Zeichen ☑ oder ☐ steht unsichtbar im Text (`span.unsichtbar`) für Vorleseprogramme
und Darstellungen ohne Stil. Der Feed kennt keine Stile und zeigt das Zeichen.

**Bildtexte.** Unterschriften von Abbildungen und Galerien behalten auf der Website ihre Formate,
Links und Fußnoten.

**Zeilenenden.** CRLF wird beim Speichern zu LF, und die Formatbereiche wandern mit
(`inline::zeilenenden`). Texte, die vorher mit CRLF gespeichert wurden, rechnen Website und
Dateiausgabe beim Darstellen ebenso um.

**Angenommene Vorschläge.** Ersetzter Text innerhalb eines Formats bleibt formatiert. Ein Format
des Autors wächst aber nicht über neuen Text an seinem Rand: Endet es genau dort, wo eine Änderung
beginnt, oder beginnt es genau hinter einer Einfügung, bleibt der neue Text ohne dieses Format.

**Dateiausgabe.** Schritt- und Checklistenzeilen trennt das Word-Dokument wie Website und
Formatkennungen nur an LF; die Nummern laufen über die gezeigten Zeilen. Die Zeichenformate zerlegt
es in einem Durchlauf über die sortierten Grenzen, Word-Läufe entstehen direkt als XML. (Die Ausgabe
als HTML und die Begrenzung je Konto von 0.8.3 sind mit den Konten und der HTML-Datei entfallen.)

**Zuletzt bearbeitete Texte.** Für die Seitenleiste gibt es den schlanken Lesebefehl
`texte_zuletzt {anzahl?, dazu?}`: höchstens 20 neueste sichtbare Texte und die sichtbaren aus
`dazu` (etwa ein direkt geöffnetes älteres Projekt), je Text nur Kennung, Titel, letzte
Bearbeitung und Kategorien, mit derselben Sichtbarkeit wie `texte_liste` (docs/BEFEHLE.md).

**Deutsches Wörterbuch.** `build.rs` bereitet `woerterbuecher/de.txt` beim Bau vor (klein, NFC,
sortiert, ohne Doppelte); die Prüfung sucht binär im eingebetteten Text. Die Quelldatei bleibt
unverändert. Bis 0.8.2 baute die erste deutsche Prüfung ein `HashSet` mit rund 63 MB auf, das
dauerhaft im Speicher blieb.

## Ergänzungen ab 1.0.0

**Werkzeugleiste.** Über dem Blatt steht eine Zeile (`text-band`, docs/OBERFLAECHE.md › Ein Text), auf dem
Handy klebt sie unten: Rückgängig, Wiederholen, Formatvorlage, Fett, Kursiv, Link, Aufzählung,
Nummerierung, Ausrichtung, Bild, Tabelle, „Einfügen“, rechts „Vorschau“, „Exportieren“ (Word, PDF,
Drucken) und „Mehr“ mit allem Seltenen. Sie zeigt, was für die Schreibmarke gilt, und es gibt sie nur
einmal: keine Leiste an der Markierung, keine zweite Zeile. Was nicht in die Breite passt, wandert nach
„Mehr“. Strg+L, E, J richten aus. Rechtsbündig gibt es nicht, weil Blöcke nur links, zentriert und
Blocksatz kennen.

**Einfügen.** Eine Galerie mit höchstens fünf Gruppen: Text, Bilder, Gestaltung, mit der
Website-Funktion dazu Abschnitte der Website und Vorlagen; jeder Eintrag einmal, mit Skizze
(`P.abschnitte.katalog`, `P.abschnitte.fenster`). Dasselbe Verzeichnis speist die Liste hinter „/“
(`#ta-schnell`): Der Fokus bleibt im Absatz, was hinter dem „/“ steht, filtert (Wortanfänge zuerst), Pfeile
wählen, Enter oder Tab fügt ein, Esc schließt und lässt den Text stehen; passt nichts, verschwindet sie.

**Seite einrichten** (Mehr › Seite einrichten, `text-seite`). Format (A4, A5, Letter), Ausrichtung und
Ränder (Normal 2,5/2,5/2/2,5 cm, Schmal 1,27 cm, Breit 2,54/5,08 cm wie in Word) und der Schalter
„Seitenzahlen“ (Vorgabe an) gelten je Text auf diesem Gerät (`publisher.editor.seite.<id>`) für
Drucklayout, Druck, PDF und Word (`seite {format, ausrichtung, raender, seitenzahlen}`). Weblayout und
Website kennen keine Seite: Ein Text mit dem Ort „Seite der Website“ hat darum weder Drucklayout noch
Seitenumbruch noch „Seite einrichten“; exportieren lässt er sich.

**Word** setzt der Kern selbst (`src/dokumente/`), mit den Formatvorlagen von Word, und nur im
Programmfenster über den Dialog des Systems (`werkstatt_text_speichern_als`, docs/BEFEHLE.md). Das PDF kommt nicht mehr aus dem Kern (unten, „Drucken und PDF“).

**Speichern** (ab 1.4.0). Zweierlei: Etwa 1,5 s nach der letzten Eingabe sichert der Editor nebenher mit
`text_speichern`; das schützt vor einem Absturz. Ob die Änderungen gelten, entscheidet die Person: mit
„Speichern“ unten rechts (`text-speichern`), Strg+S oder „Veröffentlichen“. Was sie zuletzt gespeichert
hat (beim Öffnen: was sie geöffnet hat), ist die Basis (`d.basis`); weicht der Text davon ab, ist er offen
(`d.offen`), auch über einen Seitenwechsel hinweg. Führt „Rückgängig“ zur Basis zurück, ist nichts mehr
offen. Bevor die Arbeit endet (Fenster schließen, „Publisher beenden“, Update, Wechsel der Website), fragt
`app/schliessen.js` einmal für alle offenen Texte: „Speichern“ macht den Stand zur Basis; „Nicht speichern“
legt die Basis als neue Version ab, die verworfene Fassung bleibt unter „Versionen“, und ein neuer Text, den
noch niemand gespeichert hat, kommt in den Papierkorb; „Abbrechen“ und Esc führen zurück an die
Schreibmarke. Misslingt das Speichern, bleibt Publisher offen und nennt den Grund; antwortet es
nicht, kommt die Frage nach 3 s trotzdem. Kam der Text aus einem
Dokument, steht dabei, dass die Datei selbst bleibt, wie sie ist.

**Tempo** (ab 1.4.0). Eine Taste ändert nur ihr Feld: Der Browser zeigt den Buchstaben selbst, der Editor
führt Text und Formate mit, und sofort folgen nur Speicherstand und Rückgängig (`standZeigen`). Alles
andere (Wortzahl, Gliederung, Titel oben) zeichnet die Seite 350 ms nach der letzten Taste
(`spaeterZeichnen`). Auch dann bleiben die Zeilen dieselben Knoten: `zeileHolen` baut eine Zeile nur neu,
wenn ihr Block, seine Nummer oder ihre Umgebung sich geändert hat, und `P.halten` gleicht das Blatt an, statt
es auszutauschen. Die Regeln für CSS, die WebKit sonst bei jeder Taste den ganzen Text neu berechnen ließen,
stehen in docs/OBERFLAECHE.md › Darstellungskern.

Weil nicht mehr jede Taste alles zeichnet, gilt: Wer ein Feld außerhalb des Zeichnens ändert, meldet es
(`zeileAnders`, auch über `nachEingabe` und `feldAngleichen`). Sonst hielte `zeileHolen` die Zeile für
unverändert, und nach Strg+Z stünde der alte Text da. Der Teil `gleich_140` vergleicht Blatt und Text nach
gewürfelten Tasten, Zeichen für Zeichen mit Formaten und Fußnoten.

**Formate beim Tippen** (ab 1.4.0, `P.inline.aendern`) folgen Word: Neuer Text nimmt das Format des Zeichens
davor an, am Anfang des Absatzes das des Zeichens danach. Ein Link endet an seinem Ende. Eine Fußnote bleibt
an ihrem Wort; nur was vor ihr geschrieben wird, schiebt sie weiter.

**Markieren und Bewegen** (ab 1.4.0, `app/editor_bereich.js`). Jeder Absatz ist ein eigenes Schreibfeld;
eine Markierung über mehrere führt der Editor selbst (`P.bereich`: Anfang und Ende als Block und Stelle) und
malt sie mit der Auswahl des Browsers. Sie entsteht mit Ziehen, Umschalt und Klick, Umschalt und Pfeilen
(mit Strg wortweise), Strg+A, Strg+Umschalt+Pos1 und Ende; Bausteine dazwischen gehören ganz dazu. Löschen,
Überschreiben, Fett, Kursiv, Ausrichtung, Formatvorlage und Listen gelten für alles Markierte, Link und
Anmerkung nur innerhalb eines Absatzes. Am Rand eines Absatzes führen die Pfeile in den Nachbarn, auf und ab
bei derselben waagrechten Lage, auch durch Tabellen und bis zum Titel; Strg+Pos1, Strg+Ende, Strg+Pfeil
auf und ab, Bild auf und ab wirken im ganzen Text. Ein Klick neben oder zwischen die Absätze setzt die
Schreibmarke an die nächste Stelle. Markierten Text mit der Maus zu verschieben gibt es nicht.

**Zwischenablage** (ab 1.4.0, `app/editor_ablage.js`). Kopieren und Ausschneiden legen einfachen Text und
schlichtes HTML ab; in Publisher selbst kommen die Blöcke unverändert zurück. Fremdes HTML (Word,
LibreOffice, Google Docs, Browser) liest ein eigener kleiner Leser als Zeichenkette; es wird nie zu
Elementen der Seite (docs/SICHERHEIT.md). Es bleiben Überschriften, Absätze mit Ausrichtung, Listen (auch die
von Word), Zitate, Tabellen, Trennlinien, Fett, Kursiv, Unterstrichen, Durchgestrichen und Links mit
`http(s)`; Farben, Schriften und Bilder nicht. Einfacher Text wird je Zeile ein Absatz. Strg+Umschalt+V fügt
nur den Text ein. Steht die Schreibmarke im Titel, wie in jedem neuen Text, wird die erste von mehreren Zeilen
der Titel und der Rest kommt darunter (ab 1.5.0); ist sie ein Satz, bleibt der Titel. Eine Zelle und andere einzeilige Felder nehmen nur Text in einer Zeile.

**Text gestalten** (ab 1.5.0, `app/editor_gestalten.js`, `P.gestalten`). Macht aus einem Text
Überschriften, Listen und Bausteine, nach festen Regeln und ohne KI. `lesen(bloecke, {titel, zeichen})` zerlegt
die Absätze in Zeilen und fragt an jeder Stelle die Regeln der Reihe nach (`REGELN`: Trennlinie, Tabelle,
Checkliste, Kennzahlen, Zeitleiste, Fragen, Schritte, Nummerierung, Aufzählung, Angaben, Ablauf, Zitat,
Infokasten; zuerst Titel, zuletzt Überschrift); `anwenden(ergebnis, aus)` baut daraus die neuen Blöcke ohne die
Stellen in `aus`. Beides ändert den Text nicht. Die Regeln greifen nur bei eindeutigen Zeichen: „-“, „1.“, „#“,
„|“, „>“, „Hinweis: …“, „Zuerst … Danach …“, kurze Zeilen unter „Mitbringen:“ oder „So läuft es ab“, Fragen mit
Antwort, eine kurze Zeile über einem Absatz, geläufige Überschriften wie „Kontakt“ oder „Fazit“.
Signalwörter stehen auf Deutsch, Englisch, Französisch und Spanisch zusammen; die Sprache des Texts zählt nicht.

Ab 1.6.0 fasst es auch Abschnitte zusammen, die schon eine Überschrift haben (gesetzt oder als „## …“):

- `abschnitte`: mindestens drei Fragen als Überschriften (zwei unter „Häufige Fragen“) werden „Fragen & Antworten“;
  „Schritt 1: …“, oder „1. …“ unter einer Anleitung, wird die Zeitleiste als Schritte; mindestens drei kurze
  Abschnitte unter einer höheren Überschrift werden Karten. Karten gibt es nur, wenn dort **alle** Abschnitte gleich
  gebaut sind (je höchstens zwei Absätze und 260 Zeichen, keine Anschrift, keine Liste, kein Bild).
- `paare`: dasselbe in schlichtem Text, gleich unter einer Überschrift im Wechsel ein Name (bis drei Wörter) und
  ein kurzer Absatz.
- `einleitung`: ein kurzer erster Absatz über der ersten Überschrift wird ein Infokasten, wenn danach noch eine
  Überschrift folgt. Steht der Titel als einzige „Überschrift 1“ im Text, wie oft in Word, zählt der Absatz darunter. Ein Gruß, Kapitel oder eine eigene „Einleitung“ schließen das aus.

- **Jedes Wort bleibt.** Weg fallen nur Zeichen der Gliederung, die der Baustein selbst zeichnet. Formate, Links
  und Fußnoten wandern mit; stimmt die Zahl der Fußnoten danach nicht, gilt die Regel dort nicht.
- **Im Zweifel nichts.** Gedicht, Brief, Anschrift, Wortwechsel und Erzählung bleiben Absätze. Listen und
  Bausteine, die schon da sind, fasst keine Regel an, Überschriften nur als Teil gleich gebauter Abschnitte.
- **Leere Zeilen** verschwinden beim Einfügen (je Zeile ein Absatz), sagen aber, wo eine Liste endet. Darum
  merkt sich die Ablage sie vom letzten Einfügen (`eingefuegt`), nur im Speicher.
- **Ein Schritt.** „Übernehmen“ ist ein einziger Schritt für Rückgängig, mitsamt dem Titel. Einen Titel setzt
  Publisher nur, solange der Text „Ohne Titel“ heißt.

Eine neue Regel braucht in `gestalten_150` (`tests/oberflaeche/ablauf_bereiche/editor.py`) einen Text, den sie
trifft, und einen ähnlichen, den sie stehen lässt. Ob der Kern jeden Baustein annimmt, prüft `gestalten` im
Kernablauf (`tests/oberflaeche/kern.py`).

**Dokumente öffnen** (ab 1.3.0 `.doc`, `.odt` und `.rtf` neben `.docx`): über „Dokument öffnen …“ unter
„Mehr“ (`werkstatt_dokument_oeffnen`) oder vom System übergeben (`werkstatt_dokument_von_aussen`,
docs/ARCHITEKTUR.md). Jedes wird ein neuer Text im Editor, seine Bilder kommen in die Bibliothek; was nicht
mitkommt, nennt `hinweise` als Kennungen, und die Oberfläche sagt es in ihrer Sprache. Danach fragt ein
Fenster, ob auch das Original in die Bibliothek soll (`werkstatt_dokument_in_bibliothek`). Kennt Publisher
die Datei schon, öffnet es den vorhandenen Text. Die Leser stehen in `src/dokumente/`, je Format einer
(`docx_lesen`, `doc_lesen`, `odt_lesen`, `rtf_lesen`), und füllen denselben `Aufbau` (`aufbau.rs`): Dasselbe
Dokument ergibt in jedem Format denselben Text (`tests/dokumente.rs`). Das Zip liest der Kern selbst mit
Grenzen gegen Zip-Bomben (64 MiB je Teil, 256 MiB zusammen); eine beschädigte Datei ergibt eine Meldung.
Gespeichert wird weiter nur als `.docx`, und nie über die geöffnete Datei.

Das Word-Dokument folgt dem Satzspiegel des Drucklayouts (unten): dieselbe Schrift (eingebettet, nur
die benutzten Schnitte), Schriftgrade, feste Zeilenhöhen, Abstände, Einzüge und Farben, Papier, Ränder
und Seitenzahlen aus „Seite einrichten“. Alle Maße stehen an einer Stelle, `dokumente::docx::satz`:
Wer im Drucklayout ein Maß ändert, ändert es auch dort. Anders als in der Seitenansicht stehen im
Word-Dokument

- Fußnoten am Seitenende (echte Word-Fußnoten), nicht unter ihrem Baustein,
- Schritte und Checklisten als Listen („1.“, ☐ und ☑), der Infokasten ohne runde Ecken, eine Galerie
  untereinander, reine Website-Bausteine (Karten, Angebote …) als Absätze mit ihrem Text.

Gemessen mit LibreOffice 24.2 gegen Chromium: Alle Absätze außer denen im Blocksatz brechen Zeile für
Zeile gleich um (Word und LibreOffice stauchen im Blocksatz Wortabstände, der Browser dehnt nur). Beginnt
eine Seite mit einer Überschrift, lässt LibreOffice deren Abstand davor weg; die Seitenansicht behält ihn.
In Microsoft Word selbst ist das nicht gemessen.

**Bausteine ohne Bedienelemente im Text.** Im Blatt steht nur, was gedruckt wird. Jede Zeile
(`.ta-zeile`, ein gewöhnlicher Block mit `data-bid`, `data-art`) hat ihren Inhalt in `.ta-zinhalt`;
alles zur Bedienung trägt `data-bedien`, liegt außerhalb des Flusses und ändert keine Höhe:

- **Griff** (`text-griff-<block>`, links im Rand neben dem Baustein): sichtbar, wenn der Zeiger über
  dem Baustein steht oder der Fokus in ihm; mit der Tastatur über Umschalt+Tab aus dem Baustein zu
  erreichen. Er öffnet ein Menü: Absatz darunter, Nach oben, Nach unten, Duplizieren, Löschen. Löschen
  wirkt sofort; die Meldung bietet „Rückgängig“. Am leeren Absatz steht daneben das „+“ zum Einfügen.
  Auf dem Handy hat der Text keinen Rand für den Griff: Dasselbe Menü steht in der Werkzeugleiste.
- **Leiste des gewählten Bausteins** (`[data-blockleiste]`, `data-fuer="<block>"`): Sie verdeckt nie die
  Zeile über dem Baustein (`leisteLegen`). Ist neben dem Blatt Platz, steht sie dort auf seiner Höhe
  (`data-lage="neben"`), sonst fest an der Werkzeugleiste, am Computer darunter, auf dem Handy darüber
  (`data-lage="fest"`). Sie liegt nicht im Blatt und wächst deshalb nicht mit dem Zoom. Sie trägt die
  Einstellungen, die früher im Text standen: bei „Bild und Text“ die Seite des Bildes
  (`bl-bild-links`, `bl-bild-rechts`), bei Spalten 2 oder 3 (`bl-spaltenzahl-<n>`), bei der Tabelle
  Zeile und Spalte (`text-tabelle-zeile-<block>`, `text-tabelle-spalte-<block>`), bei Bildern „Bild
  wechseln“ und „Bild entfernen“ (`text-bild-<block>`, `text-bild-<block>-weg`), bei Galerie und den
  Bausteinen der Website ihre Umschalter (`P.bl.galerieLeiste`, `P.bau.leiste`), auf Seiten der
  Website die Leiste des Abschnitts (`P.abschnitte.leiste`). Vom Griff führt Tab hinein, Tab am Ende
  und Esc führen in den Baustein. Ein Baustein ohne Schreibfeld ist nach dem Einfügen gewählt.
- **Werkzeuge am Eintrag, am Bild und am Knopf** (`.bs-ui`, `data-bedien`): nur zu sehen, wenn der
  Zeiger darüber steht oder der Fokus darin ist, auf dem Handy am gewählten Baustein (unten, „Bausteine
  wie auf der Website“).
- **Leerer Bildblock:** ein ruhiger, gestrichelt gerahmter Platzhalter mit „Bild auswählen“ in
  der Mitte. Eine leere Galerie trägt „Bilder hinzufügen“ in ihrem Platzhalter.
- **Seitenumbruch:** Der Baustein ist im Drucklayout 0 hoch; seine Marke „Umbruch“ hängt am Bildschirm
  an der Stelle und druckt nicht.

**Bausteine wie auf der Website.** Die Bausteine der Website baut `P.bau.inhalt`
(`app/editor_bausteine.js`) so auf wie `darstellung.rs`; den Stil gibt `stil/editor-abschnitte.css`,
Vorbild sind `themes/basis.css` und `themes/textbausteine.css`. Es ist derselbe Aufbau, nicht dieselbe
Seite: Breite des Blatts, Schriftgrößen und Abstände gehören dem Editor. Genau zeigt es die Vorschau.

- **Farben und Theme:** Auf Seiten der Website trägt der Rahmen des Weblayouts
  `data-website="<theme>"` (`P.abschnitte.blatt`), die Zeilen bekommen Farben und Formen der Website als
  Variablen `--web-*`; daraus leitet das Stylesheet die Farben `--bs-*` eines Bausteins ab. `data-hg`,
  `data-breite`, `data-abstand` und `data-ausrichtung` an der Zeile zeigen die Gestaltung. Eigenheiten
  der sechs Themes (Versatzschatten, Linien statt Flächen, Satz in der Mitte) stehen am Ende der Datei.
  In Beiträgen, im Drucklayout und im Druck gelten die Farben des Papiers.
- **Felder:** einfache Texte sind ein `textarea` ohne Kasten über einer unsichtbaren Abschrift, die die
  Höhe hält (`schriftfeld`, `.bs-feld`); Texte mit Zeichenformaten bleiben Felder aus `seiten/text.js`.
  Enter führt in einem einzeiligen Feld ins nächste Feld des Bausteins, im letzten dahinter zu einem
  neuen Absatz. Datenmodell und Speicherung sind unverändert.
- **Aufklappfelder:** Ziel und Bildbeschreibung (`aufklappfeld`). Enter und Esc führen zum Werkzeug
  zurück. Ein ungültiges Ziel steht zusätzlich als Fehler am Baustein, auch wenn das Feld zu ist.
- **Luft zwischen den Bausteinen:** Auf Seiten der Website stehen sie im Weblayout mit dem Abstand der
  Website untereinander (`--abschnitt-luft`: 64 px, auf dem Handy 36 px; `data-abstand` klein und groß im
  Verhältnis dazu). In Texten und Beiträgen setzt ihn das Polster der Zeile (`PAD` in `seiten/text.js`).
  Die Leiste des gewählten Bausteins braucht hier keinen Platz; beim Wählen verschiebt sich nichts.

**Drucklayout: ein Fluss, eine Spalte je Seite, alle Seiten untereinander** (ab 1.7.0; bis 1.6.0 war nur eine
Seite zu sehen, mit Knöpfen zum Blättern). Das Papier (`[data-papier]`, skaliert) enthält genau einen Fluss mit
allen Bausteinen (`[data-blatt][data-fluss]`, derselbe Baum wie im Weblayout, kein zweiter zum Messen). Er ist ein
CSS-Mehrspaltensatz: Spaltenbreite und -höhe sind der Satzspiegel, `column-fill: auto`, jede Spalte ist eine Seite
(`geo`, `flussStil` in `seiten/text.js`). Hinter dem Fluss liegt je Seite ein weißes Blatt in Papiergröße mit seiner
Seitenzahl (`[data-blaetter] > [data-seitenblatt="<n>"]`, `blaetterSetzen`), dazwischen 24 px Lücke (`LUECKE`). Die
Engine bricht zeilengenau um (`orphans: 2; widows: 2`). Die Seite einer Stelle ergibt sich aus ihrer Lage
(`seiteVon`), die Zahl der Seiten aus dem Ende des Flusses (`[data-flussende]`); `d.lage` nennt je Baustein erste
und letzte Seite.

Dass die Spalten untereinander stehen, macht die Engine selbst (`stapelArt`, als `data-stapel` am Papier): Chromium ab
145 mit `column-wrap: wrap` und `column-height` („reihe“), WebKit mit `-webkit-column-axis: vertical` („achse“). Kann
eine Engine beides nicht (ein WebView2 ohne Aktualisierungen), stehen dieselben Blätter nebeneinander, und die Fläche
rollt waagrecht („quer“). Im Druckbogen bleibt der Fluss waagrecht (`druckStil`); beide brechen gleich um.

- **Umbruchregeln:** Absätze, Listenpunkte, Zitate, Schritt- und Checklisten teilen sich zwischen
  Zeilen, Tabellen nur zwischen ihren Zeilen (die Kopfzeile bleibt bei der ersten). Überschriften
  bleiben beim folgenden Baustein. Bilder, Kästen, Spalten, Galerien, Einbettungen und die Bausteine
  der Website werden nicht geteilt. Der Seitenumbruch erzwingt die nächste Seite.
- **Abstände:** Der Abstand vor einem Baustein ist sein Polster, der Abstand danach ein Außenabstand,
  den die Engine am Seitenende fallen lässt. So bleibt ein Absatz auf der Seite, wenn seine Zeilen
  passen, und weder das Ende des Texts noch ein Seitenumbruch öffnen eine leere Seite.
- **Rollen:** durch das ganze Dokument, wie in Word. „Seite n von m“ (`[data-seitenstand]`, `data-seite` am
  Papier) nennt die Seite in der Mitte der Fläche (`seiteZeigen`). Bild auf und Bild ab nehmen die Schreibmarke mit,
  auch aus und in Tabellen, Bildunterschriften und Kästen (`seitenweise` in `editor_bereich.js`). Die Fläche folgt
  der Schreibmarke nach Tasten und Klicks (`markeFolgen`, `inBlick`), ohne Neuaufbau und ohne den Fokus zu nehmen;
  wer rollt, bleibt, wo er ist, bis er wieder schreibt.
- **Zoom** ist `transform: scale` am Papier und nur am Bildschirm; er ändert den Umbruch nicht, und die Mitte des
  Blicks bleibt stehen. Strg und das Mausrad zoomen ebenso.
- **Seitenzahl:** unten in der Mitte des unteren Rands auf jedem Blatt, abschaltbar (Mehr › Seite
  einrichten, `text-band-seitenzahlen`).
- **Laden:** Schriften und Bilder sind geladen, bevor gedruckt wird (`document.fonts.ready`,
  `img.decode()`); kommt eine Schrift später, zählt der Editor neu.

**Satzspiegel.** Die Maße stehen in Punkt (1 pt = 4/3 px), Papier und Ränder kommen aus den
Twip-Tabellen (`FORMATE`, `RAENDER`; 1 Twip = 1/20 pt). Zeilenhöhen und Abstände sind Vielfache von
0,75 pt, also ganze Pixel: So setzen Bildschirm, Druck und PDF dieselben Zeilen. Schrift überall
„Source Serif 4 Dokument“, fett 700: die sechs statischen Schnitte aus
`gemeinsam/schriften/dokument/`, dieselben Dateien, die der Kern in Word-Dokumente einbettet. Die
variable „Source Serif 4“ der Oberfläche und der Website läuft 5 bis 6 % breiter und bräche Zeilen
anders um; im Drucklayout hat sie nichts zu suchen. Keine automatische Silbentrennung, kein `text-wrap: pretty` oder
`balance` (jede Engine bräche damit anders um).

| Element | Schrift | Zeile | Abstand davor / danach |
|---|---|---|---|
| Titel | 24 pt, 600 | 28,5 pt | 0 / 12 pt |
| Überschrift 1 | 20 pt, 600 | 26,25 pt | 18 / 6 pt |
| Überschrift 2 | 16 pt, 600 | 21 pt | 15 / 4,5 pt |
| Überschrift 3 | 13 pt, 600 | 18 pt | 12 / 3 pt |
| Überschrift 4 | 11 pt, 600 | 16,5 pt | 9 / 3 pt |
| Absatz, Listenpunkt | 11 pt | 16,5 pt | 0 / 6 pt |
| Zitat | 12 pt kursiv | 18 pt | 9 / 9 pt |
| Quelle des Zitats, Bildunterschrift (kursiv), Anmerkungen, Seitenzahl | 9 pt | 13,5 pt | |
| Infokasten, Tabelle | 10 pt | 15 pt | 9 / 9 pt |
| Bild, Bild und Text, Spalten, Galerie, Trennlinie | | | 9 / 9 pt |

Liste und Zitat sind 18 pt eingezogen; der Infokasten hat 9 pt und 12 pt Innenabstand; Tabellen haben
oben und unten eine Linie von 1,5 pt, zwischen den Zeilen 0,75 pt, die Zellen 4,5 pt und 6 pt
Innenabstand. Ein Bild steht in seiner natürlichen Größe (96 Pixel je Zoll), höchstens so breit wie der
Satz oder seine Spalte und 258,75 pt (345 px) hoch (`BILD_HOEHE` und `docx::satz::BILDHOEHE`), wie seine
Unterschrift links oder mittig, in „Bild und Text“ am äußeren Rand. Bis es geladen ist, hält sein Rahmen
die volle Höhe frei, danach zählt der Editor neu. Quelle und Bildunterschrift sind freiwillig: Leer nehmen
sie keinen Platz, und ihr Hinweis erscheint nur, solange der Zeiger auf dem Baustein steht oder der Fokus
darin ist. A4 mit normalen Rändern hat einen Satzspiegel von 453,6 × 714,35 pt. Die Seitenzahl steht bei
`top: calc(<Höhe>mm − (<Rand unten in pt> / 2 + 6,75) pt)`.

**Drucken und PDF.** „Drucken“ (Exportieren, `text-band-drucken`, Strg+P) und „Als PDF speichern“
(`text-band-pdf`) bauen denselben Druckbogen (`druckbogenBauen`): neben `#app` ein Abschnitt
`[data-druckbogen]` mit einem Blatt je Seite (`[data-druckblatt="<n>"]`), genau so breit wie das
Papier und 1 px niedriger, damit durch Rundung kein leeres Blatt folgt. Jedes Blatt enthält einen
kleinen Fluss in denselben Maßen mit Klonen nur der Bausteine, die diese Seite berühren (ohne
`data-bedien`, `contenteditable`, `id`, `data-k`), davor einen Abstandhalter in der Höhe, bei der der
erste dieser Bausteine in seiner ersten Spalte beginnt. So bricht die Engine ihn genau wie am
Bildschirm um, und das Blatt zeigt die passende Spalte. Die Größe des Papiers setzt ein eigenes
`<style>` (`@page { size: <B>mm <H>mm; margin: 0; }`), die Ränder stehen im Blatt. Beim Drucken ist
alles außer dem Druckbogen ausgeblendet (`body.ta-druckt`); am Bildschirm bleibt er unsichtbar.

- **Drucken:** Zuerst `werkstatt_drucken {breiteMm, hoeheMm}` (die Hülle stellt das Papier ohne Ränder
  ein und öffnet unter macOS den Dialog selbst); nach `{gedruckt: false}` (Windows, Linux, Browser)
  ruft die Oberfläche `window.print()`. Aufgeräumt wird nach `afterprint`, mit der nächsten Änderung,
  beim Verlassen des Texts und spätestens nach zehn Minuten. Wer über das Menü des Browsers druckt,
  bekommt den Bogen im letzten Augenblick (`beforeprint`).
- **PDF:** sichert den Text, baut den Bogen und ruft `werkstatt_text_pdf {id, breiteMm, hoeheMm}`; der
  Bogen steht, bis die Antwort da ist. `{gespeichert: "<Pfad>"}` meldet „Gespeichert: …“, nach einem
  Abbruch (`{gespeichert: null}`) bleibt die Oberfläche still; mit `dialog: true` (macOS, Browser)
  erklärt sie „Wähle im Druckdialog ‚Als PDF speichern‘.“ und geht den Weg von „Drucken“.
- **Aus dem Weblayout** zeigt der Editor für den Bogen kurz das Drucklayout und kehrt dann zurück.
- **Nachweis** (`tests/oberflaeche/ablauf_bereiche/druck.py`, in Chromium): gleich viele Blätter wie
  Seiten, jedes Wort auf demselben Blatt an derselben Stelle (erlaubt 1 px), das PDF der Engine mit
  gleich vielen Seiten in Papiergröße, und kein gewählter Baustein ändert Seitenzahl oder Lage.
- **WebKit (macOS, Linux):** Die Engine hält `break-after: avoid` im Spaltensatz nicht ein; eine
  Überschrift bliebe allein am Seitenende stehen. `gemeinsam/kern.js` misst das beim Start mit einer
  kleinen Probe (`haltregelPruefen`, kein Raten nach dem Namen der Engine) und setzt dann
  `pb-ohne-haltregel` an `<html>`: Der unteilbare Kasten der Überschrift reicht um ihren Abstand und
  zwei Zeilen (33 pt) weiter, ein gleich großer negativer Außenabstand zieht das Folgende wieder hoch.
  Der Kopf einer Tabelle und die Quelle eines Zitats können dort weiter allein am Seitenende stehen.
  Für die Seiten untereinander (1.7.0) in WebKitGTK 2.52 nachgemessen, Bildschirm gegen Druckbogen: drei Texte mit 3,
  6 und 8 Seiten, jedes Wort auf derselben Seite an derselben Stelle.
  Außerhalb der Tests in WebKitGTK 2.52 gemessen (Seitenansicht gegen das PDF, das die Engine über
  ihren Druckweg auf ein Blatt ohne Ränder schreibt, drei Texte mit 3, 6 und 8 Seiten): gleiche
  Seitenzahl, jedes Wort auf derselben Seite in derselben Zeile, waagrecht höchstens 0,93 px
  auseinander (WebKit meldet die Lage eines Worts nur auf ganze Pixel).

**Grenzen.** Für einen Baustein, der nicht geteilt werden soll und höher ist als der Satzspiegel
(etwa eine sehr große Galerie), gibt es keine eigene Regel: Die Engine teilt ihn am Seitenende nach
ihren Regeln. Eine leere Quelle unter einem Zitat behält im Druck ihre Zeile. Im Druck fehlen die Werkzeuge
der Bausteine; leere Felder und leere Bildplätze der Website-Bausteine behalten ihren Platz.
Anmerkungen stehen unter ihrem Baustein, nicht am Fuß der Seite. Das Word-Dokument bricht nach den
Regeln von Word um, nicht wie das Drucklayout.

**Lesemodus.** Mehr › Lesemodus zeigt den Text nur zum Lesen: dieselben Blöcke wie im
Blatt (`zeile(…, statisch)`), ohne Griffe und Leisten, in einer Spalte, die mit der Schriftgröße
mitwächst (`zoom`), damit die Zeile bei jeder Stufe etwa 70 Zeichen hält. Der Editor bleibt im
Speicher; Speichern und Rückgängig laufen unverändert weiter.
