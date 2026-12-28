-- Publisher 1.0.0, Website-Baukasten: das eigene Design über dem Theme (`website::design`) als
-- JSON-Objekt mit Schrift, Ecken, Knöpfen, Abstand, Breite und Kopf. `{}` heißt: alles wie vom
-- Theme vorgegeben. Wie Theme und Farben gehört es zum Entwurf und wird erst mit der
-- Veröffentlichung öffentlich. Die früheren Spalten `gestaltung`, `theme_optionen` und `spalten`
-- bleiben ungelesen.
ALTER TABLE website ADD COLUMN design TEXT NOT NULL DEFAULT '{}';
