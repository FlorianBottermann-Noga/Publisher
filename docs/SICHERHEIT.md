# Sicherheitskonzept: Werkstatt und Schaufenster

Stand 3. 12. 2026, gilt ab Fassung 1.0.0. Wie der Umbau abläuft, steht in `docs/UMBAU.md`.

Sicherheit ist das Alleinstellungsmerkmal von Publisher (Entscheidung des Betreibers vom 3. 12. 2026).
Dieses Dokument sagt, was Publisher verspricht, wogegen es schützt, wie, und wo die Grenzen liegen.
Jede Maßnahme hat einen Test (Abschnitt 14). Was hier steht, gilt; was der Code anders macht, ist ein
Fehler im Code oder eine Änderung, die hier nachgetragen wird.

## 1 Das Versprechen

1. **Auf dem Server gibt es nichts zu holen.** Der Webspace enthält fertige Seiten, Bilder und ein
   einziges kleines Skript, den Briefkasten. Es gibt dort keine Anmeldung, keine Datenbank, keine
   Passwörter, keine Entwürfe und kein Geheimnis, das ohne Schlüssel etwas wert ist.
2. **Kein fremder Code.** Es gibt keine Plugins und keine Themes mit ausführbarem Code. Was auf dem
   Server läuft, stammt aus Publisher und wird bei jedem Veröffentlichen auf den neuesten Stand
   gebracht.
3. **Nachrichten sind Ende-zu-Ende verschlüsselt.** Was Besucher über das Kontaktformular schicken,
   kann nur die Werkstatt lesen. Auch wer den Server übernimmt, liest keine einzige Nachricht.
4. **Veränderungen fallen auf.** Die Werkstatt weiß, welche Datei auf dem Server liegen soll. Sie
   erkennt jede Abweichung und stellt den richtigen Stand wieder her.
5. **Ein Verlust ist kein Untergang.** Eine verschlüsselte Notfallsicherung liegt beim Hoster. Mit
   dem Wiederherstellungsschlüssel ist nach dem Verlust des Rechners alles wieder da.
6. **Besucher bleiben unbeobachtet.** Keine Cookies, kein Tracking, keine Schriften oder Skripte von
   fremden Servern, Einbettungen erst nach einem Klick.

## 2 Aufbau

```
 Rechner des Betreibers                        Webspace beim Hoster
 +----------------------------+    SFTP     +--------------------------------+
 | Werkstatt (Programm)       | ----------> | Web-Ordner (Schaufenster)      | <-- Besucher
 | Inhalte, Entwürfe,         |             | HTML, CSS, Bilder,             |     (HTTPS)
 | Bibliothek, Schlüssel,     | <---------- | briefkasten.php                |
 | Sicherungen                |   abholen   +--------------------------------+
 | kein offener Port          |             | daneben, außerhalb des Web-    |
 +----------------------------+             | Ordners: Eingang (verschlüs-   |
                                            | selt), Notfallsicherung, Stand |
                                            +--------------------------------+
```

- **Werkstatt:** das Programm auf dem Rechner (Windows, macOS, Linux). Hier entsteht und lebt alles.
- **Schaufenster:** der Web-Ordner beim Hoster mit der veröffentlichten Website. Nur Dateien.
- **Briefkasten:** das einzige Skript auf dem Webspace. Es nimmt Nachrichten an, verschlüsselt sie
  und legt sie ab. Ausgeben kann es nichts.

„Werkstatt“ und „Schaufenster“ sind Bilder für Dokumente und Werbung. Die Oberfläche sagt
„Publisher“, „Webspace“, „Website“ und „Briefkasten“ (Glossar in `AGENTS.md`).

## 3 Was geschützt wird

| Gut | Wo es liegt | Was schlimmstenfalls passiert |
|---|---|---|
| Inhalte und Entwürfe | Werkstatt | Unfertiges wird öffentlich, Arbeit geht verloren |
| Unversehrtheit der Website | Web-Ordner | Verunstaltung, Schadcode für Besucher, eingeschleuste Spam-Seiten |
| Nachrichten der Besucher | Eingang des Briefkastens | persönliche Daten werden bloßgestellt |
| Zugang zum Webspace oder zu Cloudflare Pages | Schlüsselbund der Werkstatt | die Website wird übernommen |
| Schlüssel | Schlüsselbund, beim Betreiber | Mitlesen, Fälschen, Öffnen von Sicherungen |
| Sicherungen | Ordner für Sicherungen, Webspace | eine untergeschobene Sicherung setzt die Website auf einen fremden Stand (mit fremdem Zugang zum Webspace) |
| Protokoll | Werkstatt, Anker im Schlüsselbund | Spuren werden unbemerkt verwischt |
| Erreichbarkeit | Hoster | die Website ist nicht erreichbar |
| Privatsphäre der Besucher | Website | Dritte bilden Profile |

## 4 Gegen wen

| Nr | Angreifer | Typisches Ziel |
|---|---|---|
| A1 | automatische Scanner und Bots | bekannte Lücken, Anmeldeseiten, vergessene Dateien |
| A2 | gezielter Angreifer auf die Website | Verunstaltung, Daten, Hintertür |
| A3 | Spam-Programme | Kontaktformular fluten |
| A4 | Mitbenutzer oder Angreifer beim Hoster, der Hoster selbst | Dateien lesen oder ändern |
| A5 | Angreifer im Netz zwischen Werkstatt und Hoster | sich als Server ausgeben, Zugangsdaten abgreifen |
| A6 | Schadsoftware auf dem Rechner des Betreibers | alles, was der Betreiber kann |
| A7 | Diebstahl oder Verlust des Rechners | Daten lesen, Arbeit verlieren |
| A8 | Lieferkette | manipulierte Abhängigkeiten, gefälschte Updates |
| A9 | bösartige Dateien, die der Betreiber selbst einfügt | Bilder aus fremden Quellen mit verstecktem Inhalt |

## 5 Grundsätze

- **G1 Trennung.** Bearbeitet wird nur in der Werkstatt, ausgeliefert nur aus dem Web-Ordner. Was
  nicht veröffentlicht ist, verlässt den Rechner nie, außer verschlüsselt in der Notfallsicherung.
- **G2 Nichts zu holen.** Auf dem Server liegt nur, was öffentlich ist oder ohne Schlüssel wertlos.
- **G3 Wenig Code im Netz.** Genau ein Skript mit wenigen hundert Zeilen, ohne Bibliotheken.
- **G4 Verschlüsseln an der Quelle.** Nachrichten verschlüsselt der Briefkasten, bevor er sie
  speichert. Sicherungen verschlüsselt die Werkstatt, bevor sie den Rechner verlassen.
- **G5 Vertrauen nur nach Prüfung.** Signaturen für Stände und Updates, der Host-Schlüssel des
  Webspace wird fest gemerkt.
- **G6 Sicher ab Werk.** Jeder Schutz ist an, ohne Einstellung. Wo ein Hoster einen Schutz nicht
  zulässt, sagt die Werkstatt das klar und in einfachen Worten.
- **G7 Ehrlich.** Was nicht geschützt ist, steht in Abschnitt 13.

## 6 Schaufenster (Web-Ordner)

### 6.1 Inhalt

```
<web-ordner>/
  index.html, <seite>/index.html, beitraege/<slug>/index.html,
  kategorie/<slug>/index.html, tag/<slug>/index.html, blog/…
  <seite>/einbettung/<block>/index.html   Rahmen einer Einbettung, erst nach dem Klick geladen
  404.html, feed.xml, sitemap.xml, robots.txt, suche.json, suche/index.html
  favicon.png                               das Favicon des Betreibers (quadratisches PNG)
  medien/<sha256>-<breite>.<endung>        Bilder und Logos, Name aus der Prüfsumme
  medien/<sha256>.bin                       Bilder verschlüsselter Inhalte (AES-GCM)
  theme/<name>-<prüfsumme>.css|js           Gestaltung, Name aus der Prüfsumme
  theme/schriften/…                         Schriften des Themes und die gewählten (Lizenz in
                                            DRITTANBIETER.md und theme/schriften-<prüfsumme>.css)
  briefkasten.php                           das einzige Skript
  .htaccess                                 Regeln für Apache und LiteSpeed
  .well-known/security.txt                  wohin man Lücken meldet (optional)
<daneben, außerhalb des Web-Ordners>/publisher/
  eingang/        verschlüsselte Nachrichten
  bremse/         Zähler gegen Missbrauch (Absender nur als gekürzter, gesalzener Hash; 7.3)
  quarantaene/    fremde Dateien, die der Abgleich gefunden hat; in eingang/ was kein Brief ist (7.4)
  sicherung/      Notfallsicherungen (verschlüsselt; Ordner 0700, Dateien 0600, die letzten drei)
  stand.json      Liste aller Dateien mit Prüfsummen, signiert (UMBAU 12.2)
  .htpasswd       bcrypt-Hash, nur mit Passwort für die ganze Website
```

Der Web-Ordner hat eine Sprache (UMBAU.md E3). Sprachfassungen gibt es ab Etappe 2b von
docs/VEREINFACHUNG.md nicht mehr; tragen ältere Stände noch welche, geht nichts davon hinaus.
Kopiert werden nur die Bilder, die die Website zeigt (`website::stand::gezeigte_medien`): die der
Seiten und der Texte und die Vorschaubilder. Ein Bild, das nur ein geschützter Inhalt zeigt, geht
nur verschlüsselt hinaus. `website.css` liegt offen für alle Seiten und enthält Bildausschnitt und
Seitenverhältnis (`.fokus-…`, `.sv-…`) nur öffentlich gezeigter Bilder; eine Regel nur für ein
Bild eines geschützten Inhalts verriete dessen Format. Im geöffneten Inhalt gelten für solche
Bilder die Vorgaben des Themes. Jedes Bild ist genau eine Datei, die des Betreibers ohne Metadaten (10); kleinere Fassungen
und `srcset` gibt es nicht, der Bau lehnt `srcset` ab (`statik::pruefung`). Für Bilder
verschlüsselter Inhalte galt das schon vorher (E12): Jede weitere Datei verriete mehr über das
Bild, und der Browser entschlüsselt ohnehin das ganze.

Erlaubt der Hoster keinen Ordner außerhalb des Web-Ordners, liegt `publisher/` im Web-Ordner unter
einem zufälligen Namen (`.publisher-<16 Zeichen>`), gesperrt über `.htaccess`. Die Werkstatt prüft
mit einer echten Anfrage, dass die Sperre wirkt. Wirkt sie nicht (etwa bei nginx), legt die Werkstatt
dort weder Eingang noch Notfallsicherung an und sagt, was fehlt. Für die Notfallsicherung heißt das
genau: Sie kommt erst dorthin, wenn die letzte Selbstprüfung (6.4) `stand.json` in diesem Ordner mit
403, 404 oder 410 beantwortet sah (`publisherGesperrt`). 401 bestätigt nichts, denn dann verlangt der
Server nur das Passwort der ganzen Website, und wer es kennt, käme an die Datei. Bis dahin sagt
Website › Webspace gelb, warum keine Notfallsicherung läuft. Selbst eine wirkungslose Sperre gäbe
nur verschlüsselte Dateien preis.

Für den Briefkasten gilt dieselbe Regel, mit eigener Bestätigung: `briefkasten.php` kommt bei
`publisher/` im Web-Ordner erst in den Bau, wenn die Werkstatt nach einem Hochladen `stand.json` in
diesem Ordner über die geprüfte Adresse mit 403, 404 oder 410 beantwortet sah. Sie merkt sich das
für genau diesen Host, diesen Ordner und diese Adresse (Einstellung `briefkasten.sperre`); 200 nimmt
die Bestätigung zurück, und der nächste Bau lässt den Briefkasten weg. Ohne Antwort oder mit 401
bleibt es, wie es war. Ohne diese Regel lägen Briefe (verschlüsselt) und die Zähler der Bremse in
einem Ordner, den jeder lesen kann, und jeder sähe, wann wie viele Nachrichten kamen.

In `publisher/sicherung/` löscht die Werkstatt nur Dateien mit dem Namensmuster ihrer
Notfallsicherungen (`notfall-<JJJJMMTT-hhmmss>-<8 hex>.age`) und Reste eigener abgebrochener Läufe;
alles andere dort bleibt liegen.

### 6.2 Regeln in `.htaccess`

- Weiterleitung von HTTP auf HTTPS, immer. Hochgeladen wird erst, wenn die Werkstatt geprüft hat,
  dass die Adresse der Website über HTTPS mit gültigem Zertifikat antwortet
  (`webspace_adresse_pruefen`, `webspace::ohne_https`); ohne HTTPS geht nichts auf den Webspace, und
  die Werkstatt sagt, was fehlt. Auf dem Webspace gibt es eine Website von Publisher also nur über
  HTTPS.
- keine Verzeichnislisten (`Options -Indexes`), keine CGI-Ausführung
- Skripte (`.php`, `.phtml`, `.phar`, `.pl`, `.py`, `.cgi`, `.sh` und ähnliche) werden verweigert,
  ausgenommen genau `briefkasten.php` im Web-Ordner selbst (`<Files "briefkasten.php">`, auch
  hinter dem Passwort für die ganze Website, denn der Briefkasten gibt nichts aus). Eine
  Umschreiberegel verweigert `…/briefkasten.php` in jedem Unterordner. Eine Datei `medien/x.php` ist
  damit nie ausführbar, auch wenn sie jemand dort ablegt. Ohne Kontaktformular gibt es die Ausnahme
  nicht.
- versteckte Dateien und Ordner gesperrt, ausgenommen `.well-known`
- nur mit Einbettungen: Wer `…/einbettung/<block>/` nicht von dieser Website aus aufruft
  (`Sec-Fetch-Site` nicht `same-origin`, ohne diesen Kopf ein `Referer` mit fremdem Host), wird mit
  303 zur Seite ohne Rahmen geleitet. Ein Link von außen kann den Klick also nicht vorwegnehmen.
  Die Regel erfasst auch den Aufruf mit `index.html` am Ende. Das Ziel besteht nur aus Teilen,
  die mit Buchstabe, Ziffer, `_` oder `-` beginnen, also keine offene Weiterleitung. Die Pfade
  der Seiten entstehen über `slug_aus` (Kleinbuchstaben, Ziffern, `-`); der Bau prüft zusätzlich,
  dass die Regel jede Seite mit geladener Einbettung erfasst (`statik::pruefung`,
  `htaccess::einbettung_erfasst`), damit auch ein Pfad aus einer alten Sicherung keine Lücke
  lässt. Die Vorschau in der Werkstatt verhält sich genauso.
- eigene Seite für 404, lange Zwischenspeicherung (`immutable`) für Dateien mit Prüfsumme im Namen

### 6.3 Sicherheitsköpfe

Für jede Antwort, gesetzt über `.htaccess`:

```
Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self';
  img-src 'self' data:; font-src 'self'; connect-src 'self'; form-action 'self';
  base-uri 'none'; frame-ancestors 'none'; object-src 'none'; upgrade-insecure-requests
Strict-Transport-Security: max-age=31536000
X-Content-Type-Options: nosniff
Referrer-Policy: strict-origin-when-cross-origin
Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()
Cross-Origin-Opener-Policy: same-origin
X-Frame-Options: DENY
```

- Seiten mit Einbettungen erweitern `frame-src` genau um die Anbieter, die sie nutzen, aus der
  Positivliste von `src/inhalte/bloecke.rs`. Einbettungen laden erst nach einem Klick (bestehende
  Zwei-Klick-Lösung). Das gilt auch für Einbettungen in verschlüsselten Beiträgen und Seiten: Ihr
  Rahmen liegt als `<template>` im verschlüsselten Inhalt, die Richtlinie der Seite aber nennt den
  Anbieter offen (siehe 13).
- Jede Seite trägt die Richtlinie zusätzlich als `<meta http-equiv="Content-Security-Policy">`, damit
  sie auch auf Hostern ohne `.htaccess` wirkt. `frame-ancestors` und HSTS gehen nur als Kopf.
- **Keine Inline-Skripte und keine Inline-Stile.** Was der Renderer heute inline schreibt (etwa eigene
  Farben), wandert in eine eigene CSS-Datei der Website. Ein Test prüft jede erzeugte Seite.
- **Drei Skripte, alle aus `theme/`:** `basis.js` (Einbettung nach Klick; ab Etappe 3 ohne Menü
  und Großansicht, die mit Atelier und Panorama entfallen sind),
  `entschluesseln.js` (nur auf Seiten mit verschlüsseltem Inhalt) und `suche.js` (nur auf
  `/suche/`). Keines setzt Inhalt über `innerHTML` ein, nur mit DOM-Methoden, `textContent` oder
  `DOMParser`. Abfragen gehen nur an die eigene Website (`connect-src 'self'`): Die Suche lädt
  `suche.json`, das nichts enthält, was nicht auch auf den Seiten steht, von geschützten Texten
  nur Titel, Adresse und Datum (den Anriss nur mit `kurzZeigen`).

### 6.4 Selbstprüfung des Webspace

Nach dem Prüfen der Adresse, nach jedem Hochladen und auf Knopfdruck prüft die Werkstatt über die
Adresse der Website, ohne einer Weiterleitung zu folgen und mit eigenem Zeitlimit:

- Die Startseite kommt über HTTPS mit gültigem Zertifikat, genau wie in der Ausgabe. HTTP leitet auf
  HTTPS.
- Die Köpfe aus 6.3 kommen an. Fehlen alle, beachtet der Server `.htaccess` nicht.
- `.htaccess`, `publisher/` und versteckte Dateien sind gesperrt. Liegt `publisher/` im Web-Ordner,
  merkt sich die Werkstatt, ob die Sperre bestätigt ist (6.1). Für den Briefkasten prüft sie die
  Sperre zusätzlich nach jedem Hochladen, auch ohne Selbstprüfung.
- Eine Probedatei `medien/probe-<zufall>.php` wird nicht ausgeführt. Sie wird dafür kurz hochgeladen
  und sofort wieder gelöscht; ihr Inhalt ist harmlos.
- Typische WordPress-Adressen (`/wp-login.php`, `/xmlrpc.php`, `/wp-json/`) antworten nicht mit
  Inhalt; `/?author=1` liefert unverändert die Startseite.
- Der Briefkasten antwortet auf `GET` mit 405, und die letzte Probe (7.6) galt genau dieser
  `briefkasten.php`. Sah die Probe eine private Absenderadresse oder einen Zwischenserver, ist der
  Punkt gelb.

Das Ergebnis erscheint je Punkt grün, gelb oder rot in einfachen Sätzen: was geprüft wurde, was
fehlt, was man tun kann. Die Übersicht zeigt das schlechteste.

Selbstprüfung und Abgleich (9) fragen wie ein Besucher mit Chrome unter Windows: dieselbe Kennung
(`User-Agent`, die Fassung wächst mit dem Datum), `Accept`, `Accept-Language`, Client Hints und
`Sec-Fetch-*` je nach Art der Datei, `Accept-Encoding: gzip, deflate`. Gepackte Antworten entpackt
die Werkstatt beim Lesen, mit der Grenze für das Entpackte. Nichts in der Anfrage nennt Publisher;
was einen Server trotzdem unterscheiden lässt, steht in 13.

### 6.5 Die Website als Paket

Für Anbieter ohne SFTP, zu denen Publisher nicht selbst überträgt (etwa Netlify), lädt der Betreiber die neueste
Veröffentlichung als ZIP herunter (`statik::paket`, im Programmfenster über „Speichern unter“, sonst
`GET /api/website/paket`) und zieht sie dort hinein. Das Paket baut der Bau aus demselben Stand wie
für den Webspace, mit diesen Unterschieden:

- **HTTPS ist erzwungen wie auf dem Webspace,** nur prüfen kann die Werkstatt es dort nicht: Sie
  kennt die Adresse beim Anbieter nicht. `.htaccess` leitet auf HTTPS um und setzt HSTS, jede Seite
  trägt `upgrade-insecure-requests`, und `_headers` setzt die Köpfe aus 6.3 samt HSTS für Anbieter,
  die diese Datei lesen. Unter `theme/` und
  `medien/` (nur Namen mit Prüfsumme) gilt `immutable`.
- **Kein Briefkasten:** Ohne PHP nimmt das Formular nichts an; an seiner Stelle steht der Hinweis wie
  vor dem Einrichten des Webspace. Kein Skript, kein `publisher/`, keine `.htpasswd`.
- **Kein Paket mit Passwort für die ganze Website:** Dieses Passwort verlangt der Webserver
  (`.htpasswd`), das kann ein Paket nicht mitbringen, und die Website ginge offen hinaus (409,
  `details.grund: "passwort"`). Geschützte Beiträge und Seiten gehen wie immer nur verschlüsselt mit.

Gleiche Veröffentlichung, gleiche Bytes: Das ZIP speichert ungepackt mit der Zeit der
Veröffentlichung. Gelesen wird die öffentliche Ablage unter ihrer Sperre, jede Datei mit
nachgerechneter Prüfsumme. Im Programmfenster schreibt der Kern das Paket erst unter vorläufigem
Namen und benennt es dann um; es geht nicht durch die Web-Engine (10).

### 6.6 Cloudflare Pages statt eines Webspace

Eine Website geht entweder auf einen Webspace mit SFTP oder zu Cloudflare Pages
(`schaufenster::cloudflare`), nie zu beiden. Der Betreiber nennt Konto-ID, Projekt und ein API-Token,
das er bei Cloudflare selbst anlegt; danach überträgt jedes Veröffentlichen von selbst, auch geplante
Beiträge.

- **Nur Öffentliches, wie auf dem Webspace.** Jede Übertragung nimmt denselben Weg
  (`hochladen::hochladen_gesperrt`): nur Dateien aus dem signierten `stand.json`, jede mit
  nachgerechneter Prüfsumme. Zu Cloudflare geht davon nur der Web-Ordner, ohne versteckte Dateien
  (`.htaccess` wirkte dort nicht und stünde als Text im Netz), ohne `publisher/` und ohne
  `briefkasten.php`.
- **Das Token darf wenig.** Gebraucht wird nur das Recht „Cloudflare Pages: Bearbeiten“ für ein
  Konto; mehr verlangt die Anleitung nicht. Es liegt nur im Schlüsselbund (11), steht nur im Kopf
  `Authorization` und nie in einer Adresse, Antwort, Meldung oder im Protokoll. Die Oberfläche leert
  das Feld nach jedem Versuch.
- **Ein Rechner, nur HTTPS.** Die Werkstatt spricht dafür nur mit `api.cloudflare.com`, mit gültigem
  Zertifikat, ohne Weiterleitung und ohne Proxy. Antworten liest sie bis 16 MiB; Texte daraus gelten
  als fremd (ohne Steuerzeichen, höchstens 200 Zeichen), Adressen nur als einfache Rechnernamen.
- **Nichts überschreiben ohne Frage.** Steht im Projekt schon eine andere Website, sagt die Werkstatt
  es (`cloudflare_belegt`) und ersetzt sie erst nach Bestätigung. Ein fehlendes Projekt legt sie nur
  auf Wunsch an. Ein Projekt, das Cloudflare aus Git baut, lehnt sie ab.
- **Als Ganzes umgeschaltet.** Cloudflare nennt die Inhalte, die ihm fehlen; nur sie gehen hinaus.
  Dann entsteht eine Veröffentlichung mit der Liste aller Pfade und `_headers` mit den Köpfen aus 6.3
  samt HSTS. Bis Cloudflare sie bestätigt, sehen Besucher die vorige. Gelungen ist die Übertragung
  erst mit dieser Bestätigung.
- **Zurückgezogenes verschwindet.** Cloudflare hält jede frühere Veröffentlichung unter einer eigenen
  Adresse erreichbar. Nach jeder gelungenen Übertragung löscht die Werkstatt deshalb ihre eigenen
  früheren; was sich nicht löschen lässt, versucht sie beim nächsten Mal wieder. Fremde rührt sie nie
  an.
- **Was es dort nicht gibt,** sagt die Oberfläche vor dem Verbinden: kein Kontaktformular (kein PHP),
  kein Passwort für die ganze Website (die Werkstatt lehnt beides zusammen ab, 409, vor jedem Lauf
  noch einmal geprüft), keine Notfallsicherung (jeder Ort dort ist öffentlich), keine Selbstprüfung
  und kein Abgleich (13). Geschützte Beiträge und Seiten gehen wie immer nur verschlüsselt hinaus.

### 6.7 Wartungsmodus

Der Schalter unter Website › Angaben (`website::wartung`, ab 1.3.0) zeigt statt der Website einen Hinweis. Er
wirkt sofort; Entwurf und Veröffentlichung bleiben, wie sie sind.

- **Der Inhalt geht wirklich vom Webspace.** Der Bau enthält dann nur die Startseite und die Fehlerseite mit
  dem Hinweis, dazu Impressum, Datenschutzerklärung und Nutzungsbedingungen. Seiten, Beiträge, Suche mit
  Index, Feed und Sitemap löscht die Übertragung wie alles, was entfällt; bei Cloudflare Pages verschwindet
  auch die vorige Veröffentlichung (6.6). Der Modus hängt also nicht an `.htaccess`.
- **Bilder bleiben liegen,** damit Ein- und Ausschalten sie nicht jedes Mal neu überträgt. Sie waren schon
  öffentlich, und nur ihre Adresse mit Prüfsumme führt zu ihnen. Wer ein Bild zurückziehen will, nimmt es aus
  der Website und veröffentlicht. Verschlüsselte Bilder geschützter Inhalte verschwinden.
- **503 für alles Übrige:** `.htaccess` antwortet für jede andere Adresse mit 503 und dem Hinweis, damit
  Suchmaschinen wiederkommen. Ausgenommen sind die Rechtsseiten, `theme/`, `medien/`, das Favicon,
  `robots.txt`, der Briefkasten, die Probedateien der Werkstatt und alles Versteckte, das seine eigene Sperre
  behält (6.2). Ohne `mod_rewrite` und bei Cloudflare Pages antwortet die Startseite mit 200, der Rest mit 404.
- **Der Hinweis ist Text.** Der eigene Satz hat höchstens 500 Zeichen und steht maskiert in der Seite.
- **Selbstprüfung und Abgleich** kennen den Modus an der Regel in der übertragenen `.htaccess` und nehmen 503
  nur dort hin, wo er hingehört.

## 7 Briefkasten

### 7.1 Aufgabe

Der Briefkasten nimmt Nachrichten aus dem Kontaktformular an, verschlüsselt sie sofort für die
Werkstatt und legt sie ab. Er hat **keine** Funktion, die gespeicherte Daten ausgibt, auflistet oder
löscht. Abgeholt wird über SFTP.

### 7.2 Aufbau

- Eine PHP-Datei (PHP 8.1 oder neuer mit `sodium`), ohne Bibliotheken, ohne `include`, ohne
  Datenbank, ohne Einstellungsdatei. Die Werkstatt erzeugt sie für jede Website aus einer Vorlage
  und setzt feste Werte ein: `FASSUNG`, `OEFFENTLICHER_SCHLUESSEL` (X25519, 32 Bytes),
  `PROBE_SCHLUESSEL` (Ed25519, öffentlich; 7.6), `ABLAGE` (relativer Weg zu `publisher/`), `HERKUENFTE` (nur `https://<adresse>`),
  `SCHWIERIGKEIT`, Betreff-Feld und Einwilligung (ab Etappe 4a fest: das Feld immer, die
  Einwilligung nie; die Vorlage bleibt unverändert) und die
  Benachrichtigung (die Adresse erst, wenn eine Probe auf diesem Webspace gelungen ist; vorher
  weiß niemand, ob der Server PHP ausführt oder die Datei als Text ausliefert). Jeder Wert steht
  als PHP-Zeichenkette in einfachen Anführungszeichen;
  Zeilenumbrüche und Steuerzeichen kommen nie hinein. Außerhalb dieses Abschnitts ist die Datei
  byte-gleich mit der Vorlage.
- Dazu `briefkasten.js` (Theme-Datei, gleiche Herkunft): Es löst die Rechenaufgabe, schickt das
  Formular und zeigt Erfolg oder Fehler in der Sprache der Seite.

### 7.3 Ablauf einer Anfrage

1. Nur `POST`, Typ `application/x-www-form-urlencoded`, höchstens 16 KiB. Sonst 405 oder 413.
2. `Origin` (ersatzweise `Referer`) muss eine der `HERKUENFTE` sein. Sonst 403.
3. Das versteckte Feld (Honigtopf) muss leer sein. Sonst still verwerfen, Antwort wie bei Erfolg.
4. **Rechenaufgabe statt CAPTCHA.** Der Browser erzeugt beim ersten Tippen eine Aufgabe
   (`zeitpunkt:zufall`) und sucht eine Zahl `loesung`, sodass SHA-256(`aufgabe:loesung`) mit
   mindestens `SCHWIERIGKEIT` Null-Bits beginnt. Der Briefkasten prüft: Zeitpunkt nicht älter als
   30 Minuten und höchstens zwei Minuten in der Zukunft, Lösung stimmt, Aufgabe noch nie benutzt
   (gemerkt in `bremse/` für 35 Minuten). Geht die Uhr des Besuchers falsch, nennt der Briefkasten
   in der Ablehnung seine Zeit, und der Browser rechnet einmal neu. Die Schwierigkeit wird so
   gewählt, dass ein einfaches Handy etwa eine Sekunde rechnet, während der Mensch noch schreibt.
   Kein fremder Dienst, kein Cookie.
5. **Bremse.** Der Absender ist nur als HMAC-SHA-256 der Adresse mit einem Tagessalz bekannt,
   gekürzt auf 16 Bit (4 Hex-Zeichen), mit der Stunde im Namen (`absender/<JJJJMMTThh>-<4 hex>`).
   IPv6 zählt als /56: Ein Anschluss zu Hause bekommt meist ein /56 und könnte mit /64 256
   Absender spielen; Mobilfunk teilt sich so manchmal eine Bremse, bei 5 je Stunde verkraftbar. Die
   Kürzung ist Absicht: Für die Bremse reicht sie (teilen sich zwei Besucher in derselben Stunde
   einen Wert, bremst sie beide etwas früher), und wer Salz und Zähler in die Hände bekommt, kann
   eine vermutete Adresse nicht bestätigen, denn auf jeden Wert passt jede 65 536. Das Salz wird
   täglich neu gewürfelt, das alte gelöscht, eine Zuordnung über Tage ist so unmöglich. Höchstens 5
   Nachrichten je Absender und Stunde, 200 je Tag insgesamt. Greift die Tagesgrenze, antwortet der
   Briefkasten 429 `tagesdeckel` (nicht `bremse`) und legt die Marke `bremse/deckel-<JJJJMMTT>`
   an; die Werkstatt liest sie beim Abholen, löscht sie und zeigt den Tag eine Woche lang im
   Briefkasten. Eine Probe der Werkstatt mit gültiger Unterschrift (7.6) zählt nicht zur
   Tagesgrenze und wird von ihr nicht abgewiesen: Sonst könnte jeder mit 200 Nachrichten die Probe
   scheitern lassen und das Formular einen Tag lang abschalten. Die Grenze je Absender gilt auch
   für sie.
6. **Felder prüfen.** Dieselben Felder und Grenzen wie bisher (`src/website/kontaktformular/`):
   Längen, gültiges UTF-8, Steuerzeichen entfernt (auch C1, U+0080 bis U+009F), E-Mail-Form.
   **Unsichtbare Zeichen:** Name und Betreff verlieren Format- und Füllzeichen, die nichts zeigen
   (etwa Null-Breite-Leerzeichen, Richtungszeichen, Hangul-Füller, weiches Trennzeichen);
   Verbinder (ZWJ, ZWNJ), Variantenwähler und Emoji-Tags bleiben, weil Schriften und Emoji sie
   brauchen. Die Nachricht verliert nur die Richtungseinbettungen und -isolierungen (U+202A bis
   U+202E, U+2066 bis U+2069), damit kein Text in der Werkstatt anders dasteht, als er geschrieben
   wurde; LRM, RLM und ZWJ bleiben. E-Mail-Adresse und `seite` mit solchen Zeichen lehnt der
   Briefkasten ab. Die Werkstatt prüft beim Abholen dieselben Klassen (`UNSICHTBAR`, `RICHTUNG`);
   ein Test liest sie aus der Vorlage und vergleicht.
7. **Verschlüsseln und ablegen.** JSON `{art, fassung, empfangen, seite, sprache, baustein, felder}`
   wird mit Leerzeichen auf ein Vielfaches von 1 KiB aufgefüllt, mit `sodium_crypto_box_seal` für
   den öffentlichen Schlüssel verschlüsselt und als `eingang/<zeit>-<16 hex>.brief` geschrieben:
   erst unter einem vorläufigen Namen, dann umbenannt, Rechte 0600. Bremse, Platz und benutzte
   Aufgaben prüft der Briefkasten unter einer Sperre, damit gleichzeitige Anfragen keine Grenze
   überspringen. Liegen schon 2 000 Briefe oder 20 MiB im Eingang, nimmt der Briefkasten nichts mehr
   an (503), damit niemand den Webspace füllen kann; die Werkstatt meldet das. Gezählt werden nur
   gewöhnliche Dateien (`lstat`): Einer Verknüpfung folgt der Briefkasten nicht.
8. **Antwort** als JSON an `briefkasten.js`. Ohne JavaScript zeigt die Seite stattdessen die Adresse
   aus dem Impressum.
9. **Benachrichtigung (wahlweise):** eine E-Mail über `mail()` an den Betreiber, ohne Inhalt der
   Nachricht, höchstens eine je Stunde. Die Probe der Werkstatt (7.6) löst keine aus.

Der Briefkasten schreibt keine Protokolle mit Adressen, setzt keine Cookies, nimmt keine Dateien an
und wertet keine Eingabe als Code aus.

**Aufräumen.** Bei jeder Anfrage, auch bei `GET` und abgewiesenen, räumt der Briefkasten
`bremse/` nebenbei auf, unter einer Sperre, auf die er nicht wartet: Salz und Tageszähler früherer
Tage, Absender früherer Stunden, Aufgaben nach 35 Minuten, Marken der Tagesgrenze nach 31 Tagen.
Reste abgebrochener Schreibvorgänge entfernt er beim Ablegen. Kommt lange keine Anfrage,
räumt die Werkstatt beim Abholen über SFTP auf (Salz und Tageszähler älter als gestern, Absender
älter als zwei Stunden; die Uhr des Servers kann von ihrer abweichen). So liegt kein Absender
länger als nötig auf dem Webspace.

### 7.4 Abholen

Die Werkstatt holt ab, sobald die Website offen ist (in der ersten Runde im Hintergrund), dann alle
30 Minuten, nach jeder Probe und auf Knopfdruck. Sie listet `eingang/` über SFTP (die Art jedes
Eintrags wie `lstat`, ohne Verknüpfungen zu folgen). Brief ist nur eine gewöhnliche Datei nach dem
Muster des Briefkastens mit höchstens 64 KiB. Ein Lauf nimmt höchstens 2 000 Briefe und 20 MiB, die
ältesten zuerst; was darüber liegt, bleibt fürs nächste Abholen, und die Oberfläche sagt, dass
weitere warten. Jeden Brief entschlüsselt sie mit dem gültigen und jedem noch nicht entfernten
früheren privaten Schlüssel (Rust, `crypto_box` mit versiegelten Boxen wie libsodium), liest das
JSON streng (keine unbekannten Felder) und prüft jede Grenze noch einmal, mit denselben Klassen
unsichtbarer Zeichen wie der Briefkasten (7.3). Dann speichert sie die Nachricht in einer
Transaktion; erst danach löscht sie den Brief auf dem Server (`eingang_erledigt` merkt sich, was
dort noch zu löschen ist).

In die Quarantäne `publisher/quarantaene/eingang/` wandert, was einen Briefnamen trägt, aber kein
Brief ist: ein Brief, der sich nicht öffnen lässt oder ungültig ist, eine Datei über 64 KiB, eine
Verknüpfung (verschoben wird die Verknüpfung selbst, nie ihr Ziel) und ein Ordner. Liegt dort schon
ein Eintrag gleichen Namens, bekommt der neue ein zufälliges Anhängsel. Die Quarantäne hat eine
Grenze (2 000 Einträge, 20 MiB): Wer mit dem öffentlichen Schlüssel den Eingang füllt, soll nicht
über sie den Webspace füllen. Ist sie voll, löscht die Werkstatt solche Einträge statt sie
beiseitezulegen (Ordner bleiben, denn nur wer SFTP hat, legt einen an). Die Werkstatt meldet
beides. Dateien mit anderen Namen bleiben liegen.

Wer den öffentlichen Schlüssel kennt, kann Briefe schreiben. Nachrichten erscheinen deshalb als
reiner Text (`textContent`), nie als HTML; Adressen darin sind nicht anklickbar. Gelöscht ist ein
Brief endgültig: Die Datenbank überschreibt freigegebene Seiten (`secure_delete`); eine ältere
Sicherung enthält ihn noch.

### 7.5 Schlüssel und Fassung

- Schlüsselwechsel auf Knopfdruck: neues Paar, neuer Bau, Hochladen. Der alte private Schlüssel
  bleibt, bis mit dem neuen etwas ankam (eine Probe oder ein Brief, den er öffnete; Einstellung
  `briefkasten.angekommen`) und ein Abholen danach den Eingang leer fand; erst dann verlässt er den
  Schlüsselbund. Ein leerer Eingang allein reicht nicht: Antwortet beim Hoster noch eine ältere
  `briefkasten.php` (etwa aus einem Zwischenspeicher), kämen ihre Briefe sonst an einen Schlüssel,
  den es nicht mehr gibt. Fehlt der private Teil des gültigen Schlüssels im Schlüsselbund, entsteht
  von selbst ein neues Paar.
- Jeder Bau setzt die Vorlage der laufenden Fassung ein; nach einem Update ersetzt das nächste
  Hochladen den Briefkasten. Der Server aktualisiert sich nie selbst.

### 7.6 Probe und Tor

Das Formular erscheint auf den Seiten erst, wenn eine Probe auf diesem Webspace gelungen ist; bis
dahin steht ein Hinweis da. Für die Probe schreibt die Werkstatt dem Briefkasten wie ein Besucher
(Rechenaufgabe in Rust gelöst, `Origin` der Website, alle Felder, eine Kennung `probe`) und holt den
Eingang gleich ab. Die Probe ist kein Brief: Sie landet nicht bei den Nachrichten.

**Unterschrift.** Die Probe trägt im Feld `probe_nachweis` eine Ed25519-Unterschrift über
`publisher-briefkasten-probe\n<kennung>\n<aufgabe>`. Die Aufgabe ist nur einmal gültig (7.3), eine
mitgeschnittene Unterschrift taugt also für keine zweite Anfrage. Den Schlüssel leitet die
Werkstatt aus dem privaten Briefkastenschlüssel ab (HMAC-SHA-256 mit eigenem Zweck); er steht
nirgends, wechselt mit ihm und bleibt mit ihm in Sicherungen, und der Bau bleibt bestimmt.
`briefkasten.php` kennt nur den öffentlichen Teil (`PROBE_SCHLUESSEL`). Die Unterschrift deckt
nicht die Felder; dafür schreibt eine Probe immer dasselbe (`PROBE_FELDER` in `briefkasten.php` und
`src/schaufenster/probe.rs`), und als Probe nimmt der Briefkasten nichts anderes an. Eine Probe ohne
gültige Unterschrift oder mit anderem Inhalt weist er mit 400 `probe` ab, bevor er etwas zählt; nur
eine echte Probe umgeht die Tagesgrenze (7.3). Eine Probe verbraucht ihre Aufgabe schon vor den
Grenzen: Weist die Bremse oder ein voller Eingang sie ab, gilt ihre Unterschrift für keinen zweiten
Versuch. Die Werkstatt prüft die Unterschrift nach dem Öffnen noch einmal und
legt eine Probe ohne gültige Unterschrift in die Quarantäne.

**Befund.** Was die Werkstatt meldet, sagt, wo es hakt:

- Öffnete ein früherer Schlüssel die Probe, antwortet noch eine ältere `briefkasten.php`: offen
  (`alter_schluessel`), nicht bestanden. Ebenso, wenn die hochgeladene Datei nicht den gültigen
  Schlüssel trägt.
- Lag die Probe nicht im Eingang, weil mehr Briefe warteten, als ein Lauf nimmt: offen
  (`zurueckgestellt`); sonst gescheitert (`nicht_im_eingang`).
- Lehnt der Briefkasten die Unterschrift ab: offen (`probe_abgewiesen`); meist antwortet noch eine
  zwischengespeicherte frühere `briefkasten.php`, und die Probe in ein paar Minuten gelingt.

**Zwischenserver.** Der Briefkasten schreibt in die Probe, ob die Anfrage Köpfe eines
Zwischenservers trug (`X-Forwarded-For`, `Forwarded`, `CF-Connecting-IP`) und PHP als Absender eine
andere Adresse sah als die darin. Das ist eine Schätzung, kein Beweis: Ein CDN, das keine Köpfe
weitergibt, bleibt unsichtbar, und ein Besucher kann Köpfe fälschen, nur nicht in der Probe der
Werkstatt, die keine schickt.

- **Bestanden:** Das Formular nimmt an. Sah der Briefkasten keine öffentliche Absenderadresse oder
  einen Zwischenserver davor, träfe die Bremse je Absender alle Besucher zugleich; der Briefkasten
  und die Selbstprüfung zeigen das gelb, mit dem Rat, den Hoster nach der Adresse des Besuchers zu
  fragen (etwa `mod_remoteip`).
- **Gescheitert** (PHP läuft nicht, `sodium` fehlt, `publisher/` ist nicht beschreibbar oder nicht
  abholbar, die Adresse passt nicht): Das Formular ist wieder aus. Liefert der Server
  `briefkasten.php` als Text aus, statt PHP auszuführen, nimmt die Werkstatt die Datei ganz
  heraus: Sonst stünde die Adresse für Benachrichtigungen offen im Netz. Erst eine Probe auf
  Knopfdruck bringt sie wieder hinauf.
- **Offen** (keine Verbindung, Bremse, Eingang voll): Nichts ändert sich; das nächste Hochladen
  versucht es wieder.

Sie läuft nach jedem Hochladen, bei dem sich `briefkasten.php` geändert hat, und auf Knopfdruck,
damit die Bremse (5 je Stunde) nicht greift. Kommt oder geht dadurch das Formular, baut die Werkstatt
neu und lädt die geänderten Seiten im selben Lauf hoch. Liegt `publisher/` im Web-Ordner, prüft
sie vorher die Sperre (6.1); bestätigt sie sich erst jetzt, geht `briefkasten.php` mit einem
weiteren Hochladen hinaus, die Probe folgt, und mit ihr das Formular (höchstens drei Runden). Ohne
Bestätigung antwortet die Probe auf Knopfdruck mit 409 `sperre_unbestaetigt` und dem Grund.

## 8 Übertragung

- **Nur SFTP,** außer zu Cloudflare Pages (HTTPS, 6.6). Unverschlüsseltes FTP nie. FTPS nur, wenn ein Hoster kein SFTP anbietet, und nur nach
  eigener Entscheidung (Umbauplan E11).
- **Host-Schlüssel fest gemerkt.** Beim ersten Verbinden zeigt die Werkstatt den Fingerabdruck
  (SHA256) und bittet, ihn mit der Angabe des Hosters zu vergleichen. Ändert er sich später, bricht
  sie ab und erklärt, was das bedeuten kann. Weiter geht es nur über ein neues Verbinden, nie mit
  einem Klick auf „trotzdem“. Dabei vergisst die Werkstatt die Anmeldung und ein gemerktes Passwort
  (`anmeldungZurueckgesetzt`): Nach dem Bestätigen des neuen Fingerabdrucks meldet sich der
  Betreiber neu an. So geht kein Passwort und keine Arbeit des Hintergrunds an einen Server, dessen
  neuen Schlüssel nur ein Klick bestätigt hat.
- **SSH-Schlüssel statt Passwort,** wo der Hoster das erlaubt. Die Werkstatt erzeugt je Website
  einen Ed25519-Schlüssel (Kommentar `slowautomatics-publisher`). Meldet sich der Betreiber einmal
  mit dem Passwort an, trägt sie den öffentlichen Teil selbst in `~/.ssh/authorized_keys` ein,
  meldet sich zur Probe mit dem Schlüssel an und vergisst das Passwort, wenn das gelingt. Nur wo
  der Webspace keine Schlüssel annimmt, kommt das Passwort in den Schlüsselbund. Vorhandene Zeilen
  bleiben Byte für Byte; die Datei wird unteilbar ersetzt (ohne `posix-rename` nicht), mit den
  Rechten 600, `.ssh/` entsteht mit 700. Einer Verknüpfung als `.ssh` oder `authorized_keys`
  folgt sie nicht, eine Datei über 256 KiB liest sie nicht. Scheitert das Eintragen, nennt die
  Oberfläche den Grund (`schluesselFehler`), und was eben entstand, verschwindet wieder. Liegt der
  Startordner im Web-Ordner, trägt sie nichts ein: `.ssh/` käme auf die Website. Ein Ordner mit
  `.ssh` ist nie Web-Ordner (`webordner_heim`), auch nicht in der Suche; sonst brächte die
  Quarantäne die Schlüssel fort und sperrte den Zugang aus.
- **Trennen widerruft den Schlüssel nicht.** Die eigene Zeile bleibt in `authorized_keys`, und der
  private Schlüssel steckt in älteren Sicherungen und Notfallsicherungen. Jede Wiederherstellung
  vom Webspace und jede neue Einrichtung mit Passwort hängt eine weitere Zeile an. Wer den Zugang
  sperren will, etwa nach einem Verdacht auf Schadsoftware (A6), löscht die Zeilen mit
  `slowautomatics-publisher`; das sagt auch die Frage beim Trennen.
- **Wenig Rechte:** Die Anleitung zeigt, wie man beim Hoster einen eigenen SFTP-Zugang nur für den
  Web-Ordner und den Ordner daneben anlegt, wo der Hoster das kann.
- **Jede Datei für sich unteilbar:** hochladen unter vorläufigem Namen, dann umbenennen.
  Reihenfolge: Dateien mit Prüfsumme im Namen (Bilder, Theme), dann Seiten, dann Feed und Sitemap,
  dann `.htaccess` und `briefkasten.php`, zuletzt das Löschen entfallener Dateien. Bricht die
  Verbindung ab, setzt der nächste Lauf fort. Ersetzt wird mit `posix-rename@openssh.com`. Kennt
  der Server es nicht, muss die alte Datei vorher weg, und eine Seite fehlt einen Augenblick lang
  (die Selbstprüfung sagt es gelb). `.htaccess`, `.htpasswd` und `briefkasten.php` ersetzt die
  Werkstatt so nie: Der Lauf bricht mit `webspace_ohne_posix_rename` ab, und die bisherige Datei
  bleibt, mit ihren Regeln.
- Die Werkstatt folgt auf dem Server keinen Verknüpfungen und schreibt nie außerhalb der eingestellten
  Ordner, mit zwei Ausnahmen: `~/.ssh/authorized_keys` (oben) und die Probedateien der Suche nach
  dem Web-Ordner. Die Suche (`pruefung::kandidaten`) nimmt die üblichen Ordner (`public_html`,
  `htdocs`, `www`, `html`, `httpdocs`), die mit dem Namen der Domain und zuletzt den Startordner,
  jeden als echten Pfad. Ist einer eine Verknüpfung, gilt ihr Ziel, auch außerhalb des
  Heimatordners (so bei Hostern, deren `html` nach `/var/www/…` zeigt). Dort liegt dann für wenige
  Sekunden eine Datei mit zufälligem Namen und Inhalt, die die Werkstatt auf jedem Weg wieder löscht.
- **Grenzen gegen einen bösen Server:** Eine Liste (`readdir`) liest die Werkstatt mit und trennt
  die Verbindung, sobald mehr Einträge kommen, als sie angefordert hat (höchstens 100 000 je Ordner,
  im Abgleich 200 000 im ganzen Web-Ordner), oder mehr als 64 MiB (`webspace_zu_viele`). Jede
  Verbindung hat eine Frist für die Zeit, in der die Werkstatt auf den Server wartet: zehn Minuten,
  dazu 250 ms je Anfrage der Werkstatt und eine Sekunde je 64 KiB, die sie schickt oder als Inhalt
  einer Datei liest, insgesamt höchstens sechs Stunden. Was der Server sonst schickt (etwa Pakete
  zu Anfragen, die es nicht gibt), verlängert sie nicht, und ein Stück beim Lesen zählt nicht als
  Anfrage (wie oft gelesen wird, bestimmt der Server mit kurzen Antworten). Ein Server, der jede
  Antwort hinauszögert, hält einen Lauf damit höchstens so lange fest (`webspace_zeit`); die
  einzelne Anfrage wartet höchstens 60 Sekunden. In der Hintergrundrunde läuft die geplante
  Sicherung vor allem, was den Webspace braucht; ein langsamer Server hält sie nie auf.
- **Namen vom Server sind nur Text.** Steuer- und Formatzeichen (etwa U+202E, das die
  Schreibrichtung umkehrt) erscheinen in Meldungen, im Protokoll und in der Oberfläche als
  `\u{…}`; ein Pfad mit solchen Zeichen gilt nie als Wurzel.
- **Fehler im Programm halten den Hintergrund nicht an:** Jede Aufgabe im Hintergrund (Papierkorb,
  Aufräumen, geplante Beiträge, Protokoll, Briefkasten, Abgleich, geplante Sicherung) läuft für
  sich. Bricht eine an einem Programmfehler ab, laufen die übrigen weiter; das Protokoll erhält
  einen Eintrag (`hintergrund`, `panik`), und die Diagnose nennt sie als Fehler, bis sie wieder
  gelingt. Ein Abgleich, der so abbricht, endet rot.

## 9 Abgleich und Selbstheilung

`src/schaufenster/abgleich.rs`; der Plan steht in UMBAU.md › 12.4, Schritt 2.

- **Wann:** nach jedem Hochladen (nach der Selbstprüfung), in der ersten Hintergrundrunde nach dem
  Start der Werkstatt und danach alle sechs Stunden, solange sie läuft, und auf Knopfdruck. Ein
  Abgleich ist ein Lauf wie das Hochladen; beide laufen nie gleichzeitig.
- **Soll:** `stand.json` der hochgeladenen Ausgabe (Signatur geprüft), die festen Dateien in
  `publisher/` und `.htpasswd`.
- **Was:**
  1. Liste des Web-Ordners über SFTP, rekursiv und ohne einer Verknüpfung zu folgen (außer einem
     inneren `publisher/`): fremde, fehlende Dateien und Dateien anderer Größe. Eine Verknüpfung
     ist immer fremd. `.well-known` bleibt nur als gewöhnlicher Ordner, und darin nur, was Hoster
     brauchen: Beweise der Zertifikatsprüfung über HTTP-01 (`acme-challenge/<token>`, nur
     Buchstaben, Ziffern, `_` und `-`, also ohne Endung) und `security.txt`. Alles andere dort ist
     fremd, auch eine eigene `.htaccess`, eine Seite oder ein Skript, ein anderer Ordner (etwa
     `pki-validation/`) und `.well-known` selbst als Datei oder Verknüpfung. Eine eigene
     `.well-known/.htaccess` legt die Werkstatt nicht an: Die Regeln des Web-Ordners gelten dort
     schon, und eine zusätzliche könnte die Zertifikatsprüfung des Hosters stören. Dieselbe Regel
     gilt beim Einrichten (`webordner_belegt`).
  2. `stand.json` auf dem Server: Signatur mit dem Standschlüssel und Byte für Byte gegen die
     hochgeladene Ausgabe.
  3. Inhalt über HTTPS, so wie Besucher ihn bekommen (wie Chrome, 6.4, mit `Referer` der Website
     und `Cache-Control: no-cache` wie beim Neuladen), gegen die Prüfsummen: Seiten, Stile,
     Skripte, Feed, Sitemap, `robots.txt` und `suche.json` jedes Mal, Bilder, Schriften und
     verschlüsselte Bilder reihum
     (24 je Lauf). `.htaccess`, `briefkasten.php`, `.htpasswd` und die festen Dateien in
     `publisher/` liest der Abgleich über SFTP, weil der Webserver sie nicht herausgibt. Weicht eine
     Antwort ab, entscheidet dieselbe Datei über SFTP: Ist sie anders, wird sie repariert; ist sie
     gleich, ändert der Webserver selbst, was er ausliefert (rot, nicht reparierbar, Satz: an den
     Hoster wenden). So fällt auch Code auf, den ein übernommener Webserver einschleust, ohne Dateien
     zu ändern.
  4. Ohne über HTTPS geprüfte Adresse oder mit Passwort für die ganze Website prüft der Abgleich den
     Inhalt über SFTP und sagt gelb, dass er nicht sieht, was der Webserver ausliefert.
- **Folgen:** Fremdes wandert unverändert nach `publisher/quarantaene/abgleich-<zeit>/` (Rechte
  0700, ein fremder Ordner als Ganzes) und wird nie gelöscht, damit man es untersuchen kann. Lässt es
  sich nicht verschieben, bleibt es liegen, und der Abgleich ist rot. Reste abgebrochener Läufe
  (`.publisher-*.tmp`) verschwinden. Veränderte und fehlende Dateien und ein falsches `stand.json`
  lädt die Werkstatt neu hoch und prüft sie danach noch einmal. Im inneren `publisher/` fasst der
  Abgleich nur die festen Dateien an, die er kennt. Vorgabe: automatisch reparieren und Bescheid
  geben (`abgleich.reparieren`, abschaltbar; dann nur der Bericht und „Jetzt reparieren“).
- **Ergebnis** in einfachen Sätzen: grün, gelb oder rot, rot auch dann, wenn die Reparatur alles
  behoben hat. Es steht in `abgleiche` und im Protokoll (`automatisch` mit dem Namen `abgleich`,
  rot als `abgleich_rot`) und zeigt sich in der Übersicht, auf Website › Webspace und rot mit der
  Zahl der Funde in der Seitenleiste.
- **Quarantäne:** Website › Webspace listet sie über SFTP (Namen von außen nur als Text, Steuer-
  und Formatzeichen sichtbar gemacht, 8).
  „Endgültig löschen“ entfernt nach einer Rückfrage einen Ordner, dessen Namen die Werkstatt vergibt
  (`einrichtung-…`, `abgleich-…`, `eingang`), ohne einer Verknüpfung zu folgen; anderes löscht der
  Betreiber selbst.
- `stand.json` ist mit dem Standschlüssel signiert. Wer auf dem Server die Liste fälscht, um eine
  Änderung zu verstecken, fällt an der Signatur auf.

## 10 Werkstatt

- **Kein offener Port.** Die Oberfläche spricht über ein eigenes Protokoll des Programmfensters
  (Tauri) mit dem Rust-Kern. Es gibt keinen Anschluss auf 127.0.0.1, den andere Programme oder
  Websites erreichen könnten. Ein Prüfserver für Browsertests existiert nur in Testbauten.
- **Nur von der eigenen Oberfläche** (`web::von_der_oberflaeche`): Jede ändernde Anfrage braucht den
  Kopf `X-Publisher-Api` mit genau dem Wert `1`. Schickt die Web-Engine `Origin` oder
  `Sec-Fetch-Site`, müssen sie die eigene Herkunft nennen (`same-origin`); sonst 403. Fremde
  Herkünfte müssten für den Kopf eine Vorabanfrage stellen, die die Werkstatt nie beantwortet.
  Dieselbe Prüfung macht die Hülle, bevor eine Anfrage den Kern erreicht. Verglichen wird mit der
  Adresse, wie die Seite sie geladen hat: Unter Windows gibt wry dem Handler
  `werkstatt://localhost/…`, die Seite nennt aber `http://werkstatt.localhost`; die Hülle übersetzt
  genau diese Form zurück, bevor sie prüft (`wie_die_engine`).
- **Grenzen in der Hülle** (`bedienen` in `werkstatt/src/main.rs`): wry hält jede Anfrage, die
  Web-Engine jede Antwort ganz im Speicher. Die Hülle reicht keine Anfrage über 101 MiB weiter
  (`web::KOERPER_GRENZE`, die größte Datei der Bibliothek durch das Fenster mit Rand; 413) und keine Antwort über
  256 MiB (`web::ANTWORT_GRENZE`). Eine Sicherung kann größer sein und geht deshalb nicht als
  Download durch die Web-Engine: Im Programmfenster kopiert der Kern sie dorthin, wo der Betreiber
  es im Dialog „Speichern unter“ wählt (`werkstatt_sicherung_speichern`, `huelle::sicherung_speichern`),
  erst unter vorläufigem Namen, dann umbenannt. Den Pfad nennt nur der Dialog.
  Ebenso die Bibliothek: Dateien bis 2 GB wählt der Betreiber im Dialog des Systems, und der Kern
  liest sie selbst in Stücken von der Platte (`werkstatt_bibliothek_hinzufuegen`,
  `ablage::annehmen_von_platte`); ein Original geht über „Speichern unter“ hinaus
  (`werkstatt_bibliothek_speichern`). Die Pfade nennt nur der Dialog, nie die Oberfläche.
- **Dokumente öffnen:** Den Pfad nennt der Dialog oder das System beim Start („Öffnen mit“,
  docs/ARCHITEKTUR.md). Die Oberfläche sieht nur den Dateinamen und eine Nummer, mit der das Original in
  die Bibliothek kann; einen Pfad nimmt kein Befehl entgegen. Wer Publisher mit einem Pfad startet, braucht
  dafür schon das Benutzerkonto und erreicht nur, dass ein Text in der Schreibwerkstatt entsteht; ins Netz
  geht davon nichts von selbst. Gelesen wird nur eine gewöhnliche Datei bis 100 MB, im Kern, ohne Makros,
  ohne Nachladen von Bildern oder Vorlagen und ohne fremdes Programm. Die Leser begrenzen Tiefe, Zeilen und
  ausgepackte Größe; eine beschädigte Datei ergibt eine Meldung (`tests/dokumente.rs`).
- **Vorschau getrennt:** Die Vorschau der Website läuft in einer eigenen Herkunft ohne Zugang zur
  Schnittstelle (`http://vorschau.localhost/` unter Windows, sonst `vorschau://localhost/`;
  `src/herkunft.rs`). Ihr Router kennt nur GET und HEAD, weder `/api` noch `/admin`. Jede Antwort
  darf nur die Werkstatt einbetten (`frame-ancestors`), die Oberfläche nur sie als Rahmen zeigen
  (`frame-src`). Der Rahmen der Vorschau in der Oberfläche hat `sandbox="allow-scripts
  allow-same-origin allow-forms"` (Entschlüsseln, Suche, Kennwort; kein Umlenken des Fensters,
  keine neuen Fenster) und `referrerpolicy="no-referrer"`. Ein neues Fenster gibt es nur für die
  Vorschau, höchstens eines: Ein weiterer Klick lädt die neue Adresse darin und holt es nach vorn.
  Es verlässt die Vorschau nie. Einbettungen laden auch dort erst nach einem Klick.
- **Das Hauptfenster bleibt bei der Oberfläche.** Unter Windows fragt WebView2 vor jedem Laden des
  Fensters (`im_hauptfenster`): nur die eigene Adresse. Unter macOS und Linux fragt wry dasselbe
  auch vor jedem Laden eines Rahmens, ohne zu sagen, welcher es ist; dort darf deshalb auch die
  Vorschau laden, sonst bliebe ihr Rahmen leer. Lädt das Fenster selbst eine andere Adresse als
  die eigene, holt es sofort die Oberfläche zurück (`zurueck_zur_oberflaeche`; diese Meldung kommt
  auf allen Systemen nur für das Fenster). Eine fremde Adresse lädt auf keinem System.
- **Strenge CSP für die Oberfläche** (`web::CSP_OBERFLAECHE`; `Herkunft::csp_oberflaeche` ergänzt
  in `frame-src` die Vorschau): keine fremden Quellen, keine Inline-Skripte und Trusted Types ohne
  Richtlinie (`require-trusted-types-for 'script'; trusted-types 'none'`), also nirgends HTML aus
  Text. Diese CSP setzt der Kern an jede Antwort; `werkstatt/tauri.conf.json` setzt keine, denn
  Tauri wendet sie nur auf eigene Dateien an, und die Oberfläche kommt über das eigene Protokoll.
  Ein Rahmen darf nur die Vorschau zeigen (`frame-src` mit ihrer Herkunft, sonst `'none'`; ab
  Etappe 7 zeigt die Bibliothek kein PDF mehr im Rahmen). Die Oberfläche baut ihre Seiten nur mit `P.h`: kein
  `html`, Ereignisse nur als Funktion, Adressen nur zur eigenen Herkunft oder zur Vorschau, Farben
  nur als `#rrggbb`, und jeder Wert in einem Selektor geht über `P.auswahl` (`CSS.escape`).
  `werkzeuge/oberflaeche-pruefen.mjs` lehnt HTML aus Text und ungeschützte Selektoren ab.
- **Eingefügtes HTML bleibt Text** (ab 1.4.0, `app/editor_ablage.js`): Was aus der Zwischenablage kommt (Word,
  Browser), liest ein eigener kleiner Leser als Zeichenkette, auch nicht mit `DOMParser`; eine Ausnahme von
  Trusted Types braucht es nicht. Heraus kommen nur Blöcke aus Text mit erlaubten Formaten. Skripte, Stile,
  Rahmen und Bilder fallen weg, Links bleiben nur mit `http(s)` und einem gewöhnlichen Rechnernamen, und der
  Kern prüft beim Speichern alles noch einmal (`inhalte::bloecke`, `link_pruefen`).
- **Minimale Rechte des Fensters** (Tauri-Fähigkeiten): keine Shell, kein Dateizugriff aus der
  Oberfläche, kein freies Öffnen von Adressen. Den Browser des Systems öffnet nur „Website
  ansehen“, und nur mit der geprüften Adresse der geöffneten Website über HTTPS
  (`werkstatt_website_ansehen`, `webspace::oeffentliche_adresse`: Rechnername und Port aus
  Buchstaben, Ziffern, Punkt und Bindestrich); die Anfrage nennt keine Adresse. Dateien kommen über den Dialog des Systems. Die
  Ausfüllhilfe der Web-Engine ist in beiden Fenstern aus (`general_autofill_enabled(false)`; nur
  WebView2 hat eine): Sie merkte sich sonst, was in Feldern stand.
- **Keine Fernsteuerung über die Umgebung.** Bevor die Hülle irgendetwas startet, entfernt sie
  Umgebungsvariablen, mit denen ein anderes Programm die Web-Engine fernsteuern, mitlesen oder
  austauschen könnte (`fremde_steuerung_entfernen`): `WEBVIEW2_*` (etwa
  `--remote-debugging-port` in `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`, eine andere Engine, ein
  anderer Speicher), `WEBKIT_INSPECTOR_*`, `WEBKIT_FORCE_*`,
  `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS`, `TAURI_WEBVIEW_AUTOMATION` und `GTK_DEBUG`. Die
  Paketprobe startet Publisher mit diesen Variablen und prüft, dass an 9222 niemand antwortet.
- **Der Wiederherstellungsschlüssel bleibt nicht in der Zwischenablage:** Unter Windows legt ihn der
  Kern selbst hinein (`werkstatt_schluessel_kopieren`, `src/system.rs`), mit den Formaten, die
  Windows für den Verlauf der Zwischenablage (Win+V) und die Zwischenablage in der Cloud beachtet:
  `ExcludeClipboardContentFromMonitorProcessing`, dazu `CanIncludeInClipboardHistory` und
  `CanUploadToCloudClipboard` mit dem Wert 0. In keinen der beiden kommt er. Der Befehl nimmt nur
  genau den gültigen Schlüssel der Werkstatt an, in seiner einzigen Schreibweise; beliebigen Text
  legt der Kern so nicht ab, auch nicht um den Schlüssel herum. Eine Minute danach leert er die
  Zwischenablage, wenn der Schlüssel noch darin steht, gleich ob das Fenster vorn ist, und beim
  Beenden ebenso. Hält ein anderes Programm sie gerade offen, versucht er es fünf Minuten lang
  wieder; vergessen ist der Schlüssel erst, wenn sie geleert ist. Was ein anderes Programm
  inzwischen kopiert hat, bleibt, und lesen muss er es dafür nicht: Er vergleicht die Nummer der
  Zwischenablage und eine eigene Marke mit einer Zufallszahl je Kopieren. Unter macOS und Linux
  kopiert die Oberfläche und leert die Zwischenablage eine Minute danach, wenn er noch darin steht;
  lehnt die Web-Engine das ab, versucht sie es weiter, spätestens beim nächsten Klick oder Tastendruck;
  darf sie nicht nachsehen, leert sie sie ohne Nachsehen. Beides, sobald das Fenster vorn ist. Was
  bleibt, steht in 13.
- **Bilder bringt der Betreiber mit; Publisher erzeugt keine** (UMBAU E23). Auf die Website geht
  die hochgeladene Datei, aus der nur Metadaten entfernt sind (`src/medien/metadaten.rs`): kein
  EXIF (Aufnahmeort, Kamera, Seriennummer, Vorschaubild), kein XMP, kein IPTC, keine Kommentare,
  keine Textchunks, nichts hinter dem Bildende. Die Bilddaten bleiben Byte für Byte; Farbprofil
  und Ausrichtung (als EXIF mit genau diesem einen Eintrag) bleiben. Neu kodiert, verkleinert,
  zugeschnitten oder in weiteren Größen berechnet wird nichts, auch nicht Logo, Favicon und
  Ordnerbilder; das ausgelieferte Programm enthält keinen Bilddekoder und keinen Bildkodierer
  (`image` ist nur für Tests da; Tauri liest beim Bauen allein das Symbol des Programms).
  Abgelehnt wird ein Bild über 15 MB, 12 000 Pixel je Seite oder 25 Megapixel (aus dem Kopf
  gelesen, ohne zu dekodieren, bei Animationen für jedes Einzelbild), eines, das sich nicht
  sicher zerlegen lässt, und eines mit `<?php` in jeder Schreibweise oder mit irgendeinem `<?`
  außerhalb der gepackten Bilddaten (Farbprofil, Paletten, Tabellen, Erweiterungen). Ausgenommen
  ist dort nur eine XML-Deklaration (`<?xml`, Leerraum, `version`), die PHP nie ausführt. Die
  Warnung nennt das Bild und sagt, was zu tun ist. JPEG, PNG, WebP und
  GIF behalten ihr Format, Animationen bleiben Animationen. Die Vorschau des Entwurfs zeigt
  dieselbe Datei wie die Website. SVG gilt nicht als Bild. Was bleibt, steht in 13 (A9).
- **Geheimnisse nur im Schlüsselbund** des Betriebssystems (Anmeldeinformationsverwaltung unter
  Windows, Schlüsselbund unter macOS, Secret Service unter Linux), nie in Dateien, Protokollen oder
  Meldungen. Unter Windows legt die Werkstatt jeden Eintrag nur für diesen Rechner an
  (`CRED_PERSIST_LOCAL_MACHINE`), nie mit dem Profil wandernd (`ENTERPRISE`, die Vorgabe des
  Windows-Speichers von `keyring`); einen älteren Eintrag schreibt sie beim Lesen so um (`src/schluesselbund.rs`).
  Kopien von Wiederherstellungsschlüssel und Passwörtern im Arbeitsspeicher stehen in `Zeroizing`
  und werden nach Gebrauch überschrieben.
- **Daten auf der Platte:** je Website ein Ordner im Benutzerprofil. Unter macOS und Linux nur für
  den Benutzer: die Wurzel, `websites/` und jeder Ordner einer Website 0700, Datenbank (samt `-wal`
  und `-shm`) und Originale der Bibliothek 0600 (`src/rechte.rs`); unter Windows schützt das Profil.
  Die Werkstatt empfiehlt die Laufwerksverschlüsselung des Systems (BitLocker, FileVault, LUKS).
  Nach dem endgültigen Löschen von Briefen leert sie das WAL der Datenbank
  (`PRAGMA wal_checkpoint(TRUNCATE)`), damit gelöschte Briefe nicht darin stehen bleiben.
- **Ein eigener Ordner für die Daten** (`websites/` und `entfernt/`; UMBAU E20) ist nur in der
  Einrichtung wählbar, solange es weder Website noch Schlüssel gibt; ohne Wahl bleibt es die Wurzel.
  Der Kern prüft ihn, bevor er etwas in `werkstatt.json` schreibt (`werkstatt::datenordner_pruefen`):
  ein vollständiger Pfad ohne „.“ und „..“, kein ganzes Laufwerk, keine Verknüpfung, nicht in der
  Wurzel und nicht über ihr, leer oder schon ein Ordner für die Daten, beschreibbar (Probedatei).
  Einen fehlenden Ordner legt er an (seine Eltern nicht) und entfernt ihn wieder, wenn eine spätere
  Prüfung scheitert. Abgelehnt werden Ordner, die ein Cloud-Dienst abgleicht (OneDrive, auch über
  die Umgebungsvariablen `OneDrive`, `OneDriveConsumer` und `OneDriveCommercial`, Dropbox, Google
  Drive, iCloud Drive, Nextcloud, ownCloud, pCloud an ihren üblichen Ordnernamen), und unter Windows
  Netzlaufwerke: UNC-Pfade und verbundene Laufwerke der Art `DRIVE_REMOTE` (`GetDriveTypeW`,
  `src/system.rs`). Dort verträgt die geöffnete Datenbank weder Abgleich noch Abbrüche, und die
  Daten blieben nicht auf diesem Rechner. Der Ordner bekommt Rechte nur für den eigenen Benutzer
  (`rechte::gewaehlter_ordner`): unter macOS und Linux 0700, unter Windows eine geschützte
  Zugriffsliste nur für den eigenen Benutzer, SYSTEM und die Administratoren, vererbt an alles darin
  (`system::ordner_nur_fuer_mich`), wie im Profil. Außerhalb des Profils erbte er sonst die Rechte
  seines Laufwerks, und andere Benutzer des Rechners könnten mitlesen. Nimmt das Laufwerk keine
  Rechte an (FAT, exFAT), lehnt der Kern den Ordner ab. Darin hält die Werkstatt eine eigene Sperre
  `werkstatt.sperre`, solange sie läuft: Ein zweites Publisher mit anderer Wurzel bekommt den Ordner
  nicht (409 `datenordner_belegt`), zwei Prozesse öffnen nie dieselbe Datenbank. Fehlt der Ordner
  beim Start, legt die Werkstatt ihn nicht neu an und öffnet keine Website; die Liste nennt den
  fehlenden Ordner.
- **Reste nach einem Absturz** räumt der nächste Start weg, sobald er die Sperre der Werkstatt hält:
  Arbeitsordner des Wiederherstellens (`websites/.wiederherstellen-<32 hex>`) und, im Ordner jeder
  Website, des Zurücksetzens (`.zuruecksetzen-<32 hex>`), alte Stände (`.alt-<12 hex>-…`) und die
  Arbeitsdatei der Notfallsicherung (`.notfall`). Nur genau diese Namen, und Verknüpfungen entfernt
  er nur selbst, nie ihr Ziel (`werkstatt::reste_aufraeumen`).
- **Testhaken** (fremder Paketschlüssel und Testnetz der Updates, Ablauf und Größengrenze beim
  Wiederherstellen vom Webspace) gibt es nur in Bauten mit `debug_assertions`; das ausgelieferte Programm kennt sie nicht.
- **Protokoll** (`src/protokoll.rs`): Veröffentlichen, Abgleich, Abholen, Schlüsselwechsel und
  Wiederherstellen stehen in einem lokalen Protokoll als Kette: Jeder Eintrag trägt SHA-256 über
  seine Felder und den Hash seines Vorgängers. Die Kette beweist nur, dass sie in sich stimmt; wer
  die Datenbank schreiben kann, könnte sie neu rechnen, kürzen oder die Datenbank durch eine ältere
  ersetzen. Deshalb hält die Werkstatt einen **Anker** außerhalb der Datenbank fest: Nummer und Hash
  eines Eintrags im Schlüsselbund (`<website>/protokoll-anker`), vorgerückt bei jeder Prüfung mit
  heiler Kette und vor jeder Sicherung (die ihn auch ins Manifest schreibt). Passt die Datenbank
  nicht mehr zum Anker, sagen Prüfung und Diagnose rot, dass das Protokoll außerhalb von Publisher
  geändert oder die Datenbank ersetzt wurde. Was nach dem letzten Anker dazukam, schützt nur die
  Kette. Der Anker hält auch den **Anfang** der Kette fest (`anfang`: Nummer und Hash des letzten
  Eintrags, den die Aufbewahrung gelöscht hat). Nur die Aufbewahrung rückt ihn vor, und zwar bevor
  sie löscht; ist der Anker nicht lesbar, löscht sie nichts. Einen Anker, den die Aufbewahrung
  (400 Tage) schon vom Anfang entfernt hat, nennt die Prüfung veraltet, nicht falsch; liegt der
  Anfang in der Datenbank hinter dem im Anker oder passt sein Hash nicht, ist die Kette vorn
  gekürzt worden, und die Prüfung sagt falsch.

## 11 Schlüssel und Sicherungen

| Schlüssel | Zweck | Liegt | In der Sicherung |
|---|---|---|---|
| Wiederherstellungsschlüssel (age, X25519) | Sicherungen öffnen | nur beim Betreiber (Papier, Passwortmanager); die Werkstatt kennt nur den öffentlichen Teil | nein |
| Briefkastenschlüssel (X25519) | Nachrichten entschlüsseln; aus ihm abgeleitet der Schlüssel, der die Probe unterschreibt (Ed25519, 7.6) | Schlüsselbund, frühere bis mit dem neuen etwas ankam und der Eingang leer ist (7.5); öffentliche Teile in `briefkasten.php` | ja |
| Standschlüssel (Ed25519) | `stand.json` signieren | Schlüsselbund | ja |
| Schlüssel verschlüsselter Inhalte (Salz und AES-Schlüssel aus PBKDF2) | Beiträge und Seiten verschlüsseln | Schlüsselbund, je Inhalt; das Passwort selbst nirgends | ja |
| SSH-Schlüssel (Ed25519) oder SFTP-Passwort | hochladen, abholen | Schlüsselbund; öffentlicher Teil beim Hoster | ja |
| API-Token für Cloudflare Pages (statt SFTP, 6.6) | übertragen | Schlüsselbund, Konto `cloudflare-token`; angelegt und widerrufen wird es bei Cloudflare | ja |
| Schlüssel zum Signieren der Sicherungen (Ed25519) | Sicherungen signieren und prüfen | aus dem Wiederherstellungsschlüssel abgeleitet (HKDF-SHA256, eigener Zweck); Schlüsselbund, je Empfänger ein Konto, für alle Websites; öffentlicher Teil im Manifest jeder Sicherung | nein |
| Anker des Protokolls (kein Geheimnis) | das Protokoll gegen Neuschreiben absichern (10) | Schlüsselbund | ja |
| Paketschlüssel (Ed25519) | das Manifest der Updates signieren (`werkstatt.json.sig`, 12) | privat nur als Secret `PAKET_SIGNATURSCHLUESSEL` in der GitHub-Umgebung `release`, die nur `main` erlaubt; öffentlich im Programm (`vertrauen/paketschluessel.pub`) | nein |
| Passwort der Update-Quelle (wahlweise) | HTTP-Anmeldung an der Quelle der Updates | Schlüsselbund, Konto `<werkstatt-id>/updates-passwort` | nein |
| Passwort für die ganze Website (wahlweise) | HTTP-Anmeldung | `.htpasswd` als bcrypt-Hash | nein |

- **Wiederherstellungsschlüssel:** in Schritt 2 der Einrichtung einmal gezeigt, mit Druckansicht. Ohne ihn
  lässt sich keine Sicherung öffnen. Das ist gewollt.
- **Lokale Sicherungen** (`docs/SICHERUNG.md`): täglich oder wöchentlich nach Ablauf des Rhythmus,
  solange die Werkstatt läuft, und vor riskanten Schritten (Zurücksetzen; eine neue Fassung stellt
  die Datenbank um), verschlüsselt mit age und signiert mit Ed25519. Format 4 trägt die Einträge der
  Website aus dem Schlüsselbund, die die Datenbank nennt (in der Tabelle „ja“), in
  `schluessel.json`; nie den Wiederherstellungsschlüssel und nie den Schlüssel zum Signieren. Am
  Ende stehen `manifest.json` mit einem Inhaltsverzeichnis (Zahl, Größe und SHA-256 aller Einträge
  davor) und `manifest.json.sig` (64 Bytes). Ohne Schlüssel zum Signieren im Schlüsselbund entsteht
  keine Sicherung (`signatur_fehlt`, Diagnose rot). Ziel ist ein selbst gewählter Ordner für alle Websites (externe
  Platte, Cloud-Ordner): ein vollständiger Pfad außerhalb der Werkstatt, keine Verknüpfung,
  beschreibbar (Probe beim Wählen). Ohne Wahl liegen sie im Ordner der Website, und die Diagnose
  sagt gelb. Es bleiben die letzten zehn, je Kalendermonat der letzten zwölf die neueste und drei
  vor riskanten Schritten.
- **Den Dialog des Systems** zum Wählen eines Ordners oder einer Sicherungsdatei öffnet der Kern über
  die Hülle (`src/huelle.rs`, Crate `rfd`); die Seite im Fenster hat dafür kein Recht (10).
- **Zurücksetzen und Wiederherstellen** nehmen den Wiederherstellungsschlüssel nur in den
  Arbeitsspeicher (`Zeroizing`, nach Gebrauch überschrieben), nie in eine Datei, ein Protokoll oder
  eine Antwort; das Feld der Oberfläche ist ein Passwortfeld ohne Autovervollständigen und wird nach
  dem Senden geleert. Zuerst vergleicht die Werkstatt den Fingerabdruck; ein falscher Schlüssel ändert
  nichts. Vor dem Zurücksetzen sichert sie den jetzigen Stand. Ausgepackt wird nur, was eine
  Sicherung enthalten darf (`schluessel.json` bis 1 MiB mit bekannten Namen, `datenbank.sqlite`,
  `daten/…`, dann `manifest.json` bis 1 MiB und `manifest.json.sig`, danach nichts), ohne
  Verknüpfungen und ohne Pfade nach außen, in einen Arbeitsordner, höchstens das 64-Fache der Datei
  (mindestens 1 GiB) und ein Eintrag je 512 Bytes (mindestens 100 000). Dann prüft sie die Signatur
  streng (`verify_strict`) mit dem aus dem eingegebenen Schlüssel abgeleiteten Schlüssel, jeden
  Eintrag gegen das Inhaltsverzeichnis und die Datenbank mit `PRAGMA quick_check`. Kennung und
  Zeitpunkt aus dem signierten Manifest müssen zur gewählten Zeile der Liste beziehungsweise zum
  Namen der Notfallsicherung passen; so ist der gezeigte Zeitpunkt der signierte. Ersetzt wird erst
  danach, mit Rückweg. Es gelten nur die Schlüssel der Sicherung: Eigene Einträge der Website, die
  sie nicht enthält, entfernt die Werkstatt, auch einen neueren Briefkastenschlüssel; ein Eintrag,
  der schon beim Sichern fehlte (`schluessel_fehlen`), bleibt, außer SSH-Schlüssel, Passwort für
  SFTP und API-Token, die zu einem anderen Host oder Konto gehören könnten. Format 1 bis 3 (ohne Signatur) und Sicherungen
  aus einer neueren Fassung werden abgelehnt.
- **Notfallsicherung** (`schaufenster::notfall`): nach einem gelungenen Hochladen, höchstens einmal
  in 24 Stunden, und auf Knopfdruck. Sie entsteht auf dem Rechner im Format 4 (Art `notfall`) und
  verlässt ihn nur verschlüsselt für den Wiederherstellungsschlüssel: die Datenbank (`VACUUM INTO`),
  die Schlüssel aus der Tabelle (ohne Wiederherstellungsschlüssel), die Dateien der Website und,
  wenn nicht abgeschaltet, die Originale der Bibliothek; nie die Ausgabe. Signiert ist sie wie jede
  Sicherung; die Zeit in ihrem Namen ist die aus dem Manifest. Sie geht unter einem
  vorläufigen Namen nach `publisher/sicherung/` und wird erst danach umbenannt (Ordner 0700, Datei
  0600); die letzten drei bleiben. Im Web-Ordner nur mit bestätigter Sperre (6.1). Die Arbeitsdatei
  auf dem Rechner verschwindet nach jedem Lauf. Der Hoster sieht Größe und Zeitpunkt, nie den Inhalt,
  und kann sie nicht fälschen.
- **Wiederherstellen vom Webspace** (`werkstatt::vom_webspace`): Neue Werkstatt oder „Neue Website“,
  „Vom Webspace …“: Rechner, Port und Benutzer, den gezeigten Fingerabdruck bestätigen, anmelden
  (mit dem Passwort trägt die Werkstatt einen neuen SSH-Schlüssel ein wie in 8, oder der Betreiber
  trägt ihn selbst ein), Web-Ordner (die Suche nimmt den ersten der üblichen Ordner mit einem
  `publisher/` innen oder daneben, ohne Probedatei; oder der Betreiber wählt ihn), Notfallsicherung
  wählen, Wiederherstellungsschlüssel. Der Vorgang lebt nur im Arbeitsspeicher, höchstens 30 Minuten ab
  Beginn und höchstens einer; Passwort, neuer SSH-Schlüssel und Wiederherstellungsschlüssel stehen
  nur als `Zeroizing` darin, nie in einer Antwort, einer Datei oder einem Protokoll, und verfallen
  mit ihm (auch beim Schließen des Fensters). Ohne bestätigten Host-Schlüssel keine Anmeldung.
  `publisher/` gilt nur mit gültigem Merkzeichen und ohne Verknüpfung; geladen wird nur ein Name aus
  der Liste mit dem Muster der Notfallsicherungen, höchstens 16 GiB, in eine neu angelegte Datei
  (`create_new`), ohne einer Verknüpfung zu folgen. Die Sicherung muss zur UUID im Merkzeichen und
  zu ihrem Namen passen (Zeitpunkt, Anfang der Kennung). Danach entsteht die Website wie aus einer Datei; die eben gelungene Anmeldung ersetzt die
  gesicherte. Als Web-Ordner gilt der aus der Sicherung, wenn ihr `publisher/` der gefundene ist:
  Die Suche allein träfe neben `public_html` auch den Ordner einer weiteren Domain, und ein später
  gewählter richtiger Ordner hielte die eigene Website dann für fremd.
- **Aus einer Datei** („Aus einer Sicherung …“): eine neue Website mit UUID und Schlüsseln der
  gesicherten; gibt es sie schon, lehnt die Werkstatt ab. Dabei legt sie den Schlüssel zum Signieren
  ab, auch in einer eben eingerichteten Werkstatt. Richtet eine Wiederherstellung (aus einer Datei
  oder vom Webspace) die Werkstatt erst ein, braucht sie wie die Einrichtung vorher die Zustimmung
  aus Schritt 1 zum geltenden Stand der Rechtstexte; sonst antwortet der Kern mit 409
  `zustimmung_fehlt`, bevor er etwas lädt oder auspackt. Mit `age -d -i schluessel.txt` lässt sich
  jede Sicherung auch ohne Publisher öffnen, auch eine Notfallsicherung.

## 12 Updates und Lieferkette

- **Updates der Werkstatt** (`docs/UPDATES.md`) nur mit gültiger Signatur und nie auf eine ältere
  Fassung. Ab Werk kommen sie von den Releases dieses Repositorys auf GitHub, wahlweise von einer eigenen
  Quelle (HTTPS, auch mit Anmeldung). Publisher sucht von selbst, bis man es ausschaltet, und erst nach der
  Zustimmung zu den Rechtstexten; geladen und installiert wird nur auf Knopfdruck.
- **Erst die Signatur, dann der Inhalt:** Die Werkstatt holt `werkstatt.json.sig` (genau 64 Bytes)
  und `werkstatt.json` (höchstens 64 KiB; mehr liest sie nicht), prüft Ed25519 streng
  (`verify_strict`) gegen den eingebauten Paketschlüssel und liest JSON erst danach. Nur eine nach
  SemVer neuere Fassung gilt; ein altes, gültig signiertes Manifest bringt Publisher nicht zurück.
  Keine Weiterleitung auf einen anderen Rechner oder ohne HTTPS; nur von GitHub aus sind dessen zwei
  Download-Server erlaubt. Kein Proxy, keine Cookies, Fristen für jeden Schritt. Keine Umgebungsvariable und kein Befehl schaltet auf einen anderen Schlüssel
  um; den Testschlüssel geben nur Tests ausdrücklich.
- **Pakete** lädt die Werkstatt nur auf Knopfdruck, höchstens so groß wie das Manifest sagt, mit
  SHA-256 beim Schreiben; eine abweichende Datei ist sofort gelöscht. `updates.json` merkt sich
  dazu die Bytes des Manifests und seine Signatur. Vor dem Installieren prüft die Werkstatt die
  Signatur erneut (`verify_strict`) und nimmt Fassung, Dateiname, Größe und SHA-256 nur aus diesem
  geprüften Manifest, nie aus den übrigen Feldern von `updates.json`; ein nach einem Neustart
  untergeschobenes `updates.json` installiert nichts. Unter Windows öffnet sie die Datei dabei so,
  dass niemand sie schreiben, umbenennen oder löschen kann (nur Lesen geteilt, ohne einer
  Verknüpfung zu folgen), rechnet SHA-256 über diesen Handle und hält ihn, bis das
  Installationsprogramm gestartet ist. Sie startet nur die Datei, die sie selbst geprüft hat; den
  Pfad nennt nie die Oberfläche. Verlangt das Installationsprogramm Rechte des Systems, fragt
  PowerShell aus dem Ordner `System32`, wie Windows selbst ihn nennt (`GetSystemDirectoryW`), nicht
  wie die Umgebungsvariable `SystemRoot` ihn nennt. Unter macOS installiert der Betreiber selbst. Das Passwort der
  Quelle steht in keiner Antwort und keiner Datei.
- **Rechte des Systems unter Linux** bekommt Publisher nie. Zum Installieren ruft es über `pkexec` das
  installierte Programm auf (`/usr/bin/publisher --update-einspielen`, `src/updates/linux.rs`); Linux fragt
  jedes Mal nach dem Passwort eines Verwalters, und Publisher sieht es nicht. Der Aufruf prüft alles selbst
  noch einmal: Signatur mit dem eingebauten Schlüssel, nur eine neuere Fassung, Größe und SHA-256, während er
  das Paket in einen Ordner schreibt, den nur das System ändern kann. Er nimmt keinen Pfad und keine Adresse
  an und öffnet weder Fenster noch Netz; ins Netz geht nur die Paketverwaltung zu ihren eigenen Quellen. Wer
  ihn missbraucht, erreicht höchstens eine echte, neuere Fassung von Publisher.
- **Veröffentlichen** (`.github/workflows/veroeffentlichen.yml`): GitHub baut und signiert nur einen Stand von
  `main`, für den alle Prüfungen grün sind. Den Paketschlüssel bekommen nur die zwei Jobs in der Umgebung
  `release`; dort läuft kein Programm aus dem Bau. Öffentlich wird ein Release erst, wenn die von GitHub
  zurückgeholten Dateien unverändert und gültig signiert sind.
- **Installationsbefehle** (`installieren.ps1`, `installieren.sh`, docs/INSTALLATION.md): Sie holen das
  neueste Release von GitHub, prüfen Ed25519 über `werkstatt.json` mit dem Paketschlüssel, der im Skript
  steht, und lesen den Inhalt erst danach. Das Paket muss seinen SHA-256 aus dem Manifest haben, bevor es
  Rechte des Systems bekommt; unter Windows hält das Skript die geprüfte Datei bis zum Ende der
  Installation gegen Schreiben und Löschen gesperrt. Windows PowerShell kennt Ed25519 nicht; das Skript
  rechnet die Prüfung deshalb selbst (nur Prüfen, mit öffentlichen Werten, gegen OpenSSL verglichen).
  Grenze: Wer das Repository selbst verändern kann, kann auch das Skript ändern. Davor schützen nur HTTPS,
  der geschützte Zweig `main` und das GitHub-Konto des Betreibers. Ein altes, gültig signiertes Release
  erkennen die Skripte nicht. Was sie ablehnen müssen, prüft `werkzeuge/installationsprobe.py`.
- **Der Briefkasten** wird mit jedem Veröffentlichen erneuert. Es gibt keinen Weg, auf dem sich Code
  auf dem Server selbst ändert.
- **Abhängigkeiten:** wenige, nur mit freizügigen Lizenzen (`AGENTS.md`, Regel 9), `Cargo.lock` im
  Repository, `cargo deny` (Lücken, Lizenzen, Verbote, Quellen) bei jeder Prüfung.
- **`unsafe`-Code** steht nur in `src/system.rs`: die Aufrufe von Windows, etwa für die Zwischenablage
  und den Ordner `System32` (Entscheidung des Betreibers vom 7. Dezember 2026), und seit dem
  26. Dezember 2026 der Aufruf, mit dem WebView2 einen Text als PDF schreibt (`PrintToPdf`). Sonst lehnt der
  Übersetzer ihn ab, im Kern über `[lints.rust]` in `Cargo.toml` (auch Prüfserver und Tests), in
  der Hülle mit `#![forbid(unsafe_code)]`.
- **Releases** baut nur die CI aus dem geschützten `main`, mit Prüfsummen. Später kommen
  reproduzierbare Bauten und eine Stückliste (SBOM) dazu.

## 13 Grenzen

- **Schadsoftware auf dem Rechner (A6)** kann alles, was der Betreiber kann: veröffentlichen,
  Nachrichten lesen. Dagegen hilft nur ein sauberer Rechner. Publisher grenzt den Schaden ein:
  SFTP-Zugang nur für den Web-Ordner, Schlüssel im Schlüsselbund statt in Dateien.
- **Der Hoster (A4)** kann ausgelieferte Seiten verändern. Der Abgleich bemerkt das, verhindert es
  aber nicht, und er sieht nur die Antwort an die Werkstatt: Wer nur manchen Besuchern anderes
  ausliefert oder ein Bild ändert, das in diesem Lauf nicht in der Stichprobe ist, fällt erst später
  oder gar nicht auf. Zwischen Prüfen und Verschieben kann sich auf dem Server etwas ändern; der
  nächste Abgleich findet es. Der Hoster sieht Zeitpunkt und ungefähre Größe (auf 1 KiB gerundet) eingehender
  Nachrichten, nie ihren Inhalt.
- **Die Prüfung sieht aus wie ein Besucher, ist aber keiner (6.4).** Kennung und Köpfe gleichen
  Chrome; unterscheiden kann ein Server sie trotzdem: an der Adresse des Rechners der Werkstatt, am
  Fingerabdruck von TLS (rustls statt Chrome), an HTTP/1.1 statt HTTP/2, an der Reihenfolge der
  Köpfe, an `Accept-Encoding` ohne `br` und `zstd` und daran, dass sie weder Bilder noch Skripte
  einer Seite nachlädt, keine Cookies hat und kein JavaScript ausführt. Wer nur der Werkstatt die
  echte Seite zeigt, fällt so nicht auf; das deckt sich mit der Grenze des Abgleichs oben.
- **`.well-known/` (9):** Ein Beweis der Zertifikatsprüfung (`acme-challenge/<token>`) und
  `security.txt` bleiben liegen und sind von außen lesbar; ihren Inhalt prüft die Werkstatt nicht.
  Ein Hoster, der Zertifikate anders bestätigt (etwa über `pki-validation/`), findet seine Datei
  in der Quarantäne; die Bestätigung geht dann über DNS.
- **Hinter einem Zwischenserver des Hosters** sieht der Briefkasten womöglich für alle Besucher
  dieselbe Adresse; dann greift die Bremse je Absender zu früh. Die Probe erkennt das an einer
  privaten Adresse oder an Köpfen eines Zwischenservers und sagt es (7.6). Ein CDN mit öffentlicher
  Adresse, das keine Köpfe weitergibt, bleibt unerkannt.
- **Die Tagesgrenze trifft alle Besucher.** Wer an einem Tag 200 Nachrichten schickt (aus vielen
  Adressen, je 5 in der Stunde), schaltet das Formular bis Mitternacht (UTC) ab. Die Werkstatt
  zeigt den Tag, und die Probe bleibt davon unberührt; verhindern lässt es sich ohne fremden Dienst
  nicht.
- **Die Liste des Eingangs** liest die Werkstatt beim Abholen ganz; erst danach greift die Grenze
  je Lauf. Mehr als 2 000 Briefe legt der Briefkasten nicht ab; mehr Dateien legt nur, wer SFTP hat.
- **`publisher/` im Web-Ordner hinter dem Passwort der ganzen Website:** 401 bestätigt die Sperre
  nicht (6.1), also gibt es dort kein Kontaktformular, wie auch keine Notfallsicherung.
- **Verschlüsselte Beiträge** sind nur so stark wie ihr Passwort: Wer die Seite lädt, kann Passwörter
  ohne Grenze durchprobieren. Die Werkstatt verlangt deshalb mindestens 12 Zeichen und schlägt
  Passphrasen vor: vier sprechbare Silbenwörter wie `bamot-kezur-dipas-funek` aus
  `crypto.getRandomValues`, rund 63 Bit Zufall; dazu kostet jeder Versuch 600 000 Runden PBKDF2.
  Der Vorschlag steht einmal lesbar im Fenster und nirgends sonst. Offen bleibt, was um den Inhalt herum steht: Adresse, Titel,
  Datum, Kategorien, die Kurzbeschreibung nur mit `kurzZeigen`, die ungefähre Größe
  des Inhalts und der Bilder (`medien/<sha>.bin`) und die Anbieter seiner Einbettungen in der
  Richtlinie der Seite (`frame-src`). Wer das Passwort einmal kannte, behält mit einer alten Kopie
  der Seite den alten Inhalt; ein neues Passwort schützt nur, was danach erscheint. Der IV folgt
  aus dem Inhalt: Gleicher Inhalt gibt dieselben Bytes, so dass man an zwei Fassungen der Seite
  sieht, ob er sich geändert hat (nie, wie). Nach dem Öffnen liegt der Schlüssel bis zum Schließen
  des Tabs im `sessionStorage` des Besuchers, damit ein Wechsel innerhalb der Website nicht erneut
  fragt; wer an diesen Browser kommt, kommt auch an den Inhalt.
- **Der Ordner für die Daten (10)** gilt als Cloud-Ordner nur an den üblichen Namen der Dienste
  und, für OneDrive, an den Umgebungsvariablen von Windows. Ein anders benannter Ordner, den ein
  Dienst abgleicht, fällt nicht auf. Netzlaufwerke erkennt Publisher nur unter Windows; unter macOS
  und Linux sieht ein eingehängtes Netzlaufwerk aus wie ein lokaler Ordner.
- **Erreichbarkeit** hängt am Hoster. Gegen Überlastungsangriffe (DDoS) schützt Publisher nicht;
  statische Seiten halten aber weit mehr Last aus als ein PHP-CMS.
- **Ohne JavaScript kein Kontaktformular,** weil die Rechenaufgabe im Browser läuft. Die Seite zeigt
  dann die Adresse aus dem Impressum.
- **Bilder sind die Dateien des Betreibers** ohne Metadaten (10). Die gepackten Bilddaten gehen
  unverändert hinaus. Wer eine Datei gezielt so baut, dass sie zugleich Bild und Skript ist, kann
  darin Code unterbringen: `<?php` lehnt Publisher überall ab, jedes andere `<?` (die Kurzform,
  die PHP mit `short_open_tag` öffnet, auch `<?=`) nur außerhalb der Bilddaten, denn in den
  Bilddaten stehen diese Bytes zufällig (`<?=` in einem Foto von 5 MB mit etwa 25 %
  Wahrscheinlichkeit). Auch ein großes Farbprofil (etwa ein CMYK-Profil für den Druck) kann `<?`
  zufällig enthalten; ein solches Bild fehlt dann mit Warnung, bis es mit einem anderen Profil
  (sRGB) gespeichert ist. Dagegen hilft die `.htaccess`: Eine Bilddatei endet nie auf `.php`, und in
  `medien/` wird nichts ausgeführt (6.2). Auch ein Neukodieren schlösse das nicht aus: Pixel
  lassen sich so berechnen, dass ein bestimmter Kodierer daraus wieder Code schreibt.
- **Farbprofile bleiben** (10) und können Freitext tragen: Beschreibung, Copyright, manchmal den
  Namen eines Geräts oder einer Person. Publisher prüft darin nur auf `<?`, entfernt aber nichts.
- **Die Sperre der Skripte** (`<FilesMatch>` in `.htaccess`, 6.2) prüft nur die letzte Endung. Ein
  Apache, der `.php` per `AddHandler` an PHP gibt, führte auch `x.php.jpg` aus. Publisher legt
  solche Namen nie an (Prüfsumme und feste Endung), und der Abgleich verschiebt fremde Dateien in
  die Quarantäne (9); dazwischen bleibt ein Fenster bis zum nächsten Abgleich.
- **Geöffnete geschützte Inhalte:** Nach dem richtigen Passwort liegt der abgeleitete Schlüssel `K`
  bis zum Schließen des Tabs im `sessionStorage` der Website (`themes/entschluesseln.js`), damit
  ein Neuladen nicht erneut fragt. Jedes Skript dieser Herkunft könnte ihn lesen; die Richtlinie
  lässt nur die Skripte aus `theme/` zu (6.3). Mit `K` öffnet sich nur dieser eine Inhalt, auch in
  einer alten Kopie.
- **Der IV verschlüsselter Inhalte ist abgeleitet, nicht zufällig** (`statik::verschluesselung`):
  Gleicher Inhalt mit gleichem Schlüssel gibt dieselben Bytes, damit ein neuer Bau nicht jede
  geschützte Seite neu hochlädt. Wer zwei Stände der Website vergleicht, sieht deshalb, ob sich ein
  geschützter Inhalt geändert hat, und an `medien/<sha>.bin`, ob seine Bilder gleich blieben.
  Dasselbe Bild in einem Inhalt ist genau eine `.bin`-Datei, auch wenn es mehrmals vorkommt. Jeder
  geschützte Inhalt hat ein eigenes Salz und damit einen eigenen Schlüssel; dasselbe Bild in zwei
  geschützten Inhalten gibt zwei verschiedene Dateien.
- **Große Bilder bleiben groß.** Publisher verkleinert nichts; ein Foto mit 24 Megapixeln geht so
  auf die Website, wie es hochgeladen wurde, und Besucher laden es ganz. Wie groß ein Bild sein
  soll, entscheidet der Betreiber (die Hilfe gibt einen Richtwert).
- **`.htaccess` wirkt nur bei Apache und LiteSpeed.** Bei nginx fehlen die Köpfe, die nicht als
  `<meta>` gehen (HSTS, `frame-ancestors`), und das Passwort für die ganze Website.
- **Cloudflare Pages (6.6):** Was Besucher dort bekommen, prüft die Werkstatt nicht nach; sie verlässt
  sich auf die Bestätigung von Cloudflare. Ändern kann eine Veröffentlichung nur Cloudflare selbst
  oder wer Zugang zum Konto hat; beides fällt der Werkstatt nicht auf. Wer das API-Token hat, kann
  alle Projekte dieses Kontos bei Cloudflare Pages ersetzen und löschen, nicht nur diese Website.
  „Cloudflare trennen“ entfernt es vom Rechner, widerrufen lässt es sich nur bei Cloudflare, und
  ältere Sicherungen enthalten es. Der Schlüsseltausch dorthin ist X25519 ohne ML-KEM: Wer den
  Verkehr heute aufzeichnet und später einen Quantenrechner hat, könnte ein dann noch gültiges Token
  lesen; ein Ablaufdatum beim Anlegen hilft dagegen. Der Weg der Dateien (`upload-token`, `assets/…`)
  ist nicht dokumentiert, sondern der von Cloudflares Werkzeug `wrangler`; ändert Cloudflare ihn,
  scheitert die Übertragung mit einem Satz, und Besucher sehen die vorige Fassung. Nach „Cloudflare
  trennen“ bleibt die Website dort stehen, bis der Betreiber sie bei Cloudflare löscht.
- **Das Paket (6.5) und Cloudflare Pages (6.6)** bekommen ihre Köpfe aus `_headers`; die
  Regeln aus 6.2 gibt es dort nicht. Eine Einbettung lässt sich unter `…/einbettung/<block>/` von
  außen direkt aufrufen (der Anbieter lädt dann ohne Klick auf der Website), Verzeichnislisten
  und Skripte führen diese Anbieter ohnehin nicht aus. Ob der Anbieter die Köpfe wirklich setzt,
  prüft die Werkstatt nicht: Sie kennt die Adresse dort nicht.
- **Wer den Wiederherstellungsschlüssel verliert,** kann Sicherungen nicht mehr öffnen. Wer ihn und
  eine Sicherung hat, hat auch die Schlüssel darin (Zugang zum Webspace, Briefkasten).
- **Signierte Sicherungen** kann nur fälschen, wer den Wiederherstellungsschlüssel oder den
  Schlüssel zum Signieren aus dem Schlüsselbund hat. Wer den Ordner für Sicherungen oder den
  Webspace beschreiben kann, kann Sicherungen aber löschen oder nur eine ältere echte liegen lassen;
  ein Umbenennen fällt auf, ein Weglassen nicht. Ein Schlüssel signiert für alle Websites der
  Werkstatt; die Zuordnung zur Website prüft die UUID im signierten Manifest. Die Grenzen gegen
  Packbomben sind großzügig: Bis zum Abbruch kann eine bösartige Datei das 64-Fache ihrer Größe
  (mindestens 1 GiB) im Arbeitsordner belegen; den räumt die Werkstatt danach weg. Lange Namen im
  tar liest das Crate `tar` ganz in den Arbeitsspeicher; das begrenzt nur die Gesamtgrenze.
- **Der Anker des Protokolls** liegt im Schlüsselbund desselben Benutzers. Schadsoftware unter
  diesem Konto (A6) kann Datenbank und Anker zusammen ändern; dann bemerkt die Prüfung nichts. Was
  nach dem letzten Anker geschah, schützt nur die Kette in der Datenbank. Ebenso kann jedes Programm
  des Benutzers die Einträge der Werkstatt im Schlüsselbund lesen; das Schlüsselbund trennt
  Benutzer, nicht Programme.
- **Geheimnisse im Arbeitsspeicher:** Kopien, die die Werkstatt selbst hält, überschreibt sie. Die
  Körper von Anfragen (etwa mit dem Wiederherstellungsschlüssel) liegen vorher in Puffern des
  Webstacks (hyper), die sie nicht überschreiben kann, ebenso die Kopie im Eingabefeld der
  Oberfläche und die Kopie, die Windows für die Zwischenablage hält und beim Leeren freigibt.
- **Updates sind so sicher wie das GitHub-Konto des Betreibers** (seine Entscheidung vom 29. 12. 2026). Wer
  es übernimmt, kann über `main` eine Fassung bauen, signieren und veröffentlichen lassen, und Publisher
  bietet sie an. Davor schützen die Anmeldung in zwei Schritten, der geschützte Zweig `main` und die
  Umgebung `release`. Installiert wird nie ohne Klick.
- **Manifeste der Updates laufen nicht ab.** Ein gültig signiertes Manifest bleibt gültig; eine
  Quelle, die ein älteres ausliefert, hält die Werkstatt auf einer Fassung fest (ohne sie
  zurückzuführen, 12). Ein Ablaufdatum im signierten Manifest ist nicht gebaut.
- **Die Zwischenablage gehört dem System.** Solange der kopierte Wiederherstellungsschlüssel darin
  steht, kann jedes Programm ihn lesen. Unter Windows halten ihn die Formate aus (10) aus dem
  Verlauf und der Cloud heraus und aus jedem Programm, das die Zwischenablage beobachtet und sich an
  diese Absprache hält (wie Passwortmanager); ein Programm, das sie nicht beachtet, kann ihn
  trotzdem mitnehmen. Endet Publisher unerwartet (Absturz, Task-Manager), bleibt er in der
  Zwischenablage. Unter macOS und Linux behält ein Verlauf der Zwischenablage (Programme dafür) den
  Schlüssel; dort leert die Oberfläche nur die Zwischenablage selbst (10), und hat der Betreiber in
  der Minute danach etwas anderes kopiert und darf die Oberfläche nicht nachsehen, ist auch das
  fort. Unter macOS könnte die Hülle den Schlüssel mit `org.nspasteboard.ConcealedType` markieren;
  das ist nicht gebaut. Sicherer als Kopieren ist Drucken oder Abschreiben.
- **Richtlinien für WebView2** in der Registrierung (`Software\Policies\Microsoft\Edge\WebView2`,
  etwa `AdditionalBrowserArguments` oder `BrowserExecutableFolder`) wirken trotz (10). Wer dort
  schreiben kann, hat schon die Rechte des Betreibers oder eines Administrators (A6).
- **Die Grenzen der Hülle** (10) wirken erst, nachdem wry eine Anfrage ganz gelesen hat; eine
  übergroße Anfrage kostet also einmal Speicher. Senden kann sie nur die eigene Oberfläche.

## 14 Prüfungen

| Versprechen oder Maßnahme | Automatischer Test |
|---|---|
| Nichts zu holen | Ein Entwurf mit einem Kennwort (Kanarienvogel) wird angelegt; nach dem Veröffentlichen steht das Kennwort in keiner Datei. Nur erlaubte Dateitypen; keine Datei enthält Schlüsselmaterial (`statik_abnahme::kanarienvogel`). |
| Kein fremder Code | Genau eine `.php`-Datei in der Ausgabe, byte-gleich mit der Vorlage plus eingesetzten Werten. |
| Keine Inline-Skripte und -Stile | Jede erzeugte Seite jeder Fassung der Beispielwebsite wird geparst; kein `<script>` ohne `src`, kein `style=`, kein `on…=`, jeder Verweis führt zu einer Datei des Ordners (`statik::alle_themes_bauen_ohne_warnung`). Dazu besuchen Chromium und WebKit jede Seite hinter den Köpfen der `.htaccess` und melden keinen Verstoß gegen die Richtlinie (`tests/oberflaeche/statik_rundgang.py`). |
| Briefkasten | PHP-Tests mit `php -S`: lehnt `GET`, zu große, fremde, alte, doppelte und zu leichte Anfragen ab, ebenso Honigtopf und Bremse; nimmt gültige an. Der Brief ist nur mit dem privaten Schlüssel lesbar, kein Klartext auf der Platte. Eine Probe ohne gültige Unterschrift (fremder Schlüssel, andere Aufgabe, verändert, leer, ohne Nachweis) oder mit anderem Inhalt als dem festen der Werkstatt bekommt 400 und zählt nichts; eine Probe, die an der Bremse scheitert, lässt sich nicht wiederholen; die Tagesgrenze antwortet `tagesdeckel` mit Marke, eine echte Probe kommt trotzdem durch, ohne zu zählen; ein `GET` räumt alte Salze, Zähler, Absender und Marken weg; der Absender heißt `<Stunde>-<4 hex>`, IPv6 zählt als /56; Köpfe eines Zwischenservers stehen in der Probe; unsichtbare und Richtungszeichen fallen aus Name, Betreff und Nachricht, in E-Mail und `seite` (auch C1) führen sie zur Ablehnung; eine Verknüpfung im Eingang zählt nicht (`briefkasten/tests/pruefen.php`). Rust liest dieselben Zeichenklassen aus der Vorlage (`abholen::tests::unsichtbare_zeichen_wie_im_briefkasten`), Namen mit Zeichen aus mehreren Bytes lassen das Abholen nicht abstürzen (`abholen::tests::namen_mit_zeichen_aus_mehreren_bytes`), die Grenzen je Lauf (`abholen::tests::auswahl_mit_grenzen`), die Unterschrift der Probe (`briefkasten::tests::probe_unterschrieben`), ihr fester Inhalt wie in der Vorlage (`probe::tests::probe_felder_wie_im_briefkasten`). Browser und Rust lösen die Rechenaufgabe gleich (`briefkasten/tests/rechenaufgabe.test.mjs`, `probe::tests`). Die gefüllte Vorlage besteht `php -l`, PHP liest dieselben Werte wie Rust, auch mit Anführungszeichen und Rückstrich (`briefkasten::werte_mit_anfuehrungszeichen_und_rueckstrich`). |
| Ende zu Ende | Eingebauter SFTP-Server und `php -S` auf demselben Ordner: hochladen, Probe bestanden, Formular auf der Seite; ein Besucher schreibt, die Werkstatt holt ab, der Brief steht in der Werkstatt und nicht mehr auf dem Server; kaputte Briefe landen in der Quarantäne; ein Brief für den alten Schlüssel kommt nach dem Wechsel noch an, danach verlässt der alte Schlüssel den Schlüsselbund (`abholen::probe_abholen_lesen_und_schluessel_wechseln`). Führt der Server PHP nicht aus, verschwindet `briefkasten.php` wieder (`abholen::ohne_php_bleibt_das_formular_aus`). Fremde Proben zählen nicht, die Tagesgrenze kommt als Tag in die Werkstatt, die Werkstatt räumt `bremse/` auf (`abholen::tagesgrenze_fremde_probe_und_aufraeumen`). Zu große Dateien, Verknüpfungen und Ordner mit Briefnamen, ein Name mit Richtungszeichen und eine Probe ohne Unterschrift kommen in die Quarantäne, gleiche Namen überschreiben dort nichts, bei voller Quarantäne werden sie gelöscht (`abholen::fremdes_im_eingang_und_volle_quarantaene`). `publisher/` im Web-Ordner: `briefkasten.php` erst nach bestätigter Sperre, 200 nimmt sie zurück (`abholen::innen_erst_mit_bestaetigter_sperre`). Eine Probe, die eine ältere `briefkasten.php` mit dem alten Schlüssel annahm, besteht nicht, und der alte Schlüssel bleibt, bis mit dem neuen etwas ankam (`abholen::alter_schluessel_bleibt_bis_der_neue_ankommt`). Dazu das Formular im Browser (Playwright). |
| Abgleich | Eingebauter SFTP-Server und Webserver der Tests: Seite bei gleicher Größe verändern, `shell.php`, einen Ordner, eine Verknüpfung nach außen und ein Skript in einem Ordner der Website hinzufügen, eine Seite löschen, `stand.json` fälschen: Alles wird erkannt; Fremdes landet unverändert in der Quarantäne, der Rest wird repariert und noch einmal geprüft, geschrieben wird nur in den beiden Wurzeln (`abgleich::erkennt_alles_fremdes_in_die_quarantaene_der_rest_repariert`). Ein alter, gültig signierter `stand.json` wird ersetzt; eine Antwort, die der Webserver verändert, ist rot und bleibt unrepariert (`abgleich::alte_stand_json_und_was_der_webserver_einschleust`). Ohne Reparatur nur ein Bericht, „Jetzt reparieren“ holt sie nach (`abgleich::ohne_reparatur_nur_ein_bericht_und_jetzt_reparieren`). Ohne HTTPS gelb; Quarantäne löschen nur mit Namen der Werkstatt und ohne Verknüpfungen zu folgen (`abgleich::ohne_https_gelb_quarantaene_lesen_und_loeschen_und_die_hintergrundrunde`). Dasselbe gegen Apache und OpenSSH im Container über eine zweite SFTP-Anmeldung, mit einer echten Verknüpfung nach außen, der weder Abgleich noch Löschen der Quarantäne folgen, und einem Skript, das Apache in die Startseite schiebt (`webspace_apache`, Einrichtung `normal`). Über die Oberfläche im Kernablauf (`tests/oberflaeche/briefkasten_echt.py`). In `.well-known/` bleiben nur `acme-challenge/<token>` und `security.txt`; eine eigene `.htaccess`, eine Seite, ein Skript, ein anderer Ordner und `.well-known` als Datei oder Verknüpfung landen in der Quarantäne, im Abgleich wie beim Einrichten (`abgleich::in_well_known_bleibt_nur_was_hoster_brauchen`, `webspace::in_well_known_bleibt_beim_einrichten_nur_das_noetige`, `schaufenster::webspace::tests::in_well_known_bleibt_wenig`). Die Anfragen gleichen denen von Chrome, nichts nennt Publisher, und gzip vom Webserver wird entpackt (`abgleich::erkennt_alles_fremdes_in_die_quarantaene_der_rest_repariert`, `schaufenster::pruefung::tests::meldet_sich_wie_ein_browser`, `entpackt_gzip_und_deflate_mit_grenze`, auch gegen eine Bombe). Ein Programmfehler im Abgleich endet rot, die Runde läuft weiter (`abgleich::eine_panik_im_abgleich_endet_rot_und_die_runde_laeuft_weiter`). |
| Host-Schlüssel | Anderer Schlüssel beim zweiten Verbinden: Abbruch. Neu verbinden vergisst Anmeldung und gemerktes Passwort; bis zur neuen Anmeldung geht nichts an den Server, auch nicht im Hintergrund (`webspace::anderer_host_schluessel_und_neu_verbinden`). |
| Übertragung gegen einen bösen Server | Eingebauter SFTP-Server: Eine Liste ohne Ende trennt die Verbindung nach höchstens der angeforderten Zahl Einträge (`schaufenster::eine_endlose_liste_trennt_die_verbindung`, `schaufenster::verbindung::tests::waechter_zaehlt_namen`). Ein Server, der jede Antwort verzögert, scheitert an der Frist, danach jede Anfrage sofort (`schaufenster::ein_langsamer_server_haelt_den_lauf_nicht_fest`, `schaufenster::verbindung::tests::frist_waechst_mit_der_arbeit`); höchstens sechs Stunden, und nur was die Werkstatt schickt oder an Inhalt liest, verlängert die Frist (`schaufenster::verbindung::tests::nur_eigene_bytes_verlaengern_die_frist`). Ohne posix-rename ersetzt Publisher `.htaccess`, `.htpasswd` und `briefkasten.php` nicht, die bisherige bleibt (`schaufenster::schreiben_ist_unteilbar`, `hochladen::ohne_posix_rename_fehlt_eine_ersetzte_datei_kurz`). Ein Name mit U+202E erscheint sichtbar gemacht und gilt nie als Wurzel (`schaufenster::namen_vom_server_erscheinen_sichtbar`, `schaufenster::verbindung::tests::namen_sichtbar`). |
| Cloudflare Pages | Nachgestellte Schnittstelle über HTTPS in den Tests: „Veröffentlichen“ überträgt von selbst, beim zweiten Mal nur Geändertes, ohne `.htaccess`, `publisher/` und `briefkasten.php`, mit den Köpfen in `_headers` (`cloudflare::veroeffentlichen_uebertraegt_von_selbst`, `medientypen_gehen_mit`, `im_hintergrund`); das Token steht in keiner Antwort und keiner Datei der Werkstatt, nur im Schlüsselbund und im Kopf (`das_token_bleibt_im_schluesselbund`); falsches Token, fehlendes, belegtes und aus Git gebautes Projekt (`verbinden_sagt_was_fehlt`); mit Passwort für die ganze Website geht nichts hinaus (`nie_offen_trotz_passwort`); entweder Webspace oder Cloudflare (`entweder_cloudflare_oder_webspace`); Überlastung, abgelaufene Erlaubnis, abgelehnte und gescheiterte Veröffentlichung (`stoerungen`); frühere eigene Veröffentlichungen verschwinden, fremde bleiben (`fruehere_veroeffentlichungen_verschwinden`); ausgeschaltete Website-Funktion heißt keine Verbindung (`aus_heisst_aus`). Gegen das echte Cloudflare prüft kein automatischer Test. |
| Wartungsmodus | Im Web-Ordner stehen nur Hinweis, Fehlerseite und Rechtsseiten, kein Wort eines Beitrags, der eigene Satz maskiert; ausgeschaltet ist die Ausgabe Byte für Byte wie vorher (`seiten_und_wartung::wartungsmodus_zeigt_nur_hinweis_und_rechtsseiten`). Die Regeln lassen nur erlaubte Adressen frei (`statik::htaccess::tests::wartungsmodus_laesst_nur_die_rechtsseiten`); gegen Apache im Container 503 mit dem Hinweis, Rechtsseiten 200, Selbstprüfung und Abgleich ohne Befund (`webspace_apache`, Einrichtung `normal`). |
| Hintergrund | Ein Programmfehler in einer Aufgabe hält die übrigen nicht an; Protokoll und Diagnose nennen sie, bis sie wieder gelingt (`betrieb::tests::eine_panik_im_hintergrund_haelt_die_runde_nicht_an`). |
| Köpfe und Sperren | Apache im CI-Container mit der erzeugten `.htaccess`: Köpfe da, `publisher/` gesperrt, `medien/probe.php` nicht ausgeführt, WordPress-Adressen 404. |
| Bilder | Publisher erzeugt keine Bilder und dekodiert keine. Eine Dekompressionsbombe scheitert am Kopf, als Favicon wie als Bild der Website, ohne den Speicher zu füllen (`nachweise_website::bildbombe_kostet_keinen_speicher`, `nachweise_website::bildbombe_kind`, `medien::metadaten::tests::grenzen_aus_dem_kopf`, `einzelbilder_von_animationen_in_den_grenzen`); die eigenen Leser des Kopfs nennen dieselben Abmessungen wie ein Dekoder (`abmessungen_wie_ein_dekodierer`). JPEG, PNG, WebP, GIF und APNG mit `<?php` in Kommentaren, Metadaten und hinter dem Bildende kommen ohne Metadaten, mit Byte für Byte denselben Bilddaten, in Typ und Endung des Originals heraus; ein gedrehtes JPEG behält nur die Ausrichtung als EXIF. Nach dem Bau steht `<?php` und `<?=` in keiner Datei der Ausgabe außer `briefkasten.php`; die Vorschau des Entwurfs und die Bibliothek liefern dieselben Bytes (`bilder_ohne_metadaten::bilder_kommen_ohne_metadaten_auf_den_webspace`, `nachweise_website::metadaten_in_png_webp_und_gif`, `medien::metadaten::tests`). Ein Bild mit PHP im Farbprofil oder über den Grenzen fehlt mit einer Warnung, die es nennt (`bilder_ohne_metadaten::bild_mit_php_im_farbprofil_oder_zu_gross_fehlt_mit_warnung`, `php_das_bliebe_wird_abgelehnt`). Jedes `<?` außer einer XML-Deklaration im Farbprofil, in APP14, in einer Quantisierungstabelle, in `tRNS`, in der Palette oder einer Erweiterung von GIF führt zur Ablehnung, `<?=` und `<? ` in den Bilddaten nicht (`medien::metadaten::tests::php_wird_erkannt`, `php_das_bliebe_wird_abgelehnt`). Favicon nur als quadratisches PNG ab 48 Pixeln, Logo in seiner Bildart, beide unverändert außer den Metadaten (`website::favicon::tests`, `website::rahmen::tests::logo_bleibt_wie_hochgeladen`, `website::favicon_hochladen_ausliefern_und_entfernen`). |
| Nur was öffentlich zu sehen ist | Hinaus gehen nur die Bilder der Texte und ihre Vorschaubilder (`website::darstellung::tests::hinaus_gehen_die_bilder_der_texte`); von den Sprachfassungen älterer Stände geht nichts hinaus (`tests/website.rs` › `alte_staende_bleiben_lesbar`). `website.css` hat keine Bildregel eines Bildes, das nur geschützte Seiten oder geschützte Beiträge zeigen (`website_stil_nur_fuer_oeffentliche_bilder`); der Vergleich mit 0.29.0 meldet jede solche Regel als Fehler (`vergleich_0290`). |
| Einbettung nur nach dem Klick | Die Regel der `.htaccess` erfasst `…/einbettung/<block>/` mit und ohne `index.html` und nur Pfade aus erlaubten Zeichen (`statik::htaccess::tests::welche_pfade_die_regel_erfasst`); eine Seite mit Einbettung unter einem Pfad, den die Regel nicht erfasst, bricht den Bau ab (`statik::pruefung::tests::einbettung_nur_unter_pfaden_der_regel`). |
| Sicherungen signiert | Format 4 hin und zurück, ohne Schlüssel zum Signieren keine Sicherung; eine leere Werkstatt prüft mit dem Wiederherstellungsschlüssel allein, neu verpackt bleibt die Sicherung gültig; abgelehnt werden eine veränderte oder zusätzliche Datei, ein verändertes Manifest, eine fehlende oder fremde Signatur, etwas nach der Signatur und Format 1 bis 3 vor dem Auspacken (`betrieb::sicherung::tests::nur_signiert_und_unveraendert`, `formate_und_schema`, `sicherung_hin_und_zurueck`). Packbombe nach Bytes und nach Einträgen (`packbombe_wird_nicht_ausgepackt`), HKDF nach RFC 5869 (`hkdf_wie_rfc_5869`, `signatur_folgt_aus_dem_wiederherstellungsschluessel`), nur die Schlüssel der Sicherung (`nur_die_schluessel_der_sicherung`). |
| Protokoll | Die Kette bricht bei einem geänderten Eintrag; ein Anker im Schlüsselbund bemerkt eine neu gerechnete, gekürzte oder ältere Kette (`grundlage::protokoll_anker_im_schluesselbund`, `grundlage::protokoll_kette_findet_aenderungen`); eine vorn gekürzte Kette mit weitergezählten Nummern fällt am Anfang im Anker auf (`grundlage::anfang_der_kette_im_anker`); die Diagnose sagt ehrlich, was das beweist (`betrieb::tests::sicherung_und_diagnose`), die Oberfläche zeigt den Stand (`protokoll_090`). |
| Werkstatt auf der Platte | Rechte 0700 und 0600 unter Unix (`rechte::tests::nur_fuer_den_eigentuemer`, `werkstatt::tests::nur_fuer_den_eigentuemer`); ein gewählter Ordner für die Daten: relativer Pfad, „..“, Cloud-Ordner, Ordner in der Wurzel, Ordner mit fremden Dateien und unter Windows ein UNC-Pfad abgelehnt, bevor etwas entsteht; danach 0700 beziehungsweise eine geschützte Zugriffsliste mit dem eigenen Benutzer; ein zweites Publisher bekommt ihn nicht (`datenordner_belegt`); fehlt er beim Start, entsteht er nicht neu (`werkstatt::tests::ordner_fuer_die_daten`, `werkstatt::tests::cloud_ordner_und_vorschlag`); Reste nach einem Absturz verschwinden beim Start, Verknüpfungen und fremde Namen bleiben (`werkstatt::tests::reste_eines_absturzes_verschwinden_beim_start`); gelöschte Briefe stehen nicht mehr im WAL (`db::tests::geloeschtes_bleibt_nicht_im_wal`); Schlüsselbund nur lokal (`schluesselbund::tests`). |
| Notfallsicherung | Eingebauter SFTP-Server und `php -S`: Nach dem Hochladen liegt eine Notfallsicherung mit 0600 in `publisher/sicherung/` (Ordner 0700), ein zweites Hochladen am selben Tag bringt keine neue; mit `age` allein lesbar, Format 4, Art `notfall`, ohne Ausgabe, mit Schlüsseln, ein geheimer Text nicht im Klartext; es bleiben die drei neuesten, fremde Dateien bleiben liegen; ohne Originale keine `daten/dateien/`; auf dem Rechner bleibt nichts zurück (`notfall::nach_dem_hochladen_hoechstens_drei_mit_0600`). `publisher/` im Web-Ordner: ohne Sicherung, ohne geprüfte Adresse und ohne bestätigte Sperre (ein Server, der `.htaccess` nicht beachtet) keine, jeweils mit Grund; erst mit Apache und bestätigter Sperre landet sie im inneren Ordner (`notfall::innen_nur_mit_bestaetigter_sperre`). |
| Wiederherstellen | Website anlegen, Brief abholen, Notfallsicherung hochladen, leere Werkstatt: ohne bestätigten Fingerabdruck keine Anmeldung, ein fremder Ordner ohne gültiges Merkzeichen gilt nicht, ein falscher Schlüssel, eine Datei außerhalb der Liste und eine zu große Datei ändern nichts und lassen nichts liegen; dann gleiche UUID, gleicher Inhalt, gleiche Originale und Schlüssel, die Anmeldung des Vorgangs ersetzt die gesicherte, kein Passwort im Schlüsselbund; danach hochladen, ein neuer Brief kommt an und ist lesbar; ein zweites Mal abgelehnt, ein abgelaufener Vorgang verworfen (`notfall::vom_webspace_wiederherstellen`). Aus einer Datei: `wiederherstellen::…`. |
| Kein offener Port | Das ausgelieferte Programm öffnet keinen Anschluss, auch nicht mit `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222` und `WEBKIT_INSPECTOR_SERVER=127.0.0.1:9222` (`werkzeuge/paketprobe.py --starten` im Release-Bau; die Probe selbst prüft `--trockenlauf`). Welche Variablen die Hülle entfernt: `umgebung_ohne_fernsteuerung` in `werkstatt/src/main.rs`. |
| Nur die eigene Oberfläche | Ändernde Anfragen ohne `X-Publisher-Api: 1`, mit anderem Wert, fremdem `Origin` (auch der Vorschau und `null`) oder `Sec-Fetch-Site: cross-site` werden abgewiesen, bevor etwas geschieht; die Oberfläche im Fenster und im Prüfserver kommt durch (`grundlage::befehle_nur_mit_api_kopf`, `web::tests::nur_die_eigene_oberflaeche`). Die Hülle weist dasselbe und zu große Anfragen vorab ab und gibt keine Antwort über 256 MiB weiter (`vorab_abgewiesen`, `antwort_begrenzt` in `werkstatt/src/main.rs`). |
| Sicherung über „Speichern unter“ | Ohne Hülle 409, unbekannte oder krumme Kennung 404, Abbrechen ändert nichts; die gespeicherte Datei ist die Sicherung, eine vorhandene wird ersetzt, ein Ziel ohne Ordner lässt keinen Rest (`wiederherstellen::sicherung_ueber_den_dialog`). In der Oberfläche: Knopf statt Link nur mit Dialog (`hauptablauf`). |
| Oberfläche ohne HTML aus Text | Die Richtlinie verlangt Trusted Types ohne Richtlinie (`web::tests::richtlinie_ohne_html_aus_text`); `werkzeuge/oberflaeche-pruefen.mjs` lehnt `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `srcdoc`, den Schlüssel `html` und Selektoren mit ungeschütztem Wert ab. Ein Ordner `Alt "2019"] <b>fett` auf dem Webspace bleibt Text und lässt sich öffnen (`schaufenster`, `werkstatt` in `tests/oberflaeche/ablauf.py`). Der kopierte Wiederherstellungsschlüssel ist nach einer Minute aus der Zwischenablage fort (`einstellungen`); unter Windows legt ihn der Kern ab, nur den gültigen der Werkstatt und nur über die Hülle (`werkstatt::tests::schluessel_kopieren_nur_ueber_die_huelle`, `einstellungen`), mit den drei Formaten in der echten Zwischenablage, fort nach der Minute und beim Beenden, ohne was ein anderes Programm danach kopiert hat (`system::tests::geheim_ohne_verlauf_und_wieder_fort`, von Hand, weil er in die Zwischenablage des Rechners schreibt). Der Befehl für Linux setzt den Ort in einfache Anführungszeichen, auch mit `'`, `$(…)` und Backticks darin (`einstellungen`). |
| Updates | Gegen den Webserver der Tests mit Manifesten, signiert mit dem Testschlüssel: ein gültiges Update wird erkannt, geladen und geprüft; falsche Signatur, fremder Schlüssel, ältere und gleiche Fassung, falsches Produkt oder Format, zu große Antworten (ohne alles zu lesen), Weiterleitungen auf andere Rechner oder ohne HTTPS (von GitHub aus nur auf dessen Download-Server, `updates::quelle_ab_werk_ist_github`), ein Dateiname mit Pfad, falsche Prüfsumme und zu große Datei beim Laden werden abgelehnt, danach liegt nichts mehr da; ein nach dem Neustart gefälschtes `updates.json` (ein fremdes Paket mit fremder Signatur, oder das echte Manifest mit fremdem Dateinamen, Größe und Prüfsumme) installiert nichts (`updates::gefaelschtes_updates_json_nach_neustart_wird_abgelehnt`); unter Windows startet nichts, wenn der Ordner `updates` eine Junction ist, und solange die Werkstatt den Weg hält, lässt sich kein Ordner darauf umbenennen (`updates::installieren_nicht_ueber_eine_verknuepfung`, `updates::tests::weg_gesperrt_und_ohne_verknuepfung`); den Ordner `System32` mit PowerShell nennt Windows selbst (`system::tests::systemordner_von_windows`); die Basic-Anmeldung kommt an, ihr Passwort steht in keiner Antwort und keiner Datei der Werkstatt (`tests/updates.rs`). |

## 15 Vergleich mit WordPress

| Schwachstelle bei WordPress | Antwort in Publisher |
|---|---|
| Plugins und Themes von Dritten; laut den Jahresberichten von Patchstack und Wordfence stecken dort fast alle gemeldeten Lücken | keine Erweiterungen mit Code; Themes sind Teil von Publisher |
| Passwörter durchprobieren über `wp-login.php` und `xmlrpc.php` | im Internet gibt es keine Anmeldung |
| Benutzernamen auslesen (`?author=1`, REST-API) | auf dem Server gibt es keine Benutzer |
| SQL-Injection | auf dem Server gibt es keine Datenbank |
| XSS und CSRF im Admin-Bereich | kein Admin-Bereich im Netz; strenge CSP auf jeder Seite |
| hochgeladene PHP-Dateien als Hintertür | Skripte im Web-Ordner verweigert außer dem Briefkasten; Bilder ohne Metadaten, mit PHP-Code abgelehnt; der Briefkasten nimmt keine Dateien an |
| der Webserver ändert seinen eigenen Code (Ein-Klick-Updates), Hintertüren überleben | der Server ändert nichts; nur die Werkstatt lädt hoch, der Abgleich findet Fremdes |
| veraltete Installationen | Seiten sind Dateien; das einzige Skript wird bei jedem Veröffentlichen erneuert |
| Kontaktformular-Plugins speichern Nachrichten im Klartext in der Datenbank | Nachrichten sind verschlüsselt, bevor sie die Platte berühren |
| reCAPTCHA und Schriften von Google, Cookie-Banner | Rechenaufgabe im Browser, eigene Schriften, keine Cookies |
