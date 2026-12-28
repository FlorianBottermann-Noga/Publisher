-- no-transaction
-- Publisher 1.0.0: Seiten werden Texte (docs/VEREINFACHUNG.md › Etappe 2c, V1/E28).
--
-- Alles, was man schreibt, ist ein Text. Wo er erscheint, sagt `ort`: `hier` (privat), `seite`
-- (Seite der Website mit eigener Adresse) oder `beitrag` (Beitrag im Blog). Die Startseite ist eine
-- Seite mit Kennzeichen (`startseite`). Wie bei `auf_website` aus Etappe 1 ist `ort` der Wunsch;
-- wo die Website-Fassung steht, sagt `website_ort`, und das setzt erst „Veröffentlichen“.
--
-- Seiten und Beiträge haben getrennte Adressräume (`/<slug>/` und `/beitraege/<slug>/`): Eine
-- Adresse ist je Raum eindeutig.
--
-- Die Seiten (`website_seiten`) gehen mit ihrer Kennung in `texte` auf; Menüs, Blog, Kopf und Fuß,
-- Kontaktformular und Schlüssel (`inhalt-<id>`) verweisen weiter auf sie. Ihre Bausteine übersetzt
-- das Programm nach der Migration in das Format der Texte (`website::umzug`, über
-- `website::bausteine::aus_seite`); bis dahin liegen sie in `umzug_seiten`. Dorthin gehen auch die
-- Kacheln der Startseite: Sie entfallen, an ihre Stelle tritt der Baustein „Neueste Beiträge“.
--
-- `website` und `kontaktformular` müssen neu angelegt werden, weil ihre Fremdschlüssel auf
-- `website_seiten` zeigen und SQLite sie nicht ändern kann. Das geht nur ohne Fremdschlüssel (sonst
-- setzte DROP TABLE die Verweise auf NULL) und deshalb ohne die Transaktion von sqlx; die eigene
-- Transaktion hier hält alles zusammen (wie in 0002). Der Papierkorb der Seiten (10 Minuten)
-- entfällt; Seiten liegen wie jeder Text im Papierkorb der Texte.

PRAGMA foreign_keys = OFF;
PRAGMA legacy_alter_table = ON;
BEGIN IMMEDIATE;

ALTER TABLE texte ADD COLUMN ort TEXT NOT NULL DEFAULT 'hier' CHECK (ort IN ('hier', 'seite', 'beitrag'));
ALTER TABLE texte ADD COLUMN startseite INTEGER NOT NULL DEFAULT 0 CHECK (startseite IN (0, 1));
ALTER TABLE texte ADD COLUMN website_ort TEXT CHECK (website_ort IN ('seite', 'beitrag'));

UPDATE texte SET ort = CASE WHEN auf_website THEN 'beitrag' ELSE 'hier' END,
    website_ort = CASE WHEN veroeffentlicht THEN 'beitrag' END;
ALTER TABLE texte DROP COLUMN auf_website;

DROP INDEX texte_slug;
CREATE UNIQUE INDEX texte_adresse ON texte (ort = 'seite', slug);
CREATE UNIQUE INDEX texte_startseite ON texte (startseite) WHERE startseite;

CREATE TABLE umzug_seiten (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    bausteine TEXT NOT NULL CHECK (json_type(bausteine) = 'array'),
    kacheln TEXT NOT NULL DEFAULT '[]' CHECK (json_type(kacheln) = 'array')
) STRICT;

-- Online ist eine Seite, wenn die Website schon einmal veröffentlicht wurde; sie gilt dann mit
-- ihrem jetzigen Stand als Website-Fassung (Revision 1). Ihr Entwurf ging bisher ohnehin mit jeder
-- Veröffentlichung hinaus.
INSERT INTO texte (id, titel, beschreibung, bloecke, woerter, revision, slug, veroeffentlicht, veroeffentlicht_am,
    erstellt, geaendert, website_revision, website_online_revision, website_erstmals_online, website_schutz, ort, startseite, website_ort)
SELECT s.id, s.titel, s.beschreibung, '[]', 0, 1,
    CASE WHEN s.slug <> '/' THEN substr(s.slug, 2)
         WHEN EXISTS (SELECT 1 FROM website_seiten x WHERE x.slug = '/startseite') THEN 'start-' || lower(hex(randomblob(3)))
         ELSE 'startseite' END,
    1, s.erstellt, s.erstellt, s.geaendert, 1,
    CASE WHEN EXISTS (SELECT 1 FROM veroeffentlichungen) THEN 1 END,
    CASE WHEN EXISTS (SELECT 1 FROM veroeffentlichungen) THEN s.erstellt END,
    CASE WHEN s.schutz_aktiv THEN s.schutz_hash END,
    'seite', s.slug = '/', 'seite'
FROM website_seiten s ORDER BY s.position, s.erstellt, s.slug;

INSERT INTO umzug_seiten (id, bausteine, kacheln)
SELECT s.id, s.bloecke, CASE WHEN s.slug = '/' THEN (SELECT w.kacheln FROM website w WHERE w.id = 1) ELSE '[]' END
FROM website_seiten s;

CREATE TABLE website_neu (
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
    blog_seite BLOB REFERENCES texte (id) ON DELETE SET NULL,
    blog_layout TEXT NOT NULL DEFAULT 'liste' CHECK (blog_layout IN ('liste', 'raster', 'magazin', 'index')),
    zugriff TEXT NOT NULL DEFAULT 'oeffentlich' CHECK (zugriff IN ('oeffentlich', 'passwort')),
    zugriff_hash TEXT,
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    publisher_hinweis INTEGER NOT NULL DEFAULT 1 CHECK (publisher_hinweis IN (0, 1)),
    favicon_stand TEXT,
    menues TEXT NOT NULL DEFAULT '{"fuss": [], "kopf": []}' CHECK (json_type(menues) = 'object'),
    rahmen TEXT NOT NULL DEFAULT '{}' CHECK (json_type(rahmen) = 'object'),
    spalten TEXT NOT NULL DEFAULT '{}' CHECK (json_type(spalten) = 'object'),
    theme_optionen TEXT NOT NULL DEFAULT '{}' CHECK (json_type(theme_optionen) = 'object'),
    gestaltung INTEGER NOT NULL DEFAULT 1 CHECK (gestaltung BETWEEN 1 AND 99),
    zugriff_name TEXT NOT NULL DEFAULT 'gast'
        CHECK (zugriff_name <> '' AND length(zugriff_name) <= 64 AND zugriff_name NOT GLOB '*[^A-Za-z0-9._-]*')
) STRICT;
INSERT INTO website_neu (id, name, sprache, adresse, beschreibung, theme, farben_schema, farbe_hintergrund, farbe_text, farbe_akzent,
    blog_seite, blog_layout, zugriff, zugriff_hash, geaendert, publisher_hinweis, favicon_stand, menues, rahmen, spalten, theme_optionen,
    gestaltung, zugriff_name)
SELECT id, name, sprache, adresse, beschreibung, theme, farben_schema, farbe_hintergrund, farbe_text, farbe_akzent,
    blog_seite, blog_layout, zugriff, zugriff_hash, geaendert, publisher_hinweis, favicon_stand, menues, rahmen, spalten, theme_optionen,
    gestaltung, zugriff_name
FROM website;
DROP TABLE website;
ALTER TABLE website_neu RENAME TO website;

CREATE TABLE kontaktformular_neu (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    -- Adresse für die Benachrichtigung ohne Inhalt („Ein neuer Brief liegt bereit“).
    empfaenger TEXT NOT NULL DEFAULT '',
    einwilligung INTEGER NOT NULL DEFAULT 0 CHECK (einwilligung IN (0, 1)),
    betreff_feld INTEGER NOT NULL DEFAULT 1 CHECK (betreff_feld IN (0, 1)),
    datenschutz_seite BLOB REFERENCES texte (id) ON DELETE SET NULL,
    texte TEXT NOT NULL DEFAULT '{}' CHECK (json_type(texte) = 'object'),
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;
INSERT INTO kontaktformular_neu (id, empfaenger, einwilligung, betreff_feld, datenschutz_seite, texte, geaendert)
SELECT id, empfaenger, einwilligung, betreff_feld, datenschutz_seite, texte, geaendert FROM kontaktformular;
DROP TABLE kontaktformular;
ALTER TABLE kontaktformular_neu RENAME TO kontaktformular;

DROP TABLE website_seiten_geloescht;
DROP TABLE website_seiten;

COMMIT;
PRAGMA legacy_alter_table = OFF;
PRAGMA foreign_keys = ON;
