/* Publisher · Website › Webspace › Cloudflare Pages (ab 1.2.0, docs/SICHERHEIT.md 6.6).
 *
 * Statt eines Webspace mit SFTP kann eine Website zu Cloudflare Pages gehen; sie hat immer nur eines von
 * beiden. Solange keines verbunden ist, wählt man auf Website › Webspace oben das Ziel. Für Cloudflare
 * braucht es drei Angaben: Konto-ID, Projekt und API-Token. Danach überträgt „Veröffentlichen“ jede
 * Änderung von selbst, wie beim Webspace.
 *
 * website_webspace.js zeigt die Teile hier (P.cloudflare) und reicht ihnen c: {w (webspace_lesen), s (die
 * Website), laeuft (der Befehl, der gerade läuft), fehler, schrittBefehl(schritt, name, args), knopf, feld,
 * fortschritt, uebertragen, gleich (eine vorhandene Veröffentlichung gleich übertragen), fehlerVon,
 * frage(name)}.
 *
 * Befehle (src/schaufenster/cloudflare.rs; docs/BEFEHLE.md › Cloudflare Pages):
 *  webspace_lesen → cloudflare: {konto, projekt, adresse, domains, verbunden, online, oeffentlich, domainFehlt,
 *    tokenGemerkt} oder null
 *  cloudflare_verbinden {konto, projekt, token?, anlegen?, ersetzen?} → {cloudflare, angelegt};
 *    424 cloudflare_projekt_fehlt (dann mit anlegen), 409 cloudflare_belegt (dann mit ersetzen)
 *  cloudflare_trennen → {getrennt}
 * Kein Befehl liefert das Token. Das Feld leert sich nach jedem Versuch; nur solange eine der beiden
 * Rückfragen offen ist, hält die Seite es für den zweiten Versuch. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("wcf", {
    de: {
      ziel: "Wohin geht deine Website?", zielText: "„Veröffentlichen“ überträgt danach jede Änderung von selbst.",
      sftp: "Webspace mit SFTP", sftpText: "Gewöhnlicher Webspace bei einem Hoster. Mit Kontaktformular.",
      cloudflare: "Cloudflare Pages", cloudflareText: "Mit einem Konto bei Cloudflare, ohne eigenen Webspace. Ohne Kontaktformular.",
      titel: "Cloudflare Pages verbinden",
      konto: "Konto-ID", kontoHilfe: "32 Zeichen, bei Cloudflare unter „Workers und Pages“ als „Account ID“. Die Adresse der Seite aus dem Browser geht auch.",
      projekt: "Projekt", projektHilfe: "Etwa meine-website. Gibt es das Projekt noch nicht, legt Publisher es auf Wunsch an.",
      token: "API-Token", tokenHilfe: "Lege es bei Cloudflare unter „Mein Profil › API-Token“ an, mit nur einem Recht: Konto, Cloudflare Pages, Bearbeiten. Publisher merkt es sich im Schlüsselbund dieses Rechners.",
      tokenBleibt: "Leer lassen, dann gilt das gemerkte Token.", verbinden: "Verbinden",
      ohne: "Anders als auf einem Webspace gibt es dort kein Kontaktformular, kein Passwort für die ganze Website und keine Notfallsicherung. Einzelne Beiträge und Seiten lassen sich auch dort mit einem Passwort verschlüsseln.",
      fehlt: "Das Projekt „{p}“ gibt es noch nicht", fehltText: "Publisher kann es in deinem Konto bei Cloudflare anlegen.", anlegen: "Projekt anlegen",
      belegt: "Dort steht schon eine Website", ersetzen: "Ersetzen und verbinden",
      verbunden: "Mit Cloudflare verbunden.", nochNicht: "Mit Cloudflare verbunden, noch nicht online", nochNichtText: "Veröffentliche die Website, dann überträgt Publisher sie.",
      domain: "{a} zeigt noch nicht auf diese Website", domainText: "Besucher erreichen sie bis dahin unter {p}. Trage {a} bei Cloudflare im Projekt unter „Benutzerdefinierte Domänen“ ein. Publisher merkt es bei der nächsten Übertragung.",
      tokenFehlt: "Das API-Token fehlt auf diesem Rechner", tokenFehltText: "Ohne das Token kann Publisher nichts übertragen. Gib es noch einmal ein.",
      einzeln: "Projekt {p}, Konto {k}", text: "Cloudflare bekommt nur, was sich geändert hat, und schaltet die neue Website als Ganzes um. Die vorige Fassung löscht Publisher dort, damit nichts Zurückgezogenes erreichbar bleibt.",
      trennen: "Cloudflare trennen", trennenFrage: "Cloudflare trennen?", trennenText: "Publisher vergisst Konto und Projekt und entfernt das API-Token aus dem Schlüsselbund. Bei Cloudflare bleibt alles, auch die Website. Brauchst du das Token nicht mehr, lösche es dort unter „Mein Profil › API-Token“.",
      getrennt: "Cloudflare getrennt.",
      f_cloudflare_token: "Cloudflare lehnt das API-Token ab. Lege ein neues an und verbinde neu.", f_cloudflare_token_fehlt: "Das API-Token fehlt im Schlüsselbund dieses Rechners.",
      f_cloudflare_projekt_fehlt: "Das Projekt gibt es bei Cloudflare nicht mehr.", f_cloudflare_nicht_erreichbar: "Cloudflare war nicht erreichbar.", f_cloudflare_zeit: "Cloudflare hat nicht rechtzeitig geantwortet.",
      f_cloudflare_zertifikat: "Das Zertifikat von Cloudflare war nicht gültig. Publisher hat nichts gesendet.", f_cloudflare_antwort: "Cloudflare hat anders geantwortet als erwartet.",
      f_cloudflare_abgelehnt: "Cloudflare hat die Übertragung abgelehnt.", f_cloudflare_gescheitert: "Cloudflare konnte die neue Website nicht umschalten. Besucher sehen die vorige.",
      f_cloudflare_zu_gross: "Eine Datei ist größer als 25 MiB. Das nimmt Cloudflare Pages nicht an.", f_cloudflare_zu_viele: "Die Website hat mehr Dateien, als dein Konto bei Cloudflare erlaubt."
    },
    en: {
      ziel: "Where does your website go?", zielText: "After that, “Publish” transfers every change by itself.",
      sftp: "Web space with SFTP", sftpText: "Ordinary web space at a hosting provider. With contact form.",
      cloudflare: "Cloudflare Pages", cloudflareText: "With a Cloudflare account, without web space of your own. Without contact form.",
      titel: "Connect Cloudflare Pages",
      konto: "Account ID", kontoHilfe: "32 characters, in Cloudflare under “Workers & Pages” as “Account ID”. The address of that page from your browser works too.",
      projekt: "Project", projektHilfe: "For example my-website. If the project does not exist yet, Publisher can create it.",
      token: "API token", tokenHilfe: "Create it in Cloudflare under “My Profile › API Tokens” with a single permission: Account, Cloudflare Pages, Edit. Publisher keeps it in this computer’s keychain.",
      tokenBleibt: "Leave empty to keep using the saved token.", verbinden: "Connect",
      ohne: "Unlike on web space, there is no contact form there, no password for the whole website and no emergency backup. Individual posts and pages can still be encrypted with a password.",
      fehlt: "The project “{p}” does not exist yet", fehltText: "Publisher can create it in your Cloudflare account.", anlegen: "Create project",
      belegt: "There is already a website there", ersetzen: "Replace and connect",
      verbunden: "Connected to Cloudflare.", nochNicht: "Connected to Cloudflare, not online yet", nochNichtText: "Publish the website and Publisher transfers it.",
      domain: "{a} does not point to this website yet", domainText: "Until then visitors reach it at {p}. Add {a} to the project in Cloudflare under “Custom domains”. Publisher notices it with the next transfer.",
      tokenFehlt: "The API token is missing on this computer", tokenFehltText: "Without the token, Publisher cannot transfer anything. Enter it again.",
      einzeln: "Project {p}, account {k}", text: "Cloudflare only receives what has changed and switches to the new website as a whole. Publisher deletes the previous version there, so that nothing you have withdrawn stays reachable.",
      trennen: "Disconnect Cloudflare", trennenFrage: "Disconnect Cloudflare?", trennenText: "Publisher forgets the account and project and removes the API token from the keychain. Everything stays at Cloudflare, including the website. If you no longer need the token, delete it there under “My Profile › API Tokens”.",
      getrennt: "Cloudflare disconnected.",
      f_cloudflare_token: "Cloudflare rejects the API token. Create a new one and connect again.", f_cloudflare_token_fehlt: "The API token is missing from this computer’s keychain.",
      f_cloudflare_projekt_fehlt: "The project no longer exists at Cloudflare.", f_cloudflare_nicht_erreichbar: "Cloudflare could not be reached.", f_cloudflare_zeit: "Cloudflare did not answer in time.",
      f_cloudflare_zertifikat: "Cloudflare’s certificate was not valid. Publisher sent nothing.", f_cloudflare_antwort: "Cloudflare answered differently than expected.",
      f_cloudflare_abgelehnt: "Cloudflare rejected the transfer.", f_cloudflare_gescheitert: "Cloudflare could not switch to the new website. Visitors see the previous one.",
      f_cloudflare_zu_gross: "A file is larger than 25 MiB. Cloudflare Pages does not accept that.", f_cloudflare_zu_viele: "The website has more files than your Cloudflare account allows."
    },
    fr: {
      ziel: "Où va ton site ?", zielText: "Ensuite, « Publier » transfère chaque modification tout seul.",
      sftp: "Hébergement avec SFTP", sftpText: "Hébergement ordinaire chez un hébergeur. Avec formulaire de contact.",
      cloudflare: "Cloudflare Pages", cloudflareText: "Avec un compte Cloudflare, sans hébergement à soi. Sans formulaire de contact.",
      titel: "Connecter Cloudflare Pages",
      konto: "ID de compte", kontoHilfe: "32 caractères, chez Cloudflare sous « Workers et Pages » comme « Account ID ». L’adresse de cette page dans le navigateur convient aussi.",
      projekt: "Projet", projektHilfe: "Par exemple mon-site. Si le projet n’existe pas encore, Publisher peut le créer.",
      token: "Jeton d’API", tokenHilfe: "Crée-le chez Cloudflare sous « Mon profil › Jetons d’API » avec une seule autorisation : Compte, Cloudflare Pages, Modifier. Publisher le garde dans le trousseau de cet ordinateur.",
      tokenBleibt: "Laisser vide pour garder le jeton enregistré.", verbinden: "Connecter",
      ohne: "Contrairement à un hébergement, il n’y a là ni formulaire de contact, ni mot de passe pour tout le site, ni sauvegarde de secours. Les articles et pages peuvent tout de même être chiffrés un par un avec un mot de passe.",
      fehlt: "Le projet « {p} » n’existe pas encore", fehltText: "Publisher peut le créer dans ton compte Cloudflare.", anlegen: "Créer le projet",
      belegt: "Il y a déjà un site à cet endroit", ersetzen: "Remplacer et connecter",
      verbunden: "Connecté à Cloudflare.", nochNicht: "Connecté à Cloudflare, pas encore en ligne", nochNichtText: "Publie le site, Publisher le transfère ensuite.",
      domain: "{a} ne mène pas encore à ce site", domainText: "D’ici là, les visiteurs le trouvent à l’adresse {p}. Ajoute {a} au projet chez Cloudflare sous « Domaines personnalisés ». Publisher le remarque au prochain transfert.",
      tokenFehlt: "Le jeton d’API manque sur cet ordinateur", tokenFehltText: "Sans le jeton, Publisher ne peut rien transférer. Saisis-le à nouveau.",
      einzeln: "Projet {p}, compte {k}", text: "Cloudflare ne reçoit que ce qui a changé et passe au nouveau site en une seule fois. Publisher y supprime la version précédente, pour que rien de retiré ne reste accessible.",
      trennen: "Déconnecter Cloudflare", trennenFrage: "Déconnecter Cloudflare ?", trennenText: "Publisher oublie le compte et le projet et retire le jeton d’API du trousseau. Tout reste chez Cloudflare, y compris le site. Si tu n’as plus besoin du jeton, supprime-le là-bas sous « Mon profil › Jetons d’API ».",
      getrennt: "Cloudflare déconnecté.",
      f_cloudflare_token: "Cloudflare refuse le jeton d’API. Crée-en un nouveau et reconnecte-toi.", f_cloudflare_token_fehlt: "Le jeton d’API manque dans le trousseau de cet ordinateur.",
      f_cloudflare_projekt_fehlt: "Le projet n’existe plus chez Cloudflare.", f_cloudflare_nicht_erreichbar: "Cloudflare était injoignable.", f_cloudflare_zeit: "Cloudflare n’a pas répondu à temps.",
      f_cloudflare_zertifikat: "Le certificat de Cloudflare n’était pas valide. Publisher n’a rien envoyé.", f_cloudflare_antwort: "Cloudflare a répondu autrement que prévu.",
      f_cloudflare_abgelehnt: "Cloudflare a refusé le transfert.", f_cloudflare_gescheitert: "Cloudflare n’a pas pu passer au nouveau site. Les visiteurs voient le précédent.",
      f_cloudflare_zu_gross: "Un fichier dépasse 25 Mio. Cloudflare Pages ne l’accepte pas.", f_cloudflare_zu_viele: "Le site a plus de fichiers que ton compte Cloudflare n’en autorise."
    },
    es: {
      ziel: "¿Adónde va tu sitio web?", zielText: "Después, «Publicar» transfiere cada cambio por sí solo.",
      sftp: "Alojamiento con SFTP", sftpText: "Alojamiento corriente de un proveedor. Con formulario de contacto.",
      cloudflare: "Cloudflare Pages", cloudflareText: "Con una cuenta de Cloudflare, sin alojamiento propio. Sin formulario de contacto.",
      titel: "Conectar Cloudflare Pages",
      konto: "ID de cuenta", kontoHilfe: "32 caracteres, en Cloudflare en «Workers y Pages» como «Account ID». También sirve la dirección de esa página en el navegador.",
      projekt: "Proyecto", projektHilfe: "Por ejemplo mi-sitio. Si el proyecto aún no existe, Publisher puede crearlo.",
      token: "Token de API", tokenHilfe: "Créalo en Cloudflare en «Mi perfil › Tokens de API» con un solo permiso: Cuenta, Cloudflare Pages, Editar. Publisher lo guarda en el llavero de este ordenador.",
      tokenBleibt: "Dejar vacío para seguir con el token guardado.", verbinden: "Conectar",
      ohne: "A diferencia de un alojamiento, allí no hay formulario de contacto, ni contraseña para todo el sitio, ni copia de emergencia. Las entradas y páginas sueltas sí se pueden cifrar con una contraseña.",
      fehlt: "El proyecto «{p}» aún no existe", fehltText: "Publisher puede crearlo en tu cuenta de Cloudflare.", anlegen: "Crear proyecto",
      belegt: "Allí ya hay un sitio web", ersetzen: "Reemplazar y conectar",
      verbunden: "Conectado con Cloudflare.", nochNicht: "Conectado con Cloudflare, aún no está en línea", nochNichtText: "Publica el sitio y Publisher lo transfiere.",
      domain: "{a} aún no lleva a este sitio", domainText: "Hasta entonces, los visitantes lo encuentran en {p}. Añade {a} al proyecto en Cloudflare en «Dominios personalizados». Publisher lo nota en la próxima transferencia.",
      tokenFehlt: "Falta el token de API en este ordenador", tokenFehltText: "Sin el token, Publisher no puede transferir nada. Introdúcelo de nuevo.",
      einzeln: "Proyecto {p}, cuenta {k}", text: "Cloudflare solo recibe lo que ha cambiado y pasa al nuevo sitio de una vez. Publisher elimina allí la versión anterior, para que nada retirado siga accesible.",
      trennen: "Desconectar Cloudflare", trennenFrage: "¿Desconectar Cloudflare?", trennenText: "Publisher olvida la cuenta y el proyecto y quita el token de API del llavero. En Cloudflare se queda todo, también el sitio. Si ya no necesitas el token, elimínalo allí en «Mi perfil › Tokens de API».",
      getrennt: "Cloudflare desconectado.",
      f_cloudflare_token: "Cloudflare rechaza el token de API. Crea uno nuevo y conecta de nuevo.", f_cloudflare_token_fehlt: "Falta el token de API en el llavero de este ordenador.",
      f_cloudflare_projekt_fehlt: "El proyecto ya no existe en Cloudflare.", f_cloudflare_nicht_erreichbar: "No se pudo acceder a Cloudflare.", f_cloudflare_zeit: "Cloudflare no respondió a tiempo.",
      f_cloudflare_zertifikat: "El certificado de Cloudflare no era válido. Publisher no envió nada.", f_cloudflare_antwort: "Cloudflare respondió de forma distinta a la esperada.",
      f_cloudflare_abgelehnt: "Cloudflare rechazó la transferencia.", f_cloudflare_gescheitert: "Cloudflare no pudo pasar al nuevo sitio. Los visitantes ven el anterior.",
      f_cloudflare_zu_gross: "Un archivo supera los 25 MiB. Cloudflare Pages no lo acepta.", f_cloudflare_zu_viele: "El sitio tiene más archivos de los que permite tu cuenta de Cloudflare."
    }
  });

  // form: die Eingaben; gewaehlt: das gewählte Ziel vor dem Verbinden („sftp“ oder „cloudflare“); aendern: das Formular
  // einer bestehenden Verbindung ist offen.
  var C = { form: null, gewaehlt: null, aendern: false };

  /** Das Ziel vor dem Verbinden; ohne eigene Wahl der Webspace, denn nur er kann alles. */
  function gewaehlt() { return C.gewaehlt || "sftp"; }
  function wahl(c) {
    var an = gewaehlt();
    return h("fieldset", { class: "wcf-wahl", "data-k": "wcf-wahl", disabled: c.laeuft ? true : null },
      h("legend", { class: "web-h2" }, t("wcf.ziel")),
      h("p", { class: "web-p" }, t("wcf.zielText")),
      h("div", { class: "wcf-ziele" }, ["sftp", "cloudflare"].map(function (x) {
        return h("label", { class: "wcf-ziel", "data-an": an === x ? "1" : null },
          h("input", { type: "radio", name: "wcf-ziel", value: x, checked: an === x, "data-k": "wcf-ziel-" + x, onChange: function () { C.gewaehlt = x; c.vergessen(); P.planen(); } }),
          h("span", null, h("b", null, t("wcf." + x)), h("span", { class: "wsp-hilfe" }, t(x === "sftp" ? "wcf.sftpText" : "wcf.cloudflareText"))));
      })));
  }

  function form(c) {
    var v = c.w.cloudflare;
    if (!C.form) C.form = { konto: (v && v.konto) || "", projekt: (v && v.projekt) || "", token: "" };
    return C.form;
  }
  /** Verbinden; `mehr` ist die Antwort auf eine der beiden Rückfragen ({anlegen} oder {ersetzen}). */
  function verbinden(c, mehr) {
    var f = form(c), args = Object.assign({ konto: f.konto.trim(), projekt: f.projekt.trim() }, mehr || {});
    if (f.token.trim()) args.token = f.token.trim();
    c.schrittBefehl("cloudflare", "cloudflare_verbinden", args).then(function () {
      C.form = null; C.aendern = false; C.gewaehlt = null;
      B.toast(t("wcf.verbunden"));
      c.gleich();
    }, function (x) {
      // Nur für den zweiten Versuch nach einer Rückfrage bleibt das Token in der Seite.
      if (!x || ["cloudflare_projekt_fehlt", "cloudflare_belegt"].indexOf(x.code) < 0) f.token = "";
      P.planen();
    });
  }
  function formular(c) {
    var f = form(c), fx = c.fehler && c.fehler.schritt === "cloudflare" ? c.fehler : null, nur = c.laeuft ? true : null, v = c.w.cloudflare;
    var frage = fx && ["cloudflare_projekt_fehlt", "cloudflare_belegt"].indexOf(fx.code) >= 0 ? fx.code : null;
    var feldFehler = fx && !frage ? (fx.details || {}).feld : null;
    function feld(id, wert, hilfe, o) {
      return P.webspace.teile.feld({ k: "wcf" }, id, t("wcf." + id), Object.assign({ class: "input", value: wert, autocapitalize: "none", autocomplete: "off", spellcheck: "false", readonly: nur,
        onInput: function (e) { f[id] = e.target.value; } }, o), hilfe, feldFehler === id ? fx.text : null);
    }
    return h("form", { class: "wsp-raster wcf-form", "data-k": "wcf-form", novalidate: true, autocomplete: "off", onSubmit: function (e) { e.preventDefault(); verbinden(c); } },
      feld("konto", f.konto, t("wcf.kontoHilfe"), { maxlength: "200" }),
      feld("projekt", f.projekt, t("wcf.projektHilfe"), { maxlength: "58" }),
      h("div", { class: "wcf-breit" }, feld("token", f.token, t("wcf.tokenHilfe") + (v && v.tokenGemerkt ? " " + t("wcf.tokenBleibt") : ""), { type: "password", maxlength: "512" })),
      fx && !frage && !feldFehler ? h("p", { class: "wsp-fehler wcf-breit", role: "alert", "data-k": "wcf-fehler" }, icon("warning-circle"), h("span", null, fx.text)) : null,
      frage ? h("div", { class: "wsp-warnung wcf-breit", role: "alert", "data-k": "wcf-frage" },
        h("b", null, t(frage === "cloudflare_belegt" ? "wcf.belegt" : "wcf.fehlt", { p: f.projekt.trim() })),
        h("p", null, frage === "cloudflare_belegt" ? fx.text : t("wcf.fehltText")),
        h("div", { class: "wsp-knoepfe" }, c.knopf(t(frage === "cloudflare_belegt" ? "wcf.ersetzen" : "wcf.anlegen"), "wcf-frage-ja", function () { verbinden(c, frage === "cloudflare_belegt" ? { ersetzen: true } : { anlegen: true }); },
          { primaer: frage !== "cloudflare_belegt", gefahr: frage === "cloudflare_belegt", icon: "check" }))) : null,
      h("div", { class: "wsp-knoepfe" },
        c.knopf(t("wcf.verbinden"), "wcf-verbinden", null, { submit: true, primaer: !frage, icon: c.laeuft === "cloudflare_verbinden" ? "circle-notch" : "plugs-connected" }),
        v ? c.knopf(t("wsp.abbrechen"), "wcf-abbrechen", function () { C.aendern = false; C.form = null; c.vergessen(); P.planen(); }) : null));
  }
  /** Solange kein Ziel verbunden ist: das Formular unter der Wahl. */
  function einrichtung(c) {
    return h("section", { class: "wsp-einrichtung", "aria-labelledby": "wcf-titel", "data-k": "wcf-einrichtung" },
      h("h2", { class: "web-h2", id: "wcf-titel" }, t("wcf.titel")),
      h("p", { class: "web-p" }, t("wcf.ohne")), formular(c));
  }

  /** Genau eine Meldung, wie auf der Statuskarte des Webspace; null, wenn alles in Ordnung ist. */
  function meldung(c) {
    var v = c.w.cloudflare, u = c.w.letzteUebertragung;
    if (!v.tokenGemerkt) return { k: "wcf-meldung-token", titel: t("wcf.tokenFehlt"), text: t("wcf.tokenFehltText"), link: { text: t("wsp.aendern"), onClick: function () { C.aendern = true; P.planen(); }, k: "wcf-meldung-aendern", symbol: false } };
    if (u && u.fehler && u.begonnen > v.verbunden) return { k: "wcf-meldung-gescheitert", titel: t("wsp.gescheitert", { z: P.zeit(u.begonnen) }), text: c.fehlerVon(u.fehler), link: { text: t("wsp.nochmal"), onClick: c.uebertragen, k: "wcf-meldung-nochmal", symbol: false } };
    if (!v.online) return { k: "wcf-meldung-nie", titel: t("wcf.nochNicht"), text: t("wcf.nochNichtText") };
    if (v.domainFehlt) { var a = (c.s && c.s.adresse) || ""; return { k: "wcf-meldung-domain", titel: t("wcf.domain", { a: a }), text: t("wcf.domainText", { a: a, p: v.adresse }) }; }
    return null;
  }
  /** Verbunden: wo die Website steht, was zu tun ist, und darunter die Verbindung. */
  function karte(c) {
    var v = c.w.cloudflare, lauf = c.w.fortschritt, m = lauf ? null : meldung(c);
    return [h("section", { class: "wsp-karte", "data-k": "wcf-karte", "data-stufe": m ? "gelb" : "gruen", "aria-labelledby": "wcf-karte-titel" },
      h("p", { class: "wsp-karte-kopf" }, icon(m ? "warning" : "check-circle"), h("b", { id: "wcf-karte-titel", "data-k": "wcf-karte-titel" }, v.online ? t("wsp.stOnline", { a: v.oeffentlich }) : t("wcf.cloudflare"))),
      v.online ? h("p", { class: "wsp-meta", "data-k": "wcf-karte-zeiten" }, t("wsp.stHochgeladen", { z: P.zeit(v.online, "relativ") })) : null,
      lauf ? c.fortschritt(lauf) : null,
      m ? B.hinweis({ icon: "warning-circle", art: "warnung", k: m.k, titel: m.titel, text: m.text || null, link: m.link || null }) : null),
    h("section", { class: "web-abschnitt wsp-abschnitt", "aria-labelledby": "wcf-verbindung-titel", "data-k": "wcf-verbindung" },
      h("h2", { class: "web-h2", id: "wcf-verbindung-titel" }, t("wcf.cloudflare")),
      h("p", { class: "wsp-meta wcf-angaben", "data-k": "wcf-angaben" }, t("wcf.einzeln", { p: v.projekt, k: v.konto })),
      h("p", { class: "web-p" }, t("wcf.text") + " " + t("wcf.ohne")),
      C.aendern ? formular(c) : h("div", { class: "wsp-knoepfe" },
        v.online ? c.knopf(t("wsp.erneut"), "wcf-erneut", c.uebertragen, { icon: "arrows-clockwise", aus: !!lauf }) : null,
        c.knopf(t("wsp.aendern"), "wcf-aendern", function () { C.aendern = true; C.form = null; P.planen(); }, { icon: "pencil-simple" }),
        c.knopf(t("wcf.trennen"), "wcf-trennen", function () { c.frage("cloudflare"); }, { gefahr: true, icon: "plugs" })))];
  }
  function trennenDialog(c, zu) {
    return B.rueckfrage({ k: "wcf-trennen-frage", kJa: "wcf-trennen-ja", gefahr: true, icon: "plugs", titel: t("wcf.trennenFrage"), text: t("wcf.trennenText"), knopf: t("wcf.trennen"), onSchliessen: zu, onJa: function () {
      zu(); C.form = null; C.aendern = false; C.gewaehlt = null;
      c.schrittBefehl("trennen", "cloudflare_trennen").then(function () { B.toast(t("wcf.getrennt")); }, B.fehlerToast);
    } });
  }

  P.stil("wcf", [
    ".wcf-wahl{border:0;margin:0;padding:0;min-width:0;display:flex;flex-direction:column;gap:12px}",
    ".wcf-wahl>legend{padding:0;margin-bottom:12px}",
    ".wcf-ziele{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,260px),1fr));gap:12px}",
    ".wcf-ziel{display:flex;gap:12px;align-items:flex-start;padding:14px 16px;border:1px solid var(--pub-border);border-radius:var(--radius-lg);background:var(--pub-surface);cursor:pointer;font-size:14px}",
    ".wcf-ziel:hover{background:var(--pub-hover-bg)}",
    ".wcf-ziel[data-an]{border-color:var(--pub-accent);background:var(--pub-selected-bg)}",
    ".wcf-ziel>input{flex:none;margin:3px 0 0;accent-color:var(--pub-accent)}",
    ".wcf-ziel>span{display:flex;flex-direction:column;gap:4px;min-width:0}",
    ".wcf-breit{grid-column:1/-1}",
    ".wcf-angaben{margin:0;overflow-wrap:anywhere}"
  ].join("\n"));

  P.cloudflare = {
    gewaehlt: gewaehlt, wahl: wahl, einrichtung: einrichtung, karte: karte, meldung: meldung, trennenDialog: trennenDialog,
    /** Beim Betreten der Seite: Eingaben und offene Rückfragen vergessen. */
    betreten: function () { C.form = null; C.aendern = false; }
  };
})();
