-- Publisher 1.0.0: ein Papierkorb mit 30 Tagen (docs/VEREINFACHUNG.md › Etappe 6, 4.8).
--
-- Dateien der Bibliothek wissen jetzt, seit wann sie im Papierkorb liegen; nach 30 Tagen löscht
-- Publisher sie wie Texte endgültig. Was schon im Papierkorb liegt, zählt ab dieser Fassung.
ALTER TABLE medien ADD COLUMN papierkorb_seit TEXT;
UPDATE medien SET papierkorb_seit = (SELECT jetzt FROM uhr) WHERE papierkorb = 1;
CREATE INDEX medien_papierkorb ON medien (papierkorb_seit) WHERE papierkorb_seit IS NOT NULL;
