//! Wiederherstellen vom Webspace (docs/UMBAU.md › 12.4, Schritt 4; docs/SICHERUNG.md › „Vom
//! Webspace“): Bei der Einrichtung und im Fenster „Neue Website“ holt die Werkstatt eine
//! Notfallsicherung aus `publisher/sicherung/` und macht daraus eine neue Website, wie aus einer
//! Datei ([`Werkstatt::aus_sicherung_anlegen`]).
//!
//! Ein **Vorgang** im Arbeitsspeicher führt Schritt für Schritt wie die Einrichtung des Webspace:
//!
//! 1. `werkstatt_webspace_verbinden`: Rechner, Port, Benutzer; die Werkstatt zeigt den
//!    Host-Schlüssel. Ein neuer Vorgang ersetzt den bisherigen.
//! 2. `werkstatt_webspace_host_bestaetigen`: Erst der bestätigte Fingerabdruck gilt.
//! 3. `werkstatt_webspace_anmelden` wie `webspace_anmelden`: Mit Passwort trägt die Werkstatt
//!    einen neuen SSH-Schlüssel ein (nur im Arbeitsspeicher; der der Sicherung ist noch
//!    verschlüsselt), meldet sich zur Probe mit ihm an und vergisst das Passwort. Wer ihn selbst
//!    einträgt, holt ihn mit `werkstatt_webspace_ssh_schluessel`.
//! 4. `werkstatt_webspace_ordner_setzen`: Die Werkstatt sucht `publisher/` (innen oder daneben,
//!    nur mit Merkzeichen) in den üblichen Web-Ordnern wie `webspace_ordner_finden`, oder im
//!    gewählten (`werkstatt_webspace_ordner` listet), und listet die Notfallsicherungen.
//! 5. `werkstatt_webspace_wiederherstellen`: die gewählte laden (höchstens
//!    [`notfall::GRENZE`], in eine neue Datei im Arbeitsordner, ohne Verknüpfungen zu folgen),
//!    mit dem Wiederherstellungsschlüssel auspacken und als neue Website einsetzen. Die Anmeldung
//!    des Vorgangs ersetzt die gesicherte (Host-Schlüssel, Benutzer, Weg, SSH-Schlüssel bzw.
//!    Passwort im Schlüsselbund); Web-Ordner und `publisher/` kommen aus dem Vorgang.
//!
//! Es gibt höchstens einen Vorgang. Er verfällt 30 Minuten nach seinem Beginn ([`FRIST`]); danach
//! antwortet jeder Schritt mit 409 `vorgang_abgelaufen`, und eine Aufgabe im Hintergrund verwirft
//! ihn samt Geheimnissen auch ohne weiteren Schritt. SSH-Schlüssel und Passwort stehen nur als
//! `Zeroizing` im Arbeitsspeicher, nie in einer Antwort, einer Datei oder einem Protokoll.

use super::{auspacken, geheimnis, sprache_pruefen, Werkstatt};
use crate::betrieb::sicherung;
use crate::fehler::{Ergebnis, Fehler};
use crate::schaufenster::verbindung::{self, Anmeldung, Art, HostSchluessel, Sftp, Ziel, Zugang};
use crate::schaufenster::{notfall, pruefung, webspace};
use axum::http::StatusCode;
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use uuid::Uuid;
use zeroize::Zeroizing;

/// So lange gilt ein Vorgang ab seinem Beginn.
pub const FRIST: Duration = Duration::from_secs(30 * 60);

/// Ein Vorgang: was bisher gezeigt, bestätigt und gewählt wurde.
pub(super) struct Vorgang {
    nummer: u64,
    ablauf: Instant,
    ziel: Ziel,
    benutzer: String,
    gezeigt: HostSchluessel,
    bestaetigt: bool,
    /// Der neue SSH-Schlüssel (32 Bytes), wenn einer erzeugt wurde.
    ssh: Option<Zeroizing<Vec<u8>>>,
    /// Die Anmeldung, die gelungen ist.
    anmeldung: Option<Anmeldung>,
    /// Gewählter Web-Ordner, gefundenes `publisher/` (Pfad, Lage, UUID der Website) und die
    /// Notfallsicherungen darin (Name, Größe).
    web: Option<String>,
    publisher: Option<(String, &'static str, Uuid)>,
    sicherungen: Vec<(String, u64)>,
}

impl Vorgang {
    fn zugang(&self) -> Ergebnis<Zugang> {
        let anmeldung = self.anmeldung.clone().ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_angemeldet", "Melde dich zuerst am Webspace an."))?;
        Ok(Zugang { ziel: self.ziel.clone(), benutzer: self.benutzer.clone(), host_schluessel: self.gezeigt.openssh.clone(), anmeldung })
    }
}

/// Der Vorgang der Werkstatt (einer zur Zeit) und die Grenze für das Laden.
pub(super) struct Vorgaenge {
    vorgang: Arc<tokio::sync::Mutex<Option<Vorgang>>>,
    zaehler: AtomicU64,
    grenze: AtomicU64,
}

impl Default for Vorgaenge {
    fn default() -> Vorgaenge { Vorgaenge { vorgang: Arc::default(), zaehler: AtomicU64::new(0), grenze: AtomicU64::new(notfall::GRENZE) } }
}

fn kein_vorgang() -> Fehler {
    Fehler::neu(StatusCode::CONFLICT, "kein_vorgang", "Es läuft kein Wiederherstellen vom Webspace. Beginne mit Rechner, Port und Benutzer.")
}

fn abgelaufen() -> Fehler {
    Fehler::neu(StatusCode::CONFLICT, "vorgang_abgelaufen", "Das Wiederherstellen vom Webspace ist nach 30 Minuten abgelaufen. Beginne noch einmal mit Rechner, Port und Benutzer.")
}

/// Der laufende Vorgang; ein abgelaufener wird verworfen.
fn gueltig(g: &mut Option<Vorgang>) -> Ergebnis<&mut Vorgang> {
    match g {
        None => Err(kein_vorgang()),
        Some(v) if Instant::now() >= v.ablauf => {
            *g = None;
            Err(abgelaufen())
        }
        Some(v) => Ok(v),
    }
}

/// Eine Notfallsicherung in der Liste.
#[derive(Serialize)]
struct Sicherung {
    datei: String,
    zeit: Option<String>,
    groesse: u64,
}

/// Nimmt das Passwort aus den Argumenten (es bleibt dort leer zurück).
fn passwort(a: &mut Value) -> Ergebnis<Zeroizing<String>> {
    let p = match a.get_mut("passwort") {
        Some(Value::String(s)) => Zeroizing::new(std::mem::take(s)),
        _ => Zeroizing::new(String::new()),
    };
    webspace::passwort_pruefen(p)
}

impl Werkstatt {
    /// Nur für Tests: Der Vorgang gilt ab jetzt als abgelaufen.
    #[cfg(debug_assertions)]
    #[doc(hidden)]
    pub async fn vom_webspace_ablaufen_lassen(&self) {
        if let Some(v) = self.vom_webspace.vorgang.lock().await.as_mut() {
            v.ablauf = Instant::now();
        }
    }

    /// Nur für Tests: die größte Notfallsicherung, die das Wiederherstellen lädt.
    #[cfg(debug_assertions)]
    #[doc(hidden)]
    pub fn vom_webspace_grenze_setzen(&self, bytes: u64) { self.vom_webspace.grenze.store(bytes, Ordering::SeqCst); }

    /// Ist gerade ein Vorgang offen (für Tests: nach dem Wiederherstellen und nach dem Ablaufen
    /// nicht mehr)?
    #[cfg(debug_assertions)]
    #[doc(hidden)]
    pub async fn vom_webspace_offen(&self) -> bool { self.vom_webspace.vorgang.lock().await.is_some() }

    /// Beginnt einen neuen Vorgang und verwirft ihn spätestens nach [`FRIST`].
    fn vorgang_beginnen(&self, g: &mut Option<Vorgang>, ziel: Ziel, benutzer: String, gezeigt: HostSchluessel) {
        let nummer = self.vom_webspace.zaehler.fetch_add(1, Ordering::SeqCst) + 1;
        *g = Some(Vorgang { nummer, ablauf: Instant::now() + FRIST, ziel, benutzer, gezeigt, bestaetigt: false, ssh: None, anmeldung: None, web: None, publisher: None, sicherungen: Vec::new() });
        let schwach = Arc::downgrade(&self.vom_webspace.vorgang);
        tokio::spawn(async move {
            tokio::time::sleep(FRIST).await;
            let Some(v) = schwach.upgrade() else { return };
            let mut g = v.lock().await;
            if g.as_ref().is_some_and(|v| v.nummer == nummer) {
                *g = None;
                tracing::info!("Werkstatt: Wiederherstellen vom Webspace nach 30 Minuten verworfen");
            }
        });
    }

    /// Die Website mit dieser festen Kennung, wenn es sie in der Werkstatt schon gibt.
    pub(super) async fn website_mit_id(&self, website: Uuid) -> Ergebnis<Option<String>> {
        for k in self.kennungen()? {
            let id = match self.im_betrieb(&k) {
                Some(o) => super::website_id(&o.z.db).await.ok().flatten(),
                None => super::geschlossen_lesen(&self.konfig(&k).datenbank()).await.ok().and_then(|(w, _)| w),
            };
            if id == Some(website) {
                return Ok(Some(k));
            }
        }
        Ok(None)
    }

    async fn verbinden(&self, a: &Value) -> Ergebnis<Value> {
        let host: String = crate::befehle::arg(a, "host")?;
        let port: u16 = crate::befehle::arg_opt(a, "port")?.unwrap_or(22);
        let ziel = Ziel::neu(&host, port)?;
        let benutzer = verbindung::benutzer_pruefen(&crate::befehle::arg::<String>(a, "benutzer")?)?;
        let mut g = self.vom_webspace.vorgang.lock().await;
        // Ein neuer Vorgang ersetzt den bisherigen, auch wenn das Verbinden scheitert.
        *g = None;
        let gezeigt = verbindung::host_schluessel(&ziel).await?;
        let aus = gezeigt.art_und_fingerabdruck();
        self.vorgang_beginnen(&mut g, ziel, benutzer, gezeigt);
        Ok(json!({ "hostSchluessel": aus }))
    }

    async fn host_bestaetigen(&self, a: &Value) -> Ergebnis<Value> {
        let fingerabdruck: String = crate::befehle::arg(a, "fingerabdruck")?;
        let mut g = self.vom_webspace.vorgang.lock().await;
        let v = gueltig(&mut g)?;
        if v.gezeigt.fingerabdruck != fingerabdruck.trim() {
            return Err(Fehler::neu(StatusCode::CONFLICT, "fingerabdruck_anders", "Dieser Fingerabdruck ist nicht der, den der Webspace gezeigt hat. Verbinde neu und vergleiche noch einmal."));
        }
        v.bestaetigt = true;
        Ok(json!({ "hostSchluessel": v.gezeigt.art_und_fingerabdruck() }))
    }

    async fn ssh_schluessel(&self) -> Ergebnis<Value> {
        let mut g = self.vom_webspace.vorgang.lock().await;
        let v = gueltig(&mut g)?;
        let roh = v.ssh.get_or_insert_with(verbindung::ssh_schluessel_erzeugen);
        Ok(json!({ "oeffentlich": verbindung::ssh_oeffentlich(&verbindung::ssh_schluessel(roh)?) }))
    }

    async fn anmelden(&self, a: &mut Value) -> Ergebnis<Value> {
        let art: String = crate::befehle::arg(a, "art")?;
        let mut g = self.vom_webspace.vorgang.lock().await;
        let v = gueltig(&mut g)?;
        if !v.bestaetigt {
            return Err(Fehler::neu(StatusCode::CONFLICT, "host_nicht_bestaetigt", "Bestätige erst den Host-Schlüssel des Webspace."));
        }
        let anmeldung = match art.as_str() {
            "schluessel" => Anmeldung::Schluessel(
                v.ssh.clone().ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "ssh_schluessel_fehlt", "Erzeuge zuerst einen SSH-Schlüssel und trage ihn beim Hoster ein."))?,
            ),
            "passwort" => Anmeldung::Passwort(passwort(a)?),
            _ => return Err(Fehler::ungueltig("Die Art der Anmeldung ist „schluessel“ oder „passwort“.")),
        };
        let zugang = Zugang { ziel: v.ziel.clone(), benutzer: v.benutzer.clone(), host_schluessel: v.gezeigt.openssh.clone(), anmeldung };
        let s = verbindung::verbinden(&zugang).await?;
        let start = s.realpath(".").await;
        let mitgebracht = match (&start, &zugang.anmeldung) {
            (Ok(heim), Anmeldung::Passwort(_)) => webspace::schluessel_mitbringen(&s, heim, &zugang, v.ssh.get_or_insert_with(verbindung::ssh_schluessel_erzeugen).clone()).await,
            _ => Ok(false),
        };
        let eingetragen = matches!(mitgebracht, Ok(true));
        s.schliessen().await;
        let start = start?;
        // Trägt der eingetragene Schlüssel, gilt er; das Passwort verlässt mit `zugang` den Speicher.
        v.anmeldung = Some(match (eingetragen, &v.ssh) {
            (true, Some(roh)) => Anmeldung::Schluessel(roh.clone()),
            _ => zugang.anmeldung,
        });
        v.web = None;
        v.publisher = None;
        v.sicherungen.clear();
        let art = if matches!(v.anmeldung, Some(Anmeldung::Schluessel(_))) { "schluessel" } else { "passwort" };
        Ok(json!({ "anmeldung": art, "start": start, "schluesselEingetragen": eingetragen, "schluesselFehler": mitgebracht.err().map(|f| f.text) }))
    }

    /// Verbindet mit der Anmeldung des Vorgangs und führt `f` aus.
    async fn mit_verbindung<T>(v: &Vorgang, f: impl AsyncFnOnce(&Sftp) -> Ergebnis<T>) -> Ergebnis<T> {
        let s = verbindung::verbinden(&v.zugang()?).await?;
        let r = f(&s).await;
        s.schliessen().await;
        r
    }

    async fn ordner(&self, a: &Value) -> Ergebnis<Value> {
        let pfad: Option<String> = crate::befehle::arg_opt(a, "pfad")?;
        if pfad.as_deref().is_some_and(|p| !verbindung::absolut_sicher(p)) {
            return Err(Fehler::ungueltig("Der Pfad ist ungültig (absolut, ohne „..“).").mit_details(json!({ "feld": "pfad" })));
        }
        let mut g = self.vom_webspace.vorgang.lock().await;
        let v = gueltig(&mut g)?;
        Self::mit_verbindung(v, async |s| webspace::ordner_liste(s, pfad.as_deref()).await).await
    }

    /// `werkstatt_webspace_ordner_setzen {webOrdner?}`: Ohne `webOrdner` sucht die Werkstatt in den
    /// üblichen Web-Ordnern ([`pruefung::kandidaten`]); der erste mit einem `publisher/` gilt.
    async fn ordner_setzen(&self, a: &Value) -> Ergebnis<Value> {
        let gewaehlt: Option<String> = crate::befehle::arg_opt(a, "webOrdner")?;
        if gewaehlt.as_deref().is_some_and(|g| !verbindung::absolut_sicher(g) || g == "/") {
            return Err(Fehler::ungueltig("Der Web-Ordner ist ein absoluter Pfad auf dem Webspace (nicht „/“).").mit_details(json!({ "feld": "webOrdner" })));
        }
        let mut g = self.vom_webspace.vorgang.lock().await;
        let v = gueltig(&mut g)?;
        let (web, gefunden, liste) = Self::mit_verbindung(v, async |s| {
            let orte = match &gewaehlt {
                Some(o) => vec![s.realpath(o).await?],
                None => pruefung::kandidaten(s, None).await?,
            };
            for web in &orte {
                if !verbindung::absolut_sicher(web) || web == "/" {
                    return Err(Fehler::intern(format!("Der Webspace nennt einen ungültigen Pfad: {web}")));
                }
                if let Some(p) = webspace::publisher_finden(s, web).await? {
                    let liste: Vec<(String, u64)> = s.auflisten(&p.0, notfall::ORDNER).await?.into_iter().filter(|e| e.art == Art::Datei && notfall::ist_name(&e.name)).map(|e| (e.name, e.groesse)).collect();
                    return Ok((web.clone(), Some(p), liste));
                }
            }
            Ok((orte.into_iter().next().unwrap_or_default(), None, Vec::new()))
        })
        .await?;
        let Some((publisher, lage, website)) = gefunden else {
            v.web = None;
            v.publisher = None;
            v.sicherungen.clear();
            let wo = if gewaehlt.is_some() { "In diesem Ordner und daneben" } else { "In den üblichen Web-Ordnern und daneben" };
            return Err(Fehler::neu(
                StatusCode::CONFLICT,
                "kein_publisher",
                format!("{wo} liegt kein Ordner publisher/ einer Website (es fehlt sein Merkzeichen). Wähle den Web-Ordner, in den Publisher die Website übertragen hat."),
            )
            .mit_details(json!({ "feld": "webOrdner", "webOrdner": web })));
        };
        let mut liste = liste;
        liste.sort_by(|a, b| b.0.cmp(&a.0));
        let vorhanden = self.website_mit_id(website).await?;
        let sicherungen: Vec<Sicherung> = liste.iter().map(|(n, g)| Sicherung { datei: n.clone(), zeit: notfall::zeit_im_namen(n), groesse: *g }).collect();
        v.web = Some(web.clone());
        v.publisher = Some((publisher.clone(), lage, website));
        v.sicherungen = liste;
        Ok(json!({
            "webOrdner": web,
            "publisherOrdner": publisher,
            "publisherLage": lage,
            "sicherungen": sicherungen,
            "grenze": self.vom_webspace.grenze.load(Ordering::SeqCst),
            "vorhanden": vorhanden,
        }))
    }

    /// `werkstatt_webspace_wiederherstellen {datei, schluessel, sprache?}`: lädt die gewählte
    /// Notfallsicherung und macht daraus eine neue Website. Liefert die Kennung und den Zeitpunkt
    /// aus dem signierten Manifest.
    async fn vom_webspace_wiederherstellen(&self, datei: &str, schluessel: Zeroizing<String>, sprache: Option<&str>) -> Ergebnis<(String, String)> {
        let empfaenger = sicherung::empfaenger_des_schluessels(&schluessel).map_err(|f| Fehler::ungueltig(f.text).mit_details(json!({ "feld": "schluessel" })))?;
        if let Some(s) = sprache {
            sprache_pruefen(s)?;
        }
        let mut g = self.vom_webspace.vorgang.lock().await;
        let v = gueltig(&mut g)?;
        let (Some(web), Some((publisher, lage, website))) = (v.web.clone(), v.publisher.clone()) else {
            return Err(Fehler::neu(StatusCode::CONFLICT, "ordner_fehlt", "Wähle zuerst den Web-Ordner der Website."));
        };
        if !notfall::ist_name(datei) || !v.sicherungen.iter().any(|(n, _)| n == datei) {
            return Err(Fehler::ungueltig("Diese Notfallsicherung steht nicht in der Liste. Wähle eine aus der Liste.").mit_details(json!({ "feld": "datei" })));
        }
        if let Some(k) = self.website_mit_id(website).await? {
            return Err(Fehler::konflikt(format!("Diese Website gibt es in Publisher schon („{k}“). Setze sie dort unter Einstellungen › Sicherung und Schlüssel auf eine Sicherung zurück.")));
        }
        // Richtet das die Werkstatt erst ein, braucht es die Zustimmung aus Schritt 1.
        {
            let e = self.einstellungen.lock().await;
            if e.empfaenger.is_none() && !e.zugestimmt() {
                return Err(super::zustimmung_fehlt());
            }
        }
        self.daten_noetig()?;
        // Der Arbeitsordner liegt neben den Websites; mit dem Punkt am Anfang ist er keine Kennung.
        let arbeit = self.websites().join(format!(".wiederherstellen-{}", Uuid::new_v4().simple()));
        sicherung::ordner_anlegen(&arbeit)?;
        let lokal = arbeit.join("notfall.age");
        let grenze = self.vom_webspace.grenze.load(Ordering::SeqCst);
        let r = async {
            let rel = format!("{}/{datei}", notfall::ORDNER);
            Self::mit_verbindung(v, async |s| {
                s.wurzel_pruefen(&publisher).await?;
                s.herunterladen(&publisher, &rel, &lokal, grenze).await
            })
            .await?;
            let inhalt = arbeit.join("inhalt");
            let mut e = self.einstellungen.lock().await;
            let entpackt = auspacken(lokal.clone(), schluessel, inhalt.clone()).await?;
            if entpackt.manifest.website.as_deref().and_then(|w| Uuid::parse_str(w).ok()) != Some(website) {
                return Err(Fehler::ungueltig("Diese Sicherung gehört zu einer anderen Website als der Ordner publisher/, in dem sie liegt."));
            }
            // Die Liste zeigte Zeit und Kennung aus dem Namen; gelten darf nur, was signiert ist.
            // Passen sie nicht zusammen, liegt unter diesem Namen eine andere Sicherung.
            let m = &entpackt.manifest;
            if m.art != sicherung::NOTFALL || !notfall::name_passt(datei, &m.erstellt, &m.id) {
                return Err(Fehler::ungueltig("Diese Datei ist nicht die Notfallsicherung, die ihr Name nennt (Zeitpunkt oder Kennung weichen ab). Jemand hat sie auf dem Webspace ausgetauscht."));
            }
            let anmeldung = v.anmeldung.clone().ok_or_else(|| Fehler::neu(StatusCode::CONFLICT, "nicht_angemeldet", "Melde dich zuerst am Webspace an."))?;
            let u = super::Uebernahme { ziel: v.ziel.clone(), benutzer: v.benutzer.clone(), host_schluessel: v.gezeigt.openssh.clone(), anmeldung, web, publisher: publisher.clone(), lage };
            self.aus_sicherung_anlegen(&mut e, &inhalt, entpackt, &empfaenger, sprache, Some(&u)).await
        }
        .await;
        if let Err(f) = std::fs::remove_dir_all(&arbeit) {
            tracing::warn!("Werkstatt: Arbeitsordner {} nicht entfernt: {f}", arbeit.display());
        }
        let (kennung, erstellt) = r?;
        // Fertig: Der Vorgang endet, seine Geheimnisse mit ihm.
        *g = None;
        drop(g);
        // Die Ausgabe gehört nicht zur Sicherung: Sie entsteht aus der letzten Veröffentlichung neu,
        // damit Hochladen gleich wieder geht. Hochgeladen wird erst beim nächsten Lauf.
        if let Some(o) = self.im_betrieb(&kennung) {
            crate::statik::nachziehen(&o.z).await;
        }
        Ok((kennung, erstellt))
    }

    async fn abbrechen(&self) -> Value {
        let mut g = self.vom_webspace.vorgang.lock().await;
        let war = g.take().is_some();
        json!({ "abgebrochen": war })
    }
}

/// Die Befehle `werkstatt_webspace_*`; `None` für jeden anderen. Bei ausgeschalteter
/// Website-Funktion antworten alle außer `werkstatt_webspace_abbrechen` mit 409 `website_aus`:
/// Auch dieser Vorgang verbindet sich mit einem Webspace, und ausgeschaltet baut Publisher für
/// die Website keine Verbindung auf. In der Einrichtung ist sie noch an (erst
/// `werkstatt_einrichten` ohne Website schaltet sie aus).
pub(super) async fn ausfuehren(w: &Werkstatt, name: &str, a: &mut Value) -> Option<Ergebnis<Value>> {
    if name.starts_with("werkstatt_webspace_") && name != "werkstatt_webspace_abbrechen" && w.einstellungen.lock().await.website_aus {
        return Some(Err(crate::zustand::website_aus()));
    }
    Some(match name {
        "werkstatt_webspace_verbinden" => w.verbinden(a).await,
        "werkstatt_webspace_host_bestaetigen" => w.host_bestaetigen(a).await,
        "werkstatt_webspace_ssh_schluessel" => w.ssh_schluessel().await,
        "werkstatt_webspace_anmelden" => w.anmelden(a).await,
        "werkstatt_webspace_ordner" => w.ordner(a).await,
        "werkstatt_webspace_ordner_setzen" => w.ordner_setzen(a).await,
        "werkstatt_webspace_wiederherstellen" => {
            let r = async {
                let datei: String = crate::befehle::arg(a, "datei")?;
                let sprache: Option<String> = crate::befehle::arg_opt(a, "sprache")?;
                let schluessel = geheimnis(a, "schluessel")?;
                let (kennung, erstellt) = w.vom_webspace_wiederherstellen(&datei, schluessel, sprache.as_deref()).await?;
                let mut s = w.stand().await?;
                s["wiederhergestellt"] = json!({ "kennung": kennung, "erstellt": erstellt });
                Ok(s)
            };
            r.await
        }
        "werkstatt_webspace_abbrechen" => Ok(w.abbrechen().await),
        _ => return None,
    })
}
