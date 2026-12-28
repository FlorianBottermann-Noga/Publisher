# Updates der Werkstatt

Ab 1.0.0 ist Publisher ein Programm auf dem Rechner (die Werkstatt). Neue Fassungen kommen als
Installationspaket je System. Welche es gibt, sagt ein kleines Manifest, das SlowAutomatics
signiert. Die Werkstatt übernimmt nur, was diese Signatur trägt, und nie eine ältere Fassung
(docs/UMBAU.md › 12.4, Schritt 7; docs/SICHERHEIT.md › 12). Code: `src/updates.rs`, die Befehle in
`src/werkstatt.rs`, die Seite in `oberflaeche/backend/app/seiten/einstellungen_updates.js`.

Pakete und Manifest baut und signiert die CI (`.github/workflows/veroeffentlichen.yml` mit
`pakete.yml` und `werkzeuge/manifest-bauen.py`) und legt sie als Release-Entwurf in das private
Repository. Wo die Quelle der Updates liegt, ist Frage F3 im Umbauplan; deshalb ist sie eine
Einstellung und steht nicht im Code. Der frühere Text (Updates
von 0.29 mit Docker-Abbildern, Paket-Repository und Aktualisierer) steht in der Geschichte des
Repositorys.

## Für Betreiber

**Einstellungen › Updates** gilt für die ganze Werkstatt, nicht je Website.

- **Adresse:** beginnt mit `https://`, ohne Benutzer, Passwort, `?` und `#`. Die Werkstatt merkt sie
  ohne `/` am Ende. Leer: Publisher fragt nirgends nach Updates.
- **Benutzer und Passwort:** nur, wenn die Quelle eine Anmeldung verlangt (HTTP Basic). Das Passwort
  liegt im Schlüsselbund des Systems, Konto `<werkstatt-id>/updates-passwort`. In `werkstatt.json`
  steht nur, ob es eines gibt. Kein Befehl liefert es zurück; das Feld der Seite leert sich nach
  jedem Versuch. Ein leeres Feld lässt das gespeicherte Passwort, wie es ist; „Passwort entfernen“
  löscht es aus dem Schlüsselbund.
- **Wann geprüft wird:** etwa 30 Sekunden nach dem Start, danach einmal am Tag, solange Publisher
  läuft, und mit „Jetzt prüfen“. Auch eine gescheiterte Prüfung zählt; die nächste kommt am
  nächsten Tag oder auf Knopfdruck.
- **Was die Seite zeigt:** die laufende Fassung, wann zuletzt geprüft wurde und mit welchem
  Ergebnis, bei einem Update Fassung, Datum, Neuerungen und Größe. Ergebnis und geladenes Paket
  stehen auch in `<wurzel>/updates.json` und sind nach einem Neustart wieder da, das Paket samt den
  Bytes des Manifests und seiner Signatur (Base64); die Neuerungen bringt erst die nächste Prüfung
  zurück. Ein Paket, dessen gemerktes Manifest die Prüfung nicht besteht, zeigt die Seite nicht.
- **Laden** nur auf Knopfdruck: das Paket dieses Systems nach `<wurzel>/updates/`. Es gilt erst als
  geprüft, wenn Größe und SHA-256 zum signierten Manifest passen. Es bleibt nur das neueste geprüfte
  Paket.
- **Installieren:**

  | System | Was geschieht |
  |---|---|
  | Windows | „Installieren“ fragt nach. Publisher prüft Signatur und Paket noch einmal, startet das Installationsprogramm (verlangt es Administratorrechte, zeigt Windows die Frage der Benutzerkontensteuerung) und beendet sich geordnet: Websites schließen, Sperre freigeben. |
  | macOS | Die Seite nennt den Ort des Pakets (zum Kopieren). Publisher beenden, die `.dmg` öffnen, Publisher in „Programme“ ziehen und die alte Fassung ersetzen. |
  | Linux (deb) | Publisher beenden, dann `sudo apt install "<ort>"`. Die Seite zeigt den Befehl mit dem Ort. |
  | Linux (rpm) | Publisher beenden, dann `sudo dnf install "<ort>"`. |

  Deb oder rpm wählt die Werkstatt nach `/etc/os-release` (`ID`, `ID_LIKE`), sonst danach, ob es
  `dpkg` oder `rpm` gibt. Die Websites bleiben bei jeder Installation, wo sie sind.
- **Ohne Adresse** installiert man von Hand: das Paket bei SlowAutomatics holen und wie beim ersten
  Mal installieren.

### Meldungen

Jede Ablehnung steht mit einem Satz auf der Seite. Der Grund (`grund` in `letzte`) bestimmt die
Überschrift:

| Grund | Bedeutung | Was tun |
|---|---|---|
| `signatur` | Die Signatur hat nicht 64 Bytes oder passt nicht zum Schlüssel von SlowAutomatics | Nichts aus dieser Quelle installieren; SlowAutomatics Bescheid geben |
| `format`, `produkt`, `manifest` | Manifest in einem unbekannten Format, nicht für Publisher oder fehlerhaft | Von Hand installieren beziehungsweise Bescheid geben |
| `nicht_gefunden`, `status` | Die Quelle hat die Datei nicht (404, 410) oder meldet einen anderen Status | Adresse prüfen |
| `anmeldung` | Die Quelle verlangt eine Anmeldung oder lehnt sie ab (401, 403) | Benutzer und Passwort prüfen |
| `weiterleitung` | Weiterleitung auf einen anderen Rechner, ohne HTTPS oder zu oft | Die Adresse eintragen, unter der die Dateien wirklich liegen |
| `zu_gross` | Antwort größer als erlaubt | Bescheid geben |
| `verbindung`, `zertifikat`, `zeit` | Keine Verbindung, ungültiges Zertifikat, keine Antwort in der Frist | Später noch einmal |
| `schluesselbund`, `passwort_fehlt` | Schlüsselbund gesperrt oder Passwort fehlt darin | Entsperren beziehungsweise Passwort neu eintragen |
| `pruefsumme` | Das geladene Paket passt nicht (es ist gelöscht) | Noch einmal laden; bleibt es so, Bescheid geben |
| `weg` | Der Weg zum Ordner `updates` führt über eine Verknüpfung, oder ein anderes Programm hält einen Ordner darauf offen | Das Installationsprogramm aus dem Ordner `updates` selbst starten |

## Die Quelle

Ein gewöhnlicher HTTPS-Server mit drei Arten von Dateien unter derselben Adresse:

```text
<adresse>/werkstatt.json        das Manifest
<adresse>/werkstatt.json.sig    die Signatur: genau 64 Bytes, roh (nicht Base64)
<adresse>/<datei>               die Pakete, wie das Manifest sie nennt
```

Die Werkstatt holt zuerst die Signatur, dann das Manifest, und ein Paket nur auf Knopfdruck. Sie
fragt nur über HTTPS mit den Zertifikaten des Systems (rustls), ohne Proxy und ohne Cookies. Sie
folgt höchstens drei Weiterleitungen, und nur auf denselben Rechner und Anschluss über HTTPS.
Fristen: 15 Sekunden für die Verbindung, 30 Sekunden für Signatur und Manifest, 60 Sekunden ohne
neue Daten, zwei Stunden für ein Paket. Sie meldet sich als `SlowAutomaticsPublisher/<fassung> (Updates)`.

## Manifest (Format 1)

```json
{
  "format": 1,
  "produkt": "publisher",
  "fassung": "1.0.1",
  "datum": "2027-01-15",
  "neuerungen": {
    "de": "Kurzer Text, Absätze mit Zeilenumbruch.",
    "en": "…", "fr": "…", "es": "…"
  },
  "dateien": {
    "windows-x86_64":   { "datei": "Publisher_1.0.1_x64-setup.exe", "groesse": 48211968, "sha256": "<64 Zeichen 0–9 a–f>" },
    "macos-aarch64":    { "datei": "Publisher_1.0.1_aarch64.dmg", "groesse": 51380224, "sha256": "…" },
    "macos-x86_64":     { "datei": "Publisher_1.0.1_x64.dmg", "groesse": 52428800, "sha256": "…" },
    "linux-x86_64-deb": { "datei": "publisher_1.0.1_amd64.deb", "groesse": 39845888, "sha256": "…" },
    "linux-x86_64-rpm": { "datei": "publisher-1.0.1-1.x86_64.rpm", "groesse": 40108032, "sha256": "…" }
  }
}
```

| Feld | Regel |
|---|---|
| `format` | die Zahl `1`; sonst Ablehnung `format` (Installation von Hand) |
| `produkt` | genau `publisher`; sonst Ablehnung `produkt` |
| `fassung` | SemVer 2.0.0 (`MAJOR.MINOR.PATCH`, wahlweise `-vorab` und `+bau`) |
| `datum` | Tag der Fassung, `JJJJ-MM-TT`, ein gültiges Datum |
| `neuerungen` | Objekt; `de` muss da sein, `en`, `fr`, `es` wahlweise; je höchstens 4000 Zeichen, nicht leer, ohne Steuerzeichen außer Zeilenumbruch. Die Seite zeigt die Sprache der Oberfläche, sonst Deutsch |
| `dateien` | Objekt mit mindestens einem der Systeme `windows-x86_64`, `macos-aarch64`, `macos-x86_64`, `linux-x86_64-deb`, `linux-x86_64-rpm` |
| `datei` | nur ein Dateiname: 1 bis 200 Zeichen aus `A–Z a–z 0–9 . _ - +`, nicht mit `.` am Anfang, kein Gerätename von Windows (`CON`, `NUL`, `COM1` …); Endung `.exe`, `.dmg`, `.deb` beziehungsweise `.rpm` je System |
| `groesse` | Bytes, 1 bis 4 GiB |
| `sha256` | SHA-256 der Datei, 64 Zeichen `0–9 a–f` (klein) |

Unbekannte Felder, Sprachen und Systeme übergeht die Werkstatt; so kann eine spätere Fassung das
Manifest erweitern, ohne ältere zu stören. Das ganze Manifest ist höchstens 64 KiB groß.

## Signieren

Signiert wird mit dem Paketschlüssel (Ed25519) über genau die Bytes von `werkstatt.json`. Danach darf
sich an der Datei nichts mehr ändern, auch kein Zeilenende. Mit OpenSSL ab 3.0:

```bash
# Größe und Prüfsumme eines Pakets für das Manifest
stat -c %s Publisher_1.0.1_x64-setup.exe          # macOS: stat -f %z
sha256sum Publisher_1.0.1_x64-setup.exe           # oder: openssl dgst -sha256 -r <datei>

# Signieren (der private Schlüssel als PKCS#8-PEM)
openssl pkeyutl -sign -inkey paketschluessel.pem -rawin -in werkstatt.json -out werkstatt.json.sig

# Gegenprobe mit dem öffentlichen Schlüssel aus dem Repository; muss
# „Signature Verified Successfully“ melden
openssl pkeyutl -verify -pubin -inkey vertrauen/paketschluessel.pub -rawin -in werkstatt.json -sigfile werkstatt.json.sig
```

`werkstatt.json.sig` hat danach genau 64 Bytes. Den privaten Schlüssel gibt es nur als GitHub-Secret
`PAKET_SIGNATURSCHLUESSEL` und in der Offline-Kopie des Betreibers; signiert wird in der CI, im Job
„signieren“ von `veroeffentlichen.yml`. Ob das Secret zum öffentlichen Schlüssel im Repository passt,
prüft `paketschluessel.yml` vor jedem Bau und jederzeit von Hand. Zum Üben dient das Testpaar in `vertrauen/test/` (`-inkey vertrauen/test/paketschluessel-test.key`,
Gegenprobe mit `paketschluessel-test.pub`); ein Programm nimmt es nie an.

## Was die Werkstatt prüft

1. **Quelle:** nur `https://`; Weiterleitungen nur wie oben.
2. **Signatur:** höchstens 64 Bytes gelesen, genau 64 verlangt.
3. **Manifest:** Eine angekündigte Länge über 64 KiB wird abgelehnt, ohne den Körper zu lesen;
   ohne Ankündigung bricht das Lesen bei 64 KiB ab.
4. **Echtheit:** Ed25519 mit `verify_strict` gegen den eingebauten Schlüssel
   (`vertrauen/paketschluessel.pub`, mit `include_str!` im Programm). Erst danach liest die
   Werkstatt JSON aus genau diesen Bytes.
5. **Inhalt:** Format, Produkt und die Regeln der Tabelle oben.
6. **Nur neuer:** Eine Fassung, die nach SemVer nicht größer ist als die laufende, gilt nicht als
   Update (Vorabfassungen nach SemVer § 11, `+bau` zählt nicht). Ein altes, gültig signiertes
   Manifest bringt Publisher so nie zurück.
7. **Laden:** erst unter einem vorläufigen Namen (`.laden-<zufall>.tmp`). Mehr Bytes als `groesse`
   brechen ab, ebenso eine größere angekündigte Länge; SHA-256 wird beim Schreiben gerechnet. Passen
   Größe oder Prüfsumme nicht, ist die Datei sofort fort. Sonst bekommt sie ihren Namen aus dem
   Manifest, und alles andere in `updates/` wird entfernt (Verknüpfungen nur selbst, nie ihr Ziel).
8. **Installieren:** Die Signatur des gemerkten Manifests noch einmal mit `verify_strict`, denn
   `updates.json` liegt in einem Ordner, den jedes Programm des Benutzers beschreiben kann. Fassung,
   Dateiname, Größe und SHA-256 kommen nur aus diesem geprüften Manifest (die Fassung muss weiter
   neuer sein als die laufende); was sonst in `updates.json` steht, zählt nicht. Dann Größe und
   Prüfsumme noch einmal; dabei zählt nur eine gewöhnliche Datei, keine Verknüpfung. Unter Windows
   öffnet die Werkstatt sie dafür mit geteiltem Lesen allein (`share_mode`, ohne Schreiben und
   Löschen) und ohne einer Verknüpfung zu folgen, rechnet SHA-256 über diesen Handle und hält ihn,
   bis das Installationsprogramm gestartet ist. Windows startet das Programm aber über seinen Pfad;
   deshalb hält die Werkstatt vorher auch jeden Ordner auf dem Weg dorthin offen (vom Laufwerk an,
   geteilt nur Lesen und Schreiben, nicht Löschen und damit nicht Umbenennen), und keiner darf eine
   Verknüpfung sein (etwa eine Junction). Sonst bricht sie mit `weg` ab, löscht nichts und startet
   nichts. So kann zwischen Prüfen und Starten niemand die Datei tauschen, auch nicht über einen
   umgebogenen Ordner. Gestartet wird nur die Datei, die die Werkstatt selbst geprüft hat; der
   Pfad kommt aus der Werkstatt, nie aus der Oberfläche. Ein verändertes Paket wird gelöscht.

### Schlüssel im Programm und in Tests

Den öffentlichen Schlüssel zerlegt die Werkstatt streng: vor `-----BEGIN PUBLIC KEY-----` nur
Kommentarzeilen mit `#` oder leere Zeilen, dann kanonisches Base64 in Zeilen bis 76 Zeichen, nach
`-----END PUBLIC KEY-----` nichts mehr. Die Daten müssen genau die SPKI-Form für Ed25519 haben
(`302a300506032b6570032100` und 32 Bytes); ein schwacher Schlüssel gilt nicht. Dass der eingebaute
Schlüssel so gültig ist, prüft der Test `updates::tests::eingebauter_schluessel`.

Keine Umgebungsvariable schaltet auf einen anderen Schlüssel um. Tests geben der Werkstatt den
Testschlüssel und ein Testnetz ausdrücklich (`Werkstatt::updates_testen`, `tests/updates.rs`); der
private Testschlüssel steht nur in Tests.

## Tests

`cargo test -p publisher --test alle -- updates::` prüft gegen den Webserver der Tests (eigene CA)
mit Manifesten, die der Test mit dem Testschlüssel signiert: ein gültiges Update erkannt, geladen
und geprüft; falsche Signatur und Signatur mit fremdem Schlüssel; ältere und gleiche Fassung;
falsches Produkt und Format; zu große Antworten, ohne alles zu lesen; Weiterleitungen; Dateiname
mit Pfad; falsche Prüfsumme und zu große Datei beim Laden (danach ist nichts mehr da);
Basic-Anmeldung, und das Passwort steht in keiner Antwort und keiner Datei der Werkstatt; ein nach
dem Neustart gefälschtes `updates.json` (ein fremdes Paket mit eigener Signatur, oder das echte
Manifest mit fremdem Dateinamen, Größe und Prüfsumme) zeigt kein Paket und installiert nichts
(`gefaelschtes_updates_json_nach_neustart_wird_abgelehnt`).
Einheitstests in `src/updates.rs` decken SemVer, die Zerlegung des PEM, Manifest, Dateinamen,
Systeme und Adressen ab. Die Oberfläche prüft der Ablauf `updates_100`
(`tests/oberflaeche/ablauf_bereiche/einstellungen.py`) gegen die Attrappe
`tests/oberflaeche/attrappe/61-updates.js`.

## Grenzen

- **Manifeste laufen nicht ab.** Ein gültig signiertes Manifest bleibt gültig. Eine Quelle (oder
  wer sich dazwischen stellt, ohne den Paketschlüssel zu haben) kann deshalb ein älteres, echtes
  Manifest ausliefern und die Werkstatt so auf ihrer Fassung festhalten; zurückführen kann sie sie
  nicht (Schritt 6). Ein Ablaufdatum im signierten Manifest ist nicht gebaut
  (docs/SICHERHEIT.md › 13).
- **Bis zum Start geschützt, danach nicht:** Den Handle hält die Werkstatt, bis das
  Installationsprogramm läuft. Was das Installationsprogramm danach selbst liest, schützte eine
  Signatur des Systems; die Pakete tragen vorerst keine (F2).

## Offen

- Wo die Quelle liegt (F3). Pakete und Manifest liegen in den Releases des öffentlichen Repositorys
  (E39); die Werkstatt lädt sie dort noch nicht, weil GitHub auf einen anderen Rechner weiterleitet. Bis
  dahin aktualisiert der Installationsbefehl (docs/INSTALLATION.md): Er prüft dieselbe Signatur.
- Signaturen der Systeme an den Paketen (Windows, macOS): vorerst ohne (F2, Entscheidung des
  Betreibers vom 7. 12. 2026). Unter macOS ist die App ad hoc versiegelt.
- Ein Ablaufdatum im signierten Manifest (siehe „Grenzen“).
