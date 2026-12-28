-- Publisher 1.0.0: Favicon und Logo der Website so, wie der Betreiber sie hochlädt. Publisher
-- erzeugt keine Bilder mehr (kein Neukodieren, kein Verkleinern, kein Freistellen, keine weiteren
-- Größen, kein ICO); auf die Website geht die Datei des Betreibers, nur ohne Metadaten
-- (src/medien/metadaten.rs).

-- Favicon: eine quadratische PNG-Datei (`website::favicon`). Die berechneten Größen (ICO, PNG 32,
-- 192 und 512, Kachel 180) und die Einstellung zum Hintergrund entfallen. Übernommen wird nur das
-- aufbewahrte Original, das die frühere Fassung aus dem hochgeladenen Bild gemacht hatte (als PNG
-- neu kodiert, höchstens 1024 Pixel je Seite, nicht unbedingt quadratisch). Ob es die neuen Regeln
-- erfüllt, kann SQL nicht prüfen: `seite = 0` heißt „noch nicht geprüft“, und das Programm prüft
-- es beim Öffnen der Website (`website::favicon::uebernommenes_pruefen`). Erfüllt es sie, bleibt
-- es; sonst entfällt es mit einem Eintrag im Protokoll und einem Hinweis in der Oberfläche.
CREATE TABLE website_favicon_neu (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    -- Die PNG-Datei, wie sie auf die Website geht (ohne Metadaten).
    daten BLOB NOT NULL,
    -- Kantenlänge in Pixeln; 0: aus einer früheren Fassung übernommen, noch nicht geprüft.
    seite INTEGER NOT NULL CHECK (seite >= 0),
    stand TEXT NOT NULL,
    geaendert TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

INSERT INTO website_favicon_neu (id, daten, seite, stand, geaendert)
SELECT id, original, 0, stand, geaendert FROM website_favicon;

DROP TABLE website_favicon;
ALTER TABLE website_favicon_neu RENAME TO website_favicon;

-- Logos: die Datei des Betreibers mit ihrem Medientyp. Bisherige Logos sind PNG, die die frühere
-- Fassung schon ohne Metadaten neu kodiert hatte; sie bleiben, wie sie sind.
CREATE TABLE website_logos_neu (
    sha256 TEXT PRIMARY KEY CHECK (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
    typ TEXT NOT NULL CHECK (typ IN ('image/png', 'image/jpeg', 'image/webp', 'image/gif')),
    daten BLOB NOT NULL,
    breite INTEGER NOT NULL CHECK (breite > 0),
    hoehe INTEGER NOT NULL CHECK (hoehe > 0),
    erstellt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;

INSERT INTO website_logos_neu (sha256, typ, daten, breite, hoehe, erstellt)
SELECT sha256, 'image/png', png, breite, hoehe, erstellt FROM website_logos;

DROP TABLE website_logos;
ALTER TABLE website_logos_neu RENAME TO website_logos;
