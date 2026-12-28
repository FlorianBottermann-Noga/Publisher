//! Prüfserver für die Browsertests der Oberfläche (nur mit `--features pruefserver`).
//!
//! Öffnet die Werkstatt in einem Ordner (leer oder neu: Die Oberfläche beginnt mit der
//! Einrichtung) und bedient dieselben Router wie das Programmfenster, aber über TCP und
//! ausschließlich auf 127.0.0.1: die Werkstatt auf `port`, die Vorschau in eigener Herkunft auf
//! `port + 1` (`herkunft`). Ein ausgeliefertes Programm enthält ihn nicht (AGENTS.md,
//! Sicherheitsregel 6). Schlüssel kommen nie in den Schlüsselbund des Systems.
//!
//!   publisher-pruefserver <ordner> [port] [--webspace <ordner>] [--vorschau-https]
//!
//! Mit `--webspace` bringt er einen Webspace wie bei einem Hoster mit (docs/UMBAU.md 12.3,
//! Testumgebung), damit der Browserlauf Einrichten, Hochladen und den Briefkasten über das echte
//! Formular prüfen kann: den SFTP-Server und den Webserver der Tests (`tests/gemeinsam/sftp.rs`,
//! `tests/gemeinsam/http.rs`, derselbe Code) auf 127.0.0.1, `briefkasten.php` an `php -S`. Der
//! Webserver hat ein Zertifikat einer Test-CA, die bei jedem Start neu entsteht; ihr vertraut nur
//! die Selbstprüfung dieses Prozesses ([`publisher::schaufenster::pruefung::testnetz_fuer_alle`]),
//! und jede Adresse einer Website führt zu ihm. Anmelden kann sich der Benutzer `web` mit einem
//! erfundenen Passwort und mit jedem Schlüssel aus `/home/web/.ssh/authorized_keys`, wie bei einem
//! Hoster: Die Werkstatt meldet sich einmal mit dem Passwort an und trägt ihren Schlüssel dort
//! selbst ein (docs/VEREINFACHUNG.md 4.6). Was der Browserlauf wissen muss (Ports, Benutzer,
//! Passwort, Fingerabdruck), steht in `<ordner>/zugang.json`.
//!
//! Mit `--vorschau-https` kommt die Vorschau über HTTPS (Zertifikat einer Test-CA, der niemand
//! vertraut; der Browserlauf übergeht das). Das braucht der Lauf in WebKit: Jede erzeugte Seite
//! trägt `upgrade-insecure-requests`, und WebKit rüstet damit auch `http://127.0.0.1` auf. Im
//! Programm betrifft das nichts, dort heißt die Vorschau `vorschau://localhost`.

#[path = "../../tests/gemeinsam/http.rs"]
mod http;
#[path = "../../tests/gemeinsam/sftp.rs"]
mod sftp;

use publisher::herkunft::Herkunft;
use publisher::schaufenster::verbindung::HostSchluessel;
use publisher::schluesselbund::Schluesselbund;
use publisher::werkstatt::{self, Werkstatt};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Die Adresse, für die das Zertifikat des Webservers gilt (dieselbe wie im Kernablauf).
const ADRESSE: &str = "beispiel.example.org";
const BENUTZER: &str = "web";
/// Erfunden, nur für diesen Prüfserver.
const PASSWORT: &str = "Passwort-nur-fuer-den-Pruefserver-3";

/// Ein Lauscher, der TLS spricht: Die Handschläge laufen nebenher, damit eine halb offene
/// Verbindung (etwa eine vorab geöffnete des Browsers) niemanden aufhält.
struct TlsLauscher {
    fertig: tokio::sync::mpsc::Receiver<(tokio_rustls::server::TlsStream<tokio::net::TcpStream>, std::net::SocketAddr)>,
    adresse: std::net::SocketAddr,
}

impl TlsLauscher {
    fn neu(tcp: tokio::net::TcpListener) -> TlsLauscher {
        let (_ca, zert, schluessel) = http::zertifikate(&["127.0.0.1", "localhost"]);
        // Wie der Webserver der Tests (tests/gemeinsam/http.rs): ring ohne die neuen Verfahren reicht hier.
        #[allow(deprecated)]
        let anbieter = Arc::new(rustls::crypto::ring::default_provider());
        let tls = rustls::ServerConfig::builder_with_provider(anbieter)
            .with_safe_default_protocol_versions()
            .expect("TLS 1.2 und 1.3")
            .with_no_client_auth()
            .with_single_cert(vec![zert.into()], rustls::pki_types::PrivateKeyDer::Pkcs8(schluessel.into()))
            .expect("Zertifikat der Test-CA");
        let tls = tokio_rustls::TlsAcceptor::from(Arc::new(tls));
        let adresse = tcp.local_addr().expect("gebunden");
        let (senden, fertig) = tokio::sync::mpsc::channel(64);
        tokio::spawn(async move {
            while let Ok((t, a)) = tcp.accept().await {
                let (tls, senden) = (tls.clone(), senden.clone());
                tokio::spawn(async move {
                    if let Ok(s) = tls.accept(t).await {
                        let _ = senden.send((s, a)).await;
                    }
                });
            }
        });
        TlsLauscher { fertig, adresse }
    }
}

impl axum::serve::Listener for TlsLauscher {
    type Io = tokio_rustls::server::TlsStream<tokio::net::TcpStream>;
    type Addr = std::net::SocketAddr;
    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        match self.fertig.recv().await {
            Some(v) => v,
            None => std::future::pending().await,
        }
    }
    fn local_addr(&self) -> tokio::io::Result<Self::Addr> { Ok(self.adresse) }
}

/// Was nach dem Start läuft und mit dem Prozess endet.
struct Webspace {
    _sftp: Arc<sftp::Probeserver>,
    _web: http::Webserver,
}

/// Ein Webspace wie bei vielen Hostern: SFTP beginnt im Heimatverzeichnis `/home/web`, der
/// Web-Ordner `html` enthält schon etwas (eine alte Seite und `.well-known`).
async fn webspace(ordner: &Path) -> Result<Webspace, String> {
    if ordner.exists() {
        std::fs::remove_dir_all(ordner).map_err(|e| format!("{}: {e}", ordner.display()))?;
    }
    let basis = ordner.join("server");
    let web = basis.join("home/web/html");
    std::fs::create_dir_all(web.join(".well-known/acme-challenge")).map_err(|e| e.to_string())?;
    std::fs::write(web.join(".well-known/acme-challenge/x"), "beweis").map_err(|e| e.to_string())?;
    std::fs::write(web.join("index.php"), "<?php echo 'alt';").map_err(|e| e.to_string())?;
    let server = Arc::new(sftp::Probeserver::starten(&basis, sftp::Zugang { benutzer: BENUTZER.into(), passwort: Some(PASSWORT.into()), schluessel: None }).await);
    server.start("/home/web");
    server.heim_schluessel(true);
    let webserver = http::Webserver::starten(http::Einstellung { ordner: web, art: http::Art::Apache }, &[ADRESSE]).await;
    publisher::schaufenster::pruefung::testnetz_fuer_alle(webserver.netz());

    let zugang = serde_json::json!({
        "sftpPort": server.port,
        "benutzer": BENUTZER,
        "passwort": PASSWORT,
        "fingerabdruck": HostSchluessel::aus(&server.host_schluessel()).fingerabdruck,
        "start": "/home/web",
        "webOrdner": "/home/web/html",
        "adresse": ADRESSE,
        "httpsPort": webserver.https_port,
        "httpPort": webserver.http_port,
        "platte": basis,
    });
    std::fs::write(ordner.join("zugang.json"), serde_json::to_vec_pretty(&zugang).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(Webspace { _sftp: server, _web: webserver })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("PUBLISHER_LOG").unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();
    let mut ordner = None;
    let mut port = None;
    let mut webspace_ordner: Option<PathBuf> = None;
    let mut vorschau_https = false;
    let mut argumente = std::env::args().skip(1);
    while let Some(a) = argumente.next() {
        if a == "--webspace" {
            let Some(o) = argumente.next() else {
                eprintln!("--webspace braucht einen Ordner.");
                std::process::exit(1);
            };
            webspace_ordner = Some(PathBuf::from(o));
        } else if a == "--vorschau-https" {
            vorschau_https = true;
        } else if ordner.is_none() {
            ordner = Some(a);
        } else {
            port = a.parse::<u16>().ok();
        }
    }
    let Some(ordner) = ordner else {
        eprintln!("Aufruf: publisher-pruefserver <ordner> [port] [--webspace <ordner>]");
        std::process::exit(1);
    };
    let port: u16 = port.filter(|p| *p < u16::MAX).unwrap_or(8090);
    let port_vorschau = port + 1;
    // Die festen Ports zuerst: Die Server des Webspace nehmen sich danach freie.
    let mut lauscher = Vec::new();
    for p in [port, port_vorschau] {
        match tokio::net::TcpListener::bind(("127.0.0.1", p)).await {
            Ok(l) => lauscher.push(l),
            Err(e) => {
                eprintln!("Port {p} auf 127.0.0.1 ist nicht frei: {e}");
                std::process::exit(3);
            }
        }
    }
    let vorschau = lauscher.pop().expect("zwei Ports");
    let haupt = lauscher.pop().expect("zwei Ports");
    let _webspace = match &webspace_ordner {
        Some(o) => match webspace(o).await {
            Ok(w) => {
                println!("Webspace bereit: {}", o.join("zugang.json").display());
                Some(w)
            }
            Err(e) => {
                eprintln!("Der Webspace lässt sich nicht anlegen: {e}");
                std::process::exit(2);
            }
        },
        None => None,
    };
    // Schlüssel nie in den Schlüsselbund des Systems: nur im Arbeitsspeicher dieses Prozesses.
    let mut herkunft = Herkunft::pruefserver(port, port_vorschau);
    if vorschau_https {
        herkunft.vorschau = format!("https://127.0.0.1:{port_vorschau}");
    }
    let w = match Werkstatt::aus_repository_mit(Path::new(&ordner), Schluesselbund::im_arbeitsspeicher(), herkunft).await {
        Ok(w) => w,
        Err(e) => {
            eprintln!("Die Werkstatt in {ordner} lässt sich nicht öffnen: {e}");
            std::process::exit(2);
        }
    };
    println!("Prüfserver bereit: http://127.0.0.1:{port}/ (Vorschau: {}/)", w.herkunft().vorschau);
    let (stopp, _) = tokio::sync::broadcast::channel::<()>(1);
    let ende = |s: &tokio::sync::broadcast::Sender<()>| {
        let mut e = s.subscribe();
        async move {
            let _ = e.recv().await;
        }
    };
    let a = axum::serve(haupt, werkstatt::app(w.clone())).with_graceful_shutdown(ende(&stopp));
    let vorschau_app = werkstatt::vorschau_app(w.clone());
    let b = async {
        if vorschau_https {
            axum::serve(TlsLauscher::neu(vorschau), vorschau_app).with_graceful_shutdown(ende(&stopp)).await
        } else {
            axum::serve(vorschau, vorschau_app).with_graceful_shutdown(ende(&stopp)).await
        }
    };
    let strg_c = async {
        let _ = tokio::signal::ctrl_c().await;
        let _ = stopp.send(());
    };
    let (ergebnis_a, ergebnis_b, _) = tokio::join!(std::future::IntoFuture::into_future(a), b, strg_c);
    w.schliessen().await;
    if let Err(e) = ergebnis_a.and(ergebnis_b) {
        eprintln!("Prüfserver: {e}");
        std::process::exit(4);
    }
}
