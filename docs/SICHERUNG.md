# Sicherung und Wiederherstellung

Stand 1.0.0 (docs/UMBAU.md 12.4, Schritte 3 und 4). Diese Anleitung gilt für die Werkstatt auf dem eigenen
Rechner. Die Sicherungen der Server-Fassungen bis 0.29 (Docker, PostgreSQL, `wiederherstellen.sh`)
beschreibt die frühere Fassung dieses Dokuments im früheren, privaten Repository; solche Sicherungen
(Format 1) lassen sich mit 1.0.0 nicht zurückspielen. Verbindlich für Befehle, Argumente und Fehler
ist docs/BEFEHLE.md.

## Auf einen Blick

- Jede Website sichert sich selbst: täglich, solange Publisher läuft, und vor jedem riskanten
  Schritt. Rhythmus und Anzahl sind fest (docs/VEREINFACHUNG.md 4.7).
- Eine Sicherung ist eine verschlüsselte und signierte Datei. Öffnen kann sie nur, wer den
  **Wiederherstellungsschlüssel** hat, auch ohne Publisher. Zurück spielt Publisher nur, was es
  selbst mit diesem Schlüssel signiert hat.
- Darin steckt alles, was die Website ausmacht: Texte, Seiten, Bibliothek, Einstellungen, Briefe,
  Protokoll und die Schlüssel zum Veröffentlichen.
- Wähle einen **Ordner für Sicherungen** auf einem anderen Datenträger, schon beim Einrichten
  oder später unter Einstellungen › Sicherung und Schlüssel.
  Ohne ihn liegen die Sicherungen neben der Website und gehen mit ihr verloren.
- Eine Website lässt sich auf eine ihrer Sicherungen **zurücksetzen**, und aus einer
  Sicherungsdatei entsteht auf jedem Rechner wieder dieselbe Website (**aus einer Datei**).
- Ist der Webspace eingerichtet, liegt auch dort eine verschlüsselte **Notfallsicherung**: nach dem
  Hochladen höchstens einmal am Tag, die letzten drei. Geht der Rechner verloren, holt eine neue
  Werkstatt die Website mit dem Wiederherstellungsschlüssel **vom Webspace** zurück.

## Was gesichert wird

Eine Sicherung gilt einer Website. Sie ist eine Datei `<id>.age`, mit
[age](https://age-encryption.org) (X25519) für den öffentlichen Teil des Wiederherstellungsschlüssels
verschlüsselt. Darin liegt ein tar.gz (Format 4) mit diesen Einträgen in genau dieser Reihenfolge:

| Eintrag | Inhalt |
|---|---|
| `schluessel.json` | die Schlüssel der Website aus dem Schlüsselbund des Systems (siehe „Schlüssel in der Sicherung“) |
| `datenbank.sqlite` | die Datenbank der Website: Texte, Seiten, Einstellungen, Veröffentlichungen, Webspace, Briefe, Protokoll. Ein stimmiger Schnappschuss (`VACUUM INTO`), auch während Publisher weiterarbeitet |
| `daten/…` | die Dateien der Website, etwa `dateien/` (Originale der Bibliothek) und `oeffentlich/` (veröffentlichte Bilder ohne Metadaten) |
| `manifest.json` | `{format, id, art, fassung, schema, erstellt, inhalt, schluessel, pruefschluessel, schluessel_fehlen, protokoll_anker, kennung, website}`: Art, Fassung von Publisher und Stand der Datenbank, Zeitpunkt, Inhaltsverzeichnis (`inhalt`, siehe „Signatur“), Fingerabdruck des Empfängers, öffentlicher Teil des Schlüssels zum Signieren (hex), Schlüssel, die beim Sichern fehlten, Anker des Protokolls (`{nummer, eintragHash, zeit, anfang}`, `anfang` als `{nummer, hash}` erst nach der ersten Aufbewahrung; siehe docs/SICHERHEIT.md › 10), Ordnername (`kennung`) und feste Kennung (`website`, UUID) der Website |
| `manifest.json.sig` | 64 Bytes: die Ed25519-Signatur über die Bytes von `manifest.json` |

Nicht darin: die erzeugte Website (`ausgabe/`; sie entsteht beim nächsten Veröffentlichen aus der
Datenbank neu), andere Sicherungen, Einträge mit Punkt am
Anfang, die Einstellungen der Werkstatt (`werkstatt.json`: Sprache der Oberfläche, Ordner für
Sicherungen, Quelle der Updates), das Passwort der Update-Quelle und nie der
Wiederherstellungsschlüssel. Verknüpfungen im Ordner der Website übergeht Publisher.

Neben jeder Sicherung liegt `<id>.json` mit ihren Eckdaten (Art, Status, Zeiten, Größe, Fassung,
Stand der Datenbank, Hinweis, Fingerabdruck, UUID der Website), unverschlüsselt und ohne Inhalte,
damit Publisher die Liste ohne Schlüssel zeigen kann. Solange eine Sicherung läuft, liegt der
Schnappschuss als `.sicherung-<id>.sqlite` im Ordner der Website und die wachsende Datei als
`.<id>.….teil` am Ziel; erst die fertige Datei heißt `<id>.age`. Bricht Publisher ab, räumt der
nächste Start die Reste weg und vermerkt die Sicherung als fehlgeschlagen.

**Arten.** `manuell` („Jetzt sichern“), `geplant` (täglich) und `vor_schritt` (vor einem
riskanten Schritt: bevor eine Website zurückgesetzt wird und bevor eine neue Fassung von Publisher
ihre Datenbank umstellt). Dazu `notfall`, die Notfallsicherung auf dem Webspace (siehe dort); sie
steht nicht in der Liste und hat keine Eckdaten daneben.

**Ältere Formate.** Format 1 bis 3 (vor 1.0.0, ohne Signatur) lassen sich nicht zurückspielen; die
Meldung nennt das Format. Eine Sicherung aus einer neueren Fassung von Publisher (neueres Format oder
neuerer Stand der Datenbank) lehnt die Werkstatt mit einem Satz ab: erst die neuere Fassung
installieren.

## Signatur

Verschlüsselt ist eine Sicherung für den öffentlichen Empfänger, und den kennt jeder, der
`werkstatt.json` lesen kann. Damit niemand eine Sicherung bauen kann, die Publisher annimmt, ist
jede signiert.

**Der Schlüssel zum Signieren** (Ed25519) folgt allein aus dem Wiederherstellungsschlüssel:
HKDF-SHA256 (RFC 5869) mit leerem Salz über den Text des Schlüssels in Großbuchstaben, mit dem
Zweck `SlowAutomatics Publisher 1.0 Sicherungssignatur`; die 32 Bytes sind der private Schlüssel.
Publisher legt ihn in den Schlüsselbund, wenn es den Wiederherstellungsschlüssel ohnehin in der Hand
hat: bei der Einrichtung, bei einem neuen Schlüssel, beim Zurücksetzen und beim Wiederherstellen. Er
liegt unter einem eigenen Konto je Empfänger (eine UUID aus SHA-256 über den Empfänger) mit dem Namen
`sicherung-signatur`, gilt für alle Websites der Werkstatt und kommt in keine Sicherung. Eine leere
Werkstatt, die nur den Wiederherstellungsschlüssel kennt, rechnet ihn nach und kann so jede Sicherung
prüfen.

**Was signiert ist.** `inhalt` im Manifest ist `{eintraege, bytes, sha256}`: Zahl der Einträge vor
dem Manifest, Summe ihrer Größen und SHA-256 über ein Verzeichnis mit einer Zeile je Eintrag,
`datei <größe> <sha256> <länge>:<pfad>` oder `ordner <länge>:<pfad>` (Pfad mit `/`, die Länge in
Bytes davor). Die Signatur deckt das Manifest und damit alles davor.

**Fehlt der Schlüssel zum Signieren** im Schlüsselbund (etwa weil jemand den Eintrag gelöscht hat),
entsteht keine Sicherung: Sie scheitert mit `signatur_fehlt`, und die Diagnose sagt rot, dass ein
neuer Wiederherstellungsschlüssel nötig ist. Eine neue Fassung stellt die Datenbank dann ohne
Sicherung davor um und vermerkt das im Programmprotokoll.

**Beim Zurückspielen** prüft Publisher, bevor es etwas ersetzt:

1. Der Wiederherstellungsschlüssel öffnet die Datei; daraus folgt der Schlüssel zum Prüfen.
2. Beim Auspacken in einen Arbeitsordner: nur erwartete Namen, keine Verknüpfungen, keine Pfade
   nach außen; das Manifest erst am Ende, danach nur noch die Signatur (64 Bytes), danach nichts.
   Ein Manifest mit einem anderen Format endet gleich dort.
3. Grenzen gegen eine Packbombe: ausgepackt höchstens das 64-Fache der verschlüsselten Datei
   (mindestens 1 GiB) und höchstens ein Eintrag je 512 Bytes der Datei (mindestens 100 000). Wird
   es mehr, bricht Publisher ab, bevor die Platte voll ist.
4. Die Signatur über das Manifest (`verify_strict`), dann Zahl, Größe und SHA-256 jedes Eintrags
   gegen `inhalt`. Passt etwas nicht, lautet die Meldung: Die Signatur der Sicherung passt nicht;
   Publisher stellt sie nicht wieder her.
5. Die Datenbank mit `PRAGMA quick_check`; eine beschädigte ersetzt nichts.
6. Kennung und Zeitpunkt aus dem signierten Manifest müssen zu dem passen, was gewählt war: beim
   Zurücksetzen zu der Zeile der Liste (UUID der Website, Kennung und Zeitpunkt der Sicherung), vom
   Webspace zum Dateinamen (Zeitpunkt und Anfang der Kennung). So zeigt die Liste den signierten
   Zeitpunkt; eine umbenannte ältere Sicherung fällt auf. Die Antwort nennt ihn (`erstellt`).

## Schlüssel in der Sicherung

`schluessel.json` ist `{"format": 1, "eintraege": [{"name": …, "wert": …}]}`; der Wert steht in
Base64. Welche Einträge hineinkommen, bestimmt die Datenbank, nicht der Schlüsselbund:

| Name | Schlüssel |
|---|---|
| `standschluessel` | signiert `publisher/stand.json` auf dem Webspace |
| `briefkasten-<nummer>` | Briefkastenschlüssel, die noch nicht entfernt sind (entschlüsseln die Nachrichten) |
| `ssh-schluessel` | Anmeldung am Webspace |
| `sftp-passwort` | das gemerkte Passwort für SFTP, wenn die Anmeldung so geht |
| `cloudflare-token` | das API-Token, wenn die Website zu Cloudflare Pages geht |
| `inhalt-<kennung>` | Schlüssel eines verschlüsselten Beitrags oder einer verschlüsselten Seite |

Der Wiederherstellungsschlüssel steht nie darin (er liegt nie im Schlüsselbund), der Schlüssel zum
Signieren auch nicht. Fehlt im Schlüsselbund ein Eintrag, den die Datenbank nennt, entsteht die
Sicherung trotzdem; ihr Hinweis in der Liste nennt den fehlenden Eintrag, und das Manifest führt ihn
in `schluessel_fehlen`. Ist der Schlüsselbund gesperrt oder nicht erreichbar, scheitert die
Sicherung schon am Schlüssel zum Signieren.

**Beim Zurückspielen gelten nur die Schlüssel der Sicherung.** Was sie enthält, kommt in den
Schlüsselbund. Einträge der Website, die sie nicht enthält, entfernt Publisher, soweit es sie als
eigene erkennt (die festen Namen, `briefkasten-<nummer>` und `inhalt-<kennung>`, die die Datenbank
vorher oder die zurückgespielte kennt): etwa einen neueren Briefkastenschlüssel. Fehlte ein Eintrag
schon beim Sichern (`schluessel_fehlen`), bleibt er, wie er ist; nie aber ein SSH-Schlüssel, ein
Passwort für SFTP oder ein API-Token für Cloudflare, das die Sicherung nicht nennt, denn es gehört
womöglich zu einem anderen Host oder Konto.
Danach fehlen vielleicht Schlüssel zum Veröffentlichen, bis du sie neu einrichtest.

Wer eine Sicherung und den Wiederherstellungsschlüssel hat, hat damit auch den Zugang zum Webspace
oder zu Cloudflare Pages und kann die Briefe lesen. Bewahre den Schlüssel so sorgfältig auf wie den Zugang zum Webspace.

## Wo die Sicherungen liegen

**Ohne gewählten Ordner** im Ordner der Website, `websites/<kennung>/sicherungen/` im Ordner für
die Daten. Das ist die Wurzel der Werkstatt (`%LOCALAPPDATA%\Publisher\` unter Windows,
`~/Library/Application Support/Publisher/` unter macOS, `~/.local/share/publisher/` unter Linux), wenn
die Einrichtung keinen anderen gewählt hat. Die Diagnose sagt dann gelb, dass die Sicherungen auf
demselben Datenträger liegen wie die Website.

**Ordner für Sicherungen** (Einrichtung, Schritt 2, neben dem Wiederherstellungsschlüssel, oder
Einstellungen › Sicherung und Schlüssel; gilt für alle Websites der Werkstatt):
„Wählen …“ öffnet im Programmfenster den Dialog des Systems; daneben lässt sich der Pfad eingeben.
Der Ordner muss

- mit vollständigem Pfad angegeben sein und schon bestehen,
- ein Ordner sein, keine Verknüpfung,
- außerhalb der Werkstatt liegen (sonst kämen Sicherungen in die Sicherungen),
- sich beschreiben lassen (Publisher legt eine Probedatei an und löscht sie wieder).

Darin bekommt jede Website ihren Unterordner `<kennung>/`. Gut geeignet sind eine externe
Festplatte, ein USB-Stick, ein Netzlaufwerk oder ein Ordner, den ein Cloud-Dienst abgleicht: Fertig
ist eine Sicherung erst, wenn ihre Datei `<id>.age` heißt. Teilen sich zwei Werkstätten einen Ordner,
sieht jede Website nur ihre eigenen Sicherungen (nach ihrer UUID), auch bei gleichem Ordnernamen.

Sicherungen, die schon im Ordner der Website liegen, bleiben dort und stehen weiter in der Liste;
die Seite nennt den bisherigen Ort und wie viele dort liegen. „Wieder in den Ordner der Website“
hebt die Wahl auf.

**Ist der Ordner nicht erreichbar** (Datenträger nicht angeschlossen), sagt die Diagnose rot, und
die Seite zeigt eine Warnung. Geplante und manuelle Sicherungen scheitern dann mit einem klaren Satz;
eine Sicherung vor einem riskanten Schritt kommt in den Ordner der Website. Die Liste zeigt nur die
Sicherungen aus dem Ordner der Website, und die Aufbewahrung löscht nichts, bis der Ordner wieder da
ist.

## Wann gesichert wird

- **Geplant:** täglich, fest; ein früher gespeicherter anderer Rhythmus gilt als täglich (nur
  Prüfungen schalten mit „aus“ ab). Fällig ist eine Sicherung, sobald seit der letzten gelungenen
  geplanten 24 Stunden vergangen sind, wann immer Publisher dann
  läuft (die Hintergrundrunde prüft 30 Sekunden nach dem Start und dann alle 5 Minuten). Es gibt
  keinen festen Termin in der Nacht. Scheitert sie, versucht Publisher es frühestens eine Stunde
  später wieder; ins Protokoll der Website kommt nur der erste Fehlschlag einer Reihe. Die Seite
  nennt den nächsten Termin.
- **Manuell:** „Jetzt sichern“.
- **Vor einem riskanten Schritt:** bevor eine Website zurückgesetzt wird, und bevor eine neue
  Fassung von Publisher die Datenbank einer Website umstellt (beim Öffnen nach einem Update). Ist
  die Sicherung der Website noch nicht eingerichtet, stellt Publisher ohne sie um und vermerkt das im
  Programmprotokoll. Scheitert die Sicherung vor dem Umstellen, bleibt die Website zu; die Liste der
  Websites nennt den Grund, und der nächste Start versucht es wieder.

## Wie lange

Nach jeder Runde räumt Publisher auf. Es bleiben

- von den geplanten und manuellen Sicherungen die neuesten zehn fertigen (fest,
  `betrieb::AUFBEWAHREN`), dazu von jedem Kalendermonat (Ortszeit) die neueste
  fertige, für den laufenden und die elf Monate davor;
- von den Sicherungen vor einem riskanten Schritt die neuesten drei;
- immer die neueste fertige Sicherung überhaupt und jede, die noch läuft.

Gescheiterte Versuche gehen nach einem Tag. Alles andere löscht Publisher (die Datei und ihre
Eckdaten), im gewählten Ordner wie im Ordner der Website.

## Notfallsicherung

Sicherungen auf dem Rechner gehen mit ihm verloren, wenn kein Ordner auf einem anderen Datenträger
gewählt ist, und ein Einbruch oder Brand nimmt oft beides. Deshalb legt Publisher eine Sicherung
auch auf den Webspace, den es ohnehin beschreibt. Geht die Website zu Cloudflare Pages, gibt es keine:
Jeder Ort dort ist öffentlich.

**Wann.** Nach einer gelungenen Übertragung (nach Selbstprüfung und Abgleich), wenn die letzte
gelungene Notfallsicherung mindestens 24 Stunden alt ist, und auf Knopfdruck (Website › Webspace ›
Notfallsicherung › „Jetzt sichern“, auch früher). Scheitert eine nach der Übertragung, versucht
Publisher es frühestens eine Stunde später wieder, bei der nächsten Übertragung. An der Übertragung
selbst ändert ein Fehlschlag nichts.

**Was.** Eine Sicherung im Format 4 mit der Art `notfall`, auf dem Rechner gebaut, signiert und für
den Wiederherstellungsschlüssel verschlüsselt wie jede andere: Datenbank, Schlüssel und Dateien der
Website, ohne die erzeugte Website. Die Originale der Bibliothek (`daten/dateien/`) kommen mit,
solange „Originale der Bilder und Dateien mitnehmen“ an ist (Vorgabe). Ist der Schalter aus, ist die
Notfallsicherung kleiner, und nach dem Wiederherstellen fehlen die Originale; die Kopien
veröffentlichter Bilder (`oeffentlich/`) sind trotzdem darin. Über 16 GiB überträgt Publisher keine.

**Wohin.** Nach `publisher/sicherung/notfall-<JJJJMMTT-hhmmss>-<8 hex>.age` (Zeit in UTC, dazu der
Anfang der Kennung der Sicherung). Die Datei geht unter einem vorläufigen Namen hinauf und heißt erst
danach so; der Ordner hat die Rechte 0700, die Datei 0600. Die Zeit im Namen ist dieselbe wie
`erstellt` im signierten Manifest. Die Arbeitsdatei auf dem Rechner (`.notfall/` im Ordner der
Website) verschwindet nach jedem Lauf.

**Wie lange.** Auf dem Webspace bleiben drei: die eben übertragene und die zwei neuesten davor.
Publisher löscht dort nur ältere Dateien mit genau diesem Namensmuster und Reste abgebrochener
Läufe; alles andere im Ordner bleibt liegen.

**Nur hinter der Sperre.** Liegt `publisher/` neben dem Web-Ordner, kommt der Webserver nicht an die
Datei. Liegt es im Web-Ordner (`.publisher-<16 hex>`), schützt es nur `.htaccess`. Dann kommt eine
Notfallsicherung erst dorthin, wenn die Selbstprüfung bestätigt hat, dass `publisher/` von außen
gesperrt ist: `stand.json` darin antwortet mit 403, 404 oder 410 (401 zählt nicht, dann fragt der
Server nur das Passwort der ganzen Website; docs/SICHERHEIT.md › 6.1). Bis dahin sagt Website ›
Webspace gelb, warum keine Notfallsicherung läuft, und „Jetzt sichern“ ist gesperrt. Ebenso ohne
eingerichtete Sicherung, dann mit einem Link zu Einstellungen › Sicherung und Schlüssel.

**Auf der Seite.** Website › Webspace › Notfallsicherung nennt Zeit, Größe und Namen der letzten,
einen Fehlschlag mit seinem Satz und den Grund, wenn keine laufen kann. Im Protokoll der Website
steht jede Notfallsicherung als `notfallsicherung` (Art `automatisch`, die Datei als Objekt); wartet
ein Befehl auf das Ende, steht er selbst dort. Übersprungene Läufe stehen nur in der Tabelle
`notfallsicherungen` (Migration `0005`); derselbe Grund noch einmal rückt nur die Zeit vor.

**Wer sie sieht.** Der Hoster und wer den Zugang zum Webspace hat, sehen Größe und Zeit, nie den
Inhalt. Fälschen kann er sie nicht (siehe „Signatur“). Wer die Datei und den Wiederherstellungsschlüssel hat, hat die ganze Website samt Zugang zum
Webspace (siehe „Schlüssel in der Sicherung“).

## Schlüssel

Jede Werkstatt hat **einen** Wiederherstellungsschlüssel für alle ihre Websites (docs/UMBAU.md 12.1).
Er entsteht bei der Einrichtung. Publisher speichert nur den öffentlichen Empfänger (`age1…`, in
`werkstatt.json` und in jeder Website); den Schlüssel selbst (`AGE-SECRET-KEY-1…`) zeigt die
Oberfläche genau einmal, mit Kopieren und einem Druckblatt (dort der feste Anfang am Stück, der Rest
in Fünfergruppen; die Leerzeichen gehören nicht zum Schlüssel). Ohne ihn ist keine Sicherung lesbar,
auch nicht für Publisher.

Ein neuer Schlüssel (Einstellungen › Sicherung und Schlüssel › „Neuen Schlüssel erzeugen …“) gilt für alle
folgenden Sicherungen aller Websites, mit einem neuen Schlüssel zum Signieren. Ältere Sicherungen
bleiben nur mit dem alten lesbar und prüfbar; bewahre ihn auf, solange es sie gibt.

**Fingerabdruck.** Die Seite Sicherung, die Diagnose und die Liste zeigen den Fingerabdruck des
Empfängers (die ersten 16 Zeichen von SHA-256 über `age1…`, in Vierergruppen); eine Sicherung für
einen anderen Schlüssel als den jetzigen ist in der Liste markiert. So fällt auf, wenn jemand den
Empfänger still gegen einen eigenen getauscht hat. Nachrechnen aus dem eigenen Schlüssel, ohne
Publisher:

```bash
age-keygen -y schluessel.txt | tr -d '\n' | sha256sum | cut -c1-16
```

Übernimmt eine Website einen neuen Empfänger der Werkstatt, steht `schluessel_uebernommen` (Art
`werkstatt`) in ihrem Protokoll.

## Zurücksetzen

Einstellungen › Sicherung und Schlüssel › „Wiederherstellen …“ › „Früherer Stand dieser Website“ oder
unter „Alle Sicherungen“ in der Zeile einer fertigen Sicherung „…“ › „Auf diesen Stand
zurücksetzen …“. Das Fenster sagt, was geschieht, und fragt den Wiederherstellungsschlüssel. Er geht
nur in den Arbeitsspeicher und ist danach vergessen; das Feld wird geleert. Dann:

1. Publisher vergleicht den Fingerabdruck des Schlüssels mit dem der Sicherung. Passt er nicht,
   ändert sich nichts. Passt er, legt Publisher den Schlüssel zum Signieren (wieder) in den
   Schlüsselbund.
2. Der jetzige Stand kommt in eine Sicherung „vor einem riskanten Schritt“.
3. Die Sicherung wird in einen Arbeitsordner der Website ausgepackt und geprüft wie unter
   „Signatur“ beschrieben (Grenzen, Signatur, Inhaltsverzeichnis, `quick_check`, Format und Stand
   der Datenbank); sie muss zur Website und zur gewählten Zeile der Liste passen.
4. Die Website hält an: Hintergrundaufgaben ruhen, ein laufendes Hochladen, ein Abgleich und das
   Abholen der Briefe enden erst, die Datenbank schließt.
5. Datenbank und Dateien werden ersetzt, die Schlüssel der Sicherung kommen in den Schlüsselbund.
   Eigene Einträge, die die Sicherung nicht enthält, entfernt Publisher (siehe „Schlüssel in der
   Sicherung“).
6. Die Website öffnet wieder. Ist ihre Datenbank älter als diese Fassung, stellt Publisher sie um
   (davor wieder eine Sicherung „vor einem riskanten Schritt“).
7. Was auf dem Webspace liegt, gilt als unbekannt: Beim nächsten Hochladen vergleicht Publisher alles
   neu. Bis dahin zeigt der Webspace den bisherigen Stand.

Name, Ordner und feste Kennung der Website bleiben. Das Protokoll ist auf dem Stand der Sicherung,
mit dem Eintrag `website_zurueckgesetzt` (Art `werkstatt`, mit der Kennung der Sicherung) obenauf.
Scheitert ein Schritt vor dem Ersetzen, bleibt alles, wie es war. Scheitert danach etwas, nennt die
Meldung die Sicherung von Schritt 2: Mit ihr kommst du auf den Stand davor zurück.

Zurücksetzen geht für jede Website im Betrieb. Lässt sich eine Website nicht mehr öffnen, entferne
sie und stelle sie aus einer Datei wieder her.

## Aus einer Datei

In der Einrichtung einer neuen Werkstatt im Menü „Aus einer Sicherung wiederherstellen …“ ›
„Aus einer Sicherungsdatei …“, nach der Zustimmung zu den Nutzungsbedingungen (ohne sie 409
`zustimmung_fehlt`), später unter Einstellungen › Sicherung und Schlüssel › „Wiederherstellen …“.
Wähle die Datei (`.age`, im Programmfenster mit dem Dialog des Systems, sonst mit ihrem Pfad) und gib
den Wiederherstellungsschlüssel ein, für den sie verschlüsselt ist. Eine heruntergeladene Sicherung
heißt `publisher-sicherung-<tag>-<kennung>.age`, eine im Ordner für Sicherungen `<id>.age`.

Publisher

- liest nur eine gewöhnliche Datei (keine Verknüpfung, kein Ordner),
- entschlüsselt und packt in einen Arbeitsordner neben den Websites aus, geprüft wie beim
  Zurücksetzen (siehe „Signatur“),
- lehnt ab, wenn es in der Werkstatt schon eine Website mit derselben festen Kennung gibt, und
  verweist auf „Zurücksetzen“,
- legt eine neue Website an: Ordnername aus dem Manifest (sonst aus dem Namen der Website),
  eindeutig gemacht wie beim Anlegen; feste Kennung, Inhalte, Dateien und Schlüssel der gesicherten.
  Liegen im Schlüsselbund schon Einträge unter dieser Kennung (etwa von einer entfernten Website),
  ersetzen die der Sicherung sie, und eigene, die die Sicherung nicht enthält, gehen; scheitert das
  Wiederherstellen, kommen die alten zurück, und nichts bleibt liegen,
- legt den Schlüssel zum Signieren für diesen Wiederherstellungsschlüssel in den Schlüsselbund,
- richtet eine noch nicht eingerichtete Werkstatt dabei ein: Sie merkt sich nur den öffentlichen
  Teil des eingegebenen Schlüssels und zeigt keinen neuen. Hat die Werkstatt schon einen anderen
  Schlüssel, verschlüsselt die neue Website ihre nächsten Sicherungen für den der Werkstatt,
- vermerkt `website_wiederhergestellt` (Art `werkstatt`, mit der Kennung der Sicherung) in ihrem
  Protokoll, vergisst wie beim Zurücksetzen, was auf dem Webspace liegt, und öffnet sie.

So zieht eine Website auf einen neuen Rechner um: Publisher installieren, zustimmen, „Aus einer
Sicherung wiederherstellen …“, fertig; jede Website für sich. Die Zugangsdaten des Webspace und der SSH-Schlüssel kommen mit, das
nächste Veröffentlichen überträgt sie wieder.

## Vom Webspace

In der Einrichtung einer neuen Werkstatt im Menü „Aus einer Sicherung wiederherstellen …“ › „Vom
Webspace (Notfallsicherung) …“, nach der Zustimmung, und im Fenster „Neue Website“: „Vom
Webspace …“. Das Fenster führt Schritt für Schritt, wie die Einrichtung des Webspace:

1. **Server:** Rechner, Port und Benutzer für SFTP. Publisher verbindet sich ohne Anmeldung und
   zeigt den Fingerabdruck des Host-Schlüssels. Vergleiche ihn mit der Angabe des Hosters und
   bestätige; erst dann meldet sich Publisher an.
2. **Anmeldung:** einmal mit dem Passwort für SFTP. Publisher trägt dabei einen neuen SSH-Schlüssel
   in `~/.ssh/authorized_keys` ein wie bei der Einrichtung des Webspace und meldet sich danach mit
   ihm an; das Passwort ist dann vergessen. Wer den Schlüssel selbst beim Hoster einträgt, meldet sich
   mit ihm an. Der SSH-Schlüssel der Website hilft hier nicht: Er steckt noch verschlüsselt in der
   Sicherung.
3. **Web-Ordner:** Publisher sucht `publisher/` selbst in den üblichen Web-Ordnern (wie die
   Einrichtung des Webspace); nur ohne Fund wählst du den Ordner, in den Publisher die Website
   übertragen hat. Publisher sucht darin `.publisher-<16 hex>` und daneben `publisher/`, nimmt aber
   nur einen Ordner mit gültigem Merkzeichen (`.publisher-website` mit der UUID einer Website) und
   folgt keiner Verknüpfung.
4. **Notfallsicherung:** die Liste aus `publisher/sicherung/`, die neueste zuerst und gewählt. Dazu
   der Wiederherstellungsschlüssel.

Publisher lädt die gewählte Datei (höchstens 16 GiB, in eine neu angelegte Datei in einem
Arbeitsordner neben den Websites, ohne einer Verknüpfung zu folgen), entschlüsselt sie und setzt die
Website ein wie aus einer Datei: eine neue Website mit fester Kennung, Inhalten und Schlüsseln der
gesicherten; eine noch nicht eingerichtete Werkstatt übernimmt den Schlüssel; gibt es die Website
in der Werkstatt schon, lehnt Publisher ab und verweist auf „Zurücksetzen“. Dazu:

- Die Sicherung muss zu dem `publisher/` gehören, in dem sie lag (dieselbe UUID), und zu ihrem
  Namen passen (Zeitpunkt und Anfang der Kennung aus dem signierten Manifest).
- Die Anmeldung, mit der Publisher die Sicherung eben geholt hat, ersetzt die gesicherte, denn sie
  hat gerade funktioniert: Host-Schlüssel, Benutzer und Art der Anmeldung, dazu der neue
  SSH-Schlüssel oder das Passwort im Schlüsselbund. Nach einer Anmeldung mit Passwort bleibt der
  gesicherte SSH-Schlüssel ungenutzt dort.
- Web-Ordner und `publisher/` kommen aus dem Vorgang. Sind Rechner, Port, Benutzer und Ordner
  dieselben wie in der Sicherung, bleiben geprüfte Adresse und letzte Selbstprüfung; sonst beginnen
  sie neu.
- Was auf dem Webspace liegt, gilt als unbekannt, und die erzeugte Website entsteht aus der letzten
  Veröffentlichung neu. Danach ist die Website im Betrieb und geöffnet: Sie holt die Briefe wie
  gewohnt ab, und das nächste Veröffentlichen oder „Jetzt übertragen“ überträgt sie und vergleicht dabei
  alles neu.

Der Vorgang lebt nur im Arbeitsspeicher und höchstens 30 Minuten. Danach sind Passwort und
SSH-Schlüssel vergessen, ebenso nach dem Schließen des Fensters; nach dem Wiederherstellen liegen sie
nur noch im Schlüsselbund der neuen Website. Läuft er ab,
beginnt das Fenster wieder beim Server; die Angaben bleiben stehen. Scheitert das Wiederherstellen
(etwa am Schlüssel), bleibt nichts zurück, und du kannst es im selben Vorgang noch einmal versuchen.

## Ohne Publisher öffnen

Mit dem Standardwerkzeug age, den Wiederherstellungsschlüssel in einer Datei (`AGE-SECRET-KEY-1…` in
einer Zeile, ohne die Leerzeichen des Druckblatts):

```bash
age -d -i schluessel.txt <id>.age | tar -xz
```

Danach liegen `manifest.json`, `manifest.json.sig`, `schluessel.json`, `datenbank.sqlite` (lesbar
mit jedem SQLite-Werkzeug) und `daten/` im Ordner. Einen Schlüssel liest etwa
`jq -r '.eintraege[] | select(.name == "sftp-passwort") | .wert' schluessel.json | base64 -d`.
Lösche die ausgepackten Dateien danach; sie liegen dort unverschlüsselt.

Eine **Notfallsicherung** holst du mit jedem SFTP-Programm vom Webspace: aus `publisher/sicherung/`
neben dem Web-Ordner oder aus `.publisher-<16 hex>/sicherung/` darin. Geöffnet wird sie genauso;
ihr `manifest.json` nennt die Art `notfall`:

```bash
sftp alex@sftp.example.org
sftp> get publisher/sicherung/notfall-20261207-090503-3f2a9c1e.age
sftp> bye
age -d -i schluessel.txt notfall-20261207-090503-3f2a9c1e.age | tar -xz
```

## Befehle

| Befehl | Zweck |
|---|---|
| `sicherung_liste` | Sicherungen mit Art, Status, Größe, Hinweis und Fingerabdruck; dazu `ordner`, `eingerichtet`, `schluessel`, nächster Termin (`naechste`) |
| `sicherung_anlegen` | jetzt sichern (im Hintergrund) |
| `GET /api/sicherungen/{id}` | die verschlüsselte Datei herunterladen |
| `werkstatt_sicherungsordner_setzen {ordner}` | Ordner für Sicherungen aller Websites (`null`: aufheben) |
| `werkstatt_waehlen {art}` | Dialog des Systems für einen Ordner oder eine Sicherungsdatei |
| `werkstatt_website_zuruecksetzen {kennung, sicherung, schluessel}` | Zurücksetzen |
| `werkstatt_website_wiederherstellen {pfad, schluessel, sprache?}` | aus einer Datei |
| `notfall_hochladen {warten?}`, `notfall_einstellungen_setzen {originale}` | Notfallsicherung jetzt; Originale mitnehmen oder nicht (Stand in `webspace_lesen` › `notfall`) |
| `werkstatt_webspace_verbinden`, `…_host_bestaetigen`, `…_ssh_schluessel`, `…_anmelden`, `…_ordner`, `…_ordner_setzen`, `…_wiederherstellen`, `…_abbrechen` | vom Webspace, Schritt für Schritt |
| `werkstatt_schluessel_erneuern` | neuer Wiederherstellungsschlüssel |

## Grenzen

- **Ohne den Wiederherstellungsschlüssel** lässt sich keine Sicherung öffnen. Das ist gewollt.
- **Im Ordner der Website** gehen die Sicherungen mit dem Datenträger verloren. Ein eigener Ordner
  auf einem anderen Datenträger schützt davor; eine Kopie an einem dritten Ort (heruntergeladen,
  in der Cloud) auch gegen Diebstahl oder Brand.
- **Signiert heißt nicht vollständig:** Fälschen oder verändern kann eine Sicherung nur, wer den
  Wiederherstellungsschlüssel oder den Schlüssel zum Signieren aus dem Schlüsselbund hat. Wer den
  Ordner beschreiben kann, kann Sicherungen aber löschen oder eine ältere echte an ihren Platz legen;
  die Prüfung von Kennung und Zeitpunkt bemerkt nur ein Umbenennen. Ein Schlüssel signiert für alle
  Websites der Werkstatt; dass eine Sicherung zur richtigen Website gehört, prüft Publisher an der
  UUID. Achte auf Datum und Fingerabdruck.
- **Ein Cloud-Dienst** sieht Größe und Zeitpunkt der Sicherungen, nie ihren Inhalt.
- **Die Notfallsicherung liegt beim Hoster.** Er sieht Größe und Zeitpunkt, nie den Inhalt. Wer den
  Zugang zum Webspace hat, kann sie löschen oder nur noch eine ältere echte liegen lassen (siehe
  „Signiert heißt nicht vollständig“). Sie ist ein Notnagel, kein Ersatz für einen Ordner für
  Sicherungen auf einem anderen Datenträger.
- **Die Grenzen beim Auspacken** sind großzügig, damit echte Sicherungen nie daran scheitern: Eine
  Packbombe füllt höchstens das 64-Fache ihrer Größe (mindestens 1 GiB) auf der Platte, bevor
  Publisher abbricht und den Arbeitsordner wieder entfernt.
- **Der Schlüssel im Arbeitsspeicher:** Publisher überschreibt ihn nach Gebrauch. Die Oberfläche
  kann das für ihre Kopie im Eingabefeld nicht ebenso zusichern; sie leert das Feld und vergisst
  den Wert.
