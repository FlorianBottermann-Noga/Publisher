/* Publisher · Website: Zugriff (Passwort für die ganze Website) und Favicon.
 * Der Zugriff wirkt sofort, das Favicon mit der nächsten Veröffentlichung (ab Format 6 im Stand).
 * website.js, website_angaben.js und website_aufbau.js rufen die Abschnitte auf
 * (P.websiteOptionen.zugriff, .favicon, .fussHinweis): den Zugriff unter Website › Angaben, das
 * Favicon und den Hinweis „Publisher by SlowAutomatics“ (wirkt sofort) unter Website › Aussehen.
 *
 * Bilder bestätigen (0.1.6 bis 0.8.4) ist mit dem gemeinsamen Bestand (ab 0.9.0) entfallen:
 *  Bilder aus Texten und auf Seiten gehen ohne eigene Bestätigung mit. Andere Dateien als
 *  Bilder veröffentlicht der Server nie; sie stehen als Warnung im Bericht.
 *
 * Favicon ab 1.0.0: Publisher erzeugt keine Bilder. Der Betreiber bringt eine quadratische
 *  PNG-Datei mit (am besten 512 × 512, mindestens 48 × 48 Pixel); sie geht, wie sie ist, nur
 *  ohne Metadaten, als /favicon.png auf die Website. Kein Freistellen, keine Größen, kein ICO.
 *
 * Befehle:
 *  website_veroeffentlichung → {…, zugriff: "oeffentlich"|"passwort", zugriffPasswort, zugriffName}
 *  website_zugriff_setzen {zugriff: "oeffentlich"|"passwort", passwort?, name?} → wie website_veroeffentlichung
 *  website_lesen → {…, favicon: Favicon, publisherHinweis}
 *    Favicon = {gesetzt, stand|null, seite|null (Kantenlänge in Pixeln),
 *               adresse|null (/api/website/favicon/favicon.png?v=<stand>)}
 *  POST /api/website/favicon (multipart: bild) → Favicon; nicht PNG, nicht quadratisch oder
 *    kleiner als 48 Pixel: 422 mit einem Satz, was zu tun ist
 *  website_favicon_entfernen → Favicon
 *  website_optionen_setzen {publisherHinweis} → {publisherHinweis} */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("webo", {
    de: {
      hinweisSchalter: "„Publisher by SlowAutomatics“ im Fußbereich der Website zeigen", hinweisText: "Ein kleiner Hinweis mit dem Publisher-Zeichen unten auf jeder Seite. Wirkt sofort, ohne Veröffentlichung.", hinweisAn: "Hinweis im Fußbereich an", hinweisAus: "Hinweis im Fußbereich aus",
      favicon: "Favicon", faviconText: "Das Zeichen deiner Website in Browser-Tabs und auf Startbildschirmen. Bring es als fertige Datei mit: Publisher übernimmt sie, wie sie ist, nur ohne Metadaten, und verändert nichts daran.",
      formate: "Eine quadratische PNG-Datei, am besten 512 × 512 Pixel, mindestens 48 × 48, bis 15 MB.",
      hochladen: "PNG hochladen", ersetzen: "Andere PNG-Datei hochladen", entfernen: "Entfernen",
      laedtHoch: "Wird hochgeladen … {p} %", prueft: "Datei wird geprüft …", gesetzt: "Favicon gesetzt. Es erscheint mit der nächsten Veröffentlichung.", entfernt: "Favicon entfernt.",
      masse: "{n} × {n} Pixel, PNG", abgelehnt: "Nicht übernommen", ohne: "Noch kein Favicon. Browser zeigen dann ein allgemeines Symbol.",
      tab: "Browser-Tab", kachel: "Startbildschirm", hell: "hell", dunkel: "dunkel", vorschau: "Vorschau des Favicons", website: "Website"},
    en: {
      hinweisSchalter: "Show “Publisher by SlowAutomatics” in the website footer", hinweisText: "A small note with the Publisher mark at the bottom of every page. Takes effect immediately, without publishing.", hinweisAn: "Footer note on", hinweisAus: "Footer note off",
      favicon: "Favicon", faviconText: "Your website’s icon in browser tabs and on home screens. Bring it as a finished file: Publisher takes it as it is, only without metadata, and changes nothing about it.",
      formate: "A square PNG file, ideally 512 × 512 pixels, at least 48 × 48, up to 15 MB.",
      hochladen: "Upload PNG", ersetzen: "Upload another PNG file", entfernen: "Remove",
      laedtHoch: "Uploading … {p} %", prueft: "Checking the file …", gesetzt: "Favicon set. It appears with the next publication.", entfernt: "Favicon removed.",
      masse: "{n} × {n} pixels, PNG", abgelehnt: "Not accepted", ohne: "No favicon yet. Browsers then show a generic icon.",
      tab: "Browser tab", kachel: "Home screen", hell: "light", dunkel: "dark", vorschau: "Favicon preview", website: "Website"},
    fr: {
      hinweisSchalter: "Afficher « Publisher by SlowAutomatics » dans le pied de page du site", hinweisText: "Une petite mention avec le symbole Publisher en bas de chaque page. Effet immédiat, sans publication.", hinweisAn: "Mention en pied de page activée", hinweisAus: "Mention en pied de page désactivée",
      favicon: "Favicon", faviconText: "Le symbole de ton site dans les onglets et sur les écrans d’accueil. Apporte-le sous forme de fichier fini : Publisher le reprend tel quel, seulement sans métadonnées, et n’y change rien.",
      formate: "Un fichier PNG carré, idéalement de 512 × 512 pixels, au moins 48 × 48, jusqu’à 15 Mo.",
      hochladen: "Téléverser un PNG", ersetzen: "Téléverser un autre fichier PNG", entfernen: "Supprimer",
      laedtHoch: "Téléversement … {p} %", prueft: "Vérification du fichier …", gesetzt: "Favicon défini. Il apparaîtra à la prochaine publication.", entfernt: "Favicon supprimé.",
      masse: "{n} × {n} pixels, PNG", abgelehnt: "Non accepté", ohne: "Pas encore de favicon. Les navigateurs affichent alors une icône générique.",
      tab: "Onglet", kachel: "Écran d’accueil", hell: "clair", dunkel: "sombre", vorschau: "Aperçu du favicon", website: "Site"},
    es: {
      hinweisSchalter: "Mostrar «Publisher by SlowAutomatics» en el pie de página del sitio", hinweisText: "Una pequeña nota con el símbolo de Publisher al final de cada página. Efecto inmediato, sin publicar.", hinweisAn: "Nota en el pie de página activada", hinweisAus: "Nota en el pie de página desactivada",
      favicon: "Favicon", faviconText: "El símbolo de tu sitio en las pestañas y en las pantallas de inicio. Tráelo como archivo terminado: Publisher lo toma tal cual, solo sin metadatos, y no cambia nada en él.",
      formate: "Un archivo PNG cuadrado, mejor de 512 × 512 píxeles, al menos 48 × 48, hasta 15 MB.",
      hochladen: "Subir PNG", ersetzen: "Subir otro archivo PNG", entfernen: "Eliminar",
      laedtHoch: "Subiendo … {p} %", prueft: "Comprobando el archivo …", gesetzt: "Favicon establecido. Aparecerá con la próxima publicación.", entfernt: "Favicon eliminado.",
      masse: "{n} × {n} píxeles, PNG", abgelehnt: "No aceptado", ohne: "Aún no hay favicon. Los navegadores muestran entonces un icono genérico.",
      tab: "Pestaña", kachel: "Pantalla de inicio", hell: "claro", dunkel: "oscuro", vorschau: "Vista previa del favicon", website: "Sitio web"}
  });

  // Die Vorschau zeigt Browser und Startbildschirm, nicht Publisher: feste helle und dunkle Flächen.
  P.stil("website-optionen", [
    ".wo-vorschau{display:flex;flex-wrap:wrap;gap:16px;align-items:stretch}",
    ".wo-gruppe{display:flex;flex-direction:column;gap:8px;min-width:0}",
    ".wo-gruppe>small{font-size:12px;color:var(--color-neutral-700)}",
    ".wo-chrome{display:flex;align-items:flex-end;gap:6px;padding:7px 8px 0;border-radius:8px 8px 0 0;background:#dee1e6}",
    ".wo-chrome[data-dunkel]{background:#202124}",
    ".wo-tab{display:flex;align-items:center;gap:8px;width:212px;height:32px;padding:0 10px;box-sizing:border-box;border-radius:8px 8px 0 0;background:#fff;color:#1f1f1f;font:12.5px/1 system-ui,-apple-system,'Segoe UI',sans-serif}",
    ".wo-chrome[data-dunkel] .wo-tab{background:#35363a;color:#e8eaed}",
    ".wo-tab[data-leer]{width:auto;background:transparent;color:#5f6368}",
    ".wo-chrome[data-dunkel] .wo-tab[data-leer]{color:#9aa0a6}",
    ".wo-tab>img,.wo-tab>i{flex:none;width:16px;height:16px;font-size:16px}",
    ".wo-tab>span{flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}",
    ".wo-klein{display:flex;gap:8px}",
    ".wo-klein>span{display:flex;align-items:center;justify-content:center;width:52px;height:52px;border-radius:8px;background:#f1f3f4}",
    ".wo-klein>span[data-dunkel]{background:#202124}",
    ".wo-klein img{width:32px;height:32px}",
    ".wo-kacheln{display:flex;gap:10px}",
    ".wo-kachel{display:flex;flex-direction:column;align-items:center;gap:7px;width:132px;padding:18px 10px 12px;box-sizing:border-box;border-radius:14px;background:linear-gradient(160deg,#e3e7ee,#c9d2df);color:#1c1c1e;font:11.5px/1.2 system-ui,-apple-system,'Segoe UI',sans-serif}",
    ".wo-kachel[data-dunkel]{background:linear-gradient(160deg,#2c2f36,#14161a);color:#f2f2f7}",
    ".wo-kachel img{width:90px;height:90px;border-radius:20px;box-shadow:0 1px 3px rgba(0,0,0,.18)}",
    ".wo-kachel>span{max-width:100%;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}",
    ".wo-aktionen{display:flex;flex-wrap:wrap;align-items:center;gap:10px 18px}",
    ".wo-aktionen label.btn{cursor:pointer}",
    ".wo-aktionen label.btn[data-aus]{opacity:.5;cursor:not-allowed}",
    ".wo-status{display:flex;align-items:center;gap:8px;font-size:13px;color:var(--color-neutral-700)}",
  ].join("\n"));

  // Lokaler Zustand: neues Passwort und Anmeldename für die ganze Website (mit Vorschlag, Lauf und
  // Fehler am Feld), laufender Upload des Favicons und die Ablehnung der letzten Datei.
  // `wahl`, `faviconWeg` und `hinweis` zeigen, was gerade gesendet wird; die Antwort gehört in den
  // Datenspeicher (P.websiteStand, website.js), nicht in das Objekt, mit dem gezeichnet wurde.
  var Z = { zugriffPw: null, name: null, vorschlag: null, wahl: null, laeuft: false, fehler: null, hoch: null, abgelehnt: null, faviconWeg: false, hinweis: null };

  // ------------------------------------------------------------ Zugriffsschutz
  /* Unter Website › Angaben › Zugriff. v: Ergebnis von website_veroeffentlichung. */
  /* Ab 1.0.0 (E13) prüft der Webserver das Passwort selbst: HTTP-Anmeldung über .htaccess und
   * .htpasswd (bcrypt, Kosten 12). Darum ein Anmeldename (Vorgabe „gast“) und 12 Zeichen bis
   * 72 Bytes, denn bcrypt liest nicht mehr. Ein Passwort aus einer früheren Fassung (Argon2) ist
   * mit der Migration entfallen: `zugriff` bleibt „passwort“, `zugriffPasswort` ist falsch, und die
   * Seite verlangt ein neues. */
  var NAME = /^[A-Za-z0-9._-]{1,64}$/;
  function bytes(s) { return new TextEncoder().encode(String(s || "")).length; }
  function pwFehler(pw) {
    if (!pw) return null;
    if (P.passwort.laenge(pw) < P.passwort.MIN || !pw.trim()) return t("web.zPwZuKurz");
    if (bytes(pw) > 72) return t("web.zPwZuLang");
    return null;
  }

  function zugriff(v) {
    var art = (Z.wahl || v.zugriff) === "passwort" ? "passwort" : "oeffentlich";
    var fehlt = art === "passwort" && !v.zugriffPasswort;
    var offen = Z.zugriffPw != null || fehlt;
    var pw = Z.zugriffPw || "", name = Z.name != null ? Z.name : (v.zugriffName || "gast");
    var regelPw = pwFehler(pw), regelName = NAME.test(name) ? null : t("web.zNameRegel");
    var nameNeu = name !== (v.zugriffName || "gast");
    var bereit = !Z.laeuft && !regelPw && !regelName && (pw ? true : nameNeu && !!v.zugriffPasswort);
    function zugriffSetzen(k, pwNeu, nameArg) {
      if (art === k && !pwNeu && nameArg == null) return;
      // Ohne gesetztes Passwort fragt die Seite erst danach, statt einen Fehler zu kassieren.
      if (k === "passwort" && !pwNeu && !v.zugriffPasswort) { Z.zugriffPw = ""; P.planen(); B.fokus("web-zugriff-pw"); return; }
      Z.wahl = k; Z.laeuft = true; Z.fehler = null; P.planen();
      var arg = { zugriff: k }; if (pwNeu) arg.passwort = pwNeu; if (nameArg != null) arg.name = nameArg;
      Verbindung.befehl("website_zugriff_setzen", arg).then(function (r) {
        Z.laeuft = false; Z.wahl = null; P.websiteStand.veroeff(r);
        if (pwNeu || nameArg != null) { Z.zugriffPw = null; Z.name = null; Z.vorschlag = null; B.toast(t(pwNeu ? "web.zPwToast" : "web.zNameToast")); }
        P.planen();
      }, function (f) {
        Z.laeuft = false; Z.wahl = null;
        var feld = f && f.details && f.details.feld;
        if (feld === "passwort" || feld === "name") { Z.fehler = f; B.fokus(feld === "name" ? "web-zugriff-name" : "web-zugriff-pw"); }
        else B.fehlerToast(f);
        P.planen();
      });
    }
    function abschicken(e) {
      if (e) e.preventDefault();
      if (!bereit) return;
      zugriffSetzen("passwort", pw || null, nameNeu || pw ? name : null);
    }
    var serverFeld = Z.fehler && Z.fehler.details && Z.fehler.details.feld;
    var fehlerPw = regelPw || (serverFeld === "passwort" ? B.fehlerText(Z.fehler) : null);
    var fehlerName = regelName || (serverFeld === "name" ? B.fehlerText(Z.fehler) : null);
    var formular = h("form", { class: "wo-pw-form", "data-k": "web-zugriff-form", novalidate: true, onSubmit: abschicken },
      // Noch öffentlich: Was „Passwortgeschützt“ bedeutet, steht am Formular.
      art !== "passwort" ? h("p", { class: "sch-leise" }, t("web.zh_passwort")) : null,
      h("label", { class: "sch-feld" }, h("span", null, t("web.zName")),
        h("input", { class: "input", type: "text", autocomplete: "off", spellcheck: "false", "data-k": "web-zugriff-name", value: name, maxlength: "64",
          "aria-invalid": fehlerName ? "true" : null, "aria-describedby": fehlerName ? "web-zugriff-name-fehler" : null,
          onInput: function (e) { Z.name = e.target.value; Z.fehler = null; P.planen(); } })),
      fehlerName ? h("p", { class: "sch-fehler", id: "web-zugriff-name-fehler" }, fehlerName) : null,
      h("label", { class: "sch-feld" }, h("span", null, t(v.zugriffPasswort ? "web.zPwNeuFeld" : "schutz.pw")),
        h("input", { class: "input", type: "password", autocomplete: "new-password", "data-k": "web-zugriff-pw", "data-autofokus": "1", value: pw,
          "aria-invalid": fehlerPw ? "true" : null, "aria-describedby": fehlerPw ? "web-zugriff-pw-fehler" : "web-zugriff-pw-regel",
          onInput: function (e) { Z.zugriffPw = e.target.value; Z.fehler = null; P.planen(); } })),
      fehlerPw ? h("p", { class: "sch-fehler", id: "web-zugriff-pw-fehler" }, fehlerPw) : h("p", { class: "sch-leise", id: "web-zugriff-pw-regel" }, t("web.zPwRegel")),
      Z.vorschlag && pw === Z.vorschlag ? P.passwort.vorschlagHinweis(Z.vorschlag, "web-zugriff-vorschlag-text") : null,
      h("div", { class: "wo-aktionen", "data-align": "start" },
        B.knopf({ icon: "dice-five", text: t("schutz.vorschlag"), k: "web-zugriff-vorschlag", onClick: function () { Z.vorschlag = P.passwort.vorschlag(); Z.zugriffPw = Z.vorschlag; Z.fehler = null; P.planen(); } }),
        v.zugriffPasswort ? B.knopf({ text: t("schutz.abbrechen"), k: "web-zugriff-abbrechen", onClick: function () { Z.zugriffPw = null; Z.name = null; Z.vorschlag = null; Z.fehler = null; P.planen(); } }) : null,
        h("button", { class: "btn btn-primary", type: "submit", "data-k": "web-zugriff-setzen", disabled: !bereit || null }, t(pw ? "web.zPwSetzen" : "web.zSpeichern"))));
    return h("div", { class: "wo-teil", "data-k": "web-zugriff" },
      B.einstellung({ titel: t("web.zWer"), text: t("web.zh_" + art),
        steuerung: h("div", { class: "pb-umschalter wo-wahl", role: "radiogroup", "aria-label": t("web.zWer") }, ["oeffentlich", "passwort"].map(function (k) {
          return h("button", { class: "pb-umschalter-knopf web-zugriff", type: "button", role: "radio", "aria-checked": String(art === k), "data-k": "web-zugriff-" + k, disabled: Z.laeuft || null, onClick: function () { zugriffSetzen(k); } }, t("web.z_" + k));
        })) }),
      fehlt ? B.hinweis({ art: "warnung", icon: "warning", k: "web-zugriff-fehlt", titel: t("web.zPwFehltTitel"), text: t("web.zPwFehlt") }) : null,
      offen || art === "passwort" ? B.einstellung({ titel: t("web.zPw"),
        text: offen ? null : t("web.zPwGesetzt", { n: v.zugriffName || "gast" }),
        steuerung: offen ? null : B.knopf({ icon: "key", text: t("web.zPwNeu"), k: "web-zugriff-pw-neu", onClick: function () { Z.zugriffPw = ""; P.planen(); B.fokus("web-zugriff-pw"); } }) }) : null,
      offen ? formular : null);
  }

  // ------------------------------------------------------------ Favicon
  function leer() { return { gesetzt: false, stand: null, seite: null, adresse: null }; }

  /** s: Website aus website_lesen. Die Vorschau zeigt die Datei selbst; Browser und Startbildschirme
   *  verkleinern sie. */
  function favicon(s) {
    var f = Z.faviconWeg ? leer() : s.favicon || leer();
    function gesetzt(r, meldung) { P.websiteStand.website({ favicon: r }); if (P.veroeff) P.veroeff.auffrischen(); B.toast(meldung); P.planen(); }
    var name = s.name || t("webo.website");
    function hochladen(datei) {
      if (!datei) return;
      Z.hoch = 0; Z.abgelehnt = null; P.planen();
      Verbindung.hochladen("/api/website/favicon", { bild: datei }, function (x) { Z.hoch = x; P.planen(); })
        .then(function (r) { Z.hoch = null; gesetzt(r, t("webo.gesetzt")); },
          // Abgelehnt (nicht PNG, nicht quadratisch, zu klein, zu groß): Der Satz des Servers sagt,
          // was zu tun ist, und bleibt stehen, bis die nächste Datei kommt.
          function (e) { Z.hoch = null; if (e && (e.code === "ungueltig" || e.code === "zu_gross")) Z.abgelehnt = e; else B.fehlerToast(e); P.planen(); });
    }
    function entfernenKlick() {
      Z.faviconWeg = true; Z.abgelehnt = null; P.planen();
      Verbindung.befehl("website_favicon_entfernen", {}).then(function (r) { Z.faviconWeg = false; gesetzt(r, t("webo.entfernt")); },
        function (e) { Z.faviconWeg = false; B.fehlerToast(e); P.planen(); });
    }
    function tab(dunkel) {
      return h("div", { class: "wo-chrome", "data-dunkel": dunkel ? "1" : null },
        h("span", { class: "wo-tab" }, h("img", { src: f.adresse, alt: "", width: 16, height: 16 }), h("span", null, name), icon("x", "font-size:12px;width:auto;height:auto;opacity:.7")),
        h("span", { class: "wo-tab", "data-leer": "1" }, icon("plus", "font-size:14px;width:auto;height:auto")));
    }
    var status = Z.hoch != null ? h("span", { class: "wo-status", role: "status" }, icon("circle-notch"), Z.hoch < 1 ? t("webo.laedtHoch", { p: Math.round(Z.hoch * 100) }) : t("webo.prueft"))
      : f.gesetzt && f.seite ? h("span", { class: "wo-status", "data-k": "web-favicon-masse" }, t("webo.masse", { n: f.seite })) : null;
    return h("div", { class: "wo-teil", "data-k": "web-favicon" },
      h("p", { class: "web-p" }, t("webo.faviconText"), " ", t("webo.formate")),
      h("div", { class: "wo-aktionen", "data-align": "start" },
          h("label", { class: "btn btn-secondary", "data-aus": Z.hoch == null ? null : "1" }, icon("upload-simple"), t(f.gesetzt ? "webo.ersetzen" : "webo.hochladen"),
            h("input", { type: "file", accept: "image/png", class: "pb-unsichtbar", "data-k": "web-favicon-datei", disabled: Z.hoch == null ? null : true,
              onChange: function (e) { var d = e.target.files && e.target.files[0]; e.target.value = ""; hochladen(d); } })),
          f.gesetzt ? B.knopf({ icon: "trash", text: t("webo.entfernen"), aus: Z.hoch != null, k: "web-favicon-entfernen", onClick: entfernenKlick }) : null,
          status),
      Z.abgelehnt ? B.hinweis({ art: "warnung", icon: "warning-circle", k: "web-favicon-abgelehnt", titel: t("webo.abgelehnt"), text: B.fehlerText(Z.abgelehnt) }) : null,
      f.gesetzt ? h("div", { class: "wo-vorschau", role: "group", "aria-label": t("webo.vorschau") },
        h("div", { class: "wo-gruppe" }, h("small", null, t("webo.tab") + " · 16 px"), tab(false), tab(true)),
        h("div", { class: "wo-gruppe" }, h("small", null, "32 px"),
          h("div", { class: "wo-klein" }, h("span", { title: t("webo.hell") }, h("img", { src: f.adresse, alt: "" })), h("span", { "data-dunkel": "1", title: t("webo.dunkel") }, h("img", { src: f.adresse, alt: "" })))),
        h("div", { class: "wo-gruppe" }, h("small", null, t("webo.kachel") + " · 180 px"),
          h("div", { class: "wo-kacheln" }, [false, true].map(function (dunkel) {
            return h("div", { class: "wo-kachel", "data-dunkel": dunkel ? "1" : null, title: t(dunkel ? "webo.dunkel" : "webo.hell") }, h("img", { src: f.adresse, alt: "" }), h("span", null, name));
          })))) : h("p", { class: "web-leer" }, t("webo.ohne")));
  }

  // ------------------------------------------------------------ Hinweis im Fuß
  /** Der Schalter „Publisher by SlowAutomatics“ gilt sofort beim Server; bei einem Fehler springt er zurück. */
  function fussHinweis(w) {
    var an = Z.hinweis != null ? Z.hinweis : !!w.publisherHinweis;
    function schalten(neu) {
      Z.hinweis = neu; P.planen();
      Verbindung.befehl("website_optionen_setzen", { publisherHinweis: neu }).then(function (r) {
        Z.hinweis = null; P.websiteStand.website({ publisherHinweis: r && typeof r.publisherHinweis === "boolean" ? r.publisherHinweis : neu });
        P.planen(); B.toast(t(neu ? "webo.hinweisAn" : "webo.hinweisAus"));
        P.websiteVorschauNeu();
      }, function (f) { Z.hinweis = null; P.planen(); B.fehlerToast(f); });
    }
    return B.einstellung({ id: "wse-fuss", k: "ws-fuss", titel: t("webo.hinweisSchalter"), text: t("webo.hinweisText"), steuerung: B.schalter(an, schalten, t("webo.hinweisSchalter")) });
  }

  P.websiteOptionen = { zugriff: zugriff, favicon: favicon, fussHinweis: fussHinweis };
})();
