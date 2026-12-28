/* Die Bausteine nach docs/VEREINFACHUNG.md 4.3 (ab Etappe 2d): vier Gruppen Text, Bilder, Gestaltung und
 * Website, ohne Randnotiz, Kapitelauftakt und Vergleich (ihre Blöcke bleiben lesbar). Ab Etappe 3 ein
 * Eintrag „Bild und Text“ (Seite des Bildes im Baustein) und eine Galerie, deren Anordnung „Folge“ die
 * frühere Bildfolge ist: Bilder mit Unterschrift und Bildtexten, bearbeitet hier (P.bau.inhalt). Ab Etappe 2c (Seiten sind
 * Texte): Aufmacher {titel, cta, link, medien}, Aufruf {titel, cta,
 * link}, Neueste Beiträge (art „textliste“, {titel}) und Kontaktformular {titel, medien, alt, bildZuerst}.
 * Der Haupttext dieser vier ist das Feld „t“ des Blocks (mit Formaten), alles andere sind schlichte Felder.
 * Im Blatt sieht ein Baustein aus wie auf der Website, und man schreibt direkt darin (P.bau.inhalt,
 * stil/editor-abschnitte.css); was kein Text ist, steht an einem Werkzeug mit Aufklappfeld oder Menü.
 * Die Daten bleiben Teil der normalen Revision und durchlaufen dieselbe Prüfung der Medien. */
(function(){
  "use strict";
  var h=P.h,t=P.t,icon=P.icon;
  var namen={
    de:{aufmacher:"Aufmacher",aufruf:"Aufruf",textliste:"Neueste Beiträge",kontaktformular:"Kontaktformular",cta:"Text des Knopfs",link:"Ziel des Knopfs (/kontakt oder https://…)",kartenziel:"Ziel der Karte (/seite oder https://…)",einleitung:"Einleitung",hinweis:"Hinweis über dem Formular",textlisteText:"Zeigt die veröffentlichten Beiträge des Blogs, neueste zuerst.",formularText:"Felder und Texte des Formulars sind fest. Ob es Briefe annimmt, steht unter Website › Angaben.",einpassen:"Einpassen",spalten:"Spalten",karten:"Karten",kennzahlen:"Kennzahlen",fragen:"Fragen & Antworten",zeitleiste:"Zeitleiste oder Schritte",abschnitt:"Abschnitt mit Hintergrund",hintergrund:"Hintergrund",sanft:"Sanft",kraeftig:"Kräftig",form:"Darstellung",formZeit:"Zeitleiste",formSchritte:"Schritte",checkliste:"Checkliste",trennlinie:"Trennlinie",titel:"Titel",text:"Text",wert:"Wert",frage:"Frage",antwort:"Antwort",zeit:"Zeitpunkt",neu:"Eintrag hinzufügen",entfernen:"Eintrag entfernen",bild:"Bild auswählen",bildWeg:"Bild entfernen",unterschrift:"Bildunterschrift",alt:"Bildbeschreibung",sprechblase:"Sprechblase",gedankenblase:"Gedankenblase",erzaehlkasten:"Erzählkasten",blaseWeg:"Bildtext entfernen",blase:"Bildtext",stimmen:"Stimmen",personen:"Personen",angebote:"Angebote",zitat:"Zitat",name:"Name",rolle:"Rolle",preis:"Preis",punkte:"Punkte, einer je Zeile",personenziel:"Link (/seite oder https://…)",knopfText:"Text des Knopfs",knopfZiel:"Ziel des Knopfs (/kontakt oder https://…)",hervorgehoben:"Hervorheben",vor:"Nach vorn",nach:"Nach hinten",eintragHoch:"Eintrag nach oben",eintragRunter:"Eintrag nach unten",eintrag:"Eintrag {n}",empfohlen:"Empfohlen"},
    en:{aufmacher:"Hero",aufruf:"Call to action",textliste:"Latest posts",kontaktformular:"Contact form",cta:"Button text",link:"Button target (/contact or https://…)",kartenziel:"Card target (/page or https://…)",einleitung:"Introduction",hinweis:"Note above the form",textlisteText:"Shows the published blog posts, newest first.",formularText:"The fields and texts of the form are fixed. Website › Details shows whether it accepts letters.",einpassen:"Fit page",spalten:"Columns",karten:"Cards",kennzahlen:"Key figures",fragen:"Questions & answers",zeitleiste:"Timeline or steps",abschnitt:"Section with background",hintergrund:"Background",sanft:"Soft",kraeftig:"Strong",form:"Display",formZeit:"Timeline",formSchritte:"Steps",checkliste:"Checklist",trennlinie:"Divider",titel:"Title",text:"Text",wert:"Value",frage:"Question",antwort:"Answer",zeit:"Date",neu:"Add entry",entfernen:"Remove entry",bild:"Choose image",bildWeg:"Remove image",unterschrift:"Caption",alt:"Image description",sprechblase:"Speech bubble",gedankenblase:"Thought bubble",erzaehlkasten:"Narration box",blaseWeg:"Remove image text",blase:"Image text",stimmen:"Testimonials",personen:"People",angebote:"Offers",zitat:"Quote",name:"Name",rolle:"Role",preis:"Price",punkte:"Points, one per line",personenziel:"Link (/page or https://…)",knopfText:"Button text",knopfZiel:"Button target (/contact or https://…)",hervorgehoben:"Highlight",vor:"Move earlier",nach:"Move later",eintragHoch:"Move entry up",eintragRunter:"Move entry down",eintrag:"Entry {n}",empfohlen:"Recommended"},
    fr:{aufmacher:"Ouverture",aufruf:"Appel à l’action",textliste:"Derniers articles",kontaktformular:"Formulaire de contact",cta:"Texte du bouton",link:"Cible du bouton (/contact ou https://…)",kartenziel:"Cible de la carte (/page ou https://…)",einleitung:"Introduction",hinweis:"Note au-dessus du formulaire",textlisteText:"Affiche les articles publiés du blog, les plus récents d’abord.",formularText:"Les champs et textes du formulaire sont fixes. Site web › Informations indique s’il accepte des lettres.",einpassen:"Ajuster la page",spalten:"Colonnes",karten:"Cartes",kennzahlen:"Chiffres clés",fragen:"Questions et réponses",zeitleiste:"Chronologie ou étapes",abschnitt:"Section avec fond",hintergrund:"Fond",sanft:"Doux",kraeftig:"Intense",form:"Affichage",formZeit:"Chronologie",formSchritte:"Étapes",checkliste:"Liste de contrôle",trennlinie:"Séparateur",titel:"Titre",text:"Texte",wert:"Valeur",frage:"Question",antwort:"Réponse",zeit:"Date",neu:"Ajouter une entrée",entfernen:"Supprimer l’entrée",bild:"Choisir une image",bildWeg:"Retirer l’image",unterschrift:"Légende",alt:"Description de l’image",sprechblase:"Bulle de dialogue",gedankenblase:"Bulle de pensée",erzaehlkasten:"Encadré narratif",blaseWeg:"Retirer le texte d’image",blase:"Texte d’image",stimmen:"Témoignages",personen:"Personnes",angebote:"Offres",zitat:"Citation",name:"Nom",rolle:"Rôle",preis:"Prix",punkte:"Points, un par ligne",personenziel:"Lien (/page ou https://…)",knopfText:"Texte du bouton",knopfZiel:"Cible du bouton (/contact ou https://…)",hervorgehoben:"Mettre en avant",vor:"Avancer",nach:"Reculer",eintragHoch:"Monter l’entrée",eintragRunter:"Descendre l’entrée",eintrag:"Entrée {n}",empfohlen:"Recommandé"},
    es:{aufmacher:"Portada",aufruf:"Llamada a la acción",textliste:"Últimas entradas",kontaktformular:"Formulario de contacto",cta:"Texto del botón",link:"Destino del botón (/contacto o https://…)",kartenziel:"Destino de la tarjeta (/pagina o https://…)",einleitung:"Introducción",hinweis:"Nota sobre el formulario",textlisteText:"Muestra las entradas publicadas del blog, las más recientes primero.",formularText:"Los campos y textos del formulario son fijos. En Sitio web › Datos se ve si acepta cartas.",einpassen:"Ajustar página",spalten:"Columnas",karten:"Tarjetas",kennzahlen:"Cifras clave",fragen:"Preguntas y respuestas",zeitleiste:"Cronología o pasos",abschnitt:"Sección con fondo",hintergrund:"Fondo",sanft:"Suave",kraeftig:"Intenso",form:"Visualización",formZeit:"Cronología",formSchritte:"Pasos",checkliste:"Lista de control",trennlinie:"Separador",titel:"Título",text:"Texto",wert:"Valor",frage:"Pregunta",antwort:"Respuesta",zeit:"Fecha",neu:"Añadir entrada",entfernen:"Eliminar entrada",bild:"Elegir imagen",bildWeg:"Retirar imagen",unterschrift:"Pie de imagen",alt:"Descripción de la imagen",sprechblase:"Bocadillo de diálogo",gedankenblase:"Bocadillo de pensamiento",erzaehlkasten:"Caja narrativa",blaseWeg:"Retirar texto de imagen",blase:"Texto de imagen",stimmen:"Testimonios",personen:"Personas",angebote:"Ofertas",zitat:"Cita",name:"Nombre",rolle:"Función",preis:"Precio",punkte:"Puntos, uno por línea",personenziel:"Enlace (/pagina o https://…)",knopfText:"Texto del botón",knopfZiel:"Destino del botón (/contacto o https://…)",hervorgehoben:"Destacar",vor:"Adelantar",nach:"Retrasar",eintragHoch:"Subir la entrada",eintragRunter:"Bajar la entrada",eintrag:"Entrada {n}",empfohlen:"Recomendado"}
  };P.texte("bau",namen);
  // Platzhalter leerer Felder und die Werkzeuge an einem Baustein (Ziel, Bild, Bildtext, Hervorheben).
  P.texte("bau", {
    de: { phTitel: "Überschrift", phLead: "Was dazugehört, in einem Satz.", phSatz: "Ein Satz dazu.", phKnopf: "Knopftext", phWert: "Zahl", phWertText: "Was sie zählt", phFrage: "Eine Frage", phAntwort: "Die Antwort darauf.", phZeit: "Jahr oder Datum", phZitat: "Was gesagt wurde.", phPunkte: "Ein Punkt je Zeile", phFormular: "Ein Satz über dem Formular.",
      linkTitel: "Ziel des Links", linkSetzen: "Link festlegen", linkZu: "Link zu {x}", ohneZielKontakt: "Ohne Ziel führt der Knopf zur Seite mit dem Kontaktformular. Gibt es keine, erscheint er nicht.", ohneZielBlog: "Ohne Ziel führt der Knopf zur Seite mit den Beiträgen. Gibt es keine, erscheint er nicht.",
      altHilfe: "Beschreibt das Bild für alle, die es nicht sehen.", bildMenue: "Bild bearbeiten", blaseNeu: "Bildtext hinzufügen", hervorhebenAus: "Nicht mehr hervorheben", formMail: "E-Mail-Adresse", formBetreff: "Betreff", formNachricht: "Nachricht", formSenden: "Nachricht senden" },
    en: { phTitel: "Heading", phLead: "What it is about, in one sentence.", phSatz: "One sentence about it.", phKnopf: "Button text", phWert: "Number", phWertText: "What it counts", phFrage: "A question", phAntwort: "The answer to it.", phZeit: "Year or date", phZitat: "What was said.", phPunkte: "One point per line", phFormular: "One sentence above the form.",
      linkTitel: "Link target", linkSetzen: "Set link", linkZu: "Link to {x}", ohneZielKontakt: "Without a target, the button leads to the page with the contact form. If there is none, it does not appear.", ohneZielBlog: "Without a target, the button leads to the page with the posts. If there is none, it does not appear.",
      altHilfe: "Describes the image for everyone who cannot see it.", bildMenue: "Edit image", blaseNeu: "Add image text", hervorhebenAus: "Stop highlighting", formMail: "Email address", formBetreff: "Subject", formNachricht: "Message", formSenden: "Send message" },
    fr: { phTitel: "Titre", phLead: "De quoi il s’agit, en une phrase.", phSatz: "Une phrase à ce sujet.", phKnopf: "Texte du bouton", phWert: "Chiffre", phWertText: "Ce qu’il compte", phFrage: "Une question", phAntwort: "La réponse.", phZeit: "Année ou date", phZitat: "Ce qui a été dit.", phPunkte: "Un point par ligne", phFormular: "Une phrase au-dessus du formulaire.",
      linkTitel: "Cible du lien", linkSetzen: "Définir le lien", linkZu: "Lien vers {x}", ohneZielKontakt: "Sans cible, le bouton mène à la page du formulaire de contact. S’il n’y en a pas, il n’apparaît pas.", ohneZielBlog: "Sans cible, le bouton mène à la page des articles. S’il n’y en a pas, il n’apparaît pas.",
      altHilfe: "Décrit l’image pour les personnes qui ne la voient pas.", bildMenue: "Modifier l’image", blaseNeu: "Ajouter un texte d’image", hervorhebenAus: "Ne plus mettre en avant", formMail: "Adresse e-mail", formBetreff: "Objet", formNachricht: "Message", formSenden: "Envoyer le message" },
    es: { phTitel: "Título", phLead: "De qué se trata, en una frase.", phSatz: "Una frase sobre ello.", phKnopf: "Texto del botón", phWert: "Cifra", phWertText: "Lo que cuenta", phFrage: "Una pregunta", phAntwort: "La respuesta.", phZeit: "Año o fecha", phZitat: "Lo que se dijo.", phPunkte: "Un punto por línea", phFormular: "Una frase sobre el formulario.",
      linkTitel: "Destino del enlace", linkSetzen: "Definir el enlace", linkZu: "Enlace a {x}", ohneZielKontakt: "Sin destino, el botón lleva a la página con el formulario de contacto. Si no hay ninguna, no aparece.", ohneZielBlog: "Sin destino, el botón lleva a la página con las entradas. Si no hay ninguna, no aparece.",
      altHilfe: "Describe la imagen para quienes no pueden verla.", bildMenue: "Editar la imagen", blaseNeu: "Añadir texto de imagen", hervorhebenAus: "Dejar de destacar", formMail: "Correo electrónico", formBetreff: "Asunto", formNachricht: "Mensaje", formSenden: "Enviar mensaje" }
  });
  var definitionen=[
    ["ueberschrift","text-h-one"],["liste","list-bullets"],["zitat","quotes"],["infokasten","info"],["tabelle","table"],["fragen","question"],
    ["abbildung","image"],["bild_text","image-square"],["galerie","images-square"],["einbettung","play-circle"],
    ["aufmacher","browser"],["spalten","columns"],["karten","cards"],["kennzahlen","chart-bar"],["zeitleiste","folge"],["aufruf","megaphone-simple"],["abschnitt","selection-background"],["trennlinie","minus"],
    ["textliste","newspaper"],["kontaktformular","paper-plane-tilt"],["stimmen","chats-circle"],["personen","users-three"],["angebote","tag"]
  ];
  function symbol(n){return icon(n,null,n==="folge"?{class:"ta-folge-icon"}:null);}
  function name(k){return namen.de[k]?t("bau."+k):k==="abbildung"?t("textBedienung.bild"):k==="liste"?t("text.aufzaehlung"):t("text."+k);}
  /* Die Gruppen der Galerie „Einfügen“ (editor_abschnitte.js › katalog; dort auch ihre Namen und Symbole). */
  var gruppen = [
    { id: "text", arten: ["ueberschrift", "liste", "zitat", "infokasten", "tabelle", "fragen"] },
    { id: "bilder", arten: ["abbildung", "bild_text", "galerie", "einbettung"] },
    { id: "gestaltung", arten: ["aufmacher", "spalten", "karten", "kennzahlen", "zeitleiste", "aufruf", "abschnitt", "trennlinie"] },
    // Ab dem Baukasten: dazu Stimmen, Personen und Angebote; die Galerie zeigt sie als fertige Abschnitte.
    { id: "website", arten: ["textliste", "kontaktformular", "stimmen", "personen", "angebote"] },
    // Ab 1.0.0: die Seitenvorlagen (bis dahin unter einem leeren Text), eingefügt von seiten/text.js.
    { id: "vorlagen", arten: [], vorlagen: [["startseite", "house"], ["ueber", "user"], ["team", "users-three"], ["angebot", "tag"], ["projekt", "briefcase"], ["kontakt", "envelope-simple"]] }
  ];
  /** Bausteine mit Titel (Gruppe „Website“ und Abschnitt): eigener Aufbau in `website`. */
  var WEBSITE = ["aufmacher", "aufruf", "abschnitt", "textliste", "kontaktformular"];
  /** Alle Bausteine: [[art, symbol], …]. */
  function liste(){return definitionen;}
  function bauen(k,neu){
    var b=neu(k);
    if(k==="karten")b.daten={eintraege:[{titel:"",text:""},{titel:"",text:""}],spalten:2};
    if(k==="kennzahlen")b.daten={eintraege:[{wert:"",text:""},{wert:"",text:""},{wert:"",text:""}],spalten:3};
    if(k==="fragen")b.daten={eintraege:[{frage:"",antwort:""}]};
    if(k==="zeitleiste")b.daten={eintraege:[{zeit:"",titel:"",text:""},{zeit:"",titel:"",text:""}]};
    if(k==="checkliste"){b.text="\n";b.daten={erledigt:[]};}
    if(k==="aufmacher"||k==="aufruf")b.daten={titel:"",cta:"",link:""};
    if(k==="abschnitt")b.daten={titel:""};
    if(k==="textliste")b.daten={titel:t("bau.textliste")};
    if(k==="kontaktformular"){b.daten={titel:t("wkf.vTitel")};b.text=t("wkf.vText");}
    if(SAMMLUNG[k])b.daten={titel:"",eintraege:[0,1,2].map(function(){return eintragNeu(k);})};
    return b;
  }
  // ------------------------------------------------------------ Bausteine im Blatt
  /* Ein Baustein der Website sieht im Blatt aus wie sein Abschnitt auf der Website, und man schreibt direkt
   * darin (stil/editor-abschnitte.css; der Aufbau folgt src/website/darstellung.rs und themes/basis.css).
   * Darum gibt es hier keine Beschriftungen und keine Kästen um Felder: Ein Feld ist der Text selbst, sein
   * Name steht im aria-label, leer zeigt es einen grauen Platzhalter. Was keine Schrift ist, liegt außerhalb
   * des Textflusses (`data-bedien`, absolut gesetzt) und erscheint mit dem Zeiger oder dem Fokus:
   *   - das Symbol „Link“ an Knopf, Karte und Person mit einem Aufklappfeld für das Ziel,
   *   - Wechseln, Beschreibung und Entfernen an einem Bild,
   *   - das kleine Menü eines Eintrags (Verschieben, Hervorheben, Entfernen),
   *   - „+ Eintrag hinzufügen“ am Ende einer Sammlung.
   * Einstellungen (Anordnung, Spalten, Form, Hintergrund, Reihenfolge) stehen nur in der Leiste (`leiste`). */

  /** Ein schlichtes Textfeld (ohne Zeichenformate) in der Schrift seines Texts. Eine unsichtbare Abschrift
   *  derselben Zeilen (`data-wert`, ::after) gibt ihm Breite und Höhe: So wächst es mit dem Text, ohne dass
   *  jemand misst, auch im Druckbogen. x = {wert, name, platz, k, klasse, mehrzeilig, punkte (Haken je Zeile),
   *  sprache, ti, ro, vorher(), eingabe(v), ende(v), fokus()}. */
  function schriftfeld(x) {
    var wert = x.wert || "", klasse = "bs-feld" + (x.klasse ? " " + x.klasse : "");
    if (x.ro) return wert ? h("span", { class: klasse, "data-fest": "1" }, x.punkte ? punkteSpiegel(wert) : wert) : null;
    var huelle, spiegel;
    function abschreiben(v) {
      huelle.setAttribute("data-wert", v || x.platz || "");
      if (x.punkte) { var neu = punkteSpiegel(v || x.platz); spiegel.replaceWith(neu); spiegel = neu; }
    }
    if (x.punkte) spiegel = punkteSpiegel(wert || x.platz);
    huelle = h("span", { class: klasse, "data-wert": wert || x.platz || "", "data-punkte": x.punkte ? "1" : null }, spiegel || null,
      h("textarea", { class: "bs-eingabe", rows: 1, value: wert, placeholder: x.platz || "", "aria-label": x.name, maxlength: 2000, lang: x.sprache || null, spellcheck: "false", tabindex: x.ti || null, "data-k": x.k,
        onFocus: x.fokus, onBeforeinput: x.vorher, onClick: x.klick || null,
        onKeydown: function (e) { if (e.key === "Enter" && !x.mehrzeilig && !e.isComposing) { e.preventDefault(); naechstesFeld(e.target); } },
        onInput: function (e) {
          var el = e.target, v = el.value;
          // Eine Zeile bleibt eine Zeile, auch wenn etwas Mehrzeiliges eingefügt wird.
          if (!x.mehrzeilig && /[\r\n]/.test(v)) { var s = el.selectionStart; v = v.replace(/[\r\n]+/g, " "); el.value = v; el.setSelectionRange(s, s); }
          abschreiben(v); x.eingabe(v);
        },
        onChange: x.ende ? function (e) { x.ende(e.target.value); } : null }));
    return huelle;
  }
  /** Punkte einer Liste: je Zeile ein Haken; der Text darunter ist unsichtbar und hält nur den Platz (das Feld liegt darüber). */
  function punkteSpiegel(v) { return h("span", { class: "bs-punkte-spiegel", "aria-hidden": "true" }, String(v || "").split("\n").map(function (z) { return h("span", null, z || "\u200b"); })); }
  /** Enter in einem einzeiligen Feld führt ins nächste Feld desselben Bausteins. */
  function naechstesFeld(el) {
    var b = el.closest(".ta-zinhalt"), l = b ? [].slice.call(b.querySelectorAll(".bs-eingabe, .ta-ed")) : [], n = l[l.indexOf(el) + 1];
    if (n) n.focus();
    return !!n;
  }
  /** Dasselbe für ein einzeiliges Feld mit Zeichenformaten: Vom Titel einer Karte geht es in ihren Text. Erst im
   *  letzten Feld des Bausteins legt Enter wie sonst einen Absatz dahinter an (text.js › tasten). */
  function enterWeiter(el) {
    var o = el._o, vorher = o && o.onKey;
    if (vorher) o.onKey = function (e, n) {
      if (e.key === "Enter" && !e.isComposing && !e.shiftKey && !e.ctrlKey && !e.metaKey && naechstesFeld(el)) { e.preventDefault(); return; }
      vorher(e, n);
    };
    return el;
  }
  /** Ein Werkzeug außerhalb des Textflusses: nur ein Symbol, der Name im Tooltip. */
  function werkzeug(o) {
    return h("button", { type: "button", class: "bs-wz", title: o.titel, "aria-label": o.aria || o.titel, "data-k": o.k, "data-an": o.an ? "1" : null, "data-falsch": o.falsch ? "1" : null, "data-gefahr": o.gefahr ? "1" : null, tabindex: o.ti || null,
      disabled: o.aus || null, "aria-haspopup": o.auf || null, "aria-expanded": o.auf ? String(!!o.offen) : null, onClick: o.onClick }, icon(o.icon));
  }
  /** Ein Aufklappfeld mit einer Eingabe (Ziel, Bildbeschreibung). Enter und Esc führen zum Auslöser zurück.
   *  x = {id, k (Kennung der Eingabe), titel, name, wert, knopf, zurueck, hilfe, fehler, vorher(), eingabe(v), ende(v), fokus()}. */
  function aufklappfeld(x) {
    return B.schwebe({ id: x.id, name: x.titel, knopf: x.knopf, breite: "min(320px, calc(100vw - 16px))", inhalt: B.istOffen(x.id) ? [
      h("label", { class: "bs-aufklapp" }, h("span", null, x.name),
        h("input", { class: "input", type: "text", value: x.wert || "", maxlength: 2000, "aria-invalid": x.fehler ? "true" : null, "data-k": x.k, onFocus: x.fokus, onBeforeinput: x.vorher,
          // Enter übernimmt und geht zum Auslöser zurück; Tab übernimmt und geht weiter ins nächste Feld des Bausteins.
          onKeydown: function (e) { if (e.key !== "Enter" && (e.key !== "Tab" || e.shiftKey)) return; if (x.ende) x.ende(e.target.value); B.schliessen(); if (e.key === "Enter") { e.preventDefault(); B.fokus(x.zurueck); } },
          onInput: function (e) { x.eingabe(e.target.value); }, onChange: x.ende ? function (e) { x.ende(e.target.value); } : null })),
      x.fehler || null, x.hilfe ? h("p", { class: "bs-hilfe" }, x.hilfe) : null] : null });
  }
  /** Die Bildbeschreibung (Alternativtext) eines Bildes: ein Werkzeug mit Aufklappfeld.
   *  o = {k, obj (mit `alt`), sichern(), geaendert(), fokus?, ti?}; auch für Galerien (bloecke.js). */
  function altWerkzeug(o) {
    var id = "bau-alt:" + o.k, offen = B.istOffen(id), zurueck = o.k + "-oeffnen";
    return aufklappfeld({ id: id, k: o.k, titel: t("bau.alt"), name: o.name || t("bau.alt"), wert: o.obj.alt, zurueck: zurueck, hilfe: t("bau.altHilfe"), fokus: o.fokus, vorher: o.sichern,
      eingabe: function (v) { o.obj.alt = v; o.geaendert(); },
      knopf: werkzeug({ icon: "text-aa", titel: t("bau.alt"), k: zurueck, auf: "dialog", offen: offen, an: !!o.obj.alt, ti: o.ti, onClick: function (e) { B.umschalten(id)(e); if (!offen) B.fokus(o.k); } }) });
  }
  /** Die Bildbeschreibung am Bild eines Blocks (text.js › blockBild: Bild, Bild und Text, Aufmacher, Kontaktformular). */
  function bildAlt(b, sichern, geaendert) {
    return h("span", { class: "bs-bild-werkzeuge bs-ui", "data-bedien": "1" }, altWerkzeug({ k: "bau-alt-" + b.id, obj: b.daten, sichern: sichern, geaendert: geaendert }));
  }
  /** Zwei benachbarte Einträge tauschen ihre Zeichenformate: Die Pfade tragen die Nummer des Eintrags (`e0_titel`, `p1_u`). */
  function formateTauschen(b, praefix, i, j) {
    var f = (b.daten || {}).formate, neu = {};
    if (!f) return;
    Object.keys(f).forEach(function (k) {
      var m = k.match(new RegExp("^" + praefix + "(\\d+)(_.*)$")), n = m ? +m[1] : -1;
      neu[n === i ? praefix + j + m[2] : n === j ? praefix + i + m[2] : k] = f[k];
    });
    b.daten.formate = neu;
  }

  /** Was die Bausteine zum Zeichnen brauchen, an ihren Block gebunden. o wie bisher aus text.js › blockInhalt:
   *  {d, b, text(ph), bild(), ro, sprache, sichern(), geaendert(), feld(pfad, txt, setzen, name, einzeilig)}. */
  function werkbank(o) {
    var d = o.d, b = o.b, ro = o.ro, kb = "bau-" + b.id, w = { b: b, d: d, o: o, ro: ro, kb: kb, dt: b.daten || (b.daten = {}) };
    function fertig() { o.geaendert(); P.planen(); }
    function gewaehlt() { d.fokusBlock = b.id; d.inlineAuswahl = null; }
    w.tun = function (fn, danach) { return function () { o.sichern(); fn(); fertig(); if (typeof danach === "function") danach(); else if (danach) B.fokus(danach); }; };

    /** Ein schlichtes Feld eines Objekts. x wie schriftfeld, dazu obj und f (Schlüssel) oder lesen() und schreiben(v, ende). */
    w.feld = function (x) {
      function schreiben(v, ende) { if (x.schreiben) x.schreiben(v, ende); else x.obj[x.f] = v; }
      return schriftfeld({ wert: x.lesen ? x.lesen() : x.obj[x.f], name: x.name, platz: x.platz || x.name, k: x.k, klasse: x.klasse, mehrzeilig: x.mehrzeilig, punkte: x.punkte, sprache: o.sprache, ro: ro, fokus: gewaehlt, vorher: o.sichern,
        eingabe: function (v) { schreiben(v, false); o.geaendert(); }, ende: function (v) { schreiben(v, true); fertig(); } });
    };
    /** Ein Feld mit Zeichenformaten (contenteditable aus text.js) in der Schrift `klasse`. */
    w.reich = function (obj, f, pfad, name, platz, klasse, einzeilig) {
      if (ro && !obj[f] && !P.inline.hatNotiz(b, pfad)) return null;
      var el = gestalten(o.feld(pfad, obj[f] || "", function (v) { obj[f] = v; }, name, einzeilig), klasse, platz);
      return einzeilig && !ro ? enterWeiter(el) : el;
    };
    /** Der Haupttext des Blocks (Feld „t“). */
    w.haupt = function (name, platz, klasse) { return ro && !b.text && !P.inline.hatNotiz(b, "t") ? null : gestalten(o.text(name), klasse, platz); };
    function gestalten(el, klasse, platz) { klasse.split(" ").forEach(function (k) { el.classList.add(k); }); el.setAttribute("data-platzhalter", platz); return el; }
    w.titel = function (klasse) { return w.feld({ obj: w.dt, f: "titel", name: t("bau.titel"), platz: t("bau.phTitel"), k: kb + "-0", klasse: klasse }); };

    /** Das Symbol „Link“ mit seinem Aufklappfeld; x = {k, name, lesen(), schreiben(v, ende), hilfe}. */
    w.link = function (x) {
      if (ro) return null;
      var id = "bau-link:" + x.k, offen = B.istOffen(id), wert = x.lesen(), gut = zielGut(wert), zurueck = x.k + "-oeffnen";
      return aufklappfeld({ id: id, k: x.k, titel: t("bau.linkTitel"), name: x.name, wert: wert, zurueck: zurueck, hilfe: gut && !wert ? x.hilfe : null, fehler: gut ? null : falsch(), fokus: gewaehlt, vorher: o.sichern,
        eingabe: function (v) { x.schreiben(v, false); o.geaendert(); }, ende: function (v) { x.schreiben(v, true); fertig(); },
        knopf: werkzeug({ icon: "link-simple", titel: wert ? t("bau.linkZu", { x: wert }) : t("bau.linkSetzen"), k: zurueck, auf: "dialog", offen: offen, an: !!wert, falsch: !gut, onClick: function (e) { B.umschalten(id)(e); if (!offen) B.fokus(x.k); } }) });
    };
    /** Ein falsches Ziel meldet sich im offenen Aufklappfeld, sonst am Baustein selbst (nie doppelt). */
    w.linkFehler = function (k, wert) { return ro || zielGut(wert) || B.istOffen("bau-link:" + k) ? null : falsch(); };
    function falsch() { return h("p", { class: "bl-fehler bs-ui", role: "alert" }, t("bl.linkFalsch")); }

    /** Ein Knopf wie auf der Website: Sein Text ist das Feld. x = {tk, zk, lesen(f), schreiben(f, v, ende), namen: [text, ziel], hilfe}. */
    w.knopf = function (x) {
      var text = x.lesen("text");
      if (ro) return text ? h("span", { class: "bs-knopf-platz" }, h("span", { class: "bs-knopf" }, h("span", { class: "bs-feld", "data-fest": "1" }, text))) : null;
      return [h("span", { class: "bs-knopf-platz" }, h("span", { class: "bs-knopf" },
          w.feld({ name: x.namen[0], platz: t("bau.phKnopf"), k: x.tk, lesen: function () { return x.lesen("text"); }, schreiben: function (v, ende) { x.schreiben("text", v, ende); } })),
          h("span", { class: "bs-knopf-link bs-ui", "data-bedien": "1" }, w.link({ k: x.zk, name: x.namen[1], hilfe: x.hilfe, lesen: function () { return x.lesen("ziel"); }, schreiben: function (v, ende) { x.schreiben("ziel", v, ende); } }))),
        w.linkFehler(x.zk, x.lesen("ziel"))];
    };

    w.bildWaehlen = function (obj, k) {
      return function () { P.bl.bildwahlOeffnen({ quelle: "bibliothek", einzeln: true, aktuell: obj.medien || null, zurueck: k, onFertig: function (l) { if (!l.length) return; o.sichern(); obj.medien = l[0].id; obj.alt = l[0].beschreibung || l[0].name || ""; fertig(); } }); };
    };
    /** Ein Bild aus der Bibliothek im Zuschnitt seines Platzes; leer ist der ganze Platz der Knopf „Bild auswählen“.
     *  `rund`: ein kleines rundes Bild (Stimmen), das selbst sein Menü öffnet. */
    w.bild = function (obj, k, klasse, rund) {
      var waehlen = w.bildWaehlen(obj, k), weg = w.tun(function () { obj.medien = null; obj.alt = ""; }, k);
      if (!obj.medien) return ro ? null : h("button", { type: "button", class: "bs-bild bs-bild-leer " + klasse, "data-k": k, title: rund ? t("bau.bild") : null, "aria-label": rund ? t("bau.bild") : null, onClick: waehlen }, icon("image"), rund ? null : h("span", null, t("bau.bild")));
      var img = h("img", { src: "/api/medien/" + encodeURIComponent(obj.medien) + "/vorschau", alt: obj.alt || "", title: null, onError: function (e) { e.target.replaceWith(icon("image")); } });
      if (ro) return h("span", { class: "bs-bild " + klasse }, img);
      var ak = k + "-alt";
      if (rund) {
        var id = "bau-bild:" + k, altId = "bau-alt:" + ak, offen = B.istOffen(id);
        var auf = h("button", { type: "button", class: "bs-bild bs-bild-knopf " + klasse, "data-k": k, title: t("bau.bildMenue"), "aria-label": t("bau.bildMenue"), "aria-haspopup": "menu", "aria-expanded": String(offen), onClick: function (e) { B.umschalten(id)(e); if (!offen) B.fokus(k + "-wechseln"); } }, img);
        if (B.istOffen(altId)) return aufklappfeld({ id: altId, k: ak, titel: t("bau.alt"), name: t("bau.alt"), wert: obj.alt, zurueck: k, hilfe: t("bau.altHilfe"), knopf: auf, vorher: o.sichern, fokus: gewaehlt, eingabe: function (v) { obj.alt = v; o.geaendert(); } });
        return B.menue({ id: id, name: t("bau.bildMenue"), knopf: auf, links: true, eintraege: [
          { icon: "image", text: t("textBedienung.bildWechseln"), k: k + "-wechseln", onClick: waehlen },
          { icon: "text-aa", text: t("bau.alt"), k: k + "-beschreiben", onClick: function () { P.setze({ offen: altId }); B.fokus(ak); } },
          "-", { icon: "trash", text: t("bau.bildWeg"), k: k + "-weg", gefahr: true, onClick: weg }] });
      }
      return h("span", { class: "bs-bild " + klasse }, img, h("span", { class: "bs-bild-werkzeuge bs-ui", "data-bedien": "1" },
        werkzeug({ icon: "image", titel: t("textBedienung.bildWechseln"), k: k, onClick: waehlen }),
        altWerkzeug({ k: ak, obj: obj, sichern: o.sichern, geaendert: o.geaendert, fokus: gewaehlt }),
        werkzeug({ icon: "trash", titel: t("bau.bildWeg"), k: k + "-weg", gefahr: true, onClick: weg })));
    };

    /** Ein Eintrag einer Sammlung mit seinen Werkzeugen. x = {l (Liste), i, art (Klasse), pfad („e“ oder „p“: Felder mit
     *  Formaten), nebeneinander, werkzeuge: […], mehr: [Menüeinträge]}. */
    w.eintrag = function (x, teile) {
      var l = x.l, i = x.i, ke = kb + "-e" + i, id = kb + "-menue:" + i, offen = B.istOffen(id), mk = ke + "-menue", nr = t("bau.eintrag", { n: i + 1 });
      function schieben(n) {
        return w.tun(function () { l.splice(i + n, 0, l.splice(i, 1)[0]); if (x.pfad) formateTauschen(b, x.pfad, i, i + n); }, kb + "-e" + (i + n) + "-menue");
      }
      var teil = ro ? null : h("span", { class: "bs-werkzeuge bs-ui", "data-bedien": "1" }, x.werkzeuge || null,
        B.menue({ id: id, name: nr, knopf: werkzeug({ icon: "dots-three", titel: nr, k: mk, auf: "menu", offen: offen, onClick: function (e) { B.umschalten(id)(e); if (!offen) B.fokus(ke + (i ? "-hoch" : l.length > 1 ? "-runter" : "-weg")); } }), eintraege: [
          i ? { icon: x.nebeneinander ? "arrow-left" : "arrow-up", text: t(x.nebeneinander ? "bau.vor" : "bau.eintragHoch"), k: ke + "-hoch", onClick: schieben(-1) } : null,
          i < l.length - 1 ? { icon: x.nebeneinander ? "arrow-right" : "arrow-down", text: t(x.nebeneinander ? "bau.nach" : "bau.eintragRunter"), k: ke + "-runter", onClick: schieben(1) } : null
        ].concat(x.mehr || [], l.length > 1 || (x.mehr || []).length ? ["-"] : [], [
          { icon: "trash", text: t("bau.entfernen"), gefahr: true, k: ke + "-weg", onClick: w.tun(function () { if (x.pfad) P.inline.listeEntfernen(b, x.pfad, i); l.splice(i, 1); }, function () { B.fokus(l.length ? kb + "-e" + Math.min(i, l.length - 1) + "-menue" : kb + "-neu"); }) }]) }));
      return h("section", { class: "ta-sammlung-eintrag bs-eintrag " + x.art, "data-hervorgehoben": x.hervor ? "1" : null, "data-k": ke + "-karte" }, teile, teil);
    };
    /** „+ Eintrag hinzufügen“ am Ende; bei der Höchstzahl fehlt es. Danach steht der Fokus im neuen Eintrag. */
    w.neu = function (l, max, neu) {
      if (ro || l.length >= max) return null;
      return h("div", { class: "bs-neu bs-ui", "data-bedien": "1" }, h("button", { type: "button", class: "bs-neu-knopf", "data-k": kb + "-neu", onClick: w.tun(function () { l.push(neu()); }, function () {
        var k = kb + "-e" + (l.length - 1) + "-karte";
        P.danach(function () { var s = document.querySelector(P.auswahl("data-k", k)), f = s && s.querySelector(".bs-eingabe, .ta-ed"); if (f) f.focus(); }, true);
      }) }, icon("plus"), h("span", null, t("bau.neu"))));
    };
    return w;
  }

  function inhalt(o) {
    var a = o.b.art, w = werkbank(o);
    if (a === "galerie") return folge(w);
    if (SAMMLUNG[a]) return baukasten(w, a);
    if (WEBSITE.indexOf(a) >= 0) return website(w, a);
    var zeichne = { karten: karten, kennzahlen: kennzahlen, fragen: fragen, zeitleiste: zeitleiste }[a];
    return zeichne ? zeichne(w, w.dt.eintraege || (w.dt.eintraege = [])) : null;
  }
  /** Karten: Bild (sobald eine Karte eins hat, zeigen alle ihren Platz, wie auf der Website), Titel, Text; Ziel am Symbol „Link“. */
  function karten(w, l) {
    var mitBild = l.some(function (e) { return e.medien; });
    return h("div", { class: "bs bs-karten ta-sammlung ta-sammlung-karten", "data-bilder": mitBild ? "1" : null }, h("div", { class: "bs-raster", "data-anzahl": String(Math.min(l.length, 4)) }, l.map(function (e, i) {
      var k = w.kb + "-e" + i, zk = k + "-link", bk = "bau-bild-" + w.b.id + "-" + i;
      return w.eintrag({ l: l, i: i, art: "bs-karte", pfad: "e", nebeneinander: true, werkzeuge: [
          mitBild ? null : werkzeug({ icon: "image", titel: t("bau.bild"), k: bk, onClick: w.bildWaehlen(e, bk) }),
          w.link({ k: zk, name: t("bau.kartenziel"), lesen: function () { return e.link; }, schreiben: function (v) { e.link = v; } })] },
        [mitBild ? w.bild(e, bk, "bs-karte-bild") : null,
          w.reich(e, "titel", "e" + i + "_titel", t("bau.titel"), t("bau.titel"), "bs-h3", true), w.reich(e, "text", "e" + i + "_text", t("bau.text"), t("bau.phSatz"), "bs-text"), w.linkFehler(zk, e.link)]);
    })), w.neu(l, 30, function () { return {}; }));
  }
  function kennzahlen(w, l) {
    return h("div", { class: "bs bs-kennzahlen ta-sammlung ta-sammlung-kennzahlen" }, h("div", { class: "bs-zahlen", "data-anzahl": String(Math.min(l.length, 4)) }, l.map(function (e, i) {
      return w.eintrag({ l: l, i: i, art: "bs-zahlfeld", pfad: "e", nebeneinander: true },
        [w.reich(e, "wert", "e" + i + "_wert", t("bau.wert"), t("bau.phWert"), "bs-zahl", true), w.reich(e, "text", "e" + i + "_text", t("bau.text"), t("bau.phWertText"), "bs-text")]);
    })), w.neu(l, 30, function () { return {}; }));
  }
  function fragen(w, l) {
    return h("div", { class: "bs bs-fragen ta-sammlung ta-sammlung-fragen" }, l.map(function (e, i) {
      return w.eintrag({ l: l, i: i, art: "bs-frage", pfad: "e" },
        [w.reich(e, "frage", "e" + i + "_frage", t("bau.frage"), t("bau.phFrage"), "bs-frage-titel", true), w.reich(e, "antwort", "e" + i + "_antwort", t("bau.antwort"), t("bau.phAntwort"), "bs-text")]);
    }), w.neu(l, 30, function () { return {}; }));
  }
  /** Zeitleiste mit Punkten an einer Linie oder, als Form „Schritte“, mit Nummern (der Zeitpunkt bleibt in den Daten). */
  function zeitleiste(w, l) {
    var schritte = w.dt.form === "schritte";
    return h("div", { class: "bs bs-zeitleiste ta-sammlung ta-sammlung-zeitleiste" + (schritte ? " ta-schritte-form" : "") }, l.map(function (e, i) {
      return w.eintrag({ l: l, i: i, art: schritte ? "bs-schritt" : "bs-zeitpunkt", pfad: "e" },
        [schritte ? h("span", { class: "bs-schritt-nr", "aria-hidden": "true" }, String(i + 1)) : w.reich(e, "zeit", "e" + i + "_zeit", t("bau.zeit"), t("bau.phZeit"), "bs-zeit", true),
          w.reich(e, "titel", "e" + i + "_titel", t("bau.titel"), t("bau.titel"), "bs-stark", true), w.reich(e, "text", "e" + i + "_text", t("bau.text"), t("bau.phSatz"), "bs-text")]);
    }), w.neu(l, 30, function () { return {}; }));
  }
  /** Die Galerie als Folge (frühere Bildfolge): Bildtafeln mit Unterschrift und Bildtexten (Blasen). */
  function folge(w) {
    var l = w.dt.bilder || (w.dt.bilder = []), b = w.b, ro = w.ro;
    return h("div", { class: "bs bs-folge ta-bildfolge" }, h("div", { class: "bs-folge-raster", "data-spalten": String([1, 2, 3].indexOf(w.dt.spalten) >= 0 ? w.dt.spalten : 2) }, l.map(function (bild, i) {
      var bk = "bau-bild-" + b.id + "-" + i, id = w.kb + "-blase:" + i, offen = B.istOffen(id), blasen = bild.blasen || [];
      return w.eintrag({ l: l, i: i, art: "bs-tafel ta-bildfeld", pfad: "p", nebeneinander: true, werkzeuge: [blasen.length >= 12 ? null :
          B.menue({ id: id, name: t("bau.blaseNeu"), knopf: werkzeug({ icon: "chats-circle", titel: t("bau.blaseNeu"), k: w.kb + "-e" + i + "-blase", auf: "menu", offen: offen, onClick: function (e) { B.umschalten(id)(e); if (!offen) B.fokus(w.kb + "-e" + i + "-blase-sprache"); } }),
            eintraege: BLASEN.map(function (x) { return { icon: "plus", text: t("bau." + x[1]), k: w.kb + "-e" + i + "-blase-" + x[0], onClick: w.tun(function () { (bild.blasen || (bild.blasen = [])).push({ art: x[0], text: "" }); }) }; }) })] },
        [w.bild(bild, bk, "bs-tafel-bild"), w.reich(bild, "unterschrift", "p" + i + "_u", t("bau.unterschrift"), t("bau.unterschrift"), "bs-unterschrift"),
          blasen.map(function (blase, bi) {
            var name = t("bau." + (BLASEN.find(function (x) { return x[0] === blase.art; }) || BLASEN[0])[1]);
            return h("div", { class: "bs-blase ta-bildblase", "data-art": blase.art }, w.reich(blase, "text", "p" + i + "_b" + bi, name, name, "bs-blase-text"),
              ro ? null : h("span", { class: "bs-blase-weg bs-ui", "data-bedien": "1" }, werkzeug({ icon: "x", titel: t("bau.blaseWeg"), k: bk + "-blase-weg-" + bi, onClick: w.tun(function () { P.inline.listeEntfernen(b, "p" + i + "_b", bi); blasen.splice(bi, 1); }) })));
          })]);
    })), w.neu(l, 60, function () { return { medien: null, blasen: [] }; }));
  }
  var BLASEN = [["sprache", "sprechblase"], ["gedanke", "gedankenblase"], ["erzaehlung", "erzaehlkasten"]];

  /* Stimmen (höchstens 12), Personen (24) und Angebote (6), ab dem Baukasten der Website: Titel und
   * Einleitung (Feld „t“ mit Formaten) wie die Bausteine der Gruppe „Website“, dazu Einträge wie auf der
   * Website. Die Felder der Einträge sind schlichter Text (ohne Formate), mit festen Kennungen
   * (bau-<block>-e<i>-<feld>), damit der Fokus jeden Neuaufbau übersteht; Bilder kommen aus der Bibliothek
   * wie bei Karten, Ziele prüft zielGut wie beim Knopf. */
  var SAMMLUNG = { stimmen: { max: 12 }, personen: { max: 24 }, angebote: { max: 6 } };
  function eintragNeu(art) { return art === "stimmen" ? { zitat: "", name: "" } : art === "personen" ? { name: "" } : { titel: "" }; }
  function baukasten(w, a) {
    var dt = w.dt, l = Array.isArray(dt.eintraege) ? dt.eintraege : (dt.eintraege = []), stelle = { stimmen: stimme, personen: person, angebote: angebot }[a];
    return h("div", { class: "bs bs-" + a + " ta-website ta-baukasten", "data-art": a },
      h("div", { class: "bs-kopf" }, w.titel("bs-h2"), w.haupt(t("bau.einleitung"), t("bau.phLead"), "bs-lead")),
      h("div", { class: "bs-liste ta-eintraege", "data-art": a, "data-anzahl": String(Math.min(l.length, 4)) }, l.map(function (e, i) {
        // Ein Feld des Eintrags: ein(<Schlüssel>, <Name>, <Platzhalter>, <Klasse>, mehrzeilig).
        function ein(f, name, platz, klasse, mehr) { return w.feld({ obj: e, f: f, name: name, platz: platz, k: w.kb + "-e" + i + "-" + f, klasse: klasse, mehrzeilig: mehr }); }
        return stelle(w, l, e, i, ein);
      })), w.neu(l, SAMMLUNG[a].max, function () { return eintragNeu(a); }));
  }
  function stimme(w, l, e, i, ein) {
    return w.eintrag({ l: l, i: i, art: "bs-stimme ta-eintrag", nebeneinander: true }, [ein("zitat", t("bau.zitat"), t("bau.phZitat"), "bs-zitat", true),
      h("span", { class: "bs-stimme-quelle" }, w.bild(e, "bau-bild-" + w.b.id + "-" + i, "bs-stimme-bild", true), h("span", { class: "bs-stimme-wer" }, ein("name", t("bau.name"), null, "bs-stimme-name"), ein("rolle", t("bau.rolle"), null, "bs-klein")))]);
  }
  function person(w, l, e, i, ein) {
    var zk = w.kb + "-e" + i + "-link";
    return w.eintrag({ l: l, i: i, art: "bs-person ta-eintrag", nebeneinander: true, werkzeuge: [w.link({ k: zk, name: t("bau.personenziel"), lesen: function () { return e.link; }, schreiben: function (v) { e.link = v; } })] },
      [w.bild(e, "bau-bild-" + w.b.id + "-" + i, "bs-person-bild"), ein("name", t("bau.name"), null, "bs-h3"), ein("rolle", t("bau.rolle"), null, "bs-rolle"), ein("text", t("bau.text"), t("bau.phSatz"), "bs-person-text", true), w.linkFehler(zk, e.link)]);
  }
  function angebot(w, l, e, i, ein) {
    var k = w.kb + "-e" + i;
    return w.eintrag({ l: l, i: i, art: "bs-angebot ta-eintrag", nebeneinander: true, hervor: !!e.hervorgehoben,
        mehr: [{ icon: "seal-check", text: t(e.hervorgehoben ? "bau.hervorhebenAus" : "bau.hervorgehoben"), k: k + "-hervorgehoben", onClick: w.tun(function () { if (e.hervorgehoben) delete e.hervorgehoben; else e.hervorgehoben = true; }, k + "-menue") }] },
      [e.hervorgehoben ? h("span", { class: "bs-marke" }, t("bau.empfohlen")) : null, ein("titel", t("bau.titel"), null, "bs-h3"), ein("preis", t("bau.preis"), null, "bs-preis"), ein("text", t("bau.text"), t("bau.phSatz"), "bs-text", true),
        w.feld({ name: t("bau.punkte"), platz: t("bau.phPunkte"), k: k + "-punkte", klasse: "bs-punkte", mehrzeilig: true, punkte: true, lesen: function () { return (e.punkte || []).join("\n"); },
          schreiben: function (v, ende) { var p = v.split("\n"); if (ende) p = p.map(function (x) { return x.trim(); }).filter(Boolean); if (p.length && v) e.punkte = p; else delete e.punkte; } }),
        h("span", { class: "bs-angebot-knopf" }, w.knopf({ tk: k + "-knopf-beschriftung", zk: k + "-knopf-link", namen: [t("bau.knopfText"), t("bau.knopfZiel")], hilfe: t("bau.ohneZielKontakt"),
          // Der Knopf entsteht erst mit Text oder Ziel und fällt weg, wenn beides leer ist.
          lesen: function (f) { return (e.knopf || {})[f === "text" ? "beschriftung" : "link"] || ""; },
          schreiben: function (f, v, ende) { var x = e.knopf || (e.knopf = { beschriftung: "", link: "" }); x[f === "text" ? "beschriftung" : "link"] = v; if (ende && !x.beschriftung && !x.link) delete e.knopf; } }))]);
  }
  /** Ein Ziel wie beim Knopf (`bloecke::knopfziel`): leer, eine Adresse, ein Pfad oder mailto:. */
  function zielGut(roh) { var ziel = String(roh || "").trim(); return /^mailto:[^\s"'<>`\\]*@[^\s"'<>`\\]*$/i.test(ziel) || P.bl.linkGueltig(ziel); }

  /** Die Bausteine der Gruppe „Website“ und der Abschnitt mit Hintergrund: Titel, Haupttext (Feld „t“), Knopf, Bild (o.bild aus text.js). */
  function website(w, a) {
    var dt = w.dt, bild = a === "aufmacher" || a === "kontaktformular" ? h("div", { class: "bs-seitenbild" }, w.o.bild()) : null;
    var knopf = a !== "aufmacher" && a !== "aufruf" ? null : w.knopf({ tk: w.kb + "-1", zk: w.kb + "-2", namen: [t("bau.cta"), t("bau.link")], hilfe: t(a === "aufmacher" ? "bau.ohneZielBlog" : "bau.ohneZielKontakt"),
      lesen: function (f) { return dt[f === "text" ? "cta" : "link"] || ""; }, schreiben: function (f, v) { dt[f === "text" ? "cta" : "link"] = v; } });
    var teile = {
      aufmacher: function () { return [h("div", { class: "bs-spalte" }, w.titel("bs-h1"), w.haupt(t("bau.einleitung"), t("bau.phLead"), "bs-lead"), knopf), bild]; },
      aufruf: function () { return [w.titel("bs-h2"), w.haupt(t("bau.text"), t("bau.phLead"), "bs-text"), knopf]; },
      abschnitt: function () { return [w.titel("bs-h2"), w.haupt(t("bau.text"), t("bau.text"), "bs-text")]; },
      textliste: function () { return [w.titel("bs-h2"), beitraege(w.o.sprache), w.ro ? null : h("p", { class: "bs-hinweis" }, t("bau.textlisteText"))]; },
      kontaktformular: function () { return [w.titel("bs-h2"), w.haupt(t("bau.hinweis"), t("bau.phFormular"), "bs-text"), h("div", { class: "bs-formular-spalten" }, bild, formular()), w.ro ? null : h("p", { class: "bs-hinweis" }, t("bau.formularText"))]; }
    }[a]();
    return h("div", { class: "bs bs-" + a + " ta-website", "data-art": a, "data-bild": bild ? (dt.medien ? "1" : "0") : null, "data-hintergrund": a === "abschnitt" ? (dt.hintergrund || "sanft") : null }, teile);
  }
  /** Die drei neuesten veröffentlichten Beiträge, wie „Neueste Beiträge“ sie auf der Website zeigt; ohne Beiträge drei leere Plätze. */
  function beitraege(sprache) {
    // Das Datum ausgeschrieben und in der Sprache des Texts, wie auf der Website.
    function tag(iso) { var d = new Date(iso); return isNaN(d) ? "" : new Intl.DateTimeFormat(sprache || P.sprache(), { day: "numeric", month: "long", year: "numeric" }).format(d); }
    var e = B.daten("texte", "texte_liste"), l = e.status === "ok" && Array.isArray(e.wert) ? e.wert.filter(function (x) { return x.ort === "beitrag" && x.veroeffentlicht; }) : [];
    l = l.slice().sort(function (x, y) { return String(y.veroeffentlichtAm || "").localeCompare(String(x.veroeffentlichtAm || "")); }).slice(0, 3);
    var bilder = !l.length || l.some(function (x) { return x.vorschaubild; });
    return h("div", { class: "bs-teaser-raster", "aria-hidden": "true" }, (l.length ? l : [null, null, null]).map(function (x) {
      return h("div", { class: "bs-teaser", "data-leer": x ? null : "1" },
        x && x.vorschaubild ? h("img", { class: "bs-teaser-bild", src: "/api/medien/" + encodeURIComponent(x.vorschaubild) + "/vorschau", alt: "", onError: function (ev) { ev.target.replaceWith(h("span", { class: "bs-teaser-bild" })); } }) : bilder ? h("span", { class: "bs-teaser-bild" }) : null,
        x ? [h("span", { class: "bs-klein bs-datum" }, tag(x.veroeffentlichtAm)), h("span", { class: "bs-h3" }, x.titel), x.beschreibung ? h("span", { class: "bs-text bs-anriss" }, x.beschreibung) : null] : [h("span", { class: "bs-strich" }), h("span", { class: "bs-strich" })]);
    }));
  }
  /** Das Kontaktformular als Bild seiner Felder; bedient wird es auf der Website, seine Felder und Texte sind fest. */
  function formular() {
    function feld(k, breit) { return h("span", { class: "bs-formfeld", "data-breit": breit ? "1" : null }, h("span", { class: "bs-klein" }, t("bau." + k)), h("span", { class: "bs-formkasten", "data-hoch": k === "formNachricht" ? "1" : null })); }
    return h("div", { class: "bs-formular", "aria-hidden": "true" }, feld("name"), feld("formMail"), feld("formBetreff", true), feld("formNachricht", true), h("span", { class: "bs-knopf-platz" }, h("span", { class: "bs-knopf" }, h("span", { class: "bs-feld", "data-fest": "1" }, t("bau.formSenden")))));
  }

  /** Die Einstellungen eines Bausteins für die schwebende Leiste des gewählten Blocks (text.js ›
   *  blockLeiste): Anordnung und Spalten der Bildfolge, die Form der Zeitleiste, der Hintergrund des
   *  Abschnitts, die Reihenfolge von Bild und Formular. Im Textfluss stehen sie nicht, damit kein
   *  Bedienelement die Höhe eines Blocks ändert. o = {b, sichern(), geaendert()}; ohne Einstellungen null. */
  function leiste(o) {
    var b = o.b, dt = b.daten || (b.daten = {});
    function fertig() { o.geaendert(); P.planen(); }
    if (b.art === "galerie") return dt.anordnung !== "folge" ? null : [P.bl.anordnung(dt, fertig, null, o.sichern), P.bl.umschalter({ name: t("bl.spalten"), k: "bl-spalten", wert: [1, 2, 3].indexOf(dt.spalten) >= 0 ? dt.spalten : 2,
      werte: [1, 2, 3].map(function (n) { return [n, String(n), n === 1 ? t("bl.spalte1") : t("bl.spaltenN", { n: n })]; }), setzen: function (n) { o.sichern(); dt.spalten = n; fertig(); } })];
    if (b.art === "zeitleiste") return P.bl.umschalter({ name: t("bau.form"), k: "bl-form", wert: dt.form === "schritte" ? "schritte" : "zeitleiste", werte: [["zeitleiste", t("bau.formZeit")], ["schritte", t("bau.formSchritte")]],
      setzen: function (v) { o.sichern(); if (v === "schritte") dt.form = "schritte"; else delete dt.form; fertig(); } });
    if (b.art === "abschnitt") return P.bl.umschalter({ name: t("bau.hintergrund"), k: "bl-hintergrund", wert: dt.hintergrund === "kraeftig" ? "kraeftig" : "sanft", werte: [["sanft", t("bau.sanft")], ["kraeftig", t("bau.kraeftig")]],
      setzen: function (v) { o.sichern(); if (v === "kraeftig") dt.hintergrund = "kraeftig"; else delete dt.hintergrund; fertig(); } });
    if (b.art === "kontaktformular" && dt.medien) return h("label", { class: "bs-leiste-schalter" }, h("input", { type: "checkbox", checked: !!dt.bildZuerst, "data-k": "bau-" + b.id + "-bild-zuerst", onChange: function (e) { o.sichern(); dt.bildZuerst = e.target.checked; fertig(); } }), t("wkf.bildZuerst"));
    return null;
  }
  P.bau = { liste: liste, gruppen: gruppen, name: name, symbol: symbol, bauen: bauen, inhalt: inhalt, leiste: leiste, schriftfeld: schriftfeld, werkzeug: werkzeug, altWerkzeug: altWerkzeug, bildAlt: bildAlt };
})();
