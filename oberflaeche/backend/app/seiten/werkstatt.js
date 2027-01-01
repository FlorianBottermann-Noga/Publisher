/* Publisher · Werkstatt (docs/UMBAU.md 12.1): Einrichtung, Websites, Wechsel, Wiederherstellungsschlüssel.
 *
 * Die Werkstatt ist der Ordner auf diesem Rechner, in dem alle Websites liegen (src/werkstatt.rs). Ohne
 * Konten und ohne Anmeldung (E4): Wer das Programm bedient, richtet es ein. Diese Datei liefert
 *
 *   P.werkstatt.vorApp(z)  die Oberfläche, solange die Werkstatt nicht eingerichtet, die Zustimmung nicht
 *                          gegeben oder keine Website offen ist (rahmen.js): die Einrichtung in zwei
 *                          Schritten (Grundeinrichtung, dann der Wiederherstellungsschlüssel) oder die
 *                          Liste der Websites; oben rechts immer das Menü der Sprache;
 *   P.werkstatt.wechsler(z) unter dem Logo die geöffnete Website und ein Menü zum Wechseln, erst ab der
 *                          zweiten Website (docs/UMBAU.md E37; eine neue legt Einstellungen › Du und
 *                          Publisher an);
 *   P.werkstatt.ueber(z)   die Fenster der Werkstatt über der App (neue Website, Entfernen, neuer
 *                          Schlüssel, „eine andere Website ist offen“);
 *   P.werkstatt.neueWebsite(), P.werkstatt.schluesselErneuern()  für andere Seiten;
 *   P.andereWebsite()      ruft verbindung.js, wenn der Kern mit 409 `andere_website` antwortet;
 *   in den Einstellungen unter „Du und Publisher“ die Websites (anlegen, öffnen, entfernen, Ordner der
 *   Werkstatt) und „Im Hintergrund weiterlaufen“.
 *
 * Nach jedem Wechsel (Öffnen, Anlegen) lädt die Oberfläche neu unter /admin/: Alles, was sie im Speicher
 * hält, gehört zur vorigen Website, und was sie je Website merkt (P.jeWebsite), gilt dann für die neue.
 * Vorher prüft sie, ob noch etwas ungesichert ist (P.hatUngespeichertes: Formulare, Texte und Seiten im
 * Editor), und wechselt dann nicht. Kommt ein Wechsel aus einem anderen Fenster, lehnt der Kern jede
 * Anfrage dieser Oberfläche ab (X-Publisher-Website); beim Zurückkehren ins Fenster prüft sie es selbst.
 *
 * Den Wiederherstellungsschlüssel zeigt die Oberfläche genau einmal (Einrichtung, neuer Schlüssel): mit
 * Kopieren, einem Druckblatt (außerhalb von #app, nur für den Druck) und der Frage, ob er aufbewahrt ist.
 * Er steht nirgends sonst, auch nicht in localStorage.
 *
 * Befehle (POST /api/werkstatt, docs/BEFEHLE.md „Werkstatt“):
 *   werkstatt_stand → {fassung, sprache, eingerichtet, schluessel, schluesselSeit, offen, ordner,
 *     websites: [{kennung, offen, name, adresse, sprache} | {kennung, offen, fehler}], themes, standardTheme,
 *     sicherungsordner, sicherungsordnerErreichbar, dialog, ablageOhneVerlauf, hintergrund, hintergrundGefragt, infobereich,
 *     name, anrede, zugestimmt, zustimmung, rechtstexte, datenordner, datenordnerVorgabe,
 *     datenordnerErreichbar, datenordnerWaehlbar}
 *   werkstatt_einrichten {sprache, name?, anrede?, datenordner?, zustimmung: true} → {kennung,
 *     wiederherstellungsschluessel, schluessel, hinweis} oder {kennung, uebernommen: true} (der gewählte
 *     Ordner hatte schon Websites mit Schlüssel); legt still die erste Website an. Fehler am Feld
 *     „name“, „anrede“, „datenordner“ oder „zustimmung“.
 *   werkstatt_grundeinrichtung {sprache, name?, anrede?, datenordner?, zustimmung: true} → Stand (vor
 *     einer Wiederherstellung und wenn nur die Zustimmung fehlt)
 *   werkstatt_profil_setzen {name?, anrede?} → Stand (Einstellungen › Du und Publisher)
 *   werkstatt_sprache_setzen {sprache} → Stand
 *   werkstatt_hintergrund_setzen {an} → Stand (wirkt nur mit infobereich: ein Symbol im Infobereich; jede Wahl
 *     setzt hintergrundGefragt, P.werkstatt.hintergrundFragen fragt nur, solange es fehlt)
 *   werkstatt_schluessel_erneuern → {wiederherstellungsschluessel, schluessel, uebernommen, hinweis}
 *   werkstatt_schluessel_kopieren {schluessel} → {kopiert} (nur der gültige Schlüssel der Werkstatt; die
 *     Hülle unter Windows legt ihn ohne Verlauf ab; sonst 409 `nicht_verfuegbar`, 503 `zwischenablage`)
 *   werkstatt_website_anlegen {name, adresse?, sprache?, theme?, seiten?} → Stand (die neue Website ist offen;
 *     `seiten: false`: ohne Seiten, das Fenster „Erste Seiten anlegen?“ fragt danach)
 *   werkstatt_website_oeffnen {kennung} → Stand
 *   werkstatt_website_entfernen {kennung} → Stand und entfernt: {kennung, ordner}
 *   werkstatt_waehlen {art: "ordner" | "sicherung" | "datenordner"} → {pfad | null} (Dialog des Systems; nur im Programmfenster,
 *     Stand → dialog; sonst 409 `nicht_verfuegbar`)
 *   werkstatt_website_wiederherstellen {pfad, schluessel, sprache?} → Stand (die Website ist offen) und
 *     wiederhergestellt: {kennung}; Fehler am Feld „pfad“ oder „schluessel“; dieselbe Website schon in
 *     der Werkstatt 409 `konflikt`. Eine Werkstatt ohne Schlüssel übernimmt den der Sicherung.
 *   Vom Webspace (src/werkstatt/vom_webspace.rs; ein Vorgang im Kern, 30 Minuten, danach 409
 *   `vorgang_abgelaufen`, ohne Vorgang 409 `kein_vorgang`):
 *   werkstatt_webspace_verbinden {host, port, benutzer} → {hostSchluessel: {art, fingerabdruck}}
 *   werkstatt_webspace_host_bestaetigen {fingerabdruck}; 409 `fingerabdruck_anders`
 *   werkstatt_webspace_ssh_schluessel → {oeffentlich}
 *   werkstatt_webspace_anmelden {art: "schluessel"|"passwort", passwort?} → {anmeldung, start,
 *     schluesselEingetragen, schluesselFehler} (wie webspace_anmelden)
 *   werkstatt_webspace_ordner {pfad?} → {pfad, eltern, eintraege, weitere}
 *   werkstatt_webspace_ordner_setzen {webOrdner?} (ohne: suchen) → {webOrdner, publisherOrdner, publisherLage,
 *     sicherungen: [{datei, zeit, groesse}] (neueste zuerst), grenze, vorhanden}; 409 `kein_publisher`
 *   werkstatt_webspace_wiederherstellen {datei, schluessel, sprache?} → Stand (die Website ist offen) und
 *     wiederhergestellt: {kennung}; Fehler am Feld „schluessel“ oder „datei“
 *   werkstatt_webspace_abbrechen → {abgebrochen}
 *
 * „Aus einer Sicherung …“ und „Vom Webspace …“ stehen in der Einrichtung (als Menü, nach der Zustimmung)
 * und im Fenster „Neue Website“.
 * Den Wiederherstellungsschlüssel dafür hält nur wiederGeheim bzw. vomGeheim, das SFTP-Passwort nur
 * vomPasswort, jeweils bis zum Abschicken. Schließen bricht den Vorgang im Kern ab. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("wk", {
    de: {
      willkommen: "Willkommen bei Publisher", schritt: "Schritt {n} von {m}",
      grundeinrichtung: "Grundeinrichtung", sicherheit: "Sicherheit",
      untertitel: "Deine lokale Schreibwerkstatt, Bibliothek und Website-Veröffentlichung.",
      infoTitel: "Publisher verbindet lokales Schreiben mit einfacher Web-Veröffentlichung:",
      info1Titel: "Lokale Schreibwerkstatt", info1: "Texte schreiben, ordnen und gestalten wie in einer Textverarbeitung, ganz auf deinem Rechner.",
      info2Titel: "Veröffentlichen im Web", info2: "Was du veröffentlichst, wird eine schnelle Website auf deinem eigenen Webspace.",
      info3Titel: "Volle Datenhoheit", info3: "Kein Konto, keine Cloud, keine KI. Ins Netz geht nur, was du veröffentlichst, und die verschlüsselte Notfallsicherung auf deinem Webspace.",
      person: "Dein Name", frei: "freiwillig", personPh: "Wie Publisher dich nennen soll",
      personHilfe: "Damit begrüßt dich Publisher, und deine erste Website heißt so. Beides kannst du später ändern.",
      anrede: "Anrede", anredeDu: "Du", anredeSie: "Sie",
      datenordner: "Speicherort für deine Daten", datenordnerWaehlen: "Ordner wählen …",
      datenordnerHilfe: "Deine Inhalte bleiben auf diesem Rechner, bis du etwas veröffentlichst. Ohne eigene Wahl liegen sie im Ordner von Publisher.",
      datenordnerNicht: "Kein Cloud-Ordner (OneDrive, Dropbox, iCloud) und kein Netzlaufwerk: Dort scheitert die Datenbank, und deine Daten blieben nicht nur hier.",
      datenordnerFest: "Den Speicherort wählst du nur bei der ersten Einrichtung.",
      datenordnerFehlt: "Der Ordner für deine Daten ist nicht erreichbar: {o}. Schließe das Laufwerk an und starte Publisher neu.",
      rechtliches: "Rechtliches", zustimmung: "Ich stimme den {nb} zu und habe die {dh} gelesen.", nbLink: "Nutzungsbedingungen", dhLink: "Datenschutzhinweise",
      zustimmungFehlt: "Bitte stimme den Nutzungsbedingungen zu. Ohne Zustimmung lässt sich Publisher nicht nutzen.",
      zustimmungErneut: "Bevor es weitergeht: Bitte lies die Nutzungsbedingungen und die Datenschutzhinweise und stimme zu.",
      wiederherstellen: "Aus einer Sicherung wiederherstellen …", wiederDateiEintrag: "Aus einer Sicherungsdatei …", wiederVomEintrag: "Vom Webspace (Notfallsicherung) …", woherTitel: "Website wiederherstellen", woherText: "Woher kommt die Sicherung?",
      woherDieser: "Früherer Stand dieser Website", woherDieserText: "Eine der Sicherungen dieser Website; vorher sichert Publisher den jetzigen Stand.",
      woherDateiText: "Eine Sicherungsdatei (.age), etwa von einem USB-Stick oder einer zweiten Festplatte.", woherVomText: "Die verschlüsselte Notfallsicherung, die Publisher nach der Übertragung auf dem Webspace ablegt.",
      einSicherung: "Sicherungen", einSicherungText: "Publisher sichert jeden Tag. Auf einem anderen Datenträger (USB-Stick, zweite Festplatte) überstehen die Sicherungen auch einen Ausfall dieses Rechners.",
      einSicherungSpaeter: "Der Ordner lässt sich auch später unter Einstellungen › Sicherung und Schlüssel wählen.", einSicherungWaehlen: "Ordner wählen …", einSicherungAnders: "Anderen Ordner wählen …",
      weiterZu2: "Weiter zu Schritt 2", zustimmenWeiter: "Zustimmen und weiter",
      vorhanden: "In diesem Ordner liegt schon eine Website. Es fehlt nur noch dein Wiederherstellungsschlüssel.",
      oberflaeche: "Sprache von Publisher", name: "Name der Website", namePh: "Zum Beispiel: Atelier Sommer",
      adresse: "Adresse im Netz", adressePh: "https://www.example.org", adresseText: "Freiwillig. Du kannst sie später unter Website › Angaben eintragen.",
      sprache: "Sprache der Website", theme: "Theme", themeText: "Das Aussehen der Website. Du kannst es jederzeit wechseln.",
      richtetEin: "Wird eingerichtet …",
      // Weiches Trennzeichen: Auf dem Handy bricht das lange Wort an der Fuge, mit Bindestrich.
      schluesselTitel: "Dein Wiederherstellungs­schlüssel", schluesselNeuTitel: "Neuer Wiederherstellungsschlüssel",
      schluesselText: "Die Sicherungen deiner Websites sind verschlüsselt. Lesen kann sie nur, wer diesen Schlüssel hat. Publisher bewahrt ihn nicht auf und zeigt ihn nur dieses eine Mal.",
      schluesselWo: "Notiere oder drucke ihn und bewahre ihn getrennt von diesem Rechner auf, etwa im Passwortmanager oder auf Papier an einem sicheren Ort. Er gilt für alle Websites in Publisher.",
      fingerabdruck: "Schlüsselkennung {f}", kopieren: "Kopieren", kopiertOhneVerlauf: "Kopiert. In den Verlauf der Zwischenablage kommt der Schlüssel nicht, und in einer Minute leert Publisher die Zwischenablage wieder.", drucken: "Drucken",
      notiert: "Ich habe den Schlüssel notiert oder ausgedruckt und bewahre ihn sicher auf.",
      verloren: "Geht er verloren, erzeugst du unter Einstellungen › Sicherung und Schlüssel einen neuen. Vorhandene Sicherungen bleiben dann nur mit dem alten lesbar.",
      losGehts: "Los geht’s", fertig: "Fertig", erstNotieren: "Bestätige zuerst, dass du den Schlüssel aufbewahrt hast.",
      druckTitel: "Wiederherstellungsschlüssel", druckFp: "Schlüsselkennung", druckErzeugt: "Erzeugt am", druckOrdner: "Ordner", nameFehlt: "Bitte gib der Website einen Namen.",
      druckHinweis: "Dieser Schlüssel öffnet die Sicherungen aller Websites in Publisher. Wer ihn hat, kann sie lesen. Bewahre das Blatt getrennt vom Rechner auf.",
      druckGruppen: "Die Leerzeichen dienen nur der Lesbarkeit.",
      websitesTitel: "Deine Websites", websitesText: "Wähle die Website, an der du arbeiten möchtest.",
      keineWebsite: "Noch keine Website", keineWebsiteText: "Lege eine Website an. Sie bekommt einen eigenen Ordner.",
      oeffnen: "Öffnen", oeffnet: "Wird geöffnet …", offen: "geöffnet", ohneAdresse: "noch ohne Adresse", defekt: "Lässt sich nicht lesen: {f}",
      neu: "Neue Website", neuText: "Die Website bekommt einen eigenen Ordner und ist danach geöffnet.",
      anlegen: "Anlegen und öffnen", legtAn: "Wird angelegt …",
      wechseln: "Website wechseln", verwalten: "Websites verwalten", geoeffnet: "Geöffnete Website: {n}",
      ungespeichert: "Noch ist nicht alles gesichert. Warte einen Moment oder speichere deine Änderungen, dann wechsle die Website.",
      entfernen: "Entfernen …", entfernenTitel: "Website entfernen?", entfernenKnopf: "Entfernen", mehr: "Weitere Aktionen für {n}",
      entfernenText: "„{n}“ verschwindet aus Publisher. Gelöscht wird dabei nichts: Der Ordner der Website wandert in den Unterordner „entfernt“. Von dort kannst du ihn sichern oder selbst löschen.",
      entferntTitel: "Website entfernt", entferntText: "„{n}“ ist nicht mehr in Publisher. Ihr Ordner liegt jetzt hier:", ortKopieren: "Ort kopieren",
      introWebsites: "Publisher verwaltet mehrere Websites. Jede Website hat einen eigenen Ordner mit Datenbank und Dateien. Der Wiederherstellungsschlüssel und die Sprache von Publisher gelten für alle.",
      ordner: "Ordner von Publisher", ordnerText: "Hier liegen alle Websites; entfernte im Unterordner „entfernt“.",
      websiteTitel: "Website", websiteFunktion: "Website-Funktion", websiteFunktionText: "Ausgeschaltet ist Publisher nur eine Schreibwerkstatt: Website, Briefkasten, Veröffentlichen und Webspace sind ausgeblendet und gehen nicht mehr ins Netz. Deine Daten bleiben; einschalten bringt alles zurück.", websiteAn: "Die Website ist eingeschaltet.", websiteAus: "Die Website ist ausgeschaltet. Publisher ist jetzt nur Schreibwerkstatt.", websiteAusSeite: "Die Website ist ausgeschaltet", websiteAusSeiteText: "Du nutzt Publisher als Schreibwerkstatt. Schalte die Website ein, um sie zu gestalten und zu veröffentlichen.", websiteEinschalten: "Website einschalten", seitenTitel: "Erste Seiten anlegen?", seitenText: "Deine Website hat noch keine Seiten. Wähle, welche Publisher dir anlegt. Umbenennen, löschen und neue anlegen kannst du jederzeit unter Website › Seiten.", seitenFuss: "Im Fuß der Website", seitenFussText: "In diesen Seiten steht zuerst nur, was du noch redaktionell einfügen musst. Online gehen sie erst, wenn du veröffentlichst.", seitenOhne: "Ohne Seiten beginnen", seitenAnlegen: "Seiten anlegen", seitenLaeuft: "Wird angelegt …", seitenFertig: "Angelegt: {s}.", seitenKeine: "Die Website beginnt ohne Seiten. Eine neue legst du unter Website › Seiten an.", se_startseite: "Startseite", se_blog: "Blog", se_ueber: "Über mich", se_kontakt: "Kontakt", se_impressum: "Impressum", se_datenschutz: "Datenschutzerklärung", se_nutzungsbedingungen: "Nutzungsbedingungen",
      hintergrund: "Im Hintergrund weiterlaufen",
      hintergrundText: "Schließt du das Fenster, bleibt Publisher mit seinem Symbol im Infobereich (unter macOS in der Menüleiste) und erledigt weiter, was ansteht: Abgleich, Sicherungen, geplante Beiträge. Über das Symbol holst du das Fenster zurück oder beendest Publisher.",
      hintergrundOhne: "Dafür braucht Publisher ein Symbol im Infobereich. Das gibt es hier nicht, deshalb beendet Schließen Publisher.",
      hintergrundNur: "Aufgaben laufen nur, solange Publisher läuft; mit dem Rechner startet es nicht von selbst.",
      hintergrundAn: "Publisher läuft nach dem Schließen im Hintergrund weiter.", hintergrundAus: "Schließen beendet Publisher wieder.",
      hgFrage: "Im Hintergrund weiterlaufen?", hgGeplant: "Ein geplanter Beitrag erscheint nur pünktlich, wenn Publisher zu diesem Zeitpunkt läuft.",
      hgKontakt: "Briefe des Kontaktformulars holt Publisher alle 30 Minuten ab, solange es läuft.",
      hgText: "Soll Publisher nach dem Schließen des Fensters mit seinem Symbol im Infobereich weiterlaufen? Ändern lässt sich das jederzeit unter Einstellungen › Du und Publisher, dort unter „Erweitert“.",
      hgJa: "Ja, weiterlaufen", hgNein: "Nein",
      anders: "Eine andere Website ist geöffnet",
      andersText: "In einem anderen Fenster wurde die Website gewechselt. Diese Ansicht gehört noch zur vorigen; Änderungen hier lassen sich nicht mehr speichern. Lade neu, um weiterzuarbeiten.",
      neuLaden: "Neu laden",
      erneuernFrage: "Neuen Schlüssel erzeugen?", erneuern: "Neuen Schlüssel erzeugen", erneuernKurz: "Neuen Schlüssel erzeugen …",
      erneuernText: "Neue Sicherungen aller Websites werden dann für den neuen Schlüssel verschlüsselt. Vorhandene Sicherungen bleiben nur mit dem bisherigen lesbar; bewahre ihn deshalb weiter auf.",
      nichtUebernommen: "Der neue Schlüssel gilt für diese Website ab ihrem nächsten Öffnen.", erzeugt: "Wird erzeugt …",
      wiederTitel: "Website aus einer Sicherung",
      wiederText: "Wähle eine Sicherungsdatei (.age) und gib den Wiederherstellungsschlüssel ein, für den sie verschlüsselt ist. Die Website kommt mit Texten, Seiten, Dateien, Einstellungen und Schlüsseln in Publisher und ist danach geöffnet.",
      wiederEinrichten: "Publisher übernimmt dabei diesen Schlüssel für alle Websites und zeigt keinen neuen.",
      wiederDatei: "Sicherungsdatei", wiederDateiHilfe: "Der vollständige Pfad der Datei, etwa auf einer externen Festplatte.", wiederWaehlen: "Wählen …",
      wiederSchluessel: "Wiederherstellungsschlüssel", wiederSchluesselHilfe: "Er beginnt mit AGE-SECRET-KEY-1. Publisher behält ihn nicht.",
      wiederKnopf: "Wiederherstellen und öffnen", wiederLaeuft: "Wird wiederhergestellt …",
      vomTitel: "Website vom Webspace",
      vomText: "Nach dem Übertragen legt Publisher Notfallsicherungen in den Ordner publisher/ auf dem Webspace. Melde dich dort an. Publisher findet die Notfallsicherungen, du wählst eine und gibst den Wiederherstellungsschlüssel ein. Die Website kommt mit allem zurück und wird danach wieder auf diesen Webspace übertragen.", vomAus: "Vom Webspace holt Publisher eine Sicherung nur mit eingeschalteter Website-Funktion.", vomAusKnopf: "Website einschalten und weiter",
      vomServer: "Webspace", vomServerText: "Die Angaben stehen in der Verwaltung deines Hosters, meist unter SFTP oder SSH.",
      vomAnmeldung: "Anmeldung",
      vomOrdner: "Web-Ordner", vomOrdnerText: "Wähle den Ordner, in den Publisher die Website übertragen hat. Daneben oder darin liegt der Ordner publisher/.",
      vomSicherung: "Notfallsicherung", vomSicherungText: "Die neueste steht oben.", vomKeine: "In publisher/sicherung/ liegt noch keine Notfallsicherung. Sie entsteht nach der Übertragung.",
      vomVorhanden: "Diese Website ist schon da. Öffne sie und setze sie unter Einstellungen › Sicherung und Schlüssel auf eine Sicherung zurück.",
      vomAnderer: "Anderer Ordner", vomKnopf: "Wiederherstellen und öffnen", vomLaeuft: "Wird geladen und wiederhergestellt …"
    },
    en: {
      willkommen: "Welcome to Publisher", schritt: "Step {n} of {m}",
      grundeinrichtung: "Basic setup", sicherheit: "Security",
      untertitel: "Your local writing workshop, library and website publishing.",
      infoTitel: "Publisher combines local writing with simple web publishing:",
      info1Titel: "Local writing workshop", info1: "Write, organise and design texts as in a word processor, entirely on your computer.",
      info2Titel: "Publishing to the web", info2: "What you publish becomes a fast website on your own web space.",
      info3Titel: "Full data ownership", info3: "No account, no cloud, no AI. Only what you publish goes online, plus the encrypted emergency backup on your web space.",
      person: "Your name", frei: "optional", personPh: "What Publisher should call you",
      personHilfe: "Publisher greets you with it, and your first website gets this name. You can change both later.",
      anrede: "Form of address", anredeDu: "Informal", anredeSie: "Formal",
      datenordner: "Where your data is stored", datenordnerWaehlen: "Choose folder …",
      datenordnerHilfe: "Your content stays on this computer until you publish something. Unless you choose otherwise, it is kept in Publisher’s folder.",
      datenordnerNicht: "No cloud folder (OneDrive, Dropbox, iCloud) and no network drive: the database fails there, and your data would no longer stay here only.",
      datenordnerFest: "You choose the storage location only during the first setup.",
      datenordnerFehlt: "The folder for your data cannot be reached: {o}. Connect the drive and restart Publisher.",
      rechtliches: "Legal", zustimmung: "I agree to the {nb} and have read the {dh}.", nbLink: "terms of use", dhLink: "privacy notice",
      zustimmungFehlt: "Please agree to the terms of use. Publisher cannot be used without your agreement.",
      zustimmungErneut: "Before you continue: please read the terms of use and the privacy notice and agree.",
      wiederherstellen: "Restore from a backup …", wiederDateiEintrag: "From a backup file …", wiederVomEintrag: "From the web space (emergency backup) …", woherTitel: "Restore a website", woherText: "Where does the backup come from?",
      woherDieser: "Earlier state of this website", woherDieserText: "One of this website’s backups; Publisher first backs up the current state.",
      woherDateiText: "A backup file (.age), for example from a USB stick or a second hard drive.", woherVomText: "The encrypted emergency backup that Publisher places on the web space after a transfer.",
      einSicherung: "Backups", einSicherungText: "Publisher backs up every day. On another drive (USB stick, second hard drive) the backups also survive a failure of this computer.",
      einSicherungSpaeter: "You can also choose the folder later under Settings › Backup and key.", einSicherungWaehlen: "Choose folder …", einSicherungAnders: "Choose another folder …",
      weiterZu2: "Continue to step 2", zustimmenWeiter: "Agree and continue",
      vorhanden: "This folder already holds a website. Only your recovery key is missing.",
      oberflaeche: "Language of Publisher", name: "Name of the website", namePh: "For example: Summer Studio",
      adresse: "Web address", adressePh: "https://www.example.org", adresseText: "Optional. You can add it later under Website › Details.",
      sprache: "Language of the website", theme: "Theme", themeText: "How the website looks. You can change it at any time.",
      richtetEin: "Setting up …",
      schluesselTitel: "Your recovery key", schluesselNeuTitel: "New recovery key",
      schluesselText: "The backups of your websites are encrypted. Only someone with this key can read them. Publisher does not keep it and shows it only this once.",
      schluesselWo: "Write it down or print it and keep it away from this computer, for example in a password manager or on paper in a safe place. It applies to all websites in Publisher.",
      fingerabdruck: "Key ID {f}", kopieren: "Copy", kopiertOhneVerlauf: "Copied. The key stays out of the clipboard history, and Publisher will clear the clipboard again in one minute.", drucken: "Print",
      notiert: "I have written down or printed the key and keep it in a safe place.",
      verloren: "If you lose it, create a new one under Settings › Backup and key. Existing backups can then only be read with the old one.",
      losGehts: "Let’s go", fertig: "Done", erstNotieren: "First confirm that you have stored the key.",
      druckTitel: "Recovery key", druckFp: "Key ID", druckErzeugt: "Created on", druckOrdner: "Folder", nameFehlt: "Please give the website a name.",
      druckHinweis: "This key opens the backups of every website in Publisher. Whoever has it can read them. Keep this sheet away from the computer.",
      druckGruppen: "The spaces are only there for readability.",
      websitesTitel: "Your websites", websitesText: "Choose the website you want to work on.",
      keineWebsite: "No website yet", keineWebsiteText: "Create a website. It gets its own folder.",
      oeffnen: "Open", oeffnet: "Opening …", offen: "open", ohneAdresse: "no address yet", defekt: "Cannot be read: {f}",
      neu: "New website", neuText: "The website gets its own folder and opens right away.",
      anlegen: "Create and open", legtAn: "Creating …",
      wechseln: "Switch website", verwalten: "Manage websites", geoeffnet: "Open website: {n}",
      ungespeichert: "Not everything has been saved yet. Wait a moment or save your changes, then switch the website.",
      entfernen: "Remove …", entfernenTitel: "Remove website?", entfernenKnopf: "Remove", mehr: "More actions for {n}",
      entfernenText: "“{n}” disappears from Publisher. Nothing is deleted: the website’s folder moves to the “entfernt” (removed) subfolder. From there you can back it up or delete it yourself.",
      entferntTitel: "Website removed", entferntText: "“{n}” is no longer in Publisher. Its folder is now here:", ortKopieren: "Copy location",
      introWebsites: "Publisher manages several websites. Each website has its own folder with database and files. The recovery key and the language of Publisher apply to all of them.",
      ordner: "Publisher folder", ordnerText: "All websites live here; removed ones in the “entfernt” subfolder.",
      websiteTitel: "Website", websiteFunktion: "Website features", websiteFunktionText: "Switched off, Publisher is only a writing workshop: Website, Mailbox, Publish and Webspace are hidden and no longer go online. Your data stays; switching on brings everything back.", websiteAn: "The website is switched on.", websiteAus: "The website is switched off. Publisher is now only a writing workshop.", websiteAusSeite: "The website is switched off", websiteAusSeiteText: "You are using Publisher as a writing workshop. Switch the website on to design and publish it.", websiteEinschalten: "Switch website on", seitenTitel: "Create first pages?", seitenText: "Your website has no pages yet. Choose which ones Publisher creates for you. You can rename, delete and add pages at any time under Website › Pages.", seitenFuss: "In the website’s footer", seitenFussText: "At first, these pages only say what you still have to add yourself. They go online only when you publish.", seitenOhne: "Start without pages", seitenAnlegen: "Create pages", seitenLaeuft: "Creating …", seitenFertig: "Created: {s}.", seitenKeine: "The website starts without pages. Create a new one under Website › Pages.", se_startseite: "Home", se_blog: "Blog", se_ueber: "About me", se_kontakt: "Contact", se_impressum: "Legal notice", se_datenschutz: "Privacy policy", se_nutzungsbedingungen: "Terms of use",
      hintergrund: "Keep running in the background",
      hintergrundText: "When you close the window, Publisher stays in the notification area (the menu bar on macOS) and keeps doing what is due: checking the webspace, backups, scheduled posts. Use the icon to bring the window back or to quit Publisher.",
      hintergrundOhne: "This needs a Publisher icon in the notification area, which isn’t available here, so closing quits Publisher.",
      hintergrundNur: "Tasks only run while Publisher is running; it does not start with your computer.",
      hintergrundAn: "Publisher keeps running after you close the window.", hintergrundAus: "Closing quits Publisher again.",
      hgFrage: "Keep running in the background?", hgGeplant: "A scheduled post only appears on time if Publisher is running at that moment.",
      hgKontakt: "Publisher fetches contact form letters every 30 minutes while it is running.",
      hgText: "Should Publisher keep running in the notification area after you close the window? You can change this at any time under Settings › You and Publisher, in “Advanced”.",
      hgJa: "Yes, keep running", hgNein: "No",
      anders: "A different website is open",
      andersText: "The website was switched in another window. This view still belongs to the previous one; changes here can no longer be saved. Reload to continue.",
      neuLaden: "Reload",
      erneuernFrage: "Create a new key?", erneuern: "Create new key", erneuernKurz: "Create new key …",
      erneuernText: "New backups of all websites will then be encrypted for the new key. Existing backups can only be read with the previous one, so keep it as well.",
      nichtUebernommen: "The new key applies to this website from the next time it is opened.", erzeugt: "Creating …",
      wiederTitel: "Website from a backup",
      wiederText: "Choose a backup file (.age) and enter the recovery key it is encrypted for. The website comes into Publisher with its texts, pages, files, settings and keys and opens right away.",
      wiederEinrichten: "Publisher adopts this key for all websites and shows no new one.",
      wiederDatei: "Backup file", wiederDateiHilfe: "The full path of the file, for example on an external drive.", wiederWaehlen: "Choose …",
      wiederSchluessel: "Recovery key", wiederSchluesselHilfe: "It starts with AGE-SECRET-KEY-1. Publisher does not keep it.",
      wiederKnopf: "Restore and open", wiederLaeuft: "Restoring …",
      vomTitel: "Website from web space",
      vomText: "After a transfer, Publisher puts emergency backups into the folder publisher/ on the web space. Sign in there. Publisher finds the emergency backups; you choose one and enter the recovery key. The website comes back with everything and is then transferred to this web space again.", vomAus: "Publisher can only fetch a backup from the web space while the website features are switched on.", vomAusKnopf: "Switch on the website and continue",
      vomServer: "Web space", vomServerText: "You find these details in your hosting provider’s control panel, usually under SFTP or SSH.",
      vomAnmeldung: "Sign-in",
      vomOrdner: "Web folder", vomOrdnerText: "Choose the folder Publisher transferred the website to. The folder publisher/ is next to it or inside it.",
      vomSicherung: "Emergency backup", vomSicherungText: "The newest is at the top.", vomKeine: "There is no emergency backup in publisher/sicherung/ yet. One is made after a transfer.",
      vomVorhanden: "This website is already here. Open it and reset it to a backup under Settings › Backup and key.",
      vomAnderer: "Other folder", vomKnopf: "Restore and open", vomLaeuft: "Downloading and restoring …"
    },
    fr: {
      willkommen: "Bienvenue dans Publisher", schritt: "Étape {n} sur {m}",
      grundeinrichtung: "Configuration de base", sicherheit: "Sécurité",
      untertitel: "Ton atelier d’écriture local, ta bibliothèque et la publication de ton site web.",
      infoTitel: "Publisher associe l’écriture en local à une publication web simple :",
      info1Titel: "Atelier d’écriture local", info1: "Écris, organise et mets en forme tes textes comme dans un traitement de texte, entièrement sur ton ordinateur.",
      info2Titel: "Publication sur le web", info2: "Ce que tu publies devient un site web rapide sur ton propre hébergement.",
      info3Titel: "Maîtrise totale de tes données", info3: "Pas de compte, pas de cloud, pas d’IA. Seul ce que tu publies va en ligne, ainsi que la sauvegarde de secours chiffrée sur ton hébergement.",
      person: "Ton nom", frei: "facultatif", personPh: "Comment Publisher doit t’appeler",
      personHilfe: "Publisher t’accueille avec ce nom, et ton premier site le porte. Tu peux modifier les deux plus tard.",
      anrede: "Forme d’adresse", anredeDu: "Tutoiement", anredeSie: "Vouvoiement",
      datenordner: "Emplacement de tes données", datenordnerWaehlen: "Choisir un dossier …",
      datenordnerHilfe: "Tes contenus restent sur cet ordinateur jusqu’à ce que tu publies quelque chose. Sauf choix contraire, ils sont dans le dossier de Publisher.",
      datenordnerNicht: "Pas de dossier cloud (OneDrive, Dropbox, iCloud) ni de lecteur réseau : la base de données y échoue, et tes données ne resteraient plus seulement ici.",
      datenordnerFest: "L’emplacement se choisit uniquement lors de la première configuration.",
      datenordnerFehlt: "Le dossier de tes données est inaccessible : {o}. Branche le disque et redémarre Publisher.",
      rechtliches: "Mentions juridiques", zustimmung: "J’accepte les {nb} et j’ai lu les {dh}.", nbLink: "conditions d’utilisation", dhLink: "informations sur la confidentialité",
      zustimmungFehlt: "Accepte les conditions d’utilisation. Sans ton accord, Publisher ne peut pas être utilisé.",
      zustimmungErneut: "Avant de continuer : lis les conditions d’utilisation et les informations sur la confidentialité, puis accepte-les.",
      wiederherstellen: "Restaurer depuis une sauvegarde …", wiederDateiEintrag: "Depuis un fichier de sauvegarde …", wiederVomEintrag: "Depuis l’hébergement (sauvegarde de secours) …", woherTitel: "Restaurer un site", woherText: "D’où vient la sauvegarde ?",
      woherDieser: "État antérieur de ce site", woherDieserText: "L’une des sauvegardes de ce site ; Publisher sauvegarde d’abord l’état actuel.",
      woherDateiText: "Un fichier de sauvegarde (.age), par exemple sur une clé USB ou un second disque dur.", woherVomText: "La sauvegarde de secours chiffrée que Publisher dépose sur l’hébergement après le transfert.",
      einSicherung: "Sauvegardes", einSicherungText: "Publisher sauvegarde chaque jour. Sur un autre support (clé USB, second disque dur), les sauvegardes survivent aussi à une panne de cet ordinateur.",
      einSicherungSpaeter: "Le dossier peut aussi être choisi plus tard sous Paramètres › Sauvegarde et clé.", einSicherungWaehlen: "Choisir un dossier …", einSicherungAnders: "Choisir un autre dossier …",
      weiterZu2: "Continuer vers l’étape 2", zustimmenWeiter: "Accepter et continuer",
      vorhanden: "Ce dossier contient déjà un site. Il ne manque que ta clé de récupération.",
      oberflaeche: "Langue de Publisher", name: "Nom du site", namePh: "Par exemple : Atelier d’été",
      adresse: "Adresse web", adressePh: "https://www.example.org", adresseText: "Facultatif. Tu peux l’ajouter plus tard sous Site web › Informations.",
      sprache: "Langue du site", theme: "Thème", themeText: "L’apparence du site. Tu peux en changer à tout moment.",
      richtetEin: "Configuration …",
      schluesselTitel: "Ta clé de récupération", schluesselNeuTitel: "Nouvelle clé de récupération",
      schluesselText: "Les sauvegardes de tes sites sont chiffrées. Seule une personne qui possède cette clé peut les lire. Publisher ne la conserve pas et ne l’affiche que cette fois.",
      schluesselWo: "Note-la ou imprime-la et garde-la à l’écart de cet ordinateur, par exemple dans un gestionnaire de mots de passe ou sur papier en lieu sûr. Elle vaut pour tous les sites dans Publisher.",
      fingerabdruck: "Identifiant de clé {f}", kopieren: "Copier", kopiertOhneVerlauf: "Copié. La clé n’entre pas dans l’historique du presse-papiers, et dans une minute, Publisher videra à nouveau le presse-papiers.", drucken: "Imprimer",
      notiert: "J’ai noté ou imprimé la clé et je la conserve en lieu sûr.",
      verloren: "Si tu la perds, crée-en une nouvelle sous Paramètres › Sauvegarde et clé. Les sauvegardes existantes ne se liront alors qu’avec l’ancienne.",
      losGehts: "C’est parti", fertig: "Terminé", erstNotieren: "Confirme d’abord que tu as conservé la clé.",
      druckTitel: "Clé de récupération", druckFp: "Identifiant de clé", druckErzeugt: "Créée le", druckOrdner: "Dossier", nameFehlt: "Merci de donner un nom au site.",
      druckHinweis: "Cette clé ouvre les sauvegardes de tous les sites dans Publisher. Qui la détient peut les lire. Garde cette feuille à l’écart de l’ordinateur.",
      druckGruppen: "Les espaces ne servent qu’à la lisibilité.",
      websitesTitel: "Tes sites", websitesText: "Choisis le site sur lequel tu veux travailler.",
      keineWebsite: "Pas encore de site", keineWebsiteText: "Crée un site. Il reçoit son propre dossier.",
      oeffnen: "Ouvrir", oeffnet: "Ouverture …", offen: "ouvert", ohneAdresse: "pas encore d’adresse", defekt: "Illisible : {f}",
      neu: "Nouveau site", neuText: "Le site reçoit son propre dossier et s’ouvre aussitôt.",
      anlegen: "Créer et ouvrir", legtAn: "Création …",
      wechseln: "Changer de site", verwalten: "Gérer les sites", geoeffnet: "Site ouvert : {n}",
      ungespeichert: "Tout n’est pas encore enregistré. Patiente un instant ou enregistre tes modifications, puis change de site.",
      entfernen: "Retirer …", entfernenTitel: "Retirer le site ?", entfernenKnopf: "Retirer", mehr: "Autres actions pour {n}",
      entfernenText: "« {n} » disparaît de Publisher. Rien n’est supprimé : le dossier du site va dans le sous-dossier « entfernt » (retirés). De là, tu peux le sauvegarder ou le supprimer toi-même.",
      entferntTitel: "Site retiré", entferntText: "« {n} » ne fait plus partie de Publisher. Son dossier se trouve maintenant ici :", ortKopieren: "Copier l’emplacement",
      introWebsites: "Publisher gère plusieurs sites. Chaque site a son propre dossier avec base de données et fichiers. La clé de récupération et la langue de Publisher valent pour tous.",
      ordner: "Dossier de Publisher", ordnerText: "Tous les sites se trouvent ici ; les sites retirés dans le sous-dossier « entfernt ».",
      websiteTitel: "Site web", websiteFunktion: "Fonction site web", websiteFunktionText: "Désactivé, Publisher n’est qu’un atelier d’écriture : Site web, Boîte aux lettres, Publier et Hébergement sont masqués et ne vont plus sur Internet. Tes données restent ; réactiver ramène tout.", websiteAn: "Le site web est activé.", websiteAus: "Le site web est désactivé. Publisher n’est plus qu’un atelier d’écriture.", websiteAusSeite: "Le site web est désactivé", websiteAusSeiteText: "Tu utilises Publisher comme atelier d’écriture. Active le site web pour le mettre en forme et le publier.", websiteEinschalten: "Activer le site web", seitenTitel: "Créer les premières pages ?", seitenText: "Ton site n’a pas encore de pages. Choisis celles que Publisher crée pour toi. Tu peux renommer, supprimer et ajouter des pages à tout moment sous Site web › Pages.", seitenFuss: "En pied de page du site", seitenFussText: "Au début, ces pages disent seulement ce qu’il te reste à compléter. Elles ne sont mises en ligne que lorsque tu publies.", seitenOhne: "Commencer sans pages", seitenAnlegen: "Créer les pages", seitenLaeuft: "Création …", seitenFertig: "Pages créées : {s}.", seitenKeine: "Le site commence sans pages. Crées-en une sous Site web › Pages.", se_startseite: "Accueil", se_blog: "Blog", se_ueber: "À propos", se_kontakt: "Contact", se_impressum: "Mentions légales", se_datenschutz: "Politique de confidentialité", se_nutzungsbedingungen: "Conditions d’utilisation",
      hintergrund: "Continuer en arrière-plan",
      hintergrundText: "Quand tu fermes la fenêtre, Publisher reste dans la zone de notification (la barre des menus sur macOS) et continue ce qui est prévu : vérification de l’hébergement, sauvegardes, articles programmés. L’icône te permet de rouvrir la fenêtre ou de quitter Publisher.",
      hintergrundOhne: "Il faut pour cela une icône de Publisher dans la zone de notification ; elle n’est pas disponible ici, donc fermer quitte Publisher.",
      hintergrundNur: "Les tâches ne s’exécutent que tant que Publisher est ouvert ; il ne démarre pas avec l’ordinateur.",
      hintergrundAn: "Publisher continue en arrière-plan après la fermeture de la fenêtre.", hintergrundAus: "Fermer la fenêtre quitte de nouveau Publisher.",
      hgFrage: "Continuer en arrière-plan ?", hgGeplant: "Un article programmé ne paraît à l’heure que si Publisher est ouvert à ce moment-là.",
      hgKontakt: "Publisher récupère les lettres du formulaire de contact toutes les 30 minutes tant qu’il est ouvert.",
      hgText: "Publisher doit-il continuer dans la zone de notification après la fermeture de la fenêtre ? Tu peux le changer à tout moment sous Paramètres › Toi et Publisher, dans « Avancé ».",
      hgJa: "Oui, continuer", hgNein: "Non",
      anders: "Un autre site est ouvert",
      andersText: "Le site a été changé dans une autre fenêtre. Cette vue appartient encore au précédent ; les modifications ici ne peuvent plus être enregistrées. Recharge pour continuer.",
      neuLaden: "Recharger",
      erneuernFrage: "Créer une nouvelle clé ?", erneuern: "Créer une nouvelle clé", erneuernKurz: "Créer une nouvelle clé …",
      erneuernText: "Les nouvelles sauvegardes de tous les sites seront alors chiffrées pour la nouvelle clé. Les sauvegardes existantes ne se liront qu’avec la précédente ; conserve-la donc aussi.",
      nichtUebernommen: "La nouvelle clé vaut pour ce site dès sa prochaine ouverture.", erzeugt: "Création …",
      wiederTitel: "Site à partir d’une sauvegarde",
      wiederText: "Choisis un fichier de sauvegarde (.age) et saisis la clé de récupération pour laquelle il est chiffré. Le site arrive dans Publisher avec ses textes, pages, fichiers, paramètres et clés, puis s’ouvre.",
      wiederEinrichten: "Publisher adopte alors cette clé pour tous les sites et n’en affiche pas de nouvelle.",
      wiederDatei: "Fichier de sauvegarde", wiederDateiHilfe: "Le chemin complet du fichier, par exemple sur un disque externe.", wiederWaehlen: "Choisir …",
      wiederSchluessel: "Clé de récupération", wiederSchluesselHilfe: "Elle commence par AGE-SECRET-KEY-1. Publisher ne la conserve pas.",
      wiederKnopf: "Restaurer et ouvrir", wiederLaeuft: "Restauration …",
      vomTitel: "Site depuis l’hébergement",
      vomText: "Après le transfert, Publisher dépose des sauvegardes de secours dans le dossier publisher/ de l’hébergement. Connecte-toi. Publisher trouve les sauvegardes de secours ; tu en choisis une et saisis la clé de récupération. Le site revient avec tout son contenu et est ensuite de nouveau transféré sur cet hébergement.", vomAus: "Publisher ne peut récupérer une sauvegarde sur l’hébergement que si la fonction site web est activée.", vomAusKnopf: "Activer le site web et continuer",
      vomServer: "Hébergement", vomServerText: "Ces informations se trouvent dans l’espace client de ton hébergeur, généralement sous SFTP ou SSH.",
      vomAnmeldung: "Connexion",
      vomOrdner: "Dossier web", vomOrdnerText: "Choisis le dossier dans lequel Publisher a transféré le site. Le dossier publisher/ se trouve à côté ou dedans.",
      vomSicherung: "Sauvegarde de secours", vomSicherungText: "La plus récente est en haut.", vomKeine: "Il n’y a pas encore de sauvegarde de secours dans publisher/sicherung/. Elle est créée après un transfert.",
      vomVorhanden: "Ce site est déjà là. Ouvre-le et restaure-le à partir d’une sauvegarde sous Paramètres › Sauvegarde et clé.",
      vomAnderer: "Autre dossier", vomKnopf: "Restaurer et ouvrir", vomLaeuft: "Téléchargement et restauration …"
    },
    es: {
      willkommen: "Te damos la bienvenida a Publisher", schritt: "Paso {n} de {m}",
      grundeinrichtung: "Configuración básica", sicherheit: "Seguridad",
      untertitel: "Tu taller de escritura local, tu biblioteca y la publicación de tu sitio web.",
      infoTitel: "Publisher combina la escritura local con una publicación web sencilla:",
      info1Titel: "Taller de escritura local", info1: "Escribe, ordena y da formato a tus textos como en un procesador de textos, todo en tu ordenador.",
      info2Titel: "Publicación en la web", info2: "Lo que publicas se convierte en un sitio web rápido en tu propio alojamiento web.",
      info3Titel: "Control total de tus datos", info3: "Sin cuenta, sin nube, sin IA. Solo sale a internet lo que publicas, además de la copia de emergencia cifrada en tu alojamiento web.",
      person: "Tu nombre", frei: "opcional", personPh: "Cómo debe llamarte Publisher",
      personHilfe: "Publisher te saluda con él y tu primer sitio lleva ese nombre. Puedes cambiar ambos más adelante.",
      anrede: "Trato", anredeDu: "Tú", anredeSie: "Usted",
      datenordner: "Dónde se guardan tus datos", datenordnerWaehlen: "Elegir carpeta …",
      datenordnerHilfe: "Tus contenidos se quedan en este ordenador hasta que publiques algo. Si no eliges otra, están en la carpeta de Publisher.",
      datenordnerNicht: "Ni carpetas en la nube (OneDrive, Dropbox, iCloud) ni unidades de red: la base de datos falla allí y tus datos ya no se quedarían solo aquí.",
      datenordnerFest: "La ubicación solo se elige en la primera configuración.",
      datenordnerFehlt: "No se puede acceder a la carpeta de tus datos: {o}. Conecta la unidad y reinicia Publisher.",
      rechtliches: "Aspectos legales", zustimmung: "Acepto las {nb} y he leído el {dh}.", nbLink: "condiciones de uso", dhLink: "aviso de privacidad",
      zustimmungFehlt: "Acepta las condiciones de uso. Sin tu conformidad no se puede usar Publisher.",
      zustimmungErneut: "Antes de continuar: lee las condiciones de uso y el aviso de privacidad y acéptalos.",
      wiederherstellen: "Restaurar desde una copia de seguridad …", wiederDateiEintrag: "Desde un archivo de copia …", wiederVomEintrag: "Desde el alojamiento web (copia de emergencia) …", woherTitel: "Restaurar un sitio", woherText: "¿De dónde viene la copia?",
      woherDieser: "Estado anterior de este sitio", woherDieserText: "Una de las copias de este sitio; antes Publisher guarda una copia del estado actual.",
      woherDateiText: "Un archivo de copia (.age), por ejemplo de una memoria USB o un segundo disco duro.", woherVomText: "La copia de emergencia cifrada que Publisher deja en el alojamiento web tras la transferencia.",
      einSicherung: "Copias de seguridad", einSicherungText: "Publisher hace una copia cada día. En otro soporte (memoria USB, segundo disco duro) las copias sobreviven también a un fallo de este ordenador.",
      einSicherungSpaeter: "La carpeta también puede elegirse más tarde en Ajustes › Copia y clave.", einSicherungWaehlen: "Elegir carpeta …", einSicherungAnders: "Elegir otra carpeta …",
      weiterZu2: "Continuar al paso 2", zustimmenWeiter: "Aceptar y continuar",
      vorhanden: "Esta carpeta ya contiene un sitio. Solo falta tu clave de recuperación.",
      oberflaeche: "Idioma de Publisher", name: "Nombre del sitio", namePh: "Por ejemplo: Taller de verano",
      adresse: "Dirección web", adressePh: "https://www.example.org", adresseText: "Opcional. Puedes añadirla más tarde en Sitio web › Datos.",
      sprache: "Idioma del sitio", theme: "Tema", themeText: "El aspecto del sitio. Puedes cambiarlo cuando quieras.",
      richtetEin: "Configurando …",
      schluesselTitel: "Tu clave de recuperación", schluesselNeuTitel: "Nueva clave de recuperación",
      schluesselText: "Las copias de seguridad de tus sitios están cifradas. Solo puede leerlas quien tenga esta clave. Publisher no la guarda y solo la muestra esta vez.",
      schluesselWo: "Anótala o imprímela y guárdala lejos de este ordenador, por ejemplo en un gestor de contraseñas o en papel en un lugar seguro. Vale para todos los sitios en Publisher.",
      fingerabdruck: "Identificador de clave {f}", kopieren: "Copiar", kopiertOhneVerlauf: "Copiado. La clave no entra en el historial del portapapeles, y dentro de un minuto, Publisher vaciará de nuevo el portapapeles.", drucken: "Imprimir",
      notiert: "He anotado o impreso la clave y la guardo en un lugar seguro.",
      verloren: "Si la pierdes, crea una nueva en Ajustes › Copia y clave. Las copias existentes solo podrán leerse con la anterior.",
      losGehts: "Empezar", fertig: "Listo", erstNotieren: "Confirma primero que has guardado la clave.",
      druckTitel: "Clave de recuperación", druckFp: "Identificador de clave", druckErzeugt: "Creada el", druckOrdner: "Carpeta", nameFehlt: "Ponle un nombre al sitio.",
      druckHinweis: "Esta clave abre las copias de seguridad de todos los sitios en Publisher. Quien la tenga puede leerlas. Guarda esta hoja lejos del ordenador.",
      druckGruppen: "Los espacios solo sirven para leerla mejor.",
      websitesTitel: "Tus sitios", websitesText: "Elige el sitio en el que quieres trabajar.",
      keineWebsite: "Todavía no hay ningún sitio", keineWebsiteText: "Crea un sitio. Tendrá su propia carpeta.",
      oeffnen: "Abrir", oeffnet: "Abriendo …", offen: "abierto", ohneAdresse: "todavía sin dirección", defekt: "No se puede leer: {f}",
      neu: "Nuevo sitio", neuText: "El sitio tendrá su propia carpeta y se abrirá enseguida.",
      anlegen: "Crear y abrir", legtAn: "Creando …",
      wechseln: "Cambiar de sitio", verwalten: "Gestionar sitios", geoeffnet: "Sitio abierto: {n}",
      ungespeichert: "Todavía no está todo guardado. Espera un momento o guarda tus cambios y después cambia de sitio.",
      entfernen: "Quitar …", entfernenTitel: "¿Quitar el sitio?", entfernenKnopf: "Quitar", mehr: "Más acciones para {n}",
      entfernenText: "«{n}» desaparece de Publisher. No se borra nada: la carpeta del sitio pasa a la subcarpeta «entfernt» (quitados). Desde allí puedes guardarla o borrarla tú.",
      entferntTitel: "Sitio quitado", entferntText: "«{n}» ya no está en Publisher. Su carpeta está ahora aquí:", ortKopieren: "Copiar ubicación",
      introWebsites: "Publisher gestiona varios sitios. Cada sitio tiene su propia carpeta con base de datos y archivos. La clave de recuperación y el idioma de Publisher valen para todos.",
      ordner: "Carpeta de Publisher", ordnerText: "Aquí están todos los sitios; los quitados, en la subcarpeta «entfernt».",
      websiteTitel: "Sitio web", websiteFunktion: "Función de sitio web", websiteFunktionText: "Desactivado, Publisher es solo un taller de escritura: Sitio web, Buzón, Publicar y Alojamiento web quedan ocultos y ya no salen a internet. Tus datos se quedan; al activarlo vuelve todo.", websiteAn: "El sitio web está activado.", websiteAus: "El sitio web está desactivado. Publisher es ahora solo un taller de escritura.", websiteAusSeite: "El sitio web está desactivado", websiteAusSeiteText: "Usas Publisher como taller de escritura. Activa el sitio web para diseñarlo y publicarlo.", websiteEinschalten: "Activar el sitio web", seitenTitel: "¿Crear las primeras páginas?", seitenText: "Tu sitio web aún no tiene páginas. Elige cuáles te crea Publisher. Puedes renombrar, eliminar y añadir páginas en cualquier momento en Sitio web › Páginas.", seitenFuss: "En el pie del sitio", seitenFussText: "Al principio, estas páginas solo dicen lo que aún tienes que completar. No se publican hasta que pulses publicar.", seitenOhne: "Empezar sin páginas", seitenAnlegen: "Crear páginas", seitenLaeuft: "Creando …", seitenFertig: "Páginas creadas: {s}.", seitenKeine: "El sitio empieza sin páginas. Crea una nueva en Sitio web › Páginas.", se_startseite: "Inicio", se_blog: "Blog", se_ueber: "Sobre mí", se_kontakt: "Contacto", se_impressum: "Aviso legal", se_datenschutz: "Política de privacidad", se_nutzungsbedingungen: "Condiciones de uso",
      hintergrund: "Seguir en segundo plano",
      hintergrundText: "Al cerrar la ventana, Publisher se queda en el área de notificación (en macOS, en la barra de menús) y sigue con lo pendiente: revisar el alojamiento, copias de seguridad, entradas programadas. Desde el icono recuperas la ventana o cierras Publisher.",
      hintergrundOhne: "Para esto Publisher necesita un icono en el área de notificación; aquí no está disponible, así que cerrar la ventana cierra Publisher.",
      hintergrundNur: "Las tareas solo se ejecutan mientras Publisher esté abierto; no se inicia con el ordenador.",
      hintergrundAn: "Publisher sigue en segundo plano al cerrar la ventana.", hintergrundAus: "Cerrar la ventana vuelve a cerrar Publisher.",
      hgFrage: "¿Seguir en segundo plano?", hgGeplant: "Una entrada programada solo aparece a tiempo si Publisher está abierto en ese momento.",
      hgKontakt: "Publisher recoge las cartas del formulario de contacto cada 30 minutos mientras está abierto.",
      hgText: "¿Debe Publisher seguir en el área de notificación al cerrar la ventana? Puedes cambiarlo cuando quieras en Ajustes › Tú y Publisher, en «Avanzado».",
      hgJa: "Sí, seguir", hgNein: "No",
      anders: "Hay otro sitio abierto",
      andersText: "Se cambió de sitio en otra ventana. Esta vista aún pertenece al anterior; los cambios aquí ya no se pueden guardar. Recarga para seguir.",
      neuLaden: "Recargar",
      erneuernFrage: "¿Crear una clave nueva?", erneuern: "Crear clave nueva", erneuernKurz: "Crear clave nueva …",
      erneuernText: "Las nuevas copias de todos los sitios se cifrarán entonces para la clave nueva. Las copias existentes solo podrán leerse con la anterior; guárdala también.",
      nichtUebernommen: "La clave nueva se aplica a este sitio desde la próxima vez que se abra.", erzeugt: "Creando …",
      wiederTitel: "Sitio desde una copia de seguridad",
      wiederText: "Elige un archivo de copia (.age) e introduce la clave de recuperación para la que está cifrado. El sitio llega a Publisher con sus textos, páginas, archivos, ajustes y claves, y se abre enseguida.",
      wiederEinrichten: "Publisher adopta esta clave para todos los sitios y no muestra ninguna nueva.",
      wiederDatei: "Archivo de copia", wiederDateiHilfe: "La ruta completa del archivo, por ejemplo en un disco externo.", wiederWaehlen: "Elegir …",
      wiederSchluessel: "Clave de recuperación", wiederSchluesselHilfe: "Empieza por AGE-SECRET-KEY-1. Publisher no la guarda.",
      wiederKnopf: "Restaurar y abrir", wiederLaeuft: "Restaurando …",
      vomTitel: "Sitio desde el alojamiento web",
      vomText: "Después de la transferencia, Publisher deja copias de emergencia en la carpeta publisher/ del alojamiento web. Inicia sesión allí. Publisher encuentra las copias de emergencia; tú eliges una e introduces la clave de recuperación. El sitio vuelve con todo y después se transfiere de nuevo a este alojamiento.", vomAus: "Publisher solo puede traer una copia del alojamiento web con la función de sitio web activada.", vomAusKnopf: "Activar el sitio web y continuar",
      vomServer: "Alojamiento web", vomServerText: "Encontrarás estos datos en el panel de tu proveedor de alojamiento, normalmente en SFTP o SSH.",
      vomAnmeldung: "Inicio de sesión",
      vomOrdner: "Carpeta web", vomOrdnerText: "Elige la carpeta a la que Publisher transfirió el sitio. La carpeta publisher/ está al lado o dentro.",
      vomSicherung: "Copia de emergencia", vomSicherungText: "La más reciente está arriba.", vomKeine: "Todavía no hay ninguna copia de emergencia en publisher/sicherung/. Se crea después de una transferencia.",
      vomVorhanden: "Este sitio ya está aquí. Ábrelo y restáuralo a una copia en Ajustes › Copia y clave.",
      vomAnderer: "Otra carpeta", vomKnopf: "Restaurar y abrir", vomLaeuft: "Descargando y restaurando …"
    }
  });

  var SPRACHEN = [["de", "Deutsch"], ["en", "English"], ["fr", "Français"], ["es", "Español"]];
  /* Zustand der Werkstatt-Ansichten. Der Schlüssel (geheim) lebt nur hier, bis die Person bestätigt. */
  var S = {
    form: null,       // Einrichtung, Schritt 1: {name, anrede, datenordner, zustimmung, fehler, feld}
    laeuft: null,     // "einrichten" | "grund" | "anlegen" | "oeffnen:<kennung>" | "entfernen" | "erneuern" | "waehlen" | "wiederherstellen" | "vom:<befehl>"
    rechtstext: null, // Fenster mit Nutzungsbedingungen oder Datenschutzhinweisen: {art, zurueck}
    geheim: null,     // {wiederherstellungsschluessel, schluessel, zeit, neu: bool (erneuert), uebernommen}
    notiert: false,
    neu: null,        // Fenster „Neue Website“: wie form
    neuZurueck: null, // wer danach den Fokus bekommt (Kennung des Auslösers)
    entfernen: null,  // {kennung, name}
    entfernt: null,   // {name, ordner}
    erneuern: false,  // Rückfrage vor dem neuen Schlüssel
    anders: false,    // eine andere Website ist offen
    wieder: null,     // Fenster „Aus einer Sicherung“: {pfad, fehler, feld, zurueck}
    woher: null,      // Assistent „Website wiederherstellen“, erster Schritt: {zurueck, dieser}
    vom: null,        // Fenster „Vom Webspace“: {schritt, host, port, benutzer, gezeigt, selbst, ssh, anmeldung, ordner, gewaehlt, datei, fehler, feld, zurueck}
    hintergrund: false, // „Im Hintergrund weiterlaufen“ wird gerade gespeichert
    hgFrage: null // die offene Frage danach: geplant oder kontakt
  };

  function stand() { return P.zustand.werkstatt || null; }
  /** Der Kern baut bei jeder Änderung neu: Die Karte blendet nur ein, wenn eine andere erscheint, nicht
   *  bei jedem Tastendruck (wie data-still der Fenster in B.fenster). */
  var karteZuletzt = null;
  function karteStill(k) { var still = karteZuletzt === k; karteZuletzt = k; return still ? "1" : null; }
  function websites() { var w = stand(); return (w && Array.isArray(w.websites)) ? w.websites : []; }
  function offene() { return websites().filter(function (x) { return x.offen; })[0] || null; }
  var fehlerToast = B.fehlerToast;
  function nameVon(w) { return w.name || w.kennung; }
  function hostVon(adresse) {
    if (!adresse) return "";
    try { return new URL(adresse).host || adresse; } catch (e) { return adresse; }
  }
  function standNeu() { return Verbindung.werkstatt("werkstatt_stand", {}).then(function (w) { P.werkstattUebernehmen(w); return w; }); }

  // ------------------------------------------------------------ Wechseln
  /** Nach Öffnen und Anlegen: neu unter /admin/ (ohne Parameter), damit nichts der vorigen Website bleibt. */
  function neuLaden() { location.assign("/admin/"); }
  /** Wechseln nur, wenn nichts mehr ungesichert ist; sonst bliebe es liegen oder ginge an die falsche Website.
   *  Vorher fragt Publisher nach Änderungen, die noch nicht gespeichert sind (schliessen.js). */
  function darfWechseln() {
    if (P.hatUngespeichertes()) { B.toast(t("wk.ungespeichert"), null, true); return false; }
    return true;
  }
  function oeffnen(w) {
    if (w.offen || S.laeuft) return;
    P.schluss.fragen().then(function (ja) { if (ja && !S.laeuft && darfWechseln()) wechseln(w); });
  }
  function wechseln(w) {
    S.laeuft = "oeffnen:" + w.kennung; P.planen();
    Verbindung.werkstatt("werkstatt_website_oeffnen", { kennung: w.kennung }).then(neuLaden, function (f) { S.laeuft = null; P.planen(); fehlerToast(f); });
  }

  // Kehrt die Person ins Fenster zurück, prüft die Oberfläche, ob inzwischen eine andere Website offen ist.
  var zuletztGeprueft = 0;
  function nachsehen() {
    var w = stand();
    if (!w || !w.offen || S.anders || document.visibilityState === "hidden" || Date.now() - zuletztGeprueft < 2000) return;
    zuletztGeprueft = Date.now();
    Verbindung.werkstatt("werkstatt_stand", {}).then(function (neu) {
      if (neu && neu.offen !== w.offen) P.andereWebsite();
      else if (neu && neu.dokumenteWartend) P.dokumente.abholen();
    }, function () {});
  }
  window.addEventListener("focus", nachsehen);
  document.addEventListener("visibilitychange", nachsehen);
  P.andereWebsite = function () { if (!S.anders) { S.anders = true; P.planen(); } };

  // ------------------------------------------------------------ Formular einer Website
  function neueAngaben() { var w = stand() || {}; return { name: "", adresse: "", sprache: null, theme: w.standardTheme || null, fehler: null, feld: null }; }
  /** Die Angaben, wie der Kern sie erwartet (leere weglassen). */
  function angaben(f) {
    var a = { name: f.name.trim(), sprache: f.sprache || P.sprache() };
    if (f.adresse.trim()) a.adresse = f.adresse.trim();
    if (f.theme) a.theme = f.theme;
    return a;
  }
  function fehlerAn(f, fehler) {
    var feld = fehler && fehler.details && fehler.details.feld;
    f.fehler = B.fehlerText(fehler);
    f.feld = ["name", "adresse", "sprache", "theme"].indexOf(feld) >= 0 ? feld : null;
    if (f.feld) B.fokus(f.praefix + "-" + f.feld);
  }
  /** Name, Adresse, Sprache und Theme einer neuen Website; `p` ist die Vorsilbe der Kennungen (wk-neu). */
  function formular(f, p, aus) {
    var w = stand() || {}, themes = Array.isArray(w.themes) ? w.themes : [];
    f.praefix = p;
    function fehler(feld) { return f.feld === feld && f.fehler ? h("span", { class: "wk-fehler", id: p + "-" + feld + "-fehler", role: "alert" }, icon("warning-circle"), f.fehler) : null; }
    function zuruecksetzen(feld) { if (f.feld === feld) { f.feld = null; f.fehler = null; P.planen(); } }
    function attr(feld) { return f.feld === feld ? { "aria-invalid": "true", "aria-describedby": p + "-" + feld + "-fehler" } : { "aria-describedby": p + "-" + feld + "-hilfe" }; }
    return h("div", { class: "wk-form" },
      h("div", { class: "pb-feld wk-feld" },
        h("label", { class: "wk-label", "for": p + "-name" }, t("wk.name")),
        h("input", Object.assign({ class: "input", id: p + "-name", "data-k": p + "-name", type: "text", value: f.name, autocomplete: "off", spellcheck: "false", required: true, disabled: aus || null,
          placeholder: t("wk.namePh"), "data-autofokus": p + "-name",
          onInput: function (e) { var vorher = !!f.name.trim(); f.name = e.target.value; zuruecksetzen("name"); if (vorher !== !!f.name.trim()) P.planen(); } }, f.feld === "name" ? attr("name") : {})),
        fehler("name")),
      h("div", { class: "pb-feld wk-feld" },
        h("label", { class: "wk-label", "for": p + "-adresse" }, t("wk.adresse")),
        h("input", Object.assign({ class: "input", id: p + "-adresse", "data-k": p + "-adresse", type: "url", inputmode: "url", value: f.adresse, autocomplete: "off", spellcheck: "false", disabled: aus || null,
          placeholder: t("wk.adressePh"), onInput: function (e) { f.adresse = e.target.value; zuruecksetzen("adresse"); } }, attr("adresse"))),
        fehler("adresse") || h("span", { class: "wk-hilfe", id: p + "-adresse-hilfe" }, t("wk.adresseText"))),
      h("div", { class: "pb-feld wk-feld", role: "group", "aria-labelledby": p + "-sprache-titel" },
        h("span", { class: "wk-label", id: p + "-sprache-titel" }, t("wk.sprache")),
        P.einst.wahl(t("wk.sprache"), SPRACHEN.map(function (s) { return [s[0], s[1], s[0]]; }), f.sprache || P.sprache(), function (s) { f.sprache = s; zuruecksetzen("sprache"); P.planen(); }, null, aus),
        fehler("sprache")),
      themes.length ? h("div", { class: "pb-feld wk-feld" },
        h("label", { class: "wk-label", "for": p + "-theme" }, t("wk.theme")),
        h("select", Object.assign({ class: "input", id: p + "-theme", "data-k": p + "-theme", disabled: aus || null, onChange: function (e) { f.theme = e.target.value; zuruecksetzen("theme"); } }, attr("theme")),
          themes.map(function (x) { return h("option", { value: x.kennung, selected: x.kennung === (f.theme || w.standardTheme) || null }, x.name || x.kennung); })),
        fehler("theme") || h("span", { class: "wk-hilfe", id: p + "-theme-hilfe" }, t("wk.themeText"))) : null,
      f.fehler && !f.feld ? h("p", { class: "wk-fehler", role: "alert" }, icon("warning-circle"), f.fehler) : null);
  }

  // ------------------------------------------------------------ Wiederherstellungsschlüssel
  /** Für Papier und Auge: der feste Anfang „AGE-SECRET-KEY-1“ am Stück, der Rest in Gruppen zu fünf
   *  Zeichen; kopiert wird er ohne Leerzeichen. */
  function gruppiert(k) {
    var s = String(k || ""), m = /^(AGE-SECRET-KEY-1)(.+)$/.exec(s);
    function fuenfer(x) { return x.replace(/(.{5})(?=.)/g, "$1 "); }
    return m ? m[1] + " " + fuenfer(m[2]) : fuenfer(s);
  }
  /** Das Druckblatt liegt außerhalb von #app (die Oberfläche baut #app ständig neu), nur solange ein
   *  Schlüssel zu sehen ist. Beim Drucken blendet seiten-werkstatt.css alles andere aus. */
  var blatt = null, blattStand = "";
  function druckblattSetzen(g) {
    var neu = g ? [g.wiederherstellungsschluessel, P.sprache()].join("|") : "";
    if (neu === blattStand) return;
    blattStand = neu;
    if (blatt) { blatt.remove(); blatt = null; }
    document.body.classList.toggle("wk-druck-bereit", !!g);
    if (!g) return;
    var w = stand() || {};
    blatt = h("section", { class: "wk-druckblatt", "aria-hidden": "true" },
      h("div", { class: "wk-druck-kopf" }, B.logo(28), h("span", null, "Publisher")),
      h("h1", null, t("wk.druckTitel")),
      h("p", { class: "wk-druck-schluessel" }, gruppiert(g.wiederherstellungsschluessel)),
      h("p", { class: "wk-druck-klein" }, t("wk.druckGruppen")),
      h("dl", null,
        g.schluessel ? [h("dt", null, t("wk.druckFp")), h("dd", null, g.schluessel)] : null,
        h("dt", null, t("wk.druckErzeugt")), h("dd", null, P.zeit(g.zeit)),
        w.ordner ? [h("dt", null, t("wk.druckOrdner")), h("dd", null, w.ordner)] : null),
      h("p", null, t("wk.druckHinweis")));
    document.body.appendChild(blatt);
  }
  function drucken() { Verbindung.drucken().catch(function () { fehlerToast(null); }); }
  /* Unter Windows legt der Kern den Schlüssel selbst in die Zwischenablage, ohne Verlauf und ohne
   * Cloud, und leert sie nach einer Minute wieder, auch wenn das Fenster nicht vorn ist
   * (werkstatt_schluessel_kopieren, Stand → ablageOhneVerlauf, docs/SICHERHEIT.md 10). Sonst (macOS,
   * Linux, Prüfserver) kopiert die Oberfläche wie bisher und leert die Zwischenablage selbst
   * (B.kopieren), und zwar gleich im Klick: Nach einer Rückfrage beim Kern zählte WebKit ihn nicht
   * mehr. Fehlt der Stand, fragt sie zuerst den Kern und kopiert nur nach `nicht_verfuegbar` selbst
   * (WebView2 lässt das auch danach zu). Sagt der Stand, dass die Hülle es kann, und scheitert es
   * trotzdem, kopiert sie nie selbst: Sonst käme der Schlüssel doch in den Verlauf. */
  function schluesselKopieren(text) {
    var w = stand();
    if (w && !w.ablageOhneVerlauf) { B.kopieren(text, null, true); return; }
    Verbindung.werkstatt("werkstatt_schluessel_kopieren", { schluessel: text }).then(function () { B.toast(t("wk.kopiertOhneVerlauf")); }, function (f) {
      if (!w && f && f.code === "nicht_verfuegbar") B.kopieren(text, null, true);
      else fehlerToast(f);
    });
  }
  /** Der Schlüssel mit Kopieren, Drucken und der Frage, ob er aufbewahrt ist. `k`: Vorsilbe der Kennungen. */
  function schluesselTeil(g, k) {
    return [
      h("code", { class: "wk-geheimnis", "data-k": k + "-wert", translate: "no", spellcheck: "false" }, g.wiederherstellungsschluessel),
      h("div", { class: "wk-schluessel-zeile" },
        g.schluessel ? h("span", { class: "wk-fp" }, icon("fingerprint"), t("wk.fingerabdruck", { f: g.schluessel })) : null,
        h("span", { class: "wk-knoepfe" },
          // Der Fokus beginnt bei „Kopieren“: Ein schneller Druck auf die Eingabetaste schließt nichts.
          h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": k + "-kopieren", "data-autofokus": k + "-kopieren", onClick: function () { schluesselKopieren(g.wiederherstellungsschluessel); } }, icon("copy"), t("wk.kopieren")),
          h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": k + "-drucken", onClick: drucken }, icon("printer"), t("wk.drucken")))),
      h("p", { class: "wk-hilfe" }, t("wk.schluesselWo")),
      h("label", { class: "wk-notiert", "data-k": k + "-notiert-zeile" },
        h("input", { type: "checkbox", "data-k": k + "-notiert", checked: S.notiert, onChange: function (e) { S.notiert = e.target.checked; P.planen(); } }),
        h("span", null, t("wk.notiert"))),
      h("p", { class: "wk-hilfe" }, t("wk.verloren"))
    ];
  }
  // Solange ein Schlüssel zu sehen ist und nicht bestätigt, fragt Neuladen oder Schließen nach.
  P.ungespeichert("werkstatt-schluessel", function () { return !!S.geheim && !S.notiert; });
  function schluesselFertig() {
    if (!S.notiert) { B.toast(t("wk.erstNotieren"), null, true); return; }
    var g = S.geheim;
    S.geheim = null; S.notiert = false;
    druckblattSetzen(null);
    if (!g || !g.neu) { zurApp(); return; }
    // Zurück zu „Neuen Schlüssel erzeugen …“; kam der Auftrag aus dem Hinweis, erscheint der Knopf erst
    // mit der neu geladenen Liste (P.fokusZurueck wartet darauf).
    P.fokusZurueck("wk-erneuern");
    P.planen();
  }

  /** Neuer Schlüssel für die ganze Werkstatt (Einstellungen › Sicherung und Schlüssel). */
  var nachErneuern = null;
  function schluesselErneuern(danach) { if (!S.laeuft) { S.erneuern = true; nachErneuern = danach || null; P.planen(); } }
  function erneuernBestaetigt() {
    S.laeuft = "erneuern"; P.planen();
    Verbindung.werkstatt("werkstatt_schluessel_erneuern", {}).then(function (r) {
      S.laeuft = null; S.erneuern = false; S.notiert = false;
      S.geheim = { wiederherstellungsschluessel: r.wiederherstellungsschluessel, schluessel: r.schluessel, zeit: new Date().toISOString(), neu: true, uebernommen: r.uebernommen !== false };
      P.planen();
      standNeu().then(null, function () {});
      if (nachErneuern) { try { nachErneuern(); } catch (e) { console.error(e); } }
    }, function (f) { S.laeuft = null; P.planen(); fehlerToast(f); });
  }

  // ------------------------------------------------------------ Einrichtung
  /* Schritt 1, die Grundeinrichtung: Name (freiwillig), Anrede (nicht auf Englisch), der Ort der Daten
   * und die Zustimmung zu den Nutzungsbedingungen. Eine Website legt der Kern dabei still an (der Name
   * der Person oder „Meine Website“), denn alles Weitere liegt in einer Website; Adresse, Theme und
   * Webspace stellt man danach in der App ein. Schritt 2 zeigt den Wiederherstellungsschlüssel, danach
   * öffnet sich die Schreibwerkstatt. Ist die Werkstatt schon eingerichtet und fehlt nur die Zustimmung
   * (ältere Fassung, geänderte Texte), zeigt Schritt 1 nur das und führt danach gleich in die App. */
  var FELDER_GRUND = ["name", "anrede", "datenordner", "zustimmung"];
  function neueGrundangaben() {
    var w = stand() || {};
    // Eine schon gegebene Zustimmung (etwa vor einer Wiederherstellung) steht angehakt da.
    return { name: w.name || "", anrede: P.zustand.anrede === "sie" ? "sie" : "du", datenordner: w.datenordner || "", zustimmung: !!w.zugestimmt, fehler: null, feld: null };
  }
  function grundFehler(f, fehler) {
    var feld = fehler && fehler.details && fehler.details.feld;
    f.fehler = B.fehlerText(fehler);
    f.feld = FELDER_GRUND.indexOf(feld) >= 0 ? feld : null;
    if (f.feld && f.feld !== "anrede") B.fokus("wk-ein-" + f.feld);
  }
  /** Die Angaben für werkstatt_einrichten und werkstatt_grundeinrichtung. */
  function grundAngaben(f) {
    var w = stand() || {}, a = { sprache: P.sprache(), name: f.name.trim(), anrede: f.anrede, zustimmung: true };
    if (w.datenordnerWaehlbar && f.datenordner.trim()) a.datenordner = f.datenordner.trim();
    return a;
  }
  /** Ohne Zustimmung geht es nicht weiter; die Meldung steht am Kästchen. */
  function zugestimmt(f) {
    if (f.zustimmung) return true;
    grundFehler(f, { details: { feld: "zustimmung" }, text: t("wk.zustimmungFehlt") });
    P.planen();
    return false;
  }
  /** Nach der Einrichtung in die App, zuerst in die Schreibwerkstatt. */
  function zurApp() { location.assign(P.adresse("texte")); }
  function einrichten() {
    var w = stand() || {}, f = S.form;
    if (S.laeuft || !zugestimmt(f)) return;
    S.laeuft = "einrichten"; f.fehler = null; f.feld = null; P.planen();
    function fehlgeschlagen(fehler) { S.laeuft = null; grundFehler(f, fehler); P.planen(); }
    if (w.eingerichtet) {
      Verbindung.werkstatt("werkstatt_grundeinrichtung", grundAngaben(f)).then(zurApp, fehlgeschlagen);
      return;
    }
    Verbindung.werkstatt("werkstatt_einrichten", grundAngaben(f)).then(function (r) {
      S.laeuft = null;
      // Im gewählten Ordner lagen schon Websites mit ihrem Schlüssel (neu installiert): kein neuer Schlüssel.
      if (r && r.uebernommen) { zurApp(); return; }
      S.notiert = false;
      S.geheim = { wiederherstellungsschluessel: r.wiederherstellungsschluessel, schluessel: r.schluessel, zeit: new Date().toISOString(), neu: false };
      w.eingerichtet = true;
      P.planen();
      B.fokus("wk-ein-schluessel-kopieren");
    }, fehlgeschlagen);
  }
  /** Statt neu anzufangen: eine Website aus einer Sicherung. Vorher gelten Zustimmung, Name, Anrede und
   *  Ort der Daten (werkstatt_grundeinrichtung); lagen im gewählten Ordner schon Websites mit ihrem
   *  Schlüssel, ist nichts wiederherzustellen. */
  function wiederMitGrund() {
    var f = S.form;
    if (S.laeuft || !zugestimmt(f)) return;
    S.laeuft = "grund"; f.fehler = null; f.feld = null; P.planen();
    Verbindung.werkstatt("werkstatt_grundeinrichtung", grundAngaben(f)).then(function (w) {
      S.laeuft = null;
      P.werkstattUebernehmen(w);
      if (w && w.eingerichtet && w.offen) { zurApp(); return; }
      woher("wk-ein-wieder");
    }, function (fehler) { S.laeuft = null; grundFehler(f, fehler); P.planen(); });
  }
  function datenordnerWaehlen() {
    var f = S.form;
    if (!f || S.laeuft) return;
    S.laeuft = "waehlen"; P.planen();
    Verbindung.werkstatt("werkstatt_waehlen", { art: "datenordner" }).then(function (r) {
      S.laeuft = null;
      if (r && r.pfad) { f.datenordner = r.pfad; if (f.feld === "datenordner") { f.feld = null; f.fehler = null; } }
      P.planen();
      B.fokus("wk-ein-datenordner-waehlen");
    }, function (fehler) {
      S.laeuft = null; P.planen();
      // Ohne Programmfenster bleibt das Feld; der Knopf verschwindet mit dem neuen Stand.
      if (fehler && fehler.code === "nicht_verfuegbar") { fehlerToast(fehler); B.fokus("wk-ein-datenordner"); standNeu().then(null, function () {}); }
      else fehlerToast(fehler);
    });
  }
  /** Die Sprache von Publisher: vor der Einrichtung nur hier (sie geht mit werkstatt_einrichten an den
   *  Kern), danach gleich in die Werkstatt. */
  function spracheWaehlen(code) {
    var w = stand();
    P.setze({ sprache: code });
    P.merken("publisher.sprache", code);
    if (w && w.eingerichtet) Verbindung.werkstatt("werkstatt_sprache_setzen", { sprache: code }).then(function (neu) {
      P.werkstattUebernehmen(neu);
      // Fehlt nur die Zustimmung, gilt die in Schritt 1 gewählte Anrede, bis sie gespeichert ist.
      if (S.form && neu && !neu.zugestimmt) P.setze({ anrede: S.form.anrede });
    }, fehlerToast);
  }
  /** Oben rechts: die Sprache von Publisher als Menü, auf jedem Schritt und in der Liste. */
  function sprachMenue() {
    var id = "wk-sprache-menue", jetzt = SPRACHEN.filter(function (s) { return s[0] === P.sprache(); })[0] || SPRACHEN[0];
    return h("div", { class: "wk-sprache" }, B.menue({ id: id, name: t("wk.oberflaeche"), breite: "200px",
      eintraege: SPRACHEN.map(function (s) {
        return { k: "wk-sprache-" + s[0], icon: "translate", text: h("span", { lang: s[0] }, s[1]), rechts: s[0] === jetzt[0] ? icon("check") : null,
          onClick: function () { if (s[0] !== P.sprache()) spracheWaehlen(s[0]); B.fokus("wk-sprache"); } };
      }),
      knopf: h("button", { class: "btn btn-ghost pb-umrandet wk-sprache-knopf", type: "button", "data-k": "wk-sprache", "aria-haspopup": "menu", "aria-expanded": String(B.istOffen(id)),
        "aria-label": t("wk.oberflaeche") + ": " + jetzt[1], disabled: !!S.laeuft || null, onClick: B.umschalten(id) },
        icon("globe-simple"), h("span", { lang: jetzt[0] }, jetzt[1]), icon("caret-down")) }));
  }
  /** „Schritt n von m · Name“ und der Fortschritt darunter. */
  function schrittKopf(n, m, name) {
    return [
      h("p", { class: "wk-schritt", "data-k": "wk-schritt" }, t("wk.schritt", { n: n, m: m }), " · ", name),
      h("div", { class: "wk-fortschritt", role: "progressbar", "data-n": String(n), "data-m": String(m), "aria-label": t("wk.schritt", { n: n, m: m }),
        "aria-valuemin": "0", "aria-valuemax": String(m), "aria-valuenow": String(n) }, h("span"))
    ];
  }
  function infoKasten() {
    var punkte = [["pencil-simple", "wk.info1Titel", "wk.info1"], ["globe-simple", "wk.info2Titel", "wk.info2"], ["shield-check", "wk.info3Titel", "wk.info3"]];
    return h("div", { class: "wk-info", "data-k": "wk-info" },
      h("p", { class: "wk-info-titel" }, t("wk.infoTitel")),
      h("ul", null, punkte.map(function (x) { return h("li", null, icon(x[0]), h("span", null, h("b", null, t(x[1])), h("span", null, t(x[2])))); })));
  }
  /** Ein Satz mit Platzhaltern wie {nb}, an deren Stelle Knoten stehen. */
  function mitKnoten(satz, teile) {
    return String(satz).split(/(\{\w+\})/).map(function (s) { var m = /^\{(\w+)\}$/.exec(s); return m && teile[m[1]] ? teile[m[1]] : s; });
  }
  /** Öffnet einen der beiden Texte im Fenster; ein Klick darauf hakt das Kästchen nicht an. */
  function rechtKnopf(art, k) {
    return h("button", { class: "wk-link", type: "button", "data-k": k, "aria-haspopup": "dialog",
      onClick: function (e) { e.preventDefault(); e.stopPropagation(); S.rechtstext = { art: art, zurueck: k }; P.planen(); } },
      t(art === "nutzungsbedingungen" ? "wk.nbLink" : "wk.dhLink"));
  }
  function grundFelder(f, w, aus) {
    function fehler(feld) { return f.feld === feld && f.fehler ? h("span", { class: "wk-fehler", id: "wk-ein-" + feld + "-fehler", role: "alert" }, icon("warning-circle"), f.fehler) : null; }
    function zurueck(feld) { if (f.feld === feld) { f.feld = null; f.fehler = null; P.planen(); } }
    function beschrieben(feld) { return f.feld === feld && f.fehler ? { "aria-invalid": "true", "aria-describedby": "wk-ein-" + feld + "-fehler" } : { "aria-describedby": "wk-ein-" + feld + "-hilfe" }; }
    var waehlbar = !!w.datenordnerWaehlbar;
    return h("div", { class: "wk-form" },
      h("div", { class: "pb-feld wk-feld" },
        h("label", { class: "wk-label", "for": "wk-ein-name" }, t("wk.person"), h("span", { class: "wk-frei" }, " (" + t("wk.frei") + ")")),
        h("input", Object.assign({ class: "input", id: "wk-ein-name", "data-k": "wk-ein-name", type: "text", value: f.name, maxlength: "80", autocomplete: "off", spellcheck: "false", disabled: aus || null,
          placeholder: t("wk.personPh"), "data-autofokus": "wk-ein-name", onInput: function (e) { f.name = e.target.value; zurueck("name"); } }, beschrieben("name"))),
        fehler("name") || h("span", { class: "wk-hilfe", id: "wk-ein-name-hilfe" }, t("wk.personHilfe"))),
      // Du oder Sie (tu/vous, tú/usted); das Englische kennt den Unterschied nicht.
      P.sprache() !== "en" ? h("div", { class: "pb-feld wk-feld", role: "group", "aria-labelledby": "wk-ein-anrede-titel" },
        h("span", { class: "wk-label", id: "wk-ein-anrede-titel" }, t("wk.anrede")),
        h("div", { class: "wk-anrede", "data-k": "wk-ein-anrede" }, P.einst.wahl(t("wk.anrede"), [["du", t("wk.anredeDu")], ["sie", t("wk.anredeSie")]], f.anrede,
          function (a) { f.anrede = a; zurueck("anrede"); P.merken("publisher.anrede", a); P.setze({ anrede: a }); }, null, aus)),
        fehler("anrede")) : null,
      h("div", { class: "pb-feld wk-feld" },
        h("label", { class: "wk-label", "for": "wk-ein-datenordner" }, t("wk.datenordner")),
        h("div", { class: "wk-pfad" },
          h("input", Object.assign({ class: "input", id: "wk-ein-datenordner", "data-k": "wk-ein-datenordner", type: "text", value: f.datenordner, maxlength: "4096", autocomplete: "off", spellcheck: "false",
            readonly: waehlbar ? null : true, disabled: aus || null, onInput: function (e) { f.datenordner = e.target.value; zurueck("datenordner"); } }, beschrieben("datenordner"))),
          waehlbar && w.dialog ? h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "wk-ein-datenordner-waehlen", disabled: aus || null, onClick: datenordnerWaehlen },
            S.laeuft === "waehlen" ? icon("circle-notch") : icon("folder-open"), t("wk.datenordnerWaehlen")) : null),
        fehler("datenordner") || h("span", { class: "wk-hilfe", id: "wk-ein-datenordner-hilfe" }, t(waehlbar ? "wk.datenordnerHilfe" : "wk.datenordnerFest"), waehlbar ? " " + t("wk.datenordnerNicht") : null),
        w.datenordnerErreichbar === false ? B.hinweis({ art: "warnung", icon: "warning", text: t("wk.datenordnerFehlt", { o: w.datenordner }), k: "wk-datenordner-fehlt" }) : null),
      h("div", { class: "pb-feld wk-feld", role: "group", "aria-labelledby": "wk-ein-recht-titel" },
        h("span", { class: "wk-label", id: "wk-ein-recht-titel" }, t("wk.rechtliches")),
        h("label", { class: "wk-notiert wk-zustimmung", "data-k": "wk-ein-zustimmung-zeile", "data-fehler": f.feld === "zustimmung" ? "1" : null },
          h("input", Object.assign({ type: "checkbox", id: "wk-ein-zustimmung", "data-k": "wk-ein-zustimmung", checked: f.zustimmung, disabled: aus || null,
            onChange: function (e) { f.zustimmung = e.target.checked; zurueck("zustimmung"); P.planen(); } }, f.feld === "zustimmung" ? { "aria-invalid": "true", "aria-describedby": "wk-ein-zustimmung-fehler" } : {})),
          h("span", null, mitKnoten(t("wk.zustimmung"), { nb: rechtKnopf("nutzungsbedingungen", "wk-ein-nb"), dh: rechtKnopf("datenschutzhinweise", "wk-ein-dh") }))),
        fehler("zustimmung")));
  }
  /** „Aus einer Sicherung wiederherstellen …“: der Knopf zum Assistenten (Einrichtung, Neue Website). */
  function wiederKnopf(k, aus, onClick) {
    return h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": k, "aria-haspopup": "dialog", disabled: aus || null, onClick: onClick },
      S.laeuft === "grund" ? icon("circle-notch") : icon("clock-counter-clockwise"), t("wk.wiederherstellen"));
  }
  function einrichtung(w) {
    if (!S.form) S.form = neueGrundangaben();
    var f = S.form, laeuft = S.laeuft === "einrichten", aus = !!S.laeuft, nurZustimmung = !!w.eingerichtet;
    return h("form", { class: "wk-karte", "data-k": "wk-einrichtung", "data-schritt": "1", "data-still": karteStill("einrichtung"), novalidate: true, "aria-labelledby": "wk-ein-titel",
      onSubmit: function (e) { e.preventDefault(); einrichten(); } },
      nurZustimmung ? h("p", { class: "wk-schritt", "data-k": "wk-schritt" }, t("wk.grundeinrichtung")) : schrittKopf(1, 2, t("wk.grundeinrichtung")),
      h("h1", { class: "wk-titel", id: "wk-ein-titel" }, t("wk.willkommen")),
      h("p", { class: "wk-text" }, t("wk.untertitel")),
      nurZustimmung ? B.hinweis({ icon: "scroll", text: t("wk.zustimmungErneut"), k: "wk-zustimmung-erneut" }) : infoKasten(),
      !nurZustimmung && websites().length ? B.hinweis({ icon: "folder-open", text: t("wk.vorhanden"), k: "wk-vorhanden" }) : null,
      grundFelder(f, w, aus),
      f.fehler && !f.feld ? h("p", { class: "wk-fehler", role: "alert", "data-k": "wk-ein-meldung" }, icon("warning-circle"), f.fehler) : null,
      h("div", { class: "wk-aktionen wk-fuss" },
        nurZustimmung ? null : wiederKnopf("wk-ein-wieder", aus, wiederMitGrund),
        h("button", { class: "btn btn-primary", type: "submit", "data-k": "wk-ein-weiter", disabled: aus || null },
          laeuft ? icon("circle-notch") : null, t(laeuft ? "wk.richtetEin" : nurZustimmung ? "wk.zustimmenWeiter" : "wk.weiterZu2"), laeuft ? null : icon("arrow-right"))));
  }
  /** Schritt 2: der Ordner für Sicherungen auf einem anderen Datenträger (werkstatt_sicherungsordner_setzen,
   *  wie unter Einstellungen › Sicherung und Schlüssel). Wählen geht nur mit dem Dialog des Systems. */
  function sicherungsordnerWaehlen() {
    if (S.laeuft) return;
    S.laeuft = "sicherungsordner"; P.planen();
    Verbindung.werkstatt("werkstatt_waehlen", { art: "ordner" }).then(function (r) {
      return r && r.pfad ? Verbindung.werkstatt("werkstatt_sicherungsordner_setzen", { ordner: r.pfad }).then(P.werkstattUebernehmen) : null;
    }).then(function () { S.laeuft = null; P.planen(); B.fokus("wk-ein-sicherung-waehlen"); }, function (f) { S.laeuft = null; P.planen(); fehlerToast(f); });
  }
  function sicherungsordnerFeld(w) {
    var o = w.sicherungsordner || null;
    return h("div", { class: "pb-feld wk-feld", "data-k": "wk-ein-sicherung" },
      h("span", { class: "wk-label" }, t("wk.einSicherung")),
      h("span", { class: "wk-hilfe" }, t("wk.einSicherungText"), " ", t("wk.einSicherungSpaeter")),
      o ? h("span", { class: "wk-ordner-steuerung" }, icon("check-circle"), h("code", { class: "wk-ordner", "data-k": "wk-ein-sicherungsordner" }, o)) : null,
      w.dialog ? h("span", { class: "wk-knoepfe" }, h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "wk-ein-sicherung-waehlen", disabled: !!S.laeuft || null,
        onClick: sicherungsordnerWaehlen }, S.laeuft === "sicherungsordner" ? icon("circle-notch") : icon("folder-open"), t(o ? "wk.einSicherungAnders" : "wk.einSicherungWaehlen"))) : null);
  }
  function schluesselSchritt() {
    var g = S.geheim;
    return h("section", { class: "wk-karte", "data-k": "wk-schluessel", "data-schritt": "2", "data-still": karteStill("schluessel"), "aria-labelledby": "wk-schl-titel" },
      schrittKopf(2, 2, t("wk.sicherheit")),
      h("h1", { class: "wk-titel", id: "wk-schl-titel" }, icon("key"), h("span", null, t("wk.schluesselTitel"))),
      h("p", { class: "wk-text" }, t("wk.schluesselText")),
      schluesselTeil(g, "wk-ein-schluessel"),
      sicherungsordnerFeld(stand() || {}),
      h("div", { class: "wk-aktionen" },
        h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-ein-fertig", "aria-disabled": S.notiert ? null : "true", onClick: schluesselFertig }, t("wk.losGehts"), icon("arrow-right"))));
  }
  /** Nutzungsbedingungen oder Datenschutzhinweise im Fenster (seiten/nutzungsbedingungen.js). */
  function rechtstextFenster() {
    var r = S.rechtstext;
    function zu() { S.rechtstext = null; P.planen(); B.fokus(r.zurueck); }
    return B.fenster({ k: "wk-rechtstext-fenster", titel: P.rechtstexte ? P.rechtstexte.titel(r.art) : "", icon: "scroll", breite: "760px", onSchliessen: zu,
      inhalt: P.rechtstexte ? P.rechtstexte.inhalt(r.art) : null,
      fuss: [h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-rechtstext-fertig", "data-autofokus": "wk-rechtstext-fertig", onClick: zu }, t("wk.fertig"))] });
  }

  // ------------------------------------------------------------ Liste der Websites
  function zeile(w, o) {
    var laeuft = S.laeuft === "oeffnen:" + w.kennung;
    var unter = w.fehler ? t("wk.defekt", { f: w.fehler }) : [hostVon(w.adresse) || t("wk.ohneAdresse"), w.sprache ? w.sprache.toUpperCase() : null].filter(Boolean).join(" · ");
    var aktionen = [];
    if (!w.offen && !w.fehler) aktionen.push(h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "wk-oeffnen-" + w.kennung, disabled: !!S.laeuft || null,
      "aria-label": t("wk.oeffnen") + ": " + nameVon(w), onClick: function () { oeffnen(w); } }, laeuft ? icon("circle-notch") : null, t(laeuft ? "wk.oeffnet" : "wk.oeffnen")));
    if (!w.offen && o.entfernen) aktionen.push(B.zeilenMenue({ id: "wk-" + w.kennung, k: "wk-mehr-" + w.kennung, name: t("wk.mehr", { n: nameVon(w) }),
      eintraege: [{ icon: "folder-minus", text: t("wk.entfernen"), gefahr: true, k: "wk-entfernen-" + w.kennung, onClick: function () { S.entfernen = { kennung: w.kennung, name: nameVon(w) }; P.planen(); } }] }));
    return h("li", { class: "wk-website", "data-kennung": w.kennung, "data-offen": w.offen ? "1" : null, "data-fehler": w.fehler ? "1" : null, "data-k": "wk-website-" + w.kennung },
      h("span", { class: "wk-website-symbol", "aria-hidden": "true" }, icon(w.fehler ? "warning" : "globe-simple")),
      h("span", { class: "wk-website-text" },
        h("span", { class: "wk-website-name" }, nameVon(w), w.offen ? h("span", { class: "wk-marke-offen" }, t("wk.offen")) : null),
        h("span", { class: "wk-website-unter" }, unter)),
      aktionen.length ? h("span", { class: "wk-website-aktionen" }, aktionen) : null);
  }
  function liste(o) {
    var l = websites();
    return l.length ? h("ul", { class: "wk-websites", "data-k": "wk-websites", "aria-label": t("wk.websitesTitel") }, l.map(function (w) { return zeile(w, o); })) : null;
  }
  function websiteListe(w) {
    var l = websites();
    return h("section", { class: "wk-karte", "data-k": "wk-liste", "data-still": karteStill("liste"), "aria-labelledby": "wk-liste-titel" },
      h("h1", { class: "wk-titel", id: "wk-liste-titel" }, t("wk.websitesTitel")),
      w.datenordnerErreichbar === false ? B.hinweis({ art: "warnung", icon: "warning", text: t("wk.datenordnerFehlt", { o: w.datenordner }), k: "wk-datenordner-fehlt" }) : null,
      l.length ? [h("p", { class: "wk-text" }, t("wk.websitesText")), liste({ entfernen: true })]
        : B.leer({ icon: "globe-simple", titel: t("wk.keineWebsite"), text: t("wk.keineWebsiteText"), k: "wk-leer" }),
      h("div", { class: "wk-aktionen" },
        h("button", { class: "btn " + (l.length ? "btn-ghost pb-umrandet" : "btn-primary"), type: "button", "data-k": "wk-neu", onClick: neueWebsite }, icon("plus"), t("wk.neu"))));
  }

  // ------------------------------------------------------------ Fenster
  /** Öffnet das Fenster „Neue Website“; `zurueck` ist die Kennung des Auslösers, der danach den Fokus bekommt. */
  function neueWebsite(zurueck) { if (!S.laeuft) { S.neu = neueAngaben(); S.neuZurueck = typeof zurueck === "string" ? zurueck : "wk-neu"; P.planen(); } }
  function anlegen() {
    var f = S.neu;
    if (!f || S.laeuft) return;
    if (!f.name.trim()) { fehlerAn(f, { details: { feld: "name" }, text: t("wk.nameFehlt") }); P.planen(); return; }
    if (!darfWechseln()) return;
    S.laeuft = "anlegen"; f.fehler = null; f.feld = null; P.planen();
    Verbindung.werkstatt("werkstatt_website_anlegen", Object.assign({ seiten: false }, angaben(f))).then(neuLaden, function (fehler) { S.laeuft = null; fehlerAn(f, fehler); P.planen(); });
  }
  function neuFenster() {
    var f = S.neu, laeuft = S.laeuft === "anlegen";
    function zu() { if (!laeuft) { S.neu = null; P.planen(); B.fokus(S.neuZurueck || "wk-neu"); } }
    return B.fenster({ k: "wk-neu-fenster", titel: t("wk.neu"), icon: "plus", breite: "560px", beschreibung: t("wk.neuText"), onSchliessen: zu,
      inhalt: h("form", { novalidate: true, onSubmit: function (e) { e.preventDefault(); anlegen(); } }, formular(f, "wk-neu", laeuft), h("button", { type: "submit", hidden: true, tabindex: "-1" })),
      // „Abbrechen“ ist der Knopf „Schließen“ des Fensters (B.fenster).
      fuss: [wiederKnopf("wk-neu-wieder", laeuft, function () { woher(S.neuZurueck || "wk-neu"); }),
        h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-neu-anlegen", "data-art": "erfolg", disabled: laeuft || !f.name.trim() || null, onClick: anlegen },
          laeuft ? icon("circle-notch") : null, t(laeuft ? "wk.legtAn" : "wk.anlegen"))] });
  }
  function entfernen() {
    var e = S.entfernen;
    if (!e || S.laeuft) return;
    S.laeuft = "entfernen"; P.planen();
    Verbindung.werkstatt("werkstatt_website_entfernen", { kennung: e.kennung }).then(function (r) {
      S.laeuft = null; S.entfernen = null;
      P.vergessen(e.kennung);
      S.entfernt = { name: e.name, ordner: r && r.entfernt ? r.entfernt.ordner : "" };
      P.werkstattUebernehmen(r);
    }, function (f) { S.laeuft = null; P.planen(); fehlerToast(f); });
  }
  function entfernenFenster() {
    var e = S.entfernen, laeuft = S.laeuft === "entfernen";
    function zu() { if (!laeuft) { S.entfernen = null; P.planen(); } }
    // Heilbar (der Ordner bleibt): als Warnung, nicht als Gefahr. Der Fokus beginnt beim Schließen-Knopf.
    return B.rueckfrage({ k: "wk-entfernen-fenster", kJa: "wk-entfernen-ja", titel: t("wk.entfernenTitel"), text: t("wk.entfernenText", { n: e.name }), icon: "folder-minus", knopf: t("wk.entfernenKnopf"),
      laeuft: laeuft, onSchliessen: zu, onJa: entfernen });
  }
  function entferntFenster() {
    var e = S.entfernt;
    function zu() { S.entfernt = null; P.planen(); }
    return B.fenster({ k: "wk-entfernt-fenster", titel: t("wk.entferntTitel"), icon: "check-circle", breite: "560px", beschreibung: t("wk.entferntText", { n: e.name }), onSchliessen: zu,
      inhalt: h("code", { class: "wk-ordner", "data-k": "wk-entfernt-ordner" }, e.ordner),
      fuss: [h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "wk-entfernt-kopieren", onClick: function () { B.kopieren(e.ordner); } }, icon("copy"), t("wk.ortKopieren")),
        h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-entfernt-fertig", "data-autofokus": "wk-entfernt-fertig", onClick: zu }, t("wk.fertig"))] });
  }
  function erneuernFenster() {
    var laeuft = S.laeuft === "erneuern";
    function zu() { if (!laeuft) { S.erneuern = false; P.planen(); } }
    return B.rueckfrage({ k: "wk-erneuern-fenster", kJa: "wk-erneuern-ja", titel: t("wk.erneuernFrage"), text: t("wk.erneuernText"), icon: "key", knopf: t(laeuft ? "wk.erzeugt" : "wk.erneuern"),
      laeuft: laeuft, onSchliessen: zu, onJa: erneuernBestaetigt });
  }
  function schluesselFenster() {
    var g = S.geheim;
    // Schließen erst nach der Bestätigung: Danach ist der Schlüssel fort.
    return B.fenster({ k: "wk-schluessel-fenster", titel: t("wk.schluesselNeuTitel"), icon: "key", breite: "600px", beschreibung: t("wk.schluesselText"), onSchliessen: schluesselFertig,
      inhalt: [schluesselTeil(g, "wk-neu-schluessel"), g.uebernommen === false ? B.hinweis({ art: "warnung", icon: "warning", text: t("wk.nichtUebernommen"), k: "wk-nicht-uebernommen" }) : null],
      fuss: [h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-neu-schluessel-fertig", "aria-disabled": S.notiert ? null : "true", onClick: schluesselFertig }, t("wk.fertig"))] });
  }
  function andersFenster() {
    return B.fenster({ k: "wk-anders-fenster", titel: t("wk.anders"), icon: "swap", breite: "520px", beschreibung: t("wk.andersText"),
      // Schließen erlaubt (etwa um Ungesichertes herauszukopieren); die nächste Anfrage meldet es wieder.
      onSchliessen: function () { S.anders = false; zuletztGeprueft = Date.now(); P.planen(); },
      fuss: [h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-anders-laden", "data-autofokus": "wk-anders-laden", onClick: function () { location.assign("/admin/"); } }, icon("arrows-clockwise"), t("wk.neuLaden"))] });
  }
  /** Die Fenster der Werkstatt, das jeweils dringendste zuerst. */
  function ueber() {
    druckblattSetzen(S.geheim);
    if (S.anders) return andersFenster();
    if (S.rechtstext) return rechtstextFenster();
    if (S.geheim && S.geheim.neu) return schluesselFenster();
    if (S.erneuern) return erneuernFenster();
    if (S.entfernt) return entferntFenster();
    if (S.entfernen) return entfernenFenster();
    if (S.woher) return woherFenster();
    if (S.wieder) return wiederFenster();
    if (S.vom) return vomFenster();
    if (S.neu) return neuFenster();
    if (S.hgFrage) return hintergrundFenster();
    if (seitenFrageFaellig()) return seitenFenster();
    return null;
  }

  // ------------------------------------------------------------ Wiederherstellen
  /** Der Assistent „Website wiederherstellen“ (docs/VEREINFACHUNG.md 4.7): zuerst „Woher kommt die
   *  Sicherung?“, dann das Fenster für die Datei oder den Webspace. Mit `dieser` (Einstellungen › Sicherung
   *  und Schlüssel, es gibt eine fertige Sicherung) auch der frühere Stand der offenen Website
   *  (P.einstellungen.zuruecksetzen). `zurueck` bekommt beim Schließen den Fokus. */
  function woher(zurueck, dieser) {
    if (S.laeuft) return;
    S.neu = null; S.woher = { zurueck: typeof zurueck === "string" ? zurueck : null, dieser: !!dieser };
    P.planen();
  }
  function woherFenster() {
    var o = S.woher;
    function zu() { S.woher = null; P.planen(); if (o.zurueck) B.fokus(o.zurueck); }
    function wahl(k, symbol, titel, text, los) {
      return h("li", null, h("button", { class: "wk-woher-wahl", type: "button", "data-k": k, onClick: function () { S.woher = null; los(); P.planen(); } },
        icon(symbol), h("span", null, h("b", null, titel), h("span", null, text))));
    }
    return B.fenster({ k: "wk-woher-fenster", titel: t("wk.woherTitel"), icon: "clock-counter-clockwise", breite: "560px", beschreibung: t("wk.woherText"), onSchliessen: zu,
      inhalt: h("ul", { class: "wk-woher" },
        o.dieser ? wahl("wk-woher-dieser", "clock-counter-clockwise", t("wk.woherDieser"), t("wk.woherDieserText"), function () { P.einstellungen.zuruecksetzen(); }) : null,
        wahl("wk-woher-datei", "file-arrow-up", t("wk.wiederDateiEintrag"), t("wk.woherDateiText"), function () { ausSicherung(o.zurueck); }),
        wahl("wk-woher-vom", "cloud-arrow-down", t("wk.wiederVomEintrag"), t("wk.woherVomText"), function () { vomWebspace(o.zurueck); })) });
  }

  // ------------------------------------------------------------ Aus einer Sicherung
  /* Eine Website aus einer Sicherungsdatei (docs/SICHERUNG.md, „Aus einer Datei“). Der Schlüssel lebt
   * nur in wiederGeheim (nie in S oder P.zustand) und ist nach dem Wiederherstellen, nach einem falschen
   * Schlüssel und mit dem Schließen des Fensters wieder leer. Danach lädt
   * die Oberfläche neu unter /admin/: Die wiederhergestellte Website ist offen. */
  var wiederGeheim = "";
  function ausSicherung(zurueck) {
    if (S.laeuft) return;
    S.neu = null; wiederGeheim = ""; vomVergessen();
    S.wieder = { pfad: "", fehler: null, feld: null, zurueck: typeof zurueck === "string" ? zurueck : null };
    P.planen();
  }
  function wiederWaehlen() {
    var f = S.wieder;
    if (!f || S.laeuft) return;
    S.laeuft = "waehlen"; P.planen();
    Verbindung.werkstatt("werkstatt_waehlen", { art: "sicherung" }).then(function (r) {
      S.laeuft = null;
      if (r && r.pfad) { f.pfad = r.pfad; if (f.feld === "pfad") { f.feld = null; f.fehler = null; } B.fokus("wk-wieder-schluessel"); }
      P.planen();
    }, function (fehler) {
      S.laeuft = null; P.planen();
      // Ohne Programmfenster bleibt das Feld; der Knopf verschwindet mit dem neuen Stand.
      if (fehler && fehler.code === "nicht_verfuegbar") { fehlerToast(fehler); B.fokus("wk-wieder-pfad"); standNeu().then(null, function () {}); }
      else fehlerToast(fehler);
    });
  }
  function wiederherstellen() {
    var f = S.wieder, w = stand() || {};
    if (!f || S.laeuft || !f.pfad.trim() || !wiederGeheim.trim()) return;
    if (w.offen && !darfWechseln()) return;
    var a = { pfad: f.pfad.trim(), schluessel: wiederGeheim, sprache: P.sprache() };
    S.laeuft = "wiederherstellen"; f.fehler = null; f.feld = null; P.planen();
    Verbindung.werkstatt("werkstatt_website_wiederherstellen", a).then(function () { wiederGeheim = ""; neuLaden(); }, function (fehler) {
      S.laeuft = null;
      var feld = fehler && fehler.details && fehler.details.feld;
      f.fehler = B.fehlerText(fehler);
      f.feld = feld === "pfad" || feld === "schluessel" ? feld : null;
      // Ein falscher Schlüssel ist neu einzugeben; scheitert es an etwas anderem (etwa am Pfad),
      // bleibt er im Feld, bis das Fenster schließt.
      if (f.feld === "schluessel") wiederGeheim = "";
      P.planen();
      B.fokus(f.feld === "pfad" ? "wk-wieder-pfad" : "wk-wieder-schluessel");
    });
  }
  function wiederFenster() {
    var f = S.wieder, w = stand() || {}, laeuft = S.laeuft === "wiederherstellen", aus = !!S.laeuft;
    function zu() { if (!S.laeuft) { S.wieder = null; wiederGeheim = ""; P.planen(); if (f.zurueck) B.fokus(f.zurueck); } }
    function fehler(feld) { return f.feld === feld && f.fehler ? h("span", { class: "wk-fehler", id: "wk-wieder-" + feld + "-fehler", role: "alert" }, icon("warning-circle"), f.fehler) : null; }
    function beschrieben(feld) { return f.feld === feld && f.fehler ? { "aria-invalid": "true", "aria-describedby": "wk-wieder-" + feld + "-fehler" } : { "aria-describedby": "wk-wieder-" + feld + "-hilfe" }; }
    return B.fenster({ k: "wk-wieder-fenster", titel: t("wk.wiederTitel"), icon: "clock-counter-clockwise", breite: "600px", beschreibung: t("wk.wiederText"), onSchliessen: zu,
      inhalt: h("form", { class: "wk-form", novalidate: true, autocomplete: "off", onSubmit: function (e) { e.preventDefault(); wiederherstellen(); } },
        w.eingerichtet ? null : B.hinweis({ icon: "key", text: t("wk.wiederEinrichten"), k: "wk-wieder-einrichten" }),
        h("div", { class: "pb-feld wk-feld" },
          h("label", { class: "wk-label", "for": "wk-wieder-pfad" }, t("wk.wiederDatei")),
          h("input", Object.assign({ class: "input", id: "wk-wieder-pfad", "data-k": "wk-wieder-pfad", type: "text", value: f.pfad, autocomplete: "off", spellcheck: "false", maxlength: "4096", disabled: aus || null,
            "data-autofokus": w.dialog ? null : "wk-wieder-pfad",
            onInput: function (e) { var vorher = !!f.pfad.trim(); f.pfad = e.target.value; if (f.feld === "pfad") { f.feld = null; f.fehler = null; P.planen(); } else if (vorher !== !!f.pfad.trim()) P.planen(); } }, beschrieben("pfad"))),
          fehler("pfad") || h("span", { class: "wk-hilfe", id: "wk-wieder-pfad-hilfe" }, t("wk.wiederDateiHilfe")),
          w.dialog ? h("span", { class: "wk-knoepfe" }, h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "wk-wieder-waehlen", "data-autofokus": "wk-wieder-waehlen", disabled: aus || null, onClick: wiederWaehlen },
            icon("folder-open"), t("wk.wiederWaehlen"))) : null),
        h("div", { class: "pb-feld wk-feld" },
          h("label", { class: "wk-label", "for": "wk-wieder-schluessel" }, t("wk.wiederSchluessel")),
          // Kein Vorschlag und kein Merken durch den Browser.
          h("input", Object.assign({ class: "input", id: "wk-wieder-schluessel", "data-k": "wk-wieder-schluessel", type: "password", value: wiederGeheim, autocomplete: "off", autocapitalize: "off", spellcheck: "false", disabled: aus || null,
            onInput: function (e) { var vorher = !!wiederGeheim.trim(); wiederGeheim = e.target.value; if (f.feld === "schluessel") { f.feld = null; f.fehler = null; P.planen(); } else if (vorher !== !!wiederGeheim.trim()) P.planen(); } }, beschrieben("schluessel"))),
          fehler("schluessel") || h("span", { class: "wk-hilfe", id: "wk-wieder-schluessel-hilfe" }, t("wk.wiederSchluesselHilfe"))),
        f.fehler && !f.feld ? h("p", { class: "wk-fehler", role: "alert", "data-k": "wk-wieder-meldung" }, icon("warning-circle"), f.fehler) : null,
        h("button", { type: "submit", hidden: true, tabindex: "-1" })),
      fuss: [h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-wieder-ja", "data-art": "erfolg", disabled: aus || !f.pfad.trim() || !wiederGeheim.trim() || null, onClick: wiederherstellen },
        laeuft ? icon("circle-notch") : null, t(laeuft ? "wk.wiederLaeuft" : "wk.wiederKnopf"))] });
  }

  // ------------------------------------------------------------ Vom Webspace
  /* Eine Website aus einer Notfallsicherung auf dem Webspace (docs/SICHERUNG.md, „Vom Webspace“), mit den
   * Teilen von Website › Webspace (P.webspace.teile): Server und Fingerabdruck, einmal mit dem Passwort
   * anmelden (Publisher trägt seinen Schlüssel ein) oder mit dem selbst eingetragenen Schlüssel. Den Ordner
   * publisher/ sucht Publisher selbst, sonst wählt man den Web-Ordner; dann Notfallsicherung und
   * Wiederherstellungsschlüssel. Der Kern hält den Vorgang (30 Minuten); ist er fort, beginnt das Fenster
   * wieder beim Webspace. Bei ausgeschalteter Website-Funktion lehnt der Kern jeden Schritt ab (409
   * website_aus); das Fenster sagt es dann zuerst und schaltet sie auf Wunsch ein. In der Einrichtung
   * ist sie noch an, dort gibt es das nicht. Passwort und Schlüssel leben nur in vomPasswort und vomGeheim und sind nach dem
   * Abschicken wieder leer. */
  var vomPasswort = "", vomGeheim = "";
  var VOM_SCHRITTE = ["server", "anmeldung", "ordner", "sicherung"];
  var VOM_TITEL = { server: "wk.vomServer", anmeldung: "wk.vomAnmeldung", ordner: "wk.vomOrdner", sicherung: "wk.vomSicherung" };
  function teile() { return P.webspace.teile; }
  function vomTeil() { return { k: "wk-vom", laeuft: S.laeuft, autofokus: true }; }
  function vomVergessen() { S.vom = null; vomPasswort = ""; vomGeheim = ""; }
  function vomWebspace(zurueck) {
    if (S.laeuft) return;
    S.neu = null; S.wieder = null; wiederGeheim = ""; vomVergessen();
    S.vom = { schritt: "server", host: "", port: "22", benutzer: "", gezeigt: null, selbst: false, ssh: null, anmeldung: null, ordner: null, gewaehlt: null, datei: null,
      fehler: null, feld: null, zurueck: typeof zurueck === "string" ? zurueck : null };
    P.planen();
  }
  /** Ein Schritt im Kern. Ist der Vorgang fort (abgelaufen, ersetzt), beginnt das Fenster beim Server. */
  function vomBefehl(name, a) {
    var v = S.vom;
    S.laeuft = "vom:" + name; v.fehler = null; v.feld = null; P.planen();
    return Verbindung.werkstatt(name, a || {}).then(function (r) { S.laeuft = null; P.planen(); return r; }, function (f) {
      S.laeuft = null;
      if (S.vom === v) {
        if (f && (f.code === "kein_vorgang" || f.code === "vorgang_abgelaufen")) {
          v.schritt = "server"; v.gezeigt = null; v.selbst = false; v.ssh = null; v.anmeldung = null; v.ordner = null; v.gewaehlt = null; v.datei = null;
        }
        v.fehler = B.fehlerText(f); v.feld = (f && f.details && f.details.feld) || null;
      }
      P.planen();
      throw f;
    });
  }
  function vomStill() { /* Der Fehler steht im Fenster. */ }
  function vomZu() {
    if (S.laeuft) return;
    var v = S.vom, begonnen = !!(v && (v.gezeigt || v.schritt !== "server"));
    vomVergessen(); P.planen();
    // Der Vorgang im Kern endet mit dem Fenster (er hält Schlüssel oder Passwort).
    if (begonnen) Verbindung.werkstatt("werkstatt_webspace_abbrechen", {}).then(null, function () {});
    if (v && v.zurueck) B.fokus(v.zurueck);
  }
  function vomVerbinden() {
    var v = S.vom, port = parseInt(v.port, 10);
    if (S.laeuft || !v.host.trim() || !v.benutzer.trim()) return;
    v.gezeigt = null;
    vomBefehl("werkstatt_webspace_verbinden", { host: v.host.trim(), port: isNaN(port) ? 22 : port, benutzer: v.benutzer.trim() })
      .then(function (r) { v.gezeigt = r.hostSchluessel; B.fokus("wk-vom-gezeigt"); }, vomStill);
  }
  function vomBestaetigen() {
    var v = S.vom;
    vomBefehl("werkstatt_webspace_host_bestaetigen", { fingerabdruck: v.gezeigt.fingerabdruck }).then(function () { v.schritt = "anmeldung"; }, vomStill);
  }
  /** Den Schlüssel selbst eintragen: Der Kern zeigt den öffentlichen Teil (er entsteht beim ersten Mal). */
  function vomSelbst(an) {
    var v = S.vom;
    v.selbst = an; v.fehler = null; P.planen();
    if (!an || v.ssh) return;
    v.ssh = { status: "laedt" };
    Verbindung.werkstatt("werkstatt_webspace_ssh_schluessel", {}).then(function (r) { v.ssh = { status: "ok", wert: r }; P.planen(); },
      function (f) { v.ssh = { status: "fehler", fehler: f }; P.planen(); });
  }
  function vomAnmelden(art) {
    var v = S.vom, a = { art: art };
    if (S.laeuft || (art === "passwort" && !vomPasswort)) return;
    if (art === "passwort") a.passwort = vomPasswort;
    // Das Passwort bleibt nur bis zum Versuch in der Seite.
    vomPasswort = "";
    vomBefehl("werkstatt_webspace_anmelden", a).then(function (r) {
      v.anmeldung = r.anmeldung; v.selbst = false;
      if (r.schluesselEingetragen) B.toast(t("wsp.eingetragen"));
      else if (r.schluesselFehler) B.toast(r.schluesselFehler, null, true);
      vomOrdnerSetzen(null);
    }, function () { if (art === "passwort") B.fokus("wk-vom-passwort"); });
  }
  function vomOrdnerLaden(pfad) {
    var v = S.vom;
    v.ordner = { status: "laedt" }; P.planen();
    B.juengste("wk-vom-ordner", Verbindung.werkstatt("werkstatt_webspace_ordner", pfad ? { pfad: pfad } : {})).then(function (r) { v.ordner = { status: "ok", wert: r }; P.planen(); },
      function (f) { v.ordner = { status: "fehler", fehler: f }; P.planen(); });
  }
  /** Ohne Pfad sucht Publisher publisher/ in den üblichen Web-Ordnern; findet es keinen, wählt man selbst. */
  function vomOrdnerSetzen(pfad) {
    var v = S.vom;
    vomBefehl("werkstatt_webspace_ordner_setzen", pfad ? { webOrdner: pfad } : {}).then(function (r) {
      v.gewaehlt = r; v.datei = r.sicherungen && r.sicherungen.length ? r.sicherungen[0].datei : null; v.schritt = "sicherung";
      if (v.datei && !r.vorhanden) B.fokus("wk-vom-schluessel");
    }, function (f) { if (!pfad && f && f.code === "kein_publisher") vomAnderer(); });
  }
  /** Den Web-Ordner selbst wählen, ab dem bisher gewählten. */
  function vomAnderer() {
    var v = S.vom, ab = v.gewaehlt ? v.gewaehlt.webOrdner : null;
    v.schritt = "ordner"; v.gewaehlt = null; v.datei = null; vomGeheim = "";
    vomOrdnerLaden(ab);
  }
  function vomWiederherstellen() {
    var v = S.vom, w = stand() || {};
    if (!v || S.laeuft || !v.datei || !vomGeheim.trim() || (v.gewaehlt && v.gewaehlt.vorhanden)) return;
    if (w.offen && !darfWechseln()) return;
    var a = { datei: v.datei, schluessel: vomGeheim, sprache: P.sprache() };
    // Wie „Aus einer Sicherung“: Nur ein falscher Schlüssel ist neu einzugeben.
    vomBefehl("werkstatt_webspace_wiederherstellen", a).then(function () { vomGeheim = ""; neuLaden(); }, function () {
      if (v.feld !== "datei") vomGeheim = "";
      P.planen();
      B.fokus(v.feld === "datei" ? "wk-vom-sicherungen" : "wk-vom-schluessel");
    });
  }

  /** Bei jeder Eingabe in Rechner, Port oder Benutzer gilt ein gezeigter Fingerabdruck nicht mehr. */
  function vomEingabe(v, feld) {
    return function (e) {
      var vorher = !!String(v[feld]).trim(), gezeigt = !!v.gezeigt;
      v[feld] = e.target.value; v.gezeigt = null;
      if (gezeigt || vorher !== !!String(v[feld]).trim()) P.planen();
    };
  }
  function vomServer(v) {
    var c = vomTeil(), T = teile(), nur = S.laeuft ? true : null;
    return [
      h("p", { class: "wk-hilfe" }, t("wk.vomServerText")),
      h("form", { class: "wsp-raster", novalidate: true, autocomplete: "off", "data-k": "wk-vom-server", onSubmit: function (e) { e.preventDefault(); vomVerbinden(); } },
        T.feld(c, "host", t("wsp.host"), { class: "input", value: v.host, autocomplete: "off", spellcheck: "false", maxlength: "253", readonly: nur, "data-autofokus": "wk-vom-host", onInput: vomEingabe(v, "host") }, t("wsp.hostHilfe")),
        T.feld(c, "port", t("wsp.port"), { class: "input wsp-port", value: v.port, inputmode: "numeric", maxlength: "5", readonly: nur, onInput: vomEingabe(v, "port") }),
        T.feld(c, "benutzer", t("wsp.benutzer"), { class: "input", value: v.benutzer, autocomplete: "off", spellcheck: "false", maxlength: "64", readonly: nur, onInput: vomEingabe(v, "benutzer") }),
        h("div", { class: "wsp-knoepfe" }, T.knopf(c, t("wsp.verbinden"), "wk-vom-verbinden", null,
          { submit: true, primaer: !v.gezeigt, aus: !v.host.trim() || !v.benutzer.trim(), icon: S.laeuft === "vom:werkstatt_webspace_verbinden" ? "circle-notch" : "plugs-connected" }))),
      v.gezeigt ? T.fingerabdruck(c, v.gezeigt, vomBestaetigen) : null];
  }
  function vomSicherung(v) {
    var g = v.gewaehlt, w = stand() || {}, aus = !!S.laeuft, liste = g.sicherungen || [], falsch = v.feld === "datei" && v.fehler;
    return [
      g.vorhanden ? B.hinweis({ icon: "warning", art: "warnung", text: t("wk.vomVorhanden"), k: "wk-vom-vorhanden" }) : null,
      liste.length ? h("fieldset", { class: "wk-vom-wahl", disabled: aus || null, "data-k": "wk-vom-sicherungen", id: "wk-vom-sicherungen", tabindex: "-1",
          "aria-describedby": falsch ? "wk-vom-datei-fehler" : "wk-vom-sicherungen-hilfe" },
          h("legend", { class: "pb-unsichtbar" }, t("wk.vomSicherung")),
          h("span", { class: "wk-hilfe", id: "wk-vom-sicherungen-hilfe" }, t("wk.vomSicherungText")),
          liste.map(function (x, i) {
            return h("label", { class: "wk-vom-wahl-zeile", "data-an": v.datei === x.datei ? "1" : null },
              h("input", { type: "radio", name: "wk-vom-datei", checked: v.datei === x.datei, "data-k": "wk-vom-datei-" + i,
                onChange: function () { v.datei = x.datei; if (v.feld === "datei") { v.feld = null; v.fehler = null; } P.planen(); } }),
              h("span", null, h("b", null, x.zeit ? P.zeit(x.zeit) : x.datei), h("span", null, P.groesse(x.groesse || 0) + " · ", h("code", { translate: "no" }, x.datei))));
          }),
          falsch ? h("span", { class: "wk-fehler", id: "wk-vom-datei-fehler", role: "alert" }, icon("warning-circle"), v.fehler) : null)
        : h("p", { class: "wk-hilfe", "data-k": "wk-vom-keine" }, t("wk.vomKeine")),
      w.eingerichtet ? null : B.hinweis({ icon: "key", text: t("wk.wiederEinrichten"), k: "wk-vom-einrichten" }),
      liste.length && !g.vorhanden ? h("form", { class: "wk-form", novalidate: true, autocomplete: "off", onSubmit: function (e) { e.preventDefault(); vomWiederherstellen(); } },
        // Kein Vorschlag und kein Merken durch den Browser.
        teile().feld(vomTeil(), "schluessel", t("wk.wiederSchluessel"), { class: "input", type: "password", value: vomGeheim, autocomplete: "off", autocapitalize: "off", spellcheck: "false", disabled: aus || null,
          onInput: function (e) { var vorher = !!vomGeheim.trim(); vomGeheim = e.target.value; if (v.feld === "schluessel") { v.feld = null; v.fehler = null; P.planen(); } else if (vorher !== !!vomGeheim.trim()) P.planen(); } },
          t("wk.wiederSchluesselHilfe"), v.feld === "schluessel" ? v.fehler : null),
        h("button", { type: "submit", hidden: true, tabindex: "-1" })) : null];
  }
  /** Was schon erledigt ist, eine Zeile je Schritt. */
  function vomErledigt(v) {
    var n = VOM_SCHRITTE.indexOf(v.schritt), z = [], g = v.gewaehlt;
    if (n > 0) z.push(h("li", { "data-k": "wk-vom-erledigt-server" }, icon("check"), h("span", null, t("wsp.zugang", { b: v.benutzer.trim(), h: v.host.trim(), p: v.port || 22 }), " · ",
      h("code", { class: "wsp-code", translate: "no" }, v.gezeigt ? v.gezeigt.fingerabdruck : ""))));
    if (n > 1) z.push(h("li", { "data-k": "wk-vom-erledigt-anmeldung" }, icon("check"), h("span", null, t(v.anmeldung === "passwort" ? "wsp.angemeldetPasswort" : "wsp.angemeldetSchluessel"))));
    if (n > 2) z.push(h("li", { "data-k": "wk-vom-erledigt-ordner" }, icon("check"), h("span", null, t("wsp.webOrdner", { o: g.webOrdner }), " · ",
      t(g.publisherLage === "innen" ? "wsp.publisherInnen" : "wsp.publisherDaneben", { o: g.publisherOrdner }))));
    return z.length ? h("ol", { class: "wk-vom-erledigt" }, z) : null;
  }
  /** Die Website-Funktion ist aus: ein Satz dazu und der Knopf, der sie einschaltet und weitergeht. */
  function vomAusFenster() {
    var laeuft = !!S.websiteFunktion;
    return B.fenster({ k: "wk-vom-aus", titel: t("wk.vomTitel"), icon: "cloud-arrow-down", breite: "520px", beschreibung: t("wk.vomAus"),
      onSchliessen: function () { if (!S.websiteFunktion) vomZu(); },
      fuss: [h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-vom-einschalten", "data-autofokus": "wk-vom-einschalten", disabled: laeuft || null,
        onClick: function () { websiteSetzen(true, function () { if (S.vom) B.fokus("wk-vom-host"); }, true); } }, icon(laeuft ? "circle-notch" : "power"), t("wk.vomAusKnopf"))] });
  }
  function vomFenster() {
    if (!P.websiteAn() && S.vom.schritt === "server") return vomAusFenster();
    var v = S.vom, laeuft = S.laeuft === "vom:werkstatt_webspace_wiederherstellen", n = VOM_SCHRITTE.indexOf(v.schritt) + 1, c = vomTeil();
    var inhalt = v.schritt === "server" ? vomServer(v)
      : v.schritt === "anmeldung" ? teile().anmeldung(c, { selbst: v.selbst, ssh: v.ssh, passwort: vomPasswort, setzen: function (p) { vomPasswort = p; }, anmelden: vomAnmelden, umschalten: vomSelbst })
      : v.schritt === "ordner" ? [h("p", { class: "wk-hilfe" }, t("wk.vomOrdnerText")), teile().ordner(c, v.ordner, vomOrdnerLaden, vomOrdnerSetzen)]
      : vomSicherung(v);
    var amFeld = v.schritt === "sicherung" && (v.feld === "schluessel" || (v.feld === "datei" && (v.gewaehlt.sicherungen || []).length > 0));
    var bereit = v.schritt === "sicherung" && !!v.datei && !v.gewaehlt.vorhanden;
    return B.fenster({ k: "wk-vom-fenster", titel: t("wk.vomTitel"), icon: "cloud-arrow-down", breite: "640px", beschreibung: t("wk.vomText"), onSchliessen: vomZu,
      inhalt: h("div", { class: "wk-vom", "data-schritt": v.schritt },
        vomErledigt(v),
        h("h3", { class: "wk-vom-titel", "data-k": "wk-vom-schritt" }, h("span", { class: "wk-vom-nummer", "aria-hidden": "true" }, String(n)), h("span", null, t(VOM_TITEL[v.schritt]))),
        inhalt,
        v.fehler && !amFeld ? h("p", { class: "wk-fehler", role: "alert", "data-k": "wk-vom-meldung" }, icon("warning-circle"), v.fehler) : null),
      fuss: v.schritt === "sicherung" ? [
        teile().knopf(c, t("wk.vomAnderer"), "wk-vom-anderer", function () { v.fehler = null; v.feld = null; vomAnderer(); }, { icon: "folder-open" }),
        h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-vom-ja", "data-art": "erfolg", disabled: !!S.laeuft || !bereit || !vomGeheim.trim() || null, onClick: vomWiederherstellen },
          laeuft ? icon("circle-notch") : null, t(laeuft ? "wk.vomLaeuft" : "wk.vomKnopf"))] : null });
  }

  // ------------------------------------------------------------ Ohne geöffnete Website
  function vorApp() {
    document.documentElement.lang = P.sprache();
    if (document.title !== "Publisher") document.title = "Publisher";
    var w = stand() || {}, schritt1 = !w.eingerichtet || !w.zugestimmt, einrichtend = schritt1 || !!S.geheim;
    druckblattSetzen(S.geheim);
    var inhalt = S.geheim ? schluesselSchritt() : schritt1 ? einrichtung(w) : websiteListe(w);
    return h("div", { class: "wk", "data-k": "wk", "data-art": einrichtend ? "einrichtung" : "liste" },
      h("header", { class: "wk-kopf" },
        h("span", { class: "wk-marke" }, B.logo(32), h("span", { class: "wk-marke-name" }, "Publisher")),
        sprachMenue()),
      h("main", { class: "wk-flaeche", "data-scroll": "wk-flaeche" }, inhalt),
      S.geheim ? null : ueber(),
      B.toastKnoten());
  }
  /* Ohne geöffnete Website gibt es nur diese Ansicht unter /admin/ (Startseite „werkstatt“); ein Weg
   * zurück im Verlauf bleibt dort und betritt keine Seite, die eine Website bräuchte. Mit geöffneter
   * Website führt /admin/werkstatt zur Übersicht. */
  P.seite("werkstatt", {
    umleiten: function () { var w = stand(); return w && w.eingerichtet && w.zugestimmt && w.offen ? ["website"] : null; },
    bau: function () { return null; }
  });
  function starten(app) {
    P.beiWegwechsel(function () { if (location.pathname !== "/admin/") history.replaceState(null, "", "/admin/" + location.search); });
    P.start(app, vorApp, { basis: "/admin/", start: "werkstatt" });
  }

  // ------------------------------------------------------------ Wechsler unter dem Logo
  function wechsler(z) {
    var o = offene(), l = websites(), id = "wk-wechsler";
    // Mit einer Website gibt es nichts zu wechseln (docs/UMBAU.md E37).
    if (!o || l.length < 2) return null;
    var offen = B.istOffen(id), name = nameVon(o);
    var eintraege = l.map(function (w) {
      return { k: "wk-wechsel-" + w.kennung, icon: w.offen ? "check" : w.fehler ? "warning" : "globe-simple",
        text: [h("span", { class: "wk-m-name" }, nameVon(w)), h("small", { class: "wk-m-unter" }, w.fehler ? t("wk.defekt", { f: w.fehler }) : hostVon(w.adresse) || t("wk.ohneAdresse"))],
        onClick: function () { if (!w.offen) oeffnen(w); } };
    }).concat(["-",
      { k: "wk-wechsel-neu", icon: "plus", text: t("wk.neu") + " …", onClick: function () { neueWebsite("wk-wechsler"); } },
      { k: "wk-wechsel-verwalten", icon: "gear-six", text: t("wk.verwalten"), onClick: function () { P.navigiere("einstellungen", "du"); } }]);
    return h("div", { class: "wk-wechsler" }, B.menue({ id: id, name: t("wk.wechseln"), breite: "min(300px, calc(100vw - 32px))", links: true, eintraege: eintraege,
      knopf: h("button", { class: "wk-wechsler-knopf", type: "button", "data-k": "wk-wechsler", "aria-haspopup": "menu", "aria-expanded": String(offen),
        title: t("wk.wechseln"), "aria-label": t("wk.geoeffnet", { n: name }) + ". " + t("wk.wechseln"), "data-laeuft": S.laeuft ? "1" : null, onClick: B.umschalten(id) },
        h("span", { class: "wk-wechsler-text" },
          h("span", { class: "wk-wechsler-name" }, name),
          h("span", { class: "wk-wechsler-unter" }, S.laeuft && S.laeuft.indexOf("oeffnen:") === 0 ? t("wk.oeffnet") : hostVon(o.adresse) || t("wk.ohneAdresse"))),
        icon(S.laeuft && S.laeuft.indexOf("oeffnen:") === 0 ? "circle-notch" : "caret-up-down")) }));
  }

  // ------------------------------------------------------------ Einstellungen › Du und Publisher
  /** Im Hintergrund weiterlaufen (werkstatt.json); wirkt nur mit einem Symbol im Infobereich. `still`:
   *  ohne Meldung (das „Nein“ auf die Frage danach ändert nichts). */
  function hintergrundSetzen(an, still) {
    if (S.hintergrund) return;
    S.hintergrund = true; P.planen();
    Verbindung.werkstatt("werkstatt_hintergrund_setzen", { an: an }).then(function (w) {
      S.hintergrund = false; P.werkstattUebernehmen(w);
      if (!still) B.toast(t(an ? "wk.hintergrundAn" : "wk.hintergrundAus"));
    }, function (f) { S.hintergrund = false; P.planen(); fehlerToast(f); });
  }
  /** Einmal fragen, wenn der Hintergrund gebraucht wird (docs/VEREINFACHUNG.md 4.7): beim ersten
   *  geplanten Beitrag (anlass "geplant") oder Kontaktformular ("kontakt"). Nur mit einem Symbol im
   *  Infobereich, nur solange er aus ist und die Frage nie beantwortet wurde; jede Wahl beantwortet sie. */
  function hintergrundFragen(anlass, bedingung) {
    function offen() { var w = stand(); return !!w && !!w.infobereich && !w.hintergrund && !w.hintergrundGefragt && !S.hgFrage; }
    if (!offen()) return;
    // Die Bedingung (etwa: ein Kontaktformular im Bau) kostet einen Befehl; erst fragen, wenn nötig.
    (bedingung ? bedingung() : Promise.resolve(true)).then(function (ja) {
      if (ja && offen()) { S.hgFrage = anlass === "kontakt" ? "kontakt" : "geplant"; P.planen(); }
    }, function () {});
  }
  function hintergrundFenster() {
    function antwort(an) { S.hgFrage = null; hintergrundSetzen(an, !an); }
    return B.fenster({ k: "wk-hg-frage", titel: t("wk.hgFrage"), icon: "moon", breite: "520px", onSchliessen: function () { antwort(false); },
      beschreibung: t(S.hgFrage === "kontakt" ? "wk.hgKontakt" : "wk.hgGeplant") + " " + t("wk.hgText"),
      fuss: [h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "wk-hg-nein", onClick: function () { antwort(false); } }, t("wk.hgNein")),
        h("button", { class: "btn btn-primary", type: "button", "data-k": "wk-hg-ja", "data-autofokus": "wk-hg-ja", onClick: function () { antwort(true); } }, icon("check"), t("wk.hgJa"))] });
  }
  /** Die Website-Funktion für alle Websites (werkstatt.json): aus ist Publisher nur Schreibwerkstatt
   *  (ab 1.0.0 die Vorgabe einer neuen Einrichtung). Seiten entstehen ab 1.3.0 nie von selbst: Hat die
   *  Website noch keine (Antwort `standardseitenOffen`), fragt das Fenster „Erste Seiten anlegen?“ danach.
   *  Die Textliste zeigt die Seiten der Website nur mit eingeschalteter Funktion, darum lädt sie danach
   *  frisch. `zurueck`: wohin der Fokus danach geht: eine Kennung (nach dem Fenster; ohne: der Schalter
   *  unter Einstellungen) oder eine Funktion, die ihn selbst setzt (nach dem Fenster und auch ohne Fenster,
   *  etwa wenn der Auslöser mit dem Einschalten verschwindet). `ohneFenster`: Der Weg geht gleich weiter
   *  (Vom Webspace wiederherstellen); gefragt wird dann später unter Website. */
  function websiteSetzen(an, zurueck, ohneFenster) {
    if (S.websiteFunktion) return;
    S.websiteFunktion = true; P.planen();
    Verbindung.werkstatt("werkstatt_website_funktion_setzen", { an: an }).then(function (w) {
      var fragen = !!w.standardseitenOffen && an && !ohneFenster, selbst = typeof zurueck === "function" ? zurueck : null;
      delete w.standardseitenOffen;
      S.websiteFunktion = false; P.werkstattUebernehmen(w);
      B.daten("texte", "texte_liste", {}, true);
      // Was ohne Website-Funktion nicht geladen werden durfte, jetzt frisch holen.
      if (an && P.webspace) P.webspace.betreten();
      B.toast(t(an ? "wk.websiteAn" : "wk.websiteAus"));
      if (fragen) ersteSeiten(selbst || (typeof zurueck === "string" ? zurueck : "wk-website-funktion"));
      else if (selbst) selbst();
    }, function (f) { S.websiteFunktion = false; P.planen(); fehlerToast(f); });
  }
  /* Die ersten Seiten einer Website, nur auf Wunsch (website_standardseiten_anlegen). Das Fenster öffnet das
   * Einschalten der Website-Funktion, der Leerzustand unter Website › Seiten und, einmal je Sitzung, jede
   * Website ohne Seiten, die noch niemand gefragt hat (`standardseitenOffen` in website_lesen). „Ohne Seiten
   * beginnen“ beantwortet die Frage; Schließen verschiebt sie. */
  var ERSTE = ["startseite", "blog", "ueber", "kontakt"], RECHT = ["impressum", "datenschutz", "nutzungsbedingungen"];
  function ersteSeiten(zurueck) {
    S.seiten = { wahl: ERSTE.concat(RECHT), laeuft: false, fehler: null, zurueck: zurueck || null };
    P.planen(); B.fokus("wk-seiten-anlegen");
  }
  function seitenFrageFaellig() {
    if (S.seiten) return true;
    var e = (P.zustand.daten || {}).website, w = e && e.status === "ok" ? e.wert : null, ort = (P.zustand.weg || {}).name;
    if (S.seitenSpaeter || !w || !w.standardseitenOffen || !P.websiteAn() || (ort !== "website" && ort !== "uebersicht")) return false;
    S.seiten = { wahl: ERSTE.concat(RECHT), laeuft: false, fehler: null, zurueck: null };
    return true;
  }
  function seitenZu() {
    var z = S.seiten && S.seiten.zurueck;
    S.seiten = null; S.seitenSpaeter = true;
    if (typeof z === "function") z(); else if (z) P.fokusZurueck(z);
    P.planen();
  }
  function seitenAnlegen(wahl) {
    var f = S.seiten;
    if (!f || f.laeuft) return;
    f.laeuft = true; f.fehler = null; P.planen();
    Verbindung.befehl("website_standardseiten_anlegen", { seiten: wahl }).then(function (r) {
      B.daten("texte", "texte_liste", {}, true); P.websiteStand.neu(); P.veroeff.auffrischen();
      B.toast(r.titel.length ? t("wk.seitenFertig", { s: r.titel.join(", ") }) : t("wk.seitenKeine"));
      seitenZu();
    }, function (x) { f.laeuft = false; f.fehler = B.fehlerText(x); P.planen(); });
  }
  function seitenFenster() {
    var f = S.seiten;
    function haken(k) {
      var an = f.wahl.indexOf(k) >= 0;
      return h("label", { class: "wk-seite" }, h("input", { type: "checkbox", checked: an, disabled: f.laeuft || null, "data-k": "wk-seite-" + k,
        onChange: function () { f.wahl = ERSTE.concat(RECHT).filter(function (x) { return x === k ? !an : f.wahl.indexOf(x) >= 0; }); P.planen(); } }), h("span", null, t("wk.se_" + k)));
    }
    return B.fenster({ k: "wk-seiten-frage", titel: t("wk.seitenTitel"), icon: "files", breite: "540px", beschreibung: t("wk.seitenText"), onSchliessen: function () { if (!f.laeuft) seitenZu(); },
      inhalt: [h("div", { class: "wk-seiten", role: "group", "aria-label": t("wk.seitenTitel") }, ERSTE.map(haken)),
        h("fieldset", { class: "wk-seiten", "aria-describedby": "wk-seiten-hilfe" }, h("legend", null, t("wk.seitenFuss")), RECHT.map(haken), h("p", { class: "wk-seiten-hilfe", id: "wk-seiten-hilfe" }, t("wk.seitenFussText"))),
        f.fehler ? B.hinweis({ art: "fehler", icon: "warning-circle", k: "wk-seiten-fehler", text: f.fehler }) : null],
      fuss: [h("button", { class: "btn btn-ghost pb-umrandet pe-btn", type: "button", "data-k": "wk-seiten-ohne", disabled: f.laeuft || null, onClick: function () { seitenAnlegen([]); } }, t("wk.seitenOhne")),
        B.aktionKnopf({ icon: f.laeuft ? "circle-notch" : "plus", text: t(f.laeuft ? "wk.seitenLaeuft" : "wk.seitenAnlegen"), aus: f.laeuft || !f.wahl.length, k: "wk-seiten-anlegen", onClick: function () { seitenAnlegen(f.wahl); } }, "btn-primary")] });
  }
  function websiteZeile(w, e) {
    return e.zeile({ titel: t("wk.websiteFunktion"), text: t("wk.websiteFunktionText"), k: "wk-website-zeile",
      steuerung: B.schalter(w.websiteFunktion !== false, websiteSetzen, t("wk.websiteFunktion"), !!S.websiteFunktion, "wk-website-funktion") });
  }
  /** Statt einer Seite der Website, solange sie ausgeschaltet ist (rahmen.js). Der Ort behält seinen
   *  Namen (Website oder Briefkasten, P.nav.stand); nach „Website einschalten“ steht dort die echte
   *  Seite, und der Fokus geht auf den Eintrag „Website“ der Seitenleiste (auf dem Handy auf den Knopf
   *  des Menüs), statt mit dem Knopf zu verschwinden; fragt das Fenster nach den ersten Seiten, erst
   *  danach. */
  function websiteAusSeite() {
    var ort = P.nav.stand().segmente[0] || {};
    function fokusDanach() {
      P.danach(function () {
        var z = [].filter.call(document.querySelectorAll('nav.pb-nav [data-k="nav-website"], [data-k="nav-menue"]'), function (x) { return x.offsetParent; })[0];
        if (z) z.focus({ preventScroll: true });
      }, true);
    }
    return B.seite({ titel: ort.text || t("wk.websiteTitel"), titelFest: true, icon: ort.icon || "globe-simple", inhalt: [B.leer({ icon: "globe-simple", titel: t("wk.websiteAusSeite"), text: t("wk.websiteAusSeiteText"), k: "wk-website-aus",
      primaer: { icon: "power", text: t("wk.websiteEinschalten"), k: "wk-website-einschalten", onClick: function () { websiteSetzen(true, fokusDanach); } } })] });
  }
  function hintergrundZeile(w, e) {
    var da = !!w.infobereich;
    return e.zeile({ titel: t("wk.hintergrund"), text: t(da ? "wk.hintergrundText" : "wk.hintergrundOhne") + " " + t("wk.hintergrundNur"), k: "wk-hintergrund-zeile",
      steuerung: B.schalter(da && !!w.hintergrund, hintergrundSetzen, t("wk.hintergrund"), !da || S.hintergrund, "wk-hintergrund") });
  }
  /** Die Website-Funktion als Zeile wie Sprache, Name und Anrede, darunter die Websites der Werkstatt
   *  mit „Neue Website …“. */
  function websitesTeil() {
    var w = stand() || {}, e = P.einst;
    return [
      websiteZeile(w, e),
      e.ab(t("wk.websitesTitel"), [
        e.intro(t("wk.introWebsites")),
        liste({ entfernen: true }) || B.leer({ text: t("wk.keineWebsite"), k: "wk-leer" }),
        h("div", { class: "pe-knopfzeile" }, e.knopf({ icon: "plus", text: t("wk.neu") + " …", k: "wk-neu", onClick: neueWebsite }))], "wk-websites-ab")
    ];
  }
  /** Unter „Erweitert“ (ab 1.0.0): der Ordner von Publisher und „Im Hintergrund weiterlaufen“. */
  function websitesErweitert() {
    var w = stand() || {}, e = P.einst;
    return [
      w.ordner ? e.zeile({ titel: t("wk.ordner"), text: t("wk.ordnerText"), k: "wk-ordner-zeile",
        steuerung: h("span", { class: "wk-ordner-steuerung" }, h("code", { class: "wk-ordner", "data-k": "wk-ordner" }, w.ordner),
          B.iknopf({ icon: "copy", titel: t("wk.ortKopieren"), onClick: function () { B.kopieren(w.ordner); } })) }) : null,
      w.infobereich != null ? hintergrundZeile(w, e) : null
    ];
  }
  P.einstellungen.teil({ ab: "du", reihe: 20, zeichnen: websitesTeil, erweitert: websitesErweitert, betreten: function () { standNeu().then(null, function () {}); } });

  P.werkstatt = {
    starten: starten, vorApp: vorApp, wechsler: wechsler, ueber: ueber,
    neueWebsite: neueWebsite, schluesselErneuern: schluesselErneuern, hintergrundFragen: hintergrundFragen, websiteAusSeite: websiteAusSeite, wiederherstellen: woher,
    /** Die Website-Funktion ein- oder ausschalten (auch unter Alle Texte, seiten/texte.js); `websiteLaeuft`: gerade unterwegs. */
    websiteSetzen: websiteSetzen, ersteSeiten: ersteSeiten, websiteLaeuft: function () { return !!S.websiteFunktion; },
    /** Läuft gerade ein Schritt der Werkstatt (etwa ein Schlüssel wird erzeugt)? */
    laeuft: function () { return S.laeuft; }
  };
})();
