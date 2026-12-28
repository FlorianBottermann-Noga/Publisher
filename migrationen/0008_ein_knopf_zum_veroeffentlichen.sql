-- Publisher 1.0.0: Ein Knopf zum Veröffentlichen (docs/VEREINFACHUNG.md › Etappe 1, V2/E29).
--
-- Ob ein Text auf die Website gehört, sagt der Text selbst: `auf_website`, dazu für einen Text, der
-- noch nie online war, „Erscheint am“ (`geplant_am`). Die Website-Fassung (`veroeffentlicht`,
-- `website_revision`, `website_vorschaubild`, `veroeffentlicht_am`) bleibt, wie sie war, und setzt
-- erst „Veröffentlichen“ auf die gespeicherte Revision; ein Vormerken gibt es in der Oberfläche
-- nicht mehr. Was die Person im Fenster „Veröffentlichen“ nicht anhakt, bleibt zurückgehalten
-- (`zurueckgehalten`), bis sie es wieder anhakt.
ALTER TABLE texte ADD COLUMN auf_website INTEGER NOT NULL DEFAULT 0 CHECK (auf_website IN (0, 1));
ALTER TABLE texte ADD COLUMN geplant_am TEXT;
ALTER TABLE texte ADD COLUMN zurueckgehalten INTEGER NOT NULL DEFAULT 0 CHECK (zurueckgehalten IN (0, 1));

-- Was vorgemerkt ist, gehört auf die Website; ein geplanter Text behält seinen Zeitpunkt. Damit
-- wartet nach dem Wechsel nichts Neues, und eine frühere Vormerkung geht wie bisher mit der nächsten
-- Veröffentlichung online.
UPDATE texte SET auf_website = veroeffentlicht,
    geplant_am = CASE WHEN veroeffentlicht AND website_erstmals_online IS NULL AND veroeffentlicht_am > (SELECT jetzt FROM uhr) THEN veroeffentlicht_am END;
