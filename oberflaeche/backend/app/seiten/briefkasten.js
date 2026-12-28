/* Publisher · Briefkasten (ab 1.0.0, docs/UMBAU.md 12.3 „Abholen“, docs/SICHERHEIT.md 7).
 *
 * Die Briefe des Kontaktformulars, die die Werkstatt vom Webspace abgeholt hat: /admin/briefkasten (alle),
 * /admin/briefkasten/ungelesen und /admin/briefkasten/<id> (ein Brief). Jeder Brief ist Text von außen:
 * Er erscheint nur als Text (Textknoten, nie HTML), Adressen sind nicht anklickbar; „Adresse kopieren“
 * legt die E-Mail-Adresse in die Zwischenablage. Ein geöffneter Brief gilt als gelesen. Löschen ist
 * endgültig (mit Rückfrage). Dazu: „Jetzt abholen“ und der Stand des Briefkastens (Probe, letztes
 * Abholen, Quarantäne). Seinen Schlüssel zeigt und wechselt man unter Einstellungen › Sicherung und
 * Schlüssel (P.briefkasten.schluesselZeile und schluesselFrage, seiten/einstellungen.js); hier steht nur
 * nach einem Wechsel eine Zeile mit dem Weg dorthin. Die Zahl der ungelesenen steht in der Seitenleiste
 * (navigation.js, P.briefkasten.ungelesen()); sie frischt sich jede Minute und beim Zurückkehren ins
 * Fenster auf.
 *
 * Befehle (src/schaufenster/briefkasten.rs, briefe.rs, abholen.rs, probe.rs; docs/BEFEHLE.md › Briefkasten):
 *  briefkasten_lesen → {imBau, hochgeladen, bereit, probe, abgeholt, anzahl, ungelesen, schluessel, alteSchluessel,
 *    sperre: {bestaetigt, adresseGeprueft} | null, tagesdeckel: "JJJJ-MM-TT" | null}
 *  briefkasten_abholen → {zeit, neu, quarantaene: [[datei, grund]], quarantaeneVoll, uebrig, zurueckgestellt, tagesdeckel, schluesselEntfernt}
 *  briefkasten_probe → {probe: {ausgang, text, absenderOeffentlich, zwischenserver, …}, hochgeladen} · 409 sperre_unbestaetigt
 *  briefkasten_schluessel_erneuern → {nummer, hochladen}
 *  briefe_lesen {nurUngelesen?, vor?, anzahl?} → {briefe, weitere, anzahl, ungelesen}
 *  brief_lesen {id} → Brief mit `nachricht` · brief_gelesen_setzen {id, gelesen} → {ungelesen}
 *  brief_loeschen {id} → {ungelesen} */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("bk", {
    de: {
      alle: "Alle", ungelesen: "Ungelesen", abholen: "Jetzt abholen", abholenLaeuft: "Wird abgeholt …",
      abgeholt0: "Abgeholt: keine neuen Briefe.", abgeholt1: "Abgeholt: 1 neuer Brief.", abgeholtN: "Abgeholt: {n} neue Briefe.",
      zuletzt: "Zuletzt abgeholt: {z}", nieAbgeholt: "Noch nie abgeholt.",
      quarantaene1: "1 Brief ließ sich nicht öffnen", quarantaeneN: "{n} Briefe ließen sich nicht öffnen",
      quarantaeneText: "Sie liegen auf dem Webspace in publisher/quarantaene/eingang/. Wer den öffentlichen Schlüssel kennt, kann Briefe schreiben; kaputte oder fremde landen dort.",
      quarantaeneVoll: "Die Quarantäne ist voll", quarantaeneVollText: "{n} Einträge aus dem Briefkasten auf dem Webspace hat Publisher gelöscht, statt sie beiseitezulegen: In publisher/quarantaene/ liegt schon zu viel. Räume den Ordner per SFTP auf, wenn du die alten Einträge nicht mehr brauchst.",
      zurueckgestellt: "Weitere Briefe warten auf dem Webspace", zurueckgestelltText: "Beim letzten Abholen lagen mehr Briefe auf dem Webspace, als Publisher auf einmal holt; {n} blieben dort. Hole sie jetzt ab.",
      tagesdeckel: "Das Formular war am {d} voll", tagesdeckelText: "An diesem Tag kamen mehr Briefe, als der Briefkasten an einem Tag annimmt. Wer danach schrieb, bekam eine Absage und konnte es am nächsten Tag wieder versuchen. Kommt das öfter vor, schickt wohl ein Programm massenhaft Briefe.",
      sperre: "Das Formular bleibt noch aus", sperreAdresse: "publisher/ liegt im Web-Ordner. Ob der Server es von außen sperrt, prüft Publisher über die Adresse der Website; bis dahin kommt der Briefkasten nicht auf den Webspace. Prüfe die Adresse unter Webspace.",
      sperreText: "publisher/ liegt im Web-Ordner, und noch ist nicht bestätigt, dass der Server es von außen sperrt. Bis dahin kommt der Briefkasten nicht auf den Webspace. Übertrage die Website unter Website › Webspace und starte die Probe noch einmal; sie sagt dir, was fehlt.",
      ohne: "Noch kein Briefkasten auf dem Webspace", ohneText: "Er kommt mit einem Kontaktformular auf einer veröffentlichten Seite und einem eingerichteten Webspace.", zumWebspace: "Zum Webspace", zumFormular: "Zum Kontaktformular",
      probeGescheitert: "Das Formular nimmt keine Briefe an", probeOffen: "Die Probe des Briefkastens ist offen", probePrivat: "Ein Zwischenserver steht vor dem Briefkasten",
      probeFehlt: "Der Briefkasten wartet auf seine Probe", probeFehltText: "Das Formular erscheint auf der Website erst, wenn ein Probe-Brief durchkommt.",
      probe: "Probe wiederholen", probeLaeuft: "Probe läuft …", probeBestanden: "Probe bestanden: Das Formular nimmt Briefe an.", probeHochgeladen: "Die Website wird mit dem Formular neu übertragen.",
      leerTitel: "Noch keine Briefe", leerText: "Briefe aus dem Kontaktformular erscheinen hier, sobald Publisher sie vom Webspace abgeholt hat.",
      leerUngelesen: "Keine ungelesenen Briefe", leerUngelesenText: "Alles gelesen.",
      ohneBetreff: "(ohne Betreff)", ohneName: "(ohne Namen)", weitereLaden: "Weitere laden",
      von: "Von", email: "E-Mail-Adresse", empfangen: "Empfangen", seite: "Seite", sprache: "Sprache", einwilligung: "Einwilligung", ja: "ja", nein: "nein", nachricht: "Text",
      kopieren: "Adresse kopieren", kopiert: "Adresse kopiert.", vonAussen: "Dieser Brief kommt von außen. Links darin sind nicht anklickbar; antworte aus deinem E-Mail-Programm.",
      alsGelesen: "Als gelesen markieren", alsUngelesen: "Als ungelesen markieren", gelesenToast: "Als gelesen markiert.", ungelesenToast: "Als ungelesen markiert.",
      loeschen: "Löschen", loeschenFrage: "Brief endgültig löschen?", loeschenText: "Für Briefe gibt es keinen Papierkorb: Der Brief ist danach endgültig weg, und Publisher überschreibt seinen Platz in der Datenbank. Nur eine Sicherung von vorher enthält ihn noch.",
      endgueltig: "Endgültig löschen", geloescht: "Brief gelöscht.", mehrZu: "Weitere Aktionen zu „{t}“", nichtDa: "Diesen Brief gibt es nicht (mehr)", zurListe: "Zum Briefkasten",
      schluessel: "Schlüssel des Briefkastens", schluesselText: "Briefe sind schon auf dem Webspace verschlüsselt. Den privaten Schlüssel hat nur Publisher auf diesem Rechner.",
      schluesselNr: "Schlüssel Nr. {n}, erstellt am {z}.", schluesselOben: "Auf dem Webspace seit {z}.", schluesselNichtOben: "Noch nicht auf dem Webspace.",
      alte1: "1 früherer Schlüssel bleibt, bis mit dem neuen eine Probe oder ein Brief ankam und auf dem Webspace kein Brief mehr wartet.", alteN: "{n} frühere Schlüssel bleiben, bis mit dem neuen eine Probe oder ein Brief ankam und auf dem Webspace kein Brief mehr wartet.",
      wechseln: "Schlüssel wechseln", wechselnFrage: "Schlüssel des Briefkastens wechseln?", wechselnText: "Wechsle ihn, wenn dieser Rechner oder eine Sicherung in fremde Hände gekommen sein könnte. Publisher erzeugt ein neues Paar, baut die Website neu und überträgt den Briefkasten. Briefe für den alten Schlüssel lassen sich weiter öffnen, bis mit dem neuen eine Probe oder ein Brief ankam und auf dem Webspace kein Brief mehr wartet.",
      gewechselt: "Neuer Schlüssel Nr. {n}.", schluesselNeu: "Schlüssel gewechselt"
    },
    en: {
      alle: "All", ungelesen: "Unread", abholen: "Collect now", abholenLaeuft: "Collecting …",
      abgeholt0: "Collected: no new letters.", abgeholt1: "Collected: 1 new letter.", abgeholtN: "Collected: {n} new letters.",
      zuletzt: "Last collected: {z}", nieAbgeholt: "Never collected yet.",
      quarantaene1: "1 letter could not be opened", quarantaeneN: "{n} letters could not be opened",
      quarantaeneText: "They are on the web space in publisher/quarantaene/eingang/. Anyone who knows the public key can write letters; broken or foreign ones end up there.",
      quarantaeneVoll: "The quarantine is full", quarantaeneVollText: "Publisher deleted {n} entries from the mailbox on the web space instead of setting them aside: publisher/quarantaene/ already holds too much. Clean up the folder via SFTP if you no longer need the old entries.",
      zurueckgestellt: "More letters are waiting on the web space", zurueckgestelltText: "At the last collection the web space held more letters than Publisher collects at once; {n} stayed there. Collect them now.",
      tagesdeckel: "The form was full on {d}", tagesdeckelText: "On that day more letters arrived than the mailbox accepts in one day. Anyone who wrote after that was turned away and could try again the next day. If this happens often, a program is probably sending letters in bulk.",
      sperre: "The form stays off for now", sperreAdresse: "publisher/ lies inside the web folder. Publisher checks through the website address whether the server blocks it from outside; until then the mailbox does not go to the web space. Check the address under Web space.",
      sperreText: "publisher/ lies inside the web folder, and it is not yet confirmed that the server blocks it from outside. Until then the mailbox does not go to the web space. Transfer the website under Website › Web space and run the test again; it tells you what is missing.",
      ohne: "No mailbox on the web space yet", ohneText: "It comes with a contact form on a published page and a web space that is set up.", zumWebspace: "Go to web space", zumFormular: "Go to contact form",
      probeGescheitert: "The form does not accept letters", probeOffen: "The mailbox test is pending", probePrivat: "An intermediate server sits in front of the mailbox",
      probeFehlt: "The mailbox is waiting for its test", probeFehltText: "The form appears on the website only once a test letter gets through.",
      probe: "Repeat test", probeLaeuft: "Testing …", probeBestanden: "Test passed: the form accepts letters.", probeHochgeladen: "The website is being transferred again with the form.",
      leerTitel: "No letters yet", leerText: "Letters from the contact form appear here as soon as Publisher has collected them from the web space.",
      leerUngelesen: "No unread letters", leerUngelesenText: "Everything has been read.",
      ohneBetreff: "(no subject)", ohneName: "(no name)", weitereLaden: "Load more",
      von: "From", email: "Email address", empfangen: "Received", seite: "Page", sprache: "Language", einwilligung: "Consent", ja: "yes", nein: "no", nachricht: "Text",
      kopieren: "Copy address", kopiert: "Address copied.", vonAussen: "This letter comes from outside. Links in it cannot be clicked; reply from your email program.",
      alsGelesen: "Mark as read", alsUngelesen: "Mark as unread", gelesenToast: "Marked as read.", ungelesenToast: "Marked as unread.",
      loeschen: "Delete", loeschenFrage: "Delete letter permanently?", loeschenText: "Letters have no bin: the letter is gone for good, and Publisher overwrites its space in the database. Only a backup made earlier still contains it.",
      endgueltig: "Delete permanently", geloescht: "Letter deleted.", mehrZu: "More actions for “{t}”", nichtDa: "This letter no longer exists", zurListe: "Go to mailbox",
      schluessel: "Mailbox key", schluesselText: "Letters are already encrypted on the web space. Only Publisher on this computer has the private key.",
      schluesselNr: "Key no. {n}, created {z}.", schluesselOben: "On the web space since {z}.", schluesselNichtOben: "Not on the web space yet.",
      alte1: "1 previous key stays until a test or a letter has arrived with the new one and no letter is waiting on the web space.", alteN: "{n} previous keys stay until a test or a letter has arrived with the new one and no letter is waiting on the web space.",
      wechseln: "Change key", wechselnFrage: "Change the mailbox key?", wechselnText: "Change it if this computer or a backup may have fallen into the wrong hands. Publisher creates a new pair, rebuilds the website and transfers the mailbox. Letters for the old key can still be opened until a test or a letter has arrived with the new one and no letter is waiting on the web space.",
      gewechselt: "New key no. {n}.", schluesselNeu: "Key changed"
    },
    fr: {
      alle: "Toutes", ungelesen: "Non lues", abholen: "Relever maintenant", abholenLaeuft: "Relevé en cours …",
      abgeholt0: "Relevé : aucune nouvelle lettre.", abgeholt1: "Relevé : 1 nouvelle lettre.", abgeholtN: "Relevé : {n} nouvelles lettres.",
      zuletzt: "Dernier relevé : {z}", nieAbgeholt: "Jamais relevé.",
      quarantaene1: "1 lettre n’a pas pu être ouverte", quarantaeneN: "{n} lettres n’ont pas pu être ouvertes",
      quarantaeneText: "Elles se trouvent sur l’hébergement dans publisher/quarantaene/eingang/. Quiconque connaît la clé publique peut écrire des lettres ; celles qui sont abîmées ou étrangères atterrissent là.",
      quarantaeneVoll: "La quarantaine est pleine", quarantaeneVollText: "Publisher a supprimé {n} éléments de la boîte aux lettres sur l’hébergement au lieu de les mettre de côté : publisher/quarantaene/ contient déjà trop de choses. Fais le ménage dans ce dossier par SFTP si tu n’as plus besoin des anciens éléments.",
      zurueckgestellt: "D’autres lettres attendent sur l’hébergement", zurueckgestelltText: "Lors du dernier relevé, l’hébergement contenait plus de lettres que Publisher n’en relève d’un coup ; {n} y sont restées. Relève-les maintenant.",
      tagesdeckel: "Le formulaire était plein le {d}", tagesdeckelText: "Ce jour-là, plus de lettres sont arrivées que la boîte aux lettres n’en accepte en une journée. Les personnes qui ont écrit ensuite ont reçu un refus et pouvaient réessayer le lendemain. Si cela arrive souvent, un programme envoie sans doute des lettres en masse.",
      sperre: "Le formulaire reste désactivé pour l’instant", sperreAdresse: "publisher/ se trouve dans le dossier web. Publisher vérifie par l’adresse du site si le serveur le bloque depuis l’extérieur ; d’ici là, la boîte aux lettres ne va pas sur l’hébergement. Vérifie l’adresse sous Hébergement.",
      sperreText: "publisher/ se trouve dans le dossier web, et il n’est pas encore confirmé que le serveur le bloque depuis l’extérieur. D’ici là, la boîte aux lettres ne va pas sur l’hébergement. Transfère le site sous Site web › Hébergement et refais le test ; il te dit ce qui manque.",
      ohne: "Pas encore de boîte aux lettres sur l’hébergement", ohneText: "Elle arrive avec un formulaire de contact sur une page publiée et un hébergement configuré.", zumWebspace: "Vers l’hébergement", zumFormular: "Vers le formulaire de contact",
      probeGescheitert: "Le formulaire n’accepte pas de lettres", probeOffen: "Le test de la boîte aux lettres est en attente", probePrivat: "Un serveur intermédiaire se trouve devant la boîte aux lettres",
      probeFehlt: "La boîte aux lettres attend son test", probeFehltText: "Le formulaire n’apparaît sur le site qu’une fois qu’une lettre test passe.",
      probe: "Refaire le test", probeLaeuft: "Test en cours …", probeBestanden: "Test réussi : le formulaire accepte des lettres.", probeHochgeladen: "Le site est de nouveau transféré avec le formulaire.",
      leerTitel: "Pas encore de lettres", leerText: "Les lettres du formulaire de contact apparaissent ici dès que Publisher les a relevées sur l’hébergement.",
      leerUngelesen: "Aucune lettre non lue", leerUngelesenText: "Tout est lu.",
      ohneBetreff: "(sans objet)", ohneName: "(sans nom)", weitereLaden: "Charger plus",
      von: "De", email: "Adresse e-mail", empfangen: "Reçue", seite: "Page", sprache: "Langue", einwilligung: "Consentement", ja: "oui", nein: "non", nachricht: "Texte",
      kopieren: "Copier l’adresse", kopiert: "Adresse copiée.", vonAussen: "Cette lettre vient de l’extérieur. Les liens qu’elle contient ne sont pas cliquables ; réponds depuis ton logiciel de messagerie.",
      alsGelesen: "Marquer comme lue", alsUngelesen: "Marquer comme non lue", gelesenToast: "Marquée comme lue.", ungelesenToast: "Marquée comme non lue.",
      loeschen: "Supprimer", loeschenFrage: "Supprimer définitivement la lettre ?", loeschenText: "Les lettres n’ont pas de corbeille : la lettre disparaît définitivement et Publisher écrase sa place dans la base de données. Seule une sauvegarde antérieure la contient encore.",
      endgueltig: "Supprimer définitivement", geloescht: "Lettre supprimée.", mehrZu: "Plus d’actions pour « {t} »", nichtDa: "Cette lettre n’existe plus", zurListe: "Vers la boîte aux lettres",
      schluessel: "Clé de la boîte aux lettres", schluesselText: "Les lettres sont déjà chiffrées sur l’hébergement. Seul Publisher sur cet ordinateur possède la clé privée.",
      schluesselNr: "Clé n° {n}, créée le {z}.", schluesselOben: "Sur l’hébergement depuis le {z}.", schluesselNichtOben: "Pas encore sur l’hébergement.",
      alte1: "1 ancienne clé reste jusqu’à ce qu’un test ou une lettre soit arrivé avec la nouvelle et qu’aucune lettre n’attende plus sur l’hébergement.", alteN: "{n} anciennes clés restent jusqu’à ce qu’un test ou une lettre soit arrivé avec la nouvelle et qu’aucune lettre n’attende plus sur l’hébergement.",
      wechseln: "Changer de clé", wechselnFrage: "Changer la clé de la boîte aux lettres ?", wechselnText: "Change-la si cet ordinateur ou une sauvegarde a pu tomber entre de mauvaises mains. Publisher crée une nouvelle paire, reconstruit le site et transfère la boîte aux lettres. Les lettres pour l’ancienne clé restent lisibles jusqu’à ce qu’un test ou une lettre soit arrivé avec la nouvelle et qu’aucune lettre n’attende plus sur l’hébergement.",
      gewechselt: "Nouvelle clé n° {n}.", schluesselNeu: "Clé changée"
    },
    es: {
      alle: "Todas", ungelesen: "Sin leer", abholen: "Recoger ahora", abholenLaeuft: "Recogiendo …",
      abgeholt0: "Recogido: no hay cartas nuevas.", abgeholt1: "Recogido: 1 carta nueva.", abgeholtN: "Recogido: {n} cartas nuevas.",
      zuletzt: "Última recogida: {z}", nieAbgeholt: "Todavía no se ha recogido.",
      quarantaene1: "1 carta no se pudo abrir", quarantaeneN: "{n} cartas no se pudieron abrir",
      quarantaeneText: "Están en el alojamiento, en publisher/quarantaene/eingang/. Quien conoce la clave pública puede escribir cartas; las dañadas o ajenas acaban allí.",
      quarantaeneVoll: "La cuarentena está llena", quarantaeneVollText: "Publisher borró {n} elementos del buzón en el alojamiento en vez de apartarlos: en publisher/quarantaene/ ya hay demasiado. Limpia la carpeta por SFTP si ya no necesitas los elementos antiguos.",
      zurueckgestellt: "Más cartas esperan en el alojamiento", zurueckgestelltText: "En la última recogida el alojamiento tenía más cartas de las que Publisher recoge de una vez; {n} se quedaron allí. Recógelas ahora.",
      tagesdeckel: "El formulario estuvo lleno el {d}", tagesdeckelText: "Ese día llegaron más cartas de las que el buzón acepta en un día. Quien escribió después recibió un rechazo y podía volver a intentarlo al día siguiente. Si pasa a menudo, seguramente un programa envía cartas en masa.",
      sperre: "El formulario sigue desactivado por ahora", sperreAdresse: "publisher/ está dentro de la carpeta web. Publisher comprueba a través de la dirección del sitio si el servidor lo bloquea desde fuera; hasta entonces el buzón no va al alojamiento. Comprueba la dirección en Alojamiento.",
      sperreText: "publisher/ está dentro de la carpeta web, y todavía no está confirmado que el servidor lo bloquee desde fuera. Hasta entonces el buzón no va al alojamiento. Transfiere el sitio en Sitio web › Alojamiento web y repite la prueba; te dice lo que falta.",
      ohne: "Todavía no hay buzón en el alojamiento", ohneText: "Llega con un formulario de contacto en una página publicada y un alojamiento configurado.", zumWebspace: "Ir al alojamiento", zumFormular: "Ir al formulario de contacto",
      probeGescheitert: "El formulario no acepta cartas", probeOffen: "La prueba del buzón está pendiente", probePrivat: "Hay un servidor intermedio delante del buzón",
      probeFehlt: "El buzón espera su prueba", probeFehltText: "El formulario solo aparece en el sitio cuando llega una carta de prueba.",
      probe: "Repetir la prueba", probeLaeuft: "Probando …", probeBestanden: "Prueba superada: el formulario acepta cartas.", probeHochgeladen: "El sitio se vuelve a transferir con el formulario.",
      leerTitel: "Todavía no hay cartas", leerText: "Las cartas del formulario de contacto aparecen aquí en cuanto Publisher las ha recogido del alojamiento.",
      leerUngelesen: "No hay cartas sin leer", leerUngelesenText: "Todo está leído.",
      ohneBetreff: "(sin asunto)", ohneName: "(sin nombre)", weitereLaden: "Cargar más",
      von: "De", email: "Correo electrónico", empfangen: "Recibida", seite: "Página", sprache: "Idioma", einwilligung: "Consentimiento", ja: "sí", nein: "no", nachricht: "Texto",
      kopieren: "Copiar la dirección", kopiert: "Dirección copiada.", vonAussen: "Esta carta viene de fuera. Los enlaces que contiene no se pueden pulsar; responde desde tu programa de correo.",
      alsGelesen: "Marcar como leída", alsUngelesen: "Marcar como no leída", gelesenToast: "Marcada como leída.", ungelesenToast: "Marcada como no leída.",
      loeschen: "Eliminar", loeschenFrage: "¿Eliminar la carta definitivamente?", loeschenText: "Las cartas no tienen papelera: la carta desaparece definitivamente y Publisher sobrescribe su espacio en la base de datos. Solo una copia de seguridad anterior la contiene todavía.",
      endgueltig: "Eliminar definitivamente", geloescht: "Carta eliminada.", mehrZu: "Más acciones para «{t}»", nichtDa: "Esta carta ya no existe", zurListe: "Ir al buzón",
      schluessel: "Clave del buzón", schluesselText: "Las cartas ya están cifradas en el alojamiento. Solo Publisher en este ordenador tiene la clave privada.",
      schluesselNr: "Clave n.º {n}, creada el {z}.", schluesselOben: "En el alojamiento desde el {z}.", schluesselNichtOben: "Todavía no está en el alojamiento.",
      alte1: "1 clave anterior se queda hasta que llegue una prueba o una carta con la nueva y no quede ninguna carta en el alojamiento.", alteN: "{n} claves anteriores se quedan hasta que llegue una prueba o una carta con la nueva y no quede ninguna carta en el alojamiento.",
      wechseln: "Cambiar la clave", wechselnFrage: "¿Cambiar la clave del buzón?", wechselnText: "Cámbiala si este ordenador o una copia de seguridad pudieron caer en manos ajenas. Publisher crea un par nuevo, reconstruye el sitio y transfiere el buzón. Las cartas para la clave antigua se pueden seguir abriendo hasta que llegue una prueba o una carta con la nueva y no quede ninguna carta en el alojamiento.",
      gewechselt: "Nueva clave n.º {n}.", schluesselNeu: "Clave cambiada"
    }
  });

  // ------------------------------------------------------------ Zustand
  // liste: geladene Briefe der Ansicht (filter, briefe, weitere, status); laeuft: der Befehl, der gerade
  // läuft; frage: der Brief, der endgültig gelöscht werden soll; wechselFrage: Schlüssel wechseln?; gelesenGesetzt: Kennungen, die beim Öffnen
  // schon als gelesen gemeldet wurden.
  var W = { liste: null, laeuft: null, frage: null, wechselFrage: false, gelesenGesetzt: {} };

  function stand(neu) { return B.daten("bk", "briefkasten_lesen", {}, neu); }
  function fehlerText(f) { return (f && f.text) || t("b.fehler"); }
  /** Die Zahl der ungelesenen für die Seitenleiste (lädt beim ersten Mal). */
  function ungelesen() {
    var e = stand();
    return e && e.status === "ok" ? e.wert.ungelesen || 0 : 0;
  }
  /** Die Seitenleiste zeigt den Briefkasten erst, wenn die Website ein Kontaktformular hat oder Briefe
   *  da sind (docs/VEREINFACHUNG.md › Etappe 0); auf seiner eigenen Seite immer. */
  function sichtbar() {
    if (P.zustand.weg && P.zustand.weg.name === "briefkasten") return true;
    var e = stand(), w = e && e.status === "ok" ? e.wert : null;
    return !!w && (!!w.imBau || !!w.hochgeladen || (w.anzahl || 0) > 0);
  }
  /** Nach einer Änderung: die Zahl aus der Antwort übernehmen, ohne den Stand neu zu laden. */
  function zahlSetzen(n) {
    var e = P.zustand.daten && P.zustand.daten.bk;
    if (e && e.status === "ok" && typeof n === "number") e.wert = Object.assign({}, e.wert, { ungelesen: n });
  }
  // Die Zahl in der Seitenleiste: jede Minute und beim Zurückkehren ins Fenster frisch.
  function zahlAuffrischen() { if (document.visibilityState !== "hidden" && P.zustand.daten && P.zustand.daten.bk) stand(true); }
  setInterval(zahlAuffrischen, 60000);
  window.addEventListener("focus", zahlAuffrischen);

  function filterVon(weg) { return weg && weg.teile[0] === "ungelesen" ? "ungelesen" : "alle"; }
  function idVon(weg) { var x = weg && weg.teile[0]; return x && x !== "ungelesen" ? x : null; }

  // ------------------------------------------------------------ Liste
  function listeLaden(filter, mehr) {
    var l = W.liste && W.liste.filter === filter ? W.liste : (W.liste = { filter: filter, briefe: [], weitere: false, status: "laedt" });
    var vor = mehr && l.briefe.length ? l.briefe[l.briefe.length - 1].datei : null;
    l.status = mehr ? "ok" : "laedt"; l.mehrLaeuft = !!mehr; P.planen();
    var args = { nurUngelesen: filter === "ungelesen" };
    if (vor) args.vor = vor;
    B.juengste("bk-liste", Verbindung.befehl("briefe_lesen", args)).then(function (r) {
      if (W.liste !== l) return;
      l.briefe = mehr ? l.briefe.concat(r.briefe) : r.briefe;
      l.weitere = !!r.weitere; l.status = "ok"; l.mehrLaeuft = false; l.fehler = null;
      zahlSetzen(r.ungelesen); P.planen();
    }, function (f) { if (W.liste !== l) return; l.status = "fehler"; l.fehler = f; l.mehrLaeuft = false; P.planen(); });
  }
  function absender(b) { return b.name || b.email || t("bk.ohneName"); }
  function zeile(b) {
    var titel = b.betreff || t("bk.ohneBetreff");
    return h("li", { class: "bk-zeile", "data-ungelesen": b.gelesen ? null : "1", "data-k": "bk-brief-" + b.id },
      h("a", { class: "bk-zeile-link", href: P.adresse("briefkasten", b.id), "data-k": "bk-oeffnen-" + b.id },
        h("span", { class: "bk-punkt", "aria-hidden": "true" }),
        h("span", { class: "bk-zeile-text" },
          h("span", { class: "bk-zeile-kopf" }, h("span", { class: "bk-absender" }, absender(b)), h("span", { class: "bk-zeit" }, P.zeit(b.empfangen, "kurz"))),
          h("span", { class: "bk-betreff" }, b.gelesen ? null : h("span", { class: "pb-unsichtbar" }, t("bk.ungelesen") + ": "), titel),
          b.auszug ? h("span", { class: "bk-auszug" }, b.auszug) : null)),
      B.zeilenMenue({ id: "bk-menue-" + b.id, k: "bk-menue-" + b.id, name: t("bk.mehrZu", { t: titel }), eintraege: [
        { icon: b.gelesen ? "envelope-simple" : "envelope-simple-open", text: t(b.gelesen ? "bk.alsUngelesen" : "bk.alsGelesen"), k: "bk-gelesen-" + b.id, onClick: function () { gelesenSetzen(b, !b.gelesen, true); } },
        { icon: "trash", text: t("bk.loeschen"), gefahr: true, k: "bk-loeschen-" + b.id, onClick: function () { W.frage = b; P.planen(); } }] }));
  }
  function listeAnsicht(filter) {
    var l = W.liste && W.liste.filter === filter ? W.liste : null;
    if (!l) { listeLaden(filter); l = W.liste; }
    if (l.status === "laedt") return B.skelett({ zeilen: 5, k: "bk-skelett" });
    if (l.status === "fehler") return B.fehler(l.fehler, function () { listeLaden(filter); }, "bk-fehler");
    if (!l.briefe.length) {
      return B.leer(filter === "ungelesen"
        ? { icon: "envelope-simple-open", titel: t("bk.leerUngelesen"), text: t("bk.leerUngelesenText"), k: "bk-leer" }
        : { icon: "envelope-simple", titel: t("bk.leerTitel"), text: t("bk.leerText"), k: "bk-leer" });
    }
    return [h("ul", { class: "bk-liste", "data-k": "bk-liste", "aria-label": t("nav.briefkasten") }, l.briefe.map(zeile)),
      l.weitere ? h("div", { class: "bk-mehr" }, B.knopf({ text: t("bk.weitereLaden"), k: "bk-weitere", aus: l.mehrLaeuft, onClick: function () { listeLaden(filter, true); } })) : null];
  }

  // ------------------------------------------------------------ Aktionen
  function gelesenSetzen(b, gelesen, melden) {
    return Verbindung.befehl("brief_gelesen_setzen", { id: b.id, gelesen: gelesen }).then(function (r) {
      b.gelesen = gelesen ? (b.gelesen || new Date().toISOString()) : null;
      var e = P.zustand.daten && P.zustand.daten["brief:" + b.id];
      if (e && e.status === "ok") e.wert.gelesen = b.gelesen;
      if (W.liste) W.liste.briefe.forEach(function (x) { if (x.id === b.id) x.gelesen = b.gelesen; });
      zahlSetzen(r.ungelesen);
      if (melden) B.toast(t(gelesen ? "bk.gelesenToast" : "bk.ungelesenToast"));
      P.planen();
    }, function (f) { B.toast(fehlerText(f), null, true); });
  }
  function loeschen(b) {
    W.frage = null; W.laeuft = "loeschen"; P.planen();
    Verbindung.befehl("brief_loeschen", { id: b.id }).then(function (r) {
      W.laeuft = null;
      if (W.liste) W.liste.briefe = W.liste.briefe.filter(function (x) { return x.id !== b.id; });
      B.neuLaden("brief:" + b.id); zahlSetzen(r.ungelesen); B.toast(t("bk.geloescht"));
      if (idVon(P.zustand.weg) === b.id) P.navigiere("briefkasten"); else P.planen();
    }, function (f) { W.laeuft = null; B.toast(fehlerText(f), null, true); P.planen(); });
  }
  function abholen() {
    W.laeuft = "abholen"; P.planen();
    Verbindung.befehl("briefkasten_abholen", {}).then(function (r) {
      W.laeuft = null; stand(true);
      if (W.liste) listeLaden(W.liste.filter);
      B.toast(r.neu === 1 ? t("bk.abgeholt1") : r.neu ? t("bk.abgeholtN", { n: r.neu }) : t("bk.abgeholt0"));
    }, function (f) { W.laeuft = null; stand(true); B.toast(fehlerText(f), null, true); P.planen(); });
  }
  function probe() {
    W.laeuft = "probe"; P.planen();
    Verbindung.befehl("briefkasten_probe", {}).then(function (r) {
      W.laeuft = null; stand(true); if (P.webspace) P.webspace.auffrischen();
      var p = r.probe || {};
      B.toast(p.ausgang === "bestanden" ? t("bk.probeBestanden") + (r.hochgeladen ? " " + t("bk.probeHochgeladen") : "") : (p.text || t("b.fehler")), null, p.ausgang === "gescheitert");
    }, function (f) { W.laeuft = null; stand(true); B.toast(fehlerText(f), null, true); P.planen(); });
  }
  function wechseln() {
    W.wechselFrage = false; W.laeuft = "wechseln"; P.planen();
    Verbindung.befehl("briefkasten_schluessel_erneuern", {}).then(function (r) {
      W.laeuft = null; stand(true); if (P.webspace) P.webspace.auffrischen();
      B.toast(t("bk.gewechselt", { n: r.nummer }));
    }, function (f) { W.laeuft = null; stand(true); B.toast(fehlerText(f), null, true); P.planen(); });
  }

  // ------------------------------------------------------------ Stand des Briefkastens
  function standHinweise(s) {
    var aus = [], p = s.probe, a = s.abgeholt;
    function probeLink() { return { text: t(W.laeuft === "probe" ? "bk.probeLaeuft" : "bk.probe"), onClick: probe, aus: !!W.laeuft, symbol: false, k: "bk-probe" }; }
    if (!s.hochgeladen && s.sperre && !s.sperre.bestaetigt) {
      // publisher/ im Web-Ordner: Ohne bestätigte Sperre bleibt briefkasten.php draußen; das sagt
      // der Hinweis statt „Noch kein Briefkasten“, sonst sucht man den Fehler beim Formular.
      aus.push(B.hinweis({ icon: "lock-simple-open", art: "warnung", k: "bk-sperre", titel: t("bk.sperre"),
        text: t(s.sperre.adresseGeprueft ? "bk.sperreText" : "bk.sperreAdresse"),
        link: s.sperre.adresseGeprueft ? probeLink() : { text: t("bk.zumWebspace"), ziel: ["website", "webspace"], k: "bk-zum-webspace" } }));
    } else if (!s.hochgeladen) {
      // Ohne Formular auf einer veröffentlichten Seite fehlt das Formular, sonst der Webspace (oder sein Hochladen).
      aus.push(B.hinweis({ icon: "envelope-simple", k: "bk-ohne", titel: t("bk.ohne"), text: t("bk.ohneText"),
        link: s.imBau ? { text: t("bk.zumWebspace"), ziel: ["website", "webspace"], k: "bk-zum-webspace" }
          : { text: t("bk.zumFormular"), ziel: ["website", "angaben"], k: "bk-zum-formular" } }));
    } else if (p && p.ausgang === "gescheitert") {
      aus.push(B.hinweis({ icon: "warning-circle", art: "warnung", k: "bk-probe-gescheitert", titel: t("bk.probeGescheitert"), text: p.text, link: probeLink() }));
    } else if (p && p.ausgang === "offen") {
      aus.push(B.hinweis({ icon: "clock", k: "bk-probe-offen", titel: t("bk.probeOffen"), text: p.text, link: probeLink() }));
    } else if (p && p.ausgang === "bestanden" && (p.absenderOeffentlich === false || p.zwischenserver === true)) {
      // Private Absenderadresse oder ein Kopf eines Zwischenservers (etwa eines CDN): Die Bremse je
      // Absender trifft dann alle Besucher zugleich; p.text sagt, was der Hoster tun kann.
      aus.push(B.hinweis({ icon: "info", k: "bk-probe-privat", titel: t("bk.probePrivat"), text: p.text }));
    } else if (!p && s.hochgeladen) {
      aus.push(B.hinweis({ icon: "clock", k: "bk-probe-fehlt", titel: t("bk.probeFehlt"), text: t("bk.probeFehltText"), link: probeLink() }));
    }
    var q = a && a.quarantaene ? a.quarantaene.length : 0;
    if (q) aus.push(B.hinweis({ icon: "warning", art: "warnung", k: "bk-quarantaene", titel: q === 1 ? t("bk.quarantaene1") : t("bk.quarantaeneN", { n: q }), text: t("bk.quarantaeneText") }));
    if (a && a.quarantaeneVoll) aus.push(B.hinweis({ icon: "warning", art: "warnung", k: "bk-quarantaene-voll", titel: t("bk.quarantaeneVoll"), text: t("bk.quarantaeneVollText", { n: a.quarantaeneVoll }) }));
    if (a && a.zurueckgestellt) {
      aus.push(B.hinweis({ icon: "clock", k: "bk-zurueckgestellt", titel: t("bk.zurueckgestellt"), text: t("bk.zurueckgestelltText", { n: a.zurueckgestellt }),
        link: { text: t(W.laeuft === "abholen" ? "bk.abholenLaeuft" : "bk.abholen"), onClick: abholen, aus: !!W.laeuft, symbol: false, k: "bk-weiter-abholen" } }));
    }
    // Die Tagesgrenze griff: eine Woche lang sichtbar, dann ist es Geschichte. Der Tag ist ein Tag in
    // UTC (der Briefkasten zählt nach gmdate); mittags gelesen, zeigt jede Zeitzone denselben Tag.
    var deckel = s.tagesdeckel ? Date.parse(s.tagesdeckel + "T12:00:00Z") : NaN;
    if (deckel && Date.now() - deckel < 7 * 86400000) {
      aus.push(B.hinweis({ icon: "warning", k: "bk-tagesdeckel", titel: t("bk.tagesdeckel", { d: P.zeit(s.tagesdeckel + "T12:00:00Z", "datum") }), text: t("bk.tagesdeckelText") }));
    }
    // Bis mit dem neuen Schlüssel etwas ankam, bleibt der frühere; mehr steht unter Einstellungen.
    if (s.alteSchluessel) {
      aus.push(B.hinweis({ icon: "key", k: "bk-schluessel-neu", titel: t("bk.schluesselNeu"), link: { text: t("nav.e_sicherung"), ziel: ["einstellungen", "sicherung"], k: "bk-zum-schluessel" } }));
    }
    return aus;
  }

  // ------------------------------------------------------------ Schlüssel (Einstellungen › Sicherung und Schlüssel)
  /** Die Einstellungszeile zum Schlüssel des Briefkastens: Nummer, Alter, ob er schon oben liegt, frühere;
   *  „Schlüssel wechseln …“. Ohne Schlüssel (es gab noch keinen Briefkasten) nichts. */
  function schluesselZeile() {
    var e = stand(), s = e && e.status === "ok" ? e.wert : null, k = s && s.schluessel;
    if (!k) return null;
    return B.einstellung({ k: "bk-schluessel", titel: t("bk.schluessel"),
      text: [t("bk.schluesselText"),
        h("span", { class: "pe-absatz", "data-k": "bk-schluessel-nr" }, t("bk.schluesselNr", { n: k.nummer, z: P.zeit(k.erstellt, "datum") }) + " " + (k.hochgeladen ? t("bk.schluesselOben", { z: P.zeit(k.hochgeladen, "datum") }) : t("bk.schluesselNichtOben"))),
        s.alteSchluessel ? h("span", { class: "pe-absatz", "data-k": "bk-alte" }, s.alteSchluessel === 1 ? t("bk.alte1") : t("bk.alteN", { n: s.alteSchluessel })) : null],
      steuerung: P.einst.knopf({ icon: W.laeuft === "wechseln" ? "circle-notch" : "key", text: t("bk.wechseln") + " …", k: "bk-wechseln", aus: !!W.laeuft, onClick: function () { W.wechselFrage = true; P.planen(); } }) });
  }
  function schluesselFrage() {
    if (!W.wechselFrage) return null;
    return B.rueckfrage({ k: "bk-wechseln-frage", kJa: "bk-wechseln-ja", titel: t("bk.wechselnFrage"), text: t("bk.wechselnText"), icon: "key", breite: "540px", knopf: t("bk.wechseln"),
      onSchliessen: function () { W.wechselFrage = false; P.planen(); }, onJa: wechseln });
  }
  P.beiWegwechsel(function () { W.wechselFrage = false; });

  // ------------------------------------------------------------ Ein Brief
  function briefDaten(id) { return B.daten("brief:" + id, "brief_lesen", { id: id }); }
  function briefAnsicht(id) {
    var e = briefDaten(id);
    if (e.status === "ok") {
      var b = e.wert;
      P.setzeObjekt({ titel: b.betreff || t("bk.ohneBetreff"), liste: "briefkasten", ziel: ["briefkasten", b.id], icon: "envelope-simple-open" });
      // Geöffnet ist gelesen (einmal je Brief und Sitzung, damit „Als ungelesen markieren“ hält).
      if (!b.gelesen && !W.gelesenGesetzt[b.id]) { W.gelesenGesetzt[b.id] = true; gelesenSetzen(b, true, false); }
    }
    if (e.status === "fehler" && e.fehler && (e.fehler.code === "nicht_gefunden" || e.fehler.status === 404)) {
      return { inhalt: B.leer({ icon: "envelope-simple", titel: t("bk.nichtDa"), primaer: { text: t("bk.zurListe"), ziel: ["briefkasten"], k: "bk-zur-liste" }, k: "bk-nicht-da" }) };
    }
    var b2 = e.status === "ok" ? e.wert : null;
    return {
      aktionen: b2 ? [
        { icon: b2.gelesen ? "envelope-simple" : "envelope-simple-open", text: t(b2.gelesen ? "bk.alsUngelesen" : "bk.alsGelesen"), k: "bk-brief-gelesen", onClick: function () { gelesenSetzen(b2, !b2.gelesen, true); } },
        { icon: "trash", text: t("bk.loeschen"), k: "bk-brief-loeschen", gefahr: true, onClick: function () { W.frage = b2; P.planen(); } }] : null,
      inhalt: B.jeNach(e, t("nav.briefkasten"), function (b) {
        function zeileDl(name, wert, k) { return wert == null || wert === "" ? null : [h("dt", null, name), h("dd", { "data-k": k }, wert)]; }
        // Der Betreff ist der Titel der Seite (h1) und steht darum nicht noch einmal im Brief.
        return h("article", { class: "bk-brief", "data-k": "bk-brief", "aria-label": b.betreff || t("bk.ohneBetreff") },
          h("p", { class: "bk-aussen", role: "note" }, icon("shield-check"), h("span", null, t("bk.vonAussen"))),
          h("dl", { class: "bk-angaben" },
            zeileDl(t("bk.von"), b.name || t("bk.ohneName"), "bk-von"),
            b.email ? [h("dt", null, t("bk.email")), h("dd", { class: "bk-email" },
              h("span", { "data-k": "bk-email" }, b.email),
              B.knopf({ icon: "copy", text: t("bk.kopieren"), k: "bk-kopieren", onClick: function () { B.kopieren(b.email, t("bk.kopiert")); } }))] : null,
            zeileDl(t("bk.empfangen"), P.zeit(b.empfangen), "bk-empfangen"),
            zeileDl(t("bk.seite"), b.seite, "bk-seite"),
            zeileDl(t("bk.sprache"), b.sprache ? B.sprachName(b.sprache) : b.sprache, "bk-sprache"),
            b.einwilligung == null ? null : zeileDl(t("bk.einwilligung"), t(b.einwilligung ? "bk.ja" : "bk.nein"), "bk-einwilligung")),
          h("h2", { class: "pb-unsichtbar" }, t("bk.nachricht")),
          // Nur Text: Der Inhalt geht als Textknoten in das Element (P.h), nie als HTML.
          h("div", { class: "bk-nachricht", "data-k": "bk-nachricht" }, b.nachricht));
      }, { skelett: 6, k: "bk-brief-skelett" })
    };
  }

  // ------------------------------------------------------------ Rückfrage
  function frageDialog() {
    var b = W.frage;
    if (!b) return null;
    return B.rueckfrage({ k: "bk-loeschen-frage", kJa: "bk-loeschen-ja", gefahr: true, titel: t("bk.loeschenFrage"), text: t("bk.loeschenText"), knopf: t("bk.endgueltig"),
      onSchliessen: function () { W.frage = null; P.planen(); }, onJa: function () { loeschen(b); } });
  }

  // ------------------------------------------------------------ Seite
  P.seite("briefkasten", {
    betreten: function (weg) {
      W.frage = null; W.liste = null; stand(true);
      var id = idVon(weg); if (id) B.neuLaden("brief:" + id);
    },
    wechsel: function (weg) {
      W.frage = null;
      var id = idVon(weg);
      if (id) briefDaten(id); else { P.setzeObjekt(null); listeLaden(filterVon(weg)); }
    },
    bau: function (weg) {
      var id = idVon(weg), e = stand(), s = e && e.status === "ok" ? e.wert : null;
      if (id) {
        var teile = briefAnsicht(id);
        return [B.seite({ titelOben: true, scroll: "briefkasten-brief", reiter: false, aktionen: teile.aktionen, inhaltAttr: { class: "bk-inhalt" }, inhalt: teile.inhalt }), frageDialog()];
      }
      var filter = filterVon(weg), n = s ? s.ungelesen : 0;
      var a = s && s.abgeholt;
      return [B.seite({ titelOben: true,
        scroll: "briefkasten",
        anzahl: s ? s.anzahl : null,
        reiter: [
          { id: "alle", text: t("bk.alle"), ziel: ["briefkasten"], an: filter === "alle", k: "reiter-alle" },
          { id: "ungelesen", text: t("bk.ungelesen"), ziel: ["briefkasten", "ungelesen"], an: filter === "ungelesen", k: "reiter-ungelesen", zahl: n || null }],
        primaer: { icon: W.laeuft === "abholen" ? "circle-notch" : "tray-arrow-down", text: t(W.laeuft === "abholen" ? "bk.abholenLaeuft" : "bk.abholen"), k: "bk-abholen", aus: !!W.laeuft || !s || !s.hochgeladen, onClick: abholen },
        status: { links: [h("span", { "data-k": "bk-zuletzt" }, a && a.zeit ? t("bk.zuletzt", { z: P.zeit(a.zeit) }) : t("bk.nieAbgeholt"))] },
        inhaltAttr: { class: "bk-inhalt" },
        inhalt: B.jeNach(e, t("nav.briefkasten"), function (s) {
          return h("div", { class: "bk" }, standHinweise(s), h("section", { class: "bk-briefe", "aria-label": t("nav.briefkasten") }, listeAnsicht(filter)));
        }, { skelett: 5, k: "bk-skelett" })
      }), frageDialog()];
    }
  });

  P.stil("bk", [
    ".bk{display:flex;flex-direction:column;gap:20px;width:100%;max-width:880px;margin-inline:auto}",
    ".bk-liste{list-style:none;margin:0;padding:0;border:1px solid var(--pub-border);border-radius:var(--radius-lg);box-shadow:var(--pub-shadow-card);overflow:hidden;background:var(--pub-surface)}",
    ".bk-zeile{display:flex;align-items:center;gap:6px;border-top:1px solid var(--pub-border);padding-right:8px}",
    ".bk-zeile:first-child{border-top:0}",
    ".bk-zeile-link{flex:1;min-width:0;display:flex;gap:10px;align-items:flex-start;padding:12px 14px;color:var(--pub-text);text-decoration:none}",
    ".bk-zeile-link:hover{background:var(--pub-hover-bg)}",
    ".bk-punkt{flex:none;width:8px;height:8px;margin-top:7px;border-radius:var(--radius-pill)}",
    ".bk-zeile[data-ungelesen] .bk-punkt{background:var(--pub-accent)}",
    ".bk-zeile-text{flex:1;min-width:0;display:flex;flex-direction:column;gap:2px}",
    ".bk-zeile-kopf{display:flex;gap:12px;align-items:baseline}",
    ".bk-absender{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:14px}",
    ".bk-zeile[data-ungelesen] .bk-absender,.bk-zeile[data-ungelesen] .bk-betreff{font-weight:600}",
    ".bk-zeit{flex:none;font-size:12.5px;color:var(--color-neutral-700)}",
    ".bk-betreff{font-size:14px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}",
    ".bk-auszug{font-size:13px;color:var(--color-neutral-700);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}",
    ".bk-mehr{display:flex;justify-content:center;padding-top:12px}",
    ".bk-brief{display:flex;flex-direction:column;gap:16px;max-width:760px}",
    ".bk-aussen{display:flex;gap:8px;align-items:flex-start;margin:0;padding:10px 12px;border-radius:var(--radius-md);background:var(--pub-sidebar);font-size:13px;line-height:1.45;color:var(--color-neutral-700)}",
    ".bk-angaben{display:grid;grid-template-columns:max-content 1fr;align-items:center;gap:6px 16px;margin:0;font-size:14px}",
    ".bk-angaben dt{color:var(--color-neutral-700)}",
    ".bk-angaben dd{margin:0;min-width:0;overflow-wrap:anywhere}",
    ".bk-email{display:flex;flex-wrap:wrap;align-items:center;gap:2px 8px}",
    ".bk-email .pb-knopf{min-height:28px;padding-block:2px}",
    ".bk-nachricht{white-space:pre-wrap;overflow-wrap:anywhere;font-size:15px;line-height:1.6;padding:16px;border:1px solid var(--pub-border);border-radius:var(--radius-md)}"
  ].join("\n"));

  P.briefkasten = { ungelesen: ungelesen, sichtbar: sichtbar, auffrischen: function () { stand(true); }, schluesselZeile: schluesselZeile, schluesselFrage: schluesselFrage };
})();
