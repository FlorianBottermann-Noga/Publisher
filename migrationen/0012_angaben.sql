-- Publisher 1.0.0: Website › Angaben (docs/VEREINFACHUNG.md › Etappe 4a, V8/E35).
--
-- Die Pflichtangaben: Name, Anschrift, E-Mail und auf Wunsch Telefon. Aus ihnen legt die Werkstatt
-- Impressum und Datenschutzerklärung als Vorlage an; im Fuß stehen sie ab Etappe 4b.
ALTER TABLE website ADD COLUMN angaben_name TEXT NOT NULL DEFAULT '';
ALTER TABLE website ADD COLUMN angaben_anschrift TEXT NOT NULL DEFAULT '';
ALTER TABLE website ADD COLUMN angaben_email TEXT NOT NULL DEFAULT '';
ALTER TABLE website ADD COLUMN angaben_telefon TEXT NOT NULL DEFAULT '';

-- Das Kontaktformular verweist von nun an auf die Datenschutzerklärung der Website. War nur am
-- Formular eine eingestellt, wird sie die der Website. Die Spalten für eigene Texte, Betreff-Feld,
-- Einwilligung und Datenschutzseite bleiben ungelesen.
UPDATE website SET rahmen = json_set(rahmen, '$.datenschutz', json_object('seite', lower(
        substr(hex(k.datenschutz_seite), 1, 8) || '-' || substr(hex(k.datenschutz_seite), 9, 4) || '-' ||
        substr(hex(k.datenschutz_seite), 13, 4) || '-' || substr(hex(k.datenschutz_seite), 17, 4) || '-' ||
        substr(hex(k.datenschutz_seite), 21, 12))))
FROM kontaktformular k
WHERE website.id = 1 AND k.id = 1 AND k.datenschutz_seite IS NOT NULL
  AND COALESCE(json_type(website.rahmen, '$.datenschutz'), 'null') = 'null';
