/* Publisher · Stand eines Texts auf der Website und sein Verlauf (ab 0.3.0 als Teil von
 * app/einreichung.js; ab 0.9.0 nur noch die Website, docs/TEXTE.md). Bausteine für den Text
 * (seiten/text.js):
 *
 *   P.textstatus.marke(d, {k, onClick}) Symbol mit dem Stand auf der Website hinter dem Titel in der
 *                                      Kopfzeile (ab 1.0.0, statt des Chips neben dem Titel): grau, grün
 *                                      veröffentlicht; das Schild beim Zeigen nennt den Stand (Nicht auf
 *                                      Website veröffentlicht / Für Website vorgemerkt / Geplant mit
 *                                      Zeitpunkt / Auf Website veröffentlicht / Von Website zurückgezogen,
 *                                      dazu, was vorgemerkt ist) und erklärt ihn in einem Satz.
 *   P.textstatus.verlaufFensterOeffnen(kopf, zurueck)
 *                                      der ganze Verlauf als Fenster (Tabelle, zugänglich, Esc schließt;
 *                                      der Fokus kehrt auf `zurueck` zurück). Aus dem Menü ⋯ der Liste
 *                                      „Alle Texte“ und aus „Versionen und Verlauf“ im Editor. Die
 *                                      Kurzübersicht am Symbol der Kachel entfiel mit den Kacheln (1.0.0).
 *   P.textstatus.kopfzeile(kopf)       ein Hinweis, wenn die Arbeitsrevision neuer ist als die Version
 *                                      auf der Website (sonst nichts).
 *   P.textstatus.website(d, o)         Teil „Wo erscheint der Text?“ der Angaben (ab Etappe 1 von
 *                                      docs/VEREINFACHUNG.md; ab 1.0.0 ohne Chip und Verlauf): wo der Text erscheint
 *                                      (ab Etappe 2c: nur hier, Seite der Website mit Adresse und
 *                                      Startseite, Beitrag im Blog), „Erscheint am“ für einen Beitrag,
 *                                      der noch nie online war, und was mit dem nächsten
 *                                      „Veröffentlichen“ hinausgeht.
 *   P.textstatus.fenster()             offene Fenster (der Text zeichnet sie).
 *
 * Befehle: text_verlauf {id, letzte?} → {eintraege: [{id, art, zeit, revision?, revisionen?: {von, bis},
 * daten?}], weitere}; text_website_setzen {id, ort?, adresse?, startseite?, erscheintAm?} → Textkopf
 * mit ort, slug, startseite, geplantAm, zurueckgehalten, websiteAenderung und status {website, ausstehend?,
 * websiteRevision?, onlineRevision?, erscheintAm?, erscheintRevision?, planbar}. `erscheintAm`:
 * RFC 3339 mit Versatz; leer heißt „sofort“. */
(function () {
  "use strict";
  var h = P.h, icon = P.icon, t = P.t;

  P.texte("ts", {
    de: {
      w_nicht_online: "Nicht auf Website veröffentlicht", w_vorbereitet: "Für Website vorgemerkt", w_online: "Auf Website veröffentlicht", w_zurueckgezogen: "Von Website zurückgezogen",
      a_neue_revision: "neue Version vorgemerkt", a_zurueckziehen: "Zurückziehen vorgemerkt", verlauf: "Verlauf",
      verlaufGanz: "Gesamten Verlauf anzeigen", verlaufTitel: "Verlauf · {t}",
      verlaufLeer: "Noch keine Einträge.", spalteZeit: "Zeitpunkt", spalteEreignis: "Ereignis",
      spalteMeta: "Angaben", e_angelegt: "Angelegt", e_bearbeitet: "Bearbeitet",
      e_website_vorgemerkt: "Zur Veröffentlichung vorgemerkt", e_website_vorgemerkt_zurueck: "Zum Zurückziehen vorgemerkt",
      e_website_veroeffentlicht: "Auf der Website veröffentlicht", e_website_zurueckgezogen: "Von der Website zurückgezogen",
      e_blogbild: "Titelbild geändert", rev: "Version {n}", revBis: "Version {von} bis {bis}",
      neuer: "Die Website zeigt Version {w}, gespeichert ist Version {r}. Sie geht mit dem nächsten „Veröffentlichen“ hinaus.",
      ort: "Wo erscheint der Text?", ort_hier: "Nur in der Schreibwerkstatt", ort_hierText: "Erscheint nicht auf der Website",
      m_hier: "Er steht nur hier in der Schreibwerkstatt und erscheint nicht auf der Website.", m_nicht_online: "Die Website zeigt ihn nicht.",
      m_vorbereitet: "Er erscheint mit dem nächsten „Veröffentlichen“ auf der Website.", m_geplant: "Er erscheint zum geplanten Zeitpunkt auf der Website.",
      m_online: "Die Website zeigt ihn in der zuletzt veröffentlichten Version.", m_zurueckgezogen: "Die Website zeigt ihn nicht mehr.", m_klick: "Ein Klick zeigt, wo er erscheint.",
      ort_seite: "Seite der Website", ort_seiteText: "Mit eigener Adresse, im Menü", ort_beitrag: "Beitrag im Blog", ort_beitragText: "Mit Datum, im Blog und im Feed",
      adresse: "Adresse", adresseSetzen: "Adresse übernehmen", adresseText: "Gilt im Entwurf sofort, online mit dem nächsten „Veröffentlichen“",
      istStartseite: "Das ist die Startseite (/). Eine andere Seite kann sie ablösen.", zurStartseite: "Zur Startseite machen",
      wartet_ort: "Der neue Ort gilt mit dem nächsten „Veröffentlichen“.", zurueckgehalten: "Zuletzt zurückgehalten.",
      wartet_neu: "Kommt mit dem nächsten „Veröffentlichen“ auf die Website.", wartet_revision: "Die gespeicherte Version geht mit dem nächsten „Veröffentlichen“ hinaus.",
      wartet_entfernen: "Geht mit dem nächsten „Veröffentlichen“ von der Website.", wartet_zeitpunkt: "Der neue Termin gilt mit dem nächsten „Veröffentlichen“.",
      neuerVorgemerkt: "Version {w} ist vorgemerkt, die Website zeigt noch Version {o}. Sie erscheint mit der nächsten Veröffentlichung der Website.",
      zurueckVorgemerkt: "Der Text ist zum Zurückziehen vorgemerkt und verschwindet mit der nächsten Veröffentlichung der Website.",
      e_sonst: "Geändert",
      w_geplant: "Geplant", geplantFuer: "Erscheint am {zeit}", erscheintAm: "Erscheint am",
      erscheintLeer: "Leer lassen: Der Text erscheint mit der nächsten Veröffentlichung der Website.",
      erscheintSetzen: "Zeitpunkt übernehmen",
      nochVeroeffentlichen: "Die Website enthält ihn noch nicht. Veröffentliche sie vor diesem Zeitpunkt, dann erscheint er pünktlich.",
      laeuftNicht: "Läuft Publisher zum Zeitpunkt nicht, erscheint der Beitrag beim nächsten Start.",
      nurSolange: "Aufgaben laufen nur, solange Publisher läuft."
    },
    en: {
      w_nicht_online: "Not published on website", w_vorbereitet: "Queued for website", w_online: "Published on website", w_zurueckgezogen: "Withdrawn from website",
      a_neue_revision: "new version queued", a_zurueckziehen: "withdrawal queued", verlauf: "History",
      verlaufGanz: "Show full history", verlaufTitel: "History · {t}", verlaufLeer: "No entries yet.",
      spalteZeit: "Time", spalteEreignis: "Event", spalteMeta: "Details", e_angelegt: "Created",
      e_bearbeitet: "Edited", e_website_vorgemerkt: "Queued for publication", e_website_vorgemerkt_zurueck: "Queued for withdrawal",
      e_website_veroeffentlicht: "Published on the website", e_website_zurueckgezogen: "Withdrawn from the website",
      e_blogbild: "Cover image changed", rev: "Version {n}", revBis: "Version {von} to {bis}",
      neuer: "The website shows version {w}, version {r} is saved. It goes out with the next “Publish”.",
      ort: "Where does the text appear?", ort_hier: "Only in the writing workshop", ort_hierText: "Does not appear on the website",
      m_hier: "It only lives here in the writing workshop and does not appear on the website.", m_nicht_online: "The website does not show it.",
      m_vorbereitet: "It appears on the website with the next “Publish”.", m_geplant: "It appears on the website at the scheduled time.",
      m_online: "The website shows it in the last published version.", m_zurueckgezogen: "The website no longer shows it.", m_klick: "Click to see where it appears.",
      ort_seite: "Page of the website", ort_seiteText: "With its own address, in the menu", ort_beitrag: "Blog post", ort_beitragText: "With a date, in the blog and the feed",
      adresse: "Address", adresseSetzen: "Apply address", adresseText: "Applies to the draft at once, online with the next “Publish”",
      istStartseite: "This is the home page (/). Another page can take its place.", zurStartseite: "Make it the home page",
      wartet_ort: "The new place applies with the next “Publish”.", zurueckgehalten: "Held back last time.",
      wartet_neu: "Goes on the website with the next “Publish”.", wartet_revision: "The saved version goes out with the next “Publish”.",
      wartet_entfernen: "Leaves the website with the next “Publish”.", wartet_zeitpunkt: "The new date applies with the next “Publish”.",
      neuerVorgemerkt: "Version {w} is queued; the website still shows version {o}. It appears with the next website publication.",
      zurueckVorgemerkt: "The text is queued for withdrawal and disappears with the next website publication.",
      e_sonst: "Changed",
      w_geplant: "Scheduled", geplantFuer: "Appears on {zeit}", erscheintAm: "Appears on",
      erscheintLeer: "Leave empty: the text appears with the next website publication.",
      erscheintSetzen: "Apply time",
      nochVeroeffentlichen: "The website does not contain it yet. Publish the website before that time and it appears on time.",
      laeuftNicht: "If Publisher is not running at that time, the post appears at the next start.",
      nurSolange: "Tasks only run while Publisher is running."
    },
    fr: {
      w_nicht_online: "Non publié sur le site", w_vorbereitet: "Programmé pour le site", w_online: "Publié sur le site", w_zurueckgezogen: "Retiré du site",
      a_neue_revision: "nouvelle version programmée", a_zurueckziehen: "retrait programmé", verlauf: "Historique",
      verlaufGanz: "Afficher tout l’historique", verlaufTitel: "Historique · {t}",
      verlaufLeer: "Pas encore d’entrées.", spalteZeit: "Moment", spalteEreignis: "Événement",
      spalteMeta: "Détails", e_angelegt: "Créé", e_bearbeitet: "Modifié", e_website_vorgemerkt: "Programmé pour publication",
      e_website_vorgemerkt_zurueck: "Retrait programmé", e_website_veroeffentlicht: "Publié sur le site", e_website_zurueckgezogen: "Retiré du site",
      e_blogbild: "Image de couverture modifiée", rev: "Version {n}", revBis: "Versions {von} à {bis}",
      neuer: "Le site affiche la version {w}, la version {r} est enregistrée. Elle part au prochain « Publier ».",
      ort: "Où le texte paraît-il ?", ort_hier: "Seulement dans l’atelier d’écriture", ort_hierText: "N’apparaît pas sur le site",
      m_hier: "Il ne se trouve qu’ici, dans l’atelier d’écriture, et n’apparaît pas sur le site.", m_nicht_online: "Le site ne l’affiche pas.",
      m_vorbereitet: "Il apparaît sur le site au prochain « Publier ».", m_geplant: "Il apparaît sur le site à l’heure prévue.",
      m_online: "Le site l’affiche dans la dernière version publiée.", m_zurueckgezogen: "Le site ne l’affiche plus.", m_klick: "Un clic montre où il apparaît.",
      ort_seite: "Page du site", ort_seiteText: "Avec sa propre adresse, dans le menu", ort_beitrag: "Article du blog", ort_beitragText: "Avec une date, dans le blog et le flux",
      adresse: "Adresse", adresseSetzen: "Appliquer l’adresse", adresseText: "S’applique tout de suite au brouillon, en ligne au prochain « Publier »",
      istStartseite: "C’est la page d’accueil (/). Une autre page peut la remplacer.", zurStartseite: "En faire la page d’accueil",
      wartet_ort: "Le nouvel emplacement s’applique au prochain « Publier ».", zurueckgehalten: "Retenu la dernière fois.",
      wartet_neu: "Arrive sur le site au prochain « Publier ».", wartet_revision: "La version enregistrée part au prochain « Publier ».",
      wartet_entfernen: "Quitte le site au prochain « Publier ».", wartet_zeitpunkt: "La nouvelle date s’applique au prochain « Publier ».",
      neuerVorgemerkt: "La version {w} est programmée ; le site affiche encore la version {o}. Elle apparaîtra à la prochaine publication du site.",
      zurueckVorgemerkt: "Le texte est programmé pour retrait et disparaîtra à la prochaine publication du site.",
      e_sonst: "Modifié",
      w_geplant: "Date fixée", geplantFuer: "Paraît le {zeit}", erscheintAm: "Paraît le",
      erscheintLeer: "Laisser vide : le texte paraît à la prochaine publication du site.",
      erscheintSetzen: "Appliquer l’heure",
      nochVeroeffentlichen: "Le site ne le contient pas encore. Publie le site avant ce moment et il paraîtra à l’heure.",
      laeuftNicht: "Si Publisher ne tourne pas à ce moment-là, l’article paraît au prochain démarrage.",
      nurSolange: "Les tâches ne s’exécutent que lorsque Publisher est ouvert."
    },
    es: {
      w_nicht_online: "No publicado en el sitio", w_vorbereitet: "Programado para el sitio", w_online: "Publicado en el sitio", w_zurueckgezogen: "Retirado del sitio",
      a_neue_revision: "nueva versión programada", a_zurueckziehen: "retirada programada", verlauf: "Historial",
      verlaufGanz: "Mostrar todo el historial", verlaufTitel: "Historial · {t}",
      verlaufLeer: "Aún no hay entradas.", spalteZeit: "Momento", spalteEreignis: "Evento",
      spalteMeta: "Datos", e_angelegt: "Creado", e_bearbeitet: "Editado", e_website_vorgemerkt: "Programado para publicación",
      e_website_vorgemerkt_zurueck: "Retirada programada", e_website_veroeffentlicht: "Publicado en el sitio",
      e_website_zurueckgezogen: "Retirado del sitio",
      e_blogbild: "Imagen de portada cambiada", rev: "Versión {n}", revBis: "Versiones {von} a {bis}",
      neuer: "El sitio muestra la versión {w}; está guardada la versión {r}. Sale con el próximo «Publicar».",
      ort: "¿Dónde aparece el texto?", ort_hier: "Solo en el taller de escritura", ort_hierText: "No aparece en el sitio web",
      m_hier: "Solo está aquí, en el taller de escritura, y no aparece en el sitio web.", m_nicht_online: "El sitio no lo muestra.",
      m_vorbereitet: "Aparece en el sitio con el próximo «Publicar».", m_geplant: "Aparece en el sitio a la hora programada.",
      m_online: "El sitio lo muestra en la última versión publicada.", m_zurueckgezogen: "El sitio ya no lo muestra.", m_klick: "Un clic muestra dónde aparece.",
      ort_seite: "Página del sitio", ort_seiteText: "Con su propia dirección, en el menú", ort_beitrag: "Entrada del blog", ort_beitragText: "Con fecha, en el blog y en el feed",
      adresse: "Dirección", adresseSetzen: "Aplicar la dirección", adresseText: "Se aplica enseguida al borrador, en línea con el próximo «Publicar»",
      istStartseite: "Es la página de inicio (/). Otra página puede sustituirla.", zurStartseite: "Convertirla en página de inicio",
      wartet_ort: "El nuevo lugar se aplica con el próximo «Publicar».", zurueckgehalten: "Retenido la última vez.",
      wartet_neu: "Llega al sitio con el próximo «Publicar».", wartet_revision: "La versión guardada sale con el próximo «Publicar».",
      wartet_entfernen: "Sale del sitio con el próximo «Publicar».", wartet_zeitpunkt: "La nueva fecha se aplica con el próximo «Publicar».",
      neuerVorgemerkt: "La versión {w} está programada; el sitio aún muestra la versión {o}. Aparecerá con la próxima publicación del sitio.",
      zurueckVorgemerkt: "El texto está programado para retirarse y desaparecerá con la próxima publicación del sitio.",
      e_sonst: "Modificado",
      w_geplant: "Con fecha fijada", geplantFuer: "Se publica el {zeit}", erscheintAm: "Se publica el",
      erscheintLeer: "Déjalo vacío: el texto aparece con la próxima publicación del sitio.",
      erscheintSetzen: "Aplicar la hora",
      nochVeroeffentlichen: "El sitio aún no lo contiene. Publica el sitio antes de ese momento y aparecerá a tiempo.",
      laeuftNicht: "Si Publisher no está abierto en ese momento, la entrada aparece en el siguiente inicio.",
      nurSolange: "Las tareas solo se ejecutan mientras Publisher está abierto."
    }
  });


  function zeit(iso, art) { return iso ? P.zeit(iso, art || "datum") : ""; }

  // ------------------------------------------------------------ Stand
  /** Der Name des Stands; geplant mit dem Zeitpunkt in der Sprache der Oberfläche. */
  function standName(s) { return t("ts.w_" + s.website) + (s.website === "geplant" && s.erscheintAm ? " · " + P.zeit(s.erscheintAm) : ""); }
  /** Der Stand auf der Website als Symbol hinter dem Titel in der Kopfzeile (ab 1.0.0, o = {k, onClick}):
   *  grau, solange die Website den Text nicht zeigt, grün, sobald er veröffentlicht ist (geplant mit dem
   *  Kalender, eine wartende Änderung mit einem Punkt). Beim Zeigen und mit dem Fokus erklärt ein Schild
   *  den Stand (Esc blendet es aus), ein Klick zeigt, wo der Text erscheint. */
  function marke(d, o) {
    var k = d.kopf || {}, s = k.status;
    if (!s || !s.website) return null;
    var name = standName(s) + (s.ausstehend ? " · " + t("ts.a_" + s.ausstehend) : "");
    var satz = k.websiteAenderung ? t("ts.wartet_" + k.websiteAenderung) : t("ts.m_" + ((k.ort || "hier") === "hier" && s.website === "nicht_online" ? "hier" : s.website));
    function still(ev, an) { if (an) ev.currentTarget.setAttribute("data-still", "1"); else ev.currentTarget.removeAttribute("data-still"); }
    return h("button", { class: "ei-marke", type: "button", "data-k": o.k || null, "data-wert": s.website, "data-ausstehend": s.ausstehend ? "1" : null,
        "aria-label": name, "aria-describedby": "ei-marke-satz ei-marke-klick", onClick: o.onClick || null,
        onKeydown: function (ev) { if (ev.key === "Escape" && !ev.currentTarget.hasAttribute("data-still")) { ev.preventDefault(); ev.stopPropagation(); still(ev, true); } },
        onMouseleave: function (ev) { still(ev, false); }, onBlur: function (ev) { still(ev, false); } },
      icon(s.website === "geplant" ? "calendar-dots" : "globe-simple"),
      s.ausstehend || k.websiteAenderung ? h("span", { class: "ei-marke-punkt", "aria-hidden": "true" }) : null,
      h("span", { class: "ei-marke-tipp", role: "tooltip" },
        h("b", null, name), h("span", { id: "ei-marke-satz" }, satz), h("span", { class: "ei-marke-klick", id: "ei-marke-klick" }, t("ts.m_klick"))));
  }

  // ------------------------------------------------------------ Zeitpunkt (geplante Beiträge)
  function zwei(n) { return (n < 10 ? "0" : "") + n; }
  /** RFC 3339 → Wert eines Felds `datetime-local` (Ortszeit, auf Minuten). */
  function ortszeit(iso) {
    var d = iso ? new Date(iso) : null;
    if (!d || isNaN(d)) return "";
    return d.getFullYear() + "-" + zwei(d.getMonth() + 1) + "-" + zwei(d.getDate()) + "T" + zwei(d.getHours()) + ":" + zwei(d.getMinutes());
  }
  /** Wert eines Felds `datetime-local` → RFC 3339 mit dem Versatz der Ortszeit an diesem Tag (der Kern
   *  verlangt die Zeitzone, damit der Zeitpunkt nicht je nach Rechner etwas anderes meint). Leer bleibt
   *  leer („sofort“). */
  function zeitpunkt(wert) {
    var m = /^(\d{4}-\d\d-\d\dT\d\d:\d\d)(:\d\d)?$/.exec(String(wert || "").trim());
    if (!m) return "";
    var d = new Date(m[1] + (m[2] || ""));
    if (isNaN(d)) return "";
    var v = -d.getTimezoneOffset(), a = Math.abs(v);
    return m[1] + (m[2] || ":00") + (v < 0 ? "-" : "+") + zwei(Math.floor(a / 60)) + ":" + zwei(a % 60);
  }

  // ------------------------------------------------------------ Verlauf
  function ereignisName(e) {
    if (e.art === "website_vorgemerkt" && e.daten && e.daten.aktion === "zurueckziehen") return t("ts.e_website_vorgemerkt_zurueck");
    if (e.art === "website_schutz" && e.daten && e.daten.aktion) return t("ts.e_website_schutz_" + e.daten.aktion);
    var k = "ts.e_" + e.art, x = t(k);
    return x === k ? t("ts.e_sonst") : x;
  }
  function ereignisMeta(e) {
    var teile = [];
    if (e.revisionen && e.revisionen.von != null && e.revisionen.bis != null && e.revisionen.von !== e.revisionen.bis) teile.push(t("ts.revBis", { von: e.revisionen.von, bis: e.revisionen.bis }));
    else if (e.revision != null) teile.push(t("ts.rev", { n: e.revision }));
    return teile.join(" · ");
  }

  function verlaufDaten(id) { return B.daten("ts-verlauf:" + id, "text_verlauf", { id: id }); }
  function verlaufFensterOeffnen(kopf, zurueck) {
    B.neuLaden("ts-verlauf:" + kopf.id);
    P.setze({ offen: null, tsVerlauf: { id: kopf.id, titel: kopf.titel || "", zurueck: zurueck } });
    B.fokus("ei-verlauf-fenster-zu");
  }
  function verlaufFenster() {
    var v = P.zustand.tsVerlauf;
    if (!v) return null;
    // Der Fokus kehrt auf den Auslöser zurück (Menü ⋯ der Zeile, Knopf im Editor).
    function zu() { var z = v.zurueck; P.setze({ tsVerlauf: null }); if (z) B.fokus(z); }
    var e = verlaufDaten(v.id);
    return B.fenster({ k: "ei-verlauf-fenster", titel: t("ts.verlaufTitel", { t: v.titel }), icon: "clock-counter-clockwise", breite: "820px", onSchliessen: zu,
      inhalt: B.jeNach(e, t("ts.verlauf"), function (w) {
        var l = w.eintraege || [];
        return [
          !l.length ? h("p", null, t("ts.verlaufLeer")) : h("div", { class: "ei-tabelle-rahmen" }, h("table", { class: "ei-tabelle", role: "table" },
            // Rollen ausdrücklich: Auf dem Handy stehen die Zellen untereinander (display:block), die
            // Tabelle bleibt für Vorlesende eine Tabelle; data-spalte trägt den sichtbaren Spaltennamen.
            h("thead", { role: "rowgroup" }, h("tr", { role: "row" }, h("th", { scope: "col", role: "columnheader" }, t("ts.spalteZeit")), h("th", { scope: "col", role: "columnheader" }, t("ts.spalteEreignis")), h("th", { scope: "col", role: "columnheader" }, t("ts.spalteMeta")))),
            h("tbody", { role: "rowgroup" }, l.map(function (x) {
              var meta = ereignisMeta(x);
              return h("tr", { "data-art": x.art, role: "row" }, h("td", { role: "cell", "data-spalte": t("ts.spalteZeit") }, h("time", { datetime: x.zeit }, zeit(x.zeit, "kurz"))), h("td", { role: "cell", "data-spalte": t("ts.spalteEreignis") }, ereignisName(x)),
                h("td", { role: "cell", "data-spalte": t("ts.spalteMeta"), "data-leer": meta ? null : "1" }, meta));
            })))),
          null];
      }) });
  }

  // ------------------------------------------------------------ Kopfzeile im Text
  function kopfzeile(k) {
    var s = (k && k.status) || {};
    var hinweis = null;
    if (s.website === "online" && s.ausstehend === "zurueckziehen") hinweis = t("ts.zurueckVorgemerkt");
    else if (s.website === "online" && s.ausstehend === "neue_revision") hinweis = t("ts.neuerVorgemerkt", { w: s.websiteRevision, o: s.onlineRevision });
    else if (s.onlineRevision != null && k.revision > s.onlineRevision && (s.websiteRevision == null || s.websiteRevision === s.onlineRevision)) hinweis = t("ts.neuer", { w: s.onlineRevision, r: k.revision });
    if (!hinweis) return null;
    return h("div", { class: "ei-kopf", "data-k": "ei-kopf" },
      h("span", { class: "ei-hinweis", role: "note" }, icon("info"), h("span", null, hinweis)));
  }

  // ------------------------------------------------------------ Status unter Veröffentlichung
  function nachText(d, x) {
    if (x && x.status) { d.kopf = Object.assign(d.kopf || {}, x); }
    if (x && typeof x.veroeffentlicht === "boolean") d.kopf.veroeffentlicht = x.veroeffentlicht;
    delete (P.zustand.daten || {}).texte; B.neuLaden("ts-verlauf:" + d.id); B.neuLaden("ts-verlauf:" + d.id + ":kurz");
    P.planen();
  }
  /** Hinweise zu einem geplanten Text: Enthält die letzte Veröffentlichung ihn noch nicht, muss
   *  vorher veröffentlicht werden; Aufgaben laufen nur, solange Publisher läuft. */
  function geplantHinweise(s) {
    return s.website === "geplant" ? h("div", { class: "ei-plan-hinweise", "data-k": "ei-geplant", role: "note" },
      s.erscheintRevision == null ? h("p", { "data-k": "ei-geplant-veroeffentlichen" }, icon("warning-circle"), h("span", null, t("ts.nochVeroeffentlichen"))) : null,
      h("p", null, icon("info"), h("span", null, t("ts.laeuftNicht"))),
      h("p", null, icon("info"), h("span", null, t("ts.nurSolange")))) : null;
  }
  var ORTE = ["hier", "seite", "beitrag"];
  /** Ab Etappe 1 (docs/VEREINFACHUNG.md, V2) für das Original: wo der Text erscheint (ab Etappe 2c;
   *  Chip und Verlauf stehen ab 1.0.0 im Kopf des Editors), „Erscheint am“ für einen Beitrag, der noch
   *  nie online war (text_website_setzen).
   *  Ort und Zeitpunkt sind der Wunsch; hinaus geht er mit „Veröffentlichen“ oben rechts, bis dahin
   *  sagt eine Zeile, was wartet. Adresse und Startseite einer Seite gelten im Entwurf sofort. Die
   *  Startseite bleibt eine Seite, bis eine andere sie ablöst. o = {hinweis} aus text.js. */
  function website(d, o) {
    var k = d.kopf || {}, s = k.status || {}, ort = k.ort || "hier", ae = k.websiteAenderung, z = d.websiteAuftrag || (d.websiteAuftrag = {});
    function setzen(arg) {
      if (z.laeuft) return;
      z.laeuft = true; P.planen();
      Verbindung.befehl("text_website_setzen", Object.assign({ id: d.id }, arg)).then(function (x) {
        z.laeuft = false; d.erscheintEingabe = null; d.adresseEingabe = null; d.adresseFehler = null;
        nachText(d, x);
        if (P.veroeff) P.veroeff.auffrischen();
        if (arg.erscheintAm && P.werkstatt) P.werkstatt.hintergrundFragen("geplant");
      }, function (f) {
        z.laeuft = false;
        // Eine belegte oder reservierte Adresse steht am Feld, alles andere als Meldung.
        if (f && f.details && f.details.feld === "adresse") d.adresseFehler = B.fehlerText(f); else B.toast(B.fehlerText(f), null, true);
        P.planen();
      });
    }
    var gespeichert = "/" + (k.slug || ""), adresse = d.adresseEingabe != null ? d.adresseEingabe : gespeichert;
    function seite() {
      if (k.startseite) return h("p", { class: "ei-hinweis ei-startseite", "data-k": "ei-startseite" }, icon("house"), h("span", null, t("ts.istStartseite")));
      return h("div", { class: "ei-plan", "data-k": "ei-adresse" },
        h("label", { class: "ei-plan-feld" }, h("span", { class: "pb-label" }, t("ts.adresse")),
          h("input", { class: "input", type: "text", "data-k": "ei-adresse-feld", value: adresse, spellcheck: "false", autocomplete: "off", maxlength: "200",
            "aria-invalid": d.adresseFehler ? "true" : null, "aria-describedby": "ei-adresse-hinweis",
            onInput: function (ev) { d.adresseEingabe = ev.target.value; }, onChange: function (ev) { d.adresseEingabe = ev.target.value; P.planen(); },
            onKeydown: function (ev) { if (ev.key === "Enter") { ev.preventDefault(); setzen({ adresse: ev.target.value }); } } })),
        h("p", { class: d.adresseFehler ? "ei-fehler" : "ei-leise", id: "ei-adresse-hinweis", role: d.adresseFehler ? "alert" : null }, d.adresseFehler || t("ts.adresseText")),
        h("div", { class: "ei-knoepfe" },
          adresse !== gespeichert ? B.knopf({ icon: "check", text: t("ts.adresseSetzen"), k: "ei-adresse-setzen", aus: z.laeuft, onClick: function () { setzen({ adresse: d.adresseEingabe }); } }) : null,
          B.knopf({ icon: "house", text: t("ts.zurStartseite"), k: "ei-zur-startseite", aus: z.laeuft, onClick: function () { setzen({ startseite: true }); } })));
    }
    // Gelesen beim Klick, nicht beim Zeichnen: Wer tippt und gleich klickt, hat das Feld erst beim
    // Verlassen bestätigt, und neu gezeichnet ist dann noch nicht. Leer heißt „sofort“.
    function aktuell() { return d.erscheintEingabe != null ? d.erscheintEingabe : ortszeit(k.geplantAm); }
    var eingabe = aktuell();
    return [
      h("fieldset", { class: "ei-ort", "data-k": "ei-ort", disabled: z.laeuft || null },
        h("legend", { class: "pb-unsichtbar" }, t("ts.ort")),
        ORTE.map(function (x) {
          return h("label", { class: "ei-ort-wahl", "data-an": ort === x ? "1" : null },
            h("input", { type: "radio", name: "ei-ort", value: x, checked: ort === x, "data-k": "ei-ort-" + x, disabled: k.startseite && x !== "seite" || null, onChange: function () { setzen({ ort: x }); } }),
            h("span", null, h("b", null, t("ts.ort_" + x)), h("span", null, t("ts.ort_" + x + "Text"))));
        })),
      ort === "seite" ? seite() : null,
      ort === "beitrag" && s.planbar ? h("div", { class: "ei-plan", "data-k": "ei-plan" },
        h("label", { class: "ei-plan-feld" }, h("span", { class: "pb-label" }, t("ts.erscheintAm")),
          h("input", { class: "input", type: "datetime-local", "data-k": "ei-erscheint-am", value: eingabe, min: ortszeit(new Date().toISOString()),
            max: ortszeit(new Date(Date.now() + 365 * 864e5).toISOString()), "aria-describedby": "ei-plan-leer",
            onInput: function (ev) { d.erscheintEingabe = ev.target.value; }, onChange: function (ev) { d.erscheintEingabe = ev.target.value; P.planen(); } })),
        h("p", { class: "ei-leise", id: "ei-plan-leer" }, t("ts.erscheintLeer")),
        eingabe !== ortszeit(k.geplantAm) ? B.knopf({ icon: "calendar-check", text: t("ts.erscheintSetzen"), k: "ei-erscheint-setzen", aus: z.laeuft, onClick: function () { setzen({ erscheintAm: zeitpunkt(aktuell()) }); } }) : null) : null,
      ae ? h("div", { class: "ei-wartet", "data-k": "ei-wartet", "data-aenderung": ae, role: "status" }, icon("cloud-arrow-up"),
        h("span", null, t("ts.wartet_" + ae), k.zurueckgehalten ? " " + t("ts.zurueckgehalten") : null)) : null,
      geplantHinweise(s),
      o.hinweis ? h("div", { class: "ei-leise ei-status-hinweis", "data-k": "text-status-hinweis" }, o.hinweis) : null
    ];
  }
  function fenster() { return verlaufFenster(); }

  P.stil("textstatus", [
    // Stand in der Kopfzeile: grau, veröffentlicht grün; das Schild darunter, über einer Brücke erreichbar.
    ".ei-marke { position:relative; flex:none; display:inline-flex; align-items:center; justify-content:center; width:28px; height:28px; margin-left:-2px; padding:0; border:0; border-radius:var(--radius-md); background:transparent; color:var(--pub-text-muted); cursor:pointer; }",
    ".ei-marke > i { font-size:18px; }",
    ".ei-marke:hover { background:var(--pub-hover-bg); }",
    // Ein klares Grün (4,3:1 auf Weiß), die Fläche des Symbols leicht gefüllt.
    ".ei-marke[data-wert='online'] { color:#1f8a5b; }",
    ".ei-marke[data-wert='online'] > .pb-symbol circle:not(.fill) { fill:currentColor; fill-opacity:.16; }",
    ".ei-marke-punkt { position:absolute; top:3px; right:3px; width:7px; height:7px; border-radius:50%; background:var(--pub-accent); box-shadow:0 0 0 2px var(--pub-surface); }",
    ".ei-marke-tipp { display:none; position:absolute; z-index:60; top:calc(100% + 8px); left:-6px; width:max-content; max-width:min(300px, calc(100vw - 32px)); padding:10px 12px; box-sizing:border-box; flex-direction:column; gap:4px; text-align:left; white-space:normal; cursor:default;",
    "  background:var(--pub-surface); color:var(--pub-text); border:1px solid var(--pub-border); border-radius:var(--radius-md); box-shadow:var(--pub-shadow-menu); font:400 13px/1.45 var(--font-ui); }",
    ".ei-marke-tipp::before { content:''; position:absolute; left:0; right:0; top:-10px; height:10px; }",
    ".ei-marke-tipp > b { font-weight:600; }",
    ".ei-marke-klick { color:var(--pub-text-muted); }",
    ".ei-marke:is(:hover, :focus-visible):not([data-still]) > .ei-marke-tipp { display:flex; }",
    "@media (hover: none) { .ei-marke:hover > .ei-marke-tipp { display:none; } }",
    // Mit dem Finger ein Ziel von 44 px; das Symbol bleibt so groß.
    "@media (pointer: coarse) { .ei-marke { width:44px; height:44px; margin:0 0 0 -8px; } .ei-marke-punkt { top:11px; right:11px; } .ei-marke-tipp { left:2px; } }",
    "@media (forced-colors: active) { .ei-marke[data-wert='online'] { color:LinkText; } .ei-marke-tipp { border-color:CanvasText; } }",
    ".ei-ausstehend { margin-left:2px; color:var(--pub-accent); font-weight:700; }",
    ".ei-leise { color:var(--pub-text-muted); font-size:13px; line-height:1.45; }",
    ".ei-tabelle-rahmen { overflow-x:auto; }",
    ".ei-tabelle { width:100%; border-collapse:collapse; font-size:14px; }",
    ".ei-tabelle th, .ei-tabelle td { text-align:left; padding:8px 10px; border-bottom:1px solid var(--pub-border); vertical-align:top; }",
    ".ei-tabelle th { font-weight:600; color:var(--pub-text-muted); font-size:12px; text-transform:uppercase; letter-spacing:.06em; }",
    // Handy (ab 0.3.2): ein Eintrag je Ereignis, die Spaltennamen über den Werten.
    "@media (max-width: 600px) { .ei-tabelle, .ei-tabelle tbody, .ei-tabelle tr, .ei-tabelle td { display:block; } .ei-tabelle thead { position:absolute; width:1px; height:1px; overflow:hidden; clip:rect(0 0 0 0); } .ei-tabelle tr { padding:10px 0; border-bottom:1px solid var(--pub-border); } .ei-tabelle td { padding:2px 0; border:0; } .ei-tabelle td[data-leer] { display:none; } .ei-tabelle td::before { content:attr(data-spalte); display:block; font-size:12px; font-weight:600; color:var(--pub-text-muted); } }",
    ".ei-kopf { display:flex; flex-direction:column; gap:6px; font-size:13px; padding:0 0 12px; }",
    ".ei-hinweis { display:flex; gap:6px; align-items:flex-start; color:var(--pub-text-muted); line-height:1.45; }",
    ".ei-status-zeile { display:flex; gap:10px; align-items:center; flex-wrap:wrap; }",
    ".ei-ort { display:flex; flex-direction:column; gap:8px; border:0; margin:0; padding:0; max-width:60ch; }",
    ".ei-ort-wahl { display:flex; gap:10px; align-items:flex-start; padding:10px 12px; border:1px solid var(--pub-border); border-radius:var(--radius-md); cursor:pointer; font-size:14px; line-height:1.45; }",
    ".ei-ort-wahl[data-an] { border-color:var(--pub-accent); background:var(--pub-selected-bg); }",
    ".ei-ort-wahl > input { margin-top:3px; width:18px; height:18px; flex:none; accent-color:var(--pub-accent); }",
    ".ei-ort-wahl > span { display:flex; flex-direction:column; gap:2px; }",
    ".ei-ort-wahl > span > span { font-size:13px; color:var(--pub-text-muted); }",
    ".ei-ort-wahl:has(input:disabled) { cursor:not-allowed; opacity:.6; }",
    ".ei-fehler { color:var(--pub-danger); font-size:13px; line-height:1.45; margin:0; }",
    ".ei-knoepfe { display:flex; flex-wrap:wrap; gap:8px; }",
    ".ei-startseite { max-width:60ch; font-size:14px; }",
    ".ei-wartet { display:flex; flex-wrap:wrap; align-items:center; gap:8px 10px; max-width:60ch; font-size:14px; line-height:1.45; }",
    ".ei-wartet > i { color:var(--pub-accent); font-size:18px; }",
    ".ei-wartet > span { flex:1 1 220px; }",
    ".ei-status-hinweis { max-width:60ch; line-height:1.5; }",
    ".ei-plan { display:flex; flex-direction:column; gap:6px; padding-top:8px; max-width:60ch; }",
    ".ei-plan-feld { display:flex; flex-direction:column; gap:4px; }",
    ".ei-plan-feld .input { max-width:260px; }",
    ".ei-plan .btn { align-self:flex-start; }",
    ".ei-plan-hinweise { display:flex; flex-direction:column; gap:4px; padding-top:8px; max-width:60ch; font-size:14px; line-height:1.45; }",
    ".ei-plan-hinweise p { display:flex; gap:6px; align-items:flex-start; margin:0; }",
  ].join("\n"));

  P.textstatus = { marke: marke, verlaufFensterOeffnen: verlaufFensterOeffnen, kopfzeile: kopfzeile,
    website: website, fenster: fenster, ereignisName: ereignisName, standName: standName };
})();
