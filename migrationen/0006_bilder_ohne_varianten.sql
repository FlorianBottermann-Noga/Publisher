-- Publisher 1.0.0: Publisher erzeugt keine Bilder (Entscheidung des Betreibers vom 7. 12. 2026).
-- Auf die Website geht die Datei des Betreibers, nur ohne Metadaten (`medien::metadaten`);
-- kleinere Größen für `srcset` gibt es nicht mehr, Ordnerbilder bleiben, wie sie hochgeladen
-- wurden.

-- Die Abmessungen der öffentlichen Datei (wie angezeigt, für `<img width height>`). Zeilen
-- älterer Verfahren haben keine; ihre Dateien entstehen beim nächsten Veröffentlichen neu.
ALTER TABLE medien_oeffentlich ADD COLUMN breite INTEGER CHECK (breite IS NULL OR breite > 0);
ALTER TABLE medien_oeffentlich ADD COLUMN hoehe INTEGER CHECK (hoehe IS NULL OR hoehe > 0);

-- Kleinere Größen: entfallen. Ihre Dateien in der öffentlichen Ablage räumt `website::aufraeumen`
-- ab, sobald keine Veröffentlichung sie mehr nennt.
DROP TABLE medien_varianten;

-- Ordnerbilder: die Datei des Betreibers ohne Metadaten (bis 1 MB) mit ihrem Medientyp statt
-- eines PNG mit 128 Pixeln. Die Grenze im CHECK der alten Spalte lässt sich nicht ändern, also
-- eine neue Spalte, die den Namen übernimmt; vorhandene Bilder bleiben (als PNG).
ALTER TABLE medien_ordner ADD COLUMN bild_typ TEXT CHECK (bild_typ IS NULL OR bild_typ IN ('image/png', 'image/jpeg', 'image/gif', 'image/webp'));
ALTER TABLE medien_ordner ADD COLUMN bild_datei BLOB CHECK (bild_datei IS NULL OR length(bild_datei) <= 1048576);
UPDATE medien_ordner SET bild_datei = bild, bild_typ = 'image/png' WHERE bild IS NOT NULL;
ALTER TABLE medien_ordner DROP COLUMN bild;
ALTER TABLE medien_ordner RENAME COLUMN bild_datei TO bild;
