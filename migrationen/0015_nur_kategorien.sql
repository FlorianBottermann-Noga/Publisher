-- Publisher 1.0.0: Kategorien sind die einzige Einordnung (docs/VEREINFACHUNG.md › Etappe 7,
-- V5/E32, 4.10).
--
-- Schlagworte entfallen samt ihrer Zuordnung zu Texten; frühere Revisionen verlieren die Liste
-- ihrer Schlagworte (`text_revisionen.tags`). Die Farbe der Begriffe entfällt, und weil es nur
-- noch Kategorien gibt, auch die Art (`art`). Eindeutig bleibt der Vergleichsschlüssel des Namens.
--
-- `DROP COLUMN` schreibt die Zeilen von `text_revisionen` neu, ohne den Auslöser
-- `text_revisionen_unveraenderlich` (er gilt für UPDATE) zu wecken; die Revisionen bleiben sonst
-- unverändert.

DELETE FROM text_begriffe WHERE begriff_id IN (SELECT id FROM begriffe WHERE art = 'tag');
DELETE FROM begriffe WHERE art = 'tag';

DROP INDEX begriffe_name;
ALTER TABLE begriffe DROP COLUMN art;
ALTER TABLE begriffe DROP COLUMN farbe;
CREATE UNIQUE INDEX begriffe_name ON begriffe (schluessel);

ALTER TABLE text_revisionen DROP COLUMN tags;
