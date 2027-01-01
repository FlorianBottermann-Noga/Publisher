/* Publisher · Website › Seiten: alle Seiten der Website in der Reihenfolge des Menüs.
 *
 * Eine Seite ist ein Text mit dem Ort „Seite der Website“ (app/textstatus.js); geschrieben wird sie im
 * Texteditor. Diese Liste zeigt, wie sie zusammenstehen: oben die Startseite, dann das Menü in seiner
 * Reihenfolge samt der Suche, unten Impressum und Datenschutzerklärung (Website › Angaben), die nie im Menü
 * stehen. Der Schalter „Im Menü“ blendet einen Eintrag aus, ohne seinen Platz zu vergessen. Verschoben wird
 * mit dem Griff (Zeiger), mit den Pfeilknöpfen oder mit Alt und Pfeil in der Zeile. Das Menü gehört zum
 * Entwurf; gespeichert wird jede Änderung sofort (P.websiteAufbau.menueSetzen: website_menue_setzen
 * {reihenfolge, aus}), öffentlich wird sie mit der nächsten Veröffentlichung.
 *
 * „Neue Seite“ fragt nach Titel und Vorlage (website_vorlagen_lesen → {vorlagen: [{kennung, titel,
 * bloecke}]}), legt den Text an (text_anlegen), macht ihn zur Seite (text_website_setzen {ort: "seite"}) und
 * öffnet ihn im Editor. Der Titel steht vor dem Anlegen fest, weil aus ihm die Adresse der Seite entsteht.
 * Den Weg /admin/website/seiten/neu öffnet dasselbe Fenster (website.js, umleiten).
 *
 * Das Menü „⋯“ am Ende jeder Zeile (ab 1.3.0): „Umbenennen“ ändert nur den Titel (text_umbenennen), die
 * Adresse bleibt; „Zur Startseite machen“ (text_website_setzen {startseite: true}); „In den Papierkorb“
 * (text_loeschen) mit „Rückgängig“ in der Meldung, nur die Startseite fragt vorher (auchStartseite). Ohne
 * Seiten bietet der Leerzustand auch die ersten Seiten an (P.werkstatt.ersteSeiten, werkstatt.js).
 *
 * website.js baut den Rahmen und ruft P.websiteSeiten.ansicht(s) → {anzahl, primaer, inhalt, dialog}. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("wst", {
    de: {
      text: "Die Reihenfolge hier ist die im Menü der Website. Eine neue Seite steht von selbst hinter den anderen.", tabelle: "Seiten der Website",
      imMenue: "Im Menü", start: "Über Name oder Logo", fuss: "Im Fuß", suche: "Das Suchfeld der Website", geschuetzt: "Verschlüsselt: erscheint nicht im Menü",
      zeigen: "„{t}“ im Menü zeigen", hoch: "„{t}“ nach oben", runter: "„{t}“ nach unten", ziehen: "Zum Verschieben ziehen",
      verschoben: "„{t}“ steht jetzt an Position {n} von {m}.", gezeigt: "„{t}“ erscheint im Menü.", verborgen: "„{t}“ erscheint nicht im Menü.",
      neu: "Neue Seite", leerTitel: "Noch keine Seiten", leerText: "Eine Seite steht fest auf der Website und im Menü, etwa „Über mich“ oder „Kontakt“.",
      titel: "Titel", titelText: "Aus dem Titel entsteht die Adresse der Seite.", titelFehlt: "Die Seite braucht einen Titel.", vorlage: "Vorlage", leer: "Leere Seite", anlegen: "Seite anlegen", legtAn: "Wird angelegt …",
      mehr: "Mehr: {t}", umbenennen: "Umbenennen", zurStart: "Zur Startseite machen", startJetzt: "„{t}“ ist jetzt die Startseite.",
      umText: "Der neue Titel erscheint mit der nächsten Veröffentlichung auf der Website. Die Adresse {a} bleibt, damit Links weiter funktionieren.", umFertig: "Seite umbenannt.",
      startFrage: "Startseite in den Papierkorb legen?", startText: "„{t}“ ist die Startseite der Website. Ohne Startseite lässt sich die Website nicht veröffentlichen. Mache danach eine andere Seite zur Startseite oder lege eine neue an.",
      ohneStart: "Die Website hat keine Startseite", ohneStartText: "Wähle im Menü „⋯“ einer Seite „Zur Startseite machen“, oder lege eine neue an. Erst dann lässt sich die Website veröffentlichen.", ersteStart: "Sie wird die Startseite der Website.", vorschlag: "Erste Seiten anlegen …"
    },
    en: {
      text: "The order here is the order in the website’s menu. A new page appears after the others by itself.", tabelle: "Pages of the website",
      imMenue: "In the menu", start: "Via name or logo", fuss: "In the footer", suche: "The website’s search field", geschuetzt: "Encrypted: does not appear in the menu",
      zeigen: "Show “{t}” in the menu", hoch: "Move “{t}” up", runter: "Move “{t}” down", ziehen: "Drag to move",
      verschoben: "“{t}” is now at position {n} of {m}.", gezeigt: "“{t}” appears in the menu.", verborgen: "“{t}” does not appear in the menu.",
      neu: "New page", leerTitel: "No pages yet", leerText: "A page has a fixed place on the website and in the menu, such as “About me” or “Contact”.",
      titel: "Title", titelText: "The page’s address is made from the title.", titelFehlt: "The page needs a title.", vorlage: "Template", leer: "Empty page", anlegen: "Create page", legtAn: "Creating …",
      mehr: "More: {t}", umbenennen: "Rename", zurStart: "Make it the home page", startJetzt: "“{t}” is now the home page.",
      umText: "The new title appears on the website with the next publication. The address {a} stays, so links keep working.", umFertig: "Page renamed.",
      startFrage: "Move the home page to the bin?", startText: "“{t}” is the website’s home page. Without a home page, the website cannot be published. Afterwards, make another page the home page or create a new one.",
      ohneStart: "The website has no home page", ohneStartText: "Choose “Make it the home page” in the “⋯” menu of a page, or create a new one. Only then can the website be published.", ersteStart: "It becomes the website’s home page.", vorschlag: "Create first pages …"
    },
    fr: {
      text: "L’ordre ici est celui du menu du site. Une nouvelle page se place d’elle-même après les autres.", tabelle: "Pages du site",
      imMenue: "Dans le menu", start: "Par le nom ou le logo", fuss: "En pied de page", suche: "Le champ de recherche du site", geschuetzt: "Chiffrée : n’apparaît pas dans le menu",
      zeigen: "Afficher « {t} » dans le menu", hoch: "Monter « {t} »", runter: "Descendre « {t} »", ziehen: "Glisser pour déplacer",
      verschoben: "« {t} » est maintenant en position {n} sur {m}.", gezeigt: "« {t} » apparaît dans le menu.", verborgen: "« {t} » n’apparaît pas dans le menu.",
      neu: "Nouvelle page", leerTitel: "Pas encore de pages", leerText: "Une page a sa place fixe sur le site et dans le menu, par exemple « À propos » ou « Contact ».",
      titel: "Titre", titelText: "L’adresse de la page est formée à partir du titre.", titelFehlt: "La page a besoin d’un titre.", vorlage: "Modèle", leer: "Page vide", anlegen: "Créer la page", legtAn: "Création …",
      mehr: "Plus : {t}", umbenennen: "Renommer", zurStart: "En faire la page d’accueil", startJetzt: "« {t} » est maintenant la page d’accueil.",
      umText: "Le nouveau titre paraît sur le site à la prochaine publication. L’adresse {a} reste, pour que les liens continuent de fonctionner.", umFertig: "Page renommée.",
      startFrage: "Mettre la page d’accueil à la corbeille ?", startText: "« {t} » est la page d’accueil du site. Sans page d’accueil, le site ne peut pas être publié. Choisis ensuite une autre page d’accueil ou crées-en une nouvelle.",
      ohneStart: "Le site n’a pas de page d’accueil", ohneStartText: "Choisis « En faire la page d’accueil » dans le menu « ⋯ » d’une page, ou crées-en une nouvelle. Le site ne peut être publié qu’ensuite.", ersteStart: "Elle devient la page d’accueil du site.", vorschlag: "Créer les premières pages …"
    },
    es: {
      text: "El orden aquí es el del menú del sitio. Una página nueva se coloca sola detrás de las demás.", tabelle: "Páginas del sitio",
      imMenue: "En el menú", start: "Por el nombre o el logotipo", fuss: "En el pie", suche: "El campo de búsqueda del sitio", geschuetzt: "Cifrada: no aparece en el menú",
      zeigen: "Mostrar «{t}» en el menú", hoch: "Subir «{t}»", runter: "Bajar «{t}»", ziehen: "Arrastrar para mover",
      verschoben: "«{t}» está ahora en la posición {n} de {m}.", gezeigt: "«{t}» aparece en el menú.", verborgen: "«{t}» no aparece en el menú.",
      neu: "Página nueva", leerTitel: "Aún no hay páginas", leerText: "Una página tiene su sitio fijo en el sitio web y en el menú, por ejemplo «Sobre mí» o «Contacto».",
      titel: "Título", titelText: "La dirección de la página se forma a partir del título.", titelFehlt: "La página necesita un título.", vorlage: "Plantilla", leer: "Página vacía", anlegen: "Crear página", legtAn: "Creando …",
      mehr: "Más: {t}", umbenennen: "Renombrar", zurStart: "Convertirla en página de inicio", startJetzt: "«{t}» es ahora la página de inicio.",
      umText: "El nuevo título aparece en el sitio con la próxima publicación. La dirección {a} se mantiene para que los enlaces sigan funcionando.", umFertig: "Página renombrada.",
      startFrage: "¿Mover la página de inicio a la papelera?", startText: "«{t}» es la página de inicio del sitio. Sin página de inicio, el sitio no se puede publicar. Después, convierte otra página en la de inicio o crea una nueva.",
      ohneStart: "El sitio no tiene página de inicio", ohneStartText: "Elige «Convertirla en página de inicio» en el menú «⋯» de una página, o crea una nueva. Solo entonces se puede publicar el sitio.", ersteStart: "Será la página de inicio del sitio.", vorschlag: "Crear las primeras páginas …"
    }
  });

  var SUCHE = "suche";
  function textKoepfe() { var e = (P.zustand.daten || {}).texte; return (e && e.wert) || []; }

  // ------------------------------------------------------------ Reihenfolge
  /** Schiebt den Eintrag `i` an die Stelle `nach`. Der Fokus bleibt, wo er war (gleiche Kennung); am Rand
   *  der Liste ist sein Knopf gesperrt, dann bekommt ihn der andere. */
  function verschieben(s, liste, i, nach) {
    if (i === nach || nach < 0 || nach >= liste.length) return;
    var neu = liste.slice(), x = neu.splice(i, 1)[0], akt = document.activeElement, k = akt && akt.getAttribute("data-k");
    neu.splice(nach, 0, x);
    P.websiteAufbau.menueSetzen(s, neu, t("wst.verschoben", { t: x.titel, n: nach + 1, m: neu.length }));
    if (k === "wst-hoch-" + x.id || k === "wst-runter-" + x.id) B.fokus("wst-" + (nach === 0 ? "runter" : nach === neu.length - 1 ? "hoch" : k.indexOf("wst-hoch-") === 0 ? "hoch" : "runter") + "-" + x.id);
  }
  /* Ziehen am Griff mit Zeigerereignissen (Maus, Stift, Finger): Die gezogene Zeile folgt dem Zeiger, die
   * anderen machen Platz; erst beim Loslassen wird geschrieben. Zeichnet die Seite sich dazwischen neu (die
   * Zeilen sind dann nicht mehr im Dokument), verfällt das Ziehen ohne Folgen. Esc bricht ab. */
  function ziehen(e, s, liste, i) {
    if (e.button) return;
    var griff = e.currentTarget, zeile = griff.closest("tr"), zeilen = [].slice.call(zeile.parentNode.querySelectorAll("tr[data-eintrag]"));
    var kasten = zeilen.map(function (z) { var r = z.getBoundingClientRect(); return { mitte: r.top + r.height / 2, hoehe: r.height }; });
    var rollen = zeile.closest(".pb-seiteninhalt"), rollAnfang = rollen ? rollen.scrollTop : 0, y0 = e.clientY, ziel = i;
    e.preventDefault();
    griff.setPointerCapture(e.pointerId);
    zeile.setAttribute("data-zieht", "1");
    function bewegen(ev) {
      if (!zeile.isConnected) { ende(); return; }
      if (rollen) {
        var r = rollen.getBoundingClientRect();
        if (ev.clientY > r.bottom - 40) rollen.scrollTop += 12; else if (ev.clientY < r.top + 40) rollen.scrollTop -= 12;
      }
      var weg = ev.clientY - y0 + (rollen ? rollen.scrollTop - rollAnfang : 0), mitte = kasten[i].mitte + weg;
      ziel = i;
      kasten.forEach(function (k, j) { if (j < i && mitte < k.mitte) ziel = Math.min(ziel, j); if (j > i && mitte > k.mitte) ziel = Math.max(ziel, j); });
      zeilen.forEach(function (z, j) {
        var v = j === i ? weg : j > i && j <= ziel ? -kasten[i].hoehe : j < i && j >= ziel ? kasten[i].hoehe : 0;
        z.style.transform = v ? "translateY(" + v + "px)" : "";
      });
    }
    function ende() {
      griff.removeEventListener("pointermove", bewegen); griff.removeEventListener("pointerup", los); griff.removeEventListener("pointercancel", ende);
      document.removeEventListener("keydown", taste, true);
      zeilen.forEach(function (z) { z.style.transform = ""; });
      zeile.removeAttribute("data-zieht");
    }
    function los() { var da = zeile.isConnected; ende(); if (da) verschieben(s, liste, i, ziel); }
    function taste(ev) { if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); ende(); } }
    griff.addEventListener("pointermove", bewegen); griff.addEventListener("pointerup", los); griff.addEventListener("pointercancel", ende);
    document.addEventListener("keydown", taste, true);
  }

  // ------------------------------------------------------------ Liste
  /** Der Stand wie in „Alle Texte“ (seiten/texte.js): „Auf der Website“ oder „Nicht veröffentlicht“, der
   *  Tooltip nennt ihn genau. */
  function stand(x) {
    if (!x) return null;
    var an = x.status && x.status.website ? x.status.website === "online" : !!x.veroeffentlicht;
    return h("span", { class: "tx-stand", "data-stand": an ? "website" : "nicht", title: x.status && x.status.website ? P.textstatus.standName(x.status) : null }, t("txl.status_" + (an ? "website" : "nicht")));
  }
  function titelZelle(z, liste, s) {
    var x = z.eintrag, i = x ? liste.indexOf(x) : -1, seite = z.seite;
    var name = seite ? h("a", { class: "tx-titel-link", href: P.adresse("text", z.id), "data-k": "wst-oeffnen-" + z.id }, h("span", { class: "tx-titel" }, z.titel)) : h("span", { class: "tx-titel" }, z.titel);
    var unter = z.id === SUCHE ? t("wst.suche") : x && x.zustand === "geschuetzt" ? t("wst.geschuetzt") : null;
    return h("span", { class: "wst-titel" },
      x && liste.length > 1 ? h("span", { class: "wst-griff", title: t("wst.ziehen"), "aria-hidden": "true", "data-k": "wst-griff-" + z.id, onPointerdown: function (e) { ziehen(e, s, liste, i); } }, icon("dots-six")) : h("span", { class: "wst-griff", "data-fest": "1", "aria-hidden": "true" }),
      h("span", { class: "pb-zelle" }, icon(z.id === SUCHE ? "magnifying-glass" : z.start ? "house" : "browsers", null, { class: "wst-symbol" }),
        h("span", { class: "pb-zelle-text" }, name, unter ? h("small", { class: "wst-unter" }, unter) : null)));
  }
  /** Was auf die Änderung einer Seite folgt: Seiten, Texte und der Stand der Veröffentlichung laden neu. */
  function nachAenderung() {
    B.daten("texte", "texte_liste", {}, true); P.websiteStand.neu(); P.veroeff.auffrischen(); P.planen();
  }
  var U = null, F = null; // Umbenennen {id, titel, adresse, laeuft, fehler}; Rückfrage zur Startseite {id, titel}
  function umbenennen(z) { U = { id: z.id, alt: z.titel, titel: z.titel, adresse: z.seite.slug, laeuft: false, fehler: null }; P.planen(); B.fokus("wst-um-titel"); }
  function umZu() { if (U && U.laeuft) return; var id = U && U.id; U = null; P.planen(); if (id) B.fokus("wst-mehr-" + id); }
  function umFertig() {
    if (!U || U.laeuft) return;
    var u = U, titel = u.titel.trim();
    if (!titel) { u.fehler = t("wst.titelFehlt"); P.planen(); B.fokus("wst-um-titel"); return; }
    if (titel === u.alt) { umZu(); return; }
    u.laeuft = true; u.fehler = null; P.planen();
    // Die Revision frisch holen: Im Editor kann inzwischen gespeichert worden sein.
    Verbindung.befehl("text_lesen", { id: u.id }).then(function (x) { return Verbindung.befehl("text_umbenennen", { id: u.id, titel: titel, revision: x.revision }); }).then(function () {
      U = null; nachAenderung(); B.toast(t("wst.umFertig")); B.fokus("wst-mehr-" + u.id);
    }, function (f) { u.laeuft = false; u.fehler = B.fehlerText(f); P.planen(); B.fokus("wst-um-titel"); });
  }
  function umFenster() {
    return B.fenster({ k: "wst-um-fenster", titel: t("wst.umbenennen"), icon: "pencil-simple-line", breite: "480px", onSchliessen: umZu,
      inhalt: h("form", { class: "wst-neu", novalidate: true, autocomplete: "off", onSubmit: function (e) { e.preventDefault(); umFertig(); } },
        h("div", { class: "wst-feld" },
          h("label", { class: "wst-feld-name", for: "wst-um-titel" }, t("wst.titel")),
          h("input", { class: "input", id: "wst-um-titel", "data-k": "wst-um-titel", type: "text", maxlength: "200", value: U.titel, "aria-invalid": U.fehler ? "true" : null, "aria-describedby": U.fehler ? "wst-um-fehler" : "wst-um-hilfe",
            onInput: function (e) { U.titel = e.target.value; if (U.fehler) { U.fehler = null; P.planen(); } } }),
          U.fehler ? h("p", { class: "wst-fehler", id: "wst-um-fehler", role: "alert" }, icon("warning-circle"), h("span", null, U.fehler)) : h("p", { class: "wst-hilfe", id: "wst-um-hilfe" }, t("wst.umText", { a: U.adresse }))),
        h("button", { type: "submit", class: "pb-unsichtbar", tabindex: "-1", "aria-hidden": "true" }, t("wst.umbenennen"))),
      fuss: B.aktionKnopf({ icon: U.laeuft ? "circle-notch" : "check", text: t("wst.umbenennen"), aus: U.laeuft, k: "wst-um-ja", onClick: umFertig }, "btn-primary") });
  }
  function zurStartseite(z) {
    P.setze({ offen: null });
    Verbindung.befehl("text_website_setzen", { id: z.id, startseite: true }).then(function () { nachAenderung(); B.toast(t("wst.startJetzt", { t: z.titel })); B.fokus("wst-mehr-" + z.id); }, B.fehlerToast);
  }
  /** In den Papierkorb (30 Tage), wie unter Alle Texte ohne Rückfrage und mit „Rückgängig“. */
  function loeschen(id, titel, start) {
    P.setze({ offen: null });
    var alle = [].slice.call(document.querySelectorAll('[data-k^="wst-mehr-"]')), i = alle.findIndex(function (x) { return x.getAttribute("data-k") === "wst-mehr-" + id; }), nach = alle[i + 1] || alle[i - 1];
    Verbindung.befehl("text_loeschen", start ? { id: id, auchStartseite: true } : { id: id }).then(function () {
      nachAenderung(); B.neuLaden("texte-papierkorb");
      B.fokus(nach ? nach.getAttribute("data-k") : "wst-neu");
      B.toast(t("pk.gelegt", { titel: titel || t("r.ohneTitel") }), function () {
        Verbindung.befehl("text_wiederherstellen", { id: id }).then(function () {
          // War sie die Startseite und hat inzwischen keine andere ihren Platz, bekommt sie ihn zurück.
          return start ? Verbindung.befehl("website_lesen", {}).then(function (w) {
            return w.seiten.some(function (x) { return x.startseite; }) ? null : Verbindung.befehl("text_website_setzen", { id: id, startseite: true });
          }) : null;
        }).then(function () { nachAenderung(); B.neuLaden("texte-papierkorb"); }, B.fehlerToast);
      });
    }, B.fehlerToast);
  }
  function startFrage() {
    var f = F;
    return B.rueckfrage({ k: "wst-start-frage", kJa: "wst-start-ja", gefahr: true, icon: "house", titel: t("wst.startFrage"), text: t("wst.startText", { t: f.titel }), knopf: t("pk.menue"),
      onSchliessen: function () { F = null; P.planen(); B.fokus("wst-mehr-" + f.id); }, onJa: function () { F = null; loeschen(f.id, f.titel, true); } });
  }
  /** Das Menü „⋯“ einer Seite. Die Suche ist keine Seite: Sie lässt sich nur verschieben und ausblenden. */
  function zeilenMenue(z) {
    if (!z.seite) return null;
    return B.zeilenMenue({ id: "seite:" + z.id, k: "wst-mehr-" + z.id, name: t("wst.mehr", { t: z.titel }), eintraege: [
      { icon: "pencil-simple-line", text: t("wst.umbenennen"), k: "wst-umbenennen-" + z.id, onClick: function () { P.setze({ offen: null }); umbenennen(z); } },
      z.start || (z.seite.schutz && z.seite.schutz.aktiv) ? null : { icon: "house", text: t("wst.zurStart"), k: "wst-zur-start-" + z.id, onClick: function () { zurStartseite(z); } },
      "-",
      { icon: "trash", text: t("pk.menue"), k: "wst-loeschen-" + z.id, onClick: function () { if (z.start) { P.setze({ offen: null }); F = { id: z.id, titel: z.titel }; P.planen(); } else loeschen(z.id, z.titel, false); } }
    ].filter(Boolean) });
  }
  function zeile(z, liste, s) {
    var x = z.eintrag, i = x ? liste.indexOf(x) : -1, kopf = z.kopf;
    function schalten(an) {
      P.websiteAufbau.menueSetzen(s, liste.map(function (e) { return e.id === z.id ? Object.assign({}, e, { zeigen: an }) : e; }), t(an ? "wst.gezeigt" : "wst.verborgen", { t: z.titel }));
    }
    return { id: z.id, k: "wst-zeile-" + z.id,
      attr: { class: "wst-zeile", "data-eintrag": x ? z.id : null, "data-aus": x && !x.zeigen ? "1" : null, "data-seite": z.seite ? "1" : null,
        // Die ganze Zeile öffnet die Seite; was in ihr bedient wird, öffnet nichts.
        onClick: z.seite ? function (e) { if (!e.target.closest("a, button, input, .wst-griff, .wst-aktionen")) P.navigiere("text", z.id); } : null,
        onKeydown: x ? function (e) {
          if (!e.altKey || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
          e.preventDefault(); verschieben(s, liste, i, i + (e.key === "ArrowUp" ? -1 : 1));
        } : null },
      zellen: {
        titel: titelZelle(z, liste, s),
        status: stand(kopf),
        bearbeitet: kopf && kopf.geaendert ? h("time", { class: "tx-datum", datetime: kopf.geaendert }, P.zeit(kopf.geaendert, "kurz")) : null,
        // Auf dem Handy fehlt der Spaltenkopf: „Im Menü“ steht dann am Schalter.
        menue: x ? h("span", { class: "wst-schalter" }, h("span", { class: "wst-menue-name", "aria-hidden": "true" }, t("wst.imMenue")), B.schalter(x.zeigen, schalten, t("wst.zeigen", { t: z.titel }), false, "wst-zeigen-" + z.id)) : h("span", { class: "wst-fest" }, z.fest || "")
      },
      aktion: h("span", { class: "wst-aktionen", onClick: P.stopp }, x && liste.length > 1 ? h("span", { class: "wst-pfeile" },
        B.iknopf({ icon: "arrow-up", titel: t("wst.hoch", { t: z.titel }), aus: i === 0, k: "wst-hoch-" + z.id, onClick: function () { verschieben(s, liste, i, i - 1); } }),
        B.iknopf({ icon: "arrow-down", titel: t("wst.runter", { t: z.titel }), aus: i === liste.length - 1, k: "wst-runter-" + z.id, onClick: function () { verschieben(s, liste, i, i + 1); } })) : null, zeilenMenue(z) || h("span", { class: "wst-ohne-menue", "aria-hidden": "true" })) };
  }
  /** Die Zeilen: Startseite, das Menü in seiner Reihenfolge, dann, was nie im Menü steht. */
  function zeilen(s) {
    var liste = P.websiteAufbau.aufbau(s).menue, koepfe = textKoepfe();
    function von(id) { return s.seiten.find(function (x) { return x.id === id; }) || null; }
    function eine(id, mehr) { var p = von(id), k = koepfe.find(function (x) { return x.id === id; }) || null; return Object.assign({ id: id, seite: p, kopf: k, titel: (p || k || {}).titel || "" }, mehr); }
    var start = s.seiten.filter(function (x) { return x.startseite || x.slug === "/"; });
    var rest = s.seiten.filter(function (x) { return start.indexOf(x) < 0 && !liste.some(function (e) { return e.id === x.id; }); });
    return { liste: liste, zeilen: start.map(function (x) { return eine(x.id, { start: true, fest: t("wst.start") }); })
      .concat(liste.map(function (e) { return e.id === SUCHE ? { id: SUCHE, titel: e.titel, eintrag: e } : eine(e.id, { eintrag: e, titel: e.titel }); }))
      .concat(rest.map(function (x) { return eine(x.id, { fest: t("wst.fuss") }); })) };
  }
  function tabelle(s) {
    var l = zeilen(s);
    return B.tabelle({ name: t("wst.tabelle"), k: "wst-tabelle",
      spalten: [{ id: "titel", titel: t("texteSeite.spTitel") }, { id: "status", titel: t("txl.spStatus"), breite: "184px" }, { id: "bearbeitet", titel: t("texteSeite.spBearbeitet"), breite: "164px", prio: 2 },
        { id: "menue", titel: t("wst.imMenue"), breite: "168px" }],
      zeilen: l.zeilen.map(function (z) { return zeile(z, l.liste, s); }) });
  }

  // ------------------------------------------------------------ Neue Seite
  /* Die Vorlagen des Editors (Bausteine › Vorlagen) mit denselben Namen und Symbolen, davor die leere Seite. */
  var VORLAGEN = ["leer", "startseite", "ueber", "team", "angebot", "projekt", "kontakt"];
  var N = null;
  function oeffnen() {
    N = { vorlage: "leer", titel: "", vorschlag: "", laeuft: false, fehler: null };
    P.planen(); B.fokus("wst-neu-titel");
  }
  function schliessen() { if (N && N.laeuft) return; N = null; P.planen(); B.fokus("wst-neu"); }
  function vorlagen() { var e = B.daten("webVorlagen", "website_vorlagen_lesen", {}); return (e.status === "ok" && e.wert && e.wert.vorlagen) || []; }
  function vorlage(l, k) { return l.find(function (x) { return x.kennung === k; }) || null; }
  function waehlen(k) {
    var v = vorlage(vorlagen(), k), titel = k === "leer" ? "" : v ? v.titel : t("text.v_" + k);
    // Der Titel der Vorlage füllt nur ein leeres Feld oder einen früheren Vorschlag.
    if (!N.titel.trim() || N.titel === N.vorschlag) { N.titel = titel; N.fehler = null; }
    N.vorlage = k; N.vorschlag = titel; P.planen();
  }
  function anlegen() {
    if (!N || N.laeuft) return;
    var n = N, titel = n.titel.trim();
    if (!titel) { n.fehler = t("wst.titelFehlt"); P.planen(); B.fokus("wst-neu-titel"); return; }
    n.laeuft = true; n.fehler = null; P.planen();
    (n.vorlage === "leer" ? Promise.resolve(null) : Verbindung.befehl("website_vorlagen_lesen", {})).then(function (x) {
      var v = x && vorlage(x.vorlagen || [], n.vorlage);
      // Die Kennungen der Bausteine vergibt der Kern: Sie gelten je Text nur einmal.
      var bloecke = v ? v.bloecke.map(function (b) { return { art: b.art, text: b.text || "", daten: b.daten || {} }; }) : [{ art: "absatz", text: "" }];
      return Verbindung.befehl("text_anlegen", { titel: titel, bloecke: bloecke });
    }).then(function (x) {
      return Verbindung.befehl("text_website_setzen", { id: x.id, ort: "seite" }).then(function (kopf) { return Object.assign({}, x, kopf); }, function (f) { B.fehlerToast(f); return x; });
    }).then(function (x) {
      var e = (P.zustand.daten || {}).texte, kopf = Object.assign({}, x);
      delete kopf.bloecke;
      if (e && e.wert) e.wert.unshift(kopf); else B.neuLaden("texte");
      if (P.veroeff) P.veroeff.auffrischen();
      if (n.weg) { P.planen(); return; }
      N = null;
      P.navigiere("text", x.id);
    }, function (f) { if (n.weg) { B.fehlerToast(f); return; } n.laeuft = false; n.fehler = B.fehlerText(f); P.planen(); B.fokus("wst-neu-titel"); });
  }
  /** Der Aufbau einer Vorlage im Kleinen: je Baustein eine Form aus Flächen und Linien. */
  function skizze(v) {
    function z(b, o) { return h("span", { class: "wst-z", "data-dick": o ? "1" : null, style: "width:" + b }); }
    function drei(f) { return h("span", { class: "wst-reihe" }, [0, 1, 2].map(f)); }
    function form(b) {
      switch (b.art) {
        case "aufmacher": return h("span", { class: "wst-band" }, z("46%", 1), z("62%"));
        case "aufruf": return h("span", { class: "wst-band", "data-akzent": "1" }, z("40%", 1));
        case "ueberschrift": return z("38%", 1);
        case "karten": case "angebote": return drei(function () { return h("span", { class: "wst-kasten" }, z("70%", 1), z("100%")); });
        case "personen": case "stimmen": return drei(function () { return h("span", { class: "wst-person" }, h("span", { class: "wst-punkt" }), z("80%")); });
        case "kennzahlen": return drei(function () { return h("span", { class: "wst-person" }, z("36%", 1), z("64%")); });
        case "bild_text": return h("span", { class: "wst-reihe" }, h("span", { class: "wst-bild" }), h("span", { class: "wst-stapel" }, z("100%"), z("100%"), z("60%")));
        case "zeitleiste": case "fragen": return h("span", { class: "wst-stapel" }, [0, 1].map(function (i) { return h("span", { class: "wst-schritt" }, h("span", { class: "wst-punkt", "data-klein": "1" }), z(i ? "54%" : "70%")); }));
        case "textliste": return h("span", { class: "wst-stapel" }, [0, 1].map(function () { return h("span", { class: "wst-schritt" }, h("span", { class: "wst-bild", "data-klein": "1" }), z("60%")); }));
        default: return h("span", { class: "wst-stapel" }, z("100%"), z("72%"));
      }
    }
    return h("span", { class: "wst-skizze", "aria-hidden": "true" }, v ? v.bloecke.slice(0, 5).map(form) : [z("44%", 1), z("0")]);
  }
  function neuFenster() {
    if (!N) return null;
    var l = vorlagen();
    return B.fenster({ k: "wst-neu-fenster", titel: t("wst.neu"), icon: "file-plus", breite: "680px", onSchliessen: schliessen,
      inhalt: h("form", { class: "wst-neu", novalidate: true, autocomplete: "off", onSubmit: function (e) { e.preventDefault(); anlegen(); } },
        h("div", { class: "wst-feld" },
          h("label", { class: "wst-feld-name", for: "wst-neu-titel" }, t("wst.titel")),
          h("input", { class: "input", id: "wst-neu-titel", "data-k": "wst-neu-titel", type: "text", maxlength: "200", value: N.titel, "aria-invalid": N.fehler ? "true" : null, "aria-describedby": N.fehler ? "wst-neu-fehler" : "wst-neu-hilfe",
            onInput: function (e) { N.titel = e.target.value; if (N.fehler) { N.fehler = null; P.planen(); } } }),
          N.fehler ? h("p", { class: "wst-fehler", id: "wst-neu-fehler", role: "alert" }, icon("warning-circle"), h("span", null, N.fehler)) : h("p", { class: "wst-hilfe", id: "wst-neu-hilfe" }, t("wst.titelText") + (N.erste ? " " + t("wst.ersteStart") : ""))),
        h("fieldset", { class: "wst-feld wst-vorlagen-feld", disabled: N.laeuft || null },
          h("legend", { class: "wst-feld-name" }, t("wst.vorlage")),
          h("div", { class: "wst-vorlagen" }, VORLAGEN.map(function (k) {
            var an = N.vorlage === k;
            return h("label", { class: "wst-vorlage", "data-an": an ? "1" : null },
              h("input", { type: "radio", class: "pb-unsichtbar", name: "wst-vorlage", value: k, checked: an, "data-k": "wst-vorlage-" + k, onChange: function () { waehlen(k); } }),
              skizze(vorlage(l, k)), h("span", { class: "wst-vorlage-name" }, t(k === "leer" ? "wst.leer" : "text.v_" + k)));
          }))),
        // Enter im Titel legt an; der sichtbare Knopf steht im Fuß des Fensters.
        h("button", { type: "submit", class: "pb-unsichtbar", tabindex: "-1", "aria-hidden": "true" }, t("wst.anlegen"))),
      fuss: B.aktionKnopf({ icon: N.laeuft ? "circle-notch" : "plus", text: t(N.laeuft ? "wst.legtAn" : "wst.anlegen"), aus: N.laeuft, k: "wst-neu-ja", onClick: anlegen }, "btn-primary") });
  }
  // Ein anderer Weg schließt das Fenster; wird gerade angelegt, öffnet sich die Seite danach nicht mehr.
  P.beiWegwechsel(function () { if (N) { N.weg = true; N = null; } U = null; F = null; });

  // ------------------------------------------------------------ Seite
  function ansicht(s) {
    var leer = !s.seiten.length, ohneStart = !leer && !s.seiten.some(function (x) { return x.startseite || x.slug === "/"; });
    if (N) N.erste = leer || ohneStart;
    return {
      anzahl: s.seiten.length || null,
      primaer: leer ? null : { icon: "file-plus", text: t("wst.neu"), k: "wst-neu", onClick: oeffnen },
      inhalt: [leer ? B.leer({ icon: "browsers", titel: t("wst.leerTitel"), text: t("wst.leerText"), k: "wst-leer", primaer: { icon: "file-plus", text: t("wst.neu"), k: "wst-neu", onClick: oeffnen },
        sekundaer: { icon: "files", text: t("wst.vorschlag"), k: "wst-erste-seiten", onClick: function () { P.werkstatt.ersteSeiten("wst-erste-seiten"); } } })
        : h("div", { class: "wst" }, ohneStart ? B.hinweis({ art: "warnung", icon: "house", k: "wst-ohne-start", titel: t("wst.ohneStart"), text: t("wst.ohneStartText") }) : null, h("p", { class: "web-p" }, t("wst.text")), tabelle(s)), P.websiteAufbau.ansageRegion()],
      dialog: U ? umFenster() : F ? startFrage() : neuFenster()
    };
  }
  P.websiteSeiten = { ansicht: ansicht, neu: oeffnen };
})();
