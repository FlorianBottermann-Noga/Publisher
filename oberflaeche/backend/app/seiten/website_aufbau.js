/* Publisher · Website: Logo und Fuß (Website › Aussehen) und der Hinweis auf fehlende Pflichtangaben im
 * Fenster „Veröffentlichen“. Das Menü der Website zeigt und ordnet website_seiten.js (Website › Seiten);
 * gelesen und geschrieben wird es hier, weil Menü, Kopf und Fuß ein gemeinsamer Stand sind („Schreiben“).
 * P.websiteAufbau.logo(s), .fuss(s), .pflicht(v), .aufbau(s), .menueSetzen(s, liste, ansage). Alles gehört
 * zum Entwurf und wird mit der nächsten Veröffentlichung öffentlich; nach jeder gespeicherten Änderung lädt
 * die Vorschau neben den Abschnitten neu (P.websiteVorschauNeu, website.js).
 *
 * Befehle (Formen wie src/website/aufbau.rs, menue.rs, rahmen.rs):
 *  website_lesen → {…, aufbau: Aufbau}
 *   Aufbau = {menue: [Eintrag], rahmen: Rahmen, pflicht: [Pflicht]}
 *   Eintrag = {id (der Seite oder "suche"), titel, zeigen, zustand: "ok"|"unveroeffentlicht"|"geschuetzt"}
 *     Im Menü stehen alle Seiten außer Startseite, Impressum und Datenschutzerklärung, dazu die
 *     Suche; eine neue Seite steht von selbst hinter den anderen (vor einer Suche, die zuletzt steht). Unveröffentlichte und geschützte Seiten
 *     erscheinen nicht.
 *   Rahmen = {logo: Logo|null, impressum, datenschutz (Website › Angaben), sozial: [{plattform, url}],
 *             plattformen: [{kennung, name}], kontaktZeigen}
 *   Logo = {sha256, typ, breite, hoehe, adresse} (/api/website/logo/<sha256>; die Datei des Betreibers
 *          ohne Metadaten, typ: image/png|jpeg|webp|gif, nichts zugeschnitten oder verkleinert)
 *   Pflicht = {art: "impressum"|"datenschutz"|"nutzungsbedingungen", zustand: "fehlt"|"geloescht"|"geschuetzt"|"platzhalter"|"ungueltig"}
 *  website_menue_setzen {reihenfolge: [id], aus: [id]} → Aufbau
 *  website_rahmen_setzen {sozial?, kontaktZeigen?} → Aufbau (impressum?, datenschutz?: Website › Angaben)
 *  POST /api/website/logo (multipart: bild) → {rahmen: {logo}} · website_logo_entfernen → Aufbau
 *  website_veroeffentlichung → {…, pflicht: [Pflicht]} (sperrt nichts)
 * Social-Media-Links nur mit https://. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("webn", {
    de: {
      nachOben: "Nach oben",
      logo: "Logo", logoText: "Erscheint statt des Namens oben auf jeder Seite, so groß wie die Datei (PNG, JPEG, WebP oder GIF bis 15 MB). Publisher übernimmt sie, wie sie ist, nur ohne Metadaten.", logoOhne: "Kein Logo. Die Website zeigt ihren Namen.",
      logoHoch: "Logo hochladen", logoErsetzen: "Anderes Bild", logoEntfernen: "Entfernen",
      laedtHoch: "Wird hochgeladen … {p} %", logoGesetzt: "Logo gespeichert.", logoWeg: "Logo entfernt.", logoVorschau: "Vorschau des Logos",
      fussText: "Im Fuß jeder Seite stehen „© {jahr} {name}“ und die Links zu den rechtlichen Seiten aus Website › Angaben.",
      kontakt: "E-Mail und Telefon im Fuß", kontaktText: "Aus Website › Angaben: {l}.", kontaktOhne: "Unter Website › Angaben fehlt noch die E-Mail-Adresse.", kontaktAn: "E-Mail und Telefon erscheinen im Fuß.", kontaktAus: "Keine Kontaktangaben im Fuß.",
      sozial: "Profile", sozialText: "Links zu Profilen in sozialen Medien, als eigene Symbole ohne Skripte und ohne Verbindung zur Plattform, bis jemand klickt. Nur Adressen mit https://.",
      plattform: "Plattform", urlFeld: "Adresse", sozialNeu: "Link hinzufügen", sozialLeer: "Noch keine Links.", sozialEntfernen: "Link entfernen",
      gespeichert: "Gespeichert. Wirkt mit der nächsten Veröffentlichung.",
      pflichtText: "Impressum und Datenschutzerklärung gehören auf jede Seite. Veröffentlichen geht trotzdem.", pflichtLink: "Jetzt festlegen",
      p_fehlt: "{a}: nicht festgelegt.", p_geloescht: "{a}: Die gewählte Seite gibt es nicht mehr.", p_geschuetzt: "{a}: Die gewählte Seite ist verschlüsselt.", p_ungueltig: "{a}: Die Adresse ist ungültig.", p_platzhalter: "{a}: Deine Angaben fehlen noch.",
      ae_menue: "Menü geändert", ae_rahmen: "Logo oder Fuß geändert", ae_favicon: "Favicon geändert", ae_recht: "Rechtliche Seiten geändert",
      w_impressum: "Impressum", w_datenschutz: "Datenschutzerklärung", w_nutzungsbedingungen: "Nutzungsbedingungen"
    },
    en: {
      nachOben: "Move up",
      logo: "Logo", logoText: "Appears instead of the name at the top of every page, as large as the file (PNG, JPEG, WebP or GIF up to 15 MB). Publisher takes it as it is, only without metadata.", logoOhne: "No logo. The website shows its name.",
      logoHoch: "Upload logo", logoErsetzen: "Another image", logoEntfernen: "Remove",
      laedtHoch: "Uploading … {p} %", logoGesetzt: "Logo saved.", logoWeg: "Logo removed.", logoVorschau: "Preview of the logo",
      fussText: "The footer of every page shows “© {jahr} {name}” and the links to the legal pages from Website › Details.",
      kontakt: "Email and phone in the footer", kontaktText: "From Website › Details: {l}.", kontaktOhne: "The email address is still missing under Website › Details.", kontaktAn: "Email and phone appear in the footer.", kontaktAus: "No contact details in the footer.",
      sozial: "Profiles", sozialText: "Links to social media profiles, as built-in icons without scripts and without contacting the platform until someone clicks. Only addresses with https://.",
      plattform: "Platform", urlFeld: "Address", sozialNeu: "Add link", sozialLeer: "No links yet.", sozialEntfernen: "Remove link",
      gespeichert: "Saved. Takes effect with the next publication.",
      pflichtText: "A legal notice and a privacy policy belong on every page. Publishing still works.", pflichtLink: "Set now",
      p_fehlt: "{a}: not set.", p_geloescht: "{a}: the chosen page no longer exists.", p_geschuetzt: "{a}: the chosen page is encrypted.", p_ungueltig: "{a}: the address is invalid.", p_platzhalter: "{a}: your details are still missing.",
      ae_menue: "Menu changed", ae_rahmen: "Logo or footer changed", ae_favicon: "Favicon changed", ae_recht: "Legal pages changed",
      w_impressum: "Legal notice", w_datenschutz: "Privacy policy", w_nutzungsbedingungen: "Terms of use"
    },
    fr: {
      nachOben: "Monter",
      logo: "Logo", logoText: "Apparaît à la place du nom en haut de chaque page, à la taille du fichier (PNG, JPEG, WebP ou GIF jusqu’à 15 Mo). Publisher le reprend tel quel, seulement sans métadonnées.", logoOhne: "Pas de logo. Le site affiche son nom.",
      logoHoch: "Téléverser le logo", logoErsetzen: "Autre image", logoEntfernen: "Retirer",
      laedtHoch: "Téléversement … {p} %", logoGesetzt: "Logo enregistré.", logoWeg: "Logo retiré.", logoVorschau: "Aperçu du logo",
      fussText: "Le pied de chaque page affiche « © {jahr} {name} » et les liens vers les pages légales de Site web › Informations.",
      kontakt: "E-mail et téléphone dans le pied de page", kontaktText: "Depuis Site web › Informations : {l}.", kontaktOhne: "L’adresse e-mail manque encore sous Site web › Informations.", kontaktAn: "L’e-mail et le téléphone apparaissent dans le pied de page.", kontaktAus: "Pas de coordonnées dans le pied de page.",
      sozial: "Profils", sozialText: "Liens vers des profils sur les réseaux sociaux, en icônes intégrées, sans scripts et sans contacter la plateforme avant un clic. Uniquement des adresses en https://.",
      plattform: "Plateforme", urlFeld: "Adresse", sozialNeu: "Ajouter un lien", sozialLeer: "Pas encore de liens.", sozialEntfernen: "Retirer le lien",
      gespeichert: "Enregistré. Prend effet à la prochaine publication.",
      pflichtText: "Les mentions légales et la politique de confidentialité ont leur place sur chaque page. La publication reste possible.", pflichtLink: "Définir maintenant",
      p_fehlt: "{a} : non défini.", p_geloescht: "{a} : la page choisie n’existe plus.", p_geschuetzt: "{a} : la page choisie est chiffrée.", p_ungueltig: "{a} : l’adresse n’est pas valide.", p_platzhalter: "{a} : tes informations manquent encore.",
      ae_menue: "Menu modifié", ae_rahmen: "Logo ou pied de page modifié", ae_favicon: "Favicon modifié", ae_recht: "Pages légales modifiées",
      w_impressum: "Mentions légales", w_datenschutz: "Politique de confidentialité", w_nutzungsbedingungen: "Conditions d’utilisation"
    },
    es: {
      nachOben: "Subir",
      logo: "Logotipo", logoText: "Aparece en lugar del nombre arriba en cada página, del tamaño del archivo (PNG, JPEG, WebP o GIF hasta 15 MB). Publisher lo toma tal cual, solo sin metadatos.", logoOhne: "Sin logotipo. El sitio muestra su nombre.",
      logoHoch: "Subir logotipo", logoErsetzen: "Otra imagen", logoEntfernen: "Quitar",
      laedtHoch: "Subiendo … {p} %", logoGesetzt: "Logotipo guardado.", logoWeg: "Logotipo quitado.", logoVorschau: "Vista previa del logotipo",
      fussText: "El pie de cada página muestra «© {jahr} {name}» y los enlaces a las páginas legales de Sitio web › Datos.",
      kontakt: "Correo y teléfono en el pie", kontaktText: "De Sitio web › Datos: {l}.", kontaktOhne: "Aún falta la dirección de correo en Sitio web › Datos.", kontaktAn: "El correo y el teléfono aparecen en el pie.", kontaktAus: "Sin datos de contacto en el pie.",
      sozial: "Perfiles", sozialText: "Enlaces a perfiles en redes sociales, como iconos propios sin scripts y sin contactar con la plataforma hasta que alguien hace clic. Solo direcciones con https://.",
      plattform: "Plataforma", urlFeld: "Dirección", sozialNeu: "Añadir enlace", sozialLeer: "Aún no hay enlaces.", sozialEntfernen: "Quitar enlace",
      gespeichert: "Guardado. Surte efecto con la próxima publicación.",
      pflichtText: "El aviso legal y la política de privacidad deben estar en cada página. La publicación sigue siendo posible.", pflichtLink: "Definir ahora",
      p_fehlt: "{a}: sin definir.", p_geloescht: "{a}: la página elegida ya no existe.", p_geschuetzt: "{a}: la página elegida está cifrada.", p_ungueltig: "{a}: la dirección no es válida.", p_platzhalter: "{a}: aún faltan tus datos.",
      ae_menue: "Menú modificado", ae_rahmen: "Logotipo o pie modificado", ae_favicon: "Favicon modificado", ae_recht: "Páginas legales modificadas",
      w_impressum: "Aviso legal", w_datenschutz: "Política de privacidad", w_nutzungsbedingungen: "Condiciones de uso"
    }
  });

  /** Zustand der Ansichten (bleibt beim Neuzeichnen). */
  var Z = { hoch: null, ansage: "", sozialNeu: null };

  function klon(x) { return JSON.parse(JSON.stringify(x)); }
  function leer() { return { menue: [], rahmen: {}, pflicht: [] }; }
  /** Menü, Kopf und Fuß der Website (website_lesen › aufbau). */
  function aufbau(s) {
    if (!s.aufbau || !Array.isArray(s.aufbau.menue)) s.aufbau = leer();
    // Auch eine neue Antwort von website_lesen erhält die noch offenen Änderungen.
    if (ablage && ablage.offen.length) {
      if (ablage.ansichten.indexOf(s.aufbau) < 0) ablage.ansichten.push(s.aufbau);
      zeichnen(ablage);
    }
    return s.aufbau;
  }
  function ansagen(text) { Z.ansage = text; P.planen(); }
  function ansageRegion() { return h("div", { class: "pb-unsichtbar", role: "status", "aria-live": "polite", "data-k": "wa-ansage" }, Z.ansage); }

  // ------------------------------------------------------------ Schreiben
  /* Menü und Kopf und Fuß schreibt immer nur ein Auftrag zugleich. Jüngere Änderungen bleiben über
   * älteren Antworten sichtbar: Gezeichnet wird der zuletzt gespeicherte Aufbau mit allen offenen
   * Änderungen (rahmen: Felder; menue: die ganze Liste). */
  var folge = Promise.resolve(), ablage = null, fassung = 0;
  function zeichnen(a) {
    var rahmen = Object.assign({}, a.gespeichert.rahmen), menue = a.gespeichert.menue;
    a.offen.forEach(function (x) { if (x.rahmen) Object.assign(rahmen, x.rahmen); if (x.menue) menue = x.menue; });
    a.ansichten.forEach(function (v) { v.rahmen = rahmen; v.menue = menue; v.pflicht = a.gespeichert.pflicht; });
  }
  function schreiben(s, auftrag, senden, meldung) {
    var v = aufbau(s), a = ablage;
    if (!a || !a.offen.length) a = ablage = { gespeichert: { menue: klon(v.menue), rahmen: klon(v.rahmen || {}), pflicht: v.pflicht || [] }, offen: [], ansichten: [v] };
    a.offen.push(auftrag); fassung++;
    function erledigt() { a.offen.splice(a.offen.indexOf(auftrag), 1); fassung++; zeichnen(a); P.planen(); }
    zeichnen(a); P.planen();
    var anfrage = folge.then(function () { return senden(auftrag); });
    // Ein abgelehnter Auftrag meldet seinen Fehler, blockiert aber keine spätere Eingabe.
    folge = anfrage.catch(function () {});
    return anfrage.then(function (r) {
      r = r || {};
      // Das Hochladen antwortet nur mit dem Logo.
      if (Array.isArray(r.menue)) a.gespeichert = { menue: r.menue, rahmen: r.rahmen || {}, pflicht: r.pflicht || [] };
      else if (r.rahmen) a.gespeichert.rahmen = Object.assign({}, a.gespeichert.rahmen, r.rahmen);
      erledigt();
      if (meldung !== false) B.toast(meldung || t("webn.gespeichert"));
      B.daten("webVeroeff", "website_veroeffentlichung", {}, true);
      if (P.websiteVorschauNeu) P.websiteVorschauNeu();
      return r;
    }, function (f) { erledigt(); B.fehlerToast(f); throw f; });
  }
  function gelesen(s, stand) {
    // Ein vor oder während einer Änderung gestartetes Lesen nimmt sie nicht zurück, auch wenn seine
    // Antwort erst nach dem letzten Auftrag ankommt.
    if (s && s.aufbau && ablage && (stand !== fassung || ablage.offen.length)) {
      if (ablage.ansichten.indexOf(s.aufbau) < 0) ablage.ansichten.push(s.aufbau);
      zeichnen(ablage);
    }
    return s;
  }
  function rahmenSetzen(s, args, meldung) {
    return schreiben(s, { rahmen: klon(args) }, function (x) { return Verbindung.befehl("website_rahmen_setzen", x.rahmen); }, meldung);
  }

  // ------------------------------------------------------------ Menü
  function menueSetzen(s, liste, ansage) {
    if (ansage) ansagen(ansage);
    return schreiben(s, { menue: liste }, function (x) {
      return Verbindung.befehl("website_menue_setzen", {
        reihenfolge: x.menue.map(function (e) { return e.id; }),
        aus: x.menue.filter(function (e) { return !e.zeigen; }).map(function (e) { return e.id; })
      });
    }, false).catch(function () {});
  }

  // ------------------------------------------------------------ Logo
  function logo(s) {
    var l = (aufbau(s).rahmen || {}).logo, hoch = Z.hoch;
    function laden(datei) {
      if (!datei) return;
      Z.hoch = { p: 0 }; P.planen();
      schreiben(s, {}, function () {
        return Verbindung.hochladen("/api/website/logo", { bild: datei }, function (x) { Z.hoch = { p: x }; P.planen(); });
      }, t("webn.logoGesetzt")).then(function () { Z.hoch = null; P.planen(); }, function () { Z.hoch = null; P.planen(); });
    }
    function weg() {
      schreiben(s, {}, function () { return Verbindung.befehl("website_logo_entfernen", {}); }, t("webn.logoWeg")).catch(function () {});
    }
    return h("div", { class: "wa-logo", "data-k": "wa-logo" },
      h("div", { class: "wa-logo-bild", "data-leer": l ? null : "1" }, l ? h("img", { src: l.adresse, alt: t("webn.logoVorschau"), width: l.breite, height: l.hoehe }) : icon("image", "font-size:28px")),
      h("div", { style: "flex:1;min-width:0;display:flex;flex-direction:column;gap:8px" },
        h("p", { class: "web-p" }, t("webn.logoText")),
        h("span", { class: "wa-klein" }, l ? l.breite + " × " + l.hoehe + " px" : t("webn.logoOhne")),
        hoch ? h("span", { class: "wa-klein", role: "status" }, t("webn.laedtHoch", { p: Math.round((hoch.p || 0) * 100) })) : null,
        h("div", { class: "wa-knoepfe", "data-align": "start" },
          h("label", { class: "btn btn-secondary", style: "cursor:pointer" }, icon("upload-simple"), l ? t("webn.logoErsetzen") : t("webn.logoHoch"),
            h("input", { type: "file", accept: "image/png,image/jpeg,image/webp,image/gif", class: "pb-unsichtbar", "data-k": "wa-logo-datei", onChange: function (e) { var d = e.target.files && e.target.files[0]; e.target.value = ""; laden(d); } })),
          l ? B.knopf({ icon: "trash", text: t("webn.logoEntfernen"), k: "wa-logo-weg", onClick: weg }) : null)));
  }

  // ------------------------------------------------------------ Fuß
  function sozialTeil(s) {
    var r = aufbau(s).rahmen || {}, liste = r.sozial || [], plattformen = r.plattformen || [], neu = Z.sozialNeu;
    function speichern(l) { return rahmenSetzen(s, { sozial: l }); }
    return h("div", { class: "wa-sozial", "data-k": "wa-sozial" },
      liste.length ? h("ul", { class: "wa-sozial-liste" }, liste.map(function (x, i) {
        var p = plattformen.find(function (y) { return y.kennung === x.plattform; }), name = p ? p.name : x.plattform;
        return h("li", null, h("span", { class: "wa-sozial-name" }, name), h("span", { class: "wa-sozial-url" }, x.url),
          B.iknopf({ icon: "arrow-up", titel: t("webn.nachOben"), aus: i === 0, onClick: function () { var l = liste.slice(); l.splice(i - 1, 0, l.splice(i, 1)[0]); speichern(l).catch(function () {}); } }),
          B.iknopf({ icon: "trash", titel: t("webn.sozialEntfernen") + ": " + name, onClick: function () { speichern(liste.filter(function (_, j) { return j !== i; })).catch(function () {}); } }));
      })) : h("p", { class: "wa-klein" }, t("webn.sozialLeer")),
      h("form", { class: "wa-sozial-neu", onSubmit: function (e) {
        e.preventDefault();
        var n = Z.sozialNeu || {};
        if (!n.url) return;
        speichern(liste.concat([{ plattform: n.plattform || (plattformen[0] && plattformen[0].kennung), url: n.url.trim() }])).then(function () { Z.sozialNeu = null; P.planen(); }, function () {});
      } },
        h("select", { class: "input", "aria-label": t("webn.plattform"), "data-k": "wa-sozial-plattform", onChange: function (e) { Z.sozialNeu = Object.assign({}, Z.sozialNeu || {}, { plattform: e.target.value }); } },
          plattformen.map(function (p) { return h("option", { value: p.kennung, selected: neu && neu.plattform === p.kennung || null }, p.name); })),
        h("input", { class: "input", type: "text", inputmode: "url", placeholder: "https://", "aria-label": t("webn.urlFeld"), value: (neu && neu.url) || "", "data-k": "wa-sozial-url", onInput: function (e) { Z.sozialNeu = Object.assign({}, Z.sozialNeu || {}, { url: e.target.value }); } }),
        h("button", { class: "btn btn-secondary", type: "submit", "data-k": "wa-sozial-ok" }, icon("plus-circle"), t("webn.sozialNeu"))));
  }
  function fuss(s) {
    var r = aufbau(s).rahmen || {}, an = !!r.kontaktZeigen, ang = s.angaben || {};
    var daten = [ang.email, ang.telefon].filter(Boolean).join(" · ");
    return h("div", { class: "wa-fuss" },
      B.einstellung({ id: "wa-kontakt", k: "wa-kontakt", titel: t("webn.kontakt"), text: ang.email ? t("webn.kontaktText", { l: daten }) : t("webn.kontaktOhne"),
        steuerung: B.schalter(an, function (neu) { rahmenSetzen(s, { kontaktZeigen: neu }, t(neu ? "webn.kontaktAn" : "webn.kontaktAus")).catch(function () {}); }, t("webn.kontakt"), !ang.email && !an, "wa-kontakt-schalter") }),
      h("h3", { class: "wa-gruppe-titel" }, t("webn.sozial")), h("p", { class: "web-p" }, t("webn.sozialText")), sozialTeil(s),
      P.websiteOptionen.fussHinweis(s));
  }

  // ------------------------------------------------------------ Veröffentlichen: Pflichtangaben
  function pflicht(v) {
    var liste = (v && v.pflicht) || [];
    if (!liste.length) return null;
    // Fehlt etwas, hält das nichts auf: ein Hinweis (orange), kein Fehler (rot).
    return B.hinweis({ icon: "warning", art: "warnung", k: "web-pflicht", role: "note",
      titel: liste.map(function (x) { return t("webn.p_" + x.zustand, { a: t("webn.w_" + x.art) }); }).join(" "),
      text: t("webn.pflichtText"),
      link: { text: t("webn.pflichtLink"), k: "web-pflicht-link", onClick: function () { P.websiteFokus = "wan-recht"; P.navigiere("website", "angaben"); } } });
  }

  P.stil("website_aufbau", [
    ".wa-fuss{display:flex;flex-direction:column;gap:12px}",
    ".wa-klein{margin:0;font-size:12.5px;line-height:1.45;color:var(--color-neutral-700)}",
    ".wa-knoepfe{display:flex;gap:8px;flex-wrap:wrap;align-items:center}",
    ".wa-gruppe-titel{margin:8px 0 0;font-size:15px;line-height:1.3}",
    ".wa-logo{display:flex;gap:14px;align-items:flex-start}",
    ".wa-logo-bild{flex:none;width:96px;height:72px;display:flex;align-items:center;justify-content:center;border-radius:var(--radius-sm);background:repeating-conic-gradient(var(--color-neutral-200) 0 25%, var(--color-raised) 0 50%) 0 0/14px 14px;color:var(--color-neutral-700)}",
    ".wa-logo-bild img{max-width:88px;max-height:64px;width:auto;height:auto}",
    ".wa-logo-bild[data-leer]{background:var(--color-surface)}",
    ".wa-sozial{display:flex;flex-direction:column;gap:12px}",
    ".wa-sozial-liste{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:6px}",
    ".wa-sozial-liste li{display:flex;align-items:center;gap:10px;padding:6px 8px;border:1px solid var(--color-neutral-300);border-radius:var(--radius-md);background:var(--color-raised)}",
    ".wa-sozial-name{flex:none;width:110px;font-weight:600;font-size:14px}",
    ".wa-sozial-url{flex:1;min-width:0;font-size:13.5px;color:var(--color-neutral-800);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}",
    ".wa-sozial-neu{display:flex;gap:8px;flex-wrap:wrap;align-items:center}",
    ".wa-sozial-neu select{flex:0 0 160px}",
    ".wa-sozial-neu input{flex:1 1 220px;min-width:0}",
    "@media (max-width:700px){.wa-sozial-name{width:auto}}"
  ].join(""));

  P.websiteAufbau = { lesestand: function () { return fassung; }, gelesen: gelesen, aufbau: aufbau, menueSetzen: menueSetzen, ansageRegion: ansageRegion, logo: logo, fuss: fuss, pflicht: pflicht };
})();
