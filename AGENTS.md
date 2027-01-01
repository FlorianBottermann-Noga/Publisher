# Arbeitsregeln für SlowAutomatics Publisher

Diese Regeln gelten für alle, die an Publisher arbeiten, Menschen wie KI-Assistenten.

## Das Produkt

Publisher ist ein minimalistisches CMS für eigene Websites (docs/UMBAU.md). Es besteht aus drei Teilen:

- **Werkstatt:** ein Programm für Windows, macOS und Linux (Tauri mit Rust-Kern). Hier entstehen
  Texte, Seiten und Bibliothek; hier liegen Entwürfe, Schlüssel und Sicherungen. Kein offener Port.
- **Schaufenster:** der Web-Ordner bei einem beliebigen Hoster. Er enthält nur die fertigen Dateien
  der veröffentlichten Website.
- **Briefkasten:** das einzige Skript auf dem Webspace (PHP). Es nimmt Nachrichten aus dem
  Kontaktformular an und verschlüsselt sie sofort für die Werkstatt.

Publisher enthält keine KI und bekommt keine (Entscheidung des Betreibers vom 2. 12. 2026). Sicherheit
ist das Alleinstellungsmerkmal (Entscheidung vom 3. 12. 2026); `docs/SICHERHEIT.md` beschreibt, was
Publisher verspricht, und geht jedem anderen Dokument vor.

## Vertraulichkeit

- Das Repository ist **öffentlich** (Entscheidung des Betreibers vom 28. 12. 2026). Jeder Commit, jeder
  Zweig, jede Diskussion und jedes Protokoll der CI ist für alle lesbar und lässt sich nicht
  zurückholen. Was nicht öffentlich sein darf, kommt gar nicht erst hinein.
- Das frühere Repository mit der Entwicklung bis Dezember 2026 bleibt **privat**. Nichts aus seiner
  Geschichte, seinen Pull Requests, Protokollen und Releases wird übernommen oder zitiert.
- Vom Betreiber stehen nur die Kontaktdaten aus [README.md](README.md) › Kontakt im Repository
  (Entscheidung vom 30. 12. 2026): Name, Anschrift, mail@bottermann-noga.com und Website. Keine andere
  erreichbare E-Mail-Adresse, keine Telefonnummer, keine Namen seiner Rechner oder Hoster.
- Commits im Namen des Betreibers tragen nur die Adresse
  `280512680+FlorianBottermann-Noga@users.noreply.github.com`, nie eine andere von ihm. Sein GitHub-Konto
  hält private Adressen aus Merges heraus und lehnt Pushs ab, die eine enthalten; beides bleibt an.
- Sicherheitslücken gehören nicht in Issues oder Commit-Nachrichten, bevor sie behoben sind
  ([SECURITY.md](SECURITY.md)).
- Fertige Installationspakete gehen nur in Releases dieses Repositorys. Von Hand veröffentlicht nur der
  Betreiber einen Entwurf; sonst tut es die Automatik („Releases“).
- Auf einen Webspace gelangt nur, was `docs/SICHERHEIT.md` › 6 erlaubt.

## Sprache

- Alles ist deutsch: Oberfläche (zusätzlich Englisch, Französisch, Spanisch), Dokumentation,
  Kommentare, Bezeichner, Commit-Nachrichten.
- Bezeichner ohne Umlaute (`naechstes`), Texte mit echten Umlauten und typografischen Zeichen („…“).
  Keine Gedankenstriche als Einschub; Komma, Doppelpunkt, Klammer oder ein neuer Satz.

## Begriffe (Glossar)

Ein Ding, ein Wort, überall gleich. Die Namen der Orte stehen im Navigationsregister
(`oberflaeche/backend/app/navigation.js`, Bereich `nav`, in vier Sprachen); Ortsangaben schreiben wir
als „A › B“ genau mit diesen Namen. Alte Begriffe erscheinen nicht mehr als sichtbarer Text; die Suche
findet sie als Aliasse (`a_…` im Register). Bezeichner und Befehle dürfen alte Wörter behalten.

„Werkstatt“ und „Schaufenster“ sind Bilder für Dokumente und Werbung, keine Wörter der Oberfläche.

| Begriff | Was es ist, wo es steht | en / fr / es | nicht mehr (nur Suchalias) |
|---|---|---|---|
| Publisher | das Programm; Titel des Fensters | Publisher | Werkstatt |
| Website | eine der Websites im Programm; Wahl im Rahmen; „Neue Website“ | Website / Site web / Sitio web | Projekt |
| Website › Übersicht | Startseite: Stand der Website, „Veröffentlichen“, Abgleich, neue Briefe | Website › Overview / Site web › Vue d’ensemble / Sitio web › Resumen | Heute, Dashboard |
| Website › Seiten | alle Seiten in der Reihenfolge des Menüs, anlegen, ordnen, im Menü zeigen | Website › Pages / Site web › Pages / Sitio web › Páginas | Menü (unter Aussehen) |
| Vorschau | der gespeicherte Entwurf, wie die Website ihn zeichnet (Website › Aussehen, Editor); nur die große Vorschau schaltet auf Wunsch zur veröffentlichten Fassung um | Preview / Aperçu / Vista previa | Entwurf ansehen |
| Webspace | Verbindung zum Hoster und ihre Prüfung (Website › Webspace) | Web space / Hébergement / Alojamiento web | Schaufenster, Server, FTP |
| Veröffentlichen | was die Person tut: den Stand erzeugen und auf die Website bringen; technisch „auf den Webspace übertragen“ | Publish / Publier / Publicar | Hochladen, Deploy |
| Abgleich | Prüfung, ob der Webspace genau den veröffentlichten Stand enthält, mit Reparatur | Integrity check / Contrôle d’intégrité / Comprobación de integridad | Selbstheilung |
| Quarantäne | fremde Dateien vom Webspace, beiseitegelegt zum Untersuchen | Quarantine / Quarantaine / Cuarentena | |
| Wartungsmodus | zeigt statt der Website einen Hinweis, Rechtsseiten bleiben (Schalter unter Website › Angaben) | Maintenance mode / Mode maintenance / Modo de mantenimiento | |
| Briefkasten | Nachrichten aus dem Kontaktformular, eigener Eintrag der Seitenleiste; eine Nachricht heißt „Brief“ | Mailbox / Boîte aux lettres / Buzón | Nachrichten, Eingang |
| Verschlüsselter Beitrag | Beitrag, den Besucher nur mit Passwort lesen | Encrypted post / Article chiffré / Entrada cifrada | Passwortschutz, geschützter Beitrag |
| Notfallsicherung | verschlüsselte Sicherung auf dem Webspace | Emergency backup / Sauvegarde de secours / Copia de emergencia | |
| Wiederherstellungsschlüssel | öffnet jede Sicherung; liegt nur beim Betreiber | Recovery key / Clé de récupération / Clave de recuperación | |
| Schreibwerkstatt | Bereich der Texte; der Eintrag öffnet „Alle Texte“ | Writing workshop / Atelier d’écriture / Taller de escritura | Schreiben (Bereich) |
| Alle Texte | Liste aller Texte | All texts / Tous les textes / Todos los textos | Texte |
| Kategorien | Ordnen der Texte (Alle Texte › Kategorie › Kategorien verwalten …, Seitenfeld „Angaben“ am Text); ab Etappe 7 ohne Schlagworte und Farben | Categories / Catégories / Categorías | Einordnung, Schlagworte, Tags, Taxonomie |
| Papierkorb | gelöschte Texte und Dateien, 30 Tage zum Wiederherstellen; Symbol unten in der Seitenleiste | Bin / Corbeille / Papelera | Aufbewahrung |
| Bibliothek | Bilder, Dokumente, Filme und andere Dateien (je bis 2 GB) auf einer Seite: die zuletzt hinzugefügten oben, Ordner und Medientyp grenzen ein | Library / Bibliothèque / Biblioteca | Bilder (bis 1.0.0), Mediathek, Medien, Dateien |
| Einstellungen | eine Seite: Du und Publisher, Sicherung und Schlüssel, Updates, Über Publisher | Settings / Paramètres / Ajustes | |
| Protokoll | was das Programm getan hat (Einstellungen › Über Publisher) | Log / Journal / Registro | Admin-Audit, Audit |
| Sprache | Sprache der Oberfläche | Language / Langue / Idioma | Darstellung |
| Brotkrumen | Zeile über dem Seitentitel: was über der Seite steht, etwa „Website“ | breadcrumbs | Weg oben, Krumen |

Neu-Aktionen heißen „Neuer Text“, „Neue Seite“, „Neue Website“.

### Handlungen

Eine Handlung, ein Wort, auf jedem Knopf gleich:

| Wort | wann | en / fr / es | nicht dafür |
|---|---|---|---|
| Speichern | eine Eingabe festhalten (Formular, Fenster mit Feldern) | Save / Enregistrer / Guardar | Übernehmen, OK |
| Übernehmen | eine Wahl in den Text oder die Auswahl setzen, ohne zu speichern (Editor) | Apply / Appliquer / Aplicar | Speichern |
| Anlegen | etwas Neues erzeugen (Ordner, Kategorie) | Create / Créer / Crear | Hinzufügen, Erstellen |
| Fertig | ein Fenster schließen, in dem nichts mehr zu bestätigen ist | Done / Terminé / Listo | Verstanden, OK |
| In den Papierkorb | löschen mit 30 Tagen zum Wiederherstellen (Texte, Dateien); ohne Rückfrage, die Meldung bietet „Rückgängig“ | Move to bin / Mettre à la corbeille / Mover a la papelera | Löschen |
| Löschen, Endgültig löschen | unwiederbringlich (Kategorie, Brief, Eintrag im Papierkorb); immer mit der einen Rückfrage (`B.rueckfrage`) | Delete (permanently) / Supprimer (définitivement) / Eliminar (definitivamente) | Borrar |
| Version | ein gespeicherter Stand eines Texts („Versionen“, „Als neue Version wiederherstellen“); „Verlauf“ heißt nur das Protokoll der Ereignisse | Version / Version / Versión | Rev., Revision, Fassung |
| Entfernen | aus einer Stelle nehmen, ohne es zu zerstören (Website aus Publisher, Ordner der Bibliothek) | Remove / Retirer / Quitar | Löschen |
| Verwerfen | ungespeicherte Eingaben fallen lassen | Discard / Annuler les modifications / Descartar | Abbrechen |
| Website ansehen | die veröffentlichte Website öffnen, im Browser oder in einem eigenen Fenster | View website / Voir le site / Ver sitio web | Vorschau, Zur Website |
| Ansehen | zu der Stelle gehen, um die es geht (Meldung, Hinweis, offener Punkt), oder eine Fassung öffnen | View / Voir / Ver | Öffnen, Vorschau |
| Übertragen | was Publisher auf den Webspace bringt (Website › Webspace: „Jetzt übertragen“, „Erneut übertragen“) | Transfer / Transférer / Transferir | Hochladen, Veröffentlichen |
| Hochladen | eine eigene Datei in Publisher holen (Logo, Favicon, Bild) | Upload / Téléverser / Subir | Übertragen |
| Rückgängig | die letzte Handlung zurücknehmen (in der Meldung) | Undo / Annuler / Deshacer | |
| Erneut versuchen | nach einem Fehler dasselbe noch einmal | Try again / Réessayer / Reintentar | Nochmal, Wiederholen |
| Erweitert | eingeklappte, selten gebrauchte Einstellungen eines Abschnitts | Advanced / Avancé / Avanzado | Experten |

Ob ein Text auf der Website steht, sagen Listen und Übersichten mit denselben Wörtern: „Nicht veröffentlicht“,
„Auf der Website“, „Geplant“ (nicht: online, offline, live).

Was sich selbst speichert (Website › Aussehen, Website › Angaben), hat keinen Knopf „Speichern“; der
Seitenkopf sagt „Gespeichert“, „Wird gespeichert …“ oder „Nicht gespeichert“, ein Fehler steht am Feld.
Texte sichert Publisher nebenher, entscheiden muss die Person (ab 1.4.0): Unten im Editor steht „Speichern“, bis
sie es tut, und vor dem Schließen fragt Publisher „Änderungen speichern?“ (docs/EDITOR.md › Speichern). Nichts
gilt stillschweigend.

Ein Knopf, der erst einen Dialog des Systems oder ein Fenster öffnet, endet auf „ …“ („Ordner wählen …“).
Datum und Uhrzeit setzt nur `P.zeit` (`gemeinsam/kern.js`): in Listen kurz („29.10.2026, 05:00“), wo es
auf die Frische ankommt relativ („heute, 05:00“), in Sätzen ausführlich („29.10.2026 · 05:00 Uhr“).

## Keine persönlichen Daten, keine Geheimnisse

- Testdaten sind erfunden und erkennbar: `Alex Beispiel`, `Kim Beispiel`, `@example.org`,
  `beispiel.example.org`.
- Keine Tokens, Schlüssel oder Passwörter im Repository. Der private Paketschlüssel (er signiert
  die Updates) liegt nur als Secret `PAKET_SIGNATURSCHLUESSEL` in der GitHub-Umgebung `release`, die nur
  `main` erlaubt, nie als Secret des Repositorys, im Chat oder in einem Protokoll; im Repository steht nur der öffentliche Schlüssel (`vertrauen/paketschluessel.pub`).

## Sicherheitsregeln (nicht verhandelbar)

1. **Auf den Webspace kommt nur Öffentliches oder ohne Schlüssel Wertloses.** Der Statik-Erzeuger
   schreibt ausschließlich aus dem veröffentlichten Stand (positive Projektion). Entwürfe,
   Revisionen, Originale der Bibliothek, Einstellungen und Schlüssel verlassen den Rechner nie, außer
   verschlüsselt in der Notfallsicherung.
2. **Genau ein Skript im Netz.** Auf dem Webspace läuft nur `briefkasten.php`: keine zweite Datei mit
   Code, keine Bibliothek, keine Datenbank, keine Funktion, die gespeicherte Daten ausgibt. Jede
   Erweiterung des Briefkastens braucht eine Entscheidung des Betreibers.
3. **Kein fremder Code.** Keine Plugins, keine Themes mit ausführbarem Code, keine Skripte, Schriften
   oder Dienste fremder Server auf der Website. Einbettungen nur aus der Positivliste und erst nach
   einem Klick.
4. **Verschlüsseln an der Quelle.** Briefe verschlüsselt der Briefkasten, bevor er sie speichert.
   Sicherungen verschlüsselt die Werkstatt, bevor sie den Rechner verlassen.
5. **Vertrauen nur nach Prüfung.** Der Host-Schlüssel des Webspace wird fest gemerkt; ein anderer
   Schlüssel bricht ab. Updates nur mit gültiger Signatur und nie auf eine ältere Fassung. `stand.json`
   ist signiert.
6. **Kein offener Port.** Die Werkstatt öffnet keinen Netzwerkanschluss. Den Prüfserver für
   Browsertests gibt es nur in Testbauten, nie im ausgelieferten Programm.
7. **Geheimnisse nur im Schlüsselbund** des Betriebssystems, nie in Dateien, Protokollen, Meldungen
   oder Sicherungen ohne Verschlüsselung.
8. **Keine vorgetäuschten Funktionen.** Was ein Hoster nicht kann oder was nicht eingerichtet ist,
   wird so angezeigt.
9. **Lizenzfreiheit.** Nur Abhängigkeiten mit freizügigen Lizenzen (MIT, Apache-2.0, BSD, 0BSD, ISC,
   Zlib, Unicode, CC0, Unlicense, BSL-1.0 (Boost), CDLA-Permissive-2.0, OFL-1.1 nur für Schriften,
   MPL-2.0 nur dateiweise; Public Domain für SQLite). Kein GPL, LGPL, AGPL, SSPL, BUSL. Die Web-Engine
   des Systems (WebView2, WKWebView, WebKitGTK mit GTK) wird genutzt, aber nie mitgeliefert; unter
   Linux gibt es deshalb kein AppImage. `cargo deny check licenses` prüft die Rust-Abhängigkeiten;
   alles Übrige steht mit Lizenz in `DRITTANBIETER.md`. (Die Ergänzungen zu SQLite im Kern und zu den
   Web-Engines stammen aus docs/UMBAU.md, E9; der Betreiber hat sie am 7. 12. 2026 bestätigt.)
10. **Schutz hat höchsten Rang.** Informationssicherheit geht allem anderen vor (Vorgabe des
    Betreibers vom 20. 11. 2026). Keine Abstriche: weder Mehrfachversuche noch gelockerte Schwellen
    noch längere Fristen als Ersatz für Sicherheit.

## Aufbau

- `src/`: Rust-Kern (Bibliothek `publisher`). `src/befehle.rs` ist der eine Weg für Fachbefehle
  (`POST /api/befehl`), `src/web.rs` der Router. Bereiche: `inhalte`, `medien`, `website` (Entwurf,
  Stand, Darstellung), `statik` (Stand zu Dateien), `schaufenster` (SFTP oder Cloudflare Pages, Webspace
  prüfen, Abgleich, Quarantäne), `briefkasten` (Schlüssel, Abholen), `betrieb` (Sicherungen, Notfallsicherung,
  Protokoll), `schluesselbund`.
- `werkstatt/`: das Tauri-Programm. Es reicht die Anfragen des Fensters über ein eigenes Protokoll an
  den Router weiter.
- `briefkasten/`: Vorlage `briefkasten.php`, `briefkasten.js` und die PHP-Tests.
- `migrationen/`: SQLite-Migrationen ab `0001`. Eine veröffentlichte Migration wird nie mehr geändert.
- `oberflaeche/`: Oberfläche (HTML/CSS/JS ohne Bundler); die Werkstatt zeigt sie unter `/admin`.
  `tests/oberflaeche/attrappe/` ersetzt den Kern in Vorschau und Tests und wird nie ausgeliefert.
- `themes/`: Gestaltungen der Website (CSS und JS; das HTML erzeugen die Renderer in
  `src/website/darstellung/`).
- `tests/`: Integrationstests mit je einer SQLite-Datei, Ende-zu-Ende mit SFTP-Server im Test und
  `php -S`, Ablauftests der Oberfläche.
- `docs/`: Umbau, Sicherheit, Architektur, Installation, Updates, Sicherung, Hoster.

## Prüfen

Pflicht vor jedem Merge nach `main` sind die Prüfungen aus `.github/workflows/pruefen.yml` (für jeden
Pull Request und jeden Push auf `main`). Seit Phase 0 sind das:

1. Unter Linux, Windows und macOS: `cargo clippy --locked --workspace --all-targets --all-features --
   -D warnings` und `cargo test --locked --workspace`. Damit baut jede Prüfung auch die Werkstatt.
2. `cargo deny --workspace --all-features check advisories licenses bans sources` für alle Systeme der
   Werkstatt, `DRITTANBIETER.md` aktuell, `rust-version` deckt die gesperrten Abhängigkeiten
3. Briefkasten: `php briefkasten/tests/pruefen.php` (PHP 8.1 oder neuer mit `sodium`) und
   `node briefkasten/tests/rechenaufgabe.test.mjs`
4. Oberfläche: `node --check` für jede Skriptdatei, `node werkzeuge/oberflaeche-pruefen.mjs
   --nur-pruefen`, `bash -n` für die Skripte in `werkzeuge/`, die Probe der
   Installationsbefehle (`python3 -I werkzeuge/installationsprobe.py`)
5. Ablauf der Oberfläche mit der Attrappe in Chromium: `python3 tests/oberflaeche/ablauf.py -j 4`
   (Python-Playwright nach `tests/oberflaeche/anforderungen.txt`); einzelne Bereiche mit `--nur`

Mit Phase 1 kommt der Browserablauf gegen den Prüfserver dazu (Chromium und WebKit), mit Phase 2 die
Tresore und der Rundgang über die statische Website (ebenfalls Chromium und WebKit), mit Phase 3 das
Schaufenster: ein Apache-Container mit der erzeugten `.htaccess` (Köpfe, Sperren, keine
Skriptausführung außer dem Briefkasten).

Tests und Probepakete benutzen offene Testschlüssel aus `vertrauen/test/`. Sie gelten nur in Bauten mit
`debug_assertions`, nie in einem ausgelieferten Programm.

**Nutzungsbedingungen mitführen** (Vorgabe des Betreibers vom 19. 11. 2026): Bei jeder neuen oder
geänderten Funktion prüfen, ob `oberflaeche/backend/app/nutzungsbedingungen_text.js` und
`oberflaeche/backend/app/datenschutzhinweise_text.js` sie zutreffend beschreiben, besonders
Datenverarbeitung, Speicherung und Fristen, Zugriffe auf fremde Dienste, Löschen und Wiederherstellen.
Jede Aussage am Code prüfen, nicht am Entwurf. `stand` auf das Datum der Änderung setzen und die Zeile
in `NEUERUNGEN.md` nachführen. Der Betreiber prüft beide Texte vor jeder Fassung. Ein neues `stand`
heißt: Alle fragt Publisher beim nächsten Start erneut nach ihrer Zustimmung. Deshalb
`STAND_RECHTSTEXTE` in `src/werkstatt.rs` (der Test `stand_der_rechtstexte` prüft ihn) und in der
Attrappe (`tests/oberflaeche/attrappe/00-kern.js`) auf das spätere Datum der beiden Texte setzen. Eine
bloße Korrektur der Schreibweise ändert `stand` nicht.

**Anrede mitführen** (seit 8. 12. 2026): Die Oberfläche duzt in `texte(…)`; wer „Sie“ wählt, bekommt
die Höflichkeitsform aus `oberflaeche/backend/app/anrede_sie.js` (`P.texteFoermlich`, je vollem
Schlüssel, für de, fr und es; die Hilfe als `P.hilfeCmsFoermlich`). Wer einen Text mit Anrede (du,
dich, dein; tu, te, ton; tú, te, tu; auch nur in der Verbform wie „Glisse“ oder „Arrastra“) anlegt
oder ändert, legt die Höflichkeitsform im selben Commit an oder passt sie an (Sie, Ihnen, Ihr; vous,
votre; usted, su). Englisch hat keine. Der Ablauf `anrede_100`
(`tests/oberflaeche/ablauf_bereiche/einstellungen.py`) prüft, dass `P.anredeLuecken()` leer ist (kein
veralteter Schlüssel, kein Text mit Pronomen der vertrauten Anrede ohne Höflichkeitsform; Verbformen
ohne Pronomen findet sie nicht), die Hilfe in beiden Formen dieselbe Gestalt hat und Einstellungen und
Hilfe in der Höflichkeitsform nicht duzen. Rechtstexte und Meldungen des Kerns bleiben vorerst in der Du-Form.

## Releases

- `main` ist geschützt. Änderungen kommen nur per Pull Request; die Pflichtprüfungen müssen grün sein,
  der Zweig aktuell, Diskussionen geklärt. Force-Push und Löschen sind verboten.
- **Dauerhafte Freigabe des Betreibers:** Für jedes Release legt der Agent ohne weitere Rückfrage einen
  Pull Request vom Integrationszweig (`fassung-<x>`) nach `main` an und merged ihn selbst, sobald alle
  Pflichtprüfungen grün sind, mit einem Merge-Commit (kein Squash, kein Rebase). Ist eine Prüfung rot,
  wird nicht gemergt.
- Steigt die Versionsnummer auf `main`, baut, prüft, signiert und veröffentlicht GitHub die Fassung von
  selbst (`veroeffentlichen.yml`, docs/UPDATES.md › Eine neue Fassung; Entscheidung des Betreibers vom
  29. 12. 2026). Es braucht einen Abschnitt `## <fassung>` in `NEUERUNGEN.md`. Solange das Repository privat
  ist, bleibt es beim Entwurf. Ist es öffentlich, erreicht ein Merge mit neuer Nummer sofort alle Nutzer.
- Die Nummer steht an fünf Stellen; `python3 -I werkzeuge/fassung.py setzen <fassung>` oder der Knopf
  „Neue Fassung“ unter Actions ändert alle. Was noch keine Nummer hat, sammelt `NEUERUNGEN.md` unter
  `## Nächste Fassung`.
- Branch-Schutz und andere Einstellungen auf GitHub ändert der Agent nicht. Er empfiehlt Änderungen
  nur, der Betreiber entscheidet.

- **Lizenz:** Publisher ist Open Source unter der GPL-3.0-only (Entscheidung des Betreibers vom 30. 12.
  2026). `LICENSE` bleibt der unveränderte Originaltext, damit GitHub die Lizenz erkennt. Oberfläche,
  Bedingungen und Dokumente schränken die Nutzung nicht ein; das widerspräche der GPL.
- **Beiträge von außen** nimmt Publisher nur nach Absprache an, unter derselben Lizenz (GPL-3.0-only).

## Stil

- Kommentare erklären das Warum, nicht das Was.
- Die Gestaltung der Oberfläche folgt dem Designsystem `docs/design/Publisher_UI_Designsystem.css`.
  Layout, Navigation und Bausteine beschreibt `docs/OBERFLAECHE.md`; sie wird mit jeder Änderung der
  Oberfläche nachgeführt. Die Themes der Website sind davon unabhängig.
- Die Website hat eine Sprache (docs/VEREINFACHUNG.md, V6); die Oberfläche gibt es auf Deutsch,
  Englisch, Französisch und Spanisch.
- **Ergebnisse verständlich** (Akzeptanzkriterium des Betreibers vom 20. 11. 2026): Jedes Ergebnis, das
  die Oberfläche zeigt (Prüfungen, Abgleich, Fehler), ist ganz einfach formuliert: was geschah, was es
  bedeutet, was man tun kann. Kurze Sätze, kein Fachwort ohne Erklärung.
