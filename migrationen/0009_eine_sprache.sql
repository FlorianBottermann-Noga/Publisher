-- Publisher 1.0.0: Eine Website hat eine Sprache (docs/VEREINFACHUNG.md › Etappe 2b, V6/E33).
--
-- Fassungen in weiteren Sprachen entfallen ganz: für Texte, Seiten und die Namen von Kategorien und
-- Schlagworten, dazu die weiteren Sprachen der Website und ihre Kurzbeschreibungen je Sprache.
-- Ein Text hat keine eigene Sprache mehr; er steht in der Sprache seiner Website (`website.sprache`).
-- Die Oberfläche bleibt viersprachig.
DROP TRIGGER text_fassung_revisionen_unveraenderlich;
DROP TABLE text_fassung_revisionen;
DROP TABLE text_fassungen;
DROP TABLE website_seiten_fassungen;
DROP TABLE begriff_namen;

ALTER TABLE texte DROP COLUMN sprache;
ALTER TABLE website DROP COLUMN sprachen;
ALTER TABLE website DROP COLUMN beschreibungen;
ALTER TABLE website_seiten_geloescht DROP COLUMN fassungen;
