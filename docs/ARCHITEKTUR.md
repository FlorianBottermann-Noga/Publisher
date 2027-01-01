# Architektur von Publisher (Fassung 1.0.0, im Umbau)

Stand 4. 12. 2026, nach Phase 1 des Umbaus. Den Plan beschreibt [UMBAU.md](UMBAU.md), was Publisher
verspricht und wie es sich schützt, beschreibt [SICHERHEIT.md](SICHERHEIT.md). Dieses Dokument sagt,
wie das Programm heute gebaut ist. Wo es vom Code abweicht, gilt der Code, und dieses Dokument wird
nachgezogen. Die Fassungen bis 0.29 (Server mit Docker, PostgreSQL, Konten, KI) beschreibt die
frühere Fassung dieses Dokuments im früheren, privaten Repository. Verweisen ältere Abschnitte anderer
Dokumente auf einen Absatz, der hier fehlt (etwa „Bilder und Blöcke“ oder „wissen“), meinen sie
jene Fassung; die gültigen Formen der Daten stehen in den Kopfkommentaren der Module.

## Drei Teile

| Teil | Was | Stand |
|---|---|---|
| **Werkstatt** | das Programm auf dem Rechner des Betreibers: Texte, Bibliothek, Entwurf der Website, Sicherungen; kein offener Port | Phase 1 |
| **Schaufenster** | der Web-Ordner beim Hoster oder Cloudflare Pages, nur fertige Dateien | Dateien ab Phase 2, Hochladen per SFTP ab Phase 3 |
| **Briefkasten** | ein PHP-Skript für das Kontaktformular: nimmt an, verschlüsselt, legt ab; die Werkstatt holt ab | ab Phase 3 |

Bis Phase 2 steht, zeigt die Werkstatt den veröffentlichten Stand nur bei sich selbst
(Rückfallroute, siehe „Router“).

## Werkstatt

**Programmfenster** (`werkstatt/`, Tauri 2): ein Fenster mit der Web-Engine des Systems (WebView2,
WKWebView, WebKitGTK). Die Oberfläche spricht mit dem Kern über ein eigenes Protokoll des Fensters,
nicht über das Netz: unter Windows `http://werkstatt.localhost/`, unter macOS und Linux
`werkstatt://localhost/`. Jede Anfrage geht direkt in den Router des Kerns
(`tower::ServiceExt::oneshot`). Es gibt keinen Port, den ein anderes Programm erreichen könnte.
WebView2 startet ohne Netz im Hintergrund (`WEBVIEW2_SCHALTER` in `werkstatt/src/main.rs`:
`--disable-background-networking` und Verwandte); sonst fragt es bei Microsoft nach Komponenten
und bindet dafür UDP an alle Adressen, was die Paketprobe als offenen Anschluss meldet.

- Die Brücke von Tauri bleibt ungenutzt: keine eigenen Befehle, keine Fähigkeiten (der Ordner
  `capabilities/` fehlt mit Absicht). Die Seite im Fenster kann nichts am System aufrufen.
- Das Fenster verlässt die eigene Adresse nie (`im_hauptfenster` und `zurueck_zur_oberflaeche` in
  `werkstatt/src/main.rs`; unter macOS und Linux darf ein Rahmen darin die Vorschau laden,
  SICHERHEIT 10).
- Was eine Website zeigt, kommt über ein zweites Protokoll in eigener Herkunft (`src/herkunft.rs`,
  SICHERHEIT 10): `http://vorschau.localhost/` unter Windows, sonst `vorschau://localhost/`. Der
  Router dort (`werkstatt::vorschau_app`) kennt nur GET und HEAD: den Entwurf unter `/_entwurf/…`,
  gezeichnet wie beim Bau (`website::vorschau`, `ausgabe::dokument_unter`), sonst die erzeugte
  Website (`statik::vorschau`). Die Oberfläche zeigt die Vorschau in einem
  Rahmen (`sandbox`, `referrerpolicy="no-referrer"`); ein neues Fenster gibt es nur für die
  Vorschau, höchstens eines (Kennung `vorschau`), und es verlässt sie nie.
- Die CSP der Oberfläche setzt der Kern an jede Antwort (`web::CSP_OBERFLAECHE`, dazu die Vorschau in
  `frame-src` über `Herkunft::csp_oberflaeche`): nur eigene Quellen, kein `eval`, Trusted Types
  ohne Richtlinie, als Rahmen nur die eigene Herkunft und die Vorschau. `werkstatt/tauri.conf.json`
  setzt keine CSP (Tauri wendet sie nur auf eigene Dateien an, die es hier nicht gibt), nur
  `freezePrototype`.
- `bedienen` reicht jede Anfrage an den Router des Protokolls. Vorher weist es ab, was der Kern
  ohnehin ablehnte: eine Anfrage über `web::KOERPER_GRENZE` (413) und eine ändernde Anfrage an die
  Werkstatt, die nicht von der eigenen Oberfläche kommt (`web::von_der_oberflaeche`, 403). Eine
  Antwort über `web::ANTWORT_GRENZE` (256 MiB) gibt es nicht weiter, weil die Web-Engine sie ganz im
  Speicher hielte. Deshalb speichert der Kern eine Sicherung über den Dialog „Speichern unter“ der
  Hülle (`Huelle::speichern_unter`, `werkstatt_sicherung_speichern`) statt als Download, ebenso das
  Paket der Website (`werkstatt_website_herunterladen`, `statik::paket`).
- Vor allem anderen entfernt `main` die Umgebungsvariablen, mit denen ein anderes Programm die
  Web-Engine fernsteuern könnte (`fremde_steuerung_entfernen`, SICHERHEIT 10). Beide Fenster haben
  die Ausfüllhilfe der Web-Engine aus.
- Beim Beenden schließt die Werkstatt alle Websites: Hintergrundaufgaben halten an, die
  Datenbanken schreiben ihr Journal zurück, die Sperre der Werkstatt wird frei.
- Läuft Publisher schon (die Sperre `werkstatt.sperre` hält ein anderer Prozess), klopft der
  zweite Start an: Er legt die leere Datei `werkstatt.zeigen` (`werkstatt::ZEIGEN`) in die Wurzel
  und wartet höchstens drei Sekunden. Das laufende Publisher sieht alle 400 ms nach, entfernt die
  Datei und holt sein Fenster nach vorn, auch aus dem Hintergrund; der zweite Start endet dann
  still. Antwortet niemand, zeigt sein Fenster nur einen Satz dazu (`werkstatt::laeuft_schon_app`)
  und öffnet keine Website. Die Datei trägt nichts; wer sie anlegen kann, kann das Fenster nur nach
  vorn holen.
- **Dokumente vom System** (`src/dokumente/oeffnen.rs`): Das .deb und das .rpm melden Publisher als
  Programm für `.docx`, `.docm`, `.dotx`, `.doc`, `.odt`, `.ott` und `.rtf` an
  (`werkstatt/tauri.linux.conf.json`; im Starter `MimeType` und `Exec=publisher %F`). Zum Standard macht
  es nur der Betreiber. Das System nennt die Dokumente im Aufruf; `main` merkt sie beim Kern vor
  (`Werkstatt::dokumente_vormerken`, höchstens 50). Läuft Publisher schon, legt der zweite Start die Pfade
  in `werkstatt.dokumente-<zeit>-<prozess>` in die Wurzel, bevor er anklopft, und das laufende liest und
  entfernt die Datei, sobald es das Anklopfen sieht. Holt sie niemand, entfernt der zweite Start sie
  wieder; was älter als eine Minute ist, öffnet Publisher nicht mehr. Die Hülle meldet der Oberfläche nur
  mit einem festen Ereignis, dass etwas wartet (`publisher-dokumente`); beim Start und bei jeder Rückkehr
  ins Fenster sagt es `werkstatt_stand`. Geöffnet wird, sobald eine Website offen ist.
- Nach dem Öffnen meldet sich das Fenster beim Kern als Hülle an (`src/huelle.rs`,
  `Werkstatt::huelle_setzen`). Der Kern kann damit nur wenig: Publisher geordnet beenden
  (`AppHandle::exit`), nachdem er unter Windows das geprüfte Installationsprogramm eines Updates
  gestartet hat, unter Linux nach dem Installieren neu starten (`neu_starten`), und den Dialog des Systems zeigen lassen, für einen Ordner (`ordner_waehlen`),
  eine Datei mit einer von mehreren Endungen (`datei_waehlen`), mehrere Dateien für die Bibliothek
  (`dateien_waehlen`) oder einen Ort zum Speichern (`speichern_unter`), alle mit der Crate `rfd`
  (unter Linux GTK3, das Tauri ohnehin mitbringt), unter Windows ein Geheimnis so in die
  Zwischenablage legen, dass der Verlauf der Zwischenablage es nicht behält (`geheim_kopieren`), und
  die geprüfte Adresse der Website im Browser des Systems öffnen (`im_browser_oeffnen`). Die Seite im
  Fenster kann den Dialog nicht selbst öffnen; sie bittet den Kern darum (etwa `werkstatt_waehlen`,
  `werkstatt_sicherung_speichern`, `werkstatt_bibliothek_hinzufuegen`, `werkstatt_dokument_oeffnen`,
  `werkstatt_text_speichern_als`), und der nimmt nur, was der Betreiber gewählt hat. Ohne Hülle
  (Prüfserver, Tests) gibt es keinen Dialog, und die Oberfläche zeigt ein Feld für den Pfad oder
  einen Link zum Herunterladen.
  Schließlich erfährt die Hülle jede neue Sprache der Oberfläche (`sprache_geaendert`) für das Menü
  im Infobereich.
- **Im Hintergrund weiterlaufen** (UMBAU 12.4, Schritt 6): Das Fenster legt ein Symbol in den
  Infobereich (Windows), die Menüleiste (macOS) oder als Anzeige (Linux; Tauri `tray-icon`) mit
  „Publisher öffnen“ und „Publisher beenden“; ein Klick holt das Fenster zurück. Gelingt das, meldet
  es dem Kern `infobereich_setzen(true)`. Ist dazu `hintergrund` in `werkstatt.json` an
  (`werkstatt_hintergrund_setzen`), versteckt Schließen das Hauptfenster nur
  (`Werkstatt::im_hintergrund`), und alle Websites bleiben im
  Betrieb. „Publisher beenden“ endet über `RunEvent::Exit` wie das Schließen. Unter Linux lädt das
  Symbol `libayatana-appindicator3` erst zur Laufzeit (das .deb setzt sie voraus, das .rpm empfiehlt
  sie); fehlt sie, gibt es kein Symbol, und Schließen beendet Publisher.

- **Vor dem Schließen fragen** (ab 1.4.0): `WindowEvent::CloseRequested` und „Publisher beenden“ schließen
  nicht mehr selbst. Die Hülle hält an und schickt der Oberfläche das Ereignis `publisher-schliessen`
  (ein fester Satz, `vor_dem_ende`); die antwortet mit `werkstatt_schliessen {antwort}`: `angekommen`
  sofort, `fragt`, sobald „Änderungen speichern?“ steht (die Hülle holt dann das Fenster nach vorn), am
  Ende `ja` oder `nein`. Ohne offene Frage bewirkt keine Antwort etwas. Meldet sich die Oberfläche fünf
  Sekunden lang nicht (abgestürzt, hängt), schließt Publisher ohne Frage; was sie zuletzt sicherte,
  bleibt. Nicht gefragt wird, wo das System das Programm selbst beendet: beim Abmelden und unter macOS mit
  Cmd+Q. Auch dort ist gesichert, was bis etwa 1,5 s vorher geschrieben war.

**Kern** (`src/`, Bibliothek `publisher`): derselbe axum-Router wie bis 0.29, ohne Netz.
`src/lib.rs` nennt die Module; jedes beschreibt sich im Kopfkommentar.

**Prüfserver** (`src/bin/pruefserver.rs`, nur mit dem Merkmal `pruefserver`, das kein
ausgelieferter Bau setzt): bedient dieselben Router über TCP, ausschließlich auf 127.0.0.1, für die
Browsertests (`publisher-pruefserver <ordner> [port] [--webspace <ordner>]`): die Werkstatt auf
`port`, die Vorschau auf `port + 1`. Beginnt der Ordner leer, beginnt die Oberfläche mit der
Einrichtung. Mit `--webspace` bringt er einen Webspace wie bei einem Hoster mit: den SFTP-Server und
den Webserver der Tests (`tests/gemeinsam/sftp.rs`, `http.rs`, derselbe Code) auf 127.0.0.1,
`briefkasten.php` an `php -S`, ein Zertifikat einer Test-CA, der nur die Selbstprüfung dieses
Prozesses vertraut. `<ordner>/zugang.json` nennt Ports, Benutzer, ein erfundenes Passwort und den
Fingerabdruck; mit dem Passwort trägt die Werkstatt ihren Schlüssel in `.ssh/authorized_keys` ein.

## Ordner

Die Wurzel liegt im lokalen Programmdatenordner des Systems: `%LOCALAPPDATA%\Publisher\` unter
Windows (nicht im abgeglichenen `%APPDATA%`, eine geöffnete SQLite-Datei verträgt keinen Abgleich,
UMBAU.md E20), `~/Library/Application Support/Publisher/` unter macOS,
`~/.local/share/publisher/` unter Linux.

```
<wurzel>/
  werkstatt.json                 Format, Sprache und Anrede der Oberfläche, Name der Person
                                 (freiwillig), Zustimmung zu den Rechtstexten (Stand und Zeit),
                                 Ordner für die Daten (nur, wenn gewählt), zuletzt geöffnete
                                 Website, öffentlicher Empfänger des Wiederherstellungsschlüssels,
                                 Ordner für Sicherungen, Updates (nur von Hand, eigene
                                 Quelle), „Im Hintergrund weiterlaufen“ und, sobald nötig, die UUID der Werkstatt; kein
                                 Geheimnis
  werkstatt.sperre               leer; trägt die Sperre gegen einen zweiten Start
  updates.json                   letzte Prüfung der Updates und das geladene Paket (docs/UPDATES.md)
  updates/                       das neueste geladene und geprüfte Paket, sonst nichts
  websites/<kennung>/            je Website ein Ordner
    werkstatt.sqlite             Inhalte, Entwurf, Veröffentlichungen, Einstellungen, Protokoll
                                 (dazu -wal und -shm, solange sie offen ist)
    dateien/<sha256>             Originale der Bibliothek, privat
    oeffentlich/<sha256>         Bilder ohne Metadaten, nur was die aktuelle Veröffentlichung
                                 zeigt
    ausgabe/                     die statische Website (UMBAU 12.2): aktuell zeigt auf
                                 <nummer>-<sha8>/ mit web/ und publisher/stand.json (nicht in der
                                 Sicherung, entsteht aus der Datenbank neu)
    sicherungen/<id>.age         verschlüsselte Sicherungen, daneben <id>.json mit den Eckdaten
                                 (ohne gewählten Ordner für Sicherungen, und vor einem riskanten
                                 Schritt, wenn der gewählte nicht erreichbar ist)
  entfernt/<kennung>-<zeitpunkt>/  entfernte Websites; Publisher löscht keine Website

<ordner für die daten>/          nur, wenn die Einrichtung einen gewählt hat; dann liegen
  werkstatt.sperre               websites/ und entfernt/ hier statt in der Wurzel, mit eigener
  websites/…                     Sperre
  entfernt/…

<ordner für sicherungen>/<kennung>/<id>.age   wenn der Betreiber einen gewählt hat (außerhalb der
                                              Wurzel, für alle Websites; docs/SICHERUNG.md)
```

**Ordner für die Daten.** Ohne eigene Wahl liegen `websites/` und `entfernt/` in der Wurzel
(UMBAU.md E20). Einen anderen Ordner wählt der Betreiber nur in der Einrichtung, solange es weder
Website noch Schlüssel gibt (`werkstatt_grundeinrichtung`, `werkstatt_stand.datenordnerWaehlbar`).
`werkstatt.json` bleibt in der Wurzel und nennt ihn (`datenordner`). Der Kern prüft ihn
(`datenordner_pruefen`): vollständiger Pfad, kein Ordner eines Cloud-Dienstes, kein Netzlaufwerk,
außerhalb der Wurzel, leer oder schon ein Ordner für die Daten (SICHERHEIT.md 10). Er gibt ihn nur
dem eigenen Benutzer frei (`rechte::gewaehlter_ordner`) und hält darin eine eigene Sperre
`werkstatt.sperre`, solange die Werkstatt läuft: Ein zweites Publisher mit anderer Wurzel bekommt
den Ordner nicht (409 `datenordner_belegt`). Fehlt der Ordner beim Start, etwa weil ein Laufwerk
nicht angeschlossen ist, legt die Werkstatt ihn nicht neu an. Sie zeigt dann keine Website, die
Liste nennt den fehlenden Ordner (`datenordnerErreichbar`), und Anlegen oder Wiederherstellen
antwortet mit 409 `datenordner_fehlt`.

**Kennungen.** Die Kennung eines Website-Ordners entsteht beim Anlegen einmal aus dem Namen
(Kleinbuchstaben, Ziffern, Bindestrich, Umlaute umschrieben, höchstens 40 Zeichen, bei Gleichheit
mit Zähler) und ändert sich nie; Umbenennen ändert nur den Namen in der Datenbank. Kein Pfad kommt
aus einer Eingabe der Oberfläche: Sie nennt nur Kennungen, und jede wird mit den Ordnern verglichen,
die die Werkstatt selbst gefunden hat (`Werkstatt::kennungen`). Daneben hat jede Website eine feste
UUID (Einstellung `werkstatt.website`), die auch eine Wiederherstellung unter anderem Ordnernamen
übersteht; sie benennt die Einträge der Website im Schlüsselbund.

## Werkstatt und Websites

`src/werkstatt.rs`. Die Werkstatt kennt alle Websites im Ordner für die Daten und hält jede im
Betrieb, solange sie läuft (UMBAU 12.4): ihr `Zustand` (Ordner, Datenbank, `src/zustand.rs`), ihr
Router und ihre Hintergrundaufgaben. Die Oberfläche zeigt eine davon, die geöffnete; Wechseln
ändert nur, welche. Eine Website, die sich nicht öffnen lässt, steht mit ihrem Fehler in der Liste.
Eine Werkstatt gehört einem Prozess: Solange sie läuft, hält sie eine Dateisperre des Systems auf
`werkstatt.sperre` in ihrer Wurzel (und in einem gewählten Ordner für die Daten); ein zweiter
Start endet mit `werkstatt_laeuft`. Die Datei bleibt leer; unter Windows lässt sie sich, solange
Publisher läuft, auch nicht lesen.

- **Einrichtung** in zwei Schritten (UMBAU.md E24 bis E26). Schritt 1
  (`werkstatt_grundeinrichtung`): Name (freiwillig), Anrede, Ordner für die Daten und die
  Zustimmung zu den Rechtstexten; `werkstatt.json` hält die Zustimmung mit Stand und Zeit fest
  (`zustimmung`). Schritt 2 (`werkstatt_einrichten`): erzeugt den Wiederherstellungsschlüssel und
  legt still die erste Website an, benannt nach der Person, ohne Namen „Meine Website“
  (`erste_website`); Adresse, Theme und Webspace kommen später in der App. Die Antwort enthält den
  Schlüssel genau einmal; die Werkstatt speichert nur den öffentlichen Empfänger. Lagen im gewählten
  Ordner schon Websites mit ihrem Schlüssel, gilt dieser, und es gibt keinen neuen
  (`uebernommen`). Ohne Zustimmung zum geltenden Stand (`STAND_RECHTSTEXTE`, das spätere `stand`
  von `nutzungsbedingungen_text.js` und `datenschutzhinweise_text.js`) richtet sich die Werkstatt
  nicht ein, auch nicht durch eine Wiederherstellung (409 `zustimmung_fehlt`). Ändert ein Update
  den Stand, fragt die Oberfläche beim nächsten Start erneut.
- **Anlegen** (`werkstatt_website_anlegen`): neuer Ordner mit Datenbank; der Empfänger der Werkstatt
  gilt sofort für ihre Sicherungen.
- **Wechseln** (`werkstatt_website_oeffnen`): Die Werkstatt öffnet die neue Website ganz (Datenbank,
  Migrationen, Empfänger, Hintergrund), bevor sie umschaltet. Schlägt das fehl, bleibt die bisherige
  offen. Danach endet der Hintergrund der alten Website, ihre Datenbank schließt, sobald laufende
  Anfragen fertig sind. Die Oberfläche lädt nach dem Wechsel neu.
- **Entfernen** (`werkstatt_website_entfernen`): verschiebt den Ordner nach `entfernt/` und nennt den
  Ort. Die geöffnete Website lässt sich nicht entfernen.
- **Ein Schlüssel je Werkstatt** (`werkstatt_schluessel_erneuern`): Jede Website verschlüsselt ihre
  Sicherungen für denselben Empfänger. Ein neuer Schlüssel gilt sofort für die geöffnete Website und
  für jede andere, sobald sie geöffnet wird; ältere Sicherungen bleiben mit dem alten lesbar.
- **Sicherungen** ([SICHERUNG.md](SICHERUNG.md)): Den Ordner für Sicherungen aller Websites
  (`werkstatt_sicherungsordner_setzen`) hält die Werkstatt in `werkstatt.json` und gibt ihn jeder
  Website über einen geteilten Griff in ihrer `Konfig` (`konfig::Sicherungsordner`).
  **Zurücksetzen** (`werkstatt_website_zuruecksetzen`, `Werkstatt::zuruecksetzen`): Fingerabdruck
  prüfen, den jetzigen Stand sichern (`vor_schritt`), auspacken, die Website schließen (Hochladen,
  Abgleich, Abholen und Sicherung abwarten), Datenbank und Dateien ersetzen
  (`sicherung::einsetzen`, mit Rückweg), Schlüssel in den Schlüsselbund, wieder öffnen.
  **Aus einer Datei** (`werkstatt_website_wiederherstellen`, `Werkstatt::wiederherstellen`): eine
  neue Website mit UUID und Schlüsseln der gesicherten (`aus_sicherung_anlegen`); eine noch nicht
  eingerichtete Werkstatt übernimmt dabei den öffentlichen Teil des Schlüssels.
  **Vom Webspace** (`src/werkstatt/vom_webspace.rs`, Befehle `werkstatt_webspace_*`): ein Vorgang
  im Arbeitsspeicher (höchstens einer, 30 Minuten ab Beginn, danach verworfen) führt durch
  Verbinden, Host-Schlüssel, Anmeldung und Web-Ordner wie die Einrichtung des Webspace (mit
  Passwort trägt `webspace::schluessel_mitbringen` einen Schlüssel ein), sucht `publisher/` in den
  Orten von `pruefung::kandidaten`, nur mit Merkzeichen (`webspace::publisher_finden`), lädt die gewählte
  Notfallsicherung mit `Sftp::herunterladen` (Grenze, neue Datei, keine Verknüpfungen) und setzt sie
  mit `aus_sicherung_anlegen` ein; dessen `Uebernahme` ersetzt die gesicherte Anmeldung durch die
  des Vorgangs (`webspace::uebernehmen`). Der Wiederherstellungsschlüssel, das Passwort und der
  SSH-Schlüssel des Vorgangs leben nur als `Zeroizing` im Arbeitsspeicher.
- **Sprache der Oberfläche** (`werkstatt_sprache_setzen`), **Anrede und Name**
  (`werkstatt_profil_setzen`) gehören der Werkstatt; die Sprache einer Website bleibt bei der
  Website.
- **Updates** (`src/updates.rs`, [UPDATES.md](UPDATES.md)) gehören der Werkstatt. Ab Werk kommen
  sie von den Releases auf GitHub; eine eigene Quelle steht in `werkstatt.json`, ihr Passwort im Schlüsselbund unter der UUID der Werkstatt, die Prüfung kurz nach
  dem Start und dann täglich (eine Aufgabe der Werkstatt, nicht einer Website), Laden und
  Installieren mit einem Klick (`updates_…`), unter Linux über `pkexec` (`src/updates/linux.rs`). Geprüft wird ein Manifest mit Ed25519-Signatur gegen den
  eingebauten Schlüssel; nur eine neuere Fassung gilt.

## Router und Schnittstelle

```
Fenster (eigenes Protokoll) ─▶ werkstatt::app ─┬─ /api/werkstatt    Befehle der Werkstatt
                                               ├─ /admin/…          Oberfläche (auch ohne Website)
                                               └─ alles andere ─▶ web::app der geöffneten Website
                                                                  ├─ /api/befehl   Fachbefehle
                                                                  ├─ /api/…        Hochladen, Herunterladen
                                                                  ├─ /gesund       Fassung, Schemastand
                                                                  └─ sonst         veröffentlichter Stand
```

- **Befehle.** `POST /api/befehl {name, argumente}` für die geöffnete Website, `POST /api/werkstatt`
  für die Werkstatt. Jeder Befehl steht im Verzeichnis `BEFEHLE` seines Bereichs, mit der Angabe, ob
  er etwas ändert; ein Name, der in keinem Verzeichnis steht, wird nie ausgeführt (404
  `unbekannt`). Alle Befehle, Routen und Fehlercodes: [BEFEHLE.md](BEFEHLE.md); ein Test hält die
  Liste und den Code gleich.
- **`X-Publisher-Api`.** Jede Anfrage an `/api/…` und `/admin/…`, die nicht GET oder HEAD ist,
  braucht diesen Kopf, sonst 403 `verboten`, bevor der Körper gelesen wird. Ein fremdes Formular
  oder eine eingebettete Seite kann ihn nicht setzen.
- **`X-Publisher-Website`.** Die Oberfläche nennt bei jedem Fachbefehl und jedem Hochladen die
  Kennung der Website, für die sie geladen wurde. Ist eine andere oder keine offen, antwortet der
  Kern mit 409 `andere_website`, ohne die Anfrage weiterzugeben. So erreicht ein Fenster, das vor
  einem Wechsel geladen wurde, nie die neue Website.
- **Ohne Website** antwortet `/api/…` außer `/api/werkstatt` mit 409 `keine_website`; die Oberfläche
  kommt trotzdem und beginnt mit der Einrichtung.
- **Kein Recht, keine Sitzung.** Die Werkstatt ist ein Einzelplatz (UMBAU.md E4). Geschützt ist sie
  durch das Benutzerkonto des Systems; wer das Programm bedient, darf alles.
- **Keine Website in der Werkstatt.** Was keine andere Route bedient, endet mit 404; `/` führt zur
  Oberfläche (`website::routen`). Bis 0.29 lieferte der Server hier die Website aus, mit
  Passwortformularen und Cookies. Ab 1.0.0 gibt es sie nur als erzeugten Ordner (UMBAU.md 12.2),
  und den zeigt die Vorschau in eigener Herkunft. Bilder der Veröffentlichung, Logos und das
  Favicon bekommt die Oberfläche über eigene Adressen unter `/api/website/` (`website::kopien`,
  `rahmen`, `favicon`), nur was die neueste Veröffentlichung nennt.

## Datenhaltung

**SQLite** über sqlx, eine Datei je Website, mitgebaut (`libsqlite3-sys`). Das Schema entsteht aus
`migrationen/` (eingebettet, läuft beim Öffnen); der Schemastand ist die höchste Nummer. Regeln für
SQL stehen im Kopf von `src/db.rs`: Zeitpunkte als TEXT in UTC mit sechs Nachkommastellen,
Kennungen als BLOB mit 16 Bytes, JSON als TEXT, Listen als JSON-Argument mit `json_each`,
schreibende Transaktionen mit `BEGIN IMMEDIATE`. Die Datenbank läuft im WAL-Modus.

**Dateiablage** (`src/medien/ablage.rs`): inhaltsadressiert. Hochgeladenes läuft zuerst in eine
Eingangsdatei, während der SHA-256 mitläuft, und wird erst umbenannt, wenn der Eintrag in der
Datenbank steht. Dateien werden am Inhalt erkannt, nie an der Endung (`medien::erkennen`).
Öffentlich wird nur ein Bild (`medien::fuer_veroeffentlichung`), und Publisher erzeugt keine
Bilder (UMBAU.md E23): Hinaus geht die Datei des Betreibers, aus der `medien::metadaten` nur
Metadaten entfernt, ohne die Bilddaten anzufassen. Dieselbe Prüfung lehnt ab, was über den Grenzen
liegt (aus dem Kopf gelesen, ohne zu dekodieren) oder PHP-Code trägt. Medientyp und Abmessungen
(Ausrichtung eingerechnet) bleiben die des Originals; danach richten sich Dateiname, Medientyp
und `<img>`. `medien_oeffentlich` merkt sich je Original die bereinigte Datei und die Fassung des
Verfahrens (`metadaten::VERFAHREN`); steigt sie, entstehen die Dateien beim nächsten
Veröffentlichen neu. Kleinere Größen gibt es nicht; die Vorschau des Entwurfs zeigt dieselbe
Datei. Die `image`-Bibliothek ist nur noch für Tests da.

**Entwurf und Veröffentlichung** (`src/website.rs`, `src/website/stand.rs`): Der Entwurf ist, was die
Werkstatt bearbeitet. Eine Veröffentlichung ist ein unveränderlicher Stand als JSON, gebildet als
positive Projektion aus dem Entwurf: Er enthält nur, was Besucher sehen dürfen, und nur Ziele, die
er selbst enthält. Die öffentliche Darstellung liest ausschließlich Veröffentlichungen. Texte haben
eine feste Website-Fassung; eine spätere Bearbeitung geht nie ungeprüft online ([TEXTE.md](TEXTE.md)).
Ab Format 6 führt der Stand auch das Favicon (die Datei unter ihrer Prüfsumme in `website_logos`) und
das Kontaktformular, wie Besucher es sehen. Sofort wirken nur noch der Zugriff, der Publisher-Hinweis,
der Wartungsmodus und die Adresse für die Benachrichtigung. Ab Format 7 (Etappe 2c) sind Seiten Texte mit Ort `seite`:
Ihre Blöcke stehen im Format der Texte, ältere Stände hebt `stand::lesen` beim Lesen an, und Kacheln
gibt es nur noch in älteren Ständen.

**Erste Seiten** (`website::standardseiten_anlegen`, ab 1.3.0): Eine neue oder gerade eingeschaltete
Website hat keine Seiten. Die Oberfläche fragt, welche entstehen sollen; die Einstellung
`website.standardseiten` hält fest, dass die Frage beantwortet ist, auch mit „Ohne Seiten beginnen“.
Startseite, Blog, Über mich und Kontakt stehen in der ersten Veröffentlichung. Impressum,
Datenschutzerklärung und Nutzungsbedingungen bleiben Entwurf: Sie enthalten nur den Hinweis, was noch
redaktionell einzufügen ist (`website::angaben::PLATZHALTER`). Ohne Startseite gibt es keine
Veröffentlichung (409 `keine_startseite`).

**Wartungsmodus** (`src/website/wartung.rs`, ab 1.3.0): Der Bau sieht die Veröffentlichung durch
`wartung::anwenden`, das nur die Rechtsseiten lässt; Entwurf und Veröffentlichung ändern sich nicht.
Was dann auf dem Webspace steht, sagt [SICHERHEIT.md](SICHERHEIT.md) › 6.7.

**Geplante Beiträge** (`src/website/geplant.rs`, ab 1.0.0): Ein Text, der noch nie online war, lässt
sich mit „Erscheint am“ vormerken; der Zeitpunkt ist sein `veroeffentlicht_am`. Die Veröffentlichung
enthält ihn wie jeden vorgemerkten Text. Ob er erscheint, entscheidet der Bau mit der Datenbank zu
seiner Bauzeit: Ist der Zeitpunkt noch nicht da, der Text zurückgezogen oder vorher gelöscht,
projiziert `geplant::anwenden` den Stand ohne ihn und ohne alles, was nur er braucht (Bilder,
Kategorien, Menüpunkte). So fehlt er überall: Listen, Archive, Nachbarlinks,
Feed, Sitemap, Suche. Die Kennung der Ausgabe nennt den Plan; ändert er sich (fällig, verschoben,
zurückgezogen), gilt die Ausgabe als veraltet, und die Hintergrundrunde oder der ändernde Befehl baut
neu und lädt hoch. Ohne Plan bleibt die Kennung wie bisher, und die Ausgabe einer Veröffentlichung
ohne geplante Texte ist byte-gleich mit der früheren. Was der Bau zum ersten Mal zeigt, vermerkt er
(`website_erstmals_online`); ab dann steht das Datum fest.

**Protokoll** (`src/protokoll.rs`): Jeder ändernde Befehl, jedes Hochladen und was das Programm von
selbst tut (Papierkorb leeren, geplante Sicherung, Abgleich des Webspace, ein geplanter Beitrag ist erschienen), mit Zeit, Name, Ergebnis und der Kennung des
Objekts, nie mit Inhalten. Die Einträge bilden eine Kette (SHA-256 des Vorgängers); Ändern verbietet
die Datenbank, Löschen darf nur die Aufbewahrung am Anfang der Kette. `protokoll_pruefen` und die
Diagnose finden einen Bruch.

**Was über Personen gespeichert wird**: [DATENSCHUTZ.md](DATENSCHUTZ.md). Keine Konten, keine
Sitzungen, keine IP-Adressen.

## Sicherungen und Schlüssel

**Sicherung** (`src/betrieb/sicherung.rs`, [SICHERUNG.md](SICHERUNG.md)): eine age-Datei
(X25519) mit einem tar.gz im Format 4: `schluessel.json` (die Einträge der Website aus dem
Schlüsselbund, deren Namen die Datenbank kennt, in Base64; nie der Wiederherstellungsschlüssel; im
Speicher nur als `Zeroizing`), Schnappschuss der Datenbank (`VACUUM INTO`, stimmig auch während der
WAL-Modus weiterarbeitet), die Dateien der Website ohne Ausgabe und Zwischenspeicher, am Ende das
Manifest (mit Ordnername, UUID der Website und einem Inhaltsverzeichnis aller Einträge davor) und
seine Ed25519-Signatur. Den Schlüssel dazu leitet Publisher mit HKDF aus dem
Wiederherstellungsschlüssel ab; zurückgespielt wird nur, was gültig signiert ist. Frühere Formate
(ohne Signatur) sind nicht lesbar. Publisher kennt
nur den öffentlichen Empfänger; lesbar ist eine Sicherung nur mit dem Wiederherstellungsschlüssel,
auch ohne Publisher (`age -d`). Neben jeder Sicherung liegt der Fingerabdruck des Empfängers, damit
ein still gewechselter Schlüssel auffällt. Verknüpfungen im Ordner werden beim Sichern und
Auspacken übergangen, nie verfolgt. Wohin eine Sicherung kommt und woraus die Liste stammt, sagt
`sicherung::Orte` (eigener Ordner der Website, gewählter Ordner). Die Notfallsicherung
(`sicherung::notfall_anlegen`, Art `notfall`) entsteht ohne Eckdaten in einem Arbeitsordner und,
wenn gewünscht, ohne die Originale; `schaufenster::notfall` lädt sie nach
`publisher/sicherung/` (Ordner 0700, Datei 0600) und hält dort die neuesten drei. Ihre Läufe
stehen in der Tabelle `notfallsicherungen` (Migration `0005`). Geplant wird nach Ablauf des
Rhythmus seit der letzten gelungenen geplanten Sicherung (`faellig`); die Aufbewahrung
(`zu_loeschen`) hält die neuesten N, je Kalendermonat der letzten zwölf die neueste und drei vor
riskanten Schritten. Bevor eine neue Fassung eine bestehende Datenbank migriert, sichert
`Zustand::oeffnen` sie (`vor_schritt`); scheitert das, bleibt die Website zu.

**Wiederherstellungsschlüssel**: einer je Werkstatt (siehe oben). Die Oberfläche zeigt ihn einmal,
mit Druckansicht, und fragt, ob er notiert ist; gespeichert wird er nirgends, auch nicht im
Browser-Speicher.

**Schlüsselbund** (`src/schluesselbund.rs`): Geheimnisse, die die Werkstatt selbst braucht
(Standschlüssel ab Phase 2; ab Phase 3 Briefkasten- und SSH-Schlüssel und ein gemerktes Passwort für
SFTP), liegen nur im
Schlüsselbund des Systems, nie in einer Datei der Werkstatt. keyring-core mit dem Speicher je
System: Anmeldeinformationsverwaltung (Windows), Schlüsselbund der Anmeldung (macOS), Secret
Service über D-Bus in reinem Rust (Linux). Dienst „SlowAutomatics Publisher“, Konto
`<UUID der Website>/<name>`; die UUID übersteht eine Wiederherstellung unter anderem Ordnernamen.
Was der ganzen Werkstatt gehört (das Passwort der Update-Quelle), liegt unter der UUID der
Werkstatt (`id` in `werkstatt.json`, beim ersten Bedarf einmal erzeugt).
Die Werkstatt gibt den Schlüsselbund jeder Website mit ihrer `Konfig`; Tests und der Prüfserver
nehmen einen Speicher im Arbeitsspeicher, der das System nie erreicht. Jeder Zugriff läuft
blockierend in `spawn_blocking` mit 30 s Frist, Geheimnisse als `Zeroizing`, Fehler des Speichers
nur im Programmprotokoll und nie mit dem Inhalt eines Eintrags. Den Speicher des Systems legt die
Werkstatt erst beim ersten Zugriff an und versucht es nach einem Fehlschlag wieder (unter Linux kann
der Dienst nach dem Programm starten).

## Hintergrund und Diagnose

`src/betrieb.rs`. Für jede Website im Betrieb zweigt die Werkstatt Hintergrundaufgaben ab und
bricht sie ab, wenn die Website den Betrieb verlässt (Entfernen, Beenden). Alle fünf Minuten läuft eine Runde: Texte nach ihrer Frist im
Papierkorb endgültig löschen, alte Veröffentlichungen und die öffentliche Ablage aufräumen
(`website::aufraeumen`), die Website neu bauen und hochladen, wenn ein geplanter Beitrag fällig
ist (`website::geplant::nachziehen_wenn_noetig`; lief Publisher zum Zeitpunkt nicht, in der ersten
Runde nach dem Start), das Protokoll nach der Aufbewahrung kürzen, eine fällige geplante
Sicherung anlegen (nach einem Fehlschlag frühestens eine Stunde später) und alte Sicherungen nach
der Aufbewahrung entfernen, Briefe abholen und den
Webspace abgleichen (`schaufenster::abgleich::wenn_faellig`: in der ersten Runde nach dem Start,
danach alle sechs Stunden). Die Notfallsicherung hängt nicht an der Runde, sondern am Hochladen
(`schaufenster::notfall::nach_hochladen`, nach Selbstprüfung und Abgleich, höchstens einmal in 24
Stunden).

Die **Diagnose** (`diagnose`) sagt in einfachen Sätzen, was auf diesem Rechner über die Website wahr
ist und was zu tun ist: Datenbank (`PRAGMA quick_check`), Schemastand, ob der Ordner beschreibbar
ist, ob der Schlüsselbund erreichbar ist (Probe: einen Eintrag mit Zufallswert schreiben, lesen,
vergleichen, entfernen; bis Phase 2 dort Schlüssel ablegt, ist ein Fehlschlag nur eine Warnung),
Ordner für Sicherungen (gelb ohne Wahl, rot, wenn er fehlt), Stand der Sicherung mit
Fingerabdruck, Kette des Protokolls. Einzelheiten zu Fehlern stehen im
Programmprotokoll, nicht in der Antwort.

## Bereiche des Kerns

Jeder Bereich hat sein Verzeichnis `BEFEHLE`; die Formen der Daten stehen in den Kopfkommentaren
der Module.

| Bereich | Module | Inhalt |
|---|---|---|
| Werkstatt | `werkstatt` mit `vom_webspace`, `huelle`, `updates` | Websites anlegen, öffnen, entfernen, zurücksetzen und aus einer Sicherung wiederherstellen, aus einer Datei oder vom Webspace; Einrichtung, Schlüssel, Sprache der Oberfläche, Ordner für Sicherungen, Dialog des Systems über die Hülle; Updates mit signiertem Manifest |
| Texte | `inhalte` mit `texte`, `bloecke`, `inline`, `verlauf`, `papierkorb`, `taxonomie`, `beitragsschutz`, `oeffentlich` | Manuskripte aus Blöcken, Revisionen, Kategorien, Papierkorb, Passwortschutz eines Beitrags |
| Bibliothek | `medien` mit `ablage`, `erkennen`, `metadaten`, `ordner`, `routen` | Hochladen, Ordner, Download, Bilder ohne Metadaten für Website und Oberfläche (Publisher erzeugt keine Bilder, UMBAU E23) |
| Website | `website` mit `stand`, `aufbau`, `menue`, `rahmen`, `spalten`, `ziele`, `sozial`, `themes`, `bausteine`, `umzug`, `darstellung` (darin `suche`), `ausgabe`, `richtlinie`, `vorschau`, `favicon`, `kontaktformular`, `aufraeumen`, `kopien`, `geplant` | Grunddaten, Menüs aus den Seiten (Seiten sind Texte, [TEXTE.md](TEXTE.md) 2a), Kopf und Fuß, Themes, ein Renderer für Seiten und Texte (die früheren Bausteine der Seiten übersetzt `umzug` einmal ins Format der Texte), Veröffentlichung, geplante Beiträge, Vorschau des Entwurfs mit dem Renderer der Website, Liste der Dokumente einer Veröffentlichung, Sicherheitsköpfe, Bilder der Veröffentlichung für die Oberfläche |
| Statische Website | `statik` mit `pruefung`, `theme`, `verschluesselung`, `htaccess`, `stand_json`, `vorschau`; `herkunft` | Ausgabe jeder Veröffentlichung als Ordner (UMBAU.md 12.2), Prüfung jeder Seite, verschlüsselte Inhalte, signiertes `stand.json`, Auslieferung in der Vorschau, die zweite Herkunft |
| Schaufenster | `schaufenster` mit `verbindung`, `webspace`, `cloudflare`, `hochladen`, `pruefung`, `abgleich`, `notfall`, `briefkasten`, `probe`, `abholen`, `briefe` | SFTP mit festgehaltenem Host-Schlüssel, Einrichtung des Webspace, Hochladen (nur Geändertes, je Website ein Lauf nach dem anderen, von selbst nach Veröffentlichen und Änderungen), Selbstprüfung über die Adresse, Abgleich des Webspace mit der hochgeladenen Ausgabe (nach dem Hochladen, beim Start, alle sechs Stunden; Fremdes in die Quarantäne, Fehlendes und Verändertes neu hochladen; ein Lauf wie das Hochladen, nie gleichzeitig), Quarantäne lesen und löschen, Notfallsicherung in `publisher/sicherung/` (nach dem Hochladen höchstens einmal am Tag und auf Knopfdruck; im Web-Ordner nur mit bestätigter Sperre), `briefkasten.php` mit Schlüsseln, Probe, Abholen und Entschlüsseln der Briefe, Briefe lesen und löschen; statt eines Webspace auch Cloudflare Pages über dessen Schnittstelle (derselbe Lauf, SICHERHEIT.md 6.6) |
| Betrieb | `betrieb` mit `sicherung` | Sicherungen, Diagnose, Stand, Hintergrund (darunter das Abholen der Briefe, der Abgleich des Webspace und das Erscheinen geplanter Beiträge) |
| Schlüsselbund | `schluesselbund` | Einträge setzen, lesen, entfernen; Probe für die Diagnose (keine eigenen Befehle) |
| Protokoll | `protokoll` | Einträge, Kette, Aufbewahrung |

Querschnitt: `befehle` (der eine Weg für Fachbefehle), `web` (Router der Website), `oberflaeche`
(Auslieferung der Oberfläche mit strenger Pfadprüfung), `db`, `fehler`, `zeit` (Zeitpunkte und
Kalender mit jiff), `bilder`, `konfig`.

Weiterführend: [TEXTE.md](TEXTE.md) (Texte und ihre Website-Fassung),
[EDITOR.md](EDITOR.md), die Theme-Dokumente unter `docs/`.

## Oberfläche

`oberflaeche/` (beschrieben in [OBERFLAECHE.md](OBERFLAECHE.md)):

- `gemeinsam/`: Gestaltungssystem, Schriften, Symbole, `kern.js`, `verbindung.js`, `bausteine.js`;
- `backend/`: die Oberfläche unter `/admin/`, ohne Anmeldung; jeder Seitenweg liefert
  `backend/index.html`, die Seiten wechseln über die History-API.

Die Oberfläche beginnt mit `werkstatt_stand`: ohne eingerichtete Werkstatt mit der Einrichtung.
Fehlt nur die Zustimmung zum geltenden Stand der Rechtstexte (`zugestimmt`), zeigt sie Schritt 1
in kurzer Form („Zustimmen und weiter“) und geht danach gleich in die App. Ohne geöffnete Website
zeigt sie die Liste der Websites, sonst die geöffnete Website; nach der Einrichtung beginnt sie in
der Schreibwerkstatt. Vier Sprachen (de, en, fr, es); Deutsch, Französisch und Spanisch duzen oder
siezen nach der Anrede der Werkstatt (`app/anrede_sie.js`, OBERFLAECHE.md › Anrede). Die Attrappe
(`oberflaeche/backend/app/attrappe/`) bildet den Kern im Browser nach, für die Arbeit an der
Oberfläche ohne Programm.

## Tests

- **Rust**: Einheitstests in den Modulen, Integrationstests in `tests/` (ein Programm,
  `tests/alle.rs`; je Test eine eigene SQLite-Datei).
- **Oberfläche**: Playwright in zwei Abläufen. `tests/oberflaeche/ablauf.py` prüft alle Bereiche
  (390 bis 1920 px, vier Sprachen) gegen die Attrappe (`tests/oberflaeche/attrappe/`), die den Kern
  im Browser nachbildet. `tests/oberflaeche/kern.py` spielt Einrichtung, Schreiben, Website,
  Bibliothek, Webspace und Briefkasten gegen den echten Kern: `werkzeuge/browserablauf.sh` startet
  dazu den Prüfserver mit Test-Webspace in einem leeren Ordner, in der CI mit Chromium und WebKit.
  Für WebKit liefert der Prüfserver die Vorschau über HTTPS (`--vorschau-https`, Wegwerfzertifikat
  für 127.0.0.1): WebKit rüstet wegen `upgrade-insecure-requests` sonst auch `http://127.0.0.1` auf.
  Im Programm stellt sich die Frage nicht, dort heißt die Vorschau `vorschau://localhost`.
- **Webspace**: der SFTP-Server und der Webserver im Test (`tests/gemeinsam/`), `briefkasten.php`
  unter echtem `php -S`; gegen Apache 2.4 mit mod_php und OpenSSH läuft
  `tests/webspace_apache.rs` im Container `werkzeuge/webspace-probe/` (CI, drei Einrichtungen).
- **Updates**: `tests/updates.rs` signiert Manifeste mit dem Testschlüssel (`vertrauen/test/`) und
  liefert sie über den Webserver der Tests aus (HTTPS mit der Test-CA, wahlweise mit Anmeldung,
  Weiterleitungen und endlosen Antworten).
- **Statische Website**: Die Tests lesen die erzeugte Ausgabe (`tests/gemeinsam/statisch.rs`).
  `statik::alle_themes_bauen_ohne_warnung` prüft Richtlinie und Verweise jeder Seite in jedem
  Theme, `statik_abnahme::kanarienvogel` die Ausgabe auf alles, was nicht hinausgehen darf. Im
  Browser öffnen
  `tests/oberflaeche/statik_tresor.py` jeden Tresor und `statik_rundgang.py` jede Seite, in der CI
  mit Chromium und WebKit.
- **Abhängigkeiten**: `cargo deny` (Lizenzen und Meldungen), [ABHAENGIGKEITEN.md](ABHAENGIGKEITEN.md),
  [DRITTANBIETER.md](../DRITTANBIETER.md).
