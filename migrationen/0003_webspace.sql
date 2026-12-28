-- Publisher 1.0.0, Phase 3: Webspace und Briefkasten (docs/UMBAU.md › 12.3).
--
-- Kein Passwort und kein Schlüssel steht hier: SSH-Schlüssel, SFTP-Passwort und die privaten
-- Briefkastenschlüssel liegen im Schlüsselbund (docs/SICHERHEIT.md › 11).

-- Der Webspace der Website, höchstens eine Zeile. Sie entsteht mit dem ersten Verbinden und
-- verschwindet mit „Webspace trennen“.
CREATE TABLE webspace (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    host TEXT NOT NULL CHECK (host <> '' AND length(host) <= 253),
    port INTEGER NOT NULL CHECK (port BETWEEN 1 AND 65535),
    benutzer TEXT NOT NULL CHECK (benutzer <> '' AND length(benutzer) <= 400),
    -- Der bestätigte Host-Schlüssel in OpenSSH-Form ohne Kommentar; NULL, bis der Betreiber den
    -- Fingerabdruck bestätigt hat.
    host_schluessel TEXT,
    -- Der zuletzt gezeigte, noch nicht bestätigte Host-Schlüssel.
    gezeigt TEXT,
    -- Wie die letzte gelungene Anmeldung ging; NULL, bis eine gelungen ist.
    anmeldung TEXT CHECK (anmeldung IN ('schluessel', 'passwort')),
    angemeldet TEXT,
    -- Web-Ordner und publisher/ als absolute Pfade, wie realpath sie nennt.
    web_ordner TEXT CHECK (web_ordner GLOB '/*'),
    publisher_ordner TEXT CHECK (publisher_ordner GLOB '/*'),
    publisher_lage TEXT CHECK (publisher_lage IN ('daneben', 'innen')),
    -- Die Adresse, zu der der Web-Ordner nachweislich gehört (Probedatei), und wann.
    adresse TEXT,
    adresse_geprueft TEXT,
    -- Wann HTTPS mit gültigem Zertifikat für diese Adresse antwortete; NULL: nicht geprüft.
    https TEXT,
    -- Die letzte gelungene Probe des Briefkastens: wann und für welches briefkasten.php (SHA-256).
    briefkasten_bereit TEXT,
    briefkasten_sha256 TEXT CHECK (briefkasten_sha256 IS NULL OR length(briefkasten_sha256) = 64),
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    CHECK ((web_ordner IS NULL) = (publisher_ordner IS NULL) AND (web_ordner IS NULL) = (publisher_lage IS NULL)),
    CHECK ((adresse IS NULL) = (adresse_geprueft IS NULL)),
    CHECK (https IS NULL OR adresse IS NOT NULL),
    CHECK ((briefkasten_bereit IS NULL) = (briefkasten_sha256 IS NULL))
) STRICT;

-- Was nach Wissen der Werkstatt auf dem Webspace liegt: Eine Datei steht hier, sobald sie dort
-- unter ihrem Namen liegt. Pfade relativ zum Web-Ordner oder zu publisher/.
CREATE TABLE webspace_dateien (
    ort TEXT NOT NULL CHECK (ort IN ('web', 'publisher')),
    pfad TEXT NOT NULL CHECK (pfad <> '' AND pfad NOT GLOB '/*' AND length(pfad) <= 1024),
    groesse INTEGER NOT NULL CHECK (groesse >= 0),
    sha256 TEXT NOT NULL CHECK (length(sha256) = 64),
    hochgeladen TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    PRIMARY KEY (ort, pfad)
) STRICT, WITHOUT ROWID;

-- Jeder Lauf des Hochladens.
CREATE TABLE uebertragungen (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    -- Der Ordner der Ausgabe (<nummer>-<sha8>).
    ordner TEXT NOT NULL,
    begonnen TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    beendet TEXT,
    hochgeladen INTEGER NOT NULL DEFAULT 0 CHECK (hochgeladen >= 0),
    geloescht INTEGER NOT NULL DEFAULT 0 CHECK (geloescht >= 0),
    bytes INTEGER NOT NULL DEFAULT 0 CHECK (bytes >= 0),
    -- Dateien im Web-Ordner, die die Werkstatt nicht hochgeladen hat (bleiben liegen).
    fremd INTEGER NOT NULL DEFAULT 0 CHECK (fremd >= 0),
    -- Dateien, die mangels posix-rename kurz fehlten.
    mit_luecke INTEGER NOT NULL DEFAULT 0 CHECK (mit_luecke >= 0),
    -- Code des Fehlers, an dem der Lauf endete.
    fehler TEXT
) STRICT;

-- Die Schlüsselpaare des Briefkastens (X25519). Der private Teil liegt im Schlüsselbund als
-- briefkasten-<nummer>.
CREATE TABLE briefkasten_schluessel (
    nummer INTEGER PRIMARY KEY AUTOINCREMENT,
    oeffentlich BLOB NOT NULL UNIQUE CHECK (length(oeffentlich) = 32),
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    -- Seit wann ein briefkasten.php mit diesem Schlüssel auf dem Webspace liegt.
    hochgeladen TEXT,
    -- Seit wann ein neuerer Schlüssel gilt.
    abgeloest TEXT,
    -- Wann der private Teil aus dem Schlüsselbund entfernt wurde.
    entfernt TEXT,
    CHECK (entfernt IS NULL OR abgeloest IS NOT NULL)
) STRICT;

-- Die abgeholten Briefe. Jeder Inhalt ist reiner Text von außen.
CREATE TABLE briefe (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    -- Der Name im Eingang auf dem Server (<zeit>-<16 hex>.brief).
    datei TEXT NOT NULL UNIQUE,
    -- Die Zeit des Servers beim Empfang (aus dem Brief).
    empfangen TEXT NOT NULL,
    abgeholt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    seite TEXT NOT NULL,
    sprache TEXT NOT NULL,
    baustein TEXT NOT NULL,
    name TEXT NOT NULL,
    email TEXT NOT NULL,
    betreff TEXT NOT NULL,
    nachricht TEXT NOT NULL,
    -- NULL: Das Formular fragte nicht danach.
    einwilligung INTEGER CHECK (einwilligung IN (0, 1)),
    schluessel INTEGER NOT NULL REFERENCES briefkasten_schluessel (nummer),
    fassung TEXT NOT NULL,
    gelesen TEXT
) STRICT;

CREATE INDEX briefe_empfangen ON briefe (empfangen DESC);

-- Briefe, die schon in der Werkstatt sind (oder als Probe erledigt), deren Datei auf dem Server
-- aber noch gelöscht werden muss. So kommt kein Brief doppelt an, auch wenn das Löschen auf dem
-- Server scheiterte und der Brief in der Werkstatt schon wieder gelöscht ist.
CREATE TABLE eingang_erledigt (
    datei TEXT PRIMARY KEY,
    erledigt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT, WITHOUT ROWID;
