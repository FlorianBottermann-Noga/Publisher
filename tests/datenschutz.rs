//! Datenschutz: was die Werkstatt speichert und wie lange (`src/datenschutz.rs`), und die festen
//! Zusagen der Website.
//!
//! - keine IP-Adressen und keine Geräte: Was eine Anfrage über ihren Absender mitbringt, steht
//!   nirgends in der Datenbank
//! - Aufbewahrung des Protokolls: Die Hintergrundrunde löscht alte Einträge vom Anfang der Kette
//!   her, die Kette bleibt prüfbar
//! - Einstellungen: abgelehnte Aufrufe (ohne den Kopf der Oberfläche oder mit ungültigen Werten)
//!   ändern nichts, auch nicht teilweise; alte gespeicherte Felder schaden nicht
//! - feste Zusagen: keine Cookies zur Wiedererkennung, keine Inhalte Dritter, geschützte Seiten
//!   nie in Suchmaschinen
//!
//! Mit 1.0.0 entfielen Konten, Sitzungen, Rechte, die Bremse der Seitenpasswörter und der Betrieb
//! mit Docker (docs/UMBAU.md › 3.2); ihre Tests (gekürzte Adressen, Geräte, abgelaufene Sitzungen,
//! Rechte bei direkten Aufrufen, Grenze der Bremse, Protokolle von Caddy und Docker) gibt es
//! deshalb nicht mehr.

use crate::gemeinsam;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use gemeinsam::{statisch, Antwort, Browser, Testserver};
use publisher::protokoll::{self, Eintrag};
use publisher::zeit::{Dauer, Zeitpunkt};
use serde_json::{json, Value};

const FIREFOX: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:131.0) Gecko/20100101 Firefox/131.0";

// ------------------------------------------------------------ Hilfen

async fn eingerichtet() -> Testserver {
    let s = gemeinsam::starten().await;
    gemeinsam::website_eingerichtet(&s, "Alex Beispiel", "Texte über Stadtklima.").await;
    s
}

/// Ein Befehl direkt an `/api/befehl`, mit frei wählbaren Köpfen (absichtlich unvollständig oder
/// mit Angaben über den Absender).
async fn roh(s: &Testserver, name: &str, argumente: Value, koepfe: &[(&str, &str)]) -> Antwort {
    let mut r = Request::post("/api/befehl").header(header::CONTENT_TYPE, "application/json");
    for (n, w) in koepfe {
        r = r.header(*n, *w);
    }
    s.anfrage(r.body(Body::from(json!({ "name": name, "argumente": argumente }).to_string())).unwrap()).await
}

/// Was gespeichert ist und sich durch einen abgelehnten Aufruf nicht ändern darf: die Angaben der
/// Website (`website_angaben_setzen` prüft erst alles, dann schreibt es).
async fn gespeichert(s: &Testserver) -> (String, String, String, String) {
    sqlx::query_as("SELECT angaben_name, angaben_anschrift, angaben_email, angaben_telefon FROM website WHERE id = 1").fetch_one(&s.z.db).await.unwrap()
}

// ------------------------------------------------------------ Keine Adressen, keine Geräte

/// Die Werkstatt hat keine Konten und Sitzungen und merkt sich deshalb weder Adressen noch Geräte
/// (zuvor gekürzt gespeichert): Auch wenn eine Anfrage sie mitbringt, stehen sie nirgends in der
/// Datenbank, auch nicht im Protokoll.
#[tokio::test]
async fn keine_adressen_und_keine_geraete_in_der_datenbank() {
    let s = eingerichtet().await;
    let koepfe = [("x-publisher-api", "1"), ("x-forwarded-for", "203.0.113.77"), ("x-real-ip", "2001:db8:abcd:12:34::5"), ("user-agent", FIREFOX)];
    assert_eq!(roh(&s, "kategorie_anlegen", json!({ "name": "Stadtklima" }), &koepfe).await.status, StatusCode::OK);
    assert_eq!(roh(&s, "website_angaben_setzen", json!({ "telefon": "+49 30 1234567" }), &koepfe).await.status, StatusCode::OK);
    assert_eq!(roh(&s, "kategorie_anlegen", json!({ "name": "" }), &koepfe).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    s.ok(&mut Browser::default(), "website_veroeffentlichen", json!({})).await;
    let r = Request::get("/").header("x-forwarded-for", "203.0.113.77").header("user-agent", FIREFOX).body(Body::empty()).unwrap();
    // Die Website gibt es nur noch in der Vorschau (eigene Herkunft) und als erzeugten Ordner.
    assert_eq!(s.vorschau_anfrage(r).await.status, StatusCode::OK);
    assert_eq!(gemeinsam::protokoll(&s, "kategorie_anlegen").await.len(), 2, "die Aufrufe stehen im Protokoll");

    // Die Datei der Datenbank samt WAL enthält nichts davon.
    let datei = s.z.konfig.datenbank();
    let mut wal = datei.clone().into_os_string();
    wal.push("-wal");
    let mut inhalt = std::fs::read(&datei).expect("Datenbank");
    inhalt.extend(std::fs::read(wal).unwrap_or_default());
    assert!(inhalt.len() > 4096);
    for spur in ["203.0.113", "2001:db8:abcd", "Gecko/20100101", "Windows NT 10.0", "Firefox/131"] {
        assert!(!inhalt.windows(spur.len()).any(|w| w == spur.as_bytes()), "{spur} steht in der Datenbank");
    }
}

// ------------------------------------------------------------ Aufbewahrung

/// Datiert die Einträge `nummern` des Protokolls um `tage` zurück und rechnet die Kette neu (dafür
/// muss der Trigger weichen, der Änderungen verbietet).
async fn zurueckdatieren(s: &Testserver, nummern: &[i64], tage: i64) {
    sqlx::query("DROP TRIGGER IF EXISTS protokoll_unveraenderlich").execute(&s.z.db).await.unwrap();
    let mut alle: Vec<Eintrag> = sqlx::query_as(
        "SELECT nummer, zeit, art, name, objekt, ergebnis, code, anfrage, vorheriger_hash, eintrag_hash FROM protokoll ORDER BY nummer",
    )
    .fetch_all(&s.z.db)
    .await
    .unwrap();
    let mut vorheriger = alle[0].vorheriger_hash.clone();
    for e in alle.iter_mut() {
        if nummern.contains(&e.nummer) {
            e.zeit = Zeitpunkt::jetzt() - Dauer::tage(tage);
        }
        e.vorheriger_hash = vorheriger.clone();
        e.eintrag_hash = protokoll::eintrag_hash(e);
        vorheriger = e.eintrag_hash.clone();
        sqlx::query("UPDATE protokoll SET zeit = $2, vorheriger_hash = $3, eintrag_hash = $4 WHERE nummer = $1")
            .bind(e.nummer)
            .bind(e.zeit)
            .bind(&e.vorheriger_hash)
            .bind(&e.eintrag_hash)
            .execute(&s.z.db)
            .await
            .unwrap();
    }
}

/// Das Protokoll nennt jeden ändernden Befehl (ohne Inhalte), aber nicht für immer: Ab 1.0.0 gilt
/// eine feste Frist (`protokoll::AUFBEWAHRUNG_TAGE`, zuvor die Einstellung `aufbewahrung` für die
/// Ereignisse). Die Hintergrundrunde löscht ältere Einträge vom Anfang der Kette her; die Kette
/// bleibt prüfbar, Jüngeres bleibt.
#[tokio::test]
async fn hintergrundrunde_loescht_alte_protokolleintraege() {
    let s = eingerichtet().await;
    let mut b = Browser::default();
    for n in ["Hitze", "Regen", "Wind"] {
        s.ok(&mut b, "kategorie_anlegen", json!({ "name": n })).await;
    }
    zurueckdatieren(&s, &[1, 2], protokoll::AUFBEWAHRUNG_TAGE + 1).await;
    assert!(protokoll::pruefen(&s.z.db).await.unwrap().in_ordnung);

    publisher::betrieb::hintergrund_runde(&s.z).await.unwrap();
    let nummern: Vec<i64> = sqlx::query_scalar("SELECT nummer FROM protokoll ORDER BY nummer").fetch_all(&s.z.db).await.unwrap();
    assert_eq!(nummern, [3]);
    let p = protokoll::pruefen(&s.z.db).await.unwrap();
    assert_eq!((p.eintraege, p.in_ordnung), (1, true));
    // Eine weitere Runde findet nichts mehr; was knapp in der Frist liegt, bleibt.
    zurueckdatieren(&s, &[3], protokoll::AUFBEWAHRUNG_TAGE - 1).await;
    publisher::betrieb::hintergrund_runde(&s.z).await.unwrap();
    assert_eq!(protokoll::pruefen(&s.z.db).await.unwrap().eintraege, 1);
}

// ------------------------------------------------------------ Einstellungen

/// Gespeichert mit Feldern, die es nicht mehr gibt (etwa einem Ziel auf dem Server oder einem
/// eigenen Zeitplan): Gelesen wird nur, was gilt.
#[tokio::test]
async fn alte_gespeicherte_felder_werden_hingenommen() {
    let s = eingerichtet().await;
    let mut b = Browser::default();
    let alt = json!({ "rhythmus": "woechentlich", "aufbewahren": 4, "ziel": "/var/backups/publisher", "passwortBestaetigung": true, "kiAn": false });
    publisher::db::einstellung_setzen(&s.z.db, publisher::betrieb::EINSTELLUNG_SICHERUNG, &alt).await.unwrap();
    // Die Sprache der Oberfläche stand bis zur Werkstatt in der Website; der alte Eintrag stört nicht.
    publisher::db::einstellung_setzen(&s.z.db, "betrieb.oberflaeche", &json!({ "sprache": "fr", "aufbewahrung": 30 })).await.unwrap();
    let e = s.ok(&mut b, "sicherung_liste", json!({})).await;
    assert_eq!(e["eingerichtet"], false, "{e}");
    for weg in ["ziel", "passwortBestaetigung", "kiAn", "rhythmus", "aufbewahren"] {
        assert!(e.get(weg).is_none(), "{weg}: {e}");
    }
}

/// Ohne den Kopf der Oberfläche (etwa ein fremdes Formular) wird ein Aufruf abgewiesen, bevor er
/// etwas ändert (ab 1.0.0 an Stelle von Sitzung, CSRF-Nachweis und Stufe). Ungültige Werte mitten
/// im Aufruf ändern auch nichts, auch nicht die gültigen davor.
#[tokio::test]
async fn ohne_api_kopf_oder_mit_ungueltigen_werten_aendert_sich_nichts() {
    let s = eingerichtet().await;
    let mut b = Browser::default();
    s.ok(&mut b, "website_angaben_setzen", json!({ "name": "Alex Beispiel", "email": "alex@example.org", "telefon": "+49 30 1234567" })).await;
    let vorher = gespeichert(&s).await;
    assert_eq!(vorher.3, "+49 30 1234567");

    let a = roh(&s, "website_angaben_setzen", json!({ "name": "Kim Beispiel" }), &[]).await;
    assert_eq!(a.status, StatusCode::FORBIDDEN, "{}", a.text);
    assert_eq!(gespeichert(&s).await, vorher);
    assert_eq!(gemeinsam::protokoll(&s, "website_angaben_setzen").await.len(), 1, "abgewiesen, bevor etwas geschieht");

    for werte in [
        json!({ "name": "Kim Beispiel", "email": "kim" }),
        json!({ "name": "Kim Beispiel", "telefon": "eins zwei" }),
        json!({ "name": "Kim Beispiel", "anschrift": "1
2
3
4
5
6" }),
        json!({ "name": "K".repeat(121) }),
        json!({ "name": 3 }),
    ] {
        let a = s.befehl(&mut b, "website_angaben_setzen", werte.clone()).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{werte}: {}", a.text);
        assert_eq!(gespeichert(&s).await, vorher, "{werte}: nichts gespeichert");
    }
}

// ------------------------------------------------------------ Feste Zusagen der Website

/// Eine Anfrage an die öffentliche Website. Ändernde Anfragen (auch das Passwortformular der
/// Vorschau) tragen den Kopf der Oberfläche: Ab 1.0.0 weist der Router sie sonst vor jeder
/// Verarbeitung ab (web.rs); das prüft `website_setzt_keine_cookies_…`.
async fn anfrage(s: &Testserver, methode: Method, pfad: &str, b: &Browser, koerper: Option<&str>) -> Antwort {
    let mut r = Request::builder().method(methode.clone()).uri(pfad);
    if let Some(c) = b.cookie_kopf() {
        r = r.header(header::COOKIE, c);
    }
    // Wie ein Besucher: Das Passwortformular der Website sendet keinen Kopf der Oberfläche.
    let r = match koerper {
        Some(k) => r.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded").body(Body::from(k.to_string())),
        None => r.body(Body::empty()),
    };
    s.anfrage(r.unwrap()).await
}

/// Die CSP einer Antwort erlaubt nur eigene Quellen: keine Hosts, keine Schemata außer `data:`
/// und `blob:` (Inhalte der Seite selbst), keine Platzhalter; `'script'` nur als Ziel von
/// `require-trusted-types-for`. Jede Antwort hat eine.
fn csp_nur_eigenes(pfad: &str, a: &Antwort) {
    let csp = a.koepfe.get(header::CONTENT_SECURITY_POLICY).and_then(|v| v.to_str().ok()).unwrap_or_else(|| panic!("{pfad}: keine CSP"));
    let mut grundregel = false;
    for teil in csp.split(';').map(str::trim).filter(|t| !t.is_empty()) {
        let mut w = teil.split_whitespace();
        let name = w.next().unwrap();
        for quelle in w {
            let erlaubt = ["'none'", "'self'", "data:", "blob:"].contains(&quelle) || (quelle.starts_with("'sha256-") && quelle.ends_with('\''))
                || (quelle == "'unsafe-inline'" && name == "style-src")
                || (quelle == "'script'" && name == "require-trusted-types-for");
            assert!(erlaubt, "{pfad}: {name} erlaubt {quelle} ({csp})");
        }
        if teil == "default-src 'none'" || teil == "default-src 'self'" { grundregel = true; }
    }
    assert!(grundregel, "{pfad}: default-src fehlt ({csp})");
}

/// HTML lädt nichts von anderen Servern: keine Skripte, Rahmen oder Einbettungen, Stylesheets
/// und Quellen nur unter eigenen Adressen.
fn html_nur_eigenes(pfad: &str, a: &Antwort) {
    let ist_html = a.koepfe.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|t| t.starts_with("text/html"));
    if !ist_html { return; }
    let h = a.text.to_lowercase();
    for verboten in ["<script", "<iframe", "<object", "<embed", "<frame", "@import", "url(http", "url(//"] {
        assert!(!h.contains(verboten), "{pfad}: {verboten}");
    }
    for (muster, name) in [(" src=\"", "src"), ("srcset=\"", "srcset")] {
        for stelle in h.match_indices(muster) {
            let rest = &h[stelle.0 + muster.len()..];
            assert!(rest.starts_with('/') && !rest.starts_with("//") || rest.starts_with("data:"), "{pfad}: {name} {}", &rest[..rest.len().min(60)]);
        }
    }
    for stelle in h.match_indices("<link") {
        let tag = &h[stelle.0..stelle.0 + h[stelle.0..].find('>').unwrap()];
        if tag.contains("stylesheet") || tag.contains("icon") || tag.contains("preload") || tag.contains("manifest") {
            let href = tag.split("href=\"").nth(1).unwrap_or("");
            assert!(href.starts_with('/') && !href.starts_with("//"), "{pfad}: {tag}");
        }
    }
}

#[tokio::test]
async fn website_setzt_keine_cookies_zur_wiedererkennung_und_laedt_nichts_fremdes() {
    let s = eingerichtet().await;
    let mut b = Browser::default();
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let ueber = w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == "/ueber-mich").unwrap().clone();
    s.seite_aendern(&mut b, json!({ "id": ueber["id"], "schutz": { "aktiv": true, "passwort": "seminar-2026" } })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let w = s.ok(&mut b, "website_lesen", json!({ "fassung": "veroeffentlicht" })).await;
    let mut pfade: Vec<String> = w["seiten"].as_array().unwrap().iter().filter_map(|x| x["slug"].as_str().map(String::from)).collect();
    pfade.extend(["/", "/feed.xml", "/sitemap.xml", "/robots.txt", "/theme/basis.css", "/gibt-es-nicht", "/beitraege/gibt-es-nicht", "/favicon.png"].map(String::from));
    pfade.push(format!("/medien/{}", "0".repeat(64)));
    let gast = Browser::default();
    let mut gesehen = 0;
    for pfad in &pfade {
        for methode in [Method::GET, Method::HEAD] {
            let a = anfrage(&s, methode.clone(), pfad, &gast, None).await;
            assert!(a.set_cookie.is_empty(), "{methode} {pfad}: {:?}", a.set_cookie);
            csp_nur_eigenes(pfad, &a);
            if methode == Method::GET { html_nur_eigenes(pfad, &a); }
            gesehen += 1;
        }
    }
    assert!(gesehen > 20);
    // Die Vorschau und die Schnittstelle ändern ohne den Kopf der Oberfläche nichts und setzen kein
    // Cookie.
    for (pfad, art, koerper) in [
        ("/api/befehl", "application/json", r#"{"name":"website_veroeffentlichen","argumente":{}}"#),
        ("/api/medien", "multipart/form-data; boundary=x", "--x--"),
    ] {
        let r = Request::post(pfad).header(header::CONTENT_TYPE, art).body(Body::from(koerper)).unwrap();
        let a = s.anfrage(r).await;
        assert_eq!(a.status, StatusCode::FORBIDDEN, "POST {pfad}");
        assert!(a.set_cookie.is_empty(), "{:?}", a.set_cookie);
    }
    // Die Vorschau (eigene Herkunft) nimmt gar kein POST an.
    for pfad in ["/_entwurf/ueber-mich", "/ueber-mich/", "/api/befehl"] {
        let r = Request::post(pfad).header(header::CONTENT_TYPE, "application/x-www-form-urlencoded").header("x-publisher-api", "1").body(Body::from("passwort=seminar-2026")).unwrap();
        let a = s.vorschau_anfrage(r).await;
        assert_eq!(a.status, StatusCode::METHOD_NOT_ALLOWED, "POST {pfad}");
        assert!(a.set_cookie.is_empty(), "{:?}", a.set_cookie);
    }

    // Die statische Website (ab 1.0.0) hat keinen Server, der ein Cookie setzen könnte, und keine
    // Datei, die eines liest oder schreibt. Ein geöffneter Inhalt merkt sich seinen Schlüssel nur
    // im Speicher des Tabs (sessionStorage, `entschluesseln.js`), nicht dauerhaft.
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "nur-fuer-uns-26" })).await;
    for offen in [false, true] {
        if offen { s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "oeffentlich" })).await; }
        let a = statisch::Ausgabe::lesen(&s).await;
        assert!(a.web.keys().any(|p| p.starts_with("theme/entschluesseln-")), "Gegenprobe: das Skript zum Öffnen ist da");
        for (p, inhalt) in &a.web {
            let klein = String::from_utf8_lossy(inhalt).to_lowercase();
            for verboten in ["document.cookie", "set-cookie", "localstorage", "indexeddb", "navigator.sendbeacon"] {
                assert!(!klein.contains(verboten), "{p}: {verboten}");
            }
            if klein.contains("sessionstorage") { assert!(p.starts_with("theme/entschluesseln-"), "{p}: sessionStorage"); }
        }
        // Das Passwort der ganzen Website prüft der Webspace (Basic Auth, ohne Cookie).
        let htaccess = a.text(".htaccess").unwrap();
        assert_eq!(htaccess.contains("\nRequire all denied\n"), !offen, "{htaccess}");
        assert!(!htaccess.to_lowercase().contains("cookie"), "{htaccess}");
    }
}

#[tokio::test]
async fn geschuetzte_seiten_nie_in_suchmaschinen() {
    let s = eingerichtet().await;
    let mut b = Browser::default();
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    let ueber = w["seiten"].as_array().unwrap().iter().find(|x| x["slug"] == "/ueber-mich").unwrap().clone();
    s.seite_aendern(&mut b, json!({ "id": ueber["id"], "schutz": { "aktiv": true, "passwort": "seminar-2026" } })).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let a = statisch::Ausgabe::lesen(&s).await;

    // Die geschützte Seite: noindex, im Kopf der Seite selbst (der Inhalt öffnet sich in ihr).
    let h = a.muss("/ueber-mich/");
    assert!(statisch::verschluesselt(&h) && h.contains("<meta name=\"robots\" content=\"noindex\">"), "{h}");
    assert!(statisch::oeffnen(&h, "/ueber-mich/", "seminar-2026").is_some(), "Gegenprobe: das Passwort öffnet sie");
    // Die Sitemap nennt sie nicht, die übrigen schon; offene Seiten bleiben auffindbar.
    let sitemap = a.muss("/sitemap.xml");
    assert!(sitemap.contains("<loc>") && !sitemap.contains("ueber-mich"), "{sitemap}");
    assert!(!a.muss("/").contains("noindex"), "offene Seiten bleiben auffindbar");
    assert_eq!(a.muss("/robots.txt"), "User-agent: *\nAllow: /\n\nSitemap: https://beispiel.example.org/sitemap.xml\n");

    // Ganze Website geschützt: robots.txt sperrt alles, `.htaccess` lässt niemanden ohne Passwort hinein.
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "nur-fuer-uns-26" })).await;
    let a = statisch::Ausgabe::lesen(&s).await;
    assert_eq!(a.muss("/robots.txt"), "User-agent: *\nDisallow: /\n");
    assert!(a.text(".htaccess").unwrap().contains("\nRequire all denied\n"));
}
