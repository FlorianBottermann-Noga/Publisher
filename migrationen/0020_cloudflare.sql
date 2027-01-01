-- Publisher 1.2.0: Cloudflare Pages als Ziel der Veröffentlichung, statt eines Webspace mit SFTP
-- (docs/SICHERHEIT.md › 6.6).
--
-- Kein Geheimnis steht hier: Das API-Token liegt im Schlüsselbund (docs/SICHERHEIT.md › 11).

-- Das Projekt bei Cloudflare Pages, höchstens eine Zeile. Sie entsteht mit dem Verbinden und
-- verschwindet mit „Cloudflare trennen“. Eine Website hat entweder einen Webspace oder diese Zeile.
CREATE TABLE cloudflare (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    -- Die Konto-ID (Account ID).
    konto TEXT NOT NULL CHECK (length(konto) = 32 AND konto NOT GLOB '*[^0-9a-f]*'),
    projekt TEXT NOT NULL CHECK (projekt <> '' AND length(projekt) <= 58 AND projekt NOT GLOB '*[^0-9a-z-]*'),
    -- Der Zweig, dessen Veröffentlichungen Besucher sehen (production_branch).
    zweig TEXT NOT NULL CHECK (zweig <> '' AND length(zweig) <= 255),
    -- Die feste Adresse des Projekts (<name>.pages.dev).
    adresse TEXT NOT NULL CHECK (adresse GLOB '?*.pages.dev'),
    -- Die Domains des Projekts beim letzten Kontakt, als JSON-Liste (ohne die feste Adresse).
    domains TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(domains)),
    -- Die Veröffentlichungen, die Publisher dort angelegt hat und die es noch gibt (Cloudflares
    -- Kennungen als JSON-Liste); die letzte sehen Besucher, die anderen löscht der nächste Lauf.
    eigene TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(eigene)),
    -- Wann Cloudflare zuletzt eine Veröffentlichung bestätigt hat; NULL: noch keine.
    online TEXT,
    verbunden TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f000Z', 'now'))
) STRICT;
