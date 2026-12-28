-- Publisher 1.0.0: Gliederung auf der Website (docs/TEXTE.md). Ein Text zeigt auf der Website auf
-- Wunsch ein Inhaltsverzeichnis aus seinen Überschriften: über dem Text (`oben`) oder links daneben
-- (`links`); NULL heißt keine Gliederung (Vorgabe). `gliederung` ist der Wunsch, wie `vorschaubild`
-- sofort im Entwurf; `website_gliederung` die Website-Fassung, die erst „Veröffentlichen“ setzt.
ALTER TABLE texte ADD COLUMN gliederung TEXT CHECK (gliederung IN ('oben', 'links'));
ALTER TABLE texte ADD COLUMN website_gliederung TEXT CHECK (website_gliederung IN ('oben', 'links'));
