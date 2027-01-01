# Dokumentierte Wartungsentscheidungen

## Workspace, Rust 1.94 und Tauri (1.0.0)

Geprüft am 4. Dezember 2026. Ab 1.0.0 bilden der Kern und die Werkstatt (`werkstatt/`) einen
Workspace mit einer gemeinsamen Sperrdatei. Die Mindestfassung ist Rust 1.94, weil sqlx 0.9 sie
verlangt (Tauri 2: 1.92); `werkzeuge/rust-fassung-pruefen.py` hält Kern und Werkstatt auf derselben
Fassung und prüft alle Pakete für alle fünf Ziele der Werkstatt (Windows x64, macOS auf Apple-Chips und Intel,
Linux x64 und arm64).

Tauri ist ohne seine Standardfunktionen eingebunden, nur mit `wry`, `common-controls-v6` und `x11`.
So fehlen D-Bus (`libdbus`), die Kompression eingebetteter Dateien (`brotli`) und Fähigkeiten, die
erst zur Laufzeit entstehen (`dynamic-acl`). Die Oberfläche kommt nicht als eingebettete Dateien,
sondern über das eigene Protokoll des Fensters aus dem Kern (docs/UMBAU.md, E18).

Die Web-Engine liefert das System (WebView2, WKWebView, WebKitGTK); die Werkstatt bringt keine mit.
`DRITTANBIETER.md` nennt sie getrennt von den mitgebauten Bibliotheken.

## Schlüsselbund: keyring-core (1.0.0)

Geprüft am 4. Dezember 2026. `keyring-core` 1.1 mit dem Speicher je System, alle vom selben
Projekt (open-source-cooperative): `windows-native-keyring-store` ohne die Suche (kein `regex`),
`apple-native-keyring-store` mit `keychain` (Schlüsselbund der Anmeldung; `protected` bräuchte ein
signiertes Programm mit Berechtigungen, frühestens mit den Installationspaketen in Phase 5) und unter
Linux `zbus-secret-service-keyring-store` mit `crypto-rust`: D-Bus in reinem Rust (zbus), also wie
bei Tauri ohne `libdbus`, die Verschlüsselung zum Secret Service mit RustCrypto statt OpenSSL, und
die eigene Laufzeit von zbus statt tokio, weil die Zugriffe blockierend in `spawn_blocking` laufen
und keinen Laufzeitkontext brauchen. Das Paket `keyring` bündelt dieselben Speicher hinter
Merkmalen; mit `keyring-core` baut jedes System nur seinen eigenen.

Dazu kommen `keyring-core` überall, unter Windows ein Paket, unter macOS drei
(`security-framework`) und unter Linux 16, die sonst niemand mitbringt (zbus mit `zruntime` und
`zocket`, `secret-service`, `cbc`, `num`). Alle stehen unter MIT oder Apache-2.0.

Am 28. Dezember 2026 kam unter Linux Fassung 2 des Speichers auf zbus 6.9. Sie behebt
RUSTSEC-2026-0724: Eine einzelne Nachricht mit unbekanntem Kopffeld konnte Publisher vom
Schlüsselbund abschneiden. Die Ausnahmen für die aufgegebenen Pakete von zbus 5 in `deny.toml`
fielen damit weg. Geprüft mit dem GNOME-Schlüsselbund: Beide Fassungen lesen die Einträge der
jeweils anderen.

Am 30. Dezember 2026 kam zbus 6.11 wegen RUSTSEC-2026-0740: Eine einzelne Nachricht konnte die Verbindung
zum D-Bus beenden oder viel Arbeitsspeicher belegen.

Am 1. Januar 2027 kam zbus 6.12 wegen RUSTSEC-2026-0752: Ein Dienst am D-Bus konnte sich selbst blockieren.
Publisher bietet dort keinen Dienst an, es fragt nur den Schlüsselbund; betroffen war es nicht.

## Dialog des Systems: rfd (1.0.0)

Geprüft am 7. Dezember 2026. Den Dialog zum Wählen eines Ordners oder einer Sicherungsdatei
(docs/SICHERUNG.md) zeigt die Hülle in `werkstatt/` mit `rfd` 0.18 (MIT), ohne Standardfunktionen,
mit `gtk3` und `common-controls-v6`: unter Linux der Dialog von GTK3, das Tauri über WebKitGTK
ohnehin mitbringt (nicht das XDG-Portal, das D-Bus über `ashpd` und zbus bräuchte), unter Windows
der Dialog des Systems über `windows-sys`, unter macOS `NSOpenPanel` über objc2. Neu in der
Sperrdatei sind nur `rfd` und, nur für macOS, `objc2-uniform-type-identifiers` 0.3.2 (Zlib OR
Apache-2.0 OR MIT); alle übrigen Abhängigkeiten brachte Tauri schon mit. Beide Lizenzen stehen in der
erlaubten Menge von `deny.toml`. Der Kern kennt `rfd` nicht, nur das Trait `Huelle`
(`src/huelle.rs`).

## Schnittstellen von Windows: windows-sys (1.0.0)

Geprüft am 7. Dezember 2026. Der Betreiber hat erlaubt, dass Publisher Windows direkt aufruft
(docs/SICHERHEIT-1.0.0.md, O5 und N-1). Der Kern nutzt dafür `windows-sys` 0.61 (MIT OR Apache-2.0,
von Microsoft), nur unter Windows und nur mit den Merkmalen `Win32_Foundation`,
`Win32_System_DataExchange`, `Win32_System_Memory` und `Win32_System_SystemInformation`. Dieselbe
Fassung brachten tokio, mio, rfd und der Schlüsselbund schon mit; neu ist nur die direkte Abhängigkeit
in der Sperrdatei, kein neues Paket. Die Aufrufe stehen in `src/system.rs`, dem einzigen Ort mit
`unsafe`-Code: Der Kern verbietet ihn in `Cargo.toml` (`[lints.rust]`, auch für Prüfserver und
Tests) und erlaubt ihn nur für dieses Modul, die Hülle hat `#![forbid(unsafe_code)]`. Die Crate
`windows` (mit COM und WinRT) ruft Publisher nicht selbst auf.

Dazu seit dem 26. Dezember 2026 `webview2-com` 0.39 (MIT) und `windows-core` 0.62 (MIT OR Apache-2.0),
nur unter Windows und nur für `webview2_pdf` in `src/system.rs`: WebView2 schreibt den Druckbogen eines
Texts als PDF. Tauri bringt beide in derselben Fassung mit; neu ist nur die direkte Abhängigkeit in der
Sperrdatei, kein neues Paket.

## SQLite: RUSTSEC-2026-0459 (behoben mit sqlx 0.9.1)

Geprüft am 4. Dezember 2026. SQLite vor 3.54.0 kann Speicher aus dem Seitencache zurückgeben, wenn
eine Datenbank zusammen mit einer WAL-Datei (`-wal`) anderer Seitengröße geöffnet wird. Die Werkstatt
öffnet Website-Ordner, die von anderswo stammen können (kopiert, über einen Cloud-Speicher). Darum
gibt es dafür keine Ausnahme: Der Kern nutzt sqlx 0.9.1, das erst `libsqlite3-sys` ab 0.39 (SQLite
ab 3.54.0) zulässt. Die Sperrdatei hat 0.40.0. Ein Test in `src/db.rs` prüft die Fassung des
mitgebauten SQLite.

sqlx 0.9 nimmt SQL, das zur Laufzeit entsteht, nur mit `AssertSqlSafe` an. Im Kern geht das über
das Makro `db::sql!`. Es setzt nur feste Teile zusammen (Konstanten wie `JETZT`, Spaltennamen aus
festen Tabellen, Platzhalter `$n`); Werte gehen immer über `bind`.

Quelle: https://rustsec.org/advisories/RUSTSEC-2026-0459

## MPL-2.0 über Tauri (Ausnahmen je Paket und Fassung)

Geprüft am 4. Dezember 2026. Mit Tauri kommen fünf Pakete unter der Mozilla Public License 2.0:
`cssparser` 0.38.0, `cssparser-macros` 0.7.1, `dtoa-short` 0.3.5 und `selectors` 0.41.0 über
`dom_query` (`tauri-utils`, `wry`), dazu `option-ext` 0.2.0 über `dirs` (`tauri`, `wry`). Die
MPL-2.0 gilt dateiweise: Publisher nutzt die Dateien unverändert, sein eigener Code bleibt unter
seiner Lizenz. Darum steht die MPL-2.0 nicht in der allgemeinen Liste, sondern nur als Ausnahme für
genau diese Pakete und Fassungen in `deny.toml`. Eine neue Fassung fällt in der Prüfung auf und wird
dann erneut geprüft.

## curve25519-dalek: RUSTSEC-2026-0620 (Ausnahme)

Geprüft am 4. Dezember 2026. `curve25519-dalek` 4.1.3 kommt über `x25519-dalek` mit `age`, das die
Sicherungen verschlüsselt. Der Fehler steckt nur im AVX-512-Teil der Bibliothek; Fassung 4.x schaltet
ihn allein mit einem Nightly-Compiler ein, Publisher baut mit stable. X25519, das `age` nutzt (nur
die x-Koordinate), ist laut der Meldung nicht betroffen. Behoben ist der Fehler erst in 5.1.0, `age`
verlangt 4.x. Die Ausnahme in `deny.toml` nennt den Grund; bei einer neuen Fassung von `age` wird sie
erneut geprüft.

Quelle: https://rustsec.org/advisories/RUSTSEC-2026-0620

## Weitere Ausnahmen über age

`basic-toml` (RUSTSEC-2026-0374) und `proc-macro-error2` (RUSTSEC-2026-0173) gelten als aufgegeben.
Beide laufen nur beim Bauen (Prozedurmakros für die übersetzten Fehlermeldungen von `age`); im
fertigen Programm steckt von ihnen kein Code, der Eingaben verarbeitet. Einen Ersatz gibt es noch
nicht. Bei einer neuen Fassung von `age` erneut prüfen.

## pin-project-lite 0.2.17 zurückgezogen

Am 4. Dezember 2026 war `pin-project-lite` 0.2.17 auf crates.io zurückgezogen (yanked). Die
Sperrdatei nutzt 0.2.19; `cargo deny` weist zurückgezogene Fassungen ab (`yanked = "deny"`).

## Chrono und Chrono-TZ: RUSTSEC-2026-0543 und RUSTSEC-2026-0555 (umgestellt)

Seit 0.24.0 rechnet der Kern Zeiten mit jiff; `chrono` und `chrono-tz` stehen nicht in der
Sperrdatei, und `deny.toml` enthält keine Ausnahme für diese Meldungen. Die Formate, die der Kern
schreibt und liest (JSON der Befehle, Kette des Protokolls, Sicherungen, Kopfzeilen, Feeds), legt
`src/zeit.rs` an einer Stelle fest; die Tests in `src/zeit/tests.rs` und `tests/zeit_datenbank.rs`
halten sie mit wörtlichen Erwartungen fest.

Quellen: https://rustsec.org/advisories/RUSTSEC-2026-0543, https://rustsec.org/advisories/RUSTSEC-2026-0555

## Entfallen mit 1.0.0

Mit dem E-Mail-Versand entfällt Lettre; die Meldungen RUSTSEC-2026-0560 bis 0565 betreffen
Publisher damit nicht mehr. Ebenso entfallen die Sperrdatei der Erweiterungen und die Pakete der
Apps, der Dienste und von PostgreSQL (`sqlx` nutzt nur noch SQLite).

## Dokumente lesen: cfb und encoding_rs (1.3.0)

Geprüft am 1. Januar 2027. Word 97 bis 2003 speichert in einem „Compound File“ (OLE), RTF und alte
Word-Dateien in den Codeseiten von Windows. `cfb` (MIT) liest die Hülle, `encoding_rs` (Apache 2.0 oder MIT,
dazu BSD 3-Clause für die Tabellen) die Zeichen. Beide bringt der Bau über Tauri und axum ohnehin mit; als
eigene Abhängigkeiten ziehen sie nichts Neues in die Sperrdatei. Das Format selbst liest Publisher nach der
offenen Beschreibung von Microsoft ([MS-DOC]) in `src/dokumente/doc_lesen.rs`: Eine gepflegte Bibliothek in
Rust dafür gibt es nicht, und ein fremdes Programm (LibreOffice, antiword) soll Publisher nicht brauchen.
