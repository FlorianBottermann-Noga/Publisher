-- Publisher 1.3.0: Wartungsmodus. Solange `wartung` an ist, zeigt die Website statt ihrer Seiten einen
-- Hinweis; Impressum, Datenschutzerklärung und Nutzungsbedingungen bleiben erreichbar
-- (src/website/wartung.rs). `wartung_text` ist der eigene Satz dazu, leer gilt der vorgegebene. Beides
-- wirkt sofort, ohne Veröffentlichung, wie der Zugriff.
ALTER TABLE website ADD COLUMN wartung INTEGER NOT NULL DEFAULT 0 CHECK (wartung IN (0, 1));
ALTER TABLE website ADD COLUMN wartung_text TEXT NOT NULL DEFAULT '';
