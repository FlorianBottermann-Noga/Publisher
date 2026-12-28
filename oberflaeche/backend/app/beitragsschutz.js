/* Publisher: verschlüsselter Beitrag auf der Website (Glossar; früher „Passwortschutz“) (ab 0.4.0, docs/TEXTE.md; ab 1.0.0
 * verschlüsselt, E12).
 *
 *   P.schutz.abschnitt(d, o)  unter „3 · Status“ beim Veröffentlichen eines Texts: Zustand,
 *                             „Beitrag verschlüsseln“, „Passwort ändern“, „Verschlüsselung aufheben“ (mit
 *                             Rückfrage), Schalter „Kurzbeschreibung trotzdem zeigen“ und der
 *                             Hinweis, wann was wirkt. o = {nurLesen}
 *   P.schutz.fenster(d)       die Fenster dazu, auf der Ebene der Seite (text.js).
 *   P.schutz.chip(kopf)       Chip „Verschlüsselt“ für die Texte-Listen (sonst null).
 *   P.passwort                gemeinsam mit Website › Angaben › Zugriff:
 *                             {MIN, laenge(s), vorschlag(), vorschlagHinweis(p, k)}.
 *
 * Befehl: text_website_schutz_setzen {id, passwort? | entfernen?, kurzZeigen?}. Ein gesetztes
 * Passwort zeigt die Oberfläche nie; der Server gibt es nicht heraus (der Textkopf nennt nur
 * `websiteSchutz: {kurzZeigen, neuSetzen?}` oder null).
 *
 * Ab 1.0.0 geht der Inhalt nur verschlüsselt hinaus (AES-256-GCM, Schlüssel aus PBKDF2 mit 600 000
 * Runden): Das Passwort braucht 12 Zeichen. Schutz aus einer früheren Fassung lässt sich nicht
 * übernehmen (`neuSetzen`); bis das Passwort neu gesetzt ist, verweigert der Server das
 * Veröffentlichen. Ein neues Passwort gilt gleich für die erzeugte Website (der Server baut sie neu),
 * Schützen und Entfernen erst mit der nächsten Veröffentlichung.
 *
 * Dazu die Wörter für den Dialog „Veröffentlichen“ der Website (`web.at_schutz_*`) und den
 * Verlauf eines Texts (`ts.e_website_schutz_*`). */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;
  var MIN = 12, MAX = 1024;

  P.texte("schutz", {
    de: {
      titel: "Verschlüsselter Beitrag", an: "Verschlüsselt", aus: "Nicht verschlüsselt",
      erklaerung: "Ein verschlüsselter Beitrag erscheint im Blog und in Listen mit Titel, Datum, Autorzeile und dem Zeichen „Geschützt“. Inhalt, Bilder und Angaben gehen nur verschlüsselt auf die Website; erst das Passwort öffnet sie im Browser.",
      wirkung: "Verschlüsseln und Aufheben wirken mit der nächsten Veröffentlichung der Website. Ein neues Passwort gilt sofort für die erzeugte Website.",
      geheim: "Das Passwort wird nie angezeigt. Du kannst es nur neu setzen.",
      schuetzen: "Beitrag verschlüsseln", aendern: "Passwort ändern", entfernen: "Verschlüsselung aufheben",
      kurz: "Kurzbeschreibung trotzdem zeigen", kurzText: "Listen der Website zeigen dann die Kurzbeschreibung; Inhalt, Bilder und Angaben bleiben verschlüsselt.",
      dlgNeu: "Beitrag verschlüsseln", dlgAendern: "Passwort ändern",
      dlgText: "Gib das Passwort zweimal ein und gib es nur Menschen, die den Beitrag lesen sollen. Ohne Passwort lässt sich der Beitrag nicht entschlüsseln, auch nicht beim Anbieter des Webspace.",
      dlgAendernText: "Gib ein neues Passwort zweimal ein. Es gilt sofort für die erzeugte Website; das bisherige öffnet den Beitrag dann nicht mehr.",
      dlgNeuSetzenText: "Gib ein Passwort zweimal ein. Es darf das bisherige sein, wenn es mindestens 12 Zeichen hat. Danach geht der Beitrag verschlüsselt hinaus.",
      pw: "Passwort", pw2: "Passwort wiederholen", regel: "Mindestens 12, höchstens 1024 Zeichen. Gut sind mehrere Wörter, die nicht zusammengehören.",
      zuKurz: "Noch zu kurz: mindestens 12 Zeichen.", zuLang: "Zu lang: höchstens 1024 Zeichen.", ungleich: "Die beiden Passwörter stimmen nicht überein.",
      vorschlag: "Passwort vorschlagen", vorschlagText: "Vorschlag: {p}. Schreib ihn dir jetzt auf; nach dem Speichern zeigt Publisher das Passwort nie wieder.",
      speichern: "Verschlüsseln", speichernAendern: "Passwort ändern", speichernNeu: "Passwort setzen", abbrechen: "Abbrechen",
      entfernenFrage: "Verschlüsselung aufheben?", entfernenText: "Mit der nächsten Veröffentlichung der Website kann jede Person den Beitrag lesen, auch seine Bilder.", entfernenJa: "Verschlüsselung aufheben",
      toastNeu: "Der Beitrag ist verschlüsselt. Das wirkt mit der nächsten Veröffentlichung der Website.",
      toastAendern: "Das Passwort ist geändert und gilt sofort für die erzeugte Website.",
      toastNeuGesetzt: "Das Passwort ist neu gesetzt. Der Beitrag geht jetzt verschlüsselt hinaus.",
      toastEntfernt: "Die Verschlüsselung ist aufgehoben. Das wirkt mit der nächsten Veröffentlichung der Website.",
      toastKurzAn: "Die Kurzbeschreibung erscheint mit der nächsten Veröffentlichung in Listen.", toastKurzAus: "Die Kurzbeschreibung bleibt mit der nächsten Veröffentlichung verschlüsselt.",
      neu: "Passwort neu setzen", neuSetzen: "Passwort neu setzen",
      neuText: "Dieser Beitrag stammt aus einer früheren Fassung, die ihn nur mit Passwort geschützt hat. Seit 1.0.0 geht er verschlüsselt hinaus, und dafür braucht er ein neu gesetztes Passwort. Solange er veröffentlicht werden soll, lässt sich die Website bis dahin nicht veröffentlichen.",
      chip: "Verschlüsselt", chipTip: "Auf der Website nur mit Passwort lesbar",
      chipNeu: "Passwort neu setzen", chipNeuTip: "Der Beitrag stammt aus einer früheren Fassung. Setze das Passwort neu, sonst lässt sich die Website nicht veröffentlichen."
    },
    en: {
      titel: "Encrypted post", an: "Encrypted", aus: "Not encrypted",
      erklaerung: "An encrypted post appears in the blog and in lists with its title, date, byline and the “Protected” sign. Its content, images and details go to the website only in encrypted form; the password opens them in the browser.",
      wirkung: "Encrypting and removing encryption take effect with the next publication of the website. A new password applies to the generated website at once.",
      geheim: "The password is never shown. You can only set a new one.",
      schuetzen: "Encrypt post", aendern: "Change password", entfernen: "Remove encryption",
      kurz: "Show the short description anyway", kurzText: "Website lists then show the short description; content, images and details stay encrypted.",
      dlgNeu: "Encrypt post", dlgAendern: "Change password",
      dlgText: "Enter the password twice and only give it to people who should read the post. Without the password the post cannot be decrypted, not even by the web host.",
      dlgAendernText: "Enter a new password twice. It applies to the generated website at once; the old one no longer opens the post.",
      dlgNeuSetzenText: "Enter a password twice. It may be the old one if it has at least 12 characters. The post then goes out encrypted.",
      pw: "Password", pw2: "Repeat password", regel: "At least 12, at most 1024 characters. Several unrelated words work well.",
      zuKurz: "Too short: at least 12 characters.", zuLang: "Too long: at most 1024 characters.", ungleich: "The two passwords do not match.",
      vorschlag: "Suggest a password", vorschlagText: "Suggestion: {p}. Write it down now; after saving, Publisher never shows the password again.",
      speichern: "Encrypt", speichernAendern: "Change password", speichernNeu: "Set password", abbrechen: "Cancel",
      entfernenFrage: "Remove encryption?", entfernenText: "With the next publication of the website, anyone can read the post, including its images.", entfernenJa: "Remove encryption",
      toastNeu: "The post is encrypted. This takes effect with the next publication of the website.",
      toastAendern: "The password has been changed and applies to the generated website at once.",
      toastNeuGesetzt: "The password has been set again. The post now goes out encrypted.",
      toastEntfernt: "Encryption has been removed. This takes effect with the next publication of the website.",
      toastKurzAn: "The short description will appear in lists with the next publication.", toastKurzAus: "The short description stays encrypted with the next publication.",
      neu: "Set password again", neuSetzen: "Set password again",
      neuText: "This post comes from an earlier version that only protected it with a password. Since 1.0.0 it goes out encrypted, and for that it needs a newly set password. As long as it is to be published, the website cannot be published until then.",
      chip: "Encrypted", chipTip: "On the website, readable only with the password",
      chipNeu: "Set password again", chipNeuTip: "The post comes from an earlier version. Set the password again, otherwise the website cannot be published."
    },
    fr: {
      titel: "Article chiffré", an: "Chiffré", aus: "Non chiffré",
      erklaerung: "Un article chiffré apparaît dans le blog et dans les listes avec son titre, sa date, son auteur et le signe « Protégé ». Son contenu, ses images et ses informations ne vont sur le site que chiffrés ; le mot de passe les ouvre dans le navigateur.",
      wirkung: "Chiffrer et retirer le chiffrement prennent effet à la prochaine publication du site. Un nouveau mot de passe vaut tout de suite pour le site généré.",
      geheim: "Le mot de passe n’est jamais affiché. Tu peux seulement en définir un nouveau.",
      schuetzen: "Chiffrer l’article", aendern: "Changer le mot de passe", entfernen: "Retirer le chiffrement",
      kurz: "Afficher quand même le résumé", kurzText: "Les listes du site affichent alors le résumé ; le contenu, les images et les informations restent chiffrés.",
      dlgNeu: "Chiffrer l’article", dlgAendern: "Changer le mot de passe",
      dlgText: "Saisis le mot de passe deux fois et ne le donne qu’aux personnes qui doivent lire l’article. Sans le mot de passe, l’article ne peut pas être déchiffré, pas même chez l’hébergeur.",
      dlgAendernText: "Saisis deux fois un nouveau mot de passe. Il vaut tout de suite pour le site généré ; l’ancien n’ouvre plus l’article.",
      dlgNeuSetzenText: "Saisis deux fois un mot de passe. Ce peut être l’ancien s’il a au moins 12 caractères. L’article part ensuite chiffré.",
      pw: "Mot de passe", pw2: "Répéter le mot de passe", regel: "Au moins 12, au plus 1024 caractères. Plusieurs mots sans rapport entre eux conviennent bien.",
      zuKurz: "Trop court : au moins 12 caractères.", zuLang: "Trop long : au plus 1024 caractères.", ungleich: "Les deux mots de passe ne correspondent pas.",
      vorschlag: "Proposer un mot de passe", vorschlagText: "Proposition : {p}. Note-la maintenant ; après l’enregistrement, Publisher ne montre plus jamais le mot de passe.",
      speichern: "Chiffrer", speichernAendern: "Changer le mot de passe", speichernNeu: "Définir le mot de passe", abbrechen: "Annuler",
      entfernenFrage: "Retirer le chiffrement ?", entfernenText: "À la prochaine publication du site, tout le monde pourra lire l’article, y compris ses images.", entfernenJa: "Retirer le chiffrement",
      toastNeu: "L’article est chiffré. Cela prend effet à la prochaine publication du site.",
      toastAendern: "Le mot de passe a été changé et vaut tout de suite pour le site généré.",
      toastNeuGesetzt: "Le mot de passe est redéfini. L’article part désormais chiffré.",
      toastEntfernt: "Le chiffrement est retiré. Cela prend effet à la prochaine publication du site.",
      toastKurzAn: "Le résumé apparaîtra dans les listes à la prochaine publication.", toastKurzAus: "Le résumé reste chiffré à la prochaine publication.",
      neu: "Redéfinir le mot de passe", neuSetzen: "Redéfinir le mot de passe",
      neuText: "Cet article vient d’une version antérieure qui le protégeait seulement par mot de passe. Depuis 1.0.0, il part chiffré, et il lui faut pour cela un mot de passe redéfini. Tant qu’il doit être publié, le site ne peut pas être publié d’ici là.",
      chip: "Chiffré", chipTip: "Sur le site, lisible seulement avec le mot de passe",
      chipNeu: "Redéfinir le mot de passe", chipNeuTip: "L’article vient d’une version antérieure. Redéfinis le mot de passe, sinon le site ne peut pas être publié."
    },
    es: {
      titel: "Entrada cifrada", an: "Cifrada", aus: "Sin cifrar",
      erklaerung: "Una entrada cifrada aparece en el blog y en las listas con su título, fecha, autoría y el signo «Protegido». Su contenido, imágenes y datos solo llegan al sitio cifrados; la contraseña los abre en el navegador.",
      wirkung: "Cifrar y quitar el cifrado surten efecto con la próxima publicación del sitio. Una contraseña nueva vale enseguida para el sitio generado.",
      geheim: "La contraseña nunca se muestra. Solo puedes establecer una nueva.",
      schuetzen: "Cifrar la entrada", aendern: "Cambiar la contraseña", entfernen: "Quitar el cifrado",
      kurz: "Mostrar igualmente el resumen", kurzText: "Las listas del sitio muestran entonces el resumen; el contenido, las imágenes y los datos siguen cifrados.",
      dlgNeu: "Cifrar la entrada", dlgAendern: "Cambiar la contraseña",
      dlgText: "Introduce la contraseña dos veces y dásela solo a quienes deban leer la entrada. Sin la contraseña la entrada no se puede descifrar, ni siquiera en el proveedor del alojamiento.",
      dlgAendernText: "Introduce dos veces una contraseña nueva. Vale enseguida para el sitio generado; la anterior ya no abre la entrada.",
      dlgNeuSetzenText: "Introduce dos veces una contraseña. Puede ser la anterior si tiene al menos 12 caracteres. Después la entrada sale cifrada.",
      pw: "Contraseña", pw2: "Repetir la contraseña", regel: "Al menos 12 y como máximo 1024 caracteres. Van bien varias palabras sin relación entre sí.",
      zuKurz: "Demasiado corta: al menos 12 caracteres.", zuLang: "Demasiado larga: como máximo 1024 caracteres.", ungleich: "Las dos contraseñas no coinciden.",
      vorschlag: "Proponer una contraseña", vorschlagText: "Propuesta: {p}. Anótala ahora; después de guardar, Publisher no vuelve a mostrar la contraseña.",
      speichern: "Cifrar", speichernAendern: "Cambiar la contraseña", speichernNeu: "Establecer la contraseña", abbrechen: "Cancelar",
      entfernenFrage: "¿Quitar el cifrado?", entfernenText: "Con la próxima publicación del sitio, cualquier persona podrá leer la entrada, también sus imágenes.", entfernenJa: "Quitar el cifrado",
      toastNeu: "La entrada está cifrada. Surte efecto con la próxima publicación del sitio.",
      toastAendern: "La contraseña se ha cambiado y vale enseguida para el sitio generado.",
      toastNeuGesetzt: "La contraseña se ha vuelto a establecer. La entrada sale ahora cifrada.",
      toastEntfernt: "El cifrado se ha quitado. Surte efecto con la próxima publicación del sitio.",
      toastKurzAn: "El resumen aparecerá en las listas con la próxima publicación.", toastKurzAus: "El resumen seguirá cifrado con la próxima publicación.",
      neu: "Volver a establecer la contraseña", neuSetzen: "Volver a establecer la contraseña",
      neuText: "Esta entrada viene de una versión anterior que solo la protegía con contraseña. Desde 1.0.0 sale cifrada, y para ello necesita una contraseña establecida de nuevo. Mientras deba publicarse, el sitio no se puede publicar hasta entonces.",
      chip: "Cifrada", chipTip: "En el sitio, legible solo con la contraseña",
      chipNeu: "Volver a establecer la contraseña", chipNeuTip: "La entrada viene de una versión anterior. Vuelve a establecer la contraseña; si no, el sitio no se puede publicar."
    }
  });
  // Das Fenster „Veröffentlichen“ nennt die Änderung je Text (website.js: web.at_<aenderung>).
  P.texte("web", {
    de: { at_schutz_neu: "„{t}“ verschlüsselt", at_schutz_geaendert: "„{t}“: Passwort geändert", at_schutz_entfernt: "„{t}“: Verschlüsselung aufgehoben", at_schutz_kurz: "„{t}“: Kurzbeschreibung des verschlüsselten Beitrags geändert" },
    en: { at_schutz_neu: "“{t}” encrypted", at_schutz_geaendert: "“{t}”: password changed", at_schutz_entfernt: "“{t}”: encryption removed", at_schutz_kurz: "“{t}”: short description of the encrypted post changed" },
    fr: { at_schutz_neu: "« {t} » chiffré", at_schutz_geaendert: "« {t} » : mot de passe changé", at_schutz_entfernt: "« {t} » : chiffrement retiré", at_schutz_kurz: "« {t} » : résumé de l’article chiffré modifié" },
    es: { at_schutz_neu: "«{t}» cifrada", at_schutz_geaendert: "«{t}»: contraseña cambiada", at_schutz_entfernt: "«{t}»: cifrado quitado", at_schutz_kurz: "«{t}»: resumen de la entrada cifrada cambiado" }
  });
  // Verlauf eines Texts (textstatus.js: ts.e_<art>, für website_schutz je Aktion).
  P.texte("ts", {
    de: { e_website_schutz: "Verschlüsselung geändert", e_website_schutz_gesetzt: "Verschlüsselt (Website)", e_website_schutz_geaendert: "Passwort des Beitrags geändert", e_website_schutz_entfernt: "Verschlüsselung aufgehoben", e_website_schutz_option: "Kurzbeschreibung des verschlüsselten Beitrags geändert" },
    en: { e_website_schutz: "Encryption changed", e_website_schutz_gesetzt: "Encrypted (website)", e_website_schutz_geaendert: "Post password changed", e_website_schutz_entfernt: "Encryption removed", e_website_schutz_option: "Short description of the encrypted post changed" },
    fr: { e_website_schutz: "Chiffrement modifié", e_website_schutz_gesetzt: "Chiffré (site)", e_website_schutz_geaendert: "Mot de passe de l’article changé", e_website_schutz_entfernt: "Chiffrement retiré", e_website_schutz_option: "Résumé de l’article chiffré modifié" },
    es: { e_website_schutz: "Cifrado cambiado", e_website_schutz_gesetzt: "Cifrada (sitio)", e_website_schutz_geaendert: "Contraseña de la entrada cambiada", e_website_schutz_entfernt: "Cifrado quitado", e_website_schutz_option: "Resumen de la entrada cifrada cambiado" }
  });

  P.stil("schutz", [
    ".sch-teil { display:flex; flex-direction:column; gap:10px; margin-top:12px; padding-top:16px; border-top:1px solid var(--pub-border); }",
    ".sch-zeile { display:flex; flex-wrap:wrap; align-items:center; gap:8px 12px; }",
    ".sch-titel { margin:0; font-size:15px; font-weight:600; color:var(--pub-text); }",
    ".sch-zustand { display:inline-flex; align-items:center; gap:6px; }",
    ".sch-zustand > i { font-size:16px; }",
    ".sch-leise { margin:0; max-width:60ch; font-size:13px; line-height:1.5; color:var(--pub-text-muted); }",
    ".sch-knoepfe { display:flex; flex-wrap:wrap; gap:8px; }",
    ".sch-option { display:flex; align-items:flex-start; gap:12px; max-width:60ch; }",
    ".sch-option > span { display:flex; flex-direction:column; gap:2px; font-size:15px; line-height:1.45; }",
    ".sch-chip { white-space:nowrap; }",
    ".sch-chip > i { font-size:12px; }",
    ".sch-form { display:flex; flex-direction:column; gap:14px; }",
    ".sch-feld { display:flex; flex-direction:column; gap:6px; }",
    ".sch-feld > span { font-size:13px; color:var(--pub-text-muted); }",
    ".sch-feld > .input { width:100%; box-sizing:border-box; }",
    ".sch-fehler { margin:0; font-size:13px; line-height:1.45; color:var(--pub-danger); }",
    ".sch-haken { display:flex; align-items:flex-start; gap:10px; font-size:15px; line-height:1.45; cursor:pointer; }",
    ".sch-haken > input { margin-top:3px; flex:none; width:18px; height:18px; }",
    // Ein vorgeschlagenes Passwort steht einmal lesbar da, zum Abschreiben (P.passwort).
    ".sch-vorschlag { margin:0; max-width:60ch; font-size:13px; line-height:1.5; color:var(--pub-text); }",
    ".sch-vorschlag > code { font-size:15px; padding:1px 6px; border-radius:4px; background:var(--pub-hover-bg); user-select:all; white-space:nowrap; }"
  ].join("\n"));

  // ------------------------------------------------------------ Gemeinsam: Passwortregeln

  function laenge(s) { return Array.from(String(s || "")).length; }

  /** Eine gleichverteilte Zahl in [0, n) aus crypto.getRandomValues (ohne Modulo-Schiefe). */
  function zufall(n) {
    var a = new Uint32Array(1), grenze = Math.floor(4294967296 / n) * n;
    do { crypto.getRandomValues(a); } while (a[0] >= grenze);
    return a[0] % n;
  }
  /** Ein Passwort aus vier sprechbaren Silbenwörtern (Konsonant, Vokal, Konsonant, Vokal,
   *  Konsonant), etwa „bamot-kezur-dipas-funek“: 23 Zeichen, nur Kleinbuchstaben und
   *  Bindestriche, also auch für .htpasswd (72 Bytes) und zum Weitersagen geeignet. Je Wort
   *  13³ · 5² = 54 925 Möglichkeiten, zusammen rund 63 Bit Zufall; dazu kostet jeder Rateversuch
   *  PBKDF2 mit 600 000 Runden oder bcrypt mit Kosten 12. */
  function vorschlag() {
    var K = "bdfgkmnprstvz", V = "aeiou", woerter = [];
    for (var w = 0; w < 4; w++) {
      woerter.push(K[zufall(K.length)] + V[zufall(V.length)] + K[zufall(K.length)] + V[zufall(V.length)] + K[zufall(K.length)]);
    }
    return woerter.join("-");
  }
  /** Zeigt einen Vorschlag einmal lesbar (die Felder bleiben verdeckt). */
  function vorschlagHinweis(p, k) {
    var teile = t("schutz.vorschlagText").split("{p}");
    return h("p", { class: "sch-vorschlag", "data-k": k || null, role: "status" }, icon("info"), " ", teile[0], h("code", null, p), teile[1] || "");
  }

  P.passwort = { MIN: MIN, laenge: laenge, vorschlag: vorschlag, vorschlagHinweis: vorschlagHinweis };

  // ------------------------------------------------------------ Beitragsschutz

  function dlg() { return P.zustand.schutzDlg || null; }
  function zu(fokus) { P.setze({ schutzDlg: null }); if (fokus) B.fokus(fokus); }

  /** Schickt den Befehl und übernimmt nur `websiteSchutz` in den Kopf. */
  function senden(d, arg, meldung) {
    var x = dlg();
    if (x) { x.laeuft = true; x.fehler = null; P.planen(); }
    return Verbindung.befehl("text_website_schutz_setzen", Object.assign({ id: d.id }, arg)).then(function (r) {
      (d.kopf || (d.kopf = {})).websiteSchutz = r && r.websiteSchutz ? r.websiteSchutz : null;
      if (P.zustand.daten) { delete P.zustand.daten.texte; }
      P.setze({ schutzDlg: null });
      B.toast(meldung);
      B.fokus("schutz-zustand");
    }, function (f) {
      var y = dlg();
      if (y) { y.laeuft = false; y.fehler = f; P.planen(); B.fokus(f && f.details && f.details.feld === "passwort" ? "schutz-pw" : "schutz-fenster"); }
      else { P.planen(); B.toast(B.fehlerText(f), null, true); }
    });
  }

  /** Was am ersten Feld fehlt (oder null). */
  function regelFehler(pw) {
    var n = laenge(pw);
    if (!n) return null;
    if (n < MIN || !String(pw).trim()) return t("schutz.zuKurz");
    if (n > MAX) return t("schutz.zuLang");
    return null;
  }

  function oeffnen(d, art) {
    var s = (d.kopf || {}).websiteSchutz;
    P.setze({ schutzDlg: { id: d.id, art: art, pw: "", pw2: "", vorschlag: null, kurz: !!(s && s.kurzZeigen), laeuft: false, fehler: null } });
    B.fokus(art === "entfernen" ? "schutz-fenster-zu" : "schutz-pw");
  }

  function passwortFenster(d, x) {
    var neu = x.art === "setzen", nachziehen = !neu && !!((d.kopf || {}).websiteSchutz || {}).neuSetzen;
    var regel = regelFehler(x.pw), ungleich = x.pw2 && x.pw !== x.pw2 ? t("schutz.ungleich") : null;
    var serverFehler = x.fehler ? B.fehlerText(x.fehler) : null;
    var amFeld = x.fehler && x.fehler.details && x.fehler.details.feld === "passwort";
    var bereit = laenge(x.pw) >= MIN && !regel && x.pw === x.pw2 && !x.laeuft;
    var zurueck = neu ? "schutz-setzen" : "schutz-aendern";
    function abschicken(e) {
      if (e) e.preventDefault();
      if (!bereit) return;
      var arg = { passwort: x.pw };
      if (neu || x.kurz !== !!((d.kopf || {}).websiteSchutz || {}).kurzZeigen) arg.kurzZeigen = !!x.kurz;
      senden(d, arg, t(neu ? "schutz.toastNeu" : nachziehen ? "schutz.toastNeuGesetzt" : "schutz.toastAendern"));
    }
    function vorschlagen() {
      x.vorschlag = vorschlag(); x.pw = x.pw2 = x.vorschlag; x.fehler = null; P.planen();
    }
    // Die Knöpfe stehen im Fuß des Fensters, außerhalb des Formulars: Enter in einem Feld schickt ab.
    function enter(e) { if (e.key === "Enter") abschicken(e); }
    var fehler1 = regel || (amFeld ? serverFehler : null);
    return B.fenster({
      k: "schutz-fenster", icon: "lock-simple", breite: "520px",
      titel: t(neu ? "schutz.dlgNeu" : nachziehen ? "schutz.neuSetzen" : "schutz.dlgAendern"),
      beschreibung: t(neu ? "schutz.dlgText" : nachziehen ? "schutz.dlgNeuSetzenText" : "schutz.dlgAendernText"),
      onSchliessen: function () { zu(zurueck); },
      inhalt: h("form", { class: "sch-form", "data-k": "schutz-form", onSubmit: abschicken, novalidate: true },
        h("label", { class: "sch-feld" }, h("span", null, t("schutz.pw")),
          h("input", { class: "input", type: "password", autocomplete: "new-password", "data-k": "schutz-pw", value: x.pw, maxlength: String(MAX * 2),
            "aria-invalid": fehler1 ? "true" : null, "aria-describedby": fehler1 ? "schutz-pw-fehler" : "schutz-regel",
            onInput: function (e) { x.pw = e.target.value; x.fehler = null; P.planen(); }, onKeydown: enter })),
        fehler1 ? h("p", { class: "sch-fehler", id: "schutz-pw-fehler" }, fehler1) : h("p", { class: "sch-leise", id: "schutz-regel" }, t("schutz.regel")),
        h("label", { class: "sch-feld" }, h("span", null, t("schutz.pw2")),
          h("input", { class: "input", type: "password", autocomplete: "new-password", "data-k": "schutz-pw2", value: x.pw2,
            "aria-invalid": ungleich ? "true" : null, "aria-describedby": ungleich ? "schutz-pw2-fehler" : null,
            onInput: function (e) { x.pw2 = e.target.value; P.planen(); }, onKeydown: enter })),
        ungleich ? h("p", { class: "sch-fehler", id: "schutz-pw2-fehler" }, ungleich) : null,
        h("div", { class: "sch-knoepfe", "data-align": "start" },
          B.knopf({ icon: "dice-five", text: t("schutz.vorschlag"), k: "schutz-vorschlag", onClick: vorschlagen })),
        x.vorschlag && x.pw === x.vorschlag && x.pw2 === x.vorschlag ? vorschlagHinweis(x.vorschlag, "schutz-vorschlag-text") : null,
        h("label", { class: "sch-haken" },
          h("input", { type: "checkbox", "data-k": "schutz-kurz-wahl", checked: !!x.kurz, onChange: function (e) { x.kurz = !!e.target.checked; P.planen(); } }),
          h("span", null, t("schutz.kurz"), h("br"), h("span", { class: "sch-leise" }, t("schutz.kurzText")))),
        h("p", { class: "sch-leise" }, icon("info"), " ", t("schutz.wirkung")),
        serverFehler && !amFeld ? h("p", { class: "sch-fehler", role: "alert" }, serverFehler) : null),
      fuss: [
        B.knopf({ text: t("schutz.abbrechen"), k: "schutz-abbrechen", onClick: function () { zu(zurueck); } }),
        h("button", { class: "btn btn-primary", type: "button", "data-k": "schutz-speichern", disabled: !bereit || null, onClick: abschicken },
          icon("lock-simple"), t(neu ? "schutz.speichern" : nachziehen ? "schutz.speichernNeu" : "schutz.speichernAendern"))
      ]
    });
  }

  function entfernenFenster(d, x) {
    // Die eine Rückfrage (B.rueckfrage): ein Knopf, der es tut; abgebrochen wird mit Schließen oder Esc.
    return B.rueckfrage({
      k: "schutz-fenster", kJa: "schutz-entfernen-ja", gefahr: true, icon: "lock-simple-open", breite: "480px",
      titel: t("schutz.entfernenFrage"), text: t("schutz.entfernenText"), knopf: t("schutz.entfernenJa"), laeuft: x.laeuft,
      inhalt: [h("p", { class: "sch-leise" }, t("schutz.wirkung")), x.fehler ? h("p", { class: "sch-fehler", role: "alert" }, B.fehlerText(x.fehler)) : null],
      onJa: function () { senden(d, { entfernen: true }, t("schutz.toastEntfernt")); },
      onSchliessen: function () { zu("schutz-entfernen"); }
    });
  }

  function abschnitt(d, o) {
    var k = d.kopf || {}, s = k.websiteSchutz || null, nachziehen = !!(s && s.neuSetzen);
    var darf = !(o && o.nurLesen);
    return h("div", { class: "sch-teil", "data-k": "schutz-teil" },
      h("div", { class: "sch-zeile" },
        o && o.ohneTitel ? null : h("p", { class: "sch-titel" }, t("schutz.titel")),
        h("span", { class: "tag " + (nachziehen ? "tag-accent-2" : s ? "tag-accent" : "tag-neutral") + " sch-zustand", "data-k": "schutz-zustand", tabindex: "-1", "data-an": s ? "1" : null, "data-neu-setzen": nachziehen ? "1" : null },
          icon(nachziehen ? "warning" : s ? "lock-simple" : "lock-simple-open"), t(nachziehen ? "schutz.neu" : s ? "schutz.an" : "schutz.aus"))),
      h("p", { class: "sch-leise" }, t("schutz.erklaerung")),
      nachziehen ? B.hinweis({ art: "warnung", icon: "warning", k: "schutz-neu-hinweis", titel: t("schutz.neu"), text: t("schutz.neuText") }) : null,
      darf ? h("div", { class: "sch-knoepfe", "data-align": "start" }, s ? [
        nachziehen
          ? h("button", { class: "btn btn-primary", type: "button", "data-k": "schutz-aendern", onClick: function () { oeffnen(d, "aendern"); } }, icon("password"), t("schutz.neuSetzen"))
          : B.knopf({ icon: "password", text: t("schutz.aendern"), k: "schutz-aendern", onClick: function () { oeffnen(d, "aendern"); } }),
        B.knopf({ icon: "lock-simple-open", text: t("schutz.entfernen"), k: "schutz-entfernen", gefahr: true, onClick: function () { oeffnen(d, "entfernen"); } })
      ] : B.knopf({ icon: "lock-simple", text: t("schutz.schuetzen"), k: "schutz-setzen", onClick: function () { oeffnen(d, "setzen"); } })) : null,
      s && darf ? h("div", { class: "sch-option" },
        B.schalter(!!s.kurzZeigen, function (an) { senden(d, { kurzZeigen: an }, t(an ? "schutz.toastKurzAn" : "schutz.toastKurzAus")); }, t("schutz.kurz")),
        h("span", null, t("schutz.kurz"), h("span", { class: "sch-leise" }, t("schutz.kurzText")))) : null,
      s && !darf && s.kurzZeigen ? h("p", { class: "sch-leise" }, t("schutz.kurz")) : null,
      h("p", { class: "sch-leise", "data-k": "schutz-wirkung" }, s ? t("schutz.geheim") + " " + t("schutz.wirkung") : t("schutz.wirkung")));
  }

  /** Die Fenster (Setzen, Ändern, Entfernen) auf der Ebene der Seite: Innerhalb der Spalte lägen
   *  sie unter der linken Spalte des Texts. */
  function fenster(d) {
    var x = dlg();
    if (!x || !d || x.id !== d.id) return null;
    return x.art === "entfernen" ? entfernenFenster(d, x) : passwortFenster(d, x);
  }

  function chip(kopf) {
    var s = kopf && kopf.websiteSchutz;
    if (!s) return null;
    if (s.neuSetzen) return h("span", { class: "tag tag-accent-2 sch-chip", "data-k": "tx-schutz", "data-neu-setzen": "1", title: t("schutz.chipNeuTip") }, icon("warning"), t("schutz.chipNeu"));
    return h("span", { class: "tag tag-neutral sch-chip", "data-k": "tx-schutz", title: t("schutz.chipTip") }, icon("lock-simple"), t("schutz.chip"));
  }

  P.schutz = { abschnitt: abschnitt, fenster: fenster, chip: chip };
})();
