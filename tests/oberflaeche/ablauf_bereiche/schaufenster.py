"""Schaufenster (ab 1.0.0, docs/UMBAU.md 12.3): Website › Webspace und der Briefkasten mit der
Attrappe 59-webspace-briefkasten.js (erfundene Rechner und Adressen, example.org).

  webspace_100     Der Assistent in drei Schritten (Adresse und Zugang, Fingerabdruck, Passwort
                   abgelehnt, Schlüssel ansehen, Passwort trägt den Schlüssel ein, Web-Ordner nicht
                   gefunden und selbst gewählt, belegt in die Quarantäne, ohne HTTPS nichts hinaus),
                   die Statuskarte mit einer Meldung, Einzelheiten (Übertragung mit Fortschritt,
                   Selbstprüfung), ein anderer Host-Schlüssel, Trennen, ein zweites Einrichten mit
                   gefundenem Web-Ordner; 390 px
  abgleich_100     Abgleich und Quarantäne auf Website › Webspace: grün nach der Übertragung; Fremdes
                   (ein Name mit HTML bleibt Text) wandert in die Quarantäne, die Seitenleiste zählt die
                   Funde, die Übersicht nennt sie; Reparatur aus, dann „Jetzt reparieren“; der
                   Webserver liefert anders aus; Quarantäne: Fremdes ohne Löschknopf, Eigenes erst nach
                   Rückfrage gelöscht; 390 px
  notfall_100      Notfallsicherung auf Website › Webspace: die letzte mit Größe und Zeit, Schalter für
                   die Originale, „Jetzt sichern“ im Hintergrund, ein Fehlschlag, gelb der Grund,
                   wenn keine laufen kann (Sperre, Sicherung nicht eingerichtet mit Link); 390 px
  cloudflare_120   Cloudflare Pages statt eines Webspace: die Wahl des Ziels, Fehler am Feld, ein
                   fehlendes Projekt erst auf Wunsch angelegt, ein belegtes erst nach Bestätigung
                   ersetzt, „Veröffentlichen“ überträgt von selbst, eine fehlende Domain, ein
                   abgelehntes Token, kein Passwort für die ganze Website, Trennen; 390 px
  briefkasten_100  Zahl der ungelesenen in der Seitenleiste, Liste mit Reitern, ein Brief nur als
                   Text (HTML bleibt Text, Adresse kopieren), gelesen/ungelesen, Löschen mit
                   Rückfrage, Jetzt abholen, Menü einer Zeile, Schlüssel wechseln, Probe, Leerzustand;
                   Kontaktformular unter Website › Angaben mit Zustand und Benachrichtigung; 390 px

Jeder Teil läuft in eigenen Browserkontexten mit den Beispieldaten (`?neu`):
`python3 tests/oberflaeche/ablauf.py --nur schaufenster`.
"""
import re
from playwright.async_api import expect
from .gemeinsam import adresse, bereit, fotopfad, krumen_sind, nav_auf, ohne_waagrecht, schritt, warte_auf


def _beobachter(p):
    fehler = []
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])
    return ohne_fehler


async def _aendern(p, js):
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.testAendern(z => { %s })" % js)


async def _einzelheiten(p):
    """Klappt „Einzelheiten für Fachleute“ auf (nach dem Laden der Seite sind sie zu)."""
    kopf = p.locator('[data-k="wsp-einzelheiten-kopf"]')
    await expect(kopf).to_be_visible()
    if await kopf.get_attribute("aria-expanded") != "true":
        await kopf.click()
    await expect(kopf).to_have_attribute("aria-expanded", "true")


async def webspace_100(b, basis):
    """Website › Webspace (website_webspace.js, docs/VEREINFACHUNG.md 4.6 und 4.7): der Assistent in drei
    Schritten, die sich erst nach dem vorigen öffnen. 1: Adresse (fehlt sie noch, fragt Schritt 1 danach;
    sonst steht sie da, geändert wird sie unter Website › Angaben), Rechner, Port 22, Benutzer. 2: Fingerabdruck erst nach eigenem Vergleich; ein abgelehntes Passwort
    leert das Feld; „Schlüssel selbst eintragen“ zeigt den öffentlichen Schlüssel zum Kopieren; mit dem
    Passwort trägt Publisher den Schlüssel selbst ein. 3: ohne Fund der Ordner selbst gewählt (ein Name
    mit Markup bleibt Text), ein belegter erst nach Bestätigung in die Quarantäne; ohne HTTPS bleibt der
    Schritt offen und nichts geht hinaus. Danach die Statuskarte, die Einzelheiten zugeklappt: Übertragung
    mit Fortschritt, Selbstprüfung mit acht Punkten; ein anderer Host-Schlüssel mit Warnung; Trennen mit
    Rückfrage; ein zweites Einrichten findet den Web-Ordner von selbst, und ein Webspace ohne Schlüssel
    behält das Passwort."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    await k.grant_permissions(["clipboard-read", "clipboard-write"], origin=basis)
    p = await k.new_page()
    ohne_fehler = _beobachter(p)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await _aendern(p, 'z.webspace = { testPasswort: "das-richtige-passwort", testFinden: "keiner" }; z.briefkasten.hochgeladen = false; z.website.adresse = "";')
    # Neu laden: Die Oberfläche hat die Website womöglich schon mit ihrer Adresse gelesen.
    await p.goto(adresse(basis))
    await expect(p.locator(".pb-nav")).to_be_visible()

    # ------------------------------------------------ Ort und Ausgangslage
    # Ab 1.0.0 ist die Startseite die Übersicht (eigene Wurzel): Der Bereich Website ist dort zu.
    await nav_auf(p, "website")
    await p.locator('[data-k="nav-website-webspace"]').click()
    await expect(p).to_have_url(adresse(basis, "website", "webspace"))
    await krumen_sind(p, "Website", titel="Webspace")
    await expect(p).to_have_title("Webspace · Publisher")
    await expect(p.locator('[data-k="nav-website-webspace"]')).to_have_attribute("aria-current", "page")
    await expect(p.locator('.wsp-schritt')).to_have_count(3)
    for n, zustand in ((1, None), (2, "1"), (3, "1")):
        s = p.locator('[data-k="wsp-schritt-%d"]' % n)
        if zustand:
            await expect(s).to_have_attribute("data-gesperrt", zustand)
        else:
            await expect(s).to_have_attribute("data-offen", "1")
    await expect(p.locator('[data-k="wsp-karte"], [data-k="wsp-einzelheiten-kopf"], [data-k="wsp-trennen"], [data-k="kopf-primaer"]')).to_have_count(0)
    ohne_fehler("Webspace: Ausgangslage")

    # ------------------------------------------------ 1. Adresse und Zugang, Fingerabdruck
    # Die Adresse der Website fehlt noch: Schritt 1 fragt danach, sie gilt für die ganze Website. Ohne HTTPS
    # überträgt Publisher später nicht.
    adr = p.locator('[data-k="wsp-adresse"]')
    await expect(adr).to_have_value("")
    await expect(adr).to_have_attribute("required", "")
    await expect(p.locator('[data-k="wsp-adresse-zeile"]')).to_have_count(0)
    await adr.fill("http.beispiel.example.org")
    await expect(p.locator('[data-k="wsp-host"]')).to_have_attribute("required", "")
    await expect(p.locator('[data-k="wsp-port"]')).to_have_value("22")
    await p.locator('[data-k="wsp-host"]').fill("sftp.example.org")
    await p.locator('[data-k="wsp-benutzer"]').fill("alex")
    await p.locator('[data-k="wsp-verbinden"]').click()
    gezeigt = p.locator('[data-k="wsp-fingerabdruck"]')
    await expect(gezeigt).to_have_text("ssh-ed25519 SHA256:k3XbS0mGq1n7Vw9cTzQ2pLr8eYhJ4uAfD6sNoE5iKxw")
    await expect(p.locator('[data-k="wsp-passwort"]')).to_have_count(0)
    await p.screenshot(path=fotopfad("wsp-fingerabdruck.png"))
    await p.locator('[data-k="wsp-bestaetigen"]').click()
    await expect(p.locator('[data-k="wsp-schritt-1"]')).to_have_attribute("data-fertig", "1")
    await expect(p.locator('[data-k="wsp-schritt-1"] .wsp-schritt-kurz')).to_contain_text("alex@sftp.example.org, Port 22")
    await expect(p.locator('[data-k="wsp-adresse-kurz"]')).to_have_text("http.beispiel.example.org")
    await expect(p.locator('[data-k="wsp-schritt-2"]')).to_have_attribute("data-offen", "1")
    await warte_auf(p, "z.website.adresse === 'http.beispiel.example.org'")
    ohne_fehler("Webspace: Adresse und Zugang")
    schritt("Webspace: drei Schritte, die sich der Reihe nach öffnen; fehlt die Adresse der Website, fragt Schritt 1 danach und sie gilt für die ganze Website, Rechner und Benutzer Pflicht, Port 22; Fingerabdruck vor jedem Passwort und erst nach eigenem Vergleich bestätigt")

    # ------------------------------------------------ 2. Anmelden: abgelehnt, Schlüssel ansehen, Passwort
    feld = p.locator('[data-k="wsp-passwort"]')
    await expect(feld).to_have_attribute("type", "password")
    await expect(p.locator('[data-k="wsp-schritt-2"]')).to_contain_text("vergisst das Passwort")
    await feld.fill("ein-falsches-passwort")
    await p.locator('[data-k="wsp-anmelden-passwort"]').click()
    await expect(p.locator('[data-k="wsp-fehler-2"]')).to_contain_text("abgelehnt")
    await expect(feld).to_have_value("")
    await p.locator('[data-k="wsp-selbst-eintragen"]').click()
    oeffentlich = p.locator('[data-k="wsp-ssh-oeffentlich"]')
    await expect(oeffentlich).to_contain_text("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5")
    await p.locator('[data-k="wsp-ssh-kopieren"]').click()
    assert (await p.evaluate("() => navigator.clipboard.readText()")) == (await oeffentlich.inner_text()).strip()
    await expect(p.locator('[data-k="wsp-anmelden-schluessel"]')).to_be_enabled()
    await p.locator('[data-k="wsp-mit-passwort"]').click()
    await feld.fill("das-richtige-passwort")
    await p.locator('[data-k="wsp-anmelden-passwort"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Publishers Schlüssel steht auf dem Webspace, das Passwort ist vergessen.")
    await expect(p.locator('[data-k="wsp-schritt-2"]')).to_have_attribute("data-fertig", "1")
    await expect(p.locator('[data-k="wsp-schritt-2"] .wsp-schritt-kurz')).to_contain_text("Angemeldet mit SSH-Schlüssel")
    ohne_fehler("Webspace: Anmeldung")
    schritt("Webspace: abgelehntes Passwort leert das Feld; „Schlüssel selbst eintragen“ zeigt den öffentlichen Schlüssel zum Kopieren; mit dem Passwort trägt Publisher seinen Schlüssel ein und vergisst es")

    # ------------------------------------------------ 3. Web-Ordner: nicht gefunden, selbst gewählt, belegt
    # Gleich nach dem Anmelden sucht Publisher mit der Probedatei; hier erscheint sie nirgends.
    await expect(p.locator('[data-k="wsp-schritt-3"]')).to_have_attribute("data-offen", "1")
    await expect(p.locator('[data-k="wsp-nicht-gefunden"]')).to_contain_text("Web-Ordner nicht gefunden")
    await expect(p.locator('[data-k="wsp-nicht-gefunden"]')).to_contain_text("http.beispiel.example.org")
    await expect(p.locator('[data-k="wsp-ordner-pfad"]')).to_have_text("/home/alex")
    # Ein Ordnername ist fremder Text: Anführungszeichen, Klammer und Markup bleiben Zeichen und
    # brechen keine Kennung (CSS.escape, P.auswahl).
    fies = 'Alt "2019"] <b>fett'
    await p.locator('[data-k="wsp-ordner"]').get_by_role("button", name=fies, exact=True).click()
    await expect(p.locator('[data-k="wsp-ordner-pfad"]')).to_have_text("/home/alex/" + fies)
    await expect(p.locator('[data-k="wsp-ordner"] b')).to_have_count(0)
    await p.locator('[data-k="wsp-ordner-hoeher"]').click()
    await expect(p.locator('[data-k="wsp-ordner-pfad"]')).to_have_text("/home/alex")
    ohne_fehler("Webspace: Ordner mit fremdem Namen")
    await p.locator('[data-k="wsp-ordner"]').get_by_role("button", name="alte-seite", exact=True).click()
    await expect(p.locator('[data-k="wsp-ordner-pfad"]')).to_have_text("/home/alex/alte-seite")
    await p.locator('[data-k="wsp-ordner-waehlen"]').click()
    belegt = p.locator('[data-k="wsp-belegt"]')
    await expect(belegt).to_have_attribute("role", "alert")
    await expect(belegt.locator("code")).to_have_text(["index.php", "wp-config.php", "wp-content", "wp-login.php"])
    await expect(p.locator('[data-k="wsp-schritt-3"]')).not_to_have_attribute("data-fertig", "1")
    await p.screenshot(path=fotopfad("wsp-belegt.png"))
    await p.locator('[data-k="wsp-quarantaene"]').click()
    await expect(p.locator('[data-k="wsp-web-ordner"]')).to_contain_text("/home/alex/alte-seite")
    ohne_fehler("Webspace: Web-Ordner")
    schritt("Webspace: ohne Fund sagt Schritt 3 es und öffnet die Ordnerwahl; ein belegter Web-Ordner nennt seine vier Einträge, erst „In die Quarantäne“ wählt ihn")

    # ------------------------------------------------ Ohne HTTPS: nichts geht hinaus, dann die Adresse ändern
    ergebnis = p.locator('[data-k="wsp-adresse-ergebnis"]')
    await expect(ergebnis).to_contain_text("Publisher überträgt die Website erst, wenn sie über HTTPS erreichbar ist")
    await expect(p.locator('[data-k="wsp-schritt-3"]')).not_to_have_attribute("data-fertig", "1")
    await expect(p.locator('[data-k="wsp-adresse-pruefen"]')).to_be_visible()
    await expect(p.locator('[data-k="wsp-karte"]')).to_have_count(0)
    assert await p.evaluate("() => Verbindung.befehl('webspace_hochladen', {}).then(() => 'ok', f => f.code)") == "konflikt"
    # Die Adresse hat eine einzige Stelle: Schritt 1 nennt sie und führt zum Feld unter Website › Angaben.
    await p.locator('[data-k="wsp-aendern-1"]').click()
    await expect(adr).to_have_count(0)
    await expect(p.locator('[data-k="wsp-adresse-zeile"]')).to_contain_text("http.beispiel.example.org")
    await p.locator('[data-k="wsp-adresse-aendern"]').click()
    await expect(p).to_have_url(adresse(basis, "website", "angaben"))
    feld_adresse = p.locator('[data-k="ws-adresse"]')
    await expect(feld_adresse).to_be_focused()
    await feld_adresse.fill("beispiel.example.org")
    await feld_adresse.press("Tab")
    await expect(p.locator('[data-k="wan-stand"]')).to_have_text("Gespeichert")
    await p.locator('[data-k="nav-website-webspace"]').click()
    await expect(p.locator('[data-k="wsp-adresse-zeile"], [data-k="wsp-adresse-kurz"]').first).to_contain_text("beispiel.example.org")
    await expect(p.locator('[data-k="wsp-adresse-zeile"], [data-k="wsp-adresse-kurz"]').first).not_to_contain_text("http.")
    await p.locator('[data-k="wsp-adresse-pruefen"]').click()
    # Gibt es schon eine Veröffentlichung, geht sie gleich hinaus (docs/VEREINFACHUNG.md › Etappe 0).
    karte = p.locator('[data-k="wsp-karte"]')
    await expect(karte).to_be_visible()
    await expect(p.locator(".wsp")).to_have_attribute("data-eingerichtet", "1")
    await expect(p.locator('[data-k="wsp-karte-titel"]')).to_have_text("Online unter beispiel.example.org")
    await expect(p.locator('[data-k="wsp-karte-zeiten"]')).to_contain_text("Übertragen", timeout=8000)
    await expect(karte).to_have_attribute("data-stufe", "gruen")
    await expect(p.locator('[data-k="wsp-schritte"]')).to_have_count(0)
    await expect(p.locator('[data-k="wsp-einzelheiten-kopf"]')).to_have_attribute("aria-expanded", "false")
    await expect(p.locator('[data-k="wsp-hochladen"], [data-k="wsp-selbst"]')).to_have_count(0)
    await p.screenshot(path=fotopfad("wsp-karte.png"))
    ohne_fehler("Webspace: Statuskarte")
    schritt("Webspace: ohne HTTPS bleibt Schritt 3 offen und nichts geht hinaus (409); der Link an der Adresse führt zum Feld unter Website › Angaben, zurück „Adresse prüfen“; danach geht die Veröffentlichung von selbst hinaus und die Seite zeigt nur die Statuskarte (online unter, übertragen), die Einzelheiten zugeklappt")

    # ------------------------------------------------ Einzelheiten: Übertragung mit Fortschritt, Selbstprüfung
    await _einzelheiten(p)
    fortschritt = p.locator('[data-k="wsp-fortschritt"]')
    await expect(p.locator('[data-k="wsp-zuletzt"]')).to_be_visible()
    await expect(p.locator('[data-k="wsp-jetzt-hochladen"]')).to_have_text("Erneut übertragen")
    await p.locator('[data-k="wsp-jetzt-hochladen"]').click()
    await expect(fortschritt.first).to_be_visible()
    await expect(fortschritt.first).to_have_attribute("role", "status")
    await expect(p.locator('[data-k="wsp-jetzt-hochladen"]')).to_be_disabled()
    await p.screenshot(path=fotopfad("wsp-fortschritt.png"))
    await expect(fortschritt).to_have_count(0, timeout=8000)
    await p.locator('[data-k="wsp-pruefen"]').click()
    await expect(p.locator('.wsp-punkte > li')).to_have_count(8)
    await expect(p.locator('[data-k="wsp-stufe"]')).to_have_attribute("data-stufe", "gelb")
    await expect(p.locator('[data-k="wsp-punkt-briefkasten"]')).to_have_attribute("data-stufe", "gelb")
    await expect(p.locator('[data-k="wsp-punkt-startseite"]')).to_have_attribute("data-stufe", "gruen")
    await expect(p.locator('[data-k="wsp-karte-zeiten"]')).to_contain_text("geprüft")
    await p.screenshot(path=fotopfad("wsp-eingerichtet.png"), full_page=True)
    ohne_fehler("Webspace: Übertragung und Selbstprüfung")
    schritt("Webspace: unter den Einzelheiten „Erneut übertragen“ mit Fortschritt (Status für Vorlesende), Selbstprüfung mit acht Punkten; die Karte nennt die Prüfung")

    # ------------------------------------------------ Ein Fehlschlag: eine Meldung mit einer Handlung
    await _aendern(p, 'z.webspace.testHochladenFehler = "webspace_rechte";')
    await p.locator('[data-k="wsp-jetzt-hochladen"]').click()
    meldung = p.locator('[data-k="wsp-meldung-gescheitert"]')
    await expect(meldung).to_contain_text("ist gescheitert", timeout=8000)
    await expect(karte).to_have_attribute("data-stufe", "gelb")
    await expect(meldung.locator("button, a")).to_have_count(1)
    await meldung.locator('[data-k="wsp-meldung-nochmal"]').click()
    await expect(meldung).to_have_count(0, timeout=8000)
    await expect(karte).to_have_attribute("data-stufe", "gruen")
    ohne_fehler("Webspace: Fehlschlag")
    schritt("Webspace: eine gescheiterte Übertragung steht gelb auf der Karte mit genau einer Handlung, „Erneut versuchen“")

    # ------------------------------------------------ Übersicht nennt den Webspace
    await p.goto(adresse(basis, "website"))
    await expect(p.locator('.pb-seite')).to_contain_text("Webspace")
    await p.goto(adresse(basis, "website", "webspace"))
    await expect(p.locator(".wsp")).to_have_attribute("data-eingerichtet", "1")

    # ------------------------------------------------ Anderer Host-Schlüssel
    await _aendern(p, "z.webspace.testAnders = true;")
    await _einzelheiten(p)
    await p.locator('[data-k="wsp-aendern-1"]').click()
    await p.locator('[data-k="wsp-verbinden"]').click()
    anders = p.locator('[data-k="wsp-anders"]')
    await expect(anders).to_have_attribute("role", "alert")
    await expect(anders).to_contain_text("SHA256:k3XbS0mGq1n7Vw9cTzQ2pLr8eYhJ4uAfD6sNoE5iKxw")
    await expect(anders).to_contain_text("SHA256:Q9pW2eR7tY4uI1oP6aS3dF8gH5jK0lZxC2vB7nM4qLs")
    await expect(anders).to_contain_text("vergisst Publisher die Anmeldung")
    await p.locator('[data-k="wsp-neu-verbinden"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Publisher hat die Anmeldung vergessen.")
    await expect(p.locator('[data-k="wsp-fingerabdruck"]')).to_contain_text("SHA256:Q9pW2eR7tY4uI1oP6aS3dF8gH5jK0lZxC2vB7nM4qLs")
    await expect(p.locator('[data-k="wsp-karte"]')).to_have_count(0)
    await p.locator('[data-k="wsp-bestaetigen"]').click()
    await expect(p.locator('[data-k="wsp-schritt-1"]')).to_have_attribute("data-fertig", "1")
    await expect(p.locator('[data-k="wsp-schritt-2"]')).not_to_have_attribute("data-fertig", "1")
    # Neu angemeldet, bleibt der gewählte Web-Ordner: Die Seite zeigt gleich wieder die Karte.
    await p.locator('[data-k="wsp-passwort"]').fill("das-richtige-passwort")
    await p.locator('[data-k="wsp-anmelden-passwort"]').click()
    await expect(karte).to_be_visible()
    await _einzelheiten(p)
    await expect(p.locator('[data-k="wsp-schritt-3"] .wsp-schritt-kurz')).to_contain_text("/home/alex/alte-seite")
    ohne_fehler("Webspace: anderer Host-Schlüssel")
    schritt("Webspace: anderer Host-Schlüssel warnt mit gemerktem und neuem Fingerabdruck; erst „Neu verbinden“ zeigt ihn zum Bestätigen und vergisst die Anmeldung; neu angemeldet bleibt der Web-Ordner")

    # ------------------------------------------------ 390 px, dann Trennen
    await p.set_viewport_size({"width": 390, "height": 844})
    await bereit(p)
    await ohne_waagrecht(p, 390, "Webspace 390 px")
    await p.screenshot(path=fotopfad("wsp-390.png"), full_page=True)
    await p.set_viewport_size({"width": 1440, "height": 900})
    await bereit(p)
    await p.locator('[data-k="wsp-trennen"]').click()
    frage = p.locator('[data-k="wsp-trennen-frage"]')
    await expect(frage).to_be_visible()
    await expect(frage).to_contain_text("SSH-Schlüssel verlassen den Schlüsselbund")
    await frage.locator('[data-k="wsp-trennen-ja"]').click()
    await expect(frage).to_have_count(0)
    await expect(p.locator('[data-k="wsp-schritt-1"]')).to_have_attribute("data-offen", "1")
    await expect(p.locator('[data-k="wsp-host"]')).to_have_value("")
    await expect(p.locator(".wsp")).not_to_have_attribute("data-eingerichtet", "1")
    ohne_fehler("Webspace: Trennen")
    schritt("Webspace: 390 px ohne waagrechtes Scrollen; Trennen mit Rückfrage beginnt wieder bei Schritt 1")

    # ------------------------------------------------ Noch einmal: Der Web-Ordner findet sich von selbst
    await _aendern(p, "z.webspace.testOhneSchluessel = true;")
    await p.locator('[data-k="wsp-host"]').fill("sftp.example.org")
    await p.locator('[data-k="wsp-benutzer"]').fill("alex")
    await p.locator('[data-k="wsp-verbinden"]').click()
    await p.locator('[data-k="wsp-bestaetigen"]').click()
    await p.locator('[data-k="wsp-passwort"]').fill("ein-anderes-passwort")
    await p.locator('[data-k="wsp-anmelden-passwort"]').click()
    await expect(karte).to_be_visible(timeout=8000)
    await _einzelheiten(p)
    await expect(p.locator('[data-k="wsp-schritt-2"] .wsp-schritt-kurz')).to_contain_text("Dein Webspace nimmt keine Schlüssel an; das Passwort liegt im Schlüsselbund")
    await expect(p.locator('[data-k="wsp-schritt-3"] .wsp-schritt-kurz')).to_contain_text("/home/alex/public_html")
    ohne_fehler("Webspace: zweites Einrichten")
    schritt("Webspace: neu eingerichtet findet die Probedatei den Web-Ordner public_html von selbst, die Website geht hinaus; ein Webspace ohne Schlüssel behält das Passwort im Schlüsselbund")
    await k.close()


async def abgleich_100(b, basis):
    """Website › Webspace › Abgleich und Quarantäne (website_webspace.js, docs/UMBAU.md 12.4): der letzte
    Abgleich nach der Übertragung ist grün; ein Abgleich auf Knopfdruck läuft im Hintergrund und findet
    Fremdes, eine fehlende und eine veränderte Datei. Mit automatischer Reparatur liegt das Fremde danach
    in der Quarantäne; Namen und Sätze bleiben Text (ein Name mit HTML wird kein Element). Die
    Seitenleiste zählt die Funde, die Übersicht nennt den roten Abgleich. Ohne Reparatur bleibt es offen,
    bis „Jetzt reparieren“; was der Webserver anders ausliefert, bleibt rot ohne Reparaturknopf. In der
    Quarantäne hat nur Eigenes einen Löschknopf, und gelöscht wird erst nach Rückfrage."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = _beobachter(p)
    dialoge = []

    async def dialog(d):
        dialoge.append(d.message)
        await d.dismiss()
    p.on("dialog", dialog)
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await nav_auf(p, "website")
    nav = p.locator('[data-k="nav-website-webspace"]')
    await nav.click()
    await expect(p).to_have_url(adresse(basis, "website", "webspace"))
    await expect(p.locator('[data-k="wsp-karte"]')).to_have_attribute("data-stufe", "gruen")

    # ------------------------------------------------ „Website ansehen“: online im Browser des Systems
    await p.goto(adresse(basis, "website"))
    await expect(p.locator('a[data-k="wu-zur-website"]')).to_have_attribute("href", "/")
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialog = true; })")
    await p.reload()
    await p.locator('button[data-k="wu-zur-website"]').click()
    await p.wait_for_function("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen().imBrowser === 'https://beispiel.example.org/'")
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { delete w.dialog; delete w.imBrowser; })")
    ohne_fehler("Website ansehen")
    schritt("Website ansehen: ohne Programmfenster die Vorschau, im Programmfenster die geprüfte Adresse im Browser des Systems")
    await p.goto(adresse(basis, "website", "webspace"))
    await _einzelheiten(p)

    # ------------------------------------------------ Ausgangslage: grün, Quarantäne mit zwei Einträgen
    stufe = p.locator('[data-k="wsp-abgleich-stufe"]')
    saetze = p.locator('[data-k="wsp-abgleich-saetze"]')
    await expect(stufe).to_have_attribute("data-stufe", "gruen")
    await expect(stufe).to_contain_text("nach der Übertragung")
    await expect(saetze).to_contain_text("stimmt mit der Website überein")
    await expect(p.locator('[data-k="wsp-reparieren"]')).to_have_count(0)
    schalter = p.locator('[data-k="wsp-reparieren-schalter"]')
    await expect(schalter).to_have_attribute("role", "switch")
    await expect(schalter).to_have_attribute("aria-checked", "true")
    q = p.locator('[data-k="wsp-q-liste"] > li')
    await expect(q).to_have_count(2)
    await expect(q.nth(0)).to_have_attribute("data-anlass", "einrichtung")
    await expect(q.nth(0)).to_contain_text("Bei der Einrichtung verschoben")
    await expect(q.nth(0).locator('[data-k="wsp-q-loeschen-0"]')).to_be_visible()
    await expect(q.nth(1)).to_have_attribute("data-anlass", "unbekannt")
    await expect(q.nth(1).locator("button")).to_have_count(0)
    await expect(q.nth(1)).to_contain_text("Lösche es selbst per SFTP")
    assert await nav.get_attribute("data-zahl") is None, "grün: keine Zahl"
    ohne_fehler("Abgleich: Ausgangslage")
    schritt("Abgleich: grün nach der Übertragung, Schalter „Automatisch reparieren“ an; Quarantäne mit Ordner der Einrichtung (löschbar) und fremder Datei (ohne Löschknopf)")

    # ------------------------------------------------ Fremdes: im Hintergrund gefunden und repariert
    await _aendern(p, 'z.webspace.testAbgleich = "fremd";')
    await p.locator('[data-k="wsp-abgleichen"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Abgleich läuft.")
    await expect(p.locator('[data-k="wsp-abgleich-laeuft"]')).to_have_attribute("role", "status")
    await expect(p.locator('[data-k="wsp-abgleichen"]')).to_be_disabled()
    await expect(stufe).to_have_attribute("data-stufe", "rot", timeout=8000)
    await expect(p.locator('[data-k="wsp-abgleich-laeuft"]')).to_have_count(0)
    await expect(saetze).to_contain_text("shell.php")
    await expect(saetze).to_contain_text("<img src=x onerror=alert(1)>.html")
    await expect(saetze).to_contain_text("stimmen sie jetzt")
    await expect(stufe).to_contain_text("4 repariert")
    await expect(p.locator('[data-k="wsp-abgleich-offen"]')).to_have_count(0)
    await expect(q).to_have_count(3)
    await expect(q.nth(0)).to_have_attribute("data-anlass", "abgleich")
    await expect(q.nth(0)).to_contain_text("<img src=x onerror=alert(1)>.html")
    await expect(p.locator(".wsp img")).to_have_count(0)
    assert not dialoge, dialoge
    await expect(nav).to_have_attribute("data-zahl", "4")
    await expect(nav).to_have_attribute("aria-label", "Webspace (Abgleich: 4 Funde)")
    # Auf der Karte: eine Meldung; repariert ist schon, also führt sie zu den Einzelheiten.
    await expect(p.locator('[data-k="wsp-karte"]')).to_have_attribute("data-stufe", "gelb")
    await expect(p.locator('[data-k="wsp-meldung-abgleich"]')).to_contain_text("Abweichungen gefunden")
    await expect(p.locator('[data-k="wsp-meldung-ansehen"]')).to_be_visible()
    await p.screenshot(path=fotopfad("wsp-abgleich-rot.png"), full_page=True)
    ohne_fehler("Abgleich: Fremdes repariert")
    schritt("Abgleich: „Jetzt abgleichen“ läuft im Hintergrund (Status für Vorlesende), rot mit vier Reparaturen, das Fremde in der Quarantäne; ein Name mit HTML bleibt Text; die Seitenleiste zählt 4 Funde")

    # ------------------------------------------------ Übersicht nennt dieselbe Meldung wie die Karte
    await p.goto(adresse(basis, "website"))
    zeile = p.locator('[data-k="wu-pruef-webspace"]')
    await expect(zeile).to_have_attribute("data-warn", "1")
    await expect(zeile).to_contain_text("Abweichungen gefunden")
    await expect(p.locator('[data-k="wu-pruef-abgleich"]')).to_have_count(0)
    # Unter „Zu tun“ derselbe Satz mit dem Knopf zum Webspace.
    await expect(p.locator('[data-k="wu-tun-webspace"]')).to_contain_text("Abweichungen gefunden")
    await expect(p.locator('[data-k="wu-tun-webspace-knopf"]')).to_have_attribute("href", "/admin/website/webspace")
    await p.locator('[data-k="wu-tun-webspace-knopf"]').click()
    await expect(p).to_have_url(adresse(basis, "website", "webspace"))
    await _einzelheiten(p)
    ohne_fehler("Abgleich: Übersicht")

    # ------------------------------------------------ Ohne Reparatur: offen bis „Jetzt reparieren“
    await schalter.click()
    await expect(p.locator(".pb-toast")).to_contain_text("Automatische Reparatur aus.")
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await _aendern(p, 'z.webspace.testAbgleich = "fremd";')
    await p.locator('[data-k="wsp-abgleichen"]').click()
    offen = p.locator('[data-k="wsp-abgleich-offen"]')
    await expect(offen).to_contain_text("Noch offen: 4", timeout=8000)
    await expect(saetze).to_contain_text("Die automatische Reparatur ist aus.")
    await expect(q).to_have_count(3)
    # Offenes lässt sich gleich von der Karte reparieren.
    await expect(p.locator('[data-k="wsp-reparieren"]')).to_be_visible()
    await p.locator('[data-k="wsp-meldung-reparieren"]').click()
    await expect(offen).to_have_count(0, timeout=8000)
    await expect(stufe).to_contain_text("4 repariert")
    await expect(q).to_have_count(4)
    await expect(schalter).to_have_attribute("aria-checked", "false")
    ohne_fehler("Abgleich: ohne Reparatur")
    schritt("Abgleich: Übersicht nennt ihn rot mit Link; Reparatur aus, dann „Noch offen: 4“ und nichts verschoben; „Jetzt reparieren“ auf der Karte repariert einmal, der Schalter bleibt aus")

    # ------------------------------------------------ Der Webserver liefert anders aus
    await _aendern(p, 'z.webspace.testAbgleich = "anders";')
    await p.locator('[data-k="wsp-abgleichen"]').click()
    await expect(saetze).to_contain_text("anders aus", timeout=8000)
    await expect(stufe).to_have_attribute("data-stufe", "rot")
    await expect(p.locator('[data-k="wsp-reparieren"]')).to_have_count(0)
    await expect(nav).to_have_attribute("data-zahl", "1")
    await _aendern(p, "delete z.webspace.testAbgleich;")
    await p.locator('[data-k="wsp-abgleichen"]').click()
    await expect(stufe).to_have_attribute("data-stufe", "gruen", timeout=8000)
    await expect(stufe).to_contain_text("auf Knopfdruck")
    await expect(nav).not_to_have_attribute("data-zahl", "1")
    ohne_fehler("Abgleich: anders ausgeliefert")
    schritt("Abgleich: was der Webserver anders ausliefert, bleibt rot ohne „Jetzt reparieren“; danach wieder grün, die Zahl verschwindet")

    # ------------------------------------------------ Quarantäne: erst nach Rückfrage gelöscht
    # Nach dem Abgleich lädt die Seite die Quarantäne neu; das Foto wartet, bis der Abschnitt steht.
    await expect(q.first).to_be_visible()
    for versuch in range(5):
        try:
            await p.locator('[data-k="wsp-quarantaene-abschnitt"]').screenshot(path=fotopfad("wsp-quarantaene.png"))
            break
        except Exception as f:
            if "not attached" not in str(f) or versuch == 4:
                raise
            await p.wait_for_timeout(250)
    erster = q.nth(0)
    name = (await erster.locator("code").first.inner_text()).strip()
    assert name.startswith("abgleich-"), name
    await erster.locator('[data-k="wsp-q-loeschen-0"]').click()
    frage = p.locator('[data-k="wsp-q-frage"]')
    await expect(frage).to_be_visible()
    await expect(frage).to_contain_text(name)
    await expect(frage).to_contain_text("nicht rückgängig")
    await p.keyboard.press("Escape")
    await expect(frage).to_have_count(0)
    await expect(q).to_have_count(4)
    await erster.locator('[data-k="wsp-q-loeschen-0"]').click()
    await frage.locator('[data-k="wsp-q-ja"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Aus der Quarantäne gelöscht.")
    await expect(q).to_have_count(3)
    await expect(p.locator('[data-k="wsp-q-liste"]')).not_to_contain_text(name)
    ohne_fehler("Quarantäne: Löschen")
    schritt("Quarantäne: „Endgültig löschen“ fragt nach (Name, nicht rückgängig), Esc bricht ab, „Endgültig löschen“ entfernt den Ordner")

    # ------------------------------------------------ 390 px
    await p.set_viewport_size({"width": 390, "height": 844})
    await bereit(p)
    await ohne_waagrecht(p, 390, "Abgleich 390 px")
    await p.screenshot(path=fotopfad("wsp-abgleich-390.png"), full_page=True)
    ohne_fehler("Abgleich: 390 px")
    schritt("Abgleich und Quarantäne: 390 px ohne waagrechtes Scrollen")
    await k.close()


async def notfall_100(b, basis):
    """Website › Webspace › Notfallsicherung (website_webspace.js, docs/SICHERUNG.md): Größe, Zeit und
    Name der letzten; der Schalter „Originale der Bilder und Dateien mitnehmen“ (an, aus, gemerkt); „Jetzt
    sichern“ läuft im Hintergrund (Status für Vorlesende) und bringt eine kleinere ohne Originale; ein
    Fehlschlag steht mit Satz da; ist die Sperre von publisher/ nicht bestätigt, sagt die Seite gelb
    warum, und „Jetzt sichern“ ist gesperrt; ohne eingerichtete Sicherung führt ein Link zu
    Einstellungen › Sicherung; 390 px."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = _beobachter(p)
    await p.goto(adresse(basis, "website", "webspace") + "?neu")
    await expect(p.locator('[data-k="wsp-karte-zeiten"]')).to_contain_text("gesichert")
    await _einzelheiten(p)
    abschnitt = p.locator('[data-k="wsp-notfall"]')
    await expect(abschnitt).to_be_visible()
    await expect(abschnitt.locator("h3")).to_have_text("Notfallsicherung")
    letzte = p.locator('[data-k="wsp-notfall-letzte"]')
    datei = p.locator('[data-k="wsp-notfall-datei"]')
    await expect(letzte).to_contain_text("Letzte Notfallsicherung:")
    await expect(letzte).to_contain_text("50,3 MB")
    await expect(datei).to_have_text(re.compile(r"^notfall-\d{8}-\d{6}-[0-9a-f]{8}\.age$"))
    erste = await datei.text_content()
    await expect(p.locator('[data-k="wsp-notfall-grund"]')).to_have_count(0)
    knopf = p.locator('[data-k="wsp-notfall-hochladen"]')
    await expect(knopf).to_be_enabled()
    await expect(knopf).to_have_text("Jetzt sichern")
    schalter = p.locator('[data-k="wsp-notfall-originale"]')
    await expect(schalter).to_have_attribute("role", "switch")
    await expect(schalter).to_have_attribute("aria-checked", "true")
    await expect(schalter).to_have_attribute("aria-label", "Originale der Bilder und Dateien mitnehmen")
    schritt("Notfallsicherung: die letzte mit Zeit, Größe und Name; „Jetzt sichern“ bereit; „Originale der Bilder und Dateien mitnehmen“ an")

    # ------------------------------------------------ Ohne Originale, auf Knopfdruck
    await schalter.click()
    await expect(schalter).to_have_attribute("aria-checked", "false")
    await expect(p.locator(".pb-toast")).to_contain_text("Die Originale bleiben weg.")
    await knopf.click()
    await expect(p.locator(".pb-toast").last).to_contain_text("Notfallsicherung läuft.")
    await expect(p.locator('[data-k="wsp-notfall-laeuft"]')).to_have_attribute("role", "status")
    await expect(knopf).to_be_disabled()
    await expect(datei).not_to_have_text(erste, timeout=8000)
    await expect(p.locator('[data-k="wsp-notfall-laeuft"]')).to_have_count(0)
    await expect(letzte).to_contain_text("6,8 MB")
    await expect(knopf).to_be_enabled()
    await p.goto(adresse(basis, "website", "webspace"))
    await _einzelheiten(p)
    await expect(schalter).to_have_attribute("aria-checked", "false")
    schritt("Ohne Originale (gemerkt): „Jetzt sichern“ läuft im Hintergrund mit Status, danach die neue, kleinere Notfallsicherung")

    # ------------------------------------------------ Fehlschlag
    await _aendern(p, 'z.webspace.testNotfall = "fehler";')
    await knopf.click()
    gescheitert = p.locator('[data-k="wsp-notfall-gescheitert"]')
    await expect(gescheitert).to_contain_text("ist gescheitert", timeout=8000)
    await expect(gescheitert).to_contain_text("Der Webspace war nicht erreichbar.")
    await expect(letzte).to_be_visible()
    schritt("Ein Fehlschlag steht mit Satz unter der letzten gelungenen")

    # ------------------------------------------------ Sperre nicht bestätigt: gelb, warum
    await _aendern(p, 'z.webspace.testNotfall = "sperre";')
    await p.goto(adresse(basis, "website", "webspace"))
    await expect(p.locator('[data-k="wsp-meldung-notfall"]')).to_contain_text("Keine Notfallsicherung")
    await p.locator('[data-k="wsp-meldung-ansehen"]').click()
    grund = p.locator('[data-k="wsp-notfall-grund"]')
    await expect(grund).to_have_attribute("data-art", "warnung")
    await expect(grund).to_contain_text("Keine Notfallsicherung")
    await expect(grund).to_contain_text("AllowOverride All")
    await expect(knopf).to_be_disabled()
    await bereit(p)
    await abschnitt.screenshot(path=fotopfad("wsp-notfall-gesperrt.png"))
    schritt("publisher/ im Web-Ordner ohne bestätigte Sperre: die Karte meldet es und führt zu den Einzelheiten, dort der gelbe Hinweis mit Grund, „Jetzt sichern“ gesperrt")

    # ------------------------------------------------ Ohne Sicherung: Link zu Einstellungen › Sicherung
    await _aendern(p, 'delete z.webspace.testNotfall; z.sicherung.eingerichtet = false;')
    await p.goto(adresse(basis, "website", "webspace"))
    # Die Karte führt mit genau einer Handlung zu Einstellungen › Sicherung.
    await expect(p.locator('[data-k="wsp-meldung-notfall"]')).to_contain_text("noch nicht eingerichtet")
    await _einzelheiten(p)
    await expect(grund).to_contain_text("noch nicht eingerichtet")
    await expect(p.locator('[data-k="wsp-notfall-einrichten"]')).to_have_text(re.compile("Sicherung einrichten"))
    link = p.locator('[data-k="wsp-meldung-einrichten"]')
    await expect(link).to_have_text(re.compile("Sicherung einrichten"))
    await link.click()
    await expect(p).to_have_url(adresse(basis, "einstellungen", "sicherung"))
    schritt("Ohne eingerichtete Sicherung: Karte und Einzelheiten gelb mit Link zu Einstellungen › Sicherung")

    # ------------------------------------------------ 390 px
    await _aendern(p, 'z.sicherung.eingerichtet = true;')
    await p.goto(adresse(basis, "website", "webspace"))
    await _einzelheiten(p)
    await expect(abschnitt).to_be_visible()
    await p.set_viewport_size({"width": 390, "height": 844})
    await bereit(p)
    await ohne_waagrecht(p, 390, "Notfallsicherung 390 px")
    await abschnitt.screenshot(path=fotopfad("wsp-notfall-390.png"))
    ohne_fehler("Notfallsicherung")
    schritt("Notfallsicherung: 390 px ohne waagrechtes Scrollen")
    await k.close()


async def briefkasten_100(b, basis):
    """Briefkasten (briefkasten.js) und Website › Kontaktformular (Zustand, Benachrichtigung)."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    await k.grant_permissions(["clipboard-read", "clipboard-write"], origin=basis)
    p = await k.new_page()
    ohne_fehler = _beobachter(p)
    await p.goto(adresse(basis) + "?neu")
    nav = p.locator('[data-k="nav-briefkasten"]')
    await expect(nav).to_have_attribute("data-zahl", "2")
    await expect(nav).to_have_attribute("aria-label", "Briefkasten (2 ungelesen)")
    await expect(p.locator('[data-k="nav-briefkasten-zahl"]')).to_have_text("2")

    # ------------------------------------------------ Liste
    await nav.click()
    await expect(p).to_have_url(adresse(basis, "briefkasten"))
    await krumen_sind(p, titel="Briefkasten")
    await expect(p).to_have_title("Briefkasten · Publisher")
    zeilen = p.locator(".bk-liste > li")
    await expect(zeilen).to_have_count(3)
    await expect(zeilen.locator(".bk-absender")).to_have_text(["anfrage@example.org", "Kim Beispiel", "Robin Beispiel"])
    await expect(p.locator(".bk-liste > li[data-ungelesen]")).to_have_count(2)
    await expect(zeilen.nth(0).locator(".bk-betreff")).to_contain_text("(ohne Betreff)")
    # Der Schlüssel steht unter Einstellungen › Sicherung und Schlüssel; hier ist dazu nichts zu tun.
    await expect(p.locator('[data-k^="bk-schluessel"], [data-k="bk-wechseln"]')).to_have_count(0)
    await expect(p.locator('[data-k="bk-zuletzt"]')).to_contain_text("Zuletzt abgeholt")
    await expect(p.locator('[data-k="reiter-ungelesen"] .pb-zaehler')).to_have_text("2")
    await p.screenshot(path=fotopfad("bk-liste.png"))
    await p.locator('[data-k="reiter-ungelesen"]').click()
    await expect(p).to_have_url(adresse(basis, "briefkasten", "ungelesen"))
    await expect(zeilen).to_have_count(2)
    await p.locator('[data-k="reiter-alle"]').click()
    await expect(zeilen).to_have_count(3)
    ohne_fehler("Briefkasten: Liste")
    schritt("Briefkasten: Zahl der ungelesenen in der Seitenleiste (auch für Vorlesende), Liste neueste zuerst, Reiter Alle und Ungelesen")

    # ------------------------------------------------ Ein Brief: nur Text
    await zeilen.nth(0).locator("a.bk-zeile-link").click()
    await expect(p).to_have_url(re.compile("/admin/briefkasten/[0-9a-f-]{36}$"))
    await krumen_sind(p, "Briefkasten", titel="(ohne Betreff)")
    nachricht = p.locator('[data-k="bk-nachricht"]')
    await expect(nachricht).to_contain_text("Ist <b>dieser Text</b> fett? Und was macht <script>alert(1)</script> hier?")
    assert await nachricht.evaluate("n => n.children.length") == 0, "die Nachricht ist nur Text"
    await expect(nachricht).to_have_css("white-space", "pre-wrap")
    await expect(p.locator(".bk-brief a")).to_have_count(0)
    await expect(p.locator('[data-k="bk-email"]')).to_have_text("anfrage@example.org")
    await expect(p.locator('[data-k="bk-seite"]')).to_have_text("/en/contact")
    await p.locator('[data-k="bk-kopieren"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Adresse kopiert.")
    assert await p.evaluate("() => navigator.clipboard.readText()") == "anfrage@example.org"
    # Geöffnet ist gelesen: die Zahl sinkt.
    await expect(nav).to_have_attribute("data-zahl", "1")
    await p.screenshot(path=fotopfad("bk-brief.png"))
    await p.locator('[data-k="bk-brief-gelesen"]').click()
    await expect(nav).to_have_attribute("data-zahl", "2")
    await expect(p.locator('[data-k="bk-brief-gelesen"]')).to_contain_text("Als gelesen markieren")
    ohne_fehler("Briefkasten: ein Brief")
    schritt("Briefkasten: ein Brief nur als Text (HTML und <script> bleiben Zeichen, kein Link), Adresse kopiert, geöffnet ist gelesen, wieder ungelesen")

    # ------------------------------------------------ Löschen mit Rückfrage
    await p.locator('[data-k="bk-brief-loeschen"]').click()
    frage = p.locator('[data-k="bk-loeschen-frage"]')
    await expect(frage).to_be_visible()
    await expect(frage).to_contain_text("Sicherung von vorher")
    await frage.locator('[data-k="bk-loeschen-ja"]').click()
    await expect(p).to_have_url(adresse(basis, "briefkasten"))
    await expect(p.locator(".pb-toast")).to_contain_text("Brief gelöscht.")
    await expect(zeilen).to_have_count(2)
    await expect(nav).to_have_attribute("data-zahl", "1")
    ohne_fehler("Briefkasten: Löschen")

    # ------------------------------------------------ Jetzt abholen, Menü einer Zeile
    await p.locator('[data-k="bk-abholen"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Abgeholt: 1 neuer Brief.")
    await expect(zeilen).to_have_count(3)
    await expect(zeilen.nth(0).locator(".bk-absender")).to_have_text("Charlie Probst")
    await expect(nav).to_have_attribute("data-zahl", "2")
    kim = p.locator(".bk-liste > li", has_text="Kim Beispiel")
    await kim.locator(".pb-zeilen-mehr").click()
    await p.locator('[data-k^="bk-gelesen-"]:visible').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Als gelesen markiert.")
    await expect(kim).not_to_have_attribute("data-ungelesen", "1")
    await expect(nav).to_have_attribute("data-zahl", "1")
    ohne_fehler("Briefkasten: Abholen")
    schritt("Briefkasten: Löschen mit Rückfrage (endgültig, Sicherung erwähnt), „Jetzt abholen“ bringt einen neuen Brief, Menü „⋯“ markiert gelesen")

    # ------------------------------------------------ Schlüssel: Einstellungen › Sicherung und Schlüssel
    await p.goto(adresse(basis, "einstellungen", "sicherung"))
    abschnitt = p.locator("#pe-sicherung")
    schluessel = abschnitt.locator('[data-k="bk-schluessel"]')
    await expect(schluessel).to_contain_text("Schlüssel des Briefkastens")
    await expect(schluessel).to_contain_text("Den privaten Schlüssel hat nur Publisher auf diesem Rechner.")
    await expect(schluessel.locator('[data-k="bk-schluessel-nr"]')).to_contain_text("Schlüssel Nr. 1")
    await expect(schluessel.locator('[data-k="bk-schluessel-nr"]')).to_contain_text("Auf dem Webspace seit")
    await expect(schluessel.locator('[data-k="bk-alte"]')).to_have_count(0)
    # Er steht direkt unter dem Wiederherstellungsschlüssel.
    folge = await abschnitt.locator('[data-k="wk-erneuern"], [data-k="bk-wechseln"], [data-k="wk-wiederherstellen"]').evaluate_all("l => l.map(x => x.dataset.k)")
    assert folge[:2] == ["wk-erneuern", "bk-wechseln"], folge
    wechseln = schluessel.locator('[data-k="bk-wechseln"]')
    await expect(wechseln).to_have_text("Schlüssel wechseln …")
    frage = p.locator('[data-k="bk-wechseln-frage"]')
    # Esc bricht ab: Der Schlüssel bleibt, der Fokus kehrt an den Knopf zurück.
    await wechseln.click()
    await expect(frage).to_contain_text("Schlüssel des Briefkastens wechseln?")
    await p.keyboard.press("Escape")
    await expect(frage).to_have_count(0)
    await expect(wechseln).to_be_focused()
    await expect(schluessel.locator('[data-k="bk-schluessel-nr"]')).to_contain_text("Schlüssel Nr. 1")
    # Ein Seitenwechsel nimmt eine offene Rückfrage nicht mit.
    await wechseln.click()
    await expect(frage).to_be_visible()
    await p.go_back()
    await expect(p).to_have_url(adresse(basis, "briefkasten"))
    await expect(frage).to_have_count(0)
    await p.go_forward()
    await expect(wechseln).to_be_visible()
    await expect(frage).to_have_count(0)
    await wechseln.click()
    await frage.locator('[data-k="bk-wechseln-ja"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Neuer Schlüssel Nr. 2.")
    await expect(schluessel.locator('[data-k="bk-schluessel-nr"]')).to_contain_text("Schlüssel Nr. 2")
    await expect(schluessel.locator('[data-k="bk-alte"]')).to_contain_text("1 früherer Schlüssel bleibt")
    await p.screenshot(path=fotopfad("bk-schluessel-einstellungen.png"))
    # Im Briefkasten steht danach eine Zeile mit dem Weg dorthin.
    await p.goto(adresse(basis, "briefkasten"))
    hinweis = p.locator('[data-k="bk-schluessel-neu"]')
    await expect(hinweis).to_contain_text("Schlüssel gewechselt")
    await expect(p.locator('[data-k="bk-wechseln"], [data-k="bk-schluessel-nr"]')).to_have_count(0)
    await p.screenshot(path=fotopfad("bk-schluessel-hinweis.png"))
    await hinweis.locator('[data-k="bk-zum-schluessel"]').click()
    await expect(p).to_have_url(adresse(basis, "einstellungen", "sicherung"))
    await expect(p.locator("#pe-sicherung-titel")).to_be_focused()
    ohne_fehler("Briefkasten: Schlüssel")
    schritt("Einstellungen › Sicherung und Schlüssel: Schlüssel des Briefkastens anzeigen und mit Rückfrage wechseln (Esc bricht ab, der frühere bleibt); im Briefkasten danach nur die Zeile „Schlüssel gewechselt“ mit dem Weg dorthin")
    await p.goto(adresse(basis, "briefkasten"))
    await expect(zeilen).to_have_count(3)

    # ------------------------------------------------ Probe: gescheitert, dann bestanden
    await _aendern(p, 'z.briefkasten.probe = null; z.briefkasten.testProbe = "gescheitert";')
    await p.reload()
    await expect(p.locator('[data-k="bk-probe-fehlt"]')).to_be_visible()
    await p.locator('[data-k="bk-probe"]').click()
    gescheitert = p.locator('[data-k="bk-probe-gescheitert"]')
    await expect(gescheitert).to_be_visible()
    await expect(gescheitert).to_have_attribute("role", "alert")
    await expect(gescheitert).to_contain_text("PHP")
    await p.locator('[data-k="bk-probe"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Probe bestanden")
    await expect(p.locator('[data-k^="bk-probe-"]')).to_have_count(0)
    ohne_fehler("Briefkasten: Probe")
    schritt("Briefkasten: Probe gescheitert mit Grund, wiederholt bestanden")

    # ------------------------------------------------ Zwischenserver, Tagesgrenze, Grenzen des Abholens
    await _aendern(p, 'z.briefkasten.probe.zwischenserver = true; z.briefkasten.probe.text = "Der Briefkasten nimmt Briefe an. Vor dem Webspace steht aber ein Zwischenserver (etwa ein CDN)."; '
                      'z.briefkasten.tagesdeckel = new Date().toISOString().slice(0, 10); Object.assign(z.briefkasten.abgeholt, { zurueckgestellt: 3, quarantaeneVoll: 2 });')
    await p.reload()
    await expect(p.locator('[data-k="bk-probe-privat"]')).to_contain_text("Zwischenserver (etwa ein CDN)")
    await expect(p.locator('[data-k="bk-tagesdeckel"]')).to_contain_text("Das Formular war am")
    await expect(p.locator('[data-k="bk-tagesdeckel"]')).to_contain_text("Absage")
    await expect(p.locator('[data-k="bk-quarantaene-voll"]')).to_contain_text("2 Einträge")
    await expect(p.locator('[data-k="bk-zurueckgestellt"]')).to_contain_text("3 blieben dort")
    await p.locator('[data-k="bk-weiter-abholen"]').click()
    await expect(p.locator(".pb-toast")).to_contain_text("Abgeholt: keine neuen Briefe.")
    await expect(p.locator('[data-k="bk-zurueckgestellt"]')).to_have_count(0)
    await expect(p.locator('[data-k="bk-quarantaene-voll"]')).to_have_count(0)
    # Eine Woche später ist die Tagesgrenze Geschichte.
    await _aendern(p, "z.briefkasten.tagesdeckel = new Date(Date.now() - 9 * 86400000).toISOString().slice(0, 10);")
    await p.reload()
    await expect(p.locator('[data-k="bk-probe-privat"]')).to_be_visible()
    await expect(p.locator('[data-k="bk-tagesdeckel"]')).to_have_count(0)
    ohne_fehler("Briefkasten: Grenzen")
    schritt("Briefkasten: Zwischenserver als Vorbehalt, Tagesgrenze eine Woche lang, zurückgestellte Briefe mit „Jetzt abholen“, volle Quarantäne")

    # ------------------------------------------------ 390 px
    await p.set_viewport_size({"width": 390, "height": 844})
    await bereit(p)
    await ohne_waagrecht(p, 390, "Briefkasten 390 px")
    await zeilen.nth(1).locator("a.bk-zeile-link").click()
    await expect(p.locator('[data-k="bk-nachricht"]')).to_be_visible()
    await bereit(p)
    await ohne_waagrecht(p, 390, "Brief 390 px")
    await p.screenshot(path=fotopfad("bk-brief-390.png"), full_page=True)
    await p.set_viewport_size({"width": 1440, "height": 900})

    # ------------------------------------------------ Kontaktformular: Zustand und Benachrichtigung
    await p.goto(adresse(basis, "website", "kontaktformular", "texte"))
    await expect(p).to_have_url(adresse(basis, "website", "angaben"))
    await expect(p.locator('[data-k="wkf-annahme"]')).to_be_visible()
    await expect(p.locator('[data-k="wkf-zum-briefkasten"]')).to_have_attribute("href", "/admin/briefkasten")
    feld = p.locator('[data-k="wkf-empfaenger"]')
    await feld.fill("keine-adresse")
    await feld.press("Tab")
    await expect(p.locator("#wkf-empfaenger-fehler")).to_contain_text("gültige E-Mail-Adresse")
    await expect(feld).to_have_attribute("aria-invalid", "true")
    await feld.fill("redaktion@example.org")
    await feld.press("Tab")
    await expect(p.locator("#wkf-empfaenger-fehler")).to_have_count(0)
    await expect(p.locator('[data-k="wan-stand"]')).to_have_text("Gespeichert")
    await p.reload()
    await expect(p.locator('[data-k="wkf-empfaenger"]')).to_have_value("redaktion@example.org")
    await _aendern(p, "z.webspace = null;")
    await p.reload()
    await expect(p.locator('[data-k="wkf-ohne-webspace"]')).to_be_visible()
    await expect(p.locator('[data-k="wkf-zum-webspace"]')).to_have_attribute("href", "/admin/website/webspace")
    ohne_fehler("Kontaktformular: Zustand")
    schritt("Kontaktformular: „nimmt an“ mit Link zum Briefkasten, ohne Webspace der Weg dorthin; Benachrichtigung mit Fehler am Feld, gespeichert beim Verlassen")

    # ------------------------------------------------ Leerzustand und ohne Briefkasten
    await _aendern(p, "z.briefkasten.briefe = []; z.briefkasten.hochgeladen = false; z.briefkasten.imBau = false;")
    await p.goto(adresse(basis, "briefkasten"))
    await expect(p.locator('[data-k="bk-leer"]')).to_contain_text("Noch keine Briefe")
    await expect(p.locator('[data-k="bk-ohne"]')).to_be_visible()
    await expect(p.locator('[data-k="bk-zum-formular"]')).to_have_attribute("href", "/admin/website/angaben")
    await expect(p.locator('[data-k="bk-abholen"]')).to_be_disabled()
    await expect(nav).not_to_have_attribute("data-zahl", "1")
    # Ohne Kontaktformular und ohne Briefe steht er nur auf seiner eigenen Seite in der Seitenleiste
    # (docs/VEREINFACHUNG.md › Etappe 0).
    await p.goto(adresse(basis, "schreibwerkstatt", "texte"))
    await expect(p.locator('[data-k="nav-schreibwerkstatt"]')).to_be_visible()
    await expect(nav).to_have_count(0)
    await p.goto(adresse(basis, "briefkasten"))
    ohne_fehler("Briefkasten: leer")
    schritt("Briefkasten: leer mit Hinweis und Weg zum Kontaktformular, „Jetzt abholen“ aus, keine Zahl in der Seitenleiste; ohne Formular und Briefe fehlt er in der Seitenleiste anderer Seiten")

    # ------------------------------------------------ publisher/ im Web-Ordner ohne bestätigte Sperre
    await _aendern(p, "z.briefkasten.sperre = { bestaetigt: false, adresseGeprueft: false };")
    await p.reload()
    sperre = p.locator('[data-k="bk-sperre"]')
    await expect(sperre).to_contain_text("Das Formular bleibt noch aus")
    await expect(sperre).to_contain_text("Prüfe die Adresse")
    await expect(sperre.locator('[data-k="bk-zum-webspace"]')).to_have_attribute("href", "/admin/website/webspace")
    await expect(p.locator('[data-k="bk-ohne"]')).to_have_count(0)
    await _aendern(p, "z.briefkasten.sperre.adresseGeprueft = true;")
    await p.reload()
    await expect(sperre).to_contain_text("Übertrage die Website unter Website › Webspace und starte die Probe noch einmal")
    await expect(sperre.locator('[data-k="bk-probe"]')).to_be_visible()
    ohne_fehler("Briefkasten: Sperre")
    schritt("Briefkasten: publisher/ im Web-Ordner ohne bestätigte Sperre sagt, warum das Formular fehlt (erst die Adresse, dann Übertragung und Probe)")
    await k.close()


async def cloudflare_120(b, basis):
    """Website › Webspace › Cloudflare Pages (website_cloudflare.js, docs/SICHERHEIT.md 6.6): Ohne Ziel steht
    oben die Wahl, vorbelegt mit dem Webspace. Cloudflare fragt drei Angaben ab; ein Fehler steht am Feld,
    und das Token verschwindet danach aus der Seite. Ein Projekt, das es nicht gibt, entsteht erst auf
    Wunsch, eine fremde Website ersetzt Publisher erst nach Bestätigung. Danach überträgt „Veröffentlichen“
    von selbst, und die Karte nennt Adresse, Zeit und genau eine Meldung."""
    k = await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1, locale="de-DE")
    p = await k.new_page()
    ohne_fehler = _beobachter(p)
    konto, token = "0123456789abcdef0123456789abcdef", "nur-fuer-den-test-abcdefghijklmnop"
    await p.goto(adresse(basis) + "?neu")
    await expect(p.locator(".pb-nav")).to_be_visible()
    await _aendern(p, 'z.webspace = { testCloudflare: { token: "%s", projekte: { belegt: { belegt: true } } } }; z.website.adresse = "www.example.org";' % token)
    await p.goto(adresse(basis, "website", "webspace"))

    # ------------------------------------------------ Die Wahl des Ziels
    wahl, karte = p.locator('[data-k="wcf-wahl"]'), p.locator('[data-k="wcf-karte"]')
    await expect(wahl).to_be_visible()
    await expect(p.locator('[data-k="wcf-ziel-sftp"]')).to_be_checked()
    await expect(p.locator(".wsp-schritt")).to_have_count(3)
    await p.locator('[data-k="wcf-ziel-cloudflare"]').check()
    await expect(p.locator(".wsp-schritt")).to_have_count(0)
    await expect(p.locator('[data-k="wcf-einrichtung"]')).to_contain_text("kein Kontaktformular")
    await p.locator('[data-k="wcf-ziel-sftp"]').check()
    await expect(p.locator(".wsp-schritt")).to_have_count(3)
    await p.locator('[data-k="wcf-ziel-cloudflare"]').check()
    await p.screenshot(path=fotopfad("wcf-einrichtung.png"), full_page=True)
    schritt("Cloudflare: oben die Wahl des Ziels, vorbelegt mit dem Webspace; Cloudflare nennt, was es dort nicht gibt")

    # ------------------------------------------------ Fehler am Feld, Projekt anlegen
    feld = lambda n: p.locator('[data-k="wcf-%s"]' % n)
    await expect(feld("token")).to_have_attribute("type", "password")
    await feld("konto").fill("kurz")
    await feld("projekt").fill("neu")
    await feld("token").fill(token)
    await feld("verbinden").click()
    await expect(feld("konto")).to_have_attribute("aria-invalid", "true")
    await expect(p.locator("#wcf-konto-fehler")).to_contain_text("32 Zeichen")
    await expect(feld("token")).to_have_value("")
    # Die Adresse aus dem Browser geht auch; ein falsches Token meldet sein Feld.
    await feld("konto").fill("https://dash.cloudflare.com/%s/workers-and-pages" % konto)
    await feld("token").fill("ein-falsches-token-abcdefghijkl")
    await feld("verbinden").click()
    await expect(p.locator("#wcf-token-fehler")).to_contain_text("Cloudflare Pages: Bearbeiten")
    await feld("token").fill(token)
    await feld("verbinden").click()
    frage = p.locator('[data-k="wcf-frage"]')
    await expect(frage).to_contain_text("Das Projekt „neu“ gibt es noch nicht")
    await p.locator('[data-k="wcf-frage-ja"]').click()
    await expect(karte).to_be_visible()
    await expect(wahl).to_have_count(0)
    await expect(p.locator('[data-k="wcf-angaben"]')).to_contain_text("Projekt neu, Konto " + konto)
    await expect(p.locator("body")).not_to_contain_text(token)
    ohne_fehler("Cloudflare: Verbinden")
    schritt("Cloudflare: Fehler steht am Feld und leert das Token, die Adresse aus dem Browser gilt als Konto-ID, ein neues Projekt entsteht erst auf Wunsch")

    # ------------------------------------------------ Veröffentlichen überträgt von selbst
    await expect(p.locator('[data-k="wcf-karte-titel"]')).to_have_text(re.compile("neu.pages.dev"), timeout=15000)
    await expect(p.locator('[data-k="wcf-meldung-domain"]')).to_contain_text("www.example.org zeigt noch nicht auf diese Website")
    await p.screenshot(path=fotopfad("wcf-karte.png"), full_page=True)
    await _aendern(p, "z.webspace.testCloudflare.projekte.neu.domains = ['www.example.org'];")
    assert await p.evaluate("() => Verbindung.befehl('website_veroeffentlichen', {}).then(r => r.hochladen.gestartet)")
    await p.reload()
    await expect(p.locator('[data-k="wcf-karte-titel"]')).to_have_text("Online unter www.example.org", timeout=15000)
    await expect(karte).to_have_attribute("data-stufe", "gruen")
    await expect(p.locator('[data-k^="wcf-meldung"]')).to_have_count(0)
    ohne_fehler("Cloudflare: Übertragung")
    schritt("Cloudflare: eine vorhandene Veröffentlichung geht nach dem Verbinden gleich hinaus, „Veröffentlichen“ überträgt von selbst; fehlt die Domain im Projekt, sagt die Karte, wo man sie einträgt")

    # ------------------------------------------------ Ein Fehler, ein anderes Projekt
    await _aendern(p, 'z.webspace.testHochladenFehler = "cloudflare_token";')
    await p.locator('[data-k="wcf-erneut"]').click()
    await expect(p.locator('[data-k="wcf-meldung-gescheitert"]')).to_contain_text("Cloudflare lehnt das API-Token ab", timeout=15000)
    await p.locator('[data-k="wcf-aendern"]').click()
    await expect(feld("projekt")).to_have_value("neu")
    await expect(feld("token")).to_have_value("")
    await expect(p.locator("#wcf-token-hilfe")).to_contain_text("Leer lassen")
    await feld("projekt").fill("belegt")
    await feld("verbinden").click()
    await expect(frage).to_contain_text("Dort steht schon eine Website")
    await p.locator('[data-k="wcf-abbrechen"]').click()
    await expect(p.locator('[data-k="wcf-angaben"]')).to_contain_text("Projekt neu")
    await p.locator('[data-k="wcf-aendern"]').click()
    await feld("projekt").fill("belegt")
    await feld("verbinden").click()
    await p.locator('[data-k="wcf-frage-ja"]').click()
    await expect(p.locator('[data-k="wcf-angaben"]')).to_contain_text("Projekt belegt")
    await expect(p.locator('[data-k="wcf-karte-titel"]')).to_have_text("Online unter belegt.pages.dev", timeout=15000)
    schritt("Cloudflare: ein abgelehntes Token nennt die Karte mit einem neuen Versuch; eine fremde Website ersetzt Publisher erst nach Bestätigung, ohne neues Token gilt das gemerkte")

    # ------------------------------------------------ Kein Passwort, kein Webspace daneben
    sperre = await p.evaluate("() => Verbindung.befehl('website_zugriff_setzen', { zugriff: 'passwort', passwort: 'ein-langes-Passwort-7' }).then(() => 'ok', f => f.details.grund)")
    assert sperre == "passwort", sperre
    sperre = await p.evaluate("() => Verbindung.befehl('webspace_verbinden', { host: 'sftp.example.org', benutzer: 'alex' }).then(() => 'ok', f => f.code)")
    assert sperre == "cloudflare_verbunden", sperre

    # ------------------------------------------------ Vier Sprachen, 390 px, Trennen
    for sprache, titel in (("en", "Transfer again"), ("fr", "Transférer à nouveau"), ("es", "Transferir de nuevo"), ("de", "Erneut übertragen")):
        await p.evaluate("sprache => P.setze({sprache})", sprache)
        await expect(p.locator('[data-k="wcf-erneut"]')).to_have_text(titel)
    await p.set_viewport_size({"width": 390, "height": 844})
    await expect(p.locator(".pb-app")).to_have_attribute("data-modus", "handy")
    await ohne_waagrecht(p, 390, "Cloudflare 390 px")
    await p.set_viewport_size({"width": 1440, "height": 900})
    await p.locator('[data-k="wcf-trennen"]').click()
    await expect(p.locator('[data-k="wcf-trennen-frage"]')).to_contain_text("Bei Cloudflare bleibt alles")
    await p.locator('[data-k="wcf-trennen-ja"]').click()
    await expect(wahl).to_be_visible()
    await expect(p.locator('[data-k="wcf-ziel-sftp"]')).to_be_checked()
    await p.locator('[data-k="wcf-ziel-cloudflare"]').check()
    await expect(feld("konto")).to_have_value("")
    await p.set_viewport_size({"width": 390, "height": 844})
    await expect(p.locator(".pb-app")).to_have_attribute("data-modus", "handy")
    await ohne_waagrecht(p, 390, "Cloudflare Einrichtung 390 px")
    await p.screenshot(path=fotopfad("wcf-390.png"), full_page=True)
    ohne_fehler("Cloudflare: Trennen")
    schritt("Cloudflare: kein Passwort für die ganze Website und kein Webspace daneben; vier Sprachen, 390 px; Trennen mit Rückfrage führt zurück zur Wahl")
    await k.close()


TEILE = [webspace_100, abgleich_100, notfall_100, cloudflare_120, briefkasten_100]
