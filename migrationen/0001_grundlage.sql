-- Publisher 1.0.0: Grundlage der Werkstatt. SQLite, eine Datei je Website.
--
-- Übernommen aus dem Schema von 0.29.0 (Migrationen 0001 bis 0120 auf PostgreSQL), ohne Konten,
-- KI, Kollaboration, Dienste, Wartung und Versand über SMTP (docs/UMBAU.md › 3.2).
--
-- Regeln (src/db.rs, docs/UMBAU.md › 12): Alle Tabellen sind STRICT. Zeitpunkte sind TEXT in UTC
-- mit genau sechs Nachkommastellen (2026-12-04T06:37:38.123456Z), so dass Text und Zeit gleich
-- sortieren; Kennungen sind BLOBs mit 16 Bytes; JSON ist TEXT; Wahrheitswerte sind 0 oder 1.
-- Regeln, die in PostgreSQL Trigger mit PL/pgSQL hielten, sind hier Trigger mit RAISE oder stehen
-- im Code (etwa: kein Ordner wird sein eigener Unterordner, weil Trigger in SQLite keine
-- rekursiven Abfragen kennen).

-- Der Augenblick in der Form der Zeitpunkte (src/db.rs, JETZT).
CREATE VIEW uhr AS SELECT strftime('%Y-%m-%dT%H:%M:%f000Z', 'now') AS jetzt;

-- ------------------------------------------------------------------ Einstellungen

CREATE TABLE einstellungen (
    schluessel TEXT PRIMARY KEY,
    wert TEXT NOT NULL CHECK (json_valid(wert)),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

-- ------------------------------------------------------------------ Bibliothek

CREATE TABLE medien_ordner (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    name TEXT NOT NULL,
    schluessel TEXT NOT NULL,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    eltern_id BLOB REFERENCES medien_ordner (id) ON DELETE SET NULL,
    farbe TEXT NOT NULL DEFAULT '#007783' CHECK (length(farbe) = 7 AND farbe GLOB '#[0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F]'),
    bild BLOB CHECK (bild IS NULL OR length(bild) <= 262144),
    bild_stand TEXT,
    CHECK (eltern_id IS NULL OR eltern_id <> id)
) STRICT;

CREATE UNIQUE INDEX medien_ordner_schluessel ON medien_ordner (schluessel);
CREATE INDEX medien_ordner_eltern ON medien_ordner (eltern_id);

CREATE TABLE medien (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    name TEXT NOT NULL,
    sha256 TEXT NOT NULL CHECK (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
    typ TEXT NOT NULL,
    -- Gruppe für den Filter der Bibliothek (in PostgreSQL die Funktion medien_typgruppe).
    typgruppe TEXT GENERATED ALWAYS AS (
        CASE
            WHEN typ = 'application/pdf' THEN 'pdf'
            WHEN substr(typ, 1, 6) = 'image/' THEN 'bild'
            WHEN substr(typ, 1, 6) = 'audio/' THEN 'audio'
            WHEN substr(typ, 1, 6) = 'video/' THEN 'video'
            WHEN substr(typ, 1, 5) = 'text/' OR substr(typ, 1, 16) = 'application/vnd.' OR typ IN ('application/msword', 'application/epub+zip') THEN 'dokument'
            ELSE 'sonstige'
        END
    ) VIRTUAL,
    groesse INTEGER NOT NULL CHECK (groesse >= 0),
    rechte TEXT NOT NULL DEFAULT '',
    beschreibung TEXT NOT NULL DEFAULT '',
    -- Absätze erschlossener Dokumente als JSON-Liste von Texten (Suche, Vorschau).
    absaetze TEXT CHECK (absaetze IS NULL OR json_type(absaetze) = 'array'),
    papierkorb INTEGER NOT NULL DEFAULT 0 CHECK (papierkorb IN (0, 1)),
    -- „Markiert“ und „zuletzt geöffnet“ (in 0.29.0 je Konto in medien_konto).
    markiert INTEGER NOT NULL DEFAULT 0 CHECK (markiert IN (0, 1)),
    geoeffnet TEXT,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    fokus_x INTEGER CHECK (fokus_x BETWEEN 0 AND 100),
    fokus_y INTEGER CHECK (fokus_y BETWEEN 0 AND 100),
    version_id BLOB NOT NULL REFERENCES medien_versionen (id) DEFERRABLE INITIALLY DEFERRED,
    ordner_id BLOB REFERENCES medien_ordner (id) ON DELETE SET NULL,
    CHECK ((fokus_x IS NULL) = (fokus_y IS NULL))
) STRICT;

CREATE INDEX medien_geaendert ON medien (geaendert DESC, id);
CREATE INDEX medien_typgruppe_idx ON medien (typgruppe, geaendert DESC, id);
CREATE INDEX medien_ordner_idx ON medien (ordner_id);
CREATE INDEX medien_sha256 ON medien (sha256);

CREATE TABLE medien_versionen (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    medium_id BLOB REFERENCES medien (id) ON DELETE SET NULL,
    nummer INTEGER NOT NULL CHECK (nummer >= 1),
    sha256 TEXT NOT NULL CHECK (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
    typ TEXT NOT NULL,
    groesse INTEGER NOT NULL CHECK (groesse >= 0),
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

CREATE UNIQUE INDEX medien_versionen_nummer ON medien_versionen (medium_id, nummer) WHERE medium_id IS NOT NULL;
CREATE INDEX medien_versionen_sha256 ON medien_versionen (sha256);

-- Markierungen und Notizen an Absätzen eines Dokuments.
CREATE TABLE medien_anmerkungen (
    medium_id BLOB NOT NULL REFERENCES medien (id) ON DELETE CASCADE,
    seite INTEGER NOT NULL,
    absatz INTEGER NOT NULL,
    markiert INTEGER NOT NULL DEFAULT 0 CHECK (markiert IN (0, 1)),
    notiz TEXT NOT NULL DEFAULT '',
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    PRIMARY KEY (medium_id, seite, absatz)
) STRICT;

-- Bildvarianten je Inhalt (kopie: SHA-256 der bereinigten Kopie).
CREATE TABLE medien_varianten (
    kopie TEXT PRIMARY KEY CHECK (length(kopie) = 64 AND kopie NOT GLOB '*[^0-9a-f]*'),
    verfahren INTEGER NOT NULL,
    breite INTEGER NOT NULL CHECK (breite > 0),
    hoehe INTEGER NOT NULL CHECK (hoehe > 0),
    varianten TEXT NOT NULL DEFAULT '[]' CHECK (json_type(varianten) = 'array'),
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

-- Bereinigte öffentliche Kopie eines Originals (ohne Metadaten).
CREATE TABLE medien_oeffentlich (
    sha256 TEXT PRIMARY KEY CHECK (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
    kopie TEXT NOT NULL CHECK (length(kopie) = 64 AND kopie NOT GLOB '*[^0-9a-f]*'),
    verfahren INTEGER NOT NULL,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

-- Volltextsuche der Bibliothek (in 0.29.0 tsvector): Zeile 0 je Datei hält Name und Beschreibung,
-- die Zeilen ab 1 je einen Absatz. Die Trigger halten sie in derselben Transaktion aktuell. Das
-- Löschen nach `medium` liest die ganze Tabelle (UNINDEXED); für die Bibliothek einer Website reicht
-- das, und es geschieht nur, wenn sich Name, Beschreibung oder Text einer Datei wirklich ändern.
CREATE VIRTUAL TABLE medien_suche USING fts5 (inhalt, medium UNINDEXED, nr UNINDEXED, tokenize = 'unicode61 remove_diacritics 2');

CREATE TRIGGER medien_suche_neu AFTER INSERT ON medien BEGIN
    INSERT INTO medien_suche (inhalt, medium, nr) VALUES (NEW.name || ' ' || NEW.beschreibung, NEW.id, 0);
    INSERT INTO medien_suche (inhalt, medium, nr) SELECT value, NEW.id, key + 1 FROM json_each(NEW.absaetze);
END;

CREATE TRIGGER medien_suche_aendern AFTER UPDATE OF name, beschreibung, absaetze ON medien
WHEN OLD.name IS NOT NEW.name OR OLD.beschreibung IS NOT NEW.beschreibung OR OLD.absaetze IS NOT NEW.absaetze BEGIN
    DELETE FROM medien_suche WHERE medium = OLD.id;
    INSERT INTO medien_suche (inhalt, medium, nr) VALUES (NEW.name || ' ' || NEW.beschreibung, NEW.id, 0);
    INSERT INTO medien_suche (inhalt, medium, nr) SELECT value, NEW.id, key + 1 FROM json_each(NEW.absaetze);
END;

CREATE TRIGGER medien_suche_loeschen AFTER DELETE ON medien BEGIN
    DELETE FROM medien_suche WHERE medium = OLD.id;
END;

-- ------------------------------------------------------------------ Texte

CREATE TABLE texte (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    titel TEXT NOT NULL,
    beschreibung TEXT NOT NULL DEFAULT '',
    bloecke TEXT NOT NULL DEFAULT '[]' CHECK (json_type(bloecke) = 'array'),
    woerter INTEGER NOT NULL DEFAULT 0,
    revision INTEGER NOT NULL DEFAULT 1,
    slug TEXT NOT NULL CHECK (slug <> '' AND slug NOT GLOB '*[^a-z0-9-]*' AND slug NOT GLOB '-*' AND slug NOT GLOB '*-' AND instr(slug, '--') = 0),
    veroeffentlicht INTEGER NOT NULL DEFAULT 0 CHECK (veroeffentlicht IN (0, 1)),
    veroeffentlicht_am TEXT,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    sprache TEXT NOT NULL DEFAULT 'de' CHECK (sprache IN ('de', 'en', 'fr', 'es')),
    angaben TEXT NOT NULL DEFAULT '[]' CHECK (json_type(angaben) = 'array'),
    website_revision INTEGER,
    website_online_revision INTEGER,
    website_erstmals_online TEXT,
    website_passwort_hash TEXT CHECK (website_passwort_hash IS NULL OR website_passwort_hash LIKE '$argon2%'),
    website_kurz_zeigen INTEGER NOT NULL DEFAULT 0 CHECK (website_kurz_zeigen IN (0, 1)),
    vorschaubild BLOB REFERENCES medien (id) ON DELETE SET NULL,
    website_vorschaubild BLOB REFERENCES medien (id) ON DELETE SET NULL,
    geloescht_am TEXT,
    CHECK (NOT veroeffentlicht OR veroeffentlicht_am IS NOT NULL),
    CHECK (website_passwort_hash IS NOT NULL OR NOT website_kurz_zeigen),
    CHECK (NOT veroeffentlicht OR website_revision IS NOT NULL)
) STRICT;

CREATE UNIQUE INDEX texte_slug ON texte (slug);
CREATE INDEX texte_geaendert ON texte (geaendert DESC);
CREATE INDEX texte_papierkorb ON texte (geloescht_am) WHERE geloescht_am IS NOT NULL;
CREATE INDEX texte_veroeffentlicht ON texte (veroeffentlicht_am DESC) WHERE veroeffentlicht;
CREATE INDEX texte_vorschaubild ON texte (vorschaubild) WHERE vorschaubild IS NOT NULL;
CREATE INDEX texte_website_vorschaubild ON texte (website_vorschaubild) WHERE website_vorschaubild IS NOT NULL;

CREATE TABLE text_revisionen (
    text_id BLOB NOT NULL REFERENCES texte (id) ON DELETE CASCADE,
    revision INTEGER NOT NULL,
    titel TEXT NOT NULL,
    beschreibung TEXT NOT NULL DEFAULT '',
    bloecke TEXT NOT NULL CHECK (json_type(bloecke) = 'array'),
    kategorien TEXT NOT NULL DEFAULT '[]' CHECK (json_type(kategorien) = 'array'),
    tags TEXT NOT NULL DEFAULT '[]' CHECK (json_type(tags) = 'array'),
    woerter INTEGER NOT NULL DEFAULT 0,
    gespeichert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    angaben TEXT NOT NULL DEFAULT '[]' CHECK (json_type(angaben) = 'array'),
    PRIMARY KEY (text_id, revision)
) STRICT;

CREATE TRIGGER text_revisionen_unveraenderlich BEFORE UPDATE ON text_revisionen BEGIN
    SELECT RAISE(ABORT, 'Revisionen sind unveränderlich');
END;

-- Sprachfassungen eines Textes (docs/SPRACHEN.md).
CREATE TABLE text_fassungen (
    text_id BLOB NOT NULL REFERENCES texte (id) ON DELETE CASCADE,
    sprache TEXT NOT NULL CHECK (sprache IN ('de', 'en', 'fr', 'es')),
    titel TEXT NOT NULL DEFAULT '',
    beschreibung TEXT NOT NULL DEFAULT '',
    bloecke TEXT NOT NULL DEFAULT '[]' CHECK (json_type(bloecke) = 'array'),
    woerter INTEGER NOT NULL DEFAULT 0,
    revision INTEGER NOT NULL DEFAULT 1,
    veroeffentlicht INTEGER NOT NULL DEFAULT 0 CHECK (veroeffentlicht IN (0, 1)),
    veroeffentlicht_am TEXT,
    basis_revision INTEGER NOT NULL DEFAULT 0,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    angaben TEXT NOT NULL DEFAULT '[]' CHECK (json_type(angaben) = 'array'),
    website_revision INTEGER,
    website_online_revision INTEGER,
    PRIMARY KEY (text_id, sprache),
    CHECK (NOT veroeffentlicht OR veroeffentlicht_am IS NOT NULL),
    CHECK (NOT veroeffentlicht OR website_revision IS NOT NULL)
) STRICT;

CREATE INDEX text_fassungen_veroeffentlicht ON text_fassungen (text_id) WHERE veroeffentlicht;

CREATE TABLE text_fassung_revisionen (
    text_id BLOB NOT NULL,
    sprache TEXT NOT NULL,
    revision INTEGER NOT NULL,
    titel TEXT NOT NULL,
    beschreibung TEXT NOT NULL DEFAULT '',
    bloecke TEXT NOT NULL CHECK (json_type(bloecke) = 'array'),
    woerter INTEGER NOT NULL DEFAULT 0,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    angaben TEXT NOT NULL DEFAULT '[]' CHECK (json_type(angaben) = 'array'),
    PRIMARY KEY (text_id, sprache, revision),
    FOREIGN KEY (text_id, sprache) REFERENCES text_fassungen (text_id, sprache) ON DELETE CASCADE
) STRICT;

CREATE TRIGGER text_fassung_revisionen_unveraenderlich BEFORE UPDATE ON text_fassung_revisionen BEGIN
    SELECT RAISE(ABORT, 'Revisionen sind unveränderlich');
END;

-- Verlauf eines Textes. Nur anfügen; gelöscht wird er nur mit dem Text selbst.
CREATE TABLE text_ereignisse (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    text_id BLOB NOT NULL REFERENCES texte (id) ON DELETE CASCADE,
    revision INTEGER,
    art TEXT NOT NULL CHECK (art IN ('angelegt', 'bearbeitet', 'website_vorgemerkt', 'website_veroeffentlicht', 'website_zurueckgezogen', 'website_schutz', 'blogbild')),
    zeit TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    daten TEXT NOT NULL DEFAULT '{}' CHECK (json_type(daten) = 'object'),
    tag TEXT
) STRICT;

CREATE UNIQUE INDEX text_ereignisse_bearbeitet ON text_ereignisse (text_id, tag) WHERE art = 'bearbeitet';
CREATE INDEX text_ereignisse_text ON text_ereignisse (text_id, zeit, id);

CREATE TRIGGER text_ereignisse_unveraenderlich BEFORE UPDATE ON text_ereignisse BEGIN
    SELECT RAISE(ABORT, 'Der Textverlauf ist unveränderlich');
END;

CREATE TRIGGER text_ereignisse_nur_mit_text BEFORE DELETE ON text_ereignisse
WHEN EXISTS (SELECT 1 FROM texte WHERE id = OLD.text_id) BEGIN
    SELECT RAISE(ABORT, 'Der Textverlauf ist unveränderlich');
END;

-- Kategorien und Schlagworte (Einordnung).
CREATE TABLE begriffe (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    art TEXT NOT NULL CHECK (art IN ('kategorie', 'tag')),
    name TEXT NOT NULL,
    schluessel TEXT NOT NULL,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    farbe TEXT CHECK (farbe IS NULL OR (length(farbe) = 7 AND farbe GLOB '#[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]'))
) STRICT;

CREATE UNIQUE INDEX begriffe_name ON begriffe (art, schluessel);

CREATE TABLE begriff_namen (
    begriff_id BLOB NOT NULL REFERENCES begriffe (id) ON DELETE CASCADE,
    sprache TEXT NOT NULL CHECK (sprache IN ('de', 'en', 'fr', 'es')),
    name TEXT NOT NULL CHECK (name <> ''),
    PRIMARY KEY (begriff_id, sprache)
) STRICT;

CREATE TABLE text_begriffe (
    text_id BLOB NOT NULL REFERENCES texte (id) ON DELETE CASCADE,
    begriff_id BLOB NOT NULL REFERENCES begriffe (id) ON DELETE CASCADE,
    folge INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (text_id, begriff_id)
) STRICT;

CREATE INDEX text_begriffe_begriff ON text_begriffe (begriff_id);

-- ------------------------------------------------------------------ Website

CREATE TABLE website_seiten (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    titel TEXT NOT NULL,
    slug TEXT NOT NULL,
    beschreibung TEXT NOT NULL DEFAULT '',
    navigation TEXT NOT NULL DEFAULT 'kopf' CHECK (navigation IN ('kopf', 'fuss', 'beide', 'keine')),
    position INTEGER NOT NULL DEFAULT 0,
    schutz_aktiv INTEGER NOT NULL DEFAULT 0 CHECK (schutz_aktiv IN (0, 1)),
    schutz_hash TEXT,
    bloecke TEXT NOT NULL DEFAULT '[]' CHECK (json_type(bloecke) = 'array'),
    revision INTEGER NOT NULL DEFAULT 1,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

CREATE UNIQUE INDEX website_seiten_slug ON website_seiten (slug);

CREATE TABLE website_seiten_fassungen (
    seite_id BLOB NOT NULL REFERENCES website_seiten (id) ON DELETE CASCADE,
    sprache TEXT NOT NULL CHECK (sprache IN ('de', 'en', 'fr', 'es')),
    titel TEXT NOT NULL DEFAULT '',
    beschreibung TEXT NOT NULL DEFAULT '',
    bloecke TEXT NOT NULL DEFAULT '[]' CHECK (json_type(bloecke) = 'array'),
    revision INTEGER NOT NULL DEFAULT 1,
    basis_revision INTEGER NOT NULL DEFAULT 0,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    PRIMARY KEY (seite_id, sprache)
) STRICT;

-- Gelöschte Seiten zum Wiederherstellen (Papierkorb der Website).
CREATE TABLE website_seiten_geloescht (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    seite TEXT NOT NULL CHECK (json_type(seite) = 'object'),
    fassungen TEXT NOT NULL DEFAULT '[]' CHECK (json_type(fassungen) = 'array'),
    blog INTEGER NOT NULL DEFAULT 0 CHECK (blog IN (0, 1)),
    geloescht TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    endgueltig TEXT NOT NULL,
    CHECK (endgueltig > geloescht)
) STRICT;

CREATE INDEX website_seiten_geloescht_endgueltig ON website_seiten_geloescht (endgueltig);

-- Der Entwurf der Website (eine Zeile).
CREATE TABLE website (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    name TEXT NOT NULL DEFAULT '',
    sprache TEXT NOT NULL DEFAULT 'de' CHECK (sprache IN ('de', 'en', 'fr', 'es')),
    adresse TEXT NOT NULL DEFAULT '',
    beschreibung TEXT NOT NULL DEFAULT '',
    theme TEXT NOT NULL DEFAULT 'blatt',
    farben_schema TEXT NOT NULL DEFAULT 'papier',
    farbe_hintergrund TEXT NOT NULL DEFAULT '#f3f2f2',
    farbe_text TEXT NOT NULL DEFAULT '#201e1d',
    farbe_akzent TEXT NOT NULL DEFAULT '#0088b0',
    blog_seite BLOB REFERENCES website_seiten (id) ON DELETE SET NULL,
    blog_layout TEXT NOT NULL DEFAULT 'liste' CHECK (blog_layout IN ('liste', 'raster', 'magazin', 'index')),
    zugriff TEXT NOT NULL DEFAULT 'oeffentlich' CHECK (zugriff IN ('oeffentlich', 'passwort')),
    zugriff_hash TEXT,
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    publisher_hinweis INTEGER NOT NULL DEFAULT 1 CHECK (publisher_hinweis IN (0, 1)),
    favicon_stand TEXT,
    sprachen TEXT NOT NULL DEFAULT '[]' CHECK (json_type(sprachen) = 'array'),
    beschreibungen TEXT NOT NULL DEFAULT '{}' CHECK (json_type(beschreibungen) = 'object'),
    menues TEXT NOT NULL DEFAULT '{"fuss": [], "kopf": []}' CHECK (json_type(menues) = 'object'),
    rahmen TEXT NOT NULL DEFAULT '{}' CHECK (json_type(rahmen) = 'object'),
    kacheln TEXT NOT NULL DEFAULT '[]' CHECK (json_type(kacheln) = 'array'),
    spalten TEXT NOT NULL DEFAULT '{}' CHECK (json_type(spalten) = 'object'),
    theme_optionen TEXT NOT NULL DEFAULT '{}' CHECK (json_type(theme_optionen) = 'object'),
    gestaltung INTEGER NOT NULL DEFAULT 1 CHECK (gestaltung BETWEEN 1 AND 99)
) STRICT;

INSERT INTO website (id) VALUES (1);

CREATE TABLE website_favicon (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    original BLOB NOT NULL,
    hintergrund_entfernen INTEGER NOT NULL DEFAULT 1 CHECK (hintergrund_entfernen IN (0, 1)),
    hintergrund_gefunden INTEGER NOT NULL DEFAULT 0 CHECK (hintergrund_gefunden IN (0, 1)),
    ico BLOB NOT NULL,
    png_32 BLOB NOT NULL,
    png_192 BLOB NOT NULL,
    png_512 BLOB NOT NULL,
    apple_180 BLOB NOT NULL,
    stand TEXT NOT NULL,
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

CREATE TABLE website_logos (
    sha256 TEXT PRIMARY KEY CHECK (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
    png BLOB NOT NULL,
    breite INTEGER NOT NULL CHECK (breite > 0),
    hoehe INTEGER NOT NULL CHECK (hoehe > 0),
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

-- Kontaktformular der Website. Die Nachrichten nimmt der Briefkasten an (briefkasten/).
CREATE TABLE kontaktformular (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    -- Adresse für die Benachrichtigung ohne Inhalt („Ein neuer Brief liegt bereit“).
    empfaenger TEXT NOT NULL DEFAULT '',
    einwilligung INTEGER NOT NULL DEFAULT 0 CHECK (einwilligung IN (0, 1)),
    betreff_feld INTEGER NOT NULL DEFAULT 1 CHECK (betreff_feld IN (0, 1)),
    datenschutz_seite BLOB REFERENCES website_seiten (id) ON DELETE SET NULL,
    texte TEXT NOT NULL DEFAULT '{}' CHECK (json_type(texte) = 'object'),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

INSERT INTO kontaktformular (id) VALUES (1);

-- Veröffentlichte Stände der Website. Unveränderlich; „zurücknehmen“ heißt einen früheren erneut
-- veröffentlichen.
CREATE TABLE veroeffentlichungen (
    nummer INTEGER PRIMARY KEY,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    inhalt TEXT NOT NULL CHECK (json_valid(inhalt))
) STRICT;

CREATE TRIGGER veroeffentlichungen_unveraenderlich BEFORE UPDATE ON veroeffentlichungen BEGIN
    SELECT RAISE(ABORT, 'Veröffentlichungen sind unveränderlich');
END;

-- ------------------------------------------------------------------ Protokoll

-- Was das Programm geändert hat, als Kette (src/protokoll.rs). Ändern verboten; löschen nur die
-- Aufbewahrung nach 400 Tagen.
CREATE TABLE protokoll (
    nummer INTEGER PRIMARY KEY AUTOINCREMENT,
    zeit TEXT NOT NULL,
    art TEXT NOT NULL CHECK (art <> '' AND art NOT GLOB '*[^a-z_]*' AND length(art) <= 40),
    name TEXT NOT NULL CHECK (name <> '' AND name NOT GLOB '*[^a-z0-9_]*' AND length(name) <= 80),
    objekt TEXT CHECK (objekt IS NULL OR length(objekt) <= 100),
    ergebnis TEXT NOT NULL CHECK (ergebnis IN ('erfolgreich', 'fehlgeschlagen')),
    code TEXT CHECK (code IS NULL OR length(code) <= 40),
    anfrage TEXT CHECK (anfrage IS NULL OR length(anfrage) <= 64),
    vorheriger_hash TEXT NOT NULL CHECK (length(vorheriger_hash) = 64 AND vorheriger_hash NOT GLOB '*[^0-9a-f]*'),
    eintrag_hash TEXT NOT NULL CHECK (length(eintrag_hash) = 64 AND eintrag_hash NOT GLOB '*[^0-9a-f]*')
) STRICT;

CREATE INDEX protokoll_zeit ON protokoll (zeit);

CREATE TRIGGER protokoll_unveraenderlich BEFORE UPDATE ON protokoll BEGIN
    SELECT RAISE(ABORT, 'Das Protokoll ist nur anfügbar');
END;

CREATE TRIGGER protokoll_nur_alte_loeschen BEFORE DELETE ON protokoll
WHEN OLD.zeit >= strftime('%Y-%m-%dT%H:%M:%f000Z', 'now', '-400 days') BEGIN
    SELECT RAISE(ABORT, 'Das Protokoll ist nur anfügbar');
END;
