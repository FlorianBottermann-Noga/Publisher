-- Publisher 1.0.0: vier kuratierte Themes (docs/VEREINFACHUNG.md › Etappe 3, V3/E30).
--
-- Sentimental, Linie, Satz und Fluss bleiben. Ein Entwurf mit einem entfallenen Theme (Blatt,
-- Raster, Folio, Panorama „baldruin“, Atelier „noga“) bekommt das Standard-Theme. Ältere
-- Veröffentlichungen behalten ihre Kennung; die Website zeichnet sie ebenfalls im Standard-Theme
-- (`website::themes::wirksam`).
UPDATE website SET theme = 'sentimental' WHERE theme NOT IN ('sentimental', 'linie', 'satz', 'fluss');
