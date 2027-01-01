//! Website: Grunddaten, Seiten, Navigation, Themes, Blog, Veröffentlichung und die öffentliche
//! Darstellung.
//!
//! Zwei Welten, streng getrennt:
//! - der **Entwurf** (`website` und die Texte, auch die Seiten), den die Werkstatt bearbeitet;
//! - die **Veröffentlichungen** (`veroeffentlichungen`), unveränderliche Stände, aus denen die
//!   öffentliche Website ausschließlich liest (positive Projektion, AGENTS.md Regel 2).
//!
//! Sofort (nicht erst mit der nächsten Veröffentlichung) wirken nur der Zugriff (öffentlich,
//! Passwort), weil er nur einschränkt, sowie Favicon und Hinweis „Publisher by SlowAutomatics“,
//! die keine Inhalte zeigen, und die Einstellungen des Kontaktformulars.
//!
//! Die Website hat eine Sprache (`sprache`, docs/VEREINFACHUNG.md V6).
//!
//! Seiten sind ab Etappe 2c (docs/VEREINFACHUNG.md V1) Texte mit Ort `seite` (`inhalte`,
//! `text_website_setzen`); eine davon ist die Startseite. Nach Migration 0010 übersetzt `umzug`
//! die Bausteine der früheren Seiten.
//!
//! Kopfmenü und Kopf und Fuß (ab Etappe 4b von docs/VEREINFACHUNG.md): Das Kopfmenü entsteht aus
//! den Seiten (`menue`); Logo, Impressum, Datenschutzerklärung, Social-Media-Links und auf Wunsch
//! die Kontaktangaben stehen in `rahmen`. Sie gehören zum Entwurf; eine Veröffentlichung enthält
//! davon nur, was auf Inhalte des Stands zeigt (`aufbau::projizieren`).
//!
//! Themes (`themes`): Namen, Renderer und Dateien je Theme an einer Stelle; das Theme gehört zum
//! Entwurf und wird erst mit der Veröffentlichung öffentlich. `vorschau` zeichnet den Entwurf mit dem Renderer der Website für die Werkstatt.
//!
//! Medien (ab 0.1.6): Veröffentlicht werden nur Bilder, als Datei ohne Metadaten (ab 1.0.0 die
//! Datei des Betreibers in voller Größe, ohne kleinere Größen, `medien::fuer_veroeffentlichung`).
//!
//! `aufraeumen` hält die öffentliche Ablage auf dem Stand der aktuellen Veröffentlichung und
//! löscht alte Veröffentlichungen nach der Aufbewahrungsfrist.
//!
//! Geplante Beiträge (ab 1.0.0, `geplant`): Ein Text mit „Erscheint am“ steht schon im Stand der
//! Veröffentlichung, erscheint aber erst zu seinem Zeitpunkt; bis dahin nimmt ihn der Bau samt
//! allem, was nur er braucht, aus dem Stand.

mod angaben;
mod aufbau;
pub mod ausgabe;
mod aufraeumen;
pub mod bausteine;
mod darstellung;
pub mod design;
mod favicon;
pub mod geplant;
mod kopien;
pub mod kontaktformular;
mod menue;
mod rahmen;
pub mod richtlinie;
pub mod schriften;
mod sozial;
pub mod stand;
pub mod themes;
mod umzug;
mod vorlagen;
pub mod vorschau;
pub mod wartung;
mod wiederherstellen;

pub use aufraeumen::{aufraeumen, Aufgeraeumt};
pub(crate) use aufraeumen::ablage_sperren;
/// Die eine Maskierung für HTML und XML, auch für den Fließtext der Blöcke (`inhalte::inline`).
pub(crate) use darstellung::esc;
/// Der Schlüssel der Zugangs-Cookies zu einem Prozessschlüssel, und die Grundadresse.
pub use kopien::adresse as kopie_adresse;

use crate::befehle::{arg, arg_opt, lesen, schreiben, Kontext, Vertrag};
use crate::db;
use crate::fehler::{Ergebnis, Fehler};
use crate::web::Status;
use axum::Router;
use serde_json::{json, Value};
use sqlx::SqliteConnection;
use stand::{Blog, EigeneFarben, Farben, Grunddaten, Medium, Schutz, Seite, Stand};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use uuid::Uuid;
use crate::zeit::Zeitpunkt;

pub const BEFEHLE: &[Vertrag] = &[
    lesen("website_lesen"),
    lesen("website_veroeffentlichung"),
    // Grunddaten (Name, Hauptsprache, Adresse, Kurzbeschreibung) und Sprachen wirken erst mit
    // der nächsten Veröffentlichung.
    schreiben("website_grunddaten_setzen"),
    // Ab Etappe 4a: die Pflichtangaben und Impressum und Datenschutzerklärung aus der Vorlage.
    schreiben("website_angaben_setzen"),
    schreiben("website_rechtsseite_anlegen"),
    // Die ersten Seiten einer Website ohne Seiten, nur auf Wunsch (ab 1.3.0).
    schreiben("website_standardseiten_anlegen"),
    schreiben("website_theme_setzen"),
    schreiben("website_farben_setzen"),
    // Eigenes Design über dem Theme (Schrift, Ecken, Knöpfe, Abstand, Breite, Kopf), wirkt mit der
    // nächsten Veröffentlichung.
    schreiben("website_design_setzen"),
    schreiben("website_blog_setzen"),
    // Ein Knopf (docs/VEREINFACHUNG.md › Etappe 1): übernimmt die angehakten Texte, erstellt die
    // Veröffentlichung, baut die statische Website und lädt sie hoch. Er ersetzt auch das frühere
    // „Neu erzeugen“.
    schreiben("website_veroeffentlichen"),
    // Eine frühere Veröffentlichung erneut veröffentlichen (`wiederherstellen`).
    schreiben("website_stand_wiederherstellen"),
    // Sofort wirksam: Zugriffsschutz, Hinweis „Publisher by SlowAutomatics“ und Favicon.
    schreiben("website_zugriff_setzen"),
    schreiben("website_optionen_setzen"),
    schreiben("website_favicon_entfernen"),
    // Kontaktformular (`kontaktformular`): nur die Adresse für die Benachrichtigung; sie wirkt
    // sofort.
    lesen("website_kontaktformular_lesen"),
    schreiben("website_kontaktformular_setzen"),
    // Kopfmenü und Kopf und Fuß (ab Etappe 4b vereinfacht). Öffentlich wird es erst mit
    // `website_veroeffentlichen`.
    schreiben("website_menue_setzen"),
    schreiben("website_rahmen_setzen"),
    schreiben("website_logo_entfernen"),
    // Ab Etappe 3: die Seitenvorlagen des Editors (Startseite, Über mich, Kontakt, Projekt).
    lesen("website_vorlagen_lesen"),
];

pub async fn ausfuehren(k: &Kontext, name: &str, a: &Value) -> Option<Ergebnis<Value>> {
    if let Some(r) = kontaktformular::ausfuehren(k, name, a).await { return Some(r); }
    let r = match name {
        "website_lesen" => website_lesen(k, a).await,
        "website_veroeffentlichung" => veroeffentlichung_stand(k).await,
        "website_grunddaten_setzen" => grunddaten_setzen(k, a).await,
        "website_angaben_setzen" => angaben::setzen(k, a).await,
        "website_rechtsseite_anlegen" => angaben::rechtsseite_anlegen(k, a).await,
        "website_standardseiten_anlegen" => standardseiten_befehl(k, a).await,
        "website_theme_setzen" => theme_setzen(k, a).await,
        "website_farben_setzen" => farben_setzen(k, a).await,
        "website_design_setzen" => design_setzen(k, a).await,
        "website_blog_setzen" => blog_setzen(k, a).await,
        "website_veroeffentlichen" => veroeffentlichen(k, a).await,
        "website_stand_wiederherstellen" => wiederherstellen::wiederherstellen(k, a).await,
        "website_zugriff_setzen" => zugriff_setzen(k, a).await,
        "website_optionen_setzen" => optionen_setzen(k, a).await,
        "website_favicon_entfernen" => favicon::entfernen(k).await,
        "website_menue_setzen" => menue::setzen(k, a).await,
        "website_rahmen_setzen" => rahmen::setzen(k, a).await,
        "website_logo_entfernen" => rahmen::logo_entfernen(k).await,
        "website_vorlagen_lesen" => vorlagen::lesen(k).await,
        _ => return None,
    };
    Some(r)
}

/// Nach den Migrationen beim Öffnen der Website (`Zustand::oeffnen`): die Bausteine früherer
/// Seiten übersetzen (`umzug`). Ein Menü in der Form bis Etappe 4b wird angehoben
/// (`menue::alte_form_anheben`).
pub async fn nach_der_migration(db: &db::Pool) -> Ergebnis<()> {
    menue::alte_form_anheben(db).await?;
    umzug::seiten_umziehen(db).await
}

/// Favicon und Logo (Hochladen, Ansehen) und die Bilder der Veröffentlichung für die Oberfläche.
/// Die Website selbst gibt es in der Werkstatt nicht mehr: Sie ist ein erzeugter Ordner, den die
/// Vorschau in eigener Herkunft zeigt (`vorschau_app`). Unter `/` führt die Werkstatt zur
/// Oberfläche, jede andere unbekannte Adresse endet mit 404.
pub fn routen() -> Router<Status> {
    Router::new().merge(favicon::routen()).merge(rahmen::routen()).merge(kopien::routen()).merge(crate::statik::paket::routen()).fallback(unbekannt)
}

async fn unbekannt(uri: axum::http::Uri) -> axum::response::Response {
    use axum::http::{header, HeaderValue, StatusCode};
    use axum::response::IntoResponse;
    let pfad = uri.path();
    if pfad == "/" {
        return (StatusCode::FOUND, [(header::LOCATION, HeaderValue::from_static("/admin/"))]).into_response();
    }
    if pfad == "/api" || pfad.starts_with("/api/") {
        return Fehler::nicht_gefunden("Diese Adresse gibt es nicht.").into_response();
    }
    (StatusCode::NOT_FOUND, [(header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"))], "Nicht gefunden.").into_response()
}

/// Der Router der Vorschau dieser Website in ihrer eigenen Herkunft (`vorschau::app`).
pub fn vorschau_app(z: Status) -> Router { vorschau::app(z) }

// ------------------------------------------------------------ Laden

struct Einstellungen {
    grund: Grunddaten,
    zugriff: String,
    zugriff_hash: Option<String>,
    /// Anmeldename für das Passwort der ganzen Website (ab 1.0.0).
    zugriff_name: String,
    publisher_hinweis: bool,
}

type WebsiteZeile = (String, String, String, String, String, String, String, String, String, Option<Uuid>, String, String, Option<String>, String, bool, String);

async fn einstellungen_laden(c: &mut SqliteConnection) -> Ergebnis<Einstellungen> {
    let z: WebsiteZeile = sqlx::query_as(
        "SELECT name, sprache, adresse, beschreibung, theme, farben_schema, farbe_hintergrund, farbe_text, farbe_akzent, blog_seite, blog_layout, zugriff, zugriff_hash, zugriff_name, publisher_hinweis, design FROM website WHERE id = 1",
    )
    .fetch_one(&mut *c)
    .await?;
    let (name, sprache, adresse, beschreibung, theme, schema, hintergrund, text, akzent, blog_seite, blog_layout, zugriff, zugriff_hash, zugriff_name, publisher_hinweis, design) = z;
    Ok(Einstellungen {
        grund: Grunddaten {
            name,
            sprache,
            adresse,
            beschreibung,
            theme,
            farben: Farben { schema, eigene: EigeneFarben { hintergrund, text, akzent } },
            blog: Blog { seite_id: blog_seite, layout: stand::layout_heute(&blog_layout).into() },
            // Nachsichtig gelesen: Was nicht in der geschlossenen Liste steht, gilt als Vorgabe.
            design: design::Design::aus_json(&serde_json::from_str(&design).unwrap_or(Value::Null)),
        },
        zugriff,
        zugriff_hash,
        zugriff_name,
        publisher_hinweis,
    })
}

type SeitenZeile = (Uuid, String, String, String, bool, i64, Option<String>, Value, Option<String>);

/// Die Seiten des Entwurfs (ab Etappe 2c): Texte mit Ort `seite` außerhalb des Papierkorbs, im
/// Arbeitsstand, die Startseite zuerst.
async fn seiten_laden(c: &mut SqliteConnection) -> Ergebnis<Vec<Seite>> {
    let zeilen: Vec<SeitenZeile> = sqlx::query_as(
        "SELECT id, titel, slug, beschreibung, startseite, revision, website_schutz, bloecke, gliederung FROM texte \
         WHERE ort = 'seite' AND geloescht_am IS NULL ORDER BY startseite DESC, erstellt, rowid",
    )
    .fetch_all(&mut *c)
    .await?;
    Ok(zeilen
        .into_iter()
        .map(|(id, titel, slug, beschreibung, start, revision, schutz, bloecke, gliederung)| Seite {
            id, titel, slug: if start { "/".into() } else { format!("/{slug}") }, beschreibung, revision,
            schutz: Schutz { aktiv: schutz.is_some(), hash: schutz }, bloecke, gliederung,
        })
        .collect())
}

/// Seiten und Beiträge einer Fassung (`inhalte::veroeffentlichte_texte`): Texte, die dort Seiten
/// sind, werden Seiten (die Startseite unter `/`, sonst `/<slug>`); die anderen sind die Beiträge.
/// Die Seiten stehen wie im Entwurf ([`seiten_laden`]): die Startseite zuerst, dann die älteste.
/// Nach dem Datum der Veröffentlichung geordnet, zeigte die Website ohne eigene Reihenfolge des
/// Menüs eine andere Folge als die Bearbeitung, und bei gleicher Zeit entschied die Kennung.
async fn inhalte_laden(z: &Status, fassung: crate::inhalte::Fassung) -> Ergebnis<(Vec<Seite>, Vec<crate::inhalte::VeroeffentlichterText>)> {
    let (seiten, mut texte): (Vec<_>, Vec<_>) = crate::inhalte::veroeffentlichte_texte(z, fassung).await?.into_iter().partition(|t| t.seite.is_some());
    let folge: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM texte ORDER BY erstellt, rowid").fetch_all(&z.db).await?;
    let rang: HashMap<Uuid, usize> = folge.into_iter().enumerate().map(|(i, id)| (id, i)).collect();
    let mut seiten: Vec<Seite> = seiten
        .into_iter()
        .map(|t| Seite {
            id: t.id, titel: t.titel, slug: if t.seite == Some(true) { "/".into() } else { format!("/{}", t.slug) }, beschreibung: t.beschreibung,
            revision: t.revision, schutz: Schutz { aktiv: t.schutz.is_some(), hash: t.schutz.map(|s| s.hash) }, bloecke: t.bloecke,
            gliederung: t.gliederung,
        })
        .collect();
    seiten.sort_by_key(|s| (!s.ist_start(), rang.get(&s.id).copied().unwrap_or(usize::MAX)));
    text_slugs_ordnen(&mut texte);
    Ok((seiten, texte))
}

fn seite_fehlt() -> Fehler { Fehler::nicht_gefunden("Diese Seite gibt es nicht (mehr).") }

/// Die neueste Veröffentlichung: (Nummer, Zeitpunkt, Stand). Gelesene Stände bleiben im
/// Speicher; sie ändern sich nie, deshalb genügen Datenbank, Nummer und Zeitpunkt als Schlüssel.
pub(crate) async fn letzter_stand(z: &Status) -> Ergebnis<Option<(i32, Zeitpunkt, Arc<Stand>)>> {
    let Some((nummer, erstellt)) = letzter_kopf(&z.db).await? else { return Ok(None) };
    Ok(Some((nummer, erstellt, stand_laden(z, nummer, erstellt).await?)))
}

/// Nummer und Zeitpunkt der neuesten Veröffentlichung, ohne ihren Inhalt zu lesen.
async fn letzter_kopf<'e, E: sqlx::SqliteExecutor<'e>>(c: E) -> Ergebnis<Option<(i32, Zeitpunkt)>> {
    Ok(sqlx::query_as("SELECT nummer, erstellt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_optional(c).await?)
}

type Zwischenspeicher = Mutex<HashMap<PathBuf, (i32, Zeitpunkt, Arc<Stand>)>>;

pub(crate) async fn stand_laden(z: &Status, nummer: i32, erstellt: Zeitpunkt) -> Ergebnis<Arc<Stand>> {
    static SPEICHER: OnceLock<Zwischenspeicher> = OnceLock::new();
    let speicher = SPEICHER.get_or_init(|| Mutex::new(HashMap::new()));
    let schluessel = z.konfig.datenbank();
    if let Ok(m) = speicher.lock() {
        if let Some((n, e, s)) = m.get(&schluessel) {
            if *n == nummer && *e == erstellt { return Ok(s.clone()); }
        }
    }
    let inhalt: Value = sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen WHERE nummer = $1").bind(nummer).fetch_one(&z.db).await?;
    let stand: Stand = stand::lesen(inhalt).map_err(|e| {
        tracing::error!("Veröffentlichung {nummer} ist nicht lesbar: {e}");
        Fehler::intern("Die veröffentlichte Website ist nicht lesbar.")
    })?;
    let stand = Arc::new(stand);
    if let Ok(mut m) = speicher.lock() {
        m.insert(schluessel, (nummer, erstellt, stand.clone()));
    }
    Ok(stand)
}

// ------------------------------------------------------------ Prüfen

/// Adressen, die keine Seite haben darf: Bereiche von Publisher und die Sprachvorsätze.
/// Ab 1.0.0 dazu `seite`, `suche` und `einbettung`: Pfade der statischen Website (docs/UMBAU.md 12.2).
pub const RESERVIERT: [&str; 16] = ["beitraege", "kategorie", "tag", "medien", "theme", "admin", "api", "setup", "gesund", "de", "en", "fr", "es", "seite", "suche", "einbettung"];

/// Die Adresse einer Seite (`text_website_setzen`), ohne `/` davor: Kleinbuchstaben, Ziffern und
/// Bindestriche. `/` allein ist keine Adresse, sondern die Startseite; reservierte nimmt keine.
pub fn seitenadresse_pruefen(roh: &str) -> Ergebnis<String> {
    let teil = roh.trim().trim_matches('/');
    let s = if teil.is_empty() { String::new() } else { crate::inhalte::texte::slug_aus(teil) };
    let fehler = |t: String| Fehler::ungueltig(t).mit_details(json!({ "feld": "adresse" }));
    if s.is_empty() { return Err(fehler("Diese Adresse ist nicht möglich. Bitte verwende Buchstaben, Ziffern oder Bindestriche.".into())); }
    if RESERVIERT.contains(&s.as_str()) { return Err(fehler(format!("Die Adresse „/{s}“ ist für Publisher reserviert."))); }
    Ok(s)
}

fn beschreibung_pruefen(b: &str) -> Ergebnis<String> {
    let b = crate::inhalte::eingabe::text_bereinigen(b);
    let b = b.trim();
    if b.chars().count() > 500 { return Err(Fehler::ungueltig("Die Beschreibung ist zu lang (höchstens 500 Zeichen).")); }
    Ok(b.to_string())
}

/// Adresse der Website, wie die Oberfläche sie zeigt: Host ohne Schema und ohne `/` am Ende.
fn adresse_pruefen(a: &str) -> Ergebnis<String> {
    let a = a.trim();
    let a = a.strip_prefix("https://").or_else(|| a.strip_prefix("http://")).unwrap_or(a).trim_end_matches('/').to_lowercase();
    if a.len() > 253 || !a.chars().all(|c| c.is_ascii_alphanumeric() || ".-:".contains(c)) {
        return Err(Fehler::ungueltig("Bitte gib die Adresse als Domain an, z. B. beispiel.example.org."));
    }
    Ok(a)
}

fn grund_json(g: &Grunddaten) -> Value {
    json!({
        "name": g.name, "sprache": g.sprache, "adresse": g.adresse, "beschreibung": g.beschreibung, "theme": g.theme, "farben": g.farben, "blog": g.blog,
        "design": g.design,
        "schriften": schriften::fuer_oberflaeche(),
    })
}

// ------------------------------------------------------------ Lesen

/// `website_lesen {fassung?}`: der Entwurf, mit `fassung: "veroeffentlicht"` der feste Stand.
async fn website_lesen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let fassung: Option<String> = arg_opt(a, "fassung")?;
    let mut c = k.z.db.acquire().await?;
    let e = einstellungen_laden(&mut c).await?;
    let kopf = letzter_kopf(&mut *c).await?;
    let mut v = grund_json(&e.grund);
    v["zugriff"] = json!(e.zugriff);
    v["zugriffPasswort"] = json!(e.zugriff_hash.is_some());
    v["zugriffName"] = json!(e.zugriff_name);
    v["publisherHinweis"] = json!(e.publisher_hinweis);
    let wartung = optionen_lesen(&mut c).await?;
    for f in ["wartung", "wartungText"] { v[f] = wartung[f].clone(); }
    v["standardseitenOffen"] = json!(standardseiten_offen(&mut c).await?);
    v["favicon"] = favicon::zustand(&k.z.db).await?;
    v["angaben"] = angaben::laden(&mut c).await?.json();
    v["veroeffentlicht"] = json!(kopf.map(|l| l.1));
    v["nummer"] = json!(kopf.map(|l| l.0));
    // Ab 0.2.0: die Themes mit Namen, Gestaltungen und Optionen (statt Listen in der Oberfläche),
    // dazu die Adresse der Vorschau des Entwurfs mit dem Renderer der Website.
    v["themes"] = themes::fuer_oberflaeche();
    v["vorschau"] = json!(format!("{}{}", k.z.konfig.herkunft.vorschau, vorschau::ADRESSE));
    v["vorschauWebsite"] = json!(k.z.konfig.herkunft.vorschau);
    match fassung.as_deref() {
        None | Some("entwurf") => {
            let seiten = seiten_laden(&mut c).await?;
            v["seiten"] = Value::Array(seiten.iter().map(Seite::fuer_oberflaeche).collect());
            v["aufbau"] = aufbau::oberflaeche(&mut c).await?;
        }
        Some("veroeffentlicht") => match &letzter_stand(&k.z).await? {
            // Die veröffentlichte Fassung zeigt Gestaltung und Seiten des festen Stands.
            Some((_, _, st)) => {
                let mut w = grund_json(&st.website);
                for f in ["zugriff", "zugriffPasswort", "zugriffName", "publisherHinweis", "wartung", "wartungText", "standardseitenOffen", "favicon", "angaben", "veroeffentlicht", "nummer", "themes", "vorschau", "vorschauWebsite"] { w[f] = v[f].clone(); }
                w["seiten"] = Value::Array(st.seiten.iter().map(Seite::fuer_oberflaeche).collect());
                w["texte"] = json!(st.texte.iter().map(|t| t.id).collect::<Vec<_>>());
                w["aufbau"] = aufbau::oberflaeche_stand(st);
                v = w;
            }
            None => {
                v["seiten"] = json!([]);
                v["texte"] = json!([]);
                v["aufbau"] = json!({ "menue": [], "rahmen": {}, "pflicht": [] });
            }
        },
        Some(_) => return Err(Fehler::ungueltig("Unbekannte Fassung.")),
    }
    Ok(v)
}

// ------------------------------------------------------------ Grunddaten, Gestaltung, Blog

/// Merkt die Änderung an den Einstellungen der Website (in der schreibenden Transaktion).
async fn einstellung_geaendert(c: &mut SqliteConnection) -> Ergebnis<()> {
    sqlx::query("UPDATE website SET geaendert = (SELECT jetzt FROM uhr) WHERE id = 1").execute(&mut *c).await?;
    Ok(())
}

async fn grunddaten_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let name: Option<String> = arg_opt(a, "name")?;
    let sprache: Option<String> = arg_opt(a, "sprache")?;
    let adresse: Option<String> = arg_opt(a, "adresse")?;
    let beschreibung: Option<String> = arg_opt(a, "beschreibung")?;
    let mut tx = db::schreiben(&k.z.db).await?;
    let mut geaendert = false;
    if let Some(n) = name {
        let n = crate::inhalte::eingabe::text_bereinigen(&n);
        let n = n.trim();
        if n.is_empty() { return Err(Fehler::ungueltig("Bitte gib der Website einen Namen.")); }
        if n.chars().count() > 120 { return Err(Fehler::ungueltig("Der Name ist zu lang (höchstens 120 Zeichen).")); }
        sqlx::query("UPDATE website SET name = $1 WHERE id = 1").bind(n).execute(&mut *tx).await?;
        geaendert = true;
    }
    if let Some(s) = sprache {
        if !stand::SPRACHEN.contains(&s.as_str()) { return Err(Fehler::ungueltig("Unbekannte Sprache.")); }
        sqlx::query("UPDATE website SET sprache = $1 WHERE id = 1").bind(&s).execute(&mut *tx).await?;
        geaendert = true;
    }
    if let Some(ad) = adresse {
        sqlx::query("UPDATE website SET adresse = $1 WHERE id = 1").bind(adresse_pruefen(&ad)?).execute(&mut *tx).await?;
        geaendert = true;
    }
    if let Some(b) = beschreibung {
        sqlx::query("UPDATE website SET beschreibung = $1 WHERE id = 1").bind(beschreibung_pruefen(&b)?).execute(&mut *tx).await?;
        geaendert = true;
    }
    if geaendert { einstellung_geaendert(&mut tx).await?; }
    let e = einstellungen_laden(&mut tx).await?;
    tx.commit().await?;
    let g = e.grund;
    Ok(json!({ "name": g.name, "sprache": g.sprache, "adresse": g.adresse, "beschreibung": g.beschreibung }))
}

/// `website_theme_setzen {theme}` → `{theme}`. Wirkt mit der nächsten Veröffentlichung.
async fn theme_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let theme: String = arg(a, "theme")?;
    if themes::definition(&theme).is_none() { return Err(Fehler::ungueltig("Unbekanntes Theme.")); }
    let mut tx = db::schreiben(&k.z.db).await?;
    sqlx::query("UPDATE website SET theme = $1 WHERE id = 1").bind(&theme).execute(&mut *tx).await?;
    einstellung_geaendert(&mut tx).await?;
    tx.commit().await?;
    Ok(json!({ "theme": theme }))
}

async fn farben_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let schema: String = arg(a, "schema")?;
    if schema != "eigen" && !stand::SCHEMATA.iter().any(|s| s.0 == schema) { return Err(Fehler::ungueltig("Unbekanntes Farbschema.")); }
    let eigene: Option<Value> = arg_opt(a, "eigene")?;
    let mut tx = db::schreiben(&k.z.db).await?;
    sqlx::query("UPDATE website SET farben_schema = $1 WHERE id = 1").bind(&schema).execute(&mut *tx).await?;
    if let Some(e) = eigene {
        for (feld, spalte) in [("hintergrund", "farbe_hintergrund"), ("text", "farbe_text"), ("akzent", "farbe_akzent")] {
            let Some(f) = e.get(feld).and_then(Value::as_str) else { continue };
            let f = f.trim().to_lowercase();
            if !stand::ist_farbe(&f) { return Err(Fehler::ungueltig("Farben bitte als #rrggbb angeben.")); }
            sqlx::query(crate::db::sql!("UPDATE website SET {spalte} = $1 WHERE id = 1")).bind(&f).execute(&mut *tx).await?;
        }
    }
    einstellung_geaendert(&mut tx).await?;
    let e = einstellungen_laden(&mut tx).await?;
    tx.commit().await?;
    Ok(json!(e.grund.farben))
}

/// `website_design_setzen {design}` → das vollständige Design. `design` nennt nur, was sich
/// ändert (`null` setzt die Vorgabe); ein unbekannter Schlüssel oder Wert ist 422 mit
/// `details.feld`. Wirkt mit der nächsten Veröffentlichung.
async fn design_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let eingabe: Value = arg(a, "design")?;
    let mut tx = db::schreiben(&k.z.db).await?;
    let neu = einstellungen_laden(&mut tx).await?.grund.design.aendern(&eingabe)?;
    sqlx::query("UPDATE website SET design = $1 WHERE id = 1").bind(serde_json::to_string(&neu)?).execute(&mut *tx).await?;
    einstellung_geaendert(&mut tx).await?;
    tx.commit().await?;
    Ok(json!(neu))
}

async fn blog_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    // `seiteId: null` heißt „kein Blog“; fehlt das Feld, bleibt die Blogseite.
    let seite_feld = a.get("seiteId").or_else(|| a.get("seite_id"));
    let layout: Option<String> = arg_opt(a, "layout")?;
    let mut tx = db::schreiben(&k.z.db).await?;
    if let Some(f) = seite_feld {
        let id = match f {
            Value::Null => None,
            Value::String(s) => {
                let id = Uuid::parse_str(s).map_err(|_| Fehler::nicht_gefunden("Diese Seite gibt es nicht (mehr)."))?;
                let da: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE id = $1 AND ort = 'seite' AND geloescht_am IS NULL)").bind(id).fetch_one(&mut *tx).await?;
                if !da { return Err(seite_fehlt()); }
                Some(id)
            }
            _ => return Err(Fehler::ungueltig("Das Argument seiteId hat nicht die erwartete Form.")),
        };
        sqlx::query("UPDATE website SET blog_seite = $1 WHERE id = 1").bind(id).execute(&mut *tx).await?;
    }
    if let Some(l) = layout {
        if !stand::LAYOUTS.contains(&l.as_str()) { return Err(Fehler::ungueltig("Unbekanntes Layout.")); }
        sqlx::query("UPDATE website SET blog_layout = $1 WHERE id = 1").bind(&l).execute(&mut *tx).await?;
    }
    einstellung_geaendert(&mut tx).await?;
    let e = einstellungen_laden(&mut tx).await?;
    tx.commit().await?;
    Ok(json!(e.grund.blog))
}

// ------------------------------------------------------------ Veröffentlichung

async fn veroeffentlichung_stand(k: &Kontext) -> Ergebnis<Value> {
    let z = &k.z;
    let (seiten, texte) = inhalte_laden(z, crate::inhalte::Fassung::Website).await?;
    let mut c = z.db.acquire().await?;
    let e = einstellungen_laden(&mut c).await?;
    let wartung = optionen_lesen(&mut c).await?["wartung"].clone();
    let letzte = letzter_stand(z).await?;
    let mut aenderungen = stand::aenderungen(letzte.as_ref().map(|l| l.2.as_ref()), &e.grund, &seiten, &texte);
    // Kopfmenü und Kopf und Fuß, wie die nächste Veröffentlichung sie enthielte.
    let naechster = aufbau::projizieren(&mut c, &seiten).await?;
    aenderungen.extend(stand::aenderungen_aufbau(letzte.as_ref().map(|l| l.2.as_ref()), &naechster));
    let pflicht = aufbau::pflicht(&mut c).await?;
    // Das Favicon gegen einen Stand, der es führt (ab Format 6).
    if let Some(alt) = letzte.as_ref().map(|l| l.2.as_ref()).filter(|s| s.mit_einstellungen()) {
        if alt.favicon != favicon::entwurf(&mut c).await?.map(|f| f.0) { aenderungen.push(json!({ "art": "favicon" })); }
    }
    drop(c);
    // Geplante Beiträge (`geplant`): Ein neuer Text nennt seinen Zeitpunkt, und die Übersicht den
    // nächsten, der erscheint. `inVeroeffentlichung`: Die letzte Veröffentlichung enthält ihn
    // schon; sonst erscheint er erst, wenn vorher veröffentlicht wird.
    let jetzt = Zeitpunkt::jetzt();
    let geplante: Vec<&crate::inhalte::VeroeffentlichterText> = texte.iter().filter(|t| t.veroeffentlicht_am > jetzt).collect();
    for gruppe in aenderungen.iter_mut().filter(|a| a["art"] == "texte") {
        let Some(liste) = gruppe["texte"].as_array_mut() else { continue };
        for a in liste.iter_mut().filter(|a| a["aenderung"] == "neu") {
            if let Some(t) = geplante.iter().find(|t| a["textId"] == json!(t.id)) { a["erscheintAm"] = json!(t.veroeffentlicht_am); }
        }
    }
    let wartend = match &letzte {
        Some((_, erstellt, s)) => geplant::plan(z, s, *erstellt, jetzt).await?.wartend,
        None => BTreeMap::new(),
    };
    let naechster = geplante.iter().min_by_key(|t| t.veroeffentlicht_am).map(|t| {
        json!({ "id": t.id, "titel": t.titel, "erscheintAm": t.veroeffentlicht_am, "inVeroeffentlichung": wartend.contains_key(&t.id) })
    });
    Ok(json!({
        "zuletzt": letzte.as_ref().map(|l| l.1),
        "nummer": letzte.as_ref().map(|l| l.0),
        "zugriff": e.zugriff,
        "zugriffPasswort": e.zugriff_hash.is_some(),
        "zugriffName": e.zugriff_name,
        "wartung": wartung,
        "aenderungen": aenderungen,
        "texte": wartende_texte(z).await?,
        "pflicht": pflicht,
        "ausgabe": crate::statik::lage(z).await?,
        "geplant": { "anzahl": geplante.len(), "naechster": naechster },
        "frueher": wiederherstellen::frueher(z).await?,
    }))
}

/// Die Texte, für die „Veröffentlichen“ etwas täte (ab Etappe 1 von docs/VEREINFACHUNG.md): der
/// Wunsch des Texts gegen seine Website-Fassung, je `{textId, titel, aenderung, zurueckgehalten,
/// erscheintAm?}`. Das Fenster „Veröffentlichen“ zeigt sie mit Häkchen.
async fn wartende_texte(z: &Status) -> Ergebnis<Vec<Value>> {
    Ok(crate::inhalte::texte_liste(z).await?.into_iter().filter_map(|k| {
        let aenderung = k.website_aenderung?;
        let mut t = json!({ "textId": k.id, "titel": k.titel, "aenderung": aenderung, "zurueckgehalten": k.zurueckgehalten });
        if let Some(am) = k.geplant_am.filter(|_| k.status.planbar && aenderung != "entfernen") { t["erscheintAm"] = json!(am); }
        Some(t)
    }).collect())
}

/// Text-Slugs müssen als Pfadteil taugen und eindeutig sein; sonst aus dem Titel bilden.
fn text_slugs_ordnen(texte: &mut [crate::inhalte::VeroeffentlichterText]) {
    let mut vergeben: Vec<String> = Vec::new();
    for t in texte.iter_mut() {
        let mut s = stand::slug_aus(&t.slug);
        if s.is_empty() { s = stand::slug_aus(&t.titel); }
        if s.is_empty() { s = t.id.simple().to_string(); }
        let basis = s.clone();
        let mut n = 2;
        while vergeben.contains(&s) {
            s = format!("{basis}-{n}");
            n += 1;
        }
        vergeben.push(s.clone());
        t.slug = s;
    }
}

/// Wie die Medien einer möglichen Veröffentlichung dastehen.
struct Medienpruefung {
    /// Medien, die sie enthalten wird (nur Bilder): (öffentlich, nur diese geschützten Seiten
    /// und, ab 0.4.0, geschützten Beiträge).
    enthalten: BTreeMap<Uuid, (bool, Vec<Uuid>)>,
    /// Was nicht hineinkommt und warum (für den Bericht).
    warnungen: Vec<String>,
}

/// Prüft, welche Medien Seiten und Texte verwenden: Nur Bilder kommen in eine Veröffentlichung.
async fn medien_pruefen(z: &Status, seiten: &[Seite], texte: &[crate::inhalte::VeroeffentlichterText]) -> Ergebnis<Medienpruefung> {
    struct Nutzung {
        oeffentlich: bool,
        geschuetzt: Vec<Uuid>,
        wo: String,
    }
    let mut nutzung: BTreeMap<Uuid, Nutzung> = BTreeMap::new();
    for s in seiten {
        for id in stand::medien_der_textbloecke(&[], &s.bloecke) {
            let n = nutzung.entry(id).or_insert_with(|| Nutzung { oeffentlich: false, geschuetzt: Vec::new(), wo: format!("der Seite „{}“", s.titel) });
            if s.schutz.aktiv { n.geschuetzt.push(s.id); } else { n.oeffentlich = true; }
        }
    }
    for t in texte {
        for id in stand::medien_des_textes(t) {
            let n = nutzung.entry(id).or_insert_with(|| Nutzung { oeffentlich: false, geschuetzt: Vec::new(), wo: format!("dem Text „{}“", t.titel) });
            // Ein geschützter Beitrag (ab 0.4.0) macht sein Bild nicht öffentlich: Es gibt es nur
            // mit Zugang zu ihm (oder öffentlich, wenn es auch ungeschützt verwendet wird).
            if t.geschuetzt() {
                if !n.geschuetzt.contains(&t.id) { n.geschuetzt.push(t.id); }
            } else {
                n.oeffentlich = true;
            }
        }
    }
    let ids: Vec<Uuid> = nutzung.keys().copied().collect();
    let angaben: BTreeMap<Uuid, crate::medien::Angaben> = crate::medien::angaben(z, &ids).await?.into_iter().map(|a| (a.id, a)).collect();
    let mut p = Medienpruefung { enthalten: BTreeMap::new(), warnungen: Vec::new() };
    for (id, n) in nutzung {
        let Some(a) = angaben.get(&id).filter(|a| !a.papierkorb) else {
            p.warnungen.push(format!("Ein Medium aus {} ist nicht verfügbar und fehlt in der Veröffentlichung.", n.wo));
            continue;
        };
        if !crate::medien::ist_bild(&a.typ) {
            p.warnungen.push(format!("Die Datei „{}“ aus {} ist kein Bild und erscheint nicht auf der Website.", a.name, n.wo));
            continue;
        }
        p.enthalten.insert(id, (n.oeffentlich, if n.oeffentlich { Vec::new() } else { n.geschuetzt }));
    }
    Ok(p)
}

/// Baut aus dem aktuellen Entwurf und den veröffentlichten Texten eine neue, unveränderliche
/// Veröffentlichung. Fehlende Medien verhindern sie nicht; sie stehen als Warnung im Bericht,
/// ebenso Dateien, die keine Bilder sind (sie werden nie veröffentlicht).
pub(crate) async fn veroeffentlichung_erstellen(z: &Status) -> Ergebnis<(i32, Zeitpunkt, Stand)> {
    // Die Sperre ordnet gleichzeitige Veröffentlichungen nacheinander (fortlaufende Nummern) und
    // hält das Aufräumen der öffentlichen Ablage fern, bis die neue Veröffentlichung steht.
    let sperre = aufraeumen::ablage_sperren(z).await;
    // Seiten und Beiträge sind Texte in ihrer Website-Fassung.
    let (seiten, mut texte) = inhalte_laden(z, crate::inhalte::Fassung::Website).await?;
    // Den Entwurf liest eine Transaktion, die nur liest: ein fester Stand, auch wenn nebenher
    // jemand speichert. Geschrieben wird erst ganz am Ende (`db::schreiben`), denn die
    // öffentlichen Dateien der Bilder entstehen dazwischen über eigene Verbindungen, und SQLite
    // kennt nur einen Schreiber.
    let mut entwurf_lesen = z.db.begin().await?;
    let e = einstellungen_laden(&mut entwurf_lesen).await?;
    let favicon_entwurf = favicon::entwurf(&mut entwurf_lesen).await?;
    // Geschützte Inhalte gehen nur verschlüsselt hinaus (E12): ohne Schlüssel keine Veröffentlichung.
    crate::statik::schutz_pruefen(z, &seiten, &texte).await?;

    let pruefung = medien_pruefen(z, &seiten, &texte).await?;

    let mut warnungen = pruefung.warnungen;
    for s in &seiten {
        for b in s.bloecke() {
            if let Some(name) = b.get("daten").and_then(stand::unverknuepftes_bild) {
                warnungen.push(format!("Das Bild „{name}“ auf der Seite „{}“ verweist auf keine hochgeladene Datei und erscheint als leere Fläche.", s.titel));
            }
        }
    }
    let mut medien = BTreeMap::new();
    for (id, (oeffentlich, geschuetzt)) in pruefung.enthalten {
        match crate::medien::fuer_veroeffentlichung(z, id).await {
            Ok(k) => {
                // Die Beschreibung ist in der Bibliothek zugleich der Alternativtext; der
                // Bildausschnitt wird wie alles andere erst mit der Veröffentlichung öffentlich.
                let angaben: Option<(String, Option<i64>, Option<i64>)> = sqlx::query_as("SELECT beschreibung, fokus_x, fokus_y FROM medien WHERE id = $1").bind(id).fetch_optional(&z.db).await.ok().flatten();
                let (alt, fx, fy) = angaben.unwrap_or_default();
                let fokus = match (fx, fy) {
                    (Some(x), Some(y)) => Some(stand::Fokus { x: x.clamp(0, 100) as u8, y: y.clamp(0, 100) as u8 }),
                    _ => None,
                };
                // Die Abmessungen (wie angezeigt) kommen aus dem Kopf der öffentlichen Datei; es
                // gibt nur diese eine Datei je Bild, keine kleineren Größen.
                medien.insert(id, Medium { sha256: k.sha256, typ: k.typ, name: k.name, alt: alt.trim().chars().take(300).collect(), nur_geschuetzt: if oeffentlich { Vec::new() } else { geschuetzt }, breite: Some(k.breite), hoehe: Some(k.hoehe), fokus });
            }
            Err(f) => {
                tracing::warn!("Medium {id} nicht veröffentlicht: {}", f.text);
                // Mit Namen, damit klar ist, welches Bild fehlt und was zu tun ist (die Meldung
                // sagt es, etwa: zu groß oder mit PHP-Code).
                let name: Option<String> = sqlx::query_scalar("SELECT name FROM medien WHERE id = $1").bind(id).fetch_optional(&z.db).await.ok().flatten();
                warnungen.push(match name {
                    Some(n) => format!("Das Bild „{n}“ fehlt in der Veröffentlichung. {}", f.text),
                    None => format!("Ein Bild ist nicht verfügbar und fehlt in der Veröffentlichung ({}).", f.text),
                });
            }
        }
    }
    // Einbettungen verlinken in ihrem Hinweis die Datenschutzerklärung; ohne eine solche Seite
    // fehlt der Link (der Hinweis selbst bleibt).
    let hat_einbettung = seiten.iter().any(|s| s.bloecke().iter().any(|b| b["art"] == "einbettung"))
        || texte.iter().any(|t| t.bloecke.as_array().is_some_and(|a| a.iter().any(|b| b["art"] == "einbettung")));
    // Texte nennen nur Medien, die die Veröffentlichung enthält.
    for t in texte.iter_mut() {
        t.medien.retain(|m| medien.contains_key(m));
    }
    // Kopfmenü und Kopf und Fuß nur mit Seiten, die dieser Stand enthält.
    let neu = aufbau::projizieren(&mut entwurf_lesen, &seiten).await?;
    entwurf_lesen.rollback().await?;
    // Die Datenschutzerklärung kommt aus Kopf und Fuß, sonst aus einer Seite wie /datenschutz.
    if hat_einbettung && neu.rahmen.datenschutz.is_none() && darstellung::datenschutz_seite(&seiten).is_none() {
        warnungen.push("Die Website bettet Inhalte anderer Anbieter ein (erst nach einem Klick). Lege unter Website › Angaben die Datenschutzerklärung an, damit der Hinweis vor dem Laden auf sie verweist.".to_string());
    }

    let stand = Stand {
        format: stand::FORMAT, website: e.grund, seiten, texte, medien, warnungen,
        kopfmenue: neu.kopfmenue, rahmen: neu.rahmen,
        favicon: favicon_entwurf.as_ref().map(|f| f.0.clone()),
    };
    let inhalt = serde_json::to_value(&stand)?;
    let mut tx = db::schreiben(&z.db).await?;
    if let Some((f, daten)) = &favicon_entwurf { favicon::ablegen(&mut tx, f, daten).await?; }
    let letzte = letzter_kopf(&mut *tx).await?;
    let vorher = match letzte {
        Some((n, e)) => Some(stand_laden(z, n, e).await?),
        None => None,
    };
    let nummer = letzte.map_or(1, |(n, _)| n + 1);
    let erstellt: Zeitpunkt = sqlx::query_scalar("INSERT INTO veroeffentlichungen (nummer, inhalt) VALUES ($1, $2) RETURNING erstellt")
        .bind(nummer)
        .bind(&inhalt)
        .fetch_one(&mut *tx)
        .await?;
    // Paket E: Website-Achse und Verlauf je betroffenem Text.
    crate::inhalte::nach_veroeffentlichung(&mut tx, vorher.as_deref(), &stand, nummer).await?;
    tx.commit().await?;
    drop(sperre);
    // Schlüssel von Inhalten, die nicht mehr geschützt hinausgehen und es im Entwurf nicht sind.
    crate::statik::schluessel_aufraeumen(z).await;
    // Was die neue Veröffentlichung nicht mehr braucht, verlässt die öffentliche Ablage sofort.
    if let Err(f) = aufraeumen::ablage_aufraeumen(z).await { tracing::warn!("Öffentliche Ablage: {}", f.text); }
    // Die statische Website (docs/UMBAU.md 12.2). Scheitert der Bau, gilt die Veröffentlichung
    // trotzdem; die Ausgabe ist dann veraltet (`statik::lage`).
    crate::statik::nachziehen(z).await;
    Ok((nummer, erstellt, stand))
}

/// Vor dem Übernehmen der Wünsche: woran die Veröffentlichung danach scheitern würde. Die
/// Übernahme und die Veröffentlichung sind zwei Schritte (zwischen ihnen entstehen die
/// öffentlichen Dateien der Bilder über eigene Verbindungen, und SQLite kennt nur einen
/// Schreiber); bräche der zweite an einem geschützten Inhalt ohne Passwort ab
/// (`statik::schutz_pruefen`), stünden die Wünsche schon als Website-Fassung da, ohne
/// veröffentlicht zu sein, und ließen sich nicht mehr zurückhalten. Geprüft wird, was die
/// Übernahme ergäbe: der Wunsch jedes Texts, für die zurückgehaltenen ihre Website-Fassung.
async fn vorab_pruefen(z: &Status, zurueckhalten: &[Uuid]) -> Ergebnis<()> {
    let (mut seiten, mut texte) = inhalte_laden(z, crate::inhalte::Fassung::Wunsch).await?;
    if !zurueckhalten.is_empty() {
        seiten.retain(|s| !zurueckhalten.contains(&s.id));
        texte.retain(|t| !zurueckhalten.contains(&t.id));
        let (s, t) = inhalte_laden(z, crate::inhalte::Fassung::Website).await?;
        seiten.extend(s.into_iter().filter(|s| zurueckhalten.contains(&s.id)));
        texte.extend(t.into_iter().filter(|t| zurueckhalten.contains(&t.id)));
    }
    // Ohne Startseite stünde unter der Adresse der Website nichts.
    if !seiten.iter().any(Seite::ist_start) {
        return Err(Fehler::neu(axum::http::StatusCode::CONFLICT, "keine_startseite", "Die Website hat noch keine Startseite. Lege unter Website › Seiten eine an, oder mache dort eine Seite zur Startseite."));
    }
    crate::statik::schutz_pruefen(z, &seiten, &texte).await
}

/// `website_veroeffentlichen {zurueckhalten?, warten?, versatzMinuten?}`: übernimmt jeden Text,
/// für den etwas wartet, außer denen in `zurueckhalten` (Kennungen; sie bleiben zurückgehalten),
/// veröffentlicht, baut und lädt, wenn ein Webspace eingerichtet ist, die neue Website hoch: im
/// Hintergrund oder mit `warten` bis zum Ende. `versatzMinuten`: der Versatz der Ortszeit zur UTC
/// (`texte::versatz_aus`; fehlt er, 0) für Beiträge, die dabei ihr Datum von jetzt bekommen.
async fn veroeffentlichen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let warten: bool = crate::befehle::arg_opt(a, "warten")?.unwrap_or(false);
    let zurueckhalten: Vec<Uuid> = crate::befehle::arg_opt::<Vec<String>>(a, "zurueckhalten")?.unwrap_or_default().iter()
        .map(|x| Uuid::parse_str(x.trim()).map_err(|_| Fehler::ungueltig("Unbekannter Text in „zurueckhalten“.").mit_details(json!({ "feld": "zurueckhalten" }))))
        .collect::<Ergebnis<_>>()?;
    let versatz = crate::inhalte::texte::versatz_aus(a)?.unwrap_or(0);
    vorab_pruefen(&k.z, &zurueckhalten).await?;
    crate::inhalte::wuensche_uebernehmen(&k.z, &zurueckhalten, versatz).await?;
    let (nummer, erstellt, stand) = veroeffentlichung_erstellen(&k.z).await?;
    let hochladen = crate::schaufenster::nach_veroeffentlichen(&k.z, warten).await?;
    let zugriff: String = sqlx::query_scalar("SELECT zugriff FROM website WHERE id = 1").fetch_one(&k.z.db).await?;
    let pflicht = {
        let mut c = k.z.db.acquire().await?;
        aufbau::pflicht(&mut c).await?
    };
    Ok(json!({
        "zuletzt": erstellt,
        "nummer": nummer,
        "zugriff": zugriff,
        "aenderungen": [],
        "texte": wartende_texte(&k.z).await?,
        "pflicht": pflicht,
        "bericht": { "seiten": stand.seiten.len(), "texte": stand.texte.len(), "medien": stand.medien.len(), "warnungen": stand.warnungen },
        "ausgabe": crate::statik::lage(&k.z).await?,
        "hochladen": hochladen,
    }))
}

/// Höchstlänge des Passworts der ganzen Website in Bytes: bcrypt liest nicht mehr. Ein längeres
/// wäre nur scheinbar stärker.
const ZUGRIFF_BYTES: usize = 72;

/// Prüft den Anmeldenamen für das Passwort der ganzen Website (`.htpasswd`): 1 bis 64 Zeichen aus
/// Buchstaben ohne Umlaute, Ziffern, `.`, `_` und `-` (wie die Spalte `website.zugriff_name`).
fn zugriff_name_pruefen(n: &str) -> Ergebnis<String> {
    let n = n.trim();
    if n.is_empty() || n.len() > 64 || !n.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)) {
        return Err(Fehler::ungueltig("Der Anmeldename braucht 1 bis 64 Zeichen: Buchstaben ohne Umlaute, Ziffern, Punkt, Unterstrich oder Bindestrich.").mit_details(json!({ "feld": "name" })));
    }
    Ok(n.to_string())
}

/// Das Passwort der ganzen Website als bcrypt-Hash mit Kosten 12 und der Kennung `$2y$`, wie
/// Apache und LiteSpeed ihn in `.htpasswd` lesen (E13). Bewusst teuer; neben den Threads der
/// Laufzeit.
async fn zugriff_hashen(pw: zeroize::Zeroizing<String>) -> Ergebnis<String> {
    tokio::task::spawn_blocking(move || bcrypt::hash_with_result(pw.as_bytes(), 12).map(|h| h.format_for_version(bcrypt::Version::TwoY)))
        .await
        .map_err(|_| Fehler::intern("Das Passwort ließ sich nicht sichern."))?
        .map_err(|_| Fehler::intern("Das Passwort ließ sich nicht sichern."))
}

/// `website_zugriff_setzen {zugriff, passwort?, name?}`: Passwort für die ganze Website (E13). Es
/// wirkt mit dem nächsten Bau der statischen Website (`.htaccess`, `publisher/.htpasswd`).
async fn zugriff_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let zugriff: String = arg(a, "zugriff")?;
    if !["oeffentlich", "passwort"].contains(&zugriff.as_str()) { return Err(Fehler::ungueltig("Unbekannter Zugriff.")); }
    let passwort: Option<String> = arg_opt(a, "passwort")?;
    let name = arg_opt::<String>(a, "name")?.map(|n| zugriff_name_pruefen(&n)).transpose()?;
    let neuer_hash = match passwort.filter(|p| !p.is_empty()).map(zeroize::Zeroizing::new) {
        Some(p) => {
            crate::statik::verschluesselung::passwort_regel(&p)?;
            if p.len() > ZUGRIFF_BYTES {
                return Err(Fehler::ungueltig(format!("Das Passwort für die ganze Website darf höchstens {ZUGRIFF_BYTES} Bytes lang sein (mit Umlauten und Sonderzeichen sind das weniger Zeichen).")).mit_details(json!({ "feld": "passwort" })));
            }
            Some(zugriff_hashen(p).await?)
        }
        None => None,
    };
    // Cloudflare Pages könnte das Passwort nicht verlangen; was dort schon steht, bliebe offen.
    if zugriff == "passwort" && crate::schaufenster::cloudflare::zeile(&k.z).await?.is_some() { return Err(crate::schaufenster::cloudflare::mit_passwort()); }
    let mut tx = db::schreiben(&k.z.db).await?;
    let vorhanden: Option<String> = sqlx::query_scalar("SELECT zugriff_hash FROM website WHERE id = 1").fetch_one(&mut *tx).await?;
    if zugriff == "passwort" && neuer_hash.is_none() && vorhanden.is_none() {
        return Err(Fehler::ungueltig("Für den Passwortschutz der ganzen Website fehlt noch ein Passwort.").mit_details(json!({ "feld": "passwort" })));
    }
    sqlx::query("UPDATE website SET zugriff = $1, zugriff_hash = COALESCE($2, zugriff_hash), zugriff_name = COALESCE($3, zugriff_name), geaendert = (SELECT jetzt FROM uhr) WHERE id = 1")
        .bind(&zugriff)
        .bind(&neuer_hash)
        .bind(&name)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    crate::schaufenster::nachziehen(&k.z).await;
    veroeffentlichung_stand(k).await
}

async fn optionen_lesen(c: &mut SqliteConnection) -> Ergebnis<Value> {
    let (hinweis, an, text): (bool, bool, String) = sqlx::query_as("SELECT publisher_hinweis, wartung, wartung_text FROM website WHERE id = 1").fetch_one(&mut *c).await?;
    Ok(json!({ "publisherHinweis": hinweis, "wartung": an, "wartungText": text }))
}

/// `website_optionen_setzen {publisherHinweis?, wartung?, wartungText?}` → alle drei: Optionen der
/// Website, die sofort wirken. `wartung` schaltet den Wartungsmodus ([`wartung`]), `wartungText` ist
/// der eigene Satz dazu (leer: der vorgegebene).
async fn optionen_setzen(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let hinweis: Option<bool> = arg_opt(a, "publisherHinweis")?;
    let an: Option<bool> = arg_opt(a, "wartung")?;
    let text = arg_opt::<String>(a, "wartungText")?.map(|t| wartung::text_pruefen(&t)).transpose()?;
    let mut tx = db::schreiben(&k.z.db).await?;
    if let Some(h) = hinweis {
        sqlx::query("UPDATE website SET publisher_hinweis = $1, geaendert = (SELECT jetzt FROM uhr) WHERE id = 1").bind(h).execute(&mut *tx).await?;
    }
    if an.is_some() || text.is_some() {
        sqlx::query("UPDATE website SET wartung = COALESCE($1, wartung), wartung_text = COALESCE($2, wartung_text), geaendert = (SELECT jetzt FROM uhr) WHERE id = 1").bind(an).bind(text).execute(&mut *tx).await?;
    }
    let neu = optionen_lesen(&mut tx).await?;
    tx.commit().await?;
    crate::schaufenster::nachziehen(&k.z).await;
    Ok(neu)
}

// ------------------------------------------------------------ Einrichtung

/// Für eine neue Website: Grunddaten setzen mit dem Standard-Theme „Sentimental“ im Farbschema
/// „klar“ (ab 0.14.0; vorher „Blatt“ und „papier“). Mit `seiten` auch die ersten Seiten
/// (Startseite, Blog, Über mich, Kontakt; ab Etappe 2c als Texte mit Ort
/// `seite`, gleich in der Website-Fassung) und danach Veröffentlichung 1, damit die Website sofort
/// mit einer freundlichen ersten Seite erreichbar ist. Ohne `seiten` (ab 1.0.0 bei der Einrichtung:
/// Publisher beginnt als Schreibwerkstatt mit ausgeschalteter Website) kommen beide erst auf Wunsch
/// ([`standardseiten_anlegen`]).
pub async fn grundeinstellungen(z: &Status, name: &str, sprache: &str, adresse: Option<&str>, beschreibung: Option<&str>, seiten: bool) -> Ergebnis<()> {
    let name = crate::inhalte::eingabe::text_bereinigen(name);
    let name = name.trim();
    if name.is_empty() { return Err(Fehler::ungueltig("Bitte gib der Website einen Namen.")); }
    if name.chars().count() > 120 { return Err(Fehler::ungueltig("Der Name ist zu lang (höchstens 120 Zeichen).")); }
    let sprache = if stand::SPRACHEN.contains(&sprache) { sprache } else { "de" };
    let adresse = adresse_pruefen(adresse.unwrap_or(""))?;
    let beschreibung = beschreibung_pruefen(beschreibung.unwrap_or(""))?;
    let schema = stand::SCHEMATA.iter().find(|s| s.0 == themes::STANDARD_SCHEMA).copied().unwrap_or(stand::SCHEMATA[0]);

    let mut tx = db::schreiben(&z.db).await?;
    sqlx::query(
        "UPDATE website SET name = $1, sprache = $2, adresse = $3, beschreibung = $4, theme = $5, farben_schema = $6, \
         farbe_hintergrund = $7, farbe_text = $8, farbe_akzent = $9, geaendert = (SELECT jetzt FROM uhr) WHERE id = 1",
    )
    .bind(name)
    .bind(sprache)
    .bind(&adresse)
    .bind(&beschreibung)
    .bind(themes::STANDARD_THEME)
    .bind(schema.0)
    .bind(schema.1)
    .bind(schema.2)
    .bind(schema.3)
    .execute(&mut *tx)
    .await?;
    // Wiederholbar: Scheitert ein späterer Schritt, ist nur hier schon etwas festgeschrieben. Ein
    // neuer Versuch ersetzt die unberührten Startseiten (geänderter Name oder andere Sprache);
    // bearbeitete Seiten bleiben, wie sie sind. Unberührt ist eine Vorlage (Adresse und Titel
    // einer Vorlage in irgendeiner Sprache) in Revision 1.
    let bekannte: Vec<(String, &str)> = stand::SPRACHEN.iter().flat_map(|l| vorlagen::einrichtung(l, "", "").into_iter().map(|v| (v.slug, v.titel))).collect();
    let (vorhanden, unberuehrt): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE revision = 1 AND EXISTS (SELECT 1 FROM json_each($1) v \
         WHERE json_extract(v.value, '$[0]') = texte.slug AND json_extract(v.value, '$[1]') = texte.titel)) FROM texte WHERE ort = 'seite'",
    )
    .bind(db::liste(&bekannte))
    .fetch_one(&mut *tx)
    .await?;
    if !seiten {
        tx.commit().await?;
        return Ok(());
    }
    if vorhanden > 0 && vorhanden == unberuehrt {
        sqlx::query("DELETE FROM texte WHERE ort = 'seite'").execute(&mut *tx).await?;
    }
    if vorhanden == 0 || vorhanden == unberuehrt {
        seiten_anlegen(&mut tx, sprache, name, &beschreibung, &ERSTE_SEITEN).await?;
    }
    tx.commit().await?;
    db::einstellung_setzen(&z.db, EINSTELLUNG_STANDARDSEITEN, &json!(true)).await?;
    veroeffentlichung_erstellen(z).await?;
    Ok(())
}

/// Die Frage nach den ersten Seiten ist beantwortet (bei der Einrichtung oder danach mit ja oder nein,
/// [`standardseiten_anlegen`]); Publisher stellt sie nicht noch einmal. Der Name stammt aus der Zeit,
/// als es sie mit dem Einschalten der Website-Funktion von selbst anlegte (bis 1.2.0).
pub const EINSTELLUNG_STANDARDSEITEN: &str = "website.standardseiten";

/// Die ersten Seiten einer Website, wie `vorlagen::einrichtung` sie nennt.
pub const ERSTE_SEITEN: [&str; 4] = ["startseite", "blog", "ueber", "kontakt"];

/// Die ersten Seiten aus den Vorlagen der Einrichtung, soweit `auswahl` sie nennt; die Blogseite wird
/// zur Blogseite, das Kopfmenü zeigt die Seiten von selbst (ein neuer Versuch setzt es mit zurück).
/// Liefert die Titel.
async fn seiten_anlegen(tx: &mut db::Tx<'_>, sprache: &str, name: &str, beschreibung: &str, auswahl: &[&str]) -> Ergebnis<Vec<String>> {
    let mut blog_id = None;
    let mut titel = Vec::new();
    for mut v in vorlagen::einrichtung(sprache, name, beschreibung).into_iter().filter(|v| auswahl.contains(&v.kennung)) {
        // Ohne Blog führte der Knopf der Startseite ins Leere.
        if v.kennung == "startseite" && !auswahl.contains(&"blog") {
            if let Some(d) = v.bloecke[0]["daten"].as_object_mut() { d.retain(|f, _| f != "cta" && f != "link"); }
        }
        let id = crate::inhalte::texte::seite_anlegen(tx, v.titel, v.beschreibung, v.bloecke, &v.slug, v.kennung == "startseite").await?;
        if v.kennung == "blog" { blog_id = Some(id); }
        titel.push(v.titel.to_string());
    }
    sqlx::query("UPDATE website SET blog_seite = $1, blog_layout = 'liste', menues = '{}' WHERE id = 1").bind(blog_id).execute(&mut **tx).await?;
    Ok(titel)
}

/// Steht die Frage nach den ersten Seiten noch aus? Ja, solange die Website nie Seiten hatte (auch
/// keine im Papierkorb) und niemand sie beantwortet hat.
pub(crate) async fn standardseiten_offen(c: &mut SqliteConnection) -> Ergebnis<bool> {
    Ok(sqlx::query_scalar("SELECT NOT EXISTS (SELECT 1 FROM einstellungen WHERE schluessel = $1) AND NOT EXISTS (SELECT 1 FROM texte WHERE ort = 'seite')").bind(EINSTELLUNG_STANDARDSEITEN).fetch_one(&mut *c).await?)
}

/// Die ersten Seiten einer Website, nur auf Wunsch (ab 1.3.0; bis dahin kamen sie mit dem Einschalten
/// der Website-Funktion von selbst). `auswahl`: Kennungen aus [`ERSTE_SEITEN`] und
/// `angaben::RECHTSSEITEN`; leer heißt „Nein, ohne Seiten beginnen“. Liefert die Titel der
/// angelegten. Nur für eine Website, die gerade keine Seite hat (409 `konflikt`).
///
/// Die Rechtsseiten tragen einen Platzhalter (was noch einzufügen ist) und entstehen nur als Entwurf:
/// Auf die Website kommen sie erst, wenn jemand veröffentlicht. Die übrigen gehen mit Veröffentlichung 1
/// hinaus, wenn es noch keine gibt und eine Startseite dabei ist, wie bei einer neu angelegten Website.
pub async fn standardseiten_anlegen(z: &Status, auswahl: &[&str]) -> Ergebnis<Vec<String>> {
    if auswahl.iter().any(|x| !ERSTE_SEITEN.contains(x) && !angaben::RECHTSSEITEN.contains(x)) {
        return Err(Fehler::ungueltig("Unbekannte Seite.").mit_details(json!({ "feld": "seiten" })));
    }
    let mut tx = db::schreiben(&z.db).await?;
    let vorhanden: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM texte WHERE ort = 'seite' AND geloescht_am IS NULL)").fetch_one(&mut *tx).await?;
    let mut titel = Vec::new();
    if !auswahl.is_empty() {
        if vorhanden { return Err(Fehler::konflikt("Die Website hat schon Seiten. Lege weitere unter Website › Seiten an.").mit_details(json!({ "grund": "seiten" }))); }
        let (name, sprache, beschreibung): (Option<String>, Option<String>, Option<String>) =
            sqlx::query_as("SELECT name, sprache, beschreibung FROM website WHERE id = 1").fetch_one(&mut *tx).await?;
        let sprache = sprache.filter(|s| stand::SPRACHEN.contains(&s.as_str())).unwrap_or_else(|| "de".into());
        titel = seiten_anlegen(&mut tx, &sprache, name.as_deref().unwrap_or(""), beschreibung.as_deref().unwrap_or(""), auswahl).await?;
        for art in angaben::RECHTSSEITEN.into_iter().filter(|a| auswahl.contains(a)) { titel.push(angaben::platzhalter_anlegen(&mut tx, &sprache, art).await?); }
    }
    let veroeffentlicht: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM veroeffentlichungen)").fetch_one(&mut *tx).await?;
    tx.commit().await?;
    db::einstellung_setzen(&z.db, EINSTELLUNG_STANDARDSEITEN, &json!(true)).await?;
    if auswahl.contains(&"startseite") && !veroeffentlicht { veroeffentlichung_erstellen(z).await?; }
    if !titel.is_empty() { tracing::info!("Website: erste Seiten angelegt ({})", titel.join(", ")); }
    Ok(titel)
}

/// `website_standardseiten_anlegen {seiten: [kennung]}` → `{titel}`: siehe [`standardseiten_anlegen`].
async fn standardseiten_befehl(k: &Kontext, a: &Value) -> Ergebnis<Value> {
    let seiten: Vec<String> = arg(a, "seiten")?;
    let titel = standardseiten_anlegen(&k.z, &seiten.iter().map(String::as_str).collect::<Vec<_>>()).await?;
    Ok(json!({ "titel": titel }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adressen_werden_geprueft() {
        assert_eq!(seitenadresse_pruefen("/Über mich").unwrap(), "ueber-mich");
        assert_eq!(seitenadresse_pruefen("/ueber-mich/").unwrap(), "ueber-mich");
        assert!(seitenadresse_pruefen("").is_err() && seitenadresse_pruefen("/").is_err(), "„/“ ist die Startseite, keine Adresse");
        assert!(seitenadresse_pruefen("/beitraege").is_err());
        assert!(seitenadresse_pruefen("/admin").is_err());
        for statisch in ["/seite", "/suche", "/einbettung"] { assert!(seitenadresse_pruefen(statisch).is_err(), "{statisch} gehört der statischen Website"); }
        for vorsatz in ["/de", "/en", "/fr", "/es", "/EN"] {
            assert!(seitenadresse_pruefen(vorsatz).is_err(), "{vorsatz} ist ein Sprachvorsatz");
        }
        assert_eq!(seitenadresse_pruefen("/english").unwrap(), "english");
        assert_eq!(adresse_pruefen("https://Beispiel.example.org/").unwrap(), "beispiel.example.org");
        assert!(adresse_pruefen("beispiel.example.org/<x>").is_err());
    }


    async fn befehl(k: &Kontext, name: &str, a: Value) -> Ergebnis<Value> {
        assert!(BEFEHLE.iter().any(|v| v.name == name), "{name} steht im Verzeichnis");
        ausfuehren(k, name, &a).await.expect("ein Befehl der Website")
    }

    async fn text(k: &Kontext, name: &str, a: Value) -> Ergebnis<Value> {
        crate::inhalte::ausfuehren(k, name, &a).await.expect("ein Befehl der Texte")
    }

    /// Ein Abruf der erzeugten Website in der Vorschau (eigene Herkunft).
    async fn abrufen(z: &Status, r: axum::http::Request<axum::body::Body>) -> axum::response::Response {
        use tower::ServiceExt;
        vorschau_app(z.clone()).oneshot(r).await.unwrap()
    }

    async fn inhalt(r: axum::response::Response) -> String {
        String::from_utf8(axum::body::to_bytes(r.into_body(), usize::MAX).await.unwrap().to_vec()).unwrap()
    }

    #[tokio::test]
    async fn einrichten_bearbeiten_veroeffentlichen_und_ansehen() {
        use axum::body::Body;
        use axum::http::{Request, StatusCode};
        let d = tempfile::tempdir().unwrap();
        let z = crate::zustand::Zustand::oeffnen(crate::konfig::Konfig::fuer_test(d.path())).await.unwrap();
        // Die Kennung, die sonst die Werkstatt setzt: Ohne sie baut `statik` nicht.
        db::einstellung_setzen(&z.db, crate::werkstatt::EINSTELLUNG_WEBSITE, &json!({ "id": Uuid::new_v4() })).await.unwrap();
        let k = crate::befehle::Kontext::neu(z.clone(), None);

        // Einrichten; ein zweiter Versuch ersetzt die unberührten Vorlagen, statt sie zu verdoppeln.
        grundeinstellungen(&z, "Alex Beispiel", "de", Some("beispiel.example.org"), None, true).await.unwrap();
        grundeinstellungen(&z, "Alex Beispiel", "en", Some("beispiel.example.org"), None, true).await.unwrap();
        let w = befehl(&k, "website_lesen", json!({})).await.unwrap();
        let slugs: Vec<&str> = w["seiten"].as_array().unwrap().iter().filter_map(|s| s["slug"].as_str()).collect();
        assert_eq!(slugs, ["/", "/blog", "/about", "/contact"]);
        assert_eq!(w["nummer"], 2);

        // Die Sprache der Website wechselt.
        let g = befehl(&k, "website_grunddaten_setzen", json!({ "sprache": "de" })).await.unwrap();
        assert_eq!(g["sprache"], "de");

        // Seiten sind Texte (Etappe 2c): Ein Text wird zur Seite und bekommt eine Adresse.
        let s = text(&k, "text_anlegen", json!({ "titel": "Impressum" })).await.unwrap();
        let id = s["id"].as_str().unwrap().to_string();
        let s = text(&k, "text_website_setzen", json!({ "id": id, "ort": "seite" })).await.unwrap();
        assert_eq!((s["ort"].clone(), s["slug"].clone(), s["websiteAenderung"].clone()), (json!("seite"), json!("impressum"), json!("neu")));
        for belegt in ["/blog", "/admin", "/"] {
            assert!(text(&k, "text_website_setzen", json!({ "id": id, "adresse": belegt })).await.is_err(), "{belegt}");
        }
        assert_eq!(text(&k, "text_website_setzen", json!({ "id": id, "adresse": "/Rechtliches" })).await.unwrap()["slug"], "rechtliches");
        let w = befehl(&k, "website_lesen", json!({})).await.unwrap();
        assert!(w["aufbau"]["menue"].as_array().unwrap().iter().any(|e| e["id"] == id.as_str() && e["zeigen"] == true), "eine neue Seite kommt ins Kopfmenü");
        // Die Startseite bleibt eine Seite, bis eine andere sie ablöst.
        let start = w["seiten"][0]["id"].as_str().unwrap().to_string();
        assert_eq!(text(&k, "text_website_setzen", json!({ "id": start, "ort": "beitrag" })).await.unwrap_err().status, StatusCode::CONFLICT);
        assert_eq!(text(&k, "text_loeschen", json!({ "id": start })).await.unwrap_err().status, StatusCode::CONFLICT);

        // Die Adresse für die Benachrichtigung des Kontaktformulars.
        let kf = befehl(&k, "website_kontaktformular_setzen", json!({ "empfaenger": " alex@example.org " })).await.unwrap();
        assert_eq!((kf["empfaenger"].clone(), kf["status"]["datenschutzSeite"].clone()), (json!("alex@example.org"), json!(false)));
        assert!(befehl(&k, "website_kontaktformular_setzen", json!({ "empfaenger": "alex@localhost" })).await.is_err());

        // Angaben: Ohne Name, Anschrift und E-Mail entsteht keine Rechtsseite; mit ihnen die
        // Datenschutzerklärung aus der Vorlage, die zugleich die der Website wird.
        let fehlt = befehl(&k, "website_rechtsseite_anlegen", json!({ "art": "datenschutz" })).await.unwrap_err();
        assert_eq!(fehlt.status, StatusCode::UNPROCESSABLE_ENTITY);
        let a = befehl(&k, "website_angaben_setzen", json!({ "name": " Alex Beispiel ", "anschrift": "Beispielweg 1\r\n12345 Beispielstadt", "email": "alex@example.org" })).await.unwrap();
        assert_eq!(a, json!({ "name": "Alex Beispiel", "anschrift": "Beispielweg 1\n12345 Beispielstadt", "email": "alex@example.org", "telefon": "" }));
        assert!(befehl(&k, "website_angaben_setzen", json!({ "email": "alex" })).await.is_err());
        assert!(befehl(&k, "website_rechtsseite_anlegen", json!({ "art": "agb" })).await.is_err());
        let ds = befehl(&k, "website_rechtsseite_anlegen", json!({ "art": "datenschutz" })).await.unwrap();
        assert_eq!((ds["titel"].clone(), ds["slug"].clone()), (json!("Datenschutzerklärung"), json!("/datenschutz")));
        let w = befehl(&k, "website_lesen", json!({})).await.unwrap();
        assert_eq!(w["angaben"]["name"], "Alex Beispiel");
        assert_eq!(w["aufbau"]["rahmen"]["datenschutz"]["seite"], ds["id"]);
        let seite = text(&k, "text_lesen", json!({ "id": ds["id"] })).await.unwrap();
        assert!(seite.to_string().contains("Beispielweg 1\\n12345 Beispielstadt"), "{seite}");
        assert_eq!(befehl(&k, "website_kontaktformular_lesen", json!({})).await.unwrap()["status"]["datenschutzSeite"], true);

        // Eine Seite mit Kontaktformular: Die Website nimmt noch nichts an.
        let mit = text(&k, "text_anlegen", json!({ "titel": "Schreib mir", "bloecke": [{ "art": "kontaktformular", "text": "" }] })).await.unwrap();
        text(&k, "text_website_setzen", json!({ "id": mit["id"], "ort": "seite" })).await.unwrap();
        assert_eq!(befehl(&k, "website_kontaktformular_lesen", json!({})).await.unwrap()["status"]["annahme"], false);

        let v = befehl(&k, "website_veroeffentlichen", json!({})).await.unwrap();
        assert_eq!(v["nummer"], 3);
        assert_eq!(befehl(&k, "website_veroeffentlichung", json!({})).await.unwrap()["nummer"], 3);

        // Die erzeugte Website, wie die Vorschau sie zeigt.
        let r = abrufen(&z, Request::get("/").body(Body::empty()).unwrap()).await;
        assert_eq!(r.status(), StatusCode::OK);
        assert!(inhalt(r).await.contains("Alex Beispiel"));
        let r = abrufen(&z, Request::get("/schreib-mir/").body(Body::empty()).unwrap()).await;
        assert_eq!(r.status(), StatusCode::OK);
        assert!(inhalt(r).await.contains("kontaktformular-hinweis"));
        // Die Werkstatt selbst zeigt keine Website mehr, nur die Oberfläche.
        use tower::ServiceExt;
        let r = crate::web::app(z.clone()).oneshot(Request::get("/").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!((r.status(), r.headers()["location"].to_str().unwrap()), (StatusCode::FOUND, "/admin/"));

        // Ganze Website mit Passwort: Sie entsteht sofort neu, mit `.htpasswd` neben dem
        // Web-Ordner und ohne Suchmaschinen; hochladen lässt sie sich erst mit dem Webspace.
        befehl(&k, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "Beispiel-Passwort-1" })).await.unwrap();
        let lage = crate::statik::lage(&z).await.unwrap();
        let ordner = z.konfig.daten.join(crate::statik::AUSGABE).join(lage.ordner.unwrap());
        assert!(ordner.join("publisher/.htpasswd").is_file() && lage.nicht_hochladbar.is_some());
        let r = abrufen(&z, Request::get("/robots.txt").body(Body::empty()).unwrap()).await;
        assert!(inhalt(r).await.contains("Disallow: /"));

        // Aufräumen läuft durch (alte Veröffentlichungen, Ablage, Logos).
        aufraeumen(&z).await.unwrap();
    }
}
