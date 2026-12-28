-- Publisher 1.0.0, Phase 4, Schritt 4: Notfallsicherungen auf dem Webspace (docs/UMBAU.md › 12.4,
-- docs/SICHERUNG.md › Notfallsicherung).
--
-- Die Einstellung steht in `einstellungen`: `notfall.originale` (die Originale der Bibliothek
-- kommen mit; Vorgabe an).

-- Jeder Lauf einer Notfallsicherung: fertig (die Datei liegt in publisher/sicherung/),
-- fehlgeschlagen oder übersprungen (mit dem Grund). Ein Übersprung, der dem letzten Eintrag
-- gleicht, schreibt keine neue Zeile, sondern rückt dessen Zeit vor.
CREATE TABLE notfallsicherungen (
    nummer INTEGER PRIMARY KEY AUTOINCREMENT,
    zeit TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    -- Was den Lauf auslöste: ein gelungenes Hochladen oder der Befehl („Jetzt hochladen“).
    anlass TEXT NOT NULL CHECK (anlass IN ('automatisch', 'befehl')),
    stand TEXT NOT NULL CHECK (stand IN ('fertig', 'fehlgeschlagen', 'uebersprungen')),
    -- Name in publisher/sicherung/ (notfall-<JJJJMMTT-hhmmss>-<id8>.age).
    datei TEXT CHECK (datei IS NULL OR (datei GLOB 'notfall-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[0-9][0-9][0-9][0-9][0-9][0-9]-*.age' AND length(datei) = 36)),
    groesse INTEGER CHECK (groesse IS NULL OR groesse >= 0),
    sha256 TEXT CHECK (sha256 IS NULL OR (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*')),
    -- Ein ganzer Satz: der Grund (fehlgeschlagen, übersprungen) oder ein Hinweis (etwa fehlende
    -- Schlüssel).
    meldung TEXT,
    CHECK ((stand = 'fertig') = (datei IS NOT NULL AND groesse IS NOT NULL AND sha256 IS NOT NULL))
) STRICT;
