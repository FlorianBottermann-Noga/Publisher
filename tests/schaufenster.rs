//! Verbindung zum Webspace (docs/UMBAU.md › 12.3, docs/SICHERHEIT.md › 8) gegen den SFTP-Server
//! im Test: Host-Schlüssel, Anmeldung, unteilbares Schreiben, keine Verknüpfungen.

use crate::gemeinsam::sftp::{self, Probeserver, Zugang as ServerZugang};
use publisher::schaufenster::verbindung::{self as v, Anmeldung, Art, Ersetzt, HostSchluessel, Zugang, Ziel};
use zeroize::Zeroizing;

const BENUTZER: &str = "web123";

struct Aufbau {
    server: Probeserver,
    _ordner: tempfile::TempDir,
    schluessel: Zeroizing<Vec<u8>>,
}

async fn aufbau() -> Aufbau {
    let ordner = tempfile::tempdir().unwrap();
    let schluessel = v::ssh_schluessel_erzeugen();
    let oeffentlich = v::ssh_schluessel(&schluessel).unwrap().public_key().clone();
    let server = Probeserver::starten(&ordner.path().join("server"), ServerZugang { benutzer: BENUTZER.into(), passwort: Some("richtig-und-lang".into()), schluessel: Some(oeffentlich) }).await;
    std::fs::create_dir_all(server.basis().join("web")).unwrap();
    Aufbau { server, _ordner: ordner, schluessel }
}

impl Aufbau {
    fn ziel(&self) -> Ziel { Ziel::neu("127.0.0.1", self.server.port).unwrap() }

    fn zugang(&self, host: &str) -> Zugang {
        Zugang { ziel: self.ziel(), benutzer: BENUTZER.into(), host_schluessel: host.into(), anmeldung: Anmeldung::Schluessel(self.schluessel.clone()) }
    }

    async fn verbinden(&self) -> v::Sftp {
        let h = HostSchluessel::aus(&self.server.host_schluessel());
        let s = v::verbinden(&self.zugang(&h.openssh)).await.unwrap();
        s.wurzel_pruefen("/web").await.unwrap();
        s
    }
}

#[tokio::test]
async fn host_schluessel_wird_gemerkt_und_geprueft() {
    let a = aufbau().await;
    let gezeigt = v::host_schluessel(&a.ziel()).await.unwrap();
    assert_eq!(gezeigt, HostSchluessel::aus(&a.server.host_schluessel()));
    assert!(gezeigt.fingerabdruck.starts_with("SHA256:") && gezeigt.art == "ssh-ed25519");
    assert_eq!(a.server.anmeldungen(), 0, "zum Zeigen meldet sich die Werkstatt nicht an");

    let s = v::verbinden(&a.zugang(&gezeigt.openssh)).await.unwrap();
    s.schliessen().await;
    assert_eq!(a.server.anmeldungen(), 1);

    // Ein anderer Schlüssel bricht vor der Anmeldung ab, ohne etwas zu schreiben.
    a.server.host_schluessel_wechseln();
    let f = v::verbinden(&a.zugang(&gezeigt.openssh)).await.err().unwrap();
    assert_eq!(f.code, "host_schluessel_anders", "{f}");
    let d = f.details.unwrap();
    assert_eq!(d["gemerkt"], gezeigt.fingerabdruck);
    assert_eq!(d["gezeigt"], HostSchluessel::aus(&a.server.host_schluessel()).fingerabdruck);
    assert_eq!(a.server.anmeldungen(), 1, "keine Anmeldung beim falschen Server");
    assert!(a.server.protokoll().is_empty());

    // Ein beschädigter gemerkter Schlüssel verbindet gar nicht erst.
    assert!(v::verbinden(&a.zugang("ssh-ed25519 kaputt")).await.is_err());
}

#[tokio::test]
async fn anmeldung_mit_schluessel_oder_passwort() {
    let a = aufbau().await;
    let h = HostSchluessel::aus(&a.server.host_schluessel()).openssh;
    let mut z = a.zugang(&h);
    z.anmeldung = Anmeldung::Schluessel(v::ssh_schluessel_erzeugen());
    let f = v::verbinden(&z).await.err().unwrap();
    assert_eq!(f.code, "anmeldung_abgelehnt", "fremder Schlüssel: {f}");
    assert!(f.text.contains("öffentliche Teil"), "{}", f.text);

    z.anmeldung = Anmeldung::Passwort(Zeroizing::new("falsch".into()));
    let f = v::verbinden(&z).await.err().unwrap();
    assert_eq!(f.code, "anmeldung_abgelehnt");
    assert!(!f.text.contains("falsch") && !format!("{f:?}").contains("falsch"), "kein Passwort in Meldungen");

    z.anmeldung = Anmeldung::Passwort(Zeroizing::new("richtig-und-lang".into()));
    v::verbinden(&z).await.unwrap().schliessen().await;

    z.benutzer = "anders".into();
    assert_eq!(v::verbinden(&z).await.err().unwrap().code, "anmeldung_abgelehnt");

    // Ein Port, auf dem niemand hört.
    let leer = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = leer.local_addr().unwrap().port();
    drop(leer);
    let f = v::host_schluessel(&Ziel::neu("127.0.0.1", port).unwrap()).await.err().unwrap();
    assert_eq!(f.code, "webspace_nicht_erreichbar", "{f}");
}

#[tokio::test]
async fn schreiben_ist_unteilbar() {
    let a = aufbau().await;
    let s = a.verbinden().await;
    a.server.protokoll();
    assert_eq!(s.schreiben_bytes("/web", "a/b/c.html", b"eins", v::RECHTE_ORDNER).await.unwrap(), Ersetzt::Unteilbar);
    let web = a.server.basis().join("web");
    assert_eq!(std::fs::read(web.join("a/b/c.html")).unwrap(), b"eins");
    let p = a.server.protokoll();
    assert_eq!(p.iter().filter(|z| z.starts_with("mkdir")).cloned().collect::<Vec<_>>(), ["mkdir /web/a", "mkdir /web/a/b"]);
    assert!(p.contains(&"chmod /web/a 755".to_string()) && p.contains(&"chmod /web/a/b 755".to_string()), "{p:?}");
    let umbenannt: Vec<&String> = p.iter().filter(|z| z.starts_with("posix-rename")).collect();
    assert_eq!(umbenannt.len(), 1, "{p:?}");
    assert!(umbenannt[0].starts_with("posix-rename /web/a/b/.publisher-") && umbenannt[0].ends_with(".tmp /web/a/b/c.html"), "{p:?}");

    // Ersetzen: dieselben Ordner, keine neuen.
    s.schreiben_bytes("/web", "a/b/c.html", b"zwei", v::RECHTE_ORDNER).await.unwrap();
    assert_eq!(std::fs::read(web.join("a/b/c.html")).unwrap(), b"zwei");
    assert!(!a.server.protokoll().iter().any(|z| z.starts_with("mkdir")));

    // Falsche Prüfsumme: Das Ziel bleibt, wie es war, und nichts Vorläufiges bleibt liegen.
    let mut q: &[u8] = b"drei";
    let f = s.schreiben("/web", "a/b/c.html", &mut q, 4, &"0".repeat(64), v::RECHTE_ORDNER).await.err().unwrap();
    assert!(f.text.contains("verändert"), "{f}");
    assert_eq!(std::fs::read(web.join("a/b/c.html")).unwrap(), b"zwei");
    assert!(sftp::vorlaeufige(&web).is_empty(), "{:?}", sftp::vorlaeufige(&web));
    s.schliessen().await;

    // Ohne posix-rename: erst löschen, dann umbenennen.
    a.server.posix_rename(false);
    let s = a.verbinden().await;
    a.server.protokoll();
    assert_eq!(s.schreiben_bytes("/web", "a/b/c.html", b"vier", v::RECHTE_ORDNER).await.unwrap(), Ersetzt::MitLuecke);
    assert_eq!(s.posix_rename(), Some(false));
    assert_eq!(std::fs::read(web.join("a/b/c.html")).unwrap(), b"vier");
    let p = a.server.protokoll();
    assert!(p[0] == "remove /web/a/b/c.html" && p[1].starts_with("rename /web/a/b/.publisher-"), "{p:?}");
    // Eine neue Datei fehlte nie.
    assert_eq!(s.schreiben_bytes("/web", "a/neu.html", b"neu", v::RECHTE_ORDNER).await.unwrap(), Ersetzt::Neu);

    // .htaccess, .htpasswd und briefkasten.php: neu ja, ersetzen mit Lücke nie.
    for (wurzel, name) in [("/web", ".htaccess"), ("/web", "briefkasten.php"), ("/web", "a/.htaccess"), ("/web", ".htpasswd")] {
        assert_eq!(s.schreiben_bytes(wurzel, name, b"alt", v::RECHTE_ORDNER).await.unwrap(), Ersetzt::Neu, "{name}");
        a.server.protokoll();
        let f = s.schreiben_bytes(wurzel, name, b"neu", v::RECHTE_ORDNER).await.err().unwrap();
        assert_eq!(f.code, "webspace_ohne_posix_rename", "{name}: {f}");
        assert!(f.text.contains("posix-rename") && f.text.contains("unverändert"), "{}", f.text);
        assert_eq!(std::fs::read(web.join(name)).unwrap(), b"alt", "{name} liegt unverändert");
        let p = a.server.protokoll();
        assert!(!p.iter().any(|z| z == &format!("remove {wurzel}/{name}")), "nie gelöscht: {p:?}");
        assert!(sftp::vorlaeufige(&web).is_empty(), "{:?}", sftp::vorlaeufige(&web));
    }
    s.schliessen().await;
}

/// Ein Server, der die Liste eines Ordners endlos fortsetzt, füllt nicht den Speicher: Bei der
/// Grenze trennt die Werkstatt die Verbindung, statt weiter zu sammeln.
#[tokio::test]
async fn eine_endlose_liste_trennt_die_verbindung() {
    let a = aufbau().await;
    std::fs::create_dir_all(a.server.basis().join("web/endlos")).unwrap();
    std::fs::write(a.server.basis().join("web/index.html"), "x").unwrap();
    a.server.endlos("/web/endlos");
    let s = a.verbinden().await;
    // Eine Liste ohne Ende bricht bei der Grenze ab.
    let f = s.auflisten_hoechstens("/web", "endlos", 2_000).await.err().unwrap();
    assert_eq!(f.code, "webspace_zu_viele", "{f}");
    assert!(f.text.contains("/web/endlos") && f.text.contains("getrennt"), "{}", f.text);
    let geliefert = a.server.endlos_geliefert();
    assert!(geliefert <= 2_002 + sftp::ENDLOS_JE_ANTWORT, "nach der Grenze keine Anfrage mehr: {geliefert}");
    // Die Verbindung ist zu; jede weitere Anfrage scheitert sofort.
    assert!(s.auflisten("/web", "").await.is_err());
    s.schliessen().await;

    // Auch auflisten (ohne eigene Grenze) und baum haben eine.
    let s = a.verbinden().await;
    assert_eq!(s.auflisten("/web", "").await.unwrap().len(), 2, "eine gewöhnliche Liste");
    let f = s.baum("/web", "", 1_000).await.err().unwrap();
    assert_eq!(f.code, "webspace_zu_viele", "{f}");
    s.schliessen().await;
    let s = a.verbinden().await;
    let vorher = a.server.endlos_geliefert();
    assert_eq!(s.auflisten("/web", "endlos").await.err().unwrap().code, "webspace_zu_viele");
    assert!(a.server.endlos_geliefert() - vorher <= v::AUFLISTEN_MAX + 2 + sftp::ENDLOS_JE_ANTWORT);
    s.schliessen().await;
}

/// Ein Server, der jede Antwort hinauszögert, hält einen Lauf nicht unbegrenzt fest: Die Frist
/// der Verbindung läuft ab, und danach scheitert jede Anfrage sofort.
#[tokio::test]
async fn ein_langsamer_server_haelt_den_lauf_nicht_fest() {
    let a = aufbau().await;
    std::fs::write(a.server.basis().join("web/index.html"), "x").unwrap();
    let s = a.verbinden().await;
    s.frist_setzen(std::time::Duration::from_millis(600), std::time::Duration::from_millis(10));
    a.server.verzoegern(Some(std::time::Duration::from_millis(250)));
    let start = std::time::Instant::now();
    let mut fehler = None;
    for _ in 0..20 {
        if let Err(f) = s.art("/web/index.html").await {
            fehler = Some(f);
            break;
        }
    }
    let f = fehler.expect("die Frist läuft ab");
    assert_eq!(f.code, "webspace_zeit", "{f}");
    assert!(f.text.contains("so langsam"), "{}", f.text);
    assert!(start.elapsed() < std::time::Duration::from_secs(3), "{:?}", start.elapsed());
    let t = std::time::Instant::now();
    assert_eq!(s.art("/web").await.err().unwrap().code, "webspace_zeit");
    assert!(t.elapsed() < std::time::Duration::from_millis(200), "sofort: {:?}", t.elapsed());
    a.server.verzoegern(None);
    s.schliessen().await;

    // Mit der gewöhnlichen Frist kommt derselbe langsame Server ans Ziel.
    a.server.verzoegern(Some(std::time::Duration::from_millis(50)));
    let s = a.verbinden().await;
    assert_eq!(s.schreiben_bytes("/web", "langsam.html", b"ok", v::RECHTE_ORDNER).await.unwrap(), Ersetzt::Unteilbar);
    a.server.verzoegern(None);
    s.schliessen().await;
}

/// Namen vom Server mit Steuer- und Richtungszeichen erscheinen in Meldungen sichtbar, nie roh.
#[tokio::test]
async fn namen_vom_server_erscheinen_sichtbar() {
    let a = aufbau().await;
    let web = a.server.basis().join("web");
    let name = "bild\u{202e}gpj.php";
    std::fs::create_dir_all(web.join(name)).unwrap();
    a.server.verknuepfung(&format!("/web/{name}"), "/etc");
    let s = a.verbinden().await;
    let f = s.auflisten("/web", name).await.err().unwrap();
    assert_eq!(f.code, "webspace_verknuepfung");
    assert!(f.text.contains("bild\\u{202e}gpj.php") && !f.text.contains('\u{202e}'), "{}", f.text);
    // Als Wurzel taugt ein solcher Pfad nie.
    assert!(s.wurzel_pruefen(&format!("/web/{name}")).await.is_err());
    s.schliessen().await;
}

#[tokio::test]
async fn abbruch_laesst_das_ziel_heil() {
    let a = aufbau().await;
    let s = a.verbinden().await;
    let web = a.server.basis().join("web");
    s.schreiben_bytes("/web", "gross.bin", b"alt", v::RECHTE_ORDNER).await.unwrap();
    let gross: Vec<u8> = (0..400_000u32).map(|i| (i % 251) as u8).collect();
    a.server.abbrechen_nach(Some(3));
    assert!(s.schreiben_bytes("/web", "gross.bin", &gross, v::RECHTE_ORDNER).await.is_err());
    assert_eq!(std::fs::read(web.join("gross.bin")).unwrap(), b"alt", "das Ziel ist nie halb");
    a.server.abbrechen_nach(None);
    s.schreiben_bytes("/web", "gross.bin", &gross, v::RECHTE_ORDNER).await.unwrap();
    assert_eq!(std::fs::read(web.join("gross.bin")).unwrap(), gross);
    s.schliessen().await;
}

#[tokio::test]
async fn keine_verknuepfungen_und_kein_weg_nach_aussen() {
    let a = aufbau().await;
    let web = a.server.basis().join("web");
    std::fs::create_dir_all(web.join("medien")).unwrap();
    std::fs::create_dir_all(a.server.basis().join("etc")).unwrap();
    a.server.verknuepfung("/web/medien", "/etc");
    let s = a.verbinden().await;
    a.server.protokoll();
    let f = s.schreiben_bytes("/web", "medien/x.png", b"x", v::RECHTE_ORDNER).await.err().unwrap();
    assert_eq!(f.code, "webspace_verknuepfung", "{f}");
    let f = s.auflisten("/web", "medien").await.err().unwrap();
    assert_eq!(f.code, "webspace_verknuepfung");
    assert!(s.lesen("/web", "medien", 10).await.is_err());
    assert!(a.server.protokoll().is_empty(), "nichts geschrieben");
    assert!(sftp::dateien(&a.server.basis().join("etc")).is_empty());

    // Pfade aus der Oberfläche erreichen den Server nie ungeprüft.
    for falsch in ["../etc/passwd", "a/../../etc", "/etc/passwd", "a//b"] {
        assert!(s.schreiben_bytes("/web", falsch, b"x", v::RECHTE_ORDNER).await.is_err(), "{falsch}");
    }
    assert!(s.ordner_sicherstellen("/anderswo", "x", v::RECHTE_ORDNER).await.is_err(), "ungeprüfte Wurzel");
    assert!(a.server.protokoll().is_empty());
    s.schliessen().await;

    // Zeigt die Wurzel selbst woanders hin, bricht schon das Prüfen ab.
    a.server.keine_verknuepfungen();
    a.server.verknuepfung("/web", "/etc");
    let h = HostSchluessel::aus(&a.server.host_schluessel());
    let s = v::verbinden(&a.zugang(&h.openssh)).await.unwrap();
    let f = s.wurzel_pruefen("/web").await.err().unwrap();
    assert_eq!(f.code, "wurzel_verschoben", "{f}");
    s.schliessen().await;
}

#[tokio::test]
async fn auflisten_lesen_loeschen_verschieben() {
    let a = aufbau().await;
    let s = a.verbinden().await;
    std::fs::create_dir_all(a.server.basis().join("publisher")).unwrap();
    s.wurzel_pruefen("/publisher").await.unwrap();
    s.schreiben_bytes("/web", "index.html", b"<p>start</p>", v::RECHTE_ORDNER).await.unwrap();
    s.schreiben_bytes("/web", "beitraege/a/index.html", b"a", v::RECHTE_ORDNER).await.unwrap();
    let liste = s.auflisten("/web", "").await.unwrap();
    let namen: Vec<(&str, Art, u64)> = liste.iter().map(|e| (e.name.as_str(), e.art, e.groesse)).collect();
    assert_eq!(namen, [("beitraege", Art::Ordner, namen[0].2), ("index.html", Art::Datei, 12)]);
    assert!(s.auflisten("/web", "gibt-es-nicht").await.unwrap().is_empty());
    assert_eq!(s.lesen("/web", "index.html", 100).await.unwrap(), b"<p>start</p>");
    assert_eq!(s.lesen("/web", "index.html", 5).await.err().unwrap().code, "webspace_zu_gross");

    // Verschieben in eine andere Wurzel (Quarantäne), nie über etwas Vorhandenes.
    s.verschieben(("/web", "beitraege"), ("/publisher", "quarantaene/x/beitraege"), v::RECHTE_PRIVAT).await.unwrap();
    assert!(a.server.basis().join("publisher/quarantaene/x/beitraege/a/index.html").is_file());
    assert!(s.verschieben(("/web", "index.html"), ("/publisher", "quarantaene/x/beitraege"), v::RECHTE_PRIVAT).await.is_err());
    assert!(a.server.protokoll().contains(&"chmod /publisher/quarantaene 700".to_string()));

    assert!(s.loeschen("/web", "index.html").await.unwrap());
    assert!(!s.loeschen("/web", "index.html").await.unwrap());
    assert!(s.loeschen("/web", "").await.is_err(), "nie die Wurzel");
    s.schreiben_bytes("/web", "x/y/z.txt", b"z", v::RECHTE_ORDNER).await.unwrap();
    assert!(!s.ordner_entfernen_wenn_leer("/web", "x").await.unwrap(), "nicht leer");
    s.loeschen("/web", "x/y/z.txt").await.unwrap();
    assert!(s.ordner_entfernen_wenn_leer("/web", "x/y").await.unwrap());
    assert!(s.ordner_entfernen_wenn_leer("/web", "x").await.unwrap());
    assert!(!s.ordner_entfernen_wenn_leer("/web", "").await.unwrap(), "nie die Wurzel");
    assert!(sftp::dateien(&a.server.basis().join("web")).is_empty());
    s.schliessen().await;
}
