-- Publisher 1.0.0, Phase 4, Schritt 2: Abgleich des Webspace mit der hochgeladenen Ausgabe
-- (docs/UMBAU.md › 12.4, docs/SICHERHEIT.md › 9).
--
-- Die Einstellungen stehen in `einstellungen`: `abgleich.reparieren` (Vorgabe an) und
-- `abgleich.zeiger` (die zuletzt geprüfte Stichprobe der Bilder, Schriften und verschlüsselten
-- Bilder).

-- Jeder Lauf des Abgleichs. Die Zeile entsteht mit dem Beginn; Stufe und Zahlen kommen am Ende.
CREATE TABLE abgleiche (
    nummer INTEGER PRIMARY KEY AUTOINCREMENT,
    begonnen TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now')),
    beendet TEXT,
    -- Was den Lauf auslöste: ein Hochladen, die erste Runde nach dem Start, der Takt von sechs
    -- Stunden oder der Knopf in Website › Webspace.
    anlass TEXT NOT NULL CHECK (anlass IN ('hochladen', 'start', 'takt', 'knopf')),
    -- Der geprüfte Ordner der Ausgabe (<nummer>-<sha8>); NULL, wenn es keinen gab.
    ordner TEXT,
    -- NULL, solange der Lauf nicht beendet ist.
    stufe TEXT CHECK (stufe IN ('gruen', 'gelb', 'rot')),
    -- Dateien, deren Inhalt geprüft wurde (über HTTPS oder SFTP).
    geprueft INTEGER NOT NULL DEFAULT 0 CHECK (geprueft >= 0),
    -- Einträge im Web-Ordner, die nicht zur Website gehören (ein fremder Ordner zählt einmal).
    fremd INTEGER NOT NULL DEFAULT 0 CHECK (fremd >= 0),
    -- Dateien der Website, die auf dem Webspace fehlen.
    fehlend INTEGER NOT NULL DEFAULT 0 CHECK (fehlend >= 0),
    -- Dateien der Website mit anderer Größe oder anderem Inhalt, `stand.json` eingeschlossen.
    veraendert INTEGER NOT NULL DEFAULT 0 CHECK (veraendert >= 0),
    -- Dateien, die auf dem Webspace stimmen, die der Webserver aber anders ausliefert.
    anders INTEGER NOT NULL DEFAULT 0 CHECK (anders >= 0),
    -- Davon in diesem Lauf behoben: Fremdes in der Quarantäne, Fehlendes und Verändertes neu
    -- hochgeladen und noch einmal geprüft.
    repariert INTEGER NOT NULL DEFAULT 0 CHECK (repariert >= 0),
    -- Der Ordner in publisher/, in den Fremdes wanderte (quarantaene/abgleich-<zeit>).
    quarantaene TEXT,
    -- Was der Lauf fand und tat, als Sätze für die Oberfläche.
    meldungen TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(meldungen) AND json_type(meldungen) = 'array'),
    -- Code des Fehlers, an dem der Lauf endete.
    fehler TEXT,
    CHECK ((beendet IS NULL) = (stufe IS NULL))
) STRICT;
