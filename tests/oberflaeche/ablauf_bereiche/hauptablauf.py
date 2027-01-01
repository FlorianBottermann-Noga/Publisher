"""Hauptablauf in einem gemeinsamen Browserkontext: vom Start mit den Beispieldaten bis zum
Sprachwechsel. Die Schritte bauen aufeinander auf (Texte und Website ändern sich hier); die
eigenständigen Teile mit eigenem Kontext stehen in den Bereichsmodulen. Ab 1.0.0 arbeitet Publisher
als Einzelplatz: keine Einrichtung im Browser, keine Anmeldung, keine Konten.

  1. Start ohne Anmeldung: /admin/ ist die Übersicht; Seitenleiste mit Übersicht, Schreibwerkstatt,
     Bibliothek und Website (kein Heute, Büro, Wissen, keine KI), im Fuß Einstellungen, Papierkorb und Hilfe;
     unbekannte und entfallene Seiten (Heute, Anmeldung …) zeigen die Startseite, alte Lesezeichen
     mit #/ gelten weiter; keine Einrichtung unter /setup/; Suchpalette
  2. Saubere Adressen und Brotkrumen als echte Links, Tab mit der Seite, Wechsel ohne Neuladen (auch
     zu einem Abschnitt der Einstellungen), Zurück und Vor im Browser, Marke zur Startseite
  3. Text anlegen, automatisch speichern (neue Revision), zur Veröffentlichung vormerken (ohne
     KI-Kennzeichnung und ohne Freigabe); Website über die Übersicht veröffentlichen; Seiteneinstellungen
     und Vorschau einer Seite
  4. Website › Einstellungen › Zugriff; Favicon (früherer Weg führt zu Gestaltung › Logo & Favicon):
     nur PNG, ein Bild im Querformat abgelehnt, ein quadratisches PNG gesetzt, entfernt
  5. Kontaktformular (Website › Kontaktformular, Reiter Datenschutz und Texte & Felder)
  6. Datei in die Bibliothek hochladen
  6a. Bilder ohne Bestätigung: Bilder in Texten und auf Seiten gehen mit der Veröffentlichung öffentlich
  6b. Bilder und neue Blöcke (Galerie, Einbettung, Zitat, Angaben, Bausteine der Website, Bildausschnitt)
  7. Sicherung: drei Einträge, „Jetzt sichern“ legt eine vierte an (von Hand, läuft, fertig),
     Fingerabdruck des Schlüssels, eine Sicherung für einen früheren Schlüssel markiert, Herunterladen
     als gewöhnlicher Link ohne erneute Bestätigung
  7a. Einstellungen als eine Seite (vier Abschnitte, Wege zu Abschnitten, alte und entfallene Wege,
     Suchpalette)
  7b. Eingeklappte Seitenleiste
  8. Sprachwechsel unter Einstellungen › Du und Publisher
"""
import os, re, tempfile, urllib.parse
from playwright.async_api import expect
from .gemeinsam import (adresse, angaben_oeffnen, bereit, einst_oeffnen, fotopfad, krumen_sind, nav_eintraege, nav_leiste, nav_pfade,
    palette_oeffnen, png_schreiben, schritt, texte_ansicht, warte_auf, zustand)
from .einstellungen import abschnitte_js, einstellungen_unterseiten, klappe_auf
from .navigation import eingeklappte_seitenleiste
from .website import angaben, bilder_ohne_bestaetigung, bilder_und_bloecke


# Kennungen des Registers, die es ab 1.0.0 nicht mehr gibt (Seitenleiste, Einstellungen).
ENTFALLEN = ("heute", "buero", "eingang", "apps", "ki", "briefing", "intelligence", "discovery", "research", "freigaben", "kollaboration",
             "einst-profil", "einst-sicherheit", "einst-benutzer", "einst-funktionen", "einst-datenschutz", "einst-apps",
             "einst-google", "einst-microsoft", "einst-rss-feeds", "einst-meine-daten", "einst-benachrichtigungen",
             "einst-allgemein", "einst-betrieb", "einst-sprache", "einst-websites", "einst-aufbewahrung", "einst-system", "einst-audit",
             "bibliothek-papierkorb")


async def hauptablauf(b, basis):
    """Der Hauptablauf (siehe Modulkopf); bricht beim ersten Fehler ab, Skriptfehler im Browser
    zählen als Fehler."""
    fehler = []
    k = await b.new_context(viewport={"width": 1440, "height": 900}, locale="de-DE")
    await k.grant_permissions(["clipboard-read", "clipboard-write"], origin=basis)
    p = await k.new_page()
    p.on("pageerror", lambda e: fehler.append("Skriptfehler: " + str(e)))
    p.on("console", lambda m: fehler.append("Konsole: " + m.text) if m.type == "error" else None)

    def foto(name):
        return p.screenshot(path=fotopfad(name + ".png"))

    def ohne_fehler(wo):
        assert not fehler, "%s: %s" % (wo, fehler[:3])

    # ------------------------------------------------ 1. Start ohne Anmeldung
    await p.goto(basis + "/admin/?neu")
    # Die Schritte dieses Kontexts prüfen den Seitenbaukasten mit der Vorschau des Desktops (bis
    # 0.3.2 die Vorgabe); die Vorgabe „Passend“ ab 0.4.0 prüft bereiche_040().
    await p.evaluate("() => localStorage.setItem('publisher.webGeraet', 'desktop')")
    await p.goto(basis + "/admin/")
    nav = p.locator("nav.pb-nav")
    krumen = p.get_by_role("navigation", name="Brotkrumen")
    # Die Startseite ist die Übersicht (ab 1.0.0 eigene Wurzel); es gibt weder Anmeldemaske noch Kontoknopf.
    await expect(p.get_by_role("heading", name="Übersicht", level=1)).to_be_visible()
    await krumen_sind(p, titel="Übersicht")
    await expect(nav.locator('[data-k="nav-uebersicht"]')).to_have_attribute("aria-current", "page")
    await expect(p.locator('[data-k="anm-schritt"], .pb-konto, [data-k="nav-konto"], [data-k="nav-glocke"]')).to_have_count(0)
    # Die Übersicht hat den Stand der Website gelesen: Ab hier gilt der Beispielstand als veröffentlicht.
    await p.wait_for_function("() => !!((JSON.parse(localStorage.getItem('publisher.attrappe')).website || {}).veroeffentlicht || {}).stand")
    # Befehle brauchen keine Sitzung.
    antwort = await p.evaluate("() => Verbindung.befehl('texte_liste', {}).then(() => 'ok', f => f.code)")
    assert antwort == "ok", antwort
    await foto("start-uebersicht")
    # Seitenleiste: zuerst die Übersicht, dann Schreibwerkstatt, Bibliothek, Website und (ab 1.0.0) der
    # Briefkasten. Die Einstellungen öffnet der Knopf im Fuß.
    assert list(await nav_leiste(p)) == ["uebersicht", "schreibwerkstatt", "bibliothek", "website", "briefkasten"]
    eintraege = await nav_eintraege(p)
    assert [x for x in eintraege if x in ("Schreibwerkstatt", "Bibliothek", "Website")] == ["Schreibwerkstatt", "Bibliothek", "Website"], eintraege
    assert not set(eintraege) & {"Heute", "Büro", "Wissen", "Intelligence", "Eingang", "Apps", "Freigaben"}, eintraege
    await expect(nav.locator('.pb-nav-fuss [data-k="nav-einst"]')).to_be_visible()
    pfade = await nav_pfade(p)
    weg = [x for x in pfade if x in ENTFALLEN or x.startswith("wissen") or x.startswith("buero")]
    assert not weg, weg
    assert "uebersicht" in pfade and "einst-ueber" in pfade, pfade
    # Unbekannte und entfallene Seiten zeigen die Startseite, statt leer zu bleiben.
    for alt in ("heute", "discovery", "anmelden", "buero/apps", "kollaboration"):
        await p.goto(basis + "/admin/" + alt)
        await expect(p.get_by_role("heading", name="Übersicht", level=1)).to_be_visible()
        await krumen_sind(p, titel="Übersicht")
    # Alte Lesezeichen mit Anker gelten weiter (der Anker wird zum Pfad).
    await p.goto(basis + "/admin/#/einstellungen/sicherung")
    await expect(p).to_have_url(basis + "/admin/einstellungen/sicherung")
    await expect(p.locator("#pe-sicherung-titel")).to_be_focused()
    # Eine Einrichtung im Browser gibt es nicht mehr.
    assert (await p.request.get(basis + "/setup/")).status == 404
    # Suchpalette: Entfallenes findet sie nicht, „Heute“ führt zur Übersicht (ab 1.0.0 eigene Wurzel).
    feld = await palette_oeffnen(p)
    await feld.fill("Discovery")
    # Ohne Treffer steht das einmal da, nicht je Gruppe.
    await expect(p.locator(".pb-palette-gruppe-leer")).to_have_count(1)
    await expect(p.locator('[data-k="palette-leer"]')).to_have_text("Nichts gefunden für „Discovery“.")
    await expect(p.locator("[data-suchgruppe]")).to_have_count(0)
    await expect(p.locator(".pb-palette-eintrag")).to_have_count(0)
    await feld.fill("Heute")
    await p.locator(".pb-palette-eintrag", has_text="Übersicht").first.click()
    await expect(p).to_have_url(basis + "/admin/")
    feld = await palette_oeffnen(p)
    await feld.fill("Biblio")
    await feld.press("Enter")
    await expect(p).to_have_url(basis + "/admin/bibliothek")
    ohne_fehler("Start")
    schritt("Start ohne Anmeldung auf der Übersicht; Seitenleiste Übersicht, Schreibwerkstatt, Bibliothek, Website ohne Heute, Büro, Wissen und KI; entfallene Seiten zeigen die Startseite, alte #/-Lesezeichen gelten, keine Einrichtung unter /setup/; Suchpalette")

    # ------------------------------------------------ 2. Saubere Adressen und Brotkrumen
    await p.goto(basis + "/admin/website/angaben")
    # Die Brotkrumen nennen nur, was über der Seite steht: ihren Bereich. Die Seite nennt der Seitenkopf,
    # deshalb trägt hier kein Glied aria-current.
    await krumen_sind(p, "Website", titel="Angaben")
    await expect(krumen.locator("[aria-current]")).to_have_count(0)
    # Erst messen, wenn die Seite fertig geladen hat: Sie baut nach ihren Antworten neu auf.
    await bereit(p)
    # Die Krume des Bereichs führt zu seiner Standardseite.
    assert await krumen.locator("ol > li[data-nr] > a.pb-krume").evaluate_all("l => l.map(a => a.getAttribute('href'))") == ["/admin/website/seiten"]
    # Der Tab nennt die Seite und Publisher (E3).
    assert await p.title() == "Angaben · Publisher", await p.title()
    await foto("brotkrumen")
    # Mit zwei Eltern (die Vorschau der Startseite): Der Bereich ist ein Link, die Vorschau selbst ist dieser
    # Ort und nennt nur ihren Namen.
    await p.goto(basis + "/admin/website/vorschau")
    await krumen_sind(p, "Website", "Vorschau", titel="Startseite")
    await bereit(p)
    assert await krumen.locator("ol > li[data-nr] > .pb-krume").evaluate_all("l => l.map(a => a.getAttribute('href'))") == ["/admin/website/seiten", None]
    # Der Trenner „/“ steht nur im CSS (vor jedem Segment außer dem ersten), Vorlesende hören ihn nicht.
    trenner = await krumen.locator("ol > li[data-nr]").evaluate_all("l => l.map(x => getComputedStyle(x, '::before').content)")
    assert trenner[0] in ("none", "normal") and all(x.startswith('"/"') for x in trenner[1:]), trenner
    # Ab 1.0.0 trägt jede Krume das Symbol ihres Ortes (für Vorlesende stumm); Trenner bleiben im CSS.
    assert await krumen.locator("ol > li[data-nr] > .pb-krume").evaluate_all(
        "l => l.map(a => [...a.querySelectorAll('i')].map(i => i.getAttribute('aria-hidden')))") == [["true"]] * 2
    # Der Papierkorb gilt für Texte und Dateien und steht deshalb unter keinem Bereich.
    await p.goto(basis + "/admin/schreibwerkstatt/papierkorb")
    await krumen_sind(p, titel="Papierkorb")
    assert await p.title() == "Papierkorb · Publisher", await p.title()
    # Von der Startseite in die Einstellungen (Knopf im Fuß) und zu einem Abschnitt, ohne neu zu laden.
    await p.goto(basis + "/admin/")
    await p.evaluate("window.__ohneNeuladen = true")
    await einst_oeffnen(p, "ueber")
    await expect(p).to_have_url(basis + "/admin/einstellungen/ueber")
    await krumen_sind(p, titel="Einstellungen")
    await expect(p.get_by_role("heading", name="Einstellungen", level=1)).to_be_visible()
    # In den Einstellungen bleibt die Seitenleiste dieselbe, der Knopf Einstellungen im Fuß trägt die
    # Auswahl; hinaus geht es über die Leiste (das Label eines Bereichs öffnet seine Standardseite).
    await expect(nav.locator('[data-k="nav-einst"]')).to_have_attribute("data-an", "1")
    await expect(nav.locator('[data-k="nav-zurueck"]')).to_have_count(0)
    await nav.locator('[data-k="nav-uebersicht"]').click()
    await expect(p).to_have_url(basis + "/admin/")
    await krumen_sind(p, titel="Übersicht")
    await p.go_back()
    await expect(p).to_have_url(basis + "/admin/einstellungen/ueber")
    await expect(p.locator("#pe-ueber-titel")).to_be_in_viewport()
    await p.go_back()
    await expect(p).to_have_url(basis + "/admin/einstellungen")
    await expect(p.locator("#pe-du")).to_be_visible()
    await p.go_forward()
    await p.go_forward()
    await expect(p).to_have_url(basis + "/admin/")
    # Die Einträge der Seitenleiste sind echte Links; der Wechsel lädt nicht neu.
    assert await nav.locator('[data-k="nav-bibliothek"]').evaluate("a => a.tagName === 'A' && a.getAttribute('href') === '/admin/bibliothek'")
    await nav.locator('[data-k="nav-bibliothek"]').click()
    await expect(p).to_have_url(basis + "/admin/bibliothek")
    assert await p.evaluate("window.__ohneNeuladen === true"), "Seitenwechsel hat die Seite neu geladen"
    # Neu laden auf einem Seitenweg zeigt dieselbe Seite (Bibliothek).
    await p.reload()
    await expect(p.get_by_role("heading", name="Bibliothek", level=1)).to_be_visible()
    # Der erste Eintrag der Seitenleiste führt zur Startseite, im selben Tab (ab 1.0.0 statt der Marke).
    # Zurück und Vor oben links gehen wie der Browser einen Schritt; ohne Schritt sind sie aus.
    start = p.locator('nav.pb-nav [data-k="nav-uebersicht"]')
    assert await start.get_attribute("href") == "/admin/" and await start.get_attribute("target") is None
    await start.click()
    await expect(p).to_have_url(basis + "/admin/")
    await expect(p.get_by_role("heading", name="Übersicht", level=1)).to_be_visible()
    zurueck, vor = p.locator('[data-k="kopf-zurueck"]'), p.locator('[data-k="kopf-vor"]')
    await expect(zurueck).to_have_accessible_name("Zurück")
    await expect(vor).to_be_disabled()
    await zurueck.click()
    await expect(p).to_have_url(basis + "/admin/bibliothek")
    await expect(vor).to_be_enabled()
    await vor.click()
    await expect(p).to_have_url(basis + "/admin/")
    await expect(vor).to_be_disabled()
    await p.go_back()
    await expect(p).to_have_url(basis + "/admin/bibliothek")
    ohne_fehler("Adressen")
    schritt("Saubere Adressen, alte #/-Lesezeichen, Brotkrumen als Links (ohne Neuladen) samt Sprungmarke zur Gruppe, Tab mit Seite und Bereich, Zurück und Vor (Browser und Knöpfe im Kopf), Übersicht als erster Eintrag")

    # ------------------------------------------------ 3. Text anlegen, speichern, vormerken; Website veröffentlichen
    await p.goto(basis + "/admin/schreibwerkstatt/texte")
    await expect(p.locator(".tx-zeile").first).to_be_visible()
    # Eine Chip-Zeile neben dem Titel, „Alle“ zuerst und gewählt; kein zweiter Reiter, keine Kacheln.
    await expect(p.locator('.tx-seite .pb-seitenkopf :is([data-k^="tx-art-"], [data-k="tx-kategorie"]) > span')).to_have_text(["Alle", "Texte", "Seiten", "Beiträge", "Kategorie"])
    await expect(p.locator('[data-k="tx-art-alle"]')).to_have_attribute("aria-pressed", "true")
    await expect(p.locator('[data-k^="tx-register-"], [data-k="tx-kacheln"], [data-k="tx-filter-spalte"]')).to_have_count(0)
    await texte_ansicht(p, "alle")
    await foto("texte")
    await p.get_by_role("button", name="Neuer Text").first.click()
    # Ohne Dialog (docs/VEREINFACHUNG.md › Etappe 0): Der Text „Ohne Titel“ öffnet sich, der Titel ist gewählt.
    await expect(p).to_have_url(re.compile(r"/admin/schreibwerkstatt/texte/[^/#?]+$"))
    titel = p.locator("[data-blatt] .ta-titel")
    await expect(titel).to_have_text("Ohne Titel")
    await expect(titel).to_be_focused()
    await p.keyboard.type("Testtext aus dem Ablauftest")
    await expect(titel).to_have_text("Testtext aus dem Ablauftest")
    textId = urllib.parse.unquote(p.url.split("/admin/schreibwerkstatt/texte/")[1].split("/")[0])
    await expect(p.locator('[data-k="text-baustein"]')).to_be_visible()
    # Keine Schreibprüfung mehr (bis 0.29 „Hinweise“).
    await expect(p.get_by_role("button", name=re.compile("^Hinweise"))).to_have_count(0)
    await p.locator("[data-blatt] [contenteditable]").nth(1).click()
    await p.keyboard.type("Ein erster Satz über kühle Höfe.")
    # Automatisches Speichern ohne Klick: Gewartet wird auf die neue Revision, nicht auf eine feste Zeit.
    await warte_auf(p, "(x => x.titel === 'Testtext aus dem Ablauftest' && JSON.stringify(x.bloecke).includes('kühle Höfe'))(z.texte.find(x => x.id === a[0]))", textId)
    # Ab Etappe 2d steht der Ort im Seitenfeld „Angaben“ des Editors (bis dahin im Teil Veröffentlichung).
    await angaben_oeffnen(p)
    # Ohne KI-Kennzeichnung und ohne Freigabe: „Beitrag im Blog“ geht sofort (ab Etappe 1 der Wunsch, ab
    # Etappe 2c die Wahl „Wo erscheint der Text?“; online bringt ihn der Knopf „Veröffentlichen“).
    await expect(p.locator('[data-k="text-teilen"], [data-k^="ki-karte-"], .kk-vorschau')).to_have_count(0)
    beitrag = p.locator('[data-k="ei-ort-beitrag"]')
    await expect(beitrag).to_be_enabled()
    await beitrag.check()
    await expect(beitrag).to_be_checked()
    await expect(p.locator('[data-k="ei-wartet"]')).to_have_attribute("data-aenderung", "neu")
    await expect(p.locator('.ei-status-zeile [data-achse="intern"]')).to_have_count(0)
    t = next(x for x in (await zustand(p))["texte"] if x["id"] == textId)
    ohne_fehler("Texte")
    schritt("Text angelegt, automatisch gespeichert (Rev. %d), ohne KI-Kennzeichnung und Freigabe als Beitrag im Blog" % t["revision"])

    # Website: Der Knopf oben rechts zählt die offene Änderung; sein Fenster nennt den Text mit Häkchen.
    vorher = (await zustand(p))["website"]["veroeffentlicht"]["nummer"]
    await p.goto(adresse(basis, "website"))
    await expect(p.locator('[data-k="wu-pruef-ki"]')).to_have_count(0)
    knopf = p.locator('[data-k="veroeff-knopf"]')
    await expect(knopf).to_have_text(re.compile(r"Veröffentlichen\s*·\s*\d+$"))
    await knopf.click()
    await expect(p.locator('[data-k="vf"]')).to_contain_text("Testtext aus dem Ablauftest")
    await expect(p.locator('[data-k="vf-haken-%s"]' % textId)).to_be_checked()
    await expect(p.locator('[data-k="web-ki-pruefung"]')).to_have_count(0)
    jetzt = p.locator('[data-k="web-veroeffentlichen"]')
    await expect(jetzt).to_be_enabled()
    await foto("website-veroeffentlichen")
    await jetzt.click()
    await expect(p.get_by_text(re.compile("^Veröffentlicht[.,] "))).to_be_visible()
    nachher = (await zustand(p))["website"]["veroeffentlicht"]["nummer"]
    assert nachher == vorher + 1, "Website nicht veröffentlicht (%s → %s)" % (vorher, nachher)
    await p.goto(adresse(basis, "website"))
    await expect(p.locator(".pb-seiteninhalt")).to_contain_text("Alles ist veröffentlicht.")
    # Ab Etappe 2c sind Seiten Texte: Ein alter Weg Website › Seiten › <Seite> öffnet den Text (ohne
    # KI-Kennzeichnung); Website › Vorschau zeichnet der Kern (in der Attrappe nur eine Stellvertreterseite
    # unter derselben Adresse), „Zurück“ führt zum Text.
    await p.goto(adresse(basis, "website", "seiten", "lehre"))
    await expect(p).to_have_url(re.compile(r"/lehre$"))
    await expect(p.locator('[data-k="text-baustein"]')).to_be_visible()
    await expect(p.get_by_role("radiogroup", name="KI-Kennzeichnung")).to_have_count(0)
    seite_weg = p.url
    await p.goto(adresse(basis, "website", "vorschau", "lehre"))
    await expect(p.locator('iframe[data-k="web-vorschau-iframe"]')).to_have_attribute("src", "/_entwurf/lehre/?farbmodus=hell")
    await p.locator('[data-k="web-vorschau-zurueck"]').click()
    await expect(p).to_have_url(seite_weg)
    ohne_fehler("Veröffentlichen")
    schritt("Website: mit dem Knopf „Veröffentlichen“ oben rechts (ohne Prüfung der KI-Kennzeichnung) veröffentlicht (Nr. %d); der alte Weg einer Seite öffnet ihren Text, Vorschau einer Seite" % nachher)

    # ------------------------------------------------ 4. Website: Zugriff und Favicon
    await p.goto(basis + "/admin/website/einstellungen/zugriff")
    await expect(p.locator('[data-k="web-zugriff"]')).to_be_visible()
    await expect(p.locator('[data-k="web-zugriff"] [role="radio"]')).to_have_count(2)
    # Der Wartungsmodus (ab 1.3.0) ist ohne Zutun aus; er ersetzt den Zugriff nicht, er steht darunter.
    await expect(p.get_by_role("switch", name=re.compile("Wartungsmodus"))).to_have_attribute("aria-checked", "false")
    # Der frühere Weg (Website › Einstellungen › Favicon) führt zu Website › Aussehen › Kopf und Menü.
    await p.goto(basis + "/admin/website/einstellungen/favicon")
    await expect(p).to_have_url(basis + "/admin/website/aussehen/kopf")
    # Publisher erzeugt keine Bilder: Es nimmt nur eine quadratische PNG-Datei ab 48 Pixeln, wie sie
    # ist. Eine andere lehnt es mit einem Satz ab, was zu tun ist; der Satz bleibt stehen.
    datei = p.locator('[data-k="web-favicon-datei"]')
    await expect(datei).to_have_attribute("accept", "image/png")
    await expect(p.get_by_role("switch", name="Hintergrund entfernen")).to_have_count(0)
    ordner = tempfile.mkdtemp()
    quer = os.path.join(ordner, "quer.png")
    png_schreiben(quer, 300, 200)
    await datei.set_input_files(quer)
    await expect(p.locator('[data-k="web-favicon-abgelehnt"]')).to_contain_text("Das Favicon muss quadratisch sein; dieses Bild ist 300 × 200 Pixel groß.")
    assert (await zustand(p))["website"]["favicon"] is None, "Ein Bild im Querformat wurde Favicon"
    zeichen = os.path.join(ordner, "favicon.png")
    png_schreiben(zeichen, 64, 64)
    await datei.set_input_files(zeichen)
    await expect(p.get_by_text("Favicon gesetzt. Es erscheint mit der nächsten Veröffentlichung.")).to_be_visible()
    await expect(p.locator('[data-k="web-favicon-abgelehnt"]')).to_have_count(0)
    await expect(p.locator('[data-k="web-favicon-masse"]')).to_have_text("64 × 64 Pixel, PNG")
    await expect(p.locator('[data-k="web-favicon"] .wo-kachel img')).to_have_count(2)
    assert (await zustand(p))["website"]["favicon"]["seite"] == 64, "Favicon nicht gesetzt"
    await p.locator('[data-k="web-favicon-entfernen"]').click()
    await expect(p.get_by_text("Favicon entfernt.")).to_be_visible()
    assert (await zustand(p))["website"]["favicon"] is None, "Favicon nicht entfernt"
    ohne_fehler("Website-Optionen")
    schritt("Website › Einstellungen › Zugriff ohne Wartungsmodus; Favicon (alter Weg zu Aussehen › Kopf und Menü): Querformat abgelehnt, quadratisches PNG gesetzt, entfernt")

    # ------------------------------------------------ 5. Kontaktformular
    await angaben(p, basis, foto, ohne_fehler)

    # ------------------------------------------------ 6. Bibliothek: hochladen
    await p.goto(basis + "/admin/bibliothek")
    await expect(p.locator(".bib-zeile").first).to_be_visible()
    tmp = tempfile.mkdtemp()
    datei = os.path.join(tmp, "Notiz_Ablauftest.txt")
    with open(datei, "w", encoding="utf8") as f:
        f.write("Eine Notiz aus dem Ablauftest.\n")
    # „Hochladen“ ist die Hauptaktion.
    async with p.expect_file_chooser() as wahl:
        await p.locator('[data-k="bib-hinzu"]').click()
    await (await wahl.value).set_files(datei)
    await expect(p.get_by_text("1 Datei hochgeladen.")).to_be_visible()
    await expect(p.locator(".bib-zeile", has_text="Notiz_Ablauftest.txt")).to_be_visible()
    await foto("bibliothek")
    ohne_fehler("Bibliothek")
    schritt("Datei in die Bibliothek hochgeladen")

    # ------------------------------------------------ 6a. Bilder ohne Bestätigung
    await bilder_ohne_bestaetigung(p, basis, foto, ohne_fehler)

    # ------------------------------------------------ 6b. Bilder und neue Blöcke
    await bilder_und_bloecke(p, basis, foto, ohne_fehler)

    # ------------------------------------------------ 7. Sicherung
    await p.goto(basis + "/admin/einstellungen/sicherung")
    await klappe_auf(p, "pe-sicherungen-klappe")
    zeilen = p.locator('[data-k="pe-sicherungen"] tbody tr')
    laeuft = p.locator('[data-k="pe-sicherungen"] tr[data-status="laeuft"]')
    await expect(zeilen).to_have_count(3)
    knopf = p.locator('[data-k="pe-jetzt-sichern"]')
    await expect(knopf).to_be_enabled()
    await knopf.click()
    await expect(zeilen).to_have_count(4)
    await expect(laeuft).to_have_count(1)
    # Solange eine Sicherung läuft, ist „Jetzt sichern“ gesperrt, und die laufende Zeile hat keinen Link.
    await expect(knopf).to_be_disabled()
    await expect(laeuft.locator('[data-k="pe-sicherung-laden"]')).to_have_count(0)
    await expect(laeuft).to_have_count(0, timeout=10000)
    await expect(zeilen.first).to_contain_text("von Hand")
    await expect(zeilen.first).to_have_attribute("data-status", "fertig")
    await expect(knopf).to_be_enabled()
    # Fingerabdruck des Empfängers; die älteste Sicherung ist für einen früheren Schlüssel.
    await expect(p.locator('[data-k="pe-schluessel-fp"]')).to_contain_text("Kennung 3f2a 9c1b 7e44 0d58")
    await expect(p.locator('[data-k="pe-sicherungen"] tr[data-fremder-schluessel="1"]')).to_have_count(1)
    await expect(zeilen.last).to_have_attribute("data-fremder-schluessel", "1")
    await foto("sicherung")
    # Herunterladen ist ein gewöhnlicher Link auf die verschlüsselte Datei, ohne erneute Bestätigung (ohne
    # den Wiederherstellungsschlüssel ist sie nicht lesbar). Die Vorschau liefert die Datei nicht aus.
    neueste = (await zustand(p))["sicherung"]["liste"][0]
    link = zeilen.first.locator('[data-k="pe-sicherung-laden"]')
    await expect(link).to_have_attribute("href", "/api/sicherungen/" + neueste["id"])
    await expect(link).to_have_attribute("download", re.compile(r"^.*$"))
    await expect(zeilen.locator('[data-k="pe-sicherung-laden"]')).to_have_count(4)
    await expect(p.locator('[data-k="pe-eb"], [data-k="pe-bestaetigen"]')).to_have_count(0)
    # Im Programmfenster speichert der Kern die Datei über „Speichern unter“ (werkstatt_sicherung_speichern):
    # Sie geht nicht durch die Web-Engine. Abbrechen meldet nichts.
    ziel = "D:/Sicherungen/publisher-sicherung.age"
    await p.evaluate("z => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialog = true; w.dialogWahl = { speichern: z }; })", ziel)
    await p.reload()
    await klappe_auf(p, "pe-sicherungen-klappe")
    await expect(link).to_have_attribute("type", "button")
    await expect(link).not_to_have_attribute("href", re.compile(r".*"))
    await link.click()
    await expect(p.locator(".pb-toast")).to_contain_text("Sicherung gespeichert: " + ziel)
    w = await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen()")
    assert w.get("gespeichert") == {"id": neueste["id"], "pfad": ziel}, w
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { w.dialogWahl = {}; delete w.gespeichert; })")
    await p.reload()
    await klappe_auf(p, "pe-sicherungen-klappe")
    await link.click()
    await expect(link).to_be_enabled()
    assert "gespeichert" not in await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattLesen()"), "abgebrochen"
    await p.evaluate("() => window.__PUBLISHER_ATTRAPPE__.werkstattAendern(w => { delete w.dialog; delete w.dialogWahl; })")
    await p.reload()
    await klappe_auf(p, "pe-sicherungen-klappe")
    await expect(link).to_have_attribute("href", "/api/sicherungen/" + neueste["id"])
    # Updates gelten ab 1.0.0 für die ganze Werkstatt (signiertes Manifest, docs/UPDATES.md). Ab Werk
    # kommen sie von GitHub, und Publisher sucht von selbst; alles Weitere prüft updates_100.
    await p.evaluate("() => P.navigiere('einstellungen', 'updates')")
    await expect(p).to_have_url(basis + "/admin/einstellungen/updates")
    await expect(p.locator("#pe-updates-titel")).to_be_focused()
    await expect(p.locator('[data-k="upd-von-selbst"]')).to_have_attribute("aria-checked", "true")
    await expect(p.locator('#pe-updates [data-k="upd-pruefen"]')).to_be_enabled()
    await expect(p.locator('[data-k="upd-diese"]')).to_contain_text("0.1.0")
    ohne_fehler("Sicherung")
    schritt("Sicherung angelegt (von Hand, läuft, fertig; „Jetzt sichern“ solange gesperrt), Fingerabdruck genannt, Sicherung für einen früheren Schlüssel markiert, Herunterladen als Link ohne Bestätigung, im Programmfenster über „Speichern unter“; Updates ab Werk von GitHub, mit eingeschalteter Suche")

    # ------------------------------------------------ 7a. Einstellungen als eine Seite
    await einstellungen_unterseiten(p, basis, foto, ohne_fehler)

    # ------------------------------------------------ 7b. Eingeklappte Seitenleiste
    await eingeklappte_seitenleiste(k, p, basis, textId, foto, ohne_fehler)

    # ------------------------------------------------ 8. Sprache
    await p.goto(basis + "/admin/einstellungen/du")
    await p.get_by_role("radio", name="English").click()
    await expect(p.locator(".pb-toast")).to_contain_text("Language: English")
    # Die Leiste bleibt in den Einstellungen dieselbe: die Bereiche, im Fuß „Settings“; Titel, Brotkrumen
    # (auf einer Seite der Website), Abschnitte und Tab sind englisch.
    await expect(nav).to_contain_text("Library")
    await expect(nav).to_contain_text("Writing workshop")
    await expect(nav.locator('[data-k="nav-einst"]')).to_contain_text("Settings")
    await krumen_sind(p, titel="Settings")
    await p.goto(basis + "/admin/website/angaben")
    await expect(p.get_by_role("navigation", name="Breadcrumbs").locator("li[data-nr] .pb-krume-text")).to_have_text(["Website"])
    await krumen_sind(p, "Website", titel="Details")
    await p.goto(basis + "/admin/einstellungen/du")
    await expect(p.get_by_role("tree", name="Areas and pages")).to_be_visible()
    await expect(p.locator("#pe-du-titel")).to_have_text("You and Publisher")
    assert await p.evaluate(abschnitte_js()) == ["You and Publisher", "Backup and key", "Updates", "About Publisher"]
    assert await p.title() == "Settings · Publisher", await p.title()
    await foto("einstellungen-englisch")
    ohne_fehler("Sprache")
    schritt("Sprachwechsel auf Englisch (Leiste, Abschnitte, Brotkrume und Tab), bleibt nach dem Neuladen")
    await k.close()


TEILE = [hauptablauf]
