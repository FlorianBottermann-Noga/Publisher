//! Wörter des Kontaktformulars in den vier Sprachen der Website.
//!
//! [`standard`] sind die Texte des Formulars (Beschriftungen, Datenschutzhinweis, Erfolg, Fehler,
//! Betreff der E-Mail); bis Etappe 4a ließen sie sich je Sprache ändern. [`Woerter`] sind feste
//! Meldungen (Prüfung der Felder, Schutz).

/// Der Text eines Felds in einer Sprache (Deutsch, wenn die Sprache unbekannt ist).
pub fn standard(sprache: &str, feld: &str) -> &'static str {
    let t: &[(&str, &str)] = match sprache {
        "en" => &[
            ("name", "Name"),
            ("email", "Email address"),
            ("betreff", "Subject"),
            ("nachricht", "Message"),
            ("senden", "Send message"),
            ("datenschutz", "We only use your details to answer your enquiry. Your message is encrypted on this website’s server as soon as it arrives and kept there only until we collect it. We delete it once your enquiry has been dealt with, unless we are required to keep it."),
            ("erfolg", "Thank you for your message! It has reached us, and we will get back to you as soon as possible."),
            ("fehler", "Your message could not be sent just now. Your entries are still here; please try again in a few minutes."),
            ("mailBetreff", "New message via the contact form"),
        ],
        "fr" => &[
            ("name", "Nom"),
            ("email", "Adresse e-mail"),
            ("betreff", "Objet"),
            ("nachricht", "Message"),
            ("senden", "Envoyer le message"),
            ("datenschutz", "Nous utilisons tes données uniquement pour répondre à ta demande. Ton message est chiffré dès son arrivée sur le serveur de ce site et n’y est conservé que jusqu’à ce que nous le récupérions. Nous le supprimons une fois ta demande traitée, sauf obligation de conservation."),
            ("erfolg", "Merci pour ton message ! Il nous est bien parvenu et nous te répondrons dès que possible."),
            ("fehler", "Ton message n’a pas pu être envoyé pour le moment. Tes saisies sont conservées ; réessaie dans quelques minutes."),
            ("mailBetreff", "Nouveau message via le formulaire de contact"),
        ],
        "es" => &[
            ("name", "Nombre"),
            ("email", "Correo electrónico"),
            ("betreff", "Asunto"),
            ("nachricht", "Mensaje"),
            ("senden", "Enviar mensaje"),
            ("datenschutz", "Solo usamos tus datos para responder a tu consulta. Tu mensaje se cifra en cuanto llega al servidor de este sitio y solo se guarda allí hasta que lo recogemos. Lo borramos cuando la consulta está resuelta, salvo obligación de conservarlo."),
            ("erfolg", "¡Gracias por tu mensaje! Nos ha llegado y te responderemos lo antes posible."),
            ("fehler", "Tu mensaje no se ha podido enviar en este momento. Tus datos siguen aquí; vuelve a intentarlo en unos minutos."),
            ("mailBetreff", "Nuevo mensaje a través del formulario de contacto"),
        ],
        _ => &[
            ("name", "Name"),
            ("email", "E-Mail-Adresse"),
            ("betreff", "Betreff"),
            ("nachricht", "Nachricht"),
            ("senden", "Nachricht senden"),
            ("datenschutz", "Deine Angaben verwenden wir nur, um deine Anfrage zu beantworten. Die Nachricht wird schon auf dem Server dieser Website verschlüsselt und dort nur aufbewahrt, bis wir sie abholen. Wir löschen sie, wenn deine Anfrage erledigt ist und keine Pflicht besteht, sie aufzubewahren."),
            ("erfolg", "Danke für deine Nachricht! Sie ist bei uns angekommen. Wir melden uns so bald wie möglich."),
            ("fehler", "Deine Nachricht konnte gerade nicht gesendet werden. Deine Eingaben sind noch da; bitte versuche es in ein paar Minuten noch einmal."),
            ("mailBetreff", "Neue Nachricht über das Kontaktformular"),
        ],
    };
    t.iter().find(|(k, _)| *k == feld).map(|(_, v)| *v).unwrap_or("")
}

/// Feste Wörter des Formulars.
pub struct Woerter {
    pub pflicht: &'static str,
    pub pflicht_hinweis: &'static str,
    pub datenschutz_link: &'static str,
    pub falle: &'static str,
    pub fehler_titel: &'static str,
    pub email_fehlt: &'static str,
    pub email_format: &'static str,
    pub nachricht_fehlt: &'static str,
    /// `{n}`: Höchstzahl der Zeichen.
    pub zu_lang: &'static str,
    pub zeilenumbruch: &'static str,
    pub zeichen: &'static str,
    pub abgelaufen: &'static str,
    pub zu_schnell: &'static str,
    pub herkunft: &'static str,
    pub gebremst: &'static str,
    pub nicht_angenommen: &'static str,
    pub nicht_verfuegbar: &'static str,
    pub weitere: &'static str,
    pub zeichen_zaehler: &'static str,
    /// Mit Briefkasten: während die Rechenaufgabe noch läuft, beim Senden, ohne Netz.
    pub vorbereiten: &'static str,
    pub wird_gesendet: &'static str,
    pub netz: &'static str,
    /// Ohne Skript statt des Formulars; dazu, wenn es eins gibt, der Link zum Impressum.
    pub ohne_skript: &'static str,
    pub impressum_wege: &'static str,
}

const DE: Woerter = Woerter {
    pflicht: "Pflichtfeld",
    pflicht_hinweis: "Felder mit * sind Pflicht.",
    datenschutz_link: "Mehr dazu in der Datenschutzerklärung.",
    falle: "Dieses Feld bitte leer lassen",
    fehler_titel: "Bitte prüfe deine Angaben:",
    email_fehlt: "Bitte gib deine E-Mail-Adresse an, damit wir antworten können.",
    email_format: "Bitte gib eine gültige E-Mail-Adresse an, zum Beispiel name@example.org.",
    nachricht_fehlt: "Bitte schreib uns eine Nachricht.",
    zu_lang: "Bitte kürze den Text auf höchstens {n} Zeichen.",
    zeilenumbruch: "Bitte ohne Zeilenumbrüche.",
    zeichen: "Dieses Feld enthält Zeichen, die nicht erlaubt sind.",
    abgelaufen: "Das Formular war zu lange geöffnet oder ist nicht mehr gültig. Deine Eingaben sind noch da; bitte sende es noch einmal.",
    zu_schnell: "Das ging sehr schnell. Bitte prüfe deine Angaben und sende das Formular noch einmal.",
    herkunft: "Die Anfrage kam nicht von dieser Website. Bitte sende das Formular direkt von dieser Seite.",
    gebremst: "Gerade kommen zu viele Nachrichten an. Bitte versuche es in einigen Minuten noch einmal.",
    nicht_angenommen: "Die Nachricht konnte nicht angenommen werden. Bitte sende sie noch einmal.",
    nicht_verfuegbar: "Das Kontaktformular ist gerade nicht erreichbar.",
    weitere: "Weitere Nachricht schreiben",
    zeichen_zaehler: "höchstens {n} Zeichen",    vorbereiten: "Die Nachricht wird vorbereitet …",
    wird_gesendet: "Die Nachricht wird gesendet …",
    netz: "Die Nachricht ließ sich nicht senden. Prüfe die Verbindung und versuche es noch einmal; deine Eingaben sind noch da.",
    ohne_skript: "Für das Formular braucht es JavaScript.",
    impressum_wege: "Andere Wege zu uns stehen im Impressum.",
};

const EN: Woerter = Woerter {
    pflicht: "required",
    pflicht_hinweis: "Fields marked * are required.",
    datenschutz_link: "More in the privacy policy.",
    falle: "Please leave this field empty",
    fehler_titel: "Please check your details:",
    email_fehlt: "Please enter your email address so that we can reply.",
    email_format: "Please enter a valid email address, for example name@example.org.",
    nachricht_fehlt: "Please write us a message.",
    zu_lang: "Please shorten the text to at most {n} characters.",
    zeilenumbruch: "Please do not use line breaks.",
    zeichen: "This field contains characters that are not allowed.",
    abgelaufen: "The form was open for too long or is no longer valid. Your entries are still here; please send it again.",
    zu_schnell: "That was very fast. Please check your details and send the form again.",
    herkunft: "The request did not come from this website. Please send the form directly from this page.",
    gebremst: "Too many messages are arriving right now. Please try again in a few minutes.",
    nicht_angenommen: "The message could not be accepted. Please send it again.",
    nicht_verfuegbar: "The contact form is not available at the moment.",
    weitere: "Write another message",
    zeichen_zaehler: "at most {n} characters",    vorbereiten: "Preparing your message …",
    wird_gesendet: "Sending your message …",
    netz: "The message could not be sent. Please check your connection and try again; your entries are still here.",
    ohne_skript: "The form needs JavaScript.",
    impressum_wege: "Other ways to reach us are in the legal notice.",
};

const FR: Woerter = Woerter {
    pflicht: "obligatoire",
    pflicht_hinweis: "Les champs marqués * sont obligatoires.",
    datenschutz_link: "Plus d’informations dans la politique de confidentialité.",
    falle: "Merci de laisser ce champ vide",
    fehler_titel: "Merci de vérifier tes informations :",
    email_fehlt: "Indique ton adresse e-mail pour que nous puissions te répondre.",
    email_format: "Indique une adresse e-mail valide, par exemple nom@example.org.",
    nachricht_fehlt: "Écris-nous un message.",
    zu_lang: "Raccourcis le texte à {n} caractères au maximum.",
    zeilenumbruch: "Merci de ne pas utiliser de saut de ligne.",
    zeichen: "Ce champ contient des caractères non autorisés.",
    abgelaufen: "Le formulaire est resté ouvert trop longtemps ou n’est plus valable. Tes saisies sont conservées ; envoie-le à nouveau.",
    zu_schnell: "C’était très rapide. Vérifie tes informations et envoie le formulaire à nouveau.",
    herkunft: "La demande ne vient pas de ce site. Envoie le formulaire directement depuis cette page.",
    gebremst: "Trop de messages arrivent en ce moment. Réessaie dans quelques minutes.",
    nicht_angenommen: "Le message n’a pas pu être accepté. Envoie-le à nouveau.",
    nicht_verfuegbar: "Le formulaire de contact n’est pas disponible pour le moment.",
    weitere: "Écrire un autre message",
    zeichen_zaehler: "{n} caractères au maximum",    vorbereiten: "Préparation du message …",
    wird_gesendet: "Envoi du message …",
    netz: "Le message n’a pas pu être envoyé. Vérifie ta connexion et réessaie ; tes saisies sont conservées.",
    ohne_skript: "Le formulaire a besoin de JavaScript.",
    impressum_wege: "Les autres moyens de nous joindre figurent dans les mentions légales.",
};

const ES: Woerter = Woerter {
    pflicht: "obligatorio",
    pflicht_hinweis: "Los campos marcados con * son obligatorios.",
    datenschutz_link: "Más información en la política de privacidad.",
    falle: "Deja este campo vacío",
    fehler_titel: "Revisa tus datos:",
    email_fehlt: "Indica tu correo electrónico para que podamos responderte.",
    email_format: "Indica un correo electrónico válido, por ejemplo nombre@example.org.",
    nachricht_fehlt: "Escríbenos un mensaje.",
    zu_lang: "Acorta el texto a {n} caracteres como máximo.",
    zeilenumbruch: "Sin saltos de línea, por favor.",
    zeichen: "Este campo contiene caracteres no permitidos.",
    abgelaufen: "El formulario estuvo abierto demasiado tiempo o ya no es válido. Tus datos siguen aquí; envíalo de nuevo.",
    zu_schnell: "Ha sido muy rápido. Revisa tus datos y envía el formulario de nuevo.",
    herkunft: "La solicitud no procede de este sitio. Envía el formulario directamente desde esta página.",
    gebremst: "Ahora mismo llegan demasiados mensajes. Vuelve a intentarlo en unos minutos.",
    nicht_angenommen: "No se ha podido aceptar el mensaje. Envíalo de nuevo.",
    nicht_verfuegbar: "El formulario de contacto no está disponible en este momento.",
    weitere: "Escribir otro mensaje",
    zeichen_zaehler: "{n} caracteres como máximo",    vorbereiten: "Preparando el mensaje …",
    wird_gesendet: "Enviando el mensaje …",
    netz: "No se ha podido enviar el mensaje. Comprueba la conexión y vuelve a intentarlo; tus datos siguen aquí.",
    ohne_skript: "El formulario necesita JavaScript.",
    impressum_wege: "Otras formas de contactarnos figuran en el aviso legal.",
};

pub fn woerter(sprache: &str) -> &'static Woerter {
    match sprache {
        "en" => &EN,
        "fr" => &FR,
        "es" => &ES,
        _ => &DE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alle_texte_in_allen_sprachen() {
        for l in ["de", "en", "fr", "es"] {
            for f in ["name", "email", "betreff", "nachricht", "senden", "datenschutz", "erfolg", "fehler", "mailBetreff"] {
                let t = standard(l, f);
                assert!(!t.is_empty() && !t.contains('\n'), "{l}.{f}");
            }
            assert!(woerter(l).zu_lang.contains("{n}"));
        }
        assert_eq!(standard("xx", "name"), "Name");
    }
}
