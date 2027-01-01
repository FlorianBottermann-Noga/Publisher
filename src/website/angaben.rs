//! Website › Angaben (docs/VEREINFACHUNG.md › Etappe 4a, V8/E35): die Pflichtangaben (Name,
//! Anschrift, E-Mail, auf Wunsch Telefon) und aus ihnen Impressum und Datenschutzerklärung als
//! Vorlage.
//!
//! Eine Rechtsseite ist nach dem Anlegen ein gewöhnlicher Text: Wer die Angaben später ändert,
//! ändert die Seite selbst oder legt sie neu an. Die Datenschutzerklärung beschreibt, was Publisher
//! technisch tut: keine Cookies, kein Tracking, nichts von fremden Servern, Einbettungen erst nach
//! einem Klick, der verschlüsselte Briefkasten (docs/SICHERHEIT.md › 7), die Protokolle des Hosters.
//! Den Hinweis, sie zu prüfen, zeigt die Werkstatt; auf der Website steht er nicht.

use crate::befehle::{arg, arg_opt, Kontext};
use crate::fehler::{Ergebnis, Fehler};
use serde_json::{json, Value};
use sqlx::SqliteConnection;

pub const NAME_MAX: usize = 120;
pub const ANSCHRIFT_MAX: usize = 300;
pub const ANSCHRIFT_ZEILEN: usize = 5;
pub const TELEFON_MAX: usize = 40;

/// Die Pflichtangaben der Website.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Angaben {
    pub name: String,
    /// Zeilen mit `\n` getrennt.
    pub anschrift: String,
    pub email: String,
    pub telefon: String,
}

impl Angaben {
    /// Die Form für die Oberfläche (`website_lesen`, `website_angaben_setzen`).
    pub fn json(&self) -> Value {
        json!({ "name": self.name, "anschrift": self.anschrift, "email": self.email, "telefon": self.telefon })
    }

    /// Was einer Rechtsseite noch fehlt (Name, Anschrift, E-Mail), als Felder.
    fn fehlend(&self) -> Vec<&'static str> {
        [("name", &self.name), ("anschrift", &self.anschrift), ("email", &self.email)].into_iter().filter(|(_, w)| w.trim().is_empty()).map(|(f, _)| f).collect()
    }
}

pub async fn laden(c: &mut SqliteConnection) -> Ergebnis<Angaben> {
    let (name, anschrift, email, telefon): (String, String, String, String) =
        sqlx::query_as("SELECT angaben_name, angaben_anschrift, angaben_email, angaben_telefon FROM website WHERE id = 1").fetch_one(&mut *c).await?;
    Ok(Angaben { name, anschrift, email, telefon })
}

fn feldfehler(text: impl Into<String>, feld: &str) -> Fehler { Fehler::ungueltig(text).mit_details(json!({ "feld": feld })) }

/// Eine Zeile ohne Steuer- und unsichtbare Zeichen, mit Höchstlänge.
fn zeile(roh: &str, max: usize, feld: &str) -> Ergebnis<String> {
    let s = crate::inhalte::eingabe::name_bereinigen(roh);
    if s.chars().count() > max { return Err(feldfehler(format!("Dieser Eintrag ist zu lang (höchstens {max} Zeichen)."), feld)); }
    Ok(s)
}

/// Die Anschrift: bis zu fünf Zeilen, leere fallen weg.
fn anschrift(roh: &str) -> Ergebnis<String> {
    let zeilen: Vec<String> = roh.lines().map(crate::inhalte::eingabe::name_bereinigen).filter(|z| !z.is_empty()).collect();
    if zeilen.len() > ANSCHRIFT_ZEILEN { return Err(feldfehler(format!("Die Anschrift hat höchstens {ANSCHRIFT_ZEILEN} Zeilen."), "anschrift")); }
    let s = zeilen.join("\n");
    if s.chars().count() > ANSCHRIFT_MAX { return Err(feldfehler(format!("Die Anschrift ist zu lang (höchstens {ANSCHRIFT_MAX} Zeichen)."), "anschrift")); }
    Ok(s)
}

/// Eine Telefonnummer aus Ziffern, Leerzeichen und `+ - / ( ) .`.
fn telefon(roh: &str) -> Ergebnis<String> {
    let s = zeile(roh, TELEFON_MAX, "telefon")?;
    if !s.chars().all(|c| c.is_ascii_digit() || " +-/().".contains(c)) || (!s.is_empty() && !s.chars().any(|c| c.is_ascii_digit())) {
        return Err(feldfehler("Bitte gib die Telefonnummer mit Ziffern an, z. B. +49 30 1234567.", "telefon"));
    }
    Ok(s)
}

/// `website_angaben_setzen {name?, anschrift?, email?, telefon?}` → die Angaben. Leer löscht einen
/// Eintrag. Erst wird alles geprüft, dann geschrieben.
pub(super) async fn setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let mut tx = crate::db::schreiben(&k.z.db).await?;
    let mut x = laden(&mut tx).await?;
    if let Some(n) = arg_opt::<String>(a, "name")? { x.name = zeile(&n, NAME_MAX, "name")?; }
    if let Some(n) = arg_opt::<String>(a, "anschrift")? { x.anschrift = anschrift(&n)?; }
    if let Some(n) = arg_opt::<String>(a, "email")? {
        x.email = if n.trim().is_empty() { String::new() } else {
            super::kontaktformular::email(&n).ok_or_else(|| feldfehler("Bitte gib eine gültige E-Mail-Adresse an, z. B. alex@example.org.", "email"))?
        };
    }
    if let Some(n) = arg_opt::<String>(a, "telefon")? { x.telefon = telefon(&n)?; }
    sqlx::query("UPDATE website SET angaben_name = $1, angaben_anschrift = $2, angaben_email = $3, angaben_telefon = $4, geaendert = (SELECT jetzt FROM uhr) WHERE id = 1")
        .bind(&x.name)
        .bind(&x.anschrift)
        .bind(&x.email)
        .bind(&x.telefon)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(x.json())
}

/// `website_rechtsseite_anlegen {art: "impressum"|"datenschutz"|"nutzungsbedingungen"}` → `{id, titel,
/// slug}`: legt die Seite aus der Vorlage in der Sprache der Website an, mit den Angaben gefüllt, und
/// macht sie zum Impressum oder zur Datenschutzerklärung der Website. Ohne Name, Anschrift und E-Mail
/// 422 `ungueltig` mit `details {feld: "angaben", fehlend}`. Steht dort schon eine Seite mit
/// Platzhalter ([`platzhalter`]), füllt die Vorlage diese. Nutzungsbedingungen hängen ganz von der
/// Website ab: Für sie gibt es nur die Seite mit Platzhalter, auch ohne Angaben.
pub(super) async fn rechtsseite_anlegen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let art: String = arg(a, "art")?;
    if !RECHTSSEITEN.contains(&art.as_str()) { return Err(feldfehler("Unbekannte Art der Seite.", "art")); }
    let mut tx = crate::db::schreiben(&k.z.db).await?;
    let x = laden(&mut tx).await?;
    let fehlend = x.fehlend();
    if art != "nutzungsbedingungen" && !fehlend.is_empty() {
        return Err(Fehler::ungueltig("Bitte trag zuerst Name, Anschrift und E-Mail in die Pflichtangaben ein.").mit_details(json!({ "feld": "angaben", "fehlend": fehlend })));
    }
    let sprache: String = sqlx::query_scalar("SELECT sprache FROM website WHERE id = 1").fetch_one(&mut *tx).await?;
    let v = match art.as_str() {
        "impressum" => impressum(&sprache, &x),
        "datenschutz" => datenschutz(&sprache, &x),
        _ => mit_platzhalter(&sprache, &art),
    };
    let r = super::rahmen::laden(&mut tx).await?;
    let bisher = match art.as_str() { "impressum" => &r.impressum, "datenschutz" => &r.datenschutz, _ => &r.nutzungsbedingungen }.as_ref().and_then(|x| x.seite);
    let offen = super::aufbau::seiten(&mut tx).await?.into_iter().find(|s| Some(s.id) == bisher && s.platzhalter);
    let id = match offen {
        Some(s) => {
            crate::inhalte::texte::inhalt_ersetzen(&mut tx, s.id, v.beschreibung, v.bloecke).await?;
            s.id
        }
        None => {
            let id = crate::inhalte::texte::seite_anlegen(&mut tx, v.titel, v.beschreibung, v.bloecke, v.slug, false).await?;
            festlegen(&mut tx, &art, id).await?;
            id
        }
    };
    let slug: String = sqlx::query_scalar("SELECT slug FROM texte WHERE id = $1").bind(id).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(json!({ "id": id, "titel": v.titel, "slug": format!("/{slug}") }))
}

/// Macht die Seite `id` zum Impressum, zur Datenschutzerklärung oder zu den Nutzungsbedingungen der
/// Website.
async fn festlegen(c: &mut SqliteConnection, art: &str, id: uuid::Uuid) -> Ergebnis<()> {
    sqlx::query("UPDATE website SET rahmen = json_set(rahmen, '$.' || $1, json_object('seite', $2)), geaendert = (SELECT jetzt FROM uhr) WHERE id = 1")
        .bind(art)
        .bind(id.to_string())
        .execute(&mut *c)
        .await?;
    Ok(())
}

/// Die Rechtsseite `art` mit Platzhalter (mit den ersten Seiten der Website,
/// `website::standardseiten_anlegen`), nur als Entwurf: Auf die Website kommt sie erst, wenn jemand
/// veröffentlicht. Liefert ihren Titel.
pub(super) async fn platzhalter_anlegen(tx: &mut crate::db::Tx<'_>, sprache: &str, art: &str) -> Ergebnis<String> {
    let v = mit_platzhalter(sprache, art);
    let id = crate::inhalte::texte::seite_entwerfen(tx, v.titel, v.beschreibung, v.bloecke, v.slug).await?;
    festlegen(tx, art, id).await?;
    Ok(v.titel.to_string())
}

// ------------------------------------------------------------ Vorlagen

/// Die Seiten mit rechtlichen Angaben, wie Kopf und Fuß sie nennen.
pub const RECHTSSEITEN: [&str; 3] = ["impressum", "datenschutz", "nutzungsbedingungen"];

/// Der Satz einer Seite, deren Angaben noch fehlen, je Sprache: Impressum, Datenschutzerklärung,
/// Nutzungsbedingungen. Solange er dort steht, gilt die Seite als unfertig (`aufbau::SeiteKurz`).
const PLATZHALTER: [(&str, [&str; 3]); 4] = [
    ("de", [
        "Diese Angaben sind noch redaktionell einzufügen, passend zu dieser Website: Name und Anschrift des Anbieters, E-Mail-Adresse und weitere Pflichtangaben.",
        "Diese Angaben sind noch redaktionell einzufügen, passend zu dieser Website: wer verantwortlich ist, welche Daten die Website verarbeitet, wofür und wie lange, und welche Rechte Besucher haben.",
        "Diese Angaben sind noch redaktionell einzufügen, passend zu dieser Website: was für die Nutzung der Inhalte, das Urheberrecht, Links und die Haftung gilt.",
    ]),
    ("en", [
        "This information still has to be added by the editors, specific to this website: the provider’s name and postal address, email address and other legal details.",
        "This information still has to be added by the editors, specific to this website: who is responsible, which data the website processes, why and for how long, and which rights visitors have.",
        "This information still has to be added by the editors, specific to this website: what applies to the use of its content, copyright, links and liability.",
    ]),
    ("fr", [
        "Ces informations restent à compléter par la rédaction, selon ce site : nom et adresse postale de l’éditeur, adresse e-mail et autres mentions obligatoires.",
        "Ces informations restent à compléter par la rédaction, selon ce site : qui est responsable, quelles données le site traite, pourquoi et pendant combien de temps, et quels sont les droits des visiteurs.",
        "Ces informations restent à compléter par la rédaction, selon ce site : ce qui s’applique à l’utilisation des contenus, aux droits d’auteur, aux liens et à la responsabilité.",
    ]),
    ("es", [
        "La redacción aún debe completar estos datos, según este sitio web: nombre y dirección postal del titular, correo electrónico y otros datos obligatorios.",
        "La redacción aún debe completar estos datos, según este sitio web: quién es responsable, qué datos trata el sitio, para qué y durante cuánto tiempo, y qué derechos tienen los visitantes.",
        "La redacción aún debe completar estos datos, según este sitio web: qué se aplica al uso de los contenidos, a los derechos de autor, a los enlaces y a la responsabilidad.",
    ]),
];

/// Alle Sätze, die eine unfertige Rechtsseite kennzeichnen.
pub(super) fn platzhalter() -> Vec<&'static str> { PLATZHALTER.iter().flat_map(|(_, s)| s.iter().copied()).collect() }

/// Eine Rechtsseite, in der nur steht, was noch einzufügen ist.
fn mit_platzhalter(sprache: &str, art: &str) -> Rechtsseite {
    let saetze = PLATZHALTER.iter().find(|(l, _)| *l == sprache).unwrap_or(&PLATZHALTER[0]).1;
    let leer = Angaben::default();
    let (v, satz) = match art {
        "impressum" => (impressum(sprache, &leer), saetze[0]),
        "datenschutz" => (datenschutz(sprache, &leer), saetze[1]),
        _ => {
            let (titel, slug, beschreibung) = match sprache {
                "en" => ("Terms of use", "terms-of-use", "What applies to using this website."),
                "fr" => ("Conditions d’utilisation", "conditions-utilisation", "Ce qui s’applique à l’utilisation de ce site."),
                "es" => ("Condiciones de uso", "condiciones-de-uso", "Qué se aplica al uso de este sitio web."),
                _ => ("Nutzungsbedingungen", "nutzungsbedingungen", "Was für die Nutzung dieser Website gilt."),
            };
            (Rechtsseite { titel, slug, beschreibung, bloecke: Value::Null }, saetze[2])
        }
    };
    Rechtsseite { bloecke: json!([p("platzhalter", satz)]), ..v }
}

struct Rechtsseite {
    titel: &'static str,
    slug: &'static str,
    beschreibung: &'static str,
    bloecke: Value,
}

fn h2(id: &str, text: &str) -> Value { json!({ "id": id, "art": "ueberschrift", "text": text, "daten": { "ebene": 2 } }) }
fn p(id: &str, text: &str) -> Value { json!({ "id": id, "art": "absatz", "text": text }) }

/// Name und Anschrift untereinander.
fn anbieter(x: &Angaben) -> String { format!("{}\n{}", x.name.trim(), x.anschrift.trim()) }

/// E-Mail und, wenn angegeben, Telefon untereinander.
fn erreichbar(x: &Angaben, email: &str, telefon: &str) -> String {
    let mut s = format!("{email}: {}", x.email);
    if !x.telefon.trim().is_empty() { s.push_str(&format!("\n{telefon}: {}", x.telefon.trim())); }
    s
}

fn impressum(sprache: &str, x: &Angaben) -> Rechtsseite {
    let wer = anbieter(x);
    match sprache {
        "en" => Rechtsseite { titel: "Legal notice", slug: "legal-notice", beschreibung: "Who provides this website.", bloecke: json!([
            h2("anbieter", "Provider"), p("anbieter-text", &wer),
            h2("kontakt", "Contact"), p("kontakt-text", &erreichbar(x, "Email", "Phone")),
            h2("verantwortlich", "Responsible for the content"), p("verantwortlich-text", &wer),
        ]) },
        "fr" => Rechtsseite { titel: "Mentions légales", slug: "mentions-legales", beschreibung: "Qui édite ce site.", bloecke: json!([
            h2("anbieter", "Éditeur du site"), p("anbieter-text", &wer),
            h2("kontakt", "Contact"), p("kontakt-text", &erreichbar(x, "E-mail", "Téléphone")),
            h2("verantwortlich", "Directeur de la publication"), p("verantwortlich-text", x.name.trim()),
            h2("hoster", "Hébergement"), p("hoster-text", "Ce site est hébergé par : [nom, adresse et téléphone de l’hébergeur]."),
        ]) },
        "es" => Rechtsseite { titel: "Aviso legal", slug: "aviso-legal", beschreibung: "Quién ofrece este sitio web.", bloecke: json!([
            h2("anbieter", "Titular del sitio web"), p("anbieter-text", &wer),
            h2("kontakt", "Contacto"), p("kontakt-text", &erreichbar(x, "Correo electrónico", "Teléfono")),
            h2("verantwortlich", "Responsable del contenido"), p("verantwortlich-text", &wer),
        ]) },
        _ => Rechtsseite { titel: "Impressum", slug: "impressum", beschreibung: "Wer diese Website anbietet.", bloecke: json!([
            h2("anbieter", "Angaben gemäß § 5 DDG"), p("anbieter-text", &wer),
            h2("kontakt", "Kontakt"), p("kontakt-text", &erreichbar(x, "E-Mail", "Telefon")),
            h2("verantwortlich", "Verantwortlich für den Inhalt nach § 18 Abs. 2 MStV"), p("verantwortlich-text", &wer),
        ]) },
    }
}

/// Die Abschnitte der Datenschutzerklärung: Überschrift und Text, `{wer}` und `{email}` werden
/// ersetzt.
type Abschnitte = [(&'static str, &'static str, &'static str); 7];

const DATENSCHUTZ_DE: Abschnitte = [
    ("verantwortlich", "Verantwortlich", "Verantwortlich für die Verarbeitung personenbezogener Daten auf dieser Website ist:\n{wer}\nE-Mail: {email}"),
    ("kurz", "Das Wichtigste in Kürze", "Diese Website setzt keine Cookies, nutzt keine Analyse- oder Werbedienste und lädt keine Schriften, Skripte oder anderen Inhalte von fremden Servern. Ihre Schriften liegen auf demselben Server wie die Website selbst. Die Verbindung ist mit HTTPS verschlüsselt."),
    ("aufruf", "Aufruf der Website", "Die Website liegt auf dem Server eines Hosters. Wenn du sie aufrufst, verarbeitet der Server die dafür technisch nötigen Daten: deine IP-Adresse, Datum und Uhrzeit, die aufgerufene Adresse, die Seite, von der du kommst, und die Angaben deines Browsers. So werden die Seiten ausgeliefert und der Betrieb vor Missbrauch geschützt. Wie lange diese Protokolle aufbewahrt werden, legt der Hoster fest. Rechtsgrundlage ist Art. 6 Abs. 1 lit. f DSGVO; das berechtigte Interesse ist eine sichere, funktionierende Website."),
    ("kontaktformular", "Kontaktformular", "Schreibst du über das Kontaktformular, gehen Name, E-Mail-Adresse, Betreff und Nachricht an den Server dieser Website. Er verschlüsselt sie sofort, sodass nur ich sie lesen kann, und bewahrt sie auf, bis ich sie abhole; danach sind sie dort gelöscht. Ich nutze die Angaben nur, um deine Anfrage zu beantworten. Rechtsgrundlage ist Art. 6 Abs. 1 lit. f DSGVO, bei Anfragen zu einem Vertrag lit. b. Gegen Missbrauch zählt der Server die Nachrichten je Absender: Dazu macht er deine IP-Adresse gekürzt und mit einem täglich neuen Schlüssel unkenntlich; nach einem Tag lässt sich dieser Wert keiner Adresse mehr zuordnen. Es gibt kein CAPTCHA und keinen fremden Dienst."),
    ("einbettungen", "Eingebettete Inhalte", "Manche Seiten zeigen Videos oder andere Inhalte fremder Anbieter. Sie werden erst geladen, wenn du auf sie klickst. Erst dann verbindet sich dein Browser mit dem Anbieter, der dabei unter anderem deine IP-Adresse erfährt; was er damit tut, steht in seiner Datenschutzerklärung. Rechtsgrundlage ist deine Einwilligung durch den Klick (Art. 6 Abs. 1 lit. a DSGVO)."),
    ("geschuetzt", "Geschützte Texte", "Manche Texte sind mit einem Passwort geschützt. Dein Browser entschlüsselt sie selbst; das Passwort wird weder gesendet noch gespeichert. Damit du es nicht bei jedem Aufruf neu eingeben musst, merkt sich dein Browser den daraus gewonnenen Schlüssel, bis du den Tab schließt."),
    ("rechte", "Deine Rechte", "Du kannst Auskunft über deine Daten verlangen, ihre Berichtigung, Löschung oder eingeschränkte Verarbeitung, und du kannst sie in einem gängigen Format erhalten. Einer Verarbeitung nach Art. 6 Abs. 1 lit. f DSGVO kannst du widersprechen, eine Einwilligung jederzeit für die Zukunft widerrufen. Schreib dazu an {email}. Außerdem kannst du dich bei einer Aufsichtsbehörde für den Datenschutz beschweren."),
];

const DATENSCHUTZ_EN: Abschnitte = [
    ("verantwortlich", "Controller", "The controller responsible for processing personal data on this website is:\n{wer}\nEmail: {email}"),
    ("kurz", "In brief", "This website sets no cookies, uses no analytics or advertising services and loads no fonts, scripts or other content from third-party servers. Its fonts are stored on the same server as the website itself. The connection is encrypted with HTTPS."),
    ("aufruf", "Visiting the website", "This website is stored on a hosting provider’s server. When you visit it, the server processes the data that is technically necessary: your IP address, date and time, the address requested, the page you came from and information about your browser. This is how the pages are delivered and how operation is protected against misuse. The hosting provider decides how long these logs are kept. The legal basis is Art. 6(1)(f) GDPR; the legitimate interest is a secure, working website."),
    ("kontaktformular", "Contact form", "If you write via the contact form, your name, email address, subject and message are sent to this website’s server. It encrypts them immediately so that only I can read them, and keeps them until I collect them; after that they are deleted there. I use the information only to answer your enquiry. The legal basis is Art. 6(1)(f) GDPR, or Art. 6(1)(b) GDPR for enquiries about a contract. To prevent misuse, the server counts messages per sender: it shortens your IP address and makes it unrecognisable with a key that changes daily; after one day this value can no longer be linked to any address. There is no CAPTCHA and no third-party service."),
    ("einbettungen", "Embedded content", "Some pages show videos or other content from third-party providers. They are loaded only when you click on them. Only then does your browser connect to the provider, which learns your IP address among other things; what it does with it is set out in its privacy policy. The legal basis is the consent you give by clicking (Art. 6(1)(a) GDPR)."),
    ("geschuetzt", "Protected texts", "Some texts are protected with a password. Your browser decrypts them itself; the password is neither sent nor stored. So that you do not have to enter it again on every visit, your browser remembers the key derived from it until you close the tab."),
    ("rechte", "Your rights", "You can request access to your data, its rectification, erasure or restricted processing, and you can receive it in a common format. You can object to processing based on Art. 6(1)(f) GDPR and withdraw consent at any time with effect for the future. To do so, write to {email}. You also have the right to lodge a complaint with a data protection supervisory authority."),
];

const DATENSCHUTZ_FR: Abschnitte = [
    ("verantwortlich", "Responsable du traitement", "Le responsable du traitement des données personnelles sur ce site est :\n{wer}\nE-mail : {email}"),
    ("kurz", "L’essentiel", "Ce site ne dépose aucun cookie, n’utilise aucun service de mesure d’audience ni de publicité et ne charge aucune police, aucun script ni aucun autre contenu depuis des serveurs tiers. Ses polices se trouvent sur le même serveur que le site lui-même. La connexion est chiffrée par HTTPS."),
    ("aufruf", "Consultation du site", "Ce site est stocké sur le serveur d’un hébergeur. Lorsque tu le consultes, le serveur traite les données techniquement nécessaires : ton adresse IP, la date et l’heure, l’adresse demandée, la page d’où tu viens et les informations de ton navigateur. C’est ainsi que les pages sont délivrées et que le fonctionnement est protégé contre les abus. L’hébergeur fixe la durée de conservation de ces journaux. La base juridique est l’article 6, paragraphe 1, point f) du RGPD ; l’intérêt légitime est un site sûr et qui fonctionne."),
    ("kontaktformular", "Formulaire de contact", "Si tu écris via le formulaire de contact, ton nom, ton adresse e-mail, l’objet et le message sont envoyés au serveur de ce site. Il les chiffre aussitôt, de sorte que je sois la seule personne à pouvoir les lire, et les conserve jusqu’à ce que je les récupère ; ils y sont ensuite supprimés. J’utilise ces informations uniquement pour répondre à ta demande. La base juridique est l’article 6, paragraphe 1, point f) du RGPD, ou le point b) pour les demandes relatives à un contrat. Pour éviter les abus, le serveur compte les messages par expéditeur : il raccourcit ton adresse IP et la rend méconnaissable avec une clé qui change chaque jour ; au bout d’un jour, cette valeur ne peut plus être rattachée à aucune adresse. Il n’y a ni CAPTCHA ni service tiers."),
    ("einbettungen", "Contenus intégrés", "Certaines pages affichent des vidéos ou d’autres contenus de fournisseurs tiers. Ils ne sont chargés que lorsque tu cliques dessus. Ce n’est qu’alors que ton navigateur se connecte au fournisseur, qui apprend notamment ton adresse IP ; ce qu’il en fait figure dans sa politique de confidentialité. La base juridique est ton consentement donné par le clic (article 6, paragraphe 1, point a) du RGPD)."),
    ("geschuetzt", "Textes protégés", "Certains textes sont protégés par un mot de passe. Ton navigateur les déchiffre lui-même ; le mot de passe n’est ni envoyé ni enregistré. Pour que tu n’aies pas à le saisir à chaque visite, ton navigateur garde la clé qui en est dérivée jusqu’à la fermeture de l’onglet."),
    ("rechte", "Tes droits", "Tu peux demander l’accès à tes données, leur rectification, leur effacement ou la limitation de leur traitement, et les recevoir dans un format courant. Tu peux t’opposer à un traitement fondé sur l’article 6, paragraphe 1, point f) du RGPD et retirer à tout moment ton consentement pour l’avenir. Pour cela, écris à {email}. Tu peux aussi introduire une réclamation auprès d’une autorité de contrôle, en France la CNIL."),
];

const DATENSCHUTZ_ES: Abschnitte = [
    ("verantwortlich", "Responsable del tratamiento", "El responsable del tratamiento de los datos personales en este sitio web es:\n{wer}\nCorreo electrónico: {email}"),
    ("kurz", "Lo esencial", "Este sitio web no instala cookies, no utiliza servicios de analítica ni de publicidad y no carga fuentes, scripts ni otros contenidos desde servidores de terceros. Sus fuentes están en el mismo servidor que el propio sitio. La conexión está cifrada con HTTPS."),
    ("aufruf", "Visita del sitio web", "Este sitio web está alojado en el servidor de un proveedor de alojamiento. Cuando lo visitas, el servidor trata los datos técnicamente necesarios: tu dirección IP, la fecha y la hora, la dirección solicitada, la página de la que vienes y los datos de tu navegador. Así se sirven las páginas y se protege el funcionamiento frente a abusos. El proveedor de alojamiento decide cuánto tiempo conserva estos registros. La base jurídica es el art. 6.1.f) del RGPD; el interés legítimo es un sitio web seguro y que funcione."),
    ("kontaktformular", "Formulario de contacto", "Si escribes a través del formulario de contacto, tu nombre, tu correo electrónico, el asunto y el mensaje se envían al servidor de este sitio web. Este los cifra de inmediato, de modo que solo yo pueda leerlos, y los guarda hasta que los recojo; después se eliminan allí. Utilizo estos datos solo para responder a tu consulta. La base jurídica es el art. 6.1.f) del RGPD o, en consultas sobre un contrato, el art. 6.1.b). Para evitar abusos, el servidor cuenta los mensajes por remitente: acorta tu dirección IP y la hace irreconocible con una clave que cambia cada día; pasado un día, ese valor ya no puede vincularse a ninguna dirección. No hay CAPTCHA ni servicios de terceros."),
    ("einbettungen", "Contenidos integrados", "Algunas páginas muestran vídeos u otros contenidos de proveedores externos. Solo se cargan cuando haces clic en ellos. Solo entonces tu navegador se conecta con el proveedor, que conoce, entre otras cosas, tu dirección IP; lo que hace con ella figura en su política de privacidad. La base jurídica es tu consentimiento mediante el clic (art. 6.1.a) del RGPD)."),
    ("geschuetzt", "Textos protegidos", "Algunos textos están protegidos con una contraseña. Tu navegador los descifra por sí mismo; la contraseña no se envía ni se guarda. Para que no tengas que introducirla en cada visita, tu navegador recuerda la clave derivada de ella hasta que cierras la pestaña."),
    ("rechte", "Tus derechos", "Puedes solicitar el acceso a tus datos, su rectificación, su supresión o la limitación de su tratamiento, y recibirlos en un formato habitual. Puedes oponerte a un tratamiento basado en el art. 6.1.f) del RGPD y retirar tu consentimiento en cualquier momento con efectos para el futuro. Para ello, escribe a {email}. También puedes presentar una reclamación ante una autoridad de control; en España, la AEPD."),
];

fn datenschutz(sprache: &str, x: &Angaben) -> Rechtsseite {
    let (titel, slug, beschreibung, abschnitte) = match sprache {
        "en" => ("Privacy policy", "privacy", "How this website handles your data.", &DATENSCHUTZ_EN),
        "fr" => ("Politique de confidentialité", "confidentialite", "Comment ce site traite tes données.", &DATENSCHUTZ_FR),
        "es" => ("Política de privacidad", "privacidad", "Cómo trata este sitio web tus datos.", &DATENSCHUTZ_ES),
        _ => ("Datenschutzerklärung", "datenschutz", "Wie diese Website mit deinen Daten umgeht.", &DATENSCHUTZ_DE),
    };
    let (wer, email) = (anbieter(x), x.email.trim());
    let bloecke: Vec<Value> = abschnitte.iter().flat_map(|(id, titel, text)| {
        [h2(id, titel), p(&format!("{id}-text"), &text.replace("{wer}", &wer).replace("{email}", email))]
    }).collect();
    Rechtsseite { titel, slug, beschreibung, bloecke: Value::Array(bloecke) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beispiel() -> Angaben {
        Angaben { name: "Alex Beispiel".into(), anschrift: "Beispielweg 1\n12345 Beispielstadt".into(), email: "alex@example.org".into(), telefon: String::new() }
    }

    /// Die Seiten mit Platzhalter haben in jeder Sprache einen eigenen Satz und gültige Adressen.
    #[test]
    fn platzhalter_in_allen_sprachen() {
        let alle = platzhalter();
        assert_eq!(alle.iter().collect::<std::collections::BTreeSet<_>>().len(), 12);
        for l in crate::website::stand::SPRACHEN {
            for art in RECHTSSEITEN {
                let v = mit_platzhalter(l, art);
                assert_eq!(crate::website::seitenadresse_pruefen(v.slug).unwrap(), v.slug, "{l} {art}");
                assert!(!v.titel.is_empty() && !v.beschreibung.is_empty());
                let text = v.bloecke[0]["text"].as_str().unwrap();
                assert!(v.bloecke.as_array().unwrap().len() == 1 && alle.contains(&text), "{l} {art}: {text}");
            }
        }
    }

    /// Jede Rechtsseite besteht die Prüfung der Texte, in jeder Sprache, hat eine gültige Adresse
    /// und nennt Name, Anschrift und E-Mail; Platzhalter bleiben keine stehen.
    #[test]
    fn rechtsseiten_in_allen_sprachen() {
        let x = beispiel();
        for s in super::super::stand::SPRACHEN {
            for v in [impressum(s, &x), datenschutz(s, &x)] {
                assert_eq!(super::super::seitenadresse_pruefen(v.slug).unwrap(), v.slug, "{s}");
                let bloecke: Vec<crate::inhalte::Block> = serde_json::from_value(v.bloecke.clone()).unwrap();
                assert!(crate::inhalte::bloecke_pruefen(bloecke).is_ok(), "{s} {}", v.titel);
                let text = v.bloecke.to_string();
                for teil in ["Alex Beispiel", "Beispielweg 1", "12345 Beispielstadt", "alex@example.org"] { assert!(text.contains(teil), "{s} {}: {teil}", v.titel); }
                assert!(!text.contains("{wer}") && !text.contains("{email}"), "{s} {}", v.titel);
            }
        }
        // Das Telefon nur, wenn es angegeben ist.
        assert!(!impressum("de", &x).bloecke.to_string().contains("Telefon"));
        let mit = Angaben { telefon: "+49 30 1234567".into(), ..x };
        assert!(impressum("de", &mit).bloecke.to_string().contains("Telefon: +49 30 1234567"));
    }

    #[test]
    fn eingaben_werden_geprueft() {
        assert_eq!(anschrift(" Beispielweg 1 \r\n\r\n 12345 Beispielstadt ").unwrap(), "Beispielweg 1\n12345 Beispielstadt");
        assert!(anschrift("1\n2\n3\n4\n5\n6").is_err());
        assert_eq!(telefon(" +49 (30) 123-4567 ").unwrap(), "+49 (30) 123-4567");
        assert_eq!(telefon("").unwrap(), "");
        for falsch in ["abc", "+49 30 <b>", "()", &"1".repeat(TELEFON_MAX + 1)] { assert!(telefon(falsch).is_err(), "{falsch}"); }
        assert!(zeile(&"x".repeat(NAME_MAX + 1), NAME_MAX, "name").is_err());
        assert_eq!(beispiel().fehlend(), Vec::<&str>::new());
        assert_eq!(Angaben::default().fehlend(), ["name", "anschrift", "email"]);
    }
}
