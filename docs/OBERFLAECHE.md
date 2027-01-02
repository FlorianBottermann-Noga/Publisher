# Oberfläche

Dieses Dokument beschreibt die Oberfläche in `oberflaeche/`, wie sie jetzt ist. Maßgeblich ist der Code.
Befehle und ihre Formen stehen im Kopfkommentar jeder Seite (`backend/app/seiten/*.js`) und in
[BEFEHLE.md](BEFEHLE.md). Den Editor beschreibt [EDITOR.md](EDITOR.md), Texte und ihren Stand auf der
Website [TEXTE.md](TEXTE.md). Wer die Oberfläche ändert, führt dieses Dokument im selben Commit nach.

## Aufbau und Adressen

Die Oberfläche ist HTML, CSS und JavaScript ohne Bundler. Zur Laufzeit lädt sie nichts aus dem Netz.
Mit dem Kern spricht sie nur über `POST /api/befehl`, `POST /api/werkstatt`, die Upload-Routen und
gewöhnliche Links für Downloads.

`oberflaeche/gemeinsam/` liegt unter `/admin/gemeinsam/…`, `oberflaeche/backend/` unter `/admin/`. Die
Zuordnung setzt `src/oberflaeche.rs` um. Jeder Seitenweg (unter `/admin/`, vorn nicht `gemeinsam`
oder `app`, hinten keine bekannte Dateiendung) liefert `backend/index.html`. Pfade prüft der Kern streng:
kein `..`, keine versteckten Dateien, nur bekannte Dateiarten. Seiten verweisen absolut auf ihre Dateien
(`/admin/gemeinsam/stil/publisher.css`, `/admin/app/rahmen.js`).

```
gemeinsam/      symbole.js, kern.js (P), verbindung.js, bausteine.js (B), auswahl.js; stil/ (broadsheet.css,
                thema.css, publisher.css, schriften.css), schriften/ (Source Serif 4 und der Katalog für
                die Website, katalog.json; werkzeuge/schriften-holen.py), phosphor/ (nur die Lizenz
                für die Netzwerk-Symbole der Website), bilder/symbol.svg
backend/        index.html (Stile und Skripte in fester Reihenfolge, Marke <!--ATTRAPPE-->)
backend/app/    Register, Rahmen und gemeinsame Teile (navigation.js, rahmen.js, dokumente.js, ansichten.js, suche.js,
                medienfilter.js, bloecke.js, textstatus.js, beitragsschutz.js, editor_*.js,
                bibliothek_ordner.js, die Rechtstexte, anrede_sie.js); seiten/ (eine Datei je Seite
                oder Teil einer Seite); stil/ (seiten-schreiben, -listen, -website,
                -einstellungen, -bibliothek, -werkstatt.css, editor-abschnitte.css)
```

`index.html` lädt `broadsheet.css`, `thema.css`, `publisher.css`, dann die Seitenstile. Die Skripte:
`symbole`, `kern`, `verbindung`, `bausteine`, `auswahl`, dann Register, Rahmen und
gemeinsame Teile aus `app/`, die Seiten und zuletzt `anrede_sie.js`.

### Sicher bauen

Die CSP der Oberfläche ist `CSP_OBERFLAECHE` in `src/web.rs`:

```
default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; frame-src 'none'; frame-ancestors 'self'; base-uri 'none';
form-action 'self'; object-src 'none'; require-trusted-types-for 'script'; trusted-types 'none'
```

Im Programmfenster setzt die Werkstatt statt `frame-src 'none'` die Herkunft der Vorschau ein
(`Herkunft::csp_oberflaeche`, `src/herkunft.rs`). Trusted Types ohne Richtlinie heißt: kein HTML aus
Text. Seiten entstehen nur mit `P.h` und Textknoten.

- Text bleibt Text, auch `<b>` in einem Ordnernamen. Einen Schlüssel `html` kennt `P.h` nicht.
- `on…` nur mit einer Funktion; sonst setzt `P.h` nichts und meldet es in der Konsole.
- `href`, `src`, `action`, `formaction`, `poster`, `xlink:href` nur zur eigenen Herkunft oder zu einer
  aus `P.herkunftErlauben` (die Vorschau); `data:` und `blob:` nur für `img` (`P.adresseErlaubt`).
- `style` als Objekt setzt `P.h` Wert für Wert mit `style.setProperty`; einen Stil als Text schreibt nur
  der Code der Seiten. Eine Farbe aus Daten geht durch `P.farbe` (nur `#rrggbb`, sonst `null`).
- Ein Wert in einem Selektor geht über `P.auswahl(name, wert)` (mit `CSS.escape`). Eine Kennung
  (`data-k`) kommt aus der Stelle in einer Liste, nie aus fremdem Text (`…-ordner-nr-<i>`).

Die Vorschau im Rahmen hat `sandbox="allow-scripts allow-same-origin allow-forms"` und
`referrerpolicy="no-referrer"`; sie liegt in einer eigenen Herkunft.

### Wege

Wege sind Pfade unter `/admin/` und wechseln über die History-API ohne Neuladen. Links baut
`P.adresse(seite, teil…)`, `P.navigiere(…)` wechselt. Klicks auf `<a href="/admin/…">` fängt der Kern
ab, außer unter `gemeinsam/` und `app/`. Punkte in einem Abschnitt kodiert er als `%2E`. Alte Lesezeichen
mit Anker (`/admin/#/…`) schreibt er beim Start in die Pfadform um. `P.wege` ordnet drei Pfade unter
`schreibwerkstatt/` den Seiten zu; sonst gilt `/admin/<seite>/<teil…>`.

| Weg | Seite | Inhalt |
|---|---|---|
| `/admin/` (auch `/admin/website`) | `website` | die Übersicht, die Startseite |
| `/admin/schreibwerkstatt/texte` | `texte` | Alle Texte |
| `/admin/schreibwerkstatt/texte/<id>[/stelle/<block>]` | `text` | ein Text; `stelle` springt zu einem Block |
| `/admin/schreibwerkstatt/kategorien`, `…/einordnung` | `taxonomie` | führt zu Alle Texte und öffnet das Fenster „Kategorien“ |
| `/admin/schreibwerkstatt/papierkorb` | `texte`, Teil `papierkorb` | Papierkorb (im Fuß der Seitenleiste) |
| `/admin/bibliothek[/ordner/<id>]` | `bibliothek` | Bibliothek |
| `/admin/website/seiten[/neu]` | `website` | die Seiten der Website; `neu` öffnet das Fenster „Neue Seite“ |
| `/admin/website/aussehen[/farben \| kopf \| blog \| fuss]` | `website` | Aussehen, ohne Zusatz der Reiter Theme |
| `/admin/website/vorschau[/<text>]`, `…/angaben`, `…/webspace` | `website` | die übrigen Seiten der Website |
| `/admin/briefkasten[/ungelesen \| /<id>]` | `briefkasten` | Briefkasten, ein Brief |
| `/admin/einstellungen[/du \| sicherung \| updates \| ueber]` | `einstellungen` | eine Seite, springt zum Abschnitt |
| `/admin/hilfe[/<kapitel>]`, `/admin/nutzungsbedingungen`, `/admin/datenschutzhinweise` | je gleich | `#<id>` springt in den Rechtstexten |

Eine unbekannte Seite führt zur Startseite. Mit `umleiten(weg)` lenkt eine Seite einen Weg auf einen
anderen, und der Kern ersetzt die Adresse. So führen ältere Wege weiter: Teile eines Texts in den
Editor, `bibliothek/papierkorb` in den Papierkorb, `website/gestaltung/…` und `website/blog/…` zum
passenden Reiter von Website › Aussehen, `website/gestaltung/menues` zu Website › Seiten,
`website/einstellungen/…` und `website/kontaktformular/…` zu Website › Angaben, `website/seiten/<id>` zum
Text der Seite. Ohne geöffnete Website gibt es nur `/admin/`.

## Verbindung

`gemeinsam/verbindung.js`: `Verbindung.{befehl, werkstatt, hochladen, gesund, nichtAngebunden,
istAttrappe}`.

- Fachbefehle gehen als `POST /api/befehl {name, argumente}` an die geöffnete Website, Befehle der
  Werkstatt als `POST /api/werkstatt`. Uploads (Bilder, Logo, Favicon) gehen als multipart mit
  Fortschritt. Im Programmfenster speichert der Kern große Downloads über den Dialog des Systems.
- Köpfe: `X-Publisher-Api: 1` (ohne ihn nimmt der Kern keine ändernde Anfrage an),
  `X-Publisher-Anfrage` (zufällige Kennung; das Protokoll verknüpft damit einen Vorgang) und bei
  Fachbefehlen und Uploads `X-Publisher-Website` (die Website, für die die Oberfläche geladen ist).
- Ist inzwischen eine andere Website offen, antwortet der Kern 409 `andere_website`, und die Verbindung
  ruft `P.andereWebsite()`. Ohne geöffnete Website antwortet `/api/befehl` 409 `keine_website`.
- Fehler kommen als `{code, text, details, status}`. Antworten ohne diese Form werden übersetzt: 404
  `unbekannt`, 413 `zu_gross`, 429 `gebremst`, 502 bis 504 und Netzfehler `netz`.
- `nichtAngebunden(f)` erkennt `unbekannt` und `nicht_verfuegbar`; die Seiten sagen dann „Noch nicht
  verfügbar“ und zeigen keine Beispieldaten (`B.nichtAngebunden`).
- Steht `window.__PUBLISHER_ATTRAPPE__` bereit, beantwortet die Attrappe alles im Browser.

## Darstellungskern

`gemeinsam/kern.js` stellt `window.P` bereit. Bei jeder Zustandsänderung baut er die ganze Oberfläche
neu, einmal je Animationsbild (`P.setze(teil)`, `P.planen()`). Zwischen `pointerdown` und Klick und
solange die Leertaste auf einem Knopf liegt, wartet das Zeichnen; `P.nachBedienung(f)` läuft danach.
Was einen Neuaufbau nicht übersteht, hält `P.bleibend(schluessel, erzeugen)`, etwa die Schreibfelder des
Editors. `P.halten(element, schluessel, kinder)` (ab 1.4.0) hält einen Behälter samt Kindern: Gleiche Knoten
bleiben stehen, nur neue und fehlende ändern sich. So bleibt das Blatt eines langen Texts beim Zeichnen
unberührt. Ein Nachbar ohne Hörer mit `data-bleibt-gleich` (die Seitenzahl am Blatt) bleibt ebenfalls stehen,
solange er gleich aussieht: Kommt neben oder in den Spaltensatz ein neuer Knoten, setzt WebKit den ganzen Text noch einmal.

**CSS und WebKit** (ab 1.4.0): WebKit (das Programm unter Linux und macOS) berechnet bei manchen Regeln nach
jeder Änderung die Stile der ganzen Seite neu; in einem langen Text dauert eine Taste dann eine Sekunde und mehr.
Deshalb in allem, was neben dem Editor steht:

- kein `:focus-within` vor einem Nachfahren (`.a:focus-within .b`). Dafür setzt der Kern `data-fokus-in` an die
  Elemente in `FOKUS_IN` (kern.js); ohne Nachfahren dahinter ist `:focus-within` in Ordnung.
- kein `~ *` und kein `:has()` in einer Verneinung oder vor einem Geschwister, etwa
  `.a:not(:has(> .b)) + .c`. Was gilt, weiß die Oberfläche beim Bauen und schreibt es als Attribut
  (`data-schiebt` im Seitenkopf).
- `:empty`, `:first-child` und Ähnliches nur an einer Klasse (`.ta-quelle:empty`), nicht hinter `:is(…)`.
- `document.documentElement` nur ändern, wenn sich der Wert ändert (auch `lang`).

- **Seiten:** `P.seite(name, {bau, betreten, wechsel, umleiten, krumen, fokusFaehig})`. `betreten` läuft
  beim Wechsel auf die Seite, `wechsel` bei einem neuen Weg auf derselben. `P.beiWegwechsel(f)` läuft
  vor jedem Wegwechsel. `P.start(element, bau, {basis, start})` startet.
- **Fokus:** Nach dem Zeichnen findet der Kern das fokussierte Element über `data-k` wieder, sonst über
  seinen Pfad. Schließt ein Fenster, geht der Fokus an den Auslöser. `P.fokusZurueck(k, ms)` gibt ihn
  an eine Kennung, sobald sie erscheint (höchstens 3 s, nur auf demselben Weg; ein eigener Klick oder
  Tab bricht ab). Sonst greift `data-autofokus`. `P.danach(f)` läuft nach dem Zeichnen.
- **Bildlauf:** Jedes Element mit `data-scroll` behält seine Position über den Neuaufbau.
- **Texte:** `P.texte(bereich, {de, en, fr, es})` legt an, `t("bereich.schluessel", werte)` liest. Fehlt
  eine Übersetzung, gilt Deutsch. `P.sprache()`, `P.SPRACHEN`. `P.gleichbedeutend([…])` liefert einen
  Text in allen vier Sprachen. Die Höflichkeitsform steht unter [Anrede](#anrede).
- **Hilfen:** `P.icon(name, stil?, attr?)` (ein Symbol, siehe [Symbole](#symbole)), `P.zahl`, `P.zeit`,
  `P.groesse`, `P.kennung`, `P.stopp`.

## Layout

Links die Seitenleiste, oben die Kopfzeile mit dem Weg zurück, darunter die Seite aus `B.seite`: Seitenkopf
mit Funktionsleiste, Inhalt, wahlweise Kontextspalte oder rechte Seitenleiste, Statusleiste.

### Rahmen

`backend/app/rahmen.js` baut den Rahmen und startet die App.

- **Start:** Der Rahmen liest `werkstatt_stand`; die Sprache kommt aus der Werkstatt, vor der
  Einrichtung aus `publisher.sprache`. Fehlen Einrichtung, Zustimmung oder eine offene Website, zeigt
  `P.werkstatt.starten(app)` die [Werkstatt](#werkstatt) unter `/admin/`. Sonst startet er mit `start:
  "website"`. `P.werkstattUebernehmen(w)` übernimmt einen neuen Stand der Werkstatt.
- **Breiten:** Handy unter 600 px, Tablet 600 bis 1023 px, Desktop ab 1024 px (`P.leistenModus()`,
  `B.breite()`). Auf dem Desktop klappt die Seitenleiste zur Symbolleiste ein (`publisher.leisteZu`).
  Auf dem Tablet ist sie immer eingeklappt; der Klappknopf legt sie mit Fokusfang über den Inhalt. Auf
  dem Handy öffnet `nav-menue` eine Schublade (Wischen nach links schließt).
- **Seitenleiste** (`nav.pb-nav`, ab 1.0.0 ohne Marke): im Kopf ganz links der Klappknopf
  `nav-klappe`, daneben die Suche (`nav-suche`, eingeklappt als Symbol darunter; Strg+K oder ⌘+K),
  dann der Wechsler der Website, zuerst die Übersicht und die Bereiche als Baum (`role=tree`, Einträge `nav-<id>`,
  Chevron `nav-<id>-klappe`, offen gemerkt in `publisher.leiste.offen.<id>`). Tasten: ↑ ↓ Pos1 Ende,
  → öffnet oder geht zum ersten Kind, ← schließt oder geht zum Bereich, Leertaste klappt. Zähler
  (`nav-<id>-zahl`) nennt auch das `aria-label`. Im Fuß „Einstellungen“ (`nav-einst`) und als Symbole
  mit Namensschild Papierkorb (`nav-papierkorb`) und Hilfe (`nav-hilfe`). Liegt eine neue Fassung bereit,
  steht über dem Fuß der Knopf „Update … installieren“ (`nav-update`, Klasse `pb-nav-angebot`): Ein Klick
  lädt und installiert sie; eingeklappt nur das Symbol mit Namensschild.
- **Eingeklappt** zeigt die Leiste nur Symbole. Ein Bereich mit Kindern öffnet bei Hover, Klick oder
  Tastatur ein Menü (`#pb-nav-menue-<id>`); ein einzelner Eintrag zeigt seinen Namen.
- **Kopf:** links Zurück und Vor (`kopf-zurueck`, `kopf-vor`, wie `history.back()` und `forward()`;
  aus, wenn es keinen Schritt gibt: `P.verlauf.zurueck()`, `vor()`, aus der Nummer im
  `history.state`, die der Router mitführt), dann die Brotkrumen und ganz rechts „Veröffentlichen“
  (`P.veroeff.knopf()`). Auf dem Handy statt Pfeilen und Brotkrumen der Titel (`.pb-kopf-titel`) und die Suche
  als Symbol (`kopf-suche`). Seiten mit `titelOben` (`B.seite`) zeigen ihren Titel dort nur hier, samt der Zahl
  (`.pb-kopf-titel[data-zahl]`).
- **Brotkrumen** (`nav[data-k=krumen]`, Glieder `krume-<n>`): ab 1.0.0 nur, was über der Seite steht. Die Seite
  selbst nennt ihr Seitenkopf, die Übersicht steht über nichts; beide kommen nie vor. Kein Glied trägt deshalb
  `aria-current`, die Seite hat ihre `h1`.

  | Ort | Brotkrumen | Titel |
  |---|---|---|
  | Übersicht, Alle Texte, Bibliothek, Briefkasten, Papierkorb, Einstellungen, Hilfe, Rechtstexte | keine (dann fehlt auch die Navigation) | die Seite |
  | Website › Seiten, Aussehen, Angaben, Webspace | Website | die Seite |
  | Vorschau | Website / Vorschau | die Seite der Website |
  | Editor | Alle Texte | der Text, in der Kopfzeile |
  | Ordner der Bibliothek | Bibliothek / Ordner darüber … | der Ordner |
  | Brief, Kapitel der Hilfe | Briefkasten, Hilfe | Betreff, Kapitel |

  Ein Bereich, der nur seine Standardseite öffnet, ist derselbe Ort wie sie und entfällt (Schreibwerkstatt und
  Alle Texte). Führt ein Glied genau hierher (Website auf Website › Seiten), steht es ohne Link. Jedes trägt das
  Symbol seines Knotens. Wird es eng, rücken mittlere Glieder in ein Menü (`krumen-mehr`); reicht das nicht,
  zeigt das erste nur sein Symbol (`li[data-kurz]`, Name für Vorlesende und als Tooltip). Auf dem Handy sind die
  Brotkrumen nur für Vorlesende da, ohne Tab-Halt.
- **Titel in der Kopfzeile:** auf dem Handy und auf Seiten ohne Seitenkopf (`ohneKopf`, nur der Editor): Dort
  rollt der Titel mit dem Blatt davon. Dahinter wahlweise ein Zeichen (`nach` im Glied, der Stand eines Texts).
  Vorlesende hören ihn nur als `h1`.
- **Titel und Tab:** Der Weg (`P.nav.stand().segmente`) endet mit der Seite; sein letztes Glied ist der Titel.
  Ein Objekt meldet die Seite mit `P.setzeObjekt({titel, liste?, ziel?, icon?})` oder `krumen(weg)`
  (`[{text, ziel?, icon?, …}]`). Der Tab nennt den Titel (bei Objekten und Reitern dazu den Ort davor) und
  „Publisher“, getrennt mit „ · “. Solange ein Text lädt oder fehlt, kennt das Register keinen Titel; dann gilt
  der aus `B.seite`.
- **Gemerktes:** `P.merken`/`P.lesen` (localStorage), `P.jeWebsite(k)` hängt `@<kennung>` an,
  `P.vergessen(kennung)` löscht alles einer Website. `P.ungespeichert(schluessel, fn)` meldet
  Ungesichertes; `P.hatUngespeichertes()` prüft es vor einem Wechsel, `beforeunload` fragt.
  `P.offeneTexte` merkt bis zu fünf zuletzt geöffnete Texte. Die Textliste gleicht der Rahmen beim
  Zurückkehren ins Fenster und alle 30 Sekunden mit `texte_zuletzt` ab.
- **Bildschirmtastatur:** `data-tastatur="1"`, `--pb-vv-hoehe`, `--pb-vv-oben`, `--pb-tastatur`; die
  Schreibmarke bleibt zwischen den klebenden Leisten sichtbar.
- **Vollbild:** Seiten mit `fokusFaehig` (Text, Website) blenden die Seitenleiste aus
  (`P.zustand.fokus`); Esc verlässt es.

### Navigationsregister

`backend/app/navigation.js` ist das Register aller Orte. Die Namen (Bereich `nav`, vier Sprachen) sind
die Wörter des Glossars (AGENTS.md › Begriffe). Alte Begriffe stehen nur als Aliasse (`a_…`) für die
Suche darin.

| Knoten | Eltern | Weg | Bemerkung |
|---|---|---|---|
| `schreibwerkstatt` „Schreibwerkstatt“ | – | – | Standard `texte`; ein Eintrag ohne Pfeil, weil alles darunter versteckt ist |
| `texte` „Alle Texte“ | Schreibwerkstatt | `texte` | versteckt, passt auch für `text` |
| `einordnung` „Kategorien“ | Schreibwerkstatt | `taxonomie` | versteckt, `fenster`: öffnet ein Fenster, keine Seite |
| `papierkorb` „Papierkorb“ | – | `texte/papierkorb` | außerhalb der Leiste, im Fuß |
| `bibliothek` „Bibliothek“ | – | `bibliothek` | |
| `uebersicht` „Übersicht“ | – | `website` (ohne Teile) | die Startseite, erster Eintrag der Leiste |
| `website` „Website“ | – | – | Gruppe, Standard `website-seiten` |
| `website-vorschau` „Vorschau“ | Website | `website/vorschau` | versteckt |
| `website-seiten`, `-aussehen`, `-angaben`, `-webspace` | Website | `website/<teil>` | Webspace zählt die Funde eines roten Abgleichs |
| `briefkasten` „Briefkasten“ | – | `briefkasten` | sichtbar mit Kontaktformular oder Briefen; zählt ungelesene |
| `einstellungen`, `hilfe`, `nutzungsbedingungen`, `datenschutzhinweise` | – | je gleich | außerhalb der Leiste |
| `einst-du`, `-sicherung`, `-updates`, `-ueber` | Einstellungen | `einstellungen/<teil>` | versteckt, Ziele der Suche |

`P.nav` beantwortet Fragen an das Register: `knoten`, `sichtbar`, `text`, `icon`, `zahl`, `kinder`,
`ziel`, `href`, `leiste`, `stand`, `reiter`, `titel`, `suchziele`, `alle`, `pfadText`, `aliasse`. Aktiv
ist der Knoten, dessen Weg am genauesten passt.

### `B.seite`

`B.seite(o)` aus `gemeinsam/bausteine.js` baut jede Seite.

| Option | Bedeutung |
|---|---|
| `titel`, `icon`, `anzahl`, `titelFest`, `titelTip` | Titel (h1); ohne Angabe aus dem Register; Anzahl als „ (n)“ |
| `titelOben` | Handy: Der Titel steht nur in der Kopfzeile des Rahmens, samt Anzahl; die h1 bleibt für Screenreader (`data-titel-oben`), ein Kopf ohne weiteren Inhalt nimmt keinen Platz ein |
| `reiter` | `[{id, text, ziel \| href \| onClick, an, k, zahl} \| Knoten]`; ohne Angabe die des Registers, `false` für keine. Auch für Filter-Chips (Alle Texte) |
| `kontext`, `umschalter`, `filter` | neben dem Titel; rechts im Kopf |
| `aktionen` | ruhige Knöpfe `{icon, text, onClick \| ziel \| href, k, titel, aus, gedrueckt, umrandet, gefahr, extern}` |
| `primaer`, `primaerVorn` | höchstens eine Hauptaktion; wahlweise vor den Aktionen |
| `stand` | Speicherstand `{text, icon, fehler, titel, k}` |
| `werkzeuge`, `ansicht`, `werkzeugeUnten` | Gruppen der Werkzeugleiste, links und rechts; wahlweise in einer zweiten Zeile |
| `vollbild` | `{an, onClick, k}`, ganz rechts in der Werkzeugleiste |
| `rechts` | Kontextspalte `{titel, inhalt (Funktion), offen, umschalter: {text, icon, zahl} \| false, breit, k}` oder rechte Seitenleiste `{leiste: true, name, kopf(form), inhalt, fuss(form), offen, k}` |
| `ohneKopf` | kein Seitenkopf, nur ein unsichtbarer Titel (h1) für Screenreader (der Editor) |
| `status`, `statusImMenue` | Statusleiste `{links, rechts}`; wahlweise im Menü „⋯“ |
| `inhalt`, `randlos`, `uebergang` | Inhalt; ohne Innenabstand; ohne eigene Hülle |
| `scroll` | Schlüssel für Bildlauf, Kennungen und Gemerktes |
| `kompakt`, `kopfEinzeilig`, `kopfMinBreite` | Funktionsleiste (Vorgabe) oder einzeiliger Kopf (der Editor) |
| `kopfRechts`, `werkzeugName`, `attr`, `inhaltAttr` | Ausrichtung, Name der Werkzeuggruppe, Attribute |

- **Seitenkopf** (`header.pb-seitenkopf`, `data-k="kopf"`): Titel, Reiter (`reiter-<id>`), Kontext,
  Umschalter, Filter, Aktionen, das Menü „⋯“ (`<scroll>-mehr`), Hauptaktion (`<scroll>-primaer`) und
  Stand. Als Funktionsleiste stehen die Werkzeuge im Kopf (`.pb-werkzeuge`, Gruppen getrennt durch
  `.pb-wz-linie`, dazu `<scroll>-kontext-knopf` und `<scroll>-vollbild`). Reicht die Breite nicht,
  wandern Nebenaktionen ins Menü „⋯“ (`data-stufe`). Ist die Seite schmaler als 800 px, zeigt
  `<scroll>-kontext-knopf` nur sein Symbol (Name und Tooltip bleiben), und die `.pb-wz-linie` in der
  rechten Gruppe entfällt, damit der Kopf von Alle Texte bei 1024 px Fensterbreite in einer Zeile steht,
  auch mit breiter Schrift des Systems (DejaVu Sans).
- **Kontextspalte** (`aside.pb-kontextspalte`): auf dem Desktop neben dem Inhalt, gemerkt in
  `publisher.kontext.<scroll>`, ab 1280 px anfangs offen; auf dem Tablet ein Feld über dem Inhalt, auf
  dem Handy ein Blatt von unten, beide mit `<scroll>-kontext-zu` und Esc.
- **Rechte Seitenleiste** (`aside.pb-rleiste#<scroll>-kontext`, ab 1.0.0, der Editor, mit
  `rechts.leiste`): das Spiegelbild der linken nach dem [Seitenleisten-Standard](#seitenleisten). Der
  Klappknopf `<scroll>-kontext-knopf` steht oben außen (ganz rechts); davor die Werkzeuge aus
  `kopf("offen")`, darunter `inhalt()`, im Fuß `fuss(form)`. Eingeklappt (`data-zu`) bleibt eine Schiene
  von 56 px mit `kopf("schiene")` als Symbolen. Gemerkt in `publisher.kontext.<scroll>`, ab 1280 px anfangs offen. Unter 1024 px liegt sie
  offen als Feld über dem Inhalt (`data-ueber`, Fokusfang, Schleier und Esc schließen, der Rest ist
  `inert`); auf dem Handy steht sie zu nicht da, ihre Werkzeuge (`kopf("handy")`) und der Klappknopf
  stehen dann rechts in der Statusleiste. `B.rechteLeiste()` gibt dem Rahmen die Knoten, er setzt sie
  rechts neben `main` (`data-rleiste` an `.pb-app`). `B.kontextSchliessen(<scroll>)` schließt sie.
- **Statusleiste** (`footer.pb-statusleiste`): links Kontext, rechts weitere Angaben; leer entfällt sie.
  48 px hoch wie die Füße der Seitenleisten: Ihre Linien liegen auf einer Höhe.

#### Seitenleisten

Ab 1.0.0 folgen beide Seitenleisten einem Standard (`publisher.css` › Seitenleisten-Standard, Maße
`--pub-leiste-*` in `broadsheet.css`); die rechte ist das Spiegelbild der linken (`data-seite`).

| Regel | Inhalt |
|---|---|
| S1 Fläche | getönt, 1 px Linie nur zum Hauptbereich; in der Leiste keine Karten und keine Schatten |
| S2 Breite | links 264 px, rechts 320 px offen (ab Gestaltung 2), 56 px eingeklappt |
| S3 Kopf | 48 px wie die Kopfzeile, die Linie darunter über die ganze Breite (eine Linie quer durchs Fenster) |
| S4 Klappknopf | außen (links ganz links, rechts ganz rechts), 36 px, offen wie eingeklappt an derselben Stelle; daneben die Hauptsache des Kopfs: links die Suche, rechts der Name der Leiste („Angaben“) |
| S5 Eintrag | 34 px hoch (mit dem Finger 44), Innenrand 8 px, Symbol 18 px in der zweiten Textfarbe, 12 px bis zum Text, 14 px Schrift; Bereich und Abschnitt mittelfett mit Pfeil rechts (`B.chevron`), Unterpunkt normal; Überfahren grau, Auswahl als helle Petrol-Fläche mit Petrol-Schrift, ohne Balken |
| S6 Ebenen | was zu einem Eintrag gehört (Seiten eines Bereichs, Felder eines Abschnitts), hängt an der Führungslinie unter der Mitte seines Symbols |
| S7 Abstände | 2 px zwischen Einträgen, 8 px zwischen Bereichen und Abschnitten, keine Linien in der Liste |
| S8 Fuß | mindestens 48 px wie die Statusleiste, die Linie darüber über die ganze Breite; links „Einstellungen“, rechts daneben Papierkorb und Hilfe als Symbole mit Namensschild (eingeklappt untereinander) |
| S9 Über dem Inhalt | auf Tablet und Handy dieselbe Leiste als Schublade mit Menüschatten und Schleier |

#### Bildlauf

Breit rollt der Inhalt (`data-scroll="<scroll>-inhalt"`). Auf dem Handy und in Fenstern bis 600 px Höhe
(auch Zoom 200 %) rollt die ganze Seite (`<scroll>-seite`), und der Inhalt der Statusleiste steht im
Menü „⋯“. Der Kopf klebt dann so, dass die Zeile der Werkzeuge sichtbar bleibt; `bausteine.js` misst
ihren Abstand als `--pb-kopf-werkzeuge`. Es klebt höchstens ein Drittel der Fensterhöhe, sonst rollt der
Kopf mit (`data-kleben="aus"`). `B.scroller(scroll)` nennt das Element, das gerade rollt.

### Bausteine

`gemeinsam/bausteine.js` stellt `window.B` bereit. Seiten bauen daraus, statt eigene Muster zu erfinden.

- **Knöpfe und Wahl:** `B.knopf`, `B.iknopf`, `B.aktionKnopf` (Ziele werden echte Links), `B.werkzeug`,
  `B.zaehler`, `B.chevron`; `B.umschalter([{icon, text, titel, an, onClick \| ziel, k, zahl}], name)`,
  `B.segment`, `B.schalter(an, onChange, name, aus, k)`, `B.check`. Jedes `<select>` richtet
  `auswahl.js` ein: Wert und `change` bleiben nativ, die Liste ist ein Popover (`.pb-auswahlliste`, Rolle
  `listbox`) mit Esc, Tab, Pfeilen, Pos1/Ende und Tippsuche.
- **Tabelle:** `B.tabelle({name, k, spalten: [{id, titel, breite, rechts, prio, sortierung}], zeilen:
  [{id, k, zellen, aktion, aktuell, attr}], leer})`, `B.zelle`. Spalten mit `prio` 3 fallen unter
  960 px weg, mit `prio` 2 unter 700 px; unter 560 px stehen die Zellen untereinander (Container
  `pb-tabelle`).
- **Zeilen, Hinweise, Leerzustand:** `B.einstellung({titel, text, steuerung, id, k, gefahr})`,
  `B.hinweis({icon, titel, text, link, mehr, art: warnung \| fehler, k, …})`, `B.begriffslabel` für
  eine Kategorie, `B.leer({icon, titel, text, primaer, sekundaer, k})` mit höchstens einer Haupt- und
  einer Nebenaktion.
- **Menüs und Fenster:** `B.menue({id, knopf, inhalt \| eintraege, …})`, `B.zeilenMenue` (das „⋯“ einer
  Zeile), `B.schwebe`, `B.istOffen`, `B.umschalten`, `B.schliessen`; Menüs liegen im Top Layer
  (`B.verankern`, `B.platzieren`). `B.fenster({k, titel, icon, breite, beschreibung, inhalt, fuss,
  onSchliessen})` und `B.dialog({…, aktionen})` fangen den Fokus, schließen mit Esc und tragen
  `<k>-titel` und `<k>-zu`.
- **Rückfrage:** `B.rueckfrage({k, titel, text, knopf, onJa, onSchliessen, icon?, gefahr?, laeuft?, aus?,
  inhalt?, breite?, kJa?})` ist die eine Rückfrage vor allem, was „Rückgängig“ nicht zurückholt: die
  Frage als Titel, ein Satz, was geschieht, im Fuß genau der Knopf, der es tut (`kJa` oder `<k>-ja`;
  mit `gefahr` rot, sonst als Warnung). Abbrechen ist Schließen, Esc oder ein Klick daneben; der Fokus
  beginnt auf Schließen. Was in den Papierkorb geht, fragt nicht: Dort genügt die Meldung mit
  „Rückgängig“.
- **Laden:** `B.daten(schluessel, befehl, args, neu, uebernehmen)` lädt in den Zustand; nur die neueste
  Antwort zählt, je Vorsilbe bleiben 24 Einträge. `B.jeNach(e, bereich, bau, {skelett, k})` zeigt Laden,
  Fehler oder Inhalt. Dazu `B.juengste`, `B.neuLaden`, `B.laden`, `B.skelett` (sichtbar nach 300 ms),
  `B.fehler(f, erneut, k)`, `B.nichtAngebunden`, `B.fehlerText`. Ein Ladefehler nennt den Grund und
  bietet „Erneut versuchen“ (`<k>-erneut`); `B.jeNach` lädt damit denselben Schlüssel neu.
- **Rückmeldung:** `B.toast(text, rueckgaengig \| {text, onClick, k}, fehler)` steht 3,2 s, mit Aktion
  oder als Fehler 6 s; `B.fehlerToast(f)` meldet einen gescheiterten Befehl immer als Fehler. `B.kopieren(text, meldung, geheim)` leert mit `geheim` die Zwischenablage nach
  einer Minute, wenn der Text noch darin steht. Dazu `B.alsDatei`, `B.fokus(k)`, `B.ankerNavigation`,
  `B.kontextOeffnen`, `B.kontextSchliessen`, `B.rechteLeiste`, `B.sprachName`, `B.logo`, `B.toastKnoten`.

### Ansichten, Suche und Filter

- **Ansichten** (`app/ansichten.js`): `P.ansicht.lesen(seite)` und `setzen(…)` merken die Sortierung
  (und, wo es sie gibt, Liste oder Kacheln) je Website (`publisher.ansichten@<kennung>`).
- **Suchpalette** (`app/suche.js`, `palette`): Sie bleibt außerhalb des Neuaufbaus verbunden; Eingabe,
  Auswahl und Bildlauf überstehen so Antworten im Hintergrund. Gruppen: Bereiche (Register,
  `P.paletteAktionen`, Kapitel der Hilfe), Texte und Dateien, gefunden im Namen und in der
  Beschreibung. Eine Volltextsuche gibt es nicht. Ohne Eingabe zeigt sie die zuletzt besuchten Bereiche
  (`publisher.suche.<art>@<kennung>`), zuletzt bearbeitete Texte und zuletzt hinzugefügte Dateien.
- **Medientyp** (`app/medienfilter.js`, `P.medienFilter`): alle, bild, pdf, audio, video, dokument,
  sonstige; gemerkt für die Sitzung (`publisher.medientyp.<bereich>` in sessionStorage).

### Gestaltung und Stildateien

- Farben, Schrift, Abstände und Flächen folgen `docs/design/Publisher_UI_Designsystem.css`. Seine Werte
  stehen als `--pub-*` in `gemeinsam/stil/broadsheet.css`; `--color-*`, `--font-*`, `--radius-*` und
  `--shadow-*` zeigen auf sie.
- Maße des Rahmens (ebenda): die linke Seitenleiste `--pub-leiste-breite` 264 px, die rechte
  `--pub-rleiste-breite` 320 px, eingeklappt `--pub-leiste-schiene` 56 px, `--pub-leiste-zeile` 34 px,
  `--pub-leiste-kopf` und `--pub-leiste-fuss` je 48 px (`--pub-nav-width`, `--pub-nav-rail-width` und
  `--pub-kontextspalte-breit` zeigen darauf); `--pub-kopfzeile`, `--pub-werkzeugleiste` und
  `--pub-statusleiste` je 48 px, `--pub-seitenkopf` 56 px, `--pub-kontextspalte` 320 px,
  `--pub-main-padding` 24 px. Der Kopf rechts endet mit demselben Rand wie der Seitenkopf (`--pb-rand`),
  damit „Veröffentlichen“ und die Hauptaktion der Seite bündig stehen.

#### Gestaltung 2 (ab 1.0.0)

Bis 0.30 war die Gestaltung über viele Fassungen gewachsen: Seitentitel kleiner als die Abschnitte,
Karten in Karten, vier Arten von Knöpfen, Spalten mal mittig, mal links, Balken neben der Auswahl.
Ab 1.0.0 gilt ein Leitbild, die „ruhige Werkbank“ nach dem Vorbild heutiger Arbeitsprogramme
(Notion, Linear, Ghost, Word mit Fluent 2). Funktionen und Bedienwege sind unverändert.

| Regel | Inhalt |
|---|---|
| G1 Rahmen | Seitenleiste getönt, Kopfzeile und Seite weiß; Linien nur als Haarlinie (`--pub-border`) |
| G2 Hierarchie | Schrift und Weißraum statt Linien und Kästen: Seitentitel 18 px halbfett (`--pub-text-kopf`, leicht enger gesetzt), Abschnitt 16 px, Oberfläche 14 px, Metadaten 13 px in `--pub-text-muted`, Beschreibungen in `--pub-text-2` |
| G3 Akzent | ein Petrol, sparsam: Hauptaktion, Auswahl, Links, Zähler; Symbole in der zweiten Textfarbe, gewählt in Petrol |
| G4 Bedienelemente | mit der Maus 36 px (Menüeinträge 34 px), mit dem Finger 44 px (`--pub-control-min-height`); Radius 8 px; Hauptaktion gefüllt, Nebenaktion weiß mit kräftigerem Rand und Hauch Schatten, leise Aktion ohne Rand; Auswahl aus wenigen Stufen als Segment (graue Schiene, gewählt weiß) |
| G5 Breiten | Formulare und Lesetexte in einer mittigen Spalte von 880 px (Einstellungen, Website › Angaben, Webspace, Briefkasten); Listen und Tabellen über die ganze Breite |
| G6 Karten | weiß, Haarlinie, Radius 12 px, `--pub-shadow-card`, Innenabstand 24 px in Formularen; keine Karte in einer Karte, kein farbiger Balken am Rand (Hinweise als helle Fläche mit Rand) |
| G7 Schweben | Menüs (`--pub-shadow-menu`), Fenster und Suche (`--pub-shadow-dialog`, Radius 14 px, Fuß auf `--pub-subtle`), Schleier `--pub-scrim` |
| G8 Auswahl | helle Petrol-Fläche mit Petrol-Schrift, ohne Balken (Seitenleiste, Kapitel der Hilfe, Reiter als Pille) |
| G9 Editor | wie ein Textprogramm: weißes Blatt mit weichem Schatten auf grauer Arbeitsfläche (`--pub-blattgrund`); „Gespeichert“ leise mit grünem Haken, ungesichert farbig |
| G10 Kopf | einzeilig, wo nichts in eine zweite Zeile gehört (Website › Aussehen, Webspace); auf dem Handy entfällt ein Seitenkopf, der nur den Titel trüge, sichtbar (die obere Leiste nennt die Seite; für Vorlesende bleibt die Überschrift) |
| G11 Kategorien | ruhige graue Marken als Pille; gewählt im Editor Petrol |

- Weiter gilt: Systemschrift für die Oberfläche, die Serife nur für Marke, Blatt und Themes.
  `prefers-reduced-motion` schaltet Bewegung ab.

#### Symbole

Ab 1.0.0 zeichnet Publisher seine Symbole selbst, im Stil von SlowAutomatics Alias (gleicher
Rechteinhaber); bis dahin waren es die Schriften von Phosphor (Duoton und Fett).

- **Satz:** `gemeinsam/symbole.js` (`window.PublisherSymbole`). Die Zeichnungen aus Alias
  (`src/renderer/icons.js`, Stand `1f720e1`) tragen die Namen, die Publisher schon nutzte, etwa
  `gear-six` für Alias' `gear`; alles Weitere ist im selben Stil ergänzt.
- **Regeln:** 24er-Raster, Inhalt zwischen 3,5 und 20,5, eine Linie mit runden Enden und Ecken,
  Radien 2 bis 3, keine Flächen außer Punkten (Klasse `fill`), keine eigene Farbe.
- **Zeichnen:** `P.icon(name)` baut `<i class="pb-symbol sym-NAME"><svg viewBox="0 0 24 24">` mit
  `P.h`, ohne HTML aus Text. Die Größe kommt aus `font-size` des `<i>`, der Strich ist 1,75
  (`--pb-symbol-strich`), `attr.kraeftig` macht ihn für Haken und Pfeile zum Aufklappen kräftiger.
  `attr.class` ergänzt die Klassen.
- **Prüfen:** `werkzeuge/oberflaeche-pruefen.mjs` sucht jeden Namen, den der Code nennt
  (`icon("…")`, `icon:`, `ic:`, `symbol:`), im Satz und hält die Zeichnungen im Raster. Namen aus
  Daten fallen zur Laufzeit auf: Ein unbekannter zeichnet nichts und meldet „Symbol fehlt“, jeder
  Teil des Ablaufs mit Attrappe schlägt dann fehl.
- `thema.css` legt die Flächen des Rahmens fest, `publisher.css` Rahmen, Seite und Bausteine (`pb-*`).
  Die Stile einer Seite stehen in ihrer Datei unter `backend/app/stil/` oder mit `P.stil` in der Seite.

## Werkstatt

`backend/app/seiten/werkstatt.js` (`P.werkstatt`): Einrichtung, Websites, Wechsel und
Wiederherstellungsschlüssel. Es gibt keine Konten und keine Anmeldung.

- **Vor der App** (`wk`): oben die Marke und das Menü der Sprache (`wk-sprache`), darunter die
  Einrichtung oder, ist keine Website offen, die Liste der Websites (`wk-liste`).
- **Schritt 1 „Grundeinrichtung“** (`wk-einrichtung`): Name (freiwillig), Anrede (nicht auf Englisch),
  Speicherort der Daten (wählbar nur bei der ersten Einrichtung) und die Zustimmung
  (`wk-ein-zustimmung`). Die Wörter „Nutzungsbedingungen“ und „Datenschutzhinweise“ öffnen den Text im
  Fenster `wk-rechtstext-fenster`. „Weiter zu Schritt 2“ (`werkstatt_einrichten`) legt still die erste
  Website nach dem Namen an. Daneben „Aus einer Sicherung wiederherstellen …“. Der Fuß mit beiden
  Knöpfen bleibt am unteren Rand stehen (nicht auf dem Handy und nicht in niedrigen Fenstern). Fehlt nur die
  Zustimmung (neuer Stand der Rechtstexte), zeigt die Karte `wk-zustimmung-erneut` und „Zustimmen und
  weiter“ (`werkstatt_grundeinrichtung`).
- **Schritt 2 „Sicherheit“** (`wk-schluessel`): Der Wiederherstellungsschlüssel steht genau einmal da,
  mit „Kopieren“, „Drucken“ (Druckblatt außerhalb von `#app`) und der Frage, ob er aufbewahrt ist;
  darunter der Ordner für Sicherungen. „Los geht’s“ (`wk-ein-fertig`) wirkt erst nach dem Haken. Der
  Schlüssel steht sonst nirgends, auch nicht in localStorage. Unter Windows im Programmfenster
  (`ablageOhneVerlauf`) kopiert die Hülle ihn ohne Verlauf (`werkstatt_schluessel_kopieren`), sonst
  `B.kopieren(text, null, true)`; die Zwischenablage leert sich nach einer Minute.
- **Wechsler** (`wk-wechsler`, ab zwei Websites, unter dem Logo): alle Websites, „Neue Website …“ und
  „Websites verwalten“ (Einstellungen › Du und Publisher).
- **Fenster** (`P.werkstatt.ueber`): Neue Website, Entfernen, neuer Schlüssel, „Eine andere Website ist
  offen“, die Frage nach dem Hintergrund (`wk-hg-frage`) und das Wiederherstellen aus einer Datei oder
  vom Webspace (`wk-woher-fenster`, `wk-wieder-fenster`, `wk-vom-fenster`). Ist die Website-Funktion aus,
  lehnt der Kern `werkstatt_webspace_*` ab (409 `website_aus`); das Fenster `wk-vom-aus` sagt es in einem
  Satz, sein Knopf (`wk-vom-einschalten`) schaltet sie ein und geht weiter. In der Ersteinrichtung ist sie
  noch an, dort fragt nichts.
- **Nach jedem Wechsel** (Öffnen, Anlegen, Wiederherstellen) lädt die Oberfläche neu unter `/admin/`,
  aber nicht, solange `P.hatUngespeichertes()` etwas meldet.
- **Hintergrund:** Mit einem Symbol im Infobereich fragt `P.werkstatt.hintergrundFragen` einmal, ob
  Publisher weiterlaufen soll: beim ersten geplanten Beitrag oder Kontaktformular.

### Anrede

Die Oberfläche duzt in `P.texte(…)`. Wer in der Einrichtung oder unter Einstellungen › Du und Publisher
„Sie“ wählt, wird auf Deutsch gesiezt, auf Französisch mit „vous“ und auf Spanisch mit „usted“
angesprochen. Englisch kennt den Unterschied nicht; dort fehlt die Wahl.

- **Texte:** `app/anrede_sie.js` legt mit `P.texteFoermlich({de, fr, es})` je vollem Schlüssel nur die
  Texte an, die in der Höflichkeitsform anders lauten; `P.hilfeCmsFoermlich` ist die Hilfe in derselben
  Gestalt. `t()` nimmt mit `P.zustand.anrede` „sie“ zuerst die Höflichkeitsform, dann die vertraute,
  dann beides auf Deutsch.
- **Wo die Wahl liegt:** vor der Einrichtung im Browser (`publisher.anrede`), danach in der Werkstatt
  (`werkstatt_stand.anrede`, `werkstatt_profil_setzen`). Sie gilt sofort, ohne Neuladen.
- **Prüfung:** `P.anredeLuecken()` listet Schlüssel der Höflichkeitsform ohne Text der Oberfläche
  (`alt:<sprache>:<schluessel>`) und Texte mit du, dich, dein (tu, te, ton; tú, te, tu) ohne
  Höflichkeitsform (`fehlt:<sprache>:<schluessel>`). Verbformen ohne Pronomen findet sie nicht. Der
  Ablauf `anrede_100` (`ablauf_bereiche/einstellungen.py`) verlangt die leere Liste. Wer einen Text mit
  Anrede ändert, führt die Höflichkeitsform im selben Commit mit (AGENTS.md › Anrede mitführen).
- **Noch in der Du-Form:** die Rechtstexte und die Meldungen des Kerns.

## Schreibwerkstatt

### Alle Texte

`seiten/texte.js`, Weg `/admin/schreibwerkstatt/texte`.

- **Kopf:** „Alle Texte (n)“, daneben eine Zeile Chips (ab 1.0.0 statt der Reiter, der Kacheln und des
  Filterfelds): die Art „Alle“, „Texte“, „Seiten“, „Beiträge“ (`tx-art-<alle|texte|seiten|beitraege>`,
  `aria-pressed`) und „Kategorie ▾“ (`tx-kategorie`), ein Menü mit Kästchen je Kategorie
  (`tx-kategorie-<id>`, mit Zahl), „Alle Kategorien“ (`tx-kategorie-alle`) und unten „Kategorien
  verwalten …“ (`tx-kategorie-verwalten`, [Kategorien](#kategorien)); gewählt heißt der Chip
  „Kategorie: Name“ oder „Kategorie · n“. Rechts „Neuer Text“ (`tx-neu`); „Sortieren“ (`tx-sortieren`)
  nur, wo die Spaltenköpfe fehlen (Handy). Ohne Website-Funktion gibt es keine Chips der Art.
  Auf dem Handy hat der Kopf zwei Zeilen: oben die Arten und rechts „Sortieren“, darunter „Kategorie“
  und „Neuer Text“ (`stil/seiten-listen.css`); der gewählte Chip nennt dort nur den Namen der Kategorie.
  Kein Chip rollt aus dem Bild; was nicht passt, bricht um.
  `P.neuerText()` legt sofort einen Text „Ohne Titel“ an und öffnet ihn mit gewähltem Titel.
- **Liste** (`tx-tabelle`): Titel (davor das Symbol der Art: Text, Seite, Beitrag), Kategorie, Status,
  Wörter, Zuletzt bearbeitet; jeder Spaltenkopf sortiert (`tx-sort-<spalte>`, `aria-sort`). Status ist
  „Nicht veröffentlicht“, „Auf der Website“ oder „Geplant · <Zeit>“, bei einem verschlüsselten Beitrag
  dazu das Zeichen `tx-schutz`. Die Zeile (`tx-zeile-<id>`) öffnet den Text. Ihr Menü „⋯“
  (`tx-mehr-<id>`): Öffnen, Umbenennen im Eintrag, Angaben (Editor mit offenem Seitenfeld), Verlauf
  (Fenster `ei-verlauf-fenster`), Duplizieren und „In den Papierkorb“. Der Papierkorb fragt nicht: Die
  Meldung bietet „Rückgängig“, der Fokus geht zur nächsten Zeile.
- **Kategorien einer Zeile:** Ein Klick öffnet eine Auswahl am Feld (`tx-ein-kategorien-<id>`, Suche
  `tx-ein-suche`, „Fertig“ `tx-ein-fertig`). Jede Änderung geht sofort mit `text_speichern {id,
  revision, kategorien}`.
- **Leer:** `tx-leer` mit „Neuer Text“; ohne eigene Texte grüßt die Seite mit dem Namen. Ein Filter
  ohne Treffer zeigt `tx-leer-filter` mit „Filter zurücksetzen“ (`tx-leer-filter-weg`).
- **Website anbieten** (ab 1.0.0): Eine neue Einrichtung beginnt als leere Schreibwerkstatt mit
  ausgeschalteter Website. Solange sie aus ist, steht unter der Liste (auch unter der Begrüßung) eine
  ruhige Karte `tx-website-angebot` („Website“, ein Satz, was sie bringt) mit dem Schalter
  `tx-website-schalter` („Website einschalten“). Er ruft `P.werkstatt.websiteSetzen(true, "tx-neu")`
  wie der Schalter unter Einstellungen. Hat die Website noch keine Seiten (Antwort `standardseitenOffen`), fragt
  das Fenster `wk-seiten-frage` („Erste Seiten anlegen?“, `P.werkstatt.ersteSeiten`): je Seite ein Haken
  (`wk-seite-<kennung>`; Startseite, Blog, Über mich, Kontakt und im Fuß Impressum, Datenschutzerklärung,
  Nutzungsbedingungen), „Seiten anlegen“ (`wk-seiten-anlegen`, Fokus) oder „Ohne Seiten beginnen“
  (`wk-seiten-ohne`). Schließen verschiebt die Frage; sie kommt unter Übersicht und Website einmal je
  Sitzung wieder, solange sie niemand beantwortet hat. Danach geht der Fokus zu „Neuer Text“. Die Seiten der Website zeigt die
  Liste nur mit eingeschalteter Website (der Kern filtert `texte_liste` und `texte_zuletzt`; so auch
  Suche und Seitenleiste).
- **Adresse:** Die Auswahl der Chips steht in der Adresse und überlebt so Neuladen und Lesezeichen:
  `?art=texte|seiten|beitraege` (ohne Angabe alle) und `?kategorie=<id>[,<id>…]`; eine unbekannte
  Kategorie fällt weg. `?sortierung=titel|kategorie|status|woerter|bearbeitet` sortiert für diesen
  Aufruf. Die Sortierung merkt `P.ansicht` (`texte`).

### Ein Text, eine Seite

`seiten/text.js`, Weg `/admin/schreibwerkstatt/texte/<id>`. Alles zu einem Text steht auf dieser Seite.

- **Kein Seitenkopf** (ab 1.0.0, `ohneKopf`): Der Titel steht in der Kopfzeile hinter „Alle Texte“, dem Weg
  zurück, damit er auch gerollt zu sehen ist; dahinter das Zeichen
  für den Stand auf der Website (`text-website-stand`, `P.textstatus.marke`): grau, solange die Website
  den Text nicht zeigt, grün, sobald er veröffentlicht ist, ein Punkt, wenn etwas wartet, beim Planen
  ein Kalender. Beim Darüberfahren oder mit dem Fokus erklärt ein Hinweis den Stand; ein Klick öffnet
  „Veröffentlichung“ in der rechten Seitenleiste.
- **Ruhiger Start** (ab 1.0.0): Beim ersten Öffnen sind im Editor beide Seitenleisten zu. Rechts merkt
  sich das Gerät jede Wahl (`publisher.kontext.text`). Links bleibt die Navigation im Editor zu, bis man
  sie dort einmal aufklappt (`publisher.editor.navi`); danach gilt wieder der gemeinsame Stand
  (`publisher.leisteZu`), und beim Verlassen des Editors steht sie wie zuvor. Unter dem Titel sagt mit
  der Website-Funktion eine leise Zeile, wo der Text erscheint (`text-ort`, öffnet „Veröffentlichung“);
  ohne sie kommt im Editor kein Wort über die Website vor.
- **Rechte Seitenleiste „Angaben“** (`text-angaben-spalte`, `rechts.leiste`): je Teil eine Karte mit
  Symbol, Titel und dem, was gilt, in einer Zeile (etwa „Kategorien“, darunter „Essay, Stadt“). Alle
  sind anfangs eingeklappt (`<teil>-klappe`, gemerkt in `publisher.editor.angaben.<teil>`), und es
  steht nur da, was für den Text gilt: „Veröffentlichung“ (siehe unten) und Titelbild
  (`text_vorschaubild_setzen`, gilt sofort) nur mit der Website-Funktion, Kategorien als Chips (Link
  `text-tax-verwalten`) nicht bei Seiten der Website, Passwort nur bei Beiträgen oder wenn eines
  gesetzt ist; dazu Kurzbeschreibung, weitere Angaben als Bezeichnung und Wert und die Gliederung mit
  dem Schalter für die Website und der Sprungliste (docs/EDITOR.md › Gliederung). Kurze Erklärungen
  dort enden ohne Punkt.
- **Werkzeugleiste** (ab 1.0.0, `text-band`, `role="toolbar"`; die einzige Leiste des Editors, auf dem
  Handy unten): ein Tabstopp, Pfeiltasten, Pos1 und Ende bewegen sich darin, Alt+F10 führt aus dem Text
  hinein, Esc zurück. Von links: Rückgängig, Wiederholen (`text-band-rueck`, `-vor`); Formatvorlage als
  Auswahl (`text-band-vorlage`: Standard, Überschrift 1 bis 4, Zitat; zeigt die Vorlage des Absatzes mit
  der Schreibmarke); Fett, Kursiv, Link; Aufzählung, Nummerierung, Ausrichtung als eine Auswahl
  (`text-band-absatz`); Bild, Tabelle, „Einfügen“ (`text-baustein`, die Galerie), „Gestalten“
  (`text-gestalten`, siehe unten). Rechts „Vorschau“
  (`text-vorschau`, nur für Seiten und Beiträge), „Exportieren“ (`text-band-export`: Als Word speichern
  `text-band-docx`, Als PDF speichern `text-band-pdf`, Drucken `text-band-drucken`) und „Mehr“
  (`text-band-mehr`): Unterstrichen, Durchgestrichen, Fußnote, Seitenumbruch, Trennlinie, Infokasten, zwei
  Spalten, Seite einrichten (`text-band-seite`), Dokument öffnen (`text-band-oeffnen`; danach die Frage nach der
  Bibliothek, `dok-frage`, `backend/app/dokumente.js`), Versionen
  (`text-band-versionen`, von dort „Gesamten Verlauf anzeigen“), Lesemodus, Vollbild. In den Menüs steht
  rechts das Tastenkürzel (`P.kuerzel`, auf dem Mac mit ⌘; auf dem Handy keines).
- **Die Leiste rollt nie** (`leisteAnpassen`, ein `ResizeObserver`): Wird es eng, fallen zuerst die Wörter
  neben den Symbolen weg, dann wandern Knöpfe in fester Folge nach „Mehr“ (`UEBERLAUF`: Tabelle, Bild,
  Ausrichtung, Listen, Link, Gestalten, Exportieren, Vorschau, Wiederholen, Rückgängig; zuletzt Kursiv, Fett und
  die Formatvorlage). Jede Funktion bleibt so bei jeder Breite erreichbar.
- **Statusleiste**: Seiten und Wörter, Weblayout und Drucklayout, Zoom und der Speicherstand
  (`text-speichern`: „Gespeichert“ leise mit Haken, mit offenen Änderungen „Speichern“). Kein Schalter steht an
  zwei Stellen.
- **Tasten**: Strg+B, I, U, Strg+Umschalt+K (Link), Strg+Alt+F (Fußnote), Strg+L, E, J (Ausrichtung),
  Strg+Alt+1 bis 4 (Überschrift; ergibt die Taste mit AltGr ein Zeichen wie „²“, bleibt es beim
  Zeichen), Strg+Umschalt+N (Standard), Strg+Umschalt+L (Aufzählung), Strg+P (Drucken), F12 (als Word
  speichern); Strg+K bleibt die Suche. Strg+Enter beginnt ab 1.7.0 wie in Word eine neue Seite, auf Seiten der
  Website und in Bausteinen den neuen Absatz danach (docs/EDITOR.md › Enter). Strg+Z und Strg+Y gelten auch, wenn der
  Fokus auf einem Knopf steht (ab 1.5.0).
- **Lesemodus** (ab 1.0.0, Mehr › Lesemodus, `text-lesemodus`): `P.zustand.lesen` zeigt statt des
  Editors nur den Text in einer Spalte von etwa 70 Zeichen je Zeile (die Blöcke wie im Blatt, ohne
  Griffe und Leisten, nichts bearbeitbar), ohne Werkzeugleiste, Seitenleisten, Kopf- und Statusleiste. Oben eine
  schmale Leiste: Wörter und Lesezeit (200 Wörter je Minute), Schrift kleiner und größer (sechs Stufen,
  `publisher.editor.leseStufe`), Seitenfarbe Weiß, Sepia oder Dunkel (`publisher.editor.leseFarbe`) und
  „Lesemodus beenden (Esc)“. Beim Öffnen steht der Fokus auf der Spalte (Bild-ab und Leertaste
  blättern), Esc oder der Knopf führen zurück, der Fokus steht dann wieder auf „Mehr“.
- **Unten:** links die Seiten („Seite n von m“, `[data-seitenstand]`, nur im Drucklayout; die Zahl geht beim Rollen
  mit, Knöpfe zum Blättern gibt es seit 1.7.0 nicht mehr) und die Zahl der Wörter (`text-woerter`, nicht auf dem Handy), rechts Weblayout und
  Drucklayout (`text-ansicht-fliessend`, `text-ansicht-einzeln`; nicht auf dem Handy und nicht bei
  Seiten der Website), der Zoom (`text-zoom-raus`, `text-zoom-wert`, `text-zoom-rein`,
  `text-einpassen`) und der Speicherstand.
- **Bausteine im Blatt** (ab 1.0.0, docs/EDITOR.md › Bausteine ohne Bedienelemente im Text): Im Text
  steht kein Bedienelement. Links im Rand hängt je Baustein ein Griff (`text-griff-<block>`, sichtbar
  mit Zeiger oder Fokus) mit dem Menü Absatz darunter, Nach oben, Nach unten, Duplizieren, Löschen
  (`text-griff-<block>-absatz`, `-hoch`, `-runter`, `-doppelt`, `-loeschen`; Löschen mit „Rückgängig“
  in der Meldung); auf dem Handy steht er in der Werkzeugleiste. Die Einstellungen des gewählten
  Bausteins stehen in einer Leiste (`[data-blockleiste]`, `data-fuer`) neben dem Blatt oder fest an der
  Werkzeugleiste (`data-lage`), nie über Text und unabhängig vom Zoom.
- **Drucklayout** (docs/EDITOR.md › Drucklayout): alle Seiten in Papiergröße untereinander, mit einer Lücke
  dazwischen (`[data-papier]`, je Seite ein `[data-seitenblatt]`); davor ein Fluss mit allen Bausteinen als
  Mehrspaltensatz, eine Spalte je Seite; die Engine bricht zeilengenau um. Gedruckt und als PDF gespeichert wird derselbe Satz über den Druckbogen
  (`[data-druckbogen]`, neben `#app`).
- **Speichern:** nebenher etwa 1,5 s nach der letzten Eingabe mit `text_speichern` (`data-zustand` an
  `.ta-speicher-aktionen`). Zu sehen ist, was die Person entschieden hat (`data-anzeige`, ab 1.4.0): „Speichern“,
  solange etwas offen ist, sonst „Gespeichert“. Vor dem Schließen, einem Update und dem Wechsel der Website
  fragt das Fenster „Änderungen speichern?“ (`app/schliessen.js`, `schluss`, `schluss-ja`, `-nein`,
  `-abbrechen`; docs/EDITOR.md › Speichern). Bei einem Konflikt steht der
  Hinweis `text-konflikt`; das Fenster bietet „Aktuelle Version laden“ und „Meine Version kopieren“.
- **„Text gestalten …“** (ab 1.5.0, `app/editor_gestalten.js`, `text-gestalten-fenster`; docs/EDITOR.md › Text
  gestalten): links die Vorschau (`gst-vorschau`), der Text, wie er wird, mit einem Strich am Rand vor jeder
  neuen Stelle; rechts die gefundenen Stellen mit je einem Häkchen (`gst-<id>`, darüber `gst-alle`). Ab 1.6.0 auch
  Karten, Schritte und Fragen aus vorhandenen Überschriften und die Einleitung. Ein Häkchen
  rollt die Vorschau zu seiner Stelle. „Übernehmen“ (`gst-uebernehmen`) setzt alles als einen Schritt ein, die
  Meldung danach bietet „Rückgängig“. Findet sich nichts, erklärt das Fenster, wonach es sucht (`gst-leer`).
  Auf dem Handy steht die Vorschau über den Stellen.
- **Galerie „Einfügen“** (`app/editor_abschnitte.js`, `P.abschnitte`; der einzige Ort zum Einfügen, zu
  öffnen aus der Werkzeugleiste, `text-baustein`, und mit „+“ am leeren Absatz): bis zu fünf Gruppen als
  Reiter (`text-palette-tab-<text|bilder|gestaltung|website|vorlagen>`, Pfeiltasten, die letzte gemerkt),
  darin Karten mit Skizze aus CSS, im Raster nur eine in der Tab-Reihenfolge. Text, Bilder und Gestaltung
  zeigen gewöhnliche Bausteine (`text-baustein-<art>`), Abschnitte der Website die 22 fertig gestalteten
  Abschnitte (`abs-muster-<id>`), je ein gewöhnlicher Baustein mit Beispieltexten in der Sprache der
  Oberfläche (Texte `absm`) und `daten.gestaltung`, Vorlagen die Seitenvorlagen Startseite, Über mich,
  Team, Angebot, Projekt und Kontakt (`text-vorlage-<art>`, `website_vorlagen_lesen`). Die beiden letzten
  gibt es nur mit der Website-Funktion. Was man wählt, tritt an die Stelle eines leeren Absatzes, sonst
  kommt es nach dem gewählten Baustein, ist danach gewählt und lässt sich rückgängig machen. Im Beitrag
  sagt ein Hinweis (`abs-nur-seiten`), dass die Gestaltung der Abschnitte dort nicht wirkt.
- **„/“ am Anfang einer leeren Zeile** öffnet dieselben Einträge als Liste an der Schreibmarke
  (`#ta-schnell`, `text-schnell-<id>`): tippen filtert, Pfeile wählen, Enter fügt ein, Esc schließt.
- **Gestaltung des Abschnitts** (nur Seiten der Website, Arten wie `GESTALTBAR` im Kern): Ein gewählter
  Abschnitt zeigt im Blatt Hintergrund und Ausrichtung an (`data-hg`, `data-ausrichtung`) und in der
  schwebenden Leiste des Bausteins (`[data-blockleiste]`) die Leiste des Abschnitts
  (`abs-leiste-<block>`: Art, „Gestaltung“ `abs-leiste-gestaltung`, die Gestaltung in Kurzform
  `abs-kurz-<block>`, Nach oben, Nach unten, Duplizieren). „Gestaltung“ öffnet ein Aufklappfeld
  (`abs-gestaltung`) mit Hintergrund als Farbfelder und Breite, Abstand, Ausrichtung als `.pe-radio`
  (`abs-g-<angabe>-<wert>`) und „Zurücksetzen“ (`abs-zuruecksetzen`). Im Blatt und in der rechten
  Seitenleiste steht davon nichts. Vorgaben (keiner, normal, normal, links) werden nicht gespeichert;
  ohne Angabe fällt `gestaltung` weg.
- **Bausteine der Website im Blatt** (`app/editor_bausteine.js`, `P.bau`; Stil
  `app/stil/editor-abschnitte.css`): Aufmacher, Aufruf, Karten, Kennzahlen, Fragen, Zeitleiste,
  Stimmen, Personen, Angebote, Bildfolge, Kontaktformular, Neueste Beiträge und Abschnitt stehen im Blatt
  aufgebaut wie auf der Website; man schreibt direkt darin. Felder haben die Schrift ihres Texts und
  keinen Kasten, ein leeres zeigt einen grauen Platzhalter. Der Knopf sieht aus wie ein Knopf. Was
  kein Text ist, steht an einem Werkzeug (`.bs-ui`, `data-bedien`, nur bei Zeigen oder Fokus sichtbar):
  „Link“ und „Bildbeschreibung“ mit Aufklappfeld (`<feld>-oeffnen` öffnet `<feld>`), Bild wechseln und
  entfernen, am Eintrag ein Menü (`bau-<block>-e<n>-menue`) mit Nach vorn, Nach hinten (untereinander:
  Nach oben, Nach unten), Entfernen und
  bei Angeboten „Hervorheben“. „Eintrag hinzufügen“ (`bau-<block>-neu`) steht am Ende der Sammlung.
  Einzelheiten in `EDITOR.md` („Bausteine wie auf der Website“).
- **Stimmen, Personen, Angebote** (Gruppe „Website“): Titel, Einleitung mit Formaten, höchstens 12, 24
  und 6 Einträge; Felder mit fester Kennung (`bau-<block>-e<n>-<feld>`). Bild aus der Bibliothek bei
  Stimmen und Personen, Link bei Personen, bei Angeboten Preis, Punkte (eine Zeile je Punkt, leere
  fallen weg) und Knopf mit Ziel.
- **Vorschau** (`text-vorschau`, für Seiten und Beiträge): ein Umschalter. Statt des Blatts steht die Seite,
  wie die Website sie zeichnet, mit Handy 390, Tablet 768 und Computer 1280 px
  (`text-webvorschau-<gerät>`, `publisher.editor.webGeraet`; auf dem Handy anfangs Handy) und Neu laden.
  Sie nutzt das Portal der Vorschau (`P.websitePortal`, `data-genau`: genau so breit wie das Gerät,
  verkleinert, wo der Platz fehlt) mit `<vorschau>/_entwurf/<pfad>/` und lädt nach jedem Speichern neu.
  Derselbe Knopf oder Esc führt zurück zum Schreiben. Die Seite Website › Vorschau bleibt eigenständig.
- **Blöcke mit eigener Bearbeitung** (`app/bloecke.js`, `P.bl`): Galerie (Raster, Streifen oder Folge,
  1 bis 3 Spalten; im Editor der Schreibwerkstatt stehen diese Umschalter in der schwebenden Leiste,
  „Bilder hinzufügen“ einer leeren Galerie in ihrem Platzhalter; Nach vorn, Nach hinten, Entfernen und
  Bildbeschreibung stehen als Werkzeuge am Bild), Einbettung (YouTube, Vimeo, Spotify, Bandcamp; geprüft mit `einbettung_pruefen`,
  auf der Website erst nach einem Klick geladen), die Bildwahl und die Prüfung von Links. Links und
  Fußnoten sind Zeichenbereiche, nie HTML (`app/editor_inline.js`).

### Stand auf der Website

`app/textstatus.js` (`P.textstatus`) zeigt den Stand als Zeichen hinter dem Titel in der Kopfzeile
(`marke`, ab 1.0.0) und den Verlauf (`ei-verlauf-fenster`, aus dem Fenster
„Versionen und Verlauf“ und aus dem Menü „⋯“ einer Zeile unter Alle Texte).

- **Veröffentlichung** (Karte der rechten Seitenleiste): „Nur in der Schreibwerkstatt“,
  „Seite der Website“ oder „Beitrag im Blog“ (`ei-ort-…`, `text_website_setzen {ort}`). Die Startseite bleibt eine Seite.
- **Seite:** Adresse (`ei-adresse-feld`; eine belegte steht am Feld) und „Zur Startseite machen“
  (`ei-zur-startseite`). Beides gilt im Entwurf sofort.
- **Beitrag, der noch nie online war:** „Erscheint am“ (`ei-erscheint-am`, Ortszeit; leer heißt sofort;
  „Zeitpunkt übernehmen“ `ei-erscheint-setzen`). Ein geplanter Text zeigt `ei-geplant`: Läuft Publisher
  zum Zeitpunkt nicht, erscheint er beim nächsten Start.
- **Was wartet** (`ei-wartet`): Ort, Zeitpunkt und neue Version gehen erst mit „Veröffentlichen“
  hinaus; `ei-zum-veroeffentlichen` öffnet das Fenster.

### Verschlüsselter Beitrag

`app/beitragsschutz.js` (`P.schutz`): In der rechten Seitenleiste setzt, ändert oder entfernt man das Passwort eines
Texts auf der Website (`schutz-fenster`, `text_website_schutz_setzen`). Es braucht 12 Zeichen;
`schutz-vorschlag` schlägt eines vor. Ein Schalter zeigt die Kurzbeschreibung trotzdem. Ein gesetztes
Passwort zeigt die Oberfläche nie. Ein neues gilt sofort, Schützen und Entfernen mit der nächsten
Veröffentlichung. `P.passwort` teilen sich Text und Zugriff der Website.

### Kategorien

`seiten/taxonomie.js` (`P.kategorienVerwalten(ruecksprung)`): ein Fenster (`tax-fenster`) über Alle Texte,
keine Seite, keine Schlagworte, keine Farben. Es öffnet sich über „Kategorie ▾ › Kategorien verwalten …“;
die Wege `/admin/schreibwerkstatt/kategorien` und `…/einordnung` führen zu Alle Texte und öffnen es dort.
Oben das Feld mit „Anlegen“ (`tax-neu-kategorie`, `tax-hinzu-kategorie`), darunter je Kategorie eine Zeile
(`tax-zeile-<id>`) mit Name, Zahl der Texte und Menü „⋯“ (`tax-mehr-<id>`): Umbenennen in der Zeile
(`tax-umbenennen`), Zusammenführen (`tax-zusammen-ja`) und Löschen, immer mit Rückfrage
(`tax-loeschen-ja`). Meldungen stehen im Fenster (`tax-meldung`), nicht als Toast dahinter. Der Fokus geht
nach dem Schließen an den Knopf zurück, der es geöffnet hat.

## Papierkorb der Texte

`seiten/texte_papierkorb.js` (`P.textePapierkorb`), Weg `/admin/schreibwerkstatt/papierkorb`, das Symbol im
Fuß der Seitenleiste. Ein Papierkorb für Texte und Dateien; nach 30 Tagen löscht der Kern endgültig.

- **Kopf:** „Papierkorb (n)“ mit „Papierkorb leeren“ (`pk-leeren`, Rückfrage `pk-leeren-frage-ja`). Texte
  leert `papierkorb_leeren {ids}` (nur die gezeigten), Dateien `bibliothek_endgueltig_loeschen` einzeln.
- **Tabelle** (`pk-tabelle`): Titel mit Symbol der Art, Gelöscht, Endgültig gelöscht (`pk-rest-<id>`,
  „in n Tagen“ oder „am …“), Website („Noch online“ oder „Vorgemerkt“).
- **Zeile:** „Wiederherstellen“ (`pk-wiederherstellen-<id>`) und im Menü „⋯“ „Endgültig löschen“
  (`pk-endgueltig-<id>`, Rückfrage `pk-loeschen-ja`). Nach dem Wiederherstellen bietet der Toast
  „Öffnen“ (`pk-toast-oeffnen`). Der Fokus geht zum nächsten „Wiederherstellen“, sonst zu `pk-zu-allen`.
- **Leer:** `pk-leer` mit `pk-zu-allen`; ein Ladefehler `pk-fehler-texte` mit „Erneut versuchen“.
- **Ein Text im Papierkorb:** `text_lesen` antwortet 404 mit `details.papierkorb`. Der Editor zeigt dann
  `pk-im-korb` mit „Wiederherstellen“ und dem Weg zum Papierkorb.

## Bibliothek

`seiten/bibliothek.js` und `app/bibliothek_ordner.js`, Weg `/admin/bibliothek`, ein Ordner unter
`/admin/bibliothek/ordner/<id>`. Eine Seite mit Ordnern und Dateien (Bilder, Dokumente, Filme und
alles andere), die neuesten oben. Hieß bis 1.0.0 „Bilder“; das alte Wort findet die Suche weiter.

- **Größe:** Im Programmfenster wählt „Hochladen“ die Dateien im Dialog des Systems, und der Kern
  liest sie selbst von der Platte, je bis 2 GB (`werkstatt_bibliothek_hinzufuegen`). Ziehen und
  Ablegen geht durch die Web-Engine, die eine Anfrage ganz im Speicher hält: je bis 100 MB. Der
  Download des Originals geht dort über „Speichern unter“ (`bib-speichern`,
  `werkstatt_bibliothek_speichern`), ohne Programmfenster (Prüfserver) als Link.

- **Kopf:** „Bibliothek (n)“, in einem Ordner sein Name mit der Zahl seiner Dateien samt Unterordnern,
  mit Medientyp nur der passenden (bis 1.0.0 stand die Zahl allein in einer Fußleiste). Solange „Weitere
  laden“ noch Dateien holen kann, fehlt die Zahl. Liste oder Raster (`bib-liste`, `bib-raster`, gemerkt in `publisher.bibRaster`), Medientyp in
  der Kontextspalte (`bib-filter-spalte`), „Neuer Ordner …“ (`bib-ordner-neu-knopf`, Fenster
  `bib-ordner-neu` mit `bib-ordnername` und „Anlegen“) und „Hochladen“ (`bib-hinzu`). Auf dem Handy bleibt
  „Neuer Ordner …“ als Symbol sichtbar.
- **Inhalt:** erst die Ordner, dann die Dateien (`bib-tabelle`: Name, Ordner, Hochgeladen, Größe; wird
  es eng, weicht zuerst der Ordner). Datei und Ordner haben in Liste und Raster dasselbe Menü „⋯“: bei
  Dateien (`bib-mehr-<id>`) Öffnen und „In den Papierkorb“ (ohne Rückfrage, mit „Rückgängig“), bei Ordnern
  (`ord-menue-<id>`) Öffnen, „Ordnereinstellungen …“ und „Ordner entfernen“.
  Dateien auf den Inhalt ziehen lädt sie hoch; ein Ordner lässt sich auf einen anderen oder auf die
  Brotkrumen ziehen (auf die Ordner darüber und auf „Bibliothek“). Leer: `bib-leer`, ein Medientyp ohne Treffer `bib-typ-leer`.
- **Datei** (Fenster `bib-datei`, Titel ist die Art: „Bild“, „PDF“ …): ein Bild links als Vorschau
  (`bib-vorschau`), rechts Name, Beschreibung (Alternativtext), Rechte und Ordner (`bib-name`,
  `bib-beschreibung`, `bib-rechte`, `bib-ordner-wahl`; `bibliothek_umbenennen`,
  `bibliothek_angaben_setzen`), darunter Größe, Maße, Hochgeladen und „Verwendet in“ mit Links zu den Texten
  (`bib-in-<id>`). Jede Änderung gilt sofort, der Fuß nennt den Stand (`bib-stand`); dort stehen auch „In den
  Papierkorb“, das Original (`bib-herunterladen` oder `bib-speichern`) und „Fertig“. „Verwendet in“ rechnet die
  Oberfläche aus den Texten, weil der Kern dazu keinen Befehl hat.
- **Bildausschnitt:** unter der Vorschau eingeklappt (`bib-fokus-auf`, nur mit Website-Funktion): Klick auf
  die Fläche (`bib-fokus-flaeche`), Regler, zwei Vorschauen des Zuschnitts, „Mitte“; gesichert 500 ms nach der
  letzten Änderung (`bibliothek_fokus_setzen`).
- **Vorschau:** `/api/medien/<id>/vorschau` liefert das Bild ohne Metadaten, wie es auf die Website
  ginge; verkleinert wird mit CSS. Bei 404 steht das Symbol der Art da, nie das Original.
- **Ordner** (`ord-name`, `ord-farbe`, `ord-eltern`, `ord-bild`): Farbe, eigenes Bild (PNG, JPEG, GIF
  oder WebP bis 1 MB, ohne Metadaten), Eltern. Ein entfernter Ordner gibt seinen Inhalt eine Ebene
  höher.

## Website

`seiten/website.js` setzt die Seiten des Bereichs zusammen; jede ist eine `B.seite`, nur Aussehen hat
Reiter. Eine Website hat genau eine Sprache (`P.websiteSprache()`). Ihre Seiten sind Texte mit dem Ort
„Seite der Website“.

**Antworten auf Befehle** gehen in den jetzigen Eintrag des Datenspeichers, nie in das Objekt, mit dem
gezeichnet wurde: Lädt der Speicher inzwischen neu, ist das alte Objekt nicht mehr das angezeigte.
`P.websiteStand.website(felder)` und `.veroeff(felder)` erledigen das für `website_lesen` und
`website_veroeffentlichung` und lesen neu, wenn eine Lesung unterwegs ist, die vor dem Schreiben
berechnet wurde.

**Wörter** (Glossar in `AGENTS.md`): Wer die Website betreibt, *veröffentlicht*; technisch *überträgt*
Publisher auf den Webspace. *Hochladen* gilt nur für eigene Dateien. Die *Vorschau* zeigt den Entwurf,
*Website ansehen* die veröffentlichte Website.

### Übersicht

`seiten/website_uebersicht.js`, die Startseite (`/admin/`, Knoten `uebersicht`). Ab 1.0.0 ein Lagebild,
das von oben nach unten erzählt: Was braucht mich? Woran schreibe ich? Wie steht die Website? Ist die
Arbeit gesichert? Breit links „Zu tun“ und „Schreiben“, rechts „Website“ und „Sicherung“, schmal
untereinander. Es steht nur da, was die Befehle melden.

- **Zu tun** (`wu-zutun`): die Lage in einem Satz (`wu-lage`: „Alles in Ordnung.“, „n Punkte sind
  offen.“, vor der ersten Veröffentlichung „So kommt deine Website online“), darunter jeder offene Punkt
  (`wu-tun-<id>`) mit dem Knopf, der ihn erledigt (`wu-tun-<id>-knopf`), das Wichtigste zuerst:
  `pflicht` (Festlegen), die offenen Prüfungen (`beschreibung`, `schutz`, `ausgabe`, `webspace`),
  `aenderungen` (Veröffentlichen, öffnet das Fenster), `briefe` (Lesen) und die Sicherung
  (`s-einrichten`, `s-ordner`, `s-fehler`, `s-nie`, `s-alt` ab drei Tagen; „Jetzt sichern“ ruft
  `sicherung_anlegen`). Vor der ersten Veröffentlichung stehen dort die drei Schritte bis online
  (`wu-erste-…`): Angaben (Adresse, Name, Anschrift, E-Mail), „Aussehen wählen“ (einmal geöffnet),
  Webspace (verbunden).
- **Schreiben** (`wu-schreiben`): „Neuer Text“ (`wu-neuer-text`, `P.neuerText`), „Alle Texte“, die Zahl
  der Texte mit den veröffentlichten und geplanten (`wu-texte-zahl`), der nächste geplante Beitrag
  (`wu-geplant`) und die fünf zuletzt bearbeiteten (`wu-text-<id>`) mit Stand und Zeit.
- **Website** (`wu-website`): der Stand (`wu-stand`: „Alles ist veröffentlicht.“, „n Änderungen nicht
  veröffentlicht.“, „Noch nicht veröffentlicht.“), zuletzt veröffentlicht (`wu-zuletzt`), Zugriff mit
  „ändern“ (zu Website › Angaben), „Website ansehen“ (`wu-zur-website`, nach der ersten Veröffentlichung: online über HTTPS und im Programmfenster
  im Browser des Systems, `werkstatt_website_ansehen`, sonst in der Vorschau), „Frühere Veröffentlichung
  wiederherstellen“ (`wu-frueher`) und alle Prüfungen mit ihrem Ergebnis (`wu-pruef-<id>`, Zahl
  `wu-pruef-zahl`).
- **Sicherung** (`wu-sicherung`): zuletzt gesichert (`wu-gesichert`), der feste Zeitplan, der Weg zu
  Einstellungen › Sicherung.

### Veröffentlichen

Der Knopf oben rechts (`veroeff-knopf`, `P.veroeff`) heißt „Veröffentlichen · n“ mit der Zahl dessen,
was wartet. Mit Wartendem ist er die Hauptaktion. Läuft das Veröffentlichen oder die Übertragung, sagt er es.

- **Fenster** `vf`, drei Dinge: was sich ändert (die wartenden Texte mit Häkchen, `vf-haken-<id>`, ohne
  Haken bleibt ein Text zurück; die übrigen Änderungen, `vf-andere`), was fehlt (Pflichtangaben, Webspace,
  Warnungen zur Ausgabe) und der Knopf. Was das Veröffentlichen verhindert, steht rot; alles andere orange
  mit dem Weg zur Stelle.
- „Jetzt veröffentlichen“ (`web-veroeffentlichen`) sichert zuerst offene Texte und ruft
  `website_veroeffentlichen {zurueckhalten}`. Der Toast sagt, ob die Übertragung läuft; ohne Webspace
  führt er dorthin (`web-toast-webspace`).
- **Frühere Veröffentlichung** (Fenster `wh`): die Stände, die der Kern hält, je mit
  „Wiederherstellen“ (`wh-los-<nummer>`, `website_stand_wiederherstellen`).

### Vorschau

Weg `/admin/website/vorschau[/<text>]`; der Titel ist der des Texts, darüber stehen „Website / Vorschau“. Aus dem Editor
zeigt die Vorschau immer den Entwurf.

- Kopf: „Zurück“ und „In neuem Tab öffnen“. Werkzeugleiste: Fassung Entwurf oder Veröffentlicht
  (`web-vorschau-fassung-…`), Gerät (`web-vorschau-geraet-…`; auf dem Handy immer „Handy“), Vollbild.
- Der Entwurf kommt aus `<vorschau>/_entwurf/<pfad>/`, gebaut wie die Website aus denselben
  Theme-Dateien; die veröffentlichte Fassung ist die erzeugte Website.
- Das iframe (`web-vorschau-iframe`) liegt als Portal außerhalb des gezeichneten Baums über dem
  Platzhalter `[data-vorschau-platz]`, damit es beim Zeichnen nicht neu lädt. Menüs, Schublade, Palette
  und Fenster verdecken es. `P.websiteVorschauNeu()` lädt es nach einer gespeicherten Änderung neu.
  Für eine andere Adresse setzt das Portal einen frischen Rahmen ein: Lüde der bestehende sie, entstünde
  ein eigener Eintrag im Verlauf, und „Zurück“ bliebe auf derselben Seite stehen.

### Seiten

`seiten/website_seiten.js` (`P.websiteSeiten`), Weg `/admin/website/seiten`. Die Tabelle `wst-tabelle`
zeigt jede Seite (`wst-zeile-<id>`) in der Reihenfolge des Menüs: oben fest die Startseite („über Name oder
Logo“), dann das Menü samt der Suche, unten fest Impressum, Datenschutzerklärung und Nutzungsbedingungen („im Fuß“). Spalten:
Titel (`wst-oeffnen-<id>`, öffnet den Editor), Status wie in „Alle Texte“, zuletzt bearbeitet,
„Im Menü“. Auf dem Handy steht der Stand unter dem Titel.

- **Reihenfolge:** Griff (`wst-griff-<id>`, Esc bricht das Ziehen ab), Pfeilknöpfe
  (`wst-hoch-|wst-runter-<id>`) oder Alt und Pfeil in der Zeile. Jeder Schritt schickt
  `website_menue_setzen {reihenfolge, aus}`; eine Ansage (`wa-ansage`) nennt die neue Position, der Fokus
  bleibt am Eintrag.
- **Im Menü** (`wst-zeigen-<id>`): blendet einen Eintrag aus, sein Platz bleibt. Eine verschlüsselte Seite
  steht nie im Menü und sagt es.
- **Neue Seite** (`wst-neu`, Weg `…/seiten/neu`, Fenster `wst-neu-fenster`): Titel und Vorlage
  (`website_vorlagen_lesen`, dazu „Leere Seite“). `text_anlegen` und `text_website_setzen {ort: "seite"}`
  legen sie an, danach öffnet sich der Editor. Der Titel steht vorher fest, weil aus ihm die Adresse
  entsteht.
- **Menü „⋯“** (`wst-mehr-<id>`, ab 1.3.0, am Ende jeder Zeile außer der Suche): „Umbenennen“ (Fenster
  `wst-um-fenster`, `text_umbenennen`; die Adresse bleibt), „Zur Startseite machen“ und „In den Papierkorb“
  (`text_loeschen`, ohne Rückfrage, mit „Rückgängig“). Nur die Startseite fragt vorher (`wst-start-frage`).
  Ohne Startseite steht oben ein Hinweis (`wst-ohne-start`), und Veröffentlichen antwortet 409
  `keine_startseite`.
- **Leer:** `wst-leer` mit einem Satz, „Neue Seite“ und „Erste Seiten anlegen …“ (`wst-erste-seiten`). Die erste
  Seite einer Website ohne Startseite wird von selbst die Startseite.

### Aussehen

Fünf Reiter, jeder mit eigener Adresse: Theme (`/admin/website/aussehen`), Farben und Schrift
(`…/farben`), Kopf und Menü (`…/kopf`), Blog (`…/blog`), Fuß (`…/fuss`). Links die Einstellungen des
Reiters (`wae-abschnitte`), rechts die Vorschau des Entwurfs (`wae-vorschau`, Desktop 1280 px breit,
verkleinert, oder Handy); sie bleibt beim Rollen stehen. Unter „Blog“ zeigt sie die Blogseite, sonst
die Startseite; `wae-vorschau-gross` öffnet die ganze. Hat der Inhalt weniger als 820 px, steht die Vorschau
über den Einstellungen und lässt sich einklappen (`wae-vorschau-klapp`); auf dem Handy ist sie zuerst zu.
Der Seitenkopf zeigt den Speicherstand.

**Hell oder dunkel** (ab 1.0.0, `wae-farbmodus-hell|dunkel`, ebenso in Website › Vorschau als
`web-vorschau-farbmodus-…`): Ein Theme mit dunkler Fassung (`themes[].dunkel`, heute Sentimental)
folgt auf der Website dem Gerät der Besucher. Die Vorschau zeigt stattdessen immer die gewählte
Fassung, ohne Wahl hell wie die Karten der Themes, auch wenn das eigene Gerät dunkel eingestellt ist
(vorher zeigte die Vorschau dann unerwartet die dunkle Fassung). Die Adresse des Rahmens trägt
`?farbmodus=hell|dunkel`; der Kern merkt die Wahl und setzt sie als `data-farbmodus` an jede Seite
der Vorschau, auch nach Links darin (`statik::vorschau::farbmodus`). Unter der Vorschau steht dann
„Sentimental passt sich dem Gerät an …“. Gilt für alle Vorschauen im selben Portal (auch die
Vorschau im Editor).

- **Theme** (Reiter Theme): Sentimental, Linie, Satz, Fluss und ab 1.0.0 Atelier und Portfolio
  (`website_theme_setzen`); sechs gleich breite Karten, „Aktiv“ und „Aktivieren“ je Reihe auf einer Höhe. Atelier zeigt das Werk
  zuerst und ganz (Bilder unbeschnitten, Galerie als Mauerwerk, leichte Buchschrift), Portfolio ein
  dichtes Raster quadratischer Kacheln unter großem Namen (die ganze Kachel führt zum Beitrag). Beide
  sind nur Stylesheets auf dem gemeinsamen Aufbau (`themes/atelier/theme.css`, `themes/portfolio/theme.css`).
- **Farben** (Farben und Schrift, `wae-farben`): papier, kreide, sand, druck, fjord, nacht, klar oder „Eigene Farben“ aus
  Hintergrund, Text und Akzent (`website_farben_setzen`).
- **Schrift** (Farben und Schrift, `wae-schrift`, ab 1.1.0 mit Katalog): acht Kacheln, „Wie im Theme“
  und sieben fertige Paare (`wds-schrift-<paar>`, `PAARE` in `app/website_design.js`), jede in ihren
  eigenen Schriften. Darunter je ein Feld für Überschriften und Text (`wds-kopfschrift`,
  `wds-textschrift`). Es öffnet eine Liste (`wds-<feld>-liste`, Rolle `listbox`): „Wie im Theme“,
  „Schrift des Geräts“, dann „Ohne Serifen“, „Mit Serifen“ und bei Überschriften „Mit Charakter“; jeder
  Name steht in der Schrift selbst. Pfeiltasten, Pos1, Ende und Anfangsbuchstaben wandern, Eingabe oder
  Leertaste wählt, Esc schließt. Passt die Wahl zu keinem Paar, ist keine Kachel gewählt. Den Katalog
  liefert `website_lesen.schriften` (`[{id, name, art, ersatz}]`), die Dateien
  `gemeinsam/stil/schriften.css`; die Web-Engine lädt eine Schrift erst, wenn sie zu sehen ist. Das Blatt
  einer Seite im Editor zeigt dieselben Schriften (`P.abschnitte.schriften`).
- **Schrift**, **Feinheiten** (Farben und Schrift, eingeklappt, `wae-fein`:
  Ecken, Knöpfe, Abstände, Breite) und **Kopfzeile** (Kopf und Menü, `wae-kopf`) aus
  `app/website_design.js` (`P.websiteDesign.teil`): je Angabe eine Radiogruppe aus Kacheln mit einer
  Skizze aus CSS (`wds-<angabe>-<wert>`, Pfeiltasten wandern, nur die gewählte steht in der
  Tab-Reihenfolge). Jede Wahl schickt nur die geänderte Angabe (`website_design_setzen {design}`, Antwort
  das ganze Design) und lädt die Vorschau neu. Was das Theme nicht umsetzt (`themes[].design` ohne den
  Schlüssel), ist gesperrt und nennt den Grund (`wds-<angabe>-fest`). Die Klappe sagt „angepasst“, wenn
  eine Feinheit vom Theme abweicht; „Zurücksetzen“ (`wds-zuruecksetzen`) stellt nur die Feinheiten
  zurück. Änderungsart `design` („Schrift, Formen oder Kopfzeile geändert“).
- **Logo und Favicon** (Kopf und Menü, `wae-logo`): Logo hochladen oder entfernen, Favicon als
  quadratisches PNG ab 48 Pixel. Beide gehen ohne Metadaten und ohne Zuschnitt auf die Website.
- **Menü** (Kopf und Menü, `wae-menue`): nur ein Satz mit dem Weg zu Website › Seiten (`wae-zu-seiten`).
- **Blog** (`wae-blog`): die Blogseite, das Layout Liste oder Karten, „Textliste einfügen“, wenn ihr
  eine fehlt.
- **Fuß** (`wae-fuss`): Kontakt zeigen, Profile (nur `https://`) und der Hinweis „Publisher by
  SlowAutomatics“ (`ws-fuss`). Der Hinweis wirkt sofort, alles andere gehört zum Entwurf.

### Angaben

`seiten/website_angaben.js` (`P.websiteAngaben`), Weg `/admin/website/angaben`. Sechs Abschnitte
(`section.wan-abschnitt`, `data-k` wie die `id`), je eine Karte mit Zeilen `B.einstellung`:

- **Website** (`wan-website`): Name, Adresse, Kurzbeschreibung und Sprache (`ws-<feld>`,
  `website_grunddaten_setzen`); sie erscheinen mit der nächsten Veröffentlichung. Die Adresse steht nur
  hier; Webspace nennt sie und führt her.
- **Pflichtangaben** (`wan-pflicht`): Name, Anschrift, E-Mail, Telefon freiwillig (`an-<feld>`,
  `website_angaben_setzen`).
- **Rechtliche Seiten** (`wan-recht`): für Impressum, Datenschutzerklärung und (freiwillig, ab 1.3.0)
  Nutzungsbedingungen je eine Seite wählen oder aus der Vorlage anlegen (`website_rechtsseite_anlegen`; ohne
  Name, Anschrift und E-Mail gesperrt). Danach ist sie ein gewöhnlicher Text. Steht dort noch der
  Platzhalter der ersten Seiten, sagt die Zeile es, und die Vorlage füllt diese Seite. Für
  Nutzungsbedingungen gibt es keine Vorlage, nur die Seite mit Platzhalter.
- **Kontaktformular** (`wan-kontakt`): ob es annimmt oder welcher Schritt fehlt (Webspace, Briefkasten,
  Probe, Datenschutzerklärung), auf welchen Seiten es steht und die Benachrichtigung per E-Mail
  (`wkf-empfaenger`).
- **Zugriff** (`wan-zugriff`): öffentlich oder ein Passwort für die ganze Website
  (`website_zugriff_setzen`), wirkt sofort und ohne Veröffentlichung.
- **Wartungsmodus** (`wan-wartung`, ab 1.3.0): der Schalter `wan-wartung-an` und der eigene Satz für Besucher
  (`wwa-text`), beides `website_optionen_setzen`, wirkt sofort. Solange er an ist, steht er in der Übersicht
  unter „Zu tun“ (`wu-tun-wartung`).

**Selbst speichern:** Es gibt keinen Knopf zum Speichern. Ein Feld speichert beim Verlassen und mit Enter,
Name und freie Texte auch 0,9 Sekunden nach der letzten Eingabe; Adresse, E-Mail und Telefon warten auf das
Verlassen, weil sie beim Tippen meist unfertig sind. Je Feld ein Befehl, einer nach dem andern. Der
Seitenkopf nennt den Stand (`wan-stand`: „Gespeichert“, „Wird gespeichert …“, „Noch nicht gespeichert“,
„Nicht gespeichert“). Ein Fehler steht am Feld (`<feld>-fehler`), die Eingabe bleibt, die anderen Felder
speichern weiter; was nicht am Wert liegt, lässt sich mit „Erneut versuchen“ (`<feld>-erneut`)
wiederholen. Verlässt man die Seite, geht Offenes noch hinaus; scheitert es, sagt es eine Meldung mit dem
Weg zurück zum Feld. Solange ein Wert offen, abgelehnt oder unterwegs ist, fragen Neuladen und der Wechsel der
Website nach (`P.ungespeichert`).

Ein Sprung von einer anderen Seite (`P.websiteFokus`) wartet, bis auf der Seite nichts mehr lädt.

### Kontaktformular

Das Formular ist der Baustein „Kontaktformular“ (Gruppe Website) mit Titel, Einleitung, wahlweise Bild
und „Bild zuerst“ auf dem Handy. Die Website baut es in `src/website/kontaktformular/formular.rs`.
Nimmt der Briefkasten noch nicht an, steht an seiner Stelle ein Hinweis. Sonst bleibt das Formular
verborgen, bis `briefkasten/briefkasten.js` es zeigt; ohne Skript steht ein Hinweis mit dem Weg zum
Impressum da. Klassen für die Themes (Stile in `themes/basis.css`; „vom Skript“ setzt briefkasten.js):

```text
div.kontaktformular#kontaktformular    (weitere: #kontaktformular-<baustein>; .mit-bild, .bild-zuerst)
  h2.titel, p.lead
  [div.kontaktformular-spalten > div.kontaktformular-bild > img.kontaktformular-foto,
                                 div.kontaktformular-inhalt mit allem Folgenden]   (nur mit Bild)
  p.kontaktformular-hinweis, p.kontaktformular-ohne-skript
  div.kontaktformular-status (aria-live; vom Skript .kontaktformular-erfolg | -fehlermeldung,
      p.kontaktformular-status-titel, ul.kontaktformular-fehlerliste, p.kontaktformular-weiter)
  form.kontaktformular-form > p.kontaktformular-pflichthinweis,
      div.kontaktformular-felder > div.kontaktformular-feld[data-feld] > label > span.kontaktformular-stern,
          input | textarea, p.kontaktformular-zusatz, p.kontaktformular-feldfehler (vom Skript)
      div.kontaktformular-falle (Falle für Bots), p.kontaktformular-datenschutz, p.knopf-zeile > button.knopf
```

### Webspace

`seiten/website_webspace.js` (`P.webspace`), Weg `/admin/website/webspace`. Ohne HTTPS überträgt Publisher
nichts.

- **Wohin** (`wcf-wahl`), solange kein Ziel eingerichtet ist: „Webspace mit SFTP“ (Vorgabe) oder
  „Cloudflare Pages“. Eine Website hat nur eines von beiden.
- **Cloudflare Pages** (`seiten/website_cloudflare.js`, `P.cloudflare`, docs/SICHERHEIT.md 6.6): drei Felder
  (`wcf-konto`, `wcf-projekt`, `wcf-token`) und was es dort nicht gibt. Ein fehlendes Projekt anlegen oder
  eine andere Website ersetzen fragt vorher (`wcf-frage`). Danach eine Statuskarte (`wcf-karte`) mit genau
  einer Meldung (`wcf-meldung-…`), „Erneut übertragen“, „Ändern“ und „Cloudflare trennen“. Das Token
  steht nie in der Seite, und das Feld leert sich nach jedem Versuch.
- **Assistent** (`wsp-schritte`), solange die Website nicht über HTTPS online ist: 1. Adresse und Zugang
  (Rechner, Port, Benutzer; nach der Adresse der Website fragt er nur, wenn sie noch fehlt). 2. Webspace
  bestätigen (Fingerabdruck nach eigenem Vergleich) und einmal mit Passwort anmelden; Publisher trägt
  seinen SSH-Schlüssel ein und vergisst das Passwort. 3. Web-Ordner suchen oder wählen (Belegtes nach
  Rückfrage in die Quarantäne), Adresse prüfen, übertragen.
- **Danach** eine Statuskarte (`wsp-karte`: online unter, übertragen, geprüft, gesichert) und Gelb oder
  Rot als eine Meldung mit genau einer Handlung (`wsp-meldung-…`).
- **Einzelheiten für Fachleute** (`wsp-einzelheiten`, eingeklappt): Verbindung mit „Webspace trennen“
  (`wsp-trennen`), Übertragung mit „Erneut übertragen“ (`wsp-jetzt-hochladen`), Selbstprüfung, Abgleich,
  Notfallsicherung und Quarantäne.
- **Ohne SFTP** (`wsp-paket`, `vf-paket-abschnitt`): die zuletzt veröffentlichte Website als Paket (ZIP)
  für andere Anbieter wie Netlify. Im Programmfenster speichert der Dialog des Systems, sonst ein Link
  auf `/api/website/paket`. Mit Passwort für die ganze Website gibt es kein Paket.
- Namen aus der Quarantäne und Sätze des Abgleichs sind Text von außen und stehen nur als Text da. Das
  Passwortfeld leert sich nach jedem Versuch.

## Briefkasten

`seiten/briefkasten.js` (`P.briefkasten`), Wege `/admin/briefkasten`, `…/ungelesen` und `…/<id>`. In
der Seitenleiste steht er erst mit einem Kontaktformular oder mit Briefen. Die Zahl der ungelesenen
frischt sich jede Minute und beim Zurückkehren ins Fenster auf.

- **Liste:** Reiter „Alle“ und „Ungelesen“, Hauptaktion „Jetzt abholen“ (`bk-abholen`), die Briefe
  (`bk-liste`) mit Menü und „Weitere laden“. Dazu der Stand: Probe, letztes Abholen, Quarantäne und
  Tagesgrenze. Seinen Schlüssel zeigen die Einstellungen (Sicherung und Schlüssel); nach einem Wechsel
  steht hier eine Zeile mit dem Weg dorthin (`bk-schluessel-neu`), bis der frühere entfällt.
- **Ein Brief** (`bk-brief`) ist Text von außen und erscheint nur als Text. Adressen sind nicht
  anklickbar; „Adresse kopieren“ (`bk-kopieren`) legt die E-Mail-Adresse in die Zwischenablage. Ein
  geöffneter Brief gilt als gelesen. Löschen ist endgültig und fragt vorher (`bk-loeschen-ja`); die
  Rückfrage sagt, dass es für Briefe keinen Papierkorb gibt.

## Einstellungen

`seiten/einstellungen.js`, Weg `/admin/einstellungen`. Eine Seite mit vier Abschnitten (`pe-du`,
`pe-sicherung`, `pe-updates`, `pe-ueber`); `/admin/einstellungen/<abschnitt>` rückt einen in den Blick.
Andere Dateien tragen Teile bei (`P.einstellungen.teil({ab, reihe, zeichnen, erweitert, betreten})`,
Bausteine in `P.einst`). Was `erweitert` liefert, steht am Ende des Abschnitts eingeklappt unter
„Erweitert“ (`pe-erweitert-<abschnitt>`, nach jedem Betreten zu): Themen des Betriebs, die selten gebraucht werden.

Gespeichert wird je Karte so früh wie möglich: Sprache, Anrede, Gliederung, Website-Funktion und
„Im Hintergrund weiterlaufen“ sofort beim Umschalten; der Name mit der Eingabetaste oder beim
Verlassen des Felds (Meldung „Gespeichert.“). Einen Knopf „Speichern“ hat nur, was erst als Ganzes
gültig ist: der getippte Ordner für Sicherungen (ohne Dialog des Systems) und eine eigene Quelle der
Updates mit ihren Zugangsdaten.

- **Du und Publisher:** Sprache, Name (`pe-name`), Anrede (`pe-anrede`, nicht auf Englisch); aus
  `werkstatt.js` die Websites mit „Neue Website …“ und der Schalter „Website-Funktion“
  (`wk-website-funktion`). Unter „Erweitert“ (`pe-erweitert-du`): „Gliederung auf der Website“
  (`pe-gliederung`), der Ordner von Publisher (`wk-ordner`) und „Im Hintergrund weiterlaufen“.
- **Nur Schreibwerkstatt** (`werkstatt_website_funktion_setzen`, `P.websiteAn()` in `rahmen.js`): Ist
  die Website-Funktion aus, fehlen in der Seitenleiste Website und Briefkasten, oben „Veröffentlichen“,
  in der Übersicht alles außer Schreiben und Sicherung (`data-website="aus"`), in Alle Texte die
  Website-Beiträge, die Spalte Status und die Seiten der Website (dafür das Angebot mit Schalter, siehe
  Alle Texte) und im Editor alles zur Website (Karte „Veröffentlichung“, „Vorschau“, Abschnitte, Vorlagen). Ab 1.0.0 ist das die Vorgabe einer neuen
  Einrichtung. Ein Weg unter
  `/admin/website/…` oder `/admin/briefkasten` zeigt `wk-website-aus` mit „Website einschalten“. Was ins
  Netz geht, antwortet im Kern 409 `website_aus` und ruht im Hintergrund. Die Daten bleiben.
- **Sicherung und Schlüssel:** Stand mit „Jetzt sichern“, Ordner für Sicherungen (im Programmfenster
  „Ordner wählen …“ mit dem Dialog des Systems, `pe-ordner-waehlen`; ohne ihn das Feld `pe-ordner-pfad`
  mit „Speichern“), Fingerabdruck des
  Wiederherstellungsschlüssels mit „Neuen Schlüssel erzeugen …“, mit Website-Funktion der Schlüssel des
  Briefkastens (`bk-schluessel`, `bk-wechseln`, gebaut in `briefkasten.js`), Wiederherstellen, „Auf eine Sicherung
  zurücksetzen“ (`pe-zr-fenster`; der Schlüssel geht nur an den Kern) und eingeklappt die Sicherungen.
  Zeitplan und Aufbewahrung sind fest: täglich, die letzten zehn.
- **Updates** (`einstellungen_updates.js`): Fassung, letzte Prüfung, „Jetzt prüfen“ und „Installieren“
  (dasselbe wie der Klick in der Seitenleiste; währenddessen das Fenster `upd-lauf` ohne Schließen), unter
  macOS, und wo Linux es nicht hergibt, „Laden“ mit Ort und Anleitung. Der Schalter „Von selbst
  nach Updates suchen“ (`upd-von-selbst`) gilt sofort. Ab Werk kommen Updates von GitHub; eine eigene Quelle
  (Adresse, Benutzer, Passwort) steht unter „Erweitert“ (`pe-erweitert-updates`). Ein Passwort zeigt die
  Oberfläche nie.
- **Über Publisher:** Links zu Hilfe und Rechtstexten, Fassung, Zustand (nur was nicht in Ordnung ist;
  „Bericht kopieren“) und eingeklappt das Protokoll (`einstellungen_audit.js`). Erst das Aufklappen lädt
  Einträge und die Prüfung der Kette. Kein Knopf ändert oder löscht einen Eintrag.

## Hilfe

`seiten/hilfe.js` mit den Kapiteln aus `seiten/hilfe_cms.js`, Weg `/admin/hilfe/<kapitel>`. `/admin/hilfe`
heißt „Hilfe“ und zeigt das erste Kapitel; ein gewähltes Kapitel und die Treffer der Suche stehen mit
eigenem Titel darunter. Ab 900 px Fensterbreite stehen links die Suche (`hilfe-suche`) und die Kapitel
(`hilfe-kapitel-<id>`) und bleiben beim Rollen stehen; darunter klebt die Suche oben, und „Kapitel“
(`hilfe-liste-knopf`) klappt die Liste auf. Ein Kapitel ist `{id, titel, lead, bloecke: [{h, p, schritte, beispiel}]}` in vier
Sprachen, in der Reihenfolge der Seitenleiste. Jede Ortsangabe „A › B“ muss es im Register geben
(`pruefung083.py`, OB-4).

## Nutzungsbedingungen

`seiten/nutzungsbedingungen.js` zeichnet zwei Seiten gleicher Bauart: `/admin/nutzungsbedingungen` und
`/admin/datenschutzhinweise`, verlinkt unter Einstellungen › Über Publisher und in der Suche. Sie rufen
keinen Befehl auf und speichern nichts.

- **Text als Daten:** `app/nutzungsbedingungen_text.js` (`P.nutzungsbedingungenText`) in der Form
  `{fassung, stand (ISO-Datum), hinweis?, abschnitte: [{id, titel, inhalt: [Absatz | {liste: […]}]}]}`.
- **Seite:** Fassung und Stand, ein Hinweis nur, wenn der Text `hinweis` trägt (`nb-hinweis`; ab Fassung 1
  keiner), außer auf Deutsch ein Satz zur Sprache
  (`nb-nur-deutsch`), Inhaltsverzeichnis (`nb-inhaltsverzeichnis`) und Abschnitte (`nb-ab-<id>`) in
  einer Spalte mit `lang="de"`. „Drucken“ (`nb-drucken`) druckt nur den Text.
- **Sprungmarken:** Jede Überschrift trägt die `id` ihres Abschnitts. `/admin/nutzungsbedingungen#<id>`
  rollt dorthin und setzt den Fokus auf die Überschrift; das Inhaltsverzeichnis springt ohne Neuladen.
- **Einrichtung:** `P.rechtstexte.inhalt(art)` zeigt denselben Text im Fenster.
- **Stand und Zustimmung:** `STAND_RECHTSTEXTE` in `src/werkstatt.rs` ist das spätere `stand` beider
  Texte; der Test `stand_der_rechtstexte` prüft das. Die Werkstatt speichert Zustimmung und Zeitpunkt in
  `werkstatt.json`, nie in einer Website. Ändert sich der Stand, fragt die Einrichtung erneut.
- Die Texte sind in der Fassung 1 (Stand 24. 12. 2026) von SlowAutomatics freigegeben und liegen nur auf Deutsch vor.
  Spätere Nachführungen nennt der Kopf der Textdatei; der Betreiber prüft sie vor jeder Fassung.

### Datenschutzhinweise

`app/datenschutzhinweise_text.js` (`P.datenschutzhinweiseText`) hat dieselbe Form. Die Seite trägt die
Kennungen `dh-…` statt `nb-…`; die Klassen `nb-…` teilen sich beide. In der Einrichtung bestätigt man,
sie gelesen zu haben: eine Information, keine Einwilligung.

## Prüfen und Vorschau

```bash
node werkzeuge/oberflaeche-pruefen.mjs [--nur-pruefen]  # prüfen und dist-vorschau/ bauen
node werkzeuge/oberflaeche-vorschau.mjs [--port 8321]   # http://127.0.0.1:8321/
python3 tests/oberflaeche/ablauf.py [--liste | --nur schreiben,website -j 2]
```

`oberflaeche-pruefen.mjs` prüft die Syntax jeder Skriptdatei der Oberfläche, der Attrappe und der
Theme-Skripte; jedes `src`, `href` und `url()` über dieselbe Zuordnung wie der Kern; keine
Inline-Skripte und nichts von fremden Servern; die Werte des Designsystems in Stilen; jeden
Textschlüssel in allen vier Sprachen und keinen ohne Verwendung; kein HTML aus Text (`innerHTML`,
`outerHTML`, `insertAdjacentHTML`, `document.write`, `createContextualFragment`, `srcdoc`, der Schlüssel
`html`) und keinen ungeschützten Wert in einem Selektor; dass jeder gesendete Befehl im Befehlsvertrag
des Kerns steht (Tabellen `BEFEHLE` unter `src/`) und in der Attrappe nachgebildet ist.

`dist-vorschau/` spiegelt die Adressen des Kerns (`admin/`, `admin/gemeinsam/`) und setzt an der Marke
`<!--ATTRAPPE-->` die Attrappe ein. Der Ordner ignoriert sich selbst und wird nie ausgeliefert. Seine
Startseite verweist auf `/admin/?neu` (Beispieldaten zurückgesetzt) und `/admin/`. Der Vorschauserver
lauscht nur auf 127.0.0.1 und liefert jeden Seitenweg mit `admin/index.html` und einer festen CSP: nur
eigene Skripte, Trusted Types ohne Richtlinie, `frame-src 'self'`.

## Attrappe

`tests/oberflaeche/attrappe/*.js` wird in Namensfolge zu `attrappe.js` zusammengefügt. Sie beantwortet
die Befehle im Browser mit erfundenen Daten in den Formen des Kerns. Ihr Zustand liegt in localStorage
und gilt für alle Tabs: die Werkstatt unter `publisher.attrappe.werkstatt`, die Beispielwebsite unter
`publisher.attrappe`, jede weitere unter `publisher.attrappe@<kennung>`.

- `00-kern.js`: `A.befehl`, `A.befehlFn`, `A.werkstattBefehl`, Zustand, Uploads, `/gesund`, `A.ruhig`;
  die Werkstatt mit Wiederherstellen vom Webspace (Schalter `testVomAbgelaufen`, `testVomNichtGefunden`).
- `04-inhalte.js`, `05-texte.js`, `06-textstatus.js`: Texte, Revisionen, Papierkorb, Kategorien,
  `texte_zuletzt`, Beispieltexte; Stand auf der Website, öffentliche Fassung, Verlauf, geplante Beiträge.
- `40-bibliothek.js`: Dateien, Ordner, Angaben, Bildausschnitt, Papierkorb der Dateien.
- `50-website.js`, `51-website-einstellungen.js`, `55-aufbau.js`, `56-angaben.js`: Entwurf, Änderungen,
  Veröffentlichung, Zugriff, Themes, Favicon, Grunddaten, Publisher-Hinweis im Fuß, Menü, Logo, Fuß,
  Pflichtangaben, Rechtsseiten, Kontaktformular.
- `57-bloecke-bilder.js`, `58-beitragsschutz.js`: Prüfung der Blöcke (ab dem Baukasten auch
  `daten.gestaltung`, Stimmen, Personen, Angebote), `einbettung_pruefen`; verschlüsselte Texte.
- `00-kern.js` schneidet ab dem Baukasten die letzten 300 Befehle mit (`__PUBLISHER_ATTRAPPE__.mitschnitt`,
  Name und Argumente), damit Tests prüfen, was die Oberfläche gesendet hat; `50-website.js` kennt
  `website_design_setzen` und `themes[].design` (Sentimental ohne Kopfzeile).
- `59-webspace-briefkasten.js`: Webspace, Abgleich, Quarantäne, Notfallsicherung (Schalter
  `testNotfall`), Briefkasten.
- `60-betrieb.js`, `61-updates.js`: Sicherungen, Diagnose, Protokoll; Updates mit einer erfundenen Quelle, auch für GitHub.
- `99-oberflaeche.js`: was der Browser selbst merkt; `?neu` setzt es mit zurück.

## Tests

- **Kennungen:** Was ein Test anfasst, trägt `data-k`, mit der Vorsilbe der Seite (`tx-`, `pk-`, `bib-`,
  `wan-`, `wsp-`, `bk-`, `pe-`, `wk-` …). Listen hängen die Kennung des Objekts an (`tx-zeile-<id>`),
  Fenster tragen `<k>-titel` und `<k>-zu`.
- **Ablauf mit Attrappe** (`ablauf.py`, Teile in `ablauf_bereiche/`): `hauptablauf`, `werkstatt`,
  `einstellungen`, `navigation`, `schreiben`, `druck` (Drucklayout, Druckbogen und PDF Wort für Wort
  gleich, Bausteine ohne Bedienelemente), `schreibwerkstatt`, `website`, `baukasten`, `schaufenster`,
  `pruefung083`; Helfer in `gemeinsam.py`. Jeder Teil außer dem Hauptablauf startet mit den
  Beispieldaten in eigenen Browserkontexten. Schalter: `--nur`, `--ab`, `-j N`, `--fotos`, `--ohne-bau`.
  Skriptfehler im Browser zählen als Fehler; ein roter Teil hinterlässt `fehler-<teil>-<n>.png`.
- **Kernablauf** (`kern.py` über `werkzeuge/browserablauf.sh`): gegen einen frischen Prüfserver in
  einem leeren Ordner, in Chromium und WebKit, mit `*_echt.py` und `editor*.py`. Für die erzeugte
  Website `statik_rundgang.py` und `statik_tresor.py`. Dazu `pruefung083.py`
  gegen die Attrappe.
- **Fotos** landen in `tests/bildschirmfotos-oberflaeche/` (nicht im Repository). **CI:** „Oberfläche
  (Syntax)“, „Oberfläche (Ablauf mit Attrappe)“ mit `-j 4`, „Kernablauf mit Prüfserver“ je Browser.

## Drittanbieter

| Bestandteil | Lizenz | Datei |
|---|---|---|
| Source Serif 4 (Fontsource, variabel) | SIL OFL 1.1 | `gemeinsam/schriften/LIZENZ-source-serif-4.txt` |
| Source Serif 4 (Adobe, sechs statische Schnitte für Drucklayout, PDF und Word) | SIL OFL 1.1 | `gemeinsam/schriften/dokument/LIZENZ-source-serif-4.txt` |
| 22 wählbare Schriften der Website (Fontsource, variabel; `katalog.json`) | SIL OFL 1.1 | `gemeinsam/schriften/LIZENZ-<kennung>.txt` |
| Phosphor Icons 2.1 (nur die Netzwerk-Symbole der Website) | MIT | `gemeinsam/phosphor/LIZENZ-phosphor.txt` |

Die Umrisse der Marken-Symbole für die Social-Media-Links der Website stammen aus Phosphor
(`src/website/sozial.rs`). Die Symbole der Oberfläche zeichnet Publisher selbst (siehe
[Symbole](#symbole)).
