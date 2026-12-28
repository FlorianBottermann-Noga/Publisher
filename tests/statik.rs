//! Die statische Website (docs/UMBAU.md 12.2): Bau der Beispielwebsite nach dem Veröffentlichen,
//! signierte `stand.json`, gleiche Bytes bei gleicher Eingabe (auch verschlüsselt), kein Klartext
//! geschützter Inhalte, aber jeder öffnet sich mit seinem Passwort, Neubau bei Änderungen außerhalb
//! des Stands, Passwort für die ganze Website in `.htpasswd`, kein stiller neuer Standschlüssel.

use crate::gemeinsam::{self, beispiel, statisch, Browser, Testserver};
use std::collections::BTreeSet;
use publisher::statik::{self, stand_json};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

async fn eingerichtet() -> (Testserver, Browser) {
    gemeinsam::eingerichtet("Werkstatt Beispiel", "Holz, Licht und Notizen aus einer kleinen Werkstatt.").await
}

/// Jede Datei unter `o` mit Inhalt, nach Pfad mit `/`.
fn dateien(o: &Path) -> BTreeMap<String, Vec<u8>> {
    fn sammeln(wurzel: &Path, o: &Path, aus: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(o).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                sammeln(wurzel, &p, aus);
            } else {
                let rel = p.strip_prefix(wurzel).unwrap().components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/");
                aus.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut aus = BTreeMap::new();
    sammeln(o, o, &mut aus);
    aus
}

fn enthaelt(h: &[u8], nadel: &[u8]) -> bool { h.windows(nadel.len()).any(|w| w == nadel) }

/// Der gültige Ordner der Ausgabe, nachdem ein Bau ohne Fehler und ohne Warnung gelaufen ist.
async fn gueltiger_ordner(s: &Testserver) -> (String, PathBuf) {
    let lage = statik::lage(&s.z).await.unwrap();
    assert!(!lage.veraltet && lage.fehler.is_none(), "{lage:?}");
    assert!(lage.warnungen.is_empty(), "{:#?}", lage.warnungen);
    let name = lage.ordner.expect("ein gültiger Ordner");
    let pfad = s.z.konfig.daten.join(statik::AUSGABE).join(&name);
    (name, pfad)
}

async fn letzter_stand(s: &Testserver) -> Value {
    sqlx::query_scalar("SELECT inhalt FROM veroeffentlichungen ORDER BY nummer DESC LIMIT 1").fetch_one(&s.z.db).await.unwrap()
}

#[tokio::test]
async fn bau_der_beispielwebsite() {
    let (s, mut b) = eingerichtet().await;
    beispiel::bauen(&s, &mut b).await;
    let v = s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(v["bericht"]["warnungen"], json!([]), "{v}");
    let nummer = v["nummer"].as_i64().unwrap();
    let (name, ordner) = gueltiger_ordner(&s).await;
    assert!(name.starts_with(&format!("{nummer}-")), "{name}");
    assert_eq!(v["ausgabe"], json!({ "ordner": name, "veraltet": false, "fehler": null, "warnungen": [], "nichtHochladbar": null }), "die Antwort nennt die erzeugte Website");
    let web = dateien(&ordner.join("web"));

    // stand.json: signiert mit dem Schlüssel, den die Website kennt, und nennt genau die Dateien.
    let bekannt = publisher::db::einstellung(&s.z.db, statik::EINSTELLUNG_SCHLUESSEL).await.unwrap().expect("öffentlicher Standschlüssel");
    let schluessel = stand_json::oeffentlich_lesen(bekannt["oeffentlich"].as_str().unwrap()).unwrap();
    let liste = stand_json::pruefen(&std::fs::read(ordner.join("publisher/stand.json")).unwrap(), &schluessel).unwrap();
    assert_eq!(i64::from(liste.veroeffentlichung), nummer);
    let genannt: BTreeMap<String, (u64, String)> = liste.dateien.iter().map(|e| (e.pfad.clone(), (e.groesse, e.sha256.clone()))).collect();
    assert_eq!(genannt.keys().collect::<Vec<_>>(), web.keys().collect::<Vec<_>>());
    for (p, inhalt) in &web { assert_eq!(genannt[p], (inhalt.len() as u64, statik::sha256(inhalt)), "{p}"); }

    // Jede Adresse des Stands ist eine Datei.
    for p in [
        "index.html", "blog/index.html", "ueber-mich/index.html", "kontakt/index.html", "presse/index.html", "impressum/index.html", "intern/index.html",
        "ueber-mich/einbettung/ueber-video/index.html", "presse/einbettung/presse-spotify/index.html", "presse/einbettung/presse-bandcamp/index.html",
        "beitraege/ein-jahr-in-der-werkstatt/index.html", "beitraege/ein-jahr-in-der-werkstatt/einbettung/w-video/index.html",
        "beitraege/klaenge-aus-der-werkstatt/einbettung/k-spotify/index.html", "beitraege/lesesaal-intern/index.html", "beitraege/werkstattnotiz-14/index.html",
        "kategorie/werkstatt/index.html", "kategorie/notizen-skizzen/index.html", "kategorie/reisen/index.html",
        "404.html", "feed.xml", "sitemap.xml", "robots.txt", ".htaccess", "favicon.png",
    ] {
        assert!(web.contains_key(p), "{p} fehlt");
    }
    assert!(!web.keys().any(|p| p.contains("entwurf")), "Entwürfe gehen nicht hinaus");
    assert!(!web.keys().any(|p| p.starts_with("tag/")), "ab Etappe 7 keine Schlagwortseiten");
    // Das Favicon: genau die hochgeladene Datei (ohne Metadaten hatte sie keine), sonst kein Bild
    // in der Wurzel; jede Seite verweist darauf als Icon und für Startbildschirme.
    let wurzel_bilder: Vec<&String> = web.keys().filter(|p| !p.contains('/') && [".png", ".ico", ".jpg", ".webp", ".gif", ".svg"].iter().any(|e| p.ends_with(e))).collect();
    assert_eq!(wurzel_bilder, ["favicon.png"]);
    assert_eq!(web["favicon.png"], beispiel::favicon());
    for (p, inhalt) in web.iter().filter(|(p, _)| p.ends_with(".html")) {
        let t = std::str::from_utf8(inhalt).unwrap();
        assert!(t.contains("<link rel=\"icon\" type=\"image/png\" href=\"/favicon.png\">\n<link rel=\"apple-touch-icon\" href=\"/favicon.png\">\n"), "{p}");
        assert_eq!(t.matches("favicon").count(), 2, "{p}");
    }

    // Bilder: jede öffentliche Datei (ab 1.0.0 genau eine je Bild), keine, die nur geschützte
    // Inhalte zeigen.
    let stand = letzter_stand(&s).await;
    let medien_im_ordner: Vec<&String> = web.keys().filter(|p| p.starts_with("medien/")).collect();
    for m in stand["medien"].as_object().unwrap().values() {
        let sha = m["sha256"].as_str().unwrap();
        let geschuetzt = m["nurGeschuetzt"].as_array().or(m["nur_geschuetzt"].as_array()).is_some_and(|a| !a.is_empty());
        let da = medien_im_ordner.iter().filter(|p| p.starts_with(&format!("medien/{sha}"))).count();
        assert_eq!(da, usize::from(!geschuetzt), "{} ({sha})", m["name"]);
    }
    let sha = stand["rahmen"]["logo"]["sha256"].as_str().unwrap();
    assert!(medien_im_ordner.iter().any(|p| p.starts_with(&format!("medien/{sha}-"))), "das Logo");

    // Kein Klartext geschützter Inhalte, keine Abfragen, kein Inline-Code, je Seite eine Richtlinie.
    for (p, inhalt) in &web {
        for g in beispiel::GEHEIM { assert!(!enthaelt(inhalt, g.as_bytes()), "{p} enthält „{g}“"); }
    }
    for (p, inhalt) in web.iter().filter(|(p, _)| p.ends_with(".html")) {
        let t = std::str::from_utf8(inhalt).unwrap();
        for a in ["?seite=", "?einbettung=", "?fassung=", "?v=", "<style", " style=\"", "<script>"] { assert!(!t.contains(a), "{p} enthält {a}"); }
        assert_eq!(t.matches("<meta http-equiv=\"Content-Security-Policy\"").count(), 1, "{p}");
    }

    // Jeder geschützte Inhalt öffnet sich mit genau seinem Passwort; zusammen zeigen sie alles
    // Geheime. Jedes verschlüsselte Bild öffnet sich mit den Angaben im Inhalt, und jede `.bin`
    // gehört zu einem Inhalt.
    let aus = statisch::Ausgabe::lesen(&s).await;
    let (mut geoeffnet, mut tresore, mut bins) = (String::new(), Vec::new(), BTreeSet::new());
    for (p, inhalt) in web.iter().filter(|(p, _)| p.ends_with("index.html")) {
        let t = std::str::from_utf8(inhalt).unwrap();
        if !statisch::verschluesselt(t) { continue; }
        let adresse = format!("/{}", p.trim_end_matches("index.html"));
        let mit: Vec<_> = [beispiel::PASSWORT_BEITRAG, beispiel::PASSWORT_SEITE, "Lesesaal-2027"].iter().filter_map(|pw| statisch::oeffnen(t, &adresse, pw)).collect();
        assert_eq!(mit.len(), 1, "{p}: genau ein Passwort öffnet");
        for angabe in mit[0].bilder.values() {
            let bild = aus.bild(angabe).unwrap_or_else(|| panic!("{p}: Bild {angabe}"));
            assert!([&b"\x89PNG"[..], b"\xff\xd8", b"RIFF", b"GIF8"].iter().any(|m| bild.starts_with(m)), "{p}: kein Bild");
            bins.insert(angabe["datei"].as_str().unwrap().trim_start_matches('/').to_string());
        }
        geoeffnet.push_str(&mit[0].html);
        tresore.push(adresse);
    }
    assert_eq!(tresore.len(), 3, "zwei Beiträge und eine Seite: {tresore:?}");
    assert!(tresore.contains(&"/intern/".to_string()) && tresore.contains(&"/beitraege/lesesaal-intern/".to_string()), "{tresore:?}");
    for g in beispiel::GEHEIM { assert!(geoeffnet.contains(g), "„{g}“ fehlt im geöffneten Inhalt"); }
    assert_eq!(web.keys().filter(|p| p.ends_with(".bin")).cloned().collect::<BTreeSet<_>>(), bins);

    // Gleiche Eingabe, gleiche Bytes: Ein zweiter Bau gibt denselben Ordner, auch mit
    // verschlüsselten Inhalten (Salz aus dem Schlüsselbund, IV aus Schlüssel und Inhalt).
    let zweiter = statik::bauen(&s.z).await.unwrap().unwrap();
    assert_eq!(zweiter.ordner, name);
    assert_eq!(dateien(&ordner.join("web")), web);

    // Eingaben außerhalb des Stands: neu gebaut, ohne neue Veröffentlichung.
    assert!(enthaelt(&web["index.html"], b"Publisher by SlowAutomatics"));
    s.ok(&mut b, "website_optionen_setzen", json!({ "publisherHinweis": false })).await;
    let (name2, ordner2) = gueltiger_ordner(&s).await;
    assert!(name2.starts_with(&format!("{nummer}-")) && name2 != name, "{name2}");
    assert!(!ordner.exists(), "der vorige Ordner verschwindet (nie hochgeladen)");
    let web2 = dateien(&ordner2.join("web"));
    assert!(!enthaelt(&web2["index.html"], b"Publisher by SlowAutomatics"));
    assert!(enthaelt(&web2["robots.txt"], b"Allow: /"));
    assert!(!ordner2.join("publisher/.htpasswd").exists() && statik::lage(&s.z).await.unwrap().nicht_hochladbar.is_none());
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "Ganz-geheim-2026" })).await;
    let (_, ordner3) = gueltiger_ordner(&s).await;
    assert_eq!(std::fs::read_to_string(ordner3.join("web/robots.txt")).unwrap(), "User-agent: *\nDisallow: /\n");

    // Passwort für die ganze Website (E13): bcrypt (Kosten 12) in `publisher/.htpasswd`, nie im
    // Web-Ordner. Bis der Webspace den Pfad für `AuthUserFile` kennt (Phase 3), sperrt `.htaccess`
    // alles, und die Ausgabe ist nicht hochladbar.
    let zeile = std::fs::read_to_string(ordner3.join("publisher/.htpasswd")).unwrap();
    let (nutzer, hash) = zeile.strip_suffix('\n').unwrap().split_once(':').unwrap();
    assert_eq!(nutzer, "gast");
    assert!(hash.starts_with("$2y$12$") && bcrypt::verify("Ganz-geheim-2026", hash).unwrap() && !bcrypt::verify("Ganz-geheim-2027", hash).unwrap(), "{zeile}");
    assert!(!ordner3.join("web/.htpasswd").exists());
    let htaccess = std::fs::read_to_string(ordner3.join("web/.htaccess")).unwrap();
    assert!(htaccess.contains("Require all denied") && !htaccess.contains("AuthUserFile"), "{htaccess}");
    let lage = statik::lage(&s.z).await.unwrap();
    assert!(lage.nicht_hochladbar.as_deref().is_some_and(|g| g.contains("Webspace")), "{lage:?}");
    // Ein anderer Benutzername baut neu, mit demselben Hash; ein ungültiger wird abgelehnt.
    let r = s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "name": "werkstatt.freunde" })).await;
    assert_eq!(r["zugriffName"], "werkstatt.freunde");
    let (_, ordner3b) = gueltiger_ordner(&s).await;
    assert_eq!(std::fs::read_to_string(ordner3b.join("publisher/.htpasswd")).unwrap(), format!("werkstatt.freunde:{hash}\n"));
    let zu_lang = "x".repeat(65);
    for falsch in ["", "zwei worte", "doppel:punkt", "ä", zu_lang.as_str()] {
        let a = s.befehl(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "name": falsch })).await;
        assert_eq!(a.status, axum::http::StatusCode::UNPROCESSABLE_ENTITY, "{falsch:?}: {}", a.text);
    }
    // Das Favicon steht im Stand (ab Format 6): Entfernen wartet auf „Veröffentlichen“.
    s.ok(&mut b, "website_favicon_entfernen", json!({})).await;
    let (_, ordner3c) = gueltiger_ordner(&s).await;
    assert!(ordner3c.join("web/favicon.png").exists());
    let w = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    assert!(w["aenderungen"].as_array().unwrap().iter().any(|x| x["art"] == "favicon"), "{w}");
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let (_, ordner4) = gueltiger_ordner(&s).await;
    assert!(!ordner4.join("web/favicon.png").exists());
    assert!(!std::fs::read_to_string(ordner4.join("web/index.html")).unwrap().contains("favicon"));

    // Ohne Standschlüssel: kein Bau, die Ausgabe gilt als veraltet, und es entsteht kein neuer.
    let website = publisher::werkstatt::website_id(&s.z.db).await.unwrap().unwrap();
    assert!(s.z.konfig.schluesselbund.entfernen(website, statik::STANDSCHLUESSEL).await.unwrap());
    let f = statik::bauen(&s.z).await.unwrap_err();
    assert_eq!(f.code, "konflikt", "{}", f.text);
    let lage = statik::lage(&s.z).await.unwrap();
    assert!(lage.veraltet && lage.fehler.is_some(), "{lage:?}");
    let w = s.ok(&mut b, "website_veroeffentlichung", json!({})).await;
    assert!(w["ausgabe"]["veraltet"] == true && w["ausgabe"]["fehler"].is_string(), "die Oberfläche sieht es: {w}");
    // „Veröffentlichen“ (ab Etappe 1 auch statt „Neu erzeugen“) legt den Stand an, baut ohne
    // Schlüssel aber nicht und meldet es in der Ausgabe.
    let a = s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert!(a["ausgabe"]["veraltet"] == true && a["ausgabe"]["fehler"].is_string(), "{a}");
    assert!(s.z.konfig.schluesselbund.lesen(website, statik::STANDSCHLUESSEL).await.unwrap().is_none());
    assert_eq!(publisher::db::einstellung(&s.z.db, statik::EINSTELLUNG_SCHLUESSEL).await.unwrap().unwrap(), bekannt);
}

/// Die Dateien eines ungepackten ZIP, wie `statik::paket` es schreibt, nach Name; jede mit
/// stimmender Prüfsumme, und das Verzeichnis am Ende nennt sie alle.
fn zip_lesen(b: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let zwei = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as usize;
    let vier = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let (mut aus, mut i) = (BTreeMap::new(), 0);
    while b[i..i + 4] == *b"PK\x03\x04" {
        assert_eq!(zwei(i + 8), 0, "ungepackt");
        let (groesse, name) = (vier(i + 18) as usize, zwei(i + 26));
        let start = i + 30 + name + zwei(i + 28);
        let inhalt = b[start..start + groesse].to_vec();
        let mut crc = flate2::Crc::new();
        crc.update(&inhalt);
        assert_eq!(crc.sum(), vier(i + 14));
        aus.insert(String::from_utf8(b[i + 30..i + 30 + name].to_vec()).unwrap(), inhalt);
        i = start + groesse;
    }
    assert_eq!(b[i..i + 4], *b"PK\x01\x02", "danach das Verzeichnis");
    assert_eq!(zwei(b.len() - 12), aus.len(), "das Ende zählt jede Datei");
    aus
}

/// Die Website als Paket für Anbieter ohne SFTP (Cloudflare Pages): die Dateien der neuesten
/// Veröffentlichung samt `_headers`, HTTPS immer erzwungen, ohne Briefkasten, gleiche Bytes bei
/// gleicher Eingabe; mit Passwort für die ganze Website keines.
#[tokio::test]
async fn website_als_paket() {
    use publisher::statik::paket;
    let (s, mut b) = eingerichtet().await;
    beispiel::bauen(&s, &mut b).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let (_, ordner) = gueltiger_ordner(&s).await;
    let web = dateien(&ordner.join("web"));
    assert!(enthaelt(&web[".htaccess"], b"Strict-Transport-Security"), "HTTPS ist auch für den Webspace immer erzwungen");

    let r = s.get(&b, "/api/website/paket").await;
    assert_eq!(r.status, axum::http::StatusCode::OK, "{}", r.text);
    assert_eq!(r.koepfe[axum::http::header::CONTENT_TYPE], "application/zip");
    let name = paket::dateiname(&s.z).await.unwrap();
    assert!(name.ends_with(".zip") && name.len() > 15, "{name}");
    assert_eq!(r.koepfe[axum::http::header::CONTENT_DISPOSITION].to_str().unwrap(), format!("attachment; filename=\"{name}\""));

    let tmp = tempfile::tempdir().unwrap();
    let p = paket::speichern(&s.z, &tmp.path().join("a.zip")).await.unwrap();
    assert!(p.zu_gross.is_empty(), "{:?}", p.zu_gross);
    let bytes = std::fs::read(tmp.path().join("a.zip")).unwrap();
    let zip = zip_lesen(&bytes);
    assert_eq!(p.dateien, zip.len());
    let mut erwartet: BTreeSet<&str> = web.keys().map(String::as_str).collect();
    erwartet.insert(paket::KOEPFE);
    assert_eq!(zip.keys().map(String::as_str).collect::<BTreeSet<_>>(), erwartet, "der Web-Ordner und `_headers`");
    assert!(!zip.keys().any(|n| n.ends_with(".php") || n.contains("htpasswd") || n.starts_with("publisher/")));
    for (n, inhalt) in zip.iter().filter(|(n, _)| n.starts_with("medien/") || n.starts_with("theme/")) { assert_eq!(inhalt, &web[n], "{n}"); }
    for (n, inhalt) in &zip {
        for g in beispiel::GEHEIM { assert!(!enthaelt(inhalt, g.as_bytes()), "{n} enthält „{g}“"); }
    }

    // HTTPS ist erzwungen: Weiterleitung und HSTS in `.htaccess`, dieselben Köpfe in `_headers`,
    // jede Seite rüstet Verweise auf.
    let htaccess = std::str::from_utf8(&zip[".htaccess"]).unwrap();
    assert_eq!(zip[".htaccess"], web[".htaccess"], "ohne Briefkasten dieselbe .htaccess wie für den Webspace");
    assert!(htaccess.contains("RewriteRule ^ https://%{HTTP_HOST}%{REQUEST_URI} [L,R=301]") && htaccess.contains("Header always set Strict-Transport-Security \"max-age=31536000\""), "{htaccess}");
    let koepfe = std::str::from_utf8(&zip[paket::KOEPFE]).unwrap();
    assert!(koepfe.contains("\n  Strict-Transport-Security: max-age=31536000\n") && koepfe.contains("upgrade-insecure-requests\n") && koepfe.contains("\n  X-Frame-Options: DENY\n"), "{koepfe}");
    for (n, inhalt) in zip.iter().filter(|(n, _)| n.ends_with(".html")) {
        assert!(enthaelt(inhalt, b"upgrade-insecure-requests\">"), "{n}");
    }
    // Ohne PHP nimmt das Formular nichts an; die Kontaktseite sagt es, statt ein Formular zu zeigen.
    let kontakt = std::str::from_utf8(&zip["kontakt/index.html"]).unwrap();
    assert!(!kontakt.contains("<form") && !kontakt.contains("briefkasten.php"), "{kontakt}");

    // Gleiche Veröffentlichung, gleiche Bytes; der Ordner der Veröffentlichung bleibt unberührt.
    paket::speichern(&s.z, &tmp.path().join("b.zip")).await.unwrap();
    assert_eq!(std::fs::read(tmp.path().join("b.zip")).unwrap(), bytes);
    assert_eq!(dateien(&ordner.join("web")), web);

    // Mit Passwort für die ganze Website kein Paket: Es ginge offen hinaus.
    s.ok(&mut b, "website_zugriff_setzen", json!({ "zugriff": "passwort", "passwort": "Ganz-geheim-2026" })).await;
    let r = s.get(&b, "/api/website/paket").await;
    assert_eq!(r.status, axum::http::StatusCode::CONFLICT, "{}", r.text);
    assert_eq!(r.json["details"]["grund"], "passwort", "{}", r.json);
    assert!(paket::speichern(&s.z, &tmp.path().join("c.zip")).await.is_err());
}

/// Die Vorschau in eigener Herkunft (SICHERHEIT 10) liefert den gültigen Ordner aus, wie ein
/// Webspace es mit seiner `.htaccess` täte: gleiche Bytes, Ordner mit Schrägstrich, `404.html`
/// für alles andere, keine versteckten Dateien, die Köpfe aus `richtlinie`. Einbetten darf nur die
/// Werkstatt, und nichts wird gesendet.
#[tokio::test]
async fn vorschau_liefert_die_erzeugte_website() {
    use axum::http::{header, Method, Request, StatusCode};
    use publisher::website::richtlinie::{self, Fuer};
    // Vor der ersten Veröffentlichung (die Einrichtung veröffentlicht schon) gibt es keine
    // erzeugte Website.
    let leer = gemeinsam::starten().await;
    let a = leer.vorschau_get("/").await;
    assert_eq!(a.status, StatusCode::NOT_FOUND);
    assert!(a.text.contains("noch keine erzeugte Website"), "{}", a.text);

    let (s, mut b) = eingerichtet().await;
    beispiel::bauen(&s, &mut b).await;
    s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    let (_, ordner) = gueltiger_ordner(&s).await;
    let web = dateien(&ordner.join("web"));
    let werkstatt = s.z.konfig.herkunft.werkstatt.clone();
    let htaccess = String::from_utf8(web[".htaccess"].clone()).unwrap();
    let rahmen = statik::vorschau::rahmen_aus(&htaccess);
    assert!(!rahmen.is_empty(), "die Beispielwebsite bettet ein: {htaccess}");
    let r: Vec<&str> = rahmen.iter().map(String::as_str).collect();
    let csp = richtlinie::csp(&r, false, Fuer::Vorschau(&werkstatt));
    // Dieselbe Richtlinie wie auf dem Webspace, bis auf frame-ancestors und das HTTPS, das die
    // Vorschau über HTTP nicht verlangen kann.
    let oben = format!("{}; upgrade-insecure-requests", csp.replace(&format!("frame-ancestors {werkstatt}"), "frame-ancestors 'none'"));
    assert!(htaccess.contains(&format!("Content-Security-Policy \"{oben}\"")), "dieselbe Richtlinie wie auf dem Webspace: {csp}");

    // Jede Datei des Web-Ordners unter ihrer Adresse, mit denselben Bytes und den Köpfen.
    let mut gesehen = 0;
    for (p, inhalt) in &web {
        if p.starts_with('.') { continue; }
        let a = s.vorschau_get(&format!("/{p}")).await;
        assert_eq!(a.status, StatusCode::OK, "{p}");
        assert_eq!(a.koepfe[header::CONTENT_TYPE], statik::vorschau::medientyp(p), "{p}");
        if a.koepfe[header::CONTENT_TYPE].to_str().unwrap().contains("charset=utf-8") { assert_eq!(a.text.as_bytes(), inhalt.as_slice(), "{p}"); }
        assert_eq!(a.koepfe[header::CONTENT_SECURITY_POLICY], csp.as_str(), "{p}");
        assert_eq!(a.koepfe[header::CACHE_CONTROL], "no-store", "{p}");
        assert_eq!(a.koepfe["x-content-type-options"], "nosniff", "{p}");
        assert_eq!(a.koepfe["cross-origin-opener-policy"], "same-origin", "{p}");
        assert!(a.koepfe.get("x-frame-options").is_none() && a.koepfe.get("strict-transport-security").is_none(), "{p}");
        gesehen += 1;
    }
    assert!(gesehen > 40, "{gesehen}");
    // Seiten unter ihrer Adresse; ein Ordner ohne Schrägstrich leitet weiter (mit Abfrage).
    for (pfad, datei) in [("/", "index.html"), ("/blog/", "blog/index.html"), ("/beitraege/werkstattnotiz-14/", "beitraege/werkstattnotiz-14/index.html")] {
        let a = s.vorschau_get(pfad).await;
        assert_eq!((a.status, a.text.as_bytes()), (StatusCode::OK, web[datei].as_slice()), "{pfad}");
    }
    for (pfad, ziel) in [("/blog", "/blog/"), ("/blog?x=1", "/blog/?x=1"), ("/beitraege/werkstattnotiz-14", "/beitraege/werkstattnotiz-14/")] {
        let a = s.vorschau_get(pfad).await;
        assert_eq!((a.status, a.koepfe.get(header::LOCATION).and_then(|v| v.to_str().ok())), (StatusCode::MOVED_PERMANENTLY, Some(ziel)), "{pfad}");
    }
    // Was es nicht gibt, beantwortet die Fehlerseite; versteckte Dateien und `publisher/` gibt es nie.
    for pfad in ["/gibt-es-nicht/", "/gibt-es-nicht", "/.htaccess", "/publisher/stand.json", "/../publisher/stand.json", "/%2e%2e/publisher/stand.json", "/BLOG/", "/blog//", "/blog/index.html/", "/theme/", "/nul", "/blog/aux.html"] {
        let a = s.vorschau_get(pfad).await;
        assert_eq!((a.status, a.text.as_bytes()), (StatusCode::NOT_FOUND, web["404.html"].as_slice()), "{pfad}");
        assert_eq!(a.koepfe[header::CONTENT_SECURITY_POLICY], csp.as_str(), "{pfad}");
    }
    // HEAD wie GET; alles andere nimmt die Vorschau nicht an.
    let a = s.vorschau_anfrage(Request::head("/blog/").body(axum::body::Body::empty()).unwrap()).await;
    assert_eq!(a.status, StatusCode::OK);
    for m in [Method::POST, Method::PUT, Method::DELETE] {
        let a = s.vorschau_anfrage(Request::builder().method(m.clone()).uri("/kontakt/").header("x-publisher-api", "1").body(axum::body::Body::from("x=1")).unwrap()).await;
        assert_eq!(a.status, StatusCode::METHOD_NOT_ALLOWED, "{m}");
    }
    // Der Entwurf liegt daneben und bettet sich ebenso nur in die Werkstatt.
    let a = s.vorschau_get("/_entwurf/").await;
    assert_eq!(a.status, StatusCode::OK);
    assert!(a.koepfe[header::CONTENT_SECURITY_POLICY].to_str().unwrap().contains(&format!("frame-ancestors {werkstatt};")));
}

/// Die Suche (E19): Menüziel `suche`, Seite `/suche/` mit Skript aus `theme/`, Index
/// `suche.json`, dessen Adressen es alle gibt, geschützte Texte darin nur mit Titel. Die Vorschau
/// liefert beides aus, der Entwurf zeigt die Suche mit Adressen in `/_entwurf/`. Keine Seite darf
/// `suche` heißen.
#[tokio::test]
async fn suche_der_statischen_website() {
    use axum::http::{header, StatusCode};
    let (s, mut b) = eingerichtet().await;
    beispiel::bauen(&s, &mut b).await;
    let w = s.ok(&mut b, "website_lesen", json!({})).await;
    // Die Suche steht von selbst im Kopfmenü (ab Etappe 4b).
    let punkt = w["aufbau"]["menue"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((punkt["id"].as_str(), punkt["titel"].as_str(), punkt["zeigen"].as_bool(), punkt["zustand"].as_str()), (Some("suche"), Some("Suche"), Some(true), Some("ok")), "{punkt}");
    // Die Adressen der Suche und der Einbettungen bekommt keine Seite.
    let t = s.ok(&mut b, "text_anlegen", json!({ "titel": "Suche" })).await;
    for slug in ["/suche", "/seite", "/einbettung"] {
        let a = s.befehl(&mut b, "text_website_setzen", json!({ "id": t["id"], "ort": "seite", "adresse": slug })).await;
        assert_eq!(a.status, StatusCode::UNPROCESSABLE_ENTITY, "{slug}: {}", a.text);
    }
    let seite = s.ok(&mut b, "text_website_setzen", json!({ "id": t["id"], "ort": "seite" })).await;
    assert_eq!(seite["slug"], "suche-2", "{seite}");
    s.ok(&mut b, "text_website_setzen", json!({ "id": t["id"], "ort": "hier" })).await;
    let v = s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
    assert_eq!(v["bericht"]["warnungen"], json!([]), "{v}");
    // Ohne Warnung: Auch `data-index` zeigt auf eine Datei, die es gibt.
    let (_, ordner) = gueltiger_ordner(&s).await;
    let web = dateien(&ordner.join("web"));

    let start = std::str::from_utf8(&web["index.html"]).unwrap();
    assert!(start.contains("href=\"/suche/\""), "der Menüpunkt im Kopf");
    let seite = std::str::from_utf8(&web["suche/index.html"]).unwrap();
    let skript = web.keys().find(|p| p.starts_with("theme/suche-") && p.ends_with(".js")).expect("theme/suche-<sha>.js");
    assert!(seite.contains(&format!("<script src=\"/{skript}\" defer></script>")), "{seite}");
    assert!(std::str::from_utf8(&web[skript.as_str()]).unwrap().contains("textContent") && !std::str::from_utf8(&web[skript.as_str()]).unwrap().contains("innerHTML ="));
    assert!(seite.contains("data-index=\"/suche.json\"") && seite.contains("action=\"/suche/\"") && seite.contains("<meta name=\"robots\" content=\"noindex\">"));
    assert!(!std::str::from_utf8(&web["sitemap.xml"]).unwrap().contains("/suche/"), "die Suche ist keine Seite für Suchmaschinen");

    let index: Value = serde_json::from_slice(&web["suche.json"]).unwrap();
    let texte = index["texte"].as_array().unwrap();
    let stand = letzter_stand(&s).await;
    assert_eq!(texte.len(), stand["texte"].as_array().unwrap().len(), "jeder veröffentlichte Text");
    for t in texte {
        let a = t["adresse"].as_str().unwrap();
        assert!(web.contains_key(&publisher::website::ausgabe::datei_zu(a)), "{a}");
    }
    let geschuetzt: Vec<&Value> = texte.iter().filter(|t| t["geschuetzt"] == true).collect();
    assert_eq!(geschuetzt.len(), 2, "{index}");
    for t in &geschuetzt {
        assert!(t.get("kategorien").is_none(), "{t}");
    }
    assert!(texte.iter().filter(|t| t.get("geschuetzt").is_none()).all(|t| t["kategorien"].is_array() && t.get("tags").is_none()));

    // Die Vorschau liefert Seite (mit Weiterleitung) und Index.
    assert_eq!(s.vorschau_get("/suche").await.status, StatusCode::MOVED_PERMANENTLY);
    let a = s.vorschau_get("/suche/?q=holz").await;
    assert_eq!((a.status, a.text.as_bytes()), (StatusCode::OK, web["suche/index.html"].as_slice()));
    let a = s.vorschau_get("/suche.json").await;
    assert_eq!((a.status, a.koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, "application/json"));

    // Der Entwurf: dieselbe Suche, Index und Treffer in der Vorschau des Entwurfs, mit den
    // Adressen des Web-Ordners.
    assert_eq!(s.vorschau_get("/_entwurf/suche").await.status, StatusCode::MOVED_PERMANENTLY);
    let a = s.vorschau_get("/_entwurf/suche/?q=holz").await;
    assert_eq!(a.status, StatusCode::OK, "{}", a.text);
    assert!(a.text.contains("data-index=\"/_entwurf/suche.json\"") && a.text.contains("action=\"/_entwurf/suche/\""), "{}", a.text);
    assert_eq!(statisch::verweis(&a.text, "/_entwurf/theme/suche-"), Some(format!("/_entwurf/{skript}").as_str()), "dasselbe Skript wie im Web-Ordner");
    assert!(a.koepfe[header::CONTENT_SECURITY_POLICY].to_str().unwrap().contains("connect-src 'self'"));
    assert_eq!(s.vorschau_get(&format!("/_entwurf/{skript}")).await.status, StatusCode::OK);
    let a = s.vorschau_get("/_entwurf/suche.json").await;
    assert_eq!((a.status, a.koepfe[header::CONTENT_TYPE].to_str().unwrap()), (StatusCode::OK, "application/json"));
    let entwurf: Value = serde_json::from_str(&a.text).unwrap();
    assert_eq!(entwurf["texte"].as_array().unwrap().len(), texte.len(), "{entwurf}");
    assert!(entwurf["texte"].as_array().unwrap().iter().all(|t| t["adresse"].as_str().is_some_and(|x| x.starts_with("/_entwurf/beitraege/") && x.ends_with('/'))), "{entwurf}");
    for g in beispiel::GEHEIM { assert!(!a.text.contains(g), "{g}"); }
}

/// Jedes Theme baut die Beispielwebsite ohne Fehler und ohne Warnung, und
/// jede Seite besteht die Abnahme (docs/UMBAU.md 12.2): die strenge Richtlinie
/// (`statisch::csp_pruefen`, auf Seiten einer Einbettung genau ihr Anbieter in `frame-src`) und
/// die Verweisprüfung über alle Seiten samt geöffneter Tresore (`statisch::verweise_pruefen`).
///
/// Mit `STATIK_BEISPIEL_AUSGABE=<ordner>` legt der Test jeden Web-Ordner als `<theme>/` dort ab,
/// dazu `rundgang.json` mit den Passwörtern der Beispielwebsite: für den Rundgang im Browser
/// (tests/oberflaeche/statik_rundgang.py).
#[tokio::test]
async fn alle_themes_bauen_ohne_warnung() {
    let ziel = std::env::var_os("STATIK_BEISPIEL_AUSGABE").map(PathBuf::from);
    let (s, mut b) = eingerichtet().await;
    beispiel::bauen(&s, &mut b).await;
    let passwoerter = [beispiel::PASSWORT_BEITRAG, beispiel::PASSWORT_SEITE];
    let mut fassungen = Vec::new();
    for d in publisher::website::themes::DEFINITIONEN.iter() {
        s.ok(&mut b, "website_theme_setzen", json!({ "theme": d.kennung })).await;
        let v = s.ok(&mut b, "website_veroeffentlichen", json!({})).await;
        let name = d.kennung.to_string();
        assert_eq!(v["bericht"]["warnungen"], json!([]), "{name}: {v}");
        let aus = statisch::Ausgabe::lesen(&s).await;
        for (p, inhalt) in aus.web.iter().filter(|(p, _)| p.ends_with(".html")) {
            let (h, wo) = (String::from_utf8_lossy(inhalt), format!("{name} {p}"));
            if p.contains("/einbettung/") { statisch::csp_pruefen_einbettung(&h, &wo) } else { statisch::csp_pruefen(&h, &wo) }
        }
        let offen = statisch::alle_oeffnen(&aus, &passwoerter);
        assert!(offen.len() >= 3, "{name}: {:?}", offen.keys());
        let fehler = statisch::verweise_pruefen(&aus.web, "https://beispiel.example.org", &offen);
        assert!(fehler.is_empty(), "{name}: Verweise\n{}", fehler.join("\n"));
        let Some(ziel) = &ziel else { continue };
        for (p, inhalt) in &aus.web {
            let datei = ziel.join(&name).join(p);
            std::fs::create_dir_all(datei.parent().unwrap()).unwrap();
            std::fs::write(datei, inhalt).unwrap();
        }
        fassungen.push(name);
    }
    if let Some(ziel) = &ziel {
        let rundgang = json!({ "fassungen": fassungen, "basis": "https://beispiel.example.org", "passwoerter": passwoerter, "geheim": beispiel::GEHEIM });
        std::fs::write(ziel.join("rundgang.json"), serde_json::to_string_pretty(&rundgang).unwrap()).unwrap();
    }
}
