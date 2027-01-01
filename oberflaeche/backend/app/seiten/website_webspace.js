/* Publisher · Website › Webspace (ab 1.0.0, docs/UMBAU.md 12.3, docs/SICHERHEIT.md 6, docs/VEREINFACHUNG.md 4.6 und 4.7).
 *
 * Solange die Website nicht über HTTPS online ist, führt ein Assistent in drei Schritten:
 *  1. Adresse und Zugang: Rechner, Port (22) und Benutzer. Die Adresse der Website gehört zu Website ›
 *     Angaben: Hier steht sie mit einem Link dorthin; fehlt sie noch, lässt sie sich gleich hier eintragen
 *     (dieselbe Angabe).
 *  2. Webspace bestätigen und anmelden: Der Fingerabdruck des Host-Schlüssels gilt erst nach eigenem
 *     Vergleich; vor jedem Passwort. Dann einmal mit dem Passwort: Publisher trägt seinen SSH-Schlüssel
 *     selbst ein und vergisst das Passwort (nimmt der Webspace keine Schlüssel an, kommt es in den
 *     Schlüsselbund). Wer den Schlüssel selbst einträgt, meldet sich mit ihm an.
 *  3. Web-Ordner und Übertragung: Publisher sucht den Web-Ordner mit einer Probedatei, wählt ihn
 *     (Belegtes erst nach Rückfrage in die Quarantäne), prüft die Adresse und überträgt eine vorhandene
 *     Veröffentlichung. Ohne Fund wählt man den Ordner selbst; ohne HTTPS sagt der Schritt, was
 *     beim Hoster zu tun ist, denn ohne HTTPS überträgt Publisher nichts.
 * Danach zeigt die Seite eine Statuskarte (online unter, übertragen, geprüft, gesichert) und Gelb oder
 * Rot als eine Meldung mit genau einer Handlung. In beiden Fällen folgt das Paket (ZIP) für Anbieter
 * ohne SFTP (P.veroeff.paket) und, eingeklappt, die „Einzelheiten für Fachleute“: Verbindung (die Schritte
 * zum Ändern), Übertragung, Selbstprüfung, Abgleich (docs/UMBAU.md 12.4), Notfallsicherung
 * (docs/SICHERUNG.md) und Quarantäne.
 *
 * Wörter (AGENTS.md › Handlungen): Der Betreiber veröffentlicht; Publisher überträgt dabei die Website auf
 * den Webspace. „Erneut übertragen“ schickt denselben Stand noch einmal, ohne etwas zu veröffentlichen.
 *
 * Statt eines Webspace kann die Website zu Cloudflare Pages gehen (website_cloudflare.js, P.cloudflare): Ist
 * keines verbunden, steht oben die Wahl des Ziels; ist Cloudflare verbunden, zeigt die Seite dessen Karte.
 *
 * website.js ruft P.webspace.ansicht(s) für /admin/website/webspace auf, P.webspace.pruefung() für die
 * Prüfungen der Übersicht (die Meldung der Statuskarte) und P.webspace.hinweis() für das Fenster
 * „Veröffentlichen“ (ohne Webspace: „Noch nicht online“); nach dem Veröffentlichen P.webspace.auffrischen(),
 * P.webspace.verbunden() für die Meldung danach und die ersten Schritte der Übersicht. navigation.js zählt mit
 * P.webspace.funde() die Funde eines roten Abgleichs.
 *
 * Namen aus der Quarantäne und die Sätze des Abgleichs sind Text von außen: Sie stehen nur als Text im
 * Dokument (h() setzt Textknoten), nie als HTML.
 *
 * Befehle (src/schaufenster/webspace.rs, hochladen.rs, pruefung.rs, abgleich.rs; docs/BEFEHLE.md › Webspace):
 *  webspace_lesen → {eingerichtet, host, port, benutzer, hostSchluessel, gezeigt ({art, fingerabdruck}),
 *    anmeldung, angemeldet, sshSchluessel, passwortGemerkt, webOrdner, publisherOrdner, publisherLage,
 *    adresse, adresseGeprueft, https, briefkastenBereit, dateien, fortschritt, letzteUebertragung,
 *    letztePruefung, letzterAbgleich, notfall, cloudflare}; notfall = {moeglich, code, grund, originale, laeuft, letzte,
 *    letzterLauf}, ein Lauf = {nummer, zeit, anlass, stand, datei, groesse, sha256, meldung}
 *  website_grunddaten_setzen {adresse} → {adresse, …} (nur wenn sie in Schritt 1 noch fehlte)
 *  webspace_verbinden {host, port, benutzer, neu?} → {hostSchluessel, bekannt, anmeldungZurueckgesetzt}; 424 host_schluessel_anders
 *    (details {gemerkt, gezeigt, art}), 409 webspace_anderer
 *  webspace_host_bestaetigen {fingerabdruck} · webspace_ssh_schluessel → {oeffentlich, erzeugt}
 *  webspace_anmelden {art, passwort?} → {anmeldung, start, schluesselEingetragen, schluesselFehler}
 *  webspace_ordner_finden → {webOrdner (oder null), https, httpsGrund, geprueft}
 *  webspace_ordner {pfad?} → {pfad, eltern, eintraege: [{name, art, groesse}], weitere}
 *  webspace_ordner_setzen {webOrdner, quarantaene?}; 409 webordner_belegt (details {eintraege, anzahl}), webordner_heim
 *  webspace_adresse_pruefen → {adresse, https, httpsGrund}; 424 adresse_passt_nicht (details {https, http})
 *  webspace_hochladen → {gestartet, fortschritt} · webspace_pruefen → {zeit, stufe, punkte}
 *  webspace_trennen → {getrennt}
 *  abgleich_lesen → {letzter, laeuft, reparieren, moeglich, grund}; letzter = {nummer, begonnen, beendet,
 *    anlass, stufe, geprueft, fremd, fehlend, veraendert, anders, repariert, offen, quarantaene, meldungen}
 *  abgleich_starten {reparieren?} → {gestartet} · abgleich_einstellungen_setzen {reparieren}
 *  quarantaene_lesen → {pfad, ordner: [{name, anlass, zeit, art, dateien, bytes, namen, loeschbar, fehler}]}
 *  quarantaene_loeschen {name} → {name, geloescht}
 *  notfall_hochladen → {gestartet}; 409 nicht_eingerichtet, webspace_fehlt, sperre_unbestaetigt
 *  notfall_einstellungen_setzen {originale} → {originale}
 * Kein Befehl liefert ein Passwort oder einen privaten Schlüssel. Das Passwortfeld leert sich nach jedem
 * Versuch; der Zustand dieser Seite hält es nur bis dahin. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("wsp", {
    de: {
      einleitung: "Hier verbindest du die Website mit deinem Webspace. Publisher überträgt die fertige Website per SFTP und holt die Briefe aus dem Kontaktformular ab. Auf dem Webspace läuft kein Publisher.",
      einrichtung: "Einrichtung", schritt: "Schritt {n}", erledigt: "Erledigt", aendern: "Ändern", abbrechen: "Abbrechen",
      s1: "Adresse und Zugang", s2: "Webspace bestätigen und anmelden", s3: "Web-Ordner und Übertragung",
      s1Text: "Der Zugang für SFTP steht in der Verwaltung deines Hosters, meist unter SFTP oder SSH.",
      host: "Rechner", hostHilfe: "Etwa sftp.example.org", port: "Port", benutzer: "Benutzer", verbinden: "Verbinden",
      fpTitel: "Fingerabdruck des Hosters", fpText: "Vergleiche ihn Zeichen für Zeichen mit der Angabe deines Hosters (oft in der Hilfe zu SSH). Stimmt er nicht überein, brich ab: Dann antwortet jemand anderes.",
      fpStimmt: "Stimmt mit der Angabe des Hosters überein", fpGemerkt: "Fingerabdruck des Hosters bestätigt.",
      anders: "Der Webspace zeigt einen anderen Schlüssel als beim letzten Mal", andersText: "Gemerkt: {a}. Jetzt: {b}. Das kann ein Umzug beim Hoster sein oder ein Angriff. Frage deinen Hoster, bevor du neu verbindest. Verbindest du neu, vergisst Publisher die Anmeldung und ein gemerktes Passwort; du meldest dich danach neu an.", anmeldungNeu: "Publisher hat die Anmeldung vergessen. Bestätige den Fingerabdruck des Hosters und melde dich neu an.",
      neuVerbinden: "Neu verbinden", anderer: "Ein anderer Webspace beginnt die Einrichtung von vorn", andererText: "Ordner und Dateiliste werden vergessen. Auf dem bisherigen Webspace bleibt alles liegen.", vonVorn: "Von vorn einrichten",
      zugang: "{b}@{h}, Port {p}",
      oeffentlich: "Öffentlicher Schlüssel", oeffentlichText: "Trage ihn bei deinem Hoster ein (meist „SSH-Schlüssel“ oder „authorized_keys“). Er verrät nichts Geheimes.",
      kopieren: "Kopieren", kopiert: "Schlüssel kopiert.", mitSchluessel: "Mit Schlüssel anmelden", passwort: "Passwort für SFTP", anmelden: "Anmelden",
      angemeldetSchluessel: "Angemeldet mit SSH-Schlüssel", angemeldetPasswort: "Angemeldet mit Passwort", angemeldet: "Angemeldet.",
      s3Text: "Publisher legt eine Probedatei in die üblichen Ordner (etwa public_html, htdocs oder html) und ruft sie über die Adresse ab. Wo sie erscheint, liegt der Web-Ordner. Danach überträgt Publisher die Website und prüft sie.",
      hoeher: "Übergeordneter Ordner", ordnerLeer: "Dieser Ordner ist leer.", weitere: "… und {n} weitere", waehlen: "Diesen Ordner wählen",
      belegt: "Im Ordner liegt schon etwas", belegtText: "{n} Einträge. Publisher verschiebt sie nach publisher/quarantaene/ und löscht nichts. In .well-known/ bleibt nur, was Hoster für Zertifikate brauchen (acme-challenge/), und security.txt.",
      verschieben: "Verschieben und Ordner wählen", gewaehlt: "Web-Ordner gewählt.",
      webOrdner: "Web-Ordner: {o}", publisherDaneben: "publisher/ liegt daneben: {o}", publisherInnen: "publisher/ liegt im Web-Ordner (der Ordner darüber ist nicht beschreibbar): {o}",
      pruefenAdresse: "Adresse prüfen",
      mitHttps: "{a} antwortet über HTTPS mit gültigem Zertifikat.", ohneHttps: "{a} antwortet nicht über HTTPS. Publisher überträgt die Website erst, wenn sie über HTTPS erreichbar ist: Richte beim Hoster ein Zertifikat ein (oft „SSL“ oder „Let’s Encrypt“) und prüfe dann noch einmal.",
      passtNicht: "Unter dieser Adresse kam die Probedatei nicht an", geprueft: "Adresse geprüft.",
      hochladen: "Übertragung", jetztHochladen: "Jetzt übertragen", erneut: "Erneut übertragen", hochladenText: "Veröffentlichen überträgt die Website von selbst. Nur was sich geändert hat, geht hinaus; was du nicht mehr veröffentlichst, verschwindet vom Webspace.",
      laeuft: "Wird übertragen …", gestartet: "Übertragung läuft.", folgt: "Läuft schon; danach folgt der neueste Stand.",
      sch_verbinden: "Verbinden", sch_vergleichen: "Vergleichen", sch_hochladen: "Übertragen", sch_loeschen: "Aufräumen", sch_abschliessen: "Abschließen", sch_briefkasten: "Briefkasten prüfen", sch_pruefen: "Selbstprüfung", sch_abgleich: "Abgleich", sch_notfall: "Notfallsicherung",
      dateienStand: "{e} von {n} Dateien", noch: "Noch nie übertragen.",
      zuletzt: "Zuletzt übertragen: {z}", zahlen: "{h} Dateien neu, {g} gelöscht", fremd: "{n} fremde Einträge im Web-Ordner bleiben liegen.",
      gescheitert: "Die letzte Übertragung am {z} ist gescheitert", nochmal: "Erneut versuchen",
      nichtOnline: "Noch nicht online", nichtOnlineText: "Veröffentlichen erzeugt die Website auf diesem Rechner. Ins Netz geht sie, sobald dein Webspace verbunden ist.", nichtOnlineLink: "Webspace verbinden",
      f_webspace_nicht_erreichbar: "Der Webspace war nicht erreichbar.", f_webspace_zeit: "Der Webspace hat zu lange nicht geantwortet.", f_host_schluessel_anders: "Der Webspace zeigte einen anderen Schlüssel.",
      f_anmeldung_abgelehnt: "Der Webspace hat die Anmeldung abgelehnt.", f_kein_sftp: "Der Webspace bietet kein SFTP an.", f_webspace_rechte: "Publisher durfte dort nicht schreiben.",
      f_webspace_verknuepfung: "Im Web-Ordner liegt eine Verknüpfung, wo Publisher einen Ordner erwartet.", f_wurzel_verschoben: "Der Web-Ordner oder publisher/ ist nicht mehr dort, wo Publisher ihn kennt.",
      f_webspace_sftp: "Die Verbindung ist abgebrochen. Der nächste Lauf setzt fort.", f_sonst: "Grund: {c}",
      selbst: "Selbstprüfung", selbstText: "Publisher ruft die Website über ihre Adresse ab und prüft, ob der Webspace sie so ausliefert, wie sie gebaut ist. Das geschieht nach jeder Übertragung.",
      jetztPruefen: "Jetzt prüfen", geprueftAm: "Geprüft am {z}", nieGeprueft: "Noch nicht geprüft.",
      st_gruen: "In Ordnung", st_gelb: "Hinweis", st_rot: "Handlungsbedarf",
      p_startseite: "Startseite", p_weiterleitung: "HTTPS", p_koepfe: "Sicherheitsköpfe", p_verborgen: "Verborgene Ordner", p_skripte: "Skripte im Medienordner", p_wordpress: "WordPress-Adressen",
      p_autor: "Autorenseiten", p_briefkasten: "Briefkasten", p_luecke: "Ersetzen ohne Lücke",
      trennen: "Webspace trennen", trennenFrage: "Webspace trennen?", trennenText: "Publisher vergisst Zugang, Ordner, Prüfungen und Dateiliste; Passwort und SSH-Schlüssel verlassen den Schlüsselbund. Auf dem Webspace bleibt alles liegen, auch die Website. Der eingetragene Schlüssel öffnet den Webspace weiter, auch aus älteren Sicherungen heraus: Erst wer in .ssh/authorized_keys die Zeile mit „slowautomatics-publisher“ löscht, sperrt ihn aus.",
      getrennt: "Webspace getrennt.",
      uePruefung: "Webspace: noch nicht eingerichtet.", ueLaeuft: "Webspace: wird übertragen …", ueRot: "Webspace: Die Selbstprüfung meldet Handlungsbedarf.",
      abgleich: "Abgleich", abgleichText: "Publisher vergleicht den Webspace mit der übertragenen Website: Liegt dort genau, was du veröffentlicht hast, und liefert der Webserver es unverändert aus? Das geschieht nach jeder Übertragung, beim Start und alle sechs Stunden.",
      abgleichLaeuft: "Abgleich läuft …", jetztAbgleichen: "Jetzt abgleichen", jetztReparieren: "Jetzt reparieren", abgleichGestartet: "Abgleich läuft.", abgleichSchon: "Ein Abgleich läuft schon.",
      abgleichAm: "Abgeglichen am {z} ({a})", an_hochladen: "nach der Übertragung", an_start: "beim Start", an_takt: "regelmäßig", an_knopf: "auf Knopfdruck",
      nieAbgeglichen: "Noch nicht abgeglichen. Der erste Abgleich folgt nach der nächsten Übertragung.", zahlenGeprueft: "{g} Dateien geprüft", zahlenRepariert: "{r} repariert", offen: "Noch offen: {n}",
      reparieren: "Automatisch reparieren", reparierenText: "Fremdes wandert in die Quarantäne, Fehlendes und Verändertes überträgt Publisher neu. Gelöscht wird dabei nichts.",
      reparierenAn: "Automatische Reparatur an.", reparierenAus: "Automatische Reparatur aus.",
      quarantaene: "Quarantäne", quarantaeneText: "Was nicht von Publisher stammt, verschiebt Publisher nach publisher/quarantaene/, statt es zu löschen. Hier siehst du, was dort liegt. Lösche es erst, wenn du sicher bist, dass es nicht gebraucht wird.",
      quarantaeneLeer: "Die Quarantäne ist leer.", q_einrichtung: "Bei der Einrichtung verschoben", q_abgleich: "Beim Abgleich verschoben", q_eingang: "Briefe, die Publisher nicht lesen konnte", q_unbekannt: "Nicht von Publisher",
      qDateien: "Dateien: {d} · {b}", qNichtLoeschbar: "Nicht von Publisher angelegt. Lösche es selbst per SFTP, wenn du es nicht brauchst.",
      loeschen: "Endgültig löschen", loeschenFrage: "Endgültig löschen?", loeschenText: "{n} verschwindet mit allen Dateien darin vom Webspace. Das lässt sich nicht rückgängig machen.", geloescht: "Aus der Quarantäne gelöscht.",
      ueAbgleichRot: "Webspace: Der Abgleich hat Abweichungen gefunden ({z}).", ueAbgleichGelb: "Webspace: Der Abgleich konnte nur eingeschränkt prüfen ({z}).",
      notfall: "Notfallsicherung", notfallText: "Nach einer Übertragung legt Publisher höchstens einmal am Tag eine Sicherung der ganzen Website in publisher/sicherung/ ab, verschlüsselt für deinen Wiederherstellungsschlüssel. Die letzten drei bleiben dort. Geht dieser Rechner verloren, holst du die Website auf einem neuen zurück: bei der Einrichtung von Publisher mit „Aus einer Sicherung wiederherstellen …“.",
      nfLaeuft: "Notfallsicherung wird übertragen …", nfJetzt: "Jetzt sichern", nfNicht: "Keine Notfallsicherung", nfEinrichten: "Sicherung einrichten", nfLetzte: "Letzte Notfallsicherung: {z}", nfNie: "Noch keine Notfallsicherung auf dem Webspace.",
      nfGescheitert: "Die Notfallsicherung am {z} ist gescheitert.", nfGestartet: "Notfallsicherung läuft.", nfSchon: "Eine Notfallsicherung läuft schon.",
      nfOriginale: "Originale der Bilder und Dateien mitnehmen", nfOriginaleText: "Ohne die Originale ist die Notfallsicherung kleiner. Nach dem Wiederherstellen sind dann nur die Bilder der veröffentlichten Website da, nicht die Originaldateien.",
      nfOriginaleAn: "Die Originale kommen mit.", nfOriginaleAus: "Die Originale bleiben weg.",
      adresse: "Adresse der Website", adresseFehlt: "Sie gilt für die ganze Website und steht danach unter Website › Angaben.", adresseHilfe: "Etwa www.example.org",
      passwortText: "Publisher meldet sich damit einmal an, trägt seinen eigenen SSH-Schlüssel auf dem Webspace ein und vergisst das Passwort. Nimmt dein Webspace keine Schlüssel an, merkt Publisher sich das Passwort im Schlüsselbund dieses Rechners.",
      selbstEintragen: "Schlüssel selbst eintragen", mitPasswort: "Mit Passwort anmelden",
      eingetragen: "Angemeldet. Publishers Schlüssel steht auf dem Webspace, das Passwort ist vergessen.",
      gemerkt: "Angemeldet. Dein Webspace nimmt keine Schlüssel an; das Passwort liegt im Schlüsselbund dieses Rechners.", suchen: "Web-Ordner suchen",
      sucht: "Publisher sucht den Web-Ordner …", nichtGefunden: "Web-Ordner nicht gefunden",
      nichtGefundenText: "Unter {a} erschien die Probedatei in keinem der üblichen Ordner. Wähle den Ordner, aus dem dein Hoster die Website ausliefert.",
      selbstWaehlen: "Ordner selbst wählen", stOnline: "Online unter {a}", stHochgeladen: "Übertragen {z}", stGeprueft: "geprüft {z}", stGesichert: "gesichert {z}",
      einzelheiten: "Einzelheiten für Fachleute", einzelheitenAnsehen: "Einzelheiten ansehen", verbindung: "Verbindung",
      einrichten: "Einrichten", ansehen: "Ansehen"
    },
    en: {
      einleitung: "Connect the website to your web space here. Publisher transfers the finished website via SFTP and collects the letters from the contact form. Publisher does not run on the web space.",
      einrichtung: "Setup", schritt: "Step {n}", erledigt: "Done", aendern: "Change", abbrechen: "Cancel",
      s1: "Address and access", s2: "Confirm web space and sign in", s3: "Web folder and transfer",
      s1Text: "You find the SFTP access in your hosting provider’s control panel, usually under SFTP or SSH.",
      host: "Host", hostHilfe: "For example sftp.example.org", port: "Port", benutzer: "User", verbinden: "Connect",
      fpTitel: "Hosting provider’s fingerprint", fpText: "Compare it character by character with the one your hosting provider publishes (often in the SSH help). If it does not match, stop: then someone else is answering.",
      fpStimmt: "Matches the hosting provider’s fingerprint", fpGemerkt: "Hosting provider’s fingerprint confirmed.",
      anders: "The web space shows a different key than last time", andersText: "Saved: {a}. Now: {b}. This may be a move at your hosting provider or an attack. Ask your provider before you reconnect. If you reconnect, Publisher forgets the sign-in and any saved password; you then sign in again.", anmeldungNeu: "Publisher has forgotten the sign-in. Confirm the hosting provider’s fingerprint and sign in again.",
      neuVerbinden: "Reconnect", anderer: "A different web space starts the setup again", andererText: "Folders and the file list are forgotten. Everything stays on the previous web space.", vonVorn: "Start setup again",
      zugang: "{b}@{h}, port {p}",
      oeffentlich: "Public key", oeffentlichText: "Add it at your hosting provider (usually “SSH keys” or “authorized_keys”). It reveals nothing secret.",
      kopieren: "Copy", kopiert: "Key copied.", mitSchluessel: "Sign in with key", passwort: "SFTP password", anmelden: "Sign in",
      angemeldetSchluessel: "Signed in with SSH key", angemeldetPasswort: "Signed in with password", angemeldet: "Signed in.",
      s3Text: "Publisher puts a test file into the usual folders (such as public_html, htdocs or html) and fetches it via the address. Where it appears is the web folder. Then Publisher transfers the website and checks it.",
      hoeher: "Parent folder", ordnerLeer: "This folder is empty.", weitere: "… and {n} more", waehlen: "Choose this folder",
      belegt: "The folder is not empty", belegtText: "{n} entries. Publisher moves them to publisher/quarantaene/ and deletes nothing. In .well-known/ only what hosting providers need for certificates (acme-challenge/) and security.txt stay.",
      verschieben: "Move and choose folder", gewaehlt: "Web folder chosen.",
      webOrdner: "Web folder: {o}", publisherDaneben: "publisher/ is next to it: {o}", publisherInnen: "publisher/ is inside the web folder (the folder above is not writable): {o}",
      pruefenAdresse: "Check address",
      mitHttps: "{a} answers via HTTPS with a valid certificate.", ohneHttps: "{a} does not answer via HTTPS. Publisher only transfers the website once it can be reached via HTTPS: set up a certificate at your hosting provider (often “SSL” or “Let’s Encrypt”) and check again.",
      passtNicht: "The test file did not arrive at this address", geprueft: "Address checked.",
      hochladen: "Transfer", jetztHochladen: "Transfer now", erneut: "Transfer again", hochladenText: "Publishing transfers the website by itself. Only what has changed goes out; what you no longer publish disappears from the web space.",
      laeuft: "Transferring …", gestartet: "Transfer running.", folgt: "Already running; the latest state follows afterwards.",
      sch_verbinden: "Connecting", sch_vergleichen: "Comparing", sch_hochladen: "Transferring", sch_loeschen: "Tidying up", sch_abschliessen: "Finishing", sch_briefkasten: "Checking mailbox", sch_pruefen: "Self-check", sch_abgleich: "Integrity check", sch_notfall: "Emergency backup",
      dateienStand: "{e} of {n} files", noch: "Never transferred yet.",
      zuletzt: "Last transferred: {z}", zahlen: "{h} files new, {g} deleted", fremd: "{n} foreign entries in the web folder stay where they are.",
      gescheitert: "The last transfer on {z} failed", nochmal: "Try again",
      nichtOnline: "Not online yet", nichtOnlineText: "Publishing builds the website on this computer. It goes online once your web space is connected.", nichtOnlineLink: "Connect web space",
      f_webspace_nicht_erreichbar: "The web space could not be reached.", f_webspace_zeit: "The web space took too long to answer.", f_host_schluessel_anders: "The web space showed a different key.",
      f_anmeldung_abgelehnt: "The web space rejected the sign-in.", f_kein_sftp: "The web space does not offer SFTP.", f_webspace_rechte: "Publisher was not allowed to write there.",
      f_webspace_verknuepfung: "There is a link in the web folder where Publisher expects a folder.", f_wurzel_verschoben: "The web folder or publisher/ is no longer where Publisher knows it.",
      f_webspace_sftp: "The connection broke off. The next run continues.", f_sonst: "Reason: {c}",
      selbst: "Self-check", selbstText: "Publisher fetches the website via its address and checks whether the web space serves it exactly as it was built. This happens after every transfer.",
      jetztPruefen: "Check now", geprueftAm: "Checked on {z}", nieGeprueft: "Not checked yet.",
      st_gruen: "OK", st_gelb: "Note", st_rot: "Action needed",
      p_startseite: "Home page", p_weiterleitung: "HTTPS", p_koepfe: "Security headers", p_verborgen: "Hidden folders", p_skripte: "Scripts in the media folder", p_wordpress: "WordPress addresses",
      p_autor: "Author pages", p_briefkasten: "Mailbox", p_luecke: "Replacing without gaps",
      trennen: "Disconnect web space", trennenFrage: "Disconnect web space?", trennenText: "Publisher forgets access, folders, checks and the file list; password and SSH key leave the keychain. Everything stays on the web space, including the website. The key added there still opens the web space, also from older backups: only deleting the line with “slowautomatics-publisher” in .ssh/authorized_keys locks it out.",
      getrennt: "Web space disconnected.",
      uePruefung: "Web space: not set up yet.", ueLaeuft: "Web space: transferring …", ueRot: "Web space: the self-check reports action needed.",
      abgleich: "Integrity check", abgleichText: "Publisher compares the web space with the transferred website: Does it hold exactly what you published, and does the web server deliver it unchanged? This happens after every transfer, at start and every six hours.",
      abgleichLaeuft: "Integrity check running …", jetztAbgleichen: "Run integrity check", jetztReparieren: "Repair now", abgleichGestartet: "Integrity check running.", abgleichSchon: "An integrity check is already running.",
      abgleichAm: "Checked on {z} ({a})", an_hochladen: "after a transfer", an_start: "at start", an_takt: "scheduled", an_knopf: "on request",
      nieAbgeglichen: "Not checked yet. The first integrity check follows the next transfer.", zahlenGeprueft: "{g} files checked", zahlenRepariert: "{r} repaired", offen: "Still open: {n}",
      reparieren: "Repair automatically", reparierenText: "Foreign files go to quarantine; Publisher transfers missing and changed files again. Nothing is deleted.",
      reparierenAn: "Automatic repair on.", reparierenAus: "Automatic repair off.",
      quarantaene: "Quarantine", quarantaeneText: "Whatever does not come from Publisher is moved to publisher/quarantaene/ instead of being deleted. Here you see what is there. Only delete it once you are sure it is not needed.",
      quarantaeneLeer: "The quarantine is empty.", q_einrichtung: "Moved during setup", q_abgleich: "Moved by an integrity check", q_eingang: "Letters Publisher could not read", q_unbekannt: "Not from Publisher",
      qDateien: "Files: {d} · {b}", qNichtLoeschbar: "Not created by Publisher. Delete it yourself via SFTP if you do not need it.",
      loeschen: "Delete permanently", loeschenFrage: "Delete permanently?", loeschenText: "{n} and all files in it disappear from the web space. This cannot be undone.", geloescht: "Deleted from quarantine.",
      ueAbgleichRot: "Web space: the integrity check found discrepancies ({z}).", ueAbgleichGelb: "Web space: the integrity check could only check in part ({z}).",
      notfall: "Emergency backup", notfallText: "After a transfer, Publisher places a backup of the whole website in publisher/sicherung/ at most once a day, encrypted for your recovery key. The last three stay there. If this computer is lost, you get the website back on a new one: during Publisher’s setup with “Restore from a backup …”.",
      nfLaeuft: "Transferring emergency backup …", nfJetzt: "Back up now", nfNicht: "No emergency backup", nfEinrichten: "Set up backups", nfLetzte: "Last emergency backup: {z}", nfNie: "No emergency backup on the web space yet.",
      nfGescheitert: "The emergency backup on {z} failed.", nfGestartet: "Emergency backup running.", nfSchon: "An emergency backup is already running.",
      nfOriginale: "Include the originals of images and files", nfOriginaleText: "Without the originals, the emergency backup is smaller. After restoring, only the images of the published website are there, not the original files.",
      nfOriginaleAn: "The originals are included.", nfOriginaleAus: "The originals are left out.",
      adresse: "Website address", adresseFehlt: "It applies to the whole website and is then found under Website › Details.", adresseHilfe: "For example www.example.org",
      passwortText: "Publisher signs in with it once, adds its own SSH key on the web space and forgets the password. If your web space does not accept keys, Publisher keeps the password in this computer’s keychain.",
      selbstEintragen: "Add the key yourself", mitPasswort: "Sign in with password", eingetragen: "Signed in. Publisher’s key is on the web space and the password is forgotten.",
      gemerkt: "Signed in. Your web space does not accept keys; the password is in this computer’s keychain.", suchen: "Find web folder",
      sucht: "Publisher is looking for the web folder …", nichtGefunden: "Web folder not found",
      nichtGefundenText: "At {a}, the test file appeared in none of the usual folders. Choose the folder your hosting provider serves the website from.",
      selbstWaehlen: "Choose folder yourself", stOnline: "Online at {a}", stHochgeladen: "Transferred {z}", stGeprueft: "checked {z}", stGesichert: "backed up {z}",
      einzelheiten: "Details for experts", einzelheitenAnsehen: "View details", verbindung: "Connection",
      einrichten: "Set up", ansehen: "View"
    },
    fr: {
      einleitung: "Relie ici le site à ton hébergement. Publisher transfère le site terminé par SFTP et relève les lettres du formulaire de contact. Publisher ne tourne pas sur l’hébergement.",
      einrichtung: "Configuration", schritt: "Étape {n}", erledigt: "Fait", aendern: "Modifier", abbrechen: "Annuler",
      s1: "Adresse et accès", s2: "Confirmer l’hébergement et se connecter", s3: "Dossier web et transfert",
      s1Text: "L’accès SFTP se trouve dans l’espace client de ton hébergeur, généralement sous SFTP ou SSH.",
      host: "Hôte", hostHilfe: "Par exemple sftp.example.org", port: "Port", benutzer: "Utilisateur", verbinden: "Se connecter",
      fpTitel: "Empreinte de l’hébergeur", fpText: "Compare-la caractère par caractère avec celle qu’indique ton hébergeur (souvent dans l’aide sur SSH). Si elle ne correspond pas, arrête : quelqu’un d’autre répond alors.",
      fpStimmt: "Correspond à l’empreinte de l’hébergeur", fpGemerkt: "Empreinte de l’hébergeur confirmée.",
      anders: "L’hébergement présente une autre clé que la dernière fois", andersText: "Enregistrée : {a}. Maintenant : {b}. Cela peut être un déménagement chez l’hébergeur ou une attaque. Demande à ton hébergeur avant de te reconnecter. Si tu te reconnectes, Publisher oublie la connexion et le mot de passe enregistré ; tu te connectes ensuite à nouveau.", anmeldungNeu: "Publisher a oublié la connexion. Confirme l’empreinte de l’hébergeur et connecte-toi à nouveau.",
      neuVerbinden: "Se reconnecter", anderer: "Un autre hébergement recommence la configuration", andererText: "Les dossiers et la liste des fichiers sont oubliés. Tout reste sur l’ancien hébergement.", vonVorn: "Recommencer la configuration",
      zugang: "{b}@{h}, port {p}",
      oeffentlich: "Clé publique", oeffentlichText: "Ajoute-la chez ton hébergeur (souvent « Clés SSH » ou « authorized_keys »). Elle ne révèle rien de secret.",
      kopieren: "Copier", kopiert: "Clé copiée.", mitSchluessel: "Se connecter avec la clé", passwort: "Mot de passe SFTP", anmelden: "Se connecter",
      angemeldetSchluessel: "Connecté avec la clé SSH", angemeldetPasswort: "Connecté avec le mot de passe", angemeldet: "Connecté.",
      s3Text: "Publisher dépose un fichier de test dans les dossiers habituels (par exemple public_html, htdocs ou html) et le récupère par l’adresse. Là où il apparaît se trouve le dossier web. Ensuite, Publisher transfère le site et le vérifie.",
      hoeher: "Dossier parent", ordnerLeer: "Ce dossier est vide.", weitere: "… et {n} autres", waehlen: "Choisir ce dossier",
      belegt: "Le dossier n’est pas vide", belegtText: "{n} éléments. Publisher les déplace vers publisher/quarantaene/ et ne supprime rien. Dans .well-known/ ne restent que ce dont les hébergeurs ont besoin pour les certificats (acme-challenge/) et security.txt.",
      verschieben: "Déplacer et choisir le dossier", gewaehlt: "Dossier web choisi.",
      webOrdner: "Dossier web : {o}", publisherDaneben: "publisher/ se trouve à côté : {o}", publisherInnen: "publisher/ se trouve dans le dossier web (le dossier au-dessus n’est pas accessible en écriture) : {o}",
      pruefenAdresse: "Vérifier l’adresse",
      mitHttps: "{a} répond en HTTPS avec un certificat valide.", ohneHttps: "{a} ne répond pas en HTTPS. Publisher ne transfère le site que lorsqu’il est accessible en HTTPS : configure un certificat chez ton hébergeur (souvent « SSL » ou « Let’s Encrypt »), puis vérifie à nouveau.",
      passtNicht: "Le fichier test n’est pas arrivé à cette adresse", geprueft: "Adresse vérifiée.",
      hochladen: "Transfert", jetztHochladen: "Transférer maintenant", erneut: "Transférer à nouveau", hochladenText: "Publier transfère le site tout seul. Seul ce qui a changé part ; ce que tu ne publies plus disparaît de l’hébergement.",
      laeuft: "Transfert …", gestartet: "Transfert en cours.", folgt: "Déjà en cours ; l’état le plus récent suivra.",
      sch_verbinden: "Connexion", sch_vergleichen: "Comparaison", sch_hochladen: "Transfert", sch_loeschen: "Rangement", sch_abschliessen: "Finalisation", sch_briefkasten: "Vérification de la boîte", sch_pruefen: "Autovérification", sch_abgleich: "Contrôle d’intégrité", sch_notfall: "Sauvegarde de secours",
      dateienStand: "{e} fichiers sur {n}", noch: "Jamais transféré.",
      zuletzt: "Dernier transfert : {z}", zahlen: "{h} fichiers nouveaux, {g} supprimés", fremd: "{n} éléments étrangers restent dans le dossier web.",
      gescheitert: "Le dernier transfert du {z} a échoué", nochmal: "Réessayer",
      nichtOnline: "Pas encore en ligne", nichtOnlineText: "Publier génère le site sur cet ordinateur. Il sera en ligne dès que ton hébergement sera connecté.", nichtOnlineLink: "Connecter l’hébergement",
      f_webspace_nicht_erreichbar: "L’hébergement était injoignable.", f_webspace_zeit: "L’hébergement a mis trop de temps à répondre.", f_host_schluessel_anders: "L’hébergement a présenté une autre clé.",
      f_anmeldung_abgelehnt: "L’hébergement a refusé la connexion.", f_kein_sftp: "L’hébergement ne propose pas SFTP.", f_webspace_rechte: "Publisher n’avait pas le droit d’y écrire.",
      f_webspace_verknuepfung: "Le dossier web contient un lien là où Publisher attend un dossier.", f_wurzel_verschoben: "Le dossier web ou publisher/ n’est plus là où Publisher le connaît.",
      f_webspace_sftp: "La connexion a été interrompue. Le prochain passage reprendra.", f_sonst: "Raison : {c}",
      selbst: "Autovérification", selbstText: "Publisher appelle le site par son adresse et vérifie que l’hébergement le sert exactement tel qu’il a été construit. Cela se fait après chaque transfert.",
      jetztPruefen: "Vérifier maintenant", geprueftAm: "Vérifié le {z}", nieGeprueft: "Pas encore vérifié.",
      st_gruen: "En ordre", st_gelb: "Remarque", st_rot: "Action requise",
      p_startseite: "Page d’accueil", p_weiterleitung: "HTTPS", p_koepfe: "En-têtes de sécurité", p_verborgen: "Dossiers cachés", p_skripte: "Scripts dans le dossier médias", p_wordpress: "Adresses WordPress",
      p_autor: "Pages d’auteur", p_briefkasten: "Boîte aux lettres", p_luecke: "Remplacement sans interruption",
      trennen: "Déconnecter l’hébergement", trennenFrage: "Déconnecter l’hébergement ?", trennenText: "Publisher oublie l’accès, les dossiers, les vérifications et la liste des fichiers ; le mot de passe et la clé SSH quittent le trousseau. Tout reste sur l’hébergement, y compris le site. La clé ajoutée ouvre toujours l’hébergement, même depuis d’anciennes sauvegardes : seule la suppression de la ligne « slowautomatics-publisher » dans .ssh/authorized_keys l’en exclut.",
      getrennt: "Hébergement déconnecté.",
      uePruefung: "Hébergement : pas encore configuré.", ueLaeuft: "Hébergement : transfert …", ueRot: "Hébergement : l’autovérification signale une action requise.",
      abgleich: "Contrôle d’intégrité", abgleichText: "Publisher compare l’hébergement avec le site transféré : contient-il exactement ce que tu as publié, et le serveur web le livre-t-il sans modification ? Cela se fait après chaque transfert, au démarrage et toutes les six heures.",
      abgleichLaeuft: "Contrôle d’intégrité en cours …", jetztAbgleichen: "Contrôler l’intégrité", jetztReparieren: "Réparer maintenant", abgleichGestartet: "Contrôle d’intégrité en cours.", abgleichSchon: "Un contrôle d’intégrité est déjà en cours.",
      abgleichAm: "Contrôlé le {z} ({a})", an_hochladen: "après le transfert", an_start: "au démarrage", an_takt: "planifié", an_knopf: "sur demande",
      nieAbgeglichen: "Pas encore contrôlé. Le premier contrôle d’intégrité suit le prochain transfert.", zahlenGeprueft: "{g} fichiers contrôlés", zahlenRepariert: "{r} réparés", offen: "Encore en suspens : {n}",
      reparieren: "Réparer automatiquement", reparierenText: "Les fichiers étrangers vont en quarantaine ; Publisher transfère à nouveau ce qui manque ou a changé. Rien n’est supprimé.",
      reparierenAn: "Réparation automatique activée.", reparierenAus: "Réparation automatique désactivée.",
      quarantaene: "Quarantaine", quarantaeneText: "Ce qui ne vient pas de Publisher est déplacé vers publisher/quarantaene/ au lieu d’être supprimé. Tu vois ici ce qui s’y trouve. Ne le supprime que lorsque tu es sûr qu’il n’est plus utile.",
      quarantaeneLeer: "La quarantaine est vide.", q_einrichtung: "Déplacé lors de la configuration", q_abgleich: "Déplacé par un contrôle d’intégrité", q_eingang: "Lettres que Publisher n’a pas pu lire", q_unbekannt: "Ne vient pas de Publisher",
      qDateien: "Fichiers : {d} · {b}", qNichtLoeschbar: "Pas créé par Publisher. Supprime-le toi-même par SFTP si tu n’en as pas besoin.",
      loeschen: "Supprimer définitivement", loeschenFrage: "Supprimer définitivement ?", loeschenText: "{n} disparaît de l’hébergement avec tous ses fichiers. C’est irréversible.", geloescht: "Supprimé de la quarantaine.",
      ueAbgleichRot: "Hébergement : le contrôle d’intégrité a trouvé des écarts ({z}).", ueAbgleichGelb: "Hébergement : le contrôle d’intégrité n’a pu contrôler qu’en partie ({z}).",
      notfall: "Sauvegarde de secours", notfallText: "Après un transfert, Publisher dépose au plus une fois par jour une sauvegarde de tout le site dans publisher/sicherung/, chiffrée pour ta clé de récupération. Les trois dernières y restent. Si cet ordinateur est perdu, tu récupères le site sur un nouveau : lors de la configuration de Publisher, avec « Restaurer depuis une sauvegarde … ».",
      nfLaeuft: "Transfert de la sauvegarde de secours …", nfJetzt: "Sauvegarder maintenant", nfNicht: "Pas de sauvegarde de secours", nfEinrichten: "Configurer les sauvegardes", nfLetzte: "Dernière sauvegarde de secours : {z}", nfNie: "Pas encore de sauvegarde de secours sur l’hébergement.",
      nfGescheitert: "La sauvegarde de secours du {z} a échoué.", nfGestartet: "Sauvegarde de secours en cours.", nfSchon: "Une sauvegarde de secours est déjà en cours.",
      nfOriginale: "Inclure les originaux des images et fichiers", nfOriginaleText: "Sans les originaux, la sauvegarde de secours est plus petite. Après la restauration, seules les images du site publié sont là, pas les fichiers originaux.",
      nfOriginaleAn: "Les originaux sont inclus.", nfOriginaleAus: "Les originaux sont exclus.",
      adresse: "Adresse du site", adresseFehlt: "Elle vaut pour tout le site et se trouve ensuite sous Site web › Informations.", adresseHilfe: "Par exemple www.example.org",
      passwortText: "Publisher s’en sert une seule fois pour se connecter, ajoute sa propre clé SSH sur l’hébergement et oublie le mot de passe. Si ton hébergement n’accepte pas de clés, Publisher garde le mot de passe dans le trousseau de cet ordinateur.",
      selbstEintragen: "Ajouter la clé soi-même", mitPasswort: "Se connecter avec le mot de passe", eingetragen: "Connecté. La clé de Publisher est sur l’hébergement, le mot de passe est oublié.",
      gemerkt: "Connecté. Ton hébergement n’accepte pas de clés ; le mot de passe est dans le trousseau de cet ordinateur.", suchen: "Trouver le dossier web",
      sucht: "Publisher cherche le dossier web …", nichtGefunden: "Dossier web introuvable",
      nichtGefundenText: "À l’adresse {a}, le fichier de test n’est apparu dans aucun des dossiers habituels. Choisis le dossier depuis lequel ton hébergeur sert le site.",
      selbstWaehlen: "Choisir le dossier soi-même", stOnline: "En ligne à l’adresse {a}", stHochgeladen: "Transféré {z}", stGeprueft: "vérifié {z}", stGesichert: "sauvegardé {z}",
      einzelheiten: "Détails pour spécialistes", einzelheitenAnsehen: "Voir les détails", verbindung: "Connexion",
      einrichten: "Configurer", ansehen: "Voir"
    },
    es: {
      einleitung: "Aquí conectas el sitio web con tu alojamiento. Publisher transfiere el sitio terminado por SFTP y recoge las cartas del formulario de contacto. Publisher no se ejecuta en el alojamiento.",
      einrichtung: "Configuración", schritt: "Paso {n}", erledigt: "Hecho", aendern: "Cambiar", abbrechen: "Cancelar",
      s1: "Dirección y acceso", s2: "Confirmar el alojamiento e iniciar sesión", s3: "Carpeta web y transferencia",
      s1Text: "El acceso SFTP está en el panel de tu proveedor de alojamiento, normalmente en SFTP o SSH.",
      host: "Host", hostHilfe: "Por ejemplo sftp.example.org", port: "Puerto", benutzer: "Usuario", verbinden: "Conectar",
      fpTitel: "Huella del proveedor", fpText: "Compárala carácter por carácter con la que indica tu proveedor (a menudo en la ayuda sobre SSH). Si no coincide, detente: entonces responde otra persona.",
      fpStimmt: "Coincide con la indicación del proveedor", fpGemerkt: "Huella del proveedor confirmada.",
      anders: "El alojamiento muestra una clave distinta a la de la última vez", andersText: "Guardada: {a}. Ahora: {b}. Puede ser una mudanza en tu proveedor o un ataque. Pregunta a tu proveedor antes de volver a conectar. Si vuelves a conectar, Publisher olvida el inicio de sesión y la contraseña guardada; después inicias sesión de nuevo.", anmeldungNeu: "Publisher ha olvidado el inicio de sesión. Confirma la huella del proveedor e inicia sesión de nuevo.",
      neuVerbinden: "Volver a conectar", anderer: "Otro alojamiento empieza la configuración de nuevo", andererText: "Las carpetas y la lista de archivos se olvidan. Todo se queda en el alojamiento anterior.", vonVorn: "Empezar de nuevo",
      zugang: "{b}@{h}, puerto {p}",
      oeffentlich: "Clave pública", oeffentlichText: "Añádela en tu proveedor (normalmente «Claves SSH» o «authorized_keys»). No revela nada secreto.",
      kopieren: "Copiar", kopiert: "Clave copiada.", mitSchluessel: "Iniciar sesión con la clave", passwort: "Contraseña de SFTP", anmelden: "Iniciar sesión",
      angemeldetSchluessel: "Sesión iniciada con clave SSH", angemeldetPasswort: "Sesión iniciada con contraseña", angemeldet: "Sesión iniciada.",
      s3Text: "Publisher coloca un archivo de prueba en las carpetas habituales (como public_html, htdocs o html) y lo pide por la dirección. Donde aparece está la carpeta web. Después, Publisher transfiere el sitio y lo comprueba.",
      hoeher: "Carpeta superior", ordnerLeer: "Esta carpeta está vacía.", weitere: "… y {n} más", waehlen: "Elegir esta carpeta",
      belegt: "La carpeta no está vacía", belegtText: "{n} elementos. Publisher los mueve a publisher/quarantaene/ y no elimina nada. En .well-known/ solo se queda lo que los proveedores necesitan para los certificados (acme-challenge/) y security.txt.",
      verschieben: "Mover y elegir la carpeta", gewaehlt: "Carpeta web elegida.",
      webOrdner: "Carpeta web: {o}", publisherDaneben: "publisher/ está al lado: {o}", publisherInnen: "publisher/ está dentro de la carpeta web (la carpeta superior no admite escritura): {o}",
      pruefenAdresse: "Comprobar la dirección",
      mitHttps: "{a} responde por HTTPS con un certificado válido.", ohneHttps: "{a} no responde por HTTPS. Publisher solo transfiere el sitio cuando se puede abrir por HTTPS: configura un certificado en tu proveedor (a menudo «SSL» o «Let’s Encrypt») y vuelve a comprobar.",
      passtNicht: "El archivo de prueba no llegó a esta dirección", geprueft: "Dirección comprobada.",
      hochladen: "Transferencia", jetztHochladen: "Transferir ahora", erneut: "Transferir de nuevo", hochladenText: "Publicar transfiere el sitio por sí solo. Solo sale lo que ha cambiado; lo que ya no publicas desaparece del alojamiento.",
      laeuft: "Transfiriendo …", gestartet: "Transferencia en curso.", folgt: "Ya está en curso; después sigue el estado más reciente.",
      sch_verbinden: "Conectando", sch_vergleichen: "Comparando", sch_hochladen: "Transfiriendo", sch_loeschen: "Ordenando", sch_abschliessen: "Terminando", sch_briefkasten: "Comprobando el buzón", sch_pruefen: "Autocomprobación", sch_abgleich: "Comprobación de integridad", sch_notfall: "Copia de emergencia",
      dateienStand: "{e} de {n} archivos", noch: "Todavía no se ha transferido.",
      zuletzt: "Última transferencia: {z}", zahlen: "{h} archivos nuevos, {g} eliminados", fremd: "{n} elementos ajenos se quedan en la carpeta web.",
      gescheitert: "La última transferencia del {z} ha fallado", nochmal: "Reintentar",
      nichtOnline: "Aún no está en línea", nichtOnlineText: "Publicar genera el sitio en este ordenador. Estará en línea en cuanto tu alojamiento web esté conectado.", nichtOnlineLink: "Conectar el alojamiento",
      f_webspace_nicht_erreichbar: "No se pudo llegar al alojamiento.", f_webspace_zeit: "El alojamiento tardó demasiado en responder.", f_host_schluessel_anders: "El alojamiento mostró una clave distinta.",
      f_anmeldung_abgelehnt: "El alojamiento rechazó el inicio de sesión.", f_kein_sftp: "El alojamiento no ofrece SFTP.", f_webspace_rechte: "Publisher no tenía permiso para escribir allí.",
      f_webspace_verknuepfung: "En la carpeta web hay un enlace donde Publisher espera una carpeta.", f_wurzel_verschoben: "La carpeta web o publisher/ ya no está donde Publisher la conoce.",
      f_webspace_sftp: "La conexión se interrumpió. La próxima vez continúa.", f_sonst: "Motivo: {c}",
      selbst: "Autocomprobación", selbstText: "Publisher pide el sitio por su dirección y comprueba si el alojamiento lo sirve tal como se construyó. Esto ocurre después de cada transferencia.",
      jetztPruefen: "Comprobar ahora", geprueftAm: "Comprobado el {z}", nieGeprueft: "Todavía sin comprobar.",
      st_gruen: "Correcto", st_gelb: "Aviso", st_rot: "Hay que actuar",
      p_startseite: "Página de inicio", p_weiterleitung: "HTTPS", p_koepfe: "Cabeceras de seguridad", p_verborgen: "Carpetas ocultas", p_skripte: "Scripts en la carpeta de medios", p_wordpress: "Direcciones de WordPress",
      p_autor: "Páginas de autor", p_briefkasten: "Buzón", p_luecke: "Sustitución sin huecos",
      trennen: "Desconectar el alojamiento", trennenFrage: "¿Desconectar el alojamiento?", trennenText: "Publisher olvida el acceso, las carpetas, las comprobaciones y la lista de archivos; la contraseña y la clave SSH salen del llavero. Todo se queda en el alojamiento, también el sitio. La clave añadida sigue abriendo el alojamiento, también desde copias antiguas: solo eliminar la línea con «slowautomatics-publisher» en .ssh/authorized_keys la deja fuera.",
      getrennt: "Alojamiento desconectado.",
      uePruefung: "Alojamiento: todavía sin configurar.", ueLaeuft: "Alojamiento: transfiriendo …", ueRot: "Alojamiento: la autocomprobación indica que hay que actuar.",
      abgleich: "Comprobación de integridad", abgleichText: "Publisher compara el alojamiento con el sitio transferido: ¿contiene exactamente lo que publicaste y lo entrega el servidor web sin cambios? Esto ocurre después de cada transferencia, al arrancar y cada seis horas.",
      abgleichLaeuft: "Comprobación de integridad en curso …", jetztAbgleichen: "Comprobar la integridad", jetztReparieren: "Reparar ahora", abgleichGestartet: "Comprobación de integridad en curso.", abgleichSchon: "Ya hay una comprobación de integridad en curso.",
      abgleichAm: "Comprobado el {z} ({a})", an_hochladen: "tras la transferencia", an_start: "al arrancar", an_takt: "programada", an_knopf: "a petición",
      nieAbgeglichen: "Todavía sin comprobar. La primera comprobación de integridad sigue a la próxima transferencia.", zahlenGeprueft: "{g} archivos comprobados", zahlenRepariert: "{r} reparados", offen: "Pendientes: {n}",
      reparieren: "Reparar automáticamente", reparierenText: "Lo ajeno va a la cuarentena; Publisher vuelve a transferir lo que falta o ha cambiado. No se elimina nada.",
      reparierenAn: "Reparación automática activada.", reparierenAus: "Reparación automática desactivada.",
      quarantaene: "Cuarentena", quarantaeneText: "Lo que no viene de Publisher se mueve a publisher/quarantaene/ en lugar de eliminarse. Aquí ves lo que hay. Elimínalo solo cuando estés seguro de que no hace falta.",
      quarantaeneLeer: "La cuarentena está vacía.", q_einrichtung: "Movido durante la configuración", q_abgleich: "Movido por una comprobación de integridad", q_eingang: "Cartas que Publisher no pudo leer", q_unbekannt: "No viene de Publisher",
      qDateien: "Archivos: {d} · {b}", qNichtLoeschbar: "No lo creó Publisher. Elimínalo tú mismo por SFTP si no lo necesitas.",
      loeschen: "Eliminar definitivamente", loeschenFrage: "¿Eliminar definitivamente?", loeschenText: "{n} desaparece del alojamiento con todos sus archivos. No se puede deshacer.", geloescht: "Eliminado de la cuarentena.",
      ueAbgleichRot: "Alojamiento: la comprobación de integridad encontró diferencias ({z}).", ueAbgleichGelb: "Alojamiento: la comprobación de integridad solo pudo comprobar en parte ({z}).",
      notfall: "Copia de emergencia", notfallText: "Después de una transferencia, Publisher deja como mucho una vez al día una copia de todo el sitio en publisher/sicherung/, cifrada para tu clave de recuperación. Las tres últimas se quedan allí. Si pierdes este ordenador, recuperas el sitio en uno nuevo: en la configuración de Publisher con «Restaurar desde una copia de seguridad …».",
      nfLaeuft: "Transfiriendo la copia de emergencia …", nfJetzt: "Guardar copia ahora", nfNicht: "Sin copia de emergencia", nfEinrichten: "Configurar las copias", nfLetzte: "Última copia de emergencia: {z}", nfNie: "Todavía no hay copia de emergencia en el alojamiento.",
      nfGescheitert: "La copia de emergencia del {z} ha fallado.", nfGestartet: "Copia de emergencia en curso.", nfSchon: "Ya hay una copia de emergencia en curso.",
      nfOriginale: "Incluir los originales de imágenes y archivos", nfOriginaleText: "Sin los originales, la copia de emergencia es más pequeña. Tras restaurar solo estarán las imágenes del sitio publicado, no los archivos originales.",
      nfOriginaleAn: "Los originales se incluyen.", nfOriginaleAus: "Los originales se dejan fuera.",
      adresse: "Dirección del sitio", adresseFehlt: "Vale para todo el sitio y después está en Sitio web › Datos.", adresseHilfe: "Por ejemplo www.example.org",
      passwortText: "Publisher inicia sesión con ella una sola vez, añade su propia clave SSH en el alojamiento y olvida la contraseña. Si tu alojamiento no acepta claves, Publisher guarda la contraseña en el llavero de este ordenador.",
      selbstEintragen: "Añadir la clave a mano", mitPasswort: "Iniciar sesión con contraseña", eingetragen: "Sesión iniciada. La clave de Publisher está en el alojamiento y la contraseña se olvidó.",
      gemerkt: "Sesión iniciada. Tu alojamiento no acepta claves; la contraseña está en el llavero de este ordenador.", suchen: "Buscar la carpeta web",
      sucht: "Publisher busca la carpeta web …", nichtGefunden: "Carpeta web no encontrada",
      nichtGefundenText: "En {a}, el archivo de prueba no apareció en ninguna de las carpetas habituales. Elige la carpeta desde la que tu proveedor sirve el sitio.",
      selbstWaehlen: "Elegir la carpeta a mano", stOnline: "En línea en {a}", stHochgeladen: "Transferido {z}", stGeprueft: "comprobado {z}", stGesichert: "copia de seguridad {z}",
      einzelheiten: "Detalles para especialistas", einzelheitenAnsehen: "Ver detalles", verbindung: "Conexión",
      einrichten: "Configurar", ansehen: "Ver"
    }
  });

  // ------------------------------------------------------------ Zustand
  // form: Eingaben zu Adresse und Zugang; offen: aufgeklappte erledigte Schritte; laeuft: der Befehl,
  // der gerade läuft; fehler: {schritt, text, code, details}; ordner: die gezeigte Ordnerliste;
  // frage: offene Rückfrage ("trennen", "quarantaene" mit qName); waehlen: Ordnerwahl offen; suche: Ergebnis
  // der Ordnersuche; einzelheiten: „Einzelheiten für Fachleute“ aufgeklappt; lief: Lief beim letzten
  // Zeichnen eine Übertragung oder ein Abgleich? (Danach Abgleich und Quarantäne frisch lesen.)
  var W = { form: null, art: null, passwort: "", offen: {}, laeuft: null, fehler: null, ordner: null, waehlen: false, suche: null, frage: null, qName: null, timer: 0, ergebnis: null,
    lief: false, einzelheiten: false };

  function daten(neu) { return B.daten("webspace", "webspace_lesen", {}, neu); }
  function wert() { var e = daten(); return e && e.status === "ok" ? e.wert : null; }
  function auffrischen() { daten(true); }
  function fehlerText(f) { return (f && f.text) || t("b.fehler"); }

  function gemerkt(schluessel) { var e = P.zustand.daten && P.zustand.daten[schluessel]; return e && e.status === "ok" ? e : null; }
  function abgleichDaten(neu) { return B.daten("wsp-abgleich", "abgleich_lesen", {}, neu); }
  function quarantaeneDaten(neu) { return B.daten("wsp-quarantaene", "quarantaene_lesen", {}, neu); }
  /** Abgleich und Quarantäne beim nächsten Zeichnen frisch lesen (nach Trennen, anderem Ordner, Betreten). */
  function abgleichVergessen() { var d = P.zustand.daten || {}; delete d["wsp-abgleich"]; delete d["wsp-quarantaene"]; }

  /** Solange übertragen oder abgeglichen wird, alle Sekunde den Stand neu lesen; danach einmal den
   *  Abgleich und (wenn gezeigt) die Quarantäne. */
  function beobachten(w) {
    var a = gemerkt("wsp-abgleich"), lauf = !!(w && w.fortschritt) || !!(a && a.wert.laeuft);
    if (W.lief && !lauf) {
      if (a) abgleichDaten(true);
      if (gemerkt("wsp-quarantaene")) quarantaeneDaten(true);
    }
    W.lief = lauf;
    if (!lauf || W.timer) return;
    W.timer = setTimeout(function () {
      W.timer = 0;
      // Der Knopf „Veröffentlichen“ zeigt die Übertragung auf jeder Seite (ab Etappe 1).
      auffrischen();
      if (P.zustand.weg && P.zustand.weg.name === "website" && gemerkt("wsp-abgleich")) abgleichDaten(true);
    }, 1000);
  }

  /** Einen Befehl ausführen; Fehler gehören zu einem Schritt (1 bis 3) oder Abschnitt („hochladen“, „pruefen“). */
  function schrittBefehl(schritt, name, args) {
    W.laeuft = name; W.fehler = null; P.planen();
    return Verbindung.befehl(name, args || {}).then(function (r) {
      W.laeuft = null; auffrischen(); P.planen(); return r;
    }, function (f) {
      W.laeuft = null; W.fehler = { schritt: schritt, text: fehlerText(f), code: f && f.code, details: (f && f.details) || null };
      auffrischen(); P.planen(); throw f;
    });
  }
  function still() { /* Der Fehler steht schon am Schritt. */ }
  /** Nach der geprüften Adresse geht eine vorhandene Veröffentlichung gleich hinaus
   *  (docs/VEREINFACHUNG.md › Etappe 0): Sonst bliebe „Jetzt veröffentlichen“ ohne Änderung gesperrt.
   *  Nur wenn der Webspace eingerichtet ist und die erzeugte Website hinausdarf (wie
   *  schaufenster::nach_veroeffentlichen); ein Fehler des Laufs steht danach auf der Statuskarte. */
  function gleichUebertragen() {
    Promise.all([Verbindung.befehl("webspace_lesen", {}), Verbindung.befehl("website_veroeffentlichung", {})]).then(function (r) {
      var a = r[1] && r[1].ausgabe;
      if (!r[0] || !hatZiel(r[0]) || !a || !a.ordner || a.veraltet || a.fehler || a.nichtHochladbar) return;
      return Verbindung.befehl("webspace_hochladen", {}).then(function () { auffrischen(); P.planen(); });
    }).then(null, function () { auffrischen(); P.planen(); });
  }

  function fehlerZeile(schritt) {
    var f = W.fehler;
    if (!f || f.schritt !== schritt || ["host_schluessel_anders", "webspace_anderer", "webordner_belegt", "adresse_passt_nicht"].indexOf(f.code) >= 0) return null;
    return h("p", { class: "wsp-fehler", role: "alert", "data-k": "wsp-fehler-" + schritt }, icon("warning-circle"), h("span", null, f.text));
  }
  function knopf(text, k, onClick, o) { return knopfIn(W, text, k, onClick, o); }
  function feld(id, label, input, hilfe) { return feldIn({ k: "wsp" }, id, label, input, hilfe); }
  function wann(iso) { return iso ? P.zeit(iso) : ""; }

  /** Ein Grund des Kerns ({ergebnis, status?, text?}) als kurzer Text. */
  function grundText(g) { return !g ? "" : typeof g === "string" ? g : [g.status ? "HTTP " + g.status : null, g.text || null].filter(Boolean).join(" · ") || g.ergebnis || ""; }

  // ------------------------------------------------------------ Teile für beide Wege
  /* Website › Webspace und „Vom Webspace“ (werkstatt.js) zeigen Fingerabdruck, Anmeldung und Ordnerwahl
   * mit denselben Teilen (P.webspace.teile), so wie webspace_* und werkstatt_webspace_* eine Reihe sind.
   * c: {k: Präfix der Kennungen, laeuft: der Befehl, der gerade läuft, oder null, autofokus?}. */
  function knopfIn(c, text, k, onClick, o) {
    o = o || {};
    return h("button", { class: "btn " + (o.primaer ? "btn-primary" : "btn-secondary"), type: o.submit ? "submit" : "button", "data-k": k, "data-gefahr": o.gefahr ? "1" : null,
      disabled: !!c.laeuft || o.aus || null, onClick: onClick || null }, o.icon ? icon(o.icon) : null, text);
  }
  /** Ein Feld mit Beschriftung und Hilfe; mit `fehler` steht der Fehler am Feld (aria-invalid). */
  function feldIn(c, id, label, input, hilfe, fehler) {
    var n = c.k + "-" + id;
    input.id = n; input["data-k"] = n;
    if (fehler) { input["aria-invalid"] = "true"; input["aria-describedby"] = n + "-fehler"; } else if (hilfe) input["aria-describedby"] = n + "-hilfe";
    return h("div", { class: "wsp-feld" }, h("label", { for: n }, label), h("input", input),
      fehler ? h("span", { class: "wsp-fehler", id: n + "-fehler", role: "alert" }, icon("warning-circle"), h("span", null, fehler))
        : hilfe ? h("span", { class: "wsp-hilfe", id: n + "-hilfe" }, hilfe) : null);
  }
  /** Der Fingerabdruck des Hosters; erst nach „Stimmt“ fragt Publisher nach einem Passwort (4.6). */
  function fingerabdruck(c, gezeigt, bestaetigen) {
    return h("div", { class: "wsp-fingerabdruck", "data-k": c.k + "-gezeigt", tabindex: "-1" },
      h("b", null, t("wsp.fpTitel")),
      h("code", { class: "wsp-code", "data-k": c.k + "-fingerabdruck", translate: "no" }, gezeigt.art + " " + gezeigt.fingerabdruck),
      h("p", null, t("wsp.fpText")),
      knopfIn(c, t("wsp.fpStimmt"), c.k + "-bestaetigen", bestaetigen, { primaer: true, icon: "check" }));
  }
  /** Einmal mit dem Passwort anmelden (Publisher trägt seinen Schlüssel ein) oder mit dem selbst
   *  eingetragenen Schlüssel. a: {selbst, ssh (Ladezustand von {oeffentlich}), passwort, setzen(p),
   *  anmelden(art), umschalten(selbst)}. */
  function anmeldungTeil(c, a) {
    var oeff = a.ssh && a.ssh.status === "ok" ? a.ssh.wert.oeffentlich : null, meldetAn = /anmelden$/.test(c.laeuft || "");
    if (a.selbst) return h("div", { class: "wsp-schluessel" },
      h("b", null, t("wsp.oeffentlich")),
      h("p", null, t("wsp.oeffentlichText")),
      B.jeNach(a.ssh, t("wsp.oeffentlich"), function () {
        return h("div", { class: "wsp-schluessel-zeile" },
          h("code", { class: "wsp-code wsp-umbruch", "data-k": c.k + "-ssh-oeffentlich", translate: "no" }, oeff),
          knopfIn(c, t("wsp.kopieren"), c.k + "-ssh-kopieren", function () { B.kopieren(oeff, t("wsp.kopiert")); }, { icon: "copy" }));
      }),
      h("div", { class: "wsp-knoepfe" },
        knopfIn(c, t("wsp.mitSchluessel"), c.k + "-anmelden-schluessel", function () { a.anmelden("schluessel"); }, { primaer: true, aus: !oeff, icon: meldetAn ? "circle-notch" : "key" }),
        knopfIn(c, t("wsp.mitPasswort"), c.k + "-mit-passwort", function () { a.umschalten(false); }, { icon: "password" })));
    return [h("p", { class: "web-p" }, t("wsp.passwortText")),
      h("form", { class: "wsp-raster", "data-k": c.k + "-passwort-form", novalidate: true, autocomplete: "off", onSubmit: function (e) { e.preventDefault(); a.anmelden("passwort"); } },
        feldIn(c, "passwort", t("wsp.passwort"), { class: "input", type: "password", value: a.passwort, autocomplete: "off", maxlength: "1024", readonly: c.laeuft ? true : null,
          "data-autofokus": c.autofokus ? c.k + "-passwort" : null, onInput: function (e) { a.setzen(e.target.value); } }),
        h("div", { class: "wsp-knoepfe" },
          knopfIn(c, t("wsp.anmelden"), c.k + "-anmelden-passwort", null, { submit: true, primaer: true, icon: meldetAn ? "circle-notch" : "sign-in" }),
          knopfIn(c, t("wsp.selbstEintragen"), c.k + "-selbst-eintragen", function () { a.umschalten(true); }, { icon: "key" })))];
  }
  /** Die Ordnerwahl über SFTP: o ist der Ladezustand von {pfad, eltern, eintraege, weitere}. */
  function ordnerTeil(c, o, laden, waehlen) {
    return B.jeNach(o, t("wsp.s3"), function (o) {
      var ordner = o.eintraege.filter(function (x) { return x.art === "ordner"; }), rest = o.eintraege.filter(function (x) { return x.art !== "ordner"; });
      return h("div", { class: "wsp-ordner", "data-k": c.k + "-ordner" },
        h("div", { class: "wsp-ordner-kopf" },
          h("code", { class: "wsp-code", "data-k": c.k + "-ordner-pfad", translate: "no" }, o.pfad),
          o.eltern ? knopfIn(c, t("wsp.hoeher"), c.k + "-ordner-hoeher", function () { laden(o.eltern); }, { icon: "arrow-elbow-left-up" }) : null),
        o.eintraege.length ? h("ul", { class: "wsp-ordner-liste" },
          // Die Kennung kommt aus der Stelle, nicht aus dem Namen: Ein Ordnername ist fremder Text.
          ordner.map(function (x, i) {
            return h("li", null, h("button", { class: "wsp-ordner-eintrag", type: "button", "data-k": c.k + "-ordner-nr-" + i, disabled: c.laeuft ? true : null,
              onClick: function () { laden((o.pfad === "/" ? "" : o.pfad) + "/" + x.name); } }, icon("folder"), h("span", null, x.name)));
          }),
          rest.map(function (x) {
            return h("li", { class: "wsp-ordner-datei" }, icon(x.art === "verknuepfung" ? "link-simple" : "file"), h("span", null, x.name), x.art === "datei" ? h("span", { class: "wsp-meta" }, P.groesse(x.groesse)) : null);
          })) : h("p", { class: "wsp-leer" }, t("wsp.ordnerLeer")),
        o.weitere ? h("p", { class: "wsp-meta" }, t("wsp.weitere", { n: o.weitere })) : null,
        h("div", { class: "wsp-knoepfe" }, knopfIn(c, t("wsp.waehlen"), c.k + "-ordner-waehlen", function () { waehlen(o.pfad); }, { primaer: true, aus: o.pfad === "/", icon: "check" })));
    });
  }

  // ------------------------------------------------------------ 1. Adresse und Zugang
  function formular(w) {
    if (!W.form) W.form = { adresse: "", host: (w && w.host) || "", port: String((w && w.port) || 22), benutzer: (w && w.benutzer) || "" };
    return W.form;
  }
  /** Fehlt die Adresse der Website noch, zuerst sie (sie gilt für die ganze Website), dann der Zugang. */
  function verbinden(neu, s) {
    var f = W.form, port = parseInt(f.port, 10);
    var vorher = s && !s.adresse ? schrittBefehl(1, "website_grunddaten_setzen", { adresse: f.adresse.trim() }).then(function (r) {
      f.adresse = "";
      P.websiteStand.website({ adresse: r.adresse });
      if (P.zustand.website) P.zustand.website = Object.assign({}, P.zustand.website, { adresse: r.adresse });
    }) : Promise.resolve();
    vorher.then(function () {
      return schrittBefehl(1, "webspace_verbinden", { host: f.host.trim(), port: isNaN(port) ? 22 : port, benutzer: f.benutzer.trim(), neu: !!neu });
    }).then(function (r) { W.offen[1] = false; if (r && r.anmeldungZurueckgesetzt) B.toast(t("wsp.anmeldungNeu")); }, still);
  }
  /** Die Adresse der Website mit dem Weg zu der einen Stelle, an der man sie ändert (Website › Angaben). */
  function adresseAendern(k) {
    return h("a", { class: "wsp-link", href: P.adresse("website", "angaben"), "data-k": k, "aria-label": t("wsp.adresse") + ": " + t("wsp.aendern"), onClick: function () { P.websiteFokus = "ws-adresse"; } }, t("wsp.aendern"));
  }
  function zugangInhalt(w, s) {
    var f = formular(w), fx = W.fehler && W.fehler.schritt === 1 ? W.fehler : null, nur = W.laeuft ? true : null;
    return [
      s && s.adresse ? h("p", { class: "wsp-adresse", "data-k": "wsp-adresse-zeile" }, icon("globe-simple"),
        h("span", null, t("wsp.adresse") + ": ", h("code", { class: "wsp-code", translate: "no" }, s.adresse)), adresseAendern("wsp-adresse-aendern")) : null,
      h("p", { class: "web-p" }, t("wsp.s1Text")),
      h("form", { class: "wsp-raster wsp-server", "data-k": "wsp-server", onSubmit: function (e) { e.preventDefault(); verbinden(false, s); } },
        s && s.adresse ? null : h("div", { class: "wsp-feld-breit" }, feld("adresse", t("wsp.adresse"), { class: "input", value: f.adresse, inputmode: "url", autocapitalize: "none", autocomplete: "off", spellcheck: "false", maxlength: "253", required: true, readonly: nur,
          onInput: function (e) { f.adresse = e.target.value; } }, t("wsp.adresseHilfe") + ". " + t("wsp.adresseFehlt"))),
        feld("host", t("wsp.host"), { class: "input", value: f.host, autocomplete: "off", spellcheck: "false", maxlength: "253", required: true, readonly: nur, onInput: function (e) { f.host = e.target.value; } }, t("wsp.hostHilfe")),
        feld("port", t("wsp.port"), { class: "input wsp-port", value: f.port, inputmode: "numeric", maxlength: "5", readonly: nur, onInput: function (e) { f.port = e.target.value; } }),
        feld("benutzer", t("wsp.benutzer"), { class: "input", value: f.benutzer, autocomplete: "off", spellcheck: "false", maxlength: "64", required: true, readonly: nur, onInput: function (e) { f.benutzer = e.target.value; } }),
        h("div", { class: "wsp-knoepfe" }, knopf(t("wsp.verbinden"), "wsp-verbinden", null, { submit: true, primaer: true, icon: W.laeuft === "webspace_verbinden" ? "circle-notch" : "plugs-connected" }))),
      fehlerZeile(1),
      fx && fx.code === "host_schluessel_anders" ? h("div", { class: "wsp-warnung", role: "alert", "data-k": "wsp-anders" },
        h("b", null, t("wsp.anders")),
        h("p", null, t("wsp.andersText", { a: (fx.details || {}).gemerkt || "", b: (fx.details || {}).gezeigt || "" })),
        knopf(t("wsp.neuVerbinden"), "wsp-neu-verbinden", function () { verbinden(true, s); }, { gefahr: true })) : null,
      fx && fx.code === "webspace_anderer" ? h("div", { class: "wsp-warnung", role: "alert", "data-k": "wsp-anderer" },
        h("b", null, t("wsp.anderer")), h("p", null, fx.text + " " + t("wsp.andererText")),
        knopf(t("wsp.vonVorn"), "wsp-von-vorn", function () { verbinden(true, s); }, { gefahr: true })) : null];
  }
  function zugangKurz(w, s) {
    return [s && s.adresse ? h("code", { class: "wsp-code", "data-k": "wsp-adresse-kurz" }, s.adresse) : null, h("span", null, t("wsp.zugang", { b: w.benutzer, h: w.host, p: w.port }))];
  }

  // ------------------------------------------------------------ 2. Webspace bestätigen und anmelden
  function sshDaten() { return B.daten("wsp-ssh", "webspace_ssh_schluessel", {}); }
  function anmelden(art) {
    var args = { art: art };
    if (art === "passwort") args.passwort = W.passwort;
    // Das Passwort bleibt nur bis zum Versuch in der Seite.
    W.passwort = "";
    schrittBefehl(2, "webspace_anmelden", args).then(function (r) {
      W.offen[2] = false; W.art = null;
      B.toast(t(art === "schluessel" ? "wsp.angemeldet" : r && r.schluesselEingetragen ? "wsp.eingetragen" : "wsp.gemerkt"));
      W.schluesselFehler = (r && r.schluesselFehler) || null;
      // Den Web-Ordner sucht Publisher nur beim ersten Einrichten; ein gewählter bleibt.
      var w = wert();
      if (!w || !w.webOrdner) ordnerFinden();
    }, still);
  }
  function anmeldungInhalt(w) {
    var c = { k: "wsp", laeuft: W.laeuft }, gezeigt = w.gezeigt, selbst = W.art === "schluessel";
    return [gezeigt ? fingerabdruck(c, gezeigt, function () {
      schrittBefehl(2, "webspace_host_bestaetigen", { fingerabdruck: gezeigt.fingerabdruck }).then(function () { B.toast(t("wsp.fpGemerkt")); }, still);
    }) : anmeldungTeil(c, { selbst: selbst, ssh: selbst ? sshDaten() : null, passwort: W.passwort, setzen: function (p) { W.passwort = p; }, anmelden: anmelden,
      umschalten: function (an) { W.art = an ? "schluessel" : null; W.fehler = null; P.planen(); } }),
    fehlerZeile(2)];
  }
  /** Mit Passwort heißt hier: Der Webspace nahm den Schlüssel nicht an, oder Publisher konnte ihn
   *  nicht eintragen (der Grund darunter). Das steht dauerhaft da, nicht nur im Toast, den das Suchen
   *  des Ordners gleich überschreibt. */
  function anmeldungKurz(w) {
    var grund = w.anmeldung === "passwort" && W.schluesselFehler;
    return [h("span", null, t(w.anmeldung === "passwort" ? "wsp.gemerkt" : "wsp.angemeldetSchluessel")),
      grund ? h("span", { class: "wsp-fehler", "data-k": "wsp-schluessel-grund" }, icon("warning-circle"), h("span", null, grund)) : null, w.angemeldet ? h("span", { class: "wsp-meta" }, wann(w.angemeldet)) : null,
      h("code", { class: "wsp-code" }, w.hostSchluessel.art + " " + w.hostSchluessel.fingerabdruck)];
  }

  // ------------------------------------------------------------ 3. Web-Ordner und Übertragung
  /** Sucht den Web-Ordner mit der Probedatei und wählt ihn; ohne Fund wählt man ihn selbst. */
  function ordnerFinden() {
    W.suche = null; W.waehlen = false; W.ergebnis = null;
    schrittBefehl(3, "webspace_ordner_finden").then(function (r) {
      W.suche = r;
      if (r.webOrdner) ordnerSetzen(r.webOrdner, false); else { W.waehlen = true; W.ordner = null; P.planen(); }
    }, still);
  }
  function ordnerLaden(pfad) {
    W.ordner = { status: "laedt" };
    P.planen();
    B.juengste("wsp-ordner", Verbindung.befehl("webspace_ordner", pfad ? { pfad: pfad } : {})).then(function (r) {
      W.ordner = { status: "ok", wert: r }; P.planen();
    }, function (f) { W.ordner = { status: "fehler", fehler: f }; P.planen(); });
  }
  /** Wählt den Ordner (Belegtes erst nach Rückfrage in die Quarantäne) und prüft danach die Adresse. */
  function ordnerSetzen(pfad, quarantaene) {
    schrittBefehl(3, "webspace_ordner_setzen", { webOrdner: pfad, quarantaene: !!quarantaene }).then(function () {
      abgleichVergessen();
      W.ordner = null; W.waehlen = false; B.toast(t("wsp.gewaehlt"));
      adressePruefen();
    }, still);
  }
  function adressePruefen() {
    W.ergebnis = null;
    schrittBefehl(3, "webspace_adresse_pruefen").then(function (x) { W.ergebnis = x; W.offen[3] = false; B.toast(t("wsp.geprueft")); gleichUebertragen(); }, still);
  }
  function ordnerWahl(w) {
    if (!W.ordner) ordnerLaden(w.webOrdner || null);
    return ordnerTeil({ k: "wsp", laeuft: W.laeuft }, W.ordner, ordnerLaden, function (pfad) { ordnerSetzen(pfad, false); });
  }
  function ordnerInhalt(w, s) {
    var fx = W.fehler && W.fehler.schritt === 3 ? W.fehler : null, belegt = fx && fx.code === "webordner_belegt" ? fx : null, passt = fx && fx.code === "adresse_passt_nicht" ? fx : null;
    var r = W.ergebnis || (w.adresseGeprueft && w.webOrdner ? { adresse: w.adresse, https: !!w.https } : null);
    var nichtGefunden = W.suche && !W.suche.webOrdner;
    return [
      h("p", { class: "web-p" }, t("wsp.s3Text")),
      W.laeuft === "webspace_ordner_finden" ? h("p", { class: "wsp-stufe", role: "status", "data-k": "wsp-sucht" }, icon("circle-notch"), h("b", null, t("wsp.sucht"))) : null,
      nichtGefunden ? B.hinweis({ icon: "magnifying-glass", art: "warnung", k: "wsp-nicht-gefunden", titel: t("wsp.nichtGefunden"), text: t("wsp.nichtGefundenText", { a: (s && s.adresse) || "" }) }) : null,
      w.webOrdner && !belegt ? h("p", { class: "wsp-adresse", "data-k": "wsp-web-ordner" }, icon("folder"), h("span", null, t("wsp.webOrdner", { o: w.webOrdner }))) : null,
      r && !passt ? h("p", { class: "wsp-ergebnis", role: "status", "data-k": "wsp-adresse-ergebnis", "data-gut": r.https ? "1" : null }, icon(r.https ? "lock-simple" : "lock-simple-open"),
        h("span", null, t(r.https ? "wsp.mitHttps" : "wsp.ohneHttps", { a: r.adresse }), r.httpsGrund ? " " + grundText(r.httpsGrund) : "")) : null,
      belegt ? h("div", { class: "wsp-warnung", role: "alert", "data-k": "wsp-belegt" },
        h("b", null, t("wsp.belegt")),
        h("p", null, t("wsp.belegtText", { n: (belegt.details || {}).anzahl || 0 })),
        h("ul", { class: "wsp-belegt-liste" }, ((belegt.details || {}).eintraege || []).slice(0, 12).map(function (x) { return h("li", null, h("code", null, x.name)); })),
        ((belegt.details || {}).anzahl || 0) > 12 ? h("p", { class: "wsp-meta" }, t("wsp.weitere", { n: belegt.details.anzahl - 12 })) : null,
        knopf(t("wsp.verschieben"), "wsp-quarantaene", function () { ordnerSetzen((belegt.details || {}).webOrdner, true); }, { gefahr: true, icon: "archive" })) : null,
      passt ? h("div", { class: "wsp-warnung", role: "alert", "data-k": "wsp-passt-nicht" },
        h("b", null, t("wsp.passtNicht")), h("p", null, passt.text),
        h("ul", { class: "wsp-belegt-liste" }, ["https", "http"].map(function (art) {
          var x = (passt.details || {})[art]; if (!x) return null;
          return h("li", null, h("b", null, art.toUpperCase() + ": "), [x.ergebnis, x.status ? String(x.status) : null, x.text || null].filter(Boolean).join(" · "));
        })),
        s && s.adresse ? h("p", { class: "wsp-adresse" }, h("span", null, t("wsp.adresse") + ": ", h("code", { class: "wsp-code", translate: "no" }, s.adresse)), adresseAendern("wsp-passt-aendern")) : null) : null,
      fehlerZeile(3),
      W.waehlen ? ordnerWahl(w) : null,
      h("div", { class: "wsp-knoepfe" },
        w.webOrdner && !w.https && !W.waehlen ? knopf(t("wsp.pruefenAdresse"), "wsp-adresse-pruefen", adressePruefen, { primaer: true, icon: W.laeuft === "webspace_adresse_pruefen" ? "circle-notch" : "magnifying-glass" })
          : knopf(t("wsp.suchen"), "wsp-suchen", ordnerFinden, { primaer: !W.waehlen, icon: "magnifying-glass" }),
        W.waehlen ? null : knopf(t("wsp.selbstWaehlen"), "wsp-selbst-waehlen", function () { W.waehlen = true; W.ordner = null; W.fehler = null; P.planen(); }, { icon: "folder-open" }))];
  }
  function ordnerKurz(w) {
    return [h("span", null, t("wsp.webOrdner", { o: w.webOrdner })),
      h("span", { class: "wsp-meta" }, t(w.publisherLage === "innen" ? "wsp.publisherInnen" : "wsp.publisherDaneben", { o: w.publisherOrdner })),
      h("span", { class: "wsp-meta", "data-gut": "1" }, "HTTPS")];
  }

  // ------------------------------------------------------------ Schritte
  /** Kann Publisher die Website irgendwohin übertragen (Webspace oder Cloudflare Pages)? */
  function hatZiel(w) { return !!w.eingerichtet || !!w.cloudflare; }
  function fertig(w) { return !!w.eingerichtet && !!w.https && !!w.adresseGeprueft; }
  function schritte(w, s) {
    var liste = [
      { n: 1, titel: "wsp.s1", fertig: !!w.host, inhalt: zugangInhalt, kurz: zugangKurz },
      { n: 2, titel: "wsp.s2", fertig: !!w.hostSchluessel && !w.gezeigt && !!w.anmeldung, inhalt: anmeldungInhalt, kurz: anmeldungKurz },
      { n: 3, titel: "wsp.s3", fertig: fertig(w), inhalt: ordnerInhalt, kurz: ordnerKurz }];
    // Ein Schritt ist offen, wenn alle davor erledigt sind und er selbst nicht (oder aufgeklappt).
    var weiter = true;
    return h("ol", { class: "wsp-schritte", "data-k": "wsp-schritte" }, liste.map(function (x) {
      var moeglich = weiter; weiter = weiter && x.fertig;
      var offen = moeglich && (!x.fertig || !!W.offen[x.n]);
      return h("li", { class: "wsp-schritt", "data-k": "wsp-schritt-" + x.n, "data-fertig": x.fertig ? "1" : null, "data-offen": offen ? "1" : null, "data-gesperrt": moeglich ? null : "1" },
        h("div", { class: "wsp-schritt-kopf" },
          h("span", { class: "wsp-nummer", "aria-hidden": "true" }, x.fertig && !offen ? icon("check") : String(x.n)),
          h("h3", { class: "wsp-schritt-titel" }, h("span", { class: "wsp-unsichtbar" }, t("wsp.schritt", { n: x.n }) + ": "), t(x.titel),
            x.fertig ? h("span", { class: "wsp-unsichtbar" }, " (" + t("wsp.erledigt") + ")") : null),
          x.fertig && moeglich ? h("button", { class: "btn btn-ghost pb-umrandet wsp-aendern", type: "button", "data-k": "wsp-aendern-" + x.n, "aria-expanded": String(offen), disabled: W.laeuft ? true : null,
            onClick: function () { W.offen[x.n] = !offen; W.fehler = null; if (x.n === 3) { W.ordner = null; W.waehlen = false; W.suche = null; } P.planen(); } }, t(offen ? "wsp.abbrechen" : "wsp.aendern")) : null),
        offen ? h("div", { class: "wsp-schritt-inhalt" }, x.inhalt(w, s)) : x.fertig ? h("div", { class: "wsp-schritt-kurz" }, x.kurz(w, s)) : null);
    }));
  }

  // ------------------------------------------------------------ Statuskarte (docs/VEREINFACHUNG.md › 4.7)
  function einzelheitenAuf() { W.einzelheiten = true; P.planen(); }
  /** Gelb oder Rot als eine Meldung mit genau einer Handlung; nichts, wenn alles in Ordnung ist. */
  function meldung(w) {
    var u = w.letzteUebertragung, l = w.letzterAbgleich, p = w.letztePruefung, n = w.notfall || {};
    var ansehen = { text: t("wsp.einzelheitenAnsehen"), onClick: einzelheitenAuf, k: "wsp-meldung-ansehen", symbol: false };
    if (u && u.fehler) return { k: "wsp-meldung-gescheitert", titel: t("wsp.gescheitert", { z: wann(u.begonnen) }), text: fehlerVon(u.fehler), link: { text: t("wsp.nochmal"), onClick: uebertragen, k: "wsp-meldung-nochmal", symbol: false } };
    if (!u) return { k: "wsp-meldung-nie", titel: t("wsp.noch"), link: { text: t("wsp.jetztHochladen"), onClick: uebertragen, k: "wsp-meldung-hochladen", symbol: false } };
    if (l && l.stufe === "rot") return { k: "wsp-meldung-abgleich", titel: t("wsp.ueAbgleichRot", { z: wann(l.beendet || l.begonnen) }),
      link: l.offen ? { text: t("wsp.jetztReparieren"), onClick: function () { abgleichStarten(true); }, k: "wsp-meldung-reparieren", symbol: false } : ansehen };
    if (p && p.stufe === "rot") return { k: "wsp-meldung-selbst", titel: t("wsp.ueRot"), link: ansehen };
    if (l && l.stufe === "gelb") return { k: "wsp-meldung-abgleich", titel: t("wsp.ueAbgleichGelb", { z: wann(l.beendet || l.begonnen) }), link: ansehen };
    if (!n.moeglich && n.grund) return { k: "wsp-meldung-notfall", titel: t("wsp.nfNicht"), text: n.grund,
      link: n.code === "nicht_eingerichtet" ? { text: t("wsp.nfEinrichten"), ziel: ["einstellungen", "sicherung"], k: "wsp-meldung-einrichten" } : ansehen };
    return null;
  }
  function statuskarte(w) {
    var u = w.letzteUebertragung, f = w.fortschritt, m = f ? null : meldung(w), l = w.letzterAbgleich, p = w.letztePruefung, n = w.notfall || {};
    var geprueft = [l && (l.beendet || l.begonnen), p && p.zeit].filter(Boolean).sort().pop();
    var frisch = function (iso) { return P.zeit(iso, "relativ"); };
    var zeiten = [u && u.beendet && !u.fehler ? t("wsp.stHochgeladen", { z: frisch(u.beendet) }) : null, geprueft ? t("wsp.stGeprueft", { z: frisch(geprueft) }) : null,
      n.letzte ? t("wsp.stGesichert", { z: frisch(n.letzte.zeit) }) : null].filter(Boolean);
    return h("section", { class: "wsp-karte", "data-k": "wsp-karte", "data-stufe": m ? "gelb" : "gruen", "aria-labelledby": "wsp-karte-titel" },
      h("p", { class: "wsp-karte-kopf" }, icon(m ? "warning" : "check-circle"), h("b", { id: "wsp-karte-titel", "data-k": "wsp-karte-titel" }, t("wsp.stOnline", { a: w.adresse }))),
      zeiten.length ? h("p", { class: "wsp-meta", "data-k": "wsp-karte-zeiten" }, zeiten.join(" · ")) : null,
      f ? fortschrittZeile(f) : null,
      m ? B.hinweis({ icon: "warning-circle", art: "warnung", k: m.k, titel: m.titel, text: m.text || null, link: m.link }) : null);
  }
  /** „Webspace trennen“ steht bei der Verbindung: beim Einrichten unter den Schritten, danach in den Einzelheiten. */
  function trennenKnopf() {
    return h("div", { class: "wsp-knoepfe" }, knopf(t("wsp.trennen"), "wsp-trennen", function () { W.frage = "trennen"; P.planen(); }, { gefahr: true, icon: "plugs" }));
  }
  /** Eingeklappt: was Fachleute sehen wollen. Die Abschnitte laufen unverändert, auch zugeklappt. */
  function einzelheiten(w, s) {
    return [
      h("button", { class: "wsp-einzelheiten-kopf", type: "button", "aria-expanded": String(!!W.einzelheiten), "aria-controls": "wsp-einzelheiten", "data-k": "wsp-einzelheiten-kopf",
        onClick: function () { W.einzelheiten = !W.einzelheiten; P.planen(); } }, icon(W.einzelheiten ? "caret-down" : "caret-right"), t("wsp.einzelheiten")),
      W.einzelheiten ? h("div", { class: "wsp-einzelheiten", id: "wsp-einzelheiten", "data-k": "wsp-einzelheiten" },
        h("section", { class: "web-abschnitt wsp-abschnitt", "aria-labelledby": "wsp-verbindung-titel", "data-k": "wsp-verbindung" },
          h("h3", { class: "web-h2", id: "wsp-verbindung-titel" }, t("wsp.verbindung")), schritte(w, s), trennenKnopf()),
        uebertragungAbschnitt(w), selbstAbschnitt(w), abgleichAbschnitt(w), notfallAbschnitt(w), quarantaeneAbschnitt()) : null];
  }

  // ------------------------------------------------------------ Übertragung
  function fehlerVon(code) {
    var k = /^cloudflare_/.test(code) ? "wcf.f_" + code : "wsp.f_" + code, x = t(k);
    return x === k ? t("wsp.f_sonst", { c: code }) : x;
  }
  function uebertragen() {
    schrittBefehl("hochladen", "webspace_hochladen").then(function (r) { B.toast(t(r && r.gestartet === false ? "wsp.folgt" : "wsp.gestartet")); }, B.fehlerToast);
  }
  function fortschrittZeile(f) {
    if (f.schritt === "abgleich" || f.schritt === "notfall") return h("div", { class: "wsp-fortschritt", role: "status", "data-k": "wsp-fortschritt" }, h("p", null, icon("circle-notch"), h("b", null, t(f.schritt === "notfall" ? "wsp.nfLaeuft" : "wsp.abgleichLaeuft"))));
    var schritt = t("wsp.sch_" + f.schritt);
    return h("div", { class: "wsp-fortschritt", role: "status", "data-k": "wsp-fortschritt" },
      h("p", null, icon("circle-notch"), h("b", null, t("wsp.laeuft")), " ", h("span", null, schritt)),
      f.dateien ? [h("progress", { max: String(f.dateien), value: String(f.erledigt), "aria-label": t("wsp.laeuft") }),
        h("span", { class: "wsp-meta" }, t("wsp.dateienStand", { e: f.erledigt, n: f.dateien }) + (f.bytesGesamt ? " · " + P.groesse(f.bytes) + " / " + P.groesse(f.bytesGesamt) : ""))] : null);
  }
  /** Der Fortschritt der Übertragung; Abgleich und Notfallsicherung danach zeigen sich in ihren eigenen
   *  Abschnitten. */
  function uebertragungLaeuft(w) { return w.fortschritt && w.fortschritt.schritt !== "abgleich" && w.fortschritt.schritt !== "notfall" ? w.fortschritt : null; }
  function uebertragungAbschnitt(w) {
    var u = w.letzteUebertragung, f = uebertragungLaeuft(w);
    return h("section", { class: "web-abschnitt wsp-abschnitt", "aria-labelledby": "wsp-hochladen-titel", "data-k": "wsp-hochladen" },
      h("h3", { class: "web-h2", id: "wsp-hochladen-titel" }, t("wsp.hochladen")),
      h("p", { class: "web-p" }, t("wsp.hochladenText")),
      f ? fortschrittZeile(f)
        : !u ? h("p", { class: "wsp-meta", "data-k": "wsp-nie" }, t("wsp.noch"))
        : u.fehler ? B.hinweis({ icon: "warning-circle", art: "warnung", k: "wsp-gescheitert", titel: t("wsp.gescheitert", { z: wann(u.begonnen) }), text: fehlerVon(u.fehler),
          link: { text: t("wsp.nochmal"), onClick: uebertragen, k: "wsp-nochmal", symbol: false } })
        : h("p", { class: "wsp-stand", "data-k": "wsp-zuletzt" }, icon("check-circle"),
          h("span", null, t("wsp.zuletzt", { z: wann(u.beendet) }), h("span", { class: "wsp-meta" }, " · " + t("wsp.zahlen", { h: u.hochgeladen, g: u.geloescht })))),
      u && u.fremd ? h("p", { class: "wsp-meta", "data-k": "wsp-fremd" }, t("wsp.fremd", { n: u.fremd })) : null,
      h("div", { class: "wsp-knoepfe" }, knopf(t(u ? "wsp.erneut" : "wsp.jetztHochladen"), "wsp-jetzt-hochladen", uebertragen, { aus: !!w.fortschritt, icon: "cloud-arrow-up" })));
  }

  // ------------------------------------------------------------ Selbstprüfung
  var STUFE_ICON = { gruen: "check-circle", gelb: "warning", rot: "x-circle" };
  function selbstAbschnitt(w) {
    var p = w.letztePruefung;
    return h("section", { class: "web-abschnitt wsp-abschnitt", "aria-labelledby": "wsp-selbst-titel", "data-k": "wsp-selbst" },
      h("h3", { class: "web-h2", id: "wsp-selbst-titel" }, t("wsp.selbst")),
      h("p", { class: "web-p" }, t("wsp.selbstText")),
      [p ? [h("p", { class: "wsp-stufe", "data-stufe": p.stufe, "data-k": "wsp-stufe" }, icon(STUFE_ICON[p.stufe] || "info"), h("b", null, t("wsp.st_" + p.stufe)), h("span", { class: "wsp-meta" }, " · " + t("wsp.geprueftAm", { z: wann(p.zeit) }))),
            h("ul", { class: "wsp-punkte" }, (p.punkte || []).map(function (x) {
              var k = "wsp.p_" + x.name, name = t(k);
              return h("li", { "data-stufe": x.stufe, "data-k": "wsp-punkt-" + x.name },
                icon(STUFE_ICON[x.stufe] || "info"), h("span", null, h("b", null, (name === k ? x.name : name) + ": "), x.text),
                h("span", { class: "wsp-unsichtbar" }, " (" + t("wsp.st_" + x.stufe) + ")"));
            }))] : h("p", { class: "wsp-meta" }, t("wsp.nieGeprueft")),
          fehlerZeile("pruefen"),
          h("div", { class: "wsp-knoepfe" }, knopf(t("wsp.jetztPruefen"), "wsp-pruefen", function () { schrittBefehl("pruefen", "webspace_pruefen").catch(still); },
            { aus: !!w.fortschritt || !w.letzteUebertragung, icon: W.laeuft === "webspace_pruefen" ? "circle-notch" : "shield-check" }))]);
  }

  // ------------------------------------------------------------ Abgleich (docs/UMBAU.md 12.4)
  function abgleichStarten(reparieren) {
    schrittBefehl("abgleich", "abgleich_starten", reparieren ? { reparieren: true } : {}).then(function (r) {
      abgleichDaten(true);
      B.toast(t(r && r.gestartet === false ? "wsp.abgleichSchon" : "wsp.abgleichGestartet"));
    }, still);
  }
  function reparierenSetzen(an) {
    schrittBefehl("abgleich", "abgleich_einstellungen_setzen", { reparieren: an }).then(function () {
      abgleichDaten(true);
      B.toast(t(an ? "wsp.reparierenAn" : "wsp.reparierenAus"));
    }, still);
  }
  /** Der letzte Abgleich: Stufe, wann und warum, die Sätze des Kerns (Text) und was noch offen ist. */
  function abgleichErgebnis(l) {
    var meta = t("wsp.abgleichAm", { z: wann(l.beendet || l.begonnen), a: t("wsp.an_" + l.anlass) }) + " · " + t("wsp.zahlenGeprueft", { g: l.geprueft })
      + (l.repariert ? " · " + t("wsp.zahlenRepariert", { r: l.repariert }) : "");
    return [h("p", { class: "wsp-stufe", "data-stufe": l.stufe, "data-k": "wsp-abgleich-stufe" }, icon(STUFE_ICON[l.stufe] || "info"), h("b", null, t("wsp.st_" + l.stufe)),
        h("span", { class: "wsp-meta" }, " · " + meta)),
      (l.meldungen || []).length ? h("ul", { class: "wsp-saetze", "data-k": "wsp-abgleich-saetze" }, l.meldungen.map(function (m) { return h("li", null, m); })) : null,
      l.offen ? h("p", { class: "wsp-fehler", "data-k": "wsp-abgleich-offen" }, icon("warning-circle"), h("span", null, t("wsp.offen", { n: l.offen }))) : null];
  }
  function abgleichAbschnitt(w) {
    return h("section", { class: "web-abschnitt wsp-abschnitt", "aria-labelledby": "wsp-abgleich-titel", "data-k": "wsp-abgleich" },
      h("h3", { class: "web-h2", id: "wsp-abgleich-titel" }, t("wsp.abgleich")),
      h("p", { class: "web-p" }, t("wsp.abgleichText")),
      B.jeNach(abgleichDaten(), t("wsp.abgleich"), function (a) {
        var l = a.letzter, laeuft = a.laeuft || !!(w.fortschritt && w.fortschritt.schritt === "abgleich");
        var gesperrt = laeuft || !!w.fortschritt || !a.moeglich;
        return [
          laeuft ? h("p", { class: "wsp-stufe", role: "status", "data-k": "wsp-abgleich-laeuft" }, icon("circle-notch"), h("b", null, t("wsp.abgleichLaeuft"))) : null,
          l ? abgleichErgebnis(l) : h("p", { class: "wsp-meta", "data-k": "wsp-abgleich-nie" }, a.moeglich ? t("wsp.nieAbgeglichen") : a.grund || ""),
          fehlerZeile("abgleich"),
          h("div", { class: "wsp-knoepfe" },
            knopf(t("wsp.jetztAbgleichen"), "wsp-abgleichen", function () { abgleichStarten(false); }, { aus: gesperrt, icon: W.laeuft === "abgleich_starten" ? "circle-notch" : "magnifying-glass" }),
            l && l.offen ? knopf(t("wsp.jetztReparieren"), "wsp-reparieren", function () { abgleichStarten(true); }, { aus: gesperrt, icon: "wrench" }) : null),
          B.einstellung({ k: "wsp-reparieren-zeile", titel: t("wsp.reparieren"), text: t("wsp.reparierenText"),
            steuerung: B.schalter(a.reparieren, reparierenSetzen, t("wsp.reparieren"), !!W.laeuft, "wsp-reparieren-schalter") })];
      }, { skelett: 2, k: "wsp-abgleich-skelett" }));
  }

  // ------------------------------------------------------------ Notfallsicherung (docs/SICHERUNG.md)
  function notfallHochladen() {
    schrittBefehl("notfall", "notfall_hochladen").then(function (r) { B.toast(t(r && r.gestartet === false ? "wsp.nfSchon" : "wsp.nfGestartet")); }, still);
  }
  function originaleSetzen(an) {
    schrittBefehl("notfall", "notfall_einstellungen_setzen", { originale: an }).then(function () { B.toast(t(an ? "wsp.nfOriginaleAn" : "wsp.nfOriginaleAus")); }, still);
  }
  /** Größe und Zeit der letzten, gelb der Grund, wenn keine laufen kann, ein Fehlschlag danach, der
   *  Schalter für die Originale und „Jetzt sichern“. Grund und Meldungen sind ganze Sätze des Kerns. */
  function notfallAbschnitt(w) {
    var n = w.notfall || {}, l = n.letzte, x = n.letzterLauf, laeuft = !!n.laeuft || !!(w.fortschritt && w.fortschritt.schritt === "notfall");
    var gescheitert = x && x.stand === "fehlgeschlagen" && (!l || x.nummer > l.nummer) ? x : null;
    return h("section", { class: "web-abschnitt wsp-abschnitt", "aria-labelledby": "wsp-notfall-titel", "data-k": "wsp-notfall" },
      h("h3", { class: "web-h2", id: "wsp-notfall-titel" }, t("wsp.notfall")),
      h("p", { class: "web-p" }, t("wsp.notfallText")),
      !n.moeglich && n.grund ? B.hinweis({ icon: "warning", art: "warnung", k: "wsp-notfall-grund", titel: t("wsp.nfNicht"), text: n.grund,
        link: n.code === "nicht_eingerichtet" ? { text: t("wsp.nfEinrichten"), ziel: ["einstellungen", "sicherung"], k: "wsp-notfall-einrichten" } : null }) : null,
      laeuft ? h("p", { class: "wsp-stufe", role: "status", "data-k": "wsp-notfall-laeuft" }, icon("circle-notch"), h("b", null, t("wsp.nfLaeuft"))) : null,
      l ? h("p", { class: "wsp-stand", "data-k": "wsp-notfall-letzte" }, icon("check-circle"),
          h("span", null, t("wsp.nfLetzte", { z: wann(l.zeit) }), h("span", { class: "wsp-meta" }, " · " + P.groesse(l.groesse || 0) + " · "), h("code", { class: "wsp-code", "data-k": "wsp-notfall-datei" }, l.datei)))
        : h("p", { class: "wsp-meta", "data-k": "wsp-notfall-nie" }, t("wsp.nfNie")),
      l && l.meldung ? h("p", { class: "wsp-meta", "data-k": "wsp-notfall-meldung" }, l.meldung) : null,
      gescheitert ? h("p", { class: "wsp-fehler", "data-k": "wsp-notfall-gescheitert" }, icon("warning-circle"),
        h("span", null, t("wsp.nfGescheitert", { z: wann(gescheitert.zeit) }) + (gescheitert.meldung ? " " + gescheitert.meldung : ""))) : null,
      fehlerZeile("notfall"),
      h("div", { class: "wsp-knoepfe" }, knopf(t("wsp.nfJetzt"), "wsp-notfall-hochladen", notfallHochladen,
        { aus: !n.moeglich || laeuft || !!w.fortschritt, icon: W.laeuft === "notfall_hochladen" ? "circle-notch" : "lifebuoy" })),
      B.einstellung({ k: "wsp-notfall-originale-zeile", titel: t("wsp.nfOriginale"), text: t("wsp.nfOriginaleText"),
        steuerung: B.schalter(n.originale !== false, originaleSetzen, t("wsp.nfOriginale"), !!W.laeuft, "wsp-notfall-originale") }));
  }

  // ------------------------------------------------------------ Quarantäne
  function quarantaeneEintrag(o, i) {
    var titel = t("wsp.q_" + o.anlass), mehr = o.dateien - (o.namen || []).length;
    return h("li", { class: "wsp-q", "data-k": "wsp-q-" + i, "data-anlass": o.anlass },
      h("div", { class: "wsp-q-kopf" },
        icon(o.art === "ordner" ? "folder" : "file"),
        h("span", { class: "wsp-q-titel" }, h("b", null, titel === "wsp.q_" + o.anlass ? t("wsp.q_unbekannt") : titel), o.zeit ? h("span", { class: "wsp-meta" }, " · " + wann(o.zeit)) : null),
        o.loeschbar ? knopf(t("wsp.loeschen"), "wsp-q-loeschen-" + i, function () { W.frage = "quarantaene"; W.qName = o.name; P.planen(); }, { gefahr: true, icon: "trash" }) : null),
      h("p", { class: "wsp-meta" }, h("code", { class: "wsp-code" }, o.name), " · " + t("wsp.qDateien", { d: o.dateien, b: P.groesse(o.bytes || 0) })),
      (o.namen || []).length ? h("ul", { class: "wsp-q-namen" }, o.namen.map(function (n) { return h("li", null, h("code", { class: "wsp-code" }, n)); }),
        mehr > 0 ? h("li", { class: "wsp-meta" }, t("wsp.weitere", { n: mehr })) : null) : null,
      o.fehler ? h("p", { class: "wsp-meta" }, o.fehler) : null,
      o.loeschbar ? null : h("p", { class: "wsp-meta", "data-k": "wsp-q-fremd-" + i }, t("wsp.qNichtLoeschbar")));
  }
  function quarantaeneAbschnitt() {
    return h("section", { class: "web-abschnitt wsp-abschnitt", "aria-labelledby": "wsp-quarantaene-titel", "data-k": "wsp-quarantaene-abschnitt" },
      h("h3", { class: "web-h2", id: "wsp-quarantaene-titel" }, t("wsp.quarantaene")),
      h("p", { class: "web-p" }, t("wsp.quarantaeneText")),
      fehlerZeile("quarantaene"),
      B.jeNach(quarantaeneDaten(), t("wsp.quarantaene"), function (q) {
        return q.ordner.length ? h("ul", { class: "wsp-q-liste", "data-k": "wsp-q-liste" }, q.ordner.map(quarantaeneEintrag))
          : h("p", { class: "wsp-leer", "data-k": "wsp-q-leer" }, t("wsp.quarantaeneLeer"));
      }, { skelett: 2, k: "wsp-q-skelett" }));
  }

  // ------------------------------------------------------------ Rückfragen
  function frageDialog() {
    function zu() { W.frage = null; W.qName = null; P.planen(); }
    if (W.frage === "quarantaene" && W.qName) {
      var name = W.qName;
      return B.rueckfrage({ k: "wsp-q-frage", kJa: "wsp-q-ja", gefahr: true, titel: t("wsp.loeschenFrage"), text: t("wsp.loeschenText", { n: name }), knopf: t("wsp.loeschen"), onSchliessen: zu, onJa: function () {
        W.frage = null; W.qName = null;
        schrittBefehl("quarantaene", "quarantaene_loeschen", { name: name }).then(function () { quarantaeneDaten(true); B.toast(t("wsp.geloescht")); }, still);
      } });
    }
    if (W.frage === "cloudflare") return P.cloudflare.trennenDialog(fuerCloudflare(wert(), null), zu);
    if (W.frage === "trennen") {
      return B.rueckfrage({ k: "wsp-trennen-frage", kJa: "wsp-trennen-ja", gefahr: true, icon: "plugs", titel: t("wsp.trennenFrage"), text: t("wsp.trennenText"), knopf: t("wsp.trennen"), onSchliessen: zu, onJa: function () {
        W.frage = null; W.form = null; W.ordner = null; W.offen = {}; W.ergebnis = null; W.suche = null; W.waehlen = false;
        schrittBefehl("trennen", "webspace_trennen").then(function () { abgleichVergessen(); B.toast(t("wsp.getrennt")); }, B.fehlerToast);
      } });
    }
    return null;
  }

  // ------------------------------------------------------------ Seite
  /** Was website_cloudflare.js von hier braucht. */
  function fuerCloudflare(w, s) {
    return { w: w, s: s, laeuft: W.laeuft, fehler: W.fehler, schrittBefehl: schrittBefehl, knopf: knopf, fortschritt: fortschrittZeile, uebertragen: uebertragen, gleich: gleichUebertragen, fehlerVon: fehlerVon,
      vergessen: function () { W.fehler = null; }, frage: function (x) { W.frage = x; P.planen(); } };
  }
  /** Website › Webspace: {inhalt, dialog} für website.js. Bis die Website über HTTPS online
   *  ist, die Wahl des Ziels und der Assistent; danach die Statuskarte und die Einzelheiten. */
  function ansicht(s) {
    var e = daten(), w = wert();
    beobachten(w);
    return {
      dialog: frageDialog(),
      inhalt: B.jeNach(e, t("nav.wsWebspace"), function (w) {
        var c = fuerCloudflare(w, s);
        return h("div", { class: "wsp", "data-eingerichtet": w.eingerichtet ? "1" : null },
          w.cloudflare ? P.cloudflare.karte(c)
            : fertig(w) ? [statuskarte(w), P.veroeff.paket(), einzelheiten(w, s)]
            : [w.eingerichtet ? null : P.cloudflare.wahl(c),
              !w.eingerichtet && P.cloudflare.gewaehlt() === "cloudflare" ? P.cloudflare.einrichtung(c) : h("section", { class: "wsp-einrichtung", "aria-labelledby": "wsp-einrichtung-titel" },
              h("h2", { class: "web-h2", id: "wsp-einrichtung-titel" }, t("wsp.einrichtung")),
              h("p", { class: "web-p" }, t("wsp.einleitung")), schritte(w, s), w.host ? trennenKnopf() : null), P.veroeff.paket()]);
      }, { skelett: 4, k: "wsp-skelett" })
    };
  }

  /** Für die Prüfungen der Übersicht: dieselbe eine Meldung wie die Statuskarte (4.7). */
  function pruefung() {
    var w = wert(), ziel = ["website", "webspace"], m;
    if (!w) { daten(); return null; }
    beobachten(w);
    if (w.cloudflare) {
      m = w.fortschritt ? null : P.cloudflare.meldung(fuerCloudflare(w, P.zustand.website));
      return { id: "webspace", ok: !m, text: w.fortschritt ? t("wsp.ueLaeuft") : m ? m.titel : t("wsp.stOnline", { a: w.cloudflare.oeffentlich }), ziel: ziel };
    }
    if (!fertig(w)) return { id: "webspace", ok: false, text: t("wsp.uePruefung"), ziel: ziel, linkText: t("wsp.einrichten") };
    if (uebertragungLaeuft(w)) return { id: "webspace", ok: true, text: t("wsp.ueLaeuft"), ziel: ziel };
    m = meldung(w);
    return { id: "webspace", ok: !m, text: m ? m.titel : t("wsp.stOnline", { a: w.adresse }), ziel: ziel };
  }
  /** Für die Seitenleiste: Funde des letzten Abgleichs, wenn er rot war (fremd, fehlend, verändert, anders). */
  function funde() {
    var w = wert(), l = w && w.eingerichtet ? w.letzterAbgleich : null;
    return l && l.stufe === "rot" ? Math.max(1, (l.fremd || 0) + (l.fehlend || 0) + (l.veraendert || 0) + (l.anders || 0)) : 0;
  }

  /** Für das Fenster „Veröffentlichen“: ohne Webspace „Noch nicht online“, sonst Fortschritt oder Fehler der
   *  Übertragung. Die Links navigieren selbst: Aus einem Fenster erreicht der Klick den Rahmen nicht. */
  function zumWebspace() { P.navigiere("website", "webspace"); }
  function hinweis() {
    var w = wert();
    if (!w) { daten(); return null; }
    beobachten(w);
    if (!hatZiel(w)) return B.hinweis({ icon: "hard-drives", k: "web-nicht-online", titel: t("wsp.nichtOnline"), text: t("wsp.nichtOnlineText"),
      link: { text: t("wsp.nichtOnlineLink"), onClick: zumWebspace, k: "web-zum-webspace" } });
    if (w.fortschritt) return h("div", { class: "wsp" }, fortschrittZeile(w.fortschritt));
    var u = w.letzteUebertragung;
    if (u && u.fehler) return B.hinweis({ icon: "warning-circle", art: "warnung", k: "web-hochladen-gescheitert", titel: t("wsp.gescheitert", { z: wann(u.begonnen) }), text: fehlerVon(u.fehler),
      link: { text: t("wsp.ansehen"), onClick: zumWebspace, k: "web-zum-webspace" } });
    return null;
  }

  P.stil("wsp", [
    ".wsp{display:flex;flex-direction:column;gap:28px;width:100%;max-width:880px;margin-inline:auto}",
    ".wsp-abschnitt{display:flex;flex-direction:column;gap:12px;padding-top:22px;border-top:1px solid var(--pub-border)}",
    ".wsp-einrichtung{display:flex;flex-direction:column;gap:12px}",
    ".wsp-paket{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px 24px;padding-top:22px;border-top:1px solid var(--pub-border)}",
    ".wsp-paket>div{flex:1 1 320px;display:flex;flex-direction:column;gap:6px}",
    ".wsp-schritte{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:12px}",
    ".wsp-schritt{border:1px solid var(--pub-border);border-radius:var(--radius-lg);padding:16px 18px;display:flex;flex-direction:column;gap:12px;background:var(--pub-surface);box-shadow:var(--pub-shadow-card)}",
    ".wsp-schritt[data-offen]{border-color:var(--pub-accent)}",
    ".wsp-schritt[data-gesperrt]{opacity:.6}",
    ".wsp-schritt-kopf{display:flex;align-items:center;gap:12px}",
    ".wsp-schritt-titel{margin:0;flex:1;font-size:15px;font-weight:600}",
    ".wsp-nummer{flex:none;width:26px;height:26px;border-radius:var(--radius-pill);display:inline-flex;align-items:center;justify-content:center;font-size:13px;font-weight:600;background:var(--pub-subtle);border:1px solid var(--pub-border);box-sizing:border-box;color:var(--pub-text)}",
    ".wsp-schritt[data-fertig] .wsp-nummer{background:var(--pub-success-bg);border-color:transparent;color:var(--pub-success)}",
    ".wsp-schritt-inhalt,.wsp-schritt-kurz{display:flex;flex-direction:column;gap:10px;padding-left:38px}",
    ".wsp-schritt-kurz{flex-direction:row;flex-wrap:wrap;align-items:center;gap:6px 14px;font-size:14px}",
    ".wsp-raster{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,220px),1fr));gap:12px 16px;align-items:start}",
    // Rechner, Port und Benutzer in einer Reihe; der Port braucht nur Platz für fünf Ziffern.
    "@container pb-seite (min-width:620px){.wsp-server{grid-template-columns:minmax(0,1fr) 88px minmax(0,1fr)}}",
    ".wsp-abschnitt>.pb-einstellung:last-child{border-bottom:0;padding-bottom:0}",
    ".wsp-feld-breit{grid-column:1/-1;max-width:420px}",
    ".wsp-link{font-size:13px;color:var(--pub-accent);text-underline-offset:3px}",
    ".wsp-feld{display:flex;flex-direction:column;gap:6px;min-width:0}",
    ".wsp-feld>label{font-size:13px;font-weight:500}",
    ".wsp-hilfe,.wsp-meta{font-size:12.5px;line-height:1.45;color:var(--color-neutral-700)}",
    ".wsp-knoepfe{display:flex;flex-wrap:wrap;align-items:center;gap:10px;grid-column:1/-1}",
    ".wsp-code{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:13px;padding:2px 6px;border-radius:var(--radius-sm,4px);background:var(--pub-subtle);overflow-wrap:anywhere}",
    ".wsp-umbruch{display:block;padding:8px 10px;white-space:pre-wrap;word-break:break-all}",
    ".wsp-fingerabdruck,.wsp-schluessel,.wsp-warnung{display:flex;flex-direction:column;gap:8px;padding:12px 14px;border:1px solid var(--pub-border);border-radius:var(--radius-lg);background:var(--pub-subtle);font-size:14px;line-height:1.5}",
    ".wsp-fingerabdruck{border-color:var(--color-accent-300);background:var(--pub-selected-bg)}",
    ".wsp-warnung{border-color:var(--pub-warning);background:var(--pub-warning-bg)}",
    ".wsp-fingerabdruck p,.wsp-schluessel p,.wsp-warnung p{margin:0}",
    ".wsp-schluessel-zeile{display:flex;gap:10px;align-items:flex-start}",
    ".wsp-schluessel-zeile>code{flex:1;min-width:0}",
    ".wsp-fehler{display:flex;gap:8px;align-items:flex-start;margin:0;font-size:14px;font-weight:600;color:var(--pub-danger)}",
    ".wsp-unsichtbar{position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap}",
    ".wsp-ordner{display:flex;flex-direction:column;gap:10px}",
    ".wsp-ordner-kopf{display:flex;flex-wrap:wrap;align-items:center;gap:10px}",
    ".wsp-ordner-liste{list-style:none;margin:0;padding:0;max-height:320px;overflow:auto;border:1px solid var(--pub-border);border-radius:var(--radius-md)}",
    ".wsp-ordner-liste>li{border-top:1px solid var(--pub-border)}",
    ".wsp-ordner-liste>li:first-child{border-top:0}",
    ".wsp-ordner-eintrag,.wsp-ordner-datei{display:flex;align-items:center;gap:8px;width:100%;padding:8px 12px;font-size:14px;text-align:left;border:0;background:transparent;color:var(--pub-text)}",
    ".wsp-ordner-eintrag{cursor:pointer}",
    ".wsp-ordner-eintrag:hover{background:var(--pub-hover-bg)}",
    ".wsp-ordner-datei{color:var(--color-neutral-700)}",
    ".wsp-ordner-datei>.wsp-meta{margin-left:auto}",
    ".wsp-belegt-liste{margin:0;padding-left:18px;font-size:13px}",
    ".wsp-adresse,.wsp-ergebnis,.wsp-stand,.wsp-stufe{display:flex;gap:8px;align-items:center;margin:0;font-size:14px}",
    ".wsp-ergebnis[data-gut]>i,.wsp-stand>i,.wsp-stufe[data-stufe=gruen]>i{color:var(--pub-success)}",
    ".wsp-ergebnis:not([data-gut])>i,.wsp-stufe[data-stufe=gelb]>i{color:var(--pub-warning)}",
    ".wsp-stufe[data-stufe=rot]>i{color:var(--pub-danger)}",
    ".wsp-fortschritt{display:flex;flex-direction:column;gap:8px}",
    ".wsp-fortschritt>p{display:flex;gap:8px;align-items:center;margin:0}",
    ".wsp-fortschritt progress{width:100%;height:8px;accent-color:var(--pub-accent)}",
    ".wsp-punkte{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:8px}",
    ".wsp-punkte>li{display:flex;gap:10px;align-items:flex-start;font-size:14px;line-height:1.5}",
    ".wsp-punkte>li>i{flex:none;margin-top:2px;font-size:18px}",
    ".wsp-punkte>li[data-stufe=gruen]>i{color:var(--pub-success)}",
    ".wsp-punkte>li[data-stufe=gelb]>i{color:var(--pub-warning)}",
    ".wsp-punkte>li[data-stufe=rot]>i{color:var(--pub-danger)}",
    ".wsp-leer{margin:0;font-size:14px;color:var(--color-neutral-700)}",
    ".wsp-saetze{margin:0;padding-left:18px;display:flex;flex-direction:column;gap:6px;font-size:14px;line-height:1.5;overflow-wrap:anywhere}",
    ".wsp-q-liste{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:10px}",
    ".wsp-q{display:flex;flex-direction:column;gap:6px;padding:12px 14px;border:1px solid var(--pub-border);border-radius:var(--radius-lg);min-width:0}",
    ".wsp-q p{margin:0}",
    ".wsp-q-kopf{display:flex;flex-wrap:wrap;align-items:center;gap:8px 10px;font-size:14px}",
    ".wsp-q-titel{flex:1;min-width:0}",
    ".wsp-q-namen{margin:0;padding-left:18px;display:flex;flex-direction:column;gap:2px;font-size:13px;overflow-wrap:anywhere}",
    ".wsp-port{max-width:120px}",
    ".wsp-karte{display:flex;flex-direction:column;gap:10px;padding:16px 18px;border:1px solid var(--pub-border);border-radius:var(--radius-lg);background:var(--pub-surface);box-shadow:var(--pub-shadow-card)}",
    ".wsp-karte[data-stufe=gelb]{border-color:var(--pub-warning);background:var(--pub-warning-bg)}",
    ".wsp-karte>p{margin:0}",
    ".wsp-karte-kopf{display:flex;gap:8px;align-items:center;font-size:15px;overflow-wrap:anywhere}",
    ".wsp-karte-kopf>i{color:var(--pub-success)}",
    ".wsp-karte[data-stufe=gelb] .wsp-karte-kopf>i{color:var(--pub-warning)}",
    ".wsp-einzelheiten-kopf{display:inline-flex;align-items:center;gap:8px;align-self:flex-start;min-height:36px;padding:0;border:0;background:transparent;color:var(--pub-text);font:inherit;font-size:14px;font-weight:600;cursor:pointer}",
    ".wsp-einzelheiten{display:flex;flex-direction:column;gap:28px}"
  ].join("\n"));

  P.webspace = {
    ansicht: ansicht,
    teile: { knopf: knopfIn, feld: feldIn, fingerabdruck: fingerabdruck, anmeldung: anmeldungTeil, ordner: ordnerTeil },
    pruefung: pruefung,
    funde: funde,
    hinweis: hinweis,
    auffrischen: auffrischen,
    /** Ist die Website über HTTPS online (der Assistent ist fertig)? */
    online: function () { var w = wert(); return !!(w && (w.cloudflare ? w.cloudflare.online : fertig(w))); },
    /** Hat die Website ein Ziel (Webspace oder Cloudflare Pages)? null, solange der Stand noch lädt. */
    verbunden: function () { var w = wert(); return w ? hatZiel(w) : null; },
    /** Überträgt Publisher gerade? (Knopf „Veröffentlichen“; beobachtet, solange es läuft.) */
    laeuft: function () { var w = wert(); if (w) beobachten(w); return !!(w && w.fortschritt); },
    /** Beim Betreten der Seite: frisch lesen, Ordnerliste und Fehler vergessen. */
    betreten: function () { W.ordner = null; W.fehler = null; W.ergebnis = null; W.suche = null; W.waehlen = false; P.cloudflare.betreten(); abgleichVergessen(); auffrischen(); }
  };
})();
