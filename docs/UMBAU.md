# Umbauplan: Publisher als Werkstatt und Schaufenster

Stand 3. 12. 2026. Ersetzt den Plan „Publisher in PHP“ vom 2. 12. 2026. Grundlage ist `main` in der
Fassung 0.29.0 (Commit `e8d8622`); der Zweig `fassung-0.30.0` fließt nicht ein. Das Sicherheitskonzept
steht in `docs/SICHERHEIT.md` und gilt vorrangig.

Entscheidungen des Betreibers: 2. 12. 2026 alle KI entfernen und Publisher zu einem minimalistischen
CMS machen; 3. 12. 2026 Sicherheit als Alleinstellungsmerkmal und der Weg „Werkstatt und Schaufenster“
in allen Punkten. Alle weiteren Entscheidungen in Abschnitt 8 hat der Agent mit freier Hand getroffen;
offen sind nur die Fragen in Abschnitt 9.

## 1 Ziel und Leitlinien

Publisher wird ein minimalistisches CMS für eigene Websites. Bearbeitet wird in einem Programm auf dem
eigenen Rechner; ins Internet gehen nur die fertigen Seiten.

1. **Ohne KI.** Kein Code, kein Schalter, kein Text über KI.
2. **Sicherheit als Kern.** Was `docs/SICHERHEIT.md` verspricht, geht allem anderen vor.
3. **Klein.** Drin ist, was Abschnitt 3.1 nennt. Was in 3.2 steht, kommt nicht wieder.
4. **Leicht.** Programm installieren, Webspace verbinden, veröffentlichen. Kein Docker, kein Server
   einrichten, keine Kommandozeile.
5. **Übernehmen, was geht.** Rust-Kern, Oberfläche, Themes, Texte und Tests bleiben, soweit sie passen.
6. **Ehrlich.** Keine vorgetäuschten Funktionen; was ein Hoster nicht kann, sagt Publisher klar.

## 2 Architektur

### 2.1 Drei Teile

- **Werkstatt:** das Programm für Windows, macOS und Linux. Inhalte, Bibliothek, Entwürfe, Schlüssel,
  Sicherungen. Kein offener Port.
- **Schaufenster:** der Web-Ordner beim Hoster. Nur fertige Dateien.
- **Briefkasten:** ein PHP-Skript für das Kontaktformular. Nimmt an, verschlüsselt, legt ab.

### 2.2 Werkstatt

- **Tauri 2** (MIT/Apache-2.0): ein Programmfenster mit der Web-Engine des Systems (WebView2 unter
  Windows, WKWebView unter macOS, WebKitGTK unter Linux), dahinter der Rust-Kern.
- **Der bestehende axum-Router bleibt,** aber ohne Port: Anfragen der Oberfläche kommen über ein
  eigenes Protokoll des Fensters (unter Windows `http://werkstatt.localhost/`) und gehen direkt in den
  Router (`tower::ServiceExt::oneshot`). Damit bleiben `oberflaeche/gemeinsam/verbindung.js`
  (`POST /api/befehl`), die Uploads (`/api/medien`, `/api/website/logo`, `/api/website/favicon`) und
  alle Bildadressen (`/api/medien/<id>/vorschau`) unverändert.
- **SQLite über sqlx** (gleiche Bibliothek, anderer Treiber), ein neues kleines Schema.
- **Websites als Ordner** im lokalen Programmdatenordner des Systems
  (`%LOCALAPPDATA%\Publisher\websites\`, nicht im abgeglichenen `%APPDATA%`, siehe E20;
  `~/Library/Application Support/Publisher/websites/`, `~/.local/share/publisher/websites/`), je
  Website:

  ```
  <kennung>/
    werkstatt.sqlite     Inhalte, Entwurf der Website, Einstellungen, Briefe, Protokoll
    dateien/             Originale der Bibliothek (privat, nie hochgeladen)
    ausgabe/             zuletzt erzeugter Stand (fertige Dateien und stand.json)
    sicherungen/         Sicherungen, wenn kein eigener Ordner gewählt ist
  ```

- **Hintergrund (wahlweise):** Die Werkstatt läuft in der Taskleiste oder Menüleiste weiter, holt
  Briefe ab, gleicht ab und veröffentlicht geplante Beiträge. Vorgabe: aus.

### 2.3 Schaufenster

Aufbau wie in `docs/SICHERHEIT.md` › 6.1: fertige Seiten als `<pfad>/index.html` (Adressen mit
Schrägstrich am Ende, das geht bei jedem Hoster ohne Umschreiberegeln), Bilder und Theme-Dateien mit
Prüfsumme im Namen, `briefkasten.php`, `.htaccess`, daneben `publisher/` mit Eingang,
Notfallsicherung, Quarantäne und `stand.json`.

### 2.4 Briefkasten

Eine PHP-Datei (PHP 8.1 oder neuer mit `sodium`) und `briefkasten.js`. Ablauf, Grenzen und Abholen in
`docs/SICHERHEIT.md` › 7.

### 2.5 Veröffentlichen

1. Den Stand bilden (`website::stand`, wie bisher: positive Projektion aus dem Entwurf).
2. Alle Ausgaben rendern (`website::darstellung`, unverändert) und als Dateien schreiben, dazu Feed,
   Sitemap, `robots.txt`, 404, Suchindex, Bilder (ab E23 ohne Varianten), Theme-Dateien, `.htaccess`,
   `briefkasten.php`.
3. `stand.json` erzeugen (Pfad, Größe, SHA-256 je Datei) und mit dem Standschlüssel signieren.
4. Mit dem zuletzt bestätigten Stand vergleichen: neu, geändert, entfallen.
5. Über SFTP hochladen, jede Datei unteilbar, in der Reihenfolge aus `docs/SICHERHEIT.md` › 8.
6. Nachprüfen (Abgleich) und Ergebnis zeigen.
7. Wenn fällig: Notfallsicherung hochladen.

Zurücknehmen heißt: einen früheren Stand erneut veröffentlichen.

## 3 Funktionsumfang

### 3.1 Was bleibt oder neu kommt

| Bereich | Umfang |
|---|---|
| Einrichtung | erste Website anlegen (Name, Adresse, Sprache, Theme), Wiederherstellungsschlüssel mit Druckansicht, Webspace verbinden (auch später) |
| Websites | mehrere Websites in einer Werkstatt, je Website ein Ordner; anlegen, wechseln, umbenennen, entfernen |
| Texte | Editor mit Blöcken, Kategorien und Schlagworte, Revisionen mit Schutz vor veraltetem Stand (409), Website-Fassung, Papierkorb, verschlüsselte Beiträge |
| Bibliothek | Hochladen, Ordner, Bildvarianten (entfallen, E23), Fokuspunkt, Alternativtext, Papierkorb |
| Website | Seiten mit Baukasten, Menüs für Kopf und Fuß, Rahmen (Logo, Impressum, Datenschutz, Kontakt, Social Media), Kacheln, Spalten, Blog, alle neun Themes mit Optionen und Farben, Favicon, Vorschau, Kontaktformular, Feed, Sitemap, `robots.txt`, Suche, Passwort für die ganze Website |
| Webspace (neu) | verbinden mit Host-Schlüssel und SSH-Schlüssel, Webspace prüfen, veröffentlichen, Abgleich, Quarantäne |
| Briefkasten (neu) | Briefe abholen, lesen, löschen, Schlüssel wechseln, Benachrichtigung ohne Inhalt |
| Betrieb | lokale Sicherungen, Notfallsicherung, Wiederherstellen, Updates der Werkstatt, Protokoll, Diagnose |
| Oberfläche | Deutsch, Englisch, Französisch, Spanisch wie bisher |

### 3.2 Was wegfällt (fest)

- **KI vollständig:** App „Lokale KI“, KI-Kennzeichnung, KI-Sperren und -Freigabe, Schreibhilfe,
  Hinweise, Discovery, Micro Research, Briefing, Intelligence, Untersuchungen, Modelldateien.
- **Wissensgraph, Apps und Paketformat 2** (Timeline Story, Bildstudio, Sentiment, private Apps).
- **Büro:** E-Mail, Kalender, Aufgaben, Kontakte, Anbindung an Google und Microsoft.
- **Quellen:** Konnektoren, Eingang, RSS-Feeds, Nextcloud, Quellenrecht.
- **Freigaben** für Gäste, Kommentare, Vorschläge, Benachrichtigungen.
- **Schreibprüfung** und Wörterbücher (die Rechtschreibprüfung der Web-Engine genügt).
- **Ausgabe von Texten** als PDF, Word oder eigenständiges HTML; Ordnerarchiv als ZIP.
- **Übernahme** aus SentimentalFramework.
- **Konten, Rollen, Anmeldung, zweiter Faktor, Sitzungen, Inaktivität, Profilbild.**
- **Wartung** der Website (Veröffentlichen ist fast unteilbar; siehe 2.5).
- **SMTP-Versand** des Kontaktformulars (ersetzt durch den Briefkasten).
- **Funktionen-Schalter** der Installation, Idempotenzschlüssel für Apps.
- **Betrieb mit Docker:** Caddy, Cloudflare-Tunnel, Aktualisierer, Paketkanal, Installationsskript,
  Windows-Dauerbetrieb.
- **Adressen mit Abfrageteil** auf der Website (`?fassung=`): Was davon nötig ist, wird zu festen Pfaden.
- **„Heute“ mit Widgets;** Startseite wird Website › Übersicht (Stand, Veröffentlichen, Abgleich,
  neue Briefe).

## 4 Was übernommen wird

### 4.1 Rust-Kern

Zeilen auf `main`, Tests eingeschlossen, ohne die Wurzeldateien der Module.

**A: fast unverändert** (kein Datenbankzugriff, kein Webserver), rund 10 600 Zeilen:

| Dateien | Zeilen | Änderung |
|---|---|---|
| `website/darstellung.rs` mit den Renderern `atelier`, `aufbau`, `baldruin`, `kontrast`, `noga`, `panorama`, `sentimental` | 4 515 | KI-Kennzeichnung raus, Adressen mit Schrägstrich, Inline-Stile in Dateien |
| `website/stand.rs` | 1 004 | KI-Felder raus |
| `website/themes.rs`, `sprachen.rs`, `sozial.rs` | 705 | keine |
| `website/kontaktformular/formular.rs`, `texte.rs` | 518 | Formular sendet an den Briefkasten |
| `inhalte/bloecke.rs`, `inline.rs`, `klartext.rs`, `eingabe.rs` | 1 542 | keine |
| `medien/erkennen.rs`, `metadaten.rs`, `bilder.rs` | 987 | keine |
| `zeit.rs`, `zeit/lesen.rs`, `zeit/tests.rs` | 1 312 | Zeitzone vom System des Rechners |

**B: übernehmen, Datenzugriff auf SQLite umstellen,** rund 11 300 Zeilen:

| Dateien | Zeilen |
|---|---|
| `inhalte/texte.rs`, `fassungen.rs`, `taxonomie.rs`, `papierkorb.rs`, `verlauf.rs`, `oeffentlich.rs`, `beitragsschutz.rs` (wird zu verschlüsselten Beiträgen) | 3 306 |
| `medien/ablage.rs`, `ordner.rs`, `routen.rs`, `varianten.rs` (entfallen, E23) | 1 165 |
| `website/menue.rs`, `rahmen.rs`, `kacheln.rs`, `ziele.rs`, `favicon.rs`, `vorschau.rs`, `aufbau.rs`, `aufraeumen.rs`, `geloeschte_seiten.rs`, `kontaktformular.rs` | 3 729 |
| `web.rs`, `befehle.rs`, `fehler.rs`, `zeit/datenbank.rs` | 1 003 |
| `betrieb/sicherung.rs` (SQLite statt `pg_dump`), `betrieb/geheimnis.rs` (Schlüssel aus dem Schlüsselbund) | 1 382 |
| `audit/integritaet.rs` (Kette für das Protokoll), `datenschutz.rs` (stark gekürzt) | 735 |

**C: ersetzt durch Neues**

| Heute | Morgen |
|---|---|
| `website/oeffentlich.rs` (öffentliche Website über axum, 1 040) | Statik-Erzeuger `statik` |
| `website/kontaktformular/absenden.rs`, `schutz.rs` (746) | Briefkasten (PHP) und `briefkasten` (Rust, Abholen) |
| `main.rs`, `lib.rs`, `konfig.rs`, `zustand.rs`, `db.rs` | Tauri-Hülle `werkstatt/`, Website-Ordner |
| `rechte/` (Stufen und Inventar, 879) | Befehlsverzeichnis ohne Stufen; der Test „jeder Befehl steht im Verzeichnis“ bleibt |
| `audit/` außer `integritaet.rs` | lokales Protokoll |
| `betrieb.rs` (Einstellungen, Diagnose) | neu gefasst |

**D: entfällt:** `wissen`, `dienste`, `kollaboration`, `konnektoren`, `quellenrecht`, `apps`, `paket`,
`erweiterung`, `ki_bestand`, `uebernahme`, `plaetze`, `hilfsprozess`, `fremdtext`, `konten` (ganz),
`bin/aktualisierer.rs`, aus `betrieb/`: `aktualisierung`, `kanal`, `steuerung`, `volumen`, `ordner`,
`meldung`, `smtp`; aus `inhalte/`: `ausgabe` (mit Python und Schriften), `gliederung`, `hinweise`,
`quellen`, `schreibpruefung`, `kennzeichnung`, `idempotenz`; `website/kennzeichnung.rs`,
`medien/ordner_archiv.py`.

### 4.2 Oberfläche (`oberflaeche/`)

- **Bleibt** (KI-Stellen entfernen): `texte.js`, `text.js`, `texte_papierkorb.js`, `taxonomie.js`,
  `bibliothek.js`, die sechs `website*.js` (`website_uebersicht.js` wird die Startseite), `hilfe.js`,
  `hilfe_cms.js`, `nutzungsbedingungen.js`; `heute.js` entfällt; `einstellungen.js` schrumpft auf Sprache, Sicherungen, Updates und
  Diagnose; `einstellungen_audit.js` wird zum Protokoll. Aus `backend/app/`: `ansichten`, `bloecke`,
  `bibliothek_ordner` (ohne ZIP), `editor_bausteine`, `editor_inline`, `editor_werkzeuge`,
  `medienfilter`, `navigation`, `nutzungsbedingungen_text`, `rahmen`, `sprachfassungen` (versteckt bis
  E3 sich ändert), `suche`, `textstatus`, `beitragsschutz` (wird zu verschlüsselten Beiträgen).
  `gemeinsam/`: `kern.js`, `bausteine.js`, `auswahl.js`, `verbindung.js` (unverändert), Symbole,
  Schriften, Stile, Bilder.
- **Entfällt:** `anmeldung/`, `kollaboration/`, `gemeinsam/pruefung/`, `gemeinsam/paketkanal.js`,
  `gemeinsam/bibliotheken/` (QR-Code für den zweiten Faktor); die Seiten `apps`, `aufgaben`,
  `benachrichtigungen`, `briefing`, `dienste_*`, `discovery`, `eingang`,
  `einstellungen_benachrichtigungen`, `einstellungen_benutzer`, `einstellungen_meine`,
  `einstellungen_schalter`, `externe_pruefungen`, `intelligence`, `kalender`,
  `konnektoren_einstellungen`, `mail`, `nachrichten`, `pruefung`, `research`, `wissen*`; die Bausteine
  `benachrichtigungen`, `dienste`, `editor_schreibhilfe`, `erweiterungen`, `inaktivitaet`,
  `ki_bausteine`, `ki_kennzeichnung`, `ki_zustand`, `kollaboration`, `quellen_gliederung`, `teilen`,
  `textausgabe`, `wissensgraph`; die Stile `seiten-dienste`, `seiten-eingang`,
  `seiten-kollaboration`, `seiten-wissen`. Ob `gemeinsam/aenderungen.js` nur der Kollaboration dient,
  beim Ausräumen prüfen.
- **Neu:** `einrichtung/` neu gefasst; Seiten `webspace.js` (Website › Webspace) und
  `briefkasten.js` (Website › Briefkasten); die Wahl der Website im Rahmen.

### 4.3 Themes

Alle neun bleiben (`themes/`, 18 Dateien) samt `basis.css`, `basis.js` und `textbausteine.css`. Weil
die Renderer in Rust unverändert mitkommen, kostet das fast nichts. Neu ist nur, dass Dateinamen eine
Prüfsumme tragen und eigene Farben in einer CSS-Datei der Website stehen statt inline.

### 4.4 Tests

- **Rust:** Übernommen und auf SQLite umgestellt werden etwa 25 Dateien aus `tests/` (Inhalte,
  Medien, Einordnung, Papierkorb, Ordner, Sprachen, Themes, Website, Seiten wiederherstellen,
  Nachweise, Editor, Datenschutz, Zeit). Alle zu Konten, Rechten, Apps, KI, Diensten, Konnektoren,
  Kollaboration, Quellen, Updates, Übernahme und Windows-Dauerbetrieb entfallen. `tests/gemeinsam/`
  legt künftig je Test eine SQLite-Datei an statt einer PostgreSQL-Datenbank.
- **Oberfläche:** Die Attrappe bleibt mit `00-kern` bis `06-textstatus`, `40-bibliothek`,
  `50-website`, `51-website-einstellungen`, `55-aufbau`, `56-angaben`, `57-bloecke-bilder`,
  `58-beitragsschutz`, `60-betrieb`, `99-oberflaeche`; dazu neue Teile für Webspace und Briefkasten.
  Playwright läuft gegen den Prüfserver (nur in Testbauten) mit Chromium und zusätzlich WebKit.
- **Neu:** Ende-zu-Ende mit eingebautem SFTP-Server und `php -S`, PHP-Tests des Briefkastens,
  Apache-Container für `.htaccess`, Angriffsübungen (`docs/SICHERHEIT.md` › 14).

### 4.5 Dokumente und Regeln

- **Bleiben, gekürzt:** `docs/OBERFLAECHE.md`, `docs/design/`, `docs/TEXTE.md`, `docs/SPRACHEN.md`
  (ohne KI-Kennzeichnung; entfällt mit Etappe 2b von docs/VEREINFACHUNG.md), `docs/EDITOR.md`, die Theme-Dokumente.
- **Neu gefasst:** `AGENTS.md` (Entwurf liegt bei), `docs/ARCHITEKTUR.md`, `docs/INSTALLATION.md`,
  `docs/SICHERUNG.md`, `docs/UPDATES.md`, `docs/DATENSCHUTZ.md`, `docs/ABHAENGIGKEITEN.md`,
  `docs/RECHTE.md` wird `docs/BEFEHLE.md`.
- **Neu:** `docs/SICHERHEIT.md`, `docs/UMBAU.md` (dieses Dokument), später `docs/HOSTER.md`
  (Erfahrungen mit Hostern).
- **Entfallen aus dem Baum** (bleiben in der Geschichte): Entwürfe und Sicherheitsberichte alter
  Fassungen, `abnahme-0.5.*`, alle Dokumente zu Apps, KI, Diensten, Konnektoren, Quellenrecht,
  Freigaben, Übernahme, Windows-Dauerbetrieb.

### 4.6 Übrige Ordner

| Ordner | Dateien | Wohin |
|---|---|---|
| `erweiterungen/` | 592 | entfällt |
| `betrieb/` | 10 | entfällt |
| `migrationen/` | 75 | ersetzt durch neue SQLite-Migrationen ab `0001` |
| `woerterbuecher/` | 14 | entfällt |
| `vertrauen/` | 4 | Paketschlüssel wird Updateschlüssel; Testschlüssel bleibt nach demselben Muster |
| `werkzeuge/` | 13 | bleiben: `drittanbieter.sh`, `neuerungen.sh`, `oberflaeche-pruefen.mjs`, `oberflaeche-vorschau.mjs`, `rust-fassung-pruefen.py`, `fassungen-pruefen.py`, `browserablauf.sh`; der Rest entfällt |
| `.github/workflows/` | 4 | `pruefen.yml` und `veroeffentlichen.yml` neu gefasst, die beiden App-Abläufe entfallen |

Von rund 1 600 Dateien bleiben grob 300 bis 400.

## 5 Neu zu bauen

Grobe Schätzung, Tests eingeschlossen.

| Baustein | Inhalt | Umfang |
|---|---|---|
| Tauri-Hülle `werkstatt/` | Fenster, Protokoll zum Router, CSP, Fähigkeiten, Taskleiste, Updater | 800 Zeilen Rust |
| Website-Ordner und Einrichtung | anlegen, öffnen, wechseln; Wiederherstellungsschlüssel | 800 Zeilen Rust |
| SQLite-Schema | rund 20 Tabellen, Migrationen | 600 Zeilen SQL und Rust |
| `statik` | Stand zu Dateien, `stand.json`, Suchindex, `.htaccess`, CSP | 1 500 Zeilen Rust |
| Verschlüsselte Beiträge | Verschlüsseln in Rust, Entschlüsseln im Browser | 500 Zeilen Rust und JS |
| `schaufenster` | SFTP mit Host-Schlüssel, Hochladen, Webspace prüfen, Abgleich, Quarantäne | 2 000 Zeilen Rust |
| Briefkasten | `briefkasten.php`, `briefkasten.js` mit eigenem SHA-256, Abholen in Rust | 400 PHP, 300 JS, 400 Rust |
| Sicherungen | lokale Sicherungen, Notfallsicherung, Wiederherstellen | 600 Zeilen Rust |
| `schluesselbund` | Anbindung an die Systeme | 200 Zeilen Rust |
| Oberfläche | Einrichtung, Webspace, Briefkasten, Websites | 2 000 Zeilen JS |
| Testumgebung | SFTP-Server im Test, `php -S`, Apache-Container | 800 Zeilen |

Zusammen etwa 8 000 Zeilen Rust, 2 500 Zeilen JavaScript und 400 Zeilen PHP neu, dazu der Umbau von
Gruppe B.

### 5.1 SQLite-Schema (Entwurf)

`einstellungen`, `texte`, `text_revisionen`, `begriffe`, `text_begriffe`, `medien`, `medien_ordner`,
`medien_varianten` (entfallen, E23), `website` (eine Zeile: Grunddaten, Theme, Farben, Menüs, Rahmen, Kacheln,
Optionen, Zugriff), `website_seiten`, `website_seiten_revisionen`, `geloeschte_seiten`,
`veroeffentlichungen` (Stand als JSON, Prüfsumme von `stand.json`, Ergebnis des Hochladens),
`kontaktformular`, `webspace` (Adresse, Pfade, Fingerabdruck; nie Passwörter), `briefe`,
`abgleiche`, `sicherungen`, `protokoll`, `migrationen`. Regeln, die heute Trigger halten (etwa
unveränderliche Revisionen), prüft der Code in einer Transaktion; wo SQLite-Trigger reichen, bleiben
sie.

## 6 Abhängigkeiten

### 6.1 Neu (Lizenz vor Aufnahme mit `cargo deny` prüfen)

| Kiste | Zweck | Lizenz |
|---|---|---|
| `tauri` 2, `tauri-build`, `tauri-plugin-updater` | Programmfenster, Updates | MIT oder Apache-2.0 |
| `sqlx` mit `sqlite` | Datenbank | MIT oder Apache-2.0; SQLite selbst gemeinfrei (E9) |
| `russh`, `russh-sftp` | SFTP ohne OpenSSL | Apache-2.0 |
| `crypto_box` mit `seal` | Briefe entschlüsseln, verträglich mit libsodium | MIT oder Apache-2.0 |
| `keyring` mit reinem Rust für Linux (zbus) | Schlüsselbund | MIT oder Apache-2.0 |
| `bcrypt` | Passwort für die ganze Website | MIT |

### 6.2 Entfällt

`lettre`, `rustls` (direkt), `spellbook`, `ammonia`, `encoding_rs`, `scrypt`, `async-trait`,
`unicode-segmentation`, `ki-leser`, `libc` (prüfen), `semver` (prüfen), `sqlx` mit `postgres`.

Bleiben: `axum`, `tokio`, `serde`, `serde_json`, `jiff`, `uuid`, `rand`, `sha2`, `hex`, `base64`,
`subtle`, `hmac`, `ed25519-dalek`, `age`, `chacha20poly1305`, `image`, `reqwest`, `tar`, `flate2`,
`unicode-normalization`, `tracing`; `argon2` nur, wenn ein lokales Programmpasswort kommt.

## 7 Phasen

Jede Phase endet mit einem lauffähigen, geprüften Stand auf dem Zweig `fassung-1.0.0` und einem
Entwurfs-Pull-Request nach `main`, damit die CI jeden Schritt prüft.

**Phase 0: Grundlagen**
- Werkzeuge einrichten (Frage F4), Repository holen.
- Marke `archiv-0.29.0` auf `e8d8622`, Zweig `fassung-1.0.0` von `main`.
- Ausräumen nach Abschnitt 4, ein Commit je Bereich, damit die Geschichte lesbar bleibt.
- `Cargo.toml` bereinigen; `cargo deny` grün (die Meldungen zu `curve25519-dalek` und
  `pin-project-lite` vom 2. 12. 2026 mit erledigen).
- `AGENTS.md`, `docs/SICHERHEIT.md`, `docs/UMBAU.md` einchecken.
- Tauri-Gerüst `werkstatt/`: Fenster, Protokoll zum Router, CSP, minimale Fähigkeiten.
- Prüfserver für Browsertests (nur Testbau).
- CI neu: Linux, Windows, macOS.
- **Abnahme:** Die Werkstatt startet unter Windows und zeigt die Oberfläche; `clippy`, Tests und
  `cargo deny` sind auf allen drei Systemen grün.

**Phase 1: Werkstatt lokal**
- SQLite-Schema und Migrationen; Website-Ordner anlegen, öffnen, wechseln.
- Einrichtung mit Wiederherstellungsschlüssel; Schlüsselbund.
- Gruppe B portieren: Texte, Revisionen, Papierkorb, Einordnung, Bibliothek mit Varianten,
  Website-Entwurf mit Seiten, Menüs, Rahmen, Kacheln, Spalten, Blog, Themes, Logo, Favicon, Vorschau.
- Oberfläche ohne Anmeldung, Konten und KI.
- **Abnahme:** Browsertests „Schreiben“, „Bibliothek“, „Website-Entwurf“ gegen den Prüfserver.

**Phase 2: Statische Website**
- `statik`: alle Adressen aus dem Stand, Feed, Sitemap, `robots.txt`, 404, Suchindex mit kleinem
  Suchskript, Bildvarianten (entfallen, E23) und Theme-Dateien mit Prüfsumme, CSS-Datei für eigene Farben, CSP als
  `<meta>`, `.htaccess`, `stand.json` mit Signatur.
- KI-Kennzeichnung aus den Renderern entfernen, Adressen mit Schrägstrich, keine Inline-Skripte und
  -Stile.
- Verschlüsselte Beiträge: AES-256-GCM, Schlüssel aus dem Passwort mit PBKDF2-SHA-256 und 600 000
  Runden (Web Crypto im Browser), mindestens 12 Zeichen.
- Passwort für die ganze Website über `.htpasswd` (bcrypt).
- Vorschau des fertigen Ordners in eigener Herkunft.
- **Abnahme:** HTML-Vergleich mit 0.29.0 für dieselben Inhalte (Unterschiede erklärt),
  Verweisprüfung über alle Seiten, CSP-Test, Kanarienvogel-Test.

**Phase 3: Webspace und Briefkasten**
- `schaufenster`: Verbinden mit Host-Schlüssel, SSH-Schlüssel erzeugen, Passwort als Rückfall,
  Webspace prüfen, `publisher/` anlegen, inkrementell und unteilbar hochladen.
- Briefkasten: `briefkasten.php`, `briefkasten.js`, Abholen und Entschlüsseln, Seite Briefkasten,
  Benachrichtigung ohne Inhalt.
- Testumgebung: SFTP-Server im Test, `php -S`, Apache-Container in der CI.
- **Abnahme:** Ende-zu-Ende-Test, PHP-Tests, Selbstprüfung gegen den Apache-Container.

**Phase 4: Abgleich, Sicherungen, Updates**
- Abgleich, Quarantäne, Reparatur; Hintergrundbetrieb und geplante Beiträge.
- Lokale Sicherungen, Notfallsicherung, Wiederherstellen aus beiden; Protokoll mit Kette.
- Updates der Werkstatt mit Signatur (Quelle nach F3).
- **Abnahme:** Angriffsübungen aus `docs/SICHERHEIT.md` › 14.

**Phase 5: Prüfung und Fassung 1.0.0**
- Sicherheitsprüfung des ganzen Stands mit eigenem Bericht `docs/SICHERHEIT-1.0.0.md`.
- Probe bei mindestens drei echten Hostern (Apache, LiteSpeed, nginx), festgehalten in
  `docs/HOSTER.md`.
- Installationspakete: Windows, macOS (`.dmg`), Linux (`.deb`, `.rpm`); vorerst ohne Signaturen
  der Systeme (F2).
- Anleitung, Nutzungsbedingungen (am Code geprüft), `NEUERUNGEN.md` mit `## 1.0.0`.
- Keine Übernahme aus 0.29.x (F1, E7).
- Pull Request nach `main`, Merge, Fassung 1.0.0.

## 8 Entscheidungen

| Nr | Frage | Entscheidung | Grund |
|---|---|---|---|
| E1 | Für wen? | zuerst eigene Websites; nichts fest verdrahtet, damit andere Betreiber folgen können | kleinster sinnvoller Kreis |
| E2 | Datenbank | SQLite in der Werkstatt über sqlx, je Website eine Datei; auf dem Server keine | eine Datei, nichts einzurichten, Sicherung ist eine Kopie |
| E3 | Mehrsprachige Inhalte | erste Fassung: eine Sprache je Website (Deutsch, Englisch, Französisch oder Spanisch); die Oberfläche bleibt viersprachig; das Format des Stands behält die Sprachfelder | spart viel Code, lässt den Weg offen |
| E4 | Anmeldung, zweiter Faktor, Konten | entfallen; die Werkstatt ist ein Einzelplatz, geschützt durch das Benutzerkonto des Systems und den Schlüsselbund | es gibt keinen Admin-Bereich im Netz mehr |
| E5 | Themes | alle neun | die Renderer kommen unverändert mit |
| E6 | Repository | dasselbe Repository; Marke `archiv-0.29.0`, Zweig `fassung-1.0.0`, Merge nach `main` mit 1.0.0 | die übernommenen Dateien behalten ihre Geschichte; seit 28. 12. 2026 gilt E39 |
| E7 | Bestehende Inhalte | keine Übernahme aus 0.x; 1.0.0 beginnt mit leeren Websites (Antwort des Betreibers auf F1 am 7. Dezember 2026) | kein Export in einer 0.29.x nötig |
| E8 | Updates | Werkstatt mit einem Klick und Signatur; der Server ändert sich nie selbst; der Briefkasten kommt mit dem Veröffentlichen | die WordPress-Schwachstelle entfällt ganz |
| E9 | Lizenzregel | bleibt; zwei Ergänzungen: SQLite (gemeinfrei) auch im Kern; Web-Engines des Systems (WebView2, WKWebView, WebKitGTK mit GTK) werden genutzt, aber nie mitgeliefert, unter Linux deshalb kein AppImage (vom Betreiber bestätigt am 7. Dezember 2026) | wie schon bei glibc: Systembibliotheken gehören nicht zu Publisher |
| E10 | Schutz der Einrichtung | entfällt; an seine Stelle treten Host-Schlüssel und SSH-Schlüssel | keine Einrichtung im Netz |
| E11 | Übertragung | nur SFTP; FTPS nur nach eigener Entscheidung, wenn ein Hoster kein SFTP hat; FTP nie | Verschlüsselung und Prüfung des Servers |
| E12 | Passwortgeschützte Beiträge | werden zu verschlüsselten Beiträgen, entschlüsselt im Browser | ohne Code auf dem Server |
| E13 | Passwort für die ganze Website | HTTP-Anmeldung über `.htaccess` und `.htpasswd`, nur bei Apache und LiteSpeed | der Webserver prüft, kein Skript |
| E14 | Wartung | entfällt | Veröffentlichen ist fast unteilbar, Zurücknehmen geht über einen alten Stand |
| E15 | Mehrere Websites | ja, je Website ein Ordner | kostet wenig, wenn es von Anfang an so gebaut wird |
| E16 | Kontaktformular | Briefkasten statt SMTP | Ende-zu-Ende verschlüsselt, keine Zugangsdaten für Mail auf dem Server |
| E17 | Spamschutz | Rechenaufgabe, Honigtopf, Bremse; kein CAPTCHA | ohne fremden Dienst und ohne Cookie |
| E18 | Oberfläche und Kern | bestehender Router über ein eigenes Protokoll des Fensters | kein Port, Oberfläche bleibt fast unverändert |
| E19 | Suche | Index als Datei, Suche im Browser (Titel, Anriss, Einordnung) | ohne Code auf dem Server |
| E20 | Ablage | Programmdatenordner des Systems; Sicherungen, wohin der Betreiber will. Seit 8. 12. 2026 lässt die Einrichtung einen eigenen Ordner für die Daten wählen, nur solange es keine Website gibt; nie in einem abgeglichenen Cloud-Ordner oder auf einem Netzlaufwerk, nur für das eigene Benutzerkonto, gesperrt gegen eine zweite Werkstatt | eine geöffnete SQLite-Datei verträgt keinen Cloud-Abgleich und keine Abbrüche im Netz |
| E21 | Fassungsnummer | 1.0.0 für die erste Werkstatt | der Bruch mit 0.x soll sichtbar sein |
| E22 | Hintergrund | wahlweise in der Taskleiste weiter; Vorgabe aus; geplante Beiträge erscheinen nur, wenn die Werkstatt läuft | ehrlich und ohne Dienst auf dem Server |
| E23 | Bilder | Publisher erzeugt keine Bilder: kein Neukodieren, keine kleineren Größen, kein Favicon-Satz, kein Zuschneiden; auf die Website geht die Datei des Betreibers ohne Metadaten, Bilder mit PHP-Code nicht (Entscheidung des Betreibers am 7. Dezember 2026) | jeder bringt seine Bilder selbst mit; im Programm steckt kein Bildkodierer |
| E24 | Einrichtung | zwei Schritte: Grundeinrichtung (Name freiwillig, Du oder Sie, Ort der Daten, Zustimmung), dann der Wiederherstellungsschlüssel; danach die Schreibwerkstatt. Keine Angaben einer Website: die erste entsteht still nach dem Namen der Person („Meine Website“ ohne Namen); Adresse, Theme und Webspace kommen in der App (Vorgabe des Betreibers mit Entwurf am 8. 12. 2026) | Publisher ist auch ohne Website ein Schreibprogramm |
| E25 | Anrede | Du oder Sie, auf Französisch tu oder vous, auf Spanisch tú oder usted; gewählt in der Einrichtung, änderbar unter Einstellungen › Sprache; Englisch ohne Wahl. Rechtstexte und Meldungen des Kerns vorerst in der Du-Form | Wunsch des Betreibers; die Höflichkeitsform als eigene Schicht ändert keinen bestehenden Text |
| E26 | Zustimmung | ein Kästchen „Ich stimme den Nutzungsbedingungen zu und habe die Datenschutzhinweise gelesen“; gespeichert mit Stand der Texte und Zeit in `werkstatt.json`; ein neuer Stand fragt beim nächsten Start erneut; auch vor dem Wiederherstellen | nachweisbar ohne Server; Datenschutzhinweise sind eine Information, keine Einwilligung |
| E27 | Sprache in der Einrichtung | Menü oben rechts, auf jedem Schritt und in der Liste der Websites | Vorgabe des Betreibers |
| E28 | Ein Inhaltstyp (V1) | Seiten werden Texte; ein Text hat einen Ort: nur hier, Seite der Website oder Beitrag im Blog; die Startseite ist eine Seite mit Kennzeichen; ein Editor, eine Bausteinbibliothek, ein Renderer (Antwort des Betreibers auf docs/VEREINFACHUNG.md am 8. 12. 2026, ebenso E29 bis E37) | eine Welt für alles Geschriebene |
| E29 | Vormerken (V2) | entfällt in der Oberfläche; Veröffentlichen nimmt die gespeicherte Fassung jedes angehakten Texts, ohne Häkchen bleibt eine Änderung zurückgehalten; der Kern behält die feste Fassung je Text | stammt aus der Redaktionszeit |
| E30 | Themes (V3) | vier kuratierte Themes, gewählt vom Betreiber anhand einer Bildmatrix (Baustein × Theme × Breite); alle „Gestaltungen 1“ und die übrigen Themes entfallen | E7: keine veröffentlichten Websites zu schützen |
| E31 | Bibliothek (V4) | wird „Bilder“: Bilder und Dateien zum Herunterladen; Leseansicht, Anmerkungen, Volltextsuche und Stern entfallen | auf die Website gehen nur Bilder und Dateien |
| E32 | Einordnung (V5) | Kategorien bleiben die einzige Einordnung; Schlagworte entfallen | eine Einordnung genügt |
| E33 | Mehrsprachige Inhalte (V6) | der Code entfällt ganz (ergänzt E3); die Oberfläche bleibt viersprachig, eine Website hat eine Sprache | KISS |
| E34 | Host-Schlüssel (V7) | bei der Anmeldung mit SSH-Schlüssel darf eine zufällige Probedatei, abgerufen über HTTPS mit gültigem Zertifikat, den Server belegen; erst nach eigener Sicherheitsprüfung und mit eigenem Abschnitt in docs/SICHERHEIT.md; der Vergleich von Hand bleibt Rückfall und gilt immer bei der Anmeldung mit Passwort | ein Mittelsmann kann die Signatur nicht weiterreichen, und nur der echte Server schreibt in den Web-Ordner |
| E35 | Pflichtangaben (V8) | Publisher erzeugt Impressum und Datenschutzerklärung aus einem kurzen Formular als Vorlage mit dem Hinweis, sie zu prüfen | der häufigste offene Punkt vor dem ersten Veröffentlichen |
| E36 | Druckansicht (V9) | fließender Text ist der Standard des Editors; die A4-Blätter mit Zoom und Doppelseite gibt es auf Wunsch | Schreiben vor Seitenlayout |
| E37 | Mehrere Websites (V10) | bleiben möglich; den Wechsel zeigt die Seitenleiste erst ab der zweiten | kostet wenig, stört niemanden |
| E38 | Name der Einordnung (Etappe 7c) | die Seite heißt „Kategorien“ (en Categories, fr Catégories, es Categorías); „Einordnung“, „Schlagworte“ und „Tags“ findet die Suche weiter; der Weg `schreibwerkstatt/einordnung` bleibt | mit den Schlagworten entfällt alles außer Kategorien; ein Ding, ein Wort (Glossar in AGENTS.md); entschieden im Auftrag der freien Hand |
| E39 | Öffentliches Repository | Publisher wird öffentlich, in einem neuen Repository ohne die bisherige Geschichte; das alte bleibt privat. Pakete kommen als Releases von dort, `installieren.ps1` und `installieren.sh` holen sie mit einem Befehl (Entscheidung des Betreibers vom 28. 12. 2026) | jeder kann Publisher installieren und nachlesen, was es tut; Persönliches aus der Geschichte bleibt privat |

## 9 Offene Fragen an den Betreiber

- **F1 Bestehende Inhalte.** Läuft eine Installation 0.x mit Inhalten, die umziehen sollen? Wenn ja,
  braucht es eine letzte 0.29.x mit Export (JSON und Dateien), den die Werkstatt einliest; dafür muss
  vorher `cargo deny` auf `main` grün werden. **Antwort (7. 12. 2026):** nein, 1.0.0 beginnt neu
  (E7).
- **F2 Signaturen für Windows und macOS.** Ohne sie warnt Windows vor einem unbekannten Herausgeber,
  und macOS lässt das Programm nur nach einer Bestätigung in den Systemeinstellungen starten. Apple
  verlangt 99 US-Dollar im Jahr, für Windows kommt ein Signaturdienst dazu. Für den eigenen Gebrauch
  geht es vorerst ohne. **Antwort (7. 12. 2026):** vorerst ohne; die Updates bleiben mit dem
  Paketschlüssel signiert und geprüft.
- **F3 Quelle der Updates.** Releases des privaten Repositorys sind ohne Token nicht abrufbar, und
  `AGENTS.md` verbietet öffentliche Pakete. Vorschlag: ein Ordner mit HTTP-Passwort auf dem eigenen
  Webspace; bis dahin Installation von Hand. **Stand:** eine Einstellung im Programm (12.4,
  Schritt 7); welche Adresse, entscheidet der Betreiber. Seit E39 kämen auch die öffentlichen Releases
  infrage; dafür müsste `src/updates.rs` die Weiterleitung von GitHub auf einen anderen Rechner zulassen.
  **Antwort (29. 12. 2026):** die Releases auf GitHub, ab Werk; Weiterleitungen nur auf GitHubs
  Download-Server. Publisher sucht von selbst, abschaltbar. Der Paketschlüssel liegt nur in der
  GitHub-Umgebung `release`; das GitHub-Konto des Betreibers genügt als Legitimation (docs/UPDATES.md).
- **F4 Werkzeuge.** Für die Arbeit an diesem Rechner fehlen Git, Rust mit den Build Tools von Visual
  Studio, PHP und Python. Sie werden erst nach Zustimmung installiert. **Erledigt** (Dezember 2026).
- **F5 Erster Webspace** (bis Phase 3): Bei welchem Hoster soll die erste Website laufen? **Offen;**
  die Probe bei echten Hostern (Phase 5) folgt, sobald es Webspace gibt (7. 12. 2026).

## 10 Risiken

| Risiko | Was dagegen hilft |
|---|---|
| Hoster ohne SFTP | Liste geeigneter Hoster in `docs/HOSTER.md`; FTPS nur nach E11 |
| nginx ohne `.htaccess` | CSP als `<meta>`, Briefkasten-Daten außerhalb des Web-Ordners, klare Hinweise der Selbstprüfung |
| Hoster ohne PHP oder `sodium` | Website ohne Kontaktformular; die Werkstatt sagt es |
| Unterschiede der Web-Engines | Browsertests mit Chromium und WebKit; CI auf drei Systemen |
| Umstellung auf SQLite größer als gedacht | Modul für Modul, zuerst die Tests umstellen |
| Große Bibliotheken | inkrementelles Hochladen, Namen aus Prüfsummen |
| Platz beim Hoster für die Notfallsicherung | Größe anzeigen; Originale wahlweise ausnehmen |
| Ein Rechner, eine Person | Abgleich zwischen Werkstätten frühestens nach 1.0.0 |
| Unsignierte Programme | F2 |
| Lizenzen in den Bäumen von Tauri und `keyring` | `cargo deny` vor jeder Aufnahme; für Linux das reine Rust-Backend von `keyring` |
| Der Umfang wächst wieder | Abschnitt 3.2 gilt fest; Neues nur mit eigener Entscheidung |

## 11 Nächste Schritte

1. F1 bis F5 beantworten (F4 jetzt, die übrigen bis zur jeweiligen Phase).
2. Werkzeuge installieren, Repository holen, Phase 0 beginnen.
3. Phase 0 als erster Entwurfs-Pull-Request von `fassung-1.0.0`.

## 12 Umsetzung: SQLite und Übergang

Festgelegt beim Umbau des Kerns (Dezember 2026).

**Schema.** Statt des Entwurfs in 5.1 übernimmt `migrationen/0001_grundlage.sql` das Schema von
0.29.0 Tabelle für Tabelle, ohne die weggefallenen Bereiche (3.2) und ohne alle Spalten zu Konten
und KI. So bleibt der übernommene Code nah am Original und seine Tests gelten weiter. Neue Tabellen
(`webspace`, `briefe`, `abgleiche`, `sicherungen`) kommen mit ihren Phasen als eigene Migrationen.
`protokoll` ersetzt `audit` und `ereignisse`: Jeder ändernde Befehl hinterlässt dort einen Eintrag
(Art `befehl`, `befehle::ausfuehren`), ebenso jede ändernde Anfrage an `/api/…` außer
`/api/befehl` (Art `anfrage`: Hochladen in die Bibliothek, Logo, Favicon; `web.rs`) und was das
Programm von selbst tut und Folgen hat (Art `automatisch`: Texte nach der Frist im Papierkorb
endgültig löschen, geplante Sicherungen). `db::ereignis` gibt es nicht mehr. Der Verlauf eines
Texts (`text_ereignisse`) bleibt.

**Regeln für SQL** (auch in `src/db.rs`):

| PostgreSQL | SQLite in Publisher |
|---|---|
| `timestamptz` | TEXT in UTC mit genau sechs Nachkommastellen (`Zeitpunkt`); „jetzt“ ist `db::JETZT`, in Vorgaben `strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')` |
| `now() - interval '30 days'` | den Zeitpunkt in Rust rechnen und binden, oder `strftime(…, 'now', '-30 days')` |
| `uuid` | BLOB mit 16 Bytes (`Uuid` bindet und liest sqlx so); als Text nur in Rust |
| `jsonb` | TEXT mit `CHECK (json_type(…))`; lesen mit `json_each`, `json_extract`, `json_type`; in `json_object` und `json_array` eine Spalte mit `json(spalte)` einbetten, sonst wird sie zur Zeichenkette |
| `jsonb_agg`, `jsonb_build_object`, `jsonb_object_agg`, `@>` | `json_group_array` (mit `ORDER BY` im Aufruf), `json_object`, `json_group_object`, `EXISTS (SELECT 1 FROM json_each(…) WHERE …)` |
| Kennungen als Text in JSON | `unhex(value, '-')` |
| `= ANY($1)` mit einer Liste | `IN (SELECT value FROM json_each($1))` mit `db::liste`, für Kennungen `IN (SELECT unhex(value) FROM json_each($1))` mit `db::kennungen` |
| `unnest(…)` für viele Zeilen | Schleife in derselben Transaktion |
| `boolean` | INTEGER 0 oder 1; `bool` bindet und liest sqlx so |
| `text[]` | JSON-Liste als TEXT, gelesen als `sqlx::types::Json<Vec<…>>` |
| `bytea` | BLOB |
| `FOR UPDATE`, `pg_advisory_xact_lock` | entfallen: jede Transaktion, die schreibt, beginnt mit `db::schreiben` (`BEGIN IMMEDIATE`) und hält die Schreibsperre der Datei vom ersten Lesen an. Nie `begin()` für eine Transaktion, die schreibt |
| `ILIKE`, `lower()` mit Umlauten | `lower()` und `LIKE` kennen nur ASCII: Suchen in Rust filtern (eine Website ist klein); sortieren mit `COLLATE natuerlich` (wie im Wörterbuch: Umlaute wie ihr Grundbuchstabe, ohne Groß- und Kleinschreibung; `db::natuerlich`) |
| `btrim`, `string_agg` | `trim`, `group_concat` |
| Trigger in PL/pgSQL | Trigger mit `RAISE(ABORT, …)`; wo eine Regel eine rekursive Abfrage braucht (Ordnerbaum), prüft der Code in der Transaktion |
| `tsvector` | FTS5 (`medien_suche`, `unicode61 remove_diacritics 2`), von Triggern gepflegt |
| Sequenzen | `INTEGER PRIMARY KEY` (mit `AUTOINCREMENT`, wo Nummern nie wiederkehren dürfen) |
| Name der verletzten Regel | SQLite nennt keinen Namen, sondern Tabelle und Spalten (`UNIQUE constraint failed: texte.slug`); unterscheiden über `message()` oder vorher prüfen |

`RETURNING`, `ON CONFLICT … DO UPDATE`, `NULLS LAST`, `UPDATE … FROM` und `$1`-Platzhalter gehen
unverändert.

**Ohne Konten.** Es gibt keine Stufen, Sitzungen, CSRF-Marken und keine Angaben, wer etwas getan
hat (`autor_id`, `von`, `Wer`). Ein Befehl steht mit `lesen("name")` oder `schreiben("name")` im
Verzeichnis seines Bereichs. Ändernde Anfragen an `/api/…` und `/admin/…` schützt der Kopf
`X-Publisher-Api` (`web.rs`); die Vorschau des veröffentlichten Stands nimmt das Passwort
geschützter Seiten wie die Website ohne ihn an. Die Website verlinkt keine Anmeldung mehr.

**Übergang bis Phase 2 (beendet am 5. Dezember 2026).** Die öffentliche Darstellung über den
Router (`website/oeffentlich.rs`) blieb, bis `statik` sie ablöste: als Vorschau des
veröffentlichten Stands unter `/`, ohne Wartung, Bremse, Konten und ohne das Absenden des
Kontaktformulars (das übernimmt in Phase 3 der Briefkasten). Sie ist entfallen, mit ihr die
Passwortformulare und Cookies; ihre Tests prüfen jetzt die erzeugte Ausgabe (12.2, Umsetzung).

**Sicherungen bis Phase 4.** Eine Sicherung ist jetzt ein age-verschlüsseltes tar.gz unter
`<website>/sicherungen/` mit einem Abzug der Datenbank (`VACUUM INTO`) und den Dateien (Format 2;
Sicherungen aus `pg_dump` lehnt Publisher mit einer klaren Meldung ab). Der Zeitplan stammt noch
vom Server (täglich oder sonntags zwischen 1 und 5 Uhr); ein Rechner, der nachts aus ist, sichert
so nie. Phase 4 ersetzt ihn: fällig nach Ablauf des Rhythmus, sobald die Werkstatt läuft. Ebenso
offen: Wiederherstellen als Befehl und eine Sperre über mehrere Prozesse (Phase 4), die Sprache der
Oberfläche je Werkstatt statt je Website (Phase 1, mit dem Wechsel zwischen Websites).

**Prüfung und Veröffentlichung bis Phase 5.** `pruefen.yml` prüft ab Phase 0 den Workspace (Kern
und `werkstatt/`) unter Linux, Windows und macOS, dazu `cargo deny` für alle drei Systeme, die
Oberfläche und den Briefkasten. Die Browserabläufe kommen mit Phase 1 gegen den Prüfserver zurück.
`veroeffentlichen.yml` entfällt bis Phase 5: Sie baute das Abbild und das Paket des Servers, die es
nicht mehr gibt. Phase 4 bringt die Updates mit Signatur, Phase 5 die Installationspakete der
Werkstatt.
Der Branch-Schutz von `main` nennt noch die alten Prüfungen (etwa „Browserablauf (echter Server)“);
ihn passt der Betreiber an (AGENTS.md: der Agent ändert ihn nicht).

### 12.1 Phase 1: Werkstatt mit mehreren Websites

Festgelegt am 4. Dezember 2026 (freie Hand des Betreibers; er kann jeden Punkt ändern).

**Wurzel.** Die Werkstatt hat einen Ordner im Programmdatenordner (2.2): darin `werkstatt.json` und
`websites/<kennung>/`. Die Kennung entsteht beim Anlegen aus dem Namen (Kleinbuchstaben, Ziffern,
Bindestrich, Umlaute umschrieben, höchstens 40 Zeichen, bei Gleichheit mit Zähler) und ändert sich
nie; Umbenennen ändert nur den Namen in der Datenbank der Website. Kein Pfad kommt je aus einer
Eingabe der Oberfläche, nur Kennungen, die die Werkstatt selbst vergeben und gefunden hat.

**`werkstatt.json`** (unteilbar geschrieben, keine Geheimnisse): Format, Sprache der Oberfläche,
zuletzt geöffnete Website, öffentlicher Empfänger des Wiederherstellungsschlüssels. Die Sprache der
Oberfläche gilt damit für die Werkstatt, die Sprache der Website (E3) bleibt bei der Website.

**Ein Wiederherstellungsschlüssel je Werkstatt.** Die Einrichtung legt die erste Website an (Name,
Adresse, Sprache, Theme) und erzeugt den Schlüssel; die Oberfläche zeigt ihn einmal, mit
Druckansicht, und fragt nach, ob er notiert ist. Jede Website übernimmt den Empfänger in ihre
Einstellung der Sicherung, auch eine später angelegte. So genügt ein Blatt Papier für alle
Websites. Ein neuer Schlüssel gilt für alle Websites; ältere Sicherungen bleiben mit dem alten lesbar.

**Router der Werkstatt** (`werkstatt::app`) vor dem Router der Website:

- `/api/werkstatt`: Befehle der Werkstatt (Stand, Einrichtung, Websites anlegen, öffnen,
  umbenennen, entfernen, Sprache der Oberfläche), mit derselben Pflicht zu `X-Publisher-Api`;
- `/admin/…`: die Oberfläche, auch wenn noch keine Website offen ist (Einrichtung);
- alles andere an den Router der geöffneten Website; ohne Website antwortet `/api/…` mit 409
  (`keine_website`).

**Wechseln.** Die Werkstatt öffnet die neue Website ganz (Datenbank, Migrationen, Hintergrund),
bevor sie umschaltet; schlägt das fehl, bleibt die bisherige offen. Danach endet der Hintergrund der
alten Website, ihre Datenbank schließt, sobald laufende Anfragen fertig sind. Die Oberfläche lädt
nach dem Wechsel neu; was sie lokal merkt (Ansichten, Suchbereiche), gilt je Website.

**Entfernen** löscht nichts: Der Ordner wandert nach `<wurzel>/entfernt/<kennung>-<zeitpunkt>/`,
und die Oberfläche nennt den Ort. Endgültig löscht der Betreiber selbst. Die geöffnete Website lässt
sich nicht entfernen.

**Schlüsselbund** (`schluesselbund`): `keyring-core` mit den Speichern des Systems
(`windows-native-keyring-store`, `apple-native-keyring-store`, unter Linux
`zbus-secret-service-keyring-store` in reinem Rust). Einträge heißen „SlowAutomatics Publisher“,
Konto `<Kennung der Website>/<Name>`, wobei die Kennung eine UUID ist, die die Website beim Anlegen
erhält (nicht der Ordnername, damit eine wiederhergestellte Website ihre Einträge wiederfindet).
Tests und der Prüfserver nutzen einen Speicher im Arbeitsspeicher. In Phase 1 prüft die Diagnose,
ob der Schlüsselbund erreichbar ist (Probe schreiben, lesen, löschen); die Schlüssel selbst
(Stand, Briefkasten, SSH) entstehen mit den Phasen, die sie brauchen, zusammen mit ihrem Platz in
der Sicherung.

**Prüfserver** (`publisher-pruefserver <ordner> [port]`): bedient den Router der Werkstatt mit dem
Ordner als Wurzel. Die Browsertests beginnen mit einem leeren Ordner, also mit der Einrichtung.

#### Umsetzung (Stand 4. Dezember 2026)

Umgesetzt wie oben, mit diesen Entscheidungen im Einzelnen:

- **Befehle der Werkstatt:** `werkstatt_stand`, `werkstatt_einrichten`, `werkstatt_sprache_setzen`,
  `werkstatt_schluessel_erneuern`, `werkstatt_website_anlegen`, `werkstatt_website_oeffnen`,
  `werkstatt_website_entfernen`. Einen eigenen Befehl zum Umbenennen gibt es nicht: Der Name steht
  in der Datenbank der Website und ändert sich unter Website › Einstellungen; `werkstatt_stand`
  liest ihn von dort.
- **Kopf `X-Publisher-Website`:** Jede Anfrage der Oberfläche nennt die Website, für die sie geladen
  wurde. Passt sie nicht zur geöffneten, antwortet der Kern 409 `andere_website`, ohne die Anfrage
  weiterzugeben; die Oberfläche bietet „Neu laden“ an. So landet nach einem Wechsel nichts aus einem
  zweiten Fenster in der falschen Website.
- **Sprache vor der Einrichtung:** `werkstatt_sprache_setzen` geht auch ohne Website; die Wahl steht
  in `werkstatt.json` und gilt danach für die Einrichtung selbst.
- **Druckblatt des Schlüssels:** Es zeigt den Schlüssel in Fünfergruppen. Die Wiederherstellung
  (Phase 4) muss deshalb einen Schlüssel mit Leerzeichen und Zeilenumbrüchen annehmen.
  `window.print` im Fenster unter macOS (WKWebView) wird in Phase 5 mit den Installationspaketen
  geprüft.
- **Schlüsselbund:** unter macOS mit dem Merkmal `keychain` (Schlüsselbund der Anmeldung; `protected`
  bräuchte ein signiertes Programm, frühestens Phase 5), unter Linux zbus mit `async-io` und
  RustCrypto (keine C-Bibliotheken, kein tokio-Kontext nötig, docs/ABHAENGIGKEITEN.md). Solange in
  Phase 1 noch keine Schlüssel dort liegen, meldet die Diagnose einen gesperrten Schlüsselbund als
  Warnung, nicht als Fehler.
- **Attrappe:** Sie bildet die Werkstatt nach (`?einrichtung` leer, `?neu` mit Beispielwebsite).
  `A.testAendern` ruft vorher die Haken in `A.vorAenderung`, damit Bereiche ihren Stand festlegen,
  bevor ein Test ihn ändert (etwa den veröffentlichten Stand der Website). Ihre Liste kennt acht der
  neun Themes; die Abläufe brauchen das neunte nicht.
- **Abnahme:** `werkzeuge/browserablauf.sh` startet den Prüfserver in einem leeren Ordner und spielt
  `tests/oberflaeche/kern.py`: Einrichtung (der Wiederherstellungsschlüssel steht danach in keiner
  Antwort, keinem Speicher des Browsers und keiner Datei), Schreiben (die Editorabläufe), Website
  (Entwurf, Veröffentlichen, Themes, geschützter Beitrag) und Bibliothek (`bibliothek_echt.py`:
  Erkennung am Inhalt, Vorschau aus dem Kern, gleiche Bytes, Suche im Inhalt, Stern, Papierkorb).
  Die CI spielt ihn in Chromium und WebKit (Job „Kernablauf mit Prüfserver“).

### 12.2 Phase 2: Statische Website

Festgelegt am 4. Dezember 2026 (freie Hand des Betreibers; er kann jeden Punkt ändern).

**Ein Renderer, zwei Arten der Ausgabe.** Die Renderer bleiben, wie sie sind; `Umgebung` erhält
eine Art der Ausgabe. „Server“ ist das Verhalten bis heute und lebt nur so lange, bis die Tests
umgestellt sind (entfernt am 5. Dezember 2026, siehe Umsetzung). „Statisch“ ist das Neue: Adressen mit Schrägstrich, Namen mit Prüfsumme, `<link>`
statt `<style>`, CSP als `<meta>`. `statik` zählt aus dem Stand auf, welche Seiten es gibt, lässt sie
rendern und schreibt den Ordner. Am Ende der Phase entfallen `website/oeffentlich.rs`, die Cookies
für Passwörter und der Weg über `/` (Abschnitt 12, Übergang).

**Adressen.** Jede Seite ist ein Ordner mit `index.html`, jede Adresse endet mit `/`.

| bisher | statisch |
|---|---|
| `/`, `/<seite>` | `index.html`, `<seite>/index.html` |
| Listen mit `?seite=n` | `<liste>/seite/<n>/index.html` ab n = 2, für die Startseite `seite/<n>/` |
| `/beitraege/<slug>`, `/kategorie/<s>`, `/tag/<s>` | dieselben Pfade mit `index.html` |
| `?einbettung=<block>` | `<seite>/einbettung/<block>/index.html`: dieselbe Seite mit geladenem Rahmen |
| `/medien/<sha>` | `medien/<sha>-<breite>.<endung>` (Bilder ohne Metadaten und Logos; ab E23 keine Varianten) |
| `/theme/<name>.css?v=…` | `theme/<name>-<sha>.css`, Schriften `theme/schriften/<name>-<sha>.woff2` |
| Favicon aus der Tabelle | `favicon.png` in der Wurzel, die quadratische PNG-Datei des Betreibers, verlinkt als `icon` und `apple-touch-icon` (bis E23 feste Namen für berechnete Größen: `favicon.ico`, `favicon-32.png`, `icon-192.png`, `icon-512.png`, `apple-touch-icon.png`) |
| – | `404.html`, `feed.xml`, `sitemap.xml`, `robots.txt`, `suche/index.html`, `suche.json`, `.htaccess` |

Kein Abfrageteil (`?…`) und keine Weiterleitung mehr. `seite`, `suche` und `einbettung` kommen zu
den reservierten Adressen. Eine Seite, die schon so heißt, muss vor dem Veröffentlichen umbenannt
werden.

**Eine Sprache (E3).** `statik` rendert nur die Hauptsprache. Ein Text erscheint in ihrer Fassung,
sonst im Original. Es gibt keine Umschalter und kein `?fassung=`. Die Sprachfelder des Stands
bleiben.

**Theme und eigene Farben.** Was heute in `<style>` steht, kommt in `theme/website-<sha>.css`:
eigene Farben, Kontrast der Knöpfe, tiefe Farben und die Klassen für Bildausschnitt und
Spaltenbreite. Die Datei entsteht aus dem Stand vor dem ersten Rendern, damit jede Seite ihren
Namen kennt. `basis.css` geht als Kopie mit umgeschriebenen `url()` der Schriften hinaus, die
Quelle bleibt unverändert.

**Eingefrorene Dateien.** Zwei Änderungen sind nötig. `basis.js` erkennt die neuen Namen der Bilder
(Lightbox: `/medien/<sha>-<breite>.<endung>`, in entschlüsselten Inhalten nur
`data:image/(jpeg|png|gif|webp);base64,…`) und bindet Inhalte nach, die erst nach dem Entschlüsseln
erscheinen: Wer sie einsetzt, löst `publisher:inhalt` aus, dann laufen „lightbox“ und „einbettung“
noch einmal, nur unter diesem Element. Einbettungen in verschlüsselten Inhalten bringen ihren Rahmen
in `<template class="einbettung-vorlage">` mit, es gibt dafür keine eigene Seite. Die Klasse
`ki-marke` entfällt, das Schloss trägt nur noch `schutz-marke` und `schutz-symbol`, alle übrigen
Regeln zur KI-Kennzeichnung entfallen. Die Prüfsummen in `tests/themes_020.rs` werden neu
eingetragen. Vorher belegen Bildschirmfotos aller Themes in beiden Gestaltungen, dass sich vor und
nach der Änderung kein Pixel unterscheidet.

**Sicherheitsköpfe.** Ein Modul liefert die Köpfe für `.htaccess` und für die Vorschau.

- Jede Seite trägt 6.3 als `<meta>`, ohne `frame-ancestors` (der Browser ignoriert es dort und
  meldet es in der Konsole) und mit `frame-src` genau für die Anbieter dieser Seite.
- Der Kopf in `.htaccess` trägt 6.3 mit `frame-src` für alle Anbieter der Website. Weil der Browser
  beide Richtlinien anwendet, gilt je Seite die engere. Das kommt ohne `<If>` aus, das LiteSpeed nur
  teilweise kennt.
- Weiterleitung auf HTTPS, HSTS und `upgrade-insecure-requests` erst, wenn die Werkstatt HTTPS
  geprüft hat (Phase 3).
- In Phase 2 verweigert `.htaccess` jedes Skript, auch `briefkasten.php`. Die Ausnahme kommt mit dem
  Briefkasten.

**Ausgabe.** Unter `<website>/ausgabe/`:

```
aktuell                         Name des gültigen Ordners (unteilbar ersetzt)
<nummer>-<sha8>/web/…           Web-Ordner
<nummer>-<sha8>/publisher/      stand.json, .htpasswd (wahlweise)
.bau-<zufall>/                  im Bau; beim Start gelöscht
```

`<sha8>` stammt aus `stand.json`, damit ein Neubau derselben Veröffentlichung (etwa nach einem
Update) einen eigenen Ordner erhält. Es bleiben der aktuelle Ordner und der zuletzt hochgeladene,
den Phase 3 für den Unterschied braucht. Gebaut wird nach dem Commit der Veröffentlichung, unter
derselben Sperre wie das Aufräumen der Ablage. Schlägt der Bau fehl, gilt die Ausgabe als veraltet:
Die Oberfläche sagt es und bietet „Neu erzeugen“ an. Die Ausgabe gehört nicht in die Sicherung,
sie entsteht aus der Datenbank neu.

Vor dem Ablegen prüft `statik` jede Seite mit dem Tokenizer von html5ever, so wie ein Browser liest.
Ein Fehler bricht den Bau ab: eine Endung, die nicht in den Web-Ordner gehört, `<style>`, ein Skript
ohne Datei oder außerhalb von `theme/`, `style=`, `on…=`, `javascript:` und jede Seite ohne genau
eine Richtlinie nach 6.3. Verweise ins Leere und fehlende Anker sind Warnungen, weil sie aus
Eingaben stammen können; die Abnahme verlangt null. Links im Fließtext bekommen beim Bau ihren
Schrägstrich.

**Gleiche Eingabe, gleiche Bytes.** Das Jahr im Copyright stammt aus dem Zeitpunkt der
Veröffentlichung, nicht aus der Uhr. Was bisher live aus Tabellen kam (Favicon, Publisher-Hinweis,
Zugriff), bleibt außerhalb des Stands und geht als Eingabe in den Bau ein. Ändert es sich, baut die
Werkstatt sofort neu, ohne neue Veröffentlichung. `statik.bau` merkt sich eine Kennung aller
Eingaben; weicht sie ab, ist die Ausgabe veraltet. Das Kontaktformular folgt mit dem Briefkasten
(Phase 3); bis dahin steht an seiner Stelle der Hinweis aus Phase 1. Salze und bcrypt entstehen
beim Setzen eines Passworts, nie beim Bauen. Dateien werden nach Pfad sortiert. Ein Test baut
zweimal und vergleicht jedes Byte.

**`stand.json`** (in `publisher/`) ist kompaktes JSON mit fester Reihenfolge. Die Signatur ist das
letzte Feld:

```
{"format":1,"website":"<uuid>","veroeffentlichung":12,"erstellt":"…","programm":"1.0.0",
 "schluessel":"<Ed25519, base64>","dateien":[{"pfad":"index.html","groesse":1234,"sha256":"…"},…],
 "signatur":"<base64>"}
```

Signiert sind die Bytes vor `,"signatur":"` mit angehängtem `}`. So prüft man byteweise, ohne JSON
neu zu schreiben, und es bleibt eine Datei, die unteilbar hochgeht. Die Liste enthält jede Datei
des Web-Ordners samt `.htaccess`, aber nicht `stand.json` selbst.

**Standschlüssel** (Ed25519, `ed25519-dalek`): Er entsteht beim ersten Bau und liegt im
Schlüsselbund (`<uuid>/standschluessel`). Der öffentliche Teil steht in der Datenbank der Website;
geprüft wird immer gegen diese Kopie, nie gegen die auf dem Server. Fehlt der private Teil, obwohl
der öffentliche bekannt ist, bricht der Bau mit einer klaren Meldung ab. Er erzeugt nie stillschweigend
einen neuen Schlüssel, sonst schlüge der Abgleich (Phase 4) Alarm. Einen neuen Schlüssel gibt es
nur als eigenen Schritt.

**Verschlüsselte Beiträge und Seiten (E12).** Geschützte Seiten werden wie Beiträge behandelt;
eine eigene `.htaccess` je Ordner gäbe es nur bei Apache.

- Beim Setzen eines Passworts (mindestens 12 Zeichen, die Oberfläche schlägt eine Passphrase vor)
  entstehen ein zufälliges Salz und `K = PBKDF2-SHA-256(Passwort, Salz, 600 000)`. Salz und `K`
  liegen im Schlüsselbund (`<uuid>/inhalt-<kennung>`), das Passwort nirgends. Der Stand trägt nur noch
  „geschützt“ und „Kurzbeschreibung zeigen“.
- Im Ordner steht die Seite wie sonst, ihr Inhalt aber als `<section class="verschluesselt"
  data-salz data-runden data-iv data-inhalt>` mit einem Formular, dessen Feld keinen `name` hat
  (das Passwort kann so nie in eine Adresse geraten). Dazu kommt `theme/entschluesseln-<sha>.js`.
- Klartext ist JSON mit dem HTML des Inhalts und den Schlüsseln seiner Bilder. AES-256-GCM, die
  Zusatzdaten `publisher/1|<pfad>` binden ihn an seine Adresse.
  `IV = HMAC-SHA-256(K, "iv|" + pfad + "|" + SHA-256(klartext))`, davon 12 Bytes. Gleicher Inhalt
  gibt so gleiche Bytes, anderer Inhalt einen anderen IV.
- Das Skript nutzt Web Crypto und fügt über `DOMParser` ein, nie über `innerHTML`. Danach meldet es
  `publisher:inhalt`, damit Lightbox und Menü nachbinden. Den abgeleiteten Schlüssel merkt es sich
  in `sessionStorage` bis zum Schließen des Tabs (wie bisher das Cookie).
- Bilder, die nur in geschützten Inhalten vorkommen, gehen nur verschlüsselt hinaus
  (`medien/<sha>.bin`, AES-GCM, der IV steht im verschlüsselten Inhalt). Das Skript macht daraus
  `data:`-Adressen, die `img-src 'self' data:` erlaubt.
- Einbettungen in verschlüsselten Inhalten haben keine Seite mit geladenem Rahmen: Der Rahmen liegt
  als `<template class="einbettung-vorlage">` im Inhalt, `basis.js` setzt ihn nach dem Klick ein. Die
  Richtlinie der Seite nennt den Anbieter in `frame-src` offen (SICHERHEIT 13). Links auf
  entschlüsselte Bilder zeigen das Bild ohne Link (ab Etappe 3 von docs/VEREINFACHUNG.md gibt es
  keine Großansicht mehr).
- Schutz aus Phase 1 (Argon2-Hash) lässt sich nicht umrechnen. Solche Inhalte melden „Passwort neu
  setzen“, und das Veröffentlichen verweigert sie, bis es gesetzt ist. Nie geht etwas im Klartext
  hinaus. Dasselbe gilt, wenn der Schlüssel im Schlüsselbund fehlt, und für einen Schutz ganz ohne
  Passwort.
- Geprüft im Browser: `tests/oberflaeche/statik_tresor.py` öffnet in Chromium und WebKit (CI) jeden
  Tresor in jedem Theme, mit Bildern, Einbettung und Neuladen.
- Die Schlüssel der Inhalte sind eine neue Zeile in SICHERHEIT 11 und gehören in die Sicherung,
  damit eine Wiederherstellung nicht jedes Passwort neu verlangt.

**Passwort für die ganze Website (E13).** Mindestens 12 Zeichen, gespeichert als bcrypt-Hash
(Kosten 12), berechnet beim Setzen, höchstens 72 Bytes (mehr liest bcrypt nicht). Den Benutzernamen
wählt der Betreiber, Vorgabe `gast`; Website › Einstellungen › Zugriff zeigt beides mit Vorschlag. Bisherige
Argon2-Hashes entfallen; das Passwort muss neu gesetzt werden. `.htpasswd` liegt in `publisher/`.
`.htaccess` verlangt die Anmeldung mit `AuthUserFile`, dessen absoluten Pfad erst der Webspace
kennt (Phase 3). Bis dahin ist die Ausgabe mit Passwort „nicht hochladbar“. `robots.txt` sperrt
dann alles.

**Vorschau in eigener Herkunft (SICHERHEIT 10).** Die Werkstatt meldet ein zweites Protokoll
`vorschau` an, unter Windows `http://vorschau.localhost/`, sonst `vorschau://localhost/`. Der
Prüfserver öffnet dafür einen zweiten Port.

- Der Router dort kennt nur GET und HEAD, kein `/api`. Er liefert `ausgabe/<aktuell>/web` mit den
  Köpfen aus `statik`, nur `frame-ancestors` nennt die Werkstatt.
- Die Vorschau des Entwurfs zieht von `/admin/vorschau/website` nach `/_entwurf/…` auf diese
  Herkunft. Der Unterstrich trennt sie von jeder Seite: Seitenadressen bestehen nur aus
  Kleinbuchstaben, Ziffern und Bindestrichen, eine Seite `/entwurf/` bleibt also möglich.
- `frame-src` der Oberfläche nennt diese Herkunft.
- „Zur Website“ öffnet bis Phase 3 die Vorschau des veröffentlichten Stands.

**Suche (E19).** `suche.json` enthält je Text Titel, Anriss, Datum, Kategorie, Tags und Adresse.
Geschützte Texte erscheinen nur mit Titel, mit Kurzbeschreibung, wenn sie gezeigt werden darf. Die
Seite `/suche/` liest `?q=` mit `theme/suche-<sha>.js`, ohne `innerHTML`. Zugang: das neue Menüziel
`suche`, das der Betreiber wie eine Seite in Kopf- oder Fußmenü setzt.

- Umgesetzt in `website/darstellung/suche.rs` und `themes/suche.js`. Der Index entsteht aus
  derselben öffentlichen Sicht wie die Seiten, neueste Texte zuerst. Ein geschützter Text trägt
  Titel, Adresse, Datum und `geschuetzt: true`, den Anriss nur mit `kurzZeigen`, und weder
  Kategorien noch Schlagworte; die Suche findet ihn also nur über den Titel.
- Das Skript lädt den Index beim ersten Suchen (`connect-src 'self'`) und nimmt nur Adressen an,
  die mit genau einem `/` beginnen. Es sucht ohne Groß- und Kleinschreibung und ohne Akzente; jedes
  Wort muss vorkommen, Treffer im Titel stehen vorn, höchstens 50. Die Suche bleibt per
  `history.replaceState` in der Adresse. Ohne Skript sagt die Seite, warum nichts geschieht.
- `/suche/` trägt `noindex` und steht nicht in der Sitemap. Die Prüfung des Baus folgt auch
  `data-index`, ein falscher Pfad zum Index ist also ein toter Verweis.
- Die Vorschau des Entwurfs kennt `/_entwurf/suche/` und `/_entwurf/suche.json` mit Adressen unter
  `/_entwurf/`. Eine Kachel kann nicht zur Suche führen. Ersatzadresse für eine Seite ohne Namen ist
  jetzt `/neue-seite`, weil `/seite` reserviert ist.

**Neu erzeugen.** `website_veroeffentlichung` meldet die Lage der Ausgabe (`ausgabe`: Ordner,
veraltet, Fehler, Warnungen, nicht hochladbar). Website › Veröffentlichen zeigt einen veralteten
oder fehlgeschlagenen Bau mit „Neu erzeugen“ (`website_neu_erzeugen`, baut aus der letzten
Veröffentlichung), die Warnungen des Baus aufklappbar und „nicht hochladbar“ mit Grund; die
Übersicht führt die Ausgabe als eigene Prüfzeile.

**Umsetzung (Stand 5. Dezember 2026).**

- Die Werkstatt liefert keine Website mehr aus: `website/oeffentlich.rs` ist entfallen, unbekannte
  Adressen enden mit 404, `/` führt zur Oberfläche. Bilder der Veröffentlichung, Logos und das
  Favicon zeigt die Oberfläche über `/api/website/kopie/<sha>`, `/api/website/logo/<sha>` und
  `/api/website/favicon/favicon.png` (`website/kopien.rs`, BEFEHLE.md).
- Die Tests des Servers lesen die erzeugte Ausgabe (`tests/gemeinsam/statisch.rs`): Seiten über die
  Vorschau, verschlüsselte Inhalte geöffnet wie im Browser (PBKDF2, AES-GCM), dazu `.htaccess` und
  `publisher/`. Jede Seite durchläuft dabei die Prüfung der CSP (keine Inline-Stile, keine
  Inline-Skripte, keine Handler `on…=`, keine `javascript:`-Adressen, nur eigene Quellen).
- Gefunden und behoben: Die Ausgabe kopierte auch Bilder, die nur Fassungen anderer Sprachen
  zeigen; jetzt nur, was die Hauptsprache zeigt (`stand::medien_der_hauptsprache`). Eine
  geschützte Blogseite verlinkte weitere Seiten, die es im Tresor nicht gibt; sie trägt jetzt alle
  Texte auf einer Seite.
- Bilder verschlüsselter Inhalte gehen nur in einer Größe hinaus, ohne kleinere Fassungen und ohne
  `srcset` (E12, SICHERHEIT 6.1); ab E23 gilt das für alle Bilder. Seiten mit Einbettungen schützt in `.htaccess` eine Regel, die
  Aufrufe von außen auf `…/einbettung/<block>/` zur Seite ohne Rahmen leitet (SICHERHEIT 6.2); die
  Vorschau tut dasselbe.
- Die Vorschau des Entwurfs (`/_entwurf/…`) zeichnet seit dem 5. Dezember 2026 auf die statische
  Art, mit denselben Methoden wie der Bau (`ausgabe::dokument_unter` neben `ausgabe::dokumente`).
  Sie zeigt, was die nächste Veröffentlichung hochlüde: eine Sprache (E3), Adressen mit `/` am
  Ende (ohne: 301 wie `mod_dir`), Listen unter `<liste>/seite/<n>/`, Einbettungen unter
  `…/einbettung/<block>/` (von außen zur Seite ohne Rahmen), die Richtlinie als `<meta>`, Farben und
  Bildregeln in `website.css`, Theme-Dateien und Schriften mit Prüfsumme im Namen, Bilder als
  `medien/<sha256>-<breite>.<endung>`. Sprachvorsatz, `?fassung=`, `?seite=` und `?einbettung=`
  gibt es dort nicht mehr. Die Unterschiede zum Bau: kein Feed, keine Sitemap, kein `robots.txt`
  (sie bleiben in der Herkunft der Vorschau Sache der erzeugten Website), kein
  `upgrade-insecure-requests`, Bilder in voller Größe ohne `srcset`. Geschützte Seiten und Texte
  erscheinen mit Passwortfenster und leerem Tresor, dazu die Leiste „Inhalt ansehen“; mit
  `?inhalt=1` steht ihr Inhalt an der Stelle des Fensters, wie ihn `entschluesseln.js` einsetzt.
  Nimmt das Kontaktformular an, sagt eine Leiste, dass es erst auf der veröffentlichten Website
  sendet. Ein Test (`ausgabe::tests::eine_adresse_wie_der_bau`) zeichnet jede Datei jedes Stands
  aus `tests/vergleich/0.29.0` einzeln und vergleicht sie Byte für Byte mit dem Bau.
- Seit dem 5. Dezember 2026 gibt es nur noch die statische Art. Die Art „Server“ ist aus dem Code
  genommen: Sprachvorsatz, Website- und Textumschalter, `hreflang`, `x-default`, `?fassung=`,
  `?seite=`, `?einbettung=`, der Seitenstil in `<style>` und das Favicon mit `?v=`. `Umgebung`
  trägt `statisch: &Statisch` ohne `Option`, und auch die Unit-Tests der Darstellung zeichnen
  statisch. Vorher und nachher ergaben alle Stände aus `tests/vergleich/0.29.0`, je mit und ohne
  angenommenes Kontaktformular, dieselben 980 Dateien Byte für Byte. Die Sprachdaten der
  Werkstatt (Fassungen im Stand, Lücken, Titel je Sprache in `ziele.rs`) bleiben.

**Abnahme.**

- **HTML-Vergleich mit 0.29.0:**
  - Ein Testprogramm im Stand `archiv-0.29.0` (in Docker mit PostgreSQL) legt einen reichen
    Beispielinhalt an, mit allen Themes und Gestaltungen, allen Bausteinen, Galerie, Einbettung,
    geschütztem Beitrag, Kategorien, Tags und mehreren Listenseiten.
  - Es veröffentlicht und schreibt Stand, Medien und das HTML jeder Adresse in
    `tests/vergleich/0.29.0/`.
  - `tests/vergleich_0290.rs` baut aus demselben Stand statisch und vergleicht nach festen
    Normalisierungen: Adressen, `<style>` gegen `<link>`, die neue `<meta>`-CSP.
  - Jeder verbleibende Unterschied steht mit Grund in `tests/vergleich/UNTERSCHIEDE.md`.
- **Verweisprüfung:** Jeder Verweis (`href`, `src`, `#anker`) jeder Seite zeigt auf eine
  Datei oder ein Ziel des Ordners; `srcset` ist ab E23 selbst ein Fehler.
- **CSP-Test:**
  - Je Seite stimmt die `<meta>`-CSP.
  - Keine Seite enthält `<style>`, `<script>` ohne `src`, `style=`, `on…=` oder `javascript:`.
  - Skripte kommen nur aus `theme/*-<sha>.js`.
  - Dazu öffnen Chromium und WebKit (CI) jede Seite und melden keinen Verstoß gegen die Richtlinie.
- **Kanarienvogel (SICHERHEIT 14):** Ein Merkwort steht in unveröffentlichten Texten und Revisionen,
  in geschützten Inhalten, in Metadaten von Bildern und in jedem Passwort. Nach dem Bau enthält
  keine Datei der Ausgabe es. Außerdem gilt:
  - nur erlaubte Endungen;
  - kein Schlüsselmaterial;
  - in Phase 2 keine `.php`.

**Stand der Abnahme (5. Dezember 2026).** Alle vier Teile sind unter Windows grün. Den Rundgang in
WebKit zeigt erst die CI.

- **HTML-Vergleich:** `werkzeuge/vergleich-0290/ausfuehren.sh` hat den Export erzeugt: 11 Fassungen
  (neun Themes, Baldruin und Noga in zwei Gestaltungen) mit je 42 bis 43 Adressen. Geschützte
  Inhalte sind vor und nach dem Passwort dabei. `tests/vergleich_0290.rs` spielt jeden Stand ein,
  baut und vergleicht alle 468 Adressen Zeichen für Zeichen, auch die gesperrten Tresore und die
  geöffneten. Die Regeln der Seitenstile aus 0.29.0 ergeben zusammen genau `website.css`.
  `tests/vergleich/UNTERSCHIEDE.md` nennt jede Angleichung mit Grund. Gefunden hat der Vergleich
  nur Gewolltes: neue Adressen, Dateinamen mit Prüfsumme, die Richtlinie im `<meta>`, den
  Seitenstil als Datei, den entfallenen Link „Anmelden“, die Tresore, `robots.txt` und die neue
  Suche.
- **Verweisprüfung:** `statisch::verweise_pruefen` (tests/gemeinsam/statisch.rs) prüft im Test
  `statik::alle_themes_bauen_ohne_warnung` alle Seiten jeder Fassung, auch den Inhalt jedes
  geöffneten Tresors. Geprüft werden Adressen in `href`, `src`, `action`, `data-*` und
  `og:image` (`srcset` lehnt der Bau ab E23 ab): ohne Parameter, Seiten mit `/` am Ende, Anker auf eine vorhandene `id`. Dazu `url()`
  in den Stilen, Sitemap und Feed. Außerdem darf in `medien/` und `theme/` keine Datei liegen, auf
  die nichts verweist. Statt `html5ever` liest ein kleiner Parser in der Testhilfe die Elemente.
  Das HTML schreibt Publisher selbst, und `statik_abnahme::verweispruefung_findet_fehler` zeigt an
  eingebauten Fehlern jeder Art, dass die Prüfung sie findet.
- **CSP-Test:** Derselbe Test prüft jede Seite jeder Fassung mit `statisch::csp_pruefen`. Seiten
  einer Einbettung prüft `csp_pruefen_einbettung`: Der Rahmen kommt genau von einem Ursprung aus
  `frame-src`. `tests/oberflaeche/statik_rundgang.py` besucht in Chromium jede Seite jeder Fassung
  (435 Seiten). Ein kleiner Server liefert dabei aus wie Apache mit den Kopfzeilen der `.htaccess`.
  Das Skript öffnet die Tresore, klickt Einbettungen und sucht. Es gibt
  keinen Verstoß, keinen Skriptfehler, keine gescheiterte Anfrage und keine Anfrage nach außen.
  Gegenprobe von Hand: Ein eingebauter Inline-Stil fällt auf. In der CI läuft der Rundgang in
  Chromium und WebKit (Job „Kernablauf“).
- **Kanarienvogel:** `statik_abnahme::kanarienvogel` (siehe oben), grün.

### 12.3 Phase 3: Webspace und Briefkasten

Festgelegt am 5. Dezember 2026 (freie Hand des Betreibers; er kann jeden Punkt ändern).

**Bibliotheken (6.1, Lizenzen geprüft).** `russh` 0.66 und `russh-sftp` 4 für SFTP. Gerechnet wird
mit `ring`, nicht mit `aws-lc`: Dessen Lizenz hat OpenSSL-Teile, und sein Bau braucht CMake. SHA-1,
CBC und klassisches Diffie-Hellman bleiben aus; X25519, ML-KEM, ECDH, AES-GCM und
ChaCha20-Poly1305 bleiben an. Für die Briefe `crypto_box` 0.9 mit `seal`. Für die Selbstprüfung
`reqwest` mit `rustls` (ring) und `rustls-platform-verifier`: Zertifikate prüft das System wie im
Browser. Das sind 90 neue Pakete, alle unter erlaubten Lizenzen.

**Modul `schaufenster`.**

- `verbindung`: SSH und SFTP. Jeder Zugriff geht über eine Wurzel (Web-Ordner oder `publisher/`)
  und einen relativen Pfad, den `statik::pfad_sicher` annimmt; kein Pfad aus der Oberfläche
  erreicht den Server ungeprüft. Vor dem Schreiben prüft `lstat` jeden Teil des Wegs, eine
  Verknüpfung bricht ab. Bei jedem Verbinden muss `realpath` jeder Wurzel noch den gemerkten Pfad
  ergeben.
- `webspace`: Einrichtung und Einstellungen.
- `hochladen`: Unterschied und Übertragung.
- `pruefung`: Selbstprüfung über HTTPS (SICHERHEIT 6.4).
- `briefkasten`: Vorlage füllen, Schlüssel, Abholen.

Hochladen, Abholen und Prüfen derselben Website laufen nacheinander unter einer Sperre.

**Schema** (`migrationen/0003_webspace.sql`):

- `webspace`, eine Zeile: Rechner, Port, Benutzer, Anmeldung (`schluessel` oder `passwort`), der
  gemerkte Host-Schlüssel (OpenSSH-Form), Web-Ordner und `publisher/` als absolute Pfade, Lage von
  `publisher/` (`daneben` oder `innen`), HTTPS geprüft (Zeitpunkt), Briefkasten bereit (Zeitpunkt
  der letzten gelungenen Probe). Nie ein Passwort.
- `webspace_dateien`: was nach Wissen der Werkstatt auf dem Webspace liegt (Ort, Pfad, Größe,
  SHA-256). Eine Datei steht dort, sobald sie umbenannt ist. Daraus folgen Unterschied und
  Fortsetzen.
- `uebertragungen`: jeder Lauf mit Ordner, Beginn, Ende, Zahlen und Fehler.
- `briefkasten_schluessel`: Nummer, öffentlicher Teil, erstellt, abgelöst.
- `briefe`: Kennung, Dateiname auf dem Server (eindeutig), empfangen (Zeit des Servers), abgeholt,
  Seite, Sprache, Baustein, Name, E-Mail, Betreff, Nachricht, Einwilligung, gelesen.
- Die letzte Selbstprüfung steht in der Einstellung `webspace.pruefung`.

**Schlüssel im Schlüsselbund** (SICHERHEIT 11): `ssh-schluessel` (Ed25519), `sftp-passwort`,
`briefkasten-<nummer>` (X25519). In die Sicherung kommen sie mit Phase 4, zusammen mit
Standschlüssel und Inhaltsschlüsseln.

**Einrichten** (Website › Webspace), Schritt für Schritt:

1. Rechner, Port und Benutzer. Die Werkstatt verbindet sich und zeigt den Host-Schlüssel als
   `SHA256:…` mit seiner Art. Erst „Stimmt mit der Angabe des Hosters überein“ merkt ihn. Ein anderer
   Schlüssel bricht später jede Verbindung ab. Weiter geht es dann nur über „Neu verbinden“: Das
   vergisst den alten Schlüssel und zeigt den neuen wieder zum Vergleich.
2. Anmeldung. Vorgabe ist ein SSH-Schlüssel, den die Werkstatt erzeugt; sie zeigt den öffentlichen
   Teil zum Eintragen beim Hoster. Der Rückfall ist ein Passwort. Es kommt erst nach gelungener
   Anmeldung in den Schlüsselbund.
3. Web-Ordner wählen (Ordnerliste über SFTP). `publisher/` entsteht daneben, wenn der Ordner darüber
   beschreibbar ist und dort kein fremdes `publisher/` liegt; sonst innen als
   `.publisher-<16 Zeichen>`. Liegt schon etwas im Web-Ordner, zeigt die Werkstatt es. Erst nach
   Bestätigung verschiebt sie es nach `publisher/quarantaene/einrichtung-<zeit>/`. `.well-known`
   bleibt als gewöhnlicher Ordner, weil Hoster dort Zertifikate bestätigen; darin bleiben nur
   `acme-challenge/<token>` und `security.txt` (docs/SICHERHEIT.md › 9). In `publisher/` liegen ein Merkzeichen
   (`.publisher-website` mit der Kennung der Website), an dem die Werkstatt ihren Ordner
   wiedererkennt, und eine `.htaccess`, die alles verweigert.
4. Adresse. Sie kommt aus den Grunddaten der Website (`website.adresse`). Eine Probedatei im
   Web-Ordner zeigt, ob Ordner und Adresse zusammengehören und ob HTTPS mit gültigem Zertifikat
   antwortet. Danach wird sie gelöscht. Ohne HTTPS geht es weiter, aber die Übersicht zeigt es rot.

„Webspace trennen“ vergisst Zugang, Pfade und Dateiliste und entfernt das Passwort aus dem
Schlüsselbund. Der SSH-Schlüssel bleibt, bis man ihn ausdrücklich entfernt.

**Hochladen.** Es gehört zum Veröffentlichen (2.5) und läuft im Hintergrund mit Fortschritt.

- Voraussetzung: Die Ausgabe ist aktuell und hochladbar, und `stand.json` trägt eine gültige
  Signatur des Standschlüssels.
- Unterschied: Soll ist die Ausgabe. Ist ist die Tabelle `webspace_dateien`, ergänzt um die
  Auflistung der betroffenen Ordner auf dem Server (Name und Größe). Hoch geht, was fehlt, eine
  andere Größe hat oder laut Tabelle eine andere Prüfsumme. Gelöscht wird nur, was die Werkstatt
  selbst hochgeladen hat. Fremdes bleibt liegen und wird gezählt (Quarantäne in Phase 4).
- Reihenfolge (SICHERHEIT 8): Dateien mit Prüfsumme im Namen, Seiten, übrige Dateien, `.htpasswd`,
  `briefkasten.php`, `.htaccess`. Dann wird gelöscht, und leere Ordner verschwinden. Zuletzt kommt
  `stand.json`. Verlangt die neue Ausgabe ein Passwort für die ganze Website, gehen `.htpasswd`
  und `.htaccess` zuerst.
- Jede Datei wird als `.publisher-<zufall>.tmp` im Zielordner geschrieben und ihre Größe geprüft.
  Dann ersetzt `posix-rename@openssh.com` das Ziel unteilbar. Kennt der Server die Erweiterung
  nicht, wird das Ziel erst gelöscht und dann umbenannt (kurze Lücke je Datei; die Selbstprüfung
  nennt es). Reste `.publisher-*.tmp` räumt der nächste Lauf weg.
- Rechte: Dateien 0644, Ordner 0755, `publisher/` 0711 (Apache liest `.htpasswd` beim Namen, auflisten
  kann den Ordner nur der Besitzer), Quarantäne 0700.
- Bricht die Verbindung ab, setzt der nächste Lauf fort, denn was in `webspace_dateien` steht, ist
  oben. Am Ende setzt die Werkstatt `ausgabe/hochgeladen`.

**Briefkasten im Bau.**

- `briefkasten.php` gehört in den Web-Ordner, sobald eine Seite des Stands ein Kontaktformular hat
  und der Webspace eingerichtet ist. Der Bau füllt den Abschnitt `<werte>` der eingebetteten
  Vorlage `briefkasten/briefkasten.php`:
  - `FASSUNG`;
  - den öffentlichen Schlüssel;
  - `ABLAGE` als relativen Weg vom Web-Ordner zu `publisher/`;
  - `HERKUENFTE` aus der Adresse der Website, nur mit `https` (ab 1.0.0 lädt die Werkstatt ohne
    geprüftes HTTPS nicht hoch);
  - Schwierigkeit 18, Betreff-Feld, Einwilligung;
  - die Benachrichtigung ohne Inhalt: Adresse aus Website › Kontaktformular, Betreff und Text in
    der Sprache der Website.

  Jeder Wert steht als PHP-Zeichenkette in einfachen Anführungszeichen; Zeilenumbrüche und
  Steuerzeichen kommen nie hinein.
- Das Formular nimmt erst an, wenn eine Probe-Nachricht auf diesem Webspace gelungen ist; bis dahin
  steht der Hinweis da. Nach dem ersten Hochladen prüft die Werkstatt, merkt sich das Gelingen und
  lädt die geänderten Seiten im selben Lauf nach. Scheitert eine spätere Probe, geht der Hinweis
  wieder hinaus.
- Darstellung (`formular.rs`): Ohne Skript steht ein Hinweis mit der Adresse aus dem Impressum da
  (`kontaktformular-ohne-skript`). Mit Skript erscheint das Formular (`data-briefkasten`,
  `data-schwierigkeit`, `data-seite`, `data-sprache`, `data-baustein`, `data-texte`).
  `briefkasten.js` geht als `theme/briefkasten-<sha>.js` nur auf Seiten mit Formular hinaus.
- `.htaccess`: `<Files "briefkasten.php">` erlaubt genau diese Datei, auch bei Passwort für die
  ganze Website, denn der Briefkasten gibt nichts aus. Eine Umschreiberegel verweigert
  `…/briefkasten.php` in jedem Unterordner.

**Abholen.**

- Wann: beim Öffnen der Website, alle 30 Minuten, solange die Werkstatt läuft, auf Knopfdruck und
  nach jeder Probe.
- Wie:
  - `publisher/eingang/` auflisten: nur reguläre Dateien nach dem Muster des Briefkastens,
    höchstens 64 KiB.
  - Jeden Brief laden und mit dem aktuellen und jedem noch nicht entfernten früheren Schlüssel
    öffnen.
  - Das JSON streng lesen und jede Grenze in Rust noch einmal prüfen.
  - In einer Transaktion speichern, erst dann auf dem Server löschen.
  - Ist ein Brief nicht zu öffnen oder ungültig, wandert er nach `publisher/quarantaene/`, und die
    Werkstatt meldet es.

  Wer den öffentlichen Schlüssel kennt, kann Briefe fälschen. Auch ein entschlüsselter Brief ist
  deshalb nur Text.
- Seite Briefkasten:
  - Liste der Briefe;
  - der Brief als reiner Text (`textContent`), Adressen nicht anklickbar, Knopf „Adresse kopieren“;
  - gelesen und ungelesen, endgültig löschen, „Jetzt abholen“;
  - die Zahl der ungelesenen in der Navigation.
- Schlüsselwechsel (SICHERHEIT 7.5): neues Paar, neuer Bau, Hochladen. Der alte private Schlüssel
  bleibt, bis mit dem neuen eine Probe oder ein Brief ankam und ein Abholen danach den Eingang leer
  fand.

**Selbstprüfung** (SICHERHEIT 6.4). Sie läuft nach dem Einrichten, nach jedem Hochladen und auf
Knopfdruck. Sie fragt nur die Adresse der Website, folgt keiner Weiterleitung und hat ein eigenes
Zeitlimit.

- `https://<adresse>/` liefert genau `index.html` der Ausgabe, mit gültigem Zertifikat. HTTP
  leitet auf HTTPS (ab 1.0.0 immer; ohne geprüftes HTTPS lädt die Werkstatt nicht hoch).
- Die Köpfe aus 6.3 kommen an, die CSP gleich der in `.htaccess`. Fehlen sie, beachtet der Server
  `.htaccess` nicht (gelb): Die Richtlinie im `<meta>` wirkt weiter, Passwort für die ganze Website
  und Sperren aber nicht.
- `/.htaccess` und `publisher/` (innen: `/.publisher-…/stand.json`) antworten nicht mit Inhalt.
- `medien/probe-<zufall>.php` wird kurz hochgeladen und nicht ausgeführt, dann gelöscht.
- WordPress-Adressen (`/wp-login.php`, `/xmlrpc.php`, `/wp-json/`) antworten mit 404. `/?author=1`
  liefert unverändert die Startseite: Eine statische Website hat keine Autorenseiten.
- Briefkasten: `GET` gibt 405 mit JSON. Eine Probe-Nachricht (Rechenaufgabe in Rust gelöst) wird
  angenommen, abgeholt und entschlüsselt. Sieht der Briefkasten keine öffentliche Absenderadresse,
  steht ein Zwischenserver davor (gelb). Die Probe läuft nur nach einer Änderung an
  `briefkasten.php` und auf Knopfdruck, damit die Bremse (5 je Stunde) nicht greift.
- Ergebnis: je Punkt grün, gelb oder rot mit einem Satz, was zu tun ist. Die Übersicht zeigt das
  schlechteste.

**HTTPS und `.htaccess`.** Erst nach der gelungenen Probe über HTTPS setzt der Bau Weiterleitung,
HSTS und `upgrade-insecure-requests`. Die Weiterleitung beachtet auch `X-Forwarded-Proto`, damit
ein Hoster mit vorgeschaltetem TLS keine Schleife erzeugt. `.htaccess` kennt jetzt den Ort von
`.htpasswd`; eine Website mit Passwort ist damit hochladbar.

**Testumgebung.**

- SFTP-Server im Test (`tests/gemeinsam/sftp.rs`, mit russh). Er bedient einen Wegwerf-Ordner, kann
  `posix-rename` abschalten, Verknüpfungen vortäuschen und nach n Schreibvorgängen die Verbindung
  trennen. Derselbe Code steckt mit dem Webserver der Tests im Prüfserver (`--webspace <ordner>`),
  damit die Browsertests der Oberfläche einen Webspace haben.
- `php -S` (lokal und in der CI). Ein Rust-Test lädt hoch, lässt PHP den Web-Ordner ausliefern,
  schickt eine Nachricht wie `briefkasten.js` und holt sie ab. Ein Browserlauf sendet über das
  echte Formular.
- Apache-Container (CI): `werkzeuge/webspace-probe/` baut ein Abbild mit Apache, PHP (mod_php mit
  sodium), OpenSSH und einem Zertifikat einer eigenen Test-CA. Gegen ihn laufen Einrichten,
  Hochladen und die ganze Selbstprüfung (`tests/webspace_apache.rs`). Der Test-CA vertraut nur der
  Test, über eine Funktion, die die Oberfläche nicht erreicht. Die Einrichtung wählt `MODUS`:
  `normal`, `ohne_htaccess` (`AllowOverride None`) oder `ohne_php`.

**Abnahme.**

- Ende zu Ende: Website mit Kontaktformular einrichten, veröffentlichen, hochladen, im Browser
  eine Nachricht über das Formular senden, abholen, lesen. Danach ändern und wieder hochladen: Nur
  Geändertes geht hinaus, Entfallenes verschwindet. Ein Abbruch mitten im Hochladen setzt richtig
  fort.
- PHP-Tests: `briefkasten/tests/pruefen.php` grün, dazu die Vorlage so, wie Rust sie füllt (Werte
  mit `'` und `\`).
- Angriffe auf die Übertragung: anderer Host-Schlüssel, Verknüpfung im Web-Ordner, Pfad mit `..`.
  Jeder bricht ab, ohne zu schreiben.
- Selbstprüfung gegen den Apache-Container: alles grün. Mit verbogener Einrichtung
  (`AllowOverride None`, PHP aus) kommen die richtigen Meldungen.

**Stand der Abnahme (5. Dezember 2026).**

- **Ende zu Ende:** `tests/oberflaeche/briefkasten_echt.py` (Teil 9 von `kern.py`, über
  `werkzeuge/browserablauf.sh` mit dem Test-Webspace des Prüfservers) ist unter Windows in Chromium
  grün. Eingerichtet wird über Website › Webspace: Fingerabdruck vergleichen, den Schlüssel erst
  nach dem Eintrag beim „Hoster“ annehmen, den belegten Web-Ordner nach Bestätigung in die
  Quarantäne. Dann „Jetzt hochladen“ und die Selbstprüfung ohne Rot. Eine Seite mit Kontaktformular
  wird veröffentlicht; das Hochladen läuft im Hintergrund, die Probe gelingt, und erst danach steht
  das Formular auf der Seite. Ein Besucher in einem eigenen Browserkontext öffnet
  `https://beispiel.example.org/schreiben/` (Playwright reicht die Anfragen an den Webserver im
  Test weiter). Ohne JavaScript sieht er nur den Hinweis. Mit JavaScript löst das Formular die
  Rechenaufgabe und sendet; auf dem Webspace liegt danach nur ein verschlüsselter Brief. „Jetzt
  abholen“ bringt ihn als ungelesenen Brief, nur als Text, und leert den Eingang. Ändern, nur
  Geändertes hochladen, Entfallenes löschen und das Fortsetzen nach einem Abbruch prüft
  `tests/hochladen.rs`.
- **Gefunden und behoben:** In jedem Theme hob `display: flex` aus `basis.css` das Attribut
  `hidden` am Formular und an der Meldung auf. Ohne Skript stand das Formular deshalb da, und nach
  dem Senden blieb es unter der Erfolgsmeldung stehen. `basis.css` verbirgt beides jetzt, solange
  `hidden` gesetzt ist; die Regel trifft nur Elemente, die es vor 1.0.0 nicht gab (neuer Wert in
  `themes_020`). Außerdem nennt die Selbstprüfung Standardports nicht mehr in den Adressen, so wie
  Apache sie in der Weiterleitung schreibt.
- **PHP-Tests:** `briefkasten/tests/pruefen.php` ist grün, ebenso `briefkasten::werte_mit_anfuehrungszeichen_und_rueckstrich`
  (die Vorlage, wie Rust sie füllt, mit `'` und `\`, von PHP selbst gelesen). In der CI sind die
  PHP-Tests unter Linux Pflicht (`PUBLISHER_PHP_PFLICHT=1`).
- **Angriffe auf die Übertragung:** `schaufenster::host_schluessel_wird_gemerkt_und_geprueft`,
  `schaufenster::keine_verknuepfungen_und_kein_weg_nach_aussen` und
  `hochladen::fremdes_bleibt_und_eine_verknuepfung_bricht_ab` brechen ab, ohne zu schreiben.
- **Selbstprüfung gegen Apache:** `tests/webspace_apache.rs` gegen den Container
  `werkzeuge/webspace-probe/` (Debian trixie, Apache 2.4 mit mod_php, OpenSSH) ist unter Windows
  mit Docker in allen drei Einrichtungen grün, jede mehrmals; in der CI läuft derselbe Test als Job
  „Selbstprüfung gegen Apache“.
  - `normal`: alles grün außer dem Briefkasten. Er ist gelb, weil Docker die Anfragen über sein
    eigenes Netz weiterreicht und der Briefkasten keine öffentliche Absenderadresse sieht; genau das
    soll er melden. Die Rechte auf dem Webspace stimmen: Dateien 644, `html/` 755, `publisher/` 711,
    Eingang, Bremse und Quarantäne 700. Das alte `index.php` liegt in der Quarantäne,
    `.well-known/` bleibt.
  - `ohne_htaccess` (`AllowOverride None`): Weiterleitung und Köpfe gelb, Skripte rot, weil PHP
    im Web-Ordner läuft. `.htaccess` und `publisher/` bleiben verborgen. Von der Skriptprobe bleibt
    nichts liegen.
  - `ohne_php`: Die Probe scheitert mit `kein_php`, die Werkstatt nimmt `briefkasten.php` wieder
    heraus, die Seiten zeigen statt des Formulars den Hinweis, und der Briefkasten ist rot. Alles
    andere bleibt grün.
  - In keiner Einrichtung liefert `GET /briefkasten.php` den Quelltext: Mit PHP kommt 405, ohne
    PHP 403 (die Datei ist fort, `.htaccess` sperrt den Namen).

### 12.4 Phase 4: Abgleich, Sicherungen, Updates

Festgelegt am 5. Dezember 2026 (freie Hand des Betreibers; er kann jeden Punkt ändern). Gebaut wird
in sieben Schritten, je ein Commit; die Abnahme ist der letzte.

**Schritt 1: Betrieb für alle Websites.**

- Eine Sperre über Prozesse: Die Werkstatt hält `werkstatt.sperre` in ihrer Wurzel mit einer
  Dateisperre des Systems (`File::try_lock`). Startet Publisher ein zweites Mal auf derselben
  Wurzel, öffnet es keine Website und zeigt nur den Satz, dass Publisher schon läuft. Damit gilt
  auch für Sicherungen, Hochladen und Abholen: ein Prozess je Werkstatt.
- Jede Website der Werkstatt ist im Betrieb, nicht nur die angezeigte: Die Werkstatt öffnet beim
  Start jede Website (Datenbank, Hintergrundaufgaben) und hält sie offen. Wechseln heißt nur noch,
  eine andere anzuzeigen. Eine Website, die sich nicht öffnen lässt, steht mit ihrem Fehler in der
  Liste; die übrigen laufen. Entfernen schließt die Website erst (Aufgaben anhalten, Datenbank
  schließen), dann wandert der Ordner. Die Hintergrundaufgaben (`betrieb::hintergrund_runde`)
  laufen so für jede Website: Papierkorb, Aufbewahrung, Briefe abholen, Abgleich, Sicherungen,
  Notfallsicherung, geplante Beiträge.
- Neue Tabellen kommen mit ihrem Schritt als eigene Migration (`abgleiche` mit Schritt 2,
  `notfallsicherungen` mit Schritt 4).

**Schritt 2: Abgleich, Quarantäne, Reparatur** (SICHERHEIT 9, Modul `schaufenster::abgleich`).

- Wann: nach jedem Hochladen (nach der Selbstprüfung), in der ersten Runde nach dem Start und
  danach alle sechs Stunden, auf Knopfdruck. Nur mit eingerichtetem Webspace und einer
  hochgeladenen Ausgabe (`ausgabe/hochgeladen`). Er läuft unter derselben Sperre wie das Hochladen.
- Soll ist `stand.json` der hochgeladenen Ausgabe (Signatur geprüft) mit den festen Dateien in
  `publisher/` und `.htpasswd`.
- Prüfung 1, Liste über SFTP: der ganze Web-Ordner rekursiv, ohne Verknüpfungen zu folgen, außer
  `.well-known/` und dem inneren `publisher/`. Ergebnis: fremd (liegt da, steht nicht im Soll),
  fehlend, andere Größe. Eine Verknüpfung ist immer fremd. Reste `.publisher-*.tmp` verschwinden.
- Prüfung 2, `stand.json` auf dem Server: über SFTP gelesen, Signatur mit dem Standschlüssel der
  Werkstatt geprüft und Byte für Byte mit der Ausgabe verglichen. Eine falsche Signatur oder ein
  anderer Inhalt ist rot und wird repariert.
- Prüfung 3, Inhalt: Seiten, Stile, Skripte, Feed, Sitemap, `robots.txt`, `suche.json` jedes Mal
  über HTTPS, so wie Besucher sie bekommen (mit `Referer` der Website, damit die Regel für
  Einbettungen nicht umleitet, und `Cache-Control: no-cache`). Bilder, Schriften und
  verschlüsselte Bilder reihum in Stichproben (je Lauf 24, der Zeiger steht in der Einstellung
  `abgleich.zeiger`). `.htaccess`, `briefkasten.php`, `.htpasswd` und die festen Dateien in
  `publisher/` liest der Abgleich über SFTP, weil der Webserver sie nicht herausgibt. Weicht eine
  Antwort über HTTPS ab, liest er dieselbe Datei über SFTP: Ist die Datei anders, wird sie
  repariert. Ist sie gleich, ändert der Webserver selbst, was er ausliefert; das ist rot und lässt
  sich nicht reparieren (Satz: an den Hoster wenden).
- Ohne geprüfte HTTPS-Adresse oder mit Passwort für die ganze Website prüft er den Inhalt aller
  Dateien des Solls über SFTP und sagt gelb, dass er nicht sieht, was der Webserver ausliefert.
- Folgen, Vorgabe „automatisch reparieren“ (Einstellung `abgleich.reparieren`, abschaltbar):
  Fremdes wandert unverändert nach `publisher/quarantaene/abgleich-<zeit>/<pfad>` (Umbenennen,
  Ordner als Ganzes, Rechte 0700; nie gelöscht). Für fehlende und veränderte Dateien und ein
  falsches `stand.json` vergisst die Werkstatt den Eintrag in `webspace_dateien`; ein Lauf des
  Hochladens bringt sie zurück. Danach liest der Abgleich die reparierten Dateien noch einmal.
  Ist die Reparatur aus, sagt er nur, was er gefunden hat; „Jetzt reparieren“ holt sie nach.
- Ergebnis: grün, gelb oder rot mit Sätzen; die Zahlen und Sätze stehen in `abgleiche`, das
  Ergebnis im Protokoll (Art `automatisch` oder `befehl`). Die Übersicht und Website › Webspace
  zeigen den letzten Abgleich, rot und gelb auch in der Navigation.
- Quarantäne: Website › Webspace listet die Ordner in `publisher/quarantaene/` mit Anlass, Zeit,
  Zahl und Größe der Dateien und den ersten Namen. „Endgültig löschen“ entfernt einen Ordner auf
  dem Server (ohne Verknüpfungen zu folgen). Eigene Dateien im Web-Ordner, etwa eine Datei zur
  Bestätigung bei einer Suchmaschine, gehören nach `.well-known/`; alles andere hält der Abgleich
  für fremd.

Gebaut am 5. Dezember 2026, mit diesen Abweichungen: Bilder, Schriften und verschlüsselte Bilder
prüft der Abgleich auch über SFTP nur reihum (24 je Lauf). Was die Werkstatt selbst hochgeladen hat
(`webspace_dateien`), gilt mit seiner Prüfsumme ebenfalls als eigen, damit ein abgebrochenes
Hochladen keinen Fund ergibt. Rot ist ein Abgleich, sobald er etwas fand, auch wenn die Reparatur
es behob (`offen` nennt, was bleibt). Die Navigation zeigt nur einen roten Abgleich, als Zahl der
Funde; gelb zeigen die Übersicht und Website › Webspace. „Endgültig löschen“ gibt es nur für
Ordner, deren Namen die Werkstatt vergibt (`einrichtung-…`, `abgleich-…`, `eingang`). Trennen und
ein anderer Web-Ordner vergessen die Abgleiche und den Zeiger `ausgabe/hochgeladen`.

**Schritt 3: Sicherungen** (SICHERHEIT 11).

- Format 3: Die Sicherung trägt zusätzlich `schluessel.json` mit den Einträgen der Website aus
  dem Schlüsselbund (Standschlüssel, Briefkastenschlüssel, die noch nicht entfernt sind, SSH-
  Schlüssel, SFTP-Passwort, Schlüssel verschlüsselter Inhalte), nie den
  Wiederherstellungsschlüssel. Die Namen kommen aus der Datenbank, nicht aus dem Schlüsselbund.
  Format 2 bleibt lesbar.
- Ordner: Einstellungen › Sicherungen wählt einen Ordner für alle Websites (externe Platte,
  Cloud-Ordner); jede Website sichert in `<ordner>/<kennung>/`. Ohne Wahl bleibt es bei
  `<website>/sicherungen/`, und die Diagnose sagt gelb, dass die Sicherung auf demselben
  Datenträger liegt. Der Ordner muss absolut sein und sich beschreiben lassen; die Werkstatt
  folgt keiner Verknüpfung darin. In der Werkstatt öffnet „Wählen…“ den Dialog des Systems (ohne
  Recht des Fensters: Der Kern bittet die Hülle darum); im Prüfserver gibt man den Pfad ein.
- Fällig: täglich oder wöchentlich nach Ablauf des Rhythmus seit der letzten geplanten
  Sicherung, sobald die Werkstatt läuft (statt eines Termins in der Nacht).
- Aufbewahrung: die letzten zehn geplanten und manuellen, dazu je Monat die neueste (je
  Kalendermonat in Ortszeit, für den laufenden und die elf Monate davor); gescheiterte nach einem
  Tag; die neueste fertige bleibt immer. Sicherungen vor riskanten Schritten: die letzten drei.
- Vor riskanten Schritten (Art `vor_schritt`): bevor eine Website zurückgesetzt wird und bevor
  eine neue Fassung von Publisher die Datenbank migriert.
- Zurücksetzen (Einstellungen › Sicherungen › „Auf diesen Stand zurücksetzen“): Der Betreiber gibt
  den Wiederherstellungsschlüssel ein; er geht nur in den Arbeitsspeicher. Erst eine Sicherung
  des heutigen Stands, dann Datenbank, Dateien und Schlüssel aus der Sicherung. Die Website behält
  ihre Kennung. Ausgabe und `webspace_dateien` gelten danach als unbekannt: Der nächste Lauf
  vergleicht neu.
- Aus einer Datei (Einrichtung und „Website hinzufügen“ › „Aus einer Sicherung“): Pfad der Datei
  und Wiederherstellungsschlüssel. Daraus entsteht eine neue Website mit Kennung und Schlüsseln
  der gesicherten. Gibt es eine Website mit derselben Kennung schon, lehnt die Werkstatt ab und
  verweist auf „Zurücksetzen“. Hat die Werkstatt noch keinen Wiederherstellungsschlüssel, gilt der
  eingegebene (die Werkstatt merkt nur den öffentlichen Teil).

Gebaut am 7. Dezember 2026, mit diesen Abweichungen: Die Seite heißt weiter Einstellungen ›
Sicherung; „Auf diesen Stand zurücksetzen …“ steht im Menü „…“ der Zeile. Den Ordner setzt ein
eigener Befehl (`werkstatt_sicherungsordner_setzen`); `werkstatt_waehlen` liefert nur den Pfad, und
`werkstatt_stand.dialog` sagt der Oberfläche, ob es den Dialog gibt (sonst zeigt sie nur das Feld).
Ein Ordner innerhalb der Werkstatt wird abgelehnt. Ist der gewählte Ordner nicht erreichbar, ruht
auch die Aufbewahrung. Nach einer gescheiterten geplanten Sicherung versucht die Werkstatt es
stündlich wieder; ins Protokoll kommt nur der erste Fehlschlag einer Reihe. `schluessel.json` steht
in jeder Sicherung im Format 3, auch leer; ist der Schlüsselbund nicht erreichbar, entsteht die
Sicherung ohne Schlüssel und mit einem Hinweis. Die Sicherung vor einer Migration steht nur im
Programmprotokoll, nicht im Protokoll der Website. Zurücksetzen geht nur für eine Website im Betrieb;
danach vergisst sie auch die Abgleiche und die Zeiger `ausgabe/hochgeladen` und `ausgabe/hochladen`.
Beim Wiederherstellen aus einer Datei ersetzen die Schlüssel der Sicherung Einträge, die unter
derselben UUID schon im Schlüsselbund liegen (scheitert es, kommen die alten zurück); `sprache?`
setzt die Sprache einer Werkstatt, die es dabei erst wird.

**Schritt 4: Notfallsicherung und Wiederherstellen vom Webspace.**

- Nach einem Hochladen, höchstens einmal am Tag: eine Sicherung im Format 3 (Art `notfall`), auf
  dem Rechner gebaut und nach `publisher/sicherung/notfall-<zeit>-<id>.age` hochgeladen (vorläufig,
  dann umbenannt, Rechte 0600). Es bleiben die letzten drei. Die Ausgabe ist nicht darin (sie
  entsteht aus der letzten Veröffentlichung neu), die Originale der Bibliothek schon, außer
  Website › Webspace nimmt sie aus. Die Seite zeigt die Größe der letzten und wann sie hochging.
- Nicht, wenn `publisher/` im Web-Ordner liegt und die Selbstprüfung die Sperre nicht bestätigt
  hat (SICHERHEIT 6.1); dann sagt die Seite gelb, warum.
- Wiederherstellen (Einrichtung und „Website hinzufügen“ › „Vom Webspace“): Rechner, Port und
  Benutzer, Fingerabdruck vergleichen, anmelden mit Passwort oder einem neuen SSH-Schlüssel (der
  Schlüssel der Sicherung ist ja noch verschlüsselt), Web-Ordner wählen. Die Werkstatt findet
  `publisher/` (daneben oder `.publisher-…` mit dem Merkzeichen), listet die Notfallsicherungen und
  lädt die gewählte. Mit dem Wiederherstellungsschlüssel entsteht die Website wie aus einer Datei.
  Die Anmeldung, mit der sie geholt wurde, ersetzt die gesicherte: Sie hat eben funktioniert.
- `age -d -i schluessel.txt` öffnet auch eine Notfallsicherung ohne Publisher.

Gebaut am 7. Dezember 2026 (`src/schaufenster/notfall.rs`, `src/werkstatt/vom_webspace.rs`,
`tests/notfall.rs`), mit diesen Abweichungen: Eine Notfallsicherung gibt es auch auf Knopfdruck
(„Jetzt hochladen“, `notfall_hochladen`); nach dem Hochladen kommt sie, wenn die letzte gelungene 24
Stunden alt ist, nach einem automatischen Fehlschlag frühestens eine Stunde später. Der Name ist
`notfall-<JJJJMMTT-hhmmss>-<8 hex>.age` (UTC, Sekunden), der Ordner hat 0700. Es bleiben die eben
hochgeladene und die zwei neuesten anderen; gelöscht werden nur Dateien dieses Namensmusters und
eigene vorläufige Reste. Der Schalter heißt „Originale der Bibliothek mitnehmen“ (`notfall.originale`);
die Kopien veröffentlichter Bilder sind immer darin. Größer als 16 GiB lädt die Werkstatt keine hoch
und beim Wiederherstellen keine herunter. Die Sperre gilt als bestätigt, wenn die Selbstprüfung
`stand.json` im inneren `publisher/` mit 403, 404 oder 410 beantwortet sah (`publisherGesperrt`); 401
zählt nicht, und ohne geprüfte Adresse gibt es dort keine. Übersprungene Läufe stehen nur in
`notfallsicherungen` (derselbe Grund rückt nur die Zeit vor), nicht im Protokoll; dort steht
`notfallsicherung` als `automatisch` oder, wenn der Befehl wartet, der Befehl. Das Wiederherstellen
heißt in der Oberfläche „Vom Webspace …“ und steht im Fenster „Neue Website“. Der Vorgang lebt im
Arbeitsspeicher, höchstens einer und höchstens 30 Minuten; Schließen des Fensters bricht ihn ab. Die
Zwischenschritte (`werkstatt_webspace_*`) ändern nichts Gespeichertes, nur
`werkstatt_webspace_wiederherstellen`. `publisher/` sucht die Werkstatt erst im Web-Ordner, dann
daneben; die Sicherung muss zur UUID im Merkzeichen passen. Nach einer Anmeldung mit Passwort bleibt
der gesicherte SSH-Schlüssel ungenutzt im Schlüsselbund; bei gleichem Rechner, Benutzer und gleichen
Ordnern bleiben geprüfte Adresse und letzte Selbstprüfung. Die Ausgabe entsteht gleich aus der
letzten Veröffentlichung neu; hochgeladen wird erst beim nächsten Veröffentlichen oder mit „Jetzt
hochladen“.

**Schritt 5: Geplante Beiträge.**

- Beim Vormerken eines Texts, der noch nie online war, nimmt „Erscheint am“ einen Zeitpunkt in
  der Zukunft (höchstens ein Jahr). Er wird `veroeffentlicht_am`. Ohne Angabe gilt wie bisher der
  Zeitpunkt des Vormerkens.
- Die Veröffentlichung nimmt den Text mit in den Stand. Der Bau lässt jeden Text weg, dessen
  `veroeffentlicht_am` nach dem Zeitpunkt des Baus liegt, samt seiner Bilder, in Listen, Feed,
  Sitemap und Suche: Vor seiner Zeit verlässt nichts davon den Rechner (G1, Kanarienvogel).
- Die Eingabe des Baus nennt die nächste Fälligkeit. Ist sie erreicht, gilt die Ausgabe als
  veraltet; die nächste Runde der Hintergrundaufgaben baut aus der letzten Veröffentlichung neu
  und lädt hoch. Läuft die Werkstatt nicht, erscheint der Beitrag beim nächsten Start (E22); die
  Seite des Texts sagt das.
- Oberfläche: „Geplant“ als Stand eines Texts in Listen und am Text, mit Zeitpunkt; die Übersicht
  nennt den nächsten.

Gebaut am 7. Dezember 2026 (`src/website/geplant.rs`, `tests/geplant.rs`), mit diesen Abweichungen
und Entscheidungen:

- „Noch nie online“ heißt: `website_erstmals_online` ist leer. Ein Text, der einmal erschienen ist,
  behält sein Datum; „Erscheint am“ ergibt dann 409. Den Zeitpunkt legt nur das Original fest; eine
  Sprachfassung erscheint mit ihm (422 mit `erscheintAm`). „Höchstens ein Jahr“ sind 366 Tage, damit
  derselbe Tag im nächsten Jahr auch über einen 29. Februar geht.
- Ob ein geplanter Text erscheint, entscheidet der Bau mit der Datenbank zu seiner Bauzeit, nicht
  allein mit `veroeffentlicht_am` im Stand: Der Text muss noch vorgemerkt in seiner Veröffentlichung
  stehen (`website_online_revision`), sein Zeitpunkt muss erreicht sein, und er darf nicht vor dem
  Zeitpunkt gelöscht worden sein. So wirkt ein verschobener Zeitpunkt ohne neue Veröffentlichung,
  und ein zurückgezogener oder in den Papierkorb gelegter Text erscheint nie, auch wenn die letzte
  Veröffentlichung ihn enthält. Die Bauzeit ist ein Parameter (`statik::bauen_zu`).
- „Die Eingabe des Baus nennt die nächste Fälligkeit“: Die Kennung der Ausgabe bekommt den Plan
  (geplante Texte mit Zeitpunkt und die nächste Fälligkeit) nur angehängt, wenn es einen gibt. Ohne
  Plan bleibt sie wie bisher; bestehende Ausgaben gelten nach dem Update nicht als veraltet, und
  `tests/vergleich/0.29.0` bleibt byte-gleich.
- Neu gebaut wird nicht nur in der Hintergrundrunde, sondern auch gleich nach einem Befehl, der den
  Plan ändert (Vormerken, Zurückziehen, Papierkorb, Wiederherstellen, endgültig Löschen). Auch ein
  gescheiterter Bau vermerkt den Plan; die Runde versucht es erst wieder, wenn sich etwas ändert,
  und der Fehler steht unter Website › Veröffentlichen.
- Zurückziehen vor dem Zeitpunkt nimmt den Zeitpunkt weg (der Text gilt wieder als nie online) und
  löscht seinen Eintrag in der letzten Veröffentlichung (`website_online_revision`, auch bei den
  Fassungen). Wieder vorgemerkt erscheint er erst mit der nächsten Veröffentlichung, nicht mit einem
  alten Stand. Ein leeres „Erscheint am“ an einem geplanten Text heißt „sofort“: Er erscheint jetzt,
  wenn die letzte Veröffentlichung ihn enthält, sonst mit der nächsten.
- Erscheint ein Beitrag später, weil Publisher zum Zeitpunkt nicht lief, trägt er trotzdem den
  geplanten Zeitpunkt als Datum (`veroeffentlicht_am`, ebenso `website_erstmals_online`). Jeder
  erschienene Beitrag steht einmal im Protokoll (`automatisch`, `beitrag_erschienen`, mit der
  Kennung des Texts).
- Vorschau: „Zur Website“ zeigt die Website, wie sie jetzt gebaut ist; einen geplanten Beitrag also
  erst, wenn der Bau ihn zu seinem Zeitpunkt aufgenommen hat. Die Vorschau des Entwurfs lässt Texte
  weg, deren Zeitpunkt noch nicht da ist, wie ein Bau jetzt.
- Die Seite des Texts nennt beide Sätze („Läuft Publisher zum Zeitpunkt nicht, erscheint der
  Beitrag beim nächsten Start.“ und „Aufgaben laufen nur, solange Publisher läuft.“) und, solange
  die letzte Veröffentlichung ihn nicht enthält, dass sie vorher nötig ist. Website-Beiträge in der
  Werkstatt (`texte_liste {bereich: "website"}`) nennen einen wartenden Beitrag mit seinem
  Zeitpunkt, vorn und ohne Link auf die Website.

**Schritt 6: Im Hintergrund weiterlaufen** (E22).

- Einstellungen › Allgemein: „Beim Schließen des Fensters im Hintergrund weiterlaufen“, Vorgabe
  aus, Einstellung der Werkstatt (`werkstatt.json`). An: Schließen versteckt das Fenster, ein
  Symbol im Infobereich (Taskleiste, Menüleiste) bringt es zurück oder beendet Publisher. Lässt
  das System kein Symbol zu (unter Linux fehlt manchen Oberflächen der Infobereich), schließt das
  Fenster wie gewohnt.
- Kein Start mit dem System in 1.0.0; die Seite sagt, dass Aufgaben nur laufen, solange
  Publisher läuft.

Gebaut am 7. Dezember 2026, mit diesen Abweichungen: Der Schalter steht unter Einstellungen ›
Allgemein › Websites im Abschnitt „Beim Schließen“, neben dem Ordner der Werkstatt, für die er
gilt. Das Symbol gibt es immer, auch mit der Einstellung aus; ein Klick darauf holt das Fenster
zurück, unter macOS auch ein Klick auf das Symbol im Dock. Das Menü folgt der Sprache der
Oberfläche. Ob das Symbol da ist, meldet die Hülle dem Kern (`werkstatt_stand.infobereich`); ohne
Symbol ist der Schalter gesperrt und sagt, warum. Unter Linux lädt das Symbol
`libayatana-appindicator3` erst zur Laufzeit; das .rpm empfiehlt sie, das .deb setzt sie voraus
(`cargo tauri build` trägt sie dort ein, seit der Bau sie findet; Nachtrag vom 19. 12. 2026). Mit der
Abnahme dazu: Ein zweiter Start holt das Fenster des laufenden Publisher nach vorn, statt nur „läuft
schon“ zu zeigen (sonst fände man ein verstecktes Fenster ohne Symbol nicht wieder; ARCHITEKTUR ›
Werkstatt).

**Schritt 7: Updates der Werkstatt** (SICHERHEIT 12, E8; F3 bleibt offen).

- Quelle: eine Adresse über HTTPS, die der Betreiber unter Einstellungen › Updates einträgt, mit
  wahlweise Benutzer und Passwort (HTTP-Anmeldung; das Passwort liegt im Schlüsselbund). Ohne
  Adresse gibt es keine Updates über das Netz, nur die Installation von Hand. So bleibt F3 eine
  Einstellung und keine Festlegung im Code.
- Dort liegen `werkstatt.json` und `werkstatt.json.sig`: Ed25519 über genau diese Bytes mit dem
  Paketschlüssel (`vertrauen/paketschluessel.pub` im Programm; Tests mit dem Testschlüssel). Das
  Manifest nennt Fassung, Datum, Neuerungen und je System eine Datei mit Größe und SHA-256
  (`windows-x86_64`, `macos-aarch64`, `macos-x86_64`, `linux-x86_64-deb`, `linux-x86_64-rpm`).
  Gelesen wird es erst nach geprüfter Signatur, höchstens 64 KiB.
- Nur neuer: Eine Fassung, die nicht größer ist als die laufende, gilt nicht als Update.
- Prüfen beim Start und täglich, solange Publisher läuft, und auf Knopfdruck. Laden nur auf
  Knopfdruck, in `<wurzel>/updates/`, mit Grenze und Prüfsumme; eine abweichende Datei wird
  gelöscht.
- Installieren: unter Windows startet die Werkstatt das geprüfte Installationsprogramm und
  beendet sich. Unter macOS und Linux zeigt sie, wo das geprüfte Paket liegt, und wie man es
  installiert (wie beim ersten Mal); ein Paket für Linux braucht die Rechte des Systems.
- Die Pakete und das signierte Manifest baut Phase 5 in der CI. `docs/UPDATES.md` wird neu gefasst.
- Umgesetzt (`src/updates.rs`, `docs/UPDATES.md`). Abweichungen: Die Seite liegt unter Einstellungen ›
  Betrieb › Updates. Die Werkstatt bekommt ihre UUID erst, wenn ein Passwort gespeichert wird. Nach einem
  Neustart zeigt die Seite die letzte Prüfung und das geladene Paket, die Neuerungen erst nach der nächsten
  Prüfung. Den Testschlüssel gibt ein Test der Werkstatt ausdrücklich; auch der Prüfserver nimmt ihn nicht.

**Abnahme** (SICHERHEIT 14).

- Abgleich: eine Datei verändern (gleiche Größe), `shell.php` hinzufügen, eine Datei löschen,
  `stand.json` fälschen, eine Verknüpfung anlegen, über HTTPS etwas einschleusen, ohne die Datei
  zu ändern. Alles wird erkannt; Fremdes liegt danach in der Quarantäne, der Rest ist repariert,
  das Einschleusen ist rot. Gegen den SFTP-Server der Tests und im Apache-Container.
- Wiederherstellen: Website mit Inhalten, Bildern, verschlüsseltem Beitrag, Webspace und Briefen
  anlegen, Notfallsicherung hochladen, eine leere Werkstatt (anderer Schlüsselbund) stellt vom
  Webspace wieder her: gleicher Inhalt, gleiche Schlüssel, Hochladen und Abholen gehen weiter.
  Ebenso aus einer lokalen Datei und mit `age` (Rust-Bibliothek) ohne Publisher.
- Bilder: Eine Dekompressionsbombe wird abgelehnt; ein JPEG mit eingebettetem `<?php` kommt nicht
  mit `<?php` heraus.
  Umgesetzt war zuerst eine aus den Pixeln neu kodierte Kopie (Verfahren 2). Am 7. Dezember 2026
  entschied der Betreiber, dass Publisher keine Bilder erzeugt (E23): Auf die Website geht die
  Datei des Betreibers ohne Metadaten (`src/medien/metadaten.rs`, Verfahren 3), Bilder mit
  `<?php` oder mit `<?=` außerhalb der Bilddaten und Bilder über den Grenzen (aus dem Kopf
  gelesen) gehen nicht hinaus. Logo, Favicon und Ordnerbilder bleiben, wie sie hochgeladen wurden;
  kleinere Größen (`srcset`) und Vorschaubilder entfallen (SICHERHEIT 10, 13, 14).
- Geplante Beiträge: Vor der Zeit steht das Kennwort eines geplanten Beitrags in keiner Datei der
  Ausgabe; danach steht er in Liste, Feed, Sitemap und Suche.
- Updates: falsche Signatur, ältere Fassung, falsche Prüfsumme und zu große Antwort werden
  abgelehnt, ein gültiges Update erkannt (Testschlüssel, Webserver der Tests).
- Browser: der Kernablauf um Abgleich, Quarantäne und Sicherungen erweitert.
- „Kein offener Port“ prüft Phase 5 am ausgelieferten Programm.

**Stand der Abnahme (7. Dezember 2026).**

- Abgleich: `tests/abgleich.rs` gegen den SFTP-Server der Tests mit allem aus der Liste, dazu ein
  fremder Ordner, Reste abgebrochener Läufe und eine Verknüpfung in der Quarantäne. Gegen Apache
  und OpenSSH im Container `tests/webspace_apache.rs` (Einrichtung `normal`): Mit einem eigenen
  Schlüssel verändert der Test die Startseite bei gleicher Größe, legt `shell.php` ab, löscht eine
  Seite und fälscht `stand.json`; der Webspace legt eine Verknüpfung nach außen an (`start.sh`,
  über SFTP kann die Werkstatt keine anlegen). Der Abgleich ist rot und repariert fünf Einträge;
  `shell.php` und die Verknüpfung (als Verknüpfung) liegen in der Quarantäne, `/shell.php` ist über
  HTTPS fort, und was hinter der Verknüpfung liegt, bleibt unberührt, auch beim Löschen der
  Quarantäne. Danach ist er grün. Ein Schalter lässt Apache ein Skript in die Startseite schieben
  (`mod_substitute`), ohne dass sich eine Datei ändert: rot, „liefert eine Datei anders aus“,
  nichts repariert, nichts in der Quarantäne; ohne den Schalter wieder grün.
- Wiederherstellen: `tests/notfall.rs` › `vom_webspace_wiederherstellen` (Website mit Brief,
  Notfallsicherung hochgeladen; eine leere Werkstatt mit eigenem Schlüsselbund stellt vom Webspace
  wieder her: gleiche UUID, Inhalte, Originale und Schlüssel; danach Hochladen, und ein neuer Brief
  kommt an und ist lesbar), `nach_dem_hochladen_hoechstens_drei_mit_0600` (die Notfallsicherung mit
  `age`, `flate2` und `tar` allein lesbar) und `tests/wiederherstellen.rs` (aus einer lokalen Datei,
  Zurücksetzen).
- Bilder: `medien::metadaten` (Tests für JPEG, PNG, WebP und GIF mit `<?php` in Metadaten,
  Kommentaren und hinter dem Bildende, Ausrichtung, Abmessungen wie ein Dekoder, Einzelbilder von
  Animationen, Grenzen aus dem Kopf) und `tests/bilder_ohne_metadaten.rs` (ein ganzer Bau: Bilder
  ohne Metadaten auf dem Webspace; ein Bild mit PHP im Farbprofil oder über den Grenzen fehlt mit
  Warnung). Bis E23 waren es `medien::kopie` und `tests/bilder_neu_kodiert.rs` (Verfahren 2).
- Geplante Beiträge: `tests/geplant.rs` › `kanarienvogel_vor_und_nach_dem_zeitpunkt`.
- Updates: `tests/updates.rs` (falsche und fremde Signatur, ältere Fassung, falsches Produkt oder
  Format, zu große Antworten, Weiterleitungen, Dateiname mit Pfad, falsche Prüfsumme und zu große
  Datei beim Laden; ein gültiges Update wird erkannt, geladen und geprüft).
- Browser: Der Kernablauf (`tests/oberflaeche/briefkasten_echt.py`) verändert nach dem Briefkasten
  die Startseite und legt `shell.php` ab, gleicht über die Oberfläche ab (rot, repariert), löscht
  die Quarantäne nach Rückfrage, gleicht grün ab und sichert mit „Jetzt sichern“; die neue Sicherung
  steht in der Liste, ihre Datei ist mit `age` verschlüsselt.
- Dazu: Ein zweiter Start holt das Fenster des laufenden Publisher nach vorn (Schritt 6).

### 12.5 Phase 5: Prüfung und Fassung 1.0.0

Festgelegt am 7. Dezember 2026 mit den Antworten des Betreibers vom selben Tag: keine Übernahme aus
0.29.x (F1, E7), Pakete vorerst ohne Signaturen der Systeme (F2), die Probe bei echten Hostern
später, sobald es Webspace gibt (F5), Lizenzregel E9 bestätigt. Gebaut wird in fünf Schritten.

**Schritt 1: Sicherheitsprüfung des ganzen Stands.**

- Sechs Bereiche, jeder für sich gelesen: Hülle und Weg der Anfragen (mit „Kein offener Port“),
  Website-Ausgabe (mit `medien::metadaten`), Webspace und SFTP, Briefkasten, Geheimnisse,
  Sicherungen und Updates, Oberfläche.
- Jeder Fund wird am Code bestätigt oder verworfen. Bestätigte Funde werden behoben, mit Test, wo
  einer möglich ist; was offen bleibt, steht mit Grund im Bericht.
- Bericht `docs/SICHERHEIT-1.0.0.md`: Umfang und Stand, Vorgehen, Funde mit Schwere und Stand, was
  geprüft und in Ordnung ist, was nicht geprüft wurde.

**Schritt 2: Pakete und Veröffentlichen.**

- `.github/workflows/veroeffentlichen.yml` neu: nach einem Push auf `main`, nur wenn die Fassung aus
  `Cargo.toml` neu ist und `NEUERUNGEN.md` ihren Abschnitt hat (AGENTS.md › Releases). Pakete für
  Windows (NSIS), macOS (`.dmg`, aarch64 und x86_64) und Linux (`.deb`, `.rpm`), das Manifest
  `werkstatt.json` (12.4, Schritt 7) mit Größe und SHA-256 je Paket und `werkstatt.json.sig`
  (Ed25519 mit dem Secret `PAKET_SIGNATURSCHLUESSEL`), alles in einem Release des privaten
  Repositorys. Ohne Signaturen der Systeme (F2).
- Paketprobe in `pruefen.yml` auf allen drei Systemen: die Pakete wie beim Veröffentlichen bauen
  (nicht hochladen), installieren, starten und prüfen, dass das laufende Programm keinen
  Netzwerkanschluss offen hat (AGENTS.md, Regel 6) und dass weder der Prüfserver noch ein
  Testschlüssel im Paket steckt. Nachtrag vom 19. 12. 2026: Die Probe verlangt außerdem, dass die
  Oberfläche geladen hat (die Zeile „Oberfläche: erste Anfrage über das eigene Protokoll“ im
  Protokoll); eine Web-Engine, die nichts lädt, öffnete auch keinen Anschluss. Unter macOS packt
  sie die App in einen Ordner ohne Symlink aus (Tauri lehnt einen Programmpfad über `/var` ab).

**Schritt 3: Anleitung, Updates, Hoster.**

- `docs/INSTALLATION.md` neu für 1.0.0: Pakete ohne Signatur installieren (je System), erster
  Start, Wiederherstellungsschlüssel, Webspace verbinden, Briefkasten, Updates. Dazu `README.md`.
- `docs/UPDATES.md`: Pakete und Manifest aus der CI, die Quelle als Einstellung (F3).
- `docs/HOSTER.md`: die Prüfliste für die Probe bei einem Hoster und der Stand (bisher nur der
  Apache-Container der Tests).

**Schritt 4: Nutzungsbedingungen.** Neu gefasst für 1.0.0, jede Aussage am Code geprüft
(AGENTS.md › Nutzungsbedingungen mitführen). Der Betreiber prüft den Text vor der Fassung.

**Schritt 5: Abschluss.** `NEUERUNGEN.md` › 1.0.0 vollständig, alle Prüfungen, Pull Request nach
`main`. Gemergt wird erst, wenn die CI grün ist, der Betreiber die Nutzungsbedingungen geprüft hat
und die Probe bei echten Hostern gelaufen ist, oder wenn der Betreiber entscheidet, 1.0.0 ohne sie
herauszugeben.

**Umsetzung (Stand 7. Dezember 2026).**

- Schritt 1: sechs Prüfungen, behoben in den Zweigen `p5-webspace`, `p5-briefkasten`,
  `p5-geheimnisse` und `p5-oberflaeche`, alle in `fassung-1.0.0` zusammengeführt. Bericht
  `docs/SICHERHEIT-1.0.0.md`: 0 kritische, 1 hoher, 7 mittlere, 21 niedrige Befunde, 33 Hinweise;
  alle Befunde behoben. Eine Nachprüfung der Korrekturen fand vier weitere Funde (N-1 bis N-4:
  Junction vor dem Installationsprogramm, Frist des Webspace ohne Obergrenze, Inhalt der Probe,
  Anfang der Protokollkette); alle behoben, jeder mit Test. Der Betreiber hat am 7. Dezember
  erlaubt, Schnittstellen von Windows direkt aufzurufen: `src/system.rs` (`windows-sys`, der einzige
  `unsafe`-Code) hält den kopierten Wiederherstellungsschlüssel aus Verlauf und Cloud der
  Zwischenablage heraus (`werkstatt_schluessel_kopieren`), und die Updates finden PowerShell über
  `GetSystemDirectoryW` statt über die Umgebungsvariable `SystemRoot`.
- Schritt 2: `pakete.yml` (Bau, Paketprobe mit Trockenlauf), `veroeffentlichen.yml`,
  `werkzeuge/paketprobe.py`, `werkzeuge/manifest-bauen.py`. Windows installiert für alle Benutzer
  nach `C:\Program Files\Publisher\` (für den aktuellen Benutzer lag das Programm in der Wurzel
  der Websites), macOS ist ad hoc versiegelt, jedes Paket enthält `DRITTANBIETER.md` und
  `LIZENZTEXTE.txt` (`werkzeuge/lizenztexte.py` in der CI).
- Schritt 3: `docs/INSTALLATION.md`, `docs/HOSTER.md`, `README.md`, `docs/UPDATES.md`. Die Probe bei
  echten Hostern steht aus (F5).
- Schritt 4: Nutzungsbedingungen Entwurf 10 und `docs/DATENSCHUTZ.md` neu gefasst. Der Betreiber
  prüft den Text und füllt die Platzhalter.
- Schritt 5: `NEUERUNGEN.md` › 1.0.0 nachgetragen; alle lokalen Prüfungen grün
  (docs/SICHERHEIT-1.0.0.md › Testergebnisse). Der Pull Request nach `main` wartet auf die CI, die
  Nutzungsbedingungen und die Probe bei Hostern.

**Umsetzung (8. Dezember 2026): neue Einrichtung** (E20, E24 bis E27; Entwurf des Betreibers).

- Kern (`src/werkstatt.rs`): `werkstatt_grundeinrichtung` und `werkstatt_profil_setzen`;
  `werkstatt_einrichten` nimmt Name, Anrede, Ort der Daten und Zustimmung und legt die erste Website
  still an. Ohne Zustimmung zum geltenden Stand (`STAND_RECHTSTEXTE`, das spätere `stand` der beiden
  Rechtstexte) richten weder Einrichtung noch Wiederherstellung etwas ein (409 `zustimmung_fehlt`).
  Der eigene Ordner für die Daten: vollständiger Pfad, kein Cloud-Ordner, kein Netzlaufwerk
  (`system::auf_netzlaufwerk`, UNC und `GetDriveTypeW`), Rechte nur für das Benutzerkonto, eine
  Sperre `werkstatt.sperre` darin (409 `datenordner_belegt`). Fehlt er beim Start, zeigt die
  Werkstatt keine Website. Meldungen des Kerns bleiben in der Du-Form.
- Oberfläche: Einrichtung nach dem Entwurf (Schritt 1 von 2 mit Fortschritt, Kasten mit drei
  Punkten, Ort der Daten, Rechtliches, „Aus einer Sicherung wiederherstellen …“ als Menü), die
  Sprache als Menü oben rechts, Nutzungsbedingungen und Datenschutzhinweise im Fenster, danach die
  Schreibwerkstatt mit Gruß. Neue Seite Datenschutzhinweise (Entwurf 1) unter Hilfe & Rechtliches,
  Nutzungsbedingungen Entwurf 11. Einstellungen › Sprache mit „Anrede und Name“. Die Höflichkeitsform
  liegt in `app/anrede_sie.js` (de, fr, es; auch die Hilfe), `P.anredeLuecken()` prüft beide Formen
  gegeneinander (AGENTS.md › Anrede mitführen).
- Tests: Kern (`ordner_fuer_die_daten` mit UNC-Pfad, Sperre und fehlendem Ordner,
  `einrichtung_mit_name_anrede_und_zustimmung`, `stand_der_rechtstexte`), Abläufe der Oberfläche
  (`einrichtung_100`, `wiederherstellen_100`, `vom_webspace_100`, `anrede_100`,
  `datenschutzhinweise_100`) und `tests/oberflaeche/kern.py` gegen den Prüfserver.
- Offen: Rechtstexte und Meldungen des Kerns in der Höflichkeitsform; die Platzhalter in beiden
  Rechtstexten füllt der Betreiber.
