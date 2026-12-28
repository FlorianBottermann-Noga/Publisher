-- no-transaction
-- Publisher 1.0.0, Phase 2: verschlüsselte Beiträge und Seiten (E12), Passwort der ganzen Website
-- als bcrypt-Hash (E13), docs/UMBAU.md › 12.2.
--
-- Geschützte Inhalte tragen kein Argon2 mehr: Ihr Schlüssel (Salz und K aus PBKDF2) liegt im
-- Schlüsselbund, die Datenbank sagt nur, wie es um den Schutz steht:
--
--   texte.website_schutz        NULL | 'schluessel' | 'neu_setzen'
--   website_seiten.schutz_hash  NULL | 'schluessel' | 'neu_setzen'   (Name aus 0.29.0)
--
-- 'neu_setzen': Schutz aus einer früheren Fassung (Argon2). Er lässt sich nicht umrechnen; das
-- Veröffentlichen verweigert solche Inhalte, bis das Passwort neu gesetzt ist. Ebenso das Passwort
-- der ganzen Website: Ein Argon2-Hash entfällt, `zugriff` bleibt und verlangt ein neues.
--
-- `texte` muss neu angelegt werden, weil SQLite eine Tabellenregel (CHECK) nicht ändern kann. Das
-- geht nur ohne Fremdschlüssel (sonst löschte DROP TABLE die Revisionen mit) und deshalb ohne die
-- Transaktion von sqlx; die eigene Transaktion hier hält alles zusammen. Die Spalten bleiben in
-- ihrer Reihenfolge, nur `website_passwort_hash` heißt jetzt `website_schutz`.

PRAGMA foreign_keys = OFF;
PRAGMA legacy_alter_table = ON;
BEGIN IMMEDIATE;

CREATE TABLE texte_neu (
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
    website_schutz TEXT CHECK (website_schutz IN ('schluessel', 'neu_setzen')),
    website_kurz_zeigen INTEGER NOT NULL DEFAULT 0 CHECK (website_kurz_zeigen IN (0, 1)),
    vorschaubild BLOB REFERENCES medien (id) ON DELETE SET NULL,
    website_vorschaubild BLOB REFERENCES medien (id) ON DELETE SET NULL,
    geloescht_am TEXT,
    CHECK (NOT veroeffentlicht OR veroeffentlicht_am IS NOT NULL),
    CHECK (website_schutz IS NOT NULL OR NOT website_kurz_zeigen),
    CHECK (NOT veroeffentlicht OR website_revision IS NOT NULL)
) STRICT;

INSERT INTO texte_neu (
    id, titel, beschreibung, bloecke, woerter, revision, slug, veroeffentlicht, veroeffentlicht_am,
    erstellt, geaendert, sprache, angaben, website_revision, website_online_revision,
    website_erstmals_online, website_schutz, website_kurz_zeigen, vorschaubild, website_vorschaubild,
    geloescht_am
)
SELECT
    id, titel, beschreibung, bloecke, woerter, revision, slug, veroeffentlicht, veroeffentlicht_am,
    erstellt, geaendert, sprache, angaben, website_revision, website_online_revision,
    website_erstmals_online, CASE WHEN website_passwort_hash IS NULL THEN NULL ELSE 'neu_setzen' END,
    website_kurz_zeigen, vorschaubild, website_vorschaubild, geloescht_am
FROM texte;

DROP TABLE texte;
ALTER TABLE texte_neu RENAME TO texte;

CREATE UNIQUE INDEX texte_slug ON texte (slug);
CREATE INDEX texte_geaendert ON texte (geaendert DESC);
CREATE INDEX texte_papierkorb ON texte (geloescht_am) WHERE geloescht_am IS NOT NULL;
CREATE INDEX texte_veroeffentlicht ON texte (veroeffentlicht_am DESC) WHERE veroeffentlicht;
CREATE INDEX texte_vorschaubild ON texte (vorschaubild) WHERE vorschaubild IS NOT NULL;
CREATE INDEX texte_website_vorschaubild ON texte (website_vorschaubild) WHERE website_vorschaubild IS NOT NULL;

UPDATE website_seiten SET schutz_hash = 'neu_setzen' WHERE schutz_hash IS NOT NULL;

UPDATE website SET zugriff_hash = NULL WHERE zugriff_hash IS NOT NULL AND zugriff_hash NOT LIKE '$2y$%';
-- Benutzername der HTTP-Anmeldung (E13); nur Zeichen, die in `.htpasswd` nichts bedeuten.
ALTER TABLE website ADD COLUMN zugriff_name TEXT NOT NULL DEFAULT 'gast'
    CHECK (zugriff_name <> '' AND length(zugriff_name) <= 64 AND zugriff_name NOT GLOB '*[^A-Za-z0-9._-]*');

COMMIT;
PRAGMA legacy_alter_table = OFF;
PRAGMA foreign_keys = ON;
