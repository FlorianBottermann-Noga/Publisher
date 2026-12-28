-- no-transaction
-- Publisher 1.0.0: Die Bibliothek ist kein Recherchewerkzeug mehr (docs/VEREINFACHUNG.md › Etappe 7,
-- V4/E31, 4.9).
--
-- Es entfallen die Leseansicht mit ihren erschlossenen Absätzen (`absaetze`), die Anmerkungen
-- (`medien_anmerkungen`), die Volltextsuche (`medien_suche` mit ihren Triggern), der Stern
-- (`markiert`), „zuletzt geöffnet“ (`geoeffnet`) und die Dateistände (`medien_versionen`, deren
-- Nummer immer 1 war). Gefunden wird eine Datei über Ordner, Medientyp und ihren Namen.
--
-- `medien` muss neu angelegt werden, weil SQLite eine Spalte mit Fremdschlüssel (`version_id`) nicht
-- entfernen kann. Das geht nur ohne Fremdschlüssel (sonst verlören die Texte beim DROP TABLE ihr
-- Titelbild) und deshalb ohne die Transaktion von sqlx; die eigene Transaktion hier hält alles
-- zusammen (wie 0002).

PRAGMA foreign_keys = OFF;
PRAGMA legacy_alter_table = ON;
BEGIN IMMEDIATE;

DROP TABLE medien_suche;
DROP TABLE medien_anmerkungen;
DROP TABLE medien_versionen;

CREATE TABLE medien_neu (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    name TEXT NOT NULL,
    sha256 TEXT NOT NULL CHECK (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
    typ TEXT NOT NULL,
    -- Gruppe für den Filter der Bibliothek.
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
    papierkorb INTEGER NOT NULL DEFAULT 0 CHECK (papierkorb IN (0, 1)),
    papierkorb_seit TEXT,
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    fokus_x INTEGER CHECK (fokus_x BETWEEN 0 AND 100),
    fokus_y INTEGER CHECK (fokus_y BETWEEN 0 AND 100),
    ordner_id BLOB REFERENCES medien_ordner (id) ON DELETE SET NULL,
    CHECK ((fokus_x IS NULL) = (fokus_y IS NULL))
) STRICT;

INSERT INTO medien_neu (id, name, sha256, typ, groesse, rechte, beschreibung, papierkorb, papierkorb_seit, erstellt, geaendert, fokus_x, fokus_y, ordner_id)
SELECT id, name, sha256, typ, groesse, rechte, beschreibung, papierkorb, papierkorb_seit, erstellt, geaendert, fokus_x, fokus_y, ordner_id
FROM medien;

DROP TABLE medien;
ALTER TABLE medien_neu RENAME TO medien;

CREATE INDEX medien_geaendert ON medien (geaendert DESC, id);
CREATE INDEX medien_typgruppe_idx ON medien (typgruppe, geaendert DESC, id);
CREATE INDEX medien_ordner_idx ON medien (ordner_id);
CREATE INDEX medien_sha256 ON medien (sha256);
CREATE INDEX medien_papierkorb ON medien (papierkorb_seit) WHERE papierkorb_seit IS NOT NULL;

COMMIT;
PRAGMA legacy_alter_table = OFF;
PRAGMA foreign_keys = ON;
