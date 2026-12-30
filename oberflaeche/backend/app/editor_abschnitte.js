/* Publisher · Baukasten der Website (ab dem Baukasten): fertig gestaltete Abschnitte und ihre Gestaltung.
 *
 * Dazu „Einfügen“ (ab 1.0.0), die eine Galerie des Editors: Bausteine, fertige Abschnitte der Website und
 * Seitenvorlagen in fünf Gruppen, jeder Eintrag mit einer Skizze aus CSS. Dasselbe Verzeichnis (katalog)
 * speist die Liste hinter „/“; Abschnitte und Vorlagen stehen darin nur mit der Website-Funktion. Ein
 * Abschnitt ist ein gewöhnlicher Baustein mit Beispieltexten in der Sprache der Oberfläche und mit
 * `daten.gestaltung`; eingefügt wird er in seiten/text.js (eintragEinfuegen), mit Rückgängig und derselben
 * Speicherung. Was hier entsteht, lässt sich danach wie jeder Baustein bearbeiten.
 *
 * „Gestaltung des Abschnitts“ (ein kleines Fenster an der schwebenden Leiste des gewählten Abschnitts, nur
 * für Seiten der Website; ab 1.0.0 nicht mehr in der rechten Seitenleiste). Das Blatt zeigt sie sofort:
 * Hintergrund in den Farben der Website, Breite, Abstand und Ausrichtung (stil/editor-abschnitte.css).
 * daten.gestaltung = {hintergrund?: keiner|sanft|akzent|dunkel, breite?: schmal|normal|breit|voll,
 * abstand?: klein|normal|gross, ausrichtung?: links|mitte}; ein fehlender Schlüssel ist die Vorgabe
 * (Hintergrund keiner, sonst normal und links) und wird nicht gespeichert. In Beiträgen wirkt die
 * Gestaltung nicht (die Website zeigt Beiträge im Satz des Themes). */
(function () {
  "use strict";
  var h = P.h, t = P.t, icon = P.icon;

  P.texte("abs", {
    de: {
      nurSeiten: "Die Gestaltung der Abschnitte wirkt auf Seiten der Website. In Beiträgen gilt der Satz des Themes.",
      einfuegen: "„{x}“ einfügen",
      p_aufmacherBild: "Aufmacher mit Bild", d_aufmacherBild: "Große Überschrift, Text, Knopf und Bild.",
      p_aufmacherMitte: "Aufmacher zentriert", d_aufmacherMitte: "Ruhig und mittig auf sanftem Grund.",
      p_aufmacherDunkel: "Aufmacher dunkel", d_aufmacherDunkel: "Volle Breite auf dunklem Grund.",
      p_bildText: "Bild links, Text rechts", d_bildText: "Ein Bild mit erzählendem Text daneben.",
      p_textBild: "Text links, Bild rechts", d_textBild: "Erzählender Text neben einem Bild, auf sanftem Grund.",
      p_abschnitt: "Text mit Hintergrund", d_abschnitt: "Eine schmale Lesespalte mit Überschrift.",
      p_spalten: "Drei Spalten", d_spalten: "Drei kurze Texte nebeneinander.",
      p_angebote: "Preise und Pakete", d_angebote: "Drei Angebote, das mittlere hervorgehoben.",
      p_karten: "Leistungen als Karten", d_karten: "Drei Karten mit Bild, Titel und Text.",
      p_stimmen: "Stimmen", d_stimmen: "Drei Zitate mit Name und Rolle.",
      p_zitat: "Großes Zitat", d_zitat: "Ein Satz, der hängen bleibt.",
      p_kennzahlen: "Kennzahlen", d_kennzahlen: "Drei Zahlen auf dunklem Grund.",
      p_personen: "Personen", d_personen: "Personen mit Bild, Rolle und Text.",
      p_galerie: "Breite Galerie", d_galerie: "Bilder im Raster, breit gesetzt.",
      p_bild: "Großes Bild", d_bild: "Ein Bild über die ganze Breite.",
      p_schritte: "Ablauf in Schritten", d_schritte: "Drei nummerierte Schritte.",
      p_chronik: "Chronik", d_chronik: "Stationen mit Jahr, Titel und Text.",
      p_fragen: "Häufige Fragen", d_fragen: "Fragen und Antworten zum Aufklappen.",
      p_aufrufAkzent: "Aufruf in Akzentfarbe", d_aufrufAkzent: "Ein Satz und ein Knopf, mittig.",
      p_aufrufSchlicht: "Aufruf schlicht", d_aufrufSchlicht: "Ruhig, ohne Hintergrund.",
      p_kontakt: "Kontaktformular", d_kontakt: "Das Formular auf sanftem Grund.",
      p_neuigkeiten: "Neueste Beiträge", d_neuigkeiten: "Die neuesten Texte aus dem Blog.",
      gestaltung: "Gestaltung des Abschnitts", gestaltungText: "Wirkt auf der Website. Publisher speichert jede Änderung mit dem Text.",
      hintergrund: "Hintergrund", w_keiner: "Keiner", w_sanft: "Sanft", w_akzent: "Akzent", w_dunkel: "Dunkel",
      breite: "Breite", w_schmal: "Schmal", w_normal: "Normal", w_breit: "Breit", w_voll: "Voll",
      abstand: "Abstand", w_klein: "Klein", w_gross: "Groß", ausrichtung: "Ausrichtung", w_links: "Links", w_mitte: "Mitte",
      zuruecksetzen: "Gestaltung zurücksetzen", zuruecksetzenKurz: "Zurücksetzen", hoch: "Nach oben", runter: "Nach unten", duplizieren: "Duplizieren",
      leiste: "Abschnitt „{x}“", gestaltungOeffnen: "Gestaltung", vorgabe: "Vorgabe" },
    en: {
      nurSeiten: "Section design applies to pages of the website. Posts use the theme’s layout.",
      einfuegen: "Insert “{x}”",
      p_aufmacherBild: "Hero with image", d_aufmacherBild: "Large heading, text, button and image.",
      p_aufmacherMitte: "Centred hero", d_aufmacherMitte: "Calm and centred on a soft background.",
      p_aufmacherDunkel: "Dark hero", d_aufmacherDunkel: "Full width on a dark background.",
      p_bildText: "Image left, text right", d_bildText: "An image with a story beside it.",
      p_textBild: "Text left, image right", d_textBild: "A story beside an image, on a soft background.",
      p_abschnitt: "Text with background", d_abschnitt: "A narrow reading column with a heading.",
      p_spalten: "Three columns", d_spalten: "Three short texts side by side.",
      p_angebote: "Prices and packages", d_angebote: "Three offers, the middle one highlighted.",
      p_karten: "Services as cards", d_karten: "Three cards with image, title and text.",
      p_stimmen: "Testimonials", d_stimmen: "Three quotes with name and role.",
      p_zitat: "Large quote", d_zitat: "One sentence that stays with people.",
      p_kennzahlen: "Key figures", d_kennzahlen: "Three figures on a dark background.",
      p_personen: "People", d_personen: "People with image, role and text.",
      p_galerie: "Wide gallery", d_galerie: "Images in a grid, set wide.",
      p_bild: "Large image", d_bild: "One image across the full width.",
      p_schritte: "Process in steps", d_schritte: "Three numbered steps.",
      p_chronik: "Timeline", d_chronik: "Milestones with year, title and text.",
      p_fragen: "Frequently asked questions", d_fragen: "Questions and answers that expand.",
      p_aufrufAkzent: "Call to action in accent colour", d_aufrufAkzent: "One sentence and a button, centred.",
      p_aufrufSchlicht: "Plain call to action", d_aufrufSchlicht: "Calm, without a background.",
      p_kontakt: "Contact form", d_kontakt: "The form on a soft background.",
      p_neuigkeiten: "Latest posts", d_neuigkeiten: "The newest texts from the blog.",
      gestaltung: "Section design", gestaltungText: "Applies on the website. Publisher saves every change with the text.",
      hintergrund: "Background", w_keiner: "None", w_sanft: "Soft", w_akzent: "Accent", w_dunkel: "Dark",
      breite: "Width", w_schmal: "Narrow", w_normal: "Normal", w_breit: "Wide", w_voll: "Full",
      abstand: "Spacing", w_klein: "Small", w_gross: "Large", ausrichtung: "Alignment", w_links: "Left", w_mitte: "Centre",
      zuruecksetzen: "Reset section design", zuruecksetzenKurz: "Reset", hoch: "Move up", runter: "Move down", duplizieren: "Duplicate",
      leiste: "Section “{x}”", gestaltungOeffnen: "Design", vorgabe: "Default" },
    fr: {
      nurSeiten: "La mise en forme des sections s’applique aux pages du site. Les articles suivent la mise en page du thème.",
      einfuegen: "Insérer « {x} »",
      p_aufmacherBild: "Ouverture avec image", d_aufmacherBild: "Grand titre, texte, bouton et image.",
      p_aufmacherMitte: "Ouverture centrée", d_aufmacherMitte: "Calme et centrée sur fond doux.",
      p_aufmacherDunkel: "Ouverture sombre", d_aufmacherDunkel: "Pleine largeur sur fond sombre.",
      p_bildText: "Image à gauche, texte à droite", d_bildText: "Une image et un récit à côté.",
      p_textBild: "Texte à gauche, image à droite", d_textBild: "Un récit à côté d’une image, sur fond doux.",
      p_abschnitt: "Texte avec fond", d_abschnitt: "Une colonne de lecture étroite avec titre.",
      p_spalten: "Trois colonnes", d_spalten: "Trois textes courts côte à côte.",
      p_angebote: "Tarifs et formules", d_angebote: "Trois offres, celle du milieu mise en avant.",
      p_karten: "Prestations en cartes", d_karten: "Trois cartes avec image, titre et texte.",
      p_stimmen: "Témoignages", d_stimmen: "Trois citations avec nom et rôle.",
      p_zitat: "Grande citation", d_zitat: "Une phrase qui reste en tête.",
      p_kennzahlen: "Chiffres clés", d_kennzahlen: "Trois chiffres sur fond sombre.",
      p_personen: "Personnes", d_personen: "Des personnes avec image, rôle et texte.",
      p_galerie: "Galerie large", d_galerie: "Des images en grille, en largeur.",
      p_bild: "Grande image", d_bild: "Une image sur toute la largeur.",
      p_schritte: "Déroulement en étapes", d_schritte: "Trois étapes numérotées.",
      p_chronik: "Chronologie", d_chronik: "Des étapes avec année, titre et texte.",
      p_fragen: "Questions fréquentes", d_fragen: "Questions et réponses à déplier.",
      p_aufrufAkzent: "Appel en couleur d’accent", d_aufrufAkzent: "Une phrase et un bouton, centrés.",
      p_aufrufSchlicht: "Appel sobre", d_aufrufSchlicht: "Calme, sans fond.",
      p_kontakt: "Formulaire de contact", d_kontakt: "Le formulaire sur fond doux.",
      p_neuigkeiten: "Derniers articles", d_neuigkeiten: "Les textes les plus récents du blog.",
      gestaltung: "Mise en forme de la section", gestaltungText: "S’applique sur le site. Publisher enregistre chaque modification avec le texte.",
      hintergrund: "Fond", w_keiner: "Aucun", w_sanft: "Doux", w_akzent: "Accent", w_dunkel: "Sombre",
      breite: "Largeur", w_schmal: "Étroite", w_normal: "Normale", w_breit: "Large", w_voll: "Pleine",
      abstand: "Espacement", w_klein: "Petit", w_gross: "Grand", ausrichtung: "Alignement", w_links: "Gauche", w_mitte: "Centre",
      zuruecksetzen: "Réinitialiser la mise en forme", zuruecksetzenKurz: "Réinitialiser", hoch: "Monter", runter: "Descendre", duplizieren: "Dupliquer",
      leiste: "Section « {x} »", gestaltungOeffnen: "Mise en forme", vorgabe: "Par défaut" },
    es: {
      nurSeiten: "El diseño de las secciones se aplica a las páginas del sitio. Las entradas siguen la composición del tema.",
      einfuegen: "Insertar «{x}»",
      p_aufmacherBild: "Portada con imagen", d_aufmacherBild: "Gran título, texto, botón e imagen.",
      p_aufmacherMitte: "Portada centrada", d_aufmacherMitte: "Tranquila y centrada sobre fondo suave.",
      p_aufmacherDunkel: "Portada oscura", d_aufmacherDunkel: "Ancho completo sobre fondo oscuro.",
      p_bildText: "Imagen a la izquierda, texto a la derecha", d_bildText: "Una imagen con un relato al lado.",
      p_textBild: "Texto a la izquierda, imagen a la derecha", d_textBild: "Un relato junto a una imagen, sobre fondo suave.",
      p_abschnitt: "Texto con fondo", d_abschnitt: "Una columna de lectura estrecha con título.",
      p_spalten: "Tres columnas", d_spalten: "Tres textos breves uno al lado del otro.",
      p_angebote: "Precios y paquetes", d_angebote: "Tres ofertas, la del centro destacada.",
      p_karten: "Servicios en tarjetas", d_karten: "Tres tarjetas con imagen, título y texto.",
      p_stimmen: "Testimonios", d_stimmen: "Tres citas con nombre y función.",
      p_zitat: "Cita grande", d_zitat: "Una frase que se queda en la memoria.",
      p_kennzahlen: "Cifras clave", d_kennzahlen: "Tres cifras sobre fondo oscuro.",
      p_personen: "Personas", d_personen: "Personas con imagen, función y texto.",
      p_galerie: "Galería ancha", d_galerie: "Imágenes en cuadrícula, a lo ancho.",
      p_bild: "Imagen grande", d_bild: "Una imagen a todo el ancho.",
      p_schritte: "Proceso en pasos", d_schritte: "Tres pasos numerados.",
      p_chronik: "Cronología", d_chronik: "Etapas con año, título y texto.",
      p_fragen: "Preguntas frecuentes", d_fragen: "Preguntas y respuestas desplegables.",
      p_aufrufAkzent: "Llamada en color de acento", d_aufrufAkzent: "Una frase y un botón, centrados.",
      p_aufrufSchlicht: "Llamada sencilla", d_aufrufSchlicht: "Tranquila, sin fondo.",
      p_kontakt: "Formulario de contacto", d_kontakt: "El formulario sobre fondo suave.",
      p_neuigkeiten: "Últimas entradas", d_neuigkeiten: "Los textos más recientes del blog.",
      gestaltung: "Diseño de la sección", gestaltungText: "Se aplica en el sitio. Publisher guarda cada cambio con el texto.",
      hintergrund: "Fondo", w_keiner: "Ninguno", w_sanft: "Suave", w_akzent: "Acento", w_dunkel: "Oscuro",
      breite: "Ancho", w_schmal: "Estrecho", w_normal: "Normal", w_breit: "Ancho", w_voll: "Completo",
      abstand: "Espaciado", w_klein: "Pequeño", w_gross: "Grande", ausrichtung: "Alineación", w_links: "Izquierda", w_mitte: "Centro",
      zuruecksetzen: "Restablecer el diseño", zuruecksetzenKurz: "Restablecer", hoch: "Subir", runter: "Bajar", duplizieren: "Duplicar",
      leiste: "Sección «{x}»", gestaltungOeffnen: "Diseño", vorgabe: "Predeterminado" }
  });

  /* Beispieltexte der Abschnitte in der Sprache der Oberfläche; ohne Anrede, damit sie auf jeder Website passen. */
  P.texte("absm", {
    de: { aTitel: "Ideen, die bleiben", aText: "Wir gestalten Räume, Marken und Geschichten mit Sorgfalt und einem klaren Blick für das Wesentliche.", aCta: "Projekte ansehen",
      a2Titel: "Willkommen im Atelier", a2Text: "Handgemachte Keramik aus der Werkstatt am Fluss, jedes Stück ein Unikat.", a2Cta: "Zum Angebot",
      a3Titel: "Klarheit für komplexe Fragen", a3Text: "Beratung, Forschung und Vermittlung aus einer Hand.", a3Cta: "Kontakt aufnehmen",
      btText: "Seit über zehn Jahren begleiten wir Projekte von der ersten Skizze bis zur Eröffnung. Dabei zählt vor allem eines: zuhören.",
      tbText: "Die Werkstatt liegt mitten in der Stadt. Wer vorbeikommt, sieht, wie aus einer Idee ein fertiges Stück wird.",
      abTitel: "Unsere Haltung", abText: "Gute Arbeit braucht Zeit, Vertrauen und offene Worte. Darum planen wir gemeinsam und halten, was wir versprechen.",
      spLinks: "Planung: Ziel, Umfang und Zeitplan klären.", spMitte: "Umsetzung: in kurzen, sichtbaren Schritten.", spRechts: "Begleitung: auch danach ansprechbar.",
      anTitel: "Angebote", anText: "Drei Pakete, die sich nach Bedarf erweitern lassen.", anKnopf: "Anfragen",
      an1Titel: "Einstieg", an1Preis: "ab 290 €", an1Text: "Für den ersten Schritt.", an1Punkte: "Erstgespräch\nKonzept auf einer Seite",
      an2Titel: "Projekt", an2Preis: "ab 1.200 €", an2Text: "Das beliebteste Paket.", an2Punkte: "Alles aus „Einstieg“\nUmsetzung\nZwei Korrekturrunden",
      an3Titel: "Begleitung", an3Preis: "auf Anfrage", an3Text: "Für längere Vorhaben.", an3Punkte: "Feste Ansprechperson\nMonatlicher Bericht",
      ka1Titel: "Beratung", ka1Text: "Zuhören und den passenden Weg finden.", ka2Titel: "Gestaltung", ka2Text: "Klare Formen mit Charakter.", ka3Titel: "Umsetzung", ka3Text: "Termingerecht und sorgfältig.",
      stTitel: "Das sagen andere", st1Zitat: "Die Zusammenarbeit war unkompliziert und herzlich. Das Ergebnis übertrifft unsere Erwartungen.", st1Rolle: "Verein Stadtgrün",
      st2Zitat: "Endlich eine Website, die wir selbst pflegen können.", st2Rolle: "Café am Markt", st3Zitat: "Schnell, freundlich und immer erreichbar.", st3Rolle: "Praxis für Physiotherapie",
      ziText: "Wer genau hinsieht, entdeckt in jedem Ort eine Geschichte.",
      ke1Wert: "12", ke1Text: "Jahre Erfahrung", ke2Wert: "340", ke2Text: "abgeschlossene Projekte", ke3Wert: "98 %", ke3Text: "würden uns weiterempfehlen",
      peTitel: "Das Team", pe1Rolle: "Leitung", pe1Text: "Verantwortet Konzept und Planung.", pe2Rolle: "Gestaltung", pe2Text: "Macht aus Ideen klare Bilder.", pe3Rolle: "Organisation", pe3Text: "Hält alle Fäden zusammen.",
      bildText: "Blick in die Werkstatt",
      zs1Titel: "Kennenlernen", zs1Text: "Ein kurzes Gespräch, kostenlos und unverbindlich.", zs2Titel: "Konzept", zs2Text: "Ein klarer Plan mit Zeit und Kosten.", zs3Titel: "Umsetzung", zs3Text: "Schritt für Schritt bis zum Ergebnis.",
      zc1Titel: "Gründung", zc1Text: "Start in einer kleinen Werkstatt.", zc2Titel: "Neue Räume", zc2Text: "Umzug ins Atelier am Fluss.", zc3Titel: "Heute", zc3Text: "Ein Team aus fünf Menschen.",
      fr1Frage: "Wie lange dauert ein Projekt?", fr1Antwort: "Meist vier bis acht Wochen, je nach Umfang.", fr2Frage: "Was kostet das Erstgespräch?", fr2Antwort: "Nichts. Es ist kostenlos und unverbindlich.",
      fr3Frage: "Gibt es Termine vor Ort?", fr3Antwort: "Ja, nach Absprache.",
      auTitel: "Bereit für den nächsten Schritt?", auText: "Ein kurzes Gespräch genügt, um zu klären, was möglich ist.", auCta: "Termin vereinbaren",
      au2Titel: "Neugierig geworden?", au2Text: "Alle Projekte und Hintergründe stehen im Blog.", au2Cta: "Zum Blog", neTitel: "Aus dem Blog" },
    en: { aTitel: "Ideas that last", aText: "We design spaces, brands and stories with care and a clear eye for what matters.", aCta: "See projects",
      a2Titel: "Welcome to the studio", a2Text: "Handmade ceramics from the workshop by the river, every piece unique.", a2Cta: "See the range",
      a3Titel: "Clarity for complex questions", a3Text: "Advice, research and communication from a single source.", a3Cta: "Get in touch",
      btText: "For more than ten years we have guided projects from the first sketch to the opening. One thing matters most: listening.",
      tbText: "The workshop is in the middle of town. Anyone who drops by sees how an idea becomes a finished piece.",
      abTitel: "What we stand for", abText: "Good work takes time, trust and honest words. That is why we plan together and keep our promises.",
      spLinks: "Planning: agree on goal, scope and schedule.", spMitte: "Delivery: in short, visible steps.", spRechts: "Support: still there afterwards.",
      anTitel: "Packages", anText: "Three packages that can grow as needed.", anKnopf: "Enquire",
      an1Titel: "Starter", an1Preis: "from €290", an1Text: "For the first step.", an1Punkte: "First meeting\nOne-page concept",
      an2Titel: "Project", an2Preis: "from €1,200", an2Text: "The most popular package.", an2Punkte: "Everything in “Starter”\nDelivery\nTwo rounds of changes",
      an3Titel: "Ongoing", an3Preis: "on request", an3Text: "For longer undertakings.", an3Punkte: "One fixed contact\nMonthly report",
      ka1Titel: "Advice", ka1Text: "Listening and finding the right way.", ka2Titel: "Design", ka2Text: "Clear shapes with character.", ka3Titel: "Delivery", ka3Text: "On time and with care.",
      stTitel: "What others say", st1Zitat: "Working together was easy and warm. The result exceeds our expectations.", st1Rolle: "Urban Green association",
      st2Zitat: "Finally a website we can look after ourselves.", st2Rolle: "Market Square Café", st3Zitat: "Quick, friendly and always reachable.", st3Rolle: "Physiotherapy practice",
      ziText: "Look closely and every place has a story to tell.",
      ke1Wert: "12", ke1Text: "years of experience", ke2Wert: "340", ke2Text: "completed projects", ke3Wert: "98%", ke3Text: "would recommend us",
      peTitel: "The team", pe1Rolle: "Management", pe1Text: "Responsible for concept and planning.", pe2Rolle: "Design", pe2Text: "Turns ideas into clear images.", pe3Rolle: "Organisation", pe3Text: "Keeps everything together.",
      bildText: "A look into the workshop",
      zs1Titel: "Getting to know each other", zs1Text: "A short conversation, free and without obligation.", zs2Titel: "Concept", zs2Text: "A clear plan with time and costs.", zs3Titel: "Delivery", zs3Text: "Step by step to the result.",
      zc1Titel: "Founded", zc1Text: "Started in a small workshop.", zc2Titel: "New premises", zc2Text: "Moved to the studio by the river.", zc3Titel: "Today", zc3Text: "A team of five people.",
      fr1Frage: "How long does a project take?", fr1Antwort: "Usually four to eight weeks, depending on scope.", fr2Frage: "What does the first meeting cost?", fr2Antwort: "Nothing. It is free and without obligation.",
      fr3Frage: "Are on-site appointments possible?", fr3Antwort: "Yes, by arrangement.",
      auTitel: "Ready for the next step?", auText: "A short conversation is enough to find out what is possible.", auCta: "Book an appointment",
      au2Titel: "Curious?", au2Text: "All projects and background stories are in the blog.", au2Cta: "Go to the blog", neTitel: "From the blog" },
    fr: { aTitel: "Des idées qui durent", aText: "Nous concevons des lieux, des marques et des histoires avec soin et un regard clair sur l’essentiel.", aCta: "Voir les projets",
      a2Titel: "Bienvenue à l’atelier", a2Text: "Céramique faite main dans l’atelier au bord de la rivière, chaque pièce est unique.", a2Cta: "Voir l’offre",
      a3Titel: "De la clarté pour les questions complexes", a3Text: "Conseil, recherche et médiation d’une seule main.", a3Cta: "Prendre contact",
      btText: "Depuis plus de dix ans, nous accompagnons des projets de la première esquisse à l’inauguration. Une chose compte avant tout : écouter.",
      tbText: "L’atelier se trouve en plein centre-ville. Qui passe voit comment une idée devient une pièce achevée.",
      abTitel: "Notre approche", abText: "Un bon travail demande du temps, de la confiance et des mots francs. C’est pourquoi nous planifions ensemble et tenons nos promesses.",
      spLinks: "Planification : objectif, ampleur et calendrier.", spMitte: "Réalisation : par étapes courtes et visibles.", spRechts: "Suivi : disponibles aussi après.",
      anTitel: "Offres", anText: "Trois formules que l’on peut étendre selon les besoins.", anKnopf: "Demander",
      an1Titel: "Découverte", an1Preis: "dès 290 €", an1Text: "Pour un premier pas.", an1Punkte: "Premier entretien\nConcept sur une page",
      an2Titel: "Projet", an2Preis: "dès 1 200 €", an2Text: "La formule la plus demandée.", an2Punkte: "Tout « Découverte »\nRéalisation\nDeux tours de corrections",
      an3Titel: "Accompagnement", an3Preis: "sur demande", an3Text: "Pour les projets au long cours.", an3Punkte: "Interlocuteur unique\nRapport mensuel",
      ka1Titel: "Conseil", ka1Text: "Écouter et trouver la bonne voie.", ka2Titel: "Création", ka2Text: "Des formes claires avec du caractère.", ka3Titel: "Réalisation", ka3Text: "Dans les délais et avec soin.",
      stTitel: "Ce qu’en disent les autres", st1Zitat: "La collaboration a été simple et chaleureuse. Le résultat dépasse nos attentes.", st1Rolle: "Association Ville verte",
      st2Zitat: "Enfin un site que nous pouvons entretenir nous-mêmes.", st2Rolle: "Café du marché", st3Zitat: "Rapide, aimable et toujours joignable.", st3Rolle: "Cabinet de kinésithérapie",
      ziText: "Qui regarde de près découvre une histoire en chaque lieu.",
      ke1Wert: "12", ke1Text: "ans d’expérience", ke2Wert: "340", ke2Text: "projets réalisés", ke3Wert: "98 %", ke3Text: "nous recommanderaient",
      peTitel: "L’équipe", pe1Rolle: "Direction", pe1Text: "Responsable du concept et de la planification.", pe2Rolle: "Création", pe2Text: "Transforme les idées en images claires.", pe3Rolle: "Organisation", pe3Text: "Tient tous les fils.",
      bildText: "Un regard dans l’atelier",
      zs1Titel: "Faire connaissance", zs1Text: "Un court entretien, gratuit et sans engagement.", zs2Titel: "Concept", zs2Text: "Un plan clair avec délais et coûts.", zs3Titel: "Réalisation", zs3Text: "Pas à pas jusqu’au résultat.",
      zc1Titel: "Création", zc1Text: "Débuts dans un petit atelier.", zc2Titel: "Nouveaux locaux", zc2Text: "Installation à l’atelier au bord de la rivière.", zc3Titel: "Aujourd’hui", zc3Text: "Une équipe de cinq personnes.",
      fr1Frage: "Combien de temps dure un projet ?", fr1Antwort: "En général quatre à huit semaines, selon l’ampleur.", fr2Frage: "Combien coûte le premier entretien ?", fr2Antwort: "Rien. Il est gratuit et sans engagement.",
      fr3Frage: "Des rendez-vous sur place sont-ils possibles ?", fr3Antwort: "Oui, sur rendez-vous.",
      auTitel: "Prêt pour la suite ?", auText: "Un court entretien suffit pour voir ce qui est possible.", auCta: "Prendre rendez-vous",
      au2Titel: "Envie d’en savoir plus ?", au2Text: "Tous les projets et leurs coulisses sont dans le blog.", au2Cta: "Vers le blog", neTitel: "Du blog" },
    es: { aTitel: "Ideas que perduran", aText: "Diseñamos espacios, marcas e historias con cuidado y una mirada clara a lo esencial.", aCta: "Ver proyectos",
      a2Titel: "Bienvenidos al taller", a2Text: "Cerámica hecha a mano en el taller junto al río, cada pieza es única.", a2Cta: "Ver la oferta",
      a3Titel: "Claridad para preguntas complejas", a3Text: "Asesoría, investigación y divulgación en un solo lugar.", a3Cta: "Ponerse en contacto",
      btText: "Desde hace más de diez años acompañamos proyectos desde el primer boceto hasta la inauguración. Lo que más cuenta: escuchar.",
      tbText: "El taller está en pleno centro. Quien pasa ve cómo una idea se convierte en una pieza terminada.",
      abTitel: "Nuestra manera de trabajar", abText: "Un buen trabajo necesita tiempo, confianza y palabras claras. Por eso planificamos juntos y cumplimos lo prometido.",
      spLinks: "Planificación: objetivo, alcance y calendario.", spMitte: "Realización: en pasos cortos y visibles.", spRechts: "Acompañamiento: también después.",
      anTitel: "Ofertas", anText: "Tres paquetes que se amplían según la necesidad.", anKnopf: "Consultar",
      an1Titel: "Inicio", an1Preis: "desde 290 €", an1Text: "Para dar el primer paso.", an1Punkte: "Primera reunión\nConcepto en una página",
      an2Titel: "Proyecto", an2Preis: "desde 1.200 €", an2Text: "El paquete más elegido.", an2Punkte: "Todo lo de «Inicio»\nRealización\nDos rondas de cambios",
      an3Titel: "Acompañamiento", an3Preis: "a consultar", an3Text: "Para proyectos largos.", an3Punkte: "Una persona de contacto fija\nInforme mensual",
      ka1Titel: "Asesoría", ka1Text: "Escuchar y encontrar el camino adecuado.", ka2Titel: "Diseño", ka2Text: "Formas claras con carácter.", ka3Titel: "Realización", ka3Text: "A tiempo y con esmero.",
      stTitel: "Lo que dicen otros", st1Zitat: "La colaboración fue sencilla y cordial. El resultado supera nuestras expectativas.", st1Rolle: "Asociación Ciudad Verde",
      st2Zitat: "Por fin un sitio web que podemos cuidar nosotros mismos.", st2Rolle: "Café de la plaza", st3Zitat: "Rápido, amable y siempre disponible.", st3Rolle: "Consulta de fisioterapia",
      ziText: "Quien mira con atención descubre una historia en cada lugar.",
      ke1Wert: "12", ke1Text: "años de experiencia", ke2Wert: "340", ke2Text: "proyectos terminados", ke3Wert: "98 %", ke3Text: "nos recomendaría",
      peTitel: "El equipo", pe1Rolle: "Dirección", pe1Text: "Responsable del concepto y la planificación.", pe2Rolle: "Diseño", pe2Text: "Convierte ideas en imágenes claras.", pe3Rolle: "Organización", pe3Text: "Mantiene todo unido.",
      bildText: "Una mirada al taller",
      zs1Titel: "Conocernos", zs1Text: "Una breve conversación, gratuita y sin compromiso.", zs2Titel: "Concepto", zs2Text: "Un plan claro con plazos y costes.", zs3Titel: "Realización", zs3Text: "Paso a paso hasta el resultado.",
      zc1Titel: "Fundación", zc1Text: "Comienzo en un pequeño taller.", zc2Titel: "Nuevo local", zc2Text: "Traslado al estudio junto al río.", zc3Titel: "Hoy", zc3Text: "Un equipo de cinco personas.",
      fr1Frage: "¿Cuánto dura un proyecto?", fr1Antwort: "Normalmente de cuatro a ocho semanas, según el alcance.", fr2Frage: "¿Cuánto cuesta la primera reunión?", fr2Antwort: "Nada. Es gratuita y sin compromiso.",
      fr3Frage: "¿Hay citas presenciales?", fr3Antwort: "Sí, previo acuerdo.",
      auTitel: "¿Listos para el siguiente paso?", auText: "Basta una breve conversación para aclarar qué es posible.", auCta: "Pedir cita",
      au2Titel: "¿Con ganas de saber más?", au2Text: "Todos los proyectos y su trasfondo están en el blog.", au2Cta: "Ir al blog", neTitel: "Del blog" }
  });

  /** Die Arten mit Gestaltung (wie bloecke::GESTALTBAR im Kern). */
  var GESTALTBAR = ["aufmacher", "aufruf", "textliste", "kontaktformular", "karten", "galerie", "bild_text", "abbildung", "spalten", "zitat", "kennzahlen",
    "zeitleiste", "fragen", "abschnitt", "stimmen", "personen", "angebote"];
  var GESTALTUNG = [
    ["hintergrund", ["keiner", "sanft", "akzent", "dunkel"], "keiner"],
    ["breite", ["schmal", "normal", "breit", "voll"], "normal"],
    ["abstand", ["klein", "normal", "gross"], "normal"],
    ["ausrichtung", ["links", "mitte"], "links"]
  ];

  function m(k) { return t("absm." + k); }
  function block(art, text, daten) { return { art: art, text: text || "", daten: daten || {} }; }
  // Die Namen der Beispielpersonen sind erfunden (AGENTS.md › Testdaten) und in allen Sprachen gleich.
  var NAMEN = ["Alex Beispiel", "Kim Beispiel", "Sam Beispiel"];
  /* Die Abschnitte: id, Kategorie, Skizze, Symbol und ein Bau, der die Blöcke in der Sprache der
   * Oberfläche liefert. Ein Abschnitt ist hier immer ein einziger Baustein. */
  var MUSTER = [
    { id: "aufmacherBild", kat: "einstieg", sk: "aufmacherBild", bau: function () { return block("aufmacher", m("aText"), { titel: m("aTitel"), cta: m("aCta"), link: "/kontakt", gestaltung: { breite: "breit", abstand: "gross" } }); } },
    { id: "aufmacherMitte", kat: "einstieg", sk: "mitte", bau: function () { return block("aufmacher", m("a2Text"), { titel: m("a2Titel"), cta: m("a2Cta"), link: "/kontakt", gestaltung: { hintergrund: "sanft", abstand: "gross", ausrichtung: "mitte" } }); } },
    { id: "aufmacherDunkel", kat: "einstieg", sk: "mitte", bau: function () { return block("aufmacher", m("a3Text"), { titel: m("a3Titel"), cta: m("a3Cta"), link: "/kontakt", gestaltung: { hintergrund: "dunkel", breite: "voll", abstand: "gross", ausrichtung: "mitte" } }); } },
    { id: "bildText", kat: "textbild", sk: "bildText", bau: function () { return block("bild_text", m("btText"), { gestaltung: { breite: "breit" } }); } },
    { id: "textBild", kat: "textbild", sk: "textBild", bau: function () { return block("bild_text", m("tbText"), { bildseite: "rechts", gestaltung: { hintergrund: "sanft", breite: "breit" } }); } },
    { id: "abschnitt", kat: "textbild", sk: "abschnitt", bau: function () { return block("abschnitt", m("abText"), { titel: m("abTitel"), gestaltung: { hintergrund: "sanft", breite: "schmal" } }); } },
    { id: "spalten", kat: "textbild", sk: "spalten", bau: function () { return block("spalten", m("spLinks"), { spalten: 3, mitte: m("spMitte"), rechts: m("spRechts"), gestaltung: { breite: "breit" } }); } },
    { id: "angebote", kat: "angebot", sk: "angebote", bau: function () {
      return block("angebote", m("anText"), { titel: m("anTitel"), gestaltung: { breite: "breit", ausrichtung: "mitte" }, eintraege: [1, 2, 3].map(function (n) {
        var e = { titel: m("an" + n + "Titel"), preis: m("an" + n + "Preis"), text: m("an" + n + "Text"), punkte: m("an" + n + "Punkte").split("\n"), knopf: { beschriftung: m("anKnopf"), link: "/kontakt" } };
        if (n === 2) e.hervorgehoben = true;
        return e;
      }) });
    } },
    { id: "karten", kat: "angebot", sk: "karten", bau: function () { return block("karten", "", { spalten: 3, eintraege: [1, 2, 3].map(function (n) { return { titel: m("ka" + n + "Titel"), text: m("ka" + n + "Text") }; }), gestaltung: { hintergrund: "sanft", breite: "breit" } }); } },
    { id: "stimmen", kat: "vertrauen", sk: "stimmen", bau: function () {
      return block("stimmen", "", { titel: m("stTitel"), gestaltung: { breite: "breit" }, eintraege: [1, 2, 3].map(function (n) { return { zitat: m("st" + n + "Zitat"), name: NAMEN[n - 1], rolle: m("st" + n + "Rolle") }; }) });
    } },
    { id: "zitat", kat: "vertrauen", sk: "zitat", bau: function () { return block("zitat", m("ziText"), { von: NAMEN[0], gestaltung: { hintergrund: "akzent", ausrichtung: "mitte", abstand: "gross" } }); } },
    { id: "kennzahlen", kat: "vertrauen", sk: "kennzahlen", bau: function () { return block("kennzahlen", "", { spalten: 3, eintraege: [1, 2, 3].map(function (n) { return { wert: m("ke" + n + "Wert"), text: m("ke" + n + "Text") }; }), gestaltung: { hintergrund: "dunkel", breite: "voll", ausrichtung: "mitte" } }); } },
    { id: "personen", kat: "personen", sk: "personen", bau: function () {
      return block("personen", "", { titel: m("peTitel"), gestaltung: { breite: "breit" }, eintraege: [1, 2, 3].map(function (n) { return { name: NAMEN[n - 1], rolle: m("pe" + n + "Rolle"), text: m("pe" + n + "Text") }; }) });
    } },
    { id: "galerie", kat: "galerie", sk: "galerie", bau: function () { return block("galerie", "", { spalten: 3, bilder: [], gestaltung: { breite: "breit" } }); } },
    { id: "bild", kat: "galerie", sk: "bild", bau: function () { return block("abbildung", m("bildText"), { gestaltung: { breite: "voll", abstand: "klein" } }); } },
    { id: "schritte", kat: "ablauf", sk: "schritte", bau: function () { return block("zeitleiste", "", { form: "schritte", eintraege: [1, 2, 3].map(function (n) { return { titel: m("zs" + n + "Titel"), text: m("zs" + n + "Text") }; }), gestaltung: { hintergrund: "sanft" } }); } },
    { id: "chronik", kat: "ablauf", sk: "chronik", bau: function () { return block("zeitleiste", "", { eintraege: [["2016", 1], ["2020", 2], ["2025", 3]].map(function (x) { return { zeit: x[0], titel: m("zc" + x[1] + "Titel"), text: m("zc" + x[1] + "Text") }; }), gestaltung: { breite: "schmal" } }); } },
    { id: "fragen", kat: "fragen", sk: "fragen", bau: function () { return block("fragen", "", { eintraege: [1, 2, 3].map(function (n) { return { frage: m("fr" + n + "Frage"), antwort: m("fr" + n + "Antwort") }; }), gestaltung: { breite: "schmal" } }); } },
    { id: "aufrufAkzent", kat: "aufruf", sk: "aufruf", bau: function () { return block("aufruf", m("auText"), { titel: m("auTitel"), cta: m("auCta"), link: "/kontakt", gestaltung: { hintergrund: "akzent", ausrichtung: "mitte", abstand: "gross" } }); } },
    { id: "aufrufSchlicht", kat: "aufruf", sk: "aufrufSchlicht", bau: function () { return block("aufruf", m("au2Text"), { titel: m("au2Titel"), cta: m("au2Cta"), link: "/blog", gestaltung: { breite: "schmal" } }); } },
    { id: "kontakt", kat: "kontakt", sk: "kontakt", bau: function () { return block("kontaktformular", t("wkf.vText"), { titel: t("wkf.vTitel"), gestaltung: { hintergrund: "sanft" } }); } },
    { id: "neuigkeiten", kat: "neuigkeiten", sk: "neuigkeiten", bau: function () { return block("textliste", "", { titel: m("neTitel") }); } }
  ];

  // ------------------------------------------------------------ Skizzen
  function z(w, k) { return h("span", { class: "abs-sk-z" + (k ? " abs-sk-" + k : ""), style: w ? "width:" + w : null }); }
  function bild(st) { return h("span", { class: "abs-sk-bild", style: st || null }); }
  function knopf() { return h("span", { class: "abs-sk-knopf" }); }
  function spalte(teile, st) { return h("span", { class: "abs-sk-spalte", style: st || null }, teile); }
  function reihe(teile, st) { return h("span", { class: "abs-sk-reihe", style: st || null }, teile); }
  function drei(f) { return reihe([0, 1, 2].map(f), "gap:6px;align-items:stretch"); }
  /** Die Skizze eines Eintrags der Galerie (Abschnitt, Baustein oder Vorlage): Flächen und Linien, die Aufbau
   *  und, bei Abschnitten, die Gestaltung zeigen. mu = {sk, bau?}. */
  function skizze(mu) {
    var b = mu.bau ? mu.bau() : { daten: {} }, g = b.daten.gestaltung || {}, sk = mu.sk, innen;
    if (sk === "aufmacherBild") innen = reihe([spalte([z("86%", "t"), z("70%", "t"), z("90%"), z("64%"), knopf()], "flex:1.1"), bild("flex:0.9;align-self:stretch")]);
    else if (sk === "mitte") innen = spalte([z("62%", "t"), z("74%"), z("56%"), knopf()], "align-items:center");
    else if (sk === "bildText") innen = reihe([bild("flex:1;align-self:stretch"), spalte([z("80%", "t"), z("94%"), z("88%"), z("60%")], "flex:1")]);
    else if (sk === "textBild") innen = reihe([spalte([z("80%", "t"), z("94%"), z("88%"), z("60%")], "flex:1"), bild("flex:1;align-self:stretch")]);
    else if (sk === "abschnitt") innen = spalte([z("48%", "t"), z("100%"), z("96%"), z("100%"), z("70%")], "width:64%;margin:0 auto");
    else if (sk === "spalten") innen = drei(function () { return spalte([z("70%", "t"), z("100%"), z("90%"), z("60%")], "flex:1"); });
    else if (sk === "angebote") innen = drei(function (i) { return h("span", { class: "abs-sk-karte", "data-hervor": i === 1 ? "1" : null }, z("50%"), z("70%", "t"), z("90%"), z("80%"), knopf()); });
    else if (sk === "karten") innen = drei(function () { return h("span", { class: "abs-sk-karte" }, bild("height:18px"), z("60%", "t"), z("90%")); });
    else if (sk === "stimmen") innen = drei(function () { return h("span", { class: "abs-sk-karte" }, h("span", { class: "abs-sk-quote" }, "“"), z("96%"), z("80%"), reihe([h("span", { class: "abs-sk-rund" }), z("50%")], "gap:4px")); });
    else if (sk === "zitat") innen = spalte([h("span", { class: "abs-sk-quote abs-sk-quote-gross" }, "“"), z("80%", "t"), z("60%", "t"), z("30%")], "align-items:center");
    else if (sk === "kennzahlen") innen = drei(function (i) { return spalte([h("span", { class: "abs-sk-zahl" }, ["12", "340", "98"][i]), z("70%")], "flex:1;align-items:center"); });
    else if (sk === "personen") innen = drei(function () { return spalte([h("span", { class: "abs-sk-rund abs-sk-rund-gross" }), z("60%", "t"), z("44%"), z("80%")], "flex:1;align-items:center"); });
    else if (sk === "galerie") innen = h("span", { class: "abs-sk-raster" }, [0, 1, 2, 3, 4, 5].map(function () { return bild(); }));
    else if (sk === "bild") innen = spalte([bild("height:48px;width:100%"), z("34%")], "align-items:center");
    else if (sk === "schritte") innen = drei(function (i) { return spalte([h("span", { class: "abs-sk-nummer" }, String(i + 1)), z("70%", "t"), z("90%")], "flex:1;align-items:center"); });
    else if (sk === "chronik") innen = h("span", { class: "abs-sk-chronik" }, [0, 1, 2].map(function () { return reihe([h("span", { class: "abs-sk-punkt" }), z("18%", "t"), z("56%")], "gap:6px"); }));
    else if (sk === "fragen") innen = spalte([0, 1, 2].map(function () { return reihe([z("70%"), h("span", { class: "abs-sk-plus" }, "+")], "justify-content:space-between;width:100%;padding:3px 0;border-bottom:1px solid currentColor"); }), "width:72%;margin:0 auto;gap:6px");
    else if (sk === "aufruf") innen = spalte([z("60%", "t"), z("46%"), knopf()], "align-items:center");
    else if (sk === "aufrufSchlicht") innen = reihe([spalte([z("70%", "t"), z("90%")], "flex:1"), knopf()], "width:70%;margin:0 auto");
    else if (sk === "kontakt") innen = reihe([spalte([z("60%", "t"), z("90%"), z("70%")], "flex:0.8"), spalte([h("span", { class: "abs-sk-feld" }), h("span", { class: "abs-sk-feld" }), h("span", { class: "abs-sk-feld", style: "height:16px" }), knopf()], "flex:1")]);
    // Bausteine für jeden Text (Galerie „Einfügen“, Gruppen Text, Bilder und Gestaltung).
    else if (sk === "ueberschrift") innen = spalte([z("56%", "g"), z("100%"), z("88%"), z("64%")], "width:76%;margin:0 auto;gap:6px");
    else if (sk === "nummern") innen = spalte([0, 1, 2].map(function (i) { return reihe([h("span", { class: "abs-sk-ziffer" }, i + 1 + "."), z(["78%", "64%", "70%"][i])], "gap:6px;width:100%"); }), "width:70%;margin:0 auto;gap:8px");
    else if (sk === "liste") innen = spalte([0, 1, 2].map(function (i) { return reihe([h("span", { class: "abs-sk-rund abs-sk-rund-klein" }), z(["78%", "64%", "70%"][i])], "gap:7px;width:100%"); }), "width:70%;margin:0 auto;gap:8px");
    else if (sk === "infokasten") innen = h("span", { class: "abs-sk-karte abs-sk-info" }, reihe([h("span", { class: "abs-sk-nummer" }, "i"), spalte([z("56%", "t"), z("96%"), z("78%")], "flex:1")], "gap:8px;align-items:flex-start"));
    else if (sk === "tabelle") innen = h("span", { class: "abs-sk-tabelle" }, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11].map(function (i) { return h("span", { "data-kopf": i < 3 ? "1" : null }, z(i < 3 ? "60%" : "76%", i < 3 ? "t" : null)); }));
    else if (sk === "einbettung") innen = h("span", { class: "abs-sk-bild abs-sk-film" }, h("span", { class: "abs-sk-spiel" }));
    else if (sk === "trennlinie" || sk === "umbruch") innen = spalte([z("100%"), z("72%"), h("span", { class: "abs-sk-linie", "data-umbruch": sk === "umbruch" ? "1" : null }), z("100%"), z("84%")], "width:76%;margin:0 auto;gap:6px");
    // Vorlagen für ganze Seiten.
    else if (sk === "vStart") innen = spalte([reihe([spalte([z("80%", "t"), z("90%"), knopf()], "flex:1.1"), bild("flex:0.9;align-self:stretch;min-height:26px")]), drei(function () { return h("span", { class: "abs-sk-karte" }, z("60%", "t"), z("90%")); })], "gap:8px");
    else if (sk === "vUeber") innen = reihe([h("span", { class: "abs-sk-rund abs-sk-rund-gross", style: "width:34px;height:34px" }), spalte([z("54%", "t"), z("96%"), z("88%"), z("60%")], "flex:1")], "width:80%;margin:0 auto");
    else if (sk === "vProjekt") innen = spalte([bild("height:34px;width:100%"), z("46%", "t"), z("92%"), z("70%")], "width:80%;margin:0 auto");
    else innen = spalte([0, 1, 2].map(function () { return reihe([bild("width:22px;height:16px;flex:none"), spalte([z("70%", "t"), z("90%")], "flex:1")], "gap:6px;width:100%"); }), "gap:6px");
    return h("span", { class: "abs-skizze", "aria-hidden": "true", "data-hg": g.hintergrund || "keiner", "data-breite": g.breite || "normal", "data-mitte": g.ausrichtung === "mitte" ? "1" : null },
      h("span", { class: "abs-sk-innen" }, innen));
  }

  // ------------------------------------------------------------ Galerie „Einfügen“ (ab 1.0.0 der eine Weg)
  /* Alles, was sich einfügen lässt, steht in einem Verzeichnis: die Bausteine für jeden Text (Gruppen Text,
   * Bilder, Gestaltung), die fertig gestalteten Abschnitte der Website und die Vorlagen für ganze Seiten.
   * Die Galerie zeigt es mit Skizzen in höchstens fünf Gruppen, die kurze Liste hinter „/“ (seiten/text.js)
   * durchsucht dasselbe Verzeichnis. Jede Sache steht einmal da: Was es als fertigen Abschnitt gibt
   * (Aufmacher, Karten, Kennzahlen, Aufruf, Stimmen, Personen, Angebote, Neueste Beiträge, Kontaktformular),
   * erscheint mit der Gruppe „Abschnitte der Website“ nicht noch einmal als leerer Baustein. */
  var GRUPPEN = [["text", "text-aa"], ["bilder", "image"], ["gestaltung", "columns"], ["website", "globe-simple"], ["vorlagen", "file-text"]];
  var BAU_SKIZZE = { ueberschrift: "ueberschrift", liste: "liste", zitat: "zitat", infokasten: "infokasten", tabelle: "tabelle", fragen: "fragen", abbildung: "bild", bild_text: "bildText", galerie: "galerie",
    einbettung: "einbettung", aufmacher: "mitte", spalten: "spalten", karten: "karten", kennzahlen: "kennzahlen", zeitleiste: "chronik", aufruf: "aufruf", abschnitt: "abschnitt", trennlinie: "trennlinie" };
  var VORLAGE_SKIZZE = { startseite: "vStart", ueber: "vUeber", team: "personen", angebot: "angebote", projekt: "vProjekt", kontakt: "kontakt" };
  var NUR_ABSCHNITT = ["aufmacher", "karten", "kennzahlen", "aufruf", "textliste", "kontaktformular", "stimmen", "personen", "angebote"];
  /** Das Verzeichnis: o = {website (Abschnitte der Website und Vorlagen gehören dazu), druck (mit Seitenumbruch)}.
   *  Ein Eintrag: {typ: "baustein" | "muster" | "vorlage", id, gruppe, k (data-k), name, text?, icon, sk, art?, bau?}. */
  function katalog(o) {
    o = o || {};
    var l = [], alle = P.bau.liste(), symbol = {};
    alle.forEach(function (x) { symbol[x[0]] = x[1]; });
    P.bau.gruppen.forEach(function (g) {
      if (g.vorlagen || g.id === "website") return;
      g.arten.forEach(function (art) {
        if (o.website && NUR_ABSCHNITT.indexOf(art) >= 0) return;
        l.push({ typ: "baustein", id: art, art: art, gruppe: g.id, k: "text-baustein-" + art, name: P.bau.name(art), icon: symbol[art] || "square", sk: BAU_SKIZZE[art] });
        if (art === "liste") l.push({ typ: "baustein", id: "nummerierung", art: art, daten: { nummeriert: true }, gruppe: g.id, k: "text-baustein-nummerierung", name: t("band.nummerierung"), icon: "list-numbers", sk: "nummern" });
      });
    });
    if (o.druck) l.push({ typ: "baustein", id: "umbruch", art: "umbruch", gruppe: "gestaltung", k: "text-baustein-umbruch", name: t("band.umbruch"), icon: "seitenumbruch", sk: "umbruch" });
    if (!o.website) return l;
    MUSTER.forEach(function (mu) {
      l.push({ typ: "muster", id: mu.id, gruppe: "website", k: "abs-muster-" + mu.id, name: t("abs.p_" + mu.id), text: t("abs.d_" + mu.id), icon: symbol[mu.bau().art] || "layout", sk: mu.sk, bau: mu.bau });
    });
    (P.bau.gruppen.find(function (g) { return g.vorlagen; }) || { vorlagen: [] }).vorlagen.forEach(function (v) {
      l.push({ typ: "vorlage", id: v[0], gruppe: "vorlagen", k: "text-vorlage-" + v[0], name: t("text.v_" + v[0]), icon: v[1], sk: VORLAGE_SKIZZE[v[0]] });
    });
    return l;
  }
  /** Die Gruppen, die das Verzeichnis füllt: [{id, icon, name}]. */
  function gruppenVon(alle) {
    return GRUPPEN.filter(function (g) { return alle.some(function (e) { return e.gruppe === g[0]; }); })
      .map(function (g) { return { id: g[0], icon: g[1], name: t("gal.g_" + g[0]) }; });
  }
  /** Das Fenster: o = {website, druck, seite (der Text ist eine Seite der Website), onEinfuegen(eintrag),
   *  onSchliessen}. Die Gruppe merkt sich das Gerät. */
  function fenster(o) {
    var alle = katalog(o), gruppen = gruppenVon(alle), gruppe = P.editor.merkLesen("paletteGruppe", "text");
    if (!gruppen.some(function (g) { return g.id === gruppe; })) gruppe = gruppen[0].id;
    function von(g) { return alle.filter(function (e) { return e.gruppe === g; }); }
    var liste = von(gruppe), reihe = gruppen.map(function (g) { return g.id; });
    function waehlen(g, fokus) { gruppe = g; P.editor.merken("paletteGruppe", g); P.planen(); if (fokus) B.fokus("text-palette-tab-" + g); }
    function registerTasten(e) {
      // Nach einem Klick auf eine Gruppe zeichnet das Fenster erst im nächsten Bild neu. Tab führt
      // trotzdem gleich zum ersten Eintrag der gewählten Gruppe, nicht in die alte Auswahl.
      if (e.key === "Tab" && !e.shiftKey) {
        var erst = von(gruppe)[0];
        if (erst) { e.preventDefault(); e.stopPropagation(); P.planen(); B.fokus(erst.k); }
        return;
      }
      var i = reihe.indexOf(gruppe), n = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: reihe.length - 1 }[e.key];
      if (n == null) return;
      e.preventDefault(); e.stopPropagation();
      waehlen(reihe[(n + reihe.length) % reihe.length], true);
    }
    function rasterTasten(e) {
      var l = [].slice.call(e.currentTarget.querySelectorAll(".abs-muster")), i = l.indexOf(document.activeElement);
      if (i < 0) return;
      var sp = getComputedStyle(e.currentTarget).gridTemplateColumns.trim().split(/\s+/).length || 1;
      var n = { ArrowRight: i + 1, ArrowLeft: i - 1, ArrowDown: i + sp, ArrowUp: i - sp, Home: 0, End: l.length - 1 }[e.key];
      if (n == null) return;
      e.preventDefault();
      var ziel = l[Math.max(0, Math.min(l.length - 1, n))];
      l.forEach(function (x) { x.tabIndex = x === ziel ? 0 : -1; });
      ziel.focus();
    }
    return B.fenster({ k: "abs", titel: t("gal.titel"), icon: "plus-circle", breite: "1040px", klasse: "abs-fenster", onSchliessen: o.onSchliessen,
      inhalt: [
        h("div", { class: "abs-kategorien", role: "tablist", "aria-label": t("gal.gruppen"), onKeydown: registerTasten }, gruppen.map(function (g) {
          var an = g.id === gruppe;
          return h("button", { type: "button", role: "tab", class: "abs-kat", id: "abs-kat-" + g.id, "data-k": "text-palette-tab-" + g.id, "aria-selected": String(an), "aria-controls": "abs-raster", tabindex: an ? "0" : "-1", "data-autofokus": an ? "1" : null,
            onClick: function () { waehlen(g.id); } }, icon(g.icon), h("span", null, g.name));
        })),
        // Im Raster steht nur ein Eintrag in der Tab-Reihenfolge; die Pfeiltasten gehen von Eintrag zu Eintrag.
        h("div", { class: "abs-raster", id: "abs-raster", role: "tabpanel", "aria-labelledby": "abs-kat-" + gruppe, "data-k": "abs-raster", "data-gruppe": gruppe, onKeydown: rasterTasten },
          gruppe === "website" && !o.seite ? h("p", { class: "abs-raster-hinweis", "data-k": "abs-nur-seiten" }, t("abs.nurSeiten")) : null,
          liste.map(function (e, i) {
            return h("button", { type: "button", class: "abs-muster", "data-k": e.k, "data-muster": e.typ === "muster" ? e.id : null, "data-art": e.art || null, title: t("abs.einfuegen", { x: e.name }), tabindex: i === 0 ? "0" : "-1",
              onClick: function () { o.onEinfuegen(e); } },
              skizze(e), h("span", { class: "abs-muster-text" }, h("strong", null, e.name), e.text ? h("span", null, e.text) : null));
          }))] });
  }

  // ------------------------------------------------------------ Farben und Formen der Website im Blatt
  /* Das Blatt einer Seite sieht aus wie die Website: Farbschema oder eigene Farben, Schrift und Rundungen
   * des Themes oder des eigenen Designs aus website_lesen (dieselben Werte wie seiten/website.js › SCHEMATA
   * und THEMES, src/website/themes.rs und themes/basis.css › eigenes Design). Sie stehen als --web-* am
   * Wurzelelement, stil/editor-abschnitte.css baut daraus Flächen, Schrift und Knöpfe. Gemischte
   * Farben stehen als dieselben Formeln da wie in themes/basis.css (--f-a700, --g-…), die Web-Engine mischt
   * sie also wie auf der Website. Nur ob der Knopf lesbar ist, rechnet mischen() wie der Kern nach
   * (src/website/darstellung/kontrast.rs) und nimmt dann dessen dunklere Farbe. Kennt die Oberfläche die
   * Website nicht (Funktion aus, noch nicht geladen), fehlen die Variablen und es gelten Farben und
   * Schrift der Oberfläche. */
  var SCHEMATA = { papier: ["#f3f2f2", "#201e1d", "#0088b0"], kreide: ["#ffffff", "#111111", "#111111"], sand: ["#f7f2e9", "#2b2520", "#b7791f"], druck: ["#ececea", "#1a1a1a", "#d6006c"],
    fjord: ["#eef2f4", "#1f2a30", "#1b7f8c"], nacht: ["#141414", "#f1efea", "#e9c46a"], klar: ["#ffffff", "#24343a", "#006b73"] };
  var SERIFE = '"Source Serif 4", Georgia, "Times New Roman", serif', GROTESK = '"Helvetica Neue", Helvetica, Arial, sans-serif', SYSTEM = 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif';
  // Je Theme: Schrift, Schrift, Gewicht und Laufweite der Überschriften, Rundung von Flächen, kleinen Flächen und Knöpfen.
  var FORMEN = { sentimental: [SERIFE, SERIFE, "600", "-0.018em", "6px", "4px", "6px"], linie: [GROTESK, GROTESK, "500", "-0.03em", "0px", "0px", "0px"], satz: [SERIFE, SERIFE, "400", "-0.01em", "4px", "3px", "4px"],
    fluss: [SYSTEM, SYSTEM, "600", "-0.02em", "18px", "12px", "999px"], atelier: [GROTESK, SERIFE, "300", "-0.015em", "0px", "0px", "0px"], portfolio: [SYSTEM, SYSTEM, "700", "-0.035em", "4px", "2px", "4px"] };
  var ECKEN = { eckig: ["0px", "0px", "0px"], sanft: ["10px", "6px", "8px"], rund: ["24px", "14px", "999px"] };
  var NAMEN_WEB = ["bg", "fg", "akzent", "knopf", "akzent-grund", "dunkel-grund", "dunkel-text", "dunkel-akzent", "helligkeit", "schrift", "kopf", "gewicht", "laufweite", "rund", "rund-klein", "rund-knopf", "knopf-fuellung"], webStand = "";
  function rgb(f) { return [1, 3, 5].map(function (i) { return parseInt(f.substr(i, 2), 16); }); }
  function hex(c) { return "#" + c.map(function (v) { return ("0" + Math.round(Math.min(255, Math.max(0, v))).toString(16)).slice(-2); }).join(""); }
  function linear(v) { return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }
  function gamma(v) { v = Math.min(1, Math.max(0, v)); return v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055; }
  /** Helligkeit, Buntheit und Farbton in OKLCH; ohne Buntheit kein Farbton (null, wie in CSS). */
  function oklch(f) {
    var c = rgb(f).map(function (v) { return linear(v / 255); }), l = Math.cbrt(0.4122214708 * c[0] + 0.5363325363 * c[1] + 0.0514459929 * c[2]),
      m = Math.cbrt(0.2119034982 * c[0] + 0.6806995451 * c[1] + 0.1073969566 * c[2]), k = Math.cbrt(0.0883024619 * c[0] + 0.2817188376 * c[1] + 0.6299787005 * c[2]),
      a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * k, b = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * k, bunt = Math.hypot(a, b);
    return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * k, bunt, bunt > 1e-4 ? (Math.atan2(b, a) * 180 / Math.PI + 360) % 360 : null];
  }
  function ausOklch(h, bunt, ton) {
    var a = bunt * Math.cos(ton * Math.PI / 180), b = bunt * Math.sin(ton * Math.PI / 180), l = Math.pow(h + 0.3963377774 * a + 0.2158037573 * b, 3),
      m = Math.pow(h - 0.1055613458 * a - 0.0638541728 * b, 3), k = Math.pow(h - 0.0894841775 * a - 1.291485548 * b, 3);
    return hex([4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * k, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * k, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * k].map(function (v) { return gamma(v) * 255; }));
  }
  /** Wie color-mix(in oklch, a p%, b): der Farbton auf dem kürzeren Weg; fehlt er einer Farbe, gilt der der anderen. */
  function mischen(a, p, b) {
    var x = oklch(a), y = oklch(b), n = p / 100, u = x[2] == null ? y[2] : x[2], v = y[2] == null ? x[2] : y[2];
    if (u == null) u = v = 0;
    if (v - u > 180) u += 360; else if (u - v > 180) v += 360;
    return ausOklch(x[0] * n + y[0] * (1 - n), x[1] * n + y[1] * (1 - n), u * n + v * (1 - n));
  }
  function hell(f) { var c = rgb(f).map(function (v) { return linear(v / 255); }); return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; }
  function kontrast(a, b) { var x = hell(a), y = hell(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); }
  function formel(a, p, b) { return "color-mix(in oklch, " + a + " " + p + "%, " + b + ")"; }
  /** Die Farbe des Knopfs wie auf der Website: --f-a700, und wenn das zu wenig Kontrast hat (4,55 : 1), die
   *  erste dunklere Mischung, die der Kern als --farbe-knopf mitgibt (knopf_stil). */
  function knopffarbe(akzent, text, grund) {
    for (var p = 82; p >= 0; p--) { var f = mischen(akzent, p, text); if (kontrast(f, grund) >= 4.55) return p === 82 ? formel(akzent, p, text) : f; }
    return text;
  }
  function website() { var e = P.websiteAn() ? (P.zustand.daten || {}).website : null; return e && e.status === "ok" ? e.wert : null; }
  /** Der Wert für font-family zu einer Kennung des Katalogs (website_lesen.schriften) wie im Kern
   *  (src/website/schriften.rs); null beim Theme und bei unbekannten. Die Dateien lädt stil/schriften.css. */
  function familie(id) {
    if (id === "system") return SYSTEM;
    var s = website(), x = ((s && s.schriften) || []).find(function (y) { return y.id === id; });
    return x ? '"' + x.name + '", ' + (x.ersatz === "serif" ? 'Georgia, "Times New Roman", serif' : SYSTEM) : null;
  }
  /** Schrift von Text und Überschriften, Gewicht und Laufweite der Überschriften, so wie die Website sie zeigt:
   *  die gewählten Schriften des eigenen Designs, sonst die des Themes. */
  function schriften(theme, kopf, text) {
    var form = FORMEN[theme] || FORMEN.sentimental;
    return { text: familie(text) || form[0], kopf: familie(kopf) || form[1], gewicht: form[2], laufweite: form[3] };
  }
  /** Farben und Formen der Website als {Name: Wert} oder null. */
  function websiteWerte() {
    var s = website();
    if (!s) return null;
    var f = s.farben || {}, eigen = f.schema === "eigen" ? f.eigene || {} : {}, x = SCHEMATA[f.schema] || SCHEMATA.papier;
    // Eigene Farben kommen aus den Daten und werden Teil eines Stils: nur als #rrggbb (P.farbe).
    function farbe(k, i) { var c = P.farbe(eigen[k]) || x[i]; return /^#[0-9a-f]{6}$/i.test(c) ? c : x[i]; }
    var bg = farbe("hintergrund", 0), fg = farbe("text", 1), ak = farbe("akzent", 2), knopf = knopffarbe(ak, fg, bg);
    var form = FORMEN[s.theme] || FORMEN.sentimental, d = s.design || {}, schrift = schriften(s.theme, d.kopfschrift, d.textschrift), ecken = ECKEN[d.ecken] || form.slice(4);
    return { bg: bg, fg: fg, akzent: ak, knopf: knopf, "akzent-grund": formel(knopf, 85, fg),
      "dunkel-grund": formel(ak, 18, "#11161a"), "dunkel-text": formel(ak, 6, "#ffffff"), "dunkel-akzent": formel(ak, 35, "#ffffff"), helligkeit: hell(bg) < 0.2 ? "dark" : "light",
      schrift: schrift.text, kopf: schrift.kopf, gewicht: schrift.gewicht, laufweite: schrift.laufweite, rund: ecken[0], "rund-klein": ecken[1], "rund-knopf": d.knoepfe === "pille" ? "999px" : ecken[2],
      // Umrandete Knöpfe tragen keine Füllung, nur Rand und Schrift in ihrer Farbe.
      "knopf-fuellung": d.knoepfe === "umrandet" ? "0%" : "100%" };
  }
  /** Für das Blatt eines Texts (text.js › editor): der Name des Themes, wenn es die Gestalt der Website trägt
   *  (Seiten der Website, `data-website` am Rahmen; Karten und Aufruf sehen je Theme anders aus). Lädt die
   *  Angaben der Website, falls nötig, und hält die Variablen aktuell (bei jedem Zeichnen, billig: nur bei
   *  einer Änderung schreibt es Stile). */
  function blatt(d) {
    if (P.websiteAn() && !(P.zustand.daten || {}).website) {
      var stand = P.websiteAufbau ? P.websiteAufbau.lesestand() : 0;
      B.daten("website", "website_lesen", {}, false, function (w) { return P.websiteAufbau ? P.websiteAufbau.gelesen(w, stand) : w; });
    }
    var w = websiteWerte(), sig = w ? NAMEN_WEB.map(function (k) { return w[k]; }).join("|") : "", wurzel = document.documentElement.style;
    if (sig !== webStand) {
      webStand = sig;
      NAMEN_WEB.forEach(function (k) { if (w) wurzel.setProperty("--web-" + k, w[k]); else wurzel.removeProperty("--web-" + k); });
    }
    var s = website();
    return P.websiteAn() && (d.kopf || {}).ort === "seite" ? (s && FORMEN[s.theme] ? s.theme : "sentimental") : null;
  }

  // ------------------------------------------------------------ Gestaltung des Abschnitts
  function gestaltbar(art) { return GESTALTBAR.indexOf(art) >= 0; }
  function wert(b, k) { var g = (b.daten || {}).gestaltung || {}, x = GESTALTUNG.find(function (y) { return y[0] === k; }); return x[1].indexOf(g[k]) >= 0 ? g[k] : x[2]; }
  /** Kurzform für die Leiste am Abschnitt: nur, was von der Vorgabe abweicht. */
  function zusammenfassung(b) {
    var l = GESTALTUNG.filter(function (x) { return wert(b, x[0]) !== x[2]; }).map(function (x) { return t("abs.w_" + wert(b, x[0])); });
    return l.length ? l.join(" · ") : t("abs.vorgabe");
  }
  /** Eine Radiogruppe wie .pe-radio, mit Pfeiltasten. */
  function radio(name, k, werte, jetzt, setzen, farben) {
    return h("div", { class: farben ? "abs-farben" : "pe-radio abs-radio", role: "radiogroup", "aria-label": name, "data-k": k,
      onKeydown: function (e) {
        var n = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
        if (!n) return;
        var i = werte.indexOf(jetzt);
        e.preventDefault(); e.stopPropagation();
        var neu = werte[(i + n + werte.length) % werte.length];
        setzen(neu); B.fokus(k + "-" + neu);
      } },
      werte.map(function (w) {
        var an = w === jetzt;
        return h("button", { type: "button", role: "radio", "aria-checked": String(an), tabindex: an ? "0" : "-1", "data-k": k + "-" + w, "data-wert": w,
          onClick: function () { if (!an) setzen(w); } }, farben ? h("span", { class: "abs-farbe", "data-hg": w, "aria-hidden": "true" }) : null, h("span", null, t("abs.w_" + w)));
      }));
  }
  /** Die Gestaltung des gewählten Abschnitts: Hintergrund, Breite, Abstand und Ausrichtung, dazu „Zurücksetzen“.
   *  Sie steht in einem kleinen Fenster an der Leiste des Abschnitts (nicht im Blatt und nicht in der Seitenleiste).
   *  o = {b, setzen(k, w), zuruecksetzen}. */
  function gestaltung(o) {
    var b = o.b, abweichend = GESTALTUNG.some(function (x) { return wert(b, x[0]) !== x[2]; });
    return h("div", { class: "abs-gestaltung", "data-k": "abs-gestaltung", "data-block": b.id },
      GESTALTUNG.map(function (x) {
        var k = "abs-g-" + x[0];
        return h("div", { class: "abs-g-zeile" }, h("span", { class: "abs-g-name", id: k + "-name" }, t("abs." + x[0])),
          radio(t("abs." + x[0]), k, x[1], wert(b, x[0]), function (w) { o.setzen(x[0], w === x[2] ? null : w); }, x[0] === "hintergrund"));
      }),
      h("p", { class: "abs-g-hinweis" }, t("abs.gestaltungText")),
      h("div", { class: "abs-g-aktionen" },
        B.knopf({ icon: "arrow-counter-clockwise", text: h("span", null, t("abs.zuruecksetzenKurz")), titel: t("abs.zuruecksetzen"), k: "abs-zuruecksetzen", aus: !abweichend, onClick: o.zuruecksetzen })));
  }
  /** Die Leiste über einem gewählten Abschnitt im Blatt (Teil der schwebenden Leiste des Blocks, text.js ›
   *  blockLeiste): Art, „Gestaltung“ mit ihrem Fenster, Verschieben und Duplizieren.
   *  o = {b, erster, letzter, setzen(k, w), zuruecksetzen, hoch, runter, duplizieren}. */
  function leiste(o) {
    var b = o.b, name = P.bau.name(b.art), id = "abs-gestaltung:" + b.id, offen = B.istOffen(id);
    var knopf = h("button", { class: "btn btn-ghost pb-knopf ta-abschnitt-gestalten", type: "button", "data-k": "abs-leiste-gestaltung", title: t("abs.gestaltung"), "aria-label": t("abs.gestaltung"),
      "aria-haspopup": "dialog", "aria-expanded": String(offen),
      onClick: function (e) { B.umschalten(id)(e); if (!offen) B.fokus("abs-g-hintergrund-" + wert(b, "hintergrund")); } },
      icon("paint-brush"), h("span", { class: "ta-abschnitt-knopftext" }, t("abs.gestaltungOeffnen")),
      h("span", { class: "ta-abschnitt-gestaltung", "data-k": "abs-kurz-" + b.id }, zusammenfassung(b)), icon("caret-down", null, { class: "ta-abschnitt-pfeil" }));
    return h("div", { class: "ta-abschnitt-leiste", role: "toolbar", "aria-label": t("abs.leiste", { x: name }), "data-k": "abs-leiste-" + b.id, onMousedown: function (e) { if (e.target.closest("button")) e.preventDefault(); } },
      h("span", { class: "ta-abschnitt-art" }, P.bau.symbol((P.bau.liste().find(function (x) { return x[0] === b.art; }) || [b.art, "square"])[1]), h("span", null, name)),
      h("span", { class: "ta-abschnitt-knoepfe" },
        B.schwebe({ id: id, name: t("abs.gestaltung"), knopf: knopf, breite: "min(300px, calc(100vw - 16px))", inhalt: gestaltung(o) }),
        B.iknopf({ icon: "arrow-up", titel: t("abs.hoch"), k: "abs-leiste-hoch", aus: o.erster, onClick: o.hoch }),
        B.iknopf({ icon: "arrow-down", titel: t("abs.runter"), k: "abs-leiste-runter", aus: o.letzter, onClick: o.runter }),
        B.iknopf({ icon: "copy", titel: t("abs.duplizieren"), k: "abs-leiste-duplizieren", onClick: o.duplizieren })));
  }

  P.abschnitte = { gestaltbar: gestaltbar, wert: wert, katalog: katalog, gruppenVon: gruppenVon, fenster: fenster, leiste: leiste, blatt: blatt, schriften: schriften };
})();
