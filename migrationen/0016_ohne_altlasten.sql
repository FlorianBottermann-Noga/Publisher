-- Publisher 1.0.0, Etappe 7d (docs/VEREINFACHUNG.md › Etappe 7): Das Programm prüft beim Öffnen
-- kein Favicon mehr nach, das Migration 0007 aus einer früheren Entwicklungsfassung übernommen hat.
-- Ein solches, noch ungeprüftes Favicon (`seite = 0`) entfällt; der Betreiber lädt es neu hoch.
-- Der Hinweis dazu in den Einstellungen entfällt ebenfalls.
DELETE FROM website_favicon WHERE seite = 0;
UPDATE website SET favicon_stand = NULL WHERE id = 1 AND NOT EXISTS (SELECT 1 FROM website_favicon);
DELETE FROM einstellungen WHERE schluessel = 'website.favicon_hinweis';
