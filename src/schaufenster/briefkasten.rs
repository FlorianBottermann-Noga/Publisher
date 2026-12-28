//! Der Briefkasten auf dem Webspace (docs/SICHERHEIT.md › 7, docs/UMBAU.md › 12.3): seine
//! Schlüssel und `briefkasten.php` für den Web-Ordner, gefüllt aus der Vorlage
//! `briefkasten/briefkasten.php` mit den Werten dieser Website.
//!
//! `briefkasten.php` geht hinaus, sobald eine Seite des Stands ein Kontaktformular hat, der
//! Web-Ordner gewählt ist und die Website eine Adresse hat; liegt `publisher/` im Web-Ordner, erst
//! wenn bestätigt ist, dass der Server es sperrt. Das Formular selbst erscheint erst,
//! wenn eine Probe-Nachricht auf diesem Webspace gelungen ist (`webspace.briefkasten_bereit`);
//! bis dahin steht ein Hinweis da.
//!
//! Die Schlüssel: ein Paar X25519 je Nummer. Der öffentliche Teil steht in
//! `briefkasten_schluessel` und in `briefkasten.php`, der private im Schlüsselbund als
//! `briefkasten-<nummer>`. Ein Brief ist eine versiegelte Box (`crypto_box_seal`): Nur die
//! Werkstatt kann ihn öffnen, aber jeder, der den öffentlichen Schlüssel kennt, kann einen
//! schreiben. Auch ein geöffneter Brief ist deshalb nur Text.

use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use std::fmt::Write;
use zeroize::Zeroizing;

/// Die Vorlage; `<werte>` setzt [`php`] ein.
pub const VORLAGE: &str = include_str!("../../briefkasten/briefkasten.php");
/// Das Skript des Formulars, als `theme/briefkasten-<sha>.js` auf Seiten mit Formular.
pub const SKRIPT: &[u8] = include_bytes!("../../briefkasten/briefkasten.js");
/// Der Name im Web-Ordner.
pub const DATEI: &str = "briefkasten.php";
/// Null-Bits der Rechenaufgabe: im Browser etwa eine Sekunde, für eine Flut teuer.
pub const SCHWIERIGKEIT: u32 = 18;

/// Der Name des privaten Schlüssels im Schlüsselbund.
pub fn schluessel_name(nummer: i64) -> String { format!("briefkasten-{nummer}") }

/// Liegt `publisher/` im Web-Ordner, ist hier vermerkt, für welchen Webspace die Werkstatt
/// bestätigt hat, dass er `publisher/` von außen sperrt (`probe::sperre_pruefen`).
pub const SPERRE: &str = "briefkasten.sperre";

/// Was in den Abschnitt `<werte>` kommt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Werte {
    pub oeffentlich: [u8; 32],
    /// Der öffentliche Teil des Schlüssels, mit dem die Werkstatt ihre Proben unterschreibt.
    pub probe_schluessel: [u8; 32],
    /// Der Weg vom Web-Ordner zu `publisher/` (`../publisher` oder `.publisher-<hex>`).
    pub ablage: String,
    /// `https://<adresse>` (HTTPS ist immer erzwungen).
    pub herkuenfte: Vec<String>,
    pub betreff_feld: bool,
    pub einwilligung: bool,
    /// Adresse für die Benachrichtigung ohne Inhalt (leer: keine), Betreff und Text.
    pub benachrichtigung: String,
    pub benachrichtigung_betreff: String,
    pub benachrichtigung_text: String,
}

/// Eine PHP-Zeichenkette in einfachen Anführungszeichen. Darin sind nur `\\` und `\'`
/// besonders; Zeilenumbrüche und Steuerzeichen kommen nie hinein.
fn php_text(s: &str) -> Ergebnis<String> {
    if s.chars().any(char::is_control) { return Err(Fehler::intern("Ein Wert für briefkasten.php enthält ein Steuerzeichen.")); }
    Ok(format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")))
}

/// Ein Weg zur Ablage, wie `ABLAGE_MUSTER` in der Vorlage ihn annimmt.
fn ablage_gueltig(a: &str) -> bool {
    let mut teile = a.split('/').peekable();
    while teile.peek() == Some(&"..") { teile.next(); }
    let rest: Vec<&str> = teile.collect();
    !rest.is_empty()
        && rest.iter().enumerate().all(|(i, t)| {
            let t = if i == 0 { t.strip_prefix('.').unwrap_or(t) } else { t };
            let mut z = t.chars();
            z.next().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') && z.all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        })
}

/// Der Weg vom Web-Ordner zu `publisher/`: innen der Name, daneben `../<name>`.
pub fn ablage(web: &str, publisher: &str) -> Option<String> {
    let (eltern_p, name) = publisher.rsplit_once('/')?;
    let a = if eltern_p == web {
        name.to_string()
    } else if web.rsplit_once('/').map(|(e, _)| e) == Some(eltern_p) {
        format!("../{name}")
    } else {
        return None;
    };
    ablage_gueltig(&a).then_some(a)
}

/// `briefkasten.php` mit den Werten dieser Website.
pub fn php(w: &Werte) -> Ergebnis<String> {
    let falsch = || Fehler::intern("Die Vorlage briefkasten.php hat keinen Abschnitt <werte>.");
    let anfang = VORLAGE.find("// <werte>").ok_or_else(falsch)?;
    let anfang = anfang + VORLAGE[anfang..].find('\n').ok_or_else(falsch)? + 1;
    let ende = VORLAGE.find("// </werte>").filter(|e| *e >= anfang).ok_or_else(falsch)?;
    if !ablage_gueltig(&w.ablage) { return Err(Fehler::intern(format!("Ungültiger Weg zur Ablage: {}", w.ablage))); }
    let ja = |b: bool| if b { "true" } else { "false" };
    let herkuenfte = w.herkuenfte.iter().map(|h| php_text(h)).collect::<Ergebnis<Vec<_>>>()?.join(", ");
    let mut s = String::with_capacity(VORLAGE.len() + 512);
    s.push_str(&VORLAGE[..anfang]);
    let _ = writeln!(s, "const FASSUNG = {};", php_text(env!("CARGO_PKG_VERSION"))?);
    let _ = writeln!(s, "const OEFFENTLICHER_SCHLUESSEL = {};", php_text(&hex::encode(w.oeffentlich))?);
    let _ = writeln!(s, "const PROBE_SCHLUESSEL = {};", php_text(&hex::encode(w.probe_schluessel))?);
    let _ = writeln!(s, "const ABLAGE = {};", php_text(&w.ablage)?);
    let _ = writeln!(s, "const HERKUENFTE = [{herkuenfte}];");
    let _ = writeln!(s, "const SCHWIERIGKEIT = {SCHWIERIGKEIT};");
    let _ = writeln!(s, "const BETREFF_FELD = {};", ja(w.betreff_feld));
    let _ = writeln!(s, "const EINWILLIGUNG = {};", ja(w.einwilligung));
    let _ = writeln!(s, "const BENACHRICHTIGUNG = {};", php_text(&w.benachrichtigung)?);
    let _ = writeln!(s, "const BENACHRICHTIGUNG_BETREFF = {};", php_text(&w.benachrichtigung_betreff)?);
    let _ = writeln!(s, "const BENACHRICHTIGUNG_TEXT = {};", php_text(&w.benachrichtigung_text)?);
    s.push_str(&VORLAGE[ende..]);
    Ok(s)
}

/// Der Text der Benachrichtigung ohne Inhalt, in der Sprache der Website.
pub fn benachrichtigung_text(sprache: &str) -> &'static str {
    match sprache {
        "en" => "A new letter has arrived in the mailbox of your website. Collect it in Publisher; this email contains nothing of it.",
        "fr" => "Une nouvelle lettre est arrivée dans la boîte aux lettres de ton site. Relève-la dans Publisher ; ce courriel n’en contient rien.",
        "es" => "Ha llegado una carta nueva al buzón de tu sitio web. Recógela en Publisher; este correo no contiene nada de ella.",
        _ => "Im Briefkasten deiner Website liegt ein neuer Brief. Hol ihn in Publisher ab; diese E-Mail enthält nichts davon.",
    }
}

// ------------------------------------------------------------ Schlüssel

/// Der gültige Schlüssel: (Nummer, öffentlicher Teil). Fehlt er oder sein privater Teil im
/// Schlüsselbund, entsteht ein neuer; der alte gilt dann als abgelöst.
pub async fn schluessel(z: &Status) -> Ergebnis<(i64, [u8; 32])> {
    let website = super::webspace::website(z).await?;
    let zeile: Option<(i64, Vec<u8>)> =
        sqlx::query_as("SELECT nummer, oeffentlich FROM briefkasten_schluessel WHERE abgeloest IS NULL ORDER BY nummer DESC LIMIT 1").fetch_optional(&z.db).await?;
    if let Some((nummer, o)) = zeile {
        let o: [u8; 32] = o.try_into().map_err(|_| Fehler::intern("Ein Schlüssel des Briefkastens hat nicht 32 Bytes."))?;
        if z.konfig.schluesselbund.lesen(website, &schluessel_name(nummer)).await?.is_some() { return Ok((nummer, o)); }
        tracing::warn!("Briefkasten: Der private Schlüssel {nummer} fehlt im Schlüsselbund; ein neuer entsteht.");
    }
    neuer_schluessel(z).await
}

/// Ein neues Schlüsselpaar; das bisherige gilt als abgelöst. Sein privater Teil bleibt, bis mit dem
/// neuen eine Probe oder ein Brief ankam und ein Abholen danach den Eingang leer fand (`abholen`).
pub async fn neuer_schluessel(z: &Status) -> Ergebnis<(i64, [u8; 32])> {
    let website = super::webspace::website(z).await?;
    let geheim = crypto_box::SecretKey::generate(&mut rand::rngs::OsRng);
    let oeffentlich = geheim.public_key().to_bytes();
    let mut tx = crate::db::schreiben(&z.db).await?;
    sqlx::query(crate::db::sql!("UPDATE briefkasten_schluessel SET abgeloest = {} WHERE abgeloest IS NULL", crate::db::JETZT)).execute(&mut *tx).await?;
    let nummer: i64 = sqlx::query_scalar(crate::db::sql!("INSERT INTO briefkasten_schluessel (oeffentlich, erstellt) VALUES ($1, {}) RETURNING nummer", crate::db::JETZT))
        .bind(oeffentlich.as_slice())
        .fetch_one(&mut *tx)
        .await?;
    z.konfig.schluesselbund.setzen(website, &schluessel_name(nummer), Zeroizing::new(geheim.to_bytes().to_vec())).await?;
    tx.commit().await?;
    Ok((nummer, oeffentlich))
}

/// Der private Schlüssel `nummer`, wenn er im Schlüsselbund liegt.
pub async fn privat(z: &Status, nummer: i64) -> Ergebnis<Option<crypto_box::SecretKey>> {
    let website = super::webspace::website(z).await?;
    let Some(b) = z.konfig.schluesselbund.lesen(website, &schluessel_name(nummer)).await? else { return Ok(None) };
    let roh: [u8; 32] = b.as_slice().try_into().map_err(|_| Fehler::intern("Ein privater Schlüssel des Briefkastens hat nicht 32 Bytes."))?;
    Ok(Some(crypto_box::SecretKey::from_bytes(roh)))
}

// ------------------------------------------------------------ Probe

/// Der Schlüssel, mit dem die Werkstatt ihre Proben unterschreibt (Ed25519). Er entsteht aus dem
/// privaten Schlüssel des Briefkastens und wird nie gespeichert: So liegt kein weiteres Geheimnis
/// neben dem Schlüsselbund, er wechselt mit dem Schlüssel und kommt mit der Sicherung zurück, und
/// derselbe Schlüssel ergibt dieselbe `briefkasten.php` (der Bau bleibt gleich).
pub fn probe_signierer(k: &crypto_box::SecretKey) -> ed25519_dalek::SigningKey {
    use hmac::{Hmac, Mac};
    let roh = Zeroizing::new(k.to_bytes());
    let mut m = <Hmac<sha2::Sha256> as Mac>::new_from_slice(roh.as_slice()).expect("HMAC nimmt jede Schlüssellänge");
    m.update(b"publisher-briefkasten-probe-schluessel");
    let saat: Zeroizing<[u8; 32]> = Zeroizing::new(m.finalize().into_bytes().into());
    ed25519_dalek::SigningKey::from_bytes(&saat)
}

/// Was eine Probe unterschreibt: ihre Kennung und die Rechenaufgabe, die der Briefkasten nur
/// einmal annimmt (wie `probe_text` in briefkasten.php).
fn probe_text(kennung: &str, aufgabe: &str) -> String { format!("publisher-briefkasten-probe\n{kennung}\n{aufgabe}") }

/// Die Unterschrift einer Probe (`probe_nachweis`, 128 hex).
pub fn probe_nachweis(k: &crypto_box::SecretKey, kennung: &str, aufgabe: &str) -> String {
    use ed25519_dalek::Signer;
    hex::encode(probe_signierer(k).sign(probe_text(kennung, aufgabe).as_bytes()).to_bytes())
}

/// Hat die Werkstatt diese Probe mit dem Schlüssel `k` unterschrieben?
pub fn probe_nachweis_gilt(k: &crypto_box::SecretKey, kennung: &str, aufgabe: &str, nachweis: &str) -> bool {
    let Some(sig) = hex::decode(nachweis).ok().and_then(|b| <[u8; 64]>::try_from(b).ok()) else { return false };
    probe_signierer(k).verifying_key().verify_strict(probe_text(kennung, aufgabe).as_bytes(), &ed25519_dalek::Signature::from_bytes(&sig)).is_ok()
}

/// Ist bestätigt, dass dieser Webspace `publisher/` von außen sperrt? Liegt `publisher/` neben dem
/// Web-Ordner, braucht es das nicht.
pub async fn sperre_bestaetigt(z: &Status, w: &super::webspace::Zeile) -> Ergebnis<bool> {
    if w.publisher_lage.as_deref() != Some("innen") { return Ok(true); }
    Ok(crate::db::einstellung(&z.db, SPERRE).await?.is_some_and(|v| v == sperre_fuer(w)))
}

/// Wofür eine Bestätigung der Sperre gilt: Host, Ordner und Adresse. Ändert sich eins davon,
/// gilt sie nicht mehr.
pub(crate) fn sperre_fuer(w: &super::webspace::Zeile) -> serde_json::Value {
    serde_json::json!({ "host": w.host, "publisher": w.publisher_ordner, "adresse": w.adresse })
}

// ------------------------------------------------------------ Bau

/// Was vom Briefkasten in den Bau eingeht.
#[derive(Clone, Debug)]
pub struct Bau {
    /// `briefkasten.php` für den Web-Ordner.
    pub php: String,
    /// Eine Probe auf diesem Webspace ist gelungen: Das Formular nimmt an.
    pub bereit: bool,
}

/// Wann ein Bau `briefkasten.php` mitnimmt: Eine Seite von `stand` hat ein Kontaktformular, der
/// Web-Ordner ist gewählt, die letzte Probe fand PHP nicht als Text, liegt `publisher/` im
/// Web-Ordner, ist bestätigt, dass der Server es sperrt, und die Website hat eine Adresse. Dann der
/// Webspace und die Adresse.
///
/// Zur Sperre: Im Web-Ordner schützt `publisher/` nur `.htaccess`. Beachtet der Server sie nicht,
/// lägen Eingang und Bremse offen im Netz. Die Bestätigung ist ein Vermerk ([`SPERRE`]), keine
/// Anfrage beim Bauen: Ein Bau bleibt so derselbe, bis sie sich ändert.
async fn voraussetzungen(z: &Status, stand: &crate::website::stand::Stand) -> Ergebnis<Option<(super::webspace::Zeile, String)>> {
    let sicht = crate::website::ausgabe::oeffentlicher_stand(stand);
    if !sicht.seiten.iter().any(crate::website::kontaktformular::auf_seite) { return Ok(None); }
    let Some(w) = super::webspace::zeile(z).await? else { return Ok(None) };
    if w.wurzeln().is_none() || super::probe::ohne_php(z).await? || !sperre_bestaetigt(z, &w).await? { return Ok(None); }
    // Die Adresse aus den Grunddaten, wie sie gilt (auch vor dem nächsten Veröffentlichen): Unter
    // ihr prüft die Werkstatt den Webspace, und von ihr kommen die Besucher.
    let adresse: String = sqlx::query_scalar("SELECT adresse FROM website WHERE id = 1").fetch_one(&z.db).await?;
    Ok((!adresse.is_empty()).then_some((w, adresse)))
}

/// Nähme ein Bau aus `stand` Nachrichten an (`Bau::bereit`)? Für die Vorschau des Entwurfs, die
/// das Formular genau dann zeigt; ohne `briefkasten.php` zu erzeugen und ohne Schlüssel.
pub async fn nimmt_an(z: &Status, stand: &crate::website::stand::Stand) -> Ergebnis<bool> {
    Ok(voraussetzungen(z, stand).await?.is_some_and(|(w, _)| w.briefkasten_bereit.is_some()))
}

impl Bau {
    /// Was davon die Ausgabe bestimmt (für die Kennung des Baus).
    pub fn abdruck(&self) -> String { format!("{}:{}", crate::statik::sha256(self.php.as_bytes()), self.bereit) }
}

/// `briefkasten.php` für den Bau, wenn eine Seite von `stand` ein Kontaktformular hat, der
/// Web-Ordner gewählt ist und die Website eine Adresse hat. Legt dazu wenn nötig den Schlüssel an.
/// Die Herkunft: nur `https://<adresse>`.
///
/// Fand die letzte Probe, dass der Webspace PHP als Text ausliefert, bleibt die Datei draußen
/// (`probe::ohne_php`): Sonst stünde die Adresse für Benachrichtigungen offen im Netz. Aus demselben
/// Grund kommt die Adresse erst hinein, wenn eine Probe gelungen ist (`bereit`): Vor der ersten
/// Probe weiß niemand, ob der Server PHP ausführt. Mit der gelungenen Probe ändert sich der Bau, und
/// die Datei mit Adresse geht im selben Lauf hinaus (`hochladen::briefkasten_danach`).
pub async fn fuer_bau(z: &Status, stand: &crate::website::stand::Stand) -> Ergebnis<Option<Bau>> {
    let Some((w, adresse)) = voraussetzungen(z, stand).await? else { return Ok(None) };
    let Some((web, publisher)) = w.wurzeln() else { return Ok(None) };
    let ablage = ablage(web, publisher).ok_or_else(|| Fehler::intern("Der Weg vom Web-Ordner zu publisher/ lässt sich nicht für briefkasten.php schreiben."))?;
    let (nummer, oeffentlich) = schluessel(z).await?;
    let geheim = privat(z, nummer).await?.ok_or_else(|| Fehler::intern("Der private Schlüssel des Briefkastens fehlt im Schlüsselbund."))?;
    let probe_schluessel = probe_signierer(&geheim).verifying_key().to_bytes();
    let empfaenger = crate::website::kontaktformular::empfaenger(z).await?;
    let sprache = stand.website.sprache.as_str();
    // Nur HTTPS: Die Website erzwingt es, und ohne geprüftes HTTPS geht sie nicht hinaus.
    let herkuenfte = vec![format!("https://{adresse}")];
    let werte = Werte {
        oeffentlich,
        probe_schluessel,
        ablage,
        herkuenfte,
        // Seit Etappe 4a fest: immer ein Betreff-Feld, keine Einwilligung.
        betreff_feld: true,
        einwilligung: false,
        benachrichtigung: if w.briefkasten_bereit.is_some() { empfaenger } else { String::new() },
        benachrichtigung_betreff: crate::website::kontaktformular::texte::standard(sprache, "mailBetreff").to_string(),
        benachrichtigung_text: benachrichtigung_text(sprache).to_string(),
    };
    Ok(Some(Bau { php: php(&werte)?, bereit: w.briefkasten_bereit.is_some() }))
}

// ------------------------------------------------------------ Auf dem Webspace

/// Der öffentliche Schlüssel in einer gefüllten `briefkasten.php`.
pub fn oeffentlich_aus(php: &str) -> Option<[u8; 32]> {
    let rest = php.split("
const OEFFENTLICHER_SCHLUESSEL = '").nth(1)?;
    let (hex, danach) = (rest.get(..64)?, rest.get(64..)?);
    if !danach.starts_with("';") { return None; }
    hex::decode(hex).ok()?.try_into().ok()
}

/// `briefkasten.php` der hochgeladenen Ausgabe, wenn sie eine hat.
pub async fn hochgeladene_php(z: &Status) -> Option<String> {
    let ausgabe = z.konfig.daten.join(crate::statik::AUSGABE);
    let ordner = crate::statik::zeiger(&ausgabe, crate::statik::HOCHGELADEN)?;
    tokio::fs::read_to_string(ausgabe.join(ordner).join("web").join(DATEI)).await.ok()
}

/// Nach dem Hochladen: Der Schlüssel in der hochgeladenen `briefkasten.php` liegt nun auf dem
/// Webspace. Erst dann dürfen ältere private Schlüssel gehen (`abholen`).
pub async fn hochgeladen_merken(z: &Status) -> Ergebnis<()> {
    let Some(php) = hochgeladene_php(z).await else { return Ok(()) };
    let o = oeffentlich_aus(&php).ok_or_else(|| Fehler::intern("In der übertragenen briefkasten.php fehlt der öffentliche Schlüssel."))?;
    sqlx::query(crate::db::sql!("UPDATE briefkasten_schluessel SET hochgeladen = coalesce(hochgeladen, {}) WHERE oeffentlich = $1", crate::db::JETZT))
        .bind(o.as_slice())
        .execute(&z.db)
        .await?;
    Ok(())
}

// ------------------------------------------------------------ Befehle

/// `briefkasten_lesen`: Ob die Website einen Briefkasten hat, ob er annimmt, die letzte Probe, das
/// letzte Abholen, wie viele Briefe (ungelesen) da sind, welcher Schlüssel gilt, ob die Sperre von
/// `publisher/` im Web-Ordner bestätigt ist und an welchem Tag zuletzt die Tagesgrenze griff. Legt
/// nichts an.
/// Der Stand für Website › Angaben: `(webspace, oben, annahme)`: ein Webspace ist
/// eingerichtet, `briefkasten.php` liegt dort, die Probe ist gelungen (das Formular nimmt an).
pub async fn fuer_formular(z: &Status) -> Ergebnis<(bool, bool, bool)> {
    let w = super::webspace::zeile(z).await?;
    let webspace = w.as_ref().is_some_and(|w| w.eingerichtet());
    let annahme = webspace && w.as_ref().is_some_and(|w| w.briefkasten_bereit.is_some());
    let oben = webspace && hochgeladene_php(z).await.is_some();
    Ok((webspace, oben, annahme))
}

pub async fn lesen(k: &crate::befehle::Kontext) -> Ergebnis<serde_json::Value> {
    let z = &k.z;
    let ausgabe = z.konfig.daten.join(crate::statik::AUSGABE);
    let im_bau = crate::statik::zeiger(&ausgabe, crate::statik::AKTUELL).is_some_and(|o| ausgabe.join(o).join("web").join(DATEI).is_file());
    let oben = hochgeladene_php(z).await.is_some();
    let w = super::webspace::zeile(z).await?;
    let bereit = w.as_ref().and_then(|w| w.briefkasten_bereit.clone());
    // Liegt publisher/ im Web-Ordner, kommt briefkasten.php erst mit bestätigter Sperre hinaus;
    // die Oberfläche sagt, warum das Formular sonst fehlt.
    let sperre = match w.as_ref().filter(|w| w.publisher_lage.as_deref() == Some("innen")) {
        Some(w) => serde_json::json!({ "bestaetigt": sperre_bestaetigt(z, w).await?, "adresseGeprueft": w.adresse_geprueft.is_some() }),
        None => serde_json::Value::Null,
    };
    let schluessel: Option<(i64, String, Option<String>)> =
        sqlx::query_as("SELECT nummer, erstellt, hochgeladen FROM briefkasten_schluessel WHERE abgeloest IS NULL ORDER BY nummer DESC LIMIT 1").fetch_optional(&z.db).await?;
    let alte: i64 = sqlx::query_scalar("SELECT count(*) FROM briefkasten_schluessel WHERE abgeloest IS NOT NULL AND entfernt IS NULL").fetch_one(&z.db).await?;
    let (anzahl, ungelesen): (i64, i64) = sqlx::query_as("SELECT count(*), count(*) FILTER (WHERE gelesen IS NULL) FROM briefe").fetch_one(&z.db).await?;
    Ok(serde_json::json!({
        "imBau": im_bau,
        "hochgeladen": oben,
        "bereit": bereit,
        "probe": super::probe::letzte(z).await?,
        "abgeholt": crate::db::einstellung(&z.db, super::abholen::EINSTELLUNG).await?,
        "anzahl": anzahl,
        "ungelesen": ungelesen,
        "schluessel": schluessel.map(|(nummer, erstellt, hochgeladen)| serde_json::json!({ "nummer": nummer, "erstellt": erstellt, "hochgeladen": hochgeladen })),
        "alteSchluessel": alte,
        "sperre": sperre,
        "tagesdeckel": crate::db::einstellung(&z.db, super::abholen::TAGESDECKEL).await?,
    }))
}

/// `briefkasten_schluessel_erneuern {warten?}`: ein neues Schlüsselpaar (etwa wenn der Rechner in
/// fremde Hände kam). Die Website wird neu gebaut und, wenn ein Briefkasten auf dem Webspace liegt,
/// hochgeladen: im Hintergrund oder mit `warten` bis zum Ende. Der alte private Schlüssel bleibt,
/// bis mit dem neuen eine Probe oder ein Brief ankam und ein Abholen den Eingang leer fand: Briefe,
/// die bis dahin kommen, lassen sich noch öffnen.
pub async fn erneuern(k: &crate::befehle::Kontext, a: &serde_json::Value) -> Ergebnis<serde_json::Value> {
    let z = &k.z;
    let warten: bool = crate::befehle::arg_opt(a, "warten")?.unwrap_or(false);
    let (nummer, _) = neuer_schluessel(z).await?;
    crate::statik::nachziehen(z).await;
    let oben = hochgeladene_php(z).await.is_some();
    let hochladen = if !oben {
        false
    } else if warten {
        super::hochladen::hochladen(z).await?;
        true
    } else {
        // Läuft gerade ein Lauf, folgt nach ihm einer mit dem neuen Schlüssel.
        super::hochladen::im_hintergrund(z);
        true
    };
    Ok(serde_json::json!({ "nummer": nummer, "hochladen": hochladen }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn werte() -> Werte {
        Werte {
            oeffentlich: [7; 32],
            probe_schluessel: [9; 32],
            ablage: "../publisher".into(),
            herkuenfte: vec!["https://beispiel.example.org".into(), "http://beispiel.example.org".into()],
            betreff_feld: true,
            einwilligung: false,
            benachrichtigung: "redaktion@example.org".into(),
            benachrichtigung_betreff: "Neue Nachricht über das Kontaktformular".into(),
            benachrichtigung_text: benachrichtigung_text("de").into(),
        }
    }

    #[test]
    fn werte_stehen_im_abschnitt() {
        let p = php(&werte()).unwrap();
        assert!(p.starts_with("<?php\n") && p.ends_with(&VORLAGE[VORLAGE.find("// </werte>").unwrap()..]));
        let abschnitt = &p[p.find("// <werte>").unwrap()..p.find("// </werte>").unwrap()];
        assert!(abschnitt.contains(&format!("const OEFFENTLICHER_SCHLUESSEL = '{}';\nconst PROBE_SCHLUESSEL = '{}';\n", "07".repeat(32), "09".repeat(32))), "{abschnitt}");
        assert!(abschnitt.contains("const ABLAGE = '../publisher';"));
        assert!(abschnitt.contains("const HERKUENFTE = ['https://beispiel.example.org', 'http://beispiel.example.org'];"));
        assert!(abschnitt.contains("const SCHWIERIGKEIT = 18;\nconst BETREFF_FELD = true;\nconst EINWILLIGUNG = false;\n"));
        assert!(abschnitt.contains(&format!("const FASSUNG = '{}';", env!("CARGO_PKG_VERSION"))));
        assert_eq!(p.matches("const OEFFENTLICHER_SCHLUESSEL").count(), 1, "die Werte der Vorlage sind ersetzt");
        assert!(abschnitt.contains("const BENACHRICHTIGUNG = 'redaktion@example.org';"));
        assert_eq!(oeffentlich_aus(&p), Some([7; 32]), "der Schlüssel lässt sich wieder lesen");
        // Anführungszeichen und Rückstriche bleiben in der Zeichenkette (eigene Texte gibt es seit
        // Etappe 4a nicht mehr, die Regel gilt weiter).
        assert_eq!(php_text(r"O'Brien \ C:\").unwrap(), r"'O\'Brien \\ C:\\'");
        assert!(php_text("a\nb").is_err());
        assert_eq!(oeffentlich_aus(VORLAGE), Some([0; 32]), "die Vorlage trägt den leeren Schlüssel");
        assert_eq!(oeffentlich_aus("<?php\nconst OEFFENTLICHER_SCHLUESSEL = '07';"), None);
    }

    #[test]
    fn probe_unterschrieben() {
        let k = crypto_box::SecretKey::from_bytes([3; 32]);
        let anders = crypto_box::SecretKey::from_bytes([4; 32]);
        let kennung = "0123456789abcdef0123456789abcdef";
        let aufgabe = "1764930000:0123456789abcdef0123456789abcdef";
        let n = probe_nachweis(&k, kennung, aufgabe);
        assert_eq!(n.len(), 128);
        assert_eq!(n, probe_nachweis(&k, kennung, aufgabe), "Ed25519 unterschreibt gleich");
        assert_eq!(probe_signierer(&k).verifying_key(), probe_signierer(&k).verifying_key(), "derselbe Schlüssel, dieselbe briefkasten.php");
        assert_ne!(probe_signierer(&k).verifying_key(), probe_signierer(&anders).verifying_key());
        assert_ne!(&probe_signierer(&k).to_bytes(), &k.to_bytes(), "nicht der private Schlüssel selbst");
        assert!(probe_nachweis_gilt(&k, kennung, aufgabe, &n));
        assert!(!probe_nachweis_gilt(&anders, kennung, aufgabe, &n), "anderer Schlüssel");
        assert!(!probe_nachweis_gilt(&k, kennung, "1764930001:0123456789abcdef0123456789abcdef", &n), "andere Aufgabe");
        assert!(!probe_nachweis_gilt(&k, "fedcba9876543210fedcba9876543210", aufgabe, &n), "andere Kennung");
        assert!(!probe_nachweis_gilt(&k, kennung, aufgabe, &n[..126]));
        assert!(!probe_nachweis_gilt(&k, kennung, aufgabe, "zz"));
    }

    #[test]
    fn zeichenketten_ohne_ausweg() {
        let mut w = werte();
        w.benachrichtigung_betreff = "O'Brien \\ ' \\'".into();
        let p = php(&w).unwrap();
        assert!(p.contains(r"const BENACHRICHTIGUNG_BETREFF = 'O\'Brien \\ \' \\\'';"), "{p}");
        for falsch in ["a\nb", "a\rb", "a\0b", "a\u{7f}b"] {
            let mut w = werte();
            w.benachrichtigung_text = falsch.into();
            assert!(php(&w).is_err(), "{falsch:?}");
        }
        let mut w = werte();
        w.ablage = "../a/../../b".into();
        assert!(php(&w).is_err());
    }

    #[test]
    fn weg_zur_ablage() {
        assert_eq!(ablage("/home/u/html", "/home/u/publisher").as_deref(), Some("../publisher"));
        assert_eq!(ablage("/home/u/html", "/home/u/html/.publisher-0123456789abcdef").as_deref(), Some(".publisher-0123456789abcdef"));
        assert_eq!(ablage("/html", "/publisher").as_deref(), Some("../publisher"));
        assert_eq!(ablage("/home/u/html", "/srv/publisher"), None);
        assert_eq!(ablage("/home/u/html", "/home/u/pub lisher"), None);
        // Wie ABLAGE_MUSTER in der Vorlage.
        for gut in ["../publisher", ".publisher-ab", "../../a/b", "../.x"] { assert!(ablage_gueltig(gut), "{gut}"); }
        for schlecht in ["", "..", "../", "/abs", "a/../b", "a b", "a/.b", "../a/"] { assert!(!ablage_gueltig(schlecht), "{schlecht}"); }
    }
}
