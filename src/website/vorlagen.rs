//! Seitenvorlagen (docs/VEREINFACHUNG.md 4.3): eine Vorlage ist nur eine Reihe vorbelegter Bausteine
//! im Format der Texte, mit Text in der Sprache der Website. Es gibt zwei Reihen:
//!
//! - `einrichtung`: die ersten Seiten einer neuen Website (Startseite, Blog, Über mich, Kontakt).
//!   Sie gehen mit der Einrichtung sofort ins Netz. Darum sind ihre Texte freundlich und ehrlich:
//!   keine erfundenen Stimmen, Personen oder Preise und kein Kontaktformular, das nichts sendet.
//!   Gestaltet sind sie wie Abschnitte aus dem Baukasten.
//! - `editor`: die Vorlagen des Editors (`website_vorlagen_lesen`), gebaut aus den Abschnitten des
//!   Baukastens. Ihre Platzhalter sagen, was hineingehört („… in einem Satz“), damit man sie vor dem
//!   Veröffentlichen füllt.

use crate::befehle::Kontext;
use crate::fehler::Ergebnis;
use serde_json::{json, Value};

pub(super) struct Vorlage {
    pub kennung: &'static str,
    pub titel: &'static str,
    /// Die Adresse; die Startseite hat zudem `/`.
    pub slug: String,
    pub beschreibung: &'static str,
    pub bloecke: Value,
}

type Paar = (&'static str, &'static str);

/// Die Wörter der Vorlagen in einer Sprache. Paare sind (Titel, Text), Dreier (Titel, Text, Knopf).
struct Worte {
    start: &'static str,
    gruss: &'static str,
    zu_texten: &'static str,
    worum: [&'static str; 3],
    neue: &'static str,
    schreib: [&'static str; 3],
    /// Titel, Adresse, Text, Beschreibung
    ueber: [&'static str; 4],
    gespraech: [&'static str; 2],
    kontakt: [&'static str; 4],
    /// Titel der Textliste, Beschreibung der Blogseite
    blog: [&'static str; 2],
    /// Titel, Adresse, Einleitung, Beschreibung, Name im Aufmacher
    projekt: [&'static str; 5],
    zahlen: [Paar; 3],
    ausgang: [&'static str; 2],
    schritte: [Paar; 3],
    mehr: [&'static str; 3],
    /// Ab 1.0.0, die Vorlagen des Editors aus dem Baukasten:
    /// Karten der Startseite
    schwerpunkte: [Paar; 3],
    /// Abschnitt „Kurz vorgestellt“ auf der Startseite (Titel, Text)
    vorstellung: Paar,
    /// Titel und Zitate der Stimmen; Platzhalter für Name und Rolle
    stimmen: (&'static str, [&'static str; 3]),
    person: [&'static str; 2],
    /// Über mich: Bild mit Text, Kennzahlen, Titel und Einträge der Zeitleiste (Zeit, Titel, Text)
    ueber_text: &'static str,
    ueber_zahlen: [Paar; 3],
    weg: (&'static str, [(&'static str, &'static str, &'static str); 3]),
    /// Kontakt: Titel und Einträge der häufigen Fragen
    fragen: (&'static str, [Paar; 3]),
    /// Angebot: Titel, Adresse, Einleitung, Beschreibung
    angebot: [&'static str; 4],
    leistungen: [Paar; 3],
    /// Titel und Einleitung der Preise, dann je Paket Titel, Preis, Text und Punkte
    preise: [&'static str; 2],
    pakete: [(&'static str, &'static str, &'static str, &'static [&'static str]); 3],
    anfragen: &'static str,
    ablauf: (&'static str, [Paar; 3]),
    angebot_aufruf: [&'static str; 3],
    /// Team: Titel, Adresse, Einleitung, Beschreibung; Platzhalter einer Person (Name, Rolle, Text)
    team: [&'static str; 4],
    mitglied: [&'static str; 3],
    arbeit: [&'static str; 2],
    team_aufruf: [&'static str; 3],
    /// Projekt: Zitat und Rolle der Stimme
    projekt_stimme: [&'static str; 2],
}

fn worte(sprache: &str) -> Worte {
    match sprache {
        "en" => Worte {
            start: "Home", gruss: "Welcome. This is where texts, notes and news will appear.", zu_texten: "Read the texts",
            worum: ["What this is about", "This website is brand new. Soon you will find texts, thoughts and everything I want to publish here.", "Come back any time, or subscribe to the feed so you don’t miss anything."],
            neue: "Latest texts", schreib: ["Write to me", "Questions, tips or just a hello: I look forward to your message.", "Get in touch"],
            ueber: ["About me", "about", "I will introduce myself here soon: who I am, what I work on and what drives me.", "Who is behind this website."],
            gespraech: ["Fancy a chat?", "Write to me"],
            kontakt: ["Contact", "contact", "Would you like to get in touch? I will add ways to reach me here shortly.", "How to reach me."],
            blog: ["All texts", "All published texts, newest first."],
            projekt: ["Project", "project", "What this project is about, in one sentence.", "A project at a glance.", "Project name"],
            zahlen: [("12", "Months"), ("3", "People involved"), ("1", "Place")],
            ausgang: ["Starting point", "What prompted it, and which question came first?"],
            schritte: [("Idea", "How it all began."), ("Implementation", "What was done and how."), ("Result", "What came of it.")],
            mehr: ["Want to know more?", "Write to me if you have questions about the project.", "Get in touch"],
            schwerpunkte: [("First focus", "What this website stands for, in one sentence."), ("Second focus", "What visitors will find here."), ("Third focus", "What makes this work special.")],
            vorstellung: ("In brief", "A few sentences about the person or the project: who is behind it and what it is about."),
            stimmen: ("What others say", ["What someone says about working together, in one or two sentences.", "A second voice, short and specific.", "A third voice completes the picture."]),
            person: ["First and last name", "Company or place"],
            ueber_text: "Who I am, what I work on and what drives me. A picture alongside makes the page personal.",
            ueber_zahlen: [("12", "Years of experience"), ("80", "Projects"), ("3", "Languages")],
            weg: ("My path", [("2016", "The beginning", "Where it all started."), ("2020", "A turning point", "What changed."), ("Today", "Now", "What I work on today.")]),
            fragen: ("Frequently asked questions", [("A question people often ask?", "The answer, short and friendly."), ("A second common question?", "One or two sentences are enough here too."), ("And a third?", "Anything else that matters.")]),
            angebot: ["Services", "services", "What I offer and for whom, in one sentence.", "Services and prices at a glance."],
            leistungen: [("First service", "What it includes, in one sentence."), ("Second service", "What it includes, in one sentence."), ("Third service", "What it includes, in one sentence.")],
            preise: ["Prices", "Three packages that can be adjusted as needed."],
            pakete: [
                ("Basic", "from €…", "To get started.", &["What is included", "Another service"]),
                ("Plus", "from €…", "When you need a little more.", &["Everything in “Basic”", "What is added", "One more thing"]),
                ("Complete", "on request", "For larger projects.", &["Everything in “Plus”", "Personal support"]),
            ],
            anfragen: "Enquire",
            ablauf: ("How it works", [("Getting to know each other", "A first conversation clarifies what it is about."), ("Proposal", "A clear proposal with scope and price."), ("Delivery", "Step by step to the result.")]),
            angebot_aufruf: ["Does something fit?", "Write to me and we will find the right option together.", "Enquire"],
            team: ["Team", "team", "Who is behind this work, in one sentence.", "The people behind this website."],
            mitglied: ["First and last name", "Role", "What this person brings, in one sentence."],
            arbeit: ["How we work", "What connects us and what people can rely on."],
            team_aufruf: ["Want to work with us?", "We look forward to your message.", "Get in touch"],
            projekt_stimme: ["What the client says about the result.", "Role in the project"],
        },
        "fr" => Worte {
            start: "Accueil", gruss: "Bienvenue. Ici paraîtront bientôt des textes, des notes et des nouvelles.", zu_texten: "Lire les textes",
            worum: ["De quoi il s’agit", "Ce site vient de naître. Tu y trouveras bientôt des textes, des réflexions et tout ce que je souhaite publier.", "Reviens quand tu veux ou abonne-toi au flux pour ne rien manquer."],
            neue: "Textes récents", schreib: ["Écris-moi", "Questions, remarques ou simple bonjour : ton message me fera plaisir.", "Me contacter"],
            ueber: ["À propos", "a-propos", "Je me présenterai bientôt ici : qui je suis, sur quoi je travaille et ce qui me motive.", "Qui se cache derrière ce site."],
            gespraech: ["Envie d’en parler ?", "Écris-moi"],
            kontakt: ["Contact", "contact", "Tu veux me contacter ? J’ajouterai bientôt ici les moyens de me joindre.", "Comment me joindre."],
            blog: ["Tous les textes", "Tous les textes publiés, du plus récent au plus ancien."],
            projekt: ["Projet", "projet", "De quoi parle ce projet, en une phrase.", "Un projet en bref.", "Nom du projet"],
            zahlen: [("12", "Mois"), ("3", "Participants"), ("1", "Lieu")],
            ausgang: ["Point de départ", "Qu’est-ce qui l’a motivé, et quelle question se posait au début ?"],
            schritte: [("Idée", "Comment tout a commencé."), ("Réalisation", "Ce qui a été fait, et comment."), ("Résultat", "Ce qui en est sorti.")],
            mehr: ["En savoir plus ?", "Écris-moi si tu as des questions sur le projet.", "Me contacter"],
            schwerpunkte: [("Premier axe", "Ce que représente ce site, en une phrase."), ("Deuxième axe", "Ce que les visiteurs trouvent ici."), ("Troisième axe", "Ce qui rend ce travail particulier.")],
            vorstellung: ("En bref", "Quelques phrases sur la personne ou le projet : qui est derrière et de quoi il s’agit."),
            stimmen: ("Ils en parlent", ["Ce que quelqu’un dit de la collaboration, en une ou deux phrases.", "Un deuxième témoignage, court et concret.", "Un troisième témoignage complète le tableau."]),
            person: ["Prénom Nom", "Entreprise ou lieu"],
            ueber_text: "Qui je suis, sur quoi je travaille et ce qui me motive. Une image à côté rend la page personnelle.",
            ueber_zahlen: [("12", "Ans d’expérience"), ("80", "Projets"), ("3", "Langues")],
            weg: ("Mon parcours", [("2016", "Le début", "Où tout a commencé."), ("2020", "Un tournant", "Ce qui a changé."), ("Aujourd’hui", "Maintenant", "Ce sur quoi je travaille aujourd’hui.")]),
            fragen: ("Questions fréquentes", [("Une question souvent posée ?", "La réponse, courte et aimable."), ("Une deuxième question fréquente ?", "Une ou deux phrases suffisent ici aussi."), ("Et une troisième ?", "Ce qui compte encore.")]),
            angebot: ["Offre", "offre", "Ce que je propose et pour qui, en une phrase.", "Prestations et tarifs en un coup d’œil."],
            leistungen: [("Première prestation", "Ce qu’elle comprend, en une phrase."), ("Deuxième prestation", "Ce qu’elle comprend, en une phrase."), ("Troisième prestation", "Ce qu’elle comprend, en une phrase.")],
            preise: ["Tarifs", "Trois formules adaptables selon les besoins."],
            pakete: [
                ("Essentiel", "à partir de … €", "Pour commencer.", &["Ce qui est inclus", "Une autre prestation"]),
                ("Plus", "à partir de … €", "Quand il en faut un peu plus.", &["Tout ce que contient « Essentiel »", "Ce qui s’ajoute", "Encore autre chose"]),
                ("Complet", "sur demande", "Pour les projets plus importants.", &["Tout ce que contient « Plus »", "Un accompagnement personnel"]),
            ],
            anfragen: "Demander",
            ablauf: ("Comment ça se passe", [("Premier échange", "Un premier entretien précise de quoi il s’agit."), ("Proposition", "Une proposition claire avec contenu et prix."), ("Réalisation", "Étape par étape jusqu’au résultat.")]),
            angebot_aufruf: ["Quelque chose te convient ?", "Écris-moi et nous trouverons ensemble la bonne formule.", "Demander"],
            team: ["Équipe", "equipe", "Qui se cache derrière ce travail, en une phrase.", "Les personnes derrière ce site."],
            mitglied: ["Prénom Nom", "Rôle", "Ce que cette personne apporte, en une phrase."],
            arbeit: ["Notre façon de travailler", "Ce qui nous unit et sur quoi on peut compter."],
            team_aufruf: ["Envie de travailler avec nous ?", "Nous attendons ton message avec plaisir.", "Nous contacter"],
            projekt_stimme: ["Ce que le client dit du résultat.", "Rôle dans le projet"],
        },
        "es" => Worte {
            start: "Inicio", gruss: "Bienvenido. Aquí aparecerán textos, notas y novedades.", zu_texten: "Leer los textos",
            worum: ["De qué se trata", "Este sitio es nuevo. Pronto encontrarás aquí textos, ideas y todo lo que quiero publicar.", "Vuelve cuando quieras o suscríbete al feed para no perderte nada."],
            neue: "Textos recientes", schreib: ["Escríbeme", "Preguntas, sugerencias o un simple saludo: me alegrará tu mensaje.", "Contactar"],
            ueber: ["Sobre mí", "sobre-mi", "Pronto me presentaré aquí: quién soy, en qué trabajo y qué me mueve.", "Quién está detrás de este sitio."],
            gespraech: ["¿Hablamos?", "Escríbeme"],
            kontakt: ["Contacto", "contacto", "¿Quieres ponerte en contacto conmigo? Pronto añadiré aquí cómo localizarme.", "Cómo localizarme."],
            blog: ["Todos los textos", "Todos los textos publicados, los más recientes primero."],
            projekt: ["Proyecto", "proyecto", "De qué trata este proyecto, en una frase.", "Un proyecto de un vistazo.", "Nombre del proyecto"],
            zahlen: [("12", "Meses"), ("3", "Participantes"), ("1", "Lugar")],
            ausgang: ["Punto de partida", "¿Qué lo motivó y qué pregunta había al principio?"],
            schritte: [("Idea", "Cómo empezó todo."), ("Realización", "Qué se hizo y cómo."), ("Resultado", "Qué salió de ello.")],
            mehr: ["¿Quieres saber más?", "Escríbeme si tienes preguntas sobre el proyecto.", "Contactar"],
            schwerpunkte: [("Primer enfoque", "Lo que representa este sitio, en una frase."), ("Segundo enfoque", "Lo que encuentran aquí los visitantes."), ("Tercer enfoque", "Lo que hace especial este trabajo.")],
            vorstellung: ("En pocas palabras", "Unas frases sobre la persona o el proyecto: quién está detrás y de qué se trata."),
            stimmen: ("Lo que dicen otros", ["Lo que alguien dice sobre la colaboración, en una o dos frases.", "Una segunda opinión, breve y concreta.", "Una tercera opinión completa el cuadro."]),
            person: ["Nombre Apellido", "Empresa o lugar"],
            ueber_text: "Quién soy, en qué trabajo y qué me mueve. Una imagen al lado hace la página más personal.",
            ueber_zahlen: [("12", "Años de experiencia"), ("80", "Proyectos"), ("3", "Idiomas")],
            weg: ("Mi camino", [("2016", "El comienzo", "Dónde empezó todo."), ("2020", "Un punto de inflexión", "Qué cambió."), ("Hoy", "Ahora", "En qué trabajo hoy.")]),
            fragen: ("Preguntas frecuentes", [("¿Una pregunta que se hace a menudo?", "La respuesta, breve y amable."), ("¿Una segunda pregunta frecuente?", "Aquí también bastan una o dos frases."), ("¿Y una tercera?", "Lo que además importa.")]),
            angebot: ["Oferta", "oferta", "Lo que ofrezco y para quién, en una frase.", "Servicios y precios de un vistazo."],
            leistungen: [("Primer servicio", "Lo que incluye, en una frase."), ("Segundo servicio", "Lo que incluye, en una frase."), ("Tercer servicio", "Lo que incluye, en una frase.")],
            preise: ["Precios", "Tres paquetes que se adaptan según la necesidad."],
            pakete: [
                ("Básico", "desde … €", "Para empezar.", &["Lo que incluye", "Otro servicio"]),
                ("Plus", "desde … €", "Cuando hace falta un poco más.", &["Todo lo de «Básico»", "Lo que se añade", "Algo más"]),
                ("Completo", "a consultar", "Para proyectos más grandes.", &["Todo lo de «Plus»", "Acompañamiento personal"]),
            ],
            anfragen: "Consultar",
            ablauf: ("Cómo funciona", [("Conocernos", "Una primera conversación aclara de qué se trata."), ("Propuesta", "Una propuesta clara con alcance y precio."), ("Realización", "Paso a paso hasta el resultado.")]),
            angebot_aufruf: ["¿Te encaja algo?", "Escríbeme y encontraremos juntos lo adecuado.", "Consultar"],
            team: ["Equipo", "equipo", "Quién está detrás de este trabajo, en una frase.", "Las personas detrás de este sitio."],
            mitglied: ["Nombre Apellido", "Función", "Lo que aporta esta persona, en una frase."],
            arbeit: ["Cómo trabajamos", "Lo que nos une y en qué se puede confiar."],
            team_aufruf: ["¿Quieres trabajar con nosotros?", "Nos alegrará recibir tu mensaje.", "Contactar"],
            projekt_stimme: ["Lo que dice el cliente sobre el resultado.", "Función en el proyecto"],
        },
        _ => Worte {
            start: "Startseite", gruss: "Schön, dass du da bist. Hier erscheinen bald Texte, Notizen und Neuigkeiten.", zu_texten: "Zu den Texten",
            worum: ["Worum es hier geht", "Diese Website ist gerade neu entstanden. Bald findest du hier Texte, Gedanken und alles, was ich veröffentlichen möchte.", "Schau gern wieder vorbei oder abonniere den Feed, damit du nichts verpasst."],
            neue: "Neue Texte", schreib: ["Schreib mir", "Fragen, Hinweise oder einfach ein Gruß: Ich freue mich über deine Nachricht.", "Zum Kontakt"],
            ueber: ["Über mich", "ueber-mich", "Hier stelle ich mich bald ausführlicher vor: wer ich bin, woran ich arbeite und was mich antreibt.", "Wer hinter dieser Website steht."],
            gespraech: ["Lust auf ein Gespräch?", "Schreib mir"],
            kontakt: ["Kontakt", "kontakt", "Du möchtest mit mir in Kontakt treten? Wie du mich erreichst, steht hier in Kürze.", "So erreichst du mich."],
            blog: ["Alle Texte", "Alle veröffentlichten Texte, die neuesten zuerst."],
            projekt: ["Projekt", "projekt", "Worum es in diesem Projekt geht, in einem Satz.", "Ein Projekt im Überblick.", "Name des Projekts"],
            zahlen: [("12", "Monate"), ("3", "Beteiligte"), ("1", "Ort")],
            ausgang: ["Ausgangslage", "Was war der Anlass, und welche Frage stand am Anfang?"],
            schritte: [("Idee", "Wie alles begann."), ("Umsetzung", "Was getan wurde und wie."), ("Ergebnis", "Was daraus entstanden ist.")],
            mehr: ["Mehr erfahren?", "Schreib mir, wenn du Fragen zum Projekt hast.", "Kontakt aufnehmen"],
            schwerpunkte: [("Erster Schwerpunkt", "Wofür diese Website steht, in einem Satz."), ("Zweiter Schwerpunkt", "Was Besucherinnen und Besucher hier finden."), ("Dritter Schwerpunkt", "Was diese Arbeit besonders macht.")],
            vorstellung: ("Kurz vorgestellt", "Ein paar Sätze zur Person oder zum Projekt: wer dahintersteht und worum es geht."),
            stimmen: ("Das sagen andere", ["Was jemand über die Zusammenarbeit sagt, in ein oder zwei Sätzen.", "Eine zweite Stimme, gern kurz und konkret.", "Eine dritte Stimme rundet das Bild ab."]),
            person: ["Vorname Nachname", "Firma oder Ort"],
            ueber_text: "Wer ich bin, woran ich arbeite und was mich antreibt. Ein Bild daneben macht die Seite persönlich.",
            ueber_zahlen: [("12", "Jahre Erfahrung"), ("80", "Projekte"), ("3", "Sprachen")],
            weg: ("Mein Weg", [("2016", "Der Anfang", "Wo alles begann."), ("2020", "Ein Wendepunkt", "Was sich verändert hat."), ("Heute", "Jetzt", "Woran ich heute arbeite.")]),
            fragen: ("Häufige Fragen", [("Eine Frage, die oft gestellt wird?", "Die Antwort darauf, kurz und freundlich."), ("Eine zweite häufige Frage?", "Auch hier genügen ein oder zwei Sätze."), ("Und eine dritte?", "Was sonst noch wichtig ist.")]),
            angebot: ["Angebot", "angebot", "Was ich anbiete und für wen, in einem Satz.", "Leistungen und Preise im Überblick."],
            leistungen: [("Erste Leistung", "Was dazugehört, in einem Satz."), ("Zweite Leistung", "Was dazugehört, in einem Satz."), ("Dritte Leistung", "Was dazugehört, in einem Satz.")],
            preise: ["Preise", "Drei Pakete, die sich nach Bedarf anpassen lassen."],
            pakete: [
                ("Basis", "ab … €", "Für den Einstieg.", &["Was enthalten ist", "Noch eine Leistung"]),
                ("Plus", "ab … €", "Wenn es etwas mehr sein darf.", &["Alles aus „Basis“", "Was dazukommt", "Noch etwas"]),
                ("Komplett", "auf Anfrage", "Für größere Vorhaben.", &["Alles aus „Plus“", "Persönliche Begleitung"]),
            ],
            anfragen: "Anfragen",
            ablauf: ("So läuft es ab", [("Kennenlernen", "Ein erstes Gespräch klärt, worum es geht."), ("Angebot", "Ein klarer Vorschlag mit Umfang und Preis."), ("Umsetzung", "Schritt für Schritt bis zum Ergebnis.")]),
            angebot_aufruf: ["Passt etwas davon?", "Schreib mir, dann finden wir gemeinsam das Richtige.", "Anfragen"],
            team: ["Team", "team", "Wer hinter dieser Arbeit steht, in einem Satz.", "Die Menschen hinter dieser Website."],
            mitglied: ["Vorname Nachname", "Aufgabe", "Was diese Person einbringt, in einem Satz."],
            arbeit: ["Wie wir arbeiten", "Was uns verbindet und worauf man sich verlassen kann."],
            team_aufruf: ["Lust, mit uns zu arbeiten?", "Wir freuen uns auf deine Nachricht.", "Kontakt aufnehmen"],
            projekt_stimme: ["Was die Auftraggeberin oder der Auftraggeber über das Ergebnis sagt.", "Rolle im Projekt"],
        },
    }
}

/// Ein Block im Format der Texte; leere Daten entfallen.
fn b(id: &str, art: &str, text: &str, daten: Value) -> Value {
    let mut b = json!({ "id": id, "art": art, "text": text });
    if daten.as_object().is_some_and(|d| !d.is_empty()) { b["daten"] = daten; }
    b
}

/// Ein Aufruf ohne eigenes Ziel: sein Knopf führt zur Seite mit dem Kontakt (`darstellung::knopf_ziel`).
fn aufruf(id: &str, [titel, text, knopf]: [&str; 3], gestaltung: Value) -> Value {
    b(id, "aufruf", text, json!({ "titel": titel, "cta": knopf, "gestaltung": gestaltung }))
}

/// Die Gestaltung eines Abschnitts wie in „Abschnitt einfügen“ (`website::design::GESTALTBAR`).
fn sanft_mitte() -> Value { json!({ "hintergrund": "sanft", "ausrichtung": "mitte" }) }
fn akzent() -> Value { json!({ "hintergrund": "akzent", "ausrichtung": "mitte", "abstand": "gross" }) }

fn ueberschrift(id: &str, text: &str) -> Value { b(id, "ueberschrift", text, json!({ "ebene": 2 })) }
fn absatz(id: &str, text: &str) -> Value { b(id, "absatz", text, json!({})) }

/// Ohne eigene Breite: Alle Abschnitte einer Vorlage stehen an derselben Kante, nur Bänder über die
/// ganze Breite (`voll`) und schmale Lesespalten weichen ab.
fn karten(id: &str, eintraege: &[Paar]) -> Value {
    b(id, "karten", "", json!({ "spalten": 3, "eintraege": eintraege.iter().map(|(titel, text)| json!({ "titel": titel, "text": text })).collect::<Vec<_>>() }))
}

fn kennzahlen(id: &str, eintraege: &[Paar], gestaltung: Value) -> Value {
    b(id, "kennzahlen", "", json!({ "spalten": 3, "eintraege": eintraege.iter().map(|(wert, text)| json!({ "wert": wert, "text": text })).collect::<Vec<_>>(), "gestaltung": gestaltung }))
}

fn fragen(id: &str, eintraege: &[Paar]) -> Value {
    b(id, "fragen", "", json!({ "eintraege": eintraege.iter().map(|(frage, antwort)| json!({ "frage": frage, "antwort": antwort })).collect::<Vec<_>>(), "gestaltung": { "breite": "schmal" } }))
}

/// Eine Zeitleiste als Schritte; ohne Gestaltung, wenn `gestaltung` `None` ist (etwa unter einer
/// Überschrift, die sonst außerhalb des Hintergrunds stünde).
fn schritte(id: &str, eintraege: &[Paar], gestaltung: Option<Value>) -> Value {
    let mut d = json!({ "form": "schritte", "eintraege": eintraege.iter().map(|(titel, text)| json!({ "zeit": "", "titel": titel, "text": text })).collect::<Vec<_>>() });
    if let Some(g) = gestaltung { d["gestaltung"] = g; }
    b(id, "zeitleiste", "", d)
}

/// Stimmen mit Platzhaltern für Name und Rolle; ohne Titel, wenn `titel` leer ist.
fn stimmen(id: &str, titel: &str, zitate: &[&str], [name, rolle]: [&str; 2], gestaltung: Value) -> Value {
    let mut d = json!({ "eintraege": zitate.iter().map(|z| json!({ "zitat": z, "name": name, "rolle": rolle })).collect::<Vec<_>>(), "gestaltung": gestaltung });
    if !titel.is_empty() { d["titel"] = json!(titel); }
    b(id, "stimmen", "", d)
}

/// Die ersten Seiten einer neuen Website: Startseite, Blog, Über mich und Kontakt. Sie gehen sofort
/// ins Netz und enthalten darum nichts Erfundenes (siehe oben). `name` und `beschreibung` der
/// Website stehen im Aufmacher der Startseite.
pub(super) fn einrichtung(sprache: &str, name: &str, beschreibung: &str) -> Vec<Vorlage> {
    let w = worte(sprache);
    let einleitung = if beschreibung.trim().is_empty() { w.gruss } else { beschreibung.trim() };
    vec![
        Vorlage { kennung: "startseite", titel: w.start, slug: crate::inhalte::texte::slug_aus(w.start), beschreibung: "", bloecke: json!([
            b("aufmacher", "aufmacher", einleitung, json!({ "titel": name, "cta": w.zu_texten, "link": "/blog", "gestaltung": { "hintergrund": "sanft", "abstand": "gross", "ausrichtung": "mitte" } })),
            ueberschrift("worum", w.worum[0]),
            absatz("worum-1", w.worum[1]),
            absatz("worum-2", w.worum[2]),
            b("neue", "textliste", "", json!({ "titel": w.neue })),
            aufruf("schreib", w.schreib, akzent()),
        ]) },
        Vorlage { kennung: "blog", titel: "Blog", slug: "blog".into(), beschreibung: w.blog[1], bloecke: json!([b("alle", "textliste", "", json!({ "titel": w.blog[0] }))]) },
        Vorlage { kennung: "ueber", titel: w.ueber[0], slug: w.ueber[1].into(), beschreibung: w.ueber[3], bloecke: json!([
            ueberschrift("ueber", w.ueber[0]),
            absatz("ueber-text", w.ueber[2]),
            aufruf("gespraech", [w.gespraech[0], "", w.gespraech[1]], sanft_mitte()),
        ]) },
        // `kontakt` merkt sich den Absatz, zu dem Aufrufe ohne eigenes Ziel führen.
        Vorlage { kennung: "kontakt", titel: w.kontakt[0], slug: w.kontakt[1].into(), beschreibung: w.kontakt[3], bloecke: json!([
            ueberschrift("kontakt", w.kontakt[0]),
            b("kontakt-text", "absatz", w.kontakt[2], json!({ "kontakt": true })),
        ]) },
    ]
}

/// Die Vorlagen des Editors aus den Abschnitten des Baukastens: Startseite, Über mich, Team,
/// Angebot, Projekt und Kontakt, in dieser Reihenfolge (so stehen sie in der Palette).
pub(super) fn editor(sprache: &str, name: &str, beschreibung: &str) -> Vec<Vorlage> {
    let w = worte(sprache);
    let einleitung = if beschreibung.trim().is_empty() { w.gruss } else { beschreibung.trim() };
    let vorlage = |kennung, [titel, slug, _, beschreibung]: [&'static str; 4], bloecke| Vorlage { kennung, titel, slug: slug.into(), beschreibung, bloecke };
    let pakete: Vec<Value> = w.pakete.iter().enumerate().map(|(i, (titel, preis, text, punkte))| {
        let mut p = json!({ "titel": titel, "preis": preis, "text": text, "punkte": punkte, "knopf": { "beschriftung": w.anfragen, "link": "" } });
        if i == 1 { p["hervorgehoben"] = json!(true); }
        p
    }).collect();
    vec![
        Vorlage { kennung: "startseite", titel: w.start, slug: crate::inhalte::texte::slug_aus(w.start), beschreibung: "", bloecke: json!([
            b("aufmacher", "aufmacher", einleitung, json!({ "titel": name, "cta": w.zu_texten, "link": "/blog", "gestaltung": { "hintergrund": "sanft", "abstand": "gross", "ausrichtung": "mitte" } })),
            karten("schwerpunkte", &w.schwerpunkte),
            b("vorstellung", "abschnitt", w.vorstellung.1, json!({ "titel": w.vorstellung.0, "gestaltung": { "breite": "schmal" } })),
            stimmen("stimmen", w.stimmen.0, &w.stimmen.1, w.person, json!({ "abstand": "gross" })),
            b("neue", "textliste", "", json!({ "titel": w.neue })),
            aufruf("schreib", w.schreib, akzent()),
        ]) },
        Vorlage { kennung: "ueber", titel: w.ueber[0], slug: w.ueber[1].into(), beschreibung: w.ueber[3], bloecke: json!([
            ueberschrift("ueber", w.ueber[0]),
            b("ueber-text", "bild_text", w.ueber_text, json!({})),
            kennzahlen("ueber-zahlen", &w.ueber_zahlen, json!({ "ausrichtung": "mitte" })),
            ueberschrift("weg", w.weg.0),
            b("weg-eintraege", "zeitleiste", "", json!({ "eintraege": w.weg.1.iter().map(|(zeit, titel, text)| json!({ "zeit": zeit, "titel": titel, "text": text })).collect::<Vec<_>>() })),
            aufruf("gespraech", [w.gespraech[0], "", w.gespraech[1]], sanft_mitte()),
        ]) },
        vorlage("team", w.team, json!([
            b("team", "aufmacher", w.team[2], json!({ "titel": w.team[0], "gestaltung": sanft_mitte() })),
            b("personen", "personen", "", json!({ "eintraege": (0..3).map(|_| json!({ "name": w.mitglied[0], "rolle": w.mitglied[1], "text": w.mitglied[2] })).collect::<Vec<_>>(), "gestaltung": { "abstand": "gross" } })),
            b("arbeit", "abschnitt", w.arbeit[1], json!({ "titel": w.arbeit[0], "gestaltung": { "breite": "schmal" } })),
            aufruf("mitmachen", w.team_aufruf, akzent()),
        ])),
        vorlage("angebot", w.angebot, json!([
            b("angebot", "aufmacher", w.angebot[2], json!({ "titel": w.angebot[0], "gestaltung": sanft_mitte() })),
            karten("leistungen", &w.leistungen),
            b("preise", "angebote", w.preise[1], json!({ "titel": w.preise[0], "eintraege": pakete, "gestaltung": { "ausrichtung": "mitte", "abstand": "gross" } })),
            ueberschrift("ablauf", w.ablauf.0),
            schritte("ablauf-schritte", &w.ablauf.1, None),
            ueberschrift("fragen", w.fragen.0),
            fragen("fragen-liste", &w.fragen.1),
            aufruf("anfragen", w.angebot_aufruf, akzent()),
        ])),
        Vorlage { kennung: "projekt", titel: w.projekt[0], slug: w.projekt[1].into(), beschreibung: w.projekt[3], bloecke: json!([
            b("projekt", "aufmacher", w.projekt[2], json!({ "titel": w.projekt[4], "gestaltung": { "abstand": "gross" } })),
            kennzahlen("zahlen", &w.zahlen, json!({ "hintergrund": "dunkel", "breite": "voll", "ausrichtung": "mitte" })),
            ueberschrift("ausgang", w.ausgang[0]),
            absatz("ausgang-text", w.ausgang[1]),
            schritte("schritte", &w.schritte, Some(json!({ "hintergrund": "sanft" }))),
            stimmen("stimme", "", &[w.projekt_stimme[0]], [w.person[0], w.projekt_stimme[1]], json!({ "ausrichtung": "mitte" })),
            aufruf("mehr", w.mehr, akzent()),
        ]) },
        Vorlage { kennung: "kontakt", titel: w.kontakt[0], slug: w.kontakt[1].into(), beschreibung: w.kontakt[3], bloecke: json!([
            ueberschrift("kontakt", w.kontakt[0]),
            b("kontakt-text", "absatz", w.kontakt[2], json!({ "kontakt": true })),
            ueberschrift("fragen", w.fragen.0),
            fragen("fragen-liste", &w.fragen.1),
        ]) },
    ]
}

/// `website_vorlagen_lesen`: die Vorlagen des Editors in der Sprache der Website, je mit Titel und
/// Bausteinen (der Editor gibt den Bausteinen neue Kennungen).
pub(super) async fn lesen(k: &Kontext) -> Ergebnis<Value> {
    let (name, sprache, beschreibung): (String, String, String) = sqlx::query_as("SELECT name, sprache, beschreibung FROM website WHERE id = 1").fetch_one(&k.z.db).await?;
    let vorlagen: Vec<Value> = editor(&sprache, &name, &beschreibung).into_iter()
        .map(|v| json!({ "kennung": v.kennung, "titel": v.titel, "bloecke": v.bloecke }))
        .collect();
    Ok(json!({ "vorlagen": vorlagen }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Die Vorlagen, die der Editor anbietet, in dieser Reihenfolge (wie `editor_bausteine.js`).
    const ANGEBOTEN: [&str; 6] = ["startseite", "ueber", "team", "angebot", "projekt", "kontakt"];

    /// Prüft die Bausteine wie beim Speichern und verlangt, dass dabei nichts wegfällt (etwa eine
    /// Gestaltung an einem Baustein, der keine trägt, oder ein Feld, das es nicht gibt).
    fn unveraendert_gueltig(s: &str, v: &Vorlage) {
        assert_eq!(super::super::seitenadresse_pruefen(&v.slug).unwrap(), v.slug, "{s} {}", v.kennung);
        let roh: Vec<crate::inhalte::Block> = serde_json::from_value(v.bloecke.clone()).unwrap();
        let geprueft = crate::inhalte::bloecke_pruefen(roh).unwrap_or_else(|f| panic!("{s} {}: {f:?}", v.kennung));
        for (g, o) in serde_json::to_value(&geprueft).unwrap().as_array().unwrap().iter().zip(v.bloecke.as_array().unwrap()) {
            assert_eq!(g, o, "{s} {}: die Prüfung ändert die Vorlage", v.kennung);
        }
    }

    /// Jede Vorlage besteht die Prüfung der Texte unverändert, in jeder Sprache, und hat eine
    /// gültige Adresse. Der Editor bietet sie in der Reihenfolge von `ANGEBOTEN` an.
    #[test]
    fn vorlagen_in_allen_sprachen() {
        for s in super::super::stand::SPRACHEN {
            let e = einrichtung(s, "Alex Beispiel", "");
            assert_eq!(e.iter().map(|x| x.kennung).collect::<Vec<_>>(), ["startseite", "blog", "ueber", "kontakt"]);
            assert_eq!(e[0].slug, crate::inhalte::texte::slug_aus(e[0].titel));
            let v = editor(s, "Alex Beispiel", "");
            assert_eq!(v.iter().map(|x| x.kennung).collect::<Vec<_>>(), ANGEBOTEN);
            for x in e.iter().chain(&v) { unveraendert_gueltig(s, x); }
            // Gleiche Seiten haben in beiden Reihen dieselbe Adresse und denselben Titel.
            for x in &v {
                if let Some(y) = e.iter().find(|y| y.kennung == x.kennung) { assert_eq!((&x.slug, x.titel), (&y.slug, y.titel), "{s} {}", x.kennung); }
            }
        }
    }

    /// Die ersten Seiten gehen mit der Einrichtung sofort ins Netz: keine erfundenen Stimmen,
    /// Personen oder Preise, kein Kontaktformular. Die Vorlagen des Editors nutzen die Abschnitte
    /// des Baukastens.
    #[test]
    fn einrichtung_ehrlich_editor_mit_abschnitten() {
        let arten = |v: &Vorlage| v.bloecke.as_array().unwrap().iter().map(|b| b["art"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        for s in super::super::stand::SPRACHEN {
            for v in einrichtung(s, "", "") {
                for a in arten(&v) { assert!(!["stimmen", "personen", "angebote", "kontaktformular"].contains(&a.as_str()), "{s} {}: {a}", v.kennung); }
            }
            let alle: Vec<String> = editor(s, "", "").iter().flat_map(arten).collect();
            for a in ["stimmen", "personen", "angebote", "karten", "kennzahlen", "fragen", "bild_text"] { assert!(alle.iter().any(|x| x == a), "{s}: {a} fehlt in den Vorlagen"); }
            for v in editor(s, "", "") {
                let gestaltet = v.bloecke.as_array().unwrap().iter().filter(|b| b.pointer("/daten/gestaltung").is_some()).count();
                assert!(gestaltet >= 1, "{s} {}: gestaltet wie Abschnitte", v.kennung);
            }
        }
    }
}
