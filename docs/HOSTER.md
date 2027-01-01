# Hoster

Publisher lädt fertige Dateien per SFTP auf einen gewöhnlichen Webspace (docs/UMBAU.md, 2.3) oder zu
Cloudflare Pages (siehe unten). Beides verbindest du einmal; danach überträgt „Veröffentlichen“ jede Änderung von selbst. Was es
dafür vom Hoster braucht, was es tut, wenn etwas fehlt, und bei welchen Hostern wir das geprüft
haben, steht hier. Die Prüfliste unten gilt für jeden neuen Hoster.

## Was Publisher braucht

| Was | Wofür | Fehlt es |
|---|---|---|
| SFTP (SSH-Zugang zum Web-Ordner) | Einrichten, Hochladen, Abgleich, Briefe abholen, Notfallsicherung | Keine Übertragung von selbst, außer zu Cloudflare Pages; FTP ohne Verschlüsselung nimmt es nicht |
| Anmeldung mit SSH-Schlüssel | Kein Passwort auf dem Rechner: Publisher trägt seinen Schlüssel nach einer Anmeldung mit dem Passwort selbst ein | Nimmt der Webspace keine Schlüssel an, liegt das Passwort im Schlüsselbund des Systems |
| Fingerabdruck des Host-Schlüssels vom Hoster | Beim Einrichten vergleichen, dass der richtige Server antwortet | Ohne Angabe des Hosters bleibt der Vergleich ungeprüft; beim Hoster nachfragen |
| `posix-rename@openssh.com` | Jede Datei unteilbar ersetzen | Publisher löscht erst und benennt dann um: eine kurze Lücke je Datei, die Selbstprüfung nennt es |
| Ordner über dem Web-Ordner beschreibbar | `publisher/` außerhalb des Web-Ordners | `publisher/` liegt als `.publisher-<zufall>` im Web-Ordner; `.htaccess` sperrt es, die Selbstprüfung prüft die Sperre |
| HTTPS mit gültigem Zertifikat | Adresse der Website; Selbstprüfung | Die Website geht online, die Übersicht zeigt es rot |
| `.htaccess` (Apache, LiteSpeed) | Sicherheitsköpfe, Weiterleitung auf HTTPS, Skripte sperren, versteckte Dateien sperren | Köpfe und Weiterleitung fehlen (gelb), die Richtlinie für Inhalte wirkt nur aus der Seite selbst; läuft PHP überall, ist das rot (docs/SICHERHEIT.md, 6) |
| PHP 8.1 oder neuer mit `sodium` | Nur das Kontaktformular (`briefkasten.php`) | Das Formular bleibt aus; liefert der Server PHP als Text aus, nimmt Publisher die Datei wieder heraus |
| Öffentliche Absenderadresse bei PHP | Bremse je Absender im Briefkasten | Steht ein Zwischenserver davor, bremst sie alle Besucher zugleich (gelb) |

Kein Hoster braucht eine Datenbank, Umschreiberegeln für schöne Adressen oder einen Cron-Dienst.

## Cloudflare Pages

Statt eines Webspace nimmt Publisher auch Cloudflare Pages (docs/SICHERHEIT.md, 6.6). Gebraucht werden
ein Konto bei Cloudflare, die Konto-ID, der Name eines Projekts und ein API-Token mit dem Recht
„Cloudflare Pages: Bearbeiten“. Wie man es verbindet, steht in [INSTALLATION.md](INSTALLATION.md).

| | Webspace mit SFTP | Cloudflare Pages |
|---|---|---|
| Veröffentlichen überträgt von selbst, nur Geändertes | ja | ja |
| Geplante Beiträge | ja | ja |
| Einzelne Beiträge und Seiten mit Passwort | ja | ja |
| Sicherheitsköpfe und HTTPS | `.htaccess`, geprüft | `_headers`, nicht nachgeprüft |
| Wartungsmodus (docs/SICHERHEIT.md, 6.7) | ja, mit Status 503 | ja, ohne Status 503 |
| Kontaktformular | mit PHP und `sodium` | nein |
| Passwort für die ganze Website | ja | nein |
| Notfallsicherung | ja | nein |
| Selbstprüfung und Abgleich | ja | nein |
| Grenzen | die des Tarifs | 25 MiB je Datei, 20 000 Dateien (je nach Tarif mehr) |

Andere Anbieter ohne SFTP bekommen die Website als Paket (ZIP) von Hand.

## Geprüft

| Umgebung | Stand | Ergebnis |
|---|---|---|
| Apache 2.4 mit mod_php und OpenSSH unter Debian im Container (`werkzeuge/webspace-probe/`) | jeder Pull Request (Job „Selbstprüfung gegen Apache“) | Einrichtung `normal`: alles grün, der Briefkasten gelb (Docker reicht die Anfragen weiter, deshalb keine öffentliche Absenderadresse). `ohne_htaccess`: Köpfe und Weiterleitung gelb, Skripte rot. `ohne_php`: Briefkasten rot, `briefkasten.php` wieder heraus. Dazu die Angriffsübung des Abgleichs |

Cloudflare Pages prüfen die Tests gegen eine nachgestellte Schnittstelle (`tests/cloudflare.rs`), noch
nicht gegen das echte Cloudflare.

**Echte Hoster: noch keiner** (Stand 7. Dezember 2026). Die Probe mit mindestens drei Hostern steht
aus, bis es Webspace dafür gibt (docs/UMBAU.md, F5). Bis dahin gilt „funktioniert beim Hoster X“ für
keinen Hoster.

## Prüfliste für einen Hoster

Gebraucht werden ein Tarif mit SFTP und eine Test-Adresse (eine Subdomain genügt) mit HTTPS. Geprüft
wird mit einer veröffentlichten Fassung von Publisher, nicht mit einem Entwicklungsbau.

1. **Vorbereiten.** Beim Hoster nachlesen: Rechner und Port für SFTP, den Fingerabdruck des
   Host-Schlüssels (`SHA256:…`), wo man SSH-Schlüssel einträgt, welche PHP-Fassung läuft und ob
   `.htaccess` gilt.
2. **Testwebsite.** Eine neue Website mit einigen Bildern, einer Seite mit Kontaktformular, einem
   geschützten Beitrag (Passwort) und einer Einbettung.
3. **Einrichten** unter Website › Webspace. Notieren: Fingerabdruck wie beim Hoster? Hat Publisher
   seinen Schlüssel selbst eingetragen (sonst: Passwort gemerkt)? Fand die Probedatei den Web-Ordner,
   und welchen? Wo liegt `publisher/` (daneben oder innen)? Lag schon etwas im Web-Ordner, und was kam
   in die Quarantäne? Gelang die Probe der Adresse mit HTTPS?
4. **Veröffentlichen.** Zeit für das erste Hochladen und Anzahl der Dateien. Danach jeden Punkt der
   Selbstprüfung mit Stufe und Satz notieren.
5. **Im Browser** (von einem anderen Netz aus, etwa dem Handy): Startseite, eine Seite, die 404-Seite,
   der geschützte Beitrag, die Einbettung nach dem Klick. Erwartet: `/.htaccess` 403, `/publisher/`
   403 oder 404, `/briefkasten.php` 405. Die Köpfe einer Seite mit den Entwicklerwerkzeugen des
   Browsers ansehen.
6. **Kontaktformular.** Probe des Briefkastens; eine Nachricht vom Handy schicken; abholen. Sieht der
   Briefkasten die Absenderadresse (sonst gelb)? Kommt die Nachricht vollständig an?
7. **Abgleich.** Über den Dateimanager des Hosters eine Seite ändern und eine Datei hinzulegen;
   „Jetzt abgleichen“ muss beides finden und den Stand wiederherstellen, Fremdes in die Quarantäne.
8. **Notfallsicherung.** Liegt nach dem Hochladen eine in `publisher/sicherung/`? Auf einem zweiten
   Rechner oder Benutzerkonto „Vom Webspace (Notfallsicherung) …“ wiederherstellen.
9. **Zweites Hochladen** nach einer kleinen Änderung: Gehen nur die geänderten Dateien hoch?
10. **Aufräumen.** Webspace trennen, den SSH-Schlüssel beim Hoster entfernen (die Zeile mit
    `slowautomatics-publisher` in `.ssh/authorized_keys`), die Test-Adresse leeren.

Das Ergebnis kommt als Zeile in die Tabelle „Geprüft“: Hoster und Tarif, Tag, Fassung von Publisher,
Webserver (Kopf `Server`) und PHP-Fassung, die Stufen der Selbstprüfung und was auffiel. Was nicht
ging, bekommt ein Issue im Repository.
