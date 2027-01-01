# Texte ab Fassung 0.9.0: Website-Achse, feste Website-Fassung, Verlauf

Server: `src/inhalte/texte.rs`, `src/inhalte/fassungen.rs`, `src/inhalte/verlauf.rs`,
`src/inhalte/oeffentlich.rs`, `src/inhalte/beitragsschutz.rs`. Die Befehle stehen in
`docs/BEFEHLE.md`. Konflikte beim Bearbeiten regeln die Revisionen (409). Bis 0.8.4 gab es
zusätzlich eine interne Achse mit Einreichung und interner Freigabe (Entwurf 0.3.0, Abschnitt 5);
sie entfällt ab 0.9.0 (Abschnitt 3).

## 1 Website-Achse

Jeder Text hat einen abgeleiteten Zustand für die Website; die Oberfläche zeigt ihn als Chip.

| Achse | Werte | Herkunft |
|---|---|---|
| Website | `nicht_online`, `vorbereitet`, `geplant` (ab 1.0.0), `online`, `zurueckgezogen` | abgeleitet aus `veroeffentlicht`, `website_revision`, `website_online_revision`, `website_erstmals_online`, `veroeffentlicht_am` |

Der Zustand wird nie gespeichert. `vorbereitet` heißt vorgemerkt, aber noch in keiner
Veröffentlichung; `online` heißt in der letzten Veröffentlichung; `zurueckgezogen` heißt war
online, ist es nicht mehr. Bei `online` nennt `ausstehend` eine vorgemerkte Änderung, die erst mit
der nächsten Veröffentlichung wirkt: `neue_revision` (eine andere Revision ist vorgemerkt) oder
`zurueckziehen` (der Schalter ist aus). `texte_liste` und `text_lesen` liefern das als
`status: {website, websiteRevision, onlineRevision, ausstehend}`. `intern` und `internFreigegebeneRevision` gibt es ab 0.9.0
nicht mehr.

`geplant` (ab 1.0.0, geplante Beiträge) heißt vorgemerkt mit „Erscheint am“ in der Zukunft, bei
einem Text, der noch nie online war. Bis zu diesem Zeitpunkt zeigt ihn die Website nicht, auch wenn
die letzte Veröffentlichung ihn schon enthält; `onlineRevision` fehlt so lange. `status` nennt dann
`erscheintAm` und `erscheintRevision` (die Revision in der letzten Veröffentlichung; fehlt, solange
sie ihn nicht enthält). `planbar` sagt, ob sich „Erscheint am“ setzen lässt: nur bei einem
Text, der noch nie online war.

Im Textkopf außerdem `autor` (das Konto, das den Text angelegt hat, nur eine Angabe; leer, wenn
es gelöscht ist), `urheber`, `websiteRevision` und `onlineRevision`.

## 2 Feste Website-Fassung

`texte.website_revision` hält die
Revision fest, die die Website zeigt. `website_veroeffentlichen` liest Titel, Beschreibung,
Blöcke, Angaben und Kategorien **aus `text_revisionen` dieser
Revision**, nie aus dem Arbeitsstand (`veroeffentlichte_texte`
in `src/inhalte.rs`). Auch die Website-Bearbeitung (Ziele, Kategorien mit
veröffentlichten Texten) liest die vorgemerkte Revision.

- **Ab Etappe 1 (docs/VEREINFACHUNG.md) merkt die Oberfläche nicht mehr vor.** `text_website_setzen {id,
  ort?, adresse?, startseite?, erscheintAm?}` setzt den Wunsch (`texte.ort`, `geplant_am`; Migrationen 0008
  und 0010), ohne neue Revision. Ab Etappe 2c sagt `ort`, wo der Text erscheint: `hier` (nur in der
  Werkstatt), `seite` (Seite der Website, Abschnitt 2a) oder `beitrag` (Beitrag im Blog); `website_ort`
  hält fest, wo die Website-Fassung steht. `website_veroeffentlichen {zurueckhalten?}` übernimmt den Wunsch
  für jeden Text, für den etwas wartet (`website_aenderung`: `neu`, `revision`, `ort`, `entfernen`,
  `zeitpunkt`), mit der gespeicherten Revision
  (`wuensche_uebernehmen`); wer in `zurueckhalten` steht, bleibt, wie er ist, und wird als `zurueckgehalten`
  vermerkt. `website_stand_wiederherstellen` setzt die Website-Fassungen nach dem wiederhergestellten Stand
  (`website_fassung_angleichen`); der Wunsch bleibt. Das Vormerken unten bleibt als Befehl
  der Schnittstelle (die Oberfläche nutzt es ab Etappe 2b nicht mehr); es setzt den Wunsch mit, über
  dieselben Prüfungen wie `text_website_setzen` (`texte::vormerken`: Die Startseite lässt sich nicht
  zurückziehen, eine zurückgezogene Seite bekommt eine freie Adresse).
- **Vormerken:** `text_veroeffentlichung_setzen {id, veroeffentlicht: true, revision?,
  kiKennzeichnung?}` setzt die genannte Revision (Standard: die aktuelle). Ab 0.9.0 geht das
  **direkt von jeder vorhandenen Revision**, ohne interne
  Freigabe; eine unbekannte Revision ergibt 404 mit `details.feld = "revision"`. Die Codes
  `intern_nicht_freigegeben`, `revision_nicht_freigegeben`, `einreichungsverlauf` und
  `einreichung_offen` gibt es nicht mehr; ein mitgeschicktes `internFreigeben` wirkt nicht.
- **Adresse:** Bis zum ersten Vormerken folgt die Adresse (`slug`) dem Arbeitstitel; beim ersten
  Vormerken entsteht sie aus dem Titel der vorgemerkten Revision und bleibt danach fest.
- **Neue Revisionen** ändern die Website nicht. Sie gehen erst online, wenn jemand sie vormerkt
  und die Website veröffentlicht.
- **Titelbild (ab 0.8.3 als Blogbild, Migration 0098; Titelbild heißt es ab Etappe 2d):** Das Titelbild (`text_vorschaubild_setzen`,
  `texte.vorschaubild`) gehört zum Arbeitsstand wie eine neue Revision. Beim Vormerken hält der
  Server es fest (`texte.website_vorschaubild`, im Textkopf `websiteVorschaubild`); Stand der
  Veröffentlichung und Ziele lesen bei vorgemerkten Texten nur diese Spalte.
  Ein später gesetztes oder entferntes Bild wirkt erst mit der nächsten Vormerkung, auch derselben
  Revision. Verlauf: `blogbild {medium, vorher}` beim Setzen, `website_vorgemerkt` nennt
  `blogbild` (und bei einem Wechsel `blogbildVorher`). Zurückziehen löst das festgehaltene Bild.
- **Gliederung (Migration 0017):** Auf Wunsch zeigt die Website ein Inhaltsverzeichnis aus den
  Überschriften der Ebenen 1 bis 3 (`text_gliederung_setzen`, `texte.gliederung`): `oben` über dem
  Text, `links` ab 1000 px Breite links neben dem Text und darunter ebenfalls oben; `null` (Vorgabe):
  keine. Erst ab zwei Überschriften. Bei einem Beitrag steht sie zwischen Kopf und Text, auf einer
  Seite vor dem Abschnitt mit der ersten Überschrift, ohne die Hauptüberschrift der Seite. Jede
  Überschrift trägt dafür die Sprungmarke `g-<Block>`; der Feed zeigt keine Gliederung. Wie das
  Titelbild gilt die Wahl sofort im Entwurf; beim Vormerken hält der Server sie fest
  (`texte.website_gliederung`, im Textkopf `websiteGliederung`), eine andere Wahl zählt als
  Änderung (`websiteAenderung: revision`, im Stand `aenderung: gliederung`). Im Editor schaltet sie
  die Karte „Gliederung“ der Angaben ein und aus (docs/EDITOR.md › Gliederung).
- **Zurückziehen** (`veroeffentlicht: false`) leert `website_revision`; die Website verliert den
  Text mit der nächsten Veröffentlichung. Ebenso beim **Löschen** eines vorgemerkten Texts
  (ab 0.19.0: in den Papierkorb, Abschnitt 5a); die Vormerkung bleibt dabei stehen, ein
  wiederhergestellter Text geht mit der nächsten Veröffentlichung wieder online.
- **Erscheint am (ab 1.0.0, `src/website/geplant.rs`):** `erscheintAm` beim Vormerken (RFC 3339
  mit Zeitzone, in der Zukunft, höchstens 366 Tage voraus) wird `veroeffentlicht_am` eines Texts, der
  noch nie online war (`website_erstmals_online` leer). Bis zum Zeitpunkt lässt er sich verschieben,
  auf „sofort“ setzen (`erscheintAm: ""`) oder zurückziehen. Zurückgezogen verliert er den
  Zeitpunkt, gilt wieder als nie online, und sein Eintrag in der letzten Veröffentlichung gilt nicht
  mehr (`website_online_revision` leer): Wieder vorgemerkt erscheint er erst mit der nächsten
  Veröffentlichung. Ob er erscheint, entscheidet der Bau mit der Datenbank zu seiner Bauzeit; ein
  vor dem Zeitpunkt gelöschter Text (Papierkorb) erscheint nie. Was der Bau zum ersten Mal zeigt,
  vermerkt er in `website_erstmals_online` (mit dem geplanten Zeitpunkt) und im Protokoll
  (`automatisch`, `beitrag_erschienen`); danach steht das Datum fest (409).
- **Datum in Ortszeit (Migration 0019):** Die Website zeigt das Datum eines Beitrags in der Ortszeit,
  in der sein Zeitpunkt gesetzt wurde, nicht in UTC (0 Uhr am 1. März in Mitteleuropa ist in UTC noch
  der 28. Februar). Publisher kennt dafür keine Zeitzonen: Zu `geplant_am` und `veroeffentlicht_am`
  steht der Versatz der Ortszeit zur UTC in Minuten (`geplant_versatz`, `veroeffentlicht_versatz`;
  östlich positiv, von -720 bis 840, Vorgabe 0). Er kommt mit „Erscheint am“ (`versatzMinuten`, sonst
  der Versatz, mit dem `erscheintAm` geschrieben ist) und, für einen Beitrag, der sofort erscheint,
  mit `website_veroeffentlichen {versatzMinuten}`. Die Veröffentlichung hält ihn je Text fest
  (`versatz_minuten`, fehlt bei 0), und `darstellung::datum` rechnet nur mit dieser Zahl: Jeder Bau
  ergibt auf jedem Rechner dasselbe. `<time datetime>`, Feed und Sitemap nennen weiter den Zeitpunkt
  in UTC. Beiträge von vorher behalten ihr Datum (Versatz 0). Die Vorschau eines Beitrags, der noch
  kein Datum hat, zeigt das von jetzt in UTC.
- **KI-Kennzeichnung und Sprache des Originals** hängen an keiner Revision; an einem vorgemerkten
  Text wirken sie mit der nächsten Veröffentlichung der Website.
- Nach jeder Website-Veröffentlichung schreibt der Server `website_online_revision`,
  `website_erstmals_online` und die Verlaufseinträge `website_veroeffentlicht` bzw.
  `website_zurueckgezogen` (in derselben Transaktion wie die Veröffentlichung).

**Öffentliche Autorzeile.** Website (Beitragsseite in jedem Theme, `meta author`), Feed und die
öffentliche Fassung (Abschnitt 4) lesen sie aus `autor` im Stand der Veröffentlichung
(`veroeffentlichte_texte`): der Anzeigename des Urhebers (`urheber_id`), sonst des Kontos, das
den Text angelegt hat (`autor_id`). Sind beide Konten gelöscht, bleibt die Zeile ab der nächsten
Veröffentlichung leer; frühere Stände behalten sie.

### Passwortgeschützte Beiträge (ab 0.4.0; ab 1.0.0 verschlüsselt, E12, Migration 0002)

Ein Text kann ein Passwort für die Website bekommen. Der Beitrag erscheint dann im Blog und in allen
Listen mit Titel, Datum und dem Zeichen „Geschützt“; sein Inhalt geht nur verschlüsselt hinaus und
öffnet sich im Browser mit dem Passwort (docs/UMBAU.md 12.2, `src/statik/verschluesselung.rs`,
`themes/entschluesseln.js`). Die statische Website hat nur die Hauptsprache (E3).

- **Befehl** `text_website_schutz_setzen {id, passwort? | entfernen?, kurzZeigen?}`
  (`src/inhalte/beitragsschutz.rs`): mit `passwort` setzen oder ändern (12 bis 1024 Zeichen, nicht
  nur Leerraum, ohne Steuerzeichen; `kurzZeigen` gilt mit, sonst bleibt die Option), mit
  `entfernen: true` entfernen (die Option mit), nur mit `kurzZeigen` die Option eines schon
  geschützten Texts ändern (ohne Schutz 422). Beides zugleich oder nichts davon: 422 mit
  `details.feld = "passwort"`. Ein unbekannter Text ist 404. Erst die Prüfungen, dann die
  Rechnung des Schlüssels.
- **Schlüssel:** Beim Setzen entstehen ein zufälliges Salz und
  `K = PBKDF2-SHA-256(NFC(Passwort), Salz, 600 000)`. Salz und `K` liegen im Schlüsselbund
  (`inhalt-<kennung>`); die Einstellung `statik.inhaltsschluessel` merkt sich, welche es gibt,
  damit das Aufräumen sie findet. Das Passwort steht nirgends. Ein Schlüssel bleibt, solange der
  Text im Entwurf geschützt ist (auch im Papierkorb) oder geschützt in der neuesten
  Veröffentlichung steht; danach entfernt ihn das Aufräumen.
- **Speicherung:** `texte.website_schutz` sagt nur, wie es um den Schutz steht: `NULL`,
  `schluessel` oder `neu_setzen` (Schutz aus einer früheren Fassung mit Argon2-Hash; er lässt sich
  nicht umrechnen). Dazu `texte.website_kurz_zeigen` (Vorgabe aus; ohne Schutz immer aus). Ein
  Text muss weder vorgemerkt noch online sein: So lässt sich ein Beitrag schützen, bevor er zum
  ersten Mal erscheint.
- **Textkopf:** `websiteSchutz: {kurzZeigen, neuSetzen?}` oder `null`, auch in `texte_liste` (Chip
  „Verschlüsselt“); `neuSetzen` nur, wenn es so ist. Das Passwort
  lässt sich nur neu setzen.
- **Ereignis und Verlauf:** `text.website_schutz` und die Verlaufsart `website_schutz` (sichtbar
  für Beteiligte) mit `{aktion: gesetzt|geaendert|entfernt|option, kurzZeigen}`, ohne Passwort und
  ohne Schlüssel. Ein Entfernen ohne Schutz schreibt nichts.
- **Feste Fassung:** Setzen und Entfernen des Schutzes wirken mit der nächsten Veröffentlichung.
  Der Stand trägt `texte[].schutz {hash, kurzZeigen}` (Format 5); in `hash` steht ab 1.0.0 nur
  die Markierung (`schluessel`, `neu_setzen`), bis 0.29 der Argon2-Hash. Ein neues Passwort für
  einen schon geschützten Text wirkt sofort: Die statische Website wird mit dem neuen Schlüssel
  neu gebaut, ohne neue Veröffentlichung. `website_veroeffentlichung` nennt `schutz_neu`,
  `schutz_geaendert` (nur noch beim Wechsel der Markierung, etwa von `neu_setzen` zu
  `schluessel`), `schutz_entfernt` und `schutz_kurz`. Ein Text mit `neu_setzen` oder ohne Schlüssel auf diesem
  Rechner verhindert die Veröffentlichung (409, `details.grund = "passwort_neu_setzen"`): Nie geht
  ein geschützter Inhalt im Klartext hinaus.
- **Statische Website:** Listen ohne Bild und ohne Kurzbeschreibung (außer mit `kurzZeigen`), die
  Beitragsseite mit Kopf und Passwortfenster und dem Tresor (`data-salz`, `data-runden`,
  `data-iv`, `data-inhalt`). Der Klartext ist `{html, bilder}`: das `<main>` der Seite, gebunden an
  die Adresse (Zusatzdaten `publisher/1|<adresse>`), und je Bild, das nur geschützte Inhalte
  zeigen, eine verschlüsselte Datei `medien/<sha256>.bin` mit eigenem Schlüssel. Einbettungen
  stehen als `<template>` im Inhalt und laden erst nach dem Klick. Feed nur mit Titel und Link,
  nicht in der Sitemap, im Kopf keine Beschreibung, `noindex`. Das Skript merkt sich `K` in
  `sessionStorage` bis zum Schließen des Tabs.
- **Redaktion:** `texte_liste {bereich: "website"}` und `text_oeffentliche_fassung_lesen` zeigen
  den Inhalt samt Bildern (Abschnitt 5) und `websiteSchutz`.
- **Vorschau des Entwurfs** (`/_entwurf/…` in der Herkunft der Vorschau, ab 1.0.0): Ein
  geschützter Beitrag erscheint wie im Web-Ordner mit Passwortfenster, aber mit leerem Tresor;
  seinen Inhalt zeigt die Leiste „Inhalt ansehen“ (`?inhalt=1`) an der Stelle des Fensters, mit
  den Bildern, die nur geschützte Beiträge verwenden (`/_entwurf/medien/<sha256>-<breite>.<endung>`).
- **Menü** (ab Etappe 4b): Eine geschützte Seite steht dort mit der Marke „Verschlüsselt:
  erscheint nicht“ und fehlt im veröffentlichten Menü. Startseitenkacheln gibt es seit Etappe 2c
  nicht mehr.

**Migration 0086:** `website_revision` wird die Revision der letzten Veröffentlichung, wenn es sie
als Revision gibt, sonst die aktuelle. Fehlt einem veröffentlichten Text (oder einer Fassung) die
Revisionszeile seines Stands (von Hand angelegter Bestand), entsteht sie aus dem aktuellen Stand.
Veröffentlichte und online stehende Texte bekamen den Verlaufseintrag `bestandsimport` (mit
Status und Website-Revision); Entwürfe beginnen ohne Eintrag. Diese Einträge bleiben auch ab 0.9.0.


## 2a Seiten (ab Etappe 2c, Migration 0010)

Die Seiten der Website sind Texte mit `ort = 'seite'` (V1/E28 in docs/VEREINFACHUNG.md); die Tabelle
`website_seiten` gibt es nicht mehr. Für Seiten gilt alles in diesem Dokument (Revisionen, feste
Website-Fassung, Schutz, Verlauf, Papierkorb). Dazu kommt:

- **Adresse:** Eine Seite erscheint unter `/<slug>/`, ein Beitrag unter `/beitraege/<slug>/`. Die beiden
  Räume sind getrennt, in jedem ist eine Adresse eindeutig (`texte_adresse`). Wird ein Text zur Seite,
  bekommt er seine bisherige Adresse oder die nächste freie. `text_website_setzen {adresse}` ändert sie:
  frei unter den Seiten und nicht reserviert (etwa `/blog`, `/admin`, `/beitraege`), sonst 422 mit
  `details.feld = "adresse"`. Die Adresse gilt im Entwurf sofort und online mit der nächsten
  Veröffentlichung.
- **Startseite:** Höchstens eine Seite ist die Startseite (`startseite`, Adresse `/`). Die erste Seite einer
  Website ohne Startseite wird es von selbst (ab 1.3.0); Veröffentlichen braucht eine (409 `keine_startseite`).
  `text_website_setzen {startseite: true}` macht eine Seite dazu; die bisherige erscheint wieder unter
  ihrer eigenen Adresse. Die Startseite verlässt die Seiten nicht, lässt sich nicht abwählen und nicht
  löschen (409 mit `details.grund = "startseite"`), außer ausdrücklich mit `text_loeschen {auchStartseite: true}`
  (Website › Seiten, nach einer Rückfrage).
- **Menü** (ab Etappe 4b): Jede Seite außer Startseite, Impressum, Datenschutzerklärung und
  Nutzungsbedingungen steht von selbst im Kopfmenü, eine neue hinter den anderen (vor einer Suche, die zuletzt steht); verlässt sie
  die Seiten, fällt sie heraus. Reihenfolge und Ausgeblendetes stellt Website › Aussehen ein
  (`website_menue_setzen {reihenfolge, aus}`).
- **Blöcke:** Seiten haben die Blöcke der Texte, dazu Aufmacher, Aufruf, „Neueste Beiträge“
  (`textliste`) und Kontaktformular. Die Bausteine der früheren Seiten übersetzt `website::umzug` einmal
  nach der Migration (`website::bausteine::aus_seite`). Die Kacheln der Startseite entfallen; an ihre
  Stelle tritt „Neueste Beiträge“.
- **Blog:** `website_blog_setzen {seiteId}` wählt eine Seite als Blog. Liegt sie im Papierkorb, fehlt der
  Blog bis zu ihrer Wiederherstellung.

## 3 Entfallen ab 0.9.0: interne Freigabe und Einreichung

Achse A (`entwurf`, `eingereicht`, `aenderungen_erbeten`, `abgelehnt`, `intern_freigegeben`),
`text_intern_freigeben`, `text_einreichen` mit allen `text_einreichung_*`, `einreichung_empfaenger`,
die Route `GET /api/einreichung/{id}/medium/{medium}`, Besitzübergabe und Neuzuweisung gibt es
nicht mehr (docs/ENTWURF-0.9.0.md, Abschnitt 3). Migration 0099 löscht die Tabellen
`text_einreichungen` und `text_einreichung_kommentare`, die Spalten `texte.intern_status` und
`texte.intern_freigegebene_revision`, die Verlaufseinträge dieser Abläufe (`eingereicht`,
`zurueckgezogen`, `aenderungen_erbeten`, `abgelehnt`, `intern_freigegeben`, `besitz_uebergeben`,
`neu_zugewiesen`) und die zugehörigen Ereignisse und Meldungen. Die Website ändert sich durch das
Update nicht: Vormerkungen (`website_revision`) und der Stand der Veröffentlichung bleiben.

## 4 Öffentliche Fassung

`texte_liste {bereich: "website"}` und `text_oeffentliche_fassung_lesen {id}` lesen
**nur aus dem Stand der aktuellen Veröffentlichung**: Titel, Beschreibung, Blöcke, Angaben,
Bilder als öffentliche Kopien (`oeffentlich: {adresse, alt, breite?, hoehe?}`, fehlende als
`platzhalter`), Adresse, Zeitpunkt, Autorname, Kategorien, KI-Kennzeichnung,
Revision und `websiteSchutz`. Was die aktuelle Veröffentlichung nicht enthält,
ergibt 404. `texte_liste {bereich}` kennt ab 0.9.0 `alle`
(Vorgabe), `eigene` (vom Konto angelegt) und `website`; alles andere ist 422. Ab 1.0.0 stehen
geplante Beiträge, die die Veröffentlichung enthält, die aber noch nicht erschienen sind, vorn und
nennen `erscheintAm`; die übrigen Texte sieht die Werkstatt, wie die Website sie jetzt zeigt.

## 5 Verlauf

`text_ereignisse` ist nur anfügend (Trigger verbieten Ändern, Löschen und TRUNCATE; nur Verweise
auf gelöschte Konten werden leer, und mit dem Text gehen seine Einträge). Jede Stelle, die
fachlich etwas am Text ändert, legt ihren Eintrag in derselben Transaktion ab.

Arten ab 0.9.0: `angelegt`, `bearbeitet` (je Text, Konto und Tag ein Eintrag, die Revisionen des
Tags zusammengefasst), `website_vorgemerkt`, `website_veroeffentlicht`, `website_zurueckgezogen`,
`extern_geteilt`, `extern_widerrufen` (Gastzugänge einer Prüfung), `bestandsimport`,
`website_schutz` (Passwortschutz gesetzt, geändert, entfernt oder Option geändert) und `blogbild`.
`daten` trägt Kennungen, Revisionen und Stufen, nie Tokens, Texte oder Kommentare; Namen stehen
zum Zeitpunkt des Ereignisses fest.

`text_verlauf {id, letzte?}` liefert `{eintraege, weitere}`, ältester Eintrag zuerst; mit
`letzte` nur die letzten so vielen (für das Popover der Liste). Jedes angemeldete Konto sieht den
ganzen Verlauf; `ausgeblendet` gibt es nicht mehr.

## 5a Papierkorb (ab 0.19.0)

Server: `src/inhalte/papierkorb.rs`, Migration 0106 (`texte.geloescht_am`,
`texte.geloescht_von`, `konten.papierkorb_tage`).

- `text_loeschen {id}` legt den Text in den Papierkorb, statt ihn zu löschen, und antwortet
  `{ok, geloescht, papierkorb, endgueltigAm}`. Inhalt, Revisionen, Quellen,
  Gliederung, Hinweise, Prüfungen und Verlauf bleiben erhalten.
- Ein Text im Papierkorb gilt für alle übrigen Wege als nicht vorhanden: Listen, Suche, zuletzt
  bearbeitet, Editor und alle Befehle am Text (404; `text_lesen` mit `details: {papierkorb: true,
  id}`), Kategorien (Zahlen, Website), Website ab der nächsten Veröffentlichung,
  Linkziele, Gastzugänge der externen Prüfung, Apps und Meldungen zum Text. Seine Adresse bleibt
  reserviert.
- `texte_papierkorb` liefert `{texte, tage, fristen}`: alle Texte im Papierkorb (gemeinsamer
  Bestand, zuletzt gelöschte zuerst) mit `geloeschtAm`, `geloeschtVon {id, anzeige, ich}`,
  `endgueltigAm`, `vorgemerkt` und `online` (noch auf der Website bis zur nächsten
  Veröffentlichung), dazu die eigene Frist `tage`.
- `text_wiederherstellen {id}` holt den Text unverändert zurück (`{ok, wiederhergestellt, text}`);
  zweimal ist kein Fehler, ein Text, den es nicht gibt oder dessen Frist abgelaufen ist, 404.
- `text_endgueltig_loeschen {id}` und `papierkorb_leeren {ids}` löschen endgültig, mit allem,
  was am Text hängt, und nur Texte im Papierkorb (`text_endgueltig_loeschen` an einem Text außerhalb:
  409 `nicht_im_papierkorb`). `papierkorb_leeren` nimmt die Texte, die die Oberfläche zeigt
  (höchstens 5000): Was jemand inzwischen gelöscht hat, bleibt.
- **Frist:** fest 30 Tage (`inhalte::PAPIERKORB_TAGE`), wie für Dateien, die im selben Papierkorb
  stehen (docs/VEREINFACHUNG.md 4.8); einstellen lässt sie sich nicht. Abgelaufene Texte
  fehlen sofort in Papierkorb und Wiederherstellen; endgültig löscht sie die Hintergrundrunde
  (alle 5 Minuten, `betrieb::hintergrund_runde`).
- Ereignisse: `text.papierkorb {revision, endgueltig}`, `text.wiederhergestellt {revision}`,
  `text.geloescht {revision, automatisch}`.

## 6 Oberfläche

Wie die Oberfläche Texte, Zustand, Verlauf und Passwortschutz zeigt, steht in docs/OBERFLAECHE.md.
Ab 0.9.0 entfallen dort die Register und Schritte der internen Freigabe und der Einreichung.

## 7 Tests

`tests/einzelnutzer.rs`: Vormerken direkt von jeder Revision (auch einer älteren), 404 für eine
unbekannte, Verlauf nur mit den Arten ab 0.9.0, gemeinsamer Bestand ohne Freigaben, Migration 0099
mit Einreichungen und Verlaufseinträgen im Altbestand. Bestehende Tests prüfen die Regel
„bearbeiten ja, öffentlich erst nach Vormerken“ (`einordnung`, `inhalte`, `quellen`, `sprachen`,
`website`, `navigation`, `nachweise_website`).

`tests/papierkorb_0190.rs` (ab 0.19.0): Löschen, Ausblenden auf allen Wegen, Website mit der
nächsten Veröffentlichung, Wiederherstellen, endgültig nur aus dem Papierkorb, Leeren nur der
genannten Texte, Frist je Konto mit Kürzung und Aufräumen, Gastzugang und Meldungen.

`tests/geplant.rs` (ab 1.0.0, geplante Beiträge): Kanarienvogel vor und nach dem Zeitpunkt
(ein Merkwort des geplanten Beitrags in keiner Datei der Ausgabe, in keiner gängigen Schreibweise,
sein eigenes Bild fehlt; nach dem Zeitpunkt in Liste, Feed, Sitemap und Suche), Fälligkeit (Ausgabe veraltet, die Hintergrundrunde baut neu, ein
Protokolleintrag), Ablehnungen von „Erscheint am“, Verschieben, Zurückziehen, „sofort“ und
Papierkorb vor dem Zeitpunkt.

`tests/beitragsschutz.rs` (ab 0.4.0): je Regel des Passwortschutzes ein Test mit Gegenprobe, dazu
alle Themes.
