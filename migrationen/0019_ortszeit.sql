-- Publisher 1.0.0: Das Datum eines Beitrags steht auf der Website in der Ortszeit, in der sein
-- Zeitpunkt gesetzt wurde, nicht in UTC (ein Beitrag für den 1. März, 0 Uhr in Mitteleuropa, trug
-- sonst den 28. Februar). Publisher rechnet ohne Zeitzonen: Die Oberfläche gibt beim Setzen den
-- Versatz der Ortszeit zur UTC in Minuten mit (östlich positiv, 60 für MEZ, -300 für New York im
-- Winter), und der Bau rechnet nur mit dieser Zahl, auf jedem Rechner gleich. `geplant_versatz`
-- gehört zum Wunsch `geplant_am`, `veroeffentlicht_versatz` zu `veroeffentlicht_am`. Vorgabe 0:
-- Bestehende Beiträge zeigen ihr Datum wie bisher. Die Grenzen sind die der Zeitzonen der Erde
-- (UTC-12:00 bis UTC+14:00).
ALTER TABLE texte ADD COLUMN veroeffentlicht_versatz INTEGER NOT NULL DEFAULT 0 CHECK (veroeffentlicht_versatz BETWEEN -720 AND 840);
ALTER TABLE texte ADD COLUMN geplant_versatz INTEGER NOT NULL DEFAULT 0 CHECK (geplant_versatz BETWEEN -720 AND 840);
